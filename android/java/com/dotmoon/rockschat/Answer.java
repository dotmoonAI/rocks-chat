package com.dotmoon.rockschat;

import android.content.*;

/** What Android's installer says about a new version. */
public class Answer extends BroadcastReceiver { @Override public void onReceive(Context c, Intent i) { if (Main.now != null) Main.now.installed(i); } }
