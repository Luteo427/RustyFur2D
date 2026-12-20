# Записи 405001–406000

[По модулям](README.md) · [Предыдущий том](symbols-0405.md) · [Следующий том](symbols-0407.md)

<a id="sym-405001"></a>

## FPackImportWorkflow::DownloadContent

Plugins/Fab/Source/Fab/Private/Workflows/PackImportWorkflow.cpp, строка 33 · function

```
void FPackImportWorkflow::DownloadContent()
```

AST · строки 33–44

```
35 Объявляет — const FString DownloadURL = DownloadUrl + ',' + BaseUrls;
36 Объявляет — const FString DownloadLocation = FPaths::ConvertRelativePathToFull(FPaths::ProjectDir());
38 Записывает в DownloadRequest значение MakeShared<FFabDownloadRequest>(AssetId, DownloadURL, DownloadLocation, EFabDownloadType::BuildPatchRequest)
39 Вызывает DownloadRequest->OnDownloadComplete().AddSP(this, &FPackImportWorkflow::OnContentDownloadComplete)
40 Вызывает DownloadRequest->OnDownloadProgress().AddSP(this, &FPackImportWorkflow::OnContentDownloadProgress)
41 Вызывает DownloadRequest->ExecuteRequest()
43 Вызывает CreateDownloadNotification()
```

<a id="sym-405002"></a>

## FPackImportWorkflow::OnContentDownloadProgress

Plugins/Fab/Source/Fab/Private/Workflows/PackImportWorkflow.cpp, строка 46 · function

```
void FPackImportWorkflow::OnContentDownloadProgress(const FFabDownloadRequest * Request,const FFabDownloadStats & DownloadStats)
```

Передаёт управление SetDownloadNotificationProgress с аргументами DownloadStats.PercentComplete. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает SetDownloadNotificationProgress(DownloadStats.PercentComplete)
```

<a id="sym-405003"></a>

## FindPluginOwningModule

Plugins/Fab/Source/Fab/Private/Workflows/PackImportWorkflow.cpp, строка 51 · function

```
TSharedPtr<IPlugin> FindPluginOwningModule(const FString & ModuleName)
```

AST · строки 51–66

```
53 Перебор — for (const TSharedRef<IPlugin>& Plugin : IPluginManager::Get().GetDiscoveredPlugins())
55   Объявляет — const FPluginDescriptor& Desc = Plugin->GetDescriptor();
56   Перебор — for (const FModuleDescriptor& Mod : Desc.Modules)
58     Если (Mod.Name.ToString().Equals(ModuleName, ESearchCase::IgnoreCase))
60       Возвращает Plugin
65 Возвращает nullptr
```

<a id="sym-405004"></a>

## PromptToEnablePlugins

Plugins/Fab/Source/Fab/Private/Workflows/PackImportWorkflow.cpp, строка 68 · function

```
void PromptToEnablePlugins(const TArray<FString> & PluginNames,const TMap<FString,TArray<FString>> & PluginToAffectedAssets)
```

AST · строки 68–195

```
70 Если (PluginNames.IsEmpty())
72   Завершает вызов без значения
75 Объявляет — FString PluginList;
76 Перебор — for (const FString& PluginName : PluginNames)
78   Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(PluginName);
79   Обновляет PluginList операцией += с (Plugin.IsValid() ? Plugin->GetFriendlyName() : PluginName) + TEXT("\n")
82 Объявляет — FString AssetList;
83 Перебор — for (const FString& PluginName : PluginNames)
85   Если (const TArray<FString>* Assets = PluginToAffectedAssets.Find(PluginName))
87     Перебор — for (const FString& AssetPath : *Assets)
89       Обновляет AssetList операцией += с AssetPath + TEXT("\n")
94 Объявляет — const FText TitleText = NSLOCTEXT("Fab", "MissingPluginsTitle", "Missing Plugins!");
95 Объявляет — const FText SubText = FText::Format( NSLOCTEXT("Fab", "MissingPluginsSubText", "Needed Plugins:\n{0}\nAffected Assets:\n{1}\nThe imported assets need the plugins listed above. Related assets may not display properly.\nAttempting to save these assets may result in irreversible modification due to missing plugins."), FText::AsCultureInvariant(PluginList), FText::AsCultureInvariant(AssetList));
100 Объявляет — TSharedPtr<TWeakPtr<SNotificationItem>> NotificationWeak = MakeShared<TWeakPtr<SNotificationItem>>();
102 Объявляет — FNotificationInfo Info(TitleText);
103 Записывает в Info.bFireAndForget значение false
104 Записывает в Info.FadeOutDuration значение 0.0f
105 Записывает в Info.ExpireDuration значение 0.0f
106 Записывает в Info.WidthOverride значение FOptionalSize()
107 Записывает в Info.SubText значение SubText
109 Записывает в Info.HyperlinkText значение NSLOCTEXT("Fab", "OpenPluginBrowser", "Open Plugin Browser")
110 Записывает в Info.Hyperlink значение FSimpleDelegate::CreateLambda([]() { FGlobalTabmanager::Get()->TryInvokeTab(FName("PluginsEditor")); })
115 Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo( NSLOCTEXT("Fab", "EnableMissingAndRestart", "Enable Missing and Restart"), NSLOCTEXT("Fab", "EnableMissingAndRestartTT", "Enable missing plugins and restart the editor"), FSimpleDelegate::CreateLambda([PluginNames, NotificationWeak]() { TArray<FString> EnabledPlugins; bool bEnableSuccess = true; for (const FString& PluginName : PluginNames) { FText FailReason; if (!IProjectManager::Get().SetPluginEnabled(PluginName, true, FailReason)) { UE_LOGF(LogFab, Error, "Failed to enable plugin '%ls': %ls", *PluginName, *FailReason.ToString()); bEnableSuccess = false; break; } EnabledPlugins.Add(PluginName); } if (!bEnableSuccess) { // Rollback successfully enabled plugins to restore consistent state for (int32 i = EnabledPlugins.Num() - 1; i >= 0; --i) { FText RollbackReason; if (!IProjectManager::Get().SetPluginEnabled(EnabledPlugins[i], false, RollbackReason)) { UE_LOGF(LogFab, Error, "Failed to rollback plugin '%ls': %ls", *EnabledPlugins[i], *RollbackReason.ToString()); } } if (const TSharedPtr<SNotificationItem> Notification = NotificationWeak->Pin()) { Notification->SetCompletionState(SNotificationItem::CS_Fail); Notification->ExpireAndFadeout(); } return; } if (IProjectManager::Get().IsCurrentProjectDirty()) { FText FailReason; if (!IProjectManager::Get().SaveCurrentProjectToDisk(FailReason)) { UE_LOGF(LogFab, Error, "Failed to save project: %ls. Restarting to reconcile state.", *FailReason.ToString()); } } if (const TSharedPtr<SNotificationItem> Notification = NotificationWeak->Pin()) { Notification->SetCompletionState(SNotificationItem::CS_Success); Notification->ExpireAndFadeout(); } FUnrealEdMisc::Get().RestartEditor(false); }), SNotificationItem::CS_None ))
174 Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo( NSLOCTEXT("Fab", "DismissPluginPrompt", "Dismiss"), NSLOCTEXT("Fab", "DismissPluginPromptTT", "Dismiss this notification"), FSimpleDelegate::CreateLambda([NotificationWeak]() { if (const TSharedPtr<SNotificationItem> Notification = NotificationWeak->Pin()) { Notification->SetCompletionState(SNotificationItem::CS_None); Notification->ExpireAndFadeout(); } }), SNotificationItem::CS_None ))
188 Объявляет — TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(Info);
189 Записывает в *NotificationWeak значение Notification
191 Если (Notification.IsValid())
193   Вызывает Notification->SetCompletionState(SNotificationItem::CS_None)
```

<a id="sym-405005"></a>

## PromptToEnablePlugins::__anond50e3ad30102

Plugins/Fab/Source/Fab/Private/Workflows/PackImportWorkflow.cpp, строка 111 · function

```
PromptToEnablePlugins::__anond50e3ad30102()
```

Лямбда AST · строки 111–113

```
110 Захват лямбды — []
112 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FName("PluginsEditor"))
```

<a id="sym-405006"></a>

## PromptToEnablePlugins::__anond50e3ad30202

Plugins/Fab/Source/Fab/Private/Workflows/PackImportWorkflow.cpp, строка 119 · function

```
PromptToEnablePlugins::__anond50e3ad30202()
```

Лямбда AST · строки 119–170

```
118 Захват лямбды — [PluginNames, NotificationWeak]
120 Объявляет — TArray<FString> EnabledPlugins;
121 Объявляет — bool bEnableSuccess = true;
122 Перебор — for (const FString& PluginName : PluginNames)
124   Объявляет — FText FailReason;
125   Если (!IProjectManager::Get().SetPluginEnabled(PluginName, true, FailReason))
127     Вызывает UE_LOGF(LogFab, Error, "Failed to enable plugin '%ls': %ls", *PluginName, *FailReason.ToString())
128     Записывает в bEnableSuccess значение false
129     Выходит из ближайшего цикла или switch — break;
131   Вызывает EnabledPlugins.Add(PluginName)
134 Если (!bEnableSuccess)
137   Цикл — for (int32 i = EnabledPlugins.Num() - 1; i >= 0; --i)
139     Объявляет — FText RollbackReason;
140     Если (!IProjectManager::Get().SetPluginEnabled(EnabledPlugins[i], false, RollbackReason))
142       Вызывает UE_LOGF(LogFab, Error, "Failed to rollback plugin '%ls': %ls", *EnabledPlugins[i], *RollbackReason.ToString())
146   Если (const TSharedPtr<SNotificationItem> Notification = NotificationWeak->Pin())
148     Вызывает Notification->SetCompletionState(SNotificationItem::CS_Fail)
149     Вызывает Notification->ExpireAndFadeout()
151   Завершает вызов без значения
154 Если (IProjectManager::Get().IsCurrentProjectDirty())
156   Объявляет — FText FailReason;
157   Если (!IProjectManager::Get().SaveCurrentProjectToDisk(FailReason))
159     Вызывает UE_LOGF(LogFab, Error, "Failed to save project: %ls. Restarting to reconcile state.", *FailReason.ToString())
163 Если (const TSharedPtr<SNotificationItem> Notification = NotificationWeak->Pin())
165   Вызывает Notification->SetCompletionState(SNotificationItem::CS_Success)
166   Вызывает Notification->ExpireAndFadeout()
169 Вызывает FUnrealEdMisc::Get().RestartEditor(false)
```

<a id="sym-405007"></a>

## PromptToEnablePlugins::__anond50e3ad30302

Plugins/Fab/Source/Fab/Private/Workflows/PackImportWorkflow.cpp, строка 178 · function

```
PromptToEnablePlugins::__anond50e3ad30302()
```

Лямбда AST · строки 178–184

```
177 Захват лямбды — [NotificationWeak]
179 Если (const TSharedPtr<SNotificationItem> Notification = NotificationWeak->Pin())
181   Вызывает Notification->SetCompletionState(SNotificationItem::CS_None)
182   Вызывает Notification->ExpireAndFadeout()
```

<a id="sym-405008"></a>

## CheckForDependencies

Plugins/Fab/Source/Fab/Private/Workflows/PackImportWorkflow.cpp, строка 197 · function

```
void CheckForDependencies(const TArray<FString> & ImportedFiles)
```

AST · строки 197–282

```
199 Если (ImportedFiles.Num() == 0)
201   Вызывает UE_LOGF(LogFab, Warning, "No files imported")
202   Завершает вызов без значения
206 Объявляет — TArray<FString> FoundFiles;
207 Перебор — for (const FString& File : ImportedFiles)
209   Если (File.EndsWith(TEXT(".uasset")))
211     Объявляет — const FString FullPath = FPaths::ConvertRelativePathToFull(FPaths::ProjectDir() / File);
212     Вызывает FoundFiles.AddUnique(FullPath)
213     Вызывает UE_LOGF(LogFab, Log, "Found %ls", *FullPath)
218 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
219 Объявляет — const IAssetRegistry& Registry = AssetRegistryModule.Get();
221 Вызывает UE_LOGF(LogFab, Display, "Scanning %d assets for plugin dependencies...\n", FoundFiles.Num())
223 Объявляет — TArray<FString> PluginsToEnable;
224 Объявляет — TMap<FString, TArray<FString>> PluginToAffectedAssets;
226 Перебор — for (const FString& FilePath : FoundFiles)
228   Объявляет — FString LongPackageName;
229   Если (!FPackageName::TryConvertFilenameToLongPackageName(FilePath, LongPackageName))
231     Вызывает UE_LOGF(LogFab, Warning, "Failed to convert to package name: %ls", *FilePath)
232     Переходит к следующей итерации — continue;
235   Объявляет — const FName PackageName(*LongPackageName);
237   Объявляет — TArray<FAssetData> Assets;
238   Вызывает Registry.GetAssetsByPackageName(PackageName, Assets)
240   Перебор — for (const FAssetData& AssetData : Assets)
242     Объявляет — const FString ClassPath = AssetData.AssetClassPath.ToString();
243     Если (!ClassPath.StartsWith(TEXT("/Script/")))
245       Переходит к следующей итерации — continue;
249     Объявляет — FString Remainder = ClassPath.RightChop(8);
251     Объявляет — FString ModuleName;
252     Вызывает Remainder.Split(TEXT("."), &ModuleName, nullptr)
254     Если (FModuleManager::Get().IsModuleLoaded(*ModuleName))
256       Переходит к следующей итерации — continue;
259     Объявляет — const TSharedPtr<IPlugin> Plugin = FindPluginOwningModule(ModuleName);
261     Если (!Plugin.IsValid())
263       Переходит к следующей итерации — continue;
266     Если (Plugin->IsEnabled())
269       Переходит к следующей итерации — continue;
272     Объявляет — const FString PluginName = Plugin->GetName();
273     Вызывает PluginsToEnable.AddUnique(PluginName)
274     Вызывает PluginToAffectedAssets.FindOrAdd(PluginName).AddUnique(LongPackageName)
278 Если (PluginsToEnable.Num() > 0)
280   Вызывает PromptToEnablePlugins(PluginsToEnable, PluginToAffectedAssets)
```

<a id="sym-405009"></a>

## FPackImportWorkflow::OnContentDownloadComplete

Plugins/Fab/Source/Fab/Private/Workflows/PackImportWorkflow.cpp, строка 284 · function

```
void FPackImportWorkflow::OnContentDownloadComplete(const FFabDownloadRequest * Request,const FFabDownloadStats & DownloadStats)
```

AST · строки 284–310

```
286 Если (!DownloadStats.bIsSuccess || DownloadStats.DownloadedFiles.IsEmpty())
288   Вызывает ExpireDownloadNotification(false)
289   Вызывает CancelWorkflow()
290   Завершает вызов без значения
293 Вызывает ExpireDownloadNotification(true)
295 Объявляет — TArray<FString> PathParts;
296 Вызывает DownloadStats.DownloadedFiles[0].ParseIntoArray(PathParts, TEXT("/"))
298 Если (PathParts.Num() >= 2)
300   Записывает в ImportLocation значение "/Game" / PathParts[1]
301   Вызывает UFabLocalAssets::AddLocalAsset(ImportLocation, AssetId)
302   Вызывает FAssetUtils::ScanForAssets(ImportLocation)
303   Вызывает FAssetUtils::SyncContentBrowserToFolder(ImportLocation)
307 Вызывает CheckForDependencies(DownloadStats.DownloadedFiles)
309 Вызывает CompleteWorkflow()
```

<a id="sym-405010"></a>

## FPackImportWorkflow::CreateDownloadNotification

Plugins/Fab/Source/Fab/Private/Workflows/PackImportWorkflow.cpp, строка 312 · function

```
void FPackImportWorkflow::CreateDownloadNotification()
```

AST · строки 312–353

```
315 Объявляет — FNotificationInfo Info(FText::FromString("Downloading..."));
317 Объявляет — TWeakPtr<FFabDownloadRequest> WeakRequest = DownloadRequest;
318 Записывает в ProgressWidget значение SNew(SNotificationProgressWidget) .ProgressText(FText::FromString("Downloading " + AssetName)) .HasButton(true) .ButtonText(FText::FromString("Cancel")) .ButtonToolTip(FText::FromString("Cancel Pack Import")) .OnButtonClicked( FOnClicked::CreateLambda( [WeakRequest]() { FAB_LOG("Import Cancelled"); if (TSharedPtr<FFabDownloadRequest> PinnedRequest = WeakRequest.Pin()) { PinnedRequest->Cancel(); } return FReply::Handled(); } ) )
338 Записывает в Info.bFireAndForget значение false
339 Записывает в Info.FadeOutDuration значение 1.0f
340 Записывает в Info.ExpireDuration значение 0.0f
341 Записывает в Info.bUseThrobber значение true
342 Записывает в Info.bUseSuccessFailIcons значение true
343 Записывает в Info.bAllowThrottleWhenFrameRateIsLow значение false
344 Записывает в Info.bUseLargeFont значение false
345 Записывает в Info.ContentWidget значение ProgressWidget
347 Записывает в DownloadProgressNotification значение FSlateNotificationManager::Get().AddNotification(Info)
349 Если (DownloadProgressNotification.IsValid() && ProgressWidget)
351   Вызывает DownloadProgressNotification->SetCompletionState(SNotificationItem::CS_Pending)
```

<a id="sym-405011"></a>

## FPackImportWorkflow::CreateDownloadNotification::__anond50e3ad30402

Plugins/Fab/Source/Fab/Private/Workflows/PackImportWorkflow.cpp, строка 326 · function

```
FPackImportWorkflow::CreateDownloadNotification::__anond50e3ad30402()
```

Лямбда AST · строки 326–333

```
325 Захват лямбды — [WeakRequest]
327 Вызывает FAB_LOG("Import Cancelled")
328 Если (TSharedPtr<FFabDownloadRequest> PinnedRequest = WeakRequest.Pin())
330   Вызывает PinnedRequest->Cancel()
332 Возвращает FReply::Handled()
```

<a id="sym-405012"></a>

## FPackImportWorkflow::FPackImportWorkflow

Plugins/Fab/Source/Fab/Private/Workflows/PackImportWorkflow.h, строка 15 · prototype

```
FPackImportWorkflow::FPackImportWorkflow(const FString & InAssetId,const FString & InAssetName,const FString & InManifestDownloadUrl,const FString & InBaseUrls)
```

[Разбор связанной реализации](symbols-0405.md#sym-404999)

<a id="sym-405013"></a>

## FPackImportWorkflow::Execute

Plugins/Fab/Source/Fab/Private/Workflows/PackImportWorkflow.h, строка 17 · prototype

```
void FPackImportWorkflow::Execute()
```

[Разбор связанной реализации](symbols-0405.md#sym-405000)

<a id="sym-405014"></a>

## FPackImportWorkflow::DownloadContent

Plugins/Fab/Source/Fab/Private/Workflows/PackImportWorkflow.h, строка 20 · prototype

```
void FPackImportWorkflow::DownloadContent()
```

[Разбор связанной реализации](symbols-0406.md#sym-405001)

<a id="sym-405015"></a>

## FPackImportWorkflow::OnContentDownloadProgress

Plugins/Fab/Source/Fab/Private/Workflows/PackImportWorkflow.h, строка 22 · prototype

```
void FPackImportWorkflow::OnContentDownloadProgress(const FFabDownloadRequest * Request,const FFabDownloadStats & DownloadStats)
```

[Разбор связанной реализации](symbols-0406.md#sym-405002)

<a id="sym-405016"></a>

## FPackImportWorkflow::OnContentDownloadComplete

Plugins/Fab/Source/Fab/Private/Workflows/PackImportWorkflow.h, строка 23 · prototype

```
void FPackImportWorkflow::OnContentDownloadComplete(const FFabDownloadRequest * Request,const FFabDownloadStats & DownloadStats)
```

[Разбор связанной реализации](symbols-0406.md#sym-405009)

<a id="sym-405017"></a>

## FPackImportWorkflow::CreateDownloadNotification

Plugins/Fab/Source/Fab/Private/Workflows/PackImportWorkflow.h, строка 25 · prototype

```
void FPackImportWorkflow::CreateDownloadNotification()
```

[Разбор связанной реализации](symbols-0406.md#sym-405010)

<a id="sym-405018"></a>

## FPluginInstallWorkflow::FPluginInstallWorkflow

Plugins/Fab/Source/Fab/Private/Workflows/PluginInstallWorkflow.cpp, строка 19 · function

```
FPluginInstallWorkflow::FPluginInstallWorkflow(const FString & InAssetId,const FString & InAssetName,const FString & InManifestDownloadUrl,const FString & InBaseUrls,bool bInInstallToEngine)
```

AST · строки 19–23

```
20 Инициализирует — : IFabWorkflow(InAssetId, InAssetName, InManifestDownloadUrl) , BaseUrls(InBaseUrls) , bInstallToEngine(bInInstallToEngine)
23 Пустое тело функции.
```

<a id="sym-405019"></a>

## FPluginInstallWorkflow::Execute

Plugins/Fab/Source/Fab/Private/Workflows/PluginInstallWorkflow.cpp, строка 25 · function

```
void FPluginInstallWorkflow::Execute()
```

Передаёт управление DownloadContent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает DownloadContent()
```

<a id="sym-405020"></a>

## FPluginInstallWorkflow::DownloadContent

Plugins/Fab/Source/Fab/Private/Workflows/PluginInstallWorkflow.cpp, строка 30 · function

```
void FPluginInstallWorkflow::DownloadContent()
```

AST · строки 30–51

```
32 Объявляет — const FString DownloadURL = DownloadUrl + ',' + BaseUrls;
34 Если (bInstallToEngine)
38   Записывает в DownloadLocation значение FPaths::ConvertRelativePathToFull(FPaths::EngineDir() / TEXT(".."))
40 Иначе
42   Записывает в DownloadLocation значение FPaths::ConvertRelativePathToFull(FPaths::ProjectPluginsDir())
45 Записывает в DownloadRequest значение MakeShared<FFabDownloadRequest>(AssetId, DownloadURL, DownloadLocation, EFabDownloadType::BuildPatchInstallRequest)
46 Вызывает DownloadRequest->OnDownloadComplete().AddSP(this, &FPluginInstallWorkflow::OnContentDownloadComplete)
47 Вызывает DownloadRequest->OnDownloadProgress().AddSP(this, &FPluginInstallWorkflow::OnContentDownloadProgress)
48 Вызывает DownloadRequest->ExecuteRequest()
50 Вызывает CreateDownloadNotification()
```

<a id="sym-405021"></a>

## FPluginInstallWorkflow::OnContentDownloadProgress

Plugins/Fab/Source/Fab/Private/Workflows/PluginInstallWorkflow.cpp, строка 53 · function

```
void FPluginInstallWorkflow::OnContentDownloadProgress(const FFabDownloadRequest * Request,const FFabDownloadStats & DownloadStats)
```

Передаёт управление SetDownloadNotificationProgress с аргументами DownloadStats.PercentComplete. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает SetDownloadNotificationProgress(DownloadStats.PercentComplete)
```

<a id="sym-405022"></a>

## FPluginInstallWorkflow::OnContentDownloadComplete

Plugins/Fab/Source/Fab/Private/Workflows/PluginInstallWorkflow.cpp, строка 58 · function

```
void FPluginInstallWorkflow::OnContentDownloadComplete(const FFabDownloadRequest * Request,const FFabDownloadStats & DownloadStats)
```

AST · строки 58–167

```
60 Если (!DownloadStats.bIsSuccess || DownloadStats.DownloadedFiles.IsEmpty())
62   Вызывает ExpireDownloadNotification(false)
63   Вызывает CancelWorkflow()
64   Завершает вызов без значения
67 Объявляет — FString InstalledPluginName;
68 Если (bInstallToEngine)
71   Объявляет — const FString* UpluginRelPath = DownloadStats.DownloadedFiles.FindByPredicate( [](const FString& File) { const FString Ext = FPaths::GetExtension(File); // Also check for "uplugi" due to BPS off-by-one bug truncating filenames return Ext == TEXT("uplugin") || Ext == TEXT("uplugi"); } );
78   Если (!UpluginRelPath)
80     Вызывает FAB_LOG_ERROR("Could not find .uplugin file in downloaded manifest")
81     Вызывает ExpireDownloadNotification(false)
82     Вызывает CancelWorkflow()
83     Завершает вызов без значения
85   Записывает в InstalledPluginName значение FPaths::GetBaseFilename(*UpluginRelPath)
87 Иначе
89   Если (!RelocatePlugin(DownloadStats, InstalledPluginName))
91     Вызывает FAB_LOG_ERROR("Failed to relocate plugin to project plugins directory")
92     Вызывает ExpireDownloadNotification(false)
93     Вызывает CancelWorkflow()
94     Завершает вызов без значения
98 Вызывает AsyncTask(ENamedThreads::GameThread, [InstalledPluginName, bInstallToEngine = bInstallToEngine]() { const TSharedPtr<IPlugin> ExistingPlugin = IPluginManager::Get().FindPlugin(InstalledPluginName); if (ExistingPlugin.IsValid() && ExistingPlugin->IsMounted()) { FAB_LOG("Plugin '%s' is already mounted, skipping", *InstalledPluginName); return; } IPluginManager::Get().MountNewlyCreatedPlugin(InstalledPluginName); TSharedPtr<TWeakPtr<SNotificationItem>> NotificationWeak = MakeShared<TWeakPtr<SNotificationItem>>(); FNotificationInfo Info(FText::Format( NSLOCTEXT("Fab", "PluginInstalled", "{0} installed. Restart the editor to use it."), FText::FromString(InstalledPluginName))); Info.bFireAndForget = false; Info.ButtonDetails.Add(FNotificationButtonInfo( bInstallToEngine ? NSLOCTEXT("Fab", "EnableAndRestart", "Enable and Restart") : NSLOCTEXT("Fab", "RestartNow", "Restart Now"), FText::GetEmpty(), FSimpleDelegate::CreateLambda([InstalledPluginName, bInstallToEngine]() { // Engine-installed plugins need explicit .uproject enablement; // project-installed plugins are auto-discovered on restart. if (bInstallToEngine) { FText FailReason; if (!IProjectManager::Get().SetPluginEnabled(InstalledPluginName, true, FailReason)) { FAB_LOG_ERROR("Failed to enable plugin '%s': %s", *InstalledPluginName, *FailReason.ToString()); return; } if (IProjectManager::Get().IsCurrentProjectDirty()) { if (!IProjectManager::Get().SaveCurrentProjectToDisk(FailReason)) { FAB_LOG_ERROR("Failed to save project after enabling plugin '%s': %s. Restarting to reconcile state.", *InstalledPluginName, *FailReason.ToString()); } } } FUnrealEdMisc::Get().RestartEditor(false); }), SNotificationItem::CS_None )); Info.ButtonDetails.Add(FNotificationButtonInfo( NSLOCTEXT("Fab", "RestartLater", "Restart Later"), FText::GetEmpty(), FSimpleDelegate::CreateLambda([NotificationWeak]() { if (const TSharedPtr<SNotificationItem> Notification = NotificationWeak->Pin()) { Notification->ExpireAndFadeout(); } }), SNotificationItem::CS_None )); TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(Info); *NotificationWeak = Notification; })
164 Вызывает ExpireDownloadNotification(true)
166 Вызывает CompleteWorkflow()
```

<a id="sym-405023"></a>

## FPluginInstallWorkflow::OnContentDownloadComplete::__anon57e2371f0102

Plugins/Fab/Source/Fab/Private/Workflows/PluginInstallWorkflow.cpp, строка 72 · function

```
FPluginInstallWorkflow::OnContentDownloadComplete::__anon57e2371f0102(const FString& File)
```

Лямбда AST · строки 72–76

```
72 Захват лямбды — []
73 Объявляет — const FString Ext = FPaths::GetExtension(File);
75 Возвращает Ext == TEXT("uplugin") || Ext == TEXT("uplugi")
```

<a id="sym-405024"></a>

## FPluginInstallWorkflow::OnContentDownloadComplete::__anon57e2371f0202

Plugins/Fab/Source/Fab/Private/Workflows/PluginInstallWorkflow.cpp, строка 99 · function

```
FPluginInstallWorkflow::OnContentDownloadComplete::__anon57e2371f0202()
```

Лямбда AST · строки 99–162

```
98 Захват лямбды — [InstalledPluginName, bInstallToEngine = bInstallToEngine]
100 Объявляет — const TSharedPtr<IPlugin> ExistingPlugin = IPluginManager::Get().FindPlugin(InstalledPluginName);
101 Если (ExistingPlugin.IsValid() && ExistingPlugin->IsMounted())
103   Вызывает FAB_LOG("Plugin '%s' is already mounted, skipping", *InstalledPluginName)
104   Завершает вызов без значения
107 Вызывает IPluginManager::Get().MountNewlyCreatedPlugin(InstalledPluginName)
109 Объявляет — TSharedPtr<TWeakPtr<SNotificationItem>> NotificationWeak = MakeShared<TWeakPtr<SNotificationItem>>();
111 Объявляет — FNotificationInfo Info(FText::Format( NSLOCTEXT("Fab", "PluginInstalled", "{0} installed. Restart the editor to use it."), FText::FromString(InstalledPluginName)));
114 Записывает в Info.bFireAndForget значение false
116 Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo( bInstallToEngine ? NSLOCTEXT("Fab", "EnableAndRestart", "Enable and Restart") : NSLOCTEXT("Fab", "RestartNow", "Restart Now"), FText::GetEmpty(), FSimpleDelegate::CreateLambda([InstalledPluginName, bInstallToEngine]() { // Engine-installed plugins need explicit .uproject enablement; // project-installed plugins are auto-discovered on restart. if (bInstallToEngine) { FText FailReason; if (!IProjectManager::Get().SetPluginEnabled(InstalledPluginName, true, FailReason)) { FAB_LOG_ERROR("Failed to enable plugin '%s': %s", *InstalledPluginName, *FailReason.ToString()); return; } if (IProjectManager::Get().IsCurrentProjectDirty()) { if (!IProjectManager::Get().SaveCurrentProjectToDisk(FailReason)) { FAB_LOG_ERROR("Failed to save project after enabling plugin '%s': %s. Restarting to reconcile state.", *InstalledPluginName, *FailReason.ToString()); } } } FUnrealEdMisc::Get().RestartEditor(false); }), SNotificationItem::CS_None ))
147 Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo( NSLOCTEXT("Fab", "RestartLater", "Restart Later"), FText::GetEmpty(), FSimpleDelegate::CreateLambda([NotificationWeak]() { if (const TSharedPtr<SNotificationItem> Notification = NotificationWeak->Pin()) { Notification->ExpireAndFadeout(); } }), SNotificationItem::CS_None ))
160 Объявляет — TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(Info);
161 Записывает в *NotificationWeak значение Notification
```

<a id="sym-405025"></a>

## FPluginInstallWorkflow::OnContentDownloadComplete::__anon57e2371f0202::__anon57e2371f0302

Plugins/Fab/Source/Fab/Private/Workflows/PluginInstallWorkflow.cpp, строка 122 · function

```
FPluginInstallWorkflow::OnContentDownloadComplete::__anon57e2371f0202::__anon57e2371f0302()
```

Лямбда AST · строки 122–143

```
121 Захват лямбды — [InstalledPluginName, bInstallToEngine]
125 Если (bInstallToEngine)
127   Объявляет — FText FailReason;
128   Если (!IProjectManager::Get().SetPluginEnabled(InstalledPluginName, true, FailReason))
130     Вызывает FAB_LOG_ERROR("Failed to enable plugin '%s': %s", *InstalledPluginName, *FailReason.ToString())
131     Завершает вызов без значения
134   Если (IProjectManager::Get().IsCurrentProjectDirty())
136     Если (!IProjectManager::Get().SaveCurrentProjectToDisk(FailReason))
138       Вызывает FAB_LOG_ERROR("Failed to save project after enabling plugin '%s': %s. Restarting to reconcile state.", *InstalledPluginName, *FailReason.ToString())
142 Вызывает FUnrealEdMisc::Get().RestartEditor(false)
```

<a id="sym-405026"></a>

## FPluginInstallWorkflow::OnContentDownloadComplete::__anon57e2371f0202::__anon57e2371f0402

Plugins/Fab/Source/Fab/Private/Workflows/PluginInstallWorkflow.cpp, строка 151 · function

```
FPluginInstallWorkflow::OnContentDownloadComplete::__anon57e2371f0202::__anon57e2371f0402()
```

Лямбда AST · строки 151–156

```
150 Захват лямбды — [NotificationWeak]
152 Если (const TSharedPtr<SNotificationItem> Notification = NotificationWeak->Pin())
154   Вызывает Notification->ExpireAndFadeout()
```

<a id="sym-405027"></a>

## FPluginInstallWorkflow::RelocatePlugin

Plugins/Fab/Source/Fab/Private/Workflows/PluginInstallWorkflow.cpp, строка 169 · function

```
bool FPluginInstallWorkflow::RelocatePlugin(const FFabDownloadStats & DownloadStats,FString & OutPluginName) const
```

AST · строки 169–227

```
171 Объявляет — const FString* UPluginFilePath = DownloadStats.DownloadedFiles.FindByPredicate( [](const FString& File) { const FString Ext = FPaths::GetExtension(File); // Also check for "uplugi" due to BPS off-by-one bug truncating filenames return Ext == TEXT("uplugin") || Ext == TEXT("uplugi"); } );
180 Если (!UPluginFilePath)
182   Вызывает FAB_LOG_ERROR("Could not find .uplugin file in downloaded manifest")
183   Возвращает false
187 Объявляет — const FString PluginDir = FPaths::GetPath(*UPluginFilePath);
188 Объявляет — const FString PluginName = FPaths::GetBaseFilename(*UPluginFilePath);
189 Объявляет — const FString PluginSrcDir = DownloadLocation / PluginDir;
190 Объявляет — const FString PluginDestDir = DownloadLocation / TEXT("Marketplace") / PluginName;
192 Записывает в OutPluginName значение PluginName
194 Если (PluginSrcDir == PluginDestDir)
196   Возвращает true
199 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
201 Если (!PlatformFile.DirectoryExists(*PluginSrcDir))
203   Вызывает FAB_LOG_ERROR("Plugin source directory not found after install: %s", *PluginSrcDir)
204   Возвращает false
207 Вызывает FAB_LOG("Relocating plugin from '%s' to '%s'", *PluginSrcDir, *PluginDestDir)
209 Если (!PlatformFile.CopyDirectoryTree(*PluginDestDir, *PluginSrcDir, true))
211   Вызывает FAB_LOG_ERROR("Failed to copy plugin directory to '%s'", *PluginDestDir)
212   Возвращает false
216 Вызывает IFileManager::Get().DeleteDirectory(*PluginSrcDir, false, true)
219 Объявляет — int32 SlashIdx;
220 Если (PluginDir.FindChar(TEXT('/'), SlashIdx))
222   Объявляет — const FString NestedRoot = DownloadLocation / PluginDir.Left(SlashIdx);
223   Вызывает IFileManager::Get().DeleteDirectory(*NestedRoot, false, true)
226 Возвращает true
```

<a id="sym-405028"></a>

## FPluginInstallWorkflow::RelocatePlugin::__anon57e2371f0502

Plugins/Fab/Source/Fab/Private/Workflows/PluginInstallWorkflow.cpp, строка 173 · function

```
FPluginInstallWorkflow::RelocatePlugin::__anon57e2371f0502(const FString& File)
```

Лямбда AST · строки 173–177

```
172 Захват лямбды — []
174 Объявляет — const FString Ext = FPaths::GetExtension(File);
176 Возвращает Ext == TEXT("uplugin") || Ext == TEXT("uplugi")
```

<a id="sym-405029"></a>

## FPluginInstallWorkflow::CreateDownloadNotification

Plugins/Fab/Source/Fab/Private/Workflows/PluginInstallWorkflow.cpp, строка 229 · function

```
void FPluginInstallWorkflow::CreateDownloadNotification()
```

AST · строки 229–270

```
232 Объявляет — FNotificationInfo Info(FText::FromString("Downloading..."));
234 Объявляет — TWeakPtr<FFabDownloadRequest> WeakRequest = DownloadRequest;
235 Записывает в ProgressWidget значение SNew(SNotificationProgressWidget) .ProgressText(FText::FromString("Downloading " + AssetName)) .HasButton(true) .ButtonText(FText::FromString("Cancel")) .ButtonToolTip(FText::FromString("Cancel Plugin Install")) .OnButtonClicked( FOnClicked::CreateLambda( [WeakRequest]() { FAB_LOG("Install Cancelled"); if (TSharedPtr<FFabDownloadRequest> PinnedRequest = WeakRequest.Pin()) { PinnedRequest->Cancel(); } return FReply::Handled(); } ) )
255 Записывает в Info.bFireAndForget значение false
256 Записывает в Info.FadeOutDuration значение 1.0f
257 Записывает в Info.ExpireDuration значение 0.0f
258 Записывает в Info.bUseThrobber значение true
259 Записывает в Info.bUseSuccessFailIcons значение true
260 Записывает в Info.bAllowThrottleWhenFrameRateIsLow значение false
261 Записывает в Info.bUseLargeFont значение false
262 Записывает в Info.ContentWidget значение ProgressWidget
264 Записывает в DownloadProgressNotification значение FSlateNotificationManager::Get().AddNotification(Info)
266 Если (DownloadProgressNotification.IsValid() && ProgressWidget)
268   Вызывает DownloadProgressNotification->SetCompletionState(SNotificationItem::CS_Pending)
```

<a id="sym-405030"></a>

## FPluginInstallWorkflow::CreateDownloadNotification::__anon57e2371f0602

Plugins/Fab/Source/Fab/Private/Workflows/PluginInstallWorkflow.cpp, строка 243 · function

```
FPluginInstallWorkflow::CreateDownloadNotification::__anon57e2371f0602()
```

Лямбда AST · строки 243–250

```
242 Захват лямбды — [WeakRequest]
244 Вызывает FAB_LOG("Install Cancelled")
245 Если (TSharedPtr<FFabDownloadRequest> PinnedRequest = WeakRequest.Pin())
247   Вызывает PinnedRequest->Cancel()
249 Возвращает FReply::Handled()
```

<a id="sym-405031"></a>

## FPluginInstallWorkflow::SetDownloadNotificationProgress

Plugins/Fab/Source/Fab/Private/Workflows/PluginInstallWorkflow.cpp, строка 272 · function

```
void FPluginInstallWorkflow::SetDownloadNotificationProgress(const float Progress) const
```

AST · строки 272–282

```
274 Если (Progress > 100.0f || Progress < 0.0f)
276   Завершает вызов без значения
278 Если (DownloadProgressNotification.IsValid() && ProgressWidget)
280   Вызывает ProgressWidget->SetProgressPercent(Progress)
```

<a id="sym-405032"></a>

## FPluginInstallWorkflow::ExpireDownloadNotification

Plugins/Fab/Source/Fab/Private/Workflows/PluginInstallWorkflow.cpp, строка 284 · function

```
void FPluginInstallWorkflow::ExpireDownloadNotification(bool bSuccess) const
```

AST · строки 284–291

```
286 Если (DownloadProgressNotification.IsValid())
288   Вызывает DownloadProgressNotification->SetCompletionState(bSuccess ? SNotificationItem::CS_Success : SNotificationItem::CS_Fail)
289   Вызывает DownloadProgressNotification->ExpireAndFadeout()
```

<a id="sym-405033"></a>

## FPluginInstallWorkflow::FPluginInstallWorkflow

Plugins/Fab/Source/Fab/Private/Workflows/PluginInstallWorkflow.h, строка 13 · prototype

```
FPluginInstallWorkflow::FPluginInstallWorkflow(const FString & InAssetId,const FString & InAssetName,const FString & InManifestDownloadUrl,const FString & InBaseUrls,bool bInInstallToEngine)
```

[Разбор связанной реализации](symbols-0406.md#sym-405018)

<a id="sym-405034"></a>

## FPluginInstallWorkflow::Execute

Plugins/Fab/Source/Fab/Private/Workflows/PluginInstallWorkflow.h, строка 15 · prototype

```
void FPluginInstallWorkflow::Execute()
```

[Разбор связанной реализации](symbols-0406.md#sym-405019)

<a id="sym-405035"></a>

## FPluginInstallWorkflow::DownloadContent

Plugins/Fab/Source/Fab/Private/Workflows/PluginInstallWorkflow.h, строка 18 · prototype

```
void FPluginInstallWorkflow::DownloadContent()
```

[Разбор связанной реализации](symbols-0406.md#sym-405020)

<a id="sym-405036"></a>

## FPluginInstallWorkflow::OnContentDownloadProgress

Plugins/Fab/Source/Fab/Private/Workflows/PluginInstallWorkflow.h, строка 20 · prototype

```
void FPluginInstallWorkflow::OnContentDownloadProgress(const FFabDownloadRequest * Request,const FFabDownloadStats & DownloadStats)
```

[Разбор связанной реализации](symbols-0406.md#sym-405021)

<a id="sym-405037"></a>

## FPluginInstallWorkflow::OnContentDownloadComplete

Plugins/Fab/Source/Fab/Private/Workflows/PluginInstallWorkflow.h, строка 21 · prototype

```
void FPluginInstallWorkflow::OnContentDownloadComplete(const FFabDownloadRequest * Request,const FFabDownloadStats & DownloadStats)
```

[Разбор связанной реализации](symbols-0406.md#sym-405022)

<a id="sym-405038"></a>

## FPluginInstallWorkflow::CreateDownloadNotification

Plugins/Fab/Source/Fab/Private/Workflows/PluginInstallWorkflow.h, строка 24 · prototype

```
void FPluginInstallWorkflow::CreateDownloadNotification()
```

[Разбор связанной реализации](symbols-0406.md#sym-405029)

<a id="sym-405039"></a>

## FPluginInstallWorkflow::SetDownloadNotificationProgress

Plugins/Fab/Source/Fab/Private/Workflows/PluginInstallWorkflow.h, строка 25 · prototype

```
void FPluginInstallWorkflow::SetDownloadNotificationProgress(const float Progress) const
```

[Разбор связанной реализации](symbols-0406.md#sym-405031)

<a id="sym-405040"></a>

## FPluginInstallWorkflow::ExpireDownloadNotification

Plugins/Fab/Source/Fab/Private/Workflows/PluginInstallWorkflow.h, строка 26 · prototype

```
void FPluginInstallWorkflow::ExpireDownloadNotification(bool bSuccess) const
```

[Разбор связанной реализации](symbols-0406.md#sym-405032)

<a id="sym-405041"></a>

## FPluginInstallWorkflow::RelocatePlugin

Plugins/Fab/Source/Fab/Private/Workflows/PluginInstallWorkflow.h, строка 28 · prototype

```
bool FPluginInstallWorkflow::RelocatePlugin(const FFabDownloadStats & DownloadStats,FString & OutPluginName) const
```

[Разбор связанной реализации](symbols-0406.md#sym-405027)

<a id="sym-405042"></a>

## FQuixelDragDropWorkflow::FQuixelDragDropWorkflow

Plugins/Fab/Source/Fab/Private/Workflows/QuixelDragDropWorkflow.cpp, строка 21 · function

```
FQuixelDragDropWorkflow::FQuixelDragDropWorkflow(const FString & InAssetId,const FString & InAssetName,const FString & InListingType)
```

AST · строки 21–26

```
22 Инициализирует — : FQuixelImportWorkflow(InAssetId, InAssetName, "") , ListingType(InListingType)
25 Записывает в bIsDragDropWorkflow значение true
```

<a id="sym-405043"></a>

## FQuixelDragDropWorkflow::Execute

Plugins/Fab/Source/Fab/Private/Workflows/QuixelDragDropWorkflow.cpp, строка 28 · function

```
void FQuixelDragDropWorkflow::Execute()
```

AST · строки 28–138

```
30 Объявляет — FAssetData PlaceHolderAsset;
31 Объявляет — EDragAssetType DragAssetType;
33 Если (ListingType == "3d-model")
35   Записывает в PlaceHolderAsset значение FAssetData(FSoftObjectPath("/Fab/Placeholders/MeshPlaceholder.MeshPlaceholder").TryLoad())
36   Записывает в DragAssetType значение EDragAssetType::Mesh
38 Иначе
38   Если (ListingType == "material")
40     Объявляет — const FString SurfaceInstancePath = TEXT("/Fab/Materials/Standard/M_MS_Srf.M_MS_Srf");
41     Записывает в PlaceHolderAsset значение IAssetRegistry::Get()->GetAssetByObjectPath(FSoftObjectPath(SurfaceInstancePath))
42     Записывает в DragAssetType значение EDragAssetType::Material
44   Иначе
44     Если (ListingType == "decal")
46       Объявляет — const FString DecalInstancePath = TEXT("/Fab/Placeholders/DecalPlaceholder.DecalPlaceholder");
47       Записывает в PlaceHolderAsset значение IAssetRegistry::Get()->GetAssetByObjectPath(FSoftObjectPath(DecalInstancePath))
48       Записывает в DragAssetType значение EDragAssetType::Decal
50     Иначе
52       Вызывает FAB_LOG_ERROR("Listing type not supported: %s", *ListingType)
53       Вызывает CancelWorkflow()
54       Завершает вызов без значения
57 Объявляет — const FString* CachedPath = UFabLocalAssets::FindPath(AssetId);
58 Если (CachedPath && !CachedPath->IsEmpty())
60   Объявляет — const FString& ImportedAssetName = FPaths::GetPathLeaf(*CachedPath);
61   Объявляет — const FString& Type = FPaths::GetPathLeaf(CachedPath->Left(CachedPath->Len() - ImportedAssetName.Len() - 1));
62   Вызывает FAB_LOG("The type - %s", *Type)
65   Объявляет — const UFabSettings* FabSettings = GetDefault<UFabSettings>();
66   Объявляет — FString PreferredQuality = "Medium";
67   Если (FabSettings->PreferredQualityTier == EFabPreferredQualityTier::Low)
69     Записывает в PreferredQuality значение "Low"
71   Иначе
71     Если (FabSettings->PreferredQualityTier == EFabPreferredQualityTier::Medium)
73       Записывает в PreferredQuality значение "Medium"
75     Иначе
75       Если (FabSettings->PreferredQualityTier == EFabPreferredQualityTier::High)
77         Записывает в PreferredQuality значение "High"
79       Иначе
79         Если (FabSettings->PreferredQualityTier == EFabPreferredQualityTier::Raw)
81           Записывает в PreferredQuality значение "Raw"
84   Объявляет — const FString FullAssetPath = *CachedPath / PreferredQuality;
85   Вызывает FAB_LOG("Full path %s", *FullAssetPath)
87   Если (FAssetData CachedData; CheckForCachedAsset(FullAssetPath, CachedData))
89     Записывает в DragOperation значение MakeUnique<FDragImportOperation>(CachedData, DragAssetType)
90     Вызывает FQuixelImportWorkflow::CompleteWorkflow()
91     Завершает вызов без значения
95 Записывает в DragOperation значение MakeUnique<FDragImportOperation>(PlaceHolderAsset, DragAssetType)
97 Объявляет — TWeakObjectPtr<UFabBrowserApi> WeakApi = FFabBrowser::GetBrowserApi();
98 Объявляет — UFabBrowserApi* FabBrowserApi = WeakApi.Get();
99 Если (!FabBrowserApi)
101   Вызывает CancelWorkflow()
102   Завершает вызов без значения
105 Объявляет — auto OnDragInfoSuccess = [this, WeakThis = AsWeak(), WeakApi](const FString& InDownloadUrl, const FFabAssetMetadata& AssetMetadata) { // The bridge holds this callback but the registry owns the workflow, which can be released first. const TSharedPtr<IFabWorkflow> PinnedThis = WeakThis.Pin(); if (!PinnedThis.IsValid()) { return; } // An empty asset id means the bridge is being destroyed and no url will arrive. if (AssetMetadata.AssetId.IsEmpty() || AssetId == AssetMetadata.AssetId) { if (InDownloadUrl.IsEmpty()) { CancelWorkflow(); } else { DownloadUrl = InDownloadUrl; DownloadContent(); } if (SignedUrlHandle.IsValid()) { if (UFabBrowserApi* Api = WeakApi.Get()) { Api->RemoveSignedUrlHandle(SignedUrlHandle); } SignedUrlHandle.Reset(); } } };
137 Записывает в SignedUrlHandle значение FabBrowserApi->AddSignedUrlCallback(OnDragInfoSuccess)
```

<a id="sym-405044"></a>

## FQuixelDragDropWorkflow::Execute::__anonf16a4e840102

Plugins/Fab/Source/Fab/Private/Workflows/QuixelDragDropWorkflow.cpp, строка 106 · function

```
FQuixelDragDropWorkflow::Execute::__anonf16a4e840102(const FString& InDownloadUrl, const FFabAssetMetadata& AssetMetadata)
```

Лямбда AST · строки 106–135

```
105 Захват лямбды — [this, WeakThis = AsWeak(), WeakApi]
108 Объявляет — const TSharedPtr<IFabWorkflow> PinnedThis = WeakThis.Pin();
109 Если (!PinnedThis.IsValid())
111   Завершает вызов без значения
115 Если (AssetMetadata.AssetId.IsEmpty() || AssetId == AssetMetadata.AssetId)
117   Если (InDownloadUrl.IsEmpty())
119     Вызывает CancelWorkflow()
121   Иначе
123     Записывает в DownloadUrl значение InDownloadUrl
124     Вызывает DownloadContent()
126   Если (SignedUrlHandle.IsValid())
128     Если (UFabBrowserApi* Api = WeakApi.Get())
130       Вызывает Api->RemoveSignedUrlHandle(SignedUrlHandle)
132     Вызывает SignedUrlHandle.Reset()
```

<a id="sym-405045"></a>

## FQuixelDragDropWorkflow::OnContentDownloadProgress

Plugins/Fab/Source/Fab/Private/Workflows/QuixelDragDropWorkflow.cpp, строка 140 · function

```
void FQuixelDragDropWorkflow::OnContentDownloadProgress(const FFabDownloadRequest * Request,const FFabDownloadStats & DownloadStats)
```

AST · строки 140–165

```
142 Вызывает FQuixelImportWorkflow::OnContentDownloadProgress(Request, DownloadStats)
144 Если (DownloadStats.PercentComplete > 100.0f || DownloadStats.PercentComplete < 0.0f)
146   Завершает вызов без значения
148 Если (DragOperation)
150   Объявляет — const TWeakObjectPtr<AActor>& SpawnedActor = DragOperation->GetSpawnedActor();
151   Если (!SpawnedActor.IsValid())
151     Завершает вызов без значения
153   Если (UMeshComponent* const MeshComponent = SpawnedActor->GetComponentByClass<UMeshComponent>())
155     Если (MeshComponent->GetNumOverrideMaterials() == 0)
157       Вызывает MeshComponent->SetMaterial(0, UMaterialInstanceDynamic::Create(MeshComponent->GetMaterial(0), MeshComponent))
159     Если (UMaterialInstanceDynamic* const Material = Cast<UMaterialInstanceDynamic>(MeshComponent->GetMaterial(0)))
161       Вызывает Material->SetScalarParameterValue("Progress", DownloadStats.PercentComplete / 100.0f)
```

<a id="sym-405046"></a>

## FQuixelDragDropWorkflow::CompleteWorkflow

Plugins/Fab/Source/Fab/Private/Workflows/QuixelDragDropWorkflow.cpp, строка 167 · function

```
void FQuixelDragDropWorkflow::CompleteWorkflow()
```

AST · строки 167–198

```
169 Объявляет — const UObject* ImportedAsset = nullptr;
170 Объявляет — EDragAssetType AssetType = EDragAssetType::Mesh;
172 Если (ListingType == "3d-model")
174   Записывает в AssetType значение EDragAssetType::Mesh
175   Записывает в ImportedAsset значение GetImportedObjectOfType<UStaticMesh>()
177 Если (ListingType == "material")
179   Записывает в AssetType значение EDragAssetType::Material
180   Записывает в ImportedAsset значение GetImportedObjectOfType<UMaterialInterface>()
182 Иначе
182   Если (ListingType == "decal")
184     Записывает в AssetType значение EDragAssetType::Decal
185     Записывает в ImportedAsset значение GetImportedObjectOfType<UMaterialInterface>()
188 Если (ImportedAsset)
190   Вызывает DragOperation->UpdateDraggedAsset(ImportedAsset, AssetType)
191   Вызывает FQuixelImportWorkflow::CompleteWorkflow()
193 Иначе
195   Вызывает FAB_LOG_ERROR("Drag and Drop failed for Megascan Asset %s", *AssetName)
196   Вызывает CancelWorkflow()
```

<a id="sym-405047"></a>

## FQuixelDragDropWorkflow::CancelWorkflow

Plugins/Fab/Source/Fab/Private/Workflows/QuixelDragDropWorkflow.cpp, строка 200 · function

```
void FQuixelDragDropWorkflow::CancelWorkflow()
```

AST · строки 200–207

```
202 Если (DragOperation)
204   Вызывает DragOperation->CancelOperation()
206 Вызывает FQuixelImportWorkflow::CancelWorkflow()
```

<a id="sym-405048"></a>

## FQuixelDragDropWorkflow::CheckForCachedAsset

Plugins/Fab/Source/Fab/Private/Workflows/QuixelDragDropWorkflow.cpp, строка 209 · function

```
bool FQuixelDragDropWorkflow::CheckForCachedAsset(const FString & SearchPath,FAssetData & CachedMeshData) const
```

AST · строки 209–231

```
211 Объявляет — FARFilter Filter;
212 Вызывает Filter.PackagePaths.Add(FName(*SearchPath))
213 Если (ListingType == "3d-model")
215   Вызывает Filter.ClassPaths.Add(UStaticMesh::StaticClass()->GetClassPathName())
217 Иначе
217   Если (ListingType == "material" || ListingType == "decal")
219     Вызывает Filter.ClassPaths.Add(UMaterialInstanceConstant::StaticClass()->GetClassPathName())
221 Записывает в Filter.bRecursivePaths значение true
223 Объявляет — TArray<FAssetData> AssetDataList;
224 Вызывает IAssetRegistry::Get()->GetAssets(Filter, AssetDataList)
225 Если (!AssetDataList.IsEmpty())
227   Записывает в CachedMeshData значение MoveTemp(AssetDataList[0])
228   Возвращает true
230 Возвращает false
```

<a id="sym-405049"></a>

## FQuixelDragDropWorkflow::FQuixelDragDropWorkflow

Plugins/Fab/Source/Fab/Private/Workflows/QuixelDragDropWorkflow.h, строка 14 · prototype

```
FQuixelDragDropWorkflow::FQuixelDragDropWorkflow(const FString & InAssetId,const FString & InAssetName,const FString & InListingType)
```

[Разбор связанной реализации](symbols-0406.md#sym-405042)

<a id="sym-405050"></a>

## FQuixelDragDropWorkflow::Execute

Plugins/Fab/Source/Fab/Private/Workflows/QuixelDragDropWorkflow.h, строка 16 · prototype

```
void FQuixelDragDropWorkflow::Execute()
```

[Разбор связанной реализации](symbols-0406.md#sym-405043)

<a id="sym-405051"></a>

## FQuixelDragDropWorkflow::OnContentDownloadProgress

Plugins/Fab/Source/Fab/Private/Workflows/QuixelDragDropWorkflow.h, строка 18 · prototype

```
void FQuixelDragDropWorkflow::OnContentDownloadProgress(const FFabDownloadRequest * Request,const FFabDownloadStats & DownloadStats)
```

[Разбор связанной реализации](symbols-0406.md#sym-405045)

<a id="sym-405052"></a>

## FQuixelDragDropWorkflow::CompleteWorkflow

Plugins/Fab/Source/Fab/Private/Workflows/QuixelDragDropWorkflow.h, строка 20 · prototype

```
void FQuixelDragDropWorkflow::CompleteWorkflow()
```

[Разбор связанной реализации](symbols-0406.md#sym-405046)

<a id="sym-405053"></a>

## FQuixelDragDropWorkflow::CancelWorkflow

Plugins/Fab/Source/Fab/Private/Workflows/QuixelDragDropWorkflow.h, строка 21 · prototype

```
void FQuixelDragDropWorkflow::CancelWorkflow()
```

[Разбор связанной реализации](symbols-0406.md#sym-405047)

<a id="sym-405054"></a>

## FQuixelDragDropWorkflow::CheckForCachedAsset

Plugins/Fab/Source/Fab/Private/Workflows/QuixelDragDropWorkflow.h, строка 24 · prototype

```
bool FQuixelDragDropWorkflow::CheckForCachedAsset(const FString & SearchPath,FAssetData & CachedMeshData) const
```

[Разбор связанной реализации](symbols-0406.md#sym-405048)

<a id="sym-405055"></a>

## GetMajorVersion

Plugins/Fab/Source/Fab/Private/Workflows/QuixelImportWorkflow.cpp, строка 33 · function

```
int32 GetMajorVersion(const FString & Version)
```

AST · строки 33–41

```
35 Объявляет — int32 DotIndex;
36 Если (Version.FindChar(TEXT('.'), DotIndex))
38   Возвращает FCString::Atoi(*Version.Left(DotIndex))
40 Возвращает FCString::Atoi(*Version)
```

<a id="sym-405056"></a>

## ExtractTierNameFromFilename

Plugins/Fab/Source/Fab/Private/Workflows/QuixelImportWorkflow.cpp, строка 43 · function

```
FString ExtractTierNameFromFilename(const FString & FileName)
```

AST · строки 43–70

```
45 Если (FileName.IsEmpty())
46   Возвращает ""
49 Объявляет — const FString CleanFileName = FPaths::GetBaseFilename(FileName);
52 Объявляет — TArray<FString> SplitString;
53 Вызывает CleanFileName.ParseIntoArray(SplitString, TEXT("_"), true)
56 Объявляет — const FString TierString = SplitString.Last();
59 Объявляет — const int32 Tier = TierString.IsNumeric() ? FCString::Atoi(*TierString) : -1;
60 Если (Tier == 0)
61   Возвращает "Raw"
62 Если (Tier == 1)
63   Возвращает "High"
64 Если (Tier == 2)
65   Возвращает "Medium"
66 Если (Tier == 3)
67   Возвращает "Low"
69 Возвращает ""
```

<a id="sym-405057"></a>

## FQuixelImportWorkflow::FQuixelImportWorkflow

Plugins/Fab/Source/Fab/Private/Workflows/QuixelImportWorkflow.cpp, строка 72 · function

```
FQuixelImportWorkflow::FQuixelImportWorkflow(const FString & InAssetId,const FString & InAssetName,const FString & InDownloadURL)
```

AST · строки 72–74

```
73 Инициализирует — : IFabWorkflow(InAssetId, InAssetName, InDownloadURL)
74 Пустое тело функции.
```

<a id="sym-405058"></a>

## FQuixelImportWorkflow::Execute

Plugins/Fab/Source/Fab/Private/Workflows/QuixelImportWorkflow.cpp, строка 76 · function

```
void FQuixelImportWorkflow::Execute()
```

Передаёт управление DownloadContent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает DownloadContent()
```

<a id="sym-405059"></a>

## FQuixelImportWorkflow::DownloadContent

Plugins/Fab/Source/Fab/Private/Workflows/QuixelImportWorkflow.cpp, строка 81 · function

```
void FQuixelImportWorkflow::DownloadContent()
```

AST · строки 81–91

```
83 Объявляет — const FString DownloadLocation = FFabAssetsCache::GetCacheLocation() / AssetId;
85 Записывает в DownloadRequest значение MakeShared<FFabDownloadRequest>(AssetId, DownloadUrl, DownloadLocation, EFabDownloadType::HTTP)
86 Вызывает DownloadRequest->OnDownloadProgress().AddSP(this, &FQuixelImportWorkflow::OnContentDownloadProgress)
87 Вызывает DownloadRequest->OnDownloadComplete().AddSP(this, &FQuixelImportWorkflow::OnContentDownloadComplete)
88 Вызывает DownloadRequest->ExecuteRequest()
90 Вызывает CreateDownloadNotification()
```

<a id="sym-405060"></a>

## FQuixelImportWorkflow::OnContentDownloadComplete

Plugins/Fab/Source/Fab/Private/Workflows/QuixelImportWorkflow.cpp, строка 93 · function

```
void FQuixelImportWorkflow::OnContentDownloadComplete(const FFabDownloadRequest * Request,const FFabDownloadStats & Stats)
```

AST · строки 93–129

```
95 Если (!Stats.bIsSuccess)
97   Вызывает FAB_LOG_ERROR("Failed to download Megascans Asset %s", *AssetId)
98   Вызывает ExpireDownloadNotification(false)
99   Вызывает CancelWorkflow()
100   Завершает вызов без значения
103 Объявляет — const FString& ZipArchive = Stats.DownloadedFiles[0];
104 Объявляет — const FString ExtractLocation = FPaths::GetBaseFilename(ZipArchive, false) + "_extracted";
105 Если (!FAssetUtils::Unzip(ZipArchive, ExtractLocation))
107   Вызывает FAB_LOG_ERROR("Failed to unzip Megascans Asset %s", *AssetId)
108   Вызывает ExpireDownloadNotification(false)
109   Вызывает CancelWorkflow()
110   Завершает вызов без значения
113 Объявляет — IPlatformFile& FileManager = FPlatformFileManager::Get().GetPlatformFile();
115 Объявляет — TArray<FString> ImportFiles;
116 Вызывает FileManager.FindFiles(ImportFiles, *ExtractLocation, TEXT(".gltf"))
117 Вызывает FileManager.FindFiles(ImportFiles, *ExtractLocation, TEXT(".json"))
119 Если (ImportFiles.Num() != 2)
121   Вызывает FAB_LOG_ERROR("Import files not found for %s", *AssetId)
122   Вызывает ExpireDownloadNotification(false)
123   Вызывает CancelWorkflow()
124   Завершает вызов без значения
127 Вызывает ExpireDownloadNotification(true)
128 Вызывает ImportContent(ImportFiles)
```

<a id="sym-405061"></a>

## FQuixelImportWorkflow::CompleteWorkflow

Plugins/Fab/Source/Fab/Private/Workflows/QuixelImportWorkflow.cpp, строка 131 · function

```
void FQuixelImportWorkflow::CompleteWorkflow()
```

AST · строки 131–135

```
133 Вызывает FAssetUtils::SyncContentBrowserToFolder(ImportLocation, !bIsDragDropWorkflow)
134 Вызывает IFabWorkflow::CompleteWorkflow()
```

<a id="sym-405062"></a>

## FQuixelImportWorkflow::OnContentDownloadProgress

Plugins/Fab/Source/Fab/Private/Workflows/QuixelImportWorkflow.cpp, строка 137 · function

```
void FQuixelImportWorkflow::OnContentDownloadProgress(const FFabDownloadRequest * Request,const FFabDownloadStats & DownloadStats)
```

Передаёт управление SetDownloadNotificationProgress с аргументами DownloadStats.PercentComplete. Сам вызов записан как отдельная инструкция.

AST · строки 137–140

```
139 Вызывает SetDownloadNotificationProgress(DownloadStats.PercentComplete)
```

<a id="sym-405063"></a>

## MakeDestPackagePath

Plugins/Fab/Source/Fab/Private/Workflows/QuixelImportWorkflow.cpp, строка 143 · function

```
FString MakeDestPackagePath(const FString & SourcePackagePath,const FString & PluginMount,const FString & DestRoot)
```

AST · строки 143–151

```
146 Объявляет — FString Relative = SourcePackagePath;
147 Вызывает Relative.RemoveFromStart(PluginMount)
149 Объявляет — const FString PluginFolderName = PluginMount.Mid(1, PluginMount.Len() - 2);
150 Возвращает DestRoot / PluginFolderName / Relative
```

<a id="sym-405064"></a>

## GatherDependencies

Plugins/Fab/Source/Fab/Private/Workflows/QuixelImportWorkflow.cpp, строка 153 · function

```
void GatherDependencies(const IAssetRegistry & AssetRegistry,const FName & PackageName,TSet<FName> & OutPackages)
```

AST · строки 153–177

```
155 Объявляет — TArray<FName> Deps;
156 Вызывает FAB_LOG("GatherDependencies for %s", *PackageName.ToString())
157 Вызывает AssetRegistry.GetDependencies( PackageName, Deps, UE::AssetRegistry::EDependencyCategory::Package, UE::AssetRegistry::EDependencyQuery::NoRequirements )
163 Перебор — for (const FName& Dep : Deps)
165   Объявляет — const FString DepStr = Dep.ToString();
166   Если (DepStr.StartsWith(FabPluginMount))
168     Объявляет — bool bAlreadyInSet = false;
169     Вызывает OutPackages.Add(Dep, &bAlreadyInSet)
170     Если (!bAlreadyInSet)
172       Вызывает FAB_LOG("Dependency: %s", *DepStr)
173       Вызывает GatherDependencies(AssetRegistry, Dep, OutPackages)
```

<a id="sym-405065"></a>

## CollectMaterialPackages

Plugins/Fab/Source/Fab/Private/Workflows/QuixelImportWorkflow.cpp, строка 181 · function

```
FString CollectMaterialPackages(const IAssetRegistry & AssetRegistry,const TSoftObjectPtr<UMaterialInterface> & Material,TMap<FString,FString> & InOutPackageRemap)
```

AST · строки 181–218

```
186 Объявляет — const FSoftObjectPath SourceObjectPath = Material.ToSoftObjectPath();
187 Объявляет — const FName SourcePackageFName = SourceObjectPath.GetLongPackageFName();
188 Объявляет — const FString SourcePackageName = SourcePackageFName.ToString();
189 Объявляет — const FString SourceAssetName = SourceObjectPath.GetAssetName();
191 Вызывает FAB_LOG("CollectMaterialPackages: %s", *SourcePackageName)
193 Объявляет — TSet<FName> DependencyPackages;
194 Вызывает GatherDependencies(AssetRegistry, SourcePackageFName, DependencyPackages)
196 Объявляет — auto AddToRemap = [&](const FString& SrcPkg) { if (InOutPackageRemap.Contains(SrcPkg)) { return; } const FString SrcFolder = FPackageName::GetLongPackagePath(SrcPkg); const FString DestFolder = MakeDestPackagePath(SrcFolder, FabPluginMount, GameDestRoot); InOutPackageRemap.Add(SrcPkg, DestFolder / FPackageName::GetShortName(SrcPkg)); };
208 Перебор — for (const FName& Dep : DependencyPackages)
210   Вызывает AddToRemap(Dep.ToString())
213 Вызывает AddToRemap(SourcePackageName)
215 Объявляет — const FString SrcFolder = FPackageName::GetLongPackagePath(SourcePackageName);
216 Объявляет — const FString DestFolder = MakeDestPackagePath(SrcFolder, FabPluginMount, GameDestRoot);
217 Возвращает DestFolder / FPackageName::GetShortName(SourcePackageName) + TEXT(".") + SourceAssetName
```

<a id="sym-405066"></a>

## CollectMaterialPackages::__anonf2203bcc0102

Plugins/Fab/Source/Fab/Private/Workflows/QuixelImportWorkflow.cpp, строка 197 · function

```
CollectMaterialPackages::__anonf2203bcc0102(const FString& SrcPkg)
```

Лямбда AST · строки 197–206

```
196 Захват лямбды — [&]
198 Если (InOutPackageRemap.Contains(SrcPkg))
200   Завершает вызов без значения
203 Объявляет — const FString SrcFolder = FPackageName::GetLongPackagePath(SrcPkg);
204 Объявляет — const FString DestFolder = MakeDestPackagePath(SrcFolder, FabPluginMount, GameDestRoot);
205 Вызывает InOutPackageRemap.Add(SrcPkg, DestFolder / FPackageName::GetShortName(SrcPkg))
```

<a id="sym-405067"></a>

## FQuixelImportWorkflow::CopyMaterialsToProject

Plugins/Fab/Source/Fab/Private/Workflows/QuixelImportWorkflow.cpp, строка 220 · function

```
void FQuixelImportWorkflow::CopyMaterialsToProject()
```

AST · строки 220–312

```
222 Если (TObjectPtr<UMegascansMaterialParentSettings> Settings = GetMutableDefault<UMegascansMaterialParentSettings>())
224   Объявляет — FString ProjectMaterialsPath = FPaths::ProjectContentDir() / TEXT("Fab/Materials");
226   Если (IFileManager::Get().DirectoryExists(*ProjectMaterialsPath))
228     Объявляет — const FString& StoredVersion = Settings->CopiedMaterialVersion;
229     Если (!StoredVersion.IsEmpty() && GetMajorVersion(StoredVersion) != GetMajorVersion(CurrentMaterialVersion))
231       Вызывает FAB_LOG("Fab material version mismatch: project materials are version %s, plugin ships version %s. This is a breaking change.", *StoredVersion, *CurrentMaterialVersion)
233     Иначе
235       Вызывает FAB_LOG("%s already exists", *ProjectMaterialsPath)
237     Завершает вызов без значения
240   Вызывает FAB_LOG("Copying Fab parent materials to %s", *ProjectMaterialsPath)
242   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::GetModuleChecked<FAssetRegistryModule>("AssetRegistry");
243   Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
246   Объявляет — TMap<FString, FString> AllPackageRemap;
248   Операция — struct FMaterialDestPaths { FString Standard; FString VT; }
249   Объявляет — TMap<EMegascanMaterialType, FMaterialDestPaths> DestPaths;
251   Перебор — for (const TPair<EMegascanMaterialType, FMegascanMaterialPair>& Parent : Settings->MaterialParents)
253     Объявляет — FMaterialDestPaths& Paths = DestPaths.Add(Parent.Key);
254     Если (!Parent.Value.StandardMaterial.IsNull())
256       Записывает в Paths.Standard значение CollectMaterialPackages(AssetRegistry, Parent.Value.StandardMaterial, AllPackageRemap)
259     Если (!Parent.Value.VTMaterial.IsNull())
261       Записывает в Paths.VT значение CollectMaterialPackages(AssetRegistry, Parent.Value.VTMaterial, AllPackageRemap)
265   Если (AllPackageRemap.IsEmpty())
267     Вызывает FAB_LOG_ERROR("No material packages found to copy.")
268     Завершает вызов без значения
271   Объявляет — FAssetToolsModule& AssetToolsModule = FAssetToolsModule::GetModule();
272   Объявляет — IAssetTools& AssetTools = AssetToolsModule.Get();
274   Объявляет — const bool bOk = AssetTools.AdvancedCopyPackages( AllPackageRemap, /*bForceAutosave=*/true, /*bCopyOverAllDestinationOverlaps=*/true );
280   Если (!bOk)
282     Вызывает FAB_LOG_ERROR("AdvancedCopyPackages failed, parent materials not copied.")
283     Завершает вызов без значения
287   Объявляет — bool bModified = false;
288   Перебор — for (TPair<EMegascanMaterialType, FMegascanMaterialPair>& Parent : Settings->MaterialParents)
290     Если (const FMaterialDestPaths* Paths = DestPaths.Find(Parent.Key))
292       Если (!Paths->Standard.IsEmpty())
294         Записывает в Parent.Value.StandardMaterial значение Paths->Standard
295         Записывает в bModified значение true
298       Если (!Paths->VT.IsEmpty())
300         Записывает в Parent.Value.VTMaterial значение Paths->VT
301         Записывает в bModified значение true
306   Если (bModified)
308     Записывает в Settings->CopiedMaterialVersion значение CurrentMaterialVersion
309     Вызывает Settings->SaveConfig()
```

<a id="sym-405068"></a>

## FQuixelImportWorkflow::ImportContent

Plugins/Fab/Source/Fab/Private/Workflows/QuixelImportWorkflow.cpp, строка 315 · function

```
void FQuixelImportWorkflow::ImportContent(const TArray<FString> & SourceFiles)
```

AST · строки 315–373

```
317 Вызывает CopyMaterialsToProject()
319 Объявляет — const FString SourceFile = SourceFiles[0];
320 Объявляет — const FString MetaFile = SourceFiles[1];
322 Объявляет — auto [MegascanId, SubType] = FQuixelAssetTypes::ExtractMeta(MetaFile, SourceFile);
323 Объявляет — const FString TierString = ExtractTierNameFromFilename(SourceFile);
325 Записывает в ImportLocation значение "/Game/Fab/Megascans" / SubType / AssetName + '_' + MegascanId / TierString
326 Вызывает FAssetUtils::SanitizePath(ImportLocation)
328 Вызывает CreateImportNotification()
330 Объявляет — auto OnDone = [this, MegascanId](const TArray<UObject*>& Objects) { if (!Objects.IsEmpty()) { ImportedObjects = Objects; ExpireImportNotification(true); UFabLocalAssets::AddLocalAsset(FPaths::GetPath(ImportLocation), AssetId); CompleteWorkflow(); } else { FAB_LOG_ERROR("Failed to import Megascan asset: %s [%s]", *MegascanId, *AssetId); ExpireImportNotification(false); CancelWorkflow(); } };
347 Если (SubType == "3D")
349   Вызывает FQuixelGltfImporter::ImportGltf3DAsset(SourceFile, ImportLocation, OnDone)
351 Иначе
351   Если (SubType == "Plants")
353     Вызывает FQuixelGltfImporter::ImportGltfPlantAsset(SourceFile, ImportLocation, TierString == "Raw", OnDone)
355   Иначе
355     Если (SubType == "Decals")
357       Вызывает FQuixelGltfImporter::ImportGltfDecalAsset(SourceFile, ImportLocation, OnDone)
359     Иначе
359       Если (SubType == "Imperfections")
361         Вызывает FQuixelGltfImporter::ImportGltfImperfectionAsset(SourceFile, ImportLocation, OnDone)
363       Иначе
363         Если (SubType == "Surfaces")
365           Вызывает FQuixelGltfImporter::ImportGltfSurfaceAsset(SourceFile, ImportLocation, OnDone)
367         Иначе
369           Вызывает FAB_LOG_ERROR("Invalid Quixel asset type: %s", *SubType)
370           Вызывает ExpireImportNotification(false)
371           Вызывает CancelWorkflow()
```

<a id="sym-405069"></a>

## FQuixelImportWorkflow::ImportContent::__anonf2203bcc0202

Plugins/Fab/Source/Fab/Private/Workflows/QuixelImportWorkflow.cpp, строка 331 · function

```
FQuixelImportWorkflow::ImportContent::__anonf2203bcc0202(const TArray<UObject*>& Objects)
```

Лямбда AST · строки 331–345

```
330 Захват лямбды — [this, MegascanId]
332 Если (!Objects.IsEmpty())
334   Записывает в ImportedObjects значение Objects
335   Вызывает ExpireImportNotification(true)
336   Вызывает UFabLocalAssets::AddLocalAsset(FPaths::GetPath(ImportLocation), AssetId)
337   Вызывает CompleteWorkflow()
339 Иначе
341   Вызывает FAB_LOG_ERROR("Failed to import Megascan asset: %s [%s]", *MegascanId, *AssetId)
342   Вызывает ExpireImportNotification(false)
343   Вызывает CancelWorkflow()
```

<a id="sym-405070"></a>

## FQuixelImportWorkflow::FQuixelImportWorkflow

Plugins/Fab/Source/Fab/Private/Workflows/QuixelImportWorkflow.h, строка 18 · prototype

```
FQuixelImportWorkflow::FQuixelImportWorkflow(const FString & InAssetId,const FString & InAssetName,const FString & InDownloadURL)
```

[Разбор связанной реализации](symbols-0406.md#sym-405057)

<a id="sym-405071"></a>

## FQuixelImportWorkflow::Execute

Plugins/Fab/Source/Fab/Private/Workflows/QuixelImportWorkflow.h, строка 20 · prototype

```
void FQuixelImportWorkflow::Execute()
```

[Разбор связанной реализации](symbols-0406.md#sym-405058)

<a id="sym-405072"></a>

## FQuixelImportWorkflow::CopyMaterialsToProject

Plugins/Fab/Source/Fab/Private/Workflows/QuixelImportWorkflow.h, строка 23 · prototype

```
void FQuixelImportWorkflow::CopyMaterialsToProject()
```

[Разбор связанной реализации](symbols-0406.md#sym-405067)

<a id="sym-405073"></a>

## FQuixelImportWorkflow::ImportContent

Plugins/Fab/Source/Fab/Private/Workflows/QuixelImportWorkflow.h, строка 25 · prototype

```
void FQuixelImportWorkflow::ImportContent(const TArray<FString> & SourceFiles)
```

[Разбор связанной реализации](symbols-0406.md#sym-405068)

<a id="sym-405074"></a>

## FQuixelImportWorkflow::DownloadContent

Plugins/Fab/Source/Fab/Private/Workflows/QuixelImportWorkflow.h, строка 26 · prototype

```
void FQuixelImportWorkflow::DownloadContent()
```

[Разбор связанной реализации](symbols-0406.md#sym-405059)

<a id="sym-405075"></a>

## FQuixelImportWorkflow::OnContentDownloadProgress

Plugins/Fab/Source/Fab/Private/Workflows/QuixelImportWorkflow.h, строка 28 · prototype

```
void FQuixelImportWorkflow::OnContentDownloadProgress(const FFabDownloadRequest * Request,const FFabDownloadStats & DownloadStats)
```

[Разбор связанной реализации](symbols-0406.md#sym-405062)

<a id="sym-405076"></a>

## FQuixelImportWorkflow::OnContentDownloadComplete

Plugins/Fab/Source/Fab/Private/Workflows/QuixelImportWorkflow.h, строка 29 · prototype

```
void FQuixelImportWorkflow::OnContentDownloadComplete(const FFabDownloadRequest * Request,const FFabDownloadStats & DownloadStats)
```

[Разбор связанной реализации](symbols-0406.md#sym-405060)

<a id="sym-405077"></a>

## FQuixelImportWorkflow::CompleteWorkflow

Plugins/Fab/Source/Fab/Private/Workflows/QuixelImportWorkflow.h, строка 31 · prototype

```
void FQuixelImportWorkflow::CompleteWorkflow()
```

[Разбор связанной реализации](symbols-0406.md#sym-405061)

<a id="sym-405078"></a>

## FFabDownloadRequest::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Fab/Source/Fab/Public/FabDownloader.h, строка 53 · prototype

```
FFabDownloadRequest::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnDownloadProgress,const FFabDownloadRequest *,const FFabDownloadStats &)
```

Явное объявление · строки 53–53

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDownloadProgress,const FFabDownloadRequest *,const FFabDownloadStats &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-405079"></a>

## FFabDownloadRequest::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Fab/Source/Fab/Public/FabDownloader.h, строка 54 · prototype

```
FFabDownloadRequest::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnDownloadComplete,const FFabDownloadRequest *,const FFabDownloadStats &)
```

Явное объявление · строки 54–54

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDownloadComplete,const FFabDownloadRequest *,const FFabDownloadStats &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-405080"></a>

## FFabDownloadRequest::GetFilenameFromURL

Plugins/Fab/Source/Fab/Public/FabDownloader.h, строка 57 · prototype

```
UE_API FString FFabDownloadRequest::GetFilenameFromURL(const FString & URL)
```

[Разбор связанной реализации](symbols-0405.md#sym-404533)

<a id="sym-405081"></a>

## FFabDownloadRequest::ExecuteHTTPRequest

Plugins/Fab/Source/Fab/Public/FabDownloader.h, строка 59 · prototype

```
UE_API void FFabDownloadRequest::ExecuteHTTPRequest()
```

[Разбор связанной реализации](symbols-0405.md#sym-404516)

<a id="sym-405082"></a>

## FFabDownloadRequest::LoadBuildPatchServices

Plugins/Fab/Source/Fab/Public/FabDownloader.h, строка 61 · prototype

```
UE_API bool FFabDownloadRequest::LoadBuildPatchServices()
```

[Разбор связанной реализации](symbols-0405.md#sym-404513)

<a id="sym-405083"></a>

## FFabDownloadRequest::ExecuteBuildPatchRequest

Plugins/Fab/Source/Fab/Public/FabDownloader.h, строка 62 · prototype

```
UE_API void FFabDownloadRequest::ExecuteBuildPatchRequest()
```

[Разбор связанной реализации](symbols-0405.md#sym-404521)

<a id="sym-405084"></a>

## FFabDownloadRequest::ExecuteBuildPatchInstallRequest

Plugins/Fab/Source/Fab/Public/FabDownloader.h, строка 63 · prototype

```
UE_API void FFabDownloadRequest::ExecuteBuildPatchInstallRequest()
```

[Разбор связанной реализации](symbols-0405.md#sym-404523)

<a id="sym-405085"></a>

## FFabDownloadRequest::OnPackManifestDownloaded

Plugins/Fab/Source/Fab/Public/FabDownloader.h, строка 64 · prototype

```
UE_API void FFabDownloadRequest::OnPackManifestDownloaded(const FString & BaseURL)
```

[Разбор связанной реализации](symbols-0405.md#sym-404525)

<a id="sym-405086"></a>

## FFabDownloadRequest::OnPluginManifestDownloaded

Plugins/Fab/Source/Fab/Public/FabDownloader.h, строка 65 · prototype

```
UE_API void FFabDownloadRequest::OnPluginManifestDownloaded(const FString & BaseURL)
```

[Разбор связанной реализации](symbols-0405.md#sym-404529)

<a id="sym-405087"></a>

## FFabDownloadRequest::StartDownload

Plugins/Fab/Source/Fab/Public/FabDownloader.h, строка 67 · prototype

```
UE_API void FFabDownloadRequest::StartDownload()
```

[Разбор связанной реализации](symbols-0405.md#sym-404534)

<a id="sym-405088"></a>

## FFabDownloadRequest::FFabDownloadRequest

Plugins/Fab/Source/Fab/Public/FabDownloader.h, строка 70 · prototype

```
UE_API FFabDownloadRequest::FFabDownloadRequest(const FString & AssetID,const FString & InDownloadURL,const FString & InDownloadLocation,EFabDownloadType InDownloadType=EFabDownloadType::HTTP)
```

[Разбор связанной реализации](symbols-0405.md#sym-404512)

<a id="sym-405089"></a>

## FFabDownloadRequest::~FFabDownloadRequest

Plugins/Fab/Source/Fab/Public/FabDownloader.h, строка 73 · prototype

```
FFabDownloadRequest::~FFabDownloadRequest()
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-405090"></a>

## FFabDownloadRequest::ExecuteRequest

Plugins/Fab/Source/Fab/Public/FabDownloader.h, строка 75 · prototype

```
UE_API void FFabDownloadRequest::ExecuteRequest()
```

[Разбор связанной реализации](symbols-0405.md#sym-404535)

<a id="sym-405091"></a>

## FFabDownloadRequest::Cancel

Plugins/Fab/Source/Fab/Public/FabDownloader.h, строка 76 · prototype

```
UE_API void FFabDownloadRequest::Cancel()
```

[Разбор связанной реализации](symbols-0405.md#sym-404536)

<a id="sym-405092"></a>

## FFabDownloadRequest::ShutdownBpsModule

Plugins/Fab/Source/Fab/Public/FabDownloader.h, строка 78 · prototype

```
UE_API void FFabDownloadRequest::ShutdownBpsModule()
```

[Разбор связанной реализации](symbols-0405.md#sym-404515)

<a id="sym-405093"></a>

## FFabDownloadRequest::GetDownloadStats

Plugins/Fab/Source/Fab/Public/FabDownloader.h, строка 80 · function

```
const FFabDownloadStats & FFabDownloadRequest::GetDownloadStats()
```

Границы Ctags · строки 80–80

```
80 Возвращает DownloadStats
```

<a id="sym-405094"></a>

## FFabDownloadRequest::OnDownloadProgress

Plugins/Fab/Source/Fab/Public/FabDownloader.h, строка 82 · function

```
FOnDownloadProgress & FFabDownloadRequest::OnDownloadProgress()
```

Границы Ctags · строки 82–82

```
82 Возвращает OnDownloadProgressDelegate
```

<a id="sym-405095"></a>

## FFabDownloadRequest::OnDownloadComplete

Plugins/Fab/Source/Fab/Public/FabDownloader.h, строка 83 · function

```
FOnDownloadComplete & FFabDownloadRequest::OnDownloadComplete()
```

Границы Ctags · строки 83–83

```
83 Возвращает OnDownloadCompleteDelegate
```

<a id="sym-405096"></a>

## FFabDownloadQueue::AddDownloadToQueue

Plugins/Fab/Source/Fab/Public/FabDownloader.h, строка 120 · prototype

```
UE_API void FFabDownloadQueue::AddDownloadToQueue(FFabDownloadRequest * DownloadRequest)
```

[Разбор связанной реализации](symbols-0405.md#sym-404537)

<a id="sym-405097"></a>

## IFabModule::Get

Plugins/Fab/Source/Fab/Public/FabModule.h, строка 12 · function

```
IFabModule & IFabModule::Get()
```

Границы Ctags · строки 12–15

```
14 Возвращает FModuleManager::LoadModuleChecked<IFabModule>(MS_MODULE_NAME)
```

<a id="sym-405098"></a>

## IFabModule::IsAvailable

Plugins/Fab/Source/Fab/Public/FabModule.h, строка 17 · function

```
bool IFabModule::IsAvailable()
```

AST · строки 17–20

```
19 Возвращает FModuleManager::Get().IsModuleLoaded(MS_MODULE_NAME)
```

<a id="sym-405099"></a>

## FFabWorkflowFactoryRegistry::RegisterFactory

Plugins/Fab/Source/Fab/Public/FabWorkflowFactoryRegistry.h, строка 14 · prototype

```
UE_API bool FFabWorkflowFactoryRegistry::RegisterFactory(const TSharedPtr<IFabWorkflowFactory> & InFactory)
```

[Разбор связанной реализации](symbols-0405.md#sym-404567)

<a id="sym-405100"></a>

## FFabWorkflowFactoryRegistry::UnregisterFactory

Plugins/Fab/Source/Fab/Public/FabWorkflowFactoryRegistry.h, строка 15 · prototype

```
UE_API void FFabWorkflowFactoryRegistry::UnregisterFactory(const TSharedPtr<IFabWorkflowFactory> & InFactory)
```

[Разбор связанной реализации](symbols-0405.md#sym-404568)

<a id="sym-405101"></a>

## FFabWorkflowFactoryRegistry::GetFactory

Plugins/Fab/Source/Fab/Public/FabWorkflowFactoryRegistry.h, строка 17 · prototype

```
UE_API const TSharedPtr<IFabWorkflowFactory> & FFabWorkflowFactoryRegistry::GetFactory(const FString & ImportType)
```

[Разбор связанной реализации](symbols-0405.md#sym-404569)

<a id="sym-405102"></a>

## FFabWorkflowFactoryRegistry::IsAssetTypeRegistered

Plugins/Fab/Source/Fab/Public/FabWorkflowFactoryRegistry.h, строка 18 · prototype

```
UE_API bool FFabWorkflowFactoryRegistry::IsAssetTypeRegistered(const FString & AssetType)
```

[Разбор связанной реализации](symbols-0405.md#sym-404570)

<a id="sym-405103"></a>

## UFabPlaceholderSpawner::DECLARE_DELEGATE_OneParam

Plugins/Fab/Source/Fab/Public/Importers/ActorSpawner.h, строка 21 · prototype

```
UFabPlaceholderSpawner::DECLARE_DELEGATE_OneParam(FOnActorSpawn,AActor *)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnActorSpawn,AActor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-405104"></a>

## UFabPlaceholderSpawner::OnActorSpawn

Plugins/Fab/Source/Fab/Public/Importers/ActorSpawner.h, строка 22 · function

```
FOnActorSpawn & UFabPlaceholderSpawner::OnActorSpawn()
```

Границы Ctags · строки 22–22

```
22 Возвращает this->OnActorSpawnDelegate
```

<a id="sym-405105"></a>

## UFabStaticMeshPlaceholderSpawner::CanCreateActorFrom

Plugins/Fab/Source/Fab/Public/Importers/ActorSpawner.h, строка 33 · prototype

```
UE_API bool UFabStaticMeshPlaceholderSpawner::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-0405.md#sym-404573)

<a id="sym-405106"></a>

## UFabStaticMeshPlaceholderSpawner::PostSpawnActor

Plugins/Fab/Source/Fab/Public/Importers/ActorSpawner.h, строка 34 · prototype

```
UE_API void UFabStaticMeshPlaceholderSpawner::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

[Разбор связанной реализации](symbols-0405.md#sym-404574)

<a id="sym-405107"></a>

## UFabStaticMeshPlaceholderSpawner::GetAssetFromActorInstance

Plugins/Fab/Source/Fab/Public/Importers/ActorSpawner.h, строка 35 · prototype

```
UE_API UObject * UFabStaticMeshPlaceholderSpawner::GetAssetFromActorInstance(AActor * Instance)
```

[Разбор связанной реализации](symbols-0405.md#sym-404575)

<a id="sym-405108"></a>

## UFabSkeletalMeshPlaceholderSpawner::CanCreateActorFrom

Plugins/Fab/Source/Fab/Public/Importers/ActorSpawner.h, строка 43 · prototype

```
UE_API bool UFabSkeletalMeshPlaceholderSpawner::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-0405.md#sym-404577)

<a id="sym-405109"></a>

## UFabSkeletalMeshPlaceholderSpawner::PostSpawnActor

Plugins/Fab/Source/Fab/Public/Importers/ActorSpawner.h, строка 44 · prototype

```
UE_API void UFabSkeletalMeshPlaceholderSpawner::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

[Разбор связанной реализации](symbols-0405.md#sym-404578)

<a id="sym-405110"></a>

## UFabSkeletalMeshPlaceholderSpawner::GetAssetFromActorInstance

Plugins/Fab/Source/Fab/Public/Importers/ActorSpawner.h, строка 45 · prototype

```
UE_API UObject * UFabSkeletalMeshPlaceholderSpawner::GetAssetFromActorInstance(AActor * Instance)
```

[Разбор связанной реализации](symbols-0405.md#sym-404579)

<a id="sym-405111"></a>

## UFabDecalPlaceholderSpawner::CanCreateActorFrom

Plugins/Fab/Source/Fab/Public/Importers/ActorSpawner.h, строка 53 · prototype

```
UE_API bool UFabDecalPlaceholderSpawner::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-0405.md#sym-404581)

<a id="sym-405112"></a>

## UFabDecalPlaceholderSpawner::PostSpawnActor

Plugins/Fab/Source/Fab/Public/Importers/ActorSpawner.h, строка 54 · prototype

```
UE_API void UFabDecalPlaceholderSpawner::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

[Разбор связанной реализации](symbols-0405.md#sym-404582)

<a id="sym-405113"></a>

## UFabDecalPlaceholderSpawner::GetAssetFromActorInstance

Plugins/Fab/Source/Fab/Public/Importers/ActorSpawner.h, строка 55 · prototype

```
UE_API UObject * UFabDecalPlaceholderSpawner::GetAssetFromActorInstance(AActor * Instance)
```

[Разбор связанной реализации](symbols-0405.md#sym-404583)

<a id="sym-405114"></a>

## FFabDragDropOp::DECLARE_DELEGATE

Plugins/Fab/Source/Fab/Public/Importers/FabDragDropOp.h, строка 23 · prototype

```
FFabDragDropOp::DECLARE_DELEGATE(FOnDrop)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDrop). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-405115"></a>

## FFabDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Fab/Source/Fab/Public/Importers/FabDragDropOp.h, строка 24 · prototype

```
FFabDragDropOp::DRAG_DROP_OPERATOR_TYPE(FFabDragDropOp,FAssetDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-405116"></a>

## FFabDragDropOp::FFabDragDropOp

Plugins/Fab/Source/Fab/Public/Importers/FabDragDropOp.h, строка 28 · prototype

```
UE_API FFabDragDropOp::FFabDragDropOp(const EDragAssetType InDragAssetType)
```

[Разбор связанной реализации](symbols-0405.md#sym-404685)

<a id="sym-405117"></a>

## FFabDragDropOp::~FFabDragDropOp

Plugins/Fab/Source/Fab/Public/Importers/FabDragDropOp.h, строка 29 · prototype

```
UE_API FFabDragDropOp::~FFabDragDropOp()
```

[Разбор связанной реализации](symbols-0405.md#sym-404686)

<a id="sym-405118"></a>

## FFabDragDropOp::GetDefaultDecorator

Plugins/Fab/Source/Fab/Public/Importers/FabDragDropOp.h, строка 31 · prototype

```
UE_API TSharedPtr<SWidget> FFabDragDropOp::GetDefaultDecorator() const
```

[Разбор связанной реализации](symbols-0405.md#sym-404687)

<a id="sym-405119"></a>

## FFabDragDropOp::OnDrop

Plugins/Fab/Source/Fab/Public/Importers/FabDragDropOp.h, строка 32 · function

```
FOnDrop & FFabDragDropOp::OnDrop()
```

Границы Ctags · строки 32–32

```
32 Возвращает this->OnDropDelegate
```

<a id="sym-405120"></a>

## FFabDragDropOp::SetCanDropHere

Plugins/Fab/Source/Fab/Public/Importers/FabDragDropOp.h, строка 34 · function

```
void FFabDragDropOp::SetCanDropHere(bool bCanDropHere)
```

AST · строки 34–37

```
36 Записывает в MouseCursor значение bCanDropHere ? EMouseCursor::GrabHandClosed : EMouseCursor::SlashedCircle
```

<a id="sym-405121"></a>

## FFabDragDropOp::Construct

Plugins/Fab/Source/Fab/Public/Importers/FabDragDropOp.h, строка 39 · prototype

```
UE_API void FFabDragDropOp::Construct()
```

[Разбор связанной реализации](symbols-0405.md#sym-404689)

<a id="sym-405122"></a>

## FFabDragDropOp::Cancel

Plugins/Fab/Source/Fab/Public/Importers/FabDragDropOp.h, строка 41 · prototype

```
UE_API void FFabDragDropOp::Cancel()
```

[Разбор связанной реализации](symbols-0405.md#sym-404694)

<a id="sym-405123"></a>

## FFabDragDropOp::DestroyWindow

Plugins/Fab/Source/Fab/Public/Importers/FabDragDropOp.h, строка 42 · prototype

```
UE_API void FFabDragDropOp::DestroyWindow()
```

[Разбор связанной реализации](symbols-0405.md#sym-404692)

<a id="sym-405124"></a>

## FFabDragDropOp::DestroySpawnedActor

Plugins/Fab/Source/Fab/Public/Importers/FabDragDropOp.h, строка 43 · prototype

```
UE_API void FFabDragDropOp::DestroySpawnedActor()
```

[Разбор связанной реализации](symbols-0405.md#sym-404693)

<a id="sym-405125"></a>

## FFabDragDropOp::OnDragged

Plugins/Fab/Source/Fab/Public/Importers/FabDragDropOp.h, строка 45 · prototype

```
UE_API void FFabDragDropOp::OnDragged(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0405.md#sym-404688)

<a id="sym-405126"></a>

## FFabDragDropOp::OnDrop

Plugins/Fab/Source/Fab/Public/Importers/FabDragDropOp.h, строка 46 · prototype

```
UE_API void FFabDragDropOp::OnDrop(bool bDropWasHandled,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0405.md#sym-404691)

<a id="sym-405127"></a>

## FFabGenericImporter::GetImportOptions

Plugins/Fab/Source/Fab/Public/Importers/GenericAssetImporter.h, строка 15 · prototype

```
UE_API UObject * FFabGenericImporter::GetImportOptions(const FString & SourceFile,UObject * const OptionsOuter)
```

[Разбор связанной реализации](symbols-0405.md#sym-404697)

<a id="sym-405128"></a>

## FFabGenericImporter::CleanImportOptions

Plugins/Fab/Source/Fab/Public/Importers/GenericAssetImporter.h, строка 16 · prototype

```
UE_API void FFabGenericImporter::CleanImportOptions(UObject * const Options)
```

[Разбор связанной реализации](symbols-0405.md#sym-404698)

<a id="sym-405129"></a>

## FFabGenericImporter::ImportAsset

Plugins/Fab/Source/Fab/Public/Importers/GenericAssetImporter.h, строка 19 · prototype

```
UE_API void FFabGenericImporter::ImportAsset(const TArray<FString> & Sources,const FString & Destination,const TFunction<void (const TArray<UObject * > &)> & Callback)
```

[Разбор связанной реализации](symbols-0405.md#sym-404699)

<a id="sym-405130"></a>

## FAssetUtils::SanitizeFolderName

Plugins/Fab/Source/Fab/Public/Utilities/AssetUtils.h, строка 12 · prototype

```
UE_API void FAssetUtils::SanitizeFolderName(FString & AssetID)
```

[Разбор связанной реализации](symbols-0405.md#sym-404903)

<a id="sym-405131"></a>

## FAssetUtils::SanitizePath

Plugins/Fab/Source/Fab/Public/Utilities/AssetUtils.h, строка 13 · prototype

```
UE_API void FAssetUtils::SanitizePath(FString & Path)
```

[Разбор связанной реализации](symbols-0405.md#sym-404904)

<a id="sym-405132"></a>

## FAssetUtils::Unzip

Plugins/Fab/Source/Fab/Public/Utilities/AssetUtils.h, строка 14 · prototype

```
UE_API bool FAssetUtils::Unzip(const FString & Path,const FString & TargetPath)
```

[Разбор связанной реализации](symbols-0405.md#sym-404905)

<a id="sym-405133"></a>

## FAssetUtils::ScanForAssets

Plugins/Fab/Source/Fab/Public/Utilities/AssetUtils.h, строка 15 · prototype

```
UE_API void FAssetUtils::ScanForAssets(const FString & FolderPath)
```

[Разбор связанной реализации](symbols-0405.md#sym-404906)

<a id="sym-405134"></a>

## FAssetUtils::SyncContentBrowserToFolder

Plugins/Fab/Source/Fab/Public/Utilities/AssetUtils.h, строка 16 · prototype

```
UE_API void FAssetUtils::SyncContentBrowserToFolder(const FString & FolderPath,const bool bFocusContentBrowser=true)
```

[Разбор связанной реализации](symbols-0405.md#sym-404907)

<a id="sym-405135"></a>

## FAssetUtils::SyncContentBrowserToFolders

Plugins/Fab/Source/Fab/Public/Utilities/AssetUtils.h, строка 17 · prototype

```
UE_API void FAssetUtils::SyncContentBrowserToFolders(const TArray<FString> & Folders,const bool bFocusContentBrowser=true)
```

[Разбор связанной реализации](symbols-0405.md#sym-404908)

<a id="sym-405136"></a>

## FFabAssetsCache::GetCacheLocation

Plugins/Fab/Source/Fab/Public/Utilities/FabAssetsCache.h, строка 15 · prototype

```
UE_API FString FFabAssetsCache::GetCacheLocation()
```

[Разбор связанной реализации](symbols-0405.md#sym-404931)

<a id="sym-405137"></a>

## FFabAssetsCache::GetCachedAssets

Plugins/Fab/Source/Fab/Public/Utilities/FabAssetsCache.h, строка 16 · prototype

```
UE_API TArray<FString> FFabAssetsCache::GetCachedAssets()
```

[Разбор связанной реализации](symbols-0405.md#sym-404932)

<a id="sym-405138"></a>

## FFabAssetsCache::GetCacheSize

Plugins/Fab/Source/Fab/Public/Utilities/FabAssetsCache.h, строка 17 · prototype

```
UE_API int64 FFabAssetsCache::GetCacheSize()
```

[Разбор связанной реализации](symbols-0405.md#sym-404934)

<a id="sym-405139"></a>

## FFabAssetsCache::GetCacheSizeString

Plugins/Fab/Source/Fab/Public/Utilities/FabAssetsCache.h, строка 18 · prototype

```
UE_API FText FFabAssetsCache::GetCacheSizeString()
```

[Разбор связанной реализации](symbols-0405.md#sym-404936)

<a id="sym-405140"></a>

## FFabAssetsCache::ClearCache

Plugins/Fab/Source/Fab/Public/Utilities/FabAssetsCache.h, строка 19 · prototype

```
UE_API void FFabAssetsCache::ClearCache()
```

[Разбор связанной реализации](symbols-0405.md#sym-404937)

<a id="sym-405141"></a>

## FFabAssetsCache::IsCached

Plugins/Fab/Source/Fab/Public/Utilities/FabAssetsCache.h, строка 20 · prototype

```
UE_API bool FFabAssetsCache::IsCached(const FString & AssetId,int64 DownloadSize)
```

[Разбор связанной реализации](symbols-0405.md#sym-404938)

<a id="sym-405142"></a>

## FFabAssetsCache::GetCachedFile

Plugins/Fab/Source/Fab/Public/Utilities/FabAssetsCache.h, строка 21 · prototype

```
UE_API FString FFabAssetsCache::GetCachedFile(const FString AssetId)
```

[Разбор связанной реализации](symbols-0405.md#sym-404939)

<a id="sym-405143"></a>

## FFabAssetsCache::CacheAsset

Plugins/Fab/Source/Fab/Public/Utilities/FabAssetsCache.h, строка 22 · prototype

```
UE_API FString FFabAssetsCache::CacheAsset(const FString & DownloadedAssetPath)
```

[Разбор связанной реализации](symbols-0405.md#sym-404940)

<a id="sym-405144"></a>

## IFabWorkflow::DECLARE_DELEGATE

Plugins/Fab/Source/Fab/Public/Workflows/FabWorkflow.h, строка 46 · prototype

```
IFabWorkflow::DECLARE_DELEGATE(FOnFabWorkflowComplete)
```

Явное объявление · строки 46–46

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnFabWorkflowComplete). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-405145"></a>

## IFabWorkflow::DECLARE_DELEGATE

Plugins/Fab/Source/Fab/Public/Workflows/FabWorkflow.h, строка 47 · prototype

```
IFabWorkflow::DECLARE_DELEGATE(FOnFabWorkflowCancel)
```

Явное объявление · строки 47–47

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnFabWorkflowCancel). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-405146"></a>

## IFabWorkflow::IFabWorkflow

Plugins/Fab/Source/Fab/Public/Workflows/FabWorkflow.h, строка 50 · function

```
IFabWorkflow::IFabWorkflow(const FString & InAssetId,const FString & InAssetName,const FString & InDownloadUrl)
```

AST · строки 50–54

```
51 Инициализирует — : AssetId(InAssetId) , AssetName(InAssetName) , DownloadUrl(InDownloadUrl)
54 Пустое тело функции.
```

<a id="sym-405147"></a>

## IFabWorkflow::~IFabWorkflow

Plugins/Fab/Source/Fab/Public/Workflows/FabWorkflow.h, строка 56 · prototype

```
IFabWorkflow::~IFabWorkflow()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-405148"></a>

## IFabWorkflow::Execute

Plugins/Fab/Source/Fab/Public/Workflows/FabWorkflow.h, строка 58 · prototype

```
void IFabWorkflow::Execute()
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-405149"></a>

## IFabWorkflow::OnFabWorkflowComplete

Plugins/Fab/Source/Fab/Public/Workflows/FabWorkflow.h, строка 60 · function

```
FOnFabWorkflowComplete & IFabWorkflow::OnFabWorkflowComplete()
```

Границы Ctags · строки 60–60

```
60 Возвращает OnFabWorkflowCompleteDelegate
```

<a id="sym-405150"></a>

## IFabWorkflow::OnFabWorkflowCancel

Plugins/Fab/Source/Fab/Public/Workflows/FabWorkflow.h, строка 61 · function

```
FOnFabWorkflowCancel & IFabWorkflow::OnFabWorkflowCancel()
```

Границы Ctags · строки 61–61

```
61 Возвращает OnFabWorkflowCancelDelegate
```

<a id="sym-405151"></a>

## IFabWorkflow::GetImportedObjects

Plugins/Fab/Source/Fab/Public/Workflows/FabWorkflow.h, строка 63 · function

```
const TArray<UObject * > & IFabWorkflow::GetImportedObjects() const
```

Границы Ctags · строки 63–63

```
63 Возвращает ImportedObjects
```

<a id="sym-405152"></a>

## IFabWorkflow::GetImportedObjectOfType

Plugins/Fab/Source/Fab/Public/Workflows/FabWorkflow.h, строка 66 · function

```
T * IFabWorkflow::GetImportedObjectOfType() const
```

AST · строки 66–73

```
68 Если (UObject* const* FoundObject = ImportedObjects.FindByPredicate([](const auto& O) { return O->IsA(T::StaticClass()); }))
70   Возвращает Cast<T>(*FoundObject)
72 Возвращает nullptr
```

<a id="sym-405153"></a>

## IFabWorkflow::GetImportedObjectOfType::__anon9ee7f0ab0102

Plugins/Fab/Source/Fab/Public/Workflows/FabWorkflow.h, строка 68 · function

```
IFabWorkflow::GetImportedObjectOfType::__anon9ee7f0ab0102(const auto& O)
```

Лямбда AST · строки 68–68

```
68 Захват лямбды — []
68 Возвращает O->IsA(T::StaticClass())
```

<a id="sym-405154"></a>

## IFabWorkflow::ImportContent

Plugins/Fab/Source/Fab/Public/Workflows/FabWorkflow.h, строка 76 · function

```
void IFabWorkflow::ImportContent(const TArray<FString> & SourceFiles)
```

Границы Ctags · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-405155"></a>

## IFabWorkflow::DownloadContent

Plugins/Fab/Source/Fab/Public/Workflows/FabWorkflow.h, строка 77 · prototype

```
void IFabWorkflow::DownloadContent()
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-405156"></a>

## IFabWorkflow::OnContentDownloadProgress

Plugins/Fab/Source/Fab/Public/Workflows/FabWorkflow.h, строка 79 · prototype

```
void IFabWorkflow::OnContentDownloadProgress(const FFabDownloadRequest * Request,const FFabDownloadStats & DownloadStats)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-405157"></a>

## IFabWorkflow::OnContentDownloadComplete

Plugins/Fab/Source/Fab/Public/Workflows/FabWorkflow.h, строка 80 · prototype

```
void IFabWorkflow::OnContentDownloadComplete(const FFabDownloadRequest * Request,const FFabDownloadStats & DownloadStats)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-405158"></a>

## IFabWorkflow::CompleteWorkflow

Plugins/Fab/Source/Fab/Public/Workflows/FabWorkflow.h, строка 85 · function

```
void IFabWorkflow::CompleteWorkflow()
```

AST · строки 85–89

```
87 Объявляет — TSharedRef<IFabWorkflow> Self = AsShared();
88 Вызывает AsyncTask(ENamedThreads::GameThread, [Self]() { Self->OnFabWorkflowComplete().ExecuteIfBound(); })
```

<a id="sym-405159"></a>

## IFabWorkflow::CompleteWorkflow::__anon9ee7f0ab0202

Plugins/Fab/Source/Fab/Public/Workflows/FabWorkflow.h, строка 88 · function

```
IFabWorkflow::CompleteWorkflow::__anon9ee7f0ab0202()
```

Лямбда AST · строки 88–88

```
88 Захват лямбды — [Self]
88 Вызывает Self->OnFabWorkflowComplete().ExecuteIfBound()
```

<a id="sym-405160"></a>

## IFabWorkflow::CancelWorkflow

Plugins/Fab/Source/Fab/Public/Workflows/FabWorkflow.h, строка 90 · function

```
void IFabWorkflow::CancelWorkflow()
```

AST · строки 90–94

```
92 Объявляет — TSharedRef<IFabWorkflow> Self = AsShared();
93 Вызывает AsyncTask(ENamedThreads::GameThread, [Self]() { Self->OnFabWorkflowCancel().ExecuteIfBound(); })
```

<a id="sym-405161"></a>

## IFabWorkflow::CancelWorkflow::__anon9ee7f0ab0302

Plugins/Fab/Source/Fab/Public/Workflows/FabWorkflow.h, строка 93 · function

```
IFabWorkflow::CancelWorkflow::__anon9ee7f0ab0302()
```

Лямбда AST · строки 93–93

```
93 Захват лямбды — [Self]
93 Вызывает Self->OnFabWorkflowCancel().ExecuteIfBound()
```

<a id="sym-405162"></a>

## IFabWorkflow::CreateDownloadNotification

Plugins/Fab/Source/Fab/Public/Workflows/FabWorkflow.h, строка 96 · prototype

```
UE_API void IFabWorkflow::CreateDownloadNotification()
```

[Разбор связанной реализации](symbols-0405.md#sym-404948)

<a id="sym-405163"></a>

## IFabWorkflow::SetDownloadNotificationProgress

Plugins/Fab/Source/Fab/Public/Workflows/FabWorkflow.h, строка 97 · prototype

```
UE_API void IFabWorkflow::SetDownloadNotificationProgress(const float Progress) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404949)

<a id="sym-405164"></a>

## IFabWorkflow::ExpireDownloadNotification

Plugins/Fab/Source/Fab/Public/Workflows/FabWorkflow.h, строка 98 · prototype

```
UE_API void IFabWorkflow::ExpireDownloadNotification(bool bSuccess) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404950)

<a id="sym-405165"></a>

## IFabWorkflow::CreateImportNotification

Plugins/Fab/Source/Fab/Public/Workflows/FabWorkflow.h, строка 100 · prototype

```
UE_API void IFabWorkflow::CreateImportNotification()
```

[Разбор связанной реализации](symbols-0405.md#sym-404951)

<a id="sym-405166"></a>

## IFabWorkflow::ExpireImportNotification

Plugins/Fab/Source/Fab/Public/Workflows/FabWorkflow.h, строка 101 · prototype

```
UE_API void IFabWorkflow::ExpireImportNotification(bool bSuccess) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404952)

<a id="sym-405167"></a>

## IFabWorkflowFactory::IFabWorkflowFactory

Plugins/Fab/Source/Fab/Public/Workflows/FabWorkflowFactory.h, строка 10 · prototype

```
IFabWorkflowFactory::IFabWorkflowFactory()
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-405168"></a>

## IFabWorkflowFactory::~IFabWorkflowFactory

Plugins/Fab/Source/Fab/Public/Workflows/FabWorkflowFactory.h, строка 11 · prototype

```
IFabWorkflowFactory::~IFabWorkflowFactory()
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-405169"></a>

## IFabWorkflowFactory::IFabWorkflowFactory

Plugins/Fab/Source/Fab/Public/Workflows/FabWorkflowFactory.h, строка 13 · prototype

```
IFabWorkflowFactory::IFabWorkflowFactory(const IFabWorkflowFactory &)
```

Явное объявление · строки 13–13

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-405170"></a>

## IFabWorkflowFactory::IFabWorkflowFactory

Plugins/Fab/Source/Fab/Public/Workflows/FabWorkflowFactory.h, строка 14 · prototype

```
IFabWorkflowFactory::IFabWorkflowFactory(IFabWorkflowFactory &&)
```

Явное объявление · строки 14–14

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-405171"></a>

## IFabWorkflowFactory::operator =

Plugins/Fab/Source/Fab/Public/Workflows/FabWorkflowFactory.h, строка 16 · prototype

```
IFabWorkflowFactory & IFabWorkflowFactory::operator =(const IFabWorkflowFactory &)
```

Явное объявление · строки 16–16

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-405172"></a>

## IFabWorkflowFactory::operator =

Plugins/Fab/Source/Fab/Public/Workflows/FabWorkflowFactory.h, строка 17 · prototype

```
IFabWorkflowFactory & IFabWorkflowFactory::operator =(IFabWorkflowFactory &&)
```

Явное объявление · строки 17–17

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-405173"></a>

## IFabWorkflowFactory::CanImportAssetType

Plugins/Fab/Source/Fab/Public/Workflows/FabWorkflowFactory.h, строка 19 · function

```
bool IFabWorkflowFactory::CanImportAssetType(const FString & InAssetType)
```

AST · строки 19–22

```
21 Возвращает GetImportAssetTypes().Contains(InAssetType)
```

<a id="sym-405174"></a>

## IFabWorkflowFactory::GetImportAssetTypes

Plugins/Fab/Source/Fab/Public/Workflows/FabWorkflowFactory.h, строка 24 · prototype

```
const TArray<FString> & IFabWorkflowFactory::GetImportAssetTypes()
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-405175"></a>

## IFabWorkflowFactory::Create

Plugins/Fab/Source/Fab/Public/Workflows/FabWorkflowFactory.h, строка 26 · prototype

```
TSharedPtr<IFabWorkflow> IFabWorkflowFactory::Create(const FFabAssetMetadata & InImportAssetMetadata,const FString & InDownloadUrl="")
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-405176"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/FastBuildController/Source/Private/FastBuildControllerModule.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogFastBuildController,Log,Log)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-405177"></a>

## GetMetalCompilerFolder

Plugins/FastBuildController/Source/Private/FastBuildControllerModule.cpp, строка 32 · function

```
FString GetMetalCompilerFolder()
```

AST · строки 32–52

```
34 Объявляет — FString Result;
35 Если (FPlatformProcess::ExecProcess(TEXT("/usr/bin/xcrun"), TEXT("--sdk macosx metal -v --target=air64-apple-darwin18.7.0"), nullptr, &Result, &Result))
37   Объявляет — const TCHAR InstalledDirText[] = TEXT("InstalledDir:");
38   Объявляет — int32 InstalledDirOffset = Result.Find(InstalledDirText, ESearchCase::CaseSensitive);
39   Если (InstalledDirOffset != INDEX_NONE)
41     Обновляет InstalledDirOffset операцией += с UE_ARRAY_COUNT(InstalledDirText)
42     Объявляет — const int32 MacOSBinOffset = Result.Find(TEXT("/macos/bin\n"), ESearchCase::CaseSensitive, ESearchDir::FromStart, InstalledDirOffset);
43     Если (MacOSBinOffset != INDEX_NONE)
45       Объявляет — FString Substring = Result.Mid(InstalledDirOffset, MacOSBinOffset - InstalledDirOffset);
46       Возвращает Result.Mid(InstalledDirOffset, MacOSBinOffset - InstalledDirOffset)
51 Возвращает FString()
```

<a id="sym-405178"></a>

## FFastBuildControllerModule::FFastBuildControllerModule

Plugins/FastBuildController/Source/Private/FastBuildControllerModule.cpp, строка 55 · function

```
FFastBuildControllerModule::FFastBuildControllerModule()
```

AST · строки 55–66

```
56 Инициализирует — : bSupported(false) , bModuleInitialized(false) , bControllerInitialized(false) , TasksCS(new FCriticalSection()) , RootWorkingDirectory(FString::Printf(TEXT("%sUnrealFastBuildWorkingDir/"), FPlatformProcess::UserTempDir())) , WorkingDirectory(RootWorkingDirectory + FGuid::NewGuid().ToString(EGuidFormats::Digits)) , bShutdown(false)
64 Объявляет — const FGuid Guid = FGuid::NewGuid();
65 Записывает в IntermediateShadersDirectory значение FPaths::EngineIntermediateDir() / TEXT("Shaders") / TEXT("FB") / FApp::GetProjectName()
```

<a id="sym-405179"></a>

## FFastBuildControllerModule::~FFastBuildControllerModule

Plugins/FastBuildController/Source/Private/FastBuildControllerModule.cpp, строка 68 · function

```
FFastBuildControllerModule::~FFastBuildControllerModule()
```

AST · строки 68–76

```
70 Если (JobDispatcherThread)
72   Вызывает JobDispatcherThread->Stop()
75 Вызывает CleanWorkingDirectory()
```

<a id="sym-405180"></a>

## FFastBuildControllerModule::IsSupported

Plugins/FastBuildController/Source/Private/FastBuildControllerModule.cpp, строка 78 · function

```
bool FFastBuildControllerModule::IsSupported()
```

AST с фрагментами · строки 78–166

```
80 Если (bControllerInitialized)
82   Возвращает bSupported
85 Если (FParse::Param(FCommandLine::Get(), TEXT("nofastbuildcontroller")) || FParse::Param(FCommandLine::Get(), TEXT("nofastbuildshadercompile")) || FParse::Param(FCommandLine::Get(), TEXT("nofbuildshadercompile")) || FParse::Param(FCommandLine::Get(), TEXT("noshaderworker")))
90   Записывает в FASTBuildControllerVariables::Enabled значение 0
94 Если (FASTBuildControllerVariables::Enabled == 1)
96   Объявляет — const FString BrokeragePath = FPlatformMisc::GetEnvironmentVariable(TEXT("FASTBUILD_BROKERAGE_PATH"));
97   Если (BrokeragePath.IsEmpty())
99     Записывает в FASTBuildControllerVariables::Enabled значение 0
100     Возвращает false
103   Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
105   Объявляет — const FString FASTBuildAbsolutePath = IFileManager::Get().ConvertToAbsolutePathForExternalAppForWrite(*FastBuildUtilities::GetFastBuildExecutablePath());
106   Если (!PlatformFile.FileExists(*FASTBuildAbsolutePath))
108     Вызывает UE_LOGF(LogFastBuildController, Warning, "Cannot use FASTBuild Shader Compiler as FASTBuild is not found: %ls", *FPaths::ConvertRelativePathToFull(FASTBuildAbsolutePath))
110     Записывает в FASTBuildControllerVariables::Enabled значение 0
111     Возвращает false
114   Ветка препроцессора — #if PLATFORM_MAC
115     Объявляет — static bool bCopyMetalCompilerToIntermediateDir = true;
116     Если (bCopyMetalCompilerToIntermediateDir)
118       Операция — SCOPED_AUTORELEASE_POOL
122       Объявляет — const FString SrcDir = GetMetalCompilerFolder();
123       Если (SrcDir.Len() == 0)
125         Вызывает UE_LOGF(LogFastBuildController, Warning, "Cannot use FASTBuild Shader Compiler as Metal shader compiler could not be found")
126         Записывает в FASTBuildControllerVariables::Enabled значение 0
128       Иначе
130         Объявляет — const FString IntermediateShadersDir = FPaths::EngineIntermediateDir() / TEXT("Shaders");
131         Объявляет — const FString DestDir = IntermediateShadersDir / TEXT("metal");
132         Если (PlatformFile.DirectoryExists(*DestDir))
134           Вызывает PlatformFile.DeleteDirectoryRecursively(*DestDir)
137         Если (!PlatformFile.DirectoryExists(*IntermediateShadersDir))
139           Вызывает PlatformFile.CreateDirectoryTree(*IntermediateShadersDir)
142         Объявляет — NSFileManager* FileManager = [NSFileManager defaultManager];
143         Объявляет — const bool bCopied = [FileManager copyItemAtPath:SrcDir.GetNSString() toPath:DestDir.GetNSString() error:nil];
144         Если (!bCopied)
146           Вызывает UE_LOGF(LogFastBuildController, Warning, "Cannot use FASTBuild Shader Compiler as Metal shader compiler could not be copied to the intermediate folder: %ls -> %ls", *SrcDir, *DestDir)
148           Записывает в FASTBuildControllerVariables::Enabled значение 0
152       Записывает в bCopyMetalCompilerToIntermediateDir значение false
155     Если (FASTBuildControllerVariables::Enabled == 1)
157       Вызывает UE_LOGF(LogFastBuildController, Warning, "FASTBuild Shader Compiler is temporarily disabled on Mac until problems with locating Autogen shader folder are sorted out")
158       Записывает в FASTBuildControllerVariables::Enabled значение 0
163 Записывает в bSupported значение FASTBuildControllerVariables::Enabled == 1
165 Возвращает bSupported
```

<a id="sym-405181"></a>

## FFastBuildControllerModule::CreateUniqueFilePath

Plugins/FastBuildController/Source/Private/FastBuildControllerModule.cpp, строка 168 · function

```
FString FFastBuildControllerModule::CreateUniqueFilePath()
```

AST · строки 168–172

```
170 Вызывает check(bSupported)
171 Возвращает FString::Printf(TEXT("%s/%d-fbuild"), *WorkingDirectory, NextFileID.Increment())
```

<a id="sym-405182"></a>

## FFastBuildControllerModule::StartupModule

Plugins/FastBuildController/Source/Private/FastBuildControllerModule.cpp, строка 174 · function

```
void FFastBuildControllerModule::StartupModule()
```

AST · строки 174–181

```
176 Вызывает check(!bModuleInitialized)
178 Вызывает IModularFeatures::Get().RegisterModularFeature(GetModularFeatureType(), this)
180 Записывает в bModuleInitialized значение true
```

<a id="sym-405183"></a>

## FFastBuildControllerModule::ShutdownModule

Plugins/FastBuildController/Source/Private/FastBuildControllerModule.cpp, строка 183 · function

```
void FFastBuildControllerModule::ShutdownModule()
```

AST · строки 183–213

```
185 Вызывает check(bModuleInitialized)
187 Вызывает IModularFeatures::Get().UnregisterModularFeature(GetModularFeatureType(), this)
190 Если (JobDispatcherThread)
192   Вызывает JobDispatcherThread->Stop()
196 Цикл — for (auto Iter = DispatchedTasks.CreateIterator(); Iter; ++Iter)
198   Объявляет — FDistributedBuildTask* Task = Iter.Value();
199   Вызывает Task->Cancel()
200   Операция — delete Task
203 Объявляет — FDistributedBuildTask* Task;
204 Цикл с условием — while (PendingTasks.Dequeue(Task))
206   Вызывает Task->Cancel()
207   Операция — delete Task
210 Вызывает CleanWorkingDirectory()
211 Записывает в bModuleInitialized значение false
212 Записывает в bControllerInitialized значение false
```

<a id="sym-405184"></a>

## FFastBuildControllerModule::InitializeController

Plugins/FastBuildController/Source/Private/FastBuildControllerModule.cpp, строка 215 · function

```
void FFastBuildControllerModule::InitializeController()
```

AST · строки 215–231

```
217 Если (!IFileManager::Get().DirectoryExists(*RootWorkingDirectory))
219   Вызывает IFileManager::Get().MakeDirectory(*RootWorkingDirectory)
222 Вызывает IFileManager::Get().DeleteDirectory(*IntermediateShadersDirectory, false, true)
224 Если (IsSupported())
226   Записывает в JobDispatcherThread значение MakeUnique<FFastBuildJobProcessor>(*this)
227   Вызывает JobDispatcherThread->StartThread()
230 Записывает в bControllerInitialized значение true
```

<a id="sym-405185"></a>

## FFastBuildControllerModule::RemapPath

Plugins/FastBuildController/Source/Private/FastBuildControllerModule.cpp, строка 233 · function

```
FString FFastBuildControllerModule::RemapPath(const FString & SourcePath) const
```

AST · строки 233–264

```
235 Если (!FPaths::IsUnderDirectory(SourcePath, FPaths::RootDir()))
237   Объявляет — FString DestinationPath = SourcePath;
238   Объявляет — FString AbsoluteProjectDir = FPaths::ConvertRelativePathToFull(FPaths::ProjectDir());
239   Если (DestinationPath.StartsWith(AbsoluteProjectDir))
241     Записывает в DestinationPath значение DestinationPath.Mid(AbsoluteProjectDir.Len())
243   Если (DestinationPath.StartsWith(TEXT("\\\\"), ESearchCase::CaseSensitive))
245     Записывает в DestinationPath значение TEXT("____") + DestinationPath.Mid(2)
247   Вызывает DestinationPath.ReplaceInline(TEXT("\\"), TEXT("/"), ESearchCase::CaseSensitive)
248   Если (DestinationPath.Len() > 1 && DestinationPath[1] == ':')
250     Записывает в DestinationPath значение DestinationPath.Left(1) + TEXT("__") / DestinationPath.Mid(2)
252   Если (DestinationPath.Len() > 0 && DestinationPath[0] == '/')
254     Записывает в DestinationPath значение TEXT("__") + DestinationPath.Mid(1)
256   Записывает в DestinationPath значение IntermediateShadersDirectory / DestinationPath
258   Возвращает DestinationPath
260 Иначе
262   Возвращает SourcePath
```

<a id="sym-405186"></a>

## FFastBuildControllerModule::CleanWorkingDirectory

Plugins/FastBuildController/Source/Private/FastBuildControllerModule.cpp, строка 266 · function

```
void FFastBuildControllerModule::CleanWorkingDirectory()
```

AST · строки 266–285

```
268 Объявляет — IFileManager& FileManager = IFileManager::Get();
270 Если (!WorkingDirectory.IsEmpty())
272   Если (!FileManager.DeleteDirectory(*WorkingDirectory, false, true))
274     Вызывает UE_LOGF(LogFastBuildController, Log, "%ls => Failed to delete current working Directory => %ls", ANSI_TO_TCHAR(__FUNCTION__), *RootWorkingDirectory)
278 Если (!IntermediateShadersDirectory.IsEmpty())
280   Если (!FileManager.DeleteDirectory(*IntermediateShadersDirectory, false, true))
282     Вызывает UE_LOGF(LogFastBuildController, Log, "%ls => Failed to delete directory => %ls", ANSI_TO_TCHAR(__FUNCTION__), *IntermediateShadersDirectory)
```

<a id="sym-405187"></a>

## FFastBuildControllerModule::EnqueueTask

Plugins/FastBuildController/Source/Private/FastBuildControllerModule.cpp, строка 287 · function

```
TFuture<FDistributedBuildTaskResult> FFastBuildControllerModule::EnqueueTask(const FTaskCommandData & CommandData)
```

AST · строки 287–303

```
289 Вызывает check(bSupported)
291 Объявляет — TPromise<FDistributedBuildTaskResult> Promise;
292 Объявляет — TFuture<FDistributedBuildTaskResult> Future = Promise.GetFuture();
295 Объявляет — FDistributedBuildTask* Task = new FDistributedBuildTask(NextTaskID.Increment(), CommandData, MoveTemp(Promise));
297 Объявляет — FScopeLock Lock(TasksCS.Get());
298 Вызывает PendingTasks.Enqueue(Task)
299 Вызывает PendingTasksCounter.Increment()
302 Возвращает MoveTemp(Future)
```

<a id="sym-405188"></a>

## FFastBuildControllerModule::EnqueueTask

Plugins/FastBuildController/Source/Private/FastBuildControllerModule.cpp, строка 305 · function

```
void FFastBuildControllerModule::EnqueueTask(FDistributedBuildTask * Task)
```

AST · строки 305–312

```
307 Объявляет — FScopeLock Lock(TasksCS.Get());
309 Вызывает PendingTasks.Enqueue(Task)
311 Вызывает PendingTasksCounter.Increment()
```

<a id="sym-405189"></a>

## FFastBuildControllerModule::DequeueTask

Plugins/FastBuildController/Source/Private/FastBuildControllerModule.cpp, строка 314 · function

```
FDistributedBuildTask * FFastBuildControllerModule::DequeueTask()
```

AST · строки 314–325

```
316 Объявляет — FDistributedBuildTask* TaskPtr;
318 Объявляет — FScopeLock Lock(TasksCS.Get());
320 Вызывает PendingTasks.Dequeue(TaskPtr)
323 Вызывает PendingTasksCounter.Increment()
324 Возвращает TaskPtr
```

<a id="sym-405190"></a>

## FFastBuildControllerModule::RegisterDispatchedTask

Plugins/FastBuildController/Source/Private/FastBuildControllerModule.cpp, строка 327 · function

```
void FFastBuildControllerModule::RegisterDispatchedTask(FDistributedBuildTask * DispatchedTask)
```

AST · строки 327–334

```
329 Вложенное определение — check(DispatchedTask)
```

<a id="sym-405191"></a>

## FFastBuildControllerModule::ReEnqueueDispatchedTasks

Plugins/FastBuildController/Source/Private/FastBuildControllerModule.cpp, строка 336 · function

```
void FFastBuildControllerModule::ReEnqueueDispatchedTasks()
```

AST · строки 336–346

```
338 Объявляет — FScopeLock Lock(TasksCS.Get());
340 Перебор — for (const TPair<uint32, FDistributedBuildTask*>& DispatchedTaskEntry : DispatchedTasks)
342   Вызывает EnqueueTask(DispatchedTaskEntry.Value)
345 Вызывает DispatchedTasks.Reset()
```

<a id="sym-405192"></a>

## FFastBuildControllerModule::DeRegisterDispatchedTasks

Plugins/FastBuildController/Source/Private/FastBuildControllerModule.cpp, строка 348 · function

```
void FFastBuildControllerModule::DeRegisterDispatchedTasks(const TArray<uint32> & InTasksID)
```

AST · строки 348–355

```
350 Перебор — for (const uint32& TaskID : InTasksID)
352   Объявляет — FScopeLock Lock(TasksCS.Get());
353   Вызывает DispatchedTasks.Remove(TaskID)
```

<a id="sym-405193"></a>

## FFastBuildControllerModule::ReportJobProcessed

Plugins/FastBuildController/Source/Private/FastBuildControllerModule.cpp, строка 357 · function

```
void FFastBuildControllerModule::ReportJobProcessed(FDistributedBuildTask * CompletedTask,const FTaskResponse & InTaskResponse)
```

AST · строки 357–361

```
359 Вызывает CompletedTask->Finalize(InTaskResponse.ReturnCode)
360 Операция — delete CompletedTask
```

<a id="sym-405194"></a>

## FFastBuildControllerModule::Get

Plugins/FastBuildController/Source/Private/FastBuildControllerModule.cpp, строка 363 · function

```
FFastBuildControllerModule & FFastBuildControllerModule::Get()
```

Границы Ctags · строки 363–366

```
365 Возвращает FModuleManager::LoadModuleChecked<FFastBuildControllerModule>(TEXT("FastBuildController"))
```

<a id="sym-405195"></a>

## IMPLEMENT_MODULE

Plugins/FastBuildController/Source/Private/FastBuildControllerModule.cpp, строка 368 · prototype

```
IMPLEMENT_MODULE(FFastBuildControllerModule,FastBuildController)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-405196"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/FastBuildController/Source/Private/FastBuildJobProcessor.cpp, строка 39 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogFastBuildJobProcessor,Log,Log)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-405197"></a>

## FFastBuildJobProcessor::FFastBuildJobProcessor

Plugins/FastBuildController/Source/Private/FastBuildJobProcessor.cpp, строка 43 · function

```
FFastBuildJobProcessor::FFastBuildJobProcessor(FFastBuildControllerModule & InControllerModule)
```

AST · строки 43–50

```
44 Инициализирует — : Thread(nullptr), BuildProcessID(0), LastTimeKickedOffJobs(0), ControllerModule(InControllerModule), bIsWorkDone(false)
49 Пустое тело функции.
```

<a id="sym-405198"></a>

## FFastBuildJobProcessor::~FFastBuildJobProcessor

Plugins/FastBuildController/Source/Private/FastBuildJobProcessor.cpp, строка 52 · function

```
FFastBuildJobProcessor::~FFastBuildJobProcessor()
```

AST · строки 52–67

```
54 Если (BuildProcessHandle.IsValid())
57   Вызывает FPlatformProcess::TerminateProc(BuildProcessHandle)
58   Вызывает FPlatformProcess::CloseProc(BuildProcessHandle)
59   Вызывает FPlatformProcess::ClosePipe(PipeRead, PipeWrite)
62 Если (Thread)
64   Операция — delete Thread
65   Записывает в Thread значение nullptr
```

<a id="sym-405199"></a>

## FFastBuildJobProcessor::Run

Plugins/FastBuildController/Source/Private/FastBuildJobProcessor.cpp, строка 69 · function

```
uint32 FFastBuildJobProcessor::Run()
```

AST · строки 69–97

```
71 Записывает в bIsWorkDone значение false
72 Записывает в LastTimeKickedOffJobs значение FPlatformTime::Cycles()
74 Цикл с условием — while (!bForceStop)
76   Объявляет — const float ElapsedSeconds = (FPlatformTime::Cycles() - LastTimeKickedOffJobs) * FPlatformTime::GetSecondsPerCycle();
77   Объявляет — const bool bShouldKickoffJobsAnyway = ElapsedSeconds > FastBuildJobProcessorOptions::MaxTimeWithPendingJobs && ControllerModule.GetPendingTasksAmount() > 0;
80   Если (bShouldKickoffJobsAnyway || ControllerModule.GetPendingTasksAmount() > FastBuildJobProcessorOptions::MinJobsToKickOff)
82     Записывает в LastTimeKickedOffJobs значение FPlatformTime::Cycles()
83     Вызывает SubmitPendingJobs()
86   Если (ControllerModule.AreTasksDispatched())
88     Вызывает MonitorFastBuildProcess()
89     Вызывает GatherBuildResults()
92   Вызывает FPlatformProcess::Sleep(FastBuildJobProcessorOptions::SleepTimeBetweenActions)
95 Записывает в bIsWorkDone значение true
96 Возвращает 0
```

<a id="sym-405200"></a>

## FFastBuildJobProcessor::StartThread

Plugins/FastBuildController/Source/Private/FastBuildJobProcessor.cpp, строка 99 · function

```
void FFastBuildJobProcessor::StartThread()
```

AST · строки 99–102

```
101 Записывает в Thread значение FRunnableThread::Create(this, TEXT("FastBuildJobProcessor"), 0, TPri_Normal, FPlatformAffinity::GetPoolThreadMask())
```

<a id="sym-405201"></a>

## FFastBuildJobProcessor::MonitorFastBuildProcess

Plugins/FastBuildController/Source/Private/FastBuildJobProcessor.cpp, строка 104 · function

```
void FFastBuildJobProcessor::MonitorFastBuildProcess()
```

AST · строки 104–181

```
106 Если (!BuildProcessHandle.IsValid())
108   Завершает вызов без значения
111 Объявляет — bool bDoExitCheck = false;
112 Если (FPlatformProcess::IsProcRunning(BuildProcessHandle))
114   Объявляет — const FString STDOutput = FPlatformProcess::ReadPipe(PipeRead);
115   Если (STDOutput.Len() > 0)
117     Объявляет — TArray<FString> Lines;
118     Вызывает STDOutput.ParseIntoArrayLines(Lines)
119     Перебор — for (const FString& Line : Lines)
121       Вызывает UE_LOGF(LogFastBuildJobProcessor, Verbose, "%ls", *Line)
125   Если (!ControllerModule.AreTasksDispatchedOrPending())
129     Вызывает FPlatformProcess::WaitForProc(BuildProcessHandle)
130     Записывает в bDoExitCheck значение true
133 Иначе
135   Записывает в bDoExitCheck значение true
138 Если (bDoExitCheck)
142   Вызывает GatherBuildResults()
146   Объявляет — int32 ReturnCode = 0;
147   Вызывает FPlatformProcess::GetProcReturnCode(BuildProcessHandle, &ReturnCode)
149   Выбор ветви — switch (ReturnCode)
151     Ветка FBUILD_OK
153       Выходит из ближайшего цикла или switch — break;
155     Ветка FBUILD_ERROR_LOADING_BFF
156       Вызывает UE_LOGF(LogFastBuildJobProcessor, Fatal, "There was an error parsing FASTBuild script. This might be due to platform dependencies having files with the same names (Code %d).", ReturnCode)
157       Выходит из ближайшего цикла или switch — break;
158     Ветка FBUILD_BUILD_FAILED
159     Ветка FBUILD_BAD_ARGS
160     Ветка FBUILD_FAILED_TO_SPAWN_WRAPPER
161     Ветка FBUILD_FAILED_TO_SPAWN_WRAPPER_FINAL
162     Ветка FBUILD_WRAPPER_CRASHED
164       Вызывает UE_LOGF(LogFastBuildJobProcessor, Fatal, "An error occurred during an FASTBuild shader compilation job. One or more of the shader compile worker processes exited unexpectedly (Code %d).", ReturnCode)
165       Выходит из ближайшего цикла или switch — break;
166     Ветка default
167       Вызывает UE_LOGF(LogFastBuildJobProcessor, Display, "An unknown error occurred during an FASTBuild shader compilation job (Code %d). Incomplete shader jobs will be redispatched in another FASTBuild build.", ReturnCode)
168       Выходит из ближайшего цикла или switch — break;
169     Ветка FBUILD_ALREADY_RUNNING
170       Вызывает UE_LOGF(LogFastBuildJobProcessor, Display, "FASTBuild is already running. Incomplete shader jobs will be redispatched in another FASTBuild build.")
171       Выходит из ближайшего цикла или switch — break;
174   Если (ReturnCode != FBUILD_OK && ReturnCode != FBUILD_ALREADY_RUNNING)
176     Вызывает ControllerModule.ReEnqueueDispatchedTasks()
179   Вызывает BuildProcessHandle.Reset()
```

<a id="sym-405202"></a>

## FFastBuildJobProcessor::WriteScriptFileToDisk

Plugins/FastBuildController/Source/Private/FastBuildJobProcessor.cpp, строка 183 · function

```
void FFastBuildJobProcessor::WriteScriptFileToDisk(const TArray<FDistributedBuildTask * > & PendingTasks,const FString & ScriptFilename,const FString & WorkerName) const
```

AST с фрагментами · строки 183–234

```
186 Объявляет — TUniquePtr<FArchive> ScriptFile(FastBuildUtilities::CreateFileHelper(ScriptFilename));
187 Вызывает check(ScriptFile.IsValid())
189 Вызывает FastBuildUtilities::FASTBuildWriteScriptFileHeader(PendingTasks, *ScriptFile, WorkerName)
192 Перебор — for (const FDistributedBuildTask* CompilationTask : PendingTasks)
194   Объявляет — FString WorkerAbsoluteDirectory = IFileManager::Get().ConvertToAbsolutePathForExternalAppForWrite(*ControllerModule.GetWorkingDirectory());
195   Вызывает FPaths::NormalizeDirectoryName(WorkerAbsoluteDirectory)
197   Объявляет — const FString ExecFunction = FString::Printf( TEXT("ObjectList('ShaderBatch-%d')" LINE_TERMINATOR_ANSI) TEXT("{" LINE_TERMINATOR_ANSI) TEXT("\t.Compiler = 'ShaderCompiler'" LINE_TERMINATOR_ANSI) TEXT("\t.CompilerOptions = '\"\" %d %d \"%%1\" \"%%2\"'" LINE_TERMINATOR_ANSI) TEXT("\t.CompilerOutputExtension = '.out'" LINE_TERMINATOR_ANSI) TEXT("\t.CompilerInputFiles = { '%s' }" LINE_TERMINATOR_ANSI) TEXT("\t.CompilerOutputPath = '%s'" LINE_TERMINATOR_ANSI) TEXT("}" LINE_TERMINATOR_ANSI LINE_TERMINATOR_ANSI), CompilationTask->ID, FGenericPlatformProcess::GetCurrentProcessId(), CompilationTask->ID, *CompilationTask->CommandData.InputFileName, *WorkerAbsoluteDirectory);
212   Вызывает ScriptFile->Serialize((void*)StringCast<ANSICHAR>(*ExecFunction, ExecFunction.Len()).Get(), sizeof(ANSICHAR) * ExecFunction.Len())
215 Объявляет — const FString AliasBuildTargetOpen = FString( TEXT("Alias('all')" LINE_TERMINATOR_ANSI) TEXT("{" LINE_TERMINATOR_ANSI) TEXT("\t.Targets = { " LINE_TERMINATOR_ANSI) );
220 Вызывает ScriptFile->Serialize((void*)StringCast<ANSICHAR>(*AliasBuildTargetOpen, AliasBuildTargetOpen.Len()).Get(), sizeof(ANSICHAR) * AliasBuildTargetOpen.Len())
222 Перебор — for (FDistributedBuildTask* CompilationTask : PendingTasks)
224   Объявляет — const FString TargetExport = FString::Printf(TEXT("'ShaderBatch-%d', "), CompilationTask->ID);
225   Вызывает ScriptFile->Serialize((void*)StringCast<ANSICHAR>(*TargetExport, TargetExport.Len()).Get(), sizeof(ANSICHAR) * TargetExport.Len())
227   Вызывает ControllerModule.RegisterDispatchedTask(CompilationTask)
231 Объявляет — const FString AliasBuildTargetClose = FString(TEXT(" }" LINE_TERMINATOR_ANSI "}" LINE_TERMINATOR_ANSI));
232 Вызывает ScriptFile->Serialize((void*)StringCast<ANSICHAR>(*AliasBuildTargetClose, AliasBuildTargetClose.Len()).Get(), sizeof(ANSICHAR) * AliasBuildTargetClose.Len())
233 Записывает в ScriptFile значение nullptr
```

<a id="sym-405203"></a>

## FFastBuildJobProcessor::SubmitPendingJobs

Plugins/FastBuildController/Source/Private/FastBuildJobProcessor.cpp, строка 236 · function

```
void FFastBuildJobProcessor::SubmitPendingJobs()
```

AST · строки 236–284

```
238 Если (BuildProcessHandle.IsValid() && FPlatformProcess::IsProcRunning(BuildProcessHandle))
240   Завершает вызов без значения
243 Если (!ControllerModule.AreTasksPending())
245   Завершает вызов без значения
248 Объявляет — TArray<FDistributedBuildTask*> TasksToSubmit;
249 Объявляет — FDistributedBuildTask* PendingTask = nullptr;
251 Объявляет — FScopeLock Lock(ControllerModule.GetTasksCS());
252 Цикл с условием — while (ControllerModule.AreTasksPending())
254   Записывает в PendingTask значение ControllerModule.DequeueTask()
255   Вызывает TasksToSubmit.Add(PendingTask)
259 Объявляет — const FString ScriptFilename = ControllerModule.GetWorkingDirectory() / FASTBuildScriptFileName;
260 Объявляет — const FString WorkerName = TasksToSubmit[0]->CommandData.Command;
261 Объявляет — const uint32 DispatcherID = TasksToSubmit[0]->CommandData.DispatcherPID;
264 Вызывает WriteScriptFileToDisk(TasksToSubmit, ScriptFilename, WorkerName)
266 Объявляет — const FString FASTBuildConsoleArgs = TEXT("-config \"") + ScriptFilename + TEXT("\" -dist -clean -monitor");
269 Вызывает verify(FPlatformProcess::CreatePipe(PipeRead, PipeWrite))
270 Записывает в BuildProcessHandle значение FPlatformProcess::CreateProc(*FastBuildUtilities::GetFastBuildExecutablePath(), *FASTBuildConsoleArgs, false, false, true, &BuildProcessID, 0, nullptr, PipeWrite)
271 Если (!BuildProcessHandle.IsValid())
273   Вызывает UE_LOGF(LogFastBuildJobProcessor, Fatal, "Failed to launch %ls during shader compilation.", *FastBuildUtilities::GetFastBuildExecutablePath())
278 Если (WorkerName.Contains(TEXT("ShaderCompile")))
280   Объявляет — uint32 BuildMonitorProcessID;
281   Объявляет — FProcHandle BuildMonitorHandle = FPlatformProcess::CreateProc(*WorkerName, *FString::Printf(TEXT("-xgemonitor %d %d"), DispatcherID, BuildProcessID), true, false, false, &BuildMonitorProcessID, 0, nullptr, nullptr);
282   Вызывает FPlatformProcess::CloseProc(BuildMonitorHandle)
```

<a id="sym-405204"></a>

## FFastBuildJobProcessor::GatherBuildResults

Plugins/FastBuildController/Source/Private/FastBuildJobProcessor.cpp, строка 286 · function

```
void FFastBuildJobProcessor::GatherBuildResults() const
```

AST · строки 286–323

```
288 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
289 Объявляет — IFileManager& FileManager = IFileManager::Get();
291 Объявляет — TArray<uint32> CompletedTasks;
292 Перебор — for (const TPair<uint32, FDistributedBuildTask*>& DispatchedTaskEntry : ControllerModule.GetDispatchedTasks())
294   Объявляет — FDistributedBuildTask* CompileTask = DispatchedTaskEntry.Value;
296   Объявляет — constexpr uint64 VersionAndFileSizeSize = sizeof(uint32) + sizeof(uint64);
297   Если (PlatformFile.FileExists(*CompileTask->CommandData.OutputFileName) && FileManager.FileSize(*CompileTask->CommandData.OutputFileName) > VersionAndFileSizeSize)
300     Объявляет — TUniquePtr<FArchive> OutputFilePtr(FileManager.CreateFileReader(*CompileTask->CommandData.OutputFileName, FILEREAD_Silent));
301     Если (OutputFilePtr)
303       Объявляет — FArchive& OutputFile = *OutputFilePtr;
304       Объявляет — int32 OutputVersion;
305       Операция — OutputFile << OutputVersion
306       Объявляет — int64 FileSize = 0;
307       Операция — OutputFile << FileSize
310       Если (OutputFile.TotalSize() >= FileSize)
312         Объявляет — FTaskResponse TaskCompleted;
313         Записывает в TaskCompleted.ID значение CompileTask->ID
314         Записывает в TaskCompleted.ReturnCode значение 0
316         Вызывает ControllerModule.ReportJobProcessed(CompileTask, TaskCompleted)
317         Вызывает CompletedTasks.Add(DispatchedTaskEntry.Key)
322 Вызывает ControllerModule.DeRegisterDispatchedTasks(CompletedTasks)
```

<a id="sym-405205"></a>

## FastBuildUtilities::WriteShaderWorkerDependenciesToFile

Plugins/FastBuildController/Source/Private/FastBuildUtilities.cpp, строка 25 · function

```
void FastBuildUtilities::WriteShaderWorkerDependenciesToFile(FArchive & ScriptFile)
```

AST · строки 25–45

```
27 Объявляет — FDependencyEnumerator DllDeps = FDependencyEnumerator(ScriptFile, TEXT("ShaderCompileWorker-"), PLATFORM_WINDOWS == 1 ? TEXT(".dll") : (PLATFORM_MAC == 1 ? TEXT(".dylib") : TEXT(".so")));
28 Вызывает IFileManager::Get().IterateDirectoryRecursively(*FPlatformProcess::GetModulesDirectory(), DllDeps)
29 Объявляет — FDependencyEnumerator ModulesDeps = FDependencyEnumerator(ScriptFile, TEXT("ShaderCompileWorker"), TEXT(".modules"));
30 Вызывает IFileManager::Get().IterateDirectoryRecursively(*FPlatformProcess::GetModulesDirectory(), ModulesDeps)
31 Если (FASTBuildControllerUtilitiesVariables::SendWorkerApplicationDebugSymbols)
33   Ветка препроцессора — #if PLATFORM_WINDOWS
34     Объявляет — FDependencyEnumerator PdbDeps = FDependencyEnumerator(ScriptFile, TEXT("ShaderCompileWorker"), TEXT(".pdb"));
35     Вызывает IFileManager::Get().IterateDirectoryRecursively(*FPlatformProcess::GetModulesDirectory(), PdbDeps)
39 Объявляет — FDependencyEnumerator IniDeps = FDependencyEnumerator(ScriptFile, nullptr, TEXT(".ini"));
40 Объявляет — TArray<FString> EngineConfigDirs = FPaths::GetExtensionDirs(FPaths::EngineDir(), TEXT("Config"));
41 Перебор — for (const FString& ConfigDir : EngineConfigDirs)
43   Вызывает IFileManager::Get().IterateDirectoryRecursively(*ConfigDir, IniDeps)
```

<a id="sym-405206"></a>

## FastBuildUtilities::ReplaceEnvironmentVariablesInPath

Plugins/FastBuildController/Source/Private/FastBuildUtilities.cpp, строка 47 · function

```
FString FastBuildUtilities::ReplaceEnvironmentVariablesInPath(const FString & ExtraFilePartialPath)
```

AST · строки 47–82

```
49 Объявляет — FString ParsedPath;
53 Если (ExtraFilePartialPath.Contains(TEXT("%")))
55   Объявляет — TArray<FString> PathSections;
56   Вызывает ExtraFilePartialPath.ParseIntoArray(PathSections,TEXT("/"))
58   Перебор — for (FString& Section : PathSections)
60     Если (Section.Contains(TEXT("%")))
62       Вызывает Section.RemoveFromStart(TEXT("%"))
63       Вызывает Section.RemoveFromEnd(TEXT("%"))
64       Записывает в Section значение FPlatformMisc::GetEnvironmentVariable(*Section)
68   Перебор — for (FString& Section : PathSections)
70     Обновляет ParsedPath операцией /= с Section
73   Вызывает FPaths::NormalizeDirectoryName(ParsedPath)
76 Если (ParsedPath.IsEmpty())
78   Записывает в ParsedPath значение ExtraFilePartialPath
81 Возвращает ParsedPath
```

<a id="sym-405207"></a>

## FastBuildUtilities::WriteDependenciesToFileUsingWildcardPath

Plugins/FastBuildController/Source/Private/FastBuildUtilities.cpp, строка 84 · function

```
void FastBuildUtilities::WriteDependenciesToFileUsingWildcardPath(FArchive & ScriptFile,FString ParsedPath)
```

AST · строки 84–107

```
86 Если (ParsedPath.Contains(TEXT("*")))
88   Объявляет — TArray<FString> PathSections;
89   Вызывает ParsedPath.ParseIntoArray(PathSections,TEXT("/"))
91   Объявляет — FString PartialPath;
92   Перебор — for (const FString& Section : PathSections)
94     Если (Section.Contains(TEXT("*")))
96       Объявляет — FString Prefix;
97       Объявляет — FString Extension;
98       Вызывает Section.Split(TEXT("*"),&Prefix,&Extension)
100       Объявляет — FDependencyEnumerator WildcardQuery = FDependencyEnumerator(ScriptFile, *Prefix, *Extension);
101       Вызывает IFileManager::Get().IterateDirectoryRecursively(*PartialPath, WildcardQuery)
102       Выходит из ближайшего цикла или switch — break;
104     Обновляет PartialPath операцией /= с Section
```

<a id="sym-405208"></a>

## FastBuildUtilities::WritePlatformCompilerDependenciesToFile

Plugins/FastBuildController/Source/Private/FastBuildUtilities.cpp, строка 109 · function

```
void FastBuildUtilities::WritePlatformCompilerDependenciesToFile(FArchive & ScriptFile)
```

AST с фрагментами · строки 109–135

```
111 Объявляет — ITargetPlatformManagerModule* TargetPlatformManager = GetTargetPlatformManager();
112 Объявляет — TArray<FString> FASTBuild_Toolchain;
113 Перебор — for (ITargetPlatform* TargetPlatform : TargetPlatformManager->GetTargetPlatforms())
115   Вызывает TargetPlatform->GetShaderCompilerDependencies(FASTBuild_Toolchain)
118 Перебор — for (const FString& ExtraFilePartialPath : FASTBuild_Toolchain)
120   Объявляет — FString ParsedPath = ReplaceEnvironmentVariablesInPath(ExtraFilePartialPath);
122   Если (ParsedPath.Contains(TEXT("*")))
126     Вызывает WriteDependenciesToFileUsingWildcardPath(ScriptFile, ParsedPath)
128   Иначе
130     Записывает в ParsedPath значение TEXT("\t\t'") + IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*(ParsedPath)) + TEXT("'," LINE_TERMINATOR_ANSI)
131     Вызывает ScriptFile.Serialize((void*)StringCast<ANSICHAR>(*ParsedPath, ParsedPath.Len()).Get(), sizeof(ANSICHAR) * ParsedPath.Len())
```

<a id="sym-405209"></a>

## FastBuildUtilities::FASTBuildWriteScriptFileHeader

Plugins/FastBuildController/Source/Private/FastBuildUtilities.cpp, строка 137 · function

```
void FastBuildUtilities::FASTBuildWriteScriptFileHeader(const TArray<FDistributedBuildTask * > & InCompilationTasks,FArchive & ScriptFile,const FString & WorkerName)
```

AST с фрагментами · строки 137–167

```
139 Объявляет — static constexpr TCHAR HeaderTemplate[] = TEXT("Settings" LINE_TERMINATOR_ANSI)
141 Вызывает TEXT("{" LINE_TERMINATOR_ANSI)
142 Вызывает TEXT("\t.CachePath = '%s'" LINE_TERMINATOR_ANSI)
143 Вызывает TEXT("}" LINE_TERMINATOR_ANSI)
144 Вызывает TEXT(LINE_TERMINATOR_ANSI)
145 Вызывает TEXT("Compiler('ShaderCompiler')" LINE_TERMINATOR_ANSI)
146 Вызывает TEXT("{" LINE_TERMINATOR_ANSI)
147 Вызывает TEXT("\t.CompilerFamily = 'custom'" LINE_TERMINATOR_ANSI)
148 Вызывает TEXT("\t.Executable = '%s'" LINE_TERMINATOR_ANSI)
149 Вызывает TEXT("\t.ExecutableRootPath = '%s'" LINE_TERMINATOR_ANSI)
150 Вызывает TEXT("\t.SimpleDistributionMode = true" LINE_TERMINATOR_ANSI)
151 Вызывает TEXT("\t.ExtraFiles = " LINE_TERMINATOR_ANSI)
152 Вызывает TEXT("\t{" LINE_TERMINATOR_ANSI)
154 Объявляет — const FString HeaderString = FString::Printf(HeaderTemplate, *FastBuildUtilities::GetFastBuildCache(), *WorkerName, *IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*FPaths::RootDir()));
156 Вызывает ScriptFile.Serialize((void*)StringCast<ANSICHAR>(*HeaderString, HeaderString.Len()).Get(), sizeof(ANSICHAR) * HeaderString.Len())
159 Вызывает WritePlatformCompilerDependenciesToFile(ScriptFile)
161 Вызывает WriteShaderWorkerDependenciesToFile(ScriptFile)
163 Объявляет — const FString ExtraFilesFooter = TEXT("\t}" LINE_TERMINATOR_ANSI)
165 Вызывает TEXT("}" LINE_TERMINATOR_ANSI)
166 Вызывает ScriptFile.Serialize((void*)StringCast<ANSICHAR>(*ExtraFilesFooter, ExtraFilesFooter.Len()).Get(), sizeof(ANSICHAR) * ExtraFilesFooter.Len())
```

<a id="sym-405210"></a>

## FastBuildUtilities::CreateFileHelper

Plugins/FastBuildController/Source/Private/FastBuildUtilities.cpp, строка 169 · function

```
FArchive * FastBuildUtilities::CreateFileHelper(const FString & InFileName)
```

AST · строки 169–193

```
174 Объявляет — FArchive* File = nullptr;
175 Объявляет — int32 RetryCount = 0;
178 Цикл с условием — while (File == nullptr && RetryCount < 200)
180   Если (RetryCount > 0)
182     Вызывает FPlatformProcess::Sleep(0.01f)
184   Записывает в File значение IFileManager::Get().CreateFileWriter(*InFileName, FILEWRITE_EvenIfReadOnly)
185   Операция — RetryCount++
187 Если (File == nullptr)
189   Записывает в File значение IFileManager::Get().CreateFileWriter(*InFileName, FILEWRITE_EvenIfReadOnly | FILEWRITE_NoFail)
191 Вызывает checkf(File, TEXT("Failed to create file %s!"), *InFileName)
192 Возвращает File
```

<a id="sym-405211"></a>

## FastBuildUtilities::GetFastBuildExecutablePath

Plugins/FastBuildController/Source/Private/FastBuildUtilities.cpp, строка 195 · function

```
FString FastBuildUtilities::GetFastBuildExecutablePath()
```

AST · строки 195–207

```
197 Объявляет — FString FASTBuildExecutablePath = TEXT("PLATFORM NOT SUPPORTED");
198 Ветка препроцессора — #if PLATFORM_WINDOWS
199   Записывает в FASTBuildExecutablePath значение FPaths::EngineDir() / TEXT("Extras\\ThirdPartyNotUE\\FASTBuild\\Win64\\FBuild.exe")
200   Ветка препроцессора — #elif PLATFORM_MAC
201     Записывает в FASTBuildExecutablePath значение FPaths::EngineDir() / TEXT("Extras/ThirdPartyNotUE/FASTBuild/Mac/FBuild")
202     Ветка препроцессора — #elif PLATFORM_LINUX
203       Записывает в FASTBuildExecutablePath значение FPaths::EngineDir() / TEXT("Extras/ThirdPartyNotUE/FASTBuild/Linux/fbuild")
206 Возвращает FASTBuildExecutablePath
```

<a id="sym-405212"></a>

## FastBuildUtilities::GetFastBuildCache

Plugins/FastBuildController/Source/Private/FastBuildUtilities.cpp, строка 209 · function

```
FString FastBuildUtilities::GetFastBuildCache()
```

AST · строки 209–212

```
211 Возвращает FPaths::ProjectSavedDir() / TEXT("FASTBuildCache")
```

<a id="sym-405213"></a>

## FFastBuildControllerModule::CleanWorkingDirectory

Plugins/FastBuildController/Source/Public/FastBuildControllerModule.h, строка 42 · prototype

```
void FFastBuildControllerModule::CleanWorkingDirectory()
```

[Разбор связанной реализации](symbols-0406.md#sym-405186)

<a id="sym-405214"></a>

## FFastBuildControllerModule::FFastBuildControllerModule

Plugins/FastBuildController/Source/Public/FastBuildControllerModule.h, строка 45 · prototype

```
FFastBuildControllerModule::FFastBuildControllerModule()
```

[Разбор связанной реализации](symbols-0406.md#sym-405178)

<a id="sym-405215"></a>

## FFastBuildControllerModule::~FFastBuildControllerModule

Plugins/FastBuildController/Source/Public/FastBuildControllerModule.h, строка 46 · prototype

```
FFastBuildControllerModule::~FFastBuildControllerModule()
```

[Разбор связанной реализации](symbols-0406.md#sym-405179)

<a id="sym-405216"></a>

## FFastBuildControllerModule::StartupModule

Plugins/FastBuildController/Source/Public/FastBuildControllerModule.h, строка 48 · prototype

```
void FFastBuildControllerModule::StartupModule()
```

[Разбор связанной реализации](symbols-0406.md#sym-405182)

<a id="sym-405217"></a>

## FFastBuildControllerModule::ShutdownModule

Plugins/FastBuildController/Source/Public/FastBuildControllerModule.h, строка 49 · prototype

```
void FFastBuildControllerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0406.md#sym-405183)

<a id="sym-405218"></a>

## FFastBuildControllerModule::RequiresRelativePaths

Plugins/FastBuildController/Source/Public/FastBuildControllerModule.h, строка 51 · function

```
bool FFastBuildControllerModule::RequiresRelativePaths()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 51–51

```
51 Возвращает true
```

<a id="sym-405219"></a>

## FFastBuildControllerModule::InitializeController

Plugins/FastBuildController/Source/Public/FastBuildControllerModule.h, строка 53 · prototype

```
void FFastBuildControllerModule::InitializeController()
```

[Разбор связанной реализации](symbols-0406.md#sym-405184)

<a id="sym-405220"></a>

## FFastBuildControllerModule::GetName

Plugins/FastBuildController/Source/Public/FastBuildControllerModule.h, строка 55 · function

```
const FString FFastBuildControllerModule::GetName()
```

Возвращает результат FString с аргументами "FastBuild Controller". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает FString("FastBuild Controller")
```

<a id="sym-405221"></a>

## FFastBuildControllerModule::RemapPath

Plugins/FastBuildController/Source/Public/FastBuildControllerModule.h, строка 57 · prototype

```
FString FFastBuildControllerModule::RemapPath(const FString & SourcePath) const
```

[Разбор связанной реализации](symbols-0406.md#sym-405185)

<a id="sym-405222"></a>

## FFastBuildControllerModule::IsSupported

Plugins/FastBuildController/Source/Public/FastBuildControllerModule.h, строка 59 · prototype

```
bool FFastBuildControllerModule::IsSupported()
```

[Разбор связанной реализации](symbols-0406.md#sym-405180)

<a id="sym-405223"></a>

## FFastBuildControllerModule::CreateUniqueFilePath

Plugins/FastBuildController/Source/Public/FastBuildControllerModule.h, строка 61 · prototype

```
FString FFastBuildControllerModule::CreateUniqueFilePath()
```

[Разбор связанной реализации](symbols-0406.md#sym-405181)

<a id="sym-405224"></a>

## FFastBuildControllerModule::EnqueueTask

Plugins/FastBuildController/Source/Public/FastBuildControllerModule.h, строка 62 · prototype

```
TFuture<FDistributedBuildTaskResult> FFastBuildControllerModule::EnqueueTask(const FTaskCommandData & CommandData)
```

[Разбор связанной реализации](symbols-0406.md#sym-405187)

<a id="sym-405225"></a>

## FFastBuildControllerModule::EnqueueTask

Plugins/FastBuildController/Source/Public/FastBuildControllerModule.h, строка 64 · prototype

```
void FFastBuildControllerModule::EnqueueTask(FDistributedBuildTask * Task)
```

[Разбор связанной реализации](symbols-0406.md#sym-405188)

<a id="sym-405226"></a>

## FFastBuildControllerModule::DequeueTask

Plugins/FastBuildController/Source/Public/FastBuildControllerModule.h, строка 65 · prototype

```
FDistributedBuildTask * FFastBuildControllerModule::DequeueTask()
```

[Разбор связанной реализации](symbols-0406.md#sym-405189)

<a id="sym-405227"></a>

## FFastBuildControllerModule::RegisterDispatchedTask

Plugins/FastBuildController/Source/Public/FastBuildControllerModule.h, строка 67 · prototype

```
void FFastBuildControllerModule::RegisterDispatchedTask(FDistributedBuildTask * DispatchedTask)
```

[Разбор связанной реализации](symbols-0406.md#sym-405190)

<a id="sym-405228"></a>

## FFastBuildControllerModule::ReEnqueueDispatchedTasks

Plugins/FastBuildController/Source/Public/FastBuildControllerModule.h, строка 68 · prototype

```
void FFastBuildControllerModule::ReEnqueueDispatchedTasks()
```

[Разбор связанной реализации](symbols-0406.md#sym-405191)

<a id="sym-405229"></a>

## FFastBuildControllerModule::DeRegisterDispatchedTasks

Plugins/FastBuildController/Source/Public/FastBuildControllerModule.h, строка 69 · prototype

```
void FFastBuildControllerModule::DeRegisterDispatchedTasks(const TArray<uint32> & InTasksID)
```

[Разбор связанной реализации](symbols-0406.md#sym-405192)

<a id="sym-405230"></a>

## FFastBuildControllerModule::ReportJobProcessed

Plugins/FastBuildController/Source/Public/FastBuildControllerModule.h, строка 70 · prototype

```
void FFastBuildControllerModule::ReportJobProcessed(FDistributedBuildTask * CompletedTask,const FTaskResponse & InTaskResponse)
```

[Разбор связанной реализации](symbols-0406.md#sym-405193)

<a id="sym-405231"></a>

## FFastBuildControllerModule::Get

Plugins/FastBuildController/Source/Public/FastBuildControllerModule.h, строка 72 · prototype

```
FFastBuildControllerModule & FFastBuildControllerModule::Get()
```

[Разбор связанной реализации](symbols-0406.md#sym-405194)

<a id="sym-405232"></a>

## FFastBuildControllerModule::AreTasksPending

Plugins/FastBuildController/Source/Public/FastBuildControllerModule.h, строка 74 · function

```
bool FFastBuildControllerModule::AreTasksPending() const
```

AST · строки 74–78

```
76 Объявляет — FScopeLock Lock(TasksCS.Get());
77 Возвращает !PendingTasks.IsEmpty()
```

<a id="sym-405233"></a>

## FFastBuildControllerModule::AreTasksDispatched

Plugins/FastBuildController/Source/Public/FastBuildControllerModule.h, строка 80 · function

```
bool FFastBuildControllerModule::AreTasksDispatched() const
```

AST · строки 80–84

```
82 Объявляет — FScopeLock Lock(TasksCS.Get());
83 Возвращает DispatchedTasks.Num() > 0
```

<a id="sym-405234"></a>

## FFastBuildControllerModule::AreTasksDispatchedOrPending

Plugins/FastBuildController/Source/Public/FastBuildControllerModule.h, строка 86 · function

```
bool FFastBuildControllerModule::AreTasksDispatchedOrPending() const
```

AST · строки 86–90

```
88 Объявляет — FScopeLock Lock(TasksCS.Get());
89 Возвращает DispatchedTasks.Num() > 0 || !PendingTasks.IsEmpty()
```

<a id="sym-405235"></a>

## FFastBuildControllerModule::GetPendingTasksAmount

Plugins/FastBuildController/Source/Public/FastBuildControllerModule.h, строка 92 · function

```
int32 FFastBuildControllerModule::GetPendingTasksAmount() const
```

Возвращает результат PendingTasksCounter.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–92

```
92 Возвращает PendingTasksCounter.GetValue()
```

<a id="sym-405236"></a>

## FFastBuildControllerModule::GetRootWorkingDirectory

Plugins/FastBuildController/Source/Public/FastBuildControllerModule.h, строка 94 · function

```
FString FFastBuildControllerModule::GetRootWorkingDirectory() const
```

AST · строки 94–94

```
94 Возвращает RootWorkingDirectory
```

<a id="sym-405237"></a>

## FFastBuildControllerModule::GetWorkingDirectory

Plugins/FastBuildController/Source/Public/FastBuildControllerModule.h, строка 96 · function

```
FString FFastBuildControllerModule::GetWorkingDirectory() const
```

AST · строки 96–96

```
96 Возвращает WorkingDirectory
```

<a id="sym-405238"></a>

## FFastBuildControllerModule::GetIntermediateShadersDirectory

Plugins/FastBuildController/Source/Public/FastBuildControllerModule.h, строка 98 · function

```
FString FFastBuildControllerModule::GetIntermediateShadersDirectory() const
```

AST · строки 98–98

```
98 Возвращает IntermediateShadersDirectory
```

<a id="sym-405239"></a>

## FFastBuildControllerModule::GetDispatchedTasks

Plugins/FastBuildController/Source/Public/FastBuildControllerModule.h, строка 100 · function

```
const TMap<uint32,FDistributedBuildTask * > & FFastBuildControllerModule::GetDispatchedTasks() const
```

Границы Ctags · строки 100–103

```
102 Возвращает DispatchedTasks
```

<a id="sym-405240"></a>

## FFastBuildControllerModule::GetTasksCS

Plugins/FastBuildController/Source/Public/FastBuildControllerModule.h, строка 105 · function

```
FCriticalSection * FFastBuildControllerModule::GetTasksCS() const
```

Возвращает результат TasksCS.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает TasksCS.Get()
```

<a id="sym-405241"></a>

## FFastBuildJobProcessor::FFastBuildJobProcessor

Plugins/FastBuildController/Source/Public/FastBuildJobProcessor.h, строка 30 · prototype

```
FFastBuildJobProcessor::FFastBuildJobProcessor(FFastBuildControllerModule & InControllerModule)
```

[Разбор связанной реализации](symbols-0406.md#sym-405197)

<a id="sym-405242"></a>

## FFastBuildJobProcessor::~FFastBuildJobProcessor

Plugins/FastBuildController/Source/Public/FastBuildJobProcessor.h, строка 31 · prototype

```
FFastBuildJobProcessor::~FFastBuildJobProcessor()
```

[Разбор связанной реализации](symbols-0406.md#sym-405198)

<a id="sym-405243"></a>

## FFastBuildJobProcessor::Run

Plugins/FastBuildController/Source/Public/FastBuildJobProcessor.h, строка 34 · prototype

```
uint32 FFastBuildJobProcessor::Run()
```

[Разбор связанной реализации](symbols-0406.md#sym-405199)

Комментарий исходника

```
Main loop
```

<a id="sym-405244"></a>

## FFastBuildJobProcessor::Stop

Plugins/FastBuildController/Source/Public/FastBuildJobProcessor.h, строка 37 · function

```
void FFastBuildJobProcessor::Stop()
```

Выполняет присваивание bForceStop из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–37

```
37 Записывает в bForceStop значение true
```

<a id="sym-405245"></a>

## FFastBuildJobProcessor::StartThread

Plugins/FastBuildController/Source/Public/FastBuildJobProcessor.h, строка 40 · prototype

```
void FFastBuildJobProcessor::StartThread()
```

[Разбор связанной реализации](symbols-0406.md#sym-405200)

Комментарий исходника

```
Creates the threads and starts the main loop
```

<a id="sym-405246"></a>

## FFastBuildJobProcessor::IsWorkDone

Plugins/FastBuildController/Source/Public/FastBuildJobProcessor.h, строка 43 · function

```
bool FFastBuildJobProcessor::IsWorkDone() const
```

AST · строки 43–43

```
43 Возвращает bIsWorkDone
```

<a id="sym-405247"></a>

## FFastBuildJobProcessor::WriteScriptFileToDisk

Plugins/FastBuildController/Source/Public/FastBuildJobProcessor.h, строка 65 · prototype

```
void FFastBuildJobProcessor::WriteScriptFileToDisk(const TArray<FDistributedBuildTask * > & PendingTasks,const FString & ScriptFilename,const FString & WorkerName) const
```

[Разбор связанной реализации](symbols-0406.md#sym-405202)

<a id="sym-405248"></a>

## FFastBuildJobProcessor::SubmitPendingJobs

Plugins/FastBuildController/Source/Public/FastBuildJobProcessor.h, строка 68 · prototype

```
void FFastBuildJobProcessor::SubmitPendingJobs()
```

[Разбор связанной реализации](symbols-0406.md#sym-405203)

Комментарий исходника

```
Takes all tasks from the queue and creates a FastBuild Script to the kick off the pending jobs
```

<a id="sym-405249"></a>

## FFastBuildJobProcessor::GatherBuildResults

Plugins/FastBuildController/Source/Public/FastBuildJobProcessor.h, строка 71 · prototype

```
void FFastBuildJobProcessor::GatherBuildResults() const
```

[Разбор связанной реализации](symbols-0406.md#sym-405204)

Комментарий исходника

```
Checks the file system to find any results form the submitted jobs
```

<a id="sym-405250"></a>

## FFastBuildJobProcessor::MonitorFastBuildProcess

Plugins/FastBuildController/Source/Public/FastBuildJobProcessor.h, строка 74 · prototype

```
void FFastBuildJobProcessor::MonitorFastBuildProcess()
```

[Разбор связанной реализации](symbols-0406.md#sym-405201)

Комментарий исходника

```
Checks if the FastBuild process is still running properly and handles bad situations
```

<a id="sym-405251"></a>

## FDependencyEnumerator::FDependencyEnumerator

Plugins/FastBuildController/Source/Public/FastBuildUtilities.h, строка 14 · function

```
FDependencyEnumerator::FDependencyEnumerator(FArchive & InScriptFile,const TCHAR * InPrefix,const TCHAR * InExtension)
```

AST · строки 14–20

```
15 Инициализирует — : ScriptFile(InScriptFile) , Prefix(InPrefix) , Extension(InExtension)
19 Пустое тело функции.
```

<a id="sym-405252"></a>

## FDependencyEnumerator::Visit

Plugins/FastBuildController/Source/Public/FastBuildUtilities.h, строка 22 · function

```
bool FDependencyEnumerator::Visit(const TCHAR * FilenameChar,bool bIsDirectory)
```

AST с фрагментами · строки 22–36

```
24 Если (!bIsDirectory)
26   Объявляет — const FString Filename = FString(FilenameChar);
28   Если ((!Prefix || Filename.Contains(Prefix)) && (!Extension || Filename.EndsWith(Extension)))
30     Объявляет — const FString ExtraFile = TEXT("\t\t'") + IFileManager::Get().ConvertToAbsolutePathForExternalAppForWrite(*Filename) + TEXT("'," LINE_TERMINATOR_ANSI);
31     Вызывает ScriptFile.Serialize((void*)StringCast<ANSICHAR>(*ExtraFile, ExtraFile.Len()).Get(), sizeof(ANSICHAR) * ExtraFile.Len())
35 Возвращает true
```

<a id="sym-405253"></a>

## FDependencyUniqueArrayEnumerator::FDependencyUniqueArrayEnumerator

Plugins/FastBuildController/Source/Public/FastBuildUtilities.h, строка 46 · function

```
FDependencyUniqueArrayEnumerator::FDependencyUniqueArrayEnumerator(TArray<FString> & InFullUniqueDependenciesArray,const TCHAR * InPrefix,const TCHAR * InExtension)
```

AST · строки 46–51

```
47 Инициализирует — : FullUniqueDependenciesArray(InFullUniqueDependenciesArray) , Prefix(InPrefix) , Extension(InExtension)
50 Пустое тело функции.
```

<a id="sym-405254"></a>

## FDependencyUniqueArrayEnumerator::Visit

Plugins/FastBuildController/Source/Public/FastBuildUtilities.h, строка 53 · function

```
bool FDependencyUniqueArrayEnumerator::Visit(const TCHAR * FilenameChar,bool bIsDirectory)
```

AST · строки 53–66

```
55 Если (!bIsDirectory)
57   Объявляет — const FString Filename = FString(FilenameChar);
59   Если ((!Prefix || Filename.Contains(Prefix)) && (!Extension || Filename.EndsWith(Extension)))
61     Вызывает FullUniqueDependenciesArray.AddUnique(*IFileManager::Get().ConvertToAbsolutePathForExternalAppForWrite(*Filename))
65 Возвращает true
```

<a id="sym-405255"></a>

## FastBuildUtilities::FASTBuildWriteScriptFileHeader

Plugins/FastBuildController/Source/Public/FastBuildUtilities.h, строка 77 · prototype

```
void FastBuildUtilities::FASTBuildWriteScriptFileHeader(const TArray<FDistributedBuildTask * > & InCompilationTasks,FArchive & ScriptFile,const FString & WorkerName)
```

[Разбор связанной реализации](symbols-0406.md#sym-405209)

<a id="sym-405256"></a>

## FastBuildUtilities::CreateFileHelper

Plugins/FastBuildController/Source/Public/FastBuildUtilities.h, строка 78 · prototype

```
FArchive * FastBuildUtilities::CreateFileHelper(const FString & InFileName)
```

[Разбор связанной реализации](symbols-0406.md#sym-405210)

<a id="sym-405257"></a>

## FastBuildUtilities::GetFastBuildExecutablePath

Plugins/FastBuildController/Source/Public/FastBuildUtilities.h, строка 80 · prototype

```
FString FastBuildUtilities::GetFastBuildExecutablePath()
```

[Разбор связанной реализации](symbols-0406.md#sym-405211)

<a id="sym-405258"></a>

## FastBuildUtilities::GetFastBuildCache

Plugins/FastBuildController/Source/Public/FastBuildUtilities.h, строка 81 · prototype

```
FString FastBuildUtilities::GetFastBuildCache()
```

[Разбор связанной реализации](symbols-0406.md#sym-405212)

<a id="sym-405259"></a>

## FastBuildUtilities::WriteShaderWorkerDependenciesToFile

Plugins/FastBuildController/Source/Public/FastBuildUtilities.h, строка 84 · prototype

```
void FastBuildUtilities::WriteShaderWorkerDependenciesToFile(FArchive & ScriptFile)
```

[Разбор связанной реализации](symbols-0406.md#sym-405205)

<a id="sym-405260"></a>

## FastBuildUtilities::ReplaceEnvironmentVariablesInPath

Plugins/FastBuildController/Source/Public/FastBuildUtilities.h, строка 85 · prototype

```
FString FastBuildUtilities::ReplaceEnvironmentVariablesInPath(const FString & ExtraFilePartialPath)
```

[Разбор связанной реализации](symbols-0406.md#sym-405206)

<a id="sym-405261"></a>

## FastBuildUtilities::WriteDependenciesToFileUsingWildcardPath

Plugins/FastBuildController/Source/Public/FastBuildUtilities.h, строка 86 · prototype

```
void FastBuildUtilities::WriteDependenciesToFileUsingWildcardPath(FArchive & ScriptFile,FString ParsedPath)
```

[Разбор связанной реализации](symbols-0406.md#sym-405207)

<a id="sym-405262"></a>

## FastBuildUtilities::WritePlatformCompilerDependenciesToFile

Plugins/FastBuildController/Source/Public/FastBuildUtilities.h, строка 87 · prototype

```
void FastBuildUtilities::WritePlatformCompilerDependenciesToFile(FArchive & ScriptFile)
```

[Разбор связанной реализации](symbols-0406.md#sym-405208)

<a id="sym-405263"></a>

## FGameInputWindowsInputDevice::FGameInputWindowsInputDevice

Plugins/GameInputWindows/Source/GameInputWindows/Private/GameInputWindowsDevice.cpp, строка 14 · function

```
FGameInputWindowsInputDevice::FGameInputWindowsInputDevice(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler,IGameInput * InGameInput)
```

AST · строки 14–20

```
15 Инициализирует — : IGameInputDeviceInterface(InMessageHandler, InGameInput)
17 Ветка препроцессора — #if WITH_EDITOR
18   Вызывает SetupEditorSettingListener()
```

<a id="sym-405264"></a>

## FGameInputWindowsInputDevice::~FGameInputWindowsInputDevice

Plugins/GameInputWindows/Source/GameInputWindows/Private/GameInputWindowsDevice.cpp, строка 22 · function

```
FGameInputWindowsInputDevice::~FGameInputWindowsInputDevice()
```

AST · строки 22–27

```
24 Ветка препроцессора — #if WITH_EDITOR
25   Вызывает CleanupEditorSettingListener()
```

<a id="sym-405265"></a>

## FGameInputWindowsInputDevice::SetGameInputAndReinitialize

Plugins/GameInputWindows/Source/GameInputWindows/Private/GameInputWindowsDevice.cpp, строка 29 · function

```
void FGameInputWindowsInputDevice::SetGameInputAndReinitialize(IGameInput * InGameInput)
```

AST · строки 29–33

```
31 Записывает в GameInput значение InGameInput
32 Вызывает Initialize()
```

<a id="sym-405266"></a>

## FGameInputWindowsInputDevice::GetCurrentGameInputKindSupport

Plugins/GameInputWindows/Source/GameInputWindows/Private/GameInputWindowsDevice.cpp, строка 35 · function

```
GameInputKind FGameInputWindowsInputDevice::GetCurrentGameInputKindSupport() const
```

AST · строки 35–65

```
37 Объявляет — GameInputKind RegisterInputKindMask = IGameInputDeviceInterface::GetCurrentGameInputKindSupport();
43 Ветка препроцессора — #if !UE_BUILD_SHIPPING
44   Объявляет — static bool bLogOnce = false;
45   Если (!bLogOnce)
47     Если ((RegisterInputKindMask & GameInputKindKeyboard) != 0)
49       Вызывает UE_LOGF(LogGameInput, Log, "[FGameInputWindowsInputDevice::GetCurrentGameInputKindSupport] Keyboard support was requested, but is not currently supported via the GameInput plugin on Windows.")
52     Если ((RegisterInputKindMask & GameInputKindMouse) != 0)
54       Вызывает UE_LOGF(LogGameInput, Log, "[FGameInputWindowsInputDevice::GetCurrentGameInputKindSupport] Mouse support was requested, but is not currently supported via the GameInput plugin on Windows.")
56     Записывает в bLogOnce значение true
61 Обновляет RegisterInputKindMask операцией &= с ~GameInputKindKeyboard
62 Обновляет RegisterInputKindMask операцией &= с ~GameInputKindMouse
64 Возвращает RegisterInputKindMask
```

<a id="sym-405267"></a>

## FGameInputWindowsInputDevice::HandleDeviceDisconnected

Plugins/GameInputWindows/Source/GameInputWindows/Private/GameInputWindowsDevice.cpp, строка 67 · function

```
void FGameInputWindowsInputDevice::HandleDeviceDisconnected(IGameInputDevice * Device,uint64 Timestamp)
```

AST · строки 67–104

```
69 Если (Device)
71   Если (FGameInputDeviceContainer* Data = GetDeviceData(Device))
74     Вызывает Data->ClearInputState(GameInput)
77     Вызывает Data->SetGameInputDevice(nullptr)
78     Вызывает UE_LOGF(LogGameInput, Log, "Game Input Device '%ls' Disconnected Successfully at Input Device ID '%d'", *UE::GameInput::LexToString(Device), Data->GetDeviceId().GetId())
81     Объявляет — const FPlatformUserId NewUserToAssign = IPlatformInputDeviceMapper::Get().GetUserForUnpairedInputDevices();
82     Объявляет — const FInputDeviceId DeviceId = Data->GetDeviceId();
84     Если (DeviceId.IsValid())
86       Объявляет — const bool bSuccess = IPlatformInputDeviceMapper::Get().Internal_MapInputDeviceToUser(DeviceId, NewUserToAssign, EInputDeviceConnectionState::Disconnected);
87       Если (bSuccess)
89         Вызывает Data->SetPlatformUserId(NewUserToAssign)
93   Иначе
95     Вызывает UE_LOGF(LogGameInput, Error, "Game Input failed to disconnect a device. The Device '%ls' did not have an associated FGameInputWindowsInputDevice!", *UE::GameInput::LexToString(Device))
98 Иначе
100   Вызывает UE_LOGF(LogGameInput, Warning, "Game Input failed to disconnect a device. The Device was null! %ls", *UE::GameInput::LexToString(Device))
103 Вызывает EnumerateCurrentlyConnectedDeviceTypes()
```

<a id="sym-405268"></a>

## FGameInputWindowsInputDevice::HandleDeviceConnected

Plugins/GameInputWindows/Source/GameInputWindows/Private/GameInputWindowsDevice.cpp, строка 106 · function

```
void FGameInputWindowsInputDevice::HandleDeviceConnected(IGameInputDevice * Device,uint64 Timestamp)
```

AST с фрагментами · строки 106–160

```
109 Объявляет — const GameInputDeviceInfo* Info = UE::GameInput::GetDeviceInfo(Device);
110 Вызывает UE_LOGF(LogGameInput, Log, "Game Input Device Connected: %ls  of kind: %ls", *UE::GameInput::LexToString(Device), *UE::GameInput::LexToString(Info->supportedInput))
112 Объявляет — FGameInputDeviceContainer* Data = GetOrCreateDeviceData(Device);
113 Вызывает check(Data)
116 Объявляет — const FInputDeviceId DeviceId = Data->GetDeviceId();
121 Если (DeviceId.IsValid())
123   Объявляет — IPlatformInputDeviceMapper& DeviceMapper = IPlatformInputDeviceMapper::Get();
125   Объявляет — const FPlatformUserId UserToAssign = DeviceMapper.GetPlatformUserForNewlyConnectedDevice();
127   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FInputDeviceScope InputScope( nullptr, UE::GameInput::GetDeviceScopeClassName(), DeviceMapper.GetUserIndexForPlatformUser(UserToAssign), FString(UE::GameInput::GetHardwareDeviceIdentifierName(Device)));
133   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS { FInputDeviceDescriptor Desc; Desc.HardwareDeviceHandle = DeviceId; Desc.InputDeviceName = UE::GameInput::GetDeviceScopeClassName(); Desc.HardwareDeviceIdentifier = FName(UE::GameInput::GetHardwareDeviceIdentifierName(Device)); FInputDeviceRegistry::RegisterDevice(Desc)
142 Объявляет — const bool bSuccess = DeviceMapper.Internal_MapInputDeviceToUser(DeviceId, UserToAssign, EInputDeviceConnectionState::Connected);
143 Если (ensure(bSuccess))
145   Вызывает Data->SetPlatformUserId(UserToAssign)
148 Вызывает UE_LOGF(LogGameInput, Log, "Using PlatformUserId %d and InputDeviceId %d for device %ls", UserToAssign.GetInternalId(), DeviceId.GetId(), *UE::GameInput::LexToString(Device))
```

<a id="sym-405269"></a>

## FGameInputWindowsInputDevice::CreateDeviceData

Plugins/GameInputWindows/Source/GameInputWindows/Private/GameInputWindowsDevice.cpp, строка 162 · function

```
FGameInputDeviceContainer * FGameInputWindowsInputDevice::CreateDeviceData(IGameInputDevice * InDevice)
```

AST · строки 162–182

```
164 Объявляет — TSharedPtr<FGameInputDeviceContainer> Container = MakeShared<FGameInputDeviceContainer>(MessageHandler, InDevice, GetCurrentGameInputKindSupport());
165 Вызывает Container->InitalizeDeviceProcessors()
171 Объявляет — const FInputDeviceId AssignedInputDeviceId = Container->GetNumberOfProcessors() > 0 ? IPlatformInputDeviceMapper::Get().AllocateNewInputDeviceId() : INPUTDEVICEID_NONE;
177 Вызывает Container->SetInputDeviceId(AssignedInputDeviceId)
179 Вызывает DeviceData.Emplace(Container)
181 Возвращает Container.Get()
```

<a id="sym-405270"></a>

## FGameInputWindowsInputDevice::SetupEditorSettingListener

Plugins/GameInputWindows/Source/GameInputWindows/Private/GameInputWindowsDevice.cpp, строка 186 · function

```
void FGameInputWindowsInputDevice::SetupEditorSettingListener()
```

AST · строки 186–195

```
188 Объявляет — UGameInputDeveloperSettings* Settings = GetMutableDefault<UGameInputDeveloperSettings>();
189 Если (!Settings)
191   Завершает вызов без значения
194 Записывает в EditorSettingChangedDelegate значение Settings->OnInputSettingChanged.AddRaw(this, &FGameInputWindowsInputDevice::HandleEditorSettingChanged)
```

<a id="sym-405271"></a>

## FGameInputWindowsInputDevice::CleanupEditorSettingListener

Plugins/GameInputWindows/Source/GameInputWindows/Private/GameInputWindowsDevice.cpp, строка 197 · function

```
void FGameInputWindowsInputDevice::CleanupEditorSettingListener()
```

AST · строки 197–211

```
199 Если (!EditorSettingChangedDelegate.IsValid())
201   Завершает вызов без значения
204 Объявляет — UGameInputDeveloperSettings* Settings = GetMutableDefault<UGameInputDeveloperSettings>();
205 Если (!Settings)
207   Завершает вызов без значения
210 Вызывает Settings->OnInputSettingChanged.Remove(EditorSettingChangedDelegate)
```

<a id="sym-405272"></a>

## FGameInputWindowsInputDevice::HandleEditorSettingChanged

Plugins/GameInputWindows/Source/GameInputWindows/Private/GameInputWindowsDevice.cpp, строка 213 · function

```
void FGameInputWindowsInputDevice::HandleEditorSettingChanged()
```

AST · строки 213–241

```
215 Перебор — for (TSharedPtr<FGameInputDeviceContainer> Device : DeviceData)
217   Объявляет — GameInputKind SupportedKind = GetCurrentGameInputKindSupport();
222   Объявляет — IGameInputDevice* GameInputDevice = Device->GetGameInputDevice();
223   Если (!IsSupportedDevice(GameInputDevice))
225     Вызывает UE_LOGF(LogGameInput, Log, "'%ls' is not supported (the settings have changed) and input will no longer be processed for it.", *UE::GameInput::LexToString(GameInputDevice))
226     Записывает в SupportedKind значение GameInputKind::GameInputKindUnknown
230   Вызывает Device->RecreateDeviceProcessors(SupportedKind)
236   Если (!Device->GetDeviceId().IsValid() && Device->GetNumberOfProcessors() > 0)
238     Вызывает Device->SetInputDeviceId(IPlatformInputDeviceMapper::Get().AllocateNewInputDeviceId())
```

<a id="sym-405273"></a>

## FGameInputWindowsInputDevice::FGameInputWindowsInputDevice

Plugins/GameInputWindows/Source/GameInputWindows/Private/GameInputWindowsDevice.h, строка 12 · prototype

```
FGameInputWindowsInputDevice::FGameInputWindowsInputDevice(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler,struct IGameInput * InGameInput)
```

[Разбор связанной реализации](symbols-0406.md#sym-405263)

<a id="sym-405274"></a>

## FGameInputWindowsInputDevice::SetGameInputAndReinitialize

Plugins/GameInputWindows/Source/GameInputWindows/Private/GameInputWindowsDevice.h, строка 15 · prototype

```
void FGameInputWindowsInputDevice::SetGameInputAndReinitialize(IGameInput * InGameInput)
```

[Разбор связанной реализации](symbols-0406.md#sym-405265)

<a id="sym-405275"></a>

## FGameInputWindowsInputDevice::GetCurrentGameInputKindSupport

Plugins/GameInputWindows/Source/GameInputWindows/Private/GameInputWindowsDevice.h, строка 20 · prototype

```
GameInputKind FGameInputWindowsInputDevice::GetCurrentGameInputKindSupport() const
```

[Разбор связанной реализации](symbols-0406.md#sym-405266)

Комментарий исходника

```
~Begin IGameInputDeviceInterface interface
```

<a id="sym-405276"></a>

## FGameInputWindowsInputDevice::HandleDeviceDisconnected

Plugins/GameInputWindows/Source/GameInputWindows/Private/GameInputWindowsDevice.h, строка 21 · prototype

```
void FGameInputWindowsInputDevice::HandleDeviceDisconnected(IGameInputDevice * Device,uint64 Timestamp)
```

[Разбор связанной реализации](symbols-0406.md#sym-405267)

<a id="sym-405277"></a>

## FGameInputWindowsInputDevice::HandleDeviceConnected

Plugins/GameInputWindows/Source/GameInputWindows/Private/GameInputWindowsDevice.h, строка 22 · prototype

```
void FGameInputWindowsInputDevice::HandleDeviceConnected(IGameInputDevice * Device,uint64 Timestamp)
```

[Разбор связанной реализации](symbols-0406.md#sym-405268)

<a id="sym-405278"></a>

## FGameInputWindowsInputDevice::CreateDeviceData

Plugins/GameInputWindows/Source/GameInputWindows/Private/GameInputWindowsDevice.h, строка 23 · prototype

```
FGameInputDeviceContainer * FGameInputWindowsInputDevice::CreateDeviceData(IGameInputDevice * InDevice)
```

[Разбор связанной реализации](symbols-0406.md#sym-405269)

<a id="sym-405279"></a>

## FGameInputWindowsInputDevice::SetupEditorSettingListener

Plugins/GameInputWindows/Source/GameInputWindows/Private/GameInputWindowsDevice.h, строка 28 · prototype

```
void FGameInputWindowsInputDevice::SetupEditorSettingListener()
```

[Разбор связанной реализации](symbols-0406.md#sym-405270)

<a id="sym-405280"></a>

## FGameInputWindowsInputDevice::CleanupEditorSettingListener

Plugins/GameInputWindows/Source/GameInputWindows/Private/GameInputWindowsDevice.h, строка 29 · prototype

```
void FGameInputWindowsInputDevice::CleanupEditorSettingListener()
```

[Разбор связанной реализации](symbols-0406.md#sym-405271)

<a id="sym-405281"></a>

## FGameInputWindowsInputDevice::HandleEditorSettingChanged

Plugins/GameInputWindows/Source/GameInputWindows/Private/GameInputWindowsDevice.h, строка 30 · prototype

```
void FGameInputWindowsInputDevice::HandleEditorSettingChanged()
```

[Разбор связанной реализации](symbols-0406.md#sym-405272)

<a id="sym-405282"></a>

## FGameInputWindowsModule::Get

Plugins/GameInputWindows/Source/GameInputWindows/Private/GameInputWindowsModule.cpp, строка 19 · function

```
FGameInputWindowsModule & FGameInputWindowsModule::Get()
```

Границы Ctags · строки 19–22

```
21 Возвращает FModuleManager::LoadModuleChecked<FGameInputWindowsModule>(UE::GameInput::GameInputWindowsFeatureName)
```

<a id="sym-405283"></a>

## FGameInputWindowsModule::IsAvailable

Plugins/GameInputWindows/Source/GameInputWindows/Private/GameInputWindowsModule.cpp, строка 24 · function

```
bool FGameInputWindowsModule::IsAvailable()
```

AST · строки 24–27

```
26 Возвращает FModuleManager::Get().IsModuleLoaded(UE::GameInput::GameInputWindowsFeatureName)
```

<a id="sym-405284"></a>

## FGameInputWindowsModule::CreateInputDevice

Plugins/GameInputWindows/Source/GameInputWindows/Private/GameInputWindowsModule.cpp, строка 29 · function

```
TSharedPtr<IInputDevice> FGameInputWindowsModule::CreateInputDevice(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

AST · строки 29–58

```
31 Ветка препроцессора — #if GAME_INPUT_SUPPORT
33   Объявляет — FGameInputBaseModule& BaseModule = FGameInputBaseModule::Get();
34   Объявляет — IGameInput* BaseGameInputPtr = FGameInputBaseModule::GetGameInput();
35   Объявляет — TSharedPtr<FGameInputWindowsInputDevice> DevicePtr = MakeShared<FGameInputWindowsInputDevice>(InMessageHandler, BaseGameInputPtr);
37   Если (BaseGameInputPtr)
39     Вызывает DevicePtr->Initialize()
41   Иначе
43     Объявляет — TWeakPtr<FGameInputWindowsInputDevice> WeakDevicePtr = DevicePtr;
44     Вызывает BaseModule.OnGameInputCreation.AddLambda([WeakDevicePtr](IGameInput* GameInputPtr) { if (TSharedPtr<FGameInputWindowsInputDevice> PinnedDevice = WeakDevicePtr.Pin()) { PinnedDevice->SetGameInputAndReinitialize(GameInputPtr); } })
52   Возвращает DevicePtr
54   Ветка препроцессора — #else
55     Вызывает UE_LOGF(LogGameInput, Error, "[FGameInputWindowsModule] Failed to create a GameInput device! GAME_INPUT_SUPPORT is false! See GameInputBase.build.cs and the build log for more info.")
56     Возвращает nullptr
```

<a id="sym-405285"></a>

## FGameInputWindowsModule::CreateInputDevice::__anonf6a97a540102

Plugins/GameInputWindows/Source/GameInputWindows/Private/GameInputWindowsModule.cpp, строка 45 · function

```
FGameInputWindowsModule::CreateInputDevice::__anonf6a97a540102(IGameInput* GameInputPtr)
```

Лямбда AST · строки 45–50

```
44 Захват лямбды — [WeakDevicePtr]
46 Если (TSharedPtr<FGameInputWindowsInputDevice> PinnedDevice = WeakDevicePtr.Pin())
48   Вызывает PinnedDevice->SetGameInputAndReinitialize(GameInputPtr)
```

<a id="sym-405286"></a>

## FGameInputWindowsModule::GetPreferredDeviceAPIString

Plugins/GameInputWindows/Source/GameInputWindows/Private/GameInputWindowsModule.cpp, строка 60 · function

```
const TCHAR * FGameInputWindowsModule::GetPreferredDeviceAPIString() const
```

AST · строки 60–64

```
62 Объявляет — static const TCHAR* APIName = TEXT("GameInput");
63 Возвращает APIName
```

<a id="sym-405287"></a>

## FGameInputWindowsModule::Get

Plugins/GameInputWindows/Source/GameInputWindows/Private/GameInputWindowsModule.h, строка 13 · prototype

```
FGameInputWindowsModule & FGameInputWindowsModule::Get()
```

[Разбор связанной реализации](symbols-0406.md#sym-405282)

<a id="sym-405288"></a>

## FGameInputWindowsModule::IsAvailable

Plugins/GameInputWindows/Source/GameInputWindows/Private/GameInputWindowsModule.h, строка 16 · prototype

```
bool FGameInputWindowsModule::IsAvailable()
```

[Разбор связанной реализации](symbols-0406.md#sym-405283)

Комментарий исходника

```
Returns true if this module is loaded (aka available) by the FModuleManager
```

<a id="sym-405289"></a>

## FGameInputWindowsModule::CreateInputDevice

Plugins/GameInputWindows/Source/GameInputWindows/Private/GameInputWindowsModule.h, строка 19 · prototype

```
TSharedPtr<IInputDevice> FGameInputWindowsModule::CreateInputDevice(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

[Разбор связанной реализации](symbols-0406.md#sym-405284)

Комментарий исходника

```
~ Begin IInputDeviceModule interface
```

<a id="sym-405290"></a>

## FGameInputWindowsModule::GetPreferredDeviceAPIString

Plugins/GameInputWindows/Source/GameInputWindows/Private/GameInputWindowsModule.h, строка 20 · prototype

```
const TCHAR * FGameInputWindowsModule::GetPreferredDeviceAPIString() const
```

[Разбор связанной реализации](symbols-0406.md#sym-405286)

<a id="sym-405291"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Importers/AlembicHairImporter/Source/AlembicHairTranslator/Private/AlembicHairTranslator.cpp, строка 29 · prototype

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END DEFINE_LOG_CATEGORY_STATIC(LogAlembicHairImporter,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-405292"></a>

## AlembicHairTranslatorUtils::IsAttributeValid

Plugins/Importers/AlembicHairImporter/Source/AlembicHairTranslator/Private/AlembicHairTranslator.cpp, строка 41 · function

```
bool AlembicHairTranslatorUtils::IsAttributeValid(const FString & AttributeName)
```

AST · строки 41–45

```
44 Возвращает AttributeName.StartsWith(TEXT("groom_"))
```

<a id="sym-405293"></a>

## AlembicHairTranslatorUtils::SetGroomAttributes

Plugins/Importers/AlembicHairImporter/Source/AlembicHairTranslator/Private/AlembicHairTranslator.cpp, строка 49 · function

```
void AlembicHairTranslatorUtils::SetGroomAttributes(FHairDescription & HairDescription,const Alembic::AbcGeom::ICompoundProperty & Parameters,const std::string & PropName)
```

AST · строки 49–56

```
51 Объявляет — FName AttributeName(ANSI_TO_TCHAR(PropName.c_str()));
53 Объявляет — AbcParamType Param(Parameters, PropName);
54 Объявляет — AttributeType ParamValue = Param.getValue();
55 Вызывает SetGroomAttribute(HairDescription, FGroomID(0), AttributeName, ParamValue)
```

<a id="sym-405294"></a>

## AlembicHairTranslatorUtils::SetGroomAttributes

Plugins/Importers/AlembicHairImporter/Source/AlembicHairTranslator/Private/AlembicHairTranslator.cpp, строка 59 · function

```
void AlembicHairTranslatorUtils::SetGroomAttributes(FHairDescription & HairDescription,const Alembic::AbcGeom::ICompoundProperty & Parameters,const std::string & PropName)
```

AST · строки 59–66

```
61 Объявляет — FName AttributeName(ANSI_TO_TCHAR(PropName.c_str()));
63 Объявляет — Alembic::Abc::IStringProperty Param(Parameters, PropName);
64 Объявляет — FName ParamValue = FName(Param.getValue().c_str());
65 Вызывает SetGroomAttribute(HairDescription, FGroomID(0), AttributeName, ParamValue)
```

<a id="sym-405295"></a>

## AlembicHairTranslatorUtils::SetGroomAttributes

Plugins/Importers/AlembicHairImporter/Source/AlembicHairTranslator/Private/AlembicHairTranslator.cpp, строка 70 · function

```
void AlembicHairTranslatorUtils::SetGroomAttributes(FHairDescription & HairDescription,const Alembic::AbcGeom::ICompoundProperty & Parameters,const std::string & PropName)
```

AST · строки 70–81

```
72 Объявляет — FName AttributeName(ANSI_TO_TCHAR(PropName.c_str()));
74 Объявляет — AbcParamType Param(Parameters, PropName);
75 Объявляет — AbcArraySampleType ParamValues = Param.getExpandedValue().getVals();
76 Если (ParamValues->size() == 1)
78   Объявляет — AttributeType ParamValue = (*ParamValues)[0];
79   Вызывает SetGroomAttribute(HairDescription, FGroomID(0), AttributeName, ParamValue)
```

<a id="sym-405296"></a>

## AlembicHairTranslatorUtils::SetGroomAttributes

Plugins/Importers/AlembicHairImporter/Source/AlembicHairTranslator/Private/AlembicHairTranslator.cpp, строка 84 · function

```
void AlembicHairTranslatorUtils::SetGroomAttributes(FHairDescription & HairDescription,const Alembic::AbcGeom::ICompoundProperty & Parameters,const std::string & PropName)
```

AST · строки 84–95

```
86 Объявляет — FName AttributeName(ANSI_TO_TCHAR(PropName.c_str()));
88 Объявляет — Alembic::AbcGeom::IStringGeomParam Param(Parameters, PropName);
89 Объявляет — Alembic::Abc::StringArraySamplePtr ParamValues = Param.getExpandedValue().getVals();
90 Если (ParamValues->size() == 1)
92   Объявляет — FName ParamValue = FName((*ParamValues)[0].c_str());
93   Вызывает SetGroomAttribute(HairDescription, FGroomID(0), AttributeName, ParamValue)
```

<a id="sym-405297"></a>

## AlembicHairTranslatorUtils::SetGroomAttributes

Plugins/Importers/AlembicHairImporter/Source/AlembicHairTranslator/Private/AlembicHairTranslator.cpp, строка 98 · function

```
void AlembicHairTranslatorUtils::SetGroomAttributes(FHairDescription & HairDescription,const Alembic::AbcGeom::ICompoundProperty & Parameters,const std::string & PropName,uint8 Extent)
```

AST · строки 98–113

```
100 Объявляет — FName AttributeName(ANSI_TO_TCHAR(PropName.c_str()));
102 Объявляет — AbcParamType Param(Parameters, PropName);
103 Объявляет — AbcArraySampleType ParamValues = Param.getExpandedValue().getVals();
104 Если (ParamValues->size() == 1)
106   Объявляет — AttributeType ParamValue = {};
107   Цикл — for (int32 Index = 0; Index < Extent; ++Index)
109     Записывает в ParamValue[Index] значение (*ParamValues)[0][Index]
111   Вызывает SetGroomAttribute(HairDescription, FGroomID(0), AttributeName, ParamValue)
```

<a id="sym-405298"></a>

## AlembicHairTranslatorUtils::SetGroomAttribute

Plugins/Importers/AlembicHairImporter/Source/AlembicHairTranslator/Private/AlembicHairTranslator.cpp, строка 116 · function

```
void AlembicHairTranslatorUtils::SetGroomAttribute(FHairDescription & HairDescription,FName AttributeName,AttributeType AttributeValue)
```

AST · строки 116–119

```
118 Вызывает SetGroomAttribute(HairDescription, FGroomID(0), AttributeName, AttributeValue)
```

<a id="sym-405299"></a>

## AlembicHairTranslatorUtils::SetGroomAttributes

Plugins/Importers/AlembicHairImporter/Source/AlembicHairTranslator/Private/AlembicHairTranslator.cpp, строка 121 · function

```
void AlembicHairTranslatorUtils::SetGroomAttributes(FHairDescription & HairDescription,const Alembic::AbcGeom::ICompoundProperty & Parameters)
```

AST · строки 121–213

```
123 Цикл — for (int Index = 0; Index < Parameters.getNumProperties(); ++Index)
125   Объявляет — Alembic::Abc::PropertyHeader PropertyHeader = Parameters.getPropertyHeader(Index);
126   Объявляет — std::string PropName = PropertyHeader.getName();
128   Если (!IsAttributeValid(ANSI_TO_TCHAR(PropName.c_str())))
130     Переходит к следующей итерации — continue;
133   Объявляет — Alembic::Abc::PropertyType PropType = PropertyHeader.getPropertyType();
135   Если (PropType != Alembic::Abc::kCompoundProperty)
137     Объявляет — Alembic::Abc::DataType DataType = PropertyHeader.getDataType();
138     Объявляет — uint8 Extent = DataType.getExtent();
140     Выбор ветви — switch (DataType.getPod())
142       Ветка Alembic::Util::kInt16POD
144         Если (PropType == Alembic::Abc::kScalarProperty)
146           Вызывает SetGroomAttributes<Alembic::Abc::IInt16Property, int>(HairDescription, Parameters, PropName)
148         Иначе
150           Вызывает SetGroomAttributes<Alembic::AbcGeom::IInt16GeomParam, Alembic::Abc::Int16ArraySamplePtr, int>(HairDescription, Parameters, PropName)
153         Выходит из ближайшего цикла или switch — break;
154       Ветка Alembic::Util::kInt32POD
156         Если (PropType == Alembic::Abc::kScalarProperty)
158           Вызывает SetGroomAttributes<Alembic::Abc::IInt32Property, int>(HairDescription, Parameters, PropName)
160         Иначе
162           Вызывает SetGroomAttributes<Alembic::AbcGeom::IInt32GeomParam, Alembic::Abc::Int32ArraySamplePtr, int>(HairDescription, Parameters, PropName)
165         Выходит из ближайшего цикла или switch — break;
166       Ветка Alembic::Util::kStringPOD
168         Если (PropType == Alembic::Abc::kScalarProperty)
170           Вызывает SetGroomAttributes<Alembic::Abc::IStringProperty, FName>(HairDescription, Parameters, PropName)
172         Иначе
174           Вызывает SetGroomAttributes<Alembic::AbcGeom::IStringGeomParam, Alembic::Abc::StringArraySamplePtr, FName>(HairDescription, Parameters, PropName)
177         Выходит из ближайшего цикла или switch — break;
178       Ветка Alembic::Util::kFloat32POD
180         Выбор ветви — switch (Extent)
182           Ветка 1
183             Вызывает SetGroomAttributes<Alembic::AbcGeom::IFloatGeomParam, Alembic::Abc::FloatArraySamplePtr, float>(HairDescription, Parameters, PropName)
184             Выходит из ближайшего цикла или switch — break;
185           Ветка 2
186             Вызывает SetGroomAttributes<Alembic::AbcGeom::IV2fGeomParam, Alembic::Abc::V2fArraySamplePtr, FVector2f>(HairDescription, Parameters, PropName, Extent)
187             Выходит из ближайшего цикла или switch — break;
188           Ветка 3
189             Вызывает SetGroomAttributes<Alembic::AbcGeom::IV3fGeomParam, Alembic::Abc::V3fArraySamplePtr, FVector3f>(HairDescription, Parameters, PropName, Extent)
190             Выходит из ближайшего цикла или switch — break;
193         Выходит из ближайшего цикла или switch — break;
194       Ветка Alembic::Util::kFloat64POD
196         Выбор ветви — switch (Extent)
198           Ветка 1
199             Вызывает SetGroomAttributes<Alembic::AbcGeom::IDoubleGeomParam, Alembic::Abc::DoubleArraySamplePtr, float>(HairDescription, Parameters, PropName)
200             Выходит из ближайшего цикла или switch — break;
201           Ветка 2
202             Вызывает SetGroomAttributes<Alembic::AbcGeom::IV2dGeomParam, Alembic::Abc::V2dArraySamplePtr, FVector2f>(HairDescription, Parameters, PropName, Extent)
203             Выходит из ближайшего цикла или switch — break;
204           Ветка 3
205             Вызывает SetGroomAttributes<Alembic::AbcGeom::IV3dGeomParam, Alembic::Abc::V3dArraySamplePtr, FVector3f>(HairDescription, Parameters, PropName, Extent)
206             Выходит из ближайшего цикла или switch — break;
209         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-405300"></a>

## AlembicHairTranslatorUtils::TConvertor::ConvertType

Plugins/Importers/AlembicHairImporter/Source/AlembicHairTranslator/Private/AlembicHairTranslator.cpp, строка 220 · function

```
TAttributeType AlembicHairTranslatorUtils::TConvertor::ConvertType(const InType & In)
```

AST · строки 220–223

```
222 Возвращает In
```

<a id="sym-405301"></a>

## AlembicHairTranslatorUtils::TConvertor::ConvertType

Plugins/Importers/AlembicHairImporter/Source/AlembicHairTranslator/Private/AlembicHairTranslator.cpp, строка 230 · function

```
FName AlembicHairTranslatorUtils::TConvertor::ConvertType(const InType & In)
```

AST · строки 230–233

```
232 Возвращает FName(ANSI_TO_TCHAR(In.c_str()))
```

<a id="sym-405302"></a>

## AlembicHairTranslatorUtils::MapAlembicEnumToUe

Plugins/Importers/AlembicHairImporter/Source/AlembicHairTranslator/Private/AlembicHairTranslator.cpp, строка 236 · function

```
EGroomBasisType AlembicHairTranslatorUtils::MapAlembicEnumToUe(Alembic::AbcGeom::BasisType AlembicBasisType,bool & bSuccess)
```

AST · строки 236–260

```
238 Записывает в bSuccess значение true
239 Выбор ветви — switch (AlembicBasisType)
241   Ветка Alembic::AbcGeom::kNoBasis
242     Возвращает EGroomBasisType::NoBasis
243   Ветка Alembic::AbcGeom::kBezierBasis
244     Возвращает EGroomBasisType::BezierBasis
245   Ветка Alembic::AbcGeom::kBsplineBasis
246     Возвращает EGroomBasisType::BsplineBasis
247   Ветка Alembic::AbcGeom::kCatmullromBasis
248     Возвращает EGroomBasisType::CatmullromBasis
249   Ветка Alembic::AbcGeom::kHermiteBasis
250     Возвращает EGroomBasisType::HermiteBasis
251   Ветка Alembic::AbcGeom::kPowerBasis
252     Возвращает EGroomBasisType::PowerBasis
253   Ветка default
254     Вызывает ensureMsgf(false, TEXT("Unsupported basis type: %d"), AlembicBasisType)
255     Выходит из ближайшего цикла или switch — break;
258 Записывает в bSuccess значение false
259 Возвращает EGroomBasisType::NoBasis
```

<a id="sym-405303"></a>

## AlembicHairTranslatorUtils::MapAlembicEnumToUe

Plugins/Importers/AlembicHairImporter/Source/AlembicHairTranslator/Private/AlembicHairTranslator.cpp, строка 262 · function

```
EGroomCurveType AlembicHairTranslatorUtils::MapAlembicEnumToUe(Alembic::AbcGeom::CurveType AlembicCurveType,bool & bSuccess)
```

AST · строки 262–280

```
264 Записывает в bSuccess значение true
265 Выбор ветви — switch (AlembicCurveType)
267   Ветка Alembic::AbcGeom::kCubic
268     Возвращает EGroomCurveType::Cubic
269   Ветка Alembic::AbcGeom::kLinear
270     Возвращает EGroomCurveType::Linear
271   Ветка Alembic::AbcGeom::kVariableOrder
272     Возвращает EGroomCurveType::VariableOrder
273   Ветка default
274     Вызывает ensureMsgf(false, TEXT("Unsupported curve type: %d"), AlembicCurveType)
275     Выходит из ближайшего цикла или switch — break;
278 Записывает в bSuccess значение false
279 Возвращает EGroomCurveType::Linear
```

<a id="sym-405304"></a>

## AlembicHairTranslatorUtils::ConvertAlembicEnumToStrandAttribute

Plugins/Importers/AlembicHairImporter/Source/AlembicHairTranslator/Private/AlembicHairTranslator.cpp, строка 283 · function

```
bool AlembicHairTranslatorUtils::ConvertAlembicEnumToStrandAttribute(FHairDescription & HairDescription,FStrandID StrandID,AlembicEnumType AlembicEnumValue,FName AttributeName)
```

AST · строки 283–308

```
285 Объявляет — bool bSuccess = false;
286 Объявляет — auto UeValue = MapAlembicEnumToUe(AlembicEnumValue, bSuccess);
287 Если (bSuccess)
289   Объявляет — UEnum* UeEnum = StaticEnum<decltype(UeValue)>();
290   Если (ensure(UeEnum))
292     Объявляет — FName ValueName = *UeEnum->GetNameStringByValue((int)UeValue);
293     Если (ValueName.IsNone())
295       Записывает в bSuccess значение false
297     Иначе
299       Вызывает SetHairStrandAttribute(HairDescription, StrandID, AttributeName, ValueName)
302   Иначе
304     Записывает в bSuccess значение false
307 Возвращает bSuccess
```

<a id="sym-405305"></a>

## AlembicHairTranslatorUtils::ConvertAlembicAttribute

Plugins/Importers/AlembicHairImporter/Source/AlembicHairTranslator/Private/AlembicHairTranslator.cpp, строка 311 · function

```
void AlembicHairTranslatorUtils::ConvertAlembicAttribute(FHairDescription & HairDescription,int32 StartStrandID,int32 NumStrands,int32 StartVertexID,int32 NumVertices,const Alembic::AbcGeom::ICompoundProperty & Parameters,const std::string & PropName)
```

AST · строки 311–353

```
313 Объявляет — FName AttributeName(ANSI_TO_TCHAR(PropName.c_str()));
316 Объявляет — AbcParamType Param(Parameters, PropName);
317 Объявляет — AbcArraySampleType ParamValues = Param.getExpandedValue().getVals();
318 Объявляет — Alembic::AbcGeom::GeometryScope Scope = Param.getScope();
319 Объявляет — int32 NumValues = ParamValues->size();
322 Если (Scope == Alembic::AbcGeom::kUniformScope || Scope == Alembic::AbcGeom::kConstantScope || NumValues == NumStrands)
324   Объявляет — TStrandAttributesRef<AttributeType> StrandAttributeRef = HairDescription.StrandAttributes().GetAttributesRef<AttributeType>(AttributeName);
325   Если (!StrandAttributeRef.IsValid())
327     Вызывает HairDescription.StrandAttributes().RegisterAttribute<AttributeType>(AttributeName)
328     Записывает в StrandAttributeRef значение HairDescription.StrandAttributes().GetAttributesRef<AttributeType>(AttributeName)
333   Объявляет — bool bIsConstantValue = Scope == Alembic::AbcGeom::kConstantScope && NumValues != NumStrands;
334   Цикл — for (int32 StrandIndex = 0; StrandIndex < NumStrands; ++StrandIndex)
336     Записывает в StrandAttributeRef[FStrandID(StartStrandID + StrandIndex)] значение TConvertor<AttributeType>::ConvertType((*ParamValues)[bIsConstantValue ? 0 : StrandIndex])
339 Иначе
339   Если (Scope == Alembic::AbcGeom::kVertexScope || NumValues == NumVertices)
341     Объявляет — TVertexAttributesRef<AttributeType> VertexAttributeRef = HairDescription.VertexAttributes().GetAttributesRef<AttributeType>(AttributeName);
342     Если (!VertexAttributeRef.IsValid())
344       Вызывает HairDescription.VertexAttributes().RegisterAttribute<AttributeType>(AttributeName)
345       Записывает в VertexAttributeRef значение HairDescription.VertexAttributes().GetAttributesRef<AttributeType>(AttributeName)
348     Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
350       Записывает в VertexAttributeRef[FVertexID(StartVertexID + VertexIndex)] значение TConvertor<AttributeType>::ConvertType((*ParamValues)[VertexIndex])
```

<a id="sym-405306"></a>

## AlembicHairTranslatorUtils::ConvertAlembicAttribute

Plugins/Importers/AlembicHairImporter/Source/AlembicHairTranslator/Private/AlembicHairTranslator.cpp, строка 356 · function

```
void AlembicHairTranslatorUtils::ConvertAlembicAttribute(FHairDescription & HairDescription,int32 StartStrandID,int32 NumStrands,int32 StartVertexID,int32 NumVertices,const Alembic::AbcGeom::ICompoundProperty & Parameters,const std::string & PropName,uint8 Extent)
```

AST · строки 356–410

```
358 Объявляет — FName AttributeName(ANSI_TO_TCHAR(PropName.c_str()));
361 Объявляет — AbcParamType Param(Parameters, PropName);
362 Объявляет — AbcArraySampleType ParamValues = Param.getExpandedValue().getVals();
363 Объявляет — Alembic::AbcGeom::GeometryScope Scope = Param.getScope();
364 Объявляет — int32 NumValues = ParamValues->size();
367 Если (Scope == Alembic::AbcGeom::kUniformScope || Scope == Alembic::AbcGeom::kConstantScope || NumValues == NumStrands)
369   Объявляет — TStrandAttributesRef<AttributeType> StrandAttributeRef = HairDescription.StrandAttributes().GetAttributesRef<AttributeType>(AttributeName);
370   Если (!StrandAttributeRef.IsValid())
372     Вызывает HairDescription.StrandAttributes().RegisterAttribute<AttributeType>(AttributeName, 1, AttributeType::ZeroVector)
373     Записывает в StrandAttributeRef значение HairDescription.StrandAttributes().GetAttributesRef<AttributeType>(AttributeName)
378   Объявляет — bool bIsConstantValue = Scope == Alembic::AbcGeom::kConstantScope && NumValues != NumStrands;
379   Цикл — for (int32 StrandIndex = 0; StrandIndex < NumStrands; ++StrandIndex)
381     Объявляет — AttributeType ParamValue = {};
382     Цикл — for (int32 Index = 0; Index < Extent; ++Index)
384       Записывает в ParamValue[Index] значение (*ParamValues)[bIsConstantValue ? 0 : StrandIndex][Index]
387     Записывает в StrandAttributeRef[FStrandID(StartStrandID + StrandIndex)] значение ParamValue
390 Иначе
390   Если (Scope == Alembic::AbcGeom::kVertexScope || NumValues == NumVertices)
392     Объявляет — TVertexAttributesRef<AttributeType> VertexAttributeRef = HairDescription.VertexAttributes().GetAttributesRef<AttributeType>(AttributeName);
393     Если (!VertexAttributeRef.IsValid())
395       Вызывает HairDescription.VertexAttributes().RegisterAttribute<AttributeType>(AttributeName, 1, AttributeType::ZeroVector)
396       Записывает в VertexAttributeRef значение HairDescription.VertexAttributes().GetAttributesRef<AttributeType>(AttributeName)
399     Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
401       Объявляет — AttributeType ParamValue = {};
402       Цикл — for (int32 Index = 0; Index < Extent; ++Index)
404         Записывает в ParamValue[Index] значение (*ParamValues)[VertexIndex][Index]
407       Записывает в VertexAttributeRef[FVertexID(StartVertexID + VertexIndex)] значение ParamValue
```

<a id="sym-405307"></a>

## AlembicHairTranslatorUtils::ConvertIndexedStringAttribute

Plugins/Importers/AlembicHairImporter/Source/AlembicHairTranslator/Private/AlembicHairTranslator.cpp, строка 412 · function

```
void AlembicHairTranslatorUtils::ConvertIndexedStringAttribute(FHairDescription & HairDescription,int32 StartStrandID,int32 NumStrands,const Alembic::AbcGeom::ICompoundProperty & CompoundProperty,const std::string & PropName)
```

AST · строки 412–487

```
415 Если (CompoundProperty.getNumProperties() != 2)
417   Завершает вызов без значения
421 Объявляет — TArray<FName> IndexedValues;
423 Объявляет — Alembic::Abc::PropertyHeader PropertyHeader = CompoundProperty.getPropertyHeader(0);
424 Объявляет — Alembic::Abc::DataType DataType = PropertyHeader.getDataType();
427 Если (PropertyHeader.getPropertyType() != Alembic::Abc::kArrayProperty || DataType.getPod() != Alembic::Util::kStringPOD || DataType.getExtent() != 1)
431   Завершает вызов без значения
435 Объявляет — Alembic::AbcGeom::IStringGeomParam Param(CompoundProperty, PropertyHeader.getName());
436 Объявляет — Alembic::Abc::StringArraySamplePtr ParamValues = Param.getExpandedValue().getVals();
437 Объявляет — const int32 NumValues = ParamValues->size();
439 Вызывает IndexedValues.SetNum(NumValues)
440 Цикл — for (int32 ValIndex = 0; ValIndex < NumValues; ++ValIndex)
442   Записывает в IndexedValues[ValIndex] значение TConvertor<FName>::ConvertType((*ParamValues)[ValIndex])
448 Объявляет — Alembic::Abc::PropertyHeader PropertyHeader = CompoundProperty.getPropertyHeader(1);
449 Объявляет — Alembic::Abc::DataType DataType = PropertyHeader.getDataType();
452 Если (PropertyHeader.getPropertyType() != Alembic::Abc::kArrayProperty || DataType.getPod() != Alembic::Util::kUint32POD || DataType.getExtent() != 1)
456   Завершает вызов без значения
459 Объявляет — Alembic::AbcGeom::IUInt32GeomParam Param(CompoundProperty, PropertyHeader.getName());
460 Объявляет — Alembic::Abc::UInt32ArraySamplePtr ParamValues = Param.getExpandedValue().getVals();
461 Объявляет — const int32 NumValues = ParamValues->size();
464 Если (NumValues != NumStrands)
466   Завершает вызов без значения
469 Объявляет — FName AttributeName(ANSI_TO_TCHAR(PropName.c_str()));
470 Объявляет — TStrandAttributesRef<FName> StrandAttributeRef = HairDescription.StrandAttributes().GetAttributesRef<FName>(AttributeName);
471 Если (!StrandAttributeRef.IsValid())
473   Вызывает HairDescription.StrandAttributes().RegisterAttribute<FName>(AttributeName)
474   Записывает в StrandAttributeRef значение HairDescription.StrandAttributes().GetAttributesRef<FName>(AttributeName)
478 Цикл — for (int32 StrandIndex = 0; StrandIndex < NumStrands; ++StrandIndex)
480   Объявляет — uint32 ValueIndex = TConvertor<uint32>::ConvertType((*ParamValues)[StrandIndex]);
481   Если (IndexedValues.IsValidIndex(ValueIndex))
483     Записывает в StrandAttributeRef[FStrandID(StartStrandID + StrandIndex)] значение IndexedValues[ValueIndex]
```

<a id="sym-405308"></a>

## AlembicHairTranslatorUtils::ConvertAlembicAttributes

Plugins/Importers/AlembicHairImporter/Source/AlembicHairTranslator/Private/AlembicHairTranslator.cpp, строка 490 · function

```
void AlembicHairTranslatorUtils::ConvertAlembicAttributes(FHairDescription & HairDescription,int32 StartStrandID,int32 NumStrands,int32 StartVertexID,int32 NumVertices,const Alembic::AbcGeom::ICompoundProperty & Parameters,FGroomAnimationInfo * AnimInfo)
```

AST · строки 490–606

```
492 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ConvertAlembicAttributes)
494 Цикл — for (int Index = 0; Index < Parameters.getNumProperties(); ++Index)
496   Объявляет — Alembic::Abc::PropertyHeader PropertyHeader = Parameters.getPropertyHeader(Index);
497   Объявляет — const std::string PropName = PropertyHeader.getName();
498   Объявляет — const FString AttributeName = ANSI_TO_TCHAR(PropName.c_str());
500   Если (!IsAttributeValid(AttributeName))
502     Переходит к следующей итерации — continue;
505   Объявляет — Alembic::Abc::PropertyType PropType = PropertyHeader.getPropertyType();
509   Если (PropType == Alembic::Abc::kArrayProperty)
511     Объявляет — Alembic::AbcCoreAbstract::TimeSamplingPtr TimeSampler = PropertyHeader.getTimeSampling();
514     Если (AnimInfo && AttributeName == TEXT("groom_color") && TimeSampler)
516       Объявляет — const int32 NumSamples = TimeSampler->getNumStoredTimes();
517       Если (NumSamples > 1)
519         Объявляет — const float MinTime = (float)TimeSampler->getSampleTime(0);
520         Объявляет — const float MaxTime = (float)TimeSampler->getSampleTime(NumSamples - 1);
521         Записывает в AnimInfo->StartTime значение FMath::Min(AnimInfo->StartTime, MinTime)
522         Записывает в AnimInfo->EndTime значение FMath::Max(AnimInfo->EndTime, MaxTime)
523         Обновляет AnimInfo->Attributes операцией |= с EGroomCacheAttributes::Color
527     Объявляет — Alembic::Abc::DataType DataType = PropertyHeader.getDataType();
528     Объявляет — uint8 Extent = DataType.getExtent();
530     Выбор ветви — switch (DataType.getPod())
532       Ветка Alembic::Util::kStringPOD
534         Вызывает ConvertAlembicAttribute<Alembic::AbcGeom::IStringGeomParam, Alembic::Abc::StringArraySamplePtr, FName>(HairDescription, StartStrandID, NumStrands, StartVertexID, NumVertices, Parameters, PropName)
536         Выходит из ближайшего цикла или switch — break;
537       Ветка Alembic::Util::kBooleanPOD
539         Вызывает ConvertAlembicAttribute<Alembic::AbcGeom::IBoolGeomParam, Alembic::Abc::BoolArraySamplePtr, bool>(HairDescription, StartStrandID, NumStrands, StartVertexID, NumVertices, Parameters, PropName)
541         Выходит из ближайшего цикла или switch — break;
542       Ветка Alembic::Util::kInt8POD
544         Вызывает ConvertAlembicAttribute<Alembic::AbcGeom::ICharGeomParam, Alembic::Abc::CharArraySamplePtr, int>(HairDescription, StartStrandID, NumStrands, StartVertexID, NumVertices, Parameters, PropName)
546         Выходит из ближайшего цикла или switch — break;
547       Ветка Alembic::Util::kInt16POD
549         Вызывает ConvertAlembicAttribute<Alembic::AbcGeom::IInt16GeomParam, Alembic::Abc::Int16ArraySamplePtr, int>(HairDescription, StartStrandID, NumStrands, StartVertexID, NumVertices, Parameters, PropName)
551         Выходит из ближайшего цикла или switch — break;
552       Ветка Alembic::Util::kInt32POD
554         Выбор ветви — switch (Extent)
556           Ветка 1
557             Вызывает ConvertAlembicAttribute<Alembic::AbcGeom::IInt32GeomParam, Alembic::Abc::Int32ArraySamplePtr, int>(HairDescription, StartStrandID, NumStrands, StartVertexID, NumVertices, Parameters, PropName)
558             Выходит из ближайшего цикла или switch — break;
559           Ветка 3
560             Вызывает ConvertAlembicAttribute<Alembic::AbcGeom::IV3iGeomParam, Alembic::Abc::V3iArraySamplePtr, FVector3f>(HairDescription, StartStrandID, NumStrands, StartVertexID, NumVertices, Parameters, PropName, DataType.getExtent())
561             Выходит из ближайшего цикла или switch — break;
564         Выходит из ближайшего цикла или switch — break;
565       Ветка Alembic::Util::kFloat32POD
567         Выбор ветви — switch (Extent)
569           Ветка 1
570             Вызывает ConvertAlembicAttribute<Alembic::AbcGeom::IFloatGeomParam, Alembic::Abc::FloatArraySamplePtr, float>(HairDescription, StartStrandID, NumStrands, StartVertexID, NumVertices, Parameters, PropName)
571             Выходит из ближайшего цикла или switch — break;
572           Ветка 2
573             Вызывает ConvertAlembicAttribute<Alembic::AbcGeom::IV2fGeomParam, Alembic::Abc::V2fArraySamplePtr, FVector2f>(HairDescription, StartStrandID, NumStrands, StartVertexID, NumVertices, Parameters, PropName, DataType.getExtent())
574             Выходит из ближайшего цикла или switch — break;
575           Ветка 3
576             Вызывает ConvertAlembicAttribute<Alembic::AbcGeom::IV3fGeomParam, Alembic::Abc::V3fArraySamplePtr, FVector3f>(HairDescription, StartStrandID, NumStrands, StartVertexID, NumVertices, Parameters, PropName, DataType.getExtent())
577             Выходит из ближайшего цикла или switch — break;
580         Выходит из ближайшего цикла или switch — break;
581       Ветка Alembic::Util::kFloat64POD
583         Выбор ветви — switch (Extent)
585           Ветка 1
586             Вызывает ConvertAlembicAttribute<Alembic::AbcGeom::IDoubleGeomParam, Alembic::Abc::DoubleArraySamplePtr, float>(HairDescription, StartStrandID, NumStrands, StartVertexID, NumVertices, Parameters, PropName)
587             Выходит из ближайшего цикла или switch — break;
588           Ветка 2
589             Вызывает ConvertAlembicAttribute<Alembic::AbcGeom::IV2dGeomParam, Alembic::Abc::V2dArraySamplePtr, FVector2f>(HairDescription, StartStrandID, NumStrands, StartVertexID, NumVertices, Parameters, PropName, DataType.getExtent())
590             Выходит из ближайшего цикла или switch — break;
591           Ветка 3
592             Вызывает ConvertAlembicAttribute<Alembic::AbcGeom::IV3dGeomParam, Alembic::Abc::V3dArraySamplePtr, FVector3f>(HairDescription, StartStrandID, NumStrands, StartVertexID, NumVertices, Parameters, PropName, DataType.getExtent())
593             Выходит из ближайшего цикла или switch — break;
596         Выходит из ближайшего цикла или switch — break;
599   Иначе
599     Если (PropType == Alembic::Abc::kCompoundProperty)
602       Объявляет — Alembic::AbcGeom::ICompoundProperty CompoundProperty(Parameters, PropName);
603       Вызывает ConvertIndexedStringAttribute(HairDescription, StartStrandID, NumStrands, CompoundProperty, PropName)
```

<a id="sym-405309"></a>

## ConvertAlembicMatrix

Plugins/Importers/AlembicHairImporter/Source/AlembicHairTranslator/Private/AlembicHairTranslator.cpp, строка 609 · function

```
FMatrix ConvertAlembicMatrix(const Alembic::Abc::M44d & AbcMatrix)
```

AST · строки 609–618

```
611 Объявляет — FMatrix Matrix;
612 Цикл — for (uint32 i = 0; i < 16; ++i)
614   Записывает в Matrix.M[i >> 2][i % 4] значение (float)AbcMatrix.getValue()[i]
617 Возвращает Matrix
```

<a id="sym-405310"></a>

## ParseObject

Plugins/Importers/AlembicHairImporter/Source/AlembicHairTranslator/Private/AlembicHairTranslator.cpp, строка 620 · function

```
void ParseObject(const Alembic::Abc::IObject & InObject,float FrameTime,FHairDescription & HairDescription,const FMatrix & ParentMatrix,const FMatrix & ConversionMatrix,float Scale,bool bCheckGroomAttributes,FGroomAnimationInfo * AnimInfo)
```

AST · строки 620–949

```
622 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ParseObject)
625 Объявляет — const Alembic::Abc::MetaData ObjectMetaData = InObject.getMetaData();
626 Объявляет — const uint32 NumChildren = InObject.getNumChildren();
628 Объявляет — FMatrix LocalMatrix = ParentMatrix;
630 Объявляет — bool bHandled = false;
631 Если (Alembic::AbcGeom::ICurves::matches(ObjectMetaData))
633   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ParseICurves)
635   Объявляет — Alembic::AbcGeom::ICurves Curves = Alembic::AbcGeom::ICurves(InObject, Alembic::Abc::kWrapExisting);
637   Если (AnimInfo)
640     Объявляет — const Alembic::AbcGeom::ICurvesSchema& Schema = Curves.getSchema();
642     Объявляет — const bool bIsPositionAnimated = !Schema.isConstant();
643     Объявляет — const bool bIsWidthAnimated = Schema.getWidthsParam().valid() && !Schema.getWidthsParam().isConstant();
644     Если (bIsPositionAnimated)
646       Обновляет AnimInfo->Attributes операцией |= с EGroomCacheAttributes::Position
648     Если (bIsWidthAnimated)
650       Обновляет AnimInfo->Attributes операцией |= с EGroomCacheAttributes::Width
653     Объявляет — uint32 NumSamples = Schema.getNumSamples();
654     Записывает в AnimInfo->NumFrames значение FMath::Max(AnimInfo->NumFrames, NumSamples)
656     Объявляет — Alembic::AbcCoreAbstract::TimeSamplingPtr TimeSampler = Schema.getTimeSampling();
657     Если (TimeSampler)
659       Объявляет — const float MinTime = (float)TimeSampler->getSampleTime(0);
660       Объявляет — const float MaxTime = (float)TimeSampler->getSampleTime(NumSamples - 1);
661       Записывает в AnimInfo->StartTime значение FMath::Min(AnimInfo->StartTime, MinTime)
662       Записывает в AnimInfo->EndTime значение FMath::Max(AnimInfo->EndTime, MaxTime)
666       Объявляет — Alembic::AbcCoreAbstract::TimeSamplingType SamplingType = TimeSampler->getTimeSamplingType();
667       Объявляет — float TimeStep = (float) SamplingType.getTimePerCycle();
668       Если (TimeStep > 0.f)
671         Если (AnimInfo->SecondsPerFrame == 0.f)
673           Записывает в AnimInfo->SecondsPerFrame значение TimeStep
676         Объявляет — const int32 StartFrame = FMath::Max<int32>(FMath::CeilToInt(MinTime / TimeStep), 0);
677         Объявляет — const int32 EndFrame = FMath::Max<int32>(FMath::CeilToInt(MaxTime / TimeStep), 0);
679         Записывает в AnimInfo->StartFrame значение FMath::Min(AnimInfo->StartFrame, StartFrame)
680         Записывает в AnimInfo->EndFrame значение FMath::Max(AnimInfo->EndFrame, EndFrame)
685   Объявляет — Alembic::Abc::ISampleSelector SampleSelector((Alembic::Abc::chrono_t) FrameTime);
686   Объявляет — Alembic::AbcGeom::ICurves::schema_type::Sample Sample = Curves.getSchema().getValue(SampleSelector);
688   Объявляет — Alembic::Abc::FloatArraySamplePtr Widths = Curves.getSchema().getWidthsParam() ? Curves.getSchema().getWidthsParam().getExpandedValue(SampleSelector).getVals() : nullptr;
689   Объявляет — Alembic::Abc::P3fArraySamplePtr Positions = Sample.getPositions();
690   Объявляет — Alembic::Abc::Int32ArraySamplePtr NumVertices = Sample.getCurvesNumVertices();
691   Объявляет — Alembic::Abc::FloatArraySamplePtr Knots = Sample.getKnots();
692   Объявляет — Alembic::Abc::UcharArraySamplePtr Orders = Sample.getOrders();
694   Объявляет — Alembic::AbcGeom::BasisType BasisType = Sample.getBasis();
695   Объявляет — Alembic::AbcGeom::CurveType CurveType = Sample.getType();
697   Объявляет — const int32 NumWidths = Widths ? Widths->size() : 0;
698   Объявляет — uint32 NumPoints = Positions ? Positions->size() : 0;
699   Объявляет — uint32 NumCurves = NumVertices ? NumVertices->size() : 0;
700   Объявляет — const uint32 NumKnots = Knots ? Knots->size() : 0;
703   Объявляет — int32 StartStrandID = HairDescription.GetNumStrands();
704   Объявляет — int32 StartVertexID = HairDescription.GetNumVertices();
706   Объявляет — FMatrix ConvertedMatrix = ParentMatrix * ConversionMatrix;
707   Объявляет — uint32 GlobalIndex = 0;
708   Объявляет — uint32 TotalVertices = 0;
709   Цикл — for (uint32 CurveIndex = 0; CurveIndex < NumCurves; ++CurveIndex)
711     Объявляет — const uint32 CurveNumVertices = (*NumVertices)[CurveIndex];
714     Обновляет TotalVertices операцией += с CurveNumVertices
715     Если (TotalVertices > NumPoints)
717       Вызывает UE_LOGF(LogAlembicHairImporter, Warning, "Curve %u of %u has %u vertices which causes total vertices (%u) to exceed the expected vertices (%u) in ICurves node. This curve and the remaining ones in the node will be skipped.", CurveIndex + 1, NumCurves, CurveNumVertices, TotalVertices, NumPoints)
721       Записывает в NumCurves значение HairDescription.GetNumStrands() - StartStrandID
722       Записывает в NumPoints значение HairDescription.GetNumVertices() - StartVertexID
723       Выходит из ближайшего цикла или switch — break;
726     Объявляет — FStrandID StrandID = HairDescription.AddStrand();
728     Вызывает SetHairStrandAttribute(HairDescription, StrandID, HairAttribute::Strand::VertexCount, (int) CurveNumVertices)
730     Вызывает AlembicHairTranslatorUtils::ConvertAlembicEnumToStrandAttribute(HairDescription, StrandID, BasisType, HairAttribute::Strand::BasisType)
731     Вызывает AlembicHairTranslatorUtils::ConvertAlembicEnumToStrandAttribute(HairDescription, StrandID, CurveType, HairAttribute::Strand::CurveType)
733     Цикл — for (uint32 PointIndex = 0; PointIndex < CurveNumVertices; ++PointIndex, ++GlobalIndex)
735       Объявляет — FVertexID VertexID = HairDescription.AddVertex();
737       Объявляет — Alembic::Abc::P3fArraySample::value_type Position = (*Positions)[GlobalIndex];
739       Объявляет — FVector3f ConvertedPosition = (FVector4f)ConvertedMatrix.TransformPosition(FVector(Position.x, Position.y, Position.z));
740       Вызывает SetHairVertexAttribute(HairDescription, VertexID, HairAttribute::Vertex::Position, ConvertedPosition)
745   Объявляет — const bool bHasUVsParam = Curves.getSchema().getUVsParam().valid();
746   Если (bHasUVsParam)
748     Объявляет — Alembic::AbcGeom::IV2fGeomParam UVsParam = Curves.getSchema().getUVsParam();
749     Объявляет — Alembic::Abc::V2fArraySamplePtr UVs = UVsParam.getExpandedValue(SampleSelector).getVals();
750     Объявляет — auto ConvertUVParam = [UVs](int32 Index) { // Convert IV2fGeomParam value to FVector2f by their individual components FVector2f ParamValue; for (int32 ExtentIndex = 0; ExtentIndex < 2; ++ExtentIndex) { ParamValue[ExtentIndex] = (*UVs)[Index][ExtentIndex]; } return ParamValue; };
761     Объявляет — auto GetOrCreateRootUVStrandAttributeRef = [&]() { TStrandAttributesRef<FVector2f> AttributeRootUV = HairDescription.StrandAttributes().GetAttributesRef<FVector2f>(HairAttribute::Strand::RootUV); // Add the RootUV attribute to the HairDescription if needed if (!AttributeRootUV.IsValid()) { HairDescription.StrandAttributes().RegisterAttribute<FVector2f>(HairAttribute::Strand::RootUV); AttributeRootUV = HairDescription.StrandAttributes().GetAttributesRef<FVector2f>(HairAttribute::Strand::RootUV); } return AttributeRootUV; };
774     Объявляет — Alembic::AbcGeom::GeometryScope UVScope = UVsParam.getScope();
775     Если (UVScope == Alembic::AbcGeom::kConstantScope || UVScope == Alembic::AbcGeom::kUniformScope)
777       Объявляет — TStrandAttributesRef<FVector2f> RootUVStrandAttributeRef = GetOrCreateRootUVStrandAttributeRef();
778       Цикл — for (uint32 CurveIndex = 0; CurveIndex < NumCurves; ++CurveIndex)
780         Записывает в RootUVStrandAttributeRef[FStrandID(StartStrandID + CurveIndex)] значение ConvertUVParam(CurveIndex)
783     Иначе
783       Если (UVScope == Alembic::AbcGeom::kVertexScope)
785         Объявляет — TStrandAttributesRef<FVector2f> RootUVStrandAttributeRef = GetOrCreateRootUVStrandAttributeRef();
787         Объявляет — int32 VertexIndex = 0;
788         Цикл — for (uint32 CurveIndex = 0; CurveIndex < NumCurves; ++CurveIndex)
790           Записывает в RootUVStrandAttributeRef[FStrandID(StartStrandID + CurveIndex)] значение ConvertUVParam(VertexIndex)
793           Обновляет VertexIndex операцией += с (*NumVertices)[CurveIndex]
800   Объявляет — Alembic::AbcGeom::GeometryScope WidthScope = Alembic::AbcGeom::kUnknownScope;
801   Объявляет — Alembic::AbcGeom::IFloatGeomParam WidthParam = Curves.getSchema().getWidthsParam();
802   Если (WidthParam)
804     Записывает в WidthScope значение WidthParam.getScope()
807   Если (WidthScope == Alembic::AbcGeom::kConstantScope || WidthScope == Alembic::AbcGeom::kUniformScope)
809     Объявляет — const float ConstWidth = (*Widths)[0] * Scale;
810     Объявляет — TStrandAttributesRef<float> WidthStrandAttributeRef = HairDescription.StrandAttributes().GetAttributesRef<float>(HairAttribute::Strand::Width);
811     Если (!WidthStrandAttributeRef.IsValid())
813       Вызывает HairDescription.StrandAttributes().RegisterAttribute<float>(HairAttribute::Strand::Width)
814       Записывает в WidthStrandAttributeRef значение HairDescription.StrandAttributes().GetAttributesRef<float>(HairAttribute::Strand::Width)
817     Цикл — for (uint32 Index = 0; Index < NumCurves; ++Index)
819       Записывает в WidthStrandAttributeRef[FStrandID(StartStrandID + Index)] значение WidthScope == Alembic::AbcGeom::kConstantScope ? ConstWidth : (*Widths)[Index] * Scale
822   Иначе
822     Если (WidthScope == Alembic::AbcGeom::kVertexScope)
824       Объявляет — TVertexAttributesRef<float> VertexAttributeRef = HairDescription.VertexAttributes().GetAttributesRef<float>(HairAttribute::Vertex::Width);
825       Если (!VertexAttributeRef.IsValid())
827         Вызывает HairDescription.VertexAttributes().RegisterAttribute<float>(HairAttribute::Vertex::Width)
828         Записывает в VertexAttributeRef значение HairDescription.VertexAttributes().GetAttributesRef<float>(HairAttribute::Vertex::Width)
831       Цикл — for (uint32 Index = 0; Index < NumPoints; ++Index)
833         Записывает в VertexAttributeRef[FVertexID(StartVertexID + Index)] значение (*Widths)[Index] * Scale
837   Если (BasisType != Alembic::AbcGeom::kNoBasis && Knots)
839     Объявляет — TStrandAttributesRef<TArrayAttribute<float>> KnotsStrandAttributeRef = HairDescription.StrandAttributes().GetAttributesRef<TArrayAttribute<float>>(HairAttribute::Strand::Knots);
840     Если (!KnotsStrandAttributeRef.IsValid())
842       Вызывает HairDescription.StrandAttributes().RegisterAttribute<float[]>(HairAttribute::Strand::Knots)
843       Записывает в KnotsStrandAttributeRef значение HairDescription.StrandAttributes().GetAttributesRef<TArrayAttribute<float>>(HairAttribute::Strand::Knots)
846     Объявляет — uint32 GlobalKnotIndex = 0;
847     Цикл — for (uint32 CurveIndex = 0; CurveIndex < NumCurves; ++CurveIndex)
849       Объявляет — uint32 DegreeOfCurve = 1;
850       Если (CurveType == Alembic::AbcGeom::kCubic)
852         Записывает в DegreeOfCurve значение 3
854       Иначе
854         Если (CurveType == Alembic::AbcGeom::kVariableOrder)
856           Если (ensureMsgf(Orders && CurveIndex < Orders->size(), TEXT("`Orders` index out of bounds, skipping knots for this strand.")))
858             Записывает в DegreeOfCurve значение (*Orders)[CurveIndex]
860           Иначе
862             Переходит к следующей итерации — continue;
866       Объявляет — TArrayAttribute<float> KnotsArrayAttribute = KnotsStrandAttributeRef[FStrandID(StartStrandID + CurveIndex)];
868       Объявляет — uint32 CurveNumKnots = (*NumVertices)[CurveIndex] + DegreeOfCurve + 1;
869       Если (!ensureMsgf(GlobalKnotIndex + CurveNumKnots <= NumKnots, TEXT("Computed number of knots would exceed the number available from the groom.")))
871         Записывает в CurveNumKnots значение NumKnots - GlobalKnotIndex
873       Вызывает KnotsArrayAttribute.SetNum(CurveNumKnots)
875       Цикл — for (uint32 KnotIndex = 0; KnotIndex < CurveNumKnots; ++KnotIndex, ++GlobalKnotIndex)
877         Записывает в KnotsArrayAttribute[KnotIndex] значение (*Knots)[GlobalKnotIndex]
881     Вызывает ensureMsgf(GlobalKnotIndex == NumKnots, TEXT("Failed to translate all knots for the groom."))
885   Объявляет — Alembic::AbcGeom::ICompoundProperty ArbParams = Curves.getSchema().getArbGeomParams();
886   Если (ArbParams)
888     Вызывает AlembicHairTranslatorUtils::ConvertAlembicAttributes(HairDescription, StartStrandID, NumCurves, StartVertexID, NumPoints, ArbParams, AnimInfo)
891   Если (bCheckGroomAttributes)
894     Объявляет — Alembic::AbcGeom::ICompoundProperty Properties = Curves.getSchema().getUserProperties();
895     Если (Properties)
897       Если (Properties.getNumProperties() > 0)
899         Вызывает AlembicHairTranslatorUtils::SetGroomAttributes(HairDescription, Properties)
900         Записывает в bCheckGroomAttributes значение false
905 Иначе
905   Если (Alembic::AbcGeom::IXform::matches(ObjectMetaData))
907     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ParseIXform)
909     Объявляет — Alembic::AbcGeom::IXform Xform = Alembic::AbcGeom::IXform(InObject, Alembic::Abc::kWrapExisting);
910     Объявляет — Alembic::AbcGeom::XformSample MatrixSample;
911     Вызывает Xform.getSchema().get(MatrixSample)
914     Если (bCheckGroomAttributes)
917       Объявляет — Alembic::AbcGeom::ICompoundProperty Properties = Xform.getSchema().getUserProperties();
918       Если (Properties)
920         Если (Properties.getNumProperties() > 0)
922           Вызывает AlembicHairTranslatorUtils::SetGroomAttributes(HairDescription, Properties)
923           Записывает в bCheckGroomAttributes значение false
928       Объявляет — Alembic::AbcGeom::ICompoundProperty ArbParams = Xform.getSchema().getArbGeomParams();
929       Если (bCheckGroomAttributes && ArbParams)
931         Если (ArbParams.getNumProperties() > 0)
933           Вызывает AlembicHairTranslatorUtils::SetGroomAttributes(HairDescription, ArbParams)
934           Записывает в bCheckGroomAttributes значение false
939     Записывает в LocalMatrix значение ParentMatrix * ConvertAlembicMatrix(MatrixSample.getMatrix())
942 Если (NumChildren > 0)
944   Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
946     Вызывает ParseObject(InObject.getChild(ChildIndex), FrameTime, HairDescription, LocalMatrix, ConversionMatrix, Scale, bCheckGroomAttributes, AnimInfo)
```

<a id="sym-405311"></a>

## ParseObject::__anonba313cfc0102

Plugins/Importers/AlembicHairImporter/Source/AlembicHairTranslator/Private/AlembicHairTranslator.cpp, строка 751 · function

```
ParseObject::__anonba313cfc0102(int32 Index)
```

Лямбда AST · строки 751–759

```
750 Захват лямбды — [UVs]
753 Объявляет — FVector2f ParamValue;
754 Цикл — for (int32 ExtentIndex = 0; ExtentIndex < 2; ++ExtentIndex)
756   Записывает в ParamValue[ExtentIndex] значение (*UVs)[Index][ExtentIndex]
758 Возвращает ParamValue
```

<a id="sym-405312"></a>

## ParseObject::__anonba313cfc0202

Plugins/Importers/AlembicHairImporter/Source/AlembicHairTranslator/Private/AlembicHairTranslator.cpp, строка 762 · function

```
ParseObject::__anonba313cfc0202()
```

Лямбда AST · строки 762–772

```
761 Захват лямбды — [&]
763 Объявляет — TStrandAttributesRef<FVector2f> AttributeRootUV = HairDescription.StrandAttributes().GetAttributesRef<FVector2f>(HairAttribute::Strand::RootUV);
766 Если (!AttributeRootUV.IsValid())
768   Вызывает HairDescription.StrandAttributes().RegisterAttribute<FVector2f>(HairAttribute::Strand::RootUV)
769   Записывает в AttributeRootUV значение HairDescription.StrandAttributes().GetAttributesRef<FVector2f>(HairAttribute::Strand::RootUV)
771 Возвращает AttributeRootUV
```

<a id="sym-405313"></a>

## FAlembicHairTranslator::Translate

Plugins/Importers/AlembicHairImporter/Source/AlembicHairTranslator/Private/AlembicHairTranslator.cpp, строка 951 · function

```
bool FAlembicHairTranslator::Translate(const FString & FileName,FHairDescription & HairDescription,const FGroomConversionSettings & ConversionSettings)
```

Возвращает результат Translate с аргументами FileName, HairDescription, ConversionSettings, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 951–954

```
953 Возвращает Translate(FileName, HairDescription, ConversionSettings, nullptr)
```

<a id="sym-405314"></a>

## FAlembicHairTranslator::Translate

Plugins/Importers/AlembicHairImporter/Source/AlembicHairTranslator/Private/AlembicHairTranslator.cpp, строка 956 · function

```
bool FAlembicHairTranslator::Translate(const FString & FileName,FHairDescription & HairDescription,const struct FGroomConversionSettings & ConversionSettings,FGroomAnimationInfo * OutAnimInfo)
```

AST · строки 956–1001

```
958 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAlembicHairTranslator::Translate)
961 Объявляет — Alembic::AbcCoreFactory::IFactory Factory;
962 Объявляет — Alembic::AbcCoreFactory::IFactory::CoreType CompressionType = Alembic::AbcCoreFactory::IFactory::kUnknown;
964 Объявляет — Alembic::Abc::IArchive Archive;
966 Объявляет — Alembic::Abc::IObject TopObject;
968 Вызывает Factory.setPolicy(Alembic::Abc::ErrorHandler::kQuietNoopPolicy)
969 Вызывает Factory.setOgawaNumStreams(12)
972 Записывает в Archive значение Factory.getArchive(TCHAR_TO_UTF8(*FileName), CompressionType)
973 Если (!Archive.valid())
975   Вызывает UE_LOGF(LogAlembicHairImporter, Warning, "Failed to open %ls: Not a valid Alembic file.", *FileName)
976   Возвращает false
980 Записывает в TopObject значение Alembic::Abc::IObject(Archive, Alembic::Abc::kTop)
981 Если (!TopObject.valid())
983   Вызывает UE_LOGF(LogAlembicHairImporter, Warning, "Failed to import %ls: Root not is not valid.", *FileName)
984   Возвращает false
988 Объявляет — const int32 TimeSamplingIndex = Archive.getNumTimeSamplings() > 1 ? 1 : 0;
989 Объявляет — Alembic::Abc::TimeSamplingPtr TimeSampler = Archive.getTimeSampling(TimeSamplingIndex);
990 Если (TimeSampler && OutAnimInfo)
992   Записывает в OutAnimInfo->SecondsPerFrame значение TimeSampler->getTimeSamplingType().getTimePerCycle()
995 Объявляет — FMatrix ConversionMatrix = FScaleMatrix::Make(ConversionSettings.Scale) * FRotationMatrix::Make(FQuat::MakeFromEuler(ConversionSettings.Rotation));
996 Объявляет — FMatrix ParentMatrix = FMatrix::Identity;
997 Объявляет — const float StrandsWidthScale = FMath::Abs(ConversionSettings.Scale.X);
998 Вызывает ParseObject(TopObject, 0.0f, HairDescription, ParentMatrix, ConversionMatrix, StrandsWidthScale, true, OutAnimInfo)
1000 Возвращает HairDescription.IsValid()
```

<a id="sym-405315"></a>

## FAbcPimpl::FAbcPimpl

Plugins/Importers/AlembicHairImporter/Source/AlembicHairTranslator/Private/AlembicHairTranslator.cpp, строка 1007 · function

```
FAbcPimpl::FAbcPimpl(const FString & FileName)
```

AST · строки 1007–1028

```
1009 Объявляет — Alembic::AbcCoreFactory::IFactory::CoreType CompressionType = Alembic::AbcCoreFactory::IFactory::kUnknown;
1011 Вызывает Factory.setPolicy(Alembic::Abc::ErrorHandler::kQuietNoopPolicy)
1012 Вызывает Factory.setOgawaNumStreams(12)
1015 Записывает в Archive значение Factory.getArchive(TCHAR_TO_UTF8(*FileName), CompressionType)
1016 Если (!Archive.valid())
1018   Вызывает UE_LOGF(LogAlembicHairImporter, Warning, "Failed to open %ls: Not a valid Alembic file.", *FileName)
1019   Завершает вызов без значения
1023 Записывает в TopObject значение Alembic::Abc::IObject(Archive, Alembic::Abc::kTop)
1024 Если (!TopObject.valid())
1026   Вызывает UE_LOGF(LogAlembicHairImporter, Warning, "Failed to import %ls: Root not is not valid.", *FileName)
```

<a id="sym-405316"></a>

## FAbcPimpl::IsValid

Plugins/Importers/AlembicHairImporter/Source/AlembicHairTranslator/Private/AlembicHairTranslator.cpp, строка 1030 · function

```
bool FAbcPimpl::IsValid() const
```

Возвращает результат TopObject.valid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1030–1033

```
1032 Возвращает TopObject.valid()
```

<a id="sym-405317"></a>

## FAlembicHairTranslator::BeginTranslation

Plugins/Importers/AlembicHairImporter/Source/AlembicHairTranslator/Private/AlembicHairTranslator.cpp, строка 1040 · function

```
bool FAlembicHairTranslator::BeginTranslation(const FString & FileName)
```

AST · строки 1040–1044

```
1042 Записывает в Abc значение new FAbcPimpl(FileName)
1043 Возвращает Abc->IsValid()
```

<a id="sym-405318"></a>

## FAlembicHairTranslator::Translate

Plugins/Importers/AlembicHairImporter/Source/AlembicHairTranslator/Private/AlembicHairTranslator.cpp, строка 1046 · function

```
bool FAlembicHairTranslator::Translate(float FrameTime,FHairDescription & HairDescription,const struct FGroomConversionSettings & ConversionSettings)
```

AST · строки 1046–1059

```
1048 Если (!Abc || !Abc->IsValid())
1050   Возвращает false
1053 Объявляет — FMatrix ConversionMatrix = FScaleMatrix::Make(ConversionSettings.Scale) * FRotationMatrix::Make(FQuat::MakeFromEuler(ConversionSettings.Rotation));
1054 Объявляет — FMatrix ParentMatrix = FMatrix::Identity;
1055 Объявляет — const float StrandsWidthScale = FMath::Abs(ConversionSettings.Scale.X);
1056 Вызывает ParseObject(Abc->TopObject, FrameTime, HairDescription, ParentMatrix, ConversionMatrix, StrandsWidthScale, true, nullptr)
1058 Возвращает HairDescription.IsValid()
```

<a id="sym-405319"></a>

## FAlembicHairTranslator::EndTranslation

Plugins/Importers/AlembicHairImporter/Source/AlembicHairTranslator/Private/AlembicHairTranslator.cpp, строка 1061 · function

```
void FAlembicHairTranslator::EndTranslation()
```

AST · строки 1061–1065

```
1063 Операция — delete Abc
1064 Записывает в Abc значение nullptr
```

<a id="sym-405320"></a>

## FAlembicHairTranslator::FAlembicHairTranslator

Plugins/Importers/AlembicHairImporter/Source/AlembicHairTranslator/Private/AlembicHairTranslator.cpp, строка 1067 · function

```
FAlembicHairTranslator::FAlembicHairTranslator()
```

AST · строки 1067–1070

```
1068 Инициализирует — : Abc(nullptr)
1069 Пустое тело функции.
```

<a id="sym-405321"></a>

## FAlembicHairTranslator::~FAlembicHairTranslator

Plugins/Importers/AlembicHairImporter/Source/AlembicHairTranslator/Private/AlembicHairTranslator.cpp, строка 1073 · function

```
FAlembicHairTranslator::~FAlembicHairTranslator()
```

Передаёт управление EndTranslation без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1073–1076

```
1075 Вызывает EndTranslation()
```

<a id="sym-405322"></a>

## ValidateObject

Plugins/Importers/AlembicHairImporter/Source/AlembicHairTranslator/Private/AlembicHairTranslator.cpp, строка 1078 · function

```
void ValidateObject(const Alembic::Abc::IObject & InObject,bool & bHasGeometry,int32 & NumCurves)
```

AST · строки 1078–1105

```
1080 Если (!InObject)
1082   Завершает вызов без значения
1088 Объявляет — Alembic::AbcCoreAbstract::ObjectHeader Header = InObject.getHeader();
1089 Объявляет — const Alembic::Abc::MetaData ObjectMetaData = InObject.getMetaData();
1090 Объявляет — const uint32 NumChildren = InObject.getNumChildren();
1092 Если (Alembic::AbcGeom::ICurves::matches(ObjectMetaData))
1094   Операция — ++NumCurves
1096 Иначе
1096   Если (Alembic::AbcGeom::IPolyMesh::matches(ObjectMetaData))
1098     Записывает в bHasGeometry значение true
1101 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren && !bHasGeometry; ++ChildIndex)
1103   Вызывает ValidateObject(InObject.getChild(ChildIndex), bHasGeometry, NumCurves)
```

<a id="sym-405323"></a>

## FAlembicHairTranslator::CanTranslate

Plugins/Importers/AlembicHairImporter/Source/AlembicHairTranslator/Private/AlembicHairTranslator.cpp, строка 1107 · function

```
bool FAlembicHairTranslator::CanTranslate(const FString & FilePath)
```

AST · строки 1107–1145

```
1109 Если (!IsFileExtensionSupported(FPaths::GetExtension(FilePath)))
1111   Возвращает false
1115 Объявляет — Alembic::AbcCoreFactory::IFactory Factory;
1116 Объявляет — Alembic::AbcCoreFactory::IFactory::CoreType CompressionType = Alembic::AbcCoreFactory::IFactory::kUnknown;
1118 Объявляет — Alembic::Abc::IArchive Archive;
1120 Объявляет — Alembic::Abc::IObject TopObject;
1122 Вызывает Factory.setPolicy(Alembic::Abc::ErrorHandler::kQuietNoopPolicy)
1123 Вызывает Factory.setOgawaNumStreams(12)
1126 Записывает в Archive значение Factory.getArchive(TCHAR_TO_UTF8(*FilePath), CompressionType)
1127 Если (!Archive.valid())
1129   Возвращает false
1133 Записывает в TopObject значение Alembic::Abc::IObject(Archive, Alembic::Abc::kTop)
1134 Если (!TopObject.valid())
1136   Возвращает false
1139 Объявляет — bool bHasGeometry = false;
1140 Объявляет — int32 NumCurves = 0;
1142 Вызывает ValidateObject(TopObject, bHasGeometry, NumCurves)
1144 Возвращает !bHasGeometry && NumCurves > 0
```

<a id="sym-405324"></a>

## FAlembicHairTranslator::IsFileExtensionSupported

Plugins/Importers/AlembicHairImporter/Source/AlembicHairTranslator/Private/AlembicHairTranslator.cpp, строка 1147 · function

```
bool FAlembicHairTranslator::IsFileExtensionSupported(const FString & FileExtension) const
```

AST · строки 1147–1150

```
1149 Возвращает GetSupportedFormat().StartsWith(FileExtension)
```

<a id="sym-405325"></a>

## FAlembicHairTranslator::GetSupportedFormat

Plugins/Importers/AlembicHairImporter/Source/AlembicHairTranslator/Private/AlembicHairTranslator.cpp, строка 1152 · function

```
FString FAlembicHairTranslator::GetSupportedFormat() const
```

Возвращает результат TEXT с аргументами "abc;Alembic hair strands file". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1152–1155

```
1154 Возвращает TEXT("abc;Alembic hair strands file")
```

<a id="sym-405326"></a>

## FAlembicHairTranslator::FAlembicHairTranslator

Plugins/Importers/AlembicHairImporter/Source/AlembicHairTranslator/Private/AlembicHairTranslator.h, строка 13 · prototype

```
FAlembicHairTranslator::FAlembicHairTranslator()
```

[Разбор связанной реализации](symbols-0406.md#sym-405320)

<a id="sym-405327"></a>

## FAlembicHairTranslator::~FAlembicHairTranslator

Plugins/Importers/AlembicHairImporter/Source/AlembicHairTranslator/Private/AlembicHairTranslator.h, строка 14 · prototype

```
FAlembicHairTranslator::~FAlembicHairTranslator()
```

[Разбор связанной реализации](symbols-0406.md#sym-405321)

<a id="sym-405328"></a>

## FAlembicHairTranslator::Translate

Plugins/Importers/AlembicHairImporter/Source/AlembicHairTranslator/Private/AlembicHairTranslator.h, строка 16 · prototype

```
bool FAlembicHairTranslator::Translate(const FString & FilePath,FHairDescription & OutHairDescription,const FGroomConversionSettings & ConversionSettings)
```

[Разбор связанной реализации](symbols-0406.md#sym-405313)

<a id="sym-405329"></a>

## FAlembicHairTranslator::CanTranslate

Plugins/Importers/AlembicHairImporter/Source/AlembicHairTranslator/Private/AlembicHairTranslator.h, строка 17 · prototype

```
bool FAlembicHairTranslator::CanTranslate(const FString & FilePath)
```

[Разбор связанной реализации](symbols-0406.md#sym-405323)

<a id="sym-405330"></a>

## FAlembicHairTranslator::IsFileExtensionSupported

Plugins/Importers/AlembicHairImporter/Source/AlembicHairTranslator/Private/AlembicHairTranslator.h, строка 18 · prototype

```
bool FAlembicHairTranslator::IsFileExtensionSupported(const FString & FileExtension) const
```

[Разбор связанной реализации](symbols-0406.md#sym-405324)

<a id="sym-405331"></a>

## FAlembicHairTranslator::GetSupportedFormat

Plugins/Importers/AlembicHairImporter/Source/AlembicHairTranslator/Private/AlembicHairTranslator.h, строка 19 · prototype

```
FString FAlembicHairTranslator::GetSupportedFormat() const
```

[Разбор связанной реализации](symbols-0406.md#sym-405325)

<a id="sym-405332"></a>

## FAlembicHairTranslator::Translate

Plugins/Importers/AlembicHairImporter/Source/AlembicHairTranslator/Private/AlembicHairTranslator.h, строка 21 · prototype

```
bool FAlembicHairTranslator::Translate(const FString & FilePath,FHairDescription & OutHairDescription,const struct FGroomConversionSettings & ConversionSettings,FGroomAnimationInfo * OutAnimInfo)
```

[Разбор связанной реализации](symbols-0406.md#sym-405314)

<a id="sym-405333"></a>

## FAlembicHairTranslator::BeginTranslation

Plugins/Importers/AlembicHairImporter/Source/AlembicHairTranslator/Private/AlembicHairTranslator.h, строка 22 · prototype

```
bool FAlembicHairTranslator::BeginTranslation(const FString & FilePath)
```

[Разбор связанной реализации](symbols-0406.md#sym-405317)

<a id="sym-405334"></a>

## FAlembicHairTranslator::Translate

Plugins/Importers/AlembicHairImporter/Source/AlembicHairTranslator/Private/AlembicHairTranslator.h, строка 23 · prototype

```
bool FAlembicHairTranslator::Translate(float FrameTime,FHairDescription & OutHairDescription,const struct FGroomConversionSettings & ConversionSettings)
```

[Разбор связанной реализации](symbols-0406.md#sym-405318)

<a id="sym-405335"></a>

## FAlembicHairTranslator::EndTranslation

Plugins/Importers/AlembicHairImporter/Source/AlembicHairTranslator/Private/AlembicHairTranslator.h, строка 24 · prototype

```
void FAlembicHairTranslator::EndTranslation()
```

[Разбор связанной реализации](symbols-0406.md#sym-405319)

<a id="sym-405336"></a>

## IMPLEMENT_MODULE

Plugins/Importers/AlembicHairImporter/Source/AlembicHairTranslator/Private/AlembicHairTranslatorModule.cpp, строка 10 · prototype

```
IMPLEMENT_MODULE(FAlembicHairTranslatorModule,AlembicHairTranslatorModule)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-405337"></a>

## FAlembicHairTranslatorModule::StartupModule

Plugins/Importers/AlembicHairImporter/Source/AlembicHairTranslator/Private/AlembicHairTranslatorModule.cpp, строка 12 · function

```
void FAlembicHairTranslatorModule::StartupModule()
```

AST с фрагментами · строки 12–16

```
14 Вызывает LLM_SCOPE_BYTAG(GroomEditor)
15 Вызывает FGroomEditor::Get().RegisterHairTranslator<FAlembicHairTranslator>()
```

<a id="sym-405338"></a>

## FAlembicHairTranslatorModule::ShutdownModule

Plugins/Importers/AlembicHairImporter/Source/AlembicHairTranslator/Private/AlembicHairTranslatorModule.cpp, строка 18 · function

```
void FAlembicHairTranslatorModule::ShutdownModule()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-405339"></a>

## FAlembicHairTranslatorModule::StartupModule

Plugins/Importers/AlembicHairImporter/Source/AlembicHairTranslator/Private/AlembicHairTranslatorModule.h, строка 10 · prototype

```
void FAlembicHairTranslatorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0406.md#sym-405337)

<a id="sym-405340"></a>

## FAlembicHairTranslatorModule::ShutdownModule

Plugins/Importers/AlembicHairImporter/Source/AlembicHairTranslator/Private/AlembicHairTranslatorModule.h, строка 11 · prototype

```
void FAlembicHairTranslatorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0406.md#sym-405338)

<a id="sym-405341"></a>

## UAlembicImportFactory::PostInitProperties

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Classes/AlembicImportFactory.h, строка 35 · prototype

```
UE_API void UAlembicImportFactory::PostInitProperties()
```

[Разбор связанной реализации](symbols-0406.md#sym-405361)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-405342"></a>

## UAlembicImportFactory::GetDisplayName

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Classes/AlembicImportFactory.h, строка 39 · prototype

```
UE_API FText UAlembicImportFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0406.md#sym-405362)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-405343"></a>

## UAlembicImportFactory::DoesSupportClass

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Classes/AlembicImportFactory.h, строка 40 · prototype

```
UE_API bool UAlembicImportFactory::DoesSupportClass(UClass * Class)
```

[Разбор связанной реализации](symbols-0406.md#sym-405363)

<a id="sym-405344"></a>

## UAlembicImportFactory::ResolveSupportedClass

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Classes/AlembicImportFactory.h, строка 41 · prototype

```
UE_API UClass * UAlembicImportFactory::ResolveSupportedClass()
```

[Разбор связанной реализации](symbols-0406.md#sym-405364)

<a id="sym-405345"></a>

## UAlembicImportFactory::FactoryCanImport

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Classes/AlembicImportFactory.h, строка 42 · prototype

```
UE_API bool UAlembicImportFactory::FactoryCanImport(const FString & Filename)
```

[Разбор связанной реализации](symbols-0406.md#sym-405365)

<a id="sym-405346"></a>

## UAlembicImportFactory::FactoryCreateFile

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Classes/AlembicImportFactory.h, строка 43 · prototype

```
UE_API UObject * UAlembicImportFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Parms,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

[Разбор связанной реализации](symbols-0406.md#sym-405366)

<a id="sym-405347"></a>

## UAlembicImportFactory::CanReimport

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Classes/AlembicImportFactory.h, строка 47 · prototype

```
UE_API bool UAlembicImportFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

[Разбор связанной реализации](symbols-0406.md#sym-405375)

Комментарий исходника

```
~ Begin FReimportHandler Interface
```

<a id="sym-405348"></a>

## UAlembicImportFactory::SetReimportPaths

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Classes/AlembicImportFactory.h, строка 48 · prototype

```
UE_API void UAlembicImportFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

[Разбор связанной реализации](symbols-0406.md#sym-405376)

<a id="sym-405349"></a>

## UAlembicImportFactory::Reimport

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Classes/AlembicImportFactory.h, строка 49 · prototype

```
UE_API EReimportResult::Type UAlembicImportFactory::Reimport(UObject * Obj)
```

[Разбор связанной реализации](symbols-0406.md#sym-405377)

<a id="sym-405350"></a>

## UAlembicImportFactory::ShowImportOptionsWindow

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Classes/AlembicImportFactory.h, строка 51 · prototype

```
UE_API void UAlembicImportFactory::ShowImportOptionsWindow(TSharedPtr<SAlembicImportOptions> & Options,FString FilePath,const FAbcImporter & Importer)
```

[Разбор связанной реализации](symbols-0406.md#sym-405378)

<a id="sym-405351"></a>

## UAlembicImportFactory::GetPriority

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Classes/AlembicImportFactory.h, строка 53 · prototype

```
UE_API int32 UAlembicImportFactory::GetPriority() const
```

[Разбор связанной реализации](symbols-0406.md#sym-405387)

<a id="sym-405352"></a>

## UAlembicImportFactory::ImportStaticMesh

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Classes/AlembicImportFactory.h, строка 64 · prototype

```
UE_API TArray<UObject * > UAlembicImportFactory::ImportStaticMesh(FAbcImporter & Importer,UObject * InParent,EObjectFlags Flags)
```

[Разбор связанной реализации](symbols-0406.md#sym-405368)

Комментарий исходника

```
Imports a StaticMesh (using AbcImporter) from the Alembic File

@param Importer - AbcImporter instance
@param InParent - Parent for the StaticMesh
@param Flags - Creation Flags for the StaticMesh	
@return UObject*
```

<a id="sym-405353"></a>

## UAlembicImportFactory::ImportGeometryCache

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Classes/AlembicImportFactory.h, строка 74 · prototype

```
UE_API UObject * UAlembicImportFactory::ImportGeometryCache(FAbcImporter & Importer,UObject * InParent,EObjectFlags Flags)
```

[Разбор связанной реализации](symbols-0406.md#sym-405369)

Комментарий исходника

```
ImportGeometryCache

@param Importer - AbcImporter instance
@param InParent - Parent for the GeometryCache asset
@param Flags - Creation Flags for the GeometryCache asset
@return UObject*
```

<a id="sym-405354"></a>

## UAlembicImportFactory::ImportSkeletalMesh

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Classes/AlembicImportFactory.h, строка 84 · prototype

```
UE_API TArray<UObject * > UAlembicImportFactory::ImportSkeletalMesh(FAbcImporter & Importer,UObject * InParent,EObjectFlags Flags)
```

[Разбор связанной реализации](symbols-0406.md#sym-405370)

Комментарий исходника

```
ImportGeometryCache

@param Importer - AbcImporter instance
@param InParent - Parent for the GeometryCache asset
@param Flags - Creation Flags for the GeometryCache asset
@return UObject*
```

<a id="sym-405355"></a>

## UAlembicImportFactory::ReimportStaticMesh

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Classes/AlembicImportFactory.h, строка 92 · prototype

```
UE_API EReimportResult::Type UAlembicImportFactory::ReimportStaticMesh(UStaticMesh * Mesh)
```

[Разбор связанной реализации](symbols-0406.md#sym-405386)

Комментарий исходника

```
ReimportStaticMesh

@param Mesh - Static mesh instance to re import
@return EReimportResult::Type
```

<a id="sym-405356"></a>

## UAlembicImportFactory::ReimportGeometryCache

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Classes/AlembicImportFactory.h, строка 100 · prototype

```
UE_API EReimportResult::Type UAlembicImportFactory::ReimportGeometryCache(UGeometryCache * Cache)
```

[Разбор связанной реализации](symbols-0406.md#sym-405379)

Комментарий исходника

```
ReimportGeometryCache

@param Cache - Geometry cache instance to re import
@return EReimportResult::Type
```

<a id="sym-405357"></a>

## UAlembicImportFactory::ReimportSkeletalMesh

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Classes/AlembicImportFactory.h, строка 108 · prototype

```
UE_API EReimportResult::Type UAlembicImportFactory::ReimportSkeletalMesh(USkeletalMesh * SkeletalMesh)
```

[Разбор связанной реализации](symbols-0406.md#sym-405380)

Комментарий исходника

```
ReimportGeometryCache

@param Cache - Geometry cache instance to re import
@return EReimportResult::Type
```

<a id="sym-405358"></a>

## UAlembicImportFactory::PopulateOptionsWithImportData

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Classes/AlembicImportFactory.h, строка 110 · prototype

```
UE_API void UAlembicImportFactory::PopulateOptionsWithImportData(UAbcAssetImportData * ImportData)
```

[Разбор связанной реализации](symbols-0406.md#sym-405385)

<a id="sym-405359"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/AlembicImportFactory.cpp, строка 35 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAlembic,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-405360"></a>

## UAlembicImportFactory::UAlembicImportFactory

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/AlembicImportFactory.cpp, строка 37 · function

```
UAlembicImportFactory::UAlembicImportFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 37–50

```
38 Инициализирует — : Super(ObjectInitializer)
40 Записывает в bCreateNew значение false
41 Записывает в bEditAfterNew значение true
42 Записывает в SupportedClass значение nullptr
44 Записывает в bEditorImport значение true
45 Записывает в bText значение false
47 Записывает в bShowOption значение true
49 Вызывает Formats.Add(TEXT("abc;Alembic"))
```

<a id="sym-405361"></a>

## UAlembicImportFactory::PostInitProperties

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/AlembicImportFactory.cpp, строка 52 · function

```
void UAlembicImportFactory::PostInitProperties()
```

AST · строки 52–56

```
54 Вызывает Super::PostInitProperties()
55 Записывает в ImportSettings значение UAbcImportSettings::Get()
```

<a id="sym-405362"></a>

## UAlembicImportFactory::GetDisplayName

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/AlembicImportFactory.cpp, строка 58 · function

```
FText UAlembicImportFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AlembicImportFactoryDescription", "Alembic". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает LOCTEXT("AlembicImportFactoryDescription", "Alembic")
```

<a id="sym-405363"></a>

## UAlembicImportFactory::DoesSupportClass

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/AlembicImportFactory.cpp, строка 63 · function

```
bool UAlembicImportFactory::DoesSupportClass(UClass * Class)
```

AST · строки 63–66

```
65 Возвращает (Class == UStaticMesh::StaticClass() || Class == UGeometryCache::StaticClass() || Class == USkeletalMesh::StaticClass() || Class == UAnimSequence::StaticClass())
```

<a id="sym-405364"></a>

## UAlembicImportFactory::ResolveSupportedClass

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/AlembicImportFactory.cpp, строка 68 · function

```
UClass * UAlembicImportFactory::ResolveSupportedClass()
```

Возвращает результат UStaticMesh::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает UStaticMesh::StaticClass()
```

<a id="sym-405365"></a>

## UAlembicImportFactory::FactoryCanImport

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/AlembicImportFactory.cpp, строка 73 · function

```
bool UAlembicImportFactory::FactoryCanImport(const FString & Filename)
```

AST · строки 73–77

```
75 Объявляет — const FString Extension = FPaths::GetExtension(Filename);
76 Возвращает FPaths::GetExtension(Filename) == TEXT("abc")
```

<a id="sym-405366"></a>

## UAlembicImportFactory::FactoryCreateFile

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/AlembicImportFactory.cpp, строка 79 · function

```
UObject * UAlembicImportFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Parms,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

AST · строки 79–249

```
81 Объявляет — const bool bIsUnattended = (IsAutomatedImport() || FApp::IsUnattended() || IsRunningCommandlet() || GIsRunningUnattendedScript);
85 Записывает в bShowOption значение !bIsUnattended
88 Если (InParent != nullptr)
90   Объявляет — UObject* ExistingObject = StaticFindObject(UObject::StaticClass(), InParent, *InName.ToString());
92   Если (ExistingObject)
95     Объявляет — FReimportHandler* ReimportHandler = this;
96     Объявляет — TArray<FString> Filenames;
97     Вызывает Filenames.Add(UFactory::CurrentFilename)
99     Вызывает FReimportManager::Instance()->UpdateReimportPaths(ExistingObject, Filenames)
101     Объявляет — const bool bIsAutomated = bIsUnattended;
102     Объявляет — const bool bShowNotification = !bIsAutomated;
103     Объявляет — const bool bAskForNewFileIfMissing = true;
104     Объявляет — const FString PreferredReimportFile;
105     Объявляет — const int32 SourceFileIndex = INDEX_NONE;
106     Объявляет — const bool bForceNewFile = false;
107     Вызывает FReimportManager::Instance()->Reimport( ExistingObject, bAskForNewFileIfMissing, bShowNotification, PreferredReimportFile, ReimportHandler, SourceFileIndex, bForceNewFile, bIsAutomated)
116     Возвращает ExistingObject
120 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPreImport(this, InClass, InParent, InName, TEXT("ABC"))
123 Объявляет — UAbcImportSettings* ScriptedSettings = AssetImportTask ? Cast<UAbcImportSettings>(AssetImportTask->Options) : nullptr;
124 Если (ScriptedSettings)
126   Записывает в ImportSettings значение ScriptedSettings
129 Объявляет — FAbcImporter Importer;
130 Объявляет — EAbcImportError ErrorCode = Importer.OpenAbcFileForImport(Filename);
131 Записывает в ImportSettings->bReimport значение false
132 Вызывает AdditionalImportedObjects.Empty()
135 Объявляет — FText ImportingText = FText::Format(LOCTEXT("AbcFactoryImporting", "Importing {0}.abc"), FText::FromName(InName));
136 Объявляет — const FString& PageName = ImportingText.ToString();
138 Если (ErrorCode != AbcImportError_NoError)
140   Вызывает FAbcImportLogger::OutputMessages(PageName)
143   Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, nullptr)
144   Возвращает nullptr
147 Если (ImportSettings == UAbcImportSettings::Get())
150   Записывает в ImportSettings->SamplingSettings.FrameStart значение 0
151   Записывает в ImportSettings->SamplingSettings.FrameEnd значение Importer.GetEndFrameIndex()
153 Иначе
156   Если (ImportSettings->SamplingSettings.FrameEnd == 0)
158     Записывает в ImportSettings->SamplingSettings.FrameEnd значение Importer.GetEndFrameIndex()
162 Записывает в bOutOperationCanceled значение false
164 Если (bShowOption)
166   Объявляет — TSharedPtr<SAlembicImportOptions> Options;
167   Вызывает ShowImportOptionsWindow(Options, UFactory::CurrentFilename, Importer)
169   Записывает в bOutOperationCanceled значение !Options->ShouldImport()
173 Объявляет — TArray<UObject*> ResultAssets;
174 Если (!bOutOperationCanceled)
176   Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPreImport(this, InClass, InParent, InName, TEXT("ABC"))
178   Объявляет — int32 NumThreads = 1;
179   Если (FPlatformProcess::SupportsMultithreading())
181     Записывает в NumThreads значение FPlatformMisc::NumberOfCores()
185   Записывает в ErrorCode значение Importer.ImportTrackData(NumThreads, ImportSettings)
187   Если (ErrorCode != AbcImportError_NoError)
190     Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, nullptr)
191     Вызывает FAbcImportLogger::OutputMessages(PageName)
192     Возвращает nullptr
194   Иначе
196     Объявляет — static bool bGeometryCacheAllowed = []() -> bool { IAssetTools& AssetTools = FAssetToolsModule::GetModule().Get(); TSharedPtr<FPathPermissionList> AssetClassPermissionList = AssetTools.GetAssetClassPathPermissionList(EAssetClassAction::ImportAsset); if (AssetClassPermissionList && AssetClassPermissionList->HasFiltering()) { return AssetClassPermissionList->PassesFilter(TEXT("/Script/GeometryCache.GeometryCache")); } return true; }();
208     Если (ImportSettings->ImportType == EAlembicImportType::StaticMesh)
210       Объявляет — const TArray<UObject*> ResultStaticMeshes = ImportStaticMesh(Importer, InParent, Flags);
211       Вызывает ResultAssets.Append(ResultStaticMeshes)
213     Иначе
213       Если (bGeometryCacheAllowed && ImportSettings->ImportType == EAlembicImportType::GeometryCache)
215         Объявляет — UObject* GeometryCache = ImportGeometryCache(Importer, InParent, Flags);
216         Если (GeometryCache)
218           Вызывает ResultAssets.Add(GeometryCache)
221       Иначе
221         Если (ImportSettings->ImportType == EAlembicImportType::Skeletal)
223           Объявляет — TArray<UObject*> SkeletalMesh = ImportSkeletalMesh(Importer, InParent, Flags);
224           Вызывает ResultAssets.Append(SkeletalMesh)
228   Вызывает AdditionalImportedObjects.Reserve(ResultAssets.Num())
229   Перебор — for (UObject* Object : ResultAssets)
231     Если (Object)
233       Вызывает FAssetRegistryModule::AssetCreated(Object)
234       Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, Object)
236       Если (!Object->GetOutermost()->IsDirty())
238         Вызывает Object->MarkPackageDirty()
239         Вызывает Object->PostEditChange()
241       Вызывает AdditionalImportedObjects.Add(Object)
245   Вызывает FAbcImportLogger::OutputMessages(PageName)
248 Возвращает (ResultAssets.Num() > 0) ? ResultAssets[0] : nullptr
```

<a id="sym-405367"></a>

## UAlembicImportFactory::FactoryCreateFile::__anon332498210102

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/AlembicImportFactory.cpp, строка 197 · function

```
bool UAlembicImportFactory::FactoryCreateFile::__anon332498210102()
```

Лямбда AST · строки 197–206

```
196 Захват лямбды — []
198 Объявляет — IAssetTools& AssetTools = FAssetToolsModule::GetModule().Get();
199 Объявляет — TSharedPtr<FPathPermissionList> AssetClassPermissionList = AssetTools.GetAssetClassPathPermissionList(EAssetClassAction::ImportAsset);
200 Если (AssetClassPermissionList && AssetClassPermissionList->HasFiltering())
202   Возвращает AssetClassPermissionList->PassesFilter(TEXT("/Script/GeometryCache.GeometryCache"))
205 Возвращает true
```

<a id="sym-405368"></a>

## UAlembicImportFactory::ImportStaticMesh

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/AlembicImportFactory.cpp, строка 251 · function

```
TArray<UObject * > UAlembicImportFactory::ImportStaticMesh(FAbcImporter & Importer,UObject * InParent,EObjectFlags Flags)
```

AST · строки 251–287

```
254 Вызывает FlushRenderingCommands()
256 Объявляет — TArray<UObject*> Objects;
258 Объявляет — const uint32 NumMeshes = Importer.GetNumMeshTracks();
260 Если (NumMeshes > 0)
262   Объявляет — const TArray<UStaticMesh*>& StaticMeshes = Importer.ImportAsStaticMesh(InParent, Flags);
264   Перебор — for (UStaticMesh* StaticMesh : StaticMeshes)
266     Если (StaticMesh)
269       Если (!StaticMesh->GetAssetImportData() || !StaticMesh->GetAssetImportData()->IsA<UAbcAssetImportData>())
271         Вызывает StaticMesh->SetAssetImportData(NewObject<UAbcAssetImportData>(StaticMesh))
273       Вызывает StaticMesh->GetAssetImportData()->Update(UFactory::CurrentFilename)
275       Объявляет — UAbcAssetImportData* AssetImportData = Cast<UAbcAssetImportData>(StaticMesh->GetAssetImportData());
276       Если (AssetImportData)
278         Вызывает Importer.UpdateAssetImportData(AssetImportData)
281       Вызывает Objects.Add(StaticMesh)
286 Возвращает Objects
```

<a id="sym-405369"></a>

## UAlembicImportFactory::ImportGeometryCache

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/AlembicImportFactory.cpp, строка 289 · function

```
UObject * UAlembicImportFactory::ImportGeometryCache(FAbcImporter & Importer,UObject * InParent,EObjectFlags Flags)
```

AST · строки 289–325

```
292 Вызывает FlushRenderingCommands()
294 Объявляет — const uint32 NumMeshes = Importer.GetNumMeshTracks();
296 Если (NumMeshes > 0)
298   Объявляет — UGeometryCache* GeometryCache = Importer.ImportAsGeometryCache(InParent, Flags);
300   Если (!GeometryCache)
302     Возвращает nullptr
306   Если (!GeometryCache->AssetImportData || !GeometryCache->AssetImportData->IsA<UAbcAssetImportData>())
308     Записывает в GeometryCache->AssetImportData значение NewObject<UAbcAssetImportData>(GeometryCache)
310   Вызывает GeometryCache->AssetImportData->Update(UFactory::CurrentFilename)
311   Объявляет — UAbcAssetImportData* AssetImportData = Cast<UAbcAssetImportData>(GeometryCache->AssetImportData);
312   Если (AssetImportData)
314     Вызывает Importer.UpdateAssetImportData(AssetImportData)
317   Возвращает GeometryCache
319 Иначе
322   Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, nullptr)
323   Возвращает nullptr
```

<a id="sym-405370"></a>

## UAlembicImportFactory::ImportSkeletalMesh

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/AlembicImportFactory.cpp, строка 327 · function

```
TArray<UObject * > UAlembicImportFactory::ImportSkeletalMesh(FAbcImporter & Importer,UObject * InParent,EObjectFlags Flags)
```

AST · строки 327–393

```
330 Вызывает FlushRenderingCommands()
332 Объявляет — const uint32 NumMeshes = Importer.GetNumMeshTracks();
334 Если (NumMeshes > 0)
336   Объявляет — TArray<UObject*> GeneratedObjects = Importer.ImportAsSkeletalMesh(InParent, Flags);
338   Если (!GeneratedObjects.Num())
340     Возвращает {}
343   Объявляет — USkeletalMesh* SkeletalMesh = [&GeneratedObjects]() { UObject** FoundObject = GeneratedObjects.FindByPredicate([](UObject* Object) { return Object->IsA<USkeletalMesh>(); }); return FoundObject ? CastChecked<USkeletalMesh>(*FoundObject) : nullptr; }();
349   Если (SkeletalMesh)
352     Если (!SkeletalMesh->GetAssetImportData() || !SkeletalMesh->GetAssetImportData()->IsA<UAbcAssetImportData>())
354       Вызывает SkeletalMesh->SetAssetImportData(NewObject<UAbcAssetImportData>(SkeletalMesh))
356     Вызывает SkeletalMesh->GetAssetImportData()->Update(UFactory::CurrentFilename)
357     Объявляет — UAbcAssetImportData* AssetImportData = Cast<UAbcAssetImportData>(SkeletalMesh->GetAssetImportData());
358     Если (AssetImportData)
360       Вызывает Importer.UpdateAssetImportData(AssetImportData)
364   Объявляет — UAnimSequence* AnimSequence = [&GeneratedObjects]() { UObject** FoundObject = GeneratedObjects.FindByPredicate([](UObject* Object) { return Object->IsA<UAnimSequence>(); }); return FoundObject ? CastChecked<UAnimSequence>(*FoundObject) : nullptr; }();
370   Если (AnimSequence)
373     Если (!AnimSequence->AssetImportData || !AnimSequence->AssetImportData->IsA<UAbcAssetImportData>())
375       Записывает в AnimSequence->AssetImportData значение NewObject<UAbcAssetImportData>(AnimSequence)
377     Вызывает AnimSequence->AssetImportData->Update(UFactory::CurrentFilename)
378     Объявляет — UAbcAssetImportData* AssetImportData = Cast<UAbcAssetImportData>(AnimSequence->AssetImportData);
379     Если (AssetImportData)
381       Вызывает Importer.UpdateAssetImportData(AssetImportData)
385   Возвращает GeneratedObjects
387 Иначе
390   Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, nullptr)
391   Возвращает {}
```

<a id="sym-405371"></a>

## UAlembicImportFactory::ImportSkeletalMesh::__anon332498210202

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/AlembicImportFactory.cpp, строка 344 · function

```
UAlembicImportFactory::ImportSkeletalMesh::__anon332498210202()
```

Лямбда AST · строки 344–347

```
343 Захват лямбды — [&GeneratedObjects]
345 Объявляет — UObject** FoundObject = GeneratedObjects.FindByPredicate([](UObject* Object) { return Object->IsA<USkeletalMesh>(); });
346 Возвращает FoundObject ? CastChecked<USkeletalMesh>(*FoundObject) : nullptr
```

<a id="sym-405372"></a>

## UAlembicImportFactory::ImportSkeletalMesh::__anon332498210202::__anon332498210302

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/AlembicImportFactory.cpp, строка 345 · function

```
UAlembicImportFactory::ImportSkeletalMesh::__anon332498210202::__anon332498210302(UObject* Object)
```

Лямбда AST · строки 345–345

```
345 Захват лямбды — []
345 Возвращает Object->IsA<USkeletalMesh>()
```

<a id="sym-405373"></a>

## UAlembicImportFactory::ImportSkeletalMesh::__anon332498210402

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/AlembicImportFactory.cpp, строка 365 · function

```
UAlembicImportFactory::ImportSkeletalMesh::__anon332498210402()
```

Лямбда AST · строки 365–368

```
364 Захват лямбды — [&GeneratedObjects]
366 Объявляет — UObject** FoundObject = GeneratedObjects.FindByPredicate([](UObject* Object) { return Object->IsA<UAnimSequence>(); });
367 Возвращает FoundObject ? CastChecked<UAnimSequence>(*FoundObject) : nullptr
```

<a id="sym-405374"></a>

## UAlembicImportFactory::ImportSkeletalMesh::__anon332498210402::__anon332498210502

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/AlembicImportFactory.cpp, строка 366 · function

```
UAlembicImportFactory::ImportSkeletalMesh::__anon332498210402::__anon332498210502(UObject* Object)
```

Лямбда AST · строки 366–366

```
366 Захват лямбды — []
366 Возвращает Object->IsA<UAnimSequence>()
```

<a id="sym-405375"></a>

## UAlembicImportFactory::CanReimport

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/AlembicImportFactory.cpp, строка 395 · function

```
bool UAlembicImportFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

AST · строки 395–428

```
397 Объявляет — UAssetImportData* ImportData = nullptr;
398 Если (Obj->GetClass() == UStaticMesh::StaticClass())
400   Объявляет — UStaticMesh* Mesh = Cast<UStaticMesh>(Obj);
401   Записывает в ImportData значение Mesh->GetAssetImportData()
403 Иначе
403   Если (Obj->GetClass() == UGeometryCache::StaticClass())
405     Объявляет — UGeometryCache* Cache = Cast<UGeometryCache>(Obj);
406     Записывает в ImportData значение Cache->AssetImportData
408   Иначе
408     Если (Obj->GetClass() == USkeletalMesh::StaticClass())
410       Объявляет — USkeletalMesh* Cache = Cast<USkeletalMesh>(Obj);
411       Записывает в ImportData значение Cache->GetAssetImportData()
413     Иначе
413       Если (Obj->GetClass() == UAnimSequence::StaticClass())
415         Объявляет — UAnimSequence* Cache = Cast<UAnimSequence>(Obj);
416         Записывает в ImportData значение Cache->AssetImportData
419 Если (ImportData)
421   Если (FPaths::GetExtension(ImportData->GetFirstFilename()) == TEXT("abc") || ( Obj->GetClass() == UAnimSequence::StaticClass() && ImportData->GetFirstFilename().IsEmpty()))
423     Вызывает ImportData->ExtractFilenames(OutFilenames)
424     Возвращает true
427 Возвращает false
```

<a id="sym-405376"></a>

## UAlembicImportFactory::SetReimportPaths

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/AlembicImportFactory.cpp, строка 430 · function

```
void UAlembicImportFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

AST · строки 430–455

```
432 Объявляет — UStaticMesh* Mesh = Cast<UStaticMesh>(Obj);
433 Если (Mesh && Mesh->GetAssetImportData() && ensure(NewReimportPaths.Num() == 1))
435   Вызывает Mesh->GetAssetImportData()->UpdateFilenameOnly(NewReimportPaths[0])
438 Объявляет — USkeletalMesh* SkeletalMesh = Cast<USkeletalMesh>(Obj);
439 Если (SkeletalMesh && SkeletalMesh->GetAssetImportData() && ensure(NewReimportPaths.Num() == 1))
441   Вызывает SkeletalMesh->GetAssetImportData()->UpdateFilenameOnly(NewReimportPaths[0])
444 Объявляет — UAnimSequence* Sequence = Cast<UAnimSequence>(Obj);
445 Если (Sequence && Sequence->AssetImportData && ensure(NewReimportPaths.Num() == 1))
447   Вызывает Sequence->AssetImportData->UpdateFilenameOnly(NewReimportPaths[0])
450 Объявляет — UGeometryCache* GeometryCache = Cast<UGeometryCache>(Obj);
451 Если (GeometryCache && GeometryCache->AssetImportData && ensure(NewReimportPaths.Num() == 1))
453   Вызывает GeometryCache->AssetImportData->UpdateFilenameOnly(NewReimportPaths[0])
```

<a id="sym-405377"></a>

## UAlembicImportFactory::Reimport

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/AlembicImportFactory.cpp, строка 457 · function

```
EReimportResult::Type UAlembicImportFactory::Reimport(UObject * Obj)
```

AST · строки 457–585

```
459 Записывает в ImportSettings->bReimport значение true
461 Объявляет — const bool bIsUnattended = (IsAutomatedImport() || FApp::IsUnattended() || IsRunningCommandlet() || GIsRunningUnattendedScript);
465 Записывает в bShowOption значение !bIsUnattended
467 Объявляет — FText ReimportingText = FText::Format(LOCTEXT("AbcFactoryReimporting", "Reimporting {0}.abc"), FText::FromString(Obj->GetName()));
468 Объявляет — const FString& PageName = ReimportingText.ToString();
469 Если (Obj->GetClass() == UStaticMesh::StaticClass())
471   Объявляет — UStaticMesh* Mesh = Cast<UStaticMesh>(Obj);
472   Если (!Mesh)
474     Возвращает EReimportResult::Failed
477   Записывает в CurrentFilename значение Mesh->GetAssetImportData()->GetFirstFilename()
480   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->CloseAllEditorsForAsset(Mesh)
482   Объявляет — EReimportResult::Type Result = ReimportStaticMesh(Mesh);
483   Вызывает FAbcImportLogger::OutputMessages(PageName)
485   Возвращает Result
487 Иначе
487   Если (Obj->GetClass() == UGeometryCache::StaticClass())
489     Объявляет — UGeometryCache* GeometryCache = Cast<UGeometryCache>(Obj);
490     Если (!GeometryCache)
492       Возвращает EReimportResult::Failed
495     Записывает в CurrentFilename значение GeometryCache->AssetImportData->GetFirstFilename()
497     Объявляет — EReimportResult::Type Result = ReimportGeometryCache(GeometryCache);
499     Если (GeometryCache->GetOuter())
501       Вызывает GeometryCache->GetOuter()->MarkPackageDirty()
503     Иначе
505       Вызывает GeometryCache->MarkPackageDirty()
509     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->CloseAllEditorsForAsset(GeometryCache)
511     Вызывает FAbcImportLogger::OutputMessages(PageName)
512     Возвращает Result
514   Иначе
514     Если (Obj->GetClass() == USkeletalMesh::StaticClass())
516       Объявляет — USkeletalMesh* SkeletalMesh = Cast<USkeletalMesh>(Obj);
517       Если (!SkeletalMesh)
519         Возвращает EReimportResult::Failed
522       Записывает в CurrentFilename значение SkeletalMesh->GetAssetImportData()->GetFirstFilename()
524       Объявляет — EReimportResult::Type Result = ReimportSkeletalMesh(SkeletalMesh);
526       Если (SkeletalMesh->GetOuter())
528         Вызывает SkeletalMesh->GetOuter()->MarkPackageDirty()
530       Иначе
532         Вызывает SkeletalMesh->MarkPackageDirty()
536       Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->CloseAllEditorsForAsset(SkeletalMesh)
538       Вызывает FAbcImportLogger::OutputMessages(PageName)
539       Возвращает Result
541     Иначе
541       Если (Obj->GetClass() == UAnimSequence::StaticClass())
543         Объявляет — UAnimSequence* AnimSequence = Cast<UAnimSequence>(Obj);
544         Если (!AnimSequence)
546           Возвращает EReimportResult::Failed
549         Записывает в CurrentFilename значение AnimSequence->AssetImportData->GetFirstFilename()
550         Объявляет — USkeletalMesh* SkeletalMesh = nullptr;
551         Цикл — for (TObjectIterator<USkeletalMesh> It; It; ++It)
554           Если (It->GetSkeleton() == AnimSequence->GetSkeleton())
556             Записывает в SkeletalMesh значение *It
557             Выходит из ближайшего цикла или switch — break;
561         Если (!SkeletalMesh)
563           Возвращает EReimportResult::Failed
567         Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->CloseAllEditorsForAsset(AnimSequence)
569         Объявляет — EReimportResult::Type Result = ReimportSkeletalMesh(SkeletalMesh);
571         Если (SkeletalMesh->GetOuter())
573           Вызывает SkeletalMesh->GetOuter()->MarkPackageDirty()
575         Иначе
577           Вызывает SkeletalMesh->MarkPackageDirty()
580         Вызывает FAbcImportLogger::OutputMessages(PageName)
581         Возвращает Result
584 Возвращает EReimportResult::Failed
```

<a id="sym-405378"></a>

## UAlembicImportFactory::ShowImportOptionsWindow

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/AlembicImportFactory.cpp, строка 587 · function

```
void UAlembicImportFactory::ShowImportOptionsWindow(TSharedPtr<SAlembicImportOptions> & Options,FString FilePath,const FAbcImporter & Importer)
```

AST · строки 587–614

```
590 Объявляет — const float WindowHeight = 500.f + FMath::Clamp(Importer.GetPolyMeshes().Num() * 16.f, 0.f, 250.f);
592 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(LOCTEXT("WindowTitle", "Alembic Cache Import Options")) .ClientSize(FVector2D(522.f, WindowHeight));
596 Вызывает Window->SetContent ( SAssignNew(Options, SAlembicImportOptions).WidgetWindow(Window) .ImportSettings(ImportSettings) .WidgetWindow(Window) .PolyMeshes(Importer.GetPolyMeshes()) .FullPath(FText::FromString(FilePath)) )
605 Объявляет — TSharedPtr<SWindow> ParentWindow;
607 Если (FModuleManager::Get().IsModuleLoaded("MainFrame"))
609   Объявляет — IMainFrameModule& MainFrame = FModuleManager::LoadModuleChecked<IMainFrameModule>("MainFrame");
610   Записывает в ParentWindow значение MainFrame.GetParentWindow()
613 Вызывает FSlateApplication::Get().AddModalWindow(Window, ParentWindow, false)
```

<a id="sym-405379"></a>

## UAlembicImportFactory::ReimportGeometryCache

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/AlembicImportFactory.cpp, строка 616 · function

```
EReimportResult::Type UAlembicImportFactory::ReimportGeometryCache(UGeometryCache * Cache)
```

AST · строки 616–703

```
619 Если (IFileManager::Get().FileSize(*CurrentFilename) == INDEX_NONE)
621   Возвращает EReimportResult::Failed
624 Объявляет — FAbcImporter Importer;
625 Объявляет — EAbcImportError ErrorCode = Importer.OpenAbcFileForImport(CurrentFilename);
627 Если (ErrorCode != AbcImportError_NoError)
630   Возвращает EReimportResult::Failed
633 Записывает в ImportSettings->ImportType значение EAlembicImportType::GeometryCache
634 Записывает в ImportSettings->SamplingSettings.FrameStart значение 0
635 Записывает в ImportSettings->SamplingSettings.FrameEnd значение Importer.GetEndFrameIndex()
637 Если (Cache->AssetImportData && Cache->AssetImportData->IsA<UAbcAssetImportData>())
639   Объявляет — UAbcAssetImportData* ImportData = Cast<UAbcAssetImportData>(Cache->AssetImportData);
640   Вызывает PopulateOptionsWithImportData(ImportData)
641   Вызывает Importer.RetrieveAssetImportData(ImportData)
644 Если (bShowOption)
646   Объявляет — TSharedPtr<SAlembicImportOptions> Options;
647   Вызывает ShowImportOptionsWindow(Options, CurrentFilename, Importer)
649   Если (!Options->ShouldImport())
651     Возвращает EReimportResult::Cancelled
654 Иначе
656   Объявляет — UAbcImportSettings* ScriptedSettings = AssetImportTask ? Cast<UAbcImportSettings>(AssetImportTask->Options) : nullptr;
659   Если (ScriptedSettings)
661     Записывает в ImportSettings значение ScriptedSettings
665 Объявляет — int32 NumThreads = 1;
666 Если (FPlatformProcess::SupportsMultithreading())
668   Записывает в NumThreads значение FPlatformMisc::NumberOfCores()
672 Записывает в ErrorCode значение Importer.ImportTrackData(NumThreads, ImportSettings)
674 Если (ErrorCode != AbcImportError_NoError)
677   Возвращает EReimportResult::Failed
680 Объявляет — UGeometryCache* GeometryCache = Importer.ReimportAsGeometryCache(Cache);
682 Если (!GeometryCache)
684   Возвращает EReimportResult::Failed
686 Иначе
689   Если (!GeometryCache->AssetImportData || !GeometryCache->AssetImportData->IsA<UAbcAssetImportData>())
691     Записывает в GeometryCache->AssetImportData значение NewObject<UAbcAssetImportData>(GeometryCache)
694   Вызывает GeometryCache->AssetImportData->Update(CurrentFilename)
695   Объявляет — UAbcAssetImportData* AssetImportData = Cast<UAbcAssetImportData>(GeometryCache->AssetImportData);
696   Если (AssetImportData)
698     Вызывает Importer.UpdateAssetImportData(AssetImportData)
702 Возвращает EReimportResult::Succeeded
```

<a id="sym-405380"></a>

## UAlembicImportFactory::ReimportSkeletalMesh

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/AlembicImportFactory.cpp, строка 705 · function

```
EReimportResult::Type UAlembicImportFactory::ReimportSkeletalMesh(USkeletalMesh * SkeletalMesh)
```

AST · строки 705–823

```
708 Если (IFileManager::Get().FileSize(*CurrentFilename) == INDEX_NONE)
710   Возвращает EReimportResult::Failed
713 Объявляет — FAbcImporter Importer;
714 Объявляет — EAbcImportError ErrorCode = Importer.OpenAbcFileForImport(CurrentFilename);
716 Если (ErrorCode != AbcImportError_NoError)
719   Возвращает EReimportResult::Failed
722 Если (SkeletalMesh->GetAssetImportData() && SkeletalMesh->GetAssetImportData()->IsA<UAbcAssetImportData>())
724   Объявляет — UAbcAssetImportData* ImportData = Cast<UAbcAssetImportData>(SkeletalMesh->GetAssetImportData());
725   Вызывает PopulateOptionsWithImportData(ImportData)
726   Вызывает Importer.RetrieveAssetImportData(ImportData)
729 Записывает в ImportSettings->ImportType значение EAlembicImportType::Skeletal
730 Записывает в ImportSettings->SamplingSettings.FrameStart значение 0
731 Записывает в ImportSettings->SamplingSettings.FrameEnd значение Importer.GetEndFrameIndex()
733 Если (bShowOption)
735   Объявляет — TSharedPtr<SAlembicImportOptions> Options;
736   Вызывает ShowImportOptionsWindow(Options, CurrentFilename, Importer)
738   Если (!Options->ShouldImport())
740     Возвращает EReimportResult::Cancelled
743 Иначе
745   Объявляет — UAbcImportSettings* ScriptedSettings = AssetImportTask ? Cast<UAbcImportSettings>(AssetImportTask->Options) : nullptr;
748   Если (ScriptedSettings)
750     Записывает в ImportSettings значение ScriptedSettings
754 Объявляет — int32 NumThreads = 1;
755 Если (FPlatformProcess::SupportsMultithreading())
757   Записывает в NumThreads значение FPlatformMisc::NumberOfCores()
761 Записывает в ErrorCode значение Importer.ImportTrackData(NumThreads, ImportSettings)
763 Если (ErrorCode != AbcImportError_NoError)
766   Возвращает EReimportResult::Failed
769 Объявляет — TArray<UObject*> ReimportedObjects = Importer.ReimportAsSkeletalMesh(SkeletalMesh);
770 Объявляет — USkeletalMesh* NewSkeletalMesh = [&ReimportedObjects]() { UObject** FoundObject = ReimportedObjects.FindByPredicate([](UObject* Object) { return Object->IsA<USkeletalMesh>(); }); return FoundObject ? CastChecked<USkeletalMesh>(*FoundObject) : nullptr; }();
776 Если (!NewSkeletalMesh)
778   Возвращает EReimportResult::Failed
780 Иначе
783   Если (!NewSkeletalMesh->GetAssetImportData() || !NewSkeletalMesh->GetAssetImportData()->IsA<UAbcAssetImportData>())
785     Вызывает NewSkeletalMesh->SetAssetImportData(NewObject<UAbcAssetImportData>(NewSkeletalMesh))
788   Вызывает NewSkeletalMesh->GetAssetImportData()->Update(CurrentFilename)
789   Объявляет — UAbcAssetImportData* AssetImportData = Cast<UAbcAssetImportData>(NewSkeletalMesh->GetAssetImportData());
790   Если (AssetImportData)
792     Вызывает Importer.UpdateAssetImportData(AssetImportData)
796 Объявляет — UAnimSequence* NewAnimSequence = [&ReimportedObjects]() { UObject** FoundObject = ReimportedObjects.FindByPredicate([](UObject* Object) { return Object->IsA<UAnimSequence>(); }); return FoundObject ? CastChecked<UAnimSequence>(*FoundObject) : nullptr; }();
802 Если (!NewAnimSequence)
804   Возвращает EReimportResult::Failed
806 Иначе
809   Если (!NewAnimSequence->AssetImportData || !NewAnimSequence->AssetImportData->IsA<UAbcAssetImportData>())
811     Записывает в NewAnimSequence->AssetImportData значение NewObject<UAbcAssetImportData>(NewAnimSequence)
814   Вызывает NewAnimSequence->AssetImportData->Update(CurrentFilename)
815   Объявляет — UAbcAssetImportData* AssetImportData = Cast<UAbcAssetImportData>(NewAnimSequence->AssetImportData);
816   Если (AssetImportData)
818     Вызывает Importer.UpdateAssetImportData(AssetImportData)
822 Возвращает EReimportResult::Succeeded
```

<a id="sym-405381"></a>

## UAlembicImportFactory::ReimportSkeletalMesh::__anon332498210602

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/AlembicImportFactory.cpp, строка 771 · function

```
UAlembicImportFactory::ReimportSkeletalMesh::__anon332498210602()
```

Лямбда AST · строки 771–774

```
770 Захват лямбды — [&ReimportedObjects]
772 Объявляет — UObject** FoundObject = ReimportedObjects.FindByPredicate([](UObject* Object) { return Object->IsA<USkeletalMesh>(); });
773 Возвращает FoundObject ? CastChecked<USkeletalMesh>(*FoundObject) : nullptr
```

<a id="sym-405382"></a>

## UAlembicImportFactory::ReimportSkeletalMesh::__anon332498210602::__anon332498210702

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/AlembicImportFactory.cpp, строка 772 · function

```
UAlembicImportFactory::ReimportSkeletalMesh::__anon332498210602::__anon332498210702(UObject* Object)
```

Лямбда AST · строки 772–772

```
772 Захват лямбды — []
772 Возвращает Object->IsA<USkeletalMesh>()
```

<a id="sym-405383"></a>

## UAlembicImportFactory::ReimportSkeletalMesh::__anon332498210802

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/AlembicImportFactory.cpp, строка 797 · function

```
UAlembicImportFactory::ReimportSkeletalMesh::__anon332498210802()
```

Лямбда AST · строки 797–800

```
796 Захват лямбды — [&ReimportedObjects]
798 Объявляет — UObject** FoundObject = ReimportedObjects.FindByPredicate([](UObject* Object) { return Object->IsA<UAnimSequence>(); });
799 Возвращает FoundObject ? CastChecked<UAnimSequence>(*FoundObject) : nullptr
```

<a id="sym-405384"></a>

## UAlembicImportFactory::ReimportSkeletalMesh::__anon332498210802::__anon332498210902

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/AlembicImportFactory.cpp, строка 798 · function

```
UAlembicImportFactory::ReimportSkeletalMesh::__anon332498210802::__anon332498210902(UObject* Object)
```

Лямбда AST · строки 798–798

```
798 Захват лямбды — []
798 Возвращает Object->IsA<UAnimSequence>()
```

<a id="sym-405385"></a>

## UAlembicImportFactory::PopulateOptionsWithImportData

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/AlembicImportFactory.cpp, строка 825 · function

```
void UAlembicImportFactory::PopulateOptionsWithImportData(UAbcAssetImportData * ImportData)
```

AST · строки 825–833

```
827 Записывает в ImportSettings->SamplingSettings значение ImportData->SamplingSettings
828 Записывает в ImportSettings->NormalGenerationSettings значение ImportData->NormalGenerationSettings
829 Записывает в ImportSettings->CompressionSettings значение ImportData->CompressionSettings
830 Записывает в ImportSettings->StaticMeshSettings значение ImportData->StaticMeshSettings
831 Записывает в ImportSettings->GeometryCacheSettings значение ImportData->GeometryCacheSettings
832 Записывает в ImportSettings->ConversionSettings значение ImportData->ConversionSettings
```

<a id="sym-405386"></a>

## UAlembicImportFactory::ReimportStaticMesh

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/AlembicImportFactory.cpp, строка 835 · function

```
EReimportResult::Type UAlembicImportFactory::ReimportStaticMesh(UStaticMesh * Mesh)
```

AST · строки 835–1009

```
838 Если (IFileManager::Get().FileSize(*CurrentFilename) == INDEX_NONE)
840   Возвращает EReimportResult::Failed
843 Объявляет — FAbcImporter Importer;
844 Объявляет — EAbcImportError ErrorCode = Importer.OpenAbcFileForImport(CurrentFilename);
846 Если (ErrorCode != AbcImportError_NoError)
849   Возвращает EReimportResult::Failed
852 Если (Mesh->GetAssetImportData() && Mesh->GetAssetImportData()->IsA<UAbcAssetImportData>())
854   Объявляет — UAbcAssetImportData* ImportData = Cast<UAbcAssetImportData>(Mesh->GetAssetImportData());
855   Вызывает PopulateOptionsWithImportData(ImportData)
856   Вызывает Importer.RetrieveAssetImportData(ImportData)
859 Записывает в ImportSettings->ImportType значение EAlembicImportType::StaticMesh
860 Записывает в ImportSettings->SamplingSettings.FrameStart значение 0
861 Записывает в ImportSettings->SamplingSettings.FrameEnd значение Importer.GetEndFrameIndex()
863 Если (bShowOption)
865   Объявляет — TSharedPtr<SAlembicImportOptions> Options;
866   Вызывает ShowImportOptionsWindow(Options, CurrentFilename, Importer)
868   Если (!Options->ShouldImport())
870     Возвращает EReimportResult::Cancelled
873 Иначе
875   Объявляет — UAbcImportSettings* ScriptedSettings = AssetImportTask ? Cast<UAbcImportSettings>(AssetImportTask->Options) : nullptr;
878   Если (ScriptedSettings)
880     Записывает в ImportSettings значение ScriptedSettings
884 Объявляет — int32 NumThreads = 1;
885 Если (FPlatformProcess::SupportsMultithreading())
887   Записывает в NumThreads значение FPlatformMisc::NumberOfCores()
890 Записывает в ErrorCode значение Importer.ImportTrackData(NumThreads, ImportSettings)
892 Если (ErrorCode != AbcImportError_NoError)
895   Возвращает EReimportResult::Failed
897 Иначе
900   Объявляет — const bool bOverrideExistingMaterials = false;
901   Объявляет — TSharedPtr<FExistingStaticMeshData> ExistingMeshData = StaticMeshImportUtils::SaveExistingStaticMeshData(Mesh, bOverrideExistingMaterials, INDEX_NONE);
905   Объявляет — const TArray<UAssetUserData*>* UserData = Mesh->GetAssetUserDataArray();
906   Объявляет — TMap<UAssetUserData*, bool> UserDataCopy;
907   Если (UserData)
909     Цикл — for (int32 Idx = 0; Idx < UserData->Num(); Idx++)
911       Если ((*UserData)[Idx] != nullptr)
916         Объявляет — FObjectDuplicationParameters DupParams( (*UserData)[Idx], GetTransientPackage());
918         Объявляет — UAssetUserData* DupObject = Cast<UAssetUserData>(StaticDuplicateObjectEx(DupParams));
920         Объявляет — bool bAddDupToRoot = !DupObject->IsRooted();
921         Если (bAddDupToRoot)
923           Вызывает DupObject->AddToRoot()
925         Вызывает UserDataCopy.Add(DupObject, bAddDupToRoot)
931   Объявляет — UNavCollisionBase* NavCollision = nullptr;
932   Если (Mesh->GetNavCollision())
934     Объявляет — FObjectDuplicationParameters DupParams( Mesh->GetNavCollision(), GetTransientPackage());
936     Записывает в NavCollision значение Cast<UNavCollisionBase>(StaticDuplicateObjectEx(DupParams))
939   Объявляет — bool bAddedNavCollisionDupToRoot = false;
940   Если (NavCollision && !NavCollision->IsRooted())
942     Записывает в bAddedNavCollisionDupToRoot значение true
943     Вызывает NavCollision->AddToRoot()
946   Объявляет — const TArray<UStaticMesh*>& StaticMeshes = Importer.ReimportAsStaticMesh(Mesh);
947   Перебор — for (UStaticMesh* StaticMesh : StaticMeshes)
949     Если (StaticMesh)
952       Если (!StaticMesh->GetAssetImportData() || !StaticMesh->GetAssetImportData()->IsA<UAbcAssetImportData>())
954         Вызывает StaticMesh->SetAssetImportData(NewObject<UAbcAssetImportData>(StaticMesh))
956       Вызывает StaticMesh->GetAssetImportData()->Update(UFactory::CurrentFilename)
957       Объявляет — UAbcAssetImportData* AssetImportData = Cast<UAbcAssetImportData>(StaticMesh->GetAssetImportData());
958       Если (AssetImportData)
960         Вызывает Importer.UpdateAssetImportData(AssetImportData)
964       Перебор — for (TPair<UAssetUserData*, bool> Kvp : UserDataCopy)
966         Объявляет — UAssetUserData* UserDataObject = Kvp.Key;
967         Если (Kvp.Value)
971           Вызывает UserDataObject->RemoveFromRoot()
973         Вызывает UserDataObject->Rename(nullptr, Mesh, REN_DontCreateRedirectors | REN_DoNotDirty)
975         Вызывает StaticMesh->AddAssetUserData(UserDataObject)
979       Если (NavCollision)
981         Если (bAddedNavCollisionDupToRoot)
985           Вызывает NavCollision->RemoveFromRoot()
987         Вызывает StaticMesh->SetNavCollision(NavCollision)
988         Вызывает NavCollision->Rename(NULL, Mesh, REN_DontCreateRedirectors | REN_DoNotDirty)
993       Вызывает StaticMeshImportUtils::RestoreExistingMeshData( ExistingMeshData, StaticMesh, INDEX_NONE, false, false)
1002   Если (!StaticMeshes.Num())
1004     Возвращает EReimportResult::Failed
1008 Возвращает EReimportResult::Succeeded
```

<a id="sym-405387"></a>

## UAlembicImportFactory::GetPriority

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/AlembicImportFactory.cpp, строка 1011 · function

```
int32 UAlembicImportFactory::GetPriority() const
```

AST · строки 1011–1014

```
1013 Возвращает ImportPriority
```

<a id="sym-405388"></a>

## SAlembicImportOptions::Construct

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/AlembicImportOptions.cpp, строка 18 · function

```
void SAlembicImportOptions::Construct(const FArguments & InArgs)
```

AST · строки 18–157

```
20 Записывает в ImportSettings значение InArgs._ImportSettings
21 Записывает в WidgetWindow значение InArgs._WidgetWindow
23 Вызывает check(ImportSettings)
25 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
26 Объявляет — FDetailsViewArgs DetailsViewArgs;
27 Записывает в DetailsViewArgs.bAllowSearch значение false
28 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
29 Записывает в DetailsViewArgs.ColumnWidth значение 0.5f
30 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
31 Вызывает DetailsView->SetObject(ImportSettings)
33 Перебор — for (FAbcPolyMesh* PolyMesh : InArgs._PolyMeshes)
35   Вызывает PolyMeshData.Add(FPolyMeshDataPtr(new FPolyMeshData(PolyMesh)))
38 Объявляет — static const float MaxDesiredHeight = 250.f;
39 Объявляет — float MinDesiredHeight = FMath::Clamp(InArgs._PolyMeshes.Num() * 16.f, 0.f, MaxDesiredHeight);
41 Операция — this->ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(SBorder) .Padding(FMargin(3)) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("CurveEd.LabelFont")) .Text(LOCTEXT("Import_CurrentFileTitle", "Current File: ")) ] + SHorizontalBox::Slot() .Padding(5, 0, 0, 0) .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("CurveEd.InfoFont")) .Text(InArgs._FullPath) ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(SBorder) .Padding(FMargin(3)) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SBox) .MinDesiredWidth(512.0f) .MinDesiredHeight(MinDesiredHeight) .MaxDesiredHeight(MaxDesiredHeight) [ SNew(SListView<FPolyMeshDataPtr>) .ScrollbarVisibility(EVisibility::Visible) .ListItemsSource(&PolyMeshData) .OnMouseButtonDoubleClick(this, &SAlembicImportOptions::OnItemDoubleClicked) .OnGenerateRow(this, &SAlembicImportOptions::OnGenerateWidgetForList) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column("ShouldImport") .FillWidth(0.1f) .DefaultLabel(FText::FromString(TEXT("Include"))) [ SNew(SCheckBox) .HAlign(HAlign_Center) .OnCheckStateChanged(this, &SAlembicImportOptions::OnToggleAllItems) ] + SHeaderRow::Column("TrackName") .DefaultLabel(LOCTEXT("TrackNameHeader", "Track Name")) .FillWidth(0.45f) + SHeaderRow::Column("TrackFrameStart") .DefaultLabel(LOCTEXT("TrackFrameStartHeader", "Start Frame")) .FillWidth(0.15f) + SHeaderRow::Column("TrackFrameEnd") .DefaultLabel(LOCTEXT("TrackFrameEndHeader", "End Frame")) .FillWidth(0.15f) + SHeaderRow::Column("TrackFrameNum") .DefaultLabel(LOCTEXT("TrackFrameNumHeader", "Num Frames")) .FillWidth(0.15f) ) ] ] ] + SVerticalBox::Slot() .Padding(2) .MaxHeight(500.0f) [ DetailsView->AsShared() ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(2) [ SNew(SUniformGridPanel) .SlotPadding(2) + SUniformGridPanel::Slot(0, 0) [ SAssignNew(ImportButton, SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("AlembicOptionWindow_Import", "Import")) .IsEnabled(this, &SAlembicImportOptions::CanImport) .OnClicked(this, &SAlembicImportOptions::OnImport) ] + SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("AlembicOptionWindow_Cancel", "Cancel")) .ToolTipText(LOCTEXT("AlembicOptionWindow_Cancel_ToolTip", "Cancels importing this Alembic file")) .OnClicked(this, &SAlembicImportOptions::OnCancel) ] ] ]
```

<a id="sym-405389"></a>

## SAlembicImportOptions::OnGenerateWidgetForList

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/AlembicImportOptions.cpp, строка 159 · function

```
TSharedRef<ITableRow> SAlembicImportOptions::OnGenerateWidgetForList(FPolyMeshDataPtr InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 159–163

```
161 Возвращает SNew(STrackSelectionTableRow, OwnerTable) .PolyMesh(InItem)
```

<a id="sym-405390"></a>

## SAlembicImportOptions::CanImport

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/AlembicImportOptions.cpp, строка 165 · function

```
bool SAlembicImportOptions::CanImport() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 165–168

```
167 Возвращает true
```

<a id="sym-405391"></a>

## SAlembicImportOptions::OnToggleAllItems

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/AlembicImportOptions.cpp, строка 170 · function

```
void SAlembicImportOptions::OnToggleAllItems(ECheckBoxState CheckType)
```

AST · строки 170–177

```
173 Перебор — for (FPolyMeshDataPtr& Item : PolyMeshData)
175   Записывает в Item->PolyMesh->bShouldImport значение CheckType == ECheckBoxState::Checked
```

<a id="sym-405392"></a>

## SAlembicImportOptions::OnItemDoubleClicked

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/AlembicImportOptions.cpp, строка 179 · function

```
void SAlembicImportOptions::OnItemDoubleClicked(FPolyMeshDataPtr ClickedItem)
```

AST · строки 179–189

```
182 Перебор — for (FPolyMeshDataPtr& Item : PolyMeshData)
184   Если (Item == ClickedItem)
186     Записывает в Item->PolyMesh->bShouldImport значение !Item->PolyMesh->bShouldImport
```

<a id="sym-405393"></a>

## FPolyMeshData::FPolyMeshData

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/AlembicImportOptions.h, строка 20 · function

```
FPolyMeshData::FPolyMeshData(class FAbcPolyMesh * InPolyMesh)
```

AST · строки 20–20

```
20 Инициализирует — : PolyMesh(InPolyMesh)
20 Пустое тело функции.
```

<a id="sym-405394"></a>

## SAlembicImportOptions::SLATE_BEGIN_ARGS

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/AlembicImportOptions.h, строка 29 · function

```
SAlembicImportOptions::SLATE_BEGIN_ARGS(SAlembicImportOptions)
```

AST · строки 29–32

```
30 Инициализирует — : _ImportSettings(nullptr) , _WidgetWindow()
32 Пустое тело функции.
```

<a id="sym-405395"></a>

## SAlembicImportOptions::Construct

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/AlembicImportOptions.h, строка 41 · prototype

```
void SAlembicImportOptions::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0406.md#sym-405388)

<a id="sym-405396"></a>

## SAlembicImportOptions::SupportsKeyboardFocus

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/AlembicImportOptions.h, строка 42 · function

```
bool SAlembicImportOptions::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 42–42

```
42 Возвращает true
```

<a id="sym-405397"></a>

## SAlembicImportOptions::OnImport

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/AlembicImportOptions.h, строка 44 · function

```
FReply SAlembicImportOptions::OnImport()
```

AST · строки 44–52

```
46 Записывает в bShouldImport значение true
47 Если (WidgetWindow.IsValid())
49   Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
51 Возвращает FReply::Handled()
```

<a id="sym-405398"></a>

## SAlembicImportOptions::OnCancel

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/AlembicImportOptions.h, строка 54 · function

```
FReply SAlembicImportOptions::OnCancel()
```

AST · строки 54–62

```
56 Записывает в bShouldImport значение false
57 Если (WidgetWindow.IsValid())
59   Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
61 Возвращает FReply::Handled()
```

<a id="sym-405399"></a>

## SAlembicImportOptions::OnKeyDown

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/AlembicImportOptions.h, строка 64 · function

```
FReply SAlembicImportOptions::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 64–72

```
66 Если (InKeyEvent.GetKey() == EKeys::Escape)
68   Возвращает OnCancel()
71 Возвращает FReply::Unhandled()
```

<a id="sym-405400"></a>

## SAlembicImportOptions::ShouldImport

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/AlembicImportOptions.h, строка 74 · function

```
bool SAlembicImportOptions::ShouldImport() const
```

AST · строки 74–77

```
76 Возвращает bShouldImport
```

<a id="sym-405401"></a>

## SAlembicImportOptions::SAlembicImportOptions

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/AlembicImportOptions.h, строка 80 · function

```
SAlembicImportOptions::SAlembicImportOptions()
```

AST · строки 80–83

```
81 Инициализирует — : ImportSettings(nullptr) , bShouldImport(false)
83 Пустое тело функции.
```

<a id="sym-405402"></a>

## SAlembicImportOptions::OnGenerateWidgetForList

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/AlembicImportOptions.h, строка 86 · prototype

```
TSharedRef<ITableRow> SAlembicImportOptions::OnGenerateWidgetForList(FPolyMeshDataPtr InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0406.md#sym-405389)

<a id="sym-405403"></a>

## SAlembicImportOptions::CanImport

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/AlembicImportOptions.h, строка 87 · prototype

```
bool SAlembicImportOptions::CanImport() const
```

[Разбор связанной реализации](symbols-0406.md#sym-405390)

<a id="sym-405404"></a>

## SAlembicImportOptions::OnToggleAllItems

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/AlembicImportOptions.h, строка 89 · prototype

```
void SAlembicImportOptions::OnToggleAllItems(ECheckBoxState CheckType)
```

[Разбор связанной реализации](symbols-0406.md#sym-405391)

<a id="sym-405405"></a>

## SAlembicImportOptions::OnItemDoubleClicked

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/AlembicImportOptions.h, строка 90 · prototype

```
void SAlembicImportOptions::OnItemDoubleClicked(FPolyMeshDataPtr ClickedItem)
```

[Разбор связанной реализации](symbols-0406.md#sym-405392)

<a id="sym-405406"></a>

## FAlembicImporterModule::StartupModule

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/AlembicImporterModule.cpp, строка 8 · function

```
void FAlembicImporterModule::StartupModule()
```

AST · строки 8–11

```
10 Вызывает FModuleManager::LoadModuleChecked< IAlembicLibraryModule >("AlembicLibrary")
```

<a id="sym-405407"></a>

## IMPLEMENT_MODULE

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/AlembicImporterModule.cpp, строка 14 · prototype

```
IMPLEMENT_MODULE(FAlembicImporterModule,AlembicImporter)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-405408"></a>

## STrackSelectionTableRow::SLATE_BEGIN_ARGS

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/STrackSelectionTableRow.h, строка 24 · function

```
STrackSelectionTableRow::SLATE_BEGIN_ARGS(STrackSelectionTableRow)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-405409"></a>

## STrackSelectionTableRow::Construct

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/STrackSelectionTableRow.h, строка 36 · function

```
void STrackSelectionTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 36–43

```
38 Вызывает check(InArgs._PolyMesh.IsValid())
40 Записывает в PolyMeshData значение InArgs._PolyMesh
42 Вызывает SMultiColumnTableRow<FPolyMeshDataPtr>::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-405410"></a>

## STrackSelectionTableRow::GenerateWidgetForColumn

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/STrackSelectionTableRow.h, строка 50 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> STrackSelectionTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 50–105

```
52 Если (ColumnName == "ShouldImport")
54   Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(SCheckBox) .IsChecked(this, &STrackSelectionTableRow::ShouldImportEnabled) .OnCheckStateChanged(this, &STrackSelectionTableRow::OnChangeShouldImport) ]
63 Иначе
63   Если (ColumnName == "TrackName")
65     Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(PolyMeshData->PolyMesh->GetName())) ]
73   Иначе
73     Если (ColumnName == "TrackFrameStart")
75       Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(FString::FromInt(PolyMeshData->PolyMesh->GetFrameIndexForFirstData()))) ]
83     Иначе
83       Если (ColumnName == "TrackFrameEnd")
85         Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(FString::FromInt(PolyMeshData->PolyMesh->GetFrameIndexForFirstData() + (PolyMeshData->PolyMesh->GetNumberOfSamples()-1)))) ]
93       Иначе
93         Если (ColumnName == "TrackFrameNum")
95           Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(FString::FromInt(PolyMeshData->PolyMesh->GetNumberOfSamples()))) ]
104 Возвращает SNullWidget::NullWidget
```

<a id="sym-405411"></a>

## STrackSelectionTableRow::ShouldImportEnabled

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/STrackSelectionTableRow.h, строка 109 · function

```
ECheckBoxState STrackSelectionTableRow::ShouldImportEnabled() const
```

Выбирает возвращаемое выражение по условию PolyMeshData->PolyMesh->bShouldImport. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 109–112

```
111 Возвращает PolyMeshData->PolyMesh->bShouldImport ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-405412"></a>

## STrackSelectionTableRow::OnChangeShouldImport

Plugins/Importers/AlembicImporter/Source/AlembicImporter/Private/STrackSelectionTableRow.h, строка 114 · function

```
void STrackSelectionTableRow::OnChangeShouldImport(ECheckBoxState NewState)
```

AST · строки 114–117

```
116 Записывает в PolyMeshData->PolyMesh->bShouldImport значение (NewState == ECheckBoxState::Checked)
```

<a id="sym-405413"></a>

## UAbcAssetImportData::UAbcAssetImportData

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcAssetImportData.cpp, строка 7 · function

```
UAbcAssetImportData::UAbcAssetImportData(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–11

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-405414"></a>

## FAbcFile::FAbcFile

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcFile.cpp, строка 43 · function

```
FAbcFile::FAbcFile(const FString & InFilePath)
```

AST · строки 43–60

```
44 Инициализирует — : FilePath(InFilePath) , RootObject(nullptr) , MinFrameIndex(TNumericLimits<int32>::Max()) , MaxFrameIndex(TNumericLimits<int32>::Min()) , ArchiveSecondsPerFrame(0.0) , NumFrames(0) , FramesPerSecond(0) , SecondsPerFrame(0.0) , StartFrameIndex(0) , EndFrameIndex(0) , ArchiveBounds(EForceInit::ForceInitToZero) , MinTime(TNumericLimits<float>::Max()) , MaxTime(TNumericLimits<float>::Lowest()) , ImportTimeOffset(0.0f) , ImportLength(0.0f)
59 Пустое тело функции.
```

<a id="sym-405415"></a>

## FAbcFile::~FAbcFile

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcFile.cpp, строка 62 · function

```
FAbcFile::~FAbcFile()
```

AST · строки 62–75

```
64 Перебор — for (FAbcPolyMesh* PolyMesh : PolyMeshes)
66   Операция — delete PolyMesh
68 Вызывает PolyMeshes.Empty()
70 Перебор — for (FAbcTransform* Transform : Transforms)
72   Операция — delete Transform
74 Вызывает Transforms.Empty()
```

<a id="sym-405416"></a>

## FAbcFile::Open

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcFile.cpp, строка 77 · function

```
EAbcImportError FAbcFile::Open()
```

AST · строки 77–166

```
79 Вызывает Factory.setPolicy(Alembic::Abc::ErrorHandler::kQuietNoopPolicy)
80 Вызывает Factory.setOgawaNumStreams(12)
83 Записывает в Archive значение Factory.getArchive(TCHAR_TO_ANSI(*FPaths::ConvertRelativePathToFull(FilePath)), CompressionType)
84 Если (!Archive.valid())
86   Объявляет — TSharedPtr<FTokenizedMessage> Message;
87   Если (CompressionType == Alembic::AbcCoreFactory::IFactory::CoreType::kHDF5)
89     Записывает в Message значение FTokenizedMessage::Create(EMessageSeverity::Error, LOCTEXT("AbcHDF5NotSupported", "HDF5 Alembic files are not supported. Please convert the file to Ogawa format before importing."))
91   Иначе
93     Записывает в Message значение FTokenizedMessage::Create(EMessageSeverity::Error, LOCTEXT("AbcUnknownFormat", "Unknown file format: not a valid Alembic."))
95   Вызывает FAbcImportLogger::AddImportMessage(Message.ToSharedRef())
96   Возвращает EAbcImportError::AbcImportError_InvalidArchive
100 Записывает в TopObject значение Alembic::Abc::IObject(Archive, Alembic::Abc::kTop)
101 Если (!TopObject.valid())
103   Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Error, LOCTEXT("AbcInvalidRoot", "Invalid root node: cannot proceed with import."));
104   Вызывает FAbcImportLogger::AddImportMessage(Message)
105   Возвращает EAbcImportError::AbcImportError_NoValidTopObject
108 Вызывает TraverseAbcHierarchy(TopObject, nullptr)
111 Если (NumFrames < 2)
113   Записывает в MinTime значение 0.f
114   Записывает в MaxTime значение 0.f
115   Записывает в MinFrameIndex значение 0
116   Записывает в MaxFrameIndex значение NumFrames
119 Объявляет — Alembic::Abc::ObjectHeader Header = TopObject.getHeader();
122 Объявляет — const Alembic::Abc::MetaData ObjectMetaData = TopObject.getMetaData();
123 Объявляет — Alembic::Abc::ICompoundProperty Properties = TopObject.getProperties();
125 Объявляет — std::string TmpAppName;
126 Объявляет — std::string TmpLibVersionString;
127 Объявляет — std::string TmpDateWritten;
128 Объявляет — std::string TmpUserDescription;
130 Вызывает GetArchiveInfo(Archive, TmpAppName, TmpLibVersionString, LibVersion, TmpDateWritten, TmpUserDescription)
132 Записывает в AppName значение ANSI_TO_TCHAR(TmpAppName.c_str())
133 Записывает в LibVersionString значение ANSI_TO_TCHAR(TmpLibVersionString.c_str())
134 Записывает в DateWritten значение ANSI_TO_TCHAR(TmpDateWritten.c_str())
135 Записывает в UserDescription значение ANSI_TO_TCHAR(TmpUserDescription.c_str())
137 Объявляет — Alembic::Util::Digest ChildrenDigest;
138 Если (TopObject.getChildrenHash(ChildrenDigest))
140   Записывает в Hash значение ANSI_TO_TCHAR(ChildrenDigest.str().c_str())
142 Иначе
145   Записывает в Hash значение FString::Printf(TEXT("%s;%s"), *FPaths::GetBaseFilename(FilePath), *DateWritten)
148 Объявляет — Alembic::Abc::IBox3dProperty ArchiveBoundsProperty = Alembic::AbcGeom::GetIArchiveBounds(Archive, Alembic::Abc::ErrorHandler::kQuietNoopPolicy);
150 Если (ArchiveBoundsProperty.valid())
152   Записывает в ArchiveBounds значение AbcImporterUtilities::ExtractBounds(ArchiveBoundsProperty)
155 Объявляет — const int32 TimeSamplingIndex = Archive.getNumTimeSamplings() > 1 ? 1 : 0;
157 Объявляет — Alembic::Abc::TimeSamplingPtr TimeSampler = Archive.getTimeSampling(TimeSamplingIndex);
158 Если (TimeSampler)
160   Записывает в ArchiveSecondsPerFrame значение static_cast<float>(TimeSampler->getTimeSamplingType().getTimePerCycle())
163 Записывает в MeshUtilities значение FModuleManager::Get().LoadModulePtr<IMeshUtilities>("MeshUtilities")
165 Возвращает EAbcImportError::AbcImportError_NoError
```

<a id="sym-405417"></a>

## FAbcFile::GetArchiveMetaData

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcFile.cpp, строка 168 · function

```
TArray<FAbcFile::FMetaData> FAbcFile::GetArchiveMetaData() const
```

AST · строки 168–187

```
170 Операция — using FMetaDataEntry = TPairInitializer<FString, FString>;
172 Объявляет — TArray<FMetaData> MetaData ({ FMetaDataEntry(TEXT("Abc.AppName"), AppName), FMetaDataEntry(TEXT("Abc.LibraryVersion"), LibVersionString), FMetaDataEntry(TEXT("Abc.WrittenOn"), DateWritten), FMetaDataEntry(TEXT("Abc.UserDescription"), UserDescription), FMetaDataEntry(TEXT("Abc.Hash"), Hash) });
181 Перебор — for (const FMetaData& CustomAttribute : CustomAttributes)
183   Вызывает MetaData.Add(CustomAttribute)
186 Возвращает MetaData
```

<a id="sym-405418"></a>

## FAbcFile::Import

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcFile.cpp, строка 189 · function

```
EAbcImportError FAbcFile::Import(UAbcImportSettings * InImportSettings)
```

AST · строки 189–414

```
191 Записывает в ImportSettings значение InImportSettings
193 Объявляет — FAbcSamplingSettings& SamplingSettings = ImportSettings->SamplingSettings;
196 Записывает в StartFrameIndex значение SamplingSettings.bSkipEmpty ? (FMath::Max(SamplingSettings.FrameStart, MinFrameIndex)) : SamplingSettings.FrameStart
197 Записывает в SamplingSettings.FrameStart значение StartFrameIndex
199 Объявляет — int32 LowerFrameIndex = FMath::Min((StartFrameIndex + 1), MaxFrameIndex);
200 Объявляет — int32 UpperFrameIndex = FMath::Max((StartFrameIndex + 1), MaxFrameIndex);
201 Записывает в EndFrameIndex значение SamplingSettings.FrameEnd == 0 ? MaxFrameIndex : FMath::Clamp(SamplingSettings.FrameEnd, LowerFrameIndex, UpperFrameIndex)
202 Записывает в SamplingSettings.FrameEnd значение EndFrameIndex
204 Если (ImportSettings->ImportType == EAlembicImportType::StaticMesh)
206   Записывает в EndFrameIndex значение StartFrameIndex
209 Объявляет — int32 FrameSpan = EndFrameIndex - StartFrameIndex;
211 Если (FrameSpan <= 0 && ImportSettings->ImportType != EAlembicImportType::StaticMesh)
213   Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Error, FText::Format(LOCTEXT("NoFramesForMeshObject", "Invalid frame range specified {0} - {1}."), FText::FromString(FString::FromInt(StartFrameIndex)), FText::FromString(FString::FromInt(EndFrameIndex))));
214   Вызывает FAbcImportLogger::AddImportMessage(Message)
215   Возвращает AbcImportError_FailedToImportData
219 Объявляет — float TimeStep = 0.0f;
220 Объявляет — float CacheLength = MaxTime - MinTime;
221 Объявляет — EAlembicSamplingType SamplingType = SamplingSettings.SamplingType;
222 Выбор ветви — switch (SamplingType)
224   Ветка EAlembicSamplingType::PerFrame
227     Записывает в TimeStep значение !FMath::IsNearlyZero(ArchiveSecondsPerFrame) ? ArchiveSecondsPerFrame : CacheLength / (float)(MaxFrameIndex - MinFrameIndex)
228     Выходит из ближайшего цикла или switch — break;
231   Ветка EAlembicSamplingType::PerTimeStep
234     Объявляет — const float OriginalTimeStep = CacheLength / (float)(MaxFrameIndex - MinFrameIndex);
235     Объявляет — const float FrameStepRatio = OriginalTimeStep / SamplingSettings.TimeSteps;
236     Записывает в TimeStep значение SamplingSettings.TimeSteps
238     Вызывает AbcImporterUtilities::CalculateNewStartAndEndFrameIndices(FrameStepRatio, StartFrameIndex, EndFrameIndex)
239     Записывает в FrameSpan значение EndFrameIndex - StartFrameIndex
240     Выходит из ближайшего цикла или switch — break;
242   Ветка EAlembicSamplingType::PerXFrames
245     Объявляет — const float OriginalTimeStep = CacheLength / (float)(MaxFrameIndex - MinFrameIndex);
246     Объявляет — const float FrameStepRatio = OriginalTimeStep / ((float)SamplingSettings.FrameSteps * OriginalTimeStep);
247     Записывает в TimeStep значение ((float)SamplingSettings.FrameSteps * OriginalTimeStep)
249     Вызывает AbcImporterUtilities::CalculateNewStartAndEndFrameIndices(FrameStepRatio, StartFrameIndex, EndFrameIndex)
250     Записывает в FrameSpan значение EndFrameIndex - StartFrameIndex
251     Выходит из ближайшего цикла или switch — break;
254   Ветка default
255     Вызывает checkf(false, TEXT("Incorrect sampling type found in import settings (%i)"), (uint8)SamplingType)
258 Записывает в SecondsPerFrame значение TimeStep
259 Записывает в FramesPerSecond значение TimeStep > 0.f ? (1.f / TimeStep) : 30.f
260 Записывает в ImportLength значение static_cast<float>(FrameSpan) * TimeStep
263 Записывает в ImportTimeOffset значение static_cast<float>(StartFrameIndex) / FramesPerSecond
267 Объявляет — bool bValidFirstFrames = true;
268 Перебор — for (FAbcTransform* Transform : Transforms)
270   Обновляет bValidFirstFrames операцией &= с Transform->ReadFirstFrame(static_cast<float>(StartFrameIndex) / FramesPerSecond, StartFrameIndex)
273 Перебор — for (FAbcPolyMesh* PolyMesh : PolyMeshes)
275   Если (PolyMesh->bShouldImport)
277     Обновляет bValidFirstFrames операцией &= с PolyMesh->ReadFirstFrame(static_cast<float>(StartFrameIndex) / FramesPerSecond, StartFrameIndex)
281 Если (!bValidFirstFrames)
283   Возвращает AbcImportError_FailedToImportData
287 Объявляет — FBoxSphereBounds::Builder MeshBoundsBuilder;
288 Перебор — for (const FAbcPolyMesh* PolyMesh : PolyMeshes)
290   Если (PolyMesh->bShouldImport)
292     Обновляет MeshBoundsBuilder операцией += с PolyMesh->SelfBounds
293     Обновляет MeshBoundsBuilder операцией += с PolyMesh->ChildBounds
296 Объявляет — FBoxSphereBounds MeshBounds(MeshBoundsBuilder);
299 Если (FMath::IsNearlyZero(ArchiveBounds.SphereRadius) || MeshBounds.SphereRadius >ArchiveBounds.SphereRadius )
301   Записывает в ArchiveBounds значение MeshBounds
303 Вызывает AbcImporterUtilities::ApplyConversion(ArchiveBounds, ImportSettings->ConversionSettings)
306 Если (ImportSettings->MaterialSettings.bFindMaterials)
308   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
309   Объявляет — TArray<FAssetData> AssetData;
310   Объявляет — const UClass* Class = UMaterialInterface::StaticClass();
311   Вызывает AssetRegistryModule.Get().GetAssetsByClass(Class->GetClassPathName(), AssetData, true)
312   Перебор — for (FAbcPolyMesh* PolyMesh : PolyMeshes)
314     Перебор — for (const FString& FaceSetName : PolyMesh->FaceSetNames)
316       Объявляет — UMaterialInterface** ExistingMaterial = MaterialMap.Find(*FaceSetName);
317       Если (!ExistingMaterial)
319         Объявляет — FAssetData* MaterialAsset = AssetData.FindByPredicate([=](const FAssetData& Asset) { return Asset.AssetName.ToString() == FaceSetName; });
324         Если (MaterialAsset)
326           Объявляет — UMaterialInterface* FoundMaterialInterface = Cast<UMaterialInterface>(MaterialAsset->GetAsset());
327           Если (FoundMaterialInterface)
329             Вызывает MaterialMap.Add(FaceSetName, FoundMaterialInterface)
331             Если (ImportSettings->ImportType == EAlembicImportType::Skeletal)
333               Вызывает FoundMaterialInterface->SetMaterialUsage(MATUSAGE_SkeletalMesh)
334               Вызывает FoundMaterialInterface->SetMaterialUsage(MATUSAGE_MorphTargets)
336             Иначе
336               Если (ImportSettings->ImportType == EAlembicImportType::GeometryCache)
338                 Вызывает FoundMaterialInterface->SetMaterialUsage(MATUSAGE_GeometryCache)
342         Иначе
344           Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Warning, FText::Format(LOCTEXT("NoMaterialForFaceSet", "Unable to find matching Material for Face Set {0}, using default material instead."), FText::FromString(FaceSetName)));
345           Вызывает FAbcImportLogger::AddImportMessage(Message)
352 Иначе
352   Если (ImportSettings->MaterialSettings.bCreateMaterials)
355     Перебор — for (FAbcPolyMesh* PolyMesh : PolyMeshes)
357       Перебор — for (const FString& FaceSetName : PolyMesh->FaceSetNames)
360         Объявляет — UMaterialInterface** ExistingMaterial = MaterialMap.Find(*FaceSetName);
361         Если (!ExistingMaterial)
363           Объявляет — UMaterial* Material = NewObject<UMaterial>((UObject*)GetTransientPackage(), *FaceSetName);
364           Вызывает Material->SetUsageByFlag(MATUSAGE_MorphTargets, true)
365           Вызывает MaterialMap.Add(FaceSetName, Material)
372 Объявляет — int32 NumFacesets = 0;
373 Перебор — for (const FAbcPolyMesh* PolyMesh : PolyMeshes)
375   Если (PolyMesh->bShouldImport)
377     Вызывает check(!PolyMesh->FaceSetNames.IsEmpty())
378     Обновляет NumFacesets операцией += с PolyMesh->FaceSetNames.Num()
382 Если (NumFacesets == 0)
384   Возвращает AbcImportError_NoMeshes
389 Вызывает LookupMaterialSlot.SetNum(NumFacesets)
391 Объявляет — int32 FacesetMaterialIndex = 0;
392 Перебор — for (const FAbcPolyMesh* PolyMesh : PolyMeshes)
394   Если (PolyMesh->bShouldImport)
396     Перебор — for (const FString& FaceSetName : PolyMesh->FaceSetNames)
398       Объявляет — int32 MaterialSlotIndex = UniqueFaceSetNames.Find(FaceSetName);
399       Если (MaterialSlotIndex == INDEX_NONE)
401         Записывает в MaterialSlotIndex значение UniqueFaceSetNames.Num()
402         Вызывает UniqueFaceSetNames.Add(FaceSetName)
405       Записывает в LookupMaterialSlot[FacesetMaterialIndex] значение MaterialSlotIndex
406       Операция — FacesetMaterialIndex++
411 Вызывает check(FacesetMaterialIndex == NumFacesets)
413 Возвращает AbcImportError_NoError
```

<a id="sym-405419"></a>

## FAbcFile::Import::__anon73f8daaa0102

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcFile.cpp, строка 320 · function

```
FAbcFile::Import::__anon73f8daaa0102(const FAssetData& Asset)
```

Лямбда AST · строки 320–322

```
319 Захват лямбды — [=]
321 Возвращает Asset.AssetName.ToString() == FaceSetName
```

<a id="sym-405420"></a>

## FAbcFile::TraverseAbcHierarchy

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcFile.cpp, строка 416 · function

```
void FAbcFile::TraverseAbcHierarchy(const Alembic::Abc::IObject & InObject,IAbcObject * InParent)
```

AST · строки 416–515

```
418 Если (!InObject)
420   Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Warning, LOCTEXT("AbcInvalidObject", "Invalid object detected: the Alembic file may be corrupted."));
421   Вызывает FAbcImportLogger::AddImportMessage(Message)
422   Завершает вызов без значения
426 Объявляет — Alembic::AbcCoreAbstract::ObjectHeader Header = InObject.getHeader();
427 Объявляет — const Alembic::Abc::MetaData ObjectMetaData = InObject.getMetaData();
428 Объявляет — const uint32 NumChildren = InObject.getNumChildren();
430 Объявляет — IAbcObject* CreatedObject = nullptr;
432 Если (AbcImporterUtilities::IsType<Alembic::AbcGeom::IPolyMesh>(ObjectMetaData))
434   Объявляет — Alembic::AbcGeom::IPolyMesh Mesh = Alembic::AbcGeom::IPolyMesh(InObject, Alembic::Abc::kWrapExisting);
436   Объявляет — FAbcPolyMesh* PolyMesh = new FAbcPolyMesh(Mesh, this, InParent);
437   Вызывает PolyMeshes.Add(PolyMesh)
438   Записывает в CreatedObject значение PolyMesh
439   Вызывает Objects.Add(CreatedObject)
441   Вызывает ExtractCustomAttributes(Mesh)
446   Если (PolyMesh->GetNumberOfSamples() > 1)
448     Записывает в MinTime значение FMath::Min(MinTime, PolyMesh->GetTimeForFirstData())
449     Записывает в MaxTime значение FMath::Max(MaxTime, PolyMesh->GetTimeForLastData())
450     Записывает в NumFrames значение FMath::Max(NumFrames, PolyMesh->GetNumberOfSamples())
451     Записывает в MinFrameIndex значение FMath::Min(MinFrameIndex, PolyMesh->GetFrameIndexForFirstData())
452     Записывает в MaxFrameIndex значение FMath::Max(MaxFrameIndex, PolyMesh->GetFrameIndexForFirstData() + PolyMesh->GetNumberOfSamples())
455 Иначе
455   Если (AbcImporterUtilities::IsType<Alembic::AbcGeom::IXform>(ObjectMetaData))
457     Объявляет — Alembic::AbcGeom::IXform Xform = Alembic::AbcGeom::IXform(InObject, Alembic::Abc::kWrapExisting);
458     Объявляет — FAbcTransform* Transform = new FAbcTransform(Xform, this, InParent);
459     Вызывает Transforms.Add(Transform)
460     Записывает в CreatedObject значение Transform
461     Вызывает Objects.Add(CreatedObject)
466     Если (Transform->GetNumberOfSamples() > 1)
468       Записывает в MinTime значение FMath::Min(MinTime, Transform->GetTimeForFirstData())
469       Записывает в MaxTime значение FMath::Max(MaxTime, Transform->GetTimeForLastData())
470       Записывает в NumFrames значение FMath::Max(NumFrames, Transform->GetNumberOfSamples())
471       Записывает в MinFrameIndex значение FMath::Min(MinFrameIndex, Transform->GetFrameIndexForFirstData())
472       Записывает в MaxFrameIndex значение FMath::Max(MaxFrameIndex, Transform->GetFrameIndexForFirstData() + Transform->GetNumberOfSamples())
478 Объявляет — const Alembic::Abc::ICompoundProperty CompoundProperty = InObject.getProperties();
480 Если (CompoundProperty.getPropertyHeader(Alembic::AbcGeom::kVisibilityPropertyName))
482   Объявляет — const Alembic::AbcGeom::IVisibilityProperty VisibilityProperty = Alembic::AbcGeom::IVisibilityProperty(CompoundProperty, Alembic::AbcGeom::kVisibilityPropertyName);
484   Объявляет — int32 NumSamplesVisibility = VisibilityProperty.getNumSamples();
486   Если (NumSamplesVisibility > 1)
488     Объявляет — const Alembic::AbcCoreAbstract::TimeSamplingPtr TimeSampler = VisibilityProperty.getTimeSampling();
489     Объявляет — const Alembic::AbcCoreAbstract::TimeSamplingType SamplingType = TimeSampler->getTimeSamplingType();
491     Объявляет — const float StartTimeVisibility = (float)TimeSampler->getSampleTime(0);
492     Объявляет — const int32 MinFrameIndexVisibility = FMath::CeilToInt(StartTimeVisibility / (float)SamplingType.getTimePerCycle());
493     Объявляет — const int32 MaxFrameIndexVisibility = MinFrameIndexVisibility + NumSamplesVisibility - 1;
495     Записывает в MinTime значение FMath::Min(MinTime, StartTimeVisibility)
496     Записывает в MaxTime значение FMath::Max(MaxTime, (float)TimeSampler->getSampleTime(NumSamplesVisibility - 1))
497     Записывает в NumFrames значение FMath::Max(NumFrames, NumSamplesVisibility)
498     Записывает в MinFrameIndex значение FMath::Min(MinFrameIndex, MinFrameIndexVisibility)
499     Записывает в MaxFrameIndex значение FMath::Max(MaxFrameIndex, MaxFrameIndexVisibility)
504 Если (RootObject == nullptr && CreatedObject != nullptr)
506   Записывает в RootObject значение CreatedObject
510 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
512   Объявляет — const Alembic::Abc::IObject& AbcChildObject = InObject.getChild(ChildIndex);
513   Вызывает TraverseAbcHierarchy(AbcChildObject, CreatedObject)
```

<a id="sym-405421"></a>

## FAbcFile::ExtractCustomAttributes

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcFile.cpp, строка 517 · function

```
void FAbcFile::ExtractCustomAttributes(const Alembic::AbcGeom::IPolyMesh & InMesh)
```

AST · строки 517–544

```
520 Объявляет — Alembic::AbcGeom::ICompoundProperty ArbParams = InMesh.getSchema().getArbGeomParams();
521 Если (ArbParams)
523   Объявляет — FString ObjectName(ANSI_TO_TCHAR(InMesh.getName().c_str()));
525   Цикл — for (int Index = 0; Index < ArbParams.getNumProperties(); ++Index)
527     Объявляет — Alembic::Abc::PropertyHeader PropertyHeader = ArbParams.getPropertyHeader(Index);
528     Объявляет — Alembic::Abc::PropertyType PropType = PropertyHeader.getPropertyType();
529     Объявляет — Alembic::Abc::DataType DataType = PropertyHeader.getDataType();
532     Если (PropType == Alembic::Abc::kScalarProperty && DataType.getPod() == Alembic::Util::kStringPOD)
534       Объявляет — std::string PropName = PropertyHeader.getName();
535       Объявляет — Alembic::Abc::IStringProperty Param(ArbParams, PropName);
536       Объявляет — FString AttributeName(ANSI_TO_TCHAR(PropName.c_str()));
537       Объявляет — FString AttributeValue(ANSI_TO_TCHAR(Param.getValue().c_str()));
539       Записывает в AttributeName значение FString::Printf(TEXT("Abc.%s.%s"), *ObjectName, *AttributeName)
540       Вызывает CustomAttributes.Add(AttributeName, AttributeValue)
```

<a id="sym-405422"></a>

## FAbcFile::ReadFrame

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcFile.cpp, строка 546 · function

```
void FAbcFile::ReadFrame(int32 FrameIndex,const EFrameReadFlags InFlags,const int32 ReadIndex)
```

AST · строки 546–552

```
548 Перебор — for (IAbcObject* Object : Objects)
550   Вызывает Object->SetFrameAndTime(static_cast<float>(FrameIndex) / FramesPerSecond, FrameIndex, InFlags, ReadIndex)
```

<a id="sym-405423"></a>

## FAbcFile::CleanupFrameData

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcFile.cpp, строка 554 · function

```
void FAbcFile::CleanupFrameData(const int32 ReadIndex)
```

AST · строки 554–560

```
556 Перебор — for (IAbcObject* Object : Objects)
558   Вызывает Object->PurgeFrameData(ReadIndex)
```

<a id="sym-405424"></a>

## FAbcFile::ProcessFrames

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcFile.cpp, строка 562 · function

```
bool FAbcFile::ProcessFrames(TFunctionRef<void (int32,FAbcFile *)> InCallback,const EFrameReadFlags InFlags,const FSlowTask * SlowTask)
```

AST · строки 562–642

```
564 Объявляет — const int32 NumWorkerThreads = FMath::Clamp(FTaskGraphInterface::Get().GetNumWorkerThreads(), 1, MaxNumberOfResidentSamples);
565 Объявляет — const bool bSingleThreaded = ImportSettings->NumThreads == 1 || EnumHasAnyFlags(InFlags, EFrameReadFlags::ForceSingleThreaded) || !FApp::ShouldUseThreadingForPerformance();
568 Объявляет — volatile bool bIsCancelled = false;
570 Если (bSingleThreaded)
572   Цикл — for (int32 FrameIndex = StartFrameIndex; FrameIndex <= EndFrameIndex; ++FrameIndex)
574     Если (SlowTask && SlowTask->ShouldCancel())
576       Возвращает false
579     Вызывает ReadFrame(FrameIndex, InFlags, 0)
580     Вызывает InCallback(FrameIndex, this)
581     Вызывает CleanupFrameData(0)
584 Иначе
587   Объявляет — std::atomic<int32> WriteFrameIndex = StartFrameIndex;
588   Объявляет — FCriticalSection Mutex;
589   Объявляет — FEvent* FrameWrittenEvent = FPlatformProcess::GetSynchEventFromPool();
590   Если (!FrameWrittenEvent)
592     Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Error, LOCTEXT("NoSynchEvent", "Unable to get synchronization event for parallelized Alembic frame data import."));
593     Вызывает FAbcImportLogger::AddImportMessage(Message)
594     Возвращает false
597   Вызывает ParallelFor(NumWorkerThreads, [this, InFlags, InCallback, bSingleThreaded, NumWorkerThreads, &WriteFrameIndex, &Mutex, &FrameWrittenEvent, &bIsCancelled, SlowTask](int32 ThreadIndex) { int32 FrameIndex = StartFrameIndex + ThreadIndex; while (FrameIndex <= EndFrameIndex && !bIsCancelled) { if (IsInGameThread() && SlowTask && SlowTask->ShouldCancel()) { bIsCancelled = true; break; } // Read frame data into memory ReadFrame(FrameIndex, InFlags, ThreadIndex); // Wait until it's our turn to process this frame. while (WriteFrameIndex < FrameIndex) { FrameWrittenEvent->Wait(100); } { FScopeLock WriteLock(&Mutex); // Call the user defined callback. InCallback(FrameIndex, this); // Mark the next frame index as ready for processing. ++WriteFrameIndex; FrameWrittenEvent->Trigger(); } // Now cleanup the frame data CleanupFrameData(ThreadIndex); // Get new frame index to read for next run cycle FrameIndex += NumWorkerThreads; }; })
638   Вызывает FPlatformProcess::ReturnSynchEventToPool(FrameWrittenEvent)
641 Возвращает !bIsCancelled
```

<a id="sym-405425"></a>

## FAbcFile::ProcessFrames::__anon73f8daaa0202

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcFile.cpp, строка 598 · function

```
FAbcFile::ProcessFrames::__anon73f8daaa0202(int32 ThreadIndex)
```

Лямбда AST · строки 598–636

```
597 Захват лямбды — [this, InFlags, InCallback, bSingleThreaded, NumWorkerThreads, &WriteFrameIndex, &Mutex, &FrameWrittenEvent, &bIsCancelled, SlowTask]
599 Объявляет — int32 FrameIndex = StartFrameIndex + ThreadIndex;
601 Цикл с условием — while (FrameIndex <= EndFrameIndex && !bIsCancelled)
603   Если (IsInGameThread() && SlowTask && SlowTask->ShouldCancel())
605     Записывает в bIsCancelled значение true
606     Выходит из ближайшего цикла или switch — break;
610   Вызывает ReadFrame(FrameIndex, InFlags, ThreadIndex)
613   Цикл с условием — while (WriteFrameIndex < FrameIndex)
615     Вызывает FrameWrittenEvent->Wait(100)
619   Объявляет — FScopeLock WriteLock(&Mutex);
622   Вызывает InCallback(FrameIndex, this)
625   Операция — ++WriteFrameIndex
627   Вызывает FrameWrittenEvent->Trigger()
631   Вызывает CleanupFrameData(ThreadIndex)
634   Обновляет FrameIndex операцией += с NumWorkerThreads
635 Операция — ;
```

<a id="sym-405426"></a>

## FAbcFile::GetMinFrameIndex

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcFile.cpp, строка 644 · function

```
const int32 FAbcFile::GetMinFrameIndex() const
```

AST · строки 644–647

```
646 Возвращает MinFrameIndex
```

<a id="sym-405427"></a>

## FAbcFile::GetMaxFrameIndex

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcFile.cpp, строка 649 · function

```
const int32 FAbcFile::GetMaxFrameIndex() const
```

AST · строки 649–652

```
651 Возвращает MaxFrameIndex
```

<a id="sym-405428"></a>

## FAbcFile::GetStartFrameIndex

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcFile.cpp, строка 654 · function

```
const int32 FAbcFile::GetStartFrameIndex() const
```

AST · строки 654–657

```
656 Возвращает StartFrameIndex
```

<a id="sym-405429"></a>

## FAbcFile::GetEndFrameIndex

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcFile.cpp, строка 659 · function

```
const int32 FAbcFile::GetEndFrameIndex() const
```

AST · строки 659–662

```
661 Возвращает EndFrameIndex
```

<a id="sym-405430"></a>

## FAbcFile::GetImportSettings

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcFile.cpp, строка 664 · function

```
const UAbcImportSettings * FAbcFile::GetImportSettings() const
```

AST · строки 664–667

```
666 Возвращает ImportSettings
```

<a id="sym-405431"></a>

## FAbcFile::GetPolyMeshes

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcFile.cpp, строка 669 · function

```
const TArray<FAbcPolyMesh * > & FAbcFile::GetPolyMeshes() const
```

Границы Ctags · строки 669–672

```
671 Возвращает PolyMeshes
```

<a id="sym-405432"></a>

## FAbcFile::GetTransforms

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcFile.cpp, строка 674 · function

```
const TArray<FAbcTransform * > & FAbcFile::GetTransforms() const
```

Границы Ctags · строки 674–677

```
676 Возвращает Transforms
```

<a id="sym-405433"></a>

## FAbcFile::GetNumPolyMeshes

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcFile.cpp, строка 679 · function

```
const int32 FAbcFile::GetNumPolyMeshes() const
```

Возвращает результат PolyMeshes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 679–682

```
681 Возвращает PolyMeshes.Num()
```

<a id="sym-405434"></a>

## FAbcFile::GetFilePath

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcFile.cpp, строка 684 · function

```
const FString FAbcFile::GetFilePath() const
```

AST · строки 684–687

```
686 Возвращает FilePath
```

<a id="sym-405435"></a>

## FAbcFile::GetImportTimeOffset

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcFile.cpp, строка 689 · function

```
const float FAbcFile::GetImportTimeOffset() const
```

AST · строки 689–692

```
691 Возвращает ImportTimeOffset
```

<a id="sym-405436"></a>

## FAbcFile::GetImportLength

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcFile.cpp, строка 694 · function

```
const float FAbcFile::GetImportLength() const
```

AST · строки 694–697

```
696 Возвращает ImportLength
```

<a id="sym-405437"></a>

## FAbcFile::GetImportNumFrames

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcFile.cpp, строка 699 · function

```
const int32 FAbcFile::GetImportNumFrames() const
```

AST · строки 699–702

```
701 Возвращает EndFrameIndex - StartFrameIndex
```

<a id="sym-405438"></a>

## FAbcFile::GetFramerate

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcFile.cpp, строка 704 · function

```
const float FAbcFile::GetFramerate() const
```

AST · строки 704–707

```
706 Возвращает FramesPerSecond
```

<a id="sym-405439"></a>

## FAbcFile::GetSecondsPerFrame

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcFile.cpp, строка 709 · function

```
const float FAbcFile::GetSecondsPerFrame() const
```

AST · строки 709–712

```
711 Возвращает SecondsPerFrame
```

<a id="sym-405440"></a>

## FAbcFile::GetFrameIndex

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcFile.cpp, строка 714 · function

```
int32 FAbcFile::GetFrameIndex(float Time)
```

AST · строки 714–722

```
716 Если (SecondsPerFrame > 0.f)
718   Объявляет — int32 FrameIndex = StartFrameIndex + FMath::FloorToInt(Time / SecondsPerFrame);
719   Возвращает FMath::Clamp(FrameIndex, StartFrameIndex, EndFrameIndex)
721 Возвращает 0
```

<a id="sym-405441"></a>

## FAbcFile::GetArchiveBounds

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcFile.cpp, строка 724 · function

```
const FBoxSphereBounds & FAbcFile::GetArchiveBounds() const
```

Границы Ctags · строки 724–727

```
726 Возвращает ArchiveBounds
```

<a id="sym-405442"></a>

## FAbcFile::ContainsHeterogeneousMeshes

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcFile.cpp, строка 729 · function

```
const bool FAbcFile::ContainsHeterogeneousMeshes() const
```

AST · строки 729–739

```
731 Объявляет — bool bHomogeneous = true;
733 Перебор — for (const FAbcPolyMesh* Mesh : PolyMeshes)
735   Обновляет bHomogeneous операцией &= с ( Mesh->bConstantTopology || !Mesh->bShouldImport )
738 Возвращает !bHomogeneous
```

<a id="sym-405443"></a>

## FAbcFile::GetMeshUtilities

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcFile.cpp, строка 741 · function

```
IMeshUtilities * FAbcFile::GetMeshUtilities() const
```

AST · строки 741–744

```
743 Возвращает MeshUtilities
```

<a id="sym-405444"></a>

## FAbcFile::GetMaterialByName

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcFile.cpp, строка 746 · function

```
UMaterialInterface ** FAbcFile::GetMaterialByName(const FString & InMaterialName)
```

Возвращает результат MaterialMap.Find с аргументами InMaterialName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 746–749

```
748 Возвращает MaterialMap.Find(InMaterialName)
```

<a id="sym-405445"></a>

## FAbcImportLogger::AddImportMessage

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportLogger.cpp, строка 9 · function

```
void FAbcImportLogger::AddImportMessage(const TSharedRef<FTokenizedMessage> Message)
```

AST · строки 9–14

```
11 Вызывает MessageLock.Lock()
12 Вызывает TokenizedErrorMessages.Add(Message)
13 Вызывает MessageLock.Unlock()
```

<a id="sym-405446"></a>

## FAbcImportLogger::OutputMessages

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportLogger.cpp, строка 16 · function

```
void FAbcImportLogger::OutputMessages(const FString & PageName)
```

AST · строки 16–28

```
18 Объявляет — static const FName LogName = "AssetTools";
19 Объявляет — FMessageLog MessageLog(LogName);
20 Вызывает MessageLog.NewPage(FText::FromString(PageName))
22 Вызывает MessageLock.Lock()
23 Вызывает MessageLog.AddMessages(TokenizedErrorMessages)
24 Вызывает TokenizedErrorMessages.Empty()
25 Вызывает MessageLock.Unlock()
27 Вызывает MessageLog.Open()
```

<a id="sym-405447"></a>

## FAbcImportLogger::RetrieveMessages

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportLogger.cpp, строка 30 · function

```
TArray<TSharedRef<FTokenizedMessage>> FAbcImportLogger::RetrieveMessages()
```

Возвращает результат MoveTemp с аргументами TokenizedErrorMessages. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает MoveTemp(TokenizedErrorMessages)
```

<a id="sym-405448"></a>

## UAbcImportSettings::UAbcImportSettings

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportSettings.cpp, строка 9 · function

```
UAbcImportSettings::UAbcImportSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–14

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в ImportType значение EAlembicImportType::StaticMesh
13 Записывает в bReimport значение false
```

<a id="sym-405449"></a>

## UAbcImportSettings::Get

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportSettings.cpp, строка 16 · function

```
UAbcImportSettings * UAbcImportSettings::Get()
```

AST · строки 16–27

```
18 Объявляет — static UAbcImportSettings* DefaultSettings = nullptr;
19 Если (!DefaultSettings)
22   Записывает в DefaultSettings значение DuplicateObject(GetMutableDefault<UAbcImportSettings>(), GetTransientPackage())
23   Вызывает DefaultSettings->AddToRoot()
26 Возвращает DefaultSettings
```

<a id="sym-405450"></a>

## UAbcImportSettings::Serialize

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportSettings.cpp, строка 29 · function

```
void UAbcImportSettings::Serialize(FArchive & Archive)
```

AST · строки 29–42

```
31 Вызывает Super::Serialize( Archive )
33 Вызывает Archive.UsingCustomVersion(FReleaseObjectVersion::GUID)
35 Если (Archive.IsLoading() && Archive.CustomVer(FReleaseObjectVersion::GUID) < FReleaseObjectVersion::AbcVelocitiesSupport)
37   Если (GeometryCacheSettings.bCalculateMotionVectorsDuringImport_DEPRECATED)
39     Записывает в GeometryCacheSettings.MotionVectors значение EAbcGeometryCacheMotionVectorsImport::CalculateMotionVectorsDuringImport
```

<a id="sym-405451"></a>

## FAbcImportSettingsCustomization::CustomizeDetails

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportSettingsCustomization.cpp, строка 15 · function

```
void FAbcImportSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & LayoutBuilder)
```

AST · строки 15–83

```
17 Объявляет — TSharedRef<IPropertyHandle> ImportType = LayoutBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UAbcImportSettings, ImportType));
19 Объявляет — uint8 EnumValue;
20 Вызывает ImportType->GetValue(EnumValue)
21 Объявляет — IDetailCategoryBuilder& CompressionBuilder = LayoutBuilder.EditCategory("Compression");
22 Вызывает CompressionBuilder.SetCategoryVisibility(EnumValue == (uint8)EAlembicImportType::Skeletal)
24 Объявляет — IDetailCategoryBuilder& StaticMeshBuilder = LayoutBuilder.EditCategory("StaticMesh");
25 Вызывает StaticMeshBuilder.SetCategoryVisibility(EnumValue == (uint8)EAlembicImportType::StaticMesh)
27 Объявляет — IDetailCategoryBuilder& GeomCacheBuilder = LayoutBuilder.EditCategory("GeometryCache");
28 Вызывает GeomCacheBuilder.SetCategoryVisibility(EnumValue == (uint8)EAlembicImportType::GeometryCache)
30 Объявляет — FSimpleDelegate OnImportTypeChangedDelegate = FSimpleDelegate::CreateSP(this, &FAbcImportSettingsCustomization::OnImportTypeChanged, &LayoutBuilder);
31 Вызывает ImportType->SetOnPropertyValueChanged(OnImportTypeChangedDelegate)
33 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
34 Вызывает LayoutBuilder.GetObjectsBeingCustomized(Objects)
37 Объявляет — TWeakObjectPtr<UObject>* SettingsObject = Objects.FindByPredicate([](const TWeakObjectPtr<UObject>& Object) { return Object->IsA<UAbcImportSettings>(); } );
39 Объявляет — UAbcImportSettings* CurrentSettings = SettingsObject ? Cast<UAbcImportSettings>(SettingsObject->Get()) : nullptr;
41 Если (CurrentSettings)
43   Если (CurrentSettings->bReimport)
45     Объявляет — UEnum* ImportTypeEnum = StaticEnum<EAlembicImportType>();
46     Объявляет — static FText RestrictReason = NSLOCTEXT("AlembicImportFactory", "ReimportRestriction", "Unable to change type while reimporting");
47     Объявляет — TSharedPtr<FPropertyRestriction> EnumRestriction = MakeShareable(new FPropertyRestriction(RestrictReason));
49     Цикл — for (uint8 EnumIndex = 0; EnumIndex < (ImportTypeEnum->GetMaxEnumValue() + 1); ++EnumIndex)
51       Если (EnumValue != EnumIndex)
53         Вызывает EnumRestriction->AddDisabledValue(ImportTypeEnum->GetNameStringByIndex(EnumIndex))
56     Вызывает ImportType->AddRestriction(EnumRestriction.ToSharedRef())
58   Иначе
60     Объявляет — static bool bGeometryCacheAllowed = []() -> bool { IAssetTools& AssetTools = FAssetToolsModule::GetModule().Get(); TSharedPtr<FPathPermissionList> AssetClassPermissionList = AssetTools.GetAssetClassPathPermissionList(EAssetClassAction::ImportAsset); if (AssetClassPermissionList && AssetClassPermissionList->HasFiltering()) { return AssetClassPermissionList->PassesFilter(TEXT("/Script/GeometryCache.GeometryCache")); } return true; }();
72     Объявляет — UEnum* ImportTypeEnum = StaticEnum<EAlembicImportType>();
73     Объявляет — static FText RestrictReason = NSLOCTEXT("AlembicImportFactory", "ImportRestriction", "Geometry Cache import disabled");
74     Объявляет — TSharedPtr<FPropertyRestriction> EnumRestriction = MakeShareable(new FPropertyRestriction(RestrictReason));
76     Если (!bGeometryCacheAllowed)
78       Вызывает EnumRestriction->AddHiddenValue(ImportTypeEnum->GetNameStringByValue((uint8)EAlembicImportType::GeometryCache))
79       Вызывает ImportType->AddRestriction(EnumRestriction.ToSharedRef())
```

<a id="sym-405452"></a>

## FAbcImportSettingsCustomization::CustomizeDetails::__anon444e0f2f0102

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportSettingsCustomization.cpp, строка 37 · function

```
FAbcImportSettingsCustomization::CustomizeDetails::__anon444e0f2f0102(const TWeakObjectPtr<UObject>& Object)
```

Лямбда AST · строки 37–37

```
37 Захват лямбды — []
37 Возвращает Object->IsA<UAbcImportSettings>()
```

<a id="sym-405453"></a>

## FAbcImportSettingsCustomization::CustomizeDetails::__anon444e0f2f0202

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportSettingsCustomization.cpp, строка 61 · function

```
bool FAbcImportSettingsCustomization::CustomizeDetails::__anon444e0f2f0202()
```

Лямбда AST · строки 61–70

```
60 Захват лямбды — []
62 Объявляет — IAssetTools& AssetTools = FAssetToolsModule::GetModule().Get();
63 Объявляет — TSharedPtr<FPathPermissionList> AssetClassPermissionList = AssetTools.GetAssetClassPathPermissionList(EAssetClassAction::ImportAsset);
64 Если (AssetClassPermissionList && AssetClassPermissionList->HasFiltering())
66   Возвращает AssetClassPermissionList->PassesFilter(TEXT("/Script/GeometryCache.GeometryCache"))
69 Возвращает true
```

<a id="sym-405454"></a>

## FAbcImportSettingsCustomization::MakeInstance

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportSettingsCustomization.cpp, строка 85 · function

```
TSharedRef<IDetailCustomization> FAbcImportSettingsCustomization::MakeInstance()
```

AST · строки 85–88

```
87 Возвращает MakeShareable(new FAbcImportSettingsCustomization())
```

<a id="sym-405455"></a>

## FAbcImportSettingsCustomization::OnImportTypeChanged

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportSettingsCustomization.cpp, строка 90 · function

```
void FAbcImportSettingsCustomization::OnImportTypeChanged(IDetailLayoutBuilder * LayoutBuilder)
```

Передаёт управление LayoutBuilder->ForceRefreshDetails без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает LayoutBuilder->ForceRefreshDetails()
```

<a id="sym-405456"></a>

## FAbcSamplingSettingsCustomization::MakeInstance

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportSettingsCustomization.cpp, строка 95 · function

```
TSharedRef<IPropertyTypeCustomization> FAbcSamplingSettingsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FAbcSamplingSettingsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает MakeShareable(new FAbcSamplingSettingsCustomization)
```

<a id="sym-405457"></a>

## FAbcSamplingSettingsCustomization::CustomizeChildren

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportSettingsCustomization.cpp, строка 100 · function

```
void FAbcSamplingSettingsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 100–125

```
102 Объявляет — uint32 NumChildren;
103 Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
105 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
107   Объявляет — TSharedRef<IPropertyHandle> ChildHandle = StructPropertyHandle->GetChildHandle(ChildIndex).ToSharedRef();
110   Если (ChildHandle->IsCustomized())
112     Переходит к следующей итерации — continue;
115   Если (ChildHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(FAbcSamplingSettings, SamplingType))
117     Записывает в SamplingTypeHandle значение ChildHandle
120   Объявляет — IDetailPropertyRow& Property = StructBuilder.AddProperty(ChildHandle);
121   Объявляет — static const FName EditConditionName = "EnumCondition";
122   Объявляет — int32 EnumCondition = ChildHandle->GetIntMetaData(EditConditionName);
123   Вызывает Property.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FAbcSamplingSettingsCustomization::ArePropertiesVisible, EnumCondition)))
```

<a id="sym-405458"></a>

## FAbcSamplingSettingsCustomization::ArePropertiesVisible

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportSettingsCustomization.cpp, строка 127 · function

```
EVisibility FAbcSamplingSettingsCustomization::ArePropertiesVisible(const int32 VisibleType) const
```

AST · строки 127–136

```
129 Объявляет — uint8 Value = 0;
130 Если (SamplingTypeHandle.IsValid() && (SamplingTypeHandle->GetValue(Value) == FPropertyAccess::Success))
132   Возвращает (Value == (uint8)VisibleType || VisibleType == 0) ? EVisibility::Visible : EVisibility::Collapsed
135 Возвращает EVisibility::Visible
```

<a id="sym-405459"></a>

## FAbcCompressionSettingsCustomization::MakeInstance

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportSettingsCustomization.cpp, строка 138 · function

```
TSharedRef<IPropertyTypeCustomization> FAbcCompressionSettingsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FAbcCompressionSettingsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает MakeShareable(new FAbcCompressionSettingsCustomization)
```

<a id="sym-405460"></a>

## FAbcCompressionSettingsCustomization::CustomizeChildren

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportSettingsCustomization.cpp, строка 143 · function

```
void FAbcCompressionSettingsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 143–162

```
145 Объявляет — uint32 NumChildren;
146 Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
148 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
150   Объявляет — TSharedRef<IPropertyHandle> ChildHandle = StructPropertyHandle->GetChildHandle(ChildIndex).ToSharedRef();
152   Если (ChildHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(FAbcCompressionSettings, BaseCalculationType))
154     Записывает в BaseCalculationTypeHandle значение ChildHandle
157   Объявляет — IDetailPropertyRow& Property = StructBuilder.AddProperty(ChildHandle);
158   Объявляет — static const FName EditConditionName = "EnumCondition";
159   Объявляет — int32 EnumCondition = ChildHandle->GetIntMetaData(EditConditionName);
160   Вызывает Property.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FAbcCompressionSettingsCustomization::ArePropertiesVisible, EnumCondition)))
```

<a id="sym-405461"></a>

## FAbcCompressionSettingsCustomization::ArePropertiesVisible

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportSettingsCustomization.cpp, строка 164 · function

```
EVisibility FAbcCompressionSettingsCustomization::ArePropertiesVisible(const int32 VisibleType) const
```

AST · строки 164–173

```
166 Объявляет — uint8 Value = 0;
167 Если (BaseCalculationTypeHandle.IsValid() && (BaseCalculationTypeHandle->GetValue(Value) == FPropertyAccess::Success))
169   Возвращает (Value == (uint8)VisibleType || VisibleType == 0) ? EVisibility::Visible : EVisibility::Collapsed
172 Возвращает EVisibility::Visible
```

<a id="sym-405462"></a>

## FAbcConversionSettingsCustomization::MakeInstance

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportSettingsCustomization.cpp, строка 175 · function

```
TSharedRef<IPropertyTypeCustomization> FAbcConversionSettingsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FAbcConversionSettingsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает MakeShareable(new FAbcConversionSettingsCustomization)
```

<a id="sym-405463"></a>

## FAbcConversionSettingsCustomization::CustomizeChildren

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportSettingsCustomization.cpp, строка 180 · function

```
void FAbcConversionSettingsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 180–210

```
182 Объявляет — FSimpleDelegate OnPresetChanged = FSimpleDelegate::CreateSP(this, &FAbcConversionSettingsCustomization::OnConversionPresetChanged);
183 Объявляет — FSimpleDelegate OnValueChanged = FSimpleDelegate::CreateSP(this, &FAbcConversionSettingsCustomization::OnConversionValueChanged);
185 Объявляет — TArray<void*> StructPtrs;
186 Вызывает StructPropertyHandle->AccessRawData(StructPtrs)
187 Если (StructPtrs.Num() == 1)
189   Записывает в Settings значение (FAbcConversionSettings*)StructPtrs[0]
192 Объявляет — uint32 NumChildren;
193 Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
194 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
196   Объявляет — TSharedRef<IPropertyHandle> ChildHandle = StructPropertyHandle->GetChildHandle(ChildIndex).ToSharedRef();
198   Если (ChildHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(FAbcConversionSettings, Preset))
200     Вызывает ChildHandle->SetOnPropertyValueChanged(OnPresetChanged)
202   Иначе
204     Вызывает ChildHandle->SetOnPropertyValueChanged(OnValueChanged)
205     Вызывает ChildHandle->SetOnChildPropertyValueChanged(OnValueChanged)
208   Объявляет — IDetailPropertyRow& Property = StructBuilder.AddProperty(ChildHandle);
```

<a id="sym-405464"></a>

## FAbcConversionSettingsCustomization::OnConversionPresetChanged

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportSettingsCustomization.cpp, строка 212 · function

```
void FAbcConversionSettingsCustomization::OnConversionPresetChanged()
```

AST · строки 212–238

```
214 Если (Settings)
217   Выбор ветви — switch (Settings->Preset)
219     Ветка EAbcConversionPreset::Max
221       Записывает в Settings->bFlipU значение false
222       Записывает в Settings->bFlipV значение true
223       Записывает в Settings->Scale значение FVector(1.0f, -1.0f, 1.0f)
224       Записывает в Settings->Rotation значение FVector::ZeroVector
225       Выходит из ближайшего цикла или switch — break;
228     Ветка EAbcConversionPreset::Maya
230       Записывает в Settings->bFlipU значение false
231       Записывает в Settings->bFlipV значение true
232       Записывает в Settings->Scale значение FVector(1.0f, -1.0f, 1.0f)
233       Записывает в Settings->Rotation значение FVector(90.0f, 0.0f, 0)
234       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-405465"></a>

## FAbcConversionSettingsCustomization::OnConversionValueChanged

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportSettingsCustomization.cpp, строка 240 · function

```
void FAbcConversionSettingsCustomization::OnConversionValueChanged()
```

Выполняет присваивание Settings->Preset из EAbcConversionPreset::Custom. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 240–244

```
243 Записывает в Settings->Preset значение EAbcConversionPreset::Custom
```

<a id="sym-405466"></a>

## FAbcImportSettingsCustomization::CustomizeDetails

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportSettingsCustomization.h, строка 16 · prototype

```
void FAbcImportSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & LayoutBuilder)
```

[Разбор связанной реализации](symbols-0406.md#sym-405451)

Комментарий исходника

```
Begin IDetailCustomization interface
```

<a id="sym-405467"></a>

## FAbcImportSettingsCustomization::MakeInstance

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportSettingsCustomization.h, строка 21 · prototype

```
TSharedRef<IDetailCustomization> FAbcImportSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0406.md#sym-405454)

Комментарий исходника

```
Creates a new instance.
```

<a id="sym-405468"></a>

## FAbcImportSettingsCustomization::OnImportTypeChanged

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportSettingsCustomization.h, строка 23 · prototype

```
void FAbcImportSettingsCustomization::OnImportTypeChanged(IDetailLayoutBuilder * LayoutBuilder)
```

[Разбор связанной реализации](symbols-0406.md#sym-405455)

<a id="sym-405469"></a>

## FAbcSamplingSettingsCustomization::MakeInstance

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportSettingsCustomization.h, строка 34 · prototype

```
TSharedRef<IPropertyTypeCustomization> FAbcSamplingSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0406.md#sym-405456)

<a id="sym-405470"></a>

## FAbcSamplingSettingsCustomization::FAbcSamplingSettingsCustomization

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportSettingsCustomization.h, строка 36 · function

```
FAbcSamplingSettingsCustomization::FAbcSamplingSettingsCustomization()
```

AST · строки 36–37

```
37 Пустое тело функции.
```

<a id="sym-405471"></a>

## FAbcSamplingSettingsCustomization::~FAbcSamplingSettingsCustomization

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportSettingsCustomization.h, строка 39 · prototype

```
FAbcSamplingSettingsCustomization::~FAbcSamplingSettingsCustomization()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-405472"></a>

## FAbcSamplingSettingsCustomization::CustomizeHeader

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportSettingsCustomization.h, строка 42 · function

```
void FAbcSamplingSettingsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-405473"></a>

## FAbcSamplingSettingsCustomization::CustomizeChildren

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportSettingsCustomization.h, строка 43 · prototype

```
void FAbcSamplingSettingsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0406.md#sym-405457)

<a id="sym-405474"></a>

## FAbcSamplingSettingsCustomization::ArePropertiesVisible

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportSettingsCustomization.h, строка 47 · prototype

```
EVisibility FAbcSamplingSettingsCustomization::ArePropertiesVisible(const int32 VisibleType) const
```

[Разбор связанной реализации](symbols-0406.md#sym-405458)

<a id="sym-405475"></a>

## FAbcCompressionSettingsCustomization::MakeInstance

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportSettingsCustomization.h, строка 56 · prototype

```
TSharedRef<IPropertyTypeCustomization> FAbcCompressionSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0406.md#sym-405459)

<a id="sym-405476"></a>

## FAbcCompressionSettingsCustomization::FAbcCompressionSettingsCustomization

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportSettingsCustomization.h, строка 58 · function

```
FAbcCompressionSettingsCustomization::FAbcCompressionSettingsCustomization()
```

AST · строки 58–59

```
59 Пустое тело функции.
```

<a id="sym-405477"></a>

## FAbcCompressionSettingsCustomization::~FAbcCompressionSettingsCustomization

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportSettingsCustomization.h, строка 61 · prototype

```
FAbcCompressionSettingsCustomization::~FAbcCompressionSettingsCustomization()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-405478"></a>

## FAbcCompressionSettingsCustomization::CustomizeHeader

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportSettingsCustomization.h, строка 64 · function

```
void FAbcCompressionSettingsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-405479"></a>

## FAbcCompressionSettingsCustomization::CustomizeChildren

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportSettingsCustomization.h, строка 65 · prototype

```
void FAbcCompressionSettingsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0406.md#sym-405460)

<a id="sym-405480"></a>

## FAbcCompressionSettingsCustomization::ArePropertiesVisible

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportSettingsCustomization.h, строка 69 · prototype

```
EVisibility FAbcCompressionSettingsCustomization::ArePropertiesVisible(const int32 VisibleType) const
```

[Разбор связанной реализации](symbols-0406.md#sym-405461)

<a id="sym-405481"></a>

## FAbcConversionSettingsCustomization::MakeInstance

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportSettingsCustomization.h, строка 77 · prototype

```
TSharedRef<IPropertyTypeCustomization> FAbcConversionSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0406.md#sym-405462)

<a id="sym-405482"></a>

## FAbcConversionSettingsCustomization::FAbcConversionSettingsCustomization

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportSettingsCustomization.h, строка 79 · function

```
FAbcConversionSettingsCustomization::FAbcConversionSettingsCustomization()
```

AST · строки 79–79

```
79 Инициализирует — : Settings(nullptr)
79 Пустое тело функции.
```

<a id="sym-405483"></a>

## FAbcConversionSettingsCustomization::~FAbcConversionSettingsCustomization

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportSettingsCustomization.h, строка 80 · prototype

```
FAbcConversionSettingsCustomization::~FAbcConversionSettingsCustomization()
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-405484"></a>

## FAbcConversionSettingsCustomization::CustomizeHeader

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportSettingsCustomization.h, строка 83 · function

```
void FAbcConversionSettingsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-405485"></a>

## FAbcConversionSettingsCustomization::CustomizeChildren

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportSettingsCustomization.h, строка 84 · prototype

```
void FAbcConversionSettingsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0406.md#sym-405463)

<a id="sym-405486"></a>

## FAbcConversionSettingsCustomization::OnConversionPresetChanged

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportSettingsCustomization.h, строка 88 · prototype

```
void FAbcConversionSettingsCustomization::OnConversionPresetChanged()
```

[Разбор связанной реализации](symbols-0406.md#sym-405464)

<a id="sym-405487"></a>

## FAbcConversionSettingsCustomization::OnConversionValueChanged

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportSettingsCustomization.h, строка 89 · prototype

```
void FAbcConversionSettingsCustomization::OnConversionValueChanged()
```

[Разбор связанной реализации](symbols-0406.md#sym-405465)

<a id="sym-405488"></a>

## AbcImporterUtilities::ConvertAlembicMatrix

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.cpp, строка 43 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END FMatrix AbcImporterUtilities::ConvertAlembicMatrix(const Alembic::Abc::M44d & AbcMatrix)
```

AST · строки 43–52

```
45 Объявляет — FMatrix Matrix;
46 Цикл — for (uint32 i = 0; i < 16; ++i)
48   Записывает в Matrix.M[i >> 2][i % 4] значение (float)AbcMatrix.getValue()[i]
51 Возвращает Matrix
```

<a id="sym-405489"></a>

## AbcImporterUtilities::GenerateMaterialIndicesFromFaceSets

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.cpp, строка 54 · function

```
uint32 AbcImporterUtilities::GenerateMaterialIndicesFromFaceSets(Alembic::AbcGeom::IPolyMeshSchema & Schema,const Alembic::Abc::ISampleSelector FrameSelector,TArray<int32> & MaterialIndicesOut)
```

AST · строки 54–98

```
57 Объявляет — std::vector<std::string> FaceSetNames;
58 Вызывает Schema.getFaceSetNames(FaceSetNames)
60 Если (FaceSetNames.size() == 0)
62   Возвращает 1
66 Объявляет — uint32 NumUniqueFaceSets = 0;
69 Цикл — for (uint32 FaceSetIndex = 0; FaceSetIndex < FaceSetNames.size(); ++FaceSetIndex)
71   Объявляет — const std::string& FaceSetName = FaceSetNames[FaceSetIndex];
73   Объявляет — Alembic::AbcGeom::IFaceSet FaceSet = Schema.getFaceSet(FaceSetName);
74   Объявляет — Alembic::AbcGeom::IFaceSetSchema FaceSetSchema = FaceSet.getSchema();
75   Объявляет — Alembic::AbcGeom::IFaceSetSchema::Sample FaceSetSample;
76   Вызывает FaceSetSchema.get(FaceSetSample, FrameSelector)
79   Объявляет — Alembic::Abc::Int32ArraySamplePtr Faces = FaceSetSample.getFaces();
80   Объявляет — const bool bFacesAvailable = (Faces != nullptr);
81   Объявляет — const int NumFaces = Faces->size();
84   Цикл — for (int32 i = 0; i < NumFaces && NumFaces < MaterialIndicesOut.Num(); ++i)
86     Объявляет — const int32 FaceIndex = Faces->get()[i];
87     Если (MaterialIndicesOut.IsValidIndex(FaceIndex))
89       Записывает в MaterialIndicesOut[FaceIndex] значение FaceSetIndex
94   Операция — NumUniqueFaceSets++
97 Возвращает NumUniqueFaceSets
```

<a id="sym-405490"></a>

## AbcImporterUtilities::RetrieveFaceSetNames

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.cpp, строка 100 · function

```
void AbcImporterUtilities::RetrieveFaceSetNames(Alembic::AbcGeom::IPolyMeshSchema & Schema,TArray<FString> & NamesOut)
```

AST · строки 100–115

```
103 Объявляет — std::vector<std::string> FaceSetNames;
104 Вызывает Schema.getFaceSetNames(FaceSetNames)
106 Перебор — for (const std::string& Name : FaceSetNames)
108   Вызывает NamesOut.Add(FString(Name.c_str()))
111 Если (NamesOut.IsEmpty())
113   Вызывает NamesOut.Add(FAbcFile::NoFaceSetNameStr)
```

<a id="sym-405491"></a>

## AbcImporterUtilities::TriangulateIndexBuffer

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.cpp, строка 117 · function

```
void AbcImporterUtilities::TriangulateIndexBuffer(const TArray<uint32> & InFaceCounts,TArray<uint32> & InOutIndices)
```

AST · строки 117–153

```
119 Вызывает check(InFaceCounts.Num() > 0)
120 Вызывает check(InOutIndices.Num() > 0)
122 Объявляет — TArray<uint32> NewIndices;
123 Вызывает NewIndices.Reserve(InFaceCounts.Num() * 4)
125 Объявляет — uint32 Index = 0;
126 Перебор — for (const uint32 NumIndicesForFace : InFaceCounts)
128   Если (NumIndicesForFace > 3)
131     Вызывает NewIndices.Add(InOutIndices[Index])
132     Вызывает NewIndices.Add(InOutIndices[Index + 1])
133     Вызывает NewIndices.Add(InOutIndices[Index + 3])
137     Вызывает NewIndices.Add(InOutIndices[Index + 3])
138     Вызывает NewIndices.Add(InOutIndices[Index + 1])
139     Вызывает NewIndices.Add(InOutIndices[Index + 2])
141   Иначе
143     Вызывает NewIndices.Add(InOutIndices[Index])
144     Вызывает NewIndices.Add(InOutIndices[Index + 1])
145     Вызывает NewIndices.Add(InOutIndices[Index + 2])
148   Обновляет Index операцией += с NumIndicesForFace
152 Записывает в InOutIndices значение NewIndices
```

<a id="sym-405492"></a>

## AbcImporterUtilities::TriangulateMaterialIndices

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.cpp, строка 155 · function

```
void AbcImporterUtilities::TriangulateMaterialIndices(const TArray<uint32> & InFaceCounts,TArray<int32> & InOutData)
```

AST · строки 155–179

```
157 Вызывает check(InFaceCounts.Num() > 0)
158 Вызывает check(InOutData.Num() > 0)
160 Объявляет — TArray<int32> NewData;
161 Вызывает NewData.Reserve(InFaceCounts.Num() * 2)
163 Цикл — for (int32 Index = 0; Index < InFaceCounts.Num(); ++Index)
165   Объявляет — const uint32 NumIndicesForFace = InFaceCounts[Index];
166   Если (NumIndicesForFace == 4)
168     Вызывает NewData.Add(InOutData[Index])
169     Вызывает NewData.Add(InOutData[Index])
171   Иначе
173     Вызывает NewData.Add(InOutData[Index])
178 Записывает в InOutData значение NewData
```

<a id="sym-405493"></a>

## AbcImporterUtilities::GenerateAbcMeshSampleForFrame

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.cpp, строка 181 · function

```
FAbcMeshSample * AbcImporterUtilities::GenerateAbcMeshSampleForFrame(const Alembic::AbcGeom::IPolyMeshSchema & Schema,const Alembic::Abc::ISampleSelector FrameSelector,const ESampleReadFlags ReadFlags,const bool bFirstFrame)
```

AST · строки 181–192

```
183 Объявляет — FAbcMeshSample* Sample = new FAbcMeshSample();
185 Если (!GenerateAbcMeshSampleDataForFrame(Schema, FrameSelector, Sample, ReadFlags, bFirstFrame))
187   Операция — delete Sample
188   Записывает в Sample значение nullptr
191 Возвращает Sample
```

<a id="sym-405494"></a>

## AbcImporterUtilities::GenerateAbcMeshSampleReadFlags

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.cpp, строка 194 · function

```
ESampleReadFlags AbcImporterUtilities::GenerateAbcMeshSampleReadFlags(const Alembic::AbcGeom::IPolyMeshSchema & Schema)
```

AST · строки 194–296

```
196 Объявляет — ESampleReadFlags Flags = ESampleReadFlags::Default;
198 Если (Schema.getPositionsProperty().valid() && !Schema.getPositionsProperty().isConstant())
200   Обновляет Flags операцией |= с ESampleReadFlags::Positions
203 Если (Schema.getVelocitiesProperty().valid() && !Schema.getVelocitiesProperty().isConstant())
205   Обновляет Flags операцией |= с ESampleReadFlags::Velocities
208 Если (Schema.getFaceIndicesProperty().valid() && !Schema.getFaceIndicesProperty().isConstant())
210   Обновляет Flags операцией |= с ESampleReadFlags::Indices
213 Если (Schema.getNormalsParam().valid() && !Schema.getNormalsParam().isConstant())
215   Обновляет Flags операцией |= с ESampleReadFlags::Normals
218 Объявляет — bool bConstantUVs = Schema.getUVsParam().valid() && Schema.getUVsParam().isConstant();
219 Объявляет — Alembic::AbcGeom::ICompoundProperty GeomParams = Schema.getArbGeomParams();
220 Если (GeomParams.valid() && !bConstantUVs)
222   Объявляет — const int32 NumGeomParams = GeomParams.getNumProperties();
223   Цикл — for (int32 GeomParamIndex = 0; GeomParamIndex < NumGeomParams; ++GeomParamIndex)
225     Объявляет — Alembic::AbcGeom::IV2fGeomParam UVSetProperty;
226     Объявляет — auto PropertyHeader = GeomParams.getPropertyHeader(GeomParamIndex);
227     Если (Alembic::AbcGeom::IV2fGeomParam::matches(PropertyHeader))
229       Записывает в UVSetProperty значение Alembic::AbcGeom::IV2fGeomParam(GeomParams, PropertyHeader.getName())
230       Обновляет bConstantUVs операцией &= с UVSetProperty.isConstant()
235 Если (!bConstantUVs)
237   Обновляет Flags операцией |= с ESampleReadFlags::UVs
240 Объявляет — Alembic::AbcGeom::IC3fGeomParam Color3Property;
241 Объявляет — Alembic::AbcGeom::IC4fGeomParam Color4Property;
243 Объявляет — bool bConstantColors = true;
244 Если (GeomParams.valid())
246   Объявляет — const int32 NumGeomParams = GeomParams.getNumProperties();
247   Цикл — for (int32 GeomParamIndex = 0; GeomParamIndex < NumGeomParams; ++GeomParamIndex)
249     Объявляет — auto PropertyHeader = GeomParams.getPropertyHeader(GeomParamIndex);
250     Если (Alembic::AbcGeom::IC3fGeomParam::matches(PropertyHeader))
252       Записывает в Color3Property значение Alembic::AbcGeom::IC3fGeomParam(GeomParams, PropertyHeader.getName())
253       Обновляет bConstantColors операцией &= с Color3Property.isConstant()
255     Иначе
255       Если (Alembic::AbcGeom::IC4fGeomParam::matches(PropertyHeader))
257         Записывает в Color4Property значение Alembic::AbcGeom::IC4fGeomParam(GeomParams, PropertyHeader.getName())
258         Обновляет bConstantColors операцией &= с Color4Property.isConstant()
263 Если (!bConstantColors)
265   Обновляет Flags операцией |= с ESampleReadFlags::Colors
269 Объявляет — Alembic::AbcGeom::IPolyMeshSchema* MutableSchema = const_cast<Alembic::AbcGeom::IPolyMeshSchema*>(&Schema);
270 Объявляет — std::vector<std::string> FaceSetNames;
271 Вызывает MutableSchema->getFaceSetNames(FaceSetNames)
272 Объявляет — bool bConstantFaceSets = true;
273 Цикл — for (int32 FaceSetIndex = 0; FaceSetIndex < FaceSetNames.size(); ++FaceSetIndex)
275   Объявляет — const std::string& FaceSetName = FaceSetNames[FaceSetIndex];
277   Если (!MutableSchema->hasFaceSet(FaceSetName))
279     Переходит к следующей итерации — continue;
282   Объявляет — Alembic::AbcGeom::IFaceSet FaceSet = MutableSchema->getFaceSet(FaceSetName);
283   Объявляет — Alembic::AbcGeom::IFaceSetSchema FaceSetSchema = FaceSet.getSchema();
284   Обновляет bConstantFaceSets операцией &= с FaceSetSchema.isConstant()
290 Обновляет Flags операцией |= с ESampleReadFlags::MaterialIndices
295 Возвращает Flags
```

<a id="sym-405495"></a>

## AbcImporterUtilities::GenerateSmoothingGroups

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.cpp, строка 300 · function

```
void AbcImporterUtilities::GenerateSmoothingGroups(TMultiMap<uint32,uint32> & TouchingFaces,const TArray<FVector3f> & FaceNormals,TArray<uint32> & FaceSmoothingGroups,uint32 & HighestSmoothingGroup,const float HardAngleDotThreshold)
```

AST · строки 300–431

```
304 Объявляет — const bool bZeroThreshold = FMath::IsNearlyZero(HardAngleDotThreshold);
307 Объявляет — TMultiMap<uint32, uint32> SmoothingGroupConnectedFaces;
309 Объявляет — const int32 NumFaces = FaceNormals.Num();
310 Вызывает SmoothingGroupConnectedFaces.Reserve(NumFaces * 3)
311 Цикл — for (int32 FaceIndex = 0; FaceIndex < NumFaces; ++FaceIndex)
314   Объявляет — TArray<uint32> ConnectedFaceIndices;
315   Вызывает TouchingFaces.MultiFind(FaceIndex, ConnectedFaceIndices)
318   Объявляет — const FVector3f FaceNormal = FaceNormals[FaceIndex];
320   Цикл — for (int32 i = 0; i < ConnectedFaceIndices.Num(); ++i)
322     Объявляет — const uint32 ConnectedFaceIndex = ConnectedFaceIndices[i];
323     Объявляет — const FVector3f ConnectedFaceNormal = FaceNormals[ConnectedFaceIndex];
326     Объявляет — const float DotProduct = FMath::Clamp(FMath::Abs(FaceNormal | ConnectedFaceNormal), 0.0f, 1.0f);
329     Если (DotProduct > HardAngleDotThreshold || (bZeroThreshold && FMath::IsNearlyZero(DotProduct)))
332       Вызывает SmoothingGroupConnectedFaces.Add(FaceIndex, ConnectedFaceIndex)
333       Вызывает SmoothingGroupConnectedFaces.Add(ConnectedFaceIndex, FaceIndex)
337   Записывает в FaceSmoothingGroups[FaceIndex] значение INDEX_NONE
341 Объявляет — TArray<TArray<uint32, TInlineAllocator<12>>> FaceData;
342 Объявляет — int32 FaceIndex = 0;
343 Объявляет — int32 CurrentFaceIndex = 0;
344 Объявляет — int32 CurrentRecursionDepth = 0;
345 Объявляет — int32 PreviousRecursionDepth = 0;
346 Объявляет — int32 ProcessedFaces = 1;
347 Объявляет — int32 SmoothingGroupIndex = 0;
350 Цикл с условием — while (ProcessedFaces != NumFaces && CurrentFaceIndex < NumFaces)
353   Если (!FaceData.IsValidIndex(CurrentRecursionDepth))
355     Вызывает FaceData.AddDefaulted((CurrentRecursionDepth + 1) - FaceData.Num())
359   Объявляет — TArray<uint32, TInlineAllocator<12>>& ConnectedFaceIndices = FaceData[CurrentRecursionDepth];
362   Если (PreviousRecursionDepth <= CurrentRecursionDepth)
364     Вызывает ConnectedFaceIndices.Empty()
367     Если (FaceSmoothingGroups[CurrentFaceIndex] == INDEX_NONE)
369       Вызывает SmoothingGroupConnectedFaces.MultiFind(CurrentFaceIndex, ConnectedFaceIndices)
370       Записывает в FaceSmoothingGroups[CurrentFaceIndex] значение SmoothingGroupIndex
372     Иначе
375       Записывает в CurrentFaceIndex значение ++FaceIndex
376       Записывает в CurrentRecursionDepth значение 0
377       Переходит к следующей итерации — continue;
382   Записывает в PreviousRecursionDepth значение CurrentRecursionDepth
385   Если (ConnectedFaceIndices.Num())
387     Объявляет — int32 FoundFaceIndex = INDEX_NONE;
388     Цикл — for (int32 FoundConnectedFaceIndex = 0; FoundConnectedFaceIndex < ConnectedFaceIndices.Num(); ++FoundConnectedFaceIndex)
390       Объявляет — const int32 ConnectedFaceIndex = ConnectedFaceIndices[FoundConnectedFaceIndex];
391       Если (FaceSmoothingGroups[ConnectedFaceIndex] == INDEX_NONE)
393         Записывает в FoundFaceIndex значение ConnectedFaceIndex
396         Операция — ++CurrentRecursionDepth
397         Операция — ++ProcessedFaces
398         Выходит из ближайшего цикла или switch — break;
402     Если (FoundFaceIndex != INDEX_NONE)
405       Записывает в CurrentFaceIndex значение FoundFaceIndex
407       Вызывает ConnectedFaceIndices.Remove(CurrentFaceIndex)
409     Иначе
412       Операция — --CurrentRecursionDepth
415   Иначе
418     Операция — --CurrentRecursionDepth
422   Если (CurrentRecursionDepth == -1)
424     Записывает в CurrentFaceIndex значение ++FaceIndex
425     Записывает в CurrentRecursionDepth значение 0
426     Операция — ++SmoothingGroupIndex
430 Записывает в HighestSmoothingGroup значение SmoothingGroupIndex
```

<a id="sym-405496"></a>

## AbcImporterUtilities::GenerateAbcMeshSampleDataForFrame

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.cpp, строка 433 · function

```
bool AbcImporterUtilities::GenerateAbcMeshSampleDataForFrame(const Alembic::AbcGeom::IPolyMeshSchema & Schema,const Alembic::Abc::ISampleSelector FrameSelector,FAbcMeshSample * & Sample,const ESampleReadFlags ReadFlags,const bool bFirstFrame)
```

AST · строки 433–732

```
436 Объявляет — Alembic::AbcGeom::IPolyMeshSchema::Sample MeshSample;
437 Вызывает Schema.get(MeshSample, FrameSelector)
439 Объявляет — bool bRetrievalResult = true;
442 Если (EnumHasAnyFlags(ReadFlags, ESampleReadFlags::Positions))
444   Объявляет — Alembic::Abc::P3fArraySamplePtr PositionsSample = MeshSample.getPositions();
445   Обновляет bRetrievalResult операцией &= с RetrieveTypedAbcData<Alembic::Abc::P3fArraySamplePtr, FVector3f>(PositionsSample, Sample->Vertices)
446   Если (!bRetrievalResult)
448     Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Error, LOCTEXT("NoVertices", "Could not retrieve mesh vertices."));
449     Вызывает FAbcImportLogger::AddImportMessage(Message)
450     Возвращает false
454 Если (EnumHasAnyFlags(ReadFlags, ESampleReadFlags::Velocities))
456   Объявляет — const bool bVelocitiesAvailable = Schema.getVelocitiesProperty().valid();
458   Если (bVelocitiesAvailable)
460     Объявляет — Alembic::Abc::V3fArraySamplePtr VelocitiesSample = MeshSample.getVelocities();
461     Обновляет bRetrievalResult операцией &= с RetrieveTypedAbcData<Alembic::Abc::V3fArraySamplePtr, FVector3f>(VelocitiesSample, Sample->Velocities)
462     Если (!bRetrievalResult)
464       Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Error, LOCTEXT("NoVelocities", "Could not retrieve velocities. Try importing without velocities as motion vectors."));
465       Вызывает FAbcImportLogger::AddImportMessage(Message)
466       Возвращает false
471 Объявляет — TArray<uint32> FaceCounts;
472 Если (EnumHasAnyFlags(ReadFlags, ESampleReadFlags::Indices | ESampleReadFlags::UVs | ESampleReadFlags::Normals | ESampleReadFlags::Colors | ESampleReadFlags::MaterialIndices))
474   Объявляет — Alembic::Abc::Int32ArraySamplePtr FaceCountsSample = MeshSample.getFaceCounts();
475   Обновляет bRetrievalResult операцией &= с RetrieveTypedAbcData<Alembic::Abc::Int32ArraySamplePtr, uint32>(FaceCountsSample, FaceCounts)
476   Если (!bRetrievalResult)
478     Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Error, LOCTEXT("NoFaceCounts", "Could not retrieve mesh face counts."));
479     Вызывает FAbcImportLogger::AddImportMessage(Message)
480     Возвращает false
484 Объявляет — const bool bNeedsTriangulation = FaceCounts.Contains(4);
485 Если (bFirstFrame)
487   Объявляет — const uint32* Result = FaceCounts.FindByPredicate([](uint32 FaceCount) { return FaceCount < 3 || FaceCount > 4; });
488   Если (Result)
491     Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Error, FText::Format(LOCTEXT("FoundNGon", "Unable to import mesh due to a face consisting of {0} vertices, expecting triangles (3) or quads (4)."), FText::FromString(FString::FromInt((*Result)))));
492     Вызывает FAbcImportLogger::AddImportMessage(Message)
493     Возвращает false
497 Если (EnumHasAnyFlags(ReadFlags, ESampleReadFlags::Indices))
499   Объявляет — Alembic::Abc::Int32ArraySamplePtr IndicesSample = MeshSample.getFaceIndices();
500   Обновляет bRetrievalResult операцией &= с RetrieveTypedAbcData<Alembic::Abc::Int32ArraySamplePtr, uint32>(IndicesSample, Sample->Indices)
501   Если (bRetrievalResult)
504     Объявляет — const uint32 MaxIndex = IntCastChecked<uint32>(Sample->Vertices.Num());
505     Перебор — for (uint32& Index : Sample->Indices)
507       Если (Index >= MaxIndex)
509         Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Error, LOCTEXT("FoundInvalidIndex", "Unable to import mesh due to index out of bound found."));
510         Вызывает FAbcImportLogger::AddImportMessage(Message)
511         Возвращает false
515   Иначе
517     Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Error, LOCTEXT("NoIndices", "Could not retrieve mesh indices."));
518     Вызывает FAbcImportLogger::AddImportMessage(Message)
519     Возвращает false
522   Если (bNeedsTriangulation)
524     Вызывает TriangulateIndexBuffer(FaceCounts, Sample->Indices)
528 Объявляет — Alembic::AbcGeom::ICompoundProperty GeomParams = Schema.getArbGeomParams();
530 Если (EnumHasAnyFlags(ReadFlags, ESampleReadFlags::UVs))
532   Объявляет — Alembic::AbcGeom::IV2fGeomParam UVCoordinateParameter = Schema.getUVsParam();
533   Если (UVCoordinateParameter.valid())
535     Вызывает ReadUVSetData(UVCoordinateParameter, FrameSelector, Sample->UVs[0], Sample->Indices, bNeedsTriangulation, FaceCounts, Sample->Vertices.Num())
537   Иначе
539     Вызывает Sample->UVs[0].AddZeroed(Sample->Indices.Num())
542   Если (GeomParams.valid())
544     Объявляет — const int32 NumGeomParams = GeomParams.getNumProperties();
545     Цикл — for (int32 GeomParamIndex = 0; GeomParamIndex < NumGeomParams; ++GeomParamIndex)
547       Объявляет — Alembic::AbcGeom::IV2fGeomParam UVSetProperty;
548       Объявляет — auto PropertyHeader = GeomParams.getPropertyHeader(GeomParamIndex);
549       Если (Alembic::AbcGeom::IV2fGeomParam::matches(PropertyHeader))
551         Если (Sample->NumUVSets < MAX_TEXCOORDS)
553           Записывает в UVSetProperty значение Alembic::AbcGeom::IV2fGeomParam(GeomParams, PropertyHeader.getName())
554           Вызывает ReadUVSetData(UVSetProperty, FrameSelector, Sample->UVs[Sample->NumUVSets], Sample->Indices, bNeedsTriangulation, FaceCounts, Sample->Vertices.Num())
555           Операция — ++Sample->NumUVSets
557         Иначе
559           Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Warning, LOCTEXT("MaxUVs", "More than 4 UV sets found. The remaining UV sets will be ignored."));
560           Вызывает FAbcImportLogger::AddImportMessage(Message)
561           Выходит из ближайшего цикла или switch — break;
568 Если (EnumHasAnyFlags(ReadFlags, ESampleReadFlags::Normals))
570   Объявляет — Alembic::AbcGeom::IN3fGeomParam NormalParameter = Schema.getNormalsParam();
572   Объявляет — const bool bNormalsAvailable = NormalParameter.valid();
575   Объявляет — bool bConstantNormals = bNormalsAvailable && Schema.getNormalsParam().isConstant();
576   Если (bNormalsAvailable && (!bConstantNormals || (bConstantNormals && bFirstFrame)))
578     Объявляет — Alembic::Abc::N3fArraySamplePtr NormalsSample = NormalParameter.getValueProperty().getValue(FrameSelector);
579     Вызывает RetrieveTypedAbcData<Alembic::Abc::N3fArraySamplePtr, FVector3f>(NormalsSample, Sample->Normals)
581     Если (Sample->Normals.Num() > 0)
584       Объявляет — bool bIndexedNormals = NormalParameter.getIndexProperty().valid();
585       Если (bIndexedNormals)
587         Объявляет — Alembic::Abc::UInt32ArraySamplePtr NormalIndiceSample = NormalParameter.getIndexProperty().getValue(FrameSelector);
588         Объявляет — TArray<uint32> NormalIndices;
589         Вызывает RetrieveTypedAbcData<Alembic::Abc::UInt32ArraySamplePtr, uint32>(NormalIndiceSample, NormalIndices)
591         Если (bNeedsTriangulation)
593           Вызывает TriangulateIndexBuffer(FaceCounts, NormalIndices)
597         Вызывает ExpandVertexAttributeArray<FVector3f>(NormalIndices, Sample->Normals)
599       Иначе
601         Вызывает ProcessVertexAttributeArray(Sample->Indices, FaceCounts, bNeedsTriangulation, Sample->Vertices.Num(), Sample->Normals)
605       Вызывает ParallelFor(Sample->Normals.Num(), [&Sample](int32 Index) { Sample->Normals[Index].Normalize(); })
610     Иначе
610       Если (bFirstFrame)
612         Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Warning, LOCTEXT("NoNormals", "Normals were supposed to be available but none were found."));
613         Вызывает FAbcImportLogger::AddImportMessage(Message)
618 Если (EnumHasAnyFlags(ReadFlags, ESampleReadFlags::Colors))
620   Объявляет — Alembic::AbcGeom::IC3fGeomParam Color3Property;
621   Объявляет — Alembic::AbcGeom::IC4fGeomParam Color4Property;
622   Если (GeomParams.valid())
624     Объявляет — const int32 NumGeomParams = GeomParams.getNumProperties();
625     Цикл — for (int32 GeomParamIndex = 0; GeomParamIndex < NumGeomParams; ++GeomParamIndex)
627       Объявляет — auto PropertyHeader = GeomParams.getPropertyHeader(GeomParamIndex);
628       Если (Alembic::AbcGeom::IC3fGeomParam::matches(PropertyHeader))
630         Записывает в Color3Property значение Alembic::AbcGeom::IC3fGeomParam(GeomParams, PropertyHeader.getName())
632       Иначе
632         Если (Alembic::AbcGeom::IC4fGeomParam::matches(PropertyHeader))
634           Записывает в Color4Property значение Alembic::AbcGeom::IC4fGeomParam(GeomParams, PropertyHeader.getName())
639   Если (Color3Property.valid())
641     Объявляет — Alembic::Abc::C3fArraySamplePtr ColorSample = Color3Property.getValueProperty().getValue(FrameSelector);
644     Объявляет — const int32 NumEntries = ColorSample->size();
646     Объявляет — bool bSuccess = false;
648     Если (NumEntries)
650       Вызывает Sample->Colors.AddZeroed(NumEntries)
652       Цикл — for (int32 Entry = 0; Entry < NumEntries; ++Entry)
654         Объявляет — auto DataPtr = &ColorSample->get()[Entry];
655         Объявляет — auto OutDataPtr = &Sample->Colors[Entry];
656         Вызывает FMemory::Memcpy(OutDataPtr, DataPtr, sizeof(FLinearColor))
657         Записывает в Sample->Colors[Entry].A значение 1.0f
661     Объявляет — const bool bIndexedColors = Color3Property.getIndexProperty().valid();
662     Если (bIndexedColors)
664       Объявляет — Alembic::Abc::UInt32ArraySamplePtr ColorIndiceSample = Color3Property.getIndexProperty().getValue(FrameSelector);
665       Объявляет — TArray<uint32> ColorIndices;
666       Вызывает RetrieveTypedAbcData<Alembic::Abc::UInt32ArraySamplePtr, uint32>(ColorIndiceSample, ColorIndices)
668       Если (bNeedsTriangulation)
670         Вызывает TriangulateIndexBuffer(FaceCounts, ColorIndices)
674       Вызывает ExpandVertexAttributeArray<FLinearColor>(ColorIndices.Num() ? ColorIndices : Sample->Indices, Sample->Colors)
676     Иначе
678       Вызывает ProcessVertexAttributeArray(Sample->Indices, FaceCounts, bNeedsTriangulation, Sample->Vertices.Num(), Sample->Colors)
681   Иначе
681     Если (Color4Property.valid())
683       Объявляет — Alembic::AbcGeom::IC4fGeomParam::Sample sample;
684       Вызывает Color4Property.getExpanded(sample, FrameSelector)
685       Объявляет — Alembic::Abc::C4fArraySamplePtr ColorSample = Color4Property.getValueProperty().getValue(FrameSelector);
686       Вызывает RetrieveTypedAbcData<Alembic::Abc::C4fArraySamplePtr, FLinearColor>(ColorSample, Sample->Colors)
688       Объявляет — bool bIndexedColors = Color4Property.getIndexProperty().valid();
689       Если (bIndexedColors)
691         Объявляет — Alembic::Abc::UInt32ArraySamplePtr ColorIndiceSample = Color4Property.getIndexProperty().getValue(FrameSelector);
692         Объявляет — TArray<uint32> Indices;
693         Вызывает RetrieveTypedAbcData<Alembic::Abc::UInt32ArraySamplePtr, uint32>(ColorIndiceSample, Indices)
695         Если (bNeedsTriangulation)
697           Вызывает TriangulateIndexBuffer(FaceCounts, Indices)
701         Вызывает ExpandVertexAttributeArray<FLinearColor>(Indices.Num() ? Indices : Sample->Indices, Sample->Colors)
703       Иначе
705         Вызывает ProcessVertexAttributeArray(Sample->Indices, FaceCounts, bNeedsTriangulation, Sample->Vertices.Num(), Sample->Colors)
708     Иначе
710       Вызывает Sample->Colors.AddZeroed(Sample->Indices.Num())
713 Иначе
715   Если (Sample->Colors.Num() < Sample->Indices.Num())
717     Вызывает Sample->Colors.AddZeroed(Sample->Indices.Num() - Sample->Colors.Num())
722 Вызывает Sample->MaterialIndices.AddZeroed(Sample->Indices.Num() / 3)
723 Записывает в Sample->NumMaterials значение GenerateMaterialIndicesFromFaceSets(*const_cast<Alembic::AbcGeom::IPolyMeshSchema*>(&Schema), FrameSelector, Sample->MaterialIndices)
726 Если (bNeedsTriangulation)
728   Вызывает TriangulateMaterialIndices(FaceCounts, Sample->MaterialIndices)
731 Возвращает bRetrievalResult
```

<a id="sym-405497"></a>

## AbcImporterUtilities::GenerateAbcMeshSampleDataForFrame::__anonce520d610102

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.cpp, строка 487 · function

```
AbcImporterUtilities::GenerateAbcMeshSampleDataForFrame::__anonce520d610102(uint32 FaceCount)
```

Лямбда AST · строки 487–487

```
487 Захват лямбды — []
487 Возвращает FaceCount < 3 || FaceCount > 4
```

<a id="sym-405498"></a>

## AbcImporterUtilities::GenerateAbcMeshSampleDataForFrame::__anonce520d610202

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.cpp, строка 606 · function

```
AbcImporterUtilities::GenerateAbcMeshSampleDataForFrame::__anonce520d610202(int32 Index)
```

Лямбда AST · строки 606–608

```
605 Захват лямбды — [&Sample]
607 Вызывает Sample->Normals[Index].Normalize()
```

<a id="sym-405499"></a>

## AbcImporterUtilities::ReadUVSetData

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.cpp, строка 734 · function

```
void AbcImporterUtilities::ReadUVSetData(Alembic::AbcGeom::IV2fGeomParam & UVCoordinateParameter,const Alembic::Abc::ISampleSelector FrameSelector,TArray<FVector2f> & OutUVs,const TArray<uint32> & MeshIndices,const bool bNeedsTriangulation,const TArray<uint32> & FaceCounts,const int32 NumVertices)
```

AST · строки 734–766

```
736 Объявляет — Alembic::Abc::V2fArraySamplePtr UVSample = UVCoordinateParameter.getValueProperty().getValue(FrameSelector);
737 Вызывает RetrieveTypedAbcData<Alembic::Abc::V2fArraySamplePtr, FVector2f>(UVSample, OutUVs)
740 Объявляет — const bool bIndexedUVs = UVCoordinateParameter.getIndexProperty().valid();
741 Если (bIndexedUVs)
743   Объявляет — Alembic::Abc::UInt32ArraySamplePtr UVIndiceSample = UVCoordinateParameter.getIndexProperty().getValue(FrameSelector);
744   Объявляет — TArray<uint32> UVIndices;
745   Объявляет — const bool bSuccess = RetrieveTypedAbcData<Alembic::Abc::UInt32ArraySamplePtr, uint32>(UVIndiceSample, UVIndices);
746   Если (bSuccess)
748     Если (bNeedsTriangulation)
750       Вызывает TriangulateIndexBuffer(FaceCounts, UVIndices)
754     Вызывает ExpandVertexAttributeArray<FVector2f>(UVIndices, OutUVs)
756   Иначе
759     Вызывает OutUVs.AddZeroed(MeshIndices.Num())
762 Иначе
762   Если (OutUVs.Num())
764     Вызывает ProcessVertexAttributeArray(MeshIndices, FaceCounts, bNeedsTriangulation, NumVertices, OutUVs)
```

<a id="sym-405500"></a>

## AbcImporterUtilities::GenerateSmoothingGroupsIndices

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.cpp, строка 768 · function

```
void AbcImporterUtilities::GenerateSmoothingGroupsIndices(FAbcMeshSample * MeshSample,float HardEdgeAngleThreshold)
```

AST · строки 768–861

```
771 Объявляет — TMultiMap<uint32, uint32> VertexLookupMap;
774 Объявляет — TMultiMap<uint32, uint32> TouchingFaces;
777 Объявляет — TArray<FVector3f> FaceNormals;
780 Объявляет — const int32 NumFaces = MeshSample->Indices.Num() / 3;
781 Вызывает MeshSample->SmoothingGroupIndices.Empty(NumFaces)
782 Вызывает MeshSample->SmoothingGroupIndices.AddZeroed(NumFaces)
785 Объявляет — uint32 Offset = 0;
787 Цикл — for (int32 FaceIndex = 0; FaceIndex < NumFaces; ++FaceIndex)
790   Объявляет — FVector3f FaceNormal(0, 0, 0);
793   Объявляет — const int32 NumVertsForFace = 3;
796   Объявляет — const int32 TriangleIndices[3] = { 2, 1, 0 };
799   Цикл — for (int32 CornerIndex = 0; CornerIndex < NumVertsForFace; ++CornerIndex)
802     Объявляет — const uint32 TriSampleIndex = Offset + TriangleIndices[CornerIndex];
803     Объявляет — const uint32 CornerOffset = Offset + CornerIndex;
806     Объявляет — const int32 VertexIndex = MeshSample->Indices[TriSampleIndex];
809     Объявляет — TArray<const uint32*> VertexInformations;
810     Вызывает VertexLookupMap.MultiFindPointer(VertexIndex, VertexInformations)
813     Если (VertexInformations.Num() == 0)
815       Вызывает VertexLookupMap.Add(VertexIndex, FaceIndex)
817     Иначе
820       Объявляет — bool bFound = false;
821       Цикл — for (int32 VertexInfoIndex = 0; VertexInfoIndex < VertexInformations.Num(); ++VertexInfoIndex)
824         Объявляет — const uint32* StoredFaceIndex = VertexInformations[VertexInfoIndex];
825         Если (*StoredFaceIndex == FaceIndex)
827           Записывает в bFound значение true
829         Иначе
832           Вызывает TouchingFaces.AddUnique(*StoredFaceIndex, FaceIndex)
837       Если (!bFound)
839         Вызывает VertexLookupMap.Add(VertexIndex, FaceIndex)
844     Объявляет — FVector3f Normal = MeshSample->Normals[TriSampleIndex];
847     Обновляет FaceNormal операцией += с Normal
851   Обновляет Offset операцией += с NumVertsForFace
854   Вызывает FaceNormal.Normalize()
855   Вызывает FaceNormals.Add(FaceNormal)
858 Записывает в MeshSample->NumSmoothingGroups значение 0
859 Вызывает GenerateSmoothingGroups(TouchingFaces, FaceNormals, MeshSample->SmoothingGroupIndices, MeshSample->NumSmoothingGroups, HardEdgeAngleThreshold)
860 Обновляет MeshSample->NumSmoothingGroups операцией += с 1
```

<a id="sym-405501"></a>

## AbcImporterUtilities::CalculateNormals

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.cpp, строка 863 · function

```
void AbcImporterUtilities::CalculateNormals(FAbcMeshSample * Sample)
```

AST · строки 863–903

```
865 Вызывает Sample->Normals.Empty(Sample->Indices.Num())
866 Вызывает Sample->Normals.AddZeroed(Sample->Indices.Num())
868 Объявляет — const uint32 NumFaces = Sample->Indices.Num() / 3;
869 Цикл — for (uint32 FaceIndex = 0; FaceIndex < NumFaces; ++FaceIndex)
872   Объявляет — const int32 TriangleIndices[3] = { 2, 1, 0 };
873   Объявляет — const int32 FaceOffset = FaceIndex * 3;
875   Объявляет — FVector3f VertexPositions[3];
876   Объявляет — int32 VertexIndices[3];
879   Записывает в VertexIndices[0] значение Sample->Indices[FaceOffset + TriangleIndices[0]]
880   Записывает в VertexPositions[0] значение Sample->Vertices[VertexIndices[0]]
882   Записывает в VertexIndices[1] значение Sample->Indices[FaceOffset + TriangleIndices[1]]
883   Записывает в VertexPositions[1] значение Sample->Vertices[VertexIndices[1]]
885   Записывает в VertexIndices[2] значение Sample->Indices[FaceOffset + TriangleIndices[2]]
886   Записывает в VertexPositions[2] значение Sample->Vertices[VertexIndices[2]]
890   Объявляет — FVector3f N = FVector3f::CrossProduct((VertexPositions[0] - VertexPositions[1]), (VertexPositions[0] - VertexPositions[2]));
891   Вызывает N.Normalize()
894   Обновляет Sample->Normals[FaceOffset + 0] операцией += с N
895   Обновляет Sample->Normals[FaceOffset + 1] операцией += с N
896   Обновляет Sample->Normals[FaceOffset + 2] операцией += с N
899 Перебор — for (FVector3f& Normal : Sample->Normals)
901   Вызывает Normal.Normalize()
```

<a id="sym-405502"></a>

## AbcImporterUtilities::CalculateSmoothNormals

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.cpp, строка 905 · function

```
void AbcImporterUtilities::CalculateSmoothNormals(FAbcMeshSample * Sample)
```

AST · строки 905–958

```
907 Объявляет — TArray<FVector3f> PerVertexNormals;
908 Вызывает PerVertexNormals.AddZeroed(Sample->Vertices.Num())
911 Объявляет — const uint32 NumFaces = Sample->Indices.Num() / 3;
912 Цикл — for (uint32 FaceIndex = 0; FaceIndex < NumFaces; ++FaceIndex)
914   Объявляет — const int32 TriangleIndices[3] = { 2, 1, 0 };
915   Объявляет — const int32 FaceOffset = FaceIndex * 3;
918   Объявляет — int32 VertexIndices[3];
919   Объявляет — FVector3f VertexPositions[3];
922   Записывает в VertexIndices[0] значение Sample->Indices[FaceOffset + TriangleIndices[0]]
923   Записывает в VertexPositions[0] значение Sample->Vertices[VertexIndices[0]]
925   Записывает в VertexIndices[1] значение Sample->Indices[FaceOffset + TriangleIndices[1]]
926   Записывает в VertexPositions[1] значение Sample->Vertices[VertexIndices[1]]
928   Записывает в VertexIndices[2] значение Sample->Indices[FaceOffset + TriangleIndices[2]]
929   Записывает в VertexPositions[2] значение Sample->Vertices[VertexIndices[2]]
932   Объявляет — FVector3f N = FVector3f::CrossProduct((VertexPositions[0] - VertexPositions[1]), (VertexPositions[0] - VertexPositions[2]));
933   Вызывает N.Normalize()
936   Обновляет PerVertexNormals[VertexIndices[0]] операцией += с N
937   Обновляет PerVertexNormals[VertexIndices[1]] операцией += с N
938   Обновляет PerVertexNormals[VertexIndices[2]] операцией += с N
941 Вызывает Sample->Normals.Empty(Sample->Indices.Num())
942 Вызывает Sample->Normals.AddZeroed(Sample->Indices.Num())
944 Цикл — for (uint32 FaceIndex = 0; FaceIndex < NumFaces; ++FaceIndex)
946   Объявляет — const int32 FaceOffset = FaceIndex * 3;
949   Записывает в Sample->Normals[FaceOffset + 0] значение PerVertexNormals[Sample->Indices[FaceOffset + 0]]
950   Вызывает Sample->Normals[FaceOffset + 0].Normalize()
952   Записывает в Sample->Normals[FaceOffset + 1] значение PerVertexNormals[Sample->Indices[FaceOffset + 1]]
953   Вызывает Sample->Normals[FaceOffset + 1].Normalize()
955   Записывает в Sample->Normals[FaceOffset + 2] значение PerVertexNormals[Sample->Indices[FaceOffset + 2]]
956   Вызывает Sample->Normals[FaceOffset + 2].Normalize()
```

<a id="sym-405503"></a>

## AbcImporterUtilities::CalculateNormalsWithSmoothingGroups

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.cpp, строка 960 · function

```
void AbcImporterUtilities::CalculateNormalsWithSmoothingGroups(FAbcMeshSample * Sample,const TArray<uint32> & SmoothingMasks,const uint32 NumSmoothingGroups)
```

AST · строки 960–1029

```
962 Если (NumSmoothingGroups == 1)
964   Вызывает CalculateSmoothNormals(Sample)
965   Завершает вызов без значения
968 Объявляет — TArray<FVector3f> PerVertexNormals;
969 Вызывает PerVertexNormals.AddZeroed(Sample->Vertices.Num())
971 Объявляет — TMap<TPair<uint32, uint32>, FVector3f> SmoothingGroupVertexNormals;
972 Вызывает SmoothingGroupVertexNormals.Reserve(Sample->Indices.Num())
975 Объявляет — const uint32 NumFaces = Sample->Indices.Num() / 3;
976 Объявляет — const int32 TriangleIndices[3] = { 2, 1, 0 };
977 Объявляет — int32 VertexIndices[3];
978 Объявляет — FVector3f VertexPositions[3];
980 Цикл — for (uint32 FaceIndex = 0; FaceIndex < NumFaces; ++FaceIndex)
983   Объявляет — const int32 SmoothingGroup = SmoothingMasks[FaceIndex];
984   Объявляет — const int32 FaceOffset = FaceIndex * 3;
987   Записывает в VertexIndices[0] значение Sample->Indices[FaceOffset + TriangleIndices[0]]
988   Записывает в VertexPositions[0] значение Sample->Vertices[VertexIndices[0]]
990   Записывает в VertexIndices[1] значение Sample->Indices[FaceOffset + TriangleIndices[1]]
991   Записывает в VertexPositions[1] значение Sample->Vertices[VertexIndices[1]]
993   Записывает в VertexIndices[2] значение Sample->Indices[FaceOffset + TriangleIndices[2]]
994   Записывает в VertexPositions[2] значение Sample->Vertices[VertexIndices[2]]
997   Объявляет — FVector3f N = FVector3f::CrossProduct((VertexPositions[0] - VertexPositions[1]), (VertexPositions[0] - VertexPositions[2]));
998   Вызывает N.Normalize()
1000   Цикл — for (int32 Index = 0; Index < 3; ++Index)
1002     Объявляет — const TPair<uint32, uint32> Pair = TPair<uint32, uint32>(SmoothingGroup, VertexIndices[Index]);
1003     Если (FVector3f* SN = SmoothingGroupVertexNormals.Find(Pair))
1005       Обновляет (*SN) операцией += с N
1007     Иначе
1009       Вызывает SmoothingGroupVertexNormals.Add(Pair, N)
1014 Вызывает Sample->Normals.Empty(Sample->Indices.Num())
1015 Вызывает Sample->Normals.AddZeroed(Sample->Indices.Num())
1017 Цикл — for (uint32 FaceIndex = 0; FaceIndex < NumFaces; ++FaceIndex)
1020   Объявляет — const int32 SmoothingGroup = SmoothingMasks[FaceIndex];
1021   Объявляет — const int32 FaceOffset = FaceIndex * 3;
1023   Цикл — for (int32 Index = 0; Index < 3; ++Index)
1025     Записывает в Sample->Normals[FaceOffset + Index] значение SmoothingGroupVertexNormals.FindChecked(TPair<uint32, uint32>(SmoothingGroup, Sample->Indices[FaceOffset + Index]))
1026     Вызывает Sample->Normals[FaceOffset + Index].Normalize()
```

<a id="sym-405504"></a>

## AbcImporterUtilities::CalculateNormalsWithSampleData

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.cpp, строка 1031 · function

```
void AbcImporterUtilities::CalculateNormalsWithSampleData(FAbcMeshSample * Sample,const FAbcMeshSample * SourceSample)
```

AST · строки 1031–1036

```
1033 Вызывает CalculateNormalsWithSmoothingGroups(Sample, SourceSample->SmoothingGroupIndices, SourceSample->NumSmoothingGroups)
1034 Записывает в Sample->SmoothingGroupIndices значение SourceSample->SmoothingGroupIndices
1035 Записывает в Sample->NumSmoothingGroups значение SourceSample->NumSmoothingGroups
```

<a id="sym-405505"></a>

## AbcImporterUtilities::ComputeTangents

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.cpp, строка 1038 · function

```
void AbcImporterUtilities::ComputeTangents(FAbcMeshSample * Sample,bool bIgnoreDegenerateTriangles,IMeshUtilities & MeshUtilities)
```

Передаёт управление MeshUtilities.CalculateMikkTSpaceTangents с аргументами Sample->Vertices, Sample->Indices, Sample->UVs[0], Sample->Normals, bIgnoreDegenerateTriangles, Sample->TangentX, Sample->TangentY. Сам вызов записан как отдельная инструкция.

AST · строки 1038–1043

```
1042 Вызывает MeshUtilities.CalculateMikkTSpaceTangents(Sample->Vertices, Sample->Indices, Sample->UVs[0], Sample->Normals, bIgnoreDegenerateTriangles, Sample->TangentX, Sample->TangentY)
```

<a id="sym-405506"></a>

## AbcImporterUtilities::MergeMeshSamples

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.cpp, строка 1045 · function

```
FAbcMeshSample * AbcImporterUtilities::MergeMeshSamples(const TArray<const FAbcMeshSample * > & Samples)
```

AST · строки 1045–1123

```
1047 Объявляет — FAbcMeshSample* MergedSample = new FAbcMeshSample();
1048 Вызывает FMemory::Memzero(MergedSample, sizeof(FAbcMeshSample))
1050 Перебор — for (const FAbcMeshSample* Sample : Samples)
1052   Объявляет — const uint32 VertexOffset = MergedSample->Vertices.Num();
1053   Вызывает MergedSample->Vertices.Append(Sample->Vertices)
1055   Объявляет — const uint32 IndicesOffset = MergedSample->Indices.Num();
1056   Вызывает MergedSample->Indices.Append(Sample->Indices)
1059   Объявляет — const uint32 NumIndices = MergedSample->Indices.Num();
1060   Цикл — for (uint32 IndiceIndex = IndicesOffset; IndiceIndex < NumIndices; ++IndiceIndex)
1062     Обновляет MergedSample->Indices[IndiceIndex] операцией += с VertexOffset
1066   Вызывает MergedSample->Normals.Append(Sample->Normals)
1067   Вызывает MergedSample->TangentX.Append(Sample->TangentX)
1068   Вызывает MergedSample->TangentY.Append(Sample->TangentY)
1071   Вызывает MergedSample->UVs[0].Append(Sample->UVs[0])
1072   Если (Sample->NumUVSets >= MergedSample->NumUVSets)
1074     Цикл — for (uint32 UVIndex = 1; UVIndex < Sample->NumUVSets; ++UVIndex)
1076       Объявляет — const int32 NumMissingUVs = (MergedSample->UVs[0].Num() - MergedSample->UVs[UVIndex].Num()) - Sample->UVs[UVIndex].Num();
1077       Вызывает MergedSample->UVs[UVIndex].AddZeroed(NumMissingUVs)
1078       Вызывает MergedSample->UVs[UVIndex].Append(Sample->UVs[UVIndex])
1081     Записывает в MergedSample->NumUVSets значение Sample->NumUVSets
1083   Иначе
1083     Если (Sample->NumUVSets < MergedSample->NumUVSets)
1085       Цикл — for (uint32 UVIndex = 1; UVIndex < MergedSample->NumUVSets; ++UVIndex)
1087         Вызывает MergedSample->UVs[UVIndex].AddZeroed(Sample->UVs[0].Num())
1092   Вызывает MergedSample->Colors.Append(Sample->Colors)
1096   Объявляет — const uint32 MaterialIndicesOffset = MergedSample->MaterialIndices.Num();
1097   Объявляет — const uint32 SmoothingGroupIndicesOffset = MergedSample->SmoothingGroupIndices.Num();
1099   Вызывает ensureMsgf(MaterialIndicesOffset == SmoothingGroupIndicesOffset, TEXT("Material and smoothing group indices count should match (%d != %d))"), MaterialIndicesOffset, SmoothingGroupIndicesOffset)
1102   Вызывает MergedSample->MaterialIndices.Append(Sample->MaterialIndices)
1103   Вызывает MergedSample->SmoothingGroupIndices.Append(Sample->SmoothingGroupIndices)
1106   Объявляет — const uint32 NumMaterialIndices = MergedSample->MaterialIndices.Num();
1107   Цикл — for (uint32 IndiceIndex = MaterialIndicesOffset; IndiceIndex < NumMaterialIndices; ++IndiceIndex)
1109     Обновляет MergedSample->MaterialIndices[IndiceIndex] операцией += с MergedSample->NumMaterials
1112   Объявляет — const uint32 NumSmoothingGroupIndices = MergedSample->SmoothingGroupIndices.Num();
1113   Цикл — for (uint32 IndiceIndex = SmoothingGroupIndicesOffset; IndiceIndex < NumSmoothingGroupIndices; ++IndiceIndex)
1115     Обновляет MergedSample->SmoothingGroupIndices[IndiceIndex] операцией += с MergedSample->NumSmoothingGroups
1118   Обновляет MergedSample->NumSmoothingGroups операцией += с (Sample->NumSmoothingGroups != 0 ) ? Sample->NumSmoothingGroups : 1
1119   Обновляет MergedSample->NumMaterials операцией += с (Sample->NumMaterials != 0) ? Sample->NumMaterials : 1
1122 Возвращает MergedSample
```

<a id="sym-405507"></a>

## AbcImporterUtilities::MergeMeshSamples

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.cpp, строка 1125 · function

```
FAbcMeshSample * AbcImporterUtilities::MergeMeshSamples(FAbcMeshSample * MeshSampleOne,FAbcMeshSample * MeshSampleTwo)
```

AST · строки 1125–1131

```
1127 Объявляет — TArray<const FAbcMeshSample*> Samples;
1128 Вызывает Samples.Add(MeshSampleOne)
1129 Вызывает Samples.Add(MeshSampleTwo)
1130 Возвращает MergeMeshSamples(Samples)
```

<a id="sym-405508"></a>

## AbcImporterUtilities::AppendMeshSample

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.cpp, строка 1133 · function

```
void AbcImporterUtilities::AppendMeshSample(FAbcMeshSample * MeshSampleOne,const FAbcMeshSample * MeshSampleTwo)
```

AST · строки 1133–1206

```
1135 Объявляет — const uint32 VertexOffset = MeshSampleOne->Vertices.Num();
1136 Вызывает MeshSampleOne->Vertices.Append(MeshSampleTwo->Vertices)
1138 Вызывает MeshSampleOne->Velocities.Append(MeshSampleTwo->Velocities)
1140 Объявляет — const uint32 IndicesOffset = MeshSampleOne->Indices.Num();
1141 Вызывает MeshSampleOne->Indices.Append(MeshSampleTwo->Indices)
1144 Объявляет — const uint32 NumIndices = MeshSampleOne->Indices.Num();
1145 Цикл — for (uint32 IndiceIndex = IndicesOffset; IndiceIndex < NumIndices; ++IndiceIndex)
1147   Обновляет MeshSampleOne->Indices[IndiceIndex] операцией += с VertexOffset
1151 Вызывает MeshSampleOne->Normals.Append(MeshSampleTwo->Normals)
1152 Вызывает MeshSampleOne->TangentX.Append(MeshSampleTwo->TangentX)
1153 Вызывает MeshSampleOne->TangentY.Append(MeshSampleTwo->TangentY)
1156 Если (MeshSampleTwo->NumUVSets >= MeshSampleOne->NumUVSets)
1158   Цикл — for (uint32 UVIndex = 1; UVIndex < MeshSampleTwo->NumUVSets; ++UVIndex)
1160     Объявляет — const int32 NumMissingUVs = MeshSampleOne->UVs[0].Num() - MeshSampleOne->UVs[UVIndex].Num();
1161     Вызывает MeshSampleOne->UVs[UVIndex].AddZeroed(NumMissingUVs)
1162     Вызывает MeshSampleOne->UVs[UVIndex].Append(MeshSampleTwo->UVs[UVIndex])
1165   Записывает в MeshSampleOne->NumUVSets значение MeshSampleTwo->NumUVSets
1167 Иначе
1169   Цикл — for (uint32 UVIndex = 1; UVIndex < MeshSampleOne->NumUVSets; ++UVIndex)
1171     Вызывает MeshSampleOne->UVs[UVIndex].AddZeroed(MeshSampleTwo->UVs[0].Num())
1175 Вызывает MeshSampleOne->UVs[0].Append(MeshSampleTwo->UVs[0])
1177 Вызывает MeshSampleOne->Colors.Append(MeshSampleTwo->Colors)
1182 Объявляет — const uint32 MaterialIndicesOffset = MeshSampleOne->MaterialIndices.Num();
1183 Объявляет — const uint32 SmoothingGroupIndicesOffset = MeshSampleOne->SmoothingGroupIndices.Num();
1185 Вызывает ensureMsgf(MaterialIndicesOffset == SmoothingGroupIndicesOffset, TEXT("Material and smoothing group indices count should match (%d != %d))"), MaterialIndicesOffset, SmoothingGroupIndicesOffset)
1188 Вызывает MeshSampleOne->MaterialIndices.Append(MeshSampleTwo->MaterialIndices)
1189 Вызывает MeshSampleOne->SmoothingGroupIndices.Append(MeshSampleTwo->SmoothingGroupIndices)
1192 Объявляет — const uint32 NumMaterialIndices = MeshSampleOne->MaterialIndices.Num();
1193 Цикл — for (uint32 IndiceIndex = MaterialIndicesOffset; IndiceIndex < NumMaterialIndices; ++IndiceIndex)
1195   Обновляет MeshSampleOne->MaterialIndices[IndiceIndex] операцией += с MeshSampleOne->NumMaterials
1198 Объявляет — const uint32 NumSmoothingGroupIndices = MeshSampleOne->SmoothingGroupIndices.Num();
1199 Цикл — for (uint32 IndiceIndex = SmoothingGroupIndicesOffset; IndiceIndex < NumSmoothingGroupIndices; ++IndiceIndex)
1201   Обновляет MeshSampleOne->SmoothingGroupIndices[IndiceIndex] операцией += с MeshSampleOne->NumSmoothingGroups
1204 Обновляет MeshSampleOne->NumSmoothingGroups операцией += с (MeshSampleTwo->NumSmoothingGroups != 0) ? MeshSampleTwo->NumSmoothingGroups : 1
1205 Обновляет MeshSampleOne->NumMaterials операцией += с (MeshSampleTwo->NumMaterials != 0) ? MeshSampleTwo->NumMaterials : 1
```

<a id="sym-405509"></a>

## AbcImporterUtilities::GetHierarchyForObject

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.cpp, строка 1208 · function

```
void AbcImporterUtilities::GetHierarchyForObject(const Alembic::Abc::IObject & Object,TDoubleLinkedList<Alembic::AbcGeom::IXform> & Hierarchy)
```

AST · строки 1208–1223

```
1210 Объявляет — Alembic::Abc::IObject Parent;
1211 Записывает в Parent значение Object.getParent()
1214 Цикл с условием — while (Parent.valid())
1217   Если (AbcImporterUtilities::IsType<Alembic::AbcGeom::IXform>(Parent.getMetaData()))
1219     Вызывает Hierarchy.AddHead(Alembic::AbcGeom::IXform(Parent, Alembic::Abc::kWrapExisting))
1221   Записывает в Parent значение Parent.getParent()
```

<a id="sym-405510"></a>

## AbcImporterUtilities::PropogateMatrixTransformationToSample

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.cpp, строка 1225 · function

```
void AbcImporterUtilities::PropogateMatrixTransformationToSample(FAbcMeshSample * Sample,const FMatrix & Matrix)
```

AST · строки 1225–1255

```
1227 Перебор — for (FVector3f& Position : Sample->Vertices)
1229   Записывает в Position значение (FVector4f)Matrix.TransformPosition((FVector)Position)
1232 Перебор — for (FVector3f& Velocity : Sample->Velocities)
1234   Записывает в Velocity значение (FVector4f)Matrix.TransformVector((FVector)Velocity)
1238 Перебор — for (FVector3f& Normal : Sample->Normals)
1240   Записывает в Normal значение (FVector4f)Matrix.TransformVector((FVector)Normal)
1241   Вызывает Normal.Normalize()
1244 Перебор — for (FVector3f& TangentX : Sample->TangentX)
1246   Записывает в TangentX значение (FVector4f)Matrix.TransformVector((FVector)TangentX)
1247   Вызывает TangentX.Normalize()
1250 Перебор — for (FVector3f& TangentY : Sample->TangentY)
1252   Записывает в TangentY значение (FVector4f)Matrix.TransformVector((FVector)TangentY)
1253   Вызывает TangentY.Normalize()
```

<a id="sym-405511"></a>

## AbcImporterUtilities::GenerateDeltaFrameDataMatrix

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.cpp, строка 1257 · function

```
void AbcImporterUtilities::GenerateDeltaFrameDataMatrix(const TArray<FVector3f> & FrameVertexData,const TArray<FVector3f> & FrameNormalData,const TArray<FVector3f> & AverageVertexData,const TArray<FVector3f> & AverageNormalData,const int32 SampleIndex,const int32 AverageVertexOffset,const int32 AverageIndexOffset,const FVector & SamplePositionOffset,TArray64<float> & OutGeneratedMatrix,TArray64<float> & OutGeneratedNormalsMatrix)
```

AST · строки 1257–1285

```
1260 Объявляет — const int32 NumVertices = FrameVertexData.Num();
1261 Объявляет — const int64 VertexOffset = int64(SampleIndex) * AverageVertexData.Num() * 3;
1263 Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
1265   Объявляет — const int32 ComponentIndexOffset = (VertexIndex + AverageVertexOffset) * 3;
1266   Объявляет — const FVector AverageDifference = ((FVector)AverageVertexData[VertexIndex + AverageVertexOffset] + SamplePositionOffset) - (FVector)FrameVertexData[VertexIndex];
1268   Записывает в OutGeneratedMatrix[VertexOffset + ComponentIndexOffset + 0] значение static_cast<float>(AverageDifference.X)
1269   Записывает в OutGeneratedMatrix[VertexOffset + ComponentIndexOffset + 1] значение static_cast<float>(AverageDifference.Y)
1270   Записывает в OutGeneratedMatrix[VertexOffset + ComponentIndexOffset + 2] значение static_cast<float>(AverageDifference.Z)
1273 Объявляет — const int32 NumIndices = FrameNormalData.Num();
1274 Объявляет — const int64 IndexOffset = int64(SampleIndex) * AverageNormalData.Num() * 3;
1276 Цикл — for (int32 Index = 0; Index < NumIndices; ++Index)
1278   Объявляет — const int32 ComponentIndexOffset = (Index + AverageIndexOffset) * 3;
1279   Объявляет — const FVector AverageNormal = (FVector)AverageNormalData[Index + AverageIndexOffset] - (FVector)FrameNormalData[Index];
1281   Записывает в OutGeneratedNormalsMatrix[IndexOffset + ComponentIndexOffset + 0] значение static_cast<float>(AverageNormal.X)
1282   Записывает в OutGeneratedNormalsMatrix[IndexOffset + ComponentIndexOffset + 1] значение static_cast<float>(AverageNormal.Y)
1283   Записывает в OutGeneratedNormalsMatrix[IndexOffset + ComponentIndexOffset + 2] значение static_cast<float>(AverageNormal.Z)
```

<a id="sym-405512"></a>

## AbcImporterUtilities::GenerateCompressedMeshData

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.cpp, строка 1287 · function

```
void AbcImporterUtilities::GenerateCompressedMeshData(FCompressedAbcData & CompressedData,const uint32 NumUsedSingularValues,const uint32 NumSamples,const TArrayView64<float> & BasesMatrix,const TArrayView64<float> & NormalsBasesMatrix,const TArray64<float> & BasesWeights,const float SampleTimeStep,const float StartTime)
```

AST · строки 1287–1348

```
1290 Объявляет — FScopedSlowTask SlowTask(static_cast<float>(NumUsedSingularValues), FText::FromString(FString(TEXT("Generating bases"))));
1291 Вызывает SlowTask.MakeDialog()
1294 Вызывает CompressedData.BaseSamples.AddZeroed(NumUsedSingularValues)
1295 Вызывает CompressedData.CurveValues.AddZeroed(NumUsedSingularValues)
1296 Вызывает CompressedData.TimeValues.AddZeroed(NumUsedSingularValues)
1299 Цикл — for (uint32 BaseIndex = 0; BaseIndex < NumUsedSingularValues; ++BaseIndex)
1301   Объявляет — FAbcMeshSample* Base = new FAbcMeshSample(*CompressedData.AverageSample);
1303   Объявляет — const int32 NumVertices = Base->Vertices.Num();
1304   Объявляет — const int32 NumMatrixRows = NumVertices * 3;
1305   Объявляет — const int64 BaseOffset = int64(BaseIndex) * NumMatrixRows;
1306   Цикл — for (int32 Index = 0; Index < NumVertices; ++Index)
1308     Объявляет — const int64 IndexOffset = BaseOffset + (Index * 3);
1309     Объявляет — FVector3f& BaseVertex = Base->Vertices[Index];
1311     Обновляет BaseVertex.X операцией -= с BasesMatrix[IndexOffset + 0]
1312     Обновляет BaseVertex.Y операцией -= с BasesMatrix[IndexOffset + 1]
1313     Обновляет BaseVertex.Z операцией -= с BasesMatrix[IndexOffset + 2]
1316   Объявляет — const int32 NumIndices = Base->Indices.Num();
1317   Объявляет — const int32 NumNormalsMatrixRows = NumIndices * 3;
1318   Объявляет — const int64 BaseIndexOffset = int64(BaseIndex) * NumNormalsMatrixRows;
1319   Цикл — for (int32 Index = 0; Index < NumIndices; ++Index)
1321     Объявляет — const int64 IndexOffset = BaseIndexOffset + (Index * 3);
1322     Объявляет — FVector3f& BaseNormal = Base->Normals[Index];
1324     Обновляет BaseNormal.X операцией -= с NormalsBasesMatrix[IndexOffset + 0]
1325     Обновляет BaseNormal.Y операцией -= с NormalsBasesMatrix[IndexOffset + 1]
1326     Обновляет BaseNormal.Z операцией -= с NormalsBasesMatrix[IndexOffset + 2]
1329   Записывает в CompressedData.BaseSamples[BaseIndex] значение Base
1331   Объявляет — TArray<float>& CurveValues = CompressedData.CurveValues[BaseIndex];
1332   Объявляет — TArray<float>& TimeValues = CompressedData.TimeValues[BaseIndex];
1334   Вызывает CurveValues.Reserve(NumSamples)
1335   Вызывает TimeValues.Reserve(NumSamples)
1338   Объявляет — const int64 OriginalNumberOfSingularValues = BasesWeights.Num() / NumSamples;
1340   Цикл — for (uint32 CurveSampleIndex = 0; CurveSampleIndex < NumSamples; ++CurveSampleIndex)
1342     Вызывает CurveValues.Add(BasesWeights[BaseIndex + (OriginalNumberOfSingularValues * CurveSampleIndex)])
1343     Вызывает TimeValues.Add(StartTime + (SampleTimeStep * static_cast<float>(CurveSampleIndex)))
1346   Вызывает SlowTask.EnterProgressFrame(1.f)
```

<a id="sym-405513"></a>

## AbcImporterUtilities::CalculateNewStartAndEndFrameIndices

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.cpp, строка 1350 · function

```
void AbcImporterUtilities::CalculateNewStartAndEndFrameIndices(const float FrameStepRatio,int32 & InOutStartFrameIndex,int32 & InOutEndFrameIndex)
```

AST · строки 1350–1355

```
1353 Записывает в InOutStartFrameIndex значение FMath::Max(FMath::FloorToInt(static_cast<float>(InOutStartFrameIndex) * FrameStepRatio), 0)
1354 Записывает в InOutEndFrameIndex значение FMath::CeilToInt(static_cast<float>(InOutEndFrameIndex) * FrameStepRatio)
```

<a id="sym-405514"></a>

## AbcImporterUtilities::AreVerticesEqual

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.cpp, строка 1357 · function

```
bool AbcImporterUtilities::AreVerticesEqual(const FSoftSkinVertex & V1,const FSoftSkinVertex & V2)
```

AST · строки 1357–1386

```
1359 Если (FMath::Abs(V1.Position.X - V2.Position.X) > THRESH_POINTS_ARE_SAME || FMath::Abs(V1.Position.Y - V2.Position.Y) > THRESH_POINTS_ARE_SAME || FMath::Abs(V1.Position.Z - V2.Position.Z) > THRESH_POINTS_ARE_SAME)
1363   Возвращает false
1367 Цикл — for (int32 UVIdx = 0; UVIdx < 1/*MAX_TEXCOORDS*/; ++UVIdx)
1369   Если (FMath::Abs(V1.UVs[UVIdx].X - V2.UVs[UVIdx].X) >(1.0f / 1024.0f))
1370     Возвращает false
1372   Если (FMath::Abs(V1.UVs[UVIdx].Y - V2.UVs[UVIdx].Y) > (1.0f / 1024.0f))
1373     Возвращает false
1376 Объявляет — FVector3f N1, N2;
1377 Записывает в N1 значение V1.TangentZ
1378 Записывает в N2 значение V2.TangentZ
1380 Если (FMath::Abs(N1.X - N2.X) > THRESH_NORMALS_ARE_SAME || FMath::Abs(N1.Y - N2.Y) > THRESH_NORMALS_ARE_SAME || FMath::Abs(N1.Z - N2.Z) > THRESH_NORMALS_ARE_SAME)
1382   Возвращает false
1385 Возвращает true
```

<a id="sym-405515"></a>

## AbcImporterUtilities::ApplyConversion

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.cpp, строка 1388 · function

```
void AbcImporterUtilities::ApplyConversion(FAbcMeshSample * InOutSample,const FAbcConversionSettings & InConversionSettings,const bool bShouldInverseBuffers)
```

AST · строки 1388–1425

```
1390 Если ( InConversionSettings.bFlipV || InConversionSettings.bFlipU )
1393   Объявляет — FMatrix2x2 UVMatrix( FScale2D(InConversionSettings.bFlipU ? -1.0f : 1.0f, InConversionSettings.bFlipV ? -1.0f : 1.0f) );
1394   Объявляет — FVector2f UVOffset(InConversionSettings.bFlipU ? 1.0f : 0.0f, InConversionSettings.bFlipV ? 1.0f : 0.0f);
1396   Цикл — for (uint32 UVIndex = 0; UVIndex < InOutSample->NumUVSets; ++UVIndex)
1398     Перебор — for (FVector2f& UV : InOutSample->UVs[UVIndex])
1400       Записывает в UV значение UVOffset + FVector2f(UVMatrix.TransformPoint(FVector2D(UV)))
1406 Объявляет — const FMatrix Matrix = FScaleMatrix::Make(InConversionSettings.Scale) * FRotationMatrix::Make(FQuat::MakeFromEuler(InConversionSettings.Rotation));
1407 Если (bShouldInverseBuffers && !Matrix.Equals(FMatrix::Identity))
1410   Если (Matrix.Determinant() < 0.0f)
1412     Вызывает Algo::Reverse(InOutSample->Indices)
1413     Вызывает Algo::Reverse(InOutSample->Normals)
1414     Вызывает Algo::Reverse(InOutSample->TangentX)
1415     Вызывает Algo::Reverse(InOutSample->TangentY)
1416     Цикл — for (uint32 UVIndex = 0; UVIndex < InOutSample->NumUVSets; ++UVIndex)
1418       Вызывает Algo::Reverse(InOutSample->UVs[UVIndex])
1420     Вызывает Algo::Reverse(InOutSample->MaterialIndices)
1421     Вызывает Algo::Reverse(InOutSample->SmoothingGroupIndices)
1422     Вызывает Algo::Reverse(InOutSample->Colors)
```

<a id="sym-405516"></a>

## AbcImporterUtilities::IsObjectVisible

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.cpp, строка 1427 · function

```
bool AbcImporterUtilities::IsObjectVisible(const Alembic::Abc::IObject & Object,const Alembic::Abc::ISampleSelector FrameSelector)
```

AST · строки 1427–1481

```
1429 Вызывает checkf(Object.valid(), TEXT("Invalid Object"))
1431 Объявляет — Alembic::Abc::ICompoundProperty CompoundProperty = Object.getProperties();
1432 Объявляет — Alembic::AbcGeom::IVisibilityProperty visibilityProperty;
1433 Если (CompoundProperty.getPropertyHeader(Alembic::AbcGeom::kVisibilityPropertyName))
1435   Записывает в visibilityProperty значение Alembic::AbcGeom::IVisibilityProperty(CompoundProperty, Alembic::AbcGeom::kVisibilityPropertyName)
1439 Объявляет — Alembic::AbcGeom::ObjectVisibility visibilityValue = Alembic::AbcGeom::kVisibilityDeferred;
1440 Если (visibilityProperty)
1442   Объявляет — int8_t rawVisibilityValue;
1443   Записывает в rawVisibilityValue значение visibilityProperty.getValue(FrameSelector)
1444   Записывает в visibilityValue значение Alembic::AbcGeom::ObjectVisibility(rawVisibilityValue)
1447 Объявляет — Alembic::Abc::IObject currentObject = Object;
1448 Цикл с условием — while (visibilityValue == Alembic::AbcGeom::kVisibilityDeferred)
1451   Записывает в currentObject значение currentObject.getParent()
1452   Если (!currentObject)
1454     Возвращает true
1457   Записывает в CompoundProperty значение currentObject.getProperties()
1458   Если (CompoundProperty.getPropertyHeader(Alembic::AbcGeom::kVisibilityPropertyName))
1460     Записывает в visibilityProperty значение Alembic::AbcGeom::IVisibilityProperty(CompoundProperty, Alembic::AbcGeom::kVisibilityPropertyName)
1464   Если (visibilityProperty && visibilityProperty.valid())
1466     Объявляет — int8_t rawVisibilityValue;
1467     Записывает в rawVisibilityValue значение visibilityProperty.getValue(FrameSelector)
1468     Записывает в visibilityValue значение Alembic::AbcGeom::ObjectVisibility(rawVisibilityValue)
1477 Если (visibilityValue == Alembic::AbcGeom::kVisibilityHidden)
1478   Возвращает false
1480 Возвращает true
```

<a id="sym-405517"></a>

## AbcImporterUtilities::IsObjectVisibilityConstant

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.cpp, строка 1483 · function

```
bool AbcImporterUtilities::IsObjectVisibilityConstant(const Alembic::Abc::IObject & Object)
```

AST · строки 1483–1527

```
1485 Вызывает checkf(Object.valid(), TEXT("Invalid Object"))
1487 Объявляет — Alembic::Abc::ICompoundProperty CompoundProperty = Object.getProperties();
1488 Объявляет — Alembic::AbcGeom::IVisibilityProperty visibilityProperty;
1489 Если (CompoundProperty.getPropertyHeader(Alembic::AbcGeom::kVisibilityPropertyName))
1491   Записывает в visibilityProperty значение Alembic::AbcGeom::IVisibilityProperty(CompoundProperty, Alembic::AbcGeom::kVisibilityPropertyName)
1495 Объявляет — bool bConstantVisibility = true;
1497 Если (visibilityProperty)
1499   Записывает в bConstantVisibility значение visibilityProperty.isConstant()
1502 Объявляет — Alembic::Abc::IObject currentObject = Object;
1503 Цикл с условием — while (bConstantVisibility)
1506   Записывает в currentObject значение currentObject.getParent()
1507   Если (!currentObject)
1509     Возвращает bConstantVisibility
1512   Записывает в CompoundProperty значение currentObject.getProperties()
1513   Если (CompoundProperty.getPropertyHeader(Alembic::AbcGeom::kVisibilityPropertyName))
1515     Записывает в visibilityProperty значение Alembic::AbcGeom::IVisibilityProperty(CompoundProperty, Alembic::AbcGeom::kVisibilityPropertyName)
1519   Если (visibilityProperty && visibilityProperty.valid())
1521     Записывает в bConstantVisibility значение visibilityProperty.isConstant()
1526 Возвращает bConstantVisibility
```

<a id="sym-405518"></a>

## AbcImporterUtilities::ExtractBounds

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.cpp, строка 1529 · function

```
FBoxSphereBounds AbcImporterUtilities::ExtractBounds(Alembic::Abc::IBox3dProperty InBoxBoundsProperty)
```

AST · строки 1529–1552

```
1531 Объявляет — FBoxSphereBounds::Builder BoundsBuilder;
1534 Если (InBoxBoundsProperty.valid())
1536   Объявляет — const int32 NumSamples = InBoxBoundsProperty.getNumSamples();
1537   Цикл — for (int32 SampleIndex = 0; SampleIndex < NumSamples; ++SampleIndex)
1539     Объявляет — Alembic::Abc::Box3d BoundsSample;
1540     Вызывает InBoxBoundsProperty.get(BoundsSample, SampleIndex)
1543     Объявляет — const Imath::V3d BoundSize = BoundsSample.size();
1544     Объявляет — const Imath::V3d BoundCenter = BoundsSample.center();
1545     Объявляет — const FBoxSphereBounds ConvertedBounds(FVector(BoundCenter.x, BoundCenter.y, BoundCenter.z), FVector(BoundSize.x * 0.5f, BoundSize.y * 0.5f, BoundSize.z * 0.5f), (const float)BoundSize.length() * 0.5f);
1547     Обновляет BoundsBuilder операцией += с ConvertedBounds
1551 Возвращает BoundsBuilder
```

<a id="sym-405519"></a>

## AbcImporterUtilities::ApplyConversion

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.cpp, строка 1554 · function

```
void AbcImporterUtilities::ApplyConversion(FMatrix & InOutMatrix,const FAbcConversionSettings & InConversionSettings)
```

AST · строки 1554–1559

```
1557 Объявляет — const FMatrix ConversionMatrix = FScaleMatrix::Make(InConversionSettings.Scale) * FRotationMatrix::Make(FQuat::MakeFromEuler(InConversionSettings.Rotation));
1558 Записывает в InOutMatrix значение InOutMatrix * ConversionMatrix
```

<a id="sym-405520"></a>

## AbcImporterUtilities::ApplyConversion

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.cpp, строка 1561 · function

```
void AbcImporterUtilities::ApplyConversion(FBoxSphereBounds & InOutBounds,const FAbcConversionSettings & InConversionSettings)
```

AST · строки 1561–1569

```
1564 Объявляет — const FMatrix ConversionMatrix = FScaleMatrix::Make(InConversionSettings.Scale) * FRotationMatrix::Make(FQuat::MakeFromEuler(InConversionSettings.Rotation));
1565 Если (!ConversionMatrix.Equals(FMatrix::Identity))
1567   Записывает в InOutBounds значение InOutBounds.TransformBy(ConversionMatrix)
```

<a id="sym-405521"></a>

## AbcImporterUtilities::ApplyConversion

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.cpp, строка 1571 · function

```
void AbcImporterUtilities::ApplyConversion(TArray<FMatrix> & InOutMatrices,const FAbcConversionSettings & InConversionSettings)
```

AST · строки 1571–1582

```
1574 Объявляет — const FMatrix ConversionMatrix = FScaleMatrix::Make(InConversionSettings.Scale) * FRotationMatrix::Make(FQuat::MakeFromEuler(InConversionSettings.Rotation));
1575 Если (!ConversionMatrix.Equals(FMatrix::Identity))
1577   Перебор — for (FMatrix& SampleMatrix : InOutMatrices)
1579     Записывает в SampleMatrix значение SampleMatrix * ConversionMatrix
```

<a id="sym-405522"></a>

## AbcImporterUtilities::GeometryCacheDataForMeshSample

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.cpp, строка 1584 · function

```
void AbcImporterUtilities::GeometryCacheDataForMeshSample(FGeometryCacheMeshData & OutMeshData,const FAbcMeshSample * MeshSample,const uint32 MaterialOffset,const float SecondsPerFrame,const bool bUseVelocitiesAsMotionVectors,const bool bStoreImportedVertexNumbers)
```

AST · строки 1584–1700

```
1587 Записывает в OutMeshData.BoundingBox значение MeshSample->Vertices.Num() ? FBox3f(MeshSample->Vertices) : FBox3f(EForceInit::ForceInit)
1588 Если (MeshSample->Vertices.Num() == 0)
1592   Завершает вызов без значения
1597 Объявляет — const int32 NumNormals = MeshSample->Normals.Num();
1598 Объявляет — const bool bHasTangents = MeshSample->TangentX.Num() == NumNormals && MeshSample->TangentY.Num() == NumNormals;
1599 Объявляет — const bool bHasVelocities = bUseVelocitiesAsMotionVectors && (MeshSample->Velocities.Num() > 0);
1600 Объявляет — const bool bHasImportedVertexNumbers = (NumNormals > 0) && bStoreImportedVertexNumbers;
1602 Записывает в OutMeshData.VertexInfo.bHasColor0 значение true
1603 Записывает в OutMeshData.VertexInfo.bHasTangentX значение bHasTangents
1604 Записывает в OutMeshData.VertexInfo.bHasTangentZ значение NumNormals > 0
1605 Записывает в OutMeshData.VertexInfo.bHasUV0 значение true
1606 Записывает в OutMeshData.VertexInfo.bHasMotionVectors значение bHasVelocities
1607 Записывает в OutMeshData.VertexInfo.bHasImportedVertexNumbers значение bHasImportedVertexNumbers
1609 Объявляет — const int32 NumTriangles = MeshSample->Indices.Num() / 3;
1610 Объявляет — const uint32 NumSections = MeshSample->NumMaterials ? MeshSample->NumMaterials : 1;
1612 Объявляет — TArray<TArray<uint32>> SectionIndices;
1613 Вызывает SectionIndices.AddDefaulted(NumSections)
1615 Вызывает OutMeshData.Positions.AddZeroed(NumNormals)
1617 Если (bHasVelocities)
1619   Вызывает OutMeshData.MotionVectors.AddZeroed(NumNormals)
1622 Если (bHasTangents)
1624   Вызывает OutMeshData.TangentsX.AddZeroed(NumNormals)
1627 Вызывает OutMeshData.TangentsZ.AddZeroed(NumNormals)
1628 Вызывает OutMeshData.TextureCoordinates.AddZeroed(NumNormals)
1629 Вызывает OutMeshData.Colors.AddZeroed(NumNormals)
1631 Если (bHasImportedVertexNumbers)
1633   Вызывает OutMeshData.ImportedVertexNumbers.AddZeroed(NumNormals)
1636 Цикл — for (int32 TriangleIndex = 0; TriangleIndex < NumTriangles; ++TriangleIndex)
1638   Объявляет — const int32 SectionIndex = MeshSample->MaterialIndices[TriangleIndex];
1639   Объявляет — TArray<uint32>& Section = SectionIndices[SectionIndex];
1641   Цикл — for (int32 VertexIndex = 0; VertexIndex < 3; ++VertexIndex)
1643     Объявляет — const int32 CornerIndex = (TriangleIndex * 3) + VertexIndex;
1644     Объявляет — const int32 Index = MeshSample->Indices[CornerIndex];
1646     Записывает в OutMeshData.Positions[CornerIndex] значение MeshSample->Vertices[Index]
1648     Если (bHasImportedVertexNumbers)
1650       Записывает в OutMeshData.ImportedVertexNumbers[CornerIndex] значение Index
1653     Если (bHasVelocities)
1655       Объявляет — FVector3f MotionVector = MeshSample->Velocities[Index];
1656       Обновляет MotionVector операцией *= с -1.f
1657       Обновляет MotionVector операцией *= с SecondsPerFrame
1658       Записывает в OutMeshData.MotionVectors[CornerIndex] значение MotionVector
1661     Записывает в OutMeshData.TangentsZ[CornerIndex] значение MeshSample->Normals[CornerIndex]
1663     Если (bHasTangents)
1665       Записывает в OutMeshData.TangentsX[CornerIndex] значение MeshSample->TangentX[CornerIndex]
1666       Записывает в OutMeshData.TangentsZ[CornerIndex].Vector.W значение GetBasisDeterminantSignByte(MeshSample->TangentX[CornerIndex], MeshSample->TangentY[CornerIndex], MeshSample->Normals[CornerIndex])
1668     Иначе
1670       Записывает в OutMeshData.TangentsZ[CornerIndex].Vector.W значение 127
1672     Записывает в OutMeshData.TextureCoordinates[CornerIndex] значение MeshSample->UVs[0][CornerIndex]
1673     Записывает в OutMeshData.Colors[CornerIndex] значение MeshSample->Colors[CornerIndex].ToFColor(false)
1675     Вызывает Section.Add(CornerIndex)
1679 Объявляет — uint32 NumMaterials = MaterialOffset;
1681 Объявляет — TArray<uint32>& Indices = OutMeshData.Indices;
1682 Цикл — for (uint32 SectionIndex = 0; SectionIndex < NumSections; ++SectionIndex, ++NumMaterials)
1687   Если (!SectionIndices[SectionIndex].Num())
1689     Переходит к следующей итерации — continue;
1692   Объявляет — FGeometryCacheMeshBatchInfo BatchInfo;
1693   Записывает в BatchInfo.StartIndex значение Indices.Num()
1694   Записывает в BatchInfo.MaterialIndex значение NumMaterials
1696   Записывает в BatchInfo.NumTriangles значение SectionIndices[SectionIndex].Num() / 3
1697   Вызывает Indices.Append(SectionIndices[SectionIndex])
1698   Вызывает OutMeshData.BatchesInfo.Add(BatchInfo)
```

<a id="sym-405523"></a>

## AbcImporterUtilities::MergePolyMeshesToMeshData

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.cpp, строка 1702 · function

```
void AbcImporterUtilities::MergePolyMeshesToMeshData(int32 FrameIndex,int32 FrameStart,float SecondsPerFrame,bool bUseVelocitiesAsMotionVectors,const TArray<FAbcPolyMesh * > & PolyMeshes,const TArray<int32> LookupMaterialSlot,float & FrameTime,FGeometryCacheMeshData & MeshData,int32 & PreviousNumVertices,bool & bConstantTopology,bool bStoreImportedVertexNumbers)
```

AST · строки 1702–1761

```
1708 Объявляет — FAbcMeshSample MergedSample;
1710 Перебор — for (FAbcPolyMesh* PolyMesh : PolyMeshes)
1712   Если (PolyMesh->bShouldImport)
1714     Объявляет — const int32 Offset = MergedSample.MaterialIndices.Num();
1715     Записывает в bConstantTopology значение bConstantTopology && PolyMesh->bConstantTopology
1718     Записывает в FrameTime значение PolyMesh->GetTimeForFrameIndex(FrameIndex)
1720     Если (PolyMesh->GetVisibility(FrameIndex))
1722       Объявляет — const FAbcMeshSample* Sample = PolyMesh->GetSample(FrameIndex);
1723       Вызывает AbcImporterUtilities::AppendMeshSample(&MergedSample, Sample)
1725       Цикл — for (int32 Index = Offset; Index < MergedSample.MaterialIndices.Num(); ++Index)
1727         Объявляет — int32 MaterialID = MergedSample.MaterialIndices[Index];
1728         Записывает в MergedSample.MaterialIndices[Index] значение LookupMaterialSlot[MaterialID]
1731     Иначе
1733       Обновляет MergedSample.NumMaterials операцией += с PolyMesh->FaceSetNames.Num()
1736       Записывает в bConstantTopology значение false
1742 Если (FrameIndex > FrameStart)
1744   Обновляет bConstantTopology операцией &= с (PreviousNumVertices == MergedSample.Vertices.Num())
1746 Записывает в PreviousNumVertices значение MergedSample.Vertices.Num()
1751 Объявляет — const int32 NumTriangles = MergedSample.Indices.Num() / 3;
1752 Объявляет — const int32 NumMatIndices = MergedSample.MaterialIndices.Num();
1753 Если (!ensureMsgf(NumMatIndices >= NumTriangles, TEXT("Patching merged meshes (%d) since there are fewer material indices than triangles (%d < %d)."), PolyMeshes.Num(), NumMatIndices, NumTriangles))
1755   Объявляет — const int32 Delta = NumTriangles - NumMatIndices;
1756   Вызывает MergedSample.MaterialIndices.AddZeroed(Delta)
1760 Вызывает AbcImporterUtilities::GeometryCacheDataForMeshSample(MeshData, &MergedSample, 0, SecondsPerFrame, bUseVelocitiesAsMotionVectors, bStoreImportedVertexNumbers)
```

<a id="sym-405524"></a>

## AbcImporterUtilities::RetrieveMaterial

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.cpp, строка 1763 · function

```
UMaterialInterface * AbcImporterUtilities::RetrieveMaterial(FAbcFile & AbcFile,const FString & MaterialName,UObject * InParent,EObjectFlags Flags)
```

AST · строки 1763–1815

```
1765 Объявляет — UMaterialInterface* Material = nullptr;
1766 Объявляет — UMaterialInterface** CachedMaterial = AbcFile.GetMaterialByName(MaterialName);
1767 Если (CachedMaterial)
1769   Записывает в Material значение *CachedMaterial
1772   Объявляет — FString NewPackageName = FPackageName::GetLongPackagePath(InParent->GetOutermost()->GetPathName()) + TEXT("/") + MaterialName;
1773   Записывает в NewPackageName значение UPackageTools::SanitizePackageName(NewPackageName)
1776   Если (Material->IsValidLowLevel())
1778     Если (Material->GetOuter() == GetTransientPackage())
1780       Объявляет — UPackage* Package = CreatePackage(*NewPackageName);
1781       Объявляет — UObject* ExistingObject = FindObject<UObject>(Package, *MaterialName);
1782       Если (ExistingObject)
1784         Возвращает Cast<UMaterial>(ExistingObject)
1787       Вызывает Material->Rename(*MaterialName, Package)
1788       Вызывает Material->SetFlags(Flags)
1789       Вызывает FAssetRegistryModule::AssetCreated(Material)
1792   Иначе
1796     Объявляет — UPackage* Package = CreatePackage(*NewPackageName);
1797     Объявляет — UObject* ExistingObject = FindObject<UObject>(Package, *MaterialName);
1798     Если (ExistingObject)
1800       Возвращает Cast<UMaterial>(ExistingObject)
1803     Записывает в Material значение NewObject<UMaterial>(Package, *MaterialName)
1804     Вызывает Material->SetFlags(Flags)
1805     Вызывает FAssetRegistryModule::AssetCreated(Material)
1808 Иначе
1810   Записывает в Material значение UMaterial::GetDefaultMaterial(MD_Surface)
1811   Вызывает check(Material)
1814 Возвращает Material
```

<a id="sym-405525"></a>

## ENUM_CLASS_FLAGS

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.h, строка 49 · prototype

```
ENUM_CLASS_FLAGS(ESampleReadFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-405526"></a>

## AbcImporterUtilities::IsType

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.h, строка 54 · function

```
bool AbcImporterUtilities::IsType(const Alembic::Abc::MetaData & MetaData)
```

Возвращает результат T::matches с аргументами MetaData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает T::matches(MetaData)
```

<a id="sym-405527"></a>

## AbcImporterUtilities::ConvertAlembicMatrix

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.h, строка 65 · prototype

```
FMatrix AbcImporterUtilities::ConvertAlembicMatrix(const Alembic::Abc::M44d & AbcMatrix)
```

Комментарий исходника

```
ConvertAlembicMatrix, converts Abc(Alembic) matrix to UnrealEngine matrix format

@param AbcMatrix - Alembic style matrix
@return FMatrix
```

<a id="sym-405528"></a>

## AbcImporterUtilities::GenerateMaterialIndicesFromFaceSets

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.h, строка 67 · prototype

```
uint32 AbcImporterUtilities::GenerateMaterialIndicesFromFaceSets(Alembic::AbcGeom::IPolyMeshSchema & Schema,const Alembic::Abc::ISampleSelector FrameSelector,TArray<int32> & MaterialIndicesOut)
```

[Разбор связанной реализации](symbols-0406.md#sym-405489)

<a id="sym-405529"></a>

## AbcImporterUtilities::RetrieveFaceSetNames

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.h, строка 69 · prototype

```
void AbcImporterUtilities::RetrieveFaceSetNames(Alembic::AbcGeom::IPolyMeshSchema & Schema,TArray<FString> & NamesOut)
```

[Разбор связанной реализации](symbols-0406.md#sym-405490)

<a id="sym-405530"></a>

## AbcImporterUtilities::RetrieveTypedAbcData

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.h, строка 71 · function

```
bool AbcImporterUtilities::RetrieveTypedAbcData(T InSampleDataPtr,TArray<U> & OutDataArray)
```

AST · строки 71–97

```
73 Если (!InSampleDataPtr)
75   Возвращает false
79 Объявляет — const int32 NumEntries = InSampleDataPtr->size();
80 Объявляет — bool bSuccess = false;
82 Если (NumEntries)
84   Вызывает OutDataArray.AddZeroed(NumEntries)
85   Объявляет — auto DataPtr = InSampleDataPtr->get();
86   Объявляет — auto OutDataPtr = &OutDataArray[0];
89   Если (sizeof(DataPtr[0]) == sizeof(OutDataArray[0]))
91     Вызывает FMemory::Memcpy(OutDataPtr, DataPtr, sizeof(U) * NumEntries)
92     Записывает в bSuccess значение true
96 Возвращает bSuccess
```

<a id="sym-405531"></a>

## AbcImporterUtilities::ExpandVertexAttributeArray

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.h, строка 100 · function

```
void AbcImporterUtilities::ExpandVertexAttributeArray(const TArray<uint32> & InIndices,TArray<T> & InOutArray)
```

AST · строки 100–112

```
102 Объявляет — const int32 NumIndices = InIndices.Num();
103 Объявляет — TArray<T> NewArray;
104 Вызывает NewArray.Reserve(NumIndices)
106 Перебор — for (const uint32 Index : InIndices)
108   Вызывает NewArray.Add(InOutArray[Index])
111 Записывает в InOutArray значение NewArray
```

<a id="sym-405532"></a>

## AbcImporterUtilities::TriangulateIndexBuffer

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.h, строка 115 · prototype

```
void AbcImporterUtilities::TriangulateIndexBuffer(const TArray<uint32> & InFaceCounts,TArray<uint32> & InOutIndices)
```

[Разбор связанной реализации](symbols-0406.md#sym-405491)

Комментарий исходника

```
Triangulates the given index buffer (assuming incoming data is quads or quad/triangle mix)
```

<a id="sym-405533"></a>

## AbcImporterUtilities::TriangulateVertexAttributeBuffer

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.h, строка 118 · function

```
void AbcImporterUtilities::TriangulateVertexAttributeBuffer(const TArray<uint32> & InFaceCounts,TArray<T> & InOutData)
```

AST · строки 118–154

```
120 Вызывает check(InFaceCounts.Num() > 0)
121 Вызывает check(InOutData.Num() > 0)
123 Объявляет — TArray<T> NewData;
124 Вызывает NewData.Reserve(InFaceCounts.Num() * 4)
126 Объявляет — uint32 Index = 0;
127 Перебор — for (const uint32 NumIndicesForFace : InFaceCounts)
129   Если (NumIndicesForFace > 3)
132     Вызывает NewData.Add(InOutData[Index])
133     Вызывает NewData.Add(InOutData[Index + 1])
134     Вызывает NewData.Add(InOutData[Index + 3])
138     Вызывает NewData.Add(InOutData[Index + 3])
139     Вызывает NewData.Add(InOutData[Index + 1])
140     Вызывает NewData.Add(InOutData[Index + 2])
142   Иначе
144     Вызывает NewData.Add(InOutData[Index])
145     Вызывает NewData.Add(InOutData[Index + 1])
146     Вызывает NewData.Add(InOutData[Index + 2])
149   Обновляет Index операцией += с NumIndicesForFace
153 Записывает в InOutData значение NewData
```

<a id="sym-405534"></a>

## AbcImporterUtilities::ExpandPrimitiveAttributeArray

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.h, строка 156 · function

```
void AbcImporterUtilities::ExpandPrimitiveAttributeArray(const TArray<uint32> & InFaceCounts,TArray<T> & InOutArray)
```

AST · строки 156–194

```
158 Объявляет — int32 NumIndices = 0;
159 Перебор — for (const uint32 NumIndicesForFace : InFaceCounts)
161   Обновляет NumIndices операцией += с NumIndicesForFace
164 Объявляет — TArray<T> NewArray;
165 Вызывает NewArray.Reserve(NumIndices)
167 Объявляет — int32 PrimitiveIndex = 0;
168 Перебор — for (const uint32 NumIndicesForFace : InFaceCounts)
170   Объявляет — T data = InOutArray[PrimitiveIndex];
171   Если (NumIndicesForFace > 3)
174     Вызывает NewArray.Add(data)
175     Вызывает NewArray.Add(data)
176     Вызывает NewArray.Add(data)
179     Вызывает NewArray.Add(data)
180     Вызывает NewArray.Add(data)
181     Вызывает NewArray.Add(data)
183   Иначе
185     Вызывает NewArray.Add(data)
186     Вызывает NewArray.Add(data)
187     Вызывает NewArray.Add(data)
190   Операция — PrimitiveIndex++
193 Записывает в InOutArray значение NewArray
```

<a id="sym-405535"></a>

## AbcImporterUtilities::ProcessVertexAttributeArray

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.h, строка 196 · function

```
void AbcImporterUtilities::ProcessVertexAttributeArray(const TArray<uint32> & InIndices,const TArray<uint32> & InFaceCounts,const bool bTriangulation,const uint32 NumVertices,TArray<T> & InOutArray)
```

AST · строки 196–213

```
199 Если (InOutArray.Num() != InIndices.Num() && InOutArray.Num() == NumVertices)
201   Вызывает ExpandVertexAttributeArray(InIndices, InOutArray)
204 Иначе
204   Если (InOutArray.Num() != InIndices.Num() && InOutArray.Num() == InFaceCounts.Num())
206     Вызывает ExpandPrimitiveAttributeArray(InFaceCounts, InOutArray)
209   Иначе
209     Если (bTriangulation)
211       Вызывает TriangulateVertexAttributeBuffer(InFaceCounts, InOutArray)
```

<a id="sym-405536"></a>

## AbcImporterUtilities::TriangulateMaterialIndices

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.h, строка 216 · prototype

```
void AbcImporterUtilities::TriangulateMaterialIndices(const TArray<uint32> & InFaceCounts,TArray<int32> & InOutData)
```

[Разбор связанной реализации](symbols-0406.md#sym-405492)

Комментарий исходника

```
Triangulates material indices according to the face counts (quads will have to be split up into two faces / material indices)
```

<a id="sym-405537"></a>

## AbcImporterUtilities::GenerateAlembicSampleSelector

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.h, строка 219 · function

```
Alembic::Abc::ISampleSelector AbcImporterUtilities::GenerateAlembicSampleSelector(const T SelectionValue)
```

AST · строки 219–223

```
221 Объявляет — Alembic::Abc::ISampleSelector Selector(SelectionValue);
222 Возвращает Selector
```

<a id="sym-405538"></a>

## AbcImporterUtilities::GenerateAbcMeshSampleForFrame

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.h, строка 226 · prototype

```
FAbcMeshSample * AbcImporterUtilities::GenerateAbcMeshSampleForFrame(const Alembic::AbcGeom::IPolyMeshSchema & Schema,const Alembic::Abc::ISampleSelector FrameSelector,const ESampleReadFlags ReadFlags,const bool bFirstFrame=false)
```

[Разбор связанной реализации](symbols-0406.md#sym-405493)

Комментарий исходника

```
Generates the data for an FAbcMeshSample instance given an Alembic PolyMesh schema and frame index
```

<a id="sym-405539"></a>

## AbcImporterUtilities::GenerateAbcMeshSampleReadFlags

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.h, строка 229 · prototype

```
ESampleReadFlags AbcImporterUtilities::GenerateAbcMeshSampleReadFlags(const Alembic::AbcGeom::IPolyMeshSchema & Schema)
```

[Разбор связанной реализации](symbols-0406.md#sym-405494)

Комментарий исходника

```
Generates a sample read bit mask to reduce unnecessary reads / memory allocations
```

<a id="sym-405540"></a>

## AbcImporterUtilities::GenerateSmoothingGroups

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.h, строка 233 · prototype

```
void AbcImporterUtilities::GenerateSmoothingGroups(TMultiMap<uint32,uint32> & TouchingFaces,const TArray<FVector3f> & FaceNormals,TArray<uint32> & FaceSmoothingGroups,uint32 & HighestSmoothingGroup,const float HardAngleDotThreshold)
```

[Разбор связанной реализации](symbols-0406.md#sym-405495)

Комментарий исходника

```
Generated smoothing groups based on the given face normals, will compare angle between adjacent normals to determine whether or not an edge is hard/soft
and calculates the smoothing group information with the edge data
```

<a id="sym-405541"></a>

## AbcImporterUtilities::GenerateAbcMeshSampleDataForFrame

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.h, строка 237 · prototype

```
bool AbcImporterUtilities::GenerateAbcMeshSampleDataForFrame(const Alembic::AbcGeom::IPolyMeshSchema & Schema,const Alembic::Abc::ISampleSelector FrameSelector,FAbcMeshSample * & Sample,const ESampleReadFlags ReadFlags,const bool bFirstFrame)
```

[Разбор связанной реализации](symbols-0406.md#sym-405496)

Комментарий исходника

```
Generates AbcMeshSample with given parameters and schema
```

<a id="sym-405542"></a>

## AbcImporterUtilities::ReadUVSetData

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.h, строка 240 · prototype

```
void AbcImporterUtilities::ReadUVSetData(Alembic::AbcGeom::IV2fGeomParam & UVCoordinateParameter,const Alembic::Abc::ISampleSelector FrameSelector,TArray<FVector2f> & OutUVs,const TArray<uint32> & MeshIndices,const bool bNeedsTriangulation,const TArray<uint32> & FaceCounts,const int32 NumVertices)
```

[Разбор связанной реализации](symbols-0406.md#sym-405499)

Комментарий исходника

```
Read out texture coordinate data from Alembic GeometryParameter
```

<a id="sym-405543"></a>

## AbcImporterUtilities::GenerateSmoothingGroupsIndices

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.h, строка 242 · prototype

```
void AbcImporterUtilities::GenerateSmoothingGroupsIndices(FAbcMeshSample * MeshSample,float HardEdgeAngleThreshold)
```

[Разбор связанной реализации](symbols-0406.md#sym-405500)

<a id="sym-405544"></a>

## AbcImporterUtilities::CalculateNormals

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.h, строка 244 · prototype

```
void AbcImporterUtilities::CalculateNormals(FAbcMeshSample * Sample)
```

[Разбор связанной реализации](symbols-0406.md#sym-405501)

<a id="sym-405545"></a>

## AbcImporterUtilities::CalculateSmoothNormals

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.h, строка 246 · prototype

```
void AbcImporterUtilities::CalculateSmoothNormals(FAbcMeshSample * Sample)
```

[Разбор связанной реализации](symbols-0406.md#sym-405502)

<a id="sym-405546"></a>

## AbcImporterUtilities::CalculateNormalsWithSmoothingGroups

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.h, строка 248 · prototype

```
void AbcImporterUtilities::CalculateNormalsWithSmoothingGroups(FAbcMeshSample * Sample,const TArray<uint32> & SmoothingMasks,const uint32 NumSmoothingGroups)
```

[Разбор связанной реализации](symbols-0406.md#sym-405503)

<a id="sym-405547"></a>

## AbcImporterUtilities::CalculateNormalsWithSampleData

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.h, строка 249 · prototype

```
void AbcImporterUtilities::CalculateNormalsWithSampleData(FAbcMeshSample * Sample,const FAbcMeshSample * SourceSample)
```

[Разбор связанной реализации](symbols-0406.md#sym-405504)

<a id="sym-405548"></a>

## AbcImporterUtilities::ComputeTangents

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.h, строка 251 · prototype

```
void AbcImporterUtilities::ComputeTangents(FAbcMeshSample * Sample,bool bIgnoreDegenerateTriangles,IMeshUtilities & MeshUtilities)
```

[Разбор связанной реализации](symbols-0406.md#sym-405505)

<a id="sym-405549"></a>

## AbcImporterUtilities::RetrieveTimeForFrame

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.h, строка 253 · function

```
float AbcImporterUtilities::RetrieveTimeForFrame(T & Schema,const uint32 FrameIndex)
```

AST · строки 253–259

```
255 Вызывает checkf(Schema.valid(), TEXT("Invalid Schema"))
256 Объявляет — Alembic::AbcCoreAbstract::TimeSamplingPtr TimeSampler = Schema.getTimeSampling();
257 Объявляет — const double Time = TimeSampler->getSampleTime(FrameIndex);
258 Возвращает (float)Time
```

<a id="sym-405550"></a>

## AbcImporterUtilities::GetMinAndMaxTime

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.h, строка 261 · function

```
void AbcImporterUtilities::GetMinAndMaxTime(T & Schema,float & MinTime,float & MaxTime)
```

AST · строки 261–267

```
263 Вызывает checkf(Schema.valid(), TEXT("Invalid Schema"))
264 Объявляет — Alembic::AbcCoreAbstract::TimeSamplingPtr TimeSampler = Schema.getTimeSampling();
265 Записывает в MinTime значение (float)TimeSampler->getSampleTime(0)
266 Записывает в MaxTime значение (float)TimeSampler->getSampleTime(Schema.getNumSamples() - 1)
```

<a id="sym-405551"></a>

## AbcImporterUtilities::GetStartTimeAndFrame

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.h, строка 269 · function

```
void AbcImporterUtilities::GetStartTimeAndFrame(T & Schema,float & StartTime,uint32 & StartFrame)
```

AST · строки 269–279

```
271 Вызывает checkf(Schema.valid(), TEXT("Invalid Schema"))
272 Объявляет — Alembic::AbcCoreAbstract::TimeSamplingPtr TimeSampler = Schema.getTimeSampling();
274 Записывает в StartTime значение (float)TimeSampler->getSampleTime(0)
275 Объявляет — Alembic::AbcCoreAbstract::TimeSamplingType SamplingType = TimeSampler->getTimeSamplingType();
278 Записывает в StartFrame значение FMath::Max<int32>( FMath::CeilToInt(StartTime / (float)SamplingType.getTimePerCycle()), 0 )
```

<a id="sym-405552"></a>

## AbcImporterUtilities::GetStartTimeAndFrame

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.h, строка 281 · function

```
void AbcImporterUtilities::GetStartTimeAndFrame(T & Schema,float & StartTime,int32 & StartFrame)
```

AST · строки 281–291

```
283 Вызывает checkf(Schema.valid(), TEXT("Invalid Schema"))
284 Объявляет — Alembic::AbcCoreAbstract::TimeSamplingPtr TimeSampler = Schema.getTimeSampling();
286 Записывает в StartTime значение (float)TimeSampler->getSampleTime(0)
287 Объявляет — Alembic::AbcCoreAbstract::TimeSamplingType SamplingType = TimeSampler->getTimeSamplingType();
290 Записывает в StartFrame значение FMath::CeilToInt(StartTime / (float)SamplingType.getTimePerCycle())
```

<a id="sym-405553"></a>

## AbcImporterUtilities::MergeMeshSamples

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.h, строка 293 · prototype

```
FAbcMeshSample * AbcImporterUtilities::MergeMeshSamples(const TArray<const FAbcMeshSample * > & Samples)
```

[Разбор связанной реализации](symbols-0406.md#sym-405506)

<a id="sym-405554"></a>

## AbcImporterUtilities::MergeMeshSamples

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.h, строка 295 · prototype

```
FAbcMeshSample * AbcImporterUtilities::MergeMeshSamples(FAbcMeshSample * MeshSampleOne,FAbcMeshSample * MeshSampleTwo)
```

[Разбор связанной реализации](symbols-0406.md#sym-405507)

<a id="sym-405555"></a>

## AbcImporterUtilities::AppendMeshSample

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.h, строка 297 · prototype

```
void AbcImporterUtilities::AppendMeshSample(FAbcMeshSample * MeshSampleOne,const FAbcMeshSample * MeshSampleTwo)
```

[Разбор связанной реализации](symbols-0406.md#sym-405508)

<a id="sym-405556"></a>

## AbcImporterUtilities::GetHierarchyForObject

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.h, строка 299 · prototype

```
void AbcImporterUtilities::GetHierarchyForObject(const Alembic::Abc::IObject & Object,TDoubleLinkedList<Alembic::AbcGeom::IXform> & Hierarchy)
```

[Разбор связанной реализации](symbols-0406.md#sym-405509)

<a id="sym-405557"></a>

## AbcImporterUtilities::PropogateMatrixTransformationToSample

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.h, строка 301 · prototype

```
void AbcImporterUtilities::PropogateMatrixTransformationToSample(FAbcMeshSample * Sample,const FMatrix & Matrix)
```

[Разбор связанной реализации](symbols-0406.md#sym-405510)

<a id="sym-405558"></a>

## AbcImporterUtilities::GenerateDeltaFrameDataMatrix

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.h, строка 304 · prototype

```
void AbcImporterUtilities::GenerateDeltaFrameDataMatrix(const TArray<FVector3f> & FrameVertexData,const TArray<FVector3f> & FrameNormalData,const TArray<FVector3f> & AverageVertexData,const TArray<FVector3f> & AverageNormalData,const int32 SampleIndex,const int32 AverageVertexOffset,const int32 AverageIndexOffset,const FVector & SamplePositionOffset,TArray64<float> & OutGeneratedMatrix,TArray64<float> & OutGeneratedNormalsMatrix)
```

[Разбор связанной реализации](symbols-0406.md#sym-405511)

Комментарий исходника

```
Generates the delta frame data for the given average and frame vertex data
```

<a id="sym-405559"></a>

## AbcImporterUtilities::GenerateCompressedMeshData

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.h, строка 308 · prototype

```
void AbcImporterUtilities::GenerateCompressedMeshData(FCompressedAbcData & CompressedData,const uint32 NumUsedSingularValues,const uint32 NumSamples,const TArrayView64<float> & BasesMatrix,const TArrayView64<float> & NormalsBasesMatrix,const TArray64<float> & BasesWeights,const float SampleTimeStep,const float StartTime)
```

[Разбор связанной реализации](symbols-0406.md#sym-405512)

Комментарий исходника

```
Populates compressed data structure from the result PCA compression bases and weights
```

<a id="sym-405560"></a>

## AbcImporterUtilities::CalculateNewStartAndEndFrameIndices

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.h, строка 311 · prototype

```
void AbcImporterUtilities::CalculateNewStartAndEndFrameIndices(const float FrameStepRatio,int32 & InOutStartFrameIndex,int32 & InOutEndFrameIndex)
```

[Разбор связанной реализации](symbols-0406.md#sym-405513)

<a id="sym-405561"></a>

## AbcImporterUtilities::AreVerticesEqual

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.h, строка 313 · prototype

```
bool AbcImporterUtilities::AreVerticesEqual(const FSoftSkinVertex & V1,const FSoftSkinVertex & V2)
```

[Разбор связанной реализации](symbols-0406.md#sym-405514)

<a id="sym-405562"></a>

## AbcImporterUtilities::ApplyConversion

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.h, строка 316 · prototype

```
void AbcImporterUtilities::ApplyConversion(FAbcMeshSample * InOutSample,const FAbcConversionSettings & InConversionSettings,const bool bShouldInverseBuffers)
```

[Разбор связанной реализации](symbols-0406.md#sym-405515)

Комментарий исходника

```
Applies user/preset conversion to the given sample
```

<a id="sym-405563"></a>

## AbcImporterUtilities::ApplyConversion

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.h, строка 319 · prototype

```
void AbcImporterUtilities::ApplyConversion(TArray<FMatrix> & InOutMatrices,const FAbcConversionSettings & InConversionSettings)
```

[Разбор связанной реализации](symbols-0406.md#sym-405521)

Комментарий исходника

```
Applies user/preset conversion to the given matrices
```

<a id="sym-405564"></a>

## AbcImporterUtilities::ApplyConversion

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.h, строка 322 · prototype

```
void AbcImporterUtilities::ApplyConversion(FMatrix & InOutMatrix,const FAbcConversionSettings & InConversionSettings)
```

[Разбор связанной реализации](symbols-0406.md#sym-405519)

Комментарий исходника

```
Applies user/preset conversion to the given matrices
```

<a id="sym-405565"></a>

## AbcImporterUtilities::ExtractBounds

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.h, строка 325 · prototype

```
FBoxSphereBounds AbcImporterUtilities::ExtractBounds(Alembic::Abc::IBox3dProperty InBoxBoundsProperty)
```

[Разбор связанной реализации](symbols-0406.md#sym-405518)

Комментарий исходника

```
Extracts the bounding box from the given alembic property (initialised to zero if the property is invalid)
```

<a id="sym-405566"></a>

## AbcImporterUtilities::ApplyConversion

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.h, строка 328 · prototype

```
void AbcImporterUtilities::ApplyConversion(FBoxSphereBounds & InOutBounds,const FAbcConversionSettings & InConversionSettings)
```

[Разбор связанной реализации](symbols-0406.md#sym-405520)

Комментарий исходника

```
Applies user/preset conversion to the given BoxSphereBounds
```

<a id="sym-405567"></a>

## AbcImporterUtilities::IsObjectVisible

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.h, строка 330 · prototype

```
bool AbcImporterUtilities::IsObjectVisible(const Alembic::Abc::IObject & Object,const Alembic::Abc::ISampleSelector FrameSelector)
```

[Разбор связанной реализации](symbols-0406.md#sym-405516)

Комментарий исходника

```
Returns whether or not the given Object is visible according at the retrieved frame using SampleSelector (this includes parent Objects)
```

<a id="sym-405568"></a>

## AbcImporterUtilities::IsObjectVisibilityConstant

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.h, строка 332 · prototype

```
bool AbcImporterUtilities::IsObjectVisibilityConstant(const Alembic::Abc::IObject & Object)
```

[Разбор связанной реализации](symbols-0406.md#sym-405517)

Комментарий исходника

```
Returns whether or not the Objects visibility property is constant across the entire sequence (this includes parent Objects)
```

<a id="sym-405569"></a>

## AbcImporterUtilities::GeometryCacheDataForMeshSample

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.h, строка 335 · prototype

```
void AbcImporterUtilities::GeometryCacheDataForMeshSample(FGeometryCacheMeshData & OutMeshData,const FAbcMeshSample * MeshSample,const uint32 MaterialOffset,const float SecondsPerFrame,const bool bUseVelocitiesAsMotionVectors,const bool bStoreImportedVertexNumbers)
```

[Разбор связанной реализации](symbols-0406.md#sym-405522)

Комментарий исходника

```
Generates and populates a FGeometryCacheMeshData instance from and for the given mesh sample
```

<a id="sym-405570"></a>

## AbcImporterUtilities::MergePolyMeshesToMeshData

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.h, строка 352 · prototype

```
void AbcImporterUtilities::MergePolyMeshesToMeshData(int32 FrameIndex,int32 FrameStart,float SecondsPerFrame,bool bUseVelocitiesAsMotionVectors,const TArray<FAbcPolyMesh * > & PolyMeshes,const TArray<int32> LookupMaterialSlot,float & FrameTime,FGeometryCacheMeshData & MeshData,int32 & PreviousNumVertices,bool & bConstantTopology,bool bStoreImportedVertexNumbers)
```

[Разбор связанной реализации](symbols-0406.md#sym-405523)

Комментарий исходника

```
Merges the given PolyMeshes at the given FrameIndex into a GeometryCacheMeshData

@param FrameIndex			The frame index to merge the PolyMeshes at
@param FrameStart			The starting frame number of the range being processed
@param SecondsPerFrame		The time step of the Abc file
@param bUseVelocitiesAsMotionVectors		Converts the AbcPolyMesh velocities to motion vectors
@param PolyMeshes			The PolyMeshes to merge, which will be sampled at FrameIndex
@param LookupMaterialSlot	Mapping from original face set index (index in flattened list of facesets to import) to material slot (one for each unique faceset name)
@param FrameTime				The frame time that corresponds to FrameIndex
@param MeshData				The GeometryCacheMeshData where to output the merged PolyMeshes
@param PreviousNumVertices	The number of vertices in the merged PolyMeshes, used to determine if its topology is constant between 2 frames
@param bConstantTopology		Flag to indicate if the merged PolyMeshes has constant topology
@param bStoreImportedVertexNumbers Set to true when we want to store the original dcc vertex numbers for each vertex.
```

<a id="sym-405571"></a>

## AbcImporterUtilities::RetrieveMaterial

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImportUtilities.h, строка 359 · prototype

```
UMaterialInterface * AbcImporterUtilities::RetrieveMaterial(FAbcFile & AbcFile,const FString & MaterialName,UObject * InParent,EObjectFlags Flags)
```

[Разбор связанной реализации](symbols-0406.md#sym-405524)

Комментарий исходника

```
Retrieves a material from an AbcFile according to the given name and resaves it into the parent package
```

<a id="sym-405572"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImporter.cpp, строка 58 · prototype

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END DEFINE_LOG_CATEGORY_STATIC(LogAbcImporter,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-405573"></a>

## FAbcImporter::FAbcImporter

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImporter.cpp, строка 69 · function

```
FAbcImporter::FAbcImporter()
```

AST · строки 69–73

```
70 Инициализирует — : ImportSettings(nullptr), AbcFile(nullptr)
71 Пустое тело функции.
```

<a id="sym-405574"></a>

## FAbcImporter::~FAbcImporter

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImporter.cpp, строка 75 · function

```
FAbcImporter::~FAbcImporter()
```

AST · строки 75–78

```
77 Операция — delete AbcFile
```

<a id="sym-405575"></a>

## FAbcImporter::UpdateAssetImportData

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImporter.cpp, строка 80 · function

```
void FAbcImporter::UpdateAssetImportData(UAbcAssetImportData * AssetImportData)
```

AST · строки 80–98

```
82 Вызывает AssetImportData->TrackNames.Empty()
83 Объявляет — const TArray<FAbcPolyMesh*>& PolyMeshes = AbcFile->GetPolyMeshes();
84 Перебор — for (const FAbcPolyMesh* PolyMesh : PolyMeshes)
86   Если (PolyMesh->bShouldImport)
88     Вызывает AssetImportData->TrackNames.Add(PolyMesh->GetName())
92 Записывает в AssetImportData->SamplingSettings значение ImportSettings->SamplingSettings
93 Записывает в AssetImportData->NormalGenerationSettings значение ImportSettings->NormalGenerationSettings
94 Записывает в AssetImportData->CompressionSettings значение ImportSettings->CompressionSettings
95 Записывает в AssetImportData->StaticMeshSettings значение ImportSettings->StaticMeshSettings
96 Записывает в AssetImportData->GeometryCacheSettings значение ImportSettings->GeometryCacheSettings
97 Записывает в AssetImportData->ConversionSettings значение ImportSettings->ConversionSettings
```

<a id="sym-405576"></a>

## FAbcImporter::RetrieveAssetImportData

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImporter.cpp, строка 100 · function

```
void FAbcImporter::RetrieveAssetImportData(UAbcAssetImportData * AssetImportData)
```

AST · строки 100–125

```
102 Объявляет — bool bAnySetForImport = false;
104 Перебор — for (FAbcPolyMesh* PolyMesh : AbcFile->GetPolyMeshes())
106   Если (AssetImportData->TrackNames.Contains(PolyMesh->GetName()))
108     Записывает в PolyMesh->bShouldImport значение true
109     Записывает в bAnySetForImport значение true
111   Иначе
113     Записывает в PolyMesh->bShouldImport значение false
118 Если (!bAnySetForImport)
120   Перебор — for (FAbcPolyMesh* PolyMesh : AbcFile->GetPolyMeshes())
122     Записывает в PolyMesh->bShouldImport значение true
```

<a id="sym-405577"></a>

## FAbcImporter::OpenAbcFileForImport

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImporter.cpp, строка 127 · function

```
const EAbcImportError FAbcImporter::OpenAbcFileForImport(const FString InFilePath)
```

AST · строки 127–131

```
129 Записывает в AbcFile значение new FAbcFile(InFilePath)
130 Возвращает AbcFile->Open()
```

<a id="sym-405578"></a>

## FAbcImporter::ImportTrackData

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImporter.cpp, строка 133 · function

```
const EAbcImportError FAbcImporter::ImportTrackData(const int32 InNumThreads,UAbcImportSettings * InImportSettings)
```

AST · строки 133–140

```
135 Записывает в ImportSettings значение InImportSettings
136 Записывает в ImportSettings->NumThreads значение InNumThreads
137 Объявляет — EAbcImportError Error = AbcFile->Import(ImportSettings);
139 Возвращает Error
```

<a id="sym-405579"></a>

## FAbcImporter::CreateObjectInstance

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImporter.cpp, строка 143 · function

```
T * FAbcImporter::CreateObjectInstance(UObject * & InParent,const FString & ObjectName,const EObjectFlags Flags,bool & bObjectAlreadyExists)
```

AST · строки 143–189

```
146 Объявляет — UPackage* Package = nullptr;
147 Объявляет — FString NewPackageName;
148 Записывает в bObjectAlreadyExists значение false
151 Записывает в NewPackageName значение FPackageName::GetLongPackagePath(InParent->GetOutermost()->GetPathName()) + TEXT("/") + ObjectName
152 Записывает в NewPackageName значение UPackageTools::SanitizePackageName(NewPackageName)
153 Записывает в Package значение CreatePackage(*NewPackageName)
155 Объявляет — const FString SanitizedObjectName = ObjectTools::SanitizeObjectName(ObjectName);
157 Объявляет — T* ExistingTypedObject = FindObject<T>(Package, *SanitizedObjectName);
158 Объявляет — UObject* ExistingObject = FindObject<UObject>(Package, *SanitizedObjectName);
160 Если (ExistingTypedObject != nullptr)
162   Вызывает ExistingTypedObject->PreEditChange(nullptr)
163   Записывает в bObjectAlreadyExists значение true
164   Возвращает ExistingTypedObject
166 Иначе
166   Если (ExistingObject != nullptr)
170     Объявляет — const bool bDeleteSucceeded = ObjectTools::DeleteSingleObject(ExistingObject);
172     Если (bDeleteSucceeded)
175       Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
178       Записывает в Package значение CreatePackage(*NewPackageName)
179       Записывает в InParent значение Package
181     Иначе
184       Возвращает nullptr
188 Возвращает NewObject<T>(Package, FName(*SanitizedObjectName), Flags | RF_Public)
```

<a id="sym-405580"></a>

## FAbcImporter::CreateStaticMeshFromSample

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImporter.cpp, строка 191 · function

```
UStaticMesh * FAbcImporter::CreateStaticMeshFromSample(UObject * InParent,const FString & Name,EObjectFlags Flags,const TArray<FString> & UniqueFaceSetNames,const TArray<int32> & LookupMaterialSlot,const FAbcMeshSample * Sample)
```

AST · строки 191–265

```
193 Объявляет — bool bObjectAlreadyExists = false;
194 Объявляет — UStaticMesh* StaticMesh = CreateObjectInstance<UStaticMesh>(InParent, Name, Flags, bObjectAlreadyExists);
197 Если (StaticMesh)
200   Объявляет — int32 LODIndex = 0;
201   Вызывает StaticMesh->AddSourceModel()
202   Объявляет — FMeshDescription* MeshDescription = StaticMesh->CreateMeshDescription(LODIndex);
204   Вызывает StaticMesh->SetLightingGuid()
207   Вызывает StaticMesh->SetLightMapResolution(64)
208   Вызывает StaticMesh->SetLightMapCoordinateIndex(1)
211   Объявляет — UMaterial* DefaultMaterial = UMaterial::GetDefaultMaterial(MD_Surface);
212   Вызывает check(DefaultMaterial)
215   Вызывает StaticMesh->GetStaticMaterials().Empty()
218   Перебор — for (const FString& FaceSetName : UniqueFaceSetNames)
220     Объявляет — UMaterialInterface* Material = AbcImporterUtilities::RetrieveMaterial(*AbcFile, FaceSetName, InParent, Flags);
222     Если (Material == nullptr)
224       Записывает в Material значение DefaultMaterial
226     Иначе
226       Если (Material != DefaultMaterial)
228         Вызывает Material->PostEditChange()
231     Объявляет — FName MaterialName(*FaceSetName);
233     Вызывает StaticMesh->GetStaticMaterials().Add(FStaticMaterial(Material, MaterialName, MaterialName))
236   Вызывает GenerateMeshDescriptionFromSample(UniqueFaceSetNames, LookupMaterialSlot, Sample, MeshDescription)
239   Объявляет — FStaticMeshSourceModel& SrcModel = StaticMesh->GetSourceModel(LODIndex);
241   Записывает в SrcModel.BuildSettings.bRecomputeNormals значение false
242   Записывает в SrcModel.BuildSettings.bRecomputeTangents значение false
243   Записывает в SrcModel.BuildSettings.bUseMikkTSpace значение false
245   Записывает в SrcModel.BuildSettings.bGenerateLightmapUVs значение ImportSettings->StaticMeshSettings.bGenerateLightmapUVs
247   Записывает в SrcModel.BuildSettings.DstLightmapIndex значение 1
250   Вызывает StaticMesh->CommitMeshDescription(LODIndex)
253   Вызывает StaticMesh->SetImportVersion(EImportStaticMeshVersion::LastVersion)
255   Вызывает FMeshBudgetProjectSettingsUtils::SetLodGroupForStaticMesh(StaticMesh)
258   Вызывает StaticMesh->Build(false)
261   Вызывает StaticMesh->CreateBodySetup()
264 Возвращает StaticMesh
```

<a id="sym-405581"></a>

## FAbcImporter::ImportAsStaticMesh

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImporter.cpp, строка 267 · function

```
const TArray<UStaticMesh * > FAbcImporter::ImportAsStaticMesh(UObject * InParent,EObjectFlags Flags)
```

AST · строки 267–348

```
269 Вызывает checkf(AbcFile->GetNumPolyMeshes() > 0, TEXT("No poly meshes found"))
271 Объявляет — TArray<UStaticMesh*> ImportedStaticMeshes;
272 Объявляет — const FAbcStaticMeshSettings& StaticMeshSettings = ImportSettings->StaticMeshSettings;
274 Объявляет — TFunction<void(int32, FAbcFile*)> Func = [this, &ImportedStaticMeshes, StaticMeshSettings, InParent, Flags](int32 FrameIndex, FAbcFile* InFile) { const TArray<FAbcPolyMesh*>& PolyMeshes = AbcFile->GetPolyMeshes(); if (StaticMeshSettings.bMergeMeshes) { // Merge all meshes in the Alembic cache to one single static mesh TArray<const FAbcMeshSample*> SamplesToMerge; for (const FAbcPolyMesh* PolyMesh : PolyMeshes) { if (PolyMesh->bShouldImport) { const FAbcMeshSample* Sample = PolyMesh->GetSample(FrameIndex); SamplesToMerge.Add(Sample); } } if (SamplesToMerge.Num()) { FAbcMeshSample* MergedSample = AbcImporterUtilities::MergeMeshSamples(SamplesToMerge); UStaticMesh* StaticMesh = CreateStaticMeshFromSample(InParent, InParent != GetTransientPackage() ? FPaths::GetBaseFilename(InParent->GetName()) : (FPaths::GetBaseFilename(AbcFile->GetFilePath()) + "_" + FGuid::NewGuid().ToString()), Flags, AbcFile->GetUniqueFaceSetNames(), AbcFile->GetLookupMaterialSlot(), MergedSample); if (StaticMesh) { ImportedStaticMeshes.Add(StaticMesh); } delete MergedSample; // Delete this temporary mesh } } else { for (const FAbcPolyMesh* PolyMesh : PolyMeshes) { const FAbcMeshSample* Sample = PolyMesh->GetSample(FrameIndex); if (PolyMesh->bShouldImport && Sample) { TArray<int32> LookupMaterialSlot; for (int32 MaterialSlotIndex = 0; MaterialSlotIndex < PolyMesh->FaceSetNames.Num(); ++MaterialSlotIndex) { LookupMaterialSlot.Add(MaterialSlotIndex); } // Setup static mesh instance UStaticMesh* StaticMesh = CreateStaticMeshFromSample(InParent, InParent != GetTransientPackage() ? PolyMesh->GetName() : PolyMesh->GetName() + "_" + FGuid::NewGuid().ToString(), Flags, PolyMesh->FaceSetNames, LookupMaterialSlot, Sample); if (StaticMesh) { ImportedStaticMeshes.Add(StaticMesh); } } } } };
340 Объявляет — EFrameReadFlags ReadFlags = ( ImportSettings->StaticMeshSettings.bPropagateMatrixTransformations ? EFrameReadFlags::ApplyMatrix : EFrameReadFlags::None ) | EFrameReadFlags::ForceSingleThreaded;
341 Вызывает AbcFile->ProcessFrames(Func, ReadFlags)
343 Объявляет — TArray<UObject*> Assets;
344 Вызывает Assets.Append(ImportedStaticMeshes)
345 Вызывает SetMetaData(Assets)
347 Возвращает ImportedStaticMeshes
```

<a id="sym-405582"></a>

## FAbcImporter::ImportAsStaticMesh::__anon2edeaf7c0102

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImporter.cpp, строка 275 · function

```
FAbcImporter::ImportAsStaticMesh::__anon2edeaf7c0102(int32 FrameIndex, FAbcFile* InFile)
```

Лямбда AST · строки 275–337

```
274 Захват лямбды — [this, &ImportedStaticMeshes, StaticMeshSettings, InParent, Flags]
276 Объявляет — const TArray<FAbcPolyMesh*>& PolyMeshes = AbcFile->GetPolyMeshes();
277 Если (StaticMeshSettings.bMergeMeshes)
280   Объявляет — TArray<const FAbcMeshSample*> SamplesToMerge;
281   Перебор — for (const FAbcPolyMesh* PolyMesh : PolyMeshes)
283     Если (PolyMesh->bShouldImport)
285       Объявляет — const FAbcMeshSample* Sample = PolyMesh->GetSample(FrameIndex);
286       Вызывает SamplesToMerge.Add(Sample)
290   Если (SamplesToMerge.Num())
292     Объявляет — FAbcMeshSample* MergedSample = AbcImporterUtilities::MergeMeshSamples(SamplesToMerge);
294     Объявляет — UStaticMesh* StaticMesh = CreateStaticMeshFromSample(InParent, InParent != GetTransientPackage() ? FPaths::GetBaseFilename(InParent->GetName()) : (FPaths::GetBaseFilename(AbcFile->GetFilePath()) + "_" + FGuid::NewGuid().ToString()), Flags, AbcFile->GetUniqueFaceSetNames(), AbcFile->GetLookupMaterialSlot(), MergedSample);
301     Если (StaticMesh)
303       Вызывает ImportedStaticMeshes.Add(StaticMesh)
306     Операция — delete MergedSample
309 Иначе
311   Перебор — for (const FAbcPolyMesh* PolyMesh : PolyMeshes)
313     Объявляет — const FAbcMeshSample* Sample = PolyMesh->GetSample(FrameIndex);
314     Если (PolyMesh->bShouldImport && Sample)
316       Объявляет — TArray<int32> LookupMaterialSlot;
317       Цикл — for (int32 MaterialSlotIndex = 0; MaterialSlotIndex < PolyMesh->FaceSetNames.Num(); ++MaterialSlotIndex)
319         Вызывает LookupMaterialSlot.Add(MaterialSlotIndex)
323       Объявляет — UStaticMesh* StaticMesh = CreateStaticMeshFromSample(InParent, InParent != GetTransientPackage() ? PolyMesh->GetName() : PolyMesh->GetName() + "_" + FGuid::NewGuid().ToString(), Flags, PolyMesh->FaceSetNames, LookupMaterialSlot, Sample);
330       Если (StaticMesh)
332         Вызывает ImportedStaticMeshes.Add(StaticMesh)
```

<a id="sym-405583"></a>

## FAbcImporter::ImportAsGeometryCache

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImporter.cpp, строка 350 · function

```
UGeometryCache * FAbcImporter::ImportAsGeometryCache(UObject * InParent,EObjectFlags Flags)
```

AST · строки 350–598

```
353 Объявляет — bool bObjectAlreadyExists = false;
354 Объявляет — UGeometryCache* GeometryCache = CreateObjectInstance<UGeometryCache>(InParent, InParent != GetTransientPackage() ? FPaths::GetBaseFilename(InParent->GetName()) : (FPaths::GetBaseFilename(AbcFile->GetFilePath()) + "_" + FGuid::NewGuid().ToString()), Flags, bObjectAlreadyExists);
357 Если (GeometryCache)
359   Объявляет — TArray<TUniquePtr<FComponentReregisterContext>> ReregisterContexts;
360   Цикл — for (TObjectIterator<UGeometryCacheComponent> CacheIt; CacheIt; ++CacheIt)
362     Если (CacheIt->GetGeometryCache() == GeometryCache)
364       Вызывает ReregisterContexts.Add(MakeUnique<FComponentReregisterContext>(*CacheIt))
369   Вызывает GeometryCache->ClearForReimporting()
372   Объявляет — UMaterial* DefaultMaterial = UMaterial::GetDefaultMaterial(MD_Surface);
373   Вызывает check(DefaultMaterial)
375   Объявляет — auto CreateMaterial = [this, GeometryCache, DefaultMaterial, InParent, Flags](const FString& FaceSetName) { FName MaterialName(*FaceSetName); UMaterialInterface* Material = AbcImporterUtilities::RetrieveMaterial(*AbcFile, FaceSetName, InParent, Flags); check(Material); if (Material != DefaultMaterial) { Material->PostEditChange(); } GeometryCache->Materials.Add(Material); GeometryCache->MaterialSlotNames.Add(MaterialName); };
392   Объявляет — const int32 NumPolyMeshes = AbcFile->GetNumPolyMeshes();
393   Если (NumPolyMeshes != 0)
395     Объявляет — TArray<UGeometryCacheTrackStreamable*> Tracks;
397     Объявляет — const bool bContainsHeterogeneousMeshes = AbcFile->ContainsHeterogeneousMeshes();
398     Если (ImportSettings->GeometryCacheSettings.bApplyConstantTopologyOptimizations && bContainsHeterogeneousMeshes)
400       Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Warning, LOCTEXT("HeterogeneousMeshesAndForceSingle", "Unable to enforce constant topology optimizations as the imported tracks contain topology varying data."));
401       Вызывает FAbcImportLogger::AddImportMessage(Message)
405     Объявляет — FFeedbackContextEditor GeoCacheContext;
406     Объявляет — const FString AssetName = GeometryCache->GetName();
407     Объявляет — const int32 NumFrames = (ImportSettings->SamplingSettings.FrameEnd + 1) - ImportSettings->SamplingSettings.FrameStart;
408     Объявляет — int32 TotalFrames = 0;
410     Объявляет — FString Title = FString::Format(TEXT("Importing frames for {0} ({1}/{2})"), { AssetName, 0, NumFrames });
411     Объявляет — FScopedSlowTask SlowTask(static_cast<float>(NumFrames), FText::FromString(Title), true, GeoCacheContext);
412     Вызывает SlowTask.MakeDialog(true)
413     Объявляет — float CompletedFrames = 0.0f;
415     Если (ImportSettings->GeometryCacheSettings.bFlattenTracks)
418       Объявляет — UGeometryCacheCodecV1* Codec = NewObject<UGeometryCacheCodecV1>(GeometryCache, FName(*FString(TEXT("Flattened_Codec"))), RF_Public);
419       Вызывает Codec->InitializeEncoder(ImportSettings->GeometryCacheSettings.CompressedPositionPrecision, ImportSettings->GeometryCacheSettings.CompressedTextureCoordinatesNumberOfBits)
420       Объявляет — UGeometryCacheTrackStreamable* Track = NewObject<UGeometryCacheTrackStreamable>(GeometryCache, FName(*FString(TEXT("Flattened_Track"))), RF_Public);
422       Объявляет — const bool bCalculateMotionVectors = (ImportSettings->GeometryCacheSettings.MotionVectors == EAbcGeometryCacheMotionVectorsImport::CalculateMotionVectorsDuringImport);
423       Вызывает Track->BeginCoding(Codec, ImportSettings->GeometryCacheSettings.bApplyConstantTopologyOptimizations && !bContainsHeterogeneousMeshes, bCalculateMotionVectors, ImportSettings->GeometryCacheSettings.bOptimizeIndexBuffers)
424       Вызывает Tracks.Add(Track)
426       Объявляет — const TArray<FAbcPolyMesh*>& PolyMeshes = AbcFile->GetPolyMeshes();
427       Объявляет — TArray<float> FrameTimes;
428       Вызывает FrameTimes.SetNum(NumFrames)
430       Объявляет — const int32 NumTracks = Tracks.Num();
431       Объявляет — int32 PreviousNumVertices = 0;
432       Объявляет — TFunction<void(int32, FAbcFile*)> Callback = [this, &Tracks, &PolyMeshes, &PreviousNumVertices, &FrameTimes, &SlowTask, &CompletedFrames, &TotalFrames, &AssetName, NumFrames](int32 FrameIndex, const FAbcFile* InAbcFile) { const bool bUseVelocitiesAsMotionVectors = (ImportSettings->GeometryCacheSettings.MotionVectors == EAbcGeometryCacheMotionVectorsImport::ImportAbcVelocitiesAsMotionVectors); FGeometryCacheMeshData MeshData; bool bConstantTopology = true; const bool bStoreImportedVertexNumbers = ImportSettings->GeometryCacheSettings.bStoreImportedVertexNumbers; int32 FrameTimeIndex = FMath::Max(0, FrameIndex - ImportSettings->SamplingSettings.FrameStart); AbcImporterUtilities::MergePolyMeshesToMeshData(FrameIndex, ImportSettings->SamplingSettings.FrameStart, AbcFile->GetSecondsPerFrame(), bUseVelocitiesAsMotionVectors, PolyMeshes, AbcFile->GetLookupMaterialSlot(), FrameTimes[FrameTimeIndex], MeshData, PreviousNumVertices, bConstantTopology, bStoreImportedVertexNumbers); const float FrameRate = InAbcFile->GetFramerate(); // Convert frame times to frame numbers and back to time to avoid float imprecision const float FrameTime = static_cast<float>(FMath::RoundToInt(FrameTimes[FrameTimeIndex] * FrameRate) - FMath::RoundToInt(InAbcFile->GetImportTimeOffset() * FrameRate)) / FrameRate; Tracks[0]->AddMeshSample(MeshData, FrameTime, bConstantTopology); ++CompletedFrames; if (IsInGameThread()) { TotalFrames += int32(CompletedFrames); FString Title = FString::Format(TEXT("Importing frames for {0} ({1}/{2})"), { AssetName, TotalFrames, NumFrames }); SlowTask.EnterProgressFrame(CompletedFrames, FText::FromString(Title)); CompletedFrames = 0.0f; } };
462       Если (!AbcFile->ProcessFrames(Callback, EFrameReadFlags::ApplyMatrix, &SlowTask))
464         Вызывает UE_LOGF(LogAbcImporter, Warning, "Alembic geometry cache import was interrupted")
468       Перебор — for (const FString& FaceSetName : AbcFile->GetUniqueFaceSetNames())
470         Вызывает CreateMaterial(FaceSetName)
473     Иначе
475       Объявляет — uint32 MaterialOffset = 0;
476       Объявляет — TArray<int32> MaterialOffsets;
477       Объявляет — TArray<FAbcPolyMesh*> ImportPolyMeshes;
479       Объявляет — const TArray<FAbcPolyMesh*>& PolyMeshes = AbcFile->GetPolyMeshes();
480       Перебор — for (FAbcPolyMesh* PolyMesh : PolyMeshes)
482         Если (PolyMesh->bShouldImport)
484           Объявляет — FName BaseName = FName(*(PolyMesh->GetName()));
486           Объявляет — FName CodecName = MakeUniqueObjectName(GeometryCache, UGeometryCacheCodecV1::StaticClass(), FName(BaseName.ToString() + FString(TEXT("_Codec"))));
487           Объявляет — UGeometryCacheCodecV1* Codec = NewObject<UGeometryCacheCodecV1>(GeometryCache, CodecName, RF_Public);
488           Вызывает Codec->InitializeEncoder(ImportSettings->GeometryCacheSettings.CompressedPositionPrecision, ImportSettings->GeometryCacheSettings.CompressedTextureCoordinatesNumberOfBits)
490           Объявляет — FName TrackName = MakeUniqueObjectName(GeometryCache, UGeometryCacheTrackStreamable::StaticClass(), BaseName);
491           Объявляет — UGeometryCacheTrackStreamable* Track = NewObject<UGeometryCacheTrackStreamable>(GeometryCache, TrackName, RF_Public);
493           Объявляет — const bool bCalculateMotionVectors = (ImportSettings->GeometryCacheSettings.MotionVectors == EAbcGeometryCacheMotionVectorsImport::CalculateMotionVectorsDuringImport);
494           Вызывает Track->BeginCoding(Codec, ImportSettings->GeometryCacheSettings.bApplyConstantTopologyOptimizations && !bContainsHeterogeneousMeshes, bCalculateMotionVectors, ImportSettings->GeometryCacheSettings.bOptimizeIndexBuffers)
496           Вызывает ImportPolyMeshes.Add(PolyMesh)
497           Вызывает Tracks.Add(Track)
498           Вызывает MaterialOffsets.Add(MaterialOffset)
501           Объявляет — const uint32 NumMaterials = PolyMesh->FaceSetNames.Num();
502           Цикл — for (uint32 MaterialIndex = 0; MaterialIndex < NumMaterials; ++MaterialIndex)
504             Вызывает CreateMaterial(PolyMesh->FaceSetNames[MaterialIndex])
507           Обновляет MaterialOffset операцией += с NumMaterials
511       Объявляет — const int32 NumTracks = Tracks.Num();
512       Объявляет — TFunction<void(int32, FAbcFile*)> Callback = [this, NumTracks, &ImportPolyMeshes, &Tracks, &MaterialOffsets, &SlowTask, &CompletedFrames, &TotalFrames, &AssetName, NumFrames](int32 FrameIndex, const FAbcFile* InAbcFile) { const float FrameRate = static_cast<float>(InAbcFile->GetFramerate()); for (int32 TrackIndex = 0; TrackIndex < NumTracks; ++TrackIndex) { const FAbcPolyMesh* PolyMesh = ImportPolyMeshes[TrackIndex]; if (PolyMesh->bShouldImport) { UGeometryCacheTrackStreamable* Track = Tracks[TrackIndex]; // Generate the mesh data for this sample const bool bVisible = PolyMesh->GetVisibility(FrameIndex); // Convert frame times to frame numbers and back to time to avoid float imprecision const float FrameTime = static_cast<float>(FMath::RoundToInt(PolyMesh->GetTimeForFrameIndex(FrameIndex) * FrameRate) - FMath::RoundToInt(InAbcFile->GetImportTimeOffset() * FrameRate)) / FrameRate; if (bVisible) { const bool bUseVelocitiesAsMotionVectors = ( ImportSettings->GeometryCacheSettings.MotionVectors == EAbcGeometryCacheMotionVectorsImport::ImportAbcVelocitiesAsMotionVectors ); const bool bStoreImportedVertexData = ImportSettings->GeometryCacheSettings.bStoreImportedVertexNumbers; const FAbcMeshSample* Sample = PolyMesh->GetSample(FrameIndex); FGeometryCacheMeshData MeshData; AbcImporterUtilities::GeometryCacheDataForMeshSample(MeshData, Sample, MaterialOffsets[TrackIndex], AbcFile->GetSecondsPerFrame(), bUseVelocitiesAsMotionVectors, bStoreImportedVertexData); Track->AddMeshSample(MeshData, FrameTime, PolyMesh->bConstantTopology); } Track->AddVisibilitySample(bVisible, FrameTime); } } ++CompletedFrames; if (IsInGameThread()) { TotalFrames += int32(CompletedFrames); FString Title = FString::Format(TEXT("Importing frames for {0} ({1}/{2})"), { AssetName, TotalFrames, NumFrames }); SlowTask.EnterProgressFrame(CompletedFrames, FText::FromString(Title)); CompletedFrames = 0.0f; } };
550       Если (!AbcFile->ProcessFrames(Callback, EFrameReadFlags::ApplyMatrix, &SlowTask))
552         Вызывает UE_LOGF(LogAbcImporter, Warning, "Alembic geometry cache import was interrupted")
556     Объявляет — TArray<FMatrix> Mats;
557     Вызывает Mats.Add(FMatrix::Identity)
558     Вызывает Mats.Add(FMatrix::Identity)
560     Перебор — for (UGeometryCacheTrackStreamable* Track : Tracks)
562       Объявляет — TArray<float> MatTimes;
563       Вызывает MatTimes.Add(0.0f)
564       Вызывает MatTimes.Add(AbcFile->GetImportLength() + AbcFile->GetImportTimeOffset())
565       Вызывает Track->SetMatrixSamples(Mats, MatTimes)
568       Если (Track->EndCoding())
570         Вызывает GeometryCache->AddTrack(Track)
576   Объявляет — float MaxDuration = 0.0f;
577   Перебор — for (auto Track : GeometryCache->Tracks)
579     Записывает в MaxDuration значение FMath::Max(MaxDuration, Track->GetDuration())
581   Перебор — for (auto Track : GeometryCache->Tracks)
583     Вызывает Track->SetDuration(MaxDuration)
586   Вызывает GeometryCache->SetFrameStartEnd(ImportSettings->SamplingSettings.FrameStart, ImportSettings->SamplingSettings.FrameEnd)
589   Цикл — for (TObjectIterator<UGeometryCacheComponent> CacheIt; CacheIt; ++CacheIt)
591     Вызывает CacheIt->OnObjectReimported(GeometryCache)
594   Вызывает SetMetaData({GeometryCache})
597 Возвращает GeometryCache
```

<a id="sym-405584"></a>

## FAbcImporter::ImportAsGeometryCache::__anon2edeaf7c0202

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImporter.cpp, строка 376 · function

```
FAbcImporter::ImportAsGeometryCache::__anon2edeaf7c0202(const FString& FaceSetName)
```

Лямбда AST · строки 376–389

```
375 Захват лямбды — [this, GeometryCache, DefaultMaterial, InParent, Flags]
377 Объявляет — FName MaterialName(*FaceSetName);
379 Объявляет — UMaterialInterface* Material = AbcImporterUtilities::RetrieveMaterial(*AbcFile, FaceSetName, InParent, Flags);
380 Вызывает check(Material)
382 Если (Material != DefaultMaterial)
384   Вызывает Material->PostEditChange()
387 Вызывает GeometryCache->Materials.Add(Material)
388 Вызывает GeometryCache->MaterialSlotNames.Add(MaterialName)
```

<a id="sym-405585"></a>

## FAbcImporter::ImportAsGeometryCache::__anon2edeaf7c0302

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImporter.cpp, строка 433 · function

```
FAbcImporter::ImportAsGeometryCache::__anon2edeaf7c0302(int32 FrameIndex, const FAbcFile* InAbcFile)
```

Лямбда AST · строки 433–460

```
432 Захват лямбды — [this, &Tracks, &PolyMeshes, &PreviousNumVertices, &FrameTimes, &SlowTask, &CompletedFrames, &TotalFrames, &AssetName, NumFrames]
434 Объявляет — const bool bUseVelocitiesAsMotionVectors = (ImportSettings->GeometryCacheSettings.MotionVectors == EAbcGeometryCacheMotionVectorsImport::ImportAbcVelocitiesAsMotionVectors);
435 Объявляет — FGeometryCacheMeshData MeshData;
436 Объявляет — bool bConstantTopology = true;
437 Объявляет — const bool bStoreImportedVertexNumbers = ImportSettings->GeometryCacheSettings.bStoreImportedVertexNumbers;
439 Объявляет — int32 FrameTimeIndex = FMath::Max(0, FrameIndex - ImportSettings->SamplingSettings.FrameStart);
440 Вызывает AbcImporterUtilities::MergePolyMeshesToMeshData(FrameIndex, ImportSettings->SamplingSettings.FrameStart, AbcFile->GetSecondsPerFrame(), bUseVelocitiesAsMotionVectors, PolyMeshes, AbcFile->GetLookupMaterialSlot(), FrameTimes[FrameTimeIndex], MeshData, PreviousNumVertices, bConstantTopology, bStoreImportedVertexNumbers)
446 Объявляет — const float FrameRate = InAbcFile->GetFramerate();
449 Объявляет — const float FrameTime = static_cast<float>(FMath::RoundToInt(FrameTimes[FrameTimeIndex] * FrameRate) - FMath::RoundToInt(InAbcFile->GetImportTimeOffset() * FrameRate)) / FrameRate;
450 Вызывает Tracks[0]->AddMeshSample(MeshData, FrameTime, bConstantTopology)
452 Операция — ++CompletedFrames
453 Если (IsInGameThread())
455   Обновляет TotalFrames операцией += с int32(CompletedFrames)
456   Объявляет — FString Title = FString::Format(TEXT("Importing frames for {0} ({1}/{2})"), { AssetName, TotalFrames, NumFrames });
457   Вызывает SlowTask.EnterProgressFrame(CompletedFrames, FText::FromString(Title))
458   Записывает в CompletedFrames значение 0.0f
```

<a id="sym-405586"></a>

## FAbcImporter::ImportAsGeometryCache::__anon2edeaf7c0402

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImporter.cpp, строка 513 · function

```
FAbcImporter::ImportAsGeometryCache::__anon2edeaf7c0402(int32 FrameIndex, const FAbcFile* InAbcFile)
```

Лямбда AST · строки 513–548

```
512 Захват лямбды — [this, NumTracks, &ImportPolyMeshes, &Tracks, &MaterialOffsets, &SlowTask, &CompletedFrames, &TotalFrames, &AssetName, NumFrames]
514 Объявляет — const float FrameRate = static_cast<float>(InAbcFile->GetFramerate());
515 Цикл — for (int32 TrackIndex = 0; TrackIndex < NumTracks; ++TrackIndex)
517   Объявляет — const FAbcPolyMesh* PolyMesh = ImportPolyMeshes[TrackIndex];
518   Если (PolyMesh->bShouldImport)
520     Объявляет — UGeometryCacheTrackStreamable* Track = Tracks[TrackIndex];
523     Объявляет — const bool bVisible = PolyMesh->GetVisibility(FrameIndex);
525     Объявляет — const float FrameTime = static_cast<float>(FMath::RoundToInt(PolyMesh->GetTimeForFrameIndex(FrameIndex) * FrameRate) - FMath::RoundToInt(InAbcFile->GetImportTimeOffset() * FrameRate)) / FrameRate;
526     Если (bVisible)
528       Объявляет — const bool bUseVelocitiesAsMotionVectors = ( ImportSettings->GeometryCacheSettings.MotionVectors == EAbcGeometryCacheMotionVectorsImport::ImportAbcVelocitiesAsMotionVectors );
529       Объявляет — const bool bStoreImportedVertexData = ImportSettings->GeometryCacheSettings.bStoreImportedVertexNumbers;
530       Объявляет — const FAbcMeshSample* Sample = PolyMesh->GetSample(FrameIndex);
531       Объявляет — FGeometryCacheMeshData MeshData;
532       Вызывает AbcImporterUtilities::GeometryCacheDataForMeshSample(MeshData, Sample, MaterialOffsets[TrackIndex], AbcFile->GetSecondsPerFrame(), bUseVelocitiesAsMotionVectors, bStoreImportedVertexData)
533       Вызывает Track->AddMeshSample(MeshData, FrameTime, PolyMesh->bConstantTopology)
536     Вызывает Track->AddVisibilitySample(bVisible, FrameTime)
540 Операция — ++CompletedFrames
541 Если (IsInGameThread())
543   Обновляет TotalFrames операцией += с int32(CompletedFrames)
544   Объявляет — FString Title = FString::Format(TEXT("Importing frames for {0} ({1}/{2})"), { AssetName, TotalFrames, NumFrames });
545   Вызывает SlowTask.EnterProgressFrame(CompletedFrames, FText::FromString(Title))
546   Записывает в CompletedFrames значение 0.0f
```

<a id="sym-405587"></a>

## FAbcImporter::ImportAsSkeletalMesh

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImporter.cpp, строка 600 · function

```
TArray<UObject * > FAbcImporter::ImportAsSkeletalMesh(UObject * InParent,EObjectFlags Flags)
```

AST · строки 600–874

```
603 Объявляет — const bool bRunComparison = false;
604 Объявляет — const bool bCompressionResult = CompressAnimationDataUsingPCA(ImportSettings->CompressionSettings, bRunComparison);
606 Объявляет — TArray<UObject*> GeneratedObjects;
608 Если (!bCompressionResult)
610   Возвращает GeneratedObjects
615 Объявляет — const FString& ObjectName = InParent != GetTransientPackage() ? FPaths::GetBaseFilename(InParent->GetName()) : (FPaths::GetBaseFilename(AbcFile->GetFilePath()) + "_" + FGuid::NewGuid().ToString());
616 Объявляет — const FString SanitizedObjectName = ObjectTools::SanitizeObjectName(ObjectName);
618 Объявляет — USkeletalMesh* ExistingSkeletalMesh = FindObject<USkeletalMesh>(InParent, *SanitizedObjectName);
619 Объявляет — FSkinnedMeshComponentRecreateRenderStateContext* RecreateExistingRenderStateContext = ExistingSkeletalMesh ? new FSkinnedMeshComponentRecreateRenderStateContext(ExistingSkeletalMesh, false) : nullptr;
621 Объявляет — bool bMeshAlreadyExists = false;
622 Объявляет — USkeletalMesh* SkeletalMesh = CreateObjectInstance<USkeletalMesh>(InParent, ObjectName, Flags, bMeshAlreadyExists);
625 Если (SkeletalMesh)
628   Вызывает SkeletalMesh->PreEditChange(nullptr)
631   Объявляет — FSkeletalMeshModel* ImportedModel = SkeletalMesh->GetImportedModel();
632   Вызывает ImportedModel->LODModels.Empty()
633   Вызывает ImportedModel->EmptyOriginalReductionSourceMeshData()
634   Вызывает ImportedModel->LODModels.Add(new FSkeletalMeshLODModel())
635   Вызывает SkeletalMesh->SetNumSourceModels(0)
637   Объявляет — FSkeletalMeshLODInfo& NewLODInfo = SkeletalMesh->AddLODInfo();
638   Записывает в NewLODInfo.ReductionSettings.NumOfTrianglesPercentage значение 1.0f
639   Записывает в NewLODInfo.ReductionSettings.NumOfVertPercentage значение 1.0f
640   Записывает в NewLODInfo.ReductionSettings.MaxDeviationPercentage значение 0.0f
641   Объявляет — FSkeletalMeshLODModel& LODModel = ImportedModel->LODModels[0];
643   Объявляет — const FMeshBoneInfo BoneInfo(FName(TEXT("RootBone"), FNAME_Add), TEXT("RootBone_Export"), INDEX_NONE);
644   Объявляет — const FTransform BoneTransform;
646   Объявляет — FReferenceSkeletonModifier RefSkelModifier(SkeletalMesh->GetRefSkeleton(), SkeletalMesh->GetSkeleton());
647   Если (RefSkelModifier.FindBoneIndex(BoneInfo.Name) == INDEX_NONE)
649     Вызывает RefSkelModifier.Add(BoneInfo, BoneTransform)
655   Вызывает SkeletalMesh->SetImportedBounds(AbcFile->GetArchiveBounds().GetBox())
657   Объявляет — bool bBuildSuccess = false;
658   Объявляет — TArray<int32> MorphTargetVertexRemapping;
659   Объявляет — TArray<int32> UsedVertexIndicesForMorphs;
662   Объявляет — FAbcMeshSample MergedMeshSample;
663   Перебор — for (const FCompressedAbcData& Data : CompressedMeshData)
665     Вызывает AbcImporterUtilities::AppendMeshSample(&MergedMeshSample, Data.AverageSample)
668   Вызывает MergedMeshSample.TangentX.Empty()
669   Вызывает MergedMeshSample.TangentY.Empty()
672   Записывает в LODModel.NumTexCoords значение MergedMeshSample.NumUVSets
673   Вызывает SkeletalMesh->SetHasVertexColors(true)
674   Вызывает SkeletalMesh->SetVertexColorGuid(FGuid::NewGuid())
676   Записывает в bBuildSuccess значение BuildSkeletalMesh(LODModel, SkeletalMesh->GetRefSkeleton(), &MergedMeshSample, AbcFile->GetNumMaterialSlots(), AbcFile->GetLookupMaterialSlot(), MorphTargetVertexRemapping, UsedVertexIndicesForMorphs)
682   Если (!bBuildSuccess)
684     Вызывает SkeletalMesh->MarkAsGarbage()
685     Возвращает GeneratedObjects
689   Объявляет — FString SkeletonName = FString::Printf(TEXT("%s_Skeleton"), *SkeletalMesh->GetName());
690   Объявляет — bool bSkeletonAlreadyExists = false;
691   Объявляет — USkeleton* Skeleton = CreateObjectInstance<USkeleton>(InParent, SkeletonName, Flags, bSkeletonAlreadyExists);
694   Вызывает ensure(Skeleton->MergeAllBonesToBoneTree(SkeletalMesh))
695   Вызывает Skeleton->MarkPackageDirty()
696   Если (SkeletalMesh->GetSkeleton() != Skeleton)
698     Вызывает SkeletalMesh->SetSkeleton(Skeleton)
699     Вызывает SkeletalMesh->MarkPackageDirty()
703   Объявляет — bool bSequenceAlreadyExists = false;
704   Объявляет — UAnimSequence* Sequence = CreateObjectInstance<UAnimSequence>(InParent, FString::Printf(TEXT("%s_Animation"), *SkeletalMesh->GetName()), Flags, bSequenceAlreadyExists);
705   Вызывает Sequence->SetSkeleton(Skeleton)
707   Объявляет — int32 ObjectIndex = 0;
708   Объявляет — uint32 TriangleOffset = 0;
709   Объявляет — uint32 WedgeOffset = 0;
710   Объявляет — uint32 VertexOffset = 0;
712   Объявляет — IAnimationDataController& Controller = Sequence->GetController();
714   Объявляет — const bool bShouldTransact = bSequenceAlreadyExists;
715   Вызывает Controller.OpenBracket(LOCTEXT("ImportAsSkeletalMesh", "Importing Alembic Animation"), bShouldTransact)
716   Вызывает Controller.InitializeModel()
718   Объявляет — IAnimationDataModel::FReimportScope ReimportScope(Sequence->GetDataModel());
720   Объявляет — const FFrameRate FrameRate(FMath::RoundToInt(AbcFile->GetFramerate()), 1);
721   Вызывает Controller.SetFrameRate(FrameRate, bShouldTransact)
722   Объявляет — const FFrameNumber FrameNumber = FrameRate.AsFrameNumber(AbcFile->GetImportLength());
723   Вызывает Controller.SetNumberOfFrames(FrameNumber, bShouldTransact)
725   Записывает в Sequence->ImportFileFramerate значение static_cast<float>(FrameRate.AsDecimal())
726   Записывает в Sequence->ImportResampleFramerate значение static_cast<int32>(FrameRate.AsInterval())
731   Объявляет — FScopedSkeletalMeshPostEditChange ScopedPostEditChange(SkeletalMesh);
733   Перебор — for (FCompressedAbcData& CompressedData : CompressedMeshData)
735     Объявляет — FAbcMeshSample* AverageSample = CompressedData.AverageSample;
737     Если (CompressedData.BaseSamples.Num() > 0)
739       Объявляет — const int32 NumBases = CompressedData.BaseSamples.Num();
740       Объявляет — int32 NumUsedBases = 0;
742       Объявляет — const int32 NumIndices = CompressedData.AverageSample->Indices.Num();
744       Цикл — for (int32 BaseIndex = 0; BaseIndex < NumBases; ++BaseIndex)
746         Объявляет — FAbcMeshSample* BaseSample = CompressedData.BaseSamples[BaseIndex];
749         Объявляет — UMorphTarget* MorphTarget = NewObject<UMorphTarget>(SkeletalMesh, FName(*FString::Printf(TEXT("Base_%i_%i"), BaseIndex, ObjectIndex)));
752         Объявляет — TArray<FMorphTargetDelta> MorphDeltas;
753         Вызывает GenerateMorphTargetVertices(BaseSample, MorphDeltas, AverageSample, WedgeOffset, MorphTargetVertexRemapping, UsedVertexIndicesForMorphs, VertexOffset, WedgeOffset)
755         Объявляет — const bool bCompareNormals = true;
756         Вызывает MorphTarget->PopulateDeltas(MorphDeltas, 0, LODModel.Sections, bCompareNormals)
758         Объявляет — const float PercentageOfVerticesInfluences = ((float)MorphTarget->GetMorphLODModels()[0].Vertices.Num() / (float)NumIndices) * 100.0f;
759         Если (PercentageOfVerticesInfluences > ImportSettings->CompressionSettings.MinimumNumberOfVertexInfluencePercentage)
761           Вызывает SkeletalMesh->RegisterMorphTarget(MorphTarget)
762           Вызывает MorphTarget->MarkPackageDirty()
765           Объявляет — const TArray<float>& CurveValues = CompressedData.CurveValues[BaseIndex];
766           Объявляет — const TArray<float>& TimeValues = CompressedData.TimeValues[BaseIndex];
768           Объявляет — FString CurveName = FString::Printf(TEXT("Base_%i_%i"), BaseIndex, ObjectIndex);
769           Объявляет — FName ConstCurveName = *CurveName;
772           Вызывает SetupMorphTargetCurves(Skeleton, ConstCurveName, Sequence, CurveValues, TimeValues, Controller, bShouldTransact)
774         Иначе
776           Вызывает MorphTarget->MarkAsGarbage()
781     Обновляет WedgeOffset операцией += с CompressedData.AverageSample->Indices.Num()
782     Обновляет VertexOffset операцией += с CompressedData.AverageSample->Vertices.Num()
784     Операция — ++ObjectIndex
789   Если (SamplesOffsets.IsSet() && CompressedMeshData.Num() > 0 && CompressedMeshData[0].CurveValues.Num() > 0)
791     Объявляет — const int32 NumSamples = CompressedMeshData[0].CurveValues[0].Num();
793     Объявляет — FRawAnimSequenceTrack RootBoneTrack;
794     Вызывает RootBoneTrack.PosKeys.Reserve(NumSamples)
795     Вызывает RootBoneTrack.RotKeys.Reserve(NumSamples)
796     Вызывает RootBoneTrack.ScaleKeys.Reserve(NumSamples)
798     Цикл — for (int32 SampleIndex = 0; SampleIndex < NumSamples; ++SampleIndex)
800       Объявляет — const FVector SampleOffset = SamplesOffsets.GetValue()[SampleIndex];
801       Вызывает RootBoneTrack.PosKeys.Add((FVector3f)SampleOffset)
803       Вызывает RootBoneTrack.RotKeys.Add(FQuat4f::Identity)
804       Вызывает RootBoneTrack.ScaleKeys.Add(FVector3f::OneVector)
807     Объявляет — const FReferenceSkeleton& RefSkeleton = SkeletalMesh->GetRefSkeleton();
808     Объявляет — const TArray<FMeshBoneInfo>& BonesInfo = RefSkeleton.GetRawRefBoneInfo();
810     Вызывает Controller.AddBoneCurve(BonesInfo[0].Name, bShouldTransact)
811     Вызывает Controller.SetBoneTrackKeys(BonesInfo[0].Name, RootBoneTrack.PosKeys, RootBoneTrack.RotKeys, RootBoneTrack.ScaleKeys, bShouldTransact)
815   Перебор — for (FSkelMeshSection& Section : LODModel.Sections)
817     Записывает в Section.bRecomputeTangent значение true
820   Вызывает SkeletalMesh->CalculateInvRefMatrices()
823   Объявляет — UMaterial* DefaultMaterial = UMaterial::GetDefaultMaterial(MD_Surface);
824   Вызывает check(DefaultMaterial)
827   Перебор — for (const FString& FaceSetName : AbcFile->GetUniqueFaceSetNames())
829     Объявляет — UMaterialInterface* Material = AbcImporterUtilities::RetrieveMaterial(*AbcFile, FaceSetName, InParent, Flags);
830     Если (Material == nullptr)
832       Записывает в Material значение DefaultMaterial
834     Иначе
834       Если (Material != DefaultMaterial)
836         Вызывает Material->PostEditChange()
839     Объявляет — FName MaterialName(*FaceSetName);
840     Вызывает SkeletalMesh->GetMaterials().Add(FSkeletalMaterial(Material, true, false, MaterialName, MaterialName))
843   Вызывает SkeletalMesh->MarkPackageDirty()
845   Вызывает Controller.NotifyPopulated()
847   Вызывает Controller.CloseBracket(bShouldTransact)
849   Вызывает Sequence->PostEditChange()
850   Вызывает Sequence->SetPreviewMesh(SkeletalMesh)
851   Вызывает Sequence->MarkPackageDirty()
853   Вызывает Skeleton->SetPreviewMesh(SkeletalMesh)
854   Вызывает Skeleton->PostEditChange()
856   Вызывает GeneratedObjects.Add(SkeletalMesh)
857   Вызывает GeneratedObjects.Add(Skeleton)
858   Вызывает GeneratedObjects.Add(Sequence)
860   Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
861   Вызывает AssetEditorSubsystem->CloseAllEditorsForAsset(Skeleton)
862   Вызывает AssetEditorSubsystem->CloseAllEditorsForAsset(SkeletalMesh)
863   Вызывает AssetEditorSubsystem->CloseAllEditorsForAsset(Sequence)
866 Если (RecreateExistingRenderStateContext)
868   Операция — delete RecreateExistingRenderStateContext
871 Вызывает SetMetaData(GeneratedObjects)
873 Возвращает GeneratedObjects
```

<a id="sym-405588"></a>

## FAbcImporter::SetupMorphTargetCurves

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImporter.cpp, строка 876 · function

```
void FAbcImporter::SetupMorphTargetCurves(USkeleton * Skeleton,FName ConstCurveName,UAnimSequence * Sequence,const TArray<float> & CurveValues,const TArray<float> & TimeValues,IAnimationDataController & Controller,bool bShouldTransact)
```

AST · строки 876–908

```
880 Объявляет — const bool bMaterialCurve = false;
881 Объявляет — const bool bMorphTargetCurve = true;
882 Вызывает Skeleton->AccumulateCurveMetaData(ConstCurveName, bMaterialCurve, bMorphTargetCurve)
884 Объявляет — FAnimationCurveIdentifier CurveId(ConstCurveName, ERawCurveTrackTypes::RCT_Float);
885 Вызывает Controller.AddCurve(CurveId, EAnimAssetCurveFlags::AACF_Editable, bShouldTransact)
887 Объявляет — const FFloatCurve* NewCurve = Sequence->GetDataModel()->FindFloatCurve(CurveId);
888 Вызывает ensure(NewCurve)
890 Объявляет — FRichCurve RichCurve;
891 Цикл — for (int32 KeyIndex = 0; KeyIndex < CurveValues.Num(); ++KeyIndex)
893   Объявляет — const float CurveValue = CurveValues[KeyIndex];
894   Объявляет — const float TimeValue = TimeValues[KeyIndex];
896   Объявляет — FKeyHandle NewKeyHandle = RichCurve.AddKey(TimeValue, CurveValue, false);
898   Объявляет — ERichCurveInterpMode NewInterpMode = RCIM_Linear;
899   Объявляет — ERichCurveTangentMode NewTangentMode = RCTM_Auto;
900   Объявляет — ERichCurveTangentWeightMode NewTangentWeightMode = RCTWM_WeightedNone;
902   Вызывает RichCurve.SetKeyInterpMode(NewKeyHandle, NewInterpMode)
903   Вызывает RichCurve.SetKeyTangentMode(NewKeyHandle, NewTangentMode)
904   Вызывает RichCurve.SetKeyTangentWeightMode(NewKeyHandle, NewTangentWeightMode)
907 Вызывает Controller.SetCurveKeys(CurveId, RichCurve.GetConstRefOfKeys(), bShouldTransact)
```

<a id="sym-405589"></a>

## FAbcImporter::SetMetaData

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImporter.cpp, строка 910 · function

```
void FAbcImporter::SetMetaData(const TArray<UObject * > & Objects)
```

AST · строки 910–923

```
912 Объявляет — const TArray<FAbcFile::FMetaData> ArchiveMetaData = AbcFile->GetArchiveMetaData();
913 Перебор — for (UObject* Object : Objects)
915   Если (Object)
917     Перебор — for (const FAbcFile::FMetaData& MetaData : ArchiveMetaData)
919       Вызывает Object->GetPackage()->GetMetaData().SetValue(Object, *MetaData.Key, *MetaData.Value)
```

<a id="sym-405590"></a>

## FAbcImporter::CompressAnimationDataUsingPCA

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImporter.cpp, строка 925 · function

```
const bool FAbcImporter::CompressAnimationDataUsingPCA(const FAbcCompressionSettings & InCompressionSettings,const bool bRunComparison)
```

AST · строки 925–1570

```
927 Объявляет — const TArray<FAbcPolyMesh*>& PolyMeshes = AbcFile->GetPolyMeshes();
930 Объявляет — TArray<FAbcPolyMesh*> PolyMeshesToCompress;
931 Объявляет — TArray<FAbcPolyMesh*> ConstantPolyMeshObjects;
932 Перебор — for (FAbcPolyMesh* PolyMesh : PolyMeshes)
934   Если (PolyMesh->bShouldImport && PolyMesh->bConstantTopology)
936     Если (PolyMesh->IsConstant() && PolyMesh->bConstantTransformation)
938       Вызывает ConstantPolyMeshObjects.Add(PolyMesh)
940     Иначе
940       Если (!PolyMesh->IsConstant() || (InCompressionSettings.bBakeMatrixAnimation && !PolyMesh->bConstantTransformation))
942         Вызывает PolyMeshesToCompress.Add(PolyMesh)
947 Объявляет — const bool bEnableSamplesOffsets = (ConstantPolyMeshObjects.Num() == 0);
949 Объявляет — bool bResult = true;
950 Объявляет — const int32 NumPolyMeshesToCompress = PolyMeshesToCompress.Num();
951 Если (NumPolyMeshesToCompress)
953   Если (InCompressionSettings.bMergeMeshes)
956     Объявляет — TArray<FVector3f> AverageVertexData;
957     Объявляет — TArray<FVector3f> AverageNormalData;
959     Объявляет — float MinTime = FLT_MAX;
960     Объявляет — float MaxTime = -FLT_MAX;
961     Объявляет — int32 NumSamples = 0;
963     Объявляет — TUniquePtr<FScopedSlowTask> SlowTask = MakeUnique<FScopedSlowTask>(static_cast<float>((ImportSettings->SamplingSettings.FrameEnd + 1) - ImportSettings->SamplingSettings.FrameStart + 1), FText::FromString(FString(TEXT("Merging meshes"))));
964     Вызывает SlowTask->MakeDialog(true)
966     Объявляет — TArray<uint32> ObjectVertexOffsets;
967     Объявляет — TArray<uint32> ObjectIndexOffsets;
968     Объявляет — float CompletedFrames = 0.0f;
969     Объявляет — TFunction<void(int32, FAbcFile*)> MergedMeshesFunc = [this, PolyMeshesToCompress, &MinTime, &MaxTime, &NumSamples, &ObjectVertexOffsets, &ObjectIndexOffsets, &AverageVertexData, &AverageNormalData, NumPolyMeshesToCompress, &SlowTask, &CompletedFrames] (int32 FrameIndex, FAbcFile* InFile) { const float FrameRate = static_cast<float>(AbcFile->GetFramerate()); for (int32 MeshIndex = 0; MeshIndex < NumPolyMeshesToCompress; ++MeshIndex) { FAbcPolyMesh* PolyMesh = PolyMeshesToCompress[MeshIndex]; // Convert frame times to frame numbers and back to time to avoid float imprecision const float FrameTime = static_cast<float>(FMath::RoundToInt(PolyMesh->GetTimeForFrameIndex(FrameIndex) * FrameRate) - FMath::RoundToInt(AbcFile->GetImportTimeOffset() * FrameRate)) / FrameRate; MinTime = FMath::Min(MinTime, FrameTime); MaxTime = FMath::Max(MaxTime, FrameTime); if (ObjectVertexOffsets.Num() != NumPolyMeshesToCompress) { ObjectVertexOffsets.Add(AverageVertexData.Num()); ObjectIndexOffsets.Add(AverageNormalData.Num()); AverageVertexData.Append(PolyMesh->GetSample(FrameIndex)->Vertices); AverageNormalData.Append(PolyMesh->GetSample(FrameIndex)->Normals); } else { for (int32 VertexIndex = 0; VertexIndex < PolyMesh->GetSample(FrameIndex)->Vertices.Num(); ++VertexIndex) { AverageVertexData[VertexIndex + ObjectVertexOffsets[MeshIndex]] += PolyMesh->GetSample(FrameIndex)->Vertices[VertexIndex]; } for (int32 Index = 0; Index < PolyMesh->GetSample(FrameIndex)->Indices.Num(); ++Index) { AverageNormalData[Index + ObjectIndexOffsets[MeshIndex]] += PolyMesh->GetSample(FrameIndex)->Normals[Index]; } } } ++NumSamples; ++CompletedFrames; if (IsInGameThread()) { SlowTask->EnterProgressFrame(CompletedFrames); CompletedFrames = 0.0f; } };
1014     Объявляет — EFrameReadFlags Flags = EFrameReadFlags::PositionAndNormalOnly;
1015     Если (ImportSettings->CompressionSettings.bBakeMatrixAnimation)
1017       Обновляет Flags операцией |= с EFrameReadFlags::ApplyMatrix
1022     Вызывает AbcFile->ReadFrame(AbcFile->GetStartFrameIndex(), Flags, 0)
1023     Вызывает MergedMeshesFunc(AbcFile->GetStartFrameIndex(), AbcFile)
1024     Вызывает AbcFile->CleanupFrameData(0)
1026     Объявляет — const int32 NumFrames = AbcFile->GetEndFrameIndex() - AbcFile->GetStartFrameIndex() + 1;
1027     Объявляет — const uint64 NumMatrixElements = uint64(AverageVertexData.Num()) * 3 * NumFrames;
1028     Объявляет — bool bTriggerWarning = false;
1029     Объявляет — int32 NumElementsWarning = 0;
1030     Объявляет — uint64 NumMatrixElementsWarning = 0;
1031     Если (!IntFitsIn<int32>(NumMatrixElements))
1033       Записывает в NumElementsWarning значение AverageVertexData.Num()
1034       Записывает в NumMatrixElementsWarning значение NumMatrixElements
1035       Записывает в bTriggerWarning значение true
1038     Объявляет — const uint64 NumNormalsMatrixElements = uint64(AverageNormalData.Num()) * 3 * NumFrames;
1039     Если (!IntFitsIn<int32>(NumNormalsMatrixElements))
1041       Если (AverageNormalData.Num() > NumElementsWarning || NumNormalsMatrixElements > NumMatrixElementsWarning)
1043         Записывает в NumElementsWarning значение AverageNormalData.Num()
1044         Записывает в NumMatrixElementsWarning значение NumNormalsMatrixElements
1046       Записывает в bTriggerWarning значение true
1049     Если (bTriggerWarning)
1051       Вызывает UE_LOGF(LogAbcImporter, Warning, "Vertex matrix has %llu elements because the mesh has %d vertices and the animation has %d frames. This can cause the import to take a long time and use a lot of memory.", NumMatrixElementsWarning, NumElementsWarning, NumFrames)
1054       Объявляет — const FText Title = LOCTEXT("AbcSkelMeshImportWarningTitle", "Proceed with import?");
1055       Объявляет — const FText Message = LOCTEXT("AbcSkelMeshImportWarningMessage", "Warning: Due to the mesh size and animation length, the import may take a long time and may run out of memory and crash. Do you want to continue?\n" "If not, you may try reducing the animation import range (will use less memory) or use No Compression as the Base Calculation Type (faster, but will use more memory) or import as Geometry Cache.");
1058       Объявляет — const EAppReturnType::Type DialogResponse = FMessageDialog::Open(EAppMsgType::OkCancel, EAppReturnType::Ok, Message, Title);
1059       Если (DialogResponse != EAppReturnType::Ok)
1061         Возвращает false
1065     Вызывает AverageVertexData.Reset()
1066     Вызывает AverageNormalData.Reset()
1067     Вызывает ObjectVertexOffsets.Reset()
1068     Вызывает ObjectIndexOffsets.Reset()
1070     Записывает в MinTime значение FLT_MAX
1071     Записывает в MaxTime значение -FLT_MAX
1072     Записывает в NumSamples значение 0
1075     Если (!AbcFile->ProcessFrames(MergedMeshesFunc, Flags, SlowTask.Get()))
1077       Вызывает UE_LOGF(LogAbcImporter, Warning, "Alembic skeletal mesh import was interrupted")
1078       Возвращает false
1080     Вызывает SlowTask.Reset()
1083     Объявляет — FBox AverageBoundingBox(ForceInit);
1084     Объявляет — const float Multiplier = 1.0f / static_cast<float>(FMath::Max(NumSamples, 1.f));
1085     Перебор — for (FVector3f& Vertex : AverageVertexData)
1087       Обновляет Vertex операцией *= с Multiplier
1088       Обновляет AverageBoundingBox операцией += с (FVector)Vertex
1090     Объявляет — const FVector AverageSampleCenter = AverageBoundingBox.GetCenter();
1092     Перебор — for (FVector3f& Normal : AverageNormalData)
1094       Записывает в Normal значение Normal.GetSafeNormal()
1098     Вызывает CompressedMeshData.AddDefaulted()
1099     Объявляет — FCompressedAbcData& CompressedData = CompressedMeshData.Last();
1101     Объявляет — FAbcMeshSample MergedZeroFrameSample;
1102     Перебор — for (FAbcPolyMesh* PolyMesh : PolyMeshesToCompress)
1104       Вызывает AbcImporterUtilities::AppendMeshSample(&MergedZeroFrameSample, PolyMesh->GetTransformedFirstSample())
1107     Объявляет — const uint32 NumVertices = AverageVertexData.Num();
1108     Объявляет — const uint32 NumMatrixRows = NumVertices * 3;
1109     Объявляет — const uint32 NumIndices = AverageNormalData.Num();
1110     Объявляет — const uint32 NumNormalsMatrixRows = NumIndices * 3;
1112     Объявляет — TArray64<float> OriginalMatrix;
1113     Вызывает OriginalMatrix.AddZeroed(NumMatrixRows * NumSamples)
1115     Объявляет — TArray64<float> OriginalNormalsMatrix;
1116     Вызывает OriginalNormalsMatrix.AddZeroed(NumNormalsMatrixRows * NumSamples)
1118     Если (bEnableSamplesOffsets)
1120       Вызывает SamplesOffsets.Emplace()
1121       Вызывает SamplesOffsets.GetValue().AddZeroed(NumSamples)
1124     Записывает в SlowTask значение MakeUnique<FScopedSlowTask>(static_cast<float>((ImportSettings->SamplingSettings.FrameEnd + 1) - ImportSettings->SamplingSettings.FrameStart), FText::FromString(FString(TEXT("Generating matrices"))))
1125     Вызывает SlowTask->MakeDialog(true)
1127     Записывает в CompletedFrames значение 0.0f
1129     Объявляет — uint32 GenerateMatrixSampleIndex = 0;
1130     Объявляет — TFunction<void(int32, FAbcFile*)> GenerateMatrixFunc = [this, PolyMeshesToCompress, NumPolyMeshesToCompress, &OriginalMatrix, &OriginalNormalsMatrix, &AverageVertexData, &AverageNormalData, &NumSamples, &ObjectVertexOffsets, &ObjectIndexOffsets, &GenerateMatrixSampleIndex, &AverageSampleCenter, &SlowTask, &CompletedFrames] (int32 FrameIndex, FAbcFile* InFile) { FVector SampleOffset = FVector::ZeroVector; if (SamplesOffsets.IsSet()) { FBox BoundingBox(ForceInit); // For each object generate the delta frame data for the PCA compression for (FAbcPolyMesh* PolyMesh : PolyMeshesToCompress) { const TArray<FVector3f>& Vertices = PolyMesh->GetSample(FrameIndex)->Vertices; for ( const FVector3f& Vertex : Vertices ) { BoundingBox += (FVector)Vertex; } } SampleOffset = BoundingBox.GetCenter() - AverageSampleCenter; SamplesOffsets.GetValue()[GenerateMatrixSampleIndex] = SampleOffset; } // For each object generate the delta frame data for the PCA compression for (int32 MeshIndex = 0; MeshIndex < NumPolyMeshesToCompress; ++MeshIndex) { FAbcPolyMesh* PolyMesh = PolyMeshesToCompress[MeshIndex]; const TArray<FVector3f>& Vertices = PolyMesh->GetSample(FrameIndex)->Vertices; const TArray<FVector3f>& Normals = PolyMesh->GetSample(FrameIndex)->Normals; AbcImporterUtilities::GenerateDeltaFrameDataMatrix(Vertices, Normals, AverageVertexData, AverageNormalData, GenerateMatrixSampleIndex, ObjectVertexOffsets[MeshIndex], ObjectIndexOffsets[MeshIndex], SampleOffset, OriginalMatrix, OriginalNormalsMatrix); } ++GenerateMatrixSampleIndex; ++CompletedFrames; if (IsInGameThread()) { SlowTask->EnterProgressFrame(CompletedFrames); CompletedFrames = 0.0f; } };
1176     Если (!AbcFile->ProcessFrames(GenerateMatrixFunc, Flags, SlowTask.Get()))
1178       Вызывает UE_LOGF(LogAbcImporter, Warning, "Alembic skeletal mesh import was interrupted")
1179       Возвращает false
1181     Вызывает SlowTask.Reset()
1184     Объявляет — TArray64<float> OutU, OutV, OutNormalsU;
1185     Объявляет — TArrayView64<float> BasesMatrix;
1186     Объявляет — TArrayView64<float> NormalsBasesMatrix;
1187     Объявляет — uint32 NumUsedSingularValues = NumSamples;
1189     Если (InCompressionSettings.BaseCalculationType != EBaseCalculationType::NoCompression)
1191       Объявляет — const float PercentageOfTotalBases = (InCompressionSettings.BaseCalculationType == EBaseCalculationType::PercentageBased ? InCompressionSettings.PercentageOfTotalBases / 100.0f : 1.0f);
1192       Объявляет — const int32 NumberOfBases = InCompressionSettings.BaseCalculationType == EBaseCalculationType::FixedNumber ? InCompressionSettings.MaxNumberOfBases : 0;
1194       Записывает в NumUsedSingularValues значение PerformSVDCompression(OriginalMatrix, OriginalNormalsMatrix, NumSamples, PercentageOfTotalBases, NumberOfBases, OutU, OutNormalsU, OutV)
1195       Записывает в BasesMatrix значение OutU
1196       Записывает в NormalsBasesMatrix значение OutNormalsU
1198     Иначе
1200       Вызывает OutV.AddDefaulted(NumSamples * NumSamples)
1202       Цикл — for (int32 SampleIndex = 0; SampleIndex < NumSamples; ++SampleIndex)
1204         Цикл — for (int32 CurveIndex = 0; CurveIndex < NumSamples; ++CurveIndex)
1206           Объявляет — float Weight = 0.f;
1208           Если ( SampleIndex == CurveIndex )
1210             Записывает в Weight значение 1.f
1213           Записывает в OutV[SampleIndex + (NumSamples * CurveIndex )] значение Weight
1217       Записывает в BasesMatrix значение OriginalMatrix
1218       Записывает в NormalsBasesMatrix значение OriginalNormalsMatrix
1222     Записывает в CompressedData.AverageSample значение new FAbcMeshSample(MergedZeroFrameSample)
1223     Вызывает FMemory::Memcpy(CompressedData.AverageSample->Vertices.GetData(), AverageVertexData.GetData(), AverageVertexData.GetTypeSize() * NumVertices)
1224     Вызывает FMemory::Memcpy(CompressedData.AverageSample->Normals.GetData(), AverageNormalData.GetData(), AverageNormalData.GetTypeSize() * NumIndices)
1226     Объявляет — const float FrameStep = (MaxTime - MinTime) / (float)(NumSamples - 1);
1227     Вызывает AbcImporterUtilities::GenerateCompressedMeshData(CompressedData, NumUsedSingularValues, NumSamples, BasesMatrix, NormalsBasesMatrix, OutV, FrameStep, FMath::Max(MinTime, 0.0f))
1229     Если (bRunComparison)
1231       Вызывает CompareCompressionResult(OriginalMatrix, NumSamples, NumUsedSingularValues, BasesMatrix, OutV, THRESH_POINTS_ARE_SAME)
1232       Вызывает CompareCompressionResult(OriginalNormalsMatrix, NumSamples, NumUsedSingularValues, NormalsBasesMatrix, OutV, THRESH_NORMALS_ARE_SAME)
1235   Иначе
1237     Объявляет — TArray<float> MinTimes;
1238     Объявляет — TArray<float> MaxTimes;
1239     Объявляет — TArray<TArray<FVector3f>> AverageVertexData;
1240     Объявляет — TArray<TArray<FVector3f>> AverageNormalData;
1242     Вызывает MinTimes.AddZeroed(NumPolyMeshesToCompress)
1243     Вызывает MaxTimes.AddZeroed(NumPolyMeshesToCompress)
1244     Вызывает AverageVertexData.AddDefaulted(NumPolyMeshesToCompress)
1245     Вызывает AverageNormalData.AddDefaulted(NumPolyMeshesToCompress)
1247     Объявляет — TUniquePtr<FScopedSlowTask> SlowTask = MakeUnique<FScopedSlowTask>(static_cast<float>((ImportSettings->SamplingSettings.FrameEnd + 1) - ImportSettings->SamplingSettings.FrameStart + 1), FText::FromString(FString(TEXT("Processing meshes"))));
1248     Вызывает SlowTask->MakeDialog(true)
1250     Объявляет — int32 NumSamples = 0;
1251     Объявляет — float CompletedFrames = 0.0f;
1252     Объявляет — TFunction<void(int32, FAbcFile*)> IndividualMeshesFunc = [this, NumPolyMeshesToCompress, &PolyMeshesToCompress, &MinTimes, &MaxTimes, &NumSamples, &AverageVertexData, &AverageNormalData, &SlowTask, &CompletedFrames] (int32 FrameIndex, FAbcFile* InFile) { const float FrameRate = static_cast<float>(AbcFile->GetFramerate()); // Each individual object creates a compressed data object for (int32 MeshIndex = 0; MeshIndex < NumPolyMeshesToCompress; ++MeshIndex) { FAbcPolyMesh* PolyMesh = PolyMeshesToCompress[MeshIndex]; TArray<FVector3f>& AverageVertices = AverageVertexData[MeshIndex]; TArray<FVector3f>& AverageNormals = AverageNormalData[MeshIndex]; if (AverageVertices.Num() == 0) { MinTimes[MeshIndex] = FLT_MAX; MaxTimes[MeshIndex] = -FLT_MAX; AverageVertices.Append(PolyMesh->GetSample(FrameIndex)->Vertices); AverageNormals.Append(PolyMesh->GetSample(FrameIndex)->Normals); } else { const TArray<FVector3f>& CurrentVertices = PolyMesh->GetSample(FrameIndex)->Vertices; for (int32 VertexIndex = 0; VertexIndex < AverageVertices.Num(); ++VertexIndex) { AverageVertices[VertexIndex] += CurrentVertices[VertexIndex]; } for (int32 Index = 0; Index < PolyMesh->GetSample(FrameIndex)->Indices.Num(); ++Index) { AverageNormals[Index] += PolyMesh->GetSample(FrameIndex)->Normals[Index]; } } const float FrameTime = static_cast<float>(FMath::RoundToInt(PolyMesh->GetTimeForFrameIndex(FrameIndex) * FrameRate) - FMath::RoundToInt(AbcFile->GetImportTimeOffset() * FrameRate)) / FrameRate; MinTimes[MeshIndex] = FMath::Min(MinTimes[MeshIndex], FrameTime); MaxTimes[MeshIndex] = FMath::Max(MaxTimes[MeshIndex], FrameTime); } for (int32 MeshIndex = 0; MeshIndex < NumPolyMeshesToCompress; ++MeshIndex) { TArray<FVector3f>& AverageNormals = AverageNormalData[MeshIndex]; for (FVector3f& AverageNormal : AverageNormals) { AverageNormal = AverageNormal.GetSafeNormal(); } } ++NumSamples; ++CompletedFrames; if (IsInGameThread()) { SlowTask->EnterProgressFrame(CompletedFrames); CompletedFrames = 0.0f; } };
1310     Объявляет — EFrameReadFlags Flags = EFrameReadFlags::PositionAndNormalOnly;
1311     Если (ImportSettings->CompressionSettings.bBakeMatrixAnimation)
1313       Обновляет Flags операцией |= с EFrameReadFlags::ApplyMatrix
1318     Вызывает AbcFile->ReadFrame(AbcFile->GetStartFrameIndex(), Flags, 0)
1319     Вызывает IndividualMeshesFunc(AbcFile->GetStartFrameIndex(), AbcFile)
1320     Вызывает AbcFile->CleanupFrameData(0)
1322     Объявляет — const int32 NumFrames = AbcFile->GetEndFrameIndex() - AbcFile->GetStartFrameIndex() + 1;
1323     Объявляет — bool bTriggerWarning = false;
1324     Объявляет — int32 NumElementsWarning = 0;
1325     Объявляет — uint64 NumMatrixElementsWarning = 0;
1326     Цикл — for (int32 MeshIndex = 0; MeshIndex < NumPolyMeshesToCompress; ++MeshIndex)
1328       Объявляет — const uint64 NumMatrixElements = uint64(AverageVertexData[MeshIndex].Num()) * 3 * NumFrames;
1329       Если (!IntFitsIn<int32>(NumMatrixElements))
1331         Записывает в NumElementsWarning значение AverageVertexData[MeshIndex].Num()
1332         Записывает в NumMatrixElementsWarning значение NumMatrixElements
1333         Записывает в bTriggerWarning значение true
1334         Выходит из ближайшего цикла или switch — break;
1337       Объявляет — const uint64 NumNormalsMatrixElements = uint64(AverageNormalData[MeshIndex].Num()) * 3 * NumFrames;
1338       Если (!IntFitsIn<int32>(NumNormalsMatrixElements))
1340         Записывает в NumElementsWarning значение AverageNormalData[MeshIndex].Num()
1341         Записывает в NumMatrixElementsWarning значение NumNormalsMatrixElements
1342         Записывает в bTriggerWarning значение true
1343         Выходит из ближайшего цикла или switch — break;
1347     Если (bTriggerWarning)
1349       Вызывает UE_LOGF(LogAbcImporter, Warning, "Vertex matrix has %llu elements because the mesh has %d vertices and the animation has %d frames. This can cause the import to take a long time and use a lot of memory.", NumMatrixElementsWarning, NumElementsWarning, NumFrames)
1352       Объявляет — const FText Title = LOCTEXT("AbcSkelMeshImportWarningTitle", "Proceed with import?");
1353       Объявляет — const FText Message = LOCTEXT("AbcSkelMeshImportWarningMessage", "Warning: Due to the mesh size and animation length, the import may take a long time and may run out of memory and crash. Do you want to continue?\n" "If not, you may try reducing the animation import range (will use less memory) or use No Compression as the Base Calculation Type (faster, but will use more memory) or import as Geometry Cache.");
1356       Объявляет — const EAppReturnType::Type DialogResponse = FMessageDialog::Open(EAppMsgType::OkCancel, EAppReturnType::Ok, Message, Title);
1357       Если (DialogResponse != EAppReturnType::Ok)
1359         Возвращает false
1363     Вызывает MinTimes.Reset()
1364     Вызывает MaxTimes.Reset()
1365     Вызывает AverageVertexData.Reset()
1366     Вызывает AverageNormalData.Reset()
1368     Вызывает MinTimes.AddZeroed(NumPolyMeshesToCompress)
1369     Вызывает MaxTimes.AddZeroed(NumPolyMeshesToCompress)
1370     Вызывает AverageVertexData.AddDefaulted(NumPolyMeshesToCompress)
1371     Вызывает AverageNormalData.AddDefaulted(NumPolyMeshesToCompress)
1373     Записывает в NumSamples значение 0
1376     Если (!AbcFile->ProcessFrames(IndividualMeshesFunc, Flags, SlowTask.Get()))
1378       Вызывает UE_LOGF(LogAbcImporter, Warning, "Alembic skeletal mesh import was interrupted")
1379       Возвращает false
1381     Вызывает SlowTask.Reset()
1384     Объявляет — FBox AverageBoundingBox(ForceInit);
1385     Объявляет — const float Multiplier = 1.0f / static_cast<float>(FMath::Max(NumSamples, 1));
1386     Перебор — for (TArray<FVector3f>& VertexData : AverageVertexData)
1388       Перебор — for (FVector3f& Vertex : VertexData)
1390         Обновляет Vertex операцией *= с Multiplier
1391         Обновляет AverageBoundingBox операцией += с (FVector)Vertex
1394     Объявляет — const FVector AverageSampleCenter = AverageBoundingBox.GetCenter();
1396     Объявляет — TArray<TArray64<float>> Matrices;
1397     Объявляет — TArray<TArray64<float>> NormalsMatrices;
1398     Цикл — for (int32 MeshIndex = 0; MeshIndex < NumPolyMeshesToCompress; ++MeshIndex)
1400       Вызывает Matrices.AddDefaulted()
1401       Вызывает Matrices[MeshIndex].AddZeroed(int64(AverageVertexData[MeshIndex].Num()) * 3 * NumSamples)
1403       Вызывает NormalsMatrices.AddDefaulted()
1404       Вызывает NormalsMatrices[MeshIndex].AddZeroed(int64(AverageNormalData[MeshIndex].Num()) * 3 * NumSamples)
1407     Если (bEnableSamplesOffsets)
1409       Вызывает SamplesOffsets.Emplace()
1410       Вызывает SamplesOffsets.GetValue().AddDefaulted(NumSamples)
1413     Если (bEnableSamplesOffsets)
1415       Вызывает SamplesOffsets.Emplace()
1416       Вызывает SamplesOffsets.GetValue().AddDefaulted(NumSamples)
1419     Записывает в SlowTask значение MakeUnique<FScopedSlowTask>(static_cast<float>((ImportSettings->SamplingSettings.FrameEnd + 1) - ImportSettings->SamplingSettings.FrameStart), FText::FromString(FString(TEXT("Generating matrices"))))
1420     Вызывает SlowTask->MakeDialog(true)
1422     Объявляет — uint32 GenerateMatrixSampleIndex = 0;
1423     Записывает в CompletedFrames значение 0.0f
1424     Объявляет — TFunction<void(int32, FAbcFile*)> GenerateMatrixFunc = [this, NumPolyMeshesToCompress, &Matrices, &NormalsMatrices, &GenerateMatrixSampleIndex, &PolyMeshesToCompress, &AverageVertexData, &AverageNormalData, &AverageSampleCenter, &SlowTask, &CompletedFrames] (int32 FrameIndex, FAbcFile* InFile) { // Compute on bounding box for the sample, which will include all the meshes FBox BoundingBox(ForceInit); for (int32 MeshIndex = 0; MeshIndex < NumPolyMeshesToCompress; ++MeshIndex) { FAbcPolyMesh* PolyMesh = PolyMeshesToCompress[MeshIndex]; const uint32 NumMatrixRows = AverageVertexData[MeshIndex].Num() * 3; const TArray<FVector3f>& Vertices = PolyMesh->GetSample(FrameIndex)->Vertices; for ( const FVector3f& Vector : Vertices ) { BoundingBox += (FVector)Vector; } } FVector SampleOffset = FVector::ZeroVector; if (SamplesOffsets.IsSet()) { SampleOffset = BoundingBox.GetCenter() - AverageSampleCenter; SamplesOffsets.GetValue()[GenerateMatrixSampleIndex] = SampleOffset; } // For each object generate the delta frame data for the PCA compression for (int32 MeshIndex = 0; MeshIndex < NumPolyMeshesToCompress; ++MeshIndex) { FAbcPolyMesh* PolyMesh = PolyMeshesToCompress[MeshIndex]; const uint32 NumMatrixRows = AverageVertexData[MeshIndex].Num() * 3; const TArray<FVector3f>& CurrentVertices = PolyMesh->GetSample(FrameIndex)->Vertices; const TArray<FVector3f>& CurrentNormals = PolyMesh->GetSample(FrameIndex)->Normals; const int32 AverageVertexOffset = 0; const int32 AverageIndexOffset = 0; AbcImporterUtilities::GenerateDeltaFrameDataMatrix(CurrentVertices, CurrentNormals, AverageVertexData[MeshIndex], AverageNormalData[MeshIndex], GenerateMatrixSampleIndex, AverageVertexOffset, AverageIndexOffset, SampleOffset, Matrices[MeshIndex], NormalsMatrices[MeshIndex]); } ++GenerateMatrixSampleIndex; ++CompletedFrames; if (IsInGameThread()) { SlowTask->EnterProgressFrame(CompletedFrames); CompletedFrames = 0.0f; } };
1476     Если (!AbcFile->ProcessFrames(GenerateMatrixFunc, Flags, SlowTask.Get()))
1478       Вызывает UE_LOGF(LogAbcImporter, Warning, "Alembic skeletal mesh import was interrupted")
1479       Возвращает false
1481     Вызывает SlowTask.Reset()
1483     Цикл — for (int32 MeshIndex = 0; MeshIndex < NumPolyMeshesToCompress; ++MeshIndex)
1486       Объявляет — TArray64<float> OutU, OutV, OutNormalsU;
1487       Объявляет — TArrayView64<float> BasesMatrix;
1488       Объявляет — TArrayView64<float> NormalsBasesMatrix;
1490       Объявляет — const int32 NumVertices = AverageVertexData[MeshIndex].Num();
1491       Объявляет — const int32 NumIndices = AverageNormalData[MeshIndex].Num();
1492       Объявляет — const int32 NumMatrixRows = NumVertices * 3;
1493       Объявляет — uint32 NumUsedSingularValues = NumSamples;
1496       Вызывает CompressedMeshData.AddDefaulted()
1497       Объявляет — FCompressedAbcData& CompressedData = CompressedMeshData.Last();
1498       Записывает в CompressedData.AverageSample значение new FAbcMeshSample(*PolyMeshesToCompress[MeshIndex]->GetTransformedFirstSample())
1499       Вызывает FMemory::Memcpy(CompressedData.AverageSample->Vertices.GetData(), AverageVertexData[MeshIndex].GetData(), AverageVertexData[MeshIndex].GetTypeSize() * NumVertices)
1500       Вызывает FMemory::Memcpy(CompressedData.AverageSample->Normals.GetData(), AverageNormalData[MeshIndex].GetData(), AverageNormalData[MeshIndex].GetTypeSize() * NumIndices)
1502       Если ( InCompressionSettings.BaseCalculationType != EBaseCalculationType::NoCompression )
1504         Объявляет — const float PercentageBases = InCompressionSettings.BaseCalculationType == EBaseCalculationType::PercentageBased ? InCompressionSettings.PercentageOfTotalBases / 100.0f : 1.0f;
1505         Объявляет — const int32 NumBases = InCompressionSettings.BaseCalculationType == EBaseCalculationType::FixedNumber ? InCompressionSettings.MaxNumberOfBases : 0;
1507         Записывает в NumUsedSingularValues значение PerformSVDCompression(Matrices[MeshIndex], NormalsMatrices[MeshIndex], NumSamples, PercentageBases, NumBases, OutU, OutNormalsU, OutV)
1508         Записывает в BasesMatrix значение OutU
1509         Записывает в NormalsBasesMatrix значение OutNormalsU
1511       Иначе
1513         Вызывает OutV.AddDefaulted(NumSamples * NumSamples)
1515         Цикл — for (int32 SampleIndex = 0; SampleIndex < NumSamples; ++SampleIndex)
1517           Цикл — for (int32 CurveIndex = 0; CurveIndex < NumSamples; ++CurveIndex)
1519             Объявляет — float Weight = 0.f;
1521             Если ( SampleIndex == CurveIndex )
1523               Записывает в Weight значение 1.f
1526             Записывает в OutV[SampleIndex + (NumSamples * CurveIndex )] значение Weight
1530         Записывает в BasesMatrix значение Matrices[MeshIndex]
1531         Записывает в NormalsBasesMatrix значение NormalsMatrices[MeshIndex]
1534       Объявляет — const float FrameStep = (MaxTimes[MeshIndex] - MinTimes[MeshIndex]) / (float)(NumSamples - 1);
1535       Вызывает AbcImporterUtilities::GenerateCompressedMeshData(CompressedData, NumUsedSingularValues, NumSamples, BasesMatrix, NormalsBasesMatrix, OutV, FrameStep, FMath::Max(MinTimes[MeshIndex], 0.0f))
1537       Если (bRunComparison)
1539         Вызывает CompareCompressionResult(Matrices[MeshIndex], NumSamples, NumUsedSingularValues, BasesMatrix, OutV, THRESH_POINTS_ARE_SAME)
1540         Вызывает CompareCompressionResult(NormalsMatrices[MeshIndex], NumSamples, NumUsedSingularValues, NormalsBasesMatrix, OutV, THRESH_NORMALS_ARE_SAME)
1545 Иначе
1547   Записывает в bResult значение ConstantPolyMeshObjects.Num() > 0
1548   Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(bResult ? EMessageSeverity::Warning : EMessageSeverity::Error, LOCTEXT("NoMeshesToProcess", "Unable to compress animation data, no meshes (with constant topology) found with Vertex Animation and baked Matrix Animation is turned off."));
1549   Вызывает FAbcImportLogger::AddImportMessage(Message)
1553 Перебор — for (const FAbcPolyMesh* ConstantPolyMesh : ConstantPolyMeshObjects)
1556   Вызывает CompressedMeshData.AddDefaulted()
1557   Объявляет — FCompressedAbcData& CompressedData = CompressedMeshData.Last();
1559   Если (ImportSettings->CompressionSettings.bBakeMatrixAnimation)
1561     Записывает в CompressedData.AverageSample значение new FAbcMeshSample(*ConstantPolyMesh->GetTransformedFirstSample())
1563   Иначе
1565     Записывает в CompressedData.AverageSample значение new FAbcMeshSample(*ConstantPolyMesh->GetFirstSample())
1569 Возвращает bResult
```

<a id="sym-405591"></a>

## FAbcImporter::CompressAnimationDataUsingPCA::__anon2edeaf7c0502

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImporter.cpp, строка 972 · function

```
FAbcImporter::CompressAnimationDataUsingPCA::__anon2edeaf7c0502(int32 FrameIndex, FAbcFile* InFile)
```

Лямбда AST · строки 972–1012

```
970 Захват лямбды — [this, PolyMeshesToCompress, &MinTime, &MaxTime, &NumSamples, &ObjectVertexOffsets, &ObjectIndexOffsets, &AverageVertexData, &AverageNormalData, NumPolyMeshesToCompress, &SlowTask, &CompletedFrames]
973 Объявляет — const float FrameRate = static_cast<float>(AbcFile->GetFramerate());
974 Цикл — for (int32 MeshIndex = 0; MeshIndex < NumPolyMeshesToCompress; ++MeshIndex)
976   Объявляет — FAbcPolyMesh* PolyMesh = PolyMeshesToCompress[MeshIndex];
979   Объявляет — const float FrameTime = static_cast<float>(FMath::RoundToInt(PolyMesh->GetTimeForFrameIndex(FrameIndex) * FrameRate) - FMath::RoundToInt(AbcFile->GetImportTimeOffset() * FrameRate)) / FrameRate;
980   Записывает в MinTime значение FMath::Min(MinTime, FrameTime)
981   Записывает в MaxTime значение FMath::Max(MaxTime, FrameTime)
983   Если (ObjectVertexOffsets.Num() != NumPolyMeshesToCompress)
985     Вызывает ObjectVertexOffsets.Add(AverageVertexData.Num())
986     Вызывает ObjectIndexOffsets.Add(AverageNormalData.Num())
987     Вызывает AverageVertexData.Append(PolyMesh->GetSample(FrameIndex)->Vertices)
988     Вызывает AverageNormalData.Append(PolyMesh->GetSample(FrameIndex)->Normals)
990   Иначе
992     Цикл — for (int32 VertexIndex = 0; VertexIndex < PolyMesh->GetSample(FrameIndex)->Vertices.Num(); ++VertexIndex)
994       Обновляет AverageVertexData[VertexIndex + ObjectVertexOffsets[MeshIndex]] операцией += с PolyMesh->GetSample(FrameIndex)->Vertices[VertexIndex]
997     Цикл — for (int32 Index = 0; Index < PolyMesh->GetSample(FrameIndex)->Indices.Num(); ++Index)
999       Обновляет AverageNormalData[Index + ObjectIndexOffsets[MeshIndex]] операцией += с PolyMesh->GetSample(FrameIndex)->Normals[Index]
1004 Операция — ++NumSamples
1005 Операция — ++CompletedFrames
1007 Если (IsInGameThread())
1009   Вызывает SlowTask->EnterProgressFrame(CompletedFrames)
1010   Записывает в CompletedFrames значение 0.0f
```

<a id="sym-405592"></a>

## FAbcImporter::CompressAnimationDataUsingPCA::__anon2edeaf7c0602

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImporter.cpp, строка 1134 · function

```
FAbcImporter::CompressAnimationDataUsingPCA::__anon2edeaf7c0602(int32 FrameIndex, FAbcFile* InFile)
```

Лямбда AST · строки 1134–1174

```
1131 Захват лямбды — [this, PolyMeshesToCompress, NumPolyMeshesToCompress, &OriginalMatrix, &OriginalNormalsMatrix, &AverageVertexData, &AverageNormalData, &NumSamples, &ObjectVertexOffsets, &ObjectIndexOffsets, &GenerateMatrixSampleIndex, &AverageSampleCenter, &SlowTask, &CompletedFrames]
1135 Объявляет — FVector SampleOffset = FVector::ZeroVector;
1136 Если (SamplesOffsets.IsSet())
1138   Объявляет — FBox BoundingBox(ForceInit);
1141   Перебор — for (FAbcPolyMesh* PolyMesh : PolyMeshesToCompress)
1143     Объявляет — const TArray<FVector3f>& Vertices = PolyMesh->GetSample(FrameIndex)->Vertices;
1145     Перебор — for ( const FVector3f& Vertex : Vertices )
1147       Обновляет BoundingBox операцией += с (FVector)Vertex
1151   Записывает в SampleOffset значение BoundingBox.GetCenter() - AverageSampleCenter
1152   Записывает в SamplesOffsets.GetValue()[GenerateMatrixSampleIndex] значение SampleOffset
1156 Цикл — for (int32 MeshIndex = 0; MeshIndex < NumPolyMeshesToCompress; ++MeshIndex)
1158   Объявляет — FAbcPolyMesh* PolyMesh = PolyMeshesToCompress[MeshIndex];
1159   Объявляет — const TArray<FVector3f>& Vertices = PolyMesh->GetSample(FrameIndex)->Vertices;
1160   Объявляет — const TArray<FVector3f>& Normals = PolyMesh->GetSample(FrameIndex)->Normals;
1162   Вызывает AbcImporterUtilities::GenerateDeltaFrameDataMatrix(Vertices, Normals, AverageVertexData, AverageNormalData, GenerateMatrixSampleIndex, ObjectVertexOffsets[MeshIndex], ObjectIndexOffsets[MeshIndex], SampleOffset, OriginalMatrix, OriginalNormalsMatrix)
1166 Операция — ++GenerateMatrixSampleIndex
1167 Операция — ++CompletedFrames
1169 Если (IsInGameThread())
1171   Вызывает SlowTask->EnterProgressFrame(CompletedFrames)
1172   Записывает в CompletedFrames значение 0.0f
```

<a id="sym-405593"></a>

## FAbcImporter::CompressAnimationDataUsingPCA::__anon2edeaf7c0702

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImporter.cpp, строка 1255 · function

```
FAbcImporter::CompressAnimationDataUsingPCA::__anon2edeaf7c0702(int32 FrameIndex, FAbcFile* InFile)
```

Лямбда AST · строки 1255–1308

```
1253 Захват лямбды — [this, NumPolyMeshesToCompress, &PolyMeshesToCompress, &MinTimes, &MaxTimes, &NumSamples, &AverageVertexData, &AverageNormalData, &SlowTask, &CompletedFrames]
1256 Объявляет — const float FrameRate = static_cast<float>(AbcFile->GetFramerate());
1258 Цикл — for (int32 MeshIndex = 0; MeshIndex < NumPolyMeshesToCompress; ++MeshIndex)
1260   Объявляет — FAbcPolyMesh* PolyMesh = PolyMeshesToCompress[MeshIndex];
1261   Объявляет — TArray<FVector3f>& AverageVertices = AverageVertexData[MeshIndex];
1262   Объявляет — TArray<FVector3f>& AverageNormals = AverageNormalData[MeshIndex];
1264   Если (AverageVertices.Num() == 0)
1266     Записывает в MinTimes[MeshIndex] значение FLT_MAX
1267     Записывает в MaxTimes[MeshIndex] значение -FLT_MAX
1268     Вызывает AverageVertices.Append(PolyMesh->GetSample(FrameIndex)->Vertices)
1269     Вызывает AverageNormals.Append(PolyMesh->GetSample(FrameIndex)->Normals)
1271   Иначе
1273     Объявляет — const TArray<FVector3f>& CurrentVertices = PolyMesh->GetSample(FrameIndex)->Vertices;
1274     Цикл — for (int32 VertexIndex = 0; VertexIndex < AverageVertices.Num(); ++VertexIndex)
1276       Обновляет AverageVertices[VertexIndex] операцией += с CurrentVertices[VertexIndex]
1279     Цикл — for (int32 Index = 0; Index < PolyMesh->GetSample(FrameIndex)->Indices.Num(); ++Index)
1281       Обновляет AverageNormals[Index] операцией += с PolyMesh->GetSample(FrameIndex)->Normals[Index]
1285   Объявляет — const float FrameTime = static_cast<float>(FMath::RoundToInt(PolyMesh->GetTimeForFrameIndex(FrameIndex) * FrameRate) - FMath::RoundToInt(AbcFile->GetImportTimeOffset() * FrameRate)) / FrameRate;
1286   Записывает в MinTimes[MeshIndex] значение FMath::Min(MinTimes[MeshIndex], FrameTime)
1287   Записывает в MaxTimes[MeshIndex] значение FMath::Max(MaxTimes[MeshIndex], FrameTime)
1290 Цикл — for (int32 MeshIndex = 0; MeshIndex < NumPolyMeshesToCompress; ++MeshIndex)
1292   Объявляет — TArray<FVector3f>& AverageNormals = AverageNormalData[MeshIndex];
1294   Перебор — for (FVector3f& AverageNormal : AverageNormals)
1296     Записывает в AverageNormal значение AverageNormal.GetSafeNormal()
1300 Операция — ++NumSamples
1301 Операция — ++CompletedFrames
1303 Если (IsInGameThread())
1305   Вызывает SlowTask->EnterProgressFrame(CompletedFrames)
1306   Записывает в CompletedFrames значение 0.0f
```

<a id="sym-405594"></a>

## FAbcImporter::CompressAnimationDataUsingPCA::__anon2edeaf7c0802

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImporter.cpp, строка 1427 · function

```
FAbcImporter::CompressAnimationDataUsingPCA::__anon2edeaf7c0802(int32 FrameIndex, FAbcFile* InFile)
```

Лямбда AST · строки 1427–1474

```
1425 Захват лямбды — [this, NumPolyMeshesToCompress, &Matrices, &NormalsMatrices, &GenerateMatrixSampleIndex, &PolyMeshesToCompress, &AverageVertexData, &AverageNormalData, &AverageSampleCenter, &SlowTask, &CompletedFrames]
1429 Объявляет — FBox BoundingBox(ForceInit);
1431 Цикл — for (int32 MeshIndex = 0; MeshIndex < NumPolyMeshesToCompress; ++MeshIndex)
1433   Объявляет — FAbcPolyMesh* PolyMesh = PolyMeshesToCompress[MeshIndex];
1434   Объявляет — const uint32 NumMatrixRows = AverageVertexData[MeshIndex].Num() * 3;
1436   Объявляет — const TArray<FVector3f>& Vertices = PolyMesh->GetSample(FrameIndex)->Vertices;
1438   Перебор — for ( const FVector3f& Vector : Vertices )
1440     Обновляет BoundingBox операцией += с (FVector)Vector
1444 Объявляет — FVector SampleOffset = FVector::ZeroVector;
1445 Если (SamplesOffsets.IsSet())
1447   Записывает в SampleOffset значение BoundingBox.GetCenter() - AverageSampleCenter
1448   Записывает в SamplesOffsets.GetValue()[GenerateMatrixSampleIndex] значение SampleOffset
1452 Цикл — for (int32 MeshIndex = 0; MeshIndex < NumPolyMeshesToCompress; ++MeshIndex)
1454   Объявляет — FAbcPolyMesh* PolyMesh = PolyMeshesToCompress[MeshIndex];
1455   Объявляет — const uint32 NumMatrixRows = AverageVertexData[MeshIndex].Num() * 3;
1456   Объявляет — const TArray<FVector3f>& CurrentVertices = PolyMesh->GetSample(FrameIndex)->Vertices;
1457   Объявляет — const TArray<FVector3f>& CurrentNormals = PolyMesh->GetSample(FrameIndex)->Normals;
1459   Объявляет — const int32 AverageVertexOffset = 0;
1460   Объявляет — const int32 AverageIndexOffset = 0;
1462   Вызывает AbcImporterUtilities::GenerateDeltaFrameDataMatrix(CurrentVertices, CurrentNormals, AverageVertexData[MeshIndex], AverageNormalData[MeshIndex], GenerateMatrixSampleIndex, AverageVertexOffset, AverageIndexOffset, SampleOffset, Matrices[MeshIndex], NormalsMatrices[MeshIndex])
1466 Операция — ++GenerateMatrixSampleIndex
1467 Операция — ++CompletedFrames
1469 Если (IsInGameThread())
1471   Вызывает SlowTask->EnterProgressFrame(CompletedFrames)
1472   Записывает в CompletedFrames значение 0.0f
```

<a id="sym-405595"></a>

## FAbcImporter::CompareCompressionResult

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImporter.cpp, строка 1572 · function

```
void FAbcImporter::CompareCompressionResult(const TArray64<float> & OriginalMatrix,const uint32 NumSamples,const uint32 NumUsedSingularValues,const TArrayView64<float> & OutU,const TArray64<float> & OutV,const float Tolerance)
```

AST · строки 1572–1602

```
1574 Если (NumSamples == 0)
1576   Завершает вызов без значения
1579 Объявляет — const uint32 NumRows = IntCastChecked<uint32>(OriginalMatrix.Num() / NumSamples);
1581 Объявляет — TArray64<float> ComparisonMatrix;
1582 Вызывает ComparisonMatrix.AddZeroed(OriginalMatrix.Num())
1583 Цикл — for (uint32 SampleIndex = 0; SampleIndex < NumSamples; ++SampleIndex)
1585   Объявляет — const int64 SampleOffset = (int64(SampleIndex) * NumRows);
1586   Объявляет — const int64 CurveOffset = (int64(SampleIndex) * NumUsedSingularValues);
1587   Цикл — for (uint32 BaseIndex = 0; BaseIndex < NumUsedSingularValues; ++BaseIndex)
1589     Объявляет — const int64 BaseOffset = (int64(BaseIndex) * NumRows);
1590     Цикл — for (uint32 RowIndex = 0; RowIndex < NumRows; ++RowIndex)
1592       Обновляет ComparisonMatrix[RowIndex + SampleOffset] операцией += с OutU[RowIndex + BaseOffset] * OutV[BaseIndex + CurveOffset]
1598 Цикл — for (int64 i = 0; i < ComparisonMatrix.Num(); ++i)
1600   Вызывает ensureMsgf(FMath::IsNearlyEqual(OriginalMatrix[i], ComparisonMatrix[i], Tolerance), TEXT("Difference of %2.10f found"), FMath::Abs(OriginalMatrix[i] - ComparisonMatrix[i]))
```

<a id="sym-405596"></a>

## FAbcImporter::PerformSVDCompression

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImporter.cpp, строка 1604 · function

```
const int32 FAbcImporter::PerformSVDCompression(const TArray64<float> & OriginalMatrix,const TArray64<float> & OriginalNormalsMatrix,const uint32 NumSamples,const float InPercentage,const int32 InFixedNumValue,TArray64<float> & OutU,TArray64<float> & OutNormalsU,TArray64<float> & OutV)
```

AST · строки 1604–1660

```
1607 Объявляет — FScopedSlowTask SlowTask(4.0f, FText::FromString(FString(TEXT("Decomposing animation"))));
1608 Вызывает SlowTask.MakeDialog()
1610 Объявляет — const int32 NumRows = IntCastChecked<int32>(OriginalMatrix.Num() / NumSamples);
1612 Объявляет — TArray64<float> OutS;
1613 Вызывает EigenHelpers::PerformSVD(OriginalMatrix, NumRows, NumSamples, OutU, OutV, OutS)
1614 Вызывает SlowTask.EnterProgressFrame(1.0f)
1617 Объявляет — const float PercentageBasesUsed = InPercentage;
1618 Объявляет — const int32 NumNonZeroSingularValues = IntCastChecked<int32>(OutS.Num());
1619 Объявляет — const int32 NumUsedSingularValues = (InFixedNumValue != 0) ? FMath::Min(InFixedNumValue, NumNonZeroSingularValues) : (int32)((float)NumNonZeroSingularValues * PercentageBasesUsed);
1622 Вызывает ParallelFor(NumUsedSingularValues, [&](int64 ValueIndex) { const float Multiplier = OutS[ValueIndex]; const int64 ValueOffset = ValueIndex * NumRows; for (int32 RowIndex = 0; RowIndex < NumRows; ++RowIndex) { OutU[ValueOffset + RowIndex] *= Multiplier; } })
1639 Объявляет — const int32 NormalsNumRows = IntCastChecked<int32>(OriginalNormalsMatrix.Num() / NumSamples);
1641 Объявляет — Eigen::MatrixXf NormalsMatrix;
1642 Вызывает EigenHelpers::ConvertArrayToEigenMatrix(OriginalNormalsMatrix, NormalsNumRows, NumSamples, NormalsMatrix)
1643 Вызывает SlowTask.EnterProgressFrame(1.0f)
1645 Объявляет — const int32 OutVNumRows = IntCastChecked<uint32>(OutV.Num() / NumSamples);
1647 Объявляет — Eigen::MatrixXf VMatrix;
1648 Вызывает EigenHelpers::ConvertArrayToEigenMatrix(OutV, OutVNumRows, NumSamples, VMatrix)
1649 Вызывает SlowTask.EnterProgressFrame(1.0f)
1651 Объявляет — Eigen::MatrixXf NormalsUMatrix = NormalsMatrix * VMatrix.transpose();
1653 Объявляет — uint32 OutNumColumns, OutNumRows;
1654 Вызывает EigenHelpers::ConvertEigenMatrixToArray(NormalsUMatrix, OutNormalsU, OutNumColumns, OutNumRows)
1655 Вызывает SlowTask.EnterProgressFrame(1.0f)
1657 Вызывает UE_LOGF(LogAbcImporter, Log, "Decomposed animation and reconstructed with %i number of bases (full %lli, percentage %f, calculated %i)", NumUsedSingularValues, OutS.Num(), PercentageBasesUsed * 100.0f, NumUsedSingularValues)
1659 Возвращает NumUsedSingularValues
```

<a id="sym-405597"></a>

## FAbcImporter::PerformSVDCompression::__anon2edeaf7c0902

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImporter.cpp, строка 1623 · function

```
FAbcImporter::PerformSVDCompression::__anon2edeaf7c0902(int64 ValueIndex)
```

Лямбда AST · строки 1623–1631

```
1622 Захват лямбды — [&]
1624 Объявляет — const float Multiplier = OutS[ValueIndex];
1625 Объявляет — const int64 ValueOffset = ValueIndex * NumRows;
1627 Цикл — for (int32 RowIndex = 0; RowIndex < NumRows; ++RowIndex)
1629   Обновляет OutU[ValueOffset + RowIndex] операцией *= с Multiplier
```

<a id="sym-405598"></a>

## FAbcImporter::ReimportAsStaticMesh

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImporter.cpp, строка 1662 · function

```
const TArray<UStaticMesh * > FAbcImporter::ReimportAsStaticMesh(UStaticMesh * Mesh)
```

AST · строки 1662–1668

```
1664 Объявляет — const FString StaticMeshName = Mesh->GetName();
1665 Объявляет — const TArray<UStaticMesh*> StaticMeshes = ImportAsStaticMesh(Mesh->GetOuter(), RF_Public | RF_Standalone);
1667 Возвращает StaticMeshes
```

<a id="sym-405599"></a>

## FAbcImporter::ReimportAsGeometryCache

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImporter.cpp, строка 1670 · function

```
UGeometryCache * FAbcImporter::ReimportAsGeometryCache(UGeometryCache * GeometryCache)
```

AST · строки 1670–1674

```
1672 Объявляет — UGeometryCache* ReimportedCache = ImportAsGeometryCache(GeometryCache->GetOuter(), RF_Public | RF_Standalone);
1673 Возвращает ReimportedCache
```

<a id="sym-405600"></a>

## FAbcImporter::ReimportAsSkeletalMesh

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImporter.cpp, строка 1676 · function

```
TArray<UObject * > FAbcImporter::ReimportAsSkeletalMesh(USkeletalMesh * SkeletalMesh)
```

AST · строки 1676–1680

```
1678 Объявляет — TArray<UObject*> ReimportedObjects = ImportAsSkeletalMesh(SkeletalMesh->GetOuter(), RF_Public | RF_Standalone);
1679 Возвращает ReimportedObjects
```

<a id="sym-405601"></a>

## FAbcImporter::GetPolyMeshes

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImporter.cpp, строка 1682 · function

```
const TArray<FAbcPolyMesh * > & FAbcImporter::GetPolyMeshes() const
```

Возвращает результат AbcFile->GetPolyMeshes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1682–1685

```
1684 Возвращает AbcFile->GetPolyMeshes()
```

<a id="sym-405602"></a>

## FAbcImporter::GetStartFrameIndex

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImporter.cpp, строка 1687 · function

```
const uint32 FAbcImporter::GetStartFrameIndex() const
```

AST · строки 1687–1690

```
1689 Возвращает (AbcFile != nullptr) ? AbcFile->GetMinFrameIndex() : 0
```

<a id="sym-405603"></a>

## FAbcImporter::GetEndFrameIndex

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImporter.cpp, строка 1692 · function

```
const uint32 FAbcImporter::GetEndFrameIndex() const
```

AST · строки 1692–1695

```
1694 Возвращает (AbcFile != nullptr) ? FMath::Max(AbcFile->GetMaxFrameIndex() - 1, 1) : 1
```

<a id="sym-405604"></a>

## FAbcImporter::GetNumMeshTracks

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImporter.cpp, строка 1697 · function

```
const uint32 FAbcImporter::GetNumMeshTracks() const
```

AST · строки 1697–1700

```
1699 Возвращает (AbcFile != nullptr) ? AbcFile->GetNumPolyMeshes() : 0
```

<a id="sym-405605"></a>

## FAbcImporter::GenerateMeshDescriptionFromSample

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImporter.cpp, строка 1702 · function

```
void FAbcImporter::GenerateMeshDescriptionFromSample(const TArray<FString> & UniqueFaceSetNames,const TArray<int32> & LookupMaterialSlot,const FAbcMeshSample * Sample,FMeshDescription * MeshDescription)
```

AST · строки 1702–1797

```
1704 Если (MeshDescription == nullptr)
1706   Завершает вызов без значения
1709 Объявляет — FStaticMeshAttributes Attributes(*MeshDescription);
1711 Объявляет — TVertexAttributesRef<FVector3f> VertexPositions = Attributes.GetVertexPositions();
1712 Объявляет — TEdgeAttributesRef<bool> EdgeHardnesses = Attributes.GetEdgeHardnesses();
1713 Объявляет — TPolygonGroupAttributesRef<FName> PolygonGroupImportedMaterialSlotNames = Attributes.GetPolygonGroupMaterialSlotNames();
1714 Объявляет — TVertexInstanceAttributesRef<FVector3f> VertexInstanceNormals = Attributes.GetVertexInstanceNormals();
1715 Объявляет — TVertexInstanceAttributesRef<FVector3f> VertexInstanceTangents = Attributes.GetVertexInstanceTangents();
1716 Объявляет — TVertexInstanceAttributesRef<float> VertexInstanceBinormalSigns = Attributes.GetVertexInstanceBinormalSigns();
1717 Объявляет — TVertexInstanceAttributesRef<FVector4f> VertexInstanceColors = Attributes.GetVertexInstanceColors();
1718 Объявляет — TVertexInstanceAttributesRef<FVector2f> VertexInstanceUVs = Attributes.GetVertexInstanceUVs();
1721 Вызывает VertexInstanceUVs.SetNumChannels(Sample->NumUVSets)
1723 Перебор — for (const FString& FaceSetName: UniqueFaceSetNames)
1725   Объявляет — const FPolygonGroupID PolygonGroupID = MeshDescription->CreatePolygonGroup();
1726   Записывает в PolygonGroupImportedMaterialSlotNames[PolygonGroupID] значение FName(*FaceSetName)
1730 Цикл — for (int32 VertexIndex = 0; VertexIndex < Sample->Vertices.Num(); ++VertexIndex)
1732   Объявляет — FVector3f Position = Sample->Vertices[VertexIndex];
1734   Объявляет — FVertexID VertexID = MeshDescription->CreateVertex();
1735   Записывает в VertexPositions[VertexID] значение FVector3f(Position)
1738 Объявляет — uint32 VertexIndices[3];
1739 Объявляет — uint32 TriangleCount = Sample->Indices.Num() / 3;
1740 Цикл — for (uint32 TriangleIndex = 0; TriangleIndex < TriangleCount; ++TriangleIndex)
1742   Объявляет — const uint32 IndiceIndex0 = TriangleIndex * 3;
1743   Записывает в VertexIndices[0] значение Sample->Indices[IndiceIndex0]
1744   Записывает в VertexIndices[1] значение Sample->Indices[IndiceIndex0 + 1]
1745   Записывает в VertexIndices[2] значение Sample->Indices[IndiceIndex0 + 2]
1748   Если (VertexIndices[0] == VertexIndices[1] || VertexIndices[1] == VertexIndices[2] || VertexIndices[0] == VertexIndices[2])
1750     Переходит к следующей итерации — continue;
1753   Объявляет — TArray<FVertexInstanceID> CornerVertexInstanceIDs;
1754   Вызывает CornerVertexInstanceIDs.SetNum(3)
1755   Объявляет — FVertexID CornerVertexIDs[3];
1756   Цикл — for (int32 Corner = 0; Corner < 3; ++Corner)
1758     Объявляет — uint32 IndiceIndex = IndiceIndex0 + Corner;
1759     Объявляет — uint32 VertexIndex = VertexIndices[Corner];
1760     Объявляет — const FVertexID VertexID(VertexIndex);
1761     Объявляет — const FVertexInstanceID VertexInstanceID = MeshDescription->CreateVertexInstance(VertexID);
1764     Объявляет — FVector3f TangentX = Sample->TangentX[IndiceIndex];
1765     Объявляет — FVector3f TangentY = Sample->TangentY[IndiceIndex];
1766     Объявляет — FVector3f TangentZ = Sample->Normals[IndiceIndex];
1768     Записывает в VertexInstanceTangents[VertexInstanceID] значение TangentX
1769     Записывает в VertexInstanceNormals[VertexInstanceID] значение TangentZ
1770     Записывает в VertexInstanceBinormalSigns[VertexInstanceID] значение GetBasisDeterminantSign((FVector)TangentX.GetSafeNormal(), (FVector)TangentY.GetSafeNormal(), (FVector)TangentZ.GetSafeNormal())
1772     Если (Sample->Colors.Num())
1774       Записывает в VertexInstanceColors[VertexInstanceID] значение FVector4f(Sample->Colors[IndiceIndex])
1776     Иначе
1778       Записывает в VertexInstanceColors[VertexInstanceID] значение FVector4f(FLinearColor::White)
1781     Цикл — for (uint32 UVIndex = 0; UVIndex < Sample->NumUVSets; ++UVIndex)
1783       Вызывает VertexInstanceUVs.Set(VertexInstanceID, UVIndex, Sample->UVs[UVIndex][IndiceIndex])
1785     Записывает в CornerVertexInstanceIDs[Corner] значение VertexInstanceID
1786     Записывает в CornerVertexIDs[Corner] значение VertexID
1789   Объявляет — int32 MaterialSlotID = LookupMaterialSlot[Sample->MaterialIndices[TriangleIndex]];
1790   Объявляет — const FPolygonGroupID PolygonGroupID(MaterialSlotID);
1793   Вызывает MeshDescription->CreatePolygon(PolygonGroupID, CornerVertexInstanceIDs)
1796 Вызывает FStaticMeshOperations::ConvertSmoothGroupToHardEdges(Sample->SmoothingGroupIndices, *MeshDescription)
```

<a id="sym-405606"></a>

## FAbcImporter::BuildSkeletalMesh

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImporter.cpp, строка 1799 · function

```
bool FAbcImporter::BuildSkeletalMesh(FSkeletalMeshLODModel & LODModel,const FReferenceSkeleton & RefSkeleton,FAbcMeshSample * Sample,int32 NumMaterialSlots,const TArray<int32> LookupMaterialSlot,TArray<int32> & OutMorphTargetVertexRemapping,TArray<int32> & OutUsedVertexIndicesForMorphs)
```

AST · строки 1799–1986

```
1804 Объявляет — IMeshUtilities& MeshUtilities = FModuleManager::Get().LoadModuleChecked<IMeshUtilities>("MeshUtilities");
1806 Объявляет — const bool bComputeNormals = (Sample->Normals.Num() == 0);
1807 Объявляет — const bool bComputeTangents = (Sample->TangentX.Num() == 0) || (Sample->TangentY.Num() == 0);
1810 Если (bComputeNormals || bComputeTangents)
1812   Объявляет — uint32 TangentOptions = 0;
1813   Вызывает MeshUtilities.CalculateTangents(Sample->Vertices, Sample->Indices, Sample->UVs[0], Sample->SmoothingGroupIndices, TangentOptions, Sample->TangentX, Sample->TangentY, Sample->Normals)
1817 Объявляет — const uint32 NumFaces = Sample->Indices.Num() / 3;
1818 Объявляет — TArray<SkeletalMeshImportData::FMeshFace> Faces;
1819 Вызывает Faces.AddZeroed(NumFaces)
1821 Объявляет — TArray<FMeshSection> MeshSections;
1822 Вызывает MeshSections.AddDefaulted(NumMaterialSlots)
1825 Цикл — for (uint32 FaceIndex = 0; FaceIndex < NumFaces; ++FaceIndex)
1827   Объявляет — const uint32 FaceOffset = FaceIndex * 3;
1828   Объявляет — const int32 MaterialIndex = LookupMaterialSlot[Sample->MaterialIndices[FaceIndex]];
1830   Вызывает check(MeshSections.IsValidIndex(MaterialIndex))
1832   Объявляет — FMeshSection& Section = MeshSections[MaterialIndex];
1833   Записывает в Section.MaterialIndex значение MaterialIndex
1834   Записывает в Section.NumUVSets значение Sample->NumUVSets
1836   Цикл — for (uint32 VertexIndex = 0; VertexIndex < 3; ++VertexIndex)
1838     Записывает в LODModel.MaxImportVertex значение FMath::Max<int32>(LODModel.MaxImportVertex, Sample->Indices[FaceOffset + VertexIndex])
1840     Вызывает Section.OriginalIndices.Add(FaceOffset + VertexIndex)
1841     Вызывает Section.Indices.Add(Sample->Indices[FaceOffset + VertexIndex])
1842     Вызывает Section.TangentX.Add((FVector)Sample->TangentX[FaceOffset + VertexIndex])
1843     Вызывает Section.TangentY.Add((FVector)Sample->TangentY[FaceOffset + VertexIndex])
1844     Вызывает Section.TangentZ.Add((FVector)Sample->Normals[FaceOffset + VertexIndex])
1846     Цикл — for (uint32 UVIndex = 0; UVIndex < Sample->NumUVSets; ++UVIndex)
1848       Вызывает Section.UVs[UVIndex].Add(FVector2D(Sample->UVs[UVIndex][FaceOffset + VertexIndex]))
1851     Вызывает Section.Colors.Add(Sample->Colors[FaceOffset + VertexIndex].ToFColor(false))
1854   Операция — ++Section.NumFaces
1858 Вызывает MeshSections.Sort([](const FMeshSection& A, const FMeshSection& B) { return A.MaterialIndex < B.MaterialIndex; })
1861 Вызывает LODModel.Sections.Empty(MeshSections.Num())
1862 Записывает в LODModel.NumVertices значение 0
1863 Вызывает LODModel.IndexBuffer.Empty()
1865 Объявляет — TArray<uint32>& RawPointIndices = LODModel.GetRawPointIndices();
1866 Вызывает RawPointIndices.Reset()
1868 Объявляет — TArray< TArray<uint32> > VertexIndexRemap;
1869 Вызывает VertexIndexRemap.Empty(MeshSections.Num())
1872 Цикл — for (int32 SectionIndex = 0; SectionIndex < MeshSections.Num(); ++SectionIndex)
1874   Объявляет — const FMeshSection& SourceSection = MeshSections[SectionIndex];
1875   Объявляет — FSkelMeshSection& TargetSection = *new(LODModel.Sections) FSkelMeshSection();
1876   Записывает в TargetSection.MaterialIndex значение (uint16)SourceSection.MaterialIndex
1877   Записывает в TargetSection.NumTriangles значение SourceSection.NumFaces
1878   Записывает в TargetSection.BaseVertexIndex значение LODModel.NumVertices
1881   Объявляет — TArray<uint32>& ChunkVertexIndexRemap = *new(VertexIndexRemap)TArray<uint32>();
1882   Вызывает ChunkVertexIndexRemap.AddUninitialized(SourceSection.NumFaces * 3)
1884   Объявляет — TMultiMap<uint32, uint32> FinalVertices;
1885   Объявляет — TArray<uint32> DuplicateVertexIndices;
1888   Объявляет — FSoftSkinVertex NewVertex;
1890   Объявляет — uint32 VertexOffset = 0;
1892   Цикл — for (uint32 FaceIndex = 0; FaceIndex < SourceSection.NumFaces; ++FaceIndex)
1894     Объявляет — const uint32 FaceOffset = FaceIndex * 3;
1896     Цикл — for (uint32 VertexIndex = 0; VertexIndex < 3; ++VertexIndex)
1898       Объявляет — const uint32 Index = SourceSection.Indices[FaceOffset + VertexIndex];
1900       Вызывает DuplicateVertexIndices.Reset()
1901       Вызывает FinalVertices.MultiFind(Index, DuplicateVertexIndices)
1904       Записывает в NewVertex.Position значение Sample->Vertices[Index]
1905       Записывает в NewVertex.TangentX значение (FVector3f)SourceSection.TangentX[FaceOffset + VertexIndex]
1906       Записывает в NewVertex.TangentY значение (FVector3f)SourceSection.TangentY[FaceOffset + VertexIndex]
1907       Записывает в NewVertex.TangentZ значение (FVector3f)SourceSection.TangentZ[FaceOffset + VertexIndex]
1908       Цикл — for (uint32 UVIndex = 0; UVIndex < SourceSection.NumUVSets; ++UVIndex)
1910         Записывает в NewVertex.UVs[UVIndex] значение FVector2f(SourceSection.UVs[UVIndex][FaceOffset + VertexIndex])
1913       Записывает в NewVertex.Color значение SourceSection.Colors[FaceOffset + VertexIndex]
1916       Вызывает FMemory::Memzero(NewVertex.InfluenceBones)
1917       Вызывает FMemory::Memzero(NewVertex.InfluenceWeights)
1918       Записывает в NewVertex.InfluenceWeights[0] значение UE::AnimationCore::MaxRawBoneWeight
1920       Объявляет — int32 FinalVertexIndex = INDEX_NONE;
1921       Если (DuplicateVertexIndices.Num())
1923         Перебор — for (const uint32 DuplicateVertexIndex : DuplicateVertexIndices)
1925           Если (AbcImporterUtilities::AreVerticesEqual(TargetSection.SoftVertices[DuplicateVertexIndex], NewVertex))
1928             Записывает в FinalVertexIndex значение DuplicateVertexIndex
1929             Выходит из ближайшего цикла или switch — break;
1934       Если (FinalVertexIndex == INDEX_NONE)
1936         Записывает в FinalVertexIndex значение TargetSection.SoftVertices.Add(NewVertex)
1937         Ветка препроцессора — #if PRINT_UNIQUE_VERTICES
1938           Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Vert - P(%.2f, %.2f,%.2f) N(%.2f, %.2f,%.2f) TX(%.2f, %.2f,%.2f) TY(%.2f, %.2f,%.2f) UV(%.2f, %.2f)\n"), NewVertex.Position.X, NewVertex.Position.Y, NewVertex.Position.Z, SourceSection.TangentX[FaceOffset + VertexIndex].X, SourceSection.TangentZ[FaceOffset + VertexIndex].X, SourceSection.TangentZ[FaceOffset + VertexIndex].Y, SourceSection.TangentZ[FaceOffset + VertexIndex].Z, SourceSection.TangentX[FaceOffset + VertexIndex].Y, SourceSection.TangentX[FaceOffset + VertexIndex].Z, SourceSection.TangentY[FaceOffset + VertexIndex].X, SourceSection.TangentY[FaceOffset + VertexIndex].Y, SourceSection.TangentY[FaceOffset + VertexIndex].Z, NewVertex.UVs[0].X, NewVertex.UVs[0].Y)
1942         Вызывает FinalVertices.Add(Index, FinalVertexIndex)
1943         Вызывает OutUsedVertexIndicesForMorphs.Add(Index)
1944         Вызывает OutMorphTargetVertexRemapping.Add(SourceSection.OriginalIndices[FaceOffset + VertexIndex])
1947       Вызывает RawPointIndices.Add(FinalVertexIndex)
1948       Записывает в ChunkVertexIndexRemap[VertexOffset] значение TargetSection.BaseVertexIndex + FinalVertexIndex
1949       Операция — ++VertexOffset
1953   Обновляет LODModel.NumVertices операцией += с TargetSection.SoftVertices.Num()
1954   Записывает в TargetSection.NumVertices значение TargetSection.SoftVertices.Num()
1957   Вызывает TargetSection.BoneMap.Add(0)
1959   Вызывает TargetSection.CalcMaxBoneInfluences()
1960   Вызывает TargetSection.CalcUse16BitBoneIndex()
1964 Вызывает LODModel.ActiveBoneIndices.Add(0)
1967 Цикл — for (int32 SectionIndex = 0; SectionIndex < LODModel.Sections.Num(); SectionIndex++)
1969   Объявляет — FSkelMeshSection& Section = LODModel.Sections[SectionIndex];
1971   Объявляет — const TArray<uint32>& SectionIndices = MeshSections[SectionIndex].Indices;
1972   Записывает в Section.BaseIndex значение LODModel.IndexBuffer.Num()
1973   Объявляет — const int32 NumIndices = SectionIndices.Num();
1974   Объявляет — const TArray<uint32>& SectionVertexIndexRemap = VertexIndexRemap[SectionIndex];
1975   Цикл — for (int32 Index = 0; Index < NumIndices; Index++)
1977     Объявляет — uint32 VertexIndex = SectionVertexIndexRemap[Index];
1978     Вызывает LODModel.IndexBuffer.Add(VertexIndex)
1983 Вызывает USkeletalMesh::CalculateRequiredBones(LODModel, RefSkeleton, nullptr)
1985 Возвращает true
```

<a id="sym-405607"></a>

## FAbcImporter::BuildSkeletalMesh::__anon2edeaf7c0a02

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImporter.cpp, строка 1858 · function

```
FAbcImporter::BuildSkeletalMesh::__anon2edeaf7c0a02(const FMeshSection& A, const FMeshSection& B)
```

Лямбда AST · строки 1858–1858

```
1858 Захват лямбды — []
1858 Возвращает A.MaterialIndex < B.MaterialIndex
```

<a id="sym-405608"></a>

## FAbcImporter::GenerateMorphTargetVertices

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImporter.cpp, строка 1988 · function

```
void FAbcImporter::GenerateMorphTargetVertices(FAbcMeshSample * BaseSample,TArray<FMorphTargetDelta> & MorphDeltas,FAbcMeshSample * AverageSample,uint32 WedgeOffset,const TArray<int32> & RemapIndices,const TArray<int32> & UsedVertexIndicesForMorphs,const uint32 VertexOffset,const uint32 IndexOffset)
```

AST · строки 1988–2008

```
1990 Объявляет — FMorphTargetDelta MorphVertex;
1991 Объявляет — const uint32 NumberOfUsedVertices = UsedVertexIndicesForMorphs.Num();
1992 Цикл — for (uint32 VertIndex = 0; VertIndex < NumberOfUsedVertices; ++VertIndex)
1994   Объявляет — const int32 UsedVertexIndex = UsedVertexIndicesForMorphs[VertIndex] - VertexOffset;
1995   Объявляет — const uint32 UsedNormalIndex = RemapIndices[VertIndex] - IndexOffset;
1997   Если (UsedVertexIndex >= 0 && UsedVertexIndex < BaseSample->Vertices.Num())
2000     Записывает в MorphVertex.PositionDelta значение BaseSample->Vertices[UsedVertexIndex] - AverageSample->Vertices[UsedVertexIndex]
2002     Записывает в MorphVertex.TangentZDelta значение BaseSample->Normals[UsedNormalIndex] - AverageSample->Normals[UsedNormalIndex]
2004     Записывает в MorphVertex.SourceIdx значение VertIndex
2005     Вызывает MorphDeltas.Add(MorphVertex)
```

<a id="sym-405609"></a>

## FCompressedAbcData::~FCompressedAbcData

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcImporter.cpp, строка 2010 · function

```
FCompressedAbcData::~FCompressedAbcData()
```

AST · строки 2010–2017

```
2012 Операция — delete AverageSample
2013 Перебор — for (FAbcMeshSample* Sample : BaseSamples)
2015   Операция — delete Sample
```

<a id="sym-405610"></a>

## IAbcObject::IAbcObject

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcObject.cpp, строка 5 · function

```
IAbcObject::IAbcObject(const Alembic::Abc::IObject & InObject,const FAbcFile * InFile,IAbcObject * InParent)
```

AST · строки 5–16

```
5 Инициализирует — : Parent(InParent), File(InFile), Object(InObject), bConstant(false), MinTime(TNumericLimits<float>::Max()) , MaxTime(TNumericLimits<float>::Min()), StartFrameIndex(0), NumSamples(0)
8 Записывает в Name значение FString(Object.getName().c_str())
10 Цикл — for (int32 Index = 0; Index < MaxNumberOfResidentSamples; ++Index)
12   Записывает в FrameTimes[Index] значение 0.f
13   Записывает в ResidentSampleIndices[Index] значение INDEX_NONE
14   Записывает в InUseSamples[Index] значение false
```

<a id="sym-405611"></a>

## IAbcObject::GetTimeForFrameIndex

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcObject.cpp, строка 18 · function

```
float IAbcObject::GetTimeForFrameIndex(const int32 FrameIndex) const
```

AST · строки 18–29

```
20 Цикл — for (int32 Index = 0; Index < MaxNumberOfResidentSamples; ++Index)
22   Если (ResidentSampleIndices[Index] == FrameIndex)
24     Возвращает FrameTimes[Index]
28 Возвращает 0.0f
```

<a id="sym-405612"></a>

## FAbcPolyMesh::FAbcPolyMesh

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcPolyMesh.cpp, строка 16 · function

```
FAbcPolyMesh::FAbcPolyMesh(const Alembic::AbcGeom::IPolyMesh & InPolyMesh,const FAbcFile * InFile,IAbcObject * InParent)
```

AST · строки 16–43

```
17 Инициализирует — : IAbcObject(InPolyMesh, InFile, InParent), SelfBounds(EForceInit::ForceInitToZero), ChildBounds(EForceInit::ForceInitToZero), bShouldImport(true), PolyMesh(InPolyMesh), Schema(InPolyMesh.getSchema()), FirstSample(nullptr), TransformedFirstSample(nullptr), SampleReadFlags(ReadAllFlags), bReturnFirstSample(false), bReturnTransformedFirstSample(false), bFirstFrameVisibility(true)
22 Записывает в NumSamples значение Schema.getNumSamples()
23 Записывает в bConstant значение Schema.isConstant()
24 Записывает в bConstantTopology значение (Schema.getTopologyVariance() != Alembic::AbcGeom::kHeterogeneousTopology) || bConstant
25 Записывает в bConstantVisibility значение AbcImporterUtilities::IsObjectVisibilityConstant(InPolyMesh)
26 Записывает в SelfBounds значение AbcImporterUtilities::ExtractBounds(Schema.getSelfBoundsProperty())
27 Записывает в ChildBounds значение AbcImporterUtilities::ExtractBounds(Schema.getChildBoundsProperty())
30 Вызывает AbcImporterUtilities::GetMinAndMaxTime(Schema, MinTime, MaxTime)
31 Вызывает AbcImporterUtilities::GetStartTimeAndFrame(Schema, MinTime, StartFrameIndex)
34 Вызывает AbcImporterUtilities::RetrieveFaceSetNames(*const_cast<Alembic::AbcGeom::IPolyMeshSchema*>(&Schema), FaceSetNames)
36 Записывает в bConstantTransformation значение Parent ? Parent->HasConstantTransform() : true
38 Цикл — for (int32 Index = 0; Index < MaxNumberOfResidentSamples; ++Index)
40   Записывает в ResidentSamples[Index] значение new FAbcMeshSample()
41   Записывает в ResidentVisibilitySamples[Index] значение true
```

<a id="sym-405613"></a>

## FAbcPolyMesh::ReadFirstFrame

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcPolyMesh.cpp, строка 45 · function

```
bool FAbcPolyMesh::ReadFirstFrame(const float InTime,const int32 FrameIndex)
```

AST · строки 45–111

```
47 Вызывает checkf(FirstSample == nullptr, TEXT("Reading First Frame Twice"))
50 Объявляет — const bool bReadVelocities = File->GetImportSettings()->ImportType == EAlembicImportType::GeometryCache && File->GetImportSettings()->GeometryCacheSettings.MotionVectors == EAbcGeometryCacheMotionVectorsImport::ImportAbcVelocitiesAsMotionVectors;
53 Если (!bReadVelocities)
55   Вызывает EnumRemoveFlags(SampleReadFlags, ESampleReadFlags::Velocities)
58 Объявляет — const float Time = InTime < MinTime ? MinTime : (InTime > MinTime ? MinTime : InTime);
59 Объявляет — Alembic::Abc::ISampleSelector SampleSelector = AbcImporterUtilities::GenerateAlembicSampleSelector<double>(Time);
60 Объявляет — const bool bFirstFrame = true;
61 Записывает в FirstSample значение AbcImporterUtilities::GenerateAbcMeshSampleForFrame(Schema, SampleSelector, SampleReadFlags, bFirstFrame)
62 Записывает в bFirstFrameVisibility значение AbcImporterUtilities::IsObjectVisible(PolyMesh, SampleSelector)
63 Записывает в SampleReadFlags значение AbcImporterUtilities::GenerateAbcMeshSampleReadFlags(Schema)
65 Если (!bReadVelocities)
67   Вызывает EnumRemoveFlags(SampleReadFlags, ESampleReadFlags::Velocities)
70 Если (FirstSample)
72   Если (FirstSample->Normals.Num() == 0)
75     Обновляет SampleReadFlags операцией |= с ESampleReadFlags::Normals
78   Вызывает CalculateNormalsForSample(FirstSample)
81   Вызывает AbcImporterUtilities::ComputeTangents(FirstSample, File->GetImportSettings()->NormalGenerationSettings.bIgnoreDegenerateTriangles, *File->GetMeshUtilities())
83   Объявляет — const bool bApplyTransformation = (File->GetImportSettings()->ImportType == EAlembicImportType::StaticMesh && File->GetImportSettings()->StaticMeshSettings.bPropagateMatrixTransformations) || (File->GetImportSettings()->ImportType == EAlembicImportType::Skeletal && File->GetImportSettings()->CompressionSettings.bBakeMatrixAnimation) || File->GetImportSettings()->ImportType == EAlembicImportType::GeometryCache;
86   Записывает в TransformedFirstSample значение new FAbcMeshSample(*FirstSample)
87   Объявляет — FMatrix HierarchyTransform = GetMatrix(FrameIndex);
88   Вызывает AbcImporterUtilities::ApplyConversion(HierarchyTransform, File->GetImportSettings()->ConversionSettings)
89   Вызывает AbcImporterUtilities::PropogateMatrixTransformationToSample(TransformedFirstSample, HierarchyTransform)
90   Вызывает AbcImporterUtilities::ApplyConversion(TransformedFirstSample, File->GetImportSettings()->ConversionSettings, true)
92   Если (bConstant && bConstantTransformation && !bApplyTransformation)
94     Записывает в bReturnFirstSample значение true
96   Иначе
96     Если (bConstant && bConstantTransformation)
98       Записывает в bReturnTransformedFirstSample значение true
100     Иначе
103       Цикл — for (int32 Index = 0; Index < MaxNumberOfResidentSamples; ++Index)
105         Вызывает ResidentSamples[Index]->Copy(FirstSample, SampleReadFlags)
110 Возвращает FirstSample != nullptr
```

<a id="sym-405614"></a>

## FAbcPolyMesh::CalculateNormalsForSample

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcPolyMesh.cpp, строка 113 · function

```
void FAbcPolyMesh::CalculateNormalsForSample(FAbcMeshSample * Sample)
```

AST · строки 113–163

```
126 Объявляет — const bool bRecomputeNormals = File->GetImportSettings()->NormalGenerationSettings.bRecomputeNormals;
127 Если (File->GetImportSettings()->NormalGenerationSettings.bForceOneSmoothingGroupPerObject && bRecomputeNormals)
129   Вызывает AbcImporterUtilities::CalculateSmoothNormals(Sample)
130   Вызывает Sample->SmoothingGroupIndices.AddZeroed(Sample->Indices.Num() / 3)
131   Записывает в Sample->NumSmoothingGroups значение 1
133 Иначе
135   Объявляет — const bool bNormalsAvailable = Sample->Normals.Num() != 0;
138   Если (bRecomputeNormals)
140     Вызывает AbcImporterUtilities::CalculateNormals(Sample)
143   Иначе
143     Если (!bNormalsAvailable)
145       Вызывает AbcImporterUtilities::CalculateSmoothNormals(Sample)
146       Вызывает Sample->SmoothingGroupIndices.AddZeroed(Sample->Indices.Num() / 3)
147       Записывает в Sample->NumSmoothingGroups значение 1
151   Если (bNormalsAvailable || bRecomputeNormals)
154     Вызывает AbcImporterUtilities::GenerateSmoothingGroupsIndices(Sample, File->GetImportSettings()->NormalGenerationSettings.HardEdgeAngleThreshold)
158   Если (bRecomputeNormals)
160     Вызывает AbcImporterUtilities::CalculateNormalsWithSmoothingGroups(Sample, Sample->SmoothingGroupIndices, Sample->NumSmoothingGroups)
```

<a id="sym-405615"></a>

## FAbcPolyMesh::SetFrameAndTime

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcPolyMesh.cpp, строка 165 · function

```
void FAbcPolyMesh::SetFrameAndTime(const float InTime,const int32 FrameIndex,const EFrameReadFlags InFlags,const int32 TargetIndex)
```

AST · строки 165–251

```
167 Если (!bShouldImport)
169   Завершает вызов без значения
173 Объявляет — Alembic::Abc::ISampleSelector SampleSelector = AbcImporterUtilities::GenerateAlembicSampleSelector<double>(InTime);
176 Если (TargetIndex != INDEX_NONE)
178   Записывает в InUseSamples[TargetIndex] значение true
179   Записывает в ResidentSampleIndices[TargetIndex] значение FrameIndex
180   Объявляет — FAbcMeshSample* WriteSample = ResidentSamples[TargetIndex];
181   Вызывает checkf(WriteSample != nullptr, TEXT("Samples not initialized"))
182   Записывает в FrameTimes[TargetIndex] значение InTime
184   Если (!bConstant)
186     Объявляет — const bool bRecomputeNormals = File->GetImportSettings()->NormalGenerationSettings.bRecomputeNormals;
187     Объявляет — const ESampleReadFlags SampleReadFlagsOverride = EnumHasAnyFlags(InFlags, EFrameReadFlags::PositionAndNormalOnly) ? ESampleReadFlags::Positions | ESampleReadFlags::Normals : SampleReadFlags;
188     Вызывает WriteSample->Copy(FirstSample, SampleReadFlagsOverride)
189     Объявляет — const bool bValidSample = AbcImporterUtilities::GenerateAbcMeshSampleDataForFrame(Schema, SampleSelector, WriteSample, SampleReadFlagsOverride, InTime == MinTime);
190     Если (!bValidSample)
192       Завершает вызов без значения
195     Объявляет — const bool bMatchingIndices = FirstSample != nullptr && FirstSample->Indices.Num() == WriteSample->Indices.Num();
197     Если (WriteSample->Normals.Num() == 0 || bRecomputeNormals)
200       Если (bMatchingIndices)
202         Вызывает AbcImporterUtilities::CalculateNormalsWithSampleData(WriteSample, FirstSample)
204       Иначе
206         Вызывает CalculateNormalsForSample(WriteSample)
209     Иначе
212       Если (!File->GetImportSettings()->NormalGenerationSettings.bForceOneSmoothingGroupPerObject)
214         Вызывает AbcImporterUtilities::GenerateSmoothingGroupsIndices(WriteSample, File->GetImportSettings()->NormalGenerationSettings.HardEdgeAngleThreshold)
216       Иначе
218         Объявляет — const int32 NumFaces = WriteSample->Indices.Num() / 3;
219         Вызывает WriteSample->SmoothingGroupIndices.Empty(NumFaces)
220         Вызывает WriteSample->SmoothingGroupIndices.AddZeroed(NumFaces)
221         Записывает в WriteSample->NumSmoothingGroups значение 1
226     Если (File->GetImportSettings()->ImportType != EAlembicImportType::GeometryCache || !File->GetImportSettings()->NormalGenerationSettings.bSkipComputingTangents)
229       Вызывает AbcImporterUtilities::ComputeTangents(WriteSample, File->GetImportSettings()->NormalGenerationSettings.bIgnoreDegenerateTriangles, *File->GetMeshUtilities())
232   Иначе
232     Если (bConstant && !bConstantTransformation)
235       Вызывает WriteSample->Copy(FirstSample, ESampleReadFlags::Default)
238   Если (EnumHasAnyFlags(InFlags, EFrameReadFlags::ApplyMatrix))
240     Объявляет — FMatrix HierarchyTransform = GetMatrix(FrameIndex);
241     Вызывает AbcImporterUtilities::ApplyConversion(HierarchyTransform, File->GetImportSettings()->ConversionSettings)
242     Вызывает AbcImporterUtilities::PropogateMatrixTransformationToSample(WriteSample, HierarchyTransform)
243     Вызывает AbcImporterUtilities::ApplyConversion(WriteSample, File->GetImportSettings()->ConversionSettings, true)
246   Если (!bConstantVisibility)
248     Записывает в ResidentVisibilitySamples[TargetIndex] значение AbcImporterUtilities::IsObjectVisible(PolyMesh, SampleSelector)
```

<a id="sym-405616"></a>

## FAbcPolyMesh::GetMatrix

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcPolyMesh.cpp, строка 253 · function

```
FMatrix FAbcPolyMesh::GetMatrix(const int32 FrameIndex) const
```

AST · строки 253–258

```
255 Объявляет — FMatrix DefaultMatrix = FMatrix::Identity;
256 Вызывает AbcImporterUtilities::ApplyConversion(DefaultMatrix, File->GetImportSettings()->ConversionSettings)
257 Возвращает Parent ? Parent->GetMatrix(FrameIndex) : DefaultMatrix
```

<a id="sym-405617"></a>

## FAbcPolyMesh::HasConstantTransform

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcPolyMesh.cpp, строка 260 · function

```
bool FAbcPolyMesh::HasConstantTransform() const
```

AST · строки 260–263

```
262 Возвращает bConstantTransformation
```

<a id="sym-405618"></a>

## FAbcPolyMesh::PurgeFrameData

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcPolyMesh.cpp, строка 265 · function

```
void FAbcPolyMesh::PurgeFrameData(const int32 ReadIndex)
```

AST · строки 265–273

```
267 Если (bShouldImport)
269   Вызывает checkf(InUseSamples[ReadIndex], TEXT("Trying to purge a sample which isn't in use"))
270   Записывает в InUseSamples[ReadIndex] значение false
271   Записывает в ResidentSampleIndices[ReadIndex] значение INDEX_NONE
```

<a id="sym-405619"></a>

## FAbcPolyMesh::GetSample

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcPolyMesh.cpp, строка 275 · function

```
const FAbcMeshSample * FAbcPolyMesh::GetSample(const int32 FrameIndex) const
```

AST · строки 275–296

```
277 Если (bReturnFirstSample)
279   Возвращает FirstSample
281 Иначе
281   Если (bReturnTransformedFirstSample)
283     Возвращает TransformedFirstSample
287 Цикл — for (int32 Index = 0; Index < MaxNumberOfResidentSamples; ++Index)
289   Если (ResidentSampleIndices[Index] == FrameIndex)
291     Возвращает ResidentSamples[Index]
295 Возвращает nullptr
```

<a id="sym-405620"></a>

## FAbcPolyMesh::GetFirstSample

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcPolyMesh.cpp, строка 298 · function

```
const FAbcMeshSample * FAbcPolyMesh::GetFirstSample() const
```

AST · строки 298–301

```
300 Возвращает FirstSample
```

<a id="sym-405621"></a>

## FAbcPolyMesh::GetTransformedFirstSample

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcPolyMesh.cpp, строка 303 · function

```
const FAbcMeshSample * FAbcPolyMesh::GetTransformedFirstSample() const
```

AST · строки 303–306

```
305 Возвращает TransformedFirstSample
```

<a id="sym-405622"></a>

## FAbcPolyMesh::GetSampleReadFlags

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcPolyMesh.cpp, строка 308 · function

```
ESampleReadFlags FAbcPolyMesh::GetSampleReadFlags() const
```

AST · строки 308–311

```
310 Возвращает SampleReadFlags
```

<a id="sym-405623"></a>

## FAbcPolyMesh::GetVisibility

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcPolyMesh.cpp, строка 313 · function

```
const bool FAbcPolyMesh::GetVisibility(const int32 FrameIndex) const
```

AST · строки 313–330

```
315 Если (bConstantVisibility)
317   Возвращает bFirstFrameVisibility
321 Цикл — for (int32 Index = 0; Index < MaxNumberOfResidentSamples; ++Index)
323   Если (ResidentSampleIndices[Index] == FrameIndex)
325     Возвращает ResidentVisibilitySamples[Index]
329 Возвращает true
```

<a id="sym-405624"></a>

## FAbcMeshSample::Reset

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcPolyMesh.cpp, строка 332 · function

```
void FAbcMeshSample::Reset(const ESampleReadFlags ReadFlags)
```

AST · строки 332–379

```
334 Если (EnumHasAnyFlags(ReadFlags, ESampleReadFlags::Positions))
336   Вызывает Vertices.SetNum(0, EAllowShrinking::No)
339 Если (EnumHasAnyFlags(ReadFlags, ESampleReadFlags::Velocities))
341   Вызывает Velocities.SetNum(0, EAllowShrinking::No)
344 Если (EnumHasAnyFlags(ReadFlags, ESampleReadFlags::Indices))
346   Вызывает Indices.SetNum(0, EAllowShrinking::No)
349 Если (EnumHasAnyFlags(ReadFlags, ESampleReadFlags::Normals))
351   Вызывает Normals.SetNum(0, EAllowShrinking::No)
352   Вызывает TangentX.SetNum(0, EAllowShrinking::No)
353   Вызывает TangentY.SetNum(0, EAllowShrinking::No)
356 Если (EnumHasAnyFlags(ReadFlags, ESampleReadFlags::UVs))
358   Цикл — for (uint32 UVIndex = 0; UVIndex < MAX_TEXCOORDS; ++UVIndex)
360     Вызывает UVs[UVIndex].SetNum(0, EAllowShrinking::No)
364 Если (EnumHasAnyFlags(ReadFlags, ESampleReadFlags::Colors))
366   Вызывает Colors.SetNum(0, EAllowShrinking::No)
369 Если (EnumHasAnyFlags(ReadFlags, ESampleReadFlags::MaterialIndices))
371   Вызывает MaterialIndices.SetNum(0, EAllowShrinking::No)
374 Вызывает SmoothingGroupIndices.SetNum(0, EAllowShrinking::No)
375 Записывает в NumSmoothingGroups значение 0
376 Записывает в NumMaterials значение 0
377 Записывает в SampleTime значение 0.0f
378 Записывает в NumUVSets значение 1
```

<a id="sym-405625"></a>

## FAbcMeshSample::Copy

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcPolyMesh.cpp, строка 381 · function

```
void FAbcMeshSample::Copy(const FAbcMeshSample & InSample,const ESampleReadFlags ReadFlags)
```

Передаёт управление Copy с аргументами &InSample, ReadFlags. Сам вызов записан как отдельная инструкция.

AST · строки 381–384

```
383 Вызывает Copy(&InSample, ReadFlags)
```

<a id="sym-405626"></a>

## FAbcMeshSample::Copy

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcPolyMesh.cpp, строка 386 · function

```
void FAbcMeshSample::Copy(const FAbcMeshSample * InSample,const ESampleReadFlags ReadFlags)
```

AST · строки 386–436

```
388 Вызывает Reset(ReadFlags)
390 Если (!EnumHasAnyFlags(ReadFlags, ESampleReadFlags::Positions))
392   Записывает в Vertices значение InSample->Vertices
395 Если (!EnumHasAnyFlags(ReadFlags, ESampleReadFlags::Velocities))
397   Записывает в Velocities значение InSample->Velocities
400 Если (!EnumHasAnyFlags(ReadFlags, ESampleReadFlags::Indices))
402   Записывает в Indices значение InSample->Indices
405 Если (!EnumHasAnyFlags(ReadFlags, ESampleReadFlags::Normals))
407   Записывает в Normals значение InSample->Normals
408   Записывает в TangentX значение InSample->TangentX
409   Записывает в TangentY значение InSample->TangentY
411   Записывает в SmoothingGroupIndices значение InSample->SmoothingGroupIndices
412   Записывает в NumSmoothingGroups значение InSample->NumSmoothingGroups
415 Если (!EnumHasAnyFlags(ReadFlags, ESampleReadFlags::UVs))
417   Цикл — for (uint32 UVIndex = 0; UVIndex < InSample->NumUVSets; ++UVIndex)
419     Записывает в UVs[UVIndex] значение InSample->UVs[UVIndex]
421   Записывает в NumUVSets значение InSample->NumUVSets
424 Если (!EnumHasAnyFlags(ReadFlags, ESampleReadFlags::Colors))
426   Записывает в Colors значение InSample->Colors
429 Если (!EnumHasAnyFlags(ReadFlags, ESampleReadFlags::MaterialIndices))
431   Записывает в MaterialIndices значение InSample->MaterialIndices
432   Записывает в NumMaterials значение InSample->NumMaterials
435 Записывает в SampleTime значение InSample->SampleTime
```

<a id="sym-405627"></a>

## FAbcTransform::FAbcTransform

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcTransform.cpp, строка 11 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END FAbcTransform::FAbcTransform(const Alembic::AbcGeom::IXform & InTransform,const FAbcFile * InFile,IAbcObject * InParent)
```

AST · строки 11–26

```
11 Инициализирует — : IAbcObject(InTransform, InFile, InParent), Transform(InTransform), Schema(InTransform.getSchema())
13 Записывает в NumSamples значение Schema.getNumSamples()
14 Записывает в bConstant значение Schema.isConstant()
15 Записывает в bConstantIdentity значение Schema.isConstantIdentity()
16 Записывает в InitialValue значение FMatrix::Identity
18 Цикл — for (int32 Index = 0; Index < MaxNumberOfResidentSamples; ++Index)
20   Записывает в ResidentMatrices[Index] значение InitialValue
24 Вызывает AbcImporterUtilities::GetMinAndMaxTime(Schema, MinTime, MaxTime)
25 Вызывает AbcImporterUtilities::GetStartTimeAndFrame(Schema, MinTime, StartFrameIndex)
```

<a id="sym-405628"></a>

## FAbcTransform::ReadFirstFrame

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcTransform.cpp, строка 28 · function

```
bool FAbcTransform::ReadFirstFrame(const float InTime,const int32 FrameIndex)
```

AST · строки 28–38

```
31 Объявляет — const float Time = InTime < MinTime ? MinTime : (InTime > MinTime ? MinTime : InTime);
32 Объявляет — Alembic::Abc::ISampleSelector SampleSelector = AbcImporterUtilities::GenerateAlembicSampleSelector<double>(Time);
33 Объявляет — Alembic::AbcGeom::XformSample MatrixSample;
34 Вызывает Schema.get(MatrixSample, SampleSelector)
35 Записывает в InitialValue значение AbcImporterUtilities::ConvertAlembicMatrix(MatrixSample.getMatrix())
37 Возвращает true
```

<a id="sym-405629"></a>

## FAbcTransform::SetFrameAndTime

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcTransform.cpp, строка 40 · function

```
void FAbcTransform::SetFrameAndTime(const float InTime,const int32 FrameIndex,const EFrameReadFlags InFlags,const int32 TargetIndex)
```

AST · строки 40–56

```
42 Если (TargetIndex != INDEX_NONE)
44   Записывает в InUseSamples[TargetIndex] значение true
45   Записывает в ResidentSampleIndices[TargetIndex] значение FrameIndex
46   Записывает в FrameTimes[TargetIndex] значение InTime
48   Если (!bConstantIdentity && !bConstant)
50     Объявляет — Alembic::Abc::ISampleSelector SampleSelector = AbcImporterUtilities::GenerateAlembicSampleSelector<double>(InTime);
51     Объявляет — Alembic::AbcGeom::XformSample MatrixSample;
52     Вызывает Schema.get(MatrixSample, SampleSelector)
53     Записывает в ResidentMatrices[TargetIndex] значение AbcImporterUtilities::ConvertAlembicMatrix(MatrixSample.getMatrix())
```

<a id="sym-405630"></a>

## FAbcTransform::GetMatrix

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcTransform.cpp, строка 58 · function

```
FMatrix FAbcTransform::GetMatrix(const int32 FrameIndex) const
```

AST · строки 58–75

```
60 Если (bConstantIdentity || bConstant)
62   Возвращает Parent ? InitialValue * Parent->GetMatrix(FrameIndex) : InitialValue
66 Цикл — for (int32 Index = 0; Index < MaxNumberOfResidentSamples; ++Index)
68   Если (ResidentSampleIndices[Index] == FrameIndex)
70     Возвращает Parent ? ResidentMatrices[Index] * Parent->GetMatrix(FrameIndex) : ResidentMatrices[Index]
74 Возвращает Parent ? InitialValue * Parent->GetMatrix(FrameIndex) : InitialValue
```

<a id="sym-405631"></a>

## FAbcTransform::HasConstantTransform

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcTransform.cpp, строка 77 · function

```
bool FAbcTransform::HasConstantTransform() const
```

AST · строки 77–80

```
79 Возвращает bConstant && (Parent ? Parent->HasConstantTransform() : true)
```

<a id="sym-405632"></a>

## FAbcTransform::PurgeFrameData

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcTransform.cpp, строка 82 · function

```
void FAbcTransform::PurgeFrameData(const int32 FrameIndex)
```

AST · строки 82–87

```
84 Вызывает checkf(InUseSamples[FrameIndex], TEXT("Trying to purge a sample which isn't in use"))
85 Записывает в InUseSamples[FrameIndex] значение false
86 Записывает в ResidentSampleIndices[FrameIndex] значение INDEX_NONE
```

<a id="sym-405633"></a>

## FAbcUtilities::GetFrameMeshData

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcUtilities.cpp, строка 13 · function

```
void FAbcUtilities::GetFrameMeshData(FAbcFile & AbcFile,int32 FrameIndex,FGeometryCacheMeshData & OutMeshData,int32 ConcurrencyIndex)
```

AST · строки 13–34

```
15 Вызывает AbcFile.ReadFrame(FrameIndex, EFrameReadFlags::ApplyMatrix, ConcurrencyIndex)
18 Объявляет — const UAbcImportSettings* ImportSettings = AbcFile.GetImportSettings();
19 Вызывает checkSlow(ImportSettings)
21 Объявляет — float FrameTime = 0.0f;
22 Объявляет — FGeometryCacheMeshData MeshData;
23 Объявляет — int32 PreviousNumVertices = 0;
24 Объявляет — bool bConstantTopology = false;
25 Объявляет — const bool bUseVelocitiesAsMotionVectors = ImportSettings->GeometryCacheSettings.MotionVectors == EAbcGeometryCacheMotionVectorsImport::ImportAbcVelocitiesAsMotionVectors;
26 Объявляет — const bool bStoreImportedVertexNumbers = ImportSettings->GeometryCacheSettings.bStoreImportedVertexNumbers;
28 Вызывает AbcImporterUtilities::MergePolyMeshesToMeshData(FrameIndex, 0, AbcFile.GetSecondsPerFrame(), bUseVelocitiesAsMotionVectors, AbcFile.GetPolyMeshes(), AbcFile.GetLookupMaterialSlot(), FrameTime, MeshData, PreviousNumVertices, bConstantTopology, bStoreImportedVertexNumbers)
31 Записывает в OutMeshData значение MoveTemp(MeshData)
33 Вызывает AbcFile.CleanupFrameData(ConcurrencyIndex)
```

<a id="sym-405634"></a>

## FAbcUtilities::SetupGeometryCacheMaterials

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AbcUtilities.cpp, строка 36 · function

```
void FAbcUtilities::SetupGeometryCacheMaterials(FAbcFile & AbcFile,UGeometryCache * GeometryCache,UObject * Package)
```

AST · строки 36–53

```
38 Вызывает GeometryCache->Materials.Reset()
40 Объявляет — const EObjectFlags Flags = RF_Public | RF_Standalone | RF_Transactional;
41 Объявляет — UMaterial* DefaultMaterial = UMaterial::GetDefaultMaterial(MD_Surface);
43 Перебор — for (const FString& FaceSetName : AbcFile.GetUniqueFaceSetNames())
45   Объявляет — UMaterialInterface* Material = AbcImporterUtilities::RetrieveMaterial(AbcFile, FaceSetName, Package, Flags);
46   Вызывает GeometryCache->Materials.Add((Material != nullptr) ? Material : DefaultMaterial)
48   Если (Material != UMaterial::GetDefaultMaterial(MD_Surface))
50     Вызывает Material->PostEditChange()
```

<a id="sym-405635"></a>

## LLM_DEFINE_TAG

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AlembicLibraryModule.cpp, строка 7 · prototype

```
LLM_DEFINE_TAG(Alembic)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-405636"></a>

## FAlembicLibraryModule::StartupModule

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AlembicLibraryModule.cpp, строка 11 · function

```
void FAlembicLibraryModule::StartupModule()
```

AST · строки 11–23

```
13 Вызывает LLM_SCOPE_BYTAG(Alembic)
15 Вызывает FModuleManager::LoadModuleChecked<IModuleInterface>("GeometryCache")
18 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
19 Вызывает PropertyEditorModule.RegisterCustomClassLayout("AbcImportSettings", FOnGetDetailCustomizationInstance::CreateStatic(&FAbcImportSettingsCustomization::MakeInstance))
20 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout("AbcCompressionSettings", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FAbcCompressionSettingsCustomization::MakeInstance))
21 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout("AbcSamplingSettings", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FAbcSamplingSettingsCustomization::MakeInstance))
22 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout("AbcConversionSettings", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FAbcConversionSettingsCustomization::MakeInstance))
```

<a id="sym-405637"></a>

## FAlembicLibraryModule::ShutdownModule

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AlembicLibraryModule.cpp, строка 25 · function

```
void FAlembicLibraryModule::ShutdownModule()
```

AST · строки 25–32

```
28 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
29 Вызывает PropertyEditorModule.UnregisterCustomClassLayout("AbcImportSettings")
30 Вызывает PropertyEditorModule.UnregisterCustomPropertyTypeLayout("AbcCompressionSettings")
31 Вызывает PropertyEditorModule.UnregisterCustomPropertyTypeLayout("AbcSamplingSettings")
```

<a id="sym-405638"></a>

## IMPLEMENT_MODULE

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AlembicLibraryModule.cpp, строка 35 · prototype

```
IMPLEMENT_MODULE(FAlembicLibraryModule,AlembicLibrary)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-405639"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AlembicTestCommandlet.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAlembicCommandlet,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-405640"></a>

## UAlembicTestCommandlet::UAlembicTestCommandlet

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AlembicTestCommandlet.cpp, строка 17 · function

```
UAlembicTestCommandlet::UAlembicTestCommandlet(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–20

```
18 Инициализирует — : Super(ObjectInitializer)
19 Пустое тело функции.
```

<a id="sym-405641"></a>

## UAlembicTestCommandlet::Main

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AlembicTestCommandlet.cpp, строка 22 · function

```
int32 UAlembicTestCommandlet::Main(const FString & Params)
```

AST · строки 22–46

```
24 Объявляет — bool bSuccess = false;
26 Объявляет — const TCHAR* ParamStr = *Params;
27 Вызывает ParseCommandLine(ParamStr, CmdLineTokens, CmdLineSwitches)
29 Если (CmdLineTokens.Num())
31   Объявляет — UAbcImportSettings* Settings = GetMutableDefault<UAbcImportSettings>();
32   Объявляет — FAbcFile AbcFile(CmdLineTokens[0]);
33   Вызывает AbcFile.Open()
35   Вызывает AbcFile.Import(Settings)
37   Вызывает AbcFile.ProcessFrames([&bSuccess](int32 FrameIndex, FAbcFile* File) { bSuccess = true; }, EFrameReadFlags::None)
43 Вызывает FPlatformProcess::Sleep(0.005f)
45 Возвращает bSuccess ? 0 : 1
```

<a id="sym-405642"></a>

## UAlembicTestCommandlet::Main::__anon6ea0d1150102

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AlembicTestCommandlet.cpp, строка 38 · function

```
UAlembicTestCommandlet::Main::__anon6ea0d1150102(int32 FrameIndex, FAbcFile* File)
```

Лямбда AST · строки 38–40

```
37 Захват лямбды — [&bSuccess]
39 Записывает в bSuccess значение true
```

<a id="sym-405643"></a>

## UAlembicTestCommandlet::Main

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/AlembicTestCommandlet.h, строка 19 · prototype

```
int32 UAlembicTestCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-0406.md#sym-405641)

<a id="sym-405644"></a>

## EigenHelpers::SetNumEigenThreads

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/EigenHelper.h, строка 31 · function

```
void EigenHelpers::SetNumEigenThreads(const int32 InNumThreads)
```

AST · строки 31–38

```
33 Объявляет — const int32 CurrentNumThreads = Eigen::nbThreads();
34 Если (CurrentNumThreads != InNumThreads)
36   Вызывает Eigen::setNbThreads(InNumThreads)
```

<a id="sym-405645"></a>

## EigenHelpers::ConvertArrayToEigenMatrix

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/EigenHelper.h, строка 41 · function

```
void EigenHelpers::ConvertArrayToEigenMatrix(const TArray64<float> & InArray,const int32 InRows,const int32 InColumns,Eigen::MatrixXf & OutMatrix)
```

AST · строки 41–58

```
43 Вызывает OutMatrix.resize(InRows, InColumns)
45 Ветка препроцессора — #if USE_MEMCPY_FOR_EIGEN_CONVERSION
46   Вызывает FMemory::Memcpy(OutMatrix.data(), InArray.GetData(), InRows * InColumns * sizeof(float))
47   Ветка препроцессора — #else
49     Цикл — for (int32 ColumnIndex = 0; ColumnIndex < InColumns; ++ColumnIndex)
51       Объявляет — const int64 ColumnOffset = int64(ColumnIndex) * InRows;
52       Цикл — for (int32 RowIndex = 0; RowIndex < InRows; ++RowIndex)
54         Записывает в OutMatrix(RowIndex, ColumnIndex) значение InArray[ColumnOffset + RowIndex]
```

<a id="sym-405646"></a>

## EigenHelpers::ConvertEigenMatrixToArray

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/EigenHelper.h, строка 61 · function

```
void EigenHelpers::ConvertEigenMatrixToArray(const Eigen::MatrixXf & InMatrix,TArray64<float> & OutArray,uint32 & OutColumns,uint32 & OutRows)
```

AST · строки 61–81

```
63 Записывает в OutColumns значение (int32)InMatrix.cols()
64 Записывает в OutRows значение (int32)InMatrix.rows()
65 Объявляет — const int64 TotalSize = InMatrix.rows() * InMatrix.cols();
66 Вызывает OutArray.Empty(TotalSize)
67 Вызывает OutArray.AddZeroed(TotalSize)
69 Ветка препроцессора — #if USE_MEMCPY_FOR_EIGEN_CONVERSION
70   Вызывает FMemory::Memcpy(OutArray.GetData(), InMatrix.data(), TotalSize * sizeof(float))
71   Ветка препроцессора — #else
72     Цикл — for (int32 ColumnIndex = 0; ColumnIndex < OutColumns; ++ColumnIndex)
74       Объявляет — const int64 ColumnOffset = int64(ColumnIndex) * OutRows;
75       Цикл — for (int32 RowIndex = 0; RowIndex < OutRows; ++RowIndex)
77         Записывает в OutArray[ColumnOffset + RowIndex] значение InMatrix(RowIndex, ColumnIndex)
```

<a id="sym-405647"></a>

## EigenHelpers::PerformSVD

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/EigenHelper.h, строка 84 · function

```
void EigenHelpers::PerformSVD(const Eigen::MatrixXf & InMatrix,Eigen::MatrixXf & OutU,Eigen::MatrixXf & OutV,Eigen::MatrixXf & OutS)
```

AST · строки 84–90

```
86 Объявляет — Eigen::JacobiSVD<Eigen::MatrixXf> SVD(InMatrix, Eigen::ComputeThinU | Eigen::ComputeThinV);
87 Записывает в OutU значение SVD.matrixU()
88 Записывает в OutV значение SVD.matrixV().transpose()
89 Записывает в OutS значение SVD.singularValues()
```

<a id="sym-405648"></a>

## EigenHelpers::PerformSVD

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Private/EigenHelper.h, строка 93 · function

```
void EigenHelpers::PerformSVD(const TArray64<float> & InMatrix,const int32 InRows,const int32 InColumns,TArray64<float> & OutU,TArray64<float> & OutV,TArray64<float> & OutS)
```

AST · строки 93–107

```
95 Объявляет — Eigen::MatrixXf EigenMatrix;
96 Вызывает ConvertArrayToEigenMatrix(InMatrix, InRows, InColumns, EigenMatrix)
98 Объявляет — Eigen::MatrixXf EigenOutU;
99 Объявляет — Eigen::MatrixXf EigenOutV;
100 Объявляет — Eigen::MatrixXf EigenOutS;
101 Вызывает PerformSVD(EigenMatrix, EigenOutU, EigenOutV, EigenOutS)
103 Объявляет — uint32 NumColumns, NumRows;
104 Вызывает ConvertEigenMatrixToArray(EigenOutU, OutU, NumColumns, NumRows)
105 Вызывает ConvertEigenMatrixToArray(EigenOutV, OutV, NumColumns, NumRows)
106 Вызывает ConvertEigenMatrixToArray(EigenOutS, OutS, NumColumns, NumRows)
```

<a id="sym-405649"></a>

## ENUM_CLASS_FLAGS

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcFile.h, строка 44 · prototype

```
ENUM_CLASS_FLAGS(EFrameReadFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-405650"></a>

## FAbcFile::FAbcFile

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcFile.h, строка 49 · prototype

```
FAbcFile::FAbcFile(const FString & InFilePath)
```

[Разбор связанной реализации](symbols-0406.md#sym-405414)

<a id="sym-405651"></a>

## FAbcFile::~FAbcFile

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcFile.h, строка 50 · prototype

```
FAbcFile::~FAbcFile()
```

[Разбор связанной реализации](symbols-0406.md#sym-405415)

<a id="sym-405652"></a>

## FAbcFile::Open

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcFile.h, строка 53 · prototype

```
EAbcImportError FAbcFile::Open()
```

[Разбор связанной реализации](symbols-0406.md#sym-405416)

Комментарий исходника

```
Opens the ABC file and reads initial data for import options
```

<a id="sym-405653"></a>

## FAbcFile::Import

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcFile.h, строка 55 · prototype

```
EAbcImportError FAbcFile::Import(UAbcImportSettings * InImportSettings)
```

[Разбор связанной реализации](symbols-0406.md#sym-405418)

Комментарий исходника

```
Sets up import data and propagates import settings to read objects
```

<a id="sym-405654"></a>

## FAbcFile::GetFilePath

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcFile.h, строка 58 · prototype

```
const FString FAbcFile::GetFilePath() const
```

[Разбор связанной реализации](symbols-0406.md#sym-405434)

Комментарий исходника

```
Get file path for currently opened ABC file
```

<a id="sym-405655"></a>

## FAbcFile::ProcessFrames

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcFile.h, строка 61 · prototype

```
bool FAbcFile::ProcessFrames(TFunctionRef<void (int32,FAbcFile *)> InCallback,const EFrameReadFlags InFlags,const FSlowTask * SlowTask=nullptr)
```

[Разбор связанной реализации](symbols-0406.md#sym-405424)

Комментарий исходника

```
Process all to-import frames for each poly mesh inside of the ABC file, optional SlowTask to interrupt process and returns 'completed'
```

<a id="sym-405656"></a>

## FAbcFile::GetMinFrameIndex

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcFile.h, строка 64 · prototype

```
const int32 FAbcFile::GetMinFrameIndex() const
```

[Разбор связанной реализации](symbols-0406.md#sym-405426)

Комментарий исходника

```
Returns ABC specific frame and timing information
```

<a id="sym-405657"></a>

## FAbcFile::GetMaxFrameIndex

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcFile.h, строка 65 · prototype

```
const int32 FAbcFile::GetMaxFrameIndex() const
```

[Разбор связанной реализации](symbols-0406.md#sym-405427)

<a id="sym-405658"></a>

## FAbcFile::GetImportTimeOffset

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcFile.h, строка 66 · prototype

```
const float FAbcFile::GetImportTimeOffset() const
```

[Разбор связанной реализации](symbols-0406.md#sym-405435)

<a id="sym-405659"></a>

## FAbcFile::GetImportLength

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcFile.h, строка 67 · prototype

```
const float FAbcFile::GetImportLength() const
```

[Разбор связанной реализации](symbols-0406.md#sym-405436)

<a id="sym-405660"></a>

## FAbcFile::GetImportNumFrames

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcFile.h, строка 68 · prototype

```
const int32 FAbcFile::GetImportNumFrames() const
```

[Разбор связанной реализации](symbols-0406.md#sym-405437)

<a id="sym-405661"></a>

## FAbcFile::GetFramerate

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcFile.h, строка 69 · prototype

```
const float FAbcFile::GetFramerate() const
```

[Разбор связанной реализации](symbols-0406.md#sym-405438)

<a id="sym-405662"></a>

## FAbcFile::GetSecondsPerFrame

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcFile.h, строка 70 · prototype

```
const float FAbcFile::GetSecondsPerFrame() const
```

[Разбор связанной реализации](symbols-0406.md#sym-405439)

<a id="sym-405663"></a>

## FAbcFile::GetArchiveBounds

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcFile.h, строка 71 · prototype

```
const FBoxSphereBounds & FAbcFile::GetArchiveBounds() const
```

[Разбор связанной реализации](symbols-0406.md#sym-405441)

<a id="sym-405664"></a>

## FAbcFile::ContainsHeterogeneousMeshes

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcFile.h, строка 72 · prototype

```
const bool FAbcFile::ContainsHeterogeneousMeshes() const
```

[Разбор связанной реализации](symbols-0406.md#sym-405442)

<a id="sym-405665"></a>

## FAbcFile::GetStartFrameIndex

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcFile.h, строка 75 · prototype

```
const int32 FAbcFile::GetStartFrameIndex() const
```

[Разбор связанной реализации](symbols-0406.md#sym-405428)

Комментарий исходника

```
Returns start/end frame index of imported playback range
```

<a id="sym-405666"></a>

## FAbcFile::GetEndFrameIndex

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcFile.h, строка 76 · prototype

```
const int32 FAbcFile::GetEndFrameIndex() const
```

[Разбор связанной реализации](symbols-0406.md#sym-405429)

<a id="sym-405667"></a>

## FAbcFile::GetImportSettings

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcFile.h, строка 79 · prototype

```
const UAbcImportSettings * FAbcFile::GetImportSettings() const
```

[Разбор связанной реализации](symbols-0406.md#sym-405430)

Комментарий исходника

```
Returns user specified import settings
```

<a id="sym-405668"></a>

## FAbcFile::GetPolyMeshes

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcFile.h, строка 82 · prototype

```
const TArray<FAbcPolyMesh * > & FAbcFile::GetPolyMeshes() const
```

[Разбор связанной реализации](symbols-0406.md#sym-405431)

Комментарий исходника

```
Return array of PolyMeshes inside of the ABC file
```

<a id="sym-405669"></a>

## FAbcFile::GetNumPolyMeshes

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcFile.h, строка 84 · prototype

```
const int32 FAbcFile::GetNumPolyMeshes() const
```

[Разбор связанной реализации](symbols-0406.md#sym-405433)

Комментарий исходника

```
Return number of PolyMeshes inside of the ABC file
```

<a id="sym-405670"></a>

## FAbcFile::GetTransforms

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcFile.h, строка 86 · prototype

```
const TArray<FAbcTransform * > & FAbcFile::GetTransforms() const
```

[Разбор связанной реализации](symbols-0406.md#sym-405432)

Комментарий исходника

```
Return array of Transform Objects inside of the ABC file
```

<a id="sym-405671"></a>

## FAbcFile::GetMeshUtilities

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcFile.h, строка 89 · prototype

```
IMeshUtilities * FAbcFile::GetMeshUtilities() const
```

[Разбор связанной реализации](symbols-0406.md#sym-405443)

Комментарий исходника

```
Return mesh utilities module ptr (used in non-gamethread jobs)
```

<a id="sym-405672"></a>

## FAbcFile::GetMaterialByName

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcFile.h, строка 91 · prototype

```
UMaterialInterface ** FAbcFile::GetMaterialByName(const FString & InMaterialName)
```

[Разбор связанной реализации](symbols-0406.md#sym-405444)

Комментарий исходника

```
Returns a material for the specified material(faceset) name or null if it wasn't created or found
```

<a id="sym-405673"></a>

## FAbcFile::GetFrameIndex

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcFile.h, строка 93 · prototype

```
int32 FAbcFile::GetFrameIndex(float Time)
```

[Разбор связанной реализации](symbols-0406.md#sym-405440)

Комментарий исходника

```
Returns frame index equivalent to a given time, based on the frame rate of the file
```

<a id="sym-405674"></a>

## FAbcFile::ReadFrame

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcFile.h, строка 95 · prototype

```
void FAbcFile::ReadFrame(int32 FrameIndex,const EFrameReadFlags InFlags,const int32 ReadIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0406.md#sym-405422)

Комментарий исходника

```
Reads the frame data for the given FrameIndex, with the ReadIndex used to specify the current read when doing concurrent reads (up to 8 at the same time)
```

<a id="sym-405675"></a>

## FAbcFile::CleanupFrameData

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcFile.h, строка 97 · prototype

```
void FAbcFile::CleanupFrameData(const int32 ReadIndex)
```

[Разбор связанной реализации](symbols-0406.md#sym-405423)

Комментарий исходника

```
Cleans up frame data. Must be called after ReadFrame when the frame data (with matching ReadIndex) is not needed anymore
```

<a id="sym-405676"></a>

## FAbcFile::GetUniqueFaceSetNames

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcFile.h, строка 99 · function

```
const TArray<FString> & FAbcFile::GetUniqueFaceSetNames() const
```

Границы Ctags · строки 99–99

```
99 Возвращает UniqueFaceSetNames
```

<a id="sym-405677"></a>

## FAbcFile::GetLookupMaterialSlot

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcFile.h, строка 101 · function

```
const TArray<int32> & FAbcFile::GetLookupMaterialSlot() const
```

Границы Ctags · строки 101–101

```
101 Возвращает LookupMaterialSlot
```

<a id="sym-405678"></a>

## FAbcFile::GetNumMaterialSlots

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcFile.h, строка 103 · function

```
int32 FAbcFile::GetNumMaterialSlots() const
```

AST · строки 103–103

```
103 Возвращает GetUniqueFaceSetNames().Num()
```

<a id="sym-405679"></a>

## FAbcFile::GetArchiveMetaData

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcFile.h, строка 107 · prototype

```
TArray<FMetaData> FAbcFile::GetArchiveMetaData() const
```

Комментарий исходника

```
Returns the metadata of the Alembic archive
```

<a id="sym-405680"></a>

## FAbcFile::TraverseAbcHierarchy

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcFile.h, строка 112 · prototype

```
void FAbcFile::TraverseAbcHierarchy(const Alembic::Abc::IObject & InObject,IAbcObject * InParent)
```

[Разбор связанной реализации](symbols-0406.md#sym-405420)

<a id="sym-405681"></a>

## FAbcFile::ExtractCustomAttributes

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcFile.h, строка 113 · prototype

```
void FAbcFile::ExtractCustomAttributes(const Alembic::AbcGeom::IPolyMesh & InMesh)
```

[Разбор связанной реализации](symbols-0406.md#sym-405421)

<a id="sym-405682"></a>

## FAbcImportLogger::FAbcImportLogger

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcImportLogger.h, строка 12 · prototype

```
FAbcImportLogger::FAbcImportLogger()
```

Реализация для этой записи пока не установлена.

<a id="sym-405683"></a>

## FAbcImportLogger::AddImportMessage

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcImportLogger.h, строка 15 · prototype

```
void FAbcImportLogger::AddImportMessage(const TSharedRef<FTokenizedMessage> Message)
```

[Разбор связанной реализации](symbols-0406.md#sym-405445)

Комментарий исходника

```
Adds an import message to the stored array for later output
```

<a id="sym-405684"></a>

## FAbcImportLogger::OutputMessages

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcImportLogger.h, строка 17 · prototype

```
void FAbcImportLogger::OutputMessages(const FString & PageName)
```

[Разбор связанной реализации](symbols-0406.md#sym-405446)

Комментарий исходника

```
Outputs the messages to a new named page in the message log
```

<a id="sym-405685"></a>

## FAbcImportLogger::RetrieveMessages

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcImportLogger.h, строка 19 · prototype

```
TArray<TSharedRef<FTokenizedMessage>> FAbcImportLogger::RetrieveMessages()
```

[Разбор связанной реализации](symbols-0406.md#sym-405447)

Комментарий исходника

```
Returns the messages and flushes them from the logger
```

<a id="sym-405686"></a>

## FAbcCompressionSettings::FAbcCompressionSettings

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcImportSettings.h, строка 38 · function

```
GENERATED_USTRUCT_BODY () FAbcCompressionSettings::FAbcCompressionSettings()
```

AST · строки 38–47

```
40 Записывает в bMergeMeshes значение false
41 Записывает в bBakeMatrixAnimation значение true
43 Записывает в BaseCalculationType значение EBaseCalculationType::PercentageBased
44 Записывает в PercentageOfTotalBases значение 100.0f
45 Записывает в MaxNumberOfBases значение 0
46 Записывает в MinimumNumberOfVertexInfluencePercentage значение 0.0f
```

<a id="sym-405687"></a>

## FAbcSamplingSettings::FAbcSamplingSettings

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcImportSettings.h, строка 90 · function

```
GENERATED_USTRUCT_BODY () FAbcSamplingSettings::FAbcSamplingSettings()
```

AST · строки 90–97

```
92 Записывает в SamplingType значение EAlembicSamplingType::PerFrame
93 Записывает в FrameSteps значение 1
94 Записывает в TimeSteps значение 0.0f
95 Записывает в FrameStart значение FrameEnd = 0
96 Записывает в bSkipEmpty значение false
```

<a id="sym-405688"></a>

## FAbcNormalGenerationSettings::FAbcNormalGenerationSettings

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcImportSettings.h, строка 129 · function

```
GENERATED_USTRUCT_BODY () FAbcNormalGenerationSettings::FAbcNormalGenerationSettings()
```

AST · строки 129–136

```
131 Записывает в bRecomputeNormals значение false
132 Записывает в HardEdgeAngleThreshold значение 0.9f
133 Записывает в bForceOneSmoothingGroupPerObject значение false
134 Записывает в bIgnoreDegenerateTriangles значение true
135 Записывает в bSkipComputingTangents значение false
```

<a id="sym-405689"></a>

## FAbcMaterialSettings::FAbcMaterialSettings

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcImportSettings.h, строка 164 · function

```
GENERATED_USTRUCT_BODY () FAbcMaterialSettings::FAbcMaterialSettings()
```

AST · строки 164–167

```
165 Инициализирует — : bCreateMaterials(false) , bFindMaterials(false)
167 Пустое тело функции.
```

<a id="sym-405690"></a>

## FAbcStaticMeshSettings::FAbcStaticMeshSettings

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcImportSettings.h, строка 183 · function

```
GENERATED_USTRUCT_BODY () FAbcStaticMeshSettings::FAbcStaticMeshSettings()
```

AST · строки 183–187

```
184 Инициализирует — : bMergeMeshes(true), bPropagateMatrixTransformations(true), bGenerateLightmapUVs(true)
187 Пустое тело функции.
```

<a id="sym-405691"></a>

## FAbcConversionSettings::FAbcConversionSettings

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcImportSettings.h, строка 218 · function

```
GENERATED_USTRUCT_BODY () FAbcConversionSettings::FAbcConversionSettings()
```

AST · строки 218–224

```
219 Инициализирует — : Preset(EAbcConversionPreset::Maya) , bFlipU(false) , bFlipV(true) , Scale(FVector(1.0f, -1.0f, 1.0f)) , Rotation(FVector(90.0f, 0.0f, 0.0f))
224 Пустое тело функции.
```

<a id="sym-405692"></a>

## FAbcGeometryCacheSettings::FAbcGeometryCacheSettings

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcImportSettings.h, строка 263 · function

```
GENERATED_USTRUCT_BODY () FAbcGeometryCacheSettings::FAbcGeometryCacheSettings()
```

AST · строки 263–272

```
264 Инициализирует — : bFlattenTracks(true), bStoreImportedVertexNumbers(false), bApplyConstantTopologyOptimizations(false), bCalculateMotionVectorsDuringImport_DEPRECATED(false), MotionVectors(EAbcGeometryCacheMotionVectorsImport::NoMotionVectors), bOptimizeIndexBuffers(false), CompressedPositionPrecision(0.01f), CompressedTextureCoordinatesNumberOfBits(10)
272 Пустое тело функции.
```

<a id="sym-405693"></a>

## UAbcImportSettings::Get

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcImportSettings.h, строка 315 · prototype

```
UE_API UAbcImportSettings * UAbcImportSettings::Get()
```

[Разбор связанной реализации](symbols-0406.md#sym-405449)

Комментарий исходника

```
Accessor and initializer *
```

<a id="sym-405694"></a>

## UAbcImportSettings::Serialize

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcImportSettings.h, строка 346 · prototype

```
UE_API void UAbcImportSettings::Serialize(class FArchive & Archive)
```

[Разбор связанной реализации](symbols-0406.md#sym-405450)

<a id="sym-405695"></a>

## FCompressedAbcData::~FCompressedAbcData

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcImporter.h, строка 54 · prototype

```
FCompressedAbcData::~FCompressedAbcData()
```

[Разбор связанной реализации](symbols-0406.md#sym-405609)

<a id="sym-405696"></a>

## FMeshSection::FMeshSection

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcImporter.h, строка 70 · function

```
FMeshSection::FMeshSection()
```

AST · строки 70–70

```
70 Инициализирует — : MaterialIndex(0), NumFaces(0)
70 Пустое тело функции.
```

<a id="sym-405697"></a>

## FAbcImporter::FAbcImporter

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcImporter.h, строка 86 · prototype

```
FAbcImporter::FAbcImporter()
```

[Разбор связанной реализации](symbols-0406.md#sym-405573)

<a id="sym-405698"></a>

## FAbcImporter::~FAbcImporter

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcImporter.h, строка 87 · prototype

```
FAbcImporter::~FAbcImporter()
```

[Разбор связанной реализации](symbols-0406.md#sym-405574)

<a id="sym-405699"></a>

## FAbcImporter::OpenAbcFileForImport

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcImporter.h, строка 95 · prototype

```
const EAbcImportError FAbcImporter::OpenAbcFileForImport(const FString InFilePath)
```

[Разбор связанной реализации](symbols-0406.md#sym-405577)

Комментарий исходника

```
Opens and caches basic data from the Alembic file to be used for populating the importer UI

@param InFilePath - Path to the Alembic file to be opened
@return - Possible error code
```

<a id="sym-405700"></a>

## FAbcImporter::ImportTrackData

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcImporter.h, строка 103 · prototype

```
const EAbcImportError FAbcImporter::ImportTrackData(const int32 InNumThreads,UAbcImportSettings * ImportSettings)
```

[Разбор связанной реализации](symbols-0406.md#sym-405578)

Комментарий исходника

```
Imports the individual tracks from the Alembic file

@param InNumThreads - Number of threads to use for importing
@return - Possible error code
```

<a id="sym-405701"></a>

## FAbcImporter::ImportAsStaticMesh

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcImporter.h, строка 112 · prototype

```
const TArray<UStaticMesh * > FAbcImporter::ImportAsStaticMesh(UObject * InParent,EObjectFlags Flags)
```

[Разбор связанной реализации](symbols-0406.md#sym-405581)

Комментарий исходника

```
Import Alembic meshes as a StaticMeshInstance

@param InParent - ParentObject for the static mesh
@param Flags - Object flags
@return FStaticMesh*
```

<a id="sym-405702"></a>

## FAbcImporter::ImportAsGeometryCache

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcImporter.h, строка 121 · prototype

```
UGeometryCache * FAbcImporter::ImportAsGeometryCache(UObject * InParent,EObjectFlags Flags)
```

[Разбор связанной реализации](symbols-0406.md#sym-405583)

Комментарий исходника

```
Import an Alembic file as a GeometryCache

@param InParent - ParentObject for the static mesh
@param Flags - Object flags
@return UGeometryCache*
```

<a id="sym-405703"></a>

## FAbcImporter::ImportAsSkeletalMesh

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcImporter.h, строка 123 · prototype

```
TArray<UObject * > FAbcImporter::ImportAsSkeletalMesh(UObject * InParent,EObjectFlags Flags)
```

[Разбор связанной реализации](symbols-0406.md#sym-405587)

<a id="sym-405704"></a>

## FAbcImporter::ReimportAsStaticMesh

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcImporter.h, строка 131 · prototype

```
const TArray<UStaticMesh * > FAbcImporter::ReimportAsStaticMesh(UStaticMesh * Mesh)
```

[Разбор связанной реализации](symbols-0406.md#sym-405598)

Комментарий исходника

```
Reimport an Alembic mesh

@param Mesh - Current StaticMesh instance
@return FStaticMesh*
```

<a id="sym-405705"></a>

## FAbcImporter::ReimportAsGeometryCache

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcImporter.h, строка 139 · prototype

```
UGeometryCache * FAbcImporter::ReimportAsGeometryCache(UGeometryCache * GeometryCache)
```

[Разбор связанной реализации](symbols-0406.md#sym-405599)

Комментарий исходника

```
Reimport an Alembic file as a GeometryCache

@param GeometryCache - Current GeometryCache instance
@return UGeometryCache*
```

<a id="sym-405706"></a>

## FAbcImporter::ReimportAsSkeletalMesh

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcImporter.h, строка 147 · prototype

```
TArray<UObject * > FAbcImporter::ReimportAsSkeletalMesh(USkeletalMesh * SkeletalMesh)
```

[Разбор связанной реализации](symbols-0406.md#sym-405600)

Комментарий исходника

```
Reimport an Alembic file as a SkeletalMesh

@param SkeletalMesh - Current SkeletalMesh instance
@return USkeletalMesh*
```

<a id="sym-405707"></a>

## FAbcImporter::GetPolyMeshes

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcImporter.h, строка 150 · prototype

```
const TArray<class FAbcPolyMesh * > & FAbcImporter::GetPolyMeshes() const
```

[Разбор связанной реализации](symbols-0406.md#sym-405601)

Комментарий исходника

```
Returns the array of imported PolyMesh objects
```

<a id="sym-405708"></a>

## FAbcImporter::GetStartFrameIndex

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcImporter.h, строка 153 · prototype

```
const uint32 FAbcImporter::GetStartFrameIndex() const
```

[Разбор связанной реализации](symbols-0406.md#sym-405602)

Комментарий исходника

```
Returns the lowest frame index containing data for the imported Alembic file
```

<a id="sym-405709"></a>

## FAbcImporter::GetEndFrameIndex

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcImporter.h, строка 156 · prototype

```
const uint32 FAbcImporter::GetEndFrameIndex() const
```

[Разбор связанной реализации](symbols-0406.md#sym-405603)

Комментарий исходника

```
Returns the highest frame index containing data for the imported Alembic file
```

<a id="sym-405710"></a>

## FAbcImporter::GetNumMeshTracks

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcImporter.h, строка 159 · prototype

```
const uint32 FAbcImporter::GetNumMeshTracks() const
```

[Разбор связанной реализации](symbols-0406.md#sym-405604)

Комментарий исходника

```
Returns the number of tracks found in the imported Alembic file
```

<a id="sym-405711"></a>

## FAbcImporter::UpdateAssetImportData

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcImporter.h, строка 161 · prototype

```
void FAbcImporter::UpdateAssetImportData(UAbcAssetImportData * AssetImportData)
```

[Разбор связанной реализации](symbols-0406.md#sym-405575)

<a id="sym-405712"></a>

## FAbcImporter::RetrieveAssetImportData

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcImporter.h, строка 162 · prototype

```
void FAbcImporter::RetrieveAssetImportData(UAbcAssetImportData * ImportData)
```

[Разбор связанной реализации](symbols-0406.md#sym-405576)

<a id="sym-405713"></a>

## FAbcImporter::CreateObjectInstance

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcImporter.h, строка 171 · prototype

```
T * FAbcImporter::CreateObjectInstance(UObject * & InParent,const FString & ObjectName,const EObjectFlags Flags,bool & bObjectAlreadyExists)
```

[Разбор связанной реализации](symbols-0406.md#sym-405579)

Комментарий исходника

```
Creates an template object instance taking into account existing Instances and Objects (on reimporting)

@param InParent - ParentObject for the geometry cache, this can be changed when parent is deleted/re-created
@param ObjectName - Name to be used for the created object
@param Flags - Object creation flags
```

<a id="sym-405714"></a>

## FAbcImporter::CreateStaticMeshFromSample

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcImporter.h, строка 185 · prototype

```
UStaticMesh * FAbcImporter::CreateStaticMeshFromSample(UObject * InParent,const FString & Name,EObjectFlags Flags,const TArray<FString> & UniqueFaceSetNames,const TArray<int32> & LookupMaterialSlot,const FAbcMeshSample * Sample)
```

[Разбор связанной реализации](symbols-0406.md#sym-405580)

Комментарий исходника

```
Creates a Static mesh from the given mesh description

@param InParent - ParentObject for the static mesh
@param Name - Name for the static mesh
@param Flags - Object flags
@param NumMaterials - Number of materials to add
@param UniqueFaceSetNames - The array of unique face set (material slot) names for merged mesh
@param LookupMaterialSlot - Mapping from faceset index (in flattened list) to material slot
@param Sample - The FAbcMeshSample from which the static mesh should be constructed
@return UStaticMesh*
```

<a id="sym-405715"></a>

## FAbcImporter::GenerateMeshDescriptionFromSample

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcImporter.h, строка 188 · prototype

```
void FAbcImporter::GenerateMeshDescriptionFromSample(const TArray<FString> & UniqueFaceSetNames,const TArray<int32> & LookupMaterialSlot,const FAbcMeshSample * Sample,FMeshDescription * MeshDescription)
```

[Разбор связанной реализации](symbols-0406.md#sym-405605)

Комментарий исходника

```
Generates and populate a FMeshDescription instance from the given sample
```

<a id="sym-405716"></a>

## FAbcImporter::CompressAnimationDataUsingPCA

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcImporter.h, строка 191 · prototype

```
const bool FAbcImporter::CompressAnimationDataUsingPCA(const FAbcCompressionSettings & InCompressionSettings,const bool bRunComparison=false)
```

[Разбор связанной реализации](symbols-0406.md#sym-405590)

Комментарий исходника

```
Compresses the imported animation data, returns true if compression was successful and compressed data was populated
```

<a id="sym-405717"></a>

## FAbcImporter::PerformSVDCompression

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcImporter.h, строка 193 · prototype

```
const int32 FAbcImporter::PerformSVDCompression(const TArray64<float> & OriginalMatrix,const TArray64<float> & OriginalNormalsMatrix,const uint32 NumSamples,const float InPercentage,const int32 InFixedNumValue,TArray64<float> & OutU,TArray64<float> & OutNormalsU,TArray64<float> & OutV)
```

[Разбор связанной реализации](symbols-0406.md#sym-405596)

Комментарий исходника

```
Performs the actual SVD compression to retrieve the bases and weights used to set up the Skeletal mesh's morph targets
```

<a id="sym-405718"></a>

## FAbcImporter::CompareCompressionResult

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcImporter.h, строка 197 · prototype

```
void FAbcImporter::CompareCompressionResult(const TArray64<float> & OriginalMatrix,const uint32 NumSamples,const uint32 NumUsedSingularValues,const TArrayView64<float> & OutU,const TArray64<float> & OutV,const float Tolerance)
```

[Разбор связанной реализации](symbols-0406.md#sym-405595)

Комментарий исходника

```
Functionality for comparing the matrices and calculating the difference from the original animation
```

<a id="sym-405719"></a>

## FAbcImporter::BuildSkeletalMesh

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcImporter.h, строка 200 · prototype

```
bool FAbcImporter::BuildSkeletalMesh(FSkeletalMeshLODModel & LODModel,const FReferenceSkeleton & RefSkeleton,FAbcMeshSample * Sample,int32 NumMaterialSlots,const TArray<int32> LookupMaterialSlot,TArray<int32> & OutMorphTargetVertexRemapping,TArray<int32> & OutUsedVertexIndicesForMorphs)
```

[Разбор связанной реализации](symbols-0406.md#sym-405606)

Комментарий исходника

```
Build a skeletal mesh from the PCA compressed data
```

<a id="sym-405720"></a>

## FAbcImporter::GenerateMorphTargetVertices

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcImporter.h, строка 205 · prototype

```
void FAbcImporter::GenerateMorphTargetVertices(FAbcMeshSample * BaseSample,TArray<FMorphTargetDelta> & MorphDeltas,FAbcMeshSample * AverageSample,uint32 WedgeOffset,const TArray<int32> & RemapIndices,const TArray<int32> & UsedVertexIndicesForMorphs,const uint32 VertexOffset,const uint32 IndexOffset)
```

[Разбор связанной реализации](symbols-0406.md#sym-405608)

Комментарий исходника

```
Generate morph target vertices from the PCA compressed bases
```

<a id="sym-405721"></a>

## FAbcImporter::SetupMorphTargetCurves

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcImporter.h, строка 208 · prototype

```
void FAbcImporter::SetupMorphTargetCurves(USkeleton * Skeleton,FName ConstCurveName,UAnimSequence * Sequence,const TArray<float> & CurveValues,const TArray<float> & TimeValues,IAnimationDataController & Controller,bool bShouldTransact)
```

[Разбор связанной реализации](symbols-0406.md#sym-405588)

Комментарий исходника

```
Set up correct morph target weights from the PCA compressed data
```

<a id="sym-405722"></a>

## FAbcImporter::SetMetaData

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcImporter.h, строка 211 · prototype

```
void FAbcImporter::SetMetaData(const TArray<UObject * > & Objects)
```

[Разбор связанной реализации](symbols-0406.md#sym-405589)

Комментарий исходника

```
Set the Alembic archive metadata on the given objects
```

<a id="sym-405723"></a>

## IAbcObject::IAbcObject

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcObject.h, строка 28 · prototype

```
IAbcObject::IAbcObject(const Alembic::Abc::IObject & InObject,const FAbcFile * InFile,IAbcObject * InParent)
```

[Разбор связанной реализации](symbols-0406.md#sym-405610)

<a id="sym-405724"></a>

## IAbcObject::~IAbcObject

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcObject.h, строка 29 · prototype

```
IAbcObject::~IAbcObject()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-405725"></a>

## IAbcObject::GetName

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcObject.h, строка 31 · function

```
const FString & IAbcObject::GetName() const
```

Границы Ctags · строки 31–31

```
31 Возвращает Name
```

<a id="sym-405726"></a>

## IAbcObject::GetTimeForFrameIndex

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcObject.h, строка 32 · prototype

```
float IAbcObject::GetTimeForFrameIndex(const int32 FrameIndex) const
```

[Разбор связанной реализации](symbols-0406.md#sym-405611)

<a id="sym-405727"></a>

## IAbcObject::GetTimeForFirstData

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcObject.h, строка 33 · function

```
float IAbcObject::GetTimeForFirstData() const
```

AST · строки 33–33

```
33 Возвращает MinTime
```

<a id="sym-405728"></a>

## IAbcObject::GetTimeForLastData

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcObject.h, строка 34 · function

```
float IAbcObject::GetTimeForLastData() const
```

AST · строки 34–34

```
34 Возвращает MaxTime
```

<a id="sym-405729"></a>

## IAbcObject::GetFrameIndexForFirstData

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcObject.h, строка 35 · function

```
int32 IAbcObject::GetFrameIndexForFirstData() const
```

AST · строки 35–35

```
35 Возвращает StartFrameIndex
```

<a id="sym-405730"></a>

## IAbcObject::GetNumberOfSamples

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcObject.h, строка 36 · function

```
int32 IAbcObject::GetNumberOfSamples() const
```

AST · строки 36–36

```
36 Возвращает NumSamples
```

<a id="sym-405731"></a>

## IAbcObject::IsConstant

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcObject.h, строка 37 · function

```
bool IAbcObject::IsConstant() const
```

AST · строки 37–37

```
37 Возвращает bConstant
```

<a id="sym-405732"></a>

## IAbcObject::GetMatrix

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcObject.h, строка 39 · function

```
FMatrix IAbcObject::GetMatrix(const int32 FrameIndex) const
```

AST · строки 39–39

```
39 Возвращает FMatrix::Identity
```

<a id="sym-405733"></a>

## IAbcObject::SetFrameAndTime

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcObject.h, строка 40 · prototype

```
void IAbcObject::SetFrameAndTime(const float InTime,const int32 FrameIndex,const EFrameReadFlags InFlags,const int32 TargetIndex=INDEX_NONE)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-405734"></a>

## IAbcObject::HasConstantTransform

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcObject.h, строка 41 · prototype

```
bool IAbcObject::HasConstantTransform() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-405735"></a>

## IAbcObject::ReadFirstFrame

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcObject.h, строка 42 · prototype

```
bool IAbcObject::ReadFirstFrame(const float InTime,const int32 FrameIndex)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-405736"></a>

## IAbcObject::PurgeFrameData

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcObject.h, строка 43 · prototype

```
void IAbcObject::PurgeFrameData(const int32 FrameIndex)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-405737"></a>

## FAbcMeshSample::FAbcMeshSample

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcPolyMesh.h, строка 16 · function

```
FAbcMeshSample::FAbcMeshSample()
```

AST · строки 16–20

```
16 Инициализирует — : NumSmoothingGroups(0) , NumUVSets(1) , NumMaterials(0) , SampleTime(0.0f)
20 Пустое тело функции.
```

<a id="sym-405738"></a>

## FAbcMeshSample::FAbcMeshSample

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcPolyMesh.h, строка 23 · function

```
FAbcMeshSample::FAbcMeshSample(const FAbcMeshSample & InSample)
```

AST · строки 23–44

```
25 Записывает в Vertices значение InSample.Vertices
26 Записывает в Velocities значение InSample.Velocities
27 Записывает в Indices значение InSample.Indices
28 Записывает в Normals значение InSample.Normals
29 Записывает в TangentX значение InSample.TangentX
30 Записывает в TangentY значение InSample.TangentY
31 Цикл — for (uint32 UVIndex = 0; UVIndex < InSample.NumUVSets; ++UVIndex)
33   Записывает в UVs[UVIndex] значение InSample.UVs[UVIndex]
35 Записывает в Colors значение InSample.Colors
38 Записывает в MaterialIndices значение InSample.MaterialIndices
39 Записывает в SmoothingGroupIndices значение InSample.SmoothingGroupIndices
40 Записывает в NumSmoothingGroups значение InSample.NumSmoothingGroups
41 Записывает в NumMaterials значение InSample.NumMaterials
42 Записывает в SampleTime значение InSample.SampleTime
43 Записывает в NumUVSets значение InSample.NumUVSets
```

<a id="sym-405739"></a>

## FAbcMeshSample::Reset

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcPolyMesh.h, строка 46 · prototype

```
void FAbcMeshSample::Reset(const ESampleReadFlags ReadFlags)
```

[Разбор связанной реализации](symbols-0406.md#sym-405624)

<a id="sym-405740"></a>

## FAbcMeshSample::Copy

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcPolyMesh.h, строка 47 · prototype

```
void FAbcMeshSample::Copy(const FAbcMeshSample & InSample,const ESampleReadFlags ReadFlags)
```

[Разбор связанной реализации](symbols-0406.md#sym-405625)

<a id="sym-405741"></a>

## FAbcMeshSample::Copy

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcPolyMesh.h, строка 48 · prototype

```
void FAbcMeshSample::Copy(const FAbcMeshSample * InSample,const ESampleReadFlags ReadFlags)
```

[Разбор связанной реализации](symbols-0406.md#sym-405626)

<a id="sym-405742"></a>

## FAbcPolyMesh::FAbcPolyMesh

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcPolyMesh.h, строка 80 · prototype

```
UE_API FAbcPolyMesh::FAbcPolyMesh(const Alembic::AbcGeom::IPolyMesh & InPolyMesh,const FAbcFile * InFile,IAbcObject * InParent=nullptr)
```

[Разбор связанной реализации](symbols-0406.md#sym-405612)

<a id="sym-405743"></a>

## FAbcPolyMesh::~FAbcPolyMesh

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcPolyMesh.h, строка 81 · prototype

```
FAbcPolyMesh::~FAbcPolyMesh()
```

Явное объявление · строки 81–81

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-405744"></a>

## FAbcPolyMesh::ReadFirstFrame

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcPolyMesh.h, строка 84 · prototype

```
UE_API bool FAbcPolyMesh::ReadFirstFrame(const float InTime,const int32 FrameIndex)
```

[Разбор связанной реализации](symbols-0406.md#sym-405613)

Комментарий исходника

```
Begin IAbcObject overrides
```

<a id="sym-405745"></a>

## FAbcPolyMesh::SetFrameAndTime

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcPolyMesh.h, строка 85 · prototype

```
UE_API void FAbcPolyMesh::SetFrameAndTime(const float InTime,const int32 FrameIndex,const EFrameReadFlags InFlags,const int32 TargetIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0406.md#sym-405615)

<a id="sym-405746"></a>

## FAbcPolyMesh::GetMatrix

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcPolyMesh.h, строка 86 · prototype

```
UE_API FMatrix FAbcPolyMesh::GetMatrix(const int32 FrameIndex) const
```

[Разбор связанной реализации](symbols-0406.md#sym-405616)

<a id="sym-405747"></a>

## FAbcPolyMesh::HasConstantTransform

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcPolyMesh.h, строка 87 · prototype

```
UE_API bool FAbcPolyMesh::HasConstantTransform() const
```

[Разбор связанной реализации](symbols-0406.md#sym-405617)

<a id="sym-405748"></a>

## FAbcPolyMesh::PurgeFrameData

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcPolyMesh.h, строка 88 · prototype

```
UE_API void FAbcPolyMesh::PurgeFrameData(const int32 FrameIndex)
```

[Разбор связанной реализации](symbols-0406.md#sym-405618)

<a id="sym-405749"></a>

## FAbcPolyMesh::GetSample

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcPolyMesh.h, строка 92 · prototype

```
UE_API const FAbcMeshSample * FAbcPolyMesh::GetSample(const int32 FrameIndex) const
```

[Разбор связанной реализации](symbols-0406.md#sym-405619)

Комментарий исходника

```
Returns sample for the given frame index (if it is part of the resident samples)
```

<a id="sym-405750"></a>

## FAbcPolyMesh::GetFirstSample

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcPolyMesh.h, строка 94 · prototype

```
UE_API const FAbcMeshSample * FAbcPolyMesh::GetFirstSample() const
```

[Разбор связанной реализации](symbols-0406.md#sym-405620)

Комментарий исходника

```
Returns the first sample available for this object
```

<a id="sym-405751"></a>

## FAbcPolyMesh::GetTransformedFirstSample

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcPolyMesh.h, строка 96 · prototype

```
UE_API const FAbcMeshSample * FAbcPolyMesh::GetTransformedFirstSample() const
```

[Разбор связанной реализации](symbols-0406.md#sym-405621)

Комментарий исходника

```
Returns the first sample available for this object transformed by first available matrix
```

<a id="sym-405752"></a>

## FAbcPolyMesh::GetSampleReadFlags

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcPolyMesh.h, строка 98 · prototype

```
UE_API ESampleReadFlags FAbcPolyMesh::GetSampleReadFlags() const
```

[Разбор связанной реализации](symbols-0406.md#sym-405622)

Комментарий исходника

```
Returns the value of the bitmask used for skipping constant vertex attributes while reading samples
```

<a id="sym-405753"></a>

## FAbcPolyMesh::GetVisibility

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcPolyMesh.h, строка 100 · prototype

```
UE_API const bool FAbcPolyMesh::GetVisibility(const int32 FrameIndex) const
```

[Разбор связанной реализации](symbols-0406.md#sym-405623)

Комментарий исходника

```
Returns the visibility value (true = visible, false = hidden) for the given frame index  (if it is part of the resident samples)
```

<a id="sym-405754"></a>

## FAbcPolyMesh::CalculateNormalsForSample

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcPolyMesh.h, строка 120 · prototype

```
UE_API void FAbcPolyMesh::CalculateNormalsForSample(FAbcMeshSample * Sample)
```

[Разбор связанной реализации](symbols-0406.md#sym-405614)

Комментарий исходника

```
Calculate normals for sample according to available data and user settings
```

<a id="sym-405755"></a>

## FAbcTransform::FAbcTransform

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcTransform.h, строка 12 · prototype

```
UE_API FAbcTransform::FAbcTransform(const Alembic::AbcGeom::IXform & InTransform,const FAbcFile * InFile,IAbcObject * InParent=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-405756"></a>

## FAbcTransform::~FAbcTransform

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcTransform.h, строка 13 · prototype

```
FAbcTransform::~FAbcTransform()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-405757"></a>

## FAbcTransform::ReadFirstFrame

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcTransform.h, строка 16 · prototype

```
UE_API bool FAbcTransform::ReadFirstFrame(const float InTime,const int32 FrameIndex)
```

[Разбор связанной реализации](symbols-0406.md#sym-405628)

Комментарий исходника

```
Begin IAbcObject overrides
```

<a id="sym-405758"></a>

## FAbcTransform::SetFrameAndTime

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcTransform.h, строка 17 · prototype

```
UE_API void FAbcTransform::SetFrameAndTime(const float InTime,const int32 FrameIndex,const EFrameReadFlags InFlags,const int32 TargetIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0406.md#sym-405629)

<a id="sym-405759"></a>

## FAbcTransform::GetMatrix

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcTransform.h, строка 18 · prototype

```
UE_API FMatrix FAbcTransform::GetMatrix(const int32 FrameIndex) const
```

[Разбор связанной реализации](symbols-0406.md#sym-405630)

<a id="sym-405760"></a>

## FAbcTransform::HasConstantTransform

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcTransform.h, строка 19 · prototype

```
UE_API bool FAbcTransform::HasConstantTransform() const
```

[Разбор связанной реализации](symbols-0406.md#sym-405631)

<a id="sym-405761"></a>

## FAbcTransform::PurgeFrameData

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcTransform.h, строка 20 · prototype

```
UE_API void FAbcTransform::PurgeFrameData(const int32 FrameIndex)
```

[Разбор связанной реализации](symbols-0406.md#sym-405632)

<a id="sym-405762"></a>

## FAbcUtilities::GetFrameMeshData

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcUtilities.h, строка 20 · prototype

```
UE_API void FAbcUtilities::GetFrameMeshData(FAbcFile & AbcFile,int32 FrameIndex,FGeometryCacheMeshData & OutMeshData,int32 ConcurrencyIndex=0)
```

[Разбор связанной реализации](symbols-0406.md#sym-405633)

Комментарий исходника

```
Populates a FGeometryCacheMeshData instance (with merged meshes) for the given frame of an Alembic 
 with ConcurrencyIndex used as the concurrent read index
```

<a id="sym-405763"></a>

## FAbcUtilities::SetupGeometryCacheMaterials

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AbcUtilities.h, строка 23 · prototype

```
UE_API void FAbcUtilities::SetupGeometryCacheMaterials(FAbcFile & AbcFile,class UGeometryCache * GeometryCache,UObject * Package)
```

[Разбор связанной реализации](symbols-0406.md#sym-405634)

Комментарий исходника

```
Sets up materials from an AbcFile to a GeometryCache and moves them into the given package
```

<a id="sym-405764"></a>

## IAlembicLibraryModule::Get

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AlembicLibraryModule.h, строка 16 · function

```
IAlembicLibraryModule & IAlembicLibraryModule::Get()
```

Границы Ctags · строки 16–19

```
18 Возвращает FModuleManager::LoadModuleChecked< IAlembicLibraryModule >("AlembicLibrary")
```

<a id="sym-405765"></a>

## IAlembicLibraryModule::IsAvailable

Plugins/Importers/AlembicImporter/Source/AlembicLibrary/Public/AlembicLibraryModule.h, строка 26 · function

```
bool IAlembicLibraryModule::IsAvailable()
```

AST · строки 26–29

```
28 Возвращает FModuleManager::Get().IsModuleLoaded("AlembicLibrary")
```

<a id="sym-405766"></a>

## UGeometryCacheTrackUsd::UGeometryCacheTrackUsd

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Private/GeometryCacheTrackUSD.cpp, строка 24 · function

```
UGeometryCacheTrackUsd::UGeometryCacheTrackUsd()
```

AST · строки 24–29

```
25 Инициализирует — : FramesPerSecond(24.0) , StartFrameIndex(0) , EndFrameIndex(0)
28 Пустое тело функции.
```

<a id="sym-405767"></a>

## UGeometryCacheTrackUsd::BeginDestroy

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Private/GeometryCacheTrackUSD.cpp, строка 31 · function

```
void UGeometryCacheTrackUsd::BeginDestroy()
```

AST · строки 31–39

```
33 Вызывает UnloadUsdStage()
35 Вызывает UnregisterStream()
36 Вызывает UsdStream.Reset()
38 Вызывает Super::BeginDestroy()
```

<a id="sym-405768"></a>

## UGeometryCacheTrackUsd::GetResourceSizeEx

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Private/GeometryCacheTrackUSD.cpp, строка 41 · function

```
void UGeometryCacheTrackUsd::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 41–52

```
43 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
49 Вызывает MeshData.GetResourceSizeEx(CumulativeResourceSize)
51 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(SampleInfos.GetAllocatedSize())
```

<a id="sym-405769"></a>

## UGeometryCacheTrackUsd::UpdateMeshData

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Private/GeometryCacheTrackUSD.cpp, строка 54 · function

```
const bool UGeometryCacheTrackUsd::UpdateMeshData(const float Time,const bool bLooping,int32 & InOutMeshSampleIndex,FGeometryCacheMeshData * & OutMeshData)
```

AST · строки 54–75

```
61 Объявляет — const int32 SampleIndex = FindSampleIndexFromTime(Time, bLooping);
65 Если (InOutMeshSampleIndex == -1 || SampleIndex != InOutMeshSampleIndex)
67   Если (GetMeshData(SampleIndex, MeshData))
69     Записывает в OutMeshData значение &MeshData
70     Записывает в InOutMeshSampleIndex значение SampleIndex
71     Возвращает true
74 Возвращает false
```

<a id="sym-405770"></a>

## UGeometryCacheTrackUsd::UpdateBoundsData

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Private/GeometryCacheTrackUSD.cpp, строка 77 · function

```
const bool UGeometryCacheTrackUsd::UpdateBoundsData(const float Time,const bool bLooping,const bool bIsPlayingBackward,int32 & InOutBoundsSampleIndex,FBox & OutBounds)
```

AST · строки 77–95

```
85 Объявляет — const int32 SampleIndex = FindSampleIndexFromTime(Time, bLooping);
87 Объявляет — const FGeometryCacheTrackSampleInfo& SampledInfo = GetSampleInfo(SampleIndex);
88 Если (InOutBoundsSampleIndex != SampleIndex)
90   Записывает в OutBounds значение SampledInfo.BoundingBox
91   Записывает в InOutBoundsSampleIndex значение SampleIndex
92   Возвращает true
94 Возвращает false
```

<a id="sym-405771"></a>

## UGeometryCacheTrackUsd::FindSampleIndexFromTime

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Private/GeometryCacheTrackUSD.cpp, строка 97 · function

```
const int32 UGeometryCacheTrackUsd::FindSampleIndexFromTime(const float Time,const bool bLooping) const
```

AST · строки 97–110

```
100 Объявляет — float SampleTime = Time;
101 Если (bLooping)
103   Записывает в SampleTime значение GeometyCacheHelpers::WrapAnimationTime(Time, Duration)
106 Объявляет — int32 FrameIndex = FMath::FloorToInt(Time * FramesPerSecond);
109 Возвращает FMath::Clamp(FrameIndex + StartFrameIndex, StartFrameIndex, EndFrameIndex - 1)
```

<a id="sym-405772"></a>

## UGeometryCacheTrackUsd::GetTimeFromSampleIndex

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Private/GeometryCacheTrackUSD.cpp, строка 112 · function

```
float UGeometryCacheTrackUsd::GetTimeFromSampleIndex(int32 SampleIndex) const
```

AST · строки 112–116

```
115 Возвращает float((SampleIndex - StartFrameIndex) / FramesPerSecond)
```

<a id="sym-405773"></a>

## UGeometryCacheTrackUsd::GetFractionalFrameIndexFromTime

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Private/GeometryCacheTrackUSD.cpp, строка 118 · function

```
void UGeometryCacheTrackUsd::GetFractionalFrameIndexFromTime(const float Time,const bool bLooping,int & OutFrameIndex,float & OutFraction) const
```

AST · строки 118–132

```
120 Записывает в OutFrameIndex значение FindSampleIndexFromTime(Time, bLooping)
122 Объявляет — float AdjustedTime = Time;
123 Если (bLooping)
125   Записывает в AdjustedTime значение GeometyCacheHelpers::WrapAnimationTime(Time, Duration)
128 Объявляет — const float FrameIndexTime = (OutFrameIndex - StartFrameIndex) / FramesPerSecond;
129 Записывает в OutFraction значение float((AdjustedTime - FrameIndexTime) * FramesPerSecond)
131 Записывает в OutFraction значение FMath::Clamp(OutFraction, 0.0f, 1.0f)
```

<a id="sym-405774"></a>

## UGeometryCacheTrackUsd::GetSampleInfo

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Private/GeometryCacheTrackUSD.cpp, строка 134 · function

```
const FGeometryCacheTrackSampleInfo & UGeometryCacheTrackUsd::GetSampleInfo(float Time,bool bLooping)
```

Границы Ctags · строки 134–138

```
136 Объявляет — const int32 SampleIndex = FindSampleIndexFromTime(Time, bLooping);
137 Возвращает GetSampleInfo(SampleIndex)
```

<a id="sym-405775"></a>

## UGeometryCacheTrackUsd::GetSampleInfo

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Private/GeometryCacheTrackUSD.cpp, строка 140 · function

```
const FGeometryCacheTrackSampleInfo & UGeometryCacheTrackUsd::GetSampleInfo(int32 SampleIndex)
```

Границы Ctags · строки 140–188

```
142 Если (SampleIndex < 0)
144   Возвращает FGeometryCacheTrackSampleInfo::EmptySampleInfo
147 Если (SampleInfos.Num() == 0)
149   Если (Duration > 0.f)
151     Объявляет — const int32 NumFrames = EndFrameIndex - StartFrameIndex + 1;
152     Вызывает SampleInfos.SetNum(NumFrames)
154   Иначе
156     Возвращает FGeometryCacheTrackSampleInfo::EmptySampleInfo
161 Объявляет — const int32 SampleInfoIndex = SampleIndex - StartFrameIndex;
163 Объявляет — FGeometryCacheTrackSampleInfo& CurrentSampleInfo = SampleInfos[SampleInfoIndex];
165 Если (CurrentSampleInfo.SampleTime == 0.0f && CurrentSampleInfo.NumVertices == 0 && CurrentSampleInfo.NumIndices == 0)
167   Объявляет — FGeometryCacheMeshData TempMeshData;
168   Если (GetMeshData(SampleIndex, TempMeshData))
170     Объявляет — float Time = GetTimeFromSampleIndex(SampleIndex);
171     Записывает в CurrentSampleInfo значение FGeometryCacheTrackSampleInfo( Time, (FBox)TempMeshData.BoundingBox, TempMeshData.Positions.Num(), TempMeshData.Indices.Num() )
178   Иначе
183     Вызывает CurrentSampleInfo.BoundingBox.Init()
187 Возвращает CurrentSampleInfo
```

<a id="sym-405776"></a>

## UGeometryCacheTrackUsd::GetMeshDataAtTime

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Private/GeometryCacheTrackUSD.cpp, строка 190 · function

```
bool UGeometryCacheTrackUsd::GetMeshDataAtTime(float Time,FGeometryCacheMeshData & OutMeshData)
```

AST · строки 190–195

```
192 Объявляет — const bool bLooping = true;
193 Объявляет — const int32 SampleIndex = FindSampleIndexFromTime(Time, bLooping);
194 Возвращает GetMeshData(SampleIndex, OutMeshData)
```

<a id="sym-405777"></a>

## UGeometryCacheTrackUsd::GetMeshDataAtSampleIndex

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Private/GeometryCacheTrackUSD.cpp, строка 197 · function

```
bool UGeometryCacheTrackUsd::GetMeshDataAtSampleIndex(int32 SampleIndex,FGeometryCacheMeshData & OutMeshData)
```

Возвращает результат GetMeshData с аргументами SampleIndex, OutMeshData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–200

```
199 Возвращает GetMeshData(SampleIndex, OutMeshData)
```

<a id="sym-405778"></a>

## UGeometryCacheTrackUsd::GetMeshData

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Private/GeometryCacheTrackUSD.cpp, строка 202 · function

```
bool UGeometryCacheTrackUsd::GetMeshData(int32 SampleIndex,FGeometryCacheMeshData & OutMeshData)
```

AST · строки 202–209

```
204 Если (IGeometryCacheStreamer::Get().IsTrackRegistered(this))
206   Возвращает IGeometryCacheStreamer::Get().TryGetFrameData(this, SampleIndex, OutMeshData)
208 Возвращает false
```

<a id="sym-405779"></a>

## UGeometryCacheTrackUsd::LoadUsdStage

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Private/GeometryCacheTrackUSD.cpp, строка 211 · function

```
bool UGeometryCacheTrackUsd::LoadUsdStage()
```

AST · строки 211–250

```
213 Если (CurrentStagePinned)
216   Возвращает true
219 Если (CurrentStageWeak)
222   Записывает в CurrentStagePinned значение CurrentStageWeak
223   Возвращает true
225 Иначе
225   Если (!StageRootLayerPath.IsEmpty())
227     Вызывает USD_LOG_WARNING( TEXT("UGeometryCacheTrackUsd is reopening the stage '%s' to stream in frames for the geometry cache generated for prim '%s'"), *StageRootLayerPath, *PrimPath )
242     Объявляет — const bool bUseStageCache = false;
243     Записывает в CurrentStagePinned значение UnrealUSDWrapper::OpenStage(*StageRootLayerPath, EUsdInitialLoadSet::LoadAll, bUseStageCache)
244     Записывает в CurrentStageWeak значение CurrentStagePinned
245     Возвращает true
248 Вызывает USD_LOG_WARNING(TEXT("UGeometryCacheTrackUsd track failed to access USD stage to stream requested frames"))
249 Возвращает false
```

<a id="sym-405780"></a>

## UGeometryCacheTrackUsd::UnloadUsdStage

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Private/GeometryCacheTrackUSD.cpp, строка 252 · function

```
void UGeometryCacheTrackUsd::UnloadUsdStage()
```

AST · строки 252–255

```
254 Записывает в CurrentStagePinned значение UE::FUsdStage()
```

<a id="sym-405781"></a>

## UGeometryCacheTrackUsd::Initialize

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Private/GeometryCacheTrackUSD.cpp, строка 257 · function

```
void UGeometryCacheTrackUsd::Initialize(const UE::FUsdStage & InStage,const FString & InPrimPath,int32 InStartFrameIndex,int32 InEndFrameIndex,FReadUsdMeshFunction InReadFunc)
```

AST · строки 257–284

```
265 Записывает в CurrentStagePinned значение InStage
266 Записывает в CurrentStageWeak значение CurrentStagePinned
267 Записывает в StageRootLayerPath значение CurrentStagePinned ? CurrentStagePinned.GetRootLayer().GetRealPath() : FString()
269 Записывает в PrimPath значение InPrimPath
270 Записывает в StartFrameIndex значение InStartFrameIndex
271 Записывает в EndFrameIndex значение InEndFrameIndex
272 Записывает в FramesPerSecond значение CurrentStagePinned.GetTimeCodesPerSecond()
274 Если (FramesPerSecond == 0)
276   Вызывает USD_LOG_WARNING(TEXT("Invalid USD GeometryCache FPS detected. Falling back to 1 FPS"))
277   Записывает в FramesPerSecond значение 1
280 Объявляет — const int32 NumFrames = EndFrameIndex - StartFrameIndex + 1;
281 Записывает в Duration значение NumFrames / FramesPerSecond
283 Вызывает UsdStream.Reset(new FGeometryCacheUsdStream(this, InReadFunc))
```

<a id="sym-405782"></a>

## UGeometryCacheTrackUsd::UpdateTime

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Private/GeometryCacheTrackUSD.cpp, строка 286 · function

```
void UGeometryCacheTrackUsd::UpdateTime(float Time,bool bLooping)
```

AST · строки 286–293

```
288 Если (UsdStream)
290   Объявляет — int32 FrameIndex = FindSampleIndexFromTime(Time, bLooping);
291   Вызывает UsdStream->UpdateCurrentFrameIndex(FrameIndex)
```

<a id="sym-405783"></a>

## UGeometryCacheTrackUsd::RegisterStream

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Private/GeometryCacheTrackUSD.cpp, строка 295 · function

```
void UGeometryCacheTrackUsd::RegisterStream()
```

AST · строки 295–306

```
297 Если (UsdStream)
299   Объявляет — const bool bNeedPrefetch = !IGeometryCacheStreamer::Get().IsTrackRegistered(this);
300   Вызывает IGeometryCacheStreamer::Get().RegisterTrack(this, UsdStream.Get())
301   Если (bNeedPrefetch)
303     Вызывает UsdStream->Prefetch(StartFrameIndex)
```

<a id="sym-405784"></a>

## UGeometryCacheTrackUsd::UnregisterStream

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Private/GeometryCacheTrackUSD.cpp, строка 308 · function

```
void UGeometryCacheTrackUsd::UnregisterStream()
```

AST · строки 308–311

```
310 Вызывает IGeometryCacheStreamer::Get().UnregisterTrack(this)
```

<a id="sym-405785"></a>

## UGeometryCacheUsdComponent::CreateSceneProxy

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Private/GeometryCacheUSDComponent.cpp, строка 11 · function

```
FPrimitiveSceneProxy * UGeometryCacheUsdComponent::CreateSceneProxy()
```

AST · строки 11–14

```
13 Возвращает new FGeometryCacheUsdSceneProxy(this)
```

<a id="sym-405786"></a>

## UGeometryCacheUsdComponent::PostDuplicate

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Private/GeometryCacheUSDComponent.cpp, строка 16 · function

```
void UGeometryCacheUsdComponent::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 16–24

```
18 Вызывает Super::PostDuplicate(bDuplicateForPIE)
21 Записывает в PlayDirection значение 1.f
23 Вызывает SetupTrackData()
```

<a id="sym-405787"></a>

## UGeometryCacheUsdComponent::OnRegister

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Private/GeometryCacheUSDComponent.cpp, строка 26 · function

```
void UGeometryCacheUsdComponent::OnRegister()
```

AST · строки 26–40

```
28 Если (GeometryCache != nullptr)
30   Перебор — for (UGeometryCacheTrack* Track : GeometryCache->Tracks)
32     Если (UGeometryCacheTrackUsd* UsdTrack = Cast<UGeometryCacheTrackUsd>(Track))
34       Вызывает UsdTrack->RegisterStream()
39 Вызывает UGeometryCacheComponent::OnRegister()
```

<a id="sym-405788"></a>

## UGeometryCacheUsdComponent::OnUnregister

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Private/GeometryCacheUSDComponent.cpp, строка 42 · function

```
void UGeometryCacheUsdComponent::OnUnregister()
```

AST · строки 42–56

```
44 Если (GeometryCache != nullptr)
46   Перебор — for (UGeometryCacheTrack* Track : GeometryCache->Tracks)
48     Если (UGeometryCacheTrackUsd* UsdTrack = Cast<UGeometryCacheTrackUsd>(Track))
50       Вызывает UsdTrack->UnregisterStream()
55 Вызывает UGeometryCacheComponent::OnUnregister()
```

<a id="sym-405789"></a>

## IMPLEMENT_MODULE

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Private/GeometryCacheUSDModule.cpp, строка 10 · prototype

```
IMPLEMENT_MODULE(FGeometryCacheUsdModule,GeometryCacheUSD)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-405790"></a>

## __anone694f3890102

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Private/GeometryCacheUSDSceneProxy.cpp, строка 12 · function

```
__anone694f3890102()
```

Лямбда AST · строки 12–14

```
11 Захват лямбды — [this]
13 Возвращает new FGeomCacheTrackUsdProxy(GetScene().GetFeatureLevel())
```

<a id="sym-405791"></a>

## FGeometryCacheUsdSceneProxy::FGeometryCacheUsdSceneProxy

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Private/GeometryCacheUSDSceneProxy.cpp, строка 8 · function

```
FGeometryCacheUsdSceneProxy::FGeometryCacheUsdSceneProxy(UGeometryCacheUsdComponent * Component)
```

AST · строки 8–17

```
9 Инициализирует — : FGeometryCacheSceneProxy( Component, [this]() { return new FGeomCacheTrackUsdProxy(GetScene().GetFeatureLevel()); } )
16 Пустое тело функции.
```

<a id="sym-405792"></a>

## FGeomCacheTrackUsdProxy::UpdateMeshData

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Private/GeometryCacheUSDSceneProxy.cpp, строка 19 · function

```
bool FGeomCacheTrackUsdProxy::UpdateMeshData(float Time,bool bLooping,int32 & InOutMeshSampleIndex,FGeometryCacheMeshData & OutMeshData)
```

AST · строки 19–34

```
21 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FGeomCacheTrackUsdProxy::UpdateMeshData)
23 Если (UGeometryCacheTrackUsd* UsdTrack = Cast<UGeometryCacheTrackUsd>(Track))
25   Объявляет — FGeometryCacheMeshData* PtrMeshData = nullptr;
26   Объявляет — bool bResult = UsdTrack->UpdateMeshData(Time, bLooping, InOutMeshSampleIndex, PtrMeshData);
27   Если (bResult)
29     Записывает в OutMeshData значение *PtrMeshData
31   Возвращает bResult
33 Возвращает FGeomCacheTrackProxy::UpdateMeshData(Time, bLooping, InOutMeshSampleIndex, OutMeshData)
```

<a id="sym-405793"></a>

## FGeomCacheTrackUsdProxy::GetMeshData

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Private/GeometryCacheUSDSceneProxy.cpp, строка 36 · function

```
bool FGeomCacheTrackUsdProxy::GetMeshData(int32 SampleIndex,FGeometryCacheMeshData & OutMeshData)
```

AST · строки 36–45

```
38 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FGeomCacheTrackUsdProxy::GetMeshData)
40 Если (UGeometryCacheTrackUsd* UsdTrack = Cast<UGeometryCacheTrackUsd>(Track))
42   Возвращает UsdTrack->GetMeshData(SampleIndex, OutMeshData)
44 Возвращает FGeomCacheTrackProxy::GetMeshData(SampleIndex, OutMeshData)
```

<a id="sym-405794"></a>

## FGeomCacheTrackUsdProxy::IsTopologyCompatible

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Private/GeometryCacheUSDSceneProxy.cpp, строка 47 · function

```
bool FGeomCacheTrackUsdProxy::IsTopologyCompatible(int32 SampleIndexA,int32 SampleIndexB)
```

AST · строки 47–59

```
49 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FGeomCacheTrackUsdProxy::IsTopologyCompatible)
51 Если (UGeometryCacheTrackUsd* UsdTrack = Cast<UGeometryCacheTrackUsd>(Track))
53   Объявляет — const int32 NumVerticesA = UsdTrack->GetSampleInfo(SampleIndexA).NumVertices;
54   Объявляет — const int32 NumVerticesB = UsdTrack->GetSampleInfo(SampleIndexB).NumVertices;
56   Возвращает NumVerticesA == NumVerticesB
58 Возвращает FGeomCacheTrackProxy::IsTopologyCompatible(SampleIndexA, SampleIndexB)
```

<a id="sym-405795"></a>

## FGeomCacheTrackUsdProxy::GetVisibilitySample

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Private/GeometryCacheUSDSceneProxy.cpp, строка 61 · function

```
const FVisibilitySample & FGeomCacheTrackUsdProxy::GetVisibilitySample(float Time,const bool bLooping) const
```

Границы Ctags · строки 61–69

```
63 Если (UGeometryCacheTrackUsd* UsdTrack = Cast<UGeometryCacheTrackUsd>(Track))
66   Возвращает FVisibilitySample::VisibleSample
68 Возвращает FGeomCacheTrackProxy::GetVisibilitySample(Time, bLooping)
```

<a id="sym-405796"></a>

## FGeomCacheTrackUsdProxy::FindSampleIndexesFromTime

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Private/GeometryCacheUSDSceneProxy.cpp, строка 71 · function

```
void FGeomCacheTrackUsdProxy::FindSampleIndexesFromTime(float Time,bool bLooping,bool bIsPlayingBackwards,int32 & OutFrameIndex,int32 & OutNextFrameIndex,float & InInterpolationFactor)
```

AST · строки 71–98

```
80 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FGeomCacheTrackUsdProxy::FindSampleIndexesFromTime)
82 Если (UGeometryCacheTrackUsd* UsdTrack = Cast<UGeometryCacheTrackUsd>(Track))
84   Вызывает UsdTrack->GetFractionalFrameIndexFromTime(Time, bLooping, OutFrameIndex, InInterpolationFactor)
85   Записывает в OutNextFrameIndex значение OutFrameIndex + 1
88   Если (bIsPlayingBackwards)
90     Вызывает Swap(OutFrameIndex, OutNextFrameIndex)
91     Записывает в InInterpolationFactor значение 1.0f - InInterpolationFactor
94 Иначе
96   Вызывает FGeomCacheTrackProxy::FindSampleIndexesFromTime(Time, bLooping, bIsPlayingBackwards, OutFrameIndex, OutNextFrameIndex, InInterpolationFactor)
```

<a id="sym-405797"></a>

## FUsdStreamDDCUtils::GetUsdStreamDerivedDataVersion

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Private/GeometryCacheUSDStream.cpp, строка 33 · function

```
const FString & FUsdStreamDDCUtils::GetUsdStreamDerivedDataVersion()
```

Границы Ctags · строки 33–37

```
35 Объявляет — static FString CachedVersionString(USDSTREAM_DERIVED_DATA_VERSION);
36 Возвращает CachedVersionString
```

<a id="sym-405798"></a>

## FUsdStreamDDCUtils::BuildDerivedDataKey

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Private/GeometryCacheUSDStream.cpp, строка 39 · function

```
FString FUsdStreamDDCUtils::BuildDerivedDataKey(const FString & KeySuffix)
```

AST · строки 39–42

```
41 Возвращает FDerivedDataCacheInterface::BuildCacheKey(TEXT("USDSTREAM_"), *GetUsdStreamDerivedDataVersion(), *KeySuffix)
```

<a id="sym-405799"></a>

## FUsdStreamDDCUtils::GetUsdStreamDDCKey

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Private/GeometryCacheUSDStream.cpp, строка 46 · function

```
FString FUsdStreamDDCUtils::GetUsdStreamDDCKey(const UE::FUsdStage & Stage,const FString & PrimPath,int32 FrameIndex,const UsdToUnreal::FUsdMeshConversionOptions & MeshConversionOptions)
```

AST · строки 46–79

```
53 Объявляет — FString Hash;
55 Объявляет — FMD5 MD5;
57 Вызывает UsdUtils::HashGeomMeshPrim(Stage, PrimPath, FrameIndex, MD5)
65 Вызывает MD5.Update((uint8*)&MeshConversionOptions.SubdivisionLevel, sizeof(MeshConversionOptions.SubdivisionLevel))
66 Вызывает MD5.Update((uint8*)&MeshConversionOptions.PurposesToLoad, sizeof(MeshConversionOptions.PurposesToLoad))
67 Вызывает MD5.Update((uint8*)&MeshConversionOptions.bMergeIdenticalMaterialSlots, sizeof(MeshConversionOptions.bMergeIdenticalMaterialSlots))
69 Объявляет — uint8 Digest[16];
70 Вызывает MD5.Final(Digest)
72 Цикл — for (int32 i = 0; i < 16; ++i)
74   Обновляет Hash операцией += с FString::Printf(TEXT("%02x"), Digest[i])
78 Возвращает BuildDerivedDataKey(Hash)
```

<a id="sym-405800"></a>

## FGeometryCacheUsdStream::FGeometryCacheUsdStream

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Private/GeometryCacheUSDStream.cpp, строка 83 · function

```
FGeometryCacheUsdStream::FGeometryCacheUsdStream(UGeometryCacheTrackUsd * InUsdTrack,FReadUsdMeshFunction InReadFunc)
```

AST · строки 83–98

```
84 Инициализирует — : FGeometryCacheStreamBase( kUsdReadConcurrency, FGeometryCacheStreamDetails{ InUsdTrack->EndFrameIndex - InUsdTrack->StartFrameIndex + 1, float((InUsdTrack->EndFrameIndex - InUsdTrack->StartFrameIndex + 1) / InUsdTrack->FramesPerSecond), float(1.0f / InUsdTrack->FramesPerSecond), InUsdTrack->StartFrameIndex, InUsdTrack->EndFrameIndex } ) , UsdTrack(InUsdTrack) , ReadFunc(InReadFunc) , bReadyForRead(false)
97 Пустое тело функции.
```

<a id="sym-405801"></a>

## FGeometryCacheUsdStream::GetFrameData

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Private/GeometryCacheUSDStream.cpp, строка 100 · function

```
bool FGeometryCacheUsdStream::GetFrameData(int32 FrameIndex,FGeometryCacheMeshData & OutMeshData)
```

AST · строки 100–121

```
102 Если (!FGeometryCacheStreamBase::GetFrameData(FrameIndex, OutMeshData))
110   Если (IsInGameThread())
112     Вызывает LoadFrameData(FrameIndex)
113     Возвращает FGeometryCacheStreamBase::GetFrameData(FrameIndex, OutMeshData)
115   Иначе
117     Возвращает false
120 Возвращает true
```

<a id="sym-405802"></a>

## FGeometryCacheUsdStream::UpdateRequestStatus

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Private/GeometryCacheUSDStream.cpp, строка 123 · function

```
void FGeometryCacheUsdStream::UpdateRequestStatus(TArray<int32> & OutFramesCompleted)
```

AST · строки 123–134

```
125 Вызывает FGeometryCacheStreamBase::UpdateRequestStatus(OutFramesCompleted)
129 Если (FramesNeeded.Num() == 0 && FramesRequested.Num() == 0 && UsdTrack && UsdTrack->CurrentStagePinned)
131   Вызывает UsdTrack->UnloadUsdStage()
132   Записывает в bReadyForRead значение false
```

<a id="sym-405803"></a>

## FGeometryCacheUsdStream::PrepareRead

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Private/GeometryCacheUSDStream.cpp, строка 136 · function

```
void FGeometryCacheUsdStream::PrepareRead()
```

AST · строки 136–143

```
139 Если (!bReadyForRead)
141   Записывает в bReadyForRead значение UsdTrack->LoadUsdStage()
```

<a id="sym-405804"></a>

## FGeometryCacheUsdStream::GetMeshData

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Private/GeometryCacheUSDStream.cpp, строка 145 · function

```
void FGeometryCacheUsdStream::GetMeshData(int32 FrameIndex,int32 ConcurrencyIndex,FGeometryCacheMeshData & OutMeshData)
```

AST с фрагментами · строки 145–194

```
147 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FGeometryCacheUsdStream::GetMeshData)
149 Если (!bReadyForRead)
151   Завершает вызов без значения
154 Ветка препроцессора — #if USE_USD_SDK
156   Если (GUsdStreamCacheInDDC)
158     Объявляет — const FString& UsdPrimPath = UsdTrack->PrimPath;
159     Объявляет — const FString DerivedDataKey = FUsdStreamDDCUtils::GetUsdStreamDDCKey( UsdTrack->CurrentStagePinned, UsdPrimPath, FrameIndex, UsdTrack->MeshConversionOptions );
166     Если (!DerivedDataKey.IsEmpty())
168       Объявляет — TArray<uint8> DerivedData;
169       Если (GetDerivedDataCacheRef().GetSynchronous(*DerivedDataKey, DerivedData, UsdPrimPath))
171         Объявляет — FMemoryReader Ar(DerivedData, /*bIsPersistent=*/true);
172         Операция — Ar << OutMeshData
174       Иначе
177         Если (ReadFunc(UsdTrack, FrameIndex, OutMeshData))
179           Объявляет — FMemoryWriter Ar(DerivedData, true);
180           Операция — Ar << OutMeshData
182           Вызывает GetDerivedDataCacheRef().Put(*DerivedDataKey, DerivedData, UsdPrimPath)
188   Фрагмент с неоднозначным синтаксисом — else
192 Вызывает ReadFunc(UsdTrack, FrameIndex, OutMeshData)
```

<a id="sym-405805"></a>

## UGeometryCacheTrackUsd::UGeometryCacheTrackUsd

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Public/GeometryCacheTrackUSD.h, строка 26 · prototype

```
UE_API UGeometryCacheTrackUsd::UGeometryCacheTrackUsd()
```

[Разбор связанной реализации](symbols-0406.md#sym-405766)

<a id="sym-405806"></a>

## UGeometryCacheTrackUsd::Initialize

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Public/GeometryCacheTrackUSD.h, строка 29 · prototype

```
UE_API void UGeometryCacheTrackUsd::Initialize(const UE::FUsdStage & InStage,const FString & InPrimPath,int32 InStartFrameIndex,int32 InEndFrameIndex,FReadUsdMeshFunction InReadFunc)
```

[Разбор связанной реализации](symbols-0406.md#sym-405781)

<a id="sym-405807"></a>

## UGeometryCacheTrackUsd::BeginDestroy

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Public/GeometryCacheTrackUSD.h, строка 38 · prototype

```
UE_API void UGeometryCacheTrackUsd::BeginDestroy()
```

[Разбор связанной реализации](symbols-0406.md#sym-405767)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-405808"></a>

## UGeometryCacheTrackUsd::GetResourceSizeEx

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Public/GeometryCacheTrackUSD.h, строка 39 · prototype

```
UE_API void UGeometryCacheTrackUsd::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-0406.md#sym-405768)

<a id="sym-405809"></a>

## UGeometryCacheTrackUsd::UpdateMeshData

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Public/GeometryCacheTrackUSD.h, строка 43 · prototype

```
UE_API const bool UGeometryCacheTrackUsd::UpdateMeshData(const float Time,const bool bLooping,int32 & InOutMeshSampleIndex,FGeometryCacheMeshData * & OutMeshData)
```

[Разбор связанной реализации](symbols-0406.md#sym-405769)

Комментарий исходника

```
~ Begin UGeometryCacheTrack Interface.
```

<a id="sym-405810"></a>

## UGeometryCacheTrackUsd::UpdateBoundsData

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Public/GeometryCacheTrackUSD.h, строка 45 · prototype

```
UE_API const bool UGeometryCacheTrackUsd::UpdateBoundsData(const float Time,const bool bLooping,const bool bIsPlayingBackward,int32 & InOutBoundsSampleIndex,FBox & OutBounds)
```

[Разбор связанной реализации](symbols-0406.md#sym-405770)

<a id="sym-405811"></a>

## UGeometryCacheTrackUsd::GetSampleInfo

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Public/GeometryCacheTrackUSD.h, строка 52 · prototype

```
UE_API const FGeometryCacheTrackSampleInfo & UGeometryCacheTrackUsd::GetSampleInfo(float Time,const bool bLooping)
```

[Разбор связанной реализации](symbols-0406.md#sym-405774)

<a id="sym-405812"></a>

## UGeometryCacheTrackUsd::GetMeshDataAtTime

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Public/GeometryCacheTrackUSD.h, строка 53 · prototype

```
UE_API bool UGeometryCacheTrackUsd::GetMeshDataAtTime(float Time,FGeometryCacheMeshData & OutMeshData)
```

[Разбор связанной реализации](symbols-0406.md#sym-405776)

<a id="sym-405813"></a>

## UGeometryCacheTrackUsd::GetMeshDataAtSampleIndex

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Public/GeometryCacheTrackUSD.h, строка 54 · prototype

```
UE_API bool UGeometryCacheTrackUsd::GetMeshDataAtSampleIndex(int32 SampleIndex,FGeometryCacheMeshData & OutMeshData)
```

[Разбор связанной реализации](symbols-0406.md#sym-405777)

<a id="sym-405814"></a>

## UGeometryCacheTrackUsd::UpdateTime

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Public/GeometryCacheTrackUSD.h, строка 55 · prototype

```
UE_API void UGeometryCacheTrackUsd::UpdateTime(float Time,bool bLooping)
```

[Разбор связанной реализации](symbols-0406.md#sym-405782)

<a id="sym-405815"></a>

## UGeometryCacheTrackUsd::FindSampleIndexFromTime

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Public/GeometryCacheTrackUSD.h, строка 58 · prototype

```
UE_API const int32 UGeometryCacheTrackUsd::FindSampleIndexFromTime(const float Time,const bool bLooping) const
```

[Разбор связанной реализации](symbols-0406.md#sym-405771)

<a id="sym-405816"></a>

## UGeometryCacheTrackUsd::GetTimeFromSampleIndex

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Public/GeometryCacheTrackUSD.h, строка 59 · prototype

```
UE_API float UGeometryCacheTrackUsd::GetTimeFromSampleIndex(int32 SampleIndex) const
```

[Разбор связанной реализации](symbols-0406.md#sym-405772)

<a id="sym-405817"></a>

## UGeometryCacheTrackUsd::GetFractionalFrameIndexFromTime

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Public/GeometryCacheTrackUSD.h, строка 60 · prototype

```
UE_API void UGeometryCacheTrackUsd::GetFractionalFrameIndexFromTime(const float Time,const bool bLooping,int & OutFrameIndex,float & OutFraction) const
```

[Разбор связанной реализации](symbols-0406.md#sym-405773)

<a id="sym-405818"></a>

## UGeometryCacheTrackUsd::GetSampleInfo

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Public/GeometryCacheTrackUSD.h, строка 62 · prototype

```
UE_API const FGeometryCacheTrackSampleInfo & UGeometryCacheTrackUsd::GetSampleInfo(int32 SampleIndex)
```

[Разбор связанной реализации](symbols-0406.md#sym-405775)

Комментарий исходника

```
GetSampleInfo version that avoids converting time to index. Prefer this version when the index is already available
```

<a id="sym-405819"></a>

## UGeometryCacheTrackUsd::GetMeshData

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Public/GeometryCacheTrackUSD.h, строка 64 · prototype

```
UE_API bool UGeometryCacheTrackUsd::GetMeshData(int32 SampleIndex,FGeometryCacheMeshData & OutMeshData)
```

[Разбор связанной реализации](symbols-0406.md#sym-405778)

<a id="sym-405820"></a>

## UGeometryCacheTrackUsd::LoadUsdStage

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Public/GeometryCacheTrackUSD.h, строка 68 · prototype

```
UE_API bool UGeometryCacheTrackUsd::LoadUsdStage()
```

[Разбор связанной реализации](symbols-0406.md#sym-405779)

Комментарий исходника

```
Upgrades our CurrentStageWeak into CurrentStagePinned, or re-opens the stage if its stale. Returns whether the stage was successfully opened or
not
```

<a id="sym-405821"></a>

## UGeometryCacheTrackUsd::UnloadUsdStage

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Public/GeometryCacheTrackUSD.h, строка 71 · prototype

```
UE_API void UGeometryCacheTrackUsd::UnloadUsdStage()
```

[Разбор связанной реализации](symbols-0406.md#sym-405780)

Комментарий исходника

```
Discards our CurrentStagePinned to release the stage
```

<a id="sym-405822"></a>

## UGeometryCacheTrackUsd::RegisterStream

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Public/GeometryCacheTrackUSD.h, строка 73 · prototype

```
UE_API void UGeometryCacheTrackUsd::RegisterStream()
```

[Разбор связанной реализации](symbols-0406.md#sym-405783)

<a id="sym-405823"></a>

## UGeometryCacheTrackUsd::UnregisterStream

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Public/GeometryCacheTrackUSD.h, строка 74 · prototype

```
UE_API void UGeometryCacheTrackUsd::UnregisterStream()
```

[Разбор связанной реализации](symbols-0406.md#sym-405784)

<a id="sym-405824"></a>

## UGeometryCacheUsdComponent::PostDuplicate

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Public/GeometryCacheUSDComponent.h, строка 22 · prototype

```
UE_API void UGeometryCacheUsdComponent::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0406.md#sym-405786)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-405825"></a>

## UGeometryCacheUsdComponent::CreateSceneProxy

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Public/GeometryCacheUSDComponent.h, строка 26 · prototype

```
UE_API FPrimitiveSceneProxy * UGeometryCacheUsdComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0406.md#sym-405785)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface.
```

<a id="sym-405826"></a>

## UGeometryCacheUsdComponent::OnRegister

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Public/GeometryCacheUSDComponent.h, строка 30 · prototype

```
UE_API void UGeometryCacheUsdComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0406.md#sym-405787)

Комментарий исходника

```
~ Begin UActorComponent Interface.
```

<a id="sym-405827"></a>

## UGeometryCacheUsdComponent::OnUnregister

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Public/GeometryCacheUSDComponent.h, строка 31 · prototype

```
UE_API void UGeometryCacheUsdComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0406.md#sym-405788)

<a id="sym-405828"></a>

## FGeometryCacheUsdSceneProxy::FGeometryCacheUsdSceneProxy

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Public/GeometryCacheUSDSceneProxy.h, строка 12 · prototype

```
FGeometryCacheUsdSceneProxy::FGeometryCacheUsdSceneProxy(class UGeometryCacheUsdComponent * Component)
```

[Разбор связанной реализации](symbols-0406.md#sym-405791)

<a id="sym-405829"></a>

## FGeomCacheTrackUsdProxy::FGeomCacheTrackUsdProxy

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Public/GeometryCacheUSDSceneProxy.h, строка 19 · function

```
FGeomCacheTrackUsdProxy::FGeomCacheTrackUsdProxy(ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 19–22

```
20 Инициализирует — : FGeomCacheTrackProxy(InFeatureLevel)
21 Пустое тело функции.
```

<a id="sym-405830"></a>

## FGeomCacheTrackUsdProxy::UpdateMeshData

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Public/GeometryCacheUSDSceneProxy.h, строка 25 · prototype

```
bool FGeomCacheTrackUsdProxy::UpdateMeshData(float Time,bool bLooping,int32 & InOutMeshSampleIndex,FGeometryCacheMeshData & OutMeshData)
```

[Разбор связанной реализации](symbols-0406.md#sym-405792)

Комментарий исходника

```
~ Begin FGeomCacheTrackProxy Interface
```

<a id="sym-405831"></a>

## FGeomCacheTrackUsdProxy::GetMeshData

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Public/GeometryCacheUSDSceneProxy.h, строка 26 · prototype

```
bool FGeomCacheTrackUsdProxy::GetMeshData(int32 SampleIndex,FGeometryCacheMeshData & OutMeshData)
```

[Разбор связанной реализации](symbols-0406.md#sym-405793)

<a id="sym-405832"></a>

## FGeomCacheTrackUsdProxy::IsTopologyCompatible

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Public/GeometryCacheUSDSceneProxy.h, строка 27 · prototype

```
bool FGeomCacheTrackUsdProxy::IsTopologyCompatible(int32 SampleIndexA,int32 SampleIndexB)
```

[Разбор связанной реализации](symbols-0406.md#sym-405794)

<a id="sym-405833"></a>

## FGeomCacheTrackUsdProxy::GetVisibilitySample

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Public/GeometryCacheUSDSceneProxy.h, строка 28 · prototype

```
const FVisibilitySample & FGeomCacheTrackUsdProxy::GetVisibilitySample(float Time,const bool bLooping) const
```

[Разбор связанной реализации](symbols-0406.md#sym-405795)

<a id="sym-405834"></a>

## FGeomCacheTrackUsdProxy::FindSampleIndexesFromTime

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Public/GeometryCacheUSDSceneProxy.h, строка 29 · prototype

```
void FGeomCacheTrackUsdProxy::FindSampleIndexesFromTime(float Time,bool bLooping,bool bIsPlayingBackwards,int32 & OutFrameIndex,int32 & OutNextFrameIndex,float & InterpolationFactor)
```

[Разбор связанной реализации](symbols-0406.md#sym-405796)

<a id="sym-405835"></a>

## FGeometryCacheUsdStream::FGeometryCacheUsdStream

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Public/GeometryCacheUSDStream.h, строка 15 · prototype

```
FGeometryCacheUsdStream::FGeometryCacheUsdStream(UGeometryCacheTrackUsd * InUsdTrack,FReadUsdMeshFunction InReadFunc)
```

[Разбор связанной реализации](symbols-0406.md#sym-405800)

<a id="sym-405836"></a>

## FGeometryCacheUsdStream::GetFrameData

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Public/GeometryCacheUSDStream.h, строка 18 · prototype

```
bool FGeometryCacheUsdStream::GetFrameData(int32 FrameIndex,FGeometryCacheMeshData & OutMeshData)
```

[Разбор связанной реализации](symbols-0406.md#sym-405801)

Комментарий исходника

```
~ Begin IGeometryCacheStream Interface
```

<a id="sym-405837"></a>

## FGeometryCacheUsdStream::UpdateRequestStatus

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Public/GeometryCacheUSDStream.h, строка 19 · prototype

```
void FGeometryCacheUsdStream::UpdateRequestStatus(TArray<int32> & OutFramesCompleted)
```

[Разбор связанной реализации](symbols-0406.md#sym-405802)

<a id="sym-405838"></a>

## FGeometryCacheUsdStream::PrepareRead

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Public/GeometryCacheUSDStream.h, строка 23 · prototype

```
void FGeometryCacheUsdStream::PrepareRead()
```

[Разбор связанной реализации](symbols-0406.md#sym-405803)

<a id="sym-405839"></a>

## FGeometryCacheUsdStream::GetMeshData

Plugins/Importers/USDImporter/Source/GeometryCacheUSD/Public/GeometryCacheUSDStream.h, строка 24 · prototype

```
void FGeometryCacheUsdStream::GetMeshData(int32 FrameIndex,int32 ConcurrencyIndex,FGeometryCacheMeshData & OutMeshData)
```

[Разбор связанной реализации](symbols-0406.md#sym-405804)

<a id="sym-405840"></a>

## UAssetDefinition_UsdAssetCache::GetAssetDisplayName

Plugins/Importers/USDImporter/Source/USDClassesEditor/Private/AssetDefinition_USDAssetCache.cpp, строка 11 · function

```
FText UAssetDefinition_UsdAssetCache::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AssetTypeActions_AssetCache", "USD Asset Cache". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает LOCTEXT("AssetTypeActions_AssetCache", "USD Asset Cache")
```

<a id="sym-405841"></a>

## UAssetDefinition_UsdAssetCache::GetAssetColor

Plugins/Importers/USDImporter/Source/USDClassesEditor/Private/AssetDefinition_USDAssetCache.cpp, строка 16 · function

```
FLinearColor UAssetDefinition_UsdAssetCache::GetAssetColor() const
```

Возвращает результат FColor с аргументами 32, 145, 208. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает FColor(32, 145, 208)
```

<a id="sym-405842"></a>

## UAssetDefinition_UsdAssetCache::GetAssetClass

Plugins/Importers/USDImporter/Source/USDClassesEditor/Private/AssetDefinition_USDAssetCache.cpp, строка 21 · function

```
TSoftClassPtr<UObject> UAssetDefinition_UsdAssetCache::GetAssetClass() const
```

Возвращает результат UUsdAssetCache3::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает UUsdAssetCache3::StaticClass()
```

<a id="sym-405843"></a>

## UAssetDefinition_UsdAssetCache::CanImport

Plugins/Importers/USDImporter/Source/USDClassesEditor/Private/AssetDefinition_USDAssetCache.cpp, строка 26 · function

```
bool UAssetDefinition_UsdAssetCache::CanImport() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–29

```
28 Возвращает false
```

<a id="sym-405844"></a>

## UAssetDefinition_UsdAssetCache::GetAssetCategories

Plugins/Importers/USDImporter/Source/USDClassesEditor/Private/AssetDefinition_USDAssetCache.cpp, строка 31 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_UsdAssetCache::GetAssetCategories() const
```

AST · строки 31–35

```
33 Объявляет — static const auto Categories = {EAssetCategoryPaths::Misc};
34 Возвращает Categories
```

<a id="sym-405845"></a>

## UAssetDefinition_UsdAssetCache::GetAssetDisplayName

Plugins/Importers/USDImporter/Source/USDClassesEditor/Private/AssetDefinition_USDAssetCache.h, строка 17 · prototype

```
FText UAssetDefinition_UsdAssetCache::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0406.md#sym-405840)

Комментарий исходника

```
UAssetDefinition Begin
```

<a id="sym-405846"></a>

## UAssetDefinition_UsdAssetCache::GetAssetColor

Plugins/Importers/USDImporter/Source/USDClassesEditor/Private/AssetDefinition_USDAssetCache.h, строка 18 · prototype

```
FLinearColor UAssetDefinition_UsdAssetCache::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0406.md#sym-405841)

<a id="sym-405847"></a>

## UAssetDefinition_UsdAssetCache::GetAssetClass

Plugins/Importers/USDImporter/Source/USDClassesEditor/Private/AssetDefinition_USDAssetCache.h, строка 19 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_UsdAssetCache::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0406.md#sym-405842)

<a id="sym-405848"></a>

## UAssetDefinition_UsdAssetCache::CanImport

Plugins/Importers/USDImporter/Source/USDClassesEditor/Private/AssetDefinition_USDAssetCache.h, строка 20 · prototype

```
bool UAssetDefinition_UsdAssetCache::CanImport() const
```

[Разбор связанной реализации](symbols-0406.md#sym-405843)

<a id="sym-405849"></a>

## UAssetDefinition_UsdAssetCache::GetAssetCategories

Plugins/Importers/USDImporter/Source/USDClassesEditor/Private/AssetDefinition_USDAssetCache.h, строка 21 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_UsdAssetCache::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0406.md#sym-405844)

<a id="sym-405850"></a>

## FUsdAssetCacheAssetEditorToolkit::Initialize

Plugins/Importers/USDImporter/Source/USDClassesEditor/Private/USDAssetCacheAssetEditorToolkit.cpp, строка 15 · function

```
void FUsdAssetCacheAssetEditorToolkit::Initialize(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UUsdAssetCache3 * InAssetCache)
```

AST · строки 15–56

```
21 Объявляет — const TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout("Standalone_AssetCacheEditor") ->AddArea( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split(FTabManager::NewSplitter() ->SetOrientation(Orient_Horizontal) ->Split(FTabManager::NewStack()->SetHideTabWell(true)->AddTab(TabId, ETabState::OpenedTab))) );
31 Записывает в AssetCache значение InAssetCache
34 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
35 Объявляет — FDetailsViewArgs DetailsViewArgs;
36 Записывает в DetailsViewArgs.bAllowSearch значение false
37 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
38 Записывает в AssetCacheEditorWidget значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
39 Вызывает AssetCacheEditorWidget->SetObject(InAssetCache)
41 Объявляет — const bool bUseSmallIcons = true;
42 Объявляет — const bool bToolbarFocusable = false;
43 Объявляет — const bool bCreateDefaultToolbar = true;
44 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
45 Вызывает FAssetEditorToolkit::InitAssetEditor( Mode, InitToolkitHost, TabId, StandaloneDefaultLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, AssetCache, bToolbarFocusable, bUseSmallIcons )
```

<a id="sym-405851"></a>

## FUsdAssetCacheAssetEditorToolkit::RegisterTabSpawners

Plugins/Importers/USDImporter/Source/USDClassesEditor/Private/USDAssetCacheAssetEditorToolkit.cpp, строка 58 · function

```
void FUsdAssetCacheAssetEditorToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 58–70

```
60 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
62 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(GetBaseToolkitName())
64 Объявляет — const FSlateIcon LayersIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.USDStage");
66 Вызывает InTabManager->RegisterTabSpawner(TabId, FOnSpawnTab::CreateSP(this, &FUsdAssetCacheAssetEditorToolkit::SpawnTab)) .SetDisplayName(GetBaseToolkitName()) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(LayersIcon)
```

<a id="sym-405852"></a>

## FUsdAssetCacheAssetEditorToolkit::UnregisterTabSpawners

Plugins/Importers/USDImporter/Source/USDClassesEditor/Private/USDAssetCacheAssetEditorToolkit.cpp, строка 72 · function

```
void FUsdAssetCacheAssetEditorToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 72–76

```
74 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
75 Вызывает InTabManager->UnregisterTabSpawner(TabId)
```

<a id="sym-405853"></a>

## FUsdAssetCacheAssetEditorToolkit::SpawnTab

Plugins/Importers/USDImporter/Source/USDClassesEditor/Private/USDAssetCacheAssetEditorToolkit.cpp, строка 78 · function

```
TSharedRef<SDockTab> FUsdAssetCacheAssetEditorToolkit::SpawnTab(const FSpawnTabArgs & Args)
```

AST · строки 78–86

```
80 Вызывает check(Args.GetTabId().TabType == TabId)
82 Объявляет — TSharedRef<SDockTab> NewDockTab = SNew(SDockTab).Label(GetBaseToolkitName()).TabColorScale(GetWorldCentricTabColorScale())[AssetCacheEditorWidget.ToSharedRef()];
85 Возвращает NewDockTab
```

<a id="sym-405854"></a>

## FUsdAssetCacheAssetEditorToolkit::AddReferencedObjects

Plugins/Importers/USDImporter/Source/USDClassesEditor/Private/USDAssetCacheAssetEditorToolkit.cpp, строка 88 · function

```
void FUsdAssetCacheAssetEditorToolkit::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами AssetCache. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает Collector.AddReferencedObject(AssetCache)
```

<a id="sym-405855"></a>

## FUsdAssetCacheAssetEditorToolkit::GetReferencerName

Plugins/Importers/USDImporter/Source/USDClassesEditor/Private/USDAssetCacheAssetEditorToolkit.cpp, строка 93 · function

```
FString FUsdAssetCacheAssetEditorToolkit::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FUsdAssetCacheAssetEditorToolkit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает TEXT("FUsdAssetCacheAssetEditorToolkit")
```

<a id="sym-405856"></a>

## FUsdAssetCacheAssetEditorToolkit::GetBaseToolkitName

Plugins/Importers/USDImporter/Source/USDClassesEditor/Private/USDAssetCacheAssetEditorToolkit.cpp, строка 98 · function

```
FText FUsdAssetCacheAssetEditorToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "USD Asset Cache Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает LOCTEXT("AppLabel", "USD Asset Cache Editor")
```

<a id="sym-405857"></a>

## FUsdAssetCacheAssetEditorToolkit::GetToolkitFName

Plugins/Importers/USDImporter/Source/USDClassesEditor/Private/USDAssetCacheAssetEditorToolkit.cpp, строка 103 · function

```
FName FUsdAssetCacheAssetEditorToolkit::GetToolkitFName() const
```

AST · строки 103–107

```
105 Объявляет — static FName Name("USD Asset Cache Editor");
106 Возвращает Name
```

<a id="sym-405858"></a>

## FUsdAssetCacheAssetEditorToolkit::GetWorldCentricTabColorScale

Plugins/Importers/USDImporter/Source/USDClassesEditor/Private/USDAssetCacheAssetEditorToolkit.cpp, строка 109 · function

```
FLinearColor FUsdAssetCacheAssetEditorToolkit::GetWorldCentricTabColorScale() const
```

AST · строки 109–112

```
111 Возвращает FLinearColor{FColor(32, 145, 208)}
```

<a id="sym-405859"></a>

## FUsdAssetCacheAssetEditorToolkit::GetWorldCentricTabPrefix

Plugins/Importers/USDImporter/Source/USDClassesEditor/Private/USDAssetCacheAssetEditorToolkit.cpp, строка 114 · function

```
FString FUsdAssetCacheAssetEditorToolkit::GetWorldCentricTabPrefix() const
```

AST · строки 114–117

```
116 Возвращает LOCTEXT("WorldCentricTabPrefix", "USD Asset Cache ").ToString()
```

<a id="sym-405860"></a>

## FUsdAssetCacheAssetEditorToolkit::Initialize

Plugins/Importers/USDImporter/Source/USDClassesEditor/Private/USDAssetCacheAssetEditorToolkit.h, строка 15 · prototype

```
void FUsdAssetCacheAssetEditorToolkit::Initialize(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UUsdAssetCache3 * InAssetCache)
```

[Разбор связанной реализации](symbols-0406.md#sym-405850)

<a id="sym-405861"></a>

## FUsdAssetCacheAssetEditorToolkit::GetBaseToolkitName

Plugins/Importers/USDImporter/Source/USDClassesEditor/Private/USDAssetCacheAssetEditorToolkit.h, строка 18 · prototype

```
FText FUsdAssetCacheAssetEditorToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0406.md#sym-405856)

<a id="sym-405862"></a>

## FUsdAssetCacheAssetEditorToolkit::GetToolkitFName

Plugins/Importers/USDImporter/Source/USDClassesEditor/Private/USDAssetCacheAssetEditorToolkit.h, строка 19 · prototype

```
FName FUsdAssetCacheAssetEditorToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0406.md#sym-405857)

<a id="sym-405863"></a>

## FUsdAssetCacheAssetEditorToolkit::GetWorldCentricTabColorScale

Plugins/Importers/USDImporter/Source/USDClassesEditor/Private/USDAssetCacheAssetEditorToolkit.h, строка 20 · prototype

```
FLinearColor FUsdAssetCacheAssetEditorToolkit::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0406.md#sym-405858)

<a id="sym-405864"></a>

## FUsdAssetCacheAssetEditorToolkit::GetWorldCentricTabPrefix

Plugins/Importers/USDImporter/Source/USDClassesEditor/Private/USDAssetCacheAssetEditorToolkit.h, строка 21 · prototype

```
FString FUsdAssetCacheAssetEditorToolkit::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0406.md#sym-405859)

<a id="sym-405865"></a>

## FUsdAssetCacheAssetEditorToolkit::RegisterTabSpawners

Plugins/Importers/USDImporter/Source/USDClassesEditor/Private/USDAssetCacheAssetEditorToolkit.h, строка 23 · prototype

```
void FUsdAssetCacheAssetEditorToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0406.md#sym-405851)

<a id="sym-405866"></a>

## FUsdAssetCacheAssetEditorToolkit::UnregisterTabSpawners

Plugins/Importers/USDImporter/Source/USDClassesEditor/Private/USDAssetCacheAssetEditorToolkit.h, строка 24 · prototype

```
void FUsdAssetCacheAssetEditorToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0406.md#sym-405852)

<a id="sym-405867"></a>

## FUsdAssetCacheAssetEditorToolkit::SpawnTab

Plugins/Importers/USDImporter/Source/USDClassesEditor/Private/USDAssetCacheAssetEditorToolkit.h, строка 26 · prototype

```
TSharedRef<SDockTab> FUsdAssetCacheAssetEditorToolkit::SpawnTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0406.md#sym-405853)

<a id="sym-405868"></a>

## FUsdAssetCacheAssetEditorToolkit::AddReferencedObjects

Plugins/Importers/USDImporter/Source/USDClassesEditor/Private/USDAssetCacheAssetEditorToolkit.h, строка 28 · prototype

```
void FUsdAssetCacheAssetEditorToolkit::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0406.md#sym-405854)

<a id="sym-405869"></a>

## FUsdAssetCacheAssetEditorToolkit::GetReferencerName

Plugins/Importers/USDImporter/Source/USDClassesEditor/Private/USDAssetCacheAssetEditorToolkit.h, строка 29 · prototype

```
FString FUsdAssetCacheAssetEditorToolkit::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0406.md#sym-405855)

<a id="sym-405870"></a>

## UUsdAssetCacheFactory::UUsdAssetCacheFactory

Plugins/Importers/USDImporter/Source/USDClassesEditor/Private/USDAssetCacheFactory.cpp, строка 9 · function

```
UUsdAssetCacheFactory::UUsdAssetCacheFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–15

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в bCreateNew значение true
13 Записывает в bEditAfterNew значение true
14 Записывает в SupportedClass значение UUsdAssetCache3::StaticClass()
```

<a id="sym-405871"></a>

## UUsdAssetCacheFactory::FactoryCreateNew

Plugins/Importers/USDImporter/Source/USDClassesEditor/Private/USDAssetCacheFactory.cpp, строка 17 · function

```
UObject * UUsdAssetCacheFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 17–27

```
26 Возвращает NewObject<UUsdAssetCache3>(InParent, Name, Flags | RF_Transactional | RF_Public | RF_Standalone)
```

<a id="sym-405872"></a>

## UUsdAssetCacheFactory::ShouldShowInNewMenu

Plugins/Importers/USDImporter/Source/USDClassesEditor/Private/USDAssetCacheFactory.cpp, строка 29 · function

```
bool UUsdAssetCacheFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–32

```
31 Возвращает true
```

<a id="sym-405873"></a>

## UUsdAssetCacheFactory::FactoryCreateNew

Plugins/Importers/USDImporter/Source/USDClassesEditor/Private/USDAssetCacheFactory.h, строка 18 · prototype

```
UObject * UUsdAssetCacheFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0406.md#sym-405871)

Комментарий исходника

```
UFactory Interface
```

<a id="sym-405874"></a>

## UUsdAssetCacheFactory::ShouldShowInNewMenu

Plugins/Importers/USDImporter/Source/USDClassesEditor/Private/USDAssetCacheFactory.h, строка 20 · prototype

```
bool UUsdAssetCacheFactory::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0406.md#sym-405872)

<a id="sym-405875"></a>

## IMPLEMENT_MODULE

Plugins/Importers/USDImporter/Source/USDClassesEditor/Private/USDClassesEditorModule.cpp, строка 13 · prototype

```
IMPLEMENT_MODULE(FUsdClassesEditorModule,USDClassesEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-405876"></a>

## UE::AnimSequenceExporterUSD::Private::SendAnalytics

Plugins/Importers/USDImporter/Source/USDExporter/Private/AnimSequenceExporterUSD.cpp, строка 36 · function

```
void UE::AnimSequenceExporterUSD::Private::SendAnalytics(UObject * Asset,UAnimSequenceExporterUSDOptions * Options,bool bAutomated,double ElapsedSeconds,double NumberOfFrames,const FString & Extension)
```

AST · строки 36–68

```
45 Если (!Asset || !FEngineAnalytics::IsAvailable())
47   Завершает вызов без значения
50 Объявляет — const FString ClassName = IUsdClassesModule::GetClassNameForAnalytics(Asset);
52 Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
53 Вызывает EventAttributes.Emplace(TEXT("AssetType"), ClassName)
55 Если (Options)
57   Вызывает UsdUtils::AddAnalyticsAttributes(*Options, EventAttributes)
60 Вызывает IUsdClassesModule::SendAnalytics( MoveTemp(EventAttributes), FString::Printf(TEXT("Export.%s"), *ClassName), bAutomated, ElapsedSeconds, NumberOfFrames, Extension )
```

<a id="sym-405877"></a>

## UAnimSequenceExporterUSD::UAnimSequenceExporterUSD

Plugins/Importers/USDImporter/Source/USDExporter/Private/AnimSequenceExporterUSD.cpp, строка 71 · function

```
UAnimSequenceExporterUSD::UAnimSequenceExporterUSD()
```

AST · строки 71–78

```
73 Ветка препроцессора — #if USE_USD_SDK
74   Вызывает UnrealUSDWrapper::AddUsdExportFileFormatDescriptions(FormatExtension, FormatDescription)
75   Записывает в SupportedClass значение UAnimSequence::StaticClass()
76   Записывает в bText значение false
```

<a id="sym-405878"></a>

## UAnimSequenceExporterUSD::ExportBinary

Plugins/Importers/USDImporter/Source/USDExporter/Private/AnimSequenceExporterUSD.cpp, строка 80 · function

```
bool UAnimSequenceExporterUSD::ExportBinary(UObject * Object,const TCHAR * Type,FArchive & Ar,FFeedbackContext * Warn,int32 FileIndex,uint32 PortFlags)
```

AST · строки 80–423

```
89 Ветка препроцессора — #if USE_USD_SDK
90   Объявляет — UAnimSequence* AnimSequence = CastChecked<UAnimSequence>(Object);
91   Если (!AnimSequence)
93     Возвращает false
96   Объявляет — FScopedUsdMessageLog UsdMessageLog;
100   Объявляет — const FString AnimSequenceFile = UExporter::CurrentFilename;
102   Объявляет — UAnimSequenceExporterUSDOptions* Options = nullptr;
103   Если (ExportTask)
105     Записывает в Options значение Cast<UAnimSequenceExporterUSDOptions>(ExportTask->Options)
107   Если (!Options)
109     Записывает в Options значение GetMutableDefault<UAnimSequenceExporterUSDOptions>()
112     Если (Options && (!ExportTask || !ExportTask->bAutomated))
114       Записывает в Options->PreviewMeshOptions.MaterialBakingOptions.TexturesDir.Path значение FPaths::Combine(FPaths::GetPath(AnimSequenceFile), TEXT("Textures"))
116       Объявляет — const bool bContinue = SUsdOptionsWindow::ShowExportOptions(*Options);
117       Если (!bContinue)
119         Возвращает false
123   Если (!Options)
125     Возвращает false
128   Если (!IUsdExporterModule::CanExportToLayer(UExporter::CurrentFilename))
130     Возвращает false
133   Объявляет — UsdUnreal::ExportUtils::FUniquePathScope UniquePathScope;
136   Записывает в ExportTask->bPrompt значение false
139   Объявляет — USkeletalMesh* SkeletalMesh = nullptr;
140   Объявляет — FString MeshAssetFile;
141   Объявляет — bool bExportAsSkeletal = true;
142   Если (Options && Options->bExportPreviewMesh)
145     Записывает в bExportAsSkeletal значение !Options->PreviewMeshOptions.bConvertSkeletalToNonSkeletal
147     Записывает в SkeletalMesh значение AnimSequence->GetPreviewMesh()
148     Объявляет — USkeleton* AnimSkeleton = SkeletalMesh ? SkeletalMesh->GetSkeleton() : nullptr;
150     Если (!AnimSkeleton && !SkeletalMesh)
152       Записывает в AnimSkeleton значение AnimSequence->GetSkeleton()
153       Записывает в SkeletalMesh значение AnimSkeleton ? AnimSkeleton->GetAssetPreviewMesh(AnimSequence) : nullptr
156     Если (AnimSkeleton && !SkeletalMesh)
158       Записывает в SkeletalMesh значение AnimSkeleton->FindCompatibleMesh()
161     Если (SkeletalMesh)
163       Объявляет — FString PathPart;
164       Объявляет — FString FilenamePart;
165       Объявляет — FString ExtensionPart;
166       Вызывает FPaths::Split(AnimSequenceFile, PathPart, FilenamePart, ExtensionPart)
167       Записывает в MeshAssetFile значение FPaths::Combine(PathPart, FilenamePart + TEXT("_SkeletalMesh.") + ExtensionPart)
169       Объявляет — USkeletalMeshExporterUSDOptions* SkeletalMeshOptions = GetMutableDefault<USkeletalMeshExporterUSDOptions>();
170       Записывает в SkeletalMeshOptions->StageOptions значение Options->StageOptions
171       Записывает в SkeletalMeshOptions->MeshAssetOptions значение Options->PreviewMeshOptions
172       Записывает в SkeletalMeshOptions->MetadataOptions значение Options->MetadataOptions
173       Записывает в SkeletalMeshOptions->bReExportIdenticalAssets значение Options->bReExportIdenticalAssets
175       Объявляет — UAssetExportTask* LevelExportTask = NewObject<UAssetExportTask>();
176       Объявляет — FGCObjectScopeGuard ExportTaskGuard(LevelExportTask);
177       Записывает в LevelExportTask->Object значение SkeletalMesh
178       Записывает в LevelExportTask->Options значение SkeletalMeshOptions
179       Записывает в LevelExportTask->Exporter значение nullptr
180       Записывает в LevelExportTask->Filename значение MeshAssetFile
181       Записывает в LevelExportTask->bSelected значение false
182       Записывает в LevelExportTask->bReplaceIdentical значение ExportTask->bReplaceIdentical
183       Записывает в LevelExportTask->bPrompt значение false
184       Записывает в LevelExportTask->bUseFileArchive значение false
185       Записывает в LevelExportTask->bWriteEmptyFiles значение false
186       Записывает в LevelExportTask->bAutomated значение true
188       Объявляет — const bool bSucceeded = UExporter::RunAssetExportTask(LevelExportTask);
189       Если (!bSucceeded)
191         Записывает в MeshAssetFile значение {}
194     Иначе
196       Вызывает USD_LOG_USERWARNING(FText::Format( NSLOCTEXT("AnimSequenceExporterUSD", "InvalidSkelMesh", "Couldn't find the skeletal mesh to export for anim sequence {0}."), FText::FromName(AnimSequence->GetFName()) ))
204   Объявляет — UE::FSdfPath SkelRootPath;
205   Объявляет — UE::FSdfPath SkelAnimPath;
206   Если (MeshAssetFile.IsEmpty() || !bExportAsSkeletal)
208     Записывает в SkelAnimPath значение UE::FSdfPath::AbsoluteRootPath().AppendChild(*UsdUtils::SanitizeUsdIdentifier(*AnimSequence->GetName()))
210   Иначе
212     Записывает в SkelRootPath значение UE::FSdfPath::AbsoluteRootPath().AppendChild(*UsdUtils::SanitizeUsdIdentifier(*SkeletalMesh->GetName()))
214     Записывает в SkelAnimPath значение SkelRootPath.AppendChild(*UsdUtils::SanitizeUsdIdentifier(*AnimSequence->GetName()))
217   Объявляет — FString AnimSequenceVersion;
218   Если (IAnimationDataModel* DataModel = AnimSequence->GetDataModel())
220     Объявляет — FSHA1 SHA1;
222     Объявляет — FGuid DataModelGuid = DataModel->GenerateGuid();
223     Вызывает SHA1.Update(reinterpret_cast<uint8*>(&DataModelGuid), sizeof(DataModelGuid))
225     Вызывает UsdUtils::HashForAnimSequenceExport(*Options, SHA1)
227     Вызывает SHA1.Final()
228     Объявляет — FSHAHash Hash;
229     Вызывает SHA1.GetHash(&Hash.Hash[0])
230     Записывает в AnimSequenceVersion значение Hash.ToString()
234   Если (FPaths::FileExists(AnimSequenceFile) && !AnimSequenceVersion.IsEmpty())
236     Если (!ExportTask->bReplaceIdentical)
238       Вызывает USD_LOG_USERINFO(FText::Format( LOCTEXT("FileAlreadyExists", "Skipping export of asset '{0}' as the target file '{1}' already exists."), FText::FromString(Object->GetPathName()), FText::FromString(UExporter::CurrentFilename) ))
243       Возвращает false
246     Иначе
246       Если (!Options->bReExportIdenticalAssets)
250         Объявляет — const bool bUseStageCache = false;
251         Объявляет — const EUsdInitialLoadSet InitialLoadSet = EUsdInitialLoadSet::LoadNone;
252         Если (UE::FUsdStage TempStage = UnrealUSDWrapper::OpenStage(*AnimSequenceFile, InitialLoadSet, bUseStageCache))
254           Если (UE::FUsdPrim SkelAnimPrim = TempStage.GetPrimAtPath(SkelAnimPath))
256             Объявляет — FUsdUnrealAssetInfo Info = UsdUtils::GetPrimAssetInfo(SkelAnimPrim);
258             Объявляет — const bool bVersionMatches = !Info.Version.IsEmpty() && Info.Version == AnimSequenceVersion;
260             Объявляет — const bool bAssetTypeMatches = !Info.UnrealAssetType.IsEmpty() && Info.UnrealAssetType == Object->GetClass()->GetName();
262             Если (bVersionMatches && bAssetTypeMatches)
264               Вызывает USD_LOG_USERINFO(FText::Format( LOCTEXT( "FileUpToDate", "Skipping export of asset '{0}' as the target file '{1}' already contains up-to-date exported data." ), FText::FromString(Object->GetPathName()), FText::FromString(UExporter::CurrentFilename) ))
272               Возвращает true
279   Объявляет — double StartTime = FPlatformTime::Cycles64();
281   Объявляет — UE::FUsdStage AnimationStage = UnrealUSDWrapper::NewStage(*AnimSequenceFile);
282   Если (!AnimationStage)
284     Возвращает false
287   Объявляет — UE::FUsdPrim SkelRootPrim;
288   Объявляет — UE::FUsdPrim SkelAnimPrim;
291   Если (MeshAssetFile.IsEmpty())
293     Записывает в SkelAnimPrim значение AnimationStage.DefinePrim(SkelAnimPath, TEXT("SkelAnimation"))
294     Если (!SkelAnimPrim)
296       Возвращает false
299     Вызывает AnimationStage.SetDefaultPrim(SkelAnimPrim)
302   Иначе
304     Если (bExportAsSkeletal)
306       Записывает в SkelRootPrim значение AnimationStage.DefinePrim(SkelRootPath, TEXT("SkelRoot"))
307       Если (!SkelRootPrim)
309         Возвращает false
312       Записывает в SkelAnimPrim значение AnimationStage.DefinePrim(SkelAnimPath, TEXT("SkelAnimation"))
313       Если (!SkelAnimPrim)
315         Возвращает false
318       Объявляет — UE::FSdfPath SkeletonPath = SkelRootPath.AppendChild(UnrealIdentifiers::ExportedSkeletonPrimName);
319       Объявляет — UE::FUsdPrim SkeletonPrim = AnimationStage.DefinePrim(SkeletonPath, TEXT("Skeleton"));
320       Если (!SkeletonPrim)
322         Возвращает false
325       Вызывает AnimationStage.SetDefaultPrim(SkelRootPrim)
328       Вызывает UsdUtils::AddReference(SkelRootPrim, *MeshAssetFile)
333       Вызывает UsdUtils::BindAnimationSource(SkeletonPrim, SkelAnimPrim)
335     Иначе
337       Записывает в SkelAnimPrim значение AnimationStage.DefinePrim(SkelAnimPath)
338       Если (!SkelAnimPrim)
340         Возвращает false
343       Вызывает AnimationStage.SetDefaultPrim(SkelAnimPrim)
346       Вызывает UsdUtils::AddReference(SkelAnimPrim, *MeshAssetFile)
352   Если (Options)
354     Вызывает UsdUtils::SetUsdStageMetersPerUnit(AnimationStage, Options->StageOptions.MetersPerUnit)
355     Вызывает UsdUtils::SetUsdStageUpAxis(AnimationStage, Options->StageOptions.UpAxis)
358   Объявляет — const double StartTimeCode = 0.0;
359   Объявляет — const double EndTimeCode = AnimSequence->GetNumberOfSampledKeys() - 1;
360   Вызывает UsdUtils::AddTimeCodeRangeToLayer(AnimationStage.GetRootLayer(), StartTimeCode, EndTimeCode)
362   Вызывает AnimationStage.SetTimeCodesPerSecond(AnimSequence->GetSamplingFrameRate().AsDecimal())
365   Если (bExportAsSkeletal)
367     Вызывает UnrealToUsd::ConvertAnimSequence(AnimSequence, SkelAnimPrim)
369   Иначе
371     Вызывает UnrealToUsd::ConvertAnimSequenceToAnimatedMesh(AnimSequence, SkeletalMesh, SkelAnimPrim)
374   Если (Options->MetadataOptions.bExportAssetInfo)
376     Объявляет — FUsdUnrealAssetInfo Info;
377     Записывает в Info.Name значение AnimSequence->GetName()
378     Записывает в Info.Identifier значение AnimSequenceFile
379     Записывает в Info.Version значение AnimSequenceVersion
380     Записывает в Info.UnrealContentPath значение AnimSequence->GetPathName()
381     Записывает в Info.UnrealAssetType значение AnimSequence->GetClass()->GetName()
382     Записывает в Info.UnrealExportTime значение FDateTime::Now().ToString()
383     Записывает в Info.UnrealEngineVersion значение FEngineVersion::Current().ToString()
385     Вызывает UsdUtils::SetPrimAssetInfo(SkelAnimPrim, Info)
388   Если (Options->MetadataOptions.bExportAssetMetadata)
390     Если (UUsdAssetUserData* UserData = UsdUnreal::ObjectUtils::GetAssetUserData(AnimSequence))
392       Вызывает UnrealToUsd::ConvertMetadata( UserData, SkelAnimPrim, Options->MetadataOptions.BlockedPrefixFilters, Options->MetadataOptions.bInvertFilters )
401   Вызывает AnimationStage.GetRootLayer().Save()
405   Объявляет — bool bAutomated = ExportTask ? ExportTask->bAutomated : false;
406   Объявляет — double ElapsedSeconds = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - StartTime);
407   Объявляет — FString Extension = FPaths::GetExtension(AnimSequenceFile);
409   Вызывает UE::AnimSequenceExporterUSD::Private::SendAnalytics( Object, Options, bAutomated, ElapsedSeconds, UsdUtils::GetUsdStageNumFrames(AnimationStage), Extension )
419   Возвращает true
420   Ветка препроцессора — #else
421     Возвращает false
```

<a id="sym-405879"></a>

## UsdUtils::AddAnalyticsAttributes

Plugins/Importers/USDImporter/Source/USDExporter/Private/AnimSequenceExporterUSDOptions.cpp, строка 9 · function

```
void UsdUtils::AddAnalyticsAttributes(const UAnimSequenceExporterUSDOptions & Options,TArray<FAnalyticsEventAttribute> & InOutAttributes)
```

AST · строки 9–19

```
11 Вызывает UsdUtils::AddAnalyticsAttributes(Options.StageOptions, InOutAttributes)
12 Вызывает InOutAttributes.Emplace(TEXT("ExportPreviewMesh"), LexToString(Options.bExportPreviewMesh))
13 Если (Options.bExportPreviewMesh)
15   Вызывает UsdUtils::AddAnalyticsAttributes(Options.PreviewMeshOptions, InOutAttributes)
17 Вызывает UsdUtils::AddAnalyticsAttributes(Options.MetadataOptions, InOutAttributes)
18 Вызывает InOutAttributes.Emplace(TEXT("ReExportIdenticalAssets"), Options.bReExportIdenticalAssets)
```

<a id="sym-405880"></a>

## UsdUtils::HashForAnimSequenceExport

Plugins/Importers/USDImporter/Source/USDExporter/Private/AnimSequenceExporterUSDOptions.cpp, строка 21 · function

```
void UsdUtils::HashForAnimSequenceExport(const UAnimSequenceExporterUSDOptions & Options,FSHA1 & HashToUpdate)
```

AST · строки 21–30

```
23 Вызывает UsdUtils::HashForExport(Options.StageOptions, HashToUpdate)
24 Вызывает UsdUtils::HashForExport(Options.MetadataOptions, HashToUpdate)
25 Вызывает HashToUpdate.Update(reinterpret_cast<const uint8*>(&Options.bExportPreviewMesh), sizeof(Options.bExportPreviewMesh))
26 Если (Options.bExportPreviewMesh)
28   Вызывает HashToUpdate.Update(reinterpret_cast<const uint8*>(&Options.PreviewMeshOptions.bConvertSkeletalToNonSkeletal), sizeof(Options.PreviewMeshOptions.bConvertSkeletalToNonSkeletal))
```

<a id="sym-405881"></a>

## UE::GeometryCacheExporterUSD::Private::SendAnalytics

Plugins/Importers/USDImporter/Source/USDExporter/Private/GeometryCacheExporterUSD.cpp, строка 34 · function

```
void UE::GeometryCacheExporterUSD::Private::SendAnalytics(UObject * Asset,UGeometryCacheExporterUSDOptions * Options,bool bAutomated,double ElapsedSeconds,double NumberOfFrames,const FString & Extension)
```

AST · строки 34–66

```
43 Если (!Asset || !FEngineAnalytics::IsAvailable())
45   Завершает вызов без значения
48 Объявляет — const FString ClassName = IUsdClassesModule::GetClassNameForAnalytics(Asset);
50 Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
51 Вызывает EventAttributes.Emplace(TEXT("AssetType"), ClassName)
53 Если (Options)
55   Вызывает UsdUtils::AddAnalyticsAttributes(*Options, EventAttributes)
58 Вызывает IUsdClassesModule::SendAnalytics( MoveTemp(EventAttributes), FString::Printf(TEXT("Export.%s"), *ClassName), bAutomated, ElapsedSeconds, NumberOfFrames, Extension )
```

<a id="sym-405882"></a>

## UGeometryCacheExporterUSD::UGeometryCacheExporterUSD

Plugins/Importers/USDImporter/Source/USDExporter/Private/GeometryCacheExporterUSD.cpp, строка 69 · function

```
UGeometryCacheExporterUSD::UGeometryCacheExporterUSD()
```

AST · строки 69–76

```
71 Ветка препроцессора — #if USE_USD_SDK
72   Вызывает UnrealUSDWrapper::AddUsdExportFileFormatDescriptions(FormatExtension, FormatDescription)
73   Записывает в SupportedClass значение UGeometryCache::StaticClass()
74   Записывает в bText значение false
```

<a id="sym-405883"></a>

## UGeometryCacheExporterUSD::ExportBinary

Plugins/Importers/USDImporter/Source/USDExporter/Private/GeometryCacheExporterUSD.cpp, строка 78 · function

```
bool UGeometryCacheExporterUSD::ExportBinary(UObject * Object,const TCHAR * Type,FArchive & Ar,FFeedbackContext * Warn,int32 FileIndex,uint32 PortFlags)
```

AST · строки 78–377

```
87 Ветка препроцессора — #if USE_USD_SDK
88   Объявляет — UGeometryCache* GeometryCache = CastChecked<UGeometryCache>(Object);
89   Если (!GeometryCache)
91     Возвращает false
94   Объявляет — UGeometryCacheExporterUSDOptions* Options = nullptr;
95   Если (ExportTask)
97     Записывает в Options значение Cast<UGeometryCacheExporterUSDOptions>(ExportTask->Options)
99   Если (!Options)
101     Записывает в Options значение GetMutableDefault<UGeometryCacheExporterUSDOptions>()
104     Если (Options && (!ExportTask || !ExportTask->bAutomated))
106       Записывает в Options->MeshAssetOptions.MaterialBakingOptions.TexturesDir.Path значение FPaths::Combine( FPaths::GetPath(UExporter::CurrentFilename), TEXT("Textures") )
111       Объявляет — const bool bContinue = SUsdOptionsWindow::ShowExportOptions(*Options);
112       Если (!bContinue)
114         Возвращает false
118   Если (!Options)
120     Возвращает false
129   Записывает в ExportTask->bPrompt значение false
134   Объявляет — FString PayloadFilename = UExporter::CurrentFilename;
135   Если (Options->MeshAssetOptions.bUsePayload)
137     Объявляет — FString PathPart;
138     Объявляет — FString FilenamePart;
139     Объявляет — FString ExtensionPart;
140     Вызывает FPaths::Split(PayloadFilename, PathPart, FilenamePart, ExtensionPart)
142     Если (FormatExtension.Contains(Options->MeshAssetOptions.PayloadFormat))
144       Записывает в ExtensionPart значение Options->MeshAssetOptions.PayloadFormat
147     Записывает в PayloadFilename значение FPaths::Combine(PathPart, FilenamePart + TEXT("_payload.") + ExtensionPart)
150   Если (!IUsdExporterModule::CanExportToLayer(UExporter::CurrentFilename) || (Options->MeshAssetOptions.bUsePayload && !IUsdExporterModule::CanExportToLayer(PayloadFilename)))
153     Возвращает false
156   Объявляет — UsdUnreal::ExportUtils::FUniquePathScope UniquePathScope;
159   Объявляет — FString DDCKeyHash;
160   Объявляет — const FString& DDCKey = GeometryCache->GetHash();
161   Объявляет — FSHA1 SHA1;
162   Вызывает SHA1.UpdateWithString(*DDCKey, DDCKey.Len())
163   Вызывает UsdUtils::HashForGeometryCacheExport(*Options, SHA1)
165   Вызывает SHA1.Final()
166   Объявляет — FSHAHash Hash;
167   Вызывает SHA1.GetHash(&Hash.Hash[0])
168   Записывает в DDCKeyHash значение Hash.ToString()
171   Если (FPaths::FileExists(UExporter::CurrentFilename) && FPaths::FileExists(PayloadFilename))
173     Если (!ExportTask->bReplaceIdentical)
175       Вызывает USD_LOG_USERINFO(FText::Format( LOCTEXT("FileAlreadyExists", "Skipping export of asset '{0}' as the target file '{1}' already exists."), FText::FromString(Object->GetPathName()), FText::FromString(UExporter::CurrentFilename) ))
180       Возвращает false
183     Иначе
183       Если (!Options->bReExportIdenticalAssets)
185         Объявляет — bool bSkipMeshExport = false;
189         Объявляет — const bool bUseStageCache = false;
190         Объявляет — const EUsdInitialLoadSet InitialLoadSet = EUsdInitialLoadSet::LoadNone;
191         Если (UE::FUsdStage TempStage = UnrealUSDWrapper::OpenStage(*UExporter::CurrentFilename, InitialLoadSet, bUseStageCache))
193           Если (UE::FUsdPrim DefaultPrim = TempStage.GetDefaultPrim())
195             Объявляет — FUsdUnrealAssetInfo Info = UsdUtils::GetPrimAssetInfo(DefaultPrim);
197             Объявляет — const bool bVersionMatches = !Info.Version.IsEmpty() && Info.Version == DDCKeyHash;
199             Объявляет — const bool bAssetTypeMatches = !Info.UnrealAssetType.IsEmpty() && Info.UnrealAssetType == GeometryCache->GetClass()->GetName();
201             Если (bVersionMatches && bAssetTypeMatches)
203               Вызывает USD_LOG_USERINFO(FText::Format( LOCTEXT( "FileUpToDate", "Skipping export of asset '{0}' as the target file '{1}' already contains up-to-date exported data." ), FText::FromString(GeometryCache->GetPathName()), FText::FromString(UExporter::CurrentFilename) ))
212               Записывает в bSkipMeshExport значение true
217         Если (bSkipMeshExport)
220           Если (Options->MeshAssetOptions.bBakeMaterials)
222             Объявляет — TSet<UMaterialInterface*> MaterialsToBake;
223             Перебор — for (UMaterialInterface* MaterialInterface : GeometryCache->Materials)
225               Вызывает MaterialsToBake.Add(MaterialInterface)
228             Объявляет — const bool bIsAssetLayer = true;
229             Вызывает UMaterialExporterUsd::ExportMaterialsForStage( MaterialsToBake.Array(), Options->MeshAssetOptions.MaterialBakingOptions, Options->MetadataOptions, UExporter::CurrentFilename, bIsAssetLayer, Options->MeshAssetOptions.bUsePayload, ExportTask->bReplaceIdentical, Options->bReExportIdenticalAssets, ExportTask->bAutomated )
242           Возвращает true
247   Объявляет — double StartTime = FPlatformTime::Cycles64();
250   Объявляет — UE::FUsdStage UsdStage = UnrealUSDWrapper::NewStage(*PayloadFilename);
251   Если (!UsdStage)
253     Возвращает false
256   Вызывает UsdUtils::SetUsdStageMetersPerUnit(UsdStage, Options->StageOptions.MetersPerUnit)
257   Вызывает UsdUtils::SetUsdStageUpAxis(UsdStage, Options->StageOptions.UpAxis)
259   Объявляет — FString RootPrimPath = (TEXT("/") + UsdUtils::SanitizeUsdIdentifier(*GeometryCache->GetName()));
261   Объявляет — UE::FUsdPrim RootPrim = UsdStage.DefinePrim(UE::FSdfPath(*RootPrimPath), TEXT("Mesh"));
262   Если (!RootPrim)
264     Возвращает false
267   Вызывает UsdStage.SetDefaultPrim(RootPrim)
270   Объявляет — UE::FUsdStage AssetStage;
274   Если (Options->MeshAssetOptions.bUsePayload)
276     Записывает в AssetStage значение UnrealUSDWrapper::NewStage(*UExporter::CurrentFilename)
277     Если (AssetStage)
279       Вызывает UsdUtils::SetUsdStageMetersPerUnit(AssetStage, Options->StageOptions.MetersPerUnit)
280       Вызывает UsdUtils::SetUsdStageUpAxis(AssetStage, Options->StageOptions.UpAxis)
282       Если (UE::FUsdPrim AssetRootPrim = AssetStage.DefinePrim(UE::FSdfPath(*RootPrimPath)))
284         Вызывает AssetStage.SetDefaultPrim(AssetRootPrim)
286         Вызывает UsdUtils::AddPayload(AssetRootPrim, *PayloadFilename)
291   Иначе
293     Записывает в AssetStage значение UsdStage
296   Вызывает UnrealToUsd::ConvertGeometryCache(GeometryCache, RootPrim, &AssetStage)
298   Если (UE::FUsdPrim AssetDefaultPrim = AssetStage.GetDefaultPrim())
300     Если (Options->MetadataOptions.bExportAssetInfo)
302       Объявляет — FUsdUnrealAssetInfo Info;
303       Записывает в Info.Name значение GeometryCache->GetName()
304       Записывает в Info.Identifier значение UExporter::CurrentFilename
305       Записывает в Info.Version значение DDCKeyHash
306       Записывает в Info.UnrealContentPath значение GeometryCache->GetPathName()
307       Записывает в Info.UnrealAssetType значение GeometryCache->GetClass()->GetName()
308       Записывает в Info.UnrealExportTime значение FDateTime::Now().ToString()
309       Записывает в Info.UnrealEngineVersion значение FEngineVersion::Current().ToString()
311       Вызывает UsdUtils::SetPrimAssetInfo(AssetDefaultPrim, Info)
314     Если (Options->MetadataOptions.bExportAssetMetadata)
316       Если (UUsdAssetUserData* UserData = UsdUnreal::ObjectUtils::GetAssetUserData(GeometryCache))
318         Вызывает UnrealToUsd::ConvertMetadata( UserData, AssetDefaultPrim, Options->MetadataOptions.BlockedPrefixFilters, Options->MetadataOptions.bInvertFilters )
329   Если (Options->MeshAssetOptions.bBakeMaterials)
331     Объявляет — TSet<UMaterialInterface*> MaterialsToBake;
332     Перебор — for (UMaterialInterface* MaterialInterface : GeometryCache->Materials)
334       Вызывает MaterialsToBake.Add(MaterialInterface)
337     Объявляет — const bool bIsAssetLayer = true;
338     Вызывает UMaterialExporterUsd::ExportMaterialsForStage( MaterialsToBake.Array(), Options->MeshAssetOptions.MaterialBakingOptions, Options->MetadataOptions, AssetStage.GetRootLayer().GetRealPath(), bIsAssetLayer, Options->MeshAssetOptions.bUsePayload, ExportTask->bReplaceIdentical, Options->bReExportIdenticalAssets, ExportTask->bAutomated )
351   Вызывает UsdStage.GetRootLayer().Save()
352   Если (AssetStage && UsdStage != AssetStage)
354     Вызывает AssetStage.GetRootLayer().Save()
359   Объявляет — bool bAutomated = ExportTask ? ExportTask->bAutomated : false;
360   Объявляет — double ElapsedSeconds = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - StartTime);
361   Объявляет — FString Extension = FPaths::GetExtension(UExporter::CurrentFilename);
363   Вызывает UE::GeometryCacheExporterUSD::Private::SendAnalytics( Object, Options, bAutomated, ElapsedSeconds, UsdUtils::GetUsdStageNumFrames(AssetStage), Extension )
373   Возвращает true
374   Ветка препроцессора — #else
375     Возвращает false
```

<a id="sym-405884"></a>

## UsdUtils::AddAnalyticsAttributes

Plugins/Importers/USDImporter/Source/USDExporter/Private/GeometryCacheExporterUSDOptions.cpp, строка 9 · function

```
void UsdUtils::AddAnalyticsAttributes(const UGeometryCacheExporterUSDOptions & Options,TArray<FAnalyticsEventAttribute> & InOutAttributes)
```

AST · строки 9–14

```
11 Вызывает UsdUtils::AddAnalyticsAttributes(Options.StageOptions, InOutAttributes)
12 Вызывает UsdUtils::AddAnalyticsAttributes(Options.MeshAssetOptions, InOutAttributes)
13 Вызывает InOutAttributes.Emplace(TEXT("ReExportIdenticalAssets"), Options.bReExportIdenticalAssets)
```

<a id="sym-405885"></a>

## UsdUtils::HashForGeometryCacheExport

Plugins/Importers/USDImporter/Source/USDExporter/Private/GeometryCacheExporterUSDOptions.cpp, строка 16 · function

```
void UsdUtils::HashForGeometryCacheExport(const UGeometryCacheExporterUSDOptions & Options,FSHA1 & HashToUpdate)
```

AST · строки 16–20

```
18 Вызывает UsdUtils::HashForExport(Options.StageOptions, HashToUpdate)
19 Вызывает UsdUtils::HashForMeshExport(Options.MeshAssetOptions, HashToUpdate)
```

<a id="sym-405886"></a>

## ULevelExporterUSD::ULevelExporterUSD

Plugins/Importers/USDImporter/Source/USDExporter/Private/LevelExporterUSD.cpp, строка 15 · function

```
ULevelExporterUSD::ULevelExporterUSD()
```

AST · строки 15–22

```
17 Ветка препроцессора — #if USE_USD_SDK
18   Вызывает UnrealUSDWrapper::AddUsdExportFileFormatDescriptions(FormatExtension, FormatDescription)
19   Записывает в SupportedClass значение UWorld::StaticClass()
20   Записывает в bText значение false
```

<a id="sym-405887"></a>

## ULevelExporterUSD::ExportBinary

Plugins/Importers/USDImporter/Source/USDExporter/Private/LevelExporterUSD.cpp, строка 24 · function

```
bool ULevelExporterUSD::ExportBinary(UObject * Object,const TCHAR * Type,FArchive & Ar,FFeedbackContext * Warn,int32 FileIndex,uint32 PortFlags)
```

AST · строки 24–99

```
26 Ветка препроцессора — #if USE_USD_SDK
27   Объявляет — UWorld* World = Cast<UWorld>(Object);
28   Если (!World)
30     Возвращает false
33   Объявляет — ULevelExporterUSDOptions* Options = nullptr;
34   Если (ExportTask)
36     Записывает в Options значение Cast<ULevelExporterUSDOptions>(ExportTask->Options)
39   Если (!Options)
41     Записывает в Options значение GetMutableDefault<ULevelExporterUSDOptions>()
43   Если (!Options)
45     Возвращает false
48   Если (ExportTask)
54     Записывает в Options->CurrentTask значение ExportTask
57     Записывает в Options->Inner.bSelectionOnly значение ExportTask->bSelected
61   Если (!ExportTask || !ExportTask->bAutomated)
63     Записывает в Options->Inner.AssetFolder.Path значение FPaths::Combine(FPaths::GetPath(UExporter::CurrentFilename), TEXT("Assets"))
65     Объявляет — const bool bContinue = SUsdOptionsWindow::ShowExportOptions(*Options);
66     Если (!bContinue)
68       Возвращает false
74   Если (IPythonScriptPlugin::Get()->IsPythonAvailable())
76     Объявляет — ULevelExporterUSDOptions* OptionsOriginalCDO = GetMutableDefault<ULevelExporterUSDOptions>();
77     Объявляет — TStrongObjectPtr<ULevelExporterUSDOptions> CDOPin;
79     Объявляет — const bool bNeedCDOSwap = Options != OptionsOriginalCDO;
80     Если (bNeedCDOSwap)
82       Вызывает CDOPin.Reset(OptionsOriginalCDO)
83       Вызывает ULevelExporterUSDOptions::StaticClass()->SetDefaultObject(Options)
86     Вызывает IPythonScriptPlugin::Get()->ExecPythonCommand(TEXT("import usd_unreal.level_exporter; usd_unreal.level_exporter.export_with_cdo_options()"))
88     Если (bNeedCDOSwap)
90       Вызывает ULevelExporterUSDOptions::StaticClass()->SetDefaultObject(OptionsOriginalCDO)
93   Записывает в Options->CurrentTask значение nullptr
95   Возвращает true
96   Ветка препроцессора — #else
97     Возвращает false
```

<a id="sym-405888"></a>

## ULevelExporterUSDOptions::GetUsdExtensions

Plugins/Importers/USDImporter/Source/USDExporter/Private/LevelExporterUSDOptions.cpp, строка 13 · function

```
TArray<FString> ULevelExporterUSDOptions::GetUsdExtensions()
```

AST · строки 13–18

```
15 Объявляет — TArray<FString> Extensions = UnrealUSDWrapper::GetNativeFileFormats();
16 Вызывает Extensions.Remove(TEXT("usdz"))
17 Возвращает Extensions
```

<a id="sym-405889"></a>

## UsdUtils::AddAnalyticsAttributes

Plugins/Importers/USDImporter/Source/USDExporter/Private/LevelExporterUSDOptions.cpp, строка 20 · function

```
void UsdUtils::AddAnalyticsAttributes(const FLevelExporterUSDOptionsInner & Options,TArray<FAnalyticsEventAttribute> & InOutAttributes)
```

AST · строки 20–34

```
22 Вызывает InOutAttributes.Emplace(TEXT("SelectionOnly"), Options.bSelectionOnly)
23 Вызывает InOutAttributes.Emplace(TEXT("ExportActorFolders"), Options.bExportActorFolders)
24 Вызывает InOutAttributes.Emplace(TEXT("IgnoreSequencerAnimations"), Options.bIgnoreSequencerAnimations)
25 Вызывает InOutAttributes.Emplace(TEXT("ExportFoliageOnActorsLayer"), Options.bExportFoliageOnActorsLayer)
26 Вызывает InOutAttributes.Emplace(TEXT("bExportToNestedSubFolders"), Options.bExportToNestedSubFolders)
27 Вызывает UsdUtils::AddAnalyticsAttributes(Options.AssetOptions, InOutAttributes)
28 Вызывает UsdUtils::AddAnalyticsAttributes(Options.MetadataOptions, InOutAttributes)
29 Вызывает InOutAttributes.Emplace(TEXT("LowestLandscapeLOD"), LexToString(Options.LowestLandscapeLOD))
30 Вызывает InOutAttributes.Emplace(TEXT("HighestLandscapeLOD"), LexToString(Options.HighestLandscapeLOD))
31 Вызывает InOutAttributes.Emplace(TEXT("LandscapeBakeResolution"), Options.LandscapeBakeResolution.ToString())
32 Вызывает InOutAttributes.Emplace(TEXT("ExportSublayers"), LexToString(Options.bExportSublayers))
33 Вызывает InOutAttributes.Emplace(TEXT("NumLevelsToIgnore"), LexToString(Options.LevelsToIgnore.Num()))
```

<a id="sym-405890"></a>

## UsdUtils::AddAnalyticsAttributes

Plugins/Importers/USDImporter/Source/USDExporter/Private/LevelExporterUSDOptions.cpp, строка 36 · function

```
void UsdUtils::AddAnalyticsAttributes(const ULevelExporterUSDOptions & Options,TArray<FAnalyticsEventAttribute> & InOutAttributes)
```

AST · строки 36–44

```
38 Вызывает UsdUtils::AddAnalyticsAttributes(Options.StageOptions, InOutAttributes)
39 Вызывает InOutAttributes.Emplace(TEXT("StartTimeCode"), LexToString(Options.StartTimeCode))
40 Вызывает InOutAttributes.Emplace(TEXT("EndTimeCode"), LexToString(Options.EndTimeCode))
41 Вызывает UsdUtils::AddAnalyticsAttributes(Options.Inner, InOutAttributes)
42 Вызывает InOutAttributes.Emplace(TEXT("ReExportIdenticalLevelsAndSequences"), Options.bReExportIdenticalLevelsAndSequences)
43 Вызывает InOutAttributes.Emplace(TEXT("ReExportIdenticalAssets"), Options.bReExportIdenticalAssets)
```

<a id="sym-405891"></a>

## UsdUtils::HashForLevelExport

Plugins/Importers/USDImporter/Source/USDExporter/Private/LevelExporterUSDOptions.cpp, строка 46 · function

```
void UsdUtils::HashForLevelExport(const FLevelExporterUSDOptionsInner & Options,FSHA1 & HashToUpdate)
```

AST · строки 46–83

```
48 Вызывает HashToUpdate.Update(reinterpret_cast<const uint8*>(&Options.bSelectionOnly), sizeof(Options.bSelectionOnly))
49 Если (Options.bSelectionOnly)
51   Вызывает IUsdExporterModule::HashEditorSelection(HashToUpdate)
54 Вызывает HashToUpdate.Update(reinterpret_cast<const uint8*>(&Options.bExportActorFolders), sizeof(Options.bExportActorFolders))
55 Вызывает HashToUpdate.Update(reinterpret_cast<const uint8*>(&Options.bIgnoreSequencerAnimations), sizeof(Options.bIgnoreSequencerAnimations))
56 Вызывает HashToUpdate.Update(reinterpret_cast<const uint8*>(&Options.bExportFoliageOnActorsLayer), sizeof(Options.bExportFoliageOnActorsLayer))
59 Вызывает HashToUpdate.UpdateWithString(*Options.AssetFolder.Path, Options.AssetFolder.Path.Len())
61 Вызывает HashToUpdate.Update(reinterpret_cast<const uint8*>(&Options.bExportToNestedSubFolders), sizeof(Options.bExportToNestedSubFolders))
64 Вызывает HashToUpdate.Update(reinterpret_cast<const uint8*>(&Options.AssetOptions.bBakeMaterials), sizeof(Options.AssetOptions.bBakeMaterials))
67 Вызывает HashToUpdate.Update(reinterpret_cast<const uint8*>(&Options.AssetOptions.bUsePayload), sizeof(Options.AssetOptions.bUsePayload))
68 Если (Options.AssetOptions.bUsePayload)
70   Вызывает HashToUpdate.UpdateWithString(*Options.AssetOptions.PayloadFormat, Options.AssetOptions.PayloadFormat.Len())
74 Вызывает HashToUpdate.Update(reinterpret_cast<const uint8*>(&Options.AssetOptions.LowestMeshLOD), sizeof(Options.AssetOptions.LowestMeshLOD))
75 Вызывает HashToUpdate.Update(reinterpret_cast<const uint8*>(&Options.AssetOptions.HighestMeshLOD), sizeof(Options.AssetOptions.HighestMeshLOD))
77 Вызывает UsdUtils::HashForExport(Options.MetadataOptions, HashToUpdate)
79 Вызывает HashToUpdate.Update(reinterpret_cast<const uint8*>(&Options.LowestLandscapeLOD), sizeof(Options.LowestLandscapeLOD))
80 Вызывает HashToUpdate.Update(reinterpret_cast<const uint8*>(&Options.HighestLandscapeLOD), sizeof(Options.HighestLandscapeLOD))
81 Вызывает HashToUpdate.Update(reinterpret_cast<const uint8*>(&Options.LandscapeBakeResolution), sizeof(Options.LandscapeBakeResolution))
82 Вызывает HashToUpdate.Update(reinterpret_cast<const uint8*>(&Options.bExportSublayers), sizeof(Options.bExportSublayers))
```

<a id="sym-405892"></a>

## UsdUtils::HashForLevelExport

Plugins/Importers/USDImporter/Source/USDExporter/Private/LevelExporterUSDOptions.cpp, строка 85 · function

```
void UsdUtils::HashForLevelExport(const ULevelExporterUSDOptions & Options,FSHA1 & HashToUpdate)
```

AST · строки 85–91

```
87 Вызывает UsdUtils::HashForExport(Options.StageOptions, HashToUpdate)
88 Вызывает HashToUpdate.Update(reinterpret_cast<const uint8*>(&Options.StartTimeCode), sizeof(Options.StartTimeCode))
89 Вызывает HashToUpdate.Update(reinterpret_cast<const uint8*>(&Options.EndTimeCode), sizeof(Options.EndTimeCode))
90 Вызывает UsdUtils::HashForLevelExport(Options.Inner, HashToUpdate)
```

<a id="sym-405893"></a>

## UE::LevelExporterOptions::Private::SLevelPickerRow::SLATE_BEGIN_ARGS

Plugins/Importers/USDImporter/Source/USDExporter/Private/LevelExporterUSDOptionsCustomization.cpp, строка 30 · function

```
UE::LevelExporterOptions::Private::SLevelPickerRow::SLATE_BEGIN_ARGS(SLevelPickerRow)
```

AST · строки 30–32

```
31 Пустое тело функции.
```

<a id="sym-405894"></a>

## UE::LevelExporterOptions::Private::SLevelPickerRow::SLATE_END_ARGS

Plugins/Importers/USDImporter/Source/USDExporter/Private/LevelExporterUSDOptionsCustomization.cpp, строка 33 · function

```
UE::LevelExporterOptions::Private::SLevelPickerRow::SLATE_END_ARGS()
```

Границы Ctags · строки 33–99

```
42 Вызывает STableRow::Construct(STableRow::FArguments(), OwnerTableView)
44 Вызывает SetBorderBackgroundColor(FLinearColor::Transparent)
46 Объявляет — FString LevelName;
47 Если (TSharedPtr<FString> PinnedEntry = InEntry.Pin())
49   Записывает в LevelName значение *PinnedEntry
53 Вызывает SetRowContent( SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .MaxWidth(20) [ SNew(SCheckBox) .IsChecked_Lambda([LevelName, Inner]() { if (Inner) { return Inner->LevelsToIgnore.Contains(LevelName) ? ECheckBoxState::Unchecked : ECheckBoxState::Checked; } return ECheckBoxState::Undetermined; }) .OnCheckStateChanged_Lambda([LevelName, Inner](ECheckBoxState State) { if (Inner) { if (State == ECheckBoxState::Checked) { Inner->LevelsToIgnore.Remove(LevelName); } else if (State == ECheckBoxState::Unchecked) { Inner->LevelsToIgnore.Add(LevelName); } } }) ] +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(LevelName)) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] )
```

<a id="sym-405895"></a>

## UE::LevelExporterOptions::Private::SLevelPickerRow::SLATE_END_ARGS::__anon7fa606480102

Plugins/Importers/USDImporter/Source/USDExporter/Private/LevelExporterUSDOptionsCustomization.cpp, строка 63 · function

```
UE::LevelExporterOptions::Private::SLevelPickerRow::SLATE_END_ARGS::__anon7fa606480102()
```

Лямбда AST · строки 63–72

```
62 Захват лямбды — [LevelName, Inner]
64 Если (Inner)
66   Возвращает Inner->LevelsToIgnore.Contains(LevelName) ? ECheckBoxState::Unchecked : ECheckBoxState::Checked
71 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-405896"></a>

## UE::LevelExporterOptions::Private::SLevelPickerRow::SLATE_END_ARGS::__anon7fa606480202

Plugins/Importers/USDImporter/Source/USDExporter/Private/LevelExporterUSDOptionsCustomization.cpp, строка 74 · function

```
UE::LevelExporterOptions::Private::SLevelPickerRow::SLATE_END_ARGS::__anon7fa606480202(ECheckBoxState State)
```

Лямбда AST · строки 74–86

```
73 Захват лямбды — [LevelName, Inner]
75 Если (Inner)
77   Если (State == ECheckBoxState::Checked)
79     Вызывает Inner->LevelsToIgnore.Remove(LevelName)
81   Иначе
81     Если (State == ECheckBoxState::Unchecked)
83       Вызывает Inner->LevelsToIgnore.Add(LevelName)
```

<a id="sym-405897"></a>

## UE::LevelExporterOptions::Private::SLevelPickerList::Construct

Plugins/Importers/USDImporter/Source/USDExporter/Private/LevelExporterUSDOptionsCustomization.cpp, строка 105 · function

```
void UE::LevelExporterOptions::Private::SLevelPickerList::Construct(const FArguments & InArgs,FLevelExporterUSDOptionsInner * Inner,UWorld * WorldToExport)
```

AST · строки 105–144

```
107 Если (!Inner || !WorldToExport)
109   Завершает вызов без значения
112 Если (ULevel* PersistentLevel = WorldToExport->PersistentLevel)
114   Объявляет — const FString LevelName = TEXT("Persistent Level");
115   Вызывает RootItems.Add(MakeShared<FString>(LevelName))
116   Если (!PersistentLevel->bIsVisible)
118     Вызывает Inner->LevelsToIgnore.Add(LevelName)
122 Перебор — for (ULevelStreaming* StreamingLevel : WorldToExport->GetStreamingLevels())
124   Если (StreamingLevel)
126     Объявляет — const FString LevelName = FPaths::GetBaseFilename(StreamingLevel->GetWorldAssetPackageName());
128     Вызывает RootItems.Add(MakeShared<FString>(*LevelName))
130     Если (!StreamingLevel->GetShouldBeVisibleInEditor())
132       Вызывает Inner->LevelsToIgnore.Add(LevelName)
137 Вызывает SListView::Construct(SListView::FArguments() .ListItemsSource(&RootItems) .SelectionMode(ESelectionMode::None) .OnGenerateRow(this, &SLevelPickerList::OnGenerateRow, Inner))
142 Объявляет — static FSlateColorBrush TransparentBrush{FLinearColor::Transparent};
143 Вызывает SetBackgroundBrush(&TransparentBrush)
```

<a id="sym-405898"></a>

## UE::LevelExporterOptions::Private::SLevelPickerList::OnGenerateRow

Plugins/Importers/USDImporter/Source/USDExporter/Private/LevelExporterUSDOptionsCustomization.cpp, строка 147 · function

```
TSharedRef<ITableRow> UE::LevelExporterOptions::Private::SLevelPickerList::OnGenerateRow(TSharedRef<FString> InEntry,const TSharedRef<STableViewBase> & OwnerTable,FLevelExporterUSDOptionsInner * Inner) const
```

Возвращает результат SNew с аргументами SLevelPickerRow, OwnerTable, InEntry, Inner. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–154

```
153 Возвращает SNew(SLevelPickerRow, OwnerTable, InEntry, Inner)
```

<a id="sym-405899"></a>

## FLevelExporterUSDOptionsCustomization::MakeInstance

Plugins/Importers/USDImporter/Source/USDExporter/Private/LevelExporterUSDOptionsCustomization.cpp, строка 161 · function

```
TSharedRef<IDetailCustomization> FLevelExporterUSDOptionsCustomization::MakeInstance()
```

AST · строки 161–164

```
163 Возвращает MakeShared<FLevelExporterUSDOptionsCustomization>()
```

<a id="sym-405900"></a>

## FLevelExporterUSDOptionsCustomization::CustomizeDetails

Plugins/Importers/USDImporter/Source/USDExporter/Private/LevelExporterUSDOptionsCustomization.cpp, строка 166 · function

```
void FLevelExporterUSDOptionsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayoutBuilder)
```

AST · строки 166–337

```
168 Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedObjects = DetailLayoutBuilder.GetSelectedObjects();
169 Если (SelectedObjects.Num() != 1)
171   Завершает вызов без значения
174 Объявляет — TSharedPtr<LevelExporterUSDImpl::SLevelPickerList> PickerTree = nullptr;
175 Объявляет — TStrongObjectPtr<UObject> OptionsPtr;
176 Объявляет — FName LevelFilterPropName;
177 Объявляет — FName ExportSublayersPropName;
178 Объявляет — FName TexturesDirPropName;
179 Объявляет — FName SublayersCategoryName;
180 Объявляет — FName RootPrimNamePropName;
181 Объявляет — TAttribute<bool> SublayersEditCondition;
183 Если (ULevelExporterUSDOptions* Options = Cast<ULevelExporterUSDOptions>(SelectedObjects[0].Get()))
185   Вызывает OptionsPtr.Reset(Options)
187   Объявляет — UAssetExportTask* Task = Options->CurrentTask.Get();
189   Объявляет — UWorld* World = Task ? Cast<UWorld>(Task->Object) : GEditor->GetEditorWorldContext().World();
191   Записывает в PickerTree значение SNew(LevelExporterUSDImpl::SLevelPickerList, &Options->Inner, World)
192   Записывает в LevelFilterPropName значение TEXT("Inner.LevelsToIgnore")
193   Записывает в ExportSublayersPropName значение TEXT("Inner.bExportSublayers")
194   Записывает в TexturesDirPropName значение TEXT("Inner.AssetOptions.MaterialBakingOptions.TexturesDir")
195   Записывает в SublayersCategoryName значение TEXT("Sublayers")
196   Записывает в RootPrimNamePropName значение TEXT("Inner.RootPrimName")
198   Записывает в SublayersEditCondition значение true
200 Иначе
200   Если (ULevelSequenceExporterUsdOptions* LevelSequenceOptions = Cast<ULevelSequenceExporterUsdOptions>(SelectedObjects[0].Get()))
202     Вызывает OptionsPtr.Reset(LevelSequenceOptions)
204     Записывает в PickerTree значение SNew(LevelExporterUSDImpl::SLevelPickerList, &LevelSequenceOptions->LevelExportOptions, LevelSequenceOptions->Level->GetWorld())
205     Записывает в LevelFilterPropName значение TEXT("LevelExportOptions.LevelsToIgnore")
206     Записывает в ExportSublayersPropName значение TEXT("LevelExportOptions.bExportSublayers")
207     Записывает в TexturesDirPropName значение TEXT("LevelExportOptions.AssetOptions.MaterialBakingOptions.TexturesDir")
208     Записывает в SublayersCategoryName значение TEXT("Level Export")
209     Записывает в RootPrimNamePropName значение TEXT("LevelExportOptions.RootPrimName")
212     Объявляет — FSimpleDelegate RebuildDisplayDelegate = FSimpleDelegate::CreateLambda( [&DetailLayoutBuilder]() { DetailLayoutBuilder.ForceRefreshDetails(); } );
218     Объявляет — TSharedRef<IPropertyHandle> LevelToExportProp = DetailLayoutBuilder.GetProperty( GET_MEMBER_NAME_CHECKED(ULevelSequenceExporterUsdOptions, Level) );
221     Вызывает LevelToExportProp->SetOnPropertyValueChanged(RebuildDisplayDelegate)
224     Объявляет — TSharedRef<IPropertyHandle> ExportLevelProp = DetailLayoutBuilder.GetProperty( GET_MEMBER_NAME_CHECKED(ULevelSequenceExporterUsdOptions, bExportLevel) );
227     Записывает в SublayersEditCondition значение TAttribute<bool>::Create( [ExportLevelProp]() { bool bExportingLevel = true; ExportLevelProp->GetValue(bExportingLevel); return bExportingLevel; } )
236   Иначе
238     Завершает вызов без значения
241 Объявляет — TSharedRef<IPropertyHandle> LevelFilterProp = DetailLayoutBuilder.GetProperty(LevelFilterPropName);
242 Объявляет — TSharedRef<IPropertyHandle> ExportSublayersProp = DetailLayoutBuilder.GetProperty(ExportSublayersPropName);
243 Объявляет — TSharedRef<IPropertyHandle> RootPrimNameProp = DetailLayoutBuilder.GetProperty(RootPrimNamePropName);
246 Объявляет — TWeakObjectPtr<UObject> OptionsObject = SelectedObjects[0];
247 Объявляет — FSimpleDelegate SanitizeRootPrimName = FSimpleDelegate::CreateLambda( [&DetailLayoutBuilder, OptionsObject]() { if (ULevelExporterUSDOptions* Options = Cast<ULevelExporterUSDOptions>(OptionsObject.Get())) { Options->Inner.RootPrimName = UsdUtils::SanitizeUsdIdentifier(*Options->Inner.RootPrimName); } else if (ULevelSequenceExporterUsdOptions* LevelSequenceOptions = Cast<ULevelSequenceExporterUsdOptions>(OptionsObject.Get())) { LevelSequenceOptions->LevelExportOptions.RootPrimName = UsdUtils::SanitizeUsdIdentifier( *LevelSequenceOptions->LevelExportOptions.RootPrimName ); } DetailLayoutBuilder.ForceRefreshDetails(); } );
264 Вызывает RootPrimNameProp->SetOnPropertyValueChanged(SanitizeRootPrimName)
267 Вызывает DetailLayoutBuilder.EditCategory(TEXT("Stage options"))
268 Вызывает DetailLayoutBuilder.EditCategory(TEXT("Export settings"))
269 Объявляет — IDetailCategoryBuilder& AssetOptionsCategory = DetailLayoutBuilder.EditCategory(TEXT("Asset options"));
270 Объявляет — IDetailCategoryBuilder& MetadataOptionsCategory = DetailLayoutBuilder.EditCategory(TEXT("Metadata options"));
274 Если (TSharedPtr<IPropertyHandle> AssetOptionsProperty = DetailLayoutBuilder.GetProperty(TEXT("Inner.AssetOptions")))
276   Вызывает DetailLayoutBuilder.HideProperty(AssetOptionsProperty)
278   Объявляет — uint32 NumChildren = 0;
279   Если (AssetOptionsProperty->GetNumChildren(NumChildren) == FPropertyAccess::Result::Success)
281     Цикл — for (uint32 Index = 0; Index < NumChildren; ++Index)
283       Объявляет — TSharedPtr<IPropertyHandle> ChildProperty = AssetOptionsProperty->GetChildHandle(Index);
284       Вызывает AssetOptionsCategory.AddProperty(ChildProperty)
289 Если (TSharedPtr<IPropertyHandle> MetadataOptions = DetailLayoutBuilder.GetProperty(TEXT("Inner.MetadataOptions")))
291   Вызывает DetailLayoutBuilder.HideProperty(MetadataOptions)
293   Объявляет — uint32 NumChildren = 0;
294   Если (MetadataOptions->GetNumChildren(NumChildren) == FPropertyAccess::Result::Success)
296     Цикл — for (uint32 Index = 0; Index < NumChildren; ++Index)
298       Объявляет — TSharedPtr<IPropertyHandle> ChildProperty = MetadataOptions->GetChildHandle(Index);
299       Вызывает MetadataOptionsCategory.AddProperty(ChildProperty)
305 Объявляет — TSharedPtr<IPropertyHandle> TexturesDirProperty = DetailLayoutBuilder.GetProperty(TexturesDirPropName);
306 Если (TexturesDirProperty->IsValidHandle())
308   Вызывает DetailLayoutBuilder.HideProperty(TexturesDirProperty)
311 Вызывает DetailLayoutBuilder.EditCategory(TEXT("Landscape options"))
314 Вызывает DetailLayoutBuilder.HideProperty(LevelFilterProp)
315 Объявляет — IDetailCategoryBuilder& CatBuilder = DetailLayoutBuilder.EditCategory(SublayersCategoryName);
316 Вызывает CatBuilder.AddProperty(ExportSublayersProp).EditCondition(SublayersEditCondition, nullptr)
319 Вызывает CatBuilder.AddCustomRow(LevelFilterProp->GetPropertyDisplayName()) .NameContent() [ SNew(STextBlock) .Text(FText::FromString(TEXT("Levels To Export"))) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] .ValueContent() .MinDesiredWidth(300) [ SNew(SScrollBorder, PickerTree.ToSharedRef()) [ SNew(SBox) // Prevent the list from expanding freely .MaxDesiredHeight(200)[PickerTree.ToSharedRef()] ] ] .EditCondition(SublayersEditCondition, nullptr)
```

<a id="sym-405901"></a>

## FLevelExporterUSDOptionsCustomization::CustomizeDetails::__anon7fa606480302

Plugins/Importers/USDImporter/Source/USDExporter/Private/LevelExporterUSDOptionsCustomization.cpp, строка 214 · function

```
FLevelExporterUSDOptionsCustomization::CustomizeDetails::__anon7fa606480302()
```

Лямбда AST · строки 214–216

```
213 Захват лямбды — [&DetailLayoutBuilder]
215 Вызывает DetailLayoutBuilder.ForceRefreshDetails()
```

<a id="sym-405902"></a>

## FLevelExporterUSDOptionsCustomization::CustomizeDetails::__anon7fa606480402

Plugins/Importers/USDImporter/Source/USDExporter/Private/LevelExporterUSDOptionsCustomization.cpp, строка 229 · function

```
FLevelExporterUSDOptionsCustomization::CustomizeDetails::__anon7fa606480402()
```

Лямбда AST · строки 229–233

```
228 Захват лямбды — [ExportLevelProp]
230 Объявляет — bool bExportingLevel = true;
231 Вызывает ExportLevelProp->GetValue(bExportingLevel)
232 Возвращает bExportingLevel
```

<a id="sym-405903"></a>

## FLevelExporterUSDOptionsCustomization::CustomizeDetails::__anon7fa606480502

Plugins/Importers/USDImporter/Source/USDExporter/Private/LevelExporterUSDOptionsCustomization.cpp, строка 249 · function

```
FLevelExporterUSDOptionsCustomization::CustomizeDetails::__anon7fa606480502()
```

Лямбда AST · строки 249–262

```
248 Захват лямбды — [&DetailLayoutBuilder, OptionsObject]
250 Если (ULevelExporterUSDOptions* Options = Cast<ULevelExporterUSDOptions>(OptionsObject.Get()))
252   Записывает в Options->Inner.RootPrimName значение UsdUtils::SanitizeUsdIdentifier(*Options->Inner.RootPrimName)
254 Иначе
254   Если (ULevelSequenceExporterUsdOptions* LevelSequenceOptions = Cast<ULevelSequenceExporterUsdOptions>(OptionsObject.Get()))
256     Записывает в LevelSequenceOptions->LevelExportOptions.RootPrimName значение UsdUtils::SanitizeUsdIdentifier( *LevelSequenceOptions->LevelExportOptions.RootPrimName )
261 Вызывает DetailLayoutBuilder.ForceRefreshDetails()
```

<a id="sym-405904"></a>

## FLevelExporterUSDOptionsCustomization::MakeInstance

Plugins/Importers/USDImporter/Source/USDExporter/Private/LevelExporterUSDOptionsCustomization.h, строка 13 · prototype

```
TSharedRef<IDetailCustomization> FLevelExporterUSDOptionsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0406.md#sym-405899)

<a id="sym-405905"></a>

## FLevelExporterUSDOptionsCustomization::CustomizeDetails

Plugins/Importers/USDImporter/Source/USDExporter/Private/LevelExporterUSDOptionsCustomization.h, строка 16 · prototype

```
void FLevelExporterUSDOptionsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0406.md#sym-405900)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-405906"></a>

## UE::LevelSequenceExporterUSD::Private::SendAnalytics

Plugins/Importers/USDImporter/Source/USDExporter/Private/LevelSequenceExporterUSD.cpp, строка 77 · function

```
void UE::LevelSequenceExporterUSD::Private::SendAnalytics(const ULevelSequence * LevelSequence,const ULevelSequenceExporterUsdOptions * Options,const TArray<UE::FUsdStage> & ExportedStages,bool bAutomated,double ElapsedSeconds,const FString & Extension,TArray<FAnalyticsEventAttribute> EventAttributes)
```

AST · строки 77–125

```
87 Если (!LevelSequence || ExportedStages.Num() == 0 || !FEngineAnalytics::IsAvailable())
89   Завершает вызов без значения
92 Объявляет — const FString ClassName = IUsdClassesModule::GetClassNameForAnalytics(LevelSequence);
94 Вызывает EventAttributes.Emplace(TEXT("AssetType"), ClassName)
95 Вызывает EventAttributes.Emplace(TEXT("NumExportedLevelSequenceLayers"), ExportedStages.Num())
97 Объявляет — int32 NumFrames = 0;
98 Если (Options)
100   Записывает в NumFrames значение Options->EndFrame - Options->StartFrame
101   Вызывает UsdUtils::AddAnalyticsAttributes(*Options, EventAttributes)
108 Объявляет — TMap<FString, FAnalyticsEventAttribute> AttributesByName;
109 Вызывает AttributesByName.Reserve(EventAttributes.Num())
110 Перебор — for (const FAnalyticsEventAttribute& Attribute : EventAttributes)
112   Записывает в AttributesByName.FindOrAdd(Attribute.GetName()) значение Attribute
114 Объявляет — TArray<FAnalyticsEventAttribute> UniqueAttributes;
115 Вызывает AttributesByName.GenerateValueArray(UniqueAttributes)
117 Вызывает IUsdClassesModule::SendAnalytics( MoveTemp(UniqueAttributes), FString::Printf(TEXT("Export.%s"), *ClassName), bAutomated, ElapsedSeconds, NumFrames, Extension )
```

<a id="sym-405907"></a>

## UE::LevelSequenceExporterUSD::Private::FLevelSequenceHidingSpawnRegister::SpawnObject

Plugins/Importers/USDImporter/Source/USDExporter/Private/LevelSequenceExporterUSD.cpp, строка 142 · function

```
UObject * UE::LevelSequenceExporterUSD::Private::FLevelSequenceHidingSpawnRegister::SpawnObject(const FGuid & Guid,UMovieScene & MovieScene,FMovieSceneSequenceIDRef TemplateID,TSharedRef<const FSharedPlaybackState> SharedPlaybackState,int32 BindingIndex)
```

AST · строки 142–266

```
150 Объявляет — FSpawnedInstanceKey InstanceKey(Guid, BindingIndex);
156 Если (Cast<ASphereReflectionCapture>( MovieSceneHelpers::GetObjectTemplate(MovieScene.GetTypedOuter<UMovieSceneSequence>(), Guid, SharedPlaybackState) ))
160   Возвращает nullptr
163 Объявляет — UMovieSceneSequence* RootSequence = SharedPlaybackState->GetRootSequence();
164 Если (!RootSequence)
166   Возвращает nullptr
169 Объявляет — UObject* Object = nullptr;
171 Объявляет — TArray<UObject*>& ExistingInstancesForGuid = SpawnableInstances.FindOrAdd(InstanceKey);
173 Объявляет — TMap<FMovieSceneSequenceID, TMap<FSpawnedInstanceKey, int32>>& SequenceInstanceToSpawnableIndices = RootSequenceToSpawnableInstanceIndices .FindOrAdd(RootSequence);
175 Объявляет — TMap<FSpawnedInstanceKey, int32>& SpawnableIndices = SequenceInstanceToSpawnableIndices.FindOrAdd(TemplateID);
178 Если (int32* ExistingIndex = SpawnableIndices.Find(InstanceKey))
180   Записывает в Object значение ExistingInstancesForGuid[*ExistingIndex]
182 Иначе
182   Если (!bExportSeparatePrimsPerSpawnableInstance && ExistingInstancesForGuid.Num() > 0)
184     Записывает в Object значение ExistingInstancesForGuid[0]
185     Вызывает SpawnableIndices.Add(InstanceKey, 0)
194 Если (!Object && ExistingInstancesForGuid.Num() > 0)
196   Объявляет — TArray<bool> UsedIndices;
197   Вызывает UsedIndices.SetNumZeroed(ExistingInstancesForGuid.Num())
199   Перебор — for (const TPair<FMovieSceneSequenceID, TMap<FSpawnedInstanceKey, int32>>& Pair : SequenceInstanceToSpawnableIndices)
201     Если (const int32* UsedIndex = Pair.Value.Find(InstanceKey))
203       Записывает в UsedIndices[*UsedIndex] значение true
207   Объявляет — int32 IndexToReuse = INDEX_NONE;
208   Цикл — for (int32 Index = 0; Index < UsedIndices.Num(); ++Index)
210     Если (!UsedIndices[Index])
212       Записывает в IndexToReuse значение Index
213       Выходит из ближайшего цикла или switch — break;
217   Если (IndexToReuse != INDEX_NONE)
219     Записывает в Object значение ExistingInstancesForGuid[IndexToReuse]
220     Вызывает SpawnableIndices.Add(InstanceKey, IndexToReuse)
226 Если (Object)
228   Объявляет — ESpawnOwnership SpawnOwnership = ESpawnOwnership::InnerSequence;
229   Объявляет — FMovieSceneSpawnRegisterKey Key(TemplateID, Guid, BindingIndex);
230   Вызывает Register.Add(Key, FSpawnedObject(Guid, *Object, SpawnOwnership))
233 Иначе
236   Записывает в Object значение FMovieSceneSpawnRegister::SpawnObject(Guid, MovieScene, TemplateID, SharedPlaybackState, BindingIndex)
238   Вызывает ExistingInstancesForGuid.Add(Object)
239   Вызывает SpawnableIndices.Add(InstanceKey, ExistingInstancesForGuid.Num() - 1)
242 Если (Object)
244   Объявляет — USceneComponent* Component = nullptr;
246   Если (AActor* Actor = Cast<AActor>(Object))
248     Объявляет — const bool bIsHidden = false;
249     Вызывает Actor->SetActorHiddenInGame(bIsHidden)
251     Записывает в Component значение Actor->GetRootComponent()
253   Иначе
255     Записывает в Component значение Cast<USceneComponent>(Object)
258   Если (Component)
260     Объявляет — const bool bNewHidden = false;
261     Вызывает Component->SetHiddenInGame(bNewHidden)
265 Возвращает Object
```

<a id="sym-405908"></a>

## UE::LevelSequenceExporterUSD::Private::FLevelSequenceHidingSpawnRegister::PreDestroyObject

Plugins/Importers/USDImporter/Source/USDExporter/Private/LevelSequenceExporterUSD.cpp, строка 268 · function

```
void UE::LevelSequenceExporterUSD::Private::FLevelSequenceHidingSpawnRegister::PreDestroyObject(UObject & Object,const FGuid & BindingId,int32 BindingIndex,FMovieSceneSequenceIDRef TemplateID)
```

AST · строки 268–278

```
271 Если (bDestroyingJustHides)
273   Вызывает FLevelSequenceSpawnRegister::PreDestroyObject(Object, BindingId, BindingIndex, TemplateID)
274   Завершает вызов без значения
277 Вызывает FLevelSequenceEditorSpawnRegister::PreDestroyObject(Object, BindingId, BindingIndex, TemplateID)
```

<a id="sym-405909"></a>

## UE::LevelSequenceExporterUSD::Private::FLevelSequenceHidingSpawnRegister::DestroySpawnedObject

Plugins/Importers/USDImporter/Source/USDExporter/Private/LevelSequenceExporterUSD.cpp, строка 280 · function

```
void UE::LevelSequenceExporterUSD::Private::FLevelSequenceHidingSpawnRegister::DestroySpawnedObject(UObject & Object,UMovieSceneSpawnableBindingBase * CustomSpawnableBinding)
```

AST · строки 280–353

```
284 Если (bDestroyingJustHides)
286   Объявляет — USceneComponent* Component = nullptr;
288   Если (AActor* Actor = Cast<AActor>(&Object))
290     Объявляет — const bool bIsHidden = true;
291     Вызывает Actor->SetActorHiddenInGame(bIsHidden)
293     Записывает в Component значение Actor->GetRootComponent()
295   Иначе
297     Записывает в Component значение Cast<USceneComponent>(&Object)
303   Если (Component)
305     Объявляет — const bool bNewHidden = true;
306     Вызывает Component->SetHiddenInGame(bNewHidden)
309 Иначе
313   Перебор — for (TPair<FSpawnedInstanceKey, TArray<UObject*>>& Pair : SpawnableInstances)
315     Объявляет — const FSpawnedInstanceKey& InstanceKey = Pair.Key;
316     Объявляет — TArray<UObject*>& InstancesForGuid = Pair.Value;
318     Объявляет — int32 IndexToDelete = INDEX_NONE;
319     Цикл — for (int32 Index = 0; Index < InstancesForGuid.Num(); ++Index)
321       Если (InstancesForGuid[Index] == &Object)
323         Записывает в IndexToDelete значение Index
324         Выходит из ближайшего цикла или switch — break;
328     Если (IndexToDelete != INDEX_NONE)
330       Перебор — for (TPair<const UMovieSceneSequence*, TMap<FMovieSceneSequenceID, TMap<FSpawnedInstanceKey, int32>>>& RootSequencePair : RootSequenceToSpawnableInstanceIndices)
333         Перебор — for (TPair<FMovieSceneSequenceID, TMap<FSpawnedInstanceKey, int32>>& SequenceIDPair : RootSequencePair.Value)
335           Объявляет — TMap<FSpawnedInstanceKey, int32>& GuidToInstance = SequenceIDPair.Value;
336           Если (int32* InstanceIndex = GuidToInstance.Find(InstanceKey))
338             Если (*InstanceIndex == IndexToDelete)
340               Вызывает GuidToInstance.Remove(InstanceKey)
346       Вызывает InstancesForGuid.RemoveAt(IndexToDelete)
347       Выходит из ближайшего цикла или switch — break;
351   Вызывает FLevelSequenceEditorSpawnRegister::DestroySpawnedObject(Object, CustomSpawnableBinding)
```

<a id="sym-405910"></a>

## UE::LevelSequenceExporterUSD::Private::FLevelSequenceHidingSpawnRegister::HasSpawnedObject

Plugins/Importers/USDImporter/Source/USDExporter/Private/LevelSequenceExporterUSD.cpp, строка 355 · function

```
bool UE::LevelSequenceExporterUSD::Private::FLevelSequenceHidingSpawnRegister::HasSpawnedObject(const FSpawnedInstanceKey & InstanceKey) const
```

Возвращает результат SpawnableInstances.Contains с аргументами InstanceKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 355–358

```
357 Возвращает SpawnableInstances.Contains(InstanceKey)
```

<a id="sym-405911"></a>

## UE::LevelSequenceExporterUSD::Private::FLevelSequenceHidingSpawnRegister::DeleteSpawns

Plugins/Importers/USDImporter/Source/USDExporter/Private/LevelSequenceExporterUSD.cpp, строка 360 · function

```
void UE::LevelSequenceExporterUSD::Private::FLevelSequenceHidingSpawnRegister::DeleteSpawns(TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 360–386

```
362 Записывает в bDestroyingJustHides значение false
363 Вызывает CleanUp(SharedPlaybackState)
371 Объявляет — TArray<UObject*> ObjectsToDelete;
372 Перебор — for (TPair<FSpawnedInstanceKey, TArray<UObject*>>& Pair : SpawnableInstances)
374   Вызывает ObjectsToDelete.Append(Pair.Value)
376 Перебор — for (UObject* Object : ObjectsToDelete)
378   Если (Object)
383     Вызывает DestroySpawnedObject(*Object, nullptr)
```

<a id="sym-405912"></a>

## UE::LevelSequenceExporterUSD::Private::FLevelSequenceExportContext::FLevelSequenceExportContext

Plugins/Importers/USDImporter/Source/USDExporter/Private/LevelSequenceExporterUSD.cpp, строка 410 · function

```
UE::LevelSequenceExporterUSD::Private::FLevelSequenceExportContext::FLevelSequenceExportContext(ULevelSequence & InSequence,TSharedRef<ISequencer> InSequencer,TSharedRef<FLevelSequenceHidingSpawnRegister> InSpawnRegister)
```

AST · строки 410–419

```
415 Инициализирует — : RootSequence(InSequence) , Sequencer(InSequencer) , SpawnRegister(InSpawnRegister)
418 Пустое тело функции.
```

<a id="sym-405913"></a>

## UE::LevelSequenceExporterUSD::Private::FLevelSequenceExportContext::FLevelSequenceExportContext

Plugins/Importers/USDImporter/Source/USDExporter/Private/LevelSequenceExporterUSD.cpp, строка 421 · prototype

```
UE::LevelSequenceExporterUSD::Private::FLevelSequenceExportContext::FLevelSequenceExportContext()
```

Явное объявление · строки 421–421

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-405914"></a>

## UE::LevelSequenceExporterUSD::Private::FLevelSequenceExportContext::FLevelSequenceExportContext

Plugins/Importers/USDImporter/Source/USDExporter/Private/LevelSequenceExporterUSD.cpp, строка 422 · prototype

```
UE::LevelSequenceExporterUSD::Private::FLevelSequenceExportContext::FLevelSequenceExportContext(const FLevelSequenceExportContext & Other)
```

Явное объявление · строки 422–422

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-405915"></a>

## UE::LevelSequenceExporterUSD::Private::FLevelSequenceExportContext::FLevelSequenceExportContext

Plugins/Importers/USDImporter/Source/USDExporter/Private/LevelSequenceExporterUSD.cpp, строка 423 · prototype

```
UE::LevelSequenceExporterUSD::Private::FLevelSequenceExportContext::FLevelSequenceExportContext(const FLevelSequenceExportContext && Other)
```

Явное объявление · строки 423–423

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-405916"></a>

## UE::LevelSequenceExporterUSD::Private::FLevelSequenceExportContext::operator =

Plugins/Importers/USDImporter/Source/USDExporter/Private/LevelSequenceExporterUSD.cpp, строка 424 · prototype

```
FLevelSequenceExportContext & UE::LevelSequenceExporterUSD::Private::FLevelSequenceExportContext::operator =(const FLevelSequenceExportContext & Other)
```

Явное объявление · строки 424–424

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-405917"></a>

## UE::LevelSequenceExporterUSD::Private::FLevelSequenceExportContext::operator =

Plugins/Importers/USDImporter/Source/USDExporter/Private/LevelSequenceExporterUSD.cpp, строка 425 · prototype

```
FLevelSequenceExportContext & UE::LevelSequenceExporterUSD::Private::FLevelSequenceExportContext::operator =(const FLevelSequenceExportContext && Other)
```

Явное объявление · строки 425–425

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-405918"></a>

## UE::LevelSequenceExporterUSD::Private::FLevelSequenceExportContext::~FLevelSequenceExportContext

Plugins/Importers/USDImporter/Source/USDExporter/Private/LevelSequenceExporterUSD.cpp, строка 460 · function

```
UE::LevelSequenceExporterUSD::Private::FLevelSequenceExportContext::~FLevelSequenceExportContext()
```

AST · строки 460–463

```
462 Вызывает SpawnRegister->DeleteSpawns(Sequencer->GetSharedPlaybackState())
```

<a id="sym-405919"></a>

## UE::LevelSequenceExporterUSD::Private::IsTrackAnimated

Plugins/Importers/USDImporter/Source/USDExporter/Private/LevelSequenceExporterUSD.cpp, строка 466 · function

```
bool UE::LevelSequenceExporterUSD::Private::IsTrackAnimated(const UMovieSceneTrack * Track)
```

AST · строки 466–484

```
468 Перебор — for (const UMovieSceneSection* Section : Track->GetAllSections())
477   Если (Section->IsActive())
479     Возвращает true
483 Возвращает false
```

<a id="sym-405920"></a>

## UE::LevelSequenceExporterUSD::Private::GetSequenceHierarchyInstances

Plugins/Importers/USDImporter/Source/USDExporter/Private/LevelSequenceExporterUSD.cpp, строка 486 · function

```
TMap<UMovieSceneSequence *,TArray<FMovieSceneSequenceID>> UE::LevelSequenceExporterUSD::Private::GetSequenceHierarchyInstances(UMovieSceneSequence & Sequence,ISequencer & Sequencer,FMovieSceneSequenceHierarchy & InOutHierarchyCache)
```

AST · строки 486–506

```
492 Объявляет — TMap<UMovieSceneSequence*, TArray<FMovieSceneSequenceID>> SequenceInstances;
494 Вызывает UMovieSceneCompiledDataManager::CompileHierarchy(&Sequence, &InOutHierarchyCache, EMovieSceneServerClientMask::All)
496 Вызывает SequenceInstances.FindOrAdd(&Sequence).Add(Sequencer.GetRootTemplateID())
497 Перебор — for (const TTuple<FMovieSceneSequenceID, FMovieSceneSubSequenceData>& Pair : InOutHierarchyCache.AllSubSequenceData())
499   Если (ULevelSequence* SubSequence = Cast<ULevelSequence>(Pair.Value.GetSequence()))
501     Вызывает SequenceInstances.FindOrAdd(SubSequence).Add(Pair.Key)
505 Возвращает SequenceInstances
```

<a id="sym-405921"></a>

## UE::LevelSequenceExporterUSD::Private::PreSpawnSpawnables

Plugins/Importers/USDImporter/Source/USDExporter/Private/LevelSequenceExporterUSD.cpp, строка 509 · function

```
TMap<UMovieSceneSequence *,TArray<FMovieSceneSequenceID>> UE::LevelSequenceExporterUSD::Private::PreSpawnSpawnables(FLevelSequenceExportContext & Context,UMovieSceneSequence & RootSequence)
```

AST · строки 509–596

```
514 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULevelSequenceExporterUsd::PreSpawnSpawnables)
516 Объявляет — FMovieSceneSequenceHierarchy HierarchyCache;
517 Объявляет — TMap<UMovieSceneSequence*, TArray<FMovieSceneSequenceID>> SequenceInstances = GetSequenceHierarchyInstances( RootSequence, Context.Sequencer.Get(), HierarchyCache );
523 Объявляет — UMovieSceneSequence* OrigRootSequence = Context.Sequencer->GetRootMovieSceneSequence();
524 Вызывает Context.Sequencer->ResetToNewRootSequence(RootSequence)
527 Перебор — for (TPair<UMovieSceneSequence*, TArray<FMovieSceneSequenceID>>& SequenceInstancePair : SequenceInstances)
529   Объявляет — const UMovieSceneSequence* Sequence = SequenceInstancePair.Key;
530   Если (!Sequence)
532     Переходит к следующей итерации — continue;
535   Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
536   Если (!MovieScene)
538     Переходит к следующей итерации — continue;
542   Перебор — for (FMovieSceneSequenceID SequenceInstance : SequenceInstancePair.Value)
544     Если (const FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences())
546       Объявляет — int32 BindingIndex = 0;
547       Объявляет — FGuid LastGuid;
548       Перебор — for (const FMovieSceneBindingReference& BindingReference : BindingReferences->GetAllReferences())
550         Если (LastGuid != BindingReference.ID)
552           Записывает в LastGuid значение BindingReference.ID
553           Записывает в BindingIndex значение 0
555         Если (BindingReference.CustomBinding && BindingReference.CustomBinding->WillSpawnObject(Context.Sequencer->GetSharedPlaybackState()))
558           Вызывает StaticCastSharedRef<FMovieSceneSpawnRegister>(Context.SpawnRegister) ->SpawnObject( BindingReference.ID, *MovieScene, SequenceInstance, Context.Sequencer->GetSharedPlaybackState(), BindingIndex++ )
575 Если (Context.ExportOptions->bExportSubsequencesAsLayers)
577   Перебор — for (TPair<UMovieSceneSequence*, TArray<FMovieSceneSequenceID>>& SequenceInstancePair : SequenceInstances)
579     Объявляет — UMovieSceneSequence* Sequence = SequenceInstancePair.Key;
580     Если (!Sequence || Sequence == &RootSequence)
582       Переходит к следующей итерации — continue;
585     Вызывает PreSpawnSpawnables(Context, *Sequence)
590 Если (OrigRootSequence)
592   Вызывает Context.Sequencer->ResetToNewRootSequence(*OrigRootSequence)
595 Возвращает SequenceInstances
```

<a id="sym-405922"></a>

## UE::LevelSequenceExporterUSD::Private::CollectEditorSelection

Plugins/Importers/USDImporter/Source/USDExporter/Private/LevelSequenceExporterUSD.cpp, строка 601 · function

```
void UE::LevelSequenceExporterUSD::Private::CollectEditorSelection(const FLevelSequenceHidingSpawnRegister & SpawnRegister,TArray<AActor * > & OutSelectedSpawnableActors,TArray<AActor * > & OutSelectedNonSpawnableActors,TArray<UE::MovieScene::FFixedObjectBindingID> & OutSelectedSpawnableBindings)
```

AST · строки 601–666

```
608 Вызывает OutSelectedSpawnableActors.Reset()
609 Вызывает OutSelectedNonSpawnableActors.Reset()
610 Вызывает OutSelectedSpawnableBindings.Reset()
614 Объявляет — USelection* ActorSelection = GEditor->GetSelectedActors();
615 Вызывает ActorSelection->GetSelectedObjects(OutSelectedNonSpawnableActors)
617 Вызывает OutSelectedSpawnableActors.Reserve(OutSelectedNonSpawnableActors.Num())
619 Объявляет — TArray<UE::MovieScene::FFixedObjectBindingID> SpawnableBindings;
620 Перебор — for (const TWeakPtr<ISequencer>& Sequencer : FLevelEditorSequencerIntegration::Get().GetSequencers())
622   Если (TSharedPtr<ISequencer> PinnedSequencer = Sequencer.Pin())
625     Цикл — for (int32 Index = OutSelectedNonSpawnableActors.Num() - 1; Index >= 0; --Index)
627       Объявляет — AActor* Actor = OutSelectedNonSpawnableActors[Index];
629       Объявляет — TArray<FMovieSceneObjectBindingID> Bindings;
630       Вызывает PinnedSequencer->GetEvaluationState()->FilterObjectBindings(Actor, *PinnedSequencer, &Bindings)
632       Вызывает OutSelectedSpawnableBindings.Reserve(Bindings.Num() + OutSelectedSpawnableBindings.Num())
633       Перебор — for (const FMovieSceneObjectBindingID& Binding : Bindings)
638         Объявляет — const bool bIsSpawnable = SpawnRegister.HasSpawnedObject(FSpawnedInstanceKey(Binding.GetGuid(), 0));
639         Если (!bIsSpawnable)
641           Переходит к следующей итерации — continue;
648         Объявляет — UE::MovieScene::FFixedObjectBindingID NewBinding;
649         Если (Binding.IsFixedBinding())
651           Записывает в NewBinding значение Binding.ReinterpretAsFixed()
653         Иначе
655           Записывает в NewBinding значение Binding.ResolveToFixed(Binding.GetRelativeSequenceID(), *PinnedSequencer)
657         Вызывает OutSelectedSpawnableBindings.Add(NewBinding)
658         Вызывает OutSelectedSpawnableActors.Add(Actor)
660         Объявляет — const int32 Count = 1;
661         Вызывает OutSelectedNonSpawnableActors.RemoveAt(Index, Count, EAllowShrinking::No)
```

<a id="sym-405923"></a>

## UE::LevelSequenceExporterUSD::Private::TransferSpawnableSelection

Plugins/Importers/USDImporter/Source/USDExporter/Private/LevelSequenceExporterUSD.cpp, строка 668 · function

```
void UE::LevelSequenceExporterUSD::Private::TransferSpawnableSelection(ISequencer & Sequencer,const TArray<UE::MovieScene::FFixedObjectBindingID> & SelectedSpawnableBindings,TArray<AActor * > & OutSelectedActors)
```

AST · строки 668–701

```
674 Объявляет — USelection* ActorSelection = GEditor->GetSelectedActors();
675 Если (!ensure(ActorSelection))
677   Завершает вызов без значения
679 Вызывает ActorSelection->Modify()
680 Вызывает ActorSelection->BeginBatchSelectOperation()
682 Вызывает OutSelectedActors.Reset()
684 Перебор — for (const UE::MovieScene::FFixedObjectBindingID& FixedBinding : SelectedSpawnableBindings)
686   Объявляет — FMovieSceneObjectBindingID BindingID{FixedBinding};
687   Объявляет — TArrayView<TWeakObjectPtr<UObject>> BoundObjects = BindingID.ResolveBoundObjects(FixedBinding.SequenceID, Sequencer);
688   Перебор — for (const TWeakObjectPtr<UObject>& BoundObject : BoundObjects)
690     Если (AActor* Actor = Cast<AActor>(BoundObject.Get()))
692       Вызывает ActorSelection->Select(Actor)
694       Вызывает OutSelectedActors.Add(Actor)
699 Объявляет — const bool bNotify = true;
700 Вызывает ActorSelection->EndBatchSelectOperation(bNotify)
```

<a id="sym-405924"></a>

## UE::LevelSequenceExporterUSD::Private::RestoreEditorSelection

Plugins/Importers/USDImporter/Source/USDExporter/Private/LevelSequenceExporterUSD.cpp, строка 703 · function

```
void UE::LevelSequenceExporterUSD::Private::RestoreEditorSelection(const TArray<AActor * > & SelectedNonSpawnableActors,const TArray<UE::MovieScene::FFixedObjectBindingID> & SelectedSpawnableBindings)
```

AST · строки 703–745

```
708 Объявляет — USelection* ActorSelection = GEditor->GetSelectedActors();
709 Если (!ensure(ActorSelection))
711   Завершает вызов без значения
713 Вызывает ActorSelection->Modify()
714 Вызывает ActorSelection->BeginBatchSelectOperation()
715 Вызывает ActorSelection->DeselectAll()
717 Перебор — for (AActor* Actor : SelectedNonSpawnableActors)
719   Вызывает ActorSelection->Select(Actor)
724 Перебор — for (const TWeakPtr<ISequencer>& Sequencer : FLevelEditorSequencerIntegration::Get().GetSequencers())
726   Если (TSharedPtr<ISequencer> PinnedSequencer = Sequencer.Pin())
728     Перебор — for (const UE::MovieScene::FFixedObjectBindingID& FixedBinding : SelectedSpawnableBindings)
730       Объявляет — FMovieSceneObjectBindingID BindingID{FixedBinding};
731       Объявляет — TArrayView<TWeakObjectPtr<UObject>> BoundObjects = BindingID.ResolveBoundObjects(FixedBinding.SequenceID, *PinnedSequencer);
732       Перебор — for (const TWeakObjectPtr<UObject>& BoundObject : BoundObjects)
734         Если (AActor* Actor = Cast<AActor>(BoundObject.Get()))
736           Вызывает ActorSelection->Select(Actor)
743 Объявляет — const bool bNotify = true;
744 Вызывает ActorSelection->EndBatchSelectOperation(bNotify)
```

<a id="sym-405925"></a>

## UE::LevelSequenceExporterUSD::Private::ExportAudioTrack

Plugins/Importers/USDImporter/Source/USDExporter/Private/LevelSequenceExporterUSD.cpp, строка 760 · function

```
void UE::LevelSequenceExporterUSD::Private::ExportAudioTrack(const UMovieSceneAudioTrack & AudioTrack,const FMovieSceneSequenceTransform & SequenceTransform,UE::FUsdPrim & Prim,UsdUtils::TCaseSensitiveStringMap<int32> & AudioTracksPerPrim)
```

AST · строки 760–809

```
767 Объявляет — FString PrimPath = Prim.GetPrimPath().GetString();
769 Объявляет — const TArray<UMovieSceneSection*>& Sections = AudioTrack.GetAudioSections();
770 Если (Sections.Num() > 1)
776   Вызывает USD_LOG_USERWARNING(FText::Format( LOCTEXT( "MultipleAudioSections", "The audio track '{0}' has {1} sections, but only the first audio section of an audio track can be written out to USD for now" ), FText::FromString(AudioTrack.GetPathName()), Sections.Num() ))
786 Если (Sections.Num() > 0)
788   Если (UMovieSceneAudioSection* AudioSection = Cast<UMovieSceneAudioSection>(Sections[0]))
790     Вызывает UnrealToUsd::ConvertAudioSection(*AudioSection, SequenceTransform, Prim)
791     Обновляет AudioTracksPerPrim.FindOrAdd(PrimPath) операцией += с 1
795 Если (int32* SourceTracksForPrim = AudioTracksPerPrim.Find(PrimPath))
797   Если (*SourceTracksForPrim > 1)
799     Вызывает USD_LOG_USERWARNING(FText::Format( LOCTEXT( "MultipleAudioTracks", "Exporting multiple audio tracks (like '{0}') to the same prim ('{1}') is currently not supported and may lead to incorrect output" ), FText::FromString(AudioTrack.GetPathName()), FText::FromString(PrimPath) ))
```

<a id="sym-405926"></a>

## UE::LevelSequenceExporterUSD::Private::GenerateBakersForMovieScene

Plugins/Importers/USDImporter/Source/USDExporter/Private/LevelSequenceExporterUSD.cpp, строка 814 · function

```
void UE::LevelSequenceExporterUSD::Private::GenerateBakersForMovieScene(FLevelSequenceExportContext & Context,UMovieSceneSequence & MovieSceneSequence,const TMap<UMovieSceneSequence *,TArray<FMovieSceneSequenceID>> & SequenceInstances,const FMovieSceneSequenceHierarchy & HierarchyCache,UE::FUsdStage & UsdStage,TMap<USceneComponent *,FCombinedComponentBakers> & InOutComponentBakers)
```

AST · строки 814–1367

```
823 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULevelSequenceExporterUsd::GenerateBakersForMovieScene)
825 Объявляет — UMovieScene* MovieScene = MovieSceneSequence.GetMovieScene();
826 Если (!MovieScene)
828   Завершает вызов без значения
835 Объявляет — TMap<UObject*, FSpawnedInstanceKey> BoundObjects;
842 Объявляет — TMap<FSpawnedInstanceKey, const FMovieSceneDynamicBinding*> DynamicBindings;
844 Объявляет — const TArray<FMovieSceneSequenceID>* InstancesOfThisSequence = SequenceInstances.Find(&MovieSceneSequence);
845 Если (!InstancesOfThisSequence)
847   Завершает вызов без значения
850 Объявляет — UMovieSceneSequence* RootSequence = Context.Sequencer->GetRootMovieSceneSequence();
851 Если (!RootSequence)
853   Завершает вызов без значения
858 Вызывает PreSpawnSpawnables(Context, MovieSceneSequence)
860 Перебор — for (FMovieSceneSequenceID SequenceInstance : *InstancesOfThisSequence)
862   Объявляет — FMovieSceneObjectCache& ObjectCache = Context.Sequencer->GetEvaluationState()->GetObjectCache(SequenceInstance);
865   Объявляет — int32 NumPossessables = MovieScene->GetPossessableCount();
866   Цикл — for (int32 Index = 0; Index < NumPossessables; ++Index)
868     Объявляет — const FMovieScenePossessable& Possessable = MovieScene->GetPossessable(Index);
869     Объявляет — const FGuid& Guid = Possessable.GetGuid();
871     Объявляет — UObject* BoundObject = nullptr;
876     Если (const FMovieSceneBindingReferences* BindingReferences = MovieSceneSequence.GetBindingReferences())
878       Объявляет — int32 BindingIndex = 0;
879       Объявляет — FGuid LastGuid;
880       Перебор — for (const FMovieSceneBindingReference& BindingReference : BindingReferences->GetAllReferences())
882         Если (LastGuid != BindingReference.ID)
884           Записывает в LastGuid значение BindingReference.ID
885           Записывает в BindingIndex значение 0
887         Если (BindingReference.CustomBinding)
889           Если (BindingReference.CustomBinding->WillSpawnObject(Context.Sequencer->GetSharedPlaybackState()))
891             Записывает в BoundObject значение Context.SpawnRegister->FindSpawnedObject(Guid, SequenceInstance, BindingIndex++).Get()
892             Если (!BoundObject)
894               Переходит к следующей итерации — continue;
897             Если (BoundObject && (BoundObject->IsA<USceneComponent>() || BoundObject->IsA<AActor>()))
899               Вызывает BoundObjects.Add(BoundObject, FSpawnedInstanceKey(Guid, BindingIndex))
903           Если (UMovieSceneSpawnableDirectorBlueprintBinding* SpawnableDirectorBlueprintBinding = Cast< UMovieSceneSpawnableDirectorBlueprintBinding>( BindingReference.CustomBinding->AsSpawnable(Context.Sequencer->GetSharedPlaybackState()) ))
908             Если (SpawnableDirectorBlueprintBinding->DynamicBinding.Function)
910               Вызывает DynamicBindings.Add(FSpawnedInstanceKey(Guid, BindingIndex), &SpawnableDirectorBlueprintBinding->DynamicBinding)
914           Если (UMovieSceneReplaceableDirectorBlueprintBinding* ReplaceableDirectorBlueprintBinding = Cast< UMovieSceneReplaceableDirectorBlueprintBinding>(BindingReference.CustomBinding))
917             Если (ReplaceableDirectorBlueprintBinding->DynamicBinding.Function)
919               Вызывает DynamicBindings.Add( FSpawnedInstanceKey(Guid, BindingIndex), &ReplaceableDirectorBlueprintBinding->DynamicBinding )
933     Объявляет — TArrayView<TWeakObjectPtr<UObject>> ObjectWeakPtrs = ObjectCache.FindBoundObjects(Guid, *Context.Sequencer);
934     Если (ObjectWeakPtrs.Num() > 0)
936       Записывает в BoundObject значение ObjectWeakPtrs[0].Get()
939     Если (BoundObject && (BoundObject->IsA<USceneComponent>() || BoundObject->IsA<AActor>()))
941       Вызывает BoundObjects.Add(BoundObject, FSpawnedInstanceKey(Guid, 0))
950 Если (bExportAnimationsFromAllComponents)
952   Объявляет — TMap<UObject*, FSpawnedInstanceKey> NewEntries;
953   Перебор — for (const TPair<UObject*, FSpawnedInstanceKey>& Pair : BoundObjects)
955     Если (AActor* Actor = Cast<AActor>(Pair.Key))
957       Если (USceneComponent* Root = Actor->GetRootComponent())
959         Объявляет — const bool bIncludeAllDescendants = true;
960         Объявляет — TArray<USceneComponent*> Children;
961         Вызывает Root->GetChildrenComponents(bIncludeAllDescendants, Children)
963         Перебор — for (USceneComponent* Child : Children)
966           Если (!Child || !Child->IsVisibleInEditor() || Child->IsVisualizationComponent())
968             Переходит к следующей итерации — continue;
971           Вызывает NewEntries.Add(Child, FSpawnedInstanceKey{})
976   Вызывает NewEntries.Append(BoundObjects)
977   Вызывает NewEntries.Remove(nullptr)
978   Вызывает Swap(NewEntries, BoundObjects)
982 Перебор — for (const TPair<UObject*, FSpawnedInstanceKey>& Pair : BoundObjects)
984   Объявляет — UObject* BoundObject = Pair.Key;
985   Объявляет — const FSpawnedInstanceKey& InstanceKey = Pair.Value;
989   Объявляет — USceneComponent* BoundComponent = nullptr;
990   Объявляет — AActor* BoundActor = nullptr;
991   Если (USceneComponent* Component = Cast<USceneComponent>(BoundObject))
993     Записывает в BoundComponent значение Component
994     Записывает в BoundActor значение BoundComponent->GetOwner()
996   Иначе
996     Если (AActor* Actor = Cast<AActor>(BoundObject))
998       Записывает в BoundActor значение Actor
999       Записывает в BoundComponent значение Actor->GetRootComponent()
1002   Если (!BoundComponent || !BoundActor)
1004     Переходит к следующей итерации — continue;
1006   Если (Context.ExportOptions->bSelectionOnly && !Context.SelectedActors.Contains(BoundActor))
1008     Переходит к следующей итерации — continue;
1011   Объявляет — FString PrimPath = UsdUtils::GetPrimPathForObject( BoundComponent, TEXT(""), Context.ExportOptions && Context.ExportOptions->LevelExportOptions.bExportActorFolders, Context.ExportOptions->LevelExportOptions.RootPrimName );
1017   Если (PrimPath.IsEmpty())
1019     Переходит к следующей итерации — continue;
1025   Если (const FMovieSceneDynamicBinding* DynamicBinding = DynamicBindings.FindRef(InstanceKey))
1027     Если (const FMovieSceneDynamicBindingPayloadVariable* FoundPrimPathPayload = DynamicBinding->PayloadVariables.Find(TEXT("PrimPath")))
1029       Объявляет — FString PrimPathInSourceStage = FoundPrimPathPayload->Value;
1030       Если (!PrimPathInSourceStage.IsEmpty())
1032         Объявляет — AActor* PossibleParentStageActor = BoundActor;
1033         Цикл с условием — while (PossibleParentStageActor && !PossibleParentStageActor->IsA<AUsdStageActor>())
1035           Записывает в PossibleParentStageActor значение PossibleParentStageActor->GetAttachParentActor()
1040         Если (AUsdStageActor* StageActor = Cast<AUsdStageActor>(PossibleParentStageActor))
1042           Объявляет — FString ParentStageActorPrimPathOnExport = UsdUtils::GetPrimPathForObject( StageActor, TEXT(""), Context.ExportOptions && Context.ExportOptions->LevelExportOptions.bExportActorFolders, Context.ExportOptions->LevelExportOptions.RootPrimName );
1048           Если (!ParentStageActorPrimPathOnExport.IsEmpty())
1050             Объявляет — UE::FSdfPath SdfPrimPathInSourceStage{*PrimPathInSourceStage};
1052             Объявляет — UE::FUsdStage LoadedStage = StageActor->GetBaseUsdStage();
1053             Объявляет — UE::FSdfPath DefaultPrimPath = LoadedStage.GetDefaultPrim().GetPrimPath();
1055             Если (!LoadedStage.GetRootLayer().IsAnonymous() && !DefaultPrimPath.IsEmpty() && SdfPrimPathInSourceStage.HasPrefix(DefaultPrimPath))
1059               Объявляет — UE::FSdfPath RelativePrimPathInSourceStage = SdfPrimPathInSourceStage.MakeRelativePath(DefaultPrimPath);
1061               Объявляет — FString PrimPathRelativeToParentStageActor = UE::FSdfPath{*ParentStageActorPrimPathOnExport} .AppendPath(RelativePrimPathInSourceStage) .GetString();
1065               Если (!PrimPathRelativeToParentStageActor.IsEmpty())
1067                 Записывает в PrimPath значение PrimPathRelativeToParentStageActor
1070             Иначе
1072               Вызывает USD_LOG_USERWARNING(FText::Format( LOCTEXT( "NonIdealComposition", "Exported animation for prim '{0}' may not compose correctly with the prims from referenced layer '{1}' on the exported stage for the LevelSequence '{2}'. For best results, make sure the referenced layer is saved to disk (i.e. not anonymous), has a defaultPrim setup, and that the animation tracks are only bound to prims that are descendents of the defaultPrim." ), FText::FromString(PrimPathInSourceStage), FText::FromString(LoadedStage.GetRootLayer().GetIdentifier()), FText::FromString(Context.RootSequence.GetPathName()) ))
1088   Объявляет — auto GetPrimForComponent = [&Context, &UsdStage](const USceneComponent& Component, FString* PrimPathStr = nullptr) -> UE::FUsdPrim { FString PrimPath = PrimPathStr ? *PrimPathStr : UsdUtils::GetPrimPathForObject( &Component, TEXT(""), Context.ExportOptions && Context.ExportOptions->LevelExportOptions.bExportActorFolders, Context.ExportOptions->LevelExportOptions.RootPrimName ); if (PrimPath.IsEmpty()) { return {}; } FString SchemaName = UsdUtils::GetSchemaNameForComponent(Component); if (SchemaName.IsEmpty()) { return {}; } // We will define a prim here so that we can apply schemas and use the shortcut CreateXAttribute functions, // and not have to worry about attribute names and types. Later on we will convert these prims back into just 'overs' though UE::FUsdPrim Prim = UsdStage.DefinePrim(UE::FSdfPath{*PrimPath}, *SchemaName); // For the spot light case we also have to author our API schema here, or else our property bakers will fail to see this // as a valid prim for a spot light if (Prim && Component.IsA<USpotLightComponent>()) { Prim.ApplyAPI(TEXT("ShapingAPI")); } return Prim; };
1122   Объявляет — UE::FUsdPrim Prim = GetPrimForComponent(*BoundComponent, &PrimPath);
1123   Если (!Prim)
1125     Переходит к следующей итерации — continue;
1128   Объявляет — TFunction<void(UnrealToUsd::FComponentBaker&)> AddBaker = [&InOutComponentBakers, &BoundComponent](UnrealToUsd::FComponentBaker& Baker) { // If we made a baker and we don't have one of this type for this component yet, add its lambda to the array FCombinedComponentBakers& ExistingBakers = InOutComponentBakers.FindOrAdd(BoundComponent); if (Baker.BakerType != UnrealToUsd::EBakingType::None && !EnumHasAnyFlags(ExistingBakers.CombinedBakingType, Baker.BakerType)) { ExistingBakers.Bakers.Add(Baker); ExistingBakers.CombinedBakingType |= Baker.BakerType; } };
1139   Объявляет — const bool bBakeAsSkeletal = !Context.ExportOptions->LevelExportOptions.AssetOptions.bConvertSkeletalToNonSkeletal;
1140   Объявляет — TFunction<void(UnrealToUsd::FComponentBaker&)> GenerateSkeletalBaker = [&UsdStage, &BoundComponent, &PrimPath, &Prim, bBakeAsSkeletal](UnrealToUsd::FComponentBaker& InOutBaker) { if (USkeletalMeshComponent* SkeletalBoundComponent = Cast<USkeletalMeshComponent>(BoundComponent)) { if (bBakeAsSkeletal) { UE::FUsdPrim SkelAnimPrim = UsdStage.DefinePrim(UE::FSdfPath{*PrimPath}.AppendChild(TEXT("Anim")), TEXT("SkelAnimation")); UE::FUsdPrim SkeletonPrim = UsdStage.DefinePrim( UE::FSdfPath{*PrimPath}.AppendChild(UnrealIdentifiers::ExportedSkeletonPrimName), TEXT("Skeleton") ); if (SkelAnimPrim && SkeletonPrim) { UnrealToUsd::CreateSkeletalAnimationBaker(SkeletonPrim, SkelAnimPrim, *SkeletalBoundComponent, InOutBaker); } else { USD_LOG_WARNING(TEXT("Failed to generate Skeleton or SkelAnimation prim when baking out SkelRoot '%s'"), *PrimPath); } } else { // Convert the prim for the skeletal mesh component from SkelRoot to Mesh Prim.SetTypeName(TEXT("Mesh")); UnrealToUsd::CreateSkeletalAnimationToMeshBaker(Prim, *SkeletalBoundComponent, InOutBaker); } } };
1172   Объявляет — bool bHasTransformBaker = false;
1173   Объявляет — bool bHasSkeletalBaker = false;
1175   Если (ACameraRig_Rail* RailActor = Cast<ACameraRig_Rail>(BoundObject))
1179     Объявляет — const static FString TransformPropertyPath = UnrealIdentifiers::TransformPropertyName.ToString();
1180     Объявляет — USceneComponent* RailMountComponent = RailActor->GetDefaultAttachComponent();
1181     Объявляет — UE::FUsdPrim RailMountPrim = GetPrimForComponent(*RailMountComponent);
1182     Если (RailMountPrim)
1184       Объявляет — UnrealToUsd::FComponentBaker Baker;
1185       Если (UnrealToUsd::CreateComponentPropertyBaker(RailMountPrim, *RailMountComponent, TransformPropertyPath, Baker))
1187         Вызывает AddBaker(Baker)
1188         Записывает в bHasTransformBaker значение true
1193   Объявляет — UsdUtils::TCaseSensitiveStringMap<int32> AudioTracksPerPrim;
1194   Если (const FMovieSceneBinding* Binding = MovieScene->FindBinding(InstanceKey.Key))
1196     Перебор — for (const UMovieSceneTrack* Track : Binding->GetTracks())
1200       Если (!Track || (!IsTrackAnimated(Track) && !Track->IsA<UMovieSceneSpawnTrack>()))
1202         Переходит к следующей итерации — continue;
1205       Объявляет — UnrealToUsd::FComponentBaker Baker;
1207       Если (const UMovieScenePropertyTrack* PropertyTrack = Cast<UMovieScenePropertyTrack>(Track))
1209         Объявляет — const FString PropertyPath = PropertyTrack->GetPropertyPath().ToString();
1210         Вызывает UnrealToUsd::CreateComponentPropertyBaker(Prim, *BoundComponent, PropertyPath, Baker)
1212       Иначе
1212         Если (Track->IsA<UMovieSceneSpawnTrack>())
1217           Объявляет — const static FString PropertyPath = UnrealIdentifiers::HiddenPropertyName.ToString();
1218           Вызывает UnrealToUsd::CreateComponentPropertyBaker(Prim, *BoundComponent, PropertyPath, Baker)
1222         Иначе
1222           Если (Track->IsA<UMovieSceneSkeletalAnimationTrack>() || Track->IsA<UMovieSceneControlRigParameterTrack>())
1224             Вызывает GenerateSkeletalBaker(Baker)
1228           Иначе
1228             Если (Track->IsA<UMovieScene3DAttachTrack>())
1230               Объявляет — const static FString PropertyPath = UnrealIdentifiers::TransformPropertyName.ToString();
1231               Вызывает UnrealToUsd::CreateComponentPropertyBaker(Prim, *BoundComponent, PropertyPath, Baker)
1233             Иначе
1233               Если (const UMovieSceneAudioTrack* AudioTrack = Cast<UMovieSceneAudioTrack>(Track))
1235                 Объявляет — FMovieSceneSequenceID InstanceID = Context.Sequencer->GetRootTemplateID();
1236                 Если (InstancesOfThisSequence && InstancesOfThisSequence->Num() > 0)
1238                   Записывает в InstanceID значение (*InstancesOfThisSequence)[0]
1241                 Объявляет — FMovieSceneSequenceTransform SequenceTransform;
1242                 Если (const FMovieSceneSubSequenceData* SubSequenceData = HierarchyCache.FindSubData(InstanceID))
1244                   Записывает в SequenceTransform значение SubSequenceData->RootToSequenceTransform
1253                 Вызывает ExportAudioTrack(*AudioTrack, SequenceTransform, Prim, AudioTracksPerPrim)
1256       Вызывает AddBaker(Baker)
1258       Если (Baker.BakerType == UnrealToUsd::EBakingType::Transform)
1260         Записывает в bHasTransformBaker значение true
1262       Иначе
1262         Если (Baker.BakerType == UnrealToUsd::EBakingType::Skeletal)
1264           Записывает в bHasSkeletalBaker значение true
1275   Если (!bHasTransformBaker)
1278     Объявляет — bool bHasSocketAttachment = false;
1279     Объявляет — USceneComponent* Iterator = BoundComponent;
1280     Цикл с условием — while (Iterator)
1282       Если (Iterator->GetAttachSocketName() != NAME_None)
1284         Записывает в bHasSocketAttachment значение true
1285         Выходит из ближайшего цикла или switch — break;
1288       Если (AActor* OwnerActor = Iterator->GetOwner())
1290         Если (OwnerActor->GetRootComponent() == Iterator)
1293           Выходит из ближайшего цикла или switch — break;
1297       Записывает в Iterator значение Iterator->GetAttachParent()
1300     Если (bHasSocketAttachment)
1302       Объявляет — UnrealToUsd::FComponentBaker Baker;
1304       Объявляет — const static FString PropertyPath = UnrealIdentifiers::TransformPropertyName.ToString();
1305       Вызывает UnrealToUsd::CreateComponentPropertyBaker(Prim, *BoundComponent, PropertyPath, Baker)
1307       Вызывает AddBaker(Baker)
1314   Если (!bHasSkeletalBaker)
1316     Если (USkeletalMeshComponent* SkeletalBoundComponent = Cast<USkeletalMeshComponent>(BoundComponent))
1318       Объявляет — const bool bNeedsSkeletalBaker = SkeletalBoundComponent->HasValidAnimationInstance() || SkeletalBoundComponent->LeaderPoseComponent.IsValid() || (SkeletalBoundComponent->GetAnimationMode() == EAnimationMode::AnimationBlueprint && SkeletalBoundComponent->AnimClass);
1323       Если (bNeedsSkeletalBaker)
1325         Объявляет — UnrealToUsd::FComponentBaker Baker;
1327         Вызывает GenerateSkeletalBaker(Baker)
1329         Вызывает AddBaker(Baker)
1342 Перебор — for (const UMovieSceneTrack* Track : MovieScene->GetTracks())
1344   Объявляет — const UMovieSceneSubTrack* SubTrack = Cast<const UMovieSceneSubTrack>(Track);
1345   Если (!SubTrack)
1347     Переходит к следующей итерации — continue;
1350   Перебор — for (const UMovieSceneSection* Section : SubTrack->GetAllSections())
1352     Объявляет — const UMovieSceneSubSection* SubSection = Cast<const UMovieSceneSubSection>(Section);
1353     Если (!SubSection)
1355       Переходит к следующей итерации — continue;
1358     Объявляет — UMovieSceneSequence* SubSequence = SubSection->GetSequence();
1359     Если (!SubSequence)
1361       Переходит к следующей итерации — continue;
1364     Вызывает GenerateBakersForMovieScene(Context, *SubSequence, SequenceInstances, HierarchyCache, UsdStage, InOutComponentBakers)
```

<a id="sym-405927"></a>

## UE::LevelSequenceExporterUSD::Private::GenerateBakersForMovieScene::__anoncf334ffc0102

Plugins/Importers/USDImporter/Source/USDExporter/Private/LevelSequenceExporterUSD.cpp, строка 1089 · function

```
UE::FUsdPrim UE::LevelSequenceExporterUSD::Private::GenerateBakersForMovieScene::__anoncf334ffc0102(const USceneComponent& Component, FString* PrimPathStr = nullptr)
```

Лямбда AST · строки 1089–1120

```
1088 Захват лямбды — [&Context, &UsdStage]
1090 Объявляет — FString PrimPath = PrimPathStr ? *PrimPathStr : UsdUtils::GetPrimPathForObject( &Component, TEXT(""), Context.ExportOptions && Context.ExportOptions->LevelExportOptions.bExportActorFolders, Context.ExportOptions->LevelExportOptions.RootPrimName );
1097 Если (PrimPath.IsEmpty())
1099   Возвращает {}
1102 Объявляет — FString SchemaName = UsdUtils::GetSchemaNameForComponent(Component);
1103 Если (SchemaName.IsEmpty())
1105   Возвращает {}
1110 Объявляет — UE::FUsdPrim Prim = UsdStage.DefinePrim(UE::FSdfPath{*PrimPath}, *SchemaName);
1114 Если (Prim && Component.IsA<USpotLightComponent>())
1116   Вызывает Prim.ApplyAPI(TEXT("ShapingAPI"))
1119 Возвращает Prim
```

<a id="sym-405928"></a>

## UE::LevelSequenceExporterUSD::Private::GenerateBakersForMovieScene::__anoncf334ffc0202

Plugins/Importers/USDImporter/Source/USDExporter/Private/LevelSequenceExporterUSD.cpp, строка 1129 · function

```
UE::LevelSequenceExporterUSD::Private::GenerateBakersForMovieScene::__anoncf334ffc0202(UnrealToUsd::FComponentBaker& Baker)
```

Лямбда AST · строки 1129–1137

```
1128 Захват лямбды — [&InOutComponentBakers, &BoundComponent]
1131 Объявляет — FCombinedComponentBakers& ExistingBakers = InOutComponentBakers.FindOrAdd(BoundComponent);
1132 Если (Baker.BakerType != UnrealToUsd::EBakingType::None && !EnumHasAnyFlags(ExistingBakers.CombinedBakingType, Baker.BakerType))
1134   Вызывает ExistingBakers.Bakers.Add(Baker)
1135   Обновляет ExistingBakers.CombinedBakingType операцией |= с Baker.BakerType
```

<a id="sym-405929"></a>

## UE::LevelSequenceExporterUSD::Private::GenerateBakersForMovieScene::__anoncf334ffc0302

Plugins/Importers/USDImporter/Source/USDExporter/Private/LevelSequenceExporterUSD.cpp, строка 1142 · function

```
UE::LevelSequenceExporterUSD::Private::GenerateBakersForMovieScene::__anoncf334ffc0302(UnrealToUsd::FComponentBaker& InOutBaker)
```

Лямбда AST · строки 1142–1170

```
1141 Захват лямбды — [&UsdStage, &BoundComponent, &PrimPath, &Prim, bBakeAsSkeletal]
1143 Если (USkeletalMeshComponent* SkeletalBoundComponent = Cast<USkeletalMeshComponent>(BoundComponent))
1145   Если (bBakeAsSkeletal)
1147     Объявляет — UE::FUsdPrim SkelAnimPrim = UsdStage.DefinePrim(UE::FSdfPath{*PrimPath}.AppendChild(TEXT("Anim")), TEXT("SkelAnimation"));
1149     Объявляет — UE::FUsdPrim SkeletonPrim = UsdStage.DefinePrim( UE::FSdfPath{*PrimPath}.AppendChild(UnrealIdentifiers::ExportedSkeletonPrimName), TEXT("Skeleton") );
1154     Если (SkelAnimPrim && SkeletonPrim)
1156       Вызывает UnrealToUsd::CreateSkeletalAnimationBaker(SkeletonPrim, SkelAnimPrim, *SkeletalBoundComponent, InOutBaker)
1158     Иначе
1160       Вызывает USD_LOG_WARNING(TEXT("Failed to generate Skeleton or SkelAnimation prim when baking out SkelRoot '%s'"), *PrimPath)
1163   Иначе
1166     Вызывает Prim.SetTypeName(TEXT("Mesh"))
1167     Вызывает UnrealToUsd::CreateSkeletalAnimationToMeshBaker(Prim, *SkeletalBoundComponent, InOutBaker)
```

<a id="sym-405930"></a>

## UE::LevelSequenceExporterUSD::Private::BakeMovieSceneSequence

Plugins/Importers/USDImporter/Source/USDExporter/Private/LevelSequenceExporterUSD.cpp, строка 1370 · function

```
void UE::LevelSequenceExporterUSD::Private::BakeMovieSceneSequence(FLevelSequenceExportContext & Context,UMovieSceneSequence & MovieSceneSequence,UE::FUsdStage & UsdStage,const TMap<USceneComponent *,FCombinedComponentBakers> & ComponentBakers)
```

AST · строки 1370–1501

```
1377 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULevelSequenceExporterUsd::BakeMovieSceneSequence)
1379 Объявляет — UMovieScene* MovieScene = MovieSceneSequence.GetMovieScene();
1380 Если (!MovieScene)
1382   Завершает вызов без значения
1387 Записывает в Context.SpawnRegister->bDestroyingJustHides значение true
1388 Вызывает Context.SpawnRegister->CleanUp(*Context.Sequencer)
1390 Объявляет — const TRange<FFrameNumber> PlaybackRange = MovieScene->GetPlaybackRange();
1391 Объявляет — const FFrameRate Resolution = MovieScene->GetTickResolution();
1392 Объявляет — const FFrameRate DisplayRate = MovieScene->GetDisplayRate();
1393 Объявляет — const double StageTimeCodesPerSecond = UsdStage.GetTimeCodesPerSecond();
1394 Объявляет — const FFrameRate StageFrameRate(StageTimeCodesPerSecond, 1);
1396 Объявляет — const FFrameTime Interval = FFrameRate::TransformTime(1, DisplayRate, Resolution);
1397 Объявляет — FFrameNumber StartFrame = UE::MovieScene::DiscreteInclusiveLower(PlaybackRange);
1398 Объявляет — FFrameNumber EndFrame = UE::MovieScene::DiscreteExclusiveUpper(PlaybackRange);
1400 Если (Context.ExportOptions && Context.ExportOptions->bOverrideExportRange)
1402   Записывает в StartFrame значение FFrameRate::TransformTime(Context.ExportOptions->StartFrame, DisplayRate, Resolution).FloorToFrame()
1403   Записывает в EndFrame значение FFrameRate::TransformTime(Context.ExportOptions->EndFrame, DisplayRate, Resolution).CeilToFrame()
1406 Объявляет — FFrameTime StartFrameUETime = FFrameRate::Snap(StartFrame, Resolution, DisplayRate).FloorToFrame();
1407 Объявляет — double StartTimeCode = FFrameRate::TransformTime(StartFrameUETime, Resolution, StageFrameRate).AsDecimal();
1408 Вызывает UsdStage.SetStartTimeCode(StartTimeCode)
1410 Объявляет — FFrameTime EndFrameUETime = FFrameRate::Snap(EndFrame, Resolution, DisplayRate).FloorToFrame();
1411 Объявляет — double EndTimeCode = FFrameRate::TransformTime(EndFrameUETime, Resolution, StageFrameRate).AsDecimal();
1412 Вызывает UsdStage.SetEndTimeCode(EndTimeCode)
1414 Объявляет — const FConstraintsManagerController& Controller = FConstraintsManagerController::Get(Context.World);
1419 Объявляет — TArray<UnrealToUsd::FComponentBaker> SortedBakers;
1420 Вызывает SortedBakers.Reserve(ComponentBakers.Num() * UnrealToUsd::NumBakingTypes)
1421 Перебор — for (const TPair<USceneComponent*, FCombinedComponentBakers>& Pair : ComponentBakers)
1423   Перебор — for (const UnrealToUsd::FComponentBaker& Baker : Pair.Value.Bakers)
1425     Если (Baker.BakerFunction)
1427       Вызывает SortedBakers.Add(Baker)
1431 Вызывает SortedBakers.Sort( [](const UnrealToUsd::FComponentBaker& LHS, const UnrealToUsd::FComponentBaker& RHS) -> bool { if (LHS.BakerType != RHS.BakerType) { if (LHS.BakerType == UnrealToUsd::EBakingType::Skeletal) { // We want all skeletal bakers first so that the joints are updated before we refresh transforms attached // to joints and sockets return true; } else if (RHS.BakerType == UnrealToUsd::EBakingType::Skeletal) { return false; } } // Parents should go first (so that if we have two nested skeletal mesh components attached to each other, we refresh the // parent first). To be honest this is likely not necessary as child joint transforms shouldn't depend on parent joint // transforms, but we should enforce some consistent ordering anyway so might as well use this return LHS.ComponentPath < RHS.ComponentPath; } )
1456 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PlaySequence)
1458 Цикл — for (FFrameTime EvalTime = StartFrame; EvalTime <= EndFrame; EvalTime += Interval)
1460   Вызывает Context.Sequencer->SetLocalTimeDirectly(EvalTime)
1461   Вызывает Context.Sequencer->ForceEvaluate()
1465   Вызывает Controller.EvaluateAllConstraints()
1467   Объявляет — FFrameTime KeyTime = FFrameRate::Snap(EvalTime, Resolution, DisplayRate).FloorToFrame();
1468   Объявляет — double UsdTimeCode = FFrameRate::TransformTime(KeyTime, Resolution, StageFrameRate).AsDecimal();
1470   Перебор — for (const UnrealToUsd::FComponentBaker& Baker : SortedBakers)
1472     Вызывает Baker.BakerFunction(UsdTimeCode)
1481 Объявляет — TFunction<void(FUsdPrim&)> RecursiveSetOver;
1482 Записывает в RecursiveSetOver значение [&RecursiveSetOver](FUsdPrim& Prim) { for (FUsdPrim& Child : Prim.GetChildren()) { RecursiveSetOver(Child); } // Retain SkelAnimations though: Those are actually authored directly on the LevelSequence layer if (!Prim.IsA("SkelAnimation")) { Prim.ClearTypeName(); Prim.SetSpecifier(ESdfSpecifier::Over); } }
1496 Объявляет — FUsdPrim Root = UsdStage.GetPseudoRoot();
1497 Перебор — for (FUsdPrim& TopLevelPrim : Root.GetChildren())
1499   Вызывает RecursiveSetOver(TopLevelPrim)
```

<a id="sym-405931"></a>

## UE::LevelSequenceExporterUSD::Private::BakeMovieSceneSequence::__anoncf334ffc0402

Plugins/Importers/USDImporter/Source/USDExporter/Private/LevelSequenceExporterUSD.cpp, строка 1433 · function

```
bool UE::LevelSequenceExporterUSD::Private::BakeMovieSceneSequence::__anoncf334ffc0402(const UnrealToUsd::FComponentBaker& LHS, const UnrealToUsd::FComponentBaker& RHS)
```

Лямбда AST · строки 1433–1452

```
1432 Захват лямбды — []
1434 Если (LHS.BakerType != RHS.BakerType)
1436   Если (LHS.BakerType == UnrealToUsd::EBakingType::Skeletal)
1440     Возвращает true
1442   Иначе
1442     Если (RHS.BakerType == UnrealToUsd::EBakingType::Skeletal)
1444       Возвращает false
1451 Возвращает LHS.ComponentPath < RHS.ComponentPath
```

<a id="sym-405932"></a>

## UE::LevelSequenceExporterUSD::Private::BakeMovieSceneSequence::__anoncf334ffc0502

Plugins/Importers/USDImporter/Source/USDExporter/Private/LevelSequenceExporterUSD.cpp, строка 1483 · function

```
UE::LevelSequenceExporterUSD::Private::BakeMovieSceneSequence::__anoncf334ffc0502(FUsdPrim& Prim)
```

Лямбда AST · строки 1483–1495

```
1482 Захват лямбды — [&RecursiveSetOver]
1484 Перебор — for (FUsdPrim& Child : Prim.GetChildren())
1486   Вызывает RecursiveSetOver(Child)
1490 Если (!Prim.IsA("SkelAnimation"))
1492   Вызывает Prim.ClearTypeName()
1493   Вызывает Prim.SetSpecifier(ESdfSpecifier::Over)
```

<a id="sym-405933"></a>

## UE::LevelSequenceExporterUSD::Private::ExportMovieSceneSequence

Plugins/Importers/USDImporter/Source/USDExporter/Private/LevelSequenceExporterUSD.cpp, строка 1503 · function

```
void UE::LevelSequenceExporterUSD::Private::ExportMovieSceneSequence(FLevelSequenceExportContext & Context,UMovieSceneSequence & MovieSceneSequence,const FString & FilePath,TArray<UE::FUsdStage> & InOutExportedStages)
```

AST · строки 1503–1747

```
1510 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULevelSequenceExporterUsd::ExportMovieSceneSequence)
1512 Если (FilePath.IsEmpty() || Context.ExportedMovieScenes.Contains(&MovieSceneSequence))
1514   Завершает вызов без значения
1517 Объявляет — UMovieScene* MovieScene = MovieSceneSequence.GetMovieScene();
1518 Если (!MovieScene)
1520   Завершает вызов без значения
1525 Объявляет — FString UniqueFilePath = UsdUnreal::ObjectUtils::GetUniqueName(FilePath, Context.UsedFilePaths);
1528 Если (Context.ExportOptions)
1530   Если (Context.ExportOptions->bExportSubsequencesAsLayers)
1532     Объявляет — FString Directory;
1533     Объявляет — FString FileName;
1534     Объявляет — FString Extension;
1535     Вызывает FPaths::Split(UniqueFilePath, Directory, FileName, Extension)
1537     Перебор — for (const UMovieSceneTrack* Track : MovieScene->GetTracks())
1539       Объявляет — const UMovieSceneSubTrack* SubTrack = Cast<const UMovieSceneSubTrack>(Track);
1540       Если (!SubTrack)
1542         Переходит к следующей итерации — continue;
1545       Перебор — for (const UMovieSceneSection* Section : SubTrack->GetAllSections())
1547         Объявляет — const UMovieSceneSubSection* SubSection = Cast<const UMovieSceneSubSection>(Section);
1548         Если (!SubSection)
1550           Переходит к следующей итерации — continue;
1553         Объявляет — UMovieSceneSequence* SubSequence = SubSection->GetSequence();
1554         Если (!SubSequence)
1556           Переходит к следующей итерации — continue;
1559         Объявляет — FString SubSequencePath = FPaths::Combine(Directory, FString::Printf(TEXT("%s.%s"), *SubSequence->GetName(), *Extension));
1561         Вызывает ExportMovieSceneSequence(Context, *SubSequence, SubSequencePath, InOutExportedStages)
1582 Если (!IUsdExporterModule::CanExportToLayer(UniqueFilePath))
1584   Завершает вызов без значения
1587 Объявляет — FString LevelSequenceVersion = MovieSceneSequence.GetSignature().ToString();
1591 Объявляет — FSHA1 SHA1;
1592 Вызывает SHA1.UpdateWithString(*LevelSequenceVersion, LevelSequenceVersion.Len())
1593 Если (Context.ExportOptions)
1595   Вызывает UsdUtils::HashForLevelSequenceExport(*Context.ExportOptions, SHA1)
1597 Вызывает SHA1.Final()
1598 Объявляет — FSHAHash Hash;
1599 Вызывает SHA1.GetHash(&Hash.Hash[0])
1600 Записывает в LevelSequenceVersion значение Hash.ToString()
1604 Если (FPaths::FileExists(UniqueFilePath))
1606   Если (!Context.bReplaceIdentical)
1608     Вызывает USD_LOG_USERINFO(FText::Format( LOCTEXT("FileAlreadyExists", "Skipping export of asset '{0}' as the target file '{1}' already exists."), FText::FromString(MovieSceneSequence.GetPathName()), FText::FromString(UExporter::CurrentFilename) ))
1613     Завершает вызов без значения
1616   Иначе
1616     Если (!Context.ExportOptions->bReExportIdenticalLevelsAndSequences)
1620       Объявляет — const bool bUseStageCache = false;
1621       Объявляет — const EUsdInitialLoadSet InitialLoadSet = EUsdInitialLoadSet::LoadNone;
1622       Если (UE::FUsdStage TempStage = UnrealUSDWrapper::OpenStage(*UniqueFilePath, InitialLoadSet, bUseStageCache))
1624         Если (UE::FUsdPrim RootPrim = TempStage.GetDefaultPrim())
1626           Объявляет — FUsdUnrealAssetInfo Info = UsdUtils::GetPrimAssetInfo(RootPrim);
1628           Объявляет — const bool bVersionMatches = !Info.Version.IsEmpty() && Info.Version == LevelSequenceVersion;
1630           Объявляет — const bool bAssetTypeMatches = !Info.UnrealAssetType.IsEmpty() && Info.UnrealAssetType == MovieSceneSequence.GetClass()->GetName();
1633           Если (bVersionMatches && bAssetTypeMatches)
1635             Вызывает USD_LOG_USERINFO(FText::Format( LOCTEXT( "FileUpToDate", "Skipping export of asset '{0}' as the target file '{1}' already contains up-to-date exported data." ), FText::FromString(MovieSceneSequence.GetPathName()), FText::FromString(UExporter::CurrentFilename) ))
1643             Завершает вызов без значения
1650 Объявляет — UE::FUsdStage UsdStage = UnrealUSDWrapper::NewStage(*UniqueFilePath);
1651 Если (!UsdStage)
1653   Завершает вызов без значения
1656 Если (Context.ExportOptions)
1658   Вызывает UsdUtils::SetUsdStageMetersPerUnit(UsdStage, Context.ExportOptions->StageOptions.MetersPerUnit)
1659   Вызывает UsdUtils::SetUsdStageUpAxis(UsdStage, Context.ExportOptions->StageOptions.UpAxis)
1660   Вызывает UsdStage.SetTimeCodesPerSecond(Context.ExportOptions->TimeCodesPerSecond)
1665 Вызывает UsdStage.SetFramesPerSecond(MovieScene->GetDisplayRate().AsDecimal())
1667 Объявляет — const FString RootPrimPath = TEXT("/") + UsdUtils::SanitizeUsdIdentifier(*Context.ExportOptions->LevelExportOptions.RootPrimName);
1668 Объявляет — UE::FUsdPrim RootPrim = UsdStage.OverridePrim(UE::FSdfPath(*RootPrimPath));
1669 Если (!RootPrim)
1671   Завершает вызов без значения
1674 Вызывает UsdStage.SetDefaultPrim(RootPrim)
1680 Вызывает Context.Sequencer->ResetToNewRootSequence(MovieSceneSequence)
1682 Объявляет — FMovieSceneSequenceHierarchy HierarchyCache;
1683 Объявляет — TMap<UMovieSceneSequence*, TArray<FMovieSceneSequenceID>> SequenceInstances = GetSequenceHierarchyInstances( MovieSceneSequence, Context.Sequencer.Get(), HierarchyCache );
1689 Объявляет — TMap<USceneComponent*, FCombinedComponentBakers> Bakers;
1690 Вызывает GenerateBakersForMovieScene(Context, MovieSceneSequence, SequenceInstances, HierarchyCache, UsdStage, Bakers)
1697 Вызывает BakeMovieSceneSequence(Context, MovieSceneSequence, UsdStage, Bakers)
1703 Если (Context.ExportOptions && Context.ExportOptions->bUseExportedLevelAsSublayer && FPaths::FileExists(Context.LevelFilePath))
1705   Вызывает UsdUtils::InsertSubLayer(UsdStage.GetRootLayer(), *Context.LevelFilePath)
1708 Если (UE::FUsdPrim AssetDefaultPrim = UsdStage.GetDefaultPrim())
1710   Если (Context.ExportOptions->LevelExportOptions.MetadataOptions.bExportAssetInfo)
1712     Объявляет — FUsdUnrealAssetInfo Info;
1713     Записывает в Info.Name значение MovieSceneSequence.GetName()
1714     Записывает в Info.Identifier значение UniqueFilePath
1715     Записывает в Info.Version значение LevelSequenceVersion
1716     Записывает в Info.UnrealContentPath значение MovieSceneSequence.GetPathName()
1717     Записывает в Info.UnrealAssetType значение MovieSceneSequence.GetClass()->GetName()
1718     Записывает в Info.UnrealExportTime значение FDateTime::Now().ToString()
1719     Записывает в Info.UnrealEngineVersion значение FEngineVersion::Current().ToString()
1721     Вызывает UsdUtils::SetPrimAssetInfo(AssetDefaultPrim, Info)
1724   Если (Context.ExportOptions->LevelExportOptions.MetadataOptions.bExportAssetMetadata)
1726     Если (UUsdAssetUserData* UserData = UsdUnreal::ObjectUtils::GetAssetUserData(Cast<ULevelSequence>(&MovieSceneSequence)))
1728       Вызывает UnrealToUsd::ConvertMetadata( UserData, AssetDefaultPrim, Context.ExportOptions->LevelExportOptions.MetadataOptions.BlockedPrefixFilters, Context.ExportOptions->LevelExportOptions.MetadataOptions.bInvertFilters )
1738 Вызывает Context.ExportedMovieScenes.Add(&MovieSceneSequence, UniqueFilePath)
1739 Вызывает Context.UsedFilePaths.Add(UniqueFilePath)
1742 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Save)
1743 Вызывает UsdStage.GetRootLayer().Save()
1746 Вызывает InOutExportedStages.Add(UsdStage)
```

<a id="sym-405934"></a>

## ULevelSequenceExporterUsd::ULevelSequenceExporterUsd

Plugins/Importers/USDImporter/Source/USDExporter/Private/LevelSequenceExporterUSD.cpp, строка 1751 · function

```
ULevelSequenceExporterUsd::ULevelSequenceExporterUsd()
```

AST · строки 1751–1758

```
1753 Ветка препроцессора — #if USE_USD_SDK
1754   Вызывает UnrealUSDWrapper::AddUsdExportFileFormatDescriptions(FormatExtension, FormatDescription)
1755   Записывает в SupportedClass значение ULevelSequence::StaticClass()
1756   Записывает в bText значение false
```

<a id="sym-405935"></a>

## ULevelSequenceExporterUsd::ExportBinary

Plugins/Importers/USDImporter/Source/USDExporter/Private/LevelSequenceExporterUSD.cpp, строка 1760 · function

```
bool ULevelSequenceExporterUsd::ExportBinary(UObject * Object,const TCHAR * Type,FArchive & Ar,FFeedbackContext * Warn,int32 FileIndex,uint32 PortFlags)
```

AST · строки 1760–2035

```
1769 Операция — namespace LevelSequenceExporterImpl = UE::LevelSequenceExporterUSD::Private;
1771 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULevelSequenceExporterUsd::ExportBinary)
1773 Ветка препроцессора — #if USE_USD_SDK
1774   Объявляет — ULevelSequence* LevelSequence = Cast<ULevelSequence>(Object);
1775   Если (!GEditor || !GIsEditor || !LevelSequence)
1777     Возвращает false
1780   Объявляет — UMovieScene* MovieScene = LevelSequence->GetMovieScene();
1781   Если (!MovieScene)
1783     Возвращает false
1786   Объявляет — ULevelSequenceExporterUsdOptions* Options = nullptr;
1787   Если (ExportTask)
1789     Записывает в Options значение Cast<ULevelSequenceExporterUsdOptions>(ExportTask->Options)
1791   Если (!Options)
1793     Записывает в Options значение GetMutableDefault<ULevelSequenceExporterUsdOptions>()
1796     Если (!Options->Level.Get())
1798       Записывает в Options->Level значение IUsdClassesModule::GetCurrentWorld()
1802     Если (Options && (!ExportTask || !ExportTask->bAutomated))
1804       Записывает в Options->LevelExportOptions.AssetFolder.Path значение FPaths::Combine(FPaths::GetPath(UExporter::CurrentFilename), TEXT("Assets"))
1805       Записывает в Options->TimeCodesPerSecond значение MovieScene->GetDisplayRate().AsDecimal()
1807       Объявляет — const bool bContinue = SUsdOptionsWindow::ShowExportOptions(*Options);
1808       Если (!bContinue)
1810         Возвращает false
1814   Если (!Options)
1816     Возвращает false
1820   Записывает в ExportTask->bPrompt значение false
1822   Объявляет — double StartTime = FPlatformTime::Cycles64();
1824   Объявляет — TSharedPtr<LevelSequenceExporterImpl::FLevelSequenceHidingSpawnRegister> SpawnRegister = MakeShared<LevelSequenceExporterImpl::FLevelSequenceHidingSpawnRegister>();
1826   Если (!SpawnRegister.IsValid())
1828     Возвращает false
1831   Объявляет — UsdUnreal::ExportUtils::FUniquePathScope UniquePathScope;
1832   Объявляет — FScopedUsdMessageLog UsdMessageLog;
1834   Объявляет — FSequencerInitParams Params;
1835   Записывает в Params.RootSequence значение LevelSequence
1836   Записывает в Params.SpawnRegister значение SpawnRegister
1837   Записывает в Params.ViewParams.bReadOnly значение true
1838   Записывает в Params.bEditWithinLevelEditor значение false
1842   Объявляет — UWorld* World = Options->Level.Get();
1843   Если (!World)
1845     Объявляет — const bool bEditorWorldsOnly = true;
1846     Записывает в World значение IUsdClassesModule::GetCurrentWorld(bEditorWorldsOnly)
1848   Записывает в Params.PlaybackContext значение TAttribute<UObject*>::Create(TAttribute<UObject*>::FGetter::CreateLambda( [World]() { return World; } ))
1856   Объявляет — const bool bOldReadOnly = MovieScene->IsReadOnly();
1857   Объявляет — const bool bNewReadOnly = true;
1858   Вызывает MovieScene->SetReadOnly(bNewReadOnly)
1859   Объявляет — TSharedPtr<ISequencer> TempSequencer = FModuleManager::LoadModuleChecked<ISequencerModule>("Sequencer").CreateSequencer(Params);
1860   Вызывает MovieScene->SetReadOnly(bOldReadOnly)
1861   Если (!TempSequencer.IsValid())
1863     Возвращает false
1866   Вызывает TempSequencer->EnterSilentMode()
1867   Вызывает TempSequencer->SetPlaybackStatus(EMovieScenePlayerStatus::Playing)
1869   Вызывает SpawnRegister->SetSequencer(TempSequencer)
1870   Записывает в SpawnRegister->bExportSeparatePrimsPerSpawnableInstance значение Options->bExportSeparatePrimsPerSpawnableInstance
1872   Объявляет — LevelSequenceExporterImpl::FLevelSequenceExportContext Context{*LevelSequence, TempSequencer.ToSharedRef(), SpawnRegister.ToSharedRef()};
1873   Записывает в Context.ExportOptions значение Options
1874   Записывает в Context.bReplaceIdentical значение ExportTask->bReplaceIdentical
1875   Записывает в Context.World значение World
1882   Вызывает LevelSequenceExporterImpl::PreSpawnSpawnables(Context, *LevelSequence)
1884   Объявляет — TArray<AActor*> OriginalSelectedSpawnableActors;
1885   Объявляет — TArray<AActor*> OriginalSelectedNonSpawnableActors;
1886   Объявляет — TArray<UE::MovieScene::FFixedObjectBindingID> OriginalSelectedSpawnableBindings;
1887   Вызывает LevelSequenceExporterImpl::CollectEditorSelection( *SpawnRegister, OriginalSelectedSpawnableActors, OriginalSelectedNonSpawnableActors, OriginalSelectedSpawnableBindings )
1894   Если (Options->bSelectionOnly || Options->LevelExportOptions.bSelectionOnly)
1897     Объявляет — TArray<AActor*> TransferredSelectedSpawnableActors;
1898     Вызывает LevelSequenceExporterImpl::TransferSpawnableSelection(*TempSequencer, OriginalSelectedSpawnableBindings, TransferredSelectedSpawnableActors)
1900     Если (Options->bSelectionOnly)
1902       Вызывает Context.SelectedActors.Reset()
1903       Вызывает Context.SelectedActors.Append(OriginalSelectedNonSpawnableActors)
1904       Вызывает Context.SelectedActors.Append(TransferredSelectedSpawnableActors)
1909   Объявляет — const FString TargetFileName = UExporter::CurrentFilename;
1919   Объявляет — TArray<UObject*> AssetsToReopenEditorsFor;
1920   Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = nullptr;
1922   Записывает в AssetEditorSubsystem значение GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()
1923   Если (AssetEditorSubsystem && !IsEngineExitRequested())
1925     Перебор — for (const TWeakPtr<ISequencer>& Sequencer : FLevelEditorSequencerIntegration::Get().GetSequencers())
1927       Если (TSharedPtr<ISequencer> PinnedSequencer = Sequencer.Pin())
1929         Если (PinnedSequencer == TempSequencer)
1931           Переходит к следующей итерации — continue;
1934         Объявляет — ULevelSequence* OpenedSequence = Cast<ULevelSequence>(PinnedSequencer->GetRootMovieSceneSequence());
1935         Если (!OpenedSequence)
1937           Переходит к следующей итерации — continue;
1940         Вызывает AssetsToReopenEditorsFor.Add(OpenedSequence)
1941         Вызывает AssetEditorSubsystem->CloseAllEditorsForAsset(OpenedSequence)
1947   Объявляет — TArray<FAnalyticsEventAttribute> AnalyticsAttributes;
1950   Если (Options && Options->bExportLevel)
1952     Если (UWorld* WorldToExport = Options->Level.Get())
1954       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULevelSequenceExporterUsd::LevelExport)
1957       Объявляет — FString Directory;
1958       Объявляет — FString Filename;
1959       Объявляет — FString Extension;
1960       Вызывает FPaths::Split(TargetFileName, Directory, Filename, Extension)
1961       Записывает в Context.LevelFilePath значение FPaths::Combine(Directory, FString::Printf(TEXT("%s.%s"), *WorldToExport->GetFName().ToString(), *Extension))
1963       Вызывает Context.UsedFilePaths.Add(Context.LevelFilePath)
1965       Объявляет — ULevelExporterUSDOptions* LevelOptions = GetMutableDefault<ULevelExporterUSDOptions>();
1966       Записывает в LevelOptions->StageOptions значение Options->StageOptions
1967       Записывает в LevelOptions->Inner значение Options->LevelExportOptions
1968       Записывает в LevelOptions->bReExportIdenticalAssets значение Options->bReExportIdenticalAssets
1969       Записывает в LevelOptions->bReExportIdenticalLevelsAndSequences значение Options->bReExportIdenticalLevelsAndSequences
1971       Объявляет — UAssetExportTask* LevelExportTask = NewObject<UAssetExportTask>();
1972       Объявляет — FGCObjectScopeGuard ExportTaskGuard(LevelExportTask);
1973       Записывает в LevelExportTask->Object значение WorldToExport
1974       Записывает в LevelExportTask->Options значение LevelOptions
1975       Записывает в LevelExportTask->Exporter значение nullptr
1976       Записывает в LevelExportTask->Filename значение Context.LevelFilePath
1977       Записывает в LevelExportTask->bSelected значение LevelOptions->Inner.bSelectionOnly
1978       Записывает в LevelExportTask->bReplaceIdentical значение ExportTask->bReplaceIdentical
1979       Записывает в LevelExportTask->bPrompt значение false
1980       Записывает в LevelExportTask->bUseFileArchive значение false
1981       Записывает в LevelExportTask->bWriteEmptyFiles значение false
1982       Записывает в LevelExportTask->bAutomated значение true
1985       Вызывает IUsdClassesModule::BlockAnalyticsEvents()
1987       Вызывает UExporter::RunAssetExportTask(LevelExportTask)
1989       Вызывает IUsdClassesModule::ResumeAnalyticsEvents()
1993       Если (const TArray<FAnalyticsEventAttribute>* LevelAnalytics = IUsdClassesModule::GetAccumulatedAnalytics().Find(TEXT("Export.World")))
1995         Записывает в AnalyticsAttributes значение *LevelAnalytics
2000   Объявляет — TArray<UE::FUsdStage> ExportedStages;
2001   Вызывает LevelSequenceExporterImpl::ExportMovieSceneSequence(Context, *LevelSequence, TargetFileName, ExportedStages)
2004   Вызывает TempSequencer->SetPlaybackStatus(EMovieScenePlayerStatus::Stopped)
2005   Вызывает TempSequencer->Close()
2007   Если (AssetEditorSubsystem)
2009     Вызывает AssetEditorSubsystem->OpenEditorForAssets(AssetsToReopenEditorsFor)
2012   Вызывает LevelSequenceExporterImpl::RestoreEditorSelection(OriginalSelectedNonSpawnableActors, OriginalSelectedSpawnableBindings)
2016   Объявляет — bool bAutomated = ExportTask ? ExportTask->bAutomated : false;
2017   Объявляет — double ElapsedSeconds = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - StartTime);
2018   Объявляет — FString Extension = FPaths::GetExtension(UExporter::CurrentFilename);
2020   Вызывает UE::LevelSequenceExporterUSD::Private::SendAnalytics( LevelSequence, Options, ExportedStages, bAutomated, ElapsedSeconds, Extension, AnalyticsAttributes )
2031   Возвращает true
2032   Ветка препроцессора — #else
2033     Возвращает false
```

<a id="sym-405936"></a>

## ULevelSequenceExporterUsd::ExportBinary::__anoncf334ffc0602

Plugins/Importers/USDImporter/Source/USDExporter/Private/LevelSequenceExporterUSD.cpp, строка 1850 · function

```
ULevelSequenceExporterUsd::ExportBinary::__anoncf334ffc0602()
```

Лямбда AST · строки 1850–1852

```
1849 Захват лямбды — [World]
1851 Возвращает World
```

<a id="sym-405937"></a>

## UsdUtils::AddAnalyticsAttributes

Plugins/Importers/USDImporter/Source/USDExporter/Private/LevelSequenceExporterUSDOptions.cpp, строка 13 · function

```
void UsdUtils::AddAnalyticsAttributes(const ULevelSequenceExporterUsdOptions & Options,TArray<struct FAnalyticsEventAttribute> & InOutAttributes)
```

AST · строки 13–36

```
15 Вызывает InOutAttributes.Emplace(TEXT("TimeCodesPerSecond"), LexToString(Options.TimeCodesPerSecond))
16 Вызывает InOutAttributes.Emplace(TEXT("OverrideExportRange"), Options.bOverrideExportRange)
17 Если (Options.bOverrideExportRange)
19   Вызывает InOutAttributes.Emplace(TEXT("StartFrame"), LexToString(Options.StartFrame))
20   Вызывает InOutAttributes.Emplace(TEXT("EndFrame"), LexToString(Options.EndFrame))
22 Вызывает InOutAttributes.Emplace(TEXT("LevelSequenceSelectionOnly"), Options.bSelectionOnly)
23 Вызывает InOutAttributes.Emplace(TEXT("ExportSubsequencesAsLayers"), Options.bExportSubsequencesAsLayers)
24 Вызывает InOutAttributes.Emplace(TEXT("ExportLevel"), Options.bExportLevel)
25 Если (Options.bExportLevel)
27   Вызывает InOutAttributes.Emplace(TEXT("UseExportedLevelAsSublayer"), Options.bUseExportedLevelAsSublayer)
29 Вызывает InOutAttributes.Emplace(TEXT("ExportSeparatePrimsPerSpawnableInstance"), Options.bExportSeparatePrimsPerSpawnableInstance)
30 Вызывает InOutAttributes.Emplace(TEXT("ReExportIdenticalLevelsAndSequences"), Options.bReExportIdenticalLevelsAndSequences)
31 Вызывает InOutAttributes.Emplace(TEXT("ReExportIdenticalAssets"), Options.bReExportIdenticalAssets)
32 Если (Options.bExportLevel)
34   Вызывает UsdUtils::AddAnalyticsAttributes(Options.LevelExportOptions, InOutAttributes)
```

<a id="sym-405938"></a>

## UsdUtils::HashForLevelSequenceExport

Plugins/Importers/USDImporter/Source/USDExporter/Private/LevelSequenceExporterUSDOptions.cpp, строка 38 · function

```
void UsdUtils::HashForLevelSequenceExport(const ULevelSequenceExporterUsdOptions & Options,FSHA1 & HashToUpdate)
```

AST · строки 38–68

```
40 Вызывает UsdUtils::HashForExport(Options.StageOptions, HashToUpdate)
41 Вызывает HashToUpdate.Update(reinterpret_cast<const uint8*>(&Options.TimeCodesPerSecond), sizeof(Options.TimeCodesPerSecond))
42 Вызывает HashToUpdate.Update(reinterpret_cast<const uint8*>(&Options.bOverrideExportRange), sizeof(Options.bOverrideExportRange))
43 Если (Options.bOverrideExportRange)
45   Вызывает HashToUpdate.Update(reinterpret_cast<const uint8*>(&Options.StartFrame), sizeof(Options.StartFrame))
46   Вызывает HashToUpdate.Update(reinterpret_cast<const uint8*>(&Options.EndFrame), sizeof(Options.EndFrame))
49 Вызывает HashToUpdate.Update(reinterpret_cast<const uint8*>(&Options.bSelectionOnly), sizeof(Options.bSelectionOnly))
50 Если (Options.bSelectionOnly)
52   Вызывает IUsdExporterModule::HashEditorSelection(HashToUpdate)
55 Вызывает HashToUpdate.Update(reinterpret_cast<const uint8*>(&Options.bExportSubsequencesAsLayers), sizeof(Options.bExportSubsequencesAsLayers))
57 Объявляет — const bool bUsingLevelSublayer = Options.bExportLevel && Options.bUseExportedLevelAsSublayer;
58 Вызывает HashToUpdate.Update(reinterpret_cast<const uint8*>(&bUsingLevelSublayer), sizeof(bUsingLevelSublayer))
60 Вызывает HashToUpdate.Update( reinterpret_cast<const uint8*>(&Options.bExportSeparatePrimsPerSpawnableInstance), sizeof(Options.bExportSeparatePrimsPerSpawnableInstance) )
65 Объявляет — static IConsoleVariable* Cvar = IConsoleManager::Get().FindConsoleVariable(TEXT("USD.LevelSequenceExport.SkipConstantValues"));
66 Объявляет — const bool bSkipConstantValues = Cvar && Cvar->GetBool();
67 Вызывает HashToUpdate.Update(reinterpret_cast<const uint8*>(&bSkipConstantValues), sizeof(bSkipConstantValues))
```

<a id="sym-405939"></a>

## UE::MaterialExporterUSD::Private::SendAnalytics

Plugins/Importers/USDImporter/Source/USDExporter/Private/MaterialExporterUSD.cpp, строка 46 · function

```
void UE::MaterialExporterUSD::Private::SendAnalytics(const UMaterialInterface & Material,const FUsdMaterialBakingOptions & Options,bool bAutomated,double ElapsedSeconds,double NumberOfFrames,const FString & Extension)
```

AST · строки 46–75

```
55 Если (!FEngineAnalytics::IsAvailable())
57   Завершает вызов без значения
60 Объявляет — const FString ClassName = IUsdClassesModule::GetClassNameForAnalytics(&Material);
62 Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
63 Вызывает EventAttributes.Emplace(TEXT("AssetType"), ClassName)
65 Вызывает UsdUtils::AddAnalyticsAttributes(Options, EventAttributes)
67 Вызывает IUsdClassesModule::SendAnalytics( MoveTemp(EventAttributes), FString::Printf(TEXT("Export.%s"), *ClassName), bAutomated, ElapsedSeconds, NumberOfFrames, Extension )
```

<a id="sym-405940"></a>

## UE::MaterialExporterUSD::Private::HashMaterial

Plugins/Importers/USDImporter/Source/USDExporter/Private/MaterialExporterUSD.cpp, строка 77 · function

```
void UE::MaterialExporterUSD::Private::HashMaterial(const UMaterialInterface & Material,FSHA1 & VersionHash)
```

AST · строки 77–176

```
79 Если (const UMaterial* Parent = Material.GetMaterial())
82   Вызывает VersionHash.Update(reinterpret_cast<const uint8*>(&Parent->StateId[0]), sizeof(FGuid))
85   Если (const FMaterialResource* MaterialResource = Parent->GetMaterialResource(GMaxRHIShaderPlatform))
87     Записывает в MaterialResource значение Parent->GetMaterialResource(GMaxRHIShaderPlatform)
89     Объявляет — FMaterialShaderMapId ShaderMapID;
90     Вызывает MaterialResource->BuildShaderMapId(ShaderMapID, nullptr)
92     Объявляет — uint64 MaterialHash = ShaderMapID.GetMaterialHash();
93     Вызывает VersionHash.Update(reinterpret_cast<const uint8*>(&MaterialHash), sizeof(MaterialHash))
95   Иначе
100     Объявляет — FGuid NewGuid = FGuid::NewGuid();
101     Вызывает VersionHash.Update(reinterpret_cast<const uint8*>(&NewGuid[0]), sizeof(FGuid))
106 Если (const UMaterialInstanceConstant* InstanceConstant = Cast<const UMaterialInstanceConstant>(&Material))
109   Вызывает VersionHash.Update(reinterpret_cast<const uint8*>(&InstanceConstant->ParameterStateId[0]), sizeof(FGuid))
111 Иначе
111   Если (const UMaterialInstance* Instance = Cast<const UMaterialInstance>(&Material))
114     Перебор — for (const FScalarParameterValue& Parameter : Instance->ScalarParameterValues)
116       Объявляет — uint32 NameHash = GetTypeHash(Parameter.ParameterInfo.Name);
117       Вызывает VersionHash.Update(reinterpret_cast<const uint8*>(&NameHash), sizeof(uint32))
118       Вызывает VersionHash.Update(reinterpret_cast<const uint8*>(&Parameter.ParameterInfo.Association), sizeof(Parameter.ParameterInfo.Association))
119       Вызывает VersionHash.Update(reinterpret_cast<const uint8*>(&Parameter.ParameterInfo.Index), sizeof(Parameter.ParameterInfo.Index))
120       Вызывает VersionHash.Update(reinterpret_cast<const uint8*>(&Parameter.ParameterValue), sizeof(Parameter.ParameterValue))
121       Вызывает VersionHash.Update(reinterpret_cast<const uint8*>(&Parameter.ExpressionGUID), sizeof(Parameter.ExpressionGUID))
123     Перебор — for (const FVectorParameterValue& Parameter : Instance->VectorParameterValues)
125       Объявляет — uint32 NameHash = GetTypeHash(Parameter.ParameterInfo.Name);
126       Вызывает VersionHash.Update(reinterpret_cast<const uint8*>(&NameHash), sizeof(uint32))
127       Вызывает VersionHash.Update(reinterpret_cast<const uint8*>(&Parameter.ParameterInfo.Association), sizeof(Parameter.ParameterInfo.Association))
128       Вызывает VersionHash.Update(reinterpret_cast<const uint8*>(&Parameter.ParameterInfo.Index), sizeof(Parameter.ParameterInfo.Index))
129       Вызывает VersionHash.Update(reinterpret_cast<const uint8*>(&Parameter.ParameterValue), sizeof(Parameter.ParameterValue))
130       Вызывает VersionHash.Update(reinterpret_cast<const uint8*>(&Parameter.ExpressionGUID), sizeof(Parameter.ExpressionGUID))
132     Перебор — for (const FDoubleVectorParameterValue& Parameter : Instance->DoubleVectorParameterValues)
134       Объявляет — uint32 NameHash = GetTypeHash(Parameter.ParameterInfo.Name);
135       Вызывает VersionHash.Update(reinterpret_cast<const uint8*>(&NameHash), sizeof(uint32))
136       Вызывает VersionHash.Update(reinterpret_cast<const uint8*>(&Parameter.ParameterInfo.Association), sizeof(Parameter.ParameterInfo.Association))
137       Вызывает VersionHash.Update(reinterpret_cast<const uint8*>(&Parameter.ParameterInfo.Index), sizeof(Parameter.ParameterInfo.Index))
138       Вызывает VersionHash.Update(reinterpret_cast<const uint8*>(&Parameter.ParameterValue), sizeof(Parameter.ParameterValue))
139       Вызывает VersionHash.Update(reinterpret_cast<const uint8*>(&Parameter.ExpressionGUID), sizeof(Parameter.ExpressionGUID))
141     Перебор — for (const FTextureParameterValue& Parameter : Instance->TextureParameterValues)
143       Объявляет — uint32 NameHash = GetTypeHash(Parameter.ParameterInfo.Name);
144       Вызывает VersionHash.Update(reinterpret_cast<const uint8*>(&NameHash), sizeof(uint32))
145       Вызывает VersionHash.Update(reinterpret_cast<const uint8*>(&Parameter.ParameterInfo.Association), sizeof(Parameter.ParameterInfo.Association))
146       Вызывает VersionHash.Update(reinterpret_cast<const uint8*>(&Parameter.ParameterInfo.Index), sizeof(Parameter.ParameterInfo.Index))
148       Объявляет — FString TexturePath = Parameter.ParameterValue ? Parameter.ParameterValue->GetPathName() : FString{};
149       Вызывает VersionHash.UpdateWithString(*TexturePath, TexturePath.Len())
150       Вызывает VersionHash.Update(reinterpret_cast<const uint8*>(&Parameter.ExpressionGUID), sizeof(Parameter.ExpressionGUID))
152     Перебор — for (const FRuntimeVirtualTextureParameterValue& Parameter : Instance->RuntimeVirtualTextureParameterValues)
154       Объявляет — uint32 NameHash = GetTypeHash(Parameter.ParameterInfo.Name);
155       Вызывает VersionHash.Update(reinterpret_cast<const uint8*>(&NameHash), sizeof(uint32))
156       Вызывает VersionHash.Update(reinterpret_cast<const uint8*>(&Parameter.ParameterInfo.Association), sizeof(Parameter.ParameterInfo.Association))
157       Вызывает VersionHash.Update(reinterpret_cast<const uint8*>(&Parameter.ParameterInfo.Index), sizeof(Parameter.ParameterInfo.Index))
159       Объявляет — FString TexturePath = Parameter.ParameterValue ? Parameter.ParameterValue->GetPathName() : FString{};
160       Вызывает VersionHash.UpdateWithString(*TexturePath, TexturePath.Len())
161       Вызывает VersionHash.Update(reinterpret_cast<const uint8*>(&Parameter.ExpressionGUID), sizeof(Parameter.ExpressionGUID))
163     Перебор — for (const FFontParameterValue& Parameter : Instance->FontParameterValues)
165       Объявляет — uint32 NameHash = GetTypeHash(Parameter.ParameterInfo.Name);
166       Вызывает VersionHash.Update(reinterpret_cast<const uint8*>(&NameHash), sizeof(uint32))
167       Вызывает VersionHash.Update(reinterpret_cast<const uint8*>(&Parameter.ParameterInfo.Association), sizeof(Parameter.ParameterInfo.Association))
168       Вызывает VersionHash.Update(reinterpret_cast<const uint8*>(&Parameter.ParameterInfo.Index), sizeof(Parameter.ParameterInfo.Index))
170       Объявляет — FString FontPath = Parameter.FontValue ? Parameter.FontValue->GetPathName() : FString{};
171       Вызывает VersionHash.UpdateWithString(*FontPath, FontPath.Len())
172       Вызывает VersionHash.Update(reinterpret_cast<const uint8*>(&Parameter.FontPage), sizeof(Parameter.FontPage))
173       Вызывает VersionHash.Update(reinterpret_cast<const uint8*>(&Parameter.ExpressionGUID), sizeof(Parameter.ExpressionGUID))
```

<a id="sym-405941"></a>

## UE::MaterialExporterUSD::Private::HashOptions

Plugins/Importers/USDImporter/Source/USDExporter/Private/MaterialExporterUSD.cpp, строка 178 · function

```
void UE::MaterialExporterUSD::Private::HashOptions(const FUsdMaterialBakingOptions & Options,FSHA1 & VersionHash)
```

AST · строки 178–187

```
180 Вызывает VersionHash.Update(reinterpret_cast<const uint8*>(&Options.DefaultTextureSize), sizeof(Options.DefaultTextureSize))
182 Вызывает VersionHash.Update(reinterpret_cast<const uint8*>(&Options.bConstantColorAsSingleValue), sizeof(Options.bConstantColorAsSingleValue))
184 Вызывает VersionHash.Update(reinterpret_cast<const uint8*>(Options.Properties.GetData()), Options.Properties.Num() * Options.Properties.GetTypeSize())
186 Вызывает VersionHash.UpdateWithString(*Options.TexturesDir.Path, Options.TexturesDir.Path.Len())
```

<a id="sym-405942"></a>

## UMaterialExporterUsd::UMaterialExporterUsd

Plugins/Importers/USDImporter/Source/USDExporter/Private/MaterialExporterUSD.cpp, строка 190 · function

```
UMaterialExporterUsd::UMaterialExporterUsd()
```

AST · строки 190–197

```
192 Ветка препроцессора — #if USE_USD_SDK
193   Вызывает UnrealUSDWrapper::AddUsdExportFileFormatDescriptions(FormatExtension, FormatDescription)
194   Записывает в SupportedClass значение UMaterialInterface::StaticClass()
195   Записывает в bText значение false
```

<a id="sym-405943"></a>

## UMaterialExporterUsd::ExportBinary

Plugins/Importers/USDImporter/Source/USDExporter/Private/MaterialExporterUSD.cpp, строка 199 · function

```
bool UMaterialExporterUsd::ExportBinary(UObject * Object,const TCHAR * Type,FArchive & Ar,FFeedbackContext * Warn,int32 FileIndex,uint32 PortFlags)
```

AST · строки 199–260

```
201 Ветка препроцессора — #if USE_USD_SDK
202   Объявляет — UMaterialInterface* Material = Cast<UMaterialInterface>(Object);
203   Если (!Material)
205     Возвращает false
208   Объявляет — UMaterialExporterUSDOptions* Options = nullptr;
209   Если (ExportTask)
211     Записывает в Options значение Cast<UMaterialExporterUSDOptions>(ExportTask->Options)
213   Если (!Options)
215     Записывает в Options значение GetMutableDefault<UMaterialExporterUSDOptions>()
218     Если (Options && (!ExportTask || !ExportTask->bAutomated))
220       Записывает в Options->MaterialBakingOptions.TexturesDir.Path значение FPaths::Combine(FPaths::GetPath(UExporter::CurrentFilename), TEXT("Textures"))
222       Объявляет — const bool bContinue = SUsdOptionsWindow::ShowExportOptions(*Options);
223       Если (!bContinue)
225         Возвращает false
229   Если (!Options)
231     Возвращает false
235   Записывает в ExportTask->bPrompt значение false
239   Если (UMaterial* Parent = Material->GetMaterial())
241     Объявляет — const FMaterialResource* MaterialResource = Parent->GetMaterialResource(GMaxRHIShaderPlatform);
242     Если (MaterialResource == nullptr)
244       Вызывает Parent->ForceRecompileForRendering()
248   Возвращает UMaterialExporterUsd::ExportMaterial( *Material, Options->MaterialBakingOptions, Options->MetadataOptions, FFilePath{UExporter::CurrentFilename}, ExportTask->bReplaceIdentical, Options->bReExportIdenticalAssets, ExportTask->bAutomated )
257   Ветка препроцессора — #else
258     Возвращает false
```

<a id="sym-405944"></a>

## UMaterialExporterUsd::ExportMaterial

Plugins/Importers/USDImporter/Source/USDExporter/Private/MaterialExporterUSD.cpp, строка 262 · function

```
bool UMaterialExporterUsd::ExportMaterial(const UMaterialInterface & Material,const FUsdMaterialBakingOptions & Options,const FUsdMetadataExportOptions & MetadataOptions,const FFilePath & FilePath,bool bReplaceIdentical,bool bReExportIdenticalAssets,bool bIsAutomated)
```

AST · строки 262–402

```
272 Ветка препроцессора — #if USE_USD_SDK
274   Объявляет — FSHAHash Hash;
275   Объявляет — FSHA1 SHA1;
276   Вызывает UE::MaterialExporterUSD::Private::HashMaterial(Material, SHA1)
277   Вызывает UE::MaterialExporterUSD::Private::HashOptions(Options, SHA1)
278   Вызывает SHA1.Final()
279   Вызывает SHA1.GetHash(&Hash.Hash[0])
280   Объявляет — FString MaterialHashString = Hash.ToString();
282   Если (!IUsdExporterModule::CanExportToLayer(FilePath.FilePath))
284     Возвращает false
287   Объявляет — UsdUnreal::ExportUtils::FUniquePathScope UniquePathScope;
290   Если (FPaths::FileExists(FilePath.FilePath))
292     Если (!bReplaceIdentical)
294       Вызывает USD_LOG_USERINFO(FText::Format( LOCTEXT("FileAlreadyExists", "Skipping export of asset '{0}' as the target file '{1}' already exists."), FText::FromString(Material.GetPathName()), FText::FromString(UExporter::CurrentFilename) ))
299       Возвращает false
302     Иначе
302       Если (!bReExportIdenticalAssets)
306         Объявляет — const bool bUseAssetCache = false;
307         Объявляет — const EUsdInitialLoadSet InitialLoadSet = EUsdInitialLoadSet::LoadNone;
308         Если (UE::FUsdStage TempStage = UnrealUSDWrapper::OpenStage(*FilePath.FilePath, InitialLoadSet, bUseAssetCache))
310           Если (UE::FUsdPrim DefaultPrim = TempStage.GetDefaultPrim())
312             Объявляет — FUsdUnrealAssetInfo Info = UsdUtils::GetPrimAssetInfo(DefaultPrim);
314             Объявляет — const bool bVersionMatches = !Info.Version.IsEmpty() && Info.Version == MaterialHashString;
316             Объявляет — const bool bAssetTypeMatches = !Info.UnrealAssetType.IsEmpty() && Info.UnrealAssetType == Material.GetClass()->GetName();
318             Если (bVersionMatches && bAssetTypeMatches)
320               Вызывает USD_LOG_USERINFO(FText::Format( LOCTEXT( "FileUpToDate", "Skipping export of asset '{0}' as the target file '{1}' already contains up-to-date exported data." ), FText::FromString(Material.GetPathName()), FText::FromString(UExporter::CurrentFilename) ))
329               Возвращает true
336   Объявляет — double StartTime = FPlatformTime::Cycles64();
338   Объявляет — UE::FUsdStage UsdStage = UnrealUSDWrapper::NewStage(*FilePath.FilePath);
339   Если (!UsdStage)
341     Возвращает false
344   Объявляет — FString RootPrimPath = TEXT("/") + UsdUtils::SanitizeUsdIdentifier(*Material.GetName());
346   Объявляет — UE::FUsdPrim RootPrim = UsdStage.DefinePrim(UE::FSdfPath(*RootPrimPath), TEXT("Material"));
347   Если (!RootPrim)
349     Возвращает false
352   Вызывает UsdStage.SetDefaultPrim(RootPrim)
354   Вызывает UsdUtils::SetUnrealSurfaceOutput(RootPrim, Material.GetPathName())
356   Вызывает UnrealToUsd::ConvertMaterialToBakedSurface( Material, Options.Properties, Options.DefaultTextureSize, Options.TexturesDir, RootPrim, Options.bConstantColorAsSingleValue )
365   Если (MetadataOptions.bExportAssetInfo)
367     Объявляет — FUsdUnrealAssetInfo Info;
368     Записывает в Info.Name значение Material.GetName()
369     Записывает в Info.Identifier значение UExporter::CurrentFilename
370     Записывает в Info.Version значение MaterialHashString
371     Записывает в Info.UnrealContentPath значение Material.GetPathName()
372     Записывает в Info.UnrealAssetType значение Material.GetClass()->GetName()
373     Записывает в Info.UnrealExportTime значение FDateTime::Now().ToString()
374     Записывает в Info.UnrealEngineVersion значение FEngineVersion::Current().ToString()
376     Вызывает UsdUtils::SetPrimAssetInfo(RootPrim, Info)
379   Если (MetadataOptions.bExportAssetMetadata)
381     Если (UUsdAssetUserData* UserData = UsdUnreal::ObjectUtils::GetAssetUserData(&Material))
383       Вызывает UnrealToUsd::ConvertMetadata(UserData, RootPrim, MetadataOptions.BlockedPrefixFilters, MetadataOptions.bInvertFilters)
387   Вызывает UsdStage.GetRootLayer().Save()
391   Объявляет — double ElapsedSeconds = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - StartTime);
392   Объявляет — FString Extension = FPaths::GetExtension(FilePath.FilePath);
393   Объявляет — double NumberOfFrames = 1 + UsdStage.GetEndTimeCode() - UsdStage.GetStartTimeCode();
395   Вызывает UE::MaterialExporterUSD::Private::SendAnalytics(Material, Options, bIsAutomated, ElapsedSeconds, NumberOfFrames, Extension)
398   Возвращает true
399   Ветка препроцессора — #else
400     Возвращает false
```

<a id="sym-405945"></a>

## UMaterialExporterUsd::ExportMaterialsForStage

Plugins/Importers/USDImporter/Source/USDExporter/Private/MaterialExporterUSD.cpp, строка 404 · function

```
bool UMaterialExporterUsd::ExportMaterialsForStage(const TArray<UMaterialInterface * > & Materials,const FUsdMaterialBakingOptions & Options,const FUsdMetadataExportOptions & MetadataOptions,const FString & StageRootLayerPath,bool bIsAssetLayer,bool bUsePayload,bool bReplaceIdentical,bool bReExportIdenticalAssets,bool bIsAutomated)
```

AST · строки 404–507

```
416 Ветка препроцессора — #if USE_USD_SDK
417   Если (StageRootLayerPath.IsEmpty())
419     Возвращает false
422   Если (Materials.Num() == 0)
424     Возвращает true
427   Объявляет — UsdUnreal::ExportUtils::FUniquePathScope UniquePathScope;
429   Объявляет — const FString ExtensionNoDot = FPaths::GetExtension(StageRootLayerPath);
434   Объявляет — TSet<FString> UsedFilePathsWithoutExt;
436   Объявляет — TMap<FString, FString> MaterialPathNameToFilePath;
437   Перебор — for (UMaterialInterface* Material : Materials)
439     Если (!Material)
441       Переходит к следующей итерации — continue;
446     Если (UMaterial* Parent = Material->GetMaterial())
448       Объявляет — const FMaterialResource* MaterialResource = Parent->GetMaterialResource(GMaxRHIShaderPlatform);
449       Если (MaterialResource == nullptr)
451         Вызывает Parent->ForceRecompileForRendering()
456     Объявляет — FString MaterialPathName = Material->GetPathName();
459     Объявляет — FString MaterialFilePath = FPaths::Combine(FPaths::GetPath(UExporter::CurrentFilename), FPaths::GetBaseFilename(MaterialPathName));
462     Объявляет — FString FinalPathNoExt = UsdUnreal::ObjectUtils::GetUniqueName(MaterialFilePath, UsedFilePathsWithoutExt);
465     Объявляет — FString FinalPath = FString::Printf(TEXT("%s.%s"), *FinalPathNoExt, *ExtensionNoDot);
467     Если (UMaterialExporterUsd::ExportMaterial( *Material, Options, MetadataOptions, FFilePath{FinalPath}, bReplaceIdentical, bReExportIdenticalAssets, bIsAutomated ))
477       Вызывает UsedFilePathsWithoutExt.Add(FinalPathNoExt)
478       Вызывает MaterialPathNameToFilePath.Add(MaterialPathName, FinalPath)
485   Объявляет — const EUsdInitialLoadSet InitialLoadSet = EUsdInitialLoadSet::LoadAll;
486   Объявляет — const bool bUseStageCache = false;
487   Объявляет — UE::FUsdStage Stage = UnrealUSDWrapper::OpenStage(*StageRootLayerPath, InitialLoadSet, bUseStageCache);
488   Если (!Stage)
490     Возвращает false
493   Объявляет — UE::FSdfLayer RootLayer = Stage.GetRootLayer();
494   Если (!RootLayer)
496     Возвращает false
499   Вызывает UsdUtils::ReplaceUnrealMaterialsWithBaked(Stage, RootLayer, MaterialPathNameToFilePath, bIsAssetLayer, bUsePayload)
501   Вызывает RootLayer.Save()
503   Возвращает true
504   Ветка препроцессора — #else
505     Возвращает false
```

<a id="sym-405946"></a>

## UsdUtils::AddAnalyticsAttributes

Plugins/Importers/USDImporter/Source/USDExporter/Private/MaterialExporterUSDOptions.cpp, строка 9 · function

```
void UsdUtils::AddAnalyticsAttributes(const UMaterialExporterUSDOptions & Options,TArray<FAnalyticsEventAttribute> & InOutAttributes)
```

AST · строки 9–14

```
11 Вызывает UsdUtils::AddAnalyticsAttributes(Options.MaterialBakingOptions, InOutAttributes)
12 Вызывает UsdUtils::AddAnalyticsAttributes(Options.MetadataOptions, InOutAttributes)
13 Вызывает InOutAttributes.Emplace(TEXT("ReExportIdenticalAssets"), Options.bReExportIdenticalAssets)
```

<a id="sym-405947"></a>

## UsdUtils::HashForMaterialExport

Plugins/Importers/USDImporter/Source/USDExporter/Private/MaterialExporterUSDOptions.cpp, строка 16 · function

```
void UsdUtils::HashForMaterialExport(const UMaterialExporterUSDOptions & Options,FSHA1 & HashToUpdate)
```

AST · строки 16–20

```
18 Вызывает UsdUtils::HashForMaterialExport(Options.MaterialBakingOptions, HashToUpdate)
19 Вызывает UsdUtils::HashForExport(Options.MetadataOptions, HashToUpdate)
```

<a id="sym-405948"></a>

## UE::SkeletalMeshExporterUSD::Private::SendAnalytics

Plugins/Importers/USDImporter/Source/USDExporter/Private/SkeletalMeshExporterUSD.cpp, строка 38 · function

```
void UE::SkeletalMeshExporterUSD::Private::SendAnalytics(UObject * Asset,USkeletalMeshExporterUSDOptions * Options,bool bAutomated,double ElapsedSeconds,double NumberOfFrames,const FString & Extension)
```

AST · строки 38–70

```
47 Если (!Asset || !FEngineAnalytics::IsAvailable())
49   Завершает вызов без значения
52 Объявляет — const FString ClassName = IUsdClassesModule::GetClassNameForAnalytics(Asset);
54 Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
55 Вызывает EventAttributes.Emplace(TEXT("AssetType"), ClassName)
57 Если (Options)
59   Вызывает UsdUtils::AddAnalyticsAttributes(*Options, EventAttributes)
62 Вызывает IUsdClassesModule::SendAnalytics( MoveTemp(EventAttributes), FString::Printf(TEXT("Export.%s"), *ClassName), bAutomated, ElapsedSeconds, NumberOfFrames, Extension )
```

<a id="sym-405949"></a>

## UE::SkeletalMeshExporterUSD::Private::HashSkeletalMesh

Plugins/Importers/USDImporter/Source/USDExporter/Private/SkeletalMeshExporterUSD.cpp, строка 72 · function

```
void UE::SkeletalMeshExporterUSD::Private::HashSkeletalMesh(const USkeletalMesh * SkeletalMesh,FSHA1 & InOutHashToUpdate)
```

AST · строки 72–92

```
74 Если (const FSkeletalMeshRenderData* RenderData = SkeletalMesh->GetResourceForRendering())
76   Объявляет — const FString& DDCKey = RenderData->DerivedDataKey;
77   Вызывает InOutHashToUpdate.UpdateWithString(*DDCKey, DDCKey.Len())
80 Перебор — for (const FSkeletalMaterial& SkeletalMaterial : SkeletalMesh->GetMaterials())
82   Объявляет — FString MaterialPath = TEXT("None");
83   Если (SkeletalMaterial.MaterialInterface)
85     Записывает в MaterialPath значение SkeletalMaterial.MaterialInterface->GetPathName()
87   Вызывает InOutHashToUpdate.UpdateWithString(*MaterialPath, MaterialPath.Len())
```

<a id="sym-405950"></a>

## USkeletalMeshExporterUsd::USkeletalMeshExporterUsd

Plugins/Importers/USDImporter/Source/USDExporter/Private/SkeletalMeshExporterUSD.cpp, строка 95 · function

```
USkeletalMeshExporterUsd::USkeletalMeshExporterUsd()
```

AST · строки 95–102

```
97 Ветка препроцессора — #if USE_USD_SDK
98   Вызывает UnrealUSDWrapper::AddUsdExportFileFormatDescriptions(FormatExtension, FormatDescription)
99   Записывает в SupportedClass значение USkeletalMesh::StaticClass()
100   Записывает в bText значение false
```

<a id="sym-405951"></a>

## USkeletalMeshExporterUsd::ExportBinary

Plugins/Importers/USDImporter/Source/USDExporter/Private/SkeletalMeshExporterUSD.cpp, строка 104 · function

```
bool USkeletalMeshExporterUsd::ExportBinary(UObject * Object,const TCHAR * Type,FArchive & Ar,FFeedbackContext * Warn,int32 FileIndex,uint32 PortFlags)
```

AST · строки 104–431

```
113 Ветка препроцессора — #if USE_USD_SDK
114   Объявляет — USkeletalMesh* SkeletalMesh = CastChecked<USkeletalMesh>(Object);
115   Если (!SkeletalMesh)
117     Возвращает false
120   Объявляет — USkeletalMeshExporterUSDOptions* Options = nullptr;
121   Если (ExportTask)
123     Записывает в Options значение Cast<USkeletalMeshExporterUSDOptions>(ExportTask->Options)
125   Если (!Options)
127     Записывает в Options значение GetMutableDefault<USkeletalMeshExporterUSDOptions>()
130     Если (Options && (!ExportTask || !ExportTask->bAutomated))
132       Записывает в Options->MeshAssetOptions.MaterialBakingOptions.TexturesDir.Path значение FPaths::Combine( FPaths::GetPath(UExporter::CurrentFilename), TEXT("Textures") )
137       Объявляет — const bool bContinue = SUsdOptionsWindow::ShowExportOptions(*Options);
138       Если (!bContinue)
140         Возвращает false
144   Если (!Options)
146     Возвращает false
150   Записывает в ExportTask->bPrompt значение false
155   Объявляет — FString PayloadFilename = UExporter::CurrentFilename;
156   Если (Options && Options->MeshAssetOptions.bUsePayload)
158     Объявляет — FString PathPart;
159     Объявляет — FString FilenamePart;
160     Объявляет — FString ExtensionPart;
161     Вызывает FPaths::Split(PayloadFilename, PathPart, FilenamePart, ExtensionPart)
163     Если (FormatExtension.Contains(Options->MeshAssetOptions.PayloadFormat))
165       Записывает в ExtensionPart значение Options->MeshAssetOptions.PayloadFormat
168     Записывает в PayloadFilename значение FPaths::Combine(PathPart, FilenamePart + TEXT("_payload.") + ExtensionPart)
171   Если (!IUsdExporterModule::CanExportToLayer(UExporter::CurrentFilename) || (Options->MeshAssetOptions.bUsePayload && !IUsdExporterModule::CanExportToLayer(PayloadFilename)))
174     Возвращает false
177   Объявляет — UsdUnreal::ExportUtils::FUniquePathScope UniquePathScope;
180   Объявляет — FSHA1 SHA1;
181   Вызывает UE::SkeletalMeshExporterUSD::Private::HashSkeletalMesh(SkeletalMesh, SHA1)
182   Вызывает UsdUtils::HashForSkeletalMeshExport(*Options, SHA1)
183   Вызывает SHA1.Final()
184   Объявляет — FSHAHash Hash;
185   Вызывает SHA1.GetHash(&Hash.Hash[0])
186   Объявляет — FString CurrentHashString = Hash.ToString();
189   Если (FPaths::FileExists(UExporter::CurrentFilename) && FPaths::FileExists(PayloadFilename))
191     Если (!ExportTask->bReplaceIdentical)
193       Вызывает USD_LOG_USERINFO(FText::Format( LOCTEXT("FileAlreadyExists", "Skipping export of asset '{0}' as the target file '{1}' already exists."), FText::FromString(Object->GetPathName()), FText::FromString(UExporter::CurrentFilename) ))
198       Возвращает false
201     Иначе
201       Если (!Options->bReExportIdenticalAssets)
203         Объявляет — bool bSkipMeshExport = false;
207         Объявляет — const bool bUseStageCache = false;
208         Объявляет — const EUsdInitialLoadSet InitialLoadSet = EUsdInitialLoadSet::LoadNone;
209         Если (UE::FUsdStage TempStage = UnrealUSDWrapper::OpenStage(*UExporter::CurrentFilename, InitialLoadSet, bUseStageCache))
211           Если (UE::FUsdPrim DefaultPrim = TempStage.GetDefaultPrim())
213             Объявляет — FUsdUnrealAssetInfo Info = UsdUtils::GetPrimAssetInfo(DefaultPrim);
215             Объявляет — const bool bVersionMatches = !Info.Version.IsEmpty() && Info.Version == CurrentHashString;
217             Объявляет — const bool bAssetTypeMatches = !Info.UnrealAssetType.IsEmpty() && Info.UnrealAssetType == SkeletalMesh->GetClass()->GetName();
219             Если (bVersionMatches && bAssetTypeMatches)
221               Вызывает USD_LOG_USERINFO(FText::Format( LOCTEXT( "FileUpToDate", "Skipping export of asset '{0}' as the target file '{1}' already contains up-to-date exported data." ), FText::FromString(SkeletalMesh->GetPathName()), FText::FromString(UExporter::CurrentFilename) ))
230               Записывает в bSkipMeshExport значение true
235         Если (bSkipMeshExport)
238           Если (Options->MeshAssetOptions.bBakeMaterials)
240             Объявляет — TSet<UMaterialInterface*> MaterialsToBake;
241             Перебор — for (const FSkeletalMaterial& SkeletalMaterial : SkeletalMesh->GetMaterials())
243               Вызывает MaterialsToBake.Add(SkeletalMaterial.MaterialInterface)
246             Объявляет — const bool bIsAssetLayer = true;
247             Вызывает UMaterialExporterUsd::ExportMaterialsForStage( MaterialsToBake.Array(), Options->MeshAssetOptions.MaterialBakingOptions, Options->MetadataOptions, UExporter::CurrentFilename, bIsAssetLayer, Options->MeshAssetOptions.bUsePayload, ExportTask->bReplaceIdentical, Options->bReExportIdenticalAssets, ExportTask->bAutomated )
260           Возвращает true
265   Объявляет — double StartTime = FPlatformTime::Cycles64();
268   Объявляет — UE::FUsdStage UsdStage = UnrealUSDWrapper::NewStage(*PayloadFilename);
269   Если (!UsdStage)
271     Возвращает false
274   Если (Options)
276     Вызывает UsdUtils::SetUsdStageMetersPerUnit(UsdStage, Options->StageOptions.MetersPerUnit)
277     Вызывает UsdUtils::SetUsdStageUpAxis(UsdStage, Options->StageOptions.UpAxis)
280   Объявляет — FString RootPrimPath = (TEXT("/") + UsdUtils::SanitizeUsdIdentifier(*SkeletalMesh->GetName()));
282   Объявляет — const bool bExportAsSkeletal = !Options->MeshAssetOptions.bConvertSkeletalToNonSkeletal;
283   Объявляет — UE::FUsdPrim RootPrim = UsdStage.DefinePrim(UE::FSdfPath(*RootPrimPath), bExportAsSkeletal ? TEXT("SkelRoot") : TEXT("Mesh"));
284   Если (!RootPrim)
286     Возвращает false
289   Вызывает UsdStage.SetDefaultPrim(RootPrim)
292   Объявляет — UE::FUsdStage AssetStage;
296   Если (Options && Options->MeshAssetOptions.bUsePayload)
298     Записывает в AssetStage значение UnrealUSDWrapper::NewStage(*UExporter::CurrentFilename)
299     Если (AssetStage)
301       Вызывает UsdUtils::SetUsdStageMetersPerUnit(AssetStage, Options->StageOptions.MetersPerUnit)
302       Вызывает UsdUtils::SetUsdStageUpAxis(AssetStage, Options->StageOptions.UpAxis)
304       Если (UE::FUsdPrim AssetRootPrim = AssetStage.DefinePrim(UE::FSdfPath(*RootPrimPath)))
306         Вызывает AssetStage.SetDefaultPrim(AssetRootPrim)
307         Вызывает UsdUtils::AddPayload(AssetRootPrim, *PayloadFilename)
312   Иначе
314     Записывает в AssetStage значение UsdStage
317   Если (bExportAsSkeletal)
319     Вызывает UnrealToUsd::ConvertSkeletalMesh( SkeletalMesh, RootPrim, UsdUtils::GetDefaultTimeCode(), &AssetStage, Options->MeshAssetOptions.LowestMeshLOD, Options->MeshAssetOptions.HighestMeshLOD )
328   Иначе
330     Вызывает UnrealToUsd::ConvertSkeletalMeshToStaticMesh(SkeletalMesh, RootPrim, UsdUtils::GetDefaultTimeCode(), &AssetStage)
333   Если (UE::FUsdPrim AssetDefaultPrim = AssetStage.GetDefaultPrim())
335     Если (Options->MetadataOptions.bExportAssetInfo)
337       Объявляет — FUsdUnrealAssetInfo Info;
338       Записывает в Info.Name значение SkeletalMesh->GetName()
339       Записывает в Info.Identifier значение UExporter::CurrentFilename
340       Записывает в Info.Version значение CurrentHashString
341       Записывает в Info.UnrealContentPath значение SkeletalMesh->GetPathName()
342       Записывает в Info.UnrealAssetType значение SkeletalMesh->GetClass()->GetName()
343       Записывает в Info.UnrealExportTime значение FDateTime::Now().ToString()
344       Записывает в Info.UnrealEngineVersion значение FEngineVersion::Current().ToString()
346       Вызывает UsdUtils::SetPrimAssetInfo(AssetDefaultPrim, Info)
349     Если (Options->MetadataOptions.bExportAssetMetadata)
351       Если (UUsdAssetUserData* UserData = UsdUnreal::ObjectUtils::GetAssetUserData(SkeletalMesh))
353         Вызывает UnrealToUsd::ConvertMetadata( UserData, AssetDefaultPrim, Options->MetadataOptions.BlockedPrefixFilters, Options->MetadataOptions.bInvertFilters )
361       Если (USkeleton* Skeleton = SkeletalMesh->GetSkeleton())
363         Если (UUsdAssetUserData* UserData = UsdUnreal::ObjectUtils::GetAssetUserData(Skeleton))
365           Если (UserData->StageIdentifierToMetadata.Num() > 0)
367             Объявляет — UE::FUsdPrim SkelPrim = AssetStage.OverridePrim( UE::FSdfPath(*RootPrimPath).AppendChild(UnrealIdentifiers::ExportedSkeletonPrimName) );
370             Вызывает UnrealToUsd::ConvertMetadata( UserData, SkelPrim, Options->MetadataOptions.BlockedPrefixFilters, Options->MetadataOptions.bInvertFilters )
383   Если (Options->MeshAssetOptions.bBakeMaterials)
385     Объявляет — TSet<UMaterialInterface*> MaterialsToBake;
386     Перебор — for (const FSkeletalMaterial& SkeletalMaterial : SkeletalMesh->GetMaterials())
388       Вызывает MaterialsToBake.Add(SkeletalMaterial.MaterialInterface)
391     Объявляет — const bool bIsAssetLayer = true;
392     Вызывает UMaterialExporterUsd::ExportMaterialsForStage( MaterialsToBake.Array(), Options->MeshAssetOptions.MaterialBakingOptions, Options->MetadataOptions, AssetStage.GetRootLayer().GetRealPath(), bIsAssetLayer, Options->MeshAssetOptions.bUsePayload, ExportTask->bReplaceIdentical, Options->bReExportIdenticalAssets, ExportTask->bAutomated )
405   Если (AssetStage && UsdStage != AssetStage)
407     Вызывает AssetStage.GetRootLayer().Save()
409   Вызывает UsdStage.GetRootLayer().Save()
413   Объявляет — bool bAutomated = ExportTask ? ExportTask->bAutomated : false;
414   Объявляет — double ElapsedSeconds = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - StartTime);
415   Объявляет — FString Extension = FPaths::GetExtension(UExporter::CurrentFilename);
417   Вызывает UE::SkeletalMeshExporterUSD::Private::SendAnalytics( Object, Options, bAutomated, ElapsedSeconds, UsdUtils::GetUsdStageNumFrames(AssetStage), Extension )
427   Возвращает true
428   Ветка препроцессора — #else
429     Возвращает false
```

<a id="sym-405952"></a>

## UsdUtils::AddAnalyticsAttributes

Plugins/Importers/USDImporter/Source/USDExporter/Private/SkeletalMeshExporterUSDOptions.cpp, строка 9 · function

```
void UsdUtils::AddAnalyticsAttributes(const USkeletalMeshExporterUSDOptions & Options,TArray<FAnalyticsEventAttribute> & InOutAttributes)
```

AST · строки 9–15

```
11 Вызывает UsdUtils::AddAnalyticsAttributes(Options.StageOptions, InOutAttributes)
12 Вызывает UsdUtils::AddAnalyticsAttributes(Options.MeshAssetOptions, InOutAttributes)
13 Вызывает UsdUtils::AddAnalyticsAttributes(Options.MetadataOptions, InOutAttributes)
14 Вызывает InOutAttributes.Emplace(TEXT("ReExportIdenticalAssets"), Options.bReExportIdenticalAssets)
```

<a id="sym-405953"></a>

## UsdUtils::HashForSkeletalMeshExport

Plugins/Importers/USDImporter/Source/USDExporter/Private/SkeletalMeshExporterUSDOptions.cpp, строка 17 · function

```
void UsdUtils::HashForSkeletalMeshExport(const USkeletalMeshExporterUSDOptions & Options,FSHA1 & HashToUpdate)
```

AST · строки 17–24

```
19 Вызывает UsdUtils::HashForExport(Options.StageOptions, HashToUpdate)
20 Вызывает UsdUtils::HashForMeshExport(Options.MeshAssetOptions, HashToUpdate)
22 Вызывает HashToUpdate.Update(reinterpret_cast<const uint8*>(&Options.MeshAssetOptions.bConvertSkeletalToNonSkeletal), sizeof(Options.MeshAssetOptions.bConvertSkeletalToNonSkeletal))
23 Вызывает UsdUtils::HashForExport(Options.MetadataOptions, HashToUpdate)
```

<a id="sym-405954"></a>

## UE::StaticMeshExporterUSD::Private::SendAnalytics

Plugins/Importers/USDImporter/Source/USDExporter/Private/StaticMeshExporterUSD.cpp, строка 36 · function

```
void UE::StaticMeshExporterUSD::Private::SendAnalytics(UStaticMesh * Asset,UStaticMeshExporterUSDOptions * Options,bool bAutomated,double ElapsedSeconds,double NumberOfFrames,const FString & Extension)
```

AST · строки 36–69

```
45 Если (!Asset || !FEngineAnalytics::IsAvailable())
47   Завершает вызов без значения
50 Объявляет — const FString ClassName = IUsdClassesModule::GetClassNameForAnalytics(Asset);
52 Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
53 Вызывает EventAttributes.Emplace(TEXT("AssetType"), ClassName)
54 Вызывает EventAttributes.Emplace(TEXT("IsNaniteEnabled"), Asset->IsNaniteEnabled())
56 Если (Options)
58   Вызывает UsdUtils::AddAnalyticsAttributes(*Options, EventAttributes)
61 Вызывает IUsdClassesModule::SendAnalytics( MoveTemp(EventAttributes), FString::Printf(TEXT("Export.%s"), *ClassName), bAutomated, ElapsedSeconds, NumberOfFrames, Extension )
```

<a id="sym-405955"></a>

## UE::StaticMeshExporterUSD::Private::HashStaticMesh

Plugins/Importers/USDImporter/Source/USDExporter/Private/StaticMeshExporterUSD.cpp, строка 71 · function

```
void UE::StaticMeshExporterUSD::Private::HashStaticMesh(const UStaticMesh * StaticMesh,FSHA1 & InOutHashToUpdate)
```

AST · строки 71–91

```
73 Если (const FStaticMeshRenderData* RenderData = StaticMesh->GetRenderData())
75   Объявляет — const FString& DDCKey = RenderData->DerivedDataKey;
76   Вызывает InOutHashToUpdate.UpdateWithString(*DDCKey, DDCKey.Len())
79 Перебор — for (const FStaticMaterial& StaticMaterial : StaticMesh->GetStaticMaterials())
81   Объявляет — FString MaterialPath = TEXT("None");
82   Если (StaticMaterial.MaterialInterface)
84     Записывает в MaterialPath значение StaticMaterial.MaterialInterface->GetPathName()
86   Вызывает InOutHashToUpdate.UpdateWithString(*MaterialPath, MaterialPath.Len())
```

<a id="sym-405956"></a>

## UStaticMeshExporterUsd::IsUsdAvailable

Plugins/Importers/USDImporter/Source/USDExporter/Private/StaticMeshExporterUSD.cpp, строка 94 · function

```
bool UStaticMeshExporterUsd::IsUsdAvailable()
```

AST · строки 94–101

```
96 Ветка препроцессора — #if USE_USD_SDK
97   Возвращает true
98   Ветка препроцессора — #else
99     Возвращает false
```

<a id="sym-405957"></a>

## UStaticMeshExporterUsd::UStaticMeshExporterUsd

Plugins/Importers/USDImporter/Source/USDExporter/Private/StaticMeshExporterUSD.cpp, строка 103 · function

```
UStaticMeshExporterUsd::UStaticMeshExporterUsd()
```

AST · строки 103–110

```
105 Ветка препроцессора — #if USE_USD_SDK
106   Вызывает UnrealUSDWrapper::AddUsdExportFileFormatDescriptions(FormatExtension, FormatDescription)
107   Записывает в SupportedClass значение UStaticMesh::StaticClass()
108   Записывает в bText значение false
```

<a id="sym-405958"></a>

## UStaticMeshExporterUsd::ExportBinary

Plugins/Importers/USDImporter/Source/USDExporter/Private/StaticMeshExporterUSD.cpp, строка 112 · function

```
bool UStaticMeshExporterUsd::ExportBinary(UObject * Object,const TCHAR * Type,FArchive & Ar,FFeedbackContext * Warn,int32 FileIndex,uint32 PortFlags)
```

AST · строки 112–409

```
114 Ветка препроцессора — #if USE_USD_SDK
115   Объявляет — UStaticMesh* StaticMesh = CastChecked<UStaticMesh>(Object);
116   Если (!StaticMesh)
118     Возвращает false
121   Объявляет — UStaticMeshExporterUSDOptions* Options = nullptr;
122   Если (ExportTask)
124     Записывает в Options значение Cast<UStaticMeshExporterUSDOptions>(ExportTask->Options)
126   Если (!Options)
128     Записывает в Options значение GetMutableDefault<UStaticMeshExporterUSDOptions>()
131     Если (Options && (!ExportTask || !ExportTask->bAutomated))
133       Записывает в Options->MeshAssetOptions.MaterialBakingOptions.TexturesDir.Path значение FPaths::Combine( FPaths::GetPath(UExporter::CurrentFilename), TEXT("Textures") )
138       Объявляет — const bool bContinue = SUsdOptionsWindow::ShowExportOptions(*Options);
139       Если (!bContinue)
141         Возвращает false
145   Если (!Options)
147     Возвращает false
156   Записывает в ExportTask->bPrompt значение false
161   Объявляет — FString PayloadFilename = UExporter::CurrentFilename;
162   Если (Options->MeshAssetOptions.bUsePayload)
164     Объявляет — FString PathPart;
165     Объявляет — FString FilenamePart;
166     Объявляет — FString ExtensionPart;
167     Вызывает FPaths::Split(PayloadFilename, PathPart, FilenamePart, ExtensionPart)
169     Если (FormatExtension.Contains(Options->MeshAssetOptions.PayloadFormat))
171       Записывает в ExtensionPart значение Options->MeshAssetOptions.PayloadFormat
174     Записывает в PayloadFilename значение FPaths::Combine(PathPart, FilenamePart + TEXT("_payload.") + ExtensionPart)
177   Если (!IUsdExporterModule::CanExportToLayer(UExporter::CurrentFilename) || (Options->MeshAssetOptions.bUsePayload && !IUsdExporterModule::CanExportToLayer(PayloadFilename)))
180     Возвращает false
183   Объявляет — UsdUnreal::ExportUtils::FUniquePathScope UniquePathScope;
186   Объявляет — FSHA1 SHA1;
187   Вызывает UE::StaticMeshExporterUSD::Private::HashStaticMesh(StaticMesh, SHA1)
188   Вызывает UsdUtils::HashForStaticMeshExport(*Options, SHA1)
189   Вызывает SHA1.Final()
190   Объявляет — FSHAHash Hash;
191   Вызывает SHA1.GetHash(&Hash.Hash[0])
192   Объявляет — FString CurrentHashString = Hash.ToString();
195   Если (FPaths::FileExists(UExporter::CurrentFilename) && FPaths::FileExists(PayloadFilename))
197     Если (!ExportTask->bReplaceIdentical)
199       Вызывает USD_LOG_USERINFO(FText::Format( LOCTEXT("FileAlreadyExists", "Skipping export of asset '{0}' as the target file '{1}' already exists."), FText::FromString(Object->GetPathName()), FText::FromString(UExporter::CurrentFilename) ))
204       Возвращает false
207     Иначе
207       Если (!Options->bReExportIdenticalAssets)
209         Объявляет — bool bSkipMeshExport = false;
213         Объявляет — const bool bUseStageCache = false;
214         Объявляет — const EUsdInitialLoadSet InitialLoadSet = EUsdInitialLoadSet::LoadNone;
215         Если (UE::FUsdStage TempStage = UnrealUSDWrapper::OpenStage(*UExporter::CurrentFilename, InitialLoadSet, bUseStageCache))
217           Если (UE::FUsdPrim DefaultPrim = TempStage.GetDefaultPrim())
219             Объявляет — FUsdUnrealAssetInfo Info = UsdUtils::GetPrimAssetInfo(DefaultPrim);
221             Объявляет — const bool bVersionMatches = !Info.Version.IsEmpty() && Info.Version == CurrentHashString;
223             Объявляет — const bool bAssetTypeMatches = !Info.UnrealAssetType.IsEmpty() && Info.UnrealAssetType == StaticMesh->GetClass()->GetName();
225             Если (bVersionMatches && bAssetTypeMatches)
227               Вызывает USD_LOG_USERINFO(FText::Format( LOCTEXT( "FileUpToDate", "Skipping export of asset '{0}' as the target file '{1}' already contains up-to-date exported data." ), FText::FromString(StaticMesh->GetPathName()), FText::FromString(UExporter::CurrentFilename) ))
236               Записывает в bSkipMeshExport значение true
241         Если (bSkipMeshExport)
244           Если (Options->MeshAssetOptions.bBakeMaterials)
246             Объявляет — TSet<UMaterialInterface*> MaterialsToBake;
247             Перебор — for (const FStaticMaterial& StaticMaterial : StaticMesh->GetStaticMaterials())
249               Вызывает MaterialsToBake.Add(StaticMaterial.MaterialInterface)
252             Объявляет — const bool bIsAssetLayer = true;
253             Вызывает UMaterialExporterUsd::ExportMaterialsForStage( MaterialsToBake.Array(), Options->MeshAssetOptions.MaterialBakingOptions, Options->MetadataOptions, UExporter::CurrentFilename, bIsAssetLayer, Options->MeshAssetOptions.bUsePayload, ExportTask->bReplaceIdentical, Options->bReExportIdenticalAssets, ExportTask->bAutomated )
266           Возвращает true
271   Объявляет — double StartTime = FPlatformTime::Cycles64();
274   Объявляет — UE::FUsdStage UsdStage = UnrealUSDWrapper::NewStage(*PayloadFilename);
275   Если (!UsdStage)
277     Возвращает false
280   Вызывает UsdUtils::SetUsdStageMetersPerUnit(UsdStage, Options->StageOptions.MetersPerUnit)
281   Вызывает UsdUtils::SetUsdStageUpAxis(UsdStage, Options->StageOptions.UpAxis)
283   Объявляет — FString RootPrimPath = (TEXT("/") + UsdUtils::SanitizeUsdIdentifier(*StaticMesh->GetName()));
285   Объявляет — UE::FUsdPrim RootPrim = UsdStage.DefinePrim(UE::FSdfPath(*RootPrimPath));
286   Если (!RootPrim)
288     Возвращает false
291   Вызывает UsdStage.SetDefaultPrim(RootPrim)
294   Объявляет — UE::FUsdStage AssetStage;
298   Если (Options->MeshAssetOptions.bUsePayload)
300     Записывает в AssetStage значение UnrealUSDWrapper::NewStage(*UExporter::CurrentFilename)
301     Если (AssetStage)
303       Вызывает UsdUtils::SetUsdStageMetersPerUnit(AssetStage, Options->StageOptions.MetersPerUnit)
304       Вызывает UsdUtils::SetUsdStageUpAxis(AssetStage, Options->StageOptions.UpAxis)
306       Если (UE::FUsdPrim AssetRootPrim = AssetStage.DefinePrim(UE::FSdfPath(*RootPrimPath)))
308         Вызывает AssetStage.SetDefaultPrim(AssetRootPrim)
310         Вызывает UsdUtils::AddPayload(AssetRootPrim, *PayloadFilename)
315   Иначе
317     Записывает в AssetStage значение UsdStage
320   Вызывает UnrealToUsd::ConvertStaticMesh( StaticMesh, RootPrim, UsdUtils::GetDefaultTimeCode(), &AssetStage, Options->MeshAssetOptions.LowestMeshLOD, Options->MeshAssetOptions.HighestMeshLOD, Options->MeshAssetOptions.bExportStaticMeshSourceData )
330   Если (UE::FUsdPrim AssetDefaultPrim = AssetStage.GetDefaultPrim())
332     Если (Options->MetadataOptions.bExportAssetInfo)
334       Объявляет — FUsdUnrealAssetInfo Info;
335       Записывает в Info.Name значение StaticMesh->GetName()
336       Записывает в Info.Identifier значение UExporter::CurrentFilename
337       Записывает в Info.Version значение CurrentHashString
338       Записывает в Info.UnrealContentPath значение StaticMesh->GetPathName()
339       Записывает в Info.UnrealAssetType значение StaticMesh->GetClass()->GetName()
340       Записывает в Info.UnrealExportTime значение FDateTime::Now().ToString()
341       Записывает в Info.UnrealEngineVersion значение FEngineVersion::Current().ToString()
343       Вызывает UsdUtils::SetPrimAssetInfo(AssetDefaultPrim, Info)
346     Если (Options->MetadataOptions.bExportAssetMetadata)
348       Если (UUsdAssetUserData* UserData = UsdUnreal::ObjectUtils::GetAssetUserData(StaticMesh))
350         Вызывает UnrealToUsd::ConvertMetadata( UserData, AssetDefaultPrim, Options->MetadataOptions.BlockedPrefixFilters, Options->MetadataOptions.bInvertFilters )
361   Если (Options->MeshAssetOptions.bBakeMaterials)
363     Объявляет — TSet<UMaterialInterface*> MaterialsToBake;
364     Перебор — for (const FStaticMaterial& StaticMaterial : StaticMesh->GetStaticMaterials())
366       Вызывает MaterialsToBake.Add(StaticMaterial.MaterialInterface)
369     Объявляет — const bool bIsAssetLayer = true;
370     Вызывает UMaterialExporterUsd::ExportMaterialsForStage( MaterialsToBake.Array(), Options->MeshAssetOptions.MaterialBakingOptions, Options->MetadataOptions, AssetStage.GetRootLayer().GetRealPath(), bIsAssetLayer, Options->MeshAssetOptions.bUsePayload, ExportTask->bReplaceIdentical, Options->bReExportIdenticalAssets, ExportTask->bAutomated )
383   Вызывает UsdStage.GetRootLayer().Save()
384   Если (AssetStage && UsdStage != AssetStage)
386     Вызывает AssetStage.GetRootLayer().Save()
391   Объявляет — bool bAutomated = ExportTask ? ExportTask->bAutomated : false;
392   Объявляет — double ElapsedSeconds = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - StartTime);
393   Объявляет — FString Extension = FPaths::GetExtension(UExporter::CurrentFilename);
395   Вызывает UE::StaticMeshExporterUSD::Private::SendAnalytics( StaticMesh, Options, bAutomated, ElapsedSeconds, UsdUtils::GetUsdStageNumFrames(AssetStage), Extension )
405   Возвращает true
406   Ветка препроцессора — #else
407     Возвращает false
```

<a id="sym-405959"></a>

## UsdUtils::AddAnalyticsAttributes

Plugins/Importers/USDImporter/Source/USDExporter/Private/StaticMeshExporterUSDOptions.cpp, строка 9 · function

```
void UsdUtils::AddAnalyticsAttributes(const UStaticMeshExporterUSDOptions & Options,TArray<FAnalyticsEventAttribute> & InOutAttributes)
```

AST · строки 9–15

```
11 Вызывает UsdUtils::AddAnalyticsAttributes(Options.StageOptions, InOutAttributes)
12 Вызывает UsdUtils::AddAnalyticsAttributes(Options.MeshAssetOptions, InOutAttributes)
13 Вызывает UsdUtils::AddAnalyticsAttributes(Options.MetadataOptions, InOutAttributes)
14 Вызывает InOutAttributes.Emplace(TEXT("ReExportIdenticalAssets"), Options.bReExportIdenticalAssets)
```

<a id="sym-405960"></a>

## UsdUtils::HashForStaticMeshExport

Plugins/Importers/USDImporter/Source/USDExporter/Private/StaticMeshExporterUSDOptions.cpp, строка 17 · function

```
void UsdUtils::HashForStaticMeshExport(const UStaticMeshExporterUSDOptions & Options,FSHA1 & HashToUpdate)
```

AST · строки 17–22

```
19 Вызывает UsdUtils::HashForExport(Options.StageOptions, HashToUpdate)
20 Вызывает UsdUtils::HashForMeshExport(Options.MeshAssetOptions, HashToUpdate)
21 Вызывает UsdUtils::HashForExport(Options.MetadataOptions, HashToUpdate)
```

<a id="sym-405961"></a>

## UsdUtils::AddAnalyticsAttributes

Plugins/Importers/USDImporter/Source/USDExporter/Private/USDAssetOptions.cpp, строка 9 · function

```
void UsdUtils::AddAnalyticsAttributes(const FUsdMaterialBakingOptions & Options,TArray<FAnalyticsEventAttribute> & InOutAttributes)
```

AST · строки 9–27

```
11 Объявляет — FString BakedPropertiesString;
13 Объявляет — const UEnum* PropertyEnum = StaticEnum<EMaterialProperty>();
14 Перебор — for (const FPropertyEntry& PropertyEntry : Options.Properties)
16   Объявляет — FString PropertyString = PropertyEnum->GetNameByValue(PropertyEntry.Property).ToString();
17   Вызывает PropertyString.RemoveFromStart(TEXT("MP_"))
18   Обновляет BakedPropertiesString операцией += с PropertyString + TEXT(", ")
21 Вызывает BakedPropertiesString.RemoveFromEnd(TEXT(", "))
24 Вызывает InOutAttributes.Emplace(TEXT("BakedProperties"), BakedPropertiesString)
25 Вызывает InOutAttributes.Emplace(TEXT("DefaultTextureSize"), Options.DefaultTextureSize.ToString())
26 Вызывает InOutAttributes.Emplace(TEXT("ConstantColorAsSingleValue"), Options.bConstantColorAsSingleValue)
```

<a id="sym-405962"></a>

## UsdUtils::AddAnalyticsAttributes

Plugins/Importers/USDImporter/Source/USDExporter/Private/USDAssetOptions.cpp, строка 29 · function

```
void UsdUtils::AddAnalyticsAttributes(const FUsdMeshAssetOptions & Options,TArray<FAnalyticsEventAttribute> & InOutAttributes)
```

AST · строки 29–44

```
31 Вызывает InOutAttributes.Emplace(TEXT("UsePayload"), LexToString(Options.bUsePayload))
32 Если (Options.bUsePayload)
34   Вызывает InOutAttributes.Emplace(TEXT("PayloadFormat"), Options.PayloadFormat)
36 Вызывает InOutAttributes.Emplace(TEXT("BakeMaterials"), Options.bBakeMaterials)
37 Если (Options.bBakeMaterials)
39   Вызывает UsdUtils::AddAnalyticsAttributes(Options.MaterialBakingOptions, InOutAttributes)
41 Вызывает InOutAttributes.Emplace(TEXT("LowestMeshLOD"), LexToString(Options.LowestMeshLOD))
42 Вызывает InOutAttributes.Emplace(TEXT("HighestMeshLOD"), LexToString(Options.HighestMeshLOD))
43 Вызывает InOutAttributes.Emplace(TEXT("ExportStaticMeshSourceData"), Options.bExportStaticMeshSourceData)
```

<a id="sym-405963"></a>

## UsdUtils::HashForMaterialExport

Plugins/Importers/USDImporter/Source/USDExporter/Private/USDAssetOptions.cpp, строка 46 · function

```
void UsdUtils::HashForMaterialExport(const FUsdMaterialBakingOptions & Options,FSHA1 & HashToUpdate)
```

AST · строки 46–57

```
48 Вызывает HashToUpdate.Update(reinterpret_cast<const uint8*>(Options.Properties.GetData()), Options.Properties.Num() * Options.Properties.GetTypeSize())
50 Вызывает HashToUpdate.Update(reinterpret_cast<const uint8*>(&Options.DefaultTextureSize), sizeof(Options.DefaultTextureSize))
52 Вызывает HashToUpdate.Update(reinterpret_cast<const uint8*>(&Options.bConstantColorAsSingleValue), sizeof(Options.bConstantColorAsSingleValue))
56 Вызывает HashToUpdate.UpdateWithString(*Options.TexturesDir.Path, Options.TexturesDir.Path.Len())
```

<a id="sym-405964"></a>

## UsdUtils::HashForMeshExport

Plugins/Importers/USDImporter/Source/USDExporter/Private/USDAssetOptions.cpp, строка 59 · function

```
void UsdUtils::HashForMeshExport(const FUsdMeshAssetOptions & Options,FSHA1 & HashToUpdate)
```

AST · строки 59–73

```
61 Вызывает HashToUpdate.Update(reinterpret_cast<const uint8*>(&Options.bUsePayload), sizeof(Options.bUsePayload))
62 Если (Options.bUsePayload)
64   Вызывает HashToUpdate.UpdateWithString(*Options.PayloadFormat, Options.PayloadFormat.Len())
68 Вызывает HashToUpdate.Update(reinterpret_cast<const uint8*>(&Options.bBakeMaterials), sizeof(Options.bBakeMaterials))
70 Вызывает HashToUpdate.Update(reinterpret_cast<const uint8*>(&Options.LowestMeshLOD), sizeof(Options.LowestMeshLOD))
71 Вызывает HashToUpdate.Update(reinterpret_cast<const uint8*>(&Options.HighestMeshLOD), sizeof(Options.HighestMeshLOD))
72 Вызывает HashToUpdate.Update(reinterpret_cast<const uint8*>(&Options.bExportStaticMeshSourceData), sizeof(Options.bExportStaticMeshSourceData))
```

<a id="sym-405965"></a>

## UE::USDExporter::Private::GetPrim

Plugins/Importers/USDImporter/Source/USDExporter/Private/USDConversionBlueprintContext.cpp, строка 34 · function

```
UE::FUsdPrim UE::USDExporter::Private::GetPrim(const UE::FUsdStage & Stage,const FString & PrimPath)
```

AST · строки 34–43

```
36 Если (!Stage)
38   Вызывает USD_LOG_USERERROR(LOCTEXT("MissingStage", "Export context has no stage set! Call SetStage with a root layer filepath first."))
39   Возвращает {}
42 Возвращает Stage.GetPrimAtPath(UE::FSdfPath(*PrimPath))
```

<a id="sym-405966"></a>

## UE::USDExporter::Private::ConvertPropertyEntriesIntoFlattenMaterial

Plugins/Importers/USDImporter/Source/USDExporter/Private/USDConversionBlueprintContext.cpp, строка 45 · function

```
void UE::USDExporter::Private::ConvertPropertyEntriesIntoFlattenMaterial(const TArray<FPropertyEntry> & PropertiesToBake,const FIntPoint & DefaultTextureSize,FFlattenMaterial & LandscapeFlattenMaterial)
```

AST · строки 45–73

```
51 Ветка препроцессора — #if USE_USD_SDK
52   Перебор — for (FPropertyEntry Property : PropertiesToBake)
54     Объявляет — EFlattenMaterialProperties AnalogueProperty = UsdUtils::MaterialPropertyToFlattenProperty(Property.Property);
55     Если (AnalogueProperty == EFlattenMaterialProperties::NumFlattenMaterialProperties)
57       Переходит к следующей итерации — continue;
60     Объявляет — FIntPoint Size = DefaultTextureSize;
61     Если (Property.bUseCustomSize)
63       Записывает в Size значение Property.CustomSize
65     Если (Property.bUseConstantValue)
67       Записывает в Size значение FIntPoint(0, 0)
70     Вызывает LandscapeFlattenMaterial.SetPropertySize(AnalogueProperty, Size)
```

<a id="sym-405967"></a>

## UUsdConversionBlueprintContext::~UUsdConversionBlueprintContext

Plugins/Importers/USDImporter/Source/USDExporter/Private/USDConversionBlueprintContext.cpp, строка 77 · function

```
UUsdConversionBlueprintContext::~UUsdConversionBlueprintContext()
```

Передаёт управление Cleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает Cleanup()
```

<a id="sym-405968"></a>

## UUsdConversionBlueprintContext::SetStageRootLayer

Plugins/Importers/USDImporter/Source/USDExporter/Private/USDConversionBlueprintContext.cpp, строка 82 · function

```
void UUsdConversionBlueprintContext::SetStageRootLayer(FFilePath StageRootLayerPath)
```

AST · строки 82–90

```
84 Вызывает Cleanup()
86 Объявляет — TArray<UE::FUsdStage> PreviouslyOpenedStages = UnrealUSDWrapper::GetAllStagesFromCache();
88 Записывает в Stage значение UnrealUSDWrapper::OpenStage(*StageRootLayerPath.FilePath, EUsdInitialLoadSet::LoadAll)
89 Записывает в bEraseFromStageCache значение !PreviouslyOpenedStages.Contains(Stage)
```

<a id="sym-405969"></a>

## UUsdConversionBlueprintContext::GetStageRootLayer

Plugins/Importers/USDImporter/Source/USDExporter/Private/USDConversionBlueprintContext.cpp, строка 92 · function

```
FFilePath UUsdConversionBlueprintContext::GetStageRootLayer()
```

AST · строки 92–101

```
94 Если (Stage)
96   Возвращает FFilePath{Stage.GetRootLayer().GetRealPath()}
99 Вызывает USD_LOG_USERERROR(LOCTEXT("NoStage", "There is no stage currently open!"))
100 Возвращает {}
```

<a id="sym-405970"></a>

## UUsdConversionBlueprintContext::SetEditTarget

Plugins/Importers/USDImporter/Source/USDExporter/Private/USDConversionBlueprintContext.cpp, строка 103 · function

```
void UUsdConversionBlueprintContext::SetEditTarget(FFilePath EditTargetLayerPath)
```

AST · строки 103–123

```
105 Если (Stage)
107   Если (UE::FSdfLayer EditTargetLayer = UE::FSdfLayer::FindOrOpen(*EditTargetLayerPath.FilePath))
109     Вызывает Stage.SetEditTarget(EditTargetLayer)
111   Иначе
113     Вызывает USD_LOG_USERERROR(FText::Format( LOCTEXT("FailedToOpenPath", "Failed to find or open USD layer with filepath '{0}'!"), FText::FromString(EditTargetLayerPath.FilePath) ))
119 Иначе
121   Вызывает USD_LOG_USERERROR(LOCTEXT("NoStage", "There is no stage currently open!"))
```

<a id="sym-405971"></a>

## UUsdConversionBlueprintContext::GetEditTarget

Plugins/Importers/USDImporter/Source/USDExporter/Private/USDConversionBlueprintContext.cpp, строка 125 · function

```
FFilePath UUsdConversionBlueprintContext::GetEditTarget()
```

AST · строки 125–134

```
127 Если (Stage)
129   Возвращает FFilePath{Stage.GetEditTarget().GetRealPath()}
132 Вызывает USD_LOG_USERERROR(LOCTEXT("NoStage", "There is no stage currently open!"))
133 Возвращает {}
```

<a id="sym-405972"></a>

## UUsdConversionBlueprintContext::Cleanup

Plugins/Importers/USDImporter/Source/USDExporter/Private/USDConversionBlueprintContext.cpp, строка 136 · function

```
void UUsdConversionBlueprintContext::Cleanup()
```

AST · строки 136–147

```
138 Если (Stage)
140   Если (bEraseFromStageCache)
142     Вызывает UnrealUSDWrapper::EraseStageFromCache(Stage)
145   Записывает в Stage значение UE::FUsdStage()
```

<a id="sym-405973"></a>

## UUsdConversionBlueprintContext::ConvertLightComponent

Plugins/Importers/USDImporter/Source/USDExporter/Private/USDConversionBlueprintContext.cpp, строка 149 · function

```
bool UUsdConversionBlueprintContext::ConvertLightComponent(const ULightComponentBase * Component,const FString & PrimPath,float TimeCode)
```

AST · строки 149–162

```
151 Ветка препроцессора — #if USE_USD_SDK
152   Объявляет — UE::FUsdPrim Prim = UnrealToUsdImpl::GetPrim(Stage, PrimPath);
153   Если (!Prim || !Component)
155     Возвращает false
158   Возвращает UnrealToUsd::ConvertLightComponent(*Component, Prim, TimeCode == FLT_MAX ? UsdUtils::GetDefaultTimeCode() : TimeCode)
159   Ветка препроцессора — #else
160     Возвращает false
```

<a id="sym-405974"></a>

## UUsdConversionBlueprintContext::ConvertDirectionalLightComponent

Plugins/Importers/USDImporter/Source/USDExporter/Private/USDConversionBlueprintContext.cpp, строка 164 · function

```
bool UUsdConversionBlueprintContext::ConvertDirectionalLightComponent(const UDirectionalLightComponent * Component,const FString & PrimPath,float TimeCode)
```

AST · строки 164–181

```
170 Ветка препроцессора — #if USE_USD_SDK
171   Объявляет — UE::FUsdPrim Prim = UnrealToUsdImpl::GetPrim(Stage, PrimPath);
172   Если (!Prim || !Component)
174     Возвращает false
177   Возвращает UnrealToUsd::ConvertDirectionalLightComponent(*Component, Prim, TimeCode == FLT_MAX ? UsdUtils::GetDefaultTimeCode() : TimeCode)
178   Ветка препроцессора — #else
179     Возвращает false
```

<a id="sym-405975"></a>

## UUsdConversionBlueprintContext::ConvertRectLightComponent

Plugins/Importers/USDImporter/Source/USDExporter/Private/USDConversionBlueprintContext.cpp, строка 183 · function

```
bool UUsdConversionBlueprintContext::ConvertRectLightComponent(const URectLightComponent * Component,const FString & PrimPath,float TimeCode)
```

AST · строки 183–196

```
185 Ветка препроцессора — #if USE_USD_SDK
186   Объявляет — UE::FUsdPrim Prim = UnrealToUsdImpl::GetPrim(Stage, PrimPath);
187   Если (!Prim || !Component)
189     Возвращает false
192   Возвращает UnrealToUsd::ConvertRectLightComponent(*Component, Prim, TimeCode == FLT_MAX ? UsdUtils::GetDefaultTimeCode() : TimeCode)
193   Ветка препроцессора — #else
194     Возвращает false
```

<a id="sym-405976"></a>

## UUsdConversionBlueprintContext::ConvertPointLightComponent

Plugins/Importers/USDImporter/Source/USDExporter/Private/USDConversionBlueprintContext.cpp, строка 198 · function

```
bool UUsdConversionBlueprintContext::ConvertPointLightComponent(const UPointLightComponent * Component,const FString & PrimPath,float TimeCode)
```

AST · строки 198–211

```
200 Ветка препроцессора — #if USE_USD_SDK
201   Объявляет — UE::FUsdPrim Prim = UnrealToUsdImpl::GetPrim(Stage, PrimPath);
202   Если (!Prim || !Component)
204     Возвращает false
207   Возвращает UnrealToUsd::ConvertPointLightComponent(*Component, Prim, TimeCode == FLT_MAX ? UsdUtils::GetDefaultTimeCode() : TimeCode)
208   Ветка препроцессора — #else
209     Возвращает false
```

<a id="sym-405977"></a>

## UUsdConversionBlueprintContext::ConvertSkyLightComponent

Plugins/Importers/USDImporter/Source/USDExporter/Private/USDConversionBlueprintContext.cpp, строка 213 · function

```
bool UUsdConversionBlueprintContext::ConvertSkyLightComponent(const USkyLightComponent * Component,const FString & PrimPath,float TimeCode)
```

AST · строки 213–226

```
215 Ветка препроцессора — #if USE_USD_SDK
216   Объявляет — UE::FUsdPrim Prim = UnrealToUsdImpl::GetPrim(Stage, PrimPath);
217   Если (!Prim || !Component)
219     Возвращает false
222   Возвращает UnrealToUsd::ConvertSkyLightComponent(*Component, Prim, TimeCode == FLT_MAX ? UsdUtils::GetDefaultTimeCode() : TimeCode)
223   Ветка препроцессора — #else
224     Возвращает false
```

<a id="sym-405978"></a>

## UUsdConversionBlueprintContext::ConvertSpotLightComponent

Plugins/Importers/USDImporter/Source/USDExporter/Private/USDConversionBlueprintContext.cpp, строка 228 · function

```
bool UUsdConversionBlueprintContext::ConvertSpotLightComponent(const USpotLightComponent * Component,const FString & PrimPath,float TimeCode)
```

AST · строки 228–241

```
230 Ветка препроцессора — #if USE_USD_SDK
231   Объявляет — UE::FUsdPrim Prim = UnrealToUsdImpl::GetPrim(Stage, PrimPath);
232   Если (!Prim || !Component)
234     Возвращает false
237   Возвращает UnrealToUsd::ConvertSpotLightComponent(*Component, Prim, TimeCode == FLT_MAX ? UsdUtils::GetDefaultTimeCode() : TimeCode)
238   Ветка препроцессора — #else
239     Возвращает false
```

<a id="sym-405979"></a>

## UUsdConversionBlueprintContext::ConvertDrawModeComponent

Plugins/Importers/USDImporter/Source/USDExporter/Private/USDConversionBlueprintContext.cpp, строка 243 · function

```
bool UUsdConversionBlueprintContext::ConvertDrawModeComponent(const UUsdDrawModeComponent * Component,const FString & PrimPath,float TimeCode)
```

AST · строки 243–257

```
245 Ветка препроцессора — #if USE_USD_SDK
246   Объявляет — UE::FUsdPrim Prim = UnrealToUsdImpl::GetPrim(Stage, PrimPath);
247   Если (!Prim || !Component)
249     Возвращает false
252   Объявляет — const bool bWriteExtents = true;
253   Возвращает UnrealToUsd::ConvertDrawModeComponent(*Component, Prim, bWriteExtents, TimeCode == FLT_MAX ? UsdUtils::GetDefaultTimeCode() : TimeCode)
254   Ветка препроцессора — #else
255     Возвращает false
```

<a id="sym-405980"></a>

## UUsdConversionBlueprintContext::ConvertAudioComponent

Plugins/Importers/USDImporter/Source/USDExporter/Private/USDConversionBlueprintContext.cpp, строка 259 · function

```
bool UUsdConversionBlueprintContext::ConvertAudioComponent(const UAudioComponent * Component,const FString & PrimPath,float TimeCode,bool bFilePathOnly)
```

AST · строки 259–277

```
266 Ветка препроцессора — #if USE_USD_SDK
267   Объявляет — UE::FUsdPrim Prim = UnrealToUsdImpl::GetPrim(Stage, PrimPath);
268   Если (!Prim || !Component)
270     Возвращает false
273   Возвращает UnrealToUsd::ConvertAudioComponent(*Component, Prim, bFilePathOnly, TimeCode == FLT_MAX ? UsdUtils::GetDefaultTimeCode() : TimeCode)
274   Ветка препроцессора — #else
275     Возвращает false
```

<a id="sym-405981"></a>

## UUsdConversionBlueprintContext::ConvertSceneComponent

Plugins/Importers/USDImporter/Source/USDExporter/Private/USDConversionBlueprintContext.cpp, строка 279 · function

```
bool UUsdConversionBlueprintContext::ConvertSceneComponent(const USceneComponent * Component,const FString & PrimPath)
```

AST · строки 279–292

```
281 Ветка препроцессора — #if USE_USD_SDK
282   Объявляет — UE::FUsdPrim Prim = UnrealToUsdImpl::GetPrim(Stage, PrimPath);
283   Если (!Prim || !Component)
285     Возвращает false
288   Возвращает UnrealToUsd::ConvertSceneComponent(Stage, Component, Prim)
289   Ветка препроцессора — #else
290     Возвращает false
```

<a id="sym-405982"></a>

## UUsdConversionBlueprintContext::ConvertIsmComponent

Plugins/Importers/USDImporter/Source/USDExporter/Private/USDConversionBlueprintContext.cpp, строка 294 · function

```
bool UUsdConversionBlueprintContext::ConvertIsmComponent(const UInstancedStaticMeshComponent * Component,const FString & PrimPath,float TimeCode)
```

AST · строки 294–307

```
296 Ветка препроцессора — #if USE_USD_SDK
297   Объявляет — UE::FUsdPrim Prim = UnrealToUsdImpl::GetPrim(Stage, PrimPath);
298   Если (!Prim || !Component)
300     Возвращает false
303   Возвращает UnrealToUsd::ConvertInstancedStaticMeshComponent(Component, Prim, TimeCode == FLT_MAX ? UsdUtils::GetDefaultTimeCode() : TimeCode)
304   Ветка препроцессора — #else
305     Возвращает false
```

<a id="sym-405983"></a>

## UUsdConversionBlueprintContext::ConvertHismComponent

Plugins/Importers/USDImporter/Source/USDExporter/Private/USDConversionBlueprintContext.cpp, строка 309 · function

```
bool UUsdConversionBlueprintContext::ConvertHismComponent(const UHierarchicalInstancedStaticMeshComponent * Component,const FString & PrimPath,float TimeCode)
```

AST · строки 309–330

```
315 Ветка препроцессора — #if USE_USD_SDK
316   Объявляет — UE::FUsdPrim Prim = UnrealToUsdImpl::GetPrim(Stage, PrimPath);
317   Если (!Prim || !Component)
319     Возвращает false
322   Возвращает UnrealToUsd::ConvertHierarchicalInstancedStaticMeshComponent( Component, Prim, TimeCode == FLT_MAX ? UsdUtils::GetDefaultTimeCode() : TimeCode )
327   Ветка препроцессора — #else
328     Возвращает false
```

<a id="sym-405984"></a>

## UUsdConversionBlueprintContext::ConvertMeshComponent

Plugins/Importers/USDImporter/Source/USDExporter/Private/USDConversionBlueprintContext.cpp, строка 332 · function

```
bool UUsdConversionBlueprintContext::ConvertMeshComponent(const UMeshComponent * Component,const FString & PrimPath)
```

AST · строки 332–345

```
334 Ветка препроцессора — #if USE_USD_SDK
335   Объявляет — UE::FUsdPrim Prim = UnrealToUsdImpl::GetPrim(Stage, PrimPath);
336   Если (!Prim || !Component)
338     Возвращает false
341   Возвращает UnrealToUsd::ConvertMeshComponent(Stage, Component, Prim)
342   Ветка препроцессора — #else
343     Возвращает false
```

<a id="sym-405985"></a>

## UUsdConversionBlueprintContext::ConvertCineCameraComponent

Plugins/Importers/USDImporter/Source/USDExporter/Private/USDConversionBlueprintContext.cpp, строка 347 · function

```
bool UUsdConversionBlueprintContext::ConvertCineCameraComponent(const UCineCameraComponent * Component,const FString & PrimPath,float TimeCode)
```

AST · строки 347–360

```
349 Ветка препроцессора — #if USE_USD_SDK
350   Объявляет — UE::FUsdPrim Prim = UnrealToUsdImpl::GetPrim(Stage, PrimPath);
351   Если (!Prim || !Component)
353     Возвращает false
356   Возвращает UnrealToUsd::ConvertCameraComponent(*Component, Prim, TimeCode == FLT_MAX ? UsdUtils::GetDefaultTimeCode() : TimeCode)
357   Ветка препроцессора — #else
358     Возвращает false
```

<a id="sym-405986"></a>

## UUsdConversionBlueprintContext::ConvertInstancedFoliageActor

Plugins/Importers/USDImporter/Source/USDExporter/Private/USDConversionBlueprintContext.cpp, строка 362 · function

```
bool UUsdConversionBlueprintContext::ConvertInstancedFoliageActor(const AInstancedFoliageActor * Actor,const FString & PrimPath,ULevel * InstancesLevel,float TimeCode)
```

AST · строки 362–380

```
369 Ветка препроцессора — #if USE_USD_SDK
370   Объявляет — UE::FUsdPrim Prim = UnrealToUsdImpl::GetPrim(Stage, PrimPath);
371   Если (!Prim || !Actor)
373     Возвращает false
376   Возвращает UnrealToUsd::ConvertInstancedFoliageActor(*Actor, Prim, TimeCode == FLT_MAX ? UsdUtils::GetDefaultTimeCode() : TimeCode, InstancesLevel)
377   Ветка препроцессора — #else
378     Возвращает false
```

<a id="sym-405987"></a>

## UUsdConversionBlueprintContext::ConvertLandscapeProxyActorMesh

Plugins/Importers/USDImporter/Source/USDExporter/Private/USDConversionBlueprintContext.cpp, строка 382 · function

```
bool UUsdConversionBlueprintContext::ConvertLandscapeProxyActorMesh(const ALandscapeProxy * Actor,const FString & PrimPath,int32 LowestLOD,int32 HighestLOD,float TimeCode)
```

AST · строки 382–452

```
390 Ветка препроцессора — #if USE_USD_SDK
391   Объявляет — UE::FUsdPrim Prim = UnrealToUsdImpl::GetPrim(Stage, PrimPath);
392   Если (!Prim || !Actor)
394     Возвращает false
398   Записывает в LowestLOD значение FMath::Max(LowestLOD, 0)
399   Записывает в HighestLOD значение FMath::Max(HighestLOD, 0)
402   Объявляет — int32 Temp = FMath::Min(LowestLOD, HighestLOD);
403   Записывает в HighestLOD значение FMath::Max(LowestLOD, HighestLOD)
404   Записывает в LowestLOD значение Temp
407   Объявляет — int32 NumLODs = FMath::Max(HighestLOD - LowestLOD + 1, 1);
409   Объявляет — TArray<FMeshDescription> LODMeshDescriptions;
410   Вызывает LODMeshDescriptions.SetNum(NumLODs)
412   Цикл — for (int32 LODIndex = 0; LODIndex < NumLODs; ++LODIndex)
414     Объявляет — FMeshDescription& MeshDescription = LODMeshDescriptions[LODIndex];
416     Объявляет — FStaticMeshAttributes Attributes(MeshDescription);
417     Вызывает Attributes.Register()
419     Объявляет — ALandscapeProxy::FRawMeshExportParams ExportParams;
420     Записывает в ExportParams.ExportLOD значение LODIndex + LowestLOD
421     Если (!Actor->ExportToRawMesh(ExportParams, MeshDescription))
423       Вызывает USD_LOG_USERERROR(FText::Format( LOCTEXT("FailedLODLandscape", "Failed to convert LOD {0} of landscape actor '{1}''s mesh data"), LODIndex, FText::FromString(Actor->GetName()) ))
428       Возвращает false
437   Объявляет — FMatrix ActorToWorldInv = Actor->ActorToWorld().ToInverseMatrixWithScale();
438   Если (!UnrealToUsd::ConvertMeshDescriptions( LODMeshDescriptions, Prim, ActorToWorldInv, TimeCode == FLT_MAX ? UsdUtils::GetDefaultTimeCode() : TimeCode ))
445     Возвращает false
448   Возвращает true
449   Ветка препроцессора — #else
450     Возвращает false
```

<a id="sym-405988"></a>

## UUsdConversionBlueprintContext::ConvertLandscapeProxyActorMaterial

Plugins/Importers/USDImporter/Source/USDExporter/Private/USDConversionBlueprintContext.cpp, строка 454 · function

```
bool UUsdConversionBlueprintContext::ConvertLandscapeProxyActorMaterial(ALandscapeProxy * Actor,const FString & PrimPath,const TArray<FPropertyEntry> & PropertiesToBake,const FIntPoint & DefaultTextureSize,const FDirectoryPath & TexturesDir,float TimeCode)
```

AST · строки 454–524

```
463 Ветка препроцессора — #if USE_USD_SDK
464   Объявляет — UE::FUsdPrim Prim = UnrealToUsdImpl::GetPrim(Stage, PrimPath);
465   Если (!Prim || !Actor)
467     Возвращает false
470   Объявляет — FFlattenMaterial LandscapeFlattenMaterial;
471   Вызывает UnrealToUsdImpl::ConvertPropertyEntriesIntoFlattenMaterial(PropertiesToBake, DefaultTextureSize, LandscapeFlattenMaterial)
475   Объявляет — TSet<FPrimitiveComponentId> PrimitivesToHide;
476   Цикл — for (TObjectIterator<UPrimitiveComponent> It; It; ++It)
478     Объявляет — UPrimitiveComponent* PrimitiveComp = *It;
479     Объявляет — const bool bTargetPrim = (PrimitiveComp->GetOuter() == Actor);
481     Если (!bTargetPrim && PrimitiveComp->IsRegistered() && PrimitiveComp->SceneProxy)
483       Вызывает PrimitivesToHide.Add(PrimitiveComp->SceneProxy->GetPrimitiveComponentId())
486   Вызывает FMaterialUtilities::ExportLandscapeMaterial(Actor, PrimitivesToHide, LandscapeFlattenMaterial)
490   Вызывает UsdUtils::CollapseConstantChannelsToSinglePixel(LandscapeFlattenMaterial)
494   Перебор — for (FPropertyEntry PropertyToBake : PropertiesToBake)
496     Объявляет — EFlattenMaterialProperties AnalogueProperty = UsdUtils::MaterialPropertyToFlattenProperty(PropertyToBake.Property);
497     Если (AnalogueProperty == EFlattenMaterialProperties::NumFlattenMaterialProperties)
499       Переходит к следующей итерации — continue;
502     Объявляет — const TArray<FColor>& Samples = LandscapeFlattenMaterial.GetPropertySamples(AnalogueProperty);
503     Если (Samples.Num() == 0)
505       Вызывает LandscapeFlattenMaterial.SetPropertySize(AnalogueProperty, FIntPoint(0, 0))
509   Объявляет — bool bSuccess = UnrealToUsd::ConvertFlattenMaterial(Actor->GetActorLabel(), LandscapeFlattenMaterial, PropertiesToBake, TexturesDir, Prim);
515   Если (bSuccess)
517     Обновляет bSuccess операцией &= с UsdUtils::MarkMaterialPrimWithWorldSpaceNormals(Prim)
520   Возвращает bSuccess
521   Ветка препроцессора — #else
522     Возвращает false
```

<a id="sym-405989"></a>

## UUsdConversionBlueprintContext::ConvertMaterialOverrides

Plugins/Importers/USDImporter/Source/USDExporter/Private/USDConversionBlueprintContext.cpp, строка 526 · function

```
bool UUsdConversionBlueprintContext::ConvertMaterialOverrides(const UObject * MeshAsset,const TArray<UMaterialInterface * > MaterialOverrides,const FString & PrimPath,int32 LowestLOD,int32 HighestLOD,bool bCheckAssetUserData)
```

AST · строки 526–546

```
535 Ветка препроцессора — #if USE_USD_SDK
536   Объявляет — UE::FUsdPrim Prim = UnrealToUsdImpl::GetPrim(Stage, PrimPath);
537   Если (!Prim || !MeshAsset)
539     Возвращает false
542   Возвращает UnrealToUsd::ConvertMaterialOverrides(MeshAsset, MaterialOverrides, Prim, LowestLOD, HighestLOD, bCheckAssetUserData)
543   Ветка препроцессора — #else
544     Возвращает false
```

<a id="sym-405990"></a>

## UUsdConversionBlueprintContext::ReplaceUnrealMaterialsWithBaked

Plugins/Importers/USDImporter/Source/USDExporter/Private/USDConversionBlueprintContext.cpp, строка 548 · function

```
void UUsdConversionBlueprintContext::ReplaceUnrealMaterialsWithBaked(const FFilePath & LayerToAuthorIn,const TMap<FString,FString> & BakedMaterials,bool bIsAssetLayer,bool bUsePayload,bool bRemoveUnrealMaterials)
```

AST · строки 548–570

```
556 Ветка препроцессора — #if USE_USD_SDK
557   Если (!Stage || LayerToAuthorIn.FilePath.IsEmpty())
559     Завершает вызов без значения
562   Объявляет — UE::FSdfLayer Layer = UE::FSdfLayer::FindOrOpen(*LayerToAuthorIn.FilePath);
563   Если (!Layer)
565     Завершает вызов без значения
568   Вызывает UsdUtils::ReplaceUnrealMaterialsWithBaked(Stage, Layer, BakedMaterials, bIsAssetLayer, bUsePayload)
```

<a id="sym-405991"></a>

## UUsdConversionBlueprintContext::AuthorUnrealMaterialBinding

Plugins/Importers/USDImporter/Source/USDExporter/Private/USDConversionBlueprintContext.cpp, строка 572 · function

```
void UUsdConversionBlueprintContext::AuthorUnrealMaterialBinding(const FString & MeshLikePrimPath,const FString & UnrealMaterialPathName,bool bStrongerThanDescendants)
```

AST · строки 572–592

```
578 Ветка препроцессора — #if USE_USD_SDK
579   Если (!Stage || UnrealMaterialPathName.IsEmpty())
581     Завершает вызов без значения
584   Объявляет — UE::FUsdPrim Prim = Stage.GetPrimAtPath(UE::FSdfPath{*MeshLikePrimPath});
585   Если (!Prim)
587     Завершает вызов без значения
590   Вызывает UsdUtils::AuthorUnrealMaterialBinding(Prim, UnrealMaterialPathName, bStrongerThanDescendants)
```

<a id="sym-405992"></a>

## UUsdConversionBlueprintContext::RemoveUnrealSurfaceOutput

Plugins/Importers/USDImporter/Source/USDExporter/Private/USDConversionBlueprintContext.cpp, строка 594 · function

```
bool UUsdConversionBlueprintContext::RemoveUnrealSurfaceOutput(const FString & PrimPath,const FFilePath & LayerToAuthorIn)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 594–597

```
596 Возвращает false
```

<a id="sym-405993"></a>

## UUsdConversionBlueprintContext::GetUsdStageNumFrames

Plugins/Importers/USDImporter/Source/USDExporter/Private/USDConversionBlueprintContext.cpp, строка 599 · function

```
int32 UUsdConversionBlueprintContext::GetUsdStageNumFrames()
```

AST · строки 599–611

```
601 Ветка препроцессора — #if USE_USD_SDK
602   Если (!Stage)
604     Возвращает 0
607   Возвращает UsdUtils::GetUsdStageNumFrames(Stage)
608   Ветка препроцессора — #else
609     Возвращает 0
```

<a id="sym-405994"></a>

## UUsdConversionBlueprintContext::SetPrimAssetInfo

Plugins/Importers/USDImporter/Source/USDExporter/Private/USDConversionBlueprintContext.cpp, строка 613 · function

```
void UUsdConversionBlueprintContext::SetPrimAssetInfo(const FString & PrimPath,const FUsdUnrealAssetInfo & Info)
```

AST · строки 613–629

```
615 Ветка препроцессора — #if USE_USD_SDK
616   Если (!Stage)
618     Завершает вызов без значения
621   Объявляет — UE::FUsdPrim Prim = UnrealToUsdImpl::GetPrim(Stage, PrimPath);
622   Если (!Prim)
624     Завершает вызов без значения
627   Вызывает UsdUtils::SetPrimAssetInfo(Prim, Info)
```

<a id="sym-405995"></a>

## UUsdConversionBlueprintContext::GetPrimAssetInfo

Plugins/Importers/USDImporter/Source/USDExporter/Private/USDConversionBlueprintContext.cpp, строка 631 · function

```
FUsdUnrealAssetInfo UUsdConversionBlueprintContext::GetPrimAssetInfo(const FString & PrimPath)
```

AST · строки 631–644

```
633 Ветка препроцессора — #if USE_USD_SDK
634   Если (Stage)
636     Если (UE::FUsdPrim Prim = UnrealToUsdImpl::GetPrim(Stage, PrimPath))
638       Возвращает UsdUtils::GetPrimAssetInfo(Prim)
643 Возвращает {}
```

<a id="sym-405996"></a>

## UUsdConversionBlueprintContext::SetPrimMetadata

Plugins/Importers/USDImporter/Source/USDExporter/Private/USDConversionBlueprintContext.cpp, строка 646 · function

```
void UUsdConversionBlueprintContext::SetPrimMetadata(const FString & PrimPath,const FUsdCombinedPrimMetadata & Metadata,const TArray<FString> & BlockedPrefixFilter,bool bInvertFilter)
```

AST · строки 646–662

```
653 Ветка препроцессора — #if USE_USD_SDK
654   Если (Stage)
656     Если (UE::FUsdPrim Prim = UnrealToUsdImpl::GetPrim(Stage, PrimPath))
658       Вызывает UnrealToUsd::ConvertMetadata(Metadata, Prim, BlockedPrefixFilter, bInvertFilter)
```

<a id="sym-405997"></a>

## UUsdConversionBlueprintContext::SetPrimMetadataFromUserData

Plugins/Importers/USDImporter/Source/USDExporter/Private/USDConversionBlueprintContext.cpp, строка 664 · function

```
void UUsdConversionBlueprintContext::SetPrimMetadataFromUserData(const FString & PrimPath,const UUsdAssetUserData * UserData,const TArray<FString> & BlockedPrefixFilter,bool bInvertFilter)
```

AST · строки 664–680

```
671 Ветка препроцессора — #if USE_USD_SDK
672   Если (Stage && UserData)
674     Если (UE::FUsdPrim Prim = UnrealToUsdImpl::GetPrim(Stage, PrimPath))
676       Вызывает UnrealToUsd::ConvertMetadata(UserData, Prim, BlockedPrefixFilter, bInvertFilter)
```

<a id="sym-405998"></a>

## UUsdConversionBlueprintContext::GetPrimMetadata

Plugins/Importers/USDImporter/Source/USDExporter/Private/USDConversionBlueprintContext.cpp, строка 682 · function

```
FUsdCombinedPrimMetadata UUsdConversionBlueprintContext::GetPrimMetadata(const FString & PrimPath,const TArray<FString> & BlockedPrefixFilter,bool bInvertFilter,bool bCollectFromEntireSubtrees)
```

AST · строки 682–709

```
689 Объявляет — FUsdCombinedPrimMetadata Result;
691 Ветка препроцессора — #if USE_USD_SDK
692   Если (Stage)
694     Если (UE::FUsdPrim Prim = UnrealToUsdImpl::GetPrim(Stage, PrimPath))
696       Объявляет — bool bSuccess = UsdToUnreal::ConvertMetadata(Prim, Result, BlockedPrefixFilter, bInvertFilter, bCollectFromEntireSubtrees);
697       Если (!bSuccess)
699         Вызывает USD_LOG_USERWARNING( FText::Format(LOCTEXT("FailedToGetMetadata", "Failed to get metadata from prim '{0}'"), FText::FromString(PrimPath)) )
702         Записывает в Result значение {}
708 Возвращает Result
```

<a id="sym-405999"></a>

## UE::UsdConversionBlueprintLibrary::Private::WaitForAllAsyncAndSteamingTasks

Plugins/Importers/USDImporter/Source/USDExporter/Private/USDConversionBlueprintLibrary.cpp, строка 43 · function

```
void UE::UsdConversionBlueprintLibrary::Private::WaitForAllAsyncAndSteamingTasks(UWorld * World)
```

AST · строки 43–61

```
45 Вызывает FlushAsyncLoading()
47 Если (World)
49   Вызывает World->BlockTillLevelStreamingCompleted()
51   Если (!FPlatformProperties::RequiresCookedData())
53     Вызывает UMaterialInterface::SubmitRemainingJobsForWorld(World)
54     Вызывает FAssetCompilingManager::Get().FinishAllCompilation()
58 Вызывает UTexture::ForceUpdateTextureStreaming()
60 Вызывает IStreamingManager::Get().StreamAllResources(0.0f)
```

<a id="sym-406000"></a>

## UE::UsdConversionBlueprintLibrary::Private::StreamInLevels

Plugins/Importers/USDImporter/Source/USDExporter/Private/USDConversionBlueprintLibrary.cpp, строка 63 · function

```
void UE::UsdConversionBlueprintLibrary::Private::StreamInLevels(ULevel * Level,const TSet<FString> & LevelsToIgnore)
```

AST · строки 63–168

```
65 Объявляет — UWorld* InnerWorld = Level->GetTypedOuter<UWorld>();
66 Если (!InnerWorld || InnerWorld->GetStreamingLevels().Num() == 0)
68   Завершает вызов без значения
74 Объявляет — bool bCreatedContext = false;
75 Объявляет — FWorldContext* Context = GEngine->GetWorldContextFromWorld(InnerWorld);
76 Если (!Context)
78   Объявляет — FWorldContext& NewContext = GEngine->CreateNewWorldContext(EWorldType::EditorPreview);
79   Вызывает NewContext.SetCurrentWorld(InnerWorld)
81   Записывает в bCreatedContext значение true
85 Перебор — for (ULevelStreaming* StreamingLevel : InnerWorld->GetStreamingLevels())
87   Если (StreamingLevel)
102     Объявляет — const FString StreamingLevelWorldAssetPackageName = StreamingLevel->GetWorldAssetPackageName();
103     Объявляет — const FName StreamingLevelWorldAssetPackageFName = StreamingLevel->GetWorldAssetPackageFName();
104     Вызывает ULevel::StreamedLevelsOwningWorld.Add(StreamingLevelWorldAssetPackageFName, InnerWorld)
105     Объявляет — UPackage* Package = LoadPackage(nullptr, *StreamingLevelWorldAssetPackageName, LOAD_None);
106     Вызывает ULevel::StreamedLevelsOwningWorld.Remove(StreamingLevelWorldAssetPackageFName)
108     Объявляет — const FString LevelName = FPaths::GetBaseFilename(StreamingLevel->GetWorldAssetPackageName());
109     Если (LevelsToIgnore.Contains(LevelName))
111       Переходит к следующей итерации — continue;
114     Объявляет — const bool bInShouldBeLoaded = true;
115     Вызывает StreamingLevel->SetShouldBeLoaded(bInShouldBeLoaded)
128     Объявляет — const bool bShouldBeVisible = false;
129     Вызывает StreamingLevel->SetShouldBeVisible(bShouldBeVisible)
130     Вызывает StreamingLevel->SetShouldBeVisibleInEditor(bShouldBeVisible)
136 Вызывает InnerWorld->FlushLevelStreaming(EFlushLevelStreamingType::Full)
143 Перебор — for (ULevelStreaming* StreamingLevel : InnerWorld->GetStreamingLevels())
145   Если (StreamingLevel)
147     Объявляет — const FString LevelName = FPaths::GetBaseFilename(StreamingLevel->GetWorldAssetPackageName());
148     Если (LevelsToIgnore.Contains(LevelName))
150       Переходит к следующей итерации — continue;
153     Объявляет — const bool bInShouldBeVisible = true;
154     Вызывает StreamingLevel->SetShouldBeVisible(bInShouldBeVisible)
155     Вызывает StreamingLevel->SetShouldBeVisibleInEditor(bInShouldBeVisible)
160 Вызывает InnerWorld->FlushLevelStreaming(EFlushLevelStreamingType::Visibility)
162 Вызывает WaitForAllAsyncAndSteamingTasks(InnerWorld)
164 Если (bCreatedContext)
166   Вызывает GEngine->DestroyWorldContext(InnerWorld)
```

