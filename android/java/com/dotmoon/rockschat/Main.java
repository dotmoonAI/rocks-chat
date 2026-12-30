package com.dotmoon.rockschat;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.*;
import android.graphics.*;
import android.os.*;
import android.security.keystore.*;
import android.text.*;
import android.util.Base64;
import android.view.*;
import android.view.inputmethod.*;
import android.widget.*;
import java.io.*;
import java.net.*;
import java.nio.charset.StandardCharsets;
import java.security.KeyStore;
import java.util.*;
import java.util.concurrent.ConcurrentHashMap;
import javax.crypto.*;
import javax.crypto.spec.GCMParameterSpec;

/** Only what Android insists on having in Java: the window, the text box, the locked keys and the internet. The app itself is Rust. */
public class Main extends Activity implements SurfaceHolder.Callback, View.OnTouchListener, TextWatcher {
    static native void start(Main me, String dir); static native void surface(Surface s, int w, int h); static native void gone(); static native void sleep(int on); static native void inset(float top, float bottom); static native void touch(int kind, float x, float y);
    static native void typed(String s); static native void enter(); static native void back(); static native void head(long job, int code, String headers); static native void line(long job, String s); static native void over(long job, int code, String body); static native void picked(int what, String file); static native void fresh(int n); static native void mode(int dark, int pt, int saver);
    private static final Map<Long, HttpURLConnection> OPEN = new ConcurrentHashMap<>(); private static final Set<Long> HALTED = Collections.newSetFromMap(new ConcurrentHashMap<Long, Boolean>());
    private final Handler ui = new Handler(Looper.getMainLooper()); private FrameLayout root; private EditText box; private int which = -1; private boolean wantKeys, keysUp, mute, ok; private float downY, k = 1; private SurfaceView view; private int seen;

