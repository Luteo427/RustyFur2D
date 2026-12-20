# Записи 517001–518000

[По модулям](README.md) · [Предыдущий том](symbols-0517.md) · [Следующий том](symbols-0519.md)

<a id="sym-517001"></a>

## UTemplateSequenceCameraPreviewSystem::EnableNextFrame

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Systems/TemplateSequenceCameraPreviewSystem.h, строка 24 · prototype

```
void UTemplateSequenceCameraPreviewSystem::EnableNextFrame()
```

[Разбор связанной реализации](symbols-0517.md#sym-516991)

Комментарий исходника

```
Update the root camera's initial transform to the current editor viewport transform.
```

<a id="sym-517002"></a>

## UTemplateSequenceCameraPreviewSystem::DisableNextFrame

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Systems/TemplateSequenceCameraPreviewSystem.h, строка 26 · prototype

```
void UTemplateSequenceCameraPreviewSystem::DisableNextFrame()
```

[Разбор связанной реализации](symbols-0517.md#sym-516992)

Комментарий исходника

```
Revert the root camera's initial transform to the origin.
```

<a id="sym-517003"></a>

## UTemplateSequenceCameraPreviewSystem::IsRelevantImpl

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Systems/TemplateSequenceCameraPreviewSystem.h, строка 30 · prototype

```
bool UTemplateSequenceCameraPreviewSystem::IsRelevantImpl(UMovieSceneEntitySystemLinker * InLinker) const
```

[Разбор связанной реализации](symbols-0517.md#sym-516994)

<a id="sym-517004"></a>

## UTemplateSequenceCameraPreviewSystem::OnRun

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Systems/TemplateSequenceCameraPreviewSystem.h, строка 31 · prototype

```
void UTemplateSequenceCameraPreviewSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-0517.md#sym-516995)

<a id="sym-517005"></a>

## FTemplateSequenceEditorModule::FTemplateSequenceEditorModule

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorModule.cpp, строка 24 · function

```
FTemplateSequenceEditorModule::FTemplateSequenceEditorModule()
```

AST · строки 24–27

```
25 Инициализирует — : Settings(nullptr)
26 Пустое тело функции.
```

<a id="sym-517006"></a>

## FTemplateSequenceEditorModule::StartupModule

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorModule.cpp, строка 29 · function

```
void FTemplateSequenceEditorModule::StartupModule()
```

AST · строки 29–35

```
31 Вызывает RegisterSettings()
32 Вызывает RegisterSequenceEditor()
33 Вызывает RegisterTrackEditors()
34 Вызывает RegisterSequenceCustomizations()
```

<a id="sym-517007"></a>

## FTemplateSequenceEditorModule::ShutdownModule

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorModule.cpp, строка 37 · function

```
void FTemplateSequenceEditorModule::ShutdownModule()
```

AST · строки 37–43

```
39 Вызывает UnregisterSequenceCustomizations()
40 Вызывает UnregisterTrackEditors()
41 Вызывает UnregisterSequenceEditor()
42 Вызывает UnregisterSettings()
```

<a id="sym-517008"></a>

## FTemplateSequenceEditorModule::AddReferencedObjects

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorModule.cpp, строка 46 · function

```
void FTemplateSequenceEditorModule::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 46–52

```
48 Если (Settings != nullptr)
50   Вызывает Collector.AddReferencedObject(Settings)
```

<a id="sym-517009"></a>

## FTemplateSequenceEditorModule::GetReferencerName

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorModule.cpp, строка 53 · function

```
FString FTemplateSequenceEditorModule::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FTemplateSequenceEditorModule". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает TEXT("FTemplateSequenceEditorModule")
```

<a id="sym-517010"></a>

## FTemplateSequenceEditorModule::RegisterSettings

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorModule.cpp, строка 59 · function

```
void FTemplateSequenceEditorModule::RegisterSettings()
```

AST · строки 59–78

```
61 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
63 Если (SettingsModule != nullptr)
65   Вызывает SettingsModule->RegisterSettings("Project", "Plugins", "TemplateSequenceEditor", LOCTEXT("TemplateSequenceEditorProjectSettingsName", "Template Sequence Editor"), LOCTEXT("TemplateSequenceEditorProjectSettingsDescription", "Configure the Template Sequence Editor."), GetMutableDefault<UTemplateSequenceEditorSettings>() )
71   Записывает в Settings значение USequencerSettingsContainer::GetOrCreate<USequencerSettings>(TEXT("TemplateSequenceEditor"))
73   Вызывает SettingsModule->RegisterSettings("Editor", "ContentEditors", "TemplateSequenceEditor", LOCTEXT("TemplateSequenceEditorSettingsName", "Template Sequence Editor"), LOCTEXT("TemplateSequenceEditorSettingsDescription", "Configure the look and feel of the Template Sequence Editor."), Settings)
```

<a id="sym-517011"></a>

## FTemplateSequenceEditorModule::UnregisterSettings

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorModule.cpp, строка 80 · function

```
void FTemplateSequenceEditorModule::UnregisterSettings()
```

AST · строки 80–89

```
82 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
84 Если (SettingsModule != nullptr)
86   Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "TemplateSequenceEditor")
87   Вызывает SettingsModule->UnregisterSettings("Editor", "ContentEditors", "TemplateSequenceEditor")
```

<a id="sym-517012"></a>

## FTemplateSequenceEditorModule::RegisterSequenceEditor

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorModule.cpp, строка 91 · function

```
void FTemplateSequenceEditorModule::RegisterSequenceEditor()
```

AST · строки 91–95

```
93 Объявляет — ISequencerModule& SequencerModule = FModuleManager::LoadModuleChecked<ISequencerModule>("Sequencer");
94 Записывает в SequenceEditorHandle значение SequencerModule.RegisterSequenceEditor(UTemplateSequence::StaticClass(), MakeUnique<FMovieSceneSequenceEditor_TemplateSequence>())
```

<a id="sym-517013"></a>

## FTemplateSequenceEditorModule::UnregisterSequenceEditor

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorModule.cpp, строка 97 · function

```
void FTemplateSequenceEditorModule::UnregisterSequenceEditor()
```

AST · строки 97–104

```
99 Объявляет — ISequencerModule* SequencerModule = FModuleManager::GetModulePtr<ISequencerModule>("Sequencer");
100 Если (SequencerModule)
102   Вызывает SequencerModule->UnregisterSequenceEditor(SequenceEditorHandle)
```

<a id="sym-517014"></a>

## FTemplateSequenceEditorModule::RegisterTrackEditors

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorModule.cpp, строка 106 · function

```
void FTemplateSequenceEditorModule::RegisterTrackEditors()
```

AST · строки 106–110

```
108 Объявляет — ISequencerModule& SequencerModule = FModuleManager::LoadModuleChecked<ISequencerModule>("Sequencer");
109 Записывает в TemplateSequenceTrackCreateEditorHandle значение SequencerModule.RegisterTrackEditor(FOnCreateTrackEditor::CreateStatic(&FTemplateSequenceTrackEditor::CreateTrackEditor))
```

<a id="sym-517015"></a>

## FTemplateSequenceEditorModule::UnregisterTrackEditors

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorModule.cpp, строка 112 · function

```
void FTemplateSequenceEditorModule::UnregisterTrackEditors()
```

AST · строки 112–119

```
114 Объявляет — ISequencerModule* SequencerModule = FModuleManager::GetModulePtr<ISequencerModule>("Sequencer");
115 Если (SequencerModule)
117   Вызывает SequencerModule->UnRegisterTrackEditor(TemplateSequenceTrackCreateEditorHandle)
```

<a id="sym-517016"></a>

## FTemplateSequenceEditorModule::RegisterSequenceCustomizations

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorModule.cpp, строка 121 · function

```
void FTemplateSequenceEditorModule::RegisterSequenceCustomizations()
```

AST · строки 121–134

```
123 Объявляет — ISequencerModule& SequencerModule = FModuleManager::LoadModuleChecked<ISequencerModule>("Sequencer");
124 Вызывает SequencerModule.GetSequencerCustomizationManager()->RegisterInstancedSequencerCustomization(UTemplateSequence::StaticClass(), FOnGetSequencerCustomizationInstance::CreateLambda([]() { return new FTemplateSequenceCustomization(); }))
129 Вызывает SequencerModule.GetSequencerCustomizationManager()->RegisterInstancedSequencerCustomization(UCameraAnimationSequence::StaticClass(), FOnGetSequencerCustomizationInstance::CreateLambda([]() { return new FCameraAnimationSequenceCustomization(); }))
```

<a id="sym-517017"></a>

## FTemplateSequenceEditorModule::RegisterSequenceCustomizations::__anon9e10df5f0102

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorModule.cpp, строка 126 · function

```
FTemplateSequenceEditorModule::RegisterSequenceCustomizations::__anon9e10df5f0102()
```

Лямбда AST · строки 126–128

```
125 Захват лямбды — []
127 Возвращает new FTemplateSequenceCustomization()
```

<a id="sym-517018"></a>

## FTemplateSequenceEditorModule::RegisterSequenceCustomizations::__anon9e10df5f0202

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorModule.cpp, строка 131 · function

```
FTemplateSequenceEditorModule::RegisterSequenceCustomizations::__anon9e10df5f0202()
```

Лямбда AST · строки 131–133

```
130 Захват лямбды — []
132 Возвращает new FCameraAnimationSequenceCustomization()
```

<a id="sym-517019"></a>

## FTemplateSequenceEditorModule::UnregisterSequenceCustomizations

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorModule.cpp, строка 136 · function

```
void FTemplateSequenceEditorModule::UnregisterSequenceCustomizations()
```

AST · строки 136–144

```
138 Если (UObjectInitialized())
140   Объявляет — ISequencerModule& SequencerModule = FModuleManager::LoadModuleChecked<ISequencerModule>("Sequencer");
141   Вызывает SequencerModule.GetSequencerCustomizationManager()->UnregisterInstancedSequencerCustomization(UCameraAnimationSequence::StaticClass())
142   Вызывает SequencerModule.GetSequencerCustomizationManager()->UnregisterInstancedSequencerCustomization(UTemplateSequence::StaticClass())
```

<a id="sym-517020"></a>

## IMPLEMENT_MODULE

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorModule.cpp, строка 154 · prototype

```
IMPLEMENT_MODULE(FTemplateSequenceEditorModule,TemplateSequenceEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-517021"></a>

## FTemplateSequenceEditorToolkit::FTemplateSequenceEditorToolkit

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorToolkit.cpp, строка 28 · function

```
FTemplateSequenceEditorToolkit::FTemplateSequenceEditorToolkit(const TSharedRef<ISlateStyle> & InStyle)
```

AST · строки 28–36

```
29 Инициализирует — : TemplateSequence(nullptr) , Style(InStyle)
32 Объявляет — ISequencerModule& SequencerModule = FModuleManager::Get().LoadModuleChecked<ISequencerModule>("Sequencer");
33 Объявляет — int32 NewIndex = SequencerModule.GetAddTrackMenuExtensibilityManager()->GetExtenderDelegates().Add( FAssetEditorExtender::CreateRaw(this, &FTemplateSequenceEditorToolkit::HandleMenuExtensibilityGetExtender));
35 Записывает в SequencerExtenderHandle значение SequencerModule.GetAddTrackMenuExtensibilityManager()->GetExtenderDelegates()[NewIndex].GetHandle()
```

<a id="sym-517022"></a>

## FTemplateSequenceEditorToolkit::~FTemplateSequenceEditorToolkit

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorToolkit.cpp, строка 38 · function

```
FTemplateSequenceEditorToolkit::~FTemplateSequenceEditorToolkit()
```

AST · строки 38–60

```
40 Вызывает FLevelEditorSequencerIntegration::Get().RemoveSequencer(Sequencer.ToSharedRef())
42 Вызывает Sequencer->Close()
44 Если (FModuleManager::Get().IsModuleLoaded(TEXT("LevelEditor")))
46   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
49   Вызывает LevelEditorModule.AttachSequencer(SNullWidget::NullWidget, nullptr)
50   Вызывает FLevelEditorSequencerIntegration::Get().RemoveSequencer(Sequencer.ToSharedRef())
52   Вызывает LevelEditorModule.OnMapChanged().RemoveAll(this)
55 Объявляет — ISequencerModule& SequencerModule = FModuleManager::Get().LoadModuleChecked<ISequencerModule>("Sequencer");
56 Вызывает SequencerModule.GetAddTrackMenuExtensibilityManager()->GetExtenderDelegates().RemoveAll([this](const FAssetEditorExtender& Extender) { return SequencerExtenderHandle == Extender.GetHandle(); })
```

<a id="sym-517023"></a>

## FTemplateSequenceEditorToolkit::~FTemplateSequenceEditorToolkit::__anon79edf13f0102

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorToolkit.cpp, строка 57 · function

```
FTemplateSequenceEditorToolkit::~FTemplateSequenceEditorToolkit::__anon79edf13f0102(const FAssetEditorExtender& Extender)
```

Лямбда AST · строки 57–59

```
56 Захват лямбды — [this]
58 Возвращает SequencerExtenderHandle == Extender.GetHandle()
```

<a id="sym-517024"></a>

## FTemplateSequenceEditorToolkit::Initialize

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorToolkit.cpp, строка 62 · function

```
void FTemplateSequenceEditorToolkit::Initialize(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UTemplateSequence * InTemplateSequence,const FTemplateSequenceToolkitParams & ToolkitParams)
```

AST · строки 62–139

```
65 Объявляет — const TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout("Standalone_TemplateSequenceEditor") ->AddArea ( FTabManager::NewPrimaryArea() ->Split ( FTabManager::NewStack() ->AddTab(SequencerMainTabId, ETabState::OpenedTab) ) );
76 Записывает в TemplateSequence значение InTemplateSequence
77 Записывает в PlaybackContext значение MakeShared<FTemplateSequenceEditorPlaybackContext>()
79 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
80 Объявляет — const bool bCreateDefaultToolbar = false;
82 Вызывает FAssetEditorToolkit::InitAssetEditor(Mode, InitToolkitHost, SequencerDefs::SequencerAppIdentifier, StandaloneDefaultLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, TemplateSequence)
84 Объявляет — TSharedRef<FTemplateSequenceEditorSpawnRegister> SpawnRegister = MakeShareable(new FTemplateSequenceEditorSpawnRegister());
87 Объявляет — FSequencerInitParams SequencerInitParams;
89 Записывает в SequencerInitParams.RootSequence значение TemplateSequence
90 Записывает в SequencerInitParams.bEditWithinLevelEditor значение true
91 Записывает в SequencerInitParams.ToolkitHost значение InitToolkitHost
92 Записывает в SequencerInitParams.SpawnRegister значение SpawnRegister
93 Записывает в SequencerInitParams.HostCapabilities.bSupportsCurveEditor значение true
94 Записывает в SequencerInitParams.HostCapabilities.bSupportsSaveMovieSceneAsset значение true
96 Вызывает SequencerInitParams.PlaybackContext.Bind(PlaybackContext.ToSharedRef(), &FTemplateSequenceEditorPlaybackContext::GetPlaybackContext)
98 Записывает в SequencerInitParams.ViewParams.UniqueName значение "TemplateSequenceEditor"
99 Записывает в SequencerInitParams.ViewParams.ScrubberStyle значение ESequencerScrubberStyle::FrameBlock
100 Вызывает SequencerInitParams.ViewParams.OnReceivedFocus.BindRaw(this, &FTemplateSequenceEditorToolkit::OnSequencerReceivedFocus)
103 Записывает в Sequencer значение FModuleManager::LoadModuleChecked<ISequencerModule>("Sequencer").CreateSequencer(SequencerInitParams)
104 Вызывает SpawnRegister->SetSequencer(Sequencer)
105 Вызывает Sequencer->OnActorAddedToSequencer().AddSP(this, &FTemplateSequenceEditorToolkit::HandleActorAddedToSequencer)
107 Объявляет — FLevelEditorSequencerIntegrationOptions Options;
108 Записывает в Options.bRequiresLevelEvents значение true
109 Записывает в Options.bRequiresActorEvents значение true
110 Вызывает FLevelEditorSequencerIntegration::Get().AddSequencer(Sequencer.ToSharedRef(), Options)
112 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
116 Объявляет — TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager();
117 Если (LevelEditorTabManager->FindExistingLiveTab(FName("LevelEditorSceneOutliner")).IsValid())
119   Вызывает LevelEditorTabManager->TryInvokeTab(FName("LevelEditorSceneOutliner"))->RequestCloseTab()
120   Вызывает LevelEditorTabManager->TryInvokeTab(FName("LevelEditorSceneOutliner"))
125 Объявляет — const UTemplateSequenceEditorSettings* Settings = GetDefault<UTemplateSequenceEditorSettings>();
126 Если (Settings->bCameraInitiallyAdditiveToViewport)
128   Вызывает UTemplateSequenceCameraPreviewSystem::EnableNextFrame()
131 Объявляет — TSharedPtr<SDockTab> DockTab = LevelEditorModule.AttachSequencer(Sequencer->GetSequencerWidget(), SharedThis(this));
132 Если (DockTab.IsValid())
134   Объявляет — TAttribute<FText> LabelSuffix = TAttribute<FText>(this, &FTemplateSequenceEditorToolkit::GetTabSuffix);
135   Вызывает DockTab->SetTabLabelSuffix(LabelSuffix)
138 Вызывает LevelEditorModule.OnMapChanged().AddRaw(this, &FTemplateSequenceEditorToolkit::HandleMapChanged)
```

<a id="sym-517025"></a>

## FTemplateSequenceEditorToolkit::GetBaseToolkitName

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorToolkit.cpp, строка 141 · function

```
FText FTemplateSequenceEditorToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "Template Sequence Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает LOCTEXT("AppLabel", "Template Sequence Editor")
```

<a id="sym-517026"></a>

## FTemplateSequenceEditorToolkit::GetToolkitFName

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorToolkit.cpp, строка 146 · function

```
FName FTemplateSequenceEditorToolkit::GetToolkitFName() const
```

AST · строки 146–150

```
148 Объявляет — static FName SequencerName("TemplateSequenceEditor");
149 Возвращает SequencerName
```

<a id="sym-517027"></a>

## FTemplateSequenceEditorToolkit::GetWorldCentricTabPrefix

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorToolkit.cpp, строка 152 · function

```
FString FTemplateSequenceEditorToolkit::GetWorldCentricTabPrefix() const
```

AST · строки 152–155

```
154 Возвращает LOCTEXT("WorldCentricTabPrefix", "Sequencer ").ToString()
```

<a id="sym-517028"></a>

## FTemplateSequenceEditorToolkit::GetTabSuffix

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorToolkit.cpp, строка 157 · function

```
FText FTemplateSequenceEditorToolkit::GetTabSuffix() const
```

AST · строки 157–173

```
159 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
161 Если (Sequence == nullptr)
163   Возвращает FText::GetEmpty()
166 Объявляет — const bool bIsDirty = Sequence->GetMovieScene()->GetOuter()->GetOutermost()->IsDirty();
167 Если (bIsDirty)
169   Возвращает LOCTEXT("TabSuffixAsterix", "*")
172 Возвращает FText::GetEmpty()
```

<a id="sym-517029"></a>

## FTemplateSequenceEditorToolkit::GetWorldCentricTabColorScale

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorToolkit.cpp, строка 175 · function

```
FLinearColor FTemplateSequenceEditorToolkit::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами 0.7f, 0.0f, 0.0f, 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает FLinearColor(0.7f, 0.0f, 0.0f, 0.5f)
```

<a id="sym-517030"></a>

## FTemplateSequenceEditorToolkit::RegisterTabSpawners

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorToolkit.cpp, строка 180 · function

```
void FTemplateSequenceEditorToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 180–186

```
182 Если (IsWorldCentricAssetEditor())
184   Завершает вызов без значения
```

<a id="sym-517031"></a>

## FTemplateSequenceEditorToolkit::UnregisterTabSpawners

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorToolkit.cpp, строка 188 · function

```
void FTemplateSequenceEditorToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 188–197

```
190 Если (!IsWorldCentricAssetEditor())
192   Вызывает InTabManager->UnregisterTabSpawner(SequencerMainTabId)
195 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
196 Вызывает LevelEditorModule.AttachSequencer(SNullWidget::NullWidget, nullptr)
```

<a id="sym-517032"></a>

## FTemplateSequenceEditorToolkit::HandleMenuExtensibilityGetExtender

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorToolkit.cpp, строка 199 · function

```
TSharedRef<FExtender> FTemplateSequenceEditorToolkit::HandleMenuExtensibilityGetExtender(const TSharedRef<FUICommandList> CommandList,const TArray<UObject * > ContextSensitiveObjects)
```

AST · строки 199–209

```
201 Объявляет — TSharedRef<FExtender> AddTrackMenuExtender(new FExtender());
202 Вызывает AddTrackMenuExtender->AddMenuExtension( SequencerMenuExtensionPoints::AddTrackMenu_PropertiesSection, EExtensionHook::Before, CommandList, FMenuExtensionDelegate::CreateRaw(this, &FTemplateSequenceEditorToolkit::HandleTrackMenuExtensionAddTrack, ContextSensitiveObjects))
208 Возвращает AddTrackMenuExtender
```

<a id="sym-517033"></a>

## FTemplateSequenceEditorToolkit::HandleTrackMenuExtensionAddTrack

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorToolkit.cpp, строка 211 · function

```
void FTemplateSequenceEditorToolkit::HandleTrackMenuExtensionAddTrack(FMenuBuilder & AddTrackMenuBuilder,TArray<UObject * > ContextObjects)
```

AST · строки 211–239

```
214 Если (ContextObjects.Num() != 1)
216   Завершает вызов без значения
219 Объявляет — AActor* Actor = Cast<AActor>(ContextObjects[0]);
220 Если (Actor == nullptr)
222   Завершает вызов без значения
225 Вызывает AddTrackMenuBuilder.BeginSection("Components", LOCTEXT("ComponentsSection", "Components"))
227 Перебор — for (UActorComponent* Component : Actor->GetComponents())
229   Если (Component)
231     Объявляет — FUIAction AddComponentAction(FExecuteAction::CreateSP(this, &FTemplateSequenceEditorToolkit::HandleAddComponentActionExecute, Component));
232     Объявляет — FText AddComponentLabel = FText::FromString(Component->GetName());
233     Объявляет — FText AddComponentToolTip = FText::Format(LOCTEXT("ComponentToolTipFormat", "Add {0} component"), FText::FromString(Component->GetName()));
234     Вызывает AddTrackMenuBuilder.AddMenuEntry(AddComponentLabel, AddComponentToolTip, FSlateIcon(), AddComponentAction)
238 Вызывает AddTrackMenuBuilder.EndSection()
```

<a id="sym-517034"></a>

## FTemplateSequenceEditorToolkit::HandleAddComponentActionExecute

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorToolkit.cpp, строка 241 · function

```
void FTemplateSequenceEditorToolkit::HandleAddComponentActionExecute(UActorComponent * Component)
```

AST · строки 241–275

```
244 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddComponent", "Add Component"));
246 Объявляет — FString ComponentName = Component->GetName();
248 Объявляет — TArray<UActorComponent*> ActorComponents;
249 Вызывает ActorComponents.Add(Component)
251 Объявляет — USelection* SelectedActors = GEditor->GetSelectedActors();
252 Если (SelectedActors && SelectedActors->Num() > 0)
254   Цикл — for (FSelectionIterator Iter(*SelectedActors); Iter; ++Iter)
256     Объявляет — AActor* Actor = CastChecked<AActor>(*Iter);
258     Объявляет — TArray<UActorComponent*> OutActorComponents;
259     Вызывает Actor->GetComponents(OutActorComponents)
261     Перебор — for (UActorComponent* ActorComponent : OutActorComponents)
263       Если (ActorComponent->GetName() == ComponentName)
265         Вызывает ActorComponents.AddUnique(ActorComponent)
271 Перебор — for (UActorComponent* ActorComponent : ActorComponents)
273   Вызывает Sequencer->GetHandleToObject(ActorComponent)
```

<a id="sym-517035"></a>

## FTemplateSequenceEditorToolkit::HandleActorAddedToSequencer

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorToolkit.cpp, строка 277 · function

```
void FTemplateSequenceEditorToolkit::HandleActorAddedToSequencer(AActor * Actor,const FGuid Binding)
```

AST · строки 277–280

```
278 Пустое тело функции.
```

<a id="sym-517036"></a>

## FTemplateSequenceEditorToolkit::HandleMapChanged

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorToolkit.cpp, строка 282 · function

```
void FTemplateSequenceEditorToolkit::HandleMapChanged(UWorld * NewWorld,EMapChangeType MapChangeType)
```

AST · строки 282–289

```
284 Если ((MapChangeType == EMapChangeType::LoadMap || MapChangeType == EMapChangeType::NewMap || MapChangeType == EMapChangeType::TearDownWorld))
286   Вызывает Sequencer->GetSpawnRegister().CleanUp(*Sequencer)
287   Вызывает CloseWindow(EAssetEditorCloseReason::AssetUnloadingOrInvalid)
```

<a id="sym-517037"></a>

## FTemplateSequenceEditorToolkit::OnRequestClose

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorToolkit.cpp, строка 291 · function

```
bool FTemplateSequenceEditorToolkit::OnRequestClose(EAssetEditorCloseReason InCloseReason)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 291–294

```
293 Возвращает true
```

<a id="sym-517038"></a>

## FTemplateSequenceEditorToolkit::CanFindInContentBrowser

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorToolkit.cpp, строка 296 · function

```
bool FTemplateSequenceEditorToolkit::CanFindInContentBrowser() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 296–300

```
299 Возвращает false
```

<a id="sym-517039"></a>

## FTemplateSequenceEditorToolkit::OnSequencerReceivedFocus

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorToolkit.cpp, строка 302 · function

```
void FTemplateSequenceEditorToolkit::OnSequencerReceivedFocus()
```

AST · строки 302–308

```
304 Если (Sequencer.IsValid())
306   Вызывает FLevelEditorSequencerIntegration::Get().OnSequencerReceivedFocus(Sequencer.ToSharedRef())
```

<a id="sym-517040"></a>

## FTemplateSequenceEditorToolkit::FTemplateSequenceEditorToolkit

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorToolkit.h, строка 34 · prototype

```
FTemplateSequenceEditorToolkit::FTemplateSequenceEditorToolkit(const TSharedRef<ISlateStyle> & InStyle)
```

[Разбор связанной реализации](symbols-0518.md#sym-517021)

Комментарий исходника

```
Creates and initializes a new instance.

@param InStyle The style set to use.
```

<a id="sym-517041"></a>

## FTemplateSequenceEditorToolkit::~FTemplateSequenceEditorToolkit

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorToolkit.h, строка 37 · prototype

```
FTemplateSequenceEditorToolkit::~FTemplateSequenceEditorToolkit()
```

[Разбор связанной реализации](symbols-0518.md#sym-517022)

Комментарий исходника

```
Virtual destructor
```

<a id="sym-517042"></a>

## FTemplateSequenceEditorToolkit::Initialize

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorToolkit.h, строка 49 · prototype

```
void FTemplateSequenceEditorToolkit::Initialize(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UTemplateSequence * TemplateSequence,const FTemplateSequenceToolkitParams & ToolkitParams)
```

[Разбор связанной реализации](symbols-0518.md#sym-517024)

Комментарий исходника

```
Initialize this asset editor.

@param Mode Asset editing mode for this editor (standalone or world-centric).
@param InitToolkitHost When Mode is WorldCentric, this is the level editor instance to spawn this editor within.
@param TemplateSequence The animation to edit.
@param TrackEditorDelegates Delegates to call to create auto-key handlers for this sequencer.
```

<a id="sym-517043"></a>

## FTemplateSequenceEditorToolkit::AddReferencedObjects

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorToolkit.h, строка 54 · function

```
void FTemplateSequenceEditorToolkit::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами TemplateSequence. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает Collector.AddReferencedObject(TemplateSequence)
```

<a id="sym-517044"></a>

## FTemplateSequenceEditorToolkit::GetReferencerName

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorToolkit.h, строка 58 · function

```
FString FTemplateSequenceEditorToolkit::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FTemplateSequenceEditorToolkit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает TEXT("FTemplateSequenceEditorToolkit")
```

<a id="sym-517045"></a>

## FTemplateSequenceEditorToolkit::OnRequestClose

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorToolkit.h, строка 63 · prototype

```
bool FTemplateSequenceEditorToolkit::OnRequestClose(EAssetEditorCloseReason InCloseReason)
```

[Разбор связанной реализации](symbols-0518.md#sym-517037)

<a id="sym-517046"></a>

## FTemplateSequenceEditorToolkit::CanFindInContentBrowser

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorToolkit.h, строка 64 · prototype

```
bool FTemplateSequenceEditorToolkit::CanFindInContentBrowser() const
```

[Разбор связанной реализации](symbols-0518.md#sym-517038)

<a id="sym-517047"></a>

## FTemplateSequenceEditorToolkit::GetBaseToolkitName

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorToolkit.h, строка 69 · prototype

```
FText FTemplateSequenceEditorToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0518.md#sym-517025)

Комментарий исходника

```
~ IToolkit interface
```

<a id="sym-517048"></a>

## FTemplateSequenceEditorToolkit::GetToolkitFName

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorToolkit.h, строка 70 · prototype

```
FName FTemplateSequenceEditorToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0518.md#sym-517026)

<a id="sym-517049"></a>

## FTemplateSequenceEditorToolkit::GetWorldCentricTabPrefix

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorToolkit.h, строка 71 · prototype

```
FString FTemplateSequenceEditorToolkit::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0518.md#sym-517027)

<a id="sym-517050"></a>

## FTemplateSequenceEditorToolkit::GetTabSuffix

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorToolkit.h, строка 72 · prototype

```
FText FTemplateSequenceEditorToolkit::GetTabSuffix() const
```

[Разбор связанной реализации](symbols-0518.md#sym-517028)

<a id="sym-517051"></a>

## FTemplateSequenceEditorToolkit::GetWorldCentricTabColorScale

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorToolkit.h, строка 73 · prototype

```
FLinearColor FTemplateSequenceEditorToolkit::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0518.md#sym-517029)

<a id="sym-517052"></a>

## FTemplateSequenceEditorToolkit::RegisterTabSpawners

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorToolkit.h, строка 74 · prototype

```
void FTemplateSequenceEditorToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0518.md#sym-517030)

<a id="sym-517053"></a>

## FTemplateSequenceEditorToolkit::UnregisterTabSpawners

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorToolkit.h, строка 75 · prototype

```
void FTemplateSequenceEditorToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0518.md#sym-517031)

<a id="sym-517054"></a>

## FTemplateSequenceEditorToolkit::HandleMenuExtensibilityGetExtender

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorToolkit.h, строка 79 · prototype

```
TSharedRef<FExtender> FTemplateSequenceEditorToolkit::HandleMenuExtensibilityGetExtender(const TSharedRef<FUICommandList> CommandList,const TArray<UObject * > ContextSensitiveObjects)
```

[Разбор связанной реализации](symbols-0518.md#sym-517032)

<a id="sym-517055"></a>

## FTemplateSequenceEditorToolkit::HandleTrackMenuExtensionAddTrack

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorToolkit.h, строка 80 · prototype

```
void FTemplateSequenceEditorToolkit::HandleTrackMenuExtensionAddTrack(FMenuBuilder & AddTrackMenuBuilder,TArray<UObject * > ContextObjects)
```

[Разбор связанной реализации](symbols-0518.md#sym-517033)

<a id="sym-517056"></a>

## FTemplateSequenceEditorToolkit::HandleAddComponentActionExecute

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorToolkit.h, строка 81 · prototype

```
void FTemplateSequenceEditorToolkit::HandleAddComponentActionExecute(UActorComponent * Component)
```

[Разбор связанной реализации](symbols-0518.md#sym-517034)

<a id="sym-517057"></a>

## FTemplateSequenceEditorToolkit::HandleActorAddedToSequencer

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorToolkit.h, строка 83 · prototype

```
void FTemplateSequenceEditorToolkit::HandleActorAddedToSequencer(AActor * Actor,const FGuid Binding)
```

[Разбор связанной реализации](symbols-0518.md#sym-517035)

<a id="sym-517058"></a>

## FTemplateSequenceEditorToolkit::HandleMapChanged

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorToolkit.h, строка 85 · prototype

```
void FTemplateSequenceEditorToolkit::HandleMapChanged(class UWorld * NewWorld,EMapChangeType MapChangeType)
```

[Разбор связанной реализации](symbols-0518.md#sym-517036)

<a id="sym-517059"></a>

## FTemplateSequenceEditorToolkit::OnSequencerReceivedFocus

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TemplateSequenceEditorToolkit.h, строка 87 · prototype

```
void FTemplateSequenceEditorToolkit::OnSequencerReceivedFocus()
```

[Разбор связанной реализации](symbols-0518.md#sym-517039)

<a id="sym-517060"></a>

## FTemplateSequenceTrackEditor::FTemplateSequenceTrackEditor

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.cpp, строка 33 · function

```
FTemplateSequenceTrackEditor::FTemplateSequenceTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 33–36

```
34 Инициализирует — : FMovieSceneTrackEditor(InSequencer)
35 Пустое тело функции.
```

<a id="sym-517061"></a>

## FTemplateSequenceTrackEditor::CreateTrackEditor

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.cpp, строка 38 · function

```
TSharedRef<ISequencerTrackEditor> FTemplateSequenceTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 38–41

```
40 Возвращает MakeShareable(new FTemplateSequenceTrackEditor(InSequencer))
```

<a id="sym-517062"></a>

## FTemplateSequenceTrackEditor::GetDisplayName

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.cpp, строка 43 · function

```
FText FTemplateSequenceTrackEditor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "TemplateSequenceTrackEditor_DisplayName", "Template Sequence". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает LOCTEXT("TemplateSequenceTrackEditor_DisplayName", "Template Sequence")
```

<a id="sym-517063"></a>

## FTemplateSequenceTrackEditor::SupportsType

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.cpp, строка 48 · function

```
bool FTemplateSequenceTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

AST · строки 48–51

```
50 Возвращает Type == UTemplateSequenceTrack::StaticClass()
```

<a id="sym-517064"></a>

## FTemplateSequenceTrackEditor::SupportsSequence

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.cpp, строка 53 · function

```
bool FTemplateSequenceTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

AST · строки 53–63

```
55 Объявляет — ETrackSupport TrackSupported = InSequence ? InSequence->IsTrackSupported(UTemplateSequenceTrack::StaticClass()) : ETrackSupport::Default;
57 Если (TrackSupported == ETrackSupport::NotSupported)
59   Возвращает false
62 Возвращает (InSequence && (InSequence->IsA(ULevelSequence::StaticClass()) || InSequence->IsA(UTemplateSequence::StaticClass()))) || TrackSupported == ETrackSupport::Supported
```

<a id="sym-517065"></a>

## FTemplateSequenceTrackEditor::BuildObjectBindingTrackMenu

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.cpp, строка 65 · function

```
void FTemplateSequenceTrackEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

AST · строки 65–77

```
67 Если (ObjectClass->IsChildOf(AActor::StaticClass()))
69   Объявляет — const FText SubMenuEntryText = LOCTEXT("AddTemplateSequence", "Template Sequence");
70   Объявляет — const FText SubMenuEntryTooltip = LOCTEXT("AddTemplateSequenceTooltip", "Adds a track that can play a template sequence asset using the parent binding.");
72   Вызывает MenuBuilder.AddSubMenu( SubMenuEntryText, SubMenuEntryTooltip, FNewMenuDelegate::CreateRaw(this, &FTemplateSequenceTrackEditor::AddTemplateSequenceAssetSubMenu, ObjectBindings, ObjectClass) )
```

<a id="sym-517066"></a>

## FTemplateSequenceTrackEditor::BuildOutlinerEditWidget

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.cpp, строка 79 · function

```
TSharedPtr<SWidget> FTemplateSequenceTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

AST · строки 79–94

```
81 Объявляет — const UClass* ObjectClass = AcquireObjectClassFromObjectGuid(ObjectBinding);
83 Если (ObjectClass != nullptr)
85   Возвращает UE::Sequencer::MakeAddButton( LOCTEXT("TemplateSequenceAddButton", "Template Sequence"), FOnGetContent::CreateSP(this, &FTemplateSequenceTrackEditor::BuildTemplateSequenceAssetSubMenu, ObjectBinding, ObjectClass), Params.ViewModel)
90 Иначе
92   Возвращает TSharedPtr<SWidget>()
```

<a id="sym-517067"></a>

## FTemplateSequenceTrackEditor::MakeSectionInterface

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.cpp, строка 96 · function

```
TSharedRef<ISequencerSection> FTemplateSequenceTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

AST · строки 96–101

```
98 Вызывает check( SupportsType( SectionObject.GetOuter()->GetClass() ) )
100 Возвращает MakeShareable(new FTemplateSequenceSection(GetSequencer(), *CastChecked<UTemplateSequenceSection>(&SectionObject)))
```

<a id="sym-517068"></a>

## STemplateSequenceAssetSubMenu::SLATE_BEGIN_ARGS

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.cpp, строка 106 · function

```
STemplateSequenceAssetSubMenu::SLATE_BEGIN_ARGS(STemplateSequenceAssetSubMenu)
```

AST · строки 106–107

```
107 Пустое тело функции.
```

<a id="sym-517069"></a>

## STemplateSequenceAssetSubMenu::SLATE_END_ARGS

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.cpp, строка 108 · prototype

```
STemplateSequenceAssetSubMenu::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-517070"></a>

## STemplateSequenceAssetSubMenu::Construct

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.cpp, строка 110 · function

```
void STemplateSequenceAssetSubMenu::Construct(const FArguments & Args,TSharedPtr<FTemplateSequenceTrackEditor> InTrackEditor,TArray<FGuid> ObjectBindings,const UClass * InBaseClass)
```

AST · строки 110–241

```
112 Вызывает check(InBaseClass != nullptr)
113 Записывает в BaseClass значение InBaseClass
115 Записывает в TrackEditor значение InTrackEditor
117 Вызывает GConfig->GetBool(TEXT("TemplateSequence"), TEXT("ShowOutdatedAssetsInCameraAnimationTrackEditor"), bShowingHiddenAssets, GEditorPerProjectIni)
121 Объявляет — TSet<FString> BaseClassNames;
122 Объявляет — const UClass* CurBaseClass = InBaseClass;
123 Цикл с условием — while (CurBaseClass)
125   Вызывает BaseClassNames.Add(CurBaseClass->GetPathName())
126   Записывает в CurBaseClass значение CurBaseClass->GetSuperClass()
129 Объявляет — TSharedRef<FTemplateSequenceTrackEditor> TrackEditorRef = TrackEditor.ToSharedRef();
130 Объявляет — TSharedPtr<ISequencer> Sequencer = TrackEditorRef->GetSequencer();
132 Объявляет — FAssetPickerConfig AssetPickerConfig;
134 Объявляет — UMovieSceneSequence* Sequence = Sequencer.IsValid() ? Sequencer->GetFocusedMovieSceneSequence() : nullptr;
136 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateSP(TrackEditorRef, &FTemplateSequenceTrackEditor::OnTemplateSequenceAssetSelected, ObjectBindings)
137 Записывает в AssetPickerConfig.OnAssetEnterPressed значение FOnAssetEnterPressed::CreateSP(TrackEditorRef, &FTemplateSequenceTrackEditor::OnTemplateSequenceAssetEnterPressed, ObjectBindings)
138 Вызывает AssetPickerConfig.RefreshAssetViewDelegates.Add(&RefreshAssetViewDelegate)
139 Записывает в AssetPickerConfig.bAllowNullSelection значение false
140 Записывает в AssetPickerConfig.bAddFilterUI значение true
141 Записывает в AssetPickerConfig.bShowTypeInColumnView значение false
142 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
143 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
144 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UTemplateSequence::StaticClass()->GetClassPathName())
145 Записывает в AssetPickerConfig.SaveSettingsName значение TEXT("SequencerAssetPicker")
146 Вызывает AssetPickerConfig.AdditionalReferencingAssets.Add(FAssetData(Sequence))
148 Записывает в AssetPickerConfig.OnShouldFilterAsset значение FOnShouldFilterAsset::CreateLambda( [this, BaseClassNames](const FAssetData& AssetData) -> bool { FString FoundBoundActorClass; const FAssetDataTagMapSharedView::FFindTagResult FoundBoundActorClassTag = AssetData.TagsAndValues.FindTag("BoundActorClass"); if (FoundBoundActorClassTag.IsSet()) { FString TagValue = FoundBoundActorClassTag.GetValue(); if (FPackageName::IsShortPackageName(TagValue)) { // Replace the short name with the full path name if possible. FTopLevelAssetPath BoundActorClassPath = UClass::TryConvertShortTypeNameToPathName<UStruct>(TagValue, ELogVerbosity::Warning, TEXT("STemplateSequenceAssetSubMenu")); if (!BoundActorClassPath.IsNull()) { FoundBoundActorClass = BoundActorClassPath.ToString(); } } else { FoundBoundActorClass = TagValue; } } if (!FoundBoundActorClass.IsEmpty()) { // Filter this out if it's got an incompatible bound actor class.
						return !BaseClassNames.Contains(FoundBoundActorClass);
					}
					else
					{
						// Old asset, hasn't been saved since we added the bound actor class in the tags. ++NumAssetsRequiringSave; // Don't filter if we're showing old assets, do filter if we only want compatible assets. return bShowingHiddenAssets ? false : true; } })
185 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
186 Записывает в AssetPicker значение ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig)
188 Объявляет — const float WidthOverride = Sequencer.IsValid() ? Sequencer->GetSequencerSettings()->GetAssetBrowserWidth() : 500.f;
189 Объявляет — const float HeightOverride = Sequencer.IsValid() ? Sequencer->GetSequencerSettings()->GetAssetBrowserHeight() : 400.f;
191 Операция — ChildSlot [ SNew(SBox) .WidthOverride(WidthOverride) .HeightOverride(HeightOverride) [ SNew(SVerticalBox) +SVerticalBox::Slot() [ AssetPicker.ToSharedRef() ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(EVerticalAlignment::VAlign_Center) .FillWidth(1.f) [ SNew(STextBlock) .Margin(FMargin(5.f)) .TextStyle(FAppStyle::Get(), "SmallText.Subdued") .Visibility(this, &STemplateSequenceAssetSubMenu::GetBottomRowVisibility) .Text_Lambda([this]() { return !bShowingHiddenAssets ? FText::Format(LOCTEXT("OutdatedAssetsWarning", "Hiding {0} outdated assets"), FText::AsNumber(NumAssetsRequiringSave)) : LOCTEXT("OutdatedAssetsMessage", "Showing outdated assets"); }) ] +SHorizontalBox::Slot() .VAlign(EVerticalAlignment::VAlign_Center) .AutoWidth() [ SNew(SButton) .HAlign(EHorizontalAlignment::HAlign_Center) .VAlign(EVerticalAlignment::VAlign_Center) .TextStyle(FAppStyle::Get(), "SmallText") .Visibility(this, &STemplateSequenceAssetSubMenu::GetBottomRowVisibility) .Text_Lambda([this]() { return !bShowingHiddenAssets ? LOCTEXT("ShowOutdatedAssetsButton", "Show Outdated Assets") : LOCTEXT("HideOutdatedAssetsButton", "Hide Outdated Assets"); }) .ToolTipText( LOCTEXT("ShowAssetsRequiringSaveButtonTooltip", "Show or hide legacy assets (like CameraAnim) and template sequences that are potentially incompatible with the currently selected object binding (re-save those to fix the issue).") ) .OnClicked(this, &STemplateSequenceAssetSubMenu::OnShowHiddenAssets) ] ] ] ]
```

<a id="sym-517071"></a>

## STemplateSequenceAssetSubMenu::Construct::__anon47fb68ec0102

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.cpp, строка 150 · function

```
bool STemplateSequenceAssetSubMenu::Construct::__anon47fb68ec0102(const FAssetData& AssetData)
```

Лямбда AST · строки 150–182

```
149 Захват лямбды — [this, BaseClassNames]
151 Объявляет — FString FoundBoundActorClass;
152 Объявляет — const FAssetDataTagMapSharedView::FFindTagResult FoundBoundActorClassTag = AssetData.TagsAndValues.FindTag("BoundActorClass");
153 Если (FoundBoundActorClassTag.IsSet())
155   Объявляет — FString TagValue = FoundBoundActorClassTag.GetValue();
156   Если (FPackageName::IsShortPackageName(TagValue))
159     Объявляет — FTopLevelAssetPath BoundActorClassPath = UClass::TryConvertShortTypeNameToPathName<UStruct>(TagValue, ELogVerbosity::Warning, TEXT("STemplateSequenceAssetSubMenu"));
160     Если (!BoundActorClassPath.IsNull())
162       Записывает в FoundBoundActorClass значение BoundActorClassPath.ToString()
165   Иначе
167     Записывает в FoundBoundActorClass значение TagValue
170 Если (!FoundBoundActorClass.IsEmpty())
173   Возвращает !BaseClassNames.Contains(FoundBoundActorClass)
175 Иначе
178   Операция — ++NumAssetsRequiringSave
180   Возвращает bShowingHiddenAssets ? false : true
```

<a id="sym-517072"></a>

## STemplateSequenceAssetSubMenu::Construct::__anon47fb68ec0202

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.cpp, строка 215 · function

```
STemplateSequenceAssetSubMenu::Construct::__anon47fb68ec0202()
```

Лямбда AST · строки 215–219

```
214 Захват лямбды — [this]
216 Возвращает !bShowingHiddenAssets ? FText::Format(LOCTEXT("OutdatedAssetsWarning", "Hiding {0} outdated assets"), FText::AsNumber(NumAssetsRequiringSave)) : LOCTEXT("OutdatedAssetsMessage", "Showing outdated assets")
```

<a id="sym-517073"></a>

## STemplateSequenceAssetSubMenu::Construct::__anon47fb68ec0302

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.cpp, строка 230 · function

```
STemplateSequenceAssetSubMenu::Construct::__anon47fb68ec0302()
```

Лямбда AST · строки 230–232

```
230 Захват лямбды — [this]
230 Возвращает !bShowingHiddenAssets ? LOCTEXT("ShowOutdatedAssetsButton", "Show Outdated Assets") : LOCTEXT("HideOutdatedAssetsButton", "Hide Outdated Assets")
```

<a id="sym-517074"></a>

## STemplateSequenceAssetSubMenu::GetBottomRowVisibility

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.cpp, строка 243 · function

```
EVisibility STemplateSequenceAssetSubMenu::GetBottomRowVisibility() const
```

AST · строки 243–246

```
245 Возвращает (NumAssetsRequiringSave) > 0 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-517075"></a>

## STemplateSequenceAssetSubMenu::OnShowHiddenAssets

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.cpp, строка 248 · function

```
FReply STemplateSequenceAssetSubMenu::OnShowHiddenAssets()
```

AST · строки 248–256

```
250 Записывает в bShowingHiddenAssets значение !bShowingHiddenAssets
251 Вызывает GConfig->SetBool(TEXT("TemplateSequence"), TEXT("ShowOutdatedAssetsInCameraAnimationTrackEditor"), bShowingHiddenAssets, GEditorPerProjectIni)
253 Записывает в NumAssetsRequiringSave значение 0
254 Вызывает RefreshAssetViewDelegate.ExecuteIfBound(true)
255 Возвращает FReply::Handled()
```

<a id="sym-517076"></a>

## FTemplateSequenceTrackEditor::AddTemplateSequenceAssetSubMenu

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.cpp, строка 269 · function

```
void FTemplateSequenceTrackEditor::AddTemplateSequenceAssetSubMenu(FMenuBuilder & MenuBuilder,TArray<FGuid> ObjectBindings,const UClass * RootBindingClass)
```

AST · строки 269–276

```
271 Если (ObjectBindings.Num() > 0 && RootBindingClass != nullptr)
273   Объявляет — TSharedPtr<STemplateSequenceAssetSubMenu> MenuEntry = SNew(STemplateSequenceAssetSubMenu, SharedThis(this), ObjectBindings, RootBindingClass);
274   Вызывает MenuBuilder.AddWidget(MenuEntry.ToSharedRef(), FText::GetEmpty(), true)
```

<a id="sym-517077"></a>

## FTemplateSequenceTrackEditor::BuildTemplateSequenceAssetSubMenu

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.cpp, строка 278 · function

```
TSharedRef<SWidget> FTemplateSequenceTrackEditor::BuildTemplateSequenceAssetSubMenu(FGuid ObjectBinding,const UClass * RootBindingClass)
```

AST · строки 278–285

```
280 Вызывает check(RootBindingClass != nullptr)
282 Объявляет — TArray<FGuid> ObjectBindings;
283 Вызывает ObjectBindings.Add(ObjectBinding)
284 Возвращает SNew(STemplateSequenceAssetSubMenu, SharedThis(this), ObjectBindings, RootBindingClass)
```

<a id="sym-517078"></a>

## FTemplateSequenceTrackEditor::OnTemplateSequenceAssetSelected

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.cpp, строка 287 · function

```
void FTemplateSequenceTrackEditor::OnTemplateSequenceAssetSelected(const FAssetData & AssetData,TArray<FGuid> ObjectBindings)
```

AST · строки 287–303

```
289 Вызывает FSlateApplication::Get().DismissAllMenus()
291 Объявляет — UMovieScene* FocusedMovieScene = GetFocusedMovieScene();
292 Если (FocusedMovieScene == nullptr || FocusedMovieScene->IsReadOnly())
294   Завершает вызов без значения
297 Если (UTemplateSequence* SelectedSequence = Cast<UTemplateSequence>(AssetData.GetAsset()))
299   Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddTemplateSequence_Transaction", "Add Template Animation"));
301   Вызывает AnimatablePropertyChanged(FOnKeyProperty::CreateRaw(this, &FTemplateSequenceTrackEditor::AddKeyInternal, ObjectBindings, SelectedSequence))
```

<a id="sym-517079"></a>

## FTemplateSequenceTrackEditor::OnTemplateSequenceAssetEnterPressed

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.cpp, строка 305 · function

```
void FTemplateSequenceTrackEditor::OnTemplateSequenceAssetEnterPressed(const TArray<FAssetData> & AssetData,TArray<FGuid> ObjectBindings)
```

AST · строки 305–311

```
307 Если (AssetData.Num() > 0)
309   Вызывает OnTemplateSequenceAssetSelected(AssetData[0].GetAsset(), ObjectBindings)
```

<a id="sym-517080"></a>

## FTemplateSequenceTrackEditor::AddKeyInternal

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.cpp, строка 313 · function

```
FKeyPropertyResult FTemplateSequenceTrackEditor::AddKeyInternal(FFrameNumber KeyTime,FGuid ObjectBinding,UTemplateSequence * TemplateSequence)
```

AST · строки 313–318

```
315 Объявляет — TArray<FGuid> ObjectBindings;
316 Вызывает ObjectBindings.Add(ObjectBinding)
317 Возвращает AddKeyInternal(KeyTime, ObjectBindings, TemplateSequence)
```

<a id="sym-517081"></a>

## FTemplateSequenceTrackEditor::AddKeyInternal

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.cpp, строка 320 · function

```
FKeyPropertyResult FTemplateSequenceTrackEditor::AddKeyInternal(FFrameNumber KeyTime,TArray<FGuid> ObjectBindings,UTemplateSequence * TemplateSequence)
```

AST · строки 320–385

```
322 Объявляет — FKeyPropertyResult KeyPropertyResult;
324 Если (TemplateSequence->GetMovieScene()->GetPlaybackRange().IsEmpty())
326   Объявляет — FNotificationInfo Info(FText::Format(LOCTEXT("InvalidSequenceDuration", "Invalid template sequence {0}. The template sequence has no duration."), TemplateSequence->GetDisplayName()));
327   Записывает в Info.bUseLargeFont значение false
328   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
329   Возвращает KeyPropertyResult
332 Если (!CanAddSubSequence(*TemplateSequence))
334   Объявляет — FNotificationInfo Info(FText::Format(LOCTEXT("InvalidSequenceCycle", "Invalid template sequence {0}. There could be a circular dependency."), TemplateSequence->GetDisplayName()));
335   Записывает в Info.bUseLargeFont значение false
336   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
337   Возвращает KeyPropertyResult
340 Объявляет — TArray<UMovieSceneSection*> NewSections;
341 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
342 Если (SequencerPtr.IsValid())
344   Объявляет — const FFrameRate OuterTickResolution = SequencerPtr->GetFocusedTickResolution();
345   Объявляет — const FFrameRate SubTickResolution = TemplateSequence->GetMovieScene()->GetTickResolution();
346   Если (SubTickResolution != OuterTickResolution)
348     Объявляет — FNotificationInfo Info(FText::Format(LOCTEXT("TickResolutionMismatch", "The parent sequence has a different tick resolution {0} than the newly added sequence {1}"), OuterTickResolution.ToPrettyText(), SubTickResolution.ToPrettyText()));
349     Записывает в Info.bUseLargeFont значение false
350     Вызывает FSlateNotificationManager::Get().AddNotification(Info)
353   Перебор — for (const FGuid& ObjectBindingGuid : ObjectBindings)
355     Если (ObjectBindingGuid.IsValid())
357       Объявляет — FFindOrCreateTrackResult TrackResult = FindOrCreateTrackForObject(ObjectBindingGuid, UTemplateSequenceTrack::StaticClass());
358       Объявляет — UMovieSceneTrack* Track = TrackResult.Track;
359       Обновляет KeyPropertyResult.bTrackCreated операцией |= с TrackResult.bWasCreated
361       Если (ensure(Track) && Track->CanModify())
363         Вызывает Track->Modify()
365         Объявляет — UMovieSceneSection* NewSection = Cast<UTemplateSequenceTrack>(Track)->AddNewTemplateSequenceSection(KeyTime, TemplateSequence);
366         Записывает в KeyPropertyResult.bTrackModified значение true
367         Вызывает KeyPropertyResult.SectionsCreated.Add(NewSection)
368         Вызывает NewSections.Add(NewSection)
374 Если (NewSections.Num() > 0)
376   Вызывает GetSequencer()->EmptySelection()
377   Перебор — for (UMovieSceneSection* NewSection : NewSections)
379     Вызывает GetSequencer()->SelectSection(NewSection)
381   Вызывает GetSequencer()->ThrobSectionSelection()
384 Возвращает KeyPropertyResult
```

<a id="sym-517082"></a>

## FTemplateSequenceTrackEditor::CanAddSubSequence

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.cpp, строка 387 · function

```
bool FTemplateSequenceTrackEditor::CanAddSubSequence(const UMovieSceneSequence & Sequence) const
```

AST · строки 387–391

```
389 Объявляет — UMovieSceneSequence* FocusedSequence = GetSequencer()->GetFocusedMovieSceneSequence();
390 Возвращает FSubTrackEditorUtil::CanAddSubSequence(FocusedSequence, Sequence)
```

<a id="sym-517083"></a>

## FTemplateSequenceTrackEditor::AcquireObjectClassFromObjectGuid

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.cpp, строка 393 · function

```
const UClass * FTemplateSequenceTrackEditor::AcquireObjectClassFromObjectGuid(const FGuid & Guid)
```

AST · строки 393–427

```
395 Если (!Guid.IsValid())
397   Возвращает nullptr
400 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
401 Если (!SequencerPtr.IsValid() || SequencerPtr->GetFocusedMovieSceneSequence() == nullptr || SequencerPtr->GetFocusedMovieSceneSequence()->GetMovieScene() == nullptr)
404   Возвращает nullptr
407 Объявляет — UMovieScene* FocusedMovieScene = SequencerPtr->GetFocusedMovieSceneSequence()->GetMovieScene();
408 Объявляет — const FMovieSceneBinding* ObjectBinding = FocusedMovieScene->FindBinding(Guid);
409 Если (ObjectBinding == nullptr)
411   Возвращает nullptr
414 Объявляет — const UClass* ObjectClass = nullptr;
415 Если (FMovieScenePossessable* Possessable = FocusedMovieScene->FindPossessable(Guid))
417   Записывает в ObjectClass значение Possessable->GetPossessedObjectClass()
419 Иначе
419   Если (FMovieSceneSpawnable* Spawnable = FocusedMovieScene->FindSpawnable(Guid))
421     Если (Spawnable->GetObjectTemplate() != nullptr)
423       Записывает в ObjectClass значение Spawnable->GetObjectTemplate()->GetClass()
426 Возвращает ObjectClass
```

<a id="sym-517084"></a>

## FTemplateSequenceTrackEditor::AcquireCameraComponentFromObjectGuid

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.cpp, строка 429 · function

```
UCameraComponent * FTemplateSequenceTrackEditor::AcquireCameraComponentFromObjectGuid(const FGuid & Guid)
```

AST · строки 429–454

```
431 Объявляет — USkeleton* Skeleton = nullptr;
432 Перебор — for (TWeakObjectPtr<> WeakObject : GetSequencer()->FindObjectsInCurrentSequence(Guid))
434   Объявляет — UObject* const Obj = WeakObject.Get();
436   Если (AActor* const Actor = Cast<AActor>(Obj))
438     Объявляет — UCameraComponent* const CameraComp = MovieSceneHelpers::CameraComponentFromActor(Actor);
439     Если (CameraComp)
441       Возвращает CameraComp
444   Иначе
444     Если (UCameraComponent* const CameraComp = Cast<UCameraComponent>(Obj))
446       Если (CameraComp->IsActive())
448         Возвращает CameraComp
453 Возвращает nullptr
```

<a id="sym-517085"></a>

## FTemplateSequenceTrackEditor::IsResizable

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.cpp, строка 456 · function

```
bool FTemplateSequenceTrackEditor::IsResizable(UMovieSceneTrack * InTrack) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 456–459

```
458 Возвращает true
```

<a id="sym-517086"></a>

## FTemplateSequenceTrackEditor::Resize

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.cpp, строка 461 · function

```
void FTemplateSequenceTrackEditor::Resize(float NewSize,UMovieSceneTrack * InTrack)
```

AST · строки 461–476

```
463 Объявляет — UMovieSceneSubTrack* SubTrack = Cast<UMovieSceneSubTrack>(InTrack);
464 Если (SubTrack)
466   Вызывает SubTrack->Modify()
468   Объявляет — int32 MaxNumRows = 1;
469   Перебор — for (UMovieSceneSection* Section : SubTrack->GetAllSections())
471     Записывает в MaxNumRows значение FMath::Max(MaxNumRows, Section->GetRowIndex() + 1)
474   Вызывает SubTrack->SetRowHeight(FMath::RoundToInt(NewSize) / MaxNumRows)
```

<a id="sym-517087"></a>

## FTemplateSequenceSection::FTemplateSequenceSection

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.cpp, строка 478 · function

```
FTemplateSequenceSection::FTemplateSequenceSection(TSharedPtr<ISequencer> InSequencer,UTemplateSequenceSection & InSection)
```

AST · строки 478–481

```
479 Инициализирует — : TSubSectionMixin(InSequencer, InSection)
480 Пустое тело функции.
```

<a id="sym-517088"></a>

## FTemplateSequenceSection::RequestDeleteKeyArea

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.cpp, строка 483 · function

```
bool FTemplateSequenceSection::RequestDeleteKeyArea(const TArray<FName> & KeyAreaNamePath)
```

AST · строки 483–509

```
485 Объявляет — bool bAnyDeleted = false;
486 Объявляет — FScopedTransaction DeletePropertyMultiplierTransaction(LOCTEXT("DeletePropertyMultiplier_Transaction", "Delete Property Multiplier"));
488 Объявляет — TArray<FScalablePropertyInfo> AllAnimatedProperties = GetAnimatedProperties();
490 Перебор — for (const FScalablePropertyInfo& AnimatedProperty : AllAnimatedProperties)
492   Объявляет — const FMovieScenePropertyBinding& SubPropertyBinding = AnimatedProperty.Get<1>();
493   Объявляет — FText ScaleTypeSuffix = GetAnimatedPropertyScaleTypeSuffix(AnimatedProperty);
495   Объявляет — FString KeyAreaName = SubPropertyBinding.PropertyPath.ToString() + ScaleTypeSuffix.ToString();
496   Если (KeyAreaNamePath.Contains(FName(*KeyAreaName)))
498     Объявляет — const int32 AlreadyAddedPropertyIndex = GetPropertyScaleFor(AnimatedProperty);
499     Если (AlreadyAddedPropertyIndex != INDEX_NONE)
501       Объявляет — UTemplateSequenceSection& TemplateSequenceSection = GetSectionObjectAs<UTemplateSequenceSection>();
502       Вызывает TemplateSequenceSection.Modify()
503       Вызывает TemplateSequenceSection.RemovePropertyScale(AlreadyAddedPropertyIndex)
504       Записывает в bAnyDeleted значение true
508 Возвращает bAnyDeleted
```

<a id="sym-517089"></a>

## FTemplateSequenceSection::BuildSectionContextMenu

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.cpp, строка 511 · function

```
void FTemplateSequenceSection::BuildSectionContextMenu(FMenuBuilder & MenuBuilder,const FGuid & ObjectBinding)
```

AST · строки 511–524

```
513 Вызывает TSubSectionMixin::BuildSectionContextMenu(MenuBuilder, ObjectBinding)
515 Вызывает MenuBuilder.AddMenuSeparator()
517 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("AddPropertyScalingMenu", "Property Multipliers"), LOCTEXT("AddPropertyScalingMenuTooltip", "Adds a multiplier channel that affects an animated property of the child sequence"), FNewMenuDelegate::CreateRaw(this, &FTemplateSequenceSection::BuildPropertyScalingSubMenu, ObjectBinding), false /*bInOpenSubMenuOnClick*/, FSlateIcon()//"LevelSequenceEditorStyle", "LevelSequenceEditor.PossessNewActor") )
```

<a id="sym-517090"></a>

## FTemplateSequenceSection::BuildPropertyScalingSubMenu

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.cpp, строка 526 · function

```
void FTemplateSequenceSection::BuildPropertyScalingSubMenu(FMenuBuilder & MenuBuilder,FGuid ObjectBinding)
```

AST · строки 526–601

```
530 Объявляет — TArray<FScalablePropertyInfo> AllAnimatedProperties = GetAnimatedProperties();
532 Если (AllAnimatedProperties.Num() > 0)
534   Перебор — for (const FScalablePropertyInfo& AnimatedProperty : AllAnimatedProperties)
536     Объявляет — const FMovieScenePropertyBinding& SubPropertyBinding = AnimatedProperty.Get<1>();
537     Объявляет — FText ScaleTypeSuffix = GetAnimatedPropertyScaleTypeSuffix(AnimatedProperty);
541     Объявляет — FTemplateSequenceSection* NonConstThis = this;
543     Объявляет — FUIAction MenuEntryAction = FUIAction( FExecuteAction::CreateLambda( [NonConstThis, AnimatedProperty]() { FScopedTransaction TogglePropertyMultiplierTransaction(LOCTEXT("TogglePropertyMultiplier_Transaction", "Toggle Property Multiplier")); TSharedPtr<ISequencer> Sequencer = NonConstThis->GetSequencer(); UTemplateSequenceSection& TemplateSequenceSection = NonConstThis->GetSectionObjectAs<UTemplateSequenceSection>(); TemplateSequenceSection.Modify(); const int32 AlreadyAddedPropertyIndex = NonConstThis->GetPropertyScaleFor(AnimatedProperty); if (AlreadyAddedPropertyIndex == INDEX_NONE) { FTemplateSectionPropertyScale NewPropertyScale; NewPropertyScale.ObjectBinding = AnimatedProperty.Get<0>(); NewPropertyScale.PropertyBinding = AnimatedProperty.Get<1>(); NewPropertyScale.PropertyScaleType = AnimatedProperty.Get<2>(); NewPropertyScale.FloatChannel.SetDefault(1.f); TemplateSequenceSection.AddPropertyScale(NewPropertyScale); } else { TemplateSequenceSection.RemovePropertyScale(AlreadyAddedPropertyIndex); } Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged); }), FCanExecuteAction::CreateLambda([]() { return true; }), FGetActionCheckState::CreateLambda( [this, AnimatedProperty]() -> ECheckBoxState { const int32 AlreadyAddedPropertyIndex = GetPropertyScaleFor(AnimatedProperty); return AlreadyAddedPropertyIndex != INDEX_NONE ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) );
581     Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("AddPropertyScaling", "{0}{1}"), FText::FromName(SubPropertyBinding.PropertyPath), ScaleTypeSuffix), FText::Format(LOCTEXT("AddPropertyScalingTooltip", "Toggle the multiplier channel for property: {0}"), FText::FromName(SubPropertyBinding.PropertyPath)), FSlateIcon(), MenuEntryAction, NAME_None, EUserInterfaceActionType::ToggleButton)
591 Иначе
593   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("NoAvailablePropertyScaling", "None"), LOCTEXT("NoAvailablePropertyScalingTooltip", "No animated properties are available for scaling"), FSlateIcon(), FUIAction(), NAME_None, EUserInterfaceActionType::None)
```

<a id="sym-517091"></a>

## FTemplateSequenceSection::BuildPropertyScalingSubMenu::__anon47fb68ec0402

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.cpp, строка 546 · function

```
FTemplateSequenceSection::BuildPropertyScalingSubMenu::__anon47fb68ec0402()
```

Лямбда AST · строки 546–571

```
545 Захват лямбды — [NonConstThis, AnimatedProperty]
547 Объявляет — FScopedTransaction TogglePropertyMultiplierTransaction(LOCTEXT("TogglePropertyMultiplier_Transaction", "Toggle Property Multiplier"));
549 Объявляет — TSharedPtr<ISequencer> Sequencer = NonConstThis->GetSequencer();
550 Объявляет — UTemplateSequenceSection& TemplateSequenceSection = NonConstThis->GetSectionObjectAs<UTemplateSequenceSection>();
552 Вызывает TemplateSequenceSection.Modify()
554 Объявляет — const int32 AlreadyAddedPropertyIndex = NonConstThis->GetPropertyScaleFor(AnimatedProperty);
555 Если (AlreadyAddedPropertyIndex == INDEX_NONE)
557   Объявляет — FTemplateSectionPropertyScale NewPropertyScale;
558   Записывает в NewPropertyScale.ObjectBinding значение AnimatedProperty.Get<0>()
559   Записывает в NewPropertyScale.PropertyBinding значение AnimatedProperty.Get<1>()
560   Записывает в NewPropertyScale.PropertyScaleType значение AnimatedProperty.Get<2>()
561   Вызывает NewPropertyScale.FloatChannel.SetDefault(1.f)
563   Вызывает TemplateSequenceSection.AddPropertyScale(NewPropertyScale)
565 Иначе
567   Вызывает TemplateSequenceSection.RemovePropertyScale(AlreadyAddedPropertyIndex)
570 Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
```

<a id="sym-517092"></a>

## FTemplateSequenceSection::BuildPropertyScalingSubMenu::__anon47fb68ec0502

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.cpp, строка 572 · function

```
FTemplateSequenceSection::BuildPropertyScalingSubMenu::__anon47fb68ec0502()
```

Лямбда AST · строки 572–572

```
572 Захват лямбды — []
572 Возвращает true
```

<a id="sym-517093"></a>

## FTemplateSequenceSection::BuildPropertyScalingSubMenu::__anon47fb68ec0602

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.cpp, строка 575 · function

```
ECheckBoxState FTemplateSequenceSection::BuildPropertyScalingSubMenu::__anon47fb68ec0602()
```

Лямбда AST · строки 575–578

```
574 Захват лямбды — [this, AnimatedProperty]
576 Объявляет — const int32 AlreadyAddedPropertyIndex = GetPropertyScaleFor(AnimatedProperty);
577 Возвращает AlreadyAddedPropertyIndex != INDEX_NONE ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-517094"></a>

## FTemplateSequenceSection::GetAnimatedProperties

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.cpp, строка 603 · function

```
TArray<FTemplateSequenceSection::FScalablePropertyInfo> FTemplateSequenceSection::GetAnimatedProperties() const
```

AST · строки 603–648

```
605 Объявляет — TArray<FScalablePropertyInfo> AllAnimatedProperties;
607 Объявляет — const UTemplateSequenceSection& TemplateSequenceSection = GetSectionObjectAs<UTemplateSequenceSection>();
608 Объявляет — UMovieSceneSequence* SubSequence = TemplateSequenceSection.GetSequence();
609 Если (!SubSequence)
611   Возвращает AllAnimatedProperties
614 Объявляет — const UMovieScene* SubMovieScene = SubSequence->GetMovieScene();
615 Если (!SubMovieScene)
617   Возвращает AllAnimatedProperties
620 Перебор — for (const FMovieSceneBinding& Binding : SubMovieScene->GetBindings())
622   Перебор — for (const UMovieSceneTrack* BindingTrack : Binding.GetTracks())
624     Если (const UMovieScenePropertyTrack* PropertyTrack = Cast<UMovieScenePropertyTrack>(BindingTrack))
626       Объявляет — const UClass* PropertyTrackClass = PropertyTrack->GetClass();
627       Объявляет — TArray<ETemplateSectionPropertyScaleType, TInlineAllocator<2>> SupportedScaleTypes;
628       Если (PropertyTrackClass->IsChildOf<UMovieSceneFloatTrack>())
630         Вызывает SupportedScaleTypes.Add(ETemplateSectionPropertyScaleType::FloatProperty)
632       Иначе
632         Если (PropertyTrackClass->IsChildOf<UMovieScene3DTransformTrack>())
634           Вызывает SupportedScaleTypes.Add(ETemplateSectionPropertyScaleType::TransformPropertyLocationOnly)
635           Вызывает SupportedScaleTypes.Add(ETemplateSectionPropertyScaleType::TransformPropertyRotationOnly)
638       Перебор — for (ETemplateSectionPropertyScaleType ScaleType : SupportedScaleTypes)
640         Вызывает AllAnimatedProperties.Add(FScalablePropertyInfo( Binding.GetObjectGuid(), PropertyTrack->GetPropertyBinding(), ScaleType))
647 Возвращает AllAnimatedProperties
```

<a id="sym-517095"></a>

## FTemplateSequenceSection::GetPropertyScaleFor

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.cpp, строка 650 · function

```
int32 FTemplateSequenceSection::GetPropertyScaleFor(const FScalablePropertyInfo & AnimatedProperty) const
```

AST с фрагментами · строки 650–670

```
652 Объявляет — const FGuid& SubObjectBinding = AnimatedProperty.Get<0>();
653 Объявляет — const FMovieScenePropertyBinding& SubPropertyBinding = AnimatedProperty.Get<1>();
654 Объявляет — const ETemplateSectionPropertyScaleType ScaleType = AnimatedProperty.Get<2>();
656 Объявляет — const UTemplateSequenceSection& TemplateSequenceSection = GetSectionObjectAs<UTemplateSequenceSection>();
658 Цикл — for (int32 Index = 0; Index < TemplateSequenceSection.PropertyScales.Num(); ++Index)
660   Объявляет — const FTemplateSectionPropertyScale& PropertyScale(TemplateSequenceSection.PropertyScales[Index]);
661   Если (PropertyScale.ObjectBinding == SubObjectBinding && PropertyScale.PropertyBinding == SubPropertyBinding && PropertyScale.PropertyScaleType == ScaleType)
665     Возвращает Index
669 Возвращает INDEX_NONE
```

<a id="sym-517096"></a>

## FTemplateSequenceSection::GetAnimatedPropertyScaleTypeSuffix

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.cpp, строка 672 · function

```
FText FTemplateSequenceSection::GetAnimatedPropertyScaleTypeSuffix(const FScalablePropertyInfo & AnimatedProperty) const
```

AST · строки 672–691

```
674 Объявляет — const ETemplateSectionPropertyScaleType ScaleType = AnimatedProperty.Get<2>();
676 Объявляет — FText ScaleTypeSuffix;
677 Выбор ветви — switch (ScaleType)
679   Ветка ETemplateSectionPropertyScaleType::TransformPropertyLocationOnly
680     Записывает в ScaleTypeSuffix значение LOCTEXT("TransformPropertyLocationOnlyScaleSuffix", "[Location]")
681     Выходит из ближайшего цикла или switch — break;
682   Ветка ETemplateSectionPropertyScaleType::TransformPropertyRotationOnly
683     Записывает в ScaleTypeSuffix значение LOCTEXT("TransformPropertyRotationOnlyScaleSuffix", "[Rotation]")
684     Выходит из ближайшего цикла или switch — break;
685   Ветка default
687     Выходит из ближайшего цикла или switch — break;
690 Возвращает ScaleTypeSuffix
```

<a id="sym-517097"></a>

## FTemplateSequenceTrackEditor::FTemplateSequenceTrackEditor

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.h, строка 21 · prototype

```
FTemplateSequenceTrackEditor::FTemplateSequenceTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0518.md#sym-517060)

<a id="sym-517098"></a>

## FTemplateSequenceTrackEditor::CreateTrackEditor

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.h, строка 23 · prototype

```
TSharedRef<ISequencerTrackEditor> FTemplateSequenceTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

[Разбор связанной реализации](symbols-0518.md#sym-517061)

<a id="sym-517099"></a>

## FTemplateSequenceTrackEditor::GetDisplayName

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.h, строка 27 · prototype

```
FText FTemplateSequenceTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0518.md#sym-517062)

Комментарий исходника

```
ISequencerTrackEditor interface
```

<a id="sym-517100"></a>

## FTemplateSequenceTrackEditor::SupportsType

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.h, строка 28 · prototype

```
bool FTemplateSequenceTrackEditor::SupportsType(TSubclassOf<class UMovieSceneTrack> TrackClass) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517063)

<a id="sym-517101"></a>

## FTemplateSequenceTrackEditor::SupportsSequence

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.h, строка 29 · prototype

```
bool FTemplateSequenceTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517064)

<a id="sym-517102"></a>

## FTemplateSequenceTrackEditor::BuildObjectBindingTrackMenu

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.h, строка 30 · prototype

```
void FTemplateSequenceTrackEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

[Разбор связанной реализации](symbols-0518.md#sym-517065)

<a id="sym-517103"></a>

## FTemplateSequenceTrackEditor::BuildOutlinerEditWidget

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.h, строка 31 · prototype

```
TSharedPtr<SWidget> FTemplateSequenceTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

[Разбор связанной реализации](symbols-0518.md#sym-517066)

<a id="sym-517104"></a>

## FTemplateSequenceTrackEditor::MakeSectionInterface

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.h, строка 32 · prototype

```
TSharedRef<ISequencerSection> FTemplateSequenceTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-0518.md#sym-517067)

<a id="sym-517105"></a>

## FTemplateSequenceTrackEditor::IsResizable

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.h, строка 33 · prototype

```
bool FTemplateSequenceTrackEditor::IsResizable(UMovieSceneTrack * InTrack) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517085)

<a id="sym-517106"></a>

## FTemplateSequenceTrackEditor::Resize

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.h, строка 34 · prototype

```
void FTemplateSequenceTrackEditor::Resize(float NewSize,UMovieSceneTrack * InTrack)
```

[Разбор связанной реализации](symbols-0518.md#sym-517086)

<a id="sym-517107"></a>

## FTemplateSequenceTrackEditor::AddTemplateSequenceAssetSubMenu

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.h, строка 37 · prototype

```
void FTemplateSequenceTrackEditor::AddTemplateSequenceAssetSubMenu(FMenuBuilder & MenuBuilder,TArray<FGuid> ObjectBindings,const UClass * RootBindingClass)
```

[Разбор связанной реализации](symbols-0518.md#sym-517076)

<a id="sym-517108"></a>

## FTemplateSequenceTrackEditor::BuildTemplateSequenceAssetSubMenu

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.h, строка 38 · prototype

```
TSharedRef<SWidget> FTemplateSequenceTrackEditor::BuildTemplateSequenceAssetSubMenu(FGuid ObjectBinding,const UClass * RootBindingClass)
```

[Разбор связанной реализации](symbols-0518.md#sym-517077)

<a id="sym-517109"></a>

## FTemplateSequenceTrackEditor::OnTemplateSequenceAssetSelected

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.h, строка 40 · prototype

```
void FTemplateSequenceTrackEditor::OnTemplateSequenceAssetSelected(const FAssetData & AssetData,TArray<FGuid> ObjectBindings)
```

[Разбор связанной реализации](symbols-0518.md#sym-517078)

<a id="sym-517110"></a>

## FTemplateSequenceTrackEditor::OnTemplateSequenceAssetEnterPressed

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.h, строка 41 · prototype

```
void FTemplateSequenceTrackEditor::OnTemplateSequenceAssetEnterPressed(const TArray<FAssetData> & AssetData,TArray<FGuid> ObjectBindings)
```

[Разбор связанной реализации](symbols-0518.md#sym-517079)

<a id="sym-517111"></a>

## FTemplateSequenceTrackEditor::AddKeyInternal

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.h, строка 43 · prototype

```
FKeyPropertyResult FTemplateSequenceTrackEditor::AddKeyInternal(FFrameNumber KeyTime,FGuid ObjectBinding,UTemplateSequence * TemplateSequence)
```

[Разбор связанной реализации](symbols-0518.md#sym-517080)

<a id="sym-517112"></a>

## FTemplateSequenceTrackEditor::AddKeyInternal

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.h, строка 44 · prototype

```
FKeyPropertyResult FTemplateSequenceTrackEditor::AddKeyInternal(FFrameNumber KeyTime,TArray<FGuid> ObjectBindings,UTemplateSequence * TemplateSequence)
```

[Разбор связанной реализации](symbols-0518.md#sym-517081)

<a id="sym-517113"></a>

## FTemplateSequenceTrackEditor::CanAddSubSequence

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.h, строка 46 · prototype

```
bool FTemplateSequenceTrackEditor::CanAddSubSequence(const UMovieSceneSequence & Sequence) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517082)

<a id="sym-517114"></a>

## FTemplateSequenceTrackEditor::AcquireObjectClassFromObjectGuid

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.h, строка 47 · prototype

```
const UClass * FTemplateSequenceTrackEditor::AcquireObjectClassFromObjectGuid(const FGuid & Guid)
```

[Разбор связанной реализации](symbols-0518.md#sym-517083)

<a id="sym-517115"></a>

## FTemplateSequenceTrackEditor::AcquireCameraComponentFromObjectGuid

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.h, строка 48 · prototype

```
UCameraComponent * FTemplateSequenceTrackEditor::AcquireCameraComponentFromObjectGuid(const FGuid & Guid)
```

[Разбор связанной реализации](symbols-0518.md#sym-517084)

<a id="sym-517116"></a>

## FTemplateSequenceSection::FTemplateSequenceSection

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.h, строка 58 · prototype

```
FTemplateSequenceSection::FTemplateSequenceSection(TSharedPtr<ISequencer> InSequencer,UTemplateSequenceSection & InSection)
```

[Разбор связанной реализации](symbols-0518.md#sym-517087)

<a id="sym-517117"></a>

## FTemplateSequenceSection::~FTemplateSequenceSection

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.h, строка 59 · prototype

```
FTemplateSequenceSection::~FTemplateSequenceSection()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-517118"></a>

## FTemplateSequenceSection::RequestDeleteKeyArea

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.h, строка 61 · prototype

```
bool FTemplateSequenceSection::RequestDeleteKeyArea(const TArray<FName> & KeyAreaNamePath)
```

[Разбор связанной реализации](symbols-0518.md#sym-517088)

<a id="sym-517119"></a>

## FTemplateSequenceSection::BuildSectionContextMenu

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.h, строка 62 · prototype

```
void FTemplateSequenceSection::BuildSectionContextMenu(FMenuBuilder & MenuBuilder,const FGuid & ObjectBinding)
```

[Разбор связанной реализации](symbols-0518.md#sym-517089)

<a id="sym-517120"></a>

## FTemplateSequenceSection::BuildPropertyScalingSubMenu

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.h, строка 66 · prototype

```
void FTemplateSequenceSection::BuildPropertyScalingSubMenu(FMenuBuilder & MenuBuilder,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-0518.md#sym-517090)

<a id="sym-517121"></a>

## FTemplateSequenceSection::GetAnimatedProperties

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.h, строка 69 · prototype

```
TArray<FScalablePropertyInfo> FTemplateSequenceSection::GetAnimatedProperties() const
```

Реализация для этой записи пока не установлена.

<a id="sym-517122"></a>

## FTemplateSequenceSection::GetPropertyScaleFor

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.h, строка 70 · prototype

```
int32 FTemplateSequenceSection::GetPropertyScaleFor(const FScalablePropertyInfo & AnimatedProperty) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517095)

<a id="sym-517123"></a>

## FTemplateSequenceSection::GetAnimatedPropertyScaleTypeSuffix

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/TrackEditors/TemplateSequenceTrackEditor.h, строка 71 · prototype

```
FText FTemplateSequenceSection::GetAnimatedPropertyScaleTypeSuffix(const FScalablePropertyInfo & AnimatedProperty) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517096)

<a id="sym-517124"></a>

## FCustomizableObjectCustomVersion::FCustomizableObjectCustomVersion

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectCustomVersion.h, строка 296 · function

```
FCustomizableObjectCustomVersion::FCustomizableObjectCustomVersion()
```

AST · строки 296–296

```
296 Пустое тело функции.
```

<a id="sym-517125"></a>

## FCustomizableObjectIdPair::GENERATED_USTRUCT_BODY

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectIdentifier.h, строка 13 · prototype

```
FCustomizableObjectIdPair::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-517126"></a>

## FCustomizableObjectIdPair::FCustomizableObjectIdPair

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectIdentifier.h, строка 21 · function

```
FCustomizableObjectIdPair::FCustomizableObjectIdPair()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-517127"></a>

## FCustomizableObjectIdPair::FCustomizableObjectIdPair

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectIdentifier.h, строка 22 · prototype

```
UE_API FCustomizableObjectIdPair::FCustomizableObjectIdPair(FString ObjectGroupName,FString ObjectName)
```

[Разбор связанной реализации](symbols-0518.md#sym-517708)

<a id="sym-517128"></a>

## FCustomizableObjectIdPair::operator ==

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectIdentifier.h, строка 24 · function

```
bool FCustomizableObjectIdPair::operator ==(const FCustomizableObjectIdPair & Other) const
```

AST · строки 24–27

```
26 Возвращает CustomizableObjectGroupName == Other.CustomizableObjectGroupName && CustomizableObjectName == Other.CustomizableObjectName
```

<a id="sym-517129"></a>

## operator <<

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectIdentifier.h, строка 29 · function

```
FArchive & operator <<(FArchive & Ar,FCustomizableObjectIdPair & IdPair)
```

Границы Ctags · строки 29–35

```
31 Операция — Ar << IdPair.CustomizableObjectGroupName
32 Операция — Ar << IdPair.CustomizableObjectName
34 Возвращает Ar
```

<a id="sym-517130"></a>

## ConvertImage

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstancePrivate.h, строка 51 · prototype

```
void ConvertImage(UTexture2D * Texture,UE::Mutable::Private::TManagedPtr<const UE::Mutable::Private::FImage> MutableImage,const FMutableModelImageProperties & Props,int32 OnlyLOD=-1,int32 ExtractChannel=-1)
```

Комментарий исходника

```
\param OnlyLOD: If not 0, extract and convert only one single LOD from the source image.
\param ExtractChannel: If different than -1, extract a single-channel image with the specified source channel data.
```

<a id="sym-517131"></a>

## ENUM_CLASS_FLAGS

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstancePrivate.h, строка 66 · prototype

```
ENUM_CLASS_FLAGS(ECOInstanceFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-517132"></a>

## FCustomizableInstanceComponentData::GENERATED_USTRUCT_BODY

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstancePrivate.h, строка 72 · prototype

```
FCustomizableInstanceComponentData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-517133"></a>

## FMaterialReuseCacheKey::operator ==

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstancePrivate.h, строка 124 · prototype

```
bool FMaterialReuseCacheKey::operator ==(const FMaterialReuseCacheKey &) const
```

Явное объявление · строки 124–124

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-517134"></a>

## GetTypeHash

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstancePrivate.h, строка 128 · prototype

```
uint32 GetTypeHash(const FMaterialReuseCacheKey & Key)
```

[Разбор связанной реализации](symbols-0518.md#sym-517717)

<a id="sym-517135"></a>

## FTextureReuseCacheKey::operator ==

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstancePrivate.h, строка 135 · prototype

```
bool FTextureReuseCacheKey::operator ==(const FTextureReuseCacheKey &) const
```

Явное объявление · строки 135–135

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-517136"></a>

## GetTypeHash

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstancePrivate.h, строка 139 · prototype

```
uint32 GetTypeHash(const FTextureReuseCacheKey & Key)
```

[Разбор связанной реализации](symbols-0518.md#sym-517718)

<a id="sym-517137"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstancePrivate.h, строка 143 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FObjectInstanceTransactedDelegate,const FTransactionObjectEvent &)
```

Явное объявление · строки 143–143

```
Объявляет многоадресный делегат. Аргументы объявления — (FObjectInstanceTransactedDelegate,const FTransactionObjectEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-517138"></a>

## UCustomizableInstancePrivate::PostDuplicate

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstancePrivate.h, строка 190 · prototype

```
UE_API void UCustomizableInstancePrivate::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0518.md#sym-517719)

<a id="sym-517139"></a>

## UCustomizableInstancePrivate::BindObjectDelegates

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstancePrivate.h, строка 192 · prototype

```
UE_API void UCustomizableInstancePrivate::BindObjectDelegates(UCustomizableObject * CurrentCustomizableObject,UCustomizableObject * NewCustomizableObject)
```

[Разбор связанной реализации](symbols-0518.md#sym-517722)

<a id="sym-517140"></a>

## UCustomizableInstancePrivate::OnPostCompile

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstancePrivate.h, строка 194 · prototype

```
UE_API void UCustomizableInstancePrivate::OnPostCompile()
```

[Разбор связанной реализации](symbols-0518.md#sym-517720)

<a id="sym-517141"></a>

## UCustomizableInstancePrivate::OnObjectStatusChanged

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstancePrivate.h, строка 195 · prototype

```
UE_API void UCustomizableInstancePrivate::OnObjectStatusChanged(FCustomizableObjectStatus::EState Previous,FCustomizableObjectStatus::EState Next)
```

[Разбор связанной реализации](symbols-0518.md#sym-517721)

<a id="sym-517142"></a>

## UCustomizableInstancePrivate::GetCOInstanceFlags

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstancePrivate.h, строка 198 · function

```
ECOInstanceFlags UCustomizableInstancePrivate::GetCOInstanceFlags() const
```

AST · строки 198–198

```
198 Возвращает InstanceFlagsPrivate
```

<a id="sym-517143"></a>

## UCustomizableInstancePrivate::SetCOInstanceFlags

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstancePrivate.h, строка 199 · function

```
void UCustomizableInstancePrivate::SetCOInstanceFlags(ECOInstanceFlags FlagsToSet)
```

AST · строки 199–199

```
199 Записывает в InstanceFlagsPrivate значение (ECOInstanceFlags)(InstanceFlagsPrivate | FlagsToSet)
```

<a id="sym-517144"></a>

## UCustomizableInstancePrivate::ClearCOInstanceFlags

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstancePrivate.h, строка 200 · function

```
void UCustomizableInstancePrivate::ClearCOInstanceFlags(ECOInstanceFlags FlagsToClear)
```

AST · строки 200–200

```
200 Записывает в InstanceFlagsPrivate значение (ECOInstanceFlags)(InstanceFlagsPrivate & ~FlagsToClear)
```

<a id="sym-517145"></a>

## UCustomizableInstancePrivate::HasCOInstanceFlags

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstancePrivate.h, строка 201 · function

```
bool UCustomizableInstancePrivate::HasCOInstanceFlags(ECOInstanceFlags FlagsToCheck) const
```

AST · строки 201–201

```
201 Возвращает (InstanceFlagsPrivate & FlagsToCheck) != 0
```

<a id="sym-517146"></a>

## UCustomizableInstancePrivate::BuildResources

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstancePrivate.h, строка 203 · prototype

```
UE_API void UCustomizableInstancePrivate::BuildResources(const TSharedRef<FUpdateContextPrivate> & Context,UCustomizableObjectInstance * Public)
```

[Разбор связанной реализации](symbols-0518.md#sym-517878)

<a id="sym-517147"></a>

## UCustomizableInstancePrivate::UpdateSkeletalMesh_PostBeginUpdate0

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstancePrivate.h, строка 206 · prototype

```
UE_API bool UCustomizableInstancePrivate::UpdateSkeletalMesh_PostBeginUpdate0(UCustomizableObjectInstance * Instance,const TSharedRef<FUpdateContextPrivate> & Context)
```

[Разбор связанной реализации](symbols-0518.md#sym-517775)

Комментарий исходника

```
Returns true if success (?)
```

<a id="sym-517148"></a>

## UCustomizableInstancePrivate::PostEditChangePropertyWithoutEditor

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstancePrivate.h, строка 209 · prototype

```
UE_API void UCustomizableInstancePrivate::PostEditChangePropertyWithoutEditor()
```

[Разбор связанной реализации](symbols-0518.md#sym-517761)

Комментарий исходника

```
The following method is basically copied from PostEditChangeProperty and/or SkeletalMesh.cpp to be able to replicate PostEditChangeProperty without the editor
```

<a id="sym-517149"></a>

## UCustomizableInstancePrivate::ForceSetReferenceSkeletalMesh

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstancePrivate.h, строка 212 · prototype

```
UE_API void UCustomizableInstancePrivate::ForceSetReferenceSkeletalMesh() const
```

[Разбор связанной реализации](symbols-0518.md#sym-517853)

Комментарий исходника

```
Only use as an emergency fallback! Set the reference SkeletalMesh unconditionally to all actors using this instance. It will hitch.
```

<a id="sym-517150"></a>

## UCustomizableInstancePrivate::GetGeneratedPhysicsAssetsForAnimInstance

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstancePrivate.h, строка 214 · prototype

```
UE_API const TArray<FAnimInstanceOverridePhysicsAsset> * UCustomizableInstancePrivate::GetGeneratedPhysicsAssetsForAnimInstance(TSubclassOf<UAnimInstance> AnimInstance) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517897)

<a id="sym-517151"></a>

## UCustomizableInstancePrivate::RegenerateImportedModels

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstancePrivate.h, строка 217 · prototype

```
UE_API void UCustomizableInstancePrivate::RegenerateImportedModels(const TSharedRef<FUpdateContextPrivate> & OperationData)
```

[Разбор связанной реализации](symbols-0518.md#sym-517900)

<a id="sym-517152"></a>

## UCustomizableInstancePrivate::GetComponentData

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstancePrivate.h, строка 220 · prototype

```
UE_API FCustomizableInstanceComponentData * UCustomizableInstancePrivate::GetComponentData(const FName & ComponentName)
```

[Разбор связанной реализации](symbols-0518.md#sym-517711)

<a id="sym-517153"></a>

## UCustomizableInstancePrivate::GetComponentData

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstancePrivate.h, строка 221 · prototype

```
UE_API FCustomizableInstanceComponentData & UCustomizableInstancePrivate::GetComponentData(UE::Mutable::Private::FComponentId ComponentId)
```

[Разбор связанной реализации](symbols-0518.md#sym-517713)

<a id="sym-517154"></a>

## UCustomizableInstancePrivate::InvalidateGeneratedData

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstancePrivate.h, строка 223 · prototype

```
UE_API void UCustomizableInstancePrivate::InvalidateGeneratedData()
```

[Разбор связанной реализации](symbols-0518.md#sym-517710)

<a id="sym-517155"></a>

## UCustomizableInstancePrivate::GetState

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstancePrivate.h, строка 225 · prototype

```
UE_API int32 UCustomizableInstancePrivate::GetState() const
```

[Разбор связанной реализации](symbols-0518.md#sym-517740)

<a id="sym-517156"></a>

## UCustomizableInstancePrivate::SetState

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstancePrivate.h, строка 227 · prototype

```
UE_API void UCustomizableInstancePrivate::SetState(int32 InState)
```

[Разбор связанной реализации](symbols-0518.md#sym-517741)

<a id="sym-517157"></a>

## UCustomizableInstancePrivate::GetDescriptor

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstancePrivate.h, строка 229 · prototype

```
UE_API FCustomizableObjectInstanceDescriptor & UCustomizableInstancePrivate::GetDescriptor() const
```

[Разбор связанной реализации](symbols-0518.md#sym-517870)

<a id="sym-517158"></a>

## UCustomizableInstancePrivate::CopyParametersFromInstance

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstancePrivate.h, строка 231 · prototype

```
UE_API void UCustomizableInstancePrivate::CopyParametersFromInstance(UCustomizableObjectInstance * Instance)
```

[Разбор связанной реализации](symbols-0518.md#sym-517716)

<a id="sym-517159"></a>

## UCustomizableInstancePrivate::FindIntParameterNameIndex

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstancePrivate.h, строка 234 · prototype

```
UE_API int32 UCustomizableInstancePrivate::FindIntParameterNameIndex(const FString & ParamName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517843)

Комментарий исходника

```
Finds in IntParameters a parameter with name ParamName, returns the index if found, -1 otherwise.
```

<a id="sym-517160"></a>

## UCustomizableInstancePrivate::FindFloatParameterNameIndex

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstancePrivate.h, строка 237 · prototype

```
UE_API int32 UCustomizableInstancePrivate::FindFloatParameterNameIndex(const FString & ParamName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517844)

Комментарий исходника

```
Finds in FloatParameters a parameter with name ParamName, returns the index if found, -1 otherwise.
```

<a id="sym-517161"></a>

## UCustomizableInstancePrivate::FindBoolParameterNameIndex

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstancePrivate.h, строка 240 · prototype

```
UE_API int32 UCustomizableInstancePrivate::FindBoolParameterNameIndex(const FString & ParamName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517845)

Комментарий исходника

```
Finds in BoolParameters a parameter with name ParamName, returns the index if found, -1 otherwise.
```

<a id="sym-517162"></a>

## UCustomizableInstancePrivate::FindVectorParameterNameIndex

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstancePrivate.h, строка 243 · prototype

```
UE_API int32 UCustomizableInstancePrivate::FindVectorParameterNameIndex(const FString & ParamName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517846)

Комментарий исходника

```
Finds in VectorParameters a parameter with name ParamName, returns the index if found, -1 otherwise.
```

<a id="sym-517163"></a>

## UCustomizableInstancePrivate::FindProjectorParameterNameIndex

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstancePrivate.h, строка 246 · prototype

```
UE_API int32 UCustomizableInstancePrivate::FindProjectorParameterNameIndex(const FString & ParamName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517847)

Комментарий исходника

```
Finds in ProjectorParameters a parameter with name ParamName, returns the index if found, -1 otherwise.
```

<a id="sym-517164"></a>

## UCustomizableInstancePrivate::IsParameterRelevant

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstancePrivate.h, строка 248 · prototype

```
UE_API bool UCustomizableInstancePrivate::IsParameterRelevant(uint32 ParameterIndex) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517746)

<a id="sym-517165"></a>

## UCustomizableInstancePrivate::GetPublic

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstancePrivate.h, строка 250 · prototype

```
UE_API UCustomizableObjectInstance * UCustomizableInstancePrivate::GetPublic() const
```

[Разбор связанной реализации](symbols-0518.md#sym-517852)

<a id="sym-517166"></a>

## UCustomizableInstancePrivate::RegisterCustomizableObjectInstanceUsage

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstancePrivate.h, строка 252 · prototype

```
void UCustomizableInstancePrivate::RegisterCustomizableObjectInstanceUsage(UCustomizableObjectInstanceUsage & Obj)
```

[Разбор связанной реализации](symbols-0518.md#sym-517744)

<a id="sym-517167"></a>

## UCustomizableInstancePrivate::UnregisterCustomizableObjectInstanceUsage

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstancePrivate.h, строка 253 · prototype

```
void UCustomizableInstancePrivate::UnregisterCustomizableObjectInstanceUsage(UCustomizableObjectInstanceUsage & Obj)
```

[Разбор связанной реализации](symbols-0518.md#sym-517745)

<a id="sym-517168"></a>

## GetOrBuildMainPhysicsAsset

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstancePrivate.h, строка 303 · prototype

```
UE_API UPhysicsAsset * GetOrBuildMainPhysicsAsset(const TSharedRef<FUpdateContextPrivate> & Context,TObjectPtr<UPhysicsAsset> TamplateAsset,const UE::Mutable::Private::FPhysicsBody * PhysicsBody,bool bDisableCollisionBetweenAssets,int32 ComponentIndex)
```

[Разбор связанной реализации](symbols-0518.md#sym-517773)

<a id="sym-517169"></a>

## MergeSkeletons

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstancePrivate.h, строка 305 · prototype

```
UE_API USkeleton * MergeSkeletons(const TArray<TObjectPtr<USkeleton>> & SkeletonsToMerge,UCustomizableObject & CustomizableObject,bool & bOutCreatedNewSkeleton)
```

[Разбор связанной реализации](symbols-0518.md#sym-517767)

<a id="sym-517170"></a>

## InitSkeletalMeshData

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstancePrivate.h, строка 307 · prototype

```
UE_API void InitSkeletalMeshData(const TSharedRef<FUpdateContextPrivate> & Context,USkeletalMesh * SkeletalMesh,const FMutableRefSkeletalMeshData & RefSkeletalMeshData,const UCustomizableObject & CustomizableObject,const TSharedPtr<FInstanceUpdateData::FComponent> & Component)
```

[Разбор связанной реализации](symbols-0518.md#sym-517859)

<a id="sym-517171"></a>

## BuildOrCopyClothingData

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstancePrivate.h, строка 309 · prototype

```
UE_API void BuildOrCopyClothingData(const TSharedRef<FUpdateContextPrivate> & Context,USkeletalMesh * SkeletalMesh,const UModelResources & CustomizableObjectInstance,int32 InstanceComponentIndex)
```

[Разбор связанной реализации](symbols-0518.md#sym-517864)

<a id="sym-517172"></a>

## BuildSkeletonData

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstancePrivate.h, строка 311 · prototype

```
UE_API bool BuildSkeletonData(const TSharedRef<FUpdateContextPrivate> & Context,USkeletalMesh & SkeletalMesh,int32 ComponentIndex)
```

[Разбор связанной реализации](symbols-0518.md#sym-517860)

<a id="sym-517173"></a>

## BuildMeshSockets

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstancePrivate.h, строка 313 · prototype

```
UE_API void BuildMeshSockets(USkeletalMesh * SkeletalMesh,const UModelResources & ModelResources,const FMutableRefSkeletalMeshData & RefSkeletalMeshData,UE::Mutable::Private::TManagedPtr<const UE::Mutable::Private::FMesh> & MutableMesh)
```

[Разбор связанной реализации](symbols-0518.md#sym-517861)

<a id="sym-517174"></a>

## BuildOrCopyRenderData

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstancePrivate.h, строка 315 · prototype

```
UE_API bool BuildOrCopyRenderData(const TSharedRef<FUpdateContextPrivate> & Context,USkeletalMesh * SkeletalMesh,UCustomizableObjectInstance * CustomizableObjectInstance,int32 ComponentIndex)
```

[Разбор связанной реализации](symbols-0518.md#sym-517866)

<a id="sym-517175"></a>

## BuildOrCopyElementData

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstancePrivate.h, строка 317 · prototype

```
UE_API void BuildOrCopyElementData(const TSharedRef<FUpdateContextPrivate> & Context,USkeletalMesh * SkeletalMesh,int32 ComponentIndex)
```

[Разбор связанной реализации](symbols-0518.md#sym-517862)

<a id="sym-517176"></a>

## BuildOrCopyMorphTargetsData

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstancePrivate.h, строка 319 · prototype

```
UE_API void BuildOrCopyMorphTargetsData(const TSharedRef<FUpdateContextPrivate> & Context,USkeletalMesh * SkeletalMesh,int32 ComponentIndex)
```

[Разбор связанной реализации](symbols-0518.md#sym-517863)

<a id="sym-517177"></a>

## LoadAdditionalAssetsAndData

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstancePrivate.h, строка 321 · prototype

```
UE_API UE::Tasks::FTask LoadAdditionalAssetsAndData(const TSharedRef<FUpdateContextPrivate> & Context)
```

[Разбор связанной реализации](symbols-0518.md#sym-517868)

<a id="sym-517178"></a>

## AdditionalAssetsAsyncLoaded

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstancePrivate.h, строка 323 · prototype

```
UE_API void AdditionalAssetsAsyncLoaded(TSharedRef<FUpdateContextPrivate> Context,UE::Tasks::FTaskEvent Event)
```

Реализация для этой записи пока не установлена.

<a id="sym-517179"></a>

## UCustomizableObjectInstanceUsagePrivate::Callbacks

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstanceUsagePrivate.h, строка 21 · prototype

```
UE_API void UCustomizableObjectInstanceUsagePrivate::Callbacks()
```

[Разбор связанной реализации](symbols-0519.md#sym-518004)

Комментарий исходника

```
Common end point of all updates. Even those which failed.
```

<a id="sym-517180"></a>

## UCustomizableObjectInstanceUsagePrivate::GetSkeletalMesh

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstanceUsagePrivate.h, строка 23 · prototype

```
UE_API USkeletalMesh * UCustomizableObjectInstanceUsagePrivate::GetSkeletalMesh() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518021)

<a id="sym-517181"></a>

## UCustomizableObjectInstanceUsagePrivate::GetAttachedSkeletalMesh

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstanceUsagePrivate.h, строка 25 · prototype

```
UE_API USkeletalMesh * UCustomizableObjectInstanceUsagePrivate::GetAttachedSkeletalMesh() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518022)

<a id="sym-517182"></a>

## UCustomizableObjectInstanceUsagePrivate::GetPublic

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstanceUsagePrivate.h, строка 27 · prototype

```
UE_API UCustomizableObjectInstanceUsage * UCustomizableObjectInstanceUsagePrivate::GetPublic()
```

[Разбор связанной реализации](symbols-0519.md#sym-518014)

<a id="sym-517183"></a>

## UCustomizableObjectInstanceUsagePrivate::GetPublic

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectInstanceUsagePrivate.h, строка 29 · prototype

```
UE_API const UCustomizableObjectInstanceUsage * UCustomizableObjectInstanceUsagePrivate::GetPublic() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518015)

<a id="sym-517184"></a>

## FMutableUpdateImageContext::FMutableUpdateImageContext

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectMipDataProvider.h, строка 34 · function

```
FMutableUpdateImageContext::FMutableUpdateImageContext(TSharedRef<UE::Mutable::Private::FLiveInstance> InLiveInstance)
```

AST · строки 34–38

```
35 Инициализирует — : LiveInstance(InLiveInstance)
36 Пустое тело функции.
```

<a id="sym-517185"></a>

## FMutableMipUpdateLevel::FMutableMipUpdateLevel

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectMipDataProvider.h, строка 60 · function

```
FMutableMipUpdateLevel::FMutableMipUpdateLevel(int32 InMipLevel,void * InDest,int32 InSizeX,int32 InSizeY,int32 InDataSize,EPixelFormat InFormat)
```

AST · строки 60–61

```
60 Инициализирует — : Dest(InDest), MipLevel(InMipLevel), SizeX(InSizeX), SizeY(InSizeY), DataSize(InDataSize), Format(InFormat)
61 Пустое тело функции.
```

<a id="sym-517186"></a>

## UE::Mutable::Private::MemoryCounters::FPrefetchMemoryCounter::Get

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectMipDataProvider.h, строка 75 · function

```
std::atomic<SSIZE_T> & UE::Mutable::Private::MemoryCounters::FPrefetchMemoryCounter::Get()
```

Границы Ctags · строки 75–79

```
77 Объявляет — static std::atomic<SSIZE_T> Counter{0};
78 Возвращает Counter
```

<a id="sym-517187"></a>

## FMutableTextureMipDataProvider::FMutableTextureMipDataProvider

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectMipDataProvider.h, строка 118 · prototype

```
FMutableTextureMipDataProvider::FMutableTextureMipDataProvider(const UTexture * Texture,UCustomizableObjectInstance * InCustomizableObjectInstance,const FMutableImageReference & InImageRef)
```

[Разбор связанной реализации](symbols-0519.md#sym-518055)

<a id="sym-517188"></a>

## FMutableTextureMipDataProvider::Init

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectMipDataProvider.h, строка 120 · prototype

```
void FMutableTextureMipDataProvider::Init(const FTextureUpdateContext & Context,const FTextureUpdateSyncOptions & SyncOptions)
```

[Разбор связанной реализации](symbols-0519.md#sym-518057)

<a id="sym-517189"></a>

## FMutableTextureMipDataProvider::GetMips

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectMipDataProvider.h, строка 121 · prototype

```
int32 FMutableTextureMipDataProvider::GetMips(const FTextureUpdateContext & Context,int32 StartingMipIndex,const FTextureMipInfoArray & MipInfos,const FTextureUpdateSyncOptions & SyncOptions)
```

[Разбор связанной реализации](symbols-0519.md#sym-518062)

<a id="sym-517190"></a>

## FMutableTextureMipDataProvider::PollMips

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectMipDataProvider.h, строка 122 · prototype

```
bool FMutableTextureMipDataProvider::PollMips(const FTextureUpdateSyncOptions & SyncOptions)
```

[Разбор связанной реализации](symbols-0519.md#sym-518066)

<a id="sym-517191"></a>

## FMutableTextureMipDataProvider::CleanUp

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectMipDataProvider.h, строка 123 · prototype

```
void FMutableTextureMipDataProvider::CleanUp(const FTextureUpdateSyncOptions & SyncOptions)
```

[Разбор связанной реализации](symbols-0519.md#sym-518067)

<a id="sym-517192"></a>

## FMutableTextureMipDataProvider::Cancel

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectMipDataProvider.h, строка 124 · prototype

```
void FMutableTextureMipDataProvider::Cancel(const FTextureUpdateSyncOptions & SyncOptions)
```

[Разбор связанной реализации](symbols-0519.md#sym-518068)

<a id="sym-517193"></a>

## FMutableTextureMipDataProvider::GetCancelThread

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectMipDataProvider.h, строка 125 · prototype

```
ETickThread FMutableTextureMipDataProvider::GetCancelThread() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518069)

<a id="sym-517194"></a>

## FMutableTextureMipDataProvider::AbortPollMips

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectMipDataProvider.h, строка 126 · prototype

```
void FMutableTextureMipDataProvider::AbortPollMips()
```

[Разбор связанной реализации](symbols-0519.md#sym-518070)

<a id="sym-517195"></a>

## FMutableTextureMipDataProvider::CancelAsyncTasks

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectMipDataProvider.h, строка 129 · prototype

```
void FMutableTextureMipDataProvider::CancelAsyncTasks()
```

[Разбор связанной реализации](symbols-0519.md#sym-518071)

<a id="sym-517196"></a>

## FMutableTextureMipDataProvider::PrintWarningAndAdvanceToCleanup

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectMipDataProvider.h, строка 130 · prototype

```
void FMutableTextureMipDataProvider::PrintWarningAndAdvanceToCleanup()
```

[Разбор связанной реализации](symbols-0519.md#sym-518056)

<a id="sym-517197"></a>

## UMutableTextureMipDataProviderFactory::AllocateMipDataProvider

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectMipDataProvider.h, строка 153 · function

```
FTextureMipDataProvider * UMutableTextureMipDataProviderFactory::AllocateMipDataProvider(UTexture * Asset)
```

AST · строки 153–159

```
155 Вызывает check(ImageRef.ImageID)
156 Объявляет — FMutableTextureMipDataProvider* Result = new FMutableTextureMipDataProvider(Asset, CustomizableObjectInstance, ImageRef);
157 Записывает в Result->UpdateContext значение UpdateContext
158 Возвращает Result
```

<a id="sym-517198"></a>

## UMutableTextureMipDataProviderFactory::WillProvideMipDataWithoutDisk

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectMipDataProvider.h, строка 161 · function

```
bool UMutableTextureMipDataProviderFactory::WillProvideMipDataWithoutDisk() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 161–164

```
163 Возвращает true
```

<a id="sym-517199"></a>

## UMutableTextureMipDataProviderFactory::ShouldAllowPlatformTiling

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectMipDataProvider.h, строка 166 · prototype

```
bool UMutableTextureMipDataProviderFactory::ShouldAllowPlatformTiling(const UTexture * Owner) const
```

[Разбор связанной реализации](symbols-0519.md#sym-518053)

<a id="sym-517200"></a>

## GenerateIdentifier

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 60 · prototype

```
FGuid GenerateIdentifier(const UCustomizableObject & CustomizableObject)
```

[Разбор связанной реализации](symbols-0518.md#sym-517541)

<a id="sym-517201"></a>

## GetModelResourcesNameForPlatform

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 62 · prototype

```
FString GetModelResourcesNameForPlatform(const UCustomizableObject & CustomizableObject,const ITargetPlatform & Platform)
```

[Разбор связанной реализации](symbols-0518.md#sym-517542)

<a id="sym-517202"></a>

## GenerateDataDistributionIdentifier

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 66 · prototype

```
FGuid GenerateDataDistributionIdentifier(const UCustomizableObject & CustomizableObject)
```

[Разбор связанной реализации](symbols-0518.md#sym-517543)

<a id="sym-517203"></a>

## MutableCompiledDataStreamHeader::MutableCompiledDataStreamHeader

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 76 · function

```
MutableCompiledDataStreamHeader::MutableCompiledDataStreamHeader()
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-517204"></a>

## MutableCompiledDataStreamHeader::MutableCompiledDataStreamHeader

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 77 · function

```
MutableCompiledDataStreamHeader::MutableCompiledDataStreamHeader(int32 InInternalVersion,FGuid InVersionId)
```

AST · строки 77–77

```
77 Инициализирует — : InternalVersion(InInternalVersion), VersionId(InVersionId)
77 Пустое тело функции.
```

<a id="sym-517205"></a>

## operator <<

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 79 · function

```
FArchive & operator <<(FArchive & Ar,MutableCompiledDataStreamHeader & Header)
```

Границы Ctags · строки 79–85

```
81 Операция — Ar << Header.InternalVersion
82 Операция — Ar << Header.VersionId
84 Возвращает Ar
```

<a id="sym-517206"></a>

## FMutableRemappedBone::GENERATED_USTRUCT_BODY

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 92 · prototype

```
FMutableRemappedBone::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-517207"></a>

## FMutableRemappedBone::operator ==

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 100 · function

```
bool FMutableRemappedBone::operator ==(const FName & InName)
```

Результат определяет оператор == для левого операнда Name и правого операнда InName.

AST · строки 100–103

```
102 Возвращает Name == InName
```

<a id="sym-517208"></a>

## FMutableModelParameterValue::FMutableModelParameterValue

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 112 · prototype

```
GENERATED_USTRUCT_BODY () FMutableModelParameterValue::FMutableModelParameterValue()
```

Явное объявление · строки 112–112

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-517209"></a>

## FMutableModelParameterProperties::FMutableModelParameterProperties

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 127 · prototype

```
GENERATED_USTRUCT_BODY () FMutableModelParameterProperties::FMutableModelParameterProperties()
```

Явное объявление · строки 127–127

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-517210"></a>

## FSkeletalMeshCache::Get

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 141 · prototype

```
TStrongObjectPtr<UCustomizableObjectSkeletalMesh> FSkeletalMeshCache::Get(const UE::Mutable::Private::FSkeletalMeshId & Key)
```

[Разбор связанной реализации](symbols-0518.md#sym-517627)

<a id="sym-517211"></a>

## FSkeletalMeshCache::Add

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 143 · prototype

```
void FSkeletalMeshCache::Add(const UE::Mutable::Private::FSkeletalMeshId & Key,UCustomizableObjectSkeletalMesh * Value)
```

[Разбор связанной реализации](symbols-0518.md#sym-517628)

<a id="sym-517212"></a>

## FSkeletalMeshCache::Clear

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 145 · prototype

```
void FSkeletalMeshCache::Clear()
```

[Разбор связанной реализации](symbols-0518.md#sym-517629)

<a id="sym-517213"></a>

## FTextureCache::FId::operator ==

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 167 · prototype

```
bool FTextureCache::FId::operator ==(const FId &) const
```

Явное объявление · строки 167–167

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-517214"></a>

## FTextureCache::Get

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 172 · prototype

```
TStrongObjectPtr<UTexture2D> FTextureCache::Get(const FId & Key)
```

[Разбор связанной реализации](symbols-0518.md#sym-517633)

<a id="sym-517215"></a>

## FTextureCache::Add

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 174 · prototype

```
void FTextureCache::Add(const FId & Key,UTexture2D * Value)
```

[Разбор связанной реализации](symbols-0518.md#sym-517634)

<a id="sym-517216"></a>

## FTextureCache::Remove

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 176 · prototype

```
void FTextureCache::Remove(const UTexture2D & Value)
```

[Разбор связанной реализации](symbols-0518.md#sym-517635)

<a id="sym-517217"></a>

## FTextureCache::Clear

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 178 · prototype

```
void FTextureCache::Clear()
```

[Разбор связанной реализации](symbols-0518.md#sym-517636)

<a id="sym-517218"></a>

## FSkeletonCache::Get

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 190 · prototype

```
USkeleton * FSkeletonCache::Get(const TArray<FName> & Key)
```

[Разбор связанной реализации](symbols-0518.md#sym-517630)

<a id="sym-517219"></a>

## FSkeletonCache::Add

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 192 · prototype

```
void FSkeletonCache::Add(const TArray<FName> & Key,USkeleton * Value)
```

[Разбор связанной реализации](symbols-0518.md#sym-517631)

<a id="sym-517220"></a>

## FSkeletonCache::Clear

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 194 · prototype

```
void FSkeletonCache::Clear()
```

[Разбор связанной реализации](symbols-0518.md#sym-517632)

<a id="sym-517221"></a>

## FMutableModelImageProperties::FMutableModelImageProperties

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 233 · function

```
GENERATED_USTRUCT_BODY () FMutableModelImageProperties::FMutableModelImageProperties()
```

AST · строки 233–243

```
234 Инициализирует — : Filter(TF_Default) , SRGB(0) , FlipGreenChannel(0) , IsPassThrough(0) , LODBias(0) , MipGenSettings(TextureMipGenSettings::TMGS_FromTextureGroup) , LODGroup(TEXTUREGROUP_World) , AddressX(TA_Clamp) , AddressY(TA_Clamp)
243 Пустое тело функции.
```

<a id="sym-517222"></a>

## FMutableModelImageProperties::FMutableModelImageProperties

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 245 · function

```
FMutableModelImageProperties::FMutableModelImageProperties(const FString & InTextureParameterName,TextureFilter InFilter,uint32 InSRGB,uint32 InFlipGreenChannel,uint32 bInIsPassThrough,int32 InLODBias,TEnumAsByte<TextureMipGenSettings> InMipGenSettings,TEnumAsByte<enum TextureGroup> InLODGroup,TEnumAsByte<enum TextureAddress> InAddressX,TEnumAsByte<enum TextureAddress> InAddressY)
```

AST · строки 245–258

```
248 Инициализирует — : TextureParameterName(InTextureParameterName) , Filter(InFilter) , SRGB(InSRGB) , FlipGreenChannel(InFlipGreenChannel) , IsPassThrough(bInIsPassThrough) , LODBias(InLODBias) , MipGenSettings(InMipGenSettings) , LODGroup(InLODGroup) , AddressX(InAddressX) , AddressY(InAddressY)
258 Пустое тело функции.
```

<a id="sym-517223"></a>

## FMutableModelImageProperties::operator !=

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 291 · prototype

```
bool FMutableModelImageProperties::operator !=(const FMutableModelImageProperties & rhs) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517693)

<a id="sym-517224"></a>

## FMutableRefSocket::operator ==

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 315 · prototype

```
bool FMutableRefSocket::operator ==(const FMutableRefSocket & Other) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517694)

<a id="sym-517225"></a>

## FAnimBpOverridePhysicsAssetsInfo::operator ==

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 402 · prototype

```
bool FAnimBpOverridePhysicsAssetsInfo::operator ==(const FAnimBpOverridePhysicsAssetsInfo & Rhs) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517692)

<a id="sym-517226"></a>

## FMutableStreamableBlock::GENERATED_USTRUCT_BODY

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 414 · prototype

```
FMutableStreamableBlock::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-517227"></a>

## operator <<

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 428 · function

```
FArchive & operator <<(FArchive & Ar,FMutableStreamableBlock & Data)
```

Границы Ctags · строки 428–434

```
430 Операция — Ar << Data.FileId
431 Операция — Ar << Data.Flags
432 Операция — Ar << Data.Offset
433 Возвращает Ar
```

<a id="sym-517228"></a>

## FMutableParameterIndex::FMutableParameterIndex

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 442 · function

```
FMutableParameterIndex::FMutableParameterIndex(int32 InIndex,int32 InTypedIndex)
```

AST · строки 442–446

```
444 Записывает в Index значение InIndex
445 Записывает в TypedIndex значение InTypedIndex
```

<a id="sym-517229"></a>

## FIntegerParameterOptionKey::operator ==

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 466 · prototype

```
bool FIntegerParameterOptionKey::operator ==(const FIntegerParameterOptionKey & Other) const
```

Явное объявление · строки 466–466

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-517230"></a>

## FIntegerParameterUIData::FIntegerParameterUIData

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 486 · prototype

```
FIntegerParameterUIData::FIntegerParameterUIData()
```

Явное объявление · строки 486–486

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-517231"></a>

## FIntegerParameterUIData::FIntegerParameterUIData

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 488 · prototype

```
FIntegerParameterUIData::FIntegerParameterUIData(const FMutableParamUIMetadata & InParamUIMetadata)
```

[Разбор связанной реализации](symbols-0518.md#sym-517695)

<a id="sym-517232"></a>

## FMutableParameterData::FMutableParameterData

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 502 · prototype

```
FMutableParameterData::FMutableParameterData()
```

Явное объявление · строки 502–502

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-517233"></a>

## FMutableParameterData::FMutableParameterData

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 504 · prototype

```
FMutableParameterData::FMutableParameterData(const FMutableParamUIMetadata & InParamUIMetadata,EMutableParameterType InType)
```

[Разбор связанной реализации](symbols-0518.md#sym-517696)

<a id="sym-517234"></a>

## UE::Mutable::Private::operator <<

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 590 · function

```
FArchive & UE::Mutable::Private::operator <<(FArchive & Ar,FBlock & Data)
```

Границы Ctags · строки 590–597

```
592 Операция — Ar << Data.Id
593 Операция — Ar << Data.SourceId
594 Операция — Ar << Data.Size
595 Операция — Ar << Data.Offset
596 Возвращает Ar
```

<a id="sym-517235"></a>

## UE::Mutable::Private::FFile::GetSize

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 621 · prototype

```
uint64 UE::Mutable::Private::FFile::GetSize() const
```

[Разбор связанной реализации](symbols-0518.md#sym-517662)

Комментарий исходника

```
Get the total size of blocks in this file.
```

<a id="sym-517236"></a>

## UE::Mutable::Private::FFile::GetFileData

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 624 · prototype

```
void UE::Mutable::Private::FFile::GetFileData(struct FMutableCachedPlatformData *,TArray64<uint8> & DataDestination,bool bDropData)
```

[Разбор связанной реализации](symbols-0518.md#sym-517663)

Комментарий исходника

```
Copy the requested block to the requested buffer and return its size.
```

<a id="sym-517237"></a>

## UE::Mutable::Private::operator <<

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 626 · function

```
FArchive & UE::Mutable::Private::operator <<(FArchive & Ar,FFile & Data)
```

Границы Ctags · строки 626–634

```
628 Операция — Ar << Data.DataType
629 Операция — Ar << Data.ResourceType
630 Операция — Ar << Data.Flags
631 Операция — Ar << Data.Id
632 Операция — Ar << Data.Blocks
633 Возвращает Ar
```

<a id="sym-517238"></a>

## UE::Mutable::Private::FFileCategoryID::FFileCategoryID

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 639 · prototype

```
UE::Mutable::Private::FFileCategoryID::FFileCategoryID(EStreamableDataType DataType,uint16 ResourceType,uint16 Flags)
```

[Разбор связанной реализации](symbols-0518.md#sym-517664)

<a id="sym-517239"></a>

## UE::Mutable::Private::FFileCategoryID::FFileCategoryID

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 641 · prototype

```
UE::Mutable::Private::FFileCategoryID::FFileCategoryID()
```

Явное объявление · строки 641–641

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-517240"></a>

## UE::Mutable::Private::FFileCategoryID::operator ==

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 653 · prototype

```
bool UE::Mutable::Private::FFileCategoryID::operator ==(const FFileCategoryID & Other) const
```

Явное объявление · строки 653–653

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-517241"></a>

## UE::Mutable::Private::operator <<

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 654 · function

```
FArchive & UE::Mutable::Private::operator <<(FArchive & Ar,FFileCategoryID & Data)
```

Границы Ctags · строки 654–660

```
656 Операция — Ar << Data.DataType
657 Операция — Ar << Data.ResourceType
658 Операция — Ar << Data.Flags
659 Возвращает Ar
```

<a id="sym-517242"></a>

## UE::Mutable::Private::FModelStreamableData::Get

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 697 · function

```
void UE::Mutable::Private::FModelStreamableData::Get(uint32 Key,TArrayView64<uint8> Destination,bool bDropData)
```

AST · строки 697–708

```
699 Объявляет — TArray64<uint8>* Buffer = Data.Find(Key);
700 Вызывает check(Buffer)
701 Вызывает check(Destination.Num() == Buffer->Num())
702 Вызывает FMemory::Memcpy(Destination.GetData(), Buffer->GetData(), Buffer->Num())
704 Если (bDropData)
706   Вызывает Buffer->Empty()
```

<a id="sym-517243"></a>

## UE::Mutable::Private::FModelStreamableData::Set

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 710 · function

```
void UE::Mutable::Private::FModelStreamableData::Set(uint32 Key,const uint8 * Source,int64 Size)
```

AST · строки 710–718

```
712 Вызывает check(Source)
713 Вызывает check(Size)
714 Объявляет — TArray64<uint8>& Buffer = Data.Add(Key);
715 Вызывает check(Buffer.Num() == 0)
716 Вызывает Buffer.SetNumUninitialized(Size)
717 Вызывает FMemory::Memcpy(Buffer.GetData(), Source, Size)
```

<a id="sym-517244"></a>

## UE::Mutable::Private::GenerateBulkDataFilesListWithFileLimit

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 747 · prototype

```
void UE::Mutable::Private::GenerateBulkDataFilesListWithFileLimit(FGuid ObjectId,TSharedPtr<const UE::Mutable::Private::FModel,ESPMode::ThreadSafe> Model,FModelStreamableBulkData & ModelStreamableBulkData,uint32 NumFilesPerBucket,bool bAllowFileCategoryOverride,bool bAllowSplit,const ITargetPlatform & TargetPlatform,TArray<FFile> & OutBulkDataFiles)
```

[Разбор связанной реализации](symbols-0518.md#sym-517668)

Комментарий исходника

```
Generate the list of BulkData files with a restriction to the number of files to generate per bucket.
 Resources will be split into two buckets for non-optional and optional BulkData.
```

<a id="sym-517245"></a>

## UE::Mutable::Private::GenerateBulkDataFilesListWithSizeLimit

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 759 · prototype

```
void UE::Mutable::Private::GenerateBulkDataFilesListWithSizeLimit(TSharedPtr<const UE::Mutable::Private::FModel,ESPMode::ThreadSafe> Model,FModelStreamableBulkData & ModelStreamableBulkData,const ITargetPlatform * TargetPlatform,uint64 TargetBulkDataFileBytes,TArray<FFile> & OutBulkDataFiles)
```

[Разбор связанной реализации](symbols-0518.md#sym-517674)

Комментарий исходника

```
Generate the list of BulkData files with a soft restriction to the size of the files.
```

<a id="sym-517246"></a>

## UE::Mutable::Private::GenerateBulkDataFilesList

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 769 · prototype

```
void UE::Mutable::Private::GenerateBulkDataFilesList(TSharedPtr<const UE::Mutable::Private::FModel,ESPMode::ThreadSafe> Model,FModelStreamableBulkData & StreamableBulkData,bool bUseRomTypeAndFlagsToFilter,TFunctionRef<void (const FFileCategoryID &,const FClassifyNode &,TArray<FFile> &)> CreateFileList,TArray<FFile> & OutBulkDataFiles)
```

[Разбор связанной реализации](symbols-0518.md#sym-517676)

Комментарий исходника

```
Compute the number of files and sizes the BulkData will be split into and update
the streamable's FileIds and Offsets.
```

<a id="sym-517247"></a>

## UE::Mutable::Private::SerializeBulkDataFiles

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 776 · prototype

```
void UE::Mutable::Private::SerializeBulkDataFiles(FMutableCachedPlatformData & CachedPlatformData,TArray<FFile> & BulkDataFiles,TFunctionRef<void (FFile &,TArray64<uint8> &,uint32 FileIndex)> WriteFile,bool bDropData)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 193](symbols-0518.md#sym-517526)

<a id="sym-517248"></a>

## UE::Mutable::Private::GetDerivedDataModelId

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 782 · prototype

```
UE::DerivedData::FValueId UE::Mutable::Private::GetDerivedDataModelId()
```

[Разбор связанной реализации](symbols-0518.md#sym-517678)

<a id="sym-517249"></a>

## UE::Mutable::Private::GetDerivedDataModelResourcesId

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 783 · prototype

```
UE::DerivedData::FValueId UE::Mutable::Private::GetDerivedDataModelResourcesId()
```

[Разбор связанной реализации](symbols-0518.md#sym-517679)

<a id="sym-517250"></a>

## UE::Mutable::Private::GetDerivedDataModelStreamableBulkDataId

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 784 · prototype

```
UE::DerivedData::FValueId UE::Mutable::Private::GetDerivedDataModelStreamableBulkDataId()
```

[Разбор связанной реализации](symbols-0518.md#sym-517680)

<a id="sym-517251"></a>

## UE::Mutable::Private::GetDerivedDataBulkDataFilesId

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 785 · prototype

```
UE::DerivedData::FValueId UE::Mutable::Private::GetDerivedDataBulkDataFilesId()
```

[Разбор связанной реализации](symbols-0518.md#sym-517681)

<a id="sym-517252"></a>

## FModelStreamableBulkData::Serialize

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 808 · prototype

```
void FModelStreamableBulkData::Serialize(FArchive & Ar,UObject * Owner,bool bCooked)
```

[Разбор связанной реализации](symbols-0518.md#sym-517640)

<a id="sym-517253"></a>

## operator <<

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 811 · function

```
FArchive & operator <<(FArchive & Ar,FModelStreamableBulkData & Data)
```

Границы Ctags · строки 811–820

```
813 Операция — Ar << Data.ModelStreamables
814 Операция — Ar << Data.DDCValues
817 Операция — Ar << Data.FullFilePath
819 Возвращает Ar
```

<a id="sym-517254"></a>

## UModelStreamableData::UModelStreamableData

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 830 · prototype

```
UModelStreamableData::UModelStreamableData()
```

[Разбор связанной реализации](symbols-0518.md#sym-517641)

<a id="sym-517255"></a>

## UModelStreamableData::Serialize

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 833 · prototype

```
void UModelStreamableData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0518.md#sym-517642)

<a id="sym-517256"></a>

## UModelStreamableData::PostLoad

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 835 · prototype

```
void UModelStreamableData::PostLoad()
```

[Разбор связанной реализации](symbols-0518.md#sym-517643)

<a id="sym-517257"></a>

## FMutableMeshComponentData::GENERATED_USTRUCT_BODY

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 983 · prototype

```
FMutableMeshComponentData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-517258"></a>

## UCustomizableObjectPrivate::PostLoad

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1397 · prototype

```
void UCustomizableObjectPrivate::PostLoad()
```

[Разбор связанной реализации](symbols-0518.md#sym-517644)

Комментарий исходника

```
UObject interface
```

<a id="sym-517259"></a>

## UCustomizableObjectPrivate::SetModel

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1400 · prototype

```
void UCustomizableObjectPrivate::SetModel(const TSharedPtr<UE::Mutable::Private::FModel> & Model,const FGuid Identifier,bool bIsCooking)
```

[Разбор связанной реализации](symbols-0518.md#sym-517645)

Комментарий исходника

```
Must be called after unlocking the CustomizableObject.
```

<a id="sym-517260"></a>

## UCustomizableObjectPrivate::GetModel

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1401 · prototype

```
const TSharedPtr<UE::Mutable::Private::FModel> & UCustomizableObjectPrivate::GetModel()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 265](symbols-0518.md#sym-517532)

<a id="sym-517261"></a>

## UCustomizableObjectPrivate::GetModel

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1402 · prototype

```
const TSharedPtr<const UE::Mutable::Private::FModel> UCustomizableObjectPrivate::GetModel() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 265](symbols-0518.md#sym-517532)

<a id="sym-517262"></a>

## UCustomizableObjectPrivate::GetModelResources

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1404 · prototype

```
UModelResources * UCustomizableObjectPrivate::GetModelResources()
```

[Разбор связанной реализации](symbols-0518.md#sym-517650)

<a id="sym-517263"></a>

## UCustomizableObjectPrivate::GetModelResources

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1405 · prototype

```
const UModelResources * UCustomizableObjectPrivate::GetModelResources() const
```

[Разбор связанной реализации](symbols-0518.md#sym-517651)

<a id="sym-517264"></a>

## UCustomizableObjectPrivate::GetModelResourcesChecked

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1406 · prototype

```
UModelResources & UCustomizableObjectPrivate::GetModelResourcesChecked()
```

[Разбор связанной реализации](symbols-0518.md#sym-517652)

<a id="sym-517265"></a>

## UCustomizableObjectPrivate::GetModelResourcesChecked

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1407 · prototype

```
const UModelResources & UCustomizableObjectPrivate::GetModelResourcesChecked() const
```

[Разбор связанной реализации](symbols-0518.md#sym-517653)

<a id="sym-517266"></a>

## UCustomizableObjectPrivate::GetModelResources

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1411 · prototype

```
UModelResources * UCustomizableObjectPrivate::GetModelResources(bool bIsCooking)
```

[Разбор связанной реализации](symbols-0518.md#sym-517654)

<a id="sym-517267"></a>

## UCustomizableObjectPrivate::GetModelResources

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1412 · prototype

```
const UModelResources * UCustomizableObjectPrivate::GetModelResources(bool bIsCooking) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517655)

<a id="sym-517268"></a>

## UCustomizableObjectPrivate::SetModelResources

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1414 · prototype

```
void UCustomizableObjectPrivate::SetModelResources(UModelResources * InModelResources,bool bIsCooking)
```

[Разбор связанной реализации](symbols-0518.md#sym-517656)

<a id="sym-517269"></a>

## UCustomizableObjectPrivate::SetModelStreamableBulkData

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1415 · prototype

```
void UCustomizableObjectPrivate::SetModelStreamableBulkData(const TSharedPtr<FModelStreamableBulkData> & StreamableData,bool bIsCooking)
```

[Разбор связанной реализации](symbols-0518.md#sym-517648)

<a id="sym-517270"></a>

## UCustomizableObjectPrivate::GetModelStreamableBulkData

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1418 · prototype

```
TSharedPtr<FModelStreamableBulkData> UCustomizableObjectPrivate::GetModelStreamableBulkData(bool bIsCooking=false) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517649)

<a id="sym-517271"></a>

## UCustomizableObjectPrivate::IsLocked

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1421 · prototype

```
bool UCustomizableObjectPrivate::IsLocked() const
```

[Разбор связанной реализации](symbols-0518.md#sym-517536)

Комментарий исходника

```
See UCustomizableObjectSystem::LockObject()
```

<a id="sym-517272"></a>

## UCustomizableObjectPrivate::ApplyStateForcedValuesToParameters

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1424 · prototype

```
void UCustomizableObjectPrivate::ApplyStateForcedValuesToParameters(FCustomizableObjectInstanceDescriptor & Descriptor)
```

[Разбор связанной реализации](symbols-0518.md#sym-517626)

Комментарий исходника

```
Modify the provided mutable parameters so that the forced values for the given customizable object state are applied.
```

<a id="sym-517273"></a>

## UCustomizableObjectPrivate::FindParameter

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1426 · prototype

```
int32 UCustomizableObjectPrivate::FindParameter(const FString & Name) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517603)

<a id="sym-517274"></a>

## UCustomizableObjectPrivate::FindParameterTyped

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1427 · prototype

```
int32 UCustomizableObjectPrivate::FindParameterTyped(const FString & Name,EMutableParameterType Type) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517604)

<a id="sym-517275"></a>

## UCustomizableObjectPrivate::GetParameterType

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1429 · prototype

```
EMutableParameterType UCustomizableObjectPrivate::GetParameterType(int32 ParamIndex) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517595)

<a id="sym-517276"></a>

## UCustomizableObjectPrivate::FindIntParameterValue

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1431 · prototype

```
int32 UCustomizableObjectPrivate::FindIntParameterValue(int32 ParamIndex,const FString & Value) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517605)

<a id="sym-517277"></a>

## UCustomizableObjectPrivate::GetStateName

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1433 · prototype

```
FString UCustomizableObjectPrivate::GetStateName(int32 StateIndex) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517570)

<a id="sym-517278"></a>

## UCustomizableObjectPrivate::PostCompile

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1436 · prototype

```
void UCustomizableObjectPrivate::PostCompile()
```

[Разбор связанной реализации](symbols-0518.md#sym-517573)

<a id="sym-517279"></a>

## UCustomizableObjectPrivate::GetPublic

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1439 · prototype

```
UCustomizableObject * UCustomizableObjectPrivate::GetPublic() const
```

[Разбор связанной реализации](symbols-0518.md#sym-517574)

<a id="sym-517280"></a>

## UCustomizableObjectPrivate::GetCompiledDataFileName

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1444 · prototype

```
FString UCustomizableObjectPrivate::GetCompiledDataFileName(const ITargetPlatform * InTargetPlatform=nullptr,bool bIsDiskStreamer=false) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517555)

Комментарий исходника

```
Compose file name.
```

<a id="sym-517281"></a>

## UCustomizableObjectPrivate::BuildDerivedDataKey

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1447 · prototype

```
TArray<uint8> UCustomizableObjectPrivate::BuildDerivedDataKey(FCompilationOptions Options)
```

[Разбор связанной реализации](symbols-0518.md#sym-517684)

Комментарий исходника

```
DDC helpers. BuildDerivedDataKey is expensive, try to cache it as much as possible.
```

<a id="sym-517282"></a>

## UCustomizableObjectPrivate::GetDerivedDataCacheKeyForOptions

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1448 · prototype

```
UE::DerivedData::FCacheKey UCustomizableObjectPrivate::GetDerivedDataCacheKeyForOptions(FCompilationOptions InOptions)
```

[Разбор связанной реализации](symbols-0518.md#sym-517686)

<a id="sym-517283"></a>

## UCustomizableObjectPrivate::LogMemory

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1451 · prototype

```
void UCustomizableObjectPrivate::LogMemory()
```

[Разбор связанной реализации](symbols-0518.md#sym-517691)

Комментарий исходника

```
Log data for debugging purposes
```

<a id="sym-517284"></a>

## UCustomizableObjectPrivate::UpdateParameterPropertiesFromModel

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1455 · prototype

```
void UCustomizableObjectPrivate::UpdateParameterPropertiesFromModel(const TSharedPtr<UE::Mutable::Private::FModel> & Model)
```

[Разбор связанной реализации](symbols-0518.md#sym-517598)

Комментарий исходника

```
Rebuild ParameterProperties from the current compiled model.
```

<a id="sym-517285"></a>

## UCustomizableObjectPrivate::AddUncompiledCOWarning

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1457 · prototype

```
void UCustomizableObjectPrivate::AddUncompiledCOWarning(const FString & AdditionalLoggingInfo)
```

[Разбор связанной реализации](symbols-0518.md#sym-517565)

<a id="sym-517286"></a>

## UCustomizableObjectPrivate::UpdateVersionId

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1461 · prototype

```
void UCustomizableObjectPrivate::UpdateVersionId()
```

[Разбор связанной реализации](symbols-0518.md#sym-517523)

Комментарий исходника

```
Create new GUID for this CO
```

<a id="sym-517287"></a>

## UCustomizableObjectPrivate::GetVersionId

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1463 · prototype

```
FGuid UCustomizableObjectPrivate::GetVersionId() const
```

[Разбор связанной реализации](symbols-0518.md#sym-517524)

<a id="sym-517288"></a>

## UCustomizableObjectPrivate::SaveEmbeddedData

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1465 · prototype

```
void UCustomizableObjectPrivate::SaveEmbeddedData(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0518.md#sym-517558)

<a id="sym-517289"></a>

## UCustomizableObjectPrivate::UpdateDataDistributionId

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1468 · prototype

```
void UCustomizableObjectPrivate::UpdateDataDistributionId()
```

[Разбор связанной реализации](symbols-0518.md#sym-517559)

Комментарий исходника

```
Regenerate the DataDistributionId. Used to keep the same cooked data distribution between builds.
```

<a id="sym-517290"></a>

## UCustomizableObjectPrivate::LoadModelResources

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1471 · prototype

```
bool UCustomizableObjectPrivate::LoadModelResources(FArchive & Ar,const ITargetPlatform * InTargetPlatform,bool bSkipEditorOnlyData=false)
```

[Разбор связанной реализации](symbols-0518.md#sym-517544)

Комментарий исходника

```
Generic Load methods to read compiled data
```

<a id="sym-517291"></a>

## UCustomizableObjectPrivate::LoadModelStreamableBulk

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1472 · prototype

```
void UCustomizableObjectPrivate::LoadModelStreamableBulk(FArchive & Ar,bool bIsCooking)
```

[Разбор связанной реализации](symbols-0518.md#sym-517545)

<a id="sym-517292"></a>

## UCustomizableObjectPrivate::LoadModel

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1473 · prototype

```
void UCustomizableObjectPrivate::LoadModel(FArchive & Ar,bool bIsCooking)
```

[Разбор связанной реализации](symbols-0518.md#sym-517546)

<a id="sym-517293"></a>

## UCustomizableObjectPrivate::LoadCompiledDataFromDisk

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1476 · prototype

```
void UCustomizableObjectPrivate::LoadCompiledDataFromDisk()
```

[Разбор связанной реализации](symbols-0518.md#sym-517550)

Комментарий исходника

```
Load compiled data for the running platform from disk, this is used to load Editor Compilations.
```

<a id="sym-517294"></a>

## UCustomizableObjectPrivate::TryLoadCompiledCookDataForPlatform

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1481 · prototype

```
bool UCustomizableObjectPrivate::TryLoadCompiledCookDataForPlatform(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-0518.md#sym-517532)

Комментарий исходника

```
Loads data previously compiled in BeginCacheForCookedPlatformData onto the UProperties in *this,
in preparation for saving the cooked package for *this or for a CustomizableObjectInstance using *this.
Returns whether the data was successfully loaded.
```

<a id="sym-517295"></a>

## UCustomizableObjectPrivate::LoadEmbeddedData

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1485 · prototype

```
void UCustomizableObjectPrivate::LoadEmbeddedData(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0518.md#sym-517560)

Комментарий исходника

```
Data that may be stored in the asset itself, only in packaged builds.
```

<a id="sym-517296"></a>

## UCustomizableObjectPrivate::TryUpdateIsChildObject

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1488 · prototype

```
bool UCustomizableObjectPrivate::TryUpdateIsChildObject()
```

[Разбор связанной реализации](symbols-0518.md#sym-517529)

Комментарий исходника

```
Compute bIsChildObject if currently possible to do so. Return whether it was computed.
```

<a id="sym-517297"></a>

## UCustomizableObjectPrivate::SetIsChildObject

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1490 · prototype

```
void UCustomizableObjectPrivate::SetIsChildObject(bool bIsChildObject)
```

[Разбор связанной реализации](symbols-0518.md#sym-517531)

<a id="sym-517298"></a>

## UCustomizableObjectPrivate::IsCompilationOutOfDate

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1494 · prototype

```
bool UCustomizableObjectPrivate::IsCompilationOutOfDate(bool bSkipIndirectReferences,TArray<FName> & OutOfDatePackages,TArray<FName> & AddedPackages,TArray<FName> & RemovedPackages,bool & bReleaseVersionDiff) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517657)

Комментарий исходника

```
See ICustomizableObjectEditorModule::IsCompilationOutOfDate.
```

<a id="sym-517299"></a>

## UCustomizableObjectPrivate::GetCustomizableObjectClassTags

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1497 · prototype

```
TArray<FString> & UCustomizableObjectPrivate::GetCustomizableObjectClassTags()
```

[Разбор связанной реализации](symbols-0518.md#sym-517658)

<a id="sym-517300"></a>

## UCustomizableObjectPrivate::GetPopulationClassTags

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1499 · prototype

```
TArray<FString> & UCustomizableObjectPrivate::GetPopulationClassTags()
```

[Разбор связанной реализации](symbols-0518.md#sym-517659)

<a id="sym-517301"></a>

## UCustomizableObjectPrivate::GetCustomizableObjectParametersTags

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1501 · prototype

```
TMap<FString,FParameterTags> & UCustomizableObjectPrivate::GetCustomizableObjectParametersTags()
```

[Разбор связанной реализации](symbols-0518.md#sym-517660)

<a id="sym-517302"></a>

## UCustomizableObjectPrivate::GetSource

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1504 · prototype

```
TObjectPtr<UEdGraph> & UCustomizableObjectPrivate::GetSource() const
```

[Разбор связанной реализации](symbols-0518.md#sym-517661)

<a id="sym-517303"></a>

## UCustomizableObjectPrivate::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1507 · prototype

```
void UCustomizableObjectPrivate::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0518.md#sym-517535)

<a id="sym-517304"></a>

## UCustomizableObjectPrivate::GetComponentName

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1509 · prototype

```
FName UCustomizableObjectPrivate::GetComponentName(UE::Mutable::Private::FComponentId ComponentId) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517578)

<a id="sym-517305"></a>

## UCustomizableObjectPrivate::GetMeshCompileType

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1512 · prototype

```
EMutableCompileMeshType UCustomizableObjectPrivate::GetMeshCompileType() const
```

[Разбор связанной реализации](symbols-0518.md#sym-517579)

<a id="sym-517306"></a>

## UCustomizableObjectPrivate::GetWorkingSet

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1514 · prototype

```
const TArray<TSoftObjectPtr<UCustomizableObject>> & UCustomizableObjectPrivate::GetWorkingSet() const
```

[Разбор связанной реализации](symbols-0518.md#sym-517580)

<a id="sym-517307"></a>

## UCustomizableObjectPrivate::IsTableMaterialsParentCheckDisabled

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1516 · prototype

```
bool UCustomizableObjectPrivate::IsTableMaterialsParentCheckDisabled() const
```

[Разбор связанной реализации](symbols-0518.md#sym-517581)

<a id="sym-517308"></a>

## UCustomizableObjectPrivate::IsRealTimeMorphTargetsEnabled

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1518 · prototype

```
bool UCustomizableObjectPrivate::IsRealTimeMorphTargetsEnabled() const
```

[Разбор связанной реализации](symbols-0518.md#sym-517582)

<a id="sym-517309"></a>

## UCustomizableObjectPrivate::Is16BitBoneWeightsEnabled

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1520 · prototype

```
bool UCustomizableObjectPrivate::Is16BitBoneWeightsEnabled() const
```

[Разбор связанной реализации](symbols-0518.md#sym-517583)

<a id="sym-517310"></a>

## UCustomizableObjectPrivate::IsAltSkinWeightProfilesEnabled

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1522 · prototype

```
bool UCustomizableObjectPrivate::IsAltSkinWeightProfilesEnabled() const
```

[Разбор связанной реализации](symbols-0518.md#sym-517584)

<a id="sym-517311"></a>

## UCustomizableObjectPrivate::IsPhysicsAssetMergeEnabled

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1524 · prototype

```
bool UCustomizableObjectPrivate::IsPhysicsAssetMergeEnabled() const
```

[Разбор связанной реализации](symbols-0518.md#sym-517585)

<a id="sym-517312"></a>

## UCustomizableObjectPrivate::ShouldUseLegacyLayouts

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1526 · prototype

```
bool UCustomizableObjectPrivate::ShouldUseLegacyLayouts() const
```

[Разбор связанной реализации](symbols-0518.md#sym-517586)

<a id="sym-517313"></a>

## UCustomizableObjectPrivate::IsEnabledAnimBpPhysicsAssetsManipulation

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1528 · prototype

```
bool UCustomizableObjectPrivate::IsEnabledAnimBpPhysicsAssetsManipulation() const
```

[Разбор связанной реализации](symbols-0518.md#sym-517587)

<a id="sym-517314"></a>

## UCustomizableObjectPrivate::GetIntParameterAvailableOption

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1531 · prototype

```
const FString & UCustomizableObjectPrivate::GetIntParameterAvailableOption(int32 ParamIndex,int32 K) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517588)

<a id="sym-517315"></a>

## UCustomizableObjectPrivate::GetEnumParameterNumValues

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1533 · prototype

```
int32 UCustomizableObjectPrivate::GetEnumParameterNumValues(int32 ParamIndex) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517589)

<a id="sym-517316"></a>

## UCustomizableObjectPrivate::FindIntParameterValueName

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1535 · prototype

```
FString UCustomizableObjectPrivate::FindIntParameterValueName(int32 ParamIndex,int32 ParamValue) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517590)

<a id="sym-517317"></a>

## UCustomizableObjectPrivate::FindState

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1537 · prototype

```
int32 UCustomizableObjectPrivate::FindState(const FString & Name) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517591)

<a id="sym-517318"></a>

## UCustomizableObjectPrivate::GetStateParameterIndex

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1539 · prototype

```
int32 UCustomizableObjectPrivate::GetStateParameterIndex(int32 StateIndex,int32 ParameterIndex) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517592)

<a id="sym-517319"></a>

## UCustomizableObjectPrivate::IsParameterMultidimensional

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1541 · prototype

```
bool UCustomizableObjectPrivate::IsParameterMultidimensional(const int32 & InParamIndex) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517625)

<a id="sym-517320"></a>

## GetDerivedDataValueIdForResource

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1628 · prototype

```
UE::DerivedData::FValueId GetDerivedDataValueIdForResource(UE::Mutable::Private::EStreamableDataType StreamableDataType,uint32 FileId,uint16 ResourceType,uint16 Flags)
```

[Разбор связанной реализации](symbols-0518.md#sym-517687)

Комментарий исходника

```
Returns the DDC ValueId of the file owning a streamable resource.
@ param StreamableDataType - UE level data type
@ param ResourceType - UE::Mutable::Private::EDataType
```

<a id="sym-517321"></a>

## GetCompiledDataFolderPath

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1631 · prototype

```
FString GetCompiledDataFolderPath()
```

[Разбор связанной реализации](symbols-0518.md#sym-517554)

Комментарий исходника

```
Compose folder name where the data is stored
```

<a id="sym-517322"></a>

## GetDataTypeExtension

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1632 · prototype

```
FString GetDataTypeExtension(UE::Mutable::Private::EStreamableDataType DataType)
```

[Разбор связанной реализации](symbols-0518.md#sym-517556)

<a id="sym-517323"></a>

## GetECustomizableObjectVersionEnumHash

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1634 · prototype

```
uint32 GetECustomizableObjectVersionEnumHash()
```

[Разбор связанной реализации](symbols-0518.md#sym-517552)

<a id="sym-517324"></a>

## LoadModelResources_Internal

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1636 · prototype

```
TObjectPtr<UModelResources> LoadModelResources_Internal(FArchive & Ar,const UCustomizableObject * Outer,const ITargetPlatform * InTargetPlatform,bool bSkipEditorOnlyData=false)
```

[Разбор связанной реализации](symbols-0518.md#sym-517547)

<a id="sym-517325"></a>

## LoadModelStreamableBulk_Internal

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1637 · prototype

```
const TSharedPtr<FModelStreamableBulkData> LoadModelStreamableBulk_Internal(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0518.md#sym-517548)

<a id="sym-517326"></a>

## LoadModel_Internal

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectPrivate.h, строка 1638 · prototype

```
const TSharedPtr<UE::Mutable::Private::FModel,ESPMode::ThreadSafe> LoadModel_Internal(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0518.md#sym-517549)

<a id="sym-517327"></a>

## ReconstructMorphTargetsFromMeshCompressedData

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectSystemPrivate.h, строка 67 · prototype

```
void ReconstructMorphTargetsFromMeshCompressedData(const UE::Mutable::Private::FMesh & Mesh,TArray<FMorphTargetLODModel> & OutMorphTargets,UE::Mutable::Private::EMorphUsageFlags UsageFilter)
```

[Разбор связанной реализации](symbols-0519.md#sym-518250)

Комментарий исходника

```
Reconstruct the final Morph Targets using the mesh compressed morphs.
@param Mesh Mesh containing the compressed data.
@param OutMorphTargets Resulting Morph Targets LOD models filtered by usage.
@param UsageFilter Usage filter applied to the OutMorphTargets.
```

<a id="sym-517328"></a>

## ReconstructMorphTargetsFromMeshCompressedData

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectSystemPrivate.h, строка 70 · prototype

```
void ReconstructMorphTargetsFromMeshCompressedData(const UE::Mutable::Private::FMesh & Mesh,TArray<FMorphTargetCompressedLODModel> & OutMorphTargets,UE::Mutable::Private::EMorphUsageFlags UsageFilter)
```

[Разбор связанной реализации](symbols-0519.md#sym-518249)

<a id="sym-517329"></a>

## FinishUpdateGlobal

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectSystemPrivate.h, строка 73 · prototype

```
void FinishUpdateGlobal(const TSharedRef<FUpdateContextPrivate> & Context)
```

[Разбор связанной реализации](symbols-0519.md#sym-518138)

Комментарий исходника

```
End a Customizable Object Instance Update. All code paths of an update have to end here.
```

<a id="sym-517330"></a>

## FInstanceUpdateData::FBone::operator ==

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectSystemPrivate.h, строка 172 · function

```
bool FInstanceUpdateData::FBone::operator ==(const FName & OtherBoneName) const
```

Результат определяет оператор == для левого операнда BoneName и правого операнда OtherBoneName.

AST · строки 172–172

```
172 Возвращает BoneName == OtherBoneName
```

<a id="sym-517331"></a>

## FInstanceUpdateData::Clear

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectSystemPrivate.h, строка 213 · function

```
void FInstanceUpdateData::Clear()
```

AST · строки 213–223

```
215 Вызывает LODs.Empty()
216 Вызывает Components.Empty()
217 Вызывает Surfaces.Empty()
218 Вызывает OverrideMaterials.Empty()
219 Вызывает OverlayMaterials.Empty()
220 Вызывает Materials.Empty()
221 Вызывает Images.Empty()
222 Вызывает RealTimeMorphTargets.Empty()
```

<a id="sym-517332"></a>

## FUpdateContextPrivate::Init

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectSystemPrivate.h, строка 233 · prototype

```
void FUpdateContextPrivate::Init(bool bUseCommitedDescriptor)
```

[Разбор связанной реализации](symbols-0519.md#sym-518116)

<a id="sym-517333"></a>

## FUpdateContextPrivate::GetCapturedDescriptor

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectSystemPrivate.h, строка 235 · prototype

```
const FCustomizableObjectInstanceDescriptor & FUpdateContextPrivate::GetCapturedDescriptor() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518121)

<a id="sym-517334"></a>

## FUpdateContextPrivate::GetCapturedDescriptorHash

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectSystemPrivate.h, строка 237 · prototype

```
const FDescriptorHash & FUpdateContextPrivate::GetCapturedDescriptorHash() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518122)

<a id="sym-517335"></a>

## FUpdateContextPrivate::MoveCommittedDescriptor

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectSystemPrivate.h, строка 239 · prototype

```
const FCustomizableObjectInstanceDescriptor && FUpdateContextPrivate::MoveCommittedDescriptor()
```

[Разбор связанной реализации](symbols-0519.md#sym-518123)

<a id="sym-517336"></a>

## UCustomizableObjectSystemPrivate::UpdateResourceStreaming

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectSystemPrivate.h, строка 473 · prototype

```
void UCustomizableObjectSystemPrivate::UpdateResourceStreaming(float DeltaTime,bool bProcessEverything=false)
```

[Разбор связанной реализации](symbols-0519.md#sym-518245)

Комментарий исходника

```
IStreamingManager interface
```

<a id="sym-517337"></a>

## UCustomizableObjectSystemPrivate::BlockTillAllRequestsFinished

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectSystemPrivate.h, строка 474 · prototype

```
int32 UCustomizableObjectSystemPrivate::BlockTillAllRequestsFinished(float TimeLimit=0.0f,bool bLogResults=false)
```

[Разбор связанной реализации](symbols-0519.md#sym-518246)

<a id="sym-517338"></a>

## UCustomizableObjectSystemPrivate::CancelForcedResources

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectSystemPrivate.h, строка 475 · function

```
void UCustomizableObjectSystemPrivate::CancelForcedResources()
```

AST · строки 475–475

```
475 Пустое тело функции.
```

<a id="sym-517339"></a>

## UCustomizableObjectSystemPrivate::AddLevel

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectSystemPrivate.h, строка 476 · function

```
void UCustomizableObjectSystemPrivate::AddLevel(ULevel * Level)
```

AST · строки 476–476

```
476 Пустое тело функции.
```

<a id="sym-517340"></a>

## UCustomizableObjectSystemPrivate::RemoveLevel

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectSystemPrivate.h, строка 477 · function

```
void UCustomizableObjectSystemPrivate::RemoveLevel(ULevel * Level)
```

AST · строки 477–477

```
477 Пустое тело функции.
```

<a id="sym-517341"></a>

## UCustomizableObjectSystemPrivate::NotifyLevelChange

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectSystemPrivate.h, строка 478 · function

```
void UCustomizableObjectSystemPrivate::NotifyLevelChange()
```

AST · строки 478–478

```
478 Пустое тело функции.
```

<a id="sym-517342"></a>

## UCustomizableObjectSystemPrivate::SetDisregardWorldResourcesForFrames

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectSystemPrivate.h, строка 479 · function

```
void UCustomizableObjectSystemPrivate::SetDisregardWorldResourcesForFrames(int32 NumFrames)
```

AST · строки 479–479

```
479 Пустое тело функции.
```

<a id="sym-517343"></a>

## UCustomizableObjectSystemPrivate::NotifyLevelOffset

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectSystemPrivate.h, строка 480 · function

```
void UCustomizableObjectSystemPrivate::NotifyLevelOffset(ULevel * Level,const FVector & Offset)
```

AST · строки 480–480

```
480 Пустое тело функции.
```

<a id="sym-517344"></a>

## UCustomizableObjectSystemPrivate::UpdateTick

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectSystemPrivate.h, строка 482 · prototype

```
void UCustomizableObjectSystemPrivate::UpdateTick(bool bBlocking)
```

[Разбор связанной реализации](symbols-0519.md#sym-518203)

<a id="sym-517345"></a>

## UCustomizableObjectSystemPrivate::MainTick

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectSystemPrivate.h, строка 484 · prototype

```
UE_API void UCustomizableObjectSystemPrivate::MainTick(bool bBlocking)
```

[Разбор связанной реализации](symbols-0519.md#sym-518204)

<a id="sym-517346"></a>

## UCustomizableObjectSystemPrivate::GetRemainingWork

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectSystemPrivate.h, строка 486 · prototype

```
UE_API int32 UCustomizableObjectSystemPrivate::GetRemainingWork() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518205)

<a id="sym-517347"></a>

## UCustomizableObjectSystemPrivate::GetPublic

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectSystemPrivate.h, строка 488 · prototype

```
UCustomizableObjectSystem * UCustomizableObjectSystemPrivate::GetPublic() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518136)

<a id="sym-517348"></a>

## UCustomizableObjectSystemPrivate::EnqueueUpdateSkeletalMesh

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectSystemPrivate.h, строка 490 · prototype

```
void UCustomizableObjectSystemPrivate::EnqueueUpdateSkeletalMesh(const TSharedRef<FUpdateContextPrivate> & Context)
```

[Разбор связанной реализации](symbols-0519.md#sym-518148)

<a id="sym-517349"></a>

## UCustomizableObjectSystemPrivate::OnMutableEnabledChanged

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectSystemPrivate.h, строка 499 · prototype

```
void UCustomizableObjectSystemPrivate::OnMutableEnabledChanged(IConsoleVariable * CVar=nullptr)
```

[Разбор связанной реализации](symbols-0519.md#sym-518238)

Комментарий исходника

```
Change the current status of Mutable. Enabling/Disabling core features.	
Disabling Mutable will turn off compilation, generation, and streaming and will remove the system ticker.
```

<a id="sym-517350"></a>

## UCustomizableObjectSystemPrivate::UpdateMemoryLimit

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectSystemPrivate.h, строка 502 · prototype

```
void UCustomizableObjectSystemPrivate::UpdateMemoryLimit()
```

[Разбор связанной реализации](symbols-0519.md#sym-518159)

Комментарий исходника

```
Update the last set amount of internal memory Mutable can use to build objects.
```

<a id="sym-517351"></a>

## UCustomizableObjectSystemPrivate::TryStartUpdate

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectSystemPrivate.h, строка 504 · prototype

```
bool UCustomizableObjectSystemPrivate::TryStartUpdate(const TSharedRef<FUpdateContextPrivate> & Context)
```

[Разбор связанной реализации](symbols-0519.md#sym-518239)

<a id="sym-517352"></a>

## UCustomizableObjectSystemPrivate::TryStartAutomaticUpdateForInstance

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectSystemPrivate.h, строка 505 · prototype

```
bool UCustomizableObjectSystemPrivate::TryStartAutomaticUpdateForInstance(UCustomizableObjectInstance & Instance)
```

[Разбор связанной реализации](symbols-0519.md#sym-518240)

<a id="sym-517353"></a>

## UCustomizableObjectSystemPrivate::StartUpdate

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectSystemPrivate.h, строка 508 · prototype

```
void UCustomizableObjectSystemPrivate::StartUpdate(const TSharedRef<FUpdateContextPrivate> & Context)
```

[Разбор связанной реализации](symbols-0519.md#sym-518241)

Комментарий исходника

```
Start the actual work of Update Skeletal Mesh process (Update Skeletal Mesh without the queue).
```

<a id="sym-517354"></a>

## UCustomizableObjectSystemPrivate::IsUpdating

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectSystemPrivate.h, строка 511 · prototype

```
bool UCustomizableObjectSystemPrivate::IsUpdating(const UCustomizableObjectInstance & Instance) const
```

[Разбор связанной реализации](symbols-0519.md#sym-518244)

Комментарий исходника

```
See UCustomizableObjectInstance::IsUpdating.
```

<a id="sym-517355"></a>

## UCustomizableObjectSystemPrivate::UpdateViewLocations

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectSystemPrivate.h, строка 524 · prototype

```
void UCustomizableObjectSystemPrivate::UpdateViewLocations()
```

[Разбор связанной реализации](symbols-0519.md#sym-518144)

Комментарий исходника

```
mutable.GenerateInstancesWithinRange = true
```

<a id="sym-517356"></a>

## UCustomizableObjectSystemPrivate::IsDiscardedByDistance

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectSystemPrivate.h, строка 525 · prototype

```
bool UCustomizableObjectSystemPrivate::IsDiscardedByDistance(const UCustomizableObjectInstance & Instance) const
```

[Разбор связанной реализации](symbols-0519.md#sym-518145)

<a id="sym-517357"></a>

## UCustomizableObjectSystemPrivate::DiscardInstance

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectSystemPrivate.h, строка 526 · prototype

```
void UCustomizableObjectSystemPrivate::DiscardInstance(UCustomizableObjectInstance & Instance)
```

[Разбор связанной реализации](symbols-0519.md#sym-518146)

<a id="sym-517358"></a>

## UCustomizableObjectSystemPrivate::GetCustomizableObjectInstances

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectSystemPrivate.h, строка 558 · function

```
const TArray<UCustomizableObjectInstance * > & UCustomizableObjectSystemPrivate::GetCustomizableObjectInstances()
```

Границы Ctags · строки 558–561

```
560 Возвращает CustomizableObjectInstances
```

<a id="sym-517359"></a>

## UCustomizableObjectSystemPrivate::RegisterCustomizableObjectInstance

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectSystemPrivate.h, строка 562 · prototype

```
void UCustomizableObjectSystemPrivate::RegisterCustomizableObjectInstance(UCustomizableObjectInstance & Obj)
```

[Разбор связанной реализации](symbols-0519.md#sym-518207)

<a id="sym-517360"></a>

## UCustomizableObjectSystemPrivate::UnregisterCustomizableObjectInstance

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectSystemPrivate.h, строка 563 · prototype

```
void UCustomizableObjectSystemPrivate::UnregisterCustomizableObjectInstance(UCustomizableObjectInstance & Obj)
```

[Разбор связанной реализации](symbols-0519.md#sym-518208)

<a id="sym-517361"></a>

## UCustomizableObjectSystemPrivate::RegisterInstanceToGeneratedList

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectSystemPrivate.h, строка 566 · prototype

```
void UCustomizableObjectSystemPrivate::RegisterInstanceToGeneratedList(UCustomizableObjectInstance & Obj)
```

[Разбор связанной реализации](symbols-0519.md#sym-518210)

<a id="sym-517362"></a>

## UCustomizableObjectSystemPrivate::UnregisterInstancefromGeneratedList

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectSystemPrivate.h, строка 567 · prototype

```
void UCustomizableObjectSystemPrivate::UnregisterInstancefromGeneratedList(UCustomizableObjectInstance & Obj)
```

[Разбор связанной реализации](symbols-0519.md#sym-518211)

<a id="sym-517363"></a>

## UCustomizableObjectSystemPrivate::RegisterInstanceToAutomaticUpdateList

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectSystemPrivate.h, строка 568 · prototype

```
void UCustomizableObjectSystemPrivate::RegisterInstanceToAutomaticUpdateList(UCustomizableObjectInstance & Obj)
```

[Разбор связанной реализации](symbols-0519.md#sym-518212)

<a id="sym-517364"></a>

## UCustomizableObjectSystemPrivate::UnregisterInstanceFromAutomaticUpdateList

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectSystemPrivate.h, строка 569 · prototype

```
void UCustomizableObjectSystemPrivate::UnregisterInstanceFromAutomaticUpdateList(UCustomizableObjectInstance & Obj)
```

[Разбор связанной реализации](symbols-0519.md#sym-518213)

<a id="sym-517365"></a>

## UCustomizableObjectSystemPrivate::TickDiscardInstances

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectSystemPrivate.h, строка 571 · prototype

```
void UCustomizableObjectSystemPrivate::TickDiscardInstances()
```

[Разбор связанной реализации](symbols-0519.md#sym-518215)

<a id="sym-517366"></a>

## UCustomizableObjectSystemPrivate::TickAutomaticUpdateInstances

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectSystemPrivate.h, строка 572 · prototype

```
void UCustomizableObjectSystemPrivate::TickAutomaticUpdateInstances()
```

[Разбор связанной реализации](symbols-0519.md#sym-518216)

<a id="sym-517367"></a>

## UCustomizableObjectSystemPrivate::RegisterInstanceToPendinSetReferenceSkeletalMeshList

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectSystemPrivate.h, строка 574 · prototype

```
void UCustomizableObjectSystemPrivate::RegisterInstanceToPendinSetReferenceSkeletalMeshList(UCustomizableObjectInstance & Obj)
```

[Разбор связанной реализации](symbols-0519.md#sym-518209)

<a id="sym-517368"></a>

## UCustomizableObjectSystemPrivate::TickPendingSetReferenceSkeletalMesh

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectSystemPrivate.h, строка 575 · prototype

```
void UCustomizableObjectSystemPrivate::TickPendingSetReferenceSkeletalMesh()
```

[Разбор связанной реализации](symbols-0519.md#sym-518214)

<a id="sym-517369"></a>

## UCustomizableObjectSystemPrivate::IsUsingBenchmarkingSettings

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectSystemPrivate.h, строка 582 · prototype

```
bool UCustomizableObjectSystemPrivate::IsUsingBenchmarkingSettings()
```

[Разбор связанной реализации](symbols-0519.md#sym-518217)

Комментарий исходника

```
Get to know if the settings used by the mutable syustem are optimzed for benchmarking operations or not
@return true if using benchmarking optimized settings, false otherwise.
```

<a id="sym-517370"></a>

## UCustomizableObjectSystemPrivate::SetUsageOfBenchmarkingSettings

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectSystemPrivate.h, строка 588 · prototype

```
void UCustomizableObjectSystemPrivate::SetUsageOfBenchmarkingSettings(bool bUseBenchmarkingOptimizedSettings)
```

[Разбор связанной реализации](symbols-0519.md#sym-518218)

Комментарий исходника

```
Enable or disable the usage of benchmarking optimized settings
@param bUseBenchmarkingOptimizedSettings True to enable the usage of benchmarking settings, false to disable it.
```

<a id="sym-517371"></a>

## UCustomizableObjectSystemPrivate::LogUpdateMessage

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectSystemPrivate.h, строка 590 · prototype

```
void UCustomizableObjectSystemPrivate::LogUpdateMessage(const FString & Message,ELogVerbosity::Type Verbosity,UCustomizableObjectInstance * Instance,bool bClearMessageList=false)
```

[Разбор связанной реализации](symbols-0519.md#sym-518247)

<a id="sym-517372"></a>

## MutableCreateImagePlatformData

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectSystemPrivate.h, строка 609 · prototype

```
TUniquePtr<FTexturePlatformData> MutableCreateImagePlatformData(UE::Mutable::Private::TManagedPtr<const UE::Mutable::Private::FImage> MutableImage,int32 OnlyLOD,uint16 FullSizeX,uint16 FullSizeY)
```

[Разбор связанной реализации](symbols-0518.md#sym-517857)

Комментарий исходника

```
Set OnlyLOD to -1 to generate all mips
```

<a id="sym-517373"></a>

## IsStreamingEnabled

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectSystemPrivate.h, строка 613 · prototype

```
bool IsStreamingEnabled(const UCustomizableObject & Object,int32 State)
```

Комментарий исходника

```
Return true if Streaming is enabled for the given Object.
```

<a id="sym-517374"></a>

## ToObject

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectSystemPrivate.h, строка 617 · function

```
Type * ToObject(const FString & Parameter)
```

AST · строки 617–620

```
619 Возвращает Cast<Type>(FSoftObjectPath::ConstructFromStringPath(Parameter).TryLoad())
```

<a id="sym-517375"></a>

## ToObject

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableObjectSystemPrivate.h, строка 622 · function

```
Type * ToObject(const FName & Parameter)
```

AST · строки 622–625

```
624 Возвращает ToObject<Type>(Parameter.ToString())
```

<a id="sym-517376"></a>

## UCustomizableSkeletalComponentPrivate::UCustomizableSkeletalComponentPrivate

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableSkeletalComponentPrivate.h, строка 17 · prototype

```
UE_API UCustomizableSkeletalComponentPrivate::UCustomizableSkeletalComponentPrivate()
```

[Разбор связанной реализации](symbols-0519.md#sym-518258)

<a id="sym-517377"></a>

## UCustomizableSkeletalMeshActorPrivate::GetPublic

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableSkeletalMeshActorPrivate.h, строка 25 · prototype

```
UE_API ACustomizableSkeletalMeshActor * UCustomizableSkeletalMeshActorPrivate::GetPublic()
```

[Разбор связанной реализации](symbols-0519.md#sym-518280)

<a id="sym-517378"></a>

## UCustomizableSkeletalMeshActorPrivate::Init

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableSkeletalMeshActorPrivate.h, строка 27 · prototype

```
UE_API void UCustomizableSkeletalMeshActorPrivate::Init(UCustomizableObjectInstance * Instance)
```

[Разбор связанной реализации](symbols-0519.md#sym-518274)

<a id="sym-517379"></a>

## UCustomizableSkeletalMeshActorPrivate::GetComponents

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/CustomizableSkeletalMeshActorPrivate.h, строка 29 · prototype

```
UE_API TArray<TObjectPtr<UCustomizableSkeletalComponent>> & UCustomizableSkeletalMeshActorPrivate::GetComponents()
```

[Разбор связанной реализации](symbols-0519.md#sym-518281)

<a id="sym-517380"></a>

## FDescriptorHash::FDescriptorHash

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/DescriptorHash.h, строка 15 · prototype

```
FDescriptorHash::FDescriptorHash()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-517381"></a>

## FDescriptorHash::FDescriptorHash

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/DescriptorHash.h, строка 17 · prototype

```
UE_API FDescriptorHash::FDescriptorHash(const FCustomizableObjectInstanceDescriptor & Descriptor)
```

[Разбор связанной реализации](symbols-0519.md#sym-518282)

<a id="sym-517382"></a>

## FDescriptorHash::operator ==

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/DescriptorHash.h, строка 20 · prototype

```
UE_API bool FDescriptorHash::operator ==(const FDescriptorHash & Other) const
```

Явное объявление · строки 20–20

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-517383"></a>

## FDescriptorHash::ToString

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/DescriptorHash.h, строка 22 · prototype

```
UE_API FString FDescriptorHash::ToString() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518283)

<a id="sym-517384"></a>

## FMutableTaskGraph::FGameThreadTask::AreDependenciesComplete

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/FMutableTaskGraph.h, строка 52 · prototype

```
bool FMutableTaskGraph::FGameThreadTask::AreDependenciesComplete() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518291)

Комментарий исходника

```
Check if all the dependencies of this task have been completed.
```

<a id="sym-517385"></a>

## FMutableTaskGraph::~FMutableTaskGraph

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/FMutableTaskGraph.h, строка 56 · prototype

```
FMutableTaskGraph::~FMutableTaskGraph()
```

[Разбор связанной реализации](symbols-0519.md#sym-518292)

<a id="sym-517386"></a>

## FMutableTaskGraph::AddGameThreadTask

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/FMutableTaskGraph.h, строка 58 · prototype

```
void FMutableTaskGraph::AddGameThreadTask(const TCHAR * DebugName,TUniqueFunction<void (float)> && TaskBody,const TArray<UE::Tasks::FTask> & Prerequisites={})
```

[Разбор связанной реализации](symbols-0519.md#sym-518293)

<a id="sym-517387"></a>

## FMutableTaskGraph::AddMutableThreadTask

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/FMutableTaskGraph.h, строка 61 · prototype

```
UE::Tasks::FTask FMutableTaskGraph::AddMutableThreadTask(const TCHAR * DebugName,TUniqueFunction<void ()> && TaskBody,const TArray<UE::Tasks::FTask> & Prerequisites={})
```

[Разбор связанной реализации](symbols-0519.md#sym-518294)

Комментарий исходника

```
Create and launch a task on the Mutable Thread with Normal priority.
```

<a id="sym-517388"></a>

## FMutableTaskGraph::AddGenerationTask

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/FMutableTaskGraph.h, строка 63 · prototype

```
UE::Tasks::FTask FMutableTaskGraph::AddGenerationTask(const TCHAR * DebugName,TUniqueFunction<void ()> && TaskBody,const TArray<UE::Tasks::FTask> & Prerequisites={})
```

[Разбор связанной реализации](symbols-0519.md#sym-518295)

<a id="sym-517389"></a>

## FMutableTaskGraph::AddImageStreamingTask

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/FMutableTaskGraph.h, строка 65 · prototype

```
UE::Tasks::FTask FMutableTaskGraph::AddImageStreamingTask(const TCHAR * DebugName,TUniqueFunction<void ()> && TaskBody,const TArray<UE::Tasks::FTask> & Prerequisites={})
```

[Разбор связанной реализации](symbols-0519.md#sym-518296)

<a id="sym-517390"></a>

## FMutableTaskGraph::AddMeshStreamingTask

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/FMutableTaskGraph.h, строка 67 · prototype

```
UE::Tasks::FTask FMutableTaskGraph::AddMeshStreamingTask(const TCHAR * DebugName,TUniqueFunction<void ()> && TaskBody,const TArray<UE::Tasks::FTask> & Prerequisites={})
```

[Разбор связанной реализации](symbols-0519.md#sym-518297)

<a id="sym-517391"></a>

## FMutableTaskGraph::AddMutableThreadTaskLowPriority

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/FMutableTaskGraph.h, строка 70 · prototype

```
uint32 FMutableTaskGraph::AddMutableThreadTaskLowPriority(const TCHAR * DebugName,TFunction<void ()> && TaskBody)
```

[Разбор связанной реализации](symbols-0519.md#sym-518298)

Комментарий исходника

```
Create and launch a task on the Mutable Thread with Low priority.
```

<a id="sym-517392"></a>

## FMutableTaskGraph::CancelMutableThreadTaskLowPriority

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/FMutableTaskGraph.h, строка 75 · prototype

```
bool FMutableTaskGraph::CancelMutableThreadTaskLowPriority(uint32 Id)
```

[Разбор связанной реализации](symbols-0519.md#sym-518299)

Комментарий исходника

```
Cancel, if not already launched, a Mutable Thread with Low priority. 
Return true if the task has been canceled before launching it.
Return false if not found or running.
```

<a id="sym-517393"></a>

## FMutableTaskGraph::WaitForMutableTasks

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/FMutableTaskGraph.h, строка 78 · prototype

```
void FMutableTaskGraph::WaitForMutableTasks()
```

[Разбор связанной реализации](symbols-0519.md#sym-518300)

Комментарий исходника

```
Wait for all Mutable Thread tasks.
```

<a id="sym-517394"></a>

## FMutableTaskGraph::WaitForLaunchedLowPriorityTask

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/FMutableTaskGraph.h, строка 81 · prototype

```
void FMutableTaskGraph::WaitForLaunchedLowPriorityTask(uint32 TaskID)
```

[Разбор связанной реализации](symbols-0519.md#sym-518301)

Комментарий исходника

```
Wait for the launched low-priority task if it matches the TaskID.
```

<a id="sym-517395"></a>

## FMutableTaskGraph::AllowLaunchingMutableTaskLowPriority

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/FMutableTaskGraph.h, строка 85 · prototype

```
void FMutableTaskGraph::AllowLaunchingMutableTaskLowPriority(bool bAllow,bool bFromMutableTask)
```

[Разбор связанной реализации](symbols-0519.md#sym-518308)

Комментарий исходника

```
Allow or disallow launching Mutable Tasks with Low priority.
@param bFromMutableTask true if called from a Mutable Task.
```

<a id="sym-517396"></a>

## FMutableTaskGraph::Tick

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/FMutableTaskGraph.h, строка 88 · prototype

```
void FMutableTaskGraph::Tick()
```

[Разбор связанной реализации](symbols-0519.md#sym-518310)

Комментарий исходника

```
Returns the number of remaining tasks.
```

<a id="sym-517397"></a>

## FMutableTaskGraph::GetRemainingWork

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/FMutableTaskGraph.h, строка 90 · prototype

```
int32 FMutableTaskGraph::GetRemainingWork() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518311)

<a id="sym-517398"></a>

## FMutableTaskGraph::TryLaunchMutableTaskLowPriority

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/FMutableTaskGraph.h, строка 97 · prototype

```
void FMutableTaskGraph::TryLaunchMutableTaskLowPriority(bool bFromMutableTask)
```

[Разбор связанной реализации](symbols-0519.md#sym-518302)

Комментарий исходника

```
A Mutable Task Low Priority will only be launched if:
- No other low priority task is running.
- Is allowed to launch low priority tasks.

@param bFromMutableTask true if called from a Mutable Task.
```

<a id="sym-517399"></a>

## FMutableTaskGraph::TryLaunchGameThreadTask

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/FMutableTaskGraph.h, строка 99 · prototype

```
void FMutableTaskGraph::TryLaunchGameThreadTask()
```

[Разбор связанной реализации](symbols-0519.md#sym-518309)

<a id="sym-517400"></a>

## FMutableTaskGraph::IsTaskCompleted

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/FMutableTaskGraph.h, строка 102 · prototype

```
bool FMutableTaskGraph::IsTaskCompleted(const UE::Tasks::FTask & Task) const
```

[Разбор связанной реализации](symbols-0519.md#sym-518307)

Комментарий исходника

```
Return true if the task is completed (or is no longer valid).
```

<a id="sym-517401"></a>

## ICustomizableObjectEditorModule::Get

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/ICustomizableObjectEditorModule.h, строка 42 · function

```
ICustomizableObjectEditorModule * ICustomizableObjectEditorModule::Get()
```

AST · строки 42–49

```
44 Ветка препроцессора — #if WITH_EDITOR
45   Возвращает FModuleManager::LoadModulePtr<ICustomizableObjectEditorModule>(MODULE_NAME_COE)
46   Ветка препроцессора — #else
47     Возвращает nullptr
```

<a id="sym-517402"></a>

## ICustomizableObjectEditorModule::GetChecked

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/ICustomizableObjectEditorModule.h, строка 51 · function

```
ICustomizableObjectEditorModule & ICustomizableObjectEditorModule::GetChecked()
```

Границы Ctags · строки 51–57

```
53 Ветка препроцессора — #if !WITH_EDITOR
54   Вызывает check(false)
56 Возвращает FModuleManager::LoadModuleChecked<ICustomizableObjectEditorModule>(MODULE_NAME_COE)
```

<a id="sym-517403"></a>

## ICustomizableObjectEditorModule::GetCustomizableObjectEditorToolBarExtensibilityManager

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/ICustomizableObjectEditorModule.h, строка 59 · function

```
TSharedPtr<FExtensibilityManager> ICustomizableObjectEditorModule::GetCustomizableObjectEditorToolBarExtensibilityManager()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 59–59

```
59 Возвращает nullptr
```

<a id="sym-517404"></a>

## ICustomizableObjectEditorModule::GetCustomizableObjectEditorMenuExtensibilityManager

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/ICustomizableObjectEditorModule.h, строка 60 · function

```
TSharedPtr<FExtensibilityManager> ICustomizableObjectEditorModule::GetCustomizableObjectEditorMenuExtensibilityManager()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 60–60

```
60 Возвращает nullptr
```

<a id="sym-517405"></a>

## ICustomizableObjectEditorModule::GetLogger

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/ICustomizableObjectEditorModule.h, строка 63 · prototype

```
FCustomizableObjectEditorLogger & ICustomizableObjectEditorModule::GetLogger()
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-517406"></a>

## ICustomizableObjectEditorModule::IsCompilationOutOfDate

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/ICustomizableObjectEditorModule.h, строка 73 · prototype

```
bool ICustomizableObjectEditorModule::IsCompilationOutOfDate(const UCustomizableObject & Object,bool bSkipIndirectReferences,TArray<FName> & OutOfDatePackages,TArray<FName> & AddedPackages,TArray<FName> & RemovedPackages,bool & bReleaseVersionDiff) const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-517407"></a>

## ICustomizableObjectEditorModule::OnUpstreamCOsLoadedFixup

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/ICustomizableObjectEditorModule.h, строка 78 · prototype

```
void ICustomizableObjectEditorModule::OnUpstreamCOsLoadedFixup(UCustomizableObject * Object,int32 CustomizableObjectCustomVersion) const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-517408"></a>

## ICustomizableObjectEditorModule::IsCompilationOutOfDate

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/ICustomizableObjectEditorModule.h, строка 84 · prototype

```
void ICustomizableObjectEditorModule::IsCompilationOutOfDate(const UCustomizableObject & Object,bool bSkipIndirectReferences,float MaxTime,const IsCompilationOutOfDateCallback & Callback) const
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-517409"></a>

## ICustomizableObjectEditorModule::IsRootObject

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/ICustomizableObjectEditorModule.h, строка 87 · prototype

```
bool ICustomizableObjectEditorModule::IsRootObject(const UCustomizableObject & Object) const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-517410"></a>

## ICustomizableObjectEditorModule::GetCurrentReleaseVersionForObject

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/ICustomizableObjectEditorModule.h, строка 91 · prototype

```
FString ICustomizableObjectEditorModule::GetCurrentReleaseVersionForObject(const UCustomizableObject & Object) const
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-517411"></a>

## ICustomizableObjectEditorModule::GetRootObject

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/ICustomizableObjectEditorModule.h, строка 94 · prototype

```
UCustomizableObject * ICustomizableObjectEditorModule::GetRootObject(UCustomizableObject * ChildObject) const
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-517412"></a>

## ICustomizableObjectEditorModule::GetRootObject

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/ICustomizableObjectEditorModule.h, строка 97 · prototype

```
const UCustomizableObject * ICustomizableObjectEditorModule::GetRootObject(const UCustomizableObject * ChildObject) const
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-517413"></a>

## ICustomizableObjectEditorModule::GetAllObjectsInGraph

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/ICustomizableObjectEditorModule.h, строка 99 · prototype

```
void ICustomizableObjectEditorModule::GetAllObjectsInGraph(UCustomizableObject *,TSet<UCustomizableObject * > & OutRelated) const
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-517414"></a>

## ICustomizableObjectEditorModule::BakeCustomizableObjectInstance

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/ICustomizableObjectEditorModule.h, строка 106 · prototype

```
void ICustomizableObjectEditorModule::BakeCustomizableObjectInstance(UCustomizableObjectInstance * InTargetInstance,const FBakingConfiguration & InBakingConfig)
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-517415"></a>

## ICustomizableObjectEditorModule::EvictSkeletalMeshThumbnailScene

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/ICustomizableObjectEditorModule.h, строка 109 · prototype

```
void ICustomizableObjectEditorModule::EvictSkeletalMeshThumbnailScene(USkeletalMesh * InSkeletalMesh) const
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-517416"></a>

## ICustomizableObjectEditorModule::CompileCustomizableObject

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/ICustomizableObjectEditorModule.h, строка 113 · prototype

```
void ICustomizableObjectEditorModule::CompileCustomizableObject(UCustomizableObject & Object,const FCompileParams * Params,bool bSilent,bool bForce)
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-517417"></a>

## ICustomizableObjectEditorModule::Tick

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/ICustomizableObjectEditorModule.h, строка 115 · prototype

```
void ICustomizableObjectEditorModule::Tick(bool bBlocking)
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-517418"></a>

## ICustomizableObjectEditorModule::GetRemainingWork

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/ICustomizableObjectEditorModule.h, строка 117 · prototype

```
int32 ICustomizableObjectEditorModule::GetRemainingWork() const
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-517419"></a>

## ICustomizableObjectEditorModule::CancelCompileRequests

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/ICustomizableObjectEditorModule.h, строка 120 · prototype

```
void ICustomizableObjectEditorModule::CancelCompileRequests()
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-517420"></a>

## ICustomizableObjectEditorModule::GetNumCompileRequests

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/ICustomizableObjectEditorModule.h, строка 123 · prototype

```
int32 ICustomizableObjectEditorModule::GetNumCompileRequests()
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-517421"></a>

## ICustomizableObjectEditorModule::GetReferenceSkeletalMesh

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/ICustomizableObjectEditorModule.h, строка 125 · prototype

```
USkeletalMesh * ICustomizableObjectEditorModule::GetReferenceSkeletalMesh(const UCustomizableObject & Object,const FName & Component) const
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-517422"></a>

## ICustomizableObjectEditorModule::GetParticipatingObjects

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/ICustomizableObjectEditorModule.h, строка 128 · prototype

```
TMap<FName,FGuid> ICustomizableObjectEditorModule::GetParticipatingObjects(const UCustomizableObject * Object,const FCompilationOptions * Options=nullptr) const
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-517423"></a>

## ICustomizableObjectEditorModule::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/ICustomizableObjectEditorModule.h, строка 130 · prototype

```
void ICustomizableObjectEditorModule::BackwardsCompatibleFixup(UEdGraph & Graph,int32 CustomizableObjectCustomVersion)
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-517424"></a>

## ICustomizableObjectEditorModule::PostBackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/ICustomizableObjectEditorModule.h, строка 132 · prototype

```
void ICustomizableObjectEditorModule::PostBackwardsCompatibleFixup(UEdGraph & Graph)
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-517425"></a>

## ICustomizableObjectEditorModule::IsCompiling

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/ICustomizableObjectEditorModule.h, строка 134 · prototype

```
bool ICustomizableObjectEditorModule::IsCompiling(const UCustomizableObject & Object) const
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-517426"></a>

## ICustomizableObjectEditorModule::BeginCacheForCookedPlatformData

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/ICustomizableObjectEditorModule.h, строка 136 · prototype

```
void ICustomizableObjectEditorModule::BeginCacheForCookedPlatformData(UCustomizableObject & Object,const ITargetPlatform * TargetPlatform)
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-517427"></a>

## ICustomizableObjectEditorModule::IsCachedCookedPlatformDataLoaded

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/ICustomizableObjectEditorModule.h, строка 138 · prototype

```
bool ICustomizableObjectEditorModule::IsCachedCookedPlatformDataLoaded(UCustomizableObject & Object,const ITargetPlatform * TargetPlatform)
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-517428"></a>

## ICustomizableObjectEditorModule::AddPendingLoad

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/ICustomizableObjectEditorModule.h, строка 142 · prototype

```
void ICustomizableObjectEditorModule::AddPendingLoad(UCustomizableObject * Object)
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-517429"></a>

## ICustomizableObjectEditorModule::RegisterExternalOperation

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/ICustomizableObjectEditorModule.h, строка 144 · prototype

```
void ICustomizableObjectEditorModule::RegisterExternalOperation(const UScriptStruct * Operation)
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-517430"></a>

## ICustomizableObjectEditorModule::UnregisterExternalOperation

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/ICustomizableObjectEditorModule.h, строка 146 · prototype

```
void ICustomizableObjectEditorModule::UnregisterExternalOperation(const UScriptStruct * Operation)
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-517431"></a>

## ICustomizableObjectModulePrivate::Get

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/ICustomizableObjectModulePrivate.h, строка 18 · function

```
ICustomizableObjectModulePrivate & ICustomizableObjectModulePrivate::Get()
```

Границы Ctags · строки 18–21

```
20 Возвращает FModuleManager::LoadModuleChecked<ICustomizableObjectModulePrivate>("CustomizableObject")
```

<a id="sym-517432"></a>

## ICustomizableObjectModulePrivate::GetRegisteredExternalOperations

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/ICustomizableObjectModulePrivate.h, строка 23 · prototype

```
TSet<TStrongObjectPtr<const UScriptStruct>> ICustomizableObjectModulePrivate::GetRegisteredExternalOperations() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-517433"></a>

## UE::Mutable::Private::LoadObject

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/LoadUtils.h, строка 16 · prototype

```
UObject * UE::Mutable::Private::LoadObject(const FAssetData & DataAsset)
```

[Разбор связанной реализации](symbols-0519.md#sym-518312)

<a id="sym-517434"></a>

## UE::Mutable::Private::LoadObject

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/LoadUtils.h, строка 19 · prototype

```
UObject * UE::Mutable::Private::LoadObject(const FSoftObjectPath & Path)
```

[Разбор связанной реализации](symbols-0519.md#sym-518313)

<a id="sym-517435"></a>

## UE::Mutable::Private::LoadObject

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/LoadUtils.h, строка 22 · prototype

```
UObject * UE::Mutable::Private::LoadObject(const FSoftObjectPtr & SoftObject)
```

[Разбор связанной реализации](symbols-0519.md#sym-518314)

<a id="sym-517436"></a>

## UE::Mutable::Private::LoadObject

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/LoadUtils.h, строка 26 · function

```
T * UE::Mutable::Private::LoadObject(UObject * Outer,const TCHAR * Name,const TCHAR * Filename=nullptr,uint32 LoadFlags=LOAD_None,UPackageMap * Sandbox=nullptr,const FLinkerInstancingContext * InstancingContext=nullptr)
```

AST · строки 26–32

```
28 Ветка препроцессора — #if WITH_EDITOR
29   Объявляет — FCookLoadScope CookLoadScope(ECookLoadType::EditorOnly);
31 Возвращает ::LoadObject<T>(Outer, Name, Filename, LoadFlags, Sandbox, InstancingContext)
```

<a id="sym-517437"></a>

## UE::Mutable::Private::LoadObject

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/LoadUtils.h, строка 36 · function

```
T * UE::Mutable::Private::LoadObject(const TSoftObjectPtr<T> & SoftObject)
```

AST · строки 36–43

```
38 Ветка препроцессора — #if WITH_EDITOR
39   Объявляет — FCookLoadScope CookLoadScope(ECookLoadType::EditorOnly);
42 Возвращает SoftObject.LoadSynchronous()
```

<a id="sym-517438"></a>

## UE::Mutable::Private::LoadClass

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/LoadUtils.h, строка 47 · function

```
UClass * UE::Mutable::Private::LoadClass(const FSoftClassPath & Path)
```

AST · строки 47–54

```
49 Ветка препроцессора — #if WITH_EDITOR
50   Объявляет — FCookLoadScope CookLoadScope(ECookLoadType::EditorOnly);
53 Возвращает Path.TryLoadClass<T>()
```

<a id="sym-517439"></a>

## UE::Mutable::Private::LoadClass

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/LoadUtils.h, строка 58 · function

```
UClass * UE::Mutable::Private::LoadClass(const TSoftClassPtr<T> & SoftClass)
```

AST · строки 58–65

```
60 Ветка препроцессора — #if WITH_EDITOR
61   Объявляет — FCookLoadScope CookLoadScope(ECookLoadType::EditorOnly);
64 Возвращает SoftClass.LoadSynchronous()
```

<a id="sym-517440"></a>

## FLogBenchmarkUtil::~FLogBenchmarkUtil

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/LogBenchmarkUtil.h, строка 139 · prototype

```
FLogBenchmarkUtil::~FLogBenchmarkUtil()
```

[Разбор связанной реализации](symbols-0519.md#sym-518317)

<a id="sym-517441"></a>

## FLogBenchmarkUtil::SetBenchmarkReportingStateOverride

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/LogBenchmarkUtil.h, строка 146 · prototype

```
void FLogBenchmarkUtil::SetBenchmarkReportingStateOverride(bool bIsEnabled)
```

[Разбор связанной реализации](symbols-0519.md#sym-518323)

Комментарий исходника

```
Enables or disables the benchmarking system from code. Usefull for enabling the benchmarking without having to mess
with CVarEnableBenchmark
@param bIsEnabled True to enable, false to disable and let CVarEnableBenchmark decide .
```

<a id="sym-517442"></a>

## FLogBenchmarkUtil::IsBenchmarkingReportingEnabled

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/LogBenchmarkUtil.h, строка 152 · prototype

```
bool FLogBenchmarkUtil::IsBenchmarkingReportingEnabled()
```

[Разбор связанной реализации](symbols-0519.md#sym-518324)

Комментарий исходника

```
Get to know if the benchmarking is active or not
@return True if the CVarEnableBenchmark CVar or the override are set to true, false otherwise
```

<a id="sym-517443"></a>

## FLogBenchmarkUtil::GetInstancesStats

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/LogBenchmarkUtil.h, строка 155 · prototype

```
void FLogBenchmarkUtil::GetInstancesStats(int32 & OutNumInstances,int32 & OutNumBuiltInstances,int32 & OutNumAllocatedSkeletalMeshes) const
```

[Разбор связанной реализации](symbols-0519.md#sym-518318)

Комментарий исходника

```
Get stats.
```

<a id="sym-517444"></a>

## FLogBenchmarkUtil::AddTexture

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/LogBenchmarkUtil.h, строка 158 · prototype

```
void FLogBenchmarkUtil::AddTexture(UTexture2D & Texture)
```

[Разбор связанной реализации](symbols-0519.md#sym-518319)

Комментарий исходника

```
Add Mutable created Texture to track.
```

<a id="sym-517445"></a>

## FLogBenchmarkUtil::UpdateStats

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/LogBenchmarkUtil.h, строка 161 · prototype

```
void FLogBenchmarkUtil::UpdateStats()
```

[Разбор связанной реализации](symbols-0519.md#sym-518320)

Комментарий исходника

```
Update stats which can only be updated on the tick.
```

<a id="sym-517446"></a>

## FLogBenchmarkUtil::FinishUpdateMesh

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/LogBenchmarkUtil.h, строка 164 · prototype

```
void FLogBenchmarkUtil::FinishUpdateMesh(const TSharedRef<FUpdateContextPrivate> & Context)
```

[Разбор связанной реализации](symbols-0519.md#sym-518321)

Комментарий исходника

```
Gathers update stats when it has finished.
```

<a id="sym-517447"></a>

## FLogBenchmarkUtil::FinishUpdateImage

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/LogBenchmarkUtil.h, строка 166 · prototype

```
void FLogBenchmarkUtil::FinishUpdateImage(const FString & CustomizableObjectPathName,const FString & InstancePathName,const FString & InstanceDescriptor,const bool bDidLevelBeginPlay,double TaskUpdateImageTime,const int64 TaskUpdateImageMemoryPeak,const int64 TaskUpdateImageRealMemoryPeak)
```

[Разбор связанной реализации](symbols-0519.md#sym-518322)

<a id="sym-517448"></a>

## FLogBenchmarkUtil::DECLARE_BENCHMARK_STAT

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/LogBenchmarkUtil.h, строка 168 · prototype

```
FLogBenchmarkUtil::DECLARE_BENCHMARK_STAT(NumAllocatedTextures,uint32)
```

[Одноимённые определения макроса](macros.md#macro-240)

<a id="sym-517449"></a>

## FLogBenchmarkUtil::DECLARE_BENCHMARK_STAT

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/LogBenchmarkUtil.h, строка 169 · prototype

```
FLogBenchmarkUtil::DECLARE_BENCHMARK_STAT(TextureGPUSize,uint64)
```

[Одноимённые определения макроса](macros.md#macro-240)

<a id="sym-517450"></a>

## FLogBenchmarkUtil::DECLARE_BENCHMARK_STAT

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/LogBenchmarkUtil.h, строка 171 · prototype

```
FLogBenchmarkUtil::DECLARE_BENCHMARK_STAT(NumAllocatedSkeletalMeshes,int32)
```

[Одноимённые определения макроса](macros.md#macro-240)

<a id="sym-517451"></a>

## FLogBenchmarkUtil::DECLARE_BENCHMARK_STAT

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/LogBenchmarkUtil.h, строка 173 · prototype

```
FLogBenchmarkUtil::DECLARE_BENCHMARK_STAT(NumInstances,int32)
```

[Одноимённые определения макроса](macros.md#macro-240)

<a id="sym-517452"></a>

## FLogBenchmarkUtil::DECLARE_BENCHMARK_STAT

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/LogBenchmarkUtil.h, строка 175 · prototype

```
FLogBenchmarkUtil::DECLARE_BENCHMARK_STAT(NumPendingInstanceUpdates,int32)
```

[Одноимённые определения макроса](macros.md#macro-240)

<a id="sym-517453"></a>

## ProjectorUtils::GetEquivalentProjectorType

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/MutableProjectorTypeUtils.h, строка 15 · prototype

```
ECustomizableObjectProjectorType ProjectorUtils::GetEquivalentProjectorType(UE::Mutable::Private::EProjectorType ProjectorType)
```

[Разбор связанной реализации](symbols-0519.md#sym-518328)

<a id="sym-517454"></a>

## ProjectorUtils::GetEquivalentProjectorType

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/MutableProjectorTypeUtils.h, строка 22 · prototype

```
UE::Mutable::Private::EProjectorType ProjectorUtils::GetEquivalentProjectorType(ECustomizableObjectProjectorType ProjectorType)
```

[Разбор связанной реализации](symbols-0519.md#sym-518329)

<a id="sym-517455"></a>

## FMutableStreamableManager::RequestAsyncLoad

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/MutableStreamableManager.h, строка 18 · function

```
TSharedPtr<FStreamableHandle> FMutableStreamableManager::RequestAsyncLoad(PathContainerType && TargetsToStream,FuncType && DelegateToCall=FStreamableDelegate (),TAsyncLoadPriority Priority=FStreamableManager::DefaultAsyncLoadPriority,bool bManageActiveHandle=false,bool bStartStalled=false,FString && DebugName=FString (TEXT ("MutableRequestAsyncLoad")),UE::FSourceLocation && Location=UE::FSourceLocation::Current ())
```

AST · строки 18–62

```
27 Вызывает check(IsInGameThread())
29 Объявляет — TSharedRef<FMutableStreamableHandle> MutableStreamableHandle = MakeShared<FMutableStreamableHandle>();
31 Если (std::is_constructible_v<FStreamableDelegate, FuncType>)
33   Записывает в MutableStreamableHandle->Delegate значение DelegateToCall
35 Иначе
37   Записывает в MutableStreamableHandle->Delegate значение FStreamableDelegate::CreateLambda(DelegateToCall)
40 Объявляет — FStreamableDelegate Delegate = FStreamableDelegate::CreateLambda([MutableStreamableHandle, WeakThis = SharedThis(this)->AsWeak()] { check(IsInGameThread()); MutableStreamableHandle->Delegate.ExecuteIfBound(); MutableStreamableHandle->bCompleted = true; if (TSharedPtr<FMutableStreamableManager> This = WeakThis.Pin()) { This->StreamableHandles.RemoveSingle(MutableStreamableHandle); } });
53 Объявляет — FCookLoadScope CookLoadScope(ECookLoadType::EditorOnly);
54 Объявляет — TSharedPtr<FStreamableHandle> Handle = StreamableManager.RequestAsyncLoad(TargetsToStream, Delegate, Priority, bManageActiveHandle, bStartStalled, MoveTemp(DebugName), MoveTemp(Location));
55 Если (Handle)
57   Записывает в MutableStreamableHandle->Handle значение Handle
58   Вызывает StreamableHandles.Emplace(MutableStreamableHandle)
61 Возвращает MutableStreamableHandle->Handle
```

<a id="sym-517456"></a>

## FMutableStreamableManager::RequestAsyncLoad::__anon9c90ef310102

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/MutableStreamableManager.h, строка 41 · function

```
FMutableStreamableManager::RequestAsyncLoad::__anon9c90ef310102
```

Лямбда AST · строки 41–51

```
40 Захват лямбды — [MutableStreamableHandle, WeakThis = SharedThis(this)->AsWeak()]
42 Вызывает check(IsInGameThread())
44 Вызывает MutableStreamableHandle->Delegate.ExecuteIfBound()
45 Записывает в MutableStreamableHandle->bCompleted значение true
47 Если (TSharedPtr<FMutableStreamableManager> This = WeakThis.Pin())
49   Вызывает This->StreamableHandles.RemoveSingle(MutableStreamableHandle)
```

<a id="sym-517457"></a>

## FMutableStreamableManager::RequestSyncLoad

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/MutableStreamableManager.h, строка 65 · function

```
TSharedPtr<FStreamableHandle> FMutableStreamableManager::RequestSyncLoad(PathContainerType && TargetsToStream,bool bManageActiveHandle=false,FString && DebugName=FString (TEXT ("MutableRequestAsyncLoad")),UE::FSourceLocation && Location=UE::FSourceLocation::Current ())
```

AST · строки 65–73

```
71 Объявляет — FCookLoadScope CookLoadScope(ECookLoadType::EditorOnly);
72 Возвращает StreamableManager.RequestSyncLoad(TargetsToStream, bManageActiveHandle, MoveTemp(DebugName), MoveTemp(Location))
```

<a id="sym-517458"></a>

## FMutableStreamableManager::Tick

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/MutableStreamableManager.h, строка 75 · prototype

```
void FMutableStreamableManager::Tick(bool bBlocking)
```

[Разбор связанной реализации](symbols-0519.md#sym-518348)

<a id="sym-517459"></a>

## FMutableStreamableManager::GetRemainingWork

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/MutableStreamableManager.h, строка 77 · prototype

```
int32 FMutableStreamableManager::GetRemainingWork() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518349)

<a id="sym-517460"></a>

## FStateMachine::NextState

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/StateMachine.h, строка 23 · function

```
void FStateMachine::NextState(EState State)
```

AST с фрагментами · строки 23–30

```
25 Вызывает check(T::ValidTransitions[static_cast<int32>(CurrentState)][static_cast<int32>(State)])
27 Объявляет — EState PreviousState = CurrentState;
28 Записывает в CurrentState значение State
29 Вызывает OnStateChangedDelegate.Broadcast(PreviousState, CurrentState)
```

<a id="sym-517461"></a>

## FStateMachine::Get

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/StateMachine.h, строка 32 · function

```
EState FStateMachine::Get() const
```

AST · строки 32–35

```
34 Возвращает CurrentState
```

<a id="sym-517462"></a>

## FStateMachine::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/StateMachine.h, строка 37 · function

```
FStateMachine::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnStateChangedDelegate,EState,EState)
```

Границы Ctags · строки 37–42

```
41 Возвращает OnStateChangedDelegate
```

<a id="sym-517463"></a>

## UnrealConversionUtils::SetupRenderSections

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealConversionUtils.h, строка 70 · prototype

```
bool UnrealConversionUtils::SetupRenderSections(FSkeletalMeshLODRenderData & LODResource,const UE::Mutable::Private::FMesh * InMutableMesh,const FReferenceSkeleton & InRefSkeleton,const TArray<FName> & InBoneMap,const int32 InFirstBoneMapIndex)
```

[Разбор связанной реализации](symbols-0519.md#sym-518354)

Комментарий исходника

```
Prepares the render sections found on the InSkeletalMesh and sets them up accordingly what the InMutableMesh requires
@param LODResource - LODRenderData whose sections are ought to be updated
@param InMutableMesh - Mutable mesh to be used as reference for the section data update on the Skeletal Mesh
@param InBoneMap - Bones to be set as part of the sections.
@param InFirstBoneMapIndex - Index to the first BoneMap bone that belongs to this LODResource.
@param SectionMetadata - Section metadata for each surface in InMutableMesh. 
@return True if the operation was succesfull, false otherwise.
```

<a id="sym-517464"></a>

## UnrealConversionUtils::InitVertexBuffersWithDummyData

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealConversionUtils.h, строка 83 · prototype

```
void UnrealConversionUtils::InitVertexBuffersWithDummyData(FSkeletalMeshLODRenderData & LODResource,const UE::Mutable::Private::FMesh * InMutableMesh,const bool bAllowCPUAccess)
```

[Разбор связанной реализации](symbols-0519.md#sym-518357)

Комментарий исходника

```
Initializes the LODResource's VertexBuffers with dummy data to prepare it for streaming.
@param LODResource - LODRenderData to update
@param InMutableMesh - Mutable mesh to be used as reference for the section data update on the Skeletal Mesh
@param bAllowCPUAccess - Keeps this LODs data on the CPU so it can be used for things such as sampling in FX.
```

<a id="sym-517465"></a>

## UnrealConversionUtils::CopyMutableVertexBuffers

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealConversionUtils.h, строка 94 · prototype

```
void UnrealConversionUtils::CopyMutableVertexBuffers(FSkeletalMeshLODRenderData & LODResource,const UE::Mutable::Private::FMesh * InMutableMesh,const bool bAllowCPUAccess,const bool bIsStreaming=false)
```

[Разбор связанной реализации](symbols-0519.md#sym-518358)

Комментарий исходника

```
Performs a copy of the data found on the vertex buffers on the mutable mesh to the buffers of the skeletal mesh
@param LODResource - LODRenderData to update
@param InMutableMesh - Mutable mesh to be used as reference for the vertex data update on the Skeletal Mesh
@param bAllowCPUAccess - Keeps this LODs data on the CPU so it can be used for things such as sampling in FX.
@param bIsStreaming - Copy vertex buffers from LOD streamin request
```

<a id="sym-517466"></a>

## UnrealConversionUtils::InitIndexBuffersWithDummyData

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealConversionUtils.h, строка 106 · prototype

```
void UnrealConversionUtils::InitIndexBuffersWithDummyData(FSkeletalMeshLODRenderData & LODResource,const UE::Mutable::Private::FMesh * InMutableMesh)
```

[Разбор связанной реализации](symbols-0519.md#sym-518359)

Комментарий исходника

```
Initializes the LODResource's IndexBuffers with dummy data to prepare it for streaming.
@param LODResource - LODRenderData to be updated.
@param InMutableMesh - The mutable mesh whose index buffers you want to work with
```

<a id="sym-517467"></a>

## UnrealConversionUtils::CopyMutableIndexBuffers

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealConversionUtils.h, строка 118 · prototype

```
bool UnrealConversionUtils::CopyMutableIndexBuffers(FSkeletalMeshLODRenderData & LODResource,const UE::Mutable::Private::FMesh * InMutableMesh,bool & bOutMarkRenderStateDirty,TOptional<TConstArrayView<int32>> RenderToMutableSectionIndexMap={})
```

[Разбор связанной реализации](symbols-0519.md#sym-518360)

Комментарий исходника

```
Performs a copy of the data found on the index buffers on the mutable mesh to the buffers of the skeletal mesh
@param LODResource - LODRenderData to be updated.
@param InMutableMesh - The mutable mesh whose index buffers you want to work with
@param bOutMarkRenderStateDirty
@param RenderToMutableSectionIndexMap - Map form RenderSection Index to MutableSection Index. In case the optional is not set, the identity is used.
@return True if the operation could be performed successfully, false if not.
```

<a id="sym-517468"></a>

## UnrealConversionUtils::CopyMutableSkinWeightProfilesBuffers

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealConversionUtils.h, строка 132 · prototype

```
void UnrealConversionUtils::CopyMutableSkinWeightProfilesBuffers(FSkeletalMeshLODRenderData & LODResource,USkeletalMesh & Owner,int32 LODIndex,const UE::Mutable::Private::FMesh * InMutableMesh)
```

[Разбор связанной реализации](symbols-0519.md#sym-518361)

Комментарий исходника

```
Performs a copy of the data found on the index buffers on the mutable mesh to the buffers of the skeletal mesh
@param LODResource - LODRenderData to be updated.
@param Owner - Outer mesh of the LODResource. 
@param LODIndex - LOD Index of the LODResource.
@param InMutableMesh - Mutable mesh to be used to initialize the SkinWeightProfilesBuffers.
```

<a id="sym-517469"></a>

## UnrealConversionUtils::CopySkeletalMeshLODRenderData

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealConversionUtils.h, строка 148 · prototype

```
void UnrealConversionUtils::CopySkeletalMeshLODRenderData(FSkeletalMeshLODRenderData & LODResource,FSkeletalMeshLODRenderData & SourceLODResource,USkeletalMesh & Owner,int32 LODIndex,const bool bAllowCPUAccess)
```

[Разбор связанной реализации](symbols-0519.md#sym-518362)

Комментарий исходника

```
Performs a copy of the render data of a specific Skeletal Mesh LOD to another Skeletal Mesh
@param LODResource - LODRenderData to copy to.
@param SourceLODResource - LODRenderData to copy from.
@param Owner - Outer mesh of the LODResource and SourceLODResource. 
@param LODIndex - LOD Index to copy to.
@param bAllowCPUAccess - Keeps this LODs data on the CPU so it can be used for things such as sampling in FX.
```

<a id="sym-517470"></a>

## UnrealConversionUtils::UpdateSkeletalMeshLODRenderDataBuffersSize

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealConversionUtils.h, строка 160 · prototype

```
void UnrealConversionUtils::UpdateSkeletalMeshLODRenderDataBuffersSize(FSkeletalMeshLODRenderData & LODResource)
```

[Разбор связанной реализации](symbols-0519.md#sym-518363)

Комментарий исходника

```
Update SkeletalMeshLODRenderData buffers size.
@param LODResource - LODRenderData to be updated.
```

<a id="sym-517471"></a>

## UnrealConversionUtils::MorphTargetVertexInfoBuffers

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealConversionUtils.h, строка 164 · prototype

```
void UnrealConversionUtils::MorphTargetVertexInfoBuffers(FSkeletalMeshLODRenderData & LODResource,const USkeletalMesh & Owner,const UE::Mutable::Private::FMesh & MutableMesh,int32 LODIndex,bool bGenerateCPUMorphTargets,TOptional<TConstArrayView<int32>> RenderToMutableSectionIndexMap={})
```

[Разбор связанной реализации](symbols-0519.md#sym-518364)

<a id="sym-517472"></a>

## UnrealConversionUtils::SetMorphData

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealConversionUtils.h, строка 173 · prototype

```
void UnrealConversionUtils::SetMorphData(TNotNull<UE::Mutable::Private::FMesh * > Result,TNotNull<const USkeletalMesh * > SkeletalMesh,int32 LODIndex,int32 SectionIndex,uint32 SourceSectionBaseVertexIndex,uint32 SourceSectionNumVertices,uint32 SourceMeshNumVertices,FMorphTargetVertexInfoBuffers * OptionalMorphTargetVertexBuffer)
```

[Разбор связанной реализации](symbols-0519.md#sym-518365)

<a id="sym-517473"></a>

## UnrealConversionUtils::ConvertSkeletalMeshFromRuntimeData

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealConversionUtils.h, строка 180 · prototype

```
UE::Tasks::FTask UnrealConversionUtils::ConvertSkeletalMeshFromRuntimeData(USkeletalMesh * SkeletalMesh,int32 BaseLODIndex,int32 BaseSectionIndex,int32 LODBias,uint8 ConversionFlags,UE::Mutable::Private::TManagedPtr<UE::Mutable::Private::FMesh> Result)
```

[Разбор связанной реализации](symbols-0519.md#sym-518372)

<a id="sym-517474"></a>

## UnrealConversionUtils::ConvertSkeletalMeshFromRuntimeData

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealConversionUtils.h, строка 193 · prototype

```
UE::Tasks::FTask UnrealConversionUtils::ConvertSkeletalMeshFromRuntimeData(USkeletalMesh * SkeletalMesh,int32 LODBegin,int32 LODEnd,int32 GeometryLODBegin,int32 GeometryLODEnd,uint8 ConversionFlags,UE::Mutable::Private::TManagedPtr<UE::Mutable::Private::FSkeletalMesh> Result)
```

[Разбор связанной реализации](symbols-0519.md#sym-518374)

Комментарий исходника

```
Converts a LOD range of a USkeletalMesh to a FSkeletalMesh.
@param SkeletalMesh - USkeletalMesh to convert.
@param LODBegin - Begin of the LOD range to load.
@param LODEnd - End of the LOD range to load.
@param GeometryLODBegin - Begin of the LOD range for which the geometry will be loaded.
@param GeometryLODEnd - End of the LOD rnage for which the geometry will be loaded.
@param ConversionFlags - Flags used in the conversion to discard or modify some of the data. 
@param Result - Result FSkeletalMesh.
@return The task which upon completion Result will contain the conversion result.
```

<a id="sym-517475"></a>

## UnrealConversionUtils::MakePhysicsBodyFromAsset

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealConversionUtils.h, строка 195 · prototype

```
TSharedPtr<UE::Mutable::Private::FPhysicsBody> UnrealConversionUtils::MakePhysicsBodyFromAsset(UPhysicsAsset * Asset,const TArray<uint8> & BodySetupRelevancyMap)
```

Реализация для этой записи пока не установлена.

<a id="sym-517476"></a>

## UnrealConversionUtils::ClothVertexBuffers

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealConversionUtils.h, строка 198 · prototype

```
void UnrealConversionUtils::ClothVertexBuffers(FSkeletalMeshLODRenderData & LODResource,const UE::Mutable::Private::FMesh & MutableMesh,TOptional<TConstArrayView<int32>> RenderToMutableSectionIndexMap={})
```

[Разбор связанной реализации](symbols-0519.md#sym-518377)

<a id="sym-517477"></a>

## UnrealConversionUtils::PropagateBoneUsageFlagsThroughMeshPose

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealConversionUtils.h, строка 203 · prototype

```
void UnrealConversionUtils::PropagateBoneUsageFlagsThroughMeshPose(UE::Mutable::Private::FMesh & Mesh)
```

[Разбор связанной реализации](symbols-0519.md#sym-518378)

<a id="sym-517478"></a>

## UnrealConversionUtils::CreatePhysicsBodyForMesh

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealConversionUtils.h, строка 205 · prototype

```
UE::Mutable::Private::TManagedPtr<UE::Mutable::Private::FPhysicsBody> UnrealConversionUtils::CreatePhysicsBodyForMesh(const UPhysicsAsset & PhysicsAsset,const UE::Mutable::Private::FMesh & Mesh)
```

[Разбор связанной реализации](symbols-0519.md#sym-518379)

<a id="sym-517479"></a>

## FUnrealMutableResourceProvider::GetImageAsync

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealMutableImageProvider.h, строка 20 · prototype

```
TTuple<UE::Tasks::FTask,TFunction<void ()>> FUnrealMutableResourceProvider::GetImageAsync(UTexture * Texture,uint8 MipmapsToSkip,bool bLoadMipTail,TFunction<void (UE::Mutable::Private::TManagedPtr<UE::Mutable::Private::FImage>)> & ResultCallback)
```

[Разбор связанной реализации](symbols-0519.md#sym-518384)

Комментарий исходника

```
UE::Mutable::Private::ExternalResourceProvider interface
Thread: worker
```

<a id="sym-517480"></a>

## FUnrealMutableResourceProvider::GetReferencedImageAsync

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealMutableImageProvider.h, строка 21 · prototype

```
TTuple<UE::Tasks::FTask,TFunction<void ()>> FUnrealMutableResourceProvider::GetReferencedImageAsync(int32 Id,uint8 MipmapsToSkip,TFunction<void (UE::Mutable::Private::TManagedPtr<UE::Mutable::Private::FImage>)> & ResultCallback)
```

[Разбор связанной реализации](symbols-0519.md#sym-518389)

<a id="sym-517481"></a>

## FUnrealMutableResourceProvider::GetImageDesc

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealMutableImageProvider.h, строка 22 · prototype

```
UE::Mutable::Private::FExtendedImageDesc FUnrealMutableResourceProvider::GetImageDesc(UTexture * Texture)
```

[Разбор связанной реализации](symbols-0519.md#sym-518392)

<a id="sym-517482"></a>

## FUnrealMutableResourceProvider::GetMeshAsync

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealMutableImageProvider.h, строка 23 · prototype

```
TTuple<UE::Tasks::FTask,TFunction<void ()>> FUnrealMutableResourceProvider::GetMeshAsync(USkeletalMesh * SkeletalMesh,int32 BaseLODIndex,int32 BaseSectionIndex,int32 LODBias,uint8 ConversionFlags,TFunction<void (UE::Mutable::Private::TManagedPtr<UE::Mutable::Private::FMesh>)> & ResultCallback)
```

[Разбор связанной реализации](symbols-0519.md#sym-518393)

<a id="sym-517483"></a>

## FUnrealMutableResourceProvider::GetSkeletalMeshAsync

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealMutableImageProvider.h, строка 26 · prototype

```
TTuple<UE::Tasks::FTask,TFunction<void ()>> FUnrealMutableResourceProvider::GetSkeletalMeshAsync(USkeletalMesh * SkeletalMesh,int32 LODBegin,int32 LODEnd,int32 GeometryLODBegin,int32 GeometryLODEnd,uint8 ConversionFlags,TFunction<void (UE::Mutable::Private::TManagedPtr<UE::Mutable::Private::FSkeletalMesh>)> & ResultCallback)
```

[Разбор связанной реализации](symbols-0519.md#sym-518398)

<a id="sym-517484"></a>

## FUnrealMutableResourceProvider::CacheRuntimeReferencedImages

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealMutableImageProvider.h, строка 30 · prototype

```
void FUnrealMutableResourceProvider::CacheRuntimeReferencedImages(const TArray<TSoftObjectPtr<UTexture2D>> & RuntimeReferencedTextures)
```

[Разбор связанной реализации](symbols-0519.md#sym-518403)

<a id="sym-517485"></a>

## FUnrealMutableResourceProvider::CreateDummy

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealMutableImageProvider.h, строка 38 · prototype

```
UE::Mutable::Private::TManagedPtr<UE::Mutable::Private::FImage> FUnrealMutableResourceProvider::CreateDummy()
```

[Разбор связанной реализации](symbols-0519.md#sym-518404)

Комментарий исходника

```
This will be called if an image Id has been requested by Mutable core but it has not been provided by any provider.
```

<a id="sym-517486"></a>

## FUnrealMutableResourceProvider::CreateDummyDesc

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealMutableImageProvider.h, строка 39 · prototype

```
UE::Mutable::Private::FExtendedImageDesc FUnrealMutableResourceProvider::CreateDummyDesc()
```

[Разбор связанной реализации](symbols-0519.md#sym-518405)

<a id="sym-517487"></a>

## FUnrealMutableInputStream::FUnrealMutableInputStream

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealMutableModelDiskStreamer.h, строка 27 · prototype

```
FUnrealMutableInputStream::FUnrealMutableInputStream(FArchive & ar)
```

[Разбор связанной реализации](symbols-0519.md#sym-518408)

<a id="sym-517488"></a>

## FUnrealMutableInputStream::Read

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealMutableModelDiskStreamer.h, строка 30 · prototype

```
void FUnrealMutableInputStream::Read(void * pData,uint64 size)
```

[Разбор связанной реализации](symbols-0519.md#sym-518409)

Комментарий исходника

```
UE::Mutable::Private::FInputStream interface
```

<a id="sym-517489"></a>

## FDDCReadRequest::FDDCReadRequest

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealMutableModelDiskStreamer.h, строка 39 · prototype

```
FDDCReadRequest::FDDCReadRequest()
```

[Разбор связанной реализации](symbols-0519.md#sym-518434)

<a id="sym-517490"></a>

## FUnrealMutableModelBulkReader::~FUnrealMutableModelBulkReader

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealMutableModelDiskStreamer.h, строка 51 · prototype

```
FUnrealMutableModelBulkReader::~FUnrealMutableModelBulkReader()
```

[Разбор связанной реализации](symbols-0519.md#sym-518410)

<a id="sym-517491"></a>

## FUnrealMutableModelBulkReader::PrepareStreamingForObject

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealMutableModelDiskStreamer.h, строка 56 · prototype

```
bool FUnrealMutableModelBulkReader::PrepareStreamingForObject(UCustomizableObject * Object)
```

[Разбор связанной реализации](symbols-0519.md#sym-518411)

Комментарий исходника

```
Make sure that the provided object can stream data.
```

<a id="sym-517492"></a>

## FUnrealMutableModelBulkReader::CancelStreamingForObject

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealMutableModelDiskStreamer.h, строка 63 · prototype

```
void FUnrealMutableModelBulkReader::CancelStreamingForObject(const UCustomizableObject * CustomizableObject)
```

[Разбор связанной реализации](symbols-0519.md#sym-518413)

Комментарий исходника

```
Cancel any further streaming operations for the given object. This is necessary if the object compiled data is
going to be modified. This can only happen in the editor, when recompiling.
Any additional streaming requests for this object will fail.
```

<a id="sym-517493"></a>

## FUnrealMutableModelBulkReader::AreTherePendingStreamingOperationsForObject

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealMutableModelDiskStreamer.h, строка 68 · prototype

```
bool FUnrealMutableModelBulkReader::AreTherePendingStreamingOperationsForObject(const UCustomizableObject * CustomizableObject) const
```

[Разбор связанной реализации](symbols-0519.md#sym-518414)

Комментарий исходника

```
Checks if there are any streaming operations for the parameter object.
@return true if there are streaming operations in flight
```

<a id="sym-517494"></a>

## FUnrealMutableModelBulkReader::EndStreaming

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealMutableModelDiskStreamer.h, строка 72 · prototype

```
void FUnrealMutableModelBulkReader::EndStreaming()
```

[Разбор связанной реализации](symbols-0519.md#sym-518415)

Комментарий исходника

```
Release all the pending resources. This disables treamings for all objects.
```

<a id="sym-517495"></a>

## FUnrealMutableModelBulkReader::DoesBlockExist

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealMutableModelDiskStreamer.h, строка 75 · prototype

```
bool FUnrealMutableModelBulkReader::DoesBlockExist(const UE::Mutable::Private::FModel *,uint32 BlockKey)
```

[Разбор связанной реализации](symbols-0519.md#sym-518417)

Комментарий исходника

```
UE::Mutable::Private::ModelReader interface
```

<a id="sym-517496"></a>

## FUnrealMutableModelBulkReader::BeginReadBlock

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealMutableModelDiskStreamer.h, строка 76 · prototype

```
FOperationID FUnrealMutableModelBulkReader::BeginReadBlock(const UE::Mutable::Private::FModel *,uint32 BlockKey,void * pBuffer,uint64 size,UE::Mutable::Private::EDataType ResourceType,TFunction<void (bool bSuccess)> * CompletionCallback)
```

[Разбор связанной реализации](symbols-0519.md#sym-518419)

<a id="sym-517497"></a>

## FUnrealMutableModelBulkReader::IsReadCompleted

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealMutableModelDiskStreamer.h, строка 77 · prototype

```
bool FUnrealMutableModelBulkReader::IsReadCompleted(FOperationID)
```

Реализация для этой записи пока не установлена.

<a id="sym-517498"></a>

## FUnrealMutableModelBulkReader::EndRead

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealMutableModelDiskStreamer.h, строка 78 · prototype

```
bool FUnrealMutableModelBulkReader::EndRead(FOperationID)
```

Реализация для этой записи пока не установлена.

<a id="sym-517499"></a>

## UnrealMutableOutputStream::UnrealMutableOutputStream

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealMutableModelDiskStreamer.h, строка 121 · prototype

```
UnrealMutableOutputStream::UnrealMutableOutputStream(FArchive & ar)
```

[Разбор связанной реализации](symbols-0519.md#sym-518406)

<a id="sym-517500"></a>

## UnrealMutableOutputStream::Write

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealMutableModelDiskStreamer.h, строка 124 · prototype

```
void UnrealMutableOutputStream::Write(const void * pData,uint64 size)
```

[Разбор связанной реализации](symbols-0519.md#sym-518407)

Комментарий исходника

```
UE::Mutable::Private::FOutputStream interface
```

<a id="sym-517501"></a>

## FUnrealMutableModelBulkWriterEditor::FUnrealMutableModelBulkWriterEditor

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealMutableModelDiskStreamer.h, строка 136 · prototype

```
FUnrealMutableModelBulkWriterEditor::FUnrealMutableModelBulkWriterEditor(FArchive * InMainDataArchive=nullptr,FArchive * InStreamedDataArchive=nullptr)
```

[Разбор связанной реализации](symbols-0519.md#sym-518426)

<a id="sym-517502"></a>

## FUnrealMutableModelBulkWriterEditor::OpenWriteFile

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealMutableModelDiskStreamer.h, строка 139 · prototype

```
void FUnrealMutableModelBulkWriterEditor::OpenWriteFile(uint32 BlockKey,bool bIsStreamable)
```

[Разбор связанной реализации](symbols-0519.md#sym-518427)

Комментарий исходника

```
UE::Mutable::Private::FModelWriter interface
```

<a id="sym-517503"></a>

## FUnrealMutableModelBulkWriterEditor::Write

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealMutableModelDiskStreamer.h, строка 140 · prototype

```
void FUnrealMutableModelBulkWriterEditor::Write(const void * pBuffer,uint64 size)
```

[Разбор связанной реализации](symbols-0519.md#sym-518428)

<a id="sym-517504"></a>

## FUnrealMutableModelBulkWriterEditor::CloseWriteFile

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealMutableModelDiskStreamer.h, строка 141 · prototype

```
void FUnrealMutableModelBulkWriterEditor::CloseWriteFile()
```

[Разбор связанной реализации](symbols-0519.md#sym-518429)

<a id="sym-517505"></a>

## FUnrealMutableModelBulkWriterCook::FUnrealMutableModelBulkWriterCook

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealMutableModelDiskStreamer.h, строка 161 · prototype

```
FUnrealMutableModelBulkWriterCook::FUnrealMutableModelBulkWriterCook(FArchive * InMainDataArchive=nullptr,UE::Mutable::Private::FModelStreamableData * InStreamedData=nullptr)
```

[Разбор связанной реализации](symbols-0519.md#sym-518430)

<a id="sym-517506"></a>

## FUnrealMutableModelBulkWriterCook::OpenWriteFile

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealMutableModelDiskStreamer.h, строка 164 · prototype

```
void FUnrealMutableModelBulkWriterCook::OpenWriteFile(uint32 BlockKey,bool bIsStreamable)
```

[Разбор связанной реализации](symbols-0519.md#sym-518431)

Комментарий исходника

```
UE::Mutable::Private::FModelWriter interface
```

<a id="sym-517507"></a>

## FUnrealMutableModelBulkWriterCook::Write

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealMutableModelDiskStreamer.h, строка 165 · prototype

```
void FUnrealMutableModelBulkWriterCook::Write(const void * pBuffer,uint64 size)
```

[Разбор связанной реализации](symbols-0519.md#sym-518432)

<a id="sym-517508"></a>

## FUnrealMutableModelBulkWriterCook::CloseWriteFile

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealMutableModelDiskStreamer.h, строка 166 · prototype

```
void FUnrealMutableModelBulkWriterCook::CloseWriteFile()
```

[Разбор связанной реализации](symbols-0519.md#sym-518433)

<a id="sym-517509"></a>

## FMutableSourceTextureData::FMutableSourceTextureData

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealToMutableTextureConversionUtils.h, строка 54 · prototype

```
FMutableSourceTextureData::FMutableSourceTextureData()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-517510"></a>

## FMutableSourceTextureData::FMutableSourceTextureData

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealToMutableTextureConversionUtils.h, строка 56 · prototype

```
UE_API FMutableSourceTextureData::FMutableSourceTextureData(const UTexture2D & Texture)
```

[Разбор связанной реализации](symbols-0519.md#sym-518444)

<a id="sym-517511"></a>

## FMutableSourceTextureData::GetSource

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealToMutableTextureConversionUtils.h, строка 58 · prototype

```
UE_API FTextureSource & FMutableSourceTextureData::GetSource()
```

[Разбор связанной реализации](symbols-0519.md#sym-518445)

<a id="sym-517512"></a>

## FMutableSourceTextureData::GetFlipGreenChannel

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealToMutableTextureConversionUtils.h, строка 60 · prototype

```
UE_API bool FMutableSourceTextureData::GetFlipGreenChannel() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518446)

<a id="sym-517513"></a>

## FMutableSourceTextureData::HasAlphaChannel

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealToMutableTextureConversionUtils.h, строка 62 · prototype

```
UE_API bool FMutableSourceTextureData::HasAlphaChannel() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518447)

<a id="sym-517514"></a>

## FMutableSourceTextureData::GetCompressionForceAlpha

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealToMutableTextureConversionUtils.h, строка 64 · prototype

```
UE_API bool FMutableSourceTextureData::GetCompressionForceAlpha() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518448)

<a id="sym-517515"></a>

## FMutableSourceTextureData::IsNormalComposite

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealToMutableTextureConversionUtils.h, строка 66 · prototype

```
UE_API bool FMutableSourceTextureData::IsNormalComposite() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518449)

<a id="sym-517516"></a>

## FMutableSourceMeshData::operator ==

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealToMutableTextureConversionUtils.h, строка 113 · prototype

```
bool FMutableSourceMeshData::operator ==(const FMutableSourceMeshData &) const
```

Явное объявление · строки 113–113

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-517517"></a>

## GetTypeHash

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealToMutableTextureConversionUtils.h, строка 117 · function

```
uint32 GetTypeHash(const FMutableSourceMeshData & Key)
```

AST · строки 117–129

```
119 Объявляет — uint32 GuidHash = GetTypeHash(Key.Mesh);
120 Записывает в GuidHash значение HashCombineFast(GuidHash, GetTypeHash(Key.BaseLODIndex))
121 Записывает в GuidHash значение HashCombineFast(GuidHash, GetTypeHash(Key.BaseSectionIndex))
122 Записывает в GuidHash значение HashCombineFast(GuidHash, GetTypeHash(Key.LODOffset))
123 Записывает в GuidHash значение HashCombineFast(GuidHash, GetTypeHash(Key.bOnlyConnectedLOD))
124 Записывает в GuidHash значение HashCombineFast(GuidHash, GetTypeHash(Key.ComponentId))
125 Записывает в GuidHash значение HashCombineFast(GuidHash, GetTypeHash(Key.Flags))
126 Записывает в GuidHash значение HashCombineFast(GuidHash, GetTypeHash(Key.AnimBPSlotName))
128 Возвращает GuidHash
```

<a id="sym-517518"></a>

## ConvertTextureUnrealSourceToMutable

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealToMutableTextureConversionUtils.h, строка 141 · prototype

```
UE_API EUnrealToMutableConversionError ConvertTextureUnrealSourceToMutable(UE::Mutable::Private::FImage * OutResult,FMutableSourceTextureData &,uint8 MipmapsToSkip,bool bLoadMipTail)
```

[Разбор связанной реализации](symbols-0519.md#sym-518450)

<a id="sym-517519"></a>

## FMeshConversionContext::FMeshConversionContext

Plugins/Mutable/Source/CustomizableObject/Internal/MuCO/UnrealToMutableTextureConversionUtils.h, строка 147 · prototype

```
FMeshConversionContext::FMeshConversionContext()
```

Явное объявление · строки 147–147

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-517520"></a>

## DEFINE_LOG_CATEGORY

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 55 · prototype

```
DEFINE_LOG_CATEGORY(LogMutable)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-517521"></a>

## UCustomizableObject::UCustomizableObject

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 71 · function

```
UCustomizableObject::UCustomizableObject()
```

AST с фрагментами · строки 71–83

```
72 Инициализирует — : UObject()
74 Записывает в Private значение CreateDefaultSubobject<UCustomizableObjectPrivate>(FName("Private"))
76 Ветка препроцессора — #if WITH_EDITORONLY_DATA
77   Объявляет — const FString CVarName = TEXT("r.SkeletalMesh.MinLodQualityLevel");
78   Объявляет — const FString ScalabilitySectionName = TEXT("ViewDistanceQuality");
79   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS LODSettings.MinQualityLevelLOD.SetQualityLevelCVarForCooking(*CVarName, *ScalabilitySectionName);
81   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-517522"></a>

## UCustomizableObject::IsEditorOnly

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 87 · function

```
bool UCustomizableObject::IsEditorOnly() const
```

AST · строки 87–90

```
89 Возвращает bIsChildObject
```

<a id="sym-517523"></a>

## UCustomizableObjectPrivate::UpdateVersionId

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 93 · function

```
void UCustomizableObjectPrivate::UpdateVersionId()
```

AST · строки 93–96

```
95 Записывает в GetPublic()->VersionId значение FGuid::NewGuid()
```

<a id="sym-517524"></a>

## UCustomizableObjectPrivate::GetVersionId

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 99 · function

```
FGuid UCustomizableObjectPrivate::GetVersionId() const
```

AST · строки 99–102

```
101 Возвращает GetPublic()->VersionId
```

<a id="sym-517525"></a>

## UCustomizableObject::GetAssetRegistryTags

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 105 · function

```
void UCustomizableObject::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 105–116

```
107 Объявляет — int32 bIsRoot = 0;
109 Если (const ICustomizableObjectEditorModule* Module = ICustomizableObjectEditorModule::Get())
111   Записывает в bIsRoot значение Module->IsRootObject(*this) ? 1 : 0
114 Вызывает Context.AddTag(FAssetRegistryTag("IsRoot", FString::FromInt(bIsRoot), FAssetRegistryTag::TT_Numerical))
115 Вызывает Super::GetAssetRegistryTags(Context)
```

<a id="sym-517526"></a>

## UCustomizableObject::PreSave

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 119 · function

```
void UCustomizableObject::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 119–206

```
121 Вызывает Super::PreSave(ObjectSaveContext)
124 Если (GetPrivate()->TryUpdateIsChildObject())
126   Если (bIsChildObject)
128     Вызывает GetPackage()->SetPackageFlags(PKG_EditorOnly)
130   Иначе
132     Вызывает GetPackage()->ClearPackageFlags(PKG_EditorOnly)
136 Если (ObjectSaveContext.IsCooking() && !bIsChildObject)
138   Объявляет — const ITargetPlatform* TargetPlatform = ObjectSaveContext.GetTargetPlatform();
141   Если (GetPrivate()->TryLoadCompiledCookDataForPlatform(TargetPlatform))
146     Объявляет — TObjectPtr<UModelResources> ModelResources = GetPrivate()->GetModelResources(true);
148     Объявляет — const FString ModelResourcesName = GetModelResourcesNameForPlatform(*this, *TargetPlatform);
153     Если (UObject* Existing = StaticFindObjectFast(UModelResources::StaticClass(), this, FName(*ModelResourcesName)))
155       Если (Existing != ModelResources)
157         Вызывает Existing->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors | REN_NonTransactional | REN_DoNotDirty)
161     Вызывает ModelResources->Rename(*ModelResourcesName, this, REN_DontCreateRedirectors)
163     Объявляет — UE::Mutable::Private::FMutableCachedPlatformData& CachedPlatformData = *GetPrivate()->CachedPlatformsData.Find(TargetPlatform->PlatformName());
164     Объявляет — TSharedPtr<FModelStreamableBulkData> ModelStreamableBulkData = GetPrivate()->GetModelStreamableBulkData(true);
166     Объявляет — const int32 NumBulkDataFiles = CachedPlatformData.BulkDataFiles.Num();
168     Вызывает ModelStreamableBulkData->StreamableBulkData.SetNum(NumBulkDataFiles)
170     Объявляет — const auto WriteBulkData = [ModelStreamableBulkData](UE::Mutable::Private::FFile& File, TArray64<uint8>& FileBulkData, uint32 FileIndex) { MUTABLE_CPUPROFILER_SCOPE(WriteBulkData); FByteBulkData& ByteBulkData = ModelStreamableBulkData->StreamableBulkData[FileIndex]; // BulkData file to store the file to. CookedIndex 0 is used as a default for backwards compatibility, +1 to skip it. ByteBulkData.SetCookedIndex(FBulkDataCookedIndex((File.Id % MAX_uint8) + 1)); ByteBulkData.Lock(LOCK_READ_WRITE); uint8* Ptr = (uint8*)ByteBulkData.Realloc(FileBulkData.Num()); FMemory::Memcpy(Ptr, FileBulkData.GetData(), FileBulkData.Num()); ByteBulkData.Unlock(); uint32 BulkDataFlags = BULKDATA_PayloadInSeparateFile | BULKDATA_Force_NOT_InlinePayload; if (File.Flags == uint16(EMutableFileFlags::HighRes)) { BulkDataFlags |= BULKDATA_OptionalPayload; } ByteBulkData.SetBulkDataFlags(BulkDataFlags); };
192     Объявляет — bool bDropData = true;
193     Вызывает UE::Mutable::Private::SerializeBulkDataFiles(CachedPlatformData, CachedPlatformData.BulkDataFiles, WriteBulkData, bDropData)
195   Иначе
197     Вызывает UE_LOGF(LogMutable, Warning, "Cook: Customizable Object [%ls] is missing [%ls] platform data.", *GetName(), *ObjectSaveContext.GetTargetPlatform()->PlatformName())
201     Вызывает GetPrivate()->SetModelResources(nullptr, true /* bIsCooking */)
202     Вызывает GetPrivate()->GetModelStreamableBulkData(true).Reset()
203     Вызывает GetPrivate()->SetModel(nullptr, FGuid(), true)
```

<a id="sym-517527"></a>

## UCustomizableObject::PreSave::__anon1f6000ee0102

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 171 · function

```
UCustomizableObject::PreSave::__anon1f6000ee0102(UE::Mutable::Private::FFile& File, TArray64<uint8>& FileBulkData, uint32 FileIndex)
```

Лямбда AST · строки 171–190

```
170 Захват лямбды — [ModelStreamableBulkData]
172 Вызывает MUTABLE_CPUPROFILER_SCOPE(WriteBulkData)
174 Объявляет — FByteBulkData& ByteBulkData = ModelStreamableBulkData->StreamableBulkData[FileIndex];
177 Вызывает ByteBulkData.SetCookedIndex(FBulkDataCookedIndex((File.Id % MAX_uint8) + 1))
179 Вызывает ByteBulkData.Lock(LOCK_READ_WRITE)
180 Объявляет — uint8* Ptr = (uint8*)ByteBulkData.Realloc(FileBulkData.Num());
181 Вызывает FMemory::Memcpy(Ptr, FileBulkData.GetData(), FileBulkData.Num())
182 Вызывает ByteBulkData.Unlock()
184 Объявляет — uint32 BulkDataFlags = BULKDATA_PayloadInSeparateFile | BULKDATA_Force_NOT_InlinePayload;
185 Если (File.Flags == uint16(EMutableFileFlags::HighRes))
187   Обновляет BulkDataFlags операцией |= с BULKDATA_OptionalPayload
189 Вызывает ByteBulkData.SetBulkDataFlags(BulkDataFlags)
```

<a id="sym-517528"></a>

## UCustomizableObject::PostSaveRoot

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 209 · function

```
void UCustomizableObject::PostSaveRoot(FObjectPostSaveRootContext ObjectSaveContext)
```

AST · строки 209–224

```
211 Вызывает Super::PostSaveRoot(ObjectSaveContext)
213 Если (ObjectSaveContext.IsCooking() && !bIsChildObject)
215   Объявляет — const ITargetPlatform* TargetPlatform = ObjectSaveContext.GetTargetPlatform();
217   Объявляет — const UE::Mutable::Private::FMutableCachedPlatformData* PlatformData = GetPrivate()->CachedPlatformsData.Find(TargetPlatform->PlatformName());
218   Если (PlatformData && PlatformData->ModelResources)
221     Вызывает PlatformData->ModelResources->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors)
```

<a id="sym-517529"></a>

## UCustomizableObjectPrivate::TryUpdateIsChildObject

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 227 · function

```
bool UCustomizableObjectPrivate::TryUpdateIsChildObject()
```

AST · строки 227–238

```
229 Если (const ICustomizableObjectEditorModule* Module = ICustomizableObjectEditorModule::Get())
231   Записывает в GetPublic()->bIsChildObject значение !Module->IsRootObject(*GetPublic())
232   Возвращает true
234 Иначе
236   Возвращает false
```

<a id="sym-517530"></a>

## UCustomizableObject::IsChildObject

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 241 · function

```
bool UCustomizableObject::IsChildObject() const
```

AST · строки 241–244

```
243 Возвращает bIsChildObject
```

<a id="sym-517531"></a>

## UCustomizableObjectPrivate::SetIsChildObject

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 247 · function

```
void UCustomizableObjectPrivate::SetIsChildObject(bool bIsChildObject)
```

AST · строки 247–250

```
249 Записывает в GetPublic()->bIsChildObject значение bIsChildObject
```

<a id="sym-517532"></a>

## UCustomizableObjectPrivate::TryLoadCompiledCookDataForPlatform

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 253 · function

```
bool UCustomizableObjectPrivate::TryLoadCompiledCookDataForPlatform(const ITargetPlatform * TargetPlatform)
```

AST · строки 253–266

```
255 Объявляет — const UE::Mutable::Private::FMutableCachedPlatformData* PlatformData = CachedPlatformsData.Find(TargetPlatform->PlatformName());
256 Если (!PlatformData)
258   Возвращает false
261 Вызывает SetModelResources(PlatformData->ModelResources.Get(), true)
262 Вызывает SetModelStreamableBulkData(PlatformData->ModelStreamableBulkData, true)
263 Вызывает SetModel(PlatformData->Model, GenerateIdentifier(*GetPublic()), true)
265 Возвращает GetModel() != nullptr
```

<a id="sym-517533"></a>

## UCustomizableObject::PostLoad

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 274 · function

```
void UCustomizableObject::PostLoad()
```

AST · строки 274–345

```
276 Вызывает Super::PostLoad()
278 Объявляет — const int32 CustomVersion = GetLinkerCustomVersion(FCustomizableObjectCustomVersion::GUID);
280 Если (CustomVersion < FCustomizableObjectCustomVersion::UseUVRects)
282   Если (bShowOldCustomizableObjectWarning)
284     Записывает в bShowOldCustomizableObjectWarning значение false
285     Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("OldCustomizableObject", "Old Customizable Objects found. Please resave them to avoid future incompatibilities. See output log for more information."))
288   Вызывает UE_LOGF(LogMutable, Warning, "Unsupported old Customizable Object. Please resave it: %ls", *GetPackage()->GetPathName())
291 Ветка препроцессора — #if WITH_EDITOR
293   Если (CustomVersion < FCustomizableObjectCustomVersion::UseLegacyLayouts)
295     Записывает в bUseLegacyLayouts значение true
298   Если (Source)
300     Вызывает Source->ConditionalPostLoad()
303   Цикл — for (int32 Version = CustomVersion + 1; Version <= FCustomizableObjectCustomVersion::LatestVersion; ++Version)
305     Вызывает GetPrivate()->BackwardsCompatibleFixup(Version)
307     Если (Source)
309       Если (ICustomizableObjectEditorModule* Module = ICustomizableObjectEditorModule::Get())
313         Вызывает Module->BackwardsCompatibleFixup(*Source, Version)
318   Если (Source)
320     Если (ICustomizableObjectEditorModule* Module = ICustomizableObjectEditorModule::Get())
322       Вызывает Module->PostBackwardsCompatibleFixup(*Source)
327   Если (UPackage* Package = GetOutermost())
329     Вызывает Package->PackageMarkedDirtyEvent.AddWeakLambda(this, [this](UPackage* Pkg, bool bWasDirty) { if (GetPackage() == Pkg) { GetPrivate()->UpdateVersionId(); } })
338   Вызывает GetPrivate()->Status.NextState(FCustomizableObjectStatusTypes::EState::Loading)
340   Если (ICustomizableObjectEditorModule* Module = ICustomizableObjectEditorModule::Get())
342     Вызывает Module->AddPendingLoad(this)
```

<a id="sym-517534"></a>

## UCustomizableObject::PostLoad::__anon1f6000ee0202

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 330 · function

```
UCustomizableObject::PostLoad::__anon1f6000ee0202(UPackage* Pkg, bool bWasDirty)
```

Лямбда AST · строки 330–335

```
329 Захват лямбды — [this]
331 Если (GetPackage() == Pkg)
333   Вызывает GetPrivate()->UpdateVersionId()
```

<a id="sym-517535"></a>

## UCustomizableObjectPrivate::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 348 · function

```
void UCustomizableObjectPrivate::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 348–383

```
350 Ветка препроцессора — #if WITH_EDITOR
351   Если (GetPublic()->ReferenceSkeletalMesh_DEPRECATED)
353     Вызывает GetPublic()->ReferenceSkeletalMeshes_DEPRECATED.Add(GetPublic()->ReferenceSkeletalMesh_DEPRECATED)
354     Записывает в GetPublic()->ReferenceSkeletalMesh_DEPRECATED значение nullptr
357   Ветка препроцессора — #if WITH_EDITORONLY_DATA
358     Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::CompilationOptions)
360       Записывает в OptimizationLevel значение GetPublic()->CompileOptions_DEPRECATED.OptimizationLevel
361       Записывает в TextureCompression значение GetPublic()->CompileOptions_DEPRECATED.TextureCompression
362       Записывает в EmbeddedDataBytesLimit значение GetPublic()->CompileOptions_DEPRECATED.EmbeddedDataBytesLimit
365     Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::NewComponentOptions)
367       Если (MutableMeshComponents_DEPRECATED.IsEmpty())
369         Цикл — for (int32 SkeletalMeshIndex = 0; SkeletalMeshIndex < GetPublic()->ReferenceSkeletalMeshes_DEPRECATED.Num(); ++SkeletalMeshIndex)
371           Объявляет — FMutableMeshComponentData NewComponent;
372           Записывает в NewComponent.Name значение FName(FString::FromInt(SkeletalMeshIndex))
373           Записывает в NewComponent.ReferenceSkeletalMesh значение GetPublic()->ReferenceSkeletalMeshes_DEPRECATED[SkeletalMeshIndex]
375           Вызывает MutableMeshComponents_DEPRECATED.Add(NewComponent)
378         Вызывает GetPublic()->ReferenceSkeletalMeshes_DEPRECATED.Empty()
```

<a id="sym-517536"></a>

## UCustomizableObjectPrivate::IsLocked

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 385 · function

```
bool UCustomizableObjectPrivate::IsLocked() const
```

AST · строки 385–388

```
387 Возвращает bLocked
```

<a id="sym-517537"></a>

## UCustomizableObject::Serialize

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 391 · function

```
void UCustomizableObject::Serialize(FArchive & Ar_Asset)
```

AST с фрагментами · строки 391–420

```
393 Вызывает MUTABLE_CPUPROFILER_SCOPE(UCustomizableObject::Serialize)
395 Вызывает Super::Serialize(Ar_Asset)
397 Вызывает Ar_Asset.UsingCustomVersion(FCustomizableObjectCustomVersion::GUID)
399 Ветка препроцессора — #if WITH_EDITOR
400   Если (Ar_Asset.IsCooking())
402     Если (Ar_Asset.IsSaving())
404       Вызывает UE_LOGF(LogMutable, Verbose, "Serializing cooked data for Customizable Object [%ls].", *GetName())
405       Вызывает GetPrivate()->SaveEmbeddedData(Ar_Asset)
408   Иначе
411     Объявляет — int64 InternalVersion = 0;
412     Операция — Ar_Asset << InternalVersion
414   Ветка препроцессора — #else
415     Если (Ar_Asset.IsLoading())
417       Вызывает GetPrivate()->LoadEmbeddedData(Ar_Asset)
```

<a id="sym-517538"></a>

## UCustomizableObject::PostRename

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 424 · function

```
void UCustomizableObject::PostRename(UObject * OldOuter,const FName OldName)
```

AST · строки 424–432

```
426 Вызывает Super::PostRename(OldOuter, OldName)
428 Если (Source)
430   Вызывает Source->PostRename(OldOuter, OldName)
```

<a id="sym-517539"></a>

## UCustomizableObject::BeginCacheForCookedPlatformData

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 435 · function

```
void UCustomizableObject::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

AST · строки 435–439

```
437 Объявляет — ICustomizableObjectEditorModule& Module = ICustomizableObjectEditorModule::GetChecked();
438 Вызывает Module.BeginCacheForCookedPlatformData(*this, TargetPlatform)
```

<a id="sym-517540"></a>

## UCustomizableObject::IsCachedCookedPlatformDataLoaded

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 442 · function

```
bool UCustomizableObject::IsCachedCookedPlatformDataLoaded(const ITargetPlatform * TargetPlatform)
```

AST · строки 442–446

```
444 Объявляет — ICustomizableObjectEditorModule& Module = ICustomizableObjectEditorModule::GetChecked();
445 Возвращает Module.IsCachedCookedPlatformDataLoaded(*this, TargetPlatform)
```

<a id="sym-517541"></a>

## GenerateIdentifier

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 449 · function

```
FGuid GenerateIdentifier(const UCustomizableObject & CustomizableObject)
```

AST · строки 449–456

```
452 Объявляет — uint32 FullPathHash = GetTypeHash(CustomizableObject.GetFullName());
453 Объявляет — uint32 OutermostHash = GetTypeHash(GetNameSafe(CustomizableObject.GetOutermost()));
454 Объявляет — uint32 OuterHash = GetTypeHash(CustomizableObject.GetName());
455 Возвращает FGuid(0, FullPathHash, OutermostHash, OuterHash)
```

<a id="sym-517542"></a>

## GetModelResourcesNameForPlatform

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 459 · function

```
FString GetModelResourcesNameForPlatform(const UCustomizableObject & CustomizableObject,const ITargetPlatform & InTargetPlatform)
```

AST · строки 459–462

```
461 Возвращает GenerateIdentifier(CustomizableObject).ToString() + InTargetPlatform.PlatformName()
```

<a id="sym-517543"></a>

## GenerateDataDistributionIdentifier

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 465 · function

```
FGuid GenerateDataDistributionIdentifier(const UCustomizableObject & CustomizableObject)
```

AST · строки 465–473

```
467 Если (CustomizableObject.GetPrivate()->CookedDataDistributionId.IsValid())
469   Возвращает CustomizableObject.GetPrivate()->CookedDataDistributionId
472 Возвращает GenerateIdentifier(CustomizableObject)
```

<a id="sym-517544"></a>

## UCustomizableObjectPrivate::LoadModelResources

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 476 · function

```
bool UCustomizableObjectPrivate::LoadModelResources(FArchive & MemoryReader,const ITargetPlatform * InTargetPlatform,bool bIsCooking)
```

AST · строки 476–482

```
478 Объявляет — TObjectPtr<UModelResources> LocalModelResources = LoadModelResources_Internal(MemoryReader, GetPublic(), InTargetPlatform, bIsCooking);
479 Вызывает SetModelResources(LocalModelResources, bIsCooking)
481 Возвращает LocalModelResources != nullptr
```

<a id="sym-517545"></a>

## UCustomizableObjectPrivate::LoadModelStreamableBulk

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 485 · function

```
void UCustomizableObjectPrivate::LoadModelStreamableBulk(FArchive & MemoryReader,bool bIsCooking)
```

AST · строки 485–488

```
487 Вызывает SetModelStreamableBulkData(LoadModelStreamableBulk_Internal(MemoryReader), bIsCooking)
```

<a id="sym-517546"></a>

## UCustomizableObjectPrivate::LoadModel

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 491 · function

```
void UCustomizableObjectPrivate::LoadModel(FArchive & MemoryReader,bool bIsCooking)
```

AST · строки 491–494

```
493 Вызывает SetModel(LoadModel_Internal(MemoryReader), GenerateIdentifier(*GetPublic()), bIsCooking)
```

<a id="sym-517547"></a>

## LoadModelResources_Internal

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 497 · function

```
TObjectPtr<UModelResources> LoadModelResources_Internal(FArchive & MemoryReader,const UCustomizableObject * Outer,const ITargetPlatform * InTargetPlatform,bool bIsCooking)
```

AST · строки 497–509

```
500 Вызывает UCustomizableObjectSystem::GetInstance()
502 Объявляет — TObjectPtr<UModelResources> LocalModelResources = NewObject<UModelResources>((UObject*)GetTransientPackage(), NAME_None, RF_Public);
504 Объявляет — FObjectAndNameAsStringProxyArchive ObjectReader(MemoryReader, true);
505 Вызывает LocalModelResources->Serialize(ObjectReader)
507 Объявляет — const bool bLoadedSuccessfully = LocalModelResources->CodeVersion == GetECustomizableObjectVersionEnumHash();
508 Возвращает bLoadedSuccessfully ? LocalModelResources : nullptr
```

<a id="sym-517548"></a>

## LoadModelStreamableBulk_Internal

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 512 · function

```
const TSharedPtr<FModelStreamableBulkData> LoadModelStreamableBulk_Internal(FArchive & MemoryReader)
```

AST · строки 512–519

```
514 Объявляет — TSharedPtr<FModelStreamableBulkData> LocalModelStreamablesPtr = MakeShared<FModelStreamableBulkData>();
515 Объявляет — FModelStreamableBulkData& LocalModelStreamables = *LocalModelStreamablesPtr.Get();
516 Операция — MemoryReader << LocalModelStreamables
518 Возвращает LocalModelStreamablesPtr
```

<a id="sym-517549"></a>

## LoadModel_Internal

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 522 · function

```
const TSharedPtr<UE::Mutable::Private::FModel,ESPMode::ThreadSafe> LoadModel_Internal(FArchive & MemoryReader)
```

AST · строки 522–527

```
524 Объявляет — FUnrealMutableInputStream Stream(MemoryReader);
525 Объявляет — UE::Mutable::Private::FInputArchive Arch(&Stream);
526 Возвращает UE::Mutable::Private::FModel::StaticUnserialise(Arch)
```

<a id="sym-517550"></a>

## UCustomizableObjectPrivate::LoadCompiledDataFromDisk

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 530 · function

```
void UCustomizableObjectPrivate::LoadCompiledDataFromDisk()
```

AST с фрагментами · строки 530–625

```
532 Вызывает MUTABLE_CPUPROFILER_SCOPE(UCustomizableObjectPrivate::LoadCompiledDataFromDisk)
535 Если (IsRunningCookCommandlet())
537   Вызывает Status.NextState(FCustomizableObjectStatusTypes::EState::NoModel)
538   Завершает вызов без значения
541 Объявляет — ITargetPlatformManagerModule& TargetPlatformManager = GetTargetPlatformManagerRef();
542 Объявляет — const ITargetPlatform* RunningPlatform = TargetPlatformManager.GetRunningTargetPlatform();
543 Вызывает check(RunningPlatform)
545 Объявляет — IFileManager& FileManager = IFileManager::Get();
546 Объявляет — TArray<TUniquePtr<IFileHandle>> FileHandles;
549 Объявляет — const FString FullFileName = GetCompiledDataFileName(RunningPlatform);
551 Объявляет — FGuid CompiledVersionId;
553 Объявляет — bool bHasCompiledData = true;
554 Цикл — for (int32 DataType = 0; DataType < static_cast<int32>(UE::Mutable::Private::EStreamableDataType::DataTypeCount); ++DataType)
556   Объявляет — const FString FilePath = FullFileName + GetDataTypeExtension(static_cast<UE::Mutable::Private::EStreamableDataType>(DataType));
557   Если (IFileHandle* FileHandle = FPlatformFileManager::Get().GetPlatformFile().OpenRead(*FilePath))
559     Вызывает FileHandles.Emplace(FileHandle)
561     Объявляет — TArray<uint8> HeaderBytes;
563     Объявляет — constexpr int32 HeaderSize = sizeof(MutableCompiledDataStreamHeader);
564     Вызывает HeaderBytes.SetNum(HeaderSize)
565     Вызывает FileHandle->Read(HeaderBytes.GetData(), HeaderSize)
567     Объявляет — FMemoryReader AuxMemoryReader(HeaderBytes);
568     Объявляет — MutableCompiledDataStreamHeader DataTypeHeader;
569     Операция — AuxMemoryReader << DataTypeHeader
571     Если (DataTypeHeader.InternalVersion != GetECustomizableObjectVersionEnumHash() || (CompiledVersionId.IsValid() && CompiledVersionId != DataTypeHeader.VersionId))
574       Записывает в bHasCompiledData значение false
575       Выходит из ближайшего цикла или switch — break;
578     Записывает в CompiledVersionId значение DataTypeHeader.VersionId
580   Иначе
582     Записывает в bHasCompiledData значение false
583     Выходит из ближайшего цикла или switch — break;
587 Если (bHasCompiledData)
589   Объявляет — TArray64<uint8> CompiledDataBytes;
591   Объявляет — const int64 CompiledDataSize = FileHandles[0]->Size() - FileHandles[0]->Tell();
592   Вызывает CompiledDataBytes.SetNumUninitialized(CompiledDataSize)
593   Вызывает FileHandles[0]->Read(CompiledDataBytes.GetData(), CompiledDataSize)
595   Объявляет — FMemoryReaderView MemoryReader(CompiledDataBytes);
597   Если (LoadModelResources(MemoryReader, RunningPlatform))
599     Объявляет — TArray<FName> OutOfDatePackages;
600     Объявляет — TArray<FName> AddedPackages;
601     Объявляет — TArray<FName> RemovedPackages;
602     Объявляет — bool bReleaseVersion;
603     Объявляет — const bool bOutOfDate = IsCompilationOutOfDate(false, OutOfDatePackages, AddedPackages, RemovedPackages, bReleaseVersion);
604     Если (!bOutOfDate)
606       Вызывает LoadModelStreamableBulk(MemoryReader, /* bIsCooking */false)
607       Вызывает LoadModel(MemoryReader, false)
609     Иначе
611       Если (OutOfDatePackages.Num())
613         Вызывает UE_LOGF(LogMutable, Display, "Invalidating compiled data due to changes in %ls.", *OutOfDatePackages[0].ToString())
616       Вызывает PrintParticipatingPackagesDiff(OutOfDatePackages, AddedPackages, RemovedPackages, bReleaseVersion)
621 Если (!GetModel())
623   Вызывает Status.NextState(FCustomizableObjectStatusTypes::EState::NoModel)
```

<a id="sym-517551"></a>

## UCustomizableObject::ConditionalAutoCompile

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 628 · function

```
bool UCustomizableObject::ConditionalAutoCompile()
```

AST · строки 628–682

```
630 Вызывает check(IsInGameThread())
633 Если (GetPrivate()->IsLocked())
635   Возвращает false
639 Если (IsCompiled())
641   Возвращает true
644 Объявляет — UCustomizableObjectSystem* System = UCustomizableObjectSystem::GetInstance();
645 Если (!System || !System->IsValidLowLevel() || System->HasAnyFlags(RF_BeginDestroyed))
647   Возвращает false
651 Если (GetPrivate()->CompilationResult == ECompilationResultPrivate::Errors)
653   Возвращает false
658 Если (IsRunningCookCommandlet() || (IsRunningCommandlet() && !System->IsAutoCompileCommandletEnabled()))
660   Возвращает false
664 Если (!System->IsActive() || !System->IsAutoCompileEnabled())
666   Возвращает false
669 Если (ICustomizableObjectEditorModule* EditorModule = ICustomizableObjectEditorModule::Get())
671   Если (System->IsAutoCompilationSync() && GetPrivate()->Status.Get() == FCustomizableObjectStatusTypes::EState::Loading)
673     Возвращает false
675   Иначе
677     Вызывает EditorModule->CompileCustomizableObject(*this, nullptr, true, false)
681 Возвращает IsCompiled()
```

<a id="sym-517552"></a>

## GetECustomizableObjectVersionEnumHash

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 685 · function

```
uint32 GetECustomizableObjectVersionEnumHash()
```

AST · строки 685–707

```
687 Объявляет — static const uint32 VersionsHash = []() -> uint32 { UEnum* Enum = StaticEnum<ECustomizableObjectVersions>(); check(Enum); const int32 StartIndex = Enum->GetIndexByValue(static_cast<int64>(ECustomizableObjectVersions::FirstEnumeratedVersion)); const int32 EndIndex = Enum->GetIndexByValue(static_cast<int64>(ECustomizableObjectVersions::LastCustomizableObjectVersion)); check(StartIndex < EndIndex); uint32 CombinedHash = 0; for (int32 Index = StartIndex; Index <= EndIndex; Index++) { const FString VersionString = Enum->GetNameStringByIndex(Index); CombinedHash = HashCombine(GetTypeHash(VersionString), CombinedHash); } return CombinedHash; }();
706 Возвращает VersionsHash
```

<a id="sym-517553"></a>

## GetECustomizableObjectVersionEnumHash::__anon1f6000ee0302

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 688 · function

```
uint32 GetECustomizableObjectVersionEnumHash::__anon1f6000ee0302()
```

Лямбда AST · строки 688–704

```
687 Захват лямбды — []
689 Объявляет — UEnum* Enum = StaticEnum<ECustomizableObjectVersions>();
690 Вызывает check(Enum)
692 Объявляет — const int32 StartIndex = Enum->GetIndexByValue(static_cast<int64>(ECustomizableObjectVersions::FirstEnumeratedVersion));
693 Объявляет — const int32 EndIndex = Enum->GetIndexByValue(static_cast<int64>(ECustomizableObjectVersions::LastCustomizableObjectVersion));
694 Вызывает check(StartIndex < EndIndex)
696 Объявляет — uint32 CombinedHash = 0;
697 Цикл — for (int32 Index = StartIndex; Index <= EndIndex; Index++)
699   Объявляет — const FString VersionString = Enum->GetNameStringByIndex(Index);
700   Записывает в CombinedHash значение HashCombine(GetTypeHash(VersionString), CombinedHash)
703 Возвращает CombinedHash
```

<a id="sym-517554"></a>

## GetCompiledDataFolderPath

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 710 · function

```
FString GetCompiledDataFolderPath()
```

AST · строки 710–713

```
712 Возвращает FPaths::ConvertRelativePathToFull(FPaths::ProjectSavedDir() + TEXT("MutableStreamedDataEditor/"))
```

<a id="sym-517555"></a>

## UCustomizableObjectPrivate::GetCompiledDataFileName

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 716 · function

```
FString UCustomizableObjectPrivate::GetCompiledDataFileName(const ITargetPlatform * InTargetPlatform,bool bIsDiskStreamer) const
```

AST · строки 716–723

```
718 Объявляет — const FString FilePath = GetCompiledDataFolderPath();
719 Объявляет — const FString PlatformName = InTargetPlatform ? InTargetPlatform->PlatformName() : FPlatformProperties::PlatformName();
720 Объявляет — const FString FileIdentifier = bIsDiskStreamer ? Identifier.ToString() : GenerateIdentifier(*GetPublic()).ToString();
722 Возвращает FilePath + PlatformName + FileIdentifier
```

<a id="sym-517556"></a>

## GetDataTypeExtension

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 726 · function

```
FString GetDataTypeExtension(UE::Mutable::Private::EStreamableDataType DataType)
```

AST · строки 726–738

```
728 Выбор ветви — switch (DataType)
730   Ветка UE::Mutable::Private::EStreamableDataType::None
730     Возвращает TEXT(".mut")
731   Ветка UE::Mutable::Private::EStreamableDataType::Model
731     Возвращает TEXT("_M.mut")
732   Ветка default
734     Вызывает unimplemented()
735     Возвращает s_EmptyString
```

<a id="sym-517557"></a>

## UCustomizableObject::GetDesc

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 741 · function

```
FString UCustomizableObject::GetDesc()
```

AST · строки 741–746

```
743 Объявляет — int32 States = GetStateCount();
744 Объявляет — int32 Params = GetParameterCount();
745 Возвращает FString::Printf(TEXT("%d States, %d Parameters"), States, Params)
```

<a id="sym-517558"></a>

## UCustomizableObjectPrivate::SaveEmbeddedData

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 749 · function

```
void UCustomizableObjectPrivate::SaveEmbeddedData(FArchive & Ar)
```

AST · строки 749–770

```
751 Вызывает UE_LOGF(LogMutable, Verbose, "Saving embedded data for Customizable Object [%ls] now at position %d.", *GetName(), int(Ar.Tell()))
753 Объявляет — TSharedPtr<UE::Mutable::Private::FModel> Model = GetModel();
755 Объявляет — int64 InternalVersion = Model ? (int64)GetECustomizableObjectVersionEnumHash() : INDEX_NONE;
756 Операция — Ar << InternalVersion
758 Если (Model)
760   Если (Ar.IsCooking())
762     Вызывает Model->GetProgram().RomsCompileData.Empty()
764   Объявляет — UnrealMutableOutputStream Stream(Ar);
765   Объявляет — UE::Mutable::Private::FOutputArchive Arch(&Stream);
766   Вызывает UE::Mutable::Private::FModel::Serialise(Model.Get(), Arch)
768   Вызывает UE_LOGF(LogMutable, Verbose, "Saved embedded data for Customizable Object [%ls] now at position %d.", *GetName(), int(Ar.Tell()))
```

<a id="sym-517559"></a>

## UCustomizableObjectPrivate::UpdateDataDistributionId

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 772 · function

```
void UCustomizableObjectPrivate::UpdateDataDistributionId()
```

AST · строки 772–775

```
774 Записывает в CookedDataDistributionId значение FGuid::NewGuid()
```

<a id="sym-517560"></a>

## UCustomizableObjectPrivate::LoadEmbeddedData

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 779 · function

```
void UCustomizableObjectPrivate::LoadEmbeddedData(FArchive & Ar)
```

AST с фрагментами · строки 779–795

```
781 Вызывает MUTABLE_CPUPROFILER_SCOPE(UCustomizableObject::LoadEmbeddedData)
783 Объявляет — int64 InternalVersion;
784 Операция — Ar << InternalVersion
788 Если (ensure(InternalVersion != INDEX_NONE))
791   Объявляет — FUnrealMutableInputStream Stream(Ar);
792   Объявляет — UE::Mutable::Private::FInputArchive Arch(&Stream);
793   Записывает в SerializedModel значение UE::Mutable::Private::FModel::StaticUnserialise(Arch)
```

<a id="sym-517561"></a>

## UCustomizableObject::GetPrivate

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 798 · function

```
const UCustomizableObjectPrivate * UCustomizableObject::GetPrivate() const
```

AST · строки 798–802

```
800 Вызывает check(Private)
801 Возвращает Private
```

<a id="sym-517562"></a>

## UCustomizableObject::GetPrivate

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 805 · function

```
UCustomizableObjectPrivate * UCustomizableObject::GetPrivate()
```

AST · строки 805–809

```
807 Вызывает check(Private)
808 Возвращает Private
```

<a id="sym-517563"></a>

## UCustomizableObject::IsCompiled

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 812 · function

```
bool UCustomizableObject::IsCompiled() const
```

AST · строки 812–821

```
814 Ветка препроцессора — #if WITH_EDITOR
815   Объявляет — const bool bIsCompiled = GetPrivate()->GetModel() != nullptr && GetPrivate()->GetModel()->IsValid();
816   Ветка препроцессора — #else
817     Объявляет — const bool bIsCompiled = GetPrivate()->GetModel() != nullptr;
820 Возвращает bIsCompiled
```

<a id="sym-517564"></a>

## UCustomizableObject::IsLoading

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 824 · function

```
bool UCustomizableObject::IsLoading() const
```

AST · строки 824–827

```
826 Возвращает GetPrivate()->Status.Get() == FCustomizableObjectStatusTypes::EState::Loading
```

<a id="sym-517565"></a>

## UCustomizableObjectPrivate::AddUncompiledCOWarning

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 830 · function

```
void UCustomizableObjectPrivate::AddUncompiledCOWarning(const FString & AdditionalLoggingInfo)
```

AST · строки 830–840

```
833 Объявляет — UCustomizableObjectSystem* System = UCustomizableObjectSystem::GetInstance();
834 Если (!System || !System->IsValidLowLevel() || System->HasAnyFlags(RF_BeginDestroyed))
836   Завершает вызов без значения
839 Вызывает System->AddUncompiledCOWarning(*GetPublic(), &AdditionalLoggingInfo)
```

<a id="sym-517566"></a>

## UCustomizableObject::GetComponentMeshReferenceSkeletalMesh

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 843 · function

```
USkeletalMesh * UCustomizableObject::GetComponentMeshReferenceSkeletalMesh(const FName & ComponentName) const
```

AST · строки 843–868

```
846 Ветка препроцессора — #if WITH_EDITORONLY_DATA
847   Если (!IsCompiled() || GetPrivate()->IsLocked())
849     Если (const ICustomizableObjectEditorModule* Module = ICustomizableObjectEditorModule::Get())
851       Возвращает Module->GetReferenceSkeletalMesh(*this, ComponentName)
856 Если (const UModelResources* ModelResources = Private->GetModelResources())
859   Объявляет — UE::Mutable::Private::FComponentId ComponentId = ModelResources->ComponentNamesPerObjectComponent.IndexOfByKey(ComponentName);
860   Если (ModelResources->ReferenceSkeletalMeshesData.IsValidIndex(ComponentId))
863     Возвращает ModelResources->ReferenceSkeletalMeshesData[ComponentId].SkeletalMesh
867 Возвращает nullptr
```

<a id="sym-517567"></a>

## UCustomizableObject::GetSkeletalMeshComponentReferenceSkeletalMesh

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 871 · function

```
USkeletalMesh * UCustomizableObject::GetSkeletalMeshComponentReferenceSkeletalMesh(const FName & ComponentName) const
```

Возвращает результат GetComponentMeshReferenceSkeletalMesh с аргументами ComponentName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 871–874

```
873 Возвращает GetComponentMeshReferenceSkeletalMesh(ComponentName)
```

<a id="sym-517568"></a>

## UCustomizableObject::GetStateCount

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 877 · function

```
int32 UCustomizableObject::GetStateCount() const
```

AST · строки 877–887

```
879 Объявляет — int32 Result = 0;
881 Если (Private->GetModel())
883   Записывает в Result значение Private->GetModel()->GetStateCount()
886 Возвращает Result
```

<a id="sym-517569"></a>

## UCustomizableObject::GetStateName

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 890 · function

```
FString UCustomizableObject::GetStateName(int32 StateIndex) const
```

AST · строки 890–893

```
892 Возвращает GetPrivate()->GetStateName(StateIndex)
```

<a id="sym-517570"></a>

## UCustomizableObjectPrivate::GetStateName

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 896 · function

```
FString UCustomizableObjectPrivate::GetStateName(int32 StateIndex) const
```

AST · строки 896–906

```
898 Объявляет — FString Result;
900 Если (GetModel())
902   Записывает в Result значение GetModel()->GetStateName(StateIndex)
905 Возвращает Result
```

<a id="sym-517571"></a>

## UCustomizableObject::GetStateParameterCount

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 909 · function

```
int32 UCustomizableObject::GetStateParameterCount(const FString & StateName) const
```

AST · строки 909–921

```
911 Объявляет — int32 StateIndex = GetPrivate()->FindState(StateName);
913 Объявляет — int32 Result = 0;
915 Если (Private->GetModel())
917   Записывает в Result значение Private->GetModel()->GetStateParameterCount(StateIndex)
920 Возвращает Result
```

<a id="sym-517572"></a>

## UCustomizableObject::GetStateParameterName

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 924 · function

```
FString UCustomizableObject::GetStateParameterName(const FString & StateName,int32 ParameterIndex) const
```

AST · строки 924–929

```
926 Объявляет — int32 StateIndex = GetPrivate()->FindState(StateName);
928 Возвращает GetParameterName(GetPrivate()->GetStateParameterIndex(StateIndex, ParameterIndex))
```

<a id="sym-517573"></a>

## UCustomizableObjectPrivate::PostCompile

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 933 · function

```
void UCustomizableObjectPrivate::PostCompile()
```

AST · строки 933–952

```
935 Записывает в ImageIdRegistry значение MakeShared<UE::Mutable::Private::FImageIdRegistry>()
937 Вызывает SkeletalMeshCache.Clear()
938 Вызывает SkeletonCache.Clear()
939 Вызывает TextureCache.Clear()
941 Цикл — for (TObjectIterator<UCustomizableObjectInstance> It; It; ++It)
943   Если (It->GetCustomizableObject() == this->GetPublic())
947     Вызывает It->GetPrivate()->OnPostCompile()
951 Вызывает PostCompileDelegate.Broadcast()
```

<a id="sym-517574"></a>

## UCustomizableObjectPrivate::GetPublic

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 956 · function

```
UCustomizableObject * UCustomizableObjectPrivate::GetPublic() const
```

AST · строки 956–962

```
958 Объявляет — UCustomizableObject* Public = StaticCast<UCustomizableObject*>(GetOuter());
959 Вызывает check(Public)
961 Возвращает Public
```

<a id="sym-517575"></a>

## UCustomizableObject::GetPostCompileDelegate

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 965 · function

```
FPostCompileDelegate & UCustomizableObject::GetPostCompileDelegate()
```

Границы Ctags · строки 965–968

```
967 Возвращает GetPrivate()->PostCompileDelegate
```

<a id="sym-517576"></a>

## UCustomizableObject::CreateInstance

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 972 · function

```
UCustomizableObjectInstance * UCustomizableObject::CreateInstance()
```

AST с фрагментами · строки 972–983

```
974 Вызывает MUTABLE_CPUPROFILER_SCOPE(UCustomizableObject::CreateInstance)
976 Объявляет — UCustomizableObjectInstance* PreviewInstance = NewObject<UCustomizableObjectInstance>(GetTransientPackage(), NAME_None, RF_Transient);
977 Вызывает PreviewInstance->SetObject(this)
978 Записывает в PreviewInstance->GetPrivate()->bShowOnlyRuntimeParameters значение false
980 Вызывает UE_LOGF(LogMutable, Verbose, "Created Customizable Object Instance.")
982 Возвращает PreviewInstance
```

<a id="sym-517577"></a>

## UCustomizableObject::GetComponentCount

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 986 · function

```
int32 UCustomizableObject::GetComponentCount() const
```

AST · строки 986–994

```
988 Если (const UModelResources* ModelResources = GetPrivate()->GetModelResources())
990   Возвращает ModelResources->ComponentNamesPerObjectComponent.Num()
993 Возвращает 0
```

<a id="sym-517578"></a>

## UCustomizableObjectPrivate::GetComponentName

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 997 · function

```
FName UCustomizableObjectPrivate::GetComponentName(UE::Mutable::Private::FComponentId ComponentId) const
```

AST · строки 997–1009

```
999 Если (const UModelResources* LocalModelResources = GetModelResources())
1001   Объявляет — const TArray<FName>& ComponentNames = LocalModelResources->ComponentNamesPerObjectComponent;
1002   Если (ComponentNames.IsValidIndex(ComponentId))
1004     Возвращает ComponentNames[ComponentId]
1008 Возвращает NAME_None
```

<a id="sym-517579"></a>

## UCustomizableObjectPrivate::GetMeshCompileType

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1013 · function

```
EMutableCompileMeshType UCustomizableObjectPrivate::GetMeshCompileType() const
```

AST с фрагментами · строки 1013–1018

```
1015 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // TODO Remove >5.6 return GetPublic()->MeshCompileType;
1017 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-517580"></a>

## UCustomizableObjectPrivate::GetWorkingSet

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1021 · function

```
const TArray<TSoftObjectPtr<UCustomizableObject>> & UCustomizableObjectPrivate::GetWorkingSet() const
```

Границы Ctags с фрагментами · строки 1021–1026

```
1023 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // TODO Remove >5.6 return GetPublic()->WorkingSet;
1025 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-517581"></a>

## UCustomizableObjectPrivate::IsTableMaterialsParentCheckDisabled

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1029 · function

```
bool UCustomizableObjectPrivate::IsTableMaterialsParentCheckDisabled() const
```

AST с фрагментами · строки 1029–1034

```
1031 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // TODO Remove >5.6 return GetPublic()->bDisableTableMaterialsParentCheck;
1033 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-517582"></a>

## UCustomizableObjectPrivate::IsRealTimeMorphTargetsEnabled

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1037 · function

```
bool UCustomizableObjectPrivate::IsRealTimeMorphTargetsEnabled() const
```

AST с фрагментами · строки 1037–1042

```
1039 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // TODO Remove >5.6 return GetPublic()->bEnableRealTimeMorphTargets;
1041 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-517583"></a>

## UCustomizableObjectPrivate::Is16BitBoneWeightsEnabled

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1045 · function

```
bool UCustomizableObjectPrivate::Is16BitBoneWeightsEnabled() const
```

AST с фрагментами · строки 1045–1050

```
1047 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // TODO Remove >5.6 return GetPublic()->bEnable16BitBoneWeights;
1049 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-517584"></a>

## UCustomizableObjectPrivate::IsAltSkinWeightProfilesEnabled

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1053 · function

```
bool UCustomizableObjectPrivate::IsAltSkinWeightProfilesEnabled() const
```

AST с фрагментами · строки 1053–1058

```
1055 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // TODO Remove >5.6 return GetPublic()->bEnableAltSkinWeightProfiles;
1057 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-517585"></a>

## UCustomizableObjectPrivate::IsPhysicsAssetMergeEnabled

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1061 · function

```
bool UCustomizableObjectPrivate::IsPhysicsAssetMergeEnabled() const
```

AST с фрагментами · строки 1061–1066

```
1063 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // TODO Remove >5.6 return GetPublic()->bEnablePhysicsAssetMerge;
1065 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-517586"></a>

## UCustomizableObjectPrivate::ShouldUseLegacyLayouts

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1069 · function

```
bool UCustomizableObjectPrivate::ShouldUseLegacyLayouts() const
```

AST · строки 1069–1072

```
1071 Возвращает GetPublic()->bUseLegacyLayouts
```

<a id="sym-517587"></a>

## UCustomizableObjectPrivate::IsEnabledAnimBpPhysicsAssetsManipulation

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1075 · function

```
bool UCustomizableObjectPrivate::IsEnabledAnimBpPhysicsAssetsManipulation() const
```

AST с фрагментами · строки 1075–1080

```
1077 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // TODO Remove >5.6 return GetPublic()->bEnableAnimBpPhysicsAssetsManipulation;
1079 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-517588"></a>

## UCustomizableObjectPrivate::GetIntParameterAvailableOption

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1084 · function

```
const FString & UCustomizableObjectPrivate::GetIntParameterAvailableOption(int32 ParamIndex,int32 K) const
```

Границы Ctags · строки 1084–1103

```
1086 Если (ParamIndex >= 0 && ParamIndex < ParameterProperties.Num())
1088   Если (K >= 0 && K < GetEnumParameterNumValues(ParamIndex))
1090     Возвращает ParameterProperties[ParamIndex].PossibleValues[K].Name
1092   Иначе
1094     Вызывает UE_LOGF(LogMutable, Warning, "Index [%d] out of IntParameterNumOptions bounds at GetIntParameterAvailableOption at CO %ls.", K, *GetName())
1097 Иначе
1099   Вызывает UE_LOGF(LogMutable, Warning, "Index [%d] out of ParameterProperties bounds at GetIntParameterAvailableOption at CO %ls.", ParamIndex, *GetName())
1102 Возвращает s_EmptyString
```

<a id="sym-517589"></a>

## UCustomizableObjectPrivate::GetEnumParameterNumValues

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1106 · function

```
int32 UCustomizableObjectPrivate::GetEnumParameterNumValues(int32 ParamIndex) const
```

AST · строки 1106–1118

```
1108 Если (ParamIndex >= 0 && ParamIndex < ParameterProperties.Num())
1110   Возвращает ParameterProperties[ParamIndex].PossibleValues.Num()
1112 Иначе
1114   Вызывает UE_LOGF(LogMutable, Warning, "Index [%d] out of ParameterProperties bounds at GetIntParameterNumOptions at CO %ls.", ParamIndex, *GetName())
1117 Возвращает 0
```

<a id="sym-517590"></a>

## UCustomizableObjectPrivate::FindIntParameterValueName

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1121 · function

```
FString UCustomizableObjectPrivate::FindIntParameterValueName(int32 ParamIndex,int32 ParamValue) const
```

AST · строки 1121–1141

```
1123 Если (ParamIndex >= 0 && ParamIndex < ParameterProperties.Num())
1125   Объявляет — const TArray<FMutableModelParameterValue> & PossibleValues = ParameterProperties[ParamIndex].PossibleValues;
1127   Объявляет — const int32 MinValueIndex = !PossibleValues.IsEmpty() ? PossibleValues[0].Value : 0;
1128   Записывает в ParamValue значение ParamValue - MinValueIndex
1130   Если (PossibleValues.IsValidIndex(ParamValue))
1132     Возвращает PossibleValues[ParamValue].Name
1135 Иначе
1137   Вызывает UE_LOGF(LogMutable, Warning, "Index [%d] out of ParameterProperties bounds at FindIntParameterValueName at CO %ls.", ParamIndex, *GetName())
1140 Возвращает FString()
```

<a id="sym-517591"></a>

## UCustomizableObjectPrivate::FindState

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1144 · function

```
int32 UCustomizableObjectPrivate::FindState(const FString & Name) const
```

AST · строки 1144–1153

```
1146 Объявляет — int32 Result = -1;
1147 Если (GetModel())
1149   Записывает в Result значение GetModel()->FindState(Name)
1152 Возвращает Result
```

<a id="sym-517592"></a>

## UCustomizableObjectPrivate::GetStateParameterIndex

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1156 · function

```
int32 UCustomizableObjectPrivate::GetStateParameterIndex(int32 StateIndex,int32 ParameterIndex) const
```

AST · строки 1156–1166

```
1158 Объявляет — int32 Result = 0;
1160 Если (GetModel())
1162   Записывает в Result значение GetModel()->GetStateParameterIndex(StateIndex, ParameterIndex)
1165 Возвращает Result
```

<a id="sym-517593"></a>

## UCustomizableObject::GetComponentName

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1169 · function

```
FName UCustomizableObject::GetComponentName(int32 ComponentIndex) const
```

AST · строки 1169–1172

```
1171 Возвращает GetPrivate()->GetComponentName(ComponentIndex)
```

<a id="sym-517594"></a>

## UCustomizableObject::GetParameterCount

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1175 · function

```
int32 UCustomizableObject::GetParameterCount() const
```

AST · строки 1175–1178

```
1177 Возвращает GetPrivate()->ParameterProperties.Num()
```

<a id="sym-517595"></a>

## UCustomizableObjectPrivate::GetParameterType

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1181 · function

```
EMutableParameterType UCustomizableObjectPrivate::GetParameterType(int32 ParamIndex) const
```

AST · строки 1181–1193

```
1183 Если (ParamIndex >= 0 && ParamIndex < ParameterProperties.Num())
1185   Возвращает ParameterProperties[ParamIndex].Type
1187 Иначе
1189   Вызывает UE_LOGF(LogMutable, Error, "Index [%d] out of ParameterProperties bounds at GetParameterType.", ParamIndex)
1192 Возвращает EMutableParameterType::None
```

<a id="sym-517596"></a>

## UCustomizableObject::GetParameterTypeByName

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1196 · function

```
EMutableParameterType UCustomizableObject::GetParameterTypeByName(const FString & Name) const
```

AST · строки 1196–1217

```
1198 Объявляет — const int32 Index = GetPrivate()->FindParameter(Name);
1199 Если (GetPrivate()->ParameterProperties.IsValidIndex(Index))
1201   Возвращает GetPrivate()->ParameterProperties[Index].Type
1204 Вызывает UE_LOGF(LogMutable, Warning, "Name '%ls' does not exist in ParameterProperties lookup table at GetParameterTypeByName at CO %ls.", *Name, *GetName())
1206 Цикл — for (int32 ParamIndex = 0; ParamIndex < GetPrivate()->ParameterProperties.Num(); ++ParamIndex)
1208   Если (GetPrivate()->ParameterProperties[ParamIndex].Name == Name)
1210     Возвращает GetPrivate()->ParameterProperties[ParamIndex].Type
1214 Вызывает UE_LOGF(LogMutable, Warning, "Name '%ls' does not exist in ParameterProperties at GetParameterTypeByName at CO %ls.", *Name, *GetName())
1216 Возвращает EMutableParameterType::None
```

<a id="sym-517597"></a>

## UCustomizableObject::GetParameterName

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1220 · function

```
const FString & UCustomizableObject::GetParameterName(int32 ParamIndex) const
```

Границы Ctags · строки 1220–1232

```
1222 Если (ParamIndex >= 0 && ParamIndex < GetPrivate()->ParameterProperties.Num())
1224   Возвращает GetPrivate()->ParameterProperties[ParamIndex].Name
1226 Иначе
1228   Вызывает UE_LOGF(LogMutable, Warning, "Index [%d] out of ParameterProperties bounds at GetParameterName at CO %ls.", ParamIndex, *GetName())
1231 Возвращает s_EmptyString
```

<a id="sym-517598"></a>

## UCustomizableObjectPrivate::UpdateParameterPropertiesFromModel

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1235 · function

```
void UCustomizableObjectPrivate::UpdateParameterPropertiesFromModel(const TSharedPtr<UE::Mutable::Private::FModel> & Model)
```

AST · строки 1235–1341

```
1237 Если (Model)
1239   Объявляет — TSharedPtr<UE::Mutable::Private::FParameters> MutableParameters = UE::Mutable::Private::FModel::NewParameters(Model);
1240   Объявляет — const int32 NumParameters = MutableParameters->GetCount();
1242   Объявляет — TArray<int32> TypedParametersCount;
1243   Вызывает TypedParametersCount.SetNum(static_cast<int32>(UE::Mutable::Private::EParameterType::Count))
1245   Вызывает ParameterProperties.Reset(NumParameters)
1246   Вызывает ParameterPropertiesLookupTable.Empty(NumParameters)
1247   Цикл — for (int32 Index = 0; Index < NumParameters; ++Index)
1249     Объявляет — FMutableModelParameterProperties Data;
1251     Записывает в Data.Name значение MutableParameters->GetName(Index)
1252     Записывает в Data.Type значение EMutableParameterType::None
1254     Объявляет — UE::Mutable::Private::EParameterType ParameterType = MutableParameters->GetType(Index);
1255     Выбор ветви — switch (ParameterType)
1257       Ветка UE::Mutable::Private::EParameterType::Bool
1259         Записывает в Data.Type значение EMutableParameterType::Bool
1260         Выходит из ближайшего цикла или switch — break;
1263       Ветка UE::Mutable::Private::EParameterType::Int
1265         Записывает в Data.Type значение EMutableParameterType::Int
1267         Объявляет — const int32 ValueCount = MutableParameters->GetIntPossibleValueCount(Index);
1268         Вызывает Data.PossibleValues.Reserve(ValueCount)
1269         Цикл — for (int32 ValueIndex = 0; ValueIndex < ValueCount; ++ValueIndex)
1271           Объявляет — FMutableModelParameterValue& ValueData = Data.PossibleValues.AddDefaulted_GetRef();
1272           Записывает в ValueData.Name значение MutableParameters->GetIntPossibleValueName(Index, ValueIndex)
1273           Записывает в ValueData.Value значение MutableParameters->GetIntPossibleValue(Index, ValueIndex)
1275         Выходит из ближайшего цикла или switch — break;
1278       Ветка UE::Mutable::Private::EParameterType::Float
1280         Записывает в Data.Type значение EMutableParameterType::Float
1281         Выходит из ближайшего цикла или switch — break;
1284       Ветка UE::Mutable::Private::EParameterType::Color
1286         Записывает в Data.Type значение EMutableParameterType::Color
1287         Выходит из ближайшего цикла или switch — break;
1290       Ветка UE::Mutable::Private::EParameterType::Projector
1292         Записывает в Data.Type значение EMutableParameterType::Projector
1293         Выходит из ближайшего цикла или switch — break;
1296       Ветка UE::Mutable::Private::EParameterType::Matrix
1298         Записывает в Data.Type значение EMutableParameterType::Transform
1299         Выходит из ближайшего цикла или switch — break;
1302       Ветка UE::Mutable::Private::EParameterType::Texture
1304         Записывает в Data.Type значение EMutableParameterType::Texture
1305         Выходит из ближайшего цикла или switch — break;
1308       Ветка UE::Mutable::Private::EParameterType::SkeletalMesh
1310         Записывает в Data.Type значение EMutableParameterType::SkeletalMesh
1311         Выходит из ближайшего цикла или switch — break;
1314       Ветка UE::Mutable::Private::EParameterType::Material
1316         Записывает в Data.Type значение EMutableParameterType::Material
1317         Выходит из ближайшего цикла или switch — break;
1320       Ветка UE::Mutable::Private::EParameterType::InstancedStruct
1322         Записывает в Data.Type значение EMutableParameterType::InstancedStruct
1323         Выходит из ближайшего цикла или switch — break;
1326       Ветка default
1328         Вызывает check(false)
1329         Выходит из ближайшего цикла или switch — break;
1332     Вызывает ParameterProperties.Add(Data)
1333     Вызывает ParameterPropertiesLookupTable.Add(Data.Name, FMutableParameterIndex(Index, TypedParametersCount[static_cast<int32>(ParameterType)]++))
1336 Иначе
1338   Вызывает ParameterProperties.Empty()
1339   Вызывает ParameterPropertiesLookupTable.Empty()
```

<a id="sym-517599"></a>

## UCustomizableObject::GetEnumParameterNumValues

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1344 · function

```
int32 UCustomizableObject::GetEnumParameterNumValues(const FString & ParamName) const
```

AST · строки 1344–1355

```
1346 Объявляет — const int32 ParamIndex = GetPrivate()->FindParameter(ParamName);
1347 Если (ParamIndex != INDEX_NONE)
1349   Возвращает GetPrivate()->GetEnumParameterNumValues(ParamIndex)
1351 Иначе
1353   Возвращает 0
```

<a id="sym-517600"></a>

## UCustomizableObject::GetEnumParameterValue

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1358 · function

```
const FString & UCustomizableObject::GetEnumParameterValue(const FString & ParamName,int32 ValueIndex) const
```

Границы Ctags · строки 1358–1369

```
1360 Объявляет — const int32 ParamIndex = GetPrivate()->FindParameter(ParamName);
1361 Если (ParamIndex != INDEX_NONE)
1363   Возвращает GetPrivate()->GetIntParameterAvailableOption(ParamIndex, ValueIndex)
1365 Иначе
1367   Возвращает s_EmptyString
```

<a id="sym-517601"></a>

## UCustomizableObject::ContainsEnumParameterValue

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1372 · function

```
bool UCustomizableObject::ContainsEnumParameterValue(const FString & ParameterName,const FString Value) const
```

AST · строки 1372–1381

```
1374 Объявляет — const int32 ParamIndex = GetPrivate()->FindParameter(ParameterName);
1375 Если (ParamIndex == INDEX_NONE)
1377   Возвращает false
1380 Возвращает GetPrivate()->FindIntParameterValue(ParamIndex, Value) != INDEX_NONE
```

<a id="sym-517602"></a>

## UCustomizableObject::ContainsParameter

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1384 · function

```
bool UCustomizableObject::ContainsParameter(const FString & ParameterName) const
```

AST · строки 1384–1387

```
1386 Возвращает GetPrivate()->FindParameter(ParameterName) != INDEX_NONE
```

<a id="sym-517603"></a>

## UCustomizableObjectPrivate::FindParameter

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1390 · function

```
int32 UCustomizableObjectPrivate::FindParameter(const FString & Name) const
```

AST · строки 1390–1398

```
1392 Если (const FMutableParameterIndex* Found = ParameterPropertiesLookupTable.Find(Name))
1394   Возвращает Found->Index
1397 Возвращает INDEX_NONE
```

<a id="sym-517604"></a>

## UCustomizableObjectPrivate::FindParameterTyped

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1401 · function

```
int32 UCustomizableObjectPrivate::FindParameterTyped(const FString & Name,EMutableParameterType Type) const
```

AST · строки 1401–1412

```
1403 Если (const FMutableParameterIndex* Found = ParameterPropertiesLookupTable.Find(Name))
1405   Если (ParameterProperties[Found->Index].Type == Type)
1407     Возвращает Found->TypedIndex
1411 Возвращает INDEX_NONE
```

<a id="sym-517605"></a>

## UCustomizableObjectPrivate::FindIntParameterValue

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1415 · function

```
int32 UCustomizableObjectPrivate::FindIntParameterValue(int32 ParamIndex,const FString & Value) const
```

AST · строки 1415–1441

```
1417 Объявляет — int32 MinValueIndex = INDEX_NONE;
1419 Если (ParamIndex >= 0 && ParamIndex < ParameterProperties.Num())
1421   Объявляет — const TArray<FMutableModelParameterValue>& PossibleValues = ParameterProperties[ParamIndex].PossibleValues;
1422   Если (PossibleValues.Num())
1424     Записывает в MinValueIndex значение PossibleValues[0].Value
1426     Цикл — for (int32 OrderValue = 0; OrderValue < PossibleValues.Num(); ++OrderValue)
1428       Объявляет — const FString& Name = PossibleValues[OrderValue].Name;
1430       Если (Name == Value)
1432         Объявляет — int32 CorrectedValue = OrderValue + MinValueIndex;
1433         Вызывает check(PossibleValues[OrderValue].Value == CorrectedValue)
1434         Возвращает CorrectedValue
1440 Возвращает MinValueIndex
```

<a id="sym-517606"></a>

## UCustomizableObject::GetParameterUIMetadata

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1444 · function

```
FMutableParamUIMetadata UCustomizableObject::GetParameterUIMetadata(const FString & ParamName) const
```

AST · строки 1444–1453

```
1446 Если (const UModelResources* ModelResources = Private->GetModelResources())
1448   Объявляет — const FMutableParameterData* ParameterData = ModelResources->ParameterUIDataMap.Find(ParamName);
1449   Возвращает ParameterData ? ParameterData->ParamUIMetadata : FMutableParamUIMetadata()
1452 Возвращает FMutableParamUIMetadata()
```

<a id="sym-517607"></a>

## UCustomizableObject::GetEnumParameterValueUIMetadata

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1456 · function

```
FMutableParamUIMetadata UCustomizableObject::GetEnumParameterValueUIMetadata(const FString & ParamName,const FString & OptionName) const
```

AST · строки 1456–1479

```
1458 Объявляет — const UModelResources* ModelResources = Private->GetModelResources();
1459 Если (!ModelResources)
1461   Возвращает FMutableParamUIMetadata()
1464 Объявляет — const int32 ParameterIndex = GetPrivate()->FindParameter(ParamName);
1465 Если (ParameterIndex == INDEX_NONE)
1467   Возвращает FMutableParamUIMetadata()
1470 Если (const FMutableParameterData* ParameterData = ModelResources->ParameterUIDataMap.Find(ParamName))
1472   Если (const FIntegerParameterUIData* IntegerParameterUIData = ParameterData->ArrayIntegerParameterOption.Find(OptionName))
1474     Возвращает IntegerParameterUIData->ParamUIMetadata
1478 Возвращает FMutableParamUIMetadata()
```

<a id="sym-517608"></a>

## UCustomizableObject::GetEnumParameterGroupType

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1482 · function

```
ECustomizableObjectGroupType UCustomizableObject::GetEnumParameterGroupType(const FString & ParamName) const
```

AST · строки 1482–1502

```
1484 Объявляет — const UModelResources* ModelResources = Private->GetModelResources();
1485 Если (!ModelResources)
1487   Возвращает ECustomizableObjectGroupType::COGT_TOGGLE
1490 Объявляет — const int32 ParameterIndex = GetPrivate()->FindParameter(ParamName);
1491 Если (ParameterIndex == INDEX_NONE)
1493   Возвращает ECustomizableObjectGroupType::COGT_TOGGLE
1496 Если (const FMutableParameterData* ParameterData = ModelResources->ParameterUIDataMap.Find(ParamName))
1498   Возвращает ParameterData->IntegerParameterGroupType
1501 Возвращает ECustomizableObjectGroupType::COGT_TOGGLE
```

<a id="sym-517609"></a>

## UCustomizableObject::GetStateUIMetadata

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1505 · function

```
FMutableStateUIMetadata UCustomizableObject::GetStateUIMetadata(const FString & StateName) const
```

AST · строки 1505–1516

```
1507 Если (const UModelResources* ModelResources = Private->GetModelResources())
1509   Если (const FMutableStateData* StateData = ModelResources->StateUIDataMap.Find(StateName))
1511     Возвращает StateData->StateUIMetadata
1515 Возвращает FMutableStateUIMetadata()
```

<a id="sym-517610"></a>

## GetTypeHash

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1521 · function

```
uint32 GetTypeHash(const FIntegerParameterOptionKey & Key)
```

AST · строки 1521–1526

```
1523 Объявляет — uint32 Hash = GetTypeHash(Key.ParameterName);
1524 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Key.ParameterOption))
1525 Возвращает Hash
```

<a id="sym-517611"></a>

## UCustomizableObject::GetEnumParameterValueDataTable

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1528 · function

```
TArray<TSoftObjectPtr<UDataTable>> UCustomizableObject::GetEnumParameterValueDataTable(const FString & ParamName,const FString & ValueName)
```

AST · строки 1528–1539

```
1530 Если (const UModelResources* LocalModelResources = GetPrivate()->GetModelResources())
1532   Если (const FIntegerParameterOptionDataTable* Result = LocalModelResources->IntParameterOptionDataTable.Find({ ParamName, ValueName }))
1534     Возвращает Result->DataTables.Array()
1538 Возвращает {}
```

<a id="sym-517612"></a>

## UCustomizableObject::GetFloatParameterDefaultValue

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1543 · function

```
float UCustomizableObject::GetFloatParameterDefaultValue(const FString & InParameterName) const
```

AST · строки 1543–1560

```
1545 Объявляет — const int32 ParameterIndex = GetPrivate()->FindParameter(InParameterName);
1546 Если (ParameterIndex == INDEX_NONE)
1548   Вызывает UE_LOGF(LogMutable, Error, "Tried to access the default value of the nonexistent float parameter [%ls] in the CustomizableObject [%ls].", *InParameterName, *GetName())
1549   Возвращает FCustomizableObjectFloatParameterValue::DEFAULT_PARAMETER_VALUE
1552 Объявляет — const TSharedPtr<const UE::Mutable::Private::FModel>& Model = GetPrivate()->GetModel();
1553 Если (!Model)
1555   Вызывает checkNoEntry()
1556   Возвращает FCustomizableObjectFloatParameterValue::DEFAULT_PARAMETER_VALUE
1559 Возвращает Model->GetFloatDefaultValue(ParameterIndex)
```

<a id="sym-517613"></a>

## UCustomizableObject::GetEnumParameterDefaultValue

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1563 · function

```
int32 UCustomizableObject::GetEnumParameterDefaultValue(const FString & InParameterName) const
```

AST · строки 1563–1580

```
1565 Объявляет — const int32 ParameterIndex = GetPrivate()->FindParameter(InParameterName);
1566 Если (ParameterIndex == INDEX_NONE)
1568   Вызывает UE_LOGF(LogMutable, Error, "Tried to access the default value of the nonexistent integer parameter [%ls] in the CustomizableObject [%ls].", *InParameterName, *GetName())
1569   Возвращает FCustomizableObjectIntParameterValue::DEFAULT_PARAMETER_VALUE
1572 Объявляет — const TSharedPtr<const UE::Mutable::Private::FModel>& Model = GetPrivate()->GetModel();
1573 Если (!Model)
1575   Вызывает checkNoEntry()
1576   Возвращает FCustomizableObjectIntParameterValue::DEFAULT_PARAMETER_VALUE
1579 Возвращает Model->GetIntDefaultValue(ParameterIndex)
```

<a id="sym-517614"></a>

## UCustomizableObject::GetBoolParameterDefaultValue

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1583 · function

```
bool UCustomizableObject::GetBoolParameterDefaultValue(const FString & InParameterName) const
```

AST · строки 1583–1600

```
1585 Объявляет — const int32 ParameterIndex = GetPrivate()->FindParameter(InParameterName);
1586 Если (ParameterIndex == INDEX_NONE)
1588   Вызывает UE_LOGF(LogMutable, Error, "Tried to access the default value of the nonexistent boolean parameter [%ls] in the CustomizableObject [%ls].", *InParameterName, *GetName())
1589   Возвращает FCustomizableObjectBoolParameterValue::DEFAULT_PARAMETER_VALUE
1592 Объявляет — const TSharedPtr<const UE::Mutable::Private::FModel>& Model = GetPrivate()->GetModel();
1593 Если (!Model)
1595   Вызывает checkNoEntry()
1596   Возвращает FCustomizableObjectBoolParameterValue::DEFAULT_PARAMETER_VALUE
1599 Возвращает Model->GetBoolDefaultValue(ParameterIndex)
```

<a id="sym-517615"></a>

## UCustomizableObject::GetColorParameterDefaultValue

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1603 · function

```
FLinearColor UCustomizableObject::GetColorParameterDefaultValue(const FString & InParameterName) const
```

Возвращает результат GetVectorParameterDefaultValue с аргументами InParameterName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1603–1606

```
1605 Возвращает GetVectorParameterDefaultValue(InParameterName)
```

<a id="sym-517616"></a>

## UCustomizableObject::GetVectorParameterDefaultValue

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1609 · function

```
FVector4f UCustomizableObject::GetVectorParameterDefaultValue(const FString & ParameterName) const
```

AST · строки 1609–1629

```
1611 Объявляет — const int32 ParameterIndex = GetPrivate()->FindParameter(ParameterName);
1612 Если (ParameterIndex == INDEX_NONE)
1614   Вызывает UE_LOGF(LogMutable, Error, "Tried to access the default value of the nonexistent color parameter [%ls] in the CustomizableObject [%ls].", *ParameterName, *GetName())
1615   Возвращает FCustomizableObjectVectorParameterValue::DEFAULT_PARAMETER_VALUE
1618 Объявляет — const TSharedPtr<const UE::Mutable::Private::FModel>& Model = GetPrivate()->GetModel();
1619 Если (!Model)
1621   Вызывает checkNoEntry()
1622   Возвращает FCustomizableObjectVectorParameterValue::DEFAULT_PARAMETER_VALUE
1625 Объявляет — FVector4f Value;
1626 Вызывает Model->GetColorDefaultValue(ParameterIndex, Value)
1628 Возвращает Value
```

<a id="sym-517617"></a>

## UCustomizableObject::GetTransformParameterDefaultValue

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1632 · function

```
FTransform UCustomizableObject::GetTransformParameterDefaultValue(const FString & InParameterName) const
```

AST · строки 1632–1651

```
1634 Объявляет — const int32 ParameterIndex = GetPrivate()->FindParameter(InParameterName);
1635 Если (ParameterIndex == INDEX_NONE)
1637   Вызывает UE_LOGF(LogMutable, Error, "Tried to access the default value of the nonexistent color parameter [%ls] in the CustomizableObject [%ls].", *InParameterName, *GetName())
1638   Возвращает FCustomizableObjectTransformParameterValue::DEFAULT_PARAMETER_VALUE
1641 Объявляет — const TSharedPtr<const UE::Mutable::Private::FModel>& Model = GetPrivate()->GetModel();
1642 Если (!Model)
1644   Вызывает checkNoEntry()
1645   Возвращает FCustomizableObjectTransformParameterValue::DEFAULT_PARAMETER_VALUE
1648 Объявляет — const FMatrix44f Matrix = Model->GetMatrixDefaultValue(ParameterIndex);
1650 Возвращает FTransform(FMatrix(Matrix))
```

<a id="sym-517618"></a>

## UCustomizableObject::GetProjectorParameterDefaultValue

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1654 · function

```
FCustomizableObjectProjector UCustomizableObject::GetProjectorParameterDefaultValue(const FString & InParameterName) const
```

AST · строки 1654–1676

```
1656 Объявляет — const int32 ParameterIndex = GetPrivate()->FindParameter(InParameterName);
1657 Если (ParameterIndex == INDEX_NONE)
1659   Вызывает UE_LOGF(LogMutable, Error, "Tried to access the default value of the nonexistent projector [%ls] in the CustomizableObject [%ls].", *InParameterName, *GetName())
1660   Возвращает FCustomizableObjectProjectorParameterValue::DEFAULT_PARAMETER_VALUE
1663 Объявляет — const TSharedPtr<const UE::Mutable::Private::FModel>& Model = GetPrivate()->GetModel();
1664 Если (!Model)
1666   Вызывает checkNoEntry()
1667   Возвращает FCustomizableObjectProjectorParameterValue::DEFAULT_PARAMETER_VALUE
1670 Объявляет — FCustomizableObjectProjector Value;
1671 Объявляет — UE::Mutable::Private::EProjectorType Type;
1672 Вызывает Model->GetProjectorDefaultValue(ParameterIndex, &Type, &Value.Position, &Value.Direction, &Value.Up, &Value.Scale, &Value.Angle)
1673 Записывает в Value.ProjectionType значение ProjectorUtils::GetEquivalentProjectorType(Type)
1675 Возвращает Value
```

<a id="sym-517619"></a>

## UCustomizableObject::GetTextureParameterDefaultValue

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1679 · function

```
UTexture * UCustomizableObject::GetTextureParameterDefaultValue(const FString & ParameterName) const
```

AST · строки 1679–1683

```
1681 Объявляет — const TObjectPtr<UTexture>* Result = GetPrivate()->GetModelResources()->TextureParameterDefaultValues.Find(ParameterName);
1682 Возвращает Result ? *Result : nullptr
```

<a id="sym-517620"></a>

## UCustomizableObject::GetMaterialParameterDefaultValue

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1686 · function

```
UMaterialInterface * UCustomizableObject::GetMaterialParameterDefaultValue(const FString & ParameterName) const
```

AST · строки 1686–1690

```
1688 Объявляет — const TObjectPtr<UMaterialInterface>* Result = GetPrivate()->GetModelResources()->MaterialParameterDefaultValues.Find(ParameterName);
1689 Возвращает Result ? *Result : nullptr
```

<a id="sym-517621"></a>

## UCustomizableObject::GetSkeletalMeshParameterDefaultValue

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1693 · function

```
USkeletalMesh * UCustomizableObject::GetSkeletalMeshParameterDefaultValue(const FString & ParameterName) const
```

AST · строки 1693–1697

```
1695 Объявляет — const TObjectPtr<USkeletalMesh>* Result = GetPrivate()->GetModelResources()->SkeletalMeshParameterDefaultValues.Find(ParameterName);
1696 Возвращает Result ? *Result : nullptr
```

<a id="sym-517622"></a>

## UCustomizableObject::GetExternalTypeParameterDefaultValue

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1700 · function

```
FInstancedStruct UCustomizableObject::GetExternalTypeParameterDefaultValue(const FString & ParameterName) const
```

AST · строки 1700–1718

```
1702 Объявляет — const UModelResources& ModelResources = GetPrivate()->GetModelResourcesChecked();
1704 Если (const FInstancedStruct* Result = ModelResources.ExternalTypeParameterDefaultValues.Find(ParameterName))
1706   Возвращает *Result
1709 Если (const TObjectPtr<const UScriptStruct>* Result = ModelResources.ExternalTypeParameterTypes.Find(ParameterName))
1711   Объявляет — FInstancedStruct InstancedStruct;
1712   Вызывает InstancedStruct.InitializeAs(Result->Get())
1714   Возвращает InstancedStruct
1717 Возвращает FCustomizableObjectExternalTypeParameterValue::DEFAULT_PARAMETER_VALUE
```

<a id="sym-517623"></a>

## UCustomizableObject::IsParameterMultidimensional

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1721 · function

```
bool UCustomizableObject::IsParameterMultidimensional(const FString & InParameterName) const
```

AST · строки 1721–1731

```
1723 Объявляет — const int32 ParameterIndex = GetPrivate()->FindParameter(InParameterName);
1724 Если (ParameterIndex == INDEX_NONE)
1726   Вызывает UE_LOGF(LogMutable, Error, "Tried to access the default value of the nonexistent parameter [%ls] in the CustomizableObject [%ls].", *InParameterName, *GetName())
1727   Возвращает false
1730 Возвращает GetPrivate()->IsParameterMultidimensional(ParameterIndex)
```

<a id="sym-517624"></a>

## UCustomizableObject::Compile

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1734 · function

```
void UCustomizableObject::Compile(const FCompileParams & Params)
```

AST · строки 1734–1749

```
1736 Если (ICustomizableObjectEditorModule* EditorModule = ICustomizableObjectEditorModule::Get())
1738   Вызывает EditorModule->CompileCustomizableObject(*this, &Params, false, true)
1740 Иначе
1742   Объявляет — FCompileCallbackParams CallbackParams;
1743   Записывает в CallbackParams.bRequestFailed значение true
1744   Записывает в CallbackParams.bCompiled значение IsCompiled()
1746   Вызывает Params.Callback.ExecuteIfBound(CallbackParams)
1747   Вызывает Params.CallbackNative.ExecuteIfBound(CallbackParams)
```

<a id="sym-517625"></a>

## UCustomizableObjectPrivate::IsParameterMultidimensional

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1752 · function

```
bool UCustomizableObjectPrivate::IsParameterMultidimensional(const int32 & InParamIndex) const
```

AST · строки 1752–1762

```
1754 Вызывает check(InParamIndex != INDEX_NONE)
1756 Если (const TSharedPtr<const UE::Mutable::Private::FModel>& Model = GetModel())
1758   Возвращает Model->IsParameterMultidimensional(InParamIndex)
1761 Возвращает false
```

<a id="sym-517626"></a>

## UCustomizableObjectPrivate::ApplyStateForcedValuesToParameters

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1765 · function

```
void UCustomizableObjectPrivate::ApplyStateForcedValuesToParameters(FCustomizableObjectInstanceDescriptor & Descriptor)
```

AST · строки 1765–1800

```
1767 Объявляет — const UModelResources* LocalModelResources = GetModelResources();
1768 Если (!LocalModelResources)
1770   Завершает вызов без значения
1773 Объявляет — const FString& StateName = Descriptor.GetCurrentState();
1774 Объявляет — const FMutableStateData* StateData = LocalModelResources->StateUIDataMap.Find(StateName);
1775 Если (!StateData)
1777   Завершает вызов без значения
1780 Перебор — for (FCustomizableObjectIntParameterValue& IntParameter : Descriptor.IntParameters)
1782   Если (const FString* Result = StateData->ForcedParameterValues.Find(IntParameter.ParameterName))
1784     Записывает в IntParameter.ParameterValueName значение *Result
1786     Перебор — for (FString& Range : IntParameter.ParameterRangeValueNames)
1788       Записывает в Range значение *Result
1793 Перебор — for (FCustomizableObjectBoolParameterValue& BoolParameter : Descriptor.BoolParameters)
1795   Если (const FString* Result = StateData->ForcedParameterValues.Find(BoolParameter.ParameterName))
1797     Записывает в BoolParameter.ParameterValue значение Result->ToBool()
```

<a id="sym-517627"></a>

## FSkeletalMeshCache::Get

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1807 · function

```
TStrongObjectPtr<UCustomizableObjectSkeletalMesh> FSkeletalMeshCache::Get(const UE::Mutable::Private::FSkeletalMeshId & Key)
```

AST · строки 1807–1819

```
1809 Объявляет — UE::TScopeLock<UE::FMutex> LockGuard(Lock);
1811 Объявляет — const TWeakObjectPtr<UCustomizableObjectSkeletalMesh>* Result = GeneratedSkeletalMeshes.Find(Key);
1812 Если (!Result)
1814   Возвращает {}
1817 Объявляет — bool bWasPinSuccessful = false;
1818 Возвращает Result->TryPin(bWasPinSuccessful)
```

<a id="sym-517628"></a>

## FSkeletalMeshCache::Add

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1822 · function

```
void FSkeletalMeshCache::Add(const UE::Mutable::Private::FSkeletalMeshId & Key,UCustomizableObjectSkeletalMesh * Value)
```

AST · строки 1822–1832

```
1824 Если (!Value)
1826   Завершает вызов без значения
1829 Объявляет — UE::TScopeLock<UE::FMutex> LockGuard(Lock);
1831 Вызывает GeneratedSkeletalMeshes.Add(Key, TWeakObjectPtr(Value))
```

<a id="sym-517629"></a>

## FSkeletalMeshCache::Clear

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1835 · function

```
void FSkeletalMeshCache::Clear()
```

AST · строки 1835–1840

```
1837 Объявляет — UE::TScopeLock<UE::FMutex> LockGuard(Lock);
1839 Вызывает GeneratedSkeletalMeshes.Empty()
```

<a id="sym-517630"></a>

## FSkeletonCache::Get

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1843 · function

```
USkeleton * FSkeletonCache::Get(const TArray<FName> & Key)
```

AST · строки 1843–1847

```
1845 Объявляет — const TWeakObjectPtr<USkeleton>* Result = MergedSkeletons.Find(Key);
1846 Возвращает Result ? Result->Get() : nullptr
```

<a id="sym-517631"></a>

## FSkeletonCache::Add

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1850 · function

```
void FSkeletonCache::Add(const TArray<FName> & Key,USkeleton * Value)
```

AST · строки 1850–1867

```
1852 Если (!Value)
1854   Завершает вызов без значения
1857 Вызывает MergedSkeletons.Add(Key, Value)
1860 Цикл — for (auto SkeletonIterator = MergedSkeletons.CreateIterator(); SkeletonIterator; ++SkeletonIterator)
1862   Если (SkeletonIterator.Value().IsStale())
1864     Вызывает SkeletonIterator.RemoveCurrent()
```

<a id="sym-517632"></a>

## FSkeletonCache::Clear

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1870 · function

```
void FSkeletonCache::Clear()
```

Передаёт управление MergedSkeletons.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1870–1873

```
1872 Вызывает MergedSkeletons.Empty()
```

<a id="sym-517633"></a>

## FTextureCache::Get

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1876 · function

```
TStrongObjectPtr<UTexture2D> FTextureCache::Get(const FId & Key)
```

AST · строки 1876–1888

```
1878 Объявляет — UE::TScopeLock<UE::FMutex> LockGuard(Lock);
1880 Объявляет — const TWeakObjectPtr<UTexture2D>* FoundTexture = GeneratedTextures.Find(Key);
1881 Если (!FoundTexture)
1883   Возвращает TStrongObjectPtr<UTexture2D>()
1886 Объявляет — bool bWasPinSuccessful = false;
1887 Возвращает FoundTexture->TryPin(bWasPinSuccessful)
```

<a id="sym-517634"></a>

## FTextureCache::Add

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1891 · function

```
void FTextureCache::Add(const FId & Key,UTexture2D * Value)
```

AST · строки 1891–1912

```
1893 Если (!Value)
1895   Завершает вызов без значения
1899 Объявляет — UE::TScopeLock<UE::FMutex> LockGuard(Lock);
1901 Вызывает GeneratedTextures.Add(Key, Value)
1904 Цикл — for (auto SkeletonIterator = GeneratedTextures.CreateIterator(); SkeletonIterator; ++SkeletonIterator)
1906   Если (SkeletonIterator.Value().IsStale())
1908     Вызывает SkeletonIterator.RemoveCurrent()
```

<a id="sym-517635"></a>

## FTextureCache::Remove

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1915 · function

```
void FTextureCache::Remove(const UTexture2D & Value)
```

AST · строки 1915–1927

```
1917 Объявляет — UE::TScopeLock<UE::FMutex> LockGuard(Lock);
1919 Цикл — for (auto It = GeneratedTextures.CreateIterator(); It; ++It)
1921   Если (It->Value.Get() == &Value)
1923     Вызывает It.RemoveCurrent()
1924     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-517636"></a>

## FTextureCache::Clear

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1930 · function

```
void FTextureCache::Clear()
```

AST · строки 1930–1935

```
1932 Объявляет — UE::TScopeLock<UE::FMutex> LockGuard(Lock);
1934 Вызывает GeneratedTextures.Empty()
```

<a id="sym-517637"></a>

## operator <<

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1938 · function

```
FArchive & operator <<(FArchive & Ar,FIntegerParameterUIData & Struct)
```

Границы Ctags · строки 1938–1943

```
1940 Операция — Ar << Struct.ParamUIMetadata
1942 Возвращает Ar
```

<a id="sym-517638"></a>

## operator <<

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1946 · function

```
FArchive & operator <<(FArchive & Ar,FMutableParameterData & Struct)
```

Границы Ctags · строки 1946–1954

```
1948 Операция — Ar << Struct.ParamUIMetadata
1949 Операция — Ar << Struct.Type
1950 Операция — Ar << Struct.ArrayIntegerParameterOption
1951 Операция — Ar << Struct.IntegerParameterGroupType
1953 Возвращает Ar
```

<a id="sym-517639"></a>

## operator <<

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1957 · function

```
FArchive & operator <<(FArchive & Ar,FMutableStateData & Struct)
```

Границы Ctags · строки 1957–1966

```
1959 Операция — Ar << Struct.StateUIMetadata
1960 Операция — Ar << Struct.bLiveUpdateMode
1961 Операция — Ar << Struct.bDisableMeshStreaming
1962 Операция — Ar << Struct.bDisableTextureStreaming
1963 Операция — Ar << Struct.ForcedParameterValues
1965 Возвращает Ar
```

<a id="sym-517640"></a>

## FModelStreamableBulkData::Serialize

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1969 · function

```
void FModelStreamableBulkData::Serialize(FArchive & Ar,UObject * Owner,bool bCooked)
```

AST · строки 1969–1987

```
1971 Вызывает MUTABLE_CPUPROFILER_SCOPE(FModelStreamableBulkData::Serialize)
1973 Операция — Ar << ModelStreamables
1975 Если (bCooked)
1977   Объявляет — int32 NumBulkDatas = StreamableBulkData.Num();
1978   Операция — Ar << NumBulkDatas
1980   Вызывает StreamableBulkData.SetNum(NumBulkDatas)
1982   Перебор — for (FByteBulkData& BulkData : StreamableBulkData)
1984     Вызывает BulkData.Serialize(Ar, Owner)
```

<a id="sym-517641"></a>

## UModelStreamableData::UModelStreamableData

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1990 · function

```
UModelStreamableData::UModelStreamableData()
```

AST · строки 1990–1993

```
1992 Записывает в StreamingData значение MakeShared<FModelStreamableBulkData>()
```

<a id="sym-517642"></a>

## UModelStreamableData::Serialize

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 1996 · function

```
void UModelStreamableData::Serialize(FArchive & Ar)
```

AST · строки 1996–2008

```
1998 Вызывает Super::Serialize(Ar)
2000 Объявляет — bool bCooked = Ar.IsCooking();
2001 Операция — Ar << bCooked
2003 Если (bCooked && !IsTemplate() && !Ar.IsCountingMemory())
2005   Вызывает check(StreamingData)
2006   Вызывает StreamingData->Serialize(Ar, GetOutermostObject(), bCooked)
```

<a id="sym-517643"></a>

## UModelStreamableData::PostLoad

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 2010 · function

```
void UModelStreamableData::PostLoad()
```

AST · строки 2010–2021

```
2012 Вызывает Super::PostLoad()
2014 Если (StreamingData)
2016   Объявляет — const FString OutermostName = GetOutermost()->GetName();
2017   Объявляет — FString PackageFilename = FPackageName::LongPackageNameToFilename(OutermostName);
2018   Вызывает FPaths::MakeStandardFilename(PackageFilename)
2019   Записывает в StreamingData->FullFilePath значение PackageFilename
```

<a id="sym-517644"></a>

## UCustomizableObjectPrivate::PostLoad

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 2024 · function

```
void UCustomizableObjectPrivate::PostLoad()
```

AST · строки 2024–2032

```
2026 Вызывает Super::PostLoad()
2028 Если (SerializedModel)
2030   Вызывает SetModel(SerializedModel, FGuid(), false)
```

<a id="sym-517645"></a>

## UCustomizableObjectPrivate::SetModel

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 2035 · function

```
void UCustomizableObjectPrivate::SetModel(const TSharedPtr<UE::Mutable::Private::FModel> & Model,const FGuid Id,bool bIsCooking)
```

AST с фрагментами · строки 2035–2110

```
2037 Если (MutableModel == Model #if WITH_EDITOR && Identifier == Id #endif )
2043   Завершает вызов без значения
2046 Ветка препроцессора — #if WITH_EDITOR
2047   Если (MutableModel)
2049     Вызывает MutableModel->Invalidate()
2052   Записывает в Identifier значение Id
2055 Записывает в MutableModel значение Model
2057 Если (Model)
2059   Объявляет — UModelResources* LocalModelResources = nullptr;
2060   Ветка препроцессора — #if WITH_EDITORONLY_DATA
2061     Записывает в LocalModelResources значение GetModelResources(bIsCooking)
2062     Ветка препроцессора — #else
2063       Записывает в LocalModelResources значение GetModelResources()
2065   Вызывает check(LocalModelResources)
2067   Объявляет — UE::Mutable::Private::FProgram& Program = MutableModel->GetProgram();
2068   Записывает в Program.ExternalOperationProvider значение MakeShared<UE::Mutable::Private::FExternalOperationProvider>(*LocalModelResources)
2070   Перебор — for (UE::Mutable::Private::FParameterDesc& Parameter : Program.Parameters)
2072     Выбор ветви — switch (Parameter.Type)
2074       Ветка UE::Mutable::Private::EParameterType::Texture
2075         Вызывает Parameter.DefaultValue.Set<UE::Mutable::Private::FParamTextureType>(TStrongObjectPtr<UTexture>(LocalModelResources->TextureParameterDefaultValues[Parameter.Name]))
2076         Выходит из ближайшего цикла или switch — break;
2078       Ветка UE::Mutable::Private::EParameterType::SkeletalMesh
2079         Вызывает Parameter.DefaultValue.Set<UE::Mutable::Private::FParamSkeletalMeshType>(TStrongObjectPtr<USkeletalMesh>(LocalModelResources->SkeletalMeshParameterDefaultValues[Parameter.Name]))
2080         Выходит из ближайшего цикла или switch — break;
2082       Ветка UE::Mutable::Private::EParameterType::Material
2083         Вызывает Parameter.DefaultValue.Set<UE::Mutable::Private::FParamMaterialType>(TStrongObjectPtr<UMaterialInterface>(LocalModelResources->MaterialParameterDefaultValues[Parameter.Name]))
2084         Выходит из ближайшего цикла или switch — break;
2086       Ветка UE::Mutable::Private::EParameterType::InstancedStruct
2087         Вызывает Parameter.DefaultValue.Set<UE::Mutable::Private::FParamInstancedStructType>(UE::Mutable::Private::MakeManaged<FInstancedStruct>(LocalModelResources->ExternalTypeParameterDefaultValues[Parameter.Name]))
2088         Выходит из ближайшего цикла или switch — break;
2090       Ветка UE::Mutable::Private::EParameterType::Matrix
2091       Ветка UE::Mutable::Private::EParameterType::String
2092       Ветка UE::Mutable::Private::EParameterType::None
2093       Ветка UE::Mutable::Private::EParameterType::Bool
2094       Ветка UE::Mutable::Private::EParameterType::Int
2095       Ветка UE::Mutable::Private::EParameterType::Float
2096       Ветка UE::Mutable::Private::EParameterType::Color
2097       Ветка UE::Mutable::Private::EParameterType::Projector
2098         Выходит из ближайшего цикла или switch — break;
2099       Ветка default
2100         Вызывает unimplemented()
2106 Вызывает UpdateParameterPropertiesFromModel(Model)
2108 Операция — using EState = FCustomizableObjectStatus::EState;
2109 Вызывает Status.NextState(Model ? EState::ModelLoaded : EState::NoModel)
```

<a id="sym-517646"></a>

## UCustomizableObjectPrivate::GetModel

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 2113 · function

```
const TSharedPtr<UE::Mutable::Private::FModel,ESPMode::ThreadSafe> & UCustomizableObjectPrivate::GetModel()
```

Границы Ctags · строки 2113–2116

```
2115 Возвращает MutableModel
```

<a id="sym-517647"></a>

## UCustomizableObjectPrivate::GetModel

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 2119 · function

```
const TSharedPtr<const UE::Mutable::Private::FModel,ESPMode::ThreadSafe> UCustomizableObjectPrivate::GetModel() const
```

AST · строки 2119–2122

```
2121 Возвращает MutableModel
```

<a id="sym-517648"></a>

## UCustomizableObjectPrivate::SetModelStreamableBulkData

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 2125 · function

```
void UCustomizableObjectPrivate::SetModelStreamableBulkData(const TSharedPtr<FModelStreamableBulkData> & StreamableData,bool bIsCooking)
```

AST · строки 2125–2140

```
2127 Если (bIsCooking)
2129   Если (!ModelStreamableData)
2131     Записывает в ModelStreamableData значение NewObject<UModelStreamableData>(GetOuter())
2134   Записывает в ModelStreamableData->StreamingData значение StreamableData
2136 Иначе
2138   Записывает в ModelStreamableDataEditor значение StreamableData
```

<a id="sym-517649"></a>

## UCustomizableObjectPrivate::GetModelStreamableBulkData

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 2143 · function

```
TSharedPtr<FModelStreamableBulkData> UCustomizableObjectPrivate::GetModelStreamableBulkData(bool bIsCooking) const
```

AST · строки 2143–2155

```
2145 Ветка препроцессора — #if WITH_EDITOR
2146   Если (bIsCooking)
2148     Возвращает ModelStreamableData ? ModelStreamableData->StreamingData : nullptr
2151   Возвращает ModelStreamableDataEditor
2152   Ветка препроцессора — #else
2153     Возвращает ModelStreamableData ? ModelStreamableData->StreamingData : nullptr
```

<a id="sym-517650"></a>

## UCustomizableObjectPrivate::GetModelResources

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 2158 · function

```
UModelResources * UCustomizableObjectPrivate::GetModelResources()
```

AST · строки 2158–2162

```
2160 Объявляет — const UCustomizableObjectPrivate* ConstThis = this;
2161 Возвращает const_cast<UModelResources*>(ConstThis->GetModelResources())
```

<a id="sym-517651"></a>

## UCustomizableObjectPrivate::GetModelResources

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 2165 · function

```
const UModelResources * UCustomizableObjectPrivate::GetModelResources() const
```

AST · строки 2165–2172

```
2167 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2168   Возвращает ModelResourcesEditor
2169   Ветка препроцессора — #else
2170     Возвращает ModelResources
```

<a id="sym-517652"></a>

## UCustomizableObjectPrivate::GetModelResourcesChecked

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 2175 · function

```
UModelResources & UCustomizableObjectPrivate::GetModelResourcesChecked()
```

Границы Ctags · строки 2175–2179

```
2177 Объявляет — const UCustomizableObjectPrivate* ConstThis = this;
2178 Возвращает *const_cast<UModelResources*>(&ConstThis->GetModelResourcesChecked())
```

<a id="sym-517653"></a>

## UCustomizableObjectPrivate::GetModelResourcesChecked

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 2182 · function

```
const UModelResources & UCustomizableObjectPrivate::GetModelResourcesChecked() const
```

Границы Ctags · строки 2182–2188

```
2184 Объявляет — const UModelResources* LocalModelResources = GetModelResources();
2185 Вызывает check(LocalModelResources)
2187 Возвращает *LocalModelResources
```

<a id="sym-517654"></a>

## UCustomizableObjectPrivate::GetModelResources

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 2192 · function

```
UModelResources * UCustomizableObjectPrivate::GetModelResources(bool bIsCooking)
```

AST · строки 2192–2196

```
2194 Объявляет — const UCustomizableObjectPrivate* ConstThis = this;
2195 Возвращает const_cast<UModelResources*>(ConstThis->GetModelResources(bIsCooking))
```

<a id="sym-517655"></a>

## UCustomizableObjectPrivate::GetModelResources

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 2199 · function

```
const UModelResources * UCustomizableObjectPrivate::GetModelResources(bool bIsCooking) const
```

Выбирает возвращаемое выражение по условию bIsCooking. При истинном условии вычисляется ModelResources, при ложном — ModelResourcesEditor.

AST · строки 2199–2202

```
2201 Возвращает bIsCooking ? ModelResources : ModelResourcesEditor
```

<a id="sym-517656"></a>

## UCustomizableObjectPrivate::SetModelResources

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 2205 · function

```
void UCustomizableObjectPrivate::SetModelResources(UModelResources * InModelResources,bool bIsCooking)
```

AST · строки 2205–2215

```
2207 Если (bIsCooking)
2209   Записывает в ModelResources значение InModelResources
2211 Иначе
2213   Записывает в ModelResourcesEditor значение InModelResources
```

<a id="sym-517657"></a>

## UCustomizableObjectPrivate::IsCompilationOutOfDate

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 2220 · function

```
bool UCustomizableObjectPrivate::IsCompilationOutOfDate(bool bSkipIndirectReferences,TArray<FName> & OutOfDatePackages,TArray<FName> & AddedPackages,TArray<FName> & RemovedPackages,bool & bReleaseVersionDiff) const
```

AST · строки 2220–2228

```
2222 Если (const ICustomizableObjectEditorModule* Module = ICustomizableObjectEditorModule::Get())
2224   Возвращает Module->IsCompilationOutOfDate(*GetPublic(), bSkipIndirectReferences, OutOfDatePackages, AddedPackages, RemovedPackages, bReleaseVersionDiff)
2227 Возвращает false
```

<a id="sym-517658"></a>

## UCustomizableObjectPrivate::GetCustomizableObjectClassTags

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 2232 · function

```
TArray<FString> & UCustomizableObjectPrivate::GetCustomizableObjectClassTags()
```

Границы Ctags · строки 2232–2235

```
2234 Возвращает GetPublic()->CustomizableObjectClassTags
```

<a id="sym-517659"></a>

## UCustomizableObjectPrivate::GetPopulationClassTags

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 2238 · function

```
TArray<FString> & UCustomizableObjectPrivate::GetPopulationClassTags()
```

Границы Ctags · строки 2238–2241

```
2240 Возвращает GetPublic()->PopulationClassTags
```

<a id="sym-517660"></a>

## UCustomizableObjectPrivate::GetCustomizableObjectParametersTags

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 2244 · function

```
TMap<FString,FParameterTags> & UCustomizableObjectPrivate::GetCustomizableObjectParametersTags()
```

Границы Ctags · строки 2244–2247

```
2246 Возвращает GetPublic()->CustomizableObjectParametersTags
```

<a id="sym-517661"></a>

## UCustomizableObjectPrivate::GetSource

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 2251 · function

```
TObjectPtr<UEdGraph> & UCustomizableObjectPrivate::GetSource() const
```

Границы Ctags · строки 2251–2254

```
2253 Возвращает GetPublic()->Source
```

<a id="sym-517662"></a>

## UE::Mutable::Private::FFile::GetSize

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 2260 · function

```
uint64 UE::Mutable::Private::FFile::GetSize() const
```

AST · строки 2260–2268

```
2262 Объявляет — uint64 FileSize = 0;
2263 Перебор — for (const FBlock& Block : Blocks)
2265   Обновляет FileSize операцией += с Block.Size
2267 Возвращает FileSize
```

<a id="sym-517663"></a>

## UE::Mutable::Private::FFile::GetFileData

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 2271 · function

```
void UE::Mutable::Private::FFile::GetFileData(FMutableCachedPlatformData * PlatformData,TArray64<uint8> & DestData,bool bDropData)
```

AST · строки 2271–2293

```
2273 Вызывает check(PlatformData)
2275 Объявляет — const uint64 DestSize = DestData.Num();
2276 Объявляет — const int32 NumBlocks = Blocks.Num();
2278 Объявляет — const uint8* SourceData = nullptr;
2279 Если (DataType == EStreamableDataType::Model)
2281   Цикл — for (int32 BlockIndex = 0; BlockIndex < NumBlocks; ++BlockIndex)
2283     Объявляет — const FBlock& Block = Blocks[BlockIndex];
2284     Вызывает check(Block.Offset + Block.Size <= DestSize)
2285     Вызывает PlatformData->ModelStreamableData.Get(Block.Id, TArrayView64<uint8>(DestData.GetData() + Block.Offset, Block.Size), bDropData)
2287   Завершает вызов без значения
2289 Иначе
2291   Вызывает checkf(false, TEXT("Unknown file DataType found."))
```

<a id="sym-517664"></a>

## UE::Mutable::Private::FFileCategoryID::FFileCategoryID

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 2295 · function

```
UE::Mutable::Private::FFileCategoryID::FFileCategoryID(EStreamableDataType InDataType,uint16 InResourceType,uint16 InFlags)
```

AST · строки 2295–2300

```
2297 Записывает в DataType значение InDataType
2298 Записывает в ResourceType значение InResourceType
2299 Записывает в Flags значение InFlags
```

<a id="sym-517665"></a>

## UE::Mutable::Private::GetTypeHash

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 2302 · function

```
uint32 UE::Mutable::Private::GetTypeHash(const FFileCategoryID & Key)
```

AST · строки 2302–2308

```
2304 Объявляет — uint32 Hash = (uint32)Key.DataType;
2305 Записывает в Hash значение HashCombine(Hash, Key.ResourceType)
2306 Записывает в Hash значение HashCombine(Hash, Key.Flags)
2307 Возвращает Hash
```

<a id="sym-517666"></a>

## UE::Mutable::Private::FindOrAddCategory

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 2311 · function

```
TPair<FFileBucket &,FFileCategory &> UE::Mutable::Private::FindOrAddCategory(TArray<FFileBucket> & Buckets,FFileBucket & DefaultBucket,const FFileCategoryID CategoryID)
```

AST · строки 2311–2329

```
2314 Перебор — for (FFileBucket& Bucket : Buckets)
2316   Перебор — for (FFileCategory& Category : Bucket.Categories)
2318     Если (Category.Id == CategoryID)
2320       Возвращает TPair<FFileBucket&, FFileCategory&>(Bucket, Category)
2326 Объявляет — FFileCategory& Category = DefaultBucket.Categories.AddDefaulted_GetRef();
2327 Записывает в Category.Id значение CategoryID
2328 Возвращает TPair<FFileBucket&, FFileCategory&>(DefaultBucket, Category)
```

<a id="sym-517667"></a>

## UE::Mutable::Private::AddNode

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 2338 · function

```
void UE::Mutable::Private::AddNode(TMap<FFileCategoryID,FClassifyNode> & Nodes,int32 Slack,const FFileCategoryID & CategoryID,const FBlock & Block)
```

AST · строки 2338–2347

```
2340 Объявляет — FClassifyNode& Root = Nodes.FindOrAdd(CategoryID);
2341 Если (Root.Blocks.IsEmpty())
2343   Вызывает Root.Blocks.Reserve(Slack)
2346 Вызывает Root.Blocks.Add(Block)
```

<a id="sym-517668"></a>

## UE::Mutable::Private::GenerateBulkDataFilesListWithFileLimit

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 2349 · function

```
void UE::Mutable::Private::GenerateBulkDataFilesListWithFileLimit(FGuid ObjectId,TSharedPtr<const UE::Mutable::Private::FModel,ESPMode::ThreadSafe> Model,FModelStreamableBulkData & ModelStreamableBulkData,uint32 NumFilesPerBucket,bool bAllowFileCategoryOverride,bool bAllowSplit,const ITargetPlatform & TargetPlatform,TArray<FFile> & OutBulkDataFiles)
```

AST · строки 2349–2616

```
2359 Вызывает MUTABLE_CPUPROFILER_SCOPE(GenerateBulkDataFilesListWithFileLimit)
2361 Если (!Model)
2363   Завершает вызов без значения
2374 Объявляет — TArray<FFileBucket> FileBuckets;
2377 Объявляет — FFileBucket& DefaultBucket = FileBuckets.AddDefaulted_GetRef();
2378 Объявляет — FFileBucket& OptionalBucket = FileBuckets.AddDefaulted_GetRef();
2383 Вызывает DefaultBucket.Categories.Add({ FFileCategoryID(EStreamableDataType::Model, uint16(UE::Mutable::Private::EDataType::Mesh), 0), 0, 0, 0 })
2384 Вызывает DefaultBucket.Categories.Add({ FFileCategoryID(EStreamableDataType::Model, uint16(UE::Mutable::Private::EDataType::Image), 0), 0, 0, 0 })
2387 Вызывает OptionalBucket.Categories.Add({ FFileCategoryID(EStreamableDataType::Model, uint16(UE::Mutable::Private::EDataType::Image), uint16(EMutableFileFlags::HighRes)), 0, 0, 0})
2389 Объявляет — const int32 NumRoms = Model->GetProgram().GetRomCount();
2390 Цикл — for (int32 RomIndex = 0; RomIndex < NumRoms; ++RomIndex)
2392   Объявляет — const uint32 BlockSize = Model->GetProgram().GetRomSize(RomIndex);
2393   Объявляет — const uint16 BlockResourceType = Model->GetProgram().GetRomDataType(RomIndex) == ERomDataType::Mesh ? uint16(UE::Mutable::Private::EDataType::Mesh) : uint16(UE::Mutable::Private::EDataType::Image);
2394   Объявляет — const EMutableFileFlags BlockFlags = Model->GetProgram().IsRomHighRes(RomIndex) ? EMutableFileFlags::HighRes : EMutableFileFlags::None;
2396   Объявляет — FFileCategoryID CategoryID = { EStreamableDataType::Model, BlockResourceType, uint16(BlockFlags) };
2397   Объявляет — TPair<FFileBucket&, FFileCategory&> It = FindOrAddCategory(FileBuckets, DefaultBucket, CategoryID);
2398   Обновляет It.Key.DataSize операцией += с BlockSize
2399   Обновляет It.Value.DataSize операцией += с BlockSize
2405 Объявляет — TArray<FFileCategory> Categories;
2406 Объявляет — TArray<FFileCategoryOverride> FileCategoryOverrides;
2408 Объявляет — using namespace UE::DerivedData;
2409 Объявляет — FCacheKey DDCKey;
2411 Если (bAllowFileCategoryOverride)
2414   Объявляет — TArray<uint8> Bytes;
2415   Объявляет — FMemoryWriter Ar(Bytes, /*bIsPersistent=*/ true);
2417   Операция — Ar << ObjectId
2419   Объявляет — int32 CategoryOverrideDerivedDataVersion = 0x3c507a2f;
2420   Операция — Ar << CategoryOverrideDerivedDataVersion
2422   Объявляет — FString PlatformName = TargetPlatform.PlatformName();
2423   Операция — Ar << PlatformName
2425   Записывает в DDCKey.Bucket значение FCacheBucket(TEXT("CustomizableObject"))
2426   Записывает в DDCKey.Hash значение FIoHashBuilder::HashBuffer(MakeMemoryView(Bytes))
2430   Объявляет — FCacheGetValueRequest DDCRequest;
2431   Записывает в DDCRequest.Key значение DDCKey
2433   Объявляет — FRequestOwner RequestOwner(UE::DerivedData::EPriority::Blocking);
2434   Вызывает GetCache().GetValue({ DDCRequest }, RequestOwner, [&FileCategoryOverrides](FCacheGetValueResponse&& Response) mutable { if (Response.Status == EStatus::Ok) { const FCompressedBuffer& CompressedBuffer = Response.Value.GetData(); if (ensure(!CompressedBuffer.IsNull())) { check(Response.Value.GetRawSize() % sizeof(FFileCategoryOverride) == 0); const int32 NumCategories = Response.Value.GetRawSize() / sizeof(FFileCategoryOverride); FileCategoryOverrides.SetNum(NumCategories); bool bSuccess = CompressedBuffer.TryDecompressTo(MakeMemoryView(FileCategoryOverrides)); } } })
2450   Вызывает RequestOwner.Wait()
2454 Перебор — for (FFileBucket& Bucket : FileBuckets)
2456   Объявляет — uint32 NumFiles = 0;
2458   Объявляет — bool bCanOverride = bAllowFileCategoryOverride;
2460   Перебор — for (FFileCategory& Category : Bucket.Categories)
2462     Если (Category.DataSize > 0)
2464       Объявляет — double DataDistribution = (double)Category.DataSize / Bucket.DataSize;
2465       Записывает в Category.NumFiles значение FMath::Max(DataDistribution * NumFilesPerBucket, 1)
2466       Записывает в Category.FirstFile значение NumFiles
2468       Обновляет NumFiles операцией += с Category.NumFiles
2471     Если (bAllowFileCategoryOverride)
2473       Объявляет — FFileCategoryOverride* CategoryOverride = FileCategoryOverrides.FindByPredicate( [Category](const FFileCategoryOverride& C) { return C.Id == Category.Id; });
2477       Объявляет — const bool bIsValidOverride = CategoryOverride && (Category.DataSize == 0 || CategoryOverride->NumFiles > 0);
2478       Записывает в bCanOverride значение bCanOverride && bIsValidOverride
2480       Если (!CategoryOverride)
2482         Вызывает FileCategoryOverrides.Add(FFileCategoryOverride({ .Id = Category.Id, .NumFiles = Category.NumFiles }))
2487   Если (bCanOverride)
2489     Перебор — for (FFileCategory& Category : Bucket.Categories)
2491       Объявляет — FFileCategoryOverride* CategoryOverride = FileCategoryOverrides.FindByPredicate( [Category](const FFileCategoryOverride& C) { return C.Id == Category.Id; });
2493       Если (ensure(CategoryOverride))
2495         Вызывает UE_LOGF(LogMutable, Display, "Id [%ls] - NumFiles [%d] -> [%d].", *ObjectId.ToString(), Category.NumFiles, CategoryOverride->NumFiles)
2496         Записывает в Category.NumFiles значение CategoryOverride->NumFiles
2501   Вызывает Categories.Append(Bucket.Categories)
2504 Если (bAllowFileCategoryOverride && !FileCategoryOverrides.IsEmpty())
2506   Перебор — for (auto& CategoryOverride : FileCategoryOverrides)
2508     Вызывает UE_LOGF(LogMutable, Display, "Id [%ls] - Storing Override NumFiles [%d].", *ObjectId.ToString(), CategoryOverride.NumFiles)
2512   Объявляет — FCachePutValueRequest DDCRequest;
2513   Записывает в DDCRequest.Key значение DDCKey
2514   Записывает в DDCRequest.Value значение FValue::Compress(FSharedBuffer::MakeView(FileCategoryOverrides.GetData(), FileCategoryOverrides.Num() * sizeof(FFileCategoryOverride)))
2516   Объявляет — FRequestOwner RequestOwner(UE::DerivedData::EPriority::Blocking);
2517   Вызывает RequestOwner.KeepAlive()
2519   Вызывает GetCache().PutValue({ DDCRequest }, RequestOwner)
2523 Объявляет — const auto CreateFileList = [Categories, bAllowSplit](const FFileCategoryID& CategoryID, const FClassifyNode& Node, TArray<FFile>& OutBulkDataFiles) { const FFileCategory* Category = Categories.FindByPredicate( [CategoryID](const FFileCategory& C) { return C.Id == CategoryID; }); check(Category); const int32 FirstFile = OutBulkDataFiles.Num(); int32 NumBulkDataFiles = OutBulkDataFiles.Num(); OutBulkDataFiles.Reserve(NumBulkDataFiles + Category->NumFiles); // FileID (File Index) to BulkData file index. TArray<int64> BulkDataFileIndex; BulkDataFileIndex.Init(INDEX_NONE, Category->NumFiles); uint64 MaxSize = 0; const int32 NumBlocks = Node.Blocks.Num(); for (const FBlock& Block : Node.Blocks) { // Use the module of the source id to determine the file id (FileIndex) const uint32 FileID = Block.SourceId % Category->NumFiles; int64& FileIndex = BulkDataFileIndex[FileID]; // Add new file if (FileIndex == INDEX_NONE) { FFile& NewFile = OutBulkDataFiles.AddDefaulted_GetRef(); NewFile.DataType = CategoryID.DataType; NewFile.ResourceType = CategoryID.ResourceType; NewFile.Flags = CategoryID.Flags; NewFile.Id = FileID + Category->FirstFile; FileIndex = NumBulkDataFiles; ++NumBulkDataFiles; } // Add block to the file OutBulkDataFiles[FileIndex].Blocks.Add(Block); OutBulkDataFiles[FileIndex].Size += Block.Size; MaxSize = FMath::Max(OutBulkDataFiles[FileIndex].Size, MaxSize); } if (bAllowSplit) { // Split big files constexpr uint64 MinSplitSize = 10 * 1024 * 1024; const int32 PartitionsPerFile = FMath::Min(FMath::DivideAndRoundDown(Category->NumFiles, (uint32)(NumBulkDataFiles - FirstFile)), 3u); if (MaxSize > MinSplitSize && PartitionsPerFile > 1) { for (int32 FileIndex = FirstFile; FileIndex < NumBulkDataFiles; ++FileIndex) { FFile& BaseFile = OutBulkDataFiles[FileIndex]; if (BaseFile.Size < MinSplitSize) { continue; } const uint64 MaxPartitionSize = FMath::DivideAndRoundUp(BaseFile.Size, (uint64)PartitionsPerFile); BaseFile.Size = 0; TArray<FBlock> BaseBlocks; Exchange(BaseBlocks, BaseFile.Blocks); TArray<int32> NewFileIndices; NewFileIndices.Add(FileIndex); for (int32 Index = 1; Index < PartitionsPerFile; ++Index) { NewFileIndices.Add(OutBulkDataFiles.Num()); FFile NewFile = BaseFile; OutBulkDataFiles.Add(MoveTemp(NewFile)); } int32 NewFileIndex = 0; for (const FBlock& BaseBlock : BaseBlocks) { FFile& NewFile = OutBulkDataFiles[NewFileIndices[NewFileIndex]]; NewFile.Blocks.Add(BaseBlock); NewFile.Size += BaseBlock.Size; if (NewFile.Size > MaxPartitionSize) { NewFileIndex++; } } } } } };
2615 Вызывает GenerateBulkDataFilesList(Model, ModelStreamableBulkData, true /* bUseRomTypeAndFlagsToFilter */, CreateFileList, OutBulkDataFiles)
```

<a id="sym-517669"></a>

## UE::Mutable::Private::GenerateBulkDataFilesListWithFileLimit::__anon1f6000ee0402

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 2435 · function

```
UE::Mutable::Private::GenerateBulkDataFilesListWithFileLimit::__anon1f6000ee0402(FCacheGetValueResponse&& Response)
```

Лямбда AST · строки 2435–2449

```
2434 Захват лямбды — [&FileCategoryOverrides]
2436 Если (Response.Status == EStatus::Ok)
2438   Объявляет — const FCompressedBuffer& CompressedBuffer = Response.Value.GetData();
2439   Если (ensure(!CompressedBuffer.IsNull()))
2441     Вызывает check(Response.Value.GetRawSize() % sizeof(FFileCategoryOverride) == 0)
2443     Объявляет — const int32 NumCategories = Response.Value.GetRawSize() / sizeof(FFileCategoryOverride);
2444     Вызывает FileCategoryOverrides.SetNum(NumCategories)
2446     Объявляет — bool bSuccess = CompressedBuffer.TryDecompressTo(MakeMemoryView(FileCategoryOverrides));
```

<a id="sym-517670"></a>

## UE::Mutable::Private::GenerateBulkDataFilesListWithFileLimit::__anon1f6000ee0502

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 2474 · function

```
UE::Mutable::Private::GenerateBulkDataFilesListWithFileLimit::__anon1f6000ee0502(const FFileCategoryOverride& C)
```

Лямбда AST · строки 2474–2474

```
2474 Захват лямбды — [Category]
2474 Возвращает C.Id == Category.Id
```

<a id="sym-517671"></a>

## UE::Mutable::Private::GenerateBulkDataFilesListWithFileLimit::__anon1f6000ee0602

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 2492 · function

```
UE::Mutable::Private::GenerateBulkDataFilesListWithFileLimit::__anon1f6000ee0602(const FFileCategoryOverride& C)
```

Лямбда AST · строки 2492–2492

```
2492 Захват лямбды — [Category]
2492 Возвращает C.Id == Category.Id
```

<a id="sym-517672"></a>

## UE::Mutable::Private::GenerateBulkDataFilesListWithFileLimit::__anon1f6000ee0702

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 2524 · function

```
UE::Mutable::Private::GenerateBulkDataFilesListWithFileLimit::__anon1f6000ee0702(const FFileCategoryID& CategoryID, const FClassifyNode& Node, TArray<FFile>& OutBulkDataFiles)
```

Лямбда AST · строки 2524–2612

```
2523 Захват лямбды — [Categories, bAllowSplit]
2525 Объявляет — const FFileCategory* Category = Categories.FindByPredicate( [CategoryID](const FFileCategory& C) { return C.Id == CategoryID; });
2527 Вызывает check(Category)
2529 Объявляет — const int32 FirstFile = OutBulkDataFiles.Num();
2530 Объявляет — int32 NumBulkDataFiles = OutBulkDataFiles.Num();
2531 Вызывает OutBulkDataFiles.Reserve(NumBulkDataFiles + Category->NumFiles)
2534 Объявляет — TArray<int64> BulkDataFileIndex;
2535 Вызывает BulkDataFileIndex.Init(INDEX_NONE, Category->NumFiles)
2537 Объявляет — uint64 MaxSize = 0;
2539 Объявляет — const int32 NumBlocks = Node.Blocks.Num();
2540 Перебор — for (const FBlock& Block : Node.Blocks)
2543   Объявляет — const uint32 FileID = Block.SourceId % Category->NumFiles;
2544   Объявляет — int64& FileIndex = BulkDataFileIndex[FileID];
2547   Если (FileIndex == INDEX_NONE)
2549     Объявляет — FFile& NewFile = OutBulkDataFiles.AddDefaulted_GetRef();
2550     Записывает в NewFile.DataType значение CategoryID.DataType
2551     Записывает в NewFile.ResourceType значение CategoryID.ResourceType
2552     Записывает в NewFile.Flags значение CategoryID.Flags
2553     Записывает в NewFile.Id значение FileID + Category->FirstFile
2555     Записывает в FileIndex значение NumBulkDataFiles
2556     Операция — ++NumBulkDataFiles
2560   Вызывает OutBulkDataFiles[FileIndex].Blocks.Add(Block)
2561   Обновляет OutBulkDataFiles[FileIndex].Size операцией += с Block.Size
2563   Записывает в MaxSize значение FMath::Max(OutBulkDataFiles[FileIndex].Size, MaxSize)
2566 Если (bAllowSplit)
2569   Объявляет — constexpr uint64 MinSplitSize = 10 * 1024 * 1024;
2570   Объявляет — const int32 PartitionsPerFile = FMath::Min(FMath::DivideAndRoundDown(Category->NumFiles, (uint32)(NumBulkDataFiles - FirstFile)), 3u);
2572   Если (MaxSize > MinSplitSize && PartitionsPerFile > 1)
2574     Цикл — for (int32 FileIndex = FirstFile; FileIndex < NumBulkDataFiles; ++FileIndex)
2576       Объявляет — FFile& BaseFile = OutBulkDataFiles[FileIndex];
2577       Если (BaseFile.Size < MinSplitSize)
2579         Переходит к следующей итерации — continue;
2582       Объявляет — const uint64 MaxPartitionSize = FMath::DivideAndRoundUp(BaseFile.Size, (uint64)PartitionsPerFile);
2583       Записывает в BaseFile.Size значение 0
2585       Объявляет — TArray<FBlock> BaseBlocks;
2586       Вызывает Exchange(BaseBlocks, BaseFile.Blocks)
2588       Объявляет — TArray<int32> NewFileIndices;
2589       Вызывает NewFileIndices.Add(FileIndex)
2590       Цикл — for (int32 Index = 1; Index < PartitionsPerFile; ++Index)
2592         Вызывает NewFileIndices.Add(OutBulkDataFiles.Num())
2593         Объявляет — FFile NewFile = BaseFile;
2594         Вызывает OutBulkDataFiles.Add(MoveTemp(NewFile))
2597       Объявляет — int32 NewFileIndex = 0;
2598       Перебор — for (const FBlock& BaseBlock : BaseBlocks)
2600         Объявляет — FFile& NewFile = OutBulkDataFiles[NewFileIndices[NewFileIndex]];
2601         Вызывает NewFile.Blocks.Add(BaseBlock)
2602         Обновляет NewFile.Size операцией += с BaseBlock.Size
2604         Если (NewFile.Size > MaxPartitionSize)
2606           Операция — NewFileIndex++
```

<a id="sym-517673"></a>

## UE::Mutable::Private::GenerateBulkDataFilesListWithFileLimit::__anon1f6000ee0702::__anon1f6000ee0802

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 2526 · function

```
UE::Mutable::Private::GenerateBulkDataFilesListWithFileLimit::__anon1f6000ee0702::__anon1f6000ee0802(const FFileCategory& C)
```

Лямбда AST · строки 2526–2526

```
2526 Захват лямбды — [CategoryID]
2526 Возвращает C.Id == CategoryID
```

<a id="sym-517674"></a>

## UE::Mutable::Private::GenerateBulkDataFilesListWithSizeLimit

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 2619 · function

```
void UE::Mutable::Private::GenerateBulkDataFilesListWithSizeLimit(TSharedPtr<const UE::Mutable::Private::FModel,ESPMode::ThreadSafe> Model,FModelStreamableBulkData & ModelStreamableBulkData,const ITargetPlatform * TargetPlatform,uint64,TArray<FFile> & OutBulkDataFiles)
```

AST · строки 2619–2694

```
2626 Вызывает MUTABLE_CPUPROFILER_SCOPE(GenerateBulkDataFilesListWithSizeLimit)
2628 Если (!Model)
2630   Завершает вызов без значения
2635 Объявляет — const auto CreateFileList = [](const FFileCategoryID& CategoryID, const FClassifyNode& Node, TArray<FFile>& OutBulkDataFiles) { // Temp: Group by order in the array for (int32 BlockIndex = 0; BlockIndex < Node.Blocks.Num(); ) { FFile File; File.DataType = CategoryID.DataType; File.ResourceType = CategoryID.ResourceType; File.Flags = CategoryID.Flags; uint64 FileSize = 0; uint32 FileId = uint32(CategoryID.DataType); while (BlockIndex < Node.Blocks.Num()) { const FBlock& CurrentBlock = Node.Blocks[BlockIndex]; // Block added to file. Set offset and increase file size. FileSize += CurrentBlock.Size; // Generate cumulative id for this file FileId = HashCombine(FileId, CurrentBlock.Id); // Add the block to the current file File.Blocks.Add(CurrentBlock); // Next block ++BlockIndex; } const int32 NumFiles = OutBulkDataFiles.Num(); // Ensure the FileId is unique bool bUnique = false; while (!bUnique) { bUnique = true; for (int32 PreviousFileIndex = 0; PreviousFileIndex < NumFiles; ++PreviousFileIndex) { if (OutBulkDataFiles[PreviousFileIndex].Id == FileId) { bUnique = false; ++FileId; break; } } } // Set it to the editor-only file descriptor File.Id = FileId; OutBulkDataFiles.Add(MoveTemp(File)); } };
2691 Объявляет — const bool bUseRomTypeAndFlagsToFilter = TargetPlatform->RequiresCookedData();
2693 Вызывает GenerateBulkDataFilesList(Model, ModelStreamableBulkData, bUseRomTypeAndFlagsToFilter, CreateFileList, OutBulkDataFiles)
```

<a id="sym-517675"></a>

## UE::Mutable::Private::GenerateBulkDataFilesListWithSizeLimit::__anon1f6000ee0902

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 2636 · function

```
UE::Mutable::Private::GenerateBulkDataFilesListWithSizeLimit::__anon1f6000ee0902(const FFileCategoryID& CategoryID, const FClassifyNode& Node, TArray<FFile>& OutBulkDataFiles)
```

Лямбда AST · строки 2636–2688

```
2635 Захват лямбды — []
2638 Цикл — for (int32 BlockIndex = 0; BlockIndex < Node.Blocks.Num(); )
2640   Объявляет — FFile File;
2641   Записывает в File.DataType значение CategoryID.DataType
2642   Записывает в File.ResourceType значение CategoryID.ResourceType
2643   Записывает в File.Flags значение CategoryID.Flags
2645   Объявляет — uint64 FileSize = 0;
2646   Объявляет — uint32 FileId = uint32(CategoryID.DataType);
2648   Цикл с условием — while (BlockIndex < Node.Blocks.Num())
2650     Объявляет — const FBlock& CurrentBlock = Node.Blocks[BlockIndex];
2653     Обновляет FileSize операцией += с CurrentBlock.Size
2656     Записывает в FileId значение HashCombine(FileId, CurrentBlock.Id)
2659     Вызывает File.Blocks.Add(CurrentBlock)
2662     Операция — ++BlockIndex
2665   Объявляет — const int32 NumFiles = OutBulkDataFiles.Num();
2668   Объявляет — bool bUnique = false;
2669   Цикл с условием — while (!bUnique)
2671     Записывает в bUnique значение true
2672     Цикл — for (int32 PreviousFileIndex = 0; PreviousFileIndex < NumFiles; ++PreviousFileIndex)
2674       Если (OutBulkDataFiles[PreviousFileIndex].Id == FileId)
2676         Записывает в bUnique значение false
2677         Операция — ++FileId
2678         Выходит из ближайшего цикла или switch — break;
2684   Записывает в File.Id значение FileId
2686   Вызывает OutBulkDataFiles.Add(MoveTemp(File))
```

<a id="sym-517676"></a>

## UE::Mutable::Private::GenerateBulkDataFilesList

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 2697 · function

```
void UE::Mutable::Private::GenerateBulkDataFilesList(TSharedPtr<const UE::Mutable::Private::FModel,ESPMode::ThreadSafe> Model,FModelStreamableBulkData & ModelStreamableBulkData,bool bUseRomTypeAndFlagsToFilter,TFunctionRef<void (const FFileCategoryID &,const FClassifyNode &,TArray<FFile> &)> CreateFileList,TArray<FFile> & OutBulkDataFiles)
```

AST · строки 2697–2781

```
2704 Вызывает MUTABLE_CPUPROFILER_SCOPE(GenerateBulkDataFilesList)
2706 Вызывает OutBulkDataFiles.Empty()
2708 Если (!Model)
2710   Завершает вызов без значения
2714 Объявляет — const uint32 NumRoms = Model->GetProgram().GetRomCount();
2715 Объявляет — TMap<FFileCategoryID, FClassifyNode> RootNode;
2719 Цикл — for (uint32 RomIndex = 0; RomIndex < NumRoms; ++RomIndex)
2721   Объявляет — uint32 SourceBlockId = Model->GetProgram().GetRomSourceId(RomIndex);
2722   Объявляет — const uint32 BlockSize = Model->GetProgram().GetRomSize(RomIndex);
2724   Объявляет — uint16 BlockResourceType = 0;
2725   Объявляет — EMutableFileFlags BlockFlags = EMutableFileFlags::None;
2727   Если (bUseRomTypeAndFlagsToFilter)
2729     Записывает в BlockResourceType значение Model->GetProgram().GetRomDataType(RomIndex) == ERomDataType::Mesh ? uint16(UE::Mutable::Private::EDataType::Mesh) : uint16(UE::Mutable::Private::EDataType::Image)
2730     Записывает в BlockFlags значение Model->GetProgram().IsRomHighRes(RomIndex) ? EMutableFileFlags::HighRes : EMutableFileFlags::None
2733   Объявляет — FFileCategoryID CurrentCategory = { EStreamableDataType::Model, BlockResourceType, uint16(BlockFlags) };
2734   Объявляет — FBlock CurrentBlock = { .Id = RomIndex, .SourceId = SourceBlockId, .Size = BlockSize, .Offset = 0 };
2742   Вызывает AddNode(RootNode, NumRoms, CurrentCategory, CurrentBlock)
2747 Перебор — for (TPair<FFileCategoryID, FClassifyNode>& Node : RootNode)
2749   Вызывает CreateFileList(Node.Key, Node.Value, OutBulkDataFiles)
2753 Объявляет — const int32 NumBulkDataFiles = OutBulkDataFiles.Num();
2754 Цикл — for (int32 FileIndex = 0; FileIndex < NumBulkDataFiles; ++FileIndex)
2756   Объявляет — FFile& File = OutBulkDataFiles[FileIndex];
2758   Объявляет — uint64 SourceOffset = 0;
2760   Выбор ветви — switch (File.DataType)
2762     Ветка EStreamableDataType::Model
2764       Перебор — for (FBlock& Block : File.Blocks)
2766         Записывает в Block.Offset значение SourceOffset
2767         Обновляет SourceOffset операцией += с Block.Size
2769         Объявляет — FMutableStreamableBlock& StreamableBlock = ModelStreamableBulkData.ModelStreamables[Block.Id];
2770         Записывает в StreamableBlock.FileId значение FileIndex
2771         Записывает в StreamableBlock.Offset значение Block.Offset
2773       Выходит из ближайшего цикла или switch — break;
2775     Ветка default
2776       Вызывает UE_LOGF(LogMutable, Error, "Unknown DataType found while fixing streaming block files ids.")
2777       Вызывает unimplemented()
2778       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-517677"></a>

## UE::Mutable::Private::SerializeBulkDataFiles

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 2784 · function

```
void UE::Mutable::Private::SerializeBulkDataFiles(FMutableCachedPlatformData & CachedPlatformData,TArray<FFile> & BulkDataFiles,TFunctionRef<void (FFile &,TArray64<uint8> &,uint32)> WriteFile,bool bDropData)
```

AST · строки 2784–2807

```
2790 Вызывает MUTABLE_CPUPROFILER_SCOPE(SerializeBulkDataFiles)
2792 Объявляет — TArray64<uint8> FileBulkData;
2794 Объявляет — const uint32 NumBulkDataFiles = BulkDataFiles.Num();
2795 Цикл — for (uint32 FileIndex = 0; FileIndex < NumBulkDataFiles; ++FileIndex)
2797   Объявляет — UE::Mutable::Private::FFile& CurrentFile = BulkDataFiles[FileIndex];
2799   Объявляет — const int64 FileSize = CurrentFile.GetSize();
2800   Вызывает FileBulkData.SetNumUninitialized(FileSize, EAllowShrinking::No)
2803   Вызывает CurrentFile.GetFileData(&CachedPlatformData, FileBulkData, bDropData)
2805   Вызывает WriteFile(CurrentFile, FileBulkData, FileIndex)
```

<a id="sym-517678"></a>

## UE::Mutable::Private::GetDerivedDataModelId

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 2809 · function

```
UE::DerivedData::FValueId UE::Mutable::Private::GetDerivedDataModelId()
```

AST · строки 2809–2814

```
2811 Объявляет — UE::DerivedData::FValueId::ByteArray ValueIdBytes = {};
2812 Вызывает FMemory::Memset(&ValueIdBytes[0], 1, sizeof(ValueIdBytes))
2813 Возвращает UE::DerivedData::FValueId(ValueIdBytes)
```

<a id="sym-517679"></a>

## UE::Mutable::Private::GetDerivedDataModelResourcesId

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 2816 · function

```
UE::DerivedData::FValueId UE::Mutable::Private::GetDerivedDataModelResourcesId()
```

AST · строки 2816–2821

```
2818 Объявляет — UE::DerivedData::FValueId::ByteArray ValueIdBytes = {};
2819 Вызывает FMemory::Memset(&ValueIdBytes[0], 2, sizeof(ValueIdBytes))
2820 Возвращает UE::DerivedData::FValueId(ValueIdBytes)
```

<a id="sym-517680"></a>

## UE::Mutable::Private::GetDerivedDataModelStreamableBulkDataId

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 2823 · function

```
UE::DerivedData::FValueId UE::Mutable::Private::GetDerivedDataModelStreamableBulkDataId()
```

AST · строки 2823–2828

```
2825 Объявляет — UE::DerivedData::FValueId::ByteArray ValueIdBytes = {};
2826 Вызывает FMemory::Memset(&ValueIdBytes[0], 3, sizeof(ValueIdBytes))
2827 Возвращает UE::DerivedData::FValueId(ValueIdBytes)
```

<a id="sym-517681"></a>

## UE::Mutable::Private::GetDerivedDataBulkDataFilesId

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 2830 · function

```
UE::DerivedData::FValueId UE::Mutable::Private::GetDerivedDataBulkDataFilesId()
```

AST · строки 2830–2835

```
2832 Объявляет — UE::DerivedData::FValueId::ByteArray ValueIdBytes = {};
2833 Вызывает FMemory::Memset(&ValueIdBytes[0], 4, sizeof(ValueIdBytes))
2834 Возвращает UE::DerivedData::FValueId(ValueIdBytes)
```

<a id="sym-517682"></a>

## SerializeCompilationOptionsForDDC

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 2840 · function

```
void SerializeCompilationOptionsForDDC(FArchive & Ar,FCompilationOptions & Options)
```

AST · строки 2840–2854

```
2842 Объявляет — FString PlatformName = Options.TargetPlatform ? Options.TargetPlatform->PlatformName() : FString();
2843 Операция — Ar << PlatformName
2844 Операция — Ar << Options.TextureCompression
2845 Операция — Ar << Options.OptimizationLevel
2846 Операция — Ar << Options.CustomizableObjectNumBoneInfluences
2847 Операция — Ar << Options.bRealTimeMorphTargetsEnabled
2848 Операция — Ar << Options.b16BitBoneWeightsEnabled
2849 Операция — Ar << Options.bSkinWeightProfilesEnabled
2850 Операция — Ar << Options.bPhysicsAssetMergeEnabled
2851 Операция — Ar << Options.bAnimBpPhysicsManipulationEnabled
2852 Операция — Ar << Options.ParamNamesToSelectedOptions
2853 Операция — Ar << Options.bUseLegacyLayouts
```

<a id="sym-517683"></a>

## SerializeTextureGroupSettingsForDDC

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 2857 · function

```
void SerializeTextureGroupSettingsForDDC(FArchive & Ar,const ITargetPlatform & Platform)
```

AST · строки 2857–2883

```
2859 Объявляет — const UTextureLODSettings& LODSettings = Platform.GetTextureLODSettings();
2860 Перебор — for (FTextureLODGroup LODGroup : LODSettings.TextureLODGroups)
2862   Операция — Ar << LODGroup.Filter
2863   Операция — Ar << LODGroup.Group
2864   Операция — Ar << LODGroup.LODBias
2865   Операция — Ar << LODGroup.LODBias_Smaller
2866   Операция — Ar << LODGroup.LODBias_Smallest
2867   Операция — Ar << LODGroup.LossyCompressionAmount
2868   Операция — Ar << LODGroup.MaxAniso
2869   Операция — Ar << LODGroup.MaxLODMipCount
2870   Операция — Ar << LODGroup.MaxLODSize
2871   Операция — Ar << LODGroup.MaxLODSize_Smaller
2872   Операция — Ar << LODGroup.MaxLODSize_Smallest
2873   Операция — Ar << LODGroup.MinLODSize
2875   Объявляет — FString MipFilter = LODGroup.MipFilter.ToString().ToLower();
2876   Операция — Ar << MipFilter
2877   Операция — Ar << LODGroup.MipGenSettings
2878   Операция — Ar << LODGroup.MipLoadOptions
2879   Операция — Ar << LODGroup.NumStreamedMips
2880   Операция — Ar << LODGroup.OptionalLODBias
2881   Операция — Ar << LODGroup.OptionalMaxLODSize
```

<a id="sym-517684"></a>

## UCustomizableObjectPrivate::BuildDerivedDataKey

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 2886 · function

```
TArray<uint8> UCustomizableObjectPrivate::BuildDerivedDataKey(FCompilationOptions Options)
```

AST с фрагментами · строки 2886–2969

```
2888 Вызывает MUTABLE_CPUPROFILER_SCOPE(UCustomizableObjectPrivate::BuildDerivedDataKey)
2890 Вызывает check(IsInGameThread())
2892 Объявляет — UCustomizableObject& CustomizableObject = *GetPublic();
2894 Объявляет — TArray<uint8> Bytes;
2895 Объявляет — FMemoryWriter Ar(Bytes, /*bIsPersistent=*/ true);
2898 Объявляет — uint32 Version = DerivedDataVersion;
2899 Операция — Ar << Version
2903 Объявляет — uint32 VersionsHash = GetECustomizableObjectVersionEnumHash();
2904 Операция — Ar << VersionsHash
2909 Объявляет — int32 CustomVersion = GetLinkerCustomVersion(FCustomizableObjectCustomVersion::GUID);
2910 Операция — Ar << CustomVersion
2916 Объявляет — FGuid Id = GenerateIdentifier(CustomizableObject);
2917 Операция — Ar << Id
2921 Объявляет — FGuid Version = CustomizableObject.VersionId;
2922 Операция — Ar << Version
2927 Вызывает SerializeCompilationOptionsForDDC(Ar, Options)
2932 Вызывает SerializeTextureGroupSettingsForDDC(Ar, *Options.TargetPlatform)
2936 Если (const ICustomizableObjectEditorModule* Module = ICustomizableObjectEditorModule::Get())
2938   Объявляет — FString Version = Module->GetCurrentReleaseVersionForObject(CustomizableObject);
2939   Операция — Ar << Version
2943 Если (ICustomizableObjectEditorModule* Module = ICustomizableObjectEditorModule::Get())
2945   Объявляет — TArray<TTuple<FName, FGuid>> ParticipatingObjects = Module->GetParticipatingObjects(GetPublic(), &Options).Array();
2946   Вызывает ParticipatingObjects.Sort([](const TTuple<FName, FGuid>& A, const TTuple<FName, FGuid>& B) { if (A.Get<0>() == B.Get<0>()) { return A.Get<1>() < B.Get<1>(); } return A.Get<0>().LexicalLess(B.Get<0>()); })
2955   Перебор — for (const TTuple<FName, FGuid>& Tuple : ParticipatingObjects)
2957     Объявляет — FString Key = Tuple.Get<0>().ToString();
2958     Вызывает Key.ToLowerInline()
2959     Операция — Ar << Key
2961     Объявляет — FGuid Id = Tuple.Get<1>();
2962     Операция — Ar << Id
2968 Возвращает Bytes
```

<a id="sym-517685"></a>

## UCustomizableObjectPrivate::BuildDerivedDataKey::__anon1f6000ee0a02

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 2947 · function

```
UCustomizableObjectPrivate::BuildDerivedDataKey::__anon1f6000ee0a02(const TTuple<FName, FGuid>& A, const TTuple<FName, FGuid>& B)
```

Лямбда AST · строки 2947–2953

```
2946 Захват лямбды — []
2948 Если (A.Get<0>() == B.Get<0>())
2950   Возвращает A.Get<1>() < B.Get<1>()
2952 Возвращает A.Get<0>().LexicalLess(B.Get<0>())
```

<a id="sym-517686"></a>

## UCustomizableObjectPrivate::GetDerivedDataCacheKeyForOptions

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 2972 · function

```
UE::DerivedData::FCacheKey UCustomizableObjectPrivate::GetDerivedDataCacheKeyForOptions(FCompilationOptions InOptions)
```

AST · строки 2972–2982

```
2974 Объявляет — using namespace UE::DerivedData;
2976 Объявляет — TArray<uint8> DerivedDataKey = BuildDerivedDataKey(InOptions);
2978 Объявляет — FCacheKey CacheKey;
2979 Записывает в CacheKey.Bucket значение FCacheBucket(TEXT("CustomizableObject"))
2980 Записывает в CacheKey.Hash значение FIoHashBuilder::HashBuffer(MakeMemoryView(DerivedDataKey))
2981 Возвращает CacheKey
```

<a id="sym-517687"></a>

## GetDerivedDataValueIdForResource

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 2985 · function

```
UE::DerivedData::FValueId GetDerivedDataValueIdForResource(UE::Mutable::Private::EStreamableDataType StreamableDataType,uint32 FileId,uint16 ResourceType,uint16 Flags)
```

AST · строки 2985–3002

```
2987 Объявляет — UE::DerivedData::FValueId::ByteArray ValueIdBytes = {};
2989 Операция — static_assert(sizeof(UE::DerivedData::FValueId::ByteArray) >= sizeof(UE::Mutable::Private::EStreamableDataType) + sizeof(uint32) + sizeof(uint16) + sizeof(uint16));
2991 Объявляет — int8 ValueIdOffset = 0;
2992 Вызывает FMemory::Memcpy(&ValueIdBytes[ValueIdOffset], &StreamableDataType, sizeof(StreamableDataType))
2993 Обновляет ValueIdOffset операцией += с sizeof(StreamableDataType)
2994 Вызывает FMemory::Memcpy(&ValueIdBytes[ValueIdOffset], &FileId, sizeof(FileId))
2995 Обновляет ValueIdOffset операцией += с sizeof(FileId)
2996 Объявляет — uint16 DataType = (uint16)ResourceType;
2997 Вызывает FMemory::Memcpy(&ValueIdBytes[ValueIdOffset], &DataType, sizeof(DataType))
2998 Обновляет ValueIdOffset операцией += с sizeof(DataType)
2999 Вызывает FMemory::Memcpy(&ValueIdBytes[ValueIdOffset], &Flags, sizeof(Flags))
3000 Объявляет — UE::DerivedData::FValueId ResourceId = UE::DerivedData::FValueId(ValueIdBytes);
3001 Возвращает ResourceId
```

<a id="sym-517688"></a>

## FMutableMemoryCounterArchive::FMutableMemoryCounterArchive

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 3008 · function

```
FMutableMemoryCounterArchive::FMutableMemoryCounterArchive()
```

AST · строки 3008–3013

```
3010 Вызывает SetIsSaving(true)
3011 Вызывает SetIsPersistent(true)
3012 Записывает в ArIsCountingMemory значение true
```

<a id="sym-517689"></a>

## FMutableMemoryCounterArchive::Serialize

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 3015 · function

```
void FMutableMemoryCounterArchive::Serialize(void *,int64 Length)
```

AST · строки 3015–3015

```
3015 Обновляет Size операцией += с Length
```

<a id="sym-517690"></a>

## FMutableMemoryCounterArchive::TotalSize

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 3016 · function

```
int64 FMutableMemoryCounterArchive::TotalSize()
```

AST · строки 3016–3016

```
3016 Возвращает Size
```

<a id="sym-517691"></a>

## UCustomizableObjectPrivate::LogMemory

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 3023 · function

```
void UCustomizableObjectPrivate::LogMemory()
```

AST · строки 3023–3171

```
3026 Вызывает UE_LOGF(LogMutable, Log, "CustomizableObject [%ls] memory report:", *GetPublic()->GetName())
3027 Объявляет — const UE::Mutable::Private::FModel* MuModel = GetModel().Get();
3028 Если (MuModel)
3030   Объявляет — const UE::Mutable::Private::FProgram& Program = MuModel->GetProgram();
3031   Объявляет — int32 ByteCode = Program.ByteCode.GetAllocatedSize();
3032   Объявляет — int32 Roms = Program.Roms.GetAllocatedSize();
3033   Объявляет — int32 ConstantImages = Program.ConstantImages.GetAllocatedSize();
3034   Объявляет — int32 ConstantImageLODIndices = Program.ConstantImageLODIndices.GetAllocatedSize();
3035   Объявляет — int32 ConstantImageLODPermanent = Program.ConstantImageLODsPermanent.GetAllocatedSize();
3037   Объявляет — int32 PermanentImages = 0;
3038   Перебор — for (const UE::Mutable::Private::TManagedPtr<const UE::Mutable::Private::FImage>& Entry : Program.ConstantImageLODsPermanent)
3040     Если (Entry)
3042       Обновляет PermanentImages операцией += с Entry->GetDataSize()
3045   Объявляет — int32 ImageTotal = ConstantImages + ConstantImageLODIndices + ConstantImageLODPermanent + PermanentImages;
3047   Объявляет — int32 ConstantMeshes = Program.ConstantMeshes.GetAllocatedSize();
3048   Объявляет — int32 ConstantMeshContentIndices = Program.ConstantMeshContentIndices.GetAllocatedSize();
3049   Объявляет — int32 ConstantMeshesPermanent = Program.ConstantMeshesPermanent.GetAllocatedSize();
3051   Объявляет — int32 PermanentMeshes = 0;
3052   Перебор — for (const UE::Mutable::Private::TManagedPtr<const UE::Mutable::Private::FMesh>& Entry : Program.ConstantMeshesPermanent)
3054     Если (Entry)
3056       Обновляет PermanentMeshes операцией += с Entry->GetDataSize()
3059   Объявляет — int32 MeshesTotal = ConstantMeshes + ConstantMeshContentIndices + ConstantMeshesPermanent + PermanentMeshes;
3061   Объявляет — int32 StringsTotal = Program.ConstantStrings.GetAllocatedSize();
3062   Перебор — for (const FString& Entry : Program.ConstantStrings)
3064     Обновляет StringsTotal операцией += с Entry.GetAllocatedSize()
3067   Объявляет — int32 ConstantNames = Program.ConstantNames.GetAllocatedSize();
3068   Объявляет — int32 ConstantUInt32Lists = Program.ConstantUInt32Lists.GetAllocatedSize();
3069   Объявляет — int32 ConstantInt32Lists = Program.ConstantInt32Lists.GetAllocatedSize();
3070   Объявляет — int32 ConstantUInt64Lists = Program.ConstantUInt64Lists.GetAllocatedSize();
3071   Объявляет — int32 ConstantFloatLists = Program.ConstantFloatLists.GetAllocatedSize();
3072   Объявляет — int32 ConstantBoolLists = Program.ConstantBoolLists.GetAllocatedSize();
3074   Объявляет — int32 SkeletonsTotal = Program.ConstantSkeletons.GetAllocatedSize();
3075   Перебор — for (const UE::Mutable::Private::TManagedPtr<const UE::Mutable::Private::FSkeleton>& Entry : Program.ConstantSkeletons)
3077     Обновляет SkeletonsTotal операцией += с sizeof(UE::Mutable::Private::FSkeleton) + Entry->BoneNames.GetAllocatedSize() + Entry->BoneIds.GetAllocatedSize() + Entry->BoneParents.GetAllocatedSize()
3080   Объявляет — int32 SocketsTotal = Program.ConstantSockets.GetAllocatedSize();
3082   Объявляет — int32 PhysicsTotal = Program.ConstantPhysicsBodies.GetAllocatedSize();
3083   Перебор — for (const UE::Mutable::Private::TManagedPtr<const UE::Mutable::Private::FPhysicsBody>& Entry : Program.ConstantPhysicsBodies)
3085     Обновляет PhysicsTotal операцией += с sizeof(UE::Mutable::Private::FPhysicsBody) + Entry->BodiesBoneNames.GetAllocatedSize() + Entry->Bodies.GetAllocatedSize()
3086     Перебор — for (const UE::Mutable::Private::FPhysicsBodyAggregate& Body : Entry->Bodies)
3088       Обновляет PhysicsTotal операцией += с Body.Spheres.GetAllocatedSize() + Body.Boxes.GetAllocatedSize() + Body.Convex.GetAllocatedSize() + Body.Sphyls.GetAllocatedSize() + Body.TaperedCapsules.GetAllocatedSize()
3092   Объявляет — int32 ParametersTotal = Program.Parameters.GetAllocatedSize();
3093   Перебор — for (const UE::Mutable::Private::FParameterDesc& Entry : Program.Parameters)
3095     Обновляет ParametersTotal операцией += с Entry.Ranges.GetAllocatedSize() + Entry.PossibleValues.GetAllocatedSize()
3096     Перебор — for (const UE::Mutable::Private::FParameterDesc::FIntValueDesc& ValueDesc : Entry.PossibleValues)
3098       Обновляет ParametersTotal операцией += с ValueDesc.Name.GetAllocatedSize()
3102   Объявляет — int32 ModelTotal = ByteCode + Roms + ImageTotal + MeshesTotal + StringsTotal + ConstantNames + ConstantUInt32Lists + ConstantInt32Lists + ConstantUInt64Lists + ConstantFloatLists + ConstantBoolLists + SkeletonsTotal + PhysicsTotal + SocketsTotal + ParametersTotal;
3116   Объявляет — int32 StreamableData = 0;
3117   Если (ModelStreamableData && ModelStreamableData->StreamingData)
3119     Объявляет — const FModelStreamableBulkData& Bulk = *ModelStreamableData->StreamingData;
3120     Обновляет StreamableData операцией += с Bulk.ModelStreamables.GetAllocatedSize()
3121     Обновляет StreamableData операцией += с Bulk.StreamableBulkData.GetAllocatedSize()
3124   Объявляет — int32 ModeleResData = 0;
3126   Обновляет ModeleResData операцией += с sizeof(UModelResources)
3128   Объявляет — FMutableMemoryCounterArchive Arch;
3129   Если (ModelResources)
3131     Операция — Arch << ModelResources->ReferenceSkeletalMeshesData
3132     Операция — Arch << ModelResources->PassthroughObjects
3133     Операция — Arch << ModelResources->AnimBPs
3134     Операция — Arch << ModelResources->AnimBpOverridePhysiscAssetsInfo
3135     Операция — Arch << ModelResources->ParameterUIDataMap
3136     Операция — Arch << ModelResources->StateUIDataMap
3137     Операция — Arch << ModelResources->ComponentNamesPerObjectComponent
3139   Обновляет ModeleResData операцией += с Arch.TotalSize()
3142   Вызывает UE_LOGF(LogMutable, Log, "Total                : %8d", ModelTotal+StreamableData+ModeleResData)
3143   Вызывает UE_LOGF(LogMutable, Log, "  Streamable         : %8d", StreamableData)
3144   Вызывает UE_LOGF(LogMutable, Log, "  ModelResources     : %8d", ModeleResData)
3145   Вызывает UE_LOGF(LogMutable, Log, "  Model              : %8d", ModelTotal)
3146   Вызывает UE_LOGF(LogMutable, Log, "    ByteCode         : %8d", ByteCode)
3147   Вызывает UE_LOGF(LogMutable, Log, "    Roms             : %8d", Roms)
3148   Вызывает UE_LOGF(LogMutable, Log, "    Strings          : %8d", StringsTotal)
3149   Вызывает UE_LOGF(LogMutable, Log, "    Names			   : %8d", ConstantNames)
3150   Вызывает UE_LOGF(LogMutable, Log, "    UInt32		   : %8d", ConstantUInt32Lists)
3151   Вызывает UE_LOGF(LogMutable, Log, "    Int32			   : %8d", ConstantInt32Lists)
3152   Вызывает UE_LOGF(LogMutable, Log, "    UInt64		   : %8d", ConstantUInt64Lists)
3153   Вызывает UE_LOGF(LogMutable, Log, "    Float			   : %8d", ConstantFloatLists)
3154   Вызывает UE_LOGF(LogMutable, Log, "    Bool			   : %8d", ConstantBoolLists)
3155   Вызывает UE_LOGF(LogMutable, Log, "    Images           : %8d", ImageTotal)
3156   Вызывает UE_LOGF(LogMutable, Log, "      Buffer         : %8d", ConstantImages)
3157   Вызывает UE_LOGF(LogMutable, Log, "      LODIndices     : %8d", ConstantImageLODIndices)
3158   Вызывает UE_LOGF(LogMutable, Log, "      PermanentBuf   : %8d", ConstantImageLODPermanent)
3159   Вызывает UE_LOGF(LogMutable, Log, "      Permanent      : %8d", PermanentImages)
3160   Вызывает UE_LOGF(LogMutable, Log, "    Meshes           : %8d", MeshesTotal)
3161   Вызывает UE_LOGF(LogMutable, Log, "      Buffer         : %8d", ConstantMeshes)
3162   Вызывает UE_LOGF(LogMutable, Log, "      ContentIndices : %8d", ConstantMeshContentIndices)
3163   Вызывает UE_LOGF(LogMutable, Log, "      PermanentBuf   : %8d", ConstantMeshesPermanent)
3164   Вызывает UE_LOGF(LogMutable, Log, "      Permanent      : %8d", PermanentMeshes)
3165   Вызывает UE_LOGF(LogMutable, Log, "    Skeletons        : %8d", SkeletonsTotal)
3166   Вызывает UE_LOGF(LogMutable, Log, "    Sockets	       : %8d", SocketsTotal)
3167   Вызывает UE_LOGF(LogMutable, Log, "    PhysicBodies     : %8d", PhysicsTotal)
3168   Вызывает UE_LOGF(LogMutable, Log, "    Parameters       : %8d", ParametersTotal)
```

<a id="sym-517692"></a>

## FAnimBpOverridePhysicsAssetsInfo::operator ==

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 3178 · function

```
bool FAnimBpOverridePhysicsAssetsInfo::operator ==(const FAnimBpOverridePhysicsAssetsInfo & Rhs) const
```

AST · строки 3178–3182

```
3180 Возвращает AnimInstanceClass == Rhs.AnimInstanceClass && PropertyIndex == Rhs.PropertyIndex
```

<a id="sym-517693"></a>

## FMutableModelImageProperties::operator !=

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 3185 · function

```
bool FMutableModelImageProperties::operator !=(const FMutableModelImageProperties & Other) const
```

AST · строки 3185–3198

```
3187 Возвращает TextureParameterName != Other.TextureParameterName || Filter != Other.Filter || SRGB != Other.SRGB || FlipGreenChannel != Other.FlipGreenChannel || IsPassThrough != Other.IsPassThrough || LODBias != Other.LODBias || MipGenSettings != Other.MipGenSettings || LODGroup != Other.LODGroup || AddressX != Other.AddressX || AddressY != Other.AddressY
```

<a id="sym-517694"></a>

## FMutableRefSocket::operator ==

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 3201 · function

```
bool FMutableRefSocket::operator ==(const FMutableRefSocket & Other) const
```

AST · строки 3201–3209

```
3203 Возвращает SocketName == Other.SocketName && BoneName == Other.BoneName && RelativeLocation == Other.RelativeLocation && RelativeRotation == Other.RelativeRotation && RelativeScale == Other.RelativeScale && bForceAlwaysAnimated == Other.bForceAlwaysAnimated
```

<a id="sym-517695"></a>

## FIntegerParameterUIData::FIntegerParameterUIData

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 3212 · function

```
FIntegerParameterUIData::FIntegerParameterUIData(const FMutableParamUIMetadata & InParamUIMetadata)
```

Выполняет присваивание ParamUIMetadata из InParamUIMetadata. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3212–3215

```
3214 Записывает в ParamUIMetadata значение InParamUIMetadata
```

<a id="sym-517696"></a>

## FMutableParameterData::FMutableParameterData

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 3218 · function

```
FMutableParameterData::FMutableParameterData(const FMutableParamUIMetadata & InParamUIMetadata,EMutableParameterType InType)
```

AST · строки 3218–3222

```
3220 Записывает в ParamUIMetadata значение InParamUIMetadata
3221 Записывает в Type значение InType
```

<a id="sym-517697"></a>

## GetTypeHash

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 3225 · function

```
uint32 GetTypeHash(const FTextureCache::FId & Key)
```

AST · строки 3225–3228

```
3227 Возвращает HashCombine(GetTypeHash(Key.Resource), Key.SkippedMips, Key.bIsBake)
```

<a id="sym-517698"></a>

## operator <<

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 3232 · function

```
FArchive & operator <<(FArchive & Ar,FAnimBpOverridePhysicsAssetsInfo & Info)
```

Границы Ctags · строки 3232–3253

```
3234 Объявляет — FString AnimInstanceClassPathString;
3236 Если (Ar.IsLoading())
3238   Операция — Ar << AnimInstanceClassPathString
3239   Операция — Ar << Info.PropertyIndex
3241   Записывает в Info.AnimInstanceClass значение TSoftClassPtr<UAnimInstance>(AnimInstanceClassPathString)
3244 Если (Ar.IsSaving())
3246   Записывает в AnimInstanceClassPathString значение Info.AnimInstanceClass.ToString()
3248   Операция — Ar << AnimInstanceClassPathString
3249   Операция — Ar << Info.PropertyIndex
3252 Возвращает Ar
```

<a id="sym-517699"></a>

## operator <<

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 3256 · function

```
FArchive & operator <<(FArchive & Ar,FMutableRefSocket & Data)
```

Границы Ctags · строки 3256–3266

```
3258 Операция — Ar << Data.SocketName
3259 Операция — Ar << Data.BoneName
3260 Операция — Ar << Data.RelativeLocation
3261 Операция — Ar << Data.RelativeRotation
3262 Операция — Ar << Data.RelativeScale
3263 Операция — Ar << Data.bForceAlwaysAnimated
3265 Возвращает Ar
```

<a id="sym-517700"></a>

## operator <<

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 3269 · function

```
FArchive & operator <<(FArchive & Ar,FMutableRefSkeletalMeshSettings & Data)
```

Границы Ctags · строки 3269–3275

```
3271 Операция — Ar << Data.bEnablePerPolyCollision
3272 Операция — Ar << Data.DefaultUVChannelDensity
3274 Возвращает Ar
```

<a id="sym-517701"></a>

## operator <<

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObject.cpp, строка 3278 · function

```
FArchive & operator <<(FArchive & Ar,FMutableRefSkeletalMeshData & Data)
```

Границы Ctags · строки 3278–3289

```
3280 Операция — Ar << Data.Sockets
3281 Операция — Ar << Data.Bounds
3282 Операция — Ar << Data.Settings
3283 Операция — Ar << Data.SkeletalMesh
3284 Операция — Ar << Data.SkeletalMeshLODSettings
3285 Операция — Ar << Data.Skeleton
3286 Операция — Ar << Data.ShadowPhysicsAsset
3288 Возвращает Ar
```

<a id="sym-517702"></a>

## UDGGUI::OpenDGGUI

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectDGGUI.cpp, строка 12 · function

```
void UDGGUI::OpenDGGUI(const int32 SlotID,UCustomizableObjectInstanceUsage * SelectedCustomizableObjectInstanceUsage,const UWorld * CurrentWorld,const int32 PlayerIndex)
```

AST · строки 12–45

```
14 Ветка препроцессора — #if !UE_BUILD_SHIPPING
15   Если (APlayerController* Player = UGameplayStatics::GetPlayerController(CurrentWorld, PlayerIndex))
17     Объявляет — static FString DGGUIAssetPath;
19     Если (DGGUIAssetPath.IsEmpty())
21       Объявляет — FConfigFile* PluginConfig = GConfig->FindConfigFileWithBaseName("Mutable");
22       Если (PluginConfig)
24         Вызывает PluginConfig->GetString(TEXT("EditorDefaults"), TEXT("DynamicallyGenerated_DGGUI_Path"), DGGUIAssetPath)
28     Объявляет — FSoftClassPath DGUIPath(DGGUIAssetPath);
29     Если (UClass* DGUI = UE::Mutable::Private::LoadClass<UDGGUI>(DGUIPath))
31       Объявляет — UDGGUI* WDGUI = CreateWidget<UDGGUI>(Player, DGUI);
32       Если (WDGUI)
34         Вызывает WDGUI->SetCustomizableObjectInstanceUsage(SelectedCustomizableObjectInstanceUsage)
35         Вызывает WDGUI->AddToViewport()
36         Вызывает Player->SetShowMouseCursor(true)
39     Иначе
41       Вызывает UE_LOGF(LogTemp, Warning, "Could not find the DynamicallyGenerated_DGGUI class inside the specified path. Check the DefaultMutable.ini file.")
```

<a id="sym-517703"></a>

## UDGGUI::CloseExistingDGGUI

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectDGGUI.cpp, строка 47 · function

```
bool UDGGUI::CloseExistingDGGUI(const UWorld * CurrentWorld)
```

AST · строки 47–73

```
49 Ветка препроцессора — #if !UE_BUILD_SHIPPING
50   Объявляет — bool bClosing = false;
51   Цикл — for (TObjectIterator<UDGGUI> PreviousGUI; PreviousGUI; ++PreviousGUI)
53     Если (PreviousGUI->IsValidLowLevel())
55       Если (UCustomizableObjectInstanceUsage* CustomizableObjectInstanceUsage = PreviousGUI->GetCustomizableObjectInstanceUsage())
57         Вызывает PreviousGUI->SetCustomizableObjectInstanceUsage(nullptr)
58         Записывает в bClosing значение true
60       Вызывает PreviousGUI->RemoveFromParent()
63   Если (bClosing)
65     Если (APlayerController* Player = UGameplayStatics::GetPlayerController(CurrentWorld, 0))
67       Вызывает Player->SetShowMouseCursor(false)
69     Возвращает true
72 Возвращает false
```

<a id="sym-517704"></a>

## UDGGUI::GetCustomizableObjectInstanceUsage

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectDGGUI.h, строка 23 · prototype

```
UE_API class UCustomizableObjectInstanceUsage * UDGGUI::GetCustomizableObjectInstanceUsage()
```

Явное объявление · строки 23–23

```
23 Объявляет событие UDGGUI::GetCustomizableObjectInstanceUsage для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-517705"></a>

## UDGGUI::SetCustomizableObjectInstanceUsage

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectDGGUI.h, строка 26 · prototype

```
UE_API void UDGGUI::SetCustomizableObjectInstanceUsage(class UCustomizableObjectInstanceUsage * CustomizableObjectInstanceUsage)
```

Явное объявление · строки 26–26

```
26 Объявляет событие UDGGUI::SetCustomizableObjectInstanceUsage для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-517706"></a>

## UDGGUI::OpenDGGUI

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectDGGUI.h, строка 28 · prototype

```
UE_API void UDGGUI::OpenDGGUI(const int32 SlotID,UCustomizableObjectInstanceUsage * SelectedCustomizableObjectInstanceUsage,const UWorld * CurrentWorld,const int32 PlayerIndex=0)
```

[Разбор связанной реализации](symbols-0518.md#sym-517702)

<a id="sym-517707"></a>

## UDGGUI::CloseExistingDGGUI

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectDGGUI.h, строка 29 · prototype

```
UE_API bool UDGGUI::CloseExistingDGGUI(const UWorld * CurrentWorld)
```

[Разбор связанной реализации](symbols-0518.md#sym-517703)

<a id="sym-517708"></a>

## FCustomizableObjectIdPair::FCustomizableObjectIdPair

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectIdentifier.cpp, строка 8 · function

```
FCustomizableObjectIdPair::FCustomizableObjectIdPair(FString ObjectGroupName,FString ObjectName)
```

AST · строки 8–12

```
9 Инициализирует — : CustomizableObjectGroupName(ObjectGroupName) , CustomizableObjectName(ObjectName)
11 Пустое тело функции.
```

<a id="sym-517709"></a>

## CreateTexture

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 90 · function

```
UTexture2D * CreateTexture(const FName & TextureName)
```

AST · строки 90–101

```
92 Объявляет — UTexture2D* NewTexture = NewObject<UTexture2D>( GetTransientPackage(), TextureName, RF_Transient );
97 Вызывает UCustomizableObjectSystem::GetInstance()->GetPrivate()->LogBenchmarkUtil.AddTexture(*NewTexture)
98 Вызывает NewTexture->SetPlatformData( nullptr )
100 Возвращает NewTexture
```

<a id="sym-517710"></a>

## UCustomizableInstancePrivate::InvalidateGeneratedData

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 104 · function

```
void UCustomizableInstancePrivate::InvalidateGeneratedData()
```

AST · строки 104–133

```
106 Записывает в SkeletalMeshStatus значение ESkeletalMeshStatus::NotGenerated
108 Ветка препроцессора — #if WITH_EDITOR
109   Если (const ICustomizableObjectEditorModule* EditorModule = ICustomizableObjectEditorModule::Get())
111     Перебор — for (const TPair<FName, TObjectPtr<USkeletalMesh>>& SkeletalMeshEntry : SkeletalMeshes)
113       Вызывает EditorModule->EvictSkeletalMeshThumbnailScene(SkeletalMeshEntry.Value)
118 Вызывает SkeletalMeshes.Empty()
119 Вызывает Materials.Empty()
120 Вызывает Textures.Empty()
121 Вызывает ExtensionData.Empty()
123 Записывает в CommittedDescriptor значение {}
124 Записывает в CommittedDescriptorHash значение {}
126 Вызывает ComponentsData.Empty()
128 Если (UCustomizableObjectInstance* Instance = GetPublic())
130   Вызывает UCustomizableObjectSystemPrivate::UnregisterInstancefromGeneratedList(*Instance)
131   Вызывает UCustomizableObjectSystemPrivate::RegisterInstanceToAutomaticUpdateList(*Instance)
```

<a id="sym-517711"></a>

## UCustomizableInstancePrivate::GetComponentData

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 136 · function

```
FCustomizableInstanceComponentData * UCustomizableInstancePrivate::GetComponentData(const FName & ComponentName)
```

AST · строки 136–142

```
138 Возвращает ComponentsData.FindByPredicate([&](const FCustomizableInstanceComponentData& ComponentData) { return ComponentData.ComponentName == ComponentName; })
```

<a id="sym-517712"></a>

## UCustomizableInstancePrivate::GetComponentData::__anon146e3c230202

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 139 · function

```
UCustomizableInstancePrivate::GetComponentData::__anon146e3c230202(const FCustomizableInstanceComponentData& ComponentData)
```

Лямбда AST · строки 139–141

```
138 Захват лямбды — [&]
140 Возвращает ComponentData.ComponentName == ComponentName
```

<a id="sym-517713"></a>

## UCustomizableInstancePrivate::GetComponentData

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 145 · function

```
FCustomizableInstanceComponentData & UCustomizableInstancePrivate::GetComponentData(UE::Mutable::Private::FComponentId ComponentId)
```

Границы Ctags · строки 145–154

```
147 Объявляет — FCustomizableInstanceComponentData* Result = ComponentsData.FindByPredicate([&](const FCustomizableInstanceComponentData& ComponentData) { return ComponentData.ComponentId == ComponentId; });
152 Вызывает check(Result)
153 Возвращает *Result
```

<a id="sym-517714"></a>

## UCustomizableInstancePrivate::GetComponentData::__anon146e3c230302

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 148 · function

```
UCustomizableInstancePrivate::GetComponentData::__anon146e3c230302(const FCustomizableInstanceComponentData& ComponentData)
```

Лямбда AST · строки 148–150

```
147 Захват лямбды — [&]
149 Возвращает ComponentData.ComponentId == ComponentId
```

<a id="sym-517715"></a>

## UCustomizableObjectInstance::UCustomizableObjectInstance

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 157 · function

```
UCustomizableObjectInstance::UCustomizableObjectInstance()
```

AST · строки 157–161

```
159 Вызывает SetFlags(RF_Transactional)
160 Записывает в PrivateData значение CreateDefaultSubobject<UCustomizableInstancePrivate>(TEXT("Private"))
```

<a id="sym-517716"></a>

## UCustomizableInstancePrivate::CopyParametersFromInstance

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 164 · function

```
void UCustomizableInstancePrivate::CopyParametersFromInstance(UCustomizableObjectInstance * Instance)
```

AST · строки 164–181

```
166 Если (!Instance)
168   Завершает вызов без значения
171 Объявляет — FCustomizableObjectInstanceDescriptor& Descriptor = Instance->GetPrivate()->GetDescriptor();
173 Объявляет — UCustomizableObject* InCustomizableObject = Descriptor.GetCustomizableObject();
175 Ветка препроцессора — #if WITH_EDITOR
177   Вызывает BindObjectDelegates(GetPublic()->GetCustomizableObject(), Descriptor.GetCustomizableObject())
180 Записывает в GetPublic()->Descriptor значение Descriptor
```

<a id="sym-517717"></a>

## GetTypeHash

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 184 · function

```
uint32 GetTypeHash(const FMaterialReuseCacheKey & Key)
```

AST · строки 184–191

```
186 Объявляет — uint32 Hash = GetTypeHash(Key.MaterialTemplate);
188 Записывает в Hash значение HashCombine(Hash, Key.Root)
190 Возвращает Hash
```

<a id="sym-517718"></a>

## GetTypeHash

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 193 · function

```
uint32 GetTypeHash(const FTextureReuseCacheKey & Key)
```

AST · строки 193–196

```
195 Возвращает Key.Root
```

<a id="sym-517719"></a>

## UCustomizableInstancePrivate::PostDuplicate

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 200 · function

```
void UCustomizableInstancePrivate::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 200–206

```
202 Вызывает Super::PostDuplicate(bDuplicateForPIE)
205 Вызывает InvalidateGeneratedData()
```

<a id="sym-517720"></a>

## UCustomizableInstancePrivate::OnPostCompile

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 209 · function

```
void UCustomizableInstancePrivate::OnPostCompile()
```

AST · строки 209–213

```
211 Вызывает GetDescriptor().ReloadParameters()
212 Вызывает InvalidateGeneratedData()
```

<a id="sym-517721"></a>

## UCustomizableInstancePrivate::OnObjectStatusChanged

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 216 · function

```
void UCustomizableInstancePrivate::OnObjectStatusChanged(FCustomizableObjectStatus::EState Previous,FCustomizableObjectStatus::EState Next)
```

AST · строки 216–222

```
218 Если (Previous != Next && Next == FCustomizableObjectStatus::EState::ModelLoaded)
220   Вызывает OnPostCompile()
```

<a id="sym-517722"></a>

## UCustomizableInstancePrivate::BindObjectDelegates

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 225 · function

```
void UCustomizableInstancePrivate::BindObjectDelegates(UCustomizableObject * CurrentCustomizableObject,UCustomizableObject * NewCustomizableObject)
```

AST · строки 225–243

```
227 Если (CurrentCustomizableObject == NewCustomizableObject)
229   Завершает вызов без значения
233 Если (IsValid(CurrentCustomizableObject))
235   Вызывает CurrentCustomizableObject->GetPrivate()->Status.GetOnStateChangedDelegate().RemoveAll(this)
239 Если (NewCustomizableObject)
241   Вызывает NewCustomizableObject->GetPrivate()->Status.GetOnStateChangedDelegate().AddUObject(this, &UCustomizableInstancePrivate::OnObjectStatusChanged)
```

<a id="sym-517723"></a>

## UCustomizableObjectInstance::CanEditChange

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 246 · function

```
bool UCustomizableObjectInstance::CanEditChange(const FProperty * InProperty) const
```

AST · строки 246–263

```
248 Объявляет — bool bIsMutable = Super::CanEditChange(InProperty);
249 Если (bIsMutable && InProperty != NULL)
251   Если (InProperty->GetFName() == TEXT("CustomizationObject"))
253     Записывает в bIsMutable значение false
256   Если (InProperty->GetFName() == TEXT("ParameterName"))
258     Записывает в bIsMutable значение false
262 Возвращает bIsMutable
```

<a id="sym-517724"></a>

## UCustomizableObjectInstance::PostTransacted

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 265 · function

```
void UCustomizableObjectInstance::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

AST · строки 265–275

```
267 Вызывает Super::PostTransacted(TransactionEvent)
269 Если (TransactionEvent.GetEventType() == ETransactionObjectEventType::UndoRedo)
271   Вызывает UpdateSkeletalMeshAsync(true, true)
274 Вызывает GetPrivate()->OnInstanceTransactedDelegate.Broadcast(TransactionEvent)
```

<a id="sym-517725"></a>

## UCustomizableObjectInstance::IsEditorOnly

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 280 · function

```
bool UCustomizableObjectInstance::IsEditorOnly() const
```

AST · строки 280–287

```
282 Если (UCustomizableObject* CustomizableObject = GetCustomizableObject())
284   Возвращает CustomizableObject->IsEditorOnly()
286 Возвращает false
```

<a id="sym-517726"></a>

## UCustomizableObjectInstance::PostInitProperties

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 289 · function

```
void UCustomizableObjectInstance::PostInitProperties()
```

AST · строки 289–293

```
291 Вызывает Super::PostInitProperties()
292 Вызывает UCustomizableObjectSystemPrivate::RegisterCustomizableObjectInstance(*this)
```

<a id="sym-517727"></a>

## UCustomizableObjectInstance::BeginDestroy

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 296 · function

```
void UCustomizableObjectInstance::BeginDestroy()
```

AST · строки 296–308

```
298 Если (PrivateData)
300   Ветка препроцессора — #if WITH_EDITOR
302     Вызывает PrivateData->BindObjectDelegates(GetCustomizableObject(), nullptr)
306 Вызывает UCustomizableObjectSystemPrivate::UnregisterCustomizableObjectInstance(*this)
307 Вызывает Super::BeginDestroy()
```

<a id="sym-517728"></a>

## UCustomizableObjectInstance::DestroyLiveUpdateInstance

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 311 · function

```
void UCustomizableObjectInstance::DestroyLiveUpdateInstance()
```

AST · строки 311–314

```
313 Вызывает GetPrivate()->LiveInstance.Reset()
```

<a id="sym-517729"></a>

## UCustomizableObjectInstance::Serialize

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 317 · function

```
void UCustomizableObjectInstance::Serialize(FArchive & Ar)
```

AST · строки 317–381

```
319 Вызывает Super::Serialize(Ar)
321 Вызывает Ar.UsingCustomVersion(FCustomizableObjectCustomVersion::GUID)
323 Объявляет — const int32 CustomizableObjectCustomVersion = GetLinkerCustomVersion(FCustomizableObjectCustomVersion::GUID);
325 Если (CustomizableObjectCustomVersion < FCustomizableObjectCustomVersion::GroupProjectorIntToScalarIndex)
327   Объявляет — TArray<int32> IntParametersToMove;
330   Цикл — for (int32 i = 0; i < IntParameters_DEPRECATED.Num(); ++i)
332     Если (IntParameters_DEPRECATED[i].ParameterName.EndsWith(NUM_LAYERS_PARAMETER_POSTFIX, ESearchCase::CaseSensitive))
334       Объявляет — FString ParameterNamePrefix, Aux;
335       Объявляет — const bool bSplit = IntParameters_DEPRECATED[i].ParameterName.Split(NUM_LAYERS_PARAMETER_POSTFIX, &ParameterNamePrefix, &Aux);
336       Вызывает check(bSplit)
339       Цикл — for (int32 j = 0; j < IntParameters_DEPRECATED.Num(); ++j)
341         Если (i != j)
343           Если (IntParameters_DEPRECATED[j].ParameterName.StartsWith(ParameterNamePrefix, ESearchCase::CaseSensitive) && IntParameters_DEPRECATED[j].ParameterName.EndsWith(POSE_PARAMETER_POSTFIX, ESearchCase::CaseSensitive))
346             Вызывает IntParametersToMove.Add(i)
347             Выходит из ближайшего цикла или switch — break;
355   Цикл — for (int32 i = 0; i < IntParametersToMove.Num(); ++i)
357     Вызывает FloatParameters_DEPRECATED.AddDefaulted()
358     Записывает в FloatParameters_DEPRECATED.Last().ParameterName значение IntParameters_DEPRECATED[IntParametersToMove[i]].ParameterName
359     Записывает в FloatParameters_DEPRECATED.Last().ParameterValue значение FCString::Atoi(*IntParameters_DEPRECATED[IntParametersToMove[i]].ParameterValueName)
360     Записывает в FloatParameters_DEPRECATED.Last().Id значение IntParameters_DEPRECATED[IntParametersToMove[i]].Id
364   Цикл — for (int32 i = IntParametersToMove.Num() - 1; i >= 0; --i)
366     Вызывает IntParameters_DEPRECATED.RemoveAt(IntParametersToMove[i])
370 Если (CustomizableObjectCustomVersion < FCustomizableObjectCustomVersion::CustomizableObjectInstanceDescriptor)
372   Записывает в Descriptor.CustomizableObject значение CustomizableObject_DEPRECATED
374   Записывает в Descriptor.BoolParameters значение BoolParameters_DEPRECATED
375   Записывает в Descriptor.IntParameters значение IntParameters_DEPRECATED
376   Записывает в Descriptor.FloatParameters значение FloatParameters_DEPRECATED
377   Записывает в Descriptor.TextureParameters значение TextureParameters_DEPRECATED
378   Записывает в Descriptor.VectorParameters значение VectorParameters_DEPRECATED
379   Записывает в Descriptor.ProjectorParameters значение ProjectorParameters_DEPRECATED
```

<a id="sym-517730"></a>

## UCustomizableObjectInstance::PostLoad

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 384 · function

```
void UCustomizableObjectInstance::PostLoad()
```

AST · строки 384–396

```
386 Вызывает Super::PostLoad()
388 Ветка препроцессора — #if WITH_EDITOR
389   Вызывает PrivateData->BindObjectDelegates(nullptr, GetCustomizableObject())
394 Вызывает Descriptor.ReloadParameters()
395 Вызывает GetPrivate()->InvalidateGeneratedData()
```

<a id="sym-517731"></a>

## UCustomizableObjectInstance::GetDesc

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 399 · function

```
FString UCustomizableObjectInstance::GetDesc()
```

AST · строки 399–408

```
401 Объявляет — FString ObjectName = "Missing Object";
402 Если (UCustomizableObject* CustomizableObject = GetCustomizableObject())
404   Записывает в ObjectName значение CustomizableObject->GetName()
407 Возвращает FString::Printf(TEXT("Instance of [%s]"), *ObjectName)
```

<a id="sym-517732"></a>

## UCustomizableObjectInstance::GetProjectorValueRange

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 411 · function

```
int32 UCustomizableObjectInstance::GetProjectorValueRange(const FString & ParamName) const
```

Возвращает результат Descriptor.GetProjectorValueRange с аргументами ParamName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 411–414

```
413 Возвращает Descriptor.GetProjectorValueRange(ParamName)
```

<a id="sym-517733"></a>

## UCustomizableObjectInstance::GetIntValueRange

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 417 · function

```
int32 UCustomizableObjectInstance::GetIntValueRange(const FString & ParamName) const
```

Возвращает результат Descriptor.GetIntValueRange с аргументами ParamName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 417–420

```
419 Возвращает Descriptor.GetIntValueRange(ParamName)
```

<a id="sym-517734"></a>

## UCustomizableObjectInstance::GetFloatValueRange

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 423 · function

```
int32 UCustomizableObjectInstance::GetFloatValueRange(const FString & ParamName) const
```

Возвращает результат Descriptor.GetFloatValueRange с аргументами ParamName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 423–426

```
425 Возвращает Descriptor.GetFloatValueRange(ParamName)
```

<a id="sym-517735"></a>

## UCustomizableObjectInstance::GetTextureValueRange

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 429 · function

```
int32 UCustomizableObjectInstance::GetTextureValueRange(const FString & ParamName) const
```

Возвращает результат Descriptor.GetTextureValueRange с аргументами ParamName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 429–432

```
431 Возвращает Descriptor.GetTextureValueRange(ParamName)
```

<a id="sym-517736"></a>

## UCustomizableObjectInstance::SetObject

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 435 · function

```
void UCustomizableObjectInstance::SetObject(UCustomizableObject * InObject)
```

AST · строки 435–443

```
437 Ветка препроцессора — #if WITH_EDITOR
439   Вызывает PrivateData->BindObjectDelegates(GetCustomizableObject(), InObject)
442 Вызывает Descriptor.SetCustomizableObject(InObject)
```

<a id="sym-517737"></a>

## UCustomizableObjectInstance::GetCustomizableObject

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 446 · function

```
UCustomizableObject * UCustomizableObjectInstance::GetCustomizableObject() const
```

AST · строки 446–449

```
448 Возвращает Descriptor.CustomizableObject
```

<a id="sym-517738"></a>

## UCustomizableObjectInstance::GetBuildParameterRelevancy

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 452 · function

```
bool UCustomizableObjectInstance::GetBuildParameterRelevancy() const
```

Возвращает результат Descriptor.GetBuildParameterRelevancy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 452–455

```
454 Возвращает Descriptor.GetBuildParameterRelevancy()
```

<a id="sym-517739"></a>

## UCustomizableObjectInstance::SetBuildParameterRelevancy

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 458 · function

```
void UCustomizableObjectInstance::SetBuildParameterRelevancy(bool Value)
```

Передаёт управление Descriptor.SetBuildParameterRelevancy с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 458–461

```
460 Вызывает Descriptor.SetBuildParameterRelevancy(Value)
```

<a id="sym-517740"></a>

## UCustomizableInstancePrivate::GetState

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 464 · function

```
int32 UCustomizableInstancePrivate::GetState() const
```

AST · строки 464–467

```
466 Возвращает GetPublic()->Descriptor.GetState()
```

<a id="sym-517741"></a>

## UCustomizableInstancePrivate::SetState

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 470 · function

```
void UCustomizableInstancePrivate::SetState(const int32 InState)
```

AST · строки 470–473

```
472 Вызывает GetPublic()->Descriptor.SetState(InState)
```

<a id="sym-517742"></a>

## UCustomizableObjectInstance::GetCurrentState

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 476 · function

```
FString UCustomizableObjectInstance::GetCurrentState() const
```

Возвращает результат Descriptor.GetCurrentState без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 476–479

```
478 Возвращает Descriptor.GetCurrentState()
```

<a id="sym-517743"></a>

## UCustomizableObjectInstance::SetCurrentState

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 482 · function

```
void UCustomizableObjectInstance::SetCurrentState(const FString & StateName)
```

Передаёт управление Descriptor.SetCurrentState с аргументами StateName. Сам вызов записан как отдельная инструкция.

AST · строки 482–485

```
484 Вызывает Descriptor.SetCurrentState(StateName)
```

<a id="sym-517744"></a>

## UCustomizableInstancePrivate::RegisterCustomizableObjectInstanceUsage

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 488 · function

```
void UCustomizableInstancePrivate::RegisterCustomizableObjectInstanceUsage(UCustomizableObjectInstanceUsage & Obj)
```

AST · строки 488–502

```
490 Если (!Obj.IsTemplate() && !InstanceUsages.Contains(&Obj))
492   Вызывает InstanceUsages.Add(&Obj)
494   Объявляет — UCustomizableObjectInstance* Instance = GetPublic();
495   Вызывает UCustomizableObjectSystemPrivate::RegisterInstanceToAutomaticUpdateList(*Instance)
497   Если (!Obj.GetSkipSetReferenceSkeletalMesh())
499     Вызывает UCustomizableObjectSystemPrivate::RegisterInstanceToPendinSetReferenceSkeletalMeshList(*Instance)
```

<a id="sym-517745"></a>

## UCustomizableInstancePrivate::UnregisterCustomizableObjectInstanceUsage

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 505 · function

```
void UCustomizableInstancePrivate::UnregisterCustomizableObjectInstanceUsage(UCustomizableObjectInstanceUsage & Obj)
```

AST · строки 505–516

```
507 Если (!Obj.IsTemplate())
509   Вызывает InstanceUsages.Remove(&Obj)
511   Если (InstanceUsages.IsEmpty())
513     Вызывает UCustomizableObjectSystemPrivate::UnregisterInstanceFromAutomaticUpdateList(*GetPublic())
```

<a id="sym-517746"></a>

## UCustomizableInstancePrivate::IsParameterRelevant

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 519 · function

```
bool UCustomizableInstancePrivate::IsParameterRelevant(uint32 ParameterIndex) const
```

Возвращает результат RelevantParameters.Contains с аргументами ParameterIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 519–523

```
522 Возвращает RelevantParameters.Contains(ParameterIndex)
```

<a id="sym-517747"></a>

## UCustomizableObjectInstance::IsParameterRelevant

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 526 · function

```
bool UCustomizableObjectInstance::IsParameterRelevant(const FString & ParamName) const
```

AST · строки 526–538

```
528 Объявляет — UCustomizableObject* CustomizableObject = GetCustomizableObject();
530 Если (!CustomizableObject)
532   Возвращает false
536 Объявляет — int32 ParameterIndexInObject = CustomizableObject->GetPrivate()->FindParameter(ParamName);
537 Возвращает GetPrivate()->RelevantParameters.Contains(ParameterIndexInObject)
```

<a id="sym-517748"></a>

## UCustomizableObjectInstance::IsParameterDirty

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 541 · function

```
bool UCustomizableObjectInstance::IsParameterDirty(const FString & ParamName,const int32 RangeIndex) const
```

AST · строки 541–752

```
543 Выбор ветви — switch (Descriptor.CustomizableObject->GetParameterTypeByName(ParamName))
545   Ветка EMutableParameterType::None
546     Возвращает false
548   Ветка EMutableParameterType::Projector
550     Объявляет — const FCustomizableObjectProjectorParameterValue* Result = Descriptor.ProjectorParameters.FindByPredicate([&](const FCustomizableObjectProjectorParameterValue& Value) { return Value.ParameterName == ParamName; });
555     Объявляет — const FCustomizableObjectProjectorParameterValue* ResultCommited = GetPrivate()->CommittedDescriptor.ProjectorParameters.FindByPredicate([&](const FCustomizableObjectProjectorParameterValue& Value) { return Value.ParameterName == ParamName; });
560     Если (Result && ResultCommited)
562       Если (RangeIndex == INDEX_NONE)
564         Возвращает Result->Value == ResultCommited->Value
566       Иначе
568         Если (Result->RangeValues.IsValidIndex(RangeIndex) && ResultCommited->RangeValues.IsValidIndex(RangeIndex))
570           Возвращает Result->RangeValues[RangeIndex] == ResultCommited->RangeValues[RangeIndex]
572         Иначе
574           Возвращает Result->RangeValues.Num() != ResultCommited->RangeValues.Num()
578     Иначе
580       Возвращает Result != ResultCommited
583   Ветка EMutableParameterType::Texture
585     Объявляет — const FCustomizableObjectTextureParameterValue* Result = Descriptor.TextureParameters.FindByPredicate([&](const FCustomizableObjectTextureParameterValue& Value) { return Value.ParameterName == ParamName; });
590     Объявляет — const FCustomizableObjectTextureParameterValue* ResultCommited = GetPrivate()->CommittedDescriptor.TextureParameters.FindByPredicate([&](const FCustomizableObjectTextureParameterValue& Value) { return Value.ParameterName == ParamName; });
595     Если (Result && ResultCommited)
597       Если (RangeIndex == INDEX_NONE)
599         Возвращает Result->ParameterValue == ResultCommited->ParameterValue
601       Иначе
603         Если (Result->ParameterRangeValues.IsValidIndex(RangeIndex) && ResultCommited->ParameterRangeValues.IsValidIndex(RangeIndex))
605           Возвращает Result->ParameterRangeValues[RangeIndex] == ResultCommited->ParameterRangeValues[RangeIndex]
607         Иначе
609           Возвращает Result->ParameterRangeValues.Num() != ResultCommited->ParameterRangeValues.Num()
613     Иначе
615       Возвращает Result != ResultCommited
619   Ветка EMutableParameterType::Bool
621     Объявляет — const FCustomizableObjectBoolParameterValue* Result = Descriptor.BoolParameters.FindByPredicate([&](const FCustomizableObjectBoolParameterValue& Value) { return Value.ParameterName == ParamName; });
626     Объявляет — const FCustomizableObjectBoolParameterValue* ResultCommited = GetPrivate()->CommittedDescriptor.BoolParameters.FindByPredicate([&](const FCustomizableObjectBoolParameterValue& Value) { return Value.ParameterName == ParamName; });
631     Если (Result && ResultCommited)
633       Если (RangeIndex == INDEX_NONE)
635         Возвращает Result->ParameterValue == ResultCommited->ParameterValue
637       Иначе
639         Возвращает false
642     Иначе
644       Возвращает Result != ResultCommited
647   Ветка EMutableParameterType::Int
649     Объявляет — const FCustomizableObjectIntParameterValue* Result = Descriptor.IntParameters.FindByPredicate([&](const FCustomizableObjectIntParameterValue& Value) { return Value.ParameterName == ParamName; });
654     Объявляет — const FCustomizableObjectIntParameterValue* ResultCommited = GetPrivate()->CommittedDescriptor.IntParameters.FindByPredicate([&](const FCustomizableObjectIntParameterValue& Value) { return Value.ParameterName == ParamName; });
659     Если (Result && ResultCommited)
661       Если (RangeIndex == INDEX_NONE)
663         Возвращает Result->ParameterValueName == ResultCommited->ParameterValueName
665       Иначе
667         Если (Result->ParameterRangeValueNames.IsValidIndex(RangeIndex) && ResultCommited->ParameterRangeValueNames.IsValidIndex(RangeIndex))
669           Возвращает Result->ParameterRangeValueNames[RangeIndex] == ResultCommited->ParameterRangeValueNames[RangeIndex]
671         Иначе
673           Возвращает Result->ParameterRangeValueNames.Num() != ResultCommited->ParameterRangeValueNames.Num()
677     Иначе
679       Возвращает Result != ResultCommited
683   Ветка EMutableParameterType::Float
685     Объявляет — const FCustomizableObjectFloatParameterValue* Result = Descriptor.FloatParameters.FindByPredicate([&](const FCustomizableObjectFloatParameterValue& Value) { return Value.ParameterName == ParamName; });
690     Объявляет — const FCustomizableObjectFloatParameterValue* ResultCommited = GetPrivate()->CommittedDescriptor.FloatParameters.FindByPredicate([&](const FCustomizableObjectFloatParameterValue& Value) { return Value.ParameterName == ParamName; });
695     Если (Result && ResultCommited)
697       Если (RangeIndex == INDEX_NONE)
699         Возвращает Result->ParameterValue == ResultCommited->ParameterValue
701       Иначе
703         Если (Result->ParameterRangeValues.IsValidIndex(RangeIndex) && ResultCommited->ParameterRangeValues.IsValidIndex(RangeIndex))
705           Возвращает Result->ParameterRangeValues[RangeIndex] == ResultCommited->ParameterRangeValues[RangeIndex]
707         Иначе
709           Возвращает Result->ParameterRangeValues.Num() != ResultCommited->ParameterRangeValues.Num()
713     Иначе
715       Возвращает Result != ResultCommited
719   Ветка EMutableParameterType::Color
721     Объявляет — const FCustomizableObjectVectorParameterValue* Result = Descriptor.VectorParameters.FindByPredicate([&](const FCustomizableObjectVectorParameterValue& Value) { return Value.ParameterName == ParamName; });
726     Объявляет — const FCustomizableObjectVectorParameterValue* ResultCommited = GetPrivate()->CommittedDescriptor.VectorParameters.FindByPredicate([&](const FCustomizableObjectVectorParameterValue& Value) { return Value.ParameterName == ParamName; });
731     Если (Result && ResultCommited)
733       Если (RangeIndex == INDEX_NONE)
735         Возвращает Result->ParameterValue == ResultCommited->ParameterValue
737       Иначе
739         Возвращает false
742     Иначе
744       Возвращает Result != ResultCommited
748   Ветка default
749     Вызывает unimplemented()
750     Возвращает false
```

<a id="sym-517749"></a>

## UCustomizableObjectInstance::IsParameterDirty::__anon146e3c230402

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 551 · function

```
UCustomizableObjectInstance::IsParameterDirty::__anon146e3c230402(const FCustomizableObjectProjectorParameterValue& Value)
```

Лямбда AST · строки 551–553

```
550 Захват лямбды — [&]
552 Возвращает Value.ParameterName == ParamName
```

<a id="sym-517750"></a>

## UCustomizableObjectInstance::IsParameterDirty::__anon146e3c230502

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 556 · function

```
UCustomizableObjectInstance::IsParameterDirty::__anon146e3c230502(const FCustomizableObjectProjectorParameterValue& Value)
```

Лямбда AST · строки 556–558

```
555 Захват лямбды — [&]
557 Возвращает Value.ParameterName == ParamName
```

<a id="sym-517751"></a>

## UCustomizableObjectInstance::IsParameterDirty::__anon146e3c230602

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 586 · function

```
UCustomizableObjectInstance::IsParameterDirty::__anon146e3c230602(const FCustomizableObjectTextureParameterValue& Value)
```

Лямбда AST · строки 586–588

```
585 Захват лямбды — [&]
587 Возвращает Value.ParameterName == ParamName
```

<a id="sym-517752"></a>

## UCustomizableObjectInstance::IsParameterDirty::__anon146e3c230702

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 591 · function

```
UCustomizableObjectInstance::IsParameterDirty::__anon146e3c230702(const FCustomizableObjectTextureParameterValue& Value)
```

Лямбда AST · строки 591–593

```
590 Захват лямбды — [&]
592 Возвращает Value.ParameterName == ParamName
```

<a id="sym-517753"></a>

## UCustomizableObjectInstance::IsParameterDirty::__anon146e3c230802

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 622 · function

```
UCustomizableObjectInstance::IsParameterDirty::__anon146e3c230802(const FCustomizableObjectBoolParameterValue& Value)
```

Лямбда AST · строки 622–624

```
621 Захват лямбды — [&]
623 Возвращает Value.ParameterName == ParamName
```

<a id="sym-517754"></a>

## UCustomizableObjectInstance::IsParameterDirty::__anon146e3c230902

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 627 · function

```
UCustomizableObjectInstance::IsParameterDirty::__anon146e3c230902(const FCustomizableObjectBoolParameterValue& Value)
```

Лямбда AST · строки 627–629

```
626 Захват лямбды — [&]
628 Возвращает Value.ParameterName == ParamName
```

<a id="sym-517755"></a>

## UCustomizableObjectInstance::IsParameterDirty::__anon146e3c230a02

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 650 · function

```
UCustomizableObjectInstance::IsParameterDirty::__anon146e3c230a02(const FCustomizableObjectIntParameterValue& Value)
```

Лямбда AST · строки 650–652

```
649 Захват лямбды — [&]
651 Возвращает Value.ParameterName == ParamName
```

<a id="sym-517756"></a>

## UCustomizableObjectInstance::IsParameterDirty::__anon146e3c230b02

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 655 · function

```
UCustomizableObjectInstance::IsParameterDirty::__anon146e3c230b02(const FCustomizableObjectIntParameterValue& Value)
```

Лямбда AST · строки 655–657

```
654 Захват лямбды — [&]
656 Возвращает Value.ParameterName == ParamName
```

<a id="sym-517757"></a>

## UCustomizableObjectInstance::IsParameterDirty::__anon146e3c230c02

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 686 · function

```
UCustomizableObjectInstance::IsParameterDirty::__anon146e3c230c02(const FCustomizableObjectFloatParameterValue& Value)
```

Лямбда AST · строки 686–688

```
685 Захват лямбды — [&]
687 Возвращает Value.ParameterName == ParamName
```

<a id="sym-517758"></a>

## UCustomizableObjectInstance::IsParameterDirty::__anon146e3c230d02

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 691 · function

```
UCustomizableObjectInstance::IsParameterDirty::__anon146e3c230d02(const FCustomizableObjectFloatParameterValue& Value)
```

Лямбда AST · строки 691–693

```
690 Захват лямбды — [&]
692 Возвращает Value.ParameterName == ParamName
```

<a id="sym-517759"></a>

## UCustomizableObjectInstance::IsParameterDirty::__anon146e3c230e02

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 722 · function

```
UCustomizableObjectInstance::IsParameterDirty::__anon146e3c230e02(const FCustomizableObjectVectorParameterValue& Value)
```

Лямбда AST · строки 722–724

```
721 Захват лямбды — [&]
723 Возвращает Value.ParameterName == ParamName
```

<a id="sym-517760"></a>

## UCustomizableObjectInstance::IsParameterDirty::__anon146e3c230f02

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 727 · function

```
UCustomizableObjectInstance::IsParameterDirty::__anon146e3c230f02(const FCustomizableObjectVectorParameterValue& Value)
```

Лямбда AST · строки 727–729

```
726 Захват лямбды — [&]
728 Возвращает Value.ParameterName == ParamName
```

<a id="sym-517761"></a>

## UCustomizableInstancePrivate::PostEditChangePropertyWithoutEditor

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 755 · function

```
void UCustomizableInstancePrivate::PostEditChangePropertyWithoutEditor()
```

AST · строки 755–771

```
757 Вызывает MUTABLE_CPUPROFILER_SCOPE(UCustomizableInstancePrivate::PostEditChangePropertyWithoutEditor)
759 Перебор — for (TTuple<FName, TObjectPtr<USkeletalMesh>>& Tuple : SkeletalMeshes)
761   Объявляет — USkeletalMesh* SkeletalMesh = Tuple.Get<1>();
763   Если (SkeletalMesh && SkeletalMesh->GetResourceForRendering() && !SkeletalMesh->GetResourceForRendering()->IsInitialized())
765     Вызывает MUTABLE_CPUPROFILER_SCOPE(InitResources)
768     Вызывает SkeletalMesh->InitResources()
```

<a id="sym-517762"></a>

## UCustomizableObjectInstance::UpdateSkeletalMeshAsync

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 774 · function

```
void UCustomizableObjectInstance::UpdateSkeletalMeshAsync(bool,bool bForceHighPriority)
```

AST · строки 774–783

```
776 Объявляет — UCustomizableObjectSystemPrivate* SystemPrivate = UCustomizableObjectSystem::GetInstance()->GetPrivate();
778 Объявляет — const TSharedRef<FUpdateContextPrivate> Context = MakeShared<FUpdateContextPrivate>();
779 Записывает в Context->Instance значение this
780 Записывает в Context->bIsHighPriority значение bForceHighPriority
782 Вызывает SystemPrivate->EnqueueUpdateSkeletalMesh(Context)
```

<a id="sym-517763"></a>

## UCustomizableObjectInstance::UpdateSkeletalMeshAsyncResult

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 786 · function

```
void UCustomizableObjectInstance::UpdateSkeletalMeshAsyncResult(FInstanceUpdateDelegate Callback,bool,bool bForceHighPriority)
```

AST · строки 786–796

```
788 Объявляет — UCustomizableObjectSystemPrivate* SystemPrivate = UCustomizableObjectSystem::GetInstance()->GetPrivate();
790 Объявляет — const TSharedRef<FUpdateContextPrivate> Context = MakeShared<FUpdateContextPrivate>();
791 Записывает в Context->Instance значение this
792 Записывает в Context->bIsHighPriority значение bForceHighPriority
793 Записывает в Context->UpdateCallback значение Callback
795 Вызывает SystemPrivate->EnqueueUpdateSkeletalMesh(Context)
```

<a id="sym-517764"></a>

## UCustomizableObjectInstance::UpdateSkeletalMeshAsyncResult

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 799 · function

```
void UCustomizableObjectInstance::UpdateSkeletalMeshAsyncResult(FInstanceUpdateNativeDelegate Callback,bool,bool bForceHighPriority)
```

AST · строки 799–809

```
801 Объявляет — UCustomizableObjectSystemPrivate* SystemPrivate = UCustomizableObjectSystem::GetInstance()->GetPrivate();
803 Объявляет — const TSharedRef<FUpdateContextPrivate> Context = MakeShared<FUpdateContextPrivate>();
804 Записывает в Context->Instance значение this
805 Записывает в Context->bIsHighPriority значение bForceHighPriority
806 Записывает в Context->UpdateNativeCallback значение Callback
808 Вызывает SystemPrivate->EnqueueUpdateSkeletalMesh(Context)
```

<a id="sym-517765"></a>

## AreSkeletonsCompatible

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 813 · function

```
bool AreSkeletonsCompatible(const TArray<TObjectPtr<USkeleton>> & InSkeletons)
```

AST · строки 813–914

```
815 Вызывает MUTABLE_CPUPROFILER_SCOPE(AreSkeletonsCompatible)
817 Если (InSkeletons.IsEmpty())
819   Возвращает true
822 Объявляет — bool bCompatible = true;
824 Операция — struct FBoneToMergeInfo { FBoneToMergeInfo(const uint32 InBonePathHash, const uint32 InSkeletonIndex, const uint32 InParentBoneSkeletonIndex) : BonePathHash(InBonePathHash), SkeletonIndex(InSkeletonIndex), ParentBoneSkeletonIndex(InParentBoneSkeletonIndex) {} uint32 BonePathHash = 0; uint32 SkeletonIndex = 0; uint32 ParentBoneSkeletonIndex = 0; }
836 Объявляет — TMap<FName, FBoneToMergeInfo> BoneNamesToBoneInfo;
837 Вызывает BoneNamesToBoneInfo.Reserve(InSkeletons[0] ? InSkeletons[0]->GetReferenceSkeleton().GetNum() : 0)
839 Цикл — for (int32 SkeletonIndex = 0; SkeletonIndex < InSkeletons.Num(); ++SkeletonIndex)
841   Объявляет — const TObjectPtr<USkeleton> Skeleton = InSkeletons[SkeletonIndex];
842   Вызывает check(Skeleton)
844   Объявляет — const FReferenceSkeleton& ReferenceSkeleton = Skeleton->GetReferenceSkeleton();
845   Объявляет — const TArray<FMeshBoneInfo>& Bones = ReferenceSkeleton.GetRawRefBoneInfo();
847   Объявляет — const int32 NumBones = Bones.Num();
848   Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
850     Объявляет — const FMeshBoneInfo& Bone = Bones[BoneIndex];
853     Объявляет — const FName ParentName = Bone.ParentIndex != INDEX_NONE ? Bones[Bone.ParentIndex].Name : NAME_None;
854     Объявляет — const uint32 ParentHash = Bone.ParentIndex != INDEX_NONE ? GetTypeHash(ParentName) : 0;
857     Объявляет — const FBoneToMergeInfo* ParentBoneInfo = BoneNamesToBoneInfo.Find(ParentName);
858     Объявляет — const uint32 ParentBonePathHash = ParentBoneInfo ? ParentBoneInfo->BonePathHash : 0;
859     Объявляет — const uint32 ParentBoneSkeletonIndex = ParentBoneInfo ? ParentBoneInfo->SkeletonIndex : 0;
862     Объявляет — const uint32 BonePathHash = HashCombine(ParentBonePathHash, ParentHash);
865     Объявляет — const FBoneToMergeInfo* ExistingBoneInfo = BoneNamesToBoneInfo.Find(Bone.Name);
868     Если (!ExistingBoneInfo)
871       Вызывает BoneNamesToBoneInfo.Add(Bone.Name, FBoneToMergeInfo(BonePathHash, SkeletonIndex, ParentBoneSkeletonIndex))
873     Иначе
873       Если (ExistingBoneInfo->BonePathHash != BonePathHash)
875         Если (bCompatible)
878           Объявляет — FString Msg = TEXT("Failed to merge skeletons. Skeletons to merge: ");
879           Цикл — for (int32 AuxSkeletonIndex = 0; AuxSkeletonIndex < InSkeletons.Num(); ++AuxSkeletonIndex)
881             Если (InSkeletons[AuxSkeletonIndex] != nullptr)
883               Обновляет Msg операцией += с FString::Printf(TEXT("\n\t- %s"), *InSkeletons[AuxSkeletonIndex].GetName())
887           Вызывает UE_LOGF(LogMutable, Error, "%ls", *Msg)
889           Ветка препроцессора — #if WITH_EDITOR
890             Объявляет — FNotificationInfo Info(FText::FromString(TEXT("Mutable: Failed to merge skeletons. Invalid parent chain detected. Please check the output log for more information.")));
891             Записывает в Info.bFireAndForget значение true
892             Записывает в Info.FadeOutDuration значение 1.0f
893             Записывает в Info.ExpireDuration значение 10.0f
894             Вызывает FSlateNotificationManager::Get().AddNotification(Info)
897           Записывает в bCompatible значение false
901         Если (ExistingBoneInfo->ParentBoneSkeletonIndex != SkeletonIndex)
904           Вызывает UE_LOGF(LogMutable, Error, "[%ls] parent bone is different in skeletons [%ls] and [%ls].", *Bone.Name.ToString(), *InSkeletons[SkeletonIndex]->GetName(), *InSkeletons[ExistingBoneInfo->ParentBoneSkeletonIndex]->GetName())
913 Возвращает bCompatible
```

<a id="sym-517766"></a>

## AreSkeletonsCompatible::FBoneToMergeInfo::FBoneToMergeInfo

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 826 · function

```
AreSkeletonsCompatible::FBoneToMergeInfo::FBoneToMergeInfo(const uint32 InBonePathHash,const uint32 InSkeletonIndex,const uint32 InParentBoneSkeletonIndex)
```

AST · строки 826–828

```
826 Инициализирует — : BonePathHash(InBonePathHash), SkeletonIndex(InSkeletonIndex), ParentBoneSkeletonIndex(InParentBoneSkeletonIndex)
828 Пустое тело функции.
```

<a id="sym-517767"></a>

## MergeSkeletons

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 918 · function

```
USkeleton * MergeSkeletons(const TArray<TObjectPtr<USkeleton>> & SkeletonsToMerge,UCustomizableObject & CustomizableObject,bool & bOutCreatedNewSkeleton)
```

AST · строки 918–1014

```
920 Вызывает MUTABLE_CPUPROFILER_SCOPE(BuildSkeletonData_MergeSkeletons)
921 Записывает в bOutCreatedNewSkeleton значение false
923 Если (SkeletonsToMerge.Contains(nullptr))
925   Возвращает nullptr
929 Если (SkeletonsToMerge.Num() == 1)
931   Вызывает check(IsValid(SkeletonsToMerge[0]))
932   Возвращает SkeletonsToMerge[0]
935 Объявляет — TArray<FName> SkeletonIds;
936 Вызывает SkeletonIds.Reserve(SkeletonsToMerge.Num())
938 Перебор — for (const TObjectPtr<USkeleton>& Skeleton : SkeletonsToMerge)
940   Вызывает SkeletonIds.Add(Skeleton->GetFName())
943 Если (USkeleton* Skeleton = CustomizableObject.GetPrivate()->SkeletonCache.Get(SkeletonIds))
946   Если (IsValid(Skeleton))
948     Возвращает Skeleton
952 Ветка препроцессора — #if !UE_BUILD_SHIPPING
954   Если (!AreSkeletonsCompatible(SkeletonsToMerge))
956     Возвращает nullptr
960 Объявляет — FSkeletonMergeParams Params;
961 Записывает в Params.SkeletonsToMerge значение SkeletonsToMerge
963 Объявляет — USkeleton* FinalSkeleton = USkeletalMergingLibrary::MergeSkeletons(Params);
964 Если (!FinalSkeleton)
966   Объявляет — FString Msg = FString::Printf(TEXT("MergeSkeletons failed for Customizable Object [%s]. Skeletons involved: "), *CustomizableObject.GetName());
968   Объявляет — const int32 SkeletonCount = Params.SkeletonsToMerge.Num();
969   Цикл — for (int32 SkeletonIndex = 0; SkeletonIndex < SkeletonCount; ++SkeletonIndex)
971     Обновляет Msg операцией += с FString::Printf(TEXT(" [%s]"), *Params.SkeletonsToMerge[SkeletonIndex]->GetName())
974   Вызывает UE_LOGF(LogMutable, Error, "%ls", *Msg)
976 Иначе
978   Ветка препроцессора — #if WITH_EDITOR
979     Объявляет — uint32 CombinedSkeletonHash = INDEX_NONE;
983   Перебор — for (USkeleton* Skeleton : Params.SkeletonsToMerge)
985     Если (Skeleton)
987       Вызывает FinalSkeleton->AddCompatibleSkeleton(Skeleton)
989       Объявляет — const TArray<TSoftObjectPtr<USkeleton>>& CompatibleSkeletons = Skeleton->GetCompatibleSkeletons();
990       Перебор — for (const TSoftObjectPtr<USkeleton>& CompatibleSkeleton : CompatibleSkeletons)
992         Вызывает FinalSkeleton->AddCompatibleSkeletonSoft(CompatibleSkeleton)
995       Ветка препроцессора — #if WITH_EDITOR
996         Объявляет — const uint32 SkeletonHash = GetTypeHash(Skeleton->GetName());
997         Записывает в CombinedSkeletonHash значение HashCombine(CombinedSkeletonHash, SkeletonHash)
1003   Ветка препроцессора — #if WITH_EDITOR
1004     Вызывает FinalSkeleton->Rename(*FString::Printf(TEXT("%s_%lu"), *FinalSkeleton->GetName(), CombinedSkeletonHash))
1008   Вызывает CustomizableObject.GetPrivate()->SkeletonCache.Add(SkeletonIds, FinalSkeleton)
1010   Записывает в bOutCreatedNewSkeleton значение true
1013 Возвращает FinalSkeleton
```

<a id="sym-517768"></a>

## __anon146e3c231011::ClonePhysicsConstraintTemplate

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 1018 · function

```
TObjectPtr<UPhysicsConstraintTemplate> __anon146e3c231011::ClonePhysicsConstraintTemplate(const TObjectPtr<UPhysicsConstraintTemplate> & From,const TObjectPtr<UObject> & Outer,FName Name=NAME_None)
```

AST · строки 1018–1033

```
1024 Объявляет — TObjectPtr<UPhysicsConstraintTemplate> Result = NewObject<UPhysicsConstraintTemplate>(Outer, Name);
1026 Записывает в Result->DefaultInstance значение From->DefaultInstance
1027 Записывает в Result->ProfileHandles значение From->ProfileHandles
1028 Ветка препроцессора — #if WITH_EDITOR
1029   Вызывает Result->SetDefaultProfile(From->DefaultInstance)
1032 Возвращает Result
```

<a id="sym-517769"></a>

## __anon146e3c231011::MakeAggGeomFromMutablePhysics

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 1035 · function

```
FKAggregateGeom __anon146e3c231011::MakeAggGeomFromMutablePhysics(int32 BodyIndex,const UE::Mutable::Private::FPhysicsBody * MutablePhysicsBody)
```

AST · строки 1035–1175

```
1037 Объявляет — FKAggregateGeom BodyAggGeom;
1039 Объявляет — auto GetCollisionEnabledFormFlags = [](uint32 Flags) -> ECollisionEnabled::Type { return ECollisionEnabled::Type(Flags & 0xFF); };
1044 Объявляет — auto GetContributeToMassFromFlags = [](uint32 Flags) -> bool { return static_cast<bool>((Flags >> 8) & 1); };
1049 Объявляет — const int32 NumSpheres = MutablePhysicsBody->GetSphereCount(BodyIndex);
1050 Объявляет — TArray<FKSphereElem>& AggSpheres = BodyAggGeom.SphereElems;
1051 Вызывает AggSpheres.Empty(NumSpheres)
1052 Цикл — for (int32 I = 0; I < NumSpheres; ++I)
1054   Объявляет — uint32 Flags = MutablePhysicsBody->GetSphereFlags(BodyIndex, I);
1055   Объявляет — FString Name = MutablePhysicsBody->GetSphereName(BodyIndex, I);
1057   Объявляет — FVector3f Position;
1058   Объявляет — float Radius;
1060   Вызывает MutablePhysicsBody->GetSphere(BodyIndex, I, Position, Radius)
1061   Объявляет — FKSphereElem& NewElem = AggSpheres.AddDefaulted_GetRef();
1063   Записывает в NewElem.Center значение FVector(Position)
1064   Записывает в NewElem.Radius значение Radius
1065   Вызывает NewElem.SetContributeToMass(GetContributeToMassFromFlags(Flags))
1066   Вызывает NewElem.SetCollisionEnabled(GetCollisionEnabledFormFlags(Flags))
1067   Вызывает NewElem.SetName(FName(*Name))
1070 Объявляет — const int32 NumBoxes = MutablePhysicsBody->GetBoxCount(BodyIndex);
1071 Объявляет — TArray<FKBoxElem>& AggBoxes = BodyAggGeom.BoxElems;
1072 Вызывает AggBoxes.Empty(NumBoxes)
1073 Цикл — for (int32 I = 0; I < NumBoxes; ++I)
1075   Объявляет — uint32 Flags = MutablePhysicsBody->GetBoxFlags(BodyIndex, I);
1076   Объявляет — FString Name = MutablePhysicsBody->GetBoxName(BodyIndex, I);
1078   Объявляет — FVector3f Position;
1079   Объявляет — FQuat4f Orientation ;
1081   Объявляет — FVector3f Size;
1082   Вызывает MutablePhysicsBody->GetBox(BodyIndex, I, Position, Orientation, Size)
1084   Объявляет — FKBoxElem& NewElem = AggBoxes.AddDefaulted_GetRef();
1086   Записывает в NewElem.Center значение FVector(Position)
1087   Записывает в NewElem.Rotation значение FRotator(Orientation.Rotator())
1088   Записывает в NewElem.X значение Size.X
1089   Записывает в NewElem.Y значение Size.Y
1090   Записывает в NewElem.Z значение Size.Z
1091   Вызывает NewElem.SetContributeToMass(GetContributeToMassFromFlags(Flags))
1092   Вызывает NewElem.SetCollisionEnabled(GetCollisionEnabledFormFlags(Flags))
1093   Вызывает NewElem.SetName(FName(*Name))
1116 Объявляет — TArray<FKSphylElem>& AggSphyls = BodyAggGeom.SphylElems;
1117 Объявляет — const int32 NumSphyls = MutablePhysicsBody->GetSphylCount(BodyIndex);
1118 Вызывает AggSphyls.Empty(NumSphyls)
1120 Цикл — for (int32 I = 0; I < NumSphyls; ++I)
1122   Объявляет — uint32 Flags = MutablePhysicsBody->GetSphylFlags(BodyIndex, I);
1123   Объявляет — FString Name = MutablePhysicsBody->GetSphylName(BodyIndex, I);
1125   Объявляет — FVector3f Position;
1126   Объявляет — FQuat4f Orientation;
1127   Объявляет — float Radius;
1128   Объявляет — float Length;
1130   Вызывает MutablePhysicsBody->GetSphyl(BodyIndex, I, Position, Orientation, Radius, Length)
1132   Объявляет — FKSphylElem& NewElem = AggSphyls.AddDefaulted_GetRef();
1134   Записывает в NewElem.Center значение FVector(Position)
1135   Записывает в NewElem.Rotation значение FRotator(Orientation.Rotator())
1136   Записывает в NewElem.Radius значение Radius
1137   Записывает в NewElem.Length значение Length
1139   Вызывает NewElem.SetContributeToMass(GetContributeToMassFromFlags(Flags))
1140   Вызывает NewElem.SetCollisionEnabled(GetCollisionEnabledFormFlags(Flags))
1141   Вызывает NewElem.SetName(FName(*Name))
1144 Объявляет — TArray<FKTaperedCapsuleElem>& AggTaperedCapsules = BodyAggGeom.TaperedCapsuleElems;
1145 Объявляет — const int32 NumTaperedCapsules = MutablePhysicsBody->GetTaperedCapsuleCount(BodyIndex);
1146 Вызывает AggTaperedCapsules.Empty(NumTaperedCapsules)
1148 Цикл — for (int32 I = 0; I < NumTaperedCapsules; ++I)
1150   Объявляет — uint32 Flags = MutablePhysicsBody->GetTaperedCapsuleFlags(BodyIndex, I);
1151   Объявляет — FString Name = MutablePhysicsBody->GetTaperedCapsuleName(BodyIndex, I);
1153   Объявляет — FVector3f Position;
1154   Объявляет — FQuat4f Orientation;
1155   Объявляет — float Radius0;
1156   Объявляет — float Radius1;
1157   Объявляет — float Length;
1159   Вызывает MutablePhysicsBody->GetTaperedCapsule(BodyIndex, I, Position, Orientation, Radius0, Radius1, Length)
1161   Объявляет — FKTaperedCapsuleElem& NewElem = AggTaperedCapsules.AddDefaulted_GetRef();
1163   Записывает в NewElem.Center значение FVector(Position)
1164   Записывает в NewElem.Rotation значение FRotator(Orientation.Rotator())
1165   Записывает в NewElem.Radius0 значение Radius0
1166   Записывает в NewElem.Radius1 значение Radius1
1167   Записывает в NewElem.Length значение Length
1169   Вызывает NewElem.SetContributeToMass(GetContributeToMassFromFlags(Flags))
1170   Вызывает NewElem.SetCollisionEnabled(GetCollisionEnabledFormFlags(Flags))
1171   Вызывает NewElem.SetName(FName(*Name))
1174 Возвращает BodyAggGeom
```

<a id="sym-517770"></a>

## __anon146e3c231011::MakeAggGeomFromMutablePhysics::__anon146e3c231102

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 1040 · function

```
ECollisionEnabled::Type __anon146e3c231011::MakeAggGeomFromMutablePhysics::__anon146e3c231102(uint32 Flags)
```

Лямбда AST · строки 1040–1042

```
1039 Захват лямбды — []
1041 Возвращает ECollisionEnabled::Type(Flags & 0xFF)
```

<a id="sym-517771"></a>

## __anon146e3c231011::MakeAggGeomFromMutablePhysics::__anon146e3c231202

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 1045 · function

```
bool __anon146e3c231011::MakeAggGeomFromMutablePhysics::__anon146e3c231202(uint32 Flags)
```

Лямбда AST · строки 1045–1047

```
1044 Захват лямбды — []
1046 Возвращает static_cast<bool>((Flags >> 8) & 1)
```

<a id="sym-517772"></a>

## __anon146e3c231011::MakePhysicsAssetFromTemplateAndMutableBody

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 1177 · function

```
TObjectPtr<UPhysicsAsset> __anon146e3c231011::MakePhysicsAssetFromTemplateAndMutableBody(const TSharedRef<FUpdateContextPrivate> & Context,TObjectPtr<UPhysicsAsset> TemplateAsset,const UE::Mutable::Private::FPhysicsBody * MutablePhysics,int32 ComponentIndex)
```

AST · строки 1177–1306

```
1183 Вызывает check(TemplateAsset)
1184 Объявляет — TObjectPtr<UPhysicsAsset> Result = NewObject<UPhysicsAsset>();
1186 Если (!Result)
1188   Возвращает nullptr
1191 Записывает в Result->SolverSettings значение TemplateAsset->SolverSettings
1192 Записывает в Result->SolverType значение TemplateAsset->SolverType
1194 Записывает в Result->bNotForDedicatedServer значение TemplateAsset->bNotForDedicatedServer
1196 Объявляет — const TArray<FName>& BonesInUse = MutablePhysics->BodiesBoneNames;
1198 Объявляет — const int32 PhysicsAssetBodySetupNum = TemplateAsset->SkeletalBodySetups.Num();
1199 Объявляет — bool bTemplateBodyNotUsedFound = false;
1201 Объявляет — TArray<uint8> UsageMap;
1202 Вызывает UsageMap.Init(1, PhysicsAssetBodySetupNum)
1204 Цикл — for (int32 BodySetupIndex = 0; BodySetupIndex < PhysicsAssetBodySetupNum; ++BodySetupIndex)
1206   Объявляет — const TObjectPtr<USkeletalBodySetup>& BodySetup = TemplateAsset->SkeletalBodySetups[BodySetupIndex];
1208   Объявляет — int32 MutableBodyIndex = BonesInUse.Find(BodySetup->BoneName);
1209   Если (MutableBodyIndex == INDEX_NONE)
1211     Записывает в bTemplateBodyNotUsedFound значение true
1212     Записывает в UsageMap[BodySetupIndex] значение 0
1213     Переходит к следующей итерации — continue;
1216   Объявляет — TObjectPtr<USkeletalBodySetup> NewBodySetup = NewObject<USkeletalBodySetup>(Result);
1217   Записывает в NewBodySetup->BodySetupGuid значение FGuid::NewGuid()
1220   Записывает в NewBodySetup->BoneName значение BodySetup->BoneName
1221   Записывает в NewBodySetup->PhysicsType значение BodySetup->PhysicsType
1222   Записывает в NewBodySetup->bConsiderForBounds значение BodySetup->bConsiderForBounds
1223   Записывает в NewBodySetup->bMeshCollideAll значение BodySetup->bMeshCollideAll
1224   Записывает в NewBodySetup->bDoubleSidedGeometry значение BodySetup->bDoubleSidedGeometry
1225   Записывает в NewBodySetup->bGenerateNonMirroredCollision значение BodySetup->bGenerateNonMirroredCollision
1226   Записывает в NewBodySetup->bSharedCookedData значение BodySetup->bSharedCookedData
1227   Записывает в NewBodySetup->bGenerateMirroredCollision значение BodySetup->bGenerateMirroredCollision
1228   Записывает в NewBodySetup->PhysMaterial значение BodySetup->PhysMaterial
1229   Записывает в NewBodySetup->CollisionReponse значение BodySetup->CollisionReponse
1230   Записывает в NewBodySetup->CollisionTraceFlag значение BodySetup->CollisionTraceFlag
1231   Записывает в NewBodySetup->DefaultInstance значение BodySetup->DefaultInstance
1232   Записывает в NewBodySetup->WalkableSlopeOverride значение BodySetup->WalkableSlopeOverride
1233   Записывает в NewBodySetup->BuildScale3D значение BodySetup->BuildScale3D
1234   Записывает в NewBodySetup->bSkipScaleFromAnimation значение BodySetup->bSkipScaleFromAnimation
1240   Записывает в NewBodySetup->AggGeom значение MakeAggGeomFromMutablePhysics(MutableBodyIndex, MutablePhysics)
1242   Вызывает Result->SkeletalBodySetups.Add(NewBodySetup)
1245 Если (!bTemplateBodyNotUsedFound)
1247   Записывает в Result->CollisionDisableTable значение TemplateAsset->CollisionDisableTable
1249   Объявляет — const int32 NumConstraints = TemplateAsset->ConstraintSetup.Num();
1250   Вызывает Result->ConstraintSetup.SetNum(NumConstraints)
1252   Цикл — for (int32 ConstraintIndex = 0; ConstraintIndex < NumConstraints; ++ConstraintIndex)
1254     Объявляет — const TObjectPtr<UPhysicsConstraintTemplate>& TemplateConstraint = TemplateAsset->ConstraintSetup[ConstraintIndex];
1256     Если (!TemplateConstraint)
1258       Переходит к следующей итерации — continue;
1261     Записывает в Result->ConstraintSetup[ConstraintIndex] значение ClonePhysicsConstraintTemplate(TemplateConstraint, Result)
1264 Иначе
1267   Вызывает Result->CollisionDisableTable.Reserve(TemplateAsset->CollisionDisableTable.Num())
1268   Перебор — for (const TPair<FRigidBodyIndexPair, bool>& CollisionDisableEntry : TemplateAsset->CollisionDisableTable)
1270     Объявляет — const bool bIndex0Used = UsageMap[CollisionDisableEntry.Key.Indices[0]] > 0;
1271     Объявляет — const bool bIndex1Used = UsageMap[CollisionDisableEntry.Key.Indices[1]] > 0;
1273     Если (bIndex0Used && bIndex1Used)
1275       Вызывает Result->CollisionDisableTable.Add(CollisionDisableEntry)
1280   Вызывает Result->ConstraintSetup.Reserve(TemplateAsset->ConstraintSetup.Num())
1281   Перебор — for (const TObjectPtr<UPhysicsConstraintTemplate>& Constraint : TemplateAsset->ConstraintSetup)
1283     Если (!Constraint)
1285       Переходит к следующей итерации — continue;
1288     Объявляет — const FName BoneA = Constraint->DefaultInstance.ConstraintBone1;
1289     Объявляет — const FName BoneB = Constraint->DefaultInstance.ConstraintBone2;
1291     Если (BonesInUse.Find(BoneA) && BonesInUse.Find(BoneB))
1293       Записывает в Result->ConstraintSetup.AddDefaulted_GetRef() значение ClonePhysicsConstraintTemplate(Constraint, Result)
1298 Вызывает Result->UpdateBodySetupIndexMap()
1299 Вызывает Result->UpdateBoundsBodiesArray()
1301 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1302   Записывает в Result->ConstraintProfiles значение TemplateAsset->ConstraintProfiles
1305 Возвращает Result
```

<a id="sym-517773"></a>

## GetOrBuildMainPhysicsAsset

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 1310 · function

```
UPhysicsAsset * GetOrBuildMainPhysicsAsset(const TSharedRef<FUpdateContextPrivate> & Context,TObjectPtr<UPhysicsAsset> TemplateAsset,const UE::Mutable::Private::FPhysicsBody * MutablePhysics,bool bDisableCollisionsBetweenDifferentAssets,int32 ComponentIndex)
```

AST · строки 1310–1600

```
1317 Вызывает MUTABLE_CPUPROFILER_SCOPE(MergePhysicsAssets)
1319 Вызывает check(MutablePhysics)
1321 Объявляет — UCustomizableObjectInstance* Instance = Context->Instance.Get();
1322 Если (!Instance)
1324   Возвращает nullptr
1327 Объявляет — UCustomizableInstancePrivate* InstancePrivate = Instance->GetPrivate();
1329 Объявляет — UPhysicsAsset* Result = nullptr;
1331 Объявляет — const TSharedPtr<FInstanceUpdateData::FComponent>& Component = Context->InstanceUpdateData.Components[ComponentIndex];
1332 Если (!Component)
1334   Возвращает nullptr
1337 Объявляет — const FName ComponentName = Context->ComponentNames[Component->Id];
1339 Объявляет — TArray<TObjectPtr<UPhysicsAsset>> ValidAssets;
1341 Цикл — for (int32 LODIndex = Context->FirstLODAvailable[ComponentName]; LODIndex < Component->LODCount; ++LODIndex)
1343   Объявляет — const TSharedRef<FInstanceUpdateData::FLOD>& LOD = Context->InstanceUpdateData.LODs[Component->FirstLOD + LODIndex];
1344   Вызывает check(LOD->Mesh)
1346   Перебор — for (const UE::Mutable::Private::TPassthroughObjectPtr<UPhysicsAsset>& PassthroughPhysicsAsset : LOD->Mesh->PhysicsAssets)
1348     Если (UPhysicsAsset* PhysicsAsset = PassthroughPhysicsAsset.Get())
1350       Вызывает ValidAssets.AddUnique(PhysicsAsset)
1355 Если (!ValidAssets.Num())
1357   Возвращает Result
1361 Если (ValidAssets.Num() == 1 && !MutablePhysics->bBodiesModified)
1363   Возвращает ValidAssets[0]
1366 Записывает в TemplateAsset значение TemplateAsset ? TemplateAsset : ValidAssets[0]
1367 Вызывает check(TemplateAsset)
1369 Записывает в Result значение NewObject<UPhysicsAsset>()
1371 Если (!Result)
1373   Возвращает nullptr
1376 Записывает в Result->SolverSettings значение TemplateAsset->SolverSettings
1377 Записывает в Result->SolverType значение TemplateAsset->SolverType
1379 Записывает в Result->bNotForDedicatedServer значение TemplateAsset->bNotForDedicatedServer
1381 Объявляет — const TArray<FName>& BonesInUse = MutablePhysics->BodiesBoneNames;
1384 Объявляет — TArray<TArray<int32, TInlineAllocator<8>>> CollisionSets;
1387 Операция — using CollisionSetEntryType = TTuple<int32, int32, int32>;
1389 Объявляет — TMap<FName, CollisionSetEntryType> BodySetupSetMap;
1393 Операция — using MultiSetArrayType = TArray<int32, TInlineAllocator<4>>;
1394 Объявляет — TMap<int32, MultiSetArrayType> MultiCollisionSets;
1395 Объявляет — TArray<TArray<int32>> SetsIndexMap;
1397 Вызывает CollisionSets.SetNum(ValidAssets.Num())
1398 Вызывает SetsIndexMap.SetNum(CollisionSets.Num())
1400 Объявляет — TMap<FRigidBodyIndexPair, bool> CollisionDisableTable;
1403 Объявляет — int32 CurrentBodyIndex = 0;
1404 Цикл — for (int32 CollisionSetIndex = 0; CollisionSetIndex < ValidAssets.Num(); ++CollisionSetIndex)
1406   Объявляет — const int32 PhysicsAssetBodySetupNum = ValidAssets[CollisionSetIndex]->SkeletalBodySetups.Num();
1407   Вызывает SetsIndexMap[CollisionSetIndex].Init(-1, PhysicsAssetBodySetupNum)
1409   Цикл — for (int32 BodySetupIndex = 0; BodySetupIndex < PhysicsAssetBodySetupNum; ++BodySetupIndex)
1411     Объявляет — const TObjectPtr<USkeletalBodySetup>& BodySetup = ValidAssets[CollisionSetIndex]->SkeletalBodySetups[BodySetupIndex];
1413     Объявляет — int32 MutableBodyIndex = BonesInUse.Find(BodySetup->BoneName);
1414     Если (MutableBodyIndex == INDEX_NONE)
1416       Переходит к следующей итерации — continue;
1419     Объявляет — CollisionSetEntryType* Found = BodySetupSetMap.Find(BodySetup->BoneName);
1421     Если (!Found)
1423       Объявляет — TObjectPtr<USkeletalBodySetup> NewBodySetup = NewObject<USkeletalBodySetup>(Result);
1424       Записывает в NewBodySetup->BodySetupGuid значение FGuid::NewGuid()
1427       Записывает в NewBodySetup->BoneName значение BodySetup->BoneName
1428       Записывает в NewBodySetup->PhysicsType значение BodySetup->PhysicsType
1429       Записывает в NewBodySetup->bConsiderForBounds значение BodySetup->bConsiderForBounds
1430       Записывает в NewBodySetup->bMeshCollideAll значение BodySetup->bMeshCollideAll
1431       Записывает в NewBodySetup->bDoubleSidedGeometry значение BodySetup->bDoubleSidedGeometry
1432       Записывает в NewBodySetup->bGenerateNonMirroredCollision значение BodySetup->bGenerateNonMirroredCollision
1433       Записывает в NewBodySetup->bSharedCookedData значение BodySetup->bSharedCookedData
1434       Записывает в NewBodySetup->bGenerateMirroredCollision значение BodySetup->bGenerateMirroredCollision
1435       Записывает в NewBodySetup->PhysMaterial значение BodySetup->PhysMaterial
1436       Записывает в NewBodySetup->CollisionReponse значение BodySetup->CollisionReponse
1437       Записывает в NewBodySetup->CollisionTraceFlag значение BodySetup->CollisionTraceFlag
1438       Записывает в NewBodySetup->DefaultInstance значение BodySetup->DefaultInstance
1439       Записывает в NewBodySetup->WalkableSlopeOverride значение BodySetup->WalkableSlopeOverride
1440       Записывает в NewBodySetup->BuildScale3D значение BodySetup->BuildScale3D
1441       Записывает в NewBodySetup->bSkipScaleFromAnimation значение BodySetup->bSkipScaleFromAnimation
1447       Записывает в NewBodySetup->AggGeom значение MakeAggGeomFromMutablePhysics(MutableBodyIndex, MutablePhysics)
1450       Вызывает Result->SkeletalBodySetups.Add(NewBodySetup)
1452       Объявляет — int32 IndexInSet = CollisionSets[CollisionSetIndex].Add(CurrentBodyIndex);
1453       Вызывает BodySetupSetMap.Add(BodySetup->BoneName, {CollisionSetIndex, IndexInSet, CurrentBodyIndex})
1454       Записывает в SetsIndexMap[CollisionSetIndex][IndexInSet] значение CurrentBodyIndex
1456       Операция — ++CurrentBodyIndex
1458     Иначе
1460       Объявляет — int32 FoundCollisionSetIndex = Found->Get<0>();
1461       Объявляет — int32 FoundCollisionSetElemIndex = Found->Get<1>();
1462       Объявляет — int32 FoundBodyIndex = Found->Get<2>();
1467       Обновляет Result->SkeletalBodySetups[FoundBodyIndex]->bConsiderForBounds операцией |= с BodySetup->bConsiderForBounds
1470       Записывает в CollisionSets[FoundCollisionSetIndex][FoundCollisionSetElemIndex] значение INDEX_NONE
1472       Объявляет — int32 IndexInSet = CollisionSets[CollisionSetIndex].Add(INDEX_NONE);
1473       Записывает в SetsIndexMap[CollisionSetIndex][IndexInSet] значение FoundBodyIndex
1475       Объявляет — MultiSetArrayType& Sets = MultiCollisionSets.FindOrAdd(FoundBodyIndex);
1479       Если (!Sets.Num())
1481         Вызывает Sets.Add(FoundCollisionSetIndex)
1484       Вызывает Sets.Add(CollisionSetIndex)
1489   Вызывает CollisionDisableTable.Reserve(CollisionDisableTable.Num() + ValidAssets[CollisionSetIndex]->CollisionDisableTable.Num())
1490   Перебор — for (const TPair<FRigidBodyIndexPair, bool>& DisabledCollision : ValidAssets[CollisionSetIndex]->CollisionDisableTable)
1492     Объявляет — int32 MappedIdx0 = SetsIndexMap[CollisionSetIndex][DisabledCollision.Key.Indices[0]];
1493     Объявляет — int32 MappedIdx1 = SetsIndexMap[CollisionSetIndex][DisabledCollision.Key.Indices[1]];
1500     Если ( MappedIdx0 != INDEX_NONE && MappedIdx1 != INDEX_NONE )
1502       Вызывает CollisionDisableTable.Add({MappedIdx0, MappedIdx1}, DisabledCollision.Value)
1507   Вызывает Result->ConstraintSetup.Reserve(Result->ConstraintSetup.Num() + ValidAssets[CollisionSetIndex]->ConstraintSetup.Num())
1508   Перебор — for (const TObjectPtr<UPhysicsConstraintTemplate>& Constraint : ValidAssets[CollisionSetIndex]->ConstraintSetup)
1510     Если (!Constraint)
1512       Переходит к следующей итерации — continue;
1515     Объявляет — FName BoneA = Constraint->DefaultInstance.ConstraintBone1;
1516     Объявляет — FName BoneB = Constraint->DefaultInstance.ConstraintBone2;
1518     Если (BonesInUse.Find(BoneA) && BonesInUse.Find(BoneB))
1520       Записывает в Result->ConstraintSetup.AddDefaulted_GetRef() значение ClonePhysicsConstraintTemplate(Constraint, Result)
1524   Ветка препроцессора — #if WITH_EDITORONLY_DATA
1525     Вызывает Result->ConstraintProfiles.Append(ValidAssets[CollisionSetIndex]->ConstraintProfiles)
1529 Если (bDisableCollisionsBetweenDifferentAssets)
1532   Объявляет — int32 CollisionDisableTableSize = 0;
1533   Цикл — for (int32 S0 = 1; S0 < CollisionSets.Num(); ++S0)
1535     Цикл — for (int32 S1 = 0; S1 < S0; ++S1)
1537       Обновляет CollisionDisableTableSize операцией += с CollisionSets[S1].Num() * CollisionSets[S0].Num()
1545   Вызывает CollisionDisableTable.Reserve(CollisionDisableTableSize)
1549   Цикл — for (int32 S0 = 1; S0 < CollisionSets.Num(); ++S0)
1551     Цикл — for (int32 S1 = 0; S1 < S0; ++S1)
1553       Перебор — for (int32 Set0Elem : CollisionSets[S0])
1556         Если (Set0Elem == INDEX_NONE)
1558           Переходит к следующей итерации — continue;
1561         Перебор — for (int32 Set1Elem : CollisionSets[S1])
1564           Если (Set1Elem == INDEX_NONE)
1566             Переходит к следующей итерации — continue;
1568           Вызывает CollisionDisableTable.Add(FRigidBodyIndexPair{Set0Elem, Set1Elem}, false)
1575   Перебор — for ( const TPair<int32, MultiSetArrayType>& Sets : MultiCollisionSets )
1577     Цикл — for (int32 S = 0; S < CollisionSets.Num(); ++S)
1579       Если (!Sets.Value.Contains(S))
1581         Перебор — for (int32 SetElem : CollisionSets[S])
1583           Если (SetElem != INDEX_NONE)
1585             Вызывает CollisionDisableTable.Add(FRigidBodyIndexPair{Sets.Key, SetElem}, false)
1592   Вызывает CollisionDisableTable.Shrink()
1595 Записывает в Result->CollisionDisableTable значение MoveTemp(CollisionDisableTable)
1596 Вызывает Result->UpdateBodySetupIndexMap()
1597 Вызывает Result->UpdateBoundsBodiesArray()
1599 Возвращает Result
```

<a id="sym-517774"></a>

## SetMeshUVChannelDensity

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 1610 · function

```
void SetMeshUVChannelDensity(FMeshUVChannelInfo & UVChannelInfo,float Density=0.f)
```

AST · строки 1610–1622

```
1612 Записывает в Density значение Density > 0.f ? Density : 150.f
1613 Записывает в Density значение FMath::Max(MutableMeshesMinUVChannelDensity, Density)
1615 Записывает в UVChannelInfo.bInitialized значение true
1616 Записывает в UVChannelInfo.bOverrideDensities значение false
1618 Цикл — for (int32 i = 0; i < TEXSTREAM_MAX_NUM_UVCHANNELS; ++i)
1620   Записывает в UVChannelInfo.LocalUVDensities[i] значение Density
```

<a id="sym-517775"></a>

## UCustomizableInstancePrivate::UpdateSkeletalMesh_PostBeginUpdate0

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 1625 · function

```
bool UCustomizableInstancePrivate::UpdateSkeletalMesh_PostBeginUpdate0(UCustomizableObjectInstance * Instance,const TSharedRef<FUpdateContextPrivate> & Context)
```

AST с фрагментами · строки 1625–1887

```
1627 Вызывает MUTABLE_CPUPROFILER_SCOPE(UCustomizableInstancePrivate::UpdateSkeletalMesh_PostBeginUpdate0)
1629 Объявляет — UCustomizableObject* CustomizableObject = Context->Object.Get();
1631 Если (!CustomizableObject)
1633   Вызывает UE_LOGF(LogMutable, Warning, "Failed to generate SkeletalMesh for CO Instance %ls. It does not have a CO.", *Instance->GetName())
1634   Записывает в Context->UpdateResult значение EUpdateResult::Error
1635   Возвращает false
1638 Объявляет — TMap<FName, TObjectPtr<USkeletalMesh>> OldSkeletalMeshes = SkeletalMeshes;
1639 Объявляет — const UModelResources& ModelResources = CustomizableObject->GetPrivate()->GetModelResourcesChecked();
1641 Вызывает SkeletalMeshes.Reset()
1643 Ветка препроцессора — #if WITH_EDITOR
1648   Операция — ON_SCOPE_EXIT { if (ICustomizableObjectEditorModule* EditorModule = ICustomizableObjectEditorModule::Get()) { TArray<TObjectPtr<USkeletalMesh>, TInlineAllocator<32>> CurrentSkeletalMeshes; Algo::Transform(SkeletalMeshes, CurrentSkeletalMeshes, &TPair<FName, TObjectPtr<USkeletalMesh>>::Value); for (const TPair<FName, TObjectPtr<USkeletalMesh>>& OldSkeletalMeshEntry : OldSkeletalMeshes) { const int32 FoundIndex = CurrentSkeletalMeshes.Find(OldSkeletalMeshEntry.Value); // Evict thumbnail scenes for not reused SkeletalMeshes. if (FoundIndex == INDEX_NONE) { EditorModule->EvictSkeletalMeshThumbnailScene(OldSkeletalMeshEntry.Value); } } } }
1669 Объявляет — const int32 NumComponents = Context->InstanceUpdateData.Components.Num();
1671 Вызывает Context->MeshChangedPerInstanceComponent.Init(false, NumComponents)
1673 Цикл — for (int32 ComponentIndex = 0; ComponentIndex < NumComponents; ++ComponentIndex)
1675   Объявляет — const TSharedPtr<FInstanceUpdateData::FComponent>& Component = Context->InstanceUpdateData.Components[ComponentIndex];
1677   Объявляет — FCustomizableInstanceComponentData& ComponentData = GetComponentData(Component->Id);
1678   Объявляет — const FName ComponentName = ComponentData.ComponentName;
1680   Записывает в Context->MeshChangedPerInstanceComponent[ComponentIndex] значение Component->SkeletalMeshId != ComponentData.LastSkeletalMeshId
1681   Записывает в ComponentData.LastSkeletalMeshId значение Component->SkeletalMeshId
1683   Если (Component->SkeletalMesh->PassthroughObject)
1685     Если (USkeletalMesh* SkeletalMesh = Component->SkeletalMesh->PassthroughObject.Get())
1687       Вызывает SkeletalMeshes.Add(ComponentName, SkeletalMesh)
1690     Переходит к следующей итерации — continue;
1694   Если (!Context->MeshChangedPerInstanceComponent[ComponentIndex])
1696     Если (TObjectPtr<USkeletalMesh>* Result = OldSkeletalMeshes.Find(ComponentName))
1698       Вызывает SkeletalMeshes.Add(ComponentName, *Result)
1699       Переходит к следующей итерации — continue;
1703   Если (Context->bUseSkeletalMeshCache)
1705     Объявляет — TStrongObjectPtr<UCustomizableObjectSkeletalMesh> SkeletalMesh = CustomizableObject->GetPrivate()->SkeletalMeshCache.Get(Component->SkeletalMeshId);
1706     Если (SkeletalMesh)
1708       Вызывает SkeletalMeshes.Add(ComponentName, SkeletalMesh.Get())
1709       Переходит к следующей итерации — continue;
1714   Объявляет — UE::Mutable::Private::TManagedPtr<const UE::Mutable::Private::FMesh> ComponentMesh;
1715   Цикл — for (int32 LODIndex = 0; LODIndex < Component->LODCount && !ComponentMesh; ++LODIndex)
1717     Записывает в ComponentMesh значение Context->InstanceUpdateData.LODs[Component->FirstLOD + LODIndex]->Mesh
1720   Если (!ComponentMesh)
1722     Переходит к следующей итерации — continue;
1725   Если (ComponentMesh->GetSurfaceCount() == 0 && !ComponentMesh->IsReference())
1727     Переходит к следующей итерации — continue;
1730   Если (!ModelResources.ReferenceSkeletalMeshesData.IsValidIndex(Component->Id))
1732     Записывает в Context->UpdateResult значение EUpdateResult::Error
1733     Возвращает false
1737   Вызывает MUTABLE_CPUPROFILER_SCOPE(ConstructMesh)
1739   Объявляет — USkeletalMesh* SkeletalMesh = nullptr;
1741   Объявляет — FString SkeletalMeshName;
1743   Если (!Context->bBake)
1745     Записывает в SkeletalMeshName значение *Component->SkeletalMesh->Name.ToString()
1747   Ветка препроцессора — #if WITH_EDITOR
1748     Операция — else { const uint32 SkeletalMeshHash = UE::Mutable::Private::GetTypeHashPersistent(Component->SkeletalMeshId); SkeletalMeshName = FString::Printf(TEXT("%s_h%lu"), *Component->SkeletalMesh->Name.ToString(), SkeletalMeshHash); }
1756   Объявляет — const FName UniqueSkeletalMeshName = MakeUniqueObjectName(GetTransientPackage(), USkeletalMesh::StaticClass(), *SkeletalMeshName);
1758   Если (!Context->bBake)
1760     Записывает в SkeletalMesh значение NewObject<UCustomizableObjectSkeletalMesh>(GetTransientPackage(), UniqueSkeletalMeshName, RF_Transient)
1762   Ветка препроцессора — #if WITH_EDITOR
1763     Операция — else { SkeletalMesh = NewObject<USkeletalMesh>(GetTransientPackage(), UniqueSkeletalMeshName, RF_Transient); }
1769   Вызывает check(SkeletalMesh)
1770   Вызывает SkeletalMeshes.Add(ComponentName, SkeletalMesh)
1773   Объявляет — const FMutableRefSkeletalMeshData& RefSkeletalMeshData = ModelResources.ReferenceSkeletalMeshesData[Component->Id];
1776   Вызывает InitSkeletalMeshData(Context, SkeletalMesh, RefSkeletalMeshData, *CustomizableObject, Component)
1779   Объявляет — const bool bBuildSkeletonDataSuccess = BuildSkeletonData(Context, *SkeletalMesh, ComponentIndex);
1780   Если (!bBuildSkeletonDataSuccess)
1782     Записывает в Context->UpdateResult значение EUpdateResult::Error
1783     Возвращает false
1787   Если (UE::Mutable::Private::TManagedPtr<const UE::Mutable::Private::FPhysicsBody> MutablePhysics = ComponentMesh->GetPhysicsBody())
1789     Объявляет — constexpr bool bDisallowCollisionBetweenAssets = true;
1790     Объявляет — UPhysicsAsset* PhysicsAssetResult = GetOrBuildMainPhysicsAsset( Context, RefSkeletalMeshData.PhysicsAsset, MutablePhysics.Get(), bDisallowCollisionBetweenAssets, ComponentIndex);
1793     Вызывает SkeletalMesh->SetPhysicsAsset(PhysicsAssetResult)
1795     Ветка препроцессора — #if WITH_EDITORONLY_DATA
1796       Если (PhysicsAssetResult && PhysicsAssetResult->GetPackage() == GetTransientPackage())
1798         Объявляет — constexpr bool bMarkAsDirty = false;
1799         Вызывает PhysicsAssetResult->SetPreviewMesh(SkeletalMesh, bMarkAsDirty)
1804   Объявляет — const int32 NumAdditionalPhysicsBodies = ComponentMesh->AdditionalPhysicsBodies.Num();
1805   Вызывает check(ComponentMesh->AdditionalPhysicsAssets.Num() == NumAdditionalPhysicsBodies)
1806   Цикл — for (int32 I = 0; I < NumAdditionalPhysicsBodies; ++I)
1808     Объявляет — const UE::Mutable::Private::TManagedPtr<const UE::Mutable::Private::FPhysicsBody>& AdditionalPhysicsBody = ComponentMesh->AdditionalPhysicsBodies[I];
1809     Объявляет — TObjectPtr<UPhysicsAsset> PhysicsAssetTemplate = ComponentMesh->AdditionalPhysicsAssets[I].Get();
1810     Вызывает check(AdditionalPhysicsBody && PhysicsAssetTemplate)
1812     Если (!AdditionalPhysicsBody || !PhysicsAssetTemplate)
1814       Переходит к следующей итерации — continue;
1817     Если (!AdditionalPhysicsBody->bBodiesModified)
1819       Переходит к следующей итерации — continue;
1822     Объявляет — const int32 PhysicsBodyExternalId = ComponentMesh->AdditionalPhysicsBodies[I]->CustomId;
1824     Объявляет — const FAnimBpOverridePhysicsAssetsInfo& Info = ModelResources.AnimBpOverridePhysiscAssetsInfo[PhysicsBodyExternalId];
1827     Объявляет — UClass* AnimInstanceClassLoaded = UE::Mutable::Private::LoadClass(Info.AnimInstanceClass);
1828     Объявляет — TSubclassOf<UAnimInstance> AnimInstanceClass = TSubclassOf<UAnimInstance>(AnimInstanceClassLoaded);
1829     Если (!ensureAlways(AnimInstanceClass))
1831       Переходит к следующей итерации — continue;
1834     Объявляет — FAnimBpGeneratedPhysicsAssets& PhysicsAssetsUsedByAnimBp = AnimBpPhysicsAssets.FindOrAdd(AnimInstanceClass);
1836     Объявляет — FAnimInstanceOverridePhysicsAsset& Entry = PhysicsAssetsUsedByAnimBp.AnimInstancePropertyIndexAndPhysicsAssets.Emplace_GetRef();
1839     Записывает в Entry.PropertyIndex значение Info.PropertyIndex
1840     Записывает в Entry.PhysicsAsset значение MakePhysicsAssetFromTemplateAndMutableBody( Context, PhysicsAssetTemplate, AdditionalPhysicsBody.Get(), ComponentIndex)
1845   Вызывает BuildMeshSockets(SkeletalMesh, ModelResources, RefSkeletalMeshData, ComponentMesh)
1847   Перебор — for (const UCustomizableObjectExtension* Extension : ICustomizableObjectModule::Get().GetRegisteredExtensions())
1849     Вызывает Extension->OnSkeletalMeshCreated(ComponentName, SkeletalMesh)
1852   Вызывает BuildOrCopyElementData(Context, SkeletalMesh, ComponentIndex)
1853   Объявляет — bool const bCopyRenderDataSuccess = BuildOrCopyRenderData(Context, SkeletalMesh, Instance, ComponentIndex);
1854   Если (!bCopyRenderDataSuccess)
1856     Записывает в Context->UpdateResult значение EUpdateResult::Error
1857     Возвращает false
1860   Вызывает BuildOrCopyMorphTargetsData(Context, SkeletalMesh, ComponentIndex)
1861   Вызывает BuildOrCopyClothingData(Context, SkeletalMesh, ModelResources, ComponentIndex)
1863   Объявляет — FSkeletalMeshRenderData* RenderData = SkeletalMesh->GetResourceForRendering();
1864   Вызывает ensure(RenderData && RenderData->LODRenderData.Num() > 0)
1865   Вызывает ensure(SkeletalMesh->GetLODNum() > 0)
1867   Если (RenderData)
1869     Перебор — for (FSkeletalMeshLODRenderData& LODResource : RenderData->LODRenderData)
1871       Вызывает UnrealConversionUtils::UpdateSkeletalMeshLODRenderDataBuffersSize(LODResource)
1875   Если (Context->bUseSkeletalMeshCache)
1877     Вызывает CustomizableObject->GetPrivate()->SkeletalMeshCache.Add(Component->SkeletalMeshId, CastChecked<UCustomizableObjectSkeletalMesh>(SkeletalMesh))
1880   Если (UCustomizableObjectSkeletalMesh* StreamableMesh = Cast<UCustomizableObjectSkeletalMesh>(SkeletalMesh))
1882     Вызывает StreamableMesh->InitMutableStreamingData(Context, ComponentIndex, Component->FirstLOD, Component->LODCount)
1886 Возвращает true
```

<a id="sym-517776"></a>

## UCustomizableObjectInstance::Clone

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 1890 · function

```
UCustomizableObjectInstance * UCustomizableObjectInstance::Clone()
```

AST · строки 1890–1900

```
1892 Вызывает MUTABLE_CPUPROFILER_SCOPE(UCustomizableObjectInstance::Clone)
1895 Объявляет — UCustomizableObjectInstance* NewInstance = NewObject<UCustomizableObjectInstance>();
1896 Вызывает check(NewInstance->PrivateData)
1897 Вызывает NewInstance->CopyParametersFromInstance(this)
1899 Возвращает NewInstance
```

<a id="sym-517777"></a>

## UCustomizableObjectInstance::CloneStatic

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 1903 · function

```
UCustomizableObjectInstance * UCustomizableObjectInstance::CloneStatic(UObject * Outer)
```

AST · строки 1903–1910

```
1905 Объявляет — UCustomizableObjectInstance* NewInstance = NewObject<UCustomizableObjectInstance>(Outer, GetClass());
1906 Вызывает NewInstance->CopyParametersFromInstance(this)
1907 Записывает в NewInstance->GetPrivate()->bShowOnlyRuntimeParameters значение false
1909 Возвращает NewInstance
```

<a id="sym-517778"></a>

## UCustomizableObjectInstance::CopyParametersFromInstance

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 1913 · function

```
void UCustomizableObjectInstance::CopyParametersFromInstance(UCustomizableObjectInstance * Instance)
```

AST · строки 1913–1916

```
1915 Вызывает GetPrivate()->CopyParametersFromInstance(Instance)
```

<a id="sym-517779"></a>

## UCustomizableObjectInstance::AddValueToIntRange

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 1919 · function

```
int32 UCustomizableObjectInstance::AddValueToIntRange(const FString & ParamName)
```

Возвращает результат Descriptor.AddValueToIntRange с аргументами ParamName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1919–1922

```
1921 Возвращает Descriptor.AddValueToIntRange(ParamName)
```

<a id="sym-517780"></a>

## UCustomizableObjectInstance::AddValueToFloatRange

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 1925 · function

```
int32 UCustomizableObjectInstance::AddValueToFloatRange(const FString & ParamName)
```

Возвращает результат Descriptor.AddValueToFloatRange с аргументами ParamName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1925–1928

```
1927 Возвращает Descriptor.AddValueToFloatRange(ParamName)
```

<a id="sym-517781"></a>

## UCustomizableObjectInstance::AddValueToProjectorRange

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 1931 · function

```
int32 UCustomizableObjectInstance::AddValueToProjectorRange(const FString & ParamName)
```

Возвращает результат Descriptor.AddValueToProjectorRange с аргументами ParamName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1931–1934

```
1933 Возвращает Descriptor.AddValueToProjectorRange(ParamName)
```

<a id="sym-517782"></a>

## UCustomizableObjectInstance::RemoveValueFromIntRange

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 1937 · function

```
int32 UCustomizableObjectInstance::RemoveValueFromIntRange(const FString & ParamName,int32 RangeIndex)
```

Возвращает результат Descriptor.RemoveValueFromIntRange с аргументами ParamName, RangeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1937–1941

```
1939 Возвращает Descriptor.RemoveValueFromIntRange(ParamName, RangeIndex)
```

<a id="sym-517783"></a>

## UCustomizableObjectInstance::RemoveValueFromFloatRange

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 1944 · function

```
int32 UCustomizableObjectInstance::RemoveValueFromFloatRange(const FString & ParamName,const int32 RangeIndex)
```

Возвращает результат Descriptor.RemoveValueFromFloatRange с аргументами ParamName, RangeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1944–1947

```
1946 Возвращает Descriptor.RemoveValueFromFloatRange(ParamName, RangeIndex)
```

<a id="sym-517784"></a>

## UCustomizableObjectInstance::RemoveValueFromProjectorRange

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 1950 · function

```
int32 UCustomizableObjectInstance::RemoveValueFromProjectorRange(const FString & ParamName,const int32 RangeIndex)
```

Возвращает результат Descriptor.RemoveValueFromProjectorRange с аргументами ParamName, RangeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1950–1953

```
1952 Возвращает Descriptor.RemoveValueFromProjectorRange(ParamName, RangeIndex)
```

<a id="sym-517785"></a>

## UCustomizableObjectInstance::MultilayerProjectorNumLayers

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 1956 · function

```
int32 UCustomizableObjectInstance::MultilayerProjectorNumLayers(const FName & ProjectorParamName) const
```

Возвращает результат Descriptor.NumProjectorLayers с аргументами ProjectorParamName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1956–1959

```
1958 Возвращает Descriptor.NumProjectorLayers(ProjectorParamName)
```

<a id="sym-517786"></a>

## UCustomizableObjectInstance::MultilayerProjectorCreateLayer

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 1962 · function

```
void UCustomizableObjectInstance::MultilayerProjectorCreateLayer(const FName & ProjectorParamName,int32 Index)
```

Передаёт управление Descriptor.CreateLayer с аргументами ProjectorParamName, Index. Сам вызов записан как отдельная инструкция.

AST · строки 1962–1965

```
1964 Вызывает Descriptor.CreateLayer(ProjectorParamName, Index)
```

<a id="sym-517787"></a>

## UCustomizableObjectInstance::MultilayerProjectorRemoveLayerAt

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 1968 · function

```
void UCustomizableObjectInstance::MultilayerProjectorRemoveLayerAt(const FName & ProjectorParamName,int32 Index)
```

Передаёт управление Descriptor.RemoveLayerAt с аргументами ProjectorParamName, Index. Сам вызов записан как отдельная инструкция.

AST · строки 1968–1971

```
1970 Вызывает Descriptor.RemoveLayerAt(ProjectorParamName, Index)
```

<a id="sym-517788"></a>

## UCustomizableObjectInstance::MultilayerProjectorGetLayer

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 1974 · function

```
FMultilayerProjectorLayer UCustomizableObjectInstance::MultilayerProjectorGetLayer(const FName & ProjectorParamName,int32 Index) const
```

Возвращает результат Descriptor.GetLayer с аргументами ProjectorParamName, Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1974–1977

```
1976 Возвращает Descriptor.GetLayer(ProjectorParamName, Index)
```

<a id="sym-517789"></a>

## UCustomizableObjectInstance::MultilayerProjectorUpdateLayer

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 1980 · function

```
void UCustomizableObjectInstance::MultilayerProjectorUpdateLayer(const FName & ProjectorParamName,int32 Index,const FMultilayerProjectorLayer & Layer)
```

Передаёт управление Descriptor.UpdateLayer с аргументами ProjectorParamName, Index, Layer. Сам вызов записан как отдельная инструкция.

AST · строки 1980–1983

```
1982 Вызывает Descriptor.UpdateLayer(ProjectorParamName, Index, Layer)
```

<a id="sym-517790"></a>

## UCustomizableObjectInstance::SaveDescriptor

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 1986 · function

```
void UCustomizableObjectInstance::SaveDescriptor(FArchive & Ar,bool bUseCompactDescriptor)
```

Передаёт управление Descriptor.SaveDescriptor с аргументами Ar, bUseCompactDescriptor. Сам вызов записан как отдельная инструкция.

AST · строки 1986–1989

```
1988 Вызывает Descriptor.SaveDescriptor(Ar, bUseCompactDescriptor)
```

<a id="sym-517791"></a>

## UCustomizableObjectInstance::LoadDescriptor

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 1992 · function

```
void UCustomizableObjectInstance::LoadDescriptor(FArchive & Ar)
```

Передаёт управление Descriptor.LoadDescriptor с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 1992–1995

```
1994 Вызывает Descriptor.LoadDescriptor(Ar)
```

<a id="sym-517792"></a>

## UCustomizableObjectInstance::GetIntParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 1998 · function

```
const FString & UCustomizableObjectInstance::GetIntParameterSelectedOption(const FString & ParamName,const int32 RangeIndex) const
```

Возвращает результат GetEnumParameterSelectedOption с аргументами ParamName, RangeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1998–2001

```
2000 Возвращает GetEnumParameterSelectedOption(ParamName, RangeIndex)
```

<a id="sym-517793"></a>

## UCustomizableObjectInstance::GetEnumParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2004 · function

```
const FString & UCustomizableObjectInstance::GetEnumParameterSelectedOption(const FString & ParamName,int32 RangeIndex) const
```

Возвращает результат Descriptor.GetIntParameterSelectedOption с аргументами ParamName, RangeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2004–2007

```
2006 Возвращает Descriptor.GetIntParameterSelectedOption(ParamName, RangeIndex)
```

<a id="sym-517794"></a>

## UCustomizableObjectInstance::SetIntParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2010 · function

```
void UCustomizableObjectInstance::SetIntParameterSelectedOption(const FString & ParamName,const FString & SelectedOptionName,const int32 RangeIndex)
```

Передаёт управление SetEnumParameterSelectedOption с аргументами ParamName, SelectedOptionName, RangeIndex. Сам вызов записан как отдельная инструкция.

AST · строки 2010–2013

```
2012 Вызывает SetEnumParameterSelectedOption(ParamName, SelectedOptionName, RangeIndex)
```

<a id="sym-517795"></a>

## UCustomizableObjectInstance::SetEnumParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2016 · function

```
void UCustomizableObjectInstance::SetEnumParameterSelectedOption(const FString & ParamName,const FString & SelectedOptionName,int32 RangeIndex)
```

Передаёт управление Descriptor.SetIntParameterSelectedOption с аргументами ParamName, SelectedOptionName, RangeIndex. Сам вызов записан как отдельная инструкция.

AST · строки 2016–2019

```
2018 Вызывает Descriptor.SetIntParameterSelectedOption(ParamName, SelectedOptionName, RangeIndex)
```

<a id="sym-517796"></a>

## UCustomizableObjectInstance::GetFloatParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2022 · function

```
float UCustomizableObjectInstance::GetFloatParameterSelectedOption(const FString & FloatParamName,const int32 RangeIndex) const
```

Возвращает результат Descriptor.GetFloatParameterSelectedOption с аргументами FloatParamName, RangeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2022–2025

```
2024 Возвращает Descriptor.GetFloatParameterSelectedOption(FloatParamName, RangeIndex)
```

<a id="sym-517797"></a>

## UCustomizableObjectInstance::SetFloatParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2028 · function

```
void UCustomizableObjectInstance::SetFloatParameterSelectedOption(const FString & FloatParamName,const float FloatValue,const int32 RangeIndex)
```

Возвращает результат Descriptor.SetFloatParameterSelectedOption с аргументами FloatParamName, FloatValue, RangeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2028–2031

```
2030 Возвращает Descriptor.SetFloatParameterSelectedOption(FloatParamName, FloatValue, RangeIndex)
```

<a id="sym-517798"></a>

## UCustomizableObjectInstance::GetTextureParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2034 · function

```
UTexture * UCustomizableObjectInstance::GetTextureParameterSelectedOption(const FString & TextureParamName,const int32 RangeIndex) const
```

Возвращает результат Descriptor.GetTextureParameterSelectedOption с аргументами TextureParamName, RangeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2034–2037

```
2036 Возвращает Descriptor.GetTextureParameterSelectedOption(TextureParamName, RangeIndex)
```

<a id="sym-517799"></a>

## UCustomizableObjectInstance::SetTextureParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2040 · function

```
void UCustomizableObjectInstance::SetTextureParameterSelectedOption(const FString & TextureParamName,UTexture * TextureValue,const int32 RangeIndex)
```

Передаёт управление Descriptor.SetTextureParameterSelectedOption с аргументами TextureParamName, TextureValue, RangeIndex. Сам вызов записан как отдельная инструкция.

AST · строки 2040–2043

```
2042 Вызывает Descriptor.SetTextureParameterSelectedOption(TextureParamName, TextureValue, RangeIndex)
```

<a id="sym-517800"></a>

## UCustomizableObjectInstance::GetSkeletalMeshParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2046 · function

```
USkeletalMesh * UCustomizableObjectInstance::GetSkeletalMeshParameterSelectedOption(const FString & SkeletalMeshParamName,int32 RangeIndex)
```

Возвращает результат Descriptor.GetSkeletalMeshParameterSelectedOption с аргументами SkeletalMeshParamName, RangeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2046–2049

```
2048 Возвращает Descriptor.GetSkeletalMeshParameterSelectedOption(SkeletalMeshParamName, RangeIndex)
```

<a id="sym-517801"></a>

## UCustomizableObjectInstance::SetSkeletalMeshParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2052 · function

```
void UCustomizableObjectInstance::SetSkeletalMeshParameterSelectedOption(const FString & SkeletalMeshParamName,USkeletalMesh * SkeletalMeshValue,int32 RangeIndex)
```

Передаёт управление Descriptor.SetSkeletalMeshParameterSelectedOption с аргументами SkeletalMeshParamName, SkeletalMeshValue, RangeIndex. Сам вызов записан как отдельная инструкция.

AST · строки 2052–2055

```
2054 Вызывает Descriptor.SetSkeletalMeshParameterSelectedOption(SkeletalMeshParamName, SkeletalMeshValue, RangeIndex)
```

<a id="sym-517802"></a>

## UCustomizableObjectInstance::GetMaterialParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2058 · function

```
UMaterialInterface * UCustomizableObjectInstance::GetMaterialParameterSelectedOption(const FString & MaterialParamName,int32 RangeIndex)
```

Возвращает результат Descriptor.GetMaterialParameterSelectedOption с аргументами MaterialParamName, RangeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2058–2061

```
2060 Возвращает Descriptor.GetMaterialParameterSelectedOption(MaterialParamName, RangeIndex)
```

<a id="sym-517803"></a>

## UCustomizableObjectInstance::SetMaterialParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2064 · function

```
void UCustomizableObjectInstance::SetMaterialParameterSelectedOption(const FString & MaterialParamName,UMaterialInterface * MaterialValue,int32 RangeIndex)
```

Передаёт управление Descriptor.SetMaterialParameterSelectedOption с аргументами MaterialParamName, MaterialValue, RangeIndex. Сам вызов записан как отдельная инструкция.

AST · строки 2064–2067

```
2066 Вызывает Descriptor.SetMaterialParameterSelectedOption(MaterialParamName, MaterialValue, RangeIndex)
```

<a id="sym-517804"></a>

## UCustomizableObjectInstance::GetExternalTypeParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2070 · function

```
FInstancedStruct UCustomizableObjectInstance::GetExternalTypeParameterSelectedOption(const FString & ExternalTypeParamName,int32 RangeIndex) const
```

Возвращает результат Descriptor.GetExternalTypeParameterSelectedOption с аргументами ExternalTypeParamName, RangeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2070–2073

```
2072 Возвращает Descriptor.GetExternalTypeParameterSelectedOption(ExternalTypeParamName, RangeIndex)
```

<a id="sym-517805"></a>

## UCustomizableObjectInstance::SetExternalTypeParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2076 · function

```
void UCustomizableObjectInstance::SetExternalTypeParameterSelectedOption(const FString & ExternalTypeParamName,const FInstancedStruct & ExternalTypeValue,int32 RangeIndex)
```

Передаёт управление Descriptor.SetExternalTypeParameterSelectedOption с аргументами ExternalTypeParamName, ExternalTypeValue, RangeIndex. Сам вызов записан как отдельная инструкция.

AST · строки 2076–2079

```
2078 Вызывает Descriptor.SetExternalTypeParameterSelectedOption(ExternalTypeParamName, ExternalTypeValue, RangeIndex)
```

<a id="sym-517806"></a>

## UCustomizableObjectInstance::GetColorParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2082 · function

```
FLinearColor UCustomizableObjectInstance::GetColorParameterSelectedOption(const FString & ColorParamName) const
```

Возвращает результат Descriptor.GetVectorParameterSelectedOption с аргументами ColorParamName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2082–2085

```
2084 Возвращает Descriptor.GetVectorParameterSelectedOption(ColorParamName)
```

<a id="sym-517807"></a>

## UCustomizableObjectInstance::SetColorParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2088 · function

```
void UCustomizableObjectInstance::SetColorParameterSelectedOption(const FString & ColorParamName,const FLinearColor & ColorValue)
```

Передаёт управление Descriptor.SetVectorParameterSelectedOption с аргументами ColorParamName, ColorValue. Сам вызов записан как отдельная инструкция.

AST · строки 2088–2091

```
2090 Вызывает Descriptor.SetVectorParameterSelectedOption(ColorParamName, ColorValue)
```

<a id="sym-517808"></a>

## UCustomizableObjectInstance::GetBoolParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2094 · function

```
bool UCustomizableObjectInstance::GetBoolParameterSelectedOption(const FString & BoolParamName) const
```

Возвращает результат Descriptor.GetBoolParameterSelectedOption с аргументами BoolParamName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2094–2097

```
2096 Возвращает Descriptor.GetBoolParameterSelectedOption(BoolParamName)
```

<a id="sym-517809"></a>

## UCustomizableObjectInstance::SetBoolParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2100 · function

```
void UCustomizableObjectInstance::SetBoolParameterSelectedOption(const FString & BoolParamName,const bool BoolValue)
```

Передаёт управление Descriptor.SetBoolParameterSelectedOption с аргументами BoolParamName, BoolValue. Сам вызов записан как отдельная инструкция.

AST · строки 2100–2103

```
2102 Вызывает Descriptor.SetBoolParameterSelectedOption(BoolParamName, BoolValue)
```

<a id="sym-517810"></a>

## UCustomizableObjectInstance::GetVectorParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2106 · function

```
FVector4f UCustomizableObjectInstance::GetVectorParameterSelectedOption(const FString & VectorParamName)
```

Возвращает результат Descriptor.GetVectorParameterSelectedOption с аргументами VectorParamName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2106–2109

```
2108 Возвращает Descriptor.GetVectorParameterSelectedOption(VectorParamName)
```

<a id="sym-517811"></a>

## UCustomizableObjectInstance::SetVectorParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2112 · function

```
void UCustomizableObjectInstance::SetVectorParameterSelectedOption(const FString & VectorParamName,const FVector4f & VectorValue)
```

Передаёт управление Descriptor.SetVectorParameterSelectedOption с аргументами VectorParamName, VectorValue. Сам вызов записан как отдельная инструкция.

AST · строки 2112–2115

```
2114 Вызывает Descriptor.SetVectorParameterSelectedOption(VectorParamName, VectorValue)
```

<a id="sym-517812"></a>

## UCustomizableObjectInstance::GetTransformParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2117 · function

```
FTransform UCustomizableObjectInstance::GetTransformParameterSelectedOption(const FString & TransformParamName) const
```

Возвращает результат Descriptor.GetTransformParameterSelectedOption с аргументами TransformParamName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2117–2120

```
2119 Возвращает Descriptor.GetTransformParameterSelectedOption(TransformParamName)
```

<a id="sym-517813"></a>

## UCustomizableObjectInstance::SetTransformParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2122 · function

```
void UCustomizableObjectInstance::SetTransformParameterSelectedOption(const FString & TransformParamName,const FTransform & TransformValue)
```

Передаёт управление Descriptor.SetTransformParameterSelectedOption с аргументами TransformParamName, TransformValue. Сам вызов записан как отдельная инструкция.

AST · строки 2122–2125

```
2124 Вызывает Descriptor.SetTransformParameterSelectedOption(TransformParamName, TransformValue)
```

<a id="sym-517814"></a>

## UCustomizableObjectInstance::SetProjectorValue

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2128 · function

```
void UCustomizableObjectInstance::SetProjectorValue(const FString & ProjectorParamName,const FVector & Pos,const FVector & Direction,const FVector & Up,const FVector & Scale,const float Angle,const int32 RangeIndex)
```

Передаёт управление Descriptor.SetProjectorValue с аргументами ProjectorParamName, Pos, Direction, Up, Scale, Angle, RangeIndex. Сам вызов записан как отдельная инструкция.

AST · строки 2128–2134

```
2133 Вызывает Descriptor.SetProjectorValue(ProjectorParamName, Pos, Direction, Up, Scale, Angle, RangeIndex)
```

<a id="sym-517815"></a>

## UCustomizableObjectInstance::SetProjectorPosition

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2137 · function

```
void UCustomizableObjectInstance::SetProjectorPosition(const FString & ProjectorParamName,const FVector & Pos,const int32 RangeIndex)
```

Передаёт управление Descriptor.SetProjectorPosition с аргументами ProjectorParamName, Pos, RangeIndex. Сам вызов записан как отдельная инструкция.

AST · строки 2137–2140

```
2139 Вызывает Descriptor.SetProjectorPosition(ProjectorParamName, Pos, RangeIndex)
```

<a id="sym-517816"></a>

## UCustomizableObjectInstance::SetProjectorDirection

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2143 · function

```
void UCustomizableObjectInstance::SetProjectorDirection(const FString & ProjectorParamName,const FVector & Direction,int32 RangeIndex)
```

Передаёт управление Descriptor.SetProjectorDirection с аргументами ProjectorParamName, Direction, RangeIndex. Сам вызов записан как отдельная инструкция.

AST · строки 2143–2146

```
2145 Вызывает Descriptor.SetProjectorDirection(ProjectorParamName, Direction, RangeIndex)
```

<a id="sym-517817"></a>

## UCustomizableObjectInstance::SetProjectorUp

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2149 · function

```
void UCustomizableObjectInstance::SetProjectorUp(const FString & ProjectorParamName,const FVector & Up,int32 RangeIndex)
```

Передаёт управление Descriptor.SetProjectorUp с аргументами ProjectorParamName, Up, RangeIndex. Сам вызов записан как отдельная инструкция.

AST · строки 2149–2152

```
2151 Вызывает Descriptor.SetProjectorUp(ProjectorParamName, Up, RangeIndex)
```

<a id="sym-517818"></a>

## UCustomizableObjectInstance::SetProjectorScale

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2155 · function

```
void UCustomizableObjectInstance::SetProjectorScale(const FString & ProjectorParamName,const FVector & Scale,int32 RangeIndex)
```

Передаёт управление Descriptor.SetProjectorScale с аргументами ProjectorParamName, Scale, RangeIndex. Сам вызов записан как отдельная инструкция.

AST · строки 2155–2158

```
2157 Вызывает Descriptor.SetProjectorScale(ProjectorParamName, Scale, RangeIndex)
```

<a id="sym-517819"></a>

## UCustomizableObjectInstance::SetProjectorAngle

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2161 · function

```
void UCustomizableObjectInstance::SetProjectorAngle(const FString & ProjectorParamName,float Angle,int32 RangeIndex)
```

Передаёт управление Descriptor.SetProjectorAngle с аргументами ProjectorParamName, Angle, RangeIndex. Сам вызов записан как отдельная инструкция.

AST · строки 2161–2164

```
2163 Вызывает Descriptor.SetProjectorAngle(ProjectorParamName, Angle, RangeIndex)
```

<a id="sym-517820"></a>

## UCustomizableObjectInstance::SetProjectorParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2167 · function

```
void UCustomizableObjectInstance::SetProjectorParameterSelectedOption(const FString & ProjectorParamName,const FCustomizableObjectProjector & ProjectorValue,const int32 RangeIndex)
```

Передаёт управление Descriptor.SetProjectorParameterSelectedOption с аргументами ProjectorParamName, ProjectorValue, RangeIndex. Сам вызов записан как отдельная инструкция.

AST · строки 2167–2171

```
2170 Вызывает Descriptor.SetProjectorParameterSelectedOption(ProjectorParamName, ProjectorValue, RangeIndex)
```

<a id="sym-517821"></a>

## UCustomizableObjectInstance::GetProjectorValue

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2174 · function

```
void UCustomizableObjectInstance::GetProjectorValue(const FString & ProjectorParamName,FVector & OutPos,FVector & OutDir,FVector & OutUp,FVector & OutScale,float & OutAngle,ECustomizableObjectProjectorType & OutType,const int32 RangeIndex) const
```

Передаёт управление Descriptor.GetProjectorValue с аргументами ProjectorParamName, OutPos, OutDir, OutUp, OutScale, OutAngle, OutType, RangeIndex. Сам вызов записан как отдельная инструкция.

AST · строки 2174–2180

```
2179 Вызывает Descriptor.GetProjectorValue(ProjectorParamName, OutPos, OutDir, OutUp, OutScale, OutAngle, OutType, RangeIndex)
```

<a id="sym-517822"></a>

## UCustomizableObjectInstance::GetProjectorValueF

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2183 · function

```
void UCustomizableObjectInstance::GetProjectorValueF(const FString & ProjectorParamName,FVector3f & OutPos,FVector3f & OutDir,FVector3f & OutUp,FVector3f & OutScale,float & OutAngle,ECustomizableObjectProjectorType & OutType,int32 RangeIndex) const
```

Передаёт управление Descriptor.GetProjectorValueF с аргументами ProjectorParamName, OutPos, OutDir, OutUp, OutScale, OutAngle, OutType, RangeIndex. Сам вызов записан как отдельная инструкция.

AST · строки 2183–2189

```
2188 Вызывает Descriptor.GetProjectorValueF(ProjectorParamName, OutPos, OutDir, OutUp, OutScale, OutAngle, OutType, RangeIndex)
```

<a id="sym-517823"></a>

## UCustomizableObjectInstance::GetProjectorPosition

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2192 · function

```
FVector UCustomizableObjectInstance::GetProjectorPosition(const FString & ParamName,const int32 RangeIndex) const
```

Возвращает результат Descriptor.GetProjectorPosition с аргументами ParamName, RangeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2192–2195

```
2194 Возвращает Descriptor.GetProjectorPosition(ParamName, RangeIndex)
```

<a id="sym-517824"></a>

## UCustomizableObjectInstance::GetProjectorDirection

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2198 · function

```
FVector UCustomizableObjectInstance::GetProjectorDirection(const FString & ParamName,const int32 RangeIndex) const
```

Возвращает результат Descriptor.GetProjectorDirection с аргументами ParamName, RangeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2198–2201

```
2200 Возвращает Descriptor.GetProjectorDirection(ParamName, RangeIndex)
```

<a id="sym-517825"></a>

## UCustomizableObjectInstance::GetProjectorUp

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2204 · function

```
FVector UCustomizableObjectInstance::GetProjectorUp(const FString & ParamName,const int32 RangeIndex) const
```

Возвращает результат Descriptor.GetProjectorUp с аргументами ParamName, RangeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2204–2207

```
2206 Возвращает Descriptor.GetProjectorUp(ParamName, RangeIndex)
```

<a id="sym-517826"></a>

## UCustomizableObjectInstance::GetProjectorScale

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2210 · function

```
FVector UCustomizableObjectInstance::GetProjectorScale(const FString & ParamName,const int32 RangeIndex) const
```

Возвращает результат Descriptor.GetProjectorScale с аргументами ParamName, RangeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2210–2213

```
2212 Возвращает Descriptor.GetProjectorScale(ParamName, RangeIndex)
```

<a id="sym-517827"></a>

## UCustomizableObjectInstance::GetProjectorAngle

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2216 · function

```
float UCustomizableObjectInstance::GetProjectorAngle(const FString & ParamName,int32 RangeIndex) const
```

Возвращает результат Descriptor.GetProjectorAngle с аргументами ParamName, RangeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2216–2219

```
2218 Возвращает Descriptor.GetProjectorAngle(ParamName, RangeIndex)
```

<a id="sym-517828"></a>

## UCustomizableObjectInstance::GetProjectorParameterType

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2222 · function

```
ECustomizableObjectProjectorType UCustomizableObjectInstance::GetProjectorParameterType(const FString & ParamName,const int32 RangeIndex) const
```

Возвращает результат Descriptor.GetProjectorParameterType с аргументами ParamName, RangeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2222–2225

```
2224 Возвращает Descriptor.GetProjectorParameterType(ParamName, RangeIndex)
```

<a id="sym-517829"></a>

## UCustomizableObjectInstance::GetProjector

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2228 · function

```
FCustomizableObjectProjector UCustomizableObjectInstance::GetProjector(const FString & ParamName,const int32 RangeIndex) const
```

Возвращает результат GetProjectorParameterSelectedOption с аргументами ParamName, RangeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2228–2231

```
2230 Возвращает GetProjectorParameterSelectedOption(ParamName, RangeIndex)
```

<a id="sym-517830"></a>

## UCustomizableObjectInstance::GetProjectorParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2234 · function

```
FCustomizableObjectProjector UCustomizableObjectInstance::GetProjectorParameterSelectedOption(const FString & ParamName,int32 RangeIndex) const
```

Возвращает результат Descriptor.GetProjectorParameterSelectedOption с аргументами ParamName, RangeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2234–2237

```
2236 Возвращает Descriptor.GetProjectorParameterSelectedOption(ParamName, RangeIndex)
```

<a id="sym-517831"></a>

## UCustomizableObjectInstance::ContainsIntParameter

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2240 · function

```
bool UCustomizableObjectInstance::ContainsIntParameter(const FString & ParameterName) const
```

Возвращает результат ContainsEnumParameter с аргументами ParameterName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2240–2243

```
2242 Возвращает ContainsEnumParameter(ParameterName)
```

<a id="sym-517832"></a>

## UCustomizableObjectInstance::ContainsEnumParameter

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2246 · function

```
bool UCustomizableObjectInstance::ContainsEnumParameter(const FString & ParameterName) const
```

AST · строки 2246–2249

```
2248 Возвращает Descriptor.FindTypedParameterIndex(ParameterName, EMutableParameterType::Int) != INDEX_NONE
```

<a id="sym-517833"></a>

## UCustomizableObjectInstance::ContainsFloatParameter

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2252 · function

```
bool UCustomizableObjectInstance::ContainsFloatParameter(const FString & ParameterName) const
```

AST · строки 2252–2255

```
2254 Возвращает Descriptor.FindTypedParameterIndex(ParameterName, EMutableParameterType::Float) != INDEX_NONE
```

<a id="sym-517834"></a>

## UCustomizableObjectInstance::ContainsTextureParameter

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2258 · function

```
bool UCustomizableObjectInstance::ContainsTextureParameter(const FString & ParameterName) const
```

AST · строки 2258–2261

```
2260 Возвращает Descriptor.FindTypedParameterIndex(ParameterName, EMutableParameterType::Texture) != INDEX_NONE
```

<a id="sym-517835"></a>

## UCustomizableObjectInstance::ContainsSkeletalMeshParameter

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2264 · function

```
bool UCustomizableObjectInstance::ContainsSkeletalMeshParameter(const FString & ParameterName) const
```

AST · строки 2264–2267

```
2266 Возвращает Descriptor.FindTypedParameterIndex(ParameterName, EMutableParameterType::SkeletalMesh) != INDEX_NONE
```

<a id="sym-517836"></a>

## UCustomizableObjectInstance::ContainsMaterialParameter

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2270 · function

```
bool UCustomizableObjectInstance::ContainsMaterialParameter(const FString & ParameterName) const
```

AST · строки 2270–2273

```
2272 Возвращает Descriptor.FindTypedParameterIndex(ParameterName, EMutableParameterType::Material) != INDEX_NONE
```

<a id="sym-517837"></a>

## UCustomizableObjectInstance::ContainsExternalTypeParameter

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2276 · function

```
bool UCustomizableObjectInstance::ContainsExternalTypeParameter(const FString & ParameterName) const
```

AST · строки 2276–2279

```
2278 Возвращает Descriptor.FindTypedParameterIndex(ParameterName, EMutableParameterType::InstancedStruct) != INDEX_NONE
```

<a id="sym-517838"></a>

## UCustomizableObjectInstance::ContainsBoolParameter

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2282 · function

```
bool UCustomizableObjectInstance::ContainsBoolParameter(const FString & ParameterName) const
```

AST · строки 2282–2285

```
2284 Возвращает Descriptor.FindTypedParameterIndex(ParameterName, EMutableParameterType::Bool) != INDEX_NONE
```

<a id="sym-517839"></a>

## UCustomizableObjectInstance::ContainsColorParameter

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2288 · function

```
bool UCustomizableObjectInstance::ContainsColorParameter(const FString & ParameterName) const
```

AST · строки 2288–2291

```
2290 Возвращает Descriptor.FindTypedParameterIndex(ParameterName, EMutableParameterType::Color) != INDEX_NONE
```

<a id="sym-517840"></a>

## UCustomizableObjectInstance::ContainsVectorParameter

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2294 · function

```
bool UCustomizableObjectInstance::ContainsVectorParameter(const FString & ParameterName) const
```

AST · строки 2294–2297

```
2296 Возвращает Descriptor.FindTypedParameterIndex(ParameterName, EMutableParameterType::Color) != INDEX_NONE
```

<a id="sym-517841"></a>

## UCustomizableObjectInstance::ContainsProjectorParameter

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2300 · function

```
bool UCustomizableObjectInstance::ContainsProjectorParameter(const FString & ParameterName) const
```

AST · строки 2300–2303

```
2302 Возвращает Descriptor.FindTypedParameterIndex(ParameterName, EMutableParameterType::Projector) != INDEX_NONE
```

<a id="sym-517842"></a>

## UCustomizableObjectInstance::ContainsTransformParameter

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2306 · function

```
bool UCustomizableObjectInstance::ContainsTransformParameter(const FString & ParameterName) const
```

AST · строки 2306–2309

```
2308 Возвращает Descriptor.FindTypedParameterIndex(ParameterName, EMutableParameterType::Transform) != INDEX_NONE
```

<a id="sym-517843"></a>

## UCustomizableInstancePrivate::FindIntParameterNameIndex

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2312 · function

```
int32 UCustomizableInstancePrivate::FindIntParameterNameIndex(const FString & ParamName) const
```

AST · строки 2312–2315

```
2314 Возвращает GetPublic()->Descriptor.FindTypedParameterIndex(ParamName, EMutableParameterType::Int)
```

<a id="sym-517844"></a>

## UCustomizableInstancePrivate::FindFloatParameterNameIndex

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2318 · function

```
int32 UCustomizableInstancePrivate::FindFloatParameterNameIndex(const FString & ParamName) const
```

AST · строки 2318–2321

```
2320 Возвращает GetPublic()->Descriptor.FindTypedParameterIndex(ParamName, EMutableParameterType::Float)
```

<a id="sym-517845"></a>

## UCustomizableInstancePrivate::FindBoolParameterNameIndex

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2324 · function

```
int32 UCustomizableInstancePrivate::FindBoolParameterNameIndex(const FString & ParamName) const
```

AST · строки 2324–2327

```
2326 Возвращает GetPublic()->Descriptor.FindTypedParameterIndex(ParamName, EMutableParameterType::Bool)
```

<a id="sym-517846"></a>

## UCustomizableInstancePrivate::FindVectorParameterNameIndex

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2330 · function

```
int32 UCustomizableInstancePrivate::FindVectorParameterNameIndex(const FString & ParamName) const
```

AST · строки 2330–2333

```
2332 Возвращает GetPublic()->Descriptor.FindTypedParameterIndex(ParamName, EMutableParameterType::Color)
```

<a id="sym-517847"></a>

## UCustomizableInstancePrivate::FindProjectorParameterNameIndex

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2336 · function

```
int32 UCustomizableInstancePrivate::FindProjectorParameterNameIndex(const FString & ParamName) const
```

AST · строки 2336–2339

```
2338 Возвращает GetPublic()->Descriptor.FindTypedParameterIndex(ParamName, EMutableParameterType::Projector)
```

<a id="sym-517848"></a>

## UCustomizableObjectInstance::SetRandomValues

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2342 · function

```
void UCustomizableObjectInstance::SetRandomValues()
```

Передаёт управление Descriptor.SetRandomValues без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2342–2345

```
2344 Вызывает Descriptor.SetRandomValues()
```

<a id="sym-517849"></a>

## UCustomizableObjectInstance::SetRandomValuesFromStream

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2347 · function

```
void UCustomizableObjectInstance::SetRandomValuesFromStream(const FRandomStream & InStream)
```

Передаёт управление Descriptor.SetRandomValuesFromStream с аргументами InStream. Сам вызов записан как отдельная инструкция.

AST · строки 2347–2350

```
2349 Вызывает Descriptor.SetRandomValuesFromStream(InStream)
```

<a id="sym-517850"></a>

## UCustomizableObjectInstance::SetDefaultValue

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2352 · function

```
void UCustomizableObjectInstance::SetDefaultValue(const FString & ParamName)
```

AST · строки 2352–2361

```
2354 Объявляет — UCustomizableObject* CustomizableObject = GetCustomizableObject();
2355 Если (!CustomizableObject)
2357   Завершает вызов без значения
2360 Вызывает Descriptor.SetDefaultValue(CustomizableObject->GetPrivate()->FindParameter(ParamName))
```

<a id="sym-517851"></a>

## UCustomizableObjectInstance::SetDefaultValues

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2363 · function

```
void UCustomizableObjectInstance::SetDefaultValues()
```

Передаёт управление Descriptor.SetDefaultValues без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2363–2366

```
2365 Вызывает Descriptor.SetDefaultValues()
```

<a id="sym-517852"></a>

## UCustomizableInstancePrivate::GetPublic

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2369 · function

```
UCustomizableObjectInstance * UCustomizableInstancePrivate::GetPublic() const
```

AST · строки 2369–2375

```
2371 Объявляет — UCustomizableObjectInstance* Public = StaticCast<UCustomizableObjectInstance*>(GetOuter());
2372 Вызывает check(Public)
2374 Возвращает Public
```

<a id="sym-517853"></a>

## UCustomizableInstancePrivate::ForceSetReferenceSkeletalMesh

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2378 · function

```
void UCustomizableInstancePrivate::ForceSetReferenceSkeletalMesh() const
```

AST · строки 2378–2428

```
2380 Объявляет — UCustomizableObjectInstance* Instance = Cast<UCustomizableObjectInstance>(GetOuter());
2381 Если (!Instance)
2383   Завершает вызов без значения
2386 Объявляет — UCustomizableObject* CustomizableObject = Instance->GetCustomizableObject();
2387 Если (!CustomizableObject)
2389   Завершает вызов без значения
2392 Объявляет — const UModelResources* ModelResources = CustomizableObject->GetPrivate()->GetModelResources();
2393 Если (!ModelResources)
2395   Завершает вызов без значения
2398 Перебор — for (UCustomizableObjectInstanceUsage* CustomizableObjectInstanceUsage : InstanceUsages)
2400   Ветка препроцессора — #if WITH_EDITOR
2401     Если (CustomizableObjectInstanceUsage->GetPrivate()->bIsNetModeDedicatedServer)
2403       Переходит к следующей итерации — continue;
2407   Объявляет — USkeletalMeshComponent* Parent = CustomizableObjectInstanceUsage->GetAttachParent();
2408   Если (!Parent)
2410     Переходит к следующей итерации — continue;
2413   Объявляет — const FName& ComponentName = CustomizableObjectInstanceUsage->GetComponentName();
2414   Объявляет — const UE::Mutable::Private::FComponentId ComponentId = ModelResources->ComponentNamesPerObjectComponent.IndexOfByKey(ComponentName);
2415   Если (!ModelResources->ReferenceSkeletalMeshesData.IsValidIndex(ComponentId))
2417     Переходит к следующей итерации — continue;
2420   Вызывает Parent->EmptyOverrideMaterials()
2423   Объявляет — TSoftObjectPtr<USkeletalMesh> SoftObjectPtr = ModelResources->ReferenceSkeletalMeshesData[ComponentId].SoftSkeletalMesh;
2424   Объявляет — USkeletalMesh* SkeletalMesh = UE::Mutable::Private::LoadObject(SoftObjectPtr);
2426   Вызывает Parent->SetSkeletalMesh(SkeletalMesh)
```

<a id="sym-517854"></a>

## MutableTextureUsesOfflineProcessedData

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2431 · function

```
bool MutableTextureUsesOfflineProcessedData()
```

AST · строки 2431–2438

```
2433 Ветка препроцессора — #if PLATFORM_DESKTOP || PLATFORM_ANDROID || PLATFORM_IOS
2434   Возвращает true
2435   Ветка препроцессора — #else
2436     Возвращает false
```

<a id="sym-517855"></a>

## SetTexturePropertiesFromMutableImageProps

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2440 · function

```
void SetTexturePropertiesFromMutableImageProps(UTexture2D * Texture,const FMutableModelImageProperties & Props,bool bNeverStream)
```

AST · строки 2440–2463

```
2442 Записывает в Texture->NeverStream значение bNeverStream
2443 Записывает в Texture->bNotOfflineProcessed значение !MutableTextureUsesOfflineProcessedData()
2445 Записывает в Texture->SRGB значение Props.SRGB
2446 Записывает в Texture->Filter значение Props.Filter
2447 Записывает в Texture->LODBias значение Props.LODBias
2449 Если (Props.MipGenSettings == TextureMipGenSettings::TMGS_NoMipmaps)
2451   Записывает в Texture->NeverStream значение true
2454 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2455   Записывает в Texture->MipGenSettings значение Props.MipGenSettings
2457   Записывает в Texture->bFlipGreenChannel значение Props.FlipGreenChannel
2460 Записывает в Texture->LODGroup значение Props.LODGroup
2461 Записывает в Texture->AddressX значение Props.AddressX
2462 Записывает в Texture->AddressY значение Props.AddressY
```

<a id="sym-517856"></a>

## UCustomizableObjectInstance::GetPrivate

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2466 · function

```
UCustomizableInstancePrivate * UCustomizableObjectInstance::GetPrivate() const
```

AST · строки 2466–2470

```
2468 Вызывает check(PrivateData)
2469 Возвращает PrivateData
```

<a id="sym-517857"></a>

## MutableCreateImagePlatformData

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2475 · function

```
TUniquePtr<FTexturePlatformData> MutableCreateImagePlatformData(UE::Mutable::Private::TManagedPtr<const UE::Mutable::Private::FImage> MutableImage,int32 OnlyLOD,uint16 FullSizeX,uint16 FullSizeY)
```

AST · строки 2475–2745

```
2477 Объявляет — int32 SizeX = FMath::Max(MutableImage->GetSize()[0], FullSizeX);
2478 Объявляет — int32 SizeY = FMath::Max(MutableImage->GetSize()[1], FullSizeY);
2480 Если (SizeX <= 0 || SizeY <= 0)
2482   Вызывает UE_LOGF(LogMutable, Warning, "Invalid parameters specified for UCustomizableInstancePrivate::MutableCreateImagePlatformData()")
2483   Возвращает nullptr
2486 Объявляет — int32 FirstLOD = 0;
2487 Цикл — for (int32 l = 0; l < OnlyLOD; ++l)
2489   Если (SizeX <= 4 || SizeY <= 4)
2491     Выходит из ближайшего цикла или switch — break;
2493   Записывает в SizeX значение FMath::Max(SizeX / 2, 1)
2494   Записывает в SizeY значение FMath::Max(SizeY / 2, 1)
2495   Операция — ++FirstLOD
2498 Объявляет — int32 MaxSize = FMath::Max(SizeX, SizeY);
2499 Объявляет — int32 FullLODCount = 1;
2500 Объявляет — int32 MipsToSkip = 0;
2502 Если (OnlyLOD < 0)
2504   Записывает в FullLODCount значение FMath::CeilLogTwo(MaxSize) + 1
2505   Записывает в MipsToSkip значение FullLODCount - MutableImage->GetLODCount()
2506   Вызывает check(MipsToSkip >= 0)
2510 Объявляет — UCustomizableObjectSystem* System = UCustomizableObjectSystem::GetInstance();
2511 Объявляет — UCustomizableObjectSystemPrivate* SystemPrivate = System ? System->GetPrivate() : nullptr;
2513 Объявляет — int32 MaxTextureSizeToGenerate = SystemPrivate ? SystemPrivate->MaxTextureSizeToGenerate : 0;
2515 Если (MaxTextureSizeToGenerate > 0)
2518   Объявляет — const bool bIsStreamingEnabled = MipsToSkip > 0;
2521   Если (MaxSize > MaxTextureSizeToGenerate && !bIsStreamingEnabled && OnlyLOD < 0)
2524     Цикл с условием — while (MaxSize > MaxTextureSizeToGenerate && FirstLOD < (FullLODCount - 1))
2526       Записывает в MaxSize значение MaxSize >> 1
2527       Операция — FirstLOD++
2531     Записывает в SizeX значение SizeX >> FirstLOD
2532     Записывает в SizeY значение SizeY >> FirstLOD
2536 Если (MutableImage->GetLODCount() == 1)
2538   Записывает в MipsToSkip значение 0
2539   Записывает в FullLODCount значение 1
2540   Записывает в FirstLOD значение 0
2543 Объявляет — int32 EndLOD = OnlyLOD < 0 ? FullLODCount : FirstLOD + 1;
2545 Объявляет — UE::Mutable::Private::EImageFormat MutableFormat = MutableImage->GetFormat();
2547 Объявляет — int32 MaxPossibleSize = 0;
2549 Если (MaxTextureSizeToGenerate > 0)
2551   Записывает в MaxPossibleSize значение int32(FMath::Pow(2.f, float(FullLODCount - FirstLOD - 1)))
2553 Иначе
2555   Записывает в MaxPossibleSize значение int32(FMath::Pow(2.f, float(FullLODCount - 1)))
2560 Если (!(SizeX == MaxPossibleSize || SizeY == MaxPossibleSize || FullLODCount == 1))
2562   Вызывает UE_LOGF(LogMutable, Warning, "Building instance: unsupported texture size %d x %d.", SizeX, SizeY)
2566 Объявляет — UE::Mutable::Private::FImageOperator ImOp = UE::Mutable::Private::FImageOperator::GetDefault(UE::Mutable::Private::FImageOperator::FImagePixelFormatFunc());
2568 Объявляет — EPixelFormat PlatformFormat = PF_Unknown;
2569 Выбор ветви — switch (MutableFormat)
2571   Ветка UE::Mutable::Private::EImageFormat::RGB_UByte
2573     Записывает в PlatformFormat значение PF_R8G8B8A8
2574     Вызывает UE_LOGF(LogMutable, Display, "Building instance: a texture was generated in a format not supported by the hardware (RGB), this results in an additional conversion, so a performance penalty.")
2575     Выходит из ближайшего цикла или switch — break;
2577   Ветка UE::Mutable::Private::EImageFormat::BGRA_UByte
2579     Записывает в PlatformFormat значение PF_R8G8B8A8
2580     Вызывает UE_LOGF(LogMutable, Display, "Building instance: a texture was generated in a format not supported by the hardware (BGRA), this results in an additional conversion, so a performance penalty.")
2581     Выходит из ближайшего цикла или switch — break;
2584   Ветка UE::Mutable::Private::EImageFormat::RGBA_UByte
2584     Записывает в PlatformFormat значение PF_R8G8B8A8
2584     Выходит из ближайшего цикла или switch — break;
2585   Ветка UE::Mutable::Private::EImageFormat::BC1
2585     Записывает в PlatformFormat значение PF_DXT1
2585     Выходит из ближайшего цикла или switch — break;
2586   Ветка UE::Mutable::Private::EImageFormat::BC2
2586     Записывает в PlatformFormat значение PF_DXT3
2586     Выходит из ближайшего цикла или switch — break;
2587   Ветка UE::Mutable::Private::EImageFormat::BC3
2587     Записывает в PlatformFormat значение PF_DXT5
2587     Выходит из ближайшего цикла или switch — break;
2588   Ветка UE::Mutable::Private::EImageFormat::BC4
2588     Записывает в PlatformFormat значение PF_BC4
2588     Выходит из ближайшего цикла или switch — break;
2589   Ветка UE::Mutable::Private::EImageFormat::BC5
2589     Записывает в PlatformFormat значение PF_BC5
2589     Выходит из ближайшего цикла или switch — break;
2590   Ветка UE::Mutable::Private::EImageFormat::L_UByte
2590     Записывает в PlatformFormat значение PF_G8
2590     Выходит из ближайшего цикла или switch — break;
2591   Ветка UE::Mutable::Private::EImageFormat::ASTC_4x4_RGB_LDR
2591     Записывает в PlatformFormat значение PF_ASTC_4x4
2591     Выходит из ближайшего цикла или switch — break;
2592   Ветка UE::Mutable::Private::EImageFormat::ASTC_4x4_RGBA_LDR
2592     Записывает в PlatformFormat значение PF_ASTC_4x4
2592     Выходит из ближайшего цикла или switch — break;
2593   Ветка UE::Mutable::Private::EImageFormat::ASTC_4x4_RG_LDR
2593     Записывает в PlatformFormat значение PF_ASTC_4x4
2593     Выходит из ближайшего цикла или switch — break;
2594   Ветка default
2596     Вызывает UE_LOGF(LogMutable, Warning, "Building instance: a texture was generated in an unsupported format, it will be converted to Unreal with a performance penalty.")
2598     Выбор ветви — switch (UE::Mutable::Private::GetImageFormatData(MutableFormat).Channels)
2600       Ветка 1
2601         Записывает в PlatformFormat значение PF_R8
2602         Записывает в MutableImage значение ImOp.ImagePixelFormat(0, MutableImage.Get(), UE::Mutable::Private::EImageFormat::L_UByte)
2603         Выходит из ближайшего цикла или switch — break;
2604       Ветка 2
2605       Ветка 3
2606       Ветка 4
2607         Записывает в PlatformFormat значение PF_R8G8B8A8
2608         Записывает в MutableImage значение ImOp.ImagePixelFormat(0, MutableImage.Get(), UE::Mutable::Private::EImageFormat::RGBA_UByte)
2609         Выходит из ближайшего цикла или switch — break;
2610       Ветка default
2612         Возвращает nullptr
2616 Объявляет — TUniquePtr<FTexturePlatformData> PlatformData = MakeUnique<FTexturePlatformData>();
2617 Записывает в PlatformData->SizeX значение SizeX
2618 Записывает в PlatformData->SizeY значение SizeY
2619 Записывает в PlatformData->PixelFormat значение PlatformFormat
2623 Если (!FMath::IsPowerOfTwo(SizeX) || !FMath::IsPowerOfTwo(SizeY))
2625   Записывает в EndLOD значение FirstLOD + 1
2626   Записывает в MipsToSkip значение 0
2627   Записывает в FullLODCount значение 1
2630 Цикл — for (int32 MipLevelUE = FirstLOD; MipLevelUE < EndLOD; ++MipLevelUE)
2632   Объявляет — int32 MipLevelMutable = MipLevelUE - MipsToSkip;
2643   Объявляет — FTexture2DMipMap* Mip = new FTexture2DMipMap( FMath::Max(SizeX, GPixelFormats[PlatformFormat].BlockSizeX) , FMath::Max(SizeY, GPixelFormats[PlatformFormat].BlockSizeY));
2646   Вызывает PlatformData->Mips.Add(Mip)
2647   Если (MipLevelUE >= MipsToSkip || OnlyLOD>=0)
2649     Вызывает check(MipLevelMutable >= 0)
2650     Вызывает check(MipLevelMutable < MutableImage->GetLODCount())
2652     Вызывает Mip->BulkData.Lock(LOCK_READ_WRITE)
2653     Вызывает Mip->BulkData.ClearBulkDataFlags(BULKDATA_SingleUse)
2655     Объявляет — const uint8* MutableData = MutableImage->GetLODData(MipLevelMutable);
2656     Объявляет — const uint32 SourceDataSize = MutableImage->GetLODDataSize(MipLevelMutable);
2658     Объявляет — uint32 DestDataSize = (MutableFormat == UE::Mutable::Private::EImageFormat::RGB_UByte) ? (SourceDataSize/3) * 4 : SourceDataSize;
2661     Объявляет — void* pData = Mip->BulkData.Realloc(DestDataSize);
2664     Если (MutableFormat== UE::Mutable::Private::EImageFormat::BGRA_UByte)
2666       Вызывает check(SourceDataSize==DestDataSize)
2668       Вызывает MUTABLE_CPUPROFILER_SCOPE(Innefficent_BGRA_Format_Conversion)
2670       Объявляет — uint8_t* pDest = reinterpret_cast<uint8_t*>(pData);
2671       Цикл — for (size_t p = 0; p < SourceDataSize / 4; ++p)
2673         Записывает в pDest[p * 4 + 0] значение MutableData[p * 4 + 2]
2674         Записывает в pDest[p * 4 + 1] значение MutableData[p * 4 + 1]
2675         Записывает в pDest[p * 4 + 2] значение MutableData[p * 4 + 0]
2676         Записывает в pDest[p * 4 + 3] значение MutableData[p * 4 + 3]
2680     Иначе
2680       Если (MutableFormat == UE::Mutable::Private::EImageFormat::RGB_UByte)
2682         Вызывает MUTABLE_CPUPROFILER_SCOPE(Innefficent_RGB_Format_Conversion)
2684         Объявляет — uint8_t* pDest = reinterpret_cast<uint8_t*>(pData);
2685         Цикл — for (size_t p = 0; p < SourceDataSize / 3; ++p)
2687           Записывает в pDest[p * 4 + 0] значение MutableData[p * 3 + 0]
2688           Записывает в pDest[p * 4 + 1] значение MutableData[p * 3 + 1]
2689           Записывает в pDest[p * 4 + 2] значение MutableData[p * 3 + 2]
2690           Записывает в pDest[p * 4 + 3] значение 255
2695       Иначе
2697         Вызывает check(SourceDataSize == DestDataSize)
2698         Вызывает FMemory::Memcpy(pData, MutableData, SourceDataSize)
2701     Вызывает Mip->BulkData.Unlock()
2703   Иначе
2705     Вызывает Mip->BulkData.SetBulkDataFlags(BULKDATA_PayloadInSeparateFile)
2706     Вызывает Mip->BulkData.ClearBulkDataFlags(BULKDATA_PayloadAtEndOfFile)
2709   Обновляет SizeX операцией /= с 2
2710   Обновляет SizeY операцией /= с 2
2712   Записывает в SizeX значение SizeX > 0 ? SizeX : 1
2713   Записывает в SizeY значение SizeY > 0 ? SizeY : 1
2716 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
2718   Объявляет — int32 BulkDataCount = 0;
2720   Цикл — for (int32 i = 0; i < PlatformData->Mips.Num(); ++i)
2722     Если (i > 0)
2724       Вызывает check(PlatformData->Mips[i].SizeX == PlatformData->Mips[i - 1].SizeX / 2 || PlatformData->Mips[i].SizeX == GPixelFormats[PlatformFormat].BlockSizeX)
2725       Вызывает check(PlatformData->Mips[i].SizeY == PlatformData->Mips[i - 1].SizeY / 2 || PlatformData->Mips[i].SizeY == GPixelFormats[PlatformFormat].BlockSizeY)
2728     Если (PlatformData->Mips[i].BulkData.GetBulkDataSize() > 0)
2730       Операция — BulkDataCount++
2734   Если (MaxTextureSizeToGenerate > 0)
2736     Вызывает check(FullLODCount == 1 || OnlyLOD >= 0 || (BulkDataCount == (MutableImage->GetLODCount() - FirstLOD)))
2738   Иначе
2740     Вызывает check(FullLODCount == 1 || OnlyLOD >= 0 || (BulkDataCount == MutableImage->GetLODCount()))
2744 Возвращает PlatformData
```

<a id="sym-517858"></a>

## ConvertImage

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2748 · function

```
void ConvertImage(UTexture2D * Texture,UE::Mutable::Private::TManagedPtr<const UE::Mutable::Private::FImage> MutableImage,const FMutableModelImageProperties & Props,int OnlyLOD,int32 ExtractChannel)
```

AST · строки 2748–2823

```
2750 Вызывает MUTABLE_CPUPROFILER_SCOPE(UCustomizableInstancePrivate::ConvertImage)
2752 Вызывает SetTexturePropertiesFromMutableImageProps(Texture, Props, false)
2754 Объявляет — UE::Mutable::Private::EImageFormat MutableFormat = MutableImage->GetFormat();
2757 Если (ExtractChannel >= 0)
2759   Объявляет — UE::Mutable::Private::FImageOperator ImOp = UE::Mutable::Private::FImageOperator::GetDefault(UE::Mutable::Private::FImageOperator::FImagePixelFormatFunc());
2761   Записывает в MutableImage значение ImOp.ImagePixelFormat( 4, MutableImage.Get(), UE::Mutable::Private::EImageFormat::RGBA_UByte )
2763   Объявляет — uint8_t Channel = uint8_t( FMath::Clamp(ExtractChannel,0,3) );
2764   Записывает в MutableImage значение ImOp.ImageSwizzle( UE::Mutable::Private::EImageFormat::L_UByte, &MutableImage, &Channel )
2765   Записывает в MutableFormat значение UE::Mutable::Private::EImageFormat::L_UByte
2769 Если (MutableFormat == UE::Mutable::Private::EImageFormat::RGB_UByte)
2771   Вызывает UE_LOGF(LogMutable, Warning, "Building instance: a texture was generated in RGB format, which is slow to convert to Unreal.")
2774   Объявляет — UE::Mutable::Private::TManagedPtr<UE::Mutable::Private::FImage> Converted = UE::Mutable::Private::MakeManaged<UE::Mutable::Private::FImage>(MutableImage->GetSizeX(), MutableImage->GetSizeY(), MutableImage->GetLODCount(), UE::Mutable::Private::EImageFormat::RGBA_UByte, UE::Mutable::Private::EInitializationType::NotInitialized);
2777   Цикл — for (int32 LODIndex = 0; LODIndex < Converted->GetLODCount(); ++LODIndex)
2779     Объявляет — int32 PixelCount = MutableImage->GetLODDataSize(LODIndex)/3;
2780     Объявляет — const uint8* pSource = MutableImage->GetMipData(LODIndex);
2781     Объявляет — uint8* pTarget = Converted->GetMipData(LODIndex);
2782     Цикл — for (int32 p = 0; p < PixelCount; ++p)
2784       Записывает в pTarget[4 * p + 0] значение pSource[3 * p + 0]
2785       Записывает в pTarget[4 * p + 1] значение pSource[3 * p + 1]
2786       Записывает в pTarget[4 * p + 2] значение pSource[3 * p + 2]
2787       Записывает в pTarget[4 * p + 3] значение 255
2791   Записывает в MutableImage значение Converted
2793 Иначе
2793   Если (MutableFormat == UE::Mutable::Private::EImageFormat::BGRA_UByte)
2795     Вызывает UE_LOGF(LogMutable, Warning, "Building instance: a texture was generated in BGRA format, which is slow to convert to Unreal.")
2797     Вызывает MUTABLE_CPUPROFILER_SCOPE(Swizzle)
2800     Объявляет — UE::Mutable::Private::TManagedPtr<UE::Mutable::Private::FImage> Converted = UE::Mutable::Private::MakeManaged<UE::Mutable::Private::FImage>(MutableImage->GetSizeX(), MutableImage->GetSizeY(), 1, UE::Mutable::Private::EImageFormat::RGBA_UByte, UE::Mutable::Private::EInitializationType::NotInitialized);
2802     Объявляет — int32 PixelCount = MutableImage->GetSizeX() * MutableImage->GetSizeY();
2804     Объявляет — const uint8* pSource = MutableImage->GetLODData(0);
2805     Объявляет — uint8* pTarget = Converted->GetLODData(0);
2806     Цикл — for (int32 p = 0; p < PixelCount; ++p)
2808       Записывает в pTarget[4 * p + 0] значение pSource[4 * p + 2]
2809       Записывает в pTarget[4 * p + 1] значение pSource[4 * p + 1]
2810       Записывает в pTarget[4 * p + 2] значение pSource[4 * p + 0]
2811       Записывает в pTarget[4 * p + 3] значение pSource[4 * p + 3]
2814     Записывает в MutableImage значение Converted
2817 Если (OnlyLOD >= 0)
2819   Записывает в OnlyLOD значение FMath::Min( OnlyLOD, MutableImage->GetLODCount()-1 )
2822 Вызывает Texture->SetPlatformData(MutableCreateImagePlatformData(MutableImage, OnlyLOD,0,0).Release())
```

<a id="sym-517859"></a>

## InitSkeletalMeshData

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 2835 · function

```
void InitSkeletalMeshData(const TSharedRef<FUpdateContextPrivate> & Context,USkeletalMesh * SkeletalMesh,const FMutableRefSkeletalMeshData & RefSkeletalMeshData,const UCustomizableObject & CustomizableObject,const TSharedPtr<FInstanceUpdateData::FComponent> & Component)
```

AST · строки 2835–3047

```
2837 Вызывает MUTABLE_CPUPROFILER_SCOPE(UCustomizableInstancePrivate::InitSkeletalMesh)
2839 Вызывает check(SkeletalMesh)
2841 Объявляет — UCustomizableObjectInstance* Instance = Context->Instance.Get();
2842 Вызывает check(Instance)
2844 Объявляет — const FName ComponentName = Context->ComponentNames[Component->Id];
2846 Записывает в SkeletalMesh->NeverStream значение Context->FirstLODAvailable[ComponentName] == Context->FirstResidentLOD[ComponentName]
2848 Вызывает SkeletalMesh->SetImportedBounds(RefSkeletalMeshData.Bounds)
2849 Вызывает SkeletalMesh->SetPostProcessAnimBlueprint(RefSkeletalMeshData.PostProcessAnimInst.Get())
2850 Вызывает SkeletalMesh->SetShadowPhysicsAsset(RefSkeletalMeshData.ShadowPhysicsAsset.Get())
2852 Объявляет — const bool bEnableRayTracingFix = EnableRayTracingFix == 2 || (EnableRayTracingFix == 1 && !SkeletalMesh->NeverStream);
2853 Если (bEnableRayTracingFix)
2855   Вызывает SkeletalMesh->SetSupportRayTracing(false)
2858 Вызывает SkeletalMesh->SetHasVertexColors(false)
2861 Вызывает SkeletalMesh->SetPhysicsAsset(RefSkeletalMeshData.PhysicsAsset.Get())
2862 Вызывает SkeletalMesh->SetEnablePerPolyCollision(RefSkeletalMeshData.Settings.bEnablePerPolyCollision)
2866 Объявляет — TMap<const UClass*, TArray<UAssetUserData*>> AssetUserDataByType;
2869 Цикл — for (int32 LODIndex = Context->FirstLODAvailable[ComponentName]; LODIndex < Component->LODCount; ++LODIndex)
2871   Объявляет — const TSharedRef<FInstanceUpdateData::FLOD>& LOD = Context->InstanceUpdateData.LODs[Component->FirstLOD + LODIndex];
2873   Если (!LOD->Mesh)
2875     Переходит к следующей итерации — continue;
2878   Если (LOD->Mesh->GameplayTags.Num() || LOD->Mesh->AnimationSlots.Num())
2880     Объявляет — UCustomizableObjectInstanceUserData* AssetUserData = NewObject<UCustomizableObjectInstanceUserData>(SkeletalMesh, NAME_None, RF_Public | RF_Transactional);
2882     Перебор — for (const FName& GameplayTag : LOD->Mesh->GameplayTags)
2884       Вызывает AssetUserData->AnimationGameplayTag.AddTag(FGameplayTag::RequestGameplayTag(GameplayTag, false))
2887     Перебор — for (const TPair<FName, UE::Mutable::Private::TPassthroughObjectPtr<UClass>>& Pair : LOD->Mesh->AnimationSlots)
2889       Объявляет — FCustomizableObjectAnimationSlot Slot;
2890       Записывает в Slot.Name значение Pair.Key
2891       Записывает в Slot.AnimInstance значение Pair.Value.Get()
2893       Вызывает AssetUserData->AnimationSlots.Add(Slot)
2896     Объявляет — TArray<UAssetUserData*>& Result = AssetUserDataByType.FindOrAdd(AssetUserData->GetClass(), {});
2897     Вызывает Result.AddUnique(AssetUserData)
2900   Выходит из ближайшего цикла или switch — break;
2904 Цикл — for (int32 LODIndex = Context->FirstLODAvailable[ComponentName]; LODIndex < Component->LODCount; ++LODIndex)
2906   Объявляет — const TSharedRef<FInstanceUpdateData::FLOD>& LOD = Context->InstanceUpdateData.LODs[Component->FirstLOD + LODIndex];
2908   Если (LOD->Mesh)
2910     Перебор — for (const UE::Mutable::Private::TPassthroughObjectPtr<UAssetUserData>& PassthroughAssetUserData : LOD->Mesh->AssetUserData)
2912       Если (UAssetUserData* AssetUserData = PassthroughAssetUserData.Get())
2914         Объявляет — TArray<UAssetUserData*>& Result = AssetUserDataByType.FindOrAdd(AssetUserData->GetClass(), {});
2915         Вызывает Result.AddUnique(AssetUserData)
2919     Выходит из ближайшего цикла или switch — break;
2923 Перебор — for (const TTuple<const UClass*, TArray<UAssetUserData*>>& Pair : AssetUserDataByType)
2925   Если (Pair.Value.Num() == 1)
2927     Вызывает SkeletalMesh->AddAssetUserData(Pair.Value.Top())
2929   Иначе
2929     Если (Pair.Value.Num() > 1)
2931       Объявляет — UAssetUserData* NewAssetUserData = DuplicateObject(Pair.Value[0], SkeletalMesh);
2933       Объявляет — bool bSuccess = true;
2934       Цикл — for (int32 Index = 1; Index < Pair.Value.Num(); ++Index)
2936         Записывает в bSuccess значение NewAssetUserData->Merge(Pair.Value[Index])
2937         Если (!bSuccess)
2940           Выходит из ближайшего цикла или switch — break;
2944       Если (bSuccess)
2946         Вызывает SkeletalMesh->AddAssetUserData(NewAssetUserData)
2954 Вызывает MUTABLE_CPUPROFILER_SCOPE(InitSkeletalMesh_AddLODData)
2955 Вызывает SkeletalMesh->AllocateResourceForRendering()
2957 Объявляет — FSkeletalMeshRenderData* RenderData = SkeletalMesh->GetResourceForRendering();
2958 Объявляет — int32 NumLODsAvailablePerComponent = Context->NumLODsAvailable[ComponentName];
2959 Записывает в RenderData->NumInlinedLODs значение NumLODsAvailablePerComponent - Context->FirstResidentLOD[ComponentName]
2960 Записывает в RenderData->NumNonOptionalLODs значение NumLODsAvailablePerComponent - Context->FirstLODAvailable[ComponentName]
2961 Записывает в RenderData->CurrentFirstLODIdx значение Context->FirstResidentLOD[ComponentName]
2962 Записывает в RenderData->PendingFirstLODIdx значение RenderData->CurrentFirstLODIdx
2963 Записывает в RenderData->LODBiasModifier значение Context->FirstLODAvailable[ComponentName]
2965 Если (bEnableRayTracingFix)
2967   Записывает в RenderData->bSupportRayTracing значение false
2970 Цикл — for (int32 LODIndex = 0; LODIndex < NumLODsAvailablePerComponent; ++LODIndex)
2972   Вызывает RenderData->LODRenderData.Add(new FSkeletalMeshLODRenderData())
2974   Объявляет — FSkeletalMeshLODRenderData& LODRenderData = RenderData->LODRenderData[LODIndex];
2975   Записывает в LODRenderData.bIsLODOptional значение LODIndex < Context->FirstLODAvailable[ComponentName]
2976   Записывает в LODRenderData.bStreamedDataInlined значение LODIndex >= Context->FirstResidentLOD[ComponentName]
2978   Объявляет — FSkeletalMeshLODInfo& LODInfo = SkeletalMesh->AddLODInfo();
2979   Записывает в LODInfo.ScreenSize значение Component->SkeletalMesh->ScreenSize[LODIndex]
2980   Записывает в LODInfo.LODHysteresis значение Component->SkeletalMesh->LODHysteresis[LODIndex]
2981   Записывает в LODInfo.bSupportUniformlyDistributedSampling значение Component->SkeletalMesh->bSupportUniformlyDistributedSampling[LODIndex]
2982   Записывает в LODInfo.bAllowCPUAccess значение Component->SkeletalMesh->bAllowCPUAccess[LODIndex]
2984   Если (bEnableRayTracingFix)
2986     Записывает в LODInfo.SkinCacheUsage значение ESkinCacheUsage::Disabled
2990   Записывает в LODInfo.ReductionSettings.NumOfTrianglesPercentage значение 1.f
2991   Записывает в LODInfo.ReductionSettings.NumOfVertPercentage значение 1.f
2992   Записывает в LODInfo.ReductionSettings.MaxNumOfTriangles значение TNumericLimits<uint32>::Max()
2993   Записывает в LODInfo.ReductionSettings.MaxNumOfVerts значение TNumericLimits<uint32>::Max()
2994   Записывает в LODInfo.ReductionSettings.bRecalcNormals значение 0
2995   Записывает в LODInfo.ReductionSettings.WeldingThreshold значение TNumericLimits<float>::Min()
2996   Записывает в LODInfo.ReductionSettings.bMergeCoincidentVertBones значение 0
2997   Записывает в LODInfo.ReductionSettings.bImproveTrianglesForCloth значение 0
2999   Ветка препроцессора — #if WITH_EDITORONLY_DATA
3000     Записывает в LODInfo.ReductionSettings.MaxNumOfTrianglesPercentage значение TNumericLimits<uint32>::Max()
3001     Записывает в LODInfo.ReductionSettings.MaxNumOfVertsPercentage значение TNumericLimits<uint32>::Max()
3003     Записывает в LODInfo.BuildSettings.bRecomputeNormals значение false
3004     Записывает в LODInfo.BuildSettings.bRecomputeTangents значение false
3005     Записывает в LODInfo.BuildSettings.bUseMikkTSpace значение false
3006     Записывает в LODInfo.BuildSettings.bComputeWeightedNormals значение false
3007     Записывает в LODInfo.BuildSettings.bRemoveDegenerates значение false
3008     Записывает в LODInfo.BuildSettings.bUseHighPrecisionTangentBasis значение false
3009     Записывает в LODInfo.BuildSettings.bUseHighPrecisionSkinWeights значение false
3010     Записывает в LODInfo.BuildSettings.bUseFullPrecisionUVs значение true
3011     Записывает в LODInfo.BuildSettings.bUseBackwardsCompatibleF16TruncUVs значение false
3012     Записывает в LODInfo.BuildSettings.ThresholdPosition значение TNumericLimits<float>::Min()
3013     Записывает в LODInfo.BuildSettings.ThresholdTangentNormal значение TNumericLimits<float>::Min()
3014     Записывает в LODInfo.BuildSettings.ThresholdUV значение TNumericLimits<float>::Min()
3015     Записывает в LODInfo.BuildSettings.MorphThresholdPosition значение TNumericLimits<float>::Min()
3016     Записывает в LODInfo.BuildSettings.BoneInfluenceLimit значение 0
3018   Вызывает LODInfo.LODMaterialMap.SetNumZeroed(1)
3022 Если (RefSkeletalMeshData.SkeletalMeshLODSettings)
3024   Ветка препроцессора — #if WITH_EDITORONLY_DATA
3025     Вызывает SkeletalMesh->SetLODSettings(RefSkeletalMeshData.SkeletalMeshLODSettings)
3026     Ветка препроцессора — #else
3028       Вызывает RefSkeletalMeshData.SkeletalMeshLODSettings->SetLODSettingsToMesh(SkeletalMesh)
3033 Вызывает SkeletalMesh->SetMinLod(FMath::Max(Component->SkeletalMesh->MinLODs.GetDefault(), static_cast<int32>(Context->FirstLODAvailable[ComponentName])))
3035 Вызывает SkeletalMesh->SetQualityLevelMinLod(Component->SkeletalMesh->MinQualityLevelLODs)
3039 Вызывает MUTABLE_CPUPROFILER_SCOPE(InitSkeletalMesh_AddDefaultMaterial)
3040 Объявляет — UMaterialInterface* UnrealMaterial = UMaterial::GetDefaultMaterial(MD_Surface);
3041 Вызывает SkeletalMesh->GetMaterials().SetNum(1)
3042 Записывает в SkeletalMesh->GetMaterials()[0] значение UnrealMaterial
3045 Вызывает SetMeshUVChannelDensity(SkeletalMesh->GetMaterials()[0].UVChannelData)
```

<a id="sym-517860"></a>

## BuildSkeletonData

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 3050 · function

```
bool BuildSkeletonData(const TSharedRef<FUpdateContextPrivate> & Context,USkeletalMesh & SkeletalMesh,int32 ComponentIndex)
```

AST с фрагментами · строки 3050–3195

```
3052 Вызывает MUTABLE_CPUPROFILER_SCOPE(UCustomizableInstancePrivate::BuildSkeletonData)
3054 Объявляет — UCustomizableObject* CustomizableObject = Context->Object.Get();
3055 Вызывает check(CustomizableObject)
3057 Объявляет — const TSharedPtr<FInstanceUpdateData::FComponent>& Component = Context->InstanceUpdateData.Components[ComponentIndex];
3058 Если (!Component)
3060   Возвращает false
3064 Объявляет — const FName ComponentName = Context->ComponentNames[Component->Id];
3066 Объявляет — TArray<TObjectPtr<USkeleton>> SkeletonsToMerge;
3069 Объявляет — const FMutableRefSkeletalMeshData& RefSkeletalMeshData = CustomizableObject->GetPrivate()->GetModelResourcesChecked().ReferenceSkeletalMeshesData[Component->Id];
3070 Вызывает SkeletonsToMerge.Add(RefSkeletalMeshData.Skeleton)
3072 Цикл — for (int32 LODIndex = Context->FirstLODAvailable[ComponentName]; LODIndex < Component->LODCount; ++LODIndex)
3074   Объявляет — const TSharedRef<FInstanceUpdateData::FLOD>& LOD = Context->InstanceUpdateData.LODs[Component->FirstLOD + LODIndex];
3075   Вызывает check(LOD->Mesh)
3078   Перебор — for (const UE::Mutable::Private::TPassthroughObjectPtr<USkeleton>& SkeletonObject : LOD->Mesh->SkeletonObjects)
3080     Если (ensure(SkeletonObject.IsResolved()))
3082       Вызывает SkeletonsToMerge.AddUnique(SkeletonObject.Get())
3087 Объявляет — bool bCreatedNewSkeleton = false;
3088 Объявляет — const TObjectPtr<USkeleton> Skeleton = MergeSkeletons(SkeletonsToMerge, *CustomizableObject, bCreatedNewSkeleton);
3089 Если (!Skeleton)
3091   Возвращает false
3094 Вызывает SkeletalMesh.SetSkeleton(Skeleton)
3096 Вызывает SkeletalMesh.SetRefSkeleton(Skeleton->GetReferenceSkeleton())
3097 Объявляет — FReferenceSkeleton& ReferenceSkeleton = SkeletalMesh.GetRefSkeleton();
3099 Объявляет — const TArray<FMeshBoneInfo>& RawRefBoneInfo = ReferenceSkeleton.GetRawRefBoneInfo();
3100 Объявляет — const int32 RawRefBoneCount = ReferenceSkeleton.GetRawBoneNum();
3104 Вызывает MUTABLE_CPUPROFILER_SCOPE(BuildSkeletonData_ApplyPose)
3106 Объявляет — const TArray<FInstanceUpdateData::FBone>& BonePose = Component->BonePose;
3108 Объявляет — TArray<FMatrix44f>& RefBasesInvMatrix = SkeletalMesh.GetRefBasesInvMatrix();
3109 Вызывает RefBasesInvMatrix.Empty(RawRefBoneCount)
3112 Вызывает SkeletalMesh.CalculateInvRefMatrices()
3115 Перебор — for (const FInstanceUpdateData::FBone& Bone : BonePose)
3117   Объявляет — const int32 BoneIndex = ReferenceSkeleton.FindBoneIndex(Bone.BoneName);
3118   Если (RefBasesInvMatrix.IsValidIndex(BoneIndex))
3120     Записывает в RefBasesInvMatrix[BoneIndex] значение Bone.MatrixWithScale
3122   Иначе
3124     Возвращает false
3129 Объявляет — FReferenceSkeletonModifier SkeletonModifier(ReferenceSkeleton, Skeleton);
3130 Цикл — for (int32 RefSkelBoneIndex = 0; RefSkelBoneIndex < RawRefBoneCount; ++RefSkelBoneIndex)
3132   Объявляет — int32 ParentBoneIndex = ReferenceSkeleton.GetParentIndex(RefSkelBoneIndex);
3133   Если (ParentBoneIndex >= 0)
3135     Объявляет — const FTransform3f BonePoseTransform( RefBasesInvMatrix[RefSkelBoneIndex].Inverse() * RefBasesInvMatrix[ParentBoneIndex]);
3138     Вызывает SkeletonModifier.UpdateRefPoseTransform(RefSkelBoneIndex, (FTransform)BonePoseTransform)
3143 Вызывает RefBasesInvMatrix.Empty(RawRefBoneCount)
3147 Вызывает MUTABLE_CPUPROFILER_SCOPE(BuildSkeletonData_CalcInvRefMatrices)
3148 Вызывает SkeletalMesh.CalculateInvRefMatrices()
3151 Объявляет — USkeleton* GeneratedSkeleton = SkeletalMesh.GetSkeleton();
3153 Если (GeneratedSkeleton && bCreatedNewSkeleton)
3157   Вызывает GeneratedSkeleton->RecreateBoneTree(&SkeletalMesh)
3159   Объявляет — TMap<FName, EBoneTranslationRetargetingMode::Type> BoneNamesToRetargetingMode;
3161   Объявляет — const int32 NumberOfSkeletons = SkeletonsToMerge.Num();
3162   Вызывает check(NumberOfSkeletons > 1)
3164   Цикл — for (int32 SkeletonIndex = 0; SkeletonIndex < NumberOfSkeletons; ++SkeletonIndex)
3166     Объявляет — const USkeleton* ToMergeSkeleton = SkeletonsToMerge[SkeletonIndex];
3167     Объявляет — const FReferenceSkeleton& ToMergeReferenceSkeleton = ToMergeSkeleton->GetReferenceSkeleton();
3168     Объявляет — const TArray<FMeshBoneInfo>& Bones = ToMergeReferenceSkeleton.GetRawRefBoneInfo();
3170     Объявляет — const int32 NumBones = Bones.Num();
3171     Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
3173       Объявляет — const FMeshBoneInfo& Bone = Bones[BoneIndex];
3175       Объявляет — EBoneTranslationRetargetingMode::Type RetargetingMode = ToMergeSkeleton->GetBoneTranslationRetargetingMode(BoneIndex, false);
3176       Вызывает BoneNamesToRetargetingMode.Add(Bone.Name, RetargetingMode)
3180   Перебор — for (const auto& Pair : BoneNamesToRetargetingMode)
3182     Объявляет — const FName& BoneName = Pair.Key;
3183     Объявляет — const EBoneTranslationRetargetingMode::Type& RetargetingMode = Pair.Value;
3185     Объявляет — const int32 BoneIndex = GeneratedSkeleton->GetReferenceSkeleton().FindRawBoneIndex(BoneName);
3187     Если (BoneIndex >= 0)
3189       Вызывает GeneratedSkeleton->SetBoneTranslationRetargetingMode(BoneIndex, RetargetingMode)
3194 Возвращает true
```

<a id="sym-517861"></a>

## BuildMeshSockets

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 3198 · function

```
void BuildMeshSockets(USkeletalMesh * SkeletalMesh,const UModelResources & ModelResources,const FMutableRefSkeletalMeshData & RefSkeletalMeshData,UE::Mutable::Private::TManagedPtr<const UE::Mutable::Private::FMesh> & MutableMesh)
```

AST · строки 3198–3255

```
3201 Вызывает MUTABLE_CPUPROFILER_SCOPE(UCustomizableInstancePrivate::BuildMeshSockets)
3203 Вызывает check(SkeletalMesh)
3204 Вызывает check(MutableMesh)
3206 Объявляет — TArray<TObjectPtr<USkeletalMeshSocket>>& Sockets = SkeletalMesh->GetMeshOnlySocketList();
3207 Объявляет — TArray<FName> SocketNames;
3209 Объявляет — const int32 NumSockets = FMath::Max(RefSkeletalMeshData.Sockets.Num(), MutableMesh->Sockets.Num());
3210 Вызывает Sockets.Reserve(NumSockets)
3211 Вызывает SocketNames.Reserve(NumSockets)
3214 Перебор — for (const UE::Mutable::Private::FMeshSocket& MutableSocket : MutableMesh->Sockets)
3216   Объявляет — USkeletalMeshSocket* Socket = NewObject<USkeletalMeshSocket>(SkeletalMesh, MutableSocket.SocketName);
3217   Записывает в Socket->SocketName значение MutableSocket.SocketName
3218   Записывает в Socket->BoneName значение MutableSocket.BoneName
3220   Записывает в Socket->RelativeLocation значение MutableSocket.RelativeLocation
3221   Записывает в Socket->RelativeRotation значение MutableSocket.RelativeRotation
3222   Записывает в Socket->RelativeScale значение MutableSocket.RelativeScale
3224   Записывает в Socket->bForceAlwaysAnimated значение MutableSocket.bForceAlwaysAnimated
3226   Вызывает Sockets.Add(Socket)
3227   Вызывает SocketNames.Add(MutableSocket.SocketName)
3231 Перебор — for (const FMutableRefSocket& RefSocket : RefSkeletalMeshData.Sockets)
3233   Если (SocketNames.Find(RefSocket.SocketName) != INDEX_NONE)
3235     Переходит к следующей итерации — continue;
3238   Объявляет — USkeletalMeshSocket* Socket = NewObject<USkeletalMeshSocket>(SkeletalMesh, RefSocket.SocketName);
3239   Записывает в Socket->SocketName значение RefSocket.SocketName
3240   Записывает в Socket->BoneName значение RefSocket.BoneName
3242   Записывает в Socket->RelativeLocation значение RefSocket.RelativeLocation
3243   Записывает в Socket->RelativeRotation значение RefSocket.RelativeRotation
3244   Записывает в Socket->RelativeScale значение RefSocket.RelativeScale
3246   Записывает в Socket->bForceAlwaysAnimated значение RefSocket.bForceAlwaysAnimated
3248   Вызывает Sockets.Add(Socket)
3249   Вызывает SocketNames.Add(RefSocket.SocketName)
3252 Ветка препроцессора — #if !WITH_EDITOR
3253   Вызывает SkeletalMesh->RebuildSocketMap()
```

<a id="sym-517862"></a>

## BuildOrCopyElementData

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 3258 · function

```
void BuildOrCopyElementData(const TSharedRef<FUpdateContextPrivate> & Context,USkeletalMesh * SkeletalMesh,int32 ComponentIndex)
```

AST · строки 3258–3284

```
3260 Вызывает MUTABLE_CPUPROFILER_SCOPE(UCustomizableInstancePrivate::BuildOrCopyElementData)
3262 Объявляет — const TSharedPtr<FInstanceUpdateData::FComponent>& Component = Context->InstanceUpdateData.Components[ComponentIndex];
3263 Если (!Component)
3265   Завершает вызов без значения
3268 Объявляет — const FName ComponentName = Context->ComponentNames[Component->Id];
3270 Цикл — for (int32 LODIndex = Context->FirstLODAvailable[ComponentName]; LODIndex < Component->LODCount; ++LODIndex)
3272   Объявляет — const TSharedRef<FInstanceUpdateData::FLOD>& LOD = Context->InstanceUpdateData.LODs[Component->FirstLOD+LODIndex];
3274   Если (!LOD->SurfaceCount)
3276     Переходит к следующей итерации — continue;
3279   Цикл — for (int32 SurfaceIndex = 0; SurfaceIndex < LOD->SurfaceCount; ++SurfaceIndex)
3281     Операция — new(SkeletalMesh->GetResourceForRendering()->LODRenderData[LODIndex].RenderSections) FSkelMeshRenderSection()
```

<a id="sym-517863"></a>

## BuildOrCopyMorphTargetsData

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 3286 · function

```
void BuildOrCopyMorphTargetsData(const TSharedRef<FUpdateContextPrivate> & Context,USkeletalMesh * SkeletalMesh,int32 ComponentIndex)
```

AST · строки 3286–3366

```
3288 Вызывает MUTABLE_CPUPROFILER_SCOPE(UCustomizableInstancePrivate::BuildOrCopyMorphTargetsData)
3291 Если (!CVarEnableRealTimeMorphTargets.GetValueOnAnyThread())
3293   Завершает вызов без значения
3296 Если (!SkeletalMesh)
3298   Завершает вызов без значения
3301 Объявляет — const TSharedPtr<FInstanceUpdateData::FComponent>& Component = Context->InstanceUpdateData.Components[ComponentIndex];
3303 Объявляет — const FName ComponentName = Context->ComponentNames[Component->Id];
3305 Объявляет — FSkeletalMeshMorphTargets* ComponentMorphTargets = Context->InstanceUpdateData.RealTimeMorphTargets.Find(Component->Id);
3306 Если (!ComponentMorphTargets)
3308   Завершает вызов без значения
3311 Объявляет — const int32 NumMorphTargets = ComponentMorphTargets->RealTimeMorphTargetNames.Num();
3313 Объявляет — TArray<TObjectPtr<UMorphTarget>>& MorphTargets = SkeletalMesh->GetMorphTargets();
3314 Вызывает MorphTargets.Empty(NumMorphTargets)
3316 Цикл — for (int32 MorphTargetIndex = 0; MorphTargetIndex < NumMorphTargets; ++MorphTargetIndex)
3318   Объявляет — TArray<FMorphTargetLODModel>& MorphTargetData = ComponentMorphTargets->RealTimeMorphsLODData[MorphTargetIndex];
3320   Если (MorphTargetData.IsEmpty())
3322     Переходит к следующей итерации — continue;
3325   Объявляет — const FName& MorphTargetName = ComponentMorphTargets->RealTimeMorphTargetNames[MorphTargetIndex];
3327   Объявляет — UMorphTarget* NewMorphTarget = NewObject<UMorphTarget>(SkeletalMesh, MorphTargetName);
3328   Записывает в NewMorphTarget->BaseSkelMesh значение SkeletalMesh
3330   Объявляет — TArray<FMorphTargetLODModel>& MorphLODModels = NewMorphTarget->GetMorphLODModels();
3332   Если (!SkeletalMesh->NeverStream)
3334     Объявляет — const int32 FirstResidentLOD = Context->FirstResidentLOD[ComponentName];
3335     Вызывает MorphLODModels.SetNum(ComponentMorphTargets->RealTimeMorphsLODData[MorphTargetIndex].Num())
3336     Ветка препроцессора — #if !WITH_EDITOR
3339       Вызывает NewMorphTarget->GetCompressedLODModels().SetNum(FirstResidentLOD)
3342     Объявляет — const int32 FirstLODAvailable = Context->FirstLODAvailable[ComponentName];
3343     Цикл — for (int32 LODIndex = FirstLODAvailable; LODIndex < FirstResidentLOD; ++LODIndex)
3346       Записывает в MorphLODModels[LODIndex].NumVertices значение 1
3347       Записывает в MorphLODModels[LODIndex].SectionIndices значение MoveTemp(MorphTargetData[LODIndex].SectionIndices)
3351     Цикл — for (int32 LODIndex = Context->FirstResidentLOD[ComponentName]; LODIndex < Context->NumLODsAvailable[ComponentName]; ++LODIndex)
3353       Записывает в MorphLODModels[LODIndex] значение ComponentMorphTargets->RealTimeMorphsLODData[MorphTargetIndex][LODIndex]
3356   Иначе
3358     Записывает в MorphLODModels значение MoveTemp(ComponentMorphTargets->RealTimeMorphsLODData[MorphTargetIndex])
3361   Вызывает MorphTargets.Add(NewMorphTarget)
3364 Объявляет — const bool bInKeepEmptyMorphTargets = !SkeletalMesh->NeverStream;
3365 Вызывает SkeletalMesh->InitMorphTargets(bInKeepEmptyMorphTargets)
```

<a id="sym-517864"></a>

## BuildOrCopyClothingData

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 3369 · function

```
void BuildOrCopyClothingData(const TSharedRef<FUpdateContextPrivate> & Context,USkeletalMesh * SkeletalMesh,const UModelResources & ModelResources,int32 ComponentIndex)
```

AST с фрагментами · строки 3369–3550

```
3375 Вызывает MUTABLE_CPUPROFILER_SCOPE(UCustomizableInstancePrivate::BuildOrCopyClothingData)
3377 Объявляет — TArray<UClothingAssetBase*> ClothingAssets;
3379 Объявляет — const TSharedPtr<FInstanceUpdateData::FComponent>& Component = Context->InstanceUpdateData.Components[ComponentIndex];
3380 Если (!Component)
3382   Завершает вызов без значения
3385 Объявляет — const FName& ComponentName = Context->ComponentNames[Component->Id];
3388 Цикл — for (int32 LODIndex = Context->FirstLODAvailable[ComponentName]; LODIndex < Context->FirstResidentLOD[ComponentName]; ++LODIndex)
3390   Объявляет — FSkeletalMeshLODRenderData& RenderLOD = SkeletalMesh->GetResourceForRendering()->LODRenderData[LODIndex];
3392   Объявляет — const TSharedRef<FInstanceUpdateData::FLOD>& LOD = Context->InstanceUpdateData.LODs[Component->FirstLOD + LODIndex];
3394   Если (!LOD->Mesh->HasClothing())
3396     Переходит к следующей итерации — continue;
3399   Объявляет — TArray<FClothBufferIndexMapping> Mappings;
3401   Объявляет — constexpr int32 Stride = sizeof(FMeshToMeshVertData);
3403   Объявляет — int32 NumVertices = 0;
3405   Объявляет — const int32 NumSections = LOD->Mesh->Surfaces.Num();
3406   Цикл — for (int32 SectionIndex = 0; SectionIndex < NumSections; ++SectionIndex)
3408     Объявляет — FSkelMeshRenderSection& RenderSection = RenderLOD.RenderSections[SectionIndex];
3410     Объявляет — FClothBufferIndexMapping Mapping;
3411     Записывает в Mapping.BaseVertexIndex значение RenderSection.BaseVertexIndex
3412     Записывает в Mapping.MappingOffset значение NumVertices
3413     Записывает в Mapping.LODBiasStride значение RenderSection.NumVertices
3415     Вызывает Mappings.Add(Mapping)
3417     Обновляет NumVertices операцией += с RenderSection.NumVertices
3420     Объявляет — const UE::Mutable::Private::FCloth& Cloth = LOD->Mesh->ClothSections[SectionIndex];
3421     Если (Cloth.IsValid())
3423       Вызывает RenderSection.ClothMappingDataLODs.SetNum(1)
3424       Вызывает RenderSection.ClothMappingDataLODs[0].SetNumUninitialized(RenderSection.NumVertices)
3428   Вызывает RenderLOD.ClothVertexBuffer.SetMetadata(Mappings, Stride, NumVertices)
3432 Цикл — for (int32 LODIndex = Context->FirstResidentLOD[ComponentName]; LODIndex < Context->NumLODsAvailable[ComponentName]; ++LODIndex)
3434   Объявляет — const TSharedRef<FInstanceUpdateData::FLOD>& LOD = Context->InstanceUpdateData.LODs[Component->FirstLOD + LODIndex];
3436   Если (!LOD->Mesh->HasClothing())
3438     Переходит к следующей итерации — continue;
3441   Объявляет — FSkeletalMeshLODRenderData& RenderLOD = SkeletalMesh->GetResourceForRendering()->LODRenderData[LODIndex];
3442   Вызывает UnrealConversionUtils::ClothVertexBuffers(RenderLOD, *LOD->Mesh)
3446 Цикл — for (int32 LODIndex = Context->FirstLODAvailable[ComponentName]; LODIndex < Component->LODCount; ++LODIndex)
3448   Объявляет — const TSharedRef<FInstanceUpdateData::FLOD>& LOD = Context->InstanceUpdateData.LODs[Component->FirstLOD + LODIndex];
3450   Если (!LOD->Mesh->HasClothing())
3452     Переходит к следующей итерации — continue;
3455   Объявляет — FSkeletalMeshLODRenderData& RenderLOD = SkeletalMesh->GetResourceForRendering()->LODRenderData[LODIndex];
3457   Объявляет — const int32 NumSections = LOD->Mesh->Surfaces.Num();
3458   Цикл — for (int32 SectionIndex = 0; SectionIndex < NumSections; ++SectionIndex)
3460     Объявляет — const UE::Mutable::Private::FCloth& Cloth = LOD->Mesh->ClothSections[SectionIndex];
3462     Если (!Cloth.IsValid())
3464       Переходит к следующей итерации — continue;
3467     Объявляет — FSkelMeshRenderSection& RenderSection = RenderLOD.RenderSections[SectionIndex];
3469     Объявляет — UClothingAssetBase* Asset = Cloth.ClothingAsset.Get();
3470     Записывает в RenderSection.CorrespondClothAssetIndex значение ClothingAssets.AddUnique(Asset)
3472     Объявляет — FClothingSectionData& ClothingData = RenderSection.ClothingData;
3473     Записывает в ClothingData.AssetGuid значение Asset->GetAssetGuid()
3474     Записывает в ClothingData.AssetLodIndex значение Cloth.AssetLODIndex
3478 Объявляет — TArray<TNotNull<UClothSharedConfigCommon*>, TInlineAllocator<8>> SkeletalMeshSharedConfigs;
3480 Вызывает MUTABLE_CPUPROFILER_SCOPE(ClothingAssetsDuplicate)
3481 Цикл — for (int32 Index = 0; Index < ClothingAssets.Num(); ++Index)
3483   Объявляет — UClothingAssetBase* Asset = CastChecked<UClothingAssetBase>(ClothingAssets[Index]);
3485   Записывает в Asset значение DuplicateObject<UClothingAssetBase>(Asset, SkeletalMesh)
3487   Если (UClothingAssetCommon* AssetCommon = Cast<UClothingAssetCommon>(Asset))
3489     Объявляет — int32 ReferenceBoneNameIndex = AssetCommon->UsedBoneIndices.Find(AssetCommon->ReferenceBoneIndex);
3491     Объявляет — FName ReferenceBoneName;
3492     Если (AssetCommon->UsedBoneNames.IsValidIndex(ReferenceBoneNameIndex))
3494       Записывает в ReferenceBoneName значение AssetCommon->UsedBoneNames[ReferenceBoneNameIndex]
3497     Вызывает AssetCommon->RefreshBoneMapping(SkeletalMesh)
3499     Записывает в AssetCommon->ReferenceBoneIndex значение INDEX_NONE
3500     Если (ReferenceBoneName != NAME_None)
3502       Записывает в AssetCommon->ReferenceBoneIndex значение SkeletalMesh->GetRefSkeleton().FindBoneIndex(ReferenceBoneName)
3505     Если (AssetCommon->ReferenceBoneIndex == INDEX_NONE)
3507       Вызывает AssetCommon->CalculateReferenceBoneIndex()
3513     Перебор — for (TPair<FName, TObjectPtr<UClothConfigBase>>& Entry : AssetCommon->ClothConfigs)
3515       Объявляет — UClothSharedConfigCommon* SharedConfig = Cast<UClothSharedConfigCommon>(Entry.Value);
3516       Если (!SharedConfig)
3518         Переходит к следующей итерации — continue;
3521       Объявляет — TNotNull<UClothSharedConfigCommon*>* Found = SkeletalMeshSharedConfigs.FindByPredicate( [Class = SharedConfig->GetClass()](TNotNull<UClothSharedConfigCommon*> Elem) { return Elem->GetClass() == Class; });
3527       Если (!Found)
3529         Вызывает SkeletalMeshSharedConfigs.Add(SharedConfig)
3531       Иначе
3534         Записывает в Entry.Value значение *Found
3539   Иначе
3541     Вызывает Asset->RefreshBoneMapping(SkeletalMesh)
3544   Записывает в ClothingAssets[Index] значение Asset
3548 Вызывает SkeletalMesh->SetMeshClothingAssets(ClothingAssets)
3549 Вызывает SkeletalMesh->SetHasActiveClothingAssets(!ClothingAssets.IsEmpty())
```

<a id="sym-517865"></a>

## BuildOrCopyClothingData::__anon146e3c231302

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 3523 · function

```
BuildOrCopyClothingData::__anon146e3c231302(TNotNull<UClothSharedConfigCommon*> Elem)
```

Лямбда AST · строки 3523–3525

```
3522 Захват лямбды — [Class = SharedConfig->GetClass()]
3524 Возвращает Elem->GetClass() == Class
```

<a id="sym-517866"></a>

## BuildOrCopyRenderData

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 3553 · function

```
bool BuildOrCopyRenderData(const TSharedRef<FUpdateContextPrivate> & Context,USkeletalMesh * SkeletalMesh,UCustomizableObjectInstance * Public,int32 ComponentIndex)
```

AST · строки 3553–3690

```
3556 Вызывает MUTABLE_CPUPROFILER_SCOPE(UCustomizableInstancePrivate::BuildOrCopyRenderData)
3558 Объявляет — FSkeletalMeshRenderData* RenderData = SkeletalMesh->GetResourceForRendering();
3559 Вызывает check(RenderData)
3561 Объявляет — UCustomizableObject* CustomizableObject = Context->Object.Get();
3563 Объявляет — const TSharedPtr<FInstanceUpdateData::FComponent>& Component = Context->InstanceUpdateData.Components[ComponentIndex];
3564 Если (!Component)
3566   Возвращает false
3569 Объявляет — const UModelResources& ModelResources = CustomizableObject->GetPrivate()->GetModelResourcesChecked();
3570 Объявляет — const FName ComponentName = ModelResources.ComponentNamesPerObjectComponent[Component->Id];
3572 Цикл — for (int32 LODIndex = Context->FirstLODAvailable[ComponentName]; LODIndex < Component->LODCount; ++LODIndex)
3574   Вызывает MUTABLE_CPUPROFILER_SCOPE(BuildRenderData)
3576   Объявляет — const TSharedRef<FInstanceUpdateData::FLOD>& LOD = Context->InstanceUpdateData.LODs[Component->FirstLOD + LODIndex];
3579   Если (!LOD->Mesh || LOD->SurfaceCount == 0)
3581     Вызывает UE_LOGF(LogMutable, Warning, "Building instance: generated mesh [%ls] has LOD [%d] of object component index [%d] with no mesh." , *SkeletalMesh->GetName() , LODIndex , Component->Id)
3587     Возвращает false
3590   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("BuildRenderData: Component index %d, LOD %d"), Component->Id, LODIndex))
3592   Объявляет — FSkeletalMeshLODRenderData& LODResource = RenderData->LODRenderData[LODIndex];
3596   Объявляет — const FReferenceSkeleton& RefSkeleton = SkeletalMesh->GetRefSkeleton();
3597   Объявляет — const TArray<FName>& ActiveBones = Context->InstanceUpdateData.ActiveBones;
3598   Вызывает LODResource.ActiveBoneIndices.Reserve(LOD->ActiveBoneCount)
3600   Цикл — for (uint32 Index = 0; Index < LOD->ActiveBoneCount; ++Index)
3602     Объявляет — const uint16 ActiveBoneIndex = RefSkeleton.FindBoneIndex(ActiveBones[LOD->FirstActiveBone + Index]);
3603     Вызывает LODResource.ActiveBoneIndices.Add(ActiveBoneIndex)
3606   Записывает в LODResource.RequiredBones значение LODResource.ActiveBoneIndices
3607   Вызывает LODResource.RequiredBones.Sort()
3611   Объявляет — const bool bWasRenderSectionsSetupSuccessful = UnrealConversionUtils::SetupRenderSections( LODResource, LOD->Mesh.Get(), SkeletalMesh->GetRefSkeleton(), Context->InstanceUpdateData.BoneMaps, LOD->FirstBoneMap);
3618   Если (!bWasRenderSectionsSetupSuccessful)
3620     Возвращает false
3624   Вызывает LODResource.SkinWeightProfilesData.Init(&LODResource.SkinWeightVertexBuffer)
3626   Перебор — for (const UE::Mutable::Private::FSkinWeightProfile& SkinWeightProfile : LOD->Mesh->SkinWeightProfiles)
3628     Объявляет — const FName ProfileName = SkinWeightProfile.Name;
3630     Объявляет — const FSkinWeightProfileInfo* ExistingProfile = SkeletalMesh->GetSkinWeightProfiles().FindByPredicate( [ProfileName](const FSkinWeightProfileInfo& P) { return P.Name == ProfileName; });
3633     Если (!ExistingProfile)
3635       Вызывает SkeletalMesh->AddSkinWeightProfile({ ProfileName, SkinWeightProfile.bDefaultProfile, SkinWeightProfile.DefaultProfileFromLODIndex })
3639   Если (LODResource.bStreamedDataInlined)
3642     Вызывает UnrealConversionUtils::CopyMutableVertexBuffers( LODResource, LOD->Mesh.Get(), SkeletalMesh->GetLODInfo(LODIndex)->bAllowCPUAccess)
3648     Объявляет — TArray<uint32> SurfaceIDs;
3649     Вызывает SurfaceIDs.SetNum(LOD->SurfaceCount)
3651     Цикл — for (int32 SurfaceIndex = 0; SurfaceIndex < LOD->SurfaceCount; ++SurfaceIndex)
3653       Записывает в SurfaceIDs[SurfaceIndex] значение LOD->Mesh->GetSurfaceId(SurfaceIndex)
3657     Объявляет — bool bMarkRenderStateDirty = false;
3658     Если (!UnrealConversionUtils::CopyMutableIndexBuffers(LODResource, LOD->Mesh.Get(), bMarkRenderStateDirty))
3661       Возвращает false
3665     Вызывает UnrealConversionUtils::CopyMutableSkinWeightProfilesBuffers( LODResource, *SkeletalMesh, LODIndex, LOD->Mesh.Get())
3671   Иначе
3674     Вызывает UnrealConversionUtils::InitVertexBuffersWithDummyData( LODResource, LOD->Mesh.Get(), SkeletalMesh->GetLODInfo(LODIndex)->bAllowCPUAccess)
3680     Вызывает UnrealConversionUtils::InitIndexBuffersWithDummyData(LODResource, LOD->Mesh.Get())
3683   Если (LODResource.StaticVertexBuffers.ColorVertexBuffer.GetNumVertices())
3685     Вызывает SkeletalMesh->SetHasVertexColors(true)
3689 Возвращает true
```

<a id="sym-517867"></a>

## BuildOrCopyRenderData::__anon146e3c231402

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 3631 · function

```
BuildOrCopyRenderData::__anon146e3c231402(const FSkinWeightProfileInfo& P)
```

Лямбда AST · строки 3631–3631

```
3631 Захват лямбды — [ProfileName]
3631 Возвращает P.Name == ProfileName
```

<a id="sym-517868"></a>

## LoadAdditionalAssetsAndData

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 3693 · function

```
UE::Tasks::FTask LoadAdditionalAssetsAndData(const TSharedRef<FUpdateContextPrivate> & Context)
```

AST · строки 3693–3745

```
3695 Вызывает MUTABLE_CPUPROFILER_SCOPE(UCustomizableInstancePrivate::LoadAdditionalAssetsAndDataAsync)
3697 Объявляет — UCustomizableObjectInstance* Instance = Context->Instance.Get();
3698 Объявляет — UCustomizableObject* CustomizableObject = Context->Object.Get();
3700 Вызывает check(Instance)
3701 Вызывает check(CustomizableObject)
3703 Объявляет — UCustomizableInstancePrivate* InstancePrivate = Instance->GetPrivate();
3704 Объявляет — const UModelResources& ModelResources = CustomizableObject->GetPrivate()->GetModelResourcesChecked();
3706 Объявляет — TArray<FSoftObjectPath> AssetsToStream;
3708 Вызывает InstancePrivate->AnimBpPhysicsAssets.Reset()
3710 Вызывает Context->PassthroughObjectLoader->Load(ModelResources.PassthroughObjects, AssetsToStream)
3712 Объявляет — TArray<UE::Tasks::FTask, TInlineAllocator<2>> Prerequisites;
3714 Если (AssetsToStream.Num() > 0)
3716   Ветка препроцессора — #if WITH_EDITOR
3720     Вызывает FSlateThrottleManager::Get().DisableThrottle(true)
3724   Объявляет — UE::Tasks::FTaskEvent Event(TEXT("AssetsStreamed"));
3726   Объявляет — UCustomizableObjectSystemPrivate* PrivateSystem = UCustomizableObjectSystem::GetInstance()->GetPrivate();
3727   Объявляет — TSharedPtr<FStreamableHandle> Handle = PrivateSystem->StreamableManager->RequestAsyncLoad( AssetsToStream, FStreamableDelegate::CreateStatic(&AdditionalAssetsAsyncLoaded, Context, Event), CVarMutableHighPriorityLoading.GetValueOnAnyThread() ? FStreamableManager::AsyncLoadHighPriority : FStreamableManager::DefaultAsyncLoadPriority);
3732   Если (Handle)
3734     Вызывает Prerequisites.Add(Event)
3736   Иначе
3738     Вызывает Event.Trigger()
3742 Возвращает UE::Tasks::Launch(TEXT("CaptureContext"), [Context]() {}, // Keep a reference to make sure allocated memory is always alive. TODO Probably not necessary since AdditionalAssetsAsyncLoaded already captures Context. Prerequisites, UE::Tasks::ETaskPriority::Inherit)
```

<a id="sym-517869"></a>

## LoadAdditionalAssetsAndData::__anon146e3c231502

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 3742 · function

```
LoadAdditionalAssetsAndData::__anon146e3c231502()
```

Лямбда AST · строки 3742–3742

```
3742 Захват лямбды — [Context]
3742 Пустое тело функции.
```

<a id="sym-517870"></a>

## UCustomizableInstancePrivate::GetDescriptor

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 3748 · function

```
FCustomizableObjectInstanceDescriptor & UCustomizableInstancePrivate::GetDescriptor() const
```

Границы Ctags · строки 3748–3751

```
3750 Возвращает GetPublic()->Descriptor
```

<a id="sym-517871"></a>

## UCustomizableObjectInstance::GetSkeletalMeshComponentOverrideMaterials

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 3754 · function

```
TArray<UMaterialInterface * > UCustomizableObjectInstance::GetSkeletalMeshComponentOverrideMaterials(const FName & ComponentName) const
```

AST · строки 3754–3770

```
3756 Объявляет — FCustomizableInstanceComponentData* ComponentData = PrivateData->GetComponentData(ComponentName);
3757 Если (!ComponentData)
3759   Возвращает {}
3762 Объявляет — TArray<UMaterialInterface*> Result;
3764 Перебор — for (const TObjectPtr<UMaterialInterface>& OverrideMaterial : ComponentData->OverrideMaterials)
3766   Вызывает Result.Add(OverrideMaterial)
3769 Возвращает Result
```

<a id="sym-517872"></a>

## AdditionalAssetsAsyncLoaded

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 3773 · function

```
void AdditionalAssetsAsyncLoaded(const TSharedRef<FUpdateContextPrivate> Context,UE::Tasks::FTaskEvent Event)
```

AST с фрагментами · строки 3773–3800

```
3775 Вызывает MUTABLE_CPUPROFILER_SCOPE(UCustomizableInstancePrivate::AdditionalAssetsAsyncLoaded)
3777 Вызывает check(IsInGameThread())
3779 Операция — ON_SCOPE_EXIT { Event.Trigger(); }
3784 Объявляет — UCustomizableObject* CustomizableObject = Context->Object.Get();
3785 Если (!IsValid(CustomizableObject))
3787   Записывает в Context->bIsUpdateAborted значение true
3788   Завершает вызов без значения
3791 Объявляет — UModelResources& ModelResources = *CustomizableObject->GetPrivate()->GetModelResources();
3793 Вызывает Context->PassthroughObjectLoader->Resolve(ModelResources.PassthroughObjects)
3795 Ветка препроцессора — #if WITH_EDITOR
3798   Вызывает FSlateThrottleManager::Get().DisableThrottle(false)
```

<a id="sym-517873"></a>

## ReuseTexture

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 3803 · function

```
void ReuseTexture(UTexture2D * Texture,TUniquePtr<FTexturePlatformData> PlatformData)
```

AST · строки 3803–3859

```
3805 Объявляет — int32 NumMips = PlatformData->Mips.Num();
3807 Объявляет — TSharedPtr<FTexturePlatformData> SharedPlatformData = MakeShareable(PlatformData.Release());
3809 Цикл — for (int32 MipIndex = 0; MipIndex < NumMips; ++MipIndex)
3811   Объявляет — FTexture2DMipMap& Mip = SharedPlatformData->Mips[MipIndex];
3813   Если (Mip.BulkData.GetElementCount() > 0)
3815     Объявляет — FUpdateTextureRegion2D Region;
3817     Записывает в Region.DestX значение 0
3818     Записывает в Region.DestY значение 0
3819     Записывает в Region.SrcX значение 0
3820     Записывает в Region.SrcY значение 0
3821     Записывает в Region.Width значение Mip.SizeX
3822     Записывает в Region.Height значение Mip.SizeY
3824     Вызывает check(int32(Region.Width) <= Texture->GetSizeX())
3825     Вызывает check(int32(Region.Height) <= Texture->GetSizeY())
3827     Объявляет — uint32 SrcPitch = Mip.SizeX * sizeof(uint8) * 4;
3829     Объявляет — FTexture2DResource* Texture2DResource = static_cast<FTexture2DResource*>(Texture->GetResource());
3830     Если (Texture2DResource)
3832       Вызывает ENQUEUE_RENDER_COMMAND(UpdateTextureRegionsMutable)( [MipIndex, NumMips, Region, SrcPitch, Texture2DResource, SharedPlatformData](FRHICommandList& CmdList) { FTexture2DMipMap& Mip = SharedPlatformData->Mips[MipIndex]; const FByteBulkData* BulkData = &Mip.BulkData; check(NumMips >= Texture2DResource->GetCurrentMipCount()); int32 MipDifference = NumMips - Texture2DResource->GetCurrentMipCount(); check(MipDifference >= 0); int32 CurrentFirstMip = Texture2DResource->GetCurrentFirstMip(); uint8* SrcData = (uint8*)BulkData->LockReadOnly(); if (MipIndex >= CurrentFirstMip + MipDifference) { CmdList.UpdateTexture2D( Texture2DResource->GetTexture2DRHI(), MipIndex - CurrentFirstMip - MipDifference, Region, SrcPitch, SrcData); } BulkData->Unlock(); })
```

<a id="sym-517874"></a>

## ReuseTexture::__anon146e3c231602

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 3834 · function

```
ReuseTexture::__anon146e3c231602(FRHICommandList& CmdList)
```

Лямбда AST · строки 3834–3855

```
3833 Захват лямбды — [MipIndex, NumMips, Region, SrcPitch, Texture2DResource, SharedPlatformData]
3835 Объявляет — FTexture2DMipMap& Mip = SharedPlatformData->Mips[MipIndex];
3836 Объявляет — const FByteBulkData* BulkData = &Mip.BulkData;
3838 Вызывает check(NumMips >= Texture2DResource->GetCurrentMipCount())
3839 Объявляет — int32 MipDifference = NumMips - Texture2DResource->GetCurrentMipCount();
3840 Вызывает check(MipDifference >= 0)
3841 Объявляет — int32 CurrentFirstMip = Texture2DResource->GetCurrentFirstMip();
3842 Объявляет — uint8* SrcData = (uint8*)BulkData->LockReadOnly();
3844 Если (MipIndex >= CurrentFirstMip + MipDifference)
3846   Вызывает CmdList.UpdateTexture2D( Texture2DResource->GetTexture2DRHI(), MipIndex - CurrentFirstMip - MipDifference, Region, SrcPitch, SrcData)
3854 Вызывает BulkData->Unlock()
```

<a id="sym-517875"></a>

## TextureName

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 3863 · function

```
FName TextureName(const FInstanceUpdateData::FImage & Image,bool bBake)
```

AST · строки 3863–3881

```
3865 Объявляет — FString MutableTextureName;
3867 Объявляет — const uint32 MutableImageHash = UE::Mutable::Private::GetTypeHashPersistent(Image.ImageID);
3868 Записывает в MutableTextureName значение FString::Printf(TEXT("T_%s_h%u"), *Image.ParameterName.ToString(), MutableImageHash)
3869 Вызывает MutableTextureName.ReplaceInline(TEXT(" "), TEXT("_"))
3871 Ветка препроцессора — #if WITH_EDITOR
3872   Если (bBake)
3875     Записывает в MutableTextureName значение FBakingConfiguration::BakedResourcePrefix + MutableTextureName
3880 Возвращает MakeUniqueObjectName(GetTransientPackage(), UTexture2D::StaticClass(), *MutableTextureName)
```

<a id="sym-517876"></a>

## BuildTexture

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 3883 · function

```
UTexture * BuildTexture(const TSharedRef<FUpdateContextPrivate> & Context,const int32 ImageInex,bool bCanReuseTexture)
```

AST · строки 3883–4076

```
3885 Объявляет — const TSharedRef<const FInstanceUpdateData::FImage>& Image = Context->InstanceUpdateData.Images[ImageInex];
3887 Объявляет — const FTextureCache::FId TextureCacheKey(Image->ImageID, Context->MipsToSkip, Context->bBake);
3889 Объявляет — TStrongObjectPtr<UTexture>* CachedTexture = Context->TextureUpdateCache.Find(TextureCacheKey);
3890 Если (CachedTexture)
3892   Возвращает CachedTexture->Get()
3895 Если (Image->Image && Image->Image->PassthroughObject)
3897   Объявляет — UTexture* Texture = Image->Image->PassthroughObject.Get();
3899   Если (Texture)
3901     Вызывает Context->Instance->GetPrivate()->Textures.AddUnique(Texture)
3904   Возвращает Texture
3907 Объявляет — const UModelResources& ModelResources = *Context->Object->GetPrivate()->GetModelResources();
3910 Объявляет — FTextureCache& TextureCache = Context->Object->GetPrivate()->TextureCache;
3912 Объявляет — FString CurrentState = Context->Instance->GetCurrentState();
3913 Объявляет — bool bNeverStream = Context->bNeverStreamMips;
3915 Вызывает check((bNeverStream && Context->MipsToSkip == 0) || (!bNeverStream && Context->MipsToSkip >= 0))
3918 Объявляет — UE::Mutable::Private::TManagedPtr<const UE::Mutable::Private::FImage> MutableImage = Image->Image;
3920 Объявляет — UTexture2D* Texture = nullptr;
3922 Объявляет — TMap<FTextureReuseCacheKey, TStrongObjectPtr<UTexture2D>>& LastTextureReuseCache = Context->Instance->GetPrivate()->LastTextureReuseCache;
3923 Объявляет — TMap<FTextureReuseCacheKey, TStrongObjectPtr<UTexture2D>>& CurrentTextureReuseCache = Context->Instance->GetPrivate()->CurrentTextureReuseCache;
3925 Объявляет — const FTextureReuseCacheKey TextureReuseCacheKey(Image->ImageID.GetKey()->Address);
3928 Если (!MutableImage)
3930   Если (Context->bUseCaches)
3932     Записывает в bCanReuseTexture значение false
3934     Объявляет — const TStrongObjectPtr<UTexture2D> FoundTexture = TextureCache.Get(TextureCacheKey);
3935     Записывает в Texture значение FoundTexture.Get()
3936     Вызывает check(Texture)
3939 Иначе
3942   Объявляет — int32 ImageKey = Image->ImagePropertiesIndex;
3943   Вызывает check (ImageKey >= 0 && ImageKey < ModelResources.ImageProperties.Num())
3945   Объявляет — const FMutableModelImageProperties& Props = ModelResources.ImageProperties[ImageKey];
3947   Объявляет — UTexture2D* ReusedTexture = nullptr;
3948   Если (Context->bUseCaches && Context->bUseResueTextureCache && bCanReuseTexture)
3950     Если (TStrongObjectPtr<UTexture2D>* ReuseTexture = LastTextureReuseCache.Find(TextureReuseCacheKey))
3952       Записывает в ReusedTexture значение ReuseTexture->Get()
3953       Вызывает LastTextureReuseCache.Remove(TextureReuseCacheKey)
3957   Если (ReusedTexture)
3962     Объявляет — EPixelFormat PixelFormat = ReusedTexture->GetPixelFormat();
3963     Если (PixelFormat == EPixelFormat::PF_R8G8B8A8)
3965       Записывает в Texture значение ReusedTexture
3967     Иначе
3969       Записывает в ReusedTexture значение nullptr
3971       Объявляет — const FName Name = TextureName(Image.Get(), Context->bBake);
3972       Записывает в Texture значение CreateTexture(Name)
3973       Ветка препроцессора — #if WITH_EDITOR
3974         Вызывает UE_LOGF(LogMutable, Warning, "Tried to reuse an uncompressed texture with name %ls. Make sure the selected Mutable state disables texture compression/streaming, that one of the state's runtime parameters affects the texture and that the CO is compiled with max. optimization settings.", *Texture->GetName())
3980   Иначе
3982     Объявляет — const FName Name = TextureName(Image.Get(), Context->bBake);
3983     Записывает в Texture значение CreateTexture(Name)
3986   Если (!Context->ImageToPlatformDataMap.Contains(Image->ImageID))
3988     Вызывает UE_LOGF(LogMutable, Error, "Required image [%ls] with ID [%ls] was not generated in the mutable thread, and it is not cached.", *Props.TextureParameterName, *Image->ImageID.ToString())
3992     Возвращает nullptr
3995   Вызывает SetTexturePropertiesFromMutableImageProps(Texture, Props, bNeverStream)
3997   Объявляет — TUniquePtr<FTexturePlatformData> PlatformData;
3998   Вызывает Context->ImageToPlatformDataMap.RemoveAndCopyValue(Image->ImageID, PlatformData)
4000   Если (ReusedTexture)
4002     Вызывает check(PlatformData->Mips.Num() == ReusedTexture->GetPlatformData()->Mips.Num())
4003     Вызывает check(PlatformData->Mips[0].SizeX == ReusedTexture->GetPlatformData()->Mips[0].SizeX)
4004     Вызывает check(PlatformData->Mips[0].SizeY == ReusedTexture->GetPlatformData()->Mips[0].SizeY)
4009     Вызывает ReuseTexture(ReusedTexture, MoveTemp(PlatformData))
4011   Иначе
4014     Вызывает Texture->SetPlatformData(PlatformData.Release())
4016     Вызывает MUTABLE_CPUPROFILER_SCOPE(UpdateResource)
4017     Ветка препроцессора — #if REQUIRES_SINGLEUSE_FLAG_FOR_RUNTIME_TEXTURES
4018       Цикл — for (int32 i = 0; i < Texture->GetPlatformData()->Mips.Num(); ++i)
4020         Объявляет — uint32 DataFlags = Texture->GetPlatformData()->Mips[i].BulkData.GetBulkDataFlags();
4021         Вызывает Texture->GetPlatformData()->Mips[i].BulkData.SetBulkDataFlags(DataFlags | BULKDATA_SingleUse)
4025     Если (bNeverStream)
4028       Цикл — for (int32 i = 0; i < Texture->GetPlatformData()->Mips.Num(); ++i)
4030         Вызывает Texture->GetPlatformData()->Mips[i].BulkData.ClearBulkDataFlags(BULKDATA_PayloadInSeparateFile)
4036     Объявляет — UMutableTextureMipDataProviderFactory* MutableMipDataProviderFactory = Cast<UMutableTextureMipDataProviderFactory>(Texture->GetAssetUserDataOfClass(UMutableTextureMipDataProviderFactory::StaticClass()));
4037     Если (!MutableMipDataProviderFactory)
4039       Записывает в MutableMipDataProviderFactory значение NewObject<UMutableTextureMipDataProviderFactory>()
4041       Если (MutableMipDataProviderFactory)
4043         Записывает в MutableMipDataProviderFactory->CustomizableObjectInstance значение Context->Instance.Get()
4044         Записывает в MutableMipDataProviderFactory->ImageRef.ImageID значение Image->ImageID
4045         Записывает в MutableMipDataProviderFactory->ImageRef.BaseMip значение uint8(Image->BaseMip)
4046         Записывает в MutableMipDataProviderFactory->ImageRef.ConstantImagesNeededToGenerate значение Image->ConstantImagesNeededToGenerate
4047         Записывает в MutableMipDataProviderFactory->UpdateContext значение Context->UpdateImageContext
4048         Вызывает Texture->AddAssetUserData(MutableMipDataProviderFactory)
4052     Вызывает Texture->UpdateResource()
4056 Если (Texture)
4058   Вызывает Context->Instance->GetPrivate()->Textures.Add(Texture)
4061 Если (Context->bUseCaches)
4063   Если (Context->bUseResueTextureCache && bCanReuseTexture)
4065     Вызывает CurrentTextureReuseCache.Add(TextureReuseCacheKey, TStrongObjectPtr(Texture))
4067   Иначе
4069     Вызывает TextureCache.Add(TextureCacheKey, Texture)
4073 Вызывает Context->TextureUpdateCache.Add(TextureCacheKey, TStrongObjectPtr(Texture))
4075 Возвращает Texture
```

<a id="sym-517877"></a>

## BuildMaterial

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 4086 · function

```
FBuildMaterialOut BuildMaterial(const TSharedRef<FUpdateContextPrivate> & Context,const int32 MaterialIndex,const bool bCanReuseMaterial)
```

AST · строки 4086–4241

```
4088 Объявляет — FBuildMaterialOut Out;
4090 Если (MaterialIndex == INDEX_NONE)
4092   Возвращает Out
4095 Объявляет — const TSharedRef<const FInstanceUpdateData::FMaterial>& Material = Context->InstanceUpdateData.Materials[MaterialIndex];
4097 Если (!Material->MaterialId)
4099   Записывает в Out.Material значение Material->Material->PassthroughObject.Get()
4100   Возвращает Out
4103 Объявляет — TStrongObjectPtr<UMaterialInterface>* CachedMaterial = Context->MaterialUpdateCache.Find(Material->MaterialId);
4104 Если (CachedMaterial)
4106   Записывает в Out.Material значение CachedMaterial->Get()
4108   Возвращает Out
4111 Если (!Material->Material->PassthroughObject.Get())
4113   Возвращает Out
4116 Объявляет — UMaterialInterface* MaterialTemplate = Material->Material->PassthroughObject.Get();
4118 Объявляет — TMap<FMaterialReuseCacheKey, TStrongObjectPtr<UMaterialInterface>>& LastMaterialReuseCache = Context->Instance->GetPrivate()->LastMaterialsReuseCache;
4119 Объявляет — TMap<FMaterialReuseCacheKey, TStrongObjectPtr<UMaterialInterface>>& CurrentMaterialReuseCache = Context->Instance->GetPrivate()->CurrentMaterialsReuseCache;
4121 Объявляет — const FMaterialReuseCacheKey MaterialReuseCacheKey(TStrongObjectPtr(MaterialTemplate), Material->MaterialId.GetKey()->Address);
4123 Объявляет — UMaterialInterface* MaterialInterface = nullptr;
4125 Если (Context->bUseCaches && bCanReuseMaterial)
4127   Если (const TStrongObjectPtr<UMaterialInterface>* ReuseMaterial = LastMaterialReuseCache.Find(MaterialReuseCacheKey))
4129     Записывает в MaterialInterface значение ReuseMaterial->Get()
4130     Вызывает LastMaterialReuseCache.Remove(MaterialReuseCacheKey)
4134 Объявляет — const bool bHasParameters = Material->Material->ColorParameters.Num() || Material->Material->ScalarParameters.Num() || Material->ImageCount;
4136 Если (!MaterialInterface && bHasParameters)
4139   Объявляет — FName Name = NAME_None;
4141   Если (Context->bBake)
4144     Объявляет — FString BakeName = FString::Printf(TEXT("%sMID_h%lu"), *FBakingConfiguration::BakedResourcePrefix, UE::Mutable::Private::GetTypeHashPersistent(Material->MaterialId));
4145     Записывает в Name значение MakeUniqueObjectName(GetTransientPackage(), UMaterialInstanceDynamic::StaticClass(), *BakeName)
4148   Записывает в MaterialInterface значение UMaterialInstanceDynamic::Create(MaterialTemplate, GetTransientPackage(), Name)
4151 Если (!MaterialInterface)
4153   Записывает в MaterialInterface значение MaterialTemplate
4156 Если (bHasParameters)
4158   Объявляет — UMaterialInstanceDynamic* MaterialInstance = CastChecked<UMaterialInstanceDynamic>(MaterialInterface);
4160   Перебор — for (const TTuple<UE::Mutable::Private::FParameterKey, UE::Math::TVector4<float>>& Parameter : Material->Material->ColorParameters)
4162     Если (Parameter.Key.LayerIndex == INDEX_NONE)
4164       Объявляет — FLinearColor Color = Parameter.Value;
4168       Если (FMath::IsNaN(Color.R))
4170         Объявляет — FMaterialParameterInfo ParameterInfo(Parameter.Key.ParameterName);
4171         Вызывает MaterialTemplate->GetVectorParameterValue(ParameterInfo, Color)
4174       Вызывает MaterialInstance->SetVectorParameterValue(Parameter.Key.ParameterName, Color)
4176     Иначе
4178       Объявляет — FMaterialParameterInfo ParameterInfo = FMaterialParameterInfo(Parameter.Key.ParameterName, EMaterialParameterAssociation::LayerParameter, Parameter.Key.LayerIndex);
4179       Вызывает MaterialInstance->SetVectorParameterValueByInfo(ParameterInfo, Parameter.Value)
4183   Перебор — for (const TTuple<UE::Mutable::Private::FParameterKey, float>& Parameter : Material->Material->ScalarParameters)
4185     Если (Parameter.Key.LayerIndex == INDEX_NONE)
4187       Вызывает MaterialInstance->SetScalarParameterValue(Parameter.Key.ParameterName, Parameter.Value)
4189     Иначе
4191       Объявляет — FMaterialParameterInfo ParameterInfo = FMaterialParameterInfo(Parameter.Key.ParameterName, EMaterialParameterAssociation::LayerParameter, Parameter.Key.LayerIndex);
4192       Вызывает MaterialInstance->SetScalarParameterValueByInfo(ParameterInfo, Parameter.Value)
4196   Цикл — for (int32 ImageIndex = 0; ImageIndex < Material->ImageCount; ++ImageIndex)
4198     Объявляет — const TSharedRef<const FInstanceUpdateData::FImage>& Image = Context->InstanceUpdateData.Images[Material->FirstImage + ImageIndex];
4200     Объявляет — UTexture* Texture = BuildTexture(Context, Material->FirstImage + ImageIndex, bCanReuseMaterial);
4202     Если (Image->MaterialLayer < 0)
4204       Вызывает MaterialInstance->SetTextureParameterValue(Image->ParameterName, Texture)
4206     Иначе
4208       Объявляет — FMaterialParameterInfo ParameterInfo = FMaterialParameterInfo(Image->ParameterName, EMaterialParameterAssociation::LayerParameter, Image->MaterialLayer);
4209       Вызывает MaterialInstance->SetTextureParameterValueByInfo(ParameterInfo, Texture)
4212     Если (!bDisableNotifyComponentsOfTextureUpdates)
4214       Записывает в Out.bNotifyPrimitiveUpdated значение true
4219 Если (MaterialInterface)
4221   Вызывает Context->Instance->GetPrivate()->Materials.AddUnique(MaterialInterface)
4224 Если (Context->bUseCaches)
4226   Если (bCanReuseMaterial)
4228     Вызывает CurrentMaterialReuseCache.Add(MaterialReuseCacheKey, TStrongObjectPtr(MaterialInterface))
4230   Иначе
4236 Вызывает Context->MaterialUpdateCache.Add(Material->MaterialId, TStrongObjectPtr(MaterialInterface))
4238 Записывает в Out.Material значение MaterialInterface
4240 Возвращает Out
```

<a id="sym-517878"></a>

## UCustomizableInstancePrivate::BuildResources

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 4244 · function

```
void UCustomizableInstancePrivate::BuildResources(const TSharedRef<FUpdateContextPrivate> & Context,UCustomizableObjectInstance * Public)
```

AST с фрагментами · строки 4244–4549

```
4246 Вызывает MUTABLE_CPUPROFILER_SCOPE(UCustomizableInstancePrivate::BuildResources)
4248 Объявляет — UCustomizableObject* CustomizableObject = Context->Object.Get();
4250 Объявляет — const UModelResources& ModelResources = *CustomizableObject->GetPrivate()->GetModelResources();
4253 Вызывает check(Context->LiveInstance)
4254 Объявляет — TSharedRef<FMutableUpdateImageContext> UpdateImageContext = MakeShared<FMutableUpdateImageContext>(Context->LiveInstance.ToSharedRef());
4255 Записывает в UpdateImageContext->System значение UCustomizableObjectSystem::GetInstance()->GetPrivate()->MutableSystem
4256 Записывает в UpdateImageContext->CustomizableObjectPathName значение CustomizableObject->GetPathName()
4257 Записывает в UpdateImageContext->InstancePathName значение Public->GetPathName()
4258 Записывает в UpdateImageContext->ModelStreamableBulkData значение CustomizableObject->GetPrivate()->GetModelStreamableBulkData()
4261 Если (FLogBenchmarkUtil::IsBenchmarkingReportingEnabled())
4263   Записывает в UpdateImageContext->CapturedDescriptor значение Context->GetCapturedDescriptor().ToString()
4264   Если (GWorld)
4266     Записывает в UpdateImageContext->bLevelBegunPlay значение GWorld->GetBegunPlay()
4270 Записывает в Context->UpdateImageContext значение UpdateImageContext
4272 Вызывает Materials.Empty()
4273 Вызывает Textures.Empty()
4275 Объявляет — const int32 NumComponents = Context->InstanceUpdateData.Components.Num();
4277 Объявляет — TArray<bool> RecreateRenderStateOnInstanceComponent;
4278 Вызывает RecreateRenderStateOnInstanceComponent.Init(false, NumComponents)
4280 Объявляет — TArray<bool> NotifyUpdateOnInstanceComponent;
4281 Вызывает NotifyUpdateOnInstanceComponent.Init(false, NumComponents)
4283 Цикл — for (int32 ComponentIndex = 0; ComponentIndex < NumComponents; ++ComponentIndex)
4285   Объявляет — const TSharedRef<const FInstanceUpdateData::FComponent>& Component = Context->InstanceUpdateData.Components[ComponentIndex];
4287   Если (!ModelResources.ComponentNamesPerObjectComponent.IsValidIndex(Component->Id))
4289     Переходит к следующей итерации — continue;
4291   Объявляет — const FName& ComponentName = ModelResources.ComponentNamesPerObjectComponent[Component->Id];
4293   Объявляет — TObjectPtr<USkeletalMesh> SkeletalMesh = SkeletalMeshes.Contains(ComponentName) ? SkeletalMeshes[ComponentName] : nullptr;
4294   Если (!SkeletalMesh)
4296     Переходит к следующей итерации — continue;
4299   Объявляет — const bool bUVChanged = Context->MeshChangedPerInstanceComponent[ComponentIndex];
4302   Объявляет — const bool bIsTransientMesh = SkeletalMesh->HasAllFlags(EObjectFlags::RF_Transient);
4305   Объявляет — const bool bUseOverrideMaterialsOnly = !bIsTransientMesh || (Context->bUseSkeletalMeshCache && SkeletalMesh->GetResourceForRendering()->IsInitialized());
4307   Объявляет — FCustomizableInstanceComponentData& ComponentData = GetComponentData(Component->Id);
4308   Вызывает ComponentData.OverrideMaterials.Reset()
4310   Объявляет — TArray<FSkeletalMaterial> SkeletalMaterials;
4313   Объявляет — TArray<int32> SurfaceIdToMaterialIndex;
4315   Вызывает MUTABLE_CPUPROFILER_SCOPE(BuildResources_LODLoop)
4317   Цикл — for (int32 LODIndex = Context->FirstLODAvailable[ComponentName]; LODIndex < Component->LODCount; LODIndex++)
4319     Объявляет — const TSharedRef<const FInstanceUpdateData::FLOD>& LOD = Context->InstanceUpdateData.LODs[Component->FirstLOD + LODIndex];
4321     Если (!bUseOverrideMaterialsOnly && LODIndex < SkeletalMesh->GetLODNum())
4323       Вызывает SkeletalMesh->GetLODInfo(LODIndex)->LODMaterialMap.Reset()
4327     Объявляет — const FMutableRefSkeletalMeshData* RefSkeletalMeshData = nullptr;
4328     Если (ModelResources.ReferenceSkeletalMeshesData.IsValidIndex(Component->Id))
4330       Записывает в RefSkeletalMeshData значение &ModelResources.ReferenceSkeletalMeshesData[Component->Id]
4333     Цикл — for (int32 SurfaceIndex = 0; SurfaceIndex < LOD->SurfaceCount; ++SurfaceIndex)
4335       Объявляет — const TSharedRef<const FInstanceUpdateData::FSurface>& Surface = Context->InstanceUpdateData.Surfaces[LOD->FirstSurface + SurfaceIndex];
4338       Если (const int32 MaterialIndex = SurfaceIdToMaterialIndex.Find(Surface->SurfaceId); MaterialIndex != INDEX_NONE)
4340         Если (!bUseOverrideMaterialsOnly)
4342           Объявляет — const int32 LODMaterialIndex = SkeletalMesh->GetLODInfo(LODIndex)->LODMaterialMap.Add(MaterialIndex);
4343           Записывает в SkeletalMesh->GetResourceForRendering()->LODRenderData[LODIndex].RenderSections[SurfaceIndex].MaterialIndex значение LODMaterialIndex
4346         Переходит к следующей итерации — continue;
4350       Вызывает SurfaceIdToMaterialIndex.Add(Surface->SurfaceId)
4353       Объявляет — const int32 MaterialSlotIndex = SkeletalMaterials.Num();
4354       Объявляет — FSkeletalMaterial& MaterialSlot = SkeletalMaterials.AddDefaulted_GetRef();
4356       Записывает в MaterialSlot.MaterialSlotName значение Surface->MaterialSlotName
4358       Ветка препроцессора — #if WITH_EDITOR
4360         Записывает в MaterialSlot.ImportedMaterialSlotName значение FName(FString::Printf(TEXT("%s%i"), *MaterialSlot.MaterialSlotName.ToString(), MaterialSlotIndex))
4363       Если (RefSkeletalMeshData)
4365         Вызывает SetMeshUVChannelDensity(MaterialSlot.UVChannelData, RefSkeletalMeshData->Settings.DefaultUVChannelDensity)
4368       Если (!bUseOverrideMaterialsOnly)
4370         Если (SkeletalMesh->GetResourceForRendering()->LODRenderData.IsValidIndex(LODIndex) && SkeletalMesh->GetResourceForRendering()->LODRenderData[LODIndex].RenderSections.IsValidIndex(SurfaceIndex))
4373           Объявляет — const int32 LODMaterialIndex = SkeletalMesh->GetLODInfo(LODIndex)->LODMaterialMap.Add(MaterialSlotIndex);
4374           Записывает в SkeletalMesh->GetResourceForRendering()->LODRenderData[LODIndex].RenderSections[SurfaceIndex].MaterialIndex значение LODMaterialIndex
4376         Иначе
4378           Вызывает ensure(false)
4382       Объявляет — FBuildMaterialOut Out = BuildMaterial(Context, Surface->MaterialIndex, !bUVChanged);
4384       Если (!Out.Material)
4386         Записывает в Out.Material значение UMaterial::GetDefaultMaterial(MD_Surface)
4389       Записывает в MaterialSlot.MaterialInterface значение Out.Material
4390       Вызывает ComponentData.OverrideMaterials.Add(Out.Material)
4391       Записывает в NotifyUpdateOnInstanceComponent[ComponentIndex] значение Out.bNotifyPrimitiveUpdated
4395   Если (!bUseOverrideMaterialsOnly)
4398     Обновляет RecreateRenderStateOnInstanceComponent[ComponentIndex] операцией |= с SkeletalMesh->GetResourceForRendering()->IsInitialized() && SkeletalMesh->GetMaterials() != SkeletalMaterials
4400     Вызывает SkeletalMesh->SetMaterials(SkeletalMaterials)
4402     Ветка препроцессора — #if WITH_EDITOR
4403       Если (GEditor && RecreateRenderStateOnInstanceComponent[ComponentIndex])
4406         Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->CloseAllEditorsForAsset(SkeletalMesh)
4416   Записывает в ComponentData.OverlayMaterial значение nullptr
4417   Если (Component->OverlayMaterialIndex != INDEX_NONE)
4419     Объявляет — const FBuildMaterialOut Out = BuildMaterial(Context, Component->OverlayMaterialIndex, !bUVChanged);
4420     Записывает в ComponentData.OverlayMaterial значение Out.Material
4422     Записывает в NotifyUpdateOnInstanceComponent[ComponentIndex] значение Out.bNotifyPrimitiveUpdated
4425   Если (!bUseOverrideMaterialsOnly)
4427     Обновляет RecreateRenderStateOnInstanceComponent[ComponentIndex] операцией |= с SkeletalMesh->GetOverlayMaterial() != ComponentData.OverlayMaterial
4428     Вызывает SkeletalMesh->SetOverlayMaterial(ComponentData.OverlayMaterial)
4433   Вызывает ComponentData.OverlayMaterials.Reset()
4434   Цикл — for (int32 OverlayMaterialIndex = 0; OverlayMaterialIndex < Component->OverlayMaterialCount; ++OverlayMaterialIndex)
4436     Объявляет — const FInstanceUpdateData::FOverlayMaterial& OverlayMaterial = Context->InstanceUpdateData.OverlayMaterials[Component->FirstOverlayMaterial + OverlayMaterialIndex];
4438     Объявляет — const int32 SlotIndex = SkeletalMesh->GetMaterials().IndexOfByPredicate([&OverlayMaterial](const FSkeletalMaterial& Material) { return Material.MaterialSlotName == OverlayMaterial.SlotName; });
4443     Если (SlotIndex != INDEX_NONE)
4445       Объявляет — const FBuildMaterialOut NewMaterial = BuildMaterial(Context, OverlayMaterial.MaterialIndex, !bUVChanged);
4447       Если (!ComponentData.OverlayMaterials.IsValidIndex(SlotIndex))
4449         Вызывает ComponentData.OverlayMaterials.SetNum(SlotIndex + 1)
4452       Записывает в ComponentData.OverlayMaterials[SlotIndex] значение NewMaterial.Material
4454       Записывает в NotifyUpdateOnInstanceComponent[ComponentIndex] значение NewMaterial.bNotifyPrimitiveUpdated
4459   Цикл — for (int32 MaterialIndex = 0; MaterialIndex < Component->OverrideMaterialCount; ++MaterialIndex)
4461     Объявляет — const FInstanceUpdateData::FOverrideMaterial& OverrideMaterial = Context->InstanceUpdateData.OverrideMaterials[Component->FirstOverrideMaterial + MaterialIndex];
4463     Объявляет — const int32 SlotIndex = SkeletalMesh->GetMaterials().IndexOfByPredicate([&OverrideMaterial](const FSkeletalMaterial& Material) { return Material.MaterialSlotName == OverrideMaterial.SlotName; });
4468     Если (SlotIndex != INDEX_NONE)
4470       Объявляет — const FBuildMaterialOut Out = BuildMaterial(Context, OverrideMaterial.MaterialIndex, !bUVChanged);
4472       Если (!ComponentData.OverrideMaterials.IsValidIndex(SlotIndex))
4474         Вызывает ComponentData.OverrideMaterials.SetNum(SlotIndex + 1)
4477       Записывает в ComponentData.OverrideMaterials[SlotIndex] значение Out.Material
4479       Записывает в NotifyUpdateOnInstanceComponent[ComponentIndex] значение Out.bNotifyPrimitiveUpdated
4487 Если (RecreateRenderStateOnInstanceComponent.Find(true) != INDEX_NONE || NotifyUpdateOnInstanceComponent.Find(true) != INDEX_NONE)
4489   Вызывает MUTABLE_CPUPROFILER_SCOPE(BuildResources_RecreateRenderState)
4491   Перебор — for (UCustomizableObjectInstanceUsage* CustomizableObjectInstanceUsage : InstanceUsages)
4493     Ветка препроцессора — #if WITH_EDITOR
4494       Если (CustomizableObjectInstanceUsage->GetPrivate()->bIsNetModeDedicatedServer)
4496         Переходит к следующей итерации — continue;
4500     Объявляет — const FName& ComponentName = CustomizableObjectInstanceUsage->GetComponentName();
4501     Объявляет — FCustomizableInstanceComponentData* ComponentData = GetComponentData(ComponentName);
4502     Если (!ComponentData)
4504       Переходит к следующей итерации — continue;
4507     Объявляет — int32 ComponentIndex = -1;
4508     Цикл — for (int32 CurrentInstanceIndex = 0; CurrentInstanceIndex<Context->InstanceUpdateData.Components.Num(); ++CurrentInstanceIndex)
4510       Если (Context->InstanceUpdateData.Components[CurrentInstanceIndex]->Id == ComponentData->ComponentId)
4512         Записывает в ComponentIndex значение CurrentInstanceIndex
4513         Выходит из ближайшего цикла или switch — break;
4517     Объявляет — bool bDoRecreateRenderStateOnComponent = RecreateRenderStateOnInstanceComponent.IsValidIndex(ComponentIndex) && RecreateRenderStateOnInstanceComponent[ComponentIndex];
4518     Объявляет — bool bDoNotifyUpdateOnComponent = NotifyUpdateOnInstanceComponent.IsValidIndex(ComponentIndex) && NotifyUpdateOnInstanceComponent[ComponentIndex];
4520     Если (!bDoRecreateRenderStateOnComponent && !bDoNotifyUpdateOnComponent)
4522       Переходит к следующей итерации — continue;
4525     Объявляет — USkeletalMeshComponent* AttachedParent = CustomizableObjectInstanceUsage->GetAttachParent();
4526     Объявляет — TObjectPtr<USkeletalMesh>* SkeletalMesh = SkeletalMeshes.Find(ComponentName);
4527     Если (!AttachedParent || (SkeletalMesh && AttachedParent->GetSkeletalMeshAsset() != *SkeletalMesh))
4529       Переходит к следующей итерации — continue;
4532     Если (bDoRecreateRenderStateOnComponent)
4534       Вызывает AttachedParent->RecreateRenderState_Concurrent()
4536     Иначе
4536       Если (bDoNotifyUpdateOnComponent)
4538         Вызывает IStreamingManager::Get().NotifyPrimitiveUpdated(AttachedParent)
4544 Вызывает MUTABLE_CPUPROFILER_SCOPE(BuildResources_Exchange)
4546 Записывает в Context->Instance->GetPrivate()->LastMaterialsReuseCache значение MoveTemp(Context->Instance->GetPrivate()->CurrentMaterialsReuseCache)
4547 Записывает в Context->Instance->GetPrivate()->LastTextureReuseCache значение MoveTemp(Context->Instance->GetPrivate()->CurrentTextureReuseCache)
```

<a id="sym-517879"></a>

## UCustomizableInstancePrivate::BuildResources::__anon146e3c231702

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 4439 · function

```
UCustomizableInstancePrivate::BuildResources::__anon146e3c231702(const FSkeletalMaterial& Material)
```

Лямбда AST · строки 4439–4441

```
4438 Захват лямбды — [&OverlayMaterial]
4440 Возвращает Material.MaterialSlotName == OverlayMaterial.SlotName
```

<a id="sym-517880"></a>

## UCustomizableInstancePrivate::BuildResources::__anon146e3c231802

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 4464 · function

```
UCustomizableInstancePrivate::BuildResources::__anon146e3c231802(const FSkeletalMaterial& Material)
```

Лямбда AST · строки 4464–4466

```
4463 Захват лямбды — [&OverrideMaterial]
4465 Возвращает Material.MaterialSlotName == OverrideMaterial.SlotName
```

<a id="sym-517881"></a>

## UCustomizableObjectInstance::SetReplacePhysicsAssets

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 4552 · function

```
void UCustomizableObjectInstance::SetReplacePhysicsAssets(bool bReplaceEnabled)
```

AST · строки 4552–4555

```
4554 Операция — bReplaceEnabled ? GetPrivate()->SetCOInstanceFlags(ReplacePhysicsAssets) : GetPrivate()->ClearCOInstanceFlags(ReplacePhysicsAssets)
```

<a id="sym-517882"></a>

## UCustomizableObjectInstance::SetKeepOwnershipOfGeneratedResources

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 4558 · function

```
void UCustomizableObjectInstance::SetKeepOwnershipOfGeneratedResources(bool bEnabled)
```

AST · строки 4558–4561

```
4560 Записывает в GetPrivate()->bKeepOwnershipOfGeneratedResources значение bEnabled
```

<a id="sym-517883"></a>

## UCustomizableObjectInstance::Bake

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 4565 · function

```
void UCustomizableObjectInstance::Bake(const FBakingConfiguration & InBakingConfiguration)
```

AST · строки 4565–4583

```
4567 Если (ICustomizableObjectEditorModule* Module = ICustomizableObjectEditorModule::Get())
4569   Вызывает Module->BakeCustomizableObjectInstance(this, InBakingConfiguration)
4571 Иначе
4574   Вызывает UE_LOGF(LogMutable, Error, "The module \" ICustomizableObjectEditorModule \" could not be loaded and therefore the baking operation could not be started.")
4575   Если (InBakingConfiguration.OnBakeOperationCompletedCallback.IsBound())
4577     Объявляет — FCustomizableObjectInstanceBakeOutput Output;
4578     Записывает в Output.bWasBakeSuccessful значение false
4579     Вызывает Output.SavedPackages.Empty()
4580     Вызывает InBakingConfiguration.OnBakeOperationCompletedCallback.Execute(Output)
```

<a id="sym-517884"></a>

## UCustomizableObjectInstance::GetComponentMeshSkeletalMesh

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 4587 · function

```
USkeletalMesh * UCustomizableObjectInstance::GetComponentMeshSkeletalMesh(const FName & ComponentName) const
```

AST · строки 4587–4591

```
4589 Объявляет — TObjectPtr<USkeletalMesh>* Result = GetPrivate()->SkeletalMeshes.Find(ComponentName);
4590 Возвращает Result ? *Result : nullptr
```

<a id="sym-517885"></a>

## UCustomizableObjectInstance::GetSkeletalMeshComponentSkeletalMesh

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 4594 · function

```
USkeletalMesh * UCustomizableObjectInstance::GetSkeletalMeshComponentSkeletalMesh(const FName & ComponentName) const
```

Возвращает результат GetComponentMeshSkeletalMesh с аргументами ComponentName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4594–4597

```
4596 Возвращает GetComponentMeshSkeletalMesh(ComponentName)
```

<a id="sym-517886"></a>

## UCustomizableObjectInstance::HasAnySkeletalMesh

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 4600 · function

```
bool UCustomizableObjectInstance::HasAnySkeletalMesh() const
```

AST · строки 4600–4603

```
4602 Возвращает !GetPrivate()->SkeletalMeshes.IsEmpty()
```

<a id="sym-517887"></a>

## UCustomizableObjectInstance::HasAnyParameters

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 4606 · function

```
bool UCustomizableObjectInstance::HasAnyParameters() const
```

Возвращает результат Descriptor.HasAnyParameters без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4606–4609

```
4608 Возвращает Descriptor.HasAnyParameters()
```

<a id="sym-517888"></a>

## UCustomizableObjectInstance::GetComponentNames

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 4612 · function

```
TArray<FName> UCustomizableObjectInstance::GetComponentNames() const
```

AST · строки 4612–4628

```
4614 Объявляет — TArray<FName> GeneratedComponents;
4619 Перебор — for ( const TPair<FName, TObjectPtr<USkeletalMesh>>& Entry : GetPrivate()->SkeletalMeshes )
4621   Если (Entry.Value)
4623     Вызывает GeneratedComponents.Add(Entry.Key)
4627 Возвращает GeneratedComponents
```

<a id="sym-517889"></a>

## UCustomizableObjectInstance::GetAnimBP

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 4631 · function

```
TSubclassOf<UAnimInstance> UCustomizableObjectInstance::GetAnimBP(FName ComponentName,const FName & SlotName) const
```

AST · строки 4631–4656

```
4633 Объявляет — TObjectPtr<USkeletalMesh>* SkeletalMesh = GetPrivate()->SkeletalMeshes.Find(ComponentName);
4634 Если (!SkeletalMesh)
4636   Возвращает nullptr
4639 Объявляет — UCustomizableObjectInstanceUserData* AssetUserData = Cast<UCustomizableObjectInstanceUserData>((*SkeletalMesh)->GetAssetUserDataOfClass(UCustomizableObjectInstanceUserData::StaticClass()));
4640 Если (!AssetUserData)
4642   Возвращает nullptr
4645 Объявляет — FCustomizableObjectAnimationSlot* Slot = AssetUserData->AnimationSlots.FindByPredicate([&](const FCustomizableObjectAnimationSlot& Element) { return Element.Name == SlotName; });
4650 Если (!Slot)
4652   Возвращает nullptr
4655 Возвращает Slot->AnimInstance.Get()
```

<a id="sym-517890"></a>

## UCustomizableObjectInstance::GetAnimBP::__anon146e3c231902

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 4646 · function

```
UCustomizableObjectInstance::GetAnimBP::__anon146e3c231902(const FCustomizableObjectAnimationSlot& Element)
```

Лямбда AST · строки 4646–4648

```
4645 Захват лямбды — [&]
4647 Возвращает Element.Name == SlotName
```

<a id="sym-517891"></a>

## UCustomizableObjectInstance::GetAnimationGameplayTags

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 4659 · function

```
FGameplayTagContainer UCustomizableObjectInstance::GetAnimationGameplayTags() const
```

AST · строки 4659–4672

```
4661 Объявляет — FGameplayTagContainer Container;
4663 Перебор — for (const TTuple<FName, TObjectPtr<USkeletalMesh>>& Pair : GetPrivate()->SkeletalMeshes)
4665   Если (UCustomizableObjectInstanceUserData* AssetUserData = Cast<UCustomizableObjectInstanceUserData>(Pair.Value->GetAssetUserDataOfClass(UCustomizableObjectInstanceUserData::StaticClass())))
4667     Вызывает Container.AppendTags(AssetUserData->AnimationGameplayTag)
4671 Возвращает Container
```

<a id="sym-517892"></a>

## UE::Mutable::Private::InternalForEachAnimInstance

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 4677 · function

```
void UE::Mutable::Private::InternalForEachAnimInstance(UCustomizableInstancePrivate * Private,FName ComponentName,DELEGATE Delegate)
```

AST · строки 4677–4728

```
4680 Объявляет — bool bAnyErrors = false;
4682 Если (!Delegate.IsBound())
4684   Объявляет — FString ErrorMsg = FString::Printf(TEXT("Attempting to iterate over AnimInstances with an unbound delegate for component [%s]."), *ComponentName.ToString());
4685   Вызывает UE_LOGF(LogMutable, Warning, "%ls", *ErrorMsg)
4686   Ветка препроцессора — #if WITH_EDITOR
4687     Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
4688     Вызывает MessageLogModule.RegisterLogListing(FName("Mutable"), FText::FromString(FString("Mutable")))
4689     Объявляет — FMessageLog MessageLog("Mutable");
4691     Вызывает MessageLog.Notify(FText::FromString(ErrorMsg), EMessageSeverity::Warning, true)
4693   Записывает в bAnyErrors значение true
4696 Если (bAnyErrors)
4698   Завершает вызов без значения
4701 Объявляет — const TObjectPtr<USkeletalMesh>* SkeletalMesh = Private->SkeletalMeshes.Find(ComponentName);
4702 Если (!SkeletalMesh)
4704   Завершает вызов без значения
4707 Объявляет — UCustomizableObjectInstanceUserData* AssetUserData = Cast<UCustomizableObjectInstanceUserData>((*SkeletalMesh)->GetAssetUserDataOfClass(UCustomizableObjectInstanceUserData::StaticClass()));
4708 Если (!AssetUserData)
4710   Завершает вызов без значения
4713 Перебор — for (const FCustomizableObjectAnimationSlot& Slot : AssetUserData->AnimationSlots)
4715   Объявляет — const TSoftClassPtr<UAnimInstance>& AnimBP = Slot.AnimInstance;
4718   Если (!AnimBP.IsNull())
4721     Объявляет — const TSubclassOf<UAnimInstance> LiveAnimBP = Private::LoadClass(AnimBP);
4722     Если (LiveAnimBP)
4724       Вызывает Delegate.Execute(Slot.Name, LiveAnimBP)
```

<a id="sym-517893"></a>

## UCustomizableObjectInstance::ForEachComponentAnimInstance

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 4732 · function

```
void UCustomizableObjectInstance::ForEachComponentAnimInstance(FName ComponentName,FEachComponentAnimInstanceClassDelegate Delegate) const
```

AST · строки 4732–4735

```
4734 Вызывает UE::Mutable::Private::InternalForEachAnimInstance<>(GetPrivate(), ComponentName, Delegate)
```

<a id="sym-517894"></a>

## UCustomizableObjectInstance::ForEachComponentAnimInstance

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 4738 · function

```
void UCustomizableObjectInstance::ForEachComponentAnimInstance(FName ComponentName,FEachComponentAnimInstanceClassNativeDelegate Delegate) const
```

AST · строки 4738–4741

```
4740 Вызывает UE::Mutable::Private::InternalForEachAnimInstance<>(GetPrivate(), ComponentName, Delegate)
```

<a id="sym-517895"></a>

## UCustomizableObjectInstance::AnimInstanceNeedsFixup

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 4744 · function

```
bool UCustomizableObjectInstance::AnimInstanceNeedsFixup(TSubclassOf<UAnimInstance> AnimInstanceClass) const
```

Возвращает результат PrivateData->AnimBpPhysicsAssets.Contains с аргументами AnimInstanceClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4744–4747

```
4746 Возвращает PrivateData->AnimBpPhysicsAssets.Contains(AnimInstanceClass)
```

<a id="sym-517896"></a>

## UCustomizableObjectInstance::AnimInstanceFixup

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 4750 · function

```
void UCustomizableObjectInstance::AnimInstanceFixup(UAnimInstance * InAnimInstance) const
```

AST · строки 4750–4819

```
4752 Если (!InAnimInstance)
4754   Завершает вызов без значения
4757 Объявляет — TSubclassOf<UAnimInstance> AnimInstanceClass = InAnimInstance->GetClass();
4759 Объявляет — const TArray<FAnimInstanceOverridePhysicsAsset>* AnimInstanceOverridePhysicsAssets = PrivateData->GetGeneratedPhysicsAssetsForAnimInstance(AnimInstanceClass);
4762 Если (!AnimInstanceOverridePhysicsAssets)
4764   Завершает вызов без значения
4768 Если (UAnimBlueprintGeneratedClass* AnimClass = Cast<UAnimBlueprintGeneratedClass>(AnimInstanceClass))
4770   Объявляет — bool bPropertyMismatchFound = false;
4771   Объявляет — const int32 AnimNodePropertiesNum = AnimClass->AnimNodeProperties.Num();
4773   Перебор — for (const FAnimInstanceOverridePhysicsAsset& PropIndexAndAsset : *AnimInstanceOverridePhysicsAssets)
4775     Вызывает check(PropIndexAndAsset.PropertyIndex >= 0)
4776     Если (PropIndexAndAsset.PropertyIndex >= AnimNodePropertiesNum)
4778       Записывает в bPropertyMismatchFound значение true
4779       Переходит к следующей итерации — continue;
4782     Объявляет — const int32 AnimNodePropIndex = PropIndexAndAsset.PropertyIndex;
4784     Объявляет — FStructProperty* StructProperty = AnimClass->AnimNodeProperties[AnimNodePropIndex];
4786     Если (!ensure(StructProperty))
4788       Записывает в bPropertyMismatchFound значение true
4789       Переходит к следующей итерации — continue;
4792     Объявляет — const bool bIsRigidBodyNode = StructProperty->Struct->IsChildOf(FAnimNode_RigidBody::StaticStruct());
4794     Если (!bIsRigidBodyNode)
4796       Записывает в bPropertyMismatchFound значение true
4797       Переходит к следующей итерации — continue;
4800     Объявляет — FAnimNode_RigidBody* RbanNode = StructProperty->ContainerPtrToValuePtr<FAnimNode_RigidBody>(InAnimInstance);
4802     Если (!ensure(RbanNode))
4804       Записывает в bPropertyMismatchFound значение true
4805       Переходит к следующей итерации — continue;
4808     Записывает в RbanNode->OverridePhysicsAsset значение PropIndexAndAsset.PhysicsAsset
4810   Ветка препроцессора — #if WITH_EDITOR
4811     Если (bPropertyMismatchFound)
4813       Вызывает UE_LOGF(LogMutable, Warning, "AnimBp %ls is not in sync with the data stored in the CO %ls. A CO recompilation may be needed.", *AnimInstanceClass.Get()->GetName(), *GetCustomizableObject()->GetName())
```

<a id="sym-517897"></a>

## UCustomizableInstancePrivate::GetGeneratedPhysicsAssetsForAnimInstance

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 4821 · function

```
const TArray<FAnimInstanceOverridePhysicsAsset> * UCustomizableInstancePrivate::GetGeneratedPhysicsAssetsForAnimInstance(TSubclassOf<UAnimInstance> AnimInstanceClass) const
```

AST · строки 4821–4831

```
4823 Объявляет — const FAnimBpGeneratedPhysicsAssets* Found = AnimBpPhysicsAssets.Find(AnimInstanceClass);
4825 Если (!Found)
4827   Возвращает nullptr
4830 Возвращает &Found->AnimInstancePropertyIndexAndPhysicsAssets
```

<a id="sym-517898"></a>

## UCustomizableObjectInstance::GetMergedAssetUserData

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 4834 · function

```
TSet<UAssetUserData * > UCustomizableObjectInstance::GetMergedAssetUserData(const FName & ComponentName) const
```

AST · строки 4834–4851

```
4836 Объявляет — TObjectPtr<USkeletalMesh>* SkeletalMesh = GetPrivate()->SkeletalMeshes.Find(ComponentName);
4837 Если (!SkeletalMesh)
4839   Возвращает {}
4842 Объявляет — TSet<UAssetUserData*> Set;
4844 Перебор — for (UAssetUserData* Elem : *(*SkeletalMesh)->GetAssetUserDataArray())
4847   Вызывает Set.Add(Elem)
4850 Возвращает Set
```

<a id="sym-517899"></a>

## CalculateBonesToRemove

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 4855 · function

```
void CalculateBonesToRemove(const FSkeletalMeshLODRenderData & LODResource,const FReferenceSkeleton & RefSkeleton,TArray<FBoneReference> & OutBonesToRemove)
```

AST · строки 4855–4877

```
4857 Объявляет — const int32 NumBones = RefSkeleton.GetNum();
4858 Вызывает OutBonesToRemove.Empty(NumBones)
4860 Объявляет — TArray<bool> RemovedBones;
4861 Вызывает RemovedBones.Init(true, NumBones)
4863 Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
4865   Если (LODResource.RequiredBones.Find((uint16)BoneIndex) != INDEX_NONE)
4867     Записывает в RemovedBones[BoneIndex] значение false
4868     Переходит к следующей итерации — continue;
4871   Объявляет — const int32 ParentIndex = RefSkeleton.GetParentIndex(BoneIndex);
4872   Если (RemovedBones.IsValidIndex(ParentIndex) && !RemovedBones[ParentIndex])
4874     Вызывает OutBonesToRemove.Add(RefSkeleton.GetBoneName(BoneIndex))
```

<a id="sym-517900"></a>

## UCustomizableInstancePrivate::RegenerateImportedModels

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 4879 · function

```
void UCustomizableInstancePrivate::RegenerateImportedModels(const TSharedRef<FUpdateContextPrivate> & OperationData)
```

AST с фрагментами · строки 4879–5416

```
4881 Вызывает MUTABLE_EDITOR_CPUPROFILER_SCOPE(RegenerateEditorImportedModels)
4883 Операция — struct FMeshDataConvertJob { int32 NumIndices = 0; int32 IndicesOffset = 0; const FRawStaticIndexBuffer16or32Interface* IndexBuffer = nullptr; uint32* DestIndexBuffer = nullptr; int32 NumVertices = 0; int32 VerticesOffset = 0; const FStaticMeshVertexBuffers* StaticVertexBuffers = nullptr; const FSkinWeightVertexBuffer* SkinWeightVertexBuffer = nullptr; FSoftSkinVertex* DestVertexBuffer = nullptr; }
4897 Объявляет — constexpr int32 MaxJobCost = 1 << 18;
4898 Объявляет — constexpr int32 MaxVerticesPerJob = FMath::Max<int32>(1, MaxJobCost / sizeof(FSoftSkinVertex));
4899 Объявляет — constexpr int32 MaxIndicesPerJob = FMath::Max<int32>(1, MaxJobCost / sizeof(int32));
4901 Объявляет — TArray<FMeshDataConvertJob, TInlineAllocator<64>> Jobs;
4902 Объявляет — TArray<int32, TInlineAllocator<64>> JobRanges;
4903 Вызывает JobRanges.Add(0)
4905 Перебор — for (const TTuple<FName, TObjectPtr<USkeletalMesh>>& Tuple : SkeletalMeshes)
4907   Объявляет — USkeletalMesh* SkeletalMesh = Tuple.Get<1>();
4909   Если (!SkeletalMesh)
4911     Переходит к следующей итерации — continue;
4914   Объявляет — const bool bIsTransientMesh = static_cast<bool>(SkeletalMesh->HasAllFlags(EObjectFlags::RF_Transient));
4916   Если (!bIsTransientMesh)
4919     Переходит к следующей итерации — continue;
4922   Объявляет — FSkeletalMeshRenderData* RenderData = SkeletalMesh->GetResourceForRendering();
4923   Если (!RenderData || RenderData->IsInitialized())
4925     Переходит к следующей итерации — continue;
4928   Перебор — for (UClothingAssetBase* ClothingAssetBase : SkeletalMesh->GetMeshClothingAssets())
4930     Если (!ClothingAssetBase)
4932       Переходит к следующей итерации — continue;
4935     Объявляет — UClothingAssetCommon* ClothAsset = Cast<UClothingAssetCommon>(ClothingAssetBase);
4937     Если (!ClothAsset)
4939       Переходит к следующей итерации — continue;
4942     Если (!ClothAsset->LodData.Num())
4944       Переходит к следующей итерации — continue;
4947     Перебор — for (FClothLODDataCommon& ClothLodData : ClothAsset->LodData)
4949       Вызывает ClothLodData.PointWeightMaps.Empty(16)
4950       Перебор — for (TPair<uint32, FPointWeightMap>& WeightMap : ClothLodData.PhysicalMeshData.WeightMaps)
4952         Если (WeightMap.Value.Num())
4954           Объявляет — FPointWeightMap& PointWeightMap = ClothLodData.PointWeightMaps.AddDefaulted_GetRef();
4955           Вызывает PointWeightMap.Initialize(WeightMap.Value, WeightMap.Key)
4961   Объявляет — FSkeletalMeshModel* ImportedModel = SkeletalMesh->GetImportedModel();
4962   Записывает в ImportedModel->bGuidIsHash значение false
4963   Записывает в ImportedModel->SkeletalMeshModelGUID значение FGuid::NewGuid()
4965   Вызывает ImportedModel->LODModels.Empty()
4967   Объявляет — int32 OriginalIndex = 0;
4968   Цикл — for (int32 LODIndex = 0; LODIndex < RenderData->LODRenderData.Num(); ++LODIndex)
4970     Вызывает ImportedModel->LODModels.Add(new FSkeletalMeshLODModel())
4971     Объявляет — FSkeletalMeshLODModel& LODModel = ImportedModel->LODModels[LODIndex];
4973     Объявляет — FSkeletalMeshLODRenderData& LODRenderData = RenderData->LODRenderData[LODIndex];
4975     Записывает в LODModel.ActiveBoneIndices значение LODRenderData.ActiveBoneIndices
4976     Записывает в LODModel.NumTexCoords значение LODRenderData.GetNumTexCoords()
4977     Записывает в LODModel.RequiredBones значение LODRenderData.RequiredBones
4978     Записывает в LODModel.NumVertices значение LODRenderData.GetNumVertices()
4981     Если (LODRenderData.MultiSizeIndexContainer.IsIndexBufferValid())
4983       Объявляет — const FRawStaticIndexBuffer16or32Interface* IndexBuffer = LODRenderData.MultiSizeIndexContainer.GetIndexBuffer();
4986       Объявляет — const int32 NumIndices = IndexBuffer->Num();
4987       Вызывает LODModel.IndexBuffer.SetNum(NumIndices)
4989       Объявляет — uint32* BaseDestIndexBuffer = LODModel.IndexBuffer.GetData();
4991       Объявляет — const int32 NumIndicesJobs = FMath::DivideAndRoundUp(NumIndices, MaxIndicesPerJob);
4993       Объявляет — int32 CurrentJobIndex = Jobs.Num();
4994       Вызывает Jobs.SetNum(Jobs.Num() + NumIndicesJobs)
4996       Цикл — for (int32 I = 0; I < NumIndicesJobs; ++I)
4998         Объявляет — FMeshDataConvertJob Job;
4999         Записывает в Job.NumIndices значение FMath::Min(MaxIndicesPerJob, NumIndices - I*MaxIndicesPerJob)
5000         Записывает в Job.IndexBuffer значение IndexBuffer
5001         Записывает в Job.IndicesOffset значение I*MaxIndicesPerJob
5002         Записывает в Job.DestIndexBuffer значение BaseDestIndexBuffer + I*MaxIndicesPerJob
5004         Записывает в Jobs[I + CurrentJobIndex] значение Job
5008     Вызывает LODModel.Sections.SetNum(LODRenderData.RenderSections.Num())
5010     Цикл — for (int32 SectionIndex = 0; SectionIndex < LODRenderData.RenderSections.Num(); ++SectionIndex)
5012       Вызывает check(!LODRenderData.StaticVertexBuffers.StaticMeshVertexBuffer.GetUseHighPrecisionTangentBasis())
5014       Объявляет — const FSkelMeshRenderSection& RenderSection = LODRenderData.RenderSections[SectionIndex];
5015       Объявляет — FSkelMeshSection& ImportedSection = ImportedModel->LODModels[LODIndex].Sections[SectionIndex];
5017       Записывает в ImportedSection.CorrespondClothAssetIndex значение RenderSection.CorrespondClothAssetIndex
5018       Записывает в ImportedSection.ClothingData значение RenderSection.ClothingData
5020       Если (RenderSection.ClothMappingDataLODs.Num())
5022         Объявляет — TArray<FMeshToMeshVertData>& ImportedClothMappingData = ImportedSection.ClothMappingDataLODs.AddDefaulted_GetRef();
5024         Объявляет — const int32 NumClothVerts = LODRenderData.ClothVertexBuffer.GetNumVertices();
5025         Вызывает ImportedClothMappingData.SetNumUninitialized(NumClothVerts)
5027         Цикл — for (int32 ClothVertDataIndex = 0; ClothVertDataIndex < NumClothVerts; ++ClothVertDataIndex)
5029           Записывает в ImportedClothMappingData[ClothVertDataIndex] значение LODRenderData.ClothVertexBuffer.MappingData(ClothVertDataIndex)
5034       Записывает в ImportedSection.NumVertices значение RenderSection.NumVertices
5035       Вызывает ImportedSection.SoftVertices.Empty(RenderSection.NumVertices)
5036       Вызывает ImportedSection.SoftVertices.AddUninitialized(RenderSection.NumVertices)
5037       Записывает в ImportedSection.bUse16BitBoneIndex значение LODRenderData.DoesVertexBufferUse16BitBoneIndex()
5039       Объявляет — const int32 SectionNumVertices = RenderSection.NumVertices;
5040       Объявляет — const int32 SectionBaseVertexIndex = RenderSection.BaseVertexIndex;
5041       Объявляет — const FStaticMeshVertexBuffers* StaticVertexBuffers = &LODRenderData.StaticVertexBuffers;
5042       Объявляет — const FSkinWeightVertexBuffer* SkinWeightVertexBuffer = &LODRenderData.SkinWeightVertexBuffer;
5044       Объявляет — FSoftSkinVertex* BaseSectionSoftVertex = ImportedSection.SoftVertices.GetData();
5046       Объявляет — int32 NumSectionJobs = FMath::DivideAndRoundUp<int32>(RenderSection.NumVertices, MaxVerticesPerJob);
5048       Объявляет — int32 FirstSectionJobIndex = Jobs.Num();
5049       Вызывает Jobs.SetNum(Jobs.Num() + NumSectionJobs)
5051       Цикл — for (int32 I = 0; I < NumSectionJobs; ++I)
5053         Объявляет — FMeshDataConvertJob Job;
5054         Записывает в Job.NumVertices значение FMath::Min(MaxVerticesPerJob, SectionNumVertices - I*MaxVerticesPerJob)
5055         Записывает в Job.StaticVertexBuffers значение StaticVertexBuffers
5056         Записывает в Job.SkinWeightVertexBuffer значение SkinWeightVertexBuffer
5057         Записывает в Job.VerticesOffset значение SectionBaseVertexIndex + I*MaxVerticesPerJob
5058         Записывает в Job.DestVertexBuffer значение BaseSectionSoftVertex + I*MaxVerticesPerJob
5060         Записывает в Jobs[I + FirstSectionJobIndex] значение Job
5064       Записывает в ImportedSection.NumTriangles значение RenderSection.NumTriangles
5065       Записывает в ImportedSection.BaseIndex значение RenderSection.BaseIndex
5066       Записывает в ImportedSection.BaseVertexIndex значение RenderSection.BaseVertexIndex
5067       Записывает в ImportedSection.BoneMap значение RenderSection.BoneMap
5070       Вызывает CalculateBonesToRemove(LODRenderData, SkeletalMesh->GetRefSkeleton(), SkeletalMesh->GetLODInfo(LODIndex)->BonesToRemove)
5072       Объявляет — const TArray<int32>& LODMaterialMap = SkeletalMesh->GetLODInfo(LODIndex)->LODMaterialMap;
5074       Если (LODMaterialMap.IsValidIndex(RenderSection.MaterialIndex))
5076         Записывает в ImportedSection.MaterialIndex значение LODMaterialMap[RenderSection.MaterialIndex]
5078       Иначе
5081         Вызывает ensureMsgf(false, TEXT("Unexpected material index in UCustomizableInstancePrivate::RegenerateImportedModel"))
5084         Если (SkeletalMesh->GetMaterials().IsValidIndex(RenderSection.MaterialIndex))
5086           Записывает в ImportedSection.MaterialIndex значение RenderSection.MaterialIndex
5088         Иначе
5090           Записывает в ImportedSection.MaterialIndex значение 0
5094       Записывает в ImportedSection.MaxBoneInfluences значение RenderSection.MaxBoneInfluences
5095       Записывает в ImportedSection.OriginalDataSectionIndex значение OriginalIndex++
5097       Объявляет — FSkelMeshSourceSectionUserData& SectionUserData = LODModel.UserSectionsData.FindOrAdd(ImportedSection.OriginalDataSectionIndex);
5098       Записывает в SectionUserData.bCastShadow значение RenderSection.bCastShadow
5099       Записывает в SectionUserData.bRecomputeTangent значение RenderSection.bRecomputeTangent
5100       Записывает в SectionUserData.bDisabled значение RenderSection.bDisabled
5102       Записывает в SectionUserData.CorrespondClothAssetIndex значение RenderSection.CorrespondClothAssetIndex
5103       Записывает в SectionUserData.ClothingData.AssetGuid значение RenderSection.ClothingData.AssetGuid
5104       Записывает в SectionUserData.ClothingData.AssetLodIndex значение RenderSection.ClothingData.AssetLodIndex
5106       Вызывает LODModel.SyncronizeUserSectionsDataArray()
5109       Объявляет — const USkeletalMeshLODSettings* LODSettings = SkeletalMesh->GetLODSettings();
5110       Объявляет — const bool bValidLODSettings = LODSettings && LODSettings->GetNumberOfSettings() > LODIndex;
5111       Объявляет — const FSkeletalMeshLODGroupSettings* SkeletalMeshLODGroupSettings = bValidLODSettings ? &LODSettings->GetSettingsForLODLevel(LODIndex) : nullptr;
5113       Объявляет — FSkeletalMeshLODInfo* LODInfo = SkeletalMesh->GetLODInfo(LODIndex);
5114       Записывает в LODInfo->BuildGUID значение LODInfo->ComputeDeriveDataCacheKey(SkeletalMeshLODGroupSettings)
5116       Записывает в LODModel.BuildStringID значение LODModel.GetLODModelDeriveDataKey()
5124     Вызывает LODModel.SkinWeightProfiles.Empty()
5126     Объявляет — const TArray<FSkinWeightProfileInfo>& MeshSkinWeightProfiles = SkeletalMesh->GetSkinWeightProfiles();
5127     Если (MeshSkinWeightProfiles.Num() > 0)
5129       Объявляет — const FSkinWeightVertexBuffer& BaseSkinWeightBuffer = LODRenderData.SkinWeightVertexBuffer;
5130       Объявляет — const int32 NumLODVertices = LODRenderData.GetNumVertices();
5131       Объявляет — const int32 MaxBoneInfluences = BaseSkinWeightBuffer.GetMaxBoneInfluences();
5132       Объявляет — const bool bUseHighPrecisionWeights = BaseSkinWeightBuffer.Use16BitBoneWeight();
5134       Перебор — for (const FSkinWeightProfileInfo& ProfileInfo : MeshSkinWeightProfiles)
5136         Объявляет — const FRuntimeSkinWeightProfileData* RuntimeProfileData = LODRenderData.SkinWeightProfilesData.GetOverrideData(ProfileInfo.Name);
5137         Если (!RuntimeProfileData)
5139           Переходит к следующей итерации — continue;
5142         Объявляет — FImportedSkinWeightProfileData& ImportedProfileData = LODModel.SkinWeightProfiles.Add(ProfileInfo.Name);
5143         Вызывает ImportedProfileData.SkinWeights.SetNumZeroed(NumLODVertices)
5145         Объявляет — const uint32 NumWeightsPerVertex = RuntimeProfileData->NumWeightsPerVertex;
5146         Объявляет — const bool b16BitBoneIndices = RuntimeProfileData->b16BitBoneIndices;
5147         Объявляет — const uint32 BoneIndexByteSize = b16BitBoneIndices ? sizeof(FBoneIndex16) : sizeof(FBoneIndex8);
5148         Объявляет — const uint32 BoneWeightByteSize = bUseHighPrecisionWeights ? sizeof(uint16) : sizeof(uint8);
5150         Цикл — for (int32 VertexIndex = 0; VertexIndex < NumLODVertices; ++VertexIndex)
5152           Объявляет — FRawSkinWeight& RawSkinWeight = ImportedProfileData.SkinWeights[VertexIndex];
5154           Если (const uint32* InfluenceOffsetPtr = RuntimeProfileData->VertexIndexToInfluenceOffset.Find(VertexIndex))
5156             Объявляет — const uint32 BoneIDsByteOffset = (*InfluenceOffsetPtr) * NumWeightsPerVertex * BoneIndexByteSize;
5157             Объявляет — const uint32 BoneWeightsByteOffset = (*InfluenceOffsetPtr) * NumWeightsPerVertex * BoneWeightByteSize;
5159             Если (b16BitBoneIndices)
5161               Вызывает FMemory::Memcpy(&RawSkinWeight.InfluenceBones[0], &RuntimeProfileData->BoneIDs[BoneIDsByteOffset], NumWeightsPerVertex* BoneIndexByteSize)
5163             Иначе
5165               Цикл — for (uint32 InfluenceIndex = 0; InfluenceIndex < NumWeightsPerVertex; ++InfluenceIndex)
5167                 Записывает в RawSkinWeight.InfluenceBones[InfluenceIndex] значение RuntimeProfileData->BoneIDs[BoneIDsByteOffset + InfluenceIndex]
5171             Если (bUseHighPrecisionWeights)
5173               Вызывает FMemory::Memcpy(&RawSkinWeight.InfluenceWeights[0], &RuntimeProfileData->BoneWeights[BoneWeightsByteOffset], NumWeightsPerVertex* BoneWeightByteSize)
5175             Иначе
5177               Цикл — for (uint32 InfluenceIndex = 0; InfluenceIndex < NumWeightsPerVertex; ++InfluenceIndex)
5179                 Записывает в RawSkinWeight.InfluenceWeights[InfluenceIndex] значение RuntimeProfileData->BoneWeights[BoneWeightsByteOffset + InfluenceIndex]
5183           Иначе
5185             Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < MaxBoneInfluences; ++InfluenceIndex)
5187               Записывает в RawSkinWeight.InfluenceBones[InfluenceIndex] значение BaseSkinWeightBuffer.GetBoneIndex(VertexIndex, InfluenceIndex)
5188               Записывает в RawSkinWeight.InfluenceWeights[InfluenceIndex] значение BaseSkinWeightBuffer.GetBoneWeight(VertexIndex, InfluenceIndex)
5199   Объявляет — const int32 NumJobs = Jobs.Num();
5200   Цикл — for (int32 JobIndex = 0; JobIndex < NumJobs;)
5202     Объявляет — int32 RangeJobCost = 0;
5203     Цикл — for (; JobIndex < NumJobs;)
5205       Объявляет — int32 CurrentJobCost = Jobs[JobIndex].NumVertices*sizeof(FSoftSkinVertex) + Jobs[JobIndex].NumIndices*sizeof(int32);
5207       Обновляет RangeJobCost операцией += с CurrentJobCost
5208       Если (RangeJobCost >= MaxJobCost)
5212         Обновляет JobIndex операцией += с static_cast<int32>(CurrentJobCost == RangeJobCost)
5213         Выходит из ближайшего цикла или switch — break;
5216       Операция — ++JobIndex
5219     Вызывает JobRanges.Add(JobIndex)
5224 Вызывает MUTABLE_CPUPROFILER_SCOPE(DoImportedModelMeshDataConversion)
5226 Вызывает ParallelFor(JobRanges.Num() - 1, [&JobRanges, &Jobs](int32 JobId) { int32 JobRangeBegin = JobRanges[JobId]; int32 JobRangeEnd = JobRanges[JobId + 1]; for (int32 J = JobRangeBegin; J < JobRangeEnd; ++J) { FMeshDataConvertJob Job = Jobs[J]; if (Job.NumIndices > 0) { MUTABLE_CPUPROFILER_SCOPE(DoImportedModelMeshDataConversion_Indices) for (int32 Index = 0; Index < Job.NumIndices; ++Index) { Job.DestIndexBuffer[Index] = Job.IndexBuffer->Get(Job.IndicesOffset + Index); } } if (Job.NumVertices > 0) { MUTABLE_CPUPROFILER_SCOPE(DoImportedModelMeshDataConversion_Vertices) check(Job.StaticVertexBuffers); check(Job.SkinWeightVertexBuffer); check(Job.DestVertexBuffer); const FPositionVertex* PositionBuffer = static_cast<const FPositionVertex*>(Job.StaticVertexBuffers->PositionVertexBuffer.GetVertexData()) + Job.VerticesOffset; const FPackedNormal* TangentBuffer = static_cast<const FPackedNormal*>(Job.StaticVertexBuffers->StaticMeshVertexBuffer.GetTangentData()) + Job.VerticesOffset*2; const int32 NumTexCoords = Job.StaticVertexBuffers->StaticMeshVertexBuffer.GetNumTexCoords(); const int32 UVSize = Job.StaticVertexBuffers->StaticMeshVertexBuffer.GetUseFullPrecisionUVs() ? 2 * sizeof(float) : 2 * sizeof(FFloat16); const uint8* TexCoordBuffer = static_cast<const uint8*>(Job.StaticVertexBuffers->StaticMeshVertexBuffer.GetTexCoordData()) + Job.VerticesOffset*NumTexCoords*UVSize; const FColor* ColorBuffer = static_cast<const FColor*>(Job.StaticVertexBuffers->ColorVertexBuffer.GetVertexData()); const bool bHasColor = !!ColorBuffer; ColorBuffer += Job.VerticesOffset; const FSkinWeightVertexBuffer* SkinWeightBuffer = Job.SkinWeightVertexBuffer; const int32 MaxBoneInfluences = Job.SkinWeightVertexBuffer->GetMaxBoneInfluences(); for (int32 JobVertexIndex = 0; JobVertexIndex < Job.NumVertices; ++JobVertexIndex) { FSoftSkinVertex* Vertex = Job.DestVertexBuffer + JobVertexIndex; FMemory::Memzero(Vertex, sizeof(FSoftSkinVertex)); Vertex->Position = PositionBuffer[JobVertexIndex].Position; const FPackedNormal* Tangent = TangentBuffer + JobVertexIndex*2; Vertex->TangentX = Tangent[0].ToFVector3f(); Vertex->TangentZ = Tangent[1].ToFVector3f(); float TangentSign = Tangent[1].Vector.W < 0 ? -1.0f : 1.0f; Vertex->TangentY = FVector3f::CrossProduct(Vertex->TangentZ, Vertex->TangentX) * TangentSign; const void* TexCoord = TexCoordBuffer + JobVertexIndex*NumTexCoords*UVSize; // Switch based jumptable. if (UVSize == 4) { const FFloat16* TypedSource = reinterpret_cast<const FFloat16*>(TexCoord); switch (NumTexCoords) { case 4: Vertex->UVs[3] = { TypedSource[6], TypedSource[7] }; // Fall through case 3: Vertex->UVs[2] = { TypedSource[4], TypedSource[5] }; // Fall through case 2: Vertex->UVs[1] = { TypedSource[2], TypedSource[3] }; // Fall through case 1: Vertex->UVs[0] = { TypedSource[0], TypedSource[1] }; // Fall through default: break; } } else { const FVector2f* TypedSource = reinterpret_cast<const FVector2f*>(TexCoord); switch (NumTexCoords) { case 4: Vertex->UVs[3] = TypedSource[3]; // Fall through case 3: Vertex->UVs[2] = TypedSource[2]; // Fall through case 2: Vertex->UVs[1] = TypedSource[1]; // Fall through case 1: Vertex->UVs[0] = TypedSource[0]; // Fall through default: break; } } Vertex->Color = bHasColor ? ColorBuffer[JobVertexIndex] : FColor::White; const int32 SourceVertexIndex = (JobVertexIndex + Job.VerticesOffset); for (int32 InfluenceIndex = 0; InfluenceIndex < MaxBoneInfluences; ++InfluenceIndex) { Vertex->InfluenceBones[InfluenceIndex] = SkinWeightBuffer->GetBoneIndex(SourceVertexIndex, InfluenceIndex); Vertex->InfluenceWeights[InfluenceIndex] = SkinWeightBuffer->GetBoneWeight(SourceVertexIndex, InfluenceIndex); } } } } })
5330 Объявляет — TArray<UE::Tasks::FTask> CommitMeshDescriptionTasks;
5332 Перебор — for (const TTuple<FName, TObjectPtr<USkeletalMesh>>& Tuple : SkeletalMeshes)
5334   Объявляет — USkeletalMesh* SkeletalMesh = Tuple.Get<1>();
5336   Если (!SkeletalMesh)
5338     Переходит к следующей итерации — continue;
5341   Объявляет — const bool bIsTransientMesh = SkeletalMesh->HasAllFlags(EObjectFlags::RF_Transient);
5343   Если (!bIsTransientMesh)
5346     Переходит к следующей итерации — continue;
5349   Объявляет — FSkeletalMeshRenderData* RenderData = SkeletalMesh->GetResourceForRendering();
5350   Если (!RenderData || RenderData->IsInitialized())
5352     Переходит к следующей итерации — continue;
5355   Объявляет — const int32 LODCount = SkeletalMesh->GetLODNum();
5357   Объявляет — TArray<UE::Tasks::FTask> MeshDescriptionGenerationTasks;
5358   Вызывает MeshDescriptionGenerationTasks.Reserve(LODCount)
5360   Объявляет — TStrongObjectPtr<USkeletalMesh> StrongMesh(SkeletalMesh);
5362   Цикл — for (int32 LODIndex = 0; LODIndex < LODCount; ++LODIndex)
5364     Если (ensure(!SkeletalMesh->HasMeshDescription(LODIndex)))
5366       Вызывает MeshDescriptionGenerationTasks.Add(UE::Tasks::Launch(TEXT("Generate Mesh Description"), [StrongMesh, LODIndex]() { USkeletalMesh* SkeletalMesh = StrongMesh.Get(); const FSkeletalMeshLODModel& LODModel = SkeletalMesh->GetImportedModel()->LODModels[LODIndex]; FMeshDescription MeshDescription; LODModel.GetMeshDescription(SkeletalMesh, LODIndex, MeshDescription); SkeletalMesh->CreateMeshDescription(LODIndex, MoveTemp(MeshDescription)); }))
5379   Вызывает CommitMeshDescriptionTasks.Add(UE::Tasks::Launch(TEXT("Commit Mesh Descriptions Task"), [StrongMesh]() { USkeletalMesh* SkeletalMesh = StrongMesh.Get(); for (int32 LODIndex = 0; LODIndex < SkeletalMesh->GetLODNum(); ++LODIndex) { SkeletalMesh->CommitMeshDescription(LODIndex); // Ensure normals aren't automatically computed when we rebuild.
					FSkeletalMeshLODInfo* MeshLODInfo = SkeletalMesh->GetLODInfo(LODIndex);
					FSkeletalMeshBuildSettings& BuildSettings = MeshLODInfo->BuildSettings;
					BuildSettings.bRecomputeNormals = false;

					// Reset the reduction settings so that we don't re-reduce the mesh and possibly lose morph targets // in the process. FSkeletalMeshOptimizationSettings& ReductionSettings = MeshLODInfo->ReductionSettings; //Remove the reduction settings ReductionSettings.NumOfTrianglesPercentage = 1.0f; ReductionSettings.NumOfVertPercentage = 1.0f; ReductionSettings.MaxNumOfTrianglesPercentage = MAX_uint32; ReductionSettings.MaxNumOfVertsPercentage = MAX_uint32; ReductionSettings.TerminationCriterion = SMTC_NumOfTriangles; MeshLODInfo->bHasBeenSimplified = false; const FSkeletalMeshLODModel& LODModel = SkeletalMesh->GetImportedModel()->LODModels[LODIndex]; LODModel.BuildStringID = LODModel.GetLODModelDeriveDataKey(); } }, MeshDescriptionGenerationTasks))
5412 Если (OperationData->bBake)
5414   Вызывает UE::Tasks::Wait(CommitMeshDescriptionTasks)
```

<a id="sym-517901"></a>

## UCustomizableInstancePrivate::RegenerateImportedModels::__anon146e3c231a02

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 5227 · function

```
UCustomizableInstancePrivate::RegenerateImportedModels::__anon146e3c231a02(int32 JobId)
```

Лямбда AST с фрагментами · строки 5227–5327

```
5226 Захват лямбды — [&JobRanges, &Jobs]
5228 Объявляет — int32 JobRangeBegin = JobRanges[JobId];
5229 Объявляет — int32 JobRangeEnd = JobRanges[JobId + 1];
5230 Цикл — for (int32 J = JobRangeBegin; J < JobRangeEnd; ++J)
5232   Объявляет — FMeshDataConvertJob Job = Jobs[J];
5234   Если (Job.NumIndices > 0)
5236     Вызывает MUTABLE_CPUPROFILER_SCOPE(DoImportedModelMeshDataConversion_Indices)
5238     Цикл — for (int32 Index = 0; Index < Job.NumIndices; ++Index)
5240       Записывает в Job.DestIndexBuffer[Index] значение Job.IndexBuffer->Get(Job.IndicesOffset + Index)
5244   Если (Job.NumVertices > 0)
5246     Вызывает MUTABLE_CPUPROFILER_SCOPE(DoImportedModelMeshDataConversion_Vertices)
5248     Вызывает check(Job.StaticVertexBuffers)
5249     Вызывает check(Job.SkinWeightVertexBuffer)
5250     Вызывает check(Job.DestVertexBuffer)
5252     Объявляет — const FPositionVertex* PositionBuffer = static_cast<const FPositionVertex*>(Job.StaticVertexBuffers->PositionVertexBuffer.GetVertexData()) + Job.VerticesOffset;
5255     Объявляет — const FPackedNormal* TangentBuffer = static_cast<const FPackedNormal*>(Job.StaticVertexBuffers->StaticMeshVertexBuffer.GetTangentData()) + Job.VerticesOffset*2;
5258     Объявляет — const int32 NumTexCoords = Job.StaticVertexBuffers->StaticMeshVertexBuffer.GetNumTexCoords();
5259     Объявляет — const int32 UVSize = Job.StaticVertexBuffers->StaticMeshVertexBuffer.GetUseFullPrecisionUVs() ? 2 * sizeof(float) : 2 * sizeof(FFloat16);
5260     Объявляет — const uint8* TexCoordBuffer = static_cast<const uint8*>(Job.StaticVertexBuffers->StaticMeshVertexBuffer.GetTexCoordData()) + Job.VerticesOffset*NumTexCoords*UVSize;
5263     Объявляет — const FColor* ColorBuffer = static_cast<const FColor*>(Job.StaticVertexBuffers->ColorVertexBuffer.GetVertexData());
5266     Объявляет — const bool bHasColor = !!ColorBuffer;
5267     Обновляет ColorBuffer операцией += с Job.VerticesOffset
5269     Объявляет — const FSkinWeightVertexBuffer* SkinWeightBuffer = Job.SkinWeightVertexBuffer;
5271     Объявляет — const int32 MaxBoneInfluences = Job.SkinWeightVertexBuffer->GetMaxBoneInfluences();
5273     Цикл — for (int32 JobVertexIndex = 0; JobVertexIndex < Job.NumVertices; ++JobVertexIndex)
5275       Объявляет — FSoftSkinVertex* Vertex = Job.DestVertexBuffer + JobVertexIndex;
5276       Вызывает FMemory::Memzero(Vertex, sizeof(FSoftSkinVertex))
5278       Записывает в Vertex->Position значение PositionBuffer[JobVertexIndex].Position
5280       Объявляет — const FPackedNormal* Tangent = TangentBuffer + JobVertexIndex*2;
5282       Записывает в Vertex->TangentX значение Tangent[0].ToFVector3f()
5283       Записывает в Vertex->TangentZ значение Tangent[1].ToFVector3f()
5284       Объявляет — float TangentSign = Tangent[1].Vector.W < 0 ? -1.0f : 1.0f;
5285       Записывает в Vertex->TangentY значение FVector3f::CrossProduct(Vertex->TangentZ, Vertex->TangentX) * TangentSign
5287       Объявляет — const void* TexCoord = TexCoordBuffer + JobVertexIndex*NumTexCoords*UVSize;
5290       Если (UVSize == 4)
5292         Объявляет — const FFloat16* TypedSource = reinterpret_cast<const FFloat16*>(TexCoord);
5293         Выбор ветви — switch (NumTexCoords)
5295           Ветка 4
5295             Записывает в Vertex->UVs[3] значение { TypedSource[6], TypedSource[7] }
5296           Ветка 3
5296             Записывает в Vertex->UVs[2] значение { TypedSource[4], TypedSource[5] }
5297           Ветка 2
5297             Записывает в Vertex->UVs[1] значение { TypedSource[2], TypedSource[3] }
5298           Ветка 1
5298             Записывает в Vertex->UVs[0] значение { TypedSource[0], TypedSource[1] }
5299           Ветка default
5299             Выходит из ближайшего цикла или switch — break;
5302       Иначе
5304         Объявляет — const FVector2f* TypedSource = reinterpret_cast<const FVector2f*>(TexCoord);
5305         Выбор ветви — switch (NumTexCoords)
5307           Ветка 4
5307             Записывает в Vertex->UVs[3] значение TypedSource[3]
5308           Ветка 3
5308             Записывает в Vertex->UVs[2] значение TypedSource[2]
5309           Ветка 2
5309             Записывает в Vertex->UVs[1] значение TypedSource[1]
5310           Ветка 1
5310             Записывает в Vertex->UVs[0] значение TypedSource[0]
5311           Ветка default
5311             Выходит из ближайшего цикла или switch — break;
5315       Записывает в Vertex->Color значение bHasColor ? ColorBuffer[JobVertexIndex] : FColor::White
5317       Объявляет — const int32 SourceVertexIndex = (JobVertexIndex + Job.VerticesOffset);
5319       Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < MaxBoneInfluences; ++InfluenceIndex)
5321         Записывает в Vertex->InfluenceBones[InfluenceIndex] значение SkinWeightBuffer->GetBoneIndex(SourceVertexIndex, InfluenceIndex)
5322         Записывает в Vertex->InfluenceWeights[InfluenceIndex] значение SkinWeightBuffer->GetBoneWeight(SourceVertexIndex, InfluenceIndex)
```

<a id="sym-517902"></a>

## UCustomizableInstancePrivate::RegenerateImportedModels::__anon146e3c231b02

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 5368 · function

```
UCustomizableInstancePrivate::RegenerateImportedModels::__anon146e3c231b02()
```

Лямбда AST · строки 5368–5375

```
5367 Захват лямбды — [StrongMesh, LODIndex]
5369 Объявляет — USkeletalMesh* SkeletalMesh = StrongMesh.Get();
5370 Объявляет — const FSkeletalMeshLODModel& LODModel = SkeletalMesh->GetImportedModel()->LODModels[LODIndex];
5372 Объявляет — FMeshDescription MeshDescription;
5373 Вызывает LODModel.GetMeshDescription(SkeletalMesh, LODIndex, MeshDescription)
5374 Вызывает SkeletalMesh->CreateMeshDescription(LODIndex, MoveTemp(MeshDescription))
```

<a id="sym-517903"></a>

## UCustomizableInstancePrivate::RegenerateImportedModels::__anon146e3c231c02

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstance.cpp, строка 5381 · function

```
UCustomizableInstancePrivate::RegenerateImportedModels::__anon146e3c231c02()
```

Лямбда AST · строки 5381–5409

```
5380 Захват лямбды — [StrongMesh]
5382 Объявляет — USkeletalMesh* SkeletalMesh = StrongMesh.Get();
5384 Цикл — for (int32 LODIndex = 0; LODIndex < SkeletalMesh->GetLODNum(); ++LODIndex)
5386   Вызывает SkeletalMesh->CommitMeshDescription(LODIndex)
5389   Объявляет — FSkeletalMeshLODInfo* MeshLODInfo = SkeletalMesh->GetLODInfo(LODIndex);
5390   Объявляет — FSkeletalMeshBuildSettings& BuildSettings = MeshLODInfo->BuildSettings;
5391   Записывает в BuildSettings.bRecomputeNormals значение false
5395   Объявляет — FSkeletalMeshOptimizationSettings& ReductionSettings = MeshLODInfo->ReductionSettings;
5398   Записывает в ReductionSettings.NumOfTrianglesPercentage значение 1.0f
5399   Записывает в ReductionSettings.NumOfVertPercentage значение 1.0f
5400   Записывает в ReductionSettings.MaxNumOfTrianglesPercentage значение MAX_uint32
5401   Записывает в ReductionSettings.MaxNumOfVertsPercentage значение MAX_uint32
5402   Записывает в ReductionSettings.TerminationCriterion значение SMTC_NumOfTriangles
5403   Записывает в MeshLODInfo->bHasBeenSimplified значение false
5405   Объявляет — const FSkeletalMeshLODModel& LODModel = SkeletalMesh->GetImportedModel()->LODModels[LODIndex];
5406   Записывает в LODModel.BuildStringID значение LODModel.GetLODModelDeriveDataKey()
```

<a id="sym-517904"></a>

## UCustomizableObjectInstanceUserData::GetAnimationGameplayTags

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceAssetUserData.cpp, строка 12 · function

```
const FGameplayTagContainer & UCustomizableObjectInstanceUserData::GetAnimationGameplayTags() const
```

Границы Ctags · строки 12–15

```
14 Возвращает AnimationGameplayTag
```

<a id="sym-517905"></a>

## UCustomizableObjectInstanceUserData::SetAnimationGameplayTags

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceAssetUserData.cpp, строка 18 · function

```
void UCustomizableObjectInstanceUserData::SetAnimationGameplayTags(const FGameplayTagContainer & InstanceTags)
```

Выполняет присваивание AnimationGameplayTag из InstanceTags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 18–21

```
20 Записывает в AnimationGameplayTag значение InstanceTags
```

<a id="sym-517906"></a>

## UCustomizableObjectInstanceUserData::Merge

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceAssetUserData.cpp, строка 24 · function

```
bool UCustomizableObjectInstanceUserData::Merge(const TNotNull<UAssetUserData * > Other)
```

AST · строки 24–52

```
26 Объявляет — UCustomizableObjectInstanceUserData* TypedOther = Cast<UCustomizableObjectInstanceUserData>(Other);
27 Если (!TypedOther)
29   Возвращает false
32 Вызывает AnimationGameplayTag.AppendTags(TypedOther->AnimationGameplayTag)
34 Перебор — for (const FCustomizableObjectAnimationSlot& AnimationSlot : TypedOther->AnimationSlots)
36   Объявляет — FCustomizableObjectAnimationSlot* FindResult = AnimationSlots.FindByPredicate([&](const FCustomizableObjectAnimationSlot& Slot) { return Slot.Name == AnimationSlot.Name; });
41   Если (!FindResult)
43     Вызывает AnimationSlots.Add(AnimationSlot)
45   Иначе
45     Если (FindResult->AnimInstance != AnimationSlot.AnimInstance)
47       Вызывает UE_LOGF(LogMutable, Warning, "Unable to merge AnimBP Slots. AnimBP Slot Name [%ls] already exists", *AnimationSlot.Name.ToString())
51 Возвращает true
```

<a id="sym-517907"></a>

## UCustomizableObjectInstanceUserData::Merge::__anon1ffd10fc0102

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceAssetUserData.cpp, строка 37 · function

```
UCustomizableObjectInstanceUserData::Merge::__anon1ffd10fc0102(const FCustomizableObjectAnimationSlot& Slot)
```

Лямбда AST · строки 37–39

```
36 Захват лямбды — [&]
38 Возвращает Slot.Name == AnimationSlot.Name
```

<a id="sym-517908"></a>

## CustomizableObjectNullErrorMessage

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 24 · function

```
void CustomizableObjectNullErrorMessage()
```

Передаёт управление UE_LOGF с аргументами LogMutable, Error, "Tried to perform actions on a CustomizableObjectInstance with no CustomizableObject set. Please set the CustomizableObject of the Instance before doing anything with it.". Сам вызов записан как отдельная инструкция.

AST · строки 24–28

```
26 Вызывает UE_LOGF(LogMutable, Error, "Tried to perform actions on a CustomizableObjectInstance with no CustomizableObject set. Please set the CustomizableObject of the Instance before doing anything with it.")
```

<a id="sym-517909"></a>

## GetAvailableOptionsString

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 30 · function

```
FString GetAvailableOptionsString(const UCustomizableObject & CustomizableObject,const int32 ParameterIndexInObject)
```

AST · строки 30–46

```
32 Объявляет — FString OptionsString;
33 Объявляет — const int32 NumOptions = CustomizableObject.GetPrivate()->GetEnumParameterNumValues(ParameterIndexInObject);
35 Цикл — for (int32 k = 0; k < NumOptions; ++k)
37   Обновляет OptionsString операцией += с CustomizableObject.GetPrivate()->GetIntParameterAvailableOption(ParameterIndexInObject, k)
39   Если (k < NumOptions - 1)
41     Обновляет OptionsString операцией += с FString(", ")
45 Возвращает OptionsString
```

<a id="sym-517910"></a>

## FCustomizableObjectInstanceDescriptor::FCustomizableObjectInstanceDescriptor

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 49 · function

```
FCustomizableObjectInstanceDescriptor::FCustomizableObjectInstanceDescriptor(UCustomizableObject & Object)
```

Передаёт управление SetCustomizableObject с аргументами &Object. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает SetCustomizableObject(&Object)
```

<a id="sym-517911"></a>

## FCustomizableObjectInstanceDescriptor::SaveDescriptor

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 55 · function

```
void FCustomizableObjectInstanceDescriptor::SaveDescriptor(FArchive & Ar,bool bUseCompactDescriptor)
```

AST · строки 55–322

```
57 Если (!CustomizableObject)
59   Вызывает CustomizableObjectNullErrorMessage()
60   Завершает вызов без значения
63 Операция — Ar << bUseCompactDescriptor
66 Операция — Ar << State
68 Объявляет — int32 ModelParameterCount = CustomizableObject->GetParameterCount();
70 Если (!bUseCompactDescriptor)
72   Операция — Ar << ModelParameterCount
75 Цикл — for (int32 ModelParameterIndex = 0; ModelParameterIndex < ModelParameterCount; ++ModelParameterIndex)
77   Объявляет — const FString& Name = CustomizableObject->GetParameterName(ModelParameterIndex);
78   Объявляет — EMutableParameterType Type = CustomizableObject->GetParameterTypeByName(Name);
80   Если (!bUseCompactDescriptor)
82     Вызывает check(Ar.IsSaving())
83     Операция — Ar << const_cast<FString &>(Name)
84     Операция — Ar << Type
87   Выбор ветви — switch (Type)
89     Ветка EMutableParameterType::Bool
91       Объявляет — bool Value = false;
92       Перебор — for (const FCustomizableObjectBoolParameterValue& P: BoolParameters)
94         Если (P.ParameterName == Name)
96           Записывает в Value значение P.ParameterValue
97           Выходит из ближайшего цикла или switch — break;
100       Операция — Ar << Value
101       Выходит из ближайшего цикла или switch — break;
104     Ветка EMutableParameterType::Float
106       Объявляет — float Value = 0.0f;
107       Объявляет — TArray<float> RangeValues;
108       Перебор — for (const FCustomizableObjectFloatParameterValue& P : FloatParameters)
110         Если (P.ParameterName == Name)
112           Записывает в Value значение P.ParameterValue
113           Записывает в RangeValues значение P.ParameterRangeValues
114           Выходит из ближайшего цикла или switch — break;
117       Операция — Ar << Value
118       Операция — Ar << RangeValues
119       Выходит из ближайшего цикла или switch — break;
122     Ветка EMutableParameterType::Int
124       Объявляет — int32 Value = 0;
125       Объявляет — FString ValueName;
127       Объявляет — TArray<int32> Values;
128       Объявляет — TArray<FString> ValueNames;
130       Объявляет — bool bIsParamMultidimensional = false;
132       Объявляет — const int32 IntParameterIndex = FindTypedParameterIndex(Name, EMutableParameterType::Int);
133       Если (IntParameterIndex >= 0)
135         Объявляет — const FCustomizableObjectIntParameterValue & P = IntParameters[IntParameterIndex];
136         Записывает в Value значение CustomizableObject->GetPrivate()->FindIntParameterValue(ModelParameterIndex, P.ParameterValueName)
138         Объявляет — int32 ParameterIndexInObject = CustomizableObject->GetPrivate()->FindParameter(IntParameters[IntParameterIndex].ParameterName);
139         Записывает в bIsParamMultidimensional значение CustomizableObject->GetPrivate()->IsParameterMultidimensional(ParameterIndexInObject)
141         Если (bIsParamMultidimensional)
143           Цикл — for (int32 i = 0; i < P.ParameterRangeValueNames.Num(); ++i)
145             Вызывает ValueNames.Add(P.ParameterRangeValueNames[i])
146             Вызывает Values.Add(CustomizableObject->GetPrivate()->FindIntParameterValue(ModelParameterIndex, P.ParameterRangeValueNames[i]))
150         Если (!bUseCompactDescriptor)
152           Записывает в ValueName значение P.ParameterValueName
156       Если (bUseCompactDescriptor)
158         Операция — Ar << Value
160         Если (bIsParamMultidimensional)
162           Операция — Ar << Values
165       Иначе
167         Операция — Ar << ValueName
168         Операция — Ar << bIsParamMultidimensional
170         Если (bIsParamMultidimensional)
172           Операция — Ar << ValueNames
176       Выходит из ближайшего цикла или switch — break;
179     Ветка EMutableParameterType::Color
181       Объявляет — FLinearColor Value(FLinearColor::Black);
182       Перебор — for (const FCustomizableObjectVectorParameterValue& P : VectorParameters)
184         Если (P.ParameterName == Name)
186           Записывает в Value значение P.ParameterValue
187           Выходит из ближайшего цикла или switch — break;
190       Операция — Ar << Value
192       Выходит из ближайшего цикла или switch — break;
195     Ветка EMutableParameterType::Transform
197       Объявляет — FTransform Value(FTransform::Identity);
198       Перебор — for (const FCustomizableObjectTransformParameterValue& P : TransformParameters)
200         Если (P.ParameterName == Name)
202           Записывает в Value значение P.ParameterValue
203           Выходит из ближайшего цикла или switch — break;
206       Операция — Ar << Value
208       Выходит из ближайшего цикла или switch — break;
211     Ветка EMutableParameterType::Texture
213       Объявляет — FString Value;
214       Объявляет — TArray<FString> RangeValues;
216       Перебор — for (const FCustomizableObjectTextureParameterValue& P : TextureParameters)
218         Если (P.ParameterName == Name)
220           Записывает в Value значение P.ParameterValue.GetPathName()
222           Вызывает RangeValues.Empty(P.ParameterRangeValues.Num())
223           Вызывает Algo::Transform(P.ParameterRangeValues, RangeValues, [](const TObjectPtr<UTexture>& Element) { return Element.GetPathName(); })
228           Выходит из ближайшего цикла или switch — break;
231       Операция — Ar << Value
232       Операция — Ar << RangeValues
234       Выходит из ближайшего цикла или switch — break;
237     Ветка EMutableParameterType::SkeletalMesh
239       Объявляет — FString Value;
240       Объявляет — TArray<FString> RangeValues;
242       Перебор — for (const FCustomizableObjectSkeletalMeshParameterValue& P : SkeletalMeshParameters)
244         Если (P.ParameterName == Name)
246           Записывает в Value значение P.ParameterValue.GetPathName()
248           Вызывает RangeValues.Empty(P.ParameterRangeValues.Num())
249           Вызывает Algo::Transform(P.ParameterRangeValues, RangeValues, [](const TObjectPtr<USkeletalMesh>& Element) { return Element.GetPathName(); })
254           Выходит из ближайшего цикла или switch — break;
258       Операция — Ar << Value
259       Операция — Ar << RangeValues
261       Выходит из ближайшего цикла или switch — break;
264     Ветка EMutableParameterType::Material
266       Объявляет — FString Value;
267       Объявляет — TArray<FString> RangeValues;
269       Перебор — for (const FCustomizableObjectMaterialParameterValue& P : MaterialParameters)
271         Если (P.ParameterName == Name)
273           Записывает в Value значение P.ParameterValue.GetPathName()
275           Вызывает RangeValues.Empty(P.ParameterRangeValues.Num())
276           Вызывает Algo::Transform(P.ParameterRangeValues, RangeValues, [](const TObjectPtr<UMaterialInterface>& Element) { return Element.GetPathName(); })
281           Выходит из ближайшего цикла или switch — break;
285       Операция — Ar << Value
286       Операция — Ar << RangeValues
288       Выходит из ближайшего цикла или switch — break;
291     Ветка EMutableParameterType::Projector
293       Объявляет — FCustomizableObjectProjector Value;
294       Объявляет — TArray<FCustomizableObjectProjector> RangeValues;
296       Перебор — for (const FCustomizableObjectProjectorParameterValue& P : ProjectorParameters)
298         Если (P.ParameterName == Name)
300           Записывает в Value значение P.Value
301           Записывает в RangeValues значение P.RangeValues
302           Выходит из ближайшего цикла или switch — break;
305       Операция — Ar << Value
306       Операция — Ar << RangeValues
308       Выходит из ближайшего цикла или switch — break;
311     Ветка EMutableParameterType::None
313       Вызывает UE_LOGF(LogMutable, Warning, "Found unknown parameter [%ls] when saving a Customizable Object Instance Descriptor", *Name)
314       Выходит из ближайшего цикла или switch — break;
317     Ветка default
319       Вызывает check(false)
```

<a id="sym-517912"></a>

## FCustomizableObjectInstanceDescriptor::SaveDescriptor::__anon4c8407420102

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 224 · function

```
FCustomizableObjectInstanceDescriptor::SaveDescriptor::__anon4c8407420102(const TObjectPtr<UTexture>& Element)
```

Лямбда AST · строки 224–226

```
223 Захват лямбды — []
225 Возвращает Element.GetPathName()
```

<a id="sym-517913"></a>

## FCustomizableObjectInstanceDescriptor::SaveDescriptor::__anon4c8407420202

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 250 · function

```
FCustomizableObjectInstanceDescriptor::SaveDescriptor::__anon4c8407420202(const TObjectPtr<USkeletalMesh>& Element)
```

Лямбда AST · строки 250–252

```
249 Захват лямбды — []
251 Возвращает Element.GetPathName()
```

<a id="sym-517914"></a>

## FCustomizableObjectInstanceDescriptor::SaveDescriptor::__anon4c8407420302

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 277 · function

```
FCustomizableObjectInstanceDescriptor::SaveDescriptor::__anon4c8407420302(const TObjectPtr<UMaterialInterface>& Element)
```

Лямбда AST · строки 277–279

```
276 Захват лямбды — []
278 Возвращает Element.GetPathName()
```

<a id="sym-517915"></a>

## FCustomizableObjectInstanceDescriptor::LoadDescriptor

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 325 · function

```
void FCustomizableObjectInstanceDescriptor::LoadDescriptor(FArchive & Ar)
```

AST · строки 325–602

```
327 Если (!CustomizableObject)
329   Вызывает CustomizableObjectNullErrorMessage()
330   Завершает вызов без значения
333 Объявляет — bool bUseCompactDescriptor;
334 Операция — Ar << bUseCompactDescriptor
337 Операция — Ar << State
339 Объявляет — int32 ModelParameterCount = CustomizableObject->GetParameterCount();
341 Если (!bUseCompactDescriptor)
343   Операция — Ar << ModelParameterCount
346 Цикл — for (int32 ParameterIndex = 0; ParameterIndex < ModelParameterCount; ++ParameterIndex)
348   Объявляет — FString Name;
349   Объявляет — EMutableParameterType Type;
350   Объявляет — int32 ModelParameterIndex = -1;
352   Если (bUseCompactDescriptor)
354     Записывает в ModelParameterIndex значение ParameterIndex
355     Записывает в Name значение CustomizableObject->GetParameterName(ModelParameterIndex)
356     Записывает в Type значение CustomizableObject->GetPrivate()->GetParameterType(ModelParameterIndex)
358   Иначе
360     Операция — Ar << Name
361     Операция — Ar << Type
364   Выбор ветви — switch (Type)
366     Ветка EMutableParameterType::Bool
368       Объявляет — bool Value = false;
369       Операция — Ar << Value
370       Перебор — for (FCustomizableObjectBoolParameterValue& P : BoolParameters)
372         Если (P.ParameterName == Name)
374           Записывает в P.ParameterValue значение Value
375           Выходит из ближайшего цикла или switch — break;
378       Выходит из ближайшего цикла или switch — break;
381     Ветка EMutableParameterType::Float
383       Объявляет — float Value = 0.0f;
384       Объявляет — TArray<float> RangeValues;
385       Операция — Ar << Value
386       Операция — Ar << RangeValues
387       Перебор — for (FCustomizableObjectFloatParameterValue& P : FloatParameters)
389         Если (P.ParameterName == Name)
391           Записывает в P.ParameterValue значение Value
392           Записывает в P.ParameterRangeValues значение RangeValues
393           Выходит из ближайшего цикла или switch — break;
396       Выходит из ближайшего цикла или switch — break;
399     Ветка EMutableParameterType::Int
401       Объявляет — int32 Value = 0;
402       Объявляет — FString ValueName;
404       Объявляет — TArray<int32> Values;
405       Объявляет — TArray<FString> ValueNames;
408       Если (bUseCompactDescriptor)
410         Объявляет — const int32 IntParameterIndex = FindTypedParameterIndex(Name, EMutableParameterType::Int);
411         Объявляет — const int32 ParameterIndexInObject = CustomizableObject->GetPrivate()->FindParameter(IntParameters[IntParameterIndex].ParameterName);
412         Объявляет — const bool bIsParamMultidimensional = CustomizableObject->GetPrivate()->IsParameterMultidimensional(ParameterIndexInObject);
414         Операция — Ar << Value
416         Если (bIsParamMultidimensional)
418           Операция — Ar << Values
421       Иначе
423         Объявляет — bool bIsParamMultidimensional;
425         Операция — Ar << ValueName
426         Операция — Ar << bIsParamMultidimensional
428         Если (bIsParamMultidimensional)
430           Операция — Ar << ValueNames
434       Перебор — for (FCustomizableObjectIntParameterValue& P : IntParameters)
436         Если (P.ParameterName == Name)
438           Если (bUseCompactDescriptor)
440             Записывает в P.ParameterValueName значение CustomizableObject->GetPrivate()->FindIntParameterValueName(ModelParameterIndex, Value)
442             Вызывает P.ParameterRangeValueNames.SetNum(Values.Num())
444             Цикл — for (int32 ParamIndex = 0; ParamIndex < Values.Num(); ++ParamIndex)
446               Записывает в P.ParameterRangeValueNames[ParamIndex] значение CustomizableObject->GetPrivate()->FindIntParameterValueName(ModelParameterIndex, Values[ParamIndex])
449           Иначе
451             Записывает в P.ParameterValueName значение ValueName
452             Записывает в P.ParameterRangeValueNames значение ValueNames
455           Выходит из ближайшего цикла или switch — break;
459       Выходит из ближайшего цикла или switch — break;
462     Ветка EMutableParameterType::Color
464       Объявляет — FLinearColor Value(FLinearColor::Black);
465       Операция — Ar << Value
466       Перебор — for (FCustomizableObjectVectorParameterValue& P : VectorParameters)
468         Если (P.ParameterName == Name)
470           Записывает в P.ParameterValue значение Value
471           Выходит из ближайшего цикла или switch — break;
475       Выходит из ближайшего цикла или switch — break;
478     Ветка EMutableParameterType::Transform
480       Объявляет — FTransform Value(FTransform::Identity);
481       Операция — Ar << Value
482       Перебор — for (FCustomizableObjectTransformParameterValue& P : TransformParameters)
484         Если (P.ParameterName == Name)
486           Записывает в P.ParameterValue значение Value
487           Выходит из ближайшего цикла или switch — break;
491       Выходит из ближайшего цикла или switch — break;
494     Ветка EMutableParameterType::Texture
496       Объявляет — FString Value;
497       Объявляет — TArray<FString> RangeValues;
498       Операция — Ar << Value
499       Операция — Ar << RangeValues
501       Перебор — for (FCustomizableObjectTextureParameterValue& P : TextureParameters)
503         Если (P.ParameterName == Name)
505           Записывает в P.ParameterValue значение ToObject<UTexture>(Value)
507           Вызывает P.ParameterRangeValues.Empty(RangeValues.Num())
508           Вызывает Algo::Transform(RangeValues, P.ParameterRangeValues, [](const FString& Element) { return ToObject<UTexture>(Element); })
513           Выходит из ближайшего цикла или switch — break;
517       Выходит из ближайшего цикла или switch — break;
520     Ветка EMutableParameterType::SkeletalMesh
522       Объявляет — FString Value;
523       Объявляет — TArray<FString> RangeValues;
524       Операция — Ar << Value
525       Операция — Ar << RangeValues
527       Перебор — for (FCustomizableObjectSkeletalMeshParameterValue& P : SkeletalMeshParameters)
529         Если (P.ParameterName == Name)
531           Записывает в P.ParameterValue значение ToObject<USkeletalMesh>(Value)
533           Вызывает P.ParameterRangeValues.Empty(RangeValues.Num())
534           Вызывает Algo::Transform( RangeValues, P.ParameterRangeValues, [](const FString& Element) { return ToObject<USkeletalMesh>(Element); })
539           Выходит из ближайшего цикла или switch — break;
543       Выходит из ближайшего цикла или switch — break;
546     Ветка EMutableParameterType::Projector
548       Объявляет — FCustomizableObjectProjector Value;
549       Объявляет — TArray<FCustomizableObjectProjector> RangeValues;
550       Операция — Ar << Value
551       Операция — Ar << RangeValues
553       Перебор — for (FCustomizableObjectProjectorParameterValue& P : ProjectorParameters)
555         Если (P.ParameterName == Name)
557           Записывает в P.Value значение Value
558           Записывает в P.RangeValues значение RangeValues
559           Выходит из ближайшего цикла или switch — break;
563       Выходит из ближайшего цикла или switch — break;
566     Ветка EMutableParameterType::Material
568       Объявляет — FString Value;
569       Объявляет — TArray<FString> RangeValues;
570       Операция — Ar << Value
571       Операция — Ar << RangeValues
572       Перебор — for (FCustomizableObjectMaterialParameterValue& P : MaterialParameters)
574         Если (P.ParameterName == Name)
576           Записывает в P.ParameterValue значение ToObject<UMaterialInterface>(Value)
578           Вызывает P.ParameterRangeValues.Empty(RangeValues.Num())
579           Вызывает Algo::Transform(RangeValues, P.ParameterRangeValues, [](const FString& Element) { return ToObject<UMaterialInterface>(Element); })
584           Выходит из ближайшего цикла или switch — break;
588       Выходит из ближайшего цикла или switch — break;
591     Ветка EMutableParameterType::None
593       Вызывает UE_LOGF(LogMutable, Warning, "Found unknown parameter [%ls] when loading a Customizable Object Instance Descriptor", *Name)
594       Выходит из ближайшего цикла или switch — break;
597     Ветка default
599       Вызывает check(false)
```

<a id="sym-517916"></a>

## FCustomizableObjectInstanceDescriptor::LoadDescriptor::__anon4c8407420402

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 509 · function

```
FCustomizableObjectInstanceDescriptor::LoadDescriptor::__anon4c8407420402(const FString& Element)
```

Лямбда AST · строки 509–511

```
508 Захват лямбды — []
510 Возвращает ToObject<UTexture>(Element)
```

<a id="sym-517917"></a>

## FCustomizableObjectInstanceDescriptor::LoadDescriptor::__anon4c8407420502

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 535 · function

```
FCustomizableObjectInstanceDescriptor::LoadDescriptor::__anon4c8407420502(const FString& Element)
```

Лямбда AST · строки 535–537

```
534 Захват лямбды — []
536 Возвращает ToObject<USkeletalMesh>(Element)
```

<a id="sym-517918"></a>

## FCustomizableObjectInstanceDescriptor::LoadDescriptor::__anon4c8407420602

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 580 · function

```
FCustomizableObjectInstanceDescriptor::LoadDescriptor::__anon4c8407420602(const FString& Element)
```

Лямбда AST · строки 580–582

```
579 Захват лямбды — []
581 Возвращает ToObject<UMaterialInterface>(Element)
```

<a id="sym-517919"></a>

## FCustomizableObjectInstanceDescriptor::GetCustomizableObject

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 605 · function

```
UCustomizableObject * FCustomizableObjectInstanceDescriptor::GetCustomizableObject() const
```

AST · строки 605–608

```
607 Возвращает CustomizableObject
```

<a id="sym-517920"></a>

## FCustomizableObjectInstanceDescriptor::SetCustomizableObject

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 611 · function

```
void FCustomizableObjectInstanceDescriptor::SetCustomizableObject(UCustomizableObject * InCustomizableObject)
```

AST · строки 611–615

```
613 Записывает в CustomizableObject значение InCustomizableObject
614 Вызывает ReloadParameters()
```

<a id="sym-517921"></a>

## FCustomizableObjectInstanceDescriptor::GetBuildParameterRelevancy

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 618 · function

```
bool FCustomizableObjectInstanceDescriptor::GetBuildParameterRelevancy() const
```

AST · строки 618–636

```
620 Ветка препроцессора — #if WITH_EDITOR
622   Объявляет — bool bResultBuildRelevancy = true;
624   Если (GIsEditor)
626     Объявляет — FWorldContext* PIEWorldContext = GEditor->GetPIEWorldContext();
627     Если (PIEWorldContext)
629       Записывает в bResultBuildRelevancy значение bBuildParameterRelevancy
632   Возвращает bResultBuildRelevancy
633   Ветка препроцессора — #else
634     Возвращает bBuildParameterRelevancy
```

<a id="sym-517922"></a>

## FCustomizableObjectInstanceDescriptor::SetBuildParameterRelevancy

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 639 · function

```
void FCustomizableObjectInstanceDescriptor::SetBuildParameterRelevancy(const bool Value)
```

Выполняет присваивание bBuildParameterRelevancy из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 639–642

```
641 Записывает в bBuildParameterRelevancy значение Value
```

<a id="sym-517923"></a>

## FCustomizableObjectInstanceDescriptor::GetParameters

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 645 · function

```
TSharedPtr<UE::Mutable::Private::FParameters> FCustomizableObjectInstanceDescriptor::GetParameters() const
```

AST · строки 645–946

```
647 Если (!CustomizableObject)
649   Вызывает CustomizableObjectNullErrorMessage()
650   Возвращает nullptr
653 Если (!CustomizableObject->IsCompiled())
655   Возвращает nullptr
658 Если (!CustomizableObject->GetPrivate()->GetModel())
660   Возвращает nullptr
663 Объявляет — const UModelResources& ModelResources = CustomizableObject->GetPrivate()->GetModelResourcesChecked();
665 Объявляет — TSharedPtr<UE::Mutable::Private::FParameters> MutableParameters = UE::Mutable::Private::FModel::NewParameters(CustomizableObject->GetPrivate()->GetModel(), nullptr);
667 Объявляет — const int32 ParamCount = MutableParameters->GetCount();
668 Цикл — for (int32 ParamIndex = 0; ParamIndex < ParamCount; ++ParamIndex)
670   Объявляет — const FString& Name = MutableParameters->GetName(ParamIndex);
671   Объявляет — const FGuid& Uid = MutableParameters->GetUid(ParamIndex);
672   Объявляет — const UE::Mutable::Private::EParameterType MutableType = MutableParameters->GetType(ParamIndex);
674   Выбор ветви — switch (MutableType)
676     Ветка UE::Mutable::Private::EParameterType::Bool
678       Перебор — for (const FCustomizableObjectBoolParameterValue& BoolParameter : BoolParameters)
680         Если (BoolParameter.ParameterName == Name || (Uid.IsValid() && BoolParameter.Id == Uid))
682           Вызывает MutableParameters->SetBoolValue(ParamIndex, BoolParameter.ParameterValue)
683           Выходит из ближайшего цикла или switch — break;
687       Выходит из ближайшего цикла или switch — break;
690     Ветка UE::Mutable::Private::EParameterType::Int
692       Перебор — for (const FCustomizableObjectIntParameterValue& IntParameter : IntParameters)
694         Если (IntParameter.ParameterName.Equals(Name, ESearchCase::CaseSensitive) || (Uid.IsValid() && IntParameter.Id == Uid))
696           Если (TSharedPtr<UE::Mutable::Private::FRangeIndex> RangeIdxPtr = MutableParameters->NewRangeIndex(ParamIndex))
698             Цикл — for (int32 RangeIndex = 0; RangeIndex < IntParameter.ParameterRangeValueNames.Num(); ++RangeIndex)
700               Вызывает RangeIdxPtr->SetPosition(0, RangeIndex)
702               Объявляет — const FString& RangeValueName = IntParameter.ParameterRangeValueNames[RangeIndex];
703               Объявляет — const int32 Value = CustomizableObject->GetPrivate()->FindIntParameterValue(ParamIndex, RangeValueName);
704               Вызывает MutableParameters->SetIntValue(ParamIndex, Value, RangeIdxPtr.Get())
707           Иначе
709             Объявляет — const int32 Value = CustomizableObject->GetPrivate()->FindIntParameterValue(ParamIndex, IntParameter.ParameterValueName);
710             Вызывает MutableParameters->SetIntValue(ParamIndex, Value)
713           Выходит из ближайшего цикла или switch — break;
717       Выходит из ближайшего цикла или switch — break;
720     Ветка UE::Mutable::Private::EParameterType::Float
722       Перебор — for (const FCustomizableObjectFloatParameterValue& FloatParameter : FloatParameters)
724         Если (FloatParameter.ParameterName == Name || (Uid.IsValid() && FloatParameter.Id == Uid))
726           Если (TSharedPtr<UE::Mutable::Private::FRangeIndex> RangeIdxPtr = MutableParameters->NewRangeIndex(ParamIndex))
728             Цикл — for (int32 RangeIndex = 0; RangeIndex < FloatParameter.ParameterRangeValues.Num(); ++RangeIndex)
730               Вызывает RangeIdxPtr->SetPosition(0, RangeIndex)
731               Вызывает MutableParameters->SetFloatValue(ParamIndex, FloatParameter.ParameterRangeValues[RangeIndex], RangeIdxPtr.Get())
734           Иначе
736             Вызывает MutableParameters->SetFloatValue(ParamIndex, FloatParameter.ParameterValue)
739           Выходит из ближайшего цикла или switch — break;
743       Выходит из ближайшего цикла или switch — break;
746     Ветка UE::Mutable::Private::EParameterType::Color
748       Перебор — for (const FCustomizableObjectVectorParameterValue& VectorParameter : VectorParameters)
750         Если (VectorParameter.ParameterName == Name || (Uid.IsValid() && VectorParameter.Id == Uid))
752           Вызывает MutableParameters->SetColorValue(ParamIndex, VectorParameter.ParameterValue)
754           Выходит из ближайшего цикла или switch — break;
758       Выходит из ближайшего цикла или switch — break;
761     Ветка UE::Mutable::Private::EParameterType::Matrix
763       Перебор — for (const FCustomizableObjectTransformParameterValue& TransformParameter : TransformParameters)
765         Если (TransformParameter.ParameterName == Name || (Uid.IsValid() && TransformParameter.Id == Uid))
767           Вызывает MutableParameters->SetMatrixValue(ParamIndex, FMatrix44f(TransformParameter.ParameterValue.ToMatrixWithScale()))
769           Выходит из ближайшего цикла или switch — break;
773       Выходит из ближайшего цикла или switch — break;
776     Ветка UE::Mutable::Private::EParameterType::Projector
778       Перебор — for (const auto& ProjectorParameter : ProjectorParameters)
780         Если (ProjectorParameter.ParameterName == Name || (Uid.IsValid() && ProjectorParameter.Id == Uid))
782           Объявляет — auto CopyProjector = [&MutableParameters, ParamIndex](const FCustomizableObjectProjector& Value, const UE::Mutable::Private::FRangeIndex* RangeIdxPtr = nullptr) { switch (Value.ProjectionType) { case ECustomizableObjectProjectorType::Planar: case ECustomizableObjectProjectorType::Wrapping: MutableParameters->SetProjectorValue(ParamIndex, Value.Position, Value.Direction, Value.Up, Value.Scale, Value.Angle, RangeIdxPtr); break; case ECustomizableObjectProjectorType::Cylindrical: { // Apply strange swizzle for scales // TODO: try to avoid this const float Radius = FMath::Abs(Value.Scale[0] / 2.0f); const float Height = Value.Scale[2]; // TODO: try to avoid this MutableParameters->SetProjectorValue(ParamIndex, Value.Position, -Value.Direction, -Value.Up, FVector3f(-Height, Radius, Radius), Value.Angle, RangeIdxPtr); break; } default: check(false); // Not implemented. } };
819           Вызывает CopyProjector(ProjectorParameter.Value)
821           Если (const TSharedPtr<UE::Mutable::Private::FRangeIndex> RangeIdxPtr = MutableParameters->NewRangeIndex(ParamIndex))
823             Цикл — for (int32 RangeIndex = 0; RangeIndex < ProjectorParameter.RangeValues.Num(); ++RangeIndex)
825               Вызывает RangeIdxPtr->SetPosition(0, RangeIndex)
826               Вызывает CopyProjector(ProjectorParameter.RangeValues[RangeIndex], RangeIdxPtr.Get())
832       Выходит из ближайшего цикла или switch — break;
835     Ветка UE::Mutable::Private::EParameterType::Texture
837       Перебор — for (const FCustomizableObjectTextureParameterValue& TextureParameter : TextureParameters)
839         Если (TextureParameter.ParameterName == Name || (Uid.IsValid() && TextureParameter.Id == Uid))
841           Если (TSharedPtr<UE::Mutable::Private::FRangeIndex> RangeIdxPtr = MutableParameters->NewRangeIndex(ParamIndex))
843             Цикл — for (int32 RangeIndex = 0; RangeIndex < TextureParameter.ParameterRangeValues.Num(); ++RangeIndex)
845               Вызывает RangeIdxPtr->SetPosition(0, RangeIndex)
846               Вызывает MutableParameters->SetTextureValue(ParamIndex, TextureParameter.ParameterRangeValues[RangeIndex], RangeIdxPtr.Get())
849           Иначе
851             Вызывает MutableParameters->SetTextureValue(ParamIndex, TextureParameter.ParameterValue)
854           Выходит из ближайшего цикла или switch — break;
858       Выходит из ближайшего цикла или switch — break;
861     Ветка UE::Mutable::Private::EParameterType::SkeletalMesh
863       Перебор — for (const FCustomizableObjectSkeletalMeshParameterValue& MeshParameter : SkeletalMeshParameters)
865         Если (MeshParameter.ParameterName == Name || (Uid.IsValid() && MeshParameter.Id == Uid))
867           Если (TSharedPtr<UE::Mutable::Private::FRangeIndex> RangeIdxPtr = MutableParameters->NewRangeIndex(ParamIndex))
869             Цикл — for (int32 RangeIndex = 0; RangeIndex < MeshParameter.ParameterRangeValues.Num(); ++RangeIndex)
871               Вызывает RangeIdxPtr->SetPosition(0, RangeIndex)
872               Вызывает MutableParameters->SetSkeletalMeshValue(ParamIndex, MeshParameter.ParameterRangeValues[RangeIndex], RangeIdxPtr.Get())
875           Иначе
877             Вызывает MutableParameters->SetSkeletalMeshValue(ParamIndex, MeshParameter.ParameterValue)
880           Выходит из ближайшего цикла или switch — break;
884       Выходит из ближайшего цикла или switch — break;
887     Ветка UE::Mutable::Private::EParameterType::Material
889       Перебор — for (const FCustomizableObjectMaterialParameterValue& MaterialParameter : MaterialParameters)
891         Если (MaterialParameter.ParameterName == Name || (Uid.IsValid() && MaterialParameter.Id == Uid))
893           Если (TSharedPtr<UE::Mutable::Private::FRangeIndex> RangeIdxPtr = MutableParameters->NewRangeIndex(ParamIndex))
895             Цикл — for (int32 RangeIndex = 0; RangeIndex < MaterialParameter.ParameterRangeValues.Num(); ++RangeIndex)
897               Вызывает RangeIdxPtr->SetPosition(0, RangeIndex)
898               Вызывает MutableParameters->SetMaterialValue(ParamIndex, MaterialParameter.ParameterRangeValues[RangeIndex], RangeIdxPtr.Get())
901           Иначе
903             Вызывает MutableParameters->SetMaterialValue(ParamIndex, MaterialParameter.ParameterValue)
906           Выходит из ближайшего цикла или switch — break;
910       Выходит из ближайшего цикла или switch — break;
913     Ветка UE::Mutable::Private::EParameterType::InstancedStruct
915       Перебор — for (const FCustomizableObjectExternalTypeParameterValue& ExternalTypeParameter : ExternalTypeParameters)
917         Если (ExternalTypeParameter.ParameterName == Name || (Uid.IsValid() && ExternalTypeParameter.Id == Uid))
919           Если (TSharedPtr<UE::Mutable::Private::FRangeIndex> RangeIdxPtr = MutableParameters->NewRangeIndex(ParamIndex))
921             Цикл — for (int32 RangeIndex = 0; RangeIndex < ExternalTypeParameter.ParameterRangeValues.Num(); ++RangeIndex)
923               Вызывает RangeIdxPtr->SetPosition(0, RangeIndex)
924               Вызывает MutableParameters->SetInstancedStructValue(ParamIndex, UE::Mutable::Private::MakeManaged<const FInstancedStruct>(ExternalTypeParameter.ParameterRangeValues[RangeIndex]), RangeIdxPtr.Get())
927           Иначе
929             Вызывает MutableParameters->SetInstancedStructValue(ParamIndex, UE::Mutable::Private::MakeManaged<const FInstancedStruct>(ExternalTypeParameter.ParameterValue))
932           Выходит из ближайшего цикла или switch — break;
936       Выходит из ближайшего цикла или switch — break;
939     Ветка default
940       Вызывает check(false)
941       Выходит из ближайшего цикла или switch — break;
945 Возвращает MutableParameters
```

<a id="sym-517924"></a>

## FCustomizableObjectInstanceDescriptor::GetParameters::__anon4c8407420702

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 783 · function

```
FCustomizableObjectInstanceDescriptor::GetParameters::__anon4c8407420702(const FCustomizableObjectProjector& Value, const UE::Mutable::Private::FRangeIndex* RangeIdxPtr = nullptr)
```

Лямбда AST · строки 783–817

```
782 Захват лямбды — [&MutableParameters, ParamIndex]
784 Выбор ветви — switch (Value.ProjectionType)
786   Ветка ECustomizableObjectProjectorType::Planar
787   Ветка ECustomizableObjectProjectorType::Wrapping
788     Вызывает MutableParameters->SetProjectorValue(ParamIndex, Value.Position, Value.Direction, Value.Up, Value.Scale, Value.Angle, RangeIdxPtr)
795     Выходит из ближайшего цикла или switch — break;
797   Ветка ECustomizableObjectProjectorType::Cylindrical
801     Объявляет — const float Radius = FMath::Abs(Value.Scale[0] / 2.0f);
802     Объявляет — const float Height = Value.Scale[2];
804     Вызывает MutableParameters->SetProjectorValue(ParamIndex, Value.Position, -Value.Direction, -Value.Up, FVector3f(-Height, Radius, Radius), Value.Angle, RangeIdxPtr)
811     Выходит из ближайшего цикла или switch — break;
814   Ветка default
815     Вызывает check(false)
```

<a id="sym-517925"></a>

## FCustomizableObjectInstanceDescriptor::ToString

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 949 · function

```
FString FCustomizableObjectInstanceDescriptor::ToString() const
```

AST · строки 949–957

```
951 Объявляет — const UScriptStruct* Struct = StaticStruct();
952 Объявляет — FString ExportedText;
954 Вызывает Struct->ExportText(ExportedText, this, nullptr, nullptr, (PPF_ExportsNotFullyQualified | PPF_Copy | PPF_Delimited | PPF_IncludeTransient), nullptr)
956 Возвращает ExportedText
```

<a id="sym-517926"></a>

## FCustomizableObjectInstanceDescriptor::ReloadParameters

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 960 · function

```
void FCustomizableObjectInstanceDescriptor::ReloadParameters()
```

AST · строки 960–1577

```
962 Если (IsRunningCookCommandlet())
964   Завершает вызов без значения
967 Если (!CustomizableObject)
969   Вызывает CustomizableObjectNullErrorMessage()
970   Завершает вызов без значения
973 Если (!CustomizableObject->IsCompiled())
975   Завершает вызов без значения
978 Вызывает SetState(FMath::Clamp(GetState(), 0, CustomizableObject->GetStateCount() - 1))
980 Объявляет — TArray<FCustomizableObjectBoolParameterValue> OldBoolParameters = BoolParameters;
981 Объявляет — TArray<FCustomizableObjectIntParameterValue> OldIntParameters = IntParameters;
982 Объявляет — TArray<FCustomizableObjectFloatParameterValue> OldFloatParameters = FloatParameters;
983 Объявляет — TArray<FCustomizableObjectTextureParameterValue> OldTextureParameters = TextureParameters;
984 Объявляет — TArray<FCustomizableObjectSkeletalMeshParameterValue> OldSkeletalMeshParameters = SkeletalMeshParameters;
985 Объявляет — TArray<FCustomizableObjectMaterialParameterValue> OldMaterialParameters = MaterialParameters;
986 Объявляет — TArray<FCustomizableObjectExternalTypeParameterValue> OldExternalTypeParameters = ExternalTypeParameters;
987 Объявляет — TArray<FCustomizableObjectVectorParameterValue> OldVectorParameters = VectorParameters;
988 Объявляет — TArray<FCustomizableObjectProjectorParameterValue> OldProjectorParameters = ProjectorParameters;
989 Объявляет — TArray<FCustomizableObjectTransformParameterValue> OldTransformParameters = TransformParameters;
991 Вызывает BoolParameters.Reset()
992 Вызывает IntParameters.Reset()
993 Вызывает FloatParameters.Reset()
994 Вызывает TextureParameters.Reset()
995 Вызывает SkeletalMeshParameters.Reset()
996 Вызывает MaterialParameters.Reset()
997 Вызывает ExternalTypeParameters.Reset()
998 Вызывает VectorParameters.Reset()
999 Вызывает ProjectorParameters.Reset()
1000 Вызывает TransformParameters.Reset()
1002 Если (!CustomizableObject->GetPrivate()->GetModel())
1004   Вызывает UE_LOGF(LogMutable, Warning, "[ReloadParametersFromObject] No model in object [%ls], generated empty parameters for [%ls] ", *CustomizableObject->GetName(), *CustomizableObject->GetName())
1005   Завершает вызов без значения
1008 Объявляет — const UModelResources* ModelResources = CustomizableObject->GetPrivate()->GetModelResources();
1010 Если (!CustomizableObject->GetPrivate()->GetModelResources())
1012   Вызывает UE_LOGF(LogMutable, Warning, "[ReloadParametersFromObject] No model resources in object [%ls], generated empty parameters for [%ls] ", *CustomizableObject->GetName(), *CustomizableObject->GetName())
1013   Завершает вызов без значения
1016 Объявляет — TSharedPtr<UE::Mutable::Private::FParameters> MutableParameters = UE::Mutable::Private::FModel::NewParameters(CustomizableObject->GetPrivate()->GetModel(), nullptr);
1018 Объявляет — int32 ParamCount = MutableParameters->GetCount();
1019 Цикл — for (int32 ParamIndex = 0; ParamIndex < ParamCount; ++ParamIndex)
1021   Объявляет — const FString& Name = MutableParameters->GetName(ParamIndex);
1022   Объявляет — const FGuid& Uid = MutableParameters->GetUid(ParamIndex);
1023   Объявляет — const UE::Mutable::Private::EParameterType MutableType = MutableParameters->GetType(ParamIndex);
1025   Выбор ветви — switch (MutableType)
1027     Ветка UE::Mutable::Private::EParameterType::Bool
1029       Объявляет — FCustomizableObjectBoolParameterValue Param;
1030       Записывает в Param.ParameterName значение Name
1031       Записывает в Param.Id значение Uid
1033       Объявляет — auto FindByNameAndUid = [&](const FCustomizableObjectBoolParameterValue& P) { return P.ParameterName == Name || (Uid.IsValid() && P.Id == Uid); };
1038       Если (FCustomizableObjectBoolParameterValue* Result = OldBoolParameters.FindByPredicate(FindByNameAndUid))
1040         Записывает в Param.ParameterValue значение Result->ParameterValue
1042       Иначе
1044         Записывает в Param.ParameterValue значение MutableParameters->GetBoolValue(ParamIndex)
1047       Вызывает BoolParameters.Add(Param)
1048       Выходит из ближайшего цикла или switch — break;
1051     Ветка UE::Mutable::Private::EParameterType::Int
1053       Объявляет — FCustomizableObjectIntParameterValue Param;
1054       Записывает в Param.ParameterName значение Name
1055       Записывает в Param.Id значение Uid
1057       Объявляет — auto FindByNameAndUid = [&](const FCustomizableObjectIntParameterValue& P) { return P.ParameterName == Name || (Uid.IsValid() && P.Id == Uid); };
1062       Если (FCustomizableObjectIntParameterValue* Result = OldIntParameters.FindByPredicate(FindByNameAndUid))
1064         Объявляет — const int32 NumValueIndex = MutableParameters->GetIntPossibleValueCount(ParamIndex);
1066         Объявляет — auto ValueExists = [&](const FString& ValueName) { for (int32 ValueIndex = 0; ValueIndex < NumValueIndex; ++ValueIndex) { if (ValueName == MutableParameters->GetIntPossibleValueName(ParamIndex, ValueIndex)) { return true; } } return false; };
1079         Если (TSharedPtr<UE::Mutable::Private::FRangeIndex> RangeIdxPtr = MutableParameters->NewRangeIndex(ParamIndex))
1082           Объявляет — int32 ValueCount = Result->ParameterRangeValueNames.Num();
1083           Вызывает Param.ParameterRangeValueNames.Reserve(ValueCount)
1085           Цикл — for (int32 RangeIndex = 0; RangeIndex < ValueCount; ++RangeIndex)
1088             Если (const FString& OldValue = Result->ParameterRangeValueNames[RangeIndex]; ValueExists(OldValue))
1090               Вызывает Param.ParameterRangeValueNames.Add(OldValue)
1092             Иначе
1094               Объявляет — const int32 Value = MutableParameters->GetIntValue(ParamIndex, RangeIdxPtr.Get());
1095               Объявляет — const FString AuxParameterValueName = CustomizableObject->GetPrivate()->FindIntParameterValueName(ParamIndex, Value);
1096               Вызывает Param.ParameterRangeValueNames.Add(AuxParameterValueName)
1100         Иначе
1102           Если (ValueExists(Result->ParameterValueName))
1104             Записывает в Param.ParameterValueName значение Result->ParameterValueName
1106           Иначе
1108             Объявляет — const int32 ParamValue = MutableParameters->GetIntValue(ParamIndex);
1109             Записывает в Param.ParameterValueName значение CustomizableObject->GetPrivate()->FindIntParameterValueName(ParamIndex, ParamValue)
1114           Цикл — for (int32 RangeIndex = 0; RangeIndex < Result->ParameterRangeValueNames.Num(); ++RangeIndex)
1116             Объявляет — const int32 Value = MutableParameters->GetIntValue(ParamIndex);
1117             Объявляет — const FString AuxParameterValueName = CustomizableObject->GetPrivate()->FindIntParameterValueName(ParamIndex, Value);
1118             Вызывает Param.ParameterRangeValueNames.Add(AuxParameterValueName)
1122       Иначе
1124         Если (TSharedPtr<UE::Mutable::Private::FRangeIndex> RangeIdxPtr = MutableParameters->NewRangeIndex(ParamIndex))
1126           Объявляет — const int32 ValueCount = MutableParameters->GetValueCount(ParamIndex);
1128           Цикл — for (int32 ValueIndex = 0; ValueIndex < ValueCount; ++ValueIndex)
1130             Объявляет — const TSharedPtr<UE::Mutable::Private::FRangeIndex> RangeValueIdxPtr = MutableParameters->GetValueIndex(ParamIndex, ValueIndex);
1131             Объявляет — const int32 RangeIndex = RangeValueIdxPtr->GetPosition(0);
1133             Если (!Param.ParameterRangeValueNames.IsValidIndex(RangeIndex))
1135               Вызывает Param.ParameterRangeValueNames.AddDefaulted(RangeIndex + 1 - Param.ParameterRangeValueNames.Num())
1138             Объявляет — const int32 Value = MutableParameters->GetIntValue(ParamIndex, RangeValueIdxPtr.Get());
1139             Объявляет — const FString AuxParameterValueName = CustomizableObject->GetPrivate()->FindIntParameterValueName(ParamIndex, Value);
1140             Записывает в Param.ParameterRangeValueNames[RangeIndex] значение AuxParameterValueName
1143         Иначе
1145           Объявляет — const int32 ParamValue = MutableParameters->GetIntValue(ParamIndex);
1146           Записывает в Param.ParameterValueName значение CustomizableObject->GetPrivate()->FindIntParameterValueName(ParamIndex, ParamValue)
1150       Вызывает IntParameters.Add(Param)
1152       Выходит из ближайшего цикла или switch — break;
1155     Ветка UE::Mutable::Private::EParameterType::Float
1157       Объявляет — FCustomizableObjectFloatParameterValue Param;
1158       Записывает в Param.ParameterName значение Name
1159       Записывает в Param.Id значение Uid
1161       Объявляет — auto FindByNameAndUid = [&](const FCustomizableObjectFloatParameterValue& P) { return P.ParameterName == Name || (Uid.IsValid() && P.Id == Uid); };
1166       Если (FCustomizableObjectFloatParameterValue* Result = OldFloatParameters.FindByPredicate(FindByNameAndUid))
1168         Если (TSharedPtr<UE::Mutable::Private::FRangeIndex> RangeIdxPtr = MutableParameters->NewRangeIndex(ParamIndex))
1170           Записывает в Param.ParameterRangeValues значение Result->ParameterRangeValues
1172         Иначе
1174           Записывает в Param.ParameterValue значение Result->ParameterValue
1177       Иначе
1179         Если (TSharedPtr<UE::Mutable::Private::FRangeIndex> RangeIdxPtr = MutableParameters->NewRangeIndex(ParamIndex))
1181           Объявляет — const int32 ValueCount = MutableParameters->GetValueCount(ParamIndex);
1183           Цикл — for (int32 ValueIndex = 0; ValueIndex < ValueCount; ++ValueIndex)
1185             Объявляет — TSharedPtr<UE::Mutable::Private::FRangeIndex> RangeValueIdxPtr = MutableParameters->GetValueIndex(ParamIndex, ValueIndex);
1186             Объявляет — int32 RangeIndex = RangeValueIdxPtr->GetPosition(0);
1188             Если (!Param.ParameterRangeValues.IsValidIndex(RangeIndex))
1190               Вызывает Param.ParameterRangeValues.AddDefaulted(RangeIndex + 1 - Param.ParameterRangeValues.Num())
1193             Записывает в Param.ParameterRangeValues[RangeIndex] значение MutableParameters->GetFloatValue(ParamIndex, RangeValueIdxPtr.Get())
1196         Иначе
1198           Записывает в Param.ParameterValue значение MutableParameters->GetFloatValue(ParamIndex)
1202       Вызывает FloatParameters.Add(Param)
1203       Выходит из ближайшего цикла или switch — break;
1206     Ветка UE::Mutable::Private::EParameterType::Color
1208       Объявляет — FCustomizableObjectVectorParameterValue Param;
1209       Записывает в Param.ParameterName значение Name
1210       Записывает в Param.Id значение Uid
1212       Объявляет — auto FindByNameAndUid = [&](const FCustomizableObjectVectorParameterValue& P) { return P.ParameterName == Name || (Uid.IsValid() && P.Id == Uid); };
1217       Если (FCustomizableObjectVectorParameterValue* Result = OldVectorParameters.FindByPredicate(FindByNameAndUid))
1219         Записывает в Param.ParameterValue значение Result->ParameterValue
1221       Иначе
1223         Объявляет — FVector4f V;
1224         Вызывает MutableParameters->GetColorValue(ParamIndex, V)
1225         Записывает в Param.ParameterValue значение V
1228       Вызывает VectorParameters.Add(Param)
1229       Выходит из ближайшего цикла или switch — break;
1232     Ветка UE::Mutable::Private::EParameterType::Matrix
1234       Объявляет — FCustomizableObjectTransformParameterValue Param;
1235       Записывает в Param.ParameterName значение Name
1236       Записывает в Param.Id значение Uid
1238       Объявляет — auto FindByNameAndUid = [&](const FCustomizableObjectTransformParameterValue& P) { return P.ParameterName == Name || (Uid.IsValid() && P.Id == Uid); };
1243       Если (FCustomizableObjectTransformParameterValue* Result = OldTransformParameters.FindByPredicate(FindByNameAndUid))
1245         Записывает в Param.ParameterValue значение Result->ParameterValue
1247       Иначе
1249         Объявляет — FMatrix44f Matrix;
1250         Вызывает MutableParameters->GetMatrixValue(ParamIndex, Matrix)
1251         Записывает в Param.ParameterValue значение FTransform(FMatrix(Matrix))
1254       Вызывает TransformParameters.Add(Param)
1255       Выходит из ближайшего цикла или switch — break;
1258     Ветка UE::Mutable::Private::EParameterType::Projector
1260       Объявляет — FCustomizableObjectProjectorParameterValue Param;
1261       Записывает в Param.ParameterName значение Name
1262       Записывает в Param.Id значение Uid
1265       Объявляет — FCustomizableObjectProjector DefaultProjectorValue = CustomizableObject->GetProjectorParameterDefaultValue(Name);
1267       Объявляет — auto FindByNameAndUid = [&](const FCustomizableObjectProjectorParameterValue& P) { return P.ParameterName == Name || (Uid.IsValid() && P.Id == Uid); };
1272       Если (FCustomizableObjectProjectorParameterValue* Result = OldProjectorParameters.FindByPredicate(FindByNameAndUid))
1274         Если (TSharedPtr<UE::Mutable::Private::FRangeIndex> RangeIdxPtr = MutableParameters->NewRangeIndex(ParamIndex))
1276           Записывает в Param.RangeValues значение Result->RangeValues
1277           Записывает в Param.Value.ProjectionType значение DefaultProjectorValue.ProjectionType
1279           Перебор — for (FCustomizableObjectProjector& Projector : Param.RangeValues)
1281             Записывает в Projector.ProjectionType значение DefaultProjectorValue.ProjectionType
1284         Иначе
1286           Записывает в Param.Value значение Result->Value
1287           Записывает в Param.Value.ProjectionType значение DefaultProjectorValue.ProjectionType
1290       Иначе
1292         Объявляет — auto GetProjector = [&MutableParameters, ParamIndex](FCustomizableObjectProjector &Value, const TSharedPtr<UE::Mutable::Private::FRangeIndex> RangeIndex = nullptr) { UE::Mutable::Private::EProjectorType Type; MutableParameters->GetProjectorValue(ParamIndex, &Type, &Value.Position, &Value.Direction, &Value.Up, &Value.Scale, &Value.Angle, RangeIndex.Get()); Value.ProjectionType = ProjectorUtils::GetEquivalentProjectorType(Type); if (Value.ProjectionType == ECustomizableObjectProjectorType::Cylindrical) { // Unapply strange swizzle for scales. // TODO: try to avoid this Value.Direction = -Value.Direction; Value.Up = -Value.Up; Value.Scale[2] = -Value.Scale[0]; Value.Scale[0] = Value.Scale[1] = Value.Scale[1] * 2.0f; } };
1316         Вызывает GetProjector(Param.Value)
1318         Если (TSharedPtr<UE::Mutable::Private::FRangeIndex> RangeIdxPtr = MutableParameters->NewRangeIndex(ParamIndex))
1320           Объявляет — const int32 ValueCount = MutableParameters->GetValueCount(ParamIndex);
1322           Цикл — for (int32 ValueIndex = 0; ValueIndex < ValueCount; ++ValueIndex)
1324             Объявляет — TSharedPtr<UE::Mutable::Private::FRangeIndex> RangeValueIdxPtr = MutableParameters->GetValueIndex(ParamIndex, ValueIndex);
1325             Объявляет — int32 RangeIndex = RangeValueIdxPtr->GetPosition(0);
1327             Если (!Param.RangeValues.IsValidIndex(RangeIndex))
1329               Вызывает Param.RangeValues.AddDefaulted(RangeIndex + 1 - Param.RangeValues.Num())
1332             Вызывает GetProjector(Param.RangeValues[RangeIndex], RangeValueIdxPtr)
1337       Вызывает ProjectorParameters.Add(Param)
1338       Выходит из ближайшего цикла или switch — break;
1341     Ветка UE::Mutable::Private::EParameterType::Texture
1343       Объявляет — FCustomizableObjectTextureParameterValue Param;
1344       Записывает в Param.ParameterName значение Name
1345       Записывает в Param.Id значение Uid
1347       Объявляет — auto FindByNameAndUid = [&](const FCustomizableObjectTextureParameterValue& P) { return P.ParameterName == Name || (Uid.IsValid() && P.Id == Uid); };
1352       Если (FCustomizableObjectTextureParameterValue* Result = OldTextureParameters.FindByPredicate(FindByNameAndUid))
1354         Если (TSharedPtr<UE::Mutable::Private::FRangeIndex> RangeIdxPtr = MutableParameters->NewRangeIndex(ParamIndex))
1356           Записывает в Param.ParameterRangeValues значение Result->ParameterRangeValues
1358         Иначе
1360           Записывает в Param.ParameterValue значение Result->ParameterValue
1363       Иначе
1365         Если (TSharedPtr<UE::Mutable::Private::FRangeIndex> RangeIdxPtr = MutableParameters->NewRangeIndex(ParamIndex))
1367           Объявляет — const int32 ValueCount = MutableParameters->GetValueCount(ParamIndex);
1369           Цикл — for (int32 ValueIndex = 0; ValueIndex < ValueCount; ++ValueIndex)
1371             Объявляет — TSharedPtr<UE::Mutable::Private::FRangeIndex> RangeValueIdxPtr = MutableParameters->GetValueIndex(ParamIndex, ValueIndex);
1372             Объявляет — int32 RangeIndex = RangeValueIdxPtr->GetPosition(0);
1374             Если (!Param.ParameterRangeValues.IsValidIndex(RangeIndex))
1376               Объявляет — const int32 PreviousNum = Param.ParameterRangeValues.Num();
1377               Вызывает Param.ParameterRangeValues.AddUninitialized(RangeIndex + 1 - Param.ParameterRangeValues.Num())
1379               Цикл — for (int32 Index = PreviousNum; Index < Param.ParameterRangeValues.Num(); ++Index)
1381                 Записывает в Param.ParameterRangeValues[Index] значение nullptr
1385             Записывает в Param.ParameterRangeValues[RangeIndex] значение MutableParameters->GetTextureValue(ParamIndex, RangeValueIdxPtr.Get())
1388         Иначе
1390           Записывает в Param.ParameterValue значение MutableParameters->GetTextureValue(ParamIndex)
1394       Вызывает TextureParameters.Add(Param)
1395       Выходит из ближайшего цикла или switch — break;
1399     Ветка UE::Mutable::Private::EParameterType::SkeletalMesh
1401       Объявляет — FCustomizableObjectSkeletalMeshParameterValue Param;
1402       Записывает в Param.ParameterName значение Name
1403       Записывает в Param.Id значение Uid
1405       Объявляет — auto FindByNameAndUid = [&](const FCustomizableObjectSkeletalMeshParameterValue& P) { return P.ParameterName == Name || (Uid.IsValid() && P.Id == Uid); };
1410       Если (FCustomizableObjectSkeletalMeshParameterValue* Result = OldSkeletalMeshParameters.FindByPredicate(FindByNameAndUid))
1412         Если (TSharedPtr<UE::Mutable::Private::FRangeIndex> RangeIdxPtr = MutableParameters->NewRangeIndex(ParamIndex))
1414           Записывает в Param.ParameterRangeValues значение Result->ParameterRangeValues
1416         Иначе
1418           Записывает в Param.ParameterValue значение Result->ParameterValue
1421       Иначе
1423         Если (TSharedPtr<UE::Mutable::Private::FRangeIndex> RangeIdxPtr = MutableParameters->NewRangeIndex(ParamIndex))
1425           Объявляет — const int32 ValueCount = MutableParameters->GetValueCount(ParamIndex);
1427           Цикл — for (int32 ValueIndex = 0; ValueIndex < ValueCount; ++ValueIndex)
1429             Объявляет — TSharedPtr<UE::Mutable::Private::FRangeIndex> RangeValueIdxPtr = MutableParameters->GetValueIndex(ParamIndex, ValueIndex);
1430             Объявляет — int32 RangeIndex = RangeValueIdxPtr->GetPosition(0);
1432             Если (!Param.ParameterRangeValues.IsValidIndex(RangeIndex))
1434               Объявляет — const int32 PreviousNum = Param.ParameterRangeValues.Num();
1435               Вызывает Param.ParameterRangeValues.AddUninitialized(RangeIndex + 1 - Param.ParameterRangeValues.Num())
1437               Цикл — for (int32 Index = PreviousNum; Index < Param.ParameterRangeValues.Num(); ++Index)
1439                 Записывает в Param.ParameterRangeValues[Index] значение nullptr
1443             Записывает в Param.ParameterRangeValues[RangeIndex] значение MutableParameters->GetSkeletalMeshValue(ParamIndex, RangeValueIdxPtr.Get())
1446         Иначе
1448           Записывает в Param.ParameterValue значение MutableParameters->GetSkeletalMeshValue(ParamIndex)
1452       Вызывает SkeletalMeshParameters.Add(Param)
1453       Выходит из ближайшего цикла или switch — break;
1456     Ветка UE::Mutable::Private::EParameterType::Material
1458       Объявляет — FCustomizableObjectMaterialParameterValue Param;
1459       Записывает в Param.ParameterName значение Name
1460       Записывает в Param.Id значение Uid
1462       Объявляет — auto FindByNameAndUid = [&](const FCustomizableObjectMaterialParameterValue& P) { return P.ParameterName == Name || (Uid.IsValid() && P.Id == Uid); };
1467       Если (FCustomizableObjectMaterialParameterValue* Result = OldMaterialParameters.FindByPredicate(FindByNameAndUid))
1469         Если (TSharedPtr<UE::Mutable::Private::FRangeIndex> RangeIdxPtr = MutableParameters->NewRangeIndex(ParamIndex))
1471           Записывает в Param.ParameterRangeValues значение Result->ParameterRangeValues
1473         Иначе
1475           Записывает в Param.ParameterValue значение Result->ParameterValue
1478       Иначе
1480         Если (TSharedPtr<UE::Mutable::Private::FRangeIndex> RangeIdxPtr = MutableParameters->NewRangeIndex(ParamIndex))
1482           Объявляет — const int32 ValueCount = MutableParameters->GetValueCount(ParamIndex);
1484           Цикл — for (int32 ValueIndex = 0; ValueIndex < ValueCount; ++ValueIndex)
1486             Объявляет — TSharedPtr<UE::Mutable::Private::FRangeIndex> RangeValueIdxPtr = MutableParameters->GetValueIndex(ParamIndex, ValueIndex);
1487             Объявляет — int32 RangeIndex = RangeValueIdxPtr->GetPosition(0);
1489             Если (!Param.ParameterRangeValues.IsValidIndex(RangeIndex))
1491               Объявляет — const int32 PreviousNum = Param.ParameterRangeValues.Num();
1492               Вызывает Param.ParameterRangeValues.AddUninitialized(RangeIndex + 1 - Param.ParameterRangeValues.Num())
1494               Цикл — for (int32 Index = PreviousNum; Index < Param.ParameterRangeValues.Num(); ++Index)
1496                 Записывает в Param.ParameterRangeValues[Index] значение nullptr
1500             Записывает в Param.ParameterRangeValues[RangeIndex] значение MutableParameters->GetMaterialValue(ParamIndex, RangeValueIdxPtr.Get())
1503         Иначе
1505           Записывает в Param.ParameterValue значение MutableParameters->GetMaterialValue(ParamIndex)
1509       Вызывает MaterialParameters.Add(Param)
1511       Выходит из ближайшего цикла или switch — break;
1514     Ветка UE::Mutable::Private::EParameterType::InstancedStruct
1516       Объявляет — FCustomizableObjectExternalTypeParameterValue Param;
1517       Записывает в Param.ParameterName значение Name
1518       Записывает в Param.Id значение Uid
1520       Объявляет — auto FindByNameAndUid = [&](const FCustomizableObjectExternalTypeParameterValue& P) { return P.ParameterName == Name || (Uid.IsValid() && P.Id == Uid); };
1525       Если (FCustomizableObjectExternalTypeParameterValue* Result = OldExternalTypeParameters.FindByPredicate(FindByNameAndUid))
1527         Если (TSharedPtr<UE::Mutable::Private::FRangeIndex> RangeIdxPtr = MutableParameters->NewRangeIndex(ParamIndex))
1529           Записывает в Param.ParameterRangeValues значение Result->ParameterRangeValues
1531         Иначе
1533           Записывает в Param.ParameterValue значение Result->ParameterValue
1536       Иначе
1538         Если (TSharedPtr<UE::Mutable::Private::FRangeIndex> RangeIdxPtr = MutableParameters->NewRangeIndex(ParamIndex))
1540           Объявляет — const int32 ValueCount = MutableParameters->GetValueCount(ParamIndex);
1542           Цикл — for (int32 ValueIndex = 0; ValueIndex < ValueCount; ++ValueIndex)
1544             Объявляет — TSharedPtr<UE::Mutable::Private::FRangeIndex> RangeValueIdxPtr = MutableParameters->GetValueIndex(ParamIndex, ValueIndex);
1545             Объявляет — int32 RangeIndex = RangeValueIdxPtr->GetPosition(0);
1547             Если (!Param.ParameterRangeValues.IsValidIndex(RangeIndex))
1549               Объявляет — const int32 PreviousNum = Param.ParameterRangeValues.Num();
1550               Вызывает Param.ParameterRangeValues.AddUninitialized(RangeIndex + 1 - Param.ParameterRangeValues.Num())
1552               Цикл — for (int32 Index = PreviousNum; Index < Param.ParameterRangeValues.Num(); ++Index)
1554                 Записывает в Param.ParameterRangeValues[Index] значение FInstancedStruct()
1558             Записывает в Param.ParameterRangeValues[RangeIndex] значение *MutableParameters->GetInstancedStructValue(ParamIndex, RangeValueIdxPtr.Get())
1561         Иначе
1563           Записывает в Param.ParameterValue значение *MutableParameters->GetInstancedStructValue(ParamIndex)
1567       Вызывает ExternalTypeParameters.Add(Param)
1569       Выходит из ближайшего цикла или switch — break;
1572     Ветка default
1573       Вызывает check(false)
1574       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-517927"></a>

## FCustomizableObjectInstanceDescriptor::ReloadParameters::__anon4c8407420802

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 1034 · function

```
FCustomizableObjectInstanceDescriptor::ReloadParameters::__anon4c8407420802(const FCustomizableObjectBoolParameterValue& P)
```

Лямбда AST · строки 1034–1036

```
1033 Захват лямбды — [&]
1035 Возвращает P.ParameterName == Name || (Uid.IsValid() && P.Id == Uid)
```

<a id="sym-517928"></a>

## FCustomizableObjectInstanceDescriptor::ReloadParameters::__anon4c8407420902

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 1058 · function

```
FCustomizableObjectInstanceDescriptor::ReloadParameters::__anon4c8407420902(const FCustomizableObjectIntParameterValue& P)
```

Лямбда AST · строки 1058–1060

```
1057 Захват лямбды — [&]
1059 Возвращает P.ParameterName == Name || (Uid.IsValid() && P.Id == Uid)
```

<a id="sym-517929"></a>

## FCustomizableObjectInstanceDescriptor::ReloadParameters::__anon4c8407420a02

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 1067 · function

```
FCustomizableObjectInstanceDescriptor::ReloadParameters::__anon4c8407420a02(const FString& ValueName)
```

Лямбда AST · строки 1067–1077

```
1066 Захват лямбды — [&]
1068 Цикл — for (int32 ValueIndex = 0; ValueIndex < NumValueIndex; ++ValueIndex)
1070   Если (ValueName == MutableParameters->GetIntPossibleValueName(ParamIndex, ValueIndex))
1072     Возвращает true
1076 Возвращает false
```

<a id="sym-517930"></a>

## FCustomizableObjectInstanceDescriptor::ReloadParameters::__anon4c8407420b02

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 1162 · function

```
FCustomizableObjectInstanceDescriptor::ReloadParameters::__anon4c8407420b02(const FCustomizableObjectFloatParameterValue& P)
```

Лямбда AST · строки 1162–1164

```
1161 Захват лямбды — [&]
1163 Возвращает P.ParameterName == Name || (Uid.IsValid() && P.Id == Uid)
```

<a id="sym-517931"></a>

## FCustomizableObjectInstanceDescriptor::ReloadParameters::__anon4c8407420c02

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 1213 · function

```
FCustomizableObjectInstanceDescriptor::ReloadParameters::__anon4c8407420c02(const FCustomizableObjectVectorParameterValue& P)
```

Лямбда AST · строки 1213–1215

```
1212 Захват лямбды — [&]
1214 Возвращает P.ParameterName == Name || (Uid.IsValid() && P.Id == Uid)
```

<a id="sym-517932"></a>

## FCustomizableObjectInstanceDescriptor::ReloadParameters::__anon4c8407420d02

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 1239 · function

```
FCustomizableObjectInstanceDescriptor::ReloadParameters::__anon4c8407420d02(const FCustomizableObjectTransformParameterValue& P)
```

Лямбда AST · строки 1239–1241

```
1238 Захват лямбды — [&]
1240 Возвращает P.ParameterName == Name || (Uid.IsValid() && P.Id == Uid)
```

<a id="sym-517933"></a>

## FCustomizableObjectInstanceDescriptor::ReloadParameters::__anon4c8407420e02

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 1268 · function

```
FCustomizableObjectInstanceDescriptor::ReloadParameters::__anon4c8407420e02(const FCustomizableObjectProjectorParameterValue& P)
```

Лямбда AST · строки 1268–1270

```
1267 Захват лямбды — [&]
1269 Возвращает P.ParameterName == Name || (Uid.IsValid() && P.Id == Uid)
```

<a id="sym-517934"></a>

## FCustomizableObjectInstanceDescriptor::ReloadParameters::__anon4c8407420f02

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 1293 · function

```
FCustomizableObjectInstanceDescriptor::ReloadParameters::__anon4c8407420f02(FCustomizableObjectProjector &Value, const TSharedPtr<UE::Mutable::Private::FRangeIndex> RangeIndex = nullptr)
```

Лямбда AST · строки 1293–1314

```
1292 Захват лямбды — [&MutableParameters, ParamIndex]
1294 Объявляет — UE::Mutable::Private::EProjectorType Type;
1295 Вызывает MutableParameters->GetProjectorValue(ParamIndex, &Type, &Value.Position, &Value.Direction, &Value.Up, &Value.Scale, &Value.Angle, RangeIndex.Get())
1304 Записывает в Value.ProjectionType значение ProjectorUtils::GetEquivalentProjectorType(Type)
1305 Если (Value.ProjectionType == ECustomizableObjectProjectorType::Cylindrical)
1309   Записывает в Value.Direction значение -Value.Direction
1310   Записывает в Value.Up значение -Value.Up
1311   Записывает в Value.Scale[2] значение -Value.Scale[0]
1312   Записывает в Value.Scale[0] значение Value.Scale[1] = Value.Scale[1] * 2.0f
```

<a id="sym-517935"></a>

## FCustomizableObjectInstanceDescriptor::ReloadParameters::__anon4c8407421002

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 1348 · function

```
FCustomizableObjectInstanceDescriptor::ReloadParameters::__anon4c8407421002(const FCustomizableObjectTextureParameterValue& P)
```

Лямбда AST · строки 1348–1350

```
1347 Захват лямбды — [&]
1349 Возвращает P.ParameterName == Name || (Uid.IsValid() && P.Id == Uid)
```

<a id="sym-517936"></a>

## FCustomizableObjectInstanceDescriptor::ReloadParameters::__anon4c8407421102

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 1406 · function

```
FCustomizableObjectInstanceDescriptor::ReloadParameters::__anon4c8407421102(const FCustomizableObjectSkeletalMeshParameterValue& P)
```

Лямбда AST · строки 1406–1408

```
1405 Захват лямбды — [&]
1407 Возвращает P.ParameterName == Name || (Uid.IsValid() && P.Id == Uid)
```

<a id="sym-517937"></a>

## FCustomizableObjectInstanceDescriptor::ReloadParameters::__anon4c8407421202

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 1463 · function

```
FCustomizableObjectInstanceDescriptor::ReloadParameters::__anon4c8407421202(const FCustomizableObjectMaterialParameterValue& P)
```

Лямбда AST · строки 1463–1465

```
1462 Захват лямбды — [&]
1464 Возвращает P.ParameterName == Name || (Uid.IsValid() && P.Id == Uid)
```

<a id="sym-517938"></a>

## FCustomizableObjectInstanceDescriptor::ReloadParameters::__anon4c8407421302

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 1521 · function

```
FCustomizableObjectInstanceDescriptor::ReloadParameters::__anon4c8407421302(const FCustomizableObjectExternalTypeParameterValue& P)
```

Лямбда AST · строки 1521–1523

```
1520 Захват лямбды — [&]
1522 Возвращает P.ParameterName == Name || (Uid.IsValid() && P.Id == Uid)
```

<a id="sym-517939"></a>

## FCustomizableObjectInstanceDescriptor::HasAnyParameters

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 1580 · function

```
bool FCustomizableObjectInstanceDescriptor::HasAnyParameters() const
```

AST · строки 1580–1589

```
1582 Возвращает !BoolParameters.IsEmpty() || !IntParameters.IsEmpty() || !FloatParameters.IsEmpty() || !TextureParameters.IsEmpty() || !ProjectorParameters.IsEmpty() || !TransformParameters.IsEmpty() || !VectorParameters.IsEmpty()
```

<a id="sym-517940"></a>

## LogParameterNotFoundWarning

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 1615 · function

```
void LogParameterNotFoundWarning(const FString & ParameterName,const int32 ObjectParameterIndex,const int32 InstanceParameterIndex,const UCustomizableObject * CustomizableObject,char const * CallingFunction)
```

AST · строки 1615–1621

```
1617 Вызывает UE_LOGF(LogMutable, Warning, "%s: Failed to find parameter (%ls) on CO (%ls). CO parameter index: (%d). COI parameter index: (%d)s", CallingFunction, *ParameterName, *GetNameSafe(CustomizableObject), ObjectParameterIndex, InstanceParameterIndex )
```

<a id="sym-517941"></a>

## FCustomizableObjectInstanceDescriptor::GetIntParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 1624 · function

```
const FString & FCustomizableObjectInstanceDescriptor::GetIntParameterSelectedOption(const FString & ParamName,const int32 RangeIndex) const
```

Границы Ctags · строки 1624–1656

```
1626 Если (!CustomizableObject)
1628   Вызывает CustomizableObjectNullErrorMessage()
1629   Возвращает FCustomizableObjectBoolParameterValue::DEFAULT_PARAMETER_VALUE_NAME
1632 Объявляет — const int32 ParameterIndexInObject = CustomizableObject->GetPrivate()->FindParameter(ParamName);
1633 Объявляет — const int32 ParameterIndexInInstance = FindTypedParameterIndex(ParamName, EMutableParameterType::Int);
1635 Если (ParameterIndexInObject >= 0 && IntParameters.IsValidIndex(ParameterIndexInInstance))
1639   Объявляет — bool bIsMultidimensional = CustomizableObject->GetPrivate()->IsParameterMultidimensional(ParameterIndexInObject);
1640   Если (!bIsMultidimensional || RangeIndex == INDEX_NONE)
1642     Возвращает IntParameters[ParameterIndexInInstance].ParameterValueName
1644   Иначе
1646     Если (IntParameters[ParameterIndexInInstance].ParameterRangeValueNames.IsValidIndex(RangeIndex))
1648       Возвращает IntParameters[ParameterIndexInInstance].ParameterRangeValueNames[RangeIndex]
1653 Вызывает LogParameterNotFoundWarning(ParamName, ParameterIndexInObject, ParameterIndexInInstance, CustomizableObject, __FUNCTION__)
1655 Возвращает FCustomizableObjectBoolParameterValue::DEFAULT_PARAMETER_VALUE_NAME
```

<a id="sym-517942"></a>

## FCustomizableObjectInstanceDescriptor::SetIntParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 1659 · function

```
void FCustomizableObjectInstanceDescriptor::SetIntParameterSelectedOption(const int32 ParameterIndexInInstance,const FString & SelectedOption,const int32 RangeIndex)
```

AST · строки 1659–1714

```
1661 Если (!CustomizableObject)
1663   Вызывает CustomizableObjectNullErrorMessage()
1664   Завершает вызов без значения
1667 Вызывает RETURN_ON_UNCOMPILED_CO(CustomizableObject, TEXT("Error: Cannot set Int parameter "))
1669 Объявляет — const int32 ParameterIndexInObject = IntParameters.IsValidIndex(ParameterIndexInInstance) ? CustomizableObject->GetPrivate()->FindParameter(IntParameters[ParameterIndexInInstance].ParameterName) : INDEX_NONE;
1671 Если (ParameterIndexInObject < 0 || ParameterIndexInInstance < 0)
1674   Вызывает LogParameterNotFoundWarning(TEXT("Unknown Int Parmeter"), ParameterIndexInObject, ParameterIndexInInstance, CustomizableObject, __FUNCTION__)
1675   Завершает вызов без значения
1678 Объявляет — const bool bValid = SelectedOption == TEXT("None") || CustomizableObject->GetPrivate()->FindIntParameterValue(ParameterIndexInObject, SelectedOption) >= 0;
1679 Если (!bValid)
1681   Ветка препроцессора — #if !UE_BUILD_SHIPPING
1682     Объявляет — const FString Message = FString::Printf( TEXT("Tried to set the invalid value [%s] to parameter [%d, %s]! Value index=[%d]. Correct values=[%s]."), *SelectedOption, ParameterIndexInObject, *IntParameters[ParameterIndexInInstance].ParameterName, CustomizableObject->GetPrivate()->FindIntParameterValue(ParameterIndexInObject, SelectedOption), *GetAvailableOptionsString(*CustomizableObject, ParameterIndexInObject) );
1689     Вызывает UE_LOGF(LogMutable, Error, "%ls", *Message)
1691   Завершает вызов без значения
1696 Объявляет — bool bIsMultidimensional = CustomizableObject->GetPrivate()->IsParameterMultidimensional(ParameterIndexInObject);
1697 Если (!bIsMultidimensional || RangeIndex == INDEX_NONE)
1699   Записывает в IntParameters[ParameterIndexInInstance].ParameterValueName значение SelectedOption
1701 Иначе
1704   Если (!IntParameters[ParameterIndexInInstance].ParameterRangeValueNames.IsValidIndex(RangeIndex))
1706     Объявляет — const int32 InsertionIndex = IntParameters[ParameterIndexInInstance].ParameterRangeValueNames.Num();
1707     Объявляет — const int32 NumInsertedElements = RangeIndex + 1 - InsertionIndex;
1708     Вызывает IntParameters[ParameterIndexInInstance].ParameterRangeValueNames.InsertDefaulted(InsertionIndex, NumInsertedElements)
1711   Вызывает check(IntParameters[ParameterIndexInInstance].ParameterRangeValueNames.IsValidIndex(RangeIndex))
1712   Записывает в IntParameters[ParameterIndexInInstance].ParameterRangeValueNames[RangeIndex] значение SelectedOption
```

<a id="sym-517943"></a>

## FCustomizableObjectInstanceDescriptor::SetIntParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 1717 · function

```
void FCustomizableObjectInstanceDescriptor::SetIntParameterSelectedOption(const FString & ParamName,const FString & SelectedOptionName,const int32 RangeIndex)
```

AST · строки 1717–1736

```
1719 Если (!CustomizableObject)
1721   Вызывает CustomizableObjectNullErrorMessage()
1722   Завершает вызов без значения
1725 Вызывает RETURN_ON_UNCOMPILED_CO(CustomizableObject, TEXT("Error: Cannot set Int parameter "))
1727 Объявляет — const int32 ParamIndexInInstance = FindTypedParameterIndex(ParamName, EMutableParameterType::Int);
1728 Если (ParamIndexInInstance == INDEX_NONE)
1731   Вызывает LogParameterNotFoundWarning(ParamName, ParamIndexInInstance, ParamIndexInInstance, CustomizableObject, __FUNCTION__)
1732   Завершает вызов без значения
1735 Вызывает SetIntParameterSelectedOption(ParamIndexInInstance, SelectedOptionName, RangeIndex)
```

<a id="sym-517944"></a>

## FCustomizableObjectInstanceDescriptor::GetFloatParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 1739 · function

```
float FCustomizableObjectInstanceDescriptor::GetFloatParameterSelectedOption(const FString & FloatParamName,const int32 RangeIndex) const
```

AST · строки 1739–1771

```
1741 Если (!CustomizableObject)
1743   Вызывает CustomizableObjectNullErrorMessage()
1744   Возвращает FCustomizableObjectFloatParameterValue::DEFAULT_PARAMETER_VALUE
1747 Объявляет — const int32 ParameterIndexInObject = CustomizableObject->GetPrivate()->FindParameter(FloatParamName);
1748 Объявляет — const int32 FloatParamIndex = FindTypedParameterIndex(FloatParamName, EMutableParameterType::Float);
1750 Если (ParameterIndexInObject >= 0 && FloatParameters.IsValidIndex(FloatParamIndex))
1754   Объявляет — bool bIsMultidimensional = CustomizableObject->GetPrivate()->IsParameterMultidimensional(ParameterIndexInObject);
1755   Если (!bIsMultidimensional || RangeIndex == INDEX_NONE)
1757     Возвращает FloatParameters[FloatParamIndex].ParameterValue
1759   Иначе
1761     Если (FloatParameters[FloatParamIndex].ParameterRangeValues.IsValidIndex(RangeIndex))
1763       Возвращает FloatParameters[FloatParamIndex].ParameterRangeValues[RangeIndex]
1768 Вызывает LogParameterNotFoundWarning(FloatParamName, ParameterIndexInObject, FloatParamIndex, CustomizableObject, __FUNCTION__)
1770 Возвращает FCustomizableObjectFloatParameterValue::DEFAULT_PARAMETER_VALUE
```

<a id="sym-517945"></a>

## FCustomizableObjectInstanceDescriptor::SetFloatParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 1774 · function

```
void FCustomizableObjectInstanceDescriptor::SetFloatParameterSelectedOption(const FString & FloatParamName,const float FloatValue,const int32 RangeIndex)
```

AST · строки 1774–1813

```
1776 Если (!CustomizableObject)
1778   Вызывает CustomizableObjectNullErrorMessage()
1779   Завершает вызов без значения
1782 Вызывает RETURN_ON_UNCOMPILED_CO(CustomizableObject, TEXT("Error: Cannot set Int parameter "))
1784 Объявляет — const int32 ParameterIndexInObject = CustomizableObject->GetPrivate()->FindParameter(FloatParamName);
1785 Объявляет — const int32 ParameterIndexInInstance = FindTypedParameterIndex(FloatParamName, EMutableParameterType::Float);
1787 Если (ParameterIndexInObject < 0 || ParameterIndexInInstance < 0)
1790   Вызывает LogParameterNotFoundWarning(FloatParamName, ParameterIndexInObject, ParameterIndexInInstance, CustomizableObject, __FUNCTION__)
1791   Завершает вызов без значения
1796 Объявляет — bool bIsMultidimensional = CustomizableObject->GetPrivate()->IsParameterMultidimensional(ParameterIndexInObject);
1797 Если (!bIsMultidimensional || RangeIndex == INDEX_NONE)
1799   Записывает в FloatParameters[ParameterIndexInInstance].ParameterValue значение FloatValue
1801 Иначе
1803   Если (!FloatParameters[ParameterIndexInInstance].ParameterRangeValues.IsValidIndex(RangeIndex))
1805     Объявляет — const int32 InsertionIndex = FloatParameters[ParameterIndexInInstance].ParameterRangeValues.Num();
1806     Объявляет — const int32 NumInsertedElements = RangeIndex + 1 - FloatParameters[ParameterIndexInInstance].ParameterRangeValues.Num();
1807     Вызывает FloatParameters[ParameterIndexInInstance].ParameterRangeValues.InsertDefaulted(InsertionIndex, NumInsertedElements)
1810   Вызывает check(FloatParameters[ParameterIndexInInstance].ParameterRangeValues.IsValidIndex(RangeIndex))
1811   Записывает в FloatParameters[ParameterIndexInInstance].ParameterRangeValues[RangeIndex] значение FloatValue
```

<a id="sym-517946"></a>

## FCustomizableObjectInstanceDescriptor::GetTextureParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 1816 · function

```
UTexture * FCustomizableObjectInstanceDescriptor::GetTextureParameterSelectedOption(const FString & TextureParamName,const int32 RangeIndex) const
```

AST · строки 1816–1848

```
1818 Если (!CustomizableObject)
1820   Вызывает CustomizableObjectNullErrorMessage()
1821   Возвращает nullptr
1824 Объявляет — const int32 ParameterIndexInObject = CustomizableObject->GetPrivate()->FindParameter(TextureParamName);
1825 Объявляет — const int32 ParameterIndexInInstance = FindTypedParameterIndex(TextureParamName, EMutableParameterType::Texture);
1827 Если (ParameterIndexInObject >= 0 && ParameterIndexInInstance >= 0)
1831   Объявляет — bool bIsMultidimensional = CustomizableObject->GetPrivate()->IsParameterMultidimensional(ParameterIndexInObject);
1832   Если (!bIsMultidimensional || RangeIndex == INDEX_NONE)
1834     Возвращает TextureParameters[ParameterIndexInInstance].ParameterValue
1836   Иначе
1838     Если (TextureParameters[ParameterIndexInInstance].ParameterRangeValues.IsValidIndex(RangeIndex))
1840       Возвращает TextureParameters[ParameterIndexInInstance].ParameterRangeValues[RangeIndex]
1845 Вызывает LogParameterNotFoundWarning(TextureParamName, ParameterIndexInObject, ParameterIndexInInstance, CustomizableObject, __FUNCTION__)
1847 Возвращает nullptr
```

<a id="sym-517947"></a>

## FCustomizableObjectInstanceDescriptor::SetTextureParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 1851 · function

```
void FCustomizableObjectInstanceDescriptor::SetTextureParameterSelectedOption(const FString & TextureParamName,UTexture * TextureValue,const int32 RangeIndex)
```

AST · строки 1851–1890

```
1853 Если (!CustomizableObject)
1855   Вызывает CustomizableObjectNullErrorMessage()
1856   Завершает вызов без значения
1859 Вызывает RETURN_ON_UNCOMPILED_CO(CustomizableObject, TEXT("Error: Cannot set Texture parameter "))
1861 Объявляет — const int32 ParameterIndexInObject = CustomizableObject->GetPrivate()->FindParameter(TextureParamName);
1862 Объявляет — const int32 ParameterIndexInInstance = FindTypedParameterIndex(TextureParamName, EMutableParameterType::Texture);
1864 Если (ParameterIndexInObject < 0 || ParameterIndexInInstance < 0)
1867   Вызывает LogParameterNotFoundWarning(TextureParamName, ParameterIndexInObject, ParameterIndexInInstance, CustomizableObject, __FUNCTION__)
1868   Завершает вызов без значения
1873 Объявляет — bool bIsMultidimensional = CustomizableObject->GetPrivate()->IsParameterMultidimensional(ParameterIndexInObject);
1874 Если (!bIsMultidimensional || RangeIndex == INDEX_NONE)
1876   Записывает в TextureParameters[ParameterIndexInInstance].ParameterValue значение TextureValue
1878 Иначе
1880   Если (!TextureParameters[ParameterIndexInInstance].ParameterRangeValues.IsValidIndex(RangeIndex))
1882     Объявляет — const int32 InsertionIndex = TextureParameters[ParameterIndexInInstance].ParameterRangeValues.Num();
1883     Объявляет — const int32 NumInsertedElements = RangeIndex + 1 - TextureParameters[ParameterIndexInInstance].ParameterRangeValues.Num();
1884     Вызывает TextureParameters[ParameterIndexInInstance].ParameterRangeValues.InsertDefaulted(InsertionIndex, NumInsertedElements)
1887   Вызывает check(TextureParameters[ParameterIndexInInstance].ParameterRangeValues.IsValidIndex(RangeIndex))
1888   Записывает в TextureParameters[ParameterIndexInInstance].ParameterRangeValues[RangeIndex] значение TextureValue
```

<a id="sym-517948"></a>

## FCustomizableObjectInstanceDescriptor::GetSkeletalMeshParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 1893 · function

```
USkeletalMesh * FCustomizableObjectInstanceDescriptor::GetSkeletalMeshParameterSelectedOption(const FString & SkeletalMeshParamName,int32 RangeIndex) const
```

AST · строки 1893–1925

```
1895 Если (!CustomizableObject)
1897   Вызывает CustomizableObjectNullErrorMessage()
1898   Возвращает nullptr
1901 Объявляет — const int32 ParameterIndexInObject = CustomizableObject->GetPrivate()->FindParameter(SkeletalMeshParamName);
1902 Объявляет — const int32 ParameterIndexInInstance = FindTypedParameterIndex(SkeletalMeshParamName, EMutableParameterType::SkeletalMesh);
1904 Если (ParameterIndexInObject >= 0 && ParameterIndexInInstance >= 0)
1908   Объявляет — bool bIsMultidimensional = CustomizableObject->GetPrivate()->IsParameterMultidimensional(ParameterIndexInObject);
1909   Если (!bIsMultidimensional || RangeIndex == INDEX_NONE)
1911     Возвращает SkeletalMeshParameters[ParameterIndexInInstance].ParameterValue
1913   Иначе
1915     Если (SkeletalMeshParameters[ParameterIndexInInstance].ParameterRangeValues.IsValidIndex(RangeIndex))
1917       Возвращает SkeletalMeshParameters[ParameterIndexInInstance].ParameterRangeValues[RangeIndex]
1922 Вызывает LogParameterNotFoundWarning(SkeletalMeshParamName, ParameterIndexInObject, ParameterIndexInInstance, CustomizableObject, __FUNCTION__)
1924 Возвращает nullptr
```

<a id="sym-517949"></a>

## FCustomizableObjectInstanceDescriptor::SetSkeletalMeshParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 1928 · function

```
void FCustomizableObjectInstanceDescriptor::SetSkeletalMeshParameterSelectedOption(const FString & SkeletalMeshParamName,USkeletalMesh * SkeletalMeshValue,int32 RangeIndex)
```

AST · строки 1928–1967

```
1930 Если (!CustomizableObject)
1932   Вызывает CustomizableObjectNullErrorMessage()
1933   Завершает вызов без значения
1936 Вызывает RETURN_ON_UNCOMPILED_CO(CustomizableObject, TEXT("Error: Cannot set Skeletal Mesh parameter "))
1938 Объявляет — const int32 ParameterIndexInObject = CustomizableObject->GetPrivate()->FindParameter(SkeletalMeshParamName);
1939 Объявляет — const int32 ParameterIndexInInstance = FindTypedParameterIndex(SkeletalMeshParamName, EMutableParameterType::SkeletalMesh);
1941 Если (ParameterIndexInObject < 0 || ParameterIndexInInstance < 0)
1944   Вызывает LogParameterNotFoundWarning(SkeletalMeshParamName, ParameterIndexInObject, ParameterIndexInInstance, CustomizableObject, __FUNCTION__)
1945   Завершает вызов без значения
1950 Объявляет — bool bIsMultidimensional = CustomizableObject->GetPrivate()->IsParameterMultidimensional(ParameterIndexInObject);
1951 Если (!bIsMultidimensional || RangeIndex == INDEX_NONE)
1953   Записывает в SkeletalMeshParameters[ParameterIndexInInstance].ParameterValue значение SkeletalMeshValue
1955 Иначе
1957   Если (!SkeletalMeshParameters[ParameterIndexInInstance].ParameterRangeValues.IsValidIndex(RangeIndex))
1959     Объявляет — const int32 InsertionIndex = SkeletalMeshParameters[ParameterIndexInInstance].ParameterRangeValues.Num();
1960     Объявляет — const int32 NumInsertedElements = RangeIndex + 1 - SkeletalMeshParameters[ParameterIndexInInstance].ParameterRangeValues.Num();
1961     Вызывает SkeletalMeshParameters[ParameterIndexInInstance].ParameterRangeValues.InsertDefaulted(InsertionIndex, NumInsertedElements)
1964   Вызывает check(SkeletalMeshParameters[ParameterIndexInInstance].ParameterRangeValues.IsValidIndex(RangeIndex))
1965   Записывает в SkeletalMeshParameters[ParameterIndexInInstance].ParameterRangeValues[RangeIndex] значение SkeletalMeshValue
```

<a id="sym-517950"></a>

## FCustomizableObjectInstanceDescriptor::GetMaterialParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 1970 · function

```
UMaterialInterface * FCustomizableObjectInstanceDescriptor::GetMaterialParameterSelectedOption(const FString & MaterialParamName,int32 RangeIndex) const
```

AST · строки 1970–2002

```
1972 Если (!CustomizableObject)
1974   Вызывает CustomizableObjectNullErrorMessage()
1975   Возвращает nullptr
1978 Объявляет — const int32 ParameterIndexInObject = CustomizableObject->GetPrivate()->FindParameter(MaterialParamName);
1979 Объявляет — const int32 ParameterIndexInInstance = FindTypedParameterIndex(MaterialParamName, EMutableParameterType::Material);
1981 Если (ParameterIndexInObject >= 0 && ParameterIndexInInstance >= 0)
1985   Объявляет — bool bIsMultidimensional = CustomizableObject->GetPrivate()->IsParameterMultidimensional(ParameterIndexInObject);
1986   Если (!bIsMultidimensional || RangeIndex == INDEX_NONE)
1988     Возвращает MaterialParameters[ParameterIndexInInstance].ParameterValue
1990   Иначе
1992     Если (MaterialParameters[ParameterIndexInInstance].ParameterRangeValues.IsValidIndex(RangeIndex))
1994       Возвращает MaterialParameters[ParameterIndexInInstance].ParameterRangeValues[RangeIndex]
1999 Вызывает LogParameterNotFoundWarning(MaterialParamName, ParameterIndexInObject, ParameterIndexInInstance, CustomizableObject, __FUNCTION__)
2001 Возвращает nullptr
```

<a id="sym-517951"></a>

## FCustomizableObjectInstanceDescriptor::SetMaterialParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 2005 · function

```
void FCustomizableObjectInstanceDescriptor::SetMaterialParameterSelectedOption(const FString & MaterialParamName,UMaterialInterface * MaterialValue,int32 RangeIndex)
```

AST · строки 2005–2044

```
2007 Если (!CustomizableObject)
2009   Вызывает CustomizableObjectNullErrorMessage()
2010   Завершает вызов без значения
2013 Вызывает RETURN_ON_UNCOMPILED_CO(CustomizableObject, TEXT("Error: Cannot set Material parameter "))
2015 Объявляет — const int32 ParameterIndexInObject = CustomizableObject->GetPrivate()->FindParameter(MaterialParamName);
2016 Объявляет — const int32 ParameterIndexInInstance = FindTypedParameterIndex(MaterialParamName, EMutableParameterType::Material);
2018 Если (ParameterIndexInObject < 0 || ParameterIndexInInstance < 0)
2021   Вызывает LogParameterNotFoundWarning(MaterialParamName, ParameterIndexInObject, ParameterIndexInInstance, CustomizableObject, __FUNCTION__)
2022   Завершает вызов без значения
2027 Объявляет — bool bIsMultidimensional = CustomizableObject->GetPrivate()->IsParameterMultidimensional(ParameterIndexInObject);
2028 Если (!bIsMultidimensional || RangeIndex == INDEX_NONE)
2030   Записывает в MaterialParameters[ParameterIndexInInstance].ParameterValue значение MaterialValue
2032 Иначе
2034   Если (!MaterialParameters[ParameterIndexInInstance].ParameterRangeValues.IsValidIndex(RangeIndex))
2036     Объявляет — const int32 InsertionIndex = MaterialParameters[ParameterIndexInInstance].ParameterRangeValues.Num();
2037     Объявляет — const int32 NumInsertedElements = RangeIndex + 1 - MaterialParameters[ParameterIndexInInstance].ParameterRangeValues.Num();
2038     Вызывает MaterialParameters[ParameterIndexInInstance].ParameterRangeValues.InsertDefaulted(InsertionIndex, NumInsertedElements)
2041   Вызывает check(MaterialParameters[ParameterIndexInInstance].ParameterRangeValues.IsValidIndex(RangeIndex))
2042   Записывает в MaterialParameters[ParameterIndexInInstance].ParameterRangeValues[RangeIndex] значение MaterialValue
```

<a id="sym-517952"></a>

## FCustomizableObjectInstanceDescriptor::GetExternalTypeParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 2047 · function

```
FInstancedStruct FCustomizableObjectInstanceDescriptor::GetExternalTypeParameterSelectedOption(const FString & ExternalTypeParameterName,int32 RangeIndex) const
```

AST · строки 2047–2079

```
2049 Если (!CustomizableObject)
2051   Вызывает CustomizableObjectNullErrorMessage()
2052   Возвращает FCustomizableObjectExternalTypeParameterValue::DEFAULT_PARAMETER_VALUE
2055 Объявляет — const int32 ParameterIndexInObject = CustomizableObject->GetPrivate()->FindParameter(ExternalTypeParameterName);
2056 Объявляет — const int32 ExternalTypeParamIndex = FindTypedParameterIndex(ExternalTypeParameterName, EMutableParameterType::InstancedStruct);
2058 Если (ParameterIndexInObject >= 0 && ExternalTypeParameters.IsValidIndex(ExternalTypeParamIndex))
2062   Объявляет — bool bIsMultidimensional = CustomizableObject->GetPrivate()->IsParameterMultidimensional(ParameterIndexInObject);
2063   Если (!bIsMultidimensional || RangeIndex == INDEX_NONE)
2065     Возвращает ExternalTypeParameters[ExternalTypeParamIndex].ParameterValue
2067   Иначе
2069     Если (ExternalTypeParameters[ExternalTypeParamIndex].ParameterRangeValues.IsValidIndex(RangeIndex))
2071       Возвращает ExternalTypeParameters[ExternalTypeParamIndex].ParameterRangeValues[RangeIndex]
2076 Вызывает LogParameterNotFoundWarning(ExternalTypeParameterName, ParameterIndexInObject, ExternalTypeParamIndex, CustomizableObject, __FUNCTION__)
2078 Возвращает FCustomizableObjectExternalTypeParameterValue::DEFAULT_PARAMETER_VALUE
```

<a id="sym-517953"></a>

## FCustomizableObjectInstanceDescriptor::SetExternalTypeParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 2082 · function

```
void FCustomizableObjectInstanceDescriptor::SetExternalTypeParameterSelectedOption(const FString & ExternalTypeParamName,const FInstancedStruct & ExternalTypeValue,int32 RangeIndex)
```

AST · строки 2082–2128

```
2084 Если (!CustomizableObject)
2086   Вызывает CustomizableObjectNullErrorMessage()
2087   Завершает вызов без значения
2090 Вызывает RETURN_ON_UNCOMPILED_CO(CustomizableObject, TEXT("Error: Cannot set Int parameter "))
2092 Объявляет — const int32 ParameterIndexInObject = CustomizableObject->GetPrivate()->FindParameter(ExternalTypeParamName);
2093 Объявляет — const int32 ParameterIndexInInstance = FindTypedParameterIndex(ExternalTypeParamName, EMutableParameterType::InstancedStruct);
2095 Если (ParameterIndexInObject < 0 || ParameterIndexInInstance < 0)
2098   Вызывает LogParameterNotFoundWarning(ExternalTypeParamName, ParameterIndexInObject, ParameterIndexInInstance, CustomizableObject, __FUNCTION__)
2099   Завершает вызов без значения
2102 Объявляет — const UModelResources& ModelResources = CustomizableObject->GetPrivate()->GetModelResourcesChecked();
2103 Если (!ExternalTypeValue.GetScriptStruct()->IsChildOf(ModelResources.ExternalTypeParameterDefaultValues[ExternalTypeParamName].GetScriptStruct()))
2105   Вызывает UE_LOGF(LogMutable, Error, "External Parameter %ls incorrect type.", *ExternalTypeParamName)
2106   Завершает вызов без значения
2111 Объявляет — bool bIsMultidimensional = CustomizableObject->GetPrivate()->IsParameterMultidimensional(ParameterIndexInObject);
2112 Если (!bIsMultidimensional || RangeIndex == INDEX_NONE)
2114   Записывает в ExternalTypeParameters[ParameterIndexInInstance].ParameterValue значение ExternalTypeValue
2116 Иначе
2118   Если (!ExternalTypeParameters[ParameterIndexInInstance].ParameterRangeValues.IsValidIndex(RangeIndex))
2120     Объявляет — const int32 InsertionIndex = ExternalTypeParameters[ParameterIndexInInstance].ParameterRangeValues.Num();
2121     Объявляет — const int32 NumInsertedElements = RangeIndex + 1 - ExternalTypeParameters[ParameterIndexInInstance].ParameterRangeValues.Num();
2122     Вызывает ExternalTypeParameters[ParameterIndexInInstance].ParameterRangeValues.InsertDefaulted(InsertionIndex, NumInsertedElements)
2125   Вызывает check(ExternalTypeParameters[ParameterIndexInInstance].ParameterRangeValues.IsValidIndex(RangeIndex))
2126   Записывает в ExternalTypeParameters[ParameterIndexInInstance].ParameterRangeValues[RangeIndex] значение ExternalTypeValue
```

<a id="sym-517954"></a>

## FCustomizableObjectInstanceDescriptor::GetVectorParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 2131 · function

```
FVector4f FCustomizableObjectInstanceDescriptor::GetVectorParameterSelectedOption(const FString & VectorParamName) const
```

AST · строки 2131–2150

```
2133 Если (!CustomizableObject)
2135   Вызывает CustomizableObjectNullErrorMessage()
2136   Возвращает FCustomizableObjectVectorParameterValue::DEFAULT_PARAMETER_VALUE
2139 Объявляет — const int32 ParameterIndexInObject = CustomizableObject->GetPrivate()->FindParameter(VectorParamName);
2140 Объявляет — const int32 VectorParamIndex = FindTypedParameterIndex(VectorParamName, EMutableParameterType::Color);
2142 Если (VectorParamIndex == INDEX_NONE)
2144   Вызывает LogParameterNotFoundWarning(VectorParamName, ParameterIndexInObject, VectorParamIndex, CustomizableObject, __FUNCTION__)
2145   Возвращает FCustomizableObjectVectorParameterValue::DEFAULT_PARAMETER_VALUE
2149 Возвращает VectorParameters.IsValidIndex(VectorParamIndex) ? VectorParameters[VectorParamIndex].ParameterValue : FCustomizableObjectVectorParameterValue::DEFAULT_PARAMETER_VALUE
```

<a id="sym-517955"></a>

## FCustomizableObjectInstanceDescriptor::SetVectorParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 2153 · function

```
void FCustomizableObjectInstanceDescriptor::SetVectorParameterSelectedOption(const FString & VectorParamName,const FVector4f & VectorValue)
```

AST · строки 2153–2174

```
2155 Если (!CustomizableObject)
2157   Вызывает CustomizableObjectNullErrorMessage()
2158   Завершает вызов без значения
2161 Вызывает RETURN_ON_UNCOMPILED_CO(CustomizableObject, TEXT("Error: Cannot set Int parameter "))
2163 Объявляет — const int32 ParameterIndexInObject = CustomizableObject->GetPrivate()->FindParameter(VectorParamName);
2164 Объявляет — const int32 ParameterIndexInInstance = FindTypedParameterIndex(VectorParamName, EMutableParameterType::Color);
2166 Если (ParameterIndexInObject < 0 || ParameterIndexInInstance < 0)
2169   Вызывает LogParameterNotFoundWarning(VectorParamName, ParameterIndexInObject, ParameterIndexInInstance, CustomizableObject, __FUNCTION__)
2170   Завершает вызов без значения
2173 Записывает в VectorParameters[ParameterIndexInInstance].ParameterValue значение VectorValue
```

<a id="sym-517956"></a>

## FCustomizableObjectInstanceDescriptor::GetTransformParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 2177 · function

```
FTransform FCustomizableObjectInstanceDescriptor::GetTransformParameterSelectedOption(const FString & TransformParamName) const
```

AST · строки 2177–2196

```
2179 Если (!CustomizableObject)
2181   Вызывает CustomizableObjectNullErrorMessage()
2182   Возвращает FCustomizableObjectTransformParameterValue::DEFAULT_PARAMETER_VALUE
2185 Объявляет — const int32 ParameterIndexInObject = CustomizableObject->GetPrivate()->FindParameter(TransformParamName);
2186 Объявляет — const int32 TransformParamIndex = FindTypedParameterIndex(TransformParamName, EMutableParameterType::Transform);
2188 Если (TransformParamIndex == INDEX_NONE)
2190   Вызывает LogParameterNotFoundWarning(TransformParamName, ParameterIndexInObject, TransformParamIndex, CustomizableObject, __FUNCTION__)
2191   Возвращает FCustomizableObjectTransformParameterValue::DEFAULT_PARAMETER_VALUE
2195 Возвращает TransformParameters.IsValidIndex(TransformParamIndex) ? TransformParameters[TransformParamIndex].ParameterValue : FTransform::Identity
```

<a id="sym-517957"></a>

## FCustomizableObjectInstanceDescriptor::SetTransformParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 2198 · function

```
void FCustomizableObjectInstanceDescriptor::SetTransformParameterSelectedOption(const FString & TransformParamName,const FTransform & TransformValue)
```

AST · строки 2198–2220

```
2200 Если (!CustomizableObject)
2202   Вызывает CustomizableObjectNullErrorMessage()
2203   Завершает вызов без значения
2206 Вызывает RETURN_ON_UNCOMPILED_CO(CustomizableObject, TEXT("Error: Cannot set Transform parameter "))
2208 Объявляет — const int32 ParameterIndexInObject = CustomizableObject->GetPrivate()->FindParameter(TransformParamName);
2209 Объявляет — const int32 ParameterIndexInInstance = FindTypedParameterIndex(TransformParamName, EMutableParameterType::Transform);
2211 Если (ParameterIndexInObject < 0 || ParameterIndexInInstance < 0)
2214   Вызывает LogParameterNotFoundWarning(TransformParamName, ParameterIndexInObject, ParameterIndexInInstance, CustomizableObject, __FUNCTION__)
2215   Завершает вызов без значения
2219 Записывает в TransformParameters[ParameterIndexInInstance].ParameterValue значение TransformValue
```

<a id="sym-517958"></a>

## FCustomizableObjectInstanceDescriptor::GetBoolParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 2223 · function

```
bool FCustomizableObjectInstanceDescriptor::GetBoolParameterSelectedOption(const FString & BoolParamName) const
```

AST · строки 2223–2241

```
2225 Если (!CustomizableObject)
2227   Вызывает CustomizableObjectNullErrorMessage()
2228   Возвращает FCustomizableObjectBoolParameterValue::DEFAULT_PARAMETER_VALUE
2231 Объявляет — const int32 ParameterIndexInObject = CustomizableObject->GetPrivate()->FindParameter(BoolParamName);
2232 Объявляет — const int32 BoolParamIndex = FindTypedParameterIndex(BoolParamName, EMutableParameterType::Bool);
2234 Если (BoolParamIndex == INDEX_NONE)
2236   Вызывает LogParameterNotFoundWarning(BoolParamName, ParameterIndexInObject, BoolParamIndex, CustomizableObject, __FUNCTION__)
2237   Возвращает FCustomizableObjectBoolParameterValue::DEFAULT_PARAMETER_VALUE
2240 Возвращает BoolParameters[BoolParamIndex].ParameterValue
```

<a id="sym-517959"></a>

## FCustomizableObjectInstanceDescriptor::SetBoolParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 2244 · function

```
void FCustomizableObjectInstanceDescriptor::SetBoolParameterSelectedOption(const FString & BoolParamName,const bool BoolValue)
```

AST · строки 2244–2265

```
2246 Если (!CustomizableObject)
2248   Вызывает CustomizableObjectNullErrorMessage()
2249   Завершает вызов без значения
2252 Вызывает RETURN_ON_UNCOMPILED_CO(CustomizableObject, TEXT("Error: Cannot set Int parameter "))
2254 Объявляет — const int32 ParameterIndexInObject = CustomizableObject->GetPrivate()->FindParameter(BoolParamName);
2255 Объявляет — const int32 ParameterIndexInInstance = FindTypedParameterIndex(BoolParamName, EMutableParameterType::Bool);
2257 Если (ParameterIndexInObject < 0 || ParameterIndexInInstance < 0)
2260   Вызывает LogParameterNotFoundWarning(BoolParamName, ParameterIndexInObject, ParameterIndexInInstance, CustomizableObject, __FUNCTION__)
2261   Завершает вызов без значения
2264 Записывает в BoolParameters[ParameterIndexInInstance].ParameterValue значение BoolValue
```

<a id="sym-517960"></a>

## FCustomizableObjectInstanceDescriptor::SetProjectorParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 2268 · function

```
void FCustomizableObjectInstanceDescriptor::SetProjectorParameterSelectedOption(const FString & ProjectorParamName,const FCustomizableObjectProjector & ProjectorValue,const int32 RangeIndex)
```

AST с фрагментами · строки 2268–2318

```
2270 Если (!CustomizableObject)
2272   Вызывает CustomizableObjectNullErrorMessage()
2273   Завершает вызов без значения
2276 Вызывает RETURN_ON_UNCOMPILED_CO(CustomizableObject, TEXT("Error: Cannot set Projector parameter "))
2278 Объявляет — const int32 ParameterIndexInObject = CustomizableObject->GetPrivate()->FindParameter(ProjectorParamName);
2279 Объявляет — const int32 ParameterIndexInInstance = FindTypedParameterIndex(ProjectorParamName, EMutableParameterType::Projector);
2281 Если (ParameterIndexInObject < 0 || ParameterIndexInInstance < 0)
2284   Вызывает LogParameterNotFoundWarning(ProjectorParamName, ParameterIndexInObject, ParameterIndexInInstance, CustomizableObject, __FUNCTION__)
2285   Завершает вызов без значения
2289 Объявляет — FCustomizableObjectProjectorParameterValue& ProjectorParameter = ProjectorParameters[ParameterIndexInInstance];
2290 Если (ProjectorValue.ProjectionType != ProjectorParameter.Value.ProjectionType)
2292   Вызывает UE_LOGF(LogMutable, Warning, "Changing the Projection type is not allowed once the CO has been compiled. In order to change it update the CO Projector Parameter settings and recompile the CO.")
2296 Объявляет — FCustomizableObjectProjector ProjectorData = ProjectorValue;
2297 Записывает в ProjectorData.ProjectionType значение ProjectorParameter.Value.ProjectionType
2301 Объявляет — bool bIsMultidimensional = CustomizableObject->GetPrivate()->IsParameterMultidimensional(ParameterIndexInObject);
2302 Если (!bIsMultidimensional || RangeIndex == INDEX_NONE)
2304   Записывает в ProjectorParameter.Value значение ProjectorData
2306 Иначе
2308   Если (!ProjectorParameter.RangeValues.IsValidIndex(RangeIndex))
2310     Объявляет — const int32 InsertionIndex = ProjectorParameter.RangeValues.Num();
2311     Объявляет — const int32 NumInsertedElements = RangeIndex + 1 - ProjectorParameter.RangeValues.Num();
2312     Вызывает ProjectorParameter.RangeValues.InsertDefaulted(InsertionIndex, NumInsertedElements)
2315   Вызывает check(ProjectorParameter.RangeValues.IsValidIndex(RangeIndex))
2316   Записывает в ProjectorParameter.RangeValues[RangeIndex] значение ProjectorData
```

<a id="sym-517961"></a>

## FCustomizableObjectInstanceDescriptor::SetProjectorValue

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 2321 · function

```
void FCustomizableObjectInstanceDescriptor::SetProjectorValue(const FString & ProjectorParamName,const FVector & Pos,const FVector & Direction,const FVector & Up,const FVector & Scale,const float Angle,const int32 RangeIndex)
```

AST · строки 2321–2334

```
2326 Объявляет — FCustomizableObjectProjector ProjectorData = GetProjectorParameterSelectedOption(ProjectorParamName, RangeIndex);
2327 Записывает в ProjectorData.Position значение static_cast<FVector3f>(Pos)
2328 Записывает в ProjectorData.Direction значение static_cast<FVector3f>(Direction)
2329 Записывает в ProjectorData.Up значение static_cast<FVector3f>(Up)
2330 Записывает в ProjectorData.Scale значение static_cast<FVector3f>(Scale)
2331 Записывает в ProjectorData.Angle значение Angle
2333 Вызывает SetProjectorParameterSelectedOption(ProjectorParamName, ProjectorData, RangeIndex)
```

<a id="sym-517962"></a>

## FCustomizableObjectInstanceDescriptor::SetProjectorPosition

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 2337 · function

```
void FCustomizableObjectInstanceDescriptor::SetProjectorPosition(const FString & ProjectorParamName,const FVector & Pos,const int32 RangeIndex)
```

AST · строки 2337–2343

```
2339 Объявляет — FCustomizableObjectProjector ProjectorData = GetProjectorParameterSelectedOption(ProjectorParamName, RangeIndex);
2340 Записывает в ProjectorData.Position значение static_cast<FVector3f>(Pos)
2342 Вызывает SetProjectorParameterSelectedOption(ProjectorParamName, ProjectorData, RangeIndex)
```

<a id="sym-517963"></a>

## FCustomizableObjectInstanceDescriptor::SetProjectorDirection

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 2346 · function

```
void FCustomizableObjectInstanceDescriptor::SetProjectorDirection(const FString & ProjectorParamName,const FVector & Direction,int32 RangeIndex)
```

AST · строки 2346–2352

```
2348 Объявляет — FCustomizableObjectProjector ProjectorData = GetProjectorParameterSelectedOption(ProjectorParamName, RangeIndex);
2349 Записывает в ProjectorData.Direction значение static_cast<FVector3f>(Direction)
2351 Вызывает SetProjectorParameterSelectedOption(ProjectorParamName, ProjectorData, RangeIndex)
```

<a id="sym-517964"></a>

## FCustomizableObjectInstanceDescriptor::SetProjectorUp

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 2355 · function

```
void FCustomizableObjectInstanceDescriptor::SetProjectorUp(const FString & ProjectorParamName,const FVector & Up,int32 RangeIndex)
```

AST · строки 2355–2361

```
2357 Объявляет — FCustomizableObjectProjector ProjectorData = GetProjectorParameterSelectedOption(ProjectorParamName, RangeIndex);
2358 Записывает в ProjectorData.Up значение static_cast<FVector3f>(Up)
2360 Вызывает SetProjectorParameterSelectedOption(ProjectorParamName, ProjectorData, RangeIndex)
```

<a id="sym-517965"></a>

## FCustomizableObjectInstanceDescriptor::SetProjectorScale

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 2364 · function

```
void FCustomizableObjectInstanceDescriptor::SetProjectorScale(const FString & ProjectorParamName,const FVector & Scale,int32 RangeIndex)
```

AST · строки 2364–2370

```
2366 Объявляет — FCustomizableObjectProjector ProjectorData = GetProjectorParameterSelectedOption(ProjectorParamName, RangeIndex);
2367 Записывает в ProjectorData.Scale значение static_cast<FVector3f>(Scale)
2369 Вызывает SetProjectorParameterSelectedOption(ProjectorParamName, ProjectorData, RangeIndex)
```

<a id="sym-517966"></a>

## FCustomizableObjectInstanceDescriptor::SetProjectorAngle

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 2373 · function

```
void FCustomizableObjectInstanceDescriptor::SetProjectorAngle(const FString & ProjectorParamName,float Angle,int32 RangeIndex)
```

AST · строки 2373–2379

```
2375 Объявляет — FCustomizableObjectProjector ProjectorData = GetProjectorParameterSelectedOption(ProjectorParamName, RangeIndex);
2376 Записывает в ProjectorData.Angle значение Angle
2378 Вызывает SetProjectorParameterSelectedOption(ProjectorParamName, ProjectorData, RangeIndex)
```

<a id="sym-517967"></a>

## FCustomizableObjectInstanceDescriptor::GetProjectorValue

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 2382 · function

```
void FCustomizableObjectInstanceDescriptor::GetProjectorValue(const FString & ProjectorParamName,FVector & OutPos,FVector & OutDirection,FVector & OutUp,FVector & OutScale,float & OutAngle,ECustomizableObjectProjectorType & OutType,const int32 RangeIndex) const
```

AST · строки 2382–2395

```
2387 Объявляет — const FCustomizableObjectProjector ProjectorData = GetProjectorParameterSelectedOption(ProjectorParamName, RangeIndex);
2389 Записывает в OutPos значение static_cast<FVector>(ProjectorData.Position)
2390 Записывает в OutDirection значение static_cast<FVector>(ProjectorData.Direction)
2391 Записывает в OutUp значение static_cast<FVector>(ProjectorData.Up)
2392 Записывает в OutScale значение static_cast<FVector>(ProjectorData.Scale)
2393 Записывает в OutAngle значение ProjectorData.Angle
2394 Записывает в OutType значение ProjectorData.ProjectionType
```

<a id="sym-517968"></a>

## FCustomizableObjectInstanceDescriptor::GetProjectorValueF

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 2398 · function

```
void FCustomizableObjectInstanceDescriptor::GetProjectorValueF(const FString & ProjectorParamName,FVector3f & OutPos,FVector3f & OutDirection,FVector3f & OutUp,FVector3f & OutScale,float & OutAngle,ECustomizableObjectProjectorType & OutType,const int32 RangeIndex) const
```

AST · строки 2398–2411

```
2403 Объявляет — const FCustomizableObjectProjector ProjectorData = GetProjectorParameterSelectedOption(ProjectorParamName, RangeIndex);
2405 Записывает в OutPos значение ProjectorData.Position
2406 Записывает в OutDirection значение ProjectorData.Direction
2407 Записывает в OutUp значение ProjectorData.Up
2408 Записывает в OutScale значение ProjectorData.Scale
2409 Записывает в OutAngle значение ProjectorData.Angle
2410 Записывает в OutType значение ProjectorData.ProjectionType
```

<a id="sym-517969"></a>

## FCustomizableObjectInstanceDescriptor::GetProjectorPosition

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 2414 · function

```
FVector FCustomizableObjectInstanceDescriptor::GetProjectorPosition(const FString & ParamName,const int32 RangeIndex) const
```

AST · строки 2414–2419

```
2416 Объявляет — const FCustomizableObjectProjector ProjectorData = GetProjectorParameterSelectedOption(ParamName, RangeIndex);
2418 Возвращает static_cast<FVector>(ProjectorData.Position)
```

<a id="sym-517970"></a>

## FCustomizableObjectInstanceDescriptor::GetProjectorDirection

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 2422 · function

```
FVector FCustomizableObjectInstanceDescriptor::GetProjectorDirection(const FString & ParamName,const int32 RangeIndex) const
```

AST · строки 2422–2427

```
2424 Объявляет — const FCustomizableObjectProjector ProjectorData = GetProjectorParameterSelectedOption(ParamName, RangeIndex);
2426 Возвращает static_cast<FVector>(ProjectorData.Direction)
```

<a id="sym-517971"></a>

## FCustomizableObjectInstanceDescriptor::GetProjectorUp

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 2430 · function

```
FVector FCustomizableObjectInstanceDescriptor::GetProjectorUp(const FString & ParamName,const int32 RangeIndex) const
```

AST · строки 2430–2435

```
2432 Объявляет — const FCustomizableObjectProjector ProjectorData = GetProjectorParameterSelectedOption(ParamName, RangeIndex);
2434 Возвращает static_cast<FVector>(ProjectorData.Up)
```

<a id="sym-517972"></a>

## FCustomizableObjectInstanceDescriptor::GetProjectorScale

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 2438 · function

```
FVector FCustomizableObjectInstanceDescriptor::GetProjectorScale(const FString & ParamName,const int32 RangeIndex) const
```

AST · строки 2438–2443

```
2440 Объявляет — const FCustomizableObjectProjector ProjectorData = GetProjectorParameterSelectedOption(ParamName, RangeIndex);
2442 Возвращает static_cast<FVector>(ProjectorData.Scale)
```

<a id="sym-517973"></a>

## FCustomizableObjectInstanceDescriptor::GetProjectorAngle

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 2446 · function

```
float FCustomizableObjectInstanceDescriptor::GetProjectorAngle(const FString & ParamName,const int32 RangeIndex) const
```

AST · строки 2446–2451

```
2448 Объявляет — const FCustomizableObjectProjector ProjectorData = GetProjectorParameterSelectedOption(ParamName, RangeIndex);
2450 Возвращает ProjectorData.Angle
```

<a id="sym-517974"></a>

## FCustomizableObjectInstanceDescriptor::GetProjectorParameterType

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 2454 · function

```
ECustomizableObjectProjectorType FCustomizableObjectInstanceDescriptor::GetProjectorParameterType(const FString & ParamName,const int32 RangeIndex) const
```

AST · строки 2454–2459

```
2456 Объявляет — const FCustomizableObjectProjector ProjectorData = GetProjectorParameterSelectedOption(ParamName, RangeIndex);
2458 Возвращает ProjectorData.ProjectionType
```

<a id="sym-517975"></a>

## FCustomizableObjectInstanceDescriptor::GetProjectorParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 2462 · function

```
FCustomizableObjectProjector FCustomizableObjectInstanceDescriptor::GetProjectorParameterSelectedOption(const FString & ParamName,const int32 RangeIndex) const
```

AST · строки 2462–2491

```
2464 Если (!CustomizableObject)
2466   Вызывает CustomizableObjectNullErrorMessage()
2467   Возвращает FCustomizableObjectProjectorParameterValue::DEFAULT_PARAMETER_VALUE
2470 Объявляет — const int32 ParameterIndexInObject = CustomizableObject->GetPrivate()->FindParameter(ParamName);
2471 Объявляет — const int32 ParameterIndexInInstance = FindTypedParameterIndex(ParamName, EMutableParameterType::Projector);
2473 Если (ParameterIndexInObject >= 0 && ParameterIndexInInstance >= 0)
2477   Объявляет — bool bIsMultidimensional = CustomizableObject->GetPrivate()->IsParameterMultidimensional(ParameterIndexInObject);
2478   Если (!bIsMultidimensional || RangeIndex == INDEX_NONE)
2480     Возвращает ProjectorParameters[ParameterIndexInInstance].Value
2482   Иначе
2482     Если (ProjectorParameters[ParameterIndexInInstance].RangeValues.IsValidIndex(RangeIndex))
2484       Возвращает ProjectorParameters[ParameterIndexInInstance].RangeValues[RangeIndex]
2488 Вызывает LogParameterNotFoundWarning(ParamName, ParameterIndexInObject, ParameterIndexInInstance, CustomizableObject, __FUNCTION__)
2490 Возвращает FCustomizableObjectProjectorParameterValue::DEFAULT_PARAMETER_VALUE
```

<a id="sym-517976"></a>

## FCustomizableObjectInstanceDescriptor::FindTypedParameterIndex

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 2494 · function

```
int32 FCustomizableObjectInstanceDescriptor::FindTypedParameterIndex(const FString & ParamName,EMutableParameterType Type) const
```

AST · строки 2494–2497

```
2496 Возвращает CustomizableObject ? CustomizableObject->GetPrivate()->FindParameterTyped(ParamName, Type) : INDEX_NONE
```

<a id="sym-517977"></a>

## FCustomizableObjectInstanceDescriptor::GetProjectorValueRange

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 2500 · function

```
int32 FCustomizableObjectInstanceDescriptor::GetProjectorValueRange(const FString & ParamName) const
```

AST · строки 2500–2515

```
2502 Если (!CustomizableObject)
2504   Вызывает CustomizableObjectNullErrorMessage()
2505   Возвращает -1
2508 Объявляет — const int32 ProjectorParamIndex = FindTypedParameterIndex(ParamName, EMutableParameterType::Projector);
2509 Если (ProjectorParamIndex < 0)
2511   Возвращает -1
2514 Возвращает ProjectorParameters[ProjectorParamIndex].RangeValues.Num()
```

<a id="sym-517978"></a>

## FCustomizableObjectInstanceDescriptor::GetIntValueRange

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 2517 · function

```
int32 FCustomizableObjectInstanceDescriptor::GetIntValueRange(const FString & ParamName) const
```

AST · строки 2517–2532

```
2519 Если (!CustomizableObject)
2521   Вызывает CustomizableObjectNullErrorMessage()
2522   Возвращает -1
2525 Объявляет — const int32 IntParamIndex = FindTypedParameterIndex(ParamName, EMutableParameterType::Int);
2526 Если (IntParamIndex < 0)
2528   Возвращает -1
2531 Возвращает IntParameters[IntParamIndex].ParameterRangeValueNames.Num()
```

<a id="sym-517979"></a>

## FCustomizableObjectInstanceDescriptor::GetFloatValueRange

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 2535 · function

```
int32 FCustomizableObjectInstanceDescriptor::GetFloatValueRange(const FString & ParamName) const
```

AST · строки 2535–2550

```
2537 Если (!CustomizableObject)
2539   Вызывает CustomizableObjectNullErrorMessage()
2540   Возвращает -1
2543 Объявляет — const int32 FloatParamIndex = FindTypedParameterIndex(ParamName, EMutableParameterType::Float);
2544 Если (FloatParamIndex < 0)
2546   Возвращает -1
2549 Возвращает FloatParameters[FloatParamIndex].ParameterRangeValues.Num()
```

<a id="sym-517980"></a>

## FCustomizableObjectInstanceDescriptor::GetTextureValueRange

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 2553 · function

```
int32 FCustomizableObjectInstanceDescriptor::GetTextureValueRange(const FString & ParamName) const
```

AST · строки 2553–2568

```
2555 Если (!CustomizableObject)
2557   Вызывает CustomizableObjectNullErrorMessage()
2558   Возвращает -1
2561 Объявляет — const int32 TextureParamIndex = FindTypedParameterIndex(ParamName, EMutableParameterType::Texture);
2562 Если (TextureParamIndex < 0)
2564   Возвращает -1
2567 Возвращает TextureParameters[TextureParamIndex].ParameterRangeValues.Num()
```

<a id="sym-517981"></a>

## FCustomizableObjectInstanceDescriptor::AddValueToIntRange

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 2571 · function

```
int32 FCustomizableObjectInstanceDescriptor::AddValueToIntRange(const FString & ParamName)
```

AST · строки 2571–2589

```
2573 Если (!CustomizableObject)
2575   Вызывает CustomizableObjectNullErrorMessage()
2576   Возвращает -1
2579 Объявляет — const int32 IntParameterIndex = FindTypedParameterIndex(ParamName, EMutableParameterType::Int);
2580 Если (IntParameterIndex != INDEX_NONE)
2582   Объявляет — FCustomizableObjectIntParameterValue& IntParameter = IntParameters[IntParameterIndex];
2583   Объявляет — const int32 ParamIndexInObject = CustomizableObject->GetPrivate()->FindParameter(IntParameter.ParameterName);
2585   Объявляет — const FString DefaultValue = CustomizableObject->GetPrivate()->GetIntParameterAvailableOption(ParamIndexInObject, 0);
2586   Возвращает IntParameter.ParameterRangeValueNames.Add(DefaultValue)
2588 Возвращает -1
```

<a id="sym-517982"></a>

## FCustomizableObjectInstanceDescriptor::AddValueToFloatRange

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 2592 · function

```
int32 FCustomizableObjectInstanceDescriptor::AddValueToFloatRange(const FString & ParamName)
```

AST · строки 2592–2602

```
2594 Объявляет — const int32 FloatParameterIndex = FindTypedParameterIndex(ParamName, EMutableParameterType::Float);
2595 Если (FloatParameterIndex != INDEX_NONE)
2597   Объявляет — FCustomizableObjectFloatParameterValue& FloatParameter = FloatParameters[FloatParameterIndex];
2599   Возвращает FloatParameter.ParameterRangeValues.Add(0.5f)
2601 Возвращает -1
```

<a id="sym-517983"></a>

## FCustomizableObjectInstanceDescriptor::AddValueToTextureRange

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 2605 · function

```
int32 FCustomizableObjectInstanceDescriptor::AddValueToTextureRange(const FString & ParamName)
```

AST · строки 2605–2615

```
2607 Объявляет — const int32 TextureParameterIndex = FindTypedParameterIndex(ParamName, EMutableParameterType::Texture);
2608 Если (TextureParameterIndex != INDEX_NONE)
2610   Объявляет — FCustomizableObjectTextureParameterValue& TextureParameter = TextureParameters[TextureParameterIndex];
2611   Возвращает TextureParameter.ParameterRangeValues.Add(nullptr)
2614 Возвращает -1
```

<a id="sym-517984"></a>

## FCustomizableObjectInstanceDescriptor::AddValueToProjectorRange

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 2618 · function

```
int32 FCustomizableObjectInstanceDescriptor::AddValueToProjectorRange(const FString & ParamName)
```

AST · строки 2618–2635

```
2620 Если (!CustomizableObject)
2622   Вызывает CustomizableObjectNullErrorMessage()
2623   Возвращает -1
2626 Объявляет — const int32 ProjectorParameterIndex = FindTypedParameterIndex(ParamName, EMutableParameterType::Projector);
2627 Если (ProjectorParameterIndex != INDEX_NONE)
2629   Объявляет — FCustomizableObjectProjectorParameterValue& ProjectorParameter = ProjectorParameters[ProjectorParameterIndex];
2630   Объявляет — const FCustomizableObjectProjector Projector = GetCustomizableObject()->GetProjectorParameterDefaultValue(ParamName);
2631   Возвращает ProjectorParameter.RangeValues.Add(Projector)
2634 Возвращает -1
```

<a id="sym-517985"></a>

## FCustomizableObjectInstanceDescriptor::RemoveValueFromIntRange

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 2638 · function

```
int32 FCustomizableObjectInstanceDescriptor::RemoveValueFromIntRange(const FString & ParamName,const int32 RangeIndex)
```

AST · строки 2638–2652

```
2640 Объявляет — const int32 IntParameterIndex = FindTypedParameterIndex(ParamName, EMutableParameterType::Int);
2641 Если (IntParameterIndex != INDEX_NONE)
2643   Объявляет — FCustomizableObjectIntParameterValue& IntParameter = IntParameters[IntParameterIndex];
2644   Если (IntParameter.ParameterRangeValueNames.Num() > 0)
2646     Объявляет — int32 IndexToRemove = IntParameter.ParameterRangeValueNames.IsValidIndex(RangeIndex) ? RangeIndex : IntParameter.ParameterRangeValueNames.Num() - 1;
2647     Вызывает IntParameter.ParameterRangeValueNames.RemoveAt(IndexToRemove)
2648     Возвращает IntParameter.ParameterRangeValueNames.Num() - 1
2651 Возвращает -1
```

<a id="sym-517986"></a>

## FCustomizableObjectInstanceDescriptor::RemoveValueFromFloatRange

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 2655 · function

```
int32 FCustomizableObjectInstanceDescriptor::RemoveValueFromFloatRange(const FString & ParamName,const int32 RangeIndex)
```

AST · строки 2655–2669

```
2657 Объявляет — const int32 FloatParameterIndex = FindTypedParameterIndex(ParamName, EMutableParameterType::Float);
2658 Если (FloatParameterIndex != INDEX_NONE)
2660   Объявляет — FCustomizableObjectFloatParameterValue& FloatParameter = FloatParameters[FloatParameterIndex];
2661   Если (FloatParameter.ParameterRangeValues.Num() > 0)
2663     Объявляет — int32 IndexToRemove = FloatParameter.ParameterRangeValues.IsValidIndex(RangeIndex) ? RangeIndex : FloatParameter.ParameterRangeValues.Num() - 1;
2664     Вызывает FloatParameter.ParameterRangeValues.RemoveAt(IndexToRemove)
2665     Возвращает FloatParameter.ParameterRangeValues.Num() - 1
2668 Возвращает -1
```

<a id="sym-517987"></a>

## FCustomizableObjectInstanceDescriptor::RemoveValueFromTextureRange

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 2672 · function

```
int32 FCustomizableObjectInstanceDescriptor::RemoveValueFromTextureRange(const FString & ParamName)
```

AST · строки 2672–2685

```
2674 Объявляет — const int32 TextureParameterIndex = FindTypedParameterIndex(ParamName, EMutableParameterType::Texture);
2675 Если (TextureParameterIndex != INDEX_NONE)
2677   Объявляет — FCustomizableObjectTextureParameterValue& TextureParameter = TextureParameters[TextureParameterIndex];
2678   Если (TextureParameter.ParameterRangeValues.Num() > 0)
2680     Вызывает TextureParameter.ParameterRangeValues.Pop()
2681     Возвращает TextureParameter.ParameterRangeValues.Num() - 1
2684 Возвращает -1
```

<a id="sym-517988"></a>

## FCustomizableObjectInstanceDescriptor::RemoveValueFromTextureRange

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 2688 · function

```
int32 FCustomizableObjectInstanceDescriptor::RemoveValueFromTextureRange(const FString & ParamName,const int32 RangeIndex)
```

AST · строки 2688–2701

```
2690 Объявляет — const int32 TextureParameterIndex = FindTypedParameterIndex(ParamName, EMutableParameterType::Texture);
2691 Если (TextureParameterIndex != INDEX_NONE)
2693   Объявляет — FCustomizableObjectTextureParameterValue& TextureParameter = TextureParameters[TextureParameterIndex];
2694   Если (TextureParameter.ParameterRangeValues.Num() > 0)
2696     Вызывает TextureParameter.ParameterRangeValues.RemoveAt(RangeIndex)
2697     Возвращает TextureParameter.ParameterRangeValues.Num() - 1
2700 Возвращает -1
```

<a id="sym-517989"></a>

## FCustomizableObjectInstanceDescriptor::RemoveValueFromProjectorRange

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 2704 · function

```
int32 FCustomizableObjectInstanceDescriptor::RemoveValueFromProjectorRange(const FString & ParamName,const int32 RangeIndex)
```

AST · строки 2704–2720

```
2706 Объявляет — const int32 ProjectorParameterIndex = FindTypedParameterIndex(ParamName, EMutableParameterType::Projector);
2707 Если (ProjectorParameterIndex != INDEX_NONE)
2709   Объявляет — FCustomizableObjectProjectorParameterValue& ProjectorParameter = ProjectorParameters[ProjectorParameterIndex];
2711   Если (ProjectorParameter.RangeValues.Num() > 0)
2713     Объявляет — int32 IndexToRemove = ProjectorParameter.RangeValues.IsValidIndex(RangeIndex) ? RangeIndex : ProjectorParameter.RangeValues.Num() - 1;
2714     Вызывает ProjectorParameter.RangeValues.RemoveAt(IndexToRemove)
2716     Возвращает ProjectorParameter.RangeValues.Num() - 1
2719 Возвращает -1
```

<a id="sym-517990"></a>

## FCustomizableObjectInstanceDescriptor::GetState

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 2723 · function

```
int32 FCustomizableObjectInstanceDescriptor::GetState() const
```

AST · строки 2723–2726

```
2725 Возвращает State
```

<a id="sym-517991"></a>

## FCustomizableObjectInstanceDescriptor::GetCurrentState

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 2729 · function

```
FString FCustomizableObjectInstanceDescriptor::GetCurrentState() const
```

AST · строки 2729–2738

```
2731 Если (!CustomizableObject)
2733   Вызывает CustomizableObjectNullErrorMessage()
2734   Возвращает FString()
2737 Возвращает CustomizableObject->GetPrivate()->GetStateName(GetState())
```

<a id="sym-517992"></a>

## FCustomizableObjectInstanceDescriptor::SetState

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 2741 · function

```
void FCustomizableObjectInstanceDescriptor::SetState(const int32 InState)
```

Выполняет присваивание State из InState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2741–2744

```
2743 Записывает в State значение InState
```

<a id="sym-517993"></a>

## FCustomizableObjectInstanceDescriptor::SetCurrentState

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 2747 · function

```
void FCustomizableObjectInstanceDescriptor::SetCurrentState(const FString & StateName)
```

AST с фрагментами · строки 2747–2770

```
2749 Если (!CustomizableObject)
2751   Вызывает CustomizableObjectNullErrorMessage()
2752   Завершает вызов без значения
2755 Вызывает RETURN_ON_UNCOMPILED_CO(CustomizableObject, TEXT("Error: Cannot set state"))
2757 Объявляет — const int32 Result = CustomizableObject->GetPrivate()->FindState(StateName);
2758 Ветка препроцессора — #if WITH_EDITOR
2759   Если (Result != INDEX_NONE)
2761     Если (ensureMsgf(Result != INDEX_NONE, TEXT("Unknown %s state."), *StateName))
2764       Вызывает SetState(Result)
2766     Иначе
2768       Вызывает UE_LOGF(LogMutable, Error, "%hs: Unknown %ls state.", __FUNCTION__, *StateName)
```

<a id="sym-517994"></a>

## FCustomizableObjectInstanceDescriptor::SetRandomValues

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 2773 · function

```
void FCustomizableObjectInstanceDescriptor::SetRandomValues()
```

AST · строки 2773–2778

```
2775 Объявляет — const int32 RandomSeed = FMath::SRand() * TNumericLimits<int32>::Max();
2776 Объявляет — FRandomStream RandomStream{RandomSeed};
2777 Вызывает SetRandomValuesFromStream(RandomSeed)
```

<a id="sym-517995"></a>

## FCustomizableObjectInstanceDescriptor::SetRandomValuesFromStream

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 2781 · function

```
void FCustomizableObjectInstanceDescriptor::SetRandomValuesFromStream(const FRandomStream & InStream)
```

AST с фрагментами · строки 2781–2830

```
2783 Если (!CustomizableObject)
2785   Вызывает CustomizableObjectNullErrorMessage()
2786   Завершает вызов без значения
2789 Вызывает RETURN_ON_UNCOMPILED_CO(CustomizableObject, TEXT("Error: Cannot set random values"))
2791 Перебор — for (FCustomizableObjectFloatParameterValue& FloatParameter : FloatParameters)
2793   Записывает в FloatParameter.ParameterValue значение InStream.GetFraction()
2795   Перебор — for (float& RangeValue : FloatParameter.ParameterRangeValues)
2797     Записывает в RangeValue значение InStream.GetFraction()
2801 Перебор — for (FCustomizableObjectBoolParameterValue& BoolParameter : BoolParameters)
2803   Записывает в BoolParameter.ParameterValue значение static_cast<bool>(InStream.RandRange(0, 1))
2806 Перебор — for (FCustomizableObjectIntParameterValue& IntParameter : IntParameters)
2808   Объявляет — const int32 NumValues = CustomizableObject->GetEnumParameterNumValues(IntParameter.ParameterName);
2810   Если (NumValues)
2812     Записывает в IntParameter.ParameterValueName значение CustomizableObject->GetEnumParameterValue(IntParameter.ParameterName, NumValues * InStream.GetFraction())
2814     Перебор — for (FString& RangeValue : IntParameter.ParameterRangeValueNames)
2816       Записывает в RangeValue значение CustomizableObject->GetEnumParameterValue(IntParameter.ParameterName, NumValues * InStream.GetFraction())
2821 Перебор — for (FCustomizableObjectVectorParameterValue& VectorParameter : VectorParameters)
2823   Записывает в VectorParameter.ParameterValue.R значение InStream.GetFraction()
2824   Записывает в VectorParameter.ParameterValue.G значение InStream.GetFraction()
2825   Записывает в VectorParameter.ParameterValue.B значение InStream.GetFraction()
2826   Записывает в VectorParameter.ParameterValue.A значение InStream.GetFraction()
```

<a id="sym-517996"></a>

## FCustomizableObjectInstanceDescriptor::SetDefaultValue

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 2833 · function

```
void FCustomizableObjectInstanceDescriptor::SetDefaultValue(int32 ParamIndex)
```

AST · строки 2833–2960

```
2835 Если (!CustomizableObject)
2837   Вызывает CustomizableObjectNullErrorMessage()
2838   Завершает вызов без значения
2841 Если (ParamIndex >= CustomizableObject->GetParameterCount())
2843   Завершает вызов без значения
2846 Объявляет — const FString ParamName = CustomizableObject->GetParameterName(ParamIndex);
2847 Объявляет — const EMutableParameterType ParamType = CustomizableObject->GetPrivate()->GetParameterType(ParamIndex);
2849 Объявляет — const int32 TypedIndex = FindTypedParameterIndex(ParamName, ParamType);
2851 Выбор ветви — switch (ParamType)
2853   Ветка EMutableParameterType::Bool
2855     Объявляет — const bool DefaultValue = CustomizableObject->GetBoolParameterDefaultValue(ParamName);
2856     Записывает в BoolParameters[TypedIndex].ParameterValue значение DefaultValue
2857     Выходит из ближайшего цикла или switch — break;
2860   Ветка EMutableParameterType::Int
2862     Объявляет — const FString DefaultValue = CustomizableObject->GetPrivate()->FindIntParameterValueName(ParamIndex, CustomizableObject->GetEnumParameterDefaultValue(ParamName));
2864     Объявляет — FCustomizableObjectIntParameterValue& IntParameter = IntParameters[TypedIndex];
2865     Записывает в IntParameter.ParameterValueName значение DefaultValue
2866     Вызывает IntParameter.ParameterRangeValueNames.Empty()
2867     Выходит из ближайшего цикла или switch — break;
2870   Ветка EMutableParameterType::Float
2872     Объявляет — const float DefaultValue = CustomizableObject->GetFloatParameterDefaultValue(ParamName);
2874     Объявляет — FCustomizableObjectFloatParameterValue& FloatParameter = FloatParameters[TypedIndex];
2875     Записывает в FloatParameter.ParameterValue значение DefaultValue
2876     Вызывает FloatParameter.ParameterRangeValues.Empty()
2877     Выходит из ближайшего цикла или switch — break;
2880   Ветка EMutableParameterType::Color
2882     Объявляет — const FLinearColor DefaultValue = CustomizableObject->GetVectorParameterDefaultValue(ParamName);
2883     Записывает в VectorParameters[TypedIndex].ParameterValue значение DefaultValue
2884     Выходит из ближайшего цикла или switch — break;
2887   Ветка EMutableParameterType::Transform
2889     Объявляет — const FTransform DefaultValue = CustomizableObject->GetTransformParameterDefaultValue(ParamName);
2890     Записывает в TransformParameters[TypedIndex].ParameterValue значение DefaultValue
2891     Выходит из ближайшего цикла или switch — break;
2894   Ветка EMutableParameterType::Projector
2896     Объявляет — const FCustomizableObjectProjector DefaultValue = CustomizableObject->GetProjectorParameterDefaultValue(ParamName);
2898     Объявляет — FCustomizableObjectProjectorParameterValue& ProjectorParameter = ProjectorParameters[TypedIndex];
2899     Записывает в ProjectorParameter.Value значение DefaultValue
2900     Вызывает ProjectorParameter.RangeValues.Empty()
2901     Выходит из ближайшего цикла или switch — break;
2904   Ветка EMutableParameterType::Texture
2906     Объявляет — UTexture* DefaultValue = CustomizableObject->GetTextureParameterDefaultValue(ParamName);
2908     Если (ensure(TextureParameters.IsValidIndex(TypedIndex)))
2910       Объявляет — FCustomizableObjectTextureParameterValue& TextureParameter = TextureParameters[TypedIndex];
2911       Записывает в TextureParameter.ParameterValue значение DefaultValue
2912       Вызывает TextureParameter.ParameterRangeValues.Empty()
2914     Выходит из ближайшего цикла или switch — break;
2917   Ветка EMutableParameterType::SkeletalMesh
2919     Объявляет — USkeletalMesh* DefaultValue = CustomizableObject->GetSkeletalMeshParameterDefaultValue(ParamName);
2921     Если (ensure(SkeletalMeshParameters.IsValidIndex(TypedIndex)))
2923       Объявляет — FCustomizableObjectSkeletalMeshParameterValue& SkeletalMeshParameter = SkeletalMeshParameters[TypedIndex];
2924       Записывает в SkeletalMeshParameter.ParameterValue значение DefaultValue
2925       Вызывает SkeletalMeshParameter.ParameterRangeValues.Empty()
2927     Выходит из ближайшего цикла или switch — break;
2930   Ветка EMutableParameterType::Material
2932     Объявляет — UMaterialInterface* DefaultValue = CustomizableObject->GetMaterialParameterDefaultValue(ParamName);
2934     Если (ensure(MaterialParameters.IsValidIndex(TypedIndex)))
2936       Объявляет — FCustomizableObjectMaterialParameterValue& MaterialParameter = MaterialParameters[TypedIndex];
2937       Записывает в MaterialParameter.ParameterValue значение DefaultValue
2938       Вызывает MaterialParameter.ParameterRangeValues.Empty()
2940     Выходит из ближайшего цикла или switch — break;
2943   Ветка EMutableParameterType::InstancedStruct
2945     Объявляет — FInstancedStruct DefaultValue = CustomizableObject->GetExternalTypeParameterDefaultValue(ParamName);
2947     Если (ensure(ExternalTypeParameters.IsValidIndex(TypedIndex)))
2949       Объявляет — FCustomizableObjectExternalTypeParameterValue& ExternalTypeParameter = ExternalTypeParameters[TypedIndex];
2950       Записывает в ExternalTypeParameter.ParameterValue значение DefaultValue
2951       Вызывает ExternalTypeParameter.ParameterRangeValues.Empty()
2953     Выходит из ближайшего цикла или switch — break;
2956   Ветка default
2958     Вызывает unimplemented()
```

<a id="sym-517997"></a>

## FCustomizableObjectInstanceDescriptor::SetDefaultValues

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 2963 · function

```
void FCustomizableObjectInstanceDescriptor::SetDefaultValues()
```

AST · строки 2963–2976

```
2965 Если (!CustomizableObject)
2967   Вызывает CustomizableObjectNullErrorMessage()
2968   Завершает вызов без значения
2971 Объявляет — const int32 NumParameters = CustomizableObject->GetParameterCount();
2972 Цикл — for (int32 ParamIndex = 0; ParamIndex < NumParameters; ++ParamIndex)
2974   Вызывает SetDefaultValue(ParamIndex)
```

<a id="sym-517998"></a>

## FCustomizableObjectInstanceDescriptor::IsMultilayerProjector

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 2978 · function

```
bool FCustomizableObjectInstanceDescriptor::IsMultilayerProjector(const FString & ParamName) const
```

AST · строки 2978–3019

```
2980 Если (!CustomizableObject)
2982   Вызывает CustomizableObjectNullErrorMessage()
2983   Возвращает false
2987 Если (const int32 ProjectorParameterIndex = FindTypedParameterIndex(ParamName, EMutableParameterType::Projector); ProjectorParameterIndex == INDEX_NONE)
2990   Вызывает ensureAlwaysMsgf(false, TEXT("%s"), *MULTILAYER_PROJECTOR_PARAMETERS_INVALID)
2991   Возвращает false
2995 Если (const int32 FloatParameterIndex = FindTypedParameterIndex(ParamName + NUM_LAYERS_PARAMETER_POSTFIX, EMutableParameterType::Float); FloatParameterIndex == INDEX_NONE)
2998   Вызывает ensureAlwaysMsgf(false, TEXT("%s"), *MULTILAYER_PROJECTOR_PARAMETERS_INVALID)
2999   Возвращает false
3003 Если (const int32 IntParameterIndex = FindTypedParameterIndex(ParamName + IMAGE_PARAMETER_POSTFIX, EMutableParameterType::Int); IntParameterIndex == INDEX_NONE)
3006   Вызывает ensureAlwaysMsgf(false, TEXT("%s"), *MULTILAYER_PROJECTOR_PARAMETERS_INVALID)
3007   Возвращает false
3011 Если (const int32 FloatParameterIndex = FindTypedParameterIndex(ParamName + OPACITY_PARAMETER_POSTFIX, EMutableParameterType::Float); FloatParameterIndex == INDEX_NONE)
3014   Вызывает ensureAlwaysMsgf(false, TEXT("%s"), *MULTILAYER_PROJECTOR_PARAMETERS_INVALID)
3015   Возвращает false
3018 Возвращает true
```

<a id="sym-517999"></a>

## FCustomizableObjectInstanceDescriptor::NumProjectorLayers

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 3022 · function

```
int32 FCustomizableObjectInstanceDescriptor::NumProjectorLayers(const FName & ProjectorParamName) const
```

AST · строки 3022–3032

```
3024 Объявляет — const FString ParamName = ProjectorParamName.ToString();
3026 Если (IsMultilayerProjector(ParamName))
3028   Возвращает GetFloatParameterSelectedOption(ParamName + NUM_LAYERS_PARAMETER_POSTFIX)
3031 Возвращает INDEX_NONE
```

<a id="sym-518000"></a>

## FCustomizableObjectInstanceDescriptor::CreateLayer

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 3035 · function

```
void FCustomizableObjectInstanceDescriptor::CreateLayer(const FName & ProjectorParamName,int32 RangeIndex)
```

AST · строки 3035–3068

```
3037 Объявляет — const FString ParamName = ProjectorParamName.ToString();
3039 Если (!IsMultilayerProjector(ParamName))
3041   Завершает вызов без значения
3045 Вызывает SetFloatParameterSelectedOption(ParamName + NUM_LAYERS_PARAMETER_POSTFIX, NumProjectorLayers(ProjectorParamName) + 1)
3048 Вызывает AddValueToProjectorRange(ParamName)
3052 Объявляет — const FString ImageParamName = ParamName + IMAGE_PARAMETER_POSTFIX;
3053 Вызывает AddValueToTextureRange(ImageParamName)
3055 Объявляет — const int32 DefaultValueIndex = CustomizableObject->GetEnumParameterDefaultValue(ImageParamName);
3056 Объявляет — const FString DefaultValueName = CustomizableObject->GetEnumParameterValue(ImageParamName, DefaultValueIndex);
3057 Вызывает SetIntParameterSelectedOption(ImageParamName, DefaultValueName, RangeIndex)
3062 Объявляет — const FString OpacityParamName = ParamName + OPACITY_PARAMETER_POSTFIX;
3063 Вызывает AddValueToFloatRange(OpacityParamName)
3065 Объявляет — const float DefaultValue = CustomizableObject->GetFloatParameterDefaultValue(OpacityParamName);
3066 Вызывает SetFloatParameterSelectedOption(OpacityParamName, DefaultValue, RangeIndex)
```

