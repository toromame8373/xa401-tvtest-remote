package com.toromame.xa401mapper

import android.Manifest
import android.app.Activity
import android.bluetooth.BluetoothAdapter
import android.bluetooth.BluetoothDevice
import android.bluetooth.BluetoothManager
import android.content.BroadcastReceiver
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.content.pm.PackageManager
import android.graphics.Color
import android.os.Build
import android.os.Bundle
import android.os.SystemClock
import android.provider.Settings
import android.view.Gravity
import android.view.InputDevice
import android.view.KeyEvent
import android.view.View
import android.widget.Button
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import android.widget.Toast
import org.json.JSONArray
import org.json.JSONObject
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

class MainActivity : Activity() {
    enum class Mode { INTRO, WIZARD, FREE, FINISH }
    private var mode = Mode.INTRO
    private var index = 0
    private var records = JSONArray()      // wizard results, aligned-ish list of objects with prompt
    private var freeLog = JSONArray()
    private var lastEventText = "（まだありません）"
    private var lockUntil = 0L
    private var foundDevices = LinkedHashMap<String, BluetoothDevice>()
    private var scanning = false
    private val btReceiver = object : BroadcastReceiver() {
        override fun onReceive(c: Context, i: Intent) {
            when (i.action) {
                BluetoothDevice.ACTION_FOUND -> {
                    @Suppress("DEPRECATION")
                    val d = i.getParcelableExtra<BluetoothDevice>(BluetoothDevice.EXTRA_DEVICE)
                    if (d != null) { foundDevices[d.address] = d; if (mode == Mode.INTRO) showIntro() }
                }
                BluetoothAdapter.ACTION_DISCOVERY_FINISHED -> {
                    scanning = false; if (mode == Mode.INTRO) showIntro()
                }
                BluetoothDevice.ACTION_BOND_STATE_CHANGED -> {
                    toast("ペアリング状態が変わりました")
                    if (mode == Mode.INTRO) showIntro()
                }
            }
        }
    }

    // 実物写真のボタン配置どおり（上から順）
    private val prompts = listOf(
        "電源", "d", "青", "TV電源", "入力切換", "消音", "お気に入り（★）",
        "赤", "緑", "黄", "サブメニュー", "音声検索／マイク", "番組表", "録画一覧",
        "上", "下", "左", "右", "決定", "ホーム（○）", "戻る（←／見る）",
        "スタート", "VOD／オンデマンド", "地デジ", "BS", "BS4K", "CATV",
        "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12",
        "3桁入力／0", "画面表示", "前選局",
        "チャンネル ∧", "チャンネル ∨", "音量 +", "音量 -",
        "早戻し", "再生／一時停止", "早送り", "前", "停止", "次",
        "10秒戻し", "録画", "30秒送り",
        "YouTube", "タイムシフト", "予約一覧", "SHOP CHANNEL",
        "字幕切換", "音声切換"
    )
    // テレビ向け赤外線（IR）の可能性があり、Bluetoothでは届かないかもしれないボタン
    private val irSuspects = setOf("TV電源", "入力切換", "音量 +", "音量 -", "消音")