    @Override protected void onCreate(Bundle b) {
        super.onCreate(b); final File crash = new File(getFilesDir(), "crash.txt");
        try { System.loadLibrary("rocks_chat"); ok = true; } catch (Throwable t) { say("Rocks Chat can't start on this phone", String.valueOf(t)); return; }
        Window w = getWindow(); w.setStatusBarColor(0); w.setNavigationBarColor(0);
        try { WindowManager.LayoutParams p = w.getAttributes(); p.getClass().getField("layoutInDisplayCutoutMode").setInt(p, 1); w.setAttributes(p); } catch (Throwable t) { /* older phone */ }
        try { w.getClass().getMethod("setNavigationBarContrastEnforced", boolean.class).invoke(w, false); } catch (Throwable t) { /* older phone */ }
        try { w.getClass().getMethod("setDecorFitsSystemWindows", boolean.class).invoke(w, false); } catch (Throwable t) { /* older phone */ }
        root = new FrameLayout(this); SurfaceView v = view = new SurfaceView(this); v.getHolder().addCallback(this); v.getHolder().setFormat(PixelFormat.RGBA_8888); v.setOnTouchListener(this); root.addView(v, new FrameLayout.LayoutParams(-1, -1));
        box = new EditText(this); box.setBackground(null); box.setPadding(0, 0, 0, 0); box.setIncludeFontPadding(false); box.setGravity(Gravity.CENTER_VERTICAL | Gravity.START); box.addTextChangedListener(this); box.setVisibility(View.INVISIBLE);
        box.setOnEditorActionListener(new TextView.OnEditorActionListener() { @Override public boolean onEditorAction(TextView t, int a, KeyEvent e) { if (which == 0) return false; if (e == null || e.getAction() == KeyEvent.ACTION_DOWN) enter(); return true; } });
        root.addView(box, new FrameLayout.LayoutParams(1, 1));
        root.setOnApplyWindowInsetsListener(new View.OnApplyWindowInsetsListener() { @Override public WindowInsets onApplyWindowInsets(View x, WindowInsets i) { int bottom = i.getSystemWindowInsetBottom(); keysUp = bottom > i.getStableInsetBottom() + 100; inset(i.getSystemWindowInsetTop() * k, bottom * k); seen = i.getSystemWindowInsetTop(); return i.consumeSystemWindowInsets(); } });
        setContentView(root); start(this, getFilesDir().getAbsolutePath()); mood(); bars(true); now = this;
        if (crash.exists()) { String s = read(crash); crash.delete(); say("It crashed last time", s); }
    }
    private void say(final String title, final String text) { new AlertDialog.Builder(this).setTitle(title).setMessage(text).setPositiveButton("OK", null).setNeutralButton("Copy", new DialogInterface.OnClickListener() { @Override public void onClick(DialogInterface d, int n) { copy(title + "\n" + text); } }).show(); }
    private static String read(File f) { try (InputStream i = new FileInputStream(f)) { return all(i); } catch (IOException e) { return ""; } }
    private static String all(InputStream i) throws IOException { ByteArrayOutputStream o = new ByteArrayOutputStream(); byte[] b = new byte[16384]; int n; while ((n = i.read(b)) > 0) o.write(b, 0, n); return new String(o.toByteArray(), StandardCharsets.UTF_8); }
    @Override protected void onPause() { super.onPause(); if (ok) sleep(1); }
    @Override protected void onResume() { super.onResume(); if (ok) { mood(); sleep(0); } }
    @Override public void onConfigurationChanged(android.content.res.Configuration c) { super.onConfigurationChanged(c); if (ok) mood(); }
    @Override protected void onNewIntent(Intent i) { super.onNewIntent(i); setIntent(i); }
    /** Dark or light, Portuguese or not, saving battery or not. */
    private void mood() { int n = getResources().getConfiguration().uiMode & android.content.res.Configuration.UI_MODE_NIGHT_MASK; mode(n == android.content.res.Configuration.UI_MODE_NIGHT_YES ? 1 : 0, "pt".equals(getResources().getConfiguration().locale.getLanguage()) ? 1 : 0, ((PowerManager) getSystemService(POWER_SERVICE)).isPowerSaveMode() ? 1 : 0); }
    @Override public void onBackPressed() { if (ok) back(); else super.onBackPressed(); }
    @Override public void surfaceCreated(SurfaceHolder h) { }
    @Override public void surfaceChanged(SurfaceHolder h, int f, int w, int hh) { float now = view.getWidth() > 0 ? w / (float) view.getWidth() : 1; if (now != k) { k = now; root.requestApplyInsets(); } surface(h.getSurface(), w, hh); }
    @Override public void surfaceDestroyed(SurfaceHolder h) { gone(); }
    @Override public boolean onTouch(View v, MotionEvent e) { int a = e.getActionMasked(); if (e.getPointerId(e.getActionIndex()) != 0 && a != MotionEvent.ACTION_MOVE) return true; if (a > 3) return true; if (a == 0) downY = e.getY(); if (a == 2 && keysUp && e.getY() - downY > 130) { hide(); } touch(a, e.getX() * k, e.getY() * k); return true; }
    @Override public void beforeTextChanged(CharSequence s, int a, int b, int c) { } @Override public void onTextChanged(CharSequence s, int a, int b, int c) { }
    @Override public void afterTextChanged(Editable s) { if (!mute) typed(s.toString()); }
    private void hide() { ((InputMethodManager) getSystemService(INPUT_METHOD_SERVICE)).hideSoftInputFromWindow(box.getWindowToken(), 0); }
    private void show() { wantKeys = false; box.requestFocus(); box.postDelayed(new Runnable() { @Override public void run() { ((InputMethodManager) getSystemService(INPUT_METHOD_SERVICE)).showSoftInput(box, 0); } }, 60); }

