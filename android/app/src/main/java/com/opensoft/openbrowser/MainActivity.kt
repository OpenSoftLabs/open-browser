package com.opensoft.openbrowser

import android.annotation.SuppressLint
import android.content.Context
import android.graphics.Bitmap
import android.net.Uri
import android.os.Bundle
import android.view.View
import android.view.inputmethod.EditorInfo
import android.view.inputmethod.InputMethodManager
import android.webkit.JavascriptInterface
import android.webkit.WebChromeClient
import android.webkit.WebResourceRequest
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.EditText
import android.widget.FrameLayout
import android.widget.ImageButton
import android.widget.ProgressBar
import android.widget.TextView
import android.widget.Toast
import androidx.activity.OnBackPressedCallback
import androidx.appcompat.app.AlertDialog
import androidx.appcompat.app.AppCompatActivity
import androidx.swiperefreshlayout.widget.SwipeRefreshLayout
import org.json.JSONArray
import org.json.JSONObject
import java.net.URLEncoder

data class BrowserTab(
    val id: Long,
    var title: String,
    var url: String,
    val webView: WebView
)

class MainActivity : AppCompatActivity() {

    private companion object {
        const val HOME_URL = "file:///android_asset/home.html"
        const val PREFS_NAME = "open_browser_prefs"
        const val KEY_BOOKMARKS = "bookmarks"
        const val KEY_HISTORY = "history"
    }

    private lateinit var omnibox: EditText
    private lateinit var securityBadge: TextView
    private lateinit var btnTabs: TextView
    private lateinit var btnBookmark: ImageButton
    private lateinit var progressBar: ProgressBar
    private lateinit var swipeRefresh: SwipeRefreshLayout
    private lateinit var webContainer: FrameLayout

