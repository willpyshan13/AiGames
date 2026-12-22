package com.aigames.magnetisland;

import android.app.Activity;
import android.app.AlertDialog;
import android.app.Application;
import android.app.Dialog;
import android.graphics.Color;
import android.graphics.PixelFormat;
import android.net.Uri;
import android.os.Bundle;
import android.view.KeyEvent;
import android.view.View;
import android.view.ViewGroup;
import android.view.Window;
import android.view.WindowManager;
import android.webkit.ConsoleMessage;
import android.webkit.JavascriptInterface;
import android.webkit.RenderProcessGoneDetail;
import android.webkit.WebChromeClient;
import android.webkit.WebResourceError;
import android.webkit.WebResourceRequest;
import android.webkit.WebResourceResponse;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.widget.FrameLayout;
import android.widget.Toast;
import java.io.ByteArrayInputStream;
import java.io.IOException;
import java.io.InputStream;
import java.lang.ref.WeakReference;
import java.util.Collections;

/** Full-screen WebView host above the existing Bevy NativeActivity. */
public final class WebGame {
    private static final String URL = "https://www.yikm.net/play?id=4275";
    private static final String GATEFRONT_HOST = "gatefront.offline";
    private static final String GATEFRONT_URL = "https://" + GATEFRONT_HOST + "/";
    private static WeakReference<Dialog> active = new WeakReference<>(null);

    public static void open(Activity activity) {
        activity.runOnUiThread(() -> {
            if (activity.isFinishing() || activity.isDestroyed()) return;
            Dialog previous = active.get();
            if (previous != null && previous.isShowing()) return;
            try {
                show(activity);
            } catch (RuntimeException error) {
                android.util.Log.e("WebGame", "Cannot open website", error);
                Toast.makeText(activity, "无法打开游戏网页，请检查系统 WebView。", Toast.LENGTH_LONG).show();
            }
        });
    }

    /** Launch the 100% offline bundled 「枪火军团 · GATEFRONT」 WebGL2 game. */
    public static void openGatefront(Activity activity) {
        activity.runOnUiThread(() -> {
            if (activity.isFinishing() || activity.isDestroyed()) return;
            Dialog previous = active.get();
            if (previous != null && previous.isShowing()) return;
            try {
                showOfflineGatefront(activity);
            } catch (RuntimeException error) {
                android.util.Log.e("WebGame", "Cannot open offline Gatefront", error);
                Toast.makeText(activity, "无法启动枪火军团，请检查系统 WebView。", Toast.LENGTH_LONG).show();
            }
        });
    }

    private static String mimeForPath(String path) {
        String lower = path.toLowerCase();
        if (lower.endsWith(".html") || lower.endsWith(".htm")) return "text/html";
        if (lower.endsWith(".js") || lower.endsWith(".mjs")) return "application/javascript";
        if (lower.endsWith(".css")) return "text/css";
        if (lower.endsWith(".webp")) return "image/webp";
        if (lower.endsWith(".png")) return "image/png";
        if (lower.endsWith(".jpg") || lower.endsWith(".jpeg")) return "image/jpeg";
        if (lower.endsWith(".svg")) return "image/svg+xml";
        if (lower.endsWith(".json")) return "application/json";
        return "application/octet-stream";
    }

    private static WebResourceResponse emptyResponse(int code, String reason) {
        return new WebResourceResponse("text/plain", "UTF-8", code, reason,
            Collections.emptyMap(), new ByteArrayInputStream(new byte[0]));
    }

    private static final class GatefrontBridge {
        private final Activity activity;
        private final Dialog dialog;
        GatefrontBridge(Activity activity, Dialog dialog) {
            this.activity = activity;
            this.dialog = dialog;
        }
        @JavascriptInterface
        public void exitToLibrary() {
            activity.runOnUiThread(() -> {
                if (dialog.isShowing()) dialog.dismiss();
            });
        }
    }

