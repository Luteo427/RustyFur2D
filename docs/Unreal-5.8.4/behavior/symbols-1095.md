# Записи 1094001–1095000

[По модулям](README.md) · [Предыдущий том](symbols-1094.md) · [Следующий том](symbols-1096.md)

<a id="sym-1094001"></a>

## UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::UnregisterAutoSizeTimer

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTabAutosizeHelper.h, строка 39 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::UnregisterAutoSizeTimer(const TSharedRef<SDockTab> & InDockTab)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093986)

<a id="sym-1094002"></a>

## UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::RegisterResetAutosizeTimer

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTabAutosizeHelper.h, строка 41 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::RegisterResetAutosizeTimer(const TSharedRef<SDockTab> & InDockTab,const bool bInAutosize)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093991)

<a id="sym-1094003"></a>

## UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::UnregisterResetAutosizeTimer

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTabAutosizeHelper.h, строка 42 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::UnregisterResetAutosizeTimer(const TSharedRef<SDockTab> & InDockTab)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093993)

<a id="sym-1094004"></a>

## UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::HandleAutosizeTimer

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTabAutosizeHelper.h, строка 45 · prototype

```
EActiveTimerReturnType UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::HandleAutosizeTimer(const double InCurrentTime,const float InDeltaTime,const TWeakPtr<SDockTab> InWeakTab)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093987)

<a id="sym-1094005"></a>

## UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::HandleTabRelocated

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTabAutosizeHelper.h, строка 48 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::HandleTabRelocated()
```

[Разбор связанной реализации](symbols-1094.md#sym-1093988)

<a id="sym-1094006"></a>

## UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::HandleTabActivated

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTabAutosizeHelper.h, строка 49 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::HandleTabActivated(const TSharedRef<SDockTab> InDockTab,const ETabActivationCause InCause)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093989)

<a id="sym-1094007"></a>

## UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::AutoSize

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTabAutosizeHelper.h, строка 51 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::AutoSize(const TSharedRef<SDockTab> & InDockTab)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093990)

<a id="sym-1094008"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::FSimpleViewTimeline

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.cpp, строка 22 · function

```
UE::Sequencer::SimpleView::FSimpleViewTimeline::FSimpleViewTimeline(const FPrivateToken & InToken)
```

AST · строки 22–32

```
23 Инициализирует — : FToolableTimeline(InToken) , TabAutosizer(*this)
26 Вызывает FSimpleViewCommands::Register()
28 Вызывает AddToolFactory<FSimpleViewMoveFrameKeysToolFactory>()
29 Вызывает AddToolFactory<FSimpleViewRetimeToolFactory>()
31 Записывает в ChannelFilters значение FSequencerSimpleViewExtender::GetRegisteredChannelFilters()
```

<a id="sym-1094009"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::Initialize

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.cpp, строка 34 · function

```
void UE::Sequencer::SimpleView::FSimpleViewTimeline::Initialize()
```

AST · строки 34–63

```
36 Вызывает FToolableTimeline::Initialize()
38 Вызывает FToolableTimelineMenuExtension::AddExtension(SharedThis(this))
40 Если (USequencerSimpleViewSettings* const SimpleViewSettings = GetMutableDefault<USequencerSimpleViewSettings>())
42   Вызывает SimpleViewSettings->OnSettingChanged().AddSP(this, &FSimpleViewTimeline::HandleSimpleViewSettingsChanged)
45 Если (const TSharedPtr<ISequencer> Sequencer = GetSequencer())
47   Если (const TSharedPtr<FTabManager> TabManager = FSimpleViewTabAutosizeHelper::GetSequencerTabManager(Sequencer.ToSharedRef()))
49     Записывает в TabsTemporarilySidebaredDelegate значение TabManager->GetOnToggleTemporarilySidebaredTabsDelegate() .AddSP(this, &FSimpleViewTimeline::HandleToggleTemporarilySidebaredTabs)
54 Вызывает FSequencerSimpleViewExtender::OnChannelFiltersChanged().AddSP(this, &FSimpleViewTimeline::HandleChannelFiltersChanged)
55 Вызывает FSequencerSimpleViewExtender::OnAdditionalSelectedModelsChanged().AddSP(this, &FSimpleViewTimeline::HandleAdditionalSelectedModelsChanged)
58 Объявляет — const FFrameNumber DefaultDeltaTime = FFrameRate::TransformTime(FFrameTime(1) , TimeSliderController->GetDisplayRate() , TimeSliderController->GetTickResolution()).FrameNumber;
61 Записывает в KeyTranslateDelta значение DefaultDeltaTime.Value
62 Записывает в KeyScaleFactor значение 1.0
```

<a id="sym-1094010"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::Shutdown

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.cpp, строка 65 · function

```
void UE::Sequencer::SimpleView::FSimpleViewTimeline::Shutdown()
```

AST · строки 65–89

```
67 Вызывает FSequencerSimpleViewExtender::OnChannelFiltersChanged().RemoveAll(this)
68 Вызывает FSequencerSimpleViewExtender::OnAdditionalSelectedModelsChanged().RemoveAll(this)
70 Если (TabsTemporarilySidebaredDelegate.IsValid())
72   Если (const TSharedPtr<FSequencer> Sequencer = GetSequencer())
74     Если (const TSharedPtr<FTabManager> TabManager = FSimpleViewTabAutosizeHelper::GetSequencerTabManager(Sequencer.ToSharedRef()))
76       Вызывает TabManager->GetOnToggleTemporarilySidebaredTabsDelegate().Remove(TabsTemporarilySidebaredDelegate)
81 Если (USequencerSimpleViewSettings* const SimpleViewSettings = GetMutableDefault<USequencerSimpleViewSettings>())
83   Вызывает SimpleViewSettings->OnSettingChanged().RemoveAll(this)
86 Вызывает FToolableTimelineMenuExtension::RemoveExtension()
88 Вызывает FToolableTimeline::Shutdown()
```

<a id="sym-1094011"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::BindCommands

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.cpp, строка 91 · function

```
void UE::Sequencer::SimpleView::FSimpleViewTimeline::BindCommands()
```

AST · строки 91–99

```
93 Вызывает FToolableTimeline::BindCommands()
95 Если (IsInSimpleView())
97   Вызывает BindSimpleViewCommands()
```

<a id="sym-1094012"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::UnbindCommands

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.cpp, строка 101 · function

```
void UE::Sequencer::SimpleView::FSimpleViewTimeline::UnbindCommands()
```

AST · строки 101–109

```
103 Вызывает FToolableTimeline::UnbindCommands()
105 Если (IsInSimpleView())
107   Вызывает UnbindSimpleViewCommands()
```

<a id="sym-1094013"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::BindSimpleViewCommands

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.cpp, строка 111 · function

```
void UE::Sequencer::SimpleView::FSimpleViewTimeline::BindSimpleViewCommands()
```

AST · строки 111–129

```
113 Объявляет — const FSimpleViewCommands& SimpleViewEditorCommands = FSimpleViewCommands::Get();
115 Вызывает CommandList->MapAction(SimpleViewEditorCommands.ToggleToolbarVisible , FExecuteAction::CreateSP(this, &FSimpleViewTimeline::ToggleToolbarVisible))
118 Вызывает CommandList->MapAction(SimpleViewEditorCommands.TranslateKeyLeft , FExecuteAction::CreateSP(this, &FSimpleViewTimeline::TranslateKeyLeft))
120 Вызывает CommandList->MapAction(SimpleViewEditorCommands.TranslateKeyRight , FExecuteAction::CreateSP(this, &FSimpleViewTimeline::TranslateKeyRight))
123 Вызывает CommandList->MapAction(SimpleViewEditorCommands.ScaleKeyMultiply , FExecuteAction::CreateSP(this, &FSimpleViewTimeline::ScaleKeyMultiply) , FCanExecuteAction::CreateSP(this, &FSimpleViewTimeline::HasKeySelection))
126 Вызывает CommandList->MapAction(SimpleViewEditorCommands.ScaleKeyDivide , FExecuteAction::CreateSP(this, &FSimpleViewTimeline::ScaleKeyDivide) , FCanExecuteAction::CreateSP(this, &FSimpleViewTimeline::HasKeySelection))
```

<a id="sym-1094014"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::UnbindSimpleViewCommands

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.cpp, строка 131 · function

```
void UE::Sequencer::SimpleView::FSimpleViewTimeline::UnbindSimpleViewCommands()
```

AST · строки 131–142

```
133 Объявляет — const FSimpleViewCommands& SimpleViewEditorCommands = FSimpleViewCommands::Get();
135 Вызывает CommandList->UnmapAction(SimpleViewEditorCommands.ToggleToolbarVisible)
137 Вызывает CommandList->UnmapAction(SimpleViewEditorCommands.TranslateKeyLeft)
138 Вызывает CommandList->UnmapAction(SimpleViewEditorCommands.TranslateKeyRight)
140 Вызывает CommandList->UnmapAction(SimpleViewEditorCommands.ScaleKeyMultiply)
141 Вызывает CommandList->UnmapAction(SimpleViewEditorCommands.ScaleKeyDivide)
```

<a id="sym-1094015"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::GenerateWidget

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.cpp, строка 144 · function

```
TSharedRef<SWidget> UE::Sequencer::SimpleView::FSimpleViewTimeline::GenerateWidget()
```

AST · строки 144–151

```
146 Если (!SimpleViewWidget.IsValid())
148   Записывает в SimpleViewWidget значение SNew(SSequencerSimpleView, SharedThis(this))
150 Возвращает SimpleViewWidget.ToSharedRef()
```

<a id="sym-1094016"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::NotifyToolActivated

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.cpp, строка 153 · function

```
void UE::Sequencer::SimpleView::FSimpleViewTimeline::NotifyToolActivated()
```

AST · строки 153–155

```
154 Пустое тело функции.
```

<a id="sym-1094017"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::NotifyToolDeactivated

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.cpp, строка 157 · function

```
void UE::Sequencer::SimpleView::FSimpleViewTimeline::NotifyToolDeactivated()
```

AST · строки 157–159

```
158 Пустое тело функции.
```

<a id="sym-1094018"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::GetChannelFilters

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.cpp, строка 161 · function

```
TArray<ToolableTimeline::FRegisteredChannelFilter> & UE::Sequencer::SimpleView::FSimpleViewTimeline::GetChannelFilters()
```

Возвращает результат FSequencerSimpleViewExtender::GetRegisteredChannelFilters без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 161–164

```
163 Возвращает FSequencerSimpleViewExtender::GetRegisteredChannelFilters()
```

<a id="sym-1094019"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::IsInSimpleView

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.cpp, строка 166 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewTimeline::IsInSimpleView() const
```

AST · строки 166–170

```
168 Объявляет — const USequencerSettings* const SequencerSettings = GetSequencerSettings();
169 Возвращает SequencerSettings ? SequencerSettings->IsSimpleView() : false
```

<a id="sym-1094020"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::EnableSimpleView

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.cpp, строка 172 · function

```
void UE::Sequencer::SimpleView::FSimpleViewTimeline::EnableSimpleView(const bool bInEnable)
```

AST · строки 172–214

```
174 Объявляет — const TSharedPtr<ISequencer> Sequencer = GetSequencer();
175 Если (!Sequencer.IsValid())
177   Завершает вызов без значения
180 Объявляет — USequencerSettings* const SequencerSettings = Sequencer->GetSequencerSettings();
181 Если (!SequencerSettings)
183   Завершает вызов без значения
186 Если (const TSharedPtr<SDockTab> ExistingTab = FSimpleViewTabAutosizeHelper::FindSequencerTab(Sequencer.ToSharedRef()))
188   Объявляет — const TSharedRef<SDockTab> ExistingTabRef = ExistingTab.ToSharedRef();
190   Если (bInEnable)
192     Вызывает BindSimpleViewCommands()
194     Вызывает RequestRecacheChannels()
196     Вызывает FSimpleViewTabAutosizeHelper::SetParentDockTabStackTabWellHiddenIfOnlyTab(ExistingTabRef, true)
198     Вызывает ExistingTabRef->SetAutosizePolicy(EDockTabAutosizePolicy::VerticalOnly)
200   Иначе
202     Вызывает UnbindSimpleViewCommands()
204     Вызывает TabAutosizer.UnregisterAutoSizeTimer(ExistingTabRef)
205     Вызывает TabAutosizer.UnregisterResetAutosizeTimer(ExistingTabRef)
207     Вызывает FSimpleViewTabAutosizeHelper::SetParentDockTabStackTabWellHiddenIfOnlyTab(ExistingTab.ToSharedRef(), false)
209     Вызывает ExistingTabRef->SetAutosizePolicy(EDockTabAutosizePolicy::None)
213 Вызывает SequencerSettings->SetIsSimpleView(bInEnable)
```

<a id="sym-1094021"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::ToggleSimpleView

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.cpp, строка 216 · function

```
void UE::Sequencer::SimpleView::FSimpleViewTimeline::ToggleSimpleView()
```

AST · строки 216–219

```
218 Вызывает EnableSimpleView(!IsInSimpleView())
```

<a id="sym-1094022"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::HandleSimpleViewSettingsChanged

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.cpp, строка 221 · function

```
void UE::Sequencer::SimpleView::FSimpleViewTimeline::HandleSimpleViewSettingsChanged(UObject * const InObject,FPropertyChangedEvent & InEvent)
```

AST · строки 221–238

```
223 Если (SimpleViewWidget.IsValid())
225   Объявляет — const FName PropertyName = InEvent.Property ? InEvent.Property->GetFName() : NAME_None;
227   Если (PropertyName == GET_MEMBER_NAME_CHECKED(USequencerSimpleViewSettings, bShowToolBar) || PropertyName == GET_MEMBER_NAME_CHECKED(USequencerSimpleViewSettings, bShowRangeControls))
230     Вызывает SimpleViewWidget->Reconstruct()
234 Если (TimelineSettings.IsValid())
236   Вызывает TimelineSettings->SaveConfig()
```

<a id="sym-1094023"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::HandleToggleTemporarilySidebaredTabs

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.cpp, строка 240 · function

```
void UE::Sequencer::SimpleView::FSimpleViewTimeline::HandleToggleTemporarilySidebaredTabs(const bool bInSidebared,const TSet<FTabId> & InExceptions)
```

AST · строки 240–258

```
242 Если (!InExceptions.Contains(SequencerTabId))
244   Завершает вызов без значения
247 Объявляет — static bool bWasLastInSimpleView = false;
249 Если (bInSidebared)
251   Записывает в bWasLastInSimpleView значение IsInSimpleView()
252   Вызывает EnableSimpleView(true)
254 Иначе
254   Если (!bWasLastInSimpleView)
256     Вызывает EnableSimpleView(false)
```

<a id="sym-1094024"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::HandleChannelFiltersChanged

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.cpp, строка 260 · function

```
void UE::Sequencer::SimpleView::FSimpleViewTimeline::HandleChannelFiltersChanged()
```

AST · строки 260–265

```
262 Записывает в ChannelFilters значение FSequencerSimpleViewExtender::GetRegisteredChannelFilters()
264 Вызывает RequestRecacheChannels()
```

<a id="sym-1094025"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::HandleAdditionalSelectedModelsChanged

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.cpp, строка 267 · function

```
void UE::Sequencer::SimpleView::FSimpleViewTimeline::HandleAdditionalSelectedModelsChanged()
```

Передаёт управление RequestRecacheChannels без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 267–270

```
269 Вызывает RequestRecacheChannels()
```

<a id="sym-1094026"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::GenerateTimelineWidget

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.cpp, строка 272 · function

```
TSharedRef<SWidget> UE::Sequencer::SimpleView::FSimpleViewTimeline::GenerateTimelineWidget()
```

Возвращает результат FToolableTimeline::GenerateWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 272–275

```
274 Возвращает FToolableTimeline::GenerateWidget()
```

<a id="sym-1094027"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::ToggleToolbarVisible

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.cpp, строка 277 · function

```
void UE::Sequencer::SimpleView::FSimpleViewTimeline::ToggleToolbarVisible()
```

AST · строки 277–284

```
279 Если (USequencerSimpleViewSettings* const SimpleViewSettings = GetMutableDefault<USequencerSimpleViewSettings>())
281   Записывает в SimpleViewSettings->bShowToolBar значение !SimpleViewSettings->bShowToolBar
282   Вызывает SimpleViewSettings->SaveConfig()
```

<a id="sym-1094028"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::HasKeySelection

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.cpp, строка 286 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewTimeline::HasKeySelection() const
```

AST · строки 286–289

```
288 Возвращает GetKeySelection().HasAnySelectedKeys()
```

<a id="sym-1094029"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::TranslateKeyLeft

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.cpp, строка 291 · function

```
void UE::Sequencer::SimpleView::FSimpleViewTimeline::TranslateKeyLeft()
```

AST · строки 291–307

```
293 Объявляет — const TSharedPtr<FSequencer> Sequencer = GetSequencer();
294 Если (!Sequencer.IsValid() || Sequencer->IsReadOnly())
296   Завершает вызов без значения
299 Объявляет — const FFrameNumber DeltaTime = FFrameTime::FromDecimal(KeyTranslateDelta).GetFrame();
300 Если (DeltaTime == 0)
302   Завершает вызов без значения
305 Вызывает KeyHelperUtils::TransformSelectedOrRelativeKeys(*Sequencer , GetChannelModels(), KeySelection.GetSelectedKeys(), -DeltaTime, 1.f)
```

<a id="sym-1094030"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::TranslateKeyRight

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.cpp, строка 309 · function

```
void UE::Sequencer::SimpleView::FSimpleViewTimeline::TranslateKeyRight()
```

AST · строки 309–325

```
311 Объявляет — const TSharedPtr<FSequencer> Sequencer = GetSequencer();
312 Если (!Sequencer.IsValid() || Sequencer->IsReadOnly())
314   Завершает вызов без значения
317 Объявляет — const FFrameNumber DeltaTime = FFrameTime::FromDecimal(KeyTranslateDelta).GetFrame();
318 Если (DeltaTime == 0)
320   Завершает вызов без значения
323 Вызывает KeyHelperUtils::TransformSelectedOrRelativeKeys(*Sequencer , GetChannelModels(), KeySelection.GetSelectedKeys(), DeltaTime, 1.f)
```

<a id="sym-1094031"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::ScaleKeyDivide

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.cpp, строка 327 · function

```
void UE::Sequencer::SimpleView::FSimpleViewTimeline::ScaleKeyDivide()
```

AST · строки 327–340

```
329 Объявляет — const TSharedPtr<FSequencer> Sequencer = GetSequencer();
330 Если (!Sequencer.IsValid() || Sequencer->IsReadOnly())
332   Завершает вызов без значения
335 Если (KeyScaleFactor != 0.f && KeyScaleFactor != 1.f)
337   Вызывает KeyHelperUtils::TransformSelectedOrRelativeKeys(*Sequencer , GetChannelModels(), KeySelection.GetSelectedKeys(), 0, 1.f / KeyScaleFactor)
```

<a id="sym-1094032"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::ScaleKeyMultiply

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.cpp, строка 342 · function

```
void UE::Sequencer::SimpleView::FSimpleViewTimeline::ScaleKeyMultiply()
```

AST · строки 342–355

```
344 Объявляет — const TSharedPtr<FSequencer> Sequencer = GetSequencer();
345 Если (!Sequencer.IsValid() || Sequencer->IsReadOnly())
347   Завершает вызов без значения
350 Если (KeyScaleFactor != 0.f && KeyScaleFactor != 1.f)
352   Вызывает KeyHelperUtils::TransformSelectedOrRelativeKeys(*Sequencer , GetChannelModels(), KeySelection.GetSelectedKeys(), 0, KeyScaleFactor)
```

<a id="sym-1094033"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::FSimpleViewTimeline

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.h, строка 15 · prototype

```
UE::Sequencer::SimpleView::FSimpleViewTimeline::FSimpleViewTimeline(const FPrivateToken & InToken)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094008)

<a id="sym-1094034"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::~FSimpleViewTimeline

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.h, строка 16 · function

```
UE::Sequencer::SimpleView::FSimpleViewTimeline::~FSimpleViewTimeline()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-1094035"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::IsInSimpleView

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.h, строка 18 · prototype

```
bool UE::Sequencer::SimpleView::FSimpleViewTimeline::IsInSimpleView() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094019)

<a id="sym-1094036"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::EnableSimpleView

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.h, строка 19 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewTimeline::EnableSimpleView(const bool bInEnable)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094020)

<a id="sym-1094037"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::ToggleSimpleView

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.h, строка 20 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewTimeline::ToggleSimpleView()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094021)

<a id="sym-1094038"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::Initialize

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.h, строка 24 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewTimeline::Initialize()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094009)

<a id="sym-1094039"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::Shutdown

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.h, строка 25 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewTimeline::Shutdown()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094010)

<a id="sym-1094040"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::BindCommands

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.h, строка 27 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewTimeline::BindCommands()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094011)

<a id="sym-1094041"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::UnbindCommands

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.h, строка 28 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewTimeline::UnbindCommands()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094012)

<a id="sym-1094042"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::GenerateWidget

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.h, строка 30 · prototype

```
TSharedRef<SWidget> UE::Sequencer::SimpleView::FSimpleViewTimeline::GenerateWidget()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094015)

<a id="sym-1094043"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::NotifyToolActivated

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.h, строка 32 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewTimeline::NotifyToolActivated()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094016)

<a id="sym-1094044"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::NotifyToolDeactivated

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.h, строка 33 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewTimeline::NotifyToolDeactivated()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094017)

<a id="sym-1094045"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::GetChannelFilters

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.h, строка 35 · prototype

```
TArray<ToolableTimeline::FRegisteredChannelFilter> & UE::Sequencer::SimpleView::FSimpleViewTimeline::GetChannelFilters()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094018)

<a id="sym-1094046"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::GenerateTimelineWidget

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.h, строка 39 · prototype

```
TSharedRef<SWidget> UE::Sequencer::SimpleView::FSimpleViewTimeline::GenerateTimelineWidget()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094026)

<a id="sym-1094047"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::GetKeyTranslateDelta

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.h, строка 41 · function

```
double UE::Sequencer::SimpleView::FSimpleViewTimeline::GetKeyTranslateDelta() const
```

AST · строки 41–41

```
41 Возвращает KeyTranslateDelta
```

<a id="sym-1094048"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::SetKeyTranslateDelta

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.h, строка 42 · function

```
void UE::Sequencer::SimpleView::FSimpleViewTimeline::SetKeyTranslateDelta(const double InDelta)
```

Выполняет присваивание KeyTranslateDelta из InDelta. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–42

```
42 Записывает в KeyTranslateDelta значение InDelta
```

<a id="sym-1094049"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::GetKeyScaleFactor

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.h, строка 44 · function

```
double UE::Sequencer::SimpleView::FSimpleViewTimeline::GetKeyScaleFactor() const
```

AST · строки 44–44

```
44 Возвращает KeyScaleFactor
```

<a id="sym-1094050"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::SetKeyScaleFactor

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.h, строка 45 · function

```
void UE::Sequencer::SimpleView::FSimpleViewTimeline::SetKeyScaleFactor(const double InFactor)
```

Выполняет присваивание KeyScaleFactor из InFactor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 45–45

```
45 Записывает в KeyScaleFactor значение InFactor
```

<a id="sym-1094051"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::BindSimpleViewCommands

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.h, строка 48 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewTimeline::BindSimpleViewCommands()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094013)

<a id="sym-1094052"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::UnbindSimpleViewCommands

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.h, строка 49 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewTimeline::UnbindSimpleViewCommands()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094014)

<a id="sym-1094053"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::HandleSimpleViewSettingsChanged

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.h, строка 51 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewTimeline::HandleSimpleViewSettingsChanged(UObject * const InObject,FPropertyChangedEvent & InEvent)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094022)

<a id="sym-1094054"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::HandleToggleTemporarilySidebaredTabs

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.h, строка 53 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewTimeline::HandleToggleTemporarilySidebaredTabs(const bool bInSidebared,const TSet<FTabId> & InExceptions)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094023)

<a id="sym-1094055"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::HandleChannelFiltersChanged

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.h, строка 55 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewTimeline::HandleChannelFiltersChanged()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094024)

<a id="sym-1094056"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::HandleAdditionalSelectedModelsChanged

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.h, строка 56 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewTimeline::HandleAdditionalSelectedModelsChanged()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094025)

<a id="sym-1094057"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::ToggleToolbarVisible

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.h, строка 58 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewTimeline::ToggleToolbarVisible()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094027)

<a id="sym-1094058"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::HasKeySelection

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.h, строка 60 · prototype

```
bool UE::Sequencer::SimpleView::FSimpleViewTimeline::HasKeySelection() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094028)

<a id="sym-1094059"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::TranslateKeyLeft

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.h, строка 62 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewTimeline::TranslateKeyLeft()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094029)

<a id="sym-1094060"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::TranslateKeyRight

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.h, строка 63 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewTimeline::TranslateKeyRight()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094030)

<a id="sym-1094061"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::ScaleKeyDivide

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.h, строка 65 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewTimeline::ScaleKeyDivide()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094031)

<a id="sym-1094062"></a>

## UE::Sequencer::SimpleView::FSimpleViewTimeline::ScaleKeyMultiply

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTimeline.h, строка 66 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewTimeline::ScaleKeyMultiply()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094032)

<a id="sym-1094063"></a>

## UE::Sequencer::SimpleView::Utils::CreateToggleButton

Source/Editor/Sequencer/Private/SimpleView/SimpleViewUtils.cpp, строка 17 · function

```
TSharedRef<SWidget> UE::Sequencer::SimpleView::Utils::CreateToggleButton(const TWeakPtr<FSimpleViewTimeline> & InWeakTimeline)
```

AST · строки 17–67

```
19 Возвращает SNew(SButton) .ButtonStyle(FAppStyle::Get(), TEXT("HoverHintOnly")) .IsFocusable(false) .VAlign(VAlign_Center) .ContentPadding(FMargin(6.f, 4.f)) .ToolTipText_Lambda([InWeakTimeline]() { const FSequencerCommands& SequencerCommands = FSequencerCommands::Get(); FText TooltipText = SequencerCommands.ToggleSimpleView->GetDescription(); if (const TSharedPtr<FSimpleViewTimeline> Timeline = InWeakTimeline.Pin()) { TooltipText = Timeline->IsInSimpleView() ? LOCTEXT("SimpleViewToggleTooltip", "Switch to Full View") : LOCTEXT("FullViewToggleTooltip", "Switch to Simple View"); } const FText InputText = SequencerCommands.ToggleSimpleView->GetInputText(); if (!InputText.IsEmpty()) { TooltipText = FText::Format(LOCTEXT("ToggleTooltip", "{0}\n\n{1}") , TooltipText, InputText); } return TooltipText; }) .OnClicked_Lambda([InWeakTimeline]() { if (const TSharedPtr<FSimpleViewTimeline> Timeline = InWeakTimeline.Pin()) { Timeline->ToggleSimpleView(); } return FReply::Handled(); }) [ SNew(SImage) .DesiredSizeOverride(FVector2D(20.f, 20.f)) .ColorAndOpacity(FSlateColor::UseForeground()) .Image_Lambda([InWeakTimeline]() { const TSharedPtr<FSimpleViewTimeline> Timeline = InWeakTimeline.Pin(); const FName BrushName = (Timeline.IsValid() && Timeline->IsInSimpleView()) ? TEXT("Sequencer.SimpleView.ToggleToFullView") : TEXT("Sequencer.SimpleView.ToggleToSimpleView"); return FAppStyle::GetBrush(BrushName); }) ]
```

<a id="sym-1094064"></a>

## UE::Sequencer::SimpleView::Utils::CreateToggleButton::__anona67422ba0102

Source/Editor/Sequencer/Private/SimpleView/SimpleViewUtils.cpp, строка 25 · function

```
UE::Sequencer::SimpleView::Utils::CreateToggleButton::__anona67422ba0102()
```

Лямбда AST · строки 25–45

```
24 Захват лямбды — [InWeakTimeline]
26 Объявляет — const FSequencerCommands& SequencerCommands = FSequencerCommands::Get();
28 Объявляет — FText TooltipText = SequencerCommands.ToggleSimpleView->GetDescription();
30 Если (const TSharedPtr<FSimpleViewTimeline> Timeline = InWeakTimeline.Pin())
32   Записывает в TooltipText значение Timeline->IsInSimpleView() ? LOCTEXT("SimpleViewToggleTooltip", "Switch to Full View") : LOCTEXT("FullViewToggleTooltip", "Switch to Simple View")
37 Объявляет — const FText InputText = SequencerCommands.ToggleSimpleView->GetInputText();
38 Если (!InputText.IsEmpty())
40   Записывает в TooltipText значение FText::Format(LOCTEXT("ToggleTooltip", "{0}\n\n{1}") , TooltipText, InputText)
44 Возвращает TooltipText
```

<a id="sym-1094065"></a>

## UE::Sequencer::SimpleView::Utils::CreateToggleButton::__anona67422ba0202

Source/Editor/Sequencer/Private/SimpleView/SimpleViewUtils.cpp, строка 47 · function

```
UE::Sequencer::SimpleView::Utils::CreateToggleButton::__anona67422ba0202()
```

Лямбда AST · строки 47–53

```
46 Захват лямбды — [InWeakTimeline]
48 Если (const TSharedPtr<FSimpleViewTimeline> Timeline = InWeakTimeline.Pin())
50   Вызывает Timeline->ToggleSimpleView()
52 Возвращает FReply::Handled()
```

<a id="sym-1094066"></a>

## UE::Sequencer::SimpleView::Utils::CreateToggleButton::__anona67422ba0302

Source/Editor/Sequencer/Private/SimpleView/SimpleViewUtils.cpp, строка 59 · function

```
UE::Sequencer::SimpleView::Utils::CreateToggleButton::__anona67422ba0302()
```

Лямбда AST · строки 59–65

```
58 Захват лямбды — [InWeakTimeline]
60 Объявляет — const TSharedPtr<FSimpleViewTimeline> Timeline = InWeakTimeline.Pin();
61 Объявляет — const FName BrushName = (Timeline.IsValid() && Timeline->IsInSimpleView()) ? TEXT("Sequencer.SimpleView.ToggleToFullView") : TEXT("Sequencer.SimpleView.ToggleToSimpleView");
64 Возвращает FAppStyle::GetBrush(BrushName)
```

<a id="sym-1094067"></a>

## UE::Sequencer::SimpleView::Utils::BlendColors

Source/Editor/Sequencer/Private/SimpleView/SimpleViewUtils.cpp, строка 69 · function

```
FLinearColor UE::Sequencer::SimpleView::Utils::BlendColors(const FLinearColor & InColorA,const FLinearColor & InColorB,const float InPercent)
```

Возвращает результат FMath::Lerp с аргументами InColorA, InColorB, InPercent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает FMath::Lerp(InColorA, InColorB, InPercent)
```

<a id="sym-1094068"></a>

## UE::Sequencer::SimpleView::Utils::WhitenColor

Source/Editor/Sequencer/Private/SimpleView/SimpleViewUtils.cpp, строка 74 · function

```
FLinearColor UE::Sequencer::SimpleView::Utils::WhitenColor(const FLinearColor & InColor,const float InPercent)
```

Возвращает результат BlendColors с аргументами InColor, FLinearColor::White, InPercent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает BlendColors(InColor, FLinearColor::White, InPercent)
```

<a id="sym-1094069"></a>

## UE::Sequencer::SimpleView::Utils::GetToolMenusSafe

Source/Editor/Sequencer/Private/SimpleView/SimpleViewUtils.cpp, строка 79 · function

```
UToolMenus * UE::Sequencer::SimpleView::Utils::GetToolMenusSafe()
```

AST · строки 79–86

```
81 Если (!FModuleManager::Get().IsModuleLoaded(TEXT("ToolMenus")))
83   Возвращает nullptr
85 Возвращает UToolMenus::Get()
```

<a id="sym-1094070"></a>

## UE::Sequencer::SimpleView::Utils::IsInSimpleView

Source/Editor/Sequencer/Private/SimpleView/SimpleViewUtils.cpp, строка 88 · function

```
bool UE::Sequencer::SimpleView::Utils::IsInSimpleView(const TWeakPtr<FSimpleViewTimeline> InWeakTimeline)
```

AST · строки 88–96

```
90 Если (const TSharedPtr<FSimpleViewTimeline> Timeline = InWeakTimeline.Pin())
92   Возвращает Timeline->IsInSimpleView()
95 Возвращает false
```

<a id="sym-1094071"></a>

## UE::Sequencer::SimpleView::Utils::GetSimpleViewVisibility

Source/Editor/Sequencer/Private/SimpleView/SimpleViewUtils.cpp, строка 98 · function

```
EVisibility UE::Sequencer::SimpleView::Utils::GetSimpleViewVisibility(const TWeakPtr<FSimpleViewTimeline> InWeakTimeline)
```

AST · строки 98–101

```
100 Возвращает IsInSimpleView(InWeakTimeline) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1094072"></a>

## UE::Sequencer::SimpleView::Utils::IsSimpleViewToolMenuVisible

Source/Editor/Sequencer/Private/SimpleView/SimpleViewUtils.cpp, строка 103 · function

```
bool UE::Sequencer::SimpleView::Utils::IsSimpleViewToolMenuVisible(const TWeakPtr<FSimpleViewTimeline> InWeakTimeline)
```

AST · строки 103–112

```
105 Объявляет — const TSharedPtr<FSimpleViewTimeline> Timeline = InWeakTimeline.Pin();
106 Если (!Timeline.IsValid() || !Timeline->IsInSimpleView())
108   Возвращает false
111 Возвращает Timeline->GetKeySelection().HasAnySelectedKeys()
```

<a id="sym-1094073"></a>

## UE::Sequencer::SimpleView::Utils::GetSimpleViewToolMenuVisibility

Source/Editor/Sequencer/Private/SimpleView/SimpleViewUtils.cpp, строка 114 · function

```
EVisibility UE::Sequencer::SimpleView::Utils::GetSimpleViewToolMenuVisibility(const TWeakPtr<FSimpleViewTimeline> InWeakTimeline)
```

AST · строки 114–117

```
116 Возвращает IsSimpleViewToolMenuVisible(InWeakTimeline) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1094074"></a>

## UE::Sequencer::SimpleView::Utils::CreateToggleButton

Source/Editor/Sequencer/Private/SimpleView/SimpleViewUtils.h, строка 25 · prototype

```
TSharedRef<SWidget> UE::Sequencer::SimpleView::Utils::CreateToggleButton(const TWeakPtr<FSimpleViewTimeline> & InWeakTimeline)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094063)

Комментарий исходника

```
Creates a toggle button widget for switching between Simple View and Full View modes in the sequencer.
@param InWeakTimeline A weak pointer to an FSimpleViewTimeline instance that manages the state of the view.
       The toggle button interacts with this timeline to determine the current view mode and to toggle between modes.
@return A shared reference to the created toggle button widget.
```

<a id="sym-1094075"></a>

## UE::Sequencer::SimpleView::Utils::BlendColors

Source/Editor/Sequencer/Private/SimpleView/SimpleViewUtils.h, строка 35 · prototype

```
FLinearColor UE::Sequencer::SimpleView::Utils::BlendColors(const FLinearColor & InColorA,const FLinearColor & InColorB,const float InPercent=.5f)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094067)

Комментарий исходника

```
Blends two colors together based on a specified percentage.
@param InColorA The first input color to be blended.
@param InColorB The second input color to be blended.
@param InPercent A percentage value (0.0 to 1.0) that determines the influence of InColorB over InColorA.
       0.0 will return InColorA, while 1.0 will return InColorB.
@return The resulting color after blending InColorA and InColorB using the specified percentage.
```

<a id="sym-1094076"></a>

## UE::Sequencer::SimpleView::Utils::WhitenColor

Source/Editor/Sequencer/Private/SimpleView/SimpleViewUtils.h, строка 44 · prototype

```
FLinearColor UE::Sequencer::SimpleView::Utils::WhitenColor(const FLinearColor & InColor,const float InPercent=.5f)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094068)

Комментарий исходника

```
Adjusts the given color by blending it with white, based on the specified percentage.
@param InColor The input color to be adjusted.
@param InPercent A percentage value (0.0 to 1.0) that determines the influence of white on the input color.
       0.0 will return the original color, while 1.0 will return pure white.
@return The resulting color after blending the input color with white by the given percentage.
```

<a id="sym-1094077"></a>

## UE::Sequencer::SimpleView::Utils::GetToolMenusSafe

Source/Editor/Sequencer/Private/SimpleView/SimpleViewUtils.h, строка 46 · prototype

```
UToolMenus * UE::Sequencer::SimpleView::Utils::GetToolMenusSafe()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094069)

<a id="sym-1094078"></a>

## UE::Sequencer::SimpleView::Utils::IsInSimpleView

Source/Editor/Sequencer/Private/SimpleView/SimpleViewUtils.h, строка 48 · prototype

```
bool UE::Sequencer::SimpleView::Utils::IsInSimpleView(const TWeakPtr<FSimpleViewTimeline> InWeakTimeline)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094070)

<a id="sym-1094079"></a>

## UE::Sequencer::SimpleView::Utils::GetSimpleViewVisibility

Source/Editor/Sequencer/Private/SimpleView/SimpleViewUtils.h, строка 49 · prototype

```
EVisibility UE::Sequencer::SimpleView::Utils::GetSimpleViewVisibility(const TWeakPtr<FSimpleViewTimeline> InWeakTimeline)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094071)

<a id="sym-1094080"></a>

## UE::Sequencer::SimpleView::Utils::IsSimpleViewToolMenuVisible

Source/Editor/Sequencer/Private/SimpleView/SimpleViewUtils.h, строка 51 · prototype

```
bool UE::Sequencer::SimpleView::Utils::IsSimpleViewToolMenuVisible(const TWeakPtr<FSimpleViewTimeline> InWeakTimeline)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094072)

<a id="sym-1094081"></a>

## UE::Sequencer::SimpleView::Utils::GetSimpleViewToolMenuVisibility

Source/Editor/Sequencer/Private/SimpleView/SimpleViewUtils.h, строка 52 · prototype

```
EVisibility UE::Sequencer::SimpleView::Utils::GetSimpleViewToolMenuVisibility(const TWeakPtr<FSimpleViewTimeline> InWeakTimeline)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094073)

<a id="sym-1094082"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeDragOperation::FSimpleViewRetimeDragOperation

Source/Editor/Sequencer/Private/SimpleView/Tools/DragOperations/SimpleViewRetimeDragOperation.cpp, строка 14 · function

```
UE::Sequencer::SimpleView::FSimpleViewRetimeDragOperation::FSimpleViewRetimeDragOperation(const FMouseInputData & InMouseInput,const TRange<FFrameNumber> & InFrameRange,const TRange<double> & InViewRange,const EDragMode InMode,const TArray<FFrameTime> & InInitialAnchorTimes)
```

AST · строки 14–66

```
19 Инициализирует — : FKeyDragOperation(InMouseInput, InFrameRange, InViewRange) , CurrentDragMode(InMode) , AnchorInitialTimes(InInitialAnchorTimes)
23 Если (!Algo::IsSorted(InInitialAnchorTimes))
25   Вызывает ensureMsgf(false, TEXT("Anchor times must be sorted at drag start."))
26   Завершает вызов без значения
29 Объявляет — const int32 AnchorCount = AnchorInitialTimes.Num();
30 Если (!ensure(AnchorCount >= 2))
32   Завершает вызов без значения
35 Объявляет — const TSharedRef<FToolableTimeSliderController> TimeSliderController = InMouseInput.Timeline->GetTimeSliderController();
37 Вызывает ChannelCache.ForEachChannelKey([this, AnchorCount] (FChannelKeyRangeCache<FSimpleViewRetimeToolChannelKeyCache>& InChannelCache , const TViewModelPtr<FChannelModel>& InChannelModel , const int32 InKeyIndex , FSimpleViewRetimeToolChannelKeyCache& InKeyCache) { const FFrameTime OriginalKeyTime = InKeyCache.InitialFrameTime; const int32 UpperIndex = Algo::UpperBound(AnchorInitialTimes, OriginalKeyTime); const int32 LeftAnchorIndex = FMath::Clamp(UpperIndex - 1, 0, AnchorCount - 1); const int32 RightAnchorIndex = FMath::Clamp(UpperIndex, 0, AnchorCount - 1); const FFrameTime LeftAnchorTime = AnchorInitialTimes[LeftAnchorIndex]; const FFrameTime RightAnchorTime = AnchorInitialTimes[RightAnchorIndex]; const FFrameTime Range = RightAnchorTime - LeftAnchorTime; double NewFraction = 0.0; if (Range != FFrameTime(0)) { const FFrameTime Offset = OriginalKeyTime - LeftAnchorTime; NewFraction = Offset.AsDecimal() / Range.AsDecimal(); NewFraction = FMath::Clamp(NewFraction, 0.0, 1.0); } InKeyCache.LeftAnchorIndex = LeftAnchorIndex; InKeyCache.FractionBetweenAnchors = NewFraction; return true; })
```

<a id="sym-1094083"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeDragOperation::FSimpleViewRetimeDragOperation::__anon1da8328f0102

Source/Editor/Sequencer/Private/SimpleView/Tools/DragOperations/SimpleViewRetimeDragOperation.cpp, строка 42 · function

```
UE::Sequencer::SimpleView::FSimpleViewRetimeDragOperation::FSimpleViewRetimeDragOperation::__anon1da8328f0102(FChannelKeyRangeCache<FSimpleViewRetimeToolChannelKeyCache>& InChannelCache , const TViewModelPtr<FChannelModel>& InChannelModel , const int32 InKeyIndex , FSimpleViewRetimeToolChannelKeyCache& InKeyCache)
```

Лямбда AST · строки 42–65

```
37 Захват лямбды — [this, AnchorCount]
43 Объявляет — const FFrameTime OriginalKeyTime = InKeyCache.InitialFrameTime;
44 Объявляет — const int32 UpperIndex = Algo::UpperBound(AnchorInitialTimes, OriginalKeyTime);
45 Объявляет — const int32 LeftAnchorIndex = FMath::Clamp(UpperIndex - 1, 0, AnchorCount - 1);
46 Объявляет — const int32 RightAnchorIndex = FMath::Clamp(UpperIndex, 0, AnchorCount - 1);
48 Объявляет — const FFrameTime LeftAnchorTime = AnchorInitialTimes[LeftAnchorIndex];
49 Объявляет — const FFrameTime RightAnchorTime = AnchorInitialTimes[RightAnchorIndex];
50 Объявляет — const FFrameTime Range = RightAnchorTime - LeftAnchorTime;
52 Объявляет — double NewFraction = 0.0;
54 Если (Range != FFrameTime(0))
56   Объявляет — const FFrameTime Offset = OriginalKeyTime - LeftAnchorTime;
57   Записывает в NewFraction значение Offset.AsDecimal() / Range.AsDecimal()
58   Записывает в NewFraction значение FMath::Clamp(NewFraction, 0.0, 1.0)
61 Записывает в InKeyCache.LeftAnchorIndex значение LeftAnchorIndex
62 Записывает в InKeyCache.FractionBetweenAnchors значение NewFraction
64 Возвращает true
```

<a id="sym-1094084"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeDragOperation::GetCurrentDragMode

Source/Editor/Sequencer/Private/SimpleView/Tools/DragOperations/SimpleViewRetimeDragOperation.cpp, строка 68 · function

```
FSimpleViewRetimeDragOperation::EDragMode UE::Sequencer::SimpleView::FSimpleViewRetimeDragOperation::GetCurrentDragMode() const
```

AST · строки 68–71

```
70 Возвращает CurrentDragMode
```

<a id="sym-1094085"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeDragOperation::IsCurrentDragMode

Source/Editor/Sequencer/Private/SimpleView/Tools/DragOperations/SimpleViewRetimeDragOperation.cpp, строка 73 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeDragOperation::IsCurrentDragMode(const EDragMode InDragMode) const
```

Результат определяет оператор == для левого операнда CurrentDragMode и правого операнда InDragMode.

AST · строки 73–76

```
75 Возвращает CurrentDragMode == InDragMode
```

<a id="sym-1094086"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeDragOperation::GetAnchorStartTimes

Source/Editor/Sequencer/Private/SimpleView/Tools/DragOperations/SimpleViewRetimeDragOperation.cpp, строка 78 · function

```
const TArray<FFrameTime> & UE::Sequencer::SimpleView::FSimpleViewRetimeDragOperation::GetAnchorStartTimes() const
```

Границы Ctags · строки 78–81

```
80 Возвращает AnchorInitialTimes
```

<a id="sym-1094087"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeDragOperation::RecomputeForMove

Source/Editor/Sequencer/Private/SimpleView/Tools/DragOperations/SimpleViewRetimeDragOperation.cpp, строка 83 · function

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeDragOperation::RecomputeForMove(const TSharedRef<FToolableTimeline> & InTimeline,const TArray<FFrameTime> & InInitialAnchorTimes,const TArray<double,TInlineAllocator<16>> & InAnchorInfluences,const FFrameTime & InDeltaTickTime,const bool bInIgnoreAnchorInfluences,const bool bInSnapEnabled)
```

AST · строки 83–118

```
90 Объявляет — const TSharedRef<FToolableTimeSliderController> TimeSliderController = InTimeline->GetTimeSliderController();
91 Объявляет — const FFrameRate TickResolution = TimeSliderController->GetTickResolution();
92 Объявляет — const FFrameRate DisplayRate = TimeSliderController->GetDisplayRate();
94 Объявляет — const int32 ChannelCount = ChannelCache.Num();
98 Объявляет — static constexpr int32 ParallelThreshold = 8;
99 Если (ChannelCount >= ParallelThreshold)
101   Объявляет — FMultiChannelKeyCache<FSimpleViewRetimeToolChannelKeyCache>& ChannelCacheRef = ChannelCache;
103   Вызывает ParallelFor(ChannelCount, [&InDeltaTickTime, &InInitialAnchorTimes, &ChannelCacheRef, &TickResolution, &DisplayRate, &InAnchorInfluences, bInIgnoreAnchorInfluences, bInSnapEnabled] (const int32 InChannelIndex) { RecomputeLastDraggedFrameTimesFromDrag(ChannelCacheRef , InChannelIndex, TickResolution, DisplayRate, InInitialAnchorTimes, InAnchorInfluences, InDeltaTickTime, bInIgnoreAnchorInfluences, bInSnapEnabled); })
110 Иначе
112   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < ChannelCount; ++ChannelIndex)
114     Вызывает RecomputeLastDraggedFrameTimesFromDrag(ChannelCache , ChannelIndex, TickResolution, DisplayRate, InInitialAnchorTimes, InAnchorInfluences, InDeltaTickTime, bInIgnoreAnchorInfluences, bInSnapEnabled)
```

<a id="sym-1094088"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeDragOperation::RecomputeForMove::__anon1da8328f0202

Source/Editor/Sequencer/Private/SimpleView/Tools/DragOperations/SimpleViewRetimeDragOperation.cpp, строка 105 · function

```
UE::Sequencer::SimpleView::FSimpleViewRetimeDragOperation::RecomputeForMove::__anon1da8328f0202(const int32 InChannelIndex)
```

Лямбда AST · строки 105–108

```
103 Захват лямбды — [&InDeltaTickTime, &InInitialAnchorTimes, &ChannelCacheRef, &TickResolution, &DisplayRate, &InAnchorInfluences, bInIgnoreAnchorInfluences, bInSnapEnabled]
106 Вызывает RecomputeLastDraggedFrameTimesFromDrag(ChannelCacheRef , InChannelIndex, TickResolution, DisplayRate, InInitialAnchorTimes, InAnchorInfluences, InDeltaTickTime, bInIgnoreAnchorInfluences, bInSnapEnabled)
```

<a id="sym-1094089"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeDragOperation::RecomputeFromAnchorTimes

Source/Editor/Sequencer/Private/SimpleView/Tools/DragOperations/SimpleViewRetimeDragOperation.cpp, строка 120 · function

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeDragOperation::RecomputeFromAnchorTimes(const TSharedRef<FToolableTimeline> & InTimeline,const TArray<FFrameTime> & InNewAnchorTimes,const bool bInSnapEnabled)
```

AST · строки 120–146

```
124 Если (!Algo::IsSorted(InNewAnchorTimes))
126   Вызывает ensureMsgf(false, TEXT("Anchor times must be sorted before recompute."))
127   Завершает вызов без значения
130 Объявляет — const int32 AnchorCount = InNewAnchorTimes.Num();
131 Если (AnchorCount < 2)
133   Завершает вызов без значения
136 Объявляет — const TSharedRef<FToolableTimeSliderController> TimeSliderController = InTimeline->GetTimeSliderController();
137 Объявляет — const FFrameRate TickResolution = TimeSliderController->GetTickResolution();
138 Объявляет — const FFrameRate DisplayRate = TimeSliderController->GetDisplayRate();
140 Объявляет — const int32 ChannelCount = ChannelCache.Num();
141 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < ChannelCount; ++ChannelIndex)
143   Вызывает RecomputeLastDraggedFrameTimesFromAnchorTimes(ChannelCache , ChannelIndex, TickResolution, DisplayRate, InNewAnchorTimes, bInSnapEnabled)
```

<a id="sym-1094090"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeDragOperation::CanRecomputeChannel

Source/Editor/Sequencer/Private/SimpleView/Tools/DragOperations/SimpleViewRetimeDragOperation.cpp, строка 148 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeDragOperation::CanRecomputeChannel(const FMultiChannelKeyCache<FSimpleViewRetimeToolChannelKeyCache> & InChannelCache,const FFrameRate & InTickResolution,const TArray<FFrameTime> & InAnchorTimes,const int32 InChannelIndex)
```

AST · строки 148–189

```
153 Если (!Algo::IsSorted(InAnchorTimes))
155   Вызывает ensureMsgf(false, TEXT("Anchor times must be sorted before recompute."))
156   Возвращает false
159 Если (!ensure(InChannelCache.ChannelCache.IsValidIndex(InChannelIndex)))
161   Возвращает false
164 Объявляет — const FChannelKeyRangeCache<FSimpleViewRetimeToolChannelKeyCache>& ChannelData = InChannelCache.ChannelCache[InChannelIndex];
165 Объявляет — const TViewModelPtr<FChannelModel> ChannelModel = ChannelData.WeakChannelModel.Pin();
166 Если (!ensure(ChannelModel.IsValid()))
168   Возвращает false
171 Объявляет — const int32 KeyCount = ChannelData.KeyCache.Num();
172 Если (!ensure(KeyCount > 0))
174   Возвращает false
177 Объявляет — const int32 AnchorCount = InAnchorTimes.Num();
178 Если (!ensure(AnchorCount >= 2))
180   Возвращает false
183 Если (InTickResolution.AsInterval() <= 0.0)
185   Возвращает false
188 Возвращает true
```

<a id="sym-1094091"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeDragOperation::RecomputeLastDraggedFrameTimesFromDrag

Source/Editor/Sequencer/Private/SimpleView/Tools/DragOperations/SimpleViewRetimeDragOperation.cpp, строка 191 · function

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeDragOperation::RecomputeLastDraggedFrameTimesFromDrag(FMultiChannelKeyCache<FSimpleViewRetimeToolChannelKeyCache> & InChannelCache,const int32 InChannelIndex,const FFrameRate & InTickResolution,const FFrameRate & InDisplayRate,const TArray<FFrameTime> & InAnchorStartTimes,const TArray<double,TInlineAllocator<16>> & InAnchorInfluences,const FFrameTime & InDeltaTickTime,const bool bInIgnoreAnchorInfluences,const bool bInSnapToFrame)
```

AST · строки 191–258

```
201 Если (!CanRecomputeChannel(InChannelCache, InTickResolution, InAnchorStartTimes, InChannelIndex))
203   Завершает вызов без значения
206 Объявляет — const int32 AnchorCount = InAnchorStartTimes.Num();
207 Объявляет — const int32 AnchorInfluenceCount = InAnchorInfluences.Num();
208 Объявляет — const bool bAllFullInfluenceAnchors = AnchorInfluenceCount == 0;
209 Если (!bAllFullInfluenceAnchors && AnchorInfluenceCount < AnchorCount)
211   Завершает вызов без значения
214 Вызывает InChannelCache.ForEachChannelKey(InChannelIndex, [InAnchorInfluences, &InTickResolution, &InDisplayRate , InDeltaTickTime, bInIgnoreAnchorInfluences, bInSnapToFrame, AnchorCount, bAllFullInfluenceAnchors] (FChannelKeyRangeCache<FSimpleViewRetimeToolChannelKeyCache>& InChannelCache , const TViewModelPtr<FChannelModel>& InChannelModel , const int32 InKeyIndex , FSimpleViewRetimeToolChannelKeyCache& InKeyCache) { const int32 RightAnchorIndex = FMath::Min(InKeyCache.LeftAnchorIndex + 1, AnchorCount - 1); if (!ensureMsgf(InKeyCache.LeftAnchorIndex >= 0 && InKeyCache.LeftAnchorIndex < AnchorCount , TEXT("InKeyCache.LeftAnchorIndex %d out of range [0, %d)."), InKeyCache.LeftAnchorIndex, AnchorCount)) { return false; } if (!ensureMsgf(RightAnchorIndex >= 0 && RightAnchorIndex < AnchorCount , TEXT("RightAnchorIndex %d out of range [0, %d)."), RightAnchorIndex, AnchorCount)) { return false; } const double InfluenceOnKey = bAllFullInfluenceAnchors ? 1.0 : FMath::Lerp(InAnchorInfluences[InKeyCache.LeftAnchorIndex] , InAnchorInfluences[RightAnchorIndex] , InKeyCache.FractionBetweenAnchors); const FFrameTime AppliedDeltaTickTime = bInIgnoreAnchorInfluences ? InDeltaTickTime : FFrameTime::FromDecimal(InDeltaTickTime.AsDecimal() * InfluenceOnKey); FFrameTime NewKeyTime = InKeyCache.InitialFrameTime + AppliedDeltaTickTime; if (bInSnapToFrame) { const FFrameTime DisplayTime = FFrameRate::TransformTime(NewKeyTime, InTickResolution, InDisplayRate); const FFrameNumber SnappedDisplayFrame = DisplayTime.RoundToFrame(); NewKeyTime = FFrameRate::TransformTime(FFrameTime(SnappedDisplayFrame), InDisplayRate, InTickResolution); } InKeyCache.LastDraggedFrameTime = NewKeyTime; return true; })
```

<a id="sym-1094092"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeDragOperation::RecomputeLastDraggedFrameTimesFromDrag::__anon1da8328f0302

Source/Editor/Sequencer/Private/SimpleView/Tools/DragOperations/SimpleViewRetimeDragOperation.cpp, строка 220 · function

```
UE::Sequencer::SimpleView::FSimpleViewRetimeDragOperation::RecomputeLastDraggedFrameTimesFromDrag::__anon1da8328f0302(FChannelKeyRangeCache<FSimpleViewRetimeToolChannelKeyCache>& InChannelCache , const TViewModelPtr<FChannelModel>& InChannelModel , const int32 InKeyIndex , FSimpleViewRetimeToolChannelKeyCache& InKeyCache)
```

Лямбда AST · строки 220–257

```
214 Захват лямбды — [InAnchorInfluences, &InTickResolution, &InDisplayRate , InDeltaTickTime, bInIgnoreAnchorInfluences, bInSnapToFrame, AnchorCount, bAllFullInfluenceAnchors]
221 Объявляет — const int32 RightAnchorIndex = FMath::Min(InKeyCache.LeftAnchorIndex + 1, AnchorCount - 1);
223 Если (!ensureMsgf(InKeyCache.LeftAnchorIndex >= 0 && InKeyCache.LeftAnchorIndex < AnchorCount , TEXT("InKeyCache.LeftAnchorIndex %d out of range [0, %d)."), InKeyCache.LeftAnchorIndex, AnchorCount))
226   Возвращает false
229 Если (!ensureMsgf(RightAnchorIndex >= 0 && RightAnchorIndex < AnchorCount , TEXT("RightAnchorIndex %d out of range [0, %d)."), RightAnchorIndex, AnchorCount))
232   Возвращает false
235 Объявляет — const double InfluenceOnKey = bAllFullInfluenceAnchors ? 1.0 : FMath::Lerp(InAnchorInfluences[InKeyCache.LeftAnchorIndex] , InAnchorInfluences[RightAnchorIndex] , InKeyCache.FractionBetweenAnchors);
241 Объявляет — const FFrameTime AppliedDeltaTickTime = bInIgnoreAnchorInfluences ? InDeltaTickTime : FFrameTime::FromDecimal(InDeltaTickTime.AsDecimal() * InfluenceOnKey);
245 Объявляет — FFrameTime NewKeyTime = InKeyCache.InitialFrameTime + AppliedDeltaTickTime;
247 Если (bInSnapToFrame)
249   Объявляет — const FFrameTime DisplayTime = FFrameRate::TransformTime(NewKeyTime, InTickResolution, InDisplayRate);
250   Объявляет — const FFrameNumber SnappedDisplayFrame = DisplayTime.RoundToFrame();
251   Записывает в NewKeyTime значение FFrameRate::TransformTime(FFrameTime(SnappedDisplayFrame), InDisplayRate, InTickResolution)
254 Записывает в InKeyCache.LastDraggedFrameTime значение NewKeyTime
256 Возвращает true
```

<a id="sym-1094093"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeDragOperation::RecomputeLastDraggedFrameTimesFromAnchorTimes

Source/Editor/Sequencer/Private/SimpleView/Tools/DragOperations/SimpleViewRetimeDragOperation.cpp, строка 260 · function

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeDragOperation::RecomputeLastDraggedFrameTimesFromAnchorTimes(FMultiChannelKeyCache<FSimpleViewRetimeToolChannelKeyCache> & InChannelCache,const int32 InChannelIndex,const FFrameRate & InTickResolution,const FFrameRate & InDisplayRate,const TArray<FFrameTime> & InNewAnchorTimes,const bool bInSnapToFrame)
```

AST · строки 260–315

```
267 Если (!CanRecomputeChannel(InChannelCache, InTickResolution, InNewAnchorTimes, InChannelIndex))
269   Завершает вызов без значения
272 Объявляет — const int32 AnchorCount = InNewAnchorTimes.Num();
274 Вызывает InChannelCache.ForEachChannelKey(InChannelIndex , [&InNewAnchorTimes, &InTickResolution, &InDisplayRate, bInSnapToFrame, AnchorCount] (FChannelKeyRangeCache<FSimpleViewRetimeToolChannelKeyCache>& InChannelCache , const TViewModelPtr<FChannelModel>& InChannelModel , const int32 InKeyIndex , FSimpleViewRetimeToolChannelKeyCache& InKeyCache) { const int32 RightAnchorIndex = FMath::Min(InKeyCache.LeftAnchorIndex + 1, AnchorCount - 1); if (!ensureMsgf(InKeyCache.LeftAnchorIndex >= 0 && InKeyCache.LeftAnchorIndex < AnchorCount , TEXT("InKeyCache.LeftAnchorIndex %d out of range [0, %d).") , InKeyCache.LeftAnchorIndex, AnchorCount)) { return false; } if (!ensureMsgf(RightAnchorIndex >= 0 && RightAnchorIndex < AnchorCount , TEXT("RightAnchorIndex %d out of range [0, %d).") , RightAnchorIndex, AnchorCount)) { return false; } const FFrameTime LeftTime = InNewAnchorTimes[InKeyCache.LeftAnchorIndex]; const FFrameTime RightTime = InNewAnchorTimes[RightAnchorIndex]; const double NewKeyTimeDecimal = FMath::Lerp(LeftTime.AsDecimal(), RightTime.AsDecimal(), InKeyCache.FractionBetweenAnchors); FFrameTime NewKeyTime = FFrameTime::FromDecimal(NewKeyTimeDecimal); if (bInSnapToFrame) { const FFrameTime DisplayTime = FFrameRate::TransformTime(NewKeyTime, InTickResolution, InDisplayRate); const FFrameNumber SnappedDisplayFrame = DisplayTime.RoundToFrame(); NewKeyTime = FFrameRate::TransformTime(FFrameTime(SnappedDisplayFrame), InDisplayRate, InTickResolution); } InKeyCache.LastDraggedFrameTime = NewKeyTime; return true; })
```

<a id="sym-1094094"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeDragOperation::RecomputeLastDraggedFrameTimesFromAnchorTimes::__anon1da8328f0402

Source/Editor/Sequencer/Private/SimpleView/Tools/DragOperations/SimpleViewRetimeDragOperation.cpp, строка 280 · function

```
UE::Sequencer::SimpleView::FSimpleViewRetimeDragOperation::RecomputeLastDraggedFrameTimesFromAnchorTimes::__anon1da8328f0402(FChannelKeyRangeCache<FSimpleViewRetimeToolChannelKeyCache>& InChannelCache , const TViewModelPtr<FChannelModel>& InChannelModel , const int32 InKeyIndex , FSimpleViewRetimeToolChannelKeyCache& InKeyCache)
```

Лямбда AST · строки 280–314

```
275 Захват лямбды — [&InNewAnchorTimes, &InTickResolution, &InDisplayRate, bInSnapToFrame, AnchorCount]
281 Объявляет — const int32 RightAnchorIndex = FMath::Min(InKeyCache.LeftAnchorIndex + 1, AnchorCount - 1);
283 Если (!ensureMsgf(InKeyCache.LeftAnchorIndex >= 0 && InKeyCache.LeftAnchorIndex < AnchorCount , TEXT("InKeyCache.LeftAnchorIndex %d out of range [0, %d).") , InKeyCache.LeftAnchorIndex, AnchorCount))
287   Возвращает false
290 Если (!ensureMsgf(RightAnchorIndex >= 0 && RightAnchorIndex < AnchorCount , TEXT("RightAnchorIndex %d out of range [0, %d).") , RightAnchorIndex, AnchorCount))
294   Возвращает false
297 Объявляет — const FFrameTime LeftTime = InNewAnchorTimes[InKeyCache.LeftAnchorIndex];
298 Объявляет — const FFrameTime RightTime = InNewAnchorTimes[RightAnchorIndex];
300 Объявляет — const double NewKeyTimeDecimal = FMath::Lerp(LeftTime.AsDecimal(), RightTime.AsDecimal(), InKeyCache.FractionBetweenAnchors);
302 Объявляет — FFrameTime NewKeyTime = FFrameTime::FromDecimal(NewKeyTimeDecimal);
304 Если (bInSnapToFrame)
306   Объявляет — const FFrameTime DisplayTime = FFrameRate::TransformTime(NewKeyTime, InTickResolution, InDisplayRate);
307   Объявляет — const FFrameNumber SnappedDisplayFrame = DisplayTime.RoundToFrame();
308   Записывает в NewKeyTime значение FFrameRate::TransformTime(FFrameTime(SnappedDisplayFrame), InDisplayRate, InTickResolution)
311 Записывает в InKeyCache.LastDraggedFrameTime значение NewKeyTime
313 Возвращает true
```

<a id="sym-1094095"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeDragOperation::FSimpleViewRetimeDragOperation

Source/Editor/Sequencer/Private/SimpleView/Tools/DragOperations/SimpleViewRetimeDragOperation.h, строка 48 · prototype

```
UE::Sequencer::SimpleView::FSimpleViewRetimeDragOperation::FSimpleViewRetimeDragOperation(const ToolableTimeline::FMouseInputData & InMouseInput,const TRange<FFrameNumber> & InFrameRange,const TRange<double> & InViewRange,const EDragMode InMode,const TArray<FFrameTime> & InInitialAnchorTimes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1094096"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeDragOperation::GetCurrentDragMode

Source/Editor/Sequencer/Private/SimpleView/Tools/DragOperations/SimpleViewRetimeDragOperation.h, строка 54 · prototype

```
EDragMode UE::Sequencer::SimpleView::FSimpleViewRetimeDragOperation::GetCurrentDragMode() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094084)

<a id="sym-1094097"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeDragOperation::IsCurrentDragMode

Source/Editor/Sequencer/Private/SimpleView/Tools/DragOperations/SimpleViewRetimeDragOperation.h, строка 56 · prototype

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeDragOperation::IsCurrentDragMode(const EDragMode InDragMode) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094085)

<a id="sym-1094098"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeDragOperation::GetAnchorStartTimes

Source/Editor/Sequencer/Private/SimpleView/Tools/DragOperations/SimpleViewRetimeDragOperation.h, строка 58 · prototype

```
const TArray<FFrameTime> & UE::Sequencer::SimpleView::FSimpleViewRetimeDragOperation::GetAnchorStartTimes() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094086)

<a id="sym-1094099"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeDragOperation::RecomputeForMove

Source/Editor/Sequencer/Private/SimpleView/Tools/DragOperations/SimpleViewRetimeDragOperation.h, строка 60 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeDragOperation::RecomputeForMove(const TSharedRef<ToolableTimeline::FToolableTimeline> & InTimeline,const TArray<FFrameTime> & InInitialAnchorTimes,const TArray<double,TInlineAllocator<16>> & InAnchorInfluences,const FFrameTime & InDeltaTickTime,const bool bInIgnoreAnchorInfluences,const bool bInSnapEnabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-1094100"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeDragOperation::RecomputeFromAnchorTimes

Source/Editor/Sequencer/Private/SimpleView/Tools/DragOperations/SimpleViewRetimeDragOperation.h, строка 67 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeDragOperation::RecomputeFromAnchorTimes(const TSharedRef<ToolableTimeline::FToolableTimeline> & InTimeline,const TArray<FFrameTime> & InAnchorStartTimes,const bool bInSnapEnabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-1094101"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeDragOperation::CanRecomputeChannel

Source/Editor/Sequencer/Private/SimpleView/Tools/DragOperations/SimpleViewRetimeDragOperation.h, строка 72 · prototype

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeDragOperation::CanRecomputeChannel(const ToolableTimeline::FMultiChannelKeyCache<FSimpleViewRetimeToolChannelKeyCache> & InChannelCache,const FFrameRate & InTickResolution,const TArray<FFrameTime> & InAnchorTimes,const int32 InChannelIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1094102"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeDragOperation::RecomputeLastDraggedFrameTimesFromDrag

Source/Editor/Sequencer/Private/SimpleView/Tools/DragOperations/SimpleViewRetimeDragOperation.h, строка 77 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeDragOperation::RecomputeLastDraggedFrameTimesFromDrag(ToolableTimeline::FMultiChannelKeyCache<FSimpleViewRetimeToolChannelKeyCache> & InChannelCache,const int32 InChannelIndex,const FFrameRate & InTickResolution,const FFrameRate & InDisplayRate,const TArray<FFrameTime> & InAnchorStartTimes,const TArray<double,TInlineAllocator<16>> & InAnchorInfluences,const FFrameTime & InDeltaTickTime,const bool bInIgnoreAnchorInfluences,const bool bInSnapToFrame)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 114](symbols-1095.md#sym-1094087)

<a id="sym-1094103"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeDragOperation::RecomputeLastDraggedFrameTimesFromAnchorTimes

Source/Editor/Sequencer/Private/SimpleView/Tools/DragOperations/SimpleViewRetimeDragOperation.h, строка 87 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeDragOperation::RecomputeLastDraggedFrameTimesFromAnchorTimes(ToolableTimeline::FMultiChannelKeyCache<FSimpleViewRetimeToolChannelKeyCache> & InChannelCache,const int32 InChannelIndex,const FFrameRate & InTickResolution,const FFrameRate & InDisplayRate,const TArray<FFrameTime> & InNewAnchorTimes,const bool bInSnapToFrame)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 143](symbols-1095.md#sym-1094089)

<a id="sym-1094104"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysToolFactory::GetIdentifier

Source/Editor/Sequencer/Private/SimpleView/Tools/Factories/SimpleViewMoveFrameKeysToolFactory.cpp, строка 16 · function

```
FName UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysToolFactory::GetIdentifier() const
```

AST · строки 16–19

```
18 Возвращает StaticToolId
```

<a id="sym-1094105"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysToolFactory::GetPriority

Source/Editor/Sequencer/Private/SimpleView/Tools/Factories/SimpleViewMoveFrameKeysToolFactory.cpp, строка 21 · function

```
float UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysToolFactory::GetPriority() const
```

AST · строки 21–24

```
23 Возвращает 10.f
```

<a id="sym-1094106"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysToolFactory::WantsToActivate

Source/Editor/Sequencer/Private/SimpleView/Tools/Factories/SimpleViewMoveFrameKeysToolFactory.cpp, строка 26 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysToolFactory::WantsToActivate(const FMouseInputData & InMouseInput,const bool bInMouseHitKeyFrame) const
```

AST · строки 26–32

```
28 Возвращает bInMouseHitKeyFrame && InMouseInput.PointerEvent.GetEffectingButton() == EKeys::LeftMouseButton && !CurveEditor::InputState::IsScrubTimeCommandPressed(FSequencerCommands::Get().ScrubTimeViewport) && FSimpleViewMoveFrameKeysTool::CanMoveSelectedKeysAndMarks(InMouseInput)
```

<a id="sym-1094107"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysToolFactory::CreateTool

Source/Editor/Sequencer/Private/SimpleView/Tools/Factories/SimpleViewMoveFrameKeysToolFactory.cpp, строка 34 · function

```
TSharedRef<FToolableTimelineBaseTool> UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysToolFactory::CreateTool(FToolableTimeline & InTimeline) const
```

AST · строки 34–37

```
36 Возвращает MakeShared<FSimpleViewMoveFrameKeysTool>(InTimeline.AsShared())
```

<a id="sym-1094108"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysToolFactory::GetIdentifier

Source/Editor/Sequencer/Private/SimpleView/Tools/Factories/SimpleViewMoveFrameKeysToolFactory.h, строка 22 · prototype

```
FName UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysToolFactory::GetIdentifier() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094104)

Комментарий исходника

```
~ Begin ToolableTimeline::IToolableTimelineToolFactory
```

<a id="sym-1094109"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysToolFactory::GetPriority

Source/Editor/Sequencer/Private/SimpleView/Tools/Factories/SimpleViewMoveFrameKeysToolFactory.h, строка 23 · prototype

```
float UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysToolFactory::GetPriority() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094105)

<a id="sym-1094110"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysToolFactory::WantsToActivate

Source/Editor/Sequencer/Private/SimpleView/Tools/Factories/SimpleViewMoveFrameKeysToolFactory.h, строка 24 · prototype

```
bool UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysToolFactory::WantsToActivate(const ToolableTimeline::FMouseInputData & InMouseInput,const bool bInMouseHitKeyFrame) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1094111"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysToolFactory::CreateTool

Source/Editor/Sequencer/Private/SimpleView/Tools/Factories/SimpleViewMoveFrameKeysToolFactory.h, строка 25 · prototype

```
TSharedRef<ToolableTimeline::FToolableTimelineBaseTool> UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysToolFactory::CreateTool(ToolableTimeline::FToolableTimeline & InTimeline) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1094112"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolFactory::GetIdentifier

Source/Editor/Sequencer/Private/SimpleView/Tools/Factories/SimpleViewRetimeToolFactory.cpp, строка 14 · function

```
FName UE::Sequencer::SimpleView::FSimpleViewRetimeToolFactory::GetIdentifier() const
```

AST · строки 14–17

```
16 Возвращает StaticToolId
```

<a id="sym-1094113"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolFactory::GetPriority

Source/Editor/Sequencer/Private/SimpleView/Tools/Factories/SimpleViewRetimeToolFactory.cpp, строка 19 · function

```
float UE::Sequencer::SimpleView::FSimpleViewRetimeToolFactory::GetPriority() const
```

AST · строки 19–22

```
21 Возвращает 20.f
```

<a id="sym-1094114"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolFactory::WantsToActivate

Source/Editor/Sequencer/Private/SimpleView/Tools/Factories/SimpleViewRetimeToolFactory.cpp, строка 24 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeToolFactory::WantsToActivate(const FMouseInputData & InMouseInput,const bool bInMouseHitKeyFrame) const
```

AST · строки 24–28

```
26 Возвращает InMouseInput.PointerEvent.GetEffectingButton() == EKeys::LeftMouseButton && InMouseInput.PointerEvent.IsShiftDown()
```

<a id="sym-1094115"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolFactory::WantsToActivateOnDoubleClick

Source/Editor/Sequencer/Private/SimpleView/Tools/Factories/SimpleViewRetimeToolFactory.cpp, строка 30 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeToolFactory::WantsToActivateOnDoubleClick(const FMouseInputData & InMouseInput,const bool bInMouseHitKeyFrame) const
```

AST · строки 30–33

```
32 Возвращает InMouseInput.PointerEvent.GetEffectingButton() == EKeys::LeftMouseButton
```

<a id="sym-1094116"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolFactory::CreateTool

Source/Editor/Sequencer/Private/SimpleView/Tools/Factories/SimpleViewRetimeToolFactory.cpp, строка 35 · function

```
TSharedRef<FToolableTimelineBaseTool> UE::Sequencer::SimpleView::FSimpleViewRetimeToolFactory::CreateTool(FToolableTimeline & InTimeline) const
```

AST · строки 35–38

```
37 Возвращает MakeShared<FSimpleViewRetimeTool>(InTimeline.AsShared())
```

<a id="sym-1094117"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolFactory::GetIdentifier

Source/Editor/Sequencer/Private/SimpleView/Tools/Factories/SimpleViewRetimeToolFactory.h, строка 23 · prototype

```
FName UE::Sequencer::SimpleView::FSimpleViewRetimeToolFactory::GetIdentifier() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094112)

Комментарий исходника

```
~ Begin ToolableTimeline::IToolableTimelineToolFactory
```

<a id="sym-1094118"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolFactory::GetPriority

Source/Editor/Sequencer/Private/SimpleView/Tools/Factories/SimpleViewRetimeToolFactory.h, строка 24 · prototype

```
float UE::Sequencer::SimpleView::FSimpleViewRetimeToolFactory::GetPriority() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094113)

<a id="sym-1094119"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolFactory::RequiresDragThresholdToActivate

Source/Editor/Sequencer/Private/SimpleView/Tools/Factories/SimpleViewRetimeToolFactory.h, строка 25 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeToolFactory::RequiresDragThresholdToActivate() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–25

```
25 Возвращает true
```

<a id="sym-1094120"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolFactory::WantsToActivate

Source/Editor/Sequencer/Private/SimpleView/Tools/Factories/SimpleViewRetimeToolFactory.h, строка 26 · prototype

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeToolFactory::WantsToActivate(const ToolableTimeline::FMouseInputData & InMouseInput,const bool bInMouseHitKeyFrame) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1094121"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolFactory::WantsToActivateOnDoubleClick

Source/Editor/Sequencer/Private/SimpleView/Tools/Factories/SimpleViewRetimeToolFactory.h, строка 27 · prototype

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeToolFactory::WantsToActivateOnDoubleClick(const ToolableTimeline::FMouseInputData & InMouseInput,const bool bInMouseHitKeyFrame) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1094122"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolFactory::CreateTool

Source/Editor/Sequencer/Private/SimpleView/Tools/Factories/SimpleViewRetimeToolFactory.h, строка 28 · prototype

```
TSharedRef<ToolableTimeline::FToolableTimelineBaseTool> UE::Sequencer::SimpleView::FSimpleViewRetimeToolFactory::CreateTool(ToolableTimeline::FToolableTimeline & InTimeline) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1094123"></a>

## UE::Sequencer::SimpleView::RemoveDuplicateKeysForMovedKeys

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.cpp, строка 35 · function

```
bool UE::Sequencer::SimpleView::RemoveDuplicateKeysForMovedKeys(FMultiChannelKeyCache<FChannelKeyCache> & InChannelCache)
```

AST · строки 35–129

```
37 Объявляет — TMap<TViewModelPtr<FChannelModel>, TArray<FKeyHandle>> ChannelToMovedKeyHandles;
39 Вызывает InChannelCache.ForEachChannelKey([&ChannelToMovedKeyHandles](FChannelKeyRangeCache<FChannelKeyCache>& , const TViewModelPtr<FChannelModel>& InChannelModel , const int32 , const FChannelKeyCache& InKeyCache) { FMovieSceneChannel* const Channel = InChannelModel.IsValid() ? InChannelModel->GetChannel() : nullptr; if (!Channel || Channel->GetIndex(InKeyCache.Handle) == INDEX_NONE) { return true; } ChannelToMovedKeyHandles.FindOrAdd(InChannelModel).AddUnique(InKeyCache.Handle); return true; })
54 Объявляет — bool bRemovedDuplicateKeys = false;
56 Перебор — for (const TPair<TViewModelPtr<FChannelModel>, TArray<FKeyHandle>>& ChannelToMovedKeys : ChannelToMovedKeyHandles)
58   Если (!ChannelToMovedKeys.Key.IsValid() || ChannelToMovedKeys.Value.IsEmpty())
60     Переходит к следующей итерации — continue;
63   Объявляет — UMovieSceneSection* const Section = ChannelToMovedKeys.Key->GetSection();
64   Объявляет — FMovieSceneChannel* const Channel = ChannelToMovedKeys.Key->GetChannel();
65   Если (!Section || Section->IsReadOnly() || !Channel)
67     Переходит к следующей итерации — continue;
70   Объявляет — TArray<FFrameNumber> CheckedKeyTimes;
71   Объявляет — TArray<FKeyHandle> HandlesToRemove;
73   Перебор — for (const FKeyHandle MovedHandle : ChannelToMovedKeys.Value)
75     Если (Channel->GetIndex(MovedHandle) == INDEX_NONE)
77       Переходит к следующей итерации — continue;
80     Объявляет — FFrameNumber KeyTime;
81     Вызывает Channel->GetKeyTime(MovedHandle, KeyTime)
82     Если (CheckedKeyTimes.Contains(KeyTime))
84       Переходит к следующей итерации — continue;
87     Вызывает CheckedKeyTimes.Add(KeyTime)
89     Объявляет — TArray<FFrameNumber> OutKeyTimes;
90     Объявляет — TArray<FKeyHandle> OutKeyHandles;
91     Вызывает Channel->GetKeys(TRange<FFrameNumber>(KeyTime, KeyTime), &OutKeyTimes, &OutKeyHandles)
92     Если (OutKeyHandles.Num() <= 1)
94       Переходит к следующей итерации — continue;
97     Объявляет — FKeyHandle KeyHandleToKeep = OutKeyHandles[0];
99     Перебор — for (const FKeyHandle CandidateHandle : ChannelToMovedKeys.Value)
101       Если (OutKeyHandles.Contains(CandidateHandle))
103         Записывает в KeyHandleToKeep значение CandidateHandle
104         Выходит из ближайшего цикла или switch — break;
108     Перебор — for (const FKeyHandle Handle : OutKeyHandles)
110       Если (Handle != KeyHandleToKeep)
112         Вызывает HandlesToRemove.AddUnique(Handle)
117   Если (HandlesToRemove.IsEmpty())
119     Переходит к следующей итерации — continue;
122   Вызывает Section->Modify()
123   Вызывает Channel->DeleteKeys(HandlesToRemove)
125   Записывает в bRemovedDuplicateKeys значение true
128 Возвращает bRemovedDuplicateKeys
```

<a id="sym-1094124"></a>

## UE::Sequencer::SimpleView::RemoveDuplicateKeysForMovedKeys::__anon3378f1a50102

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.cpp, строка 43 · function

```
UE::Sequencer::SimpleView::RemoveDuplicateKeysForMovedKeys::__anon3378f1a50102(FChannelKeyRangeCache<FChannelKeyCache>& , const TViewModelPtr<FChannelModel>& InChannelModel , const int32 , const FChannelKeyCache& InKeyCache)
```

Лямбда AST · строки 43–52

```
39 Захват лямбды — [&ChannelToMovedKeyHandles]
44 Объявляет — FMovieSceneChannel* const Channel = InChannelModel.IsValid() ? InChannelModel->GetChannel() : nullptr;
45 Если (!Channel || Channel->GetIndex(InKeyCache.Handle) == INDEX_NONE)
47   Возвращает true
50 Вызывает ChannelToMovedKeyHandles.FindOrAdd(InChannelModel).AddUnique(InKeyCache.Handle)
51 Возвращает true
```

<a id="sym-1094125"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::FSimpleViewMoveFrameKeysTool

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.cpp, строка 131 · function

```
UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::FSimpleViewMoveFrameKeysTool(const TSharedRef<FToolableTimeline> & InTimeline)
```

AST · строки 131–134

```
132 Инициализирует — : FToolableTimelineBaseTool(InTimeline)
133 Пустое тело функции.
```

<a id="sym-1094126"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::GetIdentifier

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.cpp, строка 136 · function

```
FName UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::GetIdentifier() const
```

AST · строки 136–139

```
138 Возвращает FSimpleViewMoveFrameKeysToolFactory::StaticToolId
```

<a id="sym-1094127"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::GetLabel

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.cpp, строка 141 · function

```
FText UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::GetLabel() const
```

Возвращает результат LOCTEXT с аргументами "MoveKeysLabel", "Move Keys". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает LOCTEXT("MoveKeysLabel", "Move Keys")
```

<a id="sym-1094128"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::GetDescription

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.cpp, строка 146 · function

```
FText UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::GetDescription() const
```

Возвращает результат LOCTEXT с аргументами "MoveKeysDescription", "Move all keys being hovered". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–149

```
148 Возвращает LOCTEXT("MoveKeysDescription", "Move all keys being hovered")
```

<a id="sym-1094129"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::CanMoveSelectedKeysAndMarks

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.cpp, строка 151 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::CanMoveSelectedKeysAndMarks(const FMouseInputData & InMouseInput)
```

AST · строки 151–169

```
153 Объявляет — bool bCanMoveSelectedKeys = !ToolableTimeline::Utils::ShouldUseControlModifierToMoveKeys() || InMouseInput.PointerEvent.IsControlDown();
156 Если (!bCanMoveSelectedKeys)
158   Если (const TSharedPtr<FSequencer> Sequencer = InMouseInput.Timeline->GetSequencer())
160     Объявляет — TSet<FSequencerSelectedKey> SelectedKeys = InMouseInput.Timeline->GetKeySelection().GetSelectedKeys();
161     Вызывает FSequencerSelectedKey::AppendKeySelection(SelectedKeys, Sequencer->GetSelection().KeySelection)
163     Записывает в bCanMoveSelectedKeys значение !SelectedKeys.IsEmpty() && !Sequencer->GetSelection().MarkedFrames.GetSelected().IsEmpty()
168 Возвращает bCanMoveSelectedKeys
```

<a id="sym-1094130"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::BindCommands

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.cpp, строка 171 · function

```
void UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::BindCommands(const TSharedRef<FUICommandList> & InCommandBindings)
```

AST · строки 171–173

```
172 Пустое тело функции.
```

<a id="sym-1094131"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::UnbindCommands

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.cpp, строка 175 · function

```
void UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::UnbindCommands(const TSharedRef<FUICommandList> & InCommandBindings)
```

AST · строки 175–177

```
176 Пустое тело функции.
```

<a id="sym-1094132"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::NotifyToolActivated

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.cpp, строка 179 · function

```
void UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::NotifyToolActivated(const FMouseInputData & InMouseInput,const FFrameTime & InInputTickTime)
```

AST · строки 179–181

```
180 Пустое тело функции.
```

<a id="sym-1094133"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::NotifyToolDeactivated

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.cpp, строка 183 · function

```
void UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::NotifyToolDeactivated()
```

Передаёт управление StopDragIfPossible с аргументами /*bInCommit*/false. Сам вызов записан как отдельная инструкция.

AST · строки 183–186

```
185 Вызывает StopDragIfPossible(/*bInCommit*/false)
```

<a id="sym-1094134"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::WantsInputPrepass

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.cpp, строка 188 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::WantsInputPrepass(const FMouseInputData & InMouseInput) const
```

AST · строки 188–194

```
190 Возвращает CanMoveSelectedKeysAndMarks(InMouseInput) && !CurveEditor::InputState::IsScrubTimeCommandPressed(FSequencerCommands::Get().ScrubTimeViewport) && (InMouseInput.PointerEvent.GetEffectingButton() == EKeys::LeftMouseButton || InMouseInput.PointerEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
```

<a id="sym-1094135"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::Paint

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.cpp, строка 196 · function

```
int32 UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::Paint(FMouseDrawInputData & MouseDrawInput) const
```

AST · строки 196–214

```
198 Если (!MouseDownOp.IsSet() || !MouseDownOp->HasDragOp() || !MouseDownOp->HasCachedKeys())
202   Возвращает MouseDrawInput.LayerId
205 Объявляет — const TRange<FFrameNumber> ToolRange = GetToolRange();
208 Записывает в MouseDrawInput.LayerId значение DrawFrameMovementIndicator(MouseDrawInput , ToolRange.GetLowerBoundValue() , ToolRange.GetUpperBoundValue() , MouseDrawInput.Timeline->GetTimelineSettings().Settings.ToolHandleColor)
213 Возвращает MouseDrawInput.IncrementDrawLayer().LayerId
```

<a id="sym-1094136"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::GetToolRange

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.cpp, строка 216 · function

```
TRange<FFrameNumber> UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::GetToolRange() const
```

AST · строки 216–226

```
218 Объявляет — FFrameTime StartTick;
219 Объявляет — FFrameTime EndExclusiveTick;
220 Если (!CalculateKeyBoundsTickSpan(StartTick, EndExclusiveTick))
222   Возвращает TRange<FFrameNumber>::Empty()
225 Возвращает TRange<FFrameNumber>(StartTick.FloorToFrame(), EndExclusiveTick.CeilToFrame())
```

<a id="sym-1094137"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::GetDragIndicatorTickRange

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.cpp, строка 228 · function

```
TRange<FFrameTime> UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::GetDragIndicatorTickRange(const FMouseInputData & InMouseInput) const
```

AST · строки 228–269

```
230 Если (!IsDragging())
232   Возвращает TRange<FFrameTime>()
235 Объявляет — int32 DraggedKeyCount = 0;
236 Объявляет — FFrameTime SingleDraggedKeyTickTime;
238 Вызывает MouseDownOp->GetChannelCache().ForEachChannelKey([&DraggedKeyCount, &SingleDraggedKeyTickTime] (const FChannelKeyRangeCache<FChannelKeyCache>& InChannelCache , const TViewModelPtr<FChannelModel>& InChannelModel , const int32 InKeyIndex , const FChannelKeyCache& InKeyCache) { ++DraggedKeyCount; SingleDraggedKeyTickTime = InKeyCache.LastDraggedFrameTime; return DraggedKeyCount < 2; })
250 Если (DraggedKeyCount == 1)
252   Возвращает TRange<FFrameTime>( TRangeBound<FFrameTime>::Inclusive(SingleDraggedKeyTickTime), TRangeBound<FFrameTime>::Inclusive(SingleDraggedKeyTickTime) )
258 Объявляет — const TSharedRef<FToolableTimeSliderController> TimeSliderController = GetTimelineChecked()->GetTimeSliderController();
259 Объявляет — const FFrameRate TickResolution = TimeSliderController->GetTickResolution();
260 Объявляет — const FFrameRate DisplayRate = TimeSliderController->GetDisplayRate();
262 Объявляет — const FFrameTime StartTickTime = MouseDownOp->GetInitialDisplayFrameTickRange().GetLowerBoundValue();
263 Объявляет — const FFrameTime EndTickTime = MouseDownOp->ComputeDraggedTickTime(TickResolution, DisplayRate, /*bInSnapToDisplayFrame=*/false);
265 Возвращает TRange<FFrameTime>( TRangeBound<FFrameTime>::Inclusive(StartTickTime), TRangeBound<FFrameTime>::Inclusive(EndTickTime) )
```

<a id="sym-1094138"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::GetDragIndicatorTickRange::__anon3378f1a50202

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.cpp, строка 243 · function

```
UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::GetDragIndicatorTickRange::__anon3378f1a50202(const FChannelKeyRangeCache<FChannelKeyCache>& InChannelCache , const TViewModelPtr<FChannelModel>& InChannelModel , const int32 InKeyIndex , const FChannelKeyCache& InKeyCache)
```

Лямбда AST · строки 243–248

```
238 Захват лямбды — [&DraggedKeyCount, &SingleDraggedKeyTickTime]
244 Операция — ++DraggedKeyCount
245 Записывает в SingleDraggedKeyTickTime значение InKeyCache.LastDraggedFrameTime
247 Возвращает DraggedKeyCount < 2
```

<a id="sym-1094139"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::IsDragging

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.cpp, строка 271 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::IsDragging() const
```

AST · строки 271–276

```
273 Возвращает MouseDownOp.IsSet() && MouseDownOp->HasDragOp() && !MouseDownOp->GetAccumulatedLocalDelta().IsNearlyZero()
```

<a id="sym-1094140"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::HasHoverHit

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.cpp, строка 278 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::HasHoverHit() const
```

AST · строки 278–281

```
280 Возвращает GetTimelineKeySelection().HasAnyHoveredKeys()
```

<a id="sym-1094141"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::OnCursorQuery

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.cpp, строка 283 · function

```
FCursorReply UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::OnCursorQuery(const SWidget & OwnerWidget,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent) const
```

AST · строки 283–294

```
286 Если (!MouseDownOp.IsSet() || !MouseDownOp->IsDragging() || !MouseDownOp->HasCachedKeys())
290   Возвращает FCursorReply::Unhandled()
293 Возвращает FCursorReply::Cursor(EMouseCursor::ResizeLeftRight)
```

<a id="sym-1094142"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::OnMouseButtonDown

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.cpp, строка 296 · function

```
FReply UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::OnMouseButtonDown(SWidget & OwnerWidget,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 296–358

```
299 Если (InPointerEvent.GetEffectingButton() != EKeys::LeftMouseButton)
301   Возвращает FReply::Unhandled()
304 Если (CurveEditor::InputState::IsScrubTimeCommandPressed(FSequencerCommands::Get().ScrubTimeViewport))
306   Возвращает FReply::Unhandled()
309 Объявляет — const FMouseInputData MouseInput(GetTimelineChecked(), InGeometry, InPointerEvent);
310 Объявляет — const TSharedRef<FToolableTimeSliderController> TimeSliderController = MouseInput.Timeline->GetTimeSliderController();
312 Объявляет — TSet<FSequencerSelectedKey> HoveredKeysAtMouse;
313 Вызывает TimeSliderController->GetKeysUnderMouse(MouseInput, MouseInput.PointerEvent.GetScreenSpacePosition(), HoveredKeysAtMouse)
315 Если (HoveredKeysAtMouse.IsEmpty())
317   Возвращает FReply::Unhandled()
320 Объявляет — FToolableTimelineKeySelection& KeySelection = MouseInput.Timeline->GetKeySelection();
321 Объявляет — TSet<int32> SelectedMarkedFrames;
322 Объявляет — TSet<FSequencerSelectedKey> SelectedKeys = KeySelection.GetSelectedKeys();
323 Если (const TSharedPtr<FSequencer> Sequencer = MouseInput.Timeline->GetSequencer())
325   Записывает в SelectedMarkedFrames значение Sequencer->GetSelection().MarkedFrames.GetSelected()
326   Вызывает FSequencerSelectedKey::AppendKeySelection(SelectedKeys, Sequencer->GetSelection().KeySelection)
329 Объявляет — const bool bClickedAlreadySelectedKey = !SelectedKeys.IsEmpty() && HoveredKeysAtMouse.Intersect(SelectedKeys).Num() > 0;
331 Объявляет — const bool bHasSelectedKeysAndMarks = !SelectedKeys.IsEmpty() && !SelectedMarkedFrames.IsEmpty();
332 Объявляет — const bool bShouldDragCurrentSelection = bClickedAlreadySelectedKey && (bHasSelectedKeysAndMarks || !ToolableTimeline::Utils::ShouldUseControlModifierToMoveKeys() || InPointerEvent.IsControlDown());
337 Объявляет — TSet<FSequencerSelectedKey> KeysToDrag = HoveredKeysAtMouse;
341 Если (bShouldDragCurrentSelection)
343   Записывает в KeysToDrag значение SelectedKeys
345 Иначе
348   Вызывает KeySelection.SelectKeys(HoveredKeysAtMouse, InPointerEvent.IsShiftDown())
349   Вызывает SelectedMarkedFrames.Reset()
352 Вызывает MouseDownOp.Emplace(MouseInput, KeysToDrag, SelectedMarkedFrames, TimeSliderController->GetViewRange())
354 Возвращает FReply::Handled() .CaptureMouse(OwnerWidget.AsShared()) .UseHighPrecisionMouseMovement(OwnerWidget.AsShared()) .PreventThrottling()
```

<a id="sym-1094143"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::OnMouseMove

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.cpp, строка 360 · function

```
FReply UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::OnMouseMove(SWidget & OwnerWidget,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 360–383

```
363 Объявляет — const FMouseInputData MouseInput(GetTimelineChecked(), InGeometry, InPointerEvent);
365 Если (MouseDownOp.IsSet())
367   Вызывает MouseDownOp->UpdateDrag(MouseInput)
369   Если (!ActiveTransaction.IsValid())
371     Вызывает OnDragStart(MouseInput)
374   Вызывает OnDrag(MouseInput)
376   Возвращает FReply::Handled() .CaptureMouse(OwnerWidget.AsShared()) .UseHighPrecisionMouseMovement(OwnerWidget.AsShared()) .PreventThrottling()
382 Возвращает FReply::Unhandled()
```

<a id="sym-1094144"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::OnMouseButtonUp

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.cpp, строка 385 · function

```
FReply UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::OnMouseButtonUp(SWidget & OwnerWidget,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 385–410

```
388 Если (!MouseDownOp.IsSet())
390   Возвращает FReply::Unhandled()
393 Объявляет — const FVector2D AccumulatedDelta = MouseDownOp->GetAccumulatedLocalDelta();
394 Объявляет — const bool bDidActuallyDrag = !FMath::IsNearlyZero(AccumulatedDelta.X) || !FMath::IsNearlyZero(AccumulatedDelta.Y);
396 Если (bDidActuallyDrag)
398   Вызывает OnDragEnd()
400 Иначе
402   Вызывает MouseDownOp->ResetDrag()
403   Вызывает MouseDownOp.Reset()
404   Вызывает UpdateKeyTimeThrottle.Reset()
406   Вызывает RequestClose()
409 Возвращает FReply::Handled().ReleaseMouseCapture()
```

<a id="sym-1094145"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::OnFocusLost

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.cpp, строка 412 · function

```
void UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::OnFocusLost(SWidget & OwnerWidget,const FFocusEvent & InFocusEvent)
```

AST · строки 412–419

```
416 Вызывает StopDragIfPossible(/*bInCommit*/false)
418 Вызывает RequestClose()
```

<a id="sym-1094146"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::OnDragStart

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.cpp, строка 421 · function

```
void UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::OnDragStart(const FMouseInputData & InMouseInput)
```

AST · строки 421–425

```
423 Записывает в ActiveTransaction значение MakeUnique<FScopedTransaction>(TEXT("MoveKeys") , LOCTEXT("MoveKeysTransaction", "Move Key(s)"), nullptr)
```

<a id="sym-1094147"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::OnDrag

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.cpp, строка 427 · function

```
void UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::OnDrag(const FMouseInputData & InMouseInput)
```

AST · строки 427–442

```
429 Если (!ensure(MouseDownOp.IsSet()))
431   Завершает вызов без значения
434 Объявляет — const TSharedRef<FToolableTimeline> Timeline = GetTimelineChecked();
436 Объявляет — const FFrameTime DeltaTickTime = MouseDownOp->DragPixelsToTickFrameTime(InMouseInput);
438 Вызывает MouseDownOp->GetChannelCache().RecomputeForDrag(Timeline, DeltaTickTime)
439 Вызывает MouseDownOp->UpdateMarkedFramesFromKeyDrag(Timeline, DeltaTickTime)
441 Вызывает ApplyDragResultsIfThrottleOpen(Timeline, /*bInForceApply=*/false)
```

<a id="sym-1094148"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::OnDragEnd

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.cpp, строка 444 · function

```
void UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::OnDragEnd(const bool bInCommit)
```

AST · строки 444–486

```
446 Объявляет — const TSharedRef<FToolableTimeline> Timeline = GetTimelineChecked();
449 Если (MouseDownOp.IsSet())
451   Если (bInCommit)
457     Вызывает UpdateKeyTimeThrottle.NotifyActivity()
458     Вызывает UpdateKeyTimes(Timeline, /*bInNotifyMovieSceneDataChanged=*/false)
460     Вызывает RemoveDuplicateKeysForMovedKeys(MouseDownOp->GetChannelCache())
462     Если (const TSharedPtr<FSequencer> Sequencer = Timeline->GetSequencer())
464       Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
467     Вызывает MouseDownOp->SortMarkedFrames(Timeline)
469   Иначе
471     Вызывает MouseDownOp->RestoreInitialKeyAndMarkTimes(Timeline)
475 Вызывает UpdateKeyTimeThrottle.Reset()
477 Вызывает ActiveTransaction.Reset()
479 Если (MouseDownOp.IsSet())
481   Вызывает MouseDownOp->ResetDrag()
483 Вызывает MouseDownOp.Reset()
485 Вызывает RequestClose()
```

<a id="sym-1094149"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::StopDragIfPossible

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.cpp, строка 488 · function

```
void UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::StopDragIfPossible(const bool bInCommit)
```

AST · строки 488–508

```
490 Если (!MouseDownOp.IsSet())
492   Вызывает UpdateKeyTimeThrottle.Reset()
493   Вызывает ActiveTransaction.Reset()
494   Завершает вызов без значения
497 Если (MouseDownOp->HasDragOp())
499   Вызывает OnDragEnd(bInCommit)
501 Иначе
503   Вызывает MouseDownOp->ResetDrag()
504   Вызывает MouseDownOp.Reset()
505   Вызывает UpdateKeyTimeThrottle.Reset()
506   Вызывает ActiveTransaction.Reset()
```

<a id="sym-1094150"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::DrawFrameMovementIndicator

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.cpp, строка 510 · function

```
int32 UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::DrawFrameMovementIndicator(FMouseDrawInputData & MouseDrawInput,const FFrameTime & InStartTick,const FFrameTime & InEndExclusiveTick,const FLinearColor & InIndicatorColor) const
```

AST · строки 510–594

```
515 Объявляет — static const FVector2f IndicatorSize = FVector2f(10.f, 18.f);
516 Объявляет — static constexpr double IndicatorPad = 1.f;
517 Объявляет — static constexpr float FrameOutlineThickness = 2.f;
519 Если (InEndExclusiveTick <= InStartTick)
521   Возвращает MouseDrawInput.LayerId
524 Объявляет — const TSharedRef<FToolableTimeline> Timeline = GetTimelineChecked();
525 Объявляет — const TSharedRef<FToolableTimeSliderController> TimeSliderController = Timeline->GetTimeSliderController();
526 Объявляет — const FFrameRate TickResolution = TimeSliderController->GetTickResolution();
528 Объявляет — FVector2f FrameAreaSize;
529 Объявляет — FVector2f FrameAreaPosition;
530 Вызывает Drawing::GetFrameAreaGeometry(MouseDrawInput, 0.f, FrameAreaSize, FrameAreaPosition)
532 Объявляет — float IndicatorOffsetY = FrameAreaPosition.Y + (FrameAreaSize.Y * .5f) - (IndicatorSize.Y * .5f);
534 Объявляет — const double FrameStartSeconds = TickResolution.AsSeconds(InStartTick);
535 Объявляет — const double FrameEndSeconds = TickResolution.AsSeconds(InEndExclusiveTick);
537 Объявляет — const float FrameStartPx = MouseDrawInput.RangeToScreen.InputToLocalX(FrameStartSeconds);
538 Объявляет — const float FrameEndPx = MouseDrawInput.RangeToScreen.InputToLocalX(FrameEndSeconds);
540 Объявляет — const FVector2f LeftOffset(FrameStartPx - (IndicatorSize.X + IndicatorPad), IndicatorOffsetY);
541 Объявляет — const FVector2f RightOffset(FrameEndPx + IndicatorPad, IndicatorOffsetY);
543 Объявляет — const FPaintGeometry LeftIndicatorGeometry = MouseDrawInput.Geometry.ToPaintGeometry( IndicatorSize, FSlateLayoutTransform(LeftOffset), FSlateRenderTransform(FScale2f(-1.f, 1.f)) );
548 Объявляет — const FPaintGeometry RightIndicatorGeometry = MouseDrawInput.Geometry.ToPaintGeometry( IndicatorSize, FSlateLayoutTransform(RightOffset) );
553 Вызывает FSlateDrawElement::MakeBox( MouseDrawInput.DrawElements, MouseDrawInput.IncrementDrawLayer().LayerId, LeftIndicatorGeometry, FAppStyle::GetBrush(TEXT("TreeArrow_Collapsed")), MouseDrawInput.DrawEffects, InIndicatorColor )
562 Вызывает FSlateDrawElement::MakeBox( MouseDrawInput.DrawElements, MouseDrawInput.LayerId, RightIndicatorGeometry, FAppStyle::GetBrush(TEXT("TreeArrow_Collapsed")), MouseDrawInput.DrawEffects, InIndicatorColor )
572 Объявляет — const FVector2f RectangleStart(FrameStartPx, FrameAreaPosition.Y);
573 Объявляет — const FVector2f RectangleSize(FrameEndPx - FrameStartPx, FrameAreaSize.Y);
575 Объявляет — TArray<FVector2f> RectanglePoints;
576 Вызывает RectanglePoints.Add(RectangleStart)
577 Вызывает RectanglePoints.Add(RectangleStart + FVector2f(RectangleSize.X, 0.f))
578 Вызывает RectanglePoints.Add(RectangleStart + RectangleSize)
579 Вызывает RectanglePoints.Add(RectangleStart + FVector2f(0.f, RectangleSize.Y))
580 Вызывает RectanglePoints.Add(RectangleStart)
582 Вызывает FSlateDrawElement::MakeLines( MouseDrawInput.DrawElements, MouseDrawInput.IncrementDrawLayer().LayerId, MouseDrawInput.Geometry.ToPaintGeometry(), RectanglePoints, MouseDrawInput.DrawEffects, InIndicatorColor, true, FrameOutlineThickness )
593 Возвращает MouseDrawInput.IncrementDrawLayer().LayerId
```

<a id="sym-1094151"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::UpdateKeyTimes

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.cpp, строка 596 · function

```
void UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::UpdateKeyTimes(const TSharedRef<FToolableTimeline> & InTimeline,const bool bInNotifyMovieSceneDataChanged)
```

AST · строки 596–606

```
598 Если (!MouseDownOp.IsSet() || !MouseDownOp->HasDragOp() || !MouseDownOp->HasCachedKeys())
602   Завершает вызов без значения
605 Вызывает MouseDownOp->GetChannelCache().ApplyKeyTimes(InTimeline, bInNotifyMovieSceneDataChanged)
```

<a id="sym-1094152"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::ApplyDragResultsIfThrottleOpen

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.cpp, строка 608 · function

```
void UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::ApplyDragResultsIfThrottleOpen(const TSharedRef<FToolableTimeline> & InTimeline,const bool bInForceApply)
```

AST · строки 608–621

```
611 Если (InTimeline->GetTimelineSettings().Settings.bUseThrottledUpdates && !bInForceApply && !UpdateKeyTimeThrottle.ShouldApply())
615   Завершает вызов без значения
618 Вызывает UpdateKeyTimeThrottle.NotifyActivity()
620 Вызывает UpdateKeyTimes(InTimeline, /*bInNotifyMovieSceneDataChanged=*/bInForceApply)
```

<a id="sym-1094153"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::CalculateKeyBoundsTickSpan

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.cpp, строка 623 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::CalculateKeyBoundsTickSpan(FFrameTime & OutStartTick,FFrameTime & OutEndExclusiveTick) const
```

AST · строки 623–685

```
625 Если (!MouseDownOp.IsSet() || !MouseDownOp->HasCachedKeys())
627   Возвращает false
630 Объявляет — const TSharedRef<FToolableTimeline> Timeline = GetTimelineChecked();
631 Объявляет — const TSharedRef<FToolableTimeSliderController> TimeSliderController = Timeline->GetTimeSliderController();
633 Объявляет — const FFrameRate TickResolution = TimeSliderController->GetTickResolution();
634 Объявляет — const FFrameRate DisplayRate = TimeSliderController->GetDisplayRate();
636 Объявляет — bool bFoundKey = false;
638 Объявляет — FFrameTime MinTickTime;
639 Объявляет — FFrameTime MaxTickTime;
641 Вызывает MouseDownOp->GetChannelCache().ForEachChannelKey([this, &bFoundKey, &MinTickTime, &MaxTickTime] (FChannelKeyRangeCache<FChannelKeyCache>& InChannelCache, const TViewModelPtr<FChannelModel>& InChannelModel, const int32 InKeyIndex, FChannelKeyCache& InKeyCache) { const FFrameTime KeyTickTime = MouseDownOp->HasDragOp() ? InKeyCache.LastDraggedFrameTime : InKeyCache.InitialFrameTime; if (!bFoundKey) { MinTickTime = KeyTickTime; MaxTickTime = KeyTickTime; bFoundKey = true; } else { if (KeyTickTime < MinTickTime) { MinTickTime = KeyTickTime; } if (KeyTickTime > MaxTickTime) { MaxTickTime = KeyTickTime; } } return true; })
673 Если (!bFoundKey)
675   Возвращает false
678 Объявляет — const FFrameTime OneDisplayFrameInTickResolution = FFrameRate::TransformTime(FFrameTime(1), DisplayRate, TickResolution);
681 Записывает в OutStartTick значение MinTickTime
682 Записывает в OutEndExclusiveTick значение MaxTickTime + OneDisplayFrameInTickResolution
684 Возвращает true
```

<a id="sym-1094154"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::CalculateKeyBoundsTickSpan::__anon3378f1a50302

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.cpp, строка 646 · function

```
UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::CalculateKeyBoundsTickSpan::__anon3378f1a50302(FChannelKeyRangeCache<FChannelKeyCache>& InChannelCache, const TViewModelPtr<FChannelModel>& InChannelModel, const int32 InKeyIndex, FChannelKeyCache& InKeyCache)
```

Лямбда AST · строки 646–671

```
641 Захват лямбды — [this, &bFoundKey, &MinTickTime, &MaxTickTime]
647 Объявляет — const FFrameTime KeyTickTime = MouseDownOp->HasDragOp() ? InKeyCache.LastDraggedFrameTime : InKeyCache.InitialFrameTime;
650 Если (!bFoundKey)
652   Записывает в MinTickTime значение KeyTickTime
653   Записывает в MaxTickTime значение KeyTickTime
655   Записывает в bFoundKey значение true
657 Иначе
659   Если (KeyTickTime < MinTickTime)
661     Записывает в MinTickTime значение KeyTickTime
664   Если (KeyTickTime > MaxTickTime)
666     Записывает в MaxTickTime значение KeyTickTime
670 Возвращает true
```

<a id="sym-1094155"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::FSimpleViewMoveFrameKeysTool

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.h, строка 26 · prototype

```
UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::FSimpleViewMoveFrameKeysTool(const TSharedRef<FToolableTimeline> & InTimeline)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094125)

<a id="sym-1094156"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::CanMoveSelectedKeysAndMarks

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.h, строка 28 · prototype

```
bool UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::CanMoveSelectedKeysAndMarks(const FMouseInputData & InMouseInput)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094129)

<a id="sym-1094157"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::GetIdentifier

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.h, строка 32 · prototype

```
FName UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::GetIdentifier() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094126)

<a id="sym-1094158"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::GetLabel

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.h, строка 33 · prototype

```
FText UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::GetLabel() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094127)

<a id="sym-1094159"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::GetDescription

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.h, строка 34 · prototype

```
FText UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::GetDescription() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094128)

<a id="sym-1094160"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::BindCommands

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.h, строка 36 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::BindCommands(const TSharedRef<FUICommandList> & InCommandBindings)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094130)

<a id="sym-1094161"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::UnbindCommands

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.h, строка 37 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::UnbindCommands(const TSharedRef<FUICommandList> & InCommandBindings)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094131)

<a id="sym-1094162"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::NotifyToolActivated

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.h, строка 39 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::NotifyToolActivated(const FMouseInputData & InMouseInput,const FFrameTime & InInputTickTime)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094132)

<a id="sym-1094163"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::NotifyToolDeactivated

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.h, строка 40 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::NotifyToolDeactivated()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094133)

<a id="sym-1094164"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::WantsInputPrepass

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.h, строка 42 · prototype

```
bool UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::WantsInputPrepass(const FMouseInputData & InMouseInput) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094134)

<a id="sym-1094165"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::Paint

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.h, строка 44 · prototype

```
int32 UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::Paint(FMouseDrawInputData & MouseDrawInput) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094135)

<a id="sym-1094166"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::GetToolRange

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.h, строка 46 · prototype

```
TRange<FFrameNumber> UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::GetToolRange() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094136)

<a id="sym-1094167"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::ShouldShowDragRangeIndicator

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.h, строка 48 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::ShouldShowDragRangeIndicator() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 48–48

```
48 Возвращает true
```

<a id="sym-1094168"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::GetDragIndicatorTickRange

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.h, строка 50 · prototype

```
TRange<FFrameTime> UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::GetDragIndicatorTickRange(const FMouseInputData & InMouseInput) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094137)

<a id="sym-1094169"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::IsDragging

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.h, строка 55 · prototype

```
bool UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::IsDragging() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094139)

Комментарий исходника

```
~ Begin FToolableTimelineBaseTool
```

<a id="sym-1094170"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::HasHoverHit

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.h, строка 56 · prototype

```
bool UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::HasHoverHit() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094140)

<a id="sym-1094171"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::OnCursorQuery

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.h, строка 61 · prototype

```
FCursorReply UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::OnCursorQuery(const SWidget & OwnerWidget,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094141)

<a id="sym-1094172"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::OnMouseButtonDown

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.h, строка 64 · prototype

```
FReply UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::OnMouseButtonDown(SWidget & OwnerWidget,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094142)

<a id="sym-1094173"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::OnMouseButtonUp

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.h, строка 66 · prototype

```
FReply UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::OnMouseButtonUp(SWidget & OwnerWidget,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094144)

<a id="sym-1094174"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::OnMouseMove

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.h, строка 68 · prototype

```
FReply UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::OnMouseMove(SWidget & OwnerWidget,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094143)

<a id="sym-1094175"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::OnFocusLost

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.h, строка 71 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::OnFocusLost(SWidget & OwnerWidget,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094145)

<a id="sym-1094176"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::OnDragStart

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.h, строка 77 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::OnDragStart(const FMouseInputData & InMouseInput)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094146)

Комментарий исходника

```
~ Begin FToolableTimelineBaseTool
```

<a id="sym-1094177"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::OnDrag

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.h, строка 78 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::OnDrag(const FMouseInputData & InMouseInput)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094147)

<a id="sym-1094178"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::OnDragEnd

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.h, строка 79 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::OnDragEnd(const bool bInCommit=true)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094148)

<a id="sym-1094179"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::StopDragIfPossible

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.h, строка 82 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::StopDragIfPossible(const bool bInCommit=true)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094149)

<a id="sym-1094180"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::DrawFrameMovementIndicator

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.h, строка 84 · prototype

```
int32 UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::DrawFrameMovementIndicator(FMouseDrawInputData & MouseDrawInput,const FFrameTime & InStartTick,const FFrameTime & InEndExclusiveTick,const FLinearColor & InIndicatorColor) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094150)

<a id="sym-1094181"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::UpdateKeyTimes

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.h, строка 89 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::UpdateKeyTimes(const TSharedRef<FToolableTimeline> & InTimeline,const bool bInNotifyMovieSceneDataChanged=true)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094151)

<a id="sym-1094182"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::ApplyDragResultsIfThrottleOpen

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.h, строка 91 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::ApplyDragResultsIfThrottleOpen(const TSharedRef<FToolableTimeline> & InTimeline,const bool bInForceApply=false)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094152)

<a id="sym-1094183"></a>

## UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::CalculateKeyBoundsTickSpan

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewMoveFrameKeysTool.h, строка 93 · prototype

```
bool UE::Sequencer::SimpleView::FSimpleViewMoveFrameKeysTool::CalculateKeyBoundsTickSpan(FFrameTime & OutStartTick,FFrameTime & OutEndExclusiveTick) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094153)

<a id="sym-1094184"></a>

## USimpleViewRetimeData::GetFirstAnchor

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.cpp, строка 12 · function

```
bool USimpleViewRetimeData::GetFirstAnchor(FSimpleViewTimelineAnchor & OutAnchor) const
```

AST · строки 12–20

```
14 Объявляет — const bool bHasAnchors = RetimeAnchors.Num() > 0;
15 Если (bHasAnchors)
17   Записывает в OutAnchor значение RetimeAnchors[0]
19 Возвращает bHasAnchors
```

<a id="sym-1094185"></a>

## USimpleViewRetimeData::SetFirstAnchor

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.cpp, строка 22 · function

```
void USimpleViewRetimeData::SetFirstAnchor(const FSimpleViewTimelineAnchor & InAnchor)
```

AST · строки 22–28

```
24 Если (RetimeAnchors.Num() > 0)
26   Записывает в RetimeAnchors[0] значение InAnchor
```

<a id="sym-1094186"></a>

## USimpleViewRetimeData::GetLastAnchor

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.cpp, строка 30 · function

```
bool USimpleViewRetimeData::GetLastAnchor(FSimpleViewTimelineAnchor & OutAnchor) const
```

AST · строки 30–38

```
32 Объявляет — const bool bHasAnchors = RetimeAnchors.Num() > 0;
33 Если (bHasAnchors)
35   Записывает в OutAnchor значение RetimeAnchors.Last()
37 Возвращает bHasAnchors
```

<a id="sym-1094187"></a>

## USimpleViewRetimeData::SetLastAnchor

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.cpp, строка 40 · function

```
void USimpleViewRetimeData::SetLastAnchor(const FSimpleViewTimelineAnchor & InAnchor)
```

AST · строки 40–46

```
42 Если (RetimeAnchors.Num() >= 2)
44   Записывает в RetimeAnchors.Last() значение InAnchor
```

<a id="sym-1094188"></a>

## USimpleViewRetimeData::GetAnchors

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.cpp, строка 48 · function

```
const TArray<FSimpleViewTimelineAnchor> & USimpleViewRetimeData::GetAnchors() const
```

Границы Ctags · строки 48–51

```
50 Возвращает RetimeAnchors
```

<a id="sym-1094189"></a>

## USimpleViewRetimeData::GetAnchorCount

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.cpp, строка 53 · function

```
int32 USimpleViewRetimeData::GetAnchorCount() const
```

Возвращает результат RetimeAnchors.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает RetimeAnchors.Num()
```

<a id="sym-1094190"></a>

## USimpleViewRetimeData::GetSortedAnchorTimes

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.cpp, строка 58 · function

```
TArray<FFrameTime> USimpleViewRetimeData::GetSortedAnchorTimes() const
```

AST · строки 58–71

```
60 Объявляет — TArray<FFrameTime> AnchorStartTimes;
61 Вызывает AnchorStartTimes.Reserve(RetimeAnchors.Num())
63 Перебор — for (const FSimpleViewTimelineAnchor& Anchor : RetimeAnchors)
65   Вызывает AnchorStartTimes.Add(Anchor.FrameTime)
68 Вызывает Algo::Sort(AnchorStartTimes)
70 Возвращает AnchorStartTimes
```

<a id="sym-1094191"></a>

## USimpleViewRetimeData::SetAnchorTimes

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.cpp, строка 73 · function

```
void USimpleViewRetimeData::SetAnchorTimes(const TArray<FFrameTime> & InTimes)
```

AST · строки 73–80

```
75 Объявляет — const int32 Count = FMath::Min(RetimeAnchors.Num(), InTimes.Num());
76 Цикл — for (int32 Index = 0; Index < Count; ++Index)
78   Записывает в RetimeAnchors[Index].FrameTime значение InTimes[Index]
```

<a id="sym-1094192"></a>

## USimpleViewRetimeData::ResetAnchors

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.cpp, строка 82 · function

```
void USimpleViewRetimeData::ResetAnchors()
```

Передаёт управление RetimeAnchors.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 82–85

```
84 Вызывает RetimeAnchors.Reset()
```

<a id="sym-1094193"></a>

## USimpleViewRetimeData::AddAnchor

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.cpp, строка 87 · function

```
bool USimpleViewRetimeData::AddAnchor(const FSimpleViewTimelineAnchor & InAnchor)
```

AST · строки 87–91

```
89 Объявляет — const int32 NewIndex = RetimeAnchors.Add(InAnchor);
90 Возвращает NewIndex != INDEX_NONE
```

<a id="sym-1094194"></a>

## USimpleViewRetimeData::RemoveAnchor

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.cpp, строка 93 · function

```
bool USimpleViewRetimeData::RemoveAnchor(const int32 InAnchorIndex)
```

AST · строки 93–101

```
95 Если (RetimeAnchors.IsValidIndex(InAnchorIndex))
97   Вызывает RetimeAnchors.RemoveAt(InAnchorIndex)
98   Возвращает true
100 Возвращает false
```

<a id="sym-1094195"></a>

## USimpleViewRetimeData::ClearAnchorHighlights

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.cpp, строка 103 · function

```
void USimpleViewRetimeData::ClearAnchorHighlights()
```

AST · строки 103–110

```
105 Перебор — for (FSimpleViewTimelineAnchor& Anchor : RetimeAnchors)
107   Записывает в Anchor.bIsAnchorBarHighlighted значение false
108   Записывает в Anchor.bIsCloseButtonHighlighted значение false
```

<a id="sym-1094196"></a>

## USimpleViewRetimeData::UpdateAnchorHighlights

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.cpp, строка 112 · function

```
void USimpleViewRetimeData::UpdateAnchorHighlights(const FMouseInputData & InMouseInput)
```

AST · строки 112–125

```
114 Объявляет — const FVector2D PointerPosition = InMouseInput.PointerEvent.GetScreenSpacePosition();
116 Перебор — for (FSimpleViewTimelineAnchor& Anchor : RetimeAnchors)
118   Объявляет — FGeometry AnchorBarGeometry;
119   Объявляет — FGeometry CloseButtonGeometry;
120   Вызывает Anchor.GetHitGeometry(InMouseInput.Timeline, InMouseInput.Geometry, AnchorBarGeometry, CloseButtonGeometry)
122   Записывает в Anchor.bIsAnchorBarHighlighted значение AnchorBarGeometry.IsUnderLocation(PointerPosition)
123   Записывает в Anchor.bIsCloseButtonHighlighted значение CloseButtonGeometry.IsUnderLocation(PointerPosition)
```

<a id="sym-1094197"></a>

## USimpleViewRetimeData::GetIndexOfAnchorBarUnderPointer

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.cpp, строка 127 · function

```
int32 USimpleViewRetimeData::GetIndexOfAnchorBarUnderPointer(const FMouseInputData & InMouseInput) const
```

AST · строки 127–146

```
129 Объявляет — const FVector2D ScreenPosition = InMouseInput.PointerEvent.GetScreenSpacePosition();
131 Цикл — for (int32 AnchorIndex = 0; AnchorIndex < RetimeAnchors.Num(); ++AnchorIndex)
133   Объявляет — const FSimpleViewTimelineAnchor& Anchor = RetimeAnchors[AnchorIndex];
135   Объявляет — FGeometry AnchorBarGeometry;
136   Объявляет — FGeometry CloseButtonGeometry;
137   Вызывает Anchor.GetHitGeometry(InMouseInput.Timeline, InMouseInput.Geometry, AnchorBarGeometry, CloseButtonGeometry)
139   Если (AnchorBarGeometry.IsUnderLocation(ScreenPosition))
141     Возвращает AnchorIndex
145 Возвращает INDEX_NONE
```

<a id="sym-1094198"></a>

## USimpleViewRetimeData::GetIndexOfAnchorCloseButtonUnderPointer

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.cpp, строка 148 · function

```
int32 USimpleViewRetimeData::GetIndexOfAnchorCloseButtonUnderPointer(const FMouseInputData & InMouseInput) const
```

AST · строки 148–167

```
150 Объявляет — const FVector2D ScreenPosition = InMouseInput.PointerEvent.GetScreenSpacePosition();
152 Цикл — for (int32 AnchorIndex = 0; AnchorIndex < RetimeAnchors.Num(); ++AnchorIndex)
154   Объявляет — const FSimpleViewTimelineAnchor& Anchor = RetimeAnchors[AnchorIndex];
156   Объявляет — FGeometry AnchorBarGeometry;
157   Объявляет — FGeometry CloseButtonGeometry;
158   Вызывает Anchor.GetHitGeometry(InMouseInput.Timeline, InMouseInput.Geometry, AnchorBarGeometry, CloseButtonGeometry)
160   Если (CloseButtonGeometry.IsUnderLocation(ScreenPosition))
162     Возвращает AnchorIndex
166 Возвращает INDEX_NONE
```

<a id="sym-1094199"></a>

## USimpleViewRetimeData::ClearAnchorSelection

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.cpp, строка 169 · function

```
void USimpleViewRetimeData::ClearAnchorSelection()
```

AST · строки 169–175

```
171 Перебор — for (FSimpleViewTimelineAnchor& Anchor : RetimeAnchors)
173   Записывает в Anchor.bIsSelected значение false
```

<a id="sym-1094200"></a>

## USimpleViewRetimeData::GetSelectedAnchorIndices

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.cpp, строка 177 · function

```
TSet<int32> USimpleViewRetimeData::GetSelectedAnchorIndices() const
```

AST · строки 177–190

```
179 Объявляет — TSet<int32> OutAnchorIndices;
181 Цикл — for (int32 AnchorIndex = 0; AnchorIndex < RetimeAnchors.Num(); ++AnchorIndex)
183   Если (RetimeAnchors[AnchorIndex].bIsSelected)
185     Вызывает OutAnchorIndices.Add(AnchorIndex)
189 Возвращает OutAnchorIndices
```

<a id="sym-1094201"></a>

## USimpleViewRetimeData::IsAnchorSelected

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.cpp, строка 192 · function

```
bool USimpleViewRetimeData::IsAnchorSelected(const int32 InAnchorIndex) const
```

AST · строки 192–195

```
194 Возвращает GetSelectedAnchorIndices().Contains(InAnchorIndex)
```

<a id="sym-1094202"></a>

## USimpleViewRetimeData::SelectAnchorByIndex

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.cpp, строка 197 · function

```
bool USimpleViewRetimeData::SelectAnchorByIndex(const int32 InAnchorIndex,const bool bInAddToSelection,const bool bInRemoveFromSelection)
```

AST · строки 197–205

```
199 Если (RetimeAnchors.IsValidIndex(InAnchorIndex))
201   Записывает в RetimeAnchors[InAnchorIndex].bIsSelected значение !bInRemoveFromSelection || bInAddToSelection
202   Возвращает true
204 Возвращает false
```

<a id="sym-1094203"></a>

## USimpleViewRetimeData::TrySelectAnchorUnderPointer

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.cpp, строка 207 · function

```
bool USimpleViewRetimeData::TrySelectAnchorUnderPointer(const FMouseInputData & InMouseInput)
```

AST · строки 207–213

```
209 Объявляет — const int32 HoveredAnchorIndex = GetIndexOfAnchorBarUnderPointer(InMouseInput);
210 Объявляет — const bool bAddToSelection = InMouseInput.PointerEvent.IsShiftDown();
211 Объявляет — const bool bRemoveFromSelection = InMouseInput.PointerEvent.IsAltDown();
212 Возвращает SelectAnchorByIndex(HoveredAnchorIndex, bAddToSelection, bRemoveFromSelection)
```

<a id="sym-1094204"></a>

## USimpleViewRetimeData::IsPointerOnSelectedAnchorBar

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.cpp, строка 215 · function

```
bool USimpleViewRetimeData::IsPointerOnSelectedAnchorBar(const FMouseInputData & InMouseInput) const
```

AST · строки 215–232

```
217 Объявляет — const FVector2D ScreenPosition = InMouseInput.PointerEvent.GetScreenSpacePosition();
219 Перебор — for (const FSimpleViewTimelineAnchor& Anchor : RetimeAnchors)
221   Объявляет — FGeometry AnchorBarGeometry;
222   Объявляет — FGeometry CloseButtonGeometry;
223   Вызывает Anchor.GetHitGeometry(InMouseInput.Timeline, InMouseInput.Geometry, AnchorBarGeometry, CloseButtonGeometry)
225   Если (Anchor.bIsSelected && AnchorBarGeometry.IsUnderLocation(ScreenPosition))
227     Возвращает true
231 Возвращает false
```

<a id="sym-1094205"></a>

## USimpleViewRetimeData::GetAnchorInfluences

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.cpp, строка 234 · function

```
void USimpleViewRetimeData::GetAnchorInfluences(TArray<double,TInlineAllocator<16>> & OutAnchorInfluences) const
```

AST · строки 234–242

```
236 Объявляет — const int32 AnchorCount = RetimeAnchors.Num();
237 Вызывает OutAnchorInfluences.SetNumUninitialized(AnchorCount)
238 Цикл — for (int32 Index = 0; Index < AnchorCount; ++Index)
240   Записывает в OutAnchorInfluences[Index] значение RetimeAnchors[Index].bIsSelected ? 1.0 : 0.0
```

<a id="sym-1094206"></a>

## USimpleViewRetimeData::SortAnchorsByTime

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.cpp, строка 244 · function

```
void USimpleViewRetimeData::SortAnchorsByTime(const TSharedRef<FToolableTimeline> & InTimeline)
```

Передаёт управление Algo::SortBy с аргументами RetimeAnchors, &FSimpleViewTimelineAnchor::FrameTime. Сам вызов записан как отдельная инструкция.

AST · строки 244–247

```
246 Вызывает Algo::SortBy(RetimeAnchors, &FSimpleViewTimelineAnchor::FrameTime)
```

<a id="sym-1094207"></a>

## USimpleViewRetimeData::MoveSelectedAnchorTimes

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.cpp, строка 249 · function

```
void USimpleViewRetimeData::MoveSelectedAnchorTimes(const TArray<FFrameTime> & InAnchorStartTimes,const FFrameTime & InDeltaTime,const bool bInAllAnchors)
```

AST · строки 249–269

```
252 Объявляет — const int32 AnchorCount = RetimeAnchors.Num();
253 Объявляет — const int32 StartTimeCount = InAnchorStartTimes.Num();
254 Если (!ensure(AnchorCount == StartTimeCount))
256   Завершает вызов без значения
259 Цикл — for (int32 AnchorIndex = 0; AnchorIndex < AnchorCount; AnchorIndex++)
261   Объявляет — FSimpleViewTimelineAnchor& Anchor = RetimeAnchors[AnchorIndex];
262   Если (bInAllAnchors || Anchor.bIsSelected)
266     Записывает в Anchor.FrameTime значение InAnchorStartTimes[AnchorIndex] + InDeltaTime
```

<a id="sym-1094208"></a>

## USimpleViewRetimeData::BuildAnchorPaintContext

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.cpp, строка 271 · function

```
USimpleViewRetimeData::FAnchorPaintContext USimpleViewRetimeData::BuildAnchorPaintContext(const FMouseDrawInputData & MouseDrawInput,const int32 InAnchorIndex) const
```

AST · строки 271–294

```
274 Объявляет — FAnchorPaintContext OutContext;
276 Если (!RetimeAnchors.IsValidIndex(InAnchorIndex))
278   Возвращает OutContext
281 Объявляет — const int32 AnchorCount = RetimeAnchors.Num();
283 Записывает в OutContext.PrevAnchor значение InAnchorIndex > 0 ? &RetimeAnchors[InAnchorIndex - 1] : nullptr
284 Записывает в OutContext.NextAnchor значение InAnchorIndex < AnchorCount - 1 ? &RetimeAnchors[InAnchorIndex + 1] : nullptr
286 Вызывает RetimeAnchors[InAnchorIndex].GetPaintGeometry( MouseDrawInput.Timeline, MouseDrawInput.Geometry, OutContext.AnchorBarGeometry, OutContext.CloseButtonGeometry )
293 Возвращает OutContext
```

<a id="sym-1094209"></a>

## USimpleViewRetimeData::PaintAnchors

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.cpp, строка 296 · function

```
int32 USimpleViewRetimeData::PaintAnchors(FMouseDrawInputData & MouseDrawInput) const
```

AST · строки 296–309

```
298 Объявляет — const int32 AnchorCount = RetimeAnchors.Num();
300 Цикл — for (int32 AnchorIndex = 0; AnchorIndex < AnchorCount; AnchorIndex++)
302   Объявляет — const FAnchorPaintContext Context = BuildAnchorPaintContext(MouseDrawInput, AnchorIndex);
304   Записывает в MouseDrawInput.LayerId значение RetimeAnchors[AnchorIndex].DrawAnchorBars(Context.PrevAnchor, Context.NextAnchor, MouseDrawInput, Context.AnchorBarGeometry)
305   Записывает в MouseDrawInput.LayerId значение RetimeAnchors[AnchorIndex].DrawCloseButton(MouseDrawInput, Context.CloseButtonGeometry)
308 Возвращает MouseDrawInput.IncrementDrawLayer().LayerId
```

<a id="sym-1094210"></a>

## USimpleViewRetimeData::PaintGradients

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.cpp, строка 311 · function

```
int32 USimpleViewRetimeData::PaintGradients(FMouseDrawInputData & MouseDrawInput) const
```

AST · строки 311–323

```
313 Объявляет — const int32 AnchorCount = RetimeAnchors.Num();
315 Цикл — for (int32 AnchorIndex = 0; AnchorIndex < AnchorCount; AnchorIndex++)
317   Объявляет — const FAnchorPaintContext Context = BuildAnchorPaintContext(MouseDrawInput, AnchorIndex);
319   Записывает в MouseDrawInput.LayerId значение RetimeAnchors[AnchorIndex].DrawGradients(Context.NextAnchor, MouseDrawInput, Context.AnchorBarGeometry)
322 Возвращает MouseDrawInput.IncrementDrawLayer().LayerId
```

<a id="sym-1094211"></a>

## USimpleViewRetimeData::GetFirstAnchor

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.h, строка 33 · prototype

```
bool USimpleViewRetimeData::GetFirstAnchor(FSimpleViewTimelineAnchor & OutAnchor) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094184)

<a id="sym-1094212"></a>

## USimpleViewRetimeData::SetFirstAnchor

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.h, строка 34 · prototype

```
void USimpleViewRetimeData::SetFirstAnchor(const FSimpleViewTimelineAnchor & InAnchor)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094185)

<a id="sym-1094213"></a>

## USimpleViewRetimeData::GetLastAnchor

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.h, строка 36 · prototype

```
bool USimpleViewRetimeData::GetLastAnchor(FSimpleViewTimelineAnchor & OutAnchor) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094186)

<a id="sym-1094214"></a>

## USimpleViewRetimeData::SetLastAnchor

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.h, строка 37 · prototype

```
void USimpleViewRetimeData::SetLastAnchor(const FSimpleViewTimelineAnchor & InAnchor)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094187)

<a id="sym-1094215"></a>

## USimpleViewRetimeData::GetAnchors

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.h, строка 39 · prototype

```
const TArray<FSimpleViewTimelineAnchor> & USimpleViewRetimeData::GetAnchors() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094188)

<a id="sym-1094216"></a>

## USimpleViewRetimeData::GetAnchorCount

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.h, строка 40 · prototype

```
int32 USimpleViewRetimeData::GetAnchorCount() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094189)

<a id="sym-1094217"></a>

## USimpleViewRetimeData::GetSortedAnchorTimes

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.h, строка 42 · prototype

```
TArray<FFrameTime> USimpleViewRetimeData::GetSortedAnchorTimes() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094190)

<a id="sym-1094218"></a>

## USimpleViewRetimeData::SetAnchorTimes

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.h, строка 43 · prototype

```
void USimpleViewRetimeData::SetAnchorTimes(const TArray<FFrameTime> & InTimes)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094191)

<a id="sym-1094219"></a>

## USimpleViewRetimeData::ResetAnchors

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.h, строка 46 · prototype

```
void USimpleViewRetimeData::ResetAnchors()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094192)

Комментарий исходника

```
Resets the list of retime anchors, removing all existing anchor points
```

<a id="sym-1094220"></a>

## USimpleViewRetimeData::AddAnchor

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.h, строка 47 · prototype

```
bool USimpleViewRetimeData::AddAnchor(const FSimpleViewTimelineAnchor & InAnchor)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094193)

<a id="sym-1094221"></a>

## USimpleViewRetimeData::RemoveAnchor

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.h, строка 48 · prototype

```
bool USimpleViewRetimeData::RemoveAnchor(const int32 InAnchorIndex)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094194)

<a id="sym-1094222"></a>

## USimpleViewRetimeData::ClearAnchorHighlights

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.h, строка 50 · prototype

```
void USimpleViewRetimeData::ClearAnchorHighlights()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094195)

<a id="sym-1094223"></a>

## USimpleViewRetimeData::UpdateAnchorHighlights

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.h, строка 52 · prototype

```
void USimpleViewRetimeData::UpdateAnchorHighlights(const UE::Sequencer::ToolableTimeline::FMouseInputData & InMouseInput)
```

Комментарий исходника

```
Updates anchor highlighting based on mouse input and dragging state.
```

<a id="sym-1094224"></a>

## USimpleViewRetimeData::GetIndexOfAnchorBarUnderPointer

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.h, строка 54 · prototype

```
int32 USimpleViewRetimeData::GetIndexOfAnchorBarUnderPointer(const UE::Sequencer::ToolableTimeline::FMouseInputData & InMouseInput) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1094225"></a>

## USimpleViewRetimeData::GetIndexOfAnchorCloseButtonUnderPointer

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.h, строка 55 · prototype

```
int32 USimpleViewRetimeData::GetIndexOfAnchorCloseButtonUnderPointer(const UE::Sequencer::ToolableTimeline::FMouseInputData & InMouseInput) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1094226"></a>

## USimpleViewRetimeData::ClearAnchorSelection

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.h, строка 57 · prototype

```
void USimpleViewRetimeData::ClearAnchorSelection()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094199)

<a id="sym-1094227"></a>

## USimpleViewRetimeData::GetSelectedAnchorIndices

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.h, строка 58 · prototype

```
TSet<int32> USimpleViewRetimeData::GetSelectedAnchorIndices() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094200)

<a id="sym-1094228"></a>

## USimpleViewRetimeData::IsAnchorSelected

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.h, строка 59 · prototype

```
bool USimpleViewRetimeData::IsAnchorSelected(const int32 InAnchorIndex) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094201)

<a id="sym-1094229"></a>

## USimpleViewRetimeData::SelectAnchorByIndex

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.h, строка 60 · prototype

```
bool USimpleViewRetimeData::SelectAnchorByIndex(const int32 InAnchorIndex,const bool bInAddToSelection,const bool bInRemoveFromSelection)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094202)

<a id="sym-1094230"></a>

## USimpleViewRetimeData::TrySelectAnchorUnderPointer

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.h, строка 61 · prototype

```
bool USimpleViewRetimeData::TrySelectAnchorUnderPointer(const UE::Sequencer::ToolableTimeline::FMouseInputData & InMouseInput)
```

Реализация для этой записи пока не установлена.

<a id="sym-1094231"></a>

## USimpleViewRetimeData::IsPointerOnSelectedAnchorBar

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.h, строка 63 · prototype

```
bool USimpleViewRetimeData::IsPointerOnSelectedAnchorBar(const UE::Sequencer::ToolableTimeline::FMouseInputData & InMouseInput) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1094232"></a>

## USimpleViewRetimeData::GetAnchorInfluences

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.h, строка 65 · prototype

```
void USimpleViewRetimeData::GetAnchorInfluences(TArray<double,TInlineAllocator<16>> & OutAnchorInfluences) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094205)

<a id="sym-1094233"></a>

## USimpleViewRetimeData::SortAnchorsByTime

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.h, строка 67 · prototype

```
void USimpleViewRetimeData::SortAnchorsByTime(const TSharedRef<UE::Sequencer::ToolableTimeline::FToolableTimeline> & InTimeline)
```

Реализация для этой записи пока не установлена.

<a id="sym-1094234"></a>

## USimpleViewRetimeData::MoveSelectedAnchorTimes

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.h, строка 69 · prototype

```
void USimpleViewRetimeData::MoveSelectedAnchorTimes(const TArray<FFrameTime> & InAnchorStartTimes,const FFrameTime & InDeltaTime,const bool bInAllAnchors)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094207)

<a id="sym-1094235"></a>

## USimpleViewRetimeData::BuildAnchorPaintContext

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.h, строка 72 · prototype

```
FAnchorPaintContext USimpleViewRetimeData::BuildAnchorPaintContext(const UE::Sequencer::ToolableTimeline::FMouseDrawInputData & MouseDrawInput,const int32 InAnchorIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1094236"></a>

## USimpleViewRetimeData::PaintAnchors

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.h, строка 74 · prototype

```
int32 USimpleViewRetimeData::PaintAnchors(UE::Sequencer::ToolableTimeline::FMouseDrawInputData & MouseDrawInput) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1094237"></a>

## USimpleViewRetimeData::PaintGradients

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeData.h, строка 75 · prototype

```
int32 USimpleViewRetimeData::PaintGradients(UE::Sequencer::ToolableTimeline::FMouseDrawInputData & MouseDrawInput) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1094238"></a>

## UE::Sequencer::SimpleView::RemoveDuplicateKeysForRetimedKeys

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 41 · function

```
bool UE::Sequencer::SimpleView::RemoveDuplicateKeysForRetimedKeys(FMultiChannelKeyCache<FSimpleViewRetimeToolChannelKeyCache> & InChannelCache)
```

AST · строки 41–135

```
43 Объявляет — TMap<TViewModelPtr<FChannelModel>, TArray<FKeyHandle>> ChannelToMovedKeyHandles;
45 Вызывает InChannelCache.ForEachChannelKey([&ChannelToMovedKeyHandles](FChannelKeyRangeCache<FSimpleViewRetimeToolChannelKeyCache>& , const TViewModelPtr<FChannelModel>& InChannelModel , const int32 , const FSimpleViewRetimeToolChannelKeyCache& InKeyCache) { FMovieSceneChannel* const Channel = InChannelModel.IsValid() ? InChannelModel->GetChannel() : nullptr; if (!Channel || Channel->GetIndex(InKeyCache.Handle) == INDEX_NONE) { return true; } ChannelToMovedKeyHandles.FindOrAdd(InChannelModel).AddUnique(InKeyCache.Handle); return true; })
60 Объявляет — bool bRemovedDuplicateKeys = false;
62 Перебор — for (const TPair<TViewModelPtr<FChannelModel>, TArray<FKeyHandle>>& ChannelToMovedKeys : ChannelToMovedKeyHandles)
64   Если (!ChannelToMovedKeys.Key.IsValid() || ChannelToMovedKeys.Value.IsEmpty())
66     Переходит к следующей итерации — continue;
69   Объявляет — UMovieSceneSection* const Section = ChannelToMovedKeys.Key->GetSection();
70   Объявляет — FMovieSceneChannel* const Channel = ChannelToMovedKeys.Key->GetChannel();
71   Если (!Section || Section->IsReadOnly() || !Channel)
73     Переходит к следующей итерации — continue;
76   Объявляет — TArray<FFrameNumber> CheckedKeyTimes;
77   Объявляет — TArray<FKeyHandle> HandlesToRemove;
79   Перебор — for (const FKeyHandle MovedHandle : ChannelToMovedKeys.Value)
81     Если (Channel->GetIndex(MovedHandle) == INDEX_NONE)
83       Переходит к следующей итерации — continue;
86     Объявляет — FFrameNumber KeyTime;
87     Вызывает Channel->GetKeyTime(MovedHandle, KeyTime)
88     Если (CheckedKeyTimes.Contains(KeyTime))
90       Переходит к следующей итерации — continue;
93     Вызывает CheckedKeyTimes.Add(KeyTime)
95     Объявляет — TArray<FFrameNumber> OutKeyTimes;
96     Объявляет — TArray<FKeyHandle> OutKeyHandles;
97     Вызывает Channel->GetKeys(TRange<FFrameNumber>(KeyTime, KeyTime), &OutKeyTimes, &OutKeyHandles)
98     Если (OutKeyHandles.Num() <= 1)
100       Переходит к следующей итерации — continue;
103     Объявляет — FKeyHandle KeyHandleToKeep = OutKeyHandles[0];
105     Перебор — for (const FKeyHandle CandidateHandle : ChannelToMovedKeys.Value)
107       Если (OutKeyHandles.Contains(CandidateHandle))
109         Записывает в KeyHandleToKeep значение CandidateHandle
110         Выходит из ближайшего цикла или switch — break;
114     Перебор — for (const FKeyHandle Handle : OutKeyHandles)
116       Если (Handle != KeyHandleToKeep)
118         Вызывает HandlesToRemove.AddUnique(Handle)
123   Если (HandlesToRemove.IsEmpty())
125     Переходит к следующей итерации — continue;
128   Вызывает Section->Modify()
129   Вызывает Channel->DeleteKeys(HandlesToRemove)
131   Записывает в bRemovedDuplicateKeys значение true
134 Возвращает bRemovedDuplicateKeys
```

<a id="sym-1094239"></a>

## UE::Sequencer::SimpleView::RemoveDuplicateKeysForRetimedKeys::__anon94b1f42d0102

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 49 · function

```
UE::Sequencer::SimpleView::RemoveDuplicateKeysForRetimedKeys::__anon94b1f42d0102(FChannelKeyRangeCache<FSimpleViewRetimeToolChannelKeyCache>& , const TViewModelPtr<FChannelModel>& InChannelModel , const int32 , const FSimpleViewRetimeToolChannelKeyCache& InKeyCache)
```

Лямбда AST · строки 49–58

```
45 Захват лямбды — [&ChannelToMovedKeyHandles]
50 Объявляет — FMovieSceneChannel* const Channel = InChannelModel.IsValid() ? InChannelModel->GetChannel() : nullptr;
51 Если (!Channel || Channel->GetIndex(InKeyCache.Handle) == INDEX_NONE)
53   Возвращает true
56 Вызывает ChannelToMovedKeyHandles.FindOrAdd(InChannelModel).AddUnique(InKeyCache.Handle)
57 Возвращает true
```

<a id="sym-1094240"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::FSimpleViewRetimeTool

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 137 · function

```
UE::Sequencer::SimpleView::FSimpleViewRetimeTool::FSimpleViewRetimeTool(const TSharedRef<FToolableTimeline> & InTimeline)
```

AST · строки 137–142

```
138 Инициализирует — : FToolableTimelineBaseTool(InTimeline) , Lattice(InTimeline)
141 Записывает в FadeCurve значение FadeSequence.AddCurve(/*StartTimeSeconds=*/0.0f, /*DurationSeconds=*/0.15f, ECurveEaseFunction::QuadInOut)
```

<a id="sym-1094241"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::~FSimpleViewRetimeTool

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 144 · function

```
UE::Sequencer::SimpleView::FSimpleViewRetimeTool::~FSimpleViewRetimeTool()
```

AST · строки 144–151

```
146 Если (RetimeData)
148   Вызывает RetimeData->RemoveFromRoot()
150 Записывает в RetimeData значение nullptr
```

<a id="sym-1094242"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::GetIdentifier

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 153 · function

```
FName UE::Sequencer::SimpleView::FSimpleViewRetimeTool::GetIdentifier() const
```

AST · строки 153–156

```
155 Возвращает FSimpleViewRetimeToolFactory::StaticToolId
```

<a id="sym-1094243"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::GetLabel

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 158 · function

```
FText UE::Sequencer::SimpleView::FSimpleViewRetimeTool::GetLabel() const
```

Возвращает результат LOCTEXT с аргументами "RetimeLabel", "Retime Keys". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает LOCTEXT("RetimeLabel", "Retime Keys")
```

<a id="sym-1094244"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::GetDescription

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 163 · function

```
FText UE::Sequencer::SimpleView::FSimpleViewRetimeTool::GetDescription() const
```

Возвращает результат LOCTEXT с аргументами "RetimeDescription", "Move and scale key ranges". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–166

```
165 Возвращает LOCTEXT("RetimeDescription", "Move and scale key ranges")
```

<a id="sym-1094245"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::BindCommands

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 168 · function

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::BindCommands(const TSharedRef<FUICommandList> & InCommandBindings)
```

AST · строки 168–174

```
170 Объявляет — const FSimpleViewCommands& SimpleViewEditorCommands = FSimpleViewCommands::Get();
172 Вызывает InCommandBindings->MapAction(SimpleViewEditorCommands.Tool_DeleteAnchor , FExecuteAction::CreateSP(this, &FSimpleViewRetimeTool::RemoveSelectedAnchors))
```

<a id="sym-1094246"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::UnbindCommands

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 176 · function

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::UnbindCommands(const TSharedRef<FUICommandList> & InCommandBindings)
```

AST · строки 176–181

```
178 Объявляет — const FSimpleViewCommands& SimpleViewEditorCommands = FSimpleViewCommands::Get();
180 Вызывает InCommandBindings->UnmapAction(SimpleViewEditorCommands.Tool_DeleteAnchor)
```

<a id="sym-1094247"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::NotifyToolActivated

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 183 · function

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::NotifyToolActivated(const FMouseInputData & InMouseInput,const FFrameTime & InInputTickTime)
```

AST · строки 183–205

```
185 Если (!RetimeData)
187   Записывает в RetimeData значение NewObject<USimpleViewRetimeData>()
188   Вызывает RetimeData->SetFlags(RF_Transactional)
189   Вызывает RetimeData->AddToRoot()
194 Объявляет — const FFrameTime InitialRangeStartTime = MouseDownOp.IsSet() ? MouseDownOp->GetInitialTickTime() : InInputTickTime;
198 Вызывает RetimeData->ResetAnchors()
199 Вызывает RetimeData->AddAnchor(InitialRangeStartTime)
200 Вызывает RetimeData->AddAnchor(InitialRangeStartTime)
202 Записывает в bPendingInitialRangeDrag значение true
204 Вызывает StopDragIfPossible()
```

<a id="sym-1094248"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::NotifyToolDeactivated

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 207 · function

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::NotifyToolDeactivated()
```

Передаёт управление StopDragIfPossible с аргументами /*bInCommit*/false. Сам вызов записан как отдельная инструкция.

AST · строки 207–210

```
209 Вызывает StopDragIfPossible(/*bInCommit*/false)
```

<a id="sym-1094249"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::WantsPriorityOverControllerHit

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 212 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::WantsPriorityOverControllerHit(const FMouseInputData & InMouseInput) const
```

AST · строки 212–215

```
214 Возвращает ActiveDragTarget.IsSet() && ActiveDragTarget->IsToolRangeHit()
```

<a id="sym-1094250"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::ShouldShowDragRangeIndicator

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 217 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::ShouldShowDragRangeIndicator() const
```

AST · строки 217–241

```
219 Если (!MouseDownOp.IsSet() || !MouseDownOp->HasDragOp() || MouseDownOp->GetAccumulatedLocalDelta().IsNearlyZero())
223   Возвращает false
226 Выбор ветви — switch (MouseDownOp->GetCurrentDragMode())
228   Ветка FSimpleViewRetimeDragOperation::EDragMode::MoveAnchor
229   Ветка FSimpleViewRetimeDragOperation::EDragMode::LatticeScaleLeft
230   Ветка FSimpleViewRetimeDragOperation::EDragMode::LatticeScaleRight
231     Возвращает true
233   Ветка FSimpleViewRetimeDragOperation::EDragMode::MoveAllAnchors
234     Возвращает FSlateApplication::Get().GetModifierKeys().IsControlDown()
236   Ветка FSimpleViewRetimeDragOperation::EDragMode::LatticeMoveAnchors
237   Ветка FSimpleViewRetimeDragOperation::EDragMode::None
238   Ветка default
239     Возвращает false
```

<a id="sym-1094251"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::GetDragIndicatorTickRange

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 243 · function

```
TRange<FFrameTime> UE::Sequencer::SimpleView::FSimpleViewRetimeTool::GetDragIndicatorTickRange(const FMouseInputData & InMouseInput) const
```

AST · строки 243–263

```
245 Операция — (void)InMouseInput
247 Если (!ShouldShowDragRangeIndicator())
249   Возвращает TRange<FFrameTime>()
252 Объявляет — const TSharedRef<FToolableTimeSliderController> TimeSliderController = GetTimelineChecked()->GetTimeSliderController();
253 Объявляет — const FFrameTime StartTickTime = MouseDownOp->GetInitialDisplayFrameTickRange().GetLowerBoundValue();
254 Объявляет — const FFrameTime EndTickTime = MouseDownOp->ComputeDraggedTickTime( TimeSliderController->GetTickResolution(), TimeSliderController->GetDisplayRate(), /*bInSnapToDisplayFrame=*/false);
259 Возвращает TRange<FFrameTime>( TRangeBound<FFrameTime>::Inclusive(StartTickTime), TRangeBound<FFrameTime>::Inclusive(EndTickTime) )
```

<a id="sym-1094252"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::GetToolRange

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 265 · function

```
TRange<FFrameNumber> UE::Sequencer::SimpleView::FSimpleViewRetimeTool::GetToolRange() const
```

AST · строки 265–297

```
267 Если (!RetimeData || RetimeData->GetAnchorCount() < 2)
269   Возвращает TRange<FFrameNumber>::Empty()
272 Объявляет — FSimpleViewTimelineAnchor FirstAnchor;
273 Объявляет — const bool bHasFirstAnchor = RetimeData->GetFirstAnchor(FirstAnchor);
275 Объявляет — FSimpleViewTimelineAnchor LastAnchor;
276 Объявляет — const bool bHasLastAnchor = RetimeData->GetLastAnchor(LastAnchor);
278 Если (!bHasFirstAnchor)
280   Возвращает TRange<FFrameNumber>::Empty()
283 Объявляет — const FFrameTime StartTickTime = FirstAnchor.FrameTime;
284 Объявляет — const FFrameTime EndTickTime = bHasLastAnchor ? LastAnchor.FrameTime : StartTickTime;
286 Объявляет — FFrameNumber LowerInclusive = StartTickTime.FloorToFrame();
287 Объявляет — FFrameNumber UpperExclusive = EndTickTime.CeilToFrame();
288 Если (UpperExclusive <= LowerInclusive)
290   Записывает в UpperExclusive значение LowerInclusive + 1
293 Возвращает TRange<FFrameNumber>( TRangeBound<FFrameNumber>::Inclusive(LowerInclusive), TRangeBound<FFrameNumber>::Exclusive(UpperExclusive) )
```

<a id="sym-1094253"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::Paint

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 299 · function

```
int32 UE::Sequencer::SimpleView::FSimpleViewRetimeTool::Paint(FMouseDrawInputData & MouseDrawInput) const
```

AST · строки 299–379

```
301 Если (!RetimeData)
303   Возвращает MouseDrawInput.LayerId
306 Объявляет — const TRange<FFrameNumber> ToolRange = GetToolRange();
307 Если (!IsValidToolRange(ToolRange))
309   Возвращает MouseDrawInput.LayerId
312 Объявляет — const TSharedRef<FToolableTimeline> Timeline = GetTimelineChecked();
314 Записывает в MouseDrawInput.LayerId значение RetimeData->PaintGradients(MouseDrawInput)
316 Если (RetimeData->GetAnchorCount() > 1)
318   Записывает в MouseDrawInput.LayerId значение Lattice.Paint(MouseDrawInput.IncrementDrawLayer(), ToolRange)
321 Записывает в MouseDrawInput.LayerId значение RetimeData->PaintAnchors(MouseDrawInput.IncrementDrawLayer(10))
323 Объявляет — const float BubbleAlpha = FadeCurve.GetLerp();
325 Объявляет — const bool bShowFrameRangeBubbles = BubbleAlpha > KINDA_SMALL_NUMBER || (HoverTarget.IsSet() && HoverTarget->IsToolRangeHit()) || Lattice.IsAnyButtonHovered() || Lattice.IsAnyButtonPressed() || IsDragging();
330 Если (bShowFrameRangeBubbles)
332   Объявляет — const UToolableTimelineSettings& TimelineSettings = Timeline->GetTimelineSettings();
334   Объявляет — FDrawFrameNumberBubbleArgs DrawArgs;
335   Записывает в DrawArgs.LabelAlignment значение TimelineSettings.Settings.LabelVerticalAlignment
336   Записывает в DrawArgs.BubbleFontSize значение TimelineSettings.Settings.FrameNumberBubbleFontSize
337   Записывает в DrawArgs.BubblePadding значение TimelineSettings.Settings.FrameNumberBubblePadding
338   Записывает в DrawArgs.BubbleColor значение TimelineSettings.Settings.FrameNumberBubbleColor
339   Записывает в DrawArgs.BubbleTextColor значение TimelineSettings.Settings.FrameNumberBubbleTextColor
340   Записывает в DrawArgs.bAlignToWholeFrame значение false
341   Записывает в DrawArgs.bPreventLeadingZeros значение true
342   Записывает в DrawArgs.bTryKeepOnScreen значение true
343   Записывает в DrawArgs.AlphaOpacity значение BubbleAlpha
345   Объявляет — const FFrameNumber StartFrame = ToolRange.GetLowerBoundValue();
346   Объявляет — const FFrameNumber EndFrameExclusive = ToolRange.GetUpperBoundValue();
347   Объявляет — const FFrameNumber EndFrameInclusive = EndFrameExclusive - 1;
349   Объявляет — const TRange<FFrameNumber> StartToolRange(StartFrame, StartFrame);
350   Объявляет — const TRange<FFrameNumber> EndToolRange(EndFrameInclusive, EndFrameInclusive);
352   Объявляет — bool bShowStartBubble = false;
353   Объявляет — bool bShowEndBubble = false;
354   Объявляет — bool bShowCenterBubble = false;
355   Вызывает GetVisibleFrameBubbles(bShowStartBubble, bShowEndBubble, bShowCenterBubble)
357   Объявляет — FFrameRangeBubbleDrawer FrameBubbleDrawer(DrawArgs);
359   Если (bShowStartBubble)
361     Записывает в MouseDrawInput.LayerId значение FrameBubbleDrawer.Draw(StartToolRange, MouseDrawInput.IncrementDrawLayer())
364   Если (bShowEndBubble)
366     Записывает в MouseDrawInput.LayerId значение FrameBubbleDrawer.Draw(EndToolRange, MouseDrawInput)
369   Если (bShowCenterBubble)
372     Записывает в MouseDrawInput.LayerId значение FrameBubbleDrawer.Draw(ToolRange, MouseDrawInput.IncrementDrawLayer())
375   Возвращает MouseDrawInput.LayerId
378 Возвращает MouseDrawInput.LayerId
```

<a id="sym-1094254"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::WantsInputPrepass

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 381 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::WantsInputPrepass(const FMouseInputData & InMouseInput) const
```

AST · строки 381–385

```
383 Возвращает InMouseInput.PointerEvent.IsControlDown() && (InMouseInput.PointerEvent.GetEffectingButton() == EKeys::LeftMouseButton)
```

<a id="sym-1094255"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::IsDragging

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 387 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::IsDragging() const
```

AST · строки 387–390

```
389 Возвращает HasDelayedDrag() && MouseDownOp->IsDragging()
```

<a id="sym-1094256"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::HasHoverHit

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 392 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::HasHoverHit() const
```

AST · строки 392–395

```
394 Возвращает HoverTarget.IsSet() && HoverTarget->IsValid()
```

<a id="sym-1094257"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::CanPersistThroughChannelRecache

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 397 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::CanPersistThroughChannelRecache() const
```

AST · строки 397–400

```
399 Возвращает !MouseDownOp.IsSet() && !ActiveTransaction.IsValid()
```

<a id="sym-1094258"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnChannelModelsRecached

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 402 · function

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnChannelModelsRecached()
```

AST · строки 402–417

```
404 Вызывает Lattice.ResetButtonState()
406 Вызывает HoverTarget.Reset()
407 Вызывает ActiveDragTarget.Reset()
409 Вызывает SetFrameBubbleVisibility(false)
411 Если (RetimeData)
413   Вызывает RetimeData->ClearAnchorHighlights()
416 Вызывает UpdateSelectionFromToolRange()
```

<a id="sym-1094259"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnMouseButtonDoubleClick

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 419 · function

```
FReply UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnMouseButtonDoubleClick(SWidget & OwnerWidget,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 419–458

```
422 Если (!RetimeData)
424   Возвращает FReply::Unhandled()
427 Объявляет — const FMouseInputData MouseInput(GetTimelineChecked(), InGeometry, InPointerEvent);
428 Объявляет — const FKey EffectingButton = InPointerEvent.GetEffectingButton();
430 Если (EffectingButton == EKeys::LeftMouseButton)
432   Если (IsPendingInitialRangeCreation())
434     Объявляет — const TSharedRef<FToolableTimeSliderController> TimeSliderController = GetTimelineChecked()->GetTimeSliderController();
435     Объявляет — const TRange<double> ViewRange = TimeSliderController->GetViewRange();
436     Объявляет — const FFrameRate TickResolution = TimeSliderController->GetTickResolution();
438     Вызывает RetimeData->ResetAnchors()
439     Вызывает RetimeData->AddAnchor(TickResolution.AsFrameTime(ViewRange.GetLowerBoundValue()))
440     Вызывает RetimeData->AddAnchor(TickResolution.AsFrameTime(ViewRange.GetUpperBoundValue()))
442     Записывает в bPendingInitialRangeDrag значение false
444     Вызывает UpdateSelectionFromToolRange()
445     Вызывает SyncLatticeState()
446     Вызывает SetHoveringBasedOnDragging(MouseInput)
448     Возвращает FReply::Handled()
451   Если (AddAnchor(MouseInput))
453     Возвращает FReply::Handled()
457 Возвращает FReply::Unhandled()
```

<a id="sym-1094260"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnMouseButtonDown

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 460 · function

```
FReply UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnMouseButtonDown(SWidget & OwnerWidget,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 460–531

```
463 Записывает в bPassThroughScrubActive значение false
465 Объявляет — const bool bLeftMouseInteraction = InPointerEvent.GetEffectingButton() == EKeys::LeftMouseButton || InPointerEvent.IsMouseButtonDown(EKeys::LeftMouseButton);
467 Если (!bLeftMouseInteraction)
469   Возвращает FReply::Unhandled()
472 Объявляет — const FMouseInputData MouseInput(GetTimelineChecked(), InGeometry, InPointerEvent);
483 Если (IsPendingInitialRangeCreation())
485   Возвращает BeginInitialRangeCreation(MouseInput)
488 Объявляет — const FResolvedDragTarget NewDragTarget = ResolveDragTarget(MouseInput);
490 Записывает в bPassThroughScrubActive значение ShouldPassThroughToScrub(MouseInput, NewDragTarget)
491 Если (bPassThroughScrubActive)
495   Если (!HitTestRange(MouseInput, GetToolRange(), /*bInTestVertical=*/false))
497     Вызывает RequestClose()
500   Возвращает FReply::Unhandled()
503 Если (ShouldStartNewRangeCreation(MouseInput, NewDragTarget))
505   Возвращает RestartRangeCreation(MouseInput)
508 Если (IsDraggingOutsideToolRange(MouseInput, NewDragTarget))
510   Вызывает RequestClose()
511   Возвращает FReply::Unhandled()
514 Если (TryBeginOrRestartDrag(MouseInput, NewDragTarget))
516   Вызывает SyncLatticeState()
518   Возвращает FReply::Handled() .CaptureMouse(OwnerWidget.AsShared()) .UseHighPrecisionMouseMovement(OwnerWidget.AsShared()) .PreventThrottling()
524 Если (CanMouseInputTriggerClose(MouseInput))
526   Вызывает RequestClose()
527   Возвращает FReply::Handled()
530 Возвращает FReply::Unhandled()
```

<a id="sym-1094261"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnMouseMove

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 533 · function

```
FReply UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnMouseMove(SWidget & OwnerWidget,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 533–611

```
536 Объявляет — const FMouseInputData MouseInput(GetTimelineChecked(), InGeometry, InPointerEvent);
538 Записывает в HoverTarget значение ResolveDragTarget(MouseInput)
540 Если (bPassThroughScrubActive && !MouseDownOp.IsSet() && InPointerEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
546   Возвращает FReply::Unhandled()
549 Вызывает SyncLatticeState()
551 Объявляет — const bool bHoveringLatticeButton = Lattice.IsAnyButtonHovered() || Lattice.IsAnyButtonPressed();
553 Если (RetimeData)
555   Объявляет — const bool bClearHoveredAnchors = IsDragging() || bHoveringLatticeButton;
556   Если (bClearHoveredAnchors)
558     Вызывает RetimeData->ClearAnchorHighlights()
560   Иначе
562     Вызывает RetimeData->UpdateAnchorHighlights(MouseInput)
567 Вызывает SetHoveringBasedOnDragging(MouseInput)
569 Если (CanBeginRangeCreation())
571   Вызывает MouseDownOp->UpdateDrag(MouseInput)
573   Если (!MouseDownOp->IsDragging())
575     Вызывает MouseDownOp->ForceDragStart()
578   Вызывает UpdateInitialRangeCreationWhileDragging(MouseInput)
580   Возвращает FReply::Handled() .CaptureMouse(OwnerWidget.AsShared()) .UseHighPrecisionMouseMovement(OwnerWidget.AsShared()) .PreventThrottling()
587 Если (MouseDownOp.IsSet())
589   Объявляет — FReply Reply = FReply::Handled() .CaptureMouse(OwnerWidget.AsShared()) .UseHighPrecisionMouseMovement(OwnerWidget.AsShared()) .PreventThrottling();
594   Если (MouseDownOp->IsDragging())
596     Вызывает MouseDownOp->UpdateDrag(MouseInput)
597     Вызывает OnDrag(MouseInput)
599   Иначе
599     Если (!MouseDownOp->IsCurrentDragMode(FSimpleViewRetimeDragOperation::EDragMode::None) && MouseDownOp->AttemptDragStart(MouseInput))
602       Вызывает OnDragStart(MouseInput)
603       Вызывает MouseDownOp->UpdateDrag(MouseInput)
604       Вызывает OnDrag(MouseInput)
607   Возвращает Reply
610 Возвращает FReply::Unhandled()
```

<a id="sym-1094262"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnMouseButtonUp

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 613 · function

```
FReply UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnMouseButtonUp(SWidget & OwnerWidget,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 613–664

```
616 Записывает в bPassThroughScrubActive значение false
618 Объявляет — const FMouseInputData MouseInput(GetTimelineChecked(), InGeometry, InPointerEvent);
620 Если (!MouseDownOp.IsSet())
622   Вызывает SyncLatticeState()
623   Вызывает SetHoveringBasedOnDragging(MouseInput)
625   Возвращает FReply::Unhandled()
628 Объявляет — const TArray<FFrameTime>& AnchorStartTimes = MouseDownOp->GetAnchorStartTimes();
630 Объявляет — const bool bWasInitialRangeMode = MouseDownOp->IsCurrentDragMode(FSimpleViewRetimeDragOperation::EDragMode::None) && AnchorStartTimes.Num() >= 2;
633 Объявляет — const FFrameTime Start0 = bWasInitialRangeMode ? AnchorStartTimes[0] : FFrameTime();
634 Объявляет — const FFrameTime Start1 = bWasInitialRangeMode ? AnchorStartTimes[1] : FFrameTime();
636 Объявляет — const FVector2D AccumulatedDelta = MouseDownOp->GetAccumulatedLocalDelta();
637 Объявляет — const bool bDidActuallyDrag = !FMath::IsNearlyZero(AccumulatedDelta.X) || !FMath::IsNearlyZero(AccumulatedDelta.Y);
638 Если (bDidActuallyDrag)
640   Вызывает OnDragEnd(/*bInCommit=*/true)
642 Иначе
644   Вызывает StopDragIfPossible()
647 Объявляет — bool bRangeChanged = false;
649 Если (bWasInitialRangeMode && RetimeData && RetimeData->GetAnchorCount() >= 2)
651   Объявляет — const TArray<FSimpleViewTimelineAnchor>& Anchors = RetimeData->GetAnchors();
652   Записывает в bRangeChanged значение Anchors[0].FrameTime != Start0 || Anchors[1].FrameTime != Start1
655 Если (bWasInitialRangeMode && bRangeChanged)
657   Записывает в bPendingInitialRangeDrag значение false
660 Вызывает SyncLatticeState()
661 Вызывает SetHoveringBasedOnDragging(MouseInput)
663 Возвращает FReply::Handled().ReleaseMouseCapture()
```

<a id="sym-1094263"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnMouseLeave

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 667 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnMouseLeave(SWidget & OwnerWidget,const FPointerEvent & InPointerEvent)
```

AST · строки 667–686

```
669 Вызывает HoverTarget.Reset()
673 Если (MouseDownOp.IsSet() || IsDragging() || Lattice.IsAnyButtonPressed())
675   Завершает вызов без значения
678 Вызывает SetFrameBubbleVisibility(false)
680 Если (RetimeData && RetimeData->GetAnchorCount() > 1)
682   Вызывает RetimeData->ClearAnchorHighlights()
685 Вызывает Lattice.ResetButtonState()
```

<a id="sym-1094264"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnKeyDown

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 688 · function

```
FReply UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnKeyDown(SWidget & OwnerWidget,const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 688–700

```
691 Если (InKeyEvent.GetKey() == EKeys::Escape)
693   Вызывает StopDragIfPossible(/*bCommit=*/false)
694   Возвращает FReply::Handled()
697 Записывает в bScrubKeyDown значение CurveEditor::InputState::IsCommandPressed(FSequencerCommands::Get().ScrubTimeViewport, InKeyEvent)
699 Возвращает FReply::Unhandled()
```

<a id="sym-1094265"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnKeyUp

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 702 · function

```
FReply UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnKeyUp(SWidget & OwnerWidget,const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 702–708

```
705 Записывает в bScrubKeyDown значение false
707 Возвращает FReply::Unhandled()
```

<a id="sym-1094266"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnCursorQuery

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 711 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FCursorReply UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnCursorQuery(const SWidget & OwnerWidget,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent) const
```

AST · строки 711–743

```
714 Объявляет — const FMouseInputData MouseInput(GetTimelineChecked(), InGeometry, InPointerEvent);
716 Если (ActiveDragTarget.IsSet())
718   Выбор ветви — switch (ActiveDragTarget->HitType)
720     Ветка default
721     Ветка EResolvedMouseHit::None
722       Возвращает FCursorReply::Cursor(EMouseCursor::Default)
724     Ветка EResolvedMouseHit::ToolRange
725       Возвращает WantsInputPrepass(MouseInput) ? FCursorReply::Cursor(EMouseCursor::CardinalCross) : FCursorReply::Cursor(EMouseCursor::Default)
729     Ветка EResolvedMouseHit::AnchorBar
730     Ветка EResolvedMouseHit::SelectedAnchorBar
731       Возвращает FCursorReply::Cursor(EMouseCursor::ResizeLeftRight)
733     Ветка EResolvedMouseHit::LatticeCenterMove
734       Возвращает FCursorReply::Cursor(EMouseCursor::CardinalCross)
736     Ветка EResolvedMouseHit::LatticeLeftScale
737     Ветка EResolvedMouseHit::LatticeRightScale
738       Возвращает FCursorReply::Cursor(EMouseCursor::Default)
742 Возвращает FCursorReply::Unhandled()
```

<a id="sym-1094267"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnFocusLost

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 745 · function

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnFocusLost(SWidget & OwnerWidget,const FFocusEvent & InFocusEvent)
```

AST · строки 745–754

```
747 Вызывает HoverTarget.Reset()
751 Вызывает StopDragIfPossible(/*bInCommit*/false)
753 Вызывает Lattice.ResetButtonState()
```

<a id="sym-1094268"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnDragStart

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 756 · function

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnDragStart(const FMouseInputData & InMouseInput)
```

AST · строки 756–768

```
758 Если (!MouseDownOp.IsSet())
760   Завершает вызов без значения
763 Записывает в ActiveTransaction значение MakeUnique<FScopedTransaction>(TEXT("RetimeKeys") , LOCTEXT("RetimeKeysTransaction", "Retime Key(s)"), nullptr)
767 Вызывает RetimeData->Modify()
```

<a id="sym-1094269"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnDrag

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 770 · function

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnDrag(const FMouseInputData & InMouseInput)
```

AST · строки 770–828

```
772 Если (!ensure(MouseDownOp.IsSet()))
774   Завершает вызов без значения
777 Объявляет — const TArray<FFrameTime>& AnchorStartTimes = MouseDownOp->GetAnchorStartTimes();
778 Объявляет — const int32 AnchorCount = AnchorStartTimes.Num();
779 Если (AnchorCount <= 0 || AnchorCount != RetimeData->GetAnchorCount())
781   Завершает вызов без значения
784 Объявляет — const TSharedRef<FToolableTimeline> Timeline = GetTimelineChecked();
785 Объявляет — const TSharedRef<FToolableTimeSliderController> TimeSliderController = Timeline->GetTimeSliderController();
786 Объявляет — const bool bSnapEnabled = TimeSliderController->IsSnapEnabled();
788 Выбор ветви — switch (MouseDownOp->GetCurrentDragMode())
790   Ветка FSimpleViewRetimeDragOperation::EDragMode::None
791     Выходит из ближайшего цикла или switch — break;
793   Ветка FSimpleViewRetimeDragOperation::EDragMode::MoveAnchor
795     Вызывает OnDrag_MoveAnchors(InMouseInput, /*bInAllAnchors=*/false)
796     Если (!InMouseInput.PointerEvent.GetModifierKeys().IsShiftDown())
798       Вызывает OnDrag_RetimeKeys(InMouseInput, /*bInAllKeys=*/false, bSnapEnabled)
800     Выходит из ближайшего цикла или switch — break;
802   Ветка FSimpleViewRetimeDragOperation::EDragMode::MoveAllAnchors
803     Вызывает OnDrag_MoveAnchors(InMouseInput, /*bInAllAnchors=*/true)
804     Если (!InMouseInput.PointerEvent.GetModifierKeys().IsShiftDown())
806       Вызывает OnDrag_RetimeKeys(InMouseInput, /*bInAllKeys=*/true, bSnapEnabled)
808     Выходит из ближайшего цикла или switch — break;
810   Ветка FSimpleViewRetimeDragOperation::EDragMode::LatticeMoveAnchors
811     Вызывает OnDrag_LatticeMoveAnchors(InMouseInput, bSnapEnabled)
812     Выходит из ближайшего цикла или switch — break;
814   Ветка FSimpleViewRetimeDragOperation::EDragMode::LatticeScaleLeft
815     Вызывает OnDrag_LatticeScaleLeft(InMouseInput, bSnapEnabled)
816     Выходит из ближайшего цикла или switch — break;
818   Ветка FSimpleViewRetimeDragOperation::EDragMode::LatticeScaleRight
819     Вызывает OnDrag_LatticeScaleRight(InMouseInput, bSnapEnabled)
820     Выходит из ближайшего цикла или switch — break;
822   Ветка default
823     Вызывает checkNoEntry()
824     Выходит из ближайшего цикла или switch — break;
827 Вызывает ApplyDragResultsIfThrottleOpen(Timeline)
```

<a id="sym-1094270"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnDrag_RetimeKeys

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 830 · function

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnDrag_RetimeKeys(const FMouseInputData & InMouseInput,const bool bInIgnoreAnchorInfluences,const bool bInSnapToFrame)
```

AST · строки 830–847

```
834 Если (!HasDraggedCacheKeys())
836   Завершает вызов без значения
839 Объявляет — const TArray<FFrameTime>& AnchorStartTimes = MouseDownOp->GetAnchorStartTimes();
840 Объявляет — const FFrameTime DeltaTickFrameTime = MouseDownOp->DragPixelsToTickFrameTime(InMouseInput);
842 Объявляет — TArray<double, TInlineAllocator<16>> AnchorInfluences;
843 Вызывает RetimeData->GetAnchorInfluences(AnchorInfluences)
845 Вызывает MouseDownOp->RecomputeForMove(InMouseInput.Timeline , AnchorStartTimes, AnchorInfluences, DeltaTickFrameTime, bInIgnoreAnchorInfluences, bInSnapToFrame)
```

<a id="sym-1094271"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnDrag_MoveAnchors

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 849 · function

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnDrag_MoveAnchors(const FMouseInputData & InMouseInput,const bool bInAllAnchors)
```

AST · строки 849–863

```
851 Если (!HasPreDragData())
853   Завершает вызов без значения
856 Объявляет — const TArray<FFrameTime>& AnchorStartTimes = MouseDownOp->GetAnchorStartTimes();
857 Объявляет — const FFrameTime DeltaTickFrameTime = MouseDownOp->DragPixelsToTickFrameTime(InMouseInput);
859 Вызывает RetimeData->MoveSelectedAnchorTimes(AnchorStartTimes, DeltaTickFrameTime, bInAllAnchors)
862 Вызывает RetimeData->SortAnchorsByTime(InMouseInput.Timeline)
```

<a id="sym-1094272"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnDrag_LatticeScaleLeft

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 865 · function

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnDrag_LatticeScaleLeft(const FMouseInputData & InMouseInput,const bool bInSnapToFrame)
```

AST · строки 865–883

```
867 Если (!HasPreDragData())
869   Завершает вызов без значения
872 Объявляет — const TArray<FFrameTime>& AnchorStartTimes = MouseDownOp->GetAnchorStartTimes();
873 Объявляет — const FFrameTime DeltaTickFrameTime = MouseDownOp->DragPixelsToTickFrameTime(InMouseInput);
875 Объявляет — TArray<FFrameTime> NewAnchorTimes;
876 Если (!BuildScaledAnchorTimes(InMouseInput.Timeline, AnchorStartTimes, /*bLockRightSide=*/true, DeltaTickFrameTime, NewAnchorTimes))
878   Завершает вызов без значения
881 Вызывает ApplyAnchorTimes(InMouseInput.Timeline, NewAnchorTimes)
882 Вызывает OnDrag_RetimeKeysFromAnchorTimes(InMouseInput, AnchorStartTimes, NewAnchorTimes, bInSnapToFrame)
```

<a id="sym-1094273"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnDrag_LatticeScaleRight

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 885 · function

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnDrag_LatticeScaleRight(const FMouseInputData & InMouseInput,const bool bInSnapToFrame)
```

AST · строки 885–903

```
887 Если (!HasPreDragData())
889   Завершает вызов без значения
892 Объявляет — const TArray<FFrameTime>& AnchorStartTimes = MouseDownOp->GetAnchorStartTimes();
893 Объявляет — const FFrameTime DeltaTickFrameTime = MouseDownOp->DragPixelsToTickFrameTime(InMouseInput);
895 Объявляет — TArray<FFrameTime> NewAnchorTimes;
896 Если (!BuildScaledAnchorTimes(InMouseInput.Timeline, AnchorStartTimes, /*bLockRightSide=*/false, DeltaTickFrameTime, NewAnchorTimes))
898   Завершает вызов без значения
901 Вызывает ApplyAnchorTimes(InMouseInput.Timeline, NewAnchorTimes)
902 Вызывает OnDrag_RetimeKeysFromAnchorTimes(InMouseInput, AnchorStartTimes, NewAnchorTimes, bInSnapToFrame)
```

<a id="sym-1094274"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnDrag_LatticeMoveAnchors

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 905 · function

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnDrag_LatticeMoveAnchors(const FMouseInputData & InMouseInput,const bool bInSnapToFrame)
```

AST · строки 905–923

```
907 Если (!HasPreDragData())
909   Завершает вызов без значения
912 Объявляет — const TArray<FFrameTime>& AnchorStartTimes = MouseDownOp->GetAnchorStartTimes();
913 Объявляет — const FFrameTime DeltaTickFrameTime = MouseDownOp->DragPixelsToTickFrameTime(InMouseInput);
915 Объявляет — TArray<FFrameTime> NewAnchorTimes;
916 Если (!BuildMovedAnchorTimes(AnchorStartTimes, DeltaTickFrameTime, NewAnchorTimes))
918   Завершает вызов без значения
921 Вызывает ApplyAnchorTimes(InMouseInput.Timeline, NewAnchorTimes)
922 Вызывает OnDrag_RetimeKeys(InMouseInput, /*bInIgnoreAnchorInfluences=*/true, bInSnapToFrame)
```

<a id="sym-1094275"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnDrag_RetimeKeysFromAnchorTimes

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 925 · function

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnDrag_RetimeKeysFromAnchorTimes(const FMouseInputData & InMouseInput,const TArray<FFrameTime> & InOriginalAnchorTimes,const TArray<FFrameTime> & InNewAnchorTimes,const bool bInSnapToFrame)
```

AST · строки 925–954

```
930 Если (!HasPreDragData())
932   Завершает вызов без значения
935 Объявляет — const int32 OriginalAnchorCount = InOriginalAnchorTimes.Num();
936 Объявляет — const int32 NewAnchorCount = InNewAnchorTimes.Num();
938 Если (!ensure(OriginalAnchorCount == NewAnchorCount))
940   Завершает вызов без значения
943 Если (!ensure(OriginalAnchorCount >= 2))
945   Завершает вызов без значения
948 Если (!ensure(RetimeData->GetAnchorCount() == NewAnchorCount))
950   Завершает вызов без значения
953 Вызывает MouseDownOp->RecomputeFromAnchorTimes(InMouseInput.Timeline, InNewAnchorTimes, bInSnapToFrame)
```

<a id="sym-1094276"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnDragEnd

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 956 · function

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnDragEnd(const bool bInCommit)
```

AST · строки 956–988

```
958 Если (MouseDownOp.IsSet())
960   Объявляет — const TSharedRef<FToolableTimeline> Timeline = GetTimelineChecked();
963   Если (bInCommit)
969     Вызывает UpdateKeyTimeThrottle.NotifyActivity()
970     Вызывает UpdateKeyTimes(Timeline, /*bInNotifyMovieSceneDataChanged=*/false)
972     Вызывает RemoveDuplicateKeysForRetimedKeys(MouseDownOp->GetChannelCache())
974     Если (const TSharedPtr<FSequencer> Sequencer = Timeline->GetSequencer())
976       Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
979   Иначе
981     Вызывает RestoreInitialDragState(Timeline)
984   Вызывает UpdateSelectionFromToolRange()
987 Вызывает ResetDragOperation()
```

<a id="sym-1094277"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::StopDragIfPossible

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 990 · function

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::StopDragIfPossible(const bool bInCommit)
```

AST · строки 990–1006

```
992 Если (!MouseDownOp.IsSet() || !MouseDownOp->HasDragOp())
994   Завершает вызов без значения
997 Объявляет — const FVector2D AccumulatedDelta = MouseDownOp->GetAccumulatedLocalDelta();
998 Объявляет — const bool bDidActuallyDrag = !FMath::IsNearlyZero(AccumulatedDelta.X) || !FMath::IsNearlyZero(AccumulatedDelta.Y);
999 Если (MouseDownOp->IsDragging() || bDidActuallyDrag)
1001   Вызывает OnDragEnd(bInCommit)
1002   Завершает вызов без значения
1005 Вызывает ResetDragOperation()
```

<a id="sym-1094278"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::HitTestRange

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 1008 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::HitTestRange(const FMouseInputData & InMouseInput,const TRange<FFrameNumber> & InRange,const bool bInTestVertical) const
```

AST · строки 1008–1054

```
1011 Если (!IsValidToolRange(InRange))
1013   Возвращает false
1016 Объявляет — static constexpr double DragToleranceSlateUnits = 0.0;
1017 Объявляет — static constexpr double MouseTolerance = 0.0;
1018 Объявляет — constexpr double TotalTolerance = DragToleranceSlateUnits + MouseTolerance;
1020 Объявляет — const FVector2D LocalGeometrySize = InMouseInput.Geometry.GetLocalSize();
1021 Объявляет — const FVector2D PointerPosition = InMouseInput.PointerEvent.GetScreenSpacePosition();
1022 Объявляет — const FVector2D HitTestPixel = InMouseInput.Geometry.AbsoluteToLocal(PointerPosition);
1024 Объявляет — const TSharedRef<FToolableTimeSliderController> TimeSliderController = InMouseInput.Timeline->GetTimeSliderController();
1025 Объявляет — const FFrameRate TickResolution = TimeSliderController->GetTickResolution();
1027 Объявляет — auto HitTestLowerBounds = [&InMouseInput, &InRange, &HitTestPixel, TotalTolerance, &TickResolution]() -> bool { const double RangeStartSeconds = TickResolution.AsSeconds(InRange.GetLowerBoundValue()); const float RangeStartPixel = InMouseInput.RangeToScreen.InputToLocalX(RangeStartSeconds); return HitTestPixel.X >= (RangeStartPixel - TotalTolerance); };
1034 Объявляет — auto HitTestUpperBounds = [&InMouseInput, &InRange, &HitTestPixel, TotalTolerance, &TickResolution]() -> bool { const double RangeEndSeconds = TickResolution.AsSeconds(InRange.GetUpperBoundValue()); const float RangeEndPixel = InMouseInput.RangeToScreen.InputToLocalX(RangeEndSeconds); return HitTestPixel.X <= (RangeEndPixel + TotalTolerance); };
1041 Объявляет — const bool bPassLowerBoundsX = InRange.HasLowerBound() ? HitTestLowerBounds() : true;
1042 Объявляет — const bool bPassUpperBoundsX = InRange.HasUpperBound() ? HitTestUpperBounds() : true;
1044 Если (!bInTestVertical)
1046   Возвращает bPassLowerBoundsX && bPassUpperBoundsX
1049 Объявляет — const bool bPassLowerBoundsY = HitTestPixel.Y >= 0.f;
1050 Объявляет — const bool bPassUpperBoundsY = HitTestPixel.Y <= LocalGeometrySize.Y;
1052 Возвращает bPassLowerBoundsX && bPassUpperBoundsX && bPassLowerBoundsY && bPassUpperBoundsY
```

<a id="sym-1094279"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::HitTestRange::__anon94b1f42d0202

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 1028 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::HitTestRange::__anon94b1f42d0202()
```

Лямбда AST · строки 1028–1032

```
1027 Захват лямбды — [&InMouseInput, &InRange, &HitTestPixel, TotalTolerance, &TickResolution]
1029 Объявляет — const double RangeStartSeconds = TickResolution.AsSeconds(InRange.GetLowerBoundValue());
1030 Объявляет — const float RangeStartPixel = InMouseInput.RangeToScreen.InputToLocalX(RangeStartSeconds);
1031 Возвращает HitTestPixel.X >= (RangeStartPixel - TotalTolerance)
```

<a id="sym-1094280"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::HitTestRange::__anon94b1f42d0302

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 1035 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::HitTestRange::__anon94b1f42d0302()
```

Лямбда AST · строки 1035–1039

```
1034 Захват лямбды — [&InMouseInput, &InRange, &HitTestPixel, TotalTolerance, &TickResolution]
1036 Объявляет — const double RangeEndSeconds = TickResolution.AsSeconds(InRange.GetUpperBoundValue());
1037 Объявляет — const float RangeEndPixel = InMouseInput.RangeToScreen.InputToLocalX(RangeEndSeconds);
1038 Возвращает HitTestPixel.X <= (RangeEndPixel + TotalTolerance)
```

<a id="sym-1094281"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::UpdateKeyTimes

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 1056 · function

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::UpdateKeyTimes(const TSharedRef<FToolableTimeline> & InTimeline,const bool bInNotifyMovieSceneDataChanged)
```

AST · строки 1056–1064

```
1058 Если (!HasDraggedCacheKeys())
1060   Завершает вызов без значения
1063 Вызывает MouseDownOp->GetChannelCache().ApplyKeyTimes(InTimeline, bInNotifyMovieSceneDataChanged)
```

<a id="sym-1094282"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::CreateMouseDragOperation

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 1066 · function

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::CreateMouseDragOperation(const FMouseInputData & InMouseInput,const FResolvedDragTarget & InTarget)
```

AST · строки 1066–1089

```
1068 Если (!RetimeData)
1070   Завершает вызов без значения
1073 Объявляет — const bool bAllowBegin = InTarget.IsValid() || InTarget.bAllowNoneDragMode;
1074 Если (!bAllowBegin)
1076   Завершает вызов без значения
1079 Объявляет — const TSharedRef<FToolableTimeSliderController> TimeSliderController = InMouseInput.Timeline->GetTimeSliderController();
1081 Вызывает MouseDownOp.Emplace( InMouseInput, GetToolRange(), TimeSliderController->GetViewRange(), InTarget.DragMode, RetimeData->GetSortedAnchorTimes())
1088 Записывает в ActiveDragTarget значение InTarget
```

<a id="sym-1094283"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::ResetDragOperation

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 1091 · function

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::ResetDragOperation()
```

AST · строки 1091–1106

```
1093 Вызывает UpdateKeyTimeThrottle.Reset()
1094 Вызывает UpdateKeyTimeThrottle.NotifyActivity()
1096 Вызывает ActiveTransaction.Reset()
1098 Записывает в bPassThroughScrubActive значение false
1100 Вызывает Lattice.ResetButtonState()
1102 Вызывает MouseDownOp.Reset()
1104 Вызывает HoverTarget.Reset()
1105 Вызывает ActiveDragTarget.Reset()
```

<a id="sym-1094284"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::HasMouseDownOp

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 1108 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::HasMouseDownOp() const
```

Возвращает результат MouseDownOp.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1108–1111

```
1110 Возвращает MouseDownOp.IsSet()
```

<a id="sym-1094285"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::HasDelayedDrag

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 1113 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::HasDelayedDrag() const
```

AST · строки 1113–1116

```
1115 Возвращает HasMouseDownOp() && MouseDownOp->HasDragOp()
```

<a id="sym-1094286"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::HasPreDragData

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 1118 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::HasPreDragData() const
```

AST · строки 1118–1121

```
1120 Возвращает RetimeData && HasDelayedDrag()
```

<a id="sym-1094287"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::HasDraggedCacheKeys

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 1123 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::HasDraggedCacheKeys() const
```

AST · строки 1123–1127

```
1125 Возвращает HasPreDragData() && MouseDownOp->HasCachedKeys()
```

<a id="sym-1094288"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::ResolveDragTarget

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 1129 · function

```
FSimpleViewRetimeTool::FResolvedDragTarget UE::Sequencer::SimpleView::FSimpleViewRetimeTool::ResolveDragTarget(const FMouseInputData & InMouseInput) const
```

AST · строки 1129–1196

```
1131 Объявляет — FResolvedDragTarget Result;
1133 Если (!RetimeData)
1135   Возвращает Result
1138 Объявляет — const TRange<FFrameNumber> ToolRange = GetToolRange();
1140 Записывает в Result.bWantsAddToSelection значение InMouseInput.PointerEvent.IsShiftDown()
1141 Записывает в Result.bWantsRemoveFromSelection значение InMouseInput.PointerEvent.IsAltDown()
1144 Если (RetimeData->GetAnchorCount() > 1)
1146   Выбор ветви — switch (Lattice.HitTestHandle(InMouseInput, ToolRange))
1148     Ветка FSimpleViewRetimeToolLattice::ELatticeButtonType::LeftScale
1149       Записывает в Result.HitType значение EResolvedMouseHit::LatticeLeftScale
1150       Записывает в Result.DragMode значение FSimpleViewRetimeDragOperation::EDragMode::LatticeScaleLeft
1151       Возвращает Result
1153     Ветка FSimpleViewRetimeToolLattice::ELatticeButtonType::CenterMove
1154       Записывает в Result.HitType значение EResolvedMouseHit::LatticeCenterMove
1155       Записывает в Result.DragMode значение FSimpleViewRetimeDragOperation::EDragMode::LatticeMoveAnchors
1156       Возвращает Result
1158     Ветка FSimpleViewRetimeToolLattice::ELatticeButtonType::RightScale
1159       Записывает в Result.HitType значение EResolvedMouseHit::LatticeRightScale
1160       Записывает в Result.DragMode значение FSimpleViewRetimeDragOperation::EDragMode::LatticeScaleRight
1161       Возвращает Result
1163     Ветка FSimpleViewRetimeToolLattice::ELatticeButtonType::None
1164     Ветка default
1165       Выходит из ближайшего цикла или switch — break;
1170 Объявляет — const int32 HoveredAnchorIndex = RetimeData->GetIndexOfAnchorBarUnderPointer(InMouseInput);
1171 Если (HoveredAnchorIndex != INDEX_NONE)
1173   Записывает в Result.AnchorIndex значение HoveredAnchorIndex
1174   Записывает в Result.DragMode значение FSimpleViewRetimeDragOperation::EDragMode::MoveAnchor
1175   Записывает в Result.HitType значение RetimeData->IsAnchorSelected(HoveredAnchorIndex) ? EResolvedMouseHit::SelectedAnchorBar : EResolvedMouseHit::AnchorBar
1177   Возвращает Result
1181 Объявляет — const bool bHitToolRange = HitTestRange(InMouseInput, ToolRange, /*bInHitTestVertical=*/true);
1182 Если (bHitToolRange)
1184   Если (ShouldIgnoreToolRangeDragInput(InMouseInput))
1186     Возвращает Result
1189   Записывает в Result.HitType значение EResolvedMouseHit::ToolRange
1190   Записывает в Result.DragMode значение FSimpleViewRetimeDragOperation::EDragMode::MoveAllAnchors
1192   Возвращает Result
1195 Возвращает Result
```

<a id="sym-1094289"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::ApplySelectionForResolvedTarget

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 1198 · function

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::ApplySelectionForResolvedTarget(const FMouseInputData & InMouseInput,const FResolvedDragTarget & InTarget)
```

AST · строки 1198–1213

```
1200 Если (!RetimeData || !InTarget.IsAnchorTarget())
1202   Завершает вызов без значения
1205 Если (!InTarget.IsSelectedAnchorTarget() && !InTarget.bWantsAddToSelection && !InTarget.bWantsRemoveFromSelection)
1209   Вызывает RetimeData->ClearAnchorSelection()
1212 Вызывает RetimeData->SelectAnchorByIndex(InTarget.AnchorIndex, InTarget.bWantsAddToSelection, InTarget.bWantsRemoveFromSelection)
```

<a id="sym-1094290"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::IsPendingInitialRangeCreation

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 1215 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::IsPendingInitialRangeCreation() const
```

AST · строки 1215–1221

```
1217 Возвращает bPendingInitialRangeDrag && !MouseDownOp.IsSet() && RetimeData && RetimeData->GetAnchorCount() == 2
```

<a id="sym-1094291"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::BeginInitialRangeCreation

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 1223 · function

```
FReply UE::Sequencer::SimpleView::FSimpleViewRetimeTool::BeginInitialRangeCreation(const FMouseInputData & InMouseInput)
```

AST · строки 1223–1253

```
1225 Записывает в bPendingInitialRangeDrag значение false
1227 Объявляет — FResolvedDragTarget InitialTarget;
1228 Записывает в InitialTarget.DragMode значение FSimpleViewRetimeDragOperation::EDragMode::None
1229 Записывает в InitialTarget.bAllowNoneDragMode значение true
1231 Вызывает CreateMouseDragOperation(InMouseInput, InitialTarget)
1233 Если (!MouseDownOp.IsSet() || !RetimeData || RetimeData->GetAnchorCount() < 2)
1235   Вызывает ResetDragOperation()
1237   Возвращает FReply::Unhandled()
1241 Объявляет — const FFrameTime InitialRangeStartTime = MouseDownOp->GetInitialTickTime();
1242 Вызывает RetimeData->SetFirstAnchor(InitialRangeStartTime)
1243 Вызывает RetimeData->SetLastAnchor(InitialRangeStartTime)
1245 Вызывает MouseDownOp->ForceDragStart()
1247 Вызывает SyncLatticeState()
1249 Возвращает FReply::Handled() .CaptureMouse(InMouseInput.OwnerWidget) .UseHighPrecisionMouseMovement(InMouseInput.OwnerWidget) .PreventThrottling()
```

<a id="sym-1094292"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::UpdateInitialRangeCreationWhileDragging

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 1255 · function

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::UpdateInitialRangeCreationWhileDragging(const FMouseInputData & InMouseInput)
```

AST · строки 1255–1294

```
1257 Если (!RetimeData || !HasMouseDownOp())
1259   Завершает вызов без значения
1262 Объявляет — const TArray<FFrameTime>& AnchorStartTimes = MouseDownOp->GetAnchorStartTimes();
1263 Если (AnchorStartTimes.Num() < 2)
1265   Завершает вызов без значения
1268 Объявляет — const TSharedRef<FToolableTimeSliderController> TimeSliderController = InMouseInput.Timeline->GetTimeSliderController();
1269 Объявляет — const FFrameRate TickResolution = TimeSliderController->GetTickResolution();
1270 Объявляет — const FFrameRate DisplayRate = TimeSliderController->GetDisplayRate();
1273 Объявляет — const FFrameTime FixedTickTime = AnchorStartTimes[0];
1275 Объявляет — const FFrameTime DraggedTickTime = MouseDownOp->GetAccumulatedTickTime(InMouseInput, /*bInSnapEnabled=*/false);
1277 Объявляет — const FFrameNumber FixedDisplayFrame = FFrameRate::TransformTime(FixedTickTime, TickResolution, DisplayRate).FloorToFrame();
1280 Объявляет — const FFrameNumber DraggedDisplayFrame = FFrameRate::TransformTime(DraggedTickTime, TickResolution, DisplayRate).FloorToFrame();
1283 Объявляет — const FFrameNumber StartDisplayFrame = FMath::Min(FixedDisplayFrame, DraggedDisplayFrame);
1284 Объявляет — const FFrameNumber EndExclusiveDisplayFrame = FMath::Max(FixedDisplayFrame, DraggedDisplayFrame) + 1;
1286 Объявляет — const FFrameTime StartTick = FFrameRate::TransformTime(FFrameTime(StartDisplayFrame), DisplayRate, TickResolution);
1289 Объявляет — const FFrameTime EndExclusiveTick = FFrameRate::TransformTime(FFrameTime(EndExclusiveDisplayFrame), DisplayRate, TickResolution);
1292 Вызывает RetimeData->SetFirstAnchor(StartTick)
1293 Вызывает RetimeData->SetLastAnchor(EndExclusiveTick)
```

<a id="sym-1094293"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::ShouldPassThroughToScrub

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 1296 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::ShouldPassThroughToScrub(const FMouseInputData & InMouseInput,const FResolvedDragTarget & InTarget) const
```

AST · строки 1296–1310

```
1298 Если (!RetimeData || MouseDownOp.IsSet() || InTarget.IsLatticeTarget() || InTarget.IsAnchorTarget() || !HitTestRange(InMouseInput, GetToolRange(), /*bInTestVertical=*/false) || WantsInputPrepass(InMouseInput) || ToolFactoryWantsToActivate(InMouseInput))
1306   Возвращает false
1309 Возвращает CurveEditor::InputState::IsScrubTimeCommandPressed(FSequencerCommands::Get().ScrubTimeViewport)
```

<a id="sym-1094294"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::ShouldStartNewRangeCreation

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 1312 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::ShouldStartNewRangeCreation(const FMouseInputData & InMouseInput,const FResolvedDragTarget & InTarget) const
```

AST · строки 1312–1327

```
1314 Если (!RetimeData || !ToolFactoryWantsToActivate(InMouseInput))
1316   Возвращает false
1321 Если (InTarget.IsAnchorTarget() || InTarget.IsLatticeTarget())
1323   Возвращает false
1326 Возвращает true
```

<a id="sym-1094295"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::RestartRangeCreation

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 1329 · function

```
FReply UE::Sequencer::SimpleView::FSimpleViewRetimeTool::RestartRangeCreation(const FMouseInputData & MouseInput)
```

AST · строки 1329–1364

```
1331 Если (!RetimeData)
1333   Возвращает FReply::Unhandled()
1336 Вызывает StopDragIfPossible()
1338 Объявляет — const TSharedRef<FToolableTimeSliderController> TimeSliderController = MouseInput.Timeline->GetTimeSliderController();
1340 Объявляет — const FFrameTime ClickTime = TimeSliderController->ComputeMouseFrameTime(MouseInput, /*bInCheckSnapping=*/true);
1342 Вызывает RetimeData->ResetAnchors()
1343 Вызывает RetimeData->AddAnchor(ClickTime)
1344 Вызывает RetimeData->AddAnchor(ClickTime)
1346 Объявляет — FResolvedDragTarget InitialTarget;
1347 Записывает в InitialTarget.DragMode значение FSimpleViewRetimeDragOperation::EDragMode::None
1348 Записывает в InitialTarget.bAllowNoneDragMode значение true
1350 Вызывает CreateMouseDragOperation(MouseInput, InitialTarget)
1352 Если (!MouseDownOp.IsSet())
1354   Вызывает ResetDragOperation()
1355   Возвращает FReply::Unhandled()
1358 Вызывает MouseDownOp->ForceDragStart()
1360 Возвращает FReply::Handled() .CaptureMouse(MouseInput.OwnerWidget) .UseHighPrecisionMouseMovement(MouseInput.OwnerWidget) .PreventThrottling()
```

<a id="sym-1094296"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::IsDraggingOutsideToolRange

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 1366 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::IsDraggingOutsideToolRange(const FMouseInputData & InMouseInput,const FResolvedDragTarget & InTarget) const
```

AST · строки 1366–1372

```
1368 Возвращает RetimeData && RetimeData->GetAnchorCount() >= 2 && !InTarget.IsValid() && !HitTestRange(InMouseInput, GetToolRange(), /*bInTestVertical=*/false)
```

<a id="sym-1094297"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::TryBeginOrRestartDrag

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 1374 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::TryBeginOrRestartDrag(const FMouseInputData & InMouseInput,const FResolvedDragTarget & InTarget)
```

AST · строки 1374–1395

```
1376 Если (!InTarget.IsValid())
1378   Возвращает false
1381 Если (ActiveDragTarget.IsSet() && ActiveDragTarget->HasSameDragIdentity(InTarget))
1383   Возвращает false
1386 Если (MouseDownOp.IsSet())
1388   Вызывает StopDragIfPossible()
1391 Вызывает ApplySelectionForResolvedTarget(InMouseInput, InTarget)
1392 Вызывает CreateMouseDragOperation(InMouseInput, InTarget)
1394 Возвращает MouseDownOp.IsSet()
```

<a id="sym-1094298"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::CanMouseInputTriggerClose

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 1397 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::CanMouseInputTriggerClose(const FMouseInputData & InMouseInput) const
```

AST · строки 1397–1417

```
1399 Если (!RetimeData || RetimeData->GetAnchorCount() <= 0 || InMouseInput.PointerEvent.GetEffectingButton() == EKeys::RightMouseButton)
1403   Возвращает false
1406 Объявляет — const TRange<FFrameNumber> ToolRange = GetToolRange();
1410 Если (RetimeData->GetAnchorCount() > 1 && Lattice.HitTestHandle(InMouseInput, ToolRange) != FSimpleViewRetimeToolLattice::ELatticeButtonType::None)
1413   Возвращает false
1416 Возвращает ActiveDragTarget.IsSet() && !ActiveDragTarget->IsToolRangeHit()
```

<a id="sym-1094299"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::CanBeginRangeCreation

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 1419 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::CanBeginRangeCreation() const
```

AST · строки 1419–1424

```
1421 Возвращает HasMouseDownOp() && MouseDownOp->IsCurrentDragMode(FSimpleViewRetimeDragOperation::EDragMode::None) && MouseDownOp->GetAnchorStartTimes().Num() >= 2
```

<a id="sym-1094300"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::AddAnchor

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 1426 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::AddAnchor(const FMouseInputData & InMouseInput)
```

AST · строки 1426–1446

```
1428 Объявляет — const TSharedRef<FToolableTimeSliderController> TimeSliderController = InMouseInput.Timeline->GetTimeSliderController();
1430 Объявляет — const FFrameTime MouseFrameTime = TimeSliderController->ComputeMouseFrameTime(InMouseInput, /*bInCheckSnapping=*/true);
1432 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddAnchorTransaction", "Add Retiming Anchor"));
1434 Вызывает RetimeData->Modify()
1436 Если (!ensure(RetimeData->AddAnchor(MouseFrameTime)))
1438   Вызывает Transaction.Cancel()
1439   Возвращает false
1443 Вызывает RetimeData->SortAnchorsByTime(InMouseInput.Timeline)
1445 Возвращает true
```

<a id="sym-1094301"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::RemoveAnchors

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 1448 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::RemoveAnchors(const TSet<int32> & InAnchorIndices,const bool bInCloseToolIfNoAnchors)
```

AST · строки 1448–1470

```
1450 Если (!RetimeData || InAnchorIndices.IsEmpty())
1452   Возвращает false
1455 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveAnchorsTransaction", "Remove Retiming Anchor(s)"));
1457 Вызывает RetimeData->Modify()
1459 Перебор — for (const int32 Index : InAnchorIndices)
1461   Вызывает RetimeData->RemoveAnchor(Index)
1464 Если (bInCloseToolIfNoAnchors && RetimeData->GetAnchorCount() == 0)
1466   Вызывает RequestClose()
1469 Возвращает true
```

<a id="sym-1094302"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::SetHoveringBasedOnDragging

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 1472 · function

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::SetHoveringBasedOnDragging(const FMouseInputData & InMouseInput)
```

AST · строки 1472–1485

```
1474 Объявляет — const bool bIsDragging = IsDragging();
1475 Если (bIsDragging)
1478   Вызывает SetFrameBubbleVisibility(true)
1480   Завершает вызов без значения
1483 Объявляет — const bool bShowHovering = HoverTarget.IsSet() && ShouldShowFrameBubbleForHoverTarget();
1484 Вызывает SetFrameBubbleVisibility(bShowHovering)
```

<a id="sym-1094303"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::BuildScaledAnchorTimes

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 1487 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::BuildScaledAnchorTimes(const TSharedRef<FToolableTimeline> & InTimeline,const TArray<FFrameTime> & InOriginalAnchorTimes,const bool bLockRightSide,const FFrameTime & InDragDeltaTime,TArray<FFrameTime> & OutNewAnchorTimes) const
```

AST · строки 1487–1544

```
1493 Вызывает OutNewAnchorTimes.Reset()
1495 Объявляет — const int32 AnchorCount = InOriginalAnchorTimes.Num();
1496 Если (AnchorCount < 2)
1498   Возвращает false
1501 Объявляет — const FFrameTime OriginalStart = InOriginalAnchorTimes[0];
1502 Объявляет — const FFrameTime OriginalEnd = InOriginalAnchorTimes.Last();
1504 Объявляет — const FFrameTime OriginalSpan = OriginalEnd - OriginalStart;
1505 Если (OriginalSpan <= FFrameTime(0))
1507   Возвращает false
1511 Объявляет — const FFrameTime MinSpan(1);
1513 Объявляет — FFrameTime NewStart = OriginalStart;
1514 Объявляет — FFrameTime NewEnd = OriginalEnd;
1516 Если (bLockRightSide)
1518   Объявляет — const FFrameTime CandidateStart = OriginalStart + InDragDeltaTime;
1519   Объявляет — const FFrameTime MaxStart = OriginalEnd - MinSpan;
1520   Записывает в NewStart значение (CandidateStart < MaxStart) ? CandidateStart : MaxStart
1522 Иначе
1524   Объявляет — const FFrameTime CandidateEnd = OriginalEnd + InDragDeltaTime;
1525   Объявляет — const FFrameTime MinEnd = OriginalStart + MinSpan;
1526   Записывает в NewEnd значение (CandidateEnd > MinEnd) ? CandidateEnd : MinEnd
1529 Вызывает OutNewAnchorTimes.SetNumUninitialized(AnchorCount)
1531 Объявляет — const double OriginalStartDecimal = OriginalStart.AsDecimal();
1532 Объявляет — const double OriginalSpanDecimal = OriginalSpan.AsDecimal();
1533 Объявляет — const double NewStartDecimal = NewStart.AsDecimal();
1534 Объявляет — const double NewEndDecimal = NewEnd.AsDecimal();
1536 Цикл — for (int32 Index = 0; Index < AnchorCount; ++Index)
1538   Объявляет — const double Alpha = (InOriginalAnchorTimes[Index].AsDecimal() - OriginalStartDecimal) / OriginalSpanDecimal;
1539   Объявляет — const double NewTimeDecimal = FMath::Lerp(NewStartDecimal, NewEndDecimal, Alpha);
1540   Записывает в OutNewAnchorTimes[Index] значение FFrameTime::FromDecimal(NewTimeDecimal)
1543 Возвращает true
```

<a id="sym-1094304"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::BuildMovedAnchorTimes

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 1546 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::BuildMovedAnchorTimes(const TArray<FFrameTime> & InOriginalAnchorTimes,const FFrameTime & InDragDeltaTime,TArray<FFrameTime> & OutNewAnchorTimes) const
```

AST · строки 1546–1564

```
1549 Вызывает OutNewAnchorTimes.Reset()
1551 Если (InOriginalAnchorTimes.IsEmpty())
1553   Возвращает false
1556 Вызывает OutNewAnchorTimes.SetNumUninitialized(InOriginalAnchorTimes.Num())
1558 Цикл — for (int32 Index = 0; Index < InOriginalAnchorTimes.Num(); ++Index)
1560   Записывает в OutNewAnchorTimes[Index] значение InOriginalAnchorTimes[Index] + InDragDeltaTime
1563 Возвращает true
```

<a id="sym-1094305"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::ApplyAnchorTimes

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 1566 · function

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::ApplyAnchorTimes(const TSharedRef<FToolableTimeline> & InTimeline,const TArray<FFrameTime> & InNewAnchorTimes)
```

AST · строки 1566–1576

```
1569 Если (!RetimeData)
1571   Завершает вызов без значения
1575 Вызывает RetimeData->SetAnchorTimes(InNewAnchorTimes)
```

<a id="sym-1094306"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::ApplyDragResultsIfThrottleOpen

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 1578 · function

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::ApplyDragResultsIfThrottleOpen(const TSharedRef<FToolableTimeline> & InTimeline,const bool bInForceApply)
```

AST · строки 1578–1592

```
1580 Объявляет — const bool bUseThrottledUpdates = InTimeline->GetTimelineSettings().Settings.bUseThrottledUpdates;
1581 Объявляет — const bool bShouldApplyNow = !bUseThrottledUpdates || bInForceApply || UpdateKeyTimeThrottle.ShouldApply();
1584 Если (!bShouldApplyNow)
1586   Завершает вызов без значения
1589 Вызывает UpdateKeyTimeThrottle.NotifyActivity()
1591 Вызывает UpdateKeyTimes(InTimeline, /*bInNotifyMovieSceneDataChanged=*/bInForceApply)
```

<a id="sym-1094307"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::RestoreInitialDragState

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 1594 · function

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::RestoreInitialDragState(const TSharedRef<FToolableTimeline> & InTimeline)
```

AST · строки 1594–1613

```
1596 Если (!MouseDownOp.IsSet())
1598   Завершает вызов без значения
1601 Если (RetimeData)
1603   Объявляет — const TArray<FFrameTime>& AnchorStartTimes = MouseDownOp->GetAnchorStartTimes();
1604   Если (AnchorStartTimes.Num() == RetimeData->GetAnchorCount())
1606     Вызывает ApplyAnchorTimes(InTimeline, AnchorStartTimes)
1610 Вызывает MouseDownOp->RestoreInitialKeyTimes()
1612 Вызывает UpdateKeyTimes(InTimeline)
```

<a id="sym-1094308"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::RemoveSelectedAnchors

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 1615 · function

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::RemoveSelectedAnchors()
```

AST · строки 1615–1629

```
1617 Если (!RetimeData)
1619   Завершает вызов без значения
1622 Объявляет — const TSet<int32> SelectedAnchorIndices = RetimeData->GetSelectedAnchorIndices();
1623 Если (SelectedAnchorIndices.IsEmpty())
1625   Завершает вызов без значения
1628 Вызывает RemoveAnchors(SelectedAnchorIndices)
```

<a id="sym-1094309"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::ShouldIgnoreToolRangeDragInput

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 1631 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::ShouldIgnoreToolRangeDragInput(const FMouseInputData & InMouseInput) const
```

AST · строки 1631–1635

```
1633 Возвращает InMouseInput.PointerEvent.IsShiftDown() || (InMouseInput.PointerEvent.IsAltDown() && !InMouseInput.PointerEvent.IsControlDown())
```

<a id="sym-1094310"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::SyncLatticeState

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 1637 · function

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::SyncLatticeState()
```

AST · строки 1637–1685

```
1639 Если (!RetimeData || RetimeData->GetAnchorCount() <= 1)
1641   Вызывает Lattice.ResetButtonState()
1642   Завершает вызов без значения
1645 Если (MouseDownOp.IsSet())
1648   Если (ActiveDragTarget.IsSet() && ActiveDragTarget->IsLatticeTarget())
1650     Вызывает Lattice.SetPressedButton(ToLatticeButtonType(ActiveDragTarget.GetValue()))
1652     Завершает вызов без значения
1656   Если (MouseDownOp->IsCurrentDragMode(FSimpleViewRetimeDragOperation::EDragMode::None) && MouseDownOp->GetAnchorStartTimes().Num() >= 2)
1659     Объявляет — const double DragDeltaX = MouseDownOp->GetAccumulatedLocalDelta().X;
1660     Если (!FMath::IsNearlyZero(DragDeltaX))
1662       Объявляет — const FSimpleViewRetimeToolLattice::ELatticeButtonType ButtonToPress = DragDeltaX < 0.0 ? FSimpleViewRetimeToolLattice::ELatticeButtonType::LeftScale : FSimpleViewRetimeToolLattice::ELatticeButtonType::RightScale;
1665       Вызывает Lattice.SetPressedButton(ButtonToPress)
1667       Завершает вызов без значения
1674 Объявляет — const FSimpleViewRetimeToolLattice::ELatticeButtonType HoveredButton = HoverTarget.IsSet() ? ToLatticeButtonType(HoverTarget.GetValue()) : FSimpleViewRetimeToolLattice::ELatticeButtonType::None;
1677 Если (HoveredButton != FSimpleViewRetimeToolLattice::ELatticeButtonType::None)
1679   Вызывает Lattice.SetHoveredButton(HoveredButton)
1681   Завершает вызов без значения
1684 Вызывает Lattice.ResetButtonState()
```

<a id="sym-1094311"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::ToLatticeButtonType

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 1687 · function

```
FSimpleViewRetimeToolLattice::ELatticeButtonType UE::Sequencer::SimpleView::FSimpleViewRetimeTool::ToLatticeButtonType(const FResolvedDragTarget & InTarget)
```

AST · строки 1687–1707

```
1689 Выбор ветви — switch (InTarget.HitType)
1691   Ветка EResolvedMouseHit::LatticeLeftScale
1692     Возвращает FSimpleViewRetimeToolLattice::ELatticeButtonType::LeftScale
1694   Ветка EResolvedMouseHit::LatticeCenterMove
1695     Возвращает FSimpleViewRetimeToolLattice::ELatticeButtonType::CenterMove
1697   Ветка EResolvedMouseHit::LatticeRightScale
1698     Возвращает FSimpleViewRetimeToolLattice::ELatticeButtonType::RightScale
1700   Ветка EResolvedMouseHit::None
1701   Ветка EResolvedMouseHit::AnchorBar
1702   Ветка EResolvedMouseHit::SelectedAnchorBar
1703   Ветка EResolvedMouseHit::ToolRange
1704   Ветка default
1705     Возвращает FSimpleViewRetimeToolLattice::ELatticeButtonType::None
```

<a id="sym-1094312"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::ToolFactoryWantsToActivate

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 1709 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::ToolFactoryWantsToActivate(const FMouseInputData & InMouseInput) const
```

AST · строки 1709–1716

```
1711 Если (const TSharedPtr<FSimpleViewRetimeToolFactory> ToolFactory = InMouseInput.Timeline->FindToolFactory<FSimpleViewRetimeToolFactory>())
1713   Возвращает ToolFactory->WantsToActivate(InMouseInput, false)
1715 Возвращает false
```

<a id="sym-1094313"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::PlayFadeInOutAnimation

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 1718 · function

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::PlayFadeInOutAnimation(const bool bInReverse)
```

AST · строки 1718–1733

```
1720 Если (bInReverse)
1722   Вызывает FadeSequence.Reverse()
1724 Иначе
1726   Объявляет — const TSharedPtr<FToolableTimeline> Timeline = WeakTimeline.Pin();
1727   Объявляет — const TSharedPtr<SToolableTimeline> ToolableWidget = Timeline.IsValid() ? Timeline->GetWidget() : nullptr;
1728   Если (ToolableWidget.IsValid())
1730     Вызывает FadeSequence.Play(ToolableWidget.ToSharedRef())
```

<a id="sym-1094314"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::SetFrameBubbleVisibility

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 1735 · function

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::SetFrameBubbleVisibility(const bool bInVisible)
```

AST · строки 1735–1744

```
1737 Если (bFrameBubblesVisible == bInVisible)
1739   Завершает вызов без значения
1742 Записывает в bFrameBubblesVisible значение bInVisible
1743 Вызывает PlayFadeInOutAnimation(!bInVisible)
```

<a id="sym-1094315"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::ShouldShowFrameBubbleForHoverTarget

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 1746 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::ShouldShowFrameBubbleForHoverTarget() const
```

AST · строки 1746–1770

```
1748 Если (!HoverTarget.IsSet())
1750   Возвращает false
1753 Если (HoverTarget->IsLatticeTarget())
1755   Возвращает true
1758 Если (!HoverTarget->IsAnchorTarget() || !RetimeData)
1760   Возвращает false
1763 Объявляет — const int32 AnchorCount = RetimeData->GetAnchorCount();
1764 Если (AnchorCount <= 0)
1766   Возвращает false
1769 Возвращает HoverTarget->AnchorIndex == 0 || HoverTarget->AnchorIndex == AnchorCount - 1
```

<a id="sym-1094316"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::GetVisibleFrameBubbles

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 1772 · function

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::GetVisibleFrameBubbles(bool & bOutShowStartBubble,bool & bOutShowEndBubble,bool & bOutShowCenterBubble) const
```

AST · строки 1772–1871

```
1774 Записывает в bOutShowStartBubble значение false
1775 Записывает в bOutShowEndBubble значение false
1776 Записывает в bOutShowCenterBubble значение false
1778 Если (IsDragging())
1780   Записывает в bOutShowCenterBubble значение true
1781   Завершает вызов без значения
1784 Объявляет — const FSimpleViewRetimeToolLattice::ELatticeButtonType PressedButton = Lattice.GetPressedButton();
1785 Если (PressedButton != FSimpleViewRetimeToolLattice::ELatticeButtonType::None)
1787   Выбор ветви — switch (PressedButton)
1789     Ветка FSimpleViewRetimeToolLattice::ELatticeButtonType::LeftScale
1790       Записывает в bOutShowStartBubble значение true
1791       Завершает вызов без значения
1793     Ветка FSimpleViewRetimeToolLattice::ELatticeButtonType::CenterMove
1794       Записывает в bOutShowCenterBubble значение true
1795       Завершает вызов без значения
1797     Ветка FSimpleViewRetimeToolLattice::ELatticeButtonType::RightScale
1798       Записывает в bOutShowEndBubble значение true
1799       Завершает вызов без значения
1801     Ветка FSimpleViewRetimeToolLattice::ELatticeButtonType::None
1802     Ветка default
1803       Выходит из ближайшего цикла или switch — break;
1807 Объявляет — const FSimpleViewRetimeToolLattice::ELatticeButtonType HoveredButton = Lattice.GetHoveredButton();
1808 Если (HoveredButton != FSimpleViewRetimeToolLattice::ELatticeButtonType::None)
1810   Выбор ветви — switch (HoveredButton)
1812     Ветка FSimpleViewRetimeToolLattice::ELatticeButtonType::LeftScale
1813       Записывает в bOutShowStartBubble значение true
1814       Завершает вызов без значения
1816     Ветка FSimpleViewRetimeToolLattice::ELatticeButtonType::CenterMove
1817       Записывает в bOutShowCenterBubble значение true
1818       Завершает вызов без значения
1820     Ветка FSimpleViewRetimeToolLattice::ELatticeButtonType::RightScale
1821       Записывает в bOutShowEndBubble значение true
1822       Завершает вызов без значения
1824     Ветка FSimpleViewRetimeToolLattice::ELatticeButtonType::None
1825     Ветка default
1826       Выходит из ближайшего цикла или switch — break;
1830 Если (HoverTarget.IsSet())
1832   Выбор ветви — switch (HoverTarget->HitType)
1834     Ветка EResolvedMouseHit::LatticeLeftScale
1835       Записывает в bOutShowStartBubble значение true
1836       Завершает вызов без значения
1838     Ветка EResolvedMouseHit::LatticeCenterMove
1839       Записывает в bOutShowCenterBubble значение true
1840       Завершает вызов без значения
1842     Ветка EResolvedMouseHit::LatticeRightScale
1843       Записывает в bOutShowEndBubble значение true
1844       Завершает вызов без значения
1846     Ветка EResolvedMouseHit::AnchorBar
1847     Ветка EResolvedMouseHit::SelectedAnchorBar
1848       Если (RetimeData && HoverTarget->AnchorIndex == 0)
1850         Записывает в bOutShowStartBubble значение true
1851         Завершает вызов без значения
1854       Если (RetimeData && HoverTarget->AnchorIndex == RetimeData->GetAnchorCount() - 1)
1856         Записывает в bOutShowEndBubble значение true
1858       Завершает вызов без значения
1860     Ветка EResolvedMouseHit::ToolRange
1861     Ветка EResolvedMouseHit::None
1862     Ветка default
1863       Выходит из ближайшего цикла или switch — break;
1867 Если (bFrameBubblesVisible)
1869   Записывает в bOutShowCenterBubble значение true
```

<a id="sym-1094317"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::UpdateSelectionFromToolRange

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.cpp, строка 1873 · function

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::UpdateSelectionFromToolRange()
```

AST · строки 1873–1891

```
1875 Если (!RetimeData)
1877   Завершает вызов без значения
1880 Объявляет — const TRange<FFrameNumber> ToolRange = GetToolRange();
1881 Если (!IsValidToolRange(ToolRange))
1883   Завершает вызов без значения
1886 Объявляет — const TSharedRef<FToolableTimeline> Timeline = GetTimelineChecked();
1887 Объявляет — const TSet<FSequencerSelectedKey> RangeKeys = GetToolRangeKeys();
1889 Объявляет — FToolableTimelineKeySelection& KeySelection = Timeline->GetKeySelection();
1890 Вызывает KeySelection.SetSelectedAndHoveredKeys(RangeKeys)
```

<a id="sym-1094318"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::FSimpleViewRetimeTool

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 42 · prototype

```
UE::Sequencer::SimpleView::FSimpleViewRetimeTool::FSimpleViewRetimeTool(const TSharedRef<FToolableTimeline> & InTimeline)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094240)

<a id="sym-1094319"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::GetIdentifier

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 47 · prototype

```
FName UE::Sequencer::SimpleView::FSimpleViewRetimeTool::GetIdentifier() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094242)

<a id="sym-1094320"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::GetLabel

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 48 · prototype

```
FText UE::Sequencer::SimpleView::FSimpleViewRetimeTool::GetLabel() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094243)

<a id="sym-1094321"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::GetDescription

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 49 · prototype

```
FText UE::Sequencer::SimpleView::FSimpleViewRetimeTool::GetDescription() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094244)

<a id="sym-1094322"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::BindCommands

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 51 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::BindCommands(const TSharedRef<FUICommandList> & InCommandBindings)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094245)

<a id="sym-1094323"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::UnbindCommands

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 52 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::UnbindCommands(const TSharedRef<FUICommandList> & InCommandBindings)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094246)

<a id="sym-1094324"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::NotifyToolActivated

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 54 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::NotifyToolActivated(const FMouseInputData & InMouseInput,const FFrameTime & InInputTickTime)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094247)

<a id="sym-1094325"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::NotifyToolDeactivated

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 55 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::NotifyToolDeactivated()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094248)

<a id="sym-1094326"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::GetToolRange

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 57 · prototype

```
TRange<FFrameNumber> UE::Sequencer::SimpleView::FSimpleViewRetimeTool::GetToolRange() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094252)

<a id="sym-1094327"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::WantsDeferredDragThresholdActivation

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 59 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::WantsDeferredDragThresholdActivation() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 59–59

```
59 Возвращает true
```

<a id="sym-1094328"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::WantsInputPrepass

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 61 · prototype

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::WantsInputPrepass(const FMouseInputData & InMouseInput) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094254)

<a id="sym-1094329"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::Paint

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 63 · prototype

```
int32 UE::Sequencer::SimpleView::FSimpleViewRetimeTool::Paint(FMouseDrawInputData & MouseDrawInput) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094253)

<a id="sym-1094330"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::WantsPriorityOverControllerHit

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 65 · prototype

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::WantsPriorityOverControllerHit(const FMouseInputData & InMouseInput) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094249)

<a id="sym-1094331"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::ShouldShowDragRangeIndicator

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 67 · prototype

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::ShouldShowDragRangeIndicator() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094250)

<a id="sym-1094332"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::ShouldDeactivateOnOutlinerSelectionChanged

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 69 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::ShouldDeactivateOnOutlinerSelectionChanged() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 69–69

```
69 Возвращает true
```

<a id="sym-1094333"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::GetDragIndicatorTickRange

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 71 · prototype

```
TRange<FFrameTime> UE::Sequencer::SimpleView::FSimpleViewRetimeTool::GetDragIndicatorTickRange(const FMouseInputData & InMouseInput) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094251)

<a id="sym-1094334"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::IsDragging

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 76 · prototype

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::IsDragging() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094255)

Комментарий исходника

```
~ Begin FToolableTimelineBaseTool
```

<a id="sym-1094335"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::HasHoverHit

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 77 · prototype

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::HasHoverHit() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094256)

<a id="sym-1094336"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::CanPersistThroughChannelRecache

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 78 · prototype

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::CanPersistThroughChannelRecache() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094257)

<a id="sym-1094337"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnChannelModelsRecached

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 79 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnChannelModelsRecached()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094258)

<a id="sym-1094338"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnCursorQuery

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 84 · prototype

```
FCursorReply UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnCursorQuery(const SWidget & OwnerWidget,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094266)

<a id="sym-1094339"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnMouseButtonDoubleClick

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 86 · prototype

```
FReply UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnMouseButtonDoubleClick(SWidget & OwnerWidget,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094259)

<a id="sym-1094340"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnMouseButtonDown

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 88 · prototype

```
FReply UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnMouseButtonDown(SWidget & OwnerWidget,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094260)

<a id="sym-1094341"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnMouseMove

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 90 · prototype

```
FReply UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnMouseMove(SWidget & OwnerWidget,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094261)

<a id="sym-1094342"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnMouseButtonUp

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 92 · prototype

```
FReply UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnMouseButtonUp(SWidget & OwnerWidget,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094262)

<a id="sym-1094343"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnMouseLeave

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 96 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnMouseLeave(SWidget & OwnerWidget,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094263)

<a id="sym-1094344"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnKeyDown

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 98 · prototype

```
FReply UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnKeyDown(SWidget & OwnerWidget,const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094264)

<a id="sym-1094345"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnKeyUp

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 99 · prototype

```
FReply UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnKeyUp(SWidget & OwnerWidget,const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094265)

<a id="sym-1094346"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnFocusLost

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 102 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnFocusLost(SWidget & OwnerWidget,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094267)

<a id="sym-1094347"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnDragStart

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 108 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnDragStart(const FMouseInputData & InMouseInput)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094268)

Комментарий исходника

```
~ Begin FToolableTimelineBaseTool
```

<a id="sym-1094348"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnDrag

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 109 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnDrag(const FMouseInputData & InMouseInput)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094269)

<a id="sym-1094349"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnDragEnd

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 110 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnDragEnd(const bool bInCommit=true)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094276)

<a id="sym-1094350"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::FResolvedDragTarget::operator ==

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 130 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::FResolvedDragTarget::operator ==(const FResolvedDragTarget & InOther) const
```

AST · строки 130–138

```
132 Возвращает HitType == InOther.HitType && DragMode == InOther.DragMode && AnchorIndex == InOther.AnchorIndex && bWantsAddToSelection == InOther.bWantsAddToSelection && bWantsRemoveFromSelection == InOther.bWantsRemoveFromSelection && bAllowNoneDragMode == InOther.bAllowNoneDragMode
```

<a id="sym-1094351"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::FResolvedDragTarget::IsValid

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 140 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::FResolvedDragTarget::IsValid() const
```

Результат определяет оператор != для левого операнда HitType и правого операнда None.

AST · строки 140–140

```
140 Возвращает HitType != None
```

<a id="sym-1094352"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::FResolvedDragTarget::IsToolRangeHit

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 142 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::FResolvedDragTarget::IsToolRangeHit() const
```

Результат определяет оператор == для левого операнда HitType и правого операнда ToolRange.

AST · строки 142–142

```
142 Возвращает HitType == ToolRange
```

<a id="sym-1094353"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::FResolvedDragTarget::IsAnchorTarget

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 144 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::FResolvedDragTarget::IsAnchorTarget() const
```

AST · строки 144–144

```
144 Возвращает HitType == AnchorBar || HitType == SelectedAnchorBar
```

<a id="sym-1094354"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::FResolvedDragTarget::IsSelectedAnchorTarget

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 146 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::FResolvedDragTarget::IsSelectedAnchorTarget() const
```

Результат определяет оператор == для левого операнда HitType и правого операнда SelectedAnchorBar.

AST · строки 146–146

```
146 Возвращает HitType == SelectedAnchorBar
```

<a id="sym-1094355"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::FResolvedDragTarget::IsLatticeTarget

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 148 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::FResolvedDragTarget::IsLatticeTarget() const
```

AST · строки 148–153

```
150 Возвращает HitType == LatticeLeftScale || HitType == LatticeCenterMove || HitType == LatticeRightScale
```

<a id="sym-1094356"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::FResolvedDragTarget::HasSameDragIdentity

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 155 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::FResolvedDragTarget::HasSameDragIdentity(const FResolvedDragTarget & InOther) const
```

AST · строки 155–160

```
157 Возвращает HitType == InOther.HitType && DragMode == InOther.DragMode && AnchorIndex == InOther.AnchorIndex
```

<a id="sym-1094357"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::CreateMouseDragOperation

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 176 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::CreateMouseDragOperation(const FMouseInputData & InMouseInput,const FResolvedDragTarget & InTarget)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094282)

<a id="sym-1094358"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnDrag_RetimeKeys

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 178 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnDrag_RetimeKeys(const FMouseInputData & InMouseInput,const bool bInIgnoreAnchorInfluences,const bool bInSnapToFrame)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094270)

<a id="sym-1094359"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnDrag_MoveAnchors

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 181 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnDrag_MoveAnchors(const FMouseInputData & InMouseInput,const bool bInAllAnchors)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094271)

<a id="sym-1094360"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnDrag_LatticeScaleLeft

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 183 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnDrag_LatticeScaleLeft(const FMouseInputData & InMouseInput,const bool bInSnapToFrame)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094272)

<a id="sym-1094361"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnDrag_LatticeScaleRight

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 184 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnDrag_LatticeScaleRight(const FMouseInputData & InMouseInput,const bool bInSnapToFrame)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094273)

<a id="sym-1094362"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnDrag_LatticeMoveAnchors

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 185 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnDrag_LatticeMoveAnchors(const FMouseInputData & InMouseInput,const bool bInAllAnchors)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094274)

<a id="sym-1094363"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnDrag_RetimeKeysFromAnchorTimes

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 187 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::OnDrag_RetimeKeysFromAnchorTimes(const FMouseInputData & InMouseInput,const TArray<FFrameTime> & InOriginalAnchorTimes,const TArray<FFrameTime> & InNewAnchorTimes,const bool bInSnapToFrame)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094275)

<a id="sym-1094364"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::StopDragIfPossible

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 192 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::StopDragIfPossible(const bool bInCommit=true)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094277)

<a id="sym-1094365"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::HitTestRange

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 194 · prototype

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::HitTestRange(const FMouseInputData & InMouseInput,const TRange<FFrameNumber> & InRange,const bool bInTestVertical) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094278)

<a id="sym-1094366"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::UpdateKeyTimes

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 197 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::UpdateKeyTimes(const TSharedRef<FToolableTimeline> & InTimeline,const bool bInNotifyMovieSceneDataChanged=true)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094281)

<a id="sym-1094367"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::ResetDragOperation

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 199 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::ResetDragOperation()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094283)

<a id="sym-1094368"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::HasMouseDownOp

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 200 · prototype

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::HasMouseDownOp() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094284)

<a id="sym-1094369"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::HasDelayedDrag

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 201 · prototype

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::HasDelayedDrag() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094285)

<a id="sym-1094370"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::HasPreDragData

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 202 · prototype

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::HasPreDragData() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094286)

<a id="sym-1094371"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::HasDraggedCacheKeys

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 203 · prototype

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::HasDraggedCacheKeys() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094287)

<a id="sym-1094372"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::ResolveDragTarget

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 206 · prototype

```
FResolvedDragTarget UE::Sequencer::SimpleView::FSimpleViewRetimeTool::ResolveDragTarget(const FMouseInputData & InMouseInput) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094288)

<a id="sym-1094373"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::ApplySelectionForResolvedTarget

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 207 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::ApplySelectionForResolvedTarget(const FMouseInputData & InMouseInput,const FResolvedDragTarget & InTarget)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094289)

<a id="sym-1094374"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::IsPendingInitialRangeCreation

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 209 · prototype

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::IsPendingInitialRangeCreation() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094290)

<a id="sym-1094375"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::BeginInitialRangeCreation

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 210 · prototype

```
FReply UE::Sequencer::SimpleView::FSimpleViewRetimeTool::BeginInitialRangeCreation(const FMouseInputData & InMouseInput)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094291)

<a id="sym-1094376"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::UpdateInitialRangeCreationWhileDragging

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 211 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::UpdateInitialRangeCreationWhileDragging(const FMouseInputData & InMouseInput)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094292)

<a id="sym-1094377"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::ShouldPassThroughToScrub

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 213 · prototype

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::ShouldPassThroughToScrub(const FMouseInputData & InMouseInput,const FResolvedDragTarget & InTarget) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094293)

<a id="sym-1094378"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::ShouldStartNewRangeCreation

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 215 · prototype

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::ShouldStartNewRangeCreation(const FMouseInputData & InMouseInput,const FResolvedDragTarget & InTarget) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094294)

<a id="sym-1094379"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::RestartRangeCreation

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 216 · prototype

```
FReply UE::Sequencer::SimpleView::FSimpleViewRetimeTool::RestartRangeCreation(const FMouseInputData & MouseInput)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094295)

<a id="sym-1094380"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::IsDraggingOutsideToolRange

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 218 · prototype

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::IsDraggingOutsideToolRange(const FMouseInputData & InMouseInput,const FResolvedDragTarget & InTarget) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094296)

<a id="sym-1094381"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::TryBeginOrRestartDrag

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 220 · prototype

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::TryBeginOrRestartDrag(const FMouseInputData & InMouseInput,const FResolvedDragTarget & InTarget)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094297)

<a id="sym-1094382"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::CanMouseInputTriggerClose

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 222 · prototype

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::CanMouseInputTriggerClose(const FMouseInputData & InMouseInput) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094298)

<a id="sym-1094383"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::CanBeginRangeCreation

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 224 · prototype

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::CanBeginRangeCreation() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094299)

<a id="sym-1094384"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::AddAnchor

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 226 · prototype

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::AddAnchor(const FMouseInputData & InMouseInput)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094300)

<a id="sym-1094385"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::RemoveAnchors

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 227 · prototype

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::RemoveAnchors(const TSet<int32> & InAnchorIndices,const bool bInCloseToolIfNoAnchors=true)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094301)

<a id="sym-1094386"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::SetHoveringBasedOnDragging

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 229 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::SetHoveringBasedOnDragging(const FMouseInputData & InMouseInput)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094302)

<a id="sym-1094387"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::BuildScaledAnchorTimes

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 231 · prototype

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::BuildScaledAnchorTimes(const TSharedRef<FToolableTimeline> & InTimeline,const TArray<FFrameTime> & InOriginalAnchorTimes,const bool bInLockRightSide,const FFrameTime & InDragDeltaTime,TArray<FFrameTime> & OutNewAnchorTimes) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094303)

<a id="sym-1094388"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::BuildMovedAnchorTimes

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 237 · prototype

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::BuildMovedAnchorTimes(const TArray<FFrameTime> & InOriginalAnchorTimes,const FFrameTime & InDragDeltaTime,TArray<FFrameTime> & OutNewAnchorTimes) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094304)

<a id="sym-1094389"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::ApplyAnchorTimes

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 240 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::ApplyAnchorTimes(const TSharedRef<FToolableTimeline> & InTimeline,const TArray<FFrameTime> & InNewAnchorTimes)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094305)

<a id="sym-1094390"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::ApplyDragResultsIfThrottleOpen

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 243 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::ApplyDragResultsIfThrottleOpen(const TSharedRef<FToolableTimeline> & InTimeline,const bool bInForceApply=false)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094306)

<a id="sym-1094391"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::RestoreInitialDragState

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 244 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::RestoreInitialDragState(const TSharedRef<FToolableTimeline> & InTimeline)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094307)

<a id="sym-1094392"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::RemoveSelectedAnchors

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 246 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::RemoveSelectedAnchors()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094308)

<a id="sym-1094393"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::ShouldIgnoreToolRangeDragInput

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 248 · prototype

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::ShouldIgnoreToolRangeDragInput(const FMouseInputData & InMouseInput) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094309)

<a id="sym-1094394"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::SyncLatticeState

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 251 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::SyncLatticeState()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094310)

Комментарий исходника

```
Updates the lattice state based on the mouse input and current drag operation.
```

<a id="sym-1094395"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::ToLatticeButtonType

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 254 · prototype

```
FSimpleViewRetimeToolLattice::ELatticeButtonType UE::Sequencer::SimpleView::FSimpleViewRetimeTool::ToLatticeButtonType(const FResolvedDragTarget & InTarget)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094311)

<a id="sym-1094396"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::ToolFactoryWantsToActivate

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 262 · prototype

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::ToolFactoryWantsToActivate(const FMouseInputData & InMouseInput) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094312)

Комментарий исходника

```
Determines whether the tool factory wants to activate based on the provided mouse input.

@param InMouseInput Mouse input data for the event.
@return True if the tool factory wants to activate, otherwise false.
```

<a id="sym-1094397"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::PlayFadeInOutAnimation

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 265 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::PlayFadeInOutAnimation(const bool bInReverse)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094313)

<a id="sym-1094398"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::SetFrameBubbleVisibility

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 268 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::SetFrameBubbleVisibility(const bool bInVisible)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094314)

<a id="sym-1094399"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::ShouldShowFrameBubbleForHoverTarget

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 271 · prototype

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeTool::ShouldShowFrameBubbleForHoverTarget() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094315)

Комментарий исходника

```
Returns whether the current hover target should show a frame bubble.
```

<a id="sym-1094400"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::GetVisibleFrameBubbles

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 274 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::GetVisibleFrameBubbles(bool & bOutShowStartBubble,bool & bOutShowEndBubble,bool & bOutShowCenterBubble) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094316)

Комментарий исходника

```
Resolves which frame bubbles should be visible for the current hover/drag state.
```

<a id="sym-1094401"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeTool::UpdateSelectionFromToolRange

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeTool.h, строка 277 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeTool::UpdateSelectionFromToolRange()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094317)

<a id="sym-1094402"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolLatticeButton::FSimpleViewRetimeToolLatticeButton

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeToolLattice.cpp, строка 15 · function

```
UE::Sequencer::SimpleView::FSimpleViewRetimeToolLatticeButton::FSimpleViewRetimeToolLatticeButton(const FSimpleViewRetimeToolLatticeButtonArgs & InArgs)
```

Передаёт управление SetArgs с аргументами InArgs. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает SetArgs(InArgs)
```

<a id="sym-1094403"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolLatticeButton::SetArgs

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeToolLattice.cpp, строка 20 · function

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeToolLatticeButton::SetArgs(const FSimpleViewRetimeToolLatticeButtonArgs & InArgs)
```

Выполняет присваивание Args из InArgs. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 20–23

```
22 Записывает в Args значение InArgs
```

<a id="sym-1094404"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolLatticeButton::GetSize

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeToolLattice.cpp, строка 25 · function

```
FVector2f UE::Sequencer::SimpleView::FSimpleViewRetimeToolLatticeButton::GetSize() const
```

AST · строки 25–31

```
27 Возвращает FVector2f( FMath::Max(Args.ForegroundSize.X, Args.BackgroundSize.X), FMath::Max(Args.ForegroundSize.Y, Args.BackgroundSize.Y) )
```

<a id="sym-1094405"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolLatticeButton::GetGeometry

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeToolLattice.cpp, строка 33 · function

```
FGeometry UE::Sequencer::SimpleView::FSimpleViewRetimeToolLatticeButton::GetGeometry(const FMouseInputData & InMouseInput) const
```

AST · строки 33–64

```
35 Объявляет — const TSharedRef<FToolableTimeSliderController> TimeSliderController = InMouseInput.Timeline->GetTimeSliderController();
36 Объявляет — const UToolableTimelineSettings& TimelineSettings = InMouseInput.Timeline->GetTimelineSettings();
38 Объявляет — const float TickSize = TimeSliderController->GetMajorTickDrawSize();
39 Объявляет — const FVector2f LocalSize = InMouseInput.Geometry.GetLocalSize();
40 Объявляет — const float FrameSize = LocalSize.Y - TickSize;
41 Объявляет — const FVector2f ButtonSize = GetSize();
43 Объявляет — float LocalPy = 0.f;
45 Выбор ветви — switch (TimelineSettings.Settings.LabelVerticalAlignment)
47   Ветка default
48   Ветка VAlign_Top
49     Записывает в LocalPy значение TickSize + ((FrameSize - ButtonSize.Y) * 0.5f)
50     Выходит из ближайшего цикла или switch — break;
51   Ветка VAlign_Bottom
52     Записывает в LocalPy значение (FrameSize - ButtonSize.Y) * 0.5f
53     Выходит из ближайшего цикла или switch — break;
54   Ветка VAlign_Center
55   Ветка VAlign_Fill
56     Записывает в LocalPy значение (LocalSize.Y - ButtonSize.Y) * 0.5f
57     Выходит из ближайшего цикла или switch — break;
60 Возвращает InMouseInput.Geometry.MakeChild( ButtonSize, FSlateLayoutTransform(FVector2f(LocalPositionX, LocalPy)) )
```

<a id="sym-1094406"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolLatticeButton::HitTest

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeToolLattice.cpp, строка 66 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeToolLatticeButton::HitTest(const FMouseInputData & InMouseInput) const
```

AST · строки 66–75

```
68 Если (!bVisible)
70   Возвращает false
73 Объявляет — const FGeometry ButtonGeometry = GetGeometry(InMouseInput);
74 Возвращает ButtonGeometry.IsUnderLocation(InMouseInput.PointerEvent.GetScreenSpacePosition())
```

<a id="sym-1094407"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolLatticeButton::IsPressed

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeToolLattice.cpp, строка 77 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeToolLatticeButton::IsPressed() const
```

AST · строки 77–80

```
79 Возвращает bVisible && bPressed
```

<a id="sym-1094408"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolLatticeButton::TryPress

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeToolLattice.cpp, строка 82 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeToolLatticeButton::TryPress()
```

AST · строки 82–95

```
84 Если (!bVisible)
86   Возвращает false
89 Если (bHovered)
91   Записывает в bPressed значение true
94 Возвращает bPressed
```

<a id="sym-1094409"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolLatticeButton::ReleasePress

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeToolLattice.cpp, строка 97 · function

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeToolLatticeButton::ReleasePress()
```

Выполняет присваивание bPressed из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 97–100

```
99 Записывает в bPressed значение false
```

<a id="sym-1094410"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolLatticeButton::Internal_Press

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeToolLattice.cpp, строка 102 · function

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeToolLatticeButton::Internal_Press()
```

AST · строки 102–108

```
104 Если (bVisible)
106   Записывает в bPressed значение true
```

<a id="sym-1094411"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolLatticeButton::Internal_HideShow

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeToolLattice.cpp, строка 110 · function

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeToolLatticeButton::Internal_HideShow(const bool bInVisible)
```

AST · строки 110–119

```
112 Записывает в bVisible значение bInVisible
114 Если (!bVisible)
116   Записывает в bHovered значение false
117   Записывает в bPressed значение false
```

<a id="sym-1094412"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolLatticeButton::Paint

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeToolLattice.cpp, строка 121 · function

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeToolLatticeButton::Paint(FMouseDrawInputData & MouseDrawInput) const
```

AST · строки 121–173

```
123 Если (!bVisible || (!Args.ForegroundBrush && !Args.BackgroundBrush))
125   Завершает вызов без значения
128 Объявляет — const FGeometry ButtonGeometry = GetGeometry(MouseDrawInput);
129 Объявляет — const bool bHoveredOrPressed = bHovered || bPressed;
131 Объявляет — const FVector2f VisualSize( FMath::Max(Args.BackgroundSize.X, Args.ForegroundSize.X), FMath::Max(Args.BackgroundSize.Y, Args.ForegroundSize.Y) );
136 Если (Args.BackgroundBrush)
138   Объявляет — const FVector2f BackgroundOffset = (VisualSize - Args.BackgroundSize) * .5f;
140   Вызывает FSlateDrawElement::MakeBox( MouseDrawInput.DrawElements, MouseDrawInput.IncrementDrawLayer().LayerId, ButtonGeometry.ToPaintGeometry( Args.BackgroundSize, FSlateLayoutTransform(BackgroundOffset), Args.BackgroundRenderTransform ), Args.BackgroundBrush, MouseDrawInput.DrawEffects, bHoveredOrPressed ? Args.ForegroundColor : Args.BackgroundColor )
154 Если (Args.ForegroundBrush)
156   Объявляет — const FVector2f ForegroundOffset = (VisualSize - Args.ForegroundSize) * .5f;
158   Вызывает FSlateDrawElement::MakeBox( MouseDrawInput.DrawElements, MouseDrawInput.IncrementDrawLayer().LayerId, ButtonGeometry.ToPaintGeometry( Args.ForegroundSize, FSlateLayoutTransform(ForegroundOffset), Args.ForegroundRenderTransform ), Args.ForegroundBrush, MouseDrawInput.DrawEffects, bHoveredOrPressed ? Args.BackgroundColor : Args.ForegroundColor )
172 Вызывает MouseDrawInput.IncrementDrawLayer()
```

<a id="sym-1094413"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::FSimpleViewRetimeToolLattice

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeToolLattice.cpp, строка 175 · function

```
UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::FSimpleViewRetimeToolLattice(const TSharedRef<FToolableTimeline> & InTimeline)
```

AST · строки 175–214

```
176 Инициализирует — : Timeline(InTimeline)
178 Объявляет — static const auto LeftFrontBrush = FAppStyle::GetBrush(TEXT("Sequencer.SimpleView.DragHandleLeft"));
179 Объявляет — static const auto RightFrontBrush = FAppStyle::GetBrush(TEXT("Sequencer.SimpleView.DragHandleRight"));
181 Объявляет — const FToolableTimelineInstanceSettings& TimelineSettings = Timeline->GetTimelineSettings().Settings;
183 Объявляет — FSimpleViewRetimeToolLatticeButtonArgs ButtonArgs;
188 Записывает в ButtonArgs.ForegroundColor значение TimelineSettings.ToolHandleColor
189 Записывает в ButtonArgs.BackgroundColor значение FStyleColors::Foreground.GetSpecifiedColor()
190 Записывает в ButtonArgs.HoverForegroundColor значение FLinearColor::White
191 Записывает в ButtonArgs.HoverBackgroundColor значение TimelineSettings.ToolHandleColor
192 Записывает в ButtonArgs.ForegroundSize значение FVector2f(LeftRightButtonSize, LeftRightButtonSize)
193 Записывает в ButtonArgs.BackgroundSize значение ButtonArgs.ForegroundSize
196 Записывает в ButtonArgs.ForegroundBrush значение LeftFrontBrush
197 Вызывает LeftButton.SetArgs(ButtonArgs)
200 Записывает в ButtonArgs.ForegroundBrush значение RightFrontBrush
201 Вызывает RightButton.SetArgs(ButtonArgs)
204 Записывает в ButtonArgs.ForegroundSize значение FVector2f(CenterButtonSize, CenterButtonSize)
205 Записывает в ButtonArgs.BackgroundSize значение ButtonArgs.ForegroundSize
208 Записывает в ButtonArgs.ForegroundBrush значение LeftFrontBrush
209 Вызывает CenterLeftButton.SetArgs(ButtonArgs)
212 Записывает в ButtonArgs.ForegroundBrush значение RightFrontBrush
213 Вызывает CenterRightButton.SetArgs(ButtonArgs)
```

<a id="sym-1094414"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::HitTestHandle

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeToolLattice.cpp, строка 216 · function

```
FSimpleViewRetimeToolLattice::ELatticeButtonType UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::HitTestHandle(const FMouseInputData & InMouseInput,const TRange<FFrameNumber> & InRange) const
```

AST · строки 216–235

```
219 Вызывает NotifyRangeChanged(InMouseInput, InRange)
221 Если (LeftButton.HitTest(InMouseInput))
223   Возвращает ELatticeButtonType::LeftScale
225 Если (CenterLeftButton.HitTest(InMouseInput) || CenterRightButton.HitTest(InMouseInput))
227   Возвращает ELatticeButtonType::CenterMove
229 Если (RightButton.HitTest(InMouseInput))
231   Возвращает ELatticeButtonType::RightScale
234 Возвращает ELatticeButtonType::None
```

<a id="sym-1094415"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::UpdateCenterButtonMouseMove

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeToolLattice.cpp, строка 237 · function

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::UpdateCenterButtonMouseMove(const FMouseInputData & InMouseInput)
```

AST · строки 237–263

```
239 Объявляет — const TSharedRef<FToolableTimeSliderController> TimeSliderController = InMouseInput.Timeline->GetTimeSliderController();
240 Объявляет — const TSharedPtr<FToolableTimelineBaseTool> ActiveTool = TimeSliderController->GetActiveTool();
241 Если (!ActiveTool.IsValid())
243   Завершает вызов без значения
246 Объявляет — const TRange<FFrameNumber> ToolRange = ActiveTool->GetToolRange();
247 Объявляет — const TRange<FFrameNumber> NormalizedRange = ToolableTimeline::Utils::NormalizeRange(ToolRange);
248 Объявляет — const FFrameRate TickResolution = TimeSliderController->GetTickResolution();
250 Объявляет — const double LowerBoundSeconds = TickResolution.AsSeconds(NormalizedRange.GetLowerBoundValue());
251 Объявляет — const double UpperBoundSeconds = TickResolution.AsSeconds(NormalizedRange.GetUpperBoundValue());
253 Объявляет — const float LeftPixel = InMouseInput.RangeToScreen.InputToLocalX(LowerBoundSeconds);
254 Объявляет — const float RightPixel = InMouseInput.RangeToScreen.InputToLocalX(UpperBoundSeconds);
255 Объявляет — const float RangePixelWidth = RightPixel - LeftPixel;
257 Объявляет — constexpr float CenterButtonWidth = CenterButtonSize * 2.f;
258 Объявляет — const bool bShowCenterButtons = RangePixelWidth >= CenterButtonWidth;
261 Вызывает CenterLeftButton.Internal_HideShow(bShowCenterButtons)
262 Вызывает CenterRightButton.Internal_HideShow(bShowCenterButtons)
```

<a id="sym-1094416"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::ResetHighlights

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeToolLattice.cpp, строка 265 · function

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::ResetHighlights()
```

AST · строки 265–273

```
267 Записывает в LeftButton.bHovered значение false
268 Записывает в CenterLeftButton.bHovered значение false
269 Записывает в CenterRightButton.bHovered значение false
270 Записывает в RightButton.bHovered значение false
272 Записывает в HoveredButton значение ELatticeButtonType::None
```

<a id="sym-1094417"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::NotifyRangeChanged

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeToolLattice.cpp, строка 275 · function

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::NotifyRangeChanged(const FMouseInputData & InMouseInput,const TRange<FFrameNumber> & InRange) const
```

AST · строки 275–313

```
277 Объявляет — const TSharedRef<FToolableTimeSliderController> TimeSliderController = InMouseInput.Timeline->GetTimeSliderController();
278 Объявляет — const FFrameRate TickResolution = TimeSliderController->GetTickResolution();
280 Объявляет — const TRange<FFrameNumber> NormalizedRange = ToolableTimeline::Utils::NormalizeRange(InRange);
282 Объявляет — const FFrameNumber LowerBoundValue = NormalizedRange.GetLowerBoundValue();
283 Объявляет — const FFrameNumber UpperBoundValue = NormalizedRange.GetUpperBoundValue();
285 Объявляет — const FFrameNumber FrameSpan = UpperBoundValue - LowerBoundValue;
286 Объявляет — const FFrameNumber CenterFrame = LowerBoundValue + (FrameSpan * 0.5);
288 Объявляет — const double LeftButtonStartSeconds = TickResolution.AsSeconds(LowerBoundValue);
289 Объявляет — const double RightButtonStartSeconds = TickResolution.AsSeconds(UpperBoundValue);
290 Объявляет — const double CenterButtonStartSeconds = TickResolution.AsSeconds(CenterFrame);
292 Объявляет — const float LeftButtonPixel = InMouseInput.RangeToScreen.InputToLocalX(LeftButtonStartSeconds);
293 Объявляет — const float RightButtonPixel = InMouseInput.RangeToScreen.InputToLocalX(RightButtonStartSeconds);
294 Объявляет — const float CenterButtonPixel = InMouseInput.RangeToScreen.InputToLocalX(CenterButtonStartSeconds);
296 Объявляет — static constexpr float StartAndEndPadding = 0.f;
299 Записывает в LeftButton.LocalPositionX значение LeftButtonPixel - LeftRightButtonSize - StartAndEndPadding
300 Записывает в RightButton.LocalPositionX значение RightButtonPixel + StartAndEndPadding
302 Записывает в CenterRightButton.LocalPositionX значение CenterButtonPixel
303 Записывает в CenterLeftButton.LocalPositionX значение CenterRightButton.LocalPositionX - CenterButtonSize
306 Объявляет — constexpr float CenterButtonsThresholdPx = CenterButtonSize * 2.f;
308 Объявляет — const float RangePixelWidth = RightButtonPixel - LeftButtonPixel;
309 Объявляет — const bool bShowCenterButtons = RangePixelWidth >= CenterButtonsThresholdPx;
311 Вызывает CenterLeftButton.Internal_HideShow(bShowCenterButtons)
312 Вызывает CenterRightButton.Internal_HideShow(bShowCenterButtons)
```

<a id="sym-1094418"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::Paint

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeToolLattice.cpp, строка 315 · function

```
int32 UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::Paint(FMouseDrawInputData InMouseDrawInput,const TRange<FFrameNumber> & InRange) const
```

AST · строки 315–325

```
317 Вызывает NotifyRangeChanged(InMouseDrawInput, InRange)
319 Вызывает LeftButton.Paint(InMouseDrawInput)
320 Вызывает CenterLeftButton.Paint(InMouseDrawInput)
321 Вызывает CenterRightButton.Paint(InMouseDrawInput)
322 Вызывает RightButton.Paint(InMouseDrawInput)
324 Возвращает InMouseDrawInput.IncrementDrawLayer().LayerId
```

<a id="sym-1094419"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::LockPressedState

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeToolLattice.cpp, строка 327 · function

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::LockPressedState()
```

AST · строки 327–352

```
329 Записывает в LeftButton.bHovered значение LeftButton.IsPressed()
330 Записывает в CenterLeftButton.bHovered значение CenterLeftButton.IsPressed()
331 Записывает в CenterRightButton.bHovered значение CenterRightButton.IsPressed()
332 Записывает в RightButton.bHovered значение RightButton.IsPressed()
334 Если (LeftButton.IsPressed())
336   Записывает в HoveredButton значение ELatticeButtonType::LeftScale
338 Иначе
338   Если (CenterLeftButton.IsPressed() || CenterRightButton.IsPressed())
340     Записывает в HoveredButton значение ELatticeButtonType::CenterMove
341     Записывает в CenterLeftButton.bHovered значение true
342     Записывает в CenterRightButton.bHovered значение true
344   Иначе
344     Если (RightButton.IsPressed())
346       Записывает в HoveredButton значение ELatticeButtonType::RightScale
348     Иначе
350       Записывает в HoveredButton значение ELatticeButtonType::None
```

<a id="sym-1094420"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::ResetButtonState

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeToolLattice.cpp, строка 354 · function

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::ResetButtonState()
```

AST · строки 354–364

```
356 Вызывает LeftButton.ReleasePress()
357 Вызывает CenterLeftButton.ReleasePress()
358 Вызывает CenterRightButton.ReleasePress()
359 Вызывает RightButton.ReleasePress()
361 Записывает в PressedButton значение ELatticeButtonType::None
363 Вызывает ResetHighlights()
```

<a id="sym-1094421"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::GetHoveredButton

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeToolLattice.cpp, строка 366 · function

```
FSimpleViewRetimeToolLattice::ELatticeButtonType UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::GetHoveredButton() const
```

AST · строки 366–369

```
368 Возвращает HoveredButton
```

<a id="sym-1094422"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::IsAnyButtonHovered

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeToolLattice.cpp, строка 371 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::IsAnyButtonHovered() const
```

Результат определяет оператор != для левого операнда HoveredButton и правого операнда ELatticeButtonType::None.

AST · строки 371–374

```
373 Возвращает HoveredButton != ELatticeButtonType::None
```

<a id="sym-1094423"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::SetHoveredButton

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeToolLattice.cpp, строка 376 · function

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::SetHoveredButton(const ELatticeButtonType InButtonType)
```

AST · строки 376–407

```
378 Если (IsAnyButtonPressed())
380   Вызывает LockPressedState()
381   Завершает вызов без значения
384 Вызывает ResetHighlights()
386 Записывает в HoveredButton значение InButtonType
388 Выбор ветви — switch (HoveredButton)
390   Ветка ELatticeButtonType::LeftScale
391     Записывает в LeftButton.bHovered значение true
392     Выходит из ближайшего цикла или switch — break;
394   Ветка ELatticeButtonType::CenterMove
395     Записывает в CenterLeftButton.bHovered значение true
396     Записывает в CenterRightButton.bHovered значение true
397     Выходит из ближайшего цикла или switch — break;
399   Ветка ELatticeButtonType::RightScale
400     Записывает в RightButton.bHovered значение true
401     Выходит из ближайшего цикла или switch — break;
403   Ветка ELatticeButtonType::None
404   Ветка default
405     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1094424"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::GetPressedButton

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeToolLattice.cpp, строка 409 · function

```
FSimpleViewRetimeToolLattice::ELatticeButtonType UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::GetPressedButton() const
```

AST · строки 409–412

```
411 Возвращает PressedButton
```

<a id="sym-1094425"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::IsAnyButtonPressed

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeToolLattice.cpp, строка 414 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::IsAnyButtonPressed() const
```

Результат определяет оператор != для левого операнда PressedButton и правого операнда ELatticeButtonType::None.

AST · строки 414–417

```
416 Возвращает PressedButton != ELatticeButtonType::None
```

<a id="sym-1094426"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::SetPressedButton

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeToolLattice.cpp, строка 419 · function

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::SetPressedButton(const ELatticeButtonType InButton)
```

AST · строки 419–446

```
421 Вызывает ResetButtonState()
423 Записывает в PressedButton значение InButton
425 Выбор ветви — switch (PressedButton)
427   Ветка ELatticeButtonType::LeftScale
428     Вызывает LeftButton.Internal_Press()
429     Выходит из ближайшего цикла или switch — break;
431   Ветка ELatticeButtonType::CenterMove
432     Вызывает CenterLeftButton.Internal_Press()
433     Вызывает CenterRightButton.Internal_Press()
434     Выходит из ближайшего цикла или switch — break;
436   Ветка ELatticeButtonType::RightScale
437     Вызывает RightButton.Internal_Press()
438     Выходит из ближайшего цикла или switch — break;
440   Ветка ELatticeButtonType::None
441   Ветка default
442     Выходит из ближайшего цикла или switch — break;
445 Вызывает LockPressedState()
```

<a id="sym-1094427"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolLatticeButton::FSimpleViewRetimeToolLatticeButton

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeToolLattice.h, строка 39 · prototype

```
UE::Sequencer::SimpleView::FSimpleViewRetimeToolLatticeButton::FSimpleViewRetimeToolLatticeButton()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1094428"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolLatticeButton::FSimpleViewRetimeToolLatticeButton

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeToolLattice.h, строка 40 · prototype

```
UE::Sequencer::SimpleView::FSimpleViewRetimeToolLatticeButton::FSimpleViewRetimeToolLatticeButton(const FSimpleViewRetimeToolLatticeButtonArgs & InArgs)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094402)

<a id="sym-1094429"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolLatticeButton::SetArgs

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeToolLattice.h, строка 42 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeToolLatticeButton::SetArgs(const FSimpleViewRetimeToolLatticeButtonArgs & InArgs)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094403)

<a id="sym-1094430"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolLatticeButton::GetSize

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeToolLattice.h, строка 44 · prototype

```
FVector2f UE::Sequencer::SimpleView::FSimpleViewRetimeToolLatticeButton::GetSize() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094404)

<a id="sym-1094431"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolLatticeButton::IsPressed

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeToolLattice.h, строка 46 · prototype

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeToolLatticeButton::IsPressed() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094407)

<a id="sym-1094432"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolLatticeButton::TryPress

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeToolLattice.h, строка 47 · prototype

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeToolLatticeButton::TryPress()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094408)

<a id="sym-1094433"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolLatticeButton::ReleasePress

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeToolLattice.h, строка 48 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeToolLatticeButton::ReleasePress()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094409)

<a id="sym-1094434"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolLatticeButton::Paint

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeToolLattice.h, строка 50 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeToolLatticeButton::Paint(FMouseDrawInputData & MouseDrawInput) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094412)

<a id="sym-1094435"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolLatticeButton::GetGeometry

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeToolLattice.h, строка 55 · prototype

```
FGeometry UE::Sequencer::SimpleView::FSimpleViewRetimeToolLatticeButton::GetGeometry(const FMouseInputData & InMouseInput) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094405)

<a id="sym-1094436"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolLatticeButton::HitTest

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeToolLattice.h, строка 57 · prototype

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeToolLatticeButton::HitTest(const FMouseInputData & InMouseInput) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094406)

<a id="sym-1094437"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolLatticeButton::Internal_Press

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeToolLattice.h, строка 59 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeToolLatticeButton::Internal_Press()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094410)

<a id="sym-1094438"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolLatticeButton::Internal_HideShow

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeToolLattice.h, строка 61 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeToolLatticeButton::Internal_HideShow(const bool bInVisible)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094411)

<a id="sym-1094439"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::FSimpleViewRetimeToolLattice

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeToolLattice.h, строка 83 · prototype

```
UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::FSimpleViewRetimeToolLattice(const TSharedRef<FToolableTimeline> & InTimeline)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094413)

<a id="sym-1094440"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::~FSimpleViewRetimeToolLattice

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeToolLattice.h, строка 84 · prototype

```
UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::~FSimpleViewRetimeToolLattice()
```

Явное объявление · строки 84–84

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1094441"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::Paint

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeToolLattice.h, строка 86 · prototype

```
int32 UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::Paint(FMouseDrawInputData InMouseDrawInput,const TRange<FFrameNumber> & InRange) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094418)

<a id="sym-1094442"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::HitTestHandle

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeToolLattice.h, строка 88 · prototype

```
ELatticeButtonType UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::HitTestHandle(const FMouseInputData & InMouseInput,const TRange<FFrameNumber> & InRange) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094414)

<a id="sym-1094443"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::GetHoveredButton

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeToolLattice.h, строка 91 · prototype

```
ELatticeButtonType UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::GetHoveredButton() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094421)

<a id="sym-1094444"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::IsAnyButtonHovered

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeToolLattice.h, строка 92 · prototype

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::IsAnyButtonHovered() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094422)

<a id="sym-1094445"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::SetHoveredButton

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeToolLattice.h, строка 93 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::SetHoveredButton(const ELatticeButtonType InButtonType)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094423)

<a id="sym-1094446"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::GetPressedButton

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeToolLattice.h, строка 95 · prototype

```
ELatticeButtonType UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::GetPressedButton() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094424)

<a id="sym-1094447"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::IsAnyButtonPressed

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeToolLattice.h, строка 96 · prototype

```
bool UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::IsAnyButtonPressed() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094425)

<a id="sym-1094448"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::SetPressedButton

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeToolLattice.h, строка 97 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::SetPressedButton(const ELatticeButtonType InButton)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094426)

<a id="sym-1094449"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::ResetButtonState

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeToolLattice.h, строка 99 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::ResetButtonState()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094420)

<a id="sym-1094450"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::NotifyRangeChanged

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeToolLattice.h, строка 105 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::NotifyRangeChanged(const FMouseInputData & InMouseInput,const TRange<FFrameNumber> & InRange) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094417)

<a id="sym-1094451"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::UpdateCenterButtonMouseMove

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeToolLattice.h, строка 107 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::UpdateCenterButtonMouseMove(const FMouseInputData & InMouseInput)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094415)

<a id="sym-1094452"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::ResetHighlights

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeToolLattice.h, строка 109 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::ResetHighlights()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094416)

<a id="sym-1094453"></a>

## UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::LockPressedState

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewRetimeToolLattice.h, строка 111 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewRetimeToolLattice::LockPressedState()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094419)

<a id="sym-1094454"></a>

## FSimpleViewTimelineAnchor::FSimpleViewTimelineAnchor

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewTimelineAnchor.cpp, строка 16 · function

```
FSimpleViewTimelineAnchor::FSimpleViewTimelineAnchor(const FFrameTime & InFrameTime)
```

AST · строки 16–19

```
17 Инициализирует — : FrameTime(InFrameTime)
18 Пустое тело функции.
```

<a id="sym-1094455"></a>

## FSimpleViewTimelineAnchor::GetPaintGeometry

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewTimelineAnchor.cpp, строка 21 · function

```
void FSimpleViewTimelineAnchor::GetPaintGeometry(const TSharedRef<FToolableTimeline> & InTimeline,const FGeometry & InGeometry,FGeometry & OutAnchorBarGeometry,FGeometry & OutCloseButtonGeometry) const
```

Передаёт управление Internal_GetGeometry с аргументами InTimeline, InGeometry, 0., OutAnchorBarGeometry, OutCloseButtonGeometry. Сам вызов записан как отдельная инструкция.

AST · строки 21–27

```
26 Вызывает Internal_GetGeometry(InTimeline, InGeometry, 0., OutAnchorBarGeometry, OutCloseButtonGeometry)
```

<a id="sym-1094456"></a>

## FSimpleViewTimelineAnchor::GetHitGeometry

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewTimelineAnchor.cpp, строка 29 · function

```
void FSimpleViewTimelineAnchor::GetHitGeometry(const TSharedRef<FToolableTimeline> & InTimeline,const FGeometry & InGeometry,FGeometry & OutAnchorBarGeometry,FGeometry & OutCloseButtonGeometry) const
```

Передаёт управление Internal_GetGeometry с аргументами InTimeline, InGeometry, UE::Sequencer::SimpleView::RetimeTool::ExtraHitPadding, OutAnchorBarGeometry, OutCloseButtonGeometry. Сам вызов записан как отдельная инструкция.

AST · строки 29–35

```
34 Вызывает Internal_GetGeometry(InTimeline, InGeometry, UE::Sequencer::SimpleView::RetimeTool::ExtraHitPadding, OutAnchorBarGeometry, OutCloseButtonGeometry)
```

<a id="sym-1094457"></a>

## FSimpleViewTimelineAnchor::Internal_GetGeometry

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewTimelineAnchor.cpp, строка 37 · function

```
void FSimpleViewTimelineAnchor::Internal_GetGeometry(const TSharedRef<FToolableTimeline> & InTimeline,const FGeometry & InGeometry,const double InExtraHorizontalPadding,FGeometry & OutAnchorBarGeometry,FGeometry & OutCloseButtonGeometry) const
```

AST · строки 37–104

```
43 Объявляет — using namespace UE::Sequencer::SimpleView;
44 Объявляет — using namespace UE::Sequencer::SimpleView::RetimeTool;
46 Объявляет — const UToolableTimelineSettings& TimelineSettings = InTimeline->GetTimelineSettings();
47 Объявляет — const TSharedRef<FToolableTimeSliderController> TimeSliderController = InTimeline->GetTimeSliderController();
49 Объявляет — const FVector2d GeometrySize = InGeometry.GetLocalSize();
50 Объявляет — const double TickSize = TimeSliderController->GetMajorTickDrawSize();
52 Объявляет — const FSequencerTimeSliderController::FScrubRangeToScreen RangeToScreen(TimeSliderController->GetViewRange(), GeometrySize);
55 Объявляет — const FFrameRate TickResolution = TimeSliderController->GetTickResolution();
56 Объявляет — const double BarOffsetPx = RangeToScreen.InputToLocalX(TickResolution.AsSeconds(FrameTime));
60 Объявляет — double AnchorPadding;
61 Объявляет — double AnchorBarOffsetPy;
64 Выбор ветви — switch (TimelineSettings.Settings.LabelVerticalAlignment)
66   Ветка default
67   Ветка VAlign_Fill
68   Ветка VAlign_Center
69     Записывает в AnchorPadding значение 2.f
70     Записывает в AnchorBarOffsetPy значение (bIsAnchorBarHighlighted/* || bIsCloseButtonHighlighted*/) ? (TickSize + AnchorPadding) : AnchorPadding
73     Выходит из ближайшего цикла или switch — break;
74   Ветка VAlign_Top
75     Записывает в AnchorPadding значение 0.f
76     Записывает в AnchorBarOffsetPy значение TickSize + AnchorPadding
78     Выходит из ближайшего цикла или switch — break;
79   Ветка VAlign_Bottom
80     Записывает в AnchorPadding значение 0.f
81     Записывает в AnchorBarOffsetPy значение AnchorPadding
83     Выходит из ближайшего цикла или switch — break;
87 Объявляет — const double ActualAnchorWidth = AnchorWidth + InExtraHorizontalPadding;
88 Объявляет — const double AnchorBarHeight = GeometrySize.Y - AnchorBarOffsetPy;
91 Объявляет — const FVector2d AnchorBarSize = FVector2d(ActualAnchorWidth, AnchorBarHeight);
93 Объявляет — const double AnchorBarOffsetPx = BarOffsetPx - (AnchorBarSize.X * 0.5);
94 Объявляет — const FVector2d AnchorBarOffset = FVector2d(AnchorBarOffsetPx, AnchorBarOffsetPy);
96 Записывает в OutAnchorBarGeometry значение InGeometry.MakeChild(AnchorBarSize, FSlateLayoutTransform(AnchorBarOffset))
```

<a id="sym-1094458"></a>

## FSimpleViewTimelineAnchor::DrawAnchor

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewTimelineAnchor.cpp, строка 106 · function

```
int32 FSimpleViewTimelineAnchor::DrawAnchor(const FSimpleViewTimelineAnchor * const InOptionalPrevAnchor,const FSimpleViewTimelineAnchor * const InOptionalNextAnchor,FMouseDrawInputData & MouseDrawInput) const
```

AST · строки 106–119

```
110 Объявляет — FGeometry AnchorBarGeometry;
111 Объявляет — FGeometry CloseButtonGeometry;
112 Вызывает GetPaintGeometry(MouseDrawInput.Timeline, MouseDrawInput.Geometry, AnchorBarGeometry, CloseButtonGeometry)
114 Вызывает DrawGradients(InOptionalNextAnchor, MouseDrawInput, AnchorBarGeometry)
115 Вызывает DrawAnchorBars(InOptionalPrevAnchor, InOptionalNextAnchor, MouseDrawInput, AnchorBarGeometry)
116 Вызывает DrawCloseButton(MouseDrawInput, CloseButtonGeometry)
118 Возвращает MouseDrawInput.IncrementDrawLayer().LayerId
```

<a id="sym-1094459"></a>

## FSimpleViewTimelineAnchor::DrawGradients

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewTimelineAnchor.cpp, строка 121 · function

```
int32 FSimpleViewTimelineAnchor::DrawGradients(const FSimpleViewTimelineAnchor * const InOptionalNextAnchor,FMouseDrawInputData & MouseDrawInput,const FGeometry & AnchorBarGeometry) const
```

AST · строки 121–187

```
125 Если (!InOptionalNextAnchor)
127   Возвращает MouseDrawInput.LayerId
130 Объявляет — const TSharedRef<FToolableTimeline> Timeline = MouseDrawInput.Timeline;
131 Объявляет — const UToolableTimelineSettings& TimelineSettings = Timeline->GetTimelineSettings();
136 Объявляет — const FLinearColor SelectedGradientColor = TimelineSettings.Settings.ToolHandleColor.CopyWithNewOpacity(.5f);
137 Объявляет — const FLinearColor UnselectedGradientColor = TimelineSettings.Settings.ToolRangeColor;
139 Объявляет — FGeometry NextAnchorBarGeometry;
140 Объявляет — FGeometry NextCloseButtonGeometry;
141 Вызывает InOptionalNextAnchor->GetPaintGeometry(Timeline, MouseDrawInput.Geometry, NextAnchorBarGeometry, NextCloseButtonGeometry)
144 Объявляет — const FVector2D NextAnchorBarLocalPosition = MouseDrawInput.Geometry.AbsoluteToLocal(NextAnchorBarGeometry.LocalToAbsolute(FVector2D::ZeroVector));
146 Объявляет — const FVector2D ThisAnchorBarLocalPosition = MouseDrawInput.Geometry.AbsoluteToLocal(AnchorBarGeometry.LocalToAbsolute(FVector2D::ZeroVector));
150 Объявляет — const double LeftX = FMath::Min(ThisAnchorBarLocalPosition.X, NextAnchorBarLocalPosition.X) + UE::Sequencer::SimpleView::RetimeTool::AnchorWidthHalf;
152 Объявляет — const double RightX = FMath::Max(ThisAnchorBarLocalPosition.X, NextAnchorBarLocalPosition.X) + UE::Sequencer::SimpleView::RetimeTool::AnchorWidthHalf;
155 Объявляет — const double GradientWidth = FMath::Max(0.0, RightX - LeftX);
156 Если (GradientWidth <= 0.0)
158   Возвращает MouseDrawInput.LayerId
161 Объявляет — const FVector2D GradientSize = FVector2D(GradientWidth, NextAnchorBarGeometry.GetLocalSize().Y);
162 Объявляет — const FVector2D GradientOffset = FVector2D(LeftX, ThisAnchorBarLocalPosition.Y);
164 Объявляет — const FLinearColor ThisColor = bIsSelected ? SelectedGradientColor : UnselectedGradientColor;
165 Объявляет — const FLinearColor NextColor = InOptionalNextAnchor->bIsSelected ? SelectedGradientColor : UnselectedGradientColor;
167 Объявляет — const bool bForwardOnScreen = (ThisAnchorBarLocalPosition.X <= NextAnchorBarLocalPosition.X);
168 Объявляет — const FLinearColor StartColor = bForwardOnScreen ? ThisColor : NextColor;
169 Объявляет — const FLinearColor EndColor = bForwardOnScreen ? NextColor : ThisColor;
171 Объявляет — const FGeometry GradientGeometry = MouseDrawInput.Geometry.MakeChild(GradientSize, FSlateLayoutTransform(GradientOffset));
173 Объявляет — TArray<FSlateGradientStop> GradientStops;
174 Вызывает GradientStops.Add(FSlateGradientStop(FVector2D::ZeroVector, StartColor))
175 Вызывает GradientStops.Add(FSlateGradientStop(GradientSize, EndColor))
177 Вызывает FSlateDrawElement::MakeGradient( MouseDrawInput.DrawElements, MouseDrawInput.LayerId, GradientGeometry.ToPaintGeometry(), GradientStops, Orient_Vertical, MouseDrawInput.DrawEffects )
186 Возвращает MouseDrawInput.LayerId
```

<a id="sym-1094460"></a>

## FSimpleViewTimelineAnchor::DrawAnchorBars

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewTimelineAnchor.cpp, строка 189 · function

```
int32 FSimpleViewTimelineAnchor::DrawAnchorBars(const FSimpleViewTimelineAnchor * const InOptionalPrevAnchor,const FSimpleViewTimelineAnchor * const InOptionalNextAnchor,FMouseDrawInputData & MouseDrawInput,const FGeometry & InAnchorBarGeometry) const
```

AST · строки 189–260

```
194 Объявляет — const TSharedRef<FToolableTimeline> Timeline = MouseDrawInput.Timeline;
195 Объявляет — const UToolableTimelineSettings& TimelineSettings = Timeline->GetTimelineSettings();
197 Объявляет — const bool bStartAnchor = InOptionalPrevAnchor == nullptr;
198 Объявляет — const bool bEndAnchor = InOptionalNextAnchor == nullptr;
201 Объявляет — const FLinearColor SelectedAnchorColor = bIsSelected ? TimelineSettings.Settings.ToolHandleColor.CopyWithNewOpacity(1.f) : TimelineSettings.Settings.ToolHandleColor.CopyWithNewOpacity(.75f);
204 Объявляет — const FLinearColor AnchorBarColor = bIsAnchorBarHighlighted ? UE::Sequencer::SimpleView::Utils::WhitenColor(SelectedAnchorColor) : SelectedAnchorColor;
208 Если (bStartAnchor || bEndAnchor)
210   Объявляет — static constexpr float CornerBrushWidth = 6.f;
213   Объявляет — const FVector2f AnchorBarPos = MouseDrawInput.Geometry.AbsoluteToLocal(InAnchorBarGeometry.LocalToAbsolute(FVector2D::ZeroVector));
215   Объявляет — const FVector2f AnchorBarSize = InAnchorBarGeometry.GetLocalSize();
217   Объявляет — const float AnchorBarLeftX = AnchorBarPos.X;
218   Объявляет — const float AnchorBarRightX = AnchorBarPos.X + AnchorBarSize.X;
220   Объявляет — const FVector2f BarSize = FVector2f(CornerBrushWidth, AnchorBarSize.Y);
221   Объявляет — const FVector2f BarPosition = bStartAnchor ? FVector2f(AnchorBarLeftX, AnchorBarPos.Y) : FVector2f(AnchorBarRightX - BarSize.X, AnchorBarPos.Y);
226   Вызывает FSlateDrawElement::MakeBox( MouseDrawInput.DrawElements, MouseDrawInput.IncrementDrawLayer().LayerId, MouseDrawInput.Geometry.ToPaintGeometry(BarSize, FSlateLayoutTransform(BarPosition)), bStartAnchor ? FAppStyle::GetBrush(TEXT("Sequencer.Timeline.PlayRange_Bottom_L")) : FAppStyle::GetBrush(TEXT("Sequencer.Timeline.PlayRange_Bottom_R")), MouseDrawInput.DrawEffects, AnchorBarColor )
238   Вызывает FSlateDrawElement::MakeBox( MouseDrawInput.DrawElements, MouseDrawInput.LayerId, MouseDrawInput.Geometry.ToPaintGeometry(BarSize, FSlateLayoutTransform(BarPosition)), bStartAnchor ? FAppStyle::GetBrush(TEXT("Sequencer.Timeline.PlayRange_Top_L")) : FAppStyle::GetBrush(TEXT("Sequencer.Timeline.PlayRange_Top_R")), MouseDrawInput.DrawEffects, AnchorBarColor )
250 Вызывает FSlateDrawElement::MakeBox( MouseDrawInput.DrawElements, MouseDrawInput.IncrementDrawLayer().LayerId, InAnchorBarGeometry.ToPaintGeometry(), FAppStyle::GetBrush(TEXT("WhiteBrush")), MouseDrawInput.DrawEffects, AnchorBarColor )
259 Возвращает MouseDrawInput.LayerId
```

<a id="sym-1094461"></a>

## FSimpleViewTimelineAnchor::DrawCloseButton

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewTimelineAnchor.cpp, строка 262 · function

```
int32 FSimpleViewTimelineAnchor::DrawCloseButton(FMouseDrawInputData & MouseDrawInput,const FGeometry & InButtonGeometry) const
```

AST · строки 262–296

```
265 Объявляет — const TSharedRef<FToolableTimeline> Timeline = MouseDrawInput.Timeline;
266 Объявляет — const TSharedRef<FToolableTimeSliderController> TimeSliderController = Timeline->GetTimeSliderController();
268 Если (TimeSliderController->IsDragging() || !bIsAnchorBarHighlighted || !bIsCloseButtonHighlighted)
272   Возвращает MouseDrawInput.LayerId
275 Объявляет — static const FSlateFontInfo FontInfo = FAppStyle::Get().GetFontStyle(TEXT("FontAwesome.9"));
277 Объявляет — const UToolableTimelineSettings& TimelineSettings = Timeline->GetTimelineSettings();
278 Объявляет — const FLinearColor SelectedAnchorColor = bIsSelected ? TimelineSettings.Settings.ToolHandleColor.CopyWithNewOpacity(1.f) : TimelineSettings.Settings.ToolHandleColor.CopyWithNewOpacity(.75f);
281 Объявляет — const FLinearColor CloseButtonColor = bIsCloseButtonHighlighted ? UE::Sequencer::SimpleView::Utils::WhitenColor(SelectedAnchorColor) : SelectedAnchorColor;
285 Вызывает FSlateDrawElement::MakeText( MouseDrawInput.DrawElements, MouseDrawInput.LayerId, InButtonGeometry.ToPaintGeometry(), FEditorFontGlyphs::Times_Circle, FontInfo, MouseDrawInput.DrawEffects, CloseButtonColor )
295 Возвращает MouseDrawInput.IncrementDrawLayer().LayerId
```

<a id="sym-1094462"></a>

## FSimpleViewTimelineAnchor::FSimpleViewTimelineAnchor

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewTimelineAnchor.h, строка 22 · prototype

```
FSimpleViewTimelineAnchor::FSimpleViewTimelineAnchor()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1094463"></a>

## FSimpleViewTimelineAnchor::FSimpleViewTimelineAnchor

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewTimelineAnchor.h, строка 23 · prototype

```
FSimpleViewTimelineAnchor::FSimpleViewTimelineAnchor(const FFrameTime & InFrameTime)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094454)

<a id="sym-1094464"></a>

## FSimpleViewTimelineAnchor::operator ==

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewTimelineAnchor.h, строка 25 · function

```
bool FSimpleViewTimelineAnchor::operator ==(const FSimpleViewTimelineAnchor & InOther) const
```

Результат определяет оператор == для левого операнда FrameTime и правого операнда InOther.FrameTime.

AST · строки 25–28

```
27 Возвращает FrameTime == InOther.FrameTime
```

<a id="sym-1094465"></a>

## FSimpleViewTimelineAnchor::GetPaintGeometry

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewTimelineAnchor.h, строка 30 · prototype

```
void FSimpleViewTimelineAnchor::GetPaintGeometry(const TSharedRef<UE::Sequencer::ToolableTimeline::FToolableTimeline> & InTimeline,const FGeometry & InGeometry,FGeometry & OutAnchorBarGeometry,FGeometry & OutCloseButtonGeometry) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 112](symbols-1095.md#sym-1094458)

<a id="sym-1094466"></a>

## FSimpleViewTimelineAnchor::GetHitGeometry

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewTimelineAnchor.h, строка 36 · prototype

```
void FSimpleViewTimelineAnchor::GetHitGeometry(const TSharedRef<UE::Sequencer::ToolableTimeline::FToolableTimeline> & InTimeline,const FGeometry & InGeometry,FGeometry & OutAnchorBarGeometry,FGeometry & OutCloseButtonGeometry) const
```

Комментарий исходника

```
Calculate the geometry for this anchor based on the supplied geometry.
```

<a id="sym-1094467"></a>

## FSimpleViewTimelineAnchor::DrawAnchor

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewTimelineAnchor.h, строка 41 · prototype

```
int32 FSimpleViewTimelineAnchor::DrawAnchor(const FSimpleViewTimelineAnchor * const InOptionalPrevAnchor,const FSimpleViewTimelineAnchor * const InOptionalNextAnchor,UE::Sequencer::ToolableTimeline::FMouseDrawInputData & MouseDrawInput) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1094468"></a>

## FSimpleViewTimelineAnchor::DrawGradients

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewTimelineAnchor.h, строка 45 · prototype

```
int32 FSimpleViewTimelineAnchor::DrawGradients(const FSimpleViewTimelineAnchor * InOptionalNextAnchor,UE::Sequencer::ToolableTimeline::FMouseDrawInputData & MouseDrawInput,const FGeometry & AnchorBarGeometry) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 114](symbols-1095.md#sym-1094458)

<a id="sym-1094469"></a>

## FSimpleViewTimelineAnchor::DrawAnchorBars

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewTimelineAnchor.h, строка 49 · prototype

```
int32 FSimpleViewTimelineAnchor::DrawAnchorBars(const FSimpleViewTimelineAnchor * InOptionalPrevAnchor,const FSimpleViewTimelineAnchor * InOptionalNextAnchor,UE::Sequencer::ToolableTimeline::FMouseDrawInputData & MouseDrawInput,const FGeometry & InAnchorBarGeometry) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 115](symbols-1095.md#sym-1094458)

<a id="sym-1094470"></a>

## FSimpleViewTimelineAnchor::DrawCloseButton

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewTimelineAnchor.h, строка 54 · prototype

```
int32 FSimpleViewTimelineAnchor::DrawCloseButton(UE::Sequencer::ToolableTimeline::FMouseDrawInputData & MouseDrawInput,const FGeometry & InButtonGeometry) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 116](symbols-1095.md#sym-1094458)

<a id="sym-1094471"></a>

## FSimpleViewTimelineAnchor::Internal_GetGeometry

Source/Editor/Sequencer/Private/SimpleView/Tools/SimpleViewTimelineAnchor.h, строка 72 · prototype

```
void FSimpleViewTimelineAnchor::Internal_GetGeometry(const TSharedRef<UE::Sequencer::ToolableTimeline::FToolableTimeline> & InTimeline,const FGeometry & InGeometry,const double InExtraHorizontalPadding,FGeometry & OutAnchorBarGeometry,FGeometry & OutCloseButtonGeometry) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 26](symbols-1095.md#sym-1094455) · [строка 34](symbols-1095.md#sym-1094456)

<a id="sym-1094472"></a>

## UE::Sequencer::SimpleView::SSequencerSimpleView::Construct

Source/Editor/Sequencer/Private/SimpleView/Widgets/SSequencerSimpleView.cpp, строка 25 · function

```
void UE::Sequencer::SimpleView::SSequencerSimpleView::Construct(const FArguments & InArgs,const TSharedRef<FSimpleViewTimeline> & InTimeline)
```

AST · строки 25–37

```
27 Записывает в Timeline значение InTimeline
29 Объявляет — const TSharedRef<ToolableTimeline::FToolableTimeSliderController> TimeRangeController = Timeline->GetTimeSliderController();
31 Объявляет — ISequencerWidgetsModule& SequencerWidgets = FModuleManager::Get().LoadModuleChecked<ISequencerWidgetsModule>(TEXT("SequencerWidgets"));
33 Записывает в TimeRangeWidget значение SequencerWidgets.CreateTimeRange(Timeline->GetTimeRangeArgs() , SequencerWidgets.CreateTimeRangeSlider(TimeRangeController))
36 Вызывает Reconstruct()
```

<a id="sym-1094473"></a>

## UE::Sequencer::SimpleView::SSequencerSimpleView::Reconstruct

Source/Editor/Sequencer/Private/SimpleView/Widgets/SSequencerSimpleView.cpp, строка 39 · function

```
void UE::Sequencer::SimpleView::SSequencerSimpleView::Reconstruct()
```

AST · строки 39–160

```
41 Если (!Timeline.IsValid())
43   Завершает вызов без значения
46 Объявляет — const USequencerSimpleViewSettings* const SimpleViewSettings = GetDefault<USequencerSimpleViewSettings>();
47 Если (!SimpleViewSettings)
49   Завершает вызов без значения
52 Объявляет — const TSharedPtr<ISequencer> Sequencer = Timeline->GetSequencer();
53 Если (!Sequencer.IsValid())
55   Завершает вызов без значения
58 Объявляет — const TSharedRef<ISequencer> SequencerRef = Sequencer.ToSharedRef();
60 Объявляет — const bool bTransportControlsVisible = IsPopoutTransportControlsVisible(SequencerRef, SimpleViewSettings->bShowTransportControls);
63 Объявляет — const bool bTransportControlsNextToTimeline = bTransportControlsVisible && !SimpleViewSettings->bShowRangeControls;
66 Объявляет — const TSharedRef<SVerticalBox> MainVerticalBox = SNew(SVerticalBox);
68 Если (bTransportControlsNextToTimeline)
70   Операция — MainVerticalBox->AddSlot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(2.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(0.f, 0.f, 2.f, 0.f) [ ConstructTransportControls(SequencerRef) ] + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ ConstructTimelineArea() ] ]
93 Иначе
95   Операция — MainVerticalBox->AddSlot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(2.f) [ ConstructTimelineArea() ]
105 Если (SimpleViewSettings->bShowRangeControls)
107   Операция — MainVerticalBox->AddSlot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(2.f, 0.f, 2.f, 2.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Fill) [ ConstructTransportControls(SequencerRef) ] + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush(TEXT("ToolPanel.GroupBorder"))) .BorderBackgroundColor(FLinearColor(.5f, .5f, .5f, 1.f)) .Clipping(EWidgetClipping::ClipToBoundsAlways) .Padding(0.f, 1.f) [ TimeRangeWidget.ToSharedRef() ] ] ]
136 Операция — ChildSlot .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ MainVerticalBox ]
144 Если (GEditor)
146   Объявляет — const TWeakPtr<SSequencerSimpleView> ThisWeak = SharedThis(this);
147   Вызывает GEditor->GetTimerManager()->SetTimerForNextTick([ThisWeak]() { if (const TSharedPtr<SSequencerSimpleView> This = ThisWeak.Pin()) { if (const TSharedPtr<ISequencer> Sequencer = This->Timeline->GetSequencer()) { This->PinnedTrackAreaWidget->SetOutliner(Sequencer->GetOutlinerViewWidget()); } } })
159 Вызывает Timeline->RequestRecacheChannels()
```

<a id="sym-1094474"></a>

## UE::Sequencer::SimpleView::SSequencerSimpleView::Reconstruct::__anona01b758d0102

Source/Editor/Sequencer/Private/SimpleView/Widgets/SSequencerSimpleView.cpp, строка 148 · function

```
UE::Sequencer::SimpleView::SSequencerSimpleView::Reconstruct::__anona01b758d0102()
```

Лямбда AST · строки 148–156

```
147 Захват лямбды — [ThisWeak]
149 Если (const TSharedPtr<SSequencerSimpleView> This = ThisWeak.Pin())
151   Если (const TSharedPtr<ISequencer> Sequencer = This->Timeline->GetSequencer())
153     Вызывает This->PinnedTrackAreaWidget->SetOutliner(Sequencer->GetOutlinerViewWidget())
```

<a id="sym-1094475"></a>

## UE::Sequencer::SimpleView::SSequencerSimpleView::ConstructTimelineArea

Source/Editor/Sequencer/Private/SimpleView/Widgets/SSequencerSimpleView.cpp, строка 162 · function

```
TSharedRef<SBox> UE::Sequencer::SimpleView::SSequencerSimpleView::ConstructTimelineArea()
```

AST · строки 162–208

```
164 Объявляет — const TSharedRef<ToolableTimeline::FToolableTimeSliderController> TimeSliderController = Timeline->GetTimeSliderController();
165 Объявляет — const TSharedRef<FTrackAreaViewModel> TrackAreaViewModel = Timeline->GetTrackAreaViewModel();
167 Вызывает SAssignNew(PinnedTrackAreaWidget, SSequencerTrackAreaView, TrackAreaViewModel, TimeSliderController)
168 Вызывает PinnedTrackAreaWidget->SetShowPinned(true)
169 Вызывает PinnedTrackAreaWidget->SetIsPinned(true)
173 Возвращает SNew(SBox) .MinDesiredWidth(200.f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .VAlign(VAlign_Center) .Padding(0.f, 0.f, 0.f, 2.f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush(TEXT("ToolPanel.GroupBorder"))) .BorderBackgroundColor(FLinearColor(.5f, .5f, .5f, 1.f)) .Clipping(EWidgetClipping::ClipToBoundsAlways) .Padding(0) [ Timeline->GenerateTimelineWidget() ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .Clipping(EWidgetClipping::ClipToBounds) [ PinnedTrackAreaWidget.ToSharedRef() ] ] ] ]
```

<a id="sym-1094476"></a>

## UE::Sequencer::SimpleView::SSequencerSimpleView::ConstructTransportControls

Source/Editor/Sequencer/Private/SimpleView/Widgets/SSequencerSimpleView.cpp, строка 210 · function

```
TSharedRef<SBox> UE::Sequencer::SimpleView::SSequencerSimpleView::ConstructTransportControls(const TSharedRef<ISequencer> & InSequencer)
```

AST · строки 210–231

```
212 Возвращает SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(0.f, 0.f, 2.f, 0.f) .Visibility_Lambda([this]() { const TSharedPtr<ISequencer> Sequencer = Timeline->GetSequencer(); if (!Sequencer.IsValid()) { return EVisibility::Collapsed; } const USequencerSimpleViewSettings* const SimpleViewSettings = GetDefault<USequencerSimpleViewSettings>(); const bool bShowTransportControls = SimpleViewSettings ? SimpleViewSettings->bShowTransportControls : true; return IsPopoutTransportControlsVisible(Sequencer.ToSharedRef(), bShowTransportControls) ? EVisibility::Visible : EVisibility::Collapsed; }) [ MakePopoutTransportControls(InSequencer, Timeline->GetTabManager()) ]
```

<a id="sym-1094477"></a>

## UE::Sequencer::SimpleView::SSequencerSimpleView::ConstructTransportControls::__anona01b758d0202

Source/Editor/Sequencer/Private/SimpleView/Widgets/SSequencerSimpleView.cpp, строка 217 · function

```
UE::Sequencer::SimpleView::SSequencerSimpleView::ConstructTransportControls::__anona01b758d0202()
```

Лямбда AST · строки 217–227

```
216 Захват лямбды — [this]
218 Объявляет — const TSharedPtr<ISequencer> Sequencer = Timeline->GetSequencer();
219 Если (!Sequencer.IsValid())
221   Возвращает EVisibility::Collapsed
223 Объявляет — const USequencerSimpleViewSettings* const SimpleViewSettings = GetDefault<USequencerSimpleViewSettings>();
224 Объявляет — const bool bShowTransportControls = SimpleViewSettings ? SimpleViewSettings->bShowTransportControls : true;
225 Возвращает IsPopoutTransportControlsVisible(Sequencer.ToSharedRef(), bShowTransportControls) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1094478"></a>

## UE::Sequencer::SimpleView::SSequencerSimpleView::OnKeyDown

Source/Editor/Sequencer/Private/SimpleView/Widgets/SSequencerSimpleView.cpp, строка 233 · function

```
FReply UE::Sequencer::SimpleView::SSequencerSimpleView::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 233–284

```
235 Если (InKeyEvent.GetKey() == EKeys::Escape && !Timeline->GetActiveTool().IsValid())
237   Если (Timeline->GetKeySelection().ClearSelectedKeys())
239     Возвращает FReply::Handled()
243 Если (Timeline->GetCommandList()->ProcessCommandBindings(InKeyEvent))
245   Возвращает FReply::Handled()
250 Если (InKeyEvent.GetKey() == EKeys::Delete)
252   Возвращает FReply::Handled()
255 Объявляет — const TSharedPtr<ISequencer> Sequencer = Timeline->GetSequencer();
256 Если (!Sequencer.IsValid())
258   Возвращает FReply::Handled()
261 Если (const TSharedPtr<FUICommandList> CommandBindings = Sequencer->GetCommandBindings())
263   Если (CommandBindings->ProcessCommandBindings(InKeyEvent))
265     Возвращает FReply::Handled()
269 Если (FCurveEditorExtension* const CurveEditorExtension = Sequencer->GetViewModel()->CastDynamic<FCurveEditorExtension>())
271   Если (const TSharedPtr<FCurveEditor> CurveEditor = CurveEditorExtension->GetCurveEditor())
273     Если (const TSharedPtr<FUICommandList> CurveEditorCommands = CurveEditor->GetCommands())
275       Если (CurveEditorCommands->ProcessCommandBindings(InKeyEvent))
277         Возвращает FReply::Handled()
283 Возвращает SCompoundWidget::OnKeyDown(InGeometry, InKeyEvent)
```

<a id="sym-1094479"></a>

## UE::Sequencer::SimpleView::SSequencerSimpleView::OnMouseButtonUp

Source/Editor/Sequencer/Private/SimpleView/Widgets/SSequencerSimpleView.cpp, строка 286 · function

```
FReply UE::Sequencer::SimpleView::SSequencerSimpleView::OnMouseButtonUp(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 286–294

```
288 Если (InPointerEvent.GetEffectingButton() != EKeys::RightMouseButton)
290   Возвращает FReply::Unhandled()
293 Возвращает FReply::Handled()
```

<a id="sym-1094480"></a>

## UE::Sequencer::SimpleView::SSequencerSimpleView::GetSequencerWidget

Source/Editor/Sequencer/Private/SimpleView/Widgets/SSequencerSimpleView.cpp, строка 296 · function

```
TSharedPtr<SSequencer> UE::Sequencer::SimpleView::SSequencerSimpleView::GetSequencerWidget() const
```

AST · строки 296–303

```
298 Если (const TSharedPtr<FSequencer> Sequencer = Timeline->GetSequencer())
300   Возвращает Sequencer->GetUnderlyingSequencerWidget()
302 Возвращает nullptr
```

<a id="sym-1094481"></a>

## UE::Sequencer::SimpleView::SSequencerSimpleView::SLATE_BEGIN_ARGS

Source/Editor/Sequencer/Private/SimpleView/Widgets/SSequencerSimpleView.h, строка 33 · function

```
UE::Sequencer::SimpleView::SSequencerSimpleView::SLATE_BEGIN_ARGS(SSequencerSimpleView)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-1094482"></a>

## UE::Sequencer::SimpleView::SSequencerSimpleView::SLATE_END_ARGS

Source/Editor/Sequencer/Private/SimpleView/Widgets/SSequencerSimpleView.h, строка 34 · prototype

```
UE::Sequencer::SimpleView::SSequencerSimpleView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1094483"></a>

## UE::Sequencer::SimpleView::SSequencerSimpleView::Reconstruct

Source/Editor/Sequencer/Private/SimpleView/Widgets/SSequencerSimpleView.h, строка 38 · prototype

```
void UE::Sequencer::SimpleView::SSequencerSimpleView::Reconstruct()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094473)

<a id="sym-1094484"></a>

## UE::Sequencer::SimpleView::SSequencerSimpleView::SupportsKeyboardFocus

Source/Editor/Sequencer/Private/SimpleView/Widgets/SSequencerSimpleView.h, строка 41 · function

```
bool UE::Sequencer::SimpleView::SSequencerSimpleView::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–41

```
41 Возвращает true
```

<a id="sym-1094485"></a>

## UE::Sequencer::SimpleView::SSequencerSimpleView::OnKeyDown

Source/Editor/Sequencer/Private/SimpleView/Widgets/SSequencerSimpleView.h, строка 42 · prototype

```
FReply UE::Sequencer::SimpleView::SSequencerSimpleView::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094478)

<a id="sym-1094486"></a>

## UE::Sequencer::SimpleView::SSequencerSimpleView::OnMouseButtonUp

Source/Editor/Sequencer/Private/SimpleView/Widgets/SSequencerSimpleView.h, строка 43 · prototype

```
FReply UE::Sequencer::SimpleView::SSequencerSimpleView::OnMouseButtonUp(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094479)

<a id="sym-1094487"></a>

## UE::Sequencer::SimpleView::SSequencerSimpleView::ConstructTimelineArea

Source/Editor/Sequencer/Private/SimpleView/Widgets/SSequencerSimpleView.h, строка 47 · prototype

```
TSharedRef<SBox> UE::Sequencer::SimpleView::SSequencerSimpleView::ConstructTimelineArea()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094475)

<a id="sym-1094488"></a>

## UE::Sequencer::SimpleView::SSequencerSimpleView::ConstructTransportControls

Source/Editor/Sequencer/Private/SimpleView/Widgets/SSequencerSimpleView.h, строка 48 · prototype

```
TSharedRef<SBox> UE::Sequencer::SimpleView::SSequencerSimpleView::ConstructTransportControls(const TSharedRef<ISequencer> & InSequencer)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094476)

<a id="sym-1094489"></a>

## UE::Sequencer::SimpleView::SSequencerSimpleView::GetSequencerWidget

Source/Editor/Sequencer/Private/SimpleView/Widgets/SSequencerSimpleView.h, строка 50 · prototype

```
TSharedPtr<SSequencer> UE::Sequencer::SimpleView::SSequencerSimpleView::GetSequencerWidget() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094480)

<a id="sym-1094490"></a>

## UE::Sequencer::SimpleView::SValueStepper::Construct

Source/Editor/Sequencer/Private/SimpleView/Widgets/SValueStepper.cpp, строка 15 · function

```
void UE::Sequencer::SimpleView::SValueStepper::Construct(const FArguments & InArgs)
```

AST · строки 15–94

```
17 Записывает в IsVisibleAttribute значение InArgs._IsVisible
19 Записывает в ValueCommittedDelegate значение InArgs._OnValueCommitted
20 Записывает в LeftButtonClickDelegate значение InArgs._OnLeftButtonClick
21 Записывает в RightButtonClickDelegate значение InArgs._OnRightButtonClick
23 Объявляет — static constexpr float WidgetSpacing = 2.f;
25 Операция — ChildSlot .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(0.f) [ SNew(SHorizontalBox) .IsEnabled(InArgs._IsEnabled) .Visibility_Lambda([this]() { return IsVisibleAttribute.Get(false) ? EVisibility::Visible : EVisibility::Collapsed; }) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.f, 0.f, WidgetSpacing, 0.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), TEXT("HoverHintOnly")) .VAlign(VAlign_Center) .ContentPadding(0.f) .ToolTipText(InArgs._LeftButtonTooltipText) .OnClicked(this, &SValueStepper::HandleLeftButtonClick) [ SNew(SBox) .Padding(InArgs._ButtonContentPadding) [ SNew(SImage) .DesiredSizeOverride(InArgs._ButtonSize) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(InArgs._LeftButtonIcon.GetSmallIcon()) ] ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SSpinBox<double>) .TypeInterface(InArgs._NumericTypeInterface) .MinDesiredWidth(InArgs._MinDesiredSpinBoxWidth) .MinFractionalDigits(InArgs._MinFractionalDigits) .ToolTipText(InArgs._ValueTooltipText) .Font(IDetailLayoutBuilder::GetDetailFont()) .Value(InArgs._InitialValue) .OnValueCommitted(this, &SValueStepper::HandleValueCommitted) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(WidgetSpacing, 0.f, 0.f, 0.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), TEXT("HoverHintOnly")) .VAlign(VAlign_Center) .ContentPadding(0.f) .ToolTipText(InArgs._RightButtonTooltipText) .OnClicked(this, &SValueStepper::HandleRightButtonClick) [ SNew(SBox) .Padding(InArgs._ButtonContentPadding) [ SNew(SImage) .DesiredSizeOverride(InArgs._ButtonSize) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(InArgs._RightButtonIcon.GetSmallIcon()) ] ] ] ]
```

<a id="sym-1094491"></a>

## UE::Sequencer::SimpleView::SValueStepper::Construct::__anone171d37d0102

Source/Editor/Sequencer/Private/SimpleView/Widgets/SValueStepper.cpp, строка 33 · function

```
UE::Sequencer::SimpleView::SValueStepper::Construct::__anone171d37d0102()
```

Лямбда AST · строки 33–35

```
32 Захват лямбды — [this]
34 Возвращает IsVisibleAttribute.Get(false) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1094492"></a>

## UE::Sequencer::SimpleView::SValueStepper::HandleValueCommitted

Source/Editor/Sequencer/Private/SimpleView/Widgets/SValueStepper.cpp, строка 96 · function

```
void UE::Sequencer::SimpleView::SValueStepper::HandleValueCommitted(const double InValue,const ETextCommit::Type InCommitType)
```

Передаёт управление ValueCommittedDelegate.ExecuteIfBound с аргументами InValue. Сам вызов записан как отдельная инструкция.

AST · строки 96–99

```
98 Вызывает ValueCommittedDelegate.ExecuteIfBound(InValue)
```

<a id="sym-1094493"></a>

## UE::Sequencer::SimpleView::SValueStepper::HandleLeftButtonClick

Source/Editor/Sequencer/Private/SimpleView/Widgets/SValueStepper.cpp, строка 101 · function

```
FReply UE::Sequencer::SimpleView::SValueStepper::HandleLeftButtonClick()
```

AST · строки 101–105

```
103 Вызывает LeftButtonClickDelegate.ExecuteIfBound()
104 Возвращает FReply::Handled()
```

<a id="sym-1094494"></a>

## UE::Sequencer::SimpleView::SValueStepper::HandleRightButtonClick

Source/Editor/Sequencer/Private/SimpleView/Widgets/SValueStepper.cpp, строка 107 · function

```
FReply UE::Sequencer::SimpleView::SValueStepper::HandleRightButtonClick()
```

AST · строки 107–111

```
109 Вызывает RightButtonClickDelegate.ExecuteIfBound()
110 Возвращает FReply::Handled()
```

<a id="sym-1094495"></a>

## UE::Sequencer::SimpleView::SValueStepper::DECLARE_DELEGATE_OneParam

Source/Editor/Sequencer/Private/SimpleView/Widgets/SValueStepper.h, строка 15 · function

```
UE::Sequencer::SimpleView::SValueStepper::DECLARE_DELEGATE_OneParam(FOnValueCommitted,double)
```

Границы Ctags · строки 15–21

```
21 Пустое тело функции.
```

<a id="sym-1094496"></a>

## UE::Sequencer::SimpleView::SValueStepper::SLATE_ARGUMENT

Source/Editor/Sequencer/Private/SimpleView/Widgets/SValueStepper.h, строка 22 · prototype

```
UE::Sequencer::SimpleView::SValueStepper::SLATE_ARGUMENT(FSlateIcon,LeftButtonIcon)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1094497"></a>

## UE::Sequencer::SimpleView::SValueStepper::HandleValueCommitted

Source/Editor/Sequencer/Private/SimpleView/Widgets/SValueStepper.h, строка 51 · prototype

```
void UE::Sequencer::SimpleView::SValueStepper::HandleValueCommitted(const double InValue,const ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094492)

<a id="sym-1094498"></a>

## UE::Sequencer::SimpleView::SValueStepper::HandleLeftButtonClick

Source/Editor/Sequencer/Private/SimpleView/Widgets/SValueStepper.h, строка 52 · prototype

```
FReply UE::Sequencer::SimpleView::SValueStepper::HandleLeftButtonClick()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094493)

<a id="sym-1094499"></a>

## UE::Sequencer::SimpleView::SValueStepper::HandleRightButtonClick

Source/Editor/Sequencer/Private/SimpleView/Widgets/SValueStepper.h, строка 53 · prototype

```
FReply UE::Sequencer::SimpleView::SValueStepper::HandleRightButtonClick()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094494)

<a id="sym-1094500"></a>

## UE::Sequencer::FSkeletalMeshComponentSchema::GetParentObject

Source/Editor/Sequencer/Private/SkeletalMeshComponentSchema.cpp, строка 27 · function

```
UObject * UE::Sequencer::FSkeletalMeshComponentSchema::GetParentObject(UObject * Object) const
```

AST · строки 27–38

```
29 Если (UAnimInstance* AnimInstance = Cast<UAnimInstance>(Object))
31   Возвращает AnimInstance->GetOwningComponent()
33 Если (USkeletalMeshComponent* Component = Cast<USkeletalMeshComponent>(Object))
35   Возвращает Component->GetOwner()
37 Возвращает nullptr
```

<a id="sym-1094501"></a>

## UE::Sequencer::FSkeletalMeshComponentSchema::GetRelevancy

Source/Editor/Sequencer/Private/SkeletalMeshComponentSchema.cpp, строка 40 · function

```
FObjectSchemaRelevancy UE::Sequencer::FSkeletalMeshComponentSchema::GetRelevancy(const UObject * InObject) const
```

AST · строки 40–48

```
42 Если (InObject->IsA<USkeletalMeshComponent>())
44   Возвращает USkeletalMeshComponent::StaticClass()
47 Возвращает FObjectSchemaRelevancy()
```

<a id="sym-1094502"></a>

## UE::Sequencer::FSkeletalMeshComponentSchema::ExtendObjectBindingMenu

Source/Editor/Sequencer/Private/SkeletalMeshComponentSchema.cpp, строка 50 · function

```
TSharedPtr<FExtender> UE::Sequencer::FSkeletalMeshComponentSchema::ExtendObjectBindingMenu(TSharedRef<FUICommandList> CommandList,TWeakPtr<ISequencer> WeakSequencer,TArrayView<UObject * const> ContextSensitiveObjects) const
```

AST · строки 50–80

```
52 Объявляет — UMovieSceneSequence* Sequence = WeakSequencer.Pin()->GetFocusedMovieSceneSequence();
53 Если (!Sequence->GetBindingReferences())
56   Возвращает nullptr
59 Объявляет — TArray<USkeletalMeshComponent*> Components;
60 Перебор — for (UObject* Object : ContextSensitiveObjects)
62   Если (USkeletalMeshComponent* Component = Cast<USkeletalMeshComponent>(Object))
64     Вызывает Components.Add(Component)
68 Если (Components.Num() > 0)
70   Объявляет — TSharedRef<FExtender> AddTrackMenuExtender = MakeShared<FExtender>();
71   Вызывает AddTrackMenuExtender->AddMenuExtension( SequencerMenuExtensionPoints::AddTrackMenu_PropertiesSection, EExtensionHook::Before, CommandList, FMenuExtensionDelegate::CreateRaw(this, &FSkeletalMeshComponentSchema::HandleTrackMenuExtensionAddTrack, WeakSequencer, Components))
76   Возвращает AddTrackMenuExtender
79 Возвращает nullptr
```

<a id="sym-1094503"></a>

## UE::Sequencer::FSkeletalMeshComponentSchema::HandleTrackMenuExtensionAddTrack

Source/Editor/Sequencer/Private/SkeletalMeshComponentSchema.cpp, строка 82 · function

```
void UE::Sequencer::FSkeletalMeshComponentSchema::HandleTrackMenuExtensionAddTrack(FMenuBuilder & AddTrackMenuBuilder,TWeakPtr<ISequencer> WeakSequencer,TArray<USkeletalMeshComponent * > Components) const
```

AST · строки 82–135

```
84 Объявляет — UAnimInstance* AnyAnimInstance = nullptr;
85 Объявляет — UClass* AnyPostProcessAnimBP = nullptr;
87 Перебор — for (USkeletalMeshComponent* Component : Components)
89   Если (UAnimInstance* AnimInstance = Component->GetAnimInstance())
91     Записывает в AnyAnimInstance значение AnimInstance
93   Если (USkeletalMesh* SkelMesh = Component->GetSkeletalMeshAsset())
95     Объявляет — TSubclassOf<UAnimInstance> PostProcessAnimBlueprint = SkelMesh->GetPostProcessAnimBlueprint();
96     Если (UClass* PPAnimInstanceClass = PostProcessAnimBlueprint.Get())
98       Записывает в AnyPostProcessAnimBP значение PPAnimInstanceClass
103 Объявляет — FText AnimInstanceLabel = LOCTEXT("AnimInstanceLabel", "Anim Instance");
104 Объявляет — FText DetailedAnimInstanceText = AnyAnimInstance ? FText::FromName(AnyAnimInstance->GetClass()->ClassGeneratedBy ? AnyAnimInstance->GetClass()->ClassGeneratedBy->GetFName() : AnyAnimInstance->GetClass()->GetFName()) : AnimInstanceLabel;
108 Вызывает AddTrackMenuBuilder.BeginSection("Anim Instance", AnimInstanceLabel)
110 Вызывает AddTrackMenuBuilder.AddMenuEntry( DetailedAnimInstanceText, LOCTEXT("AnimInstanceToolTip", "Add this skeletal mesh component's animation instance."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FSkeletalMeshComponentSchema::BindAnimationInstance, WeakSequencer, Components, EAnimInstanceLocatorFragmentType::AnimInstance) ) )
119 Если (AnyPostProcessAnimBP)
121   Объявляет — FText DetailedPostProcessInstanceText = FText::Format(LOCTEXT("PostProcessInstanceLabelFormat", "{0} [Post Process]"), FText::FromName(AnyPostProcessAnimBP->ClassGeneratedBy ? AnyPostProcessAnimBP->ClassGeneratedBy->GetFName() : AnyPostProcessAnimBP->GetFName()));
124   Вызывает AddTrackMenuBuilder.AddMenuEntry( DetailedPostProcessInstanceText, LOCTEXT("PostProcessInstanceToolTip", "Add this skeletal mesh component's post process instance."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FSkeletalMeshComponentSchema::BindAnimationInstance, WeakSequencer, Components, EAnimInstanceLocatorFragmentType::PostProcessAnimInstance) ) )
134 Вызывает AddTrackMenuBuilder.EndSection()
```

<a id="sym-1094504"></a>

## UE::Sequencer::FSkeletalMeshComponentSchema::BindAnimationInstance

Source/Editor/Sequencer/Private/SkeletalMeshComponentSchema.cpp, строка 137 · function

```
void UE::Sequencer::FSkeletalMeshComponentSchema::BindAnimationInstance(TWeakPtr<ISequencer> WeakSequencer,TArray<USkeletalMeshComponent * > Components,EAnimInstanceLocatorFragmentType Type) const
```

AST · строки 137–252

```
139 Объявляет — using namespace UE::UniversalObjectLocator;
141 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
142 Если (!Sequencer)
144   Завершает вызов без значения
147 Объявляет — FScopedTransaction Transaction(LOCTEXT("BindAnimInstance", "Add Anim Instance to Sequencer"));
149 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
150 Если (!Sequence)
152   Завершает вызов без значения
155 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
156 Объявляет — FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences();
158 Если (!MovieScene || !BindingReferences)
160   Завершает вызов без значения
163 Объявляет — FUniversalObjectLocator AnimInstanceLocator;
164 Вызывает AnimInstanceLocator.AddFragment<FAnimInstanceLocatorFragment>(Type)
166 Объявляет — TMap<FGuid, USkeletalMeshComponent*> AllComponentGuids;
168 Объявляет — static constexpr bool bCreate = true;
169 Перебор — for (USkeletalMeshComponent* Component : Components)
171   Объявляет — FGuid ComponentID = Sequencer->GetHandleToObject(Component, bCreate);
172   Если (ComponentID.IsValid())
174     Вызывает AllComponentGuids.Add(ComponentID, Component)
180 Объявляет — const int32 Num = MovieScene->GetPossessableCount();
181 Цикл — for (int32 Index = 0; Index < Num; ++Index)
183   Объявляет — const FMovieScenePossessable& Possessable = MovieScene->GetPossessable(Index);
185   Объявляет — FGuid ParentID = Possessable.GetParent();
186   Если (ParentID.IsValid() && AllComponentGuids.Contains(ParentID))
188     Перебор — for (const FMovieSceneBindingReference& Reference : BindingReferences->GetReferences(Possessable.GetGuid()))
190       Если (Reference.Locator == AnimInstanceLocator)
192         Вызывает AllComponentGuids.Remove(ParentID)
193         Выходит из ближайшего цикла или switch — break;
197   Если (AllComponentGuids.Num() == 0)
199     Завершает вызов без значения
204 Вызывает Sequence->Modify()
205 Вызывает MovieScene->Modify()
207 Перебор — for (const TPair<FGuid, USkeletalMeshComponent*>& Pair : AllComponentGuids)
209   Объявляет — UClass* AnimClass = nullptr;
210   Объявляет — FString NameString;
212   Если (Type == EAnimInstanceLocatorFragmentType::AnimInstance)
214     Записывает в AnimClass значение Pair.Value->AnimClass.Get()
215     Если (AnimClass)
217       Записывает в NameString значение AnimClass->ClassGeneratedBy ? AnimClass->ClassGeneratedBy->GetName() : AnimClass->GetName()
219     Иначе
221       Записывает в NameString значение LOCTEXT("AnimInstanceLabel", "Anim Instance").ToString()
224   Иначе
226     Если (USkeletalMesh* SkeletalMesh = Pair.Value->GetSkeletalMeshAsset())
228       Записывает в AnimClass значение SkeletalMesh->GetPostProcessAnimBlueprint().Get()
231     Если (AnimClass)
233       Записывает в NameString значение FText::Format(LOCTEXT("PostProcessAnimInstanceFormat", "{0} (Post Process)"), FText::FromName(AnimClass->ClassGeneratedBy ? AnimClass->ClassGeneratedBy->GetFName() : AnimClass->GetFName()) ).ToString()
237     Иначе
239       Записывает в NameString значение LOCTEXT("PostProcessAnimInstanceLabel", "Post Process Anim Instance").ToString()
243   Объявляет — FGuid PossessableGuid = MovieScene->AddPossessable(NameString, AnimClass ? AnimClass : UAnimInstance::StaticClass());
244   Вызывает BindingReferences->AddBinding(PossessableGuid, CopyTemp(AnimInstanceLocator))
246   Объявляет — FMovieScenePossessable* NewPossessable = MovieScene->FindPossessable(PossessableGuid);
247   Если (ensure(NewPossessable))
249     Вызывает NewPossessable->SetParent(Pair.Key, MovieScene)
```

<a id="sym-1094505"></a>

## UE::Sequencer::FSkeletalMeshComponentSchema::GetParentObject

Source/Editor/Sequencer/Private/SkeletalMeshComponentSchema.h, строка 21 · prototype

```
UObject * UE::Sequencer::FSkeletalMeshComponentSchema::GetParentObject(UObject * Object) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094500)

<a id="sym-1094506"></a>

## UE::Sequencer::FSkeletalMeshComponentSchema::GetRelevancy

Source/Editor/Sequencer/Private/SkeletalMeshComponentSchema.h, строка 22 · prototype

```
FObjectSchemaRelevancy UE::Sequencer::FSkeletalMeshComponentSchema::GetRelevancy(const UObject * InObject) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094501)

<a id="sym-1094507"></a>

## UE::Sequencer::FSkeletalMeshComponentSchema::ExtendObjectBindingMenu

Source/Editor/Sequencer/Private/SkeletalMeshComponentSchema.h, строка 23 · prototype

```
TSharedPtr<FExtender> UE::Sequencer::FSkeletalMeshComponentSchema::ExtendObjectBindingMenu(TSharedRef<FUICommandList> CommandList,TWeakPtr<ISequencer> WeakSequencer,TArrayView<UObject * const> ContextSensitiveObjects) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094502)

<a id="sym-1094508"></a>

## UE::Sequencer::FSkeletalMeshComponentSchema::HandleTrackMenuExtensionAddTrack

Source/Editor/Sequencer/Private/SkeletalMeshComponentSchema.h, строка 27 · prototype

```
void UE::Sequencer::FSkeletalMeshComponentSchema::HandleTrackMenuExtensionAddTrack(FMenuBuilder & AddTrackMenuBuilder,TWeakPtr<ISequencer> WeakSequencer,TArray<USkeletalMeshComponent * > Components) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094503)

<a id="sym-1094509"></a>

## UE::Sequencer::FSkeletalMeshComponentSchema::BindAnimationInstance

Source/Editor/Sequencer/Private/SkeletalMeshComponentSchema.h, строка 28 · prototype

```
void UE::Sequencer::FSkeletalMeshComponentSchema::BindAnimationInstance(TWeakPtr<ISequencer> WeakSequencer,TArray<USkeletalMeshComponent * > Components,EAnimInstanceLocatorFragmentType Type) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094504)

<a id="sym-1094510"></a>

## UE::Sequencer::ToolableTimeline::FChannelKeyRangeCache::FChannelKeyRangeCache

Source/Editor/Sequencer/Private/ToolableTimeline/Caches/ChannelKeyRangeCache.h, строка 48 · prototype

```
UE::Sequencer::ToolableTimeline::FChannelKeyRangeCache::FChannelKeyRangeCache()
```

Явное объявление · строки 48–48

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1094511"></a>

## UE::Sequencer::ToolableTimeline::FChannelKeyRangeCache::FChannelKeyRangeCache

Source/Editor/Sequencer/Private/ToolableTimeline/Caches/ChannelKeyRangeCache.h, строка 50 · function

```
UE::Sequencer::ToolableTimeline::FChannelKeyRangeCache::FChannelKeyRangeCache(const TViewModelPtr<FChannelModel> & InChannelModel,const TRange<FFrameNumber> & InFrameRange=TRange<FFrameNumber>::All ())
```

AST · строки 50–86

```
52 Инициализирует — : WeakChannelModel(InChannelModel)
54 Если (!InChannelModel.IsValid())
56   Завершает вызов без значения
59 Объявляет — const TSharedPtr<IKeyArea> KeyArea = InChannelModel->GetKeyArea();
60 Если (!KeyArea.IsValid())
62   Завершает вызов без значения
65 Объявляет — TArray<FKeyHandle> KeyHandles;
66 Вызывает KeyArea->GetKeyHandles(KeyHandles, InFrameRange)
67 Если (KeyHandles.IsEmpty())
69   Завершает вызов без значения
72 Объявляет — TArray<FFrameNumber> KeyTimes;
73 Вызывает KeyTimes.SetNumUninitialized(KeyHandles.Num())
74 Вызывает KeyArea->GetKeyTimes(KeyHandles, KeyTimes)
76 Вызывает KeyCache.Reserve(KeyHandles.Num())
78 Цикл — for (int32 KeyIndex = 0; KeyIndex < KeyHandles.Num(); ++KeyIndex)
80   Объявляет — TKeyCacheType& CachedKey = KeyCache.AddDefaulted_GetRef();
81   Записывает в CachedKey.Handle значение KeyHandles[KeyIndex]
82   Записывает в CachedKey.InitialFrameTime значение FFrameTime(KeyTimes[KeyIndex])
83   Записывает в CachedKey.LastDraggedFrameTime значение CachedKey.InitialFrameTime
84   Записывает в CachedKey.LastAppliedFrameTime значение CachedKey.InitialFrameTime
```

<a id="sym-1094512"></a>

## UE::Sequencer::ToolableTimeline::FChannelKeyRangeCache::FChannelKeyRangeCache

Source/Editor/Sequencer/Private/ToolableTimeline/Caches/ChannelKeyRangeCache.h, строка 88 · function

```
UE::Sequencer::ToolableTimeline::FChannelKeyRangeCache::FChannelKeyRangeCache(const TViewModelPtr<FChannelModel> & InChannelModel,const TArray<FKeyHandle> & InKeyHandles)
```

AST · строки 88–137

```
90 Инициализирует — : WeakChannelModel(InChannelModel)
92 Если (!InChannelModel.IsValid() || InKeyHandles.IsEmpty())
94   Завершает вызов без значения
97 Объявляет — const TSharedPtr<IKeyArea> KeyArea = InChannelModel->GetKeyArea();
98 Если (!KeyArea.IsValid())
100   Завершает вызов без значения
103 Объявляет — TSet<FKeyHandle> UniqueKeyHandles;
104 Вызывает UniqueKeyHandles.Reserve(InKeyHandles.Num())
106 Объявляет — TArray<FKeyHandle> KeyHandleArray;
107 Вызывает KeyHandleArray.Reserve(InKeyHandles.Num())
109 Перебор — for (const FKeyHandle KeyHandle : InKeyHandles)
111   Если (!UniqueKeyHandles.Contains(KeyHandle))
113     Вызывает UniqueKeyHandles.Add(KeyHandle)
114     Вызывает KeyHandleArray.Add(KeyHandle)
118 Если (UniqueKeyHandles.IsEmpty())
120   Завершает вызов без значения
123 Объявляет — TArray<FFrameNumber> KeyTimes;
124 Вызывает KeyTimes.SetNumUninitialized(UniqueKeyHandles.Num())
125 Вызывает KeyArea->GetKeyTimes(KeyHandleArray, KeyTimes)
127 Вызывает KeyCache.Reserve(UniqueKeyHandles.Num())
129 Цикл — for (int32 KeyIndex = 0; KeyIndex < KeyHandleArray.Num(); ++KeyIndex)
131   Объявляет — TKeyCacheType& CachedKey = KeyCache.AddDefaulted_GetRef();
132   Записывает в CachedKey.Handle значение KeyHandleArray[KeyIndex]
133   Записывает в CachedKey.InitialFrameTime значение FFrameTime(KeyTimes[KeyIndex])
134   Записывает в CachedKey.LastDraggedFrameTime значение CachedKey.InitialFrameTime
135   Записывает в CachedKey.LastAppliedFrameTime значение CachedKey.InitialFrameTime
```

<a id="sym-1094513"></a>

## UE::Sequencer::ToolableTimeline::FChannelKeyRangeCache::ForEachKey

Source/Editor/Sequencer/Private/ToolableTimeline/Caches/ChannelKeyRangeCache.h, строка 139 · function

```
void UE::Sequencer::ToolableTimeline::FChannelKeyRangeCache::ForEachKey(TFunctionRef<bool (FChannelKeyRangeCache<TKeyCacheType> &,const TViewModelPtr<FChannelModel> &,const int32,TKeyCacheType &)> InFunction)
```

AST · строки 139–156

```
142 Объявляет — const TViewModelPtr<FChannelModel> ChannelModel = WeakChannelModel.Pin();
143 Если (!ChannelModel.IsValid())
145   Завершает вызов без значения
149 Цикл — for (int32 KeyIndex = 0; KeyIndex < KeyCache.Num(); ++KeyIndex)
151   Если (!InFunction(*this, ChannelModel, KeyIndex, KeyCache[KeyIndex]))
153     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1094514"></a>

## UE::Sequencer::ToolableTimeline::FMultiChannelKeyCache::FMultiChannelKeyCache

Source/Editor/Sequencer/Private/ToolableTimeline/Caches/MultiChannelKeyCache.h, строка 42 · prototype

```
UE::Sequencer::ToolableTimeline::FMultiChannelKeyCache::FMultiChannelKeyCache()
```

Явное объявление · строки 42–42

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1094515"></a>

## UE::Sequencer::ToolableTimeline::FMultiChannelKeyCache::FMultiChannelKeyCache

Source/Editor/Sequencer/Private/ToolableTimeline/Caches/MultiChannelKeyCache.h, строка 45 · function

```
UE::Sequencer::ToolableTimeline::FMultiChannelKeyCache::FMultiChannelKeyCache(const TSharedRef<FToolableTimeline> & InTimeline,const TRange<FFrameNumber> & InFrameRange=TRange<FFrameNumber>::All ())
```

AST · строки 45–62

```
48 Перебор — for (const TWeakViewModelPtr<FChannelModel>& WeakChannelModel : InTimeline->GetChannelModels())
50   Объявляет — const TViewModelPtr<FChannelModel> ChannelModel = WeakChannelModel.Pin();
51   Если (!ChannelModel.IsValid()/* || !ChannelModel->IsAnimated()*/)
53     Переходит к следующей итерации — continue;
56   Объявляет — FChannelKeyRangeCache<TKeyCacheType>& NewChannelCache = ChannelCache.Emplace_GetRef(ChannelModel, InFrameRange);
57   Если (NewChannelCache.KeyCache.IsEmpty())
59     Вызывает ChannelCache.Pop(EAllowShrinking::No)
```

<a id="sym-1094516"></a>

## UE::Sequencer::ToolableTimeline::FMultiChannelKeyCache::FMultiChannelKeyCache

Source/Editor/Sequencer/Private/ToolableTimeline/Caches/MultiChannelKeyCache.h, строка 65 · function

```
UE::Sequencer::ToolableTimeline::FMultiChannelKeyCache::FMultiChannelKeyCache(const TSet<FSequencerSelectedKey> & InKeys)
```

AST · строки 65–91

```
67 Объявляет — TMap<TWeakViewModelPtr<FChannelModel>, TArray<FKeyHandle>> KeyHandlesByChannel;
69 Перебор — for (const FSequencerSelectedKey& SelectedKey : InKeys)
71   Если (const TViewModelPtr<FChannelModel> ChannelModel = SelectedKey.WeakChannel.Pin())
73     Вызывает KeyHandlesByChannel.FindOrAdd(ChannelModel).Add(SelectedKey.KeyHandle)
77 Перебор — for (const TPair<TWeakViewModelPtr<FChannelModel>, TArray<FKeyHandle>>& Pair : KeyHandlesByChannel)
79   Объявляет — const TViewModelPtr<FChannelModel> ChannelModel = Pair.Key.Pin();
80   Если (!ChannelModel.IsValid())
82     Переходит к следующей итерации — continue;
85   Объявляет — FChannelKeyRangeCache<TKeyCacheType>& NewChannelCache = ChannelCache.Emplace_GetRef(ChannelModel, Pair.Value);
86   Если (NewChannelCache.KeyCache.IsEmpty())
88     Вызывает ChannelCache.Pop(EAllowShrinking::No)
```

<a id="sym-1094517"></a>

## UE::Sequencer::ToolableTimeline::FMultiChannelKeyCache::~FMultiChannelKeyCache

Source/Editor/Sequencer/Private/ToolableTimeline/Caches/MultiChannelKeyCache.h, строка 93 · prototype

```
UE::Sequencer::ToolableTimeline::FMultiChannelKeyCache::~FMultiChannelKeyCache()
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1094518"></a>

## UE::Sequencer::ToolableTimeline::FMultiChannelKeyCache::Reset

Source/Editor/Sequencer/Private/ToolableTimeline/Caches/MultiChannelKeyCache.h, строка 95 · function

```
void UE::Sequencer::ToolableTimeline::FMultiChannelKeyCache::Reset()
```

AST · строки 95–101

```
97 Вызывает ChannelCache.Reset()
99 Вызывает WeakModifiedObjectsThisDrag.Reset()
100 Вызывает WeakModifiedSectionExtentsThisDrag.Reset()
```

<a id="sym-1094519"></a>

## UE::Sequencer::ToolableTimeline::FMultiChannelKeyCache::IsEmpty

Source/Editor/Sequencer/Private/ToolableTimeline/Caches/MultiChannelKeyCache.h, строка 103 · function

```
bool UE::Sequencer::ToolableTimeline::FMultiChannelKeyCache::IsEmpty() const
```

Возвращает результат ChannelCache.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает ChannelCache.IsEmpty()
```

<a id="sym-1094520"></a>

## UE::Sequencer::ToolableTimeline::FMultiChannelKeyCache::Num

Source/Editor/Sequencer/Private/ToolableTimeline/Caches/MultiChannelKeyCache.h, строка 108 · function

```
int32 UE::Sequencer::ToolableTimeline::FMultiChannelKeyCache::Num() const
```

Возвращает результат ChannelCache.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает ChannelCache.Num()
```

<a id="sym-1094521"></a>

## UE::Sequencer::ToolableTimeline::FMultiChannelKeyCache::GetAllKeyHandles

Source/Editor/Sequencer/Private/ToolableTimeline/Caches/MultiChannelKeyCache.h, строка 114 · function

```
TSet<FKeyHandle> UE::Sequencer::ToolableTimeline::FMultiChannelKeyCache::GetAllKeyHandles() const
```

AST · строки 114–127

```
116 Объявляет — TSet<FKeyHandle> OutKeyHandles;
118 Перебор — for (const FChannelKeyRangeCache<TKeyCacheType>& Cache : ChannelCache)
120   Перебор — for (const TKeyCacheType& KeyCache : Cache.KeyCache)
122     Вызывает OutKeyHandles.Add(KeyCache.Handle)
126 Возвращает OutKeyHandles
```

<a id="sym-1094522"></a>

## UE::Sequencer::ToolableTimeline::FMultiChannelKeyCache::ForEachChannelCache

Source/Editor/Sequencer/Private/ToolableTimeline/Caches/MultiChannelKeyCache.h, строка 131 · function

```
void UE::Sequencer::ToolableTimeline::FMultiChannelKeyCache::ForEachChannelCache(TFunctionRef<bool (FChannelKeyRangeCache<TKeyCacheType> &,const TViewModelPtr<FChannelModel> &)> InFunction)
```

AST · строки 131–147

```
134 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < ChannelCache.Num(); ChannelIndex++)
136   Объявляет — FChannelKeyRangeCache<TKeyCacheType>& Cache = ChannelCache[ChannelIndex];
137   Если (!ensure(Cache.ChannelModel.IsValid()))
139     Переходит к следующей итерации — continue;
142   Если (!InFunction(Cache, Cache.ChannelModel))
144     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1094523"></a>

## UE::Sequencer::ToolableTimeline::FMultiChannelKeyCache::ForEachChannelKey

Source/Editor/Sequencer/Private/ToolableTimeline/Caches/MultiChannelKeyCache.h, строка 149 · function

```
void UE::Sequencer::ToolableTimeline::FMultiChannelKeyCache::ForEachChannelKey(TFunctionRef<bool (FChannelKeyRangeCache<TKeyCacheType> &,const TViewModelPtr<FChannelModel> &,const int32,TKeyCacheType &)> InFunction)
```

AST · строки 149–174

```
152 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < ChannelCache.Num(); ChannelIndex++)
154   Объявляет — bool bContinue = true;
156   Вызывает ForEachChannelKey(ChannelIndex, [&InFunction, &bContinue](FChannelKeyRangeCache<TKeyCacheType>& InCache , const TViewModelPtr<FChannelModel>& InChannelModel , const int32 InKeyIndex , TKeyCacheType& InKeyCache) { if (!InFunction(InCache, InChannelModel, InKeyIndex, InKeyCache)) { bContinue = false; return false; } return true; })
169   Если (!bContinue)
171     Завершает вызов без значения
```

<a id="sym-1094524"></a>

## UE::Sequencer::ToolableTimeline::FMultiChannelKeyCache::ForEachChannelKey::__anoneaf70d640102

Source/Editor/Sequencer/Private/ToolableTimeline/Caches/MultiChannelKeyCache.h, строка 160 · function

```
UE::Sequencer::ToolableTimeline::FMultiChannelKeyCache::ForEachChannelKey::__anoneaf70d640102(FChannelKeyRangeCache<TKeyCacheType>& InCache , const TViewModelPtr<FChannelModel>& InChannelModel , const int32 InKeyIndex , TKeyCacheType& InKeyCache)
```

Лямбда AST · строки 160–167

```
156 Захват лямбды — [&InFunction, &bContinue]
161 Если (!InFunction(InCache, InChannelModel, InKeyIndex, InKeyCache))
163   Записывает в bContinue значение false
164   Возвращает false
166 Возвращает true
```

<a id="sym-1094525"></a>

## UE::Sequencer::ToolableTimeline::FMultiChannelKeyCache::ForEachChannelKey

Source/Editor/Sequencer/Private/ToolableTimeline/Caches/MultiChannelKeyCache.h, строка 176 · function

```
void UE::Sequencer::ToolableTimeline::FMultiChannelKeyCache::ForEachChannelKey(const int32 InChannelIndex,TFunctionRef<bool (FChannelKeyRangeCache<TKeyCacheType> &,const TViewModelPtr<FChannelModel> &,const int32,TKeyCacheType &)> InFunction)
```

AST · строки 176–184

```
180 Если (ensure(ChannelCache.IsValidIndex(InChannelIndex)))
182   Вызывает ChannelCache[InChannelIndex].ForEachKey(InFunction)
```

<a id="sym-1094526"></a>

## UE::Sequencer::ToolableTimeline::FMultiChannelKeyCache::RecomputeForDrag

Source/Editor/Sequencer/Private/ToolableTimeline/Caches/MultiChannelKeyCache.h, строка 186 · function

```
void UE::Sequencer::ToolableTimeline::FMultiChannelKeyCache::RecomputeForDrag(const TSharedRef<FToolableTimeline> & InTimeline,const FFrameTime & InDeltaTickTime)
```

AST · строки 186–220

```
189 Объявляет — const TSharedRef<FToolableTimeSliderController> TimeSliderController = InTimeline->GetTimeSliderController();
190 Объявляет — const FFrameRate TickResolution = TimeSliderController->GetTickResolution();
191 Объявляет — const FFrameRate DisplayRate = TimeSliderController->GetDisplayRate();
193 Объявляет — const bool bSnapEnabled = TimeSliderController->IsSnapEnabled();
194 Объявляет — const int32 ChannelCount = ChannelCache.Num();
198 Если (ChannelCount >= ParallelThreshold)
200   Объявляет — TArray<FChannelKeyRangeCache<TKeyCacheType>>& ChannelCacheRef = ChannelCache;
202   Вызывает ParallelFor(ChannelCount, [&ChannelCacheRef, &TickResolution, &DisplayRate, InDeltaTickTime, bSnapEnabled] (const int32 InChannelIndex) { if (ensure(ChannelCacheRef.IsValidIndex(InChannelIndex))) { RecomputeLastDraggedFrameTimesFromDrag(ChannelCacheRef[InChannelIndex] , TickResolution, DisplayRate, InDeltaTickTime, bSnapEnabled); } })
212 Иначе
214   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < ChannelCount; ++ChannelIndex)
216     Вызывает RecomputeLastDraggedFrameTimesFromDrag(ChannelCache[ChannelIndex] , TickResolution, DisplayRate, InDeltaTickTime, bSnapEnabled)
```

<a id="sym-1094527"></a>

## UE::Sequencer::ToolableTimeline::FMultiChannelKeyCache::RecomputeForDrag::__anoneaf70d640202

Source/Editor/Sequencer/Private/ToolableTimeline/Caches/MultiChannelKeyCache.h, строка 204 · function

```
UE::Sequencer::ToolableTimeline::FMultiChannelKeyCache::RecomputeForDrag::__anoneaf70d640202(const int32 InChannelIndex)
```

Лямбда AST · строки 204–210

```
202 Захват лямбды — [&ChannelCacheRef, &TickResolution, &DisplayRate, InDeltaTickTime, bSnapEnabled]
205 Если (ensure(ChannelCacheRef.IsValidIndex(InChannelIndex)))
207   Вызывает RecomputeLastDraggedFrameTimesFromDrag(ChannelCacheRef[InChannelIndex] , TickResolution, DisplayRate, InDeltaTickTime, bSnapEnabled)
```

<a id="sym-1094528"></a>

## UE::Sequencer::ToolableTimeline::FMultiChannelKeyCache::RestoreInitialFrameTimes

Source/Editor/Sequencer/Private/ToolableTimeline/Caches/MultiChannelKeyCache.h, строка 222 · function

```
void UE::Sequencer::ToolableTimeline::FMultiChannelKeyCache::RestoreInitialFrameTimes()
```

AST · строки 222–256

```
224 Объявляет — const int32 ChannelCount = ChannelCache.Num();
226 Если (ChannelCount >= ParallelThreshold)
228   Объявляет — TArray<FChannelKeyRangeCache<TKeyCacheType>>& ChannelCacheRef = ChannelCache;
230   Вызывает ParallelFor(ChannelCount, [&ChannelCacheRef](const int32 InChannelIndex) { if (!ensure(ChannelCacheRef.IsValidIndex(InChannelIndex))) { return; } FChannelKeyRangeCache<TKeyCacheType>& Cache = ChannelCacheRef[InChannelIndex]; for (TKeyCacheType& KeyCache : Cache.KeyCache) { KeyCache.LastDraggedFrameTime = KeyCache.InitialFrameTime; KeyCache.LastAppliedFrameTime = KeyCache.InitialFrameTime; } })
245 Иначе
247   Перебор — for (FChannelKeyRangeCache<TKeyCacheType>& Cache : ChannelCache)
249     Перебор — for (TKeyCacheType& KeyCache : Cache.KeyCache)
251       Записывает в KeyCache.LastDraggedFrameTime значение KeyCache.InitialFrameTime
252       Записывает в KeyCache.LastAppliedFrameTime значение KeyCache.InitialFrameTime
```

<a id="sym-1094529"></a>

## UE::Sequencer::ToolableTimeline::FMultiChannelKeyCache::RestoreInitialFrameTimes::__anoneaf70d640302

Source/Editor/Sequencer/Private/ToolableTimeline/Caches/MultiChannelKeyCache.h, строка 231 · function

```
UE::Sequencer::ToolableTimeline::FMultiChannelKeyCache::RestoreInitialFrameTimes::__anoneaf70d640302(const int32 InChannelIndex)
```

Лямбда AST · строки 231–243

```
230 Захват лямбды — [&ChannelCacheRef]
232 Если (!ensure(ChannelCacheRef.IsValidIndex(InChannelIndex)))
234   Завершает вызов без значения
237 Объявляет — FChannelKeyRangeCache<TKeyCacheType>& Cache = ChannelCacheRef[InChannelIndex];
238 Перебор — for (TKeyCacheType& KeyCache : Cache.KeyCache)
240   Записывает в KeyCache.LastDraggedFrameTime значение KeyCache.InitialFrameTime
241   Записывает в KeyCache.LastAppliedFrameTime значение KeyCache.InitialFrameTime
```

<a id="sym-1094530"></a>

## UE::Sequencer::ToolableTimeline::FMultiChannelKeyCache::ApplyKeyTimes

Source/Editor/Sequencer/Private/ToolableTimeline/Caches/MultiChannelKeyCache.h, строка 258 · function

```
void UE::Sequencer::ToolableTimeline::FMultiChannelKeyCache::ApplyKeyTimes(const TSharedRef<FToolableTimeline> & InTimeline,const bool bInNotifyMovieSceneDataChanged=true)
```

AST · строки 258–338

```
260 Объявляет — TArray<FPreparedChannelApply> PreparedChannels;
261 Вызывает PrepareKeyTimeChanges(InTimeline, PreparedChannels)
263 Объявляет — bool bAnyChanged = false;
265 Перебор — for (FPreparedChannelApply& Prepared : PreparedChannels)
267   Если (!Prepared.bAnyChanged || !Prepared.KeyArea.IsValid())
269     Переходит к следующей итерации — continue;
272   Объявляет — UObject* const OwningObject = Prepared.OwningObject.Get();
273   Объявляет — UMovieSceneSection* const Section = Prepared.Section.Get();
274   Если (!Section || Section->IsReadOnly())
276     Переходит к следующей итерации — continue;
279   Вызывает MarkOwningObjectModifiedOnce(OwningObject)
281   Если (Prepared.Extents.bInitialized)
283     Объявляет — const TRange<FFrameNumber> SectionRange = Section->GetRange();
284     Объявляет — const FFrameNumber MinFrame = Prepared.Extents.Min.FloorToFrame();
285     Объявляет — const FFrameNumber MaxFrame = Prepared.Extents.Max.CeilToFrame();
287     Если (!SectionRange.Contains(MinFrame))
289       Вызывает Section->ExpandToFrame(MinFrame)
291     Если (!SectionRange.Contains(MaxFrame))
293       Вызывает Section->ExpandToFrame(MaxFrame)
297   Вызывает Prepared.AppliedFrames.SetNumUninitialized(Prepared.KeyHandles.Num())
298   Вызывает Prepared.KeyArea->SetKeyTimes(Prepared.KeyHandles, Prepared.RequestedFrames)
299   Вызывает Prepared.KeyArea->GetKeyTimes(Prepared.KeyHandles, Prepared.AppliedFrames)
301   Цикл — for (int32 KeyIndex = 0; KeyIndex < Prepared.KeyChanges.Num(); ++KeyIndex)
303     Объявляет — FPreparedKeyTimeChange& KeyChange = Prepared.KeyChanges[KeyIndex];
304     Если (ensure(KeyChange.KeyCache) && ensure(Prepared.AppliedFrames.IsValidIndex(KeyIndex)))
309       Записывает в KeyChange.KeyCache->LastAppliedFrameTime значение FFrameTime(Prepared.AppliedFrames[KeyIndex])
312   Записывает в bAnyChanged значение true
315 Если (bAnyChanged)
317   Перебор — for (const TWeakObjectPtr<> WeakObject : WeakModifiedObjectsThisDrag)
319     Если (UMovieSceneSignedObject* const SignedObject = Cast<UMovieSceneSignedObject>(WeakObject.Get()))
321       Вызывает SignedObject->MarkAsChanged()
325   Если (const TSharedPtr<ISequencer> Sequencer = InTimeline->GetSequencer())
327     Если (bInNotifyMovieSceneDataChanged)
329       Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
331     Иначе
333       Вызывает InTimeline->GetTimeSliderController()->InvalidateKeyRendererCache()
334       Вызывает Sequencer->RequestEvaluate()
```

<a id="sym-1094531"></a>

## UE::Sequencer::ToolableTimeline::FMultiChannelKeyCache::RecomputeLastDraggedFrameTimesFromDrag

Source/Editor/Sequencer/Private/ToolableTimeline/Caches/MultiChannelKeyCache.h, строка 373 · function

```
void UE::Sequencer::ToolableTimeline::FMultiChannelKeyCache::RecomputeLastDraggedFrameTimesFromDrag(FChannelKeyRangeCache<TKeyCacheType> & InChannelCache,const FFrameRate & InTickResolution,const FFrameRate & InDisplayRate,const FFrameTime & InDeltaTickTime,const bool bInSnapToFrame)
```

AST · строки 373–398

```
379 Вызывает InChannelCache.ForEachKey([&InTickResolution, &InDisplayRate, bInSnapToFrame, &InDeltaTickTime] (FChannelKeyRangeCache<TKeyCacheType>& InKeyRangeCache , const TViewModelPtr<FChannelModel>& InChannelModel , const int32 InKeyIndex , TKeyCacheType& InKeyCache) { FFrameTime NewKeyTime = InKeyCache.InitialFrameTime + InDeltaTickTime; if (bInSnapToFrame) { const FFrameTime DisplayTime = FFrameRate::TransformTime(NewKeyTime, InTickResolution, InDisplayRate); const FFrameNumber SnappedDisplayFrame = DisplayTime.RoundToFrame(); NewKeyTime = FFrameRate::TransformTime(FFrameTime(SnappedDisplayFrame), InDisplayRate, InTickResolution); } InKeyCache.LastDraggedFrameTime = NewKeyTime; return true; })
```

<a id="sym-1094532"></a>

## UE::Sequencer::ToolableTimeline::FMultiChannelKeyCache::RecomputeLastDraggedFrameTimesFromDrag::__anoneaf70d640402

Source/Editor/Sequencer/Private/ToolableTimeline/Caches/MultiChannelKeyCache.h, строка 384 · function

```
UE::Sequencer::ToolableTimeline::FMultiChannelKeyCache::RecomputeLastDraggedFrameTimesFromDrag::__anoneaf70d640402(FChannelKeyRangeCache<TKeyCacheType>& InKeyRangeCache , const TViewModelPtr<FChannelModel>& InChannelModel , const int32 InKeyIndex , TKeyCacheType& InKeyCache)
```

Лямбда AST · строки 384–397

```
379 Захват лямбды — [&InTickResolution, &InDisplayRate, bInSnapToFrame, &InDeltaTickTime]
385 Объявляет — FFrameTime NewKeyTime = InKeyCache.InitialFrameTime + InDeltaTickTime;
387 Если (bInSnapToFrame)
389   Объявляет — const FFrameTime DisplayTime = FFrameRate::TransformTime(NewKeyTime, InTickResolution, InDisplayRate);
390   Объявляет — const FFrameNumber SnappedDisplayFrame = DisplayTime.RoundToFrame();
391   Записывает в NewKeyTime значение FFrameRate::TransformTime(FFrameTime(SnappedDisplayFrame), InDisplayRate, InTickResolution)
394 Записывает в InKeyCache.LastDraggedFrameTime значение NewKeyTime
396 Возвращает true
```

<a id="sym-1094533"></a>

## UE::Sequencer::ToolableTimeline::FMultiChannelKeyCache::PrepareKeyTimeChanges

Source/Editor/Sequencer/Private/ToolableTimeline/Caches/MultiChannelKeyCache.h, строка 400 · function

```
void UE::Sequencer::ToolableTimeline::FMultiChannelKeyCache::PrepareKeyTimeChanges(const TSharedRef<FToolableTimeline> & InTimeline,TArray<FPreparedChannelApply> & OutPreparedChannels)
```

AST · строки 400–500

```
403 Объявляет — const int32 ChannelCount = ChannelCache.Num();
405 Вызывает OutPreparedChannels.Reset()
406 Вызывает OutPreparedChannels.SetNum(ChannelCount)
408 Объявляет — auto PrepareSingleChannel = [this, &OutPreparedChannels](const int32 InChannelIndex) { if (!ensure(ChannelCache.IsValidIndex(InChannelIndex))) { return; } FChannelKeyRangeCache<TKeyCacheType>& InChannelCache = ChannelCache[InChannelIndex]; const TViewModelPtr<FChannelModel> InChannelModel = InChannelCache.WeakChannelModel.Pin(); if (!InChannelModel.IsValid()) { return; } const TSharedPtr<IKeyArea> KeyArea = InChannelModel->GetKeyArea(); if (!KeyArea.IsValid()) { return; } UMovieSceneSection* const Section = InChannelModel->GetSection(); if (!Section || Section->IsReadOnly()) { return; } UObject* const OwningObject = InChannelModel->GetOwningObject(); FPreparedChannelApply Prepared; Prepared.ChannelIndex = InChannelIndex; Prepared.KeyArea = KeyArea; Prepared.Section = Section; Prepared.OwningObject = OwningObject; Prepared.KeyChanges.Reserve(InChannelCache.KeyCache.Num()); Prepared.KeyHandles.Reserve(InChannelCache.KeyCache.Num()); Prepared.RequestedFrames.Reserve(InChannelCache.KeyCache.Num()); for (TKeyCacheType& InKeyCache : InChannelCache.KeyCache) { // IMPORTANT: // RecomputeForDrag() already produced LastDraggedFrameTime. // Do not resnap here. const FFrameTime NewKeyTime = InKeyCache.LastDraggedFrameTime; // Skip if this key would apply to the same rounded frame as last time. if (AreFrameTimesEquivalentForApply(InKeyCache.LastAppliedFrameTime, NewKeyTime)) { continue; } FPreparedKeyTimeChange& NewChange = Prepared.KeyChanges.AddDefaulted_GetRef(); NewChange.Handle = InKeyCache.Handle; NewChange.NewTime = NewKeyTime; NewChange.RequestedFrame = NewKeyTime.RoundToFrame(); NewChange.KeyCache = &InKeyCache; Prepared.KeyHandles.Add(NewChange.Handle); Prepared.RequestedFrames.Add(NewChange.RequestedFrame); if (!Prepared.Extents.bInitialized) { Prepared.Extents.Min = NewKeyTime; Prepared.Extents.Max = NewKeyTime; Prepared.Extents.bInitialized = true; } else { Prepared.Extents.Min = FMath::Min(Prepared.Extents.Min, NewKeyTime); Prepared.Extents.Max = FMath::Max(Prepared.Extents.Max, NewKeyTime); } Prepared.bAnyChanged = true; } OutPreparedChannels[InChannelIndex] = MoveTemp(Prepared); };
486 Если (ChannelCount >= ParallelThreshold)
488   Вызывает ParallelFor(ChannelCount, [&PrepareSingleChannel](const int32 InChannelIndex) { PrepareSingleChannel(InChannelIndex); })
493 Иначе
495   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < ChannelCount; ++ChannelIndex)
497     Вызывает PrepareSingleChannel(ChannelIndex)
```

<a id="sym-1094534"></a>

## UE::Sequencer::ToolableTimeline::FMultiChannelKeyCache::PrepareKeyTimeChanges::__anoneaf70d640502

Source/Editor/Sequencer/Private/ToolableTimeline/Caches/MultiChannelKeyCache.h, строка 409 · function

```
UE::Sequencer::ToolableTimeline::FMultiChannelKeyCache::PrepareKeyTimeChanges::__anoneaf70d640502(const int32 InChannelIndex)
```

Лямбда AST · строки 409–484

```
408 Захват лямбды — [this, &OutPreparedChannels]
410 Если (!ensure(ChannelCache.IsValidIndex(InChannelIndex)))
412   Завершает вызов без значения
415 Объявляет — FChannelKeyRangeCache<TKeyCacheType>& InChannelCache = ChannelCache[InChannelIndex];
417 Объявляет — const TViewModelPtr<FChannelModel> InChannelModel = InChannelCache.WeakChannelModel.Pin();
418 Если (!InChannelModel.IsValid())
420   Завершает вызов без значения
423 Объявляет — const TSharedPtr<IKeyArea> KeyArea = InChannelModel->GetKeyArea();
424 Если (!KeyArea.IsValid())
426   Завершает вызов без значения
429 Объявляет — UMovieSceneSection* const Section = InChannelModel->GetSection();
430 Если (!Section || Section->IsReadOnly())
432   Завершает вызов без значения
435 Объявляет — UObject* const OwningObject = InChannelModel->GetOwningObject();
437 Объявляет — FPreparedChannelApply Prepared;
438 Записывает в Prepared.ChannelIndex значение InChannelIndex
439 Записывает в Prepared.KeyArea значение KeyArea
440 Записывает в Prepared.Section значение Section
441 Записывает в Prepared.OwningObject значение OwningObject
442 Вызывает Prepared.KeyChanges.Reserve(InChannelCache.KeyCache.Num())
443 Вызывает Prepared.KeyHandles.Reserve(InChannelCache.KeyCache.Num())
444 Вызывает Prepared.RequestedFrames.Reserve(InChannelCache.KeyCache.Num())
446 Перебор — for (TKeyCacheType& InKeyCache : InChannelCache.KeyCache)
451   Объявляет — const FFrameTime NewKeyTime = InKeyCache.LastDraggedFrameTime;
454   Если (AreFrameTimesEquivalentForApply(InKeyCache.LastAppliedFrameTime, NewKeyTime))
456     Переходит к следующей итерации — continue;
459   Объявляет — FPreparedKeyTimeChange& NewChange = Prepared.KeyChanges.AddDefaulted_GetRef();
460   Записывает в NewChange.Handle значение InKeyCache.Handle
461   Записывает в NewChange.NewTime значение NewKeyTime
462   Записывает в NewChange.RequestedFrame значение NewKeyTime.RoundToFrame()
463   Записывает в NewChange.KeyCache значение &InKeyCache
465   Вызывает Prepared.KeyHandles.Add(NewChange.Handle)
466   Вызывает Prepared.RequestedFrames.Add(NewChange.RequestedFrame)
468   Если (!Prepared.Extents.bInitialized)
470     Записывает в Prepared.Extents.Min значение NewKeyTime
471     Записывает в Prepared.Extents.Max значение NewKeyTime
472     Записывает в Prepared.Extents.bInitialized значение true
474   Иначе
476     Записывает в Prepared.Extents.Min значение FMath::Min(Prepared.Extents.Min, NewKeyTime)
477     Записывает в Prepared.Extents.Max значение FMath::Max(Prepared.Extents.Max, NewKeyTime)
480   Записывает в Prepared.bAnyChanged значение true
483 Записывает в OutPreparedChannels[InChannelIndex] значение MoveTemp(Prepared)
```

<a id="sym-1094535"></a>

## UE::Sequencer::ToolableTimeline::FMultiChannelKeyCache::PrepareKeyTimeChanges::__anoneaf70d640602

Source/Editor/Sequencer/Private/ToolableTimeline/Caches/MultiChannelKeyCache.h, строка 489 · function

```
UE::Sequencer::ToolableTimeline::FMultiChannelKeyCache::PrepareKeyTimeChanges::__anoneaf70d640602(const int32 InChannelIndex)
```

Лямбда AST · строки 489–491

```
488 Захват лямбды — [&PrepareSingleChannel]
490 Вызывает PrepareSingleChannel(InChannelIndex)
```

<a id="sym-1094536"></a>

## UE::Sequencer::ToolableTimeline::FMultiChannelKeyCache::ExpandModifiedSectionsToAppliedKeyTimes

Source/Editor/Sequencer/Private/ToolableTimeline/Caches/MultiChannelKeyCache.h, строка 502 · function

```
void UE::Sequencer::ToolableTimeline::FMultiChannelKeyCache::ExpandModifiedSectionsToAppliedKeyTimes()
```

AST · строки 502–526

```
504 Перебор — for (const TPair<TWeakObjectPtr<UMovieSceneSection>, FChannelCacheSectionMinMax>& Pair : WeakModifiedSectionExtentsThisDrag)
506   Объявляет — UMovieSceneSection* const Section = Pair.Key.Get();
507   Объявляет — const FChannelCacheSectionMinMax& Extents = Pair.Value;
508   Если (!Section || !Extents.bInitialized)
510     Переходит к следующей итерации — continue;
513   Объявляет — const TRange<FFrameNumber> SectionRange = Section->GetRange();
514   Объявляет — const FFrameNumber MinFrame = Extents.Min.FloorToFrame();
515   Объявляет — const FFrameNumber MaxFrame = Extents.Max.CeilToFrame();
517   Если (!SectionRange.Contains(MinFrame))
519     Вызывает Section->ExpandToFrame(MinFrame)
521   Если (!SectionRange.Contains(MaxFrame))
523     Вызывает Section->ExpandToFrame(MaxFrame)
```

<a id="sym-1094537"></a>

## UE::Sequencer::ToolableTimeline::FMultiChannelKeyCache::AreFrameTimesEquivalentForApply

Source/Editor/Sequencer/Private/ToolableTimeline/Caches/MultiChannelKeyCache.h, строка 528 · function

```
bool UE::Sequencer::ToolableTimeline::FMultiChannelKeyCache::AreFrameTimesEquivalentForApply(const FFrameTime & InA,const FFrameTime & InB)
```

AST · строки 528–531

```
530 Возвращает InA.RoundToFrame() == InB.RoundToFrame()
```

<a id="sym-1094538"></a>

## UE::Sequencer::ToolableTimeline::FMultiChannelKeyCache::MarkOwningObjectModifiedOnce

Source/Editor/Sequencer/Private/ToolableTimeline/Caches/MultiChannelKeyCache.h, строка 533 · function

```
void UE::Sequencer::ToolableTimeline::FMultiChannelKeyCache::MarkOwningObjectModifiedOnce(UObject * const InOwningObject)
```

AST · строки 533–550

```
535 Если (!InOwningObject || WeakModifiedObjectsThisDrag.Contains(InOwningObject))
537   Завершает вызов без значения
540 Вызывает InOwningObject->SetFlags(RF_Transactional)
541 Вызывает InOwningObject->Modify()
543 Если (UMovieSceneSignedObject* const SignedObject = Cast<UMovieSceneSignedObject>(InOwningObject))
545   Вызывает SignedObject->MarkAsChanged()
546   Вызывает SignedObject->BroadcastChanged()
549 Вызывает WeakModifiedObjectsThisDrag.Add(InOwningObject)
```

<a id="sym-1094539"></a>

## UE::Sequencer::ToolableTimeline::FMultiChannelKeyCache::MergeSectionExtents

Source/Editor/Sequencer/Private/ToolableTimeline/Caches/MultiChannelKeyCache.h, строка 552 · function

```
void UE::Sequencer::ToolableTimeline::FMultiChannelKeyCache::MergeSectionExtents(UMovieSceneSection * const InSection,const FChannelCacheSectionMinMax & InExtents)
```

AST · строки 552–570

```
555 Если (!InSection || !InExtents.bInitialized)
557   Завершает вызов без значения
560 Объявляет — FChannelCacheSectionMinMax& ExistingExtents = WeakModifiedSectionExtentsThisDrag.FindOrAdd(InSection);
561 Если (!ExistingExtents.bInitialized)
563   Записывает в ExistingExtents значение InExtents
565 Иначе
567   Записывает в ExistingExtents.Min значение FMath::Min(ExistingExtents.Min, InExtents.Min)
568   Записывает в ExistingExtents.Max значение FMath::Max(ExistingExtents.Max, InExtents.Max)
```

<a id="sym-1094540"></a>

## UE::Sequencer::ToolableTimeline::AddChannelModelIfKeyable

Source/Editor/Sequencer/Private/ToolableTimeline/Caches/ToolableTimelineChannelCache.cpp, строка 15 · function

```
void UE::Sequencer::ToolableTimeline::AddChannelModelIfKeyable(const TViewModelPtr<FChannelModel> & InChannelModel,TSet<TViewModelPtr<FChannelModel>> & InOutVisitedChannelModels,TSet<TWeakViewModelPtr<FChannelModel>> & OutWeakChannelModels)
```

AST · строки 15–26

```
19 Если (InChannelModel.IsValid() && InChannelModel->GetKeyArea().IsValid() && !InOutVisitedChannelModels.Contains(InChannelModel))
23   Вызывает InOutVisitedChannelModels.Add(InChannelModel)
24   Вызывает OutWeakChannelModels.Add(InChannelModel)
```

<a id="sym-1094541"></a>

## UE::Sequencer::ToolableTimeline::GatherChannelsFromViewModel

Source/Editor/Sequencer/Private/ToolableTimeline/Caches/ToolableTimelineChannelCache.cpp, строка 28 · function

```
void UE::Sequencer::ToolableTimeline::GatherChannelsFromViewModel(const TViewModelPtr<FViewModel> & InViewModel,TSet<TViewModelPtr<FChannelModel>> & InOutVisitedChannelModels,TSet<TWeakViewModelPtr<FChannelModel>> & OutWeakChannelModels)
```

AST · строки 28–68

```
32 Если (!InViewModel.IsValid())
34   Завершает вызов без значения
37 Если (FChannelModel* const ChannelModel = InViewModel->CastThis<FChannelModel>())
39   Вызывает AddChannelModelIfKeyable(InViewModel->CastThisShared<FChannelModel>(), InOutVisitedChannelModels, OutWeakChannelModels)
42 Если (FChannelGroupModel* const ChannelGroup = InViewModel->CastThis<FChannelGroupModel>())
44   Перебор — for (const TWeakViewModelPtr<FChannelModel>& WeakChannel : ChannelGroup->GetChannels())
46     Вызывает AddChannelModelIfKeyable(WeakChannel.Pin(), InOutVisitedChannelModels, OutWeakChannelModels)
50 Если (ITopLevelChannelHolderExtension* const TopLevelChannelHolder = InViewModel->CastThis<ITopLevelChannelHolderExtension>())
52   Перебор — for (const TViewModelPtr<FChannelGroupModel>& TopLevelChannel : TopLevelChannelHolder->GetTopLevelChannels().IterateSubList<FChannelGroupModel>())
54     Перебор — for (const TWeakViewModelPtr<FChannelModel>& WeakChannel : TopLevelChannel->GetChannels())
56       Вызывает AddChannelModelIfKeyable(WeakChannel.Pin(), InOutVisitedChannelModels, OutWeakChannelModels)
61 Цикл — for (FViewModelListIterator ChildIt = InViewModel->GetChildren(EViewModelListType::Outliner); ChildIt; ++ChildIt)
63   Если (const TViewModelPtr<IOutlinerExtension> ChildOutlinerItem = ChildIt->CastThisShared<IOutlinerExtension>())
65     Вызывает GatherChannelsFromViewModel(ChildOutlinerItem, InOutVisitedChannelModels, OutWeakChannelModels)
```

<a id="sym-1094542"></a>

## UE::Sequencer::ToolableTimeline::GatherChannelsFromPinnedOutlinerItem

Source/Editor/Sequencer/Private/ToolableTimeline/Caches/ToolableTimelineChannelCache.cpp, строка 70 · function

```
void UE::Sequencer::ToolableTimeline::GatherChannelsFromPinnedOutlinerItem(const TViewModelPtr<FViewModel> & InViewModel,TSet<TViewModelPtr<FChannelModel>> & InOutVisitedChannelModels,TSet<TWeakViewModelPtr<FChannelModel>> & OutWeakChannelModels)
```

AST · строки 70–92

```
74 Если (!InViewModel.IsValid())
76   Завершает вызов без значения
79 Если (const IPinnableExtension* const PinnableExtension = InViewModel->CastThis<IPinnableExtension>())
81   Если (PinnableExtension && PinnableExtension->IsPinned())
83     Вызывает GatherChannelsFromViewModel(InViewModel, InOutVisitedChannelModels, OutWeakChannelModels)
84     Завершает вызов без значения
88 Цикл — for (FViewModelListIterator ChildIt = InViewModel->GetChildren(EViewModelListType::Outliner); ChildIt; ++ChildIt)
90   Вызывает GatherChannelsFromPinnedOutlinerItem(*ChildIt, InOutVisitedChannelModels, OutWeakChannelModels)
```

<a id="sym-1094543"></a>

## UE::Sequencer::ToolableTimeline::GetAllChannels

Source/Editor/Sequencer/Private/ToolableTimeline/Caches/ToolableTimelineChannelCache.cpp, строка 94 · function

```
TSet<TWeakViewModelPtr<FChannelModel>> UE::Sequencer::ToolableTimeline::GetAllChannels(const ISequencer & InSequencer)
```

AST · строки 94–114

```
96 Объявляет — TSet<TWeakViewModelPtr<FChannelModel>> OutWeakChannelModels;
97 Объявляет — TSet<TViewModelPtr<FChannelModel>> VisitedChannelModels;
99 Объявляет — const TSharedPtr<FSequencerEditorViewModel> RootViewModel = InSequencer.GetViewModel();
100 Если (!RootViewModel.IsValid())
102   Возвращает OutWeakChannelModels
105 Объявляет — const TViewModelPtr<FSequenceModel> RootSequenceModel = RootViewModel->GetRootSequenceModel();
106 Если (!RootSequenceModel.IsValid())
108   Возвращает OutWeakChannelModels
111 Вызывает GatherChannelsFromViewModel(RootSequenceModel, VisitedChannelModels, OutWeakChannelModels)
113 Возвращает OutWeakChannelModels
```

<a id="sym-1094544"></a>

## UE::Sequencer::ToolableTimeline::GetChannelsFromSelectedOutlinerItems

Source/Editor/Sequencer/Private/ToolableTimeline/Caches/ToolableTimelineChannelCache.cpp, строка 116 · function

```
TSet<TWeakViewModelPtr<FChannelModel>> UE::Sequencer::ToolableTimeline::GetChannelsFromSelectedOutlinerItems(const ISequencer & InSequencer)
```

AST · строки 116–139

```
118 Объявляет — TSet<TWeakViewModelPtr<FChannelModel>> OutWeakChannelModels;
119 Объявляет — TSet<TViewModelPtr<FChannelModel>> VisitedChannelModels;
121 Объявляет — const TSharedPtr<FSequencerEditorViewModel> RootViewModel = InSequencer.GetViewModel();
122 Если (!RootViewModel.IsValid())
124   Возвращает OutWeakChannelModels
127 Объявляет — const TSharedPtr<FSequencerSelection> Selection = RootViewModel->GetSelection();
128 Если (!Selection.IsValid())
130   Возвращает OutWeakChannelModels
133 Перебор — for (const TViewModelPtr<IOutlinerExtension>& SelectedOutlinerItem : Selection->Outliner)
135   Вызывает GatherChannelsFromViewModel(SelectedOutlinerItem, VisitedChannelModels, OutWeakChannelModels)
138 Возвращает OutWeakChannelModels
```

<a id="sym-1094545"></a>

## UE::Sequencer::ToolableTimeline::GetChannelsFromPinnedOutlinerItems

Source/Editor/Sequencer/Private/ToolableTimeline/Caches/ToolableTimelineChannelCache.cpp, строка 141 · function

```
TSet<TWeakViewModelPtr<FChannelModel>> UE::Sequencer::ToolableTimeline::GetChannelsFromPinnedOutlinerItems(const ISequencer & InSequencer)
```

AST · строки 141–161

```
143 Объявляет — TSet<TWeakViewModelPtr<FChannelModel>> OutWeakChannelModels;
144 Объявляет — TSet<TViewModelPtr<FChannelModel>> VisitedChannelModels;
146 Объявляет — const TSharedPtr<FSequencerEditorViewModel> RootViewModel = InSequencer.GetViewModel();
147 Если (!RootViewModel.IsValid())
149   Возвращает OutWeakChannelModels
152 Объявляет — const TViewModelPtr<FSequenceModel> RootSequenceModel = RootViewModel->GetRootSequenceModel();
153 Если (!RootSequenceModel.IsValid())
155   Возвращает OutWeakChannelModels
158 Вызывает GatherChannelsFromPinnedOutlinerItem(RootSequenceModel, VisitedChannelModels, OutWeakChannelModels)
160 Возвращает OutWeakChannelModels
```

<a id="sym-1094546"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineChannelCache::FToolableTimelineChannelCache

Source/Editor/Sequencer/Private/ToolableTimeline/Caches/ToolableTimelineChannelCache.cpp, строка 163 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimelineChannelCache::FToolableTimelineChannelCache(const FToolableTimeline & InTimeline)
```

AST · строки 163–193

```
165 Объявляет — const TSharedPtr<FSequencer> Sequencer = InTimeline.GetSequencer();
166 Если (!Sequencer.IsValid())
168   Завершает вызов без значения
171 Объявляет — const FSequencer& SequencerRef = *Sequencer;
173 Выбор ветви — switch (InTimeline.GetTimelineSettings().Settings.KeyDisplay)
175   Ветка default
176   Ветка ETimelineKeyDisplay::SelectedAndPinned
177     Вызывает WeakChannelModels.Append(GetChannelsFromSelectedOutlinerItems(SequencerRef))
178     Вызывает GatherChannelsFromAdditionalSelectedViewModels(SequencerRef, WeakChannelModels)
179     Вызывает WeakChannelModels.Append(GetChannelsFromPinnedOutlinerItems(SequencerRef))
180     Выходит из ближайшего цикла или switch — break;
182   Ветка ETimelineKeyDisplay::Selected
183     Вызывает WeakChannelModels.Append(GetChannelsFromSelectedOutlinerItems(SequencerRef))
184     Вызывает GatherChannelsFromAdditionalSelectedViewModels(SequencerRef, WeakChannelModels)
185     Выходит из ближайшего цикла или switch — break;
187   Ветка ETimelineKeyDisplay::All
188     Вызывает WeakChannelModels.Append(GetAllChannels(SequencerRef))
189     Выходит из ближайшего цикла или switch — break;
192 Вызывает ApplyExtendedFilters(InTimeline)
```

<a id="sym-1094547"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineChannelCache::GetChannelModels

Source/Editor/Sequencer/Private/ToolableTimeline/Caches/ToolableTimelineChannelCache.cpp, строка 195 · function

```
const TSet<TWeakViewModelPtr<FChannelModel>> & UE::Sequencer::ToolableTimeline::FToolableTimelineChannelCache::GetChannelModels() const
```

Границы Ctags · строки 195–198

```
197 Возвращает WeakChannelModels
```

<a id="sym-1094548"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineChannelCache::ApplyExtendedFilters

Source/Editor/Sequencer/Private/ToolableTimeline/Caches/ToolableTimelineChannelCache.cpp, строка 200 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineChannelCache::ApplyExtendedFilters(const FToolableTimeline & InTimeline)
```

AST · строки 200–227

```
202 Объявляет — const TSharedPtr<FSequencer> Sequencer = InTimeline.GetSequencer();
203 Если (!Sequencer.IsValid())
205   Завершает вызов без значения
208 Если (InTimeline.GetChannelFilters().IsEmpty())
210   Завершает вызов без значения
213 Цикл — for (auto It = WeakChannelModels.CreateIterator(); It; ++It)
215   Объявляет — const TViewModelPtr<FChannelModel> ChannelModel = It->Pin();
216   Если (!ChannelModel.IsValid())
218     Вызывает It.RemoveCurrent()
219     Переходит к следующей итерации — continue;
222   Если (!InTimeline.PassesChannelFilters(*ChannelModel))
224     Вызывает It.RemoveCurrent()
```

<a id="sym-1094549"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineChannelCache::GatherChannelsFromAdditionalSelectedViewModels

Source/Editor/Sequencer/Private/ToolableTimeline/Caches/ToolableTimelineChannelCache.cpp, строка 229 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineChannelCache::GatherChannelsFromAdditionalSelectedViewModels(const ISequencer & InSequencer,TSet<TWeakViewModelPtr<FChannelModel>> & OutWeakChannelModels)
```

AST · строки 229–251

```
232 Объявляет — TSet<TViewModelPtr<FChannelModel>> VisitedChannelModels;
233 Перебор — for (const TWeakViewModelPtr<FChannelModel>& WeakChannelModel : OutWeakChannelModels)
235   Объявляет — const TViewModelPtr<FChannelModel> ChannelModel = WeakChannelModel.Pin();
236   Если (ChannelModel.IsValid())
238     Вызывает VisitedChannelModels.Add(ChannelModel)
242 Перебор — for (const TPair<FDelegateHandle, FOnEnumerateAdditionalSimpleViewSelectedModels::FDelegate>& AdditionalModels : SimpleView::FSequencerSimpleViewExtender::GetRegisteredAdditionalSelectedModels())
245   Вызывает AdditionalModels.Value.ExecuteIfBound(InSequencer, [&VisitedChannelModels, &OutWeakChannelModels](const FViewModelPtr& InViewModel) { GatherChannelsFromViewModel(InViewModel, VisitedChannelModels, OutWeakChannelModels); return true; })
```

<a id="sym-1094550"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineChannelCache::GatherChannelsFromAdditionalSelectedViewModels::__anonbc8e85340102

Source/Editor/Sequencer/Private/ToolableTimeline/Caches/ToolableTimelineChannelCache.cpp, строка 246 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimelineChannelCache::GatherChannelsFromAdditionalSelectedViewModels::__anonbc8e85340102(const FViewModelPtr& InViewModel)
```

Лямбда AST · строки 246–249

```
245 Захват лямбды — [&VisitedChannelModels, &OutWeakChannelModels]
247 Вызывает GatherChannelsFromViewModel(InViewModel, VisitedChannelModels, OutWeakChannelModels)
248 Возвращает true
```

<a id="sym-1094551"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineChannelCache::FToolableTimelineChannelCache

Source/Editor/Sequencer/Private/ToolableTimeline/Caches/ToolableTimelineChannelCache.h, строка 34 · prototype

```
UE::Sequencer::ToolableTimeline::FToolableTimelineChannelCache::FToolableTimelineChannelCache(const FToolableTimeline & InTimeline)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094546)

<a id="sym-1094552"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineChannelCache::GetChannelModels

Source/Editor/Sequencer/Private/ToolableTimeline/Caches/ToolableTimelineChannelCache.h, строка 36 · prototype

```
const TSet<TWeakViewModelPtr<FChannelModel>> & UE::Sequencer::ToolableTimeline::FToolableTimelineChannelCache::GetChannelModels() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094547)

<a id="sym-1094553"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineChannelCache::ApplyExtendedFilters

Source/Editor/Sequencer/Private/ToolableTimeline/Caches/ToolableTimelineChannelCache.h, строка 39 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineChannelCache::ApplyExtendedFilters(const FToolableTimeline & InTimeline)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094548)

<a id="sym-1094554"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineChannelCache::GatherChannelsFromAdditionalSelectedViewModels

Source/Editor/Sequencer/Private/ToolableTimeline/Caches/ToolableTimelineChannelCache.h, строка 41 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineChannelCache::GatherChannelsFromAdditionalSelectedViewModels(const ISequencer & InSequencer,TSet<TWeakViewModelPtr<FChannelModel>> & OutWeakChannelModels)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094549)

<a id="sym-1094555"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeyViewCacheState::FToolableTimelineKeyViewCacheState

Source/Editor/Sequencer/Private/ToolableTimeline/Caches/ToolableTimelineKeyViewCacheState.cpp, строка 13 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimelineKeyViewCacheState::FToolableTimelineKeyViewCacheState()
```

AST · строки 13–19

```
14 Инициализирует — : ValidPlayRangeMin(TNumericLimits<int32>::Lowest()) , ValidPlayRangeMax(TNumericLimits<int32>::Max()) , VisibleRange(0, 1) , KeySizePx(12., 12.)
18 Пустое тело функции.
```

<a id="sym-1094556"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeyViewCacheState::FToolableTimelineKeyViewCacheState

Source/Editor/Sequencer/Private/ToolableTimeline/Caches/ToolableTimelineKeyViewCacheState.cpp, строка 21 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimelineKeyViewCacheState::FToolableTimelineKeyViewCacheState(const TRange<FFrameTime> & InVisibleRange,FSequencer & InSequencer)
```

AST · строки 21–36

```
26 Объявляет — const TRange<FFrameNumber> ValidKeyRange = InSequencer.GetSubSequenceRange().Get(InSequencer.GetFocusedMovieSceneSequence()->GetMovieScene()->GetPlaybackRange());
28 Записывает в ValidPlayRangeMin значение MovieScene::DiscreteInclusiveLower(ValidKeyRange)
29 Записывает в ValidPlayRangeMax значение MovieScene::DiscreteExclusiveUpper(ValidKeyRange)
30 Записывает в VisibleRange значение InVisibleRange
31 Записывает в KeySizePx значение FVector2D(12, 12)
32 Записывает в SelectionSerial значение InSequencer.GetViewModel()->GetSelection()->GetSerialNumber()
33 Записывает в SelectionPreviewHash значение InSequencer.GetSelectionPreview().GetSelectionHash()
34 Записывает в bShowKeyBars значение InSequencer.GetSequencerSettings()->GetShowKeyBars()
35 Записывает в bIsChannelHovered значение false
```

<a id="sym-1094557"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeyViewCacheState::CompareTo

Source/Editor/Sequencer/Private/ToolableTimeline/Caches/ToolableTimelineKeyViewCacheState.cpp, строка 38 · function

```
EViewDependentCacheFlags UE::Sequencer::ToolableTimeline::FToolableTimelineKeyViewCacheState::CompareTo(const FToolableTimelineKeyViewCacheState & InOther) const
```

AST · строки 38–83

```
40 Объявляет — EViewDependentCacheFlags Flags = EViewDependentCacheFlags::None;
42 Если (InOther.NonLinearTransform.Pin() != NonLinearTransform.Pin())
44   Обновляет Flags операцией |= с EViewDependentCacheFlags::ViewChanged
47 Если (ValidPlayRangeMin != InOther.ValidPlayRangeMin || ValidPlayRangeMax != InOther.ValidPlayRangeMax)
50   Обновляет Flags операцией |= с EViewDependentCacheFlags::KeyStateChanged
53 Если (SelectionSerial != InOther.SelectionSerial || SelectionPreviewHash != InOther.SelectionPreviewHash)
56   Обновляет Flags операцией |= с EViewDependentCacheFlags::KeyStateChanged
59 Если (VisibleRange != InOther.VisibleRange)
61   Обновляет Flags операцией |= с EViewDependentCacheFlags::ViewChanged
63   Объявляет — const double RangeSize = VisibleRange.Size<FFrameTime>().AsDecimal();
64   Объявляет — const double OtherRangeSize = InOther.VisibleRange.Size<FFrameTime>().AsDecimal();
66   Если (!FMath::IsNearlyEqual(RangeSize, OtherRangeSize, RangeSize * 0.001))
68     Обновляет Flags операцией |= с EViewDependentCacheFlags::ViewZoomed
72 Если (bShowKeyBars != InOther.bShowKeyBars)
74   Обновляет Flags операцией |= с EViewDependentCacheFlags::DataChanged
77 Если (KeySizePx != InOther.KeySizePx)
79   Обновляет Flags операцией |= с EViewDependentCacheFlags::ViewChanged | EViewDependentCacheFlags::ViewZoomed
82 Возвращает Flags
```

<a id="sym-1094558"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeyViewCacheState::FToolableTimelineKeyViewCacheState

Source/Editor/Sequencer/Private/ToolableTimeline/Caches/ToolableTimelineKeyViewCacheState.h, строка 27 · prototype

```
UE::Sequencer::ToolableTimeline::FToolableTimelineKeyViewCacheState::FToolableTimelineKeyViewCacheState()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094555)

Комментарий исходника

```
Default constructor for SWidget construction - not to be used under other circumstances
```

<a id="sym-1094559"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeyViewCacheState::FToolableTimelineKeyViewCacheState

Source/Editor/Sequencer/Private/ToolableTimeline/Caches/ToolableTimelineKeyViewCacheState.h, строка 30 · prototype

```
UE::Sequencer::ToolableTimeline::FToolableTimelineKeyViewCacheState::FToolableTimelineKeyViewCacheState(const TRange<FFrameTime> & InVisibleRange,FSequencer & InSequencer)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094556)

Комментарий исходника

```
Real constructor for use when rendering
```

<a id="sym-1094560"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeyViewCacheState::CompareTo

Source/Editor/Sequencer/Private/ToolableTimeline/Caches/ToolableTimelineKeyViewCacheState.h, строка 34 · prototype

```
EViewDependentCacheFlags UE::Sequencer::ToolableTimeline::FToolableTimelineKeyViewCacheState::CompareTo(const FToolableTimelineKeyViewCacheState & InOther) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094557)

Комментарий исходника

```
Compare this cache to another, returning what (if anything) has changed
```

<a id="sym-1094561"></a>

## UE::Sequencer::ToolableTimeline::FKeyDragOperation::FKeyDragOperation

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/KeyDragOperation.h, строка 18 · function

```
UE::Sequencer::ToolableTimeline::FKeyDragOperation::FKeyDragOperation(const FMouseInputData & InMouseInput,const TRange<FFrameNumber> & InFrameRange,const TRange<double> & InViewRange)
```

AST · строки 18–22

```
20 Инициализирует — : FToolableTimelineDragOperation(InMouseInput, InViewRange) , ChannelCache(InMouseInput.Timeline, InFrameRange)
22 Пустое тело функции.
```

<a id="sym-1094562"></a>

## UE::Sequencer::ToolableTimeline::FKeyDragOperation::FKeyDragOperation

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/KeyDragOperation.h, строка 23 · function

```
UE::Sequencer::ToolableTimeline::FKeyDragOperation::FKeyDragOperation(const FMouseInputData & InMouseInput,const TSet<FSequencerSelectedKey> & InKeys,const TRange<double> & InViewRange)
```

AST · строки 23–27

```
25 Инициализирует — : FToolableTimelineDragOperation(InMouseInput, InViewRange) , ChannelCache(InKeys)
27 Пустое тело функции.
```

<a id="sym-1094563"></a>

## UE::Sequencer::ToolableTimeline::FKeyDragOperation::GetChannelCache

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/KeyDragOperation.h, строка 29 · function

```
FMultiChannelKeyCache<TKeyCacheType> & UE::Sequencer::ToolableTimeline::FKeyDragOperation::GetChannelCache()
```

Границы Ctags · строки 29–32

```
31 Возвращает ChannelCache
```

<a id="sym-1094564"></a>

## UE::Sequencer::ToolableTimeline::FKeyDragOperation::GetChannelCacheConst

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/KeyDragOperation.h, строка 33 · function

```
const FMultiChannelKeyCache<TKeyCacheType> & UE::Sequencer::ToolableTimeline::FKeyDragOperation::GetChannelCacheConst() const
```

Границы Ctags · строки 33–36

```
35 Возвращает ChannelCache
```

<a id="sym-1094565"></a>

## UE::Sequencer::ToolableTimeline::FKeyDragOperation::HasCachedKeys

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/KeyDragOperation.h, строка 38 · function

```
bool UE::Sequencer::ToolableTimeline::FKeyDragOperation::HasCachedKeys() const
```

AST · строки 38–48

```
40 Перебор — for (const FChannelKeyRangeCache<TKeyCacheType>& Cache : ChannelCache.ChannelCache)
42   Если (!Cache.KeyCache.IsEmpty())
44     Возвращает true
47 Возвращает false
```

<a id="sym-1094566"></a>

## UE::Sequencer::ToolableTimeline::FKeyDragOperation::RestoreInitialKeyTimes

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/KeyDragOperation.h, строка 50 · function

```
void UE::Sequencer::ToolableTimeline::FKeyDragOperation::RestoreInitialKeyTimes()
```

Передаёт управление ChannelCache.RestoreInitialFrameTimes без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает ChannelCache.RestoreInitialFrameTimes()
```

<a id="sym-1094567"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::FToolableTimelineDragOperation

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.cpp, строка 9 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::FToolableTimelineDragOperation(const FMouseInputData & InMouseInput,const TRange<double> & InViewRange,const EAccumulationMode InAccumulationMode)
```

AST · строки 9–40

```
11 Инициализирует — : AccumulationMode(InAccumulationMode) , DelayedDrag(FDelayedDrag( InMouseInput.LocalPosition, InMouseInput.PointerEvent.GetEffectingButton())) , InitialViewRange(InViewRange) , InitialLocalWidth(FMath::Max(1.0, static_cast<double>(InMouseInput.Geometry.GetLocalSize().X))) , InitialLocalPointerPosition(InMouseInput.LocalPosition) , InitialScreenSpacePosition(InMouseInput.PointerEvent.GetScreenSpacePosition()) , LastLocalPointerPosition(InitialLocalPointerPosition) , LastScreenSpacePosition(InitialScreenSpacePosition) , AccumulatedLocalDelta(FVector2d::ZeroVector) , AccumulatedScreenDelta(FVector2d::ZeroVector)
24 Объявляет — const TSharedRef<FToolableTimeSliderController> TimeSliderController = InMouseInput.Timeline->GetTimeSliderController();
25 Объявляет — const FFrameRate TickResolution = TimeSliderController->GetTickResolution();
26 Объявляет — const FFrameRate DisplayRate = TimeSliderController->GetDisplayRate();
28 Записывает в InitialTickTime значение TimeSliderController->ComputeMouseFrameTime(InMouseInput, /*bInCheckSnapping=*/false)
30 Объявляет — const FFrameNumber InitialDisplayFrame = FFrameRate::TransformTime(InitialTickTime, TickResolution, DisplayRate).FloorToFrame();
33 Объявляет — const FFrameTime StartTick = FFrameRate::TransformTime(FFrameTime(InitialDisplayFrame), DisplayRate, TickResolution);
34 Объявляет — const FFrameTime EndExclusiveTick = FFrameRate::TransformTime(FFrameTime(InitialDisplayFrame + 1), DisplayRate, TickResolution);
36 Записывает в InitialDisplayFrameTickRange значение TRange<FFrameTime>( TRangeBound<FFrameTime>::Inclusive(StartTick), TRangeBound<FFrameTime>::Exclusive(EndExclusiveTick) )
```

<a id="sym-1094568"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetAccumulationMode

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.cpp, строка 42 · function

```
FToolableTimelineDragOperation::EAccumulationMode UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetAccumulationMode() const
```

AST · строки 42–45

```
44 Возвращает AccumulationMode
```

<a id="sym-1094569"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::SetAccumulationMode

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.cpp, строка 47 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::SetAccumulationMode(const FMouseInputData & InMouseInput,const EAccumulationMode InAccumulationMode)
```

AST · строки 47–62

```
49 Если (AccumulationMode == InAccumulationMode)
51   Завершает вызов без значения
54 Записывает в AccumulationMode значение InAccumulationMode
57 Записывает в LastScreenSpacePosition значение InMouseInput.PointerEvent.GetScreenSpacePosition()
58 Записывает в LastLocalPointerPosition значение InMouseInput.Geometry.AbsoluteToLocal(LastScreenSpacePosition)
60 Записывает в AccumulatedScreenDelta значение LastScreenSpacePosition - InitialScreenSpacePosition
61 Записывает в AccumulatedLocalDelta значение LastLocalPointerPosition - InitialLocalPointerPosition
```

<a id="sym-1094570"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::AttemptDragStart

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.cpp, строка 64 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::AttemptDragStart(const FMouseInputData & InMouseInput)
```

AST · строки 64–67

```
66 Возвращает DelayedDrag.IsSet() && DelayedDrag->AttemptDragStart(InMouseInput.PointerEvent)
```

<a id="sym-1094571"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::ForceDragStart

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.cpp, строка 69 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::ForceDragStart()
```

AST · строки 69–75

```
71 Если (DelayedDrag.IsSet())
73   Вызывает DelayedDrag->ForceDragStart()
```

<a id="sym-1094572"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::UpdateDrag

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.cpp, строка 77 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::UpdateDrag(const FMouseInputData & InMouseInput)
```

Передаёт управление AccumulateDrag с аргументами InMouseInput. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает AccumulateDrag(InMouseInput)
```

<a id="sym-1094573"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::ResetDrag

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.cpp, строка 82 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::ResetDrag()
```

AST · строки 82–86

```
84 Вызывает DelayedDrag.Reset()
85 Вызывает ResetAccumulatedDelta()
```

<a id="sym-1094574"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::HasDragOp

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.cpp, строка 88 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::HasDragOp() const
```

Возвращает результат DelayedDrag.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает DelayedDrag.IsSet()
```

<a id="sym-1094575"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::IsDragging

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.cpp, строка 93 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::IsDragging() const
```

AST · строки 93–96

```
95 Возвращает DelayedDrag.IsSet() && DelayedDrag->IsDragging()
```

<a id="sym-1094576"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::ResetAccumulatedDelta

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.cpp, строка 98 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::ResetAccumulatedDelta()
```

AST · строки 98–104

```
100 Записывает в LastLocalPointerPosition значение InitialLocalPointerPosition
101 Записывает в LastScreenSpacePosition значение InitialScreenSpacePosition
102 Записывает в AccumulatedLocalDelta значение FVector2d::ZeroVector
103 Записывает в AccumulatedScreenDelta значение FVector2d::ZeroVector
```

<a id="sym-1094577"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::AccumulateDrag

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.cpp, строка 106 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::AccumulateDrag(const FMouseInputData & InMouseInput)
```

AST · строки 106–157

```
108 Объявляет — const FVector2D PreviousAccumulatedLocalDelta = AccumulatedLocalDelta;
109 Объявляет — const FVector2D PreviousAccumulatedScreenDelta = AccumulatedScreenDelta;
110 Объявляет — const EAccumulationMode PreviousAccumulationMode = AccumulationMode;
111 Объявляет — const FVector2D ReportedScreenSpacePosition = InMouseInput.PointerEvent.GetScreenSpacePosition();
112 Объявляет — const FVector2D CursorDelta = InMouseInput.PointerEvent.GetCursorDelta();
117 Объявляет — FVector2D CurrentScreenSpacePosition = ReportedScreenSpacePosition;
118 Объявляет — bool bUsedCursorDeltaFallback = false;
119 Если (!CursorDelta.IsNearlyZero() && (ReportedScreenSpacePosition - LastScreenSpacePosition).IsNearlyZero())
122   Записывает в CurrentScreenSpacePosition значение LastScreenSpacePosition + CursorDelta
123   Записывает в bUsedCursorDeltaFallback значение true
126 Объявляет — const FVector2D CurrentLocalFromScreen = InMouseInput.Geometry.AbsoluteToLocal(CurrentScreenSpacePosition);
127 Объявляет — const double LocalWidth = InMouseInput.Geometry.GetLocalSize().X;
128 Объявляет — const bool bInsideHorizontalBounds = CurrentLocalFromScreen.X >= 0.0 && CurrentLocalFromScreen.X <= LocalWidth;
129 Объявляет — const EAccumulationMode NewAccumulationMode = bInsideHorizontalBounds ? EAccumulationMode::Absolute : EAccumulationMode::Delta;
131 Если (AccumulationMode != NewAccumulationMode)
133   Записывает в AccumulationMode значение NewAccumulationMode
136 Если (AccumulationMode == EAccumulationMode::Delta)
138   Объявляет — const FVector2D PreviousScreenSpacePosition = LastScreenSpacePosition;
139   Обновляет AccumulatedScreenDelta операцией += с (CurrentScreenSpacePosition - PreviousScreenSpacePosition)
140   Записывает в LastScreenSpacePosition значение CurrentScreenSpacePosition
142   Объявляет — const FVector2D PreviousLocalFromScreen = InMouseInput.Geometry.AbsoluteToLocal(PreviousScreenSpacePosition);
143   Обновляет AccumulatedLocalDelta операцией += с (CurrentLocalFromScreen - PreviousLocalFromScreen)
144   Записывает в LastLocalPointerPosition значение InitialLocalPointerPosition + AccumulatedLocalDelta
146 Иначе
146   Если (AccumulationMode == EAccumulationMode::Absolute)
148     Записывает в LastScreenSpacePosition значение CurrentScreenSpacePosition
149     Записывает в LastLocalPointerPosition значение CurrentLocalFromScreen
151     Записывает в AccumulatedScreenDelta значение LastScreenSpacePosition - InitialScreenSpacePosition
152     Записывает в AccumulatedLocalDelta значение LastLocalPointerPosition - InitialLocalPointerPosition
155 Объявляет — const FVector2D AccumulatedLocalAdvance = AccumulatedLocalDelta - PreviousAccumulatedLocalDelta;
156 Объявляет — const FVector2D AccumulatedScreenAdvance = AccumulatedScreenDelta - PreviousAccumulatedScreenDelta;
```

<a id="sym-1094578"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetInitialTickTime

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.cpp, строка 159 · function

```
const FFrameTime & UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetInitialTickTime() const
```

Границы Ctags · строки 159–162

```
161 Возвращает InitialTickTime
```

<a id="sym-1094579"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetAccumulatedDelta

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.cpp, строка 164 · function

```
FFrameTime UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetAccumulatedDelta(const FMouseInputData & InMouseInput,const bool bInSnapEnabled) const
```

AST · строки 164–168

```
166 Объявляет — const FFrameTime AccumulatedTickTime = GetAccumulatedTickTime(InMouseInput, bInSnapEnabled);
167 Возвращает AccumulatedTickTime - InitialTickTime
```

<a id="sym-1094580"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetAccumulatedTickTime

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.cpp, строка 170 · function

```
FFrameTime UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetAccumulatedTickTime(const FMouseInputData & InMouseInput,const bool bInSnapEnabled) const
```

AST · строки 170–176

```
172 Объявляет — const TSharedRef<FToolableTimeSliderController> TimeSliderController = InMouseInput.Timeline->GetTimeSliderController();
173 Возвращает ComputeDraggedTickTime(TimeSliderController->GetTickResolution() , TimeSliderController->GetDisplayRate() , bInSnapEnabled)
```

<a id="sym-1094581"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetInitialDisplayFrame

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.cpp, строка 178 · function

```
FFrameNumber UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetInitialDisplayFrame(const FFrameRate & InTickResolution,const FFrameRate & InDisplayRate) const
```

AST · строки 178–181

```
180 Возвращает FFrameRate::TransformTime(InitialTickTime, InTickResolution, InDisplayRate).FloorToFrame()
```

<a id="sym-1094582"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetInitialDisplayFrameTickRange

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.cpp, строка 183 · function

```
const TRange<FFrameTime> & UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetInitialDisplayFrameTickRange() const
```

Границы Ctags · строки 183–186

```
185 Возвращает InitialDisplayFrameTickRange
```

<a id="sym-1094583"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetInitialLocalPointerPosition

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.cpp, строка 188 · function

```
const FVector2d & UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetInitialLocalPointerPosition() const
```

Границы Ctags · строки 188–191

```
190 Возвращает InitialLocalPointerPosition
```

<a id="sym-1094584"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetInitialScreenSpacePosition

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.cpp, строка 193 · function

```
const FVector2d & UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetInitialScreenSpacePosition() const
```

Границы Ctags · строки 193–196

```
195 Возвращает InitialScreenSpacePosition
```

<a id="sym-1094585"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetLastLocalPointerPosition

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.cpp, строка 198 · function

```
const FVector2d & UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetLastLocalPointerPosition() const
```

Границы Ctags · строки 198–201

```
200 Возвращает LastLocalPointerPosition
```

<a id="sym-1094586"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetLastScreenSpacePosition

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.cpp, строка 203 · function

```
const FVector2d & UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetLastScreenSpacePosition() const
```

Границы Ctags · строки 203–206

```
205 Возвращает LastScreenSpacePosition
```

<a id="sym-1094587"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetAccumulatedLocalDelta

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.cpp, строка 208 · function

```
const FVector2d & UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetAccumulatedLocalDelta() const
```

Границы Ctags · строки 208–211

```
210 Возвращает AccumulatedLocalDelta
```

<a id="sym-1094588"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetAccumulatedScreenDelta

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.cpp, строка 213 · function

```
const FVector2d & UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetAccumulatedScreenDelta() const
```

Границы Ctags · строки 213–216

```
215 Возвращает AccumulatedScreenDelta
```

<a id="sym-1094589"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetVirtualLocalPosition

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.cpp, строка 218 · function

```
FVector2d UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetVirtualLocalPosition() const
```

AST · строки 218–221

```
220 Возвращает InitialLocalPointerPosition + AccumulatedLocalDelta
```

<a id="sym-1094590"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetInitialLocalWidth

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.cpp, строка 223 · function

```
double UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetInitialLocalWidth() const
```

AST · строки 223–226

```
225 Возвращает InitialLocalWidth
```

<a id="sym-1094591"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetInitialViewRange

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.cpp, строка 228 · function

```
const TRange<double> & UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetInitialViewRange() const
```

Границы Ctags · строки 228–231

```
230 Возвращает InitialViewRange
```

<a id="sym-1094592"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetInitialViewSizeSeconds

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.cpp, строка 233 · function

```
double UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetInitialViewSizeSeconds() const
```

AST · строки 233–236

```
235 Возвращает InitialViewRange.GetUpperBoundValue() - InitialViewRange.GetLowerBoundValue()
```

<a id="sym-1094593"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetInitialSecondsPerLocalPixel

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.cpp, строка 238 · function

```
double UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetInitialSecondsPerLocalPixel() const
```

AST · строки 238–241

```
240 Возвращает GetInitialViewSizeSeconds() / InitialLocalWidth
```

<a id="sym-1094594"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::ComputeDraggedTickTime

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.cpp, строка 243 · function

```
FFrameTime UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::ComputeDraggedTickTime(const FFrameRate & InTickResolution,const FFrameRate & InDisplayRate,const bool bInSnapToDisplayFrame) const
```

AST · строки 243–259

```
246 Объявляет — const double SecondsPerLocalPixel = GetInitialSecondsPerLocalPixel();
247 Объявляет — const double DeltaSeconds = AccumulatedLocalDelta.X * SecondsPerLocalPixel;
249 Объявляет — FFrameTime TickTime = InitialTickTime + InTickResolution.AsFrameTime(DeltaSeconds);
251 Если (bInSnapToDisplayFrame)
253   Объявляет — const FFrameTime DisplayTime = FFrameRate::TransformTime(TickTime, InTickResolution, InDisplayRate);
254   Объявляет — const FFrameNumber SnappedDisplayFrame = DisplayTime.RoundToFrame();
255   Записывает в TickTime значение FFrameRate::TransformTime(FFrameTime(SnappedDisplayFrame), InDisplayRate, InTickResolution)
258 Возвращает TickTime
```

<a id="sym-1094595"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::ComputePanSecondsFromVirtualPointerOverflow

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.cpp, строка 261 · function

```
double UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::ComputePanSecondsFromVirtualPointerOverflow() const
```

AST · строки 261–277

```
263 Объявляет — const double VirtualLocalX = GetVirtualLocalPosition().X;
265 Объявляет — double OverflowPx = 0.0;
267 Если (VirtualLocalX < 0.0)
269   Записывает в OverflowPx значение VirtualLocalX
271 Иначе
271   Если (VirtualLocalX > InitialLocalWidth)
273     Записывает в OverflowPx значение VirtualLocalX - InitialLocalWidth
276 Возвращает OverflowPx * GetInitialSecondsPerLocalPixel()
```

<a id="sym-1094596"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetScrubScreenSpacePosition

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.cpp, строка 279 · function

```
FVector2d UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetScrubScreenSpacePosition(const FGeometry & InGeometry) const
```

AST · строки 279–300

```
281 Объявляет — const FVector2d CurrentAbsoluteScreen = LastScreenSpacePosition;
283 Объявляет — const FVector2d CurrentAbsoluteLocal = InGeometry.AbsoluteToLocal(CurrentAbsoluteScreen);
284 Объявляет — const double LocalWidth = InGeometry.GetLocalSize().X;
286 Объявляет — const bool bInsideHorizontalBounds = CurrentAbsoluteLocal.X >= 0.0 && CurrentAbsoluteLocal.X <= LocalWidth;
288 Объявляет — FVector2d Result = CurrentAbsoluteScreen;
290 Если (!bInsideHorizontalBounds)
293   Записывает в Result.X значение InitialScreenSpacePosition.X + AccumulatedScreenDelta.X
297 Записывает в Result.Y значение CurrentAbsoluteScreen.Y
299 Возвращает Result
```

<a id="sym-1094597"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::IsMouseInsideWidget

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.cpp, строка 302 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::IsMouseInsideWidget(const FMouseInputData & InMouseInput) const
```

AST · строки 302–308

```
304 Объявляет — const FVector2D LocalMouse = InMouseInput.Geometry.AbsoluteToLocal(InMouseInput.PointerEvent.GetScreenSpacePosition());
305 Объявляет — const FVector2D LocalSize = InMouseInput.Geometry.GetLocalSize();
306 Возвращает LocalMouse.X >= 0.0 && LocalMouse.X <= LocalSize.X && LocalMouse.Y >= 0.0 && LocalMouse.Y <= LocalSize.Y
```

<a id="sym-1094598"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::IsMouseInsideHorizontalBounds

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.cpp, строка 310 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::IsMouseInsideHorizontalBounds(const FMouseInputData & InMouseInput) const
```

AST · строки 310–315

```
312 Объявляет — const FVector2D LocalMouse = InMouseInput.Geometry.AbsoluteToLocal(InMouseInput.PointerEvent.GetScreenSpacePosition());
313 Объявляет — const double LocalWidth = InMouseInput.Geometry.GetLocalSize().X;
314 Возвращает LocalMouse.X >= 0.0 && LocalMouse.X <= LocalWidth
```

<a id="sym-1094599"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::DragPixelsToInputSeconds

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.cpp, строка 317 · function

```
double UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::DragPixelsToInputSeconds(const FMouseInputData & InMouseInput) const
```

AST · строки 317–327

```
319 Объявляет — const double PixelsPerInput = InMouseInput.CalculatePixelsPerFrame();
320 Если (PixelsPerInput <= SMALL_NUMBER)
322   Возвращает 0.0
325 Объявляет — const double AccumulatedLocalDeltaX = GetAccumulatedLocalDelta().X;
326 Возвращает AccumulatedLocalDeltaX / PixelsPerInput
```

<a id="sym-1094600"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::DragPixelsToTickFrameTime

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.cpp, строка 329 · function

```
FFrameTime UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::DragPixelsToTickFrameTime(const FMouseInputData & InMouseInput) const
```

AST · строки 329–345

```
331 Объявляет — const double PixelsPerDisplayFrame = InMouseInput.CalculatePixelsPerFrame();
332 Если (PixelsPerDisplayFrame <= SMALL_NUMBER)
334   Возвращает FFrameTime()
337 Объявляет — const double AccumulatedLocalDeltaX = GetAccumulatedLocalDelta().X;
338 Объявляет — const double DeltaDisplayFrames = AccumulatedLocalDeltaX / PixelsPerDisplayFrame;
340 Объявляет — const TSharedRef<FToolableTimeSliderController> TimeSliderController = InMouseInput.Timeline->GetTimeSliderController();
341 Объявляет — const FFrameRate TickResolution = TimeSliderController->GetTickResolution();
342 Объявляет — const FFrameRate DisplayRate = TimeSliderController->GetDisplayRate();
344 Возвращает FFrameRate::TransformTime(FFrameTime::FromDecimal(DeltaDisplayFrames), DisplayRate, TickResolution)
```

<a id="sym-1094601"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::SnapTime

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.cpp, строка 347 · function

```
FFrameTime UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::SnapTime(const FFrameTime & InTime,const FFrameRate & InTickResolution,const FFrameRate & InDisplayRate,const bool bInSnapEnabled)
```

AST · строки 347–359

```
350 Если (!bInSnapEnabled)
352   Возвращает InTime
355 Объявляет — const FFrameTime DisplayTime = FFrameRate::TransformTime(InTime, InTickResolution, InDisplayRate);
357 Возвращает FFrameRate::TransformTime( FFrameTime(DisplayTime.RoundToFrame()), InDisplayRate, InTickResolution)
```

<a id="sym-1094602"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::SnapTime

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.h, строка 24 · prototype

```
FFrameTime UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::SnapTime(const FFrameTime & InTime,const FFrameRate & InTickResolution,const FFrameRate & InDisplayRate,const bool bInSnapEnabled)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094601)

<a id="sym-1094603"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::FToolableTimelineDragOperation

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.h, строка 33 · prototype

```
UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::FToolableTimelineDragOperation(const FMouseInputData & InMouseInput,const TRange<double> & InViewRange,const EAccumulationMode InAccumulationMode=EAccumulationMode::Absolute)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094567)

<a id="sym-1094604"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::FToolableTimelineDragOperation

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.h, строка 36 · prototype

```
UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::FToolableTimelineDragOperation(const FToolableTimelineDragOperation &)
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1094605"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::FToolableTimelineDragOperation

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.h, строка 37 · prototype

```
UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::FToolableTimelineDragOperation(FToolableTimelineDragOperation &&)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1094606"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::~FToolableTimelineDragOperation

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.h, строка 38 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::~FToolableTimelineDragOperation()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1094607"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::operator =

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.h, строка 40 · prototype

```
FToolableTimelineDragOperation & UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::operator =(const FToolableTimelineDragOperation &)
```

Явное объявление · строки 40–40

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1094608"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::operator =

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.h, строка 41 · prototype

```
FToolableTimelineDragOperation & UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::operator =(FToolableTimelineDragOperation &&)
```

Явное объявление · строки 41–41

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1094609"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::UpdateDrag

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.h, строка 43 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::UpdateDrag(const FMouseInputData & InMouseInput)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094572)

<a id="sym-1094610"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::ResetDrag

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.h, строка 44 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::ResetDrag()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094573)

<a id="sym-1094611"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetAccumulationMode

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.h, строка 52 · prototype

```
EAccumulationMode UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetAccumulationMode() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094568)

Комментарий исходника

```
Retrieves the accumulation mode used in the drag operation.
The accumulation mode determines how deltas from drag operations are accumulated
and processed during the interaction with the timeline.
@return The current accumulation mode for the drag operation.
```

<a id="sym-1094612"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::SetAccumulationMode

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.h, строка 53 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::SetAccumulationMode(const FMouseInputData & InMouseInput,const EAccumulationMode InAccumulationMode)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094569)

<a id="sym-1094613"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::AttemptDragStart

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.h, строка 55 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::AttemptDragStart(const FMouseInputData & InMouseInput)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094570)

<a id="sym-1094614"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::ForceDragStart

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.h, строка 56 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::ForceDragStart()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094571)

<a id="sym-1094615"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::HasDragOp

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.h, строка 58 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::HasDragOp() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094574)

<a id="sym-1094616"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::IsDragging

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.h, строка 60 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::IsDragging() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094575)

<a id="sym-1094617"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::ResetAccumulatedDelta

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.h, строка 62 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::ResetAccumulatedDelta()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094576)

<a id="sym-1094618"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::AccumulateDrag

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.h, строка 63 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::AccumulateDrag(const FMouseInputData & InMouseInput)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094577)

<a id="sym-1094619"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetInitialTickTime

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.h, строка 65 · prototype

```
const FFrameTime & UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetInitialTickTime() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094578)

<a id="sym-1094620"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetAccumulatedDelta

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.h, строка 67 · prototype

```
FFrameTime UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetAccumulatedDelta(const FMouseInputData & InMouseInput,const bool bInSnapEnabled) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094579)

<a id="sym-1094621"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetAccumulatedTickTime

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.h, строка 68 · prototype

```
FFrameTime UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetAccumulatedTickTime(const FMouseInputData & InMouseInput,const bool bInSnapEnabled) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094580)

<a id="sym-1094622"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetInitialDisplayFrame

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.h, строка 70 · prototype

```
FFrameNumber UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetInitialDisplayFrame(const FFrameRate & InTickResolution,const FFrameRate & InDisplayRate) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094581)

<a id="sym-1094623"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetInitialDisplayFrameTickRange

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.h, строка 71 · prototype

```
const TRange<FFrameTime> & UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetInitialDisplayFrameTickRange() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094582)

<a id="sym-1094624"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetInitialLocalPointerPosition

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.h, строка 73 · prototype

```
const FVector2d & UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetInitialLocalPointerPosition() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094583)

<a id="sym-1094625"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetInitialScreenSpacePosition

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.h, строка 74 · prototype

```
const FVector2d & UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetInitialScreenSpacePosition() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094584)

<a id="sym-1094626"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetLastLocalPointerPosition

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.h, строка 76 · prototype

```
const FVector2d & UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetLastLocalPointerPosition() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094585)

<a id="sym-1094627"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetLastScreenSpacePosition

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.h, строка 77 · prototype

```
const FVector2d & UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetLastScreenSpacePosition() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094586)

<a id="sym-1094628"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetAccumulatedLocalDelta

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.h, строка 79 · prototype

```
const FVector2d & UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetAccumulatedLocalDelta() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094587)

<a id="sym-1094629"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetAccumulatedScreenDelta

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.h, строка 80 · prototype

```
const FVector2d & UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetAccumulatedScreenDelta() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094588)

<a id="sym-1094630"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetVirtualLocalPosition

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.h, строка 82 · prototype

```
FVector2d UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetVirtualLocalPosition() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094589)

<a id="sym-1094631"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetInitialLocalWidth

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.h, строка 84 · prototype

```
double UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetInitialLocalWidth() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094590)

<a id="sym-1094632"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetInitialViewRange

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.h, строка 85 · prototype

```
const TRange<double> & UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetInitialViewRange() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094591)

<a id="sym-1094633"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetInitialViewSizeSeconds

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.h, строка 86 · prototype

```
double UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetInitialViewSizeSeconds() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094592)

<a id="sym-1094634"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetInitialSecondsPerLocalPixel

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.h, строка 87 · prototype

```
double UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetInitialSecondsPerLocalPixel() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094593)

<a id="sym-1094635"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::ComputeDraggedTickTime

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.h, строка 97 · prototype

```
FFrameTime UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::ComputeDraggedTickTime(const FFrameRate & InTickResolution,const FFrameRate & InDisplayRate,bool bInSnapToDisplayFrame) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094594)

Комментарий исходника

```
Computes the tick time based on the drag operation's accumulated delta and the provided frame rates.
The method can optionally snap the resulting tick time to the nearest display frame when enabled.
@param InTickResolution The frame rate at which the timeline's ticks are resolved.
@param InDisplayRate The frame rate used for display purposes on the timeline.
@param bInSnapToDisplayFrame A flag indicating whether to snap the computed tick time to the nearest display frame.
@return The computed tick time adjusted by the drag operation.
```

<a id="sym-1094636"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::ComputePanSecondsFromVirtualPointerOverflow

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.h, строка 107 · prototype

```
double UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::ComputePanSecondsFromVirtualPointerOverflow() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094595)

Комментарий исходника

```
Computes the pan amount in seconds, derived from the virtual pointer's overflow beyond the boundaries
of the local view during a drag operation.
The result indicates how far the pointer has moved beyond the defined timeline boundaries,
where positive values represent overflow to the right and negative values represent overflow to the left.
@return The computed pan amount in seconds resulting from the virtual pointer's overflow.
```

<a id="sym-1094637"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetScrubScreenSpacePosition

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.h, строка 118 · prototype

```
FVector2d UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::GetScrubScreenSpacePosition(const FGeometry & InGeometry) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094596)

Комментарий исходника

```
Determines the current screen space position of the scrub handle during a drag operation.
This method takes into account the widget's geometry and accumulated deltas,
ensuring proper handling even when the pointer moves beyond the widget's bounds.
@param InGeometry The geometry of the widget currently being interacted with. Provides
                  information such as the size and position of the widget in screen space.
@return The screen space position of the scrub handle, adjusted for
        both local and screen boundaries.
```

<a id="sym-1094638"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::DragPixelsToInputSeconds

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.h, строка 120 · prototype

```
double UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::DragPixelsToInputSeconds(const FMouseInputData & InMouseInput) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094599)

<a id="sym-1094639"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::DragPixelsToTickFrameTime

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.h, строка 121 · prototype

```
FFrameTime UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::DragPixelsToTickFrameTime(const FMouseInputData & InMouseInput) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094600)

<a id="sym-1094640"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::IsMouseInsideWidget

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.h, строка 124 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::IsMouseInsideWidget(const FMouseInputData & InMouseInput) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094597)

<a id="sym-1094641"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::IsMouseInsideHorizontalBounds

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineDragOperation.h, строка 125 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineDragOperation::IsMouseInsideHorizontalBounds(const FMouseInputData & InMouseInput) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094598)

<a id="sym-1094642"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeyAndMarkDragOperation::FToolableTimelineKeyAndMarkDragOperation

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineKeyAndMarkDragOperation.h, строка 20 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimelineKeyAndMarkDragOperation::FToolableTimelineKeyAndMarkDragOperation(const FMouseInputData & InMouseInput,const TSet<FSequencerSelectedKey> & InKeys,const TSet<int32> & InMarkedFrames,const TRange<double> & InViewRange)
```

AST · строки 20–27

```
23 Записывает в DragSource значение EDragSource::Key
25 Вызывает KeyDragOperation.Emplace(InMouseInput, InKeys, InViewRange)
26 Вызывает MarkDragOperation.Emplace(InMouseInput, InViewRange, InMarkedFrames)
```

<a id="sym-1094643"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeyAndMarkDragOperation::FToolableTimelineKeyAndMarkDragOperation

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineKeyAndMarkDragOperation.h, строка 29 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimelineKeyAndMarkDragOperation::FToolableTimelineKeyAndMarkDragOperation(const FMouseInputData & InMouseInput,const TRange<double> & InViewRange,const int32 InHitMarkIndex)
```

AST · строки 29–41

```
32 Записывает в DragSource значение EDragSource::Mark
34 Объявляет — const TSet<FSequencerSelectedKey> SelectedKeys = GetSelectedKeys(InMouseInput);
35 Если (!SelectedKeys.IsEmpty())
37   Вызывает KeyDragOperation.Emplace(InMouseInput, SelectedKeys, InViewRange)
40 Вызывает MarkDragOperation.Emplace(InMouseInput, InViewRange, InHitMarkIndex)
```

<a id="sym-1094644"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeyAndMarkDragOperation::UpdateDrag

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineKeyAndMarkDragOperation.h, строка 43 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineKeyAndMarkDragOperation::UpdateDrag(const FMouseInputData & InMouseInput)
```

AST · строки 43–53

```
45 Если (DragSource == EDragSource::Mark && MarkDragOperation.IsSet())
47   Вызывает MarkDragOperation->UpdateDrag(InMouseInput)
49 Иначе
49   Если (DragSource == EDragSource::Key && KeyDragOperation.IsSet())
51     Вызывает KeyDragOperation->UpdateDrag(InMouseInput)
```

<a id="sym-1094645"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeyAndMarkDragOperation::UpdateMarkDragAndKeys

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineKeyAndMarkDragOperation.h, строка 55 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineKeyAndMarkDragOperation::UpdateMarkDragAndKeys(const FMouseInputData & InMouseInput)
```

AST · строки 55–72

```
57 Если (!MarkDragOperation.IsSet())
59   Завершает вызов без значения
62 Вызывает MarkDragOperation->UpdateDrag(InMouseInput)
64 Объявляет — const FFrameTime TotalKeyDelta = MarkDragOperation->GetTotalDraggedMarkDelta();
65 Если (TotalKeyDelta == 0 || !KeyDragOperation.IsSet())
67   Завершает вызов без значения
70 Вызывает KeyDragOperation->GetChannelCache().RecomputeForDrag(InMouseInput.Timeline, TotalKeyDelta)
71 Вызывает KeyDragOperation->GetChannelCache().ApplyKeyTimes(InMouseInput.Timeline, /*bInNotifyMovieSceneDataChanged=*/false)
```

<a id="sym-1094646"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeyAndMarkDragOperation::UpdateMarkedFramesFromKeyDrag

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineKeyAndMarkDragOperation.h, строка 74 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineKeyAndMarkDragOperation::UpdateMarkedFramesFromKeyDrag(const TSharedRef<FToolableTimeline> & InTimeline,const FFrameTime & InTotalDeltaTime)
```

AST · строки 74–80

```
76 Если (MarkDragOperation.IsSet())
78   Вызывает MarkDragOperation->ApplyDelta(InTimeline, InTotalDeltaTime)
```

<a id="sym-1094647"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeyAndMarkDragOperation::RestoreInitialKeyAndMarkTimes

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineKeyAndMarkDragOperation.h, строка 82 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineKeyAndMarkDragOperation::RestoreInitialKeyAndMarkTimes(const TSharedRef<FToolableTimeline> & InTimeline)
```

AST · строки 82–93

```
84 Если (KeyDragOperation.IsSet())
86   Вызывает KeyDragOperation->RestoreInitialKeyTimes()
89 Если (MarkDragOperation.IsSet())
91   Вызывает MarkDragOperation->ApplyDelta(InTimeline, FFrameTime(0))
```

<a id="sym-1094648"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeyAndMarkDragOperation::SortMarkedFrames

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineKeyAndMarkDragOperation.h, строка 95 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineKeyAndMarkDragOperation::SortMarkedFrames(const TSharedRef<FToolableTimeline> & InTimeline)
```

AST · строки 95–101

```
97 Если (MarkDragOperation.IsSet())
99   Вызывает MarkDragOperation->SortMarkedFrames(InTimeline)
```

<a id="sym-1094649"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeyAndMarkDragOperation::ResetDrag

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineKeyAndMarkDragOperation.h, строка 103 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineKeyAndMarkDragOperation::ResetDrag()
```

AST · строки 103–113

```
105 Если (KeyDragOperation.IsSet())
107   Вызывает KeyDragOperation->ResetDrag()
109 Если (MarkDragOperation.IsSet())
111   Вызывает MarkDragOperation->ResetDrag()
```

<a id="sym-1094650"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeyAndMarkDragOperation::HasDragOp

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineKeyAndMarkDragOperation.h, строка 115 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeyAndMarkDragOperation::HasDragOp() const
```

AST · строки 115–119

```
117 Объявляет — const FToolableTimelineDragOperation* const DragOperation = GetDragOperation();
118 Возвращает DragOperation ? DragOperation->HasDragOp() : false
```

<a id="sym-1094651"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeyAndMarkDragOperation::IsDragging

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineKeyAndMarkDragOperation.h, строка 121 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeyAndMarkDragOperation::IsDragging() const
```

AST · строки 121–125

```
123 Объявляет — const FToolableTimelineDragOperation* const DragOperation = GetDragOperation();
124 Возвращает DragOperation ? DragOperation->IsDragging() : false
```

<a id="sym-1094652"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeyAndMarkDragOperation::HasCachedKeys

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineKeyAndMarkDragOperation.h, строка 127 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeyAndMarkDragOperation::HasCachedKeys() const
```

AST · строки 127–130

```
129 Возвращает KeyDragOperation.IsSet() && KeyDragOperation->HasCachedKeys()
```

<a id="sym-1094653"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeyAndMarkDragOperation::GetAccumulatedLocalDelta

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineKeyAndMarkDragOperation.h, строка 132 · function

```
FVector2d UE::Sequencer::ToolableTimeline::FToolableTimelineKeyAndMarkDragOperation::GetAccumulatedLocalDelta() const
```

AST · строки 132–136

```
134 Объявляет — const FToolableTimelineDragOperation* const DragOperation = GetDragOperation();
135 Возвращает DragOperation ? DragOperation->GetAccumulatedLocalDelta() : FVector2d::ZeroVector
```

<a id="sym-1094654"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeyAndMarkDragOperation::DragPixelsToTickFrameTime

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineKeyAndMarkDragOperation.h, строка 138 · function

```
FFrameTime UE::Sequencer::ToolableTimeline::FToolableTimelineKeyAndMarkDragOperation::DragPixelsToTickFrameTime(const FMouseInputData & InMouseInput) const
```

AST · строки 138–142

```
140 Объявляет — const FToolableTimelineDragOperation* const DragOperation = GetDragOperation();
141 Возвращает DragOperation ? DragOperation->DragPixelsToTickFrameTime(InMouseInput) : FFrameTime(0)
```

<a id="sym-1094655"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeyAndMarkDragOperation::GetInitialDisplayFrameTickRange

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineKeyAndMarkDragOperation.h, строка 144 · function

```
TRange<FFrameTime> UE::Sequencer::ToolableTimeline::FToolableTimelineKeyAndMarkDragOperation::GetInitialDisplayFrameTickRange() const
```

AST · строки 144–148

```
146 Объявляет — const FToolableTimelineDragOperation* const DragOperation = GetDragOperation();
147 Возвращает DragOperation ? DragOperation->GetInitialDisplayFrameTickRange() : TRange<FFrameTime>()
```

<a id="sym-1094656"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeyAndMarkDragOperation::ComputeDraggedTickTime

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineKeyAndMarkDragOperation.h, строка 150 · function

```
FFrameTime UE::Sequencer::ToolableTimeline::FToolableTimelineKeyAndMarkDragOperation::ComputeDraggedTickTime(const FFrameRate & InTickResolution,const FFrameRate & InDisplayRate,const bool bInSnapToDisplayFrame) const
```

AST · строки 150–157

```
153 Объявляет — const FToolableTimelineDragOperation* const DragOperation = GetDragOperation();
154 Возвращает DragOperation ? DragOperation->ComputeDraggedTickTime(InTickResolution, InDisplayRate, bInSnapToDisplayFrame) : FFrameTime(0)
```

<a id="sym-1094657"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeyAndMarkDragOperation::GetChannelCache

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineKeyAndMarkDragOperation.h, строка 159 · function

```
FMultiChannelKeyCache<TKeyCacheType> & UE::Sequencer::ToolableTimeline::FToolableTimelineKeyAndMarkDragOperation::GetChannelCache()
```

Границы Ctags · строки 159–163

```
161 Вызывает check(KeyDragOperation.IsSet())
162 Возвращает KeyDragOperation->GetChannelCache()
```

<a id="sym-1094658"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeyAndMarkDragOperation::GetSelectedKeys

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineKeyAndMarkDragOperation.h, строка 172 · function

```
TSet<FSequencerSelectedKey> UE::Sequencer::ToolableTimeline::FToolableTimelineKeyAndMarkDragOperation::GetSelectedKeys(const FMouseInputData & InMouseInput)
```

AST · строки 172–182

```
174 Объявляет — TSet<FSequencerSelectedKey> SelectedKeys = InMouseInput.Timeline->GetKeySelection().GetSelectedKeys();
176 Если (const TSharedPtr<FSequencer> Sequencer = InMouseInput.Timeline->GetSequencer())
178   Вызывает FSequencerSelectedKey::AppendKeySelection(SelectedKeys, Sequencer->GetSelection().KeySelection)
181 Возвращает SelectedKeys
```

<a id="sym-1094659"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeyAndMarkDragOperation::GetDragOperation

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineKeyAndMarkDragOperation.h, строка 184 · function

```
const FToolableTimelineDragOperation * UE::Sequencer::ToolableTimeline::FToolableTimelineKeyAndMarkDragOperation::GetDragOperation() const
```

AST · строки 184–195

```
186 Если (DragSource == EDragSource::Mark && MarkDragOperation.IsSet())
188   Возвращает &MarkDragOperation.GetValue()
190 Если (DragSource == EDragSource::Key && KeyDragOperation.IsSet())
192   Возвращает &KeyDragOperation.GetValue()
194 Возвращает nullptr
```

<a id="sym-1094660"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMarkDragOperation::FToolableTimelineMarkDragOperation

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineMarkDragOperation.cpp, строка 13 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimelineMarkDragOperation::FToolableTimelineMarkDragOperation(const FMouseInputData & InMouseInput,const TRange<double> & InViewRange,const TSet<int32> & InMarkedFrames)
```

AST · строки 13–20

```
15 Инициализирует — : FToolableTimelineDragOperation(InMouseInput, InViewRange) , TotalDraggedMarkDelta(FFrameTime(0)) , DraggedMarkIndex(INDEX_NONE)
19 Вызывает CacheMarks(InMouseInput, InMarkedFrames)
```

<a id="sym-1094661"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMarkDragOperation::FToolableTimelineMarkDragOperation

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineMarkDragOperation.cpp, строка 22 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimelineMarkDragOperation::FToolableTimelineMarkDragOperation(const FMouseInputData & InMouseInput,const TRange<double> & InViewRange,const int32 InHitMarkIndex)
```

AST · строки 22–29

```
24 Инициализирует — : FToolableTimelineDragOperation(InMouseInput, InViewRange) , TotalDraggedMarkDelta(FFrameTime(0)) , DraggedMarkIndex(InHitMarkIndex)
28 Вызывает CacheMarks(InMouseInput, InHitMarkIndex, /*bInFallbackToHitMark=*/true)
```

<a id="sym-1094662"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMarkDragOperation::UpdateDrag

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineMarkDragOperation.cpp, строка 31 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineMarkDragOperation::UpdateDrag(const FMouseInputData & InMouseInput)
```

AST · строки 31–47

```
33 Вызывает FToolableTimelineDragOperation::UpdateDrag(InMouseInput)
35 Объявляет — const TSharedRef<FToolableTimeSliderController> TimeSliderController = InMouseInput.Timeline->GetTimeSliderController();
36 Объявляет — const FFrameRate TickResolution = TimeSliderController->GetTickResolution();
37 Объявляет — const FFrameRate DisplayRate = TimeSliderController->GetDisplayRate();
38 Объявляет — const bool bSnapEnabled = TimeSliderController->IsSnapEnabled();
40 Объявляет — const FFrameTime NewTotalDraggedMarkDelta = Recompute(InMouseInput, TickResolution, DisplayRate, bSnapEnabled);
41 Записывает в TotalDraggedMarkDelta значение NewTotalDraggedMarkDelta
43 Перебор — for (const TPair<int32, FFrameNumber>& Pair : CurrentTimes)
45   Вызывает TimeSliderController->SetMarkAtFrame(Pair.Key, Pair.Value)
```

<a id="sym-1094663"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMarkDragOperation::ResetDrag

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineMarkDragOperation.cpp, строка 49 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineMarkDragOperation::ResetDrag()
```

AST · строки 49–55

```
51 Вызывает InitialTimes.Empty()
52 Вызывает CurrentTimes.Empty()
54 Записывает в TotalDraggedMarkDelta значение FFrameTime(0)
```

<a id="sym-1094664"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMarkDragOperation::GetTotalDraggedMarkDelta

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineMarkDragOperation.cpp, строка 57 · function

```
FFrameTime UE::Sequencer::ToolableTimeline::FToolableTimelineMarkDragOperation::GetTotalDraggedMarkDelta() const
```

AST · строки 57–60

```
59 Возвращает TotalDraggedMarkDelta
```

<a id="sym-1094665"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMarkDragOperation::ApplyDelta

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineMarkDragOperation.cpp, строка 62 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineMarkDragOperation::ApplyDelta(const TSharedRef<FToolableTimeline> & InTimeline,const FFrameTime & InTotalDeltaTime)
```

AST · строки 62–80

```
65 Записывает в TotalDraggedMarkDelta значение InTotalDeltaTime
67 Объявляет — const TSharedRef<FToolableTimeSliderController> TimeSliderController = InTimeline->GetTimeSliderController();
68 Объявляет — const FFrameRate TickResolution = TimeSliderController->GetTickResolution();
69 Объявляет — const FFrameRate DisplayRate = TimeSliderController->GetDisplayRate();
70 Объявляет — const bool bSnapEnabled = TimeSliderController->IsSnapEnabled();
72 Перебор — for (const TPair<int32, FFrameNumber>& Pair : InitialTimes)
74   Объявляет — const FFrameTime NewTickTime = SnapTime(FFrameTime(Pair.Value) + TotalDraggedMarkDelta , TickResolution, DisplayRate, bSnapEnabled);
76   Объявляет — const FFrameNumber NewMarkTime = NewTickTime.FrameNumber;
77   Записывает в CurrentTimes.FindOrAdd(Pair.Key) значение NewMarkTime
78   Вызывает TimeSliderController->SetMarkAtFrame(Pair.Key, NewMarkTime)
```

<a id="sym-1094666"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMarkDragOperation::SortMarkedFrames

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineMarkDragOperation.cpp, строка 82 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineMarkDragOperation::SortMarkedFrames(const TSharedRef<FToolableTimeline> & InTimeline)
```

AST · строки 82–91

```
84 Объявляет — const TSharedPtr<FSequencer> Sequencer = InTimeline->GetSequencer();
85 Объявляет — const UMovieSceneSequence* const FocusedMovieSequence = Sequencer.IsValid() ? Sequencer->GetFocusedMovieSceneSequence() : nullptr;
86 Объявляет — UMovieScene* const FocusedMovieScene = FocusedMovieSequence ? FocusedMovieSequence->GetMovieScene() : nullptr;
87 Если (FocusedMovieScene)
89   Вызывает FocusedMovieScene->SortMarkedFrames()
```

<a id="sym-1094667"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMarkDragOperation::CacheMarks

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineMarkDragOperation.cpp, строка 93 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineMarkDragOperation::CacheMarks(const FMouseInputData & InMouseInput,const int32 InHitMarkIndex,const bool bInFallbackToHitMark)
```

AST · строки 93–139

```
96 Объявляет — const TSharedPtr<FSequencer> Sequencer = InMouseInput.Timeline->GetSequencer();
97 Если (!Sequencer.IsValid())
99   Завершает вызов без значения
102 Объявляет — const TSharedPtr<FSequencerEditorViewModel> ViewModel = Sequencer->GetViewModel();
103 Если (!ViewModel.IsValid())
105   Завершает вызов без значения
108 Объявляет — const TSharedPtr<FSequencerSelection> SequencerSelection = ViewModel->GetSelection();
109 Если (!SequencerSelection.IsValid())
111   Завершает вызов без значения
114 Объявляет — const TSharedRef<FToolableTimeSliderController> TimeSliderController = InMouseInput.Timeline->GetTimeSliderController();
115 Объявляет — const TArray<FMovieSceneMarkedFrame>& MarkedFrames = TimeSliderController->GetTimeSliderArgs().MarkedFrames.Get();
116 Объявляет — const int32 MarkCount = MarkedFrames.Num();
118 Вызывает InitialTimes.Empty(MarkCount)
119 Вызывает CurrentTimes.Empty(MarkCount)
121 Объявляет — bool bAddedAnySelected = false;
123 Перебор — for (const int32 MarkIndex : SequencerSelection->MarkedFrames.GetSelected())
125   Если (MarkedFrames.IsValidIndex(MarkIndex))
127     Вызывает InitialTimes.Add(MarkIndex, MarkedFrames[MarkIndex].FrameNumber)
128     Вызывает CurrentTimes.Add(MarkIndex, MarkedFrames[MarkIndex].FrameNumber)
130     Записывает в bAddedAnySelected значение true
134 Если (bInFallbackToHitMark && !bAddedAnySelected && MarkedFrames.IsValidIndex(InHitMarkIndex))
136   Вызывает InitialTimes.Add(InHitMarkIndex, MarkedFrames[InHitMarkIndex].FrameNumber)
137   Вызывает CurrentTimes.Add(InHitMarkIndex, MarkedFrames[InHitMarkIndex].FrameNumber)
```

<a id="sym-1094668"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMarkDragOperation::CacheMarks

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineMarkDragOperation.cpp, строка 141 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineMarkDragOperation::CacheMarks(const FMouseInputData & InMouseInput,const TSet<int32> & InMarkedFrames)
```

AST · строки 141–157

```
143 Объявляет — const TSharedRef<FToolableTimeSliderController> TimeSliderController = InMouseInput.Timeline->GetTimeSliderController();
144 Объявляет — const TArray<FMovieSceneMarkedFrame>& MarkedFrames = TimeSliderController->GetTimeSliderArgs().MarkedFrames.Get();
146 Вызывает InitialTimes.Empty(InMarkedFrames.Num())
147 Вызывает CurrentTimes.Empty(InMarkedFrames.Num())
149 Перебор — for (const int32 MarkIndex : InMarkedFrames)
151   Если (MarkedFrames.IsValidIndex(MarkIndex))
153     Вызывает InitialTimes.Add(MarkIndex, MarkedFrames[MarkIndex].FrameNumber)
154     Вызывает CurrentTimes.Add(MarkIndex, MarkedFrames[MarkIndex].FrameNumber)
```

<a id="sym-1094669"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMarkDragOperation::Recompute

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineMarkDragOperation.cpp, строка 159 · function

```
FFrameTime UE::Sequencer::ToolableTimeline::FToolableTimelineMarkDragOperation::Recompute(const FMouseInputData & InMouseInput,const FFrameRate & InTickResolution,const FFrameRate & InDisplayRate,const bool bInSnapEnabled)
```

AST · строки 159–185

```
162 Объявляет — const FFrameTime TotalDeltaTickTime = GetAccumulatedDelta(InMouseInput, bInSnapEnabled);
163 Объявляет — FFrameTime ComputedDraggedMarkDelta = TotalDeltaTickTime;
165 Перебор — for (TPair<int32, FFrameNumber>& Pair : CurrentTimes)
167   Объявляет — const int32 MarkIndex = Pair.Key;
168   Объявляет — const FFrameNumber* const StartFramePtr = InitialTimes.Find(MarkIndex);
169   Если (!StartFramePtr)
171     Переходит к следующей итерации — continue;
174   Объявляет — FFrameTime NewTickTime = FFrameTime(*StartFramePtr) + TotalDeltaTickTime;
175   Записывает в NewTickTime значение SnapTime(NewTickTime, InTickResolution, InDisplayRate, bInSnapEnabled)
177   Записывает в Pair.Value значение NewTickTime.FrameNumber
178   Если (MarkIndex == DraggedMarkIndex)
180     Записывает в ComputedDraggedMarkDelta значение Pair.Value - *StartFramePtr
184 Возвращает ComputedDraggedMarkDelta
```

<a id="sym-1094670"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMarkDragOperation::FToolableTimelineMarkDragOperation

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineMarkDragOperation.h, строка 16 · prototype

```
UE::Sequencer::ToolableTimeline::FToolableTimelineMarkDragOperation::FToolableTimelineMarkDragOperation(const FMouseInputData & InMouseInput,const TRange<double> & InViewRange,const TSet<int32> & InMarkedFrames)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094660)

<a id="sym-1094671"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMarkDragOperation::FToolableTimelineMarkDragOperation

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineMarkDragOperation.h, строка 19 · prototype

```
UE::Sequencer::ToolableTimeline::FToolableTimelineMarkDragOperation::FToolableTimelineMarkDragOperation(const FMouseInputData & InMouseInput,const TRange<double> & InViewRange,const int32 InHitMarkIndex)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094661)

<a id="sym-1094672"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMarkDragOperation::UpdateDrag

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineMarkDragOperation.h, строка 23 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineMarkDragOperation::UpdateDrag(const FMouseInputData & InMouseInput)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094662)

Комментарий исходника

```
~ Begin FToolableTimelineDragOperation
```

<a id="sym-1094673"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMarkDragOperation::ResetDrag

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineMarkDragOperation.h, строка 24 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineMarkDragOperation::ResetDrag()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094663)

<a id="sym-1094674"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMarkDragOperation::GetTotalDraggedMarkDelta

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineMarkDragOperation.h, строка 27 · prototype

```
FFrameTime UE::Sequencer::ToolableTimeline::FToolableTimelineMarkDragOperation::GetTotalDraggedMarkDelta() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094664)

<a id="sym-1094675"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMarkDragOperation::ApplyDelta

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineMarkDragOperation.h, строка 29 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineMarkDragOperation::ApplyDelta(const TSharedRef<FToolableTimeline> & InTimeline,const FFrameTime & InTotalDeltaTime)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094665)

<a id="sym-1094676"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMarkDragOperation::SortMarkedFrames

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineMarkDragOperation.h, строка 31 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineMarkDragOperation::SortMarkedFrames(const TSharedRef<FToolableTimeline> & InTimeline)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094666)

<a id="sym-1094677"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMarkDragOperation::CacheMarks

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineMarkDragOperation.h, строка 34 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineMarkDragOperation::CacheMarks(const FMouseInputData & InMouseInput,const int32 InHitMarkIndex,const bool bInFallbackToHitMark)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094667)

<a id="sym-1094678"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMarkDragOperation::CacheMarks

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineMarkDragOperation.h, строка 35 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineMarkDragOperation::CacheMarks(const FMouseInputData & InMouseInput,const TSet<int32> & InMarkedFrames)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094668)

<a id="sym-1094679"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMarkDragOperation::Recompute

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineMarkDragOperation.h, строка 37 · prototype

```
FFrameTime UE::Sequencer::ToolableTimeline::FToolableTimelineMarkDragOperation::Recompute(const FMouseInputData & InMouseInput,const FFrameRate & InTickResolution,const FFrameRate & InDisplayRate,const bool bInSnapEnabled)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094669)

<a id="sym-1094680"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineScrubDragOperation::FToolableTimelineScrubDragOperation

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineScrubDragOperation.cpp, строка 9 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimelineScrubDragOperation::FToolableTimelineScrubDragOperation(const FMouseInputData & InMouseInput,const TRange<double> & InViewRange)
```

AST · строки 9–13

```
11 Инициализирует — : FToolableTimelineDragOperation(InMouseInput, InViewRange)
12 Пустое тело функции.
```

<a id="sym-1094681"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineScrubDragOperation::UpdateDrag

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineScrubDragOperation.cpp, строка 15 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineScrubDragOperation::UpdateDrag(const FMouseInputData & InMouseInput)
```

Передаёт управление FToolableTimelineDragOperation::UpdateDrag с аргументами InMouseInput. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает FToolableTimelineDragOperation::UpdateDrag(InMouseInput)
```

<a id="sym-1094682"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineScrubDragOperation::ResetDrag

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineScrubDragOperation.cpp, строка 20 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineScrubDragOperation::ResetDrag()
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-1094683"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineScrubDragOperation::FToolableTimelineScrubDragOperation

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineScrubDragOperation.h, строка 16 · prototype

```
UE::Sequencer::ToolableTimeline::FToolableTimelineScrubDragOperation::FToolableTimelineScrubDragOperation(const FMouseInputData & InMouseInput,const TRange<double> & InViewRange)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094680)

<a id="sym-1094684"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineScrubDragOperation::UpdateDrag

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineScrubDragOperation.h, строка 20 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineScrubDragOperation::UpdateDrag(const FMouseInputData & InMouseInput)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094681)

Комментарий исходника

```
~ Begin FToolableTimelineDragOperation
```

<a id="sym-1094685"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineScrubDragOperation::ResetDrag

Source/Editor/Sequencer/Private/ToolableTimeline/DragOperations/ToolableTimelineScrubDragOperation.h, строка 21 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineScrubDragOperation::ResetDrag()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094682)

<a id="sym-1094686"></a>

## UE::Sequencer::ToolableTimeline::FFrameRangeBubbleDrawer::FFrameRangeBubbleDrawer

Source/Editor/Sequencer/Private/ToolableTimeline/Drawing/FrameRangeBubbleDrawer.cpp, строка 17 · function

```
UE::Sequencer::ToolableTimeline::FFrameRangeBubbleDrawer::FFrameRangeBubbleDrawer(const FDrawFrameNumberBubbleArgs & InDrawArgs)
```

AST · строки 17–20

```
18 Инициализирует — : DrawArgs(InDrawArgs)
19 Пустое тело функции.
```

<a id="sym-1094687"></a>

## UE::Sequencer::ToolableTimeline::FFrameRangeBubbleDrawer::CacheDrawData

Source/Editor/Sequencer/Private/ToolableTimeline/Drawing/FrameRangeBubbleDrawer.cpp, строка 22 · function

```
void UE::Sequencer::ToolableTimeline::FFrameRangeBubbleDrawer::CacheDrawData(const TRange<FFrameNumber> & InRange,FMouseDrawInputData & MouseDrawInput,const FText * const InOptionalText)
```

AST · строки 22–166

```
26 Объявляет — const TSharedPtr<FSequencer> Sequencer = MouseDrawInput.Timeline->GetSequencer();
27 Если (!Sequencer.IsValid())
29   Завершает вызов без значения
32 Записывает в NumericTypeInterface значение Sequencer->GetNumericTypeInterface()
33 Записывает в TickResolution значение Sequencer->GetFocusedTickResolution()
34 Записывает в DisplayRate значение Sequencer->GetFocusedDisplayRate()
36 Записывает в FrameDifference значение GetSignedFrameDifference(InRange)
38 Объявляет — const TRange<FFrameNumber> NormalizedRange = ToolableTimeline::Utils::NormalizeRange(InRange);
39 Записывает в StartFrameInclusive значение NormalizedRange.GetLowerBoundValue()
40 Записывает в EndFrameExclusive значение NormalizedRange.GetUpperBoundValue()
42 Объявляет — FFrameNumber EndLabelFrame = EndFrameExclusive - 1;
43 Если (EndLabelFrame <= StartFrameInclusive)
45   Записывает в EndLabelFrame значение StartFrameInclusive
48 Записывает в bSingleFrameRange значение (EndLabelFrame == StartFrameInclusive)
50 Если (InOptionalText)
52   Записывает в FrameString значение InOptionalText->ToString()
54 Иначе
56   Если (DrawArgs.bShowFrameOffsetInsteadOfRange)
58     Если (FrameDifference.Value == 0)
60       Записывает в FrameString значение TEXT("0")
62     Иначе
64       Объявляет — const bool bNegative = FrameDifference.Value < 0;
65       Объявляет — const TCHAR Sign = bNegative ? TEXT('-') : TEXT('+');
66       Объявляет — const FFrameNumber AbsoluteTickDelta(FMath::Abs(FrameDifference.Value));
68       Объявляет — const FFrameTime DisplayTimeDifference = FFrameRate::TransformTime(FFrameTime(AbsoluteTickDelta), TickResolution, DisplayRate);
69       Объявляет — const FFrameNumber DisplayFrameDifference = DisplayTimeDifference.RoundToFrame();
71       Объявляет — const FFrameTime TickTimeDifference = FFrameRate::TransformTime(FFrameTime(DisplayFrameDifference), DisplayRate, TickResolution);
72       Объявляет — const FFrameNumber TickFrameDifference = TickTimeDifference.RoundToFrame();
74       Записывает в FrameString значение FString::Printf(TEXT("%c %s"), Sign, *Utils::TickFrameToString(*Sequencer , TickFrameDifference, DrawArgs.bPreventLeadingZeros, !bNegative))
78   Иначе
80     Записывает в FrameString значение bSingleFrameRange ? *Utils::TickFrameToString(*Sequencer, StartFrameInclusive, DrawArgs.bPreventLeadingZeros, false) : FString::Printf(TEXT("%s - %s") , *Utils::TickFrameToString(*Sequencer, StartFrameInclusive, DrawArgs.bPreventLeadingZeros, false) , *Utils::TickFrameToString(*Sequencer, EndLabelFrame, DrawArgs.bPreventLeadingZeros, false))
88 Записывает в StartInput значение TickResolution.AsSeconds(StartFrameInclusive)
89 Записывает в EndInput значение TickResolution.AsSeconds(EndFrameExclusive)
91 Если (DrawArgs.bAlignToWholeFrame)
93   Объявляет — const FFrameTime StartDisplayTime = FFrameRate::TransformTime(FFrameTime(StartFrameInclusive), TickResolution, DisplayRate);
94   Объявляет — const FFrameTime EndDisplayTime = FFrameRate::TransformTime(FFrameTime(EndFrameExclusive), TickResolution, DisplayRate);
96   Объявляет — const FFrameNumber AlignedStartDisplayFrame = StartDisplayTime.FloorToFrame();
97   Объявляет — const FFrameNumber AlignedEndDisplayFrameExclusive = EndDisplayTime.CeilToFrame();
99   Объявляет — const FFrameTime TickFrameStart = FFrameRate::TransformTime(FFrameTime(AlignedStartDisplayFrame), DisplayRate, TickResolution);
100   Объявляет — const FFrameTime TickFrameEnd = FFrameRate::TransformTime(FFrameTime(AlignedEndDisplayFrameExclusive), DisplayRate, TickResolution);
102   Записывает в RangeStartX значение MouseDrawInput.RangeToScreen.InputToLocalX(TickResolution.AsSeconds(TickFrameStart))
103   Записывает в RangeEndX значение MouseDrawInput.RangeToScreen.InputToLocalX(TickResolution.AsSeconds(TickFrameEnd))
104   Записывает в AnchorX значение (RangeStartX + RangeEndX) * .5f
106 Иначе
106   Если (bSingleFrameRange)
108     Объявляет — const double AnchorInput = TickResolution.AsSeconds(StartFrameInclusive);
110     Записывает в RangeStartX значение MouseDrawInput.RangeToScreen.InputToLocalX(AnchorInput)
111     Записывает в RangeEndX значение RangeStartX
112     Записывает в AnchorX значение RangeStartX
114   Иначе
116     Объявляет — const double PlacementStartInput = TickResolution.AsSeconds(StartFrameInclusive);
117     Объявляет — const double PlacementEndInput = TickResolution.AsSeconds(EndFrameExclusive);
119     Записывает в RangeStartX значение MouseDrawInput.RangeToScreen.InputToLocalX(PlacementStartInput)
120     Записывает в RangeEndX значение MouseDrawInput.RangeToScreen.InputToLocalX(PlacementEndInput)
121     Записывает в AnchorX значение (RangeStartX + RangeEndX) * .5f
124 Записывает в bShowOffscreenLeft значение (RangeEndX < 0.f)
125 Записывает в bShowOffscreenRight значение (RangeStartX > MouseDrawInput.Geometry.Size.X)
127 Записывает в OffscreenIconBrush значение GetOffscreenIconBrush()
129 Записывает в TextSize значение CalculateTextSize()
132 Записывает в IconSize значение FVector2D(TextSize.Y, TextSize.Y)
135 Записывает в ExtraBubbleSize значение (DrawArgs.bDrawOffscreenGlyph && OffscreenIconBrush) ? FVector2D(IconSize.X + IconGap, 0.f) : FVector2D::ZeroVector
138 Вызывает CalculateBubbleSizeAndPosition(MouseDrawInput, ExtraBubbleSize, BubbleSize, BubblePosition)
141 Записывает в TextPosition значение BubblePosition + DrawArgs.BubblePadding.GetTopLeft()
144 Записывает в IconPosition значение FVector2D::ZeroVector
146 Если (DrawArgs.bDrawOffscreenGlyph && OffscreenIconBrush)
148   Объявляет — const FVector2D BubbleInnerTopLeft = BubblePosition + DrawArgs.BubblePadding.GetTopLeft();
150   Если (bShowOffscreenLeft)
152     Записывает в TextPosition значение BubbleInnerTopLeft + ExtraBubbleSize
153     Записывает в IconPosition значение BubbleInnerTopLeft
155   Иначе
155     Если (bShowOffscreenRight)
157       Записывает в TextPosition значение BubbleInnerTopLeft
158       Записывает в IconPosition значение BubbleInnerTopLeft + FVector2D(TextSize.X + IconGap, 0.f)
160     Иначе
162       Записывает в TextPosition значение BubbleInnerTopLeft
163       Записывает в IconPosition значение BubbleInnerTopLeft + FVector2D(TextSize.X + IconGap, 0.f)
```

<a id="sym-1094688"></a>

## UE::Sequencer::ToolableTimeline::FFrameRangeBubbleDrawer::GetSignedFrameDifference

Source/Editor/Sequencer/Private/ToolableTimeline/Drawing/FrameRangeBubbleDrawer.cpp, строка 168 · function

```
FFrameNumber UE::Sequencer::ToolableTimeline::FFrameRangeBubbleDrawer::GetSignedFrameDifference(const TRange<FFrameNumber> & InRange) const
```

AST · строки 168–201

```
170 Объявляет — const FFrameNumber InputStart = InRange.GetLowerBound().IsOpen() ? 0 : InRange.GetLowerBoundValue();
171 Объявляет — const FFrameNumber InputEnd = InRange.GetUpperBound().IsOpen() ? InputStart : InRange.GetUpperBoundValue();
173 Если (!DrawArgs.bShowFrameOffsetInsteadOfRange)
175   Возвращает InputEnd - InputStart
181 Объявляет — const FFrameNumber StartDisplayBoundary = FFrameRate::TransformTime(FFrameTime(InputStart), TickResolution, DisplayRate).FloorToFrame();
183 Объявляет — const FFrameNumber EndDisplayBoundary = FFrameRate::TransformTime(FFrameTime(InputEnd), TickResolution, DisplayRate).FloorToFrame();
186 Объявляет — const int32 DisplayFrameDelta = (InputEnd >= InputStart) ? EndDisplayBoundary.Value - StartDisplayBoundary.Value - 1 // [StartFrame, EndFrame+1) : EndDisplayBoundary.Value - StartDisplayBoundary.Value + 1;
189 Объявляет — const FFrameNumber AbsDisplayDelta(FMath::Abs(DisplayFrameDelta));
190 Объявляет — const FFrameTime TickDeltaTime = FFrameRate::TransformTime(FFrameTime(AbsDisplayDelta), DisplayRate, TickResolution);
191 Объявляет — const bool bNegative = DisplayFrameDelta < 0;
193 Объявляет — FFrameNumber TickDelta = TickDeltaTime.RoundToFrame();
195 Если (bNegative)
197   Записывает в TickDelta значение -TickDelta
200 Возвращает TickDelta
```

<a id="sym-1094689"></a>

## UE::Sequencer::ToolableTimeline::FFrameRangeBubbleDrawer::CalculateTextSize

Source/Editor/Sequencer/Private/ToolableTimeline/Drawing/FrameRangeBubbleDrawer.cpp, строка 203 · function

```
FVector2D UE::Sequencer::ToolableTimeline::FFrameRangeBubbleDrawer::CalculateTextSize() const
```

AST · строки 203–208

```
205 Объявляет — const FSlateFontInfo TickFrameFont = FCoreStyle::GetDefaultFontStyle(TEXT("Bold"), DrawArgs.BubbleFontSize);
206 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
207 Возвращает FontMeasureService->Measure(FrameString, TickFrameFont)
```

<a id="sym-1094690"></a>

## UE::Sequencer::ToolableTimeline::FFrameRangeBubbleDrawer::CalculateBubbleSizeAndPosition

Source/Editor/Sequencer/Private/ToolableTimeline/Drawing/FrameRangeBubbleDrawer.cpp, строка 210 · function

```
void UE::Sequencer::ToolableTimeline::FFrameRangeBubbleDrawer::CalculateBubbleSizeAndPosition(FMouseDrawInputData & MouseDrawInput,const FVector2D & InExtraBubbleSize,FVector2D & OutBubbleSize,FVector2D & OutBubblePosition) const
```

AST · строки 210–237

```
213 Объявляет — const FVector2D PaddingSize = DrawArgs.BubblePadding.GetDesiredSize();
214 Записывает в OutBubbleSize значение TextSize + PaddingSize + InExtraBubbleSize
216 Записывает в OutBubblePosition значение FVector2D::ZeroVector
217 Записывает в OutBubblePosition.X значение AnchorX - (OutBubbleSize.X * .5f)
219 Выбор ветви — switch (DrawArgs.LabelAlignment)
221   Ветка default
222   Ветка VAlign_Fill
223   Ветка VAlign_Top
224   Ветка VAlign_Center
225     Записывает в OutBubblePosition.Y значение 0.f
226     Выходит из ближайшего цикла или switch — break;
227   Ветка VAlign_Bottom
228     Записывает в OutBubblePosition.Y значение MouseDrawInput.Geometry.Size.Y - OutBubbleSize.Y
229     Выходит из ближайшего цикла или switch — break;
232 Если (DrawArgs.bTryKeepOnScreen)
234   Объявляет — const float MaxX = FMath::Max(0.f, MouseDrawInput.Geometry.Size.X - OutBubbleSize.X);
235   Записывает в OutBubblePosition.X значение FMath::Clamp(OutBubblePosition.X, 0.f, MaxX)
```

<a id="sym-1094691"></a>

## UE::Sequencer::ToolableTimeline::FFrameRangeBubbleDrawer::GetOffscreenIconBrush

Source/Editor/Sequencer/Private/ToolableTimeline/Drawing/FrameRangeBubbleDrawer.cpp, строка 239 · function

```
const FSlateBrush * UE::Sequencer::ToolableTimeline::FFrameRangeBubbleDrawer::GetOffscreenIconBrush() const
```

AST · строки 239–253

```
241 Если (DrawArgs.bDrawOffscreenGlyph)
243   Если (bShowOffscreenLeft)
245     Возвращает FAppStyle::GetBrush(TEXT("Icons.ChevronLeft"))
247   Если (bShowOffscreenRight)
249     Возвращает FAppStyle::GetBrush(TEXT("Icons.ChevronRight"))
252 Возвращает nullptr
```

<a id="sym-1094692"></a>

## UE::Sequencer::ToolableTimeline::FFrameRangeBubbleDrawer::Draw

Source/Editor/Sequencer/Private/ToolableTimeline/Drawing/FrameRangeBubbleDrawer.cpp, строка 255 · function

```
int32 UE::Sequencer::ToolableTimeline::FFrameRangeBubbleDrawer::Draw(const TRange<FFrameNumber> & InRange,FMouseDrawInputData & MouseDrawInput)
```

AST · строки 255–296

```
257 Объявляет — const FSlateRoundedBoxBrush BubbleBrush = FSlateRoundedBoxBrush(DrawArgs.BubbleColor, 5.f, DrawArgs.BubbleBorderColor, 1.f);
259 Вызывает CacheDrawData(InRange, MouseDrawInput)
261 Вызывает FSlateDrawElement::MakeBox( MouseDrawInput.DrawElements, MouseDrawInput.LayerId, MouseDrawInput.Geometry.ToPaintGeometry(BubbleSize, FSlateLayoutTransform(BubblePosition)), &BubbleBrush, MouseDrawInput.DrawEffects, DrawArgs.BubbleColor.CopyWithNewOpacity(DrawArgs.BubbleColor.A * DrawArgs.AlphaOpacity) )
270 Если (DrawArgs.bDrawOffscreenGlyph && OffscreenIconBrush)
272   Вызывает FSlateDrawElement::MakeBox( MouseDrawInput.DrawElements, MouseDrawInput.LayerId, MouseDrawInput.Geometry.ToPaintGeometry(IconSize, FSlateLayoutTransform(IconPosition)), OffscreenIconBrush, MouseDrawInput.DrawEffects, DrawArgs.BubbleTextColor.CopyWithNewOpacity(DrawArgs.BubbleTextColor.A * DrawArgs.AlphaOpacity) )
282 Если (!FrameString.IsEmpty())
284   Вызывает FSlateDrawElement::MakeText( MouseDrawInput.DrawElements, MouseDrawInput.IncrementDrawLayer().LayerId, MouseDrawInput.Geometry.ToPaintGeometry(TextSize, FSlateLayoutTransform(TextPosition)), FrameString, FCoreStyle::GetDefaultFontStyle(TEXT("Bold"), DrawArgs.BubbleFontSize), MouseDrawInput.DrawEffects, DrawArgs.BubbleTextColor.CopyWithNewOpacity(DrawArgs.BubbleTextColor.A * DrawArgs.AlphaOpacity) )
295 Возвращает MouseDrawInput.IncrementDrawLayer().LayerId
```

<a id="sym-1094693"></a>

## UE::Sequencer::ToolableTimeline::FFrameRangeBubbleDrawer::FFrameRangeBubbleDrawer

Source/Editor/Sequencer/Private/ToolableTimeline/Drawing/FrameRangeBubbleDrawer.h, строка 37 · prototype

```
UE::Sequencer::ToolableTimeline::FFrameRangeBubbleDrawer::FFrameRangeBubbleDrawer(const FDrawFrameNumberBubbleArgs & InDrawArgs)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094686)

<a id="sym-1094694"></a>

## UE::Sequencer::ToolableTimeline::FFrameRangeBubbleDrawer::Draw

Source/Editor/Sequencer/Private/ToolableTimeline/Drawing/FrameRangeBubbleDrawer.h, строка 39 · prototype

```
int32 UE::Sequencer::ToolableTimeline::FFrameRangeBubbleDrawer::Draw(const TRange<FFrameNumber> & InRange,FMouseDrawInputData & MouseDrawInput)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094692)

<a id="sym-1094695"></a>

## UE::Sequencer::ToolableTimeline::FFrameRangeBubbleDrawer::CacheDrawData

Source/Editor/Sequencer/Private/ToolableTimeline/Drawing/FrameRangeBubbleDrawer.h, строка 45 · prototype

```
void UE::Sequencer::ToolableTimeline::FFrameRangeBubbleDrawer::CacheDrawData(const TRange<FFrameNumber> & InRange,FMouseDrawInputData & MouseDrawInput,const FText * const InOptionalText=nullptr)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094687)

Комментарий исходника

```
Helper for caching and managing draw data.
```

<a id="sym-1094696"></a>

## UE::Sequencer::ToolableTimeline::FFrameRangeBubbleDrawer::GetSignedFrameDifference

Source/Editor/Sequencer/Private/ToolableTimeline/Drawing/FrameRangeBubbleDrawer.h, строка 55 · prototype

```
FFrameNumber UE::Sequencer::ToolableTimeline::FFrameRangeBubbleDrawer::GetSignedFrameDifference(const TRange<FFrameNumber> & InRange) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094688)

Комментарий исходника

```
Calculates the signed frame difference between the start and end of the given frame range.

@param InRange The input frame range to compute the signed frame difference for.
@return The signed difference between the end (exclusive) and the start (inclusive) of the given range.
```

<a id="sym-1094697"></a>

## UE::Sequencer::ToolableTimeline::FFrameRangeBubbleDrawer::CalculateTextSize

Source/Editor/Sequencer/Private/ToolableTimeline/Drawing/FrameRangeBubbleDrawer.h, строка 57 · prototype

```
FVector2D UE::Sequencer::ToolableTimeline::FFrameRangeBubbleDrawer::CalculateTextSize() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094689)

<a id="sym-1094698"></a>

## UE::Sequencer::ToolableTimeline::FFrameRangeBubbleDrawer::CalculateBubbleSizeAndPosition

Source/Editor/Sequencer/Private/ToolableTimeline/Drawing/FrameRangeBubbleDrawer.h, строка 59 · prototype

```
void UE::Sequencer::ToolableTimeline::FFrameRangeBubbleDrawer::CalculateBubbleSizeAndPosition(FMouseDrawInputData & MouseDrawInput,const FVector2D & InExtraBubbleSize,FVector2D & OutBubbleSize,FVector2D & OutBubblePosition) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094690)

<a id="sym-1094699"></a>

## UE::Sequencer::ToolableTimeline::FFrameRangeBubbleDrawer::GetOffscreenIconBrush

Source/Editor/Sequencer/Private/ToolableTimeline/Drawing/FrameRangeBubbleDrawer.h, строка 62 · prototype

```
const FSlateBrush * UE::Sequencer::ToolableTimeline::FFrameRangeBubbleDrawer::GetOffscreenIconBrush() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094691)

<a id="sym-1094700"></a>

## UE::Sequencer::ToolableTimeline::Drawing::MirrorTransformY

Source/Editor/Sequencer/Private/ToolableTimeline/Drawing/ToolableTimelineDrawer.cpp, строка 21 · function

```
void UE::Sequencer::ToolableTimeline::Drawing::MirrorTransformY(FPaintGeometry & InPaintGeometry,const FGeometry & InGeometry,const bool bInMirrorLabels)
```

AST · строки 21–34

```
23 Если (bInMirrorLabels)
25   Объявляет — const FSlateRenderTransform FlipTransform( FScale2f(1.f, -1.f), FVector2f(0.f, InGeometry.GetLocalSize().Y) );
30   Вызывает InPaintGeometry.SetRenderTransform( Concatenate(FlipTransform, InPaintGeometry.GetAccumulatedRenderTransform()) )
```

<a id="sym-1094701"></a>

## UE::Sequencer::ToolableTimeline::Drawing::GetFrameAreaGeometry

Source/Editor/Sequencer/Private/ToolableTimeline/Drawing/ToolableTimelineDrawer.cpp, строка 36 · function

```
void UE::Sequencer::ToolableTimeline::Drawing::GetFrameAreaGeometry(const FMouseDrawInputData & InMouseDrawInput,const FMargin & InPadding,FVector2f & OutSize,FVector2f & OutPosition)
```

AST · строки 36–81

```
38 Объявляет — const UToolableTimelineSettings& TimelineSettings = InMouseDrawInput.Timeline->GetTimelineSettings();
40 Объявляет — const FVector2f LocalSize = InMouseDrawInput.Geometry.GetLocalSize();
41 Объявляет — const float TickSize = CalculateTickSize(InMouseDrawInput);
42 Объявляет — const float FrameHeight = LocalSize.Y - TickSize;
44 Выбор ветви — switch (TimelineSettings.Settings.LabelVerticalAlignment)
46   Ветка default
47   Ветка VAlign_Top
48     Записывает в OutSize значение FVector2f( LocalSize.X - InPadding.Left - InPadding.Right, FrameHeight - InPadding.Top - InPadding.Bottom )
52     Записывает в OutPosition значение FVector2f( InPadding.Left, TickSize + InPadding.Top )
56     Выходит из ближайшего цикла или switch — break;
58   Ветка VAlign_Bottom
59     Записывает в OutSize значение FVector2f( LocalSize.X - InPadding.Left - InPadding.Right, FrameHeight - InPadding.Top - InPadding.Bottom )
63     Записывает в OutPosition значение FVector2f( InPadding.Left, InPadding.Top )
67     Выходит из ближайшего цикла или switch — break;
69   Ветка VAlign_Fill
70   Ветка VAlign_Center
71     Записывает в OutSize значение FVector2f( LocalSize.X - InPadding.Left - InPadding.Right, LocalSize.Y - InPadding.Top - InPadding.Bottom )
75     Записывает в OutPosition значение FVector2f( InPadding.Left, InPadding.Top )
79     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1094702"></a>

## UE::Sequencer::ToolableTimeline::Drawing::CalculateTickSize

Source/Editor/Sequencer/Private/ToolableTimeline/Drawing/ToolableTimelineDrawer.cpp, строка 83 · function

```
float UE::Sequencer::ToolableTimeline::Drawing::CalculateTickSize(const FMouseDrawInputData & InMouseDrawInput)
```

AST · строки 83–100

```
85 Объявляет — const UToolableTimelineSettings& TimelineSettings = InMouseDrawInput.Timeline->GetTimelineSettings();
87 Если (TimelineSettings.Settings.LabelVerticalAlignment == VAlign_Fill)
89   Возвращает InMouseDrawInput.Geometry.GetLocalSize().Y
92 Объявляет — const float FontSize = TimelineSettings.Settings.MajorTickFontSize;
93 Объявляет — const FSlateFontInfo TickFrameFont = FCoreStyle::GetDefaultFontStyle(TEXT("Regular"), FontSize);
94 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
96 Объявляет — const float TextDrawHeight = FontMeasureService->Measure(TEXT("0"), TickFrameFont).Y;
97 Объявляет — const float OutTickSize = TextDrawHeight + (Constants::FrameLabelOffset.Y * 2.f);
99 Возвращает OutTickSize
```

<a id="sym-1094703"></a>

## UE::Sequencer::ToolableTimeline::Drawing::GetMajorLinePy

Source/Editor/Sequencer/Private/ToolableTimeline/Drawing/ToolableTimelineDrawer.cpp, строка 102 · function

```
void UE::Sequencer::ToolableTimeline::Drawing::GetMajorLinePy(const FMouseDrawInputData & InMouseDrawInput,const float InTickSize,float & OutMajorLinePy,float & OutHorizontalLineStartY)
```

AST · строки 102–127

```
104 Объявляет — const UToolableTimelineSettings& TimelineSettings = InMouseDrawInput.Timeline->GetTimelineSettings();
106 Записывает в OutMajorLinePy значение 0.f
107 Записывает в OutHorizontalLineStartY значение InTickSize
109 Выбор ветви — switch (TimelineSettings.Settings.LabelVerticalAlignment)
111   Ветка default
112   Ветка VAlign_Fill
113     Записывает в OutMajorLinePy значение 0.f
114     Выходит из ближайшего цикла или switch — break;
115   Ветка VAlign_Top
116     Записывает в OutMajorLinePy значение 0.f
117     Выходит из ближайшего цикла или switch — break;
118   Ветка VAlign_Center
119     Записывает в OutMajorLinePy значение (InMouseDrawInput.Geometry.GetLocalSize().Y - InTickSize) * .5f
120     Записывает в OutHorizontalLineStartY значение InMouseDrawInput.Geometry.GetLocalSize().Y * .5f
121     Выходит из ближайшего цикла или switch — break;
122   Ветка VAlign_Bottom
123     Записывает в OutMajorLinePy значение InMouseDrawInput.Geometry.GetLocalSize().Y - InTickSize
124     Записывает в OutHorizontalLineStartY значение OutMajorLinePy
125     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1094704"></a>

## UE::Sequencer::ToolableTimeline::Drawing::DrawBackground

Source/Editor/Sequencer/Private/ToolableTimeline/Drawing/ToolableTimelineDrawer.cpp, строка 129 · function

```
int32 UE::Sequencer::ToolableTimeline::Drawing::DrawBackground(FMouseDrawInputData & MouseDrawInput)
```

AST · строки 129–341

```
131 Объявляет — static const FSlateBrush* const WhiteBrush = FAppStyle::GetBrush(TEXT("WhiteBrush"));
133 Объявляет — const TSharedRef<FToolableTimeSliderController> TimeSliderController = MouseDrawInput.Timeline->GetTimeSliderController();
134 Объявляет — const UToolableTimelineSettings& TimelineSettings = MouseDrawInput.Timeline->GetTimelineSettings();
136 Объявляет — const double MajorTickSize = TimeSliderController->GetMajorTickDrawSize();
137 Объявляет — const FVector2f LocalSize = MouseDrawInput.Geometry.GetLocalSize();
138 Объявляет — const float FrameHeight = LocalSize.Y - MajorTickSize;
141 Объявляет — const FVector2f LabelAreaSize = LocalSize;
142 Объявляет — const FVector2f LabelAreaPosition = FVector2f(0.f, 0.f);
144 Вызывает FSlateDrawElement::MakeBox( MouseDrawInput.DrawElements, MouseDrawInput.LayerId, MouseDrawInput.Geometry.ToPaintGeometry(LabelAreaSize, FSlateLayoutTransform(LabelAreaPosition)), WhiteBrush, MouseDrawInput.DrawEffects, TimelineSettings.Settings.LabelBackgroundColor )
153 Если (TimelineSettings.Settings.LabelVerticalAlignment == VAlign_Fill || TimelineSettings.Settings.LabelVerticalAlignment == VAlign_Center)
156   Возвращает MouseDrawInput.IncrementDrawLayer().LayerId
159 Объявляет — const float PixelsPerFrame = MouseDrawInput.CalculatePixelsPerFrame();
162 Если (PixelsPerFrame >= Constants::MinPixelsPerFrameBackgroundLine)
164   Объявляет — FVector2f KeyAreaSize;
165   Объявляет — FVector2f KeyAreaPosition;
166   Вызывает GetFrameAreaGeometry(MouseDrawInput, FMargin(Constants::FrameAreaPadding), KeyAreaSize, KeyAreaPosition)
168   Объявляет — const FFrameRate DisplayRate = TimeSliderController->GetDisplayRate();
169   Объявляет — const FAnimatedRange ViewRange = TimeSliderController->GetViewRange();
170   Объявляет — const int32 GridColorBlockSize = FMath::Max(1, TimelineSettings.Settings.GridColorBlockSize);
172   Объявляет — const double ViewStartSeconds = ViewRange.GetLowerBoundValue();
173   Объявляет — const double ViewEndSeconds = ViewRange.GetUpperBoundValue();
175   Объявляет — const int32 StartFrame = FMath::FloorToInt(ViewStartSeconds * DisplayRate.AsDecimal());
176   Объявляет — const int32 EndFrame = FMath::CeilToInt(ViewEndSeconds * DisplayRate.AsDecimal());
177   Объявляет — const int32 FrameWidth = EndFrame - StartFrame;
179   Если (TimelineSettings.Settings.bUseGridColorBlocks && PixelsPerFrame > 1.0f && FrameWidth < 6000)
183     Объявляет — const int32 CurrentBlockStartFrame = FMath::FloorToInt(static_cast<double>(StartFrame) / GridColorBlockSize) * GridColorBlockSize;
186     Цикл — for (int32 CurrentFrame = CurrentBlockStartFrame; CurrentFrame < EndFrame; CurrentFrame += GridColorBlockSize)
188       Объявляет — const int32 NextBlockFrame = CurrentFrame + GridColorBlockSize;
190       Объявляет — const double BlockStartTime = CurrentFrame / DisplayRate.AsDecimal();
191       Объявляет — const double BlockEndTime = NextBlockFrame / DisplayRate.AsDecimal();
193       Объявляет — const float FrameStartPx = MouseDrawInput.RangeToScreen.InputToLocalX(BlockStartTime);
194       Объявляет — const float FrameEndPx = MouseDrawInput.RangeToScreen.InputToLocalX(BlockEndTime);
195       Объявляет — const float BlockWidthPx = FrameEndPx - FrameStartPx;
197       Если (BlockWidthPx <= 0.f)
199         Переходит к следующей итерации — continue;
202       Объявляет — FVector2f BlockSize;
203       Объявляет — FVector2f BlockPosition;
205       Выбор ветви — switch (TimelineSettings.Settings.LabelVerticalAlignment)
207         Ветка default
208         Ветка VAlign_Top
209           Записывает в BlockSize значение FVector2f(BlockWidthPx, FrameHeight - Constants::FrameAreaDoublePadding)
210           Записывает в BlockPosition значение FVector2f(FrameStartPx, MajorTickSize + Constants::FrameAreaPadding)
211           Выходит из ближайшего цикла или switch — break;
213         Ветка VAlign_Bottom
214           Записывает в BlockSize значение FVector2f(BlockWidthPx, FrameHeight - Constants::FrameAreaDoublePadding)
215           Записывает в BlockPosition значение FVector2f(FrameStartPx, Constants::FrameAreaPadding)
216           Выходит из ближайшего цикла или switch — break;
218         Ветка VAlign_Fill
219         Ветка VAlign_Center
220           Записывает в BlockSize значение FVector2f(BlockWidthPx, LocalSize.Y - Constants::FrameAreaDoublePadding)
221           Записывает в BlockPosition значение FVector2f(FrameStartPx, Constants::FrameAreaPadding)
222           Выходит из ближайшего цикла или switch — break;
225       Объявляет — const int32 BlockIndex = CurrentFrame / GridColorBlockSize;
226       Объявляет — const bool bUseAlternateColor = (BlockIndex % 2) != 0;
227       Объявляет — const FLinearColor FrameBlockColor = bUseAlternateColor ? TimelineSettings.Settings.GridBlockAlternateColor : TimelineSettings.Settings.GridBlockColor;
231       Вызывает FSlateDrawElement::MakeBox( MouseDrawInput.DrawElements, MouseDrawInput.LayerId, MouseDrawInput.Geometry.ToPaintGeometry(BlockSize, FSlateLayoutTransform(BlockPosition)), WhiteBrush, MouseDrawInput.DrawEffects, FrameBlockColor )
241   Иначе
243     Вызывает FSlateDrawElement::MakeBox( MouseDrawInput.DrawElements, MouseDrawInput.LayerId, MouseDrawInput.Geometry.ToPaintGeometry(KeyAreaSize, FSlateLayoutTransform(KeyAreaPosition)), WhiteBrush, MouseDrawInput.DrawEffects, TimelineSettings.Settings.FrameBackgroundColor )
254 Если (PixelsPerFrame < Constants::MinPixelsPerFrameBackgroundLine)
256   Возвращает MouseDrawInput.IncrementDrawLayer().LayerId
260 Объявляет — const FFrameRate DisplayRate = TimeSliderController->GetDisplayRate();
261 Объявляет — const FAnimatedRange ViewRange = TimeSliderController->GetViewRange();
263 Объявляет — const double ViewStartSeconds = ViewRange.GetLowerBoundValue();
264 Объявляет — const double ViewEndSeconds = ViewRange.GetUpperBoundValue();
266 Объявляет — const int32 StartFrame = FMath::FloorToInt(ViewStartSeconds * DisplayRate.AsDecimal());
267 Объявляет — const int32 EndFrame = FMath::CeilToInt(ViewEndSeconds * DisplayRate.AsDecimal());
269 Цикл — for (int32 CurrentFrame = StartFrame; CurrentFrame <= EndFrame; ++CurrentFrame)
271   Объявляет — const double FrameTime = CurrentFrame / DisplayRate.AsDecimal();
272   Объявляет — const float FrameLinePx = MouseDrawInput.RangeToScreen.InputToLocalX(FrameTime);
274   Объявляет — FVector2f LabelAreaLineStart;
275   Объявляет — FVector2f LabelAreaLineEnd;
276   Объявляет — FVector2f FrameAreaLineStart;
277   Объявляет — FVector2f FrameAreaLineEnd;
279   Выбор ветви — switch (TimelineSettings.Settings.LabelVerticalAlignment)
281     Ветка default
282     Ветка VAlign_Top
283       Записывает в LabelAreaLineStart значение FVector2f(FrameLinePx, 0)
284       Записывает в LabelAreaLineEnd значение FVector2f(FrameLinePx, MajorTickSize)
285       Записывает в FrameAreaLineStart значение FVector2f(FrameLinePx, MajorTickSize)
286       Записывает в FrameAreaLineEnd значение FVector2f(FrameLinePx, LocalSize.Y)
287       Выходит из ближайшего цикла или switch — break;
289     Ветка VAlign_Bottom
290       Записывает в LabelAreaLineStart значение FVector2f(FrameLinePx, FrameHeight)
291       Записывает в LabelAreaLineEnd значение FVector2f(FrameLinePx, FrameHeight + MajorTickSize)
292       Записывает в FrameAreaLineStart значение FVector2f(FrameLinePx, 0.f)
293       Записывает в FrameAreaLineEnd значение FVector2f(FrameLinePx, FrameHeight)
294       Выходит из ближайшего цикла или switch — break;
296     Ветка VAlign_Fill
297     Ветка VAlign_Center
298       Записывает в LabelAreaLineStart значение FVector2f(FrameLinePx, 0.f)
299       Записывает в LabelAreaLineEnd значение FVector2f(FrameLinePx, LocalSize.Y)
300       Записывает в FrameAreaLineStart значение FVector2f(FrameLinePx, 0.f)
301       Записывает в FrameAreaLineEnd значение FVector2f(FrameLinePx, LocalSize.Y)
302       Выходит из ближайшего цикла или switch — break;
305   Объявляет — TArray<FVector2f> LinePoints;
306   Вызывает LinePoints.SetNumUninitialized(2)
307   Записывает в LinePoints[0] значение FrameAreaLineStart
308   Записывает в LinePoints[1] значение FrameAreaLineEnd
310   Вызывает FSlateDrawElement::MakeLines( MouseDrawInput.DrawElements, MouseDrawInput.LayerId, MouseDrawInput.Geometry.ToPaintGeometry(), LinePoints, MouseDrawInput.DrawEffects, TimelineSettings.Settings.LabelBackgroundColor, /*bAntialias=*/true, /*Thickness=*/2.f )
321   Объявляет — static constexpr bool bDrawLabelAreaVerticalLines = false;
322   Если (bDrawLabelAreaVerticalLines)
324     Записывает в LinePoints[0] значение LabelAreaLineStart
325     Записывает в LinePoints[1] значение LabelAreaLineEnd
327     Вызывает FSlateDrawElement::MakeLines( MouseDrawInput.DrawElements, MouseDrawInput.LayerId, MouseDrawInput.Geometry.ToPaintGeometry(), LinePoints, MouseDrawInput.DrawEffects, TimelineSettings.Settings.FrameBackgroundColor, /*bAntialias=*/true, /*Thickness=*/2.f )
340 Возвращает MouseDrawInput.IncrementDrawLayer().LayerId
```

<a id="sym-1094705"></a>

## UE::Sequencer::ToolableTimeline::Drawing::DrawTicks

Source/Editor/Sequencer/Private/ToolableTimeline/Drawing/ToolableTimelineDrawer.cpp, строка 343 · function

```
int32 UE::Sequencer::ToolableTimeline::Drawing::DrawTicks(FMouseDrawInputData & MouseDrawInput,FSequencerTimeSliderController::FDrawTickArgs & InArgs)
```

AST · строки 343–526

```
345 Объявляет — const TSharedPtr<FSequencer> Sequencer = MouseDrawInput.Timeline->GetSequencer();
346 Если (!Sequencer.IsValid())
348   Возвращает MouseDrawInput.LayerId
351 Объявляет — const TSharedRef<FToolableTimeSliderController> TimeSliderController = MouseDrawInput.Timeline->GetTimeSliderController();
352 Объявляет — const UToolableTimelineSettings& TimelineSettings = MouseDrawInput.Timeline->GetTimelineSettings();
354 Объявляет — const FFrameRate TickResolution = TimeSliderController->GetTickResolution();
355 Объявляет — const FFrameRate DisplayRate = TimeSliderController->GetDisplayRate();
357 Объявляет — const FAnimatedRange ViewRange = TimeSliderController->GetViewRange();
358 Объявляет — const FPaintGeometry PaintGeometry = MouseDrawInput.Geometry.ToPaintGeometry();
360 Объявляет — const FFrameTime ScrubPosition = TimeSliderController->GetScrubPosition();
361 Объявляет — const float FlooredScrubPx = MouseDrawInput.RangeToScreen.InputToLocalX(ConvertFrameTime(ScrubPosition , TickResolution, DisplayRate).FloorToFrame() / DisplayRate);
363 Объявляет — const float TickSize = CalculateTickSize(MouseDrawInput);
365 Объявляет — float MajorLinePy = 0.f;
366 Объявляет — float HorizontalLineStartY = 0.f;
367 Вызывает GetMajorLinePy(MouseDrawInput, TickSize, MajorLinePy, HorizontalLineStartY)
369 Объявляет — double MajorGridStep = 0.f;
370 Объявляет — int32 MinorDivisions = 0;
371 Если (!TimeSliderController->GetGridMetrics(MouseDrawInput.Geometry, MajorGridStep, MinorDivisions))
373   Возвращает MouseDrawInput.LayerId
375 Если (InArgs.bOnlyDrawMajorTicks)
377   Записывает в MinorDivisions значение 0
380 Если (const TViewModelPtr<IClockExtension> Clock = Sequencer->GetViewModel()->GetRootSequenceModel().ImplicitCast())
382   Вызывает Clock->DrawTicks(Sequencer, MouseDrawInput.DrawElements, ViewRange, MouseDrawInput.RangeToScreen, InArgs)
385 Объявляет — const float PixelsPerFrame = MouseDrawInput.CalculatePixelsPerFrame();
386 Объявляет — const bool bNoPerFrameDrawing = PixelsPerFrame < Constants::MinPixelsPerFrameBackgroundLine;
389 Если (TimelineSettings.Settings.LabelVerticalAlignment == VAlign_Center || bNoPerFrameDrawing)
392   Объявляет — FLinearColor Color = InArgs.TickColor;
393   Записывает в Color.A значение .2f
395   Объявляет — TArray<FVector2D> HorizontalLinePoints;
396   Вызывает HorizontalLinePoints.SetNumUninitialized(2)
397   Записывает в HorizontalLinePoints[0] значение FVector2D(0.f, HorizontalLineStartY)
398   Записывает в HorizontalLinePoints[1] значение FVector2D(MouseDrawInput.Geometry.GetLocalSize().X, HorizontalLineStartY)
400   Вызывает FSlateDrawElement::MakeLines(MouseDrawInput.DrawElements, MouseDrawInput.IncrementDrawLayer().LayerId, PaintGeometry, HorizontalLinePoints, InArgs.DrawEffects, Color, /*bAntialias=*/true)
405 Объявляет — const int32 TickLayerId = MouseDrawInput.LayerId;
406 Объявляет — const double FirstMajorLine = FMath::FloorToDouble(ViewRange.GetLowerBoundValue() / MajorGridStep) * MajorGridStep;
407 Объявляет — const double LastMajorLine = FMath::CeilToDouble(ViewRange.GetUpperBoundValue() / MajorGridStep) * MajorGridStep;
409 Цикл — for (double CurrentMajorLine = FirstMajorLine; CurrentMajorLine < LastMajorLine; CurrentMajorLine += MajorGridStep)
411   Объявляет — const int32 FrameNumber = (CurrentMajorLine * TickResolution).RoundToFrame().Value;
412   Объявляет — const float MajorLinePx = MouseDrawInput.RangeToScreen.InputToLocalX(CurrentMajorLine);
415   Цикл — for (int32 Step = 1; Step < MinorDivisions; ++Step)
418     Объявляет — const float MinorTickStep = (Step * MajorGridStep) / MinorDivisions;
419     Объявляет — const float MinorLinePx = MouseDrawInput.RangeToScreen.InputToLocalX(CurrentMajorLine + MinorTickStep);
421     Объявляет — float MinorTickHeight = ((MinorDivisions % 2 == 0) && (Step % (MinorDivisions / 2)) == 0) ? 6.f : 2.f;
422     Объявляет — float MinorLinePy = MajorLinePy + TickSize;
423     Выбор ветви — switch (TimelineSettings.Settings.LabelVerticalAlignment)
425       Ветка default
426       Ветка VAlign_Fill
427         Записывает в MinorTickHeight значение MouseDrawInput.Geometry.GetLocalSize().Y
428         Записывает в MinorLinePy значение 0.f
429         Выходит из ближайшего цикла или switch — break;
430       Ветка VAlign_Top
431         Записывает в MinorLinePy значение TickSize - MinorTickHeight
432         Выходит из ближайшего цикла или switch — break;
433       Ветка VAlign_Center
434         Записывает в MinorLinePy значение (MouseDrawInput.Geometry.GetLocalSize().Y * .5f) - (MinorTickHeight * .5f)
435         Выходит из ближайшего цикла или switch — break;
436       Ветка VAlign_Bottom
437         Записывает в MinorLinePy значение MouseDrawInput.Geometry.GetLocalSize().Y - TickSize
438         Выходит из ближайшего цикла или switch — break;
441     Объявляет — TArray<FVector2D> VerticalLinePoints;
442     Вызывает VerticalLinePoints.SetNumUninitialized(2)
443     Записывает в VerticalLinePoints[0] значение FVector2D(MinorLinePx, MinorLinePy)
444     Записывает в VerticalLinePoints[1] значение FVector2D(MinorLinePx, MinorLinePy + MinorTickHeight)
447     Объявляет — FLinearColor MinorTickColor = TimelineSettings.Settings.LabelVerticalAlignment != VAlign_Fill ? InArgs.TickColor : InArgs.TickColor.CopyWithNewOpacity(.2f);
450     Вызывает FSlateDrawElement::MakeLines(MouseDrawInput.DrawElements, TickLayerId, PaintGeometry, VerticalLinePoints, MouseDrawInput.DrawEffects, MinorTickColor, /*bAntialias=*/true)
456   Объявляет — TArray<FVector2D> VerticalLinePoints;
457   Вызывает VerticalLinePoints.SetNumUninitialized(2)
458   Записывает в VerticalLinePoints[0] значение FVector2D(MajorLinePx, MajorLinePy)
459   Записывает в VerticalLinePoints[1] значение FVector2D(MajorLinePx, MajorLinePy + TickSize)
461   Вызывает FSlateDrawElement::MakeLines(MouseDrawInput.DrawElements, TickLayerId, PaintGeometry, VerticalLinePoints, MouseDrawInput.DrawEffects, InArgs.TickColor, /*bAntialias=*/true)
466   Если (!InArgs.bOnlyDrawMajorTicks && (TimeSliderController->IsScrubHandleHidden() || !FMath::IsNearlyEqual(MajorLinePx, FlooredScrubPx, 3.f)))
469     Объявляет — const FSlateFontInfo TickFrameFont = FCoreStyle::GetDefaultFontStyle(TEXT("Regular"), TimelineSettings.Settings.MajorTickFontSize);
470     Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
472     Объявляет — const FString FrameString = Utils::TickFrameToString(*Sequencer, FrameNumber, true, false);
473     Объявляет — const FVector2D TextDrawSize = FontMeasureService->Measure(FrameString, TickFrameFont);
475     Объявляет — FVector2D TextOffset = FVector2D(MajorLinePx, 0);
477     Выбор ветви — switch (TimelineSettings.Settings.LabelVerticalAlignment)
479       Ветка default
480       Ветка VAlign_Fill
481       Ветка VAlign_Top
482       Ветка VAlign_Center
483         Записывает в TextOffset.Y значение Constants::FrameLabelOffset.Y
484         Выходит из ближайшего цикла или switch — break;
485       Ветка VAlign_Bottom
486         Записывает в TextOffset.Y значение MouseDrawInput.Geometry.GetLocalSize().Y - TextDrawSize.Y - Constants::FrameLabelOffset.Y
487         Выходит из ближайшего цикла или switch — break;
490     Объявляет — const FVector2D TextPosition = TextOffset + Constants::FrameLabelOffset;
491     Объявляет — const FVector2D BoxPad(4.0, 2.0);
492     Объявляет — const FVector2D BoxSize = TextDrawSize + (BoxPad * 2.0);
493     Объявляет — const FVector2D BoxPosition = TextPosition - BoxPad;
497     Вызывает MouseDrawInput.DrawLayer(TickLayerId)
500     Если (TimelineSettings.Settings.LabelVerticalAlignment == VAlign_Fill || TimelineSettings.Settings.LabelVerticalAlignment == VAlign_Center)
503       Вызывает FSlateDrawElement::MakeBox( MouseDrawInput.DrawElements, MouseDrawInput.IncrementDrawLayer().LayerId, MouseDrawInput.Geometry.ToPaintGeometry(FVector2f(BoxSize), FSlateLayoutTransform(FVector2f(BoxPosition))), FAppStyle::GetBrush(TEXT("WhiteBrush")), MouseDrawInput.DrawEffects, FStyleColors::Background.GetSpecifiedColor().CopyWithNewOpacity(.5f) )
513     Вызывает FSlateDrawElement::MakeText( MouseDrawInput.DrawElements, MouseDrawInput.IncrementDrawLayer().LayerId, MouseDrawInput.Geometry.ToPaintGeometry(TextDrawSize,FSlateLayoutTransform(TextPosition)), FrameString, TickFrameFont, MouseDrawInput.DrawEffects, InArgs.TickTextColor )
525 Возвращает MouseDrawInput.LayerId
```

<a id="sym-1094706"></a>

## UE::Sequencer::ToolableTimeline::Drawing::DrawKeys

Source/Editor/Sequencer/Private/ToolableTimeline/Drawing/ToolableTimelineDrawer.cpp, строка 528 · function

```
int32 UE::Sequencer::ToolableTimeline::Drawing::DrawKeys(FMouseDrawInputData & MouseDrawInput,const FKeyRenderer & InKeyRenderer,TOptional<FToolableTimelineKeyViewCacheState> & InViewCache,EViewDependentCacheFlags & InOutInvalidationFlags)
```

AST · строки 528–694

```
533 Объявляет — const TSharedPtr<SToolableTimeline> TimelineWidget = MouseDrawInput.Timeline->GetWidget();
534 Если (!TimelineWidget.IsValid())
536   Возвращает MouseDrawInput.LayerId
539 Объявляет — const TSharedPtr<FSequencer> Sequencer = MouseDrawInput.Timeline->GetSequencer();
540 Если (!Sequencer.IsValid())
542   Возвращает MouseDrawInput.LayerId
545 Объявляет — const TSharedPtr<FTimeToPixelSpace> RelativeTimeToPixel = TimelineWidget->GetTimeToPixel();
546 Если (!RelativeTimeToPixel.IsValid())
548   Возвращает MouseDrawInput.LayerId
551 Объявляет — const TSharedRef<FToolableTimeSliderController> TimeSliderController = MouseDrawInput.Timeline->GetTimeSliderController();
552 Объявляет — const UToolableTimelineSettings& TimelineSettings = MouseDrawInput.Timeline->GetTimelineSettings();
555 Объявляет — FKeyRendererPaintArgs PaintArgs;
556 Записывает в PaintArgs.DrawElements значение &MouseDrawInput.DrawElements
557 Записывает в PaintArgs.DrawEffects значение MouseDrawInput.DrawEffects
558 Записывает в PaintArgs.KeyThrobValue значение SSequencerSection::GetKeySelectionThrobValue()
559 Записывает в PaintArgs.KeyStyle значение static_cast<EKeyRendererStyle>(TimelineSettings.Settings.KeyDrawStyle)
560 Записывает в PaintArgs.KeyFillColor значение TimelineSettings.Settings.KeyColor
561 Записывает в PaintArgs.HoveredKeyFillColor значение TimelineSettings.Settings.HoveredKeyColor
562 Записывает в PaintArgs.KeySelectionFillColor значение TimelineSettings.Settings.KeySelectionColor
563 Записывает в PaintArgs.PartialKeyFillColor значение TimelineSettings.Settings.PartialKeyColor
564 Записывает в PaintArgs.PartialKeySelectionFillColor значение TimelineSettings.Settings.PartialKeySelectionColor
565 Записывает в PaintArgs.bBlendHoveredKeyColorWithBaseKeyColor значение true
567 Объявляет — const FVector2D LocalSize = MouseDrawInput.Geometry.GetLocalSize();
568 Объявляет — const FVector2D TopLeft = MouseDrawInput.Geometry.AbsoluteToLocal(MouseDrawInput.CullingRect.GetTopLeft());
569 Объявляет — const FVector2D BottomRight = MouseDrawInput.Geometry.AbsoluteToLocal(MouseDrawInput.CullingRect.GetBottomRight());
571 Объявляет — const TRange<FFrameTime> VisibleRange = TRange<FFrameTime>( RelativeTimeToPixel->PixelToFrame(TopLeft.X), RelativeTimeToPixel->PixelToFrame(BottomRight.X) );
576 Объявляет — FToolableTimelineKeyViewCacheState NewCachedState(VisibleRange, *Sequencer.Get());
577 Записывает в NewCachedState.NonLinearTransform значение RelativeTimeToPixel->NonLinearTransform
579 Объявляет — FKeyBatchParameters Params(*RelativeTimeToPixel);
580 Записывает в Params.VisibleRange значение VisibleRange
581 Записывает в Params.ValidPlayRangeMin значение NewCachedState.ValidPlayRangeMin
582 Записывает в Params.ValidPlayRangeMax значение NewCachedState.ValidPlayRangeMax
583 Записывает в Params.bShowKeyBars значение false
584 Записывает в Params.bShowCurve значение false
585 Записывает в Params.bCollapseChildren значение true
586 Записывает в Params.bUpdateViewIndependentData значение false
588 Объявляет — FToolableTimelineKeyRenderer DefaultKeyRendererInterface(MouseDrawInput.Timeline->GetKeySelection());
589 Записывает в Params.ClientInterface значение &DefaultKeyRendererInterface
591 Объявляет — const double TickSize = TimeSliderController->GetMajorTickDrawSize();
592 Объявляет — const double KeyHeight = LocalSize.Y - TickSize;
594 Если (PaintArgs.KeyStyle == EKeyRendererStyle::Line)
596   Выбор ветви — switch (TimelineSettings.Settings.LabelVerticalAlignment)
598     Ветка VAlign_Fill
599       Записывает в Params.KeySizePx значение FVector2D(0.0, LocalSize.Y)
600       Записывает в PaintArgs.KeyOffset значение FVector2D(0.0, 0.0)
601       Выходит из ближайшего цикла или switch — break;
602     Ветка default
603     Ветка VAlign_Top
604       Записывает в Params.KeySizePx значение FVector2D(0.0, KeyHeight)
605       Записывает в PaintArgs.KeyOffset значение FVector2D(0.0, LocalSize.Y - Params.KeySizePx.Y)
606       Выходит из ближайшего цикла или switch — break;
607     Ветка VAlign_Center
608       Записывает в Params.KeySizePx значение FVector2D(0.0, TickSize)
609       Записывает в PaintArgs.KeyOffset значение FVector2D(0.0, KeyHeight * 0.5)
610       Выходит из ближайшего цикла или switch — break;
611     Ветка VAlign_Bottom
612       Записывает в Params.KeySizePx значение FVector2D(0.0, KeyHeight)
613       Записывает в PaintArgs.KeyOffset значение FVector2D(0.0, 0.0)
614       Выходит из ближайшего цикла или switch — break;
617   Записывает в NewCachedState.KeySizePx значение Params.KeySizePx
619 Иначе
619   Если (PaintArgs.KeyStyle == EKeyRendererStyle::FrameBlock)
621     Объявляет — static constexpr double BlockPadding = 1.0;
622     Объявляет — static constexpr double BlockPadding2x = BlockPadding * 2.0;
624     Объявляет — const FFrameRate DisplayRate = TimeSliderController->GetDisplayRate();
625     Объявляет — const TRange<double> ViewRange = TimeSliderController->GetViewRange();
627     Объявляет — const double SecondsPerFrame = 1.0 / DisplayRate.AsDecimal();
628     Объявляет — const double ViewSizeSeconds = ViewRange.GetUpperBoundValue() - ViewRange.GetLowerBoundValue();
630     Объявляет — const double LocalWidthPx = FMath::Max(1.0, LocalSize.X);
631     Объявляет — const double PixelsPerSecond = ViewSizeSeconds > 0.0 ? (LocalWidthPx / ViewSizeSeconds) : 1.0;
633     Объявляет — const double BlockWidthPx = FMath::RoundToDouble(SecondsPerFrame * PixelsPerSecond);
634     Объявляет — const double FinalBlockWidthPx = FMath::Max(BlockWidthPx - BlockPadding2x, 1.0);
636     Выбор ветви — switch (TimelineSettings.Settings.LabelVerticalAlignment)
638       Ветка default
639       Ветка VAlign_Fill
640       Ветка VAlign_Center
641         Записывает в Params.KeySizePx значение FVector2D(FinalBlockWidthPx, LocalSize.Y - BlockPadding2x)
642         Записывает в PaintArgs.KeyOffset значение FVector2D(BlockPadding, BlockPadding)
643         Выходит из ближайшего цикла или switch — break;
644       Ветка VAlign_Top
645         Записывает в Params.KeySizePx значение FVector2D(FinalBlockWidthPx, KeyHeight - BlockPadding2x)
646         Записывает в PaintArgs.KeyOffset значение FVector2D(BlockPadding, TickSize + BlockPadding)
647         Выходит из ближайшего цикла или switch — break;
648       Ветка VAlign_Bottom
649         Записывает в Params.KeySizePx значение FVector2D(FinalBlockWidthPx, KeyHeight - BlockPadding2x)
650         Записывает в PaintArgs.KeyOffset значение FVector2D(BlockPadding, BlockPadding)
651         Выходит из ближайшего цикла или switch — break;
654     Записывает в NewCachedState.KeySizePx значение Params.KeySizePx
656   Иначе
658     Записывает в Params.KeySizePx значение SequencerSectionConstants::KeySize
659     Записывает в NewCachedState.KeySizePx значение Params.KeySizePx
661     Выбор ветви — switch (TimelineSettings.Settings.LabelVerticalAlignment)
663       Ветка VAlign_Fill
664         Выходит из ближайшего цикла или switch — break;
665       Ветка default
666       Ветка VAlign_Top
667         Записывает в PaintArgs.KeyOffset значение FVector2D(0.0, TickSize * 0.5)
668         Выходит из ближайшего цикла или switch — break;
669       Ветка VAlign_Center
670         Выходит из ближайшего цикла или switch — break;
671       Ветка VAlign_Bottom
672         Записывает в PaintArgs.KeyOffset значение FVector2D(0.0, TickSize * -0.5)
673         Выходит из ближайшего цикла или switch — break;
677 Записывает в Params.CacheState значение InViewCache.IsSet() ? NewCachedState.CompareTo(InViewCache.GetValue()) : EViewDependentCacheFlags::All
681 Если (InOutInvalidationFlags != EViewDependentCacheFlags::None)
683   Обновляет Params.CacheState операцией |= с InOutInvalidationFlags
684   Записывает в InOutInvalidationFlags значение EViewDependentCacheFlags::None
687 Вызывает InKeyRenderer.Update(Params, MouseDrawInput.Geometry)
688 Записывает в MouseDrawInput.LayerId значение InKeyRenderer.Draw(Params , MouseDrawInput.Geometry, MouseDrawInput.CullingRect, PaintArgs, MouseDrawInput.LayerId)
691 Записывает в InViewCache значение NewCachedState
693 Возвращает MouseDrawInput.IncrementDrawLayer().LayerId
```

<a id="sym-1094707"></a>

## UE::Sequencer::ToolableTimeline::Drawing::DrawScrubHandle

Source/Editor/Sequencer/Private/ToolableTimeline/Drawing/ToolableTimelineDrawer.cpp, строка 696 · function

```
int32 UE::Sequencer::ToolableTimeline::Drawing::DrawScrubHandle(FMouseDrawInputData & MouseDrawInput)
```

AST · строки 696–1017

```
698 Объявляет — const TSharedPtr<FSequencer> Sequencer = MouseDrawInput.Timeline->GetSequencer();
699 Если (!Sequencer.IsValid())
701   Возвращает MouseDrawInput.LayerId
704 Объявляет — const USequencerSettings* const SequencerSettings = Sequencer->GetSequencerSettings();
705 Если (!SequencerSettings)
707   Возвращает MouseDrawInput.LayerId
710 Объявляет — const TSharedPtr<FSequencerEditorViewModel> SequencerViewModel = Sequencer->GetViewModel();
711 Если (!SequencerViewModel.IsValid())
713   Возвращает MouseDrawInput.LayerId
716 Объявляет — const TViewModelPtr<FSequenceModel> RootSequenceModel = SequencerViewModel->GetRootSequenceModel();
717 Если (!RootSequenceModel.IsValid())
719   Возвращает MouseDrawInput.LayerId
722 Объявляет — const TSharedRef<FToolableTimeSliderController> TimeSliderController = MouseDrawInput.Timeline->GetTimeSliderController();
723 Объявляет — const UToolableTimelineSettings& TimelineSettings = MouseDrawInput.Timeline->GetTimelineSettings();
724 Объявляет — const FFrameRate TickResolution = TimeSliderController->GetTickResolution();
725 Объявляет — const FTimeSliderArgs& TimeSliderArgs = TimeSliderController->GetTimeSliderArgs();
727 Объявляет — const FQualifiedFrameTime ScrubPosition = FQualifiedFrameTime(TimeSliderArgs.ScrubPosition.Get(), TickResolution);
728 Объявляет — const FFrameNumber ScrubFrame = ScrubPosition.Time.GetFrame();
729 Объявляет — const FSequencerTimeSliderController::FScrubberMetrics ScrubMetrics = TimeSliderController->GetScrubPixelMetrics(ScrubPosition, MouseDrawInput.RangeToScreen);
732 Объявляет — const float HandleStart = ScrubMetrics.HandleRangePx.GetLowerBoundValue();
733 Объявляет — const float HandleEnd = ScrubMetrics.HandleRangePx.GetUpperBoundValue();
735 Объявляет — const FTimeWarpTrackExtension* const TimeWarpExtension = RootSequenceModel->GetSharedData()->CastDynamic<FTimeWarpTrackExtension>();
736 Объявляет — const FTimeWarpTrackModel* const ActiveTimeWarpTrack = TimeWarpExtension ? TimeWarpExtension->GetActiveTimeWarpTrack() : nullptr;
739 Объявляет — const bool bIsEvaluating = TimeSliderController->IsEvaluating();
740 Объявляет — const bool bIsWarped = SequencerSettings->GetTimeWarpDisplayMode() == ESequencerTimeWarpDisplay::WarpedTime && ActiveTimeWarpTrack != nullptr;
742 Объявляет — const bool bIsNonEvaluatingOrWarped = !bIsEvaluating || bIsWarped;
745 Объявляет — FLinearColor ScrubFrameOverlayColor = TimelineSettings.Settings.ScrubFrameOverlayColor;
746 Если (!bIsEvaluating)
748   Записывает в ScrubFrameOverlayColor значение TimelineSettings.Settings.NonEvaluatingScrubColor
750 Иначе
750   Если (bIsWarped)
752     Записывает в ScrubFrameOverlayColor значение TimelineSettings.Settings.TimeWarpedScrubColor
756 Объявляет — FLinearColor ScrubColorToDraw = TimelineSettings.Settings.ScrubColor;
757 Если (!bIsEvaluating)
759   Записывает в ScrubColorToDraw значение TimelineSettings.Settings.NonEvaluatingScrubColor
761 Иначе
761   Если (bIsWarped)
763     Записывает в ScrubColorToDraw значение TimelineSettings.Settings.TimeWarpedScrubColor
767 Объявляет — const TArray<FMovieSceneSequenceID> ParentChain = TimeSliderArgs.ScrubPositionParentChain.Get();
768 Объявляет — const bool bValidScrubPosition = TimeSliderArgs.ScrubPositionParent.Get() != MovieSceneSequenceID::Invalid && ParentChain.Contains(TimeSliderArgs.ScrubPositionParent.Get()) && TimeSliderArgs.ScrubPositionParent.Get() != Sequencer->GetFocusedTemplateID() && TimeSliderArgs.ScrubPositionText.IsSet();
773 Объявляет — FLinearColor ScrubTextColorToDraw = TimelineSettings.Settings.ScrubTextColor;
774 Если (!bIsEvaluating)
776   Записывает в ScrubTextColorToDraw значение TimelineSettings.Settings.NonEvaluatingScrubTextColor
778 Иначе
778   Если (bIsWarped)
780     Записывает в ScrubTextColorToDraw значение TimelineSettings.Settings.TimeWarpedScrubTextColor
784 Объявляет — const FSlateBrush* const Brush = ScrubMetrics.Style == ESequencerScrubberStyle::Vanilla ? FAppStyle::GetBrush(TEXT("Sequencer.Timeline.ScrubHandle")) : FAppStyle::GetBrush(TEXT("Sequencer.Timeline.FrameBlockScrubHandle"));
788 Объявляет — FPaintGeometry ScrubHandleGeometry = MouseDrawInput.Geometry.ToPaintGeometry( FVector2f(HandleEnd - HandleStart, MouseDrawInput.Geometry.GetLocalSize().Y), FSlateLayoutTransform(FVector2f(HandleStart, 0.f)) );
792 Вызывает MirrorTransformY(ScrubHandleGeometry, MouseDrawInput.Geometry, MouseDrawInput.bMirrorLabels)
794 Вызывает FSlateDrawElement::MakeBox( MouseDrawInput.DrawElements, MouseDrawInput.LayerId, ScrubHandleGeometry, Brush, MouseDrawInput.DrawEffects, ScrubFrameOverlayColor.CopyWithNewOpacity(TimelineSettings.Settings.ScrubFrameOverlayColor.A) )
804 Объявляет — const float HandleWidth = HandleEnd - HandleStart;
805 Объявляет — const float ScrubHandleHeight = MouseDrawInput.Geometry.GetLocalSize().Y;
807 Вызывает FSlateDrawElement::MakeBox( MouseDrawInput.DrawElements, MouseDrawInput.LayerId, MouseDrawInput.Geometry.ToPaintGeometry( FVector2f(HandleWidth, 2.f), FSlateLayoutTransform(FVector2f(HandleStart, 0.f)) ), FAppStyle::GetBrush(TEXT("WhiteBrush")), MouseDrawInput.DrawEffects, ScrubColorToDraw )
819 Вызывает FSlateDrawElement::MakeBox( MouseDrawInput.DrawElements, MouseDrawInput.LayerId, MouseDrawInput.Geometry.ToPaintGeometry( FVector2f(HandleWidth, 2.f), FSlateLayoutTransform(FVector2f(HandleStart, ScrubHandleHeight - 2.f)) ), FAppStyle::GetBrush(TEXT("WhiteBrush")), MouseDrawInput.DrawEffects, ScrubColorToDraw )
832 Если (!SequencerSettings->GetForceWholeFrames())
834   Объявляет — const float ScrubPixelX = MouseDrawInput.RangeToScreen.InputToLocalX(ScrubPosition.AsSeconds());
836   Вызывает FSlateDrawElement::MakeBox( MouseDrawInput.DrawElements, MouseDrawInput.LayerId, MouseDrawInput.Geometry.ToPaintGeometry( FVector2f(2.f, ScrubHandleHeight), FSlateLayoutTransform(FVector2f(ScrubPixelX - 1.f, 0.f)) ), FAppStyle::GetBrush(TEXT("WhiteBrush")), MouseDrawInput.DrawEffects, ScrubColorToDraw )
849 Объявляет — const FName FontStyleName = TimelineSettings.Settings.ScrubTextBold ? TEXT("Bold") : TEXT("Regular");
850 Объявляет — const FSlateFontInfo TickFrameFont = FCoreStyle::GetDefaultFontStyle(FontStyleName, TimelineSettings.Settings.ScrubFontSize);
852 Объявляет — auto MeasureText = [&TickFrameFont](const FStringView& InText) -> FVector2D { const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService(); return FontMeasureService->Measure(InText, TickFrameFont); };
858 Объявляет — auto GetLocalFrameString = [&Sequencer, &ScrubFrame]() -> FString { return Utils::TickFrameToString(*Sequencer, ScrubFrame.Value, /*bInRemoveLeadingZeros=*/true, false); };
863 Объявляет — auto GetParentFrameString = [&Sequencer, &TimeSliderArgs, bValidScrubPosition]() -> FString { if (!bValidScrubPosition) { return FString(); } const FString TickFrameString = Utils::CleanTickFrameString(*Sequencer , TimeSliderArgs.ScrubPositionText.Get(), /*bInRemoveLeadingZeros=*/true, false); return FString::Printf(TEXT("%s :"), *TickFrameString); };
874 Объявляет — auto DrawFrameText = [&MouseDrawInput, &TickFrameFont, &ScrubTextColorToDraw]( const FVector2D& InTextOffset, int32 InLayerId, const FString& InParentFrameString, const FVector2D& InParentTextSize, const FVector2D& InSpaceTextSize, const FString& InLocalFrameString, const FVector2D& InLocalTextSize) { FVector2D TextOffset = InTextOffset; if (!InParentFrameString.IsEmpty()) { FSlateDrawElement::MakeText( MouseDrawInput.DrawElements, InLayerId, MouseDrawInput.Geometry.ToPaintGeometry(InParentTextSize, FSlateLayoutTransform(TextOffset)), InParentFrameString, TickFrameFont, MouseDrawInput.DrawEffects, FLinearColor::Yellow ); TextOffset.X += InParentTextSize.X + InSpaceTextSize.X; } FSlateDrawElement::MakeText( MouseDrawInput.DrawElements, InLayerId, MouseDrawInput.Geometry.ToPaintGeometry(InLocalTextSize, FSlateLayoutTransform(TextOffset)), InLocalFrameString, TickFrameFont, MouseDrawInput.DrawEffects, ScrubTextColorToDraw ); };
911 Объявляет — const FString LocalFrameString = GetLocalFrameString();
912 Объявляет — const FString ParentFrameString = GetParentFrameString();
913 Объявляет — const FVector2D LocalTextSize = MeasureText(LocalFrameString);
914 Объявляет — const FVector2D ParentTextSize = ParentFrameString.IsEmpty() ? FVector2D::ZeroVector : MeasureText(ParentFrameString);
915 Объявляет — const FVector2D SpaceTextSize = ParentFrameString.IsEmpty() ? FVector2D::ZeroVector : MeasureText(TEXT(" "));
916 Объявляет — const FVector2D TextSize = ParentFrameString.IsEmpty() ? LocalTextSize : FVector2D(ParentTextSize.X + SpaceTextSize.X + LocalTextSize.X, FMath::Max(ParentTextSize.Y, LocalTextSize.Y));
921 Выбор ветви — switch (TimelineSettings.Settings.ScrubHeadStyle)
923   Ветка default
924   Ветка EToolableTimelineScrubHeadStyle::NewCenteredBlock
927     Объявляет — const float HandleCenter = (HandleStart + HandleEnd) * 0.5f;
928     Объявляет — const float TickSize = CalculateTickSize(MouseDrawInput);
929     Объявляет — FVector2D NormalTextOffset = FVector2D::ZeroVector;
931     Записывает в NormalTextOffset.X значение HandleCenter - (TextSize.X * 0.5f)
933     Выбор ветви — switch (TimelineSettings.Settings.LabelVerticalAlignment)
935       Ветка default
936       Ветка VAlign_Fill
937       Ветка VAlign_Center
938         Записывает в NormalTextOffset.Y значение MouseDrawInput.Geometry.GetLocalSize().Y - TextSize.Y - Constants::ScrubTextPad.Y
939         Выходит из ближайшего цикла или switch — break;
940       Ветка VAlign_Top
941         Записывает в NormalTextOffset.Y значение Constants::FrameLabelOffset.Y
942         Выходит из ближайшего цикла или switch — break;
943       Ветка VAlign_Bottom
944         Записывает в NormalTextOffset.Y значение MouseDrawInput.Geometry.GetLocalSize().Y - TickSize
945         Выходит из ближайшего цикла или switch — break;
949     Объявляет — const FVector2D BoxPadding(4.0, 2.0);
950     Объявляет — const FVector2D BoxSize = TextSize + (BoxPadding * 2.0);
951     Объявляет — const FVector2D BoxPosition = NormalTextOffset - BoxPadding;
953     Вызывает FSlateDrawElement::MakeBox( MouseDrawInput.DrawElements, MouseDrawInput.IncrementDrawLayer().LayerId, MouseDrawInput.Geometry.ToPaintGeometry(BoxSize, FSlateLayoutTransform(BoxPosition)), FAppStyle::GetBrush(TEXT("WhiteBrush")), MouseDrawInput.DrawEffects, ScrubColorToDraw )
962     Вызывает DrawFrameText(NormalTextOffset, MouseDrawInput.IncrementDrawLayer().LayerId, ParentFrameString, ParentTextSize, SpaceTextSize, LocalFrameString, LocalTextSize)
964     Выходит из ближайшего цикла или switch — break;
966   Ветка EToolableTimelineScrubHeadStyle::FrameBubble
968     Объявляет — const TRange<FFrameNumber> ScrubRange = TRange<FFrameNumber>{ ScrubFrame, ScrubFrame };
970     Объявляет — FDrawFrameNumberBubbleArgs DrawArgs;
971     Записывает в DrawArgs.LabelAlignment значение TimelineSettings.Settings.LabelVerticalAlignment
972     Записывает в DrawArgs.BubbleFontSize значение TimelineSettings.Settings.ScrubFontSize
973     Записывает в DrawArgs.BubblePadding значение FMargin(5.f, 2.f)
974     Записывает в DrawArgs.BubbleColor значение ScrubColorToDraw
975     Записывает в DrawArgs.BubbleTextColor значение ScrubTextColorToDraw
976     Записывает в DrawArgs.bPreventLeadingZeros значение true
977     Записывает в DrawArgs.bTryKeepOnScreen значение true
978     Записывает в DrawArgs.bAlignToWholeFrame значение TimelineSettings.Settings.bDrawWholeFrameScrubber
980     Объявляет — FFrameRangeBubbleDrawer FrameBubbleDrawer(DrawArgs);
981     Записывает в MouseDrawInput.LayerId значение FrameBubbleDrawer.Draw(ScrubRange, MouseDrawInput.IncrementDrawLayer())
983     Выходит из ближайшего цикла или switch — break;
985   Ветка EToolableTimelineScrubHeadStyle::OldTextOnly
988     Объявляет — const double DistanceFromRight = MouseDrawInput.Geometry.GetLocalSize().X - HandleEnd;
989     Объявляет — const double TextSizePlusPad = (TextSize.X + 14.0) - Constants::ScrubTextPad.X;
990     Объявляет — const bool bDrawLeftInsteadOfRight = DistanceFromRight < TextSizePlusPad;
992     Объявляет — FVector2D NormalTextOffset = FVector2D::ZeroVector;
994     Записывает в NormalTextOffset.X значение bDrawLeftInsteadOfRight ? HandleStart - TextSize.X - Constants::ScrubTextPad.X : HandleEnd + Constants::ScrubTextPad.X
998     Выбор ветви — switch (TimelineSettings.Settings.LabelVerticalAlignment)
1000       Ветка default
1001       Ветка VAlign_Fill
1002       Ветка VAlign_Top
1003       Ветка VAlign_Center
1004         Записывает в NormalTextOffset.Y значение MouseDrawInput.Geometry.GetLocalSize().Y - TextSize.Y - Constants::ScrubTextPad.Y
1005         Выходит из ближайшего цикла или switch — break;
1006       Ветка VAlign_Bottom
1007         Записывает в NormalTextOffset.Y значение Constants::ScrubTextPad.Y
1008         Выходит из ближайшего цикла или switch — break;
1011     Вызывает DrawFrameText(NormalTextOffset, MouseDrawInput.IncrementDrawLayer().LayerId, ParentFrameString, ParentTextSize, SpaceTextSize, LocalFrameString, LocalTextSize)
1013     Выходит из ближайшего цикла или switch — break;
1016 Возвращает MouseDrawInput.LayerId
```

<a id="sym-1094708"></a>

## UE::Sequencer::ToolableTimeline::Drawing::DrawScrubHandle::__anon0cbea9f10102

Source/Editor/Sequencer/Private/ToolableTimeline/Drawing/ToolableTimelineDrawer.cpp, строка 853 · function

```
FVector2D UE::Sequencer::ToolableTimeline::Drawing::DrawScrubHandle::__anon0cbea9f10102(const FStringView& InText)
```

Лямбда AST · строки 853–856

```
852 Захват лямбды — [&TickFrameFont]
854 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
855 Возвращает FontMeasureService->Measure(InText, TickFrameFont)
```

<a id="sym-1094709"></a>

## UE::Sequencer::ToolableTimeline::Drawing::DrawScrubHandle::__anon0cbea9f10202

Source/Editor/Sequencer/Private/ToolableTimeline/Drawing/ToolableTimelineDrawer.cpp, строка 859 · function

```
FString UE::Sequencer::ToolableTimeline::Drawing::DrawScrubHandle::__anon0cbea9f10202()
```

Лямбда AST · строки 859–861

```
858 Захват лямбды — [&Sequencer, &ScrubFrame]
860 Возвращает Utils::TickFrameToString(*Sequencer, ScrubFrame.Value, /*bInRemoveLeadingZeros=*/true, false)
```

<a id="sym-1094710"></a>

## UE::Sequencer::ToolableTimeline::Drawing::DrawScrubHandle::__anon0cbea9f10302

Source/Editor/Sequencer/Private/ToolableTimeline/Drawing/ToolableTimelineDrawer.cpp, строка 864 · function

```
FString UE::Sequencer::ToolableTimeline::Drawing::DrawScrubHandle::__anon0cbea9f10302()
```

Лямбда AST · строки 864–872

```
863 Захват лямбды — [&Sequencer, &TimeSliderArgs, bValidScrubPosition]
865 Если (!bValidScrubPosition)
867   Возвращает FString()
869 Объявляет — const FString TickFrameString = Utils::CleanTickFrameString(*Sequencer , TimeSliderArgs.ScrubPositionText.Get(), /*bInRemoveLeadingZeros=*/true, false);
871 Возвращает FString::Printf(TEXT("%s :"), *TickFrameString)
```

<a id="sym-1094711"></a>

## UE::Sequencer::ToolableTimeline::Drawing::DrawScrubHandle::__anon0cbea9f10402

Source/Editor/Sequencer/Private/ToolableTimeline/Drawing/ToolableTimelineDrawer.cpp, строка 882 · function

```
UE::Sequencer::ToolableTimeline::Drawing::DrawScrubHandle::__anon0cbea9f10402( const FVector2D& InTextOffset, int32 InLayerId, const FString& InParentFrameString, const FVector2D& InParentTextSize, const FVector2D& InSpaceTextSize, const FString& InLocalFrameString, const FVector2D& InLocalTextSize)
```

Лямбда AST · строки 882–909

```
874 Захват лямбды — [&MouseDrawInput, &TickFrameFont, &ScrubTextColorToDraw]
883 Объявляет — FVector2D TextOffset = InTextOffset;
885 Если (!InParentFrameString.IsEmpty())
887   Вызывает FSlateDrawElement::MakeText( MouseDrawInput.DrawElements, InLayerId, MouseDrawInput.Geometry.ToPaintGeometry(InParentTextSize, FSlateLayoutTransform(TextOffset)), InParentFrameString, TickFrameFont, MouseDrawInput.DrawEffects, FLinearColor::Yellow )
897   Обновляет TextOffset.X операцией += с InParentTextSize.X + InSpaceTextSize.X
900 Вызывает FSlateDrawElement::MakeText( MouseDrawInput.DrawElements, InLayerId, MouseDrawInput.Geometry.ToPaintGeometry(InLocalTextSize, FSlateLayoutTransform(TextOffset)), InLocalFrameString, TickFrameFont, MouseDrawInput.DrawEffects, ScrubTextColorToDraw )
```

<a id="sym-1094712"></a>

## UE::Sequencer::ToolableTimeline::Drawing::DrawDragRangeIndicator

Source/Editor/Sequencer/Private/ToolableTimeline/Drawing/ToolableTimelineDrawer.cpp, строка 1019 · function

```
int32 UE::Sequencer::ToolableTimeline::Drawing::DrawDragRangeIndicator(FMouseDrawInputData & MouseDrawInput)
```

AST · строки 1019–1194

```
1021 Объявляет — const TSharedPtr<FSequencer> Sequencer = MouseDrawInput.Timeline->GetSequencer();
1022 Если (!Sequencer.IsValid())
1024   Возвращает MouseDrawInput.LayerId
1027 Объявляет — const USequencerSettings* const SequencerSettings = Sequencer->GetSequencerSettings();
1028 Если (!SequencerSettings)
1030   Возвращает MouseDrawInput.LayerId
1033 Объявляет — const TSharedRef<FToolableTimeSliderController> TimeSliderController = MouseDrawInput.Timeline->GetTimeSliderController();
1034 Объявляет — const TSharedPtr<FToolableTimelineBaseTool> ActiveTool = TimeSliderController->GetActiveTool();
1036 Объявляет — bool bDrawToolIndicator = false;
1037 Объявляет — const bool bDrawControllerIndicator = TimeSliderController->IsDragging() && FSlateApplication::Get().GetModifierKeys().IsAltDown();
1038 Объявляет — bool bDrawIndicator = false;
1040 Если (ActiveTool.IsValid())
1042   Записывает в bDrawToolIndicator значение ActiveTool.IsValid() && ActiveTool->IsDragging() && ActiveTool->ShouldShowDragRangeIndicator()
1045   Записывает в bDrawIndicator значение bDrawToolIndicator || bDrawControllerIndicator
1047 Иначе
1049   Записывает в bDrawIndicator значение bDrawControllerIndicator
1052 Если (!bDrawIndicator)
1054   Возвращает MouseDrawInput.LayerId
1057 Объявляет — const UToolableTimelineSettings& TimelineSettings = MouseDrawInput.Timeline->GetTimelineSettings();
1058 Объявляет — const FMouseInputData MouseInput = MouseDrawInput.ToMouseInputData();
1060 Объявляет — const FFrameRate TickResolution = TimeSliderController->GetTickResolution();
1061 Объявляет — const FFrameRate DisplayRate = TimeSliderController->GetDisplayRate();
1064 Объявляет — FFrameTime StartTickTime;
1065 Объявляет — FFrameTime EndTickTime;
1067 Объявляет — const TRange<FFrameTime> DragIndicatorTickRange = ActiveTool.IsValid() ? ActiveTool->GetDragIndicatorTickRange(MouseInput) : TRange<FFrameTime>();
1069 Если (bDrawToolIndicator && DragIndicatorTickRange.GetLowerBound().IsClosed() && DragIndicatorTickRange.GetUpperBound().IsClosed())
1073   Записывает в StartTickTime значение DragIndicatorTickRange.GetLowerBoundValue()
1074   Записывает в EndTickTime значение DragIndicatorTickRange.GetUpperBoundValue()
1076 Иначе
1078   Объявляет — const TOptional<FToolableTimelineScrubDragOperation>& ScrubDragOperation = TimeSliderController->GetScrubDragOperation();
1080   Записывает в StartTickTime значение ScrubDragOperation.IsSet() ? ScrubDragOperation->GetInitialTickTime() : TimeSliderController->ComputeMouseFrameTime(MouseInput, /*bInCheckSnapping=*/false)
1084   Записывает в EndTickTime значение TimeSliderController->ComputeMouseFrameTime(MouseInput, /*bInCheckSnapping=*/false)
1087 Объявляет — const FFrameNumber StartDisplayFrame = FFrameRate::TransformTime(StartTickTime, TickResolution, DisplayRate).FloorToFrame();
1088 Объявляет — const FFrameNumber EndDisplayFrame = FFrameRate::TransformTime(EndTickTime, TickResolution, DisplayRate).FloorToFrame();
1090 Объявляет — const FFrameNumber MinDisplayFrame = FMath::Min(StartDisplayFrame, EndDisplayFrame);
1091 Объявляет — const FFrameNumber MaxDisplayFrame = FMath::Max(StartDisplayFrame, EndDisplayFrame);
1092 Объявляет — const FFrameNumber MaxDisplayFrameExclusive = MaxDisplayFrame + 1;
1094 Объявляет — const FFrameTime MinTickTime = FFrameRate::TransformTime(FFrameTime(MinDisplayFrame), DisplayRate, TickResolution);
1095 Объявляет — const FFrameTime MaxExclusiveTickTime = FFrameRate::TransformTime(FFrameTime(MaxDisplayFrameExclusive), DisplayRate, TickResolution);
1097 Объявляет — const double IndicatorStartPx = MouseDrawInput.RangeToScreen.InputToLocalX(MinTickTime / TickResolution);
1098 Объявляет — const double IndicatorEndPx = MouseDrawInput.RangeToScreen.InputToLocalX(MaxExclusiveTickTime / TickResolution);
1101 Объявляет — auto DrawVerticalLine = [&TimelineSettings, &MouseDrawInput](const double& InLocationX) { TArray<FVector2f> LinePoints; LinePoints.SetNumUninitialized(2); LinePoints[0] = FVector2f(InLocationX, 0.f); LinePoints[1] = FVector2f(InLocationX, MouseDrawInput.Geometry.GetLocalSize().Y); FSlateDrawElement::MakeDashedLines( MouseDrawInput.DrawElements, MouseDrawInput.LayerId, MouseDrawInput.Geometry.ToPaintGeometry(), MoveTemp(LinePoints), MouseDrawInput.DrawEffects, TimelineSettings.Settings.DragRangeIndicatorLineColor, 1.f, 5.f ); };
1120 Вызывает DrawVerticalLine(IndicatorStartPx)
1121 Вызывает DrawVerticalLine(IndicatorEndPx)
1124 Объявляет — auto DrawHorizontalLine = [&TimelineSettings, &MouseDrawInput, &IndicatorStartPx, &IndicatorEndPx](const double& InLocationY) { TArray<FVector2f> LinePoints; LinePoints.SetNumUninitialized(2); LinePoints[0] = FVector2f(IndicatorStartPx, InLocationY); LinePoints[1] = FVector2f(IndicatorEndPx, InLocationY); FSlateDrawElement::MakeDashedLines( MouseDrawInput.DrawElements, MouseDrawInput.LayerId, MouseDrawInput.Geometry.ToPaintGeometry(), MoveTemp(LinePoints), MouseDrawInput.DrawEffects, TimelineSettings.Settings.DragRangeIndicatorLineColor, 1.f, 10.f ); };
1143 Объявляет — const float GeometryHeight = MouseDrawInput.Geometry.GetLocalSize().Y;
1144 Если (GeometryHeight > 0.f)
1146   Вызывает DrawHorizontalLine(1.f)
1147   Вызывает DrawHorizontalLine(GeometryHeight)
1151 Объявляет — FDrawFrameNumberBubbleArgs DrawArgs;
1152 Записывает в DrawArgs.bTryKeepOnScreen значение false
1153 Записывает в DrawArgs.bShowFrameOffsetInsteadOfRange значение true
1154 Записывает в DrawArgs.BubbleTextColor значение FStyleColors::Black.GetSpecifiedColor()
1155 Записывает в DrawArgs.BubbleColor значение FLinearColor(0.4f, 0.4f, 0.4f, 1.0f)
1156 Записывает в DrawArgs.BubbleFontSize значение 6.5f
1157 Записывает в DrawArgs.BubbleBorderColor значение FLinearColor::Black
1158 Записывает в DrawArgs.bPreventLeadingZeros значение true
1159 Записывает в DrawArgs.bAlignToWholeFrame значение SequencerSettings->GetForceWholeFrames()
1161 Выбор ветви — switch (TimelineSettings.Settings.LabelVerticalAlignment)
1163   Ветка default
1164   Ветка VAlign_Fill
1165   Ветка VAlign_Top
1166   Ветка VAlign_Center
1167     Записывает в DrawArgs.LabelAlignment значение VAlign_Bottom
1168     Выходит из ближайшего цикла или switch — break;
1169   Ветка VAlign_Bottom
1170     Записывает в DrawArgs.LabelAlignment значение VAlign_Top
1171     Выходит из ближайшего цикла или switch — break;
1174 Объявляет — FFrameNumber StartBubbleTick;
1175 Объявляет — FFrameNumber EndBubbleTick;
1177 Если (EndDisplayFrame >= StartDisplayFrame)
1179   Записывает в StartBubbleTick значение FFrameRate::TransformTime(FFrameTime(StartDisplayFrame), DisplayRate, TickResolution).FloorToFrame()
1180   Записывает в EndBubbleTick значение FFrameRate::TransformTime(FFrameTime(EndDisplayFrame + 1), DisplayRate, TickResolution).CeilToFrame()
1182 Иначе
1184   Записывает в StartBubbleTick значение FFrameRate::TransformTime(FFrameTime(StartDisplayFrame + 1), DisplayRate, TickResolution).CeilToFrame()
1185   Записывает в EndBubbleTick значение FFrameRate::TransformTime(FFrameTime(EndDisplayFrame), DisplayRate, TickResolution).FloorToFrame()
1188 Объявляет — const TRange<FFrameNumber> BubbleScrubRange(StartBubbleTick, EndBubbleTick);
1190 Объявляет — FFrameRangeBubbleDrawer FrameBubbleDrawer(DrawArgs);
1191 Вызывает FrameBubbleDrawer.Draw(BubbleScrubRange, MouseDrawInput)
1193 Возвращает MouseDrawInput.IncrementDrawLayer().LayerId
```

<a id="sym-1094713"></a>

## UE::Sequencer::ToolableTimeline::Drawing::DrawDragRangeIndicator::__anon0cbea9f10502

Source/Editor/Sequencer/Private/ToolableTimeline/Drawing/ToolableTimelineDrawer.cpp, строка 1102 · function

```
UE::Sequencer::ToolableTimeline::Drawing::DrawDragRangeIndicator::__anon0cbea9f10502(const double& InLocationX)
```

Лямбда AST · строки 1102–1118

```
1101 Захват лямбды — [&TimelineSettings, &MouseDrawInput]
1103 Объявляет — TArray<FVector2f> LinePoints;
1104 Вызывает LinePoints.SetNumUninitialized(2)
1105 Записывает в LinePoints[0] значение FVector2f(InLocationX, 0.f)
1106 Записывает в LinePoints[1] значение FVector2f(InLocationX, MouseDrawInput.Geometry.GetLocalSize().Y)
1108 Вызывает FSlateDrawElement::MakeDashedLines( MouseDrawInput.DrawElements, MouseDrawInput.LayerId, MouseDrawInput.Geometry.ToPaintGeometry(), MoveTemp(LinePoints), MouseDrawInput.DrawEffects, TimelineSettings.Settings.DragRangeIndicatorLineColor, 1.f, 5.f )
```

<a id="sym-1094714"></a>

## UE::Sequencer::ToolableTimeline::Drawing::DrawDragRangeIndicator::__anon0cbea9f10602

Source/Editor/Sequencer/Private/ToolableTimeline/Drawing/ToolableTimelineDrawer.cpp, строка 1125 · function

```
UE::Sequencer::ToolableTimeline::Drawing::DrawDragRangeIndicator::__anon0cbea9f10602(const double& InLocationY)
```

Лямбда AST · строки 1125–1141

```
1124 Захват лямбды — [&TimelineSettings, &MouseDrawInput, &IndicatorStartPx, &IndicatorEndPx]
1126 Объявляет — TArray<FVector2f> LinePoints;
1127 Вызывает LinePoints.SetNumUninitialized(2)
1128 Записывает в LinePoints[0] значение FVector2f(IndicatorStartPx, InLocationY)
1129 Записывает в LinePoints[1] значение FVector2f(IndicatorEndPx, InLocationY)
1131 Вызывает FSlateDrawElement::MakeDashedLines( MouseDrawInput.DrawElements, MouseDrawInput.LayerId, MouseDrawInput.Geometry.ToPaintGeometry(), MoveTemp(LinePoints), MouseDrawInput.DrawEffects, TimelineSettings.Settings.DragRangeIndicatorLineColor, 1.f, 10.f )
```

<a id="sym-1094715"></a>

## UE::Sequencer::ToolableTimeline::Drawing::DrawAreaViewScrubPosition

Source/Editor/Sequencer/Private/ToolableTimeline/Drawing/ToolableTimelineDrawer.cpp, строка 1196 · function

```
int32 UE::Sequencer::ToolableTimeline::Drawing::DrawAreaViewScrubPosition(FMouseDrawInputData & MouseDrawInput,const bool bInDisplayScrubPosition)
```

AST · строки 1196–1404

```
1198 Объявляет — const TSharedPtr<FSequencer> Sequencer = MouseDrawInput.Timeline->GetSequencer();
1199 Если (!Sequencer.IsValid())
1201   Возвращает MouseDrawInput.LayerId
1204 Объявляет — const USequencerSettings* const SequencerSettings = Sequencer->GetSequencerSettings();
1205 Если (!SequencerSettings)
1207   Возвращает MouseDrawInput.LayerId
1210 Объявляет — static const FSlateBrush* const ScrubFillBrush = FAppStyle::GetBrush(TEXT("Sequencer.Timeline.ScrubFill"));
1212 Объявляет — const TSharedRef<FToolableTimeSliderController> TimeSliderController = MouseDrawInput.Timeline->GetTimeSliderController();
1213 Объявляет — const FFrameRate TickResolution = TimeSliderController->GetTickResolution();
1214 Объявляет — const UToolableTimelineSettings& TimelineSettings = MouseDrawInput.Timeline->GetTimelineSettings();
1215 Объявляет — const FTimeSliderArgs& TimeSliderArgs = TimeSliderController->GetTimeSliderArgs();
1217 Объявляет — const FTimeWarpTrackExtension* const TimeWarpExtension = Sequencer->GetViewModel()->GetRootSequenceModel()->GetSharedData()->CastDynamic<FTimeWarpTrackExtension>();
1218 Объявляет — const FTimeWarpTrackModel* const ActiveTimeWarpTrack = TimeWarpExtension ? TimeWarpExtension->GetActiveTimeWarpTrack() : nullptr;
1220 Объявляет — const FLinearColor TimeWarpColor = FStyleColors::AccentOrange.GetSpecifiedColor();
1223 Если (!ActiveTimeWarpTrack || SequencerSettings->GetTimeWarpDisplayMode() != ESequencerTimeWarpDisplay::Both)
1226   Объявляет — const bool bIsWarped = (SequencerSettings->GetTimeWarpDisplayMode() == ESequencerTimeWarpDisplay::WarpedTime && ActiveTimeWarpTrack != nullptr);
1228   Объявляет — const FLinearColor ScrubColor = bIsWarped ? TimeWarpColor : TimelineSettings.Settings.ScrubFrameOverlayColor;
1230   Объявляет — const FQualifiedFrameTime ScrubPosition = FQualifiedFrameTime(TimeSliderArgs.ScrubPosition.Get(), TickResolution);
1231   Объявляет — const FSequencerTimeSliderController::FScrubberMetrics ScrubMetrics = TimeSliderController->GetScrubPixelMetrics(ScrubPosition, MouseDrawInput.RangeToScreen);
1234   Если (ScrubMetrics.bDrawExtents)
1236     Вызывает FSlateDrawElement::MakeBox( MouseDrawInput.DrawElements, MouseDrawInput.IncrementDrawLayer().LayerId, MouseDrawInput.Geometry.ToPaintGeometry( FVector2f(ScrubMetrics.FrameExtentsPx.Size<float>(), MouseDrawInput.Geometry.GetLocalSize().Y), FSlateLayoutTransform(FVector2f(ScrubMetrics.FrameExtentsPx.GetLowerBoundValue(), 0.f)) ), ScrubFillBrush, MouseDrawInput.DrawEffects, ScrubColor.CopyWithNewOpacity(0.5f) )
1249   Если (bInDisplayScrubPosition)
1251     Объявляет — const float ScrubPixelX = MouseDrawInput.RangeToScreen.InputToLocalX(ScrubPosition.AsSeconds());
1253     Объявляет — TArray<FVector2f> LinePoints;
1254     Вызывает LinePoints.SetNumUninitialized(2)
1255     Записывает в LinePoints[0] значение FVector2f(ScrubPixelX, 0.f)
1256     Записывает в LinePoints[1] значение FVector2f(ScrubPixelX, MouseDrawInput.Geometry.GetLocalSize().Y)
1259     Вызывает FSlateDrawElement::MakeLines( MouseDrawInput.DrawElements, MouseDrawInput.IncrementDrawLayer().LayerId, MouseDrawInput.Geometry.ToPaintGeometry(), LinePoints, MouseDrawInput.DrawEffects, ScrubColor, false )
1270 Иначе
1274   Объявляет — const FVirtualGeometry Geometry = ActiveTimeWarpTrack->GetVirtualGeometry();
1275   Объявляет — const float UnwarpedScrubVerticalClip = Sequencer->GetUnderlyingSequencerWidget()->GetPinnedTreeView()->VirtualToPhysical(Geometry.GetTop() + Geometry.GetNestedHeight());
1277   Объявляет — const FQualifiedFrameTime UnwarpedScrubPosition = Sequencer->GetUnwarpedLocalTime();
1278   Объявляет — const FQualifiedFrameTime WarpedScrubPosition = Sequencer->GetLocalTime();
1279   Объявляет — const FSequencerTimeSliderController::FScrubberMetrics UnwarpedScrubMetrics = TimeSliderController->GetScrubPixelMetrics(UnwarpedScrubPosition, MouseDrawInput.RangeToScreen);
1281   Объявляет — const FSequencerTimeSliderController::FScrubberMetrics WarpedScrubMetrics = TimeSliderController->GetScrubPixelMetrics(WarpedScrubPosition, MouseDrawInput.RangeToScreen);
1284   Если (UnwarpedScrubMetrics.bDrawExtents)
1287     Вызывает FSlateDrawElement::MakeBox( MouseDrawInput.DrawElements, MouseDrawInput.IncrementDrawLayer().LayerId, MouseDrawInput.Geometry.ToPaintGeometry( FVector2f(UnwarpedScrubMetrics.FrameExtentsPx.Size<float>(), UnwarpedScrubVerticalClip - 1.f), FSlateLayoutTransform(FVector2f(UnwarpedScrubMetrics.FrameExtentsPx.GetLowerBoundValue(), 0.f)) ), ScrubFillBrush, MouseDrawInput.DrawEffects, FLinearColor::White.CopyWithNewOpacity(.5f) )
1300     Вызывает FSlateDrawElement::MakeBox( MouseDrawInput.DrawElements, MouseDrawInput.LayerId, MouseDrawInput.Geometry.ToPaintGeometry( FVector2f(WarpedScrubMetrics.FrameExtentsPx.Size<float>(), MouseDrawInput.Geometry.GetLocalSize().Y - UnwarpedScrubVerticalClip), FSlateLayoutTransform(FVector2f(WarpedScrubMetrics.FrameExtentsPx.GetLowerBoundValue(), UnwarpedScrubVerticalClip)) ), ScrubFillBrush, MouseDrawInput.DrawEffects, TimeWarpColor.CopyWithNewOpacity(.75f) )
1313   Если (bInDisplayScrubPosition)
1315     Объявляет — const float UnwarpedScrubPixelX = MouseDrawInput.RangeToScreen.InputToLocalX(UnwarpedScrubPosition.AsSeconds());
1316     Объявляет — const float WarpedScrubPixelX = MouseDrawInput.RangeToScreen.InputToLocalX(WarpedScrubPosition.AsSeconds());
1317     Объявляет — const float OriginPixelX = MouseDrawInput.RangeToScreen.InputToLocalX(0.f);
1319     Объявляет — TArray<FVector2f> LinePoints;
1320     Вызывает LinePoints.SetNumUninitialized(2)
1321     Записывает в LinePoints[0] значение FVector2f(UnwarpedScrubPixelX, 0.f)
1322     Записывает в LinePoints[1] значение FVector2f(UnwarpedScrubPixelX, UnwarpedScrubVerticalClip - 1.f)
1325     Вызывает FSlateDrawElement::MakeLines( MouseDrawInput.DrawElements, MouseDrawInput.IncrementDrawLayer().LayerId, MouseDrawInput.Geometry.ToPaintGeometry(), LinePoints, MouseDrawInput.DrawEffects, FLinearColor(1.f, 1.f, 1.f, .5f), false )
1335     Записывает в LinePoints[0] значение FVector2f(WarpedScrubPixelX, UnwarpedScrubVerticalClip)
1336     Записывает в LinePoints[1] значение FVector2f(WarpedScrubPixelX, MouseDrawInput.Geometry.GetLocalSize().Y)
1339     Вызывает FSlateDrawElement::MakeLines( MouseDrawInput.DrawElements, MouseDrawInput.LayerId, MouseDrawInput.Geometry.ToPaintGeometry(), LinePoints, MouseDrawInput.DrawEffects, TimeWarpColor, false )
1350     Объявляет — const IConsoleVariable* const CVarShowTimeWarpScrubberLink = IConsoleManager::Get().FindConsoleVariable(TEXT("Sequencer.ShowTimeWarpScrubberLink"));
1351     Если (CVarShowTimeWarpScrubberLink && CVarShowTimeWarpScrubberLink->GetBool())
1353       Объявляет — const float StartLine = WarpedScrubPixelX < UnwarpedScrubPixelX ? WarpedScrubPixelX : UnwarpedScrubPixelX;
1354       Объявляет — const float EndLine = WarpedScrubPixelX < UnwarpedScrubPixelX ? UnwarpedScrubPixelX : WarpedScrubPixelX;
1355       Объявляет — const float HalfPos = (EndLine + StartLine) * .5f;
1358       Записывает в LinePoints[0] значение FVector2f(StartLine, UnwarpedScrubVerticalClip - 1.f)
1359       Записывает в LinePoints[1] значение FVector2f(FMath::Max(HalfPos - 10.f, StartLine), UnwarpedScrubVerticalClip - 1.f)
1361       Вызывает FSlateDrawElement::MakeDashedLines( MouseDrawInput.DrawElements, MouseDrawInput.IncrementDrawLayer().LayerId, MouseDrawInput.Geometry.ToPaintGeometry(), CopyTemp(LinePoints), MouseDrawInput.DrawEffects, FColor(212, 147, 20), 2.f, 5.f, StartLine - OriginPixelX )
1373       Записывает в LinePoints[0] значение FVector2f(FMath::Min(HalfPos + 10.f, EndLine), UnwarpedScrubVerticalClip - 1.f)
1374       Записывает в LinePoints[1] значение FVector2f(EndLine, UnwarpedScrubVerticalClip - 1.f)
1376       Вызывает FSlateDrawElement::MakeDashedLines( MouseDrawInput.DrawElements, MouseDrawInput.LayerId, MouseDrawInput.Geometry.ToPaintGeometry(), CopyTemp(LinePoints), MouseDrawInput.DrawEffects, FColor(212, 147, 20), 2.f, 5.f, StartLine - OriginPixelX )
1388       Вызывает FSlateDrawElement::MakeBox( MouseDrawInput.DrawElements, MouseDrawInput.LayerId, MouseDrawInput.Geometry.ToPaintGeometry( FVector2f(12.f, 12.f), FSlateLayoutTransform(FVector2f(HalfPos - 6.f, UnwarpedScrubVerticalClip - 6.f)) ), FAppStyle::GetBrush(TEXT("Sequencer.Tracks.TimeWarp")), MouseDrawInput.DrawEffects, TimeWarpColor.CopyWithNewOpacity(.75f) )
1403 Возвращает MouseDrawInput.IncrementDrawLayer().LayerId
```

<a id="sym-1094716"></a>

## UE::Sequencer::ToolableTimeline::Drawing::MirrorTransformY

Source/Editor/Sequencer/Private/ToolableTimeline/Drawing/ToolableTimelineDrawer.h, строка 37 · prototype

```
void UE::Sequencer::ToolableTimeline::Drawing::MirrorTransformY(FPaintGeometry & InPaintGeometry,const FGeometry & InGeometry,const bool bInMirrorLabels)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094700)

<a id="sym-1094717"></a>

## UE::Sequencer::ToolableTimeline::Drawing::GetFrameAreaGeometry

Source/Editor/Sequencer/Private/ToolableTimeline/Drawing/ToolableTimelineDrawer.h, строка 39 · prototype

```
void UE::Sequencer::ToolableTimeline::Drawing::GetFrameAreaGeometry(const FMouseDrawInputData & InMouseDrawInput,const FMargin & InPadding,FVector2f & OutSize,FVector2f & OutPosition)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094701)

<a id="sym-1094718"></a>

## UE::Sequencer::ToolableTimeline::Drawing::CalculateTickSize

Source/Editor/Sequencer/Private/ToolableTimeline/Drawing/ToolableTimelineDrawer.h, строка 41 · prototype

```
float UE::Sequencer::ToolableTimeline::Drawing::CalculateTickSize(const FMouseDrawInputData & InMouseDrawInput)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094702)

<a id="sym-1094719"></a>

## UE::Sequencer::ToolableTimeline::Drawing::GetMajorLinePy

Source/Editor/Sequencer/Private/ToolableTimeline/Drawing/ToolableTimelineDrawer.h, строка 43 · prototype

```
void UE::Sequencer::ToolableTimeline::Drawing::GetMajorLinePy(const FMouseDrawInputData & InMouseDrawInput,const float InTickSize,float & OutMajorLinePy,float & OutHorizontalLineStartY)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094703)

<a id="sym-1094720"></a>

## UE::Sequencer::ToolableTimeline::Drawing::DrawBackground

Source/Editor/Sequencer/Private/ToolableTimeline/Drawing/ToolableTimelineDrawer.h, строка 45 · prototype

```
int32 UE::Sequencer::ToolableTimeline::Drawing::DrawBackground(FMouseDrawInputData & MouseDrawInput)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094704)

<a id="sym-1094721"></a>

## UE::Sequencer::ToolableTimeline::Drawing::DrawTicks

Source/Editor/Sequencer/Private/ToolableTimeline/Drawing/ToolableTimelineDrawer.h, строка 47 · prototype

```
int32 UE::Sequencer::ToolableTimeline::Drawing::DrawTicks(FMouseDrawInputData & MouseDrawInput,FSequencerTimeSliderController::FDrawTickArgs & InArgs)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094705)

<a id="sym-1094722"></a>

## UE::Sequencer::ToolableTimeline::Drawing::DrawKeys

Source/Editor/Sequencer/Private/ToolableTimeline/Drawing/ToolableTimelineDrawer.h, строка 49 · prototype

```
int32 UE::Sequencer::ToolableTimeline::Drawing::DrawKeys(FMouseDrawInputData & MouseDrawInput,const FKeyRenderer & InKeyRenderer,TOptional<FToolableTimelineKeyViewCacheState> & InViewCache,EViewDependentCacheFlags & InOutInvalidationFlags)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094706)

<a id="sym-1094723"></a>

## UE::Sequencer::ToolableTimeline::Drawing::DrawScrubHandle

Source/Editor/Sequencer/Private/ToolableTimeline/Drawing/ToolableTimelineDrawer.h, строка 54 · prototype

```
int32 UE::Sequencer::ToolableTimeline::Drawing::DrawScrubHandle(FMouseDrawInputData & MouseDrawInput)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094707)

<a id="sym-1094724"></a>

## UE::Sequencer::ToolableTimeline::Drawing::DrawDragRangeIndicator

Source/Editor/Sequencer/Private/ToolableTimeline/Drawing/ToolableTimelineDrawer.h, строка 56 · prototype

```
int32 UE::Sequencer::ToolableTimeline::Drawing::DrawDragRangeIndicator(FMouseDrawInputData & MouseDrawInput)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094712)

<a id="sym-1094725"></a>

## UE::Sequencer::ToolableTimeline::Drawing::DrawAreaViewScrubPosition

Source/Editor/Sequencer/Private/ToolableTimeline/Drawing/ToolableTimelineDrawer.h, строка 58 · prototype

```
int32 UE::Sequencer::ToolableTimeline::Drawing::DrawAreaViewScrubPosition(FMouseDrawInputData & MouseDrawInput,const bool bInDisplayScrubPosition)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094715)

<a id="sym-1094726"></a>

## UE::Sequencer::ToolableTimeline::KeyContextMenu::FCurveInterpolationMenuExtension::FCurveInterpolationMenuExtension

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineKeyContextMenu.cpp, строка 30 · function

```
UE::Sequencer::ToolableTimeline::KeyContextMenu::FCurveInterpolationMenuExtension::FCurveInterpolationMenuExtension(const TWeakPtr<FSequencer> & InWeakSequencer)
```

AST · строки 30–33

```
31 Инициализирует — : WeakSequencer(InWeakSequencer)
32 Пустое тело функции.
```

<a id="sym-1094727"></a>

## UE::Sequencer::ToolableTimeline::KeyContextMenu::FCurveInterpolationMenuExtension::HasAnyChannels

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineKeyContextMenu.cpp, строка 35 · function

```
bool UE::Sequencer::ToolableTimeline::KeyContextMenu::FCurveInterpolationMenuExtension::HasAnyChannels() const
```

AST · строки 35–38

```
37 Возвращает FloatChannels.Num() > 0 || DoubleChannels.Num() > 0 || TimeWarpChannels.Num() > 0
```

<a id="sym-1094728"></a>

## UE::Sequencer::ToolableTimeline::KeyContextMenu::FCurveInterpolationMenuExtension::ExtendMenu

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineKeyContextMenu.cpp, строка 45 · function

```
void UE::Sequencer::ToolableTimeline::KeyContextMenu::FCurveInterpolationMenuExtension::ExtendMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 45–160

```
47 Объявляет — const TSharedRef<FCurveInterpolationMenuExtension> SharedThis = AsShared();
49 Вызывает MenuBuilder.BeginSection(TEXT("SequencerInterpolation"), LOCTEXT("KeyInterpolationMenu", "Key Interpolation"))
51 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SetKeyInterpolationSmartAuto", "Cubic (Smart Auto)"), LOCTEXT("SetKeyInterpolationSmartAutoTooltip", "Set key interpolation to smart auto"), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Sequencer.IconKeySmartAuto")), FUIAction( FExecuteAction::CreateLambda([SharedThis] { SharedThis->SetInterpTangentMode(RCIM_Cubic, RCTM_SmartAuto); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([SharedThis] { return SharedThis->IsInterpTangentModeSelected(RCIM_Cubic, RCTM_SmartAuto); })), NAME_None, EUserInterfaceActionType::ToggleButton )
69 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SetKeyInterpolationAuto", "Cubic (Auto)"), LOCTEXT("SetKeyInterpolationAutoTooltip", "Set key interpolation to auto"), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Sequencer.IconKeyAuto")), FUIAction( FExecuteAction::CreateLambda([SharedThis] { SharedThis->SetInterpTangentMode(RCIM_Cubic, RCTM_Auto); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([SharedThis] { return SharedThis->IsInterpTangentModeSelected(RCIM_Cubic, RCTM_Auto); })), NAME_None, EUserInterfaceActionType::ToggleButton )
87 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SetKeyInterpolationUser", "Cubic (User)"), LOCTEXT("SetKeyInterpolationUserTooltip", "Set key interpolation to user"), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Sequencer.IconKeyUser")), FUIAction( FExecuteAction::CreateLambda([SharedThis] { SharedThis->SetInterpTangentMode(RCIM_Cubic, RCTM_User); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([SharedThis] { return SharedThis->IsInterpTangentModeSelected(RCIM_Cubic, RCTM_User); })), NAME_None, EUserInterfaceActionType::ToggleButton )
105 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SetKeyInterpolationBreak", "Cubic (Break)"), LOCTEXT("SetKeyInterpolationBreakTooltip", "Set key interpolation to break"), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Sequencer.IconKeyBreak")), FUIAction( FExecuteAction::CreateLambda([SharedThis] { SharedThis->SetInterpTangentMode(RCIM_Cubic, RCTM_Break); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([SharedThis] { return SharedThis->IsInterpTangentModeSelected(RCIM_Cubic, RCTM_Break); })), NAME_None, EUserInterfaceActionType::ToggleButton )
123 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SetKeyInterpolationLinear", "Linear"), LOCTEXT("SetKeyInterpolationLinearTooltip", "Set key interpolation to linear"), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Sequencer.IconKeyLinear")), FUIAction( FExecuteAction::CreateLambda([SharedThis] { SharedThis->SetInterpTangentMode(RCIM_Linear, RCTM_Auto); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([SharedThis] { return SharedThis->IsInterpTangentModeSelected(RCIM_Linear, RCTM_Auto); })), NAME_None, EUserInterfaceActionType::ToggleButton )
141 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SetKeyInterpolationConstant", "Constant"), LOCTEXT("SetKeyInterpolationConstantTooltip", "Set key interpolation to constant"), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Sequencer.IconKeyConstant")), FUIAction( FExecuteAction::CreateLambda([SharedThis] { SharedThis->SetInterpTangentMode(RCIM_Constant, RCTM_Auto); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([SharedThis] { return SharedThis->IsInterpTangentModeSelected(RCIM_Constant, RCTM_Auto); })), NAME_None, EUserInterfaceActionType::ToggleButton )
159 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1094729"></a>

## UE::Sequencer::ToolableTimeline::KeyContextMenu::FCurveInterpolationMenuExtension::ExtendMenu::__anon0c8e2c8b0102

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineKeyContextMenu.cpp, строка 57 · function

```
UE::Sequencer::ToolableTimeline::KeyContextMenu::FCurveInterpolationMenuExtension::ExtendMenu::__anon0c8e2c8b0102
```

Лямбда AST · строки 57–59

```
56 Захват лямбды — [SharedThis]
58 Вызывает SharedThis->SetInterpTangentMode(RCIM_Cubic, RCTM_SmartAuto)
```

<a id="sym-1094730"></a>

## UE::Sequencer::ToolableTimeline::KeyContextMenu::FCurveInterpolationMenuExtension::ExtendMenu::__anon0c8e2c8b0202

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineKeyContextMenu.cpp, строка 62 · function

```
UE::Sequencer::ToolableTimeline::KeyContextMenu::FCurveInterpolationMenuExtension::ExtendMenu::__anon0c8e2c8b0202
```

Лямбда AST · строки 62–64

```
61 Захват лямбды — [SharedThis]
63 Возвращает SharedThis->IsInterpTangentModeSelected(RCIM_Cubic, RCTM_SmartAuto)
```

<a id="sym-1094731"></a>

## UE::Sequencer::ToolableTimeline::KeyContextMenu::FCurveInterpolationMenuExtension::ExtendMenu::__anon0c8e2c8b0302

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineKeyContextMenu.cpp, строка 75 · function

```
UE::Sequencer::ToolableTimeline::KeyContextMenu::FCurveInterpolationMenuExtension::ExtendMenu::__anon0c8e2c8b0302
```

Лямбда AST · строки 75–77

```
74 Захват лямбды — [SharedThis]
76 Вызывает SharedThis->SetInterpTangentMode(RCIM_Cubic, RCTM_Auto)
```

<a id="sym-1094732"></a>

## UE::Sequencer::ToolableTimeline::KeyContextMenu::FCurveInterpolationMenuExtension::ExtendMenu::__anon0c8e2c8b0402

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineKeyContextMenu.cpp, строка 80 · function

```
UE::Sequencer::ToolableTimeline::KeyContextMenu::FCurveInterpolationMenuExtension::ExtendMenu::__anon0c8e2c8b0402
```

Лямбда AST · строки 80–82

```
79 Захват лямбды — [SharedThis]
81 Возвращает SharedThis->IsInterpTangentModeSelected(RCIM_Cubic, RCTM_Auto)
```

<a id="sym-1094733"></a>

## UE::Sequencer::ToolableTimeline::KeyContextMenu::FCurveInterpolationMenuExtension::ExtendMenu::__anon0c8e2c8b0502

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineKeyContextMenu.cpp, строка 93 · function

```
UE::Sequencer::ToolableTimeline::KeyContextMenu::FCurveInterpolationMenuExtension::ExtendMenu::__anon0c8e2c8b0502
```

Лямбда AST · строки 93–95

```
92 Захват лямбды — [SharedThis]
94 Вызывает SharedThis->SetInterpTangentMode(RCIM_Cubic, RCTM_User)
```

<a id="sym-1094734"></a>

## UE::Sequencer::ToolableTimeline::KeyContextMenu::FCurveInterpolationMenuExtension::ExtendMenu::__anon0c8e2c8b0602

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineKeyContextMenu.cpp, строка 98 · function

```
UE::Sequencer::ToolableTimeline::KeyContextMenu::FCurveInterpolationMenuExtension::ExtendMenu::__anon0c8e2c8b0602
```

Лямбда AST · строки 98–100

```
97 Захват лямбды — [SharedThis]
99 Возвращает SharedThis->IsInterpTangentModeSelected(RCIM_Cubic, RCTM_User)
```

<a id="sym-1094735"></a>

## UE::Sequencer::ToolableTimeline::KeyContextMenu::FCurveInterpolationMenuExtension::ExtendMenu::__anon0c8e2c8b0702

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineKeyContextMenu.cpp, строка 111 · function

```
UE::Sequencer::ToolableTimeline::KeyContextMenu::FCurveInterpolationMenuExtension::ExtendMenu::__anon0c8e2c8b0702
```

Лямбда AST · строки 111–113

```
110 Захват лямбды — [SharedThis]
112 Вызывает SharedThis->SetInterpTangentMode(RCIM_Cubic, RCTM_Break)
```

<a id="sym-1094736"></a>

## UE::Sequencer::ToolableTimeline::KeyContextMenu::FCurveInterpolationMenuExtension::ExtendMenu::__anon0c8e2c8b0802

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineKeyContextMenu.cpp, строка 116 · function

```
UE::Sequencer::ToolableTimeline::KeyContextMenu::FCurveInterpolationMenuExtension::ExtendMenu::__anon0c8e2c8b0802
```

Лямбда AST · строки 116–118

```
115 Захват лямбды — [SharedThis]
117 Возвращает SharedThis->IsInterpTangentModeSelected(RCIM_Cubic, RCTM_Break)
```

<a id="sym-1094737"></a>

## UE::Sequencer::ToolableTimeline::KeyContextMenu::FCurveInterpolationMenuExtension::ExtendMenu::__anon0c8e2c8b0902

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineKeyContextMenu.cpp, строка 129 · function

```
UE::Sequencer::ToolableTimeline::KeyContextMenu::FCurveInterpolationMenuExtension::ExtendMenu::__anon0c8e2c8b0902
```

Лямбда AST · строки 129–131

```
128 Захват лямбды — [SharedThis]
130 Вызывает SharedThis->SetInterpTangentMode(RCIM_Linear, RCTM_Auto)
```

<a id="sym-1094738"></a>

## UE::Sequencer::ToolableTimeline::KeyContextMenu::FCurveInterpolationMenuExtension::ExtendMenu::__anon0c8e2c8b0a02

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineKeyContextMenu.cpp, строка 134 · function

```
UE::Sequencer::ToolableTimeline::KeyContextMenu::FCurveInterpolationMenuExtension::ExtendMenu::__anon0c8e2c8b0a02
```

Лямбда AST · строки 134–136

```
133 Захват лямбды — [SharedThis]
135 Возвращает SharedThis->IsInterpTangentModeSelected(RCIM_Linear, RCTM_Auto)
```

<a id="sym-1094739"></a>

## UE::Sequencer::ToolableTimeline::KeyContextMenu::FCurveInterpolationMenuExtension::ExtendMenu::__anon0c8e2c8b0b02

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineKeyContextMenu.cpp, строка 147 · function

```
UE::Sequencer::ToolableTimeline::KeyContextMenu::FCurveInterpolationMenuExtension::ExtendMenu::__anon0c8e2c8b0b02
```

Лямбда AST · строки 147–149

```
146 Захват лямбды — [SharedThis]
148 Вызывает SharedThis->SetInterpTangentMode(RCIM_Constant, RCTM_Auto)
```

<a id="sym-1094740"></a>

## UE::Sequencer::ToolableTimeline::KeyContextMenu::FCurveInterpolationMenuExtension::ExtendMenu::__anon0c8e2c8b0c02

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineKeyContextMenu.cpp, строка 152 · function

```
UE::Sequencer::ToolableTimeline::KeyContextMenu::FCurveInterpolationMenuExtension::ExtendMenu::__anon0c8e2c8b0c02
```

Лямбда AST · строки 152–154

```
151 Захват лямбды — [SharedThis]
153 Возвращает SharedThis->IsInterpTangentModeSelected(RCIM_Constant, RCTM_Auto)
```

<a id="sym-1094741"></a>

## UE::Sequencer::ToolableTimeline::KeyContextMenu::FCurveInterpolationMenuExtension::IsInterpTangentModeSelectedForChannels

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineKeyContextMenu.cpp, строка 163 · function

```
bool UE::Sequencer::ToolableTimeline::KeyContextMenu::FCurveInterpolationMenuExtension::IsInterpTangentModeSelectedForChannels(const TArray<FExtendKeyMenuParams> & InChannels,const ERichCurveInterpMode InterpMode,const ERichCurveTangentMode TangentMode)
```

AST · строки 163–190

```
166 Перебор — for (const FExtendKeyMenuParams& Channel : InChannels)
168   Объявляет — ChannelType* const ChannelPtr = Channel.Channel.Cast<ChannelType>().Get();
169   Если (!ChannelPtr)
171     Переходит к следующей итерации — continue;
174   Объявляет — auto ChannelData = ChannelPtr->GetData();
175   Объявляет — auto Values = ChannelData.GetValues();
177   Перебор — for (const FKeyHandle Handle : Channel.Handles)
179     Объявляет — const int32 KeyIndex = ChannelData.GetIndex(Handle);
180     Если (KeyIndex == INDEX_NONE || Values[KeyIndex].InterpMode != InterpMode || Values[KeyIndex].TangentMode != TangentMode)
184       Возвращает false
189 Возвращает true
```

<a id="sym-1094742"></a>

## UE::Sequencer::ToolableTimeline::KeyContextMenu::FCurveInterpolationMenuExtension::IsInterpTangentModeSelected

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineKeyContextMenu.cpp, строка 192 · function

```
bool UE::Sequencer::ToolableTimeline::KeyContextMenu::FCurveInterpolationMenuExtension::IsInterpTangentModeSelected(ERichCurveInterpMode InterpMode,ERichCurveTangentMode TangentMode) const
```

AST · строки 192–197

```
194 Возвращает IsInterpTangentModeSelectedForChannels<FMovieSceneFloatChannel>(FloatChannels, InterpMode, TangentMode) && IsInterpTangentModeSelectedForChannels<FMovieSceneDoubleChannel>(DoubleChannels, InterpMode, TangentMode) && IsInterpTangentModeSelectedForChannels<FMovieSceneTimeWarpChannel>(TimeWarpChannels, InterpMode, TangentMode)
```

<a id="sym-1094743"></a>

## UE::Sequencer::ToolableTimeline::KeyContextMenu::FCurveInterpolationMenuExtension::SetInterpTangentModeForChannels

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineKeyContextMenu.cpp, строка 200 · function

```
void UE::Sequencer::ToolableTimeline::KeyContextMenu::FCurveInterpolationMenuExtension::SetInterpTangentModeForChannels(const TArray<FExtendKeyMenuParams> & InChannels,const ERichCurveInterpMode InInterpMode,const ERichCurveTangentMode InTangentMode,TSet<UMovieSceneSignedObject * > & ModifiedOwners,bool & bOutAnythingChanged)
```

AST · строки 200–239

```
206 Перебор — for (const FExtendKeyMenuParams& Channel : InChannels)
208   Если (UMovieSceneSignedObject* const OwningObject = Cast<UMovieSceneSignedObject>(Channel.WeakOwner.Get()))
210     Если (!ModifiedOwners.Contains(OwningObject))
212       Вызывает OwningObject->Modify()
213       Вызывает ModifiedOwners.Add(OwningObject)
217   Объявляет — ChannelType* const ChannelPtr = Channel.Channel.Cast<ChannelType>().Get();
218   Если (!ChannelPtr)
220     Переходит к следующей итерации — continue;
223   Объявляет — auto ChannelData = ChannelPtr->GetData();
224   Объявляет — auto Values = ChannelData.GetValues();
226   Перебор — for (const FKeyHandle Handle : Channel.Handles)
228     Объявляет — const int32 KeyIndex = ChannelData.GetIndex(Handle);
229     Если (KeyIndex != INDEX_NONE)
231       Записывает в Values[KeyIndex].InterpMode значение InInterpMode
232       Записывает в Values[KeyIndex].TangentMode значение InTangentMode
233       Записывает в bOutAnythingChanged значение true
237   Вызывает ChannelPtr->AutoSetTangents()
```

<a id="sym-1094744"></a>

## UE::Sequencer::ToolableTimeline::KeyContextMenu::FCurveInterpolationMenuExtension::SetInterpTangentMode

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineKeyContextMenu.cpp, строка 241 · function

```
void UE::Sequencer::ToolableTimeline::KeyContextMenu::FCurveInterpolationMenuExtension::SetInterpTangentMode(const ERichCurveInterpMode InInterpMode,const ERichCurveTangentMode InTangentMode)
```

AST · строки 241–257

```
243 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetInterpTangentMode_Transaction", "Set Interpolation and Tangent Mode"));
245 Объявляет — TSet<UMovieSceneSignedObject*> ModifiedOwners;
246 Объявляет — bool bAnythingChanged = false;
248 Вызывает SetInterpTangentModeForChannels<FMovieSceneFloatChannel>(FloatChannels, InInterpMode, InTangentMode, ModifiedOwners, bAnythingChanged)
249 Вызывает SetInterpTangentModeForChannels<FMovieSceneDoubleChannel>(DoubleChannels, InInterpMode, InTangentMode, ModifiedOwners, bAnythingChanged)
250 Вызывает SetInterpTangentModeForChannels<FMovieSceneTimeWarpChannel>(TimeWarpChannels, InInterpMode, InTangentMode, ModifiedOwners, bAnythingChanged)
252 Объявляет — const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
253 Если (Sequencer.IsValid() && bAnythingChanged)
255   Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
```

<a id="sym-1094745"></a>

## UE::Sequencer::ToolableTimeline::KeyContextMenu::CreateToolableTimelineKeyStructForSelection

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineKeyContextMenu.cpp, строка 266 · function

```
void UE::Sequencer::ToolableTimeline::KeyContextMenu::CreateToolableTimelineKeyStructForSelection(const TWeakPtr<ISequencer> & InWeakSequencer,TSharedPtr<FStructOnScope> & OutKeyStruct,TWeakObjectPtr<UMovieSceneSection> & OutKeyStructSection,TWeakObjectPtr<UObject> & OutKeyStructOwningObject)
```

AST · строки 266–326

```
270 Объявляет — using namespace UE::Sequencer;
272 Объявляет — const TSharedPtr<ISequencer> Sequencer = InWeakSequencer.Pin();
273 Если (!Sequencer.IsValid())
275   Завершает вызов без значения
278 Объявляет — const FKeySelection& SelectedKeys = Sequencer->GetViewModel()->GetSelection()->KeySelection;
280 Если (SelectedKeys.Num() == 1)
282   Перебор — for (const FKeyHandle Key : SelectedKeys)
284     Если (const TSharedPtr<FChannelModel> Channel = SelectedKeys.GetModelForKey(Key))
286       Записывает в OutKeyStruct значение Channel->GetKeyArea()->GetKeyStruct(Key)
287       Записывает в OutKeyStructSection значение Channel->GetSection()
288       Если (const FMovieSceneChannelMetaData* MetaData = Channel->GetKeyArea()->GetChannel().GetMetaData())
290         Записывает в OutKeyStructOwningObject значение MetaData->WeakOwningObject
292       Завершает вызов без значения
296 Иначе
298   Объявляет — TArray<FKeyHandle> KeyHandles;
299   Объявляет — UMovieSceneSection* CommonSection = nullptr;
301   Перебор — for (const FKeyHandle Key : SelectedKeys)
303     Если (const TSharedPtr<FChannelModel> Channel = SelectedKeys.GetModelForKey(Key))
305       Вызывает KeyHandles.Add(Key)
307       Если (!CommonSection)
309         Записывает в CommonSection значение Channel->GetSection()
311       Иначе
311         Если (CommonSection != Channel->GetSection())
313           Записывает в CommonSection значение nullptr
315           Завершает вызов без значения
320   Если (CommonSection)
322     Записывает в OutKeyStruct значение CommonSection->GetKeyStruct(KeyHandles)
323     Записывает в OutKeyStructSection значение CommonSection
```

<a id="sym-1094746"></a>

## UE::Sequencer::ToolableTimeline::KeyContextMenu::BuildSelectedKeyMenuParams

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineKeyContextMenu.cpp, строка 328 · function

```
TMap<FName,TArray<FExtendKeyMenuParams>> UE::Sequencer::ToolableTimeline::KeyContextMenu::BuildSelectedKeyMenuParams(const TSharedRef<FSequencer> & InSequencer)
```

AST · строки 328–379

```
330 Объявляет — using namespace UE::Sequencer;
332 Объявляет — TMap<FName, TArray<FExtendKeyMenuParams>> OutChannelParams;
333 Объявляет — TMap<FName, TMap<const FMovieSceneChannel*, int32>> ChannelIndicesByType;
335 Объявляет — const FKeySelection& SelectedKeys = InSequencer->GetViewModel()->GetSelection()->KeySelection;
337 Перебор — for (FKeyHandle KeyHandle : SelectedKeys)
339   Объявляет — const TSharedPtr<FChannelModel> ChannelModel = SelectedKeys.GetModelForKey(KeyHandle);
340   Если (!ChannelModel.IsValid())
342     Переходит к следующей итерации — continue;
345   Объявляет — const TSharedPtr<IKeyArea> KeyArea = ChannelModel->GetKeyArea();
346   Если (!KeyArea.IsValid())
348     Переходит к следующей итерации — continue;
351   Объявляет — const FMovieSceneChannelHandle ChannelHandle = KeyArea->GetChannel();
352   Объявляет — FMovieSceneChannel* const RawChannel = ChannelHandle.Get();
353   Если (!RawChannel)
355     Переходит к следующей итерации — continue;
358   Объявляет — const FName ChannelTypeName = ChannelHandle.GetChannelTypeName();
360   Объявляет — TArray<FExtendKeyMenuParams>& ParamsArray = OutChannelParams.FindOrAdd(ChannelTypeName);
361   Объявляет — TMap<const FMovieSceneChannel*, int32>& IndicesByChannel = ChannelIndicesByType.FindOrAdd(ChannelTypeName);
363   Если (const int32* ExistingIndex = IndicesByChannel.Find(RawChannel))
365     Вызывает ParamsArray[*ExistingIndex].Handles.Add(KeyHandle)
366     Переходит к следующей итерации — continue;
369   Объявляет — FExtendKeyMenuParams& Params = ParamsArray.AddDefaulted_GetRef();
370   Записывает в Params.Section значение ChannelModel->GetSection()
371   Записывает в Params.WeakOwner значение ChannelModel->GetSection()
372   Записывает в Params.Channel значение ChannelHandle
373   Вызывает Params.Handles.Add(KeyHandle)
375   Вызывает IndicesByChannel.Add(RawChannel, ParamsArray.Num() - 1)
378 Возвращает OutChannelParams
```

<a id="sym-1094747"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeyContextMenu::GenerateWidget

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineKeyContextMenu.cpp, строка 382 · function

```
TSharedRef<SWidget> UE::Sequencer::ToolableTimeline::FToolableTimelineKeyContextMenu::GenerateWidget(const FMouseInputData & InMouseInput)
```

AST · строки 382–510

```
384 Объявляет — using namespace KeyContextMenu;
386 Объявляет — const TSharedPtr<FSequencer> Sequencer = InMouseInput.Timeline->GetSequencer();
387 Если (!Sequencer.IsValid())
389   Возвращает SNullWidget::NullWidget
392 Объявляет — const TWeakPtr<FSequencer> WeakSequencer = Sequencer;
393 Объявляет — const TSharedRef<FCurveInterpolationMenuExtension> CurveInterpolationMenu = MakeShared<FCurveInterpolationMenuExtension>(WeakSequencer);
396 Объявляет — const TSharedPtr<FExtender> MenuExtender = MakeShared<FExtender>();
397 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection*/true, Sequencer->GetCommandBindings(), MenuExtender);
401 Объявляет — TSharedPtr<FStructOnScope> KeyStruct;
402 Объявляет — TWeakObjectPtr<UMovieSceneSection> KeyStructSection;
403 Объявляет — TWeakObjectPtr<UObject> KeyStructOwningObject;
404 Вызывает CreateToolableTimelineKeyStructForSelection(WeakSequencer, KeyStruct, KeyStructSection, KeyStructOwningObject)
406 Если (KeyStruct.IsValid())
408   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("KeyProperties", "Properties"), LOCTEXT("KeyPropertiesTooltip", "Modify the key properties"), FNewMenuDelegate::CreateLambda([WeakSequencer](FMenuBuilder& SubMenuBuilder) { const TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin(); if (!Sequencer.IsValid()) { return; } const TSharedRef<SKeyEditInterface> KeyEditWidget = SNew(SKeyEditInterface, Sequencer.ToSharedRef()) .EditData_Lambda([WeakSequencer] { FKeyEditData EditData; CreateToolableTimelineKeyStructForSelection(WeakSequencer, EditData.KeyStruct, EditData.OwningSection, EditData.OwningObject); return EditData; }); SubMenuBuilder.AddWidget(KeyEditWidget, FText::GetEmpty(), /*bInNoIndent=*/true); }), FUIAction( FExecuteAction(), FCanExecuteAction::CreateLambda([KeyStruct]() { return KeyStruct.IsValid(); }) ), NAME_None, EUserInterfaceActionType::Button)
439 Объявляет — ISequencerModule& SequencerModule = FModuleManager::LoadModuleChecked<ISequencerModule>(TEXT("Sequencer"));
441 Объявляет — TMap<FName, TArray<FExtendKeyMenuParams>> ChannelAndHandlesByType = BuildSelectedKeyMenuParams(Sequencer.ToSharedRef());
443 Перебор — for (TPair<FName, TArray<FExtendKeyMenuParams>>& Pair : ChannelAndHandlesByType)
445   Если (Pair.Key == FMovieSceneFloatChannel::StaticStruct()->GetFName())
447     Записывает в CurveInterpolationMenu->FloatChannels значение MoveTemp(Pair.Value)
448     Переходит к следующей итерации — continue;
450   Если (Pair.Key == FMovieSceneDoubleChannel::StaticStruct()->GetFName())
452     Записывает в CurveInterpolationMenu->DoubleChannels значение MoveTemp(Pair.Value)
453     Переходит к следующей итерации — continue;
455   Если (Pair.Key == FMovieSceneTimeWarpChannel::StaticStruct()->GetFName())
457     Записывает в CurveInterpolationMenu->TimeWarpChannels значение MoveTemp(Pair.Value)
458     Переходит к следующей итерации — continue;
461   Если (ISequencerChannelInterface* const ChannelInterface = SequencerModule.FindChannelEditorInterface(Pair.Key))
463     Вызывает ChannelInterface->ExtendKeyMenu_Raw(MenuBuilder, MenuExtender, MoveTemp(Pair.Value), Sequencer)
468 Если (CurveInterpolationMenu->HasAnyChannels())
470   Вызывает CurveInterpolationMenu->ExtendMenu(MenuBuilder)
475 Вызывает MenuBuilder.BeginSection(TEXT("SequencerKeyEdit"), LOCTEXT("EditMenu", "Edit"))
477 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Cut)
478 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Copy)
479 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Duplicate)
481 Вызывает MenuBuilder.EndSection()
487 Если (!UToolMenus::Get()->IsMenuRegistered(TEXT("Sequencer.KeyContextMenu")))
489   Объявляет — const TSharedPtr<FExtender> RegistrationExtender = MakeShared<FExtender>();
490   Объявляет — FMenuBuilder RegistrationBuilder(true, Sequencer->GetCommandBindings(), RegistrationExtender);
491   Вызывает FKeyContextMenu::BuildMenu(RegistrationBuilder, RegistrationExtender, WeakSequencer)
494 Объявляет — USequencerToolMenuContext* ContextObject = NewObject<USequencerToolMenuContext>();
495 Записывает в ContextObject->WeakSequencer значение Sequencer
497 Объявляет — FToolMenuContext MenuContext(ContextObject);
498 Вызывает MenuContext.AppendCommandList(Sequencer->GetCommandBindings(ESequencerCommandBindings::Sequencer))
499 Вызывает MenuContext.AddExtender(MenuExtender)
501 Вызывает MenuBuilder.AddWidget( UToolMenus::Get()->GenerateWidget(TEXT("Sequencer.KeyContextMenu"), MenuContext), FText(), true, false )
509 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1094748"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeyContextMenu::GenerateWidget::__anon0c8e2c8b0d02

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineKeyContextMenu.cpp, строка 412 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimelineKeyContextMenu::GenerateWidget::__anon0c8e2c8b0d02(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 412–427

```
411 Захват лямбды — [WeakSequencer]
413 Объявляет — const TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
414 Если (!Sequencer.IsValid())
416   Завершает вызов без значения
419 Объявляет — const TSharedRef<SKeyEditInterface> KeyEditWidget = SNew(SKeyEditInterface, Sequencer.ToSharedRef()) .EditData_Lambda([WeakSequencer] { FKeyEditData EditData; CreateToolableTimelineKeyStructForSelection(WeakSequencer, EditData.KeyStruct, EditData.OwningSection, EditData.OwningObject); return EditData; });
426 Вызывает SubMenuBuilder.AddWidget(KeyEditWidget, FText::GetEmpty(), /*bInNoIndent=*/true)
```

<a id="sym-1094749"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeyContextMenu::GenerateWidget::__anon0c8e2c8b0d02::__anon0c8e2c8b0e02

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineKeyContextMenu.cpp, строка 421 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimelineKeyContextMenu::GenerateWidget::__anon0c8e2c8b0d02::__anon0c8e2c8b0e02
```

Лямбда AST · строки 421–425

```
420 Захват лямбды — [WeakSequencer]
422 Объявляет — FKeyEditData EditData;
423 Вызывает CreateToolableTimelineKeyStructForSelection(WeakSequencer, EditData.KeyStruct, EditData.OwningSection, EditData.OwningObject)
424 Возвращает EditData
```

<a id="sym-1094750"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeyContextMenu::GenerateWidget::__anon0c8e2c8b0f02

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineKeyContextMenu.cpp, строка 430 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimelineKeyContextMenu::GenerateWidget::__anon0c8e2c8b0f02()
```

Лямбда AST · строки 430–430

```
430 Захват лямбды — [KeyStruct]
430 Возвращает KeyStruct.IsValid()
```

<a id="sym-1094751"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeyContextMenu::GenerateWidget

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineKeyContextMenu.h, строка 18 · prototype

```
TSharedRef<SWidget> UE::Sequencer::ToolableTimeline::FToolableTimelineKeyContextMenu::GenerateWidget(const FMouseInputData & InMouseInput)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094747)

<a id="sym-1094752"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::GenerateWidget

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineMenu.cpp, строка 34 · function

```
TSharedRef<SWidget> UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::GenerateWidget(const FMouseInputData & InMouseInput)
```

AST · строки 34–52

```
36 Объявляет — const TSharedRef<FToolableTimeSliderController> TimeSliderController = InMouseInput.Timeline->GetTimeSliderController();
38 Объявляет — UToolableTimeSliderControllerMenuContext* const TimeSliderContext = NewObject<UToolableTimeSliderControllerMenuContext>();
39 Записывает в TimeSliderContext->WeakTimeline значение InMouseInput.Timeline
40 Записывает в TimeSliderContext->Geometry значение InMouseInput.Geometry
41 Записывает в TimeSliderContext->PointerEvent значение InMouseInput.PointerEvent
42 Записывает в TimeSliderContext->FrameNumber значение TimeSliderController->ComputeMouseFrameTime(InMouseInput, /*bInCheckSnapping=*/true).FrameNumber
44 Объявляет — USequencerToolMenuContext* const SequencerContext = NewObject<USequencerToolMenuContext>();
45 Записывает в SequencerContext->WeakSequencer значение InMouseInput.Timeline->GetSequencer()
47 Объявляет — FToolMenuContext MenuContext(InMouseInput.Timeline->GetCommandList());
48 Вызывает MenuContext.AddObject(TimeSliderContext)
49 Вызывает MenuContext.AddObject(SequencerContext)
51 Возвращает UToolMenus::Get()->GenerateWidget(MenuName, MenuContext)
```

<a id="sym-1094753"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::RegisterMenu

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineMenu.cpp, строка 54 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::RegisterMenu()
```

AST · строки 54–66

```
56 Если (UToolMenus::Get()->IsMenuRegistered(MenuName))
58   Завершает вызов без значения
61 Объявляет — UToolMenu* const TimelineMenu = UToolMenus::Get()->RegisterMenu(MenuName, NAME_None, EMultiBoxType::Menu);
62 Записывает в TimelineMenu->bSearchable значение false
63 Записывает в TimelineMenu->bShouldCloseWindowAfterMenuSelection значение true
65 Вызывает TimelineMenu->AddDynamicSection(NAME_None, FNewToolMenuDelegate::CreateStatic(PopulateMenu))
```

<a id="sym-1094754"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::PopulateMenu

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineMenu.cpp, строка 68 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::PopulateMenu(UToolMenu * const InMenu)
```

AST · строки 68–79

```
70 Если (!InMenu)
72   Завершает вызов без значения
75 Вызывает AddSettingsSection(InMenu)
76 Вызывает AddKeyDisplaySection(InMenu)
77 Вызывает AddSnapSection(InMenu)
78 Вызывает AddGeneralSection(InMenu)
```

<a id="sym-1094755"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddPlaybackRangeSection

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineMenu.cpp, строка 81 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddPlaybackRangeSection(UToolMenu * const InMenu)
```

AST · строки 81–209

```
83 Объявляет — UToolableTimeSliderControllerMenuContext* const MenuContext = InMenu ? InMenu->FindContext<UToolableTimeSliderControllerMenuContext>() : nullptr;
85 Если (!MenuContext)
87   Завершает вызов без значения
90 Объявляет — const TSharedPtr<FToolableTimeline> Timeline = MenuContext->WeakTimeline.Pin();
91 Если (!Timeline.IsValid())
93   Завершает вызов без значения
96 Объявляет — const TSharedPtr<ISequencer> Sequencer = Timeline->GetSequencer();
97 Если (!Sequencer.IsValid())
99   Завершает вызов без значения
102 Объявляет — const TSharedRef<FToolableTimeSliderController> TimeSliderController = Timeline->GetTimeSliderController();
103 Объявляет — const FTimeSliderArgs& TimeSliderArgs = TimeSliderController->GetTimeSliderArgs();
104 Объявляет — const TRange<FFrameNumber> PlaybackRange = TimeSliderArgs.PlaybackRange.Get();
105 Объявляет — const TOptional<TRange<FFrameNumber>> SubSequenceRange = TimeSliderArgs.SubSequenceRange.Get();
106 Объявляет — const bool bReadOnly = Sequencer->IsReadOnly();
107 Объявляет — const FFrameNumber& FrameNumber = MenuContext->FrameNumber;
108 Объявляет — const FText CurrentTimeText = FText::FromString(Sequencer->GetNumericTypeInterface()->ToString(FrameNumber.Value));
110 Объявляет — const TWeakPtr<FToolableTimeline> WeakTimeline = Timeline;
112 Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection(TEXT("PlaybackRange") , FText::Format(LOCTEXT("PlaybackRangeTextFormat", "Playback Range ({0}):"), CurrentTimeText));
115 Вызывает Section.AddMenuEntry(TEXT("SetPlaybackStart"), LOCTEXT("SetPlaybackStart", "Set Start Time"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([WeakTimeline, FrameNumber] { if (const TSharedPtr<FToolableTimeline> Timeline = WeakTimeline.Pin()) { Timeline->GetTimeSliderController()->SetPlaybackRangeStart(FrameNumber); } }), FCanExecuteAction::CreateLambda([WeakTimeline, FrameNumber, PlaybackRange] { if (const TSharedPtr<FToolableTimeline> Timeline = WeakTimeline.Pin()) { return !Timeline->GetTimeSliderController()->GetTimeSliderArgs().IsPlaybackRangeLocked.Get() && FrameNumber < MovieScene::DiscreteExclusiveUpper(PlaybackRange); } return false; }) ))
138 Вызывает Section.AddMenuEntry(TEXT("SetPlaybackEnd"), LOCTEXT("SetPlaybackEnd", "Set End Time"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([WeakTimeline, FrameNumber] { if (const TSharedPtr<FToolableTimeline> Timeline = WeakTimeline.Pin()) { Timeline->GetTimeSliderController()->SetPlaybackRangeEnd(FrameNumber); } }), FCanExecuteAction::CreateLambda([WeakTimeline, FrameNumber, PlaybackRange] { if (const TSharedPtr<FToolableTimeline> Timeline = WeakTimeline.Pin()) { return !Timeline->GetTimeSliderController()->GetTimeSliderArgs().IsPlaybackRangeLocked.Get() && FrameNumber >= MovieScene::DiscreteInclusiveLower(PlaybackRange); } return false; }) ))
161 Вызывает Section.AddMenuEntry(TEXT("ConformToSubsequenceRange"), LOCTEXT("ConformToSubsequenceRange", "Conform to Range"), LOCTEXT("ConformToSubsequenceRangeTooltip", "Conform the start and end time to the extents of the subsequence range"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([WeakTimeline, SubSequenceRange] { if (const TSharedPtr<FToolableTimeline> Timeline = WeakTimeline.Pin()) { const TSharedRef<FToolableTimeSliderController> TimeSliderController = Timeline->GetTimeSliderController(); TimeSliderController->SetPlaybackRangeStart(SubSequenceRange.GetValue().GetLowerBoundValue()); TimeSliderController->SetPlaybackRangeEnd(SubSequenceRange.GetValue().GetUpperBoundValue()); } }), FCanExecuteAction::CreateLambda([WeakTimeline, SubSequenceRange] { if (const TSharedPtr<FToolableTimeline> Timeline = WeakTimeline.Pin()) { return !Timeline->GetTimeSliderController()->GetTimeSliderArgs().IsPlaybackRangeLocked.Get() && SubSequenceRange.IsSet(); } return false; }) ))
186 Вызывает Section.AddMenuEntry(TEXT("ToggleLocked"), LOCTEXT("ToggleLocked", "Locked"), LOCTEXT("ToggleLockedTooltip", "Lock/Unlock the playback range"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([WeakTimeline] { if (const TSharedPtr<FToolableTimeline> Timeline = WeakTimeline.Pin()) { Timeline->GetTimeSliderController()->GetTimeSliderArgs().OnTogglePlaybackRangeLocked.ExecuteIfBound(); } }), FCanExecuteAction::CreateLambda([bReadOnly]{ return !bReadOnly; }), FIsActionChecked::CreateLambda([WeakTimeline] { if (const TSharedPtr<FToolableTimeline> Timeline = WeakTimeline.Pin()) { return Timeline->GetTimeSliderController()->GetTimeSliderArgs().IsPlaybackRangeLocked.Get(); } return false; }) ), EUserInterfaceActionType::ToggleButton)
```

<a id="sym-1094756"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddPlaybackRangeSection::__anon7e9d301d0102

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineMenu.cpp, строка 121 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddPlaybackRangeSection::__anon7e9d301d0102
```

Лямбда AST · строки 121–126

```
120 Захват лямбды — [WeakTimeline, FrameNumber]
122 Если (const TSharedPtr<FToolableTimeline> Timeline = WeakTimeline.Pin())
124   Вызывает Timeline->GetTimeSliderController()->SetPlaybackRangeStart(FrameNumber)
```

<a id="sym-1094757"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddPlaybackRangeSection::__anon7e9d301d0202

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineMenu.cpp, строка 128 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddPlaybackRangeSection::__anon7e9d301d0202
```

Лямбда AST · строки 128–135

```
127 Захват лямбды — [WeakTimeline, FrameNumber, PlaybackRange]
129 Если (const TSharedPtr<FToolableTimeline> Timeline = WeakTimeline.Pin())
131   Возвращает !Timeline->GetTimeSliderController()->GetTimeSliderArgs().IsPlaybackRangeLocked.Get() && FrameNumber < MovieScene::DiscreteExclusiveUpper(PlaybackRange)
134 Возвращает false
```

<a id="sym-1094758"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddPlaybackRangeSection::__anon7e9d301d0302

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineMenu.cpp, строка 144 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddPlaybackRangeSection::__anon7e9d301d0302
```

Лямбда AST · строки 144–149

```
143 Захват лямбды — [WeakTimeline, FrameNumber]
145 Если (const TSharedPtr<FToolableTimeline> Timeline = WeakTimeline.Pin())
147   Вызывает Timeline->GetTimeSliderController()->SetPlaybackRangeEnd(FrameNumber)
```

<a id="sym-1094759"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddPlaybackRangeSection::__anon7e9d301d0402

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineMenu.cpp, строка 151 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddPlaybackRangeSection::__anon7e9d301d0402
```

Лямбда AST · строки 151–158

```
150 Захват лямбды — [WeakTimeline, FrameNumber, PlaybackRange]
152 Если (const TSharedPtr<FToolableTimeline> Timeline = WeakTimeline.Pin())
154   Возвращает !Timeline->GetTimeSliderController()->GetTimeSliderArgs().IsPlaybackRangeLocked.Get() && FrameNumber >= MovieScene::DiscreteInclusiveLower(PlaybackRange)
157 Возвращает false
```

<a id="sym-1094760"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddPlaybackRangeSection::__anon7e9d301d0502

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineMenu.cpp, строка 167 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddPlaybackRangeSection::__anon7e9d301d0502
```

Лямбда AST · строки 167–174

```
166 Захват лямбды — [WeakTimeline, SubSequenceRange]
168 Если (const TSharedPtr<FToolableTimeline> Timeline = WeakTimeline.Pin())
170   Объявляет — const TSharedRef<FToolableTimeSliderController> TimeSliderController = Timeline->GetTimeSliderController();
171   Вызывает TimeSliderController->SetPlaybackRangeStart(SubSequenceRange.GetValue().GetLowerBoundValue())
172   Вызывает TimeSliderController->SetPlaybackRangeEnd(SubSequenceRange.GetValue().GetUpperBoundValue())
```

<a id="sym-1094761"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddPlaybackRangeSection::__anon7e9d301d0602

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineMenu.cpp, строка 176 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddPlaybackRangeSection::__anon7e9d301d0602
```

Лямбда AST · строки 176–183

```
175 Захват лямбды — [WeakTimeline, SubSequenceRange]
177 Если (const TSharedPtr<FToolableTimeline> Timeline = WeakTimeline.Pin())
179   Возвращает !Timeline->GetTimeSliderController()->GetTimeSliderArgs().IsPlaybackRangeLocked.Get() && SubSequenceRange.IsSet()
182 Возвращает false
```

<a id="sym-1094762"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddPlaybackRangeSection::__anon7e9d301d0702

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineMenu.cpp, строка 192 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddPlaybackRangeSection::__anon7e9d301d0702
```

Лямбда AST · строки 192–197

```
191 Захват лямбды — [WeakTimeline]
193 Если (const TSharedPtr<FToolableTimeline> Timeline = WeakTimeline.Pin())
195   Вызывает Timeline->GetTimeSliderController()->GetTimeSliderArgs().OnTogglePlaybackRangeLocked.ExecuteIfBound()
```

<a id="sym-1094763"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddPlaybackRangeSection::__anon7e9d301d0802

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineMenu.cpp, строка 198 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddPlaybackRangeSection::__anon7e9d301d0802
```

Лямбда AST · строки 198–198

```
198 Захват лямбды — [bReadOnly]
198 Возвращает !bReadOnly
```

<a id="sym-1094764"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddPlaybackRangeSection::__anon7e9d301d0902

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineMenu.cpp, строка 200 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddPlaybackRangeSection::__anon7e9d301d0902
```

Лямбда AST · строки 200–206

```
199 Захват лямбды — [WeakTimeline]
201 Если (const TSharedPtr<FToolableTimeline> Timeline = WeakTimeline.Pin())
203   Возвращает Timeline->GetTimeSliderController()->GetTimeSliderArgs().IsPlaybackRangeLocked.Get()
205 Возвращает false
```

<a id="sym-1094765"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddSelectionRangeSection

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineMenu.cpp, строка 211 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddSelectionRangeSection(UToolMenu * const InMenu)
```

AST · строки 211–250

```
213 Объявляет — UToolableTimeSliderControllerMenuContext* const MenuContext = InMenu ? InMenu->FindContext<UToolableTimeSliderControllerMenuContext>() : nullptr;
215 Если (!MenuContext)
217   Завершает вызов без значения
220 Объявляет — const TSharedPtr<FToolableTimeline> Timeline = MenuContext->WeakTimeline.Pin();
221 Если (!Timeline.IsValid())
223   Завершает вызов без значения
226 Объявляет — const TSharedPtr<ISequencer> Sequencer = Timeline->GetSequencer();
227 Если (!Sequencer.IsValid())
229   Завершает вызов без значения
232 Объявляет — const FTimeSliderArgs& TimeSliderArgs = Timeline->GetTimeSliderController()->GetTimeSliderArgs();
233 Объявляет — const TRange<FFrameNumber> SelectionRange = TimeSliderArgs.SelectionRange.Get();
234 Объявляет — const FFrameNumber& FrameNumber = MenuContext->FrameNumber;
235 Объявляет — const FText CurrentTimeText = FText::FromString(Sequencer->GetNumericTypeInterface()->ToString(FrameNumber.Value));
237 Объявляет — const FToolableTimelineCommands& TimelineCommands = FToolableTimelineCommands::Get();
238 Объявляет — const FSequencerCommands& SequencerCommands = FSequencerCommands::Get();
239 Объявляет — const TSharedPtr<FUICommandList> SequencerCommandBindings = Sequencer->GetCommandBindings();
241 Объявляет — const TWeakPtr<FToolableTimeline> WeakTimeline = Timeline;
243 Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection(TEXT("SelectionRange") , FText::Format(LOCTEXT("SelectionRangeTextFormat", "Selection Range ({0}):"), CurrentTimeText));
246 Вызывает Section.AddMenuEntry(TimelineCommands.SetSelectionRangeFromToolRange)
247 Вызывает Section.AddMenuEntryWithCommandList(SequencerCommands.SetSelectionRangeStart, SequencerCommandBindings)
248 Вызывает Section.AddMenuEntryWithCommandList(SequencerCommands.SetSelectionRangeEnd, SequencerCommandBindings)
249 Вызывает Section.AddMenuEntryWithCommandList(SequencerCommands.ClearSelectionRange, SequencerCommandBindings)
```

<a id="sym-1094766"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddParentChainSection

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineMenu.cpp, строка 252 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddParentChainSection(UToolMenu * const InMenu)
```

AST · строки 252–324

```
254 Объявляет — const TSharedPtr<FToolableTimeline> Timeline = GetTimelineFromMenu(InMenu);
255 Если (!Timeline.IsValid())
257   Завершает вызов без значения
260 Объявляет — const TSharedPtr<ISequencer> Sequencer = Timeline->GetSequencer();
261 Если (!Sequencer.IsValid())
263   Завершает вызов без значения
266 Объявляет — UMovieSceneCompiledDataManager* const CompiledDataManager = Sequencer->GetEvaluationTemplate().GetCompiledDataManager();
267 Если (!CompiledDataManager)
269   Завершает вызов без значения
272 Объявляет — const FMovieSceneSequenceHierarchy* const Hierarchy = CompiledDataManager->FindHierarchy(Sequencer->GetEvaluationTemplate().GetCompiledDataID());
273 Если (!Hierarchy)
275   Завершает вызов без значения
278 Объявляет — const FTimeSliderArgs& TimeSliderArgs = Timeline->GetTimeSliderController()->GetTimeSliderArgs();
280 Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection("ParentChain", LOCTEXT("ParentChain", "Parent Chain"));
282 Перебор — for (const FMovieSceneSequenceID& ParentID : TimeSliderArgs.ScrubPositionParentChain.Get())
284   Объявляет — FText ParentText = Sequencer->GetRootMovieSceneSequence()->GetDisplayName();
286   Перебор — for (const TTuple<FMovieSceneSequenceID, FMovieSceneSubSequenceData>& Pair : Hierarchy->AllSubSequenceData())
288     Если (Pair.Key == ParentID && Pair.Value.GetSequence())
290       Записывает в ParentText значение Pair.Value.GetSequence()->GetDisplayName()
291       Выходит из ближайшего цикла или switch — break;
295   Объявляет — const TWeakPtr<FToolableTimeline> WeakTimeline = Timeline;
297   Вызывает Section.AddMenuEntry(NAME_None, ParentText, FText::Format(LOCTEXT("DisplayTimeSpace", "Display time in the space of {0}"), ParentText), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([WeakTimeline, ParentID] { if (const TSharedPtr<FToolableTimeline> Timeline = WeakTimeline.Pin()) { Timeline->GetTimeSliderController()->GetTimeSliderArgs().OnScrubPositionParentChanged.ExecuteIfBound(ParentID); } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([WeakTimeline, ParentID] { if (const TSharedPtr<FToolableTimeline> Timeline = WeakTimeline.Pin()) { const FTimeSliderArgs& TimeSliderArgs = Timeline->GetTimeSliderController()->GetTimeSliderArgs(); return TimeSliderArgs.ScrubPositionParent.Get() == MovieSceneSequenceID::Invalid ? ParentID == TimeSliderArgs.ScrubPositionParentChain.Get().Last() : TimeSliderArgs.ScrubPositionParent.Get() == ParentID; } return false; }) ), EUserInterfaceActionType::RadioButton)
```

<a id="sym-1094767"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddParentChainSection::__anon7e9d301d0a02

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineMenu.cpp, строка 303 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddParentChainSection::__anon7e9d301d0a02
```

Лямбда AST · строки 303–308

```
302 Захват лямбды — [WeakTimeline, ParentID]
304 Если (const TSharedPtr<FToolableTimeline> Timeline = WeakTimeline.Pin())
306   Вызывает Timeline->GetTimeSliderController()->GetTimeSliderArgs().OnScrubPositionParentChanged.ExecuteIfBound(ParentID)
```

<a id="sym-1094768"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddParentChainSection::__anon7e9d301d0b02

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineMenu.cpp, строка 311 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddParentChainSection::__anon7e9d301d0b02
```

Лямбда AST · строки 311–320

```
310 Захват лямбды — [WeakTimeline, ParentID]
312 Если (const TSharedPtr<FToolableTimeline> Timeline = WeakTimeline.Pin())
314   Объявляет — const FTimeSliderArgs& TimeSliderArgs = Timeline->GetTimeSliderController()->GetTimeSliderArgs();
315   Возвращает TimeSliderArgs.ScrubPositionParent.Get() == MovieSceneSequenceID::Invalid ? ParentID == TimeSliderArgs.ScrubPositionParentChain.Get().Last() : TimeSliderArgs.ScrubPositionParent.Get() == ParentID
319 Возвращает false
```

<a id="sym-1094769"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddMarksSection

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineMenu.cpp, строка 326 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddMarksSection(UToolMenu * const InMenu)
```

AST · строки 326–483

```
328 Объявляет — UToolableTimeSliderControllerMenuContext* const MenuContext = InMenu ? InMenu->FindContext<UToolableTimeSliderControllerMenuContext>() : nullptr;
330 Если (!MenuContext)
332   Завершает вызов без значения
335 Объявляет — const TSharedPtr<FToolableTimeline> Timeline = MenuContext->WeakTimeline.Pin();
336 Если (!Timeline.IsValid())
338   Завершает вызов без значения
341 Объявляет — const TSharedPtr<FSequencer> Sequencer = StaticCastSharedPtr<FSequencer>(Timeline->GetSequencer());
342 Если (!Sequencer.IsValid())
344   Завершает вызов без значения
347 Объявляет — const TSharedRef<FToolableTimeSliderController> TimeSliderController = Timeline->GetTimeSliderController();
348 Объявляет — const FTimeSliderArgs& TimeSliderArgs = TimeSliderController->GetTimeSliderArgs();
350 Объявляет — const FToolableTimeSliderController::FScrubRangeToScreen RangeToScreen = FToolableTimeSliderController::FScrubRangeToScreen(TimeSliderController->GetViewRange(), MenuContext->Geometry.Size);
351 Объявляет — const float MousePixel = MenuContext->Geometry.AbsoluteToLocal(MenuContext->PointerEvent.GetScreenSpacePosition()).X;
353 Объявляет — const FFrameNumber& FrameNumber = MenuContext->FrameNumber;
354 Объявляет — const FText CurrentTimeText = FText::FromString(Sequencer->GetNumericTypeInterface()->ToString(FrameNumber.Value));
356 Объявляет — const bool bReadOnly = Sequencer->IsReadOnly();
357 Объявляет — UMovieScene* const MovieScene = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene();
358 Объявляет — const bool bHasMarks = MovieScene->GetMarkedFrames().Num() > 0;
360 Объявляет — int32 MarkedIndex = INDEX_NONE;
361 Объявляет — constexpr bool bTestLabelBox = true;
362 Вызывает TimeSliderController->HitTestMark(MenuContext->Geometry, RangeToScreen, MousePixel, bTestLabelBox, &MarkedIndex)
364 Объявляет — FSequencerSelection& SequencerSelection = StaticCastSharedPtr<FSequencer>(Sequencer)->GetSelection();
366 Объявляет — const TWeakPtr<FToolableTimeline> WeakTimeline = Timeline;
368 Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection(TEXT("Marks") , FText::Format(LOCTEXT("MarkTextFormat", "Mark ({0}):"), CurrentTimeText));
371 Если (MarkedIndex != INDEX_NONE)
373   Объявляет — const bool bIsSelected = SequencerSelection.MarkedFrames.IsSelected(MarkedIndex);
374   Если (!bIsSelected)
376     Вызывает SequencerSelection.MarkedFrames.Empty()
377     Вызывает SequencerSelection.MarkedFrames.Select(MarkedIndex)
380   Объявляет — const bool bLockedMarkedFrames = TimeSliderArgs.AreMarkedFramesLocked.Get();
382   Объявляет — const TSharedRef<SMarkedFrameDetails> Widget = SNew(SMarkedFrameDetails, MarkedIndex, Sequencer.ToWeakPtr()) .IsEnabled(!bLockedMarkedFrames);
385   Вызывает Section.AddEntry(FToolMenuEntry::InitWidget(NAME_None, Widget, FText::GetEmpty(), false))
388 Вызывает Section.AddMenuEntry(TEXT("AddMark"), LOCTEXT("AddMarkAtPlayhead", "Add Mark at Playhead"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [WeakTimeline] { if (const TSharedPtr<FToolableTimeline> Timeline = WeakTimeline.Pin()) { const TSharedRef<FToolableTimeSliderController> Controller = Timeline->GetTimeSliderController(); Controller->AddMarkAtFrame(Controller->GetTimeSliderArgs().ScrubPosition.Get().FloorToFrame()); } }), FCanExecuteAction::CreateLambda([WeakTimeline, MarkedIndex] { if (const TSharedPtr<FToolableTimeline> Timeline = WeakTimeline.Pin()) { return Timeline.IsValid() && !Timeline->GetTimeSliderController()->GetTimeSliderArgs().AreMarkedFramesLocked.Get() && MarkedIndex == INDEX_NONE; } return false; }) ))
412 Вызывает Section.AddMenuEntry(TEXT("DeleteMark"), LOCTEXT("DeleteSelectedMarks", "Delete Selected Marks"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([WeakTimeline] { if (const TSharedPtr<FToolableTimeline> Timeline = WeakTimeline.Pin()) { Timeline->GetTimeSliderController()->DeleteSelectedMarks(); } }), FCanExecuteAction::CreateLambda([WeakTimeline] { if (const TSharedPtr<FToolableTimeline> Timeline = WeakTimeline.Pin()) { const TSharedPtr<FSequencer> Sequencer = StaticCastSharedPtr<FSequencer>(Timeline->GetSequencer()); return Sequencer.IsValid() && !Timeline->GetTimeSliderController()->GetTimeSliderArgs().AreMarkedFramesLocked.Get() && Sequencer->GetSelection().MarkedFrames.Num() > 0; } return false; }) ))
437 Вызывает Section.AddMenuEntry(TEXT("DeleteAllMarks"), LOCTEXT("DeleteAllMarks", "Delete All Marks"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([WeakTimeline] { if (const TSharedPtr<FToolableTimeline> Timeline = WeakTimeline.Pin()) { Timeline->GetTimeSliderController()->DeleteAllMarks(); } }), FCanExecuteAction::CreateLambda([WeakTimeline, bHasMarks] { if (const TSharedPtr<FToolableTimeline> Timeline = WeakTimeline.Pin()) { return !Timeline->GetTimeSliderController()->GetTimeSliderArgs().AreMarkedFramesLocked.Get() && bHasMarks; } return false; }) ))
460 Вызывает Section.AddMenuEntry(TEXT("ToggleLockedMarks"), LOCTEXT("ToggleLockedMarks", "Locked"), LOCTEXT("ToggleLockedMarksTooltip", "Lock/Unlock all marked frames"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([WeakTimeline] { if (const TSharedPtr<FToolableTimeline> Timeline = WeakTimeline.Pin()) { Timeline->GetTimeSliderController()->GetTimeSliderArgs().OnToggleMarkedFramesLocked.ExecuteIfBound(); } }), FCanExecuteAction::CreateLambda([bReadOnly]{ return !bReadOnly; }), FIsActionChecked::CreateLambda([WeakTimeline] { if (const TSharedPtr<FToolableTimeline> Timeline = WeakTimeline.Pin()) { return Timeline->GetTimeSliderController()->GetTimeSliderArgs().AreMarkedFramesLocked.Get(); } return false; }) ), EUserInterfaceActionType::ToggleButton)
```

<a id="sym-1094770"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddMarksSection::__anon7e9d301d0c02

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineMenu.cpp, строка 394 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddMarksSection::__anon7e9d301d0c02
```

Лямбда AST · строки 394–400

```
393 Захват лямбды — [WeakTimeline]
395 Если (const TSharedPtr<FToolableTimeline> Timeline = WeakTimeline.Pin())
397   Объявляет — const TSharedRef<FToolableTimeSliderController> Controller = Timeline->GetTimeSliderController();
398   Вызывает Controller->AddMarkAtFrame(Controller->GetTimeSliderArgs().ScrubPosition.Get().FloorToFrame())
```

<a id="sym-1094771"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddMarksSection::__anon7e9d301d0d02

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineMenu.cpp, строка 402 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddMarksSection::__anon7e9d301d0d02
```

Лямбда AST · строки 402–409

```
401 Захват лямбды — [WeakTimeline, MarkedIndex]
403 Если (const TSharedPtr<FToolableTimeline> Timeline = WeakTimeline.Pin())
405   Возвращает Timeline.IsValid() && !Timeline->GetTimeSliderController()->GetTimeSliderArgs().AreMarkedFramesLocked.Get() && MarkedIndex == INDEX_NONE
408 Возвращает false
```

<a id="sym-1094772"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddMarksSection::__anon7e9d301d0e02

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineMenu.cpp, строка 418 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddMarksSection::__anon7e9d301d0e02
```

Лямбда AST · строки 418–423

```
417 Захват лямбды — [WeakTimeline]
419 Если (const TSharedPtr<FToolableTimeline> Timeline = WeakTimeline.Pin())
421   Вызывает Timeline->GetTimeSliderController()->DeleteSelectedMarks()
```

<a id="sym-1094773"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddMarksSection::__anon7e9d301d0f02

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineMenu.cpp, строка 425 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddMarksSection::__anon7e9d301d0f02
```

Лямбда AST · строки 425–434

```
424 Захват лямбды — [WeakTimeline]
426 Если (const TSharedPtr<FToolableTimeline> Timeline = WeakTimeline.Pin())
428   Объявляет — const TSharedPtr<FSequencer> Sequencer = StaticCastSharedPtr<FSequencer>(Timeline->GetSequencer());
429   Возвращает Sequencer.IsValid() && !Timeline->GetTimeSliderController()->GetTimeSliderArgs().AreMarkedFramesLocked.Get() && Sequencer->GetSelection().MarkedFrames.Num() > 0
433 Возвращает false
```

<a id="sym-1094774"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddMarksSection::__anon7e9d301d1002

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineMenu.cpp, строка 443 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddMarksSection::__anon7e9d301d1002
```

Лямбда AST · строки 443–448

```
442 Захват лямбды — [WeakTimeline]
444 Если (const TSharedPtr<FToolableTimeline> Timeline = WeakTimeline.Pin())
446   Вызывает Timeline->GetTimeSliderController()->DeleteAllMarks()
```

<a id="sym-1094775"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddMarksSection::__anon7e9d301d1102

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineMenu.cpp, строка 450 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddMarksSection::__anon7e9d301d1102
```

Лямбда AST · строки 450–457

```
449 Захват лямбды — [WeakTimeline, bHasMarks]
451 Если (const TSharedPtr<FToolableTimeline> Timeline = WeakTimeline.Pin())
453   Возвращает !Timeline->GetTimeSliderController()->GetTimeSliderArgs().AreMarkedFramesLocked.Get() && bHasMarks
456 Возвращает false
```

<a id="sym-1094776"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddMarksSection::__anon7e9d301d1202

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineMenu.cpp, строка 466 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddMarksSection::__anon7e9d301d1202
```

Лямбда AST · строки 466–471

```
465 Захват лямбды — [WeakTimeline]
467 Если (const TSharedPtr<FToolableTimeline> Timeline = WeakTimeline.Pin())
469   Вызывает Timeline->GetTimeSliderController()->GetTimeSliderArgs().OnToggleMarkedFramesLocked.ExecuteIfBound()
```

<a id="sym-1094777"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddMarksSection::__anon7e9d301d1302

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineMenu.cpp, строка 472 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddMarksSection::__anon7e9d301d1302
```

Лямбда AST · строки 472–472

```
472 Захват лямбды — [bReadOnly]
472 Возвращает !bReadOnly
```

<a id="sym-1094778"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddMarksSection::__anon7e9d301d1402

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineMenu.cpp, строка 474 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddMarksSection::__anon7e9d301d1402
```

Лямбда AST · строки 474–480

```
473 Захват лямбды — [WeakTimeline]
475 Если (const TSharedPtr<FToolableTimeline> Timeline = WeakTimeline.Pin())
477   Возвращает Timeline->GetTimeSliderController()->GetTimeSliderArgs().AreMarkedFramesLocked.Get()
479 Возвращает false
```

<a id="sym-1094779"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddGeneralSection

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineMenu.cpp, строка 485 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddGeneralSection(UToolMenu * const InMenu)
```

AST · строки 485–538

```
487 Объявляет — const TSharedPtr<FToolableTimeline> Timeline = GetTimelineFromMenu(InMenu);
488 Если (!Timeline.IsValid())
490   Завершает вызов без значения
493 Объявляет — const TSharedPtr<ISequencer> Sequencer = Timeline->GetSequencer();
494 Если (!Sequencer.IsValid())
496   Завершает вызов без значения
499 Объявляет — const FToolableTimelineCommands& TimelineEditorCommands = FToolableTimelineCommands::Get();
500 Объявляет — const FSequencerCommands& SequencerCommands = FSequencerCommands::Get();
502 Объявляет — const TSharedPtr<FUICommandList> SequencerCommandList = Sequencer->GetCommandBindings();
504 Объявляет — FToolMenuSection& TimelineOptionsSection = InMenu->FindOrAddSection(TEXT("TimelineOptions") , LOCTEXT("TimelineOptions", "Timeline Options"));
507 Вызывает TimelineOptionsSection.AddEntry(FToolMenuEntry::InitSubMenu(TEXT("PlaybackRange") , LOCTEXT("PlaybackRange_Label", "Playback Range") , LOCTEXT("PlaybackRange_Tooltip", "Playback Range Options") , FNewToolMenuDelegate::CreateStatic(&FToolableTimelineMenu::AddPlaybackRangeSection) , FUIAction() , EUserInterfaceActionType::None))
514 Вызывает TimelineOptionsSection.AddEntry(FToolMenuEntry::InitSubMenu(TEXT("SelectionRange") , LOCTEXT("SelectionRange_Label", "Selection Range") , LOCTEXT("SelectionRange_Tooltip", "Selection Range Options") , FNewToolMenuDelegate::CreateStatic(&FToolableTimelineMenu::AddSelectionRangeSection) , FUIAction() , EUserInterfaceActionType::None))
521 Вызывает TimelineOptionsSection.AddEntry(FToolMenuEntry::InitSubMenu(TEXT("Marks") , LOCTEXT("Marks_Label", "Marks") , LOCTEXT("Marks_Tooltip", "Marks") , FNewToolMenuDelegate::CreateStatic(&FToolableTimelineMenu::AddMarksSection) , FUIAction() , EUserInterfaceActionType::None))
528 Вызывает TimelineOptionsSection.AddSeparator(NAME_None)
530 Объявляет — FToolMenuEntry& ZoomToFitEntry = TimelineOptionsSection.AddMenuEntry(TimelineEditorCommands.ZoomToFit);
531 Записывает в ZoomToFitEntry.Icon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Sequencer.SimpleView.FrameAllKeys"))
533 Объявляет — FToolMenuEntry& FocusPlaybackRangeEntry = TimelineOptionsSection.AddMenuEntryWithCommandList(SequencerCommands.ResetViewRange, SequencerCommandList);
534 Записывает в FocusPlaybackRangeEntry.Icon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Sequencer.SimpleView.ResetViewRange"))
536 Объявляет — FToolMenuEntry& ScrubToFrameEntry = TimelineOptionsSection.AddMenuEntry(TimelineEditorCommands.GoToFrame);
537 Записывает в ScrubToFrameEntry.Icon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Sequencer.SimpleView.GoToFrame"))
```

<a id="sym-1094780"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddKeyDisplaySection

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineMenu.cpp, строка 540 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddKeyDisplaySection(UToolMenu * const InMenu)
```

AST · строки 540–567

```
542 Объявляет — const TSharedPtr<FToolableTimeline> Timeline = GetTimelineFromMenu(InMenu);
543 Если (!Timeline.IsValid())
545   Завершает вызов без значения
548 Объявляет — const TSharedPtr<ISequencer> Sequencer = Timeline->GetSequencer();
549 Если (!Sequencer.IsValid())
551   Завершает вызов без значения
554 Объявляет — const FToolableTimelineCommands& TimelineEditorCommands = FToolableTimelineCommands::Get();
556 Объявляет — FToolMenuSection& KeyDisplaySection = InMenu->FindOrAddSection(TEXT("KeyDisplay") , LOCTEXT("KeyDisplay", "Key Display"));
559 Объявляет — FToolMenuEntry& SetKeyDisplay_SelectedAndPinned = KeyDisplaySection.AddMenuEntry(TimelineEditorCommands.SetKeyDisplay_SelectedAndPinned);
560 Записывает в SetKeyDisplay_SelectedAndPinned.Icon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Sequencer.SimpleView.KeyDisplay.SelectedAndPinned"))
562 Объявляет — FToolMenuEntry& SetKeyDisplay_Selected = KeyDisplaySection.AddMenuEntry(TimelineEditorCommands.SetKeyDisplay_Selected);
563 Записывает в SetKeyDisplay_Selected.Icon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Sequencer.SimpleView.KeyDisplay.Selected"))
565 Объявляет — FToolMenuEntry& SetKeyDisplay_All = KeyDisplaySection.AddMenuEntry(TimelineEditorCommands.SetKeyDisplay_All);
566 Записывает в SetKeyDisplay_All.Icon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Sequencer.SimpleView.KeyDisplay.All"))
```

<a id="sym-1094781"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddSnapSection

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineMenu.cpp, строка 569 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddSnapSection(UToolMenu * const InMenu)
```

AST · строки 569–609

```
571 Объявляет — const TSharedPtr<FToolableTimeline> Timeline = GetTimelineFromMenu(InMenu);
572 Если (!Timeline.IsValid())
574   Завершает вызов без значения
577 Объявляет — const TSharedPtr<FSequencer> Sequencer = StaticCastSharedPtr<FSequencer>(Timeline->GetSequencer());
578 Если (!Sequencer.IsValid())
580   Завершает вызов без значения
583 Объявляет — const FSequencerCommands& SequencerCommands = FSequencerCommands::Get();
584 Объявляет — const TSharedPtr<FUICommandList> CommandBindings = Sequencer->GetCommandBindings();
586 Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection(TEXT("SnapOptions"), LOCTEXT("SnapOptions", "Snap Options"));
588 Вызывает Section.AddMenuEntryWithCommandList(SequencerCommands.ToggleIsSnapEnabled, CommandBindings)
590 Вызывает Section.AddMenuEntryWithCommandList(SequencerCommands.ToggleForceWholeFrames, CommandBindings)
592 Объявляет — const TSharedPtr<SSequencer> SequencerWidget = Sequencer->GetUnderlyingSequencerWidget();
593 Объявляет — const TWeakPtr<ISequencer> WeakSequencer = Sequencer;
595 Объявляет — FToolMenuEntry PlayRateEntry = FToolMenuEntry::InitWidget(TEXT("PlayRate") , SNew(SSequencerPlayRateCombo, Sequencer, SequencerWidget) .Visibility_Lambda([WeakSequencer]() { if (const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin()) { const TViewModelPtr<IClockExtension> ClockExtension = Sequencer->GetViewModel()->GetRootSequenceModel().ImplicitCast(); return (!ClockExtension || ClockExtension->ShouldShowPlayRateCombo(Sequencer)) ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Collapsed; }) , LOCTEXT("PlayRate", "Play Rate"));
608 Вызывает Section.AddEntry(PlayRateEntry)
```

<a id="sym-1094782"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddSnapSection::__anon7e9d301d1502

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineMenu.cpp, строка 598 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddSnapSection::__anon7e9d301d1502()
```

Лямбда AST · строки 598–606

```
597 Захват лямбды — [WeakSequencer]
599 Если (const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
601   Объявляет — const TViewModelPtr<IClockExtension> ClockExtension = Sequencer->GetViewModel()->GetRootSequenceModel().ImplicitCast();
602   Возвращает (!ClockExtension || ClockExtension->ShouldShowPlayRateCombo(Sequencer)) ? EVisibility::Visible : EVisibility::Collapsed
605 Возвращает EVisibility::Collapsed
```

<a id="sym-1094783"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddSettingsSection

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineMenu.cpp, строка 611 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddSettingsSection(UToolMenu * const InMenu)
```

AST · строки 611–642

```
613 Объявляет — const TSharedPtr<FToolableTimeline> Timeline = GetTimelineFromMenu(InMenu);
614 Если (!Timeline.IsValid())
616   Завершает вызов без значения
619 Объявляет — FToolMenuSection& SettingsSection = InMenu->FindOrAddSection(TEXT("TimelineSettings"), LOCTEXT("TimelineSettingsSection", "Settings"));
621 Вызывает SettingsSection.AddEntry(FToolMenuEntry::InitSubMenu(TEXT("TimelineSettings") , LOCTEXT("TimelineSettings_Label", "Timeline Settings") , LOCTEXT("TimelineSettings_Tooltip", "Settings for the timeline") , FNewToolMenuDelegate::CreateLambda([](UToolMenu* const InMenu) { const TSharedPtr<FToolableTimeline> Timeline = GetTimelineFromMenu(InMenu); if (!Timeline.IsValid()) { return; } InMenu->AddSection(TEXT("TimelineSettings"), LOCTEXT("TimelineSettings", "Timeline Settings")); InMenu->AddMenuEntry(TEXT("TimelineSettings") , FToolMenuEntry::InitWidget(TEXT("TimelineSettings") , CreateSettingsDetailsView(Timeline.ToSharedRef()) , FText::GetEmpty())); }) , FUIAction() , EUserInterfaceActionType::None , false , FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Icons.Settings"))))
```

<a id="sym-1094784"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddSettingsSection::__anon7e9d301d1602

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineMenu.cpp, строка 625 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddSettingsSection::__anon7e9d301d1602(UToolMenu* const InMenu)
```

Лямбда AST · строки 625–637

```
624 Захват лямбды — []
626 Объявляет — const TSharedPtr<FToolableTimeline> Timeline = GetTimelineFromMenu(InMenu);
627 Если (!Timeline.IsValid())
629   Завершает вызов без значения
632 Вызывает InMenu->AddSection(TEXT("TimelineSettings"), LOCTEXT("TimelineSettings", "Timeline Settings"))
633 Вызывает InMenu->AddMenuEntry(TEXT("TimelineSettings") , FToolMenuEntry::InitWidget(TEXT("TimelineSettings") , CreateSettingsDetailsView(Timeline.ToSharedRef()) , FText::GetEmpty()))
```

<a id="sym-1094785"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::CreateSettingsDetailsView

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineMenu.cpp, строка 644 · function

```
TSharedRef<IDetailsView> UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::CreateSettingsDetailsView(const TSharedRef<FToolableTimeline> & InTimeline)
```

AST · строки 644–663

```
646 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
648 Объявляет — FDetailsViewArgs DetailsViewArgs;
649 Записывает в DetailsViewArgs.bHideSelectionTip значение true
650 Записывает в DetailsViewArgs.bLockable значение false
651 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
652 Записывает в DetailsViewArgs.ColumnWidth значение .5f
653 Записывает в DetailsViewArgs.bAllowSearch значение false
654 Записывает в DetailsViewArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Automatic
656 Объявляет — const TSharedRef<IDetailsView> DetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
657 Вызывает DetailsView->RegisterInstancedCustomPropertyTypeLayout(FToolableTimelineInstanceSettings::StaticStruct()->GetFName() , FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FToolableTimelineInstanceSettingsCustomization::MakeInstance))
660 Вызывает DetailsView->SetObject(&InTimeline->GetTimelineSettings())
662 Возвращает DetailsView
```

<a id="sym-1094786"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::GetTimelineFromMenu

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineMenu.cpp, строка 665 · function

```
TSharedPtr<FToolableTimeline> UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::GetTimelineFromMenu(UToolMenu * const InMenu)
```

AST · строки 665–679

```
667 Если (!InMenu)
669   Возвращает nullptr
672 Объявляет — UToolableTimeSliderControllerMenuContext* const MenuContext = InMenu->FindContext<UToolableTimeSliderControllerMenuContext>();
673 Если (!MenuContext)
675   Возвращает nullptr
678 Возвращает MenuContext->WeakTimeline.Pin()
```

<a id="sym-1094787"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::GenerateWidget

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineMenu.h, строка 27 · prototype

```
TSharedRef<SWidget> UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::GenerateWidget(const FMouseInputData & InMouseInput)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094752)

<a id="sym-1094788"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::RegisterMenu

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineMenu.h, строка 29 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::RegisterMenu()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094753)

<a id="sym-1094789"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::PopulateMenu

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineMenu.h, строка 32 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::PopulateMenu(UToolMenu * const InMenu)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094754)

<a id="sym-1094790"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddPlaybackRangeSection

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineMenu.h, строка 34 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddPlaybackRangeSection(UToolMenu * const InMenu)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094755)

<a id="sym-1094791"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddSelectionRangeSection

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineMenu.h, строка 35 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddSelectionRangeSection(UToolMenu * const InMenu)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094765)

<a id="sym-1094792"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddParentChainSection

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineMenu.h, строка 36 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddParentChainSection(UToolMenu * const InMenu)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094766)

<a id="sym-1094793"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddMarksSection

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineMenu.h, строка 37 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddMarksSection(UToolMenu * const InMenu)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094769)

<a id="sym-1094794"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddGeneralSection

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineMenu.h, строка 39 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddGeneralSection(UToolMenu * const InMenu)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094779)

<a id="sym-1094795"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddKeyDisplaySection

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineMenu.h, строка 40 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddKeyDisplaySection(UToolMenu * const InMenu)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094780)

<a id="sym-1094796"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddSnapSection

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineMenu.h, строка 41 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddSnapSection(UToolMenu * const InMenu)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094781)

<a id="sym-1094797"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddSettingsSection

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineMenu.h, строка 42 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::AddSettingsSection(UToolMenu * const InMenu)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094783)

<a id="sym-1094798"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::CreateSettingsDetailsView

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineMenu.h, строка 44 · prototype

```
TSharedRef<IDetailsView> UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::CreateSettingsDetailsView(const TSharedRef<FToolableTimeline> & InTimeline)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094785)

<a id="sym-1094799"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::GetTimelineFromMenu

Source/Editor/Sequencer/Private/ToolableTimeline/Menus/ToolableTimelineMenu.h, строка 46 · prototype

```
TSharedPtr<FToolableTimeline> UE::Sequencer::ToolableTimeline::FToolableTimelineMenu::GetTimelineFromMenu(UToolMenu * const InMenu)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094786)

<a id="sym-1094800"></a>

## UE::Sequencer::ToolableTimeline::FMouseInputData::FMouseInputData

Source/Editor/Sequencer/Private/ToolableTimeline/MouseInputData.h, строка 22 · function

```
UE::Sequencer::ToolableTimeline::FMouseInputData::FMouseInputData(const TSharedRef<FToolableTimeline> & InTimeline,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 22–32

```
25 Инициализирует — : Timeline(InTimeline) , OwnerWidget(InTimeline->GetWidget()->GetTimeSliderWidget().ToSharedRef()) , Geometry(InGeometry) , PointerEvent(InPointerEvent) , KeyEvent(FKeyEvent()) , LocalPosition(InGeometry.AbsoluteToLocal(InPointerEvent.GetScreenSpacePosition())) , RangeToScreen(Timeline->GetTimeSliderController()->GetViewRange(), InGeometry.Size)
32 Пустое тело функции.
```

<a id="sym-1094801"></a>

## UE::Sequencer::ToolableTimeline::FMouseInputData::FMouseInputData

Source/Editor/Sequencer/Private/ToolableTimeline/MouseInputData.h, строка 33 · function

```
UE::Sequencer::ToolableTimeline::FMouseInputData::FMouseInputData(const TSharedRef<FToolableTimeline> & InTimeline,const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 33–43

```
36 Инициализирует — : Timeline(InTimeline) , OwnerWidget(InTimeline->GetWidget()->GetTimeSliderWidget().ToSharedRef()) , Geometry(InGeometry) , PointerEvent(FPointerEvent()) , KeyEvent(InKeyEvent) , LocalPosition(FVector2D::ZeroVector) , RangeToScreen(Timeline->GetTimeSliderController()->GetViewRange(), InGeometry.Size)
43 Пустое тело функции.
```

<a id="sym-1094802"></a>

## UE::Sequencer::ToolableTimeline::FMouseInputData::CalculatePixelsPerFrame

Source/Editor/Sequencer/Private/ToolableTimeline/MouseInputData.h, строка 45 · function

```
double UE::Sequencer::ToolableTimeline::FMouseInputData::CalculatePixelsPerFrame() const
```

AST · строки 45–49

```
47 Объявляет — const FFrameRate DisplayRate = Timeline->GetTimeSliderController()->GetDisplayRate();
48 Возвращает RangeToScreen.InputToLocalX(1.0 / DisplayRate.AsDecimal()) - RangeToScreen.InputToLocalX(0.0)
```

<a id="sym-1094803"></a>

## UE::Sequencer::ToolableTimeline::FMouseDrawInputData::FMouseDrawInputData

Source/Editor/Sequencer/Private/ToolableTimeline/MouseInputData.h, строка 70 · function

```
UE::Sequencer::ToolableTimeline::FMouseDrawInputData::FMouseDrawInputData(const TSharedRef<FToolableTimeline> & InTimeline,const FPointerEvent & InPointerEvent,const FGeometry & InGeometry,const FSlateRect & InCullingRect,FSlateWindowElementList & InDrawElements,int32 InLayerId,ESlateDrawEffect InDrawEffects=ESlateDrawEffect::None,const bool bInMirrorLabels=false)
```

AST · строки 70–84

```
78 Инициализирует — : FMouseInputData(InTimeline, InGeometry, InPointerEvent) , CullingRect(InCullingRect) , DrawElements(InDrawElements) , LayerId(InLayerId) , DrawEffects(InDrawEffects) , bMirrorLabels(bInMirrorLabels)
84 Пустое тело функции.
```

<a id="sym-1094804"></a>

## UE::Sequencer::ToolableTimeline::FMouseDrawInputData::FMouseDrawInputData

Source/Editor/Sequencer/Private/ToolableTimeline/MouseInputData.h, строка 86 · function

```
UE::Sequencer::ToolableTimeline::FMouseDrawInputData::FMouseDrawInputData(const FMouseInputData & InMouseInput,const FSlateRect & InCullingRect,FSlateWindowElementList & InDrawElements,int32 InLayerId,ESlateDrawEffect InDrawEffects=ESlateDrawEffect::None,const bool bInMirrorLabels=false)
```

AST · строки 86–100

```
92 Инициализирует — : FMouseDrawInputData(InMouseInput.Timeline , InMouseInput.PointerEvent , InMouseInput.Geometry , InCullingRect , InDrawElements , InLayerId , InDrawEffects , bInMirrorLabels)
100 Пустое тело функции.
```

<a id="sym-1094805"></a>

## UE::Sequencer::ToolableTimeline::FMouseDrawInputData::ToMouseInputData

Source/Editor/Sequencer/Private/ToolableTimeline/MouseInputData.h, строка 102 · function

```
FMouseInputData UE::Sequencer::ToolableTimeline::FMouseDrawInputData::ToMouseInputData() const
```

Возвращает результат FMouseInputData с аргументами Timeline, Geometry, PointerEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает FMouseInputData(Timeline, Geometry, PointerEvent)
```

<a id="sym-1094806"></a>

## UE::Sequencer::ToolableTimeline::FMouseDrawInputData::DrawLayer

Source/Editor/Sequencer/Private/ToolableTimeline/MouseInputData.h, строка 107 · function

```
FMouseDrawInputData & UE::Sequencer::ToolableTimeline::FMouseDrawInputData::DrawLayer(const int32 InNewLayerId)
```

Границы Ctags · строки 107–111

```
109 Записывает в LayerId значение InNewLayerId
110 Возвращает *this
```

<a id="sym-1094807"></a>

## UE::Sequencer::ToolableTimeline::FMouseDrawInputData::IncrementDrawLayer

Source/Editor/Sequencer/Private/ToolableTimeline/MouseInputData.h, строка 113 · function

```
FMouseDrawInputData & UE::Sequencer::ToolableTimeline::FMouseDrawInputData::IncrementDrawLayer(const int32 InIncrement=1)
```

Границы Ctags · строки 113–117

```
115 Обновляет LayerId операцией += с InIncrement
116 Возвращает *this
```

<a id="sym-1094808"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::FToolableTimeSliderController

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 51 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::FToolableTimeSliderController(const FTimeSliderArgs & InTimeSliderArgs,FToolableTimeline & InTimeline)
```

AST · строки 51–55

```
52 Инициализирует — : FSequencerTimeSliderController(InTimeSliderArgs, StaticCastSharedPtr<FSequencer>(InTimeline.GetSequencer())) , Timeline(InTimeline)
54 Пустое тело функции.
```

<a id="sym-1094809"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::~FToolableTimeSliderController

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 57 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::~FToolableTimeSliderController()
```

AST · строки 57–65

```
59 Вызывает Timeline.GetTimelineSettings().OnSettingChanged().RemoveAll(this)
61 Если (const TSharedPtr<ISequencer> Sequencer = Timeline.GetSequencer())
63   Вызывает Sequencer->OnGlobalTimeChanged().RemoveAll(this)
```

<a id="sym-1094810"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::ComputeHeight

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 67 · function

```
double UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::ComputeHeight() const
```

AST · строки 67–95

```
69 Если (const FStructProperty* const StructProperty = FindFProperty<FStructProperty>(UToolableTimelineSettings::StaticClass(), TEXT("Settings")))
72   Объявляет — int32 MinHeight = 24;
73   Объявляет — int32 MaxHeight = 80;
75   Если (const FProperty* const HeightProperty = FindFProperty<FProperty>(StructProperty->Struct, TEXT("Height")))
77     Объявляет — const FString ClampMinString = HeightProperty->GetMetaData(TEXT("ClampMin"));
78     Если (!ClampMinString.IsEmpty())
80       Записывает в MinHeight значение FCString::Atoi(*ClampMinString)
83     Объявляет — const FString ClampMaxString = HeightProperty->GetMetaData(TEXT("ClampMax"));
84     Если (!ClampMaxString.IsEmpty())
86       Записывает в MaxHeight значение FCString::Atoi(*ClampMaxString)
90   Объявляет — const UToolableTimelineSettings& TimelineSettings = Timeline.GetTimelineSettings();
91   Возвращает FMath::Clamp<int32>(TimelineSettings.Settings.Height, MinHeight, MaxHeight)
94 Возвращает FSequencerTimeSliderController::ComputeHeight()
```

<a id="sym-1094811"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OnPaintTimeSlider

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 97 · function

```
int32 UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OnPaintTimeSlider(const bool bInMirrorLabels,const FGeometry & InGeometry,const FSlateRect & InCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,const bool bInParentEnabled) const
```

AST · строки 97–282

```
105 Объявляет — const TSharedPtr<ISequencer> Sequencer = Timeline.GetSequencer();
106 Если (!Sequencer.IsValid())
108   Возвращает LayerId
111 Объявляет — const USequencerSettings* const SequencerSettings = Sequencer->GetSequencerSettings();
112 Если (!SequencerSettings)
114   Возвращает LayerId
117 Объявляет — const TRange<double> ViewRange = GetViewRange();
118 Объявляет — const float LocalSequenceLength = ViewRange.GetUpperBoundValue() - ViewRange.GetLowerBoundValue();
119 Если (LocalSequenceLength <= 0.f)
121   Возвращает LayerId
124 Объявляет — const UToolableTimelineSettings& TimelineSettings = Timeline.GetTimelineSettings();
125 Объявляет — const ESlateDrawEffect DrawEffects = bInParentEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
126 Объявляет — FMouseDrawInputData MouseDrawInput(Timeline.AsShared(), FPointerEvent() , InGeometry, InCullingRect, OutDrawElements, LayerId, DrawEffects, bInMirrorLabels);
129 Вызывает Drawing::DrawBackground(MouseDrawInput)
132 Объявляет — float MajorTickHeight = Drawing::CalculateTickSize(MouseDrawInput);
134 Объявляет — FDrawTickArgs DrawTickArgs;
135 Записывает в DrawTickArgs.AllottedGeometry значение MouseDrawInput.Geometry
136 Записывает в DrawTickArgs.bMirrorLabels значение bInMirrorLabels
137 Записывает в DrawTickArgs.bOnlyDrawMajorTicks значение false
138 Записывает в DrawTickArgs.TickColor значение TimelineSettings.Settings.TickColor
139 Записывает в DrawTickArgs.TickTextColor значение TimelineSettings.Settings.TickTextColor
140 Записывает в DrawTickArgs.CullingRect значение InCullingRect
141 Записывает в DrawTickArgs.DrawEffects значение MouseDrawInput.DrawEffects
142 Записывает в DrawTickArgs.StartLayer значение MouseDrawInput.LayerId
143 Записывает в DrawTickArgs.TickOffset значение bInMirrorLabels ? 0.f : FMath::Abs(MouseDrawInput.Geometry.GetLocalSize().Y - MajorTickHeight)
144 Записывает в DrawTickArgs.MajorTickHeight значение MajorTickHeight
146 Записывает в MouseDrawInput.LayerId значение Drawing::DrawTicks(MouseDrawInput, DrawTickArgs)
149 Объявляет — static const FName PlayRangeTopL = TEXT("Sequencer.Timeline.PlayRange_Top_L");
150 Объявляет — static const FName PlayRangeBottomL = TEXT("Sequencer.Timeline.PlayRange_Bottom_L");
151 Объявляет — static const FName PlayRangeTopR = TEXT("Sequencer.Timeline.PlayRange_Top_R");
152 Объявляет — static const FName PlayRangeBottomR = TEXT("Sequencer.Timeline.PlayRange_Bottom_R");
154 Объявляет — FPaintPlaybackRangeArgs PlaybackRangeArgs( FAppStyle::GetBrush(PlayRangeTopL), FAppStyle::GetBrush(PlayRangeTopR), 6.f );
159 Записывает в PlaybackRangeArgs.SolidFillOpacity значение 0.f
161 Записывает в MouseDrawInput.LayerId значение DrawPlaybackRangeExcludedRegions(MouseDrawInput.Geometry, InCullingRect, MouseDrawInput.DrawElements, MouseDrawInput.IncrementDrawLayer().LayerId, MouseDrawInput.RangeToScreen, PlaybackRangeArgs )
169 Записывает в MouseDrawInput.LayerId значение DrawSubSequenceRangeExcludedRegions(InGeometry, InCullingRect, MouseDrawInput.DrawElements, MouseDrawInput.IncrementDrawLayer().LayerId, MouseDrawInput.RangeToScreen, PlaybackRangeArgs )
177 Записывает в MouseDrawInput.LayerId значение Drawing::DrawKeys(MouseDrawInput, KeyRenderer, KeyRendererCache, KeyRendererInvalidationFlags )
184 Записывает в MouseDrawInput.LayerId значение DrawPlaybackRangeMarkers(MouseDrawInput.Geometry, InCullingRect, MouseDrawInput.DrawElements, MouseDrawInput.IncrementDrawLayer().LayerId, MouseDrawInput.RangeToScreen, PlaybackRangeArgs )
192 Записывает в MouseDrawInput.LayerId значение DrawSubSequenceRangeMarkers(InGeometry, InCullingRect, MouseDrawInput.DrawElements, MouseDrawInput.IncrementDrawLayer().LayerId, MouseDrawInput.RangeToScreen, PlaybackRangeArgs )
200 Записывает в MouseDrawInput.LayerId значение DrawSubSequenceRangeHashMarks(InGeometry, InCullingRect, MouseDrawInput.DrawElements, MouseDrawInput.IncrementDrawLayer().LayerId, MouseDrawInput.RangeToScreen, PlaybackRangeArgs )
208 Объявляет — const float PrevSoliFillOpacity = PlaybackRangeArgs.SolidFillOpacity;
209 Записывает в PlaybackRangeArgs.SolidFillOpacity значение 0.05f
210 Записывает в MouseDrawInput.LayerId значение DrawSelectionRange(InGeometry, InCullingRect, MouseDrawInput.DrawElements, MouseDrawInput.IncrementDrawLayer().LayerId, MouseDrawInput.RangeToScreen, PlaybackRangeArgs )
219 Записывает в PlaybackRangeArgs.StartBrush значение FAppStyle::GetBrush(PlayRangeBottomL)
220 Записывает в PlaybackRangeArgs.EndBrush значение FAppStyle::GetBrush(PlayRangeBottomR)
221 Записывает в PlaybackRangeArgs.SolidFillOpacity значение PrevSoliFillOpacity
222 Записывает в MouseDrawInput.LayerId значение DrawPlaybackRangeMarkers(MouseDrawInput.Geometry, InCullingRect, MouseDrawInput.DrawElements, MouseDrawInput.IncrementDrawLayer().LayerId, MouseDrawInput.RangeToScreen, PlaybackRangeArgs )
230 Записывает в MouseDrawInput.LayerId значение DrawSubSequenceRangeMarkers(InGeometry, InCullingRect, MouseDrawInput.DrawElements, MouseDrawInput.IncrementDrawLayer().LayerId, MouseDrawInput.RangeToScreen, PlaybackRangeArgs )
238 Записывает в MouseDrawInput.LayerId значение DrawSubSequenceRangeHashMarks(InGeometry, InCullingRect, MouseDrawInput.DrawElements, MouseDrawInput.IncrementDrawLayer().LayerId, MouseDrawInput.RangeToScreen, PlaybackRangeArgs )
246 Записывает в PlaybackRangeArgs.SolidFillOpacity значение 0.05f
247 Записывает в MouseDrawInput.LayerId значение DrawSelectionRange(InGeometry, InCullingRect, MouseDrawInput.DrawElements, MouseDrawInput.IncrementDrawLayer().LayerId, MouseDrawInput.RangeToScreen, PlaybackRangeArgs )
255 Если (SequencerSettings->GetShowMarkedFrames())
257   Записывает в MouseDrawInput.LayerId значение DrawMarkedFrames(InGeometry, MouseDrawInput.RangeToScreen, MouseDrawInput.DrawElements, MouseDrawInput.IncrementDrawLayer().LayerId, MouseDrawInput.DrawEffects, /*bInDrawLabels=*/true )
266 Если (ActiveTool.IsValid())
268   Записывает в MouseDrawInput.LayerId значение ActiveTool->Paint(MouseDrawInput)
271 Если (TimelineSettings.Settings.bShowDragRangeIndicator)
273   Записывает в MouseDrawInput.LayerId значение Drawing::DrawDragRangeIndicator(MouseDrawInput.IncrementDrawLayer())
276 Если (!bHideScrubHandle)
278   Записывает в MouseDrawInput.LayerId значение Drawing::DrawScrubHandle(MouseDrawInput.IncrementDrawLayer())
281 Возвращает MouseDrawInput.IncrementDrawLayer().LayerId
```

<a id="sym-1094812"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OnPaintViewArea

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 284 · function

```
int32 UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OnPaintViewArea(const FGeometry & InGeometry,const FSlateRect & InCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,bool bInEnabled,const FPaintViewAreaArgs & InArgs) const
```

AST · строки 284–385

```
291 Объявляет — const TSharedPtr<ISequencer> Sequencer = Timeline.GetSequencer();
292 Если (!Sequencer.IsValid())
294   Возвращает LayerId
297 Объявляет — const USequencerSettings* const SequencerSettings = Sequencer->GetSequencerSettings();
298 Если (!SequencerSettings)
300   Возвращает LayerId
303 Объявляет — const UToolableTimelineSettings& TimelineSettings = Timeline.GetTimelineSettings();
304 Объявляет — const ESlateDrawEffect DrawEffects = bInEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
305 Объявляет — FMouseDrawInputData MouseDrawInput(Timeline.AsShared(), FPointerEvent() , InGeometry, InCullingRect, OutDrawElements, LayerId, DrawEffects);
308 Если (InArgs.PlaybackRangeArgs.IsSet())
310   Записывает в MouseDrawInput.LayerId значение DrawPlaybackRange(InGeometry, InCullingRect, OutDrawElements, MouseDrawInput.IncrementDrawLayer().LayerId, MouseDrawInput.RangeToScreen, InArgs.PlaybackRangeArgs.GetValue() )
318   Записывает в MouseDrawInput.LayerId значение DrawSubSequenceRange(InGeometry, InCullingRect, OutDrawElements, MouseDrawInput.IncrementDrawLayer().LayerId, MouseDrawInput.RangeToScreen, InArgs.PlaybackRangeArgs.GetValue() )
326   Объявляет — FPaintPlaybackRangeArgs PlaybackRangeArgsCopy = InArgs.PlaybackRangeArgs.GetValue();
327   Записывает в PlaybackRangeArgsCopy.SolidFillOpacity значение 0.f
328   Записывает в MouseDrawInput.LayerId значение DrawSelectionRange(InGeometry, InCullingRect, OutDrawElements, MouseDrawInput.IncrementDrawLayer().LayerId, MouseDrawInput.RangeToScreen, PlaybackRangeArgsCopy )
337 Если (InArgs.bDisplayTickLines)
340   Объявляет — FDrawTickArgs DrawTickArgs;
341   Записывает в DrawTickArgs.AllottedGeometry значение InGeometry
342   Записывает в DrawTickArgs.bMirrorLabels значение false
343   Записывает в DrawTickArgs.bOnlyDrawMajorTicks значение true
344   Записывает в DrawTickArgs.TickColor значение TimelineSettings.Settings.TickColor
345   Записывает в DrawTickArgs.TickTextColor значение TimelineSettings.Settings.TickTextColor
346   Записывает в DrawTickArgs.CullingRect значение InCullingRect
347   Записывает в DrawTickArgs.DrawEffects значение DrawEffects
349   Записывает в DrawTickArgs.StartLayer значение MouseDrawInput.LayerId - 1
351   Записывает в DrawTickArgs.TickOffset значение 0.f
352   Записывает в DrawTickArgs.MajorTickHeight значение InGeometry.GetLocalSize().Y
354   Вызывает Drawing::DrawTicks(MouseDrawInput, DrawTickArgs)
357 Если (SequencerSettings->GetShowMarkedFrames())
359   Записывает в MouseDrawInput.LayerId значение DrawMarkedFrames(InGeometry, MouseDrawInput.RangeToScreen, OutDrawElements, MouseDrawInput.IncrementDrawLayer().LayerId, DrawEffects, false )
368 Записывает в MouseDrawInput.LayerId значение DrawScalingAnchors(InGeometry, MouseDrawInput.RangeToScreen, OutDrawElements, MouseDrawInput.IncrementDrawLayer().LayerId, DrawEffects )
375 Записывает в MouseDrawInput.LayerId значение DrawVerticalFrames(InGeometry, MouseDrawInput.RangeToScreen, OutDrawElements, MouseDrawInput.IncrementDrawLayer().LayerId, DrawEffects )
382 Записывает в MouseDrawInput.LayerId значение Drawing::DrawAreaViewScrubPosition(MouseDrawInput, InArgs.bDisplayScrubPosition)
384 Возвращает MouseDrawInput.LayerId
```

<a id="sym-1094813"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OnMouseButtonDown

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 387 · function

```
FReply UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OnMouseButtonDown(SWidget & OwnerWidget,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 387–532

```
390 Объявляет — FReply OutReply = FReply::Unhandled();
392 Объявляет — const FMouseInputData MouseInput(Timeline.AsShared(), InGeometry, InPointerEvent);
393 Объявляет — const FKey EffectingButton = InPointerEvent.GetEffectingButton();
394 Объявляет — const bool bIsLeftOrMiddleMouse = EffectingButton == EKeys::LeftMouseButton || EffectingButton == EKeys::MiddleMouseButton;
395 Объявляет — const bool bIsNotRightMouse = EffectingButton != EKeys::RightMouseButton;
396 Объявляет — const bool bIsScrubTimeCommandPressed = bIsLeftOrMiddleMouse && CurveEditor::InputState::IsScrubTimeCommandPressed(FSequencerCommands::Get().ScrubTimeViewport);
399 Вызывает ResetMouseDown(InGeometry, InPointerEvent)
400 Вызывает ResetPendingToolActivation()
402 Вызывает HoverTarget.Reset()
403 Записывает в ActiveDragTarget значение bIsScrubTimeCommandPressed ? TOptional<FResolvedDragTarget>() : ResolveDragTarget(MouseInput, /*bInFromTimeSlider=*/true, /*bInUseMouseDownPosition=*/true)
407 Объявляет — const TSharedPtr<IToolableTimelineToolFactory> FactoryToActivate = FindToolFactoryToActivate(MouseInput, /*bInIsDoubleClick=*/false);
410 Объявляет — const bool bControllerDragTarget = ActiveDragTarget.IsSet() && ActiveDragTarget->IsControllerOwned();
411 Объявляет — const bool bControllerOwnedPress = FactoryToActivate.IsValid() || bControllerDragTarget;
412 Объявляет — const bool bToolFactoryOverridesControllerTarget = FactoryToActivate.IsValid() && ActiveDragTarget.IsSet() && ActiveDragTarget->IsScrubber();
415 Объявляет — bool bToolWantsInputPrepass = ActiveTool.IsValid() && ActiveTool->WantsInputPrepass(MouseInput);
418 Если (bToolWantsInputPrepass)
420   Записывает в OutReply значение ActiveTool->OnMouseButtonDown(OwnerWidget, InGeometry, InPointerEvent)
422   Вызывает TryCloseActiveToolRequest()
424   Если (OutReply.IsEventHandled())
426     Вызывает ResetControllerDragTargetForToolOwnership()
427     Возвращает ActiveTool.IsValid() ? OutReply : FReply::Handled().ReleaseMouseCapture()
432 Если (FactoryToActivate.IsValid() && (!bControllerDragTarget || bToolFactoryOverridesControllerTarget))
434   Объявляет — const TSharedRef<FToolableTimelineBaseTool> NewPendingTool = FactoryToActivate->CreateTool(Timeline);
436   Если (NewPendingTool->WantsDeferredDragThresholdActivation())
438     Записывает в PendingToolFactory значение FactoryToActivate
439     Записывает в PendingTool значение NewPendingTool
443     Возвращает FReply::Handled() .CaptureMouse(OwnerWidget.AsShared()) .UseHighPrecisionMouseMovement(OwnerWidget.AsShared()) .PreventThrottling()
449   Объявляет — const FFrameTime InputTickTime = ComputeMouseFrameTime(MouseInput, /*bInCheckSnapping=*/true);
451   Вызывает ActivateTool(NewPendingTool, MouseInput, InputTickTime)
453   Записывает в OutReply значение ActiveTool->OnMouseButtonDown(OwnerWidget, InGeometry, InPointerEvent)
455   Вызывает TryCloseActiveToolRequest()
457   Если (OutReply.IsEventHandled())
459     Вызывает ResetControllerDragTargetForToolOwnership()
460     Возвращает ActiveTool.IsValid() ? OutReply : FReply::Handled().ReleaseMouseCapture()
465 Если (bIsNotRightMouse //!bControllerOwnedPress && ActiveTool.IsValid() && !bToolWantsInputPrepass)
470   Записывает в OutReply значение ActiveTool->OnMouseButtonDown(OwnerWidget, InGeometry, InPointerEvent)
472   Вызывает TryCloseActiveToolRequest()
474   Если (OutReply.IsEventHandled())
476     Вызывает ResetControllerDragTargetForToolOwnership()
477     Возвращает ActiveTool.IsValid() ? OutReply : FReply::Handled().ReleaseMouseCapture()
482 Если (bIsLeftOrMiddleMouse && ActiveDragTarget.IsSet())
484   Если (ActiveDragTarget->IsMark() && !TimeSliderArgs.AreMarkedFramesLocked.Get())
486     Записывает в OutReply значение TryBeginMarkDrag(MouseInput)
487     Если (OutReply.IsEventHandled())
489       Возвращает OutReply
492   Иначе
492     Если (ActiveDragTarget->IsScrubber())
494       Записывает в OutReply значение TryBeginScrub(MouseInput)
495       Если (OutReply.IsEventHandled())
497         Возвращает OutReply
500     Иначе
500       Если (EffectingButton == EKeys::LeftMouseButton && (ActiveDragTarget->IsSelectionRange() || ActiveDragTarget->IsPlaybackRange()))
506         Записывает в LastMousePosition значение MouseDownPosition.GetValue()
508         Возвращает FReply::Handled() .CaptureMouse(OwnerWidget.AsShared()) .UseHighPrecisionMouseMovement(OwnerWidget.AsShared()) .PreventThrottling()
516 Если (bIsLeftOrMiddleMouse && !bControllerOwnedPress)
518   Записывает в OutReply значение TryBeginScrub(MouseInput)
519   Если (OutReply.IsEventHandled())
521     Возвращает OutReply
526 Если (EffectingButton == EKeys::RightMouseButton)
528   Возвращает FSequencerTimeSliderController::OnMouseButtonDown(OwnerWidget, InGeometry, InPointerEvent)
531 Возвращает OutReply
```

<a id="sym-1094814"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OnMouseButtonUp

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 534 · function

```
FReply UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OnMouseButtonUp(SWidget & OwnerWidget,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 534–666

```
537 Объявляет — FReply OutReply = FReply::Unhandled();
539 Объявляет — const FMouseInputData MouseInput(Timeline.AsShared(), InGeometry, InPointerEvent);
540 Объявляет — const FKey EffectingButton = InPointerEvent.GetEffectingButton();
541 Объявляет — const bool bIsNotRightMouse = EffectingButton != EKeys::RightMouseButton;
543 Вызывает UpdateScrubHoveredKeys()
546 Если (bIsNotRightMouse && ActiveTool.IsValid())
548   Записывает в OutReply значение ActiveTool->OnMouseButtonUp(OwnerWidget, InGeometry, InPointerEvent)
550   Вызывает TryCloseActiveToolRequest()
552   Если (OutReply.IsEventHandled())
554     Вызывает ResetInput()
555     Возвращает ActiveTool.IsValid() ? OutReply : FReply::Handled().ReleaseMouseCapture()
560 Если (EffectingButton == EKeys::RightMouseButton)
562   Записывает в OutReply значение OnMouseButtonUp_ContextMenu(OwnerWidget, InGeometry, InPointerEvent)
564   Вызывает TryCloseActiveToolRequest()
566   Если (OutReply.IsEventHandled())
568     Вызывает ResetInput()
569     Возвращает ActiveTool.IsValid() ? OutReply : FReply::Handled().ReleaseMouseCapture()
573 Объявляет — const bool bHasMouseCapture = OwnerWidget.HasMouseCapture();
575 Объявляет — const bool bLeftMouseUp = EffectingButton == EKeys::LeftMouseButton && bHasMouseCapture;
576 Объявляет — const bool bRightMouseUp = EffectingButton == EKeys::RightMouseButton && bHasMouseCapture && TimeSliderArgs.AllowZoom;
577 Объявляет — const bool bMiddleMouseUp = EffectingButton == EKeys::MiddleMouseButton && bHasMouseCapture;
578 Объявляет — const bool bAnyMouseButtonUp = bLeftMouseUp || bMiddleMouseUp || bRightMouseUp;
580 Объявляет — const bool bHasControllerDrag = MouseDragType != DRAG_NONE || ScrubDragOperation.IsSet() || KeyAndMarkDragOperation.IsValid();
583 Объявляет — const bool bHasTransactionalDrag = MouseDragType == DRAG_PLAYBACK_START || MouseDragType == DRAG_PLAYBACK_END || MouseDragType == DRAG_SELECTION_START || MouseDragType == DRAG_SELECTION_END || MouseDragType == DRAG_MARK;
590 Если (!bHasTransactionalDrag && HandleScrubReleaseKeySelection(MouseInput))
592   Вызывает ResetInput()
593   Возвращает FReply::Handled().ReleaseMouseCapture()
596 Если (bAnyMouseButtonUp && PendingTool.IsValid() && ActiveDragTarget.IsSet() && ActiveDragTarget->IsMark())
601   Вызывает FSequencerTimeSliderController::HandleDragMark_NoDragType(ActiveDragTarget->MarkIndex)
603   Если (const TOptional<FFrameNumber> MarkTime = GetMarkFrameNumber(ActiveDragTarget->MarkIndex))
605     Объявляет — const bool bEvaluate = EffectingButton != EKeys::MiddleMouseButton;
606     Вызывает CommitScrubPosition(FFrameTime(MarkTime.GetValue()), /*bIsScrubbing=*/false, bEvaluate)
609   Вызывает EndAnyInProgressTransactionalDrag()
610   Вызывает ResetInput()
611   Возвращает FReply::Handled().ReleaseMouseCapture()
615 Если (bAnyMouseButtonUp && bHasControllerDrag)
617   Если (KeyAndMarkDragOperation.IsValid() && ActiveDragTarget.IsSet() && ActiveDragTarget->IsMark())
619     Объявляет — const FVector2D AccumulatedDelta = KeyAndMarkDragOperation->GetAccumulatedLocalDelta();
620     Объявляет — const bool bDidActuallyDrag = !FMath::IsNearlyZero(AccumulatedDelta.X) || !FMath::IsNearlyZero(AccumulatedDelta.Y);
621     Если (!bDidActuallyDrag)
623       Вызывает FSequencerTimeSliderController::HandleDragMark_NoDragType(ActiveDragTarget->MarkIndex)
625       Если (const TOptional<FFrameNumber> MarkTime = GetMarkFrameNumber(ActiveDragTarget->MarkIndex))
627         Объявляет — const bool bEvaluate = EffectingButton != EKeys::MiddleMouseButton;
628         Вызывает CommitScrubPosition(FFrameTime(MarkTime.GetValue()), /*bIsScrubbing=*/false, bEvaluate)
631       Вызывает EndAnyInProgressTransactionalDrag()
632       Вызывает ResetInput()
633       Возвращает FReply::Handled().ReleaseMouseCapture()
637   Если (bHasTransactionalDrag)
639     Вызывает EndAnyInProgressTransactionalDrag()
640     Вызывает ResetInput()
641     Возвращает FReply::Handled().ReleaseMouseCapture()
644   Объявляет — const FFrameTime MouseTime = ComputeMouseFrameTime(MouseInput, true);
646   Записывает в OutReply значение OnMouseButtonUp_MouseDragType(OwnerWidget, InGeometry, InPointerEvent, MouseInput.RangeToScreen, MouseTime)
648   Если (OutReply.IsEventHandled())
650     Вызывает ResetInput()
651     Возвращает OutReply
657 Если (!bAnyMouseButtonUp && EffectingButton == EKeys::LeftMouseButton && bHasTransactionalDrag)
659   Вызывает EndAnyInProgressTransactionalDrag()
660   Вызывает ResetInput()
661   Возвращает FReply::Handled().ReleaseMouseCapture()
664 Вызывает ResetInput()
665 Возвращает OutReply
```

<a id="sym-1094815"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OnMouseMove

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 668 · function

```
FReply UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OnMouseMove(SWidget & OwnerWidget,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

Возвращает результат OnMouseMoveImpl с аргументами OwnerWidget, InGeometry, InPointerEvent, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 668–672

```
671 Возвращает OnMouseMoveImpl(OwnerWidget, InGeometry, InPointerEvent, true)
```

<a id="sym-1094816"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OnMouseMoveImpl

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 674 · function

```
FReply UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OnMouseMoveImpl(SWidget & OwnerWidget,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent,const bool bInFromTimeSlider)
```

AST · строки 674–811

```
679 Объявляет — const USequencerSettings* const SequencerSettings = Timeline.GetSequencerSettings();
680 Если (!SequencerSettings)
682   Возвращает FReply::Unhandled()
685 Объявляет — const FMouseInputData MouseInput(Timeline.AsShared(), InGeometry, InPointerEvent);
687 Объявляет — FReply OutReply = FReply::Unhandled();
689 Объявляет — const bool bLeftMouseDown = InPointerEvent.IsMouseButtonDown(EKeys::LeftMouseButton);
690 Объявляет — const bool bRightMouseDown = InPointerEvent.IsMouseButtonDown(EKeys::RightMouseButton) && TimeSliderArgs.AllowZoom;
691 Объявляет — const bool bMiddleMouseDown = InPointerEvent.IsMouseButtonDown(EKeys::MiddleMouseButton);
694 Если (ShouldBeginPendingToolActivation(InPointerEvent))
696   Объявляет — const FFrameTime InputTickTime = ComputeMouseFrameTime(MouseInput, /*bInCheckSnapping=*/true);
698   Вызывает ActivateTool(PendingTool.ToSharedRef(), MouseInput, InputTickTime)
700   Объявляет — const FReply BeginReply = ActiveTool->OnMouseButtonDown(OwnerWidget, InGeometry, InPointerEvent);
701   Если (!BeginReply.IsEventHandled())
703     Вызывает DeactivateTool()
704     Возвращает FReply::Unhandled()
710   Вызывает ResetControllerDragTargetForToolOwnership()
716 Если (bRightMouseDown)
718   Записывает в OutReply значение OnMouseMove_RightMouseDown(InGeometry, InPointerEvent, *SequencerSettings)
720 Иначе
720   Если ((bLeftMouseDown || bMiddleMouseDown) && KeyAndMarkDragOperation.IsValid())
722     Вызывает KeyAndMarkDragOperation->UpdateMarkDragAndKeys(MouseInput)
724     Записывает в LastMousePosition значение InPointerEvent.GetScreenSpacePosition()
726     Записывает в OutReply значение FReply::Handled() .CaptureMouse(MouseInput.OwnerWidget) .UseHighPrecisionMouseMovement(MouseInput.OwnerWidget) .PreventThrottling()
731   Иначе
731     Если ((bLeftMouseDown || bMiddleMouseDown) && ScrubDragOperation.IsSet())
733       Вызывает ScrubDragOperation->UpdateDrag(MouseInput)
735       Записывает в LastMousePosition значение InPointerEvent.GetScreenSpacePosition()
737       Объявляет — const FFrameTime ScrubTime = ResolveAndUpdateScrubTime(MouseInput);
738       Если (!LastCommittedScrubTime.IsSet() || LastCommittedScrubTime.GetValue() != ScrubTime)
740         Вызывает CommitScrubPosition(ScrubTime, /*bIsScrubbing=*/true, /*bEvaluate=*/!bMiddleMouseDown)
741         Записывает в LastCommittedScrubTime значение ScrubTime
744       Возвращает FReply::Handled() .CaptureMouse(MouseInput.OwnerWidget) .UseHighPrecisionMouseMovement(MouseInput.OwnerWidget) .PreventThrottling()
749     Иначе
749       Если (bLeftMouseDown || bMiddleMouseDown)
751         Объявляет — const bool bHasDragType = MouseDragType != DRAG_NONE;
752         Объявляет — const bool bIsTargetRangeStartEnd = ActiveDragTarget.IsSet() && (ActiveDragTarget->IsPlaybackRange() || ActiveDragTarget->IsSelectionRange());
754         Объявляет — const bool bShouldRouteRangeDragToBase = MouseDownPosition.IsSet() && (bHasDragType || bIsTargetRangeStartEnd);
756         Если (bShouldRouteRangeDragToBase)
758           Вызывает FSequencerTimeSliderController::OnMouseMove_LeftAndMiddleMouseDown( InGeometry, InPointerEvent, bInFromTimeSlider, MouseInput.RangeToScreen, *SequencerSettings )
766           Возвращает FReply::Handled() .CaptureMouse(MouseInput.OwnerWidget) .UseHighPrecisionMouseMovement(MouseInput.OwnerWidget) .PreventThrottling()
774 Объявляет — const bool bIsDragging = MouseDragType != DRAG_NONE || KeyAndMarkDragOperation.IsValid() || ScrubDragOperation.IsSet();
778 Если (!bIsDragging)
780   Если (CurveEditor::InputState::IsScrubTimeCommandPressed(FSequencerCommands::Get().ScrubTimeViewport))
782     Вызывает HoverTarget.Reset()
783     Записывает в HoverMarkIndex значение INDEX_NONE
784     Вызывает Timeline.GetKeySelection().ClearHoveredKeys()
786   Иначе
788     Записывает в HoverTarget значение ResolveDragTarget(MouseInput, bInFromTimeSlider, /*bInUseMouseDownPosition=*/false)
789     Записывает в HoverMarkIndex значение HoverTarget.IsSet() ? HoverTarget->MarkIndex : INDEX_NONE
791     Объявляет — TSet<FSequencerSelectedKey> NewHoveredKeys;
792     Вызывает GetKeysUnderMouse(MouseInput, InPointerEvent.GetScreenSpacePosition(), NewHoveredKeys)
793     Вызывает Timeline.GetKeySelection().SetHoveredKeys(NewHoveredKeys)
798 Если (ActiveTool.IsValid())
800   Записывает в OutReply значение ActiveTool->OnMouseMove(OwnerWidget, InGeometry, InPointerEvent)
802   Вызывает TryCloseActiveToolRequest()
804   Если (OutReply.IsEventHandled())
806     Возвращает ActiveTool.IsValid() ? OutReply : FReply::Handled().ReleaseMouseCapture()
810 Возвращает OutReply
```

<a id="sym-1094817"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OnMouseButtonDoubleClick

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 813 · function

```
FReply UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OnMouseButtonDoubleClick(SWidget & OwnerWidget,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 813–855

```
815 Объявляет — FReply OutReply = FReply::Unhandled();
818 Если (ActiveTool.IsValid())
820   Записывает в OutReply значение ActiveTool->OnMouseButtonDoubleClick(OwnerWidget, InGeometry, InPointerEvent)
822   Вызывает TryCloseActiveToolRequest()
824   Если (OutReply.IsEventHandled())
826     Возвращает ActiveTool.IsValid() ? OutReply : FReply::Handled().ReleaseMouseCapture()
830 Объявляет — const FMouseInputData MouseInput(Timeline.AsShared(), InGeometry, InPointerEvent);
832 Если (const TSharedPtr<IToolableTimelineToolFactory> FactoryToActivate = FindToolFactoryToActivate(MouseInput, /*bInIsDoubleClick=*/true))
835   Объявляет — const TSharedRef<FToolableTimelineBaseTool> NewTool = FactoryToActivate->CreateTool(Timeline);
836   Объявляет — const FFrameTime InputTickTime = ComputeMouseFrameTime(MouseInput, /*bInCheckSnapping=*/true);
838   Вызывает ActivateTool(NewTool, MouseInput, InputTickTime)
840   Записывает в OutReply значение ActiveTool->OnMouseButtonDoubleClick(OwnerWidget, InGeometry, InPointerEvent)
842   Вызывает TryCloseActiveToolRequest()
844   Если (OutReply.IsEventHandled())
846     Вызывает ResetControllerDragTargetForToolOwnership()
848     Возвращает ActiveTool.IsValid() ? OutReply : FReply::Handled().ReleaseMouseCapture()
851   Вызывает DeactivateTool()
854 Возвращает FSequencerTimeSliderController::OnMouseButtonDoubleClick(OwnerWidget, InGeometry, InPointerEvent)
```

<a id="sym-1094818"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OnMouseEnter

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 857 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OnMouseEnter(SWidget & OwnerWidget,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST с фрагментами · строки 857–867

```
859 Если (ActiveTool.IsValid())
861   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ActiveTool->OnMouseEnter(OwnerWidget, InGeometry, InPointerEvent);
863   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS TryCloseActiveToolRequest();
```

<a id="sym-1094819"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OnMouseLeave

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 869 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OnMouseLeave(SWidget & OwnerWidget,const FPointerEvent & InPointerEvent)
```

AST с фрагментами · строки 869–886

```
871 Вызывает HoverTarget.Reset()
872 Записывает в HoverMarkIndex значение INDEX_NONE
874 Вызывает Timeline.GetKeySelection().ResetHoveredKeysAndSelectionPreview()
876 Вызывает InvalidateKeyRendererKeyState()
878 Если (ActiveTool.IsValid())
880   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ActiveTool->OnMouseLeave(OwnerWidget, InPointerEvent);
882   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS TryCloseActiveToolRequest();
```

<a id="sym-1094820"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OnCursorQuery

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 888 · function

```
FCursorReply UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OnCursorQuery(const SWidget & OwnerWidget,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent) const
```

AST · строки 888–933

```
891 Объявляет — const bool bIsScrubDragging = InPointerEvent.IsMouseButtonDown(EKeys::LeftMouseButton) && CurveEditor::InputState::IsScrubTimeCommandPressed(FSequencerCommands::Get().ScrubTimeViewport);
893 Если (bIsScrubDragging)
895   Возвращает FCursorReply::Cursor(EMouseCursor::ResizeLeftRight)
898 Если (ActiveTool.IsValid())
900   Объявляет — const FCursorReply Reply = ActiveTool->OnCursorQuery(OwnerWidget, InGeometry, InPointerEvent);
901   Если (Reply.IsEventHandled())
903     Возвращает Reply
907 Если (KeyAndMarkDragOperation.IsValid())
909   Возвращает FCursorReply::Cursor(EMouseCursor::ResizeLeftRight)
912 Если (ActiveDragTarget.IsSet())
914   Если (ActiveDragTarget->IsMark() || ActiveDragTarget->IsPlaybackRange() || ActiveDragTarget->IsSelectionRange())
918     Возвращает FCursorReply::Cursor(EMouseCursor::ResizeLeftRight)
922 Если (HoverTarget.IsSet())
924   Если (HoverTarget->IsMark() || HoverTarget->IsPlaybackRange() || HoverTarget->IsSelectionRange())
928     Возвращает FCursorReply::Cursor(EMouseCursor::ResizeLeftRight)
932 Возвращает FCursorReply::Unhandled()
```

<a id="sym-1094821"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OnKeyDown

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 935 · function

```
FReply UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OnKeyDown(SWidget & OwnerWidget,const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

AST с фрагментами · строки 935–957

```
937 Если (ActiveTool.IsValid())
939   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const FReply Reply = ActiveTool->OnKeyDown(OwnerWidget, InGeometry, InKeyEvent);
941   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS TryCloseActiveToolRequest();
945   Если (Reply.IsEventHandled())
947     Возвращает Reply
951 Если (Timeline.GetCommandList()->ProcessCommandBindings(InKeyEvent))
953   Возвращает FReply::Handled()
956 Возвращает FReply::Unhandled()
```

<a id="sym-1094822"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OnKeyUp

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 959 · function

```
FReply UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OnKeyUp(SWidget & OwnerWidget,const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

AST с фрагментами · строки 959–976

```
961 Если (ActiveTool.IsValid())
963   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const FReply Reply = ActiveTool->OnKeyUp(OwnerWidget, InGeometry, InKeyEvent);
965   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS TryCloseActiveToolRequest();
969   Если (Reply.IsEventHandled())
971     Возвращает Reply
975 Возвращает FReply::Unhandled()
```

<a id="sym-1094823"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OnFocusLost

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 978 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OnFocusLost(SWidget & OwnerWidget,const FFocusEvent & InFocusEvent)
```

AST · строки 978–984

```
980 Если (ActiveTool.IsValid())
982   Вызывает ActiveTool->OnFocusLost(OwnerWidget, InFocusEvent)
```

<a id="sym-1094824"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OpenContextMenu

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 986 · function

```
TSharedPtr<SWidget> UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OpenContextMenu(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 986–1024

```
988 Объявляет — const FMouseInputData MouseInput(Timeline.AsShared(), InGeometry, InPointerEvent);
990 Если (const TSharedPtr<FSequencer> Sequencer = Timeline.GetSequencer())
992   Объявляет — TSet<FSequencerSelectedKey> KeysUnderMouse;
993   Вызывает GetKeysUnderMouse(MouseInput, InPointerEvent.GetScreenSpacePosition(), KeysUnderMouse)
995   Объявляет — FToolableTimelineKeySelection& KeySelection = Timeline.GetKeySelection();
996   Объявляет — const USequencerSettings* const SequencerSettings = Timeline.GetSequencerSettings();
998   Объявляет — const bool bShouldSelectRightClickedKeys = SequencerSettings && SequencerSettings->IsSimpleView() && !Utils::ShouldUseControlModifierToMoveKeys() && !KeysUnderMouse.IsEmpty();
1003   Если (bShouldSelectRightClickedKeys)
1005     Объявляет — const TSet<FSequencerSelectedKey> SelectedKeys = KeySelection.GetSelectedKeys();
1008     Если (KeysUnderMouse.Intersect(SelectedKeys).Num() == 0)
1010       Вызывает KeySelection.SelectKeys(KeysUnderMouse, /*bInAddToSelection=*/false)
1015   Объявляет — const TSet<FSequencerSelectedKey> SelectedKeys = Timeline.GetKeySelection().GetSelectedKeys();
1017   Если (!KeysUnderMouse.IsEmpty() && KeysUnderMouse.Intersect(SelectedKeys).Num() > 0)
1019     Возвращает FToolableTimelineKeyContextMenu::GenerateWidget(MouseInput)
1023 Возвращает FToolableTimelineMenu::GenerateWidget(MouseInput)
```

<a id="sym-1094825"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetActiveTool

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 1026 · function

```
TSharedPtr<FToolableTimelineBaseTool> UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetActiveTool() const
```

AST · строки 1026–1029

```
1028 Возвращает ActiveTool
```

<a id="sym-1094826"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::ActivateTool

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 1031 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::ActivateTool(const TSharedRef<FToolableTimelineBaseTool> & InTool,const FMouseInputData & InMouseInput,const FFrameTime & InInputTickTime)
```

AST · строки 1031–1050

```
1034 Если (ActiveTool.IsValid())
1036   Вызывает DeactivateTool()
1039 Записывает в ActiveTool значение InTool
1041 Вызывает ActiveTool->BindCommands(Timeline.GetCommandList())
1042 Вызывает ActiveTool->OnToolClosed().AddSP(this, &FToolableTimeSliderController::DeactivateTool)
1043 Вызывает ActiveTool->NotifyToolActivated(InMouseInput, InInputTickTime)
1045 Вызывает Timeline.NotifyToolActivated()
1047 Записывает в bHideScrubHandle значение ActiveTool->ShouldHideScrubberOnActivation()
1049 Вызывает ResetPendingToolActivation()
```

<a id="sym-1094827"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::DeactivateTool

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 1052 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::DeactivateTool()
```

AST · строки 1052–1069

```
1054 Если (ActiveTool.IsValid())
1056   Вызывает ActiveTool->OnToolClosed().RemoveAll(this)
1057   Вызывает ActiveTool->UnbindCommands(Timeline.GetCommandList())
1058   Вызывает ActiveTool->NotifyToolDeactivated()
1060   Вызывает Timeline.NotifyToolDeactivated()
1062   Вызывает ActiveTool.Reset()
1064   Вызывает Timeline.KeySelection.ClearHoveredKeys()
1065   Вызывает Timeline.KeySelection.ClearSelectionPreview()
1068 Записывает в bHideScrubHandle значение false
```

<a id="sym-1094828"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetMajorTickDrawSize

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 1071 · function

```
double UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetMajorTickDrawSize() const
```

AST · строки 1071–1081

```
1073 Если (FontMeasureService.IsValid())
1075   Объявляет — const double FontSize = Timeline.GetTimelineSettings().Settings.MajorTickFontSize;
1076   Объявляет — const FSlateFontInfo TickFrameFont = FCoreStyle::GetDefaultFontStyle(TEXT("Regular"), FontSize);
1077   Объявляет — const FVector2d TextDrawSize = FontMeasureService->Measure(TEXT("0"), TickFrameFont);
1078   Возвращает TextDrawSize.Y + (Drawing::Constants::FrameLabelOffset.Y * 2.)
1080 Возвращает 0.
```

<a id="sym-1094829"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::IsDragging

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 1083 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::IsDragging() const
```

AST · строки 1083–1088

```
1085 Возвращает KeyAndMarkDragOperation.IsValid() || ScrubDragOperation.IsSet() || MouseDragType != DRAG_NONE
```

<a id="sym-1094830"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetScrubDragOperation

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 1090 · function

```
const TOptional<FToolableTimelineScrubDragOperation> & UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetScrubDragOperation() const
```

Границы Ctags · строки 1090–1093

```
1092 Возвращает ScrubDragOperation
```

<a id="sym-1094831"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::IsScrubHandleHidden

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 1095 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::IsScrubHandleHidden() const
```

AST · строки 1095–1098

```
1097 Возвращает bHideScrubHandle
```

<a id="sym-1094832"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetGridMetrics

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 1100 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetGridMetrics(const FGeometry & InGeometry,double & OutMajorGridStep,int32 & OutMinorDivisions) const
```

AST · строки 1100–1134

```
1102 Объявляет — const TSharedPtr<FSequencer> Sequencer = Timeline.GetSequencer();
1103 Если (!Sequencer.IsValid())
1105   Возвращает false
1108 Объявляет — const TSharedPtr<INumericTypeInterface<double>> NumericTypeInterface = Sequencer->GetNumericTypeInterface();
1109 Если (!NumericTypeInterface.IsValid())
1111   Возвращает false
1114 Объявляет — const float LocalWidth = InGeometry.GetLocalSize().X;
1115 Если (LocalWidth <= 0)
1117   Возвращает false
1120 Объявляет — const UToolableTimelineSettings& TimelineSettings = Timeline.GetTimelineSettings();
1121 Объявляет — const FFrameRate FocusedDisplayRate = Sequencer->GetFocusedDisplayRate();
1122 Объявляет — const TRange<double> ViewRange = GetViewRange();
1124 Объявляет — const double ViewStart = ViewRange.GetLowerBoundValue();
1125 Объявляет — const double ViewEnd = ViewRange.GetUpperBoundValue();
1127 Возвращает FocusedDisplayRate.ComputeGridSpacing( LocalWidth / (ViewEnd - ViewStart), OutMajorGridStep, OutMinorDivisions, TimelineSettings.Settings.MinMinorTickSize, TimelineSettings.Settings.DesiredMajorTickSize )
```

<a id="sym-1094833"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::IsSnapEnabled

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 1136 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::IsSnapEnabled() const
```

AST · строки 1136–1140

```
1138 Объявляет — const USequencerSettings* const SequencerSettings = Timeline.GetSequencerSettings();
1139 Возвращает SequencerSettings ? SequencerSettings->GetIsSnapEnabled() : false
```

<a id="sym-1094834"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetScrubPixelMetrics

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 1142 · function

```
FToolableTimeSliderController::FScrubberMetrics UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetScrubPixelMetrics(const FQualifiedFrameTime & InScrubTime,const FScrubRangeToScreen & InRangeToScreen,const float InDilationPixels) const
```

AST · строки 1142–1186

```
1145 Объявляет — const TSharedPtr<FSequencer> Sequencer = Timeline.GetSequencer();
1146 Если (!Sequencer.IsValid())
1148   Возвращает FScrubberMetrics()
1151 Объявляет — static constexpr float MinScrubSize = 1.f;
1152 Объявляет — static constexpr float HalfMinScrubSize = MinScrubSize * .5f;
1154 Объявляет — const UToolableTimelineSettings& TimelineSettings = Timeline.GetTimelineSettings();
1155 Объявляет — const FFrameRate DisplayRate = GetDisplayRate();
1156 Объявляет — const FFrameNumber Frame = InScrubTime.ConvertTo(DisplayRate).FloorToFrame();
1158 Объявляет — float FrameStartPixel = InRangeToScreen.InputToLocalX(Frame / DisplayRate);
1159 Объявляет — float FrameEndPixel = InRangeToScreen.InputToLocalX((Frame + 1) / DisplayRate);
1161 Объявляет — const float RoundedStartPixel = FMath::RoundToInt(FrameStartPixel);
1163 Записывает в FrameStartPixel значение RoundedStartPixel
1164 Обновляет FrameEndPixel операцией -= с (FrameStartPixel - RoundedStartPixel)
1165 Записывает в FrameEndPixel значение FMath::Max(FrameEndPixel, FrameStartPixel + 1)
1167 Объявляет — FScrubberMetrics Metrics;
1170 Записывает в Metrics.FrameExtentsPx значение TRange<float>(FrameStartPixel - InDilationPixels, FrameEndPixel + InDilationPixels)
1173 Записывает в Metrics.Style значение Sequencer->GetScrubStyle()
1176 Записывает в Metrics.bDrawExtents значение true
1178 Объявляет — const float ScrubPixel = InRangeToScreen.InputToLocalX(InScrubTime.AsSeconds());
1180 Записывает в Metrics.HandleRangePx значение TimelineSettings.Settings.bDrawWholeFrameScrubber ? Metrics.FrameExtentsPx : TRange<float>(ScrubPixel - HalfMinScrubSize - InDilationPixels , ScrubPixel + HalfMinScrubSize + InDilationPixels)
1185 Возвращает Metrics
```

<a id="sym-1094835"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::TryBeginScrub

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 1188 · function

```
FReply UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::TryBeginScrub(const FMouseInputData & InMouseInput)
```

AST · строки 1188–1230

```
1190 Если (!bMouseDownInRegion || MouseDragType != DRAG_NONE)
1192   Возвращает FReply::Unhandled()
1195 Если (ActiveDragTarget.IsSet())
1197   Если (ActiveDragTarget->IsSelectionRange() || ActiveDragTarget->IsPlaybackRange() || ActiveDragTarget->IsMark())
1201     Возвращает FReply::Unhandled()
1207 Если (Timeline.GetTimelineSettings().Settings.bClearSelectionOnScrub)
1209   Объявляет — TSet<FSequencerSelectedKey> KeysUnderMouse;
1210   Вызывает GetKeysUnderMouse(InMouseInput, InMouseInput.PointerEvent.GetScreenSpacePosition(), KeysUnderMouse)
1211   Если (KeysUnderMouse.IsEmpty())
1213     Вызывает Timeline.GetKeySelection().ClearSelectedKeys()
1217 Вызывает ClearMarkSelection()
1219 Записывает в LastMousePosition значение InMouseInput.PointerEvent.GetScreenSpacePosition()
1220 Записывает в MouseDragType значение DRAG_SCRUBBING_TIME
1221 Записывает в bHideScrubHandle значение false
1222 Вызывает ScrubDragOperation.Emplace(InMouseInput, GetViewRange())
1224 Вызывает TimeSliderArgs.OnBeginScrubberMovement.ExecuteIfBound()
1226 Возвращает FReply::Handled() .CaptureMouse(InMouseInput.OwnerWidget) .UseHighPrecisionMouseMovement(InMouseInput.OwnerWidget) .PreventThrottling()
```

<a id="sym-1094836"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::TryBeginMarkDrag

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 1232 · function

```
FReply UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::TryBeginMarkDrag(const FMouseInputData & InMouseInput)
```

AST · строки 1232–1262

```
1234 Объявляет — const TSharedPtr<FSequencerSelection> SequencerSelection = GetSequencerSelection();
1235 Если (!SequencerSelection.IsValid() || !ActiveDragTarget.IsSet() || !ActiveDragTarget->IsMark())
1239   Возвращает FReply::Unhandled()
1242 Объявляет — FMarkedFrameSelection& MarkedFrameSelection = SequencerSelection->MarkedFrames;
1244 Объявляет — const bool bToggleSelection = InMouseInput.PointerEvent.IsControlDown() || InMouseInput.PointerEvent.IsShiftDown();
1246 Объявляет — const bool bMarkAlreadySelected = MarkedFrameSelection.IsSelected(ActiveDragTarget->MarkIndex);
1247 Если (!bToggleSelection && !bMarkAlreadySelected)
1249   Вызывает MarkedFrameSelection.Empty()
1250   Вызывает MarkedFrameSelection.Select(ActiveDragTarget->MarkIndex)
1253 Записывает в LastMousePosition значение InMouseInput.PointerEvent.GetScreenSpacePosition()
1254 Записывает в MouseDragType значение DRAG_MARK
1255 Вызывает TimeSliderArgs.OnMarkBeginDrag.ExecuteIfBound()
1256 Записывает в KeyAndMarkDragOperation значение MakeUnique<FToolableTimelineKeyAndMarkDragOperation<FChannelKeyCache>>(InMouseInput, GetViewRange(), ActiveDragTarget->MarkIndex)
1258 Возвращает FReply::Handled() .CaptureMouse(InMouseInput.OwnerWidget) .UseHighPrecisionMouseMovement(InMouseInput.OwnerWidget) .PreventThrottling()
```

<a id="sym-1094837"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetSequencerViewModel

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 1264 · function

```
TSharedPtr<FSequencerEditorViewModel> UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetSequencerViewModel() const
```

AST · строки 1264–1268

```
1266 Объявляет — const TSharedPtr<FSequencer> Sequencer = Timeline.GetSequencer();
1267 Возвращает Sequencer.IsValid() ? Sequencer->GetViewModel() : nullptr
```

<a id="sym-1094838"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetSequencerSelection

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 1270 · function

```
TSharedPtr<FSequencerSelection> UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetSequencerSelection() const
```

AST · строки 1270–1274

```
1272 Объявляет — const TSharedPtr<FSequencerEditorViewModel> ViewModel = GetSequencerViewModel();
1273 Возвращает ViewModel.IsValid() ? ViewModel->GetSelection() : nullptr
```

<a id="sym-1094839"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetRootSequenceModel

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 1276 · function

```
TSharedPtr<FSequenceModel> UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetRootSequenceModel() const
```

AST · строки 1276–1280

```
1278 Объявляет — const TSharedPtr<FSequencerEditorViewModel> ViewModel = GetSequencerViewModel();
1279 Возвращает ViewModel.IsValid() ? ViewModel->GetRootSequenceModel() : nullptr
```

<a id="sym-1094840"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetScrubWholeFrameRange

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 1282 · function

```
TRange<FFrameNumber> UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetScrubWholeFrameRange() const
```

AST · строки 1282–1295

```
1284 Объявляет — const TSharedRef<FToolableTimeSliderController> TimeSliderController = Timeline.GetTimeSliderController();
1285 Объявляет — const FFrameRate TickResolution = TimeSliderController->GetTickResolution();
1286 Объявляет — const FFrameRate DisplayRate = TimeSliderController->GetDisplayRate();
1288 Объявляет — const FFrameTime ScrubTimeTick = TimeSliderController->GetScrubPosition();
1291 Объявляет — const FFrameTime ScrubTimeDisplay = FFrameRate::TransformTime(ScrubTimeTick, TickResolution, DisplayRate);
1292 Объявляет — const FFrameNumber DisplayFrame = ScrubTimeDisplay.FloorToFrame();
1294 Возвращает Utils::MakeTickRangeFromDisplayFrame(DisplayFrame, DisplayRate, TickResolution)
```

<a id="sym-1094841"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::SnapFrameTimeToDisplayFrame

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 1297 · function

```
FFrameTime UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::SnapFrameTimeToDisplayFrame(const FFrameTime & InTickTime) const
```

AST · строки 1297–1306

```
1299 Объявляет — const FFrameRate TickResolution = GetTickResolution();
1300 Объявляет — const FFrameRate DisplayRate = GetDisplayRate();
1302 Объявляет — const FFrameTime DisplayTime = FFrameRate::TransformTime(InTickTime, TickResolution, DisplayRate);
1303 Объявляет — const FFrameNumber SnappedDisplayFrame = DisplayTime.RoundToFrame();
1305 Возвращает FFrameRate::TransformTime(FFrameTime(SnappedDisplayFrame), DisplayRate, TickResolution)
```

<a id="sym-1094842"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::ResetInput

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 1308 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::ResetInput()
```

AST · строки 1308–1327

```
1310 Вызывает ResetMouseInput()
1312 Записывает в MouseDragType значение DRAG_NONE
1313 Записывает в DistanceDragged значение 0.f
1315 Вызывает ScrubDragOperation.Reset()
1316 Вызывает KeyAndMarkDragOperation.Reset()
1318 Записывает в bHideScrubHandle значение false
1320 Вызывает ActiveDragTarget.Reset()
1321 Вызывает HoverTarget.Reset()
1322 Вызывает LastCommittedScrubTime.Reset()
1324 Вызывает ResetPendingToolActivation()
1326 Вызывает Timeline.GetKeySelection().ResetHoveredKeysAndSelectionPreview()
```

<a id="sym-1094843"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::EndAnyInProgressTransactionalDrag

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 1329 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::EndAnyInProgressTransactionalDrag()
```

AST · строки 1329–1353

```
1331 Выбор ветви — switch (MouseDragType)
1333   Ветка DRAG_PLAYBACK_START
1334   Ветка DRAG_PLAYBACK_END
1335     Вызывает TimeSliderArgs.OnPlaybackRangeEndDrag.ExecuteIfBound()
1336     Выходит из ближайшего цикла или switch — break;
1338   Ветка DRAG_SELECTION_START
1339   Ветка DRAG_SELECTION_END
1340     Вызывает TimeSliderArgs.OnSelectionRangeEndDrag.ExecuteIfBound()
1341     Выходит из ближайшего цикла или switch — break;
1343   Ветка DRAG_MARK
1344     Вызывает TimeSliderArgs.OnMarkEndDrag.ExecuteIfBound()
1345     Выходит из ближайшего цикла или switch — break;
1347   Ветка default
1348     Выходит из ближайшего цикла или switch — break;
1351 Записывает в MouseDragType значение DRAG_NONE
1352 Записывает в bMouseDownInRegion значение false
```

<a id="sym-1094844"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::ComputeMouseFrameTime

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 1355 · function

```
FFrameTime UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::ComputeMouseFrameTime(const FMouseInputData & InMouseInput,const bool bInCheckSnapping) const
```

AST · строки 1355–1383

```
1357 Если (ScrubDragOperation.IsSet())
1359   Объявляет — const double LocalX = ScrubDragOperation->GetVirtualLocalPosition().X;
1360   Объявляет — const double MouseValue = InMouseInput.RangeToScreen.LocalXToInput(LocalX);
1362   Если (bInCheckSnapping)
1364     Если (const TSharedPtr<FSequencer> Sequencer = Timeline.GetSequencer())
1366       Объявляет — const USequencerSettings* const SequencerSettings = Sequencer->GetSequencerSettings();
1367       Если (SequencerSettings && SequencerSettings->GetForceWholeFrames())
1369         Объявляет — const FFrameNumber SnappedFrameNumber = (MouseValue * GetDisplayRate()).FloorToFrame();
1370         Объявляет — const FQualifiedFrameTime RoundedPlayFrame(SnappedFrameNumber, GetDisplayRate());
1371         Возвращает RoundedPlayFrame.ConvertTo(GetTickResolution())
1376   Возвращает MouseValue * GetTickResolution()
1379 Возвращает ComputeFrameTimeFromMouse(InMouseInput.Geometry , InMouseInput.PointerEvent.GetScreenSpacePosition() , InMouseInput.RangeToScreen , bInCheckSnapping)
```

<a id="sym-1094845"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::TryCloseActiveToolRequest

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 1385 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::TryCloseActiveToolRequest()
```

AST · строки 1385–1397

```
1387 Объявляет — bool bToolWasDeactivated = false;
1389 Если (ActiveTool.IsValid() && ActiveTool->IsCloseRequested())
1391   Вызывает DeactivateTool()
1393   Записывает в bToolWasDeactivated значение true
1396 Возвращает bToolWasDeactivated
```

<a id="sym-1094846"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::ResolveDragTarget

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 1399 · function

```
FToolableTimeSliderController::FResolvedDragTarget UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::ResolveDragTarget(const FMouseInputData & InMouseInput,const bool bInFromTimeSlider,const bool bUseMouseDownPosition) const
```

AST · строки 1399–1484

```
1402 Объявляет — FResolvedDragTarget Result;
1404 Объявляет — const FVector2D ScreenPosition = (bUseMouseDownPosition && MouseDownPosition.IsSet()) ? MouseDownPosition.GetValue() : InMouseInput.PointerEvent.GetScreenSpacePosition();
1406 Объявляет — const float MousePixel = InMouseInput.Geometry.AbsoluteToLocal(ScreenPosition).X;
1407 Объявляет — const bool bHitScrubber = GetHitTestScrubPixelMetrics(InMouseInput.RangeToScreen).HandleRangePx.Contains(MousePixel);
1410 Если (ActiveTool.IsValid())
1412   Записывает в Result.bToolHasPriorityHit значение ActiveTool->WantsPriorityOverControllerHit(InMouseInput)
1414   Если (Result.bToolHasPriorityHit && ActiveTool->HasHoverHit())
1416     Записывает в Result.HitType значение EResolvedMouseHit::Tool
1417     Возвращает Result
1421 Объявляет — const FFrameRate TickResolution = GetTickResolution();
1422 Объявляет — const TRange<double> SelectionRange = TimeSliderArgs.SelectionRange.Get() / TickResolution;
1424 Если (!bHitScrubber && !SelectionRange.IsEmpty())
1426   Если (HitTestRangeEnd(InMouseInput.RangeToScreen, SelectionRange, MousePixel))
1428     Записывает в Result.HitType значение EResolvedMouseHit::SelectionEnd
1429     Возвращает Result
1432   Если (HitTestRangeStart(InMouseInput.RangeToScreen, SelectionRange, MousePixel))
1434     Записывает в Result.HitType значение EResolvedMouseHit::SelectionStart
1435     Возвращает Result
1439 Объявляет — const TRange<double> PlaybackRange = TimeSliderArgs.PlaybackRange.Get() / TickResolution;
1441 Если (!bHitScrubber && !TimeSliderArgs.IsPlaybackRangeLocked.Get())
1443   Если (HitTestRangeEnd(InMouseInput.RangeToScreen, PlaybackRange, MousePixel))
1445     Записывает в Result.HitType значение EResolvedMouseHit::PlaybackEnd
1446     Возвращает Result
1449   Если (HitTestRangeStart(InMouseInput.RangeToScreen, PlaybackRange, MousePixel))
1451     Записывает в Result.HitType значение EResolvedMouseHit::PlaybackStart
1452     Возвращает Result
1456 Если (!bHitScrubber && !TimeSliderArgs.AreMarkedFramesLocked.Get() && HitTestMark(InMouseInput.Geometry, InMouseInput.RangeToScreen, MousePixel, bInFromTimeSlider, &Result.MarkIndex))
1460   Записывает в Result.HitType значение EResolvedMouseHit::Mark
1461   Возвращает Result
1464 Если (ActiveTool.IsValid() && ActiveTool->HasHoverHit())
1466   Записывает в Result.HitType значение EResolvedMouseHit::Tool
1467   Возвращает Result
1470 Вызывает GetKeysAtPixelX(InMouseInput, MousePixel, Result.HoveredKeys)
1471 Если (Result.HoveredKeys.Num() > 0)
1473   Записывает в Result.HitType значение EResolvedMouseHit::Key
1474   Возвращает Result
1477 Если (bHitScrubber)
1479   Записывает в Result.HitType значение EResolvedMouseHit::Scrubber
1480   Возвращает Result
1483 Возвращает Result
```

<a id="sym-1094847"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::ReinitializeKeyRenderer

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 1486 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::ReinitializeKeyRenderer(const TSet<TWeakViewModelPtr<FChannelModel>> & InWeakViewModels)
```

AST · строки 1486–1512

```
1488 Объявляет — TSet<FWeakViewModelPtr> ViewModels;
1489 Вызывает ViewModels.Reserve(InWeakViewModels.Num())
1491 Объявляет — TMap<uint32, uint32> GroupIDsByModelID;
1492 Вызывает GroupIDsByModelID.Reserve(InWeakViewModels.Num())
1496 Перебор — for (const TWeakViewModelPtr<FChannelModel>& WeakChannelModel : InWeakViewModels)
1498   Если (const TViewModelPtr<FChannelModel> ChannelModel = WeakChannelModel.Pin())
1500     Объявляет — const TViewModelPtr<FCategoryModel> CategoryModel = ChannelModel->FindAncestorOfType<FCategoryModel>();
1501     Объявляет — const uint32 FullViewPartialKeyGroupID = CategoryModel.IsValid() ? CategoryModel->GetModelID() : ChannelModel->GetModelID();
1504     Вызывает ViewModels.Add(ChannelModel.AsModel())
1505     Вызывает GroupIDsByModelID.Add(ChannelModel->GetModelID(), FullViewPartialKeyGroupID)
1509 Вызывает KeyRenderer.InitializeGrouped(ViewModels, MoveTemp(GroupIDsByModelID))
1511 Вызывает InvalidateKeyRendererCache()
```

<a id="sym-1094848"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetKeysUnderMouse

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 1514 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetKeysUnderMouse(const FMouseInputData & InMouseInput,const FVector2D & InMousePosition,TSet<FSequencerSelectedKey> & OutKeys) const
```

AST · строки 1514–1605

```
1517 Если (!KeyRendererCache.IsSet())
1519   Завершает вызов без значения
1522 Объявляет — const UToolableTimelineSettings& TimelineSettings = Timeline.GetTimelineSettings();
1523 Объявляет — const FVector2D MousePixel = InMouseInput.Geometry.AbsoluteToLocal(InMousePosition);
1524 Объявляет — const float LocalHeight = InMouseInput.Geometry.GetLocalSize().Y;
1526 Объявляет — float KeyTop = 0.f;
1527 Объявляет — float KeyBottom = LocalHeight;
1529 Выбор ветви — switch (TimelineSettings.Settings.KeyDrawStyle)
1531   Ветка EKeyRendererStyleConfig::Line
1532     Выбор ветви — switch (TimelineSettings.Settings.LabelVerticalAlignment)
1534       Ветка VAlign_Fill
1535         Записывает в KeyTop значение 0.f
1536         Выходит из ближайшего цикла или switch — break;
1537       Ветка VAlign_Center
1538         Записывает в KeyTop значение (LocalHeight - KeyRendererCache->KeySizePx.Y) * .5f
1539         Выходит из ближайшего цикла или switch — break;
1540       Ветка default
1541       Ветка VAlign_Top
1542         Записывает в KeyTop значение LocalHeight - KeyRendererCache->KeySizePx.Y
1543         Выходит из ближайшего цикла или switch — break;
1544       Ветка VAlign_Bottom
1545         Записывает в KeyTop значение 0.f
1546         Выходит из ближайшего цикла или switch — break;
1548     Записывает в KeyBottom значение KeyTop + KeyRendererCache->KeySizePx.Y
1549     Выходит из ближайшего цикла или switch — break;
1551   Ветка EKeyRendererStyleConfig::FrameBlock
1553     Объявляет — static constexpr float BlockPadding = 1.f;
1555     Выбор ветви — switch (TimelineSettings.Settings.LabelVerticalAlignment)
1557       Ветка default
1558       Ветка VAlign_Fill
1559       Ветка VAlign_Center
1560         Записывает в KeyTop значение BlockPadding
1561         Выходит из ближайшего цикла или switch — break;
1562       Ветка VAlign_Top
1563         Записывает в KeyTop значение GetMajorTickDrawSize() + BlockPadding
1564         Выходит из ближайшего цикла или switch — break;
1565       Ветка VAlign_Bottom
1566         Записывает в KeyTop значение BlockPadding
1567         Выходит из ближайшего цикла или switch — break;
1570     Записывает в KeyBottom значение KeyTop + KeyRendererCache->KeySizePx.Y
1571     Выходит из ближайшего цикла или switch — break;
1574   Ветка default
1575   Ветка EKeyRendererStyleConfig::Circle
1576   Ветка EKeyRendererStyleConfig::Diamond
1578     Объявляет — float KeyCenterY = LocalHeight * .5f;
1580     Выбор ветви — switch (TimelineSettings.Settings.LabelVerticalAlignment)
1582       Ветка default
1583       Ветка VAlign_Fill
1584       Ветка VAlign_Center
1585         Выходит из ближайшего цикла или switch — break;
1586       Ветка VAlign_Top
1587         Обновляет KeyCenterY операцией += с GetMajorTickDrawSize() * .5f
1588         Выходит из ближайшего цикла или switch — break;
1589       Ветка VAlign_Bottom
1590         Обновляет KeyCenterY операцией -= с GetMajorTickDrawSize() * .5f
1591         Выходит из ближайшего цикла или switch — break;
1594     Объявляет — const float HalfKeyHeight = KeyRendererCache->KeySizePx.Y * .5f;
1595     Записывает в KeyTop значение KeyCenterY - HalfKeyHeight
1596     Записывает в KeyBottom значение KeyCenterY + HalfKeyHeight
1597     Выходит из ближайшего цикла или switch — break;
1601 Если (MousePixel.Y >= KeyTop && MousePixel.Y <= KeyBottom)
1603   Вызывает GetKeysAtPixelX(InMouseInput, MousePixel.X, OutKeys)
```

<a id="sym-1094849"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetKeysAtPixelX

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 1607 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetKeysAtPixelX(const FMouseInputData & InMouseInput,const float InLocalMousePixelX,TSet<FSequencerSelectedKey> & OutKeys) const
```

AST · строки 1607–1622

```
1610 Объявляет — const FFrameRate TickResolution = GetTickResolution();
1612 Объявляет — TArray<FKeyRenderer::FKeysForModel> Results;
1613 Объявляет — const bool bLeftAlignHit = Timeline.GetTimelineSettings().Settings.KeyDrawStyle == EKeyRendererStyleConfig::FrameBlock;
1616 Объявляет — const double MouseSeconds = InMouseInput.RangeToScreen.LocalXToInput(InLocalMousePixelX);
1617 Объявляет — const FFrameTime MouseFrame = MouseSeconds * TickResolution;
1619 Вызывает KeyRenderer.HitTestKeys(MouseFrame, Results, bLeftAlignHit)
1621 Записывает в OutKeys значение Utils::KeyRendererResultToSelectedKeys(Results)
```

<a id="sym-1094850"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetPlayheadScrubRange

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 1624 · function

```
TRange<FFrameNumber> UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetPlayheadScrubRange() const
```

AST · строки 1624–1639

```
1626 Объявляет — const TSharedPtr<ISequencer> Sequencer = Timeline.GetSequencer();
1627 Если (!Sequencer.IsValid())
1629   Возвращает TRange<FFrameNumber>::Empty()
1632 Объявляет — const USequencerSettings* const SequencerSettings = Sequencer->GetSequencerSettings();
1633 Если (!SequencerSettings)
1635   Возвращает TRange<FFrameNumber>::Empty()
1638 Возвращает SequencerSettings->GetPlayheadScrubbingRange(Sequencer)
```

<a id="sym-1094851"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::ShouldUseVirtualScrubCoordinates

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 1641 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::ShouldUseVirtualScrubCoordinates(const FMouseInputData & InMouseInput,const TRange<FFrameNumber> & InScrubRange) const
```

AST · строки 1641–1693

```
1644 Если (!Timeline.GetTimelineSettings().Settings.bUseVirtualScrub)
1646   Возвращает false
1649 Если (!FToolableTimelineBaseTool::IsValidToolRange(InScrubRange))
1651   Возвращает true
1654 Объявляет — const FFrameRate TickResolution = GetTickResolution();
1655 Объявляет — const TRange<double> ViewRange = GetViewRange();
1657 Объявляет — const double ViewStartSeconds = ViewRange.GetLowerBoundValue();
1658 Объявляет — const double ViewEndSeconds = ViewRange.GetUpperBoundValue();
1660 Объявляет — const double RangeMinSeconds = InScrubRange.GetLowerBoundValue() / TickResolution;
1661 Объявляет — const double RangeMaxSeconds = InScrubRange.GetUpperBoundValue() / TickResolution;
1663 Объявляет — const bool bLeftBoundOffscreen = RangeMinSeconds < ViewStartSeconds;
1664 Объявляет — const bool bRightBoundOffscreen = RangeMaxSeconds > ViewEndSeconds;
1666 Объявляет — const float CursorDeltaX = InMouseInput.PointerEvent.GetCursorDelta().X;
1667 Если (FMath::IsNearlyZero(CursorDeltaX))
1669   Возвращает false
1672 Объявляет — const FVector2D LocalMousePosition = InMouseInput.Geometry.AbsoluteToLocal(InMouseInput.PointerEvent.GetScreenSpacePosition());
1675 Объявляет — const float LocalWidth = InMouseInput.Geometry.GetLocalSize().X;
1678 Объявляет — static constexpr float EdgeTolerancePx = 2.f;
1680 Объявляет — const bool bAtLeftEdge = LocalMousePosition.X <= EdgeTolerancePx;
1681 Объявляет — const bool bAtRightEdge = LocalMousePosition.X >= (LocalWidth - EdgeTolerancePx);
1683 Если (CursorDeltaX > 0.f)
1687   Возвращает bRightBoundOffscreen && bAtRightEdge
1692 Возвращает bLeftBoundOffscreen && bAtLeftEdge
```

<a id="sym-1094852"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::ResolveAndUpdateScrubTime

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 1695 · function

```
FFrameTime UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::ResolveAndUpdateScrubTime(const FMouseInputData & InMouseInput)
```

AST · строки 1695–1744

```
1697 Объявляет — const TRange<FFrameNumber> ScrubRange = GetPlayheadScrubRange();
1699 Если (const TOptional<FFrameTime> SelectedKeyTime = GetFirstSelectedHoveredKeyTime(Timeline))
1701   Объявляет — FFrameTime ScrubTime = SelectedKeyTime.GetValue();
1703   Если (FToolableTimelineBaseTool::IsValidToolRange(ScrubRange))
1705     Записывает в ScrubTime значение FMath::Clamp(ScrubTime, FFrameTime(ScrubRange.GetLowerBoundValue()), FFrameTime(ScrubRange.GetUpperBoundValue()))
1708   Возвращает ScrubTime
1711 Объявляет — FFrameTime ScrubTime;
1713 Объявляет — const bool bUseVirtualScrub = ShouldUseVirtualScrubCoordinates(InMouseInput, ScrubRange);
1714 Если (bUseVirtualScrub)
1716   Записывает в LastMousePosition значение ScrubDragOperation->GetLastScreenSpacePosition()
1718   Объявляет — const double PanSeconds = ScrubDragOperation->ComputePanSecondsFromVirtualPointerOverflow() * Timeline.GetTimelineSettings().Settings.VirtualScrubSpeed;
1720   Если (!FMath::IsNearlyZero(PanSeconds))
1722     Объявляет — double NewViewMin = ScrubDragOperation->GetInitialViewRange().GetLowerBoundValue() + PanSeconds;
1723     Объявляет — double NewViewMax = ScrubDragOperation->GetInitialViewRange().GetUpperBoundValue() + PanSeconds;
1725     Вызывает ClampViewRange(NewViewMin, NewViewMax)
1726     Вызывает SetViewRange(NewViewMin, NewViewMax, EViewRangeInterpolation::Immediate)
1729   Записывает в ScrubTime значение ScrubDragOperation->ComputeDraggedTickTime(GetTickResolution(), GetDisplayRate(), /*bInSnapEnabled=*/false)
1731 Иначе
1733   Записывает в LastMousePosition значение InMouseInput.PointerEvent.GetScreenSpacePosition()
1735   Записывает в ScrubTime значение ComputeMouseFrameTime(InMouseInput, /*bInCheckSnapping=*/false)
1738 Если (FToolableTimelineBaseTool::IsValidToolRange(ScrubRange))
1740   Записывает в ScrubTime значение FMath::Clamp(ScrubTime, FFrameTime(ScrubRange.GetLowerBoundValue()), FFrameTime(ScrubRange.GetUpperBoundValue()))
1743 Возвращает ScrubTime
```

<a id="sym-1094853"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetFirstSelectedHoveredKeyTime

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 1746 · function

```
TOptional<FFrameTime> UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetFirstSelectedHoveredKeyTime(const FToolableTimeline & InTimeline)
```

AST · строки 1746–1784

```
1748 Объявляет — const FToolableTimelineKeySelection& KeySelection = InTimeline.GetKeySelection();
1750 Объявляет — const TSet<FSequencerSelectedKey>& HoveredKeys = KeySelection.GetHoveredKeys();
1751 Если (HoveredKeys.IsEmpty())
1753   Возвращает TOptional<FFrameTime>()
1756 Объявляет — const FSequencerSelectedKey& FirstHoveredKey = *HoveredKeys.CreateConstIterator();
1757 Объявляет — const TSet<FSequencerSelectedKey> SelectedKeys = KeySelection.GetSelectedKeys();
1759 Если (!SelectedKeys.Contains(FirstHoveredKey))
1761   Возвращает TOptional<FFrameTime>()
1764 Объявляет — const TViewModelPtr<FChannelModel> ChannelModel = FirstHoveredKey.WeakChannel.Pin();
1765 Если (!ChannelModel.IsValid())
1767   Возвращает TOptional<FFrameTime>()
1770 Объявляет — const TSharedPtr<IKeyArea> KeyArea = ChannelModel->GetKeyArea();
1771 Если (!KeyArea.IsValid())
1773   Возвращает TOptional<FFrameTime>()
1776 Объявляет — TArray<FKeyHandle> KeyHandles;
1777 Вызывает KeyHandles.Add(FirstHoveredKey.KeyHandle)
1779 Объявляет — TArray<FFrameNumber> KeyTimes;
1780 Вызывает KeyTimes.SetNumUninitialized(1)
1781 Вызывает KeyArea->GetKeyTimes(KeyHandles, KeyTimes)
1783 Возвращает FFrameTime(KeyTimes[0])
```

<a id="sym-1094854"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::FindToolFactoryToActivate

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 1786 · function

```
TSharedPtr<IToolableTimelineToolFactory> UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::FindToolFactoryToActivate(const FMouseInputData & InMouseInput,const bool bInIsDoubleClick)
```

AST · строки 1786–1818

```
1789 Если (ActiveTool.IsValid())
1791   Возвращает nullptr
1794 Объявляет — const bool bMouseHitKeyFrame = ActiveDragTarget.IsSet() && ActiveDragTarget->IsKey();
1796 Объявляет — TSharedPtr<IToolableTimelineToolFactory> FoundFactory;
1797 Объявляет — float FoundPriority = 0.f;
1799 Перебор — for (const TSharedRef<IToolableTimelineToolFactory>& Factory : Timeline.ToolFactories)
1801   Объявляет — const bool bWantsToActivate = bInIsDoubleClick ? Factory->WantsToActivateOnDoubleClick(InMouseInput, bMouseHitKeyFrame) : Factory->WantsToActivate(InMouseInput, bMouseHitKeyFrame);
1804   Если (!bWantsToActivate)
1806     Переходит к следующей итерации — continue;
1809   Объявляет — const float Priority = Factory->GetPriority();
1810   Если (!FoundFactory.IsValid() || Priority < FoundPriority)
1812     Записывает в FoundFactory значение Factory
1813     Записывает в FoundPriority значение Priority
1817 Возвращает FoundFactory
```

<a id="sym-1094855"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::HasActiveToolKeySelection

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 1820 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::HasActiveToolKeySelection() const
```

AST · строки 1820–1825

```
1822 Возвращает ActiveTool.IsValid() && ActiveTool->HasValidToolRange() && ActiveTool->GetToolRangeKeys().Num() > 0
```

<a id="sym-1094856"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::ShouldBeginPendingToolActivation

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 1827 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::ShouldBeginPendingToolActivation(const FPointerEvent & InPointerEvent) const
```

AST · строки 1827–1839

```
1829 Если (ActiveTool.IsValid() || !PendingToolFactory.IsValid() || !PendingTool.IsValid() || !MouseDownPosition.IsSet() || !InPointerEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
1835   Возвращает false
1838 Возвращает FSlateApplication::Get().HasTraveledFarEnoughToTriggerDrag(InPointerEvent, MouseDownPosition.GetValue())
```

<a id="sym-1094857"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::ResetPendingToolActivation

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 1841 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::ResetPendingToolActivation()
```

AST · строки 1841–1845

```
1843 Вызывает PendingToolFactory.Reset()
1844 Вызывает PendingTool.Reset()
```

<a id="sym-1094858"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::ResetControllerDragTargetForToolOwnership

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 1847 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::ResetControllerDragTargetForToolOwnership()
```

Передаёт управление ActiveDragTarget.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1847–1850

```
1849 Вызывает ActiveDragTarget.Reset()
```

<a id="sym-1094859"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::UpdateScrubHoveredKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 1852 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::UpdateScrubHoveredKeys()
```

AST · строки 1852–1861

```
1854 Если (ActiveTool.IsValid() && HasActiveToolKeySelection())
1856   Завершает вызов без значения
1859 Объявляет — const TSet<FSequencerSelectedKey> ScrubRangeKeys = Timeline.GetScrubRangeKeys();
1860 Вызывает Timeline.GetKeySelection().SetHoveredKeys(ScrubRangeKeys)
```

<a id="sym-1094860"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::HandleScrubReleaseKeySelection

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 1863 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::HandleScrubReleaseKeySelection(const FMouseInputData & InMouseInput)
```

AST · строки 1863–1928

```
1865 Объявляет — TSet<FSequencerSelectedKey> KeysUnderMouse;
1866 Вызывает GetKeysUnderMouse(InMouseInput, InMouseInput.PointerEvent.GetScreenSpacePosition(), KeysUnderMouse)
1867 Если (KeysUnderMouse.IsEmpty())
1869   Возвращает false
1872 Объявляет — const bool bShiftDown = InMouseInput.PointerEvent.IsShiftDown();
1873 Объявляет — const bool bControlDown = InMouseInput.PointerEvent.IsControlDown();
1874 Объявляет — const bool bShiftOrControlDown = bShiftDown || bControlDown;
1875 Если (bShiftOrControlDown && InMouseInput.PointerEvent.GetEffectingButton() == EKeys::LeftMouseButton)
1877   Объявляет — FToolableTimelineKeySelection& KeySelection = Timeline.GetKeySelection();
1878   Объявляет — const TSet<FSequencerSelectedKey> SelectedKeys = KeySelection.GetSelectedKeys();
1879   Объявляет — const TSet<FSequencerSelectedKey> SelectedKeysUnderMouse = KeysUnderMouse.Intersect(SelectedKeys);
1881   Если (bShiftDown)
1883     Если (!SelectedKeysUnderMouse.IsEmpty())
1885       Объявляет — TSet<FSequencerSelectedKey> NewSelectedKeys = SelectedKeys;
1887       Перебор — for (const FSequencerSelectedKey& Key : SelectedKeysUnderMouse)
1889         Вызывает NewSelectedKeys.Remove(Key)
1892       Вызывает KeySelection.SetSelectedKeys(NewSelectedKeys, /*bInSync=*/true)
1894     Иначе
1896       Вызывает KeySelection.SelectKeys(KeysUnderMouse, /*bInAddToSelection=*/true)
1899     Возвращает true
1902   Если (bControlDown)
1904     Если (SelectedKeysUnderMouse.IsEmpty())
1906       Вызывает KeySelection.SelectKeys(KeysUnderMouse, /*bInAddToSelection=*/true)
1909     Возвращает true
1914 Если (const TOptional<FFrameTime> FirstKeyTime = Utils::GetFirstKeyTime(KeysUnderMouse))
1916   Если (Timeline.GetTimelineSettings().Settings.bSelectScrubFrameKeys)
1918     Вызывает Timeline.KeySelection.SetSelectedKeys(KeysUnderMouse, /*bInSync=*/true)
1921   Объявляет — const bool bEvaluate = InMouseInput.PointerEvent.GetEffectingButton() != EKeys::MiddleMouseButton;
1922   Вызывает CommitScrubPosition(FirstKeyTime.GetValue(), /*bIsScrubbing=*/false, /*bEvaluate=*/bEvaluate)
1924   Возвращает true
1927 Возвращает false
```

<a id="sym-1094861"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::InvalidateKeyRendererCache

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 1930 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::InvalidateKeyRendererCache()
```

AST · строки 1930–1933

```
1932 Обновляет KeyRendererInvalidationFlags операцией |= с EViewDependentCacheFlags::DataChanged
```

<a id="sym-1094862"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::InvalidateKeyRendererKeyState

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.cpp, строка 1935 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::InvalidateKeyRendererKeyState()
```

AST · строки 1935–1938

```
1937 Обновляет KeyRendererInvalidationFlags операцией |= с EViewDependentCacheFlags::KeyStateChanged
```

<a id="sym-1094863"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::FToolableTimeSliderController

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 44 · prototype

```
UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::FToolableTimeSliderController(const FTimeSliderArgs & InTimeSliderArgs,FToolableTimeline & InTimeline)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094808)

<a id="sym-1094864"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetTimeline

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 47 · function

```
FToolableTimeline & UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetTimeline() const
```

Границы Ctags · строки 47–47

```
47 Возвращает Timeline
```

<a id="sym-1094865"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::ComputeHeight

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 51 · prototype

```
double UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::ComputeHeight() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094810)

<a id="sym-1094866"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OnPaintTimeSlider

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 53 · prototype

```
int32 UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OnPaintTimeSlider(const bool bInMirrorLabels,const FGeometry & InGeometry,const FSlateRect & InCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,const bool bInParentEnabled) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094811)

<a id="sym-1094867"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OnPaintViewArea

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 60 · prototype

```
int32 UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OnPaintViewArea(const FGeometry & InGeometry,const FSlateRect & InCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,bool bInEnabled,const FPaintViewAreaArgs & InArgs) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094812)

<a id="sym-1094868"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OnMouseButtonDown

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 67 · prototype

```
FReply UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OnMouseButtonDown(SWidget & OwnerWidget,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094813)

<a id="sym-1094869"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OnMouseButtonUp

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 68 · prototype

```
FReply UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OnMouseButtonUp(SWidget & OwnerWidget,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094814)

<a id="sym-1094870"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OnMouseMove

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 69 · prototype

```
FReply UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OnMouseMove(SWidget & OwnerWidget,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094815)

<a id="sym-1094871"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OnMouseButtonDoubleClick

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 70 · prototype

```
FReply UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OnMouseButtonDoubleClick(SWidget & OwnerWidget,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094817)

<a id="sym-1094872"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OnMouseEnter

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 72 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OnMouseEnter(SWidget & OwnerWidget,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094818)

<a id="sym-1094873"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OnMouseLeave

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 73 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OnMouseLeave(SWidget & OwnerWidget,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094819)

<a id="sym-1094874"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OnCursorQuery

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 75 · prototype

```
FCursorReply UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OnCursorQuery(const SWidget & OwnerWidget,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094820)

<a id="sym-1094875"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OnKeyDown

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 78 · prototype

```
FReply UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OnKeyDown(SWidget & OwnerWidget,const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094821)

<a id="sym-1094876"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OnKeyUp

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 79 · prototype

```
FReply UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OnKeyUp(SWidget & OwnerWidget,const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094822)

<a id="sym-1094877"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OnFocusLost

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 81 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OnFocusLost(SWidget & OwnerWidget,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094823)

<a id="sym-1094878"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetScrubPixelMetrics

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 87 · prototype

```
FScrubberMetrics UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetScrubPixelMetrics(const FQualifiedFrameTime & InScrubTime,const FScrubRangeToScreen & InRangeToScreen,const float InDilationPixels=0.f) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094834)

<a id="sym-1094879"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetActiveTool

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 92 · prototype

```
TSharedPtr<FToolableTimelineBaseTool> UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetActiveTool() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094825)

<a id="sym-1094880"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::ActiveToolAs

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 95 · function

```
TSharedPtr<TToolType> UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::ActiveToolAs() const
```

AST · строки 95–98

```
97 Возвращает StaticCastSharedPtr<TToolType>(ActiveTool)
```

<a id="sym-1094881"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::ActivateTool

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 100 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::ActivateTool(const TSharedRef<FToolableTimelineBaseTool> & InTool,const FMouseInputData & InMouseInput,const FFrameTime & InInputTickTime)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094826)

<a id="sym-1094882"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::DeactivateTool

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 104 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::DeactivateTool()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094827)

Комментарий исходника

```
Closes any active tool
```

<a id="sym-1094883"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetMajorTickDrawSize

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 107 · prototype

```
double UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetMajorTickDrawSize() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094828)

Комментарий исходника

```
@return Size to draw for a major tick
```

<a id="sym-1094884"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::IsDragging

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 109 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::IsDragging() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094829)

<a id="sym-1094885"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetScrubDragOperation

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 110 · prototype

```
const TOptional<FToolableTimelineScrubDragOperation> & UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetScrubDragOperation() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094830)

<a id="sym-1094886"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::IsScrubHandleHidden

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 111 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::IsScrubHandleHidden() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094831)

<a id="sym-1094887"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetGridMetrics

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 113 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetGridMetrics(const FGeometry & InGeometry,double & OutMajorGridStep,int32 & OutMinorDivisions) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094832)

<a id="sym-1094888"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::IsSnapEnabled

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 115 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::IsSnapEnabled() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094833)

<a id="sym-1094889"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetScrubWholeFrameRange

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 117 · prototype

```
TRange<FFrameNumber> UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetScrubWholeFrameRange() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094840)

<a id="sym-1094890"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::ComputeMouseFrameTime

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 119 · prototype

```
FFrameTime UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::ComputeMouseFrameTime(const FMouseInputData & InMouseInput,const bool bInCheckSnapping) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094844)

<a id="sym-1094891"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::ReinitializeKeyRenderer

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 121 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::ReinitializeKeyRenderer(const TSet<TWeakViewModelPtr<FChannelModel>> & InWeakViewModels)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094847)

<a id="sym-1094892"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetKeysUnderMouse

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 123 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetKeysUnderMouse(const FMouseInputData & InMouseInput,const FVector2D & InMousePosition,TSet<FSequencerSelectedKey> & OutKeys) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094848)

<a id="sym-1094893"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetKeysAtPixelX

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 125 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetKeysAtPixelX(const FMouseInputData & InMouseInput,const float InLocalMousePixelX,TSet<FSequencerSelectedKey> & OutKeys) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094849)

<a id="sym-1094894"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::HasActiveToolKeySelection

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 128 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::HasActiveToolKeySelection() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094855)

<a id="sym-1094895"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::InvalidateKeyRendererCache

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 130 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::InvalidateKeyRendererCache()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094861)

<a id="sym-1094896"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::InvalidateKeyRendererKeyState

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 131 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::InvalidateKeyRendererKeyState()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094862)

<a id="sym-1094897"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OnMouseMoveImpl

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 139 · prototype

```
FReply UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OnMouseMoveImpl(SWidget & OwnerWidget,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent,const bool bInFromTimeSlider)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094816)

<a id="sym-1094898"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OpenContextMenu

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 144 · prototype

```
TSharedPtr<SWidget> UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::OpenContextMenu(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094824)

<a id="sym-1094899"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::TryBeginScrub

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 148 · prototype

```
FReply UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::TryBeginScrub(const FMouseInputData & InMouseInput)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094835)

<a id="sym-1094900"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::TryBeginMarkDrag

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 150 · prototype

```
FReply UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::TryBeginMarkDrag(const FMouseInputData & InMouseInput)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094836)

<a id="sym-1094901"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetSequencerViewModel

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 153 · prototype

```
TSharedPtr<FSequencerEditorViewModel> UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetSequencerViewModel() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094837)

Комментарий исходника

```
Helper Utility Functions
```

<a id="sym-1094902"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetSequencerSelection

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 154 · prototype

```
TSharedPtr<FSequencerSelection> UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetSequencerSelection() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094838)

<a id="sym-1094903"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetRootSequenceModel

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 155 · prototype

```
TSharedPtr<FSequenceModel> UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetRootSequenceModel() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094839)

<a id="sym-1094904"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::SnapFrameTimeToDisplayFrame

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 157 · prototype

```
FFrameTime UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::SnapFrameTimeToDisplayFrame(const FFrameTime & InTickTime) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094841)

<a id="sym-1094905"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::ResetInput

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 159 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::ResetInput()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094842)

<a id="sym-1094906"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::EndAnyInProgressTransactionalDrag

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 160 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::EndAnyInProgressTransactionalDrag()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094843)

<a id="sym-1094907"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::TryCloseActiveToolRequest

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 163 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::TryCloseActiveToolRequest()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094845)

Комментарий исходника

```
@return True if the active tool was deactivated
```

<a id="sym-1094908"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetPlayheadScrubRange

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 165 · prototype

```
TRange<FFrameNumber> UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetPlayheadScrubRange() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094850)

<a id="sym-1094909"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::ShouldUseVirtualScrubCoordinates

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 166 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::ShouldUseVirtualScrubCoordinates(const FMouseInputData & InMouseInput,const TRange<FFrameNumber> & InScrubRange) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094851)

<a id="sym-1094910"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::ResolveAndUpdateScrubTime

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 168 · prototype

```
FFrameTime UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::ResolveAndUpdateScrubTime(const FMouseInputData & InMouseInput)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094852)

<a id="sym-1094911"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetFirstSelectedHoveredKeyTime

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 170 · prototype

```
TOptional<FFrameTime> UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::GetFirstSelectedHoveredKeyTime(const FToolableTimeline & InTimeline)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094853)

<a id="sym-1094912"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::FindToolFactoryToActivate

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 172 · prototype

```
TSharedPtr<IToolableTimelineToolFactory> UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::FindToolFactoryToActivate(const FMouseInputData & InMouseInput,const bool bInIsDoubleClick=false)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094854)

<a id="sym-1094913"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::ShouldBeginPendingToolActivation

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 175 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::ShouldBeginPendingToolActivation(const FPointerEvent & InPointerEvent) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094856)

<a id="sym-1094914"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::ResetPendingToolActivation

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 176 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::ResetPendingToolActivation()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094857)

<a id="sym-1094915"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::ResetControllerDragTargetForToolOwnership

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 177 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::ResetControllerDragTargetForToolOwnership()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094858)

<a id="sym-1094916"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::UpdateScrubHoveredKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 179 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::UpdateScrubHoveredKeys()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094859)

<a id="sym-1094917"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::HandleScrubReleaseKeySelection

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 181 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::HandleScrubReleaseKeySelection(const FMouseInputData & InMouseInput)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094860)

<a id="sym-1094918"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::FResolvedDragTarget::operator ==

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 205 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::FResolvedDragTarget::operator ==(const FResolvedDragTarget & InOther) const
```

AST · строки 205–209

```
207 Возвращает HitType == InOther.HitType && MarkIndex == InOther.MarkIndex
```

<a id="sym-1094919"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::FResolvedDragTarget::IsValid

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 211 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::FResolvedDragTarget::IsValid() const
```

Результат определяет оператор != для левого операнда HitType и правого операнда EResolvedMouseHit::None.

AST · строки 211–211

```
211 Возвращает HitType != EResolvedMouseHit::None
```

<a id="sym-1094920"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::FResolvedDragTarget::IsKey

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 213 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::FResolvedDragTarget::IsKey() const
```

Результат определяет оператор == для левого операнда HitType и правого операнда EResolvedMouseHit::Key.

AST · строки 213–213

```
213 Возвращает HitType == EResolvedMouseHit::Key
```

<a id="sym-1094921"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::FResolvedDragTarget::IsMark

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 215 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::FResolvedDragTarget::IsMark() const
```

Результат определяет оператор == для левого операнда HitType и правого операнда EResolvedMouseHit::Mark.

AST · строки 215–215

```
215 Возвращает HitType == EResolvedMouseHit::Mark
```

<a id="sym-1094922"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::FResolvedDragTarget::IsScrubber

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 217 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::FResolvedDragTarget::IsScrubber() const
```

Результат определяет оператор == для левого операнда HitType и правого операнда EResolvedMouseHit::Scrubber.

AST · строки 217–217

```
217 Возвращает HitType == EResolvedMouseHit::Scrubber
```

<a id="sym-1094923"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::FResolvedDragTarget::IsSelectionRange

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 219 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::FResolvedDragTarget::IsSelectionRange() const
```

AST · строки 219–223

```
221 Возвращает HitType == EResolvedMouseHit::SelectionStart || HitType == EResolvedMouseHit::SelectionEnd
```

<a id="sym-1094924"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::FResolvedDragTarget::IsPlaybackRange

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 225 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::FResolvedDragTarget::IsPlaybackRange() const
```

AST · строки 225–229

```
227 Возвращает HitType == EResolvedMouseHit::PlaybackStart || HitType == EResolvedMouseHit::PlaybackEnd
```

<a id="sym-1094925"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::FResolvedDragTarget::IsTool

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 231 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::FResolvedDragTarget::IsTool() const
```

Результат определяет оператор == для левого операнда HitType и правого операнда EResolvedMouseHit::Tool.

AST · строки 231–231

```
231 Возвращает HitType == EResolvedMouseHit::Tool
```

<a id="sym-1094926"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::FResolvedDragTarget::IsControllerOwned

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 233 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::FResolvedDragTarget::IsControllerOwned() const
```

AST · строки 233–243

```
235 Если (bToolHasPriorityHit)
237   Возвращает false
239 Возвращает HitType == EResolvedMouseHit::Mark || HitType == EResolvedMouseHit::Scrubber || IsSelectionRange() || IsPlaybackRange()
```

<a id="sym-1094927"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::ResolveDragTarget

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeSliderController.h, строка 254 · prototype

```
FResolvedDragTarget UE::Sequencer::ToolableTimeline::FToolableTimeSliderController::ResolveDragTarget(const FMouseInputData & InMouseInput,const bool bInFromTimeSlider,const bool bUseMouseDownPosition) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094846)

<a id="sym-1094928"></a>

## UE::Sequencer::ToolableTimeline::GetEmptyChannelModelSet

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 39 · function

```
const TSet<TWeakViewModelPtr<FChannelModel>> & UE::Sequencer::ToolableTimeline::GetEmptyChannelModelSet()
```

Границы Ctags · строки 39–43

```
41 Объявляет — static const TSet<TWeakViewModelPtr<FChannelModel>> EmptyChannelModels;
42 Возвращает EmptyChannelModels
```

<a id="sym-1094929"></a>

## UE::Sequencer::ToolableTimeline::AddChannelModelToKeyIfKeyable

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 45 · function

```
void UE::Sequencer::ToolableTimeline::AddChannelModelToKeyIfKeyable(const FToolableTimeline & InTimeline,const TViewModelPtr<FChannelModel> & InChannelModel,TSet<TViewModelPtr<FChannelModel>> & InOutVisitedChannelModels,TSet<TWeakViewModelPtr<FChannelModel>> & OutChannelModels)
```

AST · строки 45–58

```
50 Если (InChannelModel.IsValid() && InChannelModel->GetKeyArea().IsValid() && InTimeline.PassesChannelFilters(*InChannelModel) && !InOutVisitedChannelModels.Contains(InChannelModel))
55   Вызывает InOutVisitedChannelModels.Add(InChannelModel)
56   Вызывает OutChannelModels.Add(InChannelModel)
```

<a id="sym-1094930"></a>

## UE::Sequencer::ToolableTimeline::GetChannelChangedDelegateHandles

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 60 · function

```
TMap<const FToolableTimeline *,FDelegateHandle> & UE::Sequencer::ToolableTimeline::GetChannelChangedDelegateHandles()
```

Границы Ctags · строки 60–64

```
62 Объявляет — static TMap<const FToolableTimeline*, FDelegateHandle> DelegateHandles;
63 Возвращает DelegateHandles
```

<a id="sym-1094931"></a>

## UE::Sequencer::ToolableTimeline::GetChannelModelsToKey

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 66 · function

```
TSet<TWeakViewModelPtr<FChannelModel>> UE::Sequencer::ToolableTimeline::GetChannelModelsToKey(const FToolableTimeline & InTimeline)
```

AST · строки 66–123

```
68 Объявляет — using namespace ToolableTimelineClipboard;
70 Объявляет — const TSet<FSequencerSelectedKey>& SelectedKeys = InTimeline.GetKeySelection().GetSelectedKeys();
71 Если (SelectedKeys.IsEmpty())
73   Возвращает InTimeline.GetChannelModels()
76 Объявляет — TSet<TWeakViewModelPtr<FChannelModel>> ExplicitlySelectedChannels;
77 Объявляет — TSet<FGuid> SelectedObjectBindingGuids;
79 Перебор — for (const FSequencerSelectedKey& SelectedKey : SelectedKeys)
81   Объявляет — const TSharedPtr<FChannelModel> ChannelModel = SelectedKey.WeakChannel.Pin();
82   Если (!ChannelModel.IsValid())
84     Переходит к следующей итерации — continue;
87   Вызывает ExplicitlySelectedChannels.Add(ChannelModel)
89   Объявляет — const TOptional<FGuid> ObjectBindingGuid = GetObjectBindingGuid(*ChannelModel);
90   Если (ObjectBindingGuid.IsSet())
92     Вызывает SelectedObjectBindingGuids.Add(ObjectBindingGuid.GetValue())
96 Если (SelectedObjectBindingGuids.IsEmpty())
98   Возвращает ExplicitlySelectedChannels
101 Объявляет — TSet<TWeakViewModelPtr<FChannelModel>> OutChannelModels;
102 Перебор — for (const TWeakViewModelPtr<FChannelModel>& WeakChannelModel : InTimeline.GetChannelModels())
104   Объявляет — const TViewModelPtr<FChannelModel> ChannelModel = WeakChannelModel.Pin();
105   Если (!ChannelModel.IsValid())
107     Переходит к следующей итерации — continue;
110   Объявляет — const TOptional<FGuid> ObjectBindingGuid = GetObjectBindingGuid(*ChannelModel);
111   Если (ObjectBindingGuid.IsSet() && SelectedObjectBindingGuids.Contains(ObjectBindingGuid.GetValue()))
113     Вызывает OutChannelModels.Add(WeakChannelModel)
117 Перебор — for (const TWeakViewModelPtr<FChannelModel>& WeakSelectedChannel : ExplicitlySelectedChannels)
119   Вызывает OutChannelModels.Add(WeakSelectedChannel)
122 Возвращает OutChannelModels
```

<a id="sym-1094932"></a>

## UE::Sequencer::ToolableTimeline::GatherChannelModelsToKeyFromViewModel

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 125 · function

```
void UE::Sequencer::ToolableTimeline::GatherChannelModelsToKeyFromViewModel(const FToolableTimeline & InTimeline,const TViewModelPtr<FViewModel> & InViewModel,TSet<TViewModelPtr<FChannelModel>> & InOutVisitedChannelModels,TSet<TWeakViewModelPtr<FChannelModel>> & OutChannelModels)
```

AST · строки 125–168

```
130 Если (!InViewModel.IsValid())
132   Завершает вызов без значения
135 Если (const FChannelModel* const ChannelModel = InViewModel->CastThis<FChannelModel>())
137   Вызывает AddChannelModelToKeyIfKeyable(InTimeline, InViewModel->CastThisShared<FChannelModel>(), InOutVisitedChannelModels, OutChannelModels)
140 Если (const FChannelGroupModel* const ChannelGroup = InViewModel->CastThis<FChannelGroupModel>())
142   Перебор — for (const TWeakViewModelPtr<FChannelModel>& WeakChannel : ChannelGroup->GetChannels())
144     Вызывает AddChannelModelToKeyIfKeyable(InTimeline, WeakChannel.Pin(), InOutVisitedChannelModels, OutChannelModels)
150 Если (ITopLevelChannelHolderExtension* const TopLevelChannelHolder = InViewModel->CastThis<ITopLevelChannelHolderExtension>())
152   Перебор — for (const TViewModelPtr<FChannelGroupModel>& TopLevelChannel : TopLevelChannelHolder->GetTopLevelChannels().IterateSubList<FChannelGroupModel>())
154     Перебор — for (const TWeakViewModelPtr<FChannelModel>& WeakChannel : TopLevelChannel->GetChannels())
156       Вызывает AddChannelModelToKeyIfKeyable(InTimeline, WeakChannel.Pin(), InOutVisitedChannelModels, OutChannelModels)
161 Цикл — for (FViewModelListIterator ChildIt = InViewModel->GetChildren(EViewModelListType::Outliner); ChildIt; ++ChildIt)
163   Если (const TViewModelPtr<IOutlinerExtension> ChildOutlinerItem = ChildIt->CastThisShared<IOutlinerExtension>())
165     Вызывает GatherChannelModelsToKeyFromViewModel(InTimeline, ChildOutlinerItem, InOutVisitedChannelModels, OutChannelModels)
```

<a id="sym-1094933"></a>

## UE::Sequencer::ToolableTimeline::GetSelectedChannelModelsToKey

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 170 · function

```
TSet<TWeakViewModelPtr<FChannelModel>> UE::Sequencer::ToolableTimeline::GetSelectedChannelModelsToKey(const FToolableTimeline & InTimeline)
```

AST · строки 170–189

```
172 Объявляет — TSet<TWeakViewModelPtr<FChannelModel>> OutChannelModels;
173 Объявляет — TSet<TViewModelPtr<FChannelModel>> VisitedChannelModels;
175 Объявляет — const TSharedPtr<FSequencer> Sequencer = InTimeline.GetSequencer();
176 Объявляет — const TSharedPtr<FSequencerEditorViewModel> ViewModel = Sequencer.IsValid() ? Sequencer->GetViewModel() : nullptr;
177 Объявляет — const TSharedPtr<FSequencerSelection> Selection = ViewModel.IsValid() ? ViewModel->GetSelection() : nullptr;
178 Если (!Selection.IsValid())
180   Возвращает OutChannelModels
183 Перебор — for (const TViewModelPtr<IOutlinerExtension>& SelectedOutlinerItem : Selection->Outliner)
185   Вызывает GatherChannelModelsToKeyFromViewModel(InTimeline, SelectedOutlinerItem, VisitedChannelModels, OutChannelModels)
188 Возвращает OutChannelModels
```

<a id="sym-1094934"></a>

## UE::Sequencer::ToolableTimeline::GatherPinnedChannelModelsToKey

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 191 · function

```
void UE::Sequencer::ToolableTimeline::GatherPinnedChannelModelsToKey(const FToolableTimeline & InTimeline,const TViewModelPtr<FViewModel> & InViewModel,TSet<TViewModelPtr<FChannelModel>> & InOutVisitedChannelModels,TSet<TWeakViewModelPtr<FChannelModel>> & OutChannelModels)
```

AST · строки 191–214

```
196 Если (!InViewModel.IsValid())
198   Завершает вызов без значения
201 Если (const IPinnableExtension* const PinnableExtension = InViewModel->CastThis<IPinnableExtension>())
203   Если (PinnableExtension->IsPinned())
205     Вызывает GatherChannelModelsToKeyFromViewModel(InTimeline, InViewModel, InOutVisitedChannelModels, OutChannelModels)
206     Завершает вызов без значения
210 Цикл — for (FViewModelListIterator ChildIt = InViewModel->GetChildren(EViewModelListType::Outliner); ChildIt; ++ChildIt)
212   Вызывает GatherPinnedChannelModelsToKey(InTimeline, *ChildIt, InOutVisitedChannelModels, OutChannelModels)
```

<a id="sym-1094935"></a>

## UE::Sequencer::ToolableTimeline::GetDisplayModeChannelModelsToKey

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 216 · function

```
TSet<TWeakViewModelPtr<FChannelModel>> UE::Sequencer::ToolableTimeline::GetDisplayModeChannelModelsToKey(const FToolableTimeline & InTimeline,const bool bInIncludeSelectedChannels)
```

AST · строки 216–262

```
219 Если (InTimeline.GetKeySelection().HasAnySelectedKeys())
221   Возвращает GetChannelModelsToKey(InTimeline)
224 Выбор ветви — switch (InTimeline.GetKeyDisplay())
226   Ветка ETimelineKeyDisplay::All
227     Возвращает InTimeline.GetChannelModels()
229   Ветка ETimelineKeyDisplay::Selected
230     Возвращает bInIncludeSelectedChannels ? GetSelectedChannelModelsToKey(InTimeline) : TSet<TWeakViewModelPtr<FChannelModel>>()
233   Ветка ETimelineKeyDisplay::SelectedAndPinned
235     Объявляет — TSet<TWeakViewModelPtr<FChannelModel>> OutChannelModels = bInIncludeSelectedChannels ? GetSelectedChannelModelsToKey(InTimeline) : TSet<TWeakViewModelPtr<FChannelModel>>();
239     Объявляет — TSet<TViewModelPtr<FChannelModel>> VisitedChannelModels;
240     Перебор — for (const TWeakViewModelPtr<FChannelModel>& WeakChannelModel : OutChannelModels)
242       Объявляет — const TViewModelPtr<FChannelModel> ChannelModel = WeakChannelModel.Pin();
243       Если (ChannelModel.IsValid())
245         Вызывает VisitedChannelModels.Add(ChannelModel)
249     Объявляет — const TSharedPtr<FSequencer> Sequencer = InTimeline.GetSequencer();
250     Объявляет — const TSharedPtr<FSequencerEditorViewModel> RootViewModel = Sequencer.IsValid() ? Sequencer->GetViewModel() : nullptr;
251     Если (RootViewModel.IsValid())
253       Вызывает GatherPinnedChannelModelsToKey(InTimeline, RootViewModel->GetRootSequenceModel(), VisitedChannelModels, OutChannelModels)
256     Возвращает OutChannelModels
259   Ветка default
260     Возвращает TSet<TWeakViewModelPtr<FChannelModel>>()
```

<a id="sym-1094936"></a>

## UE::Sequencer::ToolableTimeline::HasSelectedActorsForAddKey

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 264 · function

```
bool UE::Sequencer::ToolableTimeline::HasSelectedActorsForAddKey()
```

AST · строки 264–285

```
266 Если (!GEditor)
268   Возвращает false
271 Объявляет — USelection* const ActorSelection = GEditor->GetSelectedActors();
272 Если (ActorSelection && ActorSelection->Num() > 0)
274   Возвращает true
277 Цикл — for (FSelectedEditableComponentIterator It(GEditor->GetSelectedEditableComponentIterator()); It; ++It)
279   Если (Cast<USceneComponent>(*It))
281     Возвращает true
284 Возвращает false
```

<a id="sym-1094937"></a>

## UE::Sequencer::ToolableTimeline::IsBoundObjectMatchForAddKey

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 287 · function

```
bool UE::Sequencer::ToolableTimeline::IsBoundObjectMatchForAddKey(UObject & SelectedObject,UObject & BoundObject)
```

AST · строки 287–311

```
289 Если (&SelectedObject == &BoundObject)
291   Возвращает true
294 Если (AActor* const SelectedActor = Cast<AActor>(&SelectedObject))
296   Если (USceneComponent* const BoundSceneComponent = Cast<USceneComponent>(&BoundObject))
298     Возвращает BoundSceneComponent->GetOwner() == SelectedActor
302 Если (USceneComponent* const SelectedSceneComponent = Cast<USceneComponent>(&SelectedObject))
304   Если (AActor* const BoundActor = Cast<AActor>(&BoundObject))
306     Возвращает SelectedSceneComponent->GetOwner() == BoundActor
310 Возвращает false
```

<a id="sym-1094938"></a>

## UE::Sequencer::ToolableTimeline::IsSelectedObjectUnboundForAddKey

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 313 · function

```
bool UE::Sequencer::ToolableTimeline::IsSelectedObjectUnboundForAddKey(const FToolableTimeline & InTimeline,UObject & InObject,const TArray<FGuid> & InSelectedSequencerObjectGuids)
```

AST · строки 313–343

```
315 Объявляет — const TSharedPtr<FSequencer> Sequencer = InTimeline.GetSequencer();
316 Если (!Sequencer.IsValid())
318   Возвращает false
323 Если (InSelectedSequencerObjectGuids.IsEmpty())
325   Возвращает true
328 Перебор — for (const FGuid& SelectedSequencerObjectGuid : InSelectedSequencerObjectGuids)
330   Перебор — for (const TWeakObjectPtr<>& WeakBoundObject : Sequencer->FindObjectsInCurrentSequence(SelectedSequencerObjectGuid))
332     Если (UObject* const BoundObject = WeakBoundObject.Get())
334       Если (IsBoundObjectMatchForAddKey(InObject, *BoundObject))
336         Возвращает false
342 Возвращает true
```

<a id="sym-1094939"></a>

## UE::Sequencer::ToolableTimeline::HasSelectedUnboundObjectsForAddKey

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 345 · function

```
bool UE::Sequencer::ToolableTimeline::HasSelectedUnboundObjectsForAddKey(const FToolableTimeline & InTimeline)
```

AST · строки 345–388

```
347 Если (!GEditor)
349   Возвращает false
352 Объявляет — TArray<FGuid> SelectedSequencerObjectGuids;
353 Если (const TSharedPtr<FSequencer> Sequencer = InTimeline.GetSequencer())
355   Вызывает Sequencer->GetSelectedObjects(SelectedSequencerObjectGuids)
360 Объявляет — USelection* const ActorSelection = GEditor->GetSelectedActors();
361 Если (ActorSelection && ActorSelection->Num() > 0)
363   Цикл — for (FSelectionIterator It(*ActorSelection); It; ++It)
365     Если (AActor* const Actor = Cast<AActor>(*It))
367       Если (IsSelectedObjectUnboundForAddKey(InTimeline, *Actor, SelectedSequencerObjectGuids))
369         Возвращает true
373   Возвращает false
376 Цикл — for (FSelectedEditableComponentIterator It(GEditor->GetSelectedEditableComponentIterator()); It; ++It)
378   Если (USceneComponent* const SceneComponent = Cast<USceneComponent>(*It))
380     Если (IsSelectedObjectUnboundForAddKey(InTimeline, *SceneComponent, SelectedSequencerObjectGuids))
382       Возвращает true
387 Возвращает false
```

<a id="sym-1094940"></a>

## UE::Sequencer::ToolableTimeline::ShouldKeySelectedActorsForDisplayMode

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 390 · function

```
bool UE::Sequencer::ToolableTimeline::ShouldKeySelectedActorsForDisplayMode(const FToolableTimeline & InTimeline)
```

AST · строки 390–395

```
392 Возвращает !InTimeline.GetKeySelection().HasAnySelectedKeys() && InTimeline.GetKeyDisplay() != ETimelineKeyDisplay::All && HasSelectedActorsForAddKey()
```

<a id="sym-1094941"></a>

## UE::Sequencer::ToolableTimeline::IsValidFilteredInNode

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 397 · function

```
bool UE::Sequencer::ToolableTimeline::IsValidFilteredInNode(const TViewModelPtr<IOutlinerExtension> & InNode)
```

AST · строки 397–400

```
399 Возвращает InNode.IsValid() && !InNode->IsFilteredOut()
```

<a id="sym-1094942"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::FToolableTimeline

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 404 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimeline::FToolableTimeline(const FPrivateToken & InToken)
```

AST · строки 404–415

```
405 Инициализирует — : WeakSequencer(InToken.WeakSequencer) , TimeRangeArgs(InToken.TimeRangeArgs) , CommandList(MakeShared<FUICommandList>()) , TimelineSettings(GetMutableDefault<UToolableTimelineSettings>()) , TimeSliderController(MakeShared<FToolableTimeSliderController>(InToken.TimeSliderArgs, *this)) , TrackAreaViewModel(MakeShared<FTrackAreaViewModel>()) , KeySelection(*this)
413 Вызывает FToolableTimelineCommands::Register()
414 Вызывает FToolableTimelineMenu::RegisterMenu()
```

<a id="sym-1094943"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::~FToolableTimeline

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 417 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimeline::~FToolableTimeline()
```

Передаёт управление Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 417–420

```
419 Вызывает Shutdown()
```

<a id="sym-1094944"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::Initialize

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 422 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::Initialize()
```

AST · строки 422–467

```
424 Вызывает BindCommands()
426 Если (const TSharedPtr<FSequencer> Sequencer = GetSequencer())
428   Записывает в MovieSceneDataChangedDelegateHandle значение Sequencer->OnMovieSceneDataChanged().AddSP(this, &FToolableTimeline::HandleMovieSceneDataChanged)
432   Объявляет — const FDelegateHandle ChannelChangedHandle = Sequencer->OnChannelChangedWithTime().AddLambda( [this](const TArray<FFrameNumber>&, const FMovieSceneChannelMetaData*, UMovieSceneSection*) { TimeSliderController->InvalidateKeyRendererCache(); });
437   Вызывает GetChannelChangedDelegateHandles().Add(this, ChannelChangedHandle)
439   Записывает в FilterBarChangedDelegateHandle значение Sequencer->GetFilterBar()->OnFiltersChanged().AddLambda([this] (const ESequencerFilterChange InChangeType, const TSharedRef<FSequencerTrackFilter>& InFilter) { RecacheChannelModels(); })
445   Объявляет — const TSharedRef<ISequencerTrackFilters> FilterInterface = Sequencer->GetFilterInterface();
446   Записывает в FilterRequestUpdateDelegateHandle значение FilterInterface->OnRequestUpdate().AddSP(this, &FToolableTimeline::RecacheChannelModels)
447   Записывает в FilterTextChangedDelegateHandle значение FilterInterface->OnTextFilterTextChanged().AddSP(this, &FToolableTimeline::RecacheChannelModels)
448   Записывает в FilterMuteChangedDelegateHandle значение FilterInterface->OnMuteFiltersChanged().AddLambda([this](const bool bInMuted) { RecacheChannelModels(); })
453   Если (const TSharedPtr<FSequencerEditorViewModel> ViewModel = Sequencer->GetViewModel())
455     Если (const TSharedPtr<FSequencerSelection> Selection = ViewModel->GetSelection())
457       Записывает в OutlinerSelectionChangedDelegateHandle значение Selection->Outliner.OnChanged.AddSP(this, &FToolableTimeline::HandleOutlinerSelectionChanged)
462 Записывает в PinStateChangedDelegateHandle значение FOutlinerItemModelMixin::OnPinStateChanged().AddSP(this, &FToolableTimeline::HandlePinStateChanged)
464 Записывает в TimelineSettingsChangedDelegateHandle значение TimelineSettings->OnSettingChanged().AddSP(this, &FToolableTimeline::HandleTimelineSettingsChanged)
466 Вызывает KeySelection.Initialize()
```

<a id="sym-1094945"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::Initialize::__anon21b720310102

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 434 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimeline::Initialize::__anon21b720310102(const TArray<FFrameNumber>&, const FMovieSceneChannelMetaData*, UMovieSceneSection*)
```

Лямбда AST · строки 434–436

```
433 Захват лямбды — [this]
435 Вызывает TimeSliderController->InvalidateKeyRendererCache()
```

<a id="sym-1094946"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::Initialize::__anon21b720310202

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 441 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimeline::Initialize::__anon21b720310202(const ESequencerFilterChange InChangeType, const TSharedRef<FSequencerTrackFilter>& InFilter)
```

Лямбда AST · строки 441–443

```
439 Захват лямбды — [this]
442 Вызывает RecacheChannelModels()
```

<a id="sym-1094947"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::Initialize::__anon21b720310302

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 449 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimeline::Initialize::__anon21b720310302(const bool bInMuted)
```

Лямбда AST · строки 449–451

```
448 Захват лямбды — [this]
450 Вызывает RecacheChannelModels()
```

<a id="sym-1094948"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::Shutdown

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 469 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::Shutdown()
```

AST · строки 469–542

```
471 Вызывает KeySelection.Shutdown()
473 Если (TimelineSettingsChangedDelegateHandle.IsValid())
475   Вызывает TimelineSettings->OnSettingChanged().Remove(TimelineSettingsChangedDelegateHandle)
476   Вызывает TimelineSettingsChangedDelegateHandle.Reset()
479 Если (PinStateChangedDelegateHandle.IsValid())
481   Вызывает FOutlinerItemModelMixin::OnPinStateChanged().Remove(PinStateChangedDelegateHandle)
482   Вызывает PinStateChangedDelegateHandle.Reset()
485 Объявляет — TOptional<FDelegateHandle> ChannelChangedHandle;
486 Если (FDelegateHandle* const StoredChannelChangedHandle = GetChannelChangedDelegateHandles().Find(this))
488   Записывает в ChannelChangedHandle значение *StoredChannelChangedHandle
489   Вызывает GetChannelChangedDelegateHandles().Remove(this)
492 Если (const TSharedPtr<FSequencer> Sequencer = GetSequencer())
494   Если (MovieSceneDataChangedDelegateHandle.IsValid())
496     Вызывает Sequencer->OnMovieSceneDataChanged().Remove(MovieSceneDataChangedDelegateHandle)
497     Вызывает MovieSceneDataChangedDelegateHandle.Reset()
500   Если (ChannelChangedHandle.IsSet())
502     Вызывает Sequencer->OnChannelChangedWithTime().Remove(ChannelChangedHandle.GetValue())
505   Если (FilterBarChangedDelegateHandle.IsValid())
507     Вызывает Sequencer->GetFilterBar()->OnFiltersChanged().Remove(FilterBarChangedDelegateHandle)
508     Вызывает FilterBarChangedDelegateHandle.Reset()
511   Объявляет — const TSharedRef<ISequencerTrackFilters> FilterInterface = Sequencer->GetFilterInterface();
512   Если (FilterRequestUpdateDelegateHandle.IsValid())
514     Вызывает FilterInterface->OnRequestUpdate().Remove(FilterRequestUpdateDelegateHandle)
515     Вызывает FilterRequestUpdateDelegateHandle.Reset()
518   Если (FilterTextChangedDelegateHandle.IsValid())
520     Вызывает FilterInterface->OnTextFilterTextChanged().Remove(FilterTextChangedDelegateHandle)
521     Вызывает FilterTextChangedDelegateHandle.Reset()
524   Если (FilterMuteChangedDelegateHandle.IsValid())
526     Вызывает FilterInterface->OnMuteFiltersChanged().Remove(FilterMuteChangedDelegateHandle)
527     Вызывает FilterMuteChangedDelegateHandle.Reset()
530   Если (const TSharedPtr<FSequencerEditorViewModel> ViewModel = Sequencer->GetViewModel())
532     Если (const TSharedPtr<FSequencerSelection> Selection = ViewModel->GetSelection())
534       Если (OutlinerSelectionChangedDelegateHandle.IsValid())
536         Вызывает Selection->Outliner.OnChanged.Remove(OutlinerSelectionChangedDelegateHandle)
537         Вызывает OutlinerSelectionChangedDelegateHandle.Reset()
```

<a id="sym-1094949"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::BindCommands

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 544 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::BindCommands()
```

AST · строки 544–638

```
546 Объявляет — const FToolableTimelineCommands& TimelineEditorCommands = FToolableTimelineCommands::Get();
547 Объявляет — const FSequencerCommands& SequencerCommands = FSequencerCommands::Get();
548 Объявляет — const FCurveEditorCommands& CurveEditorCommands = FCurveEditorCommands::Get();
549 Объявляет — const FGenericCommands& GenericCommands = FGenericCommands::Get();
551 Вызывает CommandList->MapAction(CurveEditorCommands.FlattenTangents , FExecuteAction::CreateSP(this, &FToolableTimeline::FlattenTangents) , FCanExecuteAction::CreateSP(this, &FToolableTimeline::CanFlattenTangents))
555 Вызывает CommandList->MapAction(CurveEditorCommands.StraightenTangents , FExecuteAction::CreateSP(this, &FToolableTimeline::StraightenTangents) , FCanExecuteAction::CreateSP(this, &FToolableTimeline::CanStraightenTangents))
559 Вызывает CommandList->MapAction(CurveEditorCommands.SmartSnapKeys , FExecuteAction::CreateSP(this, &FToolableTimeline::SmartSnapKeys) , FCanExecuteAction::CreateSP(this, &FToolableTimeline::CanSmartSnapKeys))
563 Вызывает CommandList->MapAction(GenericCommands.Cut , FExecuteAction::CreateSP(this, &FToolableTimeline::CutSelectedKeys) , FCanExecuteAction::CreateSP(this, &FToolableTimeline::CanCutSelectedKeys))
567 Вызывает CommandList->MapAction(GenericCommands.Copy , FExecuteAction::CreateSP(this, &FToolableTimeline::CopySelectedKeys) , FCanExecuteAction::CreateSP(this, &FToolableTimeline::CanCopySelectedKeys))
571 Вызывает CommandList->MapAction(GenericCommands.Paste , FExecuteAction::CreateSP(this, &FToolableTimeline::PasteSelectedKeys) , FCanExecuteAction::CreateSP(this, &FToolableTimeline::CanPasteSelectedKeys))
575 Вызывает CommandList->MapAction(GenericCommands.Delete , FExecuteAction::CreateSP(this, &FToolableTimeline::DeleteSelectedKeys) , FCanExecuteAction::CreateSP(this, &FToolableTimeline::CanDeleteSelectedKeys))
579 Вызывает CommandList->MapAction(GenericCommands.SelectAll , FExecuteAction::CreateSP(this, &FToolableTimeline::SelectAllKeys))
582 Вызывает CommandList->MapAction(SequencerCommands.AddTransformKey , FExecuteAction::CreateSP(this, &FToolableTimeline::SetTransformKey, EMovieSceneTransformChannel::All) , FCanExecuteAction::CreateSP(this, &FToolableTimeline::CanSetTransformKey, EMovieSceneTransformChannel::All))
585 Вызывает CommandList->MapAction(SequencerCommands.AddTranslationKey , FExecuteAction::CreateSP(this, &FToolableTimeline::SetTransformKey, EMovieSceneTransformChannel::Translation) , FCanExecuteAction::CreateSP(this, &FToolableTimeline::CanSetTransformKey, EMovieSceneTransformChannel::Translation))
588 Вызывает CommandList->MapAction(SequencerCommands.AddRotationKey , FExecuteAction::CreateSP(this, &FToolableTimeline::SetTransformKey, EMovieSceneTransformChannel::Rotation) , FCanExecuteAction::CreateSP(this, &FToolableTimeline::CanSetTransformKey, EMovieSceneTransformChannel::Rotation))
591 Вызывает CommandList->MapAction(SequencerCommands.AddScaleKey , FExecuteAction::CreateSP(this, &FToolableTimeline::SetTransformKey, EMovieSceneTransformChannel::Scale) , FCanExecuteAction::CreateSP(this, &FToolableTimeline::CanSetTransformKey, EMovieSceneTransformChannel::Scale))
594 Вызывает CommandList->MapAction(SequencerCommands.DeleteTransformKey , FExecuteAction::CreateSP(this, &FToolableTimeline::DeleteTransformKey, EMovieSceneTransformChannel::All) , FCanExecuteAction::CreateSP(this, &FToolableTimeline::CanDeleteTransformKey, EMovieSceneTransformChannel::All))
597 Вызывает CommandList->MapAction(SequencerCommands.DeleteTranslationKey , FExecuteAction::CreateSP(this, &FToolableTimeline::DeleteTransformKey, EMovieSceneTransformChannel::Translation) , FCanExecuteAction::CreateSP(this, &FToolableTimeline::CanDeleteTransformKey, EMovieSceneTransformChannel::Translation))
600 Вызывает CommandList->MapAction(SequencerCommands.DeleteRotationKey , FExecuteAction::CreateSP(this, &FToolableTimeline::DeleteTransformKey, EMovieSceneTransformChannel::Rotation) , FCanExecuteAction::CreateSP(this, &FToolableTimeline::CanDeleteTransformKey, EMovieSceneTransformChannel::Rotation))
603 Вызывает CommandList->MapAction(SequencerCommands.DeleteScaleKey , FExecuteAction::CreateSP(this, &FToolableTimeline::DeleteTransformKey, EMovieSceneTransformChannel::Scale) , FCanExecuteAction::CreateSP(this, &FToolableTimeline::CanDeleteTransformKey, EMovieSceneTransformChannel::Scale))
607 Вызывает CommandList->MapAction(SequencerCommands.SetKey , FExecuteAction::CreateSP(this, &FToolableTimeline::SetKey) , FCanExecuteAction::CreateSP(this, &FToolableTimeline::CanSetKey))
611 Вызывает CommandList->MapAction(TimelineEditorCommands.SetKeyDisplay_SelectedAndPinned , FExecuteAction::CreateSP(this, &FToolableTimeline::SetKeyDisplay, ETimelineKeyDisplay::SelectedAndPinned) , FCanExecuteAction() , FIsActionChecked::CreateSP(this, &FToolableTimeline::IsKeyDisplay, ETimelineKeyDisplay::SelectedAndPinned))
616 Вызывает CommandList->MapAction(TimelineEditorCommands.SetKeyDisplay_Selected , FExecuteAction::CreateSP(this, &FToolableTimeline::SetKeyDisplay, ETimelineKeyDisplay::Selected) , FCanExecuteAction() , FIsActionChecked::CreateSP(this, &FToolableTimeline::IsKeyDisplay, ETimelineKeyDisplay::Selected))
621 Вызывает CommandList->MapAction(TimelineEditorCommands.SetKeyDisplay_All , FExecuteAction::CreateSP(this, &FToolableTimeline::SetKeyDisplay, ETimelineKeyDisplay::All) , FCanExecuteAction() , FIsActionChecked::CreateSP(this, &FToolableTimeline::IsKeyDisplay, ETimelineKeyDisplay::All))
626 Вызывает CommandList->MapAction(TimelineEditorCommands.ZoomToFit , FExecuteAction::CreateSP(this, &FToolableTimeline::ZoomToFit))
629 Вызывает CommandList->MapAction(TimelineEditorCommands.GoToFrame , FExecuteAction::CreateSP(this, &FToolableTimeline::ScrubToFrame))
632 Вызывает CommandList->MapAction(TimelineEditorCommands.DeactivateActiveTool , FExecuteAction::CreateSP(this, &FToolableTimeline::DeactivateActiveTool))
635 Вызывает CommandList->MapAction(TimelineEditorCommands.SetSelectionRangeFromToolRange , FExecuteAction::CreateSP(this, &FToolableTimeline::SetSelectionRangeFromToolRange) , FCanExecuteAction::CreateSP(this, &FToolableTimeline::CanSetSelectionRangeFromToolRange))
```

<a id="sym-1094950"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::UnbindCommands

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 640 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::UnbindCommands()
```

AST · строки 640–676

```
642 Объявляет — const FToolableTimelineCommands& TimelineEditorCommands = FToolableTimelineCommands::Get();
643 Объявляет — const FSequencerCommands& SequencerCommands = FSequencerCommands::Get();
644 Объявляет — const FCurveEditorCommands& CurveEditorCommands = FCurveEditorCommands::Get();
645 Объявляет — const FGenericCommands& GenericCommands = FGenericCommands::Get();
647 Вызывает CommandList->UnmapAction(CurveEditorCommands.FlattenTangents)
648 Вызывает CommandList->UnmapAction(CurveEditorCommands.StraightenTangents)
649 Вызывает CommandList->UnmapAction(CurveEditorCommands.SmartSnapKeys)
651 Вызывает CommandList->UnmapAction(GenericCommands.Cut)
652 Вызывает CommandList->UnmapAction(GenericCommands.Copy)
653 Вызывает CommandList->UnmapAction(GenericCommands.Paste)
654 Вызывает CommandList->UnmapAction(GenericCommands.Delete)
655 Вызывает CommandList->UnmapAction(GenericCommands.SelectAll)
657 Вызывает CommandList->UnmapAction(SequencerCommands.AddTransformKey)
658 Вызывает CommandList->UnmapAction(SequencerCommands.AddTranslationKey)
659 Вызывает CommandList->UnmapAction(SequencerCommands.AddRotationKey)
660 Вызывает CommandList->UnmapAction(SequencerCommands.AddScaleKey)
661 Вызывает CommandList->UnmapAction(SequencerCommands.DeleteTransformKey)
662 Вызывает CommandList->UnmapAction(SequencerCommands.DeleteTranslationKey)
663 Вызывает CommandList->UnmapAction(SequencerCommands.DeleteRotationKey)
664 Вызывает CommandList->UnmapAction(SequencerCommands.DeleteScaleKey)
665 Вызывает CommandList->UnmapAction(SequencerCommands.SetKey)
667 Вызывает CommandList->UnmapAction(TimelineEditorCommands.SetKeyDisplay_SelectedAndPinned)
668 Вызывает CommandList->UnmapAction(TimelineEditorCommands.SetKeyDisplay_Selected)
669 Вызывает CommandList->UnmapAction(TimelineEditorCommands.SetKeyDisplay_All)
671 Вызывает CommandList->UnmapAction(TimelineEditorCommands.ZoomToFit)
672 Вызывает CommandList->UnmapAction(TimelineEditorCommands.GoToFrame)
674 Вызывает CommandList->UnmapAction(TimelineEditorCommands.DeactivateActiveTool)
675 Вызывает CommandList->UnmapAction(TimelineEditorCommands.SetSelectionRangeFromToolRange)
```

<a id="sym-1094951"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::RecacheChannelModels

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 678 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::RecacheChannelModels()
```

AST · строки 678–716

```
680 Объявляет — const TSharedPtr<FSequencer> Sequencer = GetSequencer();
681 Объявляет — const bool bRestoreSimpleViewSelection = Sequencer.IsValid() && Sequencer->IsSimpleView() && KeySelection.HasAnySelectedKeys();
685 Вызывает KeySelection.ClearSelectedAndHoveredKeys(/*bInSync=*/!bRestoreSimpleViewSelection)
687 Объявляет — const TSharedPtr<FToolableTimelineBaseTool> ActiveTool = TimeSliderController->GetActiveTool();
688 Объявляет — const bool bKeepActiveTool = ActiveTool.IsValid() && !ActiveTool->IsCloseRequested() && ActiveTool->CanPersistThroughChannelRecache() && !ActiveTool->IsDragging();
693 Если (ActiveTool.IsValid() && !bKeepActiveTool)
695   Вызывает TimeSliderController->DeactivateTool()
698 Записывает в ChannelCache значение MakeShared<FToolableTimelineChannelCache>(*this)
699 Операция — ++ChannelModelsSerialNumber
701 Объявляет — const TSet<TWeakViewModelPtr<FChannelModel>>& WeakChannelModels = ChannelCache->GetChannelModels();
703 Вызывает TimeSliderController->ReinitializeKeyRenderer(WeakChannelModels)
705 Если (bRestoreSimpleViewSelection)
707   Вызывает KeySelection.RefreshSelectedKeysFromCurveEditor()
710 Вызывает ChannelModelsChangedEvent.Broadcast(WeakChannelModels)
712 Если (bKeepActiveTool && ActiveTool == TimeSliderController->GetActiveTool())
714   Вызывает ActiveTool->OnChannelModelsRecached()
```

<a id="sym-1094952"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::GetChannelFilters

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 718 · function

```
TArray<FRegisteredChannelFilter> & UE::Sequencer::ToolableTimeline::FToolableTimeline::GetChannelFilters()
```

Границы Ctags · строки 718–721

```
720 Возвращает ChannelFilters
```

<a id="sym-1094953"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::GetChannelFilters

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 723 · function

```
const TArray<FRegisteredChannelFilter> & UE::Sequencer::ToolableTimeline::FToolableTimeline::GetChannelFilters() const
```

Границы Ctags · строки 723–726

```
725 Возвращает ChannelFilters
```

<a id="sym-1094954"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::AddChannelFilter

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 728 · function

```
FDelegateHandle UE::Sequencer::ToolableTimeline::FToolableTimeline::AddChannelFilter(FChannelFilterFunction & InFilterFunction)
```

AST · строки 728–737

```
730 Объявляет — FRegisteredChannelFilter& Entry = GetChannelFilters().AddDefaulted_GetRef();
731 Записывает в Entry.Handle значение FDelegateHandle(FDelegateHandle::GenerateNewHandle)
732 Записывает в Entry.FilterFunction значение MoveTemp(InFilterFunction)
734 Вызывает RequestRecacheChannels()
736 Возвращает Entry.Handle
```

<a id="sym-1094955"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::RemoveChannelFilter

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 739 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::RemoveChannelFilter(const FDelegateHandle & InDelegateHandle)
```

AST · строки 739–747

```
741 Вызывает GetChannelFilters().RemoveAll([&InDelegateHandle](const FRegisteredChannelFilter& InFilter) { return InFilter.Handle == InDelegateHandle; })
746 Вызывает RequestRecacheChannels()
```

<a id="sym-1094956"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::RemoveChannelFilter::__anon21b720310402

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 742 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimeline::RemoveChannelFilter::__anon21b720310402(const FRegisteredChannelFilter& InFilter)
```

Лямбда AST · строки 742–744

```
741 Захват лямбды — [&InDelegateHandle]
743 Возвращает InFilter.Handle == InDelegateHandle
```

<a id="sym-1094957"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::PassesChannelFilters

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 749 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeline::PassesChannelFilters(const FChannelModel & InChannelModel) const
```

AST · строки 749–766

```
751 Объявляет — const TSharedPtr<ISequencer> Sequencer = GetSequencer();
752 Если (!Sequencer.IsValid())
754   Возвращает false
757 Перебор — for (const FRegisteredChannelFilter& ChannelFilter : GetChannelFilters())
759   Если (ChannelFilter.FilterFunction.IsSet() && !ChannelFilter.FilterFunction(*Sequencer, InChannelModel))
761     Возвращает false
765 Возвращает true
```

<a id="sym-1094958"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::GetSequencer

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 768 · function

```
TSharedPtr<FSequencer> UE::Sequencer::ToolableTimeline::FToolableTimeline::GetSequencer() const
```

Возвращает результат WeakSequencer.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 768–771

```
770 Возвращает WeakSequencer.Pin()
```

<a id="sym-1094959"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::GetSequencerSettings

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 773 · function

```
USequencerSettings * UE::Sequencer::ToolableTimeline::FToolableTimeline::GetSequencerSettings() const
```

AST · строки 773–777

```
775 Объявляет — const TSharedPtr<ISequencer> Sequencer = GetSequencer();
776 Возвращает Sequencer.IsValid() ? Sequencer->GetSequencerSettings() : nullptr
```

<a id="sym-1094960"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::GetTabManager

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 779 · function

```
TSharedPtr<FTabManager> UE::Sequencer::ToolableTimeline::FToolableTimeline::GetTabManager() const
```

AST · строки 779–789

```
781 Объявляет — const TSharedPtr<ISequencer> Sequencer = GetSequencer();
782 Если (!Sequencer.IsValid())
784   Возвращает nullptr
787 Объявляет — const TSharedPtr<IToolkitHost> ToolkitHost = Sequencer->GetToolkitHost();
788 Возвращает ToolkitHost.IsValid() ? ToolkitHost->GetTabManager() : nullptr
```

<a id="sym-1094961"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::GenerateWidget

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 791 · function

```
TSharedRef<SWidget> UE::Sequencer::ToolableTimeline::FToolableTimeline::GenerateWidget()
```

AST · строки 791–798

```
793 Если (!TimelineWidget.IsValid())
795   Записывает в TimelineWidget значение SNew(SToolableTimeline, SharedThis(this))
797 Возвращает TimelineWidget.ToSharedRef()
```

<a id="sym-1094962"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::GetWidget

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 800 · function

```
TSharedPtr<SToolableTimeline> UE::Sequencer::ToolableTimeline::FToolableTimeline::GetWidget() const
```

AST · строки 800–803

```
802 Возвращает TimelineWidget
```

<a id="sym-1094963"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::HandleMovieSceneDataChanged

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 805 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::HandleMovieSceneDataChanged(const EMovieSceneDataChangeType InChangeType)
```

AST · строки 805–816

```
807 Если (ShouldRecacheChannelsForDataChange(InChangeType))
810   Вызывает RequestRecacheChannels()
812 Иначе
814   Вызывает TimeSliderController->InvalidateKeyRendererCache()
```

<a id="sym-1094964"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::HandlePinStateChanged

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 818 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::HandlePinStateChanged(const TViewModelPtr<IPinnableExtension> & InPinnableExtension,const bool bInPinned)
```

AST · строки 818–822

```
820 Вызывает FPinnableExtensionShim::UpdateCachedPinnedState(InPinnableExtension.AsModel()->AsShared())
821 Вызывает RequestRecacheChannels()
```

<a id="sym-1094965"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::HandleTimelineSettingsChanged

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 824 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::HandleTimelineSettingsChanged(UObject * const InObject,FPropertyChangedEvent & InEvent)
```

AST · строки 824–844

```
826 Если (TimelineWidget.IsValid())
828   Объявляет — const FName MemberPropertyName = InEvent.MemberProperty ? InEvent.MemberProperty->GetFName() : NAME_None;
829   Объявляет — const FName PropertyName = InEvent.Property ? InEvent.Property->GetFName() : NAME_None;
831   Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UToolableTimelineSettings, Settings))
833     Если (PropertyName == GET_MEMBER_NAME_CHECKED(FToolableTimelineInstanceSettings, KeyDisplay))
835       Вызывает TimelineWidget->RequestRecacheChannels()
840 Если (TimelineSettings.IsValid())
842   Вызывает TimelineSettings->SaveConfig()
```

<a id="sym-1094966"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::HandleOutlinerSelectionChanged

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 846 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::HandleOutlinerSelectionChanged()
```

AST · строки 846–867

```
848 Объявляет — const TSharedPtr<FSequencer> Sequencer = GetSequencer();
849 Объявляет — const TSharedPtr<FToolableTimelineBaseTool> ActiveTool = TimeSliderController->GetActiveTool();
851 Объявляет — const bool bShouldDeactivateToolOnSelectionChange = !Sequencer.IsValid() || !Sequencer->IsSimpleView() || TimelineSettings->Settings.bDeactivateToolOnOutlinerSelectionChange;
855 Если (bShouldDeactivateToolOnSelectionChange && ActiveTool.IsValid() && ActiveTool->ShouldDeactivateOnOutlinerSelectionChanged())
859   Вызывает TimeSliderController->DeactivateTool()
863 Если (GetKeyDisplay() != ETimelineKeyDisplay::All)
865   Вызывает RequestRecacheChannels()
```

<a id="sym-1094967"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::GetKeyDisplay

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 869 · function

```
ETimelineKeyDisplay UE::Sequencer::ToolableTimeline::FToolableTimeline::GetKeyDisplay() const
```

AST · строки 869–872

```
871 Возвращает TimelineSettings.IsValid() ? TimelineSettings->Settings.KeyDisplay : ETimelineKeyDisplay::SelectedAndPinned
```

<a id="sym-1094968"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::IsKeyDisplay

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 874 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeline::IsKeyDisplay(const ETimelineKeyDisplay InKeyDisplay) const
```

AST · строки 874–877

```
876 Возвращает GetKeyDisplay() == InKeyDisplay
```

<a id="sym-1094969"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::SetKeyDisplay

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 879 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::SetKeyDisplay(const ETimelineKeyDisplay InKeyDisplay)
```

AST · строки 879–887

```
881 Если (TimelineSettings.IsValid() && TimelineSettings->Settings.KeyDisplay != InKeyDisplay)
883   Записывает в TimelineSettings->Settings.KeyDisplay значение InKeyDisplay
885   Вызывает RequestRecacheChannels()
```

<a id="sym-1094970"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::GetAllChannelKeyTimes

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 889 · function

```
TArray<FFrameNumber> UE::Sequencer::ToolableTimeline::FToolableTimeline::GetAllChannelKeyTimes() const
```

AST · строки 889–938

```
891 Если (!ChannelCache.IsValid())
893   Возвращает {}
896 Объявляет — TArray<FFrameNumber> OutKeyTimes;
897 Объявляет — TArray<FFrameNumber> ScratchKeyTimes;
900 Вызывает OutKeyTimes.Reserve(64)
901 Вызывает ScratchKeyTimes.Reserve(64)
903 Перебор — for (const TWeakViewModelPtr<FChannelModel>& WeakChannelModel : ChannelCache->GetChannelModels())
905   Объявляет — const TViewModelPtr<FChannelModel> ChannelModel = WeakChannelModel.Pin();
906   Если (!ChannelModel.IsValid())
908     Переходит к следующей итерации — continue;
911   Объявляет — const TSharedPtr<IKeyArea> KeyArea = ChannelModel->GetKeyArea();
912   Если (!KeyArea.IsValid())
914     Переходит к следующей итерации — continue;
917   Вызывает ScratchKeyTimes.Reset()
918   Вызывает KeyArea->GetKeyTimes(ScratchKeyTimes)
920   Объявляет — const int32 NumScratchKeys = ScratchKeyTimes.Num();
921   Если (NumScratchKeys == 0)
923     Переходит к следующей итерации — continue;
927   Вызывает OutKeyTimes.Reserve(OutKeyTimes.Num() + NumScratchKeys)
928   Вызывает OutKeyTimes.Append(ScratchKeyTimes)
931 Если (OutKeyTimes.Num() > 1)
933   Вызывает OutKeyTimes.Sort()
934   Вызывает OutKeyTimes.SetNum(Algo::Unique(OutKeyTimes))
937 Возвращает OutKeyTimes
```

<a id="sym-1094971"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::ZoomToFit

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 940 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::ZoomToFit()
```

AST · строки 940–989

```
942 Объявляет — const TSharedPtr<ISequencer> Sequencer = GetSequencer();
943 Если (!Sequencer.IsValid())
945   Завершает вызов без значения
948 Объявляет — TArray<FFrameNumber> KeyTimes;
950 Объявляет — const TSet<FSequencerSelectedKey>& SelectedKeys = KeySelection.GetSelectedKeys();
951 Если (!SelectedKeys.IsEmpty())
953   Объявляет — const TArray<FSequencerSelectedKey> SelectedKeysArray = SelectedKeys.Array();
954   Вызывает KeyTimes.SetNumUninitialized(SelectedKeysArray.Num())
955   Вызывает GetKeyTimes(SelectedKeysArray, KeyTimes)
957 Иначе
959   Записывает в KeyTimes значение GetAllChannelKeyTimes()
962 Если (KeyTimes.IsEmpty())
964   Завершает вызов без значения
967 Объявляет — TRange<FFrameNumber> MinMaxRange;
968 Если (!Utils::GetMinMaxKeyRange(KeyTimes, MinMaxRange))
970   Завершает вызов без значения
973 Объявляет — const double SecondsPadding = FMath::Max<double>(.0, TimelineSettings->Settings.FrameKeysSecondsPadding);
974 Объявляет — const FFrameRate TickResolution = Sequencer->GetFocusedTickResolution();
976 Объявляет — double StartSeconds = TickResolution.AsSeconds(MinMaxRange.GetLowerBoundValue()) - SecondsPadding;
977 Объявляет — double EndSeconds = TickResolution.AsSeconds(MinMaxRange.GetUpperBoundValue()) + SecondsPadding;
980 Если (EndSeconds <= StartSeconds)
982   Объявляет — const double Center = .5 * (StartSeconds + EndSeconds);
983   Объявляет — const double HalfRange = FMath::Max(SecondsPadding, .0);
984   Записывает в StartSeconds значение Center - HalfRange
985   Записывает в EndSeconds значение Center + HalfRange
988 Вызывает Sequencer->SetViewRange(TRange<double>(StartSeconds, EndSeconds), EViewRangeInterpolation::Immediate)
```

<a id="sym-1094972"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::ScrubToFrame

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 991 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::ScrubToFrame()
```

AST · строки 991–997

```
993 Если (TimelineWidget.IsValid())
995   Вызывает TimelineWidget->DoScrubToFrameInput()
```

<a id="sym-1094973"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::DeactivateActiveTool

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 999 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::DeactivateActiveTool()
```

Передаёт управление TimeSliderController->DeactivateTool без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 999–1002

```
1001 Вызывает TimeSliderController->DeactivateTool()
```

<a id="sym-1094974"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::RequestRecacheChannels

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 1004 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::RequestRecacheChannels()
```

AST · строки 1004–1010

```
1006 Если (TimelineWidget.IsValid())
1008   Вызывает TimelineWidget->RequestRecacheChannels()
```

<a id="sym-1094975"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::GetActiveTool

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 1012 · function

```
TSharedPtr<FToolableTimelineBaseTool> UE::Sequencer::ToolableTimeline::FToolableTimeline::GetActiveTool() const
```

Возвращает результат TimeSliderController->GetActiveTool без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1012–1015

```
1014 Возвращает TimeSliderController->GetActiveTool()
```

<a id="sym-1094976"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::GetChannelModels

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 1017 · function

```
const TSet<TWeakViewModelPtr<FChannelModel>> & UE::Sequencer::ToolableTimeline::FToolableTimeline::GetChannelModels() const
```

Границы Ctags · строки 1017–1020

```
1019 Возвращает ChannelCache.IsValid() ? ChannelCache->GetChannelModels() : GetEmptyChannelModelSet()
```

<a id="sym-1094977"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::SyncSelectionToSequencerAndCurveEditor

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 1022 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::SyncSelectionToSequencerAndCurveEditor()
```

Передаёт управление KeySelection.SyncSelectionToSequencerAndCurveEditor без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1022–1025

```
1024 Вызывает KeySelection.SyncSelectionToSequencerAndCurveEditor()
```

<a id="sym-1094978"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::GetScrubRangeKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 1027 · function

```
TSet<FSequencerSelectedKey> UE::Sequencer::ToolableTimeline::FToolableTimeline::GetScrubRangeKeys() const
```

AST · строки 1027–1069

```
1029 Объявляет — const TRange<FFrameNumber> ScrubRange = TimeSliderController->GetScrubWholeFrameRange();
1031 Объявляет — TSet<FSequencerSelectedKey> OutKeys;
1033 Перебор — for (const TWeakViewModelPtr<FChannelModel>& WeakChannelModel : GetChannelModels())
1035   Объявляет — const TViewModelPtr<FChannelModel> ChannelModel = WeakChannelModel.Pin();
1036   Если (!ChannelModel.IsValid())
1038     Переходит к следующей итерации — continue;
1041   Объявляет — const TSharedPtr<IKeyArea> KeyArea = ChannelModel->GetKeyArea();
1042   Если (!KeyArea.IsValid())
1044     Переходит к следующей итерации — continue;
1047   Объявляет — UMovieSceneSection* const Section = ChannelModel->GetSection();
1048   Если (!Section)
1050     Переходит к следующей итерации — continue;
1053   Объявляет — FMovieSceneChannel* const Channel = ChannelModel->GetChannel();
1054   Если (!Channel)
1056     Переходит к следующей итерации — continue;
1059   Объявляет — TArray<FKeyHandle> ChannelKeyHandles;
1060   Вызывает Channel->GetKeys(ScrubRange, nullptr, &ChannelKeyHandles)
1062   Перебор — for (const FKeyHandle KeyHandle : ChannelKeyHandles)
1064     Вызывает OutKeys.Add(FSequencerSelectedKey(*Section, ChannelModel, KeyHandle))
1068 Возвращает OutKeys
```

<a id="sym-1094979"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::CenterFrameOnScreen

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 1071 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::CenterFrameOnScreen(const double InNewValue,const bool bInCenterScrubPosition)
```

AST · строки 1071–1095

```
1073 Объявляет — const FFrameRate TickResolution = TimeSliderController->GetTickResolution();
1075 Объявляет — const FFrameTime NewFrameTime = FFrameTime::FromDecimal(InNewValue);
1076 Объявляет — const double NewTimeSeconds = TickResolution.AsSeconds(NewFrameTime);
1078 Объявляет — const double CurrentViewStart = TimeSliderController->GetViewRange().GetLowerBoundValue();
1079 Объявляет — const double CurrentViewEnd = TimeSliderController->GetViewRange().GetUpperBoundValue();
1080 Объявляет — const double ViewDuration = CurrentViewEnd - CurrentViewStart;
1082 Объявляет — const double NewViewStart = NewTimeSeconds - ViewDuration * 0.5;
1083 Объявляет — const double NewViewEnd = NewTimeSeconds + ViewDuration * 0.5;
1085 Объявляет — const double CurrentClampStart = TimeSliderController->GetClampRange().GetLowerBoundValue();
1086 Объявляет — const double CurrentClampEnd = TimeSliderController->GetClampRange().GetUpperBoundValue();
1088 Объявляет — const double NewClampStart = FMath::Min(CurrentClampStart, NewViewStart);
1089 Объявляет — const double NewClampEnd = FMath::Max(CurrentClampEnd, NewViewEnd);
1091 Вызывает TimeSliderController->SetClampRange(NewClampStart, NewClampEnd)
1092 Вызывает TimeSliderController->SetViewRange(NewViewStart, NewViewEnd, EViewRangeInterpolation::Animated)
1094 Вызывает TimeSliderController->SetScrubPosition(NewFrameTime, true)
```

<a id="sym-1094980"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::CutSelectedKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 1097 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::CutSelectedKeys()
```

AST · строки 1097–1121

```
1099 Объявляет — using namespace ToolableTimelineClipboard;
1101 Объявляет — const TSharedPtr<FSequencer> Sequencer = GetSequencer();
1102 Если (!Sequencer.IsValid())
1104   Завершает вызов без значения
1107 Объявляет — const TSharedPtr<FToolableTimelineClipboard> Clipboard = BuildClipboardFromTimelineKeys(*this, *Sequencer);
1108 Если (!Clipboard.IsValid())
1110   Завершает вызов без значения
1113 Объявляет — const FScopedTransaction Transaction(LOCTEXT("CutSelectedKeys_Transaction", "Cut Selected Keys"));
1115 Записывает в TimelineKeyClipboard значение Clipboard
1117 Если (Internal_DeleteSelectedKeys())
1119   Вызывает KeySelection.ClearSelectedAndHoveredKeys(/*bInSync=*/false)
```

<a id="sym-1094981"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::CanCutSelectedKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 1123 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeline::CanCutSelectedKeys() const
```

Возвращает результат ToolableTimelineClipboard::HasAnyKeysForClipboardOperation с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1123–1126

```
1125 Возвращает ToolableTimelineClipboard::HasAnyKeysForClipboardOperation(*this)
```

<a id="sym-1094982"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::CopySelectedKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 1128 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::CopySelectedKeys()
```

AST · строки 1128–1137

```
1130 Объявляет — const TSharedPtr<FSequencer> Sequencer = GetSequencer();
1131 Если (!Sequencer.IsValid())
1133   Завершает вызов без значения
1136 Записывает в TimelineKeyClipboard значение ToolableTimelineClipboard::BuildClipboardFromTimelineKeys(*this, *Sequencer)
```

<a id="sym-1094983"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::CanCopySelectedKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 1139 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeline::CanCopySelectedKeys() const
```

Возвращает результат ToolableTimelineClipboard::HasAnyKeysForClipboardOperation с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1139–1142

```
1141 Возвращает ToolableTimelineClipboard::HasAnyKeysForClipboardOperation(*this)
```

<a id="sym-1094984"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::PasteSelectedKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 1144 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::PasteSelectedKeys()
```

AST · строки 1144–1160

```
1146 Объявляет — const TSharedPtr<FSequencer> Sequencer = GetSequencer();
1147 Если (!Sequencer.IsValid() || Sequencer->IsReadOnly())
1149   Завершает вызов без значения
1152 Если (!TimelineKeyClipboard.IsValid() || TimelineKeyClipboard->IsEmpty())
1154   Завершает вызов без значения
1157 Объявляет — const FScopedTransaction Transaction(LOCTEXT("PasteSelectedKeys_Transaction", "Paste Keys"));
1159 Вызывает ToolableTimelineClipboard::PasteClipboardIntoCachedChannels(*this, *Sequencer, *TimelineKeyClipboard)
```

<a id="sym-1094985"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::CanPasteSelectedKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 1162 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeline::CanPasteSelectedKeys() const
```

AST · строки 1162–1169

```
1164 Объявляет — const TSharedPtr<FSequencer> Sequencer = GetSequencer();
1165 Возвращает Sequencer.IsValid() && !Sequencer->IsReadOnly() && TimelineKeyClipboard.IsValid() && ToolableTimelineClipboard::CanPasteClipboardIntoCachedChannels(*this, *TimelineKeyClipboard)
```

<a id="sym-1094986"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::DeleteSelectedKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 1171 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::DeleteSelectedKeys()
```

AST · строки 1171–1179

```
1173 Объявляет — const FScopedTransaction Transaction(LOCTEXT("DeleteSelectedKeys_Transaction", "Delete Selected Keys"));
1175 Если (Internal_DeleteSelectedKeys())
1177   Вызывает KeySelection.ClearSelectedAndHoveredKeys(/*bInSync=*/false)
```

<a id="sym-1094987"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::CanDeleteSelectedKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 1181 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeline::CanDeleteSelectedKeys() const
```

AST · строки 1181–1190

```
1183 Объявляет — const TSharedPtr<FSequencer> Sequencer = GetSequencer();
1184 Если (!Sequencer.IsValid() || Sequencer->IsReadOnly())
1186   Возвращает false
1189 Возвращает ToolableTimelineClipboard::HasAnyKeysForClipboardOperation(*this)
```

<a id="sym-1094988"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::SelectAllKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 1192 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::SelectAllKeys()
```

AST · строки 1192–1232

```
1194 Объявляет — TSet<FSequencerSelectedKey> AllKeys;
1196 Перебор — for (const TWeakViewModelPtr<FChannelModel>& WeakChannelModel : GetChannelModels())
1198   Объявляет — const TSharedPtr<FChannelModel> ChannelModel = WeakChannelModel.Pin();
1199   Если (!ChannelModel.IsValid())
1201     Переходит к следующей итерации — continue;
1204   Объявляет — UMovieSceneSection* const Section = ChannelModel->GetSection();
1205   Если (!Section)
1207     Переходит к следующей итерации — continue;
1210   Объявляет — const TSharedPtr<IKeyArea> KeyArea = ChannelModel->GetKeyArea();
1211   Если (!KeyArea.IsValid())
1213     Переходит к следующей итерации — continue;
1216   Объявляет — TArray<FKeyHandle> KeyHandles;
1217   Вызывает KeyArea->GetKeyHandles(KeyHandles)
1219   Перебор — for (const FKeyHandle KeyHandle : KeyHandles)
1221     Вызывает AllKeys.Add(FSequencerSelectedKey(*Section, ChannelModel, KeyHandle))
1225 Объявляет — const bool bSelectionChanged = KeySelection.SetSelectedKeys(AllKeys, /*bInSync=*/false);
1226 Объявляет — const bool bSelectionStateChanged = KeySelection.ResetHoveredKeysAndSelectionPreview();
1228 Если (bSelectionChanged || bSelectionStateChanged)
1230   Вызывает SyncSelectionToSequencerAndCurveEditor()
```

<a id="sym-1094989"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::ExecuteSetKeyCommand

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 1234 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::ExecuteSetKeyCommand()
```

Передаёт управление SetKey без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1234–1237

```
1236 Вызывает SetKey()
```

<a id="sym-1094990"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::CanExecuteSetKeyCommand

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 1239 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeline::CanExecuteSetKeyCommand() const
```

Возвращает результат CanSetKey без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1239–1242

```
1241 Возвращает CanSetKey()
```

<a id="sym-1094991"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::ExecuteTransformKeyCommand

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 1244 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::ExecuteTransformKeyCommand()
```

Передаёт управление SetTransformKey с аргументами EMovieSceneTransformChannel::All. Сам вызов записан как отдельная инструкция.

AST · строки 1244–1247

```
1246 Вызывает SetTransformKey(EMovieSceneTransformChannel::All)
```

<a id="sym-1094992"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::ExecuteTransformKeyCommand

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 1249 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::ExecuteTransformKeyCommand(const EMovieSceneTransformChannel InChannel)
```

Передаёт управление SetTransformKey с аргументами InChannel. Сам вызов записан как отдельная инструкция.

AST · строки 1249–1252

```
1251 Вызывает SetTransformKey(InChannel)
```

<a id="sym-1094993"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::CanExecuteTransformKeyCommand

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 1254 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeline::CanExecuteTransformKeyCommand() const
```

Возвращает результат CanSetTransformKey с аргументами EMovieSceneTransformChannel::All. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1254–1257

```
1256 Возвращает CanSetTransformKey(EMovieSceneTransformChannel::All)
```

<a id="sym-1094994"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::CanExecuteTransformKeyCommand

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 1259 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeline::CanExecuteTransformKeyCommand(const EMovieSceneTransformChannel InChannel) const
```

Возвращает результат CanSetTransformKey с аргументами InChannel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1259–1262

```
1261 Возвращает CanSetTransformKey(InChannel)
```

<a id="sym-1094995"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::ExecuteDeleteTransformKeyCommand

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 1264 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::ExecuteDeleteTransformKeyCommand(const EMovieSceneTransformChannel InChannel)
```

Передаёт управление DeleteTransformKey с аргументами InChannel. Сам вызов записан как отдельная инструкция.

AST · строки 1264–1267

```
1266 Вызывает DeleteTransformKey(InChannel)
```

<a id="sym-1094996"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::CanExecuteDeleteTransformKeyCommand

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 1269 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeline::CanExecuteDeleteTransformKeyCommand(const EMovieSceneTransformChannel InChannel) const
```

Возвращает результат CanDeleteTransformKey с аргументами InChannel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1269–1272

```
1271 Возвращает CanDeleteTransformKey(InChannel)
```

<a id="sym-1094997"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::ExecuteCurveEditorAction

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 1274 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeline::ExecuteCurveEditorAction(const TSharedPtr<const FUICommandInfo> & InCommand)
```

AST · строки 1274–1303

```
1276 Объявляет — const TSharedPtr<ISequencer> Sequencer = GetSequencer();
1277 Если (!Sequencer.IsValid())
1279   Возвращает false
1282 Объявляет — const TSharedPtr<FCurveEditor> CurveEditor = Utils::GetSequencerCurveEditor(*Sequencer);
1283 Если (!CurveEditor.IsValid())
1285   Возвращает false
1288 Объявляет — const TSharedPtr<FUICommandList> CurveEditorCommandList = CurveEditor->GetCommands();
1289 Если (!CurveEditorCommandList.IsValid())
1291   Возвращает false
1294 Объявляет — const FUIAction* const Action = CurveEditorCommandList->GetActionForCommand(InCommand);
1295 Если (!Action)
1297   Возвращает false
1300 Вызывает SyncSelectionToSequencerAndCurveEditor()
1302 Возвращает Action->Execute()
```

<a id="sym-1094998"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::HasToolRangeKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 1305 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeline::HasToolRangeKeys() const
```

AST · строки 1305–1309

```
1307 Объявляет — const TSharedPtr<FToolableTimelineBaseTool> ActiveTool = TimeSliderController->GetActiveTool();
1308 Возвращает ActiveTool.IsValid() && !ActiveTool->GetToolRangeKeys().IsEmpty()
```

<a id="sym-1094999"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::SetKey

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 1311 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::SetKey()
```

AST · строки 1311–1339

```
1313 Объявляет — const TSharedPtr<FSequencer> Sequencer = GetSequencer();
1314 Если (!Sequencer.IsValid() || Sequencer->IsReadOnly())
1316   Завершает вызов без значения
1322 Объявляет — const TSet<TWeakViewModelPtr<FChannelModel>> ChannelModels = GetDisplayModeChannelModelsToKey(*this, true);
1323 Если (KeyHelperUtils::HasKeyableChannelModels(ChannelModels))
1325   Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetKey_Transaction", "Set Key"));
1327   Объявляет — const FFrameNumber KeyTime = Sequencer->GetLocalTime().Time.FrameNumber;
1328   Вызывает FAddKeyOperation::FromChannelModels(ChannelModels).Commit(KeyTime, *Sequencer)
1329   Завершает вызов без значения
1334 Объявляет — const bool bCanKeySelectedActors = ShouldKeySelectedActorsForDisplayMode(*this);
1335 Если (bCanKeySelectedActors)
1337   Вызывает Sequencer->AddTransformKeysForSelectedObjectsInternal(EMovieSceneTransformChannel::All)
```

<a id="sym-1095000"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::CanSetKey

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 1341 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeline::CanSetKey() const
```

AST · строки 1341–1356

```
1343 Объявляет — const TSharedPtr<FSequencer> Sequencer = GetSequencer();
1344 Если (!Sequencer.IsValid() || Sequencer->IsReadOnly())
1346   Возвращает false
1349 Если (KeyHelperUtils::HasKeyableChannelModels(GetDisplayModeChannelModelsToKey(*this, true)))
1351   Возвращает true
1354 Возвращает ShouldKeySelectedActorsForDisplayMode(*this) && Sequencer->CanAddTransformKeysForSelectedObjectsInternal(EMovieSceneTransformChannel::All)
```