    private val tabs = mutableListOf<BrowserTab>()
    private var activeIndex = 0
    private var nextTabId = 1L

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_main)

        omnibox = findViewById(R.id.omnibox)
        securityBadge = findViewById(R.id.securityBadge)
        btnTabs = findViewById(R.id.btnTabs)
        btnBookmark = findViewById(R.id.btnBookmark)
        progressBar = findViewById(R.id.progressBar)
        swipeRefresh = findViewById(R.id.swipeRefresh)
        webContainer = findViewById(R.id.webContainer)

        wireControls()

        val initialUrl = intent?.dataString ?: HOME_URL
        createNewTab(initialUrl)

        onBackPressedDispatcher.addCallback(this, object : OnBackPressedCallback(true) {
            override fun handleOnBackPressed() {
                val tab = currentTab()
                if (tab != null && tab.webView.canGoBack()) {
                    tab.webView.goBack()
                } else {
                    isEnabled = false
                    onBackPressedDispatcher.onBackPressed()
                }
            }
        })
    }

    private fun wireControls() {
        findViewById<ImageButton>(R.id.btnHome).setOnClickListener {
            loadInCurrentTab(HOME_URL)
        }
        findViewById<ImageButton>(R.id.btnBack).setOnClickListener {
            currentTab()?.webView?.takeIf { it.canGoBack() }?.goBack()
        }
        findViewById<ImageButton>(R.id.btnForward).setOnClickListener {
            currentTab()?.webView?.takeIf { it.canGoForward() }?.goForward()
        }
        findViewById<ImageButton>(R.id.btnReload).setOnClickListener {
            currentTab()?.webView?.reload()
        }
        findViewById<ImageButton>(R.id.btnBookmarksList).setOnClickListener {
            showBookmarksDialog()
        }
        findViewById<ImageButton>(R.id.btnMenu).setOnClickListener {
            showMenuDialog()
        }
        btnBookmark.setOnClickListener {
            toggleBookmark()
        }
        btnTabs.setOnClickListener {
            showTabsDialog()
        }

        swipeRefresh.setOnRefreshListener {
            currentTab()?.webView?.reload()
        }

        omnibox.setOnEditorActionListener { _, actionId, _ ->
            if (actionId == EditorInfo.IME_ACTION_GO || actionId == EditorInfo.IME_ACTION_DONE) {
                val input = omnibox.text.toString().trim()
                hideKeyboard()
                omnibox.clearFocus()
                loadInCurrentTab(resolveInput(input))
                true
            } else {
                false
            }
        }
    }

    @SuppressLint("SetJavaScriptEnabled")
    private fun createNewTab(url: String): BrowserTab {
        val wv = WebView(this).apply {
            settings.javaScriptEnabled = true
            settings.domStorageEnabled = true
            settings.databaseEnabled = true
            settings.loadWithOverviewMode = true
            settings.useWideViewPort = true
            settings.builtInZoomControls = true
            settings.displayZoomControls = false
            settings.setSupportZoom(true)
            settings.userAgentString = "${settings.userAgentString} OpenBrowser/1.0"
            setBackgroundColor(0xFF0B0D10.toInt())
        }

        val tab = BrowserTab(nextTabId++, "Open Browser", url, wv)

        wv.addJavascriptInterface(object {
            @JavascriptInterface
            fun navigate(query: String) {
                runOnUiThread { loadInCurrentTab(resolveInput(query)) }
            }
        }, "OpenBrowser")

        wv.webViewClient = object : WebViewClient() {
            override fun shouldOverrideUrlLoading(view: WebView?, request: WebResourceRequest?): Boolean {
                val next = request?.url?.toString() ?: return false
                return !(next.startsWith("http://") || next.startsWith("https://") || next.startsWith("file://"))
            }

            override fun onPageStarted(view: WebView?, url: String?, favicon: Bitmap?) {
                if (url != null) tab.url = url
                if (currentTab()?.id == tab.id) {
                    progressBar.visibility = View.VISIBLE
                    syncChrome(tab)
                }
            }

            override fun onPageFinished(view: WebView?, url: String?) {
                swipeRefresh.isRefreshing = false
                if (url != null) {
                    tab.url = url
                    recordHistory(tab.title, url)
                }
                if (currentTab()?.id == tab.id) {
                    progressBar.visibility = View.GONE
                    syncChrome(tab)
                }
            }
        }

        wv.webChromeClient = object : WebChromeClient() {
            override fun onProgressChanged(view: WebView?, newProgress: Int) {
                if (currentTab()?.id == tab.id) {
                    progressBar.progress = newProgress
                    progressBar.visibility = if (newProgress in 1..99) View.VISIBLE else View.GONE
                }
            }

            override fun onReceivedTitle(view: WebView?, title: String?) {
                if (!title.isNullOrBlank()) tab.title = title
                if (currentTab()?.id == tab.id) syncChrome(tab)
            }
        }

        tabs.add(tab)
        webContainer.addView(wv, FrameLayout.LayoutParams.MATCH_PARENT, FrameLayout.LayoutParams.MATCH_PARENT)
        switchToTab(tabs.lastIndex)
        wv.loadUrl(url)
        return tab
    }

    private fun switchToTab(index: Int) {
        if (index !in tabs.indices) return
        activeIndex = index
        tabs.forEachIndexed { i, t ->
            t.webView.visibility = if (i == activeIndex) View.VISIBLE else View.GONE
        }
        btnTabs.text = tabs.size.toString()
        syncChrome(tabs[activeIndex])
    }

    private fun currentTab(): BrowserTab? = tabs.getOrNull(activeIndex)

    private fun loadInCurrentTab(url: String) {
        val tab = currentTab() ?: return
        tab.url = url
        tab.webView.loadUrl(url)
        syncChrome(tab)
    }

    private fun syncChrome(tab: BrowserTab) {
        if (!omnibox.hasFocus()) {
            omnibox.setText(if (tab.url == HOME_URL) "" else tab.url)
        }
        securityBadge.text = when {
            tab.url.startsWith("https://") -> "🔒"
            tab.url == HOME_URL -> "◎"
            else -> "⚠"
        }
        val bookmarked = isBookmarked(tab.url)
        btnBookmark.setImageResource(
            if (bookmarked) android.R.drawable.btn_star_big_on else android.R.drawable.btn_star_big_off
        )
        btnTabs.text = tabs.size.toString()
    }

    private fun resolveInput(raw: String): String {
        val s = raw.trim()
        if (s.isEmpty()) return HOME_URL
        if (s.startsWith("http://") || s.startsWith("https://") || s.startsWith("file://")) return s
        if (!s.contains(" ") && s.contains(".")) return "https://$s"
        return "https://www.google.com/search?q=${URLEncoder.encode(s, "UTF-8")}"
    }

    private fun showTabsDialog() {
        val labels = tabs.map { "${it.title}\n${if (it.url == HOME_URL) "Home" else it.url}" }.toTypedArray()
        AlertDialog.Builder(this)
            .setTitle("Tabs (${tabs.size})")
            .setItems(labels) { _, which -> switchToTab(which) }
            .setPositiveButton("+ New Tab") { _, _ -> createNewTab(HOME_URL) }
            .setNeutralButton("Close Current") { _, _ ->
                if (tabs.size <= 1) {
                    loadInCurrentTab(HOME_URL)
                } else {
                    val removed = tabs.removeAt(activeIndex)
                    webContainer.removeView(removed.webView)
                    removed.webView.destroy()
                    switchToTab((activeIndex).coerceAtMost(tabs.lastIndex))
                }
            }
            .setNegativeButton("Done", null)
            .show()
    }

    private fun showMenuDialog() {
        val items = arrayOf("New Tab", "Home", "Bookmarks", "History", "Clear History", "About Open Browser")
        AlertDialog.Builder(this)
            .setTitle("Open Browser")
            .setItems(items) { _, which ->
                when (which) {
                    0 -> createNewTab(HOME_URL)
                    1 -> loadInCurrentTab(HOME_URL)
                    2 -> showBookmarksDialog()
                    3 -> showHistoryDialog()
                    4 -> {
                        getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE).edit().remove(KEY_HISTORY).apply()
                        Toast.makeText(this, "History cleared", Toast.LENGTH_SHORT).show()
                    }
                    5 -> AlertDialog.Builder(this)
                        .setTitle("Open Browser v1.0.0")
                        .setMessage("Browse Beyond Limits\n\nDeveloped by Open Soft")
                        .setPositiveButton("OK", null)
                        .show()
                }
            }
            .show()
    }

    private fun getList(key: String): JSONArray {
        val raw = getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE).getString(key, "[]")
        return try { JSONArray(raw) } catch (_: Exception) { JSONArray() }
    }

    private fun saveList(key: String, arr: JSONArray) {
        getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE).edit().putString(key, arr.toString()).apply()
    }

    private fun isBookmarked(url: String): Boolean {
        val arr = getList(KEY_BOOKMARKS)
        for (i in 0 until arr.length()) {
            if (arr.getJSONObject(i).optString("url") == url) return true
        }
        return false
    }

    private fun toggleBookmark() {
        val tab = currentTab() ?: return
        if (tab.url == HOME_URL) return
        val arr = getList(KEY_BOOKMARKS)
        val next = JSONArray()
        var removed = false
        for (i in 0 until arr.length()) {
            val obj = arr.getJSONObject(i)
            if (obj.optString("url") == tab.url) {
                removed = true
            } else {
                next.put(obj)
            }
        }
        if (!removed) {
            next.put(JSONObject().put("title", tab.title).put("url", tab.url))
            Toast.makeText(this, "Added to Bookmarks", Toast.LENGTH_SHORT).show()
        } else {
            Toast.makeText(this, "Bookmark removed", Toast.LENGTH_SHORT).show()
        }
        saveList(KEY_BOOKMARKS, next)
        syncChrome(tab)
    }

    private fun recordHistory(title: String, url: String) {
        if (url == HOME_URL || url.startsWith("file://")) return
        val arr = getList(KEY_HISTORY)
        val next = JSONArray().put(JSONObject().put("title", title).put("url", url))
        for (i in 0 until arr.length().coerceAtMost(99)) {
            val obj = arr.getJSONObject(i)
            if (obj.optString("url") != url) next.put(obj)
        }
        saveList(KEY_HISTORY, next)
    }

    private fun showBookmarksDialog() {
        val arr = getList(KEY_BOOKMARKS)
        if (arr.length() == 0) {
            Toast.makeText(this, "No bookmarks yet", Toast.LENGTH_SHORT).show()
            return
        }
        val labels = Array(arr.length()) { i -> arr.getJSONObject(i).optString("title") }
        AlertDialog.Builder(this)
            .setTitle("Bookmarks")
            .setItems(labels) { _, which ->
                loadInCurrentTab(arr.getJSONObject(which).optString("url"))
            }
            .setNegativeButton("Close", null)
            .show()
    }

    private fun showHistoryDialog() {
        val arr = getList(KEY_HISTORY)
        if (arr.length() == 0) {
            Toast.makeText(this, "History is empty", Toast.LENGTH_SHORT).show()
            return
        }
        val labels = Array(arr.length()) { i -> arr.getJSONObject(i).optString("title") }
        AlertDialog.Builder(this)
            .setTitle("History")
            .setItems(labels) { _, which ->
                loadInCurrentTab(arr.getJSONObject(which).optString("url"))
            }
            .setNegativeButton("Close", null)
            .show()
    }

    private fun hideKeyboard() {
        val imm = getSystemService(Context.INPUT_METHOD_SERVICE) as InputMethodManager
        imm.hideSoftInputFromWindow(omnibox.windowToken, 0)
    }
}
