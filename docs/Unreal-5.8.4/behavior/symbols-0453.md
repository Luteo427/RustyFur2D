# Записи 452001–453000

[По модулям](README.md) · [Предыдущий том](symbols-0452.md) · [Следующий том](symbols-0454.md)

<a id="sym-452001"></a>

## FImgMediaEditorModule::SpawnCacheTab

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/ImgMediaEditorModule.cpp, строка 141 · function

```
TSharedRef<SDockTab> FImgMediaEditorModule::SpawnCacheTab(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 141–148

```
143 Возвращает SNew(SDockTab) .TabRole(ETabRole::NomadTab) [ SNew(SImgMediaCache) ]
```

<a id="sym-452002"></a>

## FImgMediaEditorModule::SpawnProcessEXRTab

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/ImgMediaEditorModule.cpp, строка 150 · function

```
TSharedRef<SDockTab> FImgMediaEditorModule::SpawnProcessEXRTab(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 150–168

```
153 Объявляет — TSharedPtr< SImgMediaProcessEXR> ProcessEXR;
154 Объявляет — TSharedRef <SDockTab> Tab = SNew(SDockTab) .TabRole(ETabRole::NomadTab) [ SAssignNew(ProcessEXR, SImgMediaProcessEXR) ];
161 Если (ProcessEXRInputPath.IsEmpty() == false)
163   Вызывает ProcessEXR->SetInputPath(ProcessEXRInputPath)
164   Вызывает ProcessEXRInputPath.Empty()
167 Возвращает Tab
```

<a id="sym-452003"></a>

## FImgMediaEditorModule::ExtendContentMenu

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/ImgMediaEditorModule.cpp, строка 170 · function

```
void FImgMediaEditorModule::ExtendContentMenu()
```

AST · строки 170–217

```
172 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("ContentBrowser.AssetContextMenu.ImgMediaSource");
174 Объявляет — FToolMenuSection& Section = Menu->AddDynamicSection("ImgMediaSource", FNewToolMenuDelegate::CreateLambda([this](UToolMenu* ToolMenu) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(*ToolMenu)) { if (Context->SelectedAssets.Num() != 1) { return; } // Add menu entry. if (UImgMediaSource* ImgMediaSource = Cast<UImgMediaSource>(Context->SelectedAssets[0].GetAsset())) { // Get the full path from media source. // Make sure it ends with / so it opens the directory. FString InputPath = ImgMediaSource->GetFullPath(); if (InputPath.EndsWith(TEXT("/")) == false) { InputPath += TEXT("/"); } const TAttribute<FText> Label = LOCTEXT("ProcessEXR", "Process EXRs"); const TAttribute<FText> ToolTip = LOCTEXT("ProcessEXR_Tooltip", "Open a tab to allow adding tiles and mips to an EXR sequence."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Viewports"); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateLambda([InputPath] (const FToolMenuContext& InContext) { ProcessEXRInputPath = InputPath; OpenProcesEXRTab(); }); const FName SectionName = TEXT("ImgMedia"); FToolMenuSection* Section = ToolMenu->FindSection(SectionName); if (!Section) { Section = &(ToolMenu->AddSection(SectionName, LOCTEXT("ImgMediaSectionLabel", "ImgMedia"))); } Section->AddMenuEntry("ImgMedia_ProcessEXR", Label, ToolTip, Icon, UIAction); } } }), FToolMenuInsert(NAME_None, EToolMenuInsertType::Default));
```

<a id="sym-452004"></a>

## FImgMediaEditorModule::ExtendContentMenu::__anondbdf01290102

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/ImgMediaEditorModule.cpp, строка 175 · function

```
FImgMediaEditorModule::ExtendContentMenu::__anondbdf01290102(UToolMenu* ToolMenu)
```

Лямбда AST · строки 175–216

```
174 Захват лямбды — [this]
176 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(*ToolMenu))
178   Если (Context->SelectedAssets.Num() != 1)
180     Завершает вызов без значения
184   Если (UImgMediaSource* ImgMediaSource = Cast<UImgMediaSource>(Context->SelectedAssets[0].GetAsset()))
188     Объявляет — FString InputPath = ImgMediaSource->GetFullPath();
189     Если (InputPath.EndsWith(TEXT("/")) == false)
191       Обновляет InputPath операцией += с TEXT("/")
194     Объявляет — const TAttribute<FText> Label = LOCTEXT("ProcessEXR", "Process EXRs");
195     Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("ProcessEXR_Tooltip", "Open a tab to allow adding tiles and mips to an EXR sequence.");
196     Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Viewports");
198     Объявляет — const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateLambda([InputPath] (const FToolMenuContext& InContext) { ProcessEXRInputPath = InputPath; OpenProcesEXRTab(); });
206     Объявляет — const FName SectionName = TEXT("ImgMedia");
207     Объявляет — FToolMenuSection* Section = ToolMenu->FindSection(SectionName);
208     Если (!Section)
210       Записывает в Section значение &(ToolMenu->AddSection(SectionName, LOCTEXT("ImgMediaSectionLabel", "ImgMedia")))
213     Вызывает Section->AddMenuEntry("ImgMedia_ProcessEXR", Label, ToolTip, Icon, UIAction)
```

<a id="sym-452005"></a>

## FImgMediaEditorModule::ExtendContentMenu::__anondbdf01290102::__anondbdf01290202

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/ImgMediaEditorModule.cpp, строка 201 · function

```
FImgMediaEditorModule::ExtendContentMenu::__anondbdf01290102::__anondbdf01290202(const FToolMenuContext& InContext)
```

Лямбда AST · строки 201–204

```
199 Захват лямбды — [InputPath]
202 Записывает в ProcessEXRInputPath значение InputPath
203 Вызывает OpenProcesEXRTab()
```

<a id="sym-452006"></a>

## FImgMediaEditorModule::OpenProcesEXRTab

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/ImgMediaEditorModule.cpp, строка 222 · function

```
void FImgMediaEditorModule::OpenProcesEXRTab()
```

AST · строки 222–226

```
224 Объявляет — FTabId TabID(ImgMediaProcessEXRTabName);
225 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(TabID)
```

<a id="sym-452007"></a>

## FImgMediaEditorModule::OnImgMediaPlayerCreated

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/ImgMediaEditorModule.cpp, строка 228 · function

```
void FImgMediaEditorModule::OnImgMediaPlayerCreated(const TSharedPtr<FImgMediaPlayer> & Player)
```

AST · строки 228–250

```
231 Объявляет — bool bIsAdded = false;
232 Перебор — for (TWeakPtr<FImgMediaPlayer>& PlayerPointer : MediaPlayers)
234   Если (PlayerPointer.IsValid() == false)
236     Записывает в PlayerPointer значение Player
237     Записывает в bIsAdded значение true
238     Выходит из ближайшего цикла или switch — break;
243 Если (bIsAdded == false)
245   Вызывает MediaPlayers.Add(Player)
249 Вызывает OnImgMediaEditorPlayersUpdated.Broadcast()
```

<a id="sym-452008"></a>

## IMPLEMENT_MODULE

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/ImgMediaEditorModule.cpp, строка 270 · prototype

```
IMPLEMENT_MODULE(FImgMediaEditorModule,ImgMediaEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-452009"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/ImgMediaEditorModule.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogImgMediaEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Log category for this module.
```

<a id="sym-452010"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/ImgMediaEditorModule.h, строка 15 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnImgMediaEditorPlayersUpdated)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnImgMediaEditorPlayersUpdated). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-452011"></a>

## IImgMediaEditorModule::GetMediaPlayers

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/ImgMediaEditorModule.h, строка 29 · prototype

```
const TArray<TWeakPtr<FImgMediaPlayer>> & IImgMediaEditorModule::GetMediaPlayers()
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-452012"></a>

## UImgMediaProcessEXROptions::UImgMediaProcessEXROptions

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/ImgMediaProcessEXROptions.cpp, строка 7 · function

```
UImgMediaProcessEXROptions::UImgMediaProcessEXROptions(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–16

```
8 Инициализирует — : Super(ObjectInitializer)
10 Вызывает MipLevelTints.Add(FLinearColor::Red)
11 Вызывает MipLevelTints.Add(FLinearColor::Green)
12 Вызывает MipLevelTints.Add(FLinearColor::Blue)
13 Вызывает MipLevelTints.Add(FLinearColor::Yellow)
14 Вызывает MipLevelTints.Add(FLinearColor(0.0f, 1.0f, 1.0f))
15 Вызывает MipLevelTints.Add(FLinearColor(1.0f, 0.0f, 1.0f))
```

<a id="sym-452013"></a>

## SImgMediaBandwidth::Construct

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaBandwidth.cpp, строка 23 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SImgMediaBandwidth::Construct(const FArguments & InArgs)
```

AST · строки 23–57

```
25 Операция — ChildSlot [ SNew(SVerticalBox) // Bandwidth label. + SVerticalBox::Slot() .AutoHeight() .Padding(0, 5, 0, 0) [ SNew(STextBlock) .Text(LOCTEXT("Bandwidth", "Bandwidth")) ] // Container for all players. + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(PlayersContainer, SVerticalBox) ] ]
48 Вызывает RefreshPlayersContainer()
51 Объявляет — IImgMediaEditorModule* ImgMediaEditorModule = FModuleManager::LoadModulePtr<IImgMediaEditorModule>("ImgMediaEditor");
52 Если (ImgMediaEditorModule != nullptr)
54   Вызывает ImgMediaEditorModule->OnImgMediaEditorPlayersUpdated.AddSP(this, &SImgMediaBandwidth::RefreshPlayersContainer)
```

<a id="sym-452014"></a>

## SImgMediaBandwidth::Tick

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaBandwidth.cpp, строка 60 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SImgMediaBandwidth::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 60–106

```
63 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
65 Если (InCurrentTime - LastBandwidthUpdateTime >= BANDWIDTH_REFRESH_RATE)
68   Перебор — for (const FPlayerInfo& PlayerInfo : PlayerInfos)
70     Объявляет — TSharedPtr< FImgMediaPlayer> Player = PlayerInfo.Player.Pin();
71     Если (Player != nullptr)
75       Вызывает PlayerInfo.UrlTextBlock->SetText(FText::Format( LOCTEXT("Url", "URL: {0}"), FText::FromString(Player->GetUrl())))
80       Объявляет — TSharedPtr<FImgMediaLoader, ESPMode::ThreadSafe> Loader = Player->GetLoader();
81       Если (Loader.IsValid())
84         Объявляет — float Bandwidth = Loader->GetCurrentBandwidth() / (1000.0f * 1000.0f);
85         Вызывает PlayerInfo.CurrentBandwidthTextBlock->SetText(FText::Format( LOCTEXT("Current", "Current: {0} MB/s"), FText::AsNumber(Bandwidth)))
90         Записывает в Bandwidth значение Loader->GetEffectiveBandwidth() / (1000.0f * 1000.0f)
91         Вызывает PlayerInfo.EffectiveBandwidthTextBlock->SetText(FText::Format( LOCTEXT("Effective", "Effective: {0} MB/s"), FText::AsNumber(Bandwidth)))
96         Записывает в Bandwidth значение Loader->GetRequiredBandwidth() / (1000.0f * 1000.0f)
97         Вызывает PlayerInfo.RequiredBandwidthTextBlock->SetText(FText::Format( LOCTEXT("Required", "Required: {0} MB/s"), FText::AsNumber(Bandwidth)))
104   Записывает в LastBandwidthUpdateTime значение InCurrentTime
```

<a id="sym-452015"></a>

## SImgMediaBandwidth::RefreshPlayersContainer

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaBandwidth.cpp, строка 108 · function

```
void SImgMediaBandwidth::RefreshPlayersContainer()
```

AST · строки 108–174

```
111 Вызывает PlayersContainer->ClearChildren()
112 Вызывает PlayerInfos.Reset()
114 Объявляет — IImgMediaEditorModule* ImgMediaEditorModule = FModuleManager::LoadModulePtr<IImgMediaEditorModule>("ImgMediaEditor");
115 Если (ImgMediaEditorModule != nullptr)
117   Объявляет — const TArray<TWeakPtr<FImgMediaPlayer>>& MediaPlayers = ImgMediaEditorModule->GetMediaPlayers();
120   Перебор — for (TWeakPtr<FImgMediaPlayer> PlayerWeakPtr : MediaPlayers)
122     Объявляет — TSharedPtr< FImgMediaPlayer> Player = PlayerWeakPtr.Pin();
123     Если (Player != nullptr)
125       Объявляет — FPlayerInfo PlayerInfo;
126       Записывает в PlayerInfo.Player значение Player
127       Операция — PlayersContainer->AddSlot() .AutoHeight() .Padding(0, 5, 0, 0) [ SNew(SVerticalBox) // Add URL. + SVerticalBox::Slot() .AutoHeight() .Padding(0, 5, 0, 0) [ SAssignNew(PlayerInfo.UrlTextBlock, STextBlock) ] // Add bandwidth. + SVerticalBox::Slot() .AutoHeight() .Padding(0, 5, 0, 0) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) [ SAssignNew(PlayerInfo.CurrentBandwidthTextBlock, STextBlock) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ SAssignNew(PlayerInfo.EffectiveBandwidthTextBlock, STextBlock) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ SAssignNew(PlayerInfo.RequiredBandwidthTextBlock, STextBlock) ] ] ]
170       Вызывает PlayerInfos.Add(PlayerInfo)
```

<a id="sym-452016"></a>

## SImgMediaBandwidth::SLATE_BEGIN_ARGS

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaBandwidth.h, строка 19 · function

```
SImgMediaBandwidth::SLATE_BEGIN_ARGS(SImgMediaBandwidth)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-452017"></a>

## SImgMediaBandwidth::SLATE_END_ARGS

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaBandwidth.h, строка 20 · prototype

```
SImgMediaBandwidth::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-452018"></a>

## SImgMediaBandwidth::Tick

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaBandwidth.h, строка 25 · prototype

```
void SImgMediaBandwidth::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Комментарий исходника

```
~ SWidget interface
```

<a id="sym-452019"></a>

## SImgMediaBandwidth::RefreshPlayersContainer

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaBandwidth.h, строка 32 · prototype

```
void SImgMediaBandwidth::RefreshPlayersContainer()
```

[Разбор связанной реализации](symbols-0453.md#sym-452015)

Комментарий исходника

```
Update our list of players and the widgets accordingly.
```

<a id="sym-452020"></a>

## SImgMediaCache::~SImgMediaCache

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaCache.cpp, строка 16 · function

```
SImgMediaCache::~SImgMediaCache()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-452021"></a>

## SImgMediaCache::Construct

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaCache.cpp, строка 21 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SImgMediaCache::Construct(const FArguments & InArgs)
```

AST · строки 21–84

```
23 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0, 20, 0, 0) .AutoHeight() // Global cache label. + SVerticalBox::Slot() .AutoHeight() .Padding(0, 5, 0, 0) [ SNew(STextBlock) .Text(LOCTEXT("GlobalCache", "Global Cache")) ] // Global cache info. + SVerticalBox::Slot() .AutoHeight() [ SNew(SGridPanel) + SGridPanel::Slot(0, 0) .Padding(2.0f) [ SNew(STextBlock) .Text(LOCTEXT("CurrentSize", "Current Size")) ] + SGridPanel::Slot(1, 0) .Padding(2.0f) [ SAssignNew(CurrentSizeTextBlock, STextBlock) .Text(FText::GetEmpty()) ] + SGridPanel::Slot(0, 1) .Padding(2.0f) [ SNew(STextBlock) .Text(LOCTEXT("MaxSize", "Max Size")) ] + SGridPanel::Slot(1, 1) .Padding(2.0f) [ SAssignNew(MaxSizeTextBlock, STextBlock) .Text(FText::GetEmpty()) ] ] // Clear global cache. + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f) .HAlign(HAlign_Left) [ SNew(SButton) .OnClicked(this, &SImgMediaCache::OnClearGlobalCacheClicked) .Text(LOCTEXT("ClearGlobalCache", "Clear Global Cache")) .ToolTipText(LOCTEXT("ClearGlobalCacheButtonToolTip", "Clear the global cache.")) ] ]
```

<a id="sym-452022"></a>

## SImgMediaCache::Tick

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaCache.cpp, строка 87 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SImgMediaCache::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 87–108

```
90 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
93 Объявляет — SIZE_T CurrentSize = 0;
94 Объявляет — SIZE_T MaxSize = 0;
95 Объявляет — FImgMediaGlobalCache* GlobalCache = IImgMediaModule::GetGlobalCache();
96 Если (GlobalCache != nullptr)
98   Записывает в CurrentSize значение GlobalCache->GetCurrentSize()
99   Записывает в MaxSize значение GlobalCache->GetMaxSize()
103 Объявляет — FText NumberText;
104 Записывает в NumberText значение ConvertMemorySizeToText(CurrentSize)
105 Вызывает CurrentSizeTextBlock->SetText(NumberText)
106 Записывает в NumberText значение ConvertMemorySizeToText(MaxSize)
107 Вызывает MaxSizeTextBlock->SetText(NumberText)
```

<a id="sym-452023"></a>

## SImgMediaCache::OnClearGlobalCacheClicked

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaCache.cpp, строка 110 · function

```
FReply SImgMediaCache::OnClearGlobalCacheClicked()
```

AST · строки 110–120

```
113 Объявляет — FImgMediaGlobalCache* GlobalCache = IImgMediaModule::GetGlobalCache();
114 Если (GlobalCache != nullptr)
116   Вызывает GlobalCache->EmptyCache()
119 Возвращает FReply::Handled()
```

<a id="sym-452024"></a>

## SImgMediaCache::ConvertMemorySizeToText

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaCache.cpp, строка 122 · function

```
FText SImgMediaCache::ConvertMemorySizeToText(SIZE_T Size)
```

AST · строки 122–140

```
124 Объявляет — FText NumberText;
126 Если (Size > (100 * 1024 * 1024))
128   Записывает в NumberText значение FText::Format(LOCTEXT("SizeMB", "{0} MB"), (int32)(Size / (1024 * 1024)))
130 Иначе
130   Если (Size > 100 * 1024)
132     Записывает в NumberText значение FText::Format(LOCTEXT("SizeKB", "{0} KB"), (int32)(Size / 1024))
134   Иначе
136     Записывает в NumberText значение FText::Format(LOCTEXT("SizeB", "{0} B"), (int32)Size)
139 Возвращает NumberText
```

<a id="sym-452025"></a>

## SImgMediaCache::SLATE_BEGIN_ARGS

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaCache.h, строка 17 · function

```
SImgMediaCache::SLATE_BEGIN_ARGS(SImgMediaCache)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-452026"></a>

## SImgMediaCache::~SImgMediaCache

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaCache.h, строка 20 · prototype

```
SLATE_END_ARGS () SImgMediaCache::~SImgMediaCache()
```

Реализация для этой записи пока не установлена.

<a id="sym-452027"></a>

## SImgMediaCache::Construct

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaCache.h, строка 22 · prototype

```
void SImgMediaCache::Construct(const FArguments & InArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-452028"></a>

## SImgMediaCache::Tick

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaCache.h, строка 25 · prototype

```
void SImgMediaCache::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Комментарий исходника

```
SWidget interface
```

<a id="sym-452029"></a>

## SImgMediaCache::OnClearGlobalCacheClicked

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaCache.h, строка 30 · prototype

```
FReply SImgMediaCache::OnClearGlobalCacheClicked()
```

[Разбор связанной реализации](symbols-0453.md#sym-452023)

Комментарий исходника

```
Called when we click on the clear global cache button.
```

<a id="sym-452030"></a>

## SImgMediaCache::ConvertMemorySizeToText

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaCache.h, строка 39 · prototype

```
FText SImgMediaCache::ConvertMemorySizeToText(SIZE_T Size)
```

[Разбор связанной реализации](symbols-0453.md#sym-452024)

Комментарий исходника

```
Converts a number to a text with KB, MB, etc dependnig on the size.

@param Size		Size in bytes.

@return Text representing the number.
```

<a id="sym-452031"></a>

## UE::ImgMediaEditor::ProcessEXR::SetNotificationTextSafe

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.cpp, строка 61 · function

```
void UE::ImgMediaEditor::ProcessEXR::SetNotificationTextSafe(const TWeakPtr<SNotificationItem> & InNotificationWeak,const FText & InText)
```

AST · строки 61–70

```
63 Вызывает Async(EAsyncExecution::TaskGraphMainThread, [NotificationWeak = InNotificationWeak, Text = InText]() { if (TSharedPtr<SNotificationItem> Notification = NotificationWeak.Pin()) { Notification->SetText(Text); } })
```

<a id="sym-452032"></a>

## UE::ImgMediaEditor::ProcessEXR::SetNotificationTextSafe::__anon8cb09f830102

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.cpp, строка 64 · function

```
UE::ImgMediaEditor::ProcessEXR::SetNotificationTextSafe::__anon8cb09f830102()
```

Лямбда AST · строки 64–69

```
63 Захват лямбды — [NotificationWeak = InNotificationWeak, Text = InText]
65 Если (TSharedPtr<SNotificationItem> Notification = NotificationWeak.Pin())
67   Вызывает Notification->SetText(Text)
```

<a id="sym-452033"></a>

## UE::ImgMediaEditor::ProcessEXR::SetNotificationTextSafe

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.cpp, строка 77 · function

```
void UE::ImgMediaEditor::ProcessEXR::SetNotificationTextSafe(const TSharedPtr<SNotificationItem> & InNotification,const FText & InText)
```

AST · строки 77–83

```
79 Если (InNotification.IsValid())
81   Вызывает SetNotificationTextSafe(InNotification.ToWeakPtr(), InText)
```

<a id="sym-452034"></a>

## SImgMediaProcessEXR::~SImgMediaProcessEXR

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.cpp, строка 86 · function

```
SImgMediaProcessEXR::~SImgMediaProcessEXR()
```

AST · строки 86–111

```
88 Вызывает CleanUp()
91 Если (NumAsyncTasks.load() > 0)
94   Записывает в bIsCancelling значение true
97   Цикл с условием — while (NumAsyncTasks.load() > 0)
99     Вызывает FPlatformProcess::Sleep(0.2f)
103   Если (ConfirmNotification.IsValid())
105     Вызывает ConfirmNotification->SetEnabled(false)
106     Вызывает ConfirmNotification->SetCompletionState(SNotificationItem::CS_Fail)
107     Вызывает ConfirmNotification->ExpireAndFadeout()
108     Вызывает ConfirmNotification.Reset()
```

<a id="sym-452035"></a>

## SImgMediaProcessEXR::Construct

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.cpp, строка 114 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SImgMediaProcessEXR::Construct(const FArguments & InArgs)
```

AST · строки 114–181

```
117 Объявляет — TSharedPtr<SBox> DetailsViewBox;
119 Операция — ChildSlot [ SNew(SScrollBox) // Add details view. + SScrollBox::Slot() [ SAssignNew(DetailsViewBox, SBox) ] // Add process images button. + SScrollBox::Slot() .Padding(8.0f) .VAlign(VAlign_Bottom) .HAlign(HAlign_Right) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(StartButton, SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("PrimaryButton")) .IsEnabled_Lambda([this] { return (bIsProcessing == false) && (Options.IsValid()) && (Options->OutputPath.Path.IsEmpty() == false); }) .OnClicked(this, &SImgMediaProcessEXR::OnProcessImagesClicked) .ForegroundColor(FSlateColor::UseStyle()) .Text(LOCTEXT("StartProcessImages", "Process Images")) .ToolTipText(LOCTEXT("StartProcesssImagesButtonToolTip", "Start processing images.")) ] + SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(CancelButton, SButton) .OnClicked(this, &SImgMediaProcessEXR::OnCancelClicked) .Text(LOCTEXT("CancelProcessImages", "Cancel")) .ToolTipText(LOCTEXT("CancelProcesssImagesButtonToolTip", "Cancel processing images.")) ] ] ]
163 Записывает в bIsProcessing значение false
164 Записывает в bIsCancelling значение false
165 Вызывает UpdateWidgets()
168 Записывает в Options значение TStrongObjectPtr<UImgMediaProcessEXROptions>(NewObject<UImgMediaProcessEXROptions>(GetTransientPackage(), NAME_None))
171 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
172 Объявляет — FDetailsViewArgs DetailsViewArgs;
173 Записывает в DetailsViewArgs.bAllowSearch значение false
174 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
175 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
176 Вызывает DetailsView->RegisterInstancedCustomPropertyTypeLayout(FName(TEXT("FilePath")), FOnGetPropertyTypeCustomizationInstance::CreateStatic(FImgMediaFilePathCustomization::MakeInstance))
178 Вызывает DetailsView->SetObject(Options.Get())
180 Вызывает DetailsViewBox->SetContent(DetailsView->AsShared())
```

<a id="sym-452036"></a>

## SImgMediaProcessEXR::Construct::__anon8cb09f830202

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.cpp, строка 143 · function

```
SImgMediaProcessEXR::Construct::__anon8cb09f830202
```

Лямбда AST · строки 143–146

```
142 Захват лямбды — [this]
144 Возвращает (bIsProcessing == false) && (Options.IsValid()) && (Options->OutputPath.Path.IsEmpty() == false)
```

<a id="sym-452037"></a>

## SImgMediaProcessEXR::SetInputPath

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.cpp, строка 184 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SImgMediaProcessEXR::SetInputPath(const FString & Path)
```

AST · строки 184–190

```
186 Если (Options.IsValid())
188   Записывает в Options->InputPath.FilePath значение Path
```

<a id="sym-452038"></a>

## SImgMediaProcessEXR::Tick

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.cpp, строка 192 · function

```
void SImgMediaProcessEXR::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 192–200

```
194 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
196 Если (bUsePlayer)
198   Вызывает HandleProcessing()
```

<a id="sym-452039"></a>

## SImgMediaProcessEXR::UpdateWidgets

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.cpp, строка 202 · function

```
void SImgMediaProcessEXR::UpdateWidgets()
```

AST · строки 202–205

```
204 Вызывает CancelButton->SetEnabled(bIsProcessing && (!bIsCancelling))
```

<a id="sym-452040"></a>

## SImgMediaProcessEXR::OnProcessImagesClicked

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.cpp, строка 207 · function

```
FReply SImgMediaProcessEXR::OnProcessImagesClicked()
```

AST · строки 207–306

```
209 Если (bIsProcessing == false)
212   Записывает в bIsProcessing значение true
213   Записывает в bUsePlayer значение Options->bUsePlayer
214   Вызывает UpdateWidgets()
217   Объявляет — FNotificationInfo Info(FText::GetEmpty());
218   Записывает в Info.bFireAndForget значение false
220   Записывает в ConfirmNotification значение FSlateNotificationManager::Get().AddNotification(Info)
223   Если (bUsePlayer)
225     Вызывает GetGlobalImageParameters()
228     Записывает в MediaPlayer значение NewObject<UMediaPlayer>(GetTransientPackage(), "MediaPlayer", RF_Transient)
229     Вызывает MediaPlayer->SetLooping(true)
230     Записывает в MediaPlayer->PlayOnOpen значение true
231     Вызывает MediaPlayer->AddToRoot()
232     Записывает в MediaEventHandle значение MediaPlayer->OnMediaEvent().AddRaw(this, &SImgMediaProcessEXR::HandleMediaPlayerEvent)
235     Записывает в MediaTexture значение NewObject<UMediaTexture>(GetTransientPackage(), "MediaTexture", RF_Transient)
236     Вызывает MediaTexture->SetMediaPlayer(MediaPlayer)
237     Вызывает MediaTexture->UpdateResource()
238     Вызывает MediaTexture->AddToRoot()
241     Записывает в MediaSource значение UMediaSource::SpawnMediaSourceForString(Options->InputPath.FilePath, GetTransientPackage())
242     Если (MediaSource == nullptr)
244       Вызывает CancelWithError(FText::Format( LOCTEXT("FailedToSpawnMediaSource", "Failed to create a media source for \"{0}\". Verify that the path is valid and the file format is supported by an installed media player."), FText::FromString(Options->InputPath.FilePath)))
247       Возвращает FReply::Handled()
249     Вызывает MediaSource->AddToRoot()
252     Записывает в CurrentFrameIndex значение 0
253     Записывает в CurrentTime значение FTimespan::FromSeconds(0.0f)
254     Записывает в LastProgressTimeSeconds значение FPlatformTime::Seconds()
255     Вызывает MediaPlayer->SetBlockOnTimeRange(TRange<FTimespan>(CurrentTime, CurrentTime + FTimespan::FromSeconds(1.0f / 100000.0f)))
257     Вызывает MediaPlayer->OpenSource(MediaSource)
259   Иначе
261     Объявляет — TWeakPtr<SImgMediaProcessEXR> WeakSelf = TSharedRef<SImgMediaProcessEXR>(AsShared(), this).ToWeakPtr();
264     Вызывает Async(EAsyncExecution::Thread, [WeakSelf]() { // Self is only pinned temporarily for thread safety, then released to allow the job to be cancelled (by calling destructor) // if the panel is closed. For the remainer of the scope, we protect the validity of the Self pointer with NumAsyncTasks // counter instead (see destructor). SImgMediaProcessEXR* SelfPtr; { const TSharedPtr<SImgMediaProcessEXR> Self = WeakSelf.Pin(); if (!Self) { return; } ++Self->NumAsyncTasks; // This will protect from destruction while async task is going. SelfPtr = Self.Get(); // Keep raw pointer for the remainer of the scope. } SelfPtr->ProcessAllImages(); --SelfPtr->NumAsyncTasks; // Close notification. Must be run on the main thread. Async(EAsyncExecution::TaskGraphMainThread, [WeakSelf]() { if (TSharedPtr<SImgMediaProcessEXR> Self = WeakSelf.Pin()) { if (Self->ConfirmNotification.IsValid()) { Self->ConfirmNotification->SetEnabled(false); Self->ConfirmNotification->SetCompletionState((Self->bIsCancelling) ? SNotificationItem::CS_Fail : SNotificationItem::CS_Success); Self->ConfirmNotification->ExpireAndFadeout(); } // Done with processing. Self->bIsProcessing = false; Self->bIsCancelling = false; Self->UpdateWidgets(); } }); })
305 Возвращает FReply::Handled()
```

<a id="sym-452041"></a>

## SImgMediaProcessEXR::OnProcessImagesClicked::__anon8cb09f830302

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.cpp, строка 265 · function

```
SImgMediaProcessEXR::OnProcessImagesClicked::__anon8cb09f830302()
```

Лямбда AST · строки 265–301

```
264 Захват лямбды — [WeakSelf]
269 Объявляет — SImgMediaProcessEXR* SelfPtr;
271 Объявляет — const TSharedPtr<SImgMediaProcessEXR> Self = WeakSelf.Pin();
272 Если (!Self)
274   Завершает вызов без значения
276 Операция — ++Self->NumAsyncTasks
277 Записывает в SelfPtr значение Self.Get()
280 Вызывает SelfPtr->ProcessAllImages()
281 Операция — --SelfPtr->NumAsyncTasks
284 Вызывает Async(EAsyncExecution::TaskGraphMainThread, [WeakSelf]() { if (TSharedPtr<SImgMediaProcessEXR> Self = WeakSelf.Pin()) { if (Self->ConfirmNotification.IsValid()) { Self->ConfirmNotification->SetEnabled(false); Self->ConfirmNotification->SetCompletionState((Self->bIsCancelling) ? SNotificationItem::CS_Fail : SNotificationItem::CS_Success); Self->ConfirmNotification->ExpireAndFadeout(); } // Done with processing. Self->bIsProcessing = false; Self->bIsCancelling = false; Self->UpdateWidgets(); } })
```

<a id="sym-452042"></a>

## SImgMediaProcessEXR::OnProcessImagesClicked::__anon8cb09f830302::__anon8cb09f830402

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.cpp, строка 285 · function

```
SImgMediaProcessEXR::OnProcessImagesClicked::__anon8cb09f830302::__anon8cb09f830402()
```

Лямбда AST · строки 285–300

```
284 Захват лямбды — [WeakSelf]
286 Если (TSharedPtr<SImgMediaProcessEXR> Self = WeakSelf.Pin())
288   Если (Self->ConfirmNotification.IsValid())
290     Вызывает Self->ConfirmNotification->SetEnabled(false)
291     Вызывает Self->ConfirmNotification->SetCompletionState((Self->bIsCancelling) ? SNotificationItem::CS_Fail : SNotificationItem::CS_Success)
292     Вызывает Self->ConfirmNotification->ExpireAndFadeout()
296   Записывает в Self->bIsProcessing значение false
297   Записывает в Self->bIsCancelling значение false
298   Вызывает Self->UpdateWidgets()
```

<a id="sym-452043"></a>

## SImgMediaProcessEXR::OnCancelClicked

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.cpp, строка 308 · function

```
FReply SImgMediaProcessEXR::OnCancelClicked()
```

AST · строки 308–317

```
310 Если (bIsProcessing)
312   Записывает в bIsCancelling значение true
313   Вызывает UpdateWidgets()
316 Возвращает FReply::Handled()
```

<a id="sym-452044"></a>

## SImgMediaProcessEXR::ProcessAllImages

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.cpp, строка 319 · function

```
void SImgMediaProcessEXR::ProcessAllImages()
```

AST с фрагментами · строки 319–455

```
321 Объявляет — using namespace UE::ImgMediaEditor::ProcessEXR;
322 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SImgMediaProcessEXR::ProcessAllImages)
324 Объявляет — int32 InTileWidth = Options->bEnableTiling ? Options->TileSizeX : 0;
325 Объявляет — int32 InTileHeight = Options->bEnableTiling ? Options->TileSizeY : 0;
326 Объявляет — int32 TileBorder = 0;
327 Объявляет — bool bEnableMips = Options->bEnableMipMapping;
330 Объявляет — FString OutPath = Options->OutputPath.Path;
331 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
332 Если (!FPaths::DirectoryExists(OutPath))
334   Если (!PlatformFile.CreateDirectoryTree(*OutPath))
336     Вызывает CancelWithError(FText::Format(LOCTEXT("FailedToCreateOutputTree", "Failed to create output directory \"{0}\""), FText::FromString(OutPath)))
337     Завершает вызов без значения
342 Объявляет — const FString InputPath = FPaths::GetPath(Options->InputPath.FilePath);
343 Если (InputPath.IsEmpty())
345   Вызывает CancelWithError(FText::Format(LOCTEXT("InvalidInputPath", "Specified input path \"{0}\" is invalid."), FText::FromString(Options->InputPath.FilePath)))
346   Завершает вызов без значения
349 Объявляет — const FString SequencePath = FPaths::ConvertRelativePathToFull(InputPath);
350 Если (!FPaths::DirectoryExists(SequencePath))
352   Вызывает CancelWithError(FText::Format(LOCTEXT("InvalidSequencePath", "Specified input directory directory \"{0}\" does not exist."), FText::FromString(SequencePath)))
353   Завершает вызов без значения
356 Объявляет — TArray<FString> FoundFiles;
357 Вызывает IFileManager::Get().FindFiles(FoundFiles, *SequencePath, TEXT("*"))
358 Вызывает FoundFiles.RemoveAll([](const FString& FileName) { return FileName.StartsWith(TEXT(".")); })
359 Вызывает FoundFiles.Sort()
360 Вызывает UE_LOGF(LogImgMediaEditor, Warning, "Found %i image files in %ls to import.", FoundFiles.Num(), *SequencePath)
361 Если (FoundFiles.Num() == 0)
363   Вызывает CancelWithError(LOCTEXT("NoFilesToImport", "No files to import."))
364   Завершает вызов без значения
368 Объявляет — FString Ext = FPaths::GetExtension(FoundFiles[0]);
369 Объявляет — EImageFormat ImageFormat = ImageWrapperHelper::GetImageFormat(Ext);
371 Если (ImageFormat == EImageFormat::Invalid)
373   Вызывает CancelWithError(FText::Format(LOCTEXT("InvalidFileFormat", "Invalid file format \"{0}\""), FText::FromString(Ext)))
374   Завершает вызов без значения
378 Объявляет — int32 NumThreads = Options->NumThreads;
379 Если (NumThreads <= 0)
381   Записывает в NumThreads значение 8
385 Объявляет — int FileIndex = 0;
386 Объявляет — int TotalNum = FoundFiles.Num();
387 Объявляет — std::atomic<int32> NumActive = 0;
389 Перебор — for (const FString& FileName : FoundFiles)
392   Цикл с условием — while (NumActive >= NumThreads)
394     Вызывает FPlatformProcess::Sleep(0.1f)
396   Операция — ++NumActive
399   Вызывает SetNotificationTextSafe(ConfirmNotification, FText::Format(LOCTEXT("ImgMediaCompleted", "ImgMedia Completed {0}/{1}"), FText::AsNumber(FileIndex+1), FText::AsNumber(TotalNum)))
402   Вызывает Async(EAsyncExecution::Thread, [this, SequencePath, FileName, OutPath, Ext, &NumActive, InTileWidth, InTileHeight, TileBorder, bEnableMips]() mutable { FString FullFileName = FPaths::Combine(SequencePath, FileName); FImage Image; // Load image into buffer. { TRACE_CPUPROFILER_EVENT_SCOPE(SImgMediaProcessEXR::ProcessImageCustom:LoadImage); if (!FImageUtils::LoadImage(*FullFileName, Image)) { UE_LOGF(LogImgMediaEditor, Error, "Failed to load %ls", *FullFileName); --NumActive; return; } } // Convert to linear float16 if not already. { TRACE_CPUPROFILER_EVENT_SCOPE(SImgMediaProcessEXR::ProcessImageCustom:ChangeFormat); Image.ChangeFormat(ERawImageFormat::RGBA16F, EGammaSpace::Linear); } FImageParameters ImageParameters; GetImageParameters(Ext, FullFileName, ImageParameters); FString Name = FPaths::Combine(OutPath, FileName); if (Ext != TEXT("exr")) { Name = FPaths::ChangeExtension(Name, TEXT("exr")); } ProcessImageCustom(Image, InTileWidth, InTileHeight, TileBorder, bEnableMips, ImageParameters, Name); --NumActive; })
441   Операция — ++FileIndex
444   Если (bIsCancelling)
446     Выходит из ближайшего цикла или switch — break;
451 Цикл с условием — while (NumActive > 0)
453   Вызывает FPlatformProcess::Sleep(0.2f)
```

<a id="sym-452045"></a>

## SImgMediaProcessEXR::ProcessAllImages::__anon8cb09f830502

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.cpp, строка 358 · function

```
SImgMediaProcessEXR::ProcessAllImages::__anon8cb09f830502(const FString& FileName)
```

Лямбда AST · строки 358–358

```
358 Захват лямбды — []
358 Возвращает FileName.StartsWith(TEXT("."))
```

<a id="sym-452046"></a>

## SImgMediaProcessEXR::ProcessAllImages::__anon8cb09f830602

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.cpp, строка 405 · function

```
SImgMediaProcessEXR::ProcessAllImages::__anon8cb09f830602()
```

Лямбда AST с фрагментами · строки 405–439

```
402 Захват лямбды — [this, SequencePath, FileName, OutPath, Ext, &NumActive, InTileWidth, InTileHeight, TileBorder, bEnableMips]
406 Объявляет — FString FullFileName = FPaths::Combine(SequencePath, FileName);
407 Объявляет — FImage Image;
411 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SImgMediaProcessEXR::ProcessImageCustom:LoadImage)
412 Если (!FImageUtils::LoadImage(*FullFileName, Image))
414   Вызывает UE_LOGF(LogImgMediaEditor, Error, "Failed to load %ls", *FullFileName)
415   Операция — --NumActive
416   Завершает вызов без значения
422 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SImgMediaProcessEXR::ProcessImageCustom:ChangeFormat)
423 Вызывает Image.ChangeFormat(ERawImageFormat::RGBA16F, EGammaSpace::Linear)
426 Объявляет — FImageParameters ImageParameters;
427 Вызывает GetImageParameters(Ext, FullFileName, ImageParameters)
429 Объявляет — FString Name = FPaths::Combine(OutPath, FileName);
430 Если (Ext != TEXT("exr"))
432   Записывает в Name значение FPaths::ChangeExtension(Name, TEXT("exr"))
435 Вызывает ProcessImageCustom(Image, InTileWidth, InTileHeight, TileBorder, bEnableMips, ImageParameters, Name)
438 Операция — --NumActive
```

<a id="sym-452047"></a>

## SImgMediaProcessEXR::GetImageParameters

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.cpp, строка 457 · function

```
void SImgMediaProcessEXR::GetImageParameters(const FString & Ext,const FString & File,FImageParameters & ImageParameters)
```

AST · строки 457–474

```
460 Записывает в ImageParameters.bHasAlphaChannel значение true
461 Записывает в ImageParameters.bIsDataWindowValid значение false
462 Записывает в ImageParameters.bIsDisplayWindowValid значение false
465 Если (Ext == TEXT("exr"))
467   Объявляет — FRgbaInputFile InputFile(File);
468   Записывает в ImageParameters.DataWindow значение InputFile.GetDataWindowRect()
469   Записывает в ImageParameters.DisplayWindow значение InputFile.GetDisplayWindow()
470   Записывает в ImageParameters.bHasAlphaChannel значение InputFile.GetNumChannels() == 4
471   Записывает в ImageParameters.bIsDataWindowValid значение true
472   Записывает в ImageParameters.bIsDisplayWindowValid значение true
```

<a id="sym-452048"></a>

## SImgMediaProcessEXR::GetGlobalImageParameters

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.cpp, строка 476 · function

```
void SImgMediaProcessEXR::GetGlobalImageParameters()
```

AST · строки 476–492

```
478 Объявляет — FString SequencePath = FPaths::ConvertRelativePathToFull(FPaths::GetPath(Options->InputPath.FilePath));
480 Объявляет — TArray<FString> FoundFiles;
481 Вызывает IFileManager::Get().FindFiles(FoundFiles, *SequencePath, TEXT("*"))
482 Вызывает FoundFiles.RemoveAll([](const FString& FileName) { return FileName.StartsWith(TEXT(".")); })
484 Если (FoundFiles.Num() > 0)
486   Объявляет — FString Ext = FPaths::GetExtension(FoundFiles[0]);
487   Объявляет — FString FullFileName = FPaths::Combine(SequencePath, FoundFiles[0]);
489   Вызывает GetImageParameters(Ext, FullFileName, GlobalImageParameters)
490   Записывает в GlobalImageParameters.bHasAlphaChannel значение false
```

<a id="sym-452049"></a>

## SImgMediaProcessEXR::GetGlobalImageParameters::__anon8cb09f830702

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.cpp, строка 482 · function

```
SImgMediaProcessEXR::GetGlobalImageParameters::__anon8cb09f830702(const FString& FileName)
```

Лямбда AST · строки 482–482

```
482 Захват лямбды — []
482 Возвращает FileName.StartsWith(TEXT("."))
```

<a id="sym-452050"></a>

## SImgMediaProcessEXR::ProcessImageCustom

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.cpp, строка 494 · function

```
void SImgMediaProcessEXR::ProcessImageCustom(const FImage & InImage,int32 InTileWidth,int32 InTileHeight,int32 InTileBorder,bool bInEnableMips,const FImageParameters & ImageParameters,const FString & InName)
```

AST · строки 494–511

```
498 Ветка препроцессора — #if IMGMEDIAEDITOR_EXR_SUPPORTED_PLATFORM
499   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SImgMediaProcessEXR::ProcessImageCustom)
501   Объявляет — int32 Width = InImage.GetWidth();
502   Объявляет — int32 Height = InImage.GetHeight();
503   Объявляет — TArray64<uint8> RawData = InImage.RawData;
505   Вызывает ProcessImageCustomRawData(RawData, Width, Height, InTileWidth, InTileHeight, InTileBorder, bInEnableMips, ImageParameters, InName)
508   Ветка препроцессора — #else // IMGMEDIAEDITOR_EXR_SUPPORTED_PLATFORM
509     Вызывает UE_LOGF(LogImgMediaEditor, Error, "EXR not supported on this platform.")
```

<a id="sym-452051"></a>

## SImgMediaProcessEXR::ProcessImageCustomRawData

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.cpp, строка 513 · function

```
void SImgMediaProcessEXR::ProcessImageCustomRawData(TArray64<uint8> & RawData,int32 Width,int32 Height,int32 InTileWidth,int32 InTileHeight,int32 InTileBorder,bool bInEnableMips,const FImageParameters & ImageParameters,const FString & InName)
```

AST с фрагментами · строки 513–711

```
518 Ветка препроцессора — #if IMGMEDIAEDITOR_EXR_SUPPORTED_PLATFORM
519   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SImgMediaProcessEXR::ProcessImageCustomRawData)
520   Объявляет — int32 DestWidth = Width;
521   Объявляет — int32 DestHeight = Height;
522   Объявляет — int32 NumTilesX = InTileWidth > 0 ? (Width + InTileWidth - 1) / InTileWidth : 1;
523   Объявляет — int32 NumTilesY = InTileHeight > 0 ? (Height + InTileHeight - 1) / InTileHeight : 1;
524   Объявляет — int32 TileWidth = InTileWidth;
525   Объявляет — int32 TileHeight = InTileHeight;
526   Объявляет — int32 BytesPerPixel = RawData.Num() / (Width * Height);
527   Объявляет — int32 BytesPerPixelPerChannel = 16 / 8;
528   Объявляет — int32 NumChannels = BytesPerPixel / BytesPerPixelPerChannel;
529   Объявляет — int32 DestNumChannels = NumChannels;
532   Если ((DestNumChannels == 4) && ((ImageParameters.bHasAlphaChannel == false) || Options->bRemoveAlphaChannel))
535     Вызывает RemoveAlphaChannel(RawData)
536     Записывает в NumChannels значение 3
537     Записывает в DestNumChannels значение 3
538     Записывает в BytesPerPixel значение BytesPerPixelPerChannel * NumChannels
541   Объявляет — TArray64<uint8> TileBuffer;
542   Объявляет — TArray64<uint8> TintBuffer;
543   Объявляет — bool bIsTiled = (NumTilesX > 1) || (NumTilesY > 1);
544   Если (bIsTiled)
547     Записывает в DestWidth значение Width + InTileBorder * 2 * NumTilesX
548     Записывает в DestHeight значение Height + InTileBorder * 2 * NumTilesY
551   Объявляет — uint8* RawDataPtr = RawData.GetData();
554   Объявляет — const FString RChannelName = FString(TEXT("R"));
555   Объявляет — const FString GChannelName = FString(TEXT("G"));
556   Объявляет — const FString BChannelName = FString(TEXT("B"));
557   Объявляет — const FString AChannelName = FString(TEXT("A"));
559   Объявляет — FIntPoint Stride(2, 0);
560   Объявляет — FIntRect DataWindow = ImageParameters.bIsDataWindowValid ? ImageParameters.DataWindow : FIntRect(0, 0, DestWidth - 1, DestHeight - 1);
562   Объявляет — FIntRect DisplayWindow = ImageParameters.bIsDisplayWindowValid ? ImageParameters.DisplayWindow : FIntRect(0, 0, DestWidth - 1, DestHeight - 1);
566   Объявляет — FTiledOutputFile OutFile(DisplayWindow.Min, DisplayWindow.Max, DataWindow.Min, DataWindow.Max, bIsTiled);
570   Если (DestNumChannels == 4)
572     Вызывает OutFile.AddChannel(AChannelName)
574   Если (DestNumChannels >= 3)
576     Вызывает OutFile.AddChannel(BChannelName)
577     Вызывает OutFile.AddChannel(GChannelName)
578     Вызывает OutFile.AddChannel(RChannelName)
581   Вызывает OutFile.CreateOutputFile(InName, TileWidth, TileHeight, bInEnableMips, 1)
583   Если (DestNumChannels == 4)
585     Вызывает OutFile.AddFrameBufferChannel(AChannelName, nullptr, Stride)
587   Если (DestNumChannels >= 3)
589     Вызывает OutFile.AddFrameBufferChannel(BChannelName, nullptr, Stride)
590     Вызывает OutFile.AddFrameBufferChannel(GChannelName, nullptr, Stride)
591     Вызывает OutFile.AddFrameBufferChannel(RChannelName, nullptr, Stride)
595   Объявляет — TArray64<uint8> RawData2;
596   Объявляет — uint8* MipBuffer[2];
597   Записывает в MipBuffer[0] значение RawDataPtr
598   Записывает в MipBuffer[1] значение nullptr
599   Объявляет — int32 CurrentMipBufferIndex = 0;
602   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SImgMediaProcessEXR::ProcessImageCustom:CreateMips)
603   Объявляет — int32 NumMips = OutFile.GetNumberOfMipLevels();
604   Объявляет — int32 MipSourceWidth = Width;
605   Объявляет — int32 MipSourceHeight = Height;
606   Объявляет — int32 LastMipWidth = 0;
607   Объявляет — int32 LastMipHeight = 0;
608   Цикл — for (int32 MipLevel = 0; MipLevel < NumMips; MipLevel++)
610     Объявляет — int32 MipWidth = OutFile.GetMipWidth(MipLevel);
611     Объявляет — int32 MipHeight = OutFile.GetMipHeight(MipLevel);
612     Объявляет — uint8* CurrentBuffer = MipBuffer[CurrentMipBufferIndex];
613     Объявляет — uint8* LastBuffer = MipBuffer[CurrentMipBufferIndex ^ 1];
616     Если (CurrentBuffer == nullptr)
618       Вызывает RawData2.AddUninitialized(MipWidth* MipHeight* BytesPerPixel)
619       Записывает в MipBuffer[CurrentMipBufferIndex] значение RawData2.GetData()
620       Записывает в CurrentBuffer значение MipBuffer[CurrentMipBufferIndex]
624     Если (MipLevel != 0)
626       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SImgMediaProcessEXR::ProcessImageCustom:GenerateMipData)
627       Объявляет — int32 SourceStrideX = NumChannels;
628       Объявляет — int32 SourceStrideY = LastMipWidth * NumChannels;
629       Цикл — for (int32 PixelY = 0; PixelY < MipHeight; ++PixelY)
631         Цикл — for (int32 PixelX = 0; PixelX < MipWidth; ++PixelX)
633           Объявляет — int32 PixelOffset = (PixelX + PixelY * MipWidth) * NumChannels;
634           Цикл — for (int32 Channel = 0; Channel < NumChannels; ++Channel)
637             Объявляет — int32 SourceWidth = LastMipWidth;
638             Объявляет — int32 SourcePixelOffset = (PixelX + PixelY * SourceWidth) * NumChannels * 2 + Channel;
640             Объявляет — FFloat16 SourcePixels[4];
641             Записывает в SourcePixels[0] значение ((FFloat16*)LastBuffer)[SourcePixelOffset]
643             Записывает в SourcePixels[1] значение ((FFloat16*)LastBuffer)[SourcePixelOffset + SourceStrideX]
645             Записывает в SourcePixels[2] значение ((FFloat16*)LastBuffer)[SourcePixelOffset + SourceStrideY]
647             Записывает в SourcePixels[3] значение ((FFloat16*)LastBuffer)[SourcePixelOffset + SourceStrideX + SourceStrideY]
650             Записывает в ((FFloat16*)CurrentBuffer)[PixelOffset + Channel] значение (SourcePixels[0] + SourcePixels[1] + SourcePixels[2] + SourcePixels[3]) * 0.25f
658     Если (Options->bEnableMipLevelTint)
660       Вызывает TintData(CurrentBuffer, TintBuffer, MipLevel, MipWidth, MipHeight, NumChannels)
663       Записывает в CurrentBuffer значение TintBuffer.GetData()
667     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SImgMediaProcessEXR::ProcessImageCustom:WriteEXR)
670     Записывает в Stride.X значение BytesPerPixel
671     Записывает в Stride.Y значение MipWidth * BytesPerPixel
672     Объявляет — int64 BufferOffset = -ImageParameters.DataWindow.Min.X * BytesPerPixel - ImageParameters.DataWindow.Min.Y * BytesPerPixel * MipWidth;
674     Объявляет — int64 SingleBufferOffset = BytesPerPixelPerChannel;
677     Вызывает OutFile.UpdateFrameBufferChannel(RChannelName, CurrentBuffer + BufferOffset, Stride)
678     Обновляет BufferOffset операцией += с SingleBufferOffset
679     Вызывает OutFile.UpdateFrameBufferChannel(GChannelName, CurrentBuffer + BufferOffset, Stride)
680     Обновляет BufferOffset операцией += с SingleBufferOffset
681     Вызывает OutFile.UpdateFrameBufferChannel(BChannelName, CurrentBuffer + BufferOffset, Stride)
682     Обновляет BufferOffset операцией += с SingleBufferOffset
684     Если (DestNumChannels == 4)
686       Вызывает OutFile.UpdateFrameBufferChannel(AChannelName, CurrentBuffer + BufferOffset, Stride)
690     Вызывает OutFile.SetFrameBuffer()
693     Объявляет — int32 X2 = OutFile.GetNumXTiles(MipLevel) - 1;
694     Записывает в X2 значение FMath::Max(0, X2)
695     Объявляет — int32 Y2 = OutFile.GetNumYTiles(MipLevel) - 1;
696     Записывает в Y2 значение FMath::Max(0, Y2)
697     Вызывает OutFile.WriteTiles(0, X2, 0, Y2, MipLevel)
701     Обновляет CurrentMipBufferIndex операцией ^= с 1
702     Обновляет MipSourceHeight операцией /= с 2
703     Обновляет MipSourceWidth операцией /= с 2
704     Записывает в LastMipWidth значение MipWidth
705     Записывает в LastMipHeight значение MipHeight
708   Ветка препроцессора — #else // IMGMEDIAEDITOR_EXR_SUPPORTED_PLATFORM
709     Вызывает UE_LOGF(LogImgMediaEditor, Error, "EXR not supported on this platform.")
```

<a id="sym-452052"></a>

## SImgMediaProcessEXR::RemoveAlphaChannel

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.cpp, строка 713 · function

```
void SImgMediaProcessEXR::RemoveAlphaChannel(TArray64<uint8> & Buffer)
```

AST · строки 713–736

```
715 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SImgMediaProcessEXR::RemoveAlphaChannel)
717 Объявляет — int32 BytesPerPixelPerChannel = 2;
718 Объявляет — int64 BufferSize = Buffer.Num() / BytesPerPixelPerChannel;
719 Объявляет — uint16* BufferPtr = (uint16*)(Buffer.GetData());
722 Объявляет — int64 OutIndex = 0;
723 Цикл — for (int64 Index = 0; Index < BufferSize; ++Index)
726   Если ((Index & 0x3) != 3)
729     Записывает в BufferPtr[OutIndex] значение BufferPtr[Index]
730     Операция — OutIndex++
735 Вызывает Buffer.SetNum((BufferSize * 3) / 4, EAllowShrinking::No)
```

<a id="sym-452053"></a>

## SImgMediaProcessEXR::TintData

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.cpp, строка 738 · function

```
void SImgMediaProcessEXR::TintData(uint8 * SourceData,TArray64<uint8> & DestArray,int32 InMipLevel,int32 InWidth,int32 InHeight,int32 InNumChannels)
```

AST · строки 738–773

```
741 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SImgMediaProcessEXR::TintData)
744 Объявляет — FLinearColor TintColor = FLinearColor::White;
745 Если (Options->MipLevelTints.Num() > 0)
747   Записывает в TintColor значение Options->MipLevelTints[InMipLevel % Options->MipLevelTints.Num()]
751 Вызывает DestArray.Reset()
752 Вызывает DestArray.AddUninitialized(((int64)InWidth) * ((int64)InHeight) * InNumChannels * 2)
753 Объявляет — FFloat16* Buffer = (FFloat16*)SourceData;
754 Объявляет — FFloat16* OutBuffer = (FFloat16*)DestArray.GetData();
757 Цикл — for (int32 PixelY = 0; PixelY < InHeight; ++PixelY)
759   Цикл — for (int32 PixelX = 0; PixelX < InWidth; ++PixelX)
761     Записывает в OutBuffer[0] значение (Buffer[0].GetFloat() + TintColor.R) * 0.5f
762     Записывает в OutBuffer[1] значение (Buffer[1].GetFloat() + TintColor.G) * 0.5f
763     Записывает в OutBuffer[2] значение (Buffer[2].GetFloat() + TintColor.B) * 0.5f
764     Если (InNumChannels == 4)
766       Записывает в OutBuffer[3] значение Buffer[3]
769     Обновляет Buffer операцией += с InNumChannels
770     Обновляет OutBuffer операцией += с InNumChannels
```

<a id="sym-452054"></a>

## SImgMediaProcessEXR::TileData

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.cpp, строка 775 · function

```
void SImgMediaProcessEXR::TileData(uint8 * SourceData,TArray64<uint8> & DestArray,int32 SourceWidth,int32 SourceHeight,int32 DestWidth,int32 DestHeight,int32 NumTilesX,int32 NumTilesY,int32 TileWidth,int32 TileHeight,int32 InTileBorder,int32 BytesPerPixel)
```

AST · строки 775–885

```
781 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SImgMediaProcessEXR::TileData)
785 Если ((InTileBorder > TileWidth) || (InTileBorder > TileHeight))
787   Вызывает UE_LOGF(LogImgMediaEditor, Error, "Tile border is larger than tile size. Clamping to tile size.")
788   Записывает в InTileBorder значение FMath::Min(TileWidth, TileHeight)
792 Вызывает DestArray.Reset()
793 Вызывает DestArray.AddUninitialized(DestWidth * DestHeight * BytesPerPixel)
795 Объявляет — uint8* DestData = DestArray.GetData();
796 Объявляет — int32 DestTileWidth = TileWidth + InTileBorder * 2;
797 Объявляет — int32 DestTileHeight = TileHeight + InTileBorder * 2;
800 Если ((DestTileWidth > DestWidth) || (DestTileHeight > DestHeight))
803   Завершает вызов без значения
806 Объявляет — int32 BytesPerTile = TileWidth * TileHeight * BytesPerPixel;
807 Объявляет — int32 ByterPerDestTile = DestTileWidth * DestTileHeight * BytesPerPixel;
808 Объявляет — uint8* DestTile = DestData;
811 Цикл — for (int32 TileY = 0; TileY < NumTilesY; ++TileY)
814   Цикл — for (int32 TileX = 0; TileX < NumTilesX; ++TileX)
817     Объявляет — uint8* SourceTile = SourceData + (TileX * TileWidth + TileY * SourceWidth * TileHeight) * BytesPerPixel;
822     Объявляет — int32 NumberOfPixelsToCopy = TileWidth;
823     Объявляет — int32 ThisDestTileWidth = DestTileWidth;
824     Если ((TileX + 1) * TileWidth > SourceWidth)
826       Записывает в NumberOfPixelsToCopy значение SourceWidth - TileX * TileWidth
827       Обновляет ThisDestTileWidth операцией -= с TileWidth - NumberOfPixelsToCopy
831     Объявляет — int32 DestTileOffset = 0;
832     Если (TileX > 0)
834       Обновляет NumberOfPixelsToCopy операцией += с InTileBorder
836       Обновляет SourceTile операцией -= с InTileBorder * BytesPerPixel
838     Иначе
841       Записывает в DestTileOffset значение InTileBorder * BytesPerPixel
842       Обновляет DestTile операцией += с DestTileOffset
846     Если (TileX < NumTilesX - 1)
848       Обновляет NumberOfPixelsToCopy операцией += с InTileBorder
853     Объявляет — int32 ThisDestTileHeight = DestTileHeight;
854     Если ((TileY + 1) * TileHeight > SourceHeight)
856       Записывает в ThisDestTileHeight значение SourceHeight - TileY * TileHeight
860     Цикл — for (int32 Row = 0; Row < ThisDestTileHeight; ++Row)
863       Объявляет — int32 SourceRow = Row - InTileBorder;
864       Если (TileY == 0)
866         Записывает в SourceRow значение FMath::Max(SourceRow, 0)
868       Если (TileY == NumTilesY - 1)
870         Записывает в SourceRow значение FMath::Min(SourceRow, TileHeight - 1)
873       Объявляет — uint8* SourceLine = SourceTile + SourceRow * SourceWidth * BytesPerPixel;
874       Объявляет — uint8* DestLine = DestTile;
877       Вызывает FMemory::Memcpy(DestLine, SourceLine, NumberOfPixelsToCopy * BytesPerPixel)
881       Обновляет DestTile операцией += с ThisDestTileWidth * BytesPerPixel - DestTileOffset
```

<a id="sym-452055"></a>

## SImgMediaProcessEXR::HandleProcessing

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.cpp, строка 887 · function

```
void SImgMediaProcessEXR::HandleProcessing()
```

AST · строки 887–1034

```
889 Объявляет — using namespace UE::ImgMediaEditor::ProcessEXR;
892 Если (bIsProcessing)
894   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SImgMediaProcessEXR::HandleProcessing)
896   Объявляет — bool bShouldExit = false;
897   Если ((MediaPlayer != nullptr) && (bIsCancelling == false))
900     Объявляет — int32 PlayerFrame = 0;
901     Если (FrameDuration.GetTotalSeconds() > 0.0f)
903       Записывает в PlayerFrame значение (int32)FMath::RoundHalfToEven(MediaPlayer->GetTime().GetTotalSeconds() / FrameDuration.GetTotalSeconds())
906     Вызывает UE_LOGF(LogImgMediaEditor, Verbose, "ProcessImages Time:%f PlayerTime:%f Duration:%f Frame:%d", CurrentTime.GetTotalSeconds(), MediaPlayer->GetTime().GetTotalSeconds(), MediaPlayer->GetDuration().GetTotalSeconds(), PlayerFrame)
913     Если (MediaPlayer->IsClosed() || MediaPlayer->HasError())
915       Вызывает CancelWithError(LOCTEXT("ErrorPlayerStopped", "Player has stopped playing"))
916       Записывает в bShouldExit значение true
919     Иначе
919       Если (const float ProgressTimeoutSeconds = CVarProgressTimeoutSeconds.GetValueOnGameThread(); (ProgressTimeoutSeconds > 0.0f) && ((FPlatformTime::Seconds() - LastProgressTimeSeconds) > ProgressTimeoutSeconds))
922         Вызывает CancelWithError(FText::Format( LOCTEXT("ErrorPlayerStalled", "Media player did not produce a frame for {0} seconds (frame {1} of {2}). Aborting."), FText::AsNumber((int32)ProgressTimeoutSeconds), FText::AsNumber(CurrentFrameIndex), FText::AsNumber((int32)(MediaPlayer->GetDuration().GetTotalSeconds() / FMath::Max(FrameDuration.GetTotalSeconds(), KINDA_SMALL_NUMBER)))))
927         Записывает в bShouldExit значение true
930       Иначе
930         Если ((MediaPlayer->IsPreparing() == false) && (CurrentFrameIndex == PlayerFrame))
933           Если (RenderTarget == nullptr)
935             Вызывает CreateRenderTarget()
937             Объявляет — float FrameRate = MediaPlayer->GetVideoTrackFrameRate(INDEX_NONE, INDEX_NONE);
938             Если (FrameRate <= 0.0f)
940               Записывает в FrameRate значение 24.0f
942             Записывает в FrameDuration значение FTimespan::FromSeconds(1.0f / FrameRate)
946           Если (RenderTarget != nullptr)
949             Вызывает DrawTextureToRenderTarget()
952             Объявляет — FImage Image;
953             Объявляет — bool bReadSuccess = FImageUtils::GetRenderTargetImage(RenderTarget, Image);
955             Если (bReadSuccess)
957               Вызывает Image.ChangeFormat(ERawImageFormat::RGBA16F,EGammaSpace::Linear)
961               Объявляет — int32 Width = RenderTarget->GetSurfaceWidth();
962               Объявляет — int32 Height = RenderTarget->GetSurfaceHeight();
963               Объявляет — int32 InTileWidth = Options->bEnableTiling ? Options->TileSizeX : 0;
964               Объявляет — int32 InTileHeight = Options->bEnableTiling ? Options->TileSizeY : 0;
965               Объявляет — int32 TileBorder = 0;
966               Объявляет — bool bEnableMips = Options->bEnableMipMapping;
968               Объявляет — FString OutPath = Options->OutputPath.Path;
969               Объявляет — FString FileName = FString::Printf(TEXT("image%05d.exr"), CurrentFrameIndex);
970               Объявляет — FString Name = FPaths::Combine(OutPath, FileName);
972               Вызывает Async(EAsyncExecution::Thread, [this, RawData = MoveTemp(Image.RawData), Width, Height, InTileWidth, InTileHeight, TileBorder, bEnableMips, Name]() mutable { ++NumAsyncTasks; ProcessImageCustomRawData(RawData, Width, Height, InTileWidth, InTileHeight, TileBorder, bEnableMips, GlobalImageParameters, Name); --NumAsyncTasks; })
982             Иначе
984               Вызывает UE_LOGF(LogImgMediaEditor, Error, "ProcessImages failed to get raw data.")
988             Если (ConfirmNotification.IsValid())
990               Вызывает ConfirmNotification->SetText( FText::Format(LOCTEXT("ImgMediaCompleted2", "ImgMedia Completed {0}"), FText::AsNumber(CurrentFrameIndex)))
996             Обновляет CurrentTime операцией += с FrameDuration
997             Операция — CurrentFrameIndex++
998             Записывает в LastProgressTimeSeconds значение FPlatformTime::Seconds()
999             Если (CurrentTime >= MediaPlayer->GetDuration())
1001               Записывает в bShouldExit значение true
1003             Иначе
1005               Вызывает MediaPlayer->SetBlockOnTimeRange(TRange<FTimespan>(CurrentTime, CurrentTime + FrameDuration))
1010   Иначе
1012     Записывает в bShouldExit значение true
1016   Если (bShouldExit)
1019     Если (ConfirmNotification.IsValid())
1021       Вызывает ConfirmNotification->SetEnabled(false)
1022       Вызывает ConfirmNotification->SetCompletionState(bIsCancelling ? SNotificationItem::CS_Fail : SNotificationItem::CS_Success)
1023       Вызывает ConfirmNotification->ExpireAndFadeout()
1024       Вызывает ConfirmNotification.Reset()
1028     Записывает в bIsCancelling значение false
1029     Записывает в bIsProcessing значение false
1030     Вызывает CleanUp()
1031     Вызывает UpdateWidgets()
```

<a id="sym-452056"></a>

## SImgMediaProcessEXR::HandleProcessing::__anon8cb09f830802

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.cpp, строка 974 · function

```
SImgMediaProcessEXR::HandleProcessing::__anon8cb09f830802()
```

Лямбда AST · строки 974–980

```
972 Захват лямбды — [this, RawData = MoveTemp(Image.RawData), Width, Height, InTileWidth, InTileHeight, TileBorder, bEnableMips, Name]
975 Операция — ++NumAsyncTasks
976 Вызывает ProcessImageCustomRawData(RawData, Width, Height, InTileWidth, InTileHeight, TileBorder, bEnableMips, GlobalImageParameters, Name)
979 Операция — --NumAsyncTasks
```

<a id="sym-452057"></a>

## SImgMediaProcessEXR::HandleMediaPlayerEvent

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.cpp, строка 1036 · function

```
void SImgMediaProcessEXR::HandleMediaPlayerEvent(EMediaEvent InEvent)
```

AST · строки 1036–1062

```
1038 Объявляет — using namespace UE::ImgMediaEditor::ProcessEXR;
1040 Объявляет — const FString EventName = MediaUtils::EventToString(InEvent);
1041 Вызывает UE_LOGF(LogImgMediaEditor, Verbose, "ProcessEXR: Media event received: %ls", *EventName)
1043 Выбор ветви — switch (InEvent)
1045   Ветка EMediaEvent::MediaOpenFailed
1046     Вызывает CancelWithError(FText::Format( LOCTEXT("MediaOpenFailed", "Failed to open media source \"{0}\". Check that the path exists and the format is supported."), FText::FromString(Options.IsValid() ? Options->InputPath.FilePath : FString())))
1049     Выходит из ближайшего цикла или switch — break;
1051   Ветка EMediaEvent::MediaClosed
1053     Если (bIsProcessing && !bIsCancelling)
1055       Вызывает CancelWithError(LOCTEXT("MediaClosedUnexpectedly", "Media source was closed unexpectedly during processing."))
1057     Выходит из ближайшего цикла или switch — break;
1059   Ветка default
1060     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-452058"></a>

## SImgMediaProcessEXR::CancelWithError

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.cpp, строка 1064 · function

```
void SImgMediaProcessEXR::CancelWithError(const FText & InMessage)
```

AST · строки 1064–1071

```
1066 Объявляет — using namespace UE::ImgMediaEditor::ProcessEXR;
1068 Вызывает UE_LOGF(LogImgMediaEditor, Error, "ProcessEXR: %ls", *InMessage.ToString())
1069 Вызывает SetNotificationTextSafe(ConfirmNotification, InMessage)
1070 Записывает в bIsCancelling значение true
```

<a id="sym-452059"></a>

## SImgMediaProcessEXR::CreateRenderTarget

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.cpp, строка 1073 · function

```
void SImgMediaProcessEXR::CreateRenderTarget()
```

AST · строки 1073–1089

```
1075 Объявляет — FIntPoint VideoDim = MediaPlayer->GetVideoTrackDimensions(INDEX_NONE, INDEX_NONE);
1076 Если ((VideoDim.X <= 0) || (VideoDim.Y <= 0))
1078   Вызывает CancelWithError(FText::Format( LOCTEXT("InvalidVideoDimensions", "Media player reported invalid video dimensions ({0} x {1}). The media may not have a video track or the player has not finished preparing."), FText::AsNumber(VideoDim.X), FText::AsNumber(VideoDim.Y)))
1081   Завершает вызов без значения
1084 Записывает в RenderTarget значение NewObject<UTextureRenderTarget2D>(GetTransientPackage(), TEXT("ImgMediaProcessImages"))
1085 Записывает в RenderTarget->RenderTargetFormat значение RTF_RGBA16f
1086 Вызывает RenderTarget->InitAutoFormat(VideoDim.X, VideoDim.Y)
1087 Вызывает RenderTarget->AddToRoot()
1088 Вызывает RenderTarget->UpdateResourceImmediate(true)
```

<a id="sym-452060"></a>

## SImgMediaProcessEXR::DrawTextureToRenderTarget

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.cpp, строка 1091 · function

```
void SImgMediaProcessEXR::DrawTextureToRenderTarget()
```

AST · строки 1091–1121

```
1093 Объявляет — UWorld* World = nullptr;
1094 Записывает в World значение GEditor->GetEditorWorldContext().World()
1095 Вызывает World->FlushDeferredParameterCollectionInstanceUpdates()
1097 Объявляет — FTextureRenderTargetResource* RenderTargetResource = RenderTarget->GameThread_GetRenderTargetResource();
1099 Объявляет — UCanvas* Canvas = World->GetCanvasForDrawMaterialToRenderTarget();
1100 Объявляет — FCanvas RenderCanvas( RenderTargetResource, nullptr, World, World->GetFeatureLevel());
1105 Вызывает Canvas->Init(RenderTarget->SizeX, RenderTarget->SizeY, nullptr, &RenderCanvas)
1106 Вызывает Canvas->Update()
1109 Вызывает ENQUEUE_RENDER_COMMAND(FlushDeferredResourceUpdateCommand)( [RenderTargetResource](FRHICommandListImmediate& RHICmdList) { RenderTargetResource->FlushDeferredResourceUpdate(RHICmdList); })
1115 Вызывает Canvas->K2_DrawTexture(MediaTexture, FVector2D(0, 0), FVector2D(RenderTarget->SizeX, RenderTarget->SizeY), FVector2D(0, 0))
1117 Вызывает RenderCanvas.Flush_GameThread()
1118 Записывает в Canvas->Canvas значение nullptr
1119 Вызывает RenderTarget->UpdateResourceImmediate(false)
```

<a id="sym-452061"></a>

## SImgMediaProcessEXR::DrawTextureToRenderTarget::__anon8cb09f830902

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.cpp, строка 1111 · function

```
SImgMediaProcessEXR::DrawTextureToRenderTarget::__anon8cb09f830902(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1111–1113

```
1110 Захват лямбды — [RenderTargetResource]
1112 Вызывает RenderTargetResource->FlushDeferredResourceUpdate(RHICmdList)
```

<a id="sym-452062"></a>

## SImgMediaProcessEXR::CleanUp

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.cpp, строка 1123 · function

```
void SImgMediaProcessEXR::CleanUp()
```

AST · строки 1123–1151

```
1125 Если (MediaPlayer != nullptr)
1127   Если (MediaEventHandle.IsValid())
1129     Вызывает MediaPlayer->OnMediaEvent().Remove(MediaEventHandle)
1130     Вызывает MediaEventHandle.Reset()
1132   Вызывает MediaPlayer->Close()
1133   Вызывает MediaPlayer->RemoveFromRoot()
1134   Записывает в MediaPlayer значение nullptr
1136 Если (MediaTexture != nullptr)
1138   Вызывает MediaTexture->RemoveFromRoot()
1139   Записывает в MediaTexture значение nullptr
1141 Если (MediaSource != nullptr)
1143   Вызывает MediaSource->RemoveFromRoot()
1144   Записывает в MediaSource значение nullptr
1146 Если (RenderTarget != nullptr)
1148   Вызывает RenderTarget->RemoveFromRoot()
1149   Записывает в RenderTarget значение nullptr
```

<a id="sym-452063"></a>

## SImgMediaProcessEXR::SLATE_BEGIN_ARGS

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.h, строка 28 · function

```
SImgMediaProcessEXR::SLATE_BEGIN_ARGS(SImgMediaProcessEXR)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-452064"></a>

## SImgMediaProcessEXR::~SImgMediaProcessEXR

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.h, строка 31 · prototype

```
SLATE_END_ARGS () SImgMediaProcessEXR::~SImgMediaProcessEXR()
```

Реализация для этой записи пока не установлена.

<a id="sym-452065"></a>

## SImgMediaProcessEXR::Construct

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.h, строка 33 · prototype

```
void SImgMediaProcessEXR::Construct(const FArguments & InArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-452066"></a>

## SImgMediaProcessEXR::SetInputPath

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.h, строка 38 · prototype

```
void SImgMediaProcessEXR::SetInputPath(const FString & Path)
```

Комментарий исходника

```
Call this to set what the input path should be.
```

<a id="sym-452067"></a>

## SImgMediaProcessEXR::Tick

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.h, строка 41 · prototype

```
void SImgMediaProcessEXR::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0453.md#sym-452038)

Комментарий исходника

```
SWidget interface
```

<a id="sym-452068"></a>

## SImgMediaProcessEXR::UpdateWidgets

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.h, строка 65 · prototype

```
void SImgMediaProcessEXR::UpdateWidgets()
```

[Разбор связанной реализации](symbols-0453.md#sym-452039)

Комментарий исходника

```
Updates our widgets based on the current state.
```

<a id="sym-452069"></a>

## SImgMediaProcessEXR::OnProcessImagesClicked

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.h, строка 68 · prototype

```
FReply SImgMediaProcessEXR::OnProcessImagesClicked()
```

[Разбор связанной реализации](symbols-0453.md#sym-452040)

Комментарий исходника

```
Called when we click on the process images button.
```

<a id="sym-452070"></a>

## SImgMediaProcessEXR::OnCancelClicked

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.h, строка 70 · prototype

```
FReply SImgMediaProcessEXR::OnCancelClicked()
```

[Разбор связанной реализации](symbols-0453.md#sym-452043)

Комментарий исходника

```
Called when we click on the cancel button.
```

<a id="sym-452071"></a>

## SImgMediaProcessEXR::ProcessAllImages

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.h, строка 75 · prototype

```
void SImgMediaProcessEXR::ProcessAllImages()
```

[Разбор связанной реализации](symbols-0453.md#sym-452044)

Комментарий исходника

```
Processes all images in the sequence and generate tiles/mips.
```

<a id="sym-452072"></a>

## SImgMediaProcessEXR::GetImageParameters

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.h, строка 84 · prototype

```
void SImgMediaProcessEXR::GetImageParameters(const FString & Ext,const FString & File,FImageParameters & ImageParameters)
```

[Разбор связанной реализации](symbols-0453.md#sym-452047)

Комментарий исходника

```
Gets information on the file, e.g does it have an alpha channel.

@param Ext				File extension.
@param File				Full path to file.
@param ImageParameters	Will be filled in with information from the file.
```

<a id="sym-452073"></a>

## SImgMediaProcessEXR::GetGlobalImageParameters

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.h, строка 89 · prototype

```
void SImgMediaProcessEXR::GetGlobalImageParameters()
```

[Разбор связанной реализации](symbols-0453.md#sym-452048)

Комментарий исходника

```
Gets parameters that can be applied to all files.
```

<a id="sym-452074"></a>

## SImgMediaProcessEXR::ProcessImageCustom

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.h, строка 104 · prototype

```
void SImgMediaProcessEXR::ProcessImageCustom(const FImage & InImage,int32 InTileWidth,int32 InTileHeight,int32 InTileBorder,bool bInEnableMips,const FImageParameters & ImageParameters,const FString & InName)
```

[Разбор связанной реализации](symbols-0453.md#sym-452050)

Комментарий исходника

```
Processess a single image and writes out a file.
Tiles and mips may be generated.
This does NOT run on the game thread.

@param InImage			FImage of the source image.
@param InTileWidth		Desired width of tiles.
@param InTileHeight		Desired height of tiles.
@param InTileBorder		Number of pixels to duplicate along a tile edge.
@param bInEnableMips		Turn on mip mapping.
@param ImageParameters	Contains information on the image.
@param InName			Full path and name of file to write.
```

<a id="sym-452075"></a>

## SImgMediaProcessEXR::ProcessImageCustomRawData

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.h, строка 123 · prototype

```
void SImgMediaProcessEXR::ProcessImageCustomRawData(TArray64<uint8> & RawData,int32 Width,int32 Height,int32 InTileWidth,int32 InTileHeight,int32 InTileBorder,bool bInEnableMips,const FImageParameters & ImageParameters,const FString & InName)
```

[Разбор связанной реализации](symbols-0453.md#sym-452051)

Комментарий исходника

```
Processess a single image and writes out a file.
Tiles and mips may be generated.
This might not run on the game thread.

@param RawData			Image pixel data (RGBA FFloat16).
@param Width				Width of image.
@param Height			Height of image.
@param InTileWidth		Desired width of tiles.
@param InTileHeight		Desired height of tiles.
@param InTileBorder		Number of pixels to duplicate along a tile edge.
@param bInEnableMips		Turn on mip mapping.
@param ImageParameters	Contains information on the image.
@param InName			Full path and name of file to write.
```

<a id="sym-452076"></a>

## SImgMediaProcessEXR::RemoveAlphaChannel

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.h, строка 135 · prototype

```
void SImgMediaProcessEXR::RemoveAlphaChannel(TArray64<uint8> & Buffer)
```

[Разбор связанной реализации](symbols-0453.md#sym-452052)

Комментарий исходника

```
Removes the alpha channel from a buffer.
This will be done in place.
Assumes 2 bytes per channel, 4 channels, alpha is the last channel.

@param Buffer			Buffer to remove alpha from.
```

<a id="sym-452077"></a>

## SImgMediaProcessEXR::TintData

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.h, строка 147 · prototype

```
void SImgMediaProcessEXR::TintData(uint8 * SourceData,TArray64<uint8> & DestArray,int32 InMipLevel,int32 InWidth,int32 InHeight,int32 InNumChannels)
```

[Разбор связанной реализации](symbols-0453.md#sym-452053)

Комментарий исходника

```
Tints a source buffer and outputs it to a destination.

@param SourceData		Source image.
@param DestArray			Destination image.
@param InMipLevel		The mip level of this image.
@param InWidth			Width of source in pixels.
@param InHeight			Height of source in pixels.
@param InNumChannels		Number of channels in the image.
```

<a id="sym-452078"></a>

## SImgMediaProcessEXR::TileData

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.h, строка 167 · prototype

```
void SImgMediaProcessEXR::TileData(uint8 * SourceData,TArray64<uint8> & DestArray,int32 SourceWidth,int32 SourceHeight,int32 DestWidth,int32 DestHeight,int32 NumTilesX,int32 NumTilesY,int32 TileWidth,int32 TileHeight,int32 InTileBorder,int32 BytesPerPixel)
```

[Разбор связанной реализации](symbols-0453.md#sym-452054)

Комментарий исходника

```
Creates tiles from a source and outputs it to a destination.

@param SourceData		Source image.
@param DestArray			Destination image.
@param SourceWidth		Width of source in pixels.
@param SourceHeight		Height of source in pixels.
@param DestWidth			Width of destination in pixels.
@param DestHeight		Height of destination in pixels.
@param NumTilesX			Number of tiles in X direction.
@param NumTilesY			Number of tiles in Y direction.
@param TileWidth			Width of a tile (without borders) in pixels.
@param TileHeight		Height of a tile (without borders) in pixels.
@param InTileBorder		Size of border in pixels.
@param BytesPerPixel		Number of bytes per pixel.
```

<a id="sym-452079"></a>

## SImgMediaProcessEXR::HandleProcessing

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.h, строка 176 · prototype

```
void SImgMediaProcessEXR::HandleProcessing()
```

[Разбор связанной реализации](symbols-0453.md#sym-452055)

Комментарий исходника

```
Call this every frame to handle processing.
```

<a id="sym-452080"></a>

## SImgMediaProcessEXR::HandleMediaPlayerEvent

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.h, строка 183 · prototype

```
void SImgMediaProcessEXR::HandleMediaPlayerEvent(EMediaEvent InEvent)
```

[Разбор связанной реализации](symbols-0453.md#sym-452057)

Комментарий исходника

```
Handles media events from the player (e.g. MediaOpenFailed).

@param InEvent The media event received from the player.
```

<a id="sym-452081"></a>

## SImgMediaProcessEXR::CancelWithError

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.h, строка 190 · prototype

```
void SImgMediaProcessEXR::CancelWithError(const FText & InMessage)
```

[Разбор связанной реализации](symbols-0453.md#sym-452058)

Комментарий исходника

```
Cancels processing and reports an error in the notification and log.

@param InMessage Human-readable error message.
```

<a id="sym-452082"></a>

## SImgMediaProcessEXR::CreateRenderTarget

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.h, строка 195 · prototype

```
void SImgMediaProcessEXR::CreateRenderTarget()
```

[Разбор связанной реализации](symbols-0453.md#sym-452059)

Комментарий исходника

```
Creates a render target.
```

<a id="sym-452083"></a>

## SImgMediaProcessEXR::DrawTextureToRenderTarget

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.h, строка 200 · prototype

```
void SImgMediaProcessEXR::DrawTextureToRenderTarget()
```

[Разбор связанной реализации](symbols-0453.md#sym-452060)

Комментарий исходника

```
Draws the media texture to our render target.
```

<a id="sym-452084"></a>

## SImgMediaProcessEXR::CleanUp

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Widgets/SImgMediaProcessEXR.h, строка 205 · prototype

```
void SImgMediaProcessEXR::CleanUp()
```

[Разбор связанной реализации](symbols-0453.md#sym-452062)

Комментарий исходника

```
Clean up after processing is done.
```

<a id="sym-452085"></a>

## FImgMediaEngineModule::StartupModule

Plugins/Media/ImgMedia/Source/ImgMediaEngine/Private/ImgMediaEngineModule.cpp, строка 6 · function

```
void FImgMediaEngineModule::StartupModule()
```

AST · строки 6–8

```
7 Пустое тело функции.
```

<a id="sym-452086"></a>

## FImgMediaEngineModule::ShutdownModule

Plugins/Media/ImgMedia/Source/ImgMediaEngine/Private/ImgMediaEngineModule.cpp, строка 10 · function

```
void FImgMediaEngineModule::ShutdownModule()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-452087"></a>

## IMPLEMENT_MODULE

Plugins/Media/ImgMedia/Source/ImgMediaEngine/Private/ImgMediaEngineModule.cpp, строка 14 · prototype

```
IMPLEMENT_MODULE(FImgMediaEngineModule,ImgMediaEngine)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-452088"></a>

## UDEPRECATED_ImgMediaPlaybackComponent::UDEPRECATED_ImgMediaPlaybackComponent

Plugins/Media/ImgMedia/Source/ImgMediaEngine/Private/Unreal/ImgMediaPlaybackComponent.cpp, строка 12 · function

```
UDEPRECATED_ImgMediaPlaybackComponent::UDEPRECATED_ImgMediaPlaybackComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–16

```
13 Инициализирует — : Super(ObjectInitializer)
15 Записывает в bAutoActivate значение true
```

<a id="sym-452089"></a>

## UDEPRECATED_ImgMediaPlaybackComponent::BeginPlay

Plugins/Media/ImgMedia/Source/ImgMediaEngine/Private/Unreal/ImgMediaPlaybackComponent.cpp, строка 18 · function

```
void UDEPRECATED_ImgMediaPlaybackComponent::BeginPlay()
```

AST · строки 18–23

```
20 Вызывает Super::BeginPlay()
22 Вызывает RegisterWithMipMapInfo()
```

<a id="sym-452090"></a>

## UDEPRECATED_ImgMediaPlaybackComponent::EndPlay

Plugins/Media/ImgMedia/Source/ImgMediaEngine/Private/Unreal/ImgMediaPlaybackComponent.cpp, строка 25 · function

```
void UDEPRECATED_ImgMediaPlaybackComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 25–30

```
27 Вызывает UnregisterWithMipMapInfo()
29 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-452091"></a>

## UDEPRECATED_ImgMediaPlaybackComponent::RegisterWithMipMapInfo

Plugins/Media/ImgMedia/Source/ImgMediaEngine/Private/Unreal/ImgMediaPlaybackComponent.cpp, строка 32 · function

```
void UDEPRECATED_ImgMediaPlaybackComponent::RegisterWithMipMapInfo()
```

AST · строки 32–74

```
35 Объявляет — AActor* Owner = GetOwner();
36 Если (Owner != nullptr)
39   Объявляет — FMediaTextureTracker& MediaTextureTracker = FMediaTextureTracker::Get();
40   Записывает в ObjectInfo значение MakeShared<FMediaTextureTrackerObject, ESPMode::ThreadSafe>()
41   Записывает в ObjectInfo->Object значение Owner
42   Записывает в ObjectInfo->MipMapLODBias значение LODBias
45   Объявляет — TArray<UActorComponent*> Components;
46   Вызывает Owner->GetComponents(UPrimitiveComponent::StaticClass(), Components)
47   Перебор — for (UActorComponent* Component : Components)
49     Объявляет — UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(Component);
50     Если (PrimitiveComponent != nullptr)
53       Объявляет — TArray<UMaterialInterface*> Materials;
54       Вызывает PrimitiveComponent->GetUsedMaterials(Materials)
55       Перебор — for (UMaterialInterface* Material : Materials)
58         Объявляет — TArray<UTexture*> Textures;
59         Вызывает Material->GetUsedTextures(Textures)
60         Перебор — for (UTexture* Texture : Textures)
63           Объявляет — UMediaTexture* MediaTexture = Cast<UMediaTexture>(Texture);
64           Если (MediaTexture != nullptr)
66             Вызывает MediaTextures.Add(MediaTexture)
67             Вызывает MediaTextureTracker.RegisterTexture(ObjectInfo, MediaTexture)
```

<a id="sym-452092"></a>

## UDEPRECATED_ImgMediaPlaybackComponent::UnregisterWithMipMapInfo

Plugins/Media/ImgMedia/Source/ImgMediaEngine/Private/Unreal/ImgMediaPlaybackComponent.cpp, строка 76 · function

```
void UDEPRECATED_ImgMediaPlaybackComponent::UnregisterWithMipMapInfo()
```

AST · строки 76–92

```
78 Если (ObjectInfo != nullptr)
80   Объявляет — FMediaTextureTracker& MediaTextureTracker = FMediaTextureTracker::Get();
83   Перебор — for (TWeakObjectPtr<UMediaTexture> MediaTexturePtr : MediaTextures)
85     Объявляет — UMediaTexture* MediaTexture = MediaTexturePtr.Get();
86     Если (MediaTexture != nullptr)
88       Вызывает MediaTextureTracker.UnregisterTexture(ObjectInfo, MediaTexture)
```

<a id="sym-452093"></a>

## FImgMediaEngineModule::StartupModule

Plugins/Media/ImgMedia/Source/ImgMediaEngine/Public/ImgMediaEngineModule.h, строка 13 · prototype

```
void FImgMediaEngineModule::StartupModule()
```

[Разбор связанной реализации](symbols-0453.md#sym-452085)

Комментарий исходника

```
~ IModuleInterface interface
```

<a id="sym-452094"></a>

## FImgMediaEngineModule::ShutdownModule

Plugins/Media/ImgMedia/Source/ImgMediaEngine/Public/ImgMediaEngineModule.h, строка 14 · prototype

```
void FImgMediaEngineModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0453.md#sym-452086)

<a id="sym-452095"></a>

## UDEPRECATED_ImgMediaPlaybackComponent::UDEPRECATED_ImgMediaPlaybackComponent

Plugins/Media/ImgMedia/Source/ImgMediaEngine/Public/Unreal/ImgMediaPlaybackComponent.h, строка 22 · prototype

```
UDEPRECATED_ImgMediaPlaybackComponent::UDEPRECATED_ImgMediaPlaybackComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0453.md#sym-452088)

<a id="sym-452096"></a>

## UDEPRECATED_ImgMediaPlaybackComponent::BeginPlay

Plugins/Media/ImgMedia/Source/ImgMediaEngine/Public/Unreal/ImgMediaPlaybackComponent.h, строка 29 · prototype

```
void UDEPRECATED_ImgMediaPlaybackComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-0453.md#sym-452089)

Комментарий исходника

```
~ UActorComponent interface
```

<a id="sym-452097"></a>

## UDEPRECATED_ImgMediaPlaybackComponent::EndPlay

Plugins/Media/ImgMedia/Source/ImgMediaEngine/Public/Unreal/ImgMediaPlaybackComponent.h, строка 30 · prototype

```
void UDEPRECATED_ImgMediaPlaybackComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0453.md#sym-452090)

<a id="sym-452098"></a>

## UDEPRECATED_ImgMediaPlaybackComponent::RegisterWithMipMapInfo

Plugins/Media/ImgMedia/Source/ImgMediaEngine/Public/Unreal/ImgMediaPlaybackComponent.h, строка 36 · prototype

```
void UDEPRECATED_ImgMediaPlaybackComponent::RegisterWithMipMapInfo()
```

[Разбор связанной реализации](symbols-0453.md#sym-452091)

Комментарий исходника

```
Registers us with the mipmap info system.
```

<a id="sym-452099"></a>

## UDEPRECATED_ImgMediaPlaybackComponent::UnregisterWithMipMapInfo

Plugins/Media/ImgMedia/Source/ImgMediaEngine/Public/Unreal/ImgMediaPlaybackComponent.h, строка 41 · prototype

```
void UDEPRECATED_ImgMediaPlaybackComponent::UnregisterWithMipMapInfo()
```

[Разбор связанной реализации](symbols-0453.md#sym-452092)

Комментарий исходника

```
Unregisters us from the mipmap info system.
```

<a id="sym-452100"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/ImgMedia/Source/ImgMediaFactory/Private/ImgMediaFactoryModule.cpp, строка 27 · prototype

```
DEFINE_LOG_CATEGORY(LogImgMediaFactory)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-452101"></a>

## FImgMediaFactoryModule::FImgMediaFactoryModule

Plugins/Media/ImgMedia/Source/ImgMediaFactory/Private/ImgMediaFactoryModule.cpp, строка 42 · function

```
FImgMediaFactoryModule::FImgMediaFactoryModule()
```

AST · строки 42–43

```
43 Пустое тело функции.
```

<a id="sym-452102"></a>

## FImgMediaFactoryModule::CanPlayUrl

Plugins/Media/ImgMedia/Source/ImgMediaFactory/Private/ImgMediaFactoryModule.cpp, строка 49 · function

```
bool FImgMediaFactoryModule::CanPlayUrl(const FString & Url,const IMediaOptions * Options,TArray<FText> * OutWarnings,TArray<FText> * OutErrors) const
```

AST · строки 49–52

```
51 Возвращает GetPlayabilityConfidenceScore(Url, Options, OutWarnings, OutErrors) > 0 ? true : false
```

<a id="sym-452103"></a>

## FImgMediaFactoryModule::GetPlayabilityConfidenceScore

Plugins/Media/ImgMedia/Source/ImgMediaFactory/Private/ImgMediaFactoryModule.cpp, строка 54 · function

```
int32 FImgMediaFactoryModule::GetPlayabilityConfidenceScore(const FString & Url,const IMediaOptions * Options,TArray<FText> * OutWarnings,TArray<FText> * OutErrors) const
```

AST · строки 54–94

```
56 Объявляет — FString Scheme;
57 Объявляет — FString Location;
60 Если (!Url.Split(TEXT("://"), &Scheme, &Location, ESearchCase::CaseSensitive))
62   Если (OutErrors != nullptr)
64     Вызывает OutErrors->Add(LOCTEXT("NoSchemeFound", "No URI scheme found"))
67   Возвращает 0
71 Если (Scheme == TEXT("file"))
73   Если (const ITmvMediaModule* TmvModule = FModuleManager::LoadModulePtr<ITmvMediaModule>("TmvMedia"))
75     Объявляет — const FString Extension = FPaths::GetExtension(Location);
76     Если (TmvModule->FindDemuxerFactoryForExtension(Extension).IsValid())
78       Возвращает 100
83 Если (!SupportedUriSchemes.Contains(Scheme))
85   Если (OutErrors != nullptr)
87     Вызывает OutErrors->Add(FText::Format(LOCTEXT("SchemeNotSupported", "The URI scheme '{0}' is not supported"), FText::FromString(Scheme)))
90   Возвращает 0
93 Возвращает 100
```

<a id="sym-452104"></a>

## FImgMediaFactoryModule::CreatePlayer

Plugins/Media/ImgMedia/Source/ImgMediaFactory/Private/ImgMediaFactoryModule.cpp, строка 96 · function

```
TSharedPtr<IMediaPlayer,ESPMode::ThreadSafe> FImgMediaFactoryModule::CreatePlayer(IMediaEventSink & EventSink)
```

AST · строки 96–100

```
98 Объявляет — auto ImgMediaModule = FModuleManager::LoadModulePtr<IImgMediaModule>("ImgMedia");
99 Возвращает (ImgMediaModule != nullptr) ? ImgMediaModule->CreatePlayer(EventSink) : nullptr
```

<a id="sym-452105"></a>

## FImgMediaFactoryModule::GetDisplayName

Plugins/Media/ImgMedia/Source/ImgMediaFactory/Private/ImgMediaFactoryModule.cpp, строка 102 · function

```
FText FImgMediaFactoryModule::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "MediaPlayerDisplayName", "Image Sequence". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает LOCTEXT("MediaPlayerDisplayName", "Image Sequence")
```

<a id="sym-452106"></a>

## FImgMediaFactoryModule::GetPlayerName

Plugins/Media/ImgMedia/Source/ImgMediaFactory/Private/ImgMediaFactoryModule.cpp, строка 107 · function

```
FName FImgMediaFactoryModule::GetPlayerName() const
```

AST · строки 107–111

```
109 Объявляет — static FName PlayerName(TEXT("ImgMedia"));
110 Возвращает PlayerName
```

<a id="sym-452107"></a>

## FImgMediaFactoryModule::GetPlayerPluginGUID

Plugins/Media/ImgMedia/Source/ImgMediaFactory/Private/ImgMediaFactoryModule.cpp, строка 113 · function

```
FGuid FImgMediaFactoryModule::GetPlayerPluginGUID() const
```

AST · строки 113–117

```
115 Объявляет — static FGuid PlayerPluginGUID(0x0e4a60c0, 0x2c5947ea, 0xb233562a, 0x57e5761c);
116 Возвращает PlayerPluginGUID
```

<a id="sym-452108"></a>

## FImgMediaFactoryModule::GetSupportedPlatforms

Plugins/Media/ImgMedia/Source/ImgMediaFactory/Private/ImgMediaFactoryModule.cpp, строка 119 · function

```
const TArray<FString> & FImgMediaFactoryModule::GetSupportedPlatforms() const
```

Границы Ctags · строки 119–122

```
121 Возвращает SupportedPlatforms
```

<a id="sym-452109"></a>

## FImgMediaFactoryModule::SupportsFeature

Plugins/Media/ImgMedia/Source/ImgMediaFactory/Private/ImgMediaFactoryModule.cpp, строка 124 · function

```
bool FImgMediaFactoryModule::SupportsFeature(EMediaFeature Feature) const
```

AST · строки 124–128

```
126 Возвращает ((Feature == EMediaFeature::VideoSamples) || (Feature == EMediaFeature::VideoTracks))
```

<a id="sym-452110"></a>

## FImgMediaFactoryModule::StartupModule

Plugins/Media/ImgMedia/Source/ImgMediaFactory/Private/ImgMediaFactoryModule.cpp, строка 134 · function

```
void FImgMediaFactoryModule::StartupModule()
```

AST · строки 134–166

```
137 Вызывает SupportedPlatforms.Add(TEXT("Linux"))
138 Вызывает SupportedPlatforms.Add(TEXT("Mac"))
139 Вызывает SupportedPlatforms.Add(TEXT("Windows"))
140 Вызывает AddSupportedPlatform(FGuid(0x5636fbc1, 0xd2b54f62, 0xac8e7d4f, 0xb184b45a))
143 Вызывает SupportedUriSchemes.Add(TEXT("img"))
145 Ветка препроцессора — #if WITH_EDITOR
147   Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
149   Если (SettingsModule != nullptr)
151     Объявляет — ISettingsSectionPtr SettingsSection = SettingsModule->RegisterSettings("Project", "Plugins", "ImgMedia", LOCTEXT("ImgMediaSettingsName", "IMG Media"), LOCTEXT("ImgMediaSettingsDescription", "Configure the IMG Media plug-in."), GetMutableDefault<UImgMediaSettings>() );
160 Объявляет — auto MediaModule = FModuleManager::LoadModulePtr<IMediaModule>("Media");
162 Если (MediaModule != nullptr)
164   Вызывает MediaModule->RegisterPlayerFactory(*this)
```

<a id="sym-452111"></a>

## FImgMediaFactoryModule::ShutdownModule

Plugins/Media/ImgMedia/Source/ImgMediaFactory/Private/ImgMediaFactoryModule.cpp, строка 168 · function

```
void FImgMediaFactoryModule::ShutdownModule()
```

AST · строки 168–187

```
171 Объявляет — auto MediaModule = FModuleManager::GetModulePtr<IMediaModule>("Media");
173 Если (MediaModule != nullptr)
175   Вызывает MediaModule->UnregisterPlayerFactory(*this)
178 Ветка препроцессора — #if WITH_EDITOR
180   Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
182   Если (SettingsModule != nullptr)
184     Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "ImgMedia")
```

<a id="sym-452112"></a>

## FImgMediaFactoryModule::AddSupportedPlatform

Plugins/Media/ImgMedia/Source/ImgMediaFactory/Private/ImgMediaFactoryModule.cpp, строка 190 · function

```
void FImgMediaFactoryModule::AddSupportedPlatform(const FGuid & PlatformGuid)
```

AST · строки 190–201

```
192 Объявляет — auto MediaModule = FModuleManager::GetModulePtr<IMediaModule>("Media");
193 Если (MediaModule)
195   Объявляет — FName PlatformName = MediaModule->GetPlatformName(PlatformGuid);
196   Если (!PlatformName.IsNone())
198     Вызывает SupportedPlatforms.Add(PlatformName.ToString())
```

<a id="sym-452113"></a>

## IMPLEMENT_MODULE

Plugins/Media/ImgMedia/Source/ImgMediaFactory/Private/ImgMediaFactoryModule.cpp, строка 216 · prototype

```
IMPLEMENT_MODULE(FImgMediaFactoryModule,ImgMediaFactory)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-452114"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/ImgMedia/Source/ImgMediaFactory/Private/ImgMediaFactoryPrivate.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogImgMediaFactory,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Log category for the ImgMedia module.
```

<a id="sym-452115"></a>

## UImgMediaSettings::UImgMediaSettings

Plugins/Media/ImgMedia/Source/ImgMediaFactory/Private/ImgMediaSettings.cpp, строка 11 · function

```
UImgMediaSettings::UImgMediaSettings()
```

AST · строки 11–25

```
12 Инициализирует — : DefaultFrameRate(24, 1) , BandwidthThrottlingEnabled(true) , CacheBehindPercentage(25) , CacheSizeGB(1.0f) , bEnablePrecachingTimeInterval(false) , PrecachingTimeInterval(0.2f) , CacheThreads(2) , CacheThreadStackSizeKB(128) , GlobalCacheSizeGB(1.0f) , UseGlobalCache(true) , ExrDecoderThreads(0) , DefaultProxy(TEXT("proxy")) , UseDefaultProxy(false)
25 Пустое тело функции.
```

<a id="sym-452116"></a>

## UImgMediaSettings::PostInitProperties

Plugins/Media/ImgMedia/Source/ImgMediaFactory/Private/ImgMediaSettings.cpp, строка 27 · function

```
void UImgMediaSettings::PostInitProperties()
```

AST · строки 27–32

```
29 Вызывает Super::PostInitProperties()
31 Вызывает ValidateSettings()
```

<a id="sym-452117"></a>

## UImgMediaSettings::PostEditChangeProperty

Plugins/Media/ImgMedia/Source/ImgMediaFactory/Private/ImgMediaSettings.cpp, строка 35 · function

```
void UImgMediaSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 35–40

```
37 Вызывает ValidateSettings()
39 Вызывает SettingsChangedDelegate.Broadcast(this)
```

<a id="sym-452118"></a>

## UImgMediaSettings::OnSettingsChanged

Plugins/Media/ImgMedia/Source/ImgMediaFactory/Private/ImgMediaSettings.cpp, строка 42 · function

```
UImgMediaSettings::FOnImgMediaSettingsChanged & UImgMediaSettings::OnSettingsChanged()
```

Границы Ctags · строки 42–45

```
44 Возвращает SettingsChangedDelegate
```

<a id="sym-452119"></a>

## UImgMediaSettings::ValidateSettings

Plugins/Media/ImgMedia/Source/ImgMediaFactory/Private/ImgMediaSettings.cpp, строка 50 · function

```
void UImgMediaSettings::ValidateSettings()
```

AST · строки 50–57

```
53 Если (GlobalCacheSizeGB < CacheSizeGB)
55   Записывает в GlobalCacheSizeGB значение CacheSizeGB
```

<a id="sym-452120"></a>

## UImgMediaSettings::UImgMediaSettings

Plugins/Media/ImgMedia/Source/ImgMediaFactory/Public/ImgMediaSettings.h, строка 89 · prototype

```
UE_API UImgMediaSettings::UImgMediaSettings()
```

[Разбор связанной реализации](symbols-0453.md#sym-452115)

Комментарий исходника

```
Default constructor.
```

<a id="sym-452121"></a>

## UImgMediaSettings::GetDefaultProxy

Plugins/Media/ImgMedia/Source/ImgMediaFactory/Public/ImgMediaSettings.h, строка 98 · function

```
FString UImgMediaSettings::GetDefaultProxy() const
```

AST · строки 98–106

```
100 Если (UseDefaultProxy)
102   Возвращает DefaultProxy
105 Возвращает FString()
```

<a id="sym-452122"></a>

## UImgMediaSettings::PostInitProperties

Plugins/Media/ImgMedia/Source/ImgMediaFactory/Public/ImgMediaSettings.h, строка 108 · prototype

```
UE_API void UImgMediaSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0453.md#sym-452116)

<a id="sym-452123"></a>

## UImgMediaSettings::PostEditChangeProperty

Plugins/Media/ImgMedia/Source/ImgMediaFactory/Public/ImgMediaSettings.h, строка 111 · prototype

```
UE_API void UImgMediaSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0453.md#sym-452117)

<a id="sym-452124"></a>

## UImgMediaSettings::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Media/ImgMedia/Source/ImgMediaFactory/Public/ImgMediaSettings.h, строка 114 · prototype

```
UImgMediaSettings::DECLARE_MULTICAST_DELEGATE_OneParam(FOnImgMediaSettingsChanged,const UImgMediaSettings *)
```

Явное объявление · строки 114–114

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnImgMediaSettingsChanged,const UImgMediaSettings *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-452125"></a>

## UImgMediaSettings::OnSettingsChanged

Plugins/Media/ImgMedia/Source/ImgMediaFactory/Public/ImgMediaSettings.h, строка 117 · prototype

```
UE_API FOnImgMediaSettingsChanged & UImgMediaSettings::OnSettingsChanged()
```

[Разбор связанной реализации](symbols-0453.md#sym-452118)

Комментарий исходника

```
Gets a multicast delegate which is called whenever one of the parameters in this settings object changes.
```

<a id="sym-452126"></a>

## UImgMediaSettings::ValidateSettings

Plugins/Media/ImgMedia/Source/ImgMediaFactory/Public/ImgMediaSettings.h, строка 174 · prototype

```
UE_API void UImgMediaSettings::ValidateSettings()
```

[Разбор связанной реализации](symbols-0453.md#sym-452119)

Комментарий исходника

```
Ensures the settings are valid, and will change them if not.
```

<a id="sym-452127"></a>

## FOpenExr::SetGlobalThreadCount

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapper.cpp, строка 33 · function

```
PRAGMA_DEFAULT_VISIBILITY_START THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END PRAGMA_DEFAULT_VISIBILITY_END void FOpenExr::SetGlobalThreadCount(uint16 ThreadCount)
```

Передаёт управление Imf::setGlobalThreadCount с аргументами ThreadCount. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает Imf::setGlobalThreadCount(ThreadCount)
```

<a id="sym-452128"></a>

## FRgbaInputFile::FRgbaInputFile

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapper.cpp, строка 42 · function

```
FRgbaInputFile::FRgbaInputFile(const FString & FilePath)
```

AST · строки 42–53

```
44 Защищённый блок — try
46   Записывает в InputFile значение new Imf::RgbaInputFile(TCHAR_TO_ANSI(*FilePath))
48   Обработчик исключения — catch (std::exception const& Exception)
50     Вызывает UE_LOGF(LogOpenEXRWrapper, Error, "Cannot load EXR file: %ls", StringCast<TCHAR>(Exception.what()).Get())
51     Записывает в InputFile значение nullptr
```

<a id="sym-452129"></a>

## FRgbaInputFile::FRgbaInputFile

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapper.cpp, строка 56 · function

```
FRgbaInputFile::FRgbaInputFile(const FString & FilePath,uint16 ThreadCount)
```

AST · строки 56–67

```
58 Защищённый блок — try
60   Записывает в InputFile значение new Imf::RgbaInputFile(TCHAR_TO_ANSI(*FilePath), ThreadCount)
62   Обработчик исключения — catch (std::exception const& Exception)
64     Вызывает UE_LOGF(LogOpenEXRWrapper, Error, "Cannot load EXR file: %ls", StringCast<TCHAR>(Exception.what()).Get())
65     Записывает в InputFile значение nullptr
```

<a id="sym-452130"></a>

## FRgbaInputFile::~FRgbaInputFile

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapper.cpp, строка 70 · function

```
FRgbaInputFile::~FRgbaInputFile()
```

AST · строки 70–73

```
72 Операция — delete (Imf::RgbaInputFile*)InputFile
```

<a id="sym-452131"></a>

## FRgbaInputFile::GetCompressionName

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapper.cpp, строка 76 · function

```
const TCHAR * FRgbaInputFile::GetCompressionName() const
```

AST · строки 76–116

```
78 Объявляет — auto CompressionAttribute = ((Imf::RgbaInputFile*)InputFile)->header().findTypedAttribute<Imf::CompressionAttribute>("compression");
80 Если (CompressionAttribute == nullptr)
82   Возвращает TEXT("")
85 Объявляет — Imf::Compression Compression = CompressionAttribute->value();
87 Выбор ветви — switch (Compression)
89   Ветка Imf::NO_COMPRESSION
90     Возвращает TEXT("Uncompressed")
92   Ветка Imf::RLE_COMPRESSION
93     Возвращает TEXT("RLE")
95   Ветка Imf::ZIPS_COMPRESSION
96     Возвращает TEXT("ZIPS")
98   Ветка Imf::ZIP_COMPRESSION
99     Возвращает TEXT("ZIP")
101   Ветка Imf::PIZ_COMPRESSION
102     Возвращает TEXT("PIZ")
104   Ветка Imf::PXR24_COMPRESSION
105     Возвращает TEXT("PXR24")
107   Ветка Imf::B44_COMPRESSION
108     Возвращает TEXT("B44")
110   Ветка Imf::B44A_COMPRESSION
111     Возвращает TEXT("B44A")
113   Ветка default
114     Возвращает TEXT("Unknown")
```

<a id="sym-452132"></a>

## FRgbaInputFile::GetDataWindow

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapper.cpp, строка 119 · function

```
FIntPoint FRgbaInputFile::GetDataWindow() const
```

AST · строки 119–127

```
121 Объявляет — Imath::Box2i Win = ((Imf::RgbaInputFile*)InputFile)->dataWindow();
123 Возвращает FIntPoint( Win.max.x - Win.min.x + 1, Win.max.y - Win.min.y + 1 )
```

<a id="sym-452133"></a>

## FRgbaInputFile::GetDataWindowRect

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapper.cpp, строка 129 · function

```
FIntRect FRgbaInputFile::GetDataWindowRect() const
```

AST · строки 129–138

```
131 Объявляет — Imath::Box2i Win;
132 Если (InputFile != nullptr)
134   Записывает в Win значение ((Imf::RgbaInputFile*)InputFile)->dataWindow()
137 Возвращает FIntRect(Win.min.x, Win.min.y, Win.max.x, Win.max.y)
```

<a id="sym-452134"></a>

## FRgbaInputFile::GetDisplayWindow

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapper.cpp, строка 140 · function

```
FIntRect FRgbaInputFile::GetDisplayWindow() const
```

AST · строки 140–149

```
142 Объявляет — Imath::Box2i Win;
143 Если (InputFile != nullptr)
145   Записывает в Win значение ((Imf::RgbaInputFile*)InputFile)->displayWindow()
148 Возвращает FIntRect(Win.min.x, Win.min.y, Win.max.x, Win.max.y)
```

<a id="sym-452135"></a>

## FRgbaInputFile::GetFrameRate

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapper.cpp, строка 151 · function

```
FFrameRate FRgbaInputFile::GetFrameRate(const FFrameRate & DefaultValue) const
```

AST · строки 151–163

```
153 Объявляет — auto Attribute = ((Imf::RgbaInputFile*)InputFile)->header().findTypedAttribute<Imf::RationalAttribute>("framesPerSecond");
155 Если (Attribute == nullptr)
157   Возвращает DefaultValue
160 Объявляет — const Imf::Rational& Value = Attribute->value();
162 Возвращает FFrameRate(Value.n, Value.d)
```

<a id="sym-452136"></a>

## FRgbaInputFile::GetNumChannels

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapper.cpp, строка 165 · function

```
int32 FRgbaInputFile::GetNumChannels() const
```

AST · строки 165–199

```
167 Если (InputFile == nullptr)
169   Возвращает 0
172 Объявляет — Imf::RgbaChannels Channels = ((Imf::RgbaInputFile*)InputFile)->channels();
173 Объявляет — int32 NumChannels = 3;
174 Выбор ветви — switch (Channels)
176   Ветка Imf::RgbaChannels::WRITE_R
177   Ветка Imf::RgbaChannels::WRITE_G
178   Ветка Imf::RgbaChannels::WRITE_B
179   Ветка Imf::RgbaChannels::WRITE_A
180   Ветка Imf::RgbaChannels::WRITE_Y
181   Ветка Imf::RgbaChannels::WRITE_C
182     Записывает в NumChannels значение 1
183     Выходит из ближайшего цикла или switch — break;
184   Ветка Imf::RgbaChannels::WRITE_YC
185   Ветка Imf::RgbaChannels::WRITE_YA
186     Записывает в NumChannels значение 2
187     Выходит из ближайшего цикла или switch — break;
188   Ветка Imf::RgbaChannels::WRITE_RGB
189   Ветка Imf::RgbaChannels::WRITE_YCA
190     Записывает в NumChannels значение 3
191     Выходит из ближайшего цикла или switch — break;
192   Ветка Imf::RgbaChannels::WRITE_RGBA
193     Записывает в NumChannels значение 4
194     Выходит из ближайшего цикла или switch — break;
195   Ветка default
196     Выходит из ближайшего цикла или switch — break;
198 Возвращает NumChannels
```

<a id="sym-452137"></a>

## FRgbaInputFile::GetTileSize

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapper.cpp, строка 201 · function

```
bool FRgbaInputFile::GetTileSize(FIntPoint & OutTileSize) const
```

AST · строки 201–211

```
203 Объявляет — const Imf::TileDescriptionAttribute* TileDescAttr = ((Imf::RgbaInputFile*)InputFile)->header().findTypedAttribute<Imf::TileDescriptionAttribute>("tiles");
204 Если (TileDescAttr)
206   Объявляет — Imf::TileDescription TileDesc = TileDescAttr->value();
207   Записывает в OutTileSize значение FIntPoint(TileDesc.xSize, TileDesc.ySize)
209 Возвращает TileDescAttr != nullptr
```

<a id="sym-452138"></a>

## FRgbaInputFile::GetUncompressedSize

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapper.cpp, строка 213 · function

```
int32 FRgbaInputFile::GetUncompressedSize() const
```

AST · строки 213–220

```
215 Объявляет — const int32 NumChannels = GetNumChannels();
216 Объявляет — const int32 ChannelSize = sizeof(int16);
217 Объявляет — const FIntPoint Window = GetDataWindow();
219 Возвращает (Window.X * Window.Y * NumChannels * ChannelSize)
```

<a id="sym-452139"></a>

## FRgbaInputFile::IsComplete

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapper.cpp, строка 223 · function

```
bool FRgbaInputFile::IsComplete() const
```

AST · строки 223–226

```
225 Возвращает ((Imf::RgbaInputFile*)InputFile)->isComplete()
```

<a id="sym-452140"></a>

## FRgbaInputFile::HasInputFile

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapper.cpp, строка 229 · function

```
bool FRgbaInputFile::HasInputFile() const
```

Результат определяет оператор != для левого операнда InputFile и правого операнда nullptr.

AST · строки 229–232

```
231 Возвращает InputFile != nullptr
```

<a id="sym-452141"></a>

## FRgbaInputFile::ReadPixels

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapper.cpp, строка 235 · function

```
void FRgbaInputFile::ReadPixels(int32 StartY,int32 EndY)
```

AST · строки 235–251

```
237 Защищённый блок — try
241   Объявляет — Imath::Box2i Win = ((Imf::RgbaInputFile*)InputFile)->dataWindow();
243   Вызывает ((Imf::RgbaInputFile*)InputFile)->readPixels(StartY + Win.min.y, EndY + Win.min.y)
245   Обработчик исключения — catch (std::exception const& Exception)
247     Вызывает UE_LOGF(LogOpenEXRWrapper, Error, "Cannot read EXR file: %ls (%ls)", ANSI_TO_TCHAR(((Imf::RgbaInputFile*)InputFile)->fileName()), StringCast<TCHAR>(Exception.what()).Get())
```

<a id="sym-452142"></a>

## FRgbaInputFile::SetFrameBuffer

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapper.cpp, строка 254 · function

```
void FRgbaInputFile::SetFrameBuffer(void * Buffer,const FIntPoint & BufferDim)
```

AST · строки 254–258

```
256 Объявляет — Imath::Box2i Win = ((Imf::RgbaInputFile*)InputFile)->dataWindow();
257 Вызывает ((Imf::RgbaInputFile*)InputFile)->setFrameBuffer((Imf::Rgba*)Buffer - Win.min.x - Win.min.y * BufferDim.X, 1, BufferDim.X)
```

<a id="sym-452143"></a>

## FRgbaInputFile::GetIntAttribute

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapper.cpp, строка 260 · function

```
bool FRgbaInputFile::GetIntAttribute(const FString & Name,int32 & Value)
```

AST · строки 260–278

```
262 Объявляет — bool bIsAttributeFound = false;
264 Если (InputFile != nullptr)
266   Объявляет — const Imf::IntAttribute* Attribute = ((Imf::RgbaInputFile*)InputFile)->header(). findTypedAttribute<Imf::IntAttribute>(std::string(TCHAR_TO_ANSI(*Name)));
270   Если (Attribute != nullptr)
272     Записывает в Value значение Attribute->value()
273     Записывает в bIsAttributeFound значение true
277 Возвращает bIsAttributeFound
```

<a id="sym-452144"></a>

## FExrInputFile::FExrInputFile

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapper.cpp, строка 283 · function

```
FExrInputFile::FExrInputFile(const FString & FilePath,uint16 ThreadCount)
```

AST · строки 283–294

```
285 Защищённый блок — try
287   Записывает в InputFile значение new Imf::InputFile(TCHAR_TO_ANSI(*FilePath), ThreadCount)
289   Обработчик исключения — catch (std::exception const& Exception)
291     Вызывает UE_LOGFMT(LogOpenEXRWrapper, Error, "Cannot load EXR file: {0}", Exception.what())
292     Записывает в InputFile значение nullptr
```

<a id="sym-452145"></a>

## FExrInputFile::~FExrInputFile

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapper.cpp, строка 297 · function

```
FExrInputFile::~FExrInputFile()
```

AST · строки 297–300

```
299 Операция — delete (Imf::InputFile*)InputFile
```

<a id="sym-452146"></a>

## FExrInputFile::HasInputFile

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapper.cpp, строка 303 · function

```
bool FExrInputFile::HasInputFile() const
```

Результат определяет оператор != для левого операнда InputFile и правого операнда nullptr.

AST · строки 303–306

```
305 Возвращает InputFile != nullptr
```

<a id="sym-452147"></a>

## FExrInputFile::GetDataWindow

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapper.cpp, строка 309 · function

```
FIntPoint FExrInputFile::GetDataWindow() const
```

AST · строки 309–320

```
311 Если (InputFile == nullptr)
313   Возвращает FIntPoint::ZeroValue
315 Объявляет — Imath::Box2i Win = ((Imf::InputFile*)InputFile)->header().dataWindow();
316 Возвращает FIntPoint( Win.max.x - Win.min.x + 1, Win.max.y - Win.min.y + 1 )
```

<a id="sym-452148"></a>

## FExrInputFile::ReadPixels

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapper.cpp, строка 323 · function

```
void FExrInputFile::ReadPixels(void * Buffer,const FIntPoint & BufferDim,const FString & ChannelR,const FString & ChannelG,const FString & ChannelB,const FString & ChannelA,int32 StartY,int32 EndY)
```

AST · строки 323–479

```
333 Если (InputFile == nullptr)
335   Завершает вызов без значения
338 Защищённый блок — try
340   Объявляет — Imf::InputFile* File = (Imf::InputFile*)InputFile;
341   Объявляет — Imath::Box2i Win = File->header().dataWindow();
344   Объявляет — const FIntPoint DataDim(Win.max.x - Win.min.x + 1, Win.max.y - Win.min.y + 1);
345   Если (!ensureMsgf(BufferDim.X >= DataDim.X && BufferDim.Y >= DataDim.Y, TEXT("ReadPixels: buffer (%dx%d) is smaller than EXR data window (%dx%d)"), BufferDim.X, BufferDim.Y, DataDim.X, DataDim.Y))
349     Завершает вызов без значения
358   Объявляет — const int32 PixelStride = 4 * sizeof(uint16);
359   Объявляет — const int32 LineStride = BufferDim.X * PixelStride;
363   Объявляет — char* Base = (char*)Buffer - Win.min.x * PixelStride - Win.min.y * LineStride;
365   Объявляет — Imf::FrameBuffer FrameBuffer;
369   Объявляет — auto AddChannelSlice = [&](const FString& ChannelName, int32 SlotOffset, double SlotFillValue) { if (!ChannelName.IsEmpty()) { // Only insert if not already present (same channel mapped to multiple slots // is handled via post-read copy). if (!FrameBuffer.findSlice(StringCast<ANSICHAR>(*ChannelName).Get())) { FrameBuffer.insert( StringCast<ANSICHAR>(*ChannelName).Get(), Imf::Slice( Imf::HALF, Base + SlotOffset, PixelStride, LineStride, 1, 1, // x/ySampling SlotFillValue ) ); } } };
401   Вызывает AddChannelSlice(ChannelR, 0, 0.0)
402   Вызывает AddChannelSlice(ChannelG, 2, 0.0)
403   Вызывает AddChannelSlice(ChannelB, 4, 0.0)
404   Вызывает AddChannelSlice(ChannelA, 6, 1.0)
406   Вызывает File->setFrameBuffer(FrameBuffer)
407   Вызывает File->readPixels(StartY + Win.min.y, EndY + Win.min.y)
410   Операция — struct FChannelSlot { const FString* Name; int32 Offset; }
415   Объявляет — const FChannelSlot Slots[] = { { &ChannelR, 0 }, { &ChannelG, 2 }, { &ChannelB, 4 }, { &ChannelA, 6 }, };
425   Цикл — for (int32 i = 0; i < 4; ++i)
427     Если (Slots[i].Name->IsEmpty())
430       Объявляет — const uint16 FillValue = (i == 3) ? 0x3C00 : 0;
433       Объявляет — uint16* PixelPtr = (uint16*)((char*)Buffer + StartY * LineStride + Slots[i].Offset);
434       Объявляет — const int32 NumLines = EndY - StartY + 1;
435       Объявляет — const int32 NumPixels = BufferDim.X * NumLines;
436       Цикл — for (int32 p = 0; p < NumPixels; ++p)
438         Записывает в *PixelPtr значение FillValue
439         Обновляет PixelPtr операцией += с 4
441       Переходит к следующей итерации — continue;
445     Объявляет — int32 SourceSlot = -1;
446     Цикл — for (int32 j = 0; j < i; ++j)
448       Если (!Slots[j].Name->IsEmpty() && *Slots[j].Name == *Slots[i].Name)
450         Записывает в SourceSlot значение j
451         Выходит из ближайшего цикла или switch — break;
455     Если (SourceSlot >= 0)
458       Цикл — for (int32 y = StartY; y <= EndY; ++y)
460         Объявляет — const uint16* SrcPtr = (const uint16*)((const char*)Buffer + y * LineStride + Slots[SourceSlot].Offset);
461         Объявляет — uint16* DstPtr = (uint16*)((char*)Buffer + y * LineStride + Slots[i].Offset);
462         Цикл — for (int32 x = 0; x < BufferDim.X; ++x)
464           Записывает в *DstPtr значение *SrcPtr
465           Обновляет SrcPtr операцией += с 4
466           Обновляет DstPtr операцией += с 4
472   Обработчик исключения — catch (std::exception const& Exception)
474     Объявляет — const ANSICHAR* FileName = InputFile ? ((Imf::InputFile*)InputFile)->fileName() : "";
475     Вызывает UE_LOGFMT(LogOpenEXRWrapper, Error, "Cannot read EXR file: {0} ({1})", FileName, Exception.what())
```

<a id="sym-452149"></a>

## FExrInputFile::ReadPixels::__anond7857f5f0102

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapper.cpp, строка 370 · function

```
FExrInputFile::ReadPixels::__anond7857f5f0102(const FString& ChannelName, int32 SlotOffset, double SlotFillValue)
```

Лямбда AST · строки 370–390

```
369 Захват лямбды — [&]
371 Если (!ChannelName.IsEmpty())
375   Если (!FrameBuffer.findSlice(StringCast<ANSICHAR>(*ChannelName).Get()))
377     Вызывает FrameBuffer.insert( StringCast<ANSICHAR>(*ChannelName).Get(), Imf::Slice( Imf::HALF, Base + SlotOffset, PixelStride, LineStride, 1, 1, // x/ySampling SlotFillValue ) )
```

<a id="sym-452150"></a>

## FBaseOutputFile::FBaseOutputFile

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapper.cpp, строка 482 · function

```
FBaseOutputFile::FBaseOutputFile(const FIntPoint & DisplayWindowMin,const FIntPoint & DisplayWindowMax,const FIntPoint & DataWindowMin,const FIntPoint & DataWindowMax)
```

AST · строки 482–497

```
488 Записывает в OutputFile значение nullptr
490 Объявляет — Imath::Box2i EXRDisplayWindow = Imath::Box2i(Imath::V2i(DisplayWindowMin.X, DisplayWindowMin.Y), Imath::V2i(DisplayWindowMax.X, DisplayWindowMax.Y));
492 Объявляет — Imath::Box2i EXRDataWindow = Imath::Box2i(Imath::V2i(DataWindowMin.X, DataWindowMin.Y), Imath::V2i(DataWindowMax.X, DataWindowMax.Y));
495 Записывает в Header значение new Imf::Header(EXRDisplayWindow, EXRDataWindow, 1, IMATH_NAMESPACE::V2f(0, 0), 1, Imf::INCREASING_Y, Imf::NO_COMPRESSION)
```

<a id="sym-452151"></a>

## FBaseOutputFile::~FBaseOutputFile

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapper.cpp, строка 499 · function

```
FBaseOutputFile::~FBaseOutputFile()
```

AST · строки 499–509

```
501 Если (Header != nullptr)
503   Операция — delete (Imf::Header*)Header
505 Если (OutputFile != nullptr)
507   Операция — delete (Imf::TiledRgbaOutputFile*)OutputFile
```

<a id="sym-452152"></a>

## FBaseOutputFile::AddIntAttribute

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapper.cpp, строка 511 · function

```
void FBaseOutputFile::AddIntAttribute(const FString & Name,int32 Value)
```

AST · строки 511–523

```
514 Если (OutputFile == nullptr)
516   Вызывает ((Imf::Header*)Header)->insert(std::string(StringCast<ANSICHAR>(*Name).Get()), Imf::IntAttribute(Value))
518 Иначе
520   Вызывает UE_LOGF(LogOpenEXRWrapper, Error, "Attribute %ls added after calling CreateOutputFile.", *Name)
```

<a id="sym-452153"></a>

## FTiledRgbaOutputFile::FTiledRgbaOutputFile

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapper.cpp, строка 526 · function

```
FTiledRgbaOutputFile::FTiledRgbaOutputFile(const FIntPoint & DisplayWindowMin,const FIntPoint & DisplayWindowMax,const FIntPoint & DataWindowMin,const FIntPoint & DataWindowMax)
```

AST · строки 526–533

```
531 Инициализирует — : FBaseOutputFile(DisplayWindowMin, DisplayWindowMax, DataWindowMin, DataWindowMax)
532 Пустое тело функции.
```

<a id="sym-452154"></a>

## FTiledRgbaOutputFile::CreateOutputFile

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapper.cpp, строка 535 · function

```
void FTiledRgbaOutputFile::CreateOutputFile(const FString & FilePath,int32 TileWidth,int32 TileHeight,int32 NumChannels,bool bIsMipsEnabled)
```

AST · строки 535–584

```
538 Если (OutputFile == nullptr)
540   Защищённый блок — try
543     Объявляет — Imf::RgbaChannels Channels;
544     Выбор ветви — switch (NumChannels)
546       Ветка 1
547         Записывает в Channels значение Imf::WRITE_R
548         Выходит из ближайшего цикла или switch — break;
549       Ветка 2
550         Записывает в Channels значение Imf::WRITE_YC
551         Выходит из ближайшего цикла или switch — break;
552       Ветка 3
553         Записывает в Channels значение Imf::WRITE_RGB
554         Выходит из ближайшего цикла или switch — break;
555       Ветка 4
556         Записывает в Channels значение Imf::WRITE_RGBA
557         Выходит из ближайшего цикла или switch — break;
558       Ветка default
559         Вызывает UE_LOGF(LogOpenEXRWrapper, Error, "Unsupported number of channels %d", NumChannels)
561         Записывает в Channels значение Imf::WRITE_RGBA
562         Выходит из ближайшего цикла или switch — break;
566     Записывает в OutputFile значение new Imf::TiledRgbaOutputFile(StringCast<ANSICHAR>(*FilePath).Get(), *((Imf::Header*)Header), Channels, TileWidth, TileHeight, bIsMipsEnabled ? Imf::MIPMAP_LEVELS : Imf::ONE_LEVEL, Imf::ROUND_DOWN)
573     Обработчик исключения — catch (std::exception const& Exception)
575       Вызывает UE_LOGF(LogOpenEXRWrapper, Error, "Cannot write EXR file: %ls (%ls)", *FilePath, StringCast<TCHAR>(Exception.what()).Get())
579 Иначе
581   Вызывает UE_LOGF(LogOpenEXRWrapper, Error, "Cannot create output file as it has already been created.")
```

<a id="sym-452155"></a>

## FTiledRgbaOutputFile::GetNumberOfMipLevels

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapper.cpp, строка 586 · function

```
int32 FTiledRgbaOutputFile::GetNumberOfMipLevels()
```

AST · строки 586–598

```
588 Если (OutputFile != nullptr)
590   Возвращает ((Imf::TiledRgbaOutputFile*)OutputFile)->numLevels()
592 Иначе
594   Вызывает UE_LOGF(LogOpenEXRWrapper, Error, "GetNumberOfMipLevels failed: CreateOutputFile has not been called yet.")
596   Возвращает 0
```

<a id="sym-452156"></a>

## FTiledRgbaOutputFile::SetFrameBuffer

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapper.cpp, строка 600 · function

```
void FTiledRgbaOutputFile::SetFrameBuffer(void * Buffer,const FIntPoint & Stride)
```

AST · строки 600–611

```
602 Если (OutputFile != nullptr)
604   Вызывает ((Imf::TiledRgbaOutputFile*)OutputFile)->setFrameBuffer((Imf::Rgba*)Buffer, Stride.X, Stride.Y)
606 Иначе
608   Вызывает UE_LOGF(LogOpenEXRWrapper, Error, "SetFrameBuffer failed: CreateOutputFile has not been called yet.")
```

<a id="sym-452157"></a>

## FTiledRgbaOutputFile::WriteTile

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapper.cpp, строка 613 · function

```
void FTiledRgbaOutputFile::WriteTile(int32 TileX,int32 TileY,int32 MipLevel)
```

AST · строки 613–632

```
615 Если (OutputFile != nullptr)
617   Защищённый блок — try
619     Вызывает ((Imf::TiledRgbaOutputFile*)OutputFile)->writeTile(TileX, TileY, MipLevel)
621     Обработчик исключения — catch (std::exception const& Exception)
623       Вызывает UE_LOGF(LogOpenEXRWrapper, Error, "Cannot write EXR file: %ls", StringCast<TCHAR>(Exception.what()).Get())
627 Иначе
629   Вызывает UE_LOGF(LogOpenEXRWrapper, Error, "WriteTile failed: CreateOutputFile has not been called yet.")
```

<a id="sym-452158"></a>

## FTiledOutputFile::FTiledOutputFile

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapper.cpp, строка 634 · function

```
FTiledOutputFile::FTiledOutputFile(const FIntPoint & DisplayWindowMin,const FIntPoint & DisplayWindowMax,const FIntPoint & DataWindowMin,const FIntPoint & DataWindowMax,bool bInIsTiled)
```

AST · строки 634–644

```
640 Инициализирует — : FBaseOutputFile(DisplayWindowMin, DisplayWindowMax, DataWindowMin, DataWindowMax) , bIsTiled(bInIsTiled)
643 Записывает в FrameBuffer значение new Imf::FrameBuffer
```

<a id="sym-452159"></a>

## FTiledOutputFile::~FTiledOutputFile

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapper.cpp, строка 646 · function

```
FTiledOutputFile::~FTiledOutputFile()
```

AST · строки 646–652

```
648 Если (FrameBuffer != nullptr)
650   Операция — delete (Imf::FrameBuffer*)FrameBuffer
```

<a id="sym-452160"></a>

## FTiledOutputFile::AddChannel

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapper.cpp, строка 654 · function

```
void FTiledOutputFile::AddChannel(const FString & Name)
```

AST · строки 654–657

```
656 Вызывает ((Imf::Header*)Header)->channels().insert(StringCast<ANSICHAR>(*Name).Get(), Imf::Channel(Imf::HALF))
```

<a id="sym-452161"></a>

## FTiledOutputFile::CreateOutputFile

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapper.cpp, строка 659 · function

```
void FTiledOutputFile::CreateOutputFile(const FString & FilePath,int32 TileWidth,int32 TileHeight,bool bIsMipsEnabled,int32 NumThreads)
```

AST · строки 659–693

```
662 Если (OutputFile == nullptr)
664   Защищённый блок — try
666     Если (bIsTiled)
668       Вызывает ((Imf::Header*)Header)->setTileDescription(Imf::TileDescription(TileWidth, TileHeight, bIsMipsEnabled ? Imf::MIPMAP_LEVELS : Imf::ONE_LEVEL))
672       Записывает в OutputFile значение new Imf::TiledOutputFile(StringCast<ANSICHAR>(*FilePath).Get(), *((Imf::Header*)Header), NumThreads)
675     Иначе
678       Записывает в OutputFile значение new Imf::OutputFile(StringCast<ANSICHAR>(*FilePath).Get(), *((Imf::Header*)Header), NumThreads)
682     Обработчик исключения — catch (std::exception const& Exception)
684       Вызывает UE_LOGF(LogOpenEXRWrapper, Error, "Cannot write EXR file: %ls (%ls)", *FilePath, StringCast<TCHAR>(Exception.what()).Get())
688 Иначе
690   Вызывает UE_LOGF(LogOpenEXRWrapper, Error, "Cannot create output file as it has already been created.")
```

<a id="sym-452162"></a>

## FTiledOutputFile::AddFrameBufferChannel

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapper.cpp, строка 695 · function

```
void FTiledOutputFile::AddFrameBufferChannel(const FString & Name,void * Base,const FIntPoint & Stride)
```

AST · строки 695–700

```
698 Вызывает ((Imf::FrameBuffer*)FrameBuffer)->insert(StringCast<ANSICHAR>(*Name).Get(), Imf::Slice(Imf::HALF, (char*)Base, Stride.X, Stride.Y))
```

<a id="sym-452163"></a>

## FTiledOutputFile::UpdateFrameBufferChannel

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapper.cpp, строка 702 · function

```
void FTiledOutputFile::UpdateFrameBufferChannel(const FString & Name,void * Base,const FIntPoint & Stride)
```

AST · строки 702–717

```
705 Объявляет — Imf::Slice* Slice = ((Imf::FrameBuffer*)FrameBuffer)->findSlice( StringCast<ANSICHAR>(*Name).Get());
707 Если (Slice != nullptr)
709   Записывает в Slice->base значение (char*)Base
710   Записывает в Slice->xStride значение Stride.X
711   Записывает в Slice->yStride значение Stride.Y
713 Иначе
715   Вызывает UE_LOGF(LogOpenEXRWrapper, Error, "Could not find frame buffer channel %ls.", *Name)
```

<a id="sym-452164"></a>

## FTiledOutputFile::SetFrameBuffer

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapper.cpp, строка 719 · function

```
void FTiledOutputFile::SetFrameBuffer()
```

AST · строки 719–737

```
721 Если (OutputFile != nullptr)
723   Если (bIsTiled)
725     Вызывает ((Imf::TiledOutputFile*)OutputFile)->setFrameBuffer(*((Imf::FrameBuffer*)FrameBuffer))
727   Иначе
729     Вызывает ((Imf::OutputFile*)OutputFile)->setFrameBuffer(*((Imf::FrameBuffer*)FrameBuffer))
732 Иначе
734   Вызывает UE_LOGF(LogOpenEXRWrapper, Error, "Cannot set frame buffer as there is no output file.")
```

<a id="sym-452165"></a>

## FTiledOutputFile::WriteTile

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapper.cpp, строка 739 · function

```
void FTiledOutputFile::WriteTile(int32 TileX,int32 TileY,int32 MipLevel)
```

AST · строки 739–765

```
741 Если (bIsTiled)
743   Если (OutputFile != nullptr)
745     Защищённый блок — try
747       Вызывает ((Imf::TiledOutputFile*)OutputFile)->writeTiles(0, TileX, 0, TileY, MipLevel)
749       Обработчик исключения — catch (std::exception const& Exception)
751         Вызывает UE_LOGF(LogOpenEXRWrapper, Error, "Cannot write EXR file: %ls", StringCast<TCHAR>(Exception.what()).Get())
755   Иначе
757     Вызывает UE_LOGF(LogOpenEXRWrapper, Error, "WriteTile failed: CreateOutputFile has not been called yet.")
761 Иначе
763   Вызывает WriteTiles(0, 0, 0, 0, 0)
```

<a id="sym-452166"></a>

## FTiledOutputFile::WriteTiles

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapper.cpp, строка 767 · function

```
void FTiledOutputFile::WriteTiles(int32 TileX1,int32 TileX2,int32 TileY1,int32 TileY2,int32 MipLevel)
```

AST · строки 767–794

```
769 Если (OutputFile != nullptr)
771   Защищённый блок — try
773     Если (bIsTiled)
775       Вызывает ((Imf::TiledOutputFile*)OutputFile)->writeTiles(TileX1, TileX2, TileY1, TileY2, MipLevel)
777     Иначе
779       Объявляет — Imath::Box2i DataWindow = ((Imf::Header*)Header)->dataWindow();
780       Вызывает ((Imf::OutputFile*)OutputFile)->writePixels(DataWindow.max.y - DataWindow.min.y + 1)
783     Обработчик исключения — catch (std::exception const& Exception)
785       Вызывает UE_LOGF(LogOpenEXRWrapper, Error, "Cannot write EXR file: %ls", StringCast<TCHAR>(Exception.what()).Get())
789 Иначе
791   Вызывает UE_LOGF(LogOpenEXRWrapper, Error, "WriteTiles failed: CreateOutputFile has not been called yet.")
```

<a id="sym-452167"></a>

## FTiledOutputFile::GetNumberOfMipLevels

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapper.cpp, строка 796 · function

```
int32 FTiledOutputFile::GetNumberOfMipLevels()
```

AST · строки 796–815

```
798 Если (OutputFile != nullptr)
800   Если (bIsTiled)
802     Возвращает ((Imf::TiledOutputFile*)OutputFile)->numLevels()
804   Иначе
806     Возвращает 1
809 Иначе
811   Вызывает UE_LOGF(LogOpenEXRWrapper, Error, "GetNumberOfMipLevels failed: CreateOutputFile has not been called yet.")
813   Возвращает 0
```

<a id="sym-452168"></a>

## FTiledOutputFile::GetMipWidth

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapper.cpp, строка 817 · function

```
int32 FTiledOutputFile::GetMipWidth(int32 MipLevel)
```

AST · строки 817–837

```
819 Если (OutputFile != nullptr)
821   Если (bIsTiled)
823     Возвращает ((Imf::TiledOutputFile*)OutputFile)->levelWidth(MipLevel)
825   Иначе
827     Объявляет — Imath::Box2i DataWindow = ((Imf::Header*)Header)->dataWindow();
828     Возвращает DataWindow.size().x + 1
831 Иначе
833   Вызывает UE_LOGF(LogOpenEXRWrapper, Error, "GetMipWidth failed: CreateOutputFile has not been called yet.")
835   Возвращает 0
```

<a id="sym-452169"></a>

## FTiledOutputFile::GetMipHeight

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapper.cpp, строка 839 · function

```
int32 FTiledOutputFile::GetMipHeight(int32 MipLevel)
```

AST · строки 839–859

```
841 Если (OutputFile != nullptr)
843   Если (bIsTiled)
845     Возвращает ((Imf::TiledOutputFile*)OutputFile)->levelHeight(MipLevel)
847   Иначе
849     Объявляет — Imath::Box2i DataWindow = ((Imf::Header*)Header)->dataWindow();
850     Возвращает DataWindow.size().y + 1
853 Иначе
855   Вызывает UE_LOGF(LogOpenEXRWrapper, Error, "GetMipHeight failed: CreateOutputFile has not been called yet.")
857   Возвращает 0
```

<a id="sym-452170"></a>

## FTiledOutputFile::GetNumXTiles

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapper.cpp, строка 861 · function

```
int32 FTiledOutputFile::GetNumXTiles(int32 MipLevel)
```

AST · строки 861–880

```
863 Если (OutputFile != nullptr)
865   Если (bIsTiled)
867     Возвращает ((Imf::TiledOutputFile*)OutputFile)->numXTiles(MipLevel)
869   Иначе
871     Возвращает 0
874 Иначе
876   Вызывает UE_LOGF(LogOpenEXRWrapper, Error, "GetNumXTiles failed: CreateOutputFile has not been called yet.")
878   Возвращает 0
```

<a id="sym-452171"></a>

## FTiledOutputFile::GetNumYTiles

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapper.cpp, строка 882 · function

```
int32 FTiledOutputFile::GetNumYTiles(int32 MipLevel)
```

AST · строки 882–901

```
884 Если (OutputFile != nullptr)
886   Если (bIsTiled)
888     Возвращает ((Imf::TiledOutputFile*)OutputFile)->numYTiles(MipLevel)
890   Иначе
892     Возвращает 0
895 Иначе
897   Вызывает UE_LOGF(LogOpenEXRWrapper, Error, "GetNumYTiles failed: CreateOutputFile has not been called yet.")
899   Возвращает 0
```

<a id="sym-452172"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapperContextReader.cpp, строка 18 · prototype

```
PRAGMA_DEFAULT_VISIBILITY_START THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END PRAGMA_DEFAULT_VISIBILITY_END DECLARE_LOG_CATEGORY_EXTERN(LogOpenEXRWrapperHeaderReader,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-452173"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapperContextReader.cpp, строка 19 · prototype

```
DEFINE_LOG_CATEGORY(LogOpenEXRWrapperHeaderReader)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-452174"></a>

## __anonc16499370111::CheckExrResult

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapperContextReader.cpp, строка 32 · function

```
bool __anonc16499370111::CheckExrResult(const exr_result_t & Result)
```

AST · строки 32–39

```
34 Если (Result != EXR_ERR_SUCCESS)
36   Вызывает UE_LOGF(LogOpenEXRWrapperHeaderReader, Error, "OpenExr FOpenExrHeaderReader: Issue extracting data via C Interface.")
38 Возвращает Result == EXR_ERR_SUCCESS
```

<a id="sym-452175"></a>

## FOpenExrHeaderReader::FOpenExrHeaderReader

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapperContextReader.cpp, строка 42 · function

```
FOpenExrHeaderReader::FOpenExrHeaderReader(const FString & FilePath)
```

AST · строки 42–50

```
42 Инициализирует — : FileContext(new exr_context_t())
44 Объявляет — exr_context_initializer_t ContextInitializer = EXR_DEFAULT_CONTEXT_INITIALIZER;
45 Если (!CheckExrResult(exr_start_read((exr_context_t*)FileContext.Get(), TCHAR_TO_ANSI(*FilePath), &ContextInitializer)))
47   Вызывает FileContext.Reset()
48   Завершает вызов без значения
```

<a id="sym-452176"></a>

## FOpenExrHeaderReader::~FOpenExrHeaderReader

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapperContextReader.cpp, строка 52 · function

```
FOpenExrHeaderReader::~FOpenExrHeaderReader()
```

AST · строки 52–56

```
54 Вызывает CheckExrResult(exr_finish((exr_context_t*)FileContext.Get()))
55 Вызывает FileContext.Reset()
```

<a id="sym-452177"></a>

## FOpenExrHeaderReader::GetCompressionName

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapperContextReader.cpp, строка 58 · function

```
const TCHAR * FOpenExrHeaderReader::GetCompressionName() const
```

AST · строки 58–97

```
60 Объявляет — const exr_attribute_t* Attribute = nullptr;
61 Вызывает CheckExrResult(exr_get_attribute_by_name(*((exr_context_t*)FileContext.Get()), 0, EXR_ATTRIBUTE_COMPRESSION, &Attribute))
63 Если (Attribute == nullptr)
65   Возвращает TEXT("")
68 Выбор ветви — switch (Attribute->i)
70   Ветка Imf::NO_COMPRESSION
71     Возвращает TEXT("Uncompressed")
73   Ветка Imf::RLE_COMPRESSION
74     Возвращает TEXT("RLE")
76   Ветка Imf::ZIPS_COMPRESSION
77     Возвращает TEXT("ZIPS")
79   Ветка Imf::ZIP_COMPRESSION
80     Возвращает TEXT("ZIP")
82   Ветка Imf::PIZ_COMPRESSION
83     Возвращает TEXT("PIZ")
85   Ветка Imf::PXR24_COMPRESSION
86     Возвращает TEXT("PXR24")
88   Ветка Imf::B44_COMPRESSION
89     Возвращает TEXT("B44")
91   Ветка Imf::B44A_COMPRESSION
92     Возвращает TEXT("B44A")
94   Ветка default
95     Возвращает TEXT("Unknown")
```

<a id="sym-452178"></a>

## FOpenExrHeaderReader::GetDataWindow

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapperContextReader.cpp, строка 99 · function

```
FIntPoint FOpenExrHeaderReader::GetDataWindow() const
```

AST · строки 99–107

```
101 Объявляет — const exr_attribute_t* Attribute = nullptr;
102 Вызывает CheckExrResult(exr_get_attribute_by_name(*((exr_context_t*)FileContext.Get()), 0, EXR_ATTRIBUTE_DATAWINDOW, &Attribute))
103 Возвращает FIntPoint( Attribute->box2i->max.x - Attribute->box2i->min.x + 1, Attribute->box2i->max.y - Attribute->box2i->min.y + 1 )
```

<a id="sym-452179"></a>

## FOpenExrHeaderReader::GetFrameRate

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapperContextReader.cpp, строка 109 · function

```
FFrameRate FOpenExrHeaderReader::GetFrameRate(const FFrameRate & DefaultValue) const
```

AST · строки 109–120

```
111 Объявляет — const exr_attribute_t* Attribute = nullptr;
112 Объявляет — exr_result_t Result = exr_get_attribute_by_name(*((exr_context_t*)FileContext.Get()), 0, EXR_ATTRIBUTE_FPS, &Attribute);
114 Если (Result == EXR_ERR_NO_ATTR_BY_NAME || Attribute == nullptr)
116   Возвращает DefaultValue
119 Возвращает FFrameRate(Attribute->rational->num, Attribute->rational->denom)
```

<a id="sym-452180"></a>

## FOpenExrHeaderReader::GetUncompressedSize

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapperContextReader.cpp, строка 122 · function

```
int64 FOpenExrHeaderReader::GetUncompressedSize() const
```

AST · строки 122–128

```
124 Объявляет — const int32 TexelSize = GetPixelSize();
125 Объявляет — const FIntPoint Window = GetDataWindow();
127 Возвращает (static_cast<int64>(Window.X) * static_cast<int64>(Window.Y) * static_cast<int64>(TexelSize))
```

<a id="sym-452181"></a>

## FOpenExrHeaderReader::GetUncompressedMipSize

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapperContextReader.cpp, строка 130 · function

```
int64 FOpenExrHeaderReader::GetUncompressedMipSize(int32 InMipLevel) const
```

AST · строки 130–136

```
132 Объявляет — const int32 TexelSize = GetPixelSize();
133 Объявляет — const int32 MipLevelDiv = 1 << InMipLevel;
134 Объявляет — const FIntPoint MipWindow = (GetDataWindow() / MipLevelDiv).ComponentMax(FIntPoint(1,1));
135 Возвращает (static_cast<int64>(MipWindow.X) * static_cast<int64>(MipWindow.Y) * static_cast<int64>(TexelSize))
```

<a id="sym-452182"></a>

## FOpenExrHeaderReader::GetNumChannels

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapperContextReader.cpp, строка 138 · function

```
int32 FOpenExrHeaderReader::GetNumChannels() const
```

AST · строки 138–143

```
140 Объявляет — const exr_attribute_t* Attribute = nullptr;
141 Вызывает CheckExrResult(exr_get_attribute_by_name(*((exr_context_t*)FileContext.Get()), 0, EXR_ATTRIBUTE_CHANNELS, &Attribute))
142 Возвращает Attribute->chlist->num_channels
```

<a id="sym-452183"></a>

## FOpenExrHeaderReader::GetPixelSize

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapperContextReader.cpp, строка 145 · function

```
int32 FOpenExrHeaderReader::GetPixelSize() const
```

AST · строки 145–170

```
147 Объявляет — const exr_attribute_t* Attribute = nullptr;
149 Вызывает CheckExrResult(exr_get_attribute_by_name(*((exr_context_t*)FileContext.Get()), 0, EXR_ATTRIBUTE_CHANNELS, &Attribute))
151 Объявляет — int32 PixelSizeInBytes = 0;
152 Цикл — for (int ChannelId = 0; ChannelId < Attribute->chlist->num_channels; ChannelId++)
154   Объявляет — const exr_pixel_type_t ChannelType = Attribute->chlist->entries[ChannelId].pixel_type;
155   Выбор ветви — switch (ChannelType)
158     Ветка EXR_PIXEL_UINT
159     Ветка EXR_PIXEL_FLOAT
160       Обновляет PixelSizeInBytes операцией += с 4
161       Выходит из ближайшего цикла или switch — break;
163     Ветка EXR_PIXEL_HALF
164     Ветка default
165       Обновляет PixelSizeInBytes операцией += с 2
166       Выходит из ближайшего цикла или switch — break;
169 Возвращает PixelSizeInBytes
```

<a id="sym-452184"></a>

## FOpenExrHeaderReader::ContainsMips

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapperContextReader.cpp, строка 172 · function

```
bool FOpenExrHeaderReader::ContainsMips() const
```

AST · строки 172–182

```
174 Объявляет — const exr_attribute_t* Attribute = nullptr;
175 Объявляет — exr_result_t Result = exr_get_attribute_by_name(*((exr_context_t*)FileContext.Get()), 0, EXR_ATTRIBUTE_TILEDESC, &Attribute);
176 Если (Result == EXR_ERR_SUCCESS && Attribute)
178   Объявляет — exr_tile_level_mode_t TileMipMode = EXR_GET_TILE_LEVEL_MODE(*Attribute->tiledesc);
179   Возвращает TileMipMode == EXR_TILE_MIPMAP_LEVELS
181 Возвращает false
```

<a id="sym-452185"></a>

## FOpenExrHeaderReader::GetNumMipLevels

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapperContextReader.cpp, строка 184 · function

```
int32 FOpenExrHeaderReader::GetNumMipLevels() const
```

AST · строки 184–193

```
186 Объявляет — int32_t NumLevelsX = 0, NumLevelsY = 0;
187 Объявляет — exr_result_t Result = exr_get_tile_levels(*((exr_context_t*)FileContext.Get()), 0, &NumLevelsX, &NumLevelsY);
188 Если (Result == EXR_ERR_SUCCESS)
190   Возвращает FMath::Min(NumLevelsX, NumLevelsY)
192 Возвращает 1
```

<a id="sym-452186"></a>

## FOpenExrHeaderReader::CalculateNumMipLevels

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapperContextReader.cpp, строка 195 · function

```
int32 FOpenExrHeaderReader::CalculateNumMipLevels(const FIntPoint & NumTiles) const
```

AST · строки 195–207

```
197 Объявляет — const exr_attribute_t* Attribute = nullptr;
198 Объявляет — exr_result_t Result = exr_get_attribute_by_name(*((exr_context_t*)FileContext.Get()), 0, EXR_ATTRIBUTE_TILEDESC, &Attribute);
199 Если (Result == EXR_ERR_SUCCESS && Attribute)
201   Объявляет — exr_tile_round_mode_t MipRoundMode = EXR_GET_TILE_ROUND_MODE(*Attribute->tiledesc);
202   Объявляет — int32 MinTileRes = FMath::Min(NumTiles.X, NumTiles.Y);
203   Объявляет — int32 NumMipLevels = (MipRoundMode == exr_tile_round_mode_t::EXR_TILE_ROUND_DOWN) ? FMath::FloorLog2(MinTileRes) : FMath::CeilLogTwo(MinTileRes);
204   Возвращает NumMipLevels + 1
206 Возвращает 1
```

<a id="sym-452187"></a>

## FOpenExrHeaderReader::IsOptimizedForGpu

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapperContextReader.cpp, строка 209 · function

```
bool FOpenExrHeaderReader::IsOptimizedForGpu() const
```

AST · строки 209–224

```
211 Объявляет — const exr_attribute_t* Attribute = nullptr;
213 Вызывает CheckExrResult(exr_get_attribute_by_name(*((exr_context_t*)FileContext.Get()), 0, EXR_ATTRIBUTE_CHANNELS, &Attribute))
215 Цикл — for (int ChannelId = 0; ChannelId < Attribute->chlist->num_channels; ChannelId++)
217   Объявляет — const exr_pixel_type_t ChannelType = Attribute->chlist->entries[ChannelId].pixel_type;
218   Если (ChannelType != EXR_PIXEL_HALF)
220     Возвращает false
223 Возвращает Attribute->chlist->num_channels <= 4
```

<a id="sym-452188"></a>

## FOpenExrHeaderReader::GetTileSize

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapperContextReader.cpp, строка 226 · function

```
bool FOpenExrHeaderReader::GetTileSize(FIntPoint & OutTileSize) const
```

AST · строки 226–235

```
228 Объявляет — const exr_attribute_t* Attribute = nullptr;
229 Объявляет — exr_result_t Result = exr_get_attribute_by_name(*((exr_context_t*)FileContext.Get()), 0, EXR_ATTRIBUTE_TILEDESC, &Attribute);
230 Если (Result == EXR_ERR_SUCCESS && Attribute)
232   Записывает в OutTileSize значение FIntPoint(Attribute->tiledesc->x_size, Attribute->tiledesc->y_size)
234 Возвращает Attribute != nullptr
```

<a id="sym-452189"></a>

## FOpenExrHeaderReader::HasInputFile

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapperContextReader.cpp, строка 237 · function

```
bool FOpenExrHeaderReader::HasInputFile() const
```

Результат определяет оператор != для левого операнда FileContext и правого операнда nullptr.

AST · строки 237–240

```
239 Возвращает FileContext != nullptr
```

<a id="sym-452190"></a>

## FOpenExrHeaderReader::GetChannelNames

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapperContextReader.cpp, строка 242 · function

```
void FOpenExrHeaderReader::GetChannelNames(TArray<FString> & OutChannelNames) const
```

AST · строки 242–263

```
244 Вызывает OutChannelNames.Reset()
246 Если (!FileContext.IsValid())
248   Завершает вызов без значения
251 Объявляет — const exr_attribute_t* Attribute = nullptr;
252 Объявляет — exr_result_t Result = exr_get_attribute_by_name(*((exr_context_t*)FileContext.Get()), 0, "channels", &Attribute);
254 Если (Result != EXR_ERR_SUCCESS || Attribute == nullptr)
256   Завершает вызов без значения
259 Цикл — for (int32 ChannelId = 0; ChannelId < Attribute->chlist->num_channels; ChannelId++)
261   Вызывает OutChannelNames.Add(ANSI_TO_TCHAR(Attribute->chlist->entries[ChannelId].name.str))
```

<a id="sym-452191"></a>

## FOpenExrHeaderReader::GetIntAttribute

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapperContextReader.cpp, строка 265 · function

```
bool FOpenExrHeaderReader::GetIntAttribute(const FString & Name,int32 & Value)
```

AST · строки 265–275

```
267 Объявляет — const exr_attribute_t* Attribute = nullptr;
268 Объявляет — exr_result_t Result = exr_get_attribute_by_name(*((exr_context_t*)FileContext.Get()), 0, TCHAR_TO_ANSI(*Name), &Attribute);
269 Если (Result == EXR_ERR_SUCCESS && Attribute)
271   Записывает в Value значение Attribute->i
272   Возвращает true
274 Возвращает false
```

<a id="sym-452192"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapperLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogOpenEXRWrapper,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-452193"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapperModule.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogOpenEXRWrapper)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-452194"></a>

## FOpenExrWrapperModule::StartupModule

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapperModule.cpp, строка 16 · function

```
void FOpenExrWrapperModule::StartupModule()
```

AST · строки 16–20

```
18 Записывает в EncoderFactory значение MakeShared<FOpenExrWrapperTmvEncoderFactory>()
19 Вызывает ITmvMediaModule::GetOrLoad().RegisterEncoderFactory(EncoderFactory)
```

<a id="sym-452195"></a>

## FOpenExrWrapperModule::ShutdownModule

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapperModule.cpp, строка 22 · function

```
void FOpenExrWrapperModule::ShutdownModule()
```

AST · строки 22–29

```
24 Если (ITmvMediaModule* TmvMediaModule = ITmvMediaModule::Get())
26   Вызывает TmvMediaModule->UnregisterEncoderFactory(EncoderFactory)
28 Вызывает EncoderFactory.Reset()
```

<a id="sym-452196"></a>

## IMPLEMENT_MODULE

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapperModule.cpp, строка 37 · prototype

```
IMPLEMENT_MODULE(FOpenExrWrapperModule,OpenExrWrapper)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-452197"></a>

## UE::OpenExrWrapper::Encoder::TintRowInplace

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapperTmvEncoder.cpp, строка 17 · function

```
void UE::OpenExrWrapper::Encoder::TintRowInplace(FFloat16 * InRowBuffer,uint32 InWidth,float TintFactor)
```

AST · строки 17–23

```
19 Цикл — for (uint32 Index = 0; Index < InWidth; ++Index)
21   Записывает в InRowBuffer[Index] значение (InRowBuffer[Index].GetFloat() + TintFactor) * 0.5f
```

<a id="sym-452198"></a>

## UE::OpenExrWrapper::Encoder::TintInplace

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapperTmvEncoder.cpp, строка 26 · function

```
void UE::OpenExrWrapper::Encoder::TintInplace(const FTmvMediaFrameMipBufferHandle & InMipBuffer,const TArrayView<FLinearColor> & InMipLevelTints)
```

AST · строки 26–77

```
28 Объявляет — const auto& MipInfo = InMipBuffer->GetMipInfoRef();
29 Если (MipInfo.NumComponents != MipInfo.Planes.Num())
31   Вызывает UE_LOGF(LogOpenEXRWrapper, Error, "Non planar tinting is not supported.")
32   Завершает вызов без значения
36 Объявляет — const FLinearColor TintColor = (InMipLevelTints.Num() > 0) ? InMipLevelTints[MipInfo.MipLevel % InMipLevelTints.Num()] : FLinearColor::White;
38 Цикл — for (int32 ComponentIndex = 0; ComponentIndex < MipInfo.NumComponents; ++ComponentIndex)
41   Если (ComponentIndex == 3)
43     Переходит к следующей итерации — continue;
45   Объявляет — const float TintFactor = TintColor.Component(ComponentIndex);
47   Объявляет — const int32 PlaneIndex = MipInfo.GetPlaneIndexForComponent(ComponentIndex);
49   Если (!MipInfo.Planes.IsValidIndex(PlaneIndex))
51     Вызывает UE_LOGF(LogOpenEXRWrapper, Error, "Tint: Invalid plane index %d for component %d.", PlaneIndex, ComponentIndex)
52     Переходит к следующей итерации — continue;
55   Объявляет — const FTmvMediaFramePlaneInfo& PlaneInfo = MipInfo.Planes[PlaneIndex];
57   Если (PlaneInfo.BitDepth != 16 || PlaneInfo.Type != ETmvMediaFrameComponentType::Float)
59     Вызывает UE_LOGF(LogOpenEXRWrapper, Error, "Tint: Plane %d for component %d is not Float16.", PlaneIndex, ComponentIndex)
60     Переходит к следующей итерации — continue;
63   Объявляет — uint8* PlaneBuffer = static_cast<uint8*>(InMipBuffer->GetPlaneBufferForComponent(ComponentIndex));
65   Если (PlaneBuffer == nullptr)
67     Вызывает UE_LOGF(LogOpenEXRWrapper, Error, "Tint: Null plane buffer for component %d.", ComponentIndex)
68     Переходит к следующей итерации — continue;
71   Цикл — for (uint32 PlaneY = 0; PlaneY < PlaneInfo.Height; ++PlaneY)
73     Объявляет — FFloat16* RowBuffer = reinterpret_cast<FFloat16*>(PlaneBuffer + PlaneY * PlaneInfo.Stride);
74     Вызывает TintRowInplace(RowBuffer, PlaneInfo.Width, TintFactor)
```

<a id="sym-452199"></a>

## FOpenExrWrapperTmvEncoder::FOpenExrWrapperTmvEncoder

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapperTmvEncoder.cpp, строка 80 · function

```
FOpenExrWrapperTmvEncoder::FOpenExrWrapperTmvEncoder(const FOpenExrWrapperTmvEncoderOptions & InEncoderOptions)
```

AST · строки 80–83

```
81 Инициализирует — : EncoderOptions(InEncoderOptions)
82 Пустое тело функции.
```

<a id="sym-452200"></a>

## FOpenExrWrapperTmvEncoder::~FOpenExrWrapperTmvEncoder

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapperTmvEncoder.cpp, строка 85 · prototype

```
FOpenExrWrapperTmvEncoder::~FOpenExrWrapperTmvEncoder()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-452201"></a>

## FOpenExrWrapperTmvEncoder::RequestMipInfos

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapperTmvEncoder.cpp, строка 87 · function

```
ETmvMediaEncoderResult FOpenExrWrapperTmvEncoder::RequestMipInfos(const FTmvMediaFrameTimeInfo & InTimeInfo,const FTmvMediaEncoderMipInfo & InFrameInfo,TArray<FTmvMediaFrameMipInfo> & OutFrameMipInfo,FTmvMediaMessageContext * OutMessageContext)
```

AST · строки 87–168

```
93 Если (InFrameInfo.Width <= 0 || InFrameInfo.Height <= 0)
95   Объявляет — FText Message = FText::Format( LOCTEXT("InvalidFrameDim", "Invalid frame dimensions ({0} x {1})"), FText::AsNumber(InFrameInfo.Width), FText::AsNumber(InFrameInfo.Height));
98   Вызывает UE_TMV_MEDIA_MESSAGE_LOG(OutMessageContext, LogOpenEXRWrapper, Error, TEXT("RequestMipInfos"), Message)
99   Возвращает ETmvMediaEncoderResult::Fail
102 Объявляет — const int32 MaxNumMips = FTmvMediaUtils::GetMaxMipCountFromDimensions(InFrameInfo.Width, InFrameInfo.Height);
103 Объявляет — const int32 NumMips = InFrameInfo.bEnableMips ? MaxNumMips : 1;
104 Вызывает OutFrameMipInfo.Reserve(NumMips)
106 Цикл — for (int32 MipIndex = 0; MipIndex < NumMips; ++MipIndex)
110   Объявляет — const int32 MipWidth = FMath::Max(InFrameInfo.Width >> MipIndex, 1);
111   Объявляет — const int32 MipHeight = FMath::Max(InFrameInfo.Height >> MipIndex, 1);
112   Объявляет — FTmvMediaFrameMipInfo MipInfo;
113   Записывает в MipInfo.MipLevel значение MipIndex
114   Записывает в MipInfo.Width значение MipWidth
115   Записывает в MipInfo.Height значение MipHeight
116   Записывает в MipInfo.ColorModel значение ETmvMediaFrameColorModel::RGB
119   Записывает в MipInfo.ColorInfo.Encoding значение UE::Color::EEncoding::Linear
120   Записывает в MipInfo.ColorInfo.ColorSpace значение UE::Color::EColorSpace::sRGB
121   Записывает в MipInfo.ColorInfo.YuvMatrix значение ETmvMediaFrameColorMatrix::Identity
122   Записывает в MipInfo.ColorInfo.YuvMatrixRange значение ETmvMediaFrameColorMatrixRange::Full
125   Вызывает MipInfo.ColorInfo.ApplyOverrides(InFrameInfo.ColorInfo)
127   Записывает в MipInfo.NumComponents значение EncoderOptions.bRemoveAlphaChannel ? 3 : 4
129   Если (EncoderOptions.IsTilingEnabled())
131     Записывает в MipInfo.TileWidth значение EncoderOptions.TileSizeX
132     Записывает в MipInfo.TileHeight значение EncoderOptions.TileSizeY
134     Объявляет — const int32 NumTilesX = (MipWidth + EncoderOptions.TileSizeX - 1) / EncoderOptions.TileSizeX;
135     Объявляет — const int32 NumTilesY = (MipHeight + EncoderOptions.TileSizeY - 1) / EncoderOptions.TileSizeY;
136     Записывает в MipInfo.NumTiles значение FIntPoint(NumTilesX, NumTilesY)
138   Иначе
140     Записывает в MipInfo.TileWidth значение MipWidth
141     Записывает в MipInfo.TileHeight значение MipHeight
142     Записывает в MipInfo.NumTiles значение FIntPoint(1, 1)
147   Записывает в MipInfo.Layout значение ETmvMediaFrameBufferLayout::ScanLine
148   Вызывает MipInfo.Planes.Reserve(MipInfo.NumComponents)
149   Цикл — for (int32 ComponentIndex = 0; ComponentIndex < MipInfo.NumComponents; ++ComponentIndex)
151     Объявляет — constexpr int32 NumBytesPerComp = 2;
153     Объявляет — FTmvMediaFramePlaneInfo PlaneInfo;
154     Записывает в PlaneInfo.NumComponents значение 1
155     Записывает в PlaneInfo.BitDepth значение 16
156     Записывает в PlaneInfo.Width значение MipWidth
157     Записывает в PlaneInfo.Height значение MipHeight
158     Записывает в PlaneInfo.Stride значение MipWidth * NumBytesPerComp
159     Записывает в PlaneInfo.NumLines значение MipHeight
160     Записывает в PlaneInfo.WidthRatio значение 1
161     Записывает в PlaneInfo.HeightRatio значение 1
162     Записывает в PlaneInfo.Type значение ETmvMediaFrameComponentType::Float
162     Операция — ;
163     Вызывает MipInfo.Planes.Add(PlaneInfo)
165   Вызывает OutFrameMipInfo.Add(MipInfo)
167 Возвращает ETmvMediaEncoderResult::Success
```

<a id="sym-452202"></a>

## FOpenExrWrapperTmvEncoder::Encode

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapperTmvEncoder.cpp, строка 170 · function

```
ETmvMediaEncoderResult FOpenExrWrapperTmvEncoder::Encode(const FTmvMediaFrameTimeInfo & InTimeInfo,ITmvMediaEncoderAccessUnit & InAccessUnit,TArrayView<FTmvMediaEncoderMipRequest> InMipRequests,FTmvMediaMessageContext * OutMessageContext)
```

AST · строки 170–289

```
178 Если (InMipRequests.IsEmpty() || !InMipRequests[0].MipBuffer.IsValid())
180   Возвращает ETmvMediaEncoderResult::Fail
184 Объявляет — const TArray<FString, TInlineAllocator<4>> ChannelNames = { TEXT("R"), TEXT("G"), TEXT("B"), TEXT("A")};
186 Объявляет — const FTmvMediaFrameMipInfo& Mip0Info = InMipRequests[0].MipBuffer->GetMipInfoRef();
187 Вызывает ensure(Mip0Info.MipLevel == 0)
189 Если (Mip0Info.Width <= 0 || Mip0Info.Height <= 0)
191   Объявляет — FText Message = FText::Format( LOCTEXT("InvalidMip0Dim", "Invalid mip0 dimensions ({0} x {1})"), FText::AsNumber(Mip0Info.Width), FText::AsNumber(Mip0Info.Height));
194   Вызывает UE_TMV_MEDIA_MESSAGE_LOG(OutMessageContext, LogOpenEXRWrapper, Error, TEXT("Encode"), Message)
195   Возвращает ETmvMediaEncoderResult::Fail
199 Если (Mip0Info.NumComponents > ChannelNames.Num())
201   Объявляет — FText Message = FText::Format( LOCTEXT("InvalidNumComponents", "The input image has too many components ({0}), maximum supported number of components: {1}"), FText::AsNumber(Mip0Info.NumComponents), FText::AsNumber(ChannelNames.Num()));
204   Вызывает UE_TMV_MEDIA_MESSAGE_LOG(OutMessageContext, LogOpenEXRWrapper, Error, TEXT("Encode"), Message)
205   Возвращает ETmvMediaEncoderResult::Fail
208 Объявляет — const FIntRect DataWindow = FIntRect(0, 0, Mip0Info.Width - 1, Mip0Info.Height - 1);
209 Объявляет — const FIntRect DisplayWindow = FIntRect(0, 0, Mip0Info.Width - 1, Mip0Info.Height - 1);
213 Объявляет — FTiledOutputFile OutFile(DisplayWindow.Min, DisplayWindow.Max,DataWindow.Min, DataWindow.Max, EncoderOptions.IsTilingEnabled());
216 Цикл — for (int32 ComponentIndex = Mip0Info.NumComponents - 1; ComponentIndex >= 0; --ComponentIndex)
218   Вызывает OutFile.AddChannel(ChannelNames[ComponentIndex])
221 Объявляет — const bool bEnableMips = InMipRequests.Num() > 1;
222 Объявляет — FString Filename = InAccessUnit.GetFilename();
223 Вызывает OutFile.CreateOutputFile(Filename, Mip0Info.TileWidth, Mip0Info.TileHeight, bEnableMips, 1)
226 Цикл — for (int32 ComponentIndex = Mip0Info.NumComponents - 1; ComponentIndex >= 0; --ComponentIndex)
228   Объявляет — int32 PlaneIndex = Mip0Info.GetPlaneIndexForComponent(ComponentIndex);
229   Если (!ensure(Mip0Info.Planes.IsValidIndex(PlaneIndex)))
231     Переходит к следующей итерации — continue;
234   Объявляет — const FTmvMediaFramePlaneInfo& PlaneInfo = Mip0Info.Planes[PlaneIndex];
235   Объявляет — const FIntPoint PlaneStride(PlaneInfo.GetBytesPerComponent(), PlaneInfo.Stride);
236   Вызывает OutFile.AddFrameBufferChannel(ChannelNames[ComponentIndex], nullptr, PlaneStride)
239 Цикл — for (int32 MipLevel = 0; MipLevel < InMipRequests.Num(); ++MipLevel)
241   Объявляет — FTmvMediaFrameMipBufferHandle MipBuffer = InMipRequests[MipLevel].MipBuffer;
242   Если (!MipBuffer)
244     Переходит к следующей итерации — continue;
246   Вызывает ensure(MipBuffer->GetMipInfoRef().MipLevel == MipLevel)
247   Объявляет — const FTmvMediaFrameMipInfo& MipInfo = MipBuffer->GetMipInfoRef();
249   Если (EncoderOptions.bEnableMipLevelTint)
251     Вызывает UE::OpenExrWrapper::Encoder::TintInplace(MipBuffer, EncoderOptions.MipLevelTints)
254   Объявляет — const int32 NumComponents = FMath::Min(MipInfo.NumComponents, ChannelNames.Num());
256   Цикл — for (int32 ComponentIndex = 0; ComponentIndex < NumComponents; ++ComponentIndex)
258     Объявляет — void* PlaneBuffer = MipBuffer->GetPlaneBufferForComponent(ComponentIndex);
259     Если (PlaneBuffer == nullptr)
261       Объявляет — FText Message = FText::Format( LOCTEXT("NullPlaneBuffer", "Null plane buffer for component {0} (mip {1})"), FText::AsNumber(ComponentIndex), FText::AsNumber(MipLevel));
264       Вызывает UE_TMV_MEDIA_MESSAGE_LOG(OutMessageContext, LogOpenEXRWrapper, Error, TEXT("Encode"), Message)
265       Возвращает ETmvMediaEncoderResult::Fail
268     Объявляет — const int32 PlaneIndex = MipInfo.GetPlaneIndexForComponent(ComponentIndex);
270     Если (!ensure(MipInfo.Planes.IsValidIndex(PlaneIndex)))
272       Переходит к следующей итерации — continue;
275     Объявляет — const FTmvMediaFramePlaneInfo& PlaneInfo = MipInfo.Planes[PlaneIndex];
276     Объявляет — const FIntPoint PlaneStride(PlaneInfo.GetBytesPerComponent(), PlaneInfo.Stride);
278     Вызывает OutFile.UpdateFrameBufferChannel(ChannelNames[ComponentIndex], PlaneBuffer, PlaneStride)
281   Вызывает OutFile.SetFrameBuffer()
282   Объявляет — int32 MaxTileX = FMath::Max(OutFile.GetNumXTiles(MipLevel) - 1, 0);
283   Объявляет — int32 MaxTileY = FMath::Max(OutFile.GetNumYTiles(MipLevel) - 1, 0);
284   Вызывает OutFile.WriteTiles(0, MaxTileX, 0, MaxTileY, MipLevel)
288 Возвращает ETmvMediaEncoderResult::Success
```

<a id="sym-452203"></a>

## FOpenExrWrapperTmvEncoder::FOpenExrWrapperTmvEncoder

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapperTmvEncoder.h, строка 14 · prototype

```
FOpenExrWrapperTmvEncoder::FOpenExrWrapperTmvEncoder(const FOpenExrWrapperTmvEncoderOptions & InEncoderOptions)
```

[Разбор связанной реализации](symbols-0453.md#sym-452199)

<a id="sym-452204"></a>

## FOpenExrWrapperTmvEncoder::RequestMipInfos

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapperTmvEncoder.h, строка 18 · prototype

```
ETmvMediaEncoderResult FOpenExrWrapperTmvEncoder::RequestMipInfos(const FTmvMediaFrameTimeInfo & InTimeInfo,const FTmvMediaEncoderMipInfo & InFrameInfo,TArray<FTmvMediaFrameMipInfo> & OutFrameMipInfo,FTmvMediaMessageContext * OutMessageContext)
```

[Разбор связанной реализации](symbols-0453.md#sym-452201)

Комментарий исходника

```
~ Begin ITmvMediaEncoder
```

<a id="sym-452205"></a>

## FOpenExrWrapperTmvEncoder::Encode

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapperTmvEncoder.h, строка 24 · prototype

```
ETmvMediaEncoderResult FOpenExrWrapperTmvEncoder::Encode(const FTmvMediaFrameTimeInfo & InTimeInfo,ITmvMediaEncoderAccessUnit & InAccessUnit,TArrayView<FTmvMediaEncoderMipRequest> InMipRequests,FTmvMediaMessageContext * OutMessageContext)
```

[Разбор связанной реализации](symbols-0453.md#sym-452202)

<a id="sym-452206"></a>

## FOpenExrWrapperTmvEncoderFactory::GetName

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapperTmvEncoderFactory.cpp, строка 14 · function

```
FName FOpenExrWrapperTmvEncoderFactory::GetName() const
```

AST · строки 14–17

```
16 Возвращает EncoderName
```

<a id="sym-452207"></a>

## FOpenExrWrapperTmvEncoderFactory::GetDisplayName

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapperTmvEncoderFactory.cpp, строка 19 · function

```
FText FOpenExrWrapperTmvEncoderFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "FactoryDisplayName", "OpenExr". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает LOCTEXT("FactoryDisplayName", "OpenExr")
```

<a id="sym-452208"></a>

## FOpenExrWrapperTmvEncoderFactory::GetEncoderOptions

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapperTmvEncoderFactory.cpp, строка 24 · function

```
void FOpenExrWrapperTmvEncoderFactory::GetEncoderOptions(TInstancedStruct<FTmvMediaEncoderOptions> & OutOptions) const
```

AST · строки 24–27

```
26 Вызывает OutOptions.InitializeAs<FOpenExrWrapperTmvEncoderOptions>()
```

<a id="sym-452209"></a>

## FOpenExrWrapperTmvEncoderFactory::CreateEncoder

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapperTmvEncoderFactory.cpp, строка 29 · function

```
TSharedPtr<ITmvMediaEncoder,ESPMode::ThreadSafe> FOpenExrWrapperTmvEncoderFactory::CreateEncoder(const FString & InCodecFormat,const TInstancedStruct<FTmvMediaEncoderOptions> & InOptions)
```

AST · строки 29–39

```
31 Если (const FOpenExrWrapperTmvEncoderOptions* EncoderOptions = InOptions.GetPtr<FOpenExrWrapperTmvEncoderOptions>())
33   Возвращает MakeShared<FOpenExrWrapperTmvEncoder, ESPMode::ThreadSafe>(*EncoderOptions)
36 Вызывает UE_LOGF(LogOpenEXRWrapper, Error, "Unexpected encoder options (%ls).", InOptions.GetScriptStruct() ? *InOptions.GetScriptStruct()->GetName() : TEXT("<null>"))
38 Возвращает nullptr
```

<a id="sym-452210"></a>

## FOpenExrWrapperTmvEncoderFactory::~FOpenExrWrapperTmvEncoderFactory

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapperTmvEncoderFactory.h, строка 11 · prototype

```
FOpenExrWrapperTmvEncoderFactory::~FOpenExrWrapperTmvEncoderFactory()
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-452211"></a>

## FOpenExrWrapperTmvEncoderFactory::GetName

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapperTmvEncoderFactory.h, строка 14 · prototype

```
FName FOpenExrWrapperTmvEncoderFactory::GetName() const
```

[Разбор связанной реализации](symbols-0453.md#sym-452206)

Комментарий исходника

```
~ Begin ITmvMediaEncoderFactory
```

<a id="sym-452212"></a>

## FOpenExrWrapperTmvEncoderFactory::GetDisplayName

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapperTmvEncoderFactory.h, строка 15 · prototype

```
FText FOpenExrWrapperTmvEncoderFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0453.md#sym-452207)

<a id="sym-452213"></a>

## FOpenExrWrapperTmvEncoderFactory::SupportsMemoryAccessUnit

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapperTmvEncoderFactory.h, строка 16 · function

```
bool FOpenExrWrapperTmvEncoderFactory::SupportsMemoryAccessUnit() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 16–16

```
16 Возвращает false
```

<a id="sym-452214"></a>

## FOpenExrWrapperTmvEncoderFactory::GetEncoderOptions

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapperTmvEncoderFactory.h, строка 17 · prototype

```
void FOpenExrWrapperTmvEncoderFactory::GetEncoderOptions(TInstancedStruct<FTmvMediaEncoderOptions> & OutOptions) const
```

[Разбор связанной реализации](symbols-0453.md#sym-452208)

<a id="sym-452215"></a>

## FOpenExrWrapperTmvEncoderFactory::CreateEncoder

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapperTmvEncoderFactory.h, строка 18 · prototype

```
TSharedPtr<ITmvMediaEncoder,ESPMode::ThreadSafe> FOpenExrWrapperTmvEncoderFactory::CreateEncoder(const FString & InCodecFormat,const TInstancedStruct<FTmvMediaEncoderOptions> & InOptions)
```

[Разбор связанной реализации](symbols-0453.md#sym-452209)

<a id="sym-452216"></a>

## FOpenExrWrapperTmvEncoderOptions::FOpenExrWrapperTmvEncoderOptions

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapperTmvEncoderOptions.cpp, строка 7 · function

```
FOpenExrWrapperTmvEncoderOptions::FOpenExrWrapperTmvEncoderOptions()
```

AST · строки 7–15

```
9 Вызывает MipLevelTints.Add(FLinearColor::Red)
10 Вызывает MipLevelTints.Add(FLinearColor::Green)
11 Вызывает MipLevelTints.Add(FLinearColor::Blue)
12 Вызывает MipLevelTints.Add(FLinearColor::Yellow)
13 Вызывает MipLevelTints.Add(FLinearColor(0.0f, 1.0f, 1.0f))
14 Вызывает MipLevelTints.Add(FLinearColor(1.0f, 0.0f, 1.0f))
```

<a id="sym-452217"></a>

## FOpenExrWrapperTmvEncoderOptions::FOpenExrWrapperTmvEncoderOptions

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapperTmvEncoderOptions.h, строка 19 · prototype

```
FOpenExrWrapperTmvEncoderOptions::FOpenExrWrapperTmvEncoderOptions()
```

[Разбор связанной реализации](symbols-0453.md#sym-452216)

<a id="sym-452218"></a>

## FOpenExrWrapperTmvEncoderOptions::~FOpenExrWrapperTmvEncoderOptions

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapperTmvEncoderOptions.h, строка 20 · prototype

```
FOpenExrWrapperTmvEncoderOptions::~FOpenExrWrapperTmvEncoderOptions()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-452219"></a>

## FOpenExrWrapperTmvEncoderOptions::GetEncoderName

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapperTmvEncoderOptions.h, строка 23 · function

```
FName FOpenExrWrapperTmvEncoderOptions::GetEncoderName() const
```

AST · строки 23–23

```
23 Возвращает FOpenExrWrapperTmvEncoderFactory::EncoderName
```

<a id="sym-452220"></a>

## FOpenExrWrapperTmvEncoderOptions::GetFileSequenceExtension

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapperTmvEncoderOptions.h, строка 24 · function

```
FString FOpenExrWrapperTmvEncoderOptions::GetFileSequenceExtension() const
```

Возвращает результат TEXT с аргументами "exr". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает TEXT("exr")
```

<a id="sym-452221"></a>

## FOpenExrWrapperTmvEncoderOptions::IsTilingEnabled

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Private/OpenExrWrapperTmvEncoderOptions.h, строка 28 · function

```
bool FOpenExrWrapperTmvEncoderOptions::IsTilingEnabled() const
```

AST · строки 28–31

```
30 Возвращает bEnableTiling && TileSizeX > 0 && TileSizeY > 0
```

<a id="sym-452222"></a>

## FOpenExr::SetGlobalThreadCount

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 18 · prototype

```
UE_API void FOpenExr::SetGlobalThreadCount(uint16 ThreadCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-452223"></a>

## FRgbaInputFile::FRgbaInputFile

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 26 · prototype

```
UE_API FRgbaInputFile::FRgbaInputFile(const FString & FilePath)
```

[Разбор связанной реализации](symbols-0453.md#sym-452128)

<a id="sym-452224"></a>

## FRgbaInputFile::FRgbaInputFile

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 27 · prototype

```
UE_API FRgbaInputFile::FRgbaInputFile(const FString & FilePath,uint16 ThreadCount)
```

[Разбор связанной реализации](symbols-0453.md#sym-452129)

<a id="sym-452225"></a>

## FRgbaInputFile::~FRgbaInputFile

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 28 · prototype

```
UE_API FRgbaInputFile::~FRgbaInputFile()
```

[Разбор связанной реализации](symbols-0453.md#sym-452130)

<a id="sym-452226"></a>

## FRgbaInputFile::GetCompressionName

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 32 · prototype

```
UE_API const TCHAR * FRgbaInputFile::GetCompressionName() const
```

[Разбор связанной реализации](symbols-0453.md#sym-452131)

<a id="sym-452227"></a>

## FRgbaInputFile::GetDataWindow

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 33 · prototype

```
UE_API FIntPoint FRgbaInputFile::GetDataWindow() const
```

[Разбор связанной реализации](symbols-0453.md#sym-452132)

<a id="sym-452228"></a>

## FRgbaInputFile::GetDataWindowRect

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 34 · prototype

```
UE_API FIntRect FRgbaInputFile::GetDataWindowRect() const
```

[Разбор связанной реализации](symbols-0453.md#sym-452133)

<a id="sym-452229"></a>

## FRgbaInputFile::GetDisplayWindow

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 35 · prototype

```
UE_API FIntRect FRgbaInputFile::GetDisplayWindow() const
```

[Разбор связанной реализации](symbols-0453.md#sym-452134)

<a id="sym-452230"></a>

## FRgbaInputFile::GetFrameRate

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 36 · prototype

```
UE_API FFrameRate FRgbaInputFile::GetFrameRate(const FFrameRate & DefaultValue) const
```

[Разбор связанной реализации](symbols-0453.md#sym-452135)

<a id="sym-452231"></a>

## FRgbaInputFile::GetUncompressedSize

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 37 · prototype

```
UE_API int32 FRgbaInputFile::GetUncompressedSize() const
```

[Разбор связанной реализации](symbols-0453.md#sym-452138)

<a id="sym-452232"></a>

## FRgbaInputFile::GetNumChannels

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 38 · prototype

```
UE_API int32 FRgbaInputFile::GetNumChannels() const
```

[Разбор связанной реализации](symbols-0453.md#sym-452136)

<a id="sym-452233"></a>

## FRgbaInputFile::GetTileSize

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 41 · prototype

```
UE_API bool FRgbaInputFile::GetTileSize(FIntPoint & OutTileSize) const
```

[Разбор связанной реализации](symbols-0453.md#sym-452137)

Комментарий исходника

```
Gets tile dimensions. Returns false if image has no tiles.
```

<a id="sym-452234"></a>

## FRgbaInputFile::IsComplete

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 43 · prototype

```
UE_API bool FRgbaInputFile::IsComplete() const
```

[Разбор связанной реализации](symbols-0453.md#sym-452139)

<a id="sym-452235"></a>

## FRgbaInputFile::HasInputFile

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 44 · prototype

```
UE_API bool FRgbaInputFile::HasInputFile() const
```

[Разбор связанной реализации](symbols-0453.md#sym-452140)

<a id="sym-452236"></a>

## FRgbaInputFile::ReadPixels

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 45 · prototype

```
UE_API void FRgbaInputFile::ReadPixels(int32 StartY,int32 EndY)
```

[Разбор связанной реализации](symbols-0453.md#sym-452141)

<a id="sym-452237"></a>

## FRgbaInputFile::SetFrameBuffer

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 46 · prototype

```
UE_API void FRgbaInputFile::SetFrameBuffer(void * Buffer,const FIntPoint & Stride)
```

[Разбор связанной реализации](symbols-0453.md#sym-452142)

<a id="sym-452238"></a>

## FRgbaInputFile::GetIntAttribute

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 56 · prototype

```
UE_API bool FRgbaInputFile::GetIntAttribute(const FString & Name,int32 & Value)
```

[Разбор связанной реализации](symbols-0453.md#sym-452143)

Комментарий исходника

```
Get an attribute from the image.

@param Name		Name of attribute.
@param Value		Will be set to the value of the attribute if the attribute is found.
				Will NOT be set if the attribute is not found.
@return			True if the attribute was found, false otherwise.
```

<a id="sym-452239"></a>

## FExrInputFile::FExrInputFile

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 71 · prototype

```
UE_API FExrInputFile::FExrInputFile(const FString & FilePath,uint16 ThreadCount)
```

[Разбор связанной реализации](symbols-0453.md#sym-452144)

<a id="sym-452240"></a>

## FExrInputFile::~FExrInputFile

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 72 · prototype

```
UE_API FExrInputFile::~FExrInputFile()
```

[Разбор связанной реализации](symbols-0453.md#sym-452145)

<a id="sym-452241"></a>

## FExrInputFile::HasInputFile

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 76 · prototype

```
UE_API bool FExrInputFile::HasInputFile() const
```

[Разбор связанной реализации](symbols-0453.md#sym-452146)

<a id="sym-452242"></a>

## FExrInputFile::GetDataWindow

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 77 · prototype

```
UE_API FIntPoint FExrInputFile::GetDataWindow() const
```

[Разбор связанной реализации](symbols-0453.md#sym-452147)

<a id="sym-452243"></a>

## FExrInputFile::ReadPixels

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 95 · prototype

```
UE_API void FExrInputFile::ReadPixels(void * Buffer,const FIntPoint & BufferDim,const FString & ChannelR,const FString & ChannelG,const FString & ChannelB,const FString & ChannelA,int32 StartY,int32 EndY)
```

[Разбор связанной реализации](symbols-0453.md#sym-452148)

Комментарий исходника

```
Read specific channels into an RGBA half-float (uint16) interleaved buffer.

Each channel parameter is a full EXR channel name (e.g., "R", "beauty.G", "Zdepth.Z").
Empty string means fill with a default value (0 for RGB slots, 1 for A slot).
The same channel name may be used for multiple slots (e.g., all RGB = "Zdepth.Z" for grayscale).

@param Buffer		Destination buffer, must hold BufferDim.X * BufferDim.Y * 4 * sizeof(uint16) bytes.
@param BufferDim		Width and height of the buffer (used for stride calculation).
@param ChannelR		EXR channel name to read into the R slot.
@param ChannelG		EXR channel name to read into the G slot.
@param ChannelB		EXR channel name to read into the B slot.
@param ChannelA		EXR channel name to read into the A slot.
@param StartY		First scanline to read (0-based, relative to data window).
@param EndY			Last scanline to read (inclusive, 0-based, relative to data window).
```

<a id="sym-452244"></a>

## FOpenExrHeaderReader::FOpenExrHeaderReader

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 115 · prototype

```
UE_API FOpenExrHeaderReader::FOpenExrHeaderReader(const FString & FilePath)
```

[Разбор связанной реализации](symbols-0453.md#sym-452175)

<a id="sym-452245"></a>

## FOpenExrHeaderReader::~FOpenExrHeaderReader

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 116 · prototype

```
UE_API FOpenExrHeaderReader::~FOpenExrHeaderReader()
```

[Разбор связанной реализации](symbols-0453.md#sym-452176)

<a id="sym-452246"></a>

## FOpenExrHeaderReader::GetCompressionName

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 120 · prototype

```
UE_API const TCHAR * FOpenExrHeaderReader::GetCompressionName() const
```

[Разбор связанной реализации](symbols-0453.md#sym-452177)

<a id="sym-452247"></a>

## FOpenExrHeaderReader::GetDataWindow

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 121 · prototype

```
UE_API FIntPoint FOpenExrHeaderReader::GetDataWindow() const
```

[Разбор связанной реализации](symbols-0453.md#sym-452178)

<a id="sym-452248"></a>

## FOpenExrHeaderReader::GetFrameRate

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 122 · prototype

```
UE_API FFrameRate FOpenExrHeaderReader::GetFrameRate(const FFrameRate & DefaultValue) const
```

[Разбор связанной реализации](symbols-0453.md#sym-452179)

<a id="sym-452249"></a>

## FOpenExrHeaderReader::GetUncompressedSize

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 123 · prototype

```
UE_API int64 FOpenExrHeaderReader::GetUncompressedSize() const
```

[Разбор связанной реализации](symbols-0453.md#sym-452180)

<a id="sym-452250"></a>

## FOpenExrHeaderReader::GetUncompressedMipSize

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 124 · prototype

```
UE_API int64 FOpenExrHeaderReader::GetUncompressedMipSize(int32 InMipLevel) const
```

[Разбор связанной реализации](symbols-0453.md#sym-452181)

<a id="sym-452251"></a>

## FOpenExrHeaderReader::GetNumChannels

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 125 · prototype

```
UE_API int32 FOpenExrHeaderReader::GetNumChannels() const
```

[Разбор связанной реализации](symbols-0453.md#sym-452182)

<a id="sym-452252"></a>

## FOpenExrHeaderReader::GetPixelSize

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 126 · prototype

```
UE_API int32 FOpenExrHeaderReader::GetPixelSize() const
```

[Разбор связанной реализации](symbols-0453.md#sym-452183)

<a id="sym-452253"></a>

## FOpenExrHeaderReader::ContainsMips

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 127 · prototype

```
UE_API bool FOpenExrHeaderReader::ContainsMips() const
```

[Разбор связанной реализации](symbols-0453.md#sym-452184)

<a id="sym-452254"></a>

## FOpenExrHeaderReader::GetNumMipLevels

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 128 · prototype

```
UE_API int32 FOpenExrHeaderReader::GetNumMipLevels() const
```

[Разбор связанной реализации](symbols-0453.md#sym-452185)

<a id="sym-452255"></a>

## FOpenExrHeaderReader::CalculateNumMipLevels

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 129 · prototype

```
UE_API int32 FOpenExrHeaderReader::CalculateNumMipLevels(const FIntPoint & NumTiles) const
```

[Разбор связанной реализации](symbols-0453.md#sym-452186)

<a id="sym-452256"></a>

## FOpenExrHeaderReader::IsOptimizedForGpu

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 132 · prototype

```
UE_API bool FOpenExrHeaderReader::IsOptimizedForGpu() const
```

[Разбор связанной реализации](symbols-0453.md#sym-452187)

Комментарий исходника

```
Determines if Gpu reader can be utilized.
```

<a id="sym-452257"></a>

## FOpenExrHeaderReader::GetTileSize

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 135 · prototype

```
UE_API bool FOpenExrHeaderReader::GetTileSize(FIntPoint & OutTileSize) const
```

[Разбор связанной реализации](symbols-0453.md#sym-452188)

Комментарий исходника

```
Gets tile dimensions. Returns false if image has no tiles.
```

<a id="sym-452258"></a>

## FOpenExrHeaderReader::HasInputFile

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 137 · prototype

```
UE_API bool FOpenExrHeaderReader::HasInputFile() const
```

[Разбор связанной реализации](symbols-0453.md#sym-452189)

<a id="sym-452259"></a>

## FOpenExrHeaderReader::GetIntAttribute

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 147 · prototype

```
UE_API bool FOpenExrHeaderReader::GetIntAttribute(const FString & Name,int32 & Value)
```

[Разбор связанной реализации](symbols-0453.md#sym-452191)

Комментарий исходника

```
Get an attribute from the image.

@param Name		Name of attribute.
@param Value		Will be set to the value of the attribute if the attribute is found.
				Will NOT be set if the attribute is not found.
@return			True if the attribute was found, false otherwise.
```

<a id="sym-452260"></a>

## FOpenExrHeaderReader::GetChannelNames

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 154 · prototype

```
UE_API void FOpenExrHeaderReader::GetChannelNames(TArray<FString> & OutChannelNames) const
```

[Разбор связанной реализации](symbols-0453.md#sym-452190)

Комментарий исходника

```
Get the names of all channels in the file.

@param OutChannelNames Will contain all channel names (e.g., "R", "G", "B", "Zdepth.Z").
```

<a id="sym-452261"></a>

## FBaseOutputFile::FBaseOutputFile

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 174 · prototype

```
UE_API FBaseOutputFile::FBaseOutputFile(const FIntPoint & DisplayWindowMin,const FIntPoint & DisplayWindowMax,const FIntPoint & DataWindowMin,const FIntPoint & DataWindowMax)
```

[Разбор связанной реализации](symbols-0453.md#sym-452150)

Комментарий исходника

```
Constructor.

@param DisplayWindowMin		Normally (0, 0).
@param DisplayWindowMax		Normally (width - 1, height - 1).
@param DataWindowMin			Normally (0, 0).
@param DataWindowMax			Normally (width - 1, height - 1).
```

<a id="sym-452262"></a>

## FBaseOutputFile::~FBaseOutputFile

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 183 · prototype

```
UE_API FBaseOutputFile::~FBaseOutputFile()
```

[Разбор связанной реализации](symbols-0453.md#sym-452151)

Комментарий исходника

```
Destructor.
```

<a id="sym-452263"></a>

## FBaseOutputFile::AddIntAttribute

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 192 · prototype

```
UE_API void FBaseOutputFile::AddIntAttribute(const FString & Name,int32 Value)
```

[Разбор связанной реализации](symbols-0453.md#sym-452152)

Комментарий исходника

```
Call this to add an attribute to the EXR file.
This MUST be called before CreateOutputFile.

@param Name		Name for this attribute.
@param Value		Value for this attribute.
```

<a id="sym-452264"></a>

## FBaseOutputFile::GetNumberOfMipLevels

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 197 · function

```
int32 FBaseOutputFile::GetNumberOfMipLevels()
```

AST · строки 197–197

```
197 Возвращает 0
```

<a id="sym-452265"></a>

## FTiledRgbaOutputFile::FTiledRgbaOutputFile

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 224 · prototype

```
UE_API FTiledRgbaOutputFile::FTiledRgbaOutputFile(const FIntPoint & DisplayWindowMin,const FIntPoint & DisplayWindowMax,const FIntPoint & DataWindowMin,const FIntPoint & DataWindowMax)
```

[Разбор связанной реализации](symbols-0453.md#sym-452153)

Комментарий исходника

```
Constructor.

@param DisplayWindowMin		Normally (0, 0).
@param DisplayWindowMax		Normally (width - 1, height - 1).
@param DataWindowMin			Normally (0, 0).
@param DataWindowMax			Normally (width - 1, height - 1).
```

<a id="sym-452266"></a>

## FTiledRgbaOutputFile::CreateOutputFile

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 239 · prototype

```
UE_API void FTiledRgbaOutputFile::CreateOutputFile(const FString & FilePath,int32 TileWidth,int32 TileHeight,int32 NumChannels,bool bIsMipsEnabled)
```

[Разбор связанной реализации](symbols-0453.md#sym-452154)

Комментарий исходника

```
Call this after adding any attributes BUT before doing anything else.

@param FilePath			Filename to save to.
@param TileWidth			Width of a tile.
@param TileHeight		Height of a tile.
@param NumChannels		Number of channels out write out.
@param bIsMipsEnabled	True to enable mip mapping.
```

<a id="sym-452267"></a>

## FTiledRgbaOutputFile::SetFrameBuffer

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 248 · prototype

```
UE_API void FTiledRgbaOutputFile::SetFrameBuffer(void * Buffer,const FIntPoint & Stride)
```

[Разбор связанной реализации](symbols-0453.md#sym-452156)

Комментарий исходника

```
Call this prior to WriteTile to set where the data is coming from.

@param Buffer		Source of data.
@param Stride		A pixels location is calculated by Buffer + x * StrideX + y * StrideY.
```

<a id="sym-452268"></a>

## FTiledRgbaOutputFile::WriteTile

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 257 · prototype

```
UE_API void FTiledRgbaOutputFile::WriteTile(int32 TileX,int32 TileY,int32 MipLevel)
```

[Разбор связанной реализации](symbols-0453.md#sym-452157)

Комментарий исходника

```
Call this to write data to a specific tile.

@param TileX			X coordinate of tile.
@param TileY			Y coordinate of tile.
@param MipLevel		Mipmap level of tile.
```

<a id="sym-452269"></a>

## FTiledRgbaOutputFile::GetNumberOfMipLevels

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 260 · prototype

```
UE_API int32 FTiledRgbaOutputFile::GetNumberOfMipLevels()
```

[Разбор связанной реализации](symbols-0453.md#sym-452155)

Комментарий исходника

```
~ FBaseOutputFile interface.
```

<a id="sym-452270"></a>

## FTiledOutputFile::FTiledOutputFile

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 283 · prototype

```
UE_API FTiledOutputFile::FTiledOutputFile(const FIntPoint & DisplayWindowMin,const FIntPoint & DisplayWindowMax,const FIntPoint & DataWindowMin,const FIntPoint & DataWindowMax,bool bInIsTiled=true)
```

[Разбор связанной реализации](symbols-0453.md#sym-452158)

Комментарий исходника

```
Constructor.

@param DisplayWindowMin		Normally (0, 0).
@param DisplayWindowMax		Normally (width - 1, height - 1).
@param DataWindowMin			Normally (0, 0).
@param DataWindowMax			Normally (width - 1, height - 1).
@param bInIsTiled			True if you want tiles.
```

<a id="sym-452271"></a>

## FTiledOutputFile::~FTiledOutputFile

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 293 · prototype

```
UE_API FTiledOutputFile::~FTiledOutputFile()
```

[Разбор связанной реализации](symbols-0453.md#sym-452159)

Комментарий исходника

```
Destructor.
```

<a id="sym-452272"></a>

## FTiledOutputFile::AddChannel

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 300 · prototype

```
UE_API void FTiledOutputFile::AddChannel(const FString & Name)
```

[Разбор связанной реализации](symbols-0453.md#sym-452160)

Комментарий исходника

```
Call this before CreateOutputFile for each channel in the image.

@param Name		Name of channel (e.g. R, G, B, or A).
```

<a id="sym-452273"></a>

## FTiledOutputFile::CreateOutputFile

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 311 · prototype

```
UE_API void FTiledOutputFile::CreateOutputFile(const FString & FilePath,int32 TileWidth,int32 TileHeight,bool bIsMipsEnabled,int32 NumThreads)
```

[Разбор связанной реализации](symbols-0453.md#sym-452161)

Комментарий исходника

```
Call this after adding any attributes or channels BUT before doing anything else.

@param FilePath			Filename to save to.
@param TileWidth			Width of a tile.
@param TileHeight		Height of a tile.
@param bIsMipsEnabled	True to enable mip mapping.
@param NumThreads		Number of threads for EXR to use.
```

<a id="sym-452274"></a>

## FTiledOutputFile::GetMipWidth

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 317 · prototype

```
UE_API int32 FTiledOutputFile::GetMipWidth(int32 MipLevel)
```

[Разбор связанной реализации](symbols-0453.md#sym-452168)

Комментарий исходника

```
Get the width of a mip level.
```

<a id="sym-452275"></a>

## FTiledOutputFile::GetMipHeight

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 322 · prototype

```
UE_API int32 FTiledOutputFile::GetMipHeight(int32 MipLevel)
```

[Разбор связанной реализации](symbols-0453.md#sym-452169)

Комментарий исходника

```
Get the height of a mip level.
```

<a id="sym-452276"></a>

## FTiledOutputFile::GetNumXTiles

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 327 · prototype

```
UE_API int32 FTiledOutputFile::GetNumXTiles(int32 MipLevel)
```

[Разбор связанной реализации](symbols-0453.md#sym-452170)

Комментарий исходника

```
Get number of horizontal tiles for a mip level.
```

<a id="sym-452277"></a>

## FTiledOutputFile::GetNumYTiles

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 332 · prototype

```
UE_API int32 FTiledOutputFile::GetNumYTiles(int32 MipLevel)
```

[Разбор связанной реализации](symbols-0453.md#sym-452171)

Комментарий исходника

```
Get number of vertical tiles for a mip level.
```

<a id="sym-452278"></a>

## FTiledOutputFile::AddFrameBufferChannel

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 341 · prototype

```
UE_API void FTiledOutputFile::AddFrameBufferChannel(const FString & Name,void * Base,const FIntPoint & Stride)
```

[Разбор связанной реализации](symbols-0453.md#sym-452162)

Комментарий исходника

```
Call this before SetFrameBuffer for each channel in the frame buffer.

@param Name			Name of channel (e.g. R, G, B, or A).
@param Base			Address of the start of the data.
@param Stride		A pixels location is calculated by Base + x * StrideX + y * StrideY.
```

<a id="sym-452279"></a>

## FTiledOutputFile::UpdateFrameBufferChannel

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 351 · prototype

```
UE_API void FTiledOutputFile::UpdateFrameBufferChannel(const FString & Name,void * Base,const FIntPoint & Stride)
```

[Разбор связанной реализации](symbols-0453.md#sym-452163)

Комментарий исходника

```
Call this to change a channel in the frame buffer.

@param Name			Name of channel (e.g. R, G, B, or A).
@param Base			Address of the start of the data.
@param Stride		A pixels location is calculated by Base + x * StrideX + y * StrideY.
```

<a id="sym-452280"></a>

## FTiledOutputFile::SetFrameBuffer

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 360 · prototype

```
UE_API void FTiledOutputFile::SetFrameBuffer()
```

[Разбор связанной реализации](symbols-0453.md#sym-452164)

Комментарий исходника

```
Call this prior to WriteTile to set where the data is coming from.

@param Buffer		Source of data.
@param Stride		A pixels location is calculated by Buffer + x * StrideX + y * StrideY.
```

<a id="sym-452281"></a>

## FTiledOutputFile::WriteTile

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 370 · prototype

```
UE_API void FTiledOutputFile::WriteTile(int32 TileX,int32 TileY,int32 MipLevel)
```

[Разбор связанной реализации](symbols-0453.md#sym-452165)

Комментарий исходника

```
Call this to write data to a specific tile.
If tiles are not enabled then this just writes out the whole image.

@param TileX			X coordinate of tile.
@param TileY			Y coordinate of tile.
@param MipLevel		Mipmap level of tile.
```

<a id="sym-452282"></a>

## FTiledOutputFile::WriteTiles

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 382 · prototype

```
UE_API void FTiledOutputFile::WriteTiles(int32 TileX1,int32 TileX2,int32 TileY1,int32 TileY2,int32 MipLevel)
```

[Разбор связанной реализации](symbols-0453.md#sym-452166)

Комментарий исходника

```
Call this to write data to some tiles.
If tiles are not enabled then this just writes out the whole image.

@param TileX1		X coordinate of first tile.
@param TileX2		X coordinate of last tile.
@param TileY1		Y coordinate of first tile.
@param TileY2		Y coordinate of last tile.
@param MipLevel		Mipmap level of tile.
```

<a id="sym-452283"></a>

## FTiledOutputFile::GetNumberOfMipLevels

Plugins/Media/ImgMedia/Source/OpenExrWrapper/Public/OpenExrWrapper.h, строка 385 · prototype

```
UE_API int32 FTiledOutputFile::GetNumberOfMipLevels()
```

[Разбор связанной реализации](symbols-0453.md#sym-452167)

Комментарий исходника

```
~ FBaseOutputFile interface.
```

<a id="sym-452284"></a>

## ULinearTimecodeComponent::ProcessAudio

Plugins/Media/LinearTimecode/Source/LinearTimecode/Private/LinearTimecodeComponent.cpp, строка 13 · function

```
void ULinearTimecodeComponent::ProcessAudio(TSharedPtr<FMediaAudioSampleQueue,ESPMode::ThreadSafe> InSampleQueue)
```

AST · строки 13–33

```
15 Записывает в DropTimecode.bNewFrame значение 0
16 Объявляет — TSharedPtr<IMediaAudioSample, ESPMode::ThreadSafe> AudioSample;
18 Цикл с условием — while (SampleQueue->Dequeue(AudioSample))
20   Вызывает check(AudioSample.IsValid())
22   Объявляет — MediaAudioSampleReader SampleReader(AudioSample);
23   Объявляет — float Sample;
24   Цикл с условием — while (SampleReader.GetSample(Sample))
26     Если (TimecodeDecoder->Sample(Sample, DropTimecode))
28       Записывает в DropTimecode.bNewFrame значение true
29       Вызывает OnTimecodeChange.Broadcast(DropTimecode)
```

<a id="sym-452285"></a>

## ULinearTimecodeComponent::ULinearTimecodeComponent

Plugins/Media/LinearTimecode/Source/LinearTimecode/Private/LinearTimecodeComponent.cpp, строка 38 · function

```
ULinearTimecodeComponent::ULinearTimecodeComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 38–43

```
39 Инициализирует — : Super(ObjectInitializer) , TimecodeDecoder(MakeShared<class FLinearTimecodeDecoder, ESPMode::ThreadSafe>())
42 Записывает в PrimaryComponentTick.bCanEverTick значение true
```

<a id="sym-452286"></a>

## ULinearTimecodeComponent::UpdatePlayer

Plugins/Media/LinearTimecode/Source/LinearTimecode/Private/LinearTimecodeComponent.cpp, строка 48 · function

```
void ULinearTimecodeComponent::UpdatePlayer()
```

AST · строки 48–72

```
50 Если (MediaPlayer == nullptr)
52   Вызывает SampleQueue.Reset()
53   Завершает вызов без значения
56 Объявляет — TSharedRef<FMediaPlayerFacade, ESPMode::ThreadSafe> PlayerFacade = MediaPlayer->GetPlayerFacade();
58 Если (PlayerFacade != CurrentPlayerFacade)
62   Записывает в SampleQueue значение MakeShared<FMediaAudioSampleQueue, ESPMode::ThreadSafe>()
63   Вызывает PlayerFacade->AddAudioSampleSink(SampleQueue.ToSharedRef())
64   Записывает в CurrentPlayerFacade значение PlayerFacade
68 Если (SampleQueue.IsValid())
70   Вызывает ProcessAudio(SampleQueue)
```

<a id="sym-452287"></a>

## ULinearTimecodeComponent::TickComponent

Plugins/Media/LinearTimecode/Source/LinearTimecode/Private/LinearTimecodeComponent.cpp, строка 77 · function

```
void ULinearTimecodeComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 77–81

```
79 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
80 Вызывает UpdatePlayer()
```

<a id="sym-452288"></a>

## ULinearTimecodeComponent::Activate

Plugins/Media/LinearTimecode/Source/LinearTimecode/Private/LinearTimecodeComponent.cpp, строка 86 · function

```
void ULinearTimecodeComponent::Activate(bool bReset)
```

AST · строки 86–94

```
88 Если (bReset || ShouldActivate())
90   Вызывает SetComponentTickEnabled(true)
93 Вызывает Super::Activate(bReset)
```

<a id="sym-452289"></a>

## ULinearTimecodeComponent::Deactivate

Plugins/Media/LinearTimecode/Source/LinearTimecode/Private/LinearTimecodeComponent.cpp, строка 96 · function

```
void ULinearTimecodeComponent::Deactivate()
```

AST · строки 96–104

```
98 Если (!ShouldActivate())
100   Вызывает SetComponentTickEnabled(false)
103 Вызывает Super::Deactivate()
```

<a id="sym-452290"></a>

## ULinearTimecodeComponent::GetDropTimeCodeFrameNumber

Plugins/Media/LinearTimecode/Source/LinearTimecode/Private/LinearTimecodeComponent.cpp, строка 106 · function

```
void ULinearTimecodeComponent::GetDropTimeCodeFrameNumber(const FDropTimecode & Timecode,int32 & FrameNumber)
```

AST · строки 106–112

```
108 Объявляет — int32 NumMinutes = Timecode.Timecode.Hours * 60 + Timecode.Timecode.Minutes;
109 Объявляет — int32 NumFrames = (Timecode.Timecode.Hours * 3600 + Timecode.Timecode.Minutes * 60 + Timecode.Timecode.Seconds) * Timecode.FrameRate + Timecode.Timecode.Frames;
110 Обновляет NumFrames операцией -= с (Timecode.Timecode.bDropFrameFormat) ? 2 * (NumMinutes - (NumMinutes / 10)) : 0
111 Записывает в FrameNumber значение NumFrames
```

<a id="sym-452291"></a>

## ULinearTimecodeComponent::GetDropFrameNumber

Plugins/Media/LinearTimecode/Source/LinearTimecode/Private/LinearTimecodeComponent.cpp, строка 114 · function

```
int32 ULinearTimecodeComponent::GetDropFrameNumber() const
```

AST · строки 114–119

```
116 Объявляет — int32 FrameNumber;
117 Вызывает GetDropTimeCodeFrameNumber(DropTimecode, FrameNumber)
118 Возвращает FrameNumber
```

<a id="sym-452292"></a>

## ULinearTimecodeComponent::FrameRateToFrameDelta

Plugins/Media/LinearTimecode/Source/LinearTimecode/Private/LinearTimecodeComponent.cpp, строка 121 · function

```
double ULinearTimecodeComponent::FrameRateToFrameDelta(int32 InFrameRate,int32 InDrop)
```

AST · строки 121–124

```
123 Возвращает static_cast<double>(InFrameRate * 1000) / (InDrop ? 1001 : 1000)
```

<a id="sym-452293"></a>

## ULinearTimecodeComponent::SetDropTimecodeFrameNumber

Plugins/Media/LinearTimecode/Source/LinearTimecode/Private/LinearTimecodeComponent.cpp, строка 126 · function

```
void ULinearTimecodeComponent::SetDropTimecodeFrameNumber(const FDropTimecode & Timecode,int32 InFrame,FDropTimecode & OutTimecode)
```

AST · строки 126–151

```
128 Записывает в OutTimecode значение Timecode
129 Объявляет — int32 FrameNum = InFrame;
131 Если (Timecode.Timecode.bDropFrameFormat)
133   Объявляет — double FrameRate = FrameRateToFrameDelta(Timecode.FrameRate, Timecode.Timecode.bDropFrameFormat);
134   Объявляет — int32 TenMinutes = static_cast<int32>(60 * FrameRate * 10);
135   Объявляет — int32 OneMinute = static_cast<int32>(60 * FrameRate);
137   Объявляет — int32 LotsOfTenMinutes = FrameNum / TenMinutes;
138   Объявляет — int32 RemainderOfTenMinute = FrameNum % TenMinutes;
140   Записывает в RemainderOfTenMinute значение (RemainderOfTenMinute < 0) ? 0 : RemainderOfTenMinute
141   Обновляет FrameNum операцией += с 18 * LotsOfTenMinutes + 2 * ((RemainderOfTenMinute - 2) / OneMinute)
144 Записывает в OutTimecode.Timecode.Frames значение FrameNum % Timecode.FrameRate
145 Обновляет FrameNum операцией /= с Timecode.FrameRate
146 Записывает в OutTimecode.Timecode.Seconds значение FrameNum % 60
147 Обновляет FrameNum операцией /= с 60
148 Записывает в OutTimecode.Timecode.Minutes значение FrameNum % 60
149 Обновляет FrameNum операцией /= с 60
150 Записывает в OutTimecode.Timecode.Hours значение FrameNum % 24
```

<a id="sym-452294"></a>

## UDropTimecodeToStringConversion::Conv_DropTimecodeToString

Plugins/Media/LinearTimecode/Source/LinearTimecode/Private/LinearTimecodeComponent.cpp, строка 155 · function

```
FString UDropTimecodeToStringConversion::Conv_DropTimecodeToString(const FDropTimecode & InTimecode)
```

Возвращает результат InTimecode.Timecode.ToString с аргументами false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает InTimecode.Timecode.ToString(false)
```

<a id="sym-452295"></a>

## FLinearTimecodeDecoderHelpers::ValidateTimecode

Plugins/Media/LinearTimecode/Source/LinearTimecode/Private/LinearTimecodeDecoder.cpp, строка 8 · function

```
bool FLinearTimecodeDecoderHelpers::ValidateTimecode(const FDropTimecode & InTimecode)
```

AST · строки 8–31

```
10 Если ((InTimecode.Timecode.Hours < 0) || (InTimecode.Timecode.Hours > 23))
12   Возвращает false
15 Если ((InTimecode.Timecode.Minutes < 0) || (InTimecode.Timecode.Minutes > 59))
17   Возвращает false
20 Если ((InTimecode.Timecode.Seconds < 0) || (InTimecode.Timecode.Seconds > 59))
22   Возвращает false
25 Если ((InTimecode.Timecode.Frames < 0) || (InTimecode.Timecode.Frames > 29))
27   Возвращает false
30 Возвращает true
```

<a id="sym-452296"></a>

## FLinearTimecodeDecoder::FLinearTimecodeDecoder

Plugins/Media/LinearTimecode/Source/LinearTimecode/Private/LinearTimecodeDecoder.cpp, строка 37 · function

```
FLinearTimecodeDecoder::FLinearTimecodeDecoder()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает Reset()
```

<a id="sym-452297"></a>

## FLinearTimecodeDecoder::DecodeBitStream

Plugins/Media/LinearTimecode/Source/LinearTimecode/Private/LinearTimecodeDecoder.cpp, строка 42 · function

```
void FLinearTimecodeDecoder::DecodeBitStream(uint16 * InBitStream,EDecodePattern * InDecodePattern,int32 InForward,FDropTimecode & OutTimeCode)
```

AST · строки 42–99

```
44 Вызывает FMemory::Memset(&OutTimeCode, 0, sizeof(FDropTimecode))
45 Записывает в OutTimeCode.bRunningForward значение InForward != 0
47 Объявляет — auto DecodeBits = [InBitStream](EDecodePattern* inDecodePatern) { return (InBitStream[inDecodePatern->Index] & inDecodePatern->Mask) ? inDecodePatern->Addition : 0; };
52 Цикл с условием — while (InDecodePattern->Type != EDecodePattern::EDecodeType::End)
54   Выбор ветви — switch (InDecodePattern->Type)
56     Ветка EDecodePattern::EDecodeType::Hours
57       Обновляет OutTimeCode.Timecode.Hours операцией += с DecodeBits(InDecodePattern)
58       Выходит из ближайшего цикла или switch — break;
59     Ветка EDecodePattern::EDecodeType::Minutes
60       Обновляет OutTimeCode.Timecode.Minutes операцией += с DecodeBits(InDecodePattern)
61       Выходит из ближайшего цикла или switch — break;
62     Ветка EDecodePattern::EDecodeType::Seconds
63       Обновляет OutTimeCode.Timecode.Seconds операцией += с DecodeBits(InDecodePattern)
64       Выходит из ближайшего цикла или switch — break;
65     Ветка EDecodePattern::EDecodeType::Frames
66       Обновляет OutTimeCode.Timecode.Frames операцией += с DecodeBits(InDecodePattern)
67       Выходит из ближайшего цикла или switch — break;
68     Ветка EDecodePattern::EDecodeType::DropFrame
69       Записывает в OutTimeCode.Timecode.bDropFrameFormat значение (InBitStream[InDecodePattern->Index] & InDecodePattern->Mask) != 0
70       Выходит из ближайшего цикла или switch — break;
71     Ветка EDecodePattern::EDecodeType::ColorFrame
72       Записывает в OutTimeCode.bColorFraming значение (InBitStream[InDecodePattern->Index] & InDecodePattern->Mask) != 0
73       Выходит из ближайшего цикла или switch — break;
74     Ветка EDecodePattern::EDecodeType::FrameRate
75       Если (InForward)
77         Если (FrameMax < OutTimeCode.Timecode.Frames)
79           Записывает в FrameMax значение OutTimeCode.Timecode.Frames
81         Если (FrameMax > OutTimeCode.Timecode.Frames)
83           Записывает в FrameRate значение FrameMax
85         Записывает в OutTimeCode.FrameRate значение FrameRate
87       Иначе
89         Если (FrameMax < OutTimeCode.Timecode.Frames && FrameRate < OutTimeCode.Timecode.Frames)
91           Записывает в FrameRate значение OutTimeCode.Timecode.Frames
93         Записывает в FrameMax значение OutTimeCode.Timecode.Frames
95       Записывает в OutTimeCode.FrameRate значение FrameRate
97   Операция — ++InDecodePattern
```

<a id="sym-452298"></a>

## FLinearTimecodeDecoder::DecodeBitStream::__anon7d1d80c30102

Plugins/Media/LinearTimecode/Source/LinearTimecode/Private/LinearTimecodeDecoder.cpp, строка 48 · function

```
FLinearTimecodeDecoder::DecodeBitStream::__anon7d1d80c30102(EDecodePattern* inDecodePatern)
```

Лямбда AST · строки 48–50

```
47 Захват лямбды — [InBitStream]
49 Возвращает (InBitStream[inDecodePatern->Index] & inDecodePatern->Mask) ? inDecodePatern->Addition : 0
```

<a id="sym-452299"></a>

## FLinearTimecodeDecoder::ShiftAndInsert

Plugins/Media/LinearTimecode/Source/LinearTimecode/Private/LinearTimecodeDecoder.cpp, строка 181 · function

```
void FLinearTimecodeDecoder::ShiftAndInsert(uint16 * InBitStream,bool InBit) const
```

AST · строки 181–189

```
183 Записывает в InBitStream[0] значение (InBitStream[0] << 1) + ((InBitStream[1] & 0x8000) ? 1 : 0)
184 Записывает в InBitStream[1] значение (InBitStream[1] << 1) + ((InBitStream[2] & 0x8000) ? 1 : 0)
185 Записывает в InBitStream[2] значение (InBitStream[2] << 1) + ((InBitStream[3] & 0x8000) ? 1 : 0)
186 Записывает в InBitStream[3] значение (InBitStream[3] << 1) + ((InBitStream[4] & 0x8000) ? 1 : 0)
187 Записывает в InBitStream[4] значение (InBitStream[4] << 1) + ((InBitStream[5] & 0x8000) ? 1 : 0)
188 Записывает в InBitStream[5] значение (InBitStream[5] << 1) + (InBit ? 1 : 0)
```

<a id="sym-452300"></a>

## FLinearTimecodeDecoder::HasCompleteFrame

Plugins/Media/LinearTimecode/Source/LinearTimecode/Private/LinearTimecodeDecoder.cpp, строка 191 · function

```
bool FLinearTimecodeDecoder::HasCompleteFrame(uint16 * InBitStream) const
```

AST · строки 191–195

```
193 Возвращает ((InBitStream[0] == 0x3ffd) && (InBitStream[5] == 0x3ffd)) || ((InBitStream[0] == 0xbffc) && (InBitStream[5] == 0xbffc))
```

<a id="sym-452301"></a>

## FLinearTimecodeDecoder::DecodeFrame

Plugins/Media/LinearTimecode/Source/LinearTimecode/Private/LinearTimecodeDecoder.cpp, строка 197 · function

```
bool FLinearTimecodeDecoder::DecodeFrame(uint16 * InBitStream,FDropTimecode & OutTimeCode)
```

AST · строки 197–219

```
199 Объявляет — constexpr uint16 Preamble = FLinearTimecodeDecoderHelpers::Preamble;
200 Объявляет — constexpr uint16 PreambleReversed = FLinearTimecodeDecoderHelpers::PreambleReversed;
203 Если (InBitStream[0] == Preamble && InBitStream[5] == Preamble)
206   Вызывает DecodeBitStream(InBitStream+1, ForwardPattern, 1, OutTimeCode)
207   Возвращает FLinearTimecodeDecoderHelpers::ValidateTimecode(OutTimeCode)
211 Если (InBitStream[0] == PreambleReversed && InBitStream[5] == PreambleReversed)
214   Вызывает DecodeBitStream(InBitStream, BackwardPattern, 0, OutTimeCode)
215   Возвращает FLinearTimecodeDecoderHelpers::ValidateTimecode(OutTimeCode)
218 Возвращает false
```

<a id="sym-452302"></a>

## FLinearTimecodeDecoder::Reset

Plugins/Media/LinearTimecode/Source/LinearTimecode/Private/LinearTimecodeDecoder.cpp, строка 221 · function

```
void FLinearTimecodeDecoder::Reset(void)
```

AST · строки 221–237

```
223 Записывает в Center значение 0.0f
224 Записывает в bCurrent значение false
226 Записывает в bFlip значение false
227 Записывает в Clock значение 0
228 Записывает в Cycles значение 0
230 Записывает в FrameMax значение 0
231 Записывает в FrameRate значение 0
233 Вызывает FMemory::Memset(TimecodeBits, 0, sizeof(TimecodeBits))
235 Записывает в MinSamplesPerEdge значение 1
236 Записывает в MaxSamplesPerEdge значение INT_MAX
```

<a id="sym-452303"></a>

## FLinearTimecodeDecoder::AdjustCycles

Plugins/Media/LinearTimecode/Source/LinearTimecode/Private/LinearTimecodeDecoder.cpp, строка 239 · function

```
int32 FLinearTimecodeDecoder::AdjustCycles(int32 InClock) const
```

AST · строки 239–242

```
241 Возвращает (Cycles + InClock * 4) / 5
```

<a id="sym-452304"></a>

## FLinearTimecodeDecoder::Sample

Plugins/Media/LinearTimecode/Source/LinearTimecode/Private/LinearTimecodeDecoder.cpp, строка 244 · function

```
bool FLinearTimecodeDecoder::Sample(float InSample,FDropTimecode & OutTimeCode)
```

AST · строки 244–290

```
246 Операция — ++Clock
248 Если ((!bCurrent && InSample > Center) || (bCurrent && InSample < Center))
250   Записывает в bCurrent значение !bCurrent
252   Если ((Clock < MinSamplesPerEdge) || (Clock > MaxSamplesPerEdge))
254     Записывает в Clock значение 0
255     Возвращает false
258   Если (bFlip)
262     Записывает в bFlip значение false
263     Записывает в Cycles значение AdjustCycles(Clock)
264     Записывает в Clock значение 0
266   Иначе
268     Если (Clock < (3 * Cycles) / 4)
273       Вызывает ShiftAndInsert(TimecodeBits, true)
274       Записывает в bFlip значение true
276     Иначе
280       Вызывает ShiftAndInsert(TimecodeBits, false)
281       Записывает в Cycles значение AdjustCycles(Clock)
282       Записывает в Clock значение 0
285     Возвращает DecodeFrame(TimecodeBits, OutTimeCode)
289 Возвращает false
```

<a id="sym-452305"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/LinearTimecode/Source/LinearTimecode/Private/LinearTimecodePlugin.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogLinearTimecode)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-452306"></a>

## MediaAudioSampleReader::MediaAudioSampleReader

Plugins/Media/LinearTimecode/Source/LinearTimecode/Private/MediaAudioSampleReader.h, строка 12 · function

```
MediaAudioSampleReader::MediaAudioSampleReader(TSharedPtr<IMediaAudioSample,ESPMode::ThreadSafe> & InAudioFrame)
```

AST · строки 12–19

```
13 Инициализирует — : AudioFrame(InAudioFrame)
15 Записывает в SampleFormat значение AudioFrame->GetFormat()
16 Записывает в SampleStream значение reinterpret_cast<const uint8*>(AudioFrame->GetBuffer())
17 Записывает в SampleStep значение AudioFrame->GetChannels() * GetSampleSize(SampleFormat)
18 Записывает в SampleEnd значение SampleStream + AudioFrame->GetFrames() * SampleStep
```

<a id="sym-452307"></a>

## MediaAudioSampleReader::GetSample

Plugins/Media/LinearTimecode/Source/LinearTimecode/Private/MediaAudioSampleReader.h, строка 25 · function

```
bool MediaAudioSampleReader::GetSample(float & OutFloat)
```

AST · строки 25–56

```
27 Если (SampleStream == SampleEnd)
29   Возвращает false
31 Выбор ветви — switch (SampleFormat)
33   Ветка EMediaAudioSampleFormat::Double
34     Записывает в OutFloat значение static_cast<float>(*reinterpret_cast<const double*>(SampleStream))
35     Обновляет SampleStream операцией += с SampleStep
36     Возвращает true
37   Ветка EMediaAudioSampleFormat::Float
38     Записывает в OutFloat значение *reinterpret_cast<const float*>(SampleStream)
39     Обновляет SampleStream операцией += с SampleStep
40     Возвращает true
41   Ветка EMediaAudioSampleFormat::Int32
42     Записывает в OutFloat значение static_cast<float>(*reinterpret_cast<const int32*>(SampleStream) / 2147483647.0)
43     Обновляет SampleStream операцией += с SampleStep
44     Возвращает true
45   Ветка EMediaAudioSampleFormat::Int16
46     Записывает в OutFloat значение static_cast<float>(*reinterpret_cast<const int16*>(SampleStream) / 32767.0f)
47     Обновляет SampleStream операцией += с SampleStep
48     Возвращает true
49   Ветка EMediaAudioSampleFormat::Int8
50     Записывает в OutFloat значение static_cast<float>(*reinterpret_cast<const int8*>(SampleStream) / 127.0f)
51     Обновляет SampleStream операцией += с SampleStep
52     Возвращает true
54 Записывает в OutFloat значение 0.0f
55 Возвращает false
```

<a id="sym-452308"></a>

## MediaAudioSampleReader::GetSampleStep

Plugins/Media/LinearTimecode/Source/LinearTimecode/Private/MediaAudioSampleReader.h, строка 58 · function

```
int32 MediaAudioSampleReader::GetSampleStep() const
```

AST · строки 58–58

```
58 Возвращает SampleStep
```

<a id="sym-452309"></a>

## MediaAudioSampleReader::GetCurrentSampleStream

Plugins/Media/LinearTimecode/Source/LinearTimecode/Private/MediaAudioSampleReader.h, строка 59 · function

```
const uint8 * const MediaAudioSampleReader::GetCurrentSampleStream() const
```

AST · строки 59–59

```
59 Возвращает SampleStream
```

<a id="sym-452310"></a>

## MediaAudioSampleReader::GetSampleSize

Plugins/Media/LinearTimecode/Source/LinearTimecode/Private/MediaAudioSampleReader.h, строка 63 · function

```
int MediaAudioSampleReader::GetSampleSize(EMediaAudioSampleFormat inFormat)
```

AST · строки 63–78

```
65 Выбор ветви — switch (inFormat)
67   Ветка EMediaAudioSampleFormat::Double
68     Возвращает 8
69   Ветка EMediaAudioSampleFormat::Float
70   Ветка EMediaAudioSampleFormat::Int32
71     Возвращает 4
72   Ветка EMediaAudioSampleFormat::Int16
73     Возвращает 2
74   Ветка EMediaAudioSampleFormat::Int8
75     Возвращает 1
77 Возвращает 0
```

<a id="sym-452311"></a>

## FDropTimecode::GENERATED_USTRUCT_BODY

Plugins/Media/LinearTimecode/Source/LinearTimecode/Public/DropTimecode.h, строка 14 · prototype

```
FDropTimecode::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-452312"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Media/LinearTimecode/Source/LinearTimecode/Public/LinearTimecodeComponent.h, строка 21 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnTimecodeChange,const FDropTimecode &,Timecode)
```

Явное объявление · строки 21–21

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTimecodeChange,const FDropTimecode &,Timecode). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-452313"></a>

## ULinearTimecodeComponent::FrameRateToFrameDelta

Plugins/Media/LinearTimecode/Source/LinearTimecode/Public/LinearTimecodeComponent.h, строка 41 · prototype

```
double ULinearTimecodeComponent::FrameRateToFrameDelta(int32 InFrameRate,int32 InDrop)
```

[Разбор связанной реализации](symbols-0453.md#sym-452292)

<a id="sym-452314"></a>

## ULinearTimecodeComponent::GetDropFrameNumber

Plugins/Media/LinearTimecode/Source/LinearTimecode/Public/LinearTimecodeComponent.h, строка 48 · prototype

```
int32 ULinearTimecodeComponent::GetDropFrameNumber() const
```

[Разбор связанной реализации](symbols-0453.md#sym-452291)

Комментарий исходника

```
Get the Frame Number
@return Frame Number
```

<a id="sym-452315"></a>

## ULinearTimecodeComponent::GetDropTimeCodeFrameNumber

Plugins/Media/LinearTimecode/Source/LinearTimecode/Public/LinearTimecodeComponent.h, строка 55 · prototype

```
void ULinearTimecodeComponent::GetDropTimeCodeFrameNumber(const FDropTimecode & Timecode,int32 & FrameNumber)
```

[Разбор связанной реализации](symbols-0453.md#sym-452290)

Комментарий исходника

```
Convert a drop timecode into a frame number
@param Timecode - Used to access the framerate, and drop flag
@param FrameNumber - returned calculated frame number
```

<a id="sym-452316"></a>

## ULinearTimecodeComponent::SetDropTimecodeFrameNumber

Plugins/Media/LinearTimecode/Source/LinearTimecode/Public/LinearTimecodeComponent.h, строка 63 · prototype

```
void ULinearTimecodeComponent::SetDropTimecodeFrameNumber(const FDropTimecode & Timecode,int32 FrameNumber,FDropTimecode & OutTimecode)
```

[Разбор связанной реализации](symbols-0453.md#sym-452293)

Комментарий исходника

```
Convert frame number into a drop timecode
@param Timecode - used to access the framerate, and drop flag
@param FrameNumber - Frame number to set in the returned timecode
@param OutTimecode - Returned drop timecode
```

<a id="sym-452317"></a>

## ULinearTimecodeComponent::UpdatePlayer

Plugins/Media/LinearTimecode/Source/LinearTimecode/Public/LinearTimecodeComponent.h, строка 70 · prototype

```
void ULinearTimecodeComponent::UpdatePlayer()
```

[Разбор связанной реализации](symbols-0453.md#sym-452286)

<a id="sym-452318"></a>

## ULinearTimecodeComponent::TickComponent

Plugins/Media/LinearTimecode/Source/LinearTimecode/Public/LinearTimecodeComponent.h, строка 74 · prototype

```
void ULinearTimecodeComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0453.md#sym-452287)

Комментарий исходника

```
~ UActorComponent interface
```

<a id="sym-452319"></a>

## ULinearTimecodeComponent::Activate

Plugins/Media/LinearTimecode/Source/LinearTimecode/Public/LinearTimecodeComponent.h, строка 78 · prototype

```
void ULinearTimecodeComponent::Activate(bool bReset=false)
```

[Разбор связанной реализации](symbols-0453.md#sym-452288)

Комментарий исходника

```
~ USceneComponent interface
```

<a id="sym-452320"></a>

## ULinearTimecodeComponent::Deactivate

Plugins/Media/LinearTimecode/Source/LinearTimecode/Public/LinearTimecodeComponent.h, строка 79 · prototype

```
void ULinearTimecodeComponent::Deactivate()
```

[Разбор связанной реализации](symbols-0453.md#sym-452289)

<a id="sym-452321"></a>

## ULinearTimecodeComponent::ProcessAudio

Plugins/Media/LinearTimecode/Source/LinearTimecode/Public/LinearTimecodeComponent.h, строка 82 · prototype

```
void ULinearTimecodeComponent::ProcessAudio(TSharedPtr<FMediaAudioSampleQueue,ESPMode::ThreadSafe> SampleQueue)
```

[Разбор связанной реализации](symbols-0453.md#sym-452284)

<a id="sym-452322"></a>

## UDropTimecodeToStringConversion::Conv_DropTimecodeToString

Plugins/Media/LinearTimecode/Source/LinearTimecode/Public/LinearTimecodeComponent.h, строка 105 · prototype

```
FString UDropTimecodeToStringConversion::Conv_DropTimecodeToString(const FDropTimecode & InTimecode)
```

[Разбор связанной реализации](symbols-0453.md#sym-452294)

Комментарий исходника

```
Convert a timecode structure into a string
```

<a id="sym-452323"></a>

## FLinearTimecodeDecoder::FLinearTimecodeDecoder

Plugins/Media/LinearTimecode/Source/LinearTimecode/Public/LinearTimecodeDecoder.h, строка 18 · prototype

```
FLinearTimecodeDecoder::FLinearTimecodeDecoder()
```

[Разбор связанной реализации](symbols-0453.md#sym-452296)

Комментарий исходника

```
TimeCode structure used by reader
```

<a id="sym-452324"></a>

## FLinearTimecodeDecoder::Reset

Plugins/Media/LinearTimecode/Source/LinearTimecode/Public/LinearTimecodeDecoder.h, строка 22 · prototype

```
void FLinearTimecodeDecoder::Reset(void)
```

[Разбор связанной реализации](symbols-0453.md#sym-452302)

Комментарий исходника

```
Flush internal state of timecode reader
```

<a id="sym-452325"></a>

## FLinearTimecodeDecoder::Sample

Plugins/Media/LinearTimecode/Source/LinearTimecode/Public/LinearTimecodeDecoder.h, строка 29 · prototype

```
bool FLinearTimecodeDecoder::Sample(float InSample,FDropTimecode & OutTimeCode)
```

[Разбор связанной реализации](symbols-0453.md#sym-452304)

Комментарий исходника

```
Analyze a single sample, looking for a time code pattern
@param InSample - single normalized sample, 1.0 to -1.0 
@param OutTimeCode - returned timecode to this point, untouched if not end of sequence sample
@return true if sample was last in a timecode frame
```

<a id="sym-452326"></a>

## FLinearTimecodeDecoder::ShiftAndInsert

Plugins/Media/LinearTimecode/Source/LinearTimecode/Public/LinearTimecodeDecoder.h, строка 54 · prototype

```
void FLinearTimecodeDecoder::ShiftAndInsert(uint16 * InBitStream,bool InBit) const
```

[Разбор связанной реализации](symbols-0453.md#sym-452299)

Комментарий исходника

```
Add bit to decoded stream.
```

<a id="sym-452327"></a>

## FLinearTimecodeDecoder::DecodeBitStream

Plugins/Media/LinearTimecode/Source/LinearTimecode/Public/LinearTimecodeDecoder.h, строка 56 · prototype

```
void FLinearTimecodeDecoder::DecodeBitStream(uint16 * InBitStream,EDecodePattern * InDecodePatern,int32 InForward,FDropTimecode & OutTimeCode)
```

[Разбор связанной реализации](symbols-0453.md#sym-452297)

<a id="sym-452328"></a>

## FLinearTimecodeDecoder::HasCompleteFrame

Plugins/Media/LinearTimecode/Source/LinearTimecode/Public/LinearTimecodeDecoder.h, строка 57 · prototype

```
bool FLinearTimecodeDecoder::HasCompleteFrame(uint16 * InBitStream) const
```

[Разбор связанной реализации](symbols-0453.md#sym-452300)

<a id="sym-452329"></a>

## FLinearTimecodeDecoder::DecodeFrame

Plugins/Media/LinearTimecode/Source/LinearTimecode/Public/LinearTimecodeDecoder.h, строка 58 · prototype

```
bool FLinearTimecodeDecoder::DecodeFrame(uint16 * InBitStream,FDropTimecode & OutTimeCode)
```

[Разбор связанной реализации](symbols-0453.md#sym-452301)

<a id="sym-452330"></a>

## FLinearTimecodeDecoder::AdjustCycles

Plugins/Media/LinearTimecode/Source/LinearTimecode/Public/LinearTimecodeDecoder.h, строка 61 · prototype

```
int32 FLinearTimecodeDecoder::AdjustCycles(int32 InClock) const
```

[Разбор связанной реализации](symbols-0453.md#sym-452303)

Комментарий исходника

```
Tries to calculate the number of clocks per bit
```

<a id="sym-452331"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/LinearTimecode/Source/LinearTimecode/Public/LinearTimecodePlugin.h, строка 6 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLinearTimecode,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-452332"></a>

## FVideoDecoderOutputMJPEGElectra::~FVideoDecoderOutputMJPEGElectra

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 36 · function

```
FVideoDecoderOutputMJPEGElectra::~FVideoDecoderOutputMJPEGElectra()
```

AST · строки 36–38

```
37 Пустое тело функции.
```

<a id="sym-452333"></a>

## FVideoDecoderOutputMJPEGElectra::GetPTS

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 40 · function

```
FTimespan FVideoDecoderOutputMJPEGElectra::GetPTS() const
```

AST · строки 40–43

```
42 Возвращает PTS
```

<a id="sym-452334"></a>

## FVideoDecoderOutputMJPEGElectra::GetUserValue

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 44 · function

```
uint64 FVideoDecoderOutputMJPEGElectra::GetUserValue() const
```

AST · строки 44–47

```
46 Возвращает UserValue
```

<a id="sym-452335"></a>

## FVideoDecoderOutputMJPEGElectra::GetOutputType

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 49 · function

```
EOutputType FVideoDecoderOutputMJPEGElectra::GetOutputType() const
```

AST · строки 49–52

```
51 Возвращает EOutputType::Output
```

<a id="sym-452336"></a>

## FVideoDecoderOutputMJPEGElectra::GetWidth

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 54 · function

```
int32 FVideoDecoderOutputMJPEGElectra::GetWidth() const
```

AST · строки 54–57

```
56 Возвращает Width - Crop.Left - Crop.Right
```

<a id="sym-452337"></a>

## FVideoDecoderOutputMJPEGElectra::GetHeight

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 58 · function

```
int32 FVideoDecoderOutputMJPEGElectra::GetHeight() const
```

AST · строки 58–61

```
60 Возвращает Height - Crop.Top - Crop.Bottom
```

<a id="sym-452338"></a>

## FVideoDecoderOutputMJPEGElectra::GetDecodedWidth

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 62 · function

```
int32 FVideoDecoderOutputMJPEGElectra::GetDecodedWidth() const
```

AST · строки 62–65

```
64 Возвращает Width
```

<a id="sym-452339"></a>

## FVideoDecoderOutputMJPEGElectra::GetDecodedHeight

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 66 · function

```
int32 FVideoDecoderOutputMJPEGElectra::GetDecodedHeight() const
```

AST · строки 66–69

```
68 Возвращает Height
```

<a id="sym-452340"></a>

## FVideoDecoderOutputMJPEGElectra::GetCropValues

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 70 · function

```
FElectraVideoDecoderOutputCropValues FVideoDecoderOutputMJPEGElectra::GetCropValues() const
```

AST · строки 70–73

```
72 Возвращает Crop
```

<a id="sym-452341"></a>

## FVideoDecoderOutputMJPEGElectra::GetAspectRatioW

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 74 · function

```
int32 FVideoDecoderOutputMJPEGElectra::GetAspectRatioW() const
```

AST · строки 74–77

```
76 Возвращает AspectW
```

<a id="sym-452342"></a>

## FVideoDecoderOutputMJPEGElectra::GetAspectRatioH

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 78 · function

```
int32 FVideoDecoderOutputMJPEGElectra::GetAspectRatioH() const
```

AST · строки 78–81

```
80 Возвращает AspectH
```

<a id="sym-452343"></a>

## FVideoDecoderOutputMJPEGElectra::GetFrameRateNumerator

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 82 · function

```
int32 FVideoDecoderOutputMJPEGElectra::GetFrameRateNumerator() const
```

AST · строки 82–85

```
84 Возвращает FrameRateN
```

<a id="sym-452344"></a>

## FVideoDecoderOutputMJPEGElectra::GetFrameRateDenominator

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 86 · function

```
int32 FVideoDecoderOutputMJPEGElectra::GetFrameRateDenominator() const
```

AST · строки 86–89

```
88 Возвращает FrameRateD
```

<a id="sym-452345"></a>

## FVideoDecoderOutputMJPEGElectra::GetNumberOfBits

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 90 · function

```
int32 FVideoDecoderOutputMJPEGElectra::GetNumberOfBits() const
```

AST · строки 90–93

```
92 Возвращает NumBits
```

<a id="sym-452346"></a>

## FVideoDecoderOutputMJPEGElectra::GetExtraValues

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 94 · function

```
void FVideoDecoderOutputMJPEGElectra::GetExtraValues(TMap<FString,FVariant> & OutExtraValues) const
```

Выполняет присваивание OutExtraValues из ExtraValues. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 94–97

```
96 Записывает в OutExtraValues значение ExtraValues
```

<a id="sym-452347"></a>

## FVideoDecoderOutputMJPEGElectra::GetPlatformOutputHandle

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 98 · function

```
void * FVideoDecoderOutputMJPEGElectra::GetPlatformOutputHandle(EElectraDecoderPlatformOutputHandleType InTypeOfHandle) const
```

AST · строки 98–105

```
100 Если (InTypeOfHandle == EElectraDecoderPlatformOutputHandleType::ImageBuffers)
102   Возвращает static_cast<IElectraDecoderVideoOutputImageBuffers*>(const_cast<FVideoDecoderOutputMJPEGElectra*>(this))
104 Возвращает nullptr
```

<a id="sym-452348"></a>

## FVideoDecoderOutputMJPEGElectra::CopyPlatformImage

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 106 · function

```
IElectraDecoderVideoOutput::EImageCopyResult FVideoDecoderOutputMJPEGElectra::CopyPlatformImage(IElectraDecoderVideoOutputCopyResources * InCopyResources) const
```

AST · строки 106–109

```
108 Возвращает IElectraDecoderVideoOutput::EImageCopyResult::NotSupported
```

<a id="sym-452349"></a>

## FVideoDecoderOutputMJPEGElectra::GetCodec4CC

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 112 · function

```
uint32 FVideoDecoderOutputMJPEGElectra::GetCodec4CC() const
```

AST · строки 112–115

```
114 Возвращает Codec4CC
```

<a id="sym-452350"></a>

## FVideoDecoderOutputMJPEGElectra::GetNumberOfBuffers

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 116 · function

```
int32 FVideoDecoderOutputMJPEGElectra::GetNumberOfBuffers() const
```

AST · строки 116–119

```
118 Возвращает NumBuffers
```

<a id="sym-452351"></a>

## FVideoDecoderOutputMJPEGElectra::GetBufferDataByIndex

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 120 · function

```
TSharedPtr<TArray64<uint8>,ESPMode::ThreadSafe> FVideoDecoderOutputMJPEGElectra::GetBufferDataByIndex(int32 InBufferIndex) const
```

AST · строки 120–131

```
122 Если (InBufferIndex == 0)
124   Возвращает Buffers[EBufferType::Buffer_Color].Buffer
126 Иначе
126   Если (InBufferIndex == 1)
128     Возвращает Buffers[EBufferType::Buffer_Alpha].Buffer
130 Возвращает nullptr
```

<a id="sym-452352"></a>

## FVideoDecoderOutputMJPEGElectra::GetBufferTextureByIndex

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 132 · function

```
void * FVideoDecoderOutputMJPEGElectra::GetBufferTextureByIndex(int32 InBufferIndex) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 132–135

```
134 Возвращает nullptr
```

<a id="sym-452353"></a>

## FVideoDecoderOutputMJPEGElectra::GetBufferTextureSyncByIndex

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 136 · function

```
bool FVideoDecoderOutputMJPEGElectra::GetBufferTextureSyncByIndex(int32 InBufferIndex,FElectraDecoderOutputSync & SyncObject) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 136–139

```
138 Возвращает false
```

<a id="sym-452354"></a>

## FVideoDecoderOutputMJPEGElectra::GetBufferFormatByIndex

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 141 · function

```
EPixelFormat FVideoDecoderOutputMJPEGElectra::GetBufferFormatByIndex(int32 InBufferIndex) const
```

AST · строки 141–152

```
143 Если (InBufferIndex == 0)
145   Возвращает Buffers[EBufferType::Buffer_Color].BufferFormat
147 Иначе
147   Если (InBufferIndex == 1)
149     Возвращает Buffers[EBufferType::Buffer_Alpha].BufferFormat
151 Возвращает EPixelFormat::PF_Unknown
```

<a id="sym-452355"></a>

## FVideoDecoderOutputMJPEGElectra::GetBufferEncodingByIndex

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 153 · function

```
EElectraTextureSamplePixelEncoding FVideoDecoderOutputMJPEGElectra::GetBufferEncodingByIndex(int32 InBufferIndex) const
```

AST · строки 153–164

```
155 Если (InBufferIndex == 0)
157   Возвращает Buffers[EBufferType::Buffer_Color].BufferEncoding
159 Иначе
159   Если (InBufferIndex == 1)
161     Возвращает Buffers[EBufferType::Buffer_Alpha].BufferEncoding
163 Возвращает EElectraTextureSamplePixelEncoding::Native
```

<a id="sym-452356"></a>

## FVideoDecoderOutputMJPEGElectra::GetBufferPitchByIndex

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 165 · function

```
int32 FVideoDecoderOutputMJPEGElectra::GetBufferPitchByIndex(int32 InBufferIndex) const
```

AST · строки 165–176

```
167 Если (InBufferIndex == 0)
169   Возвращает Buffers[EBufferType::Buffer_Color].Pitch
171 Иначе
171   Если (InBufferIndex == 1)
173     Возвращает Buffers[EBufferType::Buffer_Alpha].Pitch
175 Возвращает 0
```

<a id="sym-452357"></a>

## FVideoDecoderMJPEGElectra::GetConfigurationOptions

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 215 · function

```
void FVideoDecoderMJPEGElectra::GetConfigurationOptions(TMap<FString,FVariant> & OutOptions)
```

AST · строки 215–219

```
217 Вызывает OutOptions.Emplace(IElectraDecoderFeature::MinimumNumberOfOutputFrames, FVariant((int32)5))
218 Вызывает OutOptions.Emplace(IElectraDecoderFeature::IsAdaptive, FVariant(true))
```

<a id="sym-452358"></a>

## FVideoDecoderMJPEGElectra::FVideoDecoderMJPEGElectra

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 221 · prototype

```
FVideoDecoderMJPEGElectra::FVideoDecoderMJPEGElectra(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0453.md#sym-452387)

<a id="sym-452359"></a>

## FVideoDecoderMJPEGElectra::~FVideoDecoderMJPEGElectra

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 222 · prototype

```
FVideoDecoderMJPEGElectra::~FVideoDecoderMJPEGElectra()
```

[Разбор связанной реализации](symbols-0453.md#sym-452388)

<a id="sym-452360"></a>

## FVideoDecoderMJPEGElectra::GetType

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 224 · function

```
IElectraDecoder::EType FVideoDecoderMJPEGElectra::GetType() const
```

AST · строки 224–227

```
226 Возвращает IElectraDecoder::EType::Video
```

<a id="sym-452361"></a>

## FVideoDecoderMJPEGElectra::GetFeatures

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 229 · prototype

```
void FVideoDecoderMJPEGElectra::GetFeatures(TMap<FString,FVariant> & OutFeatures) const
```

[Разбор связанной реализации](symbols-0453.md#sym-452389)

<a id="sym-452362"></a>

## FVideoDecoderMJPEGElectra::GetError

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 231 · prototype

```
FError FVideoDecoderMJPEGElectra::GetError() const
```

[Разбор связанной реализации](symbols-0453.md#sym-452390)

<a id="sym-452363"></a>

## FVideoDecoderMJPEGElectra::Close

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 233 · prototype

```
void FVideoDecoderMJPEGElectra::Close()
```

[Разбор связанной реализации](symbols-0453.md#sym-452392)

<a id="sym-452364"></a>

## FVideoDecoderMJPEGElectra::IsCompatibleWith

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 234 · prototype

```
IElectraDecoder::ECSDCompatibility FVideoDecoderMJPEGElectra::IsCompatibleWith(const TMap<FString,FVariant> & CSDAndAdditionalOptions)
```

[Разбор связанной реализации](symbols-0453.md#sym-452393)

<a id="sym-452365"></a>

## FVideoDecoderMJPEGElectra::ResetToCleanStart

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 235 · prototype

```
bool FVideoDecoderMJPEGElectra::ResetToCleanStart()
```

[Разбор связанной реализации](symbols-0453.md#sym-452394)

<a id="sym-452366"></a>

## FVideoDecoderMJPEGElectra::DecodeAccessUnit

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 237 · prototype

```
EDecoderError FVideoDecoderMJPEGElectra::DecodeAccessUnit(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0453.md#sym-452395)

<a id="sym-452367"></a>

## FVideoDecoderMJPEGElectra::SendEndOfData

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 238 · prototype

```
EDecoderError FVideoDecoderMJPEGElectra::SendEndOfData()
```

[Разбор связанной реализации](symbols-0453.md#sym-452396)

<a id="sym-452368"></a>

## FVideoDecoderMJPEGElectra::Flush

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 239 · prototype

```
EDecoderError FVideoDecoderMJPEGElectra::Flush()
```

[Разбор связанной реализации](symbols-0453.md#sym-452397)

<a id="sym-452369"></a>

## FVideoDecoderMJPEGElectra::HaveOutput

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 240 · prototype

```
EOutputStatus FVideoDecoderMJPEGElectra::HaveOutput()
```

[Разбор связанной реализации](symbols-0453.md#sym-452398)

<a id="sym-452370"></a>

## FVideoDecoderMJPEGElectra::GetOutput

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 241 · prototype

```
TSharedPtr<IElectraDecoderOutput,ESPMode::ThreadSafe> FVideoDecoderMJPEGElectra::GetOutput()
```

[Разбор связанной реализации](symbols-0453.md#sym-452399)

<a id="sym-452371"></a>

## FVideoDecoderMJPEGElectra::CreateBitstreamProcessor

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 243 · function

```
TSharedPtr<IElectraDecoderBitstreamProcessor,ESPMode::ThreadSafe> FVideoDecoderMJPEGElectra::CreateBitstreamProcessor()
```

Возвращает результат FElectraDecoderBitstreamProcessorDefault::Create без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–244

```
244 Возвращает FElectraDecoderBitstreamProcessorDefault::Create()
```

<a id="sym-452372"></a>

## FVideoDecoderMJPEGElectra::Suspend

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 246 · function

```
void FVideoDecoderMJPEGElectra::Suspend()
```

AST · строки 246–247

```
247 Пустое тело функции.
```

<a id="sym-452373"></a>

## FVideoDecoderMJPEGElectra::Resume

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 248 · function

```
void FVideoDecoderMJPEGElectra::Resume()
```

AST · строки 248–249

```
249 Пустое тело функции.
```

<a id="sym-452374"></a>

## FVideoDecoderMJPEGElectra::PostError

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 252 · prototype

```
bool FVideoDecoderMJPEGElectra::PostError(int32 ApiReturnValue,FString Message,int32 Code)
```

[Разбор связанной реализации](symbols-0453.md#sym-452391)

<a id="sym-452375"></a>

## FMJPEGVideoDecoderElectraFactory::~FMJPEGVideoDecoderElectraFactory

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 276 · function

```
FMJPEGVideoDecoderElectraFactory::~FMJPEGVideoDecoderElectraFactory()
```

AST · строки 276–277

```
277 Пустое тело функции.
```

<a id="sym-452376"></a>

## FMJPEGVideoDecoderElectraFactory::GetListOfFactories

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 279 · function

```
void FMJPEGVideoDecoderElectraFactory::GetListOfFactories(TArray<TWeakPtr<IElectraCodecFactory,ESPMode::ThreadSafe>> & OutCodecFactories)
```

AST · строки 279–282

```
281 Вызывает OutCodecFactories.Add(AsShared())
```

<a id="sym-452377"></a>

## FMJPEGVideoDecoderElectraFactory::GetConfigurationOptions

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 284 · function

```
void FMJPEGVideoDecoderElectraFactory::GetConfigurationOptions(TMap<FString,FVariant> & OutOptions) const
```

Передаёт управление FVideoDecoderMJPEGElectra::GetConfigurationOptions с аргументами OutOptions. Сам вызов записан как отдельная инструкция.

AST · строки 284–287

```
286 Вызывает FVideoDecoderMJPEGElectra::GetConfigurationOptions(OutOptions)
```

<a id="sym-452378"></a>

## FMJPEGVideoDecoderElectraFactory::SupportsDecoding

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 289 · function

```
int32 FMJPEGVideoDecoderElectraFactory::SupportsDecoding(TMap<FString,FVariant> & OutFormatInfo,const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions) const
```

AST · строки 289–316

```
291 Если (InCodecFormat.Type != Electra::FCodecTypeFormat::EType::Video || !InCodecFormat.Properties.IsType<Electra::FCodecTypeFormat::FVideo>())
293   Возвращает 0
295 Выбор ветви — switch(InCodecFormat.FourCC)
297   Ветка ElectraDecodersUtil::Make4CC('j','p','e','g')
299     Если (InCodecFormat.HumanReadableFormatInfo.IsEmpty())
301       Вызывает OutFormatInfo.Emplace(IElectraDecoderFormatInfo::HumanReadableFormatName, FVariant(FString(TEXT("MotionJPEG"))))
303     Иначе
305       Вызывает OutFormatInfo.Emplace(IElectraDecoderFormatInfo::HumanReadableFormatName, InCodecFormat.HumanReadableFormatInfo)
307     Вызывает OutFormatInfo.Emplace(IElectraDecoderFormatInfo::IsEveryFrameKeyframe, FVariant(true))
308     Возвращает 1
310   Ветка default
312     Выходит из ближайшего цикла или switch — break;
315 Возвращает 0
```

<a id="sym-452379"></a>

## FMJPEGVideoDecoderElectraFactory::CreateDecoder

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 318 · function

```
TSharedPtr<IElectraDecoder,ESPMode::ThreadSafe> FMJPEGVideoDecoderElectraFactory::CreateDecoder(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 318–321

```
320 Возвращает InCodecFormat.Properties.IsType<Electra::FCodecTypeFormat::FVideo>() ? MakeShared<FVideoDecoderMJPEGElectra, ESPMode::ThreadSafe>(InCodecFormat, InAdditionalOptions) : TSharedPtr<IElectraDecoder, ESPMode::ThreadSafe>()
```

<a id="sym-452380"></a>

## FMJPEGVideoDecoderElectraFactory::GetProviderInformation

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 324 · function

```
const IProviderInformation & FMJPEGVideoDecoderElectraFactory::GetProviderInformation() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 324–325

```
325 Возвращает *this
```

<a id="sym-452381"></a>

## FMJPEGVideoDecoderElectraFactory::GetName

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 326 · function

```
FString FMJPEGVideoDecoderElectraFactory::GetName() const
```

AST · строки 326–327

```
327 Возвращает FString(TEXT("ImageUtils"))
```

<a id="sym-452382"></a>

## FMJPEGVideoDecoderElectraFactory::GetVersion

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 328 · function

```
FString FMJPEGVideoDecoderElectraFactory::GetVersion() const
```

AST · строки 328–329

```
329 Возвращает (FString())
```

<a id="sym-452383"></a>

## FMJPEGVideoDecoderElectraFactory::GetImplementation

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 330 · function

```
FString FMJPEGVideoDecoderElectraFactory::GetImplementation() const
```

AST · строки 330–331

```
331 Возвращает (FString())
```

<a id="sym-452384"></a>

## FMJPEGVideoDecoderElectraFactory::GetVendor

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 332 · function

```
FString FMJPEGVideoDecoderElectraFactory::GetVendor() const
```

AST · строки 332–333

```
333 Возвращает (FString())
```

<a id="sym-452385"></a>

## FElectraMediaMJPEGDecoder::Startup

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 343 · function

```
void FElectraMediaMJPEGDecoder::Startup()
```

AST · строки 343–353

```
346 Вызывает FModuleManager::Get().LoadModule(TEXT("ElectraCodecFactory"))
349 Вызывает check(!FMJPEGVideoDecoderElectraFactory::Self.IsValid())
350 Записывает в FMJPEGVideoDecoderElectraFactory::Self значение MakeShared<FMJPEGVideoDecoderElectraFactory, ESPMode::ThreadSafe>()
352 Вызывает IModularFeatures::Get().RegisterModularFeature(IElectraCodecFactoryModule::GetModularFeatureName(), FMJPEGVideoDecoderElectraFactory::Self.Get())
```

<a id="sym-452386"></a>

## FElectraMediaMJPEGDecoder::Shutdown

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 355 · function

```
void FElectraMediaMJPEGDecoder::Shutdown()
```

AST · строки 355–359

```
357 Вызывает IModularFeatures::Get().UnregisterModularFeature(IElectraCodecFactoryModule::GetModularFeatureName(), FMJPEGVideoDecoderElectraFactory::Self.Get())
358 Вызывает FMJPEGVideoDecoderElectraFactory::Self.Reset()
```

<a id="sym-452387"></a>

## FVideoDecoderMJPEGElectra::FVideoDecoderMJPEGElectra

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 365 · function

```
FVideoDecoderMJPEGElectra::FVideoDecoderMJPEGElectra(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST с фрагментами · строки 365–374

```
366 Инициализирует — : InitialCodecFormat(InCodecFormat) , InitialCreationOptions(InAdditionalOptions)
369 Объявляет — const Electra::FCodecTypeFormat::FVideo& vid(InitialCodecFormat.Properties.Get<Electra::FCodecTypeFormat::FVideo>());
370 Записывает в DisplayWidth значение (int32) vid.Width
371 Записывает в DisplayHeight значение (int32) vid.Height
372 Записывает в AspectW значение (int32) vid.AspectRatioW
373 Записывает в AspectH значение (int32) vid.AspectRatioH
```

<a id="sym-452388"></a>

## FVideoDecoderMJPEGElectra::~FVideoDecoderMJPEGElectra

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 376 · function

```
FVideoDecoderMJPEGElectra::~FVideoDecoderMJPEGElectra()
```

AST · строки 376–382

```
379 Вызывает check(LastError.Code == ERRCODE_INTERNAL_ALREADY_CLOSED)
381 Вызывает Close()
```

<a id="sym-452389"></a>

## FVideoDecoderMJPEGElectra::GetFeatures

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 384 · function

```
void FVideoDecoderMJPEGElectra::GetFeatures(TMap<FString,FVariant> & OutFeatures) const
```

Передаёт управление GetConfigurationOptions с аргументами OutFeatures. Сам вызов записан как отдельная инструкция.

AST · строки 384–387

```
386 Вызывает GetConfigurationOptions(OutFeatures)
```

<a id="sym-452390"></a>

## FVideoDecoderMJPEGElectra::GetError

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 389 · function

```
IElectraDecoder::FError FVideoDecoderMJPEGElectra::GetError() const
```

AST · строки 389–392

```
391 Возвращает LastError
```

<a id="sym-452391"></a>

## FVideoDecoderMJPEGElectra::PostError

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 394 · function

```
bool FVideoDecoderMJPEGElectra::PostError(int32 ApiReturnValue,FString Message,int32 Code)
```

AST · строки 394–400

```
396 Записывает в LastError.Code значение Code
397 Записывает в LastError.SdkCode значение ApiReturnValue
398 Записывает в LastError.Message значение MoveTemp(Message)
399 Возвращает false
```

<a id="sym-452392"></a>

## FVideoDecoderMJPEGElectra::Close

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 402 · function

```
void FVideoDecoderMJPEGElectra::Close()
```

AST · строки 402–407

```
404 Вызывает ResetToCleanStart()
406 Вызывает PostError(0, TEXT("Already closed"), ERRCODE_INTERNAL_ALREADY_CLOSED)
```

<a id="sym-452393"></a>

## FVideoDecoderMJPEGElectra::IsCompatibleWith

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 409 · function

```
IElectraDecoder::ECSDCompatibility FVideoDecoderMJPEGElectra::IsCompatibleWith(const TMap<FString,FVariant> & CSDAndAdditionalOptions)
```

AST · строки 409–412

```
411 Возвращает IElectraDecoder::ECSDCompatibility::Compatible
```

<a id="sym-452394"></a>

## FVideoDecoderMJPEGElectra::ResetToCleanStart

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 414 · function

```
bool FVideoDecoderMJPEGElectra::ResetToCleanStart()
```

AST · строки 414–419

```
416 Записывает в bFlushPending значение false
417 Вызывает CurrentOutput.Reset()
418 Возвращает true
```

<a id="sym-452395"></a>

## FVideoDecoderMJPEGElectra::DecodeAccessUnit

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 422 · function

```
IElectraDecoder::EDecoderError FVideoDecoderMJPEGElectra::DecodeAccessUnit(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 422–491

```
425 Если (LastError.IsSet())
427   Возвращает IElectraDecoder::EDecoderError::Error
431 Если (bFlushPending)
433   Возвращает IElectraDecoder::EDecoderError::EndOfData
438 Если (CurrentOutput.IsValid())
440   Возвращает IElectraDecoder::EDecoderError::NoBuffer
444 Если (InInputAccessUnit.Data && InInputAccessUnit.DataSize)
446   Объявляет — FImage Image;
447   Если (!FImageUtils::DecompressImage(InInputAccessUnit.Data, InInputAccessUnit.DataSize, Image))
449     Вызывает PostError(0, TEXT("JPEG decoding failed"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
450     Возвращает IElectraDecoder::EDecoderError::Error
452   Если (Image.Format != ERawImageFormat::BGRA8)
454     Вызывает PostError(0, TEXT("Decoded JPEG image is not BGRA"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
455     Возвращает IElectraDecoder::EDecoderError::Error
458   Объявляет — int32 DecodedWidth = Image.SizeX;
459   Объявляет — int32 DecodedHeight = Image.SizeY;
461   Объявляет — TSharedPtr<FVideoDecoderOutputMJPEGElectra, ESPMode::ThreadSafe> NewOutput = MakeShared<FVideoDecoderOutputMJPEGElectra>();
462   Записывает в NewOutput->PTS значение InInputAccessUnit.PTS
463   Записывает в NewOutput->UserValue значение InInputAccessUnit.UserValue
465   Записывает в NewOutput->Width значение DecodedWidth
466   Записывает в NewOutput->Height значение DecodedHeight
467   Записывает в NewOutput->Crop.Right значение DecodedWidth > DisplayWidth ? DecodedWidth - DisplayWidth : 0
468   Записывает в NewOutput->Crop.Bottom значение DecodedHeight > DisplayHeight ? DecodedHeight - DisplayHeight : 0
469   Если (AspectW && AspectH)
471     Записывает в NewOutput->AspectW значение AspectW
472     Записывает в NewOutput->AspectH значение AspectH
475   Записывает в NewOutput->NumBits значение 8
477   Записывает в NewOutput->NumBuffers значение 1
478   Объявляет — TSharedPtr<TArray64<uint8>, ESPMode::ThreadSafe> Buf = MakeShareable(new TArray64<uint8>());
479   Записывает в *Buf значение MoveTemp(Image.RawData)
480   Записывает в NewOutput->Buffers[0].Buffer значение MoveTemp(Buf)
481   Записывает в NewOutput->Buffers[0].BufferFormat значение EPixelFormat::PF_B8G8R8A8
482   Записывает в NewOutput->Buffers[0].BufferEncoding значение EElectraTextureSamplePixelEncoding::Native
483   Записывает в NewOutput->Buffers[0].Pitch значение DecodedWidth * 4
484   Записывает в NewOutput->Codec4CC значение InitialCodecFormat.FourCC
485   Вызывает NewOutput->ExtraValues.Emplace(TEXT("codec"), FVariant(TEXT("mjpg")))
486   Вызывает NewOutput->ExtraValues.Emplace(TEXT("codec_4cc"), FVariant(InitialCodecFormat.FourCC))
488   Записывает в CurrentOutput значение MoveTemp(NewOutput)
490 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-452396"></a>

## FVideoDecoderMJPEGElectra::SendEndOfData

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 493 · function

```
IElectraDecoder::EDecoderError FVideoDecoderMJPEGElectra::SendEndOfData()
```

AST · строки 493–507

```
496 Если (LastError.IsSet())
498   Возвращает IElectraDecoder::EDecoderError::Error
501 Если (bFlushPending)
503   Возвращает IElectraDecoder::EDecoderError::EndOfData
505 Записывает в bFlushPending значение true
506 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-452397"></a>

## FVideoDecoderMJPEGElectra::Flush

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 509 · function

```
IElectraDecoder::EDecoderError FVideoDecoderMJPEGElectra::Flush()
```

AST · строки 509–518

```
512 Если (LastError.IsSet())
514   Возвращает IElectraDecoder::EDecoderError::Error
516 Вызывает ResetToCleanStart()
517 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-452398"></a>

## FVideoDecoderMJPEGElectra::HaveOutput

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 520 · function

```
IElectraDecoder::EOutputStatus FVideoDecoderMJPEGElectra::HaveOutput()
```

AST · строки 520–539

```
523 Если (LastError.IsSet())
525   Возвращает IElectraDecoder::EOutputStatus::Error
528 Если (CurrentOutput.IsValid())
530   Возвращает IElectraDecoder::EOutputStatus::Available
533 Если (bFlushPending)
535   Записывает в bFlushPending значение false
536   Возвращает IElectraDecoder::EOutputStatus::EndOfData
538 Возвращает IElectraDecoder::EOutputStatus::NeedInput
```

<a id="sym-452399"></a>

## FVideoDecoderMJPEGElectra::GetOutput

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.cpp, строка 541 · function

```
TSharedPtr<IElectraDecoderOutput,ESPMode::ThreadSafe> FVideoDecoderMJPEGElectra::GetOutput()
```

AST · строки 541–546

```
543 Объявляет — TSharedPtr<IElectraDecoderOutput, ESPMode::ThreadSafe> Out = CurrentOutput;
544 Вызывает CurrentOutput.Reset()
545 Возвращает Out
```

<a id="sym-452400"></a>

## FElectraMediaMJPEGDecoder::Startup

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.h, строка 9 · prototype

```
void FElectraMediaMJPEGDecoder::Startup()
```

[Разбор связанной реализации](symbols-0453.md#sym-452385)

<a id="sym-452401"></a>

## FElectraMediaMJPEGDecoder::Shutdown

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoder/ElectraMediaMJPEGDecoder.h, строка 10 · prototype

```
void FElectraMediaMJPEGDecoder::Shutdown()
```

[Разбор связанной реализации](symbols-0453.md#sym-452386)

<a id="sym-452402"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoderElectraModule.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogMJPEGElectraDecoder)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-452403"></a>

## FMJPEGElectraDecoderModule::StartupModule

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoderElectraModule.cpp, строка 14 · function

```
void FMJPEGElectraDecoderModule::StartupModule()
```

Передаёт управление FElectraMediaMJPEGDecoder::Startup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает FElectraMediaMJPEGDecoder::Startup()
```

<a id="sym-452404"></a>

## FMJPEGElectraDecoderModule::ShutdownModule

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoderElectraModule.cpp, строка 19 · function

```
void FMJPEGElectraDecoderModule::ShutdownModule()
```

Передаёт управление FElectraMediaMJPEGDecoder::Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает FElectraMediaMJPEGDecoder::Shutdown()
```

<a id="sym-452405"></a>

## FMJPEGElectraDecoderModule::SupportsDynamicReloading

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoderElectraModule.cpp, строка 24 · function

```
bool FMJPEGElectraDecoderModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–28

```
27 Возвращает false
```

<a id="sym-452406"></a>

## IMPLEMENT_MODULE

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoderElectraModule.cpp, строка 31 · prototype

```
IMPLEMENT_MODULE(FMJPEGElectraDecoderModule,MJPEGDecoderElectra)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-452407"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/MJPEGDecoderElectra/Source/MJPEGDecoderElectra/Private/MJPEGDecoderElectraModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMJPEGElectraDecoder,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-452408"></a>

## MP4Boxes::FMP4BoxBase::GetBoxDataRAW

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4BoxBase.cpp, строка 9 · function

```
TArray<uint8> MP4Boxes::FMP4BoxBase::GetBoxDataRAW() const
```

Возвращает результат BoxInfo.GetBoxDataRAW без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает BoxInfo.GetBoxDataRAW()
```

<a id="sym-452409"></a>

## MP4Boxes::FMP4BoxBase::ProcessBoxChildrenRecursively

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4BoxBase.cpp, строка 14 · function

```
void MP4Boxes::FMP4BoxBase::ProcessBoxChildrenRecursively(MP4Utilities::FMP4AtomReader & InOutReader,const MP4Utilities::FMP4BoxInfo & InCurrentBoxInfo)
```

AST · строки 14–27

```
16 Объявляет — MP4Utilities::FMP4BoxInfo bi;
17 Цикл с условием — while(InOutReader.ParseIntoBoxInfo(bi, InCurrentBoxInfo.Offset + InCurrentBoxInfo.DataOffset + InOutReader.GetCurrentOffset()))
19   Объявляет — TSharedPtr<FMP4BoxBase, ESPMode::ThreadSafe> Child = FMP4BoxFactory::Get().Create(AsWeak(), bi);
20   Если (AddChildBox(Child) && !Child->IsLeafBox() && !Child->IsListOfEntries())
22     Объявляет — MP4Utilities::FMP4AtomReader ar(Child->BoxInfo.Data);
23     Вызывает Child->ProcessBoxChildrenRecursively(ar, Child->BoxInfo)
25   Вызывает InOutReader.SkipBytes(bi.Size - bi.DataOffset)
```

<a id="sym-452410"></a>

## MP4Boxes::FMP4BoxTreeParser::ParseBoxTreeInternal

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4BoxBase.cpp, строка 30 · function

```
bool MP4Boxes::FMP4BoxTreeParser::ParseBoxTreeInternal(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBox)
```

AST с фрагментами · строки 30–63

```
32 Записывает в BoxTree значение FMP4BoxFactory::Get().Create(InParent, InBox)
35 Если (BoxTree.IsValid() && !BoxTree->IsLeafBox() && !BoxTree->IsListOfEntries())
39   Объявляет — const TConstArrayView<uint8>& bd(BoxTree->GetBoxData());
40   Объявляет — const uint8* BoxData = bd.GetData();
41   Объявляет — int64 BoxBytesRemaining = bd.Num();
42   Объявляет — int64 NextBoxOffset = BoxTree->GetBoxFileOffset() + BoxTree->GetBoxDataOffset();
43   Цикл с условием — while(BoxBytesRemaining > 0)
45     Объявляет — MP4Utilities::FMP4AtomReader bh(MakeConstArrayView(BoxData, BoxBytesRemaining));
46     Объявляет — MP4Utilities::FMP4BoxInfo bi;
47     Если (!bh.ParseIntoBoxInfo(bi, NextBoxOffset))
49       Возвращает false
51     Объявляет — FMP4BoxTreeParser bp;
52     Если (!bp.ParseBoxTreeInternal(BoxTree, bi))
54       Возвращает false
56     Вызывает BoxTree->AddChildBox(MoveTemp(bp.BoxTree))
57     Обновляет BoxData операцией += с bi.Size
58     Обновляет BoxBytesRemaining операцией -= с bi.Size
59     Записывает в NextBoxOffset значение bi.Offset + bi.Size
62 Возвращает true
```

<a id="sym-452411"></a>

## MP4Boxes::FMP4BoxTreeParser::ParseBoxTree

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4BoxBase.cpp, строка 65 · function

```
bool MP4Boxes::FMP4BoxTreeParser::ParseBoxTree(const TSharedPtr<MP4Utilities::FMP4BoxInfo,ESPMode::ThreadSafe> & InRootBox)
```

AST · строки 65–74

```
67 Вызывает check(InRootBox.IsValid())
68 Объявляет — bool bOk = ParseBoxTreeInternal(nullptr, *InRootBox);
69 Если (bOk && BoxTree.IsValid())
71   Вызывает BoxTree->SetRootBoxData(InRootBox)
73 Возвращает bOk
```

<a id="sym-452412"></a>

## MP4Boxes::FMP4BoxFTYP::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 16 · function

```
void MP4Boxes::FMP4BoxFTYP::ParseIfRequired()
```

AST · строки 16–37

```
18 Если (Parsed.IsValid())
20   Завершает вызов без значения
22 Записывает в Parsed значение MakePimpl<FParsed>()
23 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
24 Объявляет — uint32 Major, Minor;
25 Вызывает ar.Read(Major)
26 Вызывает ar.Read(Minor)
27 Объявляет — int32 NumCompatibleBrands = ar.GetNumBytesRemaining() / sizeof(uint32);
28 Вызывает Parsed->Brands.SetNumUninitialized(1 + NumCompatibleBrands)
29 Записывает в Parsed->MinorVersion значение Minor
30 Записывает в Parsed->Brands[0] значение Major
31 Цикл — for(int32 i=0; i<NumCompatibleBrands; ++i)
33   Объявляет — uint32 Compatible;
34   Вызывает ar.Read(Compatible)
35   Записывает в Parsed->Brands[1 + i] значение Compatible
```

<a id="sym-452413"></a>

## MP4Boxes::FMP4BoxFTYP::GetMajorBrand

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 38 · function

```
uint32 MP4Boxes::FMP4BoxFTYP::GetMajorBrand()
```

AST · строки 38–42

```
40 Вызывает ParseIfRequired()
41 Возвращает Parsed->Brands[0]
```

<a id="sym-452414"></a>

## MP4Boxes::FMP4BoxFTYP::GetMinorVersion

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 43 · function

```
uint32 MP4Boxes::FMP4BoxFTYP::GetMinorVersion()
```

AST · строки 43–47

```
45 Вызывает ParseIfRequired()
46 Возвращает Parsed->MinorVersion
```

<a id="sym-452415"></a>

## MP4Boxes::FMP4BoxFTYP::GetCompatibleBrands

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 48 · function

```
TConstArrayView<uint32> MP4Boxes::FMP4BoxFTYP::GetCompatibleBrands()
```

AST · строки 48–52

```
50 Вызывает ParseIfRequired()
51 Возвращает Parsed->Brands.Num() > 1 ? MakeConstArrayView<uint32>(Parsed->Brands.GetData() + 1, Parsed->Brands.Num()-1) : TConstArrayView<uint32>()
```

<a id="sym-452416"></a>

## MP4Boxes::FMP4BoxFTYP::GetAllBrands

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 53 · function

```
TConstArrayView<uint32> MP4Boxes::FMP4BoxFTYP::GetAllBrands()
```

AST · строки 53–57

```
55 Вызывает ParseIfRequired()
56 Возвращает Parsed->Brands
```

<a id="sym-452417"></a>

## MP4Boxes::FMP4BoxMVHD::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 67 · function

```
void MP4Boxes::FMP4BoxMVHD::ParseIfRequired()
```

AST · строки 67–90

```
69 Если (Parsed.IsValid())
71   Завершает вызов без значения
73 Записывает в Parsed значение MakePimpl<FParsed>()
74 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
75 Вызывает ar.ReadVersionAndFlags(Parsed->Version, Parsed->Flags)
76 Если (Parsed->Version == 1)
78   Вызывает ar.SkipBytes(16)
79   Вызывает ar.Read(Parsed->Timescale)
80   Вызывает ar.Read(Parsed->Duration)
82 Иначе
84   Вызывает ar.SkipBytes(8)
85   Вызывает ar.Read(Parsed->Timescale)
86   Объявляет — uint32 Dur;
87   Вызывает ar.Read(Dur)
88   Записывает в Parsed->Duration значение Dur == TNumericLimits<uint32>::Max() ? TNumericLimits<uint64>::Max() : Dur
```

<a id="sym-452418"></a>

## MP4Boxes::FMP4BoxMVHD::GetDuration

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 91 · function

```
MP4Utilities::FFractionalTime MP4Boxes::FMP4BoxMVHD::GetDuration()
```

AST · строки 91–101

```
93 Вызывает ParseIfRequired()
96 Если (Parsed->Duration == TNumericLimits<uint64>::Max() || Parsed->Duration > 0x7fffffffffffffffULL)
98   Возвращает MP4Utilities::FFractionalTime()
100 Возвращает MP4Utilities::FFractionalTime((int64) Parsed->Duration, Parsed->Timescale)
```

<a id="sym-452419"></a>

## MP4Boxes::FMP4BoxMVHD::GetTimescale

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 102 · function

```
uint32 MP4Boxes::FMP4BoxMVHD::GetTimescale()
```

AST · строки 102–106

```
104 Вызывает ParseIfRequired()
105 Возвращает Parsed->Timescale
```

<a id="sym-452420"></a>

## MP4Boxes::FMP4BoxTKHD::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 122 · function

```
void MP4Boxes::FMP4BoxTKHD::ParseIfRequired()
```

AST · строки 122–167

```
124 Если (Parsed.IsValid())
126   Завершает вызов без значения
128 Записывает в Parsed значение MakePimpl<FParsed>()
129 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
130 Вызывает ar.ReadVersionAndFlags(Parsed->Version, Parsed->Flags)
131 Если (Parsed->Version == 1)
133   Вызывает ar.SkipBytes(16)
134   Вызывает ar.Read(Parsed->TrackID)
135   Вызывает ar.SkipBytes(4)
136   Объявляет — uint64 Dur;
137   Вызывает ar.Read(Dur)
138   Записывает в Parsed->Duration значение Dur > (uint64)TNumericLimits<int64>::Max() ? TNumericLimits<int64>::Max() : (int64)Dur
140 Иначе
142   Вызывает ar.SkipBytes(8)
143   Вызывает ar.Read(Parsed->TrackID)
144   Вызывает ar.SkipBytes(4)
145   Объявляет — uint32 Dur;
146   Вызывает ar.Read(Dur)
147   Записывает в Parsed->Duration значение Dur == TNumericLimits<uint32>::Max() ? TNumericLimits<int64>::Max() : (int64)Dur
149 Вызывает ar.SkipBytes(8)
150 Объявляет — uint16 Value16;
151 Вызывает ar.Read(Value16)
152 Записывает в Parsed->Layer значение (int16) Value16
153 Вызывает ar.Read(Value16)
154 Записывает в Parsed->AlternateGroup значение (int16) Value16
155 Вызывает ar.Read(Value16)
156 Записывает в Parsed->Volume значение (int16) Value16
157 Вызывает ar.SkipBytes(2)
158 Вызывает Parsed->Matrix.SetNumUninitialized(9)
159 Цикл — for(int32 i=0; i<9; ++i)
161   Объявляет — uint32 Value32;
162   Вызывает ar.Read(Value32)
163   Записывает в Parsed->Matrix[i] значение (int32) Value32
165 Вызывает ar.Read(Parsed->Width)
166 Вызывает ar.Read(Parsed->Height)
```

<a id="sym-452421"></a>

## MP4Boxes::FMP4BoxTKHD::GetFlags

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 169 · function

```
uint32 MP4Boxes::FMP4BoxTKHD::GetFlags()
```

AST · строки 169–173

```
171 Вызывает ParseIfRequired()
172 Возвращает Parsed->Flags
```

<a id="sym-452422"></a>

## MP4Boxes::FMP4BoxTKHD::GetDuration

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 175 · function

```
int64 MP4Boxes::FMP4BoxTKHD::GetDuration()
```

AST · строки 175–179

```
177 Вызывает ParseIfRequired()
178 Возвращает Parsed->Duration
```

<a id="sym-452423"></a>

## MP4Boxes::FMP4BoxTKHD::GetTrackID

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 181 · function

```
uint32 MP4Boxes::FMP4BoxTKHD::GetTrackID()
```

AST · строки 181–185

```
183 Вызывает ParseIfRequired()
184 Возвращает Parsed->TrackID
```

<a id="sym-452424"></a>

## MP4Boxes::FMP4BoxTKHD::GetWidth

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 187 · function

```
uint16 MP4Boxes::FMP4BoxTKHD::GetWidth()
```

AST · строки 187–191

```
189 Вызывает ParseIfRequired()
190 Возвращает Parsed->Width >> 16
```

<a id="sym-452425"></a>

## MP4Boxes::FMP4BoxTKHD::GetHeight

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 193 · function

```
uint16 MP4Boxes::FMP4BoxTKHD::GetHeight()
```

AST · строки 193–197

```
195 Вызывает ParseIfRequired()
196 Возвращает Parsed->Height >> 16
```

<a id="sym-452426"></a>

## MP4Boxes::FMP4BoxTKHD::GetMatrix

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 199 · function

```
TArray<int32> MP4Boxes::FMP4BoxTKHD::GetMatrix()
```

AST · строки 199–203

```
201 Вызывает ParseIfRequired()
202 Возвращает Parsed->Matrix
```

<a id="sym-452427"></a>

## MP4Boxes::FMP4BoxTKHD::GetWidthRaw

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 204 · function

```
uint32 MP4Boxes::FMP4BoxTKHD::GetWidthRaw()
```

AST · строки 204–208

```
206 Вызывает ParseIfRequired()
207 Возвращает Parsed->Width
```

<a id="sym-452428"></a>

## MP4Boxes::FMP4BoxTKHD::GetHeightRaw

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 209 · function

```
uint32 MP4Boxes::FMP4BoxTKHD::GetHeightRaw()
```

AST · строки 209–213

```
211 Вызывает ParseIfRequired()
212 Возвращает Parsed->Height
```

<a id="sym-452429"></a>

## MP4Boxes::FMP4BoxTKHD::GetVolumeRaw

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 214 · function

```
uint16 MP4Boxes::FMP4BoxTKHD::GetVolumeRaw()
```

AST · строки 214–218

```
216 Вызывает ParseIfRequired()
217 Возвращает Parsed->Volume
```

<a id="sym-452430"></a>

## MP4Boxes::FMP4BoxTREF::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 229 · function

```
void MP4Boxes::FMP4BoxTREF::ParseIfRequired()
```

AST · строки 229–249

```
231 Если (Parsed.IsValid())
233   Завершает вызов без значения
235 Записывает в Parsed значение MakePimpl<FParsed>()
236 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
237 Объявляет — MP4Utilities::FMP4BoxInfo bi;
238 Цикл с условием — while(ar.ParseIntoBoxInfo(bi, BoxInfo.Offset + BoxInfo.DataOffset + ar.GetCurrentOffset()))
240   Объявляет — FEntry& e = Parsed->Entries.Emplace_GetRef();
241   Записывает в e.Type значение bi.Type
242   Объявляет — int32 NumReferences = (bi.Size - bi.DataOffset) / 4;
243   Вызывает e.TrackIDs.SetNumUninitialized(NumReferences)
244   Цикл — for(int32 i=0; i<NumReferences; ++i)
246     Вызывает ar.Read(e.TrackIDs[i])
```

<a id="sym-452431"></a>

## MP4Boxes::FMP4BoxTREF::GetEntries

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 251 · function

```
const TArray<FMP4BoxTREF::FEntry> & MP4Boxes::FMP4BoxTREF::GetEntries()
```

Границы Ctags · строки 251–255

```
253 Вызывает ParseIfRequired()
254 Возвращает Parsed->Entries
```

<a id="sym-452432"></a>

## MP4Boxes::FMP4BoxTREF::GetEntriesOfType

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 256 · function

```
TArray<FMP4BoxTREF::FEntry> MP4Boxes::FMP4BoxTREF::GetEntriesOfType(uint32 InType)
```

AST · строки 256–268

```
258 Вызывает ParseIfRequired()
259 Объявляет — TArray<FMP4BoxTREF::FEntry> Entries;
260 Перебор — for(auto& e : Parsed->Entries)
262   Если (e.Type == InType)
264     Вызывает Entries.Emplace(e)
267 Возвращает Entries
```

<a id="sym-452433"></a>

## MP4Boxes::FMP4BoxELST::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 278 · function

```
void MP4Boxes::FMP4BoxELST::ParseIfRequired()
```

AST · строки 278–316

```
280 Если (Parsed.IsValid())
282   Завершает вызов без значения
284 Записывает в Parsed значение MakePimpl<FParsed>()
285 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
286 Вызывает ar.ReadVersionAndFlags(Parsed->Version, Parsed->Flags)
287 Объявляет — uint32 NumEntries;
288 Вызывает ar.Read(NumEntries)
289 Вызывает Parsed->Entries.AddDefaulted((int32) NumEntries)
290 Если (Parsed->Version == 1)
292   Цикл — for(uint32 i=0; i<NumEntries; ++i)
294     Операция — FEntry& e(Parsed->Entries[i])
295     Вызывает ar.Read(e.edit_duration)
296     Вызывает ar.Read(e.media_time)
297     Вызывает ar.Read(e.media_rate_integer)
298     Вызывает ar.Read(e.media_rate_fraction)
301 Иначе
303   Объявляет — uint32 edit_duration;
304   Объявляет — int32 media_time;
305   Цикл — for(uint32 i=0; i<NumEntries; ++i)
307     Операция — FEntry& e(Parsed->Entries[i])
308     Вызывает ar.Read(edit_duration)
309     Записывает в e.edit_duration значение edit_duration
310     Вызывает ar.Read(media_time)
311     Записывает в e.media_time значение media_time
312     Вызывает ar.Read(e.media_rate_integer)
313     Вызывает ar.Read(e.media_rate_fraction)
```

<a id="sym-452434"></a>

## MP4Boxes::FMP4BoxELST::GetEntries

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 318 · function

```
const TArray<FMP4BoxELST::FEntry> & MP4Boxes::FMP4BoxELST::GetEntries()
```

Границы Ctags · строки 318–322

```
320 Вызывает ParseIfRequired()
321 Возвращает Parsed->Entries
```

<a id="sym-452435"></a>

## MP4Boxes::FMP4BoxELST::RepeatEdits

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 323 · function

```
bool MP4Boxes::FMP4BoxELST::RepeatEdits()
```

AST · строки 323–327

```
325 Вызывает ParseIfRequired()
326 Возвращает !!(Parsed->Flags & 1)
```

<a id="sym-452436"></a>

## MP4Boxes::FMP4BoxMDHD::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 339 · function

```
void MP4Boxes::FMP4BoxMDHD::ParseIfRequired()
```

AST · строки 339–368

```
341 Если (Parsed.IsValid())
343   Завершает вызов без значения
345 Записывает в Parsed значение MakePimpl<FParsed>()
346 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
347 Вызывает ar.ReadVersionAndFlags(Parsed->Version, Parsed->Flags)
348 Если (Parsed->Version == 1)
350   Вызывает ar.SkipBytes(16)
351   Вызывает ar.Read(Parsed->Timescale)
352   Вызывает ar.Read(Parsed->Duration)
353   Записывает в Parsed->Duration значение Parsed->Duration < 0 ? TNumericLimits<int64>::Max() : Parsed->Duration
355 Иначе
357   Вызывает ar.SkipBytes(8)
358   Объявляет — uint32 duration;
359   Вызывает ar.Read(Parsed->Timescale)
360   Вызывает ar.Read(duration)
361   Записывает в Parsed->Duration значение duration
364 Объявляет — uint16 Value16;
365 Вызывает ar.Read(Value16)
366 Объявляет — char Language[3] { (char)(0x60 + ((Value16 & 0x7c00) >> 10)), (char)(0x60 + ((Value16 & 0x03e0) >> 5)), (char)(0x60 + (Value16 & 0x001f)) };
367 Записывает в Parsed->LanguageCode639_2T значение FString::ConstructFromPtrSize(Language, UE_ARRAY_COUNT(Language))
```

<a id="sym-452437"></a>

## MP4Boxes::FMP4BoxMDHD::GetDuration

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 370 · function

```
MP4Utilities::FFractionalTime MP4Boxes::FMP4BoxMDHD::GetDuration()
```

AST · строки 370–374

```
372 Вызывает ParseIfRequired()
373 Возвращает MP4Utilities::FFractionalTime((int64) Parsed->Duration, Parsed->Timescale)
```

<a id="sym-452438"></a>

## MP4Boxes::FMP4BoxMDHD::GetTimescale

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 375 · function

```
uint32 MP4Boxes::FMP4BoxMDHD::GetTimescale()
```

AST · строки 375–379

```
377 Вызывает ParseIfRequired()
378 Возвращает Parsed->Timescale
```

<a id="sym-452439"></a>

## MP4Boxes::FMP4BoxMDHD::GetLanguageCode639_2T

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 382 · function

```
FString MP4Boxes::FMP4BoxMDHD::GetLanguageCode639_2T()
```

AST · строки 382–386

```
384 Вызывает ParseIfRequired()
385 Возвращает Parsed->LanguageCode639_2T
```

<a id="sym-452440"></a>

## MP4Boxes::FMP4BoxHDLR::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 398 · function

```
void MP4Boxes::FMP4BoxHDLR::ParseIfRequired()
```

AST · строки 398–413

```
400 Если (Parsed.IsValid())
402   Завершает вызов без значения
404 Записывает в Parsed значение MakePimpl<FParsed>()
405 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
406 Вызывает ar.ReadVersionAndFlags(Parsed->Version, Parsed->Flags)
407 Вызывает ar.SkipBytes(4)
408 Вызывает ar.Read(Parsed->HandlerType)
409 Вызывает ar.Read(Parsed->Reserved[0])
410 Вызывает ar.Read(Parsed->Reserved[1])
411 Вызывает ar.Read(Parsed->Reserved[2])
412 Вызывает ar.ReadStringUTF8(Parsed->HandlerName, ar.GetNumBytesRemaining())
```

<a id="sym-452441"></a>

## MP4Boxes::FMP4BoxHDLR::GetHandlerType

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 415 · function

```
uint32 MP4Boxes::FMP4BoxHDLR::GetHandlerType()
```

AST · строки 415–419

```
417 Вызывает ParseIfRequired()
418 Возвращает Parsed->HandlerType
```

<a id="sym-452442"></a>

## MP4Boxes::FMP4BoxHDLR::GetHandlerName

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 420 · function

```
FString MP4Boxes::FMP4BoxHDLR::GetHandlerName()
```

AST · строки 420–424

```
422 Вызывает ParseIfRequired()
423 Возвращает Parsed->HandlerName
```

<a id="sym-452443"></a>

## MP4Boxes::FMP4BoxHDLR::GetReservedValue

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 425 · function

```
uint32 MP4Boxes::FMP4BoxHDLR::GetReservedValue(int32 InIndex0to2)
```

AST · строки 425–429

```
427 Вызывает ParseIfRequired()
428 Возвращает InIndex0to2 >= 0 && InIndex0to2 <= 2 ? Parsed->Reserved[InIndex0to2] : 0
```

<a id="sym-452444"></a>

## MP4Boxes::FMP4BoxELNG::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 440 · function

```
void MP4Boxes::FMP4BoxELNG::ParseIfRequired()
```

AST · строки 440–450

```
442 Если (Parsed.IsValid())
444   Завершает вызов без значения
446 Записывает в Parsed значение MakePimpl<FParsed>()
447 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
448 Вызывает ar.ReadVersionAndFlags(Parsed->Version, Parsed->Flags)
449 Вызывает ar.ReadStringUTF8(Parsed->LanguageTag, ar.GetNumBytesRemaining())
```

<a id="sym-452445"></a>

## MP4Boxes::FMP4BoxELNG::GetLanguageTag

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 452 · function

```
FString MP4Boxes::FMP4BoxELNG::GetLanguageTag()
```

AST · строки 452–456

```
454 Вызывает ParseIfRequired()
455 Возвращает Parsed->LanguageTag
```

<a id="sym-452446"></a>

## MP4Boxes::FMP4BoxSTSD::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 466 · function

```
void MP4Boxes::FMP4BoxSTSD::ParseIfRequired()
```

AST · строки 466–601

```
468 Если (Parsed.IsValid())
470   Завершает вызов без значения
472 Записывает в Parsed значение MakePimpl<FParsed>()
473 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
474 Вызывает ar.ReadVersionAndFlags(Parsed->Version, Parsed->Flags)
479 Объявляет — auto MDIABox = FindParentBox<FMP4BoxMDIA>(MP4Utilities::MakeBoxAtom('m','d','i','a'));
480 Если (!MDIABox.IsValid())
482   Вызывает UE_LOGF(LogMP4Boxes, Error, "Could not find the parent `mdia` box to parse this `stsd` box!")
483   Завершает вызов без значения
485 Объявляет — auto HDLRBox = MDIABox->FindBoxRecursive<FMP4BoxHDLR>(MP4Utilities::MakeBoxAtom('h','d','l','r'), 1);
486 Если (!HDLRBox.IsValid())
489   Вызывает UE_LOGF(LogMP4Boxes, Error, "Could not find the corresponding `hdlr` box required to parse this `stsd` box!")
490   Завершает вызов без значения
492 Выбор ветви — switch(HDLRBox->GetHandlerType())
494   Ветка MP4Utilities::MakeBoxAtom('v','i','d','e')
496     Записывает в Parsed->SampleType значение FMP4BoxSampleEntry::ESampleType::Video
497     Выходит из ближайшего цикла или switch — break;
499   Ветка MP4Utilities::MakeBoxAtom('s','o','u','n')
501     Записывает в Parsed->SampleType значение FMP4BoxSampleEntry::ESampleType::Audio
502     Выходит из ближайшего цикла или switch — break;
504   Ветка MP4Utilities::MakeBoxAtom('t','m','c','d')
506     Записывает в Parsed->SampleType значение FMP4BoxSampleEntry::ESampleType::QTFFTimecode
507     Выходит из ближайшего цикла или switch — break;
509   Ветка MP4Utilities::MakeBoxAtom('m','e','t','a')
511     Записывает в Parsed->SampleType значение FMP4BoxSampleEntry::ESampleType::TimedMetadata
512     Выходит из ближайшего цикла или switch — break;
514   Ветка MP4Utilities::MakeBoxAtom('t','e','x','t')
516     Записывает в Parsed->SampleType значение FMP4BoxSampleEntry::ESampleType::TimedText
517     Выходит из ближайшего цикла или switch — break;
519   Ветка MP4Utilities::MakeBoxAtom('s','b','t','l')
520   Ветка MP4Utilities::MakeBoxAtom('s','u','b','t')
522     Записывает в Parsed->SampleType значение FMP4BoxSampleEntry::ESampleType::Subtitles
523     Выходит из ближайшего цикла или switch — break;
525   Ветка default
527     Записывает в Parsed->SampleType значение FMP4BoxSampleEntry::ESampleType::Unsupported
528     Выходит из ближайшего цикла или switch — break;
532 Если (Parsed->SampleType == FMP4BoxSampleEntry::ESampleType::Unsupported)
534   Завершает вызов без значения
536 Объявляет — uint32 EntryCount;
537 Вызывает ar.Read(EntryCount)
538 Цикл — for(uint32 ne=0; ne<EntryCount; ++ne)
540   Объявляет — MP4Utilities::FMP4BoxInfo bi;
541   Если (!ar.ParseIntoBoxInfo(bi, BoxInfo.Offset + BoxInfo.DataOffset + ar.GetCurrentOffset()))
543     Вызывает UE_LOGF(LogMP4Boxes, Error, "Failed to parse `stsd` box!")
544     Завершает вызов без значения
546   Объявляет — TSharedPtr<FMP4BoxBase, ESPMode::ThreadSafe> SampleEntry;
547   Выбор ветви — switch(Parsed->SampleType)
549     Ветка FMP4BoxSampleEntry::ESampleType::Video
551       Записывает в SampleEntry значение FMP4BoxVisualSampleEntry::Create(AsWeak(), bi)
552       Выходит из ближайшего цикла или switch — break;
554     Ветка FMP4BoxSampleEntry::ESampleType::Audio
556       Записывает в SampleEntry значение FMP4BoxAudioSampleEntry::Create(AsWeak(), bi)
557       Выходит из ближайшего цикла или switch — break;
559     Ветка FMP4BoxSampleEntry::ESampleType::QTFFTimecode
561       Записывает в SampleEntry значение FMP4BoxQTFFTimecodeSampleEntry::Create(AsWeak(), bi)
562       Выходит из ближайшего цикла или switch — break;
564     Ветка FMP4BoxSampleEntry::ESampleType::Subtitles
565     Ветка FMP4BoxSampleEntry::ESampleType::TimedText
567       Выбор ветви — switch(bi.Type)
569         Ветка MP4Utilities::MakeBoxAtom('t','x','3','g')
571           Записывает в SampleEntry значение FMP4BoxTX3GSampleEntry::Create(AsWeak(), bi)
572           Выходит из ближайшего цикла или switch — break;
574         Ветка MP4Utilities::MakeBoxAtom('s','t','p','p')
576           Записывает в SampleEntry значение FMP4BoxXMLSubtitleSampleEntry::Create(AsWeak(), bi)
577           Выходит из ближайшего цикла или switch — break;
579         Ветка MP4Utilities::MakeBoxAtom('w','v','t','t')
581           Записывает в SampleEntry значение FMP4BoxWVTTSampleEntry::Create(AsWeak(), bi)
582           Выходит из ближайшего цикла или switch — break;
584         Ветка default
588           Выходит из ближайшего цикла или switch — break;
591       Выходит из ближайшего цикла или switch — break;
593     Ветка FMP4BoxSampleEntry::ESampleType::TimedMetadata
596       Выходит из ближайшего цикла или switch — break;
599   Вызывает AddChildBox(MoveTemp(SampleEntry))
```

<a id="sym-452447"></a>

## MP4Boxes::FMP4BoxSTSD::GetBoxVersion

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 603 · function

```
uint8 MP4Boxes::FMP4BoxSTSD::GetBoxVersion()
```

AST · строки 603–607

```
605 Вызывает ParseIfRequired()
606 Возвращает Parsed->Version
```

<a id="sym-452448"></a>

## MP4Boxes::FMP4BoxSTSD::GetSampleType

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 609 · function

```
FMP4BoxSampleEntry::ESampleType MP4Boxes::FMP4BoxSTSD::GetSampleType()
```

AST · строки 609–613

```
611 Вызывает ParseIfRequired()
612 Возвращает Parsed->SampleType
```

<a id="sym-452449"></a>

## MP4Boxes::FMP4BoxSTSS::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 623 · function

```
void MP4Boxes::FMP4BoxSTSS::ParseIfRequired()
```

AST · строки 623–639

```
625 Если (Parsed.IsValid())
627   Завершает вызов без значения
629 Записывает в Parsed значение MakePimpl<FParsed>()
630 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
631 Вызывает ar.ReadVersionAndFlags(Parsed->Version, Parsed->Flags)
632 Объявляет — uint32 NumEntries;
633 Вызывает ar.Read(NumEntries)
634 Вызывает Parsed->Entries.AddUninitialized(NumEntries)
635 Цикл — for(uint32 i=0; i<NumEntries; ++i)
637   Вызывает ar.Read(Parsed->Entries[i])
```

<a id="sym-452450"></a>

## MP4Boxes::FMP4BoxSTSS::GetEntries

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 641 · function

```
const TArray<uint32> & MP4Boxes::FMP4BoxSTSS::GetEntries()
```

Границы Ctags · строки 641–645

```
643 Вызывает ParseIfRequired()
644 Возвращает Parsed->Entries
```

<a id="sym-452451"></a>

## MP4Boxes::FMP4BoxSDTP::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 655 · function

```
void MP4Boxes::FMP4BoxSDTP::ParseIfRequired()
```

AST · строки 655–667

```
657 Если (Parsed.IsValid())
659   Завершает вызов без значения
661 Записывает в Parsed значение MakePimpl<FParsed>()
662 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
663 Вызывает ar.ReadVersionAndFlags(Parsed->Version, Parsed->Flags)
664 Объявляет — uint32 NumEntries;
665 Вызывает ar.Read(NumEntries)
666 Записывает в Parsed->Entries значение MakeConstArrayView(ar.GetCurrentDataPointer(), NumEntries)
```

<a id="sym-452452"></a>

## MP4Boxes::FMP4BoxSDTP::GetEntries

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 669 · function

```
TConstArrayView<uint8> MP4Boxes::FMP4BoxSDTP::GetEntries()
```

AST · строки 669–673

```
671 Вызывает ParseIfRequired()
672 Возвращает Parsed->Entries
```

<a id="sym-452453"></a>

## MP4Boxes::FMP4BoxVisualSampleEntry::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 687 · function

```
void MP4Boxes::FMP4BoxVisualSampleEntry::ParseIfRequired()
```

AST · строки 687–713

```
689 Если (Parsed.IsValid())
691   Завершает вызов без значения
693 Записывает в Parsed значение MakePimpl<FParsed>()
694 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
696 Вызывает ar.SkipBytes(6)
697 Вызывает ar.Read(Parsed->DataReferenceIndex)
699 Вызывает ar.SkipBytes(16)
700 Вызывает ar.Read(Parsed->Width)
701 Вызывает ar.Read(Parsed->Height)
702 Вызывает ar.SkipBytes(12)
703 Вызывает ar.Read(Parsed->FrameCount)
704 Вызывает ar.ReadBytes(Parsed->CompressorNameData, 32)
705 Вызывает ar.Read(Parsed->Depth)
706 Вызывает ar.SkipBytes(2)
707 Если (Parsed->CompressorNameData[0] && Parsed->CompressorNameData[0] < 32)
709   Записывает в Parsed->CompressorName значение FString::ConstructFromPtrSize(reinterpret_cast<const UTF8CHAR*>(Parsed->CompressorNameData + 1), Parsed->CompressorNameData[0])
712 Вызывает ProcessBoxChildrenRecursively(ar, BoxInfo)
```

<a id="sym-452454"></a>

## MP4Boxes::FMP4BoxVisualSampleEntry::GetDataReferenceIndex

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 715 · function

```
uint16 MP4Boxes::FMP4BoxVisualSampleEntry::GetDataReferenceIndex()
```

AST · строки 715–719

```
717 Вызывает ParseIfRequired()
718 Возвращает Parsed->DataReferenceIndex
```

<a id="sym-452455"></a>

## MP4Boxes::FMP4BoxVisualSampleEntry::GetWidth

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 720 · function

```
uint16 MP4Boxes::FMP4BoxVisualSampleEntry::GetWidth()
```

AST · строки 720–724

```
722 Вызывает ParseIfRequired()
723 Возвращает Parsed->Width
```

<a id="sym-452456"></a>

## MP4Boxes::FMP4BoxVisualSampleEntry::GetHeight

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 725 · function

```
uint16 MP4Boxes::FMP4BoxVisualSampleEntry::GetHeight()
```

AST · строки 725–729

```
727 Вызывает ParseIfRequired()
728 Возвращает Parsed->Height
```

<a id="sym-452457"></a>

## MP4Boxes::FMP4BoxVisualSampleEntry::GetFrameCount

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 730 · function

```
uint16 MP4Boxes::FMP4BoxVisualSampleEntry::GetFrameCount()
```

AST · строки 730–734

```
732 Вызывает ParseIfRequired()
733 Возвращает Parsed->FrameCount
```

<a id="sym-452458"></a>

## MP4Boxes::FMP4BoxVisualSampleEntry::GetDepth

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 735 · function

```
uint16 MP4Boxes::FMP4BoxVisualSampleEntry::GetDepth()
```

AST · строки 735–739

```
737 Вызывает ParseIfRequired()
738 Возвращает Parsed->Depth
```

<a id="sym-452459"></a>

## MP4Boxes::FMP4BoxVisualSampleEntry::GetCompressorName

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 740 · function

```
FString MP4Boxes::FMP4BoxVisualSampleEntry::GetCompressorName()
```

AST · строки 740–744

```
742 Вызывает ParseIfRequired()
743 Возвращает Parsed->CompressorName
```

<a id="sym-452460"></a>

## MP4Boxes::FMP4BoxAudioSampleEntry::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 762 · function

```
void MP4Boxes::FMP4BoxAudioSampleEntry::ParseIfRequired()
```

AST · строки 762–851

```
764 Если (Parsed.IsValid())
766   Завершает вызов без значения
768 Записывает в Parsed значение MakePimpl<FParsed>()
769 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
771 Вызывает ar.SkipBytes(6)
772 Вызывает ar.Read(Parsed->DataReferenceIndex)
774 Вызывает ar.Read(Parsed->Version)
775 Вызывает ar.SkipBytes(6)
781 Если (Parsed->Version == 0 || Parsed->Version == 1)
783   Вызывает ar.Read(Parsed->ChannelCount)
784   Вызывает ar.Read(Parsed->SampleSize)
785   Вызывает ar.SkipBytes(4)
786   Вызывает ar.Read(Parsed->SampleRate)
789   Если (Parsed->Version == 1 && Parsed->SampleRate != (1U << 16))
792     Объявляет — auto STSDBox = FindParentBox<FMP4BoxSTSD>(MP4Utilities::MakeBoxAtom('s','t','s','d'));
793     Если (!STSDBox.IsValid())
795       Вызывает UE_LOGF(LogMP4Boxes, Error, "Could not find the parent `stsd` box to parse this AudioSampleEntry!")
796       Завершает вызов без значения
798     Если (STSDBox->GetBoxVersion() == 0)
801       Вызывает ar.SkipBytes(4 * 4)
805   Обновляет Parsed->SampleRate операцией >>= с 16
808 Иначе
808   Если (Parsed->Version == 2)
810     Объявляет — int32 SizeOfStructOnly = 0;
811     Объявляет — int32 NumChannels = 0;
812     Объявляет — int32 ConstBitsPerChannel = 0;
813     Объявляет — uint32 Value32 = 0;
814     Объявляет — uint16 Value16 = 0;
815     Операция — union Int64toDouble { uint64 ui64; double dbl64; }
820     Объявляет — Int64toDouble SampleRateCnv;
821     Записывает в SampleRateCnv.ui64 значение 0
822     Вызывает ar.Read(Value16)
823     Вызывает ar.Read(Value16)
824     Вызывает ar.Read(Value16)
825     Вызывает ar.Read(Value16)
826     Вызывает ar.Read(Value32)
827     Вызывает ar.Read(SizeOfStructOnly)
828     Вызывает ar.Read(SampleRateCnv.ui64)
829     Вызывает ar.Read(NumChannels)
830     Вызывает ar.Read(Value32)
831     Вызывает ar.Read(ConstBitsPerChannel)
833     Вызывает ar.Read(Parsed->FormatSpecificFlags)
834     Вызывает ar.Read(Parsed->ConstBytesPerAudioPacket)
835     Вызывает ar.Read(Parsed->ConstLPCMFramesPerAudioPacket)
837     Записывает в Parsed->SampleRate значение (uint32) SampleRateCnv.dbl64
838     Записывает в Parsed->ChannelCount значение (uint16) NumChannels
839     Записывает в Parsed->SampleSize значение (uint16) ConstBitsPerChannel
843 Вызывает ProcessBoxChildrenRecursively(ar, BoxInfo)
846 Объявляет — auto SRATBox = FindBoxRecursive<FMP4BoxSRAT>(MP4Utilities::MakeBoxAtom('s','r','a','t'), 0);
847 Если (SRATBox.IsValid())
849   Записывает в Parsed->SampleRate значение SRATBox->GetSampleRate()
```

<a id="sym-452461"></a>

## MP4Boxes::FMP4BoxAudioSampleEntry::GetDataReferenceIndex

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 853 · function

```
uint16 MP4Boxes::FMP4BoxAudioSampleEntry::GetDataReferenceIndex()
```

AST · строки 853–857

```
855 Вызывает ParseIfRequired()
856 Возвращает Parsed->DataReferenceIndex
```

<a id="sym-452462"></a>

## MP4Boxes::FMP4BoxAudioSampleEntry::GetSampleRate

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 858 · function

```
uint32 MP4Boxes::FMP4BoxAudioSampleEntry::GetSampleRate()
```

AST · строки 858–862

```
860 Вызывает ParseIfRequired()
861 Возвращает Parsed->SampleRate
```

<a id="sym-452463"></a>

## MP4Boxes::FMP4BoxAudioSampleEntry::GetChannelCount

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 863 · function

```
int32 MP4Boxes::FMP4BoxAudioSampleEntry::GetChannelCount()
```

AST · строки 863–867

```
865 Вызывает ParseIfRequired()
866 Возвращает Parsed->ChannelCount
```

<a id="sym-452464"></a>

## MP4Boxes::FMP4BoxAudioSampleEntry::GetSampleSize

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 868 · function

```
int32 MP4Boxes::FMP4BoxAudioSampleEntry::GetSampleSize()
```

AST · строки 868–872

```
870 Вызывает ParseIfRequired()
871 Возвращает Parsed->SampleSize
```

<a id="sym-452465"></a>

## MP4Boxes::FMP4BoxAudioSampleEntry::HaveFormatSpecificFlags

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 873 · function

```
bool MP4Boxes::FMP4BoxAudioSampleEntry::HaveFormatSpecificFlags()
```

AST · строки 873–877

```
875 Вызывает ParseIfRequired()
876 Возвращает Parsed->Version == 2
```

<a id="sym-452466"></a>

## MP4Boxes::FMP4BoxAudioSampleEntry::GetFormatSpecificFlags

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 878 · function

```
int32 MP4Boxes::FMP4BoxAudioSampleEntry::GetFormatSpecificFlags()
```

AST · строки 878–882

```
880 Вызывает ParseIfRequired()
881 Возвращает Parsed->FormatSpecificFlags
```

<a id="sym-452467"></a>

## MP4Boxes::FMP4BoxAudioSampleEntry::GetConstBytesPerAudioPacket

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 883 · function

```
uint32 MP4Boxes::FMP4BoxAudioSampleEntry::GetConstBytesPerAudioPacket()
```

AST · строки 883–887

```
885 Вызывает ParseIfRequired()
886 Возвращает Parsed->ConstBytesPerAudioPacket
```

<a id="sym-452468"></a>

## MP4Boxes::FMP4BoxAudioSampleEntry::GetConstLPCMFramesPerAudioPacket

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 888 · function

```
uint32 MP4Boxes::FMP4BoxAudioSampleEntry::GetConstLPCMFramesPerAudioPacket()
```

AST · строки 888–892

```
890 Вызывает ParseIfRequired()
891 Возвращает Parsed->ConstLPCMFramesPerAudioPacket
```

<a id="sym-452469"></a>

## MP4Boxes::FMP4BoxXMLSubtitleSampleEntry::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 901 · function

```
void MP4Boxes::FMP4BoxXMLSubtitleSampleEntry::ParseIfRequired()
```

AST · строки 901–941

```
903 Если (Parsed.IsValid())
905   Завершает вызов без значения
907 Записывает в Parsed значение MakePimpl<FParsed>()
908 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
910 Вызывает ar.SkipBytes(6)
911 Вызывает ar.Read(Parsed->DataReferenceIndex)
933 Объявляет — uint32 HandlerType = 0;
934 Объявляет — auto MDIABox = FindParentBox<FMP4BoxMDIA>(MP4Utilities::MakeBoxAtom('m','d','i','a'));
935 Если (MDIABox.IsValid())
937   Объявляет — auto HDLRBox = MDIABox->FindBoxRecursive<FMP4BoxHDLR>(MP4Utilities::MakeBoxAtom('h','d','l','r'), 1);
938   Записывает в HandlerType значение HDLRBox.IsValid() ? HDLRBox->GetHandlerType() : 0
940 Записывает в Parsed->SampleType значение HandlerType == MP4Utilities::MakeBoxAtom('t','e','x','t') ? ESampleType::TimedText : ESampleType::Subtitles
```

<a id="sym-452470"></a>

## MP4Boxes::FMP4BoxXMLSubtitleSampleEntry::GetSampleType

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 943 · function

```
FMP4BoxSampleEntry::ESampleType MP4Boxes::FMP4BoxXMLSubtitleSampleEntry::GetSampleType()
```

AST · строки 943–947

```
945 Вызывает ParseIfRequired()
946 Возвращает Parsed->SampleType
```

<a id="sym-452471"></a>

## MP4Boxes::FMP4BoxXMLSubtitleSampleEntry::GetDataReferenceIndex

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 949 · function

```
uint16 MP4Boxes::FMP4BoxXMLSubtitleSampleEntry::GetDataReferenceIndex()
```

AST · строки 949–953

```
951 Вызывает ParseIfRequired()
952 Возвращает Parsed->DataReferenceIndex
```

<a id="sym-452472"></a>

## MP4Boxes::FMP4BoxWVTTSampleEntry::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 962 · function

```
void MP4Boxes::FMP4BoxWVTTSampleEntry::ParseIfRequired()
```

AST · строки 962–989

```
964 Если (Parsed.IsValid())
966   Завершает вызов без значения
968 Записывает в Parsed значение MakePimpl<FParsed>()
969 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
971 Вызывает ar.SkipBytes(6)
972 Вызывает ar.Read(Parsed->DataReferenceIndex)
979 Вызывает ProcessBoxChildrenRecursively(ar, BoxInfo)
981 Объявляет — uint32 HandlerType = 0;
982 Объявляет — auto MDIABox = FindParentBox<FMP4BoxMDIA>(MP4Utilities::MakeBoxAtom('m','d','i','a'));
983 Если (MDIABox.IsValid())
985   Объявляет — auto HDLRBox = MDIABox->FindBoxRecursive<FMP4BoxHDLR>(MP4Utilities::MakeBoxAtom('h','d','l','r'), 1);
986   Записывает в HandlerType значение HDLRBox.IsValid() ? HDLRBox->GetHandlerType() : 0
988 Записывает в Parsed->SampleType значение HandlerType == MP4Utilities::MakeBoxAtom('t','e','x','t') ? ESampleType::TimedText : ESampleType::Subtitles
```

<a id="sym-452473"></a>

## MP4Boxes::FMP4BoxWVTTSampleEntry::GetSampleType

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 991 · function

```
FMP4BoxSampleEntry::ESampleType MP4Boxes::FMP4BoxWVTTSampleEntry::GetSampleType()
```

AST · строки 991–995

```
993 Вызывает ParseIfRequired()
994 Возвращает Parsed->SampleType
```

<a id="sym-452474"></a>

## MP4Boxes::FMP4BoxWVTTSampleEntry::GetDataReferenceIndex

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 997 · function

```
uint16 MP4Boxes::FMP4BoxWVTTSampleEntry::GetDataReferenceIndex()
```

AST · строки 997–1001

```
999 Вызывает ParseIfRequired()
1000 Возвращает Parsed->DataReferenceIndex
```

<a id="sym-452475"></a>

## MP4Boxes::FMP4BoxQTFFTimecodeSampleEntry::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1013 · function

```
void MP4Boxes::FMP4BoxQTFFTimecodeSampleEntry::ParseIfRequired()
```

AST · строки 1013–1033

```
1015 Если (Parsed.IsValid())
1017   Завершает вызов без значения
1019 Записывает в Parsed значение MakePimpl<FParsed>()
1020 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
1022 Вызывает ar.SkipBytes(6)
1023 Вызывает ar.Read(Parsed->DataReferenceIndex)
1025 Вызывает ar.SkipBytes(4)
1026 Вызывает ar.Read(Parsed->Flags)
1027 Вызывает ar.Read(Parsed->Timescale)
1028 Вызывает ar.Read(Parsed->FrameDuration)
1029 Вызывает ar.Read(Parsed->NumberOfFrames)
1030 Вызывает ar.SkipBytes(1)
1032 Вызывает ProcessBoxChildrenRecursively(ar, BoxInfo)
```

<a id="sym-452476"></a>

## MP4Boxes::FMP4BoxQTFFTimecodeSampleEntry::GetDataReferenceIndex

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1035 · function

```
uint16 MP4Boxes::FMP4BoxQTFFTimecodeSampleEntry::GetDataReferenceIndex()
```

AST · строки 1035–1039

```
1037 Вызывает ParseIfRequired()
1038 Возвращает Parsed->DataReferenceIndex
```

<a id="sym-452477"></a>

## MP4Boxes::FMP4BoxQTFFTimecodeSampleEntry::GetFlags

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1040 · function

```
uint32 MP4Boxes::FMP4BoxQTFFTimecodeSampleEntry::GetFlags()
```

AST · строки 1040–1044

```
1042 Вызывает ParseIfRequired()
1043 Возвращает Parsed->Flags
```

<a id="sym-452478"></a>

## MP4Boxes::FMP4BoxQTFFTimecodeSampleEntry::GetTimescale

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1045 · function

```
uint32 MP4Boxes::FMP4BoxQTFFTimecodeSampleEntry::GetTimescale()
```

AST · строки 1045–1049

```
1047 Вызывает ParseIfRequired()
1048 Возвращает Parsed->Timescale
```

<a id="sym-452479"></a>

## MP4Boxes::FMP4BoxQTFFTimecodeSampleEntry::GetFrameDuration

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1050 · function

```
uint32 MP4Boxes::FMP4BoxQTFFTimecodeSampleEntry::GetFrameDuration()
```

AST · строки 1050–1054

```
1052 Вызывает ParseIfRequired()
1053 Возвращает Parsed->FrameDuration
```

<a id="sym-452480"></a>

## MP4Boxes::FMP4BoxQTFFTimecodeSampleEntry::GetNumberOfFrames

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1055 · function

```
uint32 MP4Boxes::FMP4BoxQTFFTimecodeSampleEntry::GetNumberOfFrames()
```

AST · строки 1055–1059

```
1057 Вызывает ParseIfRequired()
1058 Возвращает Parsed->NumberOfFrames
```

<a id="sym-452481"></a>

## MP4Boxes::FMP4BoxTX3GSampleEntry::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1068 · function

```
void MP4Boxes::FMP4BoxTX3GSampleEntry::ParseIfRequired()
```

AST · строки 1068–1098

```
1070 Если (Parsed.IsValid())
1072   Завершает вызов без значения
1074 Записывает в Parsed значение MakePimpl<FParsed>()
1075 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
1077 Вызывает ar.SkipBytes(6)
1078 Вызывает ar.Read(Parsed->DataReferenceIndex)
1090 Объявляет — uint32 HandlerType = 0;
1091 Объявляет — auto MDIABox = FindParentBox<FMP4BoxMDIA>(MP4Utilities::MakeBoxAtom('m','d','i','a'));
1092 Если (MDIABox.IsValid())
1094   Объявляет — auto HDLRBox = MDIABox->FindBoxRecursive<FMP4BoxHDLR>(MP4Utilities::MakeBoxAtom('h','d','l','r'), 1);
1095   Записывает в HandlerType значение HDLRBox.IsValid() ? HDLRBox->GetHandlerType() : 0
1097 Записывает в Parsed->SampleType значение HandlerType == MP4Utilities::MakeBoxAtom('t','e','x','t') ? ESampleType::TimedText : ESampleType::Subtitles
```

<a id="sym-452482"></a>

## MP4Boxes::FMP4BoxTX3GSampleEntry::GetSampleType

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1100 · function

```
FMP4BoxSampleEntry::ESampleType MP4Boxes::FMP4BoxTX3GSampleEntry::GetSampleType()
```

AST · строки 1100–1104

```
1102 Вызывает ParseIfRequired()
1103 Возвращает Parsed->SampleType
```

<a id="sym-452483"></a>

## MP4Boxes::FMP4BoxTX3GSampleEntry::GetDataReferenceIndex

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1106 · function

```
uint16 MP4Boxes::FMP4BoxTX3GSampleEntry::GetDataReferenceIndex()
```

AST · строки 1106–1110

```
1108 Вызывает ParseIfRequired()
1109 Возвращает Parsed->DataReferenceIndex
```

<a id="sym-452484"></a>

## MP4Boxes::FMP4BoxAVCC::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1118 · function

```
void MP4Boxes::FMP4BoxAVCC::ParseIfRequired()
```

AST · строки 1118–1127

```
1120 Если (Parsed.IsValid())
1122   Завершает вызов без значения
1124 Записывает в Parsed значение MakePimpl<FParsed>()
1125 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
1126 Записывает в Parsed->AVCDecoderConfigurationRecord значение MakeConstArrayView(ar.GetCurrentDataPointer(), ar.GetNumBytesRemaining())
```

<a id="sym-452485"></a>

## MP4Boxes::FMP4BoxAVCC::GetAVCDecoderConfigurationRecord

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1129 · function

```
TConstArrayView<uint8> MP4Boxes::FMP4BoxAVCC::GetAVCDecoderConfigurationRecord()
```

AST · строки 1129–1133

```
1131 Вызывает ParseIfRequired()
1132 Возвращает Parsed->AVCDecoderConfigurationRecord
```

<a id="sym-452486"></a>

## MP4Boxes::FMP4BoxHVCC::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1141 · function

```
void MP4Boxes::FMP4BoxHVCC::ParseIfRequired()
```

AST · строки 1141–1150

```
1143 Если (Parsed.IsValid())
1145   Завершает вызов без значения
1147 Записывает в Parsed значение MakePimpl<FParsed>()
1148 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
1149 Записывает в Parsed->HEVCDecoderConfigurationRecord значение MakeConstArrayView(ar.GetCurrentDataPointer(), ar.GetNumBytesRemaining())
```

<a id="sym-452487"></a>

## MP4Boxes::FMP4BoxHVCC::GetHEVCDecoderConfigurationRecord

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1152 · function

```
TConstArrayView<uint8> MP4Boxes::FMP4BoxHVCC::GetHEVCDecoderConfigurationRecord()
```

AST · строки 1152–1156

```
1154 Вызывает ParseIfRequired()
1155 Возвращает Parsed->HEVCDecoderConfigurationRecord
```

<a id="sym-452488"></a>

## MP4Boxes::FMP4BoxVPCC::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1166 · function

```
void MP4Boxes::FMP4BoxVPCC::ParseIfRequired()
```

AST · строки 1166–1176

```
1168 Если (Parsed.IsValid())
1170   Завершает вызов без значения
1172 Записывает в Parsed значение MakePimpl<FParsed>()
1173 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
1174 Вызывает ar.ReadVersionAndFlags(Parsed->Version, Parsed->Flags)
1175 Записывает в Parsed->VPCodecConfigurationRecord значение MakeConstArrayView(ar.GetCurrentDataPointer(), ar.GetNumBytesRemaining())
```

<a id="sym-452489"></a>

## MP4Boxes::FMP4BoxVPCC::GetVPCodecConfigurationRecord

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1178 · function

```
TConstArrayView<uint8> MP4Boxes::FMP4BoxVPCC::GetVPCodecConfigurationRecord()
```

AST · строки 1178–1182

```
1180 Вызывает ParseIfRequired()
1181 Возвращает Parsed->VPCodecConfigurationRecord
```

<a id="sym-452490"></a>

## MP4Boxes::FMP4BoxAV1C::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1190 · function

```
void MP4Boxes::FMP4BoxAV1C::ParseIfRequired()
```

AST · строки 1190–1199

```
1192 Если (Parsed.IsValid())
1194   Завершает вызов без значения
1196 Записывает в Parsed значение MakePimpl<FParsed>()
1197 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
1198 Записывает в Parsed->AV1CodecConfigurationRecord значение MakeConstArrayView(ar.GetCurrentDataPointer(), ar.GetNumBytesRemaining())
```

<a id="sym-452491"></a>

## MP4Boxes::FMP4BoxAV1C::GetAV1CodecConfigurationRecord

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1201 · function

```
TConstArrayView<uint8> MP4Boxes::FMP4BoxAV1C::GetAV1CodecConfigurationRecord()
```

AST · строки 1201–1205

```
1203 Вызывает ParseIfRequired()
1204 Возвращает Parsed->AV1CodecConfigurationRecord
```

<a id="sym-452492"></a>

## MP4Boxes::FMP4BoxAPVC::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1213 · function

```
void MP4Boxes::FMP4BoxAPVC::ParseIfRequired()
```

AST · строки 1213–1222

```
1215 Если (Parsed.IsValid())
1217   Завершает вызов без значения
1219 Записывает в Parsed значение MakePimpl<FParsed>()
1220 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
1221 Записывает в Parsed->APVCodecConfigurationRecord значение MakeConstArrayView(ar.GetCurrentDataPointer(), ar.GetNumBytesRemaining())
```

<a id="sym-452493"></a>

## MP4Boxes::FMP4BoxAPVC::GetAVPCCodecConfigurationRecord

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1224 · function

```
TConstArrayView<uint8> MP4Boxes::FMP4BoxAPVC::GetAVPCCodecConfigurationRecord()
```

AST · строки 1224–1228

```
1226 Вызывает ParseIfRequired()
1227 Возвращает Parsed->APVCodecConfigurationRecord
```

<a id="sym-452494"></a>

## MP4Boxes::FMP4BoxDVCC::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1236 · function

```
void MP4Boxes::FMP4BoxDVCC::ParseIfRequired()
```

AST · строки 1236–1245

```
1238 Если (Parsed.IsValid())
1240   Завершает вызов без значения
1242 Записывает в Parsed значение MakePimpl<FParsed>()
1243 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
1244 Записывает в Parsed->DOVIDecoderConfigurationRecord значение MakeConstArrayView(ar.GetCurrentDataPointer(), ar.GetNumBytesRemaining())
```

<a id="sym-452495"></a>

## MP4Boxes::FMP4BoxDVCC::GetDOVIDecoderConfigurationRecord

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1247 · function

```
TConstArrayView<uint8> MP4Boxes::FMP4BoxDVCC::GetDOVIDecoderConfigurationRecord()
```

AST · строки 1247–1251

```
1249 Вызывает ParseIfRequired()
1250 Возвращает Parsed->DOVIDecoderConfigurationRecord
```

<a id="sym-452496"></a>

## MP4Boxes::FMP4BoxDAC3::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1259 · function

```
void MP4Boxes::FMP4BoxDAC3::ParseIfRequired()
```

AST · строки 1259–1268

```
1261 Если (Parsed.IsValid())
1263   Завершает вызов без значения
1265 Записывает в Parsed значение MakePimpl<FParsed>()
1266 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
1267 Записывает в Parsed->AC3SpecificBox значение MakeConstArrayView(ar.GetCurrentDataPointer(), ar.GetNumBytesRemaining())
```

<a id="sym-452497"></a>

## MP4Boxes::FMP4BoxDAC3::GetAC3SpecificBox

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1270 · function

```
TConstArrayView<uint8> MP4Boxes::FMP4BoxDAC3::GetAC3SpecificBox()
```

AST · строки 1270–1274

```
1272 Вызывает ParseIfRequired()
1273 Возвращает Parsed->AC3SpecificBox
```

<a id="sym-452498"></a>

## MP4Boxes::FMP4BoxDEC3::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1282 · function

```
void MP4Boxes::FMP4BoxDEC3::ParseIfRequired()
```

AST · строки 1282–1291

```
1284 Если (Parsed.IsValid())
1286   Завершает вызов без значения
1288 Записывает в Parsed значение MakePimpl<FParsed>()
1289 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
1290 Записывает в Parsed->EC3SpecificBox значение MakeConstArrayView(ar.GetCurrentDataPointer(), ar.GetNumBytesRemaining())
```

<a id="sym-452499"></a>

## MP4Boxes::FMP4BoxDEC3::GetEC3SpecificBox

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1293 · function

```
TConstArrayView<uint8> MP4Boxes::FMP4BoxDEC3::GetEC3SpecificBox()
```

AST · строки 1293–1297

```
1295 Вызывает ParseIfRequired()
1296 Возвращает Parsed->EC3SpecificBox
```

<a id="sym-452500"></a>

## MP4Boxes::FMP4BoxDFLA::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1305 · function

```
void MP4Boxes::FMP4BoxDFLA::ParseIfRequired()
```

AST · строки 1305–1314

```
1307 Если (Parsed.IsValid())
1309   Завершает вызов без значения
1311 Записывает в Parsed значение MakePimpl<FParsed>()
1312 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
1313 Записывает в Parsed->FLACSpecificBox значение MakeConstArrayView(ar.GetCurrentDataPointer(), ar.GetNumBytesRemaining())
```

<a id="sym-452501"></a>

## MP4Boxes::FMP4BoxDFLA::GetFLACSpecificBox

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1316 · function

```
TConstArrayView<uint8> MP4Boxes::FMP4BoxDFLA::GetFLACSpecificBox()
```

AST · строки 1316–1320

```
1318 Вызывает ParseIfRequired()
1319 Возвращает Parsed->FLACSpecificBox
```

<a id="sym-452502"></a>

## MP4Boxes::FMP4BoxDOPS::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1328 · function

```
void MP4Boxes::FMP4BoxDOPS::ParseIfRequired()
```

AST · строки 1328–1337

```
1330 Если (Parsed.IsValid())
1332   Завершает вызов без значения
1334 Записывает в Parsed значение MakePimpl<FParsed>()
1335 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
1336 Записывает в Parsed->OpusSpecificBox значение MakeConstArrayView(ar.GetCurrentDataPointer(), ar.GetNumBytesRemaining())
```

<a id="sym-452503"></a>

## MP4Boxes::FMP4BoxDOPS::GetOpusSpecificBox

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1339 · function

```
TConstArrayView<uint8> MP4Boxes::FMP4BoxDOPS::GetOpusSpecificBox()
```

AST · строки 1339–1343

```
1341 Вызывает ParseIfRequired()
1342 Возвращает Parsed->OpusSpecificBox
```

<a id="sym-452504"></a>

## MP4Boxes::FMP4BoxIODS::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1351 · function

```
void MP4Boxes::FMP4BoxIODS::ParseIfRequired()
```

AST · строки 1351–1360

```
1353 Если (Parsed.IsValid())
1355   Завершает вызов без значения
1357 Записывает в Parsed значение MakePimpl<FParsed>()
1358 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
1359 Записывает в Parsed->InitialObjectDescriptor значение MakeConstArrayView(ar.GetCurrentDataPointer(), ar.GetNumBytesRemaining())
```

<a id="sym-452505"></a>

## MP4Boxes::FMP4BoxIODS::GetObjectDescriptor

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1362 · function

```
TConstArrayView<uint8> MP4Boxes::FMP4BoxIODS::GetObjectDescriptor()
```

AST · строки 1362–1366

```
1364 Вызывает ParseIfRequired()
1365 Возвращает Parsed->InitialObjectDescriptor
```

<a id="sym-452506"></a>

## MP4Boxes::FMP4BoxESDS::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1376 · function

```
void MP4Boxes::FMP4BoxESDS::ParseIfRequired()
```

AST · строки 1376–1386

```
1378 Если (Parsed.IsValid())
1380   Завершает вызов без значения
1382 Записывает в Parsed значение MakePimpl<FParsed>()
1383 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
1384 Вызывает ar.ReadVersionAndFlags(Parsed->Version, Parsed->Flags)
1385 Записывает в Parsed->ESDescriptor значение MakeConstArrayView(ar.GetCurrentDataPointer(), ar.GetNumBytesRemaining())
```

<a id="sym-452507"></a>

## MP4Boxes::FMP4BoxESDS::GetESDescriptor

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1388 · function

```
TConstArrayView<uint8> MP4Boxes::FMP4BoxESDS::GetESDescriptor()
```

AST · строки 1388–1392

```
1390 Вызывает ParseIfRequired()
1391 Возвращает Parsed->ESDescriptor
```

<a id="sym-452508"></a>

## MP4Boxes::FMP4BoxCOLR::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1401 · function

```
void MP4Boxes::FMP4BoxCOLR::ParseIfRequired()
```

AST · строки 1401–1428

```
1403 Если (Parsed.IsValid())
1405   Завершает вызов без значения
1407 Записывает в Parsed значение MakePimpl<FParsed>()
1408 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
1409 Объявляет — uint32 colour_type;
1410 Вызывает ar.Read(colour_type)
1411 Если (colour_type == MP4Utilities::MakeBoxAtom('n','c','l','c') || colour_type == MP4Utilities::MakeBoxAtom('n','c','l','x'))
1413   Записывает в Parsed->ColorType значение EColorType::nclx
1414   Объявляет — uint16 colour_primaries, transfer_characteristics, matrix_coefficients;
1415   Вызывает ar.Read(colour_primaries)
1416   Вызывает ar.Read(transfer_characteristics)
1417   Вызывает ar.Read(matrix_coefficients)
1418   Записывает в Parsed->ColorNCLX.colour_primaries значение colour_primaries
1419   Записывает в Parsed->ColorNCLX.transfer_characteristics значение transfer_characteristics
1420   Записывает в Parsed->ColorNCLX.matrix_coefficients значение matrix_coefficients
1421   Если (colour_type == MP4Utilities::MakeBoxAtom('n','c','l','x'))
1423     Объявляет — uint8 full_range_flag;
1424     Вызывает ar.Read(full_range_flag)
1425     Записывает в Parsed->ColorNCLX.full_range_flag значение full_range_flag >> 7
```

<a id="sym-452509"></a>

## MP4Boxes::FMP4BoxCOLR::GetColorType

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1430 · function

```
FMP4BoxCOLR::EColorType MP4Boxes::FMP4BoxCOLR::GetColorType()
```

AST · строки 1430–1434

```
1432 Вызывает ParseIfRequired()
1433 Возвращает Parsed->ColorType
```

<a id="sym-452510"></a>

## MP4Boxes::FMP4BoxCOLR::GetColorNCLX

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1435 · function

```
const FMP4BoxCOLR::FColorNCLX & MP4Boxes::FMP4BoxCOLR::GetColorNCLX()
```

Границы Ctags · строки 1435–1439

```
1437 Вызывает ParseIfRequired()
1438 Возвращает Parsed->ColorNCLX
```

<a id="sym-452511"></a>

## MP4Boxes::FMP4BoxBTRT::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1449 · function

```
void MP4Boxes::FMP4BoxBTRT::ParseIfRequired()
```

AST · строки 1449–1460

```
1451 Если (Parsed.IsValid())
1453   Завершает вызов без значения
1455 Записывает в Parsed значение MakePimpl<FParsed>()
1456 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
1457 Вызывает ar.Read(Parsed->BufferSizeDB)
1458 Вызывает ar.Read(Parsed->MaxBitrate)
1459 Вызывает ar.Read(Parsed->AverageBitrate)
```

<a id="sym-452512"></a>

## MP4Boxes::FMP4BoxBTRT::GetBufferSizeDB

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1462 · function

```
uint32 MP4Boxes::FMP4BoxBTRT::GetBufferSizeDB()
```

AST · строки 1462–1466

```
1464 Вызывает ParseIfRequired()
1465 Возвращает Parsed->BufferSizeDB
```

<a id="sym-452513"></a>

## MP4Boxes::FMP4BoxBTRT::GetMaxBitrate

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1467 · function

```
uint32 MP4Boxes::FMP4BoxBTRT::GetMaxBitrate()
```

AST · строки 1467–1471

```
1469 Вызывает ParseIfRequired()
1470 Возвращает Parsed->MaxBitrate
```

<a id="sym-452514"></a>

## MP4Boxes::FMP4BoxBTRT::GetAverageBitrate

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1472 · function

```
uint32 MP4Boxes::FMP4BoxBTRT::GetAverageBitrate()
```

AST · строки 1472–1476

```
1474 Вызывает ParseIfRequired()
1475 Возвращает Parsed->AverageBitrate
```

<a id="sym-452515"></a>

## MP4Boxes::FMP4BoxSRAT::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1486 · function

```
void MP4Boxes::FMP4BoxSRAT::ParseIfRequired()
```

AST · строки 1486–1496

```
1488 Если (Parsed.IsValid())
1490   Завершает вызов без значения
1492 Записывает в Parsed значение MakePimpl<FParsed>()
1493 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
1494 Вызывает ar.ReadVersionAndFlags(Parsed->Version, Parsed->Flags)
1495 Вызывает ar.Read(Parsed->SampleRate)
```

<a id="sym-452516"></a>

## MP4Boxes::FMP4BoxSRAT::GetSampleRate

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1498 · function

```
uint32 MP4Boxes::FMP4BoxSRAT::GetSampleRate()
```

AST · строки 1498–1502

```
1500 Вызывает ParseIfRequired()
1501 Возвращает Parsed->SampleRate
```

<a id="sym-452517"></a>

## MP4Boxes::FMP4BoxSTTS::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1514 · function

```
void MP4Boxes::FMP4BoxSTTS::ParseIfRequired()
```

AST · строки 1514–1533

```
1516 Если (Parsed.IsValid())
1518   Завершает вызов без значения
1520 Записывает в Parsed значение MakePimpl<FParsed>()
1521 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
1522 Вызывает ar.ReadVersionAndFlags(Parsed->Version, Parsed->Flags)
1523 Объявляет — uint32 entry_count;
1524 Вызывает ar.Read(entry_count)
1525 Вызывает Parsed->Entries.SetNumUninitialized(entry_count)
1526 Цикл — for(uint32 i=0; i<entry_count; ++i)
1528   Вызывает ar.Read(Parsed->Entries[i].sample_count)
1529   Вызывает ar.Read(Parsed->Entries[i].sample_delta)
1530   Обновляет Parsed->NumTotalSamples операцией += с Parsed->Entries[i].sample_count
1531   Обновляет Parsed->TotalDuration операцией += с Parsed->Entries[i].sample_count * Parsed->Entries[i].sample_delta
```

<a id="sym-452518"></a>

## MP4Boxes::FMP4BoxSTTS::GetNumTotalSamples

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1535 · function

```
uint32 MP4Boxes::FMP4BoxSTTS::GetNumTotalSamples()
```

AST · строки 1535–1539

```
1537 Вызывает ParseIfRequired()
1538 Возвращает Parsed->NumTotalSamples
```

<a id="sym-452519"></a>

## MP4Boxes::FMP4BoxSTTS::GetTotalDuration

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1540 · function

```
int64 MP4Boxes::FMP4BoxSTTS::GetTotalDuration()
```

AST · строки 1540–1544

```
1542 Вызывает ParseIfRequired()
1543 Возвращает Parsed->TotalDuration
```

<a id="sym-452520"></a>

## MP4Boxes::FMP4BoxSTTS::GetEntries

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1545 · function

```
const TArray<FMP4BoxSTTS::FEntry> & MP4Boxes::FMP4BoxSTTS::GetEntries()
```

Границы Ctags · строки 1545–1549

```
1547 Вызывает ParseIfRequired()
1548 Возвращает Parsed->Entries
```

<a id="sym-452521"></a>

## MP4Boxes::FMP4BoxSTTS::HasConstantSampleDuration

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1550 · function

```
bool MP4Boxes::FMP4BoxSTTS::HasConstantSampleDuration()
```

AST · строки 1550–1554

```
1552 Вызывает ParseIfRequired()
1553 Возвращает Parsed->Entries.Num() == 1
```

<a id="sym-452522"></a>

## MP4Boxes::FMP4BoxSTTS::GetConstantSampleDuration

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1555 · function

```
int64 MP4Boxes::FMP4BoxSTTS::GetConstantSampleDuration()
```

AST · строки 1555–1559

```
1557 Вызывает ParseIfRequired()
1558 Возвращает Parsed->Entries.Num() == 1 ? Parsed->Entries[0].sample_delta : 0
```

<a id="sym-452523"></a>

## MP4Boxes::FMP4BoxCTTS::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1570 · function

```
void MP4Boxes::FMP4BoxCTTS::ParseIfRequired()
```

AST · строки 1570–1613

```
1572 Если (Parsed.IsValid())
1574   Завершает вызов без значения
1576 Записывает в Parsed значение MakePimpl<FParsed>()
1577 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
1578 Вызывает ar.ReadVersionAndFlags(Parsed->Version, Parsed->Flags)
1579 Объявляет — uint32 entry_count;
1580 Вызывает ar.Read(entry_count)
1603 Вызывает Parsed->Entries.SetNumUninitialized(entry_count)
1604 Объявляет — int32 Value32;
1605 Цикл — for(uint32 i=0; i<entry_count; ++i)
1607   Вызывает ar.Read(Parsed->Entries[i].sample_count)
1608   Обновляет Parsed->NumTotalSamples операцией += с Parsed->Entries[i].sample_count
1609   Вызывает ar.Read(Value32)
1610   Записывает в Parsed->Entries[i].sample_offset значение Value32
```

<a id="sym-452524"></a>

## MP4Boxes::FMP4BoxCTTS::GetBoxVersion

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1615 · function

```
uint8 MP4Boxes::FMP4BoxCTTS::GetBoxVersion()
```

AST · строки 1615–1619

```
1617 Вызывает ParseIfRequired()
1618 Возвращает Parsed->Version
```

<a id="sym-452525"></a>

## MP4Boxes::FMP4BoxCTTS::GetNumTotalSamples

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1620 · function

```
uint32 MP4Boxes::FMP4BoxCTTS::GetNumTotalSamples()
```

AST · строки 1620–1624

```
1622 Вызывает ParseIfRequired()
1623 Возвращает Parsed->NumTotalSamples
```

<a id="sym-452526"></a>

## MP4Boxes::FMP4BoxCTTS::GetEntries

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1625 · function

```
const TArray<FMP4BoxCTTS::FEntry> & MP4Boxes::FMP4BoxCTTS::GetEntries()
```

Границы Ctags · строки 1625–1629

```
1627 Вызывает ParseIfRequired()
1628 Возвращает Parsed->Entries
```

<a id="sym-452527"></a>

## MP4Boxes::FMP4BoxSTSC::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1639 · function

```
void MP4Boxes::FMP4BoxSTSC::ParseIfRequired()
```

AST · строки 1639–1660

```
1641 Если (Parsed.IsValid())
1643   Завершает вызов без значения
1645 Записывает в Parsed значение MakePimpl<FParsed>()
1646 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
1647 Вызывает ar.ReadVersionAndFlags(Parsed->Version, Parsed->Flags)
1648 Объявляет — uint32 entry_count;
1649 Вызывает ar.Read(entry_count)
1650 Вызывает Parsed->Entries.SetNumUninitialized(entry_count)
1651 Операция — static_assert(sizeof(FEntry::first_chunk) == 4);
1652 Операция — static_assert(sizeof(FEntry::samples_per_chunk) == 4);
1653 Операция — static_assert(sizeof(FEntry::sample_description_index) == 4);
1654 Цикл — for(uint32 i=0; i<entry_count; ++i)
1656   Вызывает ar.Read(Parsed->Entries[i].first_chunk)
1657   Вызывает ar.Read(Parsed->Entries[i].samples_per_chunk)
1658   Вызывает ar.Read(Parsed->Entries[i].sample_description_index)
```

<a id="sym-452528"></a>

## MP4Boxes::FMP4BoxSTSC::GetEntries

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1662 · function

```
const TArray<FMP4BoxSTSC::FEntry> & MP4Boxes::FMP4BoxSTSC::GetEntries()
```

Границы Ctags · строки 1662–1666

```
1664 Вызывает ParseIfRequired()
1665 Возвращает Parsed->Entries
```

<a id="sym-452529"></a>

## MP4Boxes::FMP4BoxSTSZ::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1682 · function

```
void MP4Boxes::FMP4BoxSTSZ::ParseIfRequired()
```

AST · строки 1682–1719

```
1684 Если (Parsed.IsValid())
1686   Завершает вызов без значения
1688 Записывает в Parsed значение MakePimpl<FParsed>()
1689 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
1690 Вызывает ar.ReadVersionAndFlags(Parsed->Version, Parsed->Flags)
1691 Если (BoxInfo.Type == MP4Utilities::MakeBoxAtom('s','t','s','z'))
1693   Вызывает ar.Read(Parsed->ConstantSampleSize)
1694   Вызывает ar.Read(Parsed->NumberOfSamples)
1695   Если (Parsed->ConstantSampleSize == 0)
1697     Записывает в Parsed->SizeArray32 значение (const uint32*) ar.GetCurrentDataPointer()
1700 Иначе
1702   Вызывает ar.Read(Parsed->FieldSize)
1703   Вызывает check((Parsed->FieldSize >> 8) == 0)
1704   Вызывает check(Parsed->FieldSize == 4 || Parsed->FieldSize == 8 || Parsed->FieldSize == 16)
1705   Вызывает ar.Read(Parsed->NumberOfSamples)
1706   Если (Parsed->FieldSize == 16)
1708     Записывает в Parsed->SizeArray16 значение (const uint16*) ar.GetCurrentDataPointer()
1710   Иначе
1710     Если (Parsed->FieldSize == 8)
1712       Записывает в Parsed->SizeArray8 значение (const uint8*) ar.GetCurrentDataPointer()
1714     Иначе
1714       Если (Parsed->FieldSize == 4)
1716         Записывает в Parsed->SizeArray4 значение (const uint8*) ar.GetCurrentDataPointer()
```

<a id="sym-452530"></a>

## MP4Boxes::FMP4BoxSTSZ::GetNumberOfSamples

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1721 · function

```
uint32 MP4Boxes::FMP4BoxSTSZ::GetNumberOfSamples()
```

AST · строки 1721–1725

```
1723 Вызывает ParseIfRequired()
1724 Возвращает Parsed->NumberOfSamples
```

<a id="sym-452531"></a>

## MP4Boxes::FMP4BoxSTSZ::GetSizeOfSample

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1726 · function

```
uint32 MP4Boxes::FMP4BoxSTSZ::GetSizeOfSample(uint32 InIndex)
```

AST · строки 1726–1755

```
1728 Вызывает ParseIfRequired()
1729 Если (InIndex >= Parsed->NumberOfSamples)
1731   Возвращает 0
1733 Если (Parsed->ConstantSampleSize)
1735   Возвращает Parsed->ConstantSampleSize
1737 Иначе
1737   Если (Parsed->SizeArray32)
1739     Возвращает MP4Utilities::GetFromBigEndian(Parsed->SizeArray32[InIndex])
1741   Иначе
1741     Если (Parsed->SizeArray16)
1743       Возвращает MP4Utilities::GetFromBigEndian(Parsed->SizeArray16[InIndex])
1745     Иначе
1745       Если (Parsed->SizeArray8)
1747         Возвращает Parsed->SizeArray8[InIndex]
1749       Иначе
1749         Если (Parsed->SizeArray4)
1751           Объявляет — uint8 sz = Parsed->SizeArray4[InIndex >> 1];
1752           Возвращает (InIndex & 1) == 0 ? (sz >> 4) : (sz & 15)
1754 Возвращает 0
```

<a id="sym-452532"></a>

## MP4Boxes::FMP4BoxSTSZ::HasConstantSampleSize

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1756 · function

```
bool MP4Boxes::FMP4BoxSTSZ::HasConstantSampleSize()
```

AST · строки 1756–1760

```
1758 Вызывает ParseIfRequired()
1759 Возвращает Parsed->ConstantSampleSize != 0
```

<a id="sym-452533"></a>

## MP4Boxes::FMP4BoxSTSZ::GetConstantSampleSize

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1761 · function

```
uint32 MP4Boxes::FMP4BoxSTSZ::GetConstantSampleSize()
```

AST · строки 1761–1765

```
1763 Вызывает ParseIfRequired()
1764 Возвращает Parsed->ConstantSampleSize
```

<a id="sym-452534"></a>

## MP4Boxes::FMP4BoxSTCO::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1779 · function

```
void MP4Boxes::FMP4BoxSTCO::ParseIfRequired()
```

AST · строки 1779–1797

```
1781 Если (Parsed.IsValid())
1783   Завершает вызов без значения
1785 Записывает в Parsed значение MakePimpl<FParsed>()
1786 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
1787 Вызывает ar.ReadVersionAndFlags(Parsed->Version, Parsed->Flags)
1788 Вызывает ar.Read(Parsed->NumberOfEntries)
1789 Если (BoxInfo.Type == MP4Utilities::MakeBoxAtom('c','o','6','4'))
1791   Записывает в Parsed->SizeArray64 значение (const uint64*) ar.GetCurrentDataPointer()
1793 Иначе
1795   Записывает в Parsed->SizeArray32 значение (const uint32*) ar.GetCurrentDataPointer()
```

<a id="sym-452535"></a>

## MP4Boxes::FMP4BoxSTCO::GetNumberOfEntries

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1799 · function

```
uint32 MP4Boxes::FMP4BoxSTCO::GetNumberOfEntries()
```

AST · строки 1799–1803

```
1801 Вызывает ParseIfRequired()
1802 Возвращает Parsed->NumberOfEntries
```

<a id="sym-452536"></a>

## MP4Boxes::FMP4BoxSTCO::GetChunkOffset

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1804 · function

```
uint64 MP4Boxes::FMP4BoxSTCO::GetChunkOffset(uint32 InIndex)
```

AST · строки 1804–1808

```
1806 Вызывает ParseIfRequired()
1807 Возвращает InIndex < Parsed->NumberOfEntries ? Parsed->SizeArray32 ? MP4Utilities::GetFromBigEndian(Parsed->SizeArray32[InIndex]) : MP4Utilities::GetFromBigEndian(Parsed->SizeArray64[InIndex]) : 0
```

<a id="sym-452537"></a>

## MP4Boxes::FMP4BoxSUBS::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1818 · function

```
void MP4Boxes::FMP4BoxSUBS::ParseIfRequired()
```

AST · строки 1818–1867

```
1820 Если (Parsed.IsValid())
1822   Завершает вызов без значения
1824 Записывает в Parsed значение MakePimpl<FParsed>()
1825 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
1826 Вызывает ar.ReadVersionAndFlags(Parsed->Version, Parsed->Flags)
1827 Объявляет — uint32 entry_count;
1828 Вызывает ar.Read(entry_count)
1829 Вызывает Parsed->Entries.SetNum(entry_count)
1830 Объявляет — uint32 SampleIndex = 0;
1831 Цикл — for(uint32 i=0; i<entry_count; ++i)
1833   Объявляет — uint32 sample_delta;
1834   Объявляет — uint16 subsample_count;
1835   Вызывает ar.Read(sample_delta)
1836   Вызывает ar.Read(subsample_count)
1837   Обновляет SampleIndex операцией += с sample_delta
1838   Вызывает check(i || sample_delta)
1839   Записывает в Parsed->Entries[i].FirstSampleNumber значение SampleIndex
1840   Если (subsample_count)
1842     Объявляет — uint32 subsample_offset = 0;
1843     Вызывает Parsed->Entries[i].SubSamples.Reserve(subsample_count)
1844     Цикл — for(int32 j=0; j<subsample_count; ++j)
1846       Объявляет — FMP4BoxSUBS::FSubsample ss;
1847       Если (Parsed->Version == 1)
1849         Вызывает ar.Read(ss.subsample_size)
1851       Иначе
1853         Объявляет — uint16 sssize;
1854         Вызывает ar.Read(sssize)
1855         Записывает в ss.subsample_size значение sssize
1857       Вызывает ar.Read(ss.subsample_priority)
1858       Вызывает ar.Read(ss.discardable)
1859       Вызывает ar.Read(ss.codec_specific_parameters)
1861       Записывает в ss.subsample_offset значение subsample_offset
1862       Обновляет subsample_offset операцией += с ss.subsample_size
1863       Вызывает Parsed->Entries[i].SubSamples.Emplace(MoveTemp(ss))
```

<a id="sym-452538"></a>

## MP4Boxes::FMP4BoxSUBS::GetFlags

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1869 · function

```
uint32 MP4Boxes::FMP4BoxSUBS::GetFlags()
```

AST · строки 1869–1873

```
1871 Вызывает ParseIfRequired()
1872 Возвращает Parsed->Flags
```

<a id="sym-452539"></a>

## MP4Boxes::FMP4BoxSUBS::GetEntries

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1875 · function

```
const TArray<FMP4BoxSUBS::FEntry> & MP4Boxes::FMP4BoxSUBS::GetEntries()
```

Границы Ctags · строки 1875–1879

```
1877 Вызывает ParseIfRequired()
1878 Возвращает Parsed->Entries
```

<a id="sym-452540"></a>

## MP4Boxes::FMP4BoxSAIZ::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1893 · function

```
void MP4Boxes::FMP4BoxSAIZ::ParseIfRequired()
```

AST · строки 1893–1913

```
1895 Если (Parsed.IsValid())
1897   Завершает вызов без значения
1899 Записывает в Parsed значение MakePimpl<FParsed>()
1900 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
1901 Вызывает ar.ReadVersionAndFlags(Parsed->Version, Parsed->Flags)
1902 Если ((Parsed->Flags & 1) != 0)
1904   Вызывает ar.Read(Parsed->AuxInfoType)
1905   Вызывает ar.Read(Parsed->AuxInfoTypeParameter)
1907 Вызывает ar.Read(Parsed->DefaultSampleInfoSize)
1908 Вызывает ar.Read(Parsed->SampleCount)
1909 Если (Parsed->DefaultSampleInfoSize == 0 && Parsed->SampleCount != 0)
1911   Записывает в Parsed->SampleInfoSizes значение MakeConstArrayView(ar.GetCurrentDataPointer(), Parsed->SampleCount)
```

<a id="sym-452541"></a>

## MP4Boxes::FMP4BoxSAIZ::HasAuxInfoType

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1915 · function

```
bool MP4Boxes::FMP4BoxSAIZ::HasAuxInfoType()
```

AST · строки 1915–1919

```
1917 Вызывает ParseIfRequired()
1918 Возвращает !!(Parsed->Flags & 1)
```

<a id="sym-452542"></a>

## MP4Boxes::FMP4BoxSAIZ::GetAuxInfoType

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1920 · function

```
uint32 MP4Boxes::FMP4BoxSAIZ::GetAuxInfoType()
```

AST · строки 1920–1924

```
1922 Вызывает ParseIfRequired()
1923 Возвращает Parsed->AuxInfoType
```

<a id="sym-452543"></a>

## MP4Boxes::FMP4BoxSAIZ::GetAuxInfoTypeParameter

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1925 · function

```
uint32 MP4Boxes::FMP4BoxSAIZ::GetAuxInfoTypeParameter()
```

AST · строки 1925–1929

```
1927 Вызывает ParseIfRequired()
1928 Возвращает Parsed->AuxInfoTypeParameter
```

<a id="sym-452544"></a>

## MP4Boxes::FMP4BoxSAIZ::GetSampleCount

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1930 · function

```
uint32 MP4Boxes::FMP4BoxSAIZ::GetSampleCount()
```

AST · строки 1930–1934

```
1932 Вызывает ParseIfRequired()
1933 Возвращает Parsed->SampleCount
```

<a id="sym-452545"></a>

## MP4Boxes::FMP4BoxSAIZ::GetSampleInfoSize

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1935 · function

```
uint8 MP4Boxes::FMP4BoxSAIZ::GetSampleInfoSize(uint32 InForSampleNumber)
```

AST · строки 1935–1940

```
1937 Вызывает ParseIfRequired()
1938 Возвращает Parsed->DefaultSampleInfoSize ? Parsed->DefaultSampleInfoSize : InForSampleNumber < Parsed->SampleCount ? Parsed->SampleInfoSizes[InForSampleNumber] : 0
```

<a id="sym-452546"></a>

## MP4Boxes::FMP4BoxSAIO::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1954 · function

```
void MP4Boxes::FMP4BoxSAIO::ParseIfRequired()
```

AST · строки 1954–1979

```
1956 Если (Parsed.IsValid())
1958   Завершает вызов без значения
1960 Записывает в Parsed значение MakePimpl<FParsed>()
1961 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
1962 Вызывает ar.ReadVersionAndFlags(Parsed->Version, Parsed->Flags)
1963 Если ((Parsed->Flags & 1) != 0)
1965   Вызывает ar.Read(Parsed->AuxInfoType)
1966   Вызывает ar.Read(Parsed->AuxInfoTypeParameter)
1968 Вызывает ar.Read(Parsed->EntryCount)
1971 Если (Parsed->Version == 0)
1973   Записывает в Parsed->Offsets32 значение (const uint32*)ar.GetCurrentDataPointer()
1975 Иначе
1977   Записывает в Parsed->Offsets64 значение (const uint64*)ar.GetCurrentDataPointer()
```

<a id="sym-452547"></a>

## MP4Boxes::FMP4BoxSAIO::HasAuxInfoType

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1981 · function

```
bool MP4Boxes::FMP4BoxSAIO::HasAuxInfoType()
```

AST · строки 1981–1985

```
1983 Вызывает ParseIfRequired()
1984 Возвращает !!(Parsed->Flags & 1)
```

<a id="sym-452548"></a>

## MP4Boxes::FMP4BoxSAIO::GetAuxInfoType

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1986 · function

```
uint32 MP4Boxes::FMP4BoxSAIO::GetAuxInfoType()
```

AST · строки 1986–1990

```
1988 Вызывает ParseIfRequired()
1989 Возвращает Parsed->AuxInfoType
```

<a id="sym-452549"></a>

## MP4Boxes::FMP4BoxSAIO::GetAuxInfoTypeParameter

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1991 · function

```
uint32 MP4Boxes::FMP4BoxSAIO::GetAuxInfoTypeParameter()
```

AST · строки 1991–1995

```
1993 Вызывает ParseIfRequired()
1994 Возвращает Parsed->AuxInfoTypeParameter
```

<a id="sym-452550"></a>

## MP4Boxes::FMP4BoxSAIO::GetEntryCount

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 1996 · function

```
uint32 MP4Boxes::FMP4BoxSAIO::GetEntryCount()
```

AST · строки 1996–2000

```
1998 Вызывает ParseIfRequired()
1999 Возвращает Parsed->EntryCount
```

<a id="sym-452551"></a>

## MP4Boxes::FMP4BoxSAIO::GetEntry

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2001 · function

```
uint64 MP4Boxes::FMP4BoxSAIO::GetEntry(uint32 InForEntryNumber)
```

AST · строки 2001–2007

```
2003 Вызывает ParseIfRequired()
2004 Возвращает InForEntryNumber >= Parsed->EntryCount ? 0 : Parsed->Offsets32 ? MP4Utilities::GetFromBigEndian(Parsed->Offsets32[InForEntryNumber]) : Parsed->Offsets64 ? MP4Utilities::GetFromBigEndian(Parsed->Offsets64[InForEntryNumber]) : 0
```

<a id="sym-452552"></a>

## MP4Boxes::FMP4BoxSGPD::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2023 · function

```
void MP4Boxes::FMP4BoxSGPD::ParseIfRequired()
```

AST · строки 2023–2064

```
2025 Если (Parsed.IsValid())
2027   Завершает вызов без значения
2029 Записывает в Parsed значение MakePimpl<FParsed>()
2030 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
2031 Вызывает ar.ReadVersionAndFlags(Parsed->Version, Parsed->Flags)
2032 Если (Parsed->Version == 0)
2034   Вызывает UE_LOGF(LogMP4Boxes, Warning, "Version 0 of the `sgpd` box is deprecated. Box will be ignored.")
2035   Завершает вызов без значения
2037 Вызывает ar.Read(Parsed->GroupingType)
2038 Ветка препроцессора — #if !UE_BUILD_SHIPPING
2039   Записывает в Parsed->Name[0] значение (char) ((Parsed->GroupingType >> 24) & 255)
2040   Записывает в Parsed->Name[1] значение (char) ((Parsed->GroupingType >> 16) & 255)
2041   Записывает в Parsed->Name[2] значение (char) ((Parsed->GroupingType >> 8) & 255)
2042   Записывает в Parsed->Name[3] значение (char) ((Parsed->GroupingType >> 0) & 255)
2044 Если (Parsed->Version >= 1)
2046   Вызывает ar.Read(Parsed->DefaultLength)
2048 Если (Parsed->Version >= 2)
2050   Вызывает ar.Read(Parsed->DefaultGroupDescriptionIndex)
2052 Объявляет — uint32 entry_count;
2053 Вызывает ar.Read(entry_count)
2054 Вызывает Parsed->GroupDescriptionEntries.SetNum(entry_count)
2055 Цикл — for(uint32 i=0; i<entry_count; ++i)
2057   Объявляет — uint32 description_length = Parsed->DefaultLength;
2058   Если (Parsed->Version == 1 && description_length == 0)
2060     Вызывает ar.Read(description_length)
2062   Записывает в Parsed->GroupDescriptionEntries[i] значение MakeConstArrayView(ar.GetCurrentDataPointer(), description_length)
```

<a id="sym-452553"></a>

## MP4Boxes::FMP4BoxSGPD::GetGroupingType

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2066 · function

```
uint32 MP4Boxes::FMP4BoxSGPD::GetGroupingType()
```

AST · строки 2066–2070

```
2068 Вызывает ParseIfRequired()
2069 Возвращает Parsed->GroupingType
```

<a id="sym-452554"></a>

## MP4Boxes::FMP4BoxSGPD::GetGroupDescriptionEntries

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2071 · function

```
const TArray<TConstArrayView<uint8>> & MP4Boxes::FMP4BoxSGPD::GetGroupDescriptionEntries()
```

Границы Ctags · строки 2071–2075

```
2073 Вызывает ParseIfRequired()
2074 Возвращает Parsed->GroupDescriptionEntries
```

<a id="sym-452555"></a>

## MP4Boxes::FMP4BoxSGPD::GetDefaultGroupDescriptionIndex

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2076 · function

```
uint32 MP4Boxes::FMP4BoxSGPD::GetDefaultGroupDescriptionIndex()
```

AST · строки 2076–2080

```
2078 Вызывает ParseIfRequired()
2079 Возвращает Parsed->DefaultGroupDescriptionIndex
```

<a id="sym-452556"></a>

## MP4Boxes::FMP4BoxSBGP::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2096 · function

```
void MP4Boxes::FMP4BoxSBGP::ParseIfRequired()
```

AST · строки 2096–2127

```
2098 Если (Parsed.IsValid())
2100   Завершает вызов без значения
2102 Записывает в Parsed значение MakePimpl<FParsed>()
2103 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
2104 Вызывает ar.ReadVersionAndFlags(Parsed->Version, Parsed->Flags)
2105 Вызывает ar.Read(Parsed->GroupingType)
2106 Ветка препроцессора — #if !UE_BUILD_SHIPPING
2107   Записывает в Parsed->Name[0] значение (char) ((Parsed->GroupingType >> 24) & 255)
2108   Записывает в Parsed->Name[1] значение (char) ((Parsed->GroupingType >> 16) & 255)
2109   Записывает в Parsed->Name[2] значение (char) ((Parsed->GroupingType >> 8) & 255)
2110   Записывает в Parsed->Name[3] значение (char) ((Parsed->GroupingType >> 0) & 255)
2112 Если (Parsed->Version == 1)
2114   Вызывает ar.Read(Parsed->GroupingTypeParameter)
2116 Объявляет — uint32 entry_count;
2117 Вызывает ar.Read(entry_count)
2118 Вызывает Parsed->Entries.SetNum(entry_count)
2119 Операция — static_assert(sizeof(FEntry::sample_count) == 4);
2120 Операция — static_assert(sizeof(FEntry::group_description_index) == 4);
2121 Цикл — for(uint32 i=0; i<entry_count; ++i)
2123   Вызывает ar.Read(Parsed->Entries[i].sample_count)
2124   Обновляет Parsed->NumTotalSamples операцией += с Parsed->Entries[i].sample_count
2125   Вызывает ar.Read(Parsed->Entries[i].group_description_index)
```

<a id="sym-452557"></a>

## MP4Boxes::FMP4BoxSBGP::GetGroupingType

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2129 · function

```
uint32 MP4Boxes::FMP4BoxSBGP::GetGroupingType()
```

AST · строки 2129–2133

```
2131 Вызывает ParseIfRequired()
2132 Возвращает Parsed->GroupingType
```

<a id="sym-452558"></a>

## MP4Boxes::FMP4BoxSBGP::GetGroupingTypeParameter

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2134 · function

```
uint32 MP4Boxes::FMP4BoxSBGP::GetGroupingTypeParameter()
```

AST · строки 2134–2138

```
2136 Вызывает ParseIfRequired()
2137 Возвращает Parsed->GroupingTypeParameter
```

<a id="sym-452559"></a>

## MP4Boxes::FMP4BoxSBGP::GetEntries

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2139 · function

```
const TArray<FMP4BoxSBGP::FEntry> & MP4Boxes::FMP4BoxSBGP::GetEntries()
```

Границы Ctags · строки 2139–2143

```
2141 Вызывает ParseIfRequired()
2142 Возвращает Parsed->Entries
```

<a id="sym-452560"></a>

## MP4Boxes::FMP4BoxSBGP::GetNumTotalSamples

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2144 · function

```
uint32 MP4Boxes::FMP4BoxSBGP::GetNumTotalSamples()
```

AST · строки 2144–2148

```
2146 Вызывает ParseIfRequired()
2147 Возвращает Parsed->NumTotalSamples
```

<a id="sym-452561"></a>

## MP4Boxes::FMP4BoxMEHD::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2158 · function

```
void MP4Boxes::FMP4BoxMEHD::ParseIfRequired()
```

AST · строки 2158–2182

```
2160 Если (Parsed.IsValid())
2162   Завершает вызов без значения
2164 Записывает в Parsed значение MakePimpl<FParsed>()
2165 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
2166 Вызывает ar.ReadVersionAndFlags(Parsed->Version, Parsed->Flags)
2167 Если (Parsed->Version == 1)
2169   Вызывает ar.Read(Parsed->FragmentDuration)
2170   Если (Parsed->FragmentDuration > 0x7fffffffffffffffULL)
2172     Записывает в Parsed->FragmentDuration значение 0x7fffffffffffffffULL
2173     Вызывает UE_LOGF(LogMP4Boxes, Warning, "`mehd` version 1 fragment duration cannot be represented as a signed value. Why is it so large?")
2176 Иначе
2178   Объявляет — uint32 Value32;
2179   Вызывает ar.Read(Value32)
2180   Записывает в Parsed->FragmentDuration значение Value32
```

<a id="sym-452562"></a>

## MP4Boxes::FMP4BoxMEHD::GetFragmentDuration

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2184 · function

```
int64 MP4Boxes::FMP4BoxMEHD::GetFragmentDuration()
```

AST · строки 2184–2188

```
2186 Вызывает ParseIfRequired()
2187 Возвращает (int64) Parsed->FragmentDuration
```

<a id="sym-452563"></a>

## MP4Boxes::FMP4BoxTREX::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2202 · function

```
void MP4Boxes::FMP4BoxTREX::ParseIfRequired()
```

AST · строки 2202–2216

```
2204 Если (Parsed.IsValid())
2206   Завершает вызов без значения
2208 Записывает в Parsed значение MakePimpl<FParsed>()
2209 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
2210 Вызывает ar.ReadVersionAndFlags(Parsed->Version, Parsed->Flags)
2211 Вызывает ar.Read(Parsed->TrackID)
2212 Вызывает ar.Read(Parsed->DefaultSampleDescriptionIndex)
2213 Вызывает ar.Read(Parsed->DefaultSampleDuration)
2214 Вызывает ar.Read(Parsed->DefaultSampleSize)
2215 Вызывает ar.Read(Parsed->DefaultSampleFlags)
```

<a id="sym-452564"></a>

## MP4Boxes::FMP4BoxTREX::GetTrackID

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2218 · function

```
uint32 MP4Boxes::FMP4BoxTREX::GetTrackID()
```

AST · строки 2218–2222

```
2220 Вызывает ParseIfRequired()
2221 Возвращает Parsed->TrackID
```

<a id="sym-452565"></a>

## MP4Boxes::FMP4BoxTREX::GetDefaultSampleDescriptionIndex

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2223 · function

```
uint32 MP4Boxes::FMP4BoxTREX::GetDefaultSampleDescriptionIndex()
```

AST · строки 2223–2227

```
2225 Вызывает ParseIfRequired()
2226 Возвращает Parsed->DefaultSampleDescriptionIndex
```

<a id="sym-452566"></a>

## MP4Boxes::FMP4BoxTREX::GetDefaultSampleDuration

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2228 · function

```
uint32 MP4Boxes::FMP4BoxTREX::GetDefaultSampleDuration()
```

AST · строки 2228–2232

```
2230 Вызывает ParseIfRequired()
2231 Возвращает Parsed->DefaultSampleDuration
```

<a id="sym-452567"></a>

## MP4Boxes::FMP4BoxTREX::GetDefaultSampleSize

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2233 · function

```
uint32 MP4Boxes::FMP4BoxTREX::GetDefaultSampleSize()
```

AST · строки 2233–2237

```
2235 Вызывает ParseIfRequired()
2236 Возвращает Parsed->DefaultSampleSize
```

<a id="sym-452568"></a>

## MP4Boxes::FMP4BoxTREX::GetDefaultSampleFlags

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2238 · function

```
uint32 MP4Boxes::FMP4BoxTREX::GetDefaultSampleFlags()
```

AST · строки 2238–2242

```
2240 Вызывает ParseIfRequired()
2241 Возвращает Parsed->DefaultSampleFlags
```

<a id="sym-452569"></a>

## MP4Boxes::FMP4BoxMFHD::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2252 · function

```
void MP4Boxes::FMP4BoxMFHD::ParseIfRequired()
```

AST · строки 2252–2262

```
2254 Если (Parsed.IsValid())
2256   Завершает вызов без значения
2258 Записывает в Parsed значение MakePimpl<FParsed>()
2259 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
2260 Вызывает ar.ReadVersionAndFlags(Parsed->Version, Parsed->Flags)
2261 Вызывает ar.Read(Parsed->SequenceNumber)
```

<a id="sym-452570"></a>

## MP4Boxes::FMP4BoxMFHD::GetSequenceNumber

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2264 · function

```
uint32 MP4Boxes::FMP4BoxMFHD::GetSequenceNumber()
```

AST · строки 2264–2268

```
2266 Вызывает ParseIfRequired()
2267 Возвращает Parsed->SequenceNumber
```

<a id="sym-452571"></a>

## MP4Boxes::FMP4BoxTFHD::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2283 · function

```
void MP4Boxes::FMP4BoxTFHD::ParseIfRequired()
```

AST · строки 2283–2313

```
2285 Если (Parsed.IsValid())
2287   Завершает вызов без значения
2289 Записывает в Parsed значение MakePimpl<FParsed>()
2290 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
2291 Вызывает ar.ReadVersionAndFlags(Parsed->Version, Parsed->Flags)
2292 Вызывает ar.Read(Parsed->TrackID)
2293 Если ((Parsed->Flags & 1) != 0)
2295   Вызывает ar.Read(Parsed->BaseDataOffset)
2297 Если ((Parsed->Flags & 2) != 0)
2299   Вызывает ar.Read(Parsed->SampleDescriptionIndex)
2301 Если ((Parsed->Flags & 8) != 0)
2303   Вызывает ar.Read(Parsed->DefaultSampleDuration)
2305 Если ((Parsed->Flags & 16) != 0)
2307   Вызывает ar.Read(Parsed->DefaultSampleSize)
2309 Если ((Parsed->Flags & 32) != 0)
2311   Вызывает ar.Read(Parsed->DefaultSampleFlags)
```

<a id="sym-452572"></a>

## MP4Boxes::FMP4BoxTFHD::GetTrackID

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2315 · function

```
uint32 MP4Boxes::FMP4BoxTFHD::GetTrackID()
```

AST · строки 2315–2319

```
2317 Вызывает ParseIfRequired()
2318 Возвращает Parsed->TrackID
```

<a id="sym-452573"></a>

## MP4Boxes::FMP4BoxTFHD::HasBaseDataOffset

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2321 · function

```
bool MP4Boxes::FMP4BoxTFHD::HasBaseDataOffset()
```

AST · строки 2321–2325

```
2323 Вызывает ParseIfRequired()
2324 Возвращает (Parsed->Flags & 0x000001) != 0
```

<a id="sym-452574"></a>

## MP4Boxes::FMP4BoxTFHD::GetBaseDataOffset

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2326 · function

```
uint64 MP4Boxes::FMP4BoxTFHD::GetBaseDataOffset()
```

AST · строки 2326–2330

```
2328 Вызывает ParseIfRequired()
2329 Возвращает Parsed->BaseDataOffset
```

<a id="sym-452575"></a>

## MP4Boxes::FMP4BoxTFHD::HasSampleDescriptionIndex

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2332 · function

```
bool MP4Boxes::FMP4BoxTFHD::HasSampleDescriptionIndex()
```

AST · строки 2332–2336

```
2334 Вызывает ParseIfRequired()
2335 Возвращает (Parsed->Flags & 0x000002) != 0
```

<a id="sym-452576"></a>

## MP4Boxes::FMP4BoxTFHD::GetSampleDescriptionIndex

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2337 · function

```
uint32 MP4Boxes::FMP4BoxTFHD::GetSampleDescriptionIndex()
```

AST · строки 2337–2341

```
2339 Вызывает ParseIfRequired()
2340 Возвращает Parsed->SampleDescriptionIndex
```

<a id="sym-452577"></a>

## MP4Boxes::FMP4BoxTFHD::HasDefaultSampleDuration

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2343 · function

```
bool MP4Boxes::FMP4BoxTFHD::HasDefaultSampleDuration()
```

AST · строки 2343–2347

```
2345 Вызывает ParseIfRequired()
2346 Возвращает (Parsed->Flags & 0x000008) != 0
```

<a id="sym-452578"></a>

## MP4Boxes::FMP4BoxTFHD::GetDefaultSampleDuration

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2348 · function

```
uint32 MP4Boxes::FMP4BoxTFHD::GetDefaultSampleDuration()
```

AST · строки 2348–2352

```
2350 Вызывает ParseIfRequired()
2351 Возвращает Parsed->DefaultSampleDuration
```

<a id="sym-452579"></a>

## MP4Boxes::FMP4BoxTFHD::HasDefaultSampleSize

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2354 · function

```
bool MP4Boxes::FMP4BoxTFHD::HasDefaultSampleSize()
```

AST · строки 2354–2358

```
2356 Вызывает ParseIfRequired()
2357 Возвращает (Parsed->Flags & 0x000010) != 0
```

<a id="sym-452580"></a>

## MP4Boxes::FMP4BoxTFHD::GetDefaultSampleSize

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2359 · function

```
uint32 MP4Boxes::FMP4BoxTFHD::GetDefaultSampleSize()
```

AST · строки 2359–2363

```
2361 Вызывает ParseIfRequired()
2362 Возвращает Parsed->DefaultSampleSize
```

<a id="sym-452581"></a>

## MP4Boxes::FMP4BoxTFHD::HasDefaultSampleFlags

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2365 · function

```
bool MP4Boxes::FMP4BoxTFHD::HasDefaultSampleFlags()
```

AST · строки 2365–2369

```
2367 Вызывает ParseIfRequired()
2368 Возвращает (Parsed->Flags & 0x000020) != 0
```

<a id="sym-452582"></a>

## MP4Boxes::FMP4BoxTFHD::GetDefaultSampleFlags

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2370 · function

```
uint32 MP4Boxes::FMP4BoxTFHD::GetDefaultSampleFlags()
```

AST · строки 2370–2374

```
2372 Вызывает ParseIfRequired()
2373 Возвращает Parsed->DefaultSampleFlags
```

<a id="sym-452583"></a>

## MP4Boxes::FMP4BoxTFHD::IsDurationEmpty

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2376 · function

```
bool MP4Boxes::FMP4BoxTFHD::IsDurationEmpty()
```

AST · строки 2376–2380

```
2378 Вызывает ParseIfRequired()
2379 Возвращает (Parsed->Flags & 0x010000) != 0
```

<a id="sym-452584"></a>

## MP4Boxes::FMP4BoxTFHD::IsMoofDefaultBase

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2382 · function

```
bool MP4Boxes::FMP4BoxTFHD::IsMoofDefaultBase()
```

AST · строки 2382–2386

```
2384 Вызывает ParseIfRequired()
2385 Возвращает (Parsed->Flags & 0x020000) != 0
```

<a id="sym-452585"></a>

## MP4Boxes::FMP4BoxTFDT::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2396 · function

```
void MP4Boxes::FMP4BoxTFDT::ParseIfRequired()
```

AST · строки 2396–2415

```
2398 Если (Parsed.IsValid())
2400   Завершает вызов без значения
2402 Записывает в Parsed значение MakePimpl<FParsed>()
2403 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
2404 Вызывает ar.ReadVersionAndFlags(Parsed->Version, Parsed->Flags)
2405 Если (Parsed->Version == 1)
2407   Вызывает ar.Read(Parsed->BaseMediaDecodeTime)
2409 Иначе
2411   Объявляет — uint32 Value32;
2412   Вызывает ar.Read(Value32)
2413   Записывает в Parsed->BaseMediaDecodeTime значение Value32
```

<a id="sym-452586"></a>

## MP4Boxes::FMP4BoxTFDT::GetBaseMediaDecodeTime

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2417 · function

```
uint64 MP4Boxes::FMP4BoxTFDT::GetBaseMediaDecodeTime()
```

AST · строки 2417–2421

```
2419 Вызывает ParseIfRequired()
2420 Возвращает Parsed->BaseMediaDecodeTime
```

<a id="sym-452587"></a>

## MP4Boxes::FMP4BoxTRUN::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2439 · function

```
void MP4Boxes::FMP4BoxTRUN::ParseIfRequired()
```

AST · строки 2439–2522

```
2441 Если (Parsed.IsValid())
2443   Завершает вызов без значения
2445 Записывает в Parsed значение MakePimpl<FParsed>()
2446 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
2447 Вызывает ar.ReadVersionAndFlags(Parsed->Version, Parsed->Flags)
2448 Вызывает ar.Read(Parsed->SampleCount)
2449 Если ((Parsed->Flags & 1) != 0)
2451   Вызывает ar.Read(Parsed->DataOffset)
2453 Если ((Parsed->Flags & 4) != 0)
2455   Вызывает ar.Read(Parsed->FirstSampleFlags)
2457 Если (Parsed->SampleCount)
2459   Если ((Parsed->Flags & 0x100) != 0)
2461     Вызывает Parsed->SampleDurations.SetNumUninitialized(Parsed->SampleCount)
2463   Если ((Parsed->Flags & 0x200) != 0)
2465     Вызывает Parsed->SampleSizes.SetNumUninitialized(Parsed->SampleCount)
2467   Если ((Parsed->Flags & 0x400) != 0)
2469     Вызывает Parsed->SampleFlags.SetNumUninitialized(Parsed->SampleCount)
2471   Если ((Parsed->Flags & 0x800) != 0)
2473     Вызывает Parsed->SampleCompositionTimeOffsets.SetNumUninitialized(Parsed->SampleCount)
2475   Цикл — for(uint32 i=0; i<Parsed->SampleCount; ++i)
2477     Если ((Parsed->Flags & 0x100) != 0)
2479       Объявляет — uint32 dur;
2480       Вызывает ar.Read(dur)
2481       Записывает в Parsed->SampleDurations[i] значение dur
2482       Обновляет Parsed->TotalDuration операцией += с dur
2484     Если ((Parsed->Flags & 0x200) != 0)
2486       Объявляет — uint32 sz;
2487       Вызывает ar.Read(sz)
2488       Записывает в Parsed->SampleSizes[i] значение sz
2489       Обновляет Parsed->TotalSampleSize операцией += с sz
2491     Если ((Parsed->Flags & 0x400) != 0)
2493       Вызывает ar.Read(Parsed->SampleFlags[i])
2495     Если ((Parsed->Flags & 0x800) != 0)
2497       Если (Parsed->Version == 0)
2499         Объявляет — uint32 Value32;
2500         Вызывает ar.Read(Value32)
2508         Если (Value32 > 0x7fffffffU)
2510           Вызывает UE_LOGF(LogMP4Boxes, Warning, "`trun` version 0 time value cannot be represented as a signed value. Why is it so large?")
2511           Записывает в Value32 значение 0x7fffffffU
2513         Записывает в Parsed->SampleCompositionTimeOffsets[i] значение (int32)Value32
2515       Иначе
2517         Вызывает ar.Read(Parsed->SampleCompositionTimeOffsets[i])
```

<a id="sym-452588"></a>

## MP4Boxes::FMP4BoxTRUN::GetNumberOfSamples

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2524 · function

```
uint32 MP4Boxes::FMP4BoxTRUN::GetNumberOfSamples()
```

AST · строки 2524–2528

```
2526 Вызывает ParseIfRequired()
2527 Возвращает Parsed->SampleCount
```

<a id="sym-452589"></a>

## MP4Boxes::FMP4BoxTRUN::HasSampleOffset

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2529 · function

```
bool MP4Boxes::FMP4BoxTRUN::HasSampleOffset()
```

AST · строки 2529–2533

```
2531 Вызывает ParseIfRequired()
2532 Возвращает (Parsed->Flags & 0x000001) != 0
```

<a id="sym-452590"></a>

## MP4Boxes::FMP4BoxTRUN::GetSampleOffset

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2534 · function

```
int32 MP4Boxes::FMP4BoxTRUN::GetSampleOffset()
```

AST · строки 2534–2538

```
2536 Вызывает ParseIfRequired()
2537 Возвращает Parsed->DataOffset
```

<a id="sym-452591"></a>

## MP4Boxes::FMP4BoxTRUN::HasFirstSampleFlags

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2539 · function

```
bool MP4Boxes::FMP4BoxTRUN::HasFirstSampleFlags()
```

AST · строки 2539–2543

```
2541 Вызывает ParseIfRequired()
2542 Возвращает (Parsed->Flags & 0x000004) != 0
```

<a id="sym-452592"></a>

## MP4Boxes::FMP4BoxTRUN::GetFirstSampleFlags

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2544 · function

```
uint32 MP4Boxes::FMP4BoxTRUN::GetFirstSampleFlags()
```

AST · строки 2544–2548

```
2546 Вызывает ParseIfRequired()
2547 Возвращает Parsed->FirstSampleFlags
```

<a id="sym-452593"></a>

## MP4Boxes::FMP4BoxTRUN::HasSampleDurations

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2549 · function

```
bool MP4Boxes::FMP4BoxTRUN::HasSampleDurations()
```

AST · строки 2549–2553

```
2551 Вызывает ParseIfRequired()
2552 Возвращает (Parsed->Flags & 0x000100) != 0
```

<a id="sym-452594"></a>

## MP4Boxes::FMP4BoxTRUN::GetSampleDurations

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2554 · function

```
const TArray<uint32> & MP4Boxes::FMP4BoxTRUN::GetSampleDurations()
```

Границы Ctags · строки 2554–2558

```
2556 Вызывает ParseIfRequired()
2557 Возвращает Parsed->SampleDurations
```

<a id="sym-452595"></a>

## MP4Boxes::FMP4BoxTRUN::HasSampleSizes

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2559 · function

```
bool MP4Boxes::FMP4BoxTRUN::HasSampleSizes()
```

AST · строки 2559–2563

```
2561 Вызывает ParseIfRequired()
2562 Возвращает (Parsed->Flags & 0x000200) != 0
```

<a id="sym-452596"></a>

## MP4Boxes::FMP4BoxTRUN::GetSampleSizes

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2564 · function

```
const TArray<uint32> & MP4Boxes::FMP4BoxTRUN::GetSampleSizes()
```

Границы Ctags · строки 2564–2568

```
2566 Вызывает ParseIfRequired()
2567 Возвращает Parsed->SampleSizes
```

<a id="sym-452597"></a>

## MP4Boxes::FMP4BoxTRUN::GetTotalSampleSize

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2569 · function

```
int64 MP4Boxes::FMP4BoxTRUN::GetTotalSampleSize()
```

AST · строки 2569–2573

```
2571 Вызывает ParseIfRequired()
2572 Возвращает Parsed->TotalSampleSize
```

<a id="sym-452598"></a>

## MP4Boxes::FMP4BoxTRUN::HasSampleFlags

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2575 · function

```
bool MP4Boxes::FMP4BoxTRUN::HasSampleFlags()
```

AST · строки 2575–2579

```
2577 Вызывает ParseIfRequired()
2578 Возвращает (Parsed->Flags & 0x000400) != 0
```

<a id="sym-452599"></a>

## MP4Boxes::FMP4BoxTRUN::GetSampleFlags

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2580 · function

```
const TArray<uint32> & MP4Boxes::FMP4BoxTRUN::GetSampleFlags()
```

Границы Ctags · строки 2580–2584

```
2582 Вызывает ParseIfRequired()
2583 Возвращает Parsed->SampleFlags
```

<a id="sym-452600"></a>

## MP4Boxes::FMP4BoxTRUN::HasSampleCompositionTimeOffsets

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2585 · function

```
bool MP4Boxes::FMP4BoxTRUN::HasSampleCompositionTimeOffsets()
```

AST · строки 2585–2589

```
2587 Вызывает ParseIfRequired()
2588 Возвращает (Parsed->Flags & 0x000800) != 0
```

<a id="sym-452601"></a>

## MP4Boxes::FMP4BoxTRUN::GetSampleCompositionTimeOffsets

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2590 · function

```
const TArray<int32> & MP4Boxes::FMP4BoxTRUN::GetSampleCompositionTimeOffsets()
```

Границы Ctags · строки 2590–2594

```
2592 Вызывает ParseIfRequired()
2593 Возвращает Parsed->SampleCompositionTimeOffsets
```

<a id="sym-452602"></a>

## MP4Boxes::FMP4BoxTRUN::GetTotalDuration

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2595 · function

```
int64 MP4Boxes::FMP4BoxTRUN::GetTotalDuration()
```

AST · строки 2595–2599

```
2597 Вызывает ParseIfRequired()
2598 Возвращает Parsed->TotalDuration
```

<a id="sym-452603"></a>

## MP4Boxes::FMP4BoxFRMA::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2606 · function

```
void MP4Boxes::FMP4BoxFRMA::ParseIfRequired()
```

AST · строки 2606–2615

```
2608 Если (Parsed.IsValid())
2610   Завершает вызов без значения
2612 Записывает в Parsed значение MakePimpl<FParsed>()
2613 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
2614 Вызывает ar.Read(Parsed->OriginalFormat)
```

<a id="sym-452604"></a>

## MP4Boxes::FMP4BoxFRMA::GetOriginalFormat

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2617 · function

```
uint32 MP4Boxes::FMP4BoxFRMA::GetOriginalFormat()
```

AST · строки 2617–2621

```
2619 Вызывает ParseIfRequired()
2620 Возвращает Parsed->OriginalFormat
```

<a id="sym-452605"></a>

## MP4Boxes::FMP4BoxSCHM::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2632 · function

```
void MP4Boxes::FMP4BoxSCHM::ParseIfRequired()
```

AST · строки 2632–2647

```
2634 Если (Parsed.IsValid())
2636   Завершает вызов без значения
2638 Записывает в Parsed значение MakePimpl<FParsed>()
2639 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
2640 Вызывает ar.ReadVersionAndFlags(Parsed->Version, Parsed->Flags)
2641 Вызывает ar.Read(Parsed->SchemeType)
2642 Вызывает ar.Read(Parsed->SchemeVersion)
2643 Если ((Parsed->Flags & 1) != 0)
2645   Вызывает ar.ReadNullTerminatedStringUTF8(Parsed->SchemeURI)
```

<a id="sym-452606"></a>

## MP4Boxes::FMP4BoxSCHM::GetSchemeType

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2649 · function

```
uint32 MP4Boxes::FMP4BoxSCHM::GetSchemeType()
```

AST · строки 2649–2653

```
2651 Вызывает ParseIfRequired()
2652 Возвращает Parsed->SchemeType
```

<a id="sym-452607"></a>

## MP4Boxes::FMP4BoxSCHM::GetSchemeVersion

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2655 · function

```
uint32 MP4Boxes::FMP4BoxSCHM::GetSchemeVersion()
```

AST · строки 2655–2659

```
2657 Вызывает ParseIfRequired()
2658 Возвращает Parsed->SchemeVersion
```

<a id="sym-452608"></a>

## MP4Boxes::FMP4BoxPSSH::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2670 · function

```
void MP4Boxes::FMP4BoxPSSH::ParseIfRequired()
```

AST · строки 2670–2695

```
2672 Если (Parsed.IsValid())
2674   Завершает вызов без значения
2676 Записывает в Parsed значение MakePimpl<FParsed>()
2677 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
2678 Вызывает ar.ReadVersionAndFlags(Parsed->Version, Parsed->Flags)
2679 Записывает в Parsed->SystemID значение MakeConstArrayView(ar.GetCurrentDataPointer(), 16)
2680 Вызывает ar.SkipBytes(16)
2681 Если (Parsed->Version > 0)
2683   Объявляет — uint32 KID_count;
2684   Вызывает ar.Read(KID_count)
2685   Вызывает Parsed->KIDs.SetNum(KID_count)
2686   Цикл — for(uint32 i=0; i<KID_count; ++i)
2688     Записывает в Parsed->KIDs[i] значение MakeConstArrayView(ar.GetCurrentDataPointer(), 16)
2689     Вызывает ar.SkipBytes(16)
2692 Объявляет — uint32 DataSize;
2693 Вызывает ar.Read(DataSize)
2694 Записывает в Parsed->Data значение MakeConstArrayView(ar.GetCurrentDataPointer(), DataSize)
```

<a id="sym-452609"></a>

## MP4Boxes::FMP4BoxPSSH::GetSystemID

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2697 · function

```
TConstArrayView<uint8> MP4Boxes::FMP4BoxPSSH::GetSystemID()
```

AST · строки 2697–2701

```
2699 Вызывает ParseIfRequired()
2700 Возвращает Parsed->SystemID
```

<a id="sym-452610"></a>

## MP4Boxes::FMP4BoxPSSH::GetKIDs

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2702 · function

```
const TArray<TConstArrayView<uint8>> & MP4Boxes::FMP4BoxPSSH::GetKIDs()
```

Границы Ctags · строки 2702–2706

```
2704 Вызывает ParseIfRequired()
2705 Возвращает Parsed->KIDs
```

<a id="sym-452611"></a>

## MP4Boxes::FMP4BoxPSSH::GetData

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2707 · function

```
TConstArrayView<uint8> MP4Boxes::FMP4BoxPSSH::GetData()
```

AST · строки 2707–2711

```
2709 Вызывает ParseIfRequired()
2710 Возвращает Parsed->Data
```

<a id="sym-452612"></a>

## MP4Boxes::FMP4BoxTENC::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2726 · function

```
void MP4Boxes::FMP4BoxTENC::ParseIfRequired()
```

AST · строки 2726–2758

```
2728 Если (Parsed.IsValid())
2730   Завершает вызов без значения
2732 Записывает в Parsed значение MakePimpl<FParsed>()
2733 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
2734 Вызывает ar.ReadVersionAndFlags(Parsed->Version, Parsed->Flags)
2735 Если (Parsed->Version == 0)
2737   Вызывает ar.SkipBytes(2)
2739 Иначе
2741   Вызывает ar.SkipBytes(1)
2742   Объявляет — uint8 Value8;
2743   Вызывает ar.Read(Value8)
2744   Записывает в Parsed->DefaultCryptByteBlock значение Value8 >> 4
2745   Записывает в Parsed->DefaultSkipByteBlock значение Value8 & 0x0f
2747 Вызывает ar.Read(Parsed->DefaultIsProtected)
2748 Вызывает ar.Read(Parsed->DefaultPerSampleIVSize)
2749 Записывает в Parsed->DefaultKID значение MakeConstArrayView(ar.GetCurrentDataPointer(), 16)
2750 Вызывает ar.SkipBytes(16)
2751 Если (Parsed->DefaultIsProtected == 1 && Parsed->DefaultPerSampleIVSize == 0)
2753   Объявляет — uint8 default_constant_IV_size;
2754   Вызывает ar.Read(default_constant_IV_size)
2755   Записывает в Parsed->DefaultConstantIV значение MakeConstArrayView(ar.GetCurrentDataPointer(), default_constant_IV_size)
2756   Вызывает ar.SkipBytes(default_constant_IV_size)
```

<a id="sym-452613"></a>

## MP4Boxes::FMP4BoxTENC::HasDefaultCryptBlockValues

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2760 · function

```
bool MP4Boxes::FMP4BoxTENC::HasDefaultCryptBlockValues()
```

AST · строки 2760–2764

```
2762 Вызывает ParseIfRequired()
2763 Возвращает Parsed->Version != 0
```

<a id="sym-452614"></a>

## MP4Boxes::FMP4BoxTENC::GetDefaultCryptByteBlock

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2765 · function

```
uint8 MP4Boxes::FMP4BoxTENC::GetDefaultCryptByteBlock()
```

AST · строки 2765–2769

```
2767 Вызывает ParseIfRequired()
2768 Возвращает Parsed->DefaultCryptByteBlock
```

<a id="sym-452615"></a>

## MP4Boxes::FMP4BoxTENC::GetDefaultSkipByteBlock

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2770 · function

```
uint8 MP4Boxes::FMP4BoxTENC::GetDefaultSkipByteBlock()
```

AST · строки 2770–2774

```
2772 Вызывает ParseIfRequired()
2773 Возвращает Parsed->DefaultSkipByteBlock
```

<a id="sym-452616"></a>

## MP4Boxes::FMP4BoxTENC::GetDefaultIsProtected

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2775 · function

```
uint8 MP4Boxes::FMP4BoxTENC::GetDefaultIsProtected()
```

AST · строки 2775–2779

```
2777 Вызывает ParseIfRequired()
2778 Возвращает Parsed->DefaultIsProtected
```

<a id="sym-452617"></a>

## MP4Boxes::FMP4BoxTENC::GetDefaultPerSampleIVSize

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2780 · function

```
uint8 MP4Boxes::FMP4BoxTENC::GetDefaultPerSampleIVSize()
```

AST · строки 2780–2784

```
2782 Вызывает ParseIfRequired()
2783 Возвращает Parsed->DefaultPerSampleIVSize
```

<a id="sym-452618"></a>

## MP4Boxes::FMP4BoxTENC::GetDefaultKID

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2785 · function

```
TConstArrayView<uint8> MP4Boxes::FMP4BoxTENC::GetDefaultKID()
```

AST · строки 2785–2789

```
2787 Вызывает ParseIfRequired()
2788 Возвращает Parsed->DefaultKID
```

<a id="sym-452619"></a>

## MP4Boxes::FMP4BoxTENC::GetDefaultConstantIV

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2790 · function

```
TConstArrayView<uint8> MP4Boxes::FMP4BoxTENC::GetDefaultConstantIV()
```

AST · строки 2790–2794

```
2792 Вызывает ParseIfRequired()
2793 Возвращает Parsed->DefaultConstantIV
```

<a id="sym-452620"></a>

## MP4Boxes::FMP4BoxSENC::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2804 · function

```
void MP4Boxes::FMP4BoxSENC::ParseIfRequired()
```

AST · строки 2804–2889

```
2806 Если (Parsed.IsValid())
2808   Завершает вызов без значения
2810 Записывает в Parsed значение MakePimpl<FParsed>()
2811 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
2812 Вызывает ar.ReadVersionAndFlags(Parsed->Version, Parsed->Flags)
2813 Объявляет — auto TencBox = ParentTENCBox.Pin();
2814 Если (TencBox)
2817   Если ((Parsed->Flags & 1) != 0)
2819     Вызывает UE_LOGF(LogMP4Boxes, Error, "The `senc` box is too old a version that is not supported")
2820     Завершает вызов без значения
2831   Если (Parsed->Version != 0)
2833     Вызывает UE_LOGF(LogMP4Boxes, Error, "At the moment only version 0 of the `senc` box is supported")
2834     Завершает вызов без значения
2838   Объявляет — const uint8 Per_Sample_IV_Size = TencBox->GetDefaultPerSampleIVSize();
2840   Объявляет — const bool senc_use_subsamples = !!(Parsed->Flags & 2);
2841   Объявляет — const bool UseSubSampleEncryption = senc_use_subsamples /*&& Parsed->Version == 0*/;
2843   Объявляет — uint32 sample_count;
2844   Вызывает ar.Read(sample_count)
2845   Вызывает Parsed->Entries.SetNum(sample_count)
2846   Цикл — for(uint32 i=0; i<sample_count; ++i)
2848     Объявляет — FEntry& e = Parsed->Entries[i];
2853     Если (Per_Sample_IV_Size)
2855       Записывает в e.IV значение MakeConstArrayView(ar.GetCurrentDataPointer(), Per_Sample_IV_Size)
2856       Вызывает ar.SkipBytes(Per_Sample_IV_Size)
2858     Иначе
2861       Записывает в e.IV значение TencBox->GetDefaultConstantIV()
2863     Если (UseSubSampleEncryption)
2865       Объявляет — uint16 subsample_count;
2866       Вызывает ar.Read(subsample_count)
2867       Вызывает e.SubSamples.SetNum(subsample_count)
2868       Цикл — for(int32 k=0; k<subsample_count; ++k)
2870         Вызывает ar.Read(e.SubSamples[k].NumClearBytes)
2871         Вызывает ar.Read(e.SubSamples[k].NumEncryptedBytes)
2885 Иначе
2887   Вызывает UE_LOGF(LogMP4Boxes, Error, "Cannot access a `senc` that has not been prepared with the corresponding `tenc`box")
```

<a id="sym-452621"></a>

## MP4Boxes::FMP4BoxSENC::Prepare

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2891 · function

```
void MP4Boxes::FMP4BoxSENC::Prepare(TWeakPtr<FMP4BoxTENC,ESPMode::ThreadSafe> InTENCBox)
```

AST · строки 2891–2895

```
2893 Записывает в ParentTENCBox значение InTENCBox
2894 Вызывает ParseIfRequired()
```

<a id="sym-452622"></a>

## MP4Boxes::FMP4BoxSENC::GetEntries

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2897 · function

```
const TArray<FMP4BoxSENC::FEntry> & MP4Boxes::FMP4BoxSENC::GetEntries()
```

Границы Ctags · строки 2897–2901

```
2899 Вызывает ParseIfRequired()
2900 Возвращает Parsed->Entries
```

<a id="sym-452623"></a>

## MP4Boxes::FMP4BoxSIDX::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2915 · function

```
void MP4Boxes::FMP4BoxSIDX::ParseIfRequired()
```

AST · строки 2915–2959

```
2917 Если (Parsed.IsValid())
2919   Завершает вызов без значения
2921 Записывает в Parsed значение MakePimpl<FParsed>()
2922 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
2923 Вызывает ar.ReadVersionAndFlags(Parsed->Version, Parsed->Flags)
2924 Вызывает ar.Read(Parsed->ReferenceID)
2925 Вызывает ar.Read(Parsed->Timescale)
2926 Если (Parsed->Version == 0)
2928   Объявляет — uint32 Value32;
2929   Вызывает ar.Read(Value32)
2930   Записывает в Parsed->EarliestPresentationTime значение Value32
2931   Вызывает ar.Read(Value32)
2932   Записывает в Parsed->FirstOffset значение Value32
2934 Иначе
2936   Вызывает ar.Read(Parsed->EarliestPresentationTime)
2937   Вызывает ar.Read(Parsed->FirstOffset)
2939 Вызывает ar.SkipBytes(2)
2940 Объявляет — uint16 reference_count;
2941 Вызывает ar.Read(reference_count)
2942 Вызывает Parsed->Entries.Reserve(reference_count)
2943 Операция — static_assert(sizeof(FEntry::SubSegmentDuration) == 4);
2944 Цикл — for(int32 i=0; i<reference_count; ++i)
2946   Объявляет — FEntry e;
2947   Объявляет — uint32 ReferenceTypeAndSize;
2948   Объявляет — uint32 SAPStartAndTypeAndDeltaTime;
2949   Вызывает ar.Read(ReferenceTypeAndSize)
2950   Вызывает ar.Read(e.SubSegmentDuration)
2951   Вызывает ar.Read(SAPStartAndTypeAndDeltaTime)
2952   Записывает в e.IsReferenceType значение ReferenceTypeAndSize >> 31
2953   Записывает в e.Size значение ReferenceTypeAndSize & 0x7fffffff
2954   Записывает в e.StartsWithSAP значение SAPStartAndTypeAndDeltaTime >> 31
2955   Записывает в e.SAPType значение (SAPStartAndTypeAndDeltaTime >> 28) & 7
2956   Записывает в e.SAPDeltaTime значение SAPStartAndTypeAndDeltaTime & 0x0fffffffU
2957   Вызывает Parsed->Entries.AddElement(MoveTemp(e))
```

<a id="sym-452624"></a>

## MP4Boxes::FMP4BoxSIDX::GetReferenceID

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2961 · function

```
uint32 MP4Boxes::FMP4BoxSIDX::GetReferenceID()
```

AST · строки 2961–2965

```
2963 Вызывает ParseIfRequired()
2964 Возвращает Parsed->ReferenceID
```

<a id="sym-452625"></a>

## MP4Boxes::FMP4BoxSIDX::GetTimescale

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2966 · function

```
uint32 MP4Boxes::FMP4BoxSIDX::GetTimescale()
```

AST · строки 2966–2970

```
2968 Вызывает ParseIfRequired()
2969 Возвращает Parsed->Timescale
```

<a id="sym-452626"></a>

## MP4Boxes::FMP4BoxSIDX::GetEarliestPresentationTime

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2971 · function

```
uint64 MP4Boxes::FMP4BoxSIDX::GetEarliestPresentationTime()
```

AST · строки 2971–2975

```
2973 Вызывает ParseIfRequired()
2974 Возвращает Parsed->EarliestPresentationTime
```

<a id="sym-452627"></a>

## MP4Boxes::FMP4BoxSIDX::GetFirstOffset

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2976 · function

```
uint64 MP4Boxes::FMP4BoxSIDX::GetFirstOffset()
```

AST · строки 2976–2980

```
2978 Вызывает ParseIfRequired()
2979 Возвращает Parsed->FirstOffset
```

<a id="sym-452628"></a>

## MP4Boxes::FMP4BoxSIDX::GetEntries

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2981 · function

```
const FMP4BoxSIDX::FEntryList & MP4Boxes::FMP4BoxSIDX::GetEntries()
```

Границы Ctags · строки 2981–2985

```
2983 Вызывает ParseIfRequired()
2984 Возвращает Parsed->Entries
```

<a id="sym-452629"></a>

## MP4Boxes::FMP4BoxMETA::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 2994 · function

```
void MP4Boxes::FMP4BoxMETA::ParseIfRequired()
```

AST · строки 2994–3029

```
2996 Если (Parsed.IsValid())
2998   Завершает вызов без значения
3000 Записывает в Parsed значение MakePimpl<FParsed>()
3001 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
3007 Объявляет — bool bIsFullBox = false;
3008 Если (BoxInfo.Data.Num() >= 12)
3010   Записывает в bIsFullBox значение BoxInfo.Data[8] == 'h' && BoxInfo.Data[9] == 'd' && BoxInfo.Data[10] == 'l' && BoxInfo.Data[11] == 'r'
3012 Если (bIsFullBox)
3014   Вызывает ar.ReadVersionAndFlags(Parsed->Version, Parsed->Flags)
3017 Цикл с условием — while(ar.GetNumBytesRemaining() >= 8)
3019   Объявляет — MP4Utilities::FMP4BoxInfo bi;
3020   Если (!ar.ParseIntoBoxInfo(bi, BoxInfo.Offset + BoxInfo.DataOffset + ar.GetCurrentOffset()))
3022     Вызывает UE_LOGF(LogMP4Boxes, Error, "Failed to parse `meta` box!")
3023     Завершает вызов без значения
3025   Объявляет — TSharedPtr<FMP4BoxBase, ESPMode::ThreadSafe> ChildBox = FMP4BoxFactory::Get().Create(AsWeak(), bi);
3026   Вызывает AddChildBox(MoveTemp(ChildBox))
3027   Вызывает ar.SkipBytes(bi.Data.Num())
```

<a id="sym-452630"></a>

## MP4Boxes::FMP4BoxMETA::GetHandler

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 3031 · function

```
TSharedPtr<FMP4BoxHDLR,ESPMode::ThreadSafe> MP4Boxes::FMP4BoxMETA::GetHandler()
```

AST · строки 3031–3035

```
3033 Вызывает ParseIfRequired()
3034 Возвращает FindBoxRecursive<FMP4BoxHDLR>(MP4Utilities::MakeBoxAtom('h','d','l','r'), 0)
```

<a id="sym-452631"></a>

## MP4Boxes::FMP4BoxPRFT::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 3046 · function

```
void MP4Boxes::FMP4BoxPRFT::ParseIfRequired()
```

AST · строки 3046–3067

```
3048 Если (Parsed.IsValid())
3050   Завершает вызов без значения
3052 Записывает в Parsed значение MakePimpl<FParsed>()
3053 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
3054 Вызывает ar.ReadVersionAndFlags(Parsed->Version, Parsed->Flags)
3055 Вызывает ar.Read(Parsed->ReferenceTrackID)
3056 Вызывает ar.Read(Parsed->NTPTimestamp)
3057 Если (Parsed->Version == 0)
3059   Объявляет — uint32 v;
3060   Вызывает ar.Read(v)
3061   Записывает в Parsed->MediaTime значение v
3063 Иначе
3065   Вызывает ar.Read(Parsed->MediaTime)
```

<a id="sym-452632"></a>

## MP4Boxes::FMP4BoxPRFT::GetFlags

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 3069 · function

```
uint32 MP4Boxes::FMP4BoxPRFT::GetFlags()
```

AST · строки 3069–3073

```
3071 Вызывает ParseIfRequired()
3072 Возвращает Parsed->Flags
```

<a id="sym-452633"></a>

## MP4Boxes::FMP4BoxPRFT::GetReferenceTrackID

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 3074 · function

```
uint32 MP4Boxes::FMP4BoxPRFT::GetReferenceTrackID()
```

AST · строки 3074–3078

```
3076 Вызывает ParseIfRequired()
3077 Возвращает Parsed->ReferenceTrackID
```

<a id="sym-452634"></a>

## MP4Boxes::FMP4BoxPRFT::GetNTPTimestamp

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 3079 · function

```
uint64 MP4Boxes::FMP4BoxPRFT::GetNTPTimestamp()
```

AST · строки 3079–3083

```
3081 Вызывает ParseIfRequired()
3082 Возвращает Parsed->NTPTimestamp
```

<a id="sym-452635"></a>

## MP4Boxes::FMP4BoxPRFT::GetMediaTime

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 3084 · function

```
uint64 MP4Boxes::FMP4BoxPRFT::GetMediaTime()
```

AST · строки 3084–3088

```
3086 Вызывает ParseIfRequired()
3087 Возвращает Parsed->MediaTime
```

<a id="sym-452636"></a>

## MP4Boxes::FMP4BoxEMSG::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 3103 · function

```
void MP4Boxes::FMP4BoxEMSG::ParseIfRequired()
```

AST · строки 3103–3137

```
3105 Если (Parsed.IsValid())
3107   Завершает вызов без значения
3109 Записывает в Parsed значение MakePimpl<FParsed>()
3110 Объявляет — MP4Utilities::FMP4AtomReader ar(BoxInfo.Data);
3111 Вызывает ar.ReadVersionAndFlags(Parsed->Version, Parsed->Flags)
3112 Если (Parsed->Version == 0)
3114   Вызывает ar.ReadNullTerminatedStringUTF8(Parsed->SchemeIdUri)
3115   Вызывает ar.ReadNullTerminatedStringUTF8(Parsed->Value)
3116   Вызывает ar.Read(Parsed->Timescale)
3117   Объявляет — uint32 PresentationTimeDelta;
3118   Вызывает ar.Read(PresentationTimeDelta)
3119   Записывает в Parsed->PresentationTimeOrDelta значение PresentationTimeDelta
3120   Вызывает ar.Read(Parsed->EventDuration)
3121   Вызывает ar.Read(Parsed->ID)
3123 Иначе
3125   Вызывает ar.Read(Parsed->Timescale)
3126   Вызывает ar.Read(Parsed->PresentationTimeOrDelta)
3127   Вызывает ar.Read(Parsed->EventDuration)
3128   Вызывает ar.Read(Parsed->ID)
3129   Вызывает ar.ReadNullTerminatedStringUTF8(Parsed->SchemeIdUri)
3130   Вызывает ar.ReadNullTerminatedStringUTF8(Parsed->Value)
3132 Если (ar.GetNumBytesRemaining())
3134   Вызывает Parsed->MessageData.SetNumUninitialized(ar.GetNumBytesRemaining())
3135   Вызывает ar.ReadBytes(Parsed->MessageData.GetData(), ar.GetNumBytesRemaining())
```

<a id="sym-452637"></a>

## MP4Boxes::FMP4BoxEMSG::GetVersion

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 3139 · function

```
uint8 MP4Boxes::FMP4BoxEMSG::GetVersion()
```

AST · строки 3139–3143

```
3141 Вызывает ParseIfRequired()
3142 Возвращает Parsed->Version
```

<a id="sym-452638"></a>

## MP4Boxes::FMP4BoxEMSG::GetSchemeIdUri

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 3144 · function

```
FString MP4Boxes::FMP4BoxEMSG::GetSchemeIdUri()
```

AST · строки 3144–3148

```
3146 Вызывает ParseIfRequired()
3147 Возвращает Parsed->SchemeIdUri
```

<a id="sym-452639"></a>

## MP4Boxes::FMP4BoxEMSG::GetValue

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 3149 · function

```
FString MP4Boxes::FMP4BoxEMSG::GetValue()
```

AST · строки 3149–3153

```
3151 Вызывает ParseIfRequired()
3152 Возвращает Parsed->Value
```

<a id="sym-452640"></a>

## MP4Boxes::FMP4BoxEMSG::GetTimescale

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 3154 · function

```
uint32 MP4Boxes::FMP4BoxEMSG::GetTimescale()
```

AST · строки 3154–3158

```
3156 Вызывает ParseIfRequired()
3157 Возвращает Parsed->Timescale
```

<a id="sym-452641"></a>

## MP4Boxes::FMP4BoxEMSG::GetPresentationTimeDelta

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 3159 · function

```
uint32 MP4Boxes::FMP4BoxEMSG::GetPresentationTimeDelta()
```

AST · строки 3159–3163

```
3161 Вызывает ParseIfRequired()
3162 Возвращает (uint32)Parsed->PresentationTimeOrDelta
```

<a id="sym-452642"></a>

## MP4Boxes::FMP4BoxEMSG::GetPresentationTime

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 3164 · function

```
uint64 MP4Boxes::FMP4BoxEMSG::GetPresentationTime()
```

AST · строки 3164–3168

```
3166 Вызывает ParseIfRequired()
3167 Возвращает Parsed->PresentationTimeOrDelta
```

<a id="sym-452643"></a>

## MP4Boxes::FMP4BoxEMSG::GetEventDuration

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 3169 · function

```
uint32 MP4Boxes::FMP4BoxEMSG::GetEventDuration()
```

AST · строки 3169–3173

```
3171 Вызывает ParseIfRequired()
3172 Возвращает Parsed->EventDuration
```

<a id="sym-452644"></a>

## MP4Boxes::FMP4BoxEMSG::GetID

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 3174 · function

```
uint32 MP4Boxes::FMP4BoxEMSG::GetID()
```

AST · строки 3174–3178

```
3176 Вызывает ParseIfRequired()
3177 Возвращает Parsed->ID
```

<a id="sym-452645"></a>

## MP4Boxes::FMP4BoxEMSG::GetMessageData

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 3179 · function

```
TConstArrayView<uint8> MP4Boxes::FMP4BoxEMSG::GetMessageData()
```

AST · строки 3179–3183

```
3181 Вызывает ParseIfRequired()
3182 Возвращает Parsed->MessageData
```

<a id="sym-452646"></a>

## MP4Boxes::FMP4BoxFactory::Get

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 3217 · function

```
FMP4BoxFactory & MP4Boxes::FMP4BoxFactory::Get()
```

Границы Ctags · строки 3217–3221

```
3219 Объявляет — static FMP4BoxFactory Factory;
3220 Возвращает Factory
```

<a id="sym-452647"></a>

## MP4Boxes::FMP4BoxFactory::FMP4BoxFactory

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 3223 · function

```
MP4Boxes::FMP4BoxFactory::FMP4BoxFactory()
```

AST · строки 3223–3329

```
3225 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('f','t','y','p'), &FMP4BoxFTYP::Create)
3226 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('s','t','y','p'), &FMP4BoxSTYP::Create)
3227 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('m','o','o','v'), &FMP4BoxMOOV::Create)
3228 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('m','v','h','d'), &FMP4BoxMVHD::Create)
3229 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('t','r','a','k'), &FMP4BoxTRAK::Create)
3230 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('t','k','h','d'), &FMP4BoxTKHD::Create)
3231 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('t','r','e','f'), &FMP4BoxTREF::Create)
3232 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('e','d','t','s'), &FMP4BoxEDTS::Create)
3233 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('e','l','s','t'), &FMP4BoxELST::Create)
3234 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('m','d','i','a'), &FMP4BoxMDIA::Create)
3235 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('m','d','h','d'), &FMP4BoxMDHD::Create)
3236 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('h','d','l','r'), &FMP4BoxHDLR::Create)
3237 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('e','l','n','g'), &FMP4BoxELNG::Create)
3238 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('m','i','n','f'), &FMP4BoxMINF::Create)
3239 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('d','i','n','f'), &FMP4BoxDINF::Create)
3240 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('d','r','e','f'), &FMP4BoxDREF::Create)
3241 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('s','t','b','l'), &FMP4BoxSTBL::Create)
3242 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('s','t','s','d'), &FMP4BoxSTSD::Create)
3243 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('s','t','t','s'), &FMP4BoxSTTS::Create)
3244 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('c','t','t','s'), &FMP4BoxCTTS::Create)
3245 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('c','s','l','g'), &FMP4BoxCSLG::Create)
3246 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('s','t','s','s'), &FMP4BoxSTSS::Create)
3247 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('s','d','t','p'), &FMP4BoxSDTP::Create)
3248 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('s','t','s','c'), &FMP4BoxSTSC::Create)
3249 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('s','t','s','z'), &FMP4BoxSTSZ::Create)
3250 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('s','t','z','2'), &FMP4BoxSTSZ::Create)
3251 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('s','t','c','o'), &FMP4BoxSTCO::Create)
3252 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('c','o','6','4'), &FMP4BoxSTCO::Create)
3253 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('s','u','b','s'), &FMP4BoxSUBS::Create)
3254 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('s','a','i','z'), &FMP4BoxSAIZ::Create)
3255 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('s','a','i','o'), &FMP4BoxSAIO::Create)
3256 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('s','g','p','d'), &FMP4BoxSGPD::Create)
3257 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('s','b','g','p'), &FMP4BoxSBGP::Create)
3259 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('m','v','e','x'), &FMP4BoxMVEX::Create)
3260 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('m','e','h','d'), &FMP4BoxMEHD::Create)
3261 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('t','r','e','x'), &FMP4BoxTREX::Create)
3262 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('p','r','f','t'), &FMP4BoxPRFT::Create)
3263 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('l','e','v','a'), &FMP4BoxLEVA::Create)
3264 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('m','o','o','f'), &FMP4BoxMOOF::Create)
3265 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('m','f','h','d'), &FMP4BoxMFHD::Create)
3266 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('t','r','a','f'), &FMP4BoxTRAF::Create)
3267 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('t','f','h','d'), &FMP4BoxTFHD::Create)
3268 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('t','r','u','n'), &FMP4BoxTRUN::Create)
3269 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('m','f','r','a'), &FMP4BoxMFRA::Create)
3270 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('t','f','r','a'), &FMP4BoxTFRA::Create)
3271 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('m','f','r','o'), &FMP4BoxMFRO::Create)
3272 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('t','f','d','t'), &FMP4BoxTFDT::Create)
3273 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('s','i','d','x'), &FMP4BoxSIDX::Create)
3274 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('s','s','i','x'), &FMP4BoxSSIX::Create)
3276 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('f','r','e','e'), &FMP4BoxFREE::Create)
3277 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('s','k','i','p'), &FMP4BoxFREE::Create)
3278 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('u','d','t','a'), &FMP4BoxUDTA::Create)
3279 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('m','e','t','a'), &FMP4BoxMETA::Create)
3281 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('v','m','h','d'), &FMP4BoxVMHD::Create)
3282 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('s','m','h','d'), &FMP4BoxSMHD::Create)
3283 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('n','m','h','d'), &FMP4BoxNMHD::Create)
3284 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('s','t','h','d'), &FMP4BoxSTHD::Create)
3286 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('g','m','h','d'), &FMP4BoxGMHD::Create)
3287 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('t','a','p','t'), &FMP4BoxTAPT::Create)
3289 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('c','o','l','r'), &FMP4BoxCOLR::Create)
3290 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('c','l','l','i'), &FMP4BoxCLLI::Create)
3291 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('m','d','c','v'), &FMP4BoxMDCV::Create)
3292 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('b','t','r','t'), &FMP4BoxBTRT::Create)
3293 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('p','a','s','p'), &FMP4BoxPASP::Create)
3294 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('s','r','a','t'), &FMP4BoxSRAT::Create)
3296 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('s','i','n','f'), &FMP4BoxSINF::Create)
3297 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('f','r','m','a'), &FMP4BoxFRMA::Create)
3298 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('s','c','h','m'), &FMP4BoxSCHM::Create)
3299 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('s','c','h','i'), &FMP4BoxSCHI::Create)
3301 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('p','s','s','h'), &FMP4BoxPSSH::Create)
3302 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('t','e','n','c'), &FMP4BoxTENC::Create)
3303 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('s','e','n','c'), &FMP4BoxSENC::Create)
3305 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('e','m','s','g'), &FMP4BoxEMSG::Create)
3308 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('m','d','a','t'), &FMP4BoxBase::Create)
3314 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('a','v','c','C'), &FMP4BoxAVCC::Create)
3315 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('h','v','c','C'), &FMP4BoxHVCC::Create)
3316 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('d','v','c','C'), &FMP4BoxDVCC::Create)
3317 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('d','v','v','C'), &FMP4BoxDVCC::Create)
3318 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('d','v','w','C'), &FMP4BoxDVCC::Create)
3319 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('d','a','c','3'), &FMP4BoxDAC3::Create)
3320 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('d','e','c','3'), &FMP4BoxDEC3::Create)
3321 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('i','o','d','s'), &FMP4BoxIODS::Create)
3322 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('e','s','d','s'), &FMP4BoxESDS::Create)
3323 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('w','a','v','e'), &FMP4BoxWAVE::Create)
3324 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('d','f','L','a'), &FMP4BoxDFLA::Create)
3325 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('d','O','p','s'), &FMP4BoxDOPS::Create)
3326 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('v','p','c','C'), &FMP4BoxVPCC::Create)
3327 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('a','v','1','C'), &FMP4BoxAV1C::Create)
3328 Вызывает FactoryMap.Add(MP4Utilities::MakeBoxAtom('a','p','v','C'), &FMP4BoxAPVC::Create)
```

<a id="sym-452648"></a>

## MP4Boxes::FMP4BoxFactory::Create

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Boxes.cpp, строка 3330 · function

```
TSharedPtr<FMP4BoxBase,ESPMode::ThreadSafe> MP4Boxes::FMP4BoxFactory::Create(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 3330–3378

```
3332 Если (auto Factory = FactoryMap.Find(InBoxInfo.Type))
3334   Возвращает (*Factory)(InParent, InBoxInfo)
3338 Если (InBoxInfo.Type == MP4Utilities::MakeBoxAtom('u','u','i','d'))
3340   Объявляет — static const uint8 UUID_atom[16] { 0x00,0x00,0x00,0x00,0x00,0x11,0x00,0x10,0x80,0x00,0x00,0xAA,0x00,0x38,0x9B,0x71 };
3341   Объявляет — static const uint8 UUID_pssh[16] { 0xD0,0x8A,0x4F,0x18,0x10,0xF3,0x4A,0x82,0xB6,0xC8,0x32,0xD8,0xAB,0xA1,0x83,0xD3 };
3342   Объявляет — static const uint8 UUID_tenc[16] { 0x89,0x74,0xDB,0xCE,0x7B,0xE7,0x4C,0x51,0x84,0xF9,0x71,0x48,0xF9,0x88,0x25,0x54 };
3343   Объявляет — static const uint8 UUID_senc[16] { 0xA2,0x39,0x4F,0x52,0x5A,0x9B,0x4F,0x14,0xA2,0x44,0x6C,0x42,0x7C,0x64,0x8D,0xF4 };
3344   Если (FMemory::Memcmp(InBoxInfo.UUID+4, UUID_atom+4, 12) == 0)
3347     Вызывает UE_LOGF(LogMP4Boxes, Error, "A `uuid` box that uses the long form of a well known atom is not supported")
3350   Иначе
3350     Если (FMemory::Memcmp(InBoxInfo.UUID, UUID_pssh, 16) == 0)
3352       Объявляет — MP4Utilities::FMP4BoxInfo WellKnown(InBoxInfo);
3353       Записывает в WellKnown.Type значение MP4Utilities::MakeBoxAtom('p','s','s','h')
3354       Возвращает FMP4BoxPSSH::Create(InParent, WellKnown)
3356     Иначе
3356       Если (FMemory::Memcmp(InBoxInfo.UUID, UUID_tenc, 16) == 0)
3358         Объявляет — MP4Utilities::FMP4BoxInfo WellKnown(InBoxInfo);
3359         Записывает в WellKnown.Type значение MP4Utilities::MakeBoxAtom('t','e','n','c')
3360         Возвращает FMP4BoxTENC::Create(InParent, WellKnown)
3362       Иначе
3362         Если (FMemory::Memcmp(InBoxInfo.UUID, UUID_senc, 16) == 0)
3364           Объявляет — MP4Utilities::FMP4BoxInfo WellKnown(InBoxInfo);
3365           Записывает в WellKnown.Type значение MP4Utilities::MakeBoxAtom('s','e','n','c')
3366           Возвращает FMP4BoxSENC::Create(InParent, WellKnown)
3368         Иначе
3371           Возвращает FMP4BoxBase::Create(InParent, InBoxInfo)
3377 Возвращает FMP4BoxBase::Create(InParent, InBoxInfo)
```

<a id="sym-452649"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4BoxesModule.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogMP4Boxes)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-452650"></a>

## FMP4BoxesModule::StartupModule

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4BoxesModule.cpp, строка 14 · function

```
void FMP4BoxesModule::StartupModule()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-452651"></a>

## FMP4BoxesModule::ShutdownModule

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4BoxesModule.cpp, строка 18 · function

```
void FMP4BoxesModule::ShutdownModule()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-452652"></a>

## FMP4BoxesModule::SupportsDynamicReloading

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4BoxesModule.cpp, строка 22 · function

```
bool FMP4BoxesModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 22–25

```
24 Возвращает false
```

<a id="sym-452653"></a>

## IMPLEMENT_MODULE

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4BoxesModule.cpp, строка 30 · prototype

```
IMPLEMENT_MODULE(FMP4BoxesModule,MP4Boxes)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-452654"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4BoxesModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMP4Boxes,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-452655"></a>

## MP4Boxes::FMP4Track::FFragmentInfo::Prepare

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Track.cpp, строка 9 · function

```
bool MP4Boxes::FMP4Track::FFragmentInfo::Prepare(const TSharedPtr<FMP4BoxTRAK,ESPMode::ThreadSafe> & InTrakBox,const TSharedPtr<FMP4BoxMVEX,ESPMode::ThreadSafe> & InMvexBox,const TArray<TSharedPtr<FMP4BoxBase>> & InAllRootBoxes)
```

Границы Ctags · строки 9–93

```
11 Если (bHasBeenPrepared)
13   Возвращает true
15 Если (!InTrakBox || !InMvexBox || InAllRootBoxes.IsEmpty())
17   Возвращает false
19 Записывает в TkhdBox значение InTrakBox->FindBoxRecursive<FMP4BoxTKHD>(MP4Utilities::MakeBoxAtom('t','k','h','d'), 0)
20 Записывает в MdhdBox значение InTrakBox->FindBoxRecursive<FMP4BoxMDHD>(MP4Utilities::MakeBoxAtom('m','d','h','d'), 1)
21 Записывает в TencBox значение InTrakBox->FindBoxRecursive<FMP4BoxTENC>(MP4Utilities::MakeBoxAtom('t','e','n','c'), 10)
23 Объявляет — auto _StszBox = InTrakBox->FindBoxRecursive<FMP4BoxSTSZ>(MP4Utilities::MakeBoxAtom('s','t','s','z'), 5);
25 Вызывает check(TkhdBox && MdhdBox && _StszBox)
26 Если (!TkhdBox || !MdhdBox || !_StszBox)
28   Возвращает false
31 Объявляет — const uint32 TrackID = TkhdBox->GetTrackID();
33 Записывает в TrexBox значение InMvexBox->FindBoxRecursiveByPredicate<FMP4BoxTREX>(MP4Utilities::MakeBoxAtom('t','r','e','x'),[tkid=TrackID](const TSharedPtr<FMP4BoxTREX, ESPMode::ThreadSafe>& InTrex) { return InTrex->GetTrackID() == tkid; }, 0)
35 Если (!TrexBox)
37   Возвращает false
40 Объявляет — TArray<TSharedPtr<FMP4BoxTRAF, ESPMode::ThreadSafe>> TrackTrafBoxes;
41 Перебор — for(const TSharedPtr<FMP4BoxBase>& rb : InAllRootBoxes)
43   Если (rb->GetType() != MP4Utilities::MakeBoxAtom('m','o','o','f'))
45     Переходит к следующей итерации — continue;
47   Вызывает rb->GetAllBoxInstancesByPredicate(TrackTrafBoxes, MP4Utilities::MakeBoxAtom('t','r','a','f'), [tkid=TrackID](const TSharedPtr<FMP4BoxTRAF, ESPMode::ThreadSafe>& InTraf) { auto Tfhd = InTraf->FindBoxRecursive<FMP4BoxTFHD>(MP4Utilities::MakeBoxAtom('t','f','h','d'), 0); return Tfhd && Tfhd->GetTrackID() == tkid; })
55 Записывает в NumBaseTrackSamples значение _StszBox->GetNumberOfSamples()
58 Если (TrackTrafBoxes.Num())
60   Записывает в NumTotalFragmentSamples значение 0
61   Вызывает TrackFragments.SetNum(TrackTrafBoxes.Num())
62   Цикл — for(int32 i=0, iMax=TrackTrafBoxes.Num(); i<iMax; ++i)
64     Объявляет — auto Frg = MakeShared<FTrackTrafs, ESPMode::ThreadSafe>();
65     Записывает в Frg->TrafBox значение TrackTrafBoxes[i]
66     Записывает в Frg->MoofBox значение Frg->TrafBox->FindParentBox<FMP4BoxMOOF>(MP4Utilities::MakeBoxAtom('m','o','o','f'))
67     Записывает в Frg->TfhdBox значение Frg->TrafBox->FindBoxRecursive<FMP4BoxTFHD>(MP4Utilities::MakeBoxAtom('t','f','h','d'), 0)
68     Записывает в Frg->SencBox значение Frg->TrafBox->FindBoxRecursive<FMP4BoxSENC>(MP4Utilities::MakeBoxAtom('s','e','n','c'), 0)
69     Если (Frg->SencBox)
71       Вызывает Frg->SencBox->Prepare(TencBox)
73     Вызывает Frg->TrafBox->GetAllBoxInstances<FMP4BoxTRUN>(Frg->TrunBoxes, MP4Utilities::MakeBoxAtom('t','r','u','n'))
74     Вызывает Frg->TrafBox->GetAllBoxInstances<FMP4BoxSUBS>(Frg->SubsBoxes, MP4Utilities::MakeBoxAtom('s','u','b','s'))
75     Записывает в Frg->AbsoluteFirstSampleNumber значение NumBaseTrackSamples + NumTotalFragmentSamples
76     Объявляет — auto TfdtBox = Frg->TrafBox->FindBoxRecursive<FMP4BoxTFDT>(MP4Utilities::MakeBoxAtom('t','f','d','t'), 0);
77     Если (TfdtBox)
79       Записывает в Frg->BaseMediaDecodeTime значение TfdtBox->GetBaseMediaDecodeTime()
82     Записывает в Frg->NumSamples значение 0
83     Цикл — for(int32 j=0, jMax=Frg->TrunBoxes.Num(); j<jMax; ++j)
85       Обновляет Frg->NumSamples операцией += с Frg->TrunBoxes[j]->GetNumberOfSamples()
87     Обновляет NumTotalFragmentSamples операцией += с Frg->NumSamples
88     Записывает в TrackFragments[i] значение MoveTemp(Frg)
91 Записывает в bHasBeenPrepared значение true
92 Возвращает true
```

<a id="sym-452656"></a>

## MP4Boxes::FMP4Track::FFragmentInfo::Prepare::__anonc8cdec630102

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Track.cpp, строка 34 · function

```
MP4Boxes::FMP4Track::FFragmentInfo::Prepare::__anonc8cdec630102(const TSharedPtr<FMP4BoxTREX, ESPMode::ThreadSafe>& InTrex)
```

Лямбда AST · строки 34–34

```
33 Захват лямбды — [tkid=TrackID]
34 Возвращает InTrex->GetTrackID() == tkid
```

<a id="sym-452657"></a>

## MP4Boxes::FMP4Track::FFragmentInfo::Prepare::__anonc8cdec630202

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Track.cpp, строка 48 · function

```
MP4Boxes::FMP4Track::FFragmentInfo::Prepare::__anonc8cdec630202(const TSharedPtr<FMP4BoxTRAF, ESPMode::ThreadSafe>& InTraf)
```

Лямбда AST · строки 48–51

```
47 Захват лямбды — [tkid=TrackID]
49 Объявляет — auto Tfhd = InTraf->FindBoxRecursive<FMP4BoxTFHD>(MP4Utilities::MakeBoxAtom('t','f','h','d'), 0);
50 Возвращает Tfhd && Tfhd->GetTrackID() == tkid
```

<a id="sym-452658"></a>

## MP4Boxes::FMP4Track::FFragmentInfo::CalculateDurations

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Track.cpp, строка 95 · function

```
void MP4Boxes::FMP4Track::FFragmentInfo::CalculateDurations()
```

Границы Ctags · строки 95–150

```
97 Если (!bDidCalculateDuration)
99   Записывает в bDidCalculateDuration значение true
101   Записывает в BaseTrackDuration значение 0
102   Объявляет — auto Mdia = MdhdBox->GetParentBox();
103   Вызывает check(Mdia.IsValid())
104   Если (Mdia.IsValid())
106     Объявляет — auto Stts = Mdia->FindBoxRecursive<FMP4BoxSTTS>(MP4Utilities::MakeBoxAtom('s','t','t','s'), 5);
107     Вызывает check(Stts.IsValid())
108     Если (Stts.IsValid())
110       Записывает в BaseTrackDuration значение Stts->GetTotalDuration()
114   Записывает в SumOfFragmentDurations значение 0
115   Перебор — for(const TSharedPtr<FTrackTrafs, ESPMode::ThreadSafe>& tf : TrackFragments)
117     Записывает в tf->Duration значение 0
118     Перебор — for(const TSharedPtr<FMP4BoxTRUN, ESPMode::ThreadSafe>& tr : tf->TrunBoxes)
120       Если (tr->HasSampleDurations())
122         Обновляет tf->Duration операцией += с tr->GetTotalDuration()
124       Иначе
126         Если (tf->TfhdBox->HasDefaultSampleDuration())
128           Обновляет tf->Duration операцией += с tr->GetNumberOfSamples() * tf->TfhdBox->GetDefaultSampleDuration()
130         Иначе
132           Обновляет tf->Duration операцией += с tr->GetNumberOfSamples() * TrexBox->GetDefaultSampleDuration()
136     Если (tf->BaseMediaDecodeTime.IsSet())
139       Объявляет — int64 bmdt = (int64)tf->BaseMediaDecodeTime.GetValue();
140       Записывает в tf->FirstTrackTotalDTS значение bmdt
142     Иначе
144       Записывает в tf->FirstTrackTotalDTS значение BaseTrackDuration + SumOfFragmentDurations
146     Записывает в tf->LastTrackTotalDTSAndDur значение tf->FirstTrackTotalDTS + tf->Duration
147     Обновляет SumOfFragmentDurations операцией += с tf->Duration
```

<a id="sym-452659"></a>

## MP4Boxes::FMP4Track::FFragmentInfo::GetTotalDuration

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Track.cpp, строка 152 · function

```
int64 MP4Boxes::FMP4Track::FFragmentInfo::GetTotalDuration()
```

Границы Ctags · строки 152–156

```
154 Вызывает CalculateDurations()
155 Возвращает BaseTrackDuration + SumOfFragmentDurations
```

<a id="sym-452660"></a>

## MP4Boxes::FMP4Track::Prepare

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Track.cpp, строка 167 · function

```
bool MP4Boxes::FMP4Track::Prepare(MP4Utilities::FFractionalTime InFullMovieDuration,MP4Utilities::FFractionalTime InAdjustedMovieDuration)
```

AST с фрагментами · строки 167–578

```
169 Если (!TrakBox.IsValid())
171   Записывает в LastErrorMessage значение FString::Printf(TEXT("No `trak` box given."))
172   Возвращает false
174 Записывает в TkhdBox значение TrakBox->FindBoxRecursive<FMP4BoxTKHD>(MP4Utilities::MakeBoxAtom('t','k','h','d'), 0)
175 Если (!TkhdBox.IsValid())
177   Записывает в LastErrorMessage значение FString::Printf(TEXT("No `tkhd` box in `trak`."))
178   Возвращает false
180 Записывает в Convs.TrackID значение TkhdBox->GetTrackID()
181 Записывает в Convs.FullMovieDuration значение InFullMovieDuration
182 Записывает в Convs.DurationFromMvhdBox значение InAdjustedMovieDuration
185 Объявляет — TSharedPtr<FMP4BoxMDIA, ESPMode::ThreadSafe> MdiaBox = TrakBox->FindBoxRecursive<FMP4BoxMDIA>(MP4Utilities::MakeBoxAtom('m','d','i','a'), 0);
186 Если (!MdiaBox.IsValid())
188   Записывает в LastErrorMessage значение FString::Printf(TEXT("No `mdia` box in `trak`."))
189   Возвращает false
191 Объявляет — TSharedPtr<FMP4BoxMINF, ESPMode::ThreadSafe> MinfBox = MdiaBox->FindBoxRecursive<FMP4BoxMINF>(MP4Utilities::MakeBoxAtom('m','i','n','f'), 0);
192 Если (!MinfBox.IsValid())
194   Записывает в LastErrorMessage значение FString::Printf(TEXT("No `minf` box in `mdia`."))
195   Возвращает false
197 Объявляет — TSharedPtr<FMP4BoxSTBL, ESPMode::ThreadSafe> StblBox = MinfBox->FindBoxRecursive<FMP4BoxSTBL>(MP4Utilities::MakeBoxAtom('s','t','b','l'), 0);
198 Если (!StblBox.IsValid())
200   Записывает в LastErrorMessage значение FString::Printf(TEXT("No `stbl` box in `minf`."))
201   Возвращает false
204 Записывает в MdhdBox значение MdiaBox->FindBoxRecursive<FMP4BoxMDHD>(MP4Utilities::MakeBoxAtom('m','d','h','d'), 0)
205 Если (!MdhdBox.IsValid())
207   Записывает в LastErrorMessage значение FString::Printf(TEXT("No `mdhd` box in `mdia`."))
208   Возвращает false
210 Записывает в Convs.DurationFromMdhdBox значение MdhdBox->GetDuration()
211 Если (Convs.DurationFromMdhdBox.GetDenominator() == 0)
213   Записывает в LastErrorMessage значение FString::Printf(TEXT("Timescale in `mdhd` box is zero, which is not supported."))
214   Возвращает false
218 Если (FragmentInfo.IsValid())
220   Вызывает check(FragmentInfo->HasBeenPrepared())
221   Если (!FragmentInfo->HasBeenPrepared())
223     Записывает в LastErrorMessage значение FString::Printf(TEXT("Fragment information has not been set up."))
224     Возвращает false
226   Вызывает Convs.DurationFromTkhdBox.SetFromND(FragmentInfo->GetTotalDuration(), Convs.DurationFromMdhdBox.GetDenominator())
227   Вызывает Convs.DurationFromMdhdBox.SetNumerator(FragmentInfo->GetTotalDuration())
229 Иначе
231   Вызывает Convs.DurationFromTkhdBox.SetFromND(TkhdBox->GetDuration(), Convs.DurationFromMvhdBox.GetDenominator())
235 Записывает в SttsBox значение StblBox->FindBoxRecursive<FMP4BoxSTTS>(MP4Utilities::MakeBoxAtom('s','t','t','s'), 0)
236 Если (!SttsBox.IsValid())
238   Записывает в LastErrorMessage значение FString::Printf(TEXT("No `stts` box in `stbl`."))
239   Возвращает false
241 Записывает в StscBox значение StblBox->FindBoxRecursive<FMP4BoxSTSC>(MP4Utilities::MakeBoxAtom('s','t','s','c'), 0)
242 Если (!StscBox.IsValid())
244   Записывает в LastErrorMessage значение FString::Printf(TEXT("No `stsc` box in `stbl`."))
245   Возвращает false
247 Записывает в StszBox значение StblBox->FindBoxRecursive<FMP4BoxSTSZ>(MP4Utilities::MakeBoxAtom('s','t','s','z'), 0)
248 Если (!StszBox.IsValid())
250   Записывает в LastErrorMessage значение FString::Printf(TEXT("No `stsz` box in `stbl`."))
251   Возвращает false
253 Записывает в StcoBox значение StblBox->FindBoxRecursive<FMP4BoxSTCO>(MP4Utilities::MakeBoxAtom('s','t','c','o'), 0)
254 Если (!StcoBox.IsValid())
256   Записывает в LastErrorMessage значение FString::Printf(TEXT("No `stco` ot `co64` box in `stbl`."))
257   Возвращает false
261 Записывает в Convs.NumMoovSamples значение StszBox->GetNumberOfSamples()
262 Если (Convs.NumMoovSamples != SttsBox->GetNumTotalSamples())
264   Записывает в LastErrorMessage значение FString::Printf(TEXT("Mismatching number of samples in `stts` and `stsz` boxes."))
265   Возвращает false
267 Записывает в Convs.NumTotalSamples значение Convs.NumMoovSamples + (FragmentInfo.IsValid() ? FragmentInfo->NumTotalFragmentSamples : 0)
270 Записывает в CttsBox значение StblBox->FindBoxRecursive<FMP4BoxCTTS>(MP4Utilities::MakeBoxAtom('c','t','t','s'), 0)
271 Записывает в StssBox значение StblBox->FindBoxRecursive<FMP4BoxSTSS>(MP4Utilities::MakeBoxAtom('s','t','s','s'), 0)
272 Записывает в TencBox значение StblBox->FindBoxRecursive<FMP4BoxTENC>(MP4Utilities::MakeBoxAtom('t','e','n','c'), 6)
273 Записывает в SencBox значение TrakBox->FindBoxRecursive<FMP4BoxSENC>(MP4Utilities::MakeBoxAtom('s','e','n','c'), 1)
274 Если (TencBox && SencBox)
276   Вызывает SencBox->Prepare(TencBox)
278 Вызывает StblBox->GetAllBoxInstances(SubsBoxes, MP4Utilities::MakeBoxAtom('s','u','b','s'))
279 Вызывает StblBox->GetAllBoxInstances(SgpdBoxes, MP4Utilities::MakeBoxAtom('s','g','p','d'))
280 Вызывает StblBox->GetAllBoxInstances(SbgpBoxes, MP4Utilities::MakeBoxAtom('s','b','g','p'))
283 Записывает в Convs.CompositionTimeAtZeroPoint значение 0
284 Если (CttsBox.IsValid() && CttsBox->GetEntries().Num())
286   Записывает в Convs.CompositionTimeAtZeroPoint значение CttsBox->GetEntries()[0].sample_offset
288 Иначе
288   Если (FragmentInfo && FragmentInfo->TrackFragments.Num() && FragmentInfo->TrackFragments[0]->TrunBoxes.Num())
290     Объявляет — auto Trun = FragmentInfo->TrackFragments[0]->TrunBoxes[0];
291     Если (Trun->GetNumberOfSamples() && Trun->HasSampleCompositionTimeOffsets())
293       Записывает в Convs.CompositionTimeAtZeroPoint значение Trun->GetSampleCompositionTimeOffsets()[0]
297 Записывает в Convs.MappedDurationFromElstBox значение Convs.DurationFromMvhdBox
299 Записывает в ElstBox значение TrakBox->FindBoxRecursive<FMP4BoxELST>(MP4Utilities::MakeBoxAtom('e','l','s','t'), 1)
301 Если (ElstBox.IsValid())
303   Если (ElstBox->RepeatEdits())
305     Записывает в LastErrorMessage значение FString::Printf(TEXT("Repeating `elst` box ist not supported."))
306     Возвращает false
310   Объявляет — const TArray<FMP4BoxELST::FEntry>& ElstEntries = ElstBox->GetEntries();
311   Если (ElstEntries.Num() == 0)
313     Записывает в LastErrorMessage значение FString::Printf(TEXT("Edit list is empty."))
314     Возвращает false
318   Объявляет — int32 Idx=-1;
319   Цикл — for(int32 i=0; i<ElstEntries.Num(); ++i)
321     Если (ElstEntries[i].media_time >= 0)
323       Записывает в Idx значение i
324       Выходит из ближайшего цикла или switch — break;
327   Если (Idx != -1)
334     Если (ElstEntries[Idx].media_time < Convs.CompositionTimeAtZeroPoint)
338       Вызывает UE_LOGF(LogMP4Boxes, Verbose, "Edit list entry of track #%u maps non-existent media at composition time %lld to the timeline track. First available media composition time is %lld. Empty media will be ignored.", Convs.TrackID, (long long int)ElstEntries[0].media_time, (long long int)Convs.CompositionTimeAtZeroPoint)
340     Иначе
342       Записывает в Convs.CompositionTimeAtZeroPoint значение ElstEntries[Idx].media_time
347     Если (ElstEntries[Idx].edit_duration == 0)
350       Если (!FragmentInfo.IsValid())
352         Записывает в LastErrorMessage значение FString::Printf(TEXT("Edit list specifies zero edit duration, which is not supported."))
353         Возвращает false
357     Иначе
359       Вызывает Convs.MappedDurationFromElstBox.SetFromND(ElstEntries[Idx].edit_duration, Convs.DurationFromMvhdBox.GetDenominator())
364 Вызывает Convs.MappedDurationFromElstBox.SetFromND(Convs.MappedDurationFromElstBox.GetAsTimebase(Convs.DurationFromMdhdBox.GetDenominator()), Convs.DurationFromMdhdBox.GetDenominator())
368 Записывает в UdtaBox значение TrakBox->FindBoxRecursive<FMP4BoxUDTA>(MP4Utilities::MakeBoxAtom('u','d','t','a'), 0)
369 Если (UdtaBox.IsValid())
372   Объявляет — TSharedPtr<FMP4BoxBase, ESPMode::ThreadSafe> NameBox = UdtaBox->FindBoxRecursive<FMP4BoxBase>(MP4Utilities::MakeBoxAtom('n','a','m','e'), 0);
373   Если (NameBox.IsValid() && NameBox->GetBoxData().Num())
378     Объявляет — TConstArrayView<uint8> bd(NameBox->GetBoxData());
382     Если (bd.Num() >= 4 && bd[0] < 10U && bd[1] == 0)
384       Записывает в CommonMetadata.Name значение FString::ConstructFromPtrSize(reinterpret_cast<const UTF8CHAR*>(NameBox->GetBoxData().GetData()+4), NameBox->GetBoxData().Num()-4)
386     Иначе
388       Записывает в CommonMetadata.Name значение FString::ConstructFromPtrSize(reinterpret_cast<const UTF8CHAR*>(NameBox->GetBoxData().GetData()), NameBox->GetBoxData().Num())
392 Объявляет — TSharedPtr<FMP4BoxHDLR, ESPMode::ThreadSafe> HdlrBox = MdiaBox->FindBoxRecursive<FMP4BoxHDLR>(MP4Utilities::MakeBoxAtom('h','d','l','r'), 0);
393 Вызывает check(HdlrBox.IsValid())
394 Если (HdlrBox.IsValid())
396   Записывает в CommonMetadata.HandlerName значение HdlrBox->GetHandlerName()
400 Записывает в CommonMetadata.LanguageCode значение MdhdBox->GetLanguageCode639_2T()
402 Объявляет — TSharedPtr<FMP4BoxELNG, ESPMode::ThreadSafe> ElngBox = MdiaBox->FindBoxRecursive<FMP4BoxELNG>(MP4Utilities::MakeBoxAtom('e','l','n','g'), 0);
403 Если (ElngBox.IsValid())
405   Записывает в CommonMetadata.LanguageTag значение ElngBox->GetLanguageTag()
408 Записывает в bHasBeenPrepared значение true
413 Если (!InFullMovieDuration.IsValid() && FragmentInfo.IsValid())
415   Возвращает true
420 Объявляет — TSharedPtr<FIterator, ESPMode::ThreadSafe> StartIt = CreateIterator();
421 Если (!StartIt.IsValid())
423   Записывает в LastErrorMessage значение FString::Printf(TEXT("Could not locate first media sample. Is this an empty mp4?"))
424   Возвращает false
426 Объявляет — const int64 pts0 = Convs.CompositionTimeAtZeroPoint;
427 Объявляет — uint32 SyncSampleNum = 0;
428 Объявляет — bool bFound = false;
429 Цикл с условием — while(1)
431   Если (StartIt->IsSyncOrRAPSample())
433     Записывает в SyncSampleNum значение StartIt->GetSampleNumber()
435   Объявляет — int64 s = StartIt->GetPTS().GetNumerator();
436   Объявляет — int64 e = s + StartIt->GetDuration().GetNumerator();
437   Если (pts0 >= s && pts0 < e)
439     Записывает в Convs.FirstSample.SampleNumber значение StartIt->GetSampleNumber()
440     Записывает в Convs.FirstSample.SamplePTS значение s
441     Записывает в Convs.FirstSample.StartPTS значение pts0
442     Записывает в Convs.FirstSample.SyncSampleNumber значение SyncSampleNum
443     Записывает в Convs.DTSShiftAtZeroPoint значение StartIt->GetDTS().GetNumerator()
444     Записывает в bFound значение true
445     Выходит из ближайшего цикла или switch — break;
447   Если (!StartIt->Next())
449     Выходит из ближайшего цикла или switch — break;
452 Вызывает check(bFound)
454 Объявляет — TSharedPtr<FIterator, ESPMode::ThreadSafe> EndIt = CreateIteratorAtLastFrame();
455 Вызывает check(EndIt.IsValid())
458 Объявляет — uint32 HighestPTSIndex = ~0U;
459 Объявляет — int64 HighestPTS = TNumericLimits<int64>::Min();
460 Объявляет — int64 HighestEndPTS = 0;
461 Цикл с условием — while(1)
463   Объявляет — int64 pts = EndIt->GetPTS().GetNumerator();
464   Если (pts > HighestPTS)
466     Записывает в HighestPTS значение pts
467     Записывает в HighestEndPTS значение pts + EndIt->GetDuration().GetNumerator()
468     Записывает в HighestPTSIndex значение EndIt->GetSampleNumber()
470   Если (EndIt->IsSyncOrRAPSample() || !EndIt->Prev())
472     Выходит из ближайшего цикла или switch — break;
475 Вызывает check(HighestPTSIndex != ~0U)
477 Объявляет — const int64 pts1 = Convs.CompositionTimeAtZeroPoint + Convs.MappedDurationFromElstBox.GetNumerator();
479 Если (pts1 >= HighestEndPTS)
481   Записывает в Convs.LastSample.SampleNumber значение HighestPTSIndex
482   Записывает в Convs.LastSample.LastSampleNumber значение Convs.NumTotalSamples - 1
483   Записывает в Convs.LastSample.SamplePTS значение HighestPTS
484   Записывает в Convs.LastSample.EndPTS значение pts1
485   Объявляет — double PaddingDuration = (pts1 - HighestEndPTS) / (double)Convs.DurationFromMdhdBox.GetDenominator();
486   Если (PaddingDuration >= 0.001)
488     Вызывает UE_LOGF(LogMP4Boxes, Verbose, "Last sample duration in track #%u will be extended by %#.5f seconds to align with the movie duration in the `mvhd` box.", Convs.TrackID, PaddingDuration)
492 Иначе
494   Записывает в EndIt значение CreateIteratorAtLastFrame()
495   Записывает в bFound значение false
503   Объявляет — int64 LargestActiveSamplePTS = TNumericLimits<int64>::Min();
504   Объявляет — TSharedPtr<FIterator, ESPMode::ThreadSafe> LargestActiveSamplePTSIt;
505   Объявляет — auto AdjustLastSample = [&]() -> void { Convs.LastSample.EndPTS = pts1; Convs.LastSample.SampleNumber = EndIt->GetSampleNumber(); // If it is a sync or rap sample then this is also the last sample we need to look at // as no later sample (in decode order) may be needed to decode this one. if (EndIt->IsSyncOrRAPSample() || EndIt->IsLast()) { Convs.LastSample.LastSampleNumber = EndIt->GetSampleNumber(); } else { // We need decode frames up to this PTS, meaning that everything that comes // earlier in decode order we need to decode as well. Convs.LastSample.LastSampleNumber = EndIt->GetSampleNumber(); while(EndIt->Next()) { int64 NextS = EndIt->GetDTS().GetNumerator(); if (NextS > pts1) { break; } Convs.LastSample.LastSampleNumber = EndIt->GetSampleNumber(); } } };
531   Цикл с условием — while(!bFound)
533     Объявляет — int64 s = EndIt->GetPTS().GetNumerator();
534     Объявляет — int64 e = s + EndIt->GetDuration().GetNumerator();
535     Если (pts1 > s && pts1 <= e)
538       Записывает в Convs.LastSample.SamplePTS значение s
539       Вызывает AdjustLastSample()
540       Записывает в bFound значение true
542     Иначе
545       Если (e <= pts1 && s > LargestActiveSamplePTS)
547         Записывает в LargestActiveSamplePTS значение s
548         Записывает в LargestActiveSamplePTSIt значение EndIt->Clone()
552       Если (LargestActiveSamplePTSIt.IsValid() && EndIt->IsSyncOrRAPSample())
554         Выходит из ближайшего цикла или switch — break;
556       Если (!EndIt->Prev())
558         Выходит из ближайшего цикла или switch — break;
563   Если (!bFound && LargestActiveSamplePTSIt.IsValid())
565     Записывает в EndIt значение MoveTemp(LargestActiveSamplePTSIt)
566     Вызывает UE_LOGF(LogMP4Boxes, Verbose, "Mapped duration in track #%u (%lld) falls in a PTS gap; truncating at last visible sample (PTS=%lld).", Convs.TrackID, (long long int)pts1, (long long int)LargestActiveSamplePTS)
567     Записывает в Convs.LastSample.SamplePTS значение LargestActiveSamplePTS
568     Вызывает AdjustLastSample()
569     Записывает в bFound значение true
571   Если (!bFound)
573     Записывает в LastErrorMessage значение FString::Printf(TEXT("Could not locate the last media sample mapped to the timeline."))
574     Возвращает false
577 Возвращает true
```

<a id="sym-452661"></a>

## MP4Boxes::FMP4Track::Prepare::__anonc8cdec630302

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Track.cpp, строка 506 · function

```
void MP4Boxes::FMP4Track::Prepare::__anonc8cdec630302()
```

Лямбда AST · строки 506–530

```
505 Захват лямбды — [&]
507 Записывает в Convs.LastSample.EndPTS значение pts1
508 Записывает в Convs.LastSample.SampleNumber значение EndIt->GetSampleNumber()
511 Если (EndIt->IsSyncOrRAPSample() || EndIt->IsLast())
513   Записывает в Convs.LastSample.LastSampleNumber значение EndIt->GetSampleNumber()
515 Иначе
519   Записывает в Convs.LastSample.LastSampleNumber значение EndIt->GetSampleNumber()
520   Цикл с условием — while(EndIt->Next())
522     Объявляет — int64 NextS = EndIt->GetDTS().GetNumerator();
523     Если (NextS > pts1)
525       Выходит из ближайшего цикла или switch — break;
527     Записывает в Convs.LastSample.LastSampleNumber значение EndIt->GetSampleNumber()
```

<a id="sym-452662"></a>

## MP4Boxes::FMP4Track::GetCommonMetadata

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Track.cpp, строка 580 · function

```
const FMP4TrackMetadataCommon & MP4Boxes::FMP4Track::GetCommonMetadata()
```

Границы Ctags · строки 580–583

```
582 Возвращает CommonMetadata
```

<a id="sym-452663"></a>

## MP4Boxes::FMP4Track::GetLastError

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Track.cpp, строка 586 · function

```
FString MP4Boxes::FMP4Track::GetLastError()
```

AST · строки 586–589

```
588 Возвращает LastErrorMessage
```

<a id="sym-452664"></a>

## MP4Boxes::FMP4Track::GetNumberOfSamples

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Track.cpp, строка 593 · function

```
uint32 MP4Boxes::FMP4Track::GetNumberOfSamples()
```

AST · строки 593–597

```
595 Вызывает check(bHasBeenPrepared)
596 Возвращает bHasBeenPrepared ? Convs.NumTotalSamples : 0
```

<a id="sym-452665"></a>

## MP4Boxes::FMP4Track::CreateIterator

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Track.cpp, строка 600 · function

```
TSharedPtr<FMP4Track::FIterator,ESPMode::ThreadSafe> MP4Boxes::FMP4Track::CreateIterator()
```

AST · строки 600–647

```
602 Вызывает check(bHasBeenPrepared)
603 Если (!bHasBeenPrepared)
605   Записывает в LastErrorMessage значение FString::Printf(TEXT("Track has not been prepared, cannot create an iterator."))
606   Возвращает nullptr
608 Если (Convs.NumTotalSamples == 0)
610   Записывает в LastErrorMessage значение FString::Printf(TEXT("There are no samples in this track, cannot create an iterator."))
611   Возвращает nullptr
613 Объявляет — TUniquePtr<FIterator> It(new FIterator);
614 Записывает в It->Track значение AsWeak()
615 Вызывает It->FragmentVars.TrafTrunIterator.SetFragmentInfo(FragmentInfo)
617 Записывает в It->Convs значение Convs
619 Если (Convs.NumMoovSamples)
621   Вызывает It->stszIt.SetBox(StszBox)
622   Вызывает It->sttsIt.SetBox(SttsBox)
623   Вызывает It->cttsIt.SetBox(CttsBox, Convs.NumMoovSamples)
624   Вызывает It->stcoIt.SetBox(StcoBox)
625   Вызывает It->stscIt.SetBox(StscBox, Convs.NumMoovSamples)
626   Вызывает It->stssIt.SetBox(StssBox, Convs.NumMoovSamples)
628   Вызывает It->subsIt.SetBox(SubsBoxes.Num() ? SubsBoxes[0] : nullptr, Convs.NumMoovSamples)
630   Вызывает It->sencIt.SetBox(TencBox, SencBox, Convs.NumMoovSamples)
632   Объявляет — TSharedPtr<FMP4BoxSGPD, ESPMode::ThreadSafe>* rapSGPD = SgpdBoxes.FindByPredicate([](const TSharedPtr<FMP4BoxSGPD, ESPMode::ThreadSafe>& e){ return e->GetGroupingType() == MP4Utilities::MakeBoxAtom('r','a','p',' ');});
633   Объявляет — TSharedPtr<FMP4BoxSBGP, ESPMode::ThreadSafe>* rapSBGP = SbgpBoxes.FindByPredicate([](const TSharedPtr<FMP4BoxSBGP, ESPMode::ThreadSafe>& e){ return e->GetGroupingType() == MP4Utilities::MakeBoxAtom('r','a','p',' ');});
634   Если (rapSGPD && rapSBGP)
636     Вызывает It->rapIt.SetBox(*rapSBGP, (*rapSGPD)->GetDefaultGroupDescriptionIndex(), Convs.NumMoovSamples)
638   Иначе
641     Вызывает It->rapIt.SetBox(nullptr, 0, Convs.NumMoovSamples)
644 Вызывает It->StartAt(0)
645 Вызывает It->Update()
646 Возвращает MakeShareable(It.Release())
```

<a id="sym-452666"></a>

## MP4Boxes::FMP4Track::CreateIterator::__anonc8cdec630402

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Track.cpp, строка 632 · function

```
MP4Boxes::FMP4Track::CreateIterator::__anonc8cdec630402(const TSharedPtr<FMP4BoxSGPD, ESPMode::ThreadSafe>& e)
```

Лямбда AST · строки 632–632

```
632 Захват лямбды — []
632 Возвращает e->GetGroupingType() == MP4Utilities::MakeBoxAtom('r','a','p',' ')
```

<a id="sym-452667"></a>

## MP4Boxes::FMP4Track::CreateIterator::__anonc8cdec630502

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Track.cpp, строка 633 · function

```
MP4Boxes::FMP4Track::CreateIterator::__anonc8cdec630502(const TSharedPtr<FMP4BoxSBGP, ESPMode::ThreadSafe>& e)
```

Лямбда AST · строки 633–633

```
633 Захват лямбды — []
633 Возвращает e->GetGroupingType() == MP4Utilities::MakeBoxAtom('r','a','p',' ')
```

<a id="sym-452668"></a>

## MP4Boxes::FMP4Track::CreateIteratorAtLastFrame

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Track.cpp, строка 650 · function

```
TSharedPtr<FMP4Track::FIterator,ESPMode::ThreadSafe> MP4Boxes::FMP4Track::CreateIteratorAtLastFrame()
```

AST · строки 650–664

```
652 Вызывает check(bHasBeenPrepared)
653 Если (!bHasBeenPrepared)
655   Записывает в LastErrorMessage значение FString::Printf(TEXT("Track has not been prepared, cannot create an iterator."))
656   Возвращает nullptr
658 Если (Convs.NumTotalSamples == 0)
660   Записывает в LastErrorMessage значение FString::Printf(TEXT("There are no samples in this track, cannot create an iterator."))
661   Возвращает nullptr
663 Возвращает CreateIterator(Convs.NumTotalSamples - 1)
```

<a id="sym-452669"></a>

## MP4Boxes::FMP4Track::CreateIterator

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Track.cpp, строка 666 · function

```
TSharedPtr<FMP4Track::FIterator,ESPMode::ThreadSafe> MP4Boxes::FMP4Track::CreateIterator(uint32 InAtSampleNumber)
```

AST · строки 666–677

```
668 Объявляет — TSharedPtr<FMP4Track::FIterator, ESPMode::ThreadSafe> It(CreateIterator());
669 Если (It.IsValid() && InAtSampleNumber)
672   Записывает в InAtSampleNumber значение InAtSampleNumber < Convs.NumTotalSamples ? InAtSampleNumber : Convs.NumTotalSamples-1
673   Вызывает It->StartAt(InAtSampleNumber)
674   Вызывает It->Update()
676 Возвращает It
```

<a id="sym-452670"></a>

## MP4Boxes::FMP4Track::CreateIteratorAtKeyframe

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Track.cpp, строка 680 · function

```
TSharedPtr<FMP4Track::FIterator,ESPMode::ThreadSafe> MP4Boxes::FMP4Track::CreateIteratorAtKeyframe(FTimespan InForTime,FTimespan InLaterTimeThreshold)
```

AST · строки 680–763

```
682 Вызывает check(bHasBeenPrepared)
683 Если (!bHasBeenPrepared || !SttsBox.IsValid())
685   Записывает в LastErrorMessage значение FString::Printf(TEXT("Track has not been prepared, cannot create an iterator."))
686   Возвращает nullptr
688 Объявляет — const int64 TotalDuration = FragmentInfo.IsValid() ? FragmentInfo->GetTotalDuration() : SttsBox->GetTotalDuration();
689 Если (TotalDuration <=0 || !Convs.DurationFromMdhdBox.IsValid() || !Convs.MappedDurationFromElstBox.IsValid())
691   Записывает в LastErrorMessage значение FString::Printf(TEXT("Invalid track duration, cannot create an iterator."))
692   Возвращает nullptr
694 Если (InForTime < FTimespan::Zero())
696   Записывает в InForTime значение FTimespan::Zero()
698 Если (InLaterTimeThreshold < FTimespan::Zero())
700   Записывает в InLaterTimeThreshold значение FTimespan::Zero()
702 Объявляет — const uint32 TrackTimescale = Convs.DurationFromMdhdBox.GetDenominator();
703 Объявляет — int64 LocalTrackTime = MP4Utilities::ConvertToTimescale(TrackTimescale, InForTime.GetTicks(), ETimespan::TicksPerSecond);
707 Записывает в LocalTrackTime значение LocalTrackTime > Convs.DurationFromMdhdBox.GetNumerator() ? Convs.DurationFromMdhdBox.GetNumerator() : LocalTrackTime
708 Объявляет — int64 MaxLocalTrackTime = MP4Utilities::ConvertToTimescale(TrackTimescale, (InForTime + InLaterTimeThreshold).GetTicks(), ETimespan::TicksPerSecond);
711 Обновляет LocalTrackTime операцией += с Convs.CompositionTimeAtZeroPoint
712 Обновляет MaxLocalTrackTime операцией += с Convs.CompositionTimeAtZeroPoint
714 Объявляет — int64 ApproxSampleNumber = Convs.NumTotalSamples ? LocalTrackTime * (Convs.NumTotalSamples-1) / TotalDuration : 0;
715 Вызывает check(ApproxSampleNumber <= 0xffffffff)
718 Объявляет — TSharedPtr<FMP4Track::FIterator, ESPMode::ThreadSafe> ApproxFrameIt(CreateIterator((uint32)ApproxSampleNumber));
719 Если (!ApproxFrameIt.IsValid())
721   Записывает в LastErrorMessage значение FString::Printf(TEXT("Failed to create track iterator for sample #%lld with %u samples in track"), (long long int)ApproxSampleNumber, Convs.NumTotalSamples)
722   Возвращает nullptr
727 Если (ApproxFrameIt->GetPTS().GetNumerator() > LocalTrackTime)
729   Цикл — for(; !ApproxFrameIt->IsFirst() && ApproxFrameIt->GetPTS().GetNumerator() > LocalTrackTime; ApproxFrameIt->Prev())
732 Иначе
732   Если (ApproxFrameIt->GetPTS().GetNumerator()+ApproxFrameIt->GetDuration().GetNumerator() <= LocalTrackTime)
734     Цикл — for(; !ApproxFrameIt->IsLast() && ApproxFrameIt->GetPTS().GetNumerator()+ApproxFrameIt->GetDuration().GetNumerator() <= LocalTrackTime; ApproxFrameIt->Next())
738 Объявляет — TSharedPtr<FMP4Track::FIterator, ESPMode::ThreadSafe> SyncFrameIt(ApproxFrameIt->Clone());
739 Цикл — for(; !SyncFrameIt->IsFirst() && (SyncFrameIt->GetPTS().GetNumerator() > LocalTrackTime || !SyncFrameIt->IsSyncOrRAPSample()); SyncFrameIt->Prev())
741 Объявляет — TSharedPtr<FMP4Track::FIterator, ESPMode::ThreadSafe> NextSyncFrameIt(ApproxFrameIt->Clone());
742 Объявляет — bool bLaterOneIsPossible = false;
743 Если (MaxLocalTrackTime > LocalTrackTime)
747   Цикл — for(; !NextSyncFrameIt->IsLast() && (NextSyncFrameIt->GetDTS().GetNumerator() <= MaxLocalTrackTime && !NextSyncFrameIt->IsSyncOrRAPSample()); NextSyncFrameIt->Next())
749   Записывает в bLaterOneIsPossible значение NextSyncFrameIt->IsSyncOrRAPSample() && NextSyncFrameIt->GetPTS().GetNumerator() <= MaxLocalTrackTime
752 Если (!SyncFrameIt->IsSyncOrRAPSample() && !NextSyncFrameIt->IsSyncOrRAPSample())
754   Записывает в LastErrorMessage значение FString::Printf(TEXT("No sync sample found, cannot create an iterator."))
755   Возвращает nullptr
758 Если (bLaterOneIsPossible && LocalTrackTime - SyncFrameIt->GetPTS().GetNumerator() > MaxLocalTrackTime - LocalTrackTime)
760   Возвращает NextSyncFrameIt
762 Возвращает SyncFrameIt
```

<a id="sym-452671"></a>

## MP4Boxes::FMP4Track::FIterator::StartAt

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Track.cpp, строка 769 · function

```
void MP4Boxes::FMP4Track::FIterator::StartAt(uint32 InFrameNumber)
```

Границы Ctags · строки 769–790

```
771 Записывает в SampleNumber значение InFrameNumber
772 Если (InFrameNumber < Convs.NumMoovSamples)
774   Вызывает stszIt.SetToSampleNumber(InFrameNumber)
775   Вызывает sttsIt.SetToSampleNumber(InFrameNumber)
776   Вызывает cttsIt.SetToSampleNumber(InFrameNumber)
777   Вызывает stcoIt.SetToSampleNumber(InFrameNumber)
778   Вызывает stscIt.SetToSampleNumber(InFrameNumber)
779   Вызывает stssIt.SetToSampleNumber(InFrameNumber)
780   Вызывает rapIt.SetToSampleNumber(InFrameNumber)
781   Вызывает subsIt.SetToSampleNumber(InFrameNumber)
782   Вызывает sencIt.SetToSampleNumber(InFrameNumber)
783   Записывает в FragmentVars.bInFragments значение false
785 Иначе
787   Вызывает FragmentVars.TrafTrunIterator.StartAt(InFrameNumber)
788   Записывает в FragmentVars.bInFragments значение true
```

<a id="sym-452672"></a>

## MP4Boxes::FMP4Track::FIterator::Update

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Track.cpp, строка 792 · function

```
void MP4Boxes::FMP4Track::FIterator::Update()
```

Границы Ctags · строки 792–877

```
794 Если (!IsValid())
796   Завершает вызов без значения
799 Если (!FragmentVars.bInFragments)
802   Объявляет — int64 DTS = sttsIt.GetCurrentTime();
803   Объявляет — uint32 Duration = sttsIt.GetCurrentDuration();
804   Объявляет — int64 CompositionTimeOffset = cttsIt.GetCurrentOffset();
805   Объявляет — int64 PTS = DTS + CompositionTimeOffset;
807   Объявляет — const uint32 Timescale = Convs.DurationFromMdhdBox.GetDenominator();
808   Вызывает CurrentDTS.SetFromND(DTS, Timescale)
809   Вызывает CurrentPTS.SetFromND(PTS, Timescale)
810   Вызывает CurrentEffectiveDTS.SetFromND(DTS - Convs.DTSShiftAtZeroPoint, Timescale)
811   Вызывает CurrentEffectivePTS.SetFromND(PTS - Convs.CompositionTimeAtZeroPoint, Timescale)
813   Вызывает CurrentDuration.SetFromND(Duration, Timescale)
817   Записывает в CurrentDurationTS значение MP4Utilities::FFractionalTime(DTS + Duration, Timescale).GetAsTimespan() - CurrentDTS.GetAsTimespan()
818   Вызывает CurrentBaseMediaDecodeTime.Reset()
819   Записывает в CurrentSampleSize значение stszIt.GetCurrentSampleSize()
820   Записывает в bCurrentIsSyncOrRAP значение stssIt.IsSyncSample() || rapIt.GetCurrentGroupDescriptionIndex() != 0
822   Записывает в CurrentSubsampleList значение subsIt.GetCurrentSubsamples()
823   Записывает в CurrentSubsampleBoxFlags значение subsIt.GetSubsampleBoxFlags()
825   Записывает в EncryptionEntry значение sencIt.GetCurrentEntry()
828   Объявляет — uint32 chunkIndex = stscIt.GetCurrentChunkIndex();
829   Вызывает check(chunkIndex)
830   Объявляет — uint64 chunkOffset = stcoIt.GetOffsetForChunkIndex(chunkIndex - 1);
831   Вызывает check(chunkOffset)
833   Объявляет — uint32 samplePosInChunk = stscIt.GetSampleIndexInCurrentChunk();
835   Объявляет — uint32 sampleNumAtChunkStart = SampleNumber - samplePosInChunk;
836   Цикл — for(uint32 i=0; i<samplePosInChunk; ++i)
838     Обновляет chunkOffset операцией += с stszIt.GetSampleSizeForSampleNum(sampleNumAtChunkStart + i)
840   Записывает в CurrentSampleFileOffset значение (int64) chunkOffset
842 Иначе
845   Объявляет — int64 DTS = FragmentVars.TrafTrunIterator.GetDTS();
846   Объявляет — int64 PTS = FragmentVars.TrafTrunIterator.GetPTS();
847   Объявляет — int64 Duration = FragmentVars.TrafTrunIterator.GetDuration();
848   Объявляет — const uint32 Timescale = Convs.DurationFromMdhdBox.GetDenominator();
849   Вызывает CurrentDTS.SetFromND(DTS, Timescale)
850   Вызывает CurrentPTS.SetFromND(PTS, Timescale)
851   Вызывает CurrentEffectiveDTS.SetFromND(DTS - Convs.DTSShiftAtZeroPoint, Timescale)
852   Вызывает CurrentEffectivePTS.SetFromND(PTS - Convs.CompositionTimeAtZeroPoint, Timescale)
854   Вызывает CurrentDuration.SetFromND(Duration, Timescale)
858   Записывает в CurrentDurationTS значение MP4Utilities::FFractionalTime(DTS + Duration, Timescale).GetAsTimespan() - CurrentDTS.GetAsTimespan()
859   Если (FragmentVars.TrafTrunIterator.GetBaseMediaDecodeTime().IsSet())
861     Записывает в CurrentBaseMediaDecodeTime значение MP4Utilities::FFractionalTime((int64) FragmentVars.TrafTrunIterator.GetBaseMediaDecodeTime().GetValue(), Timescale)
863   Иначе
865     Вызывает CurrentBaseMediaDecodeTime.Reset()
867   Записывает в CurrentSampleSize значение FragmentVars.TrafTrunIterator.GetSampleSize()
868   Записывает в bCurrentIsSyncOrRAP значение FragmentVars.TrafTrunIterator.IsSyncSample()
869   Записывает в CurrentSampleFileOffset значение FragmentVars.TrafTrunIterator.GetAbsoluteOffset()
870   Записывает в SampleNumber значение FragmentVars.TrafTrunIterator.GetAbsoluteSampleNumber()
872   Записывает в CurrentSubsampleList значение FragmentVars.TrafTrunIterator.GetSubsampleList()
873   Записывает в CurrentSubsampleBoxFlags значение FragmentVars.TrafTrunIterator.GetSubsampleBoxFlags()
875   Записывает в EncryptionEntry значение FragmentVars.TrafTrunIterator.GetEncryptionInfo()
```

<a id="sym-452673"></a>

## MP4Boxes::FMP4Track::FIterator::Next

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Track.cpp, строка 880 · function

```
bool MP4Boxes::FMP4Track::FIterator::Next()
```

Границы Ctags · строки 880–918

```
882 Объявляет — const uint32 NextSampleNumber = SampleNumber + 1;
883 Если (NextSampleNumber >= Convs.NumTotalSamples)
885   Возвращает false
887 Если (NextSampleNumber < Convs.NumMoovSamples)
890   Вызывает verify(stszIt.Next())
891   Вызывает verify(sttsIt.Next())
892   Вызывает verify(cttsIt.Next())
893   Вызывает verify(stscIt.Next())
894   Вызывает verify(stssIt.Next())
895   Вызывает verify(rapIt.Next())
896   Вызывает verify(subsIt.Next())
897   Вызывает verify(sencIt.Next())
899 Иначе
902   Если (FragmentVars.bInFragments)
904     Если (!FragmentVars.TrafTrunIterator.Next())
906       Вызывает check(!"why did we get here?")
907       Возвращает false
910   Иначе
912     Вызывает StartAt(NextSampleNumber)
915 Записывает в SampleNumber значение NextSampleNumber
916 Вызывает Update()
917 Возвращает true
```

<a id="sym-452674"></a>

## MP4Boxes::FMP4Track::FIterator::Prev

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Track.cpp, строка 919 · function

```
bool MP4Boxes::FMP4Track::FIterator::Prev()
```

Границы Ctags · строки 919–949

```
921 Если (SampleNumber == 0)
923   Возвращает false
925 Объявляет — const uint32 NextSampleNumber = SampleNumber - 1;
926 Если (!FragmentVars.bInFragments)
929   Вызывает verify(stszIt.Prev())
930   Вызывает verify(sttsIt.Prev())
931   Вызывает verify(cttsIt.Prev())
932   Вызывает verify(stscIt.Prev())
933   Вызывает verify(stssIt.Prev())
934   Вызывает verify(rapIt.Prev())
935   Вызывает verify(subsIt.Prev())
936   Вызывает verify(sencIt.Prev())
938 Иначе
941   Если (!FragmentVars.TrafTrunIterator.Prev())
943     Вызывает StartAt(NextSampleNumber)
946 Записывает в SampleNumber значение NextSampleNumber
947 Вызывает Update()
948 Возвращает true
```

<a id="sym-452675"></a>

## MP4Boxes::FMP4Track::FIterator::NextEffective

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Track.cpp, строка 952 · function

```
bool MP4Boxes::FMP4Track::FIterator::NextEffective()
```

Границы Ctags · строки 952–960

```
955 Если (SampleNumber+1 <= Convs.LastSample.LastSampleNumber)
957   Возвращает Next()
959 Возвращает false
```

<a id="sym-452676"></a>

## MP4Boxes::FMP4Track::FIterator::PrevEffective

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Track.cpp, строка 961 · function

```
bool MP4Boxes::FMP4Track::FIterator::PrevEffective()
```

Границы Ctags · строки 961–968

```
963 Если (SampleNumber > Convs.FirstSample.SyncSampleNumber)
965   Возвращает Prev()
967 Возвращает false
```

<a id="sym-452677"></a>

## MP4Boxes::FMP4Track::FIterator::GetCurrentChunkRemainingSampleInfo

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Track.cpp, строка 970 · function

```
bool MP4Boxes::FMP4Track::FIterator::GetCurrentChunkRemainingSampleInfo(FChunkInfo & OutInfo) const
```

Границы Ctags · строки 970–1022

```
972 Если (!IsValid())
974   Возвращает false
976 Если (!FragmentVars.bInFragments)
978   Объявляет — uint32 NumRem = stscIt.GetNumSamplesInCurrentChunk() - stscIt.GetSampleIndexInCurrentChunk();
979   Если (NumRem)
981     Записывает в OutInfo.NumSamples значение NumRem
982     Объявляет — auto STSZ = stszIt.GetBox();
983     Если (uint32 cs = STSZ->GetConstantSampleSize())
985       Записывает в OutInfo.SizeInBytes значение NumRem * cs
987     Иначе
989       Записывает в OutInfo.SizeInBytes значение 0
990       Цикл — for(uint32 i=stszIt.GetCurrentSampleNum(),iMax=i+NumRem; i<iMax; ++i)
992         Обновляет OutInfo.SizeInBytes операцией += с STSZ->GetSizeOfSample(i)
995     Если (int64 cd = sttsIt.GetConstantSampleDuration())
997       Записывает в OutInfo.Duration значение NumRem * cd
999     Иначе
1001       Записывает в OutInfo.Duration значение 0
1002       Объявляет — FSTTSBoxIterator durIt(sttsIt);
1003       Цикл — for(uint32 i=0; i<NumRem; ++i)
1005         Обновляет OutInfo.Duration операцией += с durIt.GetCurrentDuration()
1006         Вызывает durIt.Next()
1010   Иначе
1012     Записывает в OutInfo значение {}
1015   Записывает в OutInfo.bIsLastChunk значение stscIt.IsFinalChunk() && Convs.NumMoovSamples == Convs.NumTotalSamples
1016   Возвращает true
1018 Иначе
1020   Возвращает FragmentVars.TrafTrunIterator.GetCurrentTrafRemainingSampleInfo(OutInfo)
```

<a id="sym-452678"></a>

## MP4Boxes::FMP4Track::FIterator::FTrafTrunIterator::SetFragmentInfo

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Track.cpp, строка 1026 · function

```
void MP4Boxes::FMP4Track::FIterator::FTrafTrunIterator::SetFragmentInfo(const TSharedPtr<FFragmentInfo,ESPMode::ThreadSafe> & InFragmentInfo)
```

Границы Ctags · строки 1026–1043

```
1028 Записывает в FragmentInfo значение InFragmentInfo
1029 Если (FragmentInfo && FragmentInfo->TrexBox)
1031   Записывает в TrexDefaultSampleDescriptionIndex значение FragmentInfo->TrexBox->GetDefaultSampleDescriptionIndex()
1032   Записывает в TrexDefaultSampleDuration значение FragmentInfo->TrexBox->GetDefaultSampleDuration()
1033   Записывает в TrexDefaultSampleSize значение FragmentInfo->TrexBox->GetDefaultSampleSize()
1034   Записывает в TrexDefaultSampleFlags значение FragmentInfo->TrexBox->GetDefaultSampleFlags()
1036 Иначе
1038   Записывает в TrexDefaultSampleDescriptionIndex значение 0
1039   Записывает в TrexDefaultSampleDuration значение 0
1040   Записывает в TrexDefaultSampleSize значение 0
1041   Записывает в TrexDefaultSampleFlags значение 0
```

<a id="sym-452679"></a>

## MP4Boxes::FMP4Track::FIterator::FTrafTrunIterator::StartAt

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Track.cpp, строка 1045 · function

```
bool MP4Boxes::FMP4Track::FIterator::FTrafTrunIterator::StartAt(uint32 InSampleNum)
```

Границы Ctags · строки 1045–1108

```
1047 Вызывает check(IsSetup())
1049 Записывает в TrunNumber значение 0
1050 Объявляет — TSharedPtr<FFragmentInfo::FTrackTrafs, ESPMode::ThreadSafe> Traf;
1051 Объявляет — TSharedPtr<FMP4BoxTRUN, ESPMode::ThreadSafe> Trun;
1053 Цикл — for(int32 trfIdx=0,trfIdxMax=FragmentInfo->TrackFragments.Num(); !Trun && trfIdx<trfIdxMax; ++trfIdx)
1055   Записывает в Traf значение FragmentInfo->TrackFragments[trfIdx]
1056   Если (InSampleNum >= Traf->AbsoluteFirstSampleNumber && InSampleNum < Traf->AbsoluteFirstSampleNumber + Traf->NumSamples)
1059     Записывает в FirstAbsoluteSampleNumber значение Traf->AbsoluteFirstSampleNumber
1060     Записывает в TrunStartDTS значение Traf->FirstTrackTotalDTS
1061     Объявляет — uint32 FrameNumInTraf = InSampleNum - Traf->AbsoluteFirstSampleNumber;
1062     Цикл — for(int32 i=0, iMax=Traf->TrunBoxes.Num(); i<iMax; ++i)
1064       Записывает в Trun значение Traf->TrunBoxes[i]
1065       Если (FrameNumInTraf < Traf->TrunBoxes[i]->GetNumberOfSamples())
1067         Записывает в TrafNumber значение trfIdx
1068         Записывает в TrunNumber значение i
1069         Записывает в SampleNumber значение FrameNumInTraf
1070         Выходит из ближайшего цикла или switch — break;
1072       Если (Trun->HasSampleDurations())
1074         Обновляет TrunStartDTS операцией += с Trun->GetTotalDuration()
1076       Иначе
1078         Обновляет TrunStartDTS операцией += с Trun->GetNumberOfSamples() * (Traf->TfhdBox->HasDefaultSampleDuration() ? Traf->TfhdBox->GetDefaultSampleDuration() : TrexDefaultSampleDuration)
1080       Обновляет FirstAbsoluteSampleNumber операцией += с Trun->GetNumberOfSamples()
1081       Обновляет FrameNumInTraf операцией -= с Trun->GetNumberOfSamples()
1091     Вызывает subsIt.SetBox(Traf->SubsBoxes.Num() ? Traf->SubsBoxes[0] : nullptr, Traf->NumSamples)
1092     Вызывает subsIt.SetToSampleNumber(SampleNumber)
1095     Вызывает sencIt.SetBox(FragmentInfo->TencBox, Traf->SencBox, Traf->NumSamples)
1096     Вызывает sencIt.SetToSampleNumber(SampleNumber)
1099 Вызывает check(Trun.IsValid())
1100 Если (!Trun)
1102   Возвращает false
1105 Вызывает Update(Traf)
1106 Вызывает Update(Trun)
1107 Возвращает true
```

<a id="sym-452680"></a>

## MP4Boxes::FMP4Track::FIterator::FTrafTrunIterator::Update

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Track.cpp, строка 1110 · function

```
void MP4Boxes::FMP4Track::FIterator::FTrafTrunIterator::Update(const TSharedPtr<FFragmentInfo::FTrackTrafs,ESPMode::ThreadSafe> & InTraf)
```

Границы Ctags · строки 1110–1145

```
1112 Записывает в DefaultSampleDescriptionIndex значение InTraf->TfhdBox->HasSampleDescriptionIndex() ? InTraf->TfhdBox->GetSampleDescriptionIndex() : TrexDefaultSampleDescriptionIndex
1113 Записывает в DefaultSampleDuration значение InTraf->TfhdBox->HasDefaultSampleDuration() ? InTraf->TfhdBox->GetDefaultSampleDuration() : TrexDefaultSampleDuration
1114 Записывает в DefaultSampleSize значение InTraf->TfhdBox->HasDefaultSampleSize() ? InTraf->TfhdBox->GetDefaultSampleSize() : TrexDefaultSampleSize
1115 Записывает в DefaultSampleFlags значение InTraf->TfhdBox->HasDefaultSampleFlags() ? InTraf->TfhdBox->GetDefaultSampleFlags() : TrexDefaultSampleFlags
1117 Записывает в BaseOffset значение 0
1119 Если (InTraf->TfhdBox->HasBaseDataOffset())
1121   Записывает в BaseOffset значение InTraf->TfhdBox->GetBaseDataOffset()
1123 Иначе
1123   Если (InTraf->TfhdBox->IsMoofDefaultBase())
1125     Записывает в BaseOffset значение InTraf->MoofBox->GetBoxFileOffset()
1127   Иначе
1129     Записывает в BaseOffset значение InTraf->MoofBox->GetBoxFileOffset()
1132 Записывает в BaseMediaDecodeTime значение InTraf->BaseMediaDecodeTime
1138 Если (InTraf->TrunBoxes.Num())
1140   Записывает в TrunFirstSampleAbsoluteByteOffset значение BaseOffset + (InTraf->TrunBoxes[0]->HasSampleOffset() ? InTraf->TrunBoxes[0]->GetSampleOffset() : 0)
1141   Записывает в TrunLastSampleAbsoluteByteOffset значение BaseOffset + (InTraf->TrunBoxes.Last()->HasSampleOffset() ? InTraf->TrunBoxes.Last()->GetSampleOffset() : 0)
1142   Объявляет — int64 LastSize = InTraf->TrunBoxes.Last()->HasSampleSizes() ? InTraf->TrunBoxes.Last()->GetTotalSampleSize() : InTraf->TrunBoxes.Last()->GetNumberOfSamples() * DefaultSampleSize;
1143   Обновляет TrunLastSampleAbsoluteByteOffset операцией += с LastSize
```

<a id="sym-452681"></a>

## MP4Boxes::FMP4Track::FIterator::FTrafTrunIterator::Update

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Track.cpp, строка 1147 · function

```
void MP4Boxes::FMP4Track::FIterator::FTrafTrunIterator::Update(const TSharedPtr<FMP4BoxTRUN,ESPMode::ThreadSafe> & InTrun)
```

Границы Ctags · строки 1147–1202

```
1151 Записывает в DataOffset значение InTrun->HasSampleOffset() ? InTrun->GetSampleOffset() : 0
1153 Если (InTrun->HasSampleSizes())
1155   Объявляет — const uint32* SampleSizes = InTrun->GetSampleSizes().GetData();
1156   Записывает в SampleSize значение SampleSizes[SampleNumber]
1157   Цикл — for(int32 i=0; i<SampleNumber; ++i)
1159     Обновляет DataOffset операцией += с *SampleSizes++
1162 Иначе
1164   Записывает в SampleSize значение DefaultSampleSize
1165   Обновляет DataOffset операцией += с SampleSize * SampleNumber
1167 Записывает в AbsoluteSampleByteOffset значение BaseOffset + DataOffset
1170 Записывает в SampleFlags значение InTrun->HasSampleFlags() ? InTrun->GetSampleFlags()[SampleNumber] : (SampleNumber == 0 && InTrun->HasFirstSampleFlags()) ? InTrun->GetFirstSampleFlags() : DefaultSampleFlags
1173 Если (InTrun->HasSampleDurations())
1175   Записывает в DTS значение 0
1176   Объявляет — const uint32* SampleDurations = InTrun->GetSampleDurations().GetData();
1177   Записывает в Duration значение SampleDurations[SampleNumber]
1178   Цикл — for(int32 i=0; i<SampleNumber; ++i)
1180     Обновляет DTS операцией += с *SampleDurations++
1183 Иначе
1185   Записывает в Duration значение DefaultSampleDuration
1186   Записывает в DTS значение Duration * SampleNumber
1188 Обновляет DTS операцией += с TrunStartDTS
1190 Если (InTrun->HasSampleCompositionTimeOffsets())
1192   Записывает в PTS значение DTS + InTrun->GetSampleCompositionTimeOffsets()[SampleNumber]
1194 Иначе
1196   Записывает в PTS значение DTS
1199 Записывает в SubsampleList значение subsIt.GetCurrentSubsamples()
1201 Записывает в EncryptionEntry значение sencIt.GetCurrentEntry()
```

<a id="sym-452682"></a>

## MP4Boxes::FMP4Track::FIterator::FTrafTrunIterator::Prev

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Track.cpp, строка 1204 · function

```
bool MP4Boxes::FMP4Track::FIterator::FTrafTrunIterator::Prev()
```

Границы Ctags · строки 1204–1293

```
1206 Вызывает check(IsSetup())
1208 Если (TrafNumber <= 0 && TrunNumber <= 0 && SampleNumber <= 0)
1210   Возвращает false
1214 Вызывает subsIt.Prev()
1216 Вызывает sencIt.Prev()
1218 Объявляет — TSharedPtr<FFragmentInfo::FTrackTrafs, ESPMode::ThreadSafe> Traf = FragmentInfo->TrackFragments[TrafNumber];
1219 Объявляет — TSharedPtr<FMP4BoxTRUN, ESPMode::ThreadSafe> Trun = Traf->TrunBoxes[TrunNumber];
1221 Если (SampleNumber > 0)
1223   Операция — --SampleNumber
1224   Записывает в SampleSize значение Trun->HasSampleSizes() ? Trun->GetSampleSizes()[SampleNumber] : DefaultSampleSize
1225   Обновляет DataOffset операцией -= с SampleSize
1226   Обновляет AbsoluteSampleByteOffset операцией -= с SampleSize
1227   Записывает в SampleFlags значение Trun->HasSampleFlags() ? Trun->GetSampleFlags()[SampleNumber] : (SampleNumber == 0 && Trun->HasFirstSampleFlags()) ? Trun->GetFirstSampleFlags() : DefaultSampleFlags
1228   Записывает в Duration значение Trun->HasSampleDurations() ? Trun->GetSampleDurations()[SampleNumber] : DefaultSampleDuration
1229   Записывает в DTS значение DTS - Duration
1230   Записывает в PTS значение DTS + (Trun->HasSampleCompositionTimeOffsets() ? Trun->GetSampleCompositionTimeOffsets()[SampleNumber] : 0)
1232   Записывает в SubsampleList значение subsIt.GetCurrentSubsamples()
1234   Записывает в EncryptionEntry значение sencIt.GetCurrentEntry()
1235   Возвращает true
1238 Если (TrunNumber > 0)
1240   Операция — --TrunNumber
1241   Записывает в Trun значение Traf->TrunBoxes[TrunNumber]
1243   Объявляет — const uint32 NumSamplesInTrun = Trun->GetNumberOfSamples();
1244   Вызывает check(NumSamplesInTrun)
1245   Обновляет FirstAbsoluteSampleNumber операцией -= с NumSamplesInTrun
1246   Объявляет — int64 TrunDuration = Trun->HasSampleDurations() ? Trun->GetTotalDuration() : NumSamplesInTrun * DefaultSampleDuration;
1247   Обновляет TrunStartDTS операцией -= с TrunDuration
1248   Записывает в SampleNumber значение NumSamplesInTrun - 1
1249   Вызывает Update(Trun)
1250   Возвращает true
1253 Если (TrafNumber > 0)
1255   Операция — --TrafNumber
1256   Записывает в Traf значение FragmentInfo->TrackFragments[TrafNumber]
1257   Вызывает Update(Traf)
1258   Записывает в FirstAbsoluteSampleNumber значение Traf->AbsoluteFirstSampleNumber
1259   Записывает в TrunStartDTS значение Traf->FirstTrackTotalDTS
1261   Вызывает check(!Traf->TrunBoxes.IsEmpty())
1262   Записывает в TrunNumber значение Traf->TrunBoxes.Num() - 1
1263   Цикл — for(int32 i=0; i<TrunNumber; ++i)
1265     Записывает в Trun значение Traf->TrunBoxes[i]
1266     Обновляет FirstAbsoluteSampleNumber операцией += с Trun->GetNumberOfSamples()
1267     Если (Trun->HasSampleDurations())
1269       Обновляет TrunStartDTS операцией += с Trun->GetTotalDuration()
1271     Иначе
1273       Обновляет TrunStartDTS операцией += с Trun->GetNumberOfSamples() * (Traf->TfhdBox->HasDefaultSampleDuration() ? Traf->TfhdBox->GetDefaultSampleDuration() : TrexDefaultSampleDuration)
1276   Записывает в Trun значение Traf->TrunBoxes[TrunNumber]
1278   Вызывает check(Trun->GetNumberOfSamples())
1279   Записывает в SampleNumber значение Trun->GetNumberOfSamples() - 1
1282   Вызывает subsIt.SetBox(Traf->SubsBoxes.Num() ? Traf->SubsBoxes[0] : nullptr, Traf->NumSamples)
1283   Вызывает subsIt.SetToSampleNumber(SampleNumber)
1286   Вызывает sencIt.SetBox(FragmentInfo->TencBox, Traf->SencBox, Traf->NumSamples)
1287   Вызывает sencIt.SetToSampleNumber(SampleNumber)
1289   Вызывает Update(Trun)
1290   Возвращает true
1292 Возвращает false
```

<a id="sym-452683"></a>

## MP4Boxes::FMP4Track::FIterator::FTrafTrunIterator::Next

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Track.cpp, строка 1295 · function

```
bool MP4Boxes::FMP4Track::FIterator::FTrafTrunIterator::Next()
```

Границы Ctags · строки 1295–1361

```
1297 Вызывает check(IsSetup())
1298 Вызывает check(TrafNumber >= 0 && TrunNumber >= 0 && SampleNumber >= 0)
1299 Объявляет — TSharedPtr<FFragmentInfo::FTrackTrafs, ESPMode::ThreadSafe> Traf = FragmentInfo->TrackFragments[TrafNumber];
1300 Объявляет — TSharedPtr<FMP4BoxTRUN, ESPMode::ThreadSafe> Trun = Traf->TrunBoxes[TrunNumber];
1303 Вызывает subsIt.Next()
1305 Вызывает sencIt.Next()
1308 Если (SampleNumber + 1 < (int32)Trun->GetNumberOfSamples())
1310   Операция — ++SampleNumber
1311   Обновляет DataOffset операцией += с SampleSize
1312   Обновляет AbsoluteSampleByteOffset операцией += с SampleSize
1313   Обновляет DTS операцией += с Duration
1314   Записывает в PTS значение DTS + (Trun->HasSampleCompositionTimeOffsets() ? Trun->GetSampleCompositionTimeOffsets()[SampleNumber] : 0)
1315   Записывает в SampleSize значение Trun->HasSampleSizes() ? Trun->GetSampleSizes()[SampleNumber] : DefaultSampleSize
1316   Записывает в SampleFlags значение Trun->HasSampleFlags() ? Trun->GetSampleFlags()[SampleNumber] : (SampleNumber == 0 && Trun->HasFirstSampleFlags()) ? Trun->GetFirstSampleFlags() : DefaultSampleFlags
1317   Записывает в Duration значение Trun->HasSampleDurations() ? Trun->GetSampleDurations()[SampleNumber] : DefaultSampleDuration
1319   Записывает в SubsampleList значение subsIt.GetCurrentSubsamples()
1321   Записывает в EncryptionEntry значение sencIt.GetCurrentEntry()
1322   Возвращает true
1325 Если (TrunNumber + 1 < Traf->TrunBoxes.Num())
1327   Записывает в TrunStartDTS значение DTS + Duration
1328   Обновляет FirstAbsoluteSampleNumber операцией += с Trun->GetNumberOfSamples()
1329   Операция — ++TrunNumber
1330   Записывает в Trun значение Traf->TrunBoxes[TrunNumber]
1331   Записывает в SampleNumber значение 0
1332   Вызывает Update(Trun)
1333   Возвращает true
1336 Если (TrafNumber + 1 < FragmentInfo->TrackFragments.Num())
1338   Операция — ++TrafNumber
1339   Записывает в Traf значение FragmentInfo->TrackFragments[TrafNumber]
1340   Вызывает Update(Traf)
1341   Записывает в FirstAbsoluteSampleNumber значение Traf->AbsoluteFirstSampleNumber
1342   Записывает в TrunStartDTS значение Traf->FirstTrackTotalDTS
1344   Вызывает check(!Traf->TrunBoxes.IsEmpty())
1345   Записывает в TrunNumber значение 0
1346   Записывает в Trun значение Traf->TrunBoxes[0]
1347   Записывает в SampleNumber значение 0
1350   Вызывает subsIt.SetBox(Traf->SubsBoxes.Num() ? Traf->SubsBoxes[0] : nullptr, Traf->NumSamples)
1351   Вызывает subsIt.SetToSampleNumber(SampleNumber)
1354   Вызывает sencIt.SetBox(FragmentInfo->TencBox, Traf->SencBox, Traf->NumSamples)
1355   Вызывает sencIt.SetToSampleNumber(SampleNumber)
1357   Вызывает Update(Trun)
1358   Возвращает true
1360 Возвращает false
```

<a id="sym-452684"></a>

## MP4Boxes::FMP4Track::FIterator::FTrafTrunIterator::GetCurrentTrafRemainingSampleInfo

Plugins/Media/MP4Utilities/Source/MP4Boxes/Private/MP4Track.cpp, строка 1363 · function

```
bool MP4Boxes::FMP4Track::FIterator::FTrafTrunIterator::GetCurrentTrafRemainingSampleInfo(FChunkInfo & OutInfo) const
```

Границы Ctags · строки 1363–1403

```
1365 Объявляет — TSharedPtr<FFragmentInfo::FTrackTrafs, ESPMode::ThreadSafe> Traf = FragmentInfo->TrackFragments[TrafNumber];
1366 Объявляет — TSharedPtr<FMP4BoxTRUN, ESPMode::ThreadSafe> Trun = Traf->TrunBoxes[TrunNumber];
1367 Объявляет — const int64 LastTrafSampleNumber = Traf->AbsoluteFirstSampleNumber + Traf->NumSamples;
1368 Объявляет — const int64 ThisSampleNumber = FirstAbsoluteSampleNumber + SampleNumber;
1369 Записывает в OutInfo.NumSamples значение LastTrafSampleNumber - ThisSampleNumber
1371 Записывает в OutInfo.SizeInBytes значение TrunLastSampleAbsoluteByteOffset - GetAbsoluteOffset()
1372 Записывает в OutInfo.Duration значение Duration
1373 Записывает в OutInfo.bIsLastChunk значение TrafNumber + 1 >= FragmentInfo->TrackFragments.Num()
1375 Объявляет — uint32 NextTrunSampleNumber = (uint32)SampleNumber + 1;
1376 Объявляет — int32 NextTrunNumber = TrunNumber + 1;
1377 Объявляет — bool bTrunHasSampleSizes = Trun->HasSampleSizes();
1378 Объявляет — bool bTrunHasSampleDurations = Trun->HasSampleDurations();
1379 Цикл с условием — while(1)
1382   Если (NextTrunSampleNumber < (int32)Trun->GetNumberOfSamples())
1384     Обновляет OutInfo.Duration операцией += с bTrunHasSampleDurations ? Trun->GetSampleDurations()[NextTrunSampleNumber] : DefaultSampleDuration
1386     Операция — ++NextTrunSampleNumber
1389   Иначе
1389     Если (NextTrunNumber < Traf->TrunBoxes.Num())
1391       Записывает в Trun значение Traf->TrunBoxes[NextTrunNumber]
1392       Записывает в bTrunHasSampleSizes значение Trun->HasSampleSizes()
1393       Записывает в bTrunHasSampleDurations значение Trun->HasSampleDurations()
1394       Записывает в NextTrunSampleNumber значение 0
1395       Операция — ++NextTrunNumber
1397     Иначе
1399       Выходит из ближайшего цикла или switch — break;
1402 Возвращает true
```

<a id="sym-452685"></a>

## MP4Boxes::FMP4BoxBase::Create

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxBase.h, строка 23 · function

```
TSharedPtr<FMP4BoxBase,ESPMode::ThreadSafe> MP4Boxes::FMP4BoxBase::Create(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 23–24

```
24 Возвращает MakeShareable<FMP4BoxBase>(new FMP4BoxBase(InParent, InBoxInfo))
```

<a id="sym-452686"></a>

## MP4Boxes::FMP4BoxBase::~FMP4BoxBase

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxBase.h, строка 25 · prototype

```
MP4Boxes::FMP4BoxBase::~FMP4BoxBase()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-452687"></a>

## MP4Boxes::FMP4BoxBase::GetBoxDataRAW

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxBase.h, строка 27 · prototype

```
UE_API TArray<uint8> MP4Boxes::FMP4BoxBase::GetBoxDataRAW() const
```

[Разбор связанной реализации](symbols-0453.md#sym-452408)

<a id="sym-452688"></a>

## MP4Boxes::FMP4BoxBase::GetBoxInfo

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxBase.h, строка 28 · function

```
const MP4Utilities::FMP4BoxInfo & MP4Boxes::FMP4BoxBase::GetBoxInfo() const
```

Границы Ctags · строки 28–29

```
29 Возвращает BoxInfo
```

<a id="sym-452689"></a>

## MP4Boxes::FMP4BoxBase::GetType

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxBase.h, строка 30 · function

```
uint32 MP4Boxes::FMP4BoxBase::GetType() const
```

AST · строки 30–31

```
31 Возвращает BoxInfo.Type
```

<a id="sym-452690"></a>

## MP4Boxes::FMP4BoxBase::GetBoxSize

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxBase.h, строка 32 · function

```
int64 MP4Boxes::FMP4BoxBase::GetBoxSize() const
```

AST · строки 32–33

```
33 Возвращает BoxInfo.Size
```

<a id="sym-452691"></a>

## MP4Boxes::FMP4BoxBase::GetBoxData

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxBase.h, строка 34 · function

```
TConstArrayView<uint8> MP4Boxes::FMP4BoxBase::GetBoxData() const
```

AST · строки 34–35

```
35 Возвращает BoxInfo.Data
```

<a id="sym-452692"></a>

## MP4Boxes::FMP4BoxBase::GetBoxFileOffset

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxBase.h, строка 36 · function

```
int64 MP4Boxes::FMP4BoxBase::GetBoxFileOffset() const
```

AST · строки 36–37

```
37 Возвращает BoxInfo.Offset
```

<a id="sym-452693"></a>

## MP4Boxes::FMP4BoxBase::GetBoxDataOffset

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxBase.h, строка 38 · function

```
int64 MP4Boxes::FMP4BoxBase::GetBoxDataOffset() const
```

AST · строки 38–39

```
39 Возвращает BoxInfo.DataOffset
```

<a id="sym-452694"></a>

## MP4Boxes::FMP4BoxBase::IsLeafBox

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxBase.h, строка 40 · function

```
bool MP4Boxes::FMP4BoxBase::IsLeafBox() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–41

```
41 Возвращает true
```

<a id="sym-452695"></a>

## MP4Boxes::FMP4BoxBase::IsListOfEntries

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxBase.h, строка 42 · function

```
bool MP4Boxes::FMP4BoxBase::IsListOfEntries() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–43

```
43 Возвращает false
```

<a id="sym-452696"></a>

## MP4Boxes::FMP4BoxBase::IsSampleDescription

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxBase.h, строка 44 · function

```
bool MP4Boxes::FMP4BoxBase::IsSampleDescription() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 44–45

```
45 Возвращает false
```

<a id="sym-452697"></a>

## MP4Boxes::FMP4BoxBase::GetParentBox

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxBase.h, строка 50 · function

```
TSharedPtr<FMP4BoxBase,ESPMode::ThreadSafe> MP4Boxes::FMP4BoxBase::GetParentBox() const
```

Возвращает результат ParentBox.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает ParentBox.Pin()
```

<a id="sym-452698"></a>

## MP4Boxes::FMP4BoxBase::FindParentBox

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxBase.h, строка 56 · function

```
TSharedPtr<T,ESPMode::ThreadSafe> MP4Boxes::FMP4BoxBase::FindParentBox(uint32 InType) const
```

AST · строки 56–68

```
58 Объявляет — TSharedPtr<FMP4BoxBase, ESPMode::ThreadSafe> Parent = ParentBox.Pin();
59 Цикл с условием — while(Parent.IsValid())
61   Если (Parent->GetType() == InType)
63     Возвращает StaticCastSharedPtr<T>(Parent)
65   Записывает в Parent значение Parent->ParentBox.Pin()
67 Возвращает nullptr
```

<a id="sym-452699"></a>

## MP4Boxes::FMP4BoxBase::GetChildren

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxBase.h, строка 73 · function

```
const TArray<TSharedPtr<FMP4BoxBase,ESPMode::ThreadSafe>> MP4Boxes::FMP4BoxBase::GetChildren() const
```

AST · строки 73–74

```
74 Возвращает Children
```

<a id="sym-452700"></a>

## MP4Boxes::FMP4BoxBase::FindBoxRecursive

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxBase.h, строка 78 · function

```
TSharedPtr<T,ESPMode::ThreadSafe> MP4Boxes::FMP4BoxBase::FindBoxRecursive(uint32 InType,int32 InMaxDepth=8) const
```

AST · строки 78–101

```
81 Цикл — for(int32 i=0,iMax=Children.Num(); i<iMax; ++i)
83   Если (Children[i]->GetType() == InType)
85     Возвращает StaticCastSharedPtr<T>(Children[i])
89 Если (InMaxDepth > 0)
91   Цикл — for(int32 i=0, iMax=Children.Num(); i<iMax; ++i)
93     Объявляет — TSharedPtr<T, ESPMode::ThreadSafe> Box = Children[i]->FindBoxRecursive<T>(InType, InMaxDepth - 1);
94     Если (Box.IsValid())
96       Возвращает Box
100 Возвращает nullptr
```

<a id="sym-452701"></a>

## MP4Boxes::FMP4BoxBase::FindBoxRecursiveByPredicate

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxBase.h, строка 104 · function

```
TSharedPtr<T,ESPMode::ThreadSafe> MP4Boxes::FMP4BoxBase::FindBoxRecursiveByPredicate(uint32 InType,Predicate InPredicate,int32 InMaxDepth=8) const
```

AST · строки 104–131

```
107 Цикл — for(int32 i=0,iMax=Children.Num(); i<iMax; ++i)
109   Если (Children[i]->GetType() == InType)
111     Объявляет — TSharedPtr<T, ESPMode::ThreadSafe> Elem = StaticCastSharedPtr<T>(Children[i]);
112     Если (::Invoke(InPredicate, Elem))
114       Возвращает Elem
119 Если (InMaxDepth > 0)
121   Цикл — for(int32 i=0, iMax=Children.Num(); i<iMax; ++i)
123     Объявляет — TSharedPtr<T, ESPMode::ThreadSafe> Box = Children[i]->FindBoxRecursiveByPredicate<T, Predicate>(InType, InPredicate, InMaxDepth - 1);
124     Если (Box.IsValid())
126       Возвращает Box
130 Возвращает nullptr
```

<a id="sym-452702"></a>

## MP4Boxes::FMP4BoxBase::GetAllBoxInstances

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxBase.h, строка 136 · function

```
void MP4Boxes::FMP4BoxBase::GetAllBoxInstances(TArray<TSharedPtr<T,ESPMode::ThreadSafe>> & OutAllBoxes,uint32 InType) const
```

AST · строки 136–145

```
138 Цикл — for(int32 i=0,iMax=Children.Num(); i<iMax; ++i)
140   Если (Children[i]->GetType() == InType)
142     Вызывает OutAllBoxes.Emplace(StaticCastSharedPtr<T>(Children[i]))
```

<a id="sym-452703"></a>

## MP4Boxes::FMP4BoxBase::GetAllBoxInstancesByPredicate

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxBase.h, строка 148 · function

```
void MP4Boxes::FMP4BoxBase::GetAllBoxInstancesByPredicate(TArray<TSharedPtr<T,ESPMode::ThreadSafe>> & OutAllBoxes,uint32 InType,Predicate InPredicate,int32 InMaxDepth=8) const
```

AST · строки 148–168

```
150 Цикл — for(int32 i=0,iMax=Children.Num(); i<iMax; ++i)
152   Если (Children[i]->GetType() == InType)
154     Объявляет — TSharedPtr<T, ESPMode::ThreadSafe> Elem = StaticCastSharedPtr<T>(Children[i]);
155     Если (::Invoke(InPredicate, Elem))
157       Вызывает OutAllBoxes.Emplace(Elem)
161 Если (InMaxDepth > 0)
163   Цикл — for(int32 i=0, iMax=Children.Num(); i<iMax; ++i)
165     Вызывает Children[i]->GetAllBoxInstancesByPredicate<T, Predicate>(OutAllBoxes, InType, InPredicate, InMaxDepth - 1)
```

<a id="sym-452704"></a>

## MP4Boxes::FMP4BoxBase::AddChildBox

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxBase.h, строка 173 · function

```
bool MP4Boxes::FMP4BoxBase::AddChildBox(TSharedPtr<FMP4BoxBase,ESPMode::ThreadSafe> InChildBox)
```

AST · строки 173–181

```
175 Если (InChildBox.IsValid())
177   Вызывает Children.Emplace(MoveTemp(InChildBox))
178   Возвращает true
180 Возвращает false
```

<a id="sym-452705"></a>

## MP4Boxes::FMP4BoxBase::ProcessBoxChildrenRecursively

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxBase.h, строка 183 · prototype

```
UE_API void MP4Boxes::FMP4BoxBase::ProcessBoxChildrenRecursively(MP4Utilities::FMP4AtomReader & InOutReader,const MP4Utilities::FMP4BoxInfo & InCurrentBoxInfo)
```

[Разбор связанной реализации](symbols-0453.md#sym-452409)

<a id="sym-452706"></a>

## MP4Boxes::FMP4BoxBase::SetRootBoxData

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxBase.h, строка 185 · function

```
void MP4Boxes::FMP4BoxBase::SetRootBoxData(const TSharedPtr<MP4Utilities::FMP4BoxInfo,ESPMode::ThreadSafe> & InRootBoxData)
```

Выполняет присваивание RootBoxData из InRootBoxData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 185–186

```
186 Записывает в RootBoxData значение InRootBoxData
```

<a id="sym-452707"></a>

## MP4Boxes::FMP4BoxBase::FMP4BoxBase

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxBase.h, строка 188 · function

```
MP4Boxes::FMP4BoxBase::FMP4BoxBase(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 188–189

```
188 Инициализирует — : ParentBox(InParent), BoxInfo(InBoxInfo)
189 Пустое тело функции.
```

<a id="sym-452708"></a>

## MP4Boxes::FMP4BoxTreeParser::ParseBoxTree

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxBase.h, строка 202 · prototype

```
UE_API bool MP4Boxes::FMP4BoxTreeParser::ParseBoxTree(const TSharedPtr<MP4Utilities::FMP4BoxInfo,ESPMode::ThreadSafe> & InRootBox)
```

[Разбор связанной реализации](symbols-0453.md#sym-452411)

<a id="sym-452709"></a>

## MP4Boxes::FMP4BoxTreeParser::GetBoxTree

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxBase.h, строка 203 · function

```
TSharedPtr<FMP4BoxBase,ESPMode::ThreadSafe> MP4Boxes::FMP4BoxTreeParser::GetBoxTree() const
```

AST · строки 203–204

```
204 Возвращает BoxTree
```

<a id="sym-452710"></a>

## MP4Boxes::FMP4BoxTreeParser::ParseBoxTreeInternal

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxBase.h, строка 206 · prototype

```
UE_API bool MP4Boxes::FMP4BoxTreeParser::ParseBoxTreeInternal(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBox)
```

[Разбор связанной реализации](symbols-0453.md#sym-452410)

<a id="sym-452711"></a>

## MP4Boxes::FSTTSBoxIterator::SetBox

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 21 · function

```
void MP4Boxes::FSTTSBoxIterator::SetBox(const TSharedPtr<FMP4BoxSTTS,ESPMode::ThreadSafe> & InSttsBox)
```

AST · строки 21–31

```
23 Записывает в SttsBox значение InSttsBox
24 Записывает в NumTotalSamples значение SttsBox->GetNumTotalSamples()
25 Записывает в ConstantSampleDuration значение SttsBox->GetConstantSampleDuration()
26 Записывает в Time значение 0
27 Записывает в CurrentSampleNum значение 0
28 Записывает в LocalPosInCurrent значение 0
29 Записывает в CurrentDuration значение NumTotalSamples ? SttsBox->GetEntries()[0].sample_delta : 0
30 Записывает в CurrentEntryIndex значение 0
```

<a id="sym-452712"></a>

## MP4Boxes::FSTTSBoxIterator::SetToSampleNumber

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 33 · function

```
void MP4Boxes::FSTTSBoxIterator::SetToSampleNumber(uint32 InSampleNum)
```

AST с фрагментами · строки 33–55

```
35 Вызывает check(SttsBox.IsValid())
36 Вызывает check(InSampleNum < NumTotalSamples)
37 Записывает в InSampleNum значение InSampleNum < NumTotalSamples ? InSampleNum : NumTotalSamples - 1
38 Объявляет — const TArray<FMP4BoxSTTS::FEntry>& Entries(SttsBox->GetEntries());
39 Записывает в Time значение 0
40 Записывает в CurrentEntryIndex значение 0
41 Записывает в LocalPosInCurrent значение 0
42 Записывает в CurrentDuration значение Entries[0].sample_delta
43 Объявляет — uint32 n = 0;
45 Цикл с условием — while(n + Entries[CurrentEntryIndex].sample_count <= InSampleNum)
47   Обновляет n операцией += с Entries[CurrentEntryIndex].sample_count
48   Обновляет Time операцией += с Entries[CurrentEntryIndex].sample_count * (int64)CurrentDuration
49   Операция — ++CurrentEntryIndex
50   Записывает в CurrentDuration значение Entries[CurrentEntryIndex].sample_delta
52 Записывает в LocalPosInCurrent значение InSampleNum - n
53 Обновляет Time операцией += с LocalPosInCurrent * (int64)CurrentDuration
54 Записывает в CurrentSampleNum значение InSampleNum
```

<a id="sym-452713"></a>

## MP4Boxes::FSTTSBoxIterator::Next

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 57 · function

```
bool MP4Boxes::FSTTSBoxIterator::Next()
```

AST с фрагментами · строки 57–76

```
59 Вызывает check(SttsBox.IsValid())
60 Если (IsLast())
62   Возвращает false
64 Обновляет Time операцией += с CurrentDuration
65 Операция — ++CurrentSampleNum
67 Объявляет — const TArray<FMP4BoxSTTS::FEntry>& Entries(SttsBox->GetEntries());
68 Если (++LocalPosInCurrent >= Entries[CurrentEntryIndex].sample_count)
71   Операция — ++CurrentEntryIndex
72   Записывает в CurrentDuration значение Entries[CurrentEntryIndex].sample_delta
73   Записывает в LocalPosInCurrent значение 0
75 Возвращает true
```

<a id="sym-452714"></a>

## MP4Boxes::FSTTSBoxIterator::Prev

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 78 · function

```
bool MP4Boxes::FSTTSBoxIterator::Prev()
```

AST с фрагментами · строки 78–102

```
80 Вызывает check(SttsBox.IsValid())
81 Если (IsFirst())
83   Возвращает false
86 Если (LocalPosInCurrent > 0)
89   Операция — --LocalPosInCurrent
91 Иначе
94   Объявляет — const TArray<FMP4BoxSTTS::FEntry>& Entries(SttsBox->GetEntries());
95   Операция — --CurrentEntryIndex
96   Записывает в LocalPosInCurrent значение Entries[CurrentEntryIndex].sample_count - 1
97   Записывает в CurrentDuration значение Entries[CurrentEntryIndex].sample_delta
99 Обновляет Time операцией -= с CurrentDuration
100 Операция — --CurrentSampleNum
101 Возвращает true
```

<a id="sym-452715"></a>

## MP4Boxes::FSTTSBoxIterator::GetCurrentTime

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 104 · function

```
int64 MP4Boxes::FSTTSBoxIterator::GetCurrentTime() const
```

AST · строки 104–105

```
105 Возвращает Time
```

<a id="sym-452716"></a>

## MP4Boxes::FSTTSBoxIterator::GetConstantSampleDuration

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 106 · function

```
int64 MP4Boxes::FSTTSBoxIterator::GetConstantSampleDuration() const
```

AST · строки 106–107

```
107 Возвращает ConstantSampleDuration
```

<a id="sym-452717"></a>

## MP4Boxes::FSTTSBoxIterator::GetCurrentDuration

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 108 · function

```
uint32 MP4Boxes::FSTTSBoxIterator::GetCurrentDuration() const
```

AST · строки 108–109

```
109 Возвращает CurrentDuration
```

<a id="sym-452718"></a>

## MP4Boxes::FSTTSBoxIterator::GetCurrentSampleNum

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 110 · function

```
uint32 MP4Boxes::FSTTSBoxIterator::GetCurrentSampleNum() const
```

AST · строки 110–111

```
111 Возвращает CurrentSampleNum
```

<a id="sym-452719"></a>

## MP4Boxes::FSTTSBoxIterator::GetNumTotalSamples

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 112 · function

```
uint32 MP4Boxes::FSTTSBoxIterator::GetNumTotalSamples() const
```

AST · строки 112–113

```
113 Возвращает NumTotalSamples
```

<a id="sym-452720"></a>

## MP4Boxes::FSTTSBoxIterator::IsFirst

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 114 · function

```
bool MP4Boxes::FSTTSBoxIterator::IsFirst() const
```

Результат определяет оператор == для левого операнда CurrentSampleNum и правого операнда 0.

AST · строки 114–115

```
115 Возвращает CurrentSampleNum == 0
```

<a id="sym-452721"></a>

## MP4Boxes::FSTTSBoxIterator::IsLast

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 116 · function

```
bool MP4Boxes::FSTTSBoxIterator::IsLast() const
```

AST · строки 116–117

```
117 Возвращает CurrentSampleNum + 1 >= NumTotalSamples
```

<a id="sym-452722"></a>

## MP4Boxes::FCTTSBoxIterator::SetBox

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 134 · function

```
void MP4Boxes::FCTTSBoxIterator::SetBox(const TSharedPtr<FMP4BoxCTTS,ESPMode::ThreadSafe> & InCttsBox,uint32 InMaxSamples)
```

AST · строки 134–150

```
136 Если (InCttsBox.IsValid())
138   Записывает в CttsBox значение InCttsBox
139   Записывает в NumTotalSamples значение CttsBox->GetNumTotalSamples()
140   Записывает в CurrentOffset значение NumTotalSamples ? CttsBox->GetEntries()[0].sample_offset : 0
142 Иначе
144   Записывает в NumTotalSamples значение InMaxSamples
145   Записывает в CurrentOffset значение 0
147 Записывает в CurrentSampleNum значение 0
148 Записывает в LocalPosInCurrent значение 0
149 Записывает в CurrentEntryIndex значение 0
```

<a id="sym-452723"></a>

## MP4Boxes::FCTTSBoxIterator::SetToSampleNumber

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 152 · function

```
void MP4Boxes::FCTTSBoxIterator::SetToSampleNumber(uint32 InSampleNum)
```

AST с фрагментами · строки 152–173

```
154 Вызывает check(InSampleNum < NumTotalSamples)
155 Записывает в InSampleNum значение InSampleNum < NumTotalSamples ? InSampleNum : NumTotalSamples - 1
156 Если (CttsBox.IsValid())
158   Объявляет — const TArray<FMP4BoxCTTS::FEntry>& Entries(CttsBox->GetEntries());
159   Записывает в CurrentEntryIndex значение 0
160   Записывает в LocalPosInCurrent значение 0
161   Записывает в CurrentOffset значение Entries[0].sample_offset
162   Объявляет — uint32 n = 0;
164   Цикл с условием — while(n + Entries[CurrentEntryIndex].sample_count <= InSampleNum)
166     Обновляет n операцией += с Entries[CurrentEntryIndex].sample_count
167     Операция — ++CurrentEntryIndex
168     Записывает в CurrentOffset значение Entries[CurrentEntryIndex].sample_offset
170   Записывает в LocalPosInCurrent значение InSampleNum - n
172 Записывает в CurrentSampleNum значение InSampleNum
```

<a id="sym-452724"></a>

## MP4Boxes::FCTTSBoxIterator::Next

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 175 · function

```
bool MP4Boxes::FCTTSBoxIterator::Next()
```

AST с фрагментами · строки 175–195

```
177 Если (IsLast())
179   Возвращает false
181 Если (CttsBox.IsValid())
184   Объявляет — const TArray<FMP4BoxCTTS::FEntry>& Entries(CttsBox->GetEntries());
185   Если (++LocalPosInCurrent >= Entries[CurrentEntryIndex].sample_count)
188     Операция — ++CurrentEntryIndex
189     Записывает в CurrentOffset значение Entries[CurrentEntryIndex].sample_offset
190     Записывает в LocalPosInCurrent значение 0
193 Операция — ++CurrentSampleNum
194 Возвращает true
```

<a id="sym-452725"></a>

## MP4Boxes::FCTTSBoxIterator::Prev

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 197 · function

```
bool MP4Boxes::FCTTSBoxIterator::Prev()
```

AST с фрагментами · строки 197–222

```
199 Если (IsFirst())
201   Возвращает false
203 Если (CttsBox.IsValid())
206   Если (LocalPosInCurrent > 0)
209     Операция — --LocalPosInCurrent
211   Иначе
214     Объявляет — const TArray<FMP4BoxCTTS::FEntry>& Entries(CttsBox->GetEntries());
215     Операция — --CurrentEntryIndex
216     Записывает в LocalPosInCurrent значение Entries[CurrentEntryIndex].sample_count - 1
217     Записывает в CurrentOffset значение Entries[CurrentEntryIndex].sample_offset
220 Операция — --CurrentSampleNum
221 Возвращает true
```

<a id="sym-452726"></a>

## MP4Boxes::FCTTSBoxIterator::GetCurrentOffset

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 224 · function

```
int64 MP4Boxes::FCTTSBoxIterator::GetCurrentOffset() const
```

AST · строки 224–225

```
225 Возвращает CurrentOffset
```

<a id="sym-452727"></a>

## MP4Boxes::FCTTSBoxIterator::GetCurrentSampleNum

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 226 · function

```
uint32 MP4Boxes::FCTTSBoxIterator::GetCurrentSampleNum() const
```

AST · строки 226–227

```
227 Возвращает CurrentSampleNum
```

<a id="sym-452728"></a>

## MP4Boxes::FCTTSBoxIterator::IsFirst

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 228 · function

```
bool MP4Boxes::FCTTSBoxIterator::IsFirst() const
```

Результат определяет оператор == для левого операнда CurrentSampleNum и правого операнда 0.

AST · строки 228–229

```
229 Возвращает CurrentSampleNum == 0
```

<a id="sym-452729"></a>

## MP4Boxes::FCTTSBoxIterator::IsLast

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 230 · function

```
bool MP4Boxes::FCTTSBoxIterator::IsLast() const
```

AST · строки 230–231

```
231 Возвращает CurrentSampleNum + 1 >= NumTotalSamples
```

<a id="sym-452730"></a>

## MP4Boxes::FSTSCBoxIterator::SetBox

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 246 · function

```
void MP4Boxes::FSTSCBoxIterator::SetBox(const TSharedPtr<FMP4BoxSTSC,ESPMode::ThreadSafe> & InStscBox,uint32 InMaxSamples)
```

AST с фрагментами · строки 246–266

```
248 Записывает в StscBox значение InStscBox
249 Записывает в NumTotalSamples значение InMaxSamples
250 Записывает в CurrentSampleNum значение 0
252 Если (StscBox->GetEntries().Num())
254   Объявляет — const TArray<FMP4BoxSTSC::FEntry>& Entries(StscBox->GetEntries());
255   Записывает в Current_first_chunk значение Entries[0].first_chunk
256   Записывает в Current_samples_per_chunk значение Entries[0].samples_per_chunk
257   Записывает в Current_sample_description_index значение Entries[0].sample_description_index
259 Иначе
261   Записывает в Current_first_chunk значение 0
262   Записывает в Current_samples_per_chunk значение 0
264 Записывает в CurrentEntryIndex значение 0
265 Записывает в LocalSampleInChunk значение 0
```

<a id="sym-452731"></a>

## MP4Boxes::FSTSCBoxIterator::SetToSampleNumber

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 268 · function

```
void MP4Boxes::FSTSCBoxIterator::SetToSampleNumber(uint32 InSampleNum)
```

AST с фрагментами · строки 268–302

```
270 Если (StscBox.IsValid() && StscBox->GetEntries().Num())
272   Записывает в InSampleNum значение InSampleNum < NumTotalSamples ? InSampleNum : NumTotalSamples-1
273   Объявляет — const TArray<FMP4BoxSTSC::FEntry>& Entries(StscBox->GetEntries());
274   Объявляет — const uint32 MaxEntries = Entries.Num();
275   Объявляет — uint32 n=0;
276   Записывает в CurrentEntryIndex значение 0
277   Записывает в Current_first_chunk значение Entries[0].first_chunk
278   Записывает в Current_samples_per_chunk значение Entries[0].samples_per_chunk
279   Записывает в Current_sample_description_index значение Entries[0].sample_description_index
280   Цикл с условием — while(1)
282     Обновляет n операцией += с Current_samples_per_chunk
283     Если (n > InSampleNum)
285       Записывает в LocalSampleInChunk значение Current_samples_per_chunk - (n - InSampleNum)
286       Выходит из ближайшего цикла или switch — break;
288     Иначе
290       Операция — ++Current_first_chunk
291       Если (CurrentEntryIndex + 1 < MaxEntries && Current_first_chunk == Entries[CurrentEntryIndex + 1].first_chunk)
293         Операция — ++CurrentEntryIndex
294         Записывает в Current_first_chunk значение Entries[CurrentEntryIndex].first_chunk
295         Записывает в Current_samples_per_chunk значение Entries[CurrentEntryIndex].samples_per_chunk
296         Записывает в Current_sample_description_index значение Entries[CurrentEntryIndex].sample_description_index
300   Записывает в CurrentSampleNum значение InSampleNum
```

<a id="sym-452732"></a>

## MP4Boxes::FSTSCBoxIterator::Next

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 304 · function

```
bool MP4Boxes::FSTSCBoxIterator::Next()
```

AST с фрагментами · строки 304–332

```
306 Если (StscBox.IsValid())
308   Если (IsLast())
310     Возвращает false
313   Операция — ++CurrentSampleNum
315   Если (++LocalSampleInChunk == Current_samples_per_chunk)
317     Объявляет — const TArray<FMP4BoxSTSC::FEntry>& Entries(StscBox->GetEntries());
318     Объявляет — const uint32 MaxEntries = Entries.Num();
319     Записывает в LocalSampleInChunk значение 0
320     Операция — ++Current_first_chunk
321     Если (CurrentEntryIndex + 1 < MaxEntries && Current_first_chunk == Entries[CurrentEntryIndex + 1].first_chunk)
323       Операция — ++CurrentEntryIndex
324       Записывает в Current_first_chunk значение Entries[CurrentEntryIndex].first_chunk
325       Записывает в Current_samples_per_chunk значение Entries[CurrentEntryIndex].samples_per_chunk
326       Записывает в Current_sample_description_index значение Entries[CurrentEntryIndex].sample_description_index
329   Возвращает true
331 Возвращает false
```

<a id="sym-452733"></a>

## MP4Boxes::FSTSCBoxIterator::Prev

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 334 · function

```
bool MP4Boxes::FSTSCBoxIterator::Prev()
```

AST с фрагментами · строки 334–370

```
336 Если (StscBox.IsValid())
338   Если (IsFirst())
340     Возвращает false
343   Операция — --CurrentSampleNum
345   Если (LocalSampleInChunk > 0)
347     Операция — --LocalSampleInChunk
349   Иначе
351     Объявляет — const TArray<FMP4BoxSTSC::FEntry>& Entries(StscBox->GetEntries());
352     Вызывает check(Current_first_chunk)
354     Если (Current_first_chunk == Entries[CurrentEntryIndex].first_chunk)
357       Если (CurrentEntryIndex)
359         Операция — --CurrentEntryIndex
360         Записывает в Current_samples_per_chunk значение Entries[CurrentEntryIndex].samples_per_chunk
361         Записывает в Current_sample_description_index значение Entries[CurrentEntryIndex].sample_description_index
364     Операция — --Current_first_chunk
365     Записывает в LocalSampleInChunk значение Current_samples_per_chunk - 1
367   Возвращает true
369 Возвращает false
```

<a id="sym-452734"></a>

## MP4Boxes::FSTSCBoxIterator::GetCurrentChunkIndex

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 373 · function

```
uint32 MP4Boxes::FSTSCBoxIterator::GetCurrentChunkIndex() const
```

AST · строки 373–374

```
374 Возвращает Current_first_chunk
```

<a id="sym-452735"></a>

## MP4Boxes::FSTSCBoxIterator::GetNumSamplesInCurrentChunk

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 375 · function

```
uint32 MP4Boxes::FSTSCBoxIterator::GetNumSamplesInCurrentChunk() const
```

AST · строки 375–376

```
376 Возвращает Current_samples_per_chunk
```

<a id="sym-452736"></a>

## MP4Boxes::FSTSCBoxIterator::GetSampleIndexInCurrentChunk

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 377 · function

```
uint32 MP4Boxes::FSTSCBoxIterator::GetSampleIndexInCurrentChunk() const
```

AST · строки 377–378

```
378 Возвращает LocalSampleInChunk
```

<a id="sym-452737"></a>

## MP4Boxes::FSTSCBoxIterator::GetCurrentSampleNum

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 379 · function

```
uint32 MP4Boxes::FSTSCBoxIterator::GetCurrentSampleNum() const
```

AST · строки 379–380

```
380 Возвращает CurrentSampleNum
```

<a id="sym-452738"></a>

## MP4Boxes::FSTSCBoxIterator::IsFirst

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 381 · function

```
bool MP4Boxes::FSTSCBoxIterator::IsFirst() const
```

Результат определяет оператор == для левого операнда CurrentSampleNum и правого операнда 0.

AST · строки 381–382

```
382 Возвращает CurrentSampleNum == 0
```

<a id="sym-452739"></a>

## MP4Boxes::FSTSCBoxIterator::IsLast

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 383 · function

```
bool MP4Boxes::FSTSCBoxIterator::IsLast() const
```

AST · строки 383–384

```
384 Возвращает CurrentSampleNum + 1 >= NumTotalSamples
```

<a id="sym-452740"></a>

## MP4Boxes::FSTSCBoxIterator::IsFinalChunk

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 386 · function

```
bool MP4Boxes::FSTSCBoxIterator::IsFinalChunk() const
```

AST · строки 386–395

```
388 Если (!StscBox.IsValid())
390   Возвращает true
392 Объявляет — const uint32 NumSmpInLast = StscBox->GetEntries().Num() ? StscBox->GetEntries().Last().samples_per_chunk : 0;
393 Объявляет — const uint32 FirstSampleNumInLastChunk = NumTotalSamples - NumSmpInLast;
394 Возвращает CurrentSampleNum >= FirstSampleNumInLastChunk
```

<a id="sym-452741"></a>

## MP4Boxes::FSTSZBoxIterator::SetBox

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 412 · function

```
void MP4Boxes::FSTSZBoxIterator::SetBox(const TSharedPtr<FMP4BoxSTSZ,ESPMode::ThreadSafe> & InStszBox)
```

AST · строки 412–418

```
414 Вызывает check(InStszBox.IsValid())
415 Записывает в StszBox значение InStszBox
416 Записывает в NumTotalSamples значение StszBox->GetNumberOfSamples()
417 Записывает в CurrentSampleNum значение 0
```

<a id="sym-452742"></a>

## MP4Boxes::FSTSZBoxIterator::GetBox

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 420 · function

```
TSharedPtr<FMP4BoxSTSZ,ESPMode::ThreadSafe> MP4Boxes::FSTSZBoxIterator::GetBox() const
```

AST · строки 420–423

```
422 Возвращает StszBox
```

<a id="sym-452743"></a>

## MP4Boxes::FSTSZBoxIterator::SetToSampleNumber

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 425 · function

```
void MP4Boxes::FSTSZBoxIterator::SetToSampleNumber(uint32 InSampleNum)
```

AST · строки 425–428

```
427 Записывает в CurrentSampleNum значение InSampleNum < NumTotalSamples ? InSampleNum : NumTotalSamples-1
```

<a id="sym-452744"></a>

## MP4Boxes::FSTSZBoxIterator::Next

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 430 · function

```
bool MP4Boxes::FSTSZBoxIterator::Next()
```

AST · строки 430–442

```
432 Если (StszBox.IsValid())
434   Если (IsLast())
436     Возвращает false
438   Операция — ++CurrentSampleNum
439   Возвращает true
441 Возвращает false
```

<a id="sym-452745"></a>

## MP4Boxes::FSTSZBoxIterator::Prev

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 444 · function

```
bool MP4Boxes::FSTSZBoxIterator::Prev()
```

AST · строки 444–456

```
446 Если (StszBox.IsValid())
448   Если (IsFirst())
450     Возвращает false
452   Операция — --CurrentSampleNum
453   Возвращает true
455 Возвращает false
```

<a id="sym-452746"></a>

## MP4Boxes::FSTSZBoxIterator::GetCurrentSampleSize

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 458 · function

```
uint32 MP4Boxes::FSTSZBoxIterator::GetCurrentSampleSize() const
```

AST · строки 458–462

```
460 Вызывает check(StszBox.IsValid())
461 Возвращает StszBox->GetSizeOfSample(CurrentSampleNum)
```

<a id="sym-452747"></a>

## MP4Boxes::FSTSZBoxIterator::GetSampleSizeForSampleNum

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 464 · function

```
uint32 MP4Boxes::FSTSZBoxIterator::GetSampleSizeForSampleNum(uint32 InForSampleNum) const
```

AST · строки 464–468

```
466 Вызывает check(StszBox.IsValid())
467 Возвращает StszBox->GetSizeOfSample(InForSampleNum)
```

<a id="sym-452748"></a>

## MP4Boxes::FSTSZBoxIterator::GetNumTotalSamples

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 470 · function

```
uint32 MP4Boxes::FSTSZBoxIterator::GetNumTotalSamples() const
```

AST · строки 470–471

```
471 Возвращает NumTotalSamples
```

<a id="sym-452749"></a>

## MP4Boxes::FSTSZBoxIterator::GetCurrentSampleNum

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 472 · function

```
uint32 MP4Boxes::FSTSZBoxIterator::GetCurrentSampleNum() const
```

AST · строки 472–473

```
473 Возвращает CurrentSampleNum
```

<a id="sym-452750"></a>

## MP4Boxes::FSTSZBoxIterator::IsFirst

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 474 · function

```
bool MP4Boxes::FSTSZBoxIterator::IsFirst() const
```

Результат определяет оператор == для левого операнда CurrentSampleNum и правого операнда 0.

AST · строки 474–475

```
475 Возвращает CurrentSampleNum == 0
```

<a id="sym-452751"></a>

## MP4Boxes::FSTSZBoxIterator::IsLast

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 476 · function

```
bool MP4Boxes::FSTSZBoxIterator::IsLast() const
```

AST · строки 476–477

```
477 Возвращает CurrentSampleNum + 1 >= NumTotalSamples
```

<a id="sym-452752"></a>

## MP4Boxes::FSTCOBoxIterator::SetBox

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 490 · function

```
void MP4Boxes::FSTCOBoxIterator::SetBox(const TSharedPtr<FMP4BoxSTCO,ESPMode::ThreadSafe> & InStcoBox)
```

AST · строки 490–494

```
492 Вызывает check(InStcoBox.IsValid())
493 Записывает в StcoBox значение InStcoBox
```

<a id="sym-452753"></a>

## MP4Boxes::FSTCOBoxIterator::SetToSampleNumber

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 496 · function

```
void MP4Boxes::FSTCOBoxIterator::SetToSampleNumber(uint32 InSampleNum)
```

AST · строки 496–498

```
497 Пустое тело функции.
```

<a id="sym-452754"></a>

## MP4Boxes::FSTCOBoxIterator::GetOffsetForChunkIndex

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 500 · function

```
uint64 MP4Boxes::FSTCOBoxIterator::GetOffsetForChunkIndex(uint32 InChunkIndex) const
```

AST · строки 500–503

```
502 Возвращает StcoBox.IsValid() ? StcoBox->GetChunkOffset(InChunkIndex) : 0
```

<a id="sym-452755"></a>

## MP4Boxes::FSTSSBoxIterator::SetBox

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 512 · function

```
void MP4Boxes::FSTSSBoxIterator::SetBox(const TSharedPtr<FMP4BoxSTSS,ESPMode::ThreadSafe> & InStssBox,uint32 InMaxSamples)
```

AST · строки 512–519

```
514 Записывает в StssBox значение InStssBox
515 Записывает в NumTotalSamples значение InMaxSamples
516 Записывает в CurrentSampleNum значение 0
517 Записывает в CurrentEntryIndex значение 0
518 Записывает в bCurrentIsSyncSample значение !StssBox.IsValid() || (StssBox.IsValid() && StssBox->GetEntries().Num() && StssBox->GetEntries()[0] == 1)
```

<a id="sym-452756"></a>

## MP4Boxes::FSTSSBoxIterator::SetToSampleNumber

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 521 · function

```
void MP4Boxes::FSTSSBoxIterator::SetToSampleNumber(uint32 InSampleNum)
```

AST с фрагментами · строки 521–538

```
523 Записывает в InSampleNum значение InSampleNum < NumTotalSamples ? InSampleNum : NumTotalSamples-1
524 Если (StssBox.IsValid())
526   Объявляет — const TArray<uint32>& Entries(StssBox->GetEntries());
527   Объявляет — const uint32 SampleNumPlus1 = InSampleNum + 1;
528   Цикл — for(CurrentEntryIndex=0; CurrentEntryIndex<(uint32)Entries.Num(); ++CurrentEntryIndex)
530     Если (Entries[CurrentEntryIndex] >= SampleNumPlus1)
532       Выходит из ближайшего цикла или switch — break;
535   Записывает в bCurrentIsSyncSample значение CurrentEntryIndex < (uint32)Entries.Num() ? Entries[CurrentEntryIndex] == SampleNumPlus1 : false
537 Записывает в CurrentSampleNum значение InSampleNum
```

<a id="sym-452757"></a>

## MP4Boxes::FSTSSBoxIterator::Next

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 540 · function

```
bool MP4Boxes::FSTSSBoxIterator::Next()
```

AST с фрагментами · строки 540–558

```
542 Если (IsLast())
544   Возвращает false
546 Операция — ++CurrentSampleNum
547 Если (StssBox.IsValid())
549   Объявляет — const TArray<uint32>& Entries(StssBox->GetEntries());
550   Объявляет — const uint32 SampleNumPlus1 = CurrentSampleNum + 1;
551   Цикл с условием — while(CurrentEntryIndex < (uint32)Entries.Num() && Entries[CurrentEntryIndex] < SampleNumPlus1)
553     Операция — ++CurrentEntryIndex
555   Записывает в bCurrentIsSyncSample значение CurrentEntryIndex < (uint32)Entries.Num() ? Entries[CurrentEntryIndex] == SampleNumPlus1 : false
557 Возвращает true
```

<a id="sym-452758"></a>

## MP4Boxes::FSTSSBoxIterator::Prev

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 560 · function

```
bool MP4Boxes::FSTSSBoxIterator::Prev()
```

AST с фрагментами · строки 560–582

```
562 Если (IsFirst())
564   Возвращает false
566 Операция — --CurrentSampleNum
567 Если (StssBox.IsValid())
569   Объявляет — const TArray<uint32>& Entries(StssBox->GetEntries());
570   Объявляет — const uint32 SampleNumPlus1 = CurrentSampleNum + 1;
571   Если (Entries.Num())
573     Записывает в CurrentEntryIndex значение CurrentEntryIndex < (uint32)Entries.Num() ? CurrentEntryIndex : Entries.Num()-1
574     Цикл с условием — while(CurrentEntryIndex > 0 && Entries[CurrentEntryIndex] > SampleNumPlus1)
576       Операция — --CurrentEntryIndex
579   Записывает в bCurrentIsSyncSample значение CurrentEntryIndex < (uint32)Entries.Num() ? Entries[CurrentEntryIndex] == SampleNumPlus1 : false
581 Возвращает true
```

<a id="sym-452759"></a>

## MP4Boxes::FSTSSBoxIterator::IsSyncSample

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 584 · function

```
bool MP4Boxes::FSTSSBoxIterator::IsSyncSample() const
```

AST · строки 584–587

```
586 Возвращает bCurrentIsSyncSample
```

<a id="sym-452760"></a>

## MP4Boxes::FSTSSBoxIterator::GetNumTotalSamples

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 589 · function

```
uint32 MP4Boxes::FSTSSBoxIterator::GetNumTotalSamples() const
```

AST · строки 589–590

```
590 Возвращает NumTotalSamples
```

<a id="sym-452761"></a>

## MP4Boxes::FSTSSBoxIterator::GetCurrentSampleNum

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 591 · function

```
uint32 MP4Boxes::FSTSSBoxIterator::GetCurrentSampleNum() const
```

AST · строки 591–592

```
592 Возвращает CurrentSampleNum
```

<a id="sym-452762"></a>

## MP4Boxes::FSTSSBoxIterator::IsFirst

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 593 · function

```
bool MP4Boxes::FSTSSBoxIterator::IsFirst() const
```

Результат определяет оператор == для левого операнда CurrentSampleNum и правого операнда 0.

AST · строки 593–594

```
594 Возвращает CurrentSampleNum == 0
```

<a id="sym-452763"></a>

## MP4Boxes::FSTSSBoxIterator::IsLast

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 595 · function

```
bool MP4Boxes::FSTSSBoxIterator::IsLast() const
```

AST · строки 595–596

```
596 Возвращает CurrentSampleNum + 1 >= NumTotalSamples
```

<a id="sym-452764"></a>

## MP4Boxes::FSBGPBoxIterator::SetBox

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 610 · function

```
void MP4Boxes::FSBGPBoxIterator::SetBox(const TSharedPtr<FMP4BoxSBGP,ESPMode::ThreadSafe> & InSbgpBox,uint32 InDefaultSampleGroupDescriptionIndex,uint32 InMaxSamples)
```

AST с фрагментами · строки 610–631

```
612 Записывает в NumTotalSamples значение InMaxSamples
613 Записывает в Current_sample_count значение InMaxSamples
614 Записывает в Current_group_description_index значение 0
615 Записывает в CurrentEntryIndex значение 0
616 Записывает в CurrentSampleNum значение 0
617 Записывает в LocalSampleInGroup значение 0
618 Записывает в SbgpBox значение InSbgpBox
619 Если (SbgpBox.IsValid())
621   Записывает в NumDescribedSamples значение SbgpBox->GetNumTotalSamples()
622   Записывает в DefaultSampleGroupDescriptionIndex значение InDefaultSampleGroupDescriptionIndex
623   Вызывает check(SbgpBox->GetEntries().Num())
624   Если (SbgpBox->GetEntries().Num())
626     Объявляет — const TArray<FMP4BoxSBGP::FEntry>& Entries(SbgpBox->GetEntries());
627     Записывает в Current_sample_count значение Entries[0].sample_count
628     Записывает в Current_group_description_index значение Entries[0].group_description_index
```

<a id="sym-452765"></a>

## MP4Boxes::FSBGPBoxIterator::SetToSampleNumber

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 633 · function

```
void MP4Boxes::FSBGPBoxIterator::SetToSampleNumber(uint32 InSampleNum)
```

AST с фрагментами · строки 633–677

```
635 Записывает в InSampleNum значение InSampleNum < NumTotalSamples ? InSampleNum : NumTotalSamples-1
637 Если (!SbgpBox.IsValid())
639   Записывает в CurrentSampleNum значение InSampleNum
640   Записывает в LocalSampleInGroup значение InSampleNum
641   Завершает вызов без значения
645 Если (InSampleNum < NumDescribedSamples)
647   Объявляет — const TArray<FMP4BoxSBGP::FEntry>& Entries(SbgpBox->GetEntries());
648   Записывает в CurrentEntryIndex значение 0
649   Записывает в Current_sample_count значение Entries[0].sample_count
650   Записывает в Current_group_description_index значение Entries[0].group_description_index
651   Объявляет — uint32 n=0;
652   Цикл с условием — while(1)
654     Обновляет n операцией += с Current_sample_count
655     Если (n > InSampleNum)
657       Записывает в LocalSampleInGroup значение Current_sample_count - (n - InSampleNum)
658       Выходит из ближайшего цикла или switch — break;
660     Иначе
662       Вызывает check(CurrentEntryIndex < (uint32)Entries.Num())
663       Операция — ++CurrentEntryIndex
664       Записывает в Current_sample_count значение Entries[CurrentEntryIndex].sample_count
665       Записывает в Current_group_description_index значение Entries[CurrentEntryIndex].group_description_index
669 Иначе
671   Записывает в Current_sample_count значение NumTotalSamples - NumDescribedSamples
672   Записывает в Current_group_description_index значение DefaultSampleGroupDescriptionIndex
673   Записывает в LocalSampleInGroup значение InSampleNum - NumDescribedSamples
674   Записывает в CurrentEntryIndex значение SbgpBox->GetEntries().Num()
676 Записывает в CurrentSampleNum значение InSampleNum
```

<a id="sym-452766"></a>

## MP4Boxes::FSBGPBoxIterator::Next

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 679 · function

```
bool MP4Boxes::FSBGPBoxIterator::Next()
```

AST с фрагментами · строки 679–711

```
681 Если (IsLast())
683   Возвращает false
686 Операция — ++CurrentSampleNum
687 Операция — ++LocalSampleInGroup
688 Если (!SbgpBox.IsValid() || CurrentSampleNum > NumDescribedSamples)
690   Возвращает true
692 Если (CurrentSampleNum == NumDescribedSamples)
694   Записывает в Current_sample_count значение NumTotalSamples - NumDescribedSamples
695   Записывает в Current_group_description_index значение DefaultSampleGroupDescriptionIndex
696   Записывает в LocalSampleInGroup значение CurrentSampleNum - NumDescribedSamples
697   Записывает в CurrentEntryIndex значение SbgpBox->GetEntries().Num()
698   Возвращает true
701 Если (LocalSampleInGroup == Current_sample_count)
703   Записывает в LocalSampleInGroup значение 0
704   Объявляет — const TArray<FMP4BoxSBGP::FEntry>& Entries(SbgpBox->GetEntries());
705   Вызывает check(CurrentEntryIndex < (uint32)Entries.Num())
706   Операция — ++CurrentEntryIndex
707   Записывает в Current_sample_count значение Entries[CurrentEntryIndex].sample_count
708   Записывает в Current_group_description_index значение Entries[CurrentEntryIndex].group_description_index
710 Возвращает true
```

<a id="sym-452767"></a>

## MP4Boxes::FSBGPBoxIterator::Prev

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 713 · function

```
bool MP4Boxes::FSBGPBoxIterator::Prev()
```

AST с фрагментами · строки 713–745

```
715 Если (IsFirst())
717   Возвращает false
720 Операция — --CurrentSampleNum
721 Если (!SbgpBox.IsValid() || CurrentSampleNum >= NumDescribedSamples)
723   Операция — --LocalSampleInGroup
724   Возвращает true
728 Если (LocalSampleInGroup > 0)
730   Операция — --LocalSampleInGroup
732 Иначе
734   Объявляет — const TArray<FMP4BoxSBGP::FEntry>& Entries(SbgpBox->GetEntries());
736   Если (CurrentEntryIndex)
738     Операция — --CurrentEntryIndex
739     Записывает в Current_sample_count значение Entries[CurrentEntryIndex].sample_count
740     Записывает в Current_group_description_index значение Entries[CurrentEntryIndex].group_description_index
742   Записывает в LocalSampleInGroup значение Current_sample_count - 1
744 Возвращает true
```

<a id="sym-452768"></a>

## MP4Boxes::FSBGPBoxIterator::GetCurrentGroupDescriptionIndex

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 747 · function

```
uint32 MP4Boxes::FSBGPBoxIterator::GetCurrentGroupDescriptionIndex() const
```

AST · строки 747–748

```
748 Возвращает Current_group_description_index
```

<a id="sym-452769"></a>

## MP4Boxes::FSBGPBoxIterator::GetNumSamplesInCurrentGroup

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 749 · function

```
uint32 MP4Boxes::FSBGPBoxIterator::GetNumSamplesInCurrentGroup() const
```

AST · строки 749–750

```
750 Возвращает Current_sample_count
```

<a id="sym-452770"></a>

## MP4Boxes::FSBGPBoxIterator::GetSampleIndexInCurrentGroup

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 751 · function

```
uint32 MP4Boxes::FSBGPBoxIterator::GetSampleIndexInCurrentGroup() const
```

AST · строки 751–752

```
752 Возвращает LocalSampleInGroup
```

<a id="sym-452771"></a>

## MP4Boxes::FSBGPBoxIterator::GetCurrentSampleNum

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 753 · function

```
uint32 MP4Boxes::FSBGPBoxIterator::GetCurrentSampleNum() const
```

AST · строки 753–754

```
754 Возвращает CurrentSampleNum
```

<a id="sym-452772"></a>

## MP4Boxes::FSBGPBoxIterator::IsFirst

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 755 · function

```
bool MP4Boxes::FSBGPBoxIterator::IsFirst() const
```

Результат определяет оператор == для левого операнда CurrentSampleNum и правого операнда 0.

AST · строки 755–756

```
756 Возвращает CurrentSampleNum == 0
```

<a id="sym-452773"></a>

## MP4Boxes::FSBGPBoxIterator::IsLast

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 757 · function

```
bool MP4Boxes::FSBGPBoxIterator::IsLast() const
```

AST · строки 757–758

```
758 Возвращает CurrentSampleNum + 1 >= NumTotalSamples
```

<a id="sym-452774"></a>

## MP4Boxes::FSUBSBoxIterator::SetBox

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 777 · function

```
void MP4Boxes::FSUBSBoxIterator::SetBox(const TSharedPtr<FMP4BoxSUBS,ESPMode::ThreadSafe> & InSubsBox,uint32 InMaxSamples)
```

AST · строки 777–794

```
779 Записывает в NumTotalSamples значение InMaxSamples
780 Записывает в FirstDescribedSampleNum значение 0
781 Записывает в LastDescribedSampleNum значение 0
782 Записывает в CurrentEntryIndex значение 0
783 Записывает в CurrentSampleNum значение 0
784 Записывает в SubsBox значение InSubsBox
785 Если (SubsBox.IsValid())
787   Объявляет — int32 NumEntries = SubsBox->GetEntries().Num();
788   Если (NumEntries)
790     Записывает в FirstDescribedSampleNum значение SubsBox->GetEntries()[0].GetSampleNumber()
791     Записывает в LastDescribedSampleNum значение SubsBox->GetEntries().Last().GetSampleNumber()
```

<a id="sym-452775"></a>

## MP4Boxes::FSUBSBoxIterator::SetToSampleNumber

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 796 · function

```
void MP4Boxes::FSUBSBoxIterator::SetToSampleNumber(uint32 InSampleNum)
```

AST · строки 796–826

```
798 Записывает в InSampleNum значение InSampleNum < NumTotalSamples ? InSampleNum : NumTotalSamples-1
799 Записывает в CurrentSampleNum значение InSampleNum
800 Объявляет — const uint32 snumPlus1 = CurrentSampleNum + 1;
801 Если (!SubsBox.IsValid())
803   Завершает вызов без значения
805 Если (snumPlus1 <= FirstDescribedSampleNum)
807   Записывает в CurrentEntryIndex значение 0
809 Иначе
809   Если (snumPlus1 > LastDescribedSampleNum)
811     Записывает в CurrentEntryIndex значение SubsBox->GetEntries().Num() ? SubsBox->GetEntries().Num() - 1 : 0
813   Иначе
816     Объявляет — const TArray<FMP4BoxSUBS::FEntry>& Entries = SubsBox->GetEntries();
817     Цикл — for(int32 i=0, iMax=Entries.Num(); i<iMax; ++i)
819       Если (Entries[i].GetSampleNumber() >= snumPlus1)
821         Записывает в CurrentEntryIndex значение i
822         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-452776"></a>

## MP4Boxes::FSUBSBoxIterator::Next

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 828 · function

```
bool MP4Boxes::FSUBSBoxIterator::Next()
```

AST · строки 828–860

```
830 Если (IsLast())
832   Возвращает false
834 Операция — ++CurrentSampleNum
835 Если (SubsBox.IsValid())
837   Если (CurrentSampleNum > LastDescribedSampleNum)
839     Записывает в CurrentEntryIndex значение SubsBox->GetEntries().Num() ? SubsBox->GetEntries().Num() - 1 : 0
841   Иначе
843     Вызывает check(CurrentEntryIndex >= 0 && CurrentEntryIndex < SubsBox->GetEntries().Num())
849     Цикл с условием — while(CurrentSampleNum >= SubsBox->GetEntries()[CurrentEntryIndex].GetSampleNumber())
851       Если (++CurrentEntryIndex >= SubsBox->GetEntries().Num())
853         Операция — --CurrentEntryIndex
854         Выходит из ближайшего цикла или switch — break;
859 Возвращает true
```

<a id="sym-452777"></a>

## MP4Boxes::FSUBSBoxIterator::Prev

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 862 · function

```
bool MP4Boxes::FSUBSBoxIterator::Prev()
```

AST · строки 862–889

```
864 Если (IsFirst())
866   Возвращает false
868 Операция — --CurrentSampleNum
869 Если (SubsBox.IsValid())
871   Если (CurrentSampleNum < FirstDescribedSampleNum)
873     Записывает в CurrentEntryIndex значение 0
875   Иначе
875     Если (CurrentEntryIndex >= 0 && CurrentEntryIndex < SubsBox->GetEntries().Num())
878       Цикл с условием — while(1+CurrentSampleNum < SubsBox->GetEntries()[CurrentEntryIndex].GetSampleNumber())
880         Если (--CurrentEntryIndex <= 0)
882           Записывает в CurrentEntryIndex значение 0
883           Выходит из ближайшего цикла или switch — break;
888 Возвращает true
```

<a id="sym-452778"></a>

## MP4Boxes::FSUBSBoxIterator::GetSubsampleBoxFlags

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 891 · function

```
TOptional<uint32> MP4Boxes::FSUBSBoxIterator::GetSubsampleBoxFlags() const
```

AST · строки 891–894

```
893 Возвращает SubsBox.IsValid() ? TOptional<uint32>(SubsBox->GetFlags()) : TOptional<uint32>()
```

<a id="sym-452779"></a>

## MP4Boxes::FSUBSBoxIterator::HaveSubsamplesForCurrent

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 896 · function

```
bool MP4Boxes::FSUBSBoxIterator::HaveSubsamplesForCurrent() const
```

AST · строки 896–903

```
898 Если (!FirstDescribedSampleNum || (CurrentSampleNum+1 < FirstDescribedSampleNum) || (CurrentSampleNum+1 > LastDescribedSampleNum) || CurrentEntryIndex >= SubsBox->GetEntries().Num())
900   Возвращает false
902 Возвращает CurrentSampleNum+1 == SubsBox->GetEntries()[CurrentEntryIndex].GetSampleNumber()
```

<a id="sym-452780"></a>

## MP4Boxes::FSUBSBoxIterator::GetCurrentSubsamples

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 905 · function

```
const FMP4BoxSUBS::FSubsampleList & MP4Boxes::FSUBSBoxIterator::GetCurrentSubsamples() const
```

Границы Ctags · строки 905–908

```
907 Возвращает HaveSubsamplesForCurrent() ? SubsBox->GetEntries()[CurrentEntryIndex].GetEntries() : EmptySubsampleList
```

<a id="sym-452781"></a>

## MP4Boxes::FSUBSBoxIterator::GetCurrentSampleNum

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 910 · function

```
uint32 MP4Boxes::FSUBSBoxIterator::GetCurrentSampleNum() const
```

AST · строки 910–911

```
911 Возвращает CurrentSampleNum
```

<a id="sym-452782"></a>

## MP4Boxes::FSUBSBoxIterator::IsFirst

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 912 · function

```
bool MP4Boxes::FSUBSBoxIterator::IsFirst() const
```

Результат определяет оператор == для левого операнда CurrentSampleNum и правого операнда 0.

AST · строки 912–913

```
913 Возвращает CurrentSampleNum == 0
```

<a id="sym-452783"></a>

## MP4Boxes::FSUBSBoxIterator::IsLast

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 914 · function

```
bool MP4Boxes::FSUBSBoxIterator::IsLast() const
```

AST · строки 914–915

```
915 Возвращает CurrentSampleNum + 1 >= NumTotalSamples
```

<a id="sym-452784"></a>

## MP4Boxes::FSENCBoxIterator::SetBox

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 932 · function

```
void MP4Boxes::FSENCBoxIterator::SetBox(const TSharedPtr<FMP4BoxTENC,ESPMode::ThreadSafe> & InTencBox,const TSharedPtr<FMP4BoxSENC,ESPMode::ThreadSafe> & InSencBox,uint32 InMaxSamples)
```

AST · строки 932–945

```
934 Записывает в NumTotalSamples значение InMaxSamples
935 Записывает в CurrentSampleNum значение 0
936 Записывает в SencBox значение InSencBox
937 Если (SencBox.IsValid())
939   Записывает в NumBoxSamples значение SencBox->GetEntries().Num()
941 Если (InTencBox.IsValid())
943   Записывает в DefaultEntry.IV значение InTencBox->GetDefaultConstantIV()
```

<a id="sym-452785"></a>

## MP4Boxes::FSENCBoxIterator::SetToSampleNumber

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 947 · function

```
void MP4Boxes::FSENCBoxIterator::SetToSampleNumber(uint32 InSampleNum)
```

AST · строки 947–951

```
949 Записывает в InSampleNum значение InSampleNum < NumTotalSamples ? InSampleNum : NumTotalSamples-1
950 Записывает в CurrentSampleNum значение InSampleNum
```

<a id="sym-452786"></a>

## MP4Boxes::FSENCBoxIterator::Next

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 953 · function

```
bool MP4Boxes::FSENCBoxIterator::Next()
```

AST · строки 953–961

```
955 Если (IsLast())
957   Возвращает false
959 Операция — ++CurrentSampleNum
960 Возвращает true
```

<a id="sym-452787"></a>

## MP4Boxes::FSENCBoxIterator::Prev

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 963 · function

```
bool MP4Boxes::FSENCBoxIterator::Prev()
```

AST · строки 963–971

```
965 Если (IsFirst())
967   Возвращает false
969 Операция — --CurrentSampleNum
970 Возвращает true
```

<a id="sym-452788"></a>

## MP4Boxes::FSENCBoxIterator::IsFirst

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 973 · function

```
bool MP4Boxes::FSENCBoxIterator::IsFirst() const
```

Результат определяет оператор == для левого операнда CurrentSampleNum и правого операнда 0.

AST · строки 973–974

```
974 Возвращает CurrentSampleNum == 0
```

<a id="sym-452789"></a>

## MP4Boxes::FSENCBoxIterator::IsLast

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 975 · function

```
bool MP4Boxes::FSENCBoxIterator::IsLast() const
```

AST · строки 975–976

```
976 Возвращает CurrentSampleNum + 1 >= NumTotalSamples
```

<a id="sym-452790"></a>

## MP4Boxes::FSENCBoxIterator::GetCurrentEntry

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4BoxIterators.h, строка 978 · function

```
const FMP4BoxSENC::FEntry & MP4Boxes::FSENCBoxIterator::GetCurrentEntry() const
```

Границы Ctags · строки 978–981

```
980 Возвращает CurrentSampleNum < NumBoxSamples ? SencBox->GetEntries()[CurrentSampleNum] : DefaultEntry
```

<a id="sym-452791"></a>

## MP4Boxes::FMP4BoxFREE::Create

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 26 · function

```
TSharedPtr<FMP4BoxBase,ESPMode::ThreadSafe> MP4Boxes::FMP4BoxFREE::Create(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 26–27

```
27 Возвращает MakeShareable<FMP4BoxFREE>(new FMP4BoxFREE(InParent, InBoxInfo))
```

<a id="sym-452792"></a>

## MP4Boxes::FMP4BoxFREE::~FMP4BoxFREE

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 28 · prototype

```
MP4Boxes::FMP4BoxFREE::~FMP4BoxFREE()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-452793"></a>

## MP4Boxes::FMP4BoxFREE::FMP4BoxFREE

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 30 · function

```
MP4Boxes::FMP4BoxFREE::FMP4BoxFREE(const TWeakPtr<FMP4BoxBase> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 30–32

```
31 Инициализирует — : FMP4BoxBase(InParent, InBoxInfo)
32 Пустое тело функции.
```

<a id="sym-452794"></a>

## MP4Boxes::FMP4BoxFTYP::Create

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 43 · function

```
TSharedPtr<FMP4BoxBase,ESPMode::ThreadSafe> MP4Boxes::FMP4BoxFTYP::Create(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 43–44

```
44 Возвращает MakeShareable<FMP4BoxFTYP>(new FMP4BoxFTYP(InParent, InBoxInfo))
```

<a id="sym-452795"></a>

## MP4Boxes::FMP4BoxFTYP::~FMP4BoxFTYP

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 45 · prototype

```
MP4Boxes::FMP4BoxFTYP::~FMP4BoxFTYP()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-452796"></a>

## MP4Boxes::FMP4BoxFTYP::GetMajorBrand

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 46 · prototype

```
UE_API uint32 MP4Boxes::FMP4BoxFTYP::GetMajorBrand()
```

[Разбор связанной реализации](symbols-0453.md#sym-452413)

<a id="sym-452797"></a>

## MP4Boxes::FMP4BoxFTYP::GetMinorVersion

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 47 · prototype

```
UE_API uint32 MP4Boxes::FMP4BoxFTYP::GetMinorVersion()
```

[Разбор связанной реализации](symbols-0453.md#sym-452414)

<a id="sym-452798"></a>

## MP4Boxes::FMP4BoxFTYP::GetCompatibleBrands

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 48 · prototype

```
UE_API TConstArrayView<uint32> MP4Boxes::FMP4BoxFTYP::GetCompatibleBrands()
```

[Разбор связанной реализации](symbols-0453.md#sym-452415)

<a id="sym-452799"></a>

## MP4Boxes::FMP4BoxFTYP::GetAllBrands

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 49 · prototype

```
UE_API TConstArrayView<uint32> MP4Boxes::FMP4BoxFTYP::GetAllBrands()
```

[Разбор связанной реализации](symbols-0453.md#sym-452416)

<a id="sym-452800"></a>

## MP4Boxes::FMP4BoxFTYP::FMP4BoxFTYP

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 51 · function

```
MP4Boxes::FMP4BoxFTYP::FMP4BoxFTYP(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 51–53

```
52 Инициализирует — : FMP4BoxBase(InParent, InBoxInfo)
53 Пустое тело функции.
```

<a id="sym-452801"></a>

## MP4Boxes::FMP4BoxFTYP::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 54 · prototype

```
void MP4Boxes::FMP4BoxFTYP::ParseIfRequired()
```

[Разбор связанной реализации](symbols-0453.md#sym-452412)

<a id="sym-452802"></a>

## MP4Boxes::FMP4BoxSTYP::Create

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 67 · function

```
TSharedPtr<FMP4BoxBase,ESPMode::ThreadSafe> MP4Boxes::FMP4BoxSTYP::Create(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 67–68

```
68 Возвращает MakeShareable<FMP4BoxSTYP>(new FMP4BoxSTYP(InParent, InBoxInfo))
```

<a id="sym-452803"></a>

## MP4Boxes::FMP4BoxSTYP::~FMP4BoxSTYP

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 69 · prototype

```
MP4Boxes::FMP4BoxSTYP::~FMP4BoxSTYP()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-452804"></a>

## MP4Boxes::FMP4BoxSTYP::FMP4BoxSTYP

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 71 · function

```
MP4Boxes::FMP4BoxSTYP::FMP4BoxSTYP(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 71–73

```
72 Инициализирует — : FMP4BoxFTYP(InParent, InBoxInfo)
73 Пустое тело функции.
```

<a id="sym-452805"></a>

## MP4Boxes::FMP4BoxMOOV::Create

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 84 · function

```
TSharedPtr<FMP4BoxBase,ESPMode::ThreadSafe> MP4Boxes::FMP4BoxMOOV::Create(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 84–85

```
85 Возвращает MakeShareable<FMP4BoxMOOV>(new FMP4BoxMOOV(InParent, InBoxInfo))
```

<a id="sym-452806"></a>

## MP4Boxes::FMP4BoxMOOV::~FMP4BoxMOOV

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 86 · prototype

```
MP4Boxes::FMP4BoxMOOV::~FMP4BoxMOOV()
```

Явное объявление · строки 86–86

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-452807"></a>

## MP4Boxes::FMP4BoxMOOV::IsLeafBox

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 87 · function

```
bool MP4Boxes::FMP4BoxMOOV::IsLeafBox() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 87–87

```
87 Возвращает false
```

<a id="sym-452808"></a>

## MP4Boxes::FMP4BoxMOOV::FMP4BoxMOOV

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 89 · function

```
MP4Boxes::FMP4BoxMOOV::FMP4BoxMOOV(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 89–91

```
90 Инициализирует — : FMP4BoxBase(InParent, InBoxInfo)
91 Пустое тело функции.
```

<a id="sym-452809"></a>

## MP4Boxes::FMP4BoxMVHD::Create

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 102 · function

```
TSharedPtr<FMP4BoxBase,ESPMode::ThreadSafe> MP4Boxes::FMP4BoxMVHD::Create(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 102–103

```
103 Возвращает MakeShareable<FMP4BoxMVHD>(new FMP4BoxMVHD(InParent, InBoxInfo))
```

<a id="sym-452810"></a>

## MP4Boxes::FMP4BoxMVHD::~FMP4BoxMVHD

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 104 · prototype

```
MP4Boxes::FMP4BoxMVHD::~FMP4BoxMVHD()
```

Явное объявление · строки 104–104

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-452811"></a>

## MP4Boxes::FMP4BoxMVHD::GetDuration

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 106 · prototype

```
UE_API MP4Utilities::FFractionalTime MP4Boxes::FMP4BoxMVHD::GetDuration()
```

[Разбор связанной реализации](symbols-0453.md#sym-452418)

<a id="sym-452812"></a>

## MP4Boxes::FMP4BoxMVHD::GetTimescale

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 107 · prototype

```
UE_API uint32 MP4Boxes::FMP4BoxMVHD::GetTimescale()
```

[Разбор связанной реализации](symbols-0453.md#sym-452419)

<a id="sym-452813"></a>

## MP4Boxes::FMP4BoxMVHD::FMP4BoxMVHD

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 109 · function

```
MP4Boxes::FMP4BoxMVHD::FMP4BoxMVHD(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 109–111

```
110 Инициализирует — : FMP4BoxBase(InParent, InBoxInfo)
111 Пустое тело функции.
```

<a id="sym-452814"></a>

## MP4Boxes::FMP4BoxMVHD::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 112 · prototype

```
void MP4Boxes::FMP4BoxMVHD::ParseIfRequired()
```

[Разбор связанной реализации](symbols-0453.md#sym-452417)

<a id="sym-452815"></a>

## MP4Boxes::FMP4BoxTRAK::Create

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 125 · function

```
TSharedPtr<FMP4BoxBase,ESPMode::ThreadSafe> MP4Boxes::FMP4BoxTRAK::Create(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 125–126

```
126 Возвращает MakeShareable<FMP4BoxTRAK>(new FMP4BoxTRAK(InParent, InBoxInfo))
```

<a id="sym-452816"></a>

## MP4Boxes::FMP4BoxTRAK::~FMP4BoxTRAK

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 127 · prototype

```
MP4Boxes::FMP4BoxTRAK::~FMP4BoxTRAK()
```

Явное объявление · строки 127–127

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-452817"></a>

## MP4Boxes::FMP4BoxTRAK::IsLeafBox

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 128 · function

```
bool MP4Boxes::FMP4BoxTRAK::IsLeafBox() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 128–128

```
128 Возвращает false
```

<a id="sym-452818"></a>

## MP4Boxes::FMP4BoxTRAK::FMP4BoxTRAK

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 130 · function

```
MP4Boxes::FMP4BoxTRAK::FMP4BoxTRAK(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 130–132

```
131 Инициализирует — : FMP4BoxBase(InParent, InBoxInfo)
132 Пустое тело функции.
```

<a id="sym-452819"></a>

## MP4Boxes::FMP4BoxTKHD::Create

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 143 · function

```
TSharedPtr<FMP4BoxBase,ESPMode::ThreadSafe> MP4Boxes::FMP4BoxTKHD::Create(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 143–144

```
144 Возвращает MakeShareable<FMP4BoxTKHD>(new FMP4BoxTKHD(InParent, InBoxInfo))
```

<a id="sym-452820"></a>

## MP4Boxes::FMP4BoxTKHD::~FMP4BoxTKHD

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 145 · prototype

```
MP4Boxes::FMP4BoxTKHD::~FMP4BoxTKHD()
```

Явное объявление · строки 145–145

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-452821"></a>

## MP4Boxes::FMP4BoxTKHD::GetFlags

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 147 · prototype

```
UE_API uint32 MP4Boxes::FMP4BoxTKHD::GetFlags()
```

[Разбор связанной реализации](symbols-0453.md#sym-452421)

<a id="sym-452822"></a>

## MP4Boxes::FMP4BoxTKHD::IsEnabled

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 149 · function

```
bool MP4Boxes::FMP4BoxTKHD::IsEnabled()
```

AST · строки 149–150

```
150 Возвращает !!(GetFlags() & 1)
```

<a id="sym-452823"></a>

## MP4Boxes::FMP4BoxTKHD::IsInMovie

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 152 · function

```
bool MP4Boxes::FMP4BoxTKHD::IsInMovie()
```

AST · строки 152–153

```
153 Возвращает !!(GetFlags() & 2)
```

<a id="sym-452824"></a>

## MP4Boxes::FMP4BoxTKHD::IsInPreview

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 155 · function

```
bool MP4Boxes::FMP4BoxTKHD::IsInPreview()
```

AST · строки 155–156

```
156 Возвращает !!(GetFlags() & 4)
```

<a id="sym-452825"></a>

## MP4Boxes::FMP4BoxTKHD::IsTrackSizeAspectRatio

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 158 · function

```
bool MP4Boxes::FMP4BoxTKHD::IsTrackSizeAspectRatio()
```

AST · строки 158–159

```
159 Возвращает !!(GetFlags() & 8)
```

<a id="sym-452826"></a>

## MP4Boxes::FMP4BoxTKHD::GetDuration

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 165 · prototype

```
UE_API int64 MP4Boxes::FMP4BoxTKHD::GetDuration()
```

[Разбор связанной реализации](symbols-0453.md#sym-452422)

Комментарий исходника

```
Returns the duration of this track, measured in the timescale of the `mvhd` box.
This is just the value as stored in the box. You need to apply the timescale yourself.
```

<a id="sym-452827"></a>

## MP4Boxes::FMP4BoxTKHD::GetTrackID

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 167 · prototype

```
UE_API uint32 MP4Boxes::FMP4BoxTKHD::GetTrackID()
```

[Разбор связанной реализации](symbols-0453.md#sym-452423)

<a id="sym-452828"></a>

## MP4Boxes::FMP4BoxTKHD::GetWidth

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 169 · prototype

```
UE_API uint16 MP4Boxes::FMP4BoxTKHD::GetWidth()
```

[Разбор связанной реализации](symbols-0453.md#sym-452424)

<a id="sym-452829"></a>

## MP4Boxes::FMP4BoxTKHD::GetHeight

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 170 · prototype

```
UE_API uint16 MP4Boxes::FMP4BoxTKHD::GetHeight()
```

[Разбор связанной реализации](symbols-0453.md#sym-452425)

<a id="sym-452830"></a>

## MP4Boxes::FMP4BoxTKHD::GetMatrix

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 172 · prototype

```
UE_API TArray<int32> MP4Boxes::FMP4BoxTKHD::GetMatrix()
```

[Разбор связанной реализации](symbols-0453.md#sym-452426)

<a id="sym-452831"></a>

## MP4Boxes::FMP4BoxTKHD::GetWidthRaw

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 173 · prototype

```
UE_API uint32 MP4Boxes::FMP4BoxTKHD::GetWidthRaw()
```

[Разбор связанной реализации](symbols-0453.md#sym-452427)

<a id="sym-452832"></a>

## MP4Boxes::FMP4BoxTKHD::GetHeightRaw

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 174 · prototype

```
UE_API uint32 MP4Boxes::FMP4BoxTKHD::GetHeightRaw()
```

[Разбор связанной реализации](symbols-0453.md#sym-452428)

<a id="sym-452833"></a>

## MP4Boxes::FMP4BoxTKHD::GetVolumeRaw

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 175 · prototype

```
UE_API uint16 MP4Boxes::FMP4BoxTKHD::GetVolumeRaw()
```

[Разбор связанной реализации](symbols-0453.md#sym-452429)

<a id="sym-452834"></a>

## MP4Boxes::FMP4BoxTKHD::FMP4BoxTKHD

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 177 · function

```
MP4Boxes::FMP4BoxTKHD::FMP4BoxTKHD(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 177–179

```
178 Инициализирует — : FMP4BoxBase(InParent, InBoxInfo)
179 Пустое тело функции.
```

<a id="sym-452835"></a>

## MP4Boxes::FMP4BoxTKHD::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 180 · prototype

```
void MP4Boxes::FMP4BoxTKHD::ParseIfRequired()
```

[Разбор связанной реализации](symbols-0453.md#sym-452420)

<a id="sym-452836"></a>

## MP4Boxes::FMP4BoxTREF::Create

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 193 · function

```
TSharedPtr<FMP4BoxBase,ESPMode::ThreadSafe> MP4Boxes::FMP4BoxTREF::Create(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 193–194

```
194 Возвращает MakeShareable<FMP4BoxTREF>(new FMP4BoxTREF(InParent, InBoxInfo))
```

<a id="sym-452837"></a>

## MP4Boxes::FMP4BoxTREF::~FMP4BoxTREF

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 195 · prototype

```
MP4Boxes::FMP4BoxTREF::~FMP4BoxTREF()
```

Явное объявление · строки 195–195

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-452838"></a>

## MP4Boxes::FMP4BoxTREF::IsLeafBox

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 196 · function

```
bool MP4Boxes::FMP4BoxTREF::IsLeafBox() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 196–196

```
196 Возвращает false
```

<a id="sym-452839"></a>

## MP4Boxes::FMP4BoxTREF::IsListOfEntries

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 197 · function

```
bool MP4Boxes::FMP4BoxTREF::IsListOfEntries() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 197–197

```
197 Возвращает true
```

<a id="sym-452840"></a>

## MP4Boxes::FMP4BoxTREF::GetEntries

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 205 · prototype

```
UE_API const TArray<FEntry> & MP4Boxes::FMP4BoxTREF::GetEntries()
```

Реализация для этой записи пока не установлена.

<a id="sym-452841"></a>

## MP4Boxes::FMP4BoxTREF::GetEntriesOfType

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 206 · prototype

```
UE_API TArray<FEntry> MP4Boxes::FMP4BoxTREF::GetEntriesOfType(uint32 InType)
```

Реализация для этой записи пока не установлена.

<a id="sym-452842"></a>

## MP4Boxes::FMP4BoxTREF::FMP4BoxTREF

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 208 · function

```
MP4Boxes::FMP4BoxTREF::FMP4BoxTREF(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 208–210

```
209 Инициализирует — : FMP4BoxBase(InParent, InBoxInfo)
210 Пустое тело функции.
```

<a id="sym-452843"></a>

## MP4Boxes::FMP4BoxTREF::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 211 · prototype

```
void MP4Boxes::FMP4BoxTREF::ParseIfRequired()
```

[Разбор связанной реализации](symbols-0453.md#sym-452430)

<a id="sym-452844"></a>

## MP4Boxes::FMP4BoxEDTS::Create

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 224 · function

```
TSharedPtr<FMP4BoxBase,ESPMode::ThreadSafe> MP4Boxes::FMP4BoxEDTS::Create(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 224–225

```
225 Возвращает MakeShareable<FMP4BoxEDTS>(new FMP4BoxEDTS(InParent, InBoxInfo))
```

<a id="sym-452845"></a>

## MP4Boxes::FMP4BoxEDTS::~FMP4BoxEDTS

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 226 · prototype

```
MP4Boxes::FMP4BoxEDTS::~FMP4BoxEDTS()
```

Явное объявление · строки 226–226

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-452846"></a>

## MP4Boxes::FMP4BoxEDTS::IsLeafBox

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 227 · function

```
bool MP4Boxes::FMP4BoxEDTS::IsLeafBox() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 227–227

```
227 Возвращает false
```

<a id="sym-452847"></a>

## MP4Boxes::FMP4BoxEDTS::FMP4BoxEDTS

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 229 · function

```
MP4Boxes::FMP4BoxEDTS::FMP4BoxEDTS(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 229–231

```
230 Инициализирует — : FMP4BoxBase(InParent, InBoxInfo)
231 Пустое тело функции.
```

<a id="sym-452848"></a>

## MP4Boxes::FMP4BoxELST::Create

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 242 · function

```
TSharedPtr<FMP4BoxBase,ESPMode::ThreadSafe> MP4Boxes::FMP4BoxELST::Create(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 242–243

```
243 Возвращает MakeShareable<FMP4BoxELST>(new FMP4BoxELST(InParent, InBoxInfo))
```

<a id="sym-452849"></a>

## MP4Boxes::FMP4BoxELST::~FMP4BoxELST

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 244 · prototype

```
MP4Boxes::FMP4BoxELST::~FMP4BoxELST()
```

Явное объявление · строки 244–244

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-452850"></a>

## MP4Boxes::FMP4BoxELST::GetEntries

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 256 · prototype

```
UE_API const TArray<FEntry> & MP4Boxes::FMP4BoxELST::GetEntries()
```

Реализация для этой записи пока не установлена.

<a id="sym-452851"></a>

## MP4Boxes::FMP4BoxELST::RepeatEdits

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 257 · prototype

```
UE_API bool MP4Boxes::FMP4BoxELST::RepeatEdits()
```

[Разбор связанной реализации](symbols-0453.md#sym-452435)

<a id="sym-452852"></a>

## MP4Boxes::FMP4BoxELST::FMP4BoxELST

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 260 · function

```
MP4Boxes::FMP4BoxELST::FMP4BoxELST(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 260–262

```
261 Инициализирует — : FMP4BoxBase(InParent, InBoxInfo)
262 Пустое тело функции.
```

<a id="sym-452853"></a>

## MP4Boxes::FMP4BoxELST::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 263 · prototype

```
void MP4Boxes::FMP4BoxELST::ParseIfRequired()
```

[Разбор связанной реализации](symbols-0453.md#sym-452433)

<a id="sym-452854"></a>

## MP4Boxes::FMP4BoxMDIA::Create

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 276 · function

```
TSharedPtr<FMP4BoxBase,ESPMode::ThreadSafe> MP4Boxes::FMP4BoxMDIA::Create(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 276–277

```
277 Возвращает MakeShareable<FMP4BoxMDIA>(new FMP4BoxMDIA(InParent, InBoxInfo))
```

<a id="sym-452855"></a>

## MP4Boxes::FMP4BoxMDIA::~FMP4BoxMDIA

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 278 · prototype

```
MP4Boxes::FMP4BoxMDIA::~FMP4BoxMDIA()
```

Явное объявление · строки 278–278

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-452856"></a>

## MP4Boxes::FMP4BoxMDIA::IsLeafBox

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 279 · function

```
bool MP4Boxes::FMP4BoxMDIA::IsLeafBox() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 279–279

```
279 Возвращает false
```

<a id="sym-452857"></a>

## MP4Boxes::FMP4BoxMDIA::FMP4BoxMDIA

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 281 · function

```
MP4Boxes::FMP4BoxMDIA::FMP4BoxMDIA(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 281–283

```
282 Инициализирует — : FMP4BoxBase(InParent, InBoxInfo)
283 Пустое тело функции.
```

<a id="sym-452858"></a>

## MP4Boxes::FMP4BoxMDHD::Create

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 294 · function

```
TSharedPtr<FMP4BoxBase,ESPMode::ThreadSafe> MP4Boxes::FMP4BoxMDHD::Create(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 294–295

```
295 Возвращает MakeShareable<FMP4BoxMDHD>(new FMP4BoxMDHD(InParent, InBoxInfo))
```

<a id="sym-452859"></a>

## MP4Boxes::FMP4BoxMDHD::~FMP4BoxMDHD

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 296 · prototype

```
MP4Boxes::FMP4BoxMDHD::~FMP4BoxMDHD()
```

Явное объявление · строки 296–296

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-452860"></a>

## MP4Boxes::FMP4BoxMDHD::GetDuration

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 298 · prototype

```
UE_API MP4Utilities::FFractionalTime MP4Boxes::FMP4BoxMDHD::GetDuration()
```

[Разбор связанной реализации](symbols-0453.md#sym-452437)

<a id="sym-452861"></a>

## MP4Boxes::FMP4BoxMDHD::GetTimescale

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 299 · prototype

```
UE_API uint32 MP4Boxes::FMP4BoxMDHD::GetTimescale()
```

[Разбор связанной реализации](symbols-0453.md#sym-452438)

<a id="sym-452862"></a>

## MP4Boxes::FMP4BoxMDHD::GetLanguageCode639_2T

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 300 · prototype

```
UE_API FString MP4Boxes::FMP4BoxMDHD::GetLanguageCode639_2T()
```

[Разбор связанной реализации](symbols-0453.md#sym-452439)

<a id="sym-452863"></a>

## MP4Boxes::FMP4BoxMDHD::FMP4BoxMDHD

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 303 · function

```
MP4Boxes::FMP4BoxMDHD::FMP4BoxMDHD(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 303–305

```
304 Инициализирует — : FMP4BoxBase(InParent, InBoxInfo)
305 Пустое тело функции.
```

<a id="sym-452864"></a>

## MP4Boxes::FMP4BoxMDHD::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 306 · prototype

```
void MP4Boxes::FMP4BoxMDHD::ParseIfRequired()
```

[Разбор связанной реализации](symbols-0453.md#sym-452436)

<a id="sym-452865"></a>

## MP4Boxes::FMP4BoxHDLR::Create

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 319 · function

```
TSharedPtr<FMP4BoxBase,ESPMode::ThreadSafe> MP4Boxes::FMP4BoxHDLR::Create(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 319–320

```
320 Возвращает MakeShareable<FMP4BoxHDLR>(new FMP4BoxHDLR(InParent, InBoxInfo))
```

<a id="sym-452866"></a>

## MP4Boxes::FMP4BoxHDLR::~FMP4BoxHDLR

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 321 · prototype

```
MP4Boxes::FMP4BoxHDLR::~FMP4BoxHDLR()
```

Явное объявление · строки 321–321

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-452867"></a>

## MP4Boxes::FMP4BoxHDLR::GetHandlerType

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 323 · prototype

```
UE_API uint32 MP4Boxes::FMP4BoxHDLR::GetHandlerType()
```

[Разбор связанной реализации](symbols-0453.md#sym-452441)

<a id="sym-452868"></a>

## MP4Boxes::FMP4BoxHDLR::GetHandlerName

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 324 · prototype

```
UE_API FString MP4Boxes::FMP4BoxHDLR::GetHandlerName()
```

[Разбор связанной реализации](symbols-0453.md#sym-452442)

<a id="sym-452869"></a>

## MP4Boxes::FMP4BoxHDLR::GetReservedValue

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 325 · prototype

```
UE_API uint32 MP4Boxes::FMP4BoxHDLR::GetReservedValue(int32 InIndex0to2)
```

[Разбор связанной реализации](symbols-0453.md#sym-452443)

<a id="sym-452870"></a>

## MP4Boxes::FMP4BoxHDLR::FMP4BoxHDLR

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 327 · function

```
MP4Boxes::FMP4BoxHDLR::FMP4BoxHDLR(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 327–329

```
328 Инициализирует — : FMP4BoxBase(InParent, InBoxInfo)
329 Пустое тело функции.
```

<a id="sym-452871"></a>

## MP4Boxes::FMP4BoxHDLR::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 330 · prototype

```
void MP4Boxes::FMP4BoxHDLR::ParseIfRequired()
```

[Разбор связанной реализации](symbols-0453.md#sym-452440)

<a id="sym-452872"></a>

## MP4Boxes::FMP4BoxMINF::Create

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 343 · function

```
TSharedPtr<FMP4BoxBase,ESPMode::ThreadSafe> MP4Boxes::FMP4BoxMINF::Create(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 343–344

```
344 Возвращает MakeShareable<FMP4BoxMINF>(new FMP4BoxMINF(InParent, InBoxInfo))
```

<a id="sym-452873"></a>

## MP4Boxes::FMP4BoxMINF::~FMP4BoxMINF

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 345 · prototype

```
MP4Boxes::FMP4BoxMINF::~FMP4BoxMINF()
```

Явное объявление · строки 345–345

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-452874"></a>

## MP4Boxes::FMP4BoxMINF::IsLeafBox

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 346 · function

```
bool MP4Boxes::FMP4BoxMINF::IsLeafBox() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 346–346

```
346 Возвращает false
```

<a id="sym-452875"></a>

## MP4Boxes::FMP4BoxMINF::FMP4BoxMINF

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 348 · function

```
MP4Boxes::FMP4BoxMINF::FMP4BoxMINF(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 348–350

```
349 Инициализирует — : FMP4BoxBase(InParent, InBoxInfo)
350 Пустое тело функции.
```

<a id="sym-452876"></a>

## MP4Boxes::FMP4BoxELNG::Create

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 361 · function

```
TSharedPtr<FMP4BoxBase,ESPMode::ThreadSafe> MP4Boxes::FMP4BoxELNG::Create(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 361–362

```
362 Возвращает MakeShareable<FMP4BoxELNG>(new FMP4BoxELNG(InParent, InBoxInfo))
```

<a id="sym-452877"></a>

## MP4Boxes::FMP4BoxELNG::~FMP4BoxELNG

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 363 · prototype

```
MP4Boxes::FMP4BoxELNG::~FMP4BoxELNG()
```

Явное объявление · строки 363–363

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-452878"></a>

## MP4Boxes::FMP4BoxELNG::GetLanguageTag

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 365 · prototype

```
UE_API FString MP4Boxes::FMP4BoxELNG::GetLanguageTag()
```

[Разбор связанной реализации](symbols-0453.md#sym-452445)

<a id="sym-452879"></a>

## MP4Boxes::FMP4BoxELNG::FMP4BoxELNG

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 367 · function

```
MP4Boxes::FMP4BoxELNG::FMP4BoxELNG(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 367–369

```
368 Инициализирует — : FMP4BoxBase(InParent, InBoxInfo)
369 Пустое тело функции.
```

<a id="sym-452880"></a>

## MP4Boxes::FMP4BoxELNG::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 370 · prototype

```
void MP4Boxes::FMP4BoxELNG::ParseIfRequired()
```

[Разбор связанной реализации](symbols-0453.md#sym-452444)

<a id="sym-452881"></a>

## MP4Boxes::FMP4BoxDINF::Create

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 383 · function

```
TSharedPtr<FMP4BoxBase,ESPMode::ThreadSafe> MP4Boxes::FMP4BoxDINF::Create(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 383–384

```
384 Возвращает MakeShareable<FMP4BoxDINF>(new FMP4BoxDINF(InParent, InBoxInfo))
```

<a id="sym-452882"></a>

## MP4Boxes::FMP4BoxDINF::~FMP4BoxDINF

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 385 · prototype

```
MP4Boxes::FMP4BoxDINF::~FMP4BoxDINF()
```

Явное объявление · строки 385–385

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-452883"></a>

## MP4Boxes::FMP4BoxDINF::IsLeafBox

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 386 · function

```
bool MP4Boxes::FMP4BoxDINF::IsLeafBox() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 386–386

```
386 Возвращает false
```

<a id="sym-452884"></a>

## MP4Boxes::FMP4BoxDINF::FMP4BoxDINF

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 388 · function

```
MP4Boxes::FMP4BoxDINF::FMP4BoxDINF(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 388–390

```
389 Инициализирует — : FMP4BoxBase(InParent, InBoxInfo)
390 Пустое тело функции.
```

<a id="sym-452885"></a>

## MP4Boxes::FMP4BoxDREF::Create

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 401 · function

```
TSharedPtr<FMP4BoxBase,ESPMode::ThreadSafe> MP4Boxes::FMP4BoxDREF::Create(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 401–402

```
402 Возвращает MakeShareable<FMP4BoxDREF>(new FMP4BoxDREF(InParent, InBoxInfo))
```

<a id="sym-452886"></a>

## MP4Boxes::FMP4BoxDREF::~FMP4BoxDREF

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 403 · prototype

```
MP4Boxes::FMP4BoxDREF::~FMP4BoxDREF()
```

Явное объявление · строки 403–403

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-452887"></a>

## MP4Boxes::FMP4BoxDREF::IsLeafBox

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 404 · function

```
bool MP4Boxes::FMP4BoxDREF::IsLeafBox() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 404–404

```
404 Возвращает false
```

<a id="sym-452888"></a>

## MP4Boxes::FMP4BoxDREF::IsListOfEntries

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 405 · function

```
bool MP4Boxes::FMP4BoxDREF::IsListOfEntries() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 405–405

```
405 Возвращает true
```

<a id="sym-452889"></a>

## MP4Boxes::FMP4BoxDREF::FMP4BoxDREF

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 407 · function

```
MP4Boxes::FMP4BoxDREF::FMP4BoxDREF(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 407–409

```
408 Инициализирует — : FMP4BoxBase(InParent, InBoxInfo)
409 Пустое тело функции.
```

<a id="sym-452890"></a>

## MP4Boxes::FMP4BoxSTBL::Create

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 420 · function

```
TSharedPtr<FMP4BoxBase,ESPMode::ThreadSafe> MP4Boxes::FMP4BoxSTBL::Create(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 420–421

```
421 Возвращает MakeShareable<FMP4BoxSTBL>(new FMP4BoxSTBL(InParent, InBoxInfo))
```

<a id="sym-452891"></a>

## MP4Boxes::FMP4BoxSTBL::~FMP4BoxSTBL

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 422 · prototype

```
MP4Boxes::FMP4BoxSTBL::~FMP4BoxSTBL()
```

Явное объявление · строки 422–422

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-452892"></a>

## MP4Boxes::FMP4BoxSTBL::IsLeafBox

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 423 · function

```
bool MP4Boxes::FMP4BoxSTBL::IsLeafBox() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 423–423

```
423 Возвращает false
```

<a id="sym-452893"></a>

## MP4Boxes::FMP4BoxSTBL::FMP4BoxSTBL

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 425 · function

```
MP4Boxes::FMP4BoxSTBL::FMP4BoxSTBL(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 425–427

```
426 Инициализирует — : FMP4BoxBase(InParent, InBoxInfo)
427 Пустое тело функции.
```

<a id="sym-452894"></a>

## MP4Boxes::FMP4BoxSampleEntry::~FMP4BoxSampleEntry

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 438 · prototype

```
MP4Boxes::FMP4BoxSampleEntry::~FMP4BoxSampleEntry()
```

Явное объявление · строки 438–438

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-452895"></a>

## MP4Boxes::FMP4BoxSampleEntry::IsSampleDescription

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 439 · function

```
bool MP4Boxes::FMP4BoxSampleEntry::IsSampleDescription() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 439–440

```
440 Возвращает true
```

<a id="sym-452896"></a>

## MP4Boxes::FMP4BoxSampleEntry::GetSampleType

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 452 · function

```
ESampleType MP4Boxes::FMP4BoxSampleEntry::GetSampleType()
```

AST · строки 452–453

```
453 Возвращает ESampleType::Unsupported
```

<a id="sym-452897"></a>

## MP4Boxes::FMP4BoxSampleEntry::GetDataReferenceIndex

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 454 · prototype

```
uint16 MP4Boxes::FMP4BoxSampleEntry::GetDataReferenceIndex()
```

Явное объявление · строки 454–454

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-452898"></a>

## MP4Boxes::FMP4BoxSampleEntry::FMP4BoxSampleEntry

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 457 · function

```
MP4Boxes::FMP4BoxSampleEntry::FMP4BoxSampleEntry(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 457–459

```
458 Инициализирует — : FMP4BoxBase(InParent, InBoxInfo)
459 Пустое тело функции.
```

<a id="sym-452899"></a>

## MP4Boxes::FMP4BoxBTRT::Create

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 470 · function

```
TSharedPtr<FMP4BoxBase,ESPMode::ThreadSafe> MP4Boxes::FMP4BoxBTRT::Create(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 470–471

```
471 Возвращает MakeShareable<FMP4BoxBTRT>(new FMP4BoxBTRT(InParent, InBoxInfo))
```

<a id="sym-452900"></a>

## MP4Boxes::FMP4BoxBTRT::~FMP4BoxBTRT

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 472 · prototype

```
MP4Boxes::FMP4BoxBTRT::~FMP4BoxBTRT()
```

Явное объявление · строки 472–472

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-452901"></a>

## MP4Boxes::FMP4BoxBTRT::GetBufferSizeDB

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 473 · prototype

```
UE_API uint32 MP4Boxes::FMP4BoxBTRT::GetBufferSizeDB()
```

[Разбор связанной реализации](symbols-0453.md#sym-452512)

<a id="sym-452902"></a>

## MP4Boxes::FMP4BoxBTRT::GetMaxBitrate

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 474 · prototype

```
UE_API uint32 MP4Boxes::FMP4BoxBTRT::GetMaxBitrate()
```

[Разбор связанной реализации](symbols-0453.md#sym-452513)

<a id="sym-452903"></a>

## MP4Boxes::FMP4BoxBTRT::GetAverageBitrate

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 475 · prototype

```
UE_API uint32 MP4Boxes::FMP4BoxBTRT::GetAverageBitrate()
```

[Разбор связанной реализации](symbols-0453.md#sym-452514)

<a id="sym-452904"></a>

## MP4Boxes::FMP4BoxBTRT::FMP4BoxBTRT

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 477 · function

```
MP4Boxes::FMP4BoxBTRT::FMP4BoxBTRT(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 477–479

```
478 Инициализирует — : FMP4BoxBase(InParent, InBoxInfo)
479 Пустое тело функции.
```

<a id="sym-452905"></a>

## MP4Boxes::FMP4BoxBTRT::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 480 · prototype

```
void MP4Boxes::FMP4BoxBTRT::ParseIfRequired()
```

[Разбор связанной реализации](symbols-0453.md#sym-452511)

<a id="sym-452906"></a>

## MP4Boxes::FMP4BoxSRAT::Create

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 493 · function

```
TSharedPtr<FMP4BoxBase,ESPMode::ThreadSafe> MP4Boxes::FMP4BoxSRAT::Create(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 493–494

```
494 Возвращает MakeShareable<FMP4BoxSRAT>(new FMP4BoxSRAT(InParent, InBoxInfo))
```

<a id="sym-452907"></a>

## MP4Boxes::FMP4BoxSRAT::~FMP4BoxSRAT

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 495 · prototype

```
MP4Boxes::FMP4BoxSRAT::~FMP4BoxSRAT()
```

Явное объявление · строки 495–495

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-452908"></a>

## MP4Boxes::FMP4BoxSRAT::GetSampleRate

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 496 · prototype

```
UE_API uint32 MP4Boxes::FMP4BoxSRAT::GetSampleRate()
```

[Разбор связанной реализации](symbols-0453.md#sym-452516)

<a id="sym-452909"></a>

## MP4Boxes::FMP4BoxSRAT::FMP4BoxSRAT

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 498 · function

```
MP4Boxes::FMP4BoxSRAT::FMP4BoxSRAT(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 498–500

```
499 Инициализирует — : FMP4BoxBase(InParent, InBoxInfo)
500 Пустое тело функции.
```

<a id="sym-452910"></a>

## MP4Boxes::FMP4BoxSRAT::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 501 · prototype

```
void MP4Boxes::FMP4BoxSRAT::ParseIfRequired()
```

[Разбор связанной реализации](symbols-0453.md#sym-452515)

<a id="sym-452911"></a>

## MP4Boxes::FMP4BoxVisualSampleEntry::Create

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 514 · function

```
TSharedPtr<FMP4BoxBase,ESPMode::ThreadSafe> MP4Boxes::FMP4BoxVisualSampleEntry::Create(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 514–515

```
515 Возвращает MakeShareable<FMP4BoxVisualSampleEntry>(new FMP4BoxVisualSampleEntry(InParent, InBoxInfo))
```

<a id="sym-452912"></a>

## MP4Boxes::FMP4BoxVisualSampleEntry::~FMP4BoxVisualSampleEntry

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 516 · prototype

```
MP4Boxes::FMP4BoxVisualSampleEntry::~FMP4BoxVisualSampleEntry()
```

Явное объявление · строки 516–516

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-452913"></a>

## MP4Boxes::FMP4BoxVisualSampleEntry::GetSampleType

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 517 · function

```
ESampleType MP4Boxes::FMP4BoxVisualSampleEntry::GetSampleType()
```

AST · строки 517–518

```
518 Возвращает ESampleType::Video
```

<a id="sym-452914"></a>

## MP4Boxes::FMP4BoxVisualSampleEntry::GetDataReferenceIndex

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 519 · prototype

```
uint16 MP4Boxes::FMP4BoxVisualSampleEntry::GetDataReferenceIndex()
```

[Разбор связанной реализации](symbols-0453.md#sym-452454)

<a id="sym-452915"></a>

## MP4Boxes::FMP4BoxVisualSampleEntry::GetWidth

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 520 · prototype

```
UE_API uint16 MP4Boxes::FMP4BoxVisualSampleEntry::GetWidth()
```

[Разбор связанной реализации](symbols-0453.md#sym-452455)

<a id="sym-452916"></a>

## MP4Boxes::FMP4BoxVisualSampleEntry::GetHeight

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 521 · prototype

```
UE_API uint16 MP4Boxes::FMP4BoxVisualSampleEntry::GetHeight()
```

[Разбор связанной реализации](symbols-0453.md#sym-452456)

<a id="sym-452917"></a>

## MP4Boxes::FMP4BoxVisualSampleEntry::GetFrameCount

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 522 · prototype

```
UE_API uint16 MP4Boxes::FMP4BoxVisualSampleEntry::GetFrameCount()
```

[Разбор связанной реализации](symbols-0453.md#sym-452457)

<a id="sym-452918"></a>

## MP4Boxes::FMP4BoxVisualSampleEntry::GetDepth

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 523 · prototype

```
UE_API uint16 MP4Boxes::FMP4BoxVisualSampleEntry::GetDepth()
```

[Разбор связанной реализации](symbols-0453.md#sym-452458)

<a id="sym-452919"></a>

## MP4Boxes::FMP4BoxVisualSampleEntry::GetCompressorName

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 524 · prototype

```
UE_API FString MP4Boxes::FMP4BoxVisualSampleEntry::GetCompressorName()
```

[Разбор связанной реализации](symbols-0453.md#sym-452459)

<a id="sym-452920"></a>

## MP4Boxes::FMP4BoxVisualSampleEntry::FMP4BoxVisualSampleEntry

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 526 · function

```
MP4Boxes::FMP4BoxVisualSampleEntry::FMP4BoxVisualSampleEntry(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 526–528

```
527 Инициализирует — : FMP4BoxSampleEntry(InParent, InBoxInfo)
528 Пустое тело функции.
```

<a id="sym-452921"></a>

## MP4Boxes::FMP4BoxVisualSampleEntry::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 529 · prototype

```
void MP4Boxes::FMP4BoxVisualSampleEntry::ParseIfRequired()
```

[Разбор связанной реализации](symbols-0453.md#sym-452453)

<a id="sym-452922"></a>

## MP4Boxes::FMP4BoxAudioSampleEntry::Create

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 542 · function

```
TSharedPtr<FMP4BoxBase,ESPMode::ThreadSafe> MP4Boxes::FMP4BoxAudioSampleEntry::Create(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 542–543

```
543 Возвращает MakeShareable<FMP4BoxAudioSampleEntry>(new FMP4BoxAudioSampleEntry(InParent, InBoxInfo))
```

<a id="sym-452923"></a>

## MP4Boxes::FMP4BoxAudioSampleEntry::~FMP4BoxAudioSampleEntry

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 544 · prototype

```
MP4Boxes::FMP4BoxAudioSampleEntry::~FMP4BoxAudioSampleEntry()
```

Явное объявление · строки 544–544

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-452924"></a>

## MP4Boxes::FMP4BoxAudioSampleEntry::GetSampleType

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 545 · function

```
ESampleType MP4Boxes::FMP4BoxAudioSampleEntry::GetSampleType()
```

AST · строки 545–546

```
546 Возвращает ESampleType::Audio
```

<a id="sym-452925"></a>

## MP4Boxes::FMP4BoxAudioSampleEntry::GetDataReferenceIndex

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 547 · prototype

```
uint16 MP4Boxes::FMP4BoxAudioSampleEntry::GetDataReferenceIndex()
```

[Разбор связанной реализации](symbols-0453.md#sym-452461)

<a id="sym-452926"></a>

## MP4Boxes::FMP4BoxAudioSampleEntry::GetSampleRate

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 548 · prototype

```
UE_API uint32 MP4Boxes::FMP4BoxAudioSampleEntry::GetSampleRate()
```

[Разбор связанной реализации](symbols-0453.md#sym-452462)

<a id="sym-452927"></a>

## MP4Boxes::FMP4BoxAudioSampleEntry::GetChannelCount

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 549 · prototype

```
UE_API int32 MP4Boxes::FMP4BoxAudioSampleEntry::GetChannelCount()
```

[Разбор связанной реализации](symbols-0453.md#sym-452463)

<a id="sym-452928"></a>

## MP4Boxes::FMP4BoxAudioSampleEntry::GetSampleSize

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 550 · prototype

```
UE_API int32 MP4Boxes::FMP4BoxAudioSampleEntry::GetSampleSize()
```

[Разбор связанной реализации](symbols-0453.md#sym-452464)

<a id="sym-452929"></a>

## MP4Boxes::FMP4BoxAudioSampleEntry::HaveFormatSpecificFlags

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 551 · prototype

```
UE_API bool MP4Boxes::FMP4BoxAudioSampleEntry::HaveFormatSpecificFlags()
```

[Разбор связанной реализации](symbols-0453.md#sym-452465)

<a id="sym-452930"></a>

## MP4Boxes::FMP4BoxAudioSampleEntry::GetFormatSpecificFlags

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 552 · prototype

```
UE_API int32 MP4Boxes::FMP4BoxAudioSampleEntry::GetFormatSpecificFlags()
```

[Разбор связанной реализации](symbols-0453.md#sym-452466)

<a id="sym-452931"></a>

## MP4Boxes::FMP4BoxAudioSampleEntry::GetConstBytesPerAudioPacket

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 553 · prototype

```
UE_API uint32 MP4Boxes::FMP4BoxAudioSampleEntry::GetConstBytesPerAudioPacket()
```

[Разбор связанной реализации](symbols-0453.md#sym-452467)

<a id="sym-452932"></a>

## MP4Boxes::FMP4BoxAudioSampleEntry::GetConstLPCMFramesPerAudioPacket

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 554 · prototype

```
UE_API uint32 MP4Boxes::FMP4BoxAudioSampleEntry::GetConstLPCMFramesPerAudioPacket()
```

[Разбор связанной реализации](symbols-0453.md#sym-452468)

<a id="sym-452933"></a>

## MP4Boxes::FMP4BoxAudioSampleEntry::FMP4BoxAudioSampleEntry

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 556 · function

```
MP4Boxes::FMP4BoxAudioSampleEntry::FMP4BoxAudioSampleEntry(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 556–558

```
557 Инициализирует — : FMP4BoxSampleEntry(InParent, InBoxInfo)
558 Пустое тело функции.
```

<a id="sym-452934"></a>

## MP4Boxes::FMP4BoxAudioSampleEntry::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 559 · prototype

```
void MP4Boxes::FMP4BoxAudioSampleEntry::ParseIfRequired()
```

[Разбор связанной реализации](symbols-0453.md#sym-452460)

<a id="sym-452935"></a>

## MP4Boxes::FMP4BoxXMLSubtitleSampleEntry::Create

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 572 · function

```
TSharedPtr<FMP4BoxBase,ESPMode::ThreadSafe> MP4Boxes::FMP4BoxXMLSubtitleSampleEntry::Create(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 572–573

```
573 Возвращает MakeShareable<FMP4BoxXMLSubtitleSampleEntry>(new FMP4BoxXMLSubtitleSampleEntry(InParent, InBoxInfo))
```

<a id="sym-452936"></a>

## MP4Boxes::FMP4BoxXMLSubtitleSampleEntry::~FMP4BoxXMLSubtitleSampleEntry

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 574 · prototype

```
MP4Boxes::FMP4BoxXMLSubtitleSampleEntry::~FMP4BoxXMLSubtitleSampleEntry()
```

Явное объявление · строки 574–574

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-452937"></a>

## MP4Boxes::FMP4BoxXMLSubtitleSampleEntry::GetSampleType

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 575 · prototype

```
ESampleType MP4Boxes::FMP4BoxXMLSubtitleSampleEntry::GetSampleType()
```

[Разбор связанной реализации](symbols-0453.md#sym-452470)

<a id="sym-452938"></a>

## MP4Boxes::FMP4BoxXMLSubtitleSampleEntry::GetDataReferenceIndex

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 576 · prototype

```
uint16 MP4Boxes::FMP4BoxXMLSubtitleSampleEntry::GetDataReferenceIndex()
```

[Разбор связанной реализации](symbols-0453.md#sym-452471)

<a id="sym-452939"></a>

## MP4Boxes::FMP4BoxXMLSubtitleSampleEntry::FMP4BoxXMLSubtitleSampleEntry

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 578 · function

```
MP4Boxes::FMP4BoxXMLSubtitleSampleEntry::FMP4BoxXMLSubtitleSampleEntry(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 578–580

```
579 Инициализирует — : FMP4BoxSampleEntry(InParent, InBoxInfo)
580 Пустое тело функции.
```

<a id="sym-452940"></a>

## MP4Boxes::FMP4BoxXMLSubtitleSampleEntry::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 581 · prototype

```
void MP4Boxes::FMP4BoxXMLSubtitleSampleEntry::ParseIfRequired()
```

[Разбор связанной реализации](symbols-0453.md#sym-452469)

<a id="sym-452941"></a>

## MP4Boxes::FMP4BoxWVTTSampleEntry::Create

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 594 · function

```
TSharedPtr<FMP4BoxBase,ESPMode::ThreadSafe> MP4Boxes::FMP4BoxWVTTSampleEntry::Create(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 594–595

```
595 Возвращает MakeShareable<FMP4BoxWVTTSampleEntry>(new FMP4BoxWVTTSampleEntry(InParent, InBoxInfo))
```

<a id="sym-452942"></a>

## MP4Boxes::FMP4BoxWVTTSampleEntry::~FMP4BoxWVTTSampleEntry

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 596 · prototype

```
MP4Boxes::FMP4BoxWVTTSampleEntry::~FMP4BoxWVTTSampleEntry()
```

Явное объявление · строки 596–596

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-452943"></a>

## MP4Boxes::FMP4BoxWVTTSampleEntry::GetSampleType

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 597 · prototype

```
ESampleType MP4Boxes::FMP4BoxWVTTSampleEntry::GetSampleType()
```

[Разбор связанной реализации](symbols-0453.md#sym-452473)

<a id="sym-452944"></a>

## MP4Boxes::FMP4BoxWVTTSampleEntry::GetDataReferenceIndex

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 598 · prototype

```
uint16 MP4Boxes::FMP4BoxWVTTSampleEntry::GetDataReferenceIndex()
```

[Разбор связанной реализации](symbols-0453.md#sym-452474)

<a id="sym-452945"></a>

## MP4Boxes::FMP4BoxWVTTSampleEntry::FMP4BoxWVTTSampleEntry

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 600 · function

```
MP4Boxes::FMP4BoxWVTTSampleEntry::FMP4BoxWVTTSampleEntry(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 600–602

```
601 Инициализирует — : FMP4BoxSampleEntry(InParent, InBoxInfo)
602 Пустое тело функции.
```

<a id="sym-452946"></a>

## MP4Boxes::FMP4BoxWVTTSampleEntry::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 603 · prototype

```
void MP4Boxes::FMP4BoxWVTTSampleEntry::ParseIfRequired()
```

[Разбор связанной реализации](symbols-0453.md#sym-452472)

<a id="sym-452947"></a>

## MP4Boxes::FMP4BoxQTFFTimecodeSampleEntry::Create

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 616 · function

```
TSharedPtr<FMP4BoxBase,ESPMode::ThreadSafe> MP4Boxes::FMP4BoxQTFFTimecodeSampleEntry::Create(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 616–617

```
617 Возвращает MakeShareable<FMP4BoxQTFFTimecodeSampleEntry>(new FMP4BoxQTFFTimecodeSampleEntry(InParent, InBoxInfo))
```

<a id="sym-452948"></a>

## MP4Boxes::FMP4BoxQTFFTimecodeSampleEntry::~FMP4BoxQTFFTimecodeSampleEntry

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 618 · prototype

```
MP4Boxes::FMP4BoxQTFFTimecodeSampleEntry::~FMP4BoxQTFFTimecodeSampleEntry()
```

Явное объявление · строки 618–618

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-452949"></a>

## MP4Boxes::FMP4BoxQTFFTimecodeSampleEntry::GetSampleType

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 619 · function

```
ESampleType MP4Boxes::FMP4BoxQTFFTimecodeSampleEntry::GetSampleType()
```

AST · строки 619–620

```
620 Возвращает ESampleType::QTFFTimecode
```

<a id="sym-452950"></a>

## MP4Boxes::FMP4BoxQTFFTimecodeSampleEntry::GetDataReferenceIndex

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 621 · prototype

```
uint16 MP4Boxes::FMP4BoxQTFFTimecodeSampleEntry::GetDataReferenceIndex()
```

[Разбор связанной реализации](symbols-0453.md#sym-452476)

<a id="sym-452951"></a>

## MP4Boxes::FMP4BoxQTFFTimecodeSampleEntry::GetFlags

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 631 · prototype

```
UE_API uint32 MP4Boxes::FMP4BoxQTFFTimecodeSampleEntry::GetFlags()
```

[Разбор связанной реализации](symbols-0453.md#sym-452477)

<a id="sym-452952"></a>

## MP4Boxes::FMP4BoxQTFFTimecodeSampleEntry::GetTimescale

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 632 · prototype

```
UE_API uint32 MP4Boxes::FMP4BoxQTFFTimecodeSampleEntry::GetTimescale()
```

[Разбор связанной реализации](symbols-0453.md#sym-452478)

<a id="sym-452953"></a>

## MP4Boxes::FMP4BoxQTFFTimecodeSampleEntry::GetFrameDuration

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 633 · prototype

```
UE_API uint32 MP4Boxes::FMP4BoxQTFFTimecodeSampleEntry::GetFrameDuration()
```

[Разбор связанной реализации](symbols-0453.md#sym-452479)

<a id="sym-452954"></a>

## MP4Boxes::FMP4BoxQTFFTimecodeSampleEntry::GetNumberOfFrames

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 634 · prototype

```
UE_API uint32 MP4Boxes::FMP4BoxQTFFTimecodeSampleEntry::GetNumberOfFrames()
```

[Разбор связанной реализации](symbols-0453.md#sym-452480)

<a id="sym-452955"></a>

## MP4Boxes::FMP4BoxQTFFTimecodeSampleEntry::FMP4BoxQTFFTimecodeSampleEntry

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 636 · function

```
MP4Boxes::FMP4BoxQTFFTimecodeSampleEntry::FMP4BoxQTFFTimecodeSampleEntry(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 636–638

```
637 Инициализирует — : FMP4BoxSampleEntry(InParent, InBoxInfo)
638 Пустое тело функции.
```

<a id="sym-452956"></a>

## MP4Boxes::FMP4BoxQTFFTimecodeSampleEntry::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 639 · prototype

```
void MP4Boxes::FMP4BoxQTFFTimecodeSampleEntry::ParseIfRequired()
```

[Разбор связанной реализации](symbols-0453.md#sym-452475)

<a id="sym-452957"></a>

## MP4Boxes::FMP4BoxTX3GSampleEntry::Create

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 651 · function

```
TSharedPtr<FMP4BoxBase,ESPMode::ThreadSafe> MP4Boxes::FMP4BoxTX3GSampleEntry::Create(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 651–652

```
652 Возвращает MakeShareable<FMP4BoxTX3GSampleEntry>(new FMP4BoxTX3GSampleEntry(InParent, InBoxInfo))
```

<a id="sym-452958"></a>

## MP4Boxes::FMP4BoxTX3GSampleEntry::~FMP4BoxTX3GSampleEntry

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 653 · prototype

```
MP4Boxes::FMP4BoxTX3GSampleEntry::~FMP4BoxTX3GSampleEntry()
```

Явное объявление · строки 653–653

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-452959"></a>

## MP4Boxes::FMP4BoxTX3GSampleEntry::GetSampleType

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 654 · prototype

```
ESampleType MP4Boxes::FMP4BoxTX3GSampleEntry::GetSampleType()
```

[Разбор связанной реализации](symbols-0453.md#sym-452482)

<a id="sym-452960"></a>

## MP4Boxes::FMP4BoxTX3GSampleEntry::GetDataReferenceIndex

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 655 · prototype

```
uint16 MP4Boxes::FMP4BoxTX3GSampleEntry::GetDataReferenceIndex()
```

[Разбор связанной реализации](symbols-0453.md#sym-452483)

<a id="sym-452961"></a>

## MP4Boxes::FMP4BoxTX3GSampleEntry::FMP4BoxTX3GSampleEntry

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 657 · function

```
MP4Boxes::FMP4BoxTX3GSampleEntry::FMP4BoxTX3GSampleEntry(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 657–659

```
658 Инициализирует — : FMP4BoxSampleEntry(InParent, InBoxInfo)
659 Пустое тело функции.
```

<a id="sym-452962"></a>

## MP4Boxes::FMP4BoxTX3GSampleEntry::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 660 · prototype

```
void MP4Boxes::FMP4BoxTX3GSampleEntry::ParseIfRequired()
```

[Разбор связанной реализации](symbols-0453.md#sym-452481)

<a id="sym-452963"></a>

## MP4Boxes::FMP4BoxPASP::Create

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 673 · function

```
TSharedPtr<FMP4BoxBase,ESPMode::ThreadSafe> MP4Boxes::FMP4BoxPASP::Create(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 673–674

```
674 Возвращает MakeShareable<FMP4BoxPASP>(new FMP4BoxPASP(InParent, InBoxInfo))
```

<a id="sym-452964"></a>

## MP4Boxes::FMP4BoxPASP::~FMP4BoxPASP

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 675 · prototype

```
MP4Boxes::FMP4BoxPASP::~FMP4BoxPASP()
```

Явное объявление · строки 675–675

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-452965"></a>

## MP4Boxes::FMP4BoxPASP::FMP4BoxPASP

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 677 · function

```
MP4Boxes::FMP4BoxPASP::FMP4BoxPASP(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 677–679

```
678 Инициализирует — : FMP4BoxBase(InParent, InBoxInfo)
679 Пустое тело функции.
```

<a id="sym-452966"></a>

## MP4Boxes::FMP4BoxCOLR::Create

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 690 · function

```
TSharedPtr<FMP4BoxBase,ESPMode::ThreadSafe> MP4Boxes::FMP4BoxCOLR::Create(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 690–691

```
691 Возвращает MakeShareable<FMP4BoxCOLR>(new FMP4BoxCOLR(InParent, InBoxInfo))
```

<a id="sym-452967"></a>

## MP4Boxes::FMP4BoxCOLR::~FMP4BoxCOLR

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 692 · prototype

```
MP4Boxes::FMP4BoxCOLR::~FMP4BoxCOLR()
```

Явное объявление · строки 692–692

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-452968"></a>

## MP4Boxes::FMP4BoxCOLR::GetColorType

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 707 · prototype

```
UE_API EColorType MP4Boxes::FMP4BoxCOLR::GetColorType()
```

[Разбор связанной реализации](symbols-0453.md#sym-452509)

<a id="sym-452969"></a>

## MP4Boxes::FMP4BoxCOLR::GetColorNCLX

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 708 · prototype

```
UE_API const FColorNCLX & MP4Boxes::FMP4BoxCOLR::GetColorNCLX()
```

Реализация для этой записи пока не установлена.

<a id="sym-452970"></a>

## MP4Boxes::FMP4BoxCOLR::FMP4BoxCOLR

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 710 · function

```
MP4Boxes::FMP4BoxCOLR::FMP4BoxCOLR(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 710–712

```
711 Инициализирует — : FMP4BoxBase(InParent, InBoxInfo)
712 Пустое тело функции.
```

<a id="sym-452971"></a>

## MP4Boxes::FMP4BoxCOLR::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 713 · prototype

```
void MP4Boxes::FMP4BoxCOLR::ParseIfRequired()
```

[Разбор связанной реализации](symbols-0453.md#sym-452508)

<a id="sym-452972"></a>

## MP4Boxes::FMP4BoxCLLI::Create

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 726 · function

```
TSharedPtr<FMP4BoxBase,ESPMode::ThreadSafe> MP4Boxes::FMP4BoxCLLI::Create(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 726–727

```
727 Возвращает MakeShareable<FMP4BoxCLLI>(new FMP4BoxCLLI(InParent, InBoxInfo))
```

<a id="sym-452973"></a>

## MP4Boxes::FMP4BoxCLLI::~FMP4BoxCLLI

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 728 · prototype

```
MP4Boxes::FMP4BoxCLLI::~FMP4BoxCLLI()
```

Явное объявление · строки 728–728

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-452974"></a>

## MP4Boxes::FMP4BoxCLLI::FMP4BoxCLLI

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 731 · function

```
MP4Boxes::FMP4BoxCLLI::FMP4BoxCLLI(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 731–733

```
732 Инициализирует — : FMP4BoxBase(InParent, InBoxInfo)
733 Пустое тело функции.
```

<a id="sym-452975"></a>

## MP4Boxes::FMP4BoxCLLI::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 734 · prototype

```
void MP4Boxes::FMP4BoxCLLI::ParseIfRequired()
```

Реализация для этой записи пока не установлена.

<a id="sym-452976"></a>

## MP4Boxes::FMP4BoxMDCV::Create

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 747 · function

```
TSharedPtr<FMP4BoxBase,ESPMode::ThreadSafe> MP4Boxes::FMP4BoxMDCV::Create(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 747–748

```
748 Возвращает MakeShareable<FMP4BoxMDCV>(new FMP4BoxMDCV(InParent, InBoxInfo))
```

<a id="sym-452977"></a>

## MP4Boxes::FMP4BoxMDCV::~FMP4BoxMDCV

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 749 · prototype

```
MP4Boxes::FMP4BoxMDCV::~FMP4BoxMDCV()
```

Явное объявление · строки 749–749

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-452978"></a>

## MP4Boxes::FMP4BoxMDCV::FMP4BoxMDCV

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 752 · function

```
MP4Boxes::FMP4BoxMDCV::FMP4BoxMDCV(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 752–754

```
753 Инициализирует — : FMP4BoxBase(InParent, InBoxInfo)
754 Пустое тело функции.
```

<a id="sym-452979"></a>

## MP4Boxes::FMP4BoxMDCV::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 755 · prototype

```
void MP4Boxes::FMP4BoxMDCV::ParseIfRequired()
```

Реализация для этой записи пока не установлена.

<a id="sym-452980"></a>

## MP4Boxes::FMP4BoxSTSD::Create

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 768 · function

```
TSharedPtr<FMP4BoxBase,ESPMode::ThreadSafe> MP4Boxes::FMP4BoxSTSD::Create(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 768–769

```
769 Возвращает MakeShareable<FMP4BoxSTSD>(new FMP4BoxSTSD(InParent, InBoxInfo))
```

<a id="sym-452981"></a>

## MP4Boxes::FMP4BoxSTSD::~FMP4BoxSTSD

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 770 · prototype

```
MP4Boxes::FMP4BoxSTSD::~FMP4BoxSTSD()
```

Явное объявление · строки 770–770

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-452982"></a>

## MP4Boxes::FMP4BoxSTSD::IsLeafBox

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 771 · function

```
bool MP4Boxes::FMP4BoxSTSD::IsLeafBox() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 771–771

```
771 Возвращает false
```

<a id="sym-452983"></a>

## MP4Boxes::FMP4BoxSTSD::IsListOfEntries

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 772 · function

```
bool MP4Boxes::FMP4BoxSTSD::IsListOfEntries() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 772–772

```
772 Возвращает true
```

<a id="sym-452984"></a>

## MP4Boxes::FMP4BoxSTSD::GetBoxVersion

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 774 · prototype

```
UE_API uint8 MP4Boxes::FMP4BoxSTSD::GetBoxVersion()
```

[Разбор связанной реализации](symbols-0453.md#sym-452447)

<a id="sym-452985"></a>

## MP4Boxes::FMP4BoxSTSD::GetSampleType

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 775 · prototype

```
UE_API FMP4BoxSampleEntry::ESampleType MP4Boxes::FMP4BoxSTSD::GetSampleType()
```

[Разбор связанной реализации](symbols-0453.md#sym-452448)

<a id="sym-452986"></a>

## MP4Boxes::FMP4BoxSTSD::GetSampleDescriptions

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 778 · function

```
void MP4Boxes::FMP4BoxSTSD::GetSampleDescriptions(TArray<TSharedPtr<T,ESPMode::ThreadSafe>> & OutChildren)
```

AST · строки 778–792

```
781 Объявляет — const FMP4BoxSampleEntry::ESampleType SampleType = GetSampleType();
782 Перебор — for(auto& It : GetChildren())
784   Если (It->IsSampleDescription() && StaticCastSharedPtr<FMP4BoxSampleEntry>(It)->GetSampleType() == SampleType)
786     Объявляет — uint16 DummyParseTrigger = StaticCastSharedPtr<FMP4BoxSampleEntry>(It)->GetDataReferenceIndex();
787     Операция — (void)DummyParseTrigger
789     Вызывает OutChildren.Emplace(StaticCastSharedPtr<T>(It))
```

<a id="sym-452987"></a>

## MP4Boxes::FMP4BoxSTSD::FMP4BoxSTSD

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 795 · function

```
MP4Boxes::FMP4BoxSTSD::FMP4BoxSTSD(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 795–797

```
796 Инициализирует — : FMP4BoxBase(InParent, InBoxInfo)
797 Пустое тело функции.
```

<a id="sym-452988"></a>

## MP4Boxes::FMP4BoxSTSD::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 798 · prototype

```
void MP4Boxes::FMP4BoxSTSD::ParseIfRequired()
```

[Разбор связанной реализации](symbols-0453.md#sym-452446)

<a id="sym-452989"></a>

## MP4Boxes::FMP4BoxSTTS::Create

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 811 · function

```
TSharedPtr<FMP4BoxBase,ESPMode::ThreadSafe> MP4Boxes::FMP4BoxSTTS::Create(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 811–812

```
812 Возвращает MakeShareable<FMP4BoxSTTS>(new FMP4BoxSTTS(InParent, InBoxInfo))
```

<a id="sym-452990"></a>

## MP4Boxes::FMP4BoxSTTS::~FMP4BoxSTTS

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 813 · prototype

```
MP4Boxes::FMP4BoxSTTS::~FMP4BoxSTTS()
```

Явное объявление · строки 813–813

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-452991"></a>

## MP4Boxes::FMP4BoxSTTS::GetEntries

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 819 · prototype

```
UE_API const TArray<FEntry> & MP4Boxes::FMP4BoxSTTS::GetEntries()
```

Реализация для этой записи пока не установлена.

<a id="sym-452992"></a>

## MP4Boxes::FMP4BoxSTTS::GetNumTotalSamples

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 820 · prototype

```
UE_API uint32 MP4Boxes::FMP4BoxSTTS::GetNumTotalSamples()
```

[Разбор связанной реализации](symbols-0453.md#sym-452518)

<a id="sym-452993"></a>

## MP4Boxes::FMP4BoxSTTS::GetTotalDuration

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 821 · prototype

```
UE_API int64 MP4Boxes::FMP4BoxSTTS::GetTotalDuration()
```

[Разбор связанной реализации](symbols-0453.md#sym-452519)

<a id="sym-452994"></a>

## MP4Boxes::FMP4BoxSTTS::HasConstantSampleDuration

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 822 · prototype

```
UE_API bool MP4Boxes::FMP4BoxSTTS::HasConstantSampleDuration()
```

[Разбор связанной реализации](symbols-0453.md#sym-452521)

<a id="sym-452995"></a>

## MP4Boxes::FMP4BoxSTTS::GetConstantSampleDuration

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 823 · prototype

```
UE_API int64 MP4Boxes::FMP4BoxSTTS::GetConstantSampleDuration()
```

[Разбор связанной реализации](symbols-0453.md#sym-452522)

<a id="sym-452996"></a>

## MP4Boxes::FMP4BoxSTTS::FMP4BoxSTTS

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 825 · function

```
MP4Boxes::FMP4BoxSTTS::FMP4BoxSTTS(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 825–827

```
826 Инициализирует — : FMP4BoxBase(InParent, InBoxInfo)
827 Пустое тело функции.
```

<a id="sym-452997"></a>

## MP4Boxes::FMP4BoxSTTS::ParseIfRequired

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 828 · prototype

```
void MP4Boxes::FMP4BoxSTTS::ParseIfRequired()
```

[Разбор связанной реализации](symbols-0453.md#sym-452517)

<a id="sym-452998"></a>

## MP4Boxes::FMP4BoxCTTS::Create

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 841 · function

```
TSharedPtr<FMP4BoxBase,ESPMode::ThreadSafe> MP4Boxes::FMP4BoxCTTS::Create(const TWeakPtr<FMP4BoxBase,ESPMode::ThreadSafe> & InParent,const MP4Utilities::FMP4BoxInfo & InBoxInfo)
```

AST · строки 841–842

```
842 Возвращает MakeShareable<FMP4BoxCTTS>(new FMP4BoxCTTS(InParent, InBoxInfo))
```

<a id="sym-452999"></a>

## MP4Boxes::FMP4BoxCTTS::~FMP4BoxCTTS

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 843 · prototype

```
MP4Boxes::FMP4BoxCTTS::~FMP4BoxCTTS()
```

Явное объявление · строки 843–843

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-453000"></a>

## MP4Boxes::FMP4BoxCTTS::GetBoxVersion

Plugins/Media/MP4Utilities/Source/MP4Boxes/Public/MP4Boxes.h, строка 850 · prototype

```
UE_API uint8 MP4Boxes::FMP4BoxCTTS::GetBoxVersion()
```

[Разбор связанной реализации](symbols-0453.md#sym-452524)

