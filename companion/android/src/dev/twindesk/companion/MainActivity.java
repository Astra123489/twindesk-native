package dev.twindesk.companion;

import android.Manifest;
import android.app.Activity;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.os.Build;
import android.os.Bundle;
import android.provider.Settings;
import android.text.InputType;
import android.view.ViewGroup;
import android.widget.Button;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.TextView;

/** Tiny companion UI: computer address + pairing code, connect, status, permission shortcuts. */
public class MainActivity extends Activity {
    private EditText host;
    private EditText code;
    private TextView status;
    private BroadcastReceiver receiver;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        LinearLayout root = new LinearLayout(this);
        root.setOrientation(LinearLayout.VERTICAL);
        int pad = (int) (20 * getResources().getDisplayMetrics().density);
        root.setPadding(pad, pad, pad, pad);

        TextView title = new TextView(this);
        title.setText("TwinDesk Companion");
        title.setTextSize(22);
        root.addView(title);

        TextView hint = new TextView(this);
        hint.setText("Enter this computer's address and the pairing code shown on its Android overview page.");
        hint.setPadding(0, pad / 2, 0, pad / 2);
        root.addView(hint);

        host = new EditText(this);
        host.setHint("192.168.1.20:47830");
        host.setInputType(InputType.TYPE_CLASS_TEXT);
        host.setText(getSharedPreferences("hub", MODE_PRIVATE).getString("host", ""));
        root.addView(host, new LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT));

        code = new EditText(this);
        code.setHint("6-digit pairing code (leave empty once paired)");
        code.setInputType(InputType.TYPE_CLASS_NUMBER);
        root.addView(code, new LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT));

        Button connect = new Button(this);
        connect.setText("Connect");
        connect.setOnClickListener(v -> {
            String h = host.getText().toString().trim();
            String c = code.getText().toString().trim();
            getSharedPreferences("hub", MODE_PRIVATE).edit().putString("host", h).apply();
            Intent i = new Intent(this, HubService.class).putExtra("host", h).putExtra("code", c);
            if (Build.VERSION.SDK_INT >= 26) startForegroundService(i); else startService(i);
            status.setText("Starting...");
        });
        root.addView(connect);

        Button access = new Button(this);
        access.setText("Notification access settings");
        access.setOnClickListener(v -> startActivity(new Intent(Settings.ACTION_NOTIFICATION_LISTENER_SETTINGS)));
        root.addView(access);

        Button perms = new Button(this);
        perms.setText("Grant notifications + SMS permissions");
        perms.setOnClickListener(v -> {
            if (Build.VERSION.SDK_INT >= 33) requestPermissions(new String[]{Manifest.permission.POST_NOTIFICATIONS, Manifest.permission.SEND_SMS}, 1);
            else requestPermissions(new String[]{Manifest.permission.SEND_SMS}, 1);
        });
        root.addView(perms);

        status = new TextView(this);
        status.setTextSize(16);
        status.setPadding(0, pad / 2, 0, 0);
        status.setText("Idle");
        root.addView(status);

        setContentView(root);
        // adb / deep-link start: am start -n dev.twindesk.companion/.MainActivity --es host ip:47830 --es code 123456
        Intent launch = getIntent();
        String ih = launch != null ? launch.getStringExtra("host") : null;
        if (ih != null && !ih.trim().isEmpty()) {
            host.setText(ih.trim());
            String ic = launch.getStringExtra("code");
            code.setText(ic == null ? "" : ic.trim());
            connect.performClick();
        }
        receiver = new BroadcastReceiver() {
            @Override
            public void onReceive(Context context, Intent intent) {
                status.setText(intent.getStringExtra("state"));
            }
        };
    }

    @Override
    protected void onStart() {
        super.onStart();
        IntentFilter f = new IntentFilter(HubService.STATE_ACTION);
        if (Build.VERSION.SDK_INT >= 33) registerReceiver(receiver, f, Context.RECEIVER_NOT_EXPORTED); else registerReceiver(receiver, f);
    }

    @Override
    protected void onStop() {
        super.onStop();
        try {
            unregisterReceiver(receiver);
        } catch (Exception ignored) {
        }
    }
}
