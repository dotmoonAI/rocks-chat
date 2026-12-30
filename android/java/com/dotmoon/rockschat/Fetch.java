package com.dotmoon.rockschat;

import android.app.PendingIntent;
import android.content.*;
import android.content.pm.PackageInstaller;
import java.io.*;
import java.net.*;
import java.security.MessageDigest;

/** Brings a new version down, checks that it is the very file that was announced, and hands it to Android, which asks the person and refuses anything not signed with our own key. */
class Fetch {
    static boolean ours(URL u) { String h = u.getHost(); return u.getProtocol().equals("https") && (h.equals("github.com") || h.endsWith(".githubusercontent.com")); }
    static void go(Context c, String url, String sha) throws Exception {
        File f = new File(c.getCacheDir(), "new.apk"); try { URL u = new URL(url); HttpURLConnection h = null; for (int hop = 0; ; hop++) { if (hop > 5 || !ours(u)) throw new IOException("led somewhere else"); h = (HttpURLConnection) u.openConnection(); h.setInstanceFollowRedirects(false); h.setConnectTimeout(20000); h.setReadTimeout(30000); int s = h.getResponseCode(); if (s >= 300 && s < 400) { u = new URL(u, h.getHeaderField("Location")); h.disconnect(); continue; } if (s != 200) throw new IOException("answer " + s); break; }
            MessageDigest d = MessageDigest.getInstance("SHA-256"); long size = h.getContentLength(), got = 0; int last = -1; try (InputStream i = h.getInputStream(); OutputStream o = new FileOutputStream(f)) { byte[] b = new byte[65536]; int n; while ((n = i.read(b)) > 0) { got += n; if (got > 200L << 20) throw new IOException("too big"); d.update(b, 0, n); o.write(b, 0, n); int p = size > 0 ? (int) (got * 100 / size) : 50; if (p != last) Main.fresh(last = p); } }
            StringBuilder x = new StringBuilder(); for (byte b : d.digest()) x.append(String.format("%02x", b)); if (!x.toString().equals(sha)) throw new IOException("not the file that was announced");
            PackageInstaller in = c.getPackageManager().getPackageInstaller(); PackageInstaller.SessionParams p = new PackageInstaller.SessionParams(PackageInstaller.SessionParams.MODE_FULL_INSTALL); p.setAppPackageName(c.getPackageName()); int id = in.createSession(p); try (PackageInstaller.Session s = in.openSession(id)) { try (OutputStream o = s.openWrite("app", 0, f.length()); InputStream i = new FileInputStream(f)) { byte[] b = new byte[65536]; int n; while ((n = i.read(b)) > 0) o.write(b, 0, n); s.fsync(o); }
                int mutable = android.os.Build.VERSION.SDK_INT >= 31 ? 1 << 25 : 0; s.commit(PendingIntent.getBroadcast(c, id, new Intent(c, Answer.class), PendingIntent.FLAG_UPDATE_CURRENT | mutable).getIntentSender()); }
        } finally { f.delete(); }
    }
}
