package dev.twindesk.companion;

import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.Service;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.os.Build;
import android.os.IBinder;
import android.telephony.SmsManager;

import org.json.JSONObject;

import java.io.BufferedReader;
import java.io.BufferedWriter;
import java.io.InputStreamReader;
import java.io.OutputStreamWriter;
import java.net.InetSocketAddress;
import java.net.Socket;
import java.security.SecureRandom;
import java.security.cert.X509Certificate;

import javax.net.ssl.SSLContext;
import javax.net.ssl.SSLSocket;
import javax.net.ssl.TrustManager;
import javax.net.ssl.X509TrustManager;

/** Foreground service holding the TLS link to the computer's TwinDesk phone hub. */
public class HubService extends Service {
    public static volatile HubService instance;
    static final String CH = "hub";
    static final String STATE_ACTION = "dev.twindesk.companion.STATE";
    private Thread thread;
    private volatile boolean running;
    private volatile boolean authed;
    private volatile Socket socket;
    private BufferedWriter writer;
    private final Object wlock = new Object();

    @Override
    public void onCreate() {
        super.onCreate();
        instance = this;
    }

    @Override
    public int onStartCommand(Intent intent, int flags, int startId) {
        String host = intent != null ? intent.getStringExtra("host") : null;
        String code = intent != null ? intent.getStringExtra("code") : null;
        if (host == null || host.trim().isEmpty()) {
            stopSelf();
            return START_NOT_STICKY;
        }
        NotificationManager nm = getSystemService(NotificationManager.class);
        if (Build.VERSION.SDK_INT >= 26) {
            nm.createNotificationChannel(new NotificationChannel(CH, "TwinDesk hub", NotificationManager.IMPORTANCE_LOW));
        }
        Notification n = new Notification.Builder(this, CH)
                .setContentTitle("TwinDesk Companion")
                .setContentText("Hub: " + host.trim())
                .setSmallIcon(android.R.drawable.stat_sys_data_bluetooth)
                .build();
        startForeground(1, n);
        running = false;
        try {
            if (socket != null) socket.close();
        } catch (Exception ignored) {
        }
        final String h = host.trim();
        final String c = code == null ? "" : code.trim();
        running = true;
        thread = new Thread(() -> runHub(h, c), "hub");
        thread.start();
        return START_STICKY;
    }

    @Override
    public void onDestroy() {
        running = false;
        try {
            if (socket != null) socket.close();
        } catch (Exception ignored) {
        }
        instance = null;
        super.onDestroy();
    }

    @Override
    public IBinder onBind(Intent intent) {
        return null;
    }

    private void runHub(String host, String code) {
        while (running) {
            try {
                String[] hp = host.split(":");
                String h = hp[0];
                int p = hp.length > 1 ? Integer.parseInt(hp[1].trim()) : 47830;
                SSLContext sc = SSLContext.getInstance("TLS");
                sc.init(null, new TrustManager[]{new X509TrustManager() {
                    public void checkClientTrusted(X509Certificate[] c, String a) {
                    }

                    public void checkServerTrusted(X509Certificate[] c, String a) {
                    }

                    public X509Certificate[] getAcceptedIssuers() {
                        return new X509Certificate[0];
                    }
                }}, new SecureRandom());
                SSLSocket s = (SSLSocket) sc.getSocketFactory().createSocket();
                s.connect(new InetSocketAddress(h, p), 8000);
                socket = s;
                authed = false;
                BufferedReader r = new BufferedReader(new InputStreamReader(s.getInputStream(), "UTF-8"));
                writer = new BufferedWriter(new OutputStreamWriter(s.getOutputStream(), "UTF-8"));
                String device = (Build.MANUFACTURER + " " + Build.MODEL).trim();
                if (!code.isEmpty()) {
                    send(new JSONObject().put("t", "pair").put("code", code).put("device", device));
                } else {
                    String tok = getSharedPreferences("hub", MODE_PRIVATE).getString("token", "");
                    if (tok.isEmpty()) {
                        notifyState("Not paired - enter the pairing code");
                        Thread.sleep(3000);
                        continue;
                    }
                    send(new JSONObject().put("t", "hello").put("token", tok).put("device", device));
                }
                notifyState("Connecting...");
                String line;
                while (running && (line = r.readLine()) != null) {
                    JSONObject o = new JSONObject(line);
                    String t = o.optString("t");
                    if (t.equals("paired")) {
                        String token = o.optString("token");
                        getSharedPreferences("hub", MODE_PRIVATE).edit().putString("token", token).apply();
                        authed = true;
                        notifyState("Paired");
                    } else if (t.equals("welcome")) {
                        authed = true;
                        notifyState("Connected");
                    } else if (t.equals("error")) {
                        notifyState("Error: " + o.optString("error"));
                    } else if (t.equals("sms")) {
                        handleSms(o.optString("id"), o.optString("to"), o.optString("text"));
                    }
                }
            } catch (Exception e) {
                notifyState("Offline: " + e.getMessage());
            }
            if (running) {
                try {
                    Thread.sleep(3000);
                } catch (InterruptedException e) {
                    break;
                }
            }
        }
    }

    private void notifyState(String s) {
        Intent i = new Intent(STATE_ACTION).setPackage(getPackageName()).putExtra("state", s);
        sendBroadcast(i);
    }

    private void send(JSONObject o) throws Exception {
        synchronized (wlock) {
            writer.write(o.toString());
            writer.write("\n");
            writer.flush();
        }
    }

    /** Called by NotifListener for every posted phone notification. */
    public void sendNotif(String app, String title, String text) {
        if (!authed || writer == null) return;
        try {
            send(new JSONObject().put("t", "notif").put("app", app).put("title", title).put("text", text));
        } catch (Exception ignored) {
        }
    }

    @SuppressWarnings("deprecation")
    private void handleSms(String id, String to, String text) {
        boolean ok = false;
        String err = "";
        try {
            if (checkSelfPermission(android.Manifest.permission.SEND_SMS) != PackageManager.PERMISSION_GRANTED) {
                err = "SEND_SMS permission not granted";
            } else {
                SmsManager sm = SmsManager.getDefault();
                if (sm == null) {
                    err = "no SMS service on this device";
                } else {
                    sm.sendTextMessage(to, null, text, null, null);
                    ok = true;
                }
            }
        } catch (Exception e) {
            err = String.valueOf(e.getMessage());
        }
        try {
            send(new JSONObject().put("t", "sms_result").put("id", id).put("ok", ok).put("error", err));
        } catch (Exception ignored) {
        }
    }
}