    // ---- called from Rust, on its own thread
    void field(final int id, final float x, final float y, final float w, final float h, final float size, final boolean white, final String hint, final boolean secret, final int lines) { ui.post(new Runnable() { @Override public void run() {
        if (id == 255) { which = -1; box.setVisibility(View.INVISIBLE); return; }
        if (id != which) { which = id; mute = true; int t = InputType.TYPE_CLASS_TEXT;
            if (secret) t |= InputType.TYPE_TEXT_VARIATION_PASSWORD | InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS; else if (lines > 1) t |= InputType.TYPE_TEXT_FLAG_CAP_SENTENCES | InputType.TYPE_TEXT_FLAG_AUTO_CORRECT | InputType.TYPE_TEXT_FLAG_MULTI_LINE; else if (id == 10 || id == 11) t |= InputType.TYPE_TEXT_VARIATION_URI | InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS; else if (id == 7 || id == 9) t |= InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS; else t |= InputType.TYPE_TEXT_FLAG_CAP_WORDS;
            box.setInputType(t); box.setSingleLine(lines == 1); box.setTransformationMethod(secret ? android.text.method.PasswordTransformationMethod.getInstance() : lines == 1 ? android.text.method.SingleLineTransformationMethod.getInstance() : null); box.setMaxLines(lines); box.setImeOptions((lines == 1 ? EditorInfo.IME_ACTION_NEXT : EditorInfo.IME_ACTION_NONE) | EditorInfo.IME_FLAG_NO_EXTRACT_UI | EditorInfo.IME_FLAG_NO_FULLSCREEN);
            box.setTypeface(Typeface.createFromAsset(getAssets(), "Inter-Regular.otf")); box.setTextSize(android.util.TypedValue.COMPLEX_UNIT_PX, size / k); Paint.FontMetricsInt m = box.getPaint().getFontMetricsInt(); box.setLineSpacing(size / k * 22f / 17f - (m.descent - m.ascent), 1f); mute = false; }
        int c = white ? 0xffffffff : 0xff120d19; box.setTextColor(c); box.setHintTextColor((c & 0xffffff) | 0xb4000000); box.setHint(hint);
        FrameLayout.LayoutParams p = (FrameLayout.LayoutParams) box.getLayoutParams(); p.leftMargin = Math.round(x / k); p.topMargin = Math.round(y / k); p.width = Math.round(w / k); p.height = Math.round(h / k); box.setLayoutParams(p); box.setVisibility(View.VISIBLE); if (wantKeys) show();
    } }); }
    void clear() { ui.post(new Runnable() { @Override public void run() { mute = true; box.setText(""); mute = false; } }); }
    void keys(final boolean up) { ui.post(new Runnable() { @Override public void run() { if (!up) { wantKeys = false; hide(); } else if (box.getVisibility() == View.VISIBLE) show(); else wantKeys = true; } }); }
    void buzz() { ui.post(new Runnable() { @Override public void run() { root.performHapticFeedback(HapticFeedbackConstants.LONG_PRESS); } }); }
    void leave() { ui.post(new Runnable() { @Override public void run() { moveTaskToBack(true); } }); }
    void copy(final String s) { ui.post(new Runnable() { @Override public void run() { ((android.content.ClipboardManager) getSystemService(CLIPBOARD_SERVICE)).setPrimaryClip(ClipData.newPlainText("Rocks Chat", s)); } }); }
    void trouble(final String s) { ui.post(new Runnable() { @Override public void run() { say("Rocks Chat can't draw on this phone", s); } }); }
    void bars(final boolean white) { ui.post(new Runnable() { @Override public void run() { root.setSystemUiVisibility(View.SYSTEM_UI_FLAG_LAYOUT_STABLE | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION | (white ? 0 : View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR)); } }); }

    void fill(final String s) { ui.post(new Runnable() { @Override public void run() { mute = false; box.setText(s); box.setSelection(box.length()); } }); }
    /** A phone that can't keep up draws a slightly smaller picture. */
    void shrink() { ui.post(new Runnable() { @Override public void run() { if (view.getWidth() > 0) view.getHolder().setFixedSize(Math.round(view.getWidth() * 0.8f), Math.round(view.getHeight() * 0.8f)); } }); }
    void open(final String url) { ui.post(new Runnable() { @Override public void run() { try { startActivity(new Intent(Intent.ACTION_VIEW, android.net.Uri.parse(url)).addCategory(Intent.CATEGORY_BROWSABLE)); } catch (ActivityNotFoundException e) { say("Rocks Chat", "This phone has no browser."); } } }); }
    void wipe() { getSharedPreferences("locked", MODE_PRIVATE).edit().clear().commit(); }
    String clock(long at) { Date d = new Date(at * 1000); long ago = System.currentTimeMillis() - d.getTime(); String t = android.text.format.DateFormat.getTimeFormat(this).format(d); if (android.text.format.DateUtils.isToday(d.getTime())) return t; Locale l = getResources().getConfiguration().locale; if (Math.abs(ago) < 6L * 86400000) return new java.text.SimpleDateFormat("EEE", l).format(d) + " " + t; return android.text.format.DateFormat.getDateFormat(this).format(d); }