    private val prefs by lazy { getSharedPreferences("mapper", Context.MODE_PRIVATE) }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        load()
        val f = IntentFilter().apply {
            addAction(BluetoothDevice.ACTION_FOUND)
            addAction(BluetoothAdapter.ACTION_DISCOVERY_FINISHED)
            addAction(BluetoothDevice.ACTION_BOND_STATE_CHANGED)
        }
        registerReceiver(btReceiver, f)
        showIntro()
    }
    override fun onDestroy() {
        try { unregisterReceiver(btReceiver) } catch (e: Exception) {}
        super.onDestroy()
    }
    override fun onRequestPermissionsResult(requestCode: Int, permissions: Array<out String>, grantResults: IntArray) {
        super.onRequestPermissionsResult(requestCode, permissions, grantResults)
        if (mode == Mode.INTRO) showIntro()
    }

    private fun load() {
        index = prefs.getInt("index", 0).coerceIn(0, prompts.size)
        records = try { JSONArray(prefs.getString("records", "[]")) } catch (e: Exception) { JSONArray() }
        freeLog = try { JSONArray(prefs.getString("freeLog", "[]")) } catch (e: Exception) { JSONArray() }
    }
    private fun save() {
        prefs.edit().putInt("index", index)
            .putString("records", records.toString())
            .putString("freeLog", freeLog.toString()).apply()
    }

    // ---------- UI helpers ----------
    private fun root(): Pair<ScrollView, LinearLayout> {
        val sv = ScrollView(this); sv.setBackgroundColor(Color.rgb(18, 18, 22))
        val ll = LinearLayout(this); ll.orientation = LinearLayout.VERTICAL
        ll.setPadding(48, 48, 48, 48)
        sv.addView(ll); return sv to ll
    }
    private fun text(s: String, size: Float = 18f, color: Int = Color.WHITE, bold: Boolean = false): TextView {
        val t = TextView(this); t.text = s; t.textSize = size; t.setTextColor(color)
        t.setPadding(0, 12, 0, 12)
        if (bold) t.setTypeface(t.typeface, android.graphics.Typeface.BOLD)
        return t
    }
    private fun btn(label: String, action: () -> Unit): Button {
        val b = Button(this); b.text = label; b.textSize = 18f
        b.setPadding(24, 28, 24, 28)
        val lp = LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT)
        lp.setMargins(0, 10, 0, 10); b.layoutParams = lp
        b.isFocusable = false; b.isFocusableInTouchMode = false
        b.setOnClickListener { action() }
        return b
    }

    private fun hasBtPerm(): Boolean =
        Build.VERSION.SDK_INT < 31 ||
        checkSelfPermission(Manifest.permission.BLUETOOTH_CONNECT) == PackageManager.PERMISSION_GRANTED
    private fun hasScanPerm(): Boolean =
        Build.VERSION.SDK_INT < 31 ||
        checkSelfPermission(Manifest.permission.BLUETOOTH_SCAN) == PackageManager.PERMISSION_GRANTED
    private fun adapter(): BluetoothAdapter? =
        (getSystemService(Context.BLUETOOTH_SERVICE) as? BluetoothManager)?.adapter
    private fun inputDevicesText(): String {
        val sb = StringBuilder()
        for (id in InputDevice.getDeviceIds()) {
            val d = InputDevice.getDevice(id) ?: continue
            // キーボード/ゲームパッド等の物理入力だけ出す（仮想デバイス除外）
            if (d.isVirtual) continue
            sb.append("・${d.name} (id=${d.id}, sources=0x${Integer.toHexString(d.sources)}, keyboardType=${d.keyboardType})\n  ${d.descriptor}\n")
        }
        return if (sb.isEmpty()) "（物理入力デバイスなし）\n" else sb.toString()
    }
    private fun bondedText(): String {
        if (!hasBtPerm()) return "（権限がないため表示できません。「Bluetooth権限を許可」を押してください）\n"
        val a = adapter() ?: return "（Bluetooth非対応）\n"
        if (!a.isEnabled) return "（Bluetoothがオフです）\n"
        val bonded = try { a.bondedDevices } catch (e: SecurityException) { null }
            ?: return "（取得できませんでした）\n"
        if (bonded.isEmpty()) return "（ペアリング済み機器なし）\n"
        val sb = StringBuilder()
        for (d in bonded) {
            val name = try { d.name } catch (e: SecurityException) { null } ?: "(名前不明)"
            sb.append("・$name  ${d.address}\n")
        }
        return sb.toString()
    }
    private fun startScan() {
        if (Build.VERSION.SDK_INT >= 31 && (!hasBtPerm() || !hasScanPerm())) {
            requestPermissions(arrayOf(Manifest.permission.BLUETOOTH_CONNECT, Manifest.permission.BLUETOOTH_SCAN), 1)
            toast("権限を許可してからもう一度押してください"); return
        }
        val a = adapter() ?: run { toast("Bluetooth非対応です"); return }
        if (!a.isEnabled) { toast("Bluetoothをオンにしてください"); return }
        foundDevices.clear()
        scanning = try { if (a.isDiscovering) a.cancelDiscovery(); a.startDiscovery() }
                   catch (e: SecurityException) { false }
        toast(if (scanning) "スキャン中… リモコンをペアリングモードにしてください" else "スキャンを開始できませんでした")
        showIntro()
    }

    private fun showIntro() {
        mode = Mode.INTRO
        val (sv, ll) = root()
        ll.addView(text("XA401 リモコン記録", 30f, Color.WHITE, true))
        ll.addView(text(
            "TVTest対応のために、XA401のBluetoothリモコンの各ボタンがAndroidでどのキーとして届くかを記録します。\n\n" +
            "準備:\n" +
            "1. まだなら、下の「近くをスキャンしてペアリング」か「Bluetooth設定を開く」から、XA401のリモコンをペアリングしてください。ペアリング済みならそのまま記録できます。\n" +
            "2. ペアリングできたらこのアプリに戻り、「記録をはじめる」を押してください。\n" +
            "3. 画面の指示どおりに、リモコンのボタンを1つずつ押してください。\n\n" +
            "注意: 電源・ホームなどはAndroid側で先に処理され、このアプリに届かない場合があります。その場合は「スキップ」で進めてください。\n" +
            "TV電源・入力切換・音量・消音はテレビ向け赤外線（IR）の可能性があり、Bluetoothでは届かないかもしれません。\n\n" +
            "進み具合は自動で保存されます。途中で閉じても続きからできます。", 18f, Color.rgb(220, 220, 220)))
        ll.addView(text("検出中の入力デバイス:\n" + inputDevicesText(), 15f, Color.rgb(180, 255, 180)))
        ll.addView(text("ペアリング済みBluetooth機器:\n" + bondedText(), 15f, Color.rgb(180, 220, 255)))
        if (!hasBtPerm() || !hasScanPerm())
            ll.addView(btn("Bluetooth権限を許可") {
                if (Build.VERSION.SDK_INT >= 31)
                    requestPermissions(arrayOf(Manifest.permission.BLUETOOTH_CONNECT, Manifest.permission.BLUETOOTH_SCAN), 1)
            })
        ll.addView(btn("ペアリング済み機器を再確認") { showIntro() })
        ll.addView(btn("Bluetooth設定を開く") {
            try { startActivity(Intent(Settings.ACTION_BLUETOOTH_SETTINGS)) }
            catch (e: Exception) { toast("設定を開けませんでした") }
        })
        ll.addView(btn(if (scanning) "スキャン中…（再スキャン）" else "近くをスキャンしてペアリング") { startScan() })
        for ((addr, d) in foundDevices) {
            val name = try { if (hasBtPerm()) d.name else null } catch (e: SecurityException) { null } ?: "(名前不明)"
            val bonded = try { d.bondState == BluetoothDevice.BOND_BONDED } catch (e: SecurityException) { false }
            ll.addView(btn("${if (bonded) "ペアリング済み: " else "ペアリングする: "}$name  $addr") {
                if (!bonded) {
                    val ok = try { d.createBond() } catch (e: SecurityException) { false }
                    toast(if (ok) "ペアリングを開始しました。画面の指示に従ってください" else "ペアリングを開始できませんでした。Bluetooth設定から試してください")
                }
            })
        }
        if (index > 0 && index < prompts.size)
            ll.addView(text("保存済み: ${index} / ${prompts.size} まで記録済み", 18f, Color.rgb(140, 220, 140)))
        ll.addView(btn(if (index == 0) "記録をはじめる" else if (index >= prompts.size) "結果を見る" else "続きから記録する") {
            if (index >= prompts.size) showFinish() else showWizard()
        })
        ll.addView(btn("自由記録モード（押したキーを全部表示）") { showFree() })
        if (records.length() > 0) ll.addView(btn("結果／書き出し") { showFinish() })
        ll.addView(btn("最初からやり直す（記録を消す）") {
            index = 0; records = JSONArray(); freeLog = JSONArray(); save(); showIntro()
            toast("記録を消しました")
        })
        setContentView(sv)
    }

    private fun showWizard() {
        if (index >= prompts.size) { showFinish(); return }
        mode = Mode.WIZARD
        val (sv, ll) = root()
        ll.addView(text("${index + 1} / ${prompts.size}", 20f, Color.rgb(160, 200, 255)))
        val p = text("次に\n「${prompts[index]}」\nボタンを押してください", 40f, Color.WHITE, true)
        p.gravity = Gravity.CENTER; ll.addView(p)
        val note = if (prompts[index] in irSuspects)
            "このボタンはテレビ向け赤外線（IR）の可能性があり、Bluetoothでは届かないかもしれません。届かなければスキップしてください。"
        else
            "届かないボタンはスキップしてください。\n電源・ホームなどはAndroidに取られて届かない場合があります。"
        ll.addView(text(note, 16f, Color.rgb(255, 200, 120)))
        ll.addView(text("最後に受け取ったキー:\n$lastEventText", 16f, Color.rgb(180, 255, 180)))
        ll.addView(btn("スキップ（ない／届かない）") { recordSkipped(); advance() })
        if (index > 0) ll.addView(btn("1つ戻る（やり直し）") {
            index--; trimRecordsTo(index); save(); showWizard()
        })
        ll.addView(btn("自由記録モードへ") { showFree() })
        ll.addView(btn("中断して結果／書き出しへ") { showFinish() })
        ll.addView(btn("最初からやり直す") {
            index = 0; records = JSONArray(); save(); showWizard()
        })
        setContentView(sv)
    }

    private fun showFree() {
        mode = Mode.FREE
        val (sv, ll) = root()
        ll.addView(text("自由記録モード", 28f, Color.WHITE, true))
        ll.addView(text("リモコンのボタンを押すと、届いたキーをそのまま表示・記録します。一覧にないボタンの確認用です。", 17f, Color.rgb(220, 220, 220)))
        ll.addView(text("最後のキー:\n$lastEventText", 18f, Color.rgb(180, 255, 180)))
        ll.addView(text("記録済み ${freeLog.length()} 件（直近10件）:\n" + recentFree(), 15f, Color.rgb(200, 200, 200)))
        ll.addView(btn("ウィザードに戻る") { if (index >= prompts.size) showFinish() else showWizard() })
        ll.addView(btn("結果／書き出しへ") { showFinish() })
        ll.addView(btn("自由記録を消す") { freeLog = JSONArray(); save(); showFree() })
        setContentView(sv)
    }

    private fun recentFree(): String {
        val sb = StringBuilder()
        val start = maxOf(0, freeLog.length() - 10)
        for (i in start until freeLog.length()) {
            val o = freeLog.optJSONObject(i) ?: continue
            sb.append("・").append(o.optString("action")).append(" ")
              .append(o.optString("keyCodeName")).append(" (").append(o.optInt("keyCode"))
              .append(") scan=").append(o.optInt("scanCode")).append("\n")
        }
        return if (sb.isEmpty()) "（まだありません）" else sb.toString()
    }

    private fun showFinish() {
        mode = Mode.FINISH
        val (sv, ll) = root()
        ll.addView(text("記録結果", 28f, Color.WHITE, true))
        ll.addView(text(summaryText(), 16f, Color.rgb(230, 230, 230)))
        ll.addView(btn("JSONをコピー") { copy(exportJson()); toast("JSONをコピーしました") })
        ll.addView(btn("JSONを共有") { share(exportJson()) })
        ll.addView(btn("CSVをコピー") { copy(exportCsv()); toast("CSVをコピーしました") })
        ll.addView(btn("CSVを共有") { share(exportCsv()) })
        if (index < prompts.size) ll.addView(btn("記録の続きへ") { showWizard() })
        ll.addView(btn("自由記録モードへ") { showFree() })
        ll.addView(btn("最初画面へ") { showIntro() })
        setContentView(sv)
    }

    // ---------- recording ----------
    private fun trimRecordsTo(n: Int) {
        val keep = JSONArray()
        for (i in 0 until minOf(n, records.length())) keep.put(records.optJSONObject(i))
        records = keep
    }
    private fun recordSkipped() {
        trimRecordsTo(index)
        records.put(JSONObject().put("prompt", prompts[index]).put("skipped", true))
    }
    private fun advance() {
        index++; save()
        if (index >= prompts.size) showFinish() else showWizard()
    }

    private fun eventJson(e: KeyEvent): JSONObject {
        val dev = try { InputDevice.getDevice(e.deviceId) } catch (ex: Exception) { null }
        return JSONObject()
            .put("keyCode", e.keyCode)
            .put("keyCodeName", KeyEvent.keyCodeToString(e.keyCode))
            .put("scanCode", e.scanCode)
            .put("action", if (e.action == KeyEvent.ACTION_DOWN) "DOWN" else if (e.action == KeyEvent.ACTION_UP) "UP" else e.action.toString())
            .put("source", e.source)
            .put("sourceHex", "0x" + Integer.toHexString(e.source))
            .put("deviceId", e.deviceId)
            .put("deviceName", dev?.name ?: JSONObject.NULL)
            .put("deviceDescriptor", dev?.descriptor ?: JSONObject.NULL)
            .put("metaState", e.metaState)
            .put("repeatCount", e.repeatCount)
            .put("downTime", e.downTime)
            .put("eventTime", e.eventTime)
            .put("eventDeltaMs", e.eventTime - e.downTime)
            .put("unicodeChar", e.unicodeChar)
    }
    private fun describe(e: KeyEvent): String {
        val dev = try { InputDevice.getDevice(e.deviceId) } catch (ex: Exception) { null }
        return "${if (e.action == KeyEvent.ACTION_DOWN) "DOWN" else "UP"} " +
            "${KeyEvent.keyCodeToString(e.keyCode)} (${e.keyCode}) scan=${e.scanCode} " +
            "source=0x${Integer.toHexString(e.source)} device=${dev?.name ?: e.deviceId} repeat=${e.repeatCount}"
    }

    override fun dispatchKeyEvent(e: KeyEvent): Boolean {
        if (mode == Mode.WIZARD || mode == Mode.FREE) {
            lastEventText = describe(e)
            if (mode == Mode.FREE) {
                freeLog.put(eventJson(e))
                while (freeLog.length() > 500) { // drop oldest
                    val n = JSONArray(); for (i in 1 until freeLog.length()) n.put(freeLog.optJSONObject(i)); freeLog = n
                }
                save(); showFree()
                return true
            }
            // WIZARD: advance only on first DOWN, with lockout against double-firing buttons
            if (e.action == KeyEvent.ACTION_DOWN && e.repeatCount == 0) {
                if (SystemClock.uptimeMillis() < lockUntil) return true
                lockUntil = SystemClock.uptimeMillis() + 600
                trimRecordsTo(index)
                records.put(eventJson(e).put("prompt", prompts[index]).put("skipped", false))
                advance()
            } else {
                showWizard() // refresh last-event display (key-up / repeat)
            }
            return true
        }
        return super.dispatchKeyEvent(e)
    }

    // ---------- export ----------
    private fun duplicates(): Map<String, List<String>> {
        val m = mutableMapOf<String, MutableList<String>>()
        for (i in 0 until records.length()) {
            val o = records.optJSONObject(i) ?: continue
            if (o.optBoolean("skipped")) continue
            val k = "${o.optInt("keyCode")}/${o.optInt("scanCode")}"
            m.getOrPut(k) { mutableListOf() }.add(o.optString("prompt"))
        }
        return m.filterValues { it.size > 1 }
    }
    private fun summaryText(): String {
        val sb = StringBuilder()
        sb.append("記録 ${records.length()} / ${prompts.size} 件\n\n")
        for (i in 0 until records.length()) {
            val o = records.optJSONObject(i) ?: continue
            if (o.optBoolean("skipped")) sb.append("・${o.optString("prompt")}: スキップ\n")
            else sb.append("・${o.optString("prompt")}: ${o.optString("keyCodeName")} (${o.optInt("keyCode")}) scan=${o.optInt("scanCode")}\n")
        }
        val d = duplicates()
        if (d.isNotEmpty()) {
            sb.append("\n【重複】同じキーが複数のボタンに記録されています:\n")
            for ((k, v) in d) sb.append("・keyCode/scan=$k → ${v.joinToString(", ")}\n")
        }
        if (freeLog.length() > 0) sb.append("\n自由記録: ${freeLog.length()} 件（書き出しに含まれます）\n")
        sb.append("\n「JSONをコピー」または「JSONを共有」で結果を送ってください。")
        return sb.toString()
    }
    private fun exportJson(): String {
        val root = JSONObject()
            .put("app", "xa401-remote-mapper")
            .put("exportedAt", SimpleDateFormat("yyyy-MM-dd'T'HH:mm:ssZ", Locale.JAPAN).format(Date()))
            .put("deviceModel", Build.MODEL)
            .put("deviceManufacturer", Build.MANUFACTURER)
            .put("androidVersion", Build.VERSION.RELEASE)
            .put("androidSdk", Build.VERSION.SDK_INT)
            .put("wizard", records)
            .put("freeLog", freeLog)
        val d = JSONArray()
        for ((k, v) in duplicates()) d.put(JSONObject().put("key", k).put("prompts", JSONArray(v)))
        root.put("duplicates", d)
        return root.toString(2)
    }
    private fun csvEsc(s: String): String = "\"" + s.replace("\"", "\"\"") + "\""
    private fun exportCsv(): String {
        val sb = StringBuilder("prompt,skipped,keyCode,keyCodeName,scanCode,sourceHex,deviceId,deviceName,metaState,repeatCount\n")
        for (i in 0 until records.length()) {
            val o = records.optJSONObject(i) ?: continue
            sb.append(listOf(
                csvEsc(o.optString("prompt")), o.optBoolean("skipped").toString(),
                if (o.has("keyCode")) o.optInt("keyCode").toString() else "",
                csvEsc(o.optString("keyCodeName")),
                if (o.has("scanCode")) o.optInt("scanCode").toString() else "",
                csvEsc(o.optString("sourceHex")),
                if (o.has("deviceId")) o.optInt("deviceId").toString() else "",
                csvEsc(o.optString("deviceName")),
                if (o.has("metaState")) o.optInt("metaState").toString() else "",
                if (o.has("repeatCount")) o.optInt("repeatCount").toString() else ""
            ).joinToString(",")).append("\n")
        }
        return sb.toString()
    }
    private fun copy(s: String) {
        val cm = getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
        cm.setPrimaryClip(ClipData.newPlainText("xa401-remote-mapper", s))
    }
    private fun share(s: String) {
        val i = Intent(Intent.ACTION_SEND).apply {
            type = "text/plain"
            putExtra(Intent.EXTRA_SUBJECT, "XA401リモコン記録")
            putExtra(Intent.EXTRA_TEXT, s)
        }
        startActivity(Intent.createChooser(i, "結果を共有"))
    }
    private fun toast(s: String) { Toast.makeText(this, s, Toast.LENGTH_SHORT).show() }
}
