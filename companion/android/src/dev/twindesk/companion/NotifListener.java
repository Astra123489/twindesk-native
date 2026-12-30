package dev.twindesk.companion;

import android.app.Notification;
import android.service.notification.NotificationListenerService;
import android.service.notification.StatusBarNotification;

/** Forwards phone notifications to the connected computer through HubService. */
public class NotifListener extends NotificationListenerService {
    @Override
    public void onNotificationPosted(StatusBarNotification sbn) {
        HubService h = HubService.instance;
        if (h == null || sbn == null) return;
        if (sbn.getPackageName().equals(getPackageName())) return;
        Notification n = sbn.getNotification();
        if (n == null || n.extras == null) return;
        CharSequence title = n.extras.getCharSequence(Notification.EXTRA_TITLE);
        CharSequence text = n.extras.getCharSequence(Notification.EXTRA_TEXT);
        if ((title == null || title.length() == 0) && (text == null || text.length() == 0)) return;
        h.sendNotif(sbn.getPackageName(), title == null ? "" : title.toString(), text == null ? "" : text.toString());
    }
}