    // ---- pictures from the phone's own picker
    void pick(final int what) { ui.post(new Runnable() { @Override public void run() { Intent i = new Intent(Intent.ACTION_GET_CONTENT); i.addCategory(Intent.CATEGORY_OPENABLE); if (what == 3) i.setType("image/*"); else { i.setType("*/*"); i.putExtra(Intent.EXTRA_MIME_TYPES, new String[]{"image/*", "video/*"}); } try { startActivityForResult(i, 100 + what); } catch (ActivityNotFoundException e) { say("Rocks Chat", "This phone has no photo picker."); } } }); }
    @Override protected void onActivityResult(final int code, int result, Intent d) { if (code < 100 || code > 103 || result != RESULT_OK || d == null || d.getData() == null) return; final android.net.Uri u = d.getData(); new Thread(new Runnable() { @Override public void run() { String f = ""; try { f = Pick.take(Main.this, u, code - 100); } catch (Throwable t) { android.util.Log.w("RocksChat", "that file didn't open", t); } picked(code - 100, f); } }).start(); }

    // ---- a newer version
    void update(final String url, final String sha) { ui.post(new Runnable() { @Override public void run() {
        try { if (Build.VERSION.SDK_INT >= 26 && !(Boolean) android.content.pm.PackageManager.class.getMethod("canRequestPackageInstalls").invoke(getPackageManager())) { fresh(-2); startActivity(new Intent("android.settings.MANAGE_UNKNOWN_APP_SOURCES", android.net.Uri.parse("package:" + getPackageName()))); return; } } catch (Exception e) { android.util.Log.w("RocksChat", "no way to ask", e); }
        new Thread(new Runnable() { @Override public void run() { try { Fetch.go(Main.this, url, sha); fresh(101); } catch (Throwable t) { android.util.Log.w("RocksChat", "update", t); fresh(-1); } } }).start(); } }); }
    /** The installer answers here: it wants the person to say yes, or it went wrong. */
    static Main now;
    void installed(Intent i) { int s = i.getIntExtra(android.content.pm.PackageInstaller.EXTRA_STATUS, 99); if (s == android.content.pm.PackageInstaller.STATUS_PENDING_USER_ACTION) { Intent ask = i.getParcelableExtra(Intent.EXTRA_INTENT); if (ask != null) startActivity(ask); } else if (s > 0 && s != android.content.pm.PackageInstaller.STATUS_FAILURE_ABORTED && s != 99) say("Rocks Chat", String.valueOf(i.getStringExtra(android.content.pm.PackageInstaller.EXTRA_STATUS_MESSAGE))); }

    /** API keys: encrypted with a key that never leaves the phone's Keystore. A null value reads. */
    String key(String slot, String value) throws Exception {
        SharedPreferences p = getSharedPreferences("locked", MODE_PRIVATE); KeyStore ks = KeyStore.getInstance("AndroidKeyStore"); ks.load(null); SecretKey k = (SecretKey) ks.getKey("rocks", null);
        if (value == null) { String s = p.getString(slot, null); if (s == null || k == null) return null; try { byte[] b = Base64.decode(s, Base64.NO_WRAP); Cipher c = Cipher.getInstance("AES/GCM/NoPadding"); c.init(Cipher.DECRYPT_MODE, k, new GCMParameterSpec(128, b, 0, 12)); return new String(c.doFinal(b, 12, b.length - 12), StandardCharsets.UTF_8); } catch (java.security.GeneralSecurityException e) { return null; } }
        if (k == null) { KeyGenerator g = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore"); g.init(new KeyGenParameterSpec.Builder("rocks", KeyProperties.PURPOSE_ENCRYPT | KeyProperties.PURPOSE_DECRYPT).setBlockModes(KeyProperties.BLOCK_MODE_GCM).setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE).setKeySize(256).build()); k = g.generateKey(); }
        Cipher c = Cipher.getInstance("AES/GCM/NoPadding"); c.init(Cipher.ENCRYPT_MODE, k); byte[] iv = c.getIV(), t = c.doFinal(value.getBytes(StandardCharsets.UTF_8)), all = Arrays.copyOf(iv, iv.length + t.length); System.arraycopy(t, 0, all, iv.length, t.length); p.edit().putString(slot, Base64.encodeToString(all, Base64.NO_WRAP)).commit(); return null;
    }
    void halt(long job) { HALTED.add(job); final HttpURLConnection c = OPEN.remove(job); if (c != null) new Thread(new Runnable() { @Override public void run() { c.disconnect(); } }).start(); }
    void net(final long job, final String url, final String headers, final String body) { new Thread(new Runnable() { @Override public void run() { Net.go(job, url, headers, body, OPEN, HALTED); } }).start(); }
}
