<!--
Google Play release notes for the Android app. Write it in the change that bumps the version:
a `## <version>` section with one `### <locale>` per Play language (zh-Hant, published as zh-TW;
en-US), listing what Android users notice, each under 500 characters (Play's limit;
tools/play-submit.py cuts longer notes at the last whole line). tools/play-submit.py reads the
released version's section; a version without one gets the PRs' "What's New: Android" bullets,
else a generic "Bug fixes and improvements" line. Delete old sections.
-->

## 2.57.3
### zh-Hant
- 聊天裡的檔案按「下載」會直接存到手機的「下載」資料夾（Codync 子資料夾），卡片顯示「已存到「下載」」；要傳到其他 app，長按卡片選「分享」，看大圖時也有分享按鈕。
- 訊息開頭的 agent 技能（如 /ego-browser）也會變成膠囊，仍照打的交給 agent。
### en-US
- Download now saves a file a bot shares to your phone's Downloads (in a Codync folder), and the card says Saved to Downloads. To send it to another app, press and hold the card and pick Share; the full-size picture has a Share button too.
- An agent's skill at the start (such as /ego-browser) shows as a capsule too, and still goes as typed.

## 2.57.2
### zh-Hant
- 壓縮對話移到模型面板底部中間。
- 「顧問模式」改名為「Thread 設定」。
- 「設定」新增每週用量卡片。
- 模型按鈕標出備援、可切回；用量重置或斷網恢復後自動重送。
- 連接器有自己的頁面，按「連線」才連。
- 「依狀態分組」取代「依狀態排序」，標題附數量。
- 專案的 agent 設定即時連結，可依 agent 收合、篩選。
- Bot 開的 thread 預設不顯示狀態。
- Thread 右上角：用量圓環、「再試一次」和「…」選單。
- 接近用量上限的工作會寫原因，也可選擇放慢。
- 「推理強度」滑桿有觸感回饋；Android 12 以下打開 artifact 不再閃退。
- 分頁通知點變小；新載入圖示；可跨電腦拖曳排序 bot。
- 移除的連接器或技能不再顯示已加入；缺執行環境會標示。
- 權限在模型面板右下角選。
- 技能在輸入框裡是膠囊；中間打 / 也列出 agent 技能。
- 確認對話框的按鈕並排；長按自己的訊息可回溯聊天。
- 開發伺服器開了很多埠時，列上仍看得到它的名稱。
- 遠端螢幕在外更順。
- 隱藏的 bot 在列表底部「已隱藏」，長按取消隱藏。

### en-US
- Summarize: model panel. Advisor mode → Thread settings.
- Settings: weekly usage.
- Fallbacks: back, resend; offline waits.
- Group by status; agent settings fold, filter.
- Thread menu, usage, Try again; bot threads hide status.
- Near limits: why; Slow down.
- Effort haptics; Android ≤12 fix. Connectors: own page.
- Permissions: model panel. Skill capsules, / mid-text.
- Rewind: long-press a message.
- Dev servers keep names; remote screen smoother.
- Hidden bots: Hidden section.

## 2.56.0
### zh-Hant
- 通知改成小圓點：白色是新回覆，琥珀色等你回應，珊瑚紅是 thread 失敗；只有你開的 thread 會通知。
- Thread 可中途換 agent 或登入；無 bot 的新 thread 沿用上次的選擇。
- Thread 右上角：上下文圓環、「再試一次」和含「重新命名」的「…」選單。
- 接近 agent 用量上限而等待的工作會寫出原因，並有「仍然開始」。
- bot 設定新增「接近用量上限時放慢」，可關閉。
- 讀不到用量或用量已重置時，工作不再卡住。
- 「推理強度」滑桿軌道看得見了，每級有觸感回饋。
- Android 12 以下打開 artifact 不再閃退。
### en-US
- One dot, no numbers: white new, amber waits on you, coral failed; only your threads notify.
- Switch a thread's agent or login; bot-less threads reuse your last choice.
- Threads: context ring, Try again, … menu with Rename.
- Tasks waiting near a usage limit say so, with Start anyway.
- New bot setting: Slow down near usage limit.
- No more waiting on an unread or reset usage limit.
- Effort slider: visible track, haptic ticks.
- Artifacts open on Android 12 and earlier.

## 2.55.0
### zh-Hant
- 已暫停的 Bot 收到訊息時會告知對方它已暫停；在你恢復它之前，它不會回答任何訊息，也不會消耗任何用量。
- 開新 thread 可選工作資料夾和模型；在 thread 裡也能換模型。
- Thread 裡 Claude Code 在背景執行的指令、workflow 和監看，會在輸入框上方的膠囊顯示正在跑的項目與時間；跑完後 Claude Code 會自己接著處理，最後的回覆就是工作的報告。
- 選擇工作資料夾時，最近使用的資料夾集中在一張卡片裡，並多了「取消」按鈕。
- 選擇模型畫面的推理強度旁直接顯示目前的程度；「快速模式」改成開關。
- 沒有 bot 的 thread 若使用 Codync 為它建立的資料夾，會顯示為「專屬資料夾」而不是 ID，依資料夾分組時也集中在同一組。
- 依 bot 分組時，所有電腦上沒有 bot 的 thread 集中在同一個「No bot」群組。
- 打字時收到新的回覆或工作列，訊息不會再和輸入框重疊。
- 擴充套件多了「登入設定」分頁，列出每個代理的登入設定檔。
- 在手機上登入代理時，終端機下方多了「複製連結」和「貼上」；離開 app 再回來，登入畫面的文字也不會消失。
- 在 bot 的聊天輸入 `/side` 加上問題，可在它忙時問目前進度，回答以備註顯示（Claude Code 的 bot）。
- 安裝代理時可以關掉畫面，會在電腦上繼續安裝；安裝畫面更清楚，失敗可以重試。
- bot 設定的「同時幾個 thread」在 6 之後多了「不限」。
- Thread 綁定的 GitHub PR 會顯示在上方，點一下就打開。
- Routine 的設定畫面改成三組卡片，重複頻率和星期直接點選，下方一句話顯示何時執行和下次執行；逾時改成選單。

### en-US
- A paused bot now tells you it is paused when you message it; it answers nothing and spends nothing until it is resumed.
- Pick a new thread's folder and model, or switch it.
- Background work shows above the message box.
- Folder picker: recents in one card, Cancel.
- Effort shows its level; Fast mode is a switch.
- Bot-less threads: one No bot group, Own folder.
- Replies no longer overlap the message box.
- Extensions has Login profiles; agent sign-in has Copy link and Paste.
- `/side` asks a busy Claude Code bot about its progress.
- Agent installs go on with their screen closed.
- A bot's Threads at once can be Unlimited.
- A thread's GitHub pull request shows at the top; tap to open it.
- A routine's editor is now three groups; tap how often it repeats and the weekday, and a sentence under them says when it runs and the next run. The timeout is a menu.
