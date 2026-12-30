package com.dotmoon.rockschat;

import android.content.*;
import android.graphics.*;
import android.media.*;
import android.net.Uri;
import java.io.*;
import java.util.*;

/** Turns whatever the person picked into a small file the app can read. 0: a face, 1: a wallpaper, 2: a sticker, 3: a photo to send. */
class Pick {
    static String take(Context c, Uri u, int what) throws Exception {
        String type = String.valueOf(c.getContentResolver().getType(u)); File dir = c.getFilesDir(), tmp = new File(c.getCacheDir(), "picked");
        try { copy(c.getContentResolver().openInputStream(u), tmp, 200L << 20); byte[] head = new byte[12]; try (InputStream i = new FileInputStream(tmp)) { if (i.read(head) < 12) return ""; }
            boolean gif = head[0] == 'G' && head[1] == 'I' && head[2] == 'F', webp = head[8] == 'W' && head[9] == 'E' && head[10] == 'B', png = head[1] == 'P' && head[2] == 'N' && head[3] == 'G', video = type.startsWith("video/") || head[4] == 'f' && head[5] == 't' && head[6] == 'y' && head[7] == 'p' && !type.startsWith("image/");
            String name = (what == 0 ? "face" : what == 1 ? (gif || video ? "moving" : "wall") : what == 2 ? "sticker_new" : "photo_new") + System.currentTimeMillis() + (gif || video ? ".bin" : ".jpg"); File out = new File(dir, name), half = new File(dir, name + ".new");
            if (video) { if (what == 3) return ""; frames(tmp, half, what == 1 ? 720 : what == 0 ? 320 : 480, what == 1 ? 10 : what == 0 ? 6 : 12); }
            else if (gif || what == 2 && (webp || png) && tmp.length() < 12 << 20) copy(new FileInputStream(tmp), half, 24L << 20);
            else { Bitmap b = still(tmp, what == 1 ? 2400 : what == 0 ? 512 : 1600); if (b == null) return ""; boolean clear = b.hasAlpha() && what != 1; try (OutputStream o = new FileOutputStream(half)) { b.compress(clear ? Bitmap.CompressFormat.PNG : Bitmap.CompressFormat.JPEG, 88, o); } }
            return half.renameTo(out) ? name : "";
        } finally { tmp.delete(); }
    }
    static void copy(InputStream i, File f, long most) throws IOException { if (i == null) throw new IOException("nothing there"); try (InputStream in = i; OutputStream o = new FileOutputStream(f)) { byte[] b = new byte[65536]; int n; long all = 0; while ((n = in.read(b)) > 0) { all += n; if (all > most) throw new IOException("too big"); o.write(b, 0, n); } } }
    /** Small enough, and the right way up. */
    static Bitmap still(File f, int longest) throws IOException {
        BitmapFactory.Options o = new BitmapFactory.Options(); o.inJustDecodeBounds = true; BitmapFactory.decodeFile(f.getPath(), o); if (o.outWidth <= 0) return null; int s = 1; while (Math.max(o.outWidth, o.outHeight) / (s * 2) >= longest) s *= 2; o.inJustDecodeBounds = false; o.inSampleSize = s; Bitmap b = BitmapFactory.decodeFile(f.getPath(), o); if (b == null) return null;
        int turn = 1; try { turn = new ExifInterface(f.getPath()).getAttributeInt(ExifInterface.TAG_ORIENTATION, 1); } catch (IOException e) { /* no such note in it */ }
        Matrix m = new Matrix(); float k = Math.min(1f, longest / (float) Math.max(b.getWidth(), b.getHeight())); m.postScale(k, k); if (turn == 3 || turn == 4) m.postRotate(180); if (turn == 5 || turn == 6) m.postRotate(90); if (turn == 7 || turn == 8) m.postRotate(270); if (turn == 2 || turn == 4 || turn == 5 || turn == 7) m.postScale(-1, 1); return Bitmap.createBitmap(b, 0, 0, b.getWidth(), b.getHeight(), m, true);
    }
    /** A video as a row of pictures, about 12 a second: RCW1, wide, high, how many, milliseconds each. */
    static void frames(File f, File out, int longest, int secs) throws Exception {
        MediaMetadataRetriever r = new MediaMetadataRetriever(); List<byte[]> all = new ArrayList<>(); int w = 0, h = 0; long ms = 83;
        try { r.setDataSource(f.getPath()); long len = Math.max(100, Long.parseLong(r.extractMetadata(MediaMetadataRetriever.METADATA_KEY_DURATION))); int total = 0; try { total = Integer.parseInt(r.extractMetadata(32)); } catch (Exception e) { /* it doesn't say how many */ }
            java.lang.reflect.Method many = null; try { many = MediaMetadataRetriever.class.getMethod("getFramesAtIndex", int.class, int.class); } catch (NoSuchMethodException e) { /* older phone */ }
            if (many != null && total > 1) { double fps = total * 1000.0 / len; int step = Math.max(1, (int) Math.round(fps / 12)); ms = Math.round(1000 * step / fps); int end = (int) Math.min(total, secs * fps);
                try { for (int i = 0; i < end; i += 6) { List<?> l = (List<?>) many.invoke(r, i, Math.min(6, end - i)); for (int j = 0; j < l.size(); j++) { Bitmap b = (Bitmap) l.get(j); if ((i + j) % step == 0) { b = small(b, longest); w = b.getWidth(); h = b.getHeight(); all.add(jpg(b)); } } } } catch (Exception e) { android.util.Log.w("RocksChat", "frame by frame didn't work", e); if (all.size() < 6) all.clear(); } }
            if (all.isEmpty()) { ms = 125; for (long t = 0; t < Math.min(len, secs * 1000L); t += ms) { Bitmap b = r.getFrameAtTime(t * 1000, MediaMetadataRetriever.OPTION_CLOSEST); if (b == null) break; b = small(b, longest); w = b.getWidth(); h = b.getHeight(); all.add(jpg(b)); } }
        } finally { r.release(); }
        if (all.isEmpty()) throw new IOException("no picture in it"); try (DataOutputStream o = new DataOutputStream(new BufferedOutputStream(new FileOutputStream(out)))) { o.writeBytes("RCW1"); o.writeInt(w); o.writeInt(h); o.writeInt(all.size()); o.writeInt((int) ms); for (byte[] b : all) { o.writeInt(b.length); o.write(b); } }
    }
    static Bitmap small(Bitmap b, int longest) { float k = longest / (float) Math.max(b.getWidth(), b.getHeight()); if (k >= 1) return b; Bitmap s = Bitmap.createScaledBitmap(b, Math.round(b.getWidth() * k), Math.round(b.getHeight() * k), true); if (s != b) b.recycle(); return s; }
    static byte[] jpg(Bitmap b) { ByteArrayOutputStream o = new ByteArrayOutputStream(); b.compress(Bitmap.CompressFormat.JPEG, 82, o); return o.toByteArray(); }
}