    private static void showOfflineGatefront(Activity activity) {
        android.util.Log.i("WebGame", "Opening offline Gatefront WebView");
        Dialog dialog = new Dialog(activity, android.R.style.Theme_Material_NoActionBar_Fullscreen);
        dialog.requestWindowFeature(Window.FEATURE_NO_TITLE);
        FrameLayout root = new FrameLayout(activity);
        root.setBackgroundColor(Color.parseColor("#071324"));
        WebView web = new WebView(activity);
        web.setBackgroundColor(Color.parseColor("#071324"));
        WebSettings settings = web.getSettings();
        settings.setJavaScriptEnabled(true);
        settings.setDomStorageEnabled(true);
        settings.setMediaPlaybackRequiresUserGesture(false);
        settings.setUseWideViewPort(true);
        settings.setLoadWithOverviewMode(true);
        settings.setAllowFileAccess(false);
        settings.setAllowContentAccess(false);
        settings.setBlockNetworkLoads(true);
        settings.setMixedContentMode(WebSettings.MIXED_CONTENT_NEVER_ALLOW);
        web.addJavascriptInterface(new GatefrontBridge(activity, dialog), "GatefrontHost");
        root.addView(web, new FrameLayout.LayoutParams(-1, -1));
        dialog.setContentView(root);

        web.setWebChromeClient(new WebChromeClient() {
            @Override
            public boolean onConsoleMessage(ConsoleMessage msg) {
                android.util.Log.w("WebGameJS", msg.messageLevel() + " [" + msg.sourceId() + ":" + msg.lineNumber() + "] " + msg.message());
                return false;
            }
        });
        web.setWebViewClient(new WebViewClient() {
            @Override
            public boolean shouldOverrideUrlLoading(WebView view, WebResourceRequest request) {
                Uri uri = request.getUrl();
                return !(uri != null && "https".equals(uri.getScheme()) && GATEFRONT_HOST.equals(uri.getHost()));
            }
            @Override
            public WebResourceResponse shouldInterceptRequest(WebView view, WebResourceRequest request) {
                Uri uri = request.getUrl();
                if (uri == null || !"https".equals(uri.getScheme()) || !GATEFRONT_HOST.equals(uri.getHost())) {
                    return emptyResponse(403, "Offline Only");
                }
                String path = uri.getPath();
                if (path == null || path.isEmpty() || "/".equals(path)) path = "/index.html";
                String rel = path.startsWith("/") ? path.substring(1) : path;
                if (rel.contains("..") || rel.contains("\\") || rel.startsWith("/")) {
                    return emptyResponse(403, "Forbidden");
                }
                try {
                    InputStream stream = activity.getAssets().open("gatefront_web/" + rel);
                    String mime = mimeForPath(rel);
                    String enc = mime.startsWith("text/") || mime.contains("javascript") || mime.contains("json") || mime.contains("svg")
                        ? "UTF-8" : null;
                    return new WebResourceResponse(mime, enc, 200, "OK", Collections.emptyMap(), stream);
                } catch (IOException error) {
                    return emptyResponse(404, "Not Found");
                }
            }
            @Override
            public void onReceivedError(WebView view, WebResourceRequest request, WebResourceError error) {
                android.util.Log.e("WebGame", "WebView error (" + request.getUrl() + "): "
                    + error.getErrorCode() + " " + error.getDescription());
            }
            @Override
            public boolean onRenderProcessGone(WebView view, RenderProcessGoneDetail detail) {
                android.util.Log.e("WebGame", "WebView render process gone, crashed=" + detail.didCrash());
                if (dialog.isShowing()) dialog.dismiss();
                return true;
            }
        });

        Application.ActivityLifecycleCallbacks lifecycle = new Application.ActivityLifecycleCallbacks() {
            public void onActivityPaused(Activity a) { if (a == activity) web.onPause(); }
            public void onActivityResumed(Activity a) {
                if (a == activity) {
                    web.onResume();
                    immersive(dialog.getWindow());
                }
            }
            public void onActivityDestroyed(Activity a) { if (a == activity) dialog.dismiss(); }
            public void onActivityCreated(Activity a, Bundle b) {}
            public void onActivityStarted(Activity a) {}
            public void onActivityStopped(Activity a) {}
            public void onActivitySaveInstanceState(Activity a, Bundle b) {}
        };
        dialog.setOnKeyListener((d, key, event) -> {
            if (key != KeyEvent.KEYCODE_BACK) return false;
            if (event.getAction() == KeyEvent.ACTION_UP) {
                web.evaluateJavascript("window.__gatefrontBack ? window.__gatefrontBack() : 'exit'", value -> {
                    if (value == null || value.contains("exit")) {
                        if (dialog.isShowing()) dialog.dismiss();
                    }
                });
            }
            return true;
        });
        dialog.setOnDismissListener(d -> {
            activity.getApplication().unregisterActivityLifecycleCallbacks(lifecycle);
            web.stopLoading();
            web.onPause();
            root.removeView(web);
            web.destroy();
            active.clear();
        });
        activity.getApplication().registerActivityLifecycleCallbacks(lifecycle);
        Window window = dialog.getWindow();
        if (window != null) {
            window.setFormat(PixelFormat.OPAQUE);
            window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON
                | WindowManager.LayoutParams.FLAG_HARDWARE_ACCELERATED);
        }
        dialog.show();
        if (window != null) {
            window.setLayout(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT);
            immersive(window);
        }
        active = new WeakReference<>(dialog);
        web.loadUrl(GATEFRONT_URL);
    }

    private static void show(Activity activity) {
        Dialog dialog = new Dialog(activity, android.R.style.Theme_Material_NoActionBar_Fullscreen);
        dialog.requestWindowFeature(Window.FEATURE_NO_TITLE);
        FrameLayout root = new FrameLayout(activity);
        root.setBackgroundColor(Color.BLACK);
        WebView web = new WebView(activity);
        web.setBackgroundColor(Color.BLACK);
        WebSettings settings = web.getSettings();
        settings.setJavaScriptEnabled(true);
        settings.setDomStorageEnabled(true);
        settings.setUseWideViewPort(true);
        settings.setLoadWithOverviewMode(true);
        settings.setAllowFileAccess(false);
        settings.setAllowContentAccess(false);
        settings.setMixedContentMode(WebSettings.MIXED_CONTENT_NEVER_ALLOW);
        // No JavaScript bridge or page rewriting: use the site's own controls.
        FrameLayout.LayoutParams fill = new FrameLayout.LayoutParams(-1, -1);
        root.addView(web, fill);
        dialog.setContentView(root);
        final AlertDialog[] errorNotice = new AlertDialog[1];

        WebChromeClient chrome = new WebChromeClient() {
            private View customView;
            private CustomViewCallback callback;
            @Override public void onShowCustomView(View view, CustomViewCallback cb) {
                if (customView != null) { cb.onCustomViewHidden(); return; }
                customView = view;
                callback = cb;
                web.setVisibility(View.GONE);
                root.addView(view, new FrameLayout.LayoutParams(-1, -1));
                immersive(dialog.getWindow());
            }
            @Override public void onHideCustomView() {
                if (customView == null) return;
                root.removeView(customView);
                customView = null;
                web.setVisibility(View.VISIBLE);
                if (callback != null) callback.onCustomViewHidden();
                callback = null;
            }
        };
        web.setWebChromeClient(chrome);
        web.setWebViewClient(new WebViewClient() {
            private boolean showingError;
            @Override public boolean shouldOverrideUrlLoading(WebView view, WebResourceRequest request) {
                if (!request.isForMainFrame()) return false;
                Uri uri = request.getUrl();
                String host = uri.getHost();
                // Keep the game inside the app; do not launch ad destinations
                // or external app/payment schemes from this children's app.
                return !("https".equals(uri.getScheme()) && host != null
                    && (host.equals("yikm.net") || host.endsWith(".yikm.net")));
            }
            @Override public void onReceivedError(WebView view, WebResourceRequest request, WebResourceError error) {
                if (!request.isForMainFrame() || showingError || !dialog.isShowing()) return;
                showingError = true;
                AlertDialog notice = new AlertDialog.Builder(activity)
                    .setTitle("游戏网页暂时无法打开")
                    .setMessage("请检查网络连接后重试。")
                    .setPositiveButton("重试", (d, which) -> web.loadUrl(URL))
                    .setNegativeButton("返回游戏库", (d, which) -> dialog.dismiss())
                    .create();
                notice.setOnDismissListener(d -> showingError = false);
                errorNotice[0] = notice;
                notice.show();
            }
        });
        Application.ActivityLifecycleCallbacks lifecycle = new Application.ActivityLifecycleCallbacks() {
            public void onActivityPaused(Activity a) { if (a == activity) web.onPause(); }
            public void onActivityResumed(Activity a) {
                if (a == activity) {
                    web.onResume();
                    immersive(dialog.getWindow());
                }
            }
            public void onActivityDestroyed(Activity a) { if (a == activity) dialog.dismiss(); }
            public void onActivityCreated(Activity a, Bundle b) {}
            public void onActivityStarted(Activity a) {}
            public void onActivityStopped(Activity a) {}
            public void onActivitySaveInstanceState(Activity a, Bundle b) {}
        };
        dialog.setOnKeyListener((d, key, event) -> {
            if (key != KeyEvent.KEYCODE_BACK) return false;
            if (event.getAction() == KeyEvent.ACTION_UP) dialog.dismiss();
            return true;
        });
        dialog.setOnDismissListener(d -> {
            if (errorNotice[0] != null) errorNotice[0].dismiss();
            activity.getApplication().unregisterActivityLifecycleCallbacks(lifecycle);
            chrome.onHideCustomView();
            web.stopLoading();
            web.onPause();
            root.removeView(web);
            web.destroy();
            active.clear();
        });
        activity.getApplication().registerActivityLifecycleCallbacks(lifecycle);
        Window window = dialog.getWindow();
        if (window != null) {
            window.setFormat(PixelFormat.OPAQUE);
            window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON
                | WindowManager.LayoutParams.FLAG_HARDWARE_ACCELERATED);
        }
        dialog.show();
        if (window != null) {
            window.setLayout(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT);
            immersive(window);
        }
        active = new WeakReference<>(dialog);
        web.loadUrl(URL);
    }

    private static void immersive(Window window) {
        if (window == null) return;
        window.getDecorView().setSystemUiVisibility(View.SYSTEM_UI_FLAG_FULLSCREEN
            | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION | View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
            | View.SYSTEM_UI_FLAG_LAYOUT_STABLE | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
            | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION);
    }
}
