package com.dotmoon.rockschat;

import java.io.*;
import java.net.*;
import java.nio.charset.StandardCharsets;
import java.util.*;

/** One request. Streams come back line by line, everything else in one piece. */
class Net {
    /** Plain http is only for a computer at home, never for the internet. */
    static boolean near(String h) { if (h.equals("localhost") || h.endsWith(".local") || h.endsWith(".lan") || h.endsWith(".home") || h.matches("[A-Za-z0-9-]+")) return true; if (!h.matches("\\d{1,3}(\\.\\d{1,3}){3}")) return false; String[] p = h.split("\\."); int a = Integer.parseInt(p[0]), b = Integer.parseInt(p[1]); return a == 127 || a == 10 || a == 192 && b == 168 || a == 172 && b >= 16 && b < 32 || a == 169 && b == 254 || a == 100 && b >= 64 && b < 128; }
    static void go(long job, String url, String headers, String body, Map<Long, HttpURLConnection> open, Set<Long> halted) {
        int code = 0; String end = "";
        try {
            URL u = new URL(url); if (u.getProtocol().equals("http") && !near(u.getHost())) throw new IOException("not without https"); HttpURLConnection c = (HttpURLConnection) u.openConnection(); open.put(job, c); c.setConnectTimeout(20000); c.setReadTimeout(180000); c.setInstanceFollowRedirects(false); c.setUseCaches(false);
            String[] h = headers.split("\n"); for (int i = 0; i + 1 < h.length; i += 2) c.setRequestProperty(h[i], h[i + 1]);
            if (!body.isEmpty()) { byte[] b = body.getBytes(StandardCharsets.UTF_8); c.setRequestMethod("POST"); c.setDoOutput(true); c.setFixedLengthStreamingMode(b.length); try (OutputStream o = c.getOutputStream()) { o.write(b); } }
            int got = c.getResponseCode(); StringBuilder s = new StringBuilder(); for (Map.Entry<String, List<String>> e : c.getHeaderFields().entrySet()) if (e.getKey() != null && !e.getValue().isEmpty()) s.append(e.getKey()).append('\n').append(e.getValue().get(0).replace('\n', ' ')).append('\n');
            Main.head(job, got, s.toString()); InputStream in = got >= 400 ? c.getErrorStream() : c.getInputStream(); String type = c.getContentType();
            if (in != null) try (BufferedReader r = new BufferedReader(new InputStreamReader(in, StandardCharsets.UTF_8))) { String l; if (got < 400 && type != null && type.contains("event-stream")) { while (!halted.contains(job) && (l = r.readLine()) != null) if (!l.isEmpty()) Main.line(job, l); } else { StringBuilder t = new StringBuilder(); while ((l = r.readLine()) != null) t.append(l).append('\n'); end = t.toString(); } }
            code = got;
        } catch (Exception e) { code = 0; }
        open.remove(job); if (!halted.remove(job)) Main.over(job, code, end);
    }
}
