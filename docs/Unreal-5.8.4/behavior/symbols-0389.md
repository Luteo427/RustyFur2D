# Записи 388001–389000

[По модулям](README.md) · [Предыдущий том](symbols-0388.md) · [Следующий том](symbols-0390.md)

<a id="sym-388001"></a>

## FNiagaraStatelessEmitterTemplateToolkit::GetWorldCentricTabPrefix

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraStatelessEmitterTemplateToolkit.h, строка 30 · prototype

```
FString FNiagaraStatelessEmitterTemplateToolkit::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387986)

<a id="sym-388002"></a>

## FNiagaraStatelessEmitterTemplateToolkit::GetWorldCentricTabColorScale

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraStatelessEmitterTemplateToolkit.h, строка 31 · prototype

```
FLinearColor FNiagaraStatelessEmitterTemplateToolkit::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387987)

<a id="sym-388003"></a>

## FNiagaraStatelessEmitterTemplateToolkit::ExtendToolbar

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraStatelessEmitterTemplateToolkit.h, строка 35 · prototype

```
void FNiagaraStatelessEmitterTemplateToolkit::ExtendToolbar()
```

[Разбор связанной реализации](symbols-0388.md#sym-387988)

<a id="sym-388004"></a>

## FNiagaraStatelessEmitterTemplateToolkit::SpawnTab_Features

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraStatelessEmitterTemplateToolkit.h, строка 37 · prototype

```
TSharedRef<SDockTab> FNiagaraStatelessEmitterTemplateToolkit::SpawnTab_Features(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0388.md#sym-387990)

<a id="sym-388005"></a>

## FNiagaraStatelessEmitterTemplateToolkit::SpawnTab_Modules

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraStatelessEmitterTemplateToolkit.h, строка 38 · prototype

```
TSharedRef<SDockTab> FNiagaraStatelessEmitterTemplateToolkit::SpawnTab_Modules(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0388.md#sym-387991)

<a id="sym-388006"></a>

## FNiagaraStatelessEmitterTemplateToolkit::SpawnTab_OutputVariables

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraStatelessEmitterTemplateToolkit.h, строка 39 · prototype

```
TSharedRef<SDockTab> FNiagaraStatelessEmitterTemplateToolkit::SpawnTab_OutputVariables(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0388.md#sym-387992)

<a id="sym-388007"></a>

## FNiagaraStatelessEmitterTemplateToolkit::SpawnTab_CodeView

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraStatelessEmitterTemplateToolkit.h, строка 40 · prototype

```
TSharedRef<SDockTab> FNiagaraStatelessEmitterTemplateToolkit::SpawnTab_CodeView(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0388.md#sym-387993)

<a id="sym-388008"></a>

## FNiagaraSystemToolkit::~FNiagaraSystemToolkit

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 82 · function

```
FNiagaraSystemToolkit::~FNiagaraSystemToolkit()
```

AST · строки 82–104

```
85 Если (ParameterPanelViewModel.IsValid())
87   Вызывает ParameterPanelViewModel->Cleanup()
89 Если (ParameterDefinitionsPanelViewModel.IsValid())
91   Вызывает ParameterDefinitionsPanelViewModel->Cleanup()
94 Если (SystemViewModel.IsValid())
96   Если (SystemViewModel->GetSelectionViewModel() != nullptr)
98     Вызывает SystemViewModel->GetSelectionViewModel()->OnSystemIsSelectedChanged().RemoveAll(this)
99     Вызывает SystemViewModel->GetSelectionViewModel()->OnEmitterHandleIdSelectionChanged().RemoveAll(this)
101   Вызывает SystemViewModel->Cleanup()
103 Вызывает SystemViewModel.Reset()
```

<a id="sym-388009"></a>

## FNiagaraSystemToolkit::AddReferencedObjects

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 106 · function

```
void FNiagaraSystemToolkit::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 106–110

```
108 Вызывает Collector.AddReferencedObject(System)
109 Вызывает Collector.AddReferencedObject(VersionMetadata)
```

<a id="sym-388010"></a>

## FNiagaraSystemToolkit::GetSystemOverview

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 112 · function

```
TSharedPtr<SWidget> FNiagaraSystemToolkit::GetSystemOverview() const
```

AST · строки 112–115

```
114 Возвращает SystemOverview
```

<a id="sym-388011"></a>

## FNiagaraSystemToolkit::SetSystemOverview

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 117 · function

```
void FNiagaraSystemToolkit::SetSystemOverview(const TSharedPtr<SWidget> & InSystemOverview)
```

Выполняет присваивание this->SystemOverview из InSystemOverview. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 117–120

```
119 Записывает в this->SystemOverview значение InSystemOverview
```

<a id="sym-388012"></a>

## FNiagaraSystemToolkit::GetScriptScratchpadManager

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 122 · function

```
TSharedPtr<SWidget> FNiagaraSystemToolkit::GetScriptScratchpadManager() const
```

AST · строки 122–125

```
124 Возвращает ScriptScratchpadManager
```

<a id="sym-388013"></a>

## FNiagaraSystemToolkit::SetScriptScratchpadManager

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 128 · function

```
void FNiagaraSystemToolkit::SetScriptScratchpadManager(const TSharedPtr<SWidget> & InScriptScratchpadManager)
```

Выполняет присваивание this->ScriptScratchpadManager из InScriptScratchpadManager. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 128–131

```
130 Записывает в this->ScriptScratchpadManager значение InScriptScratchpadManager
```

<a id="sym-388014"></a>

## FNiagaraSystemToolkit::InitializeWithSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 133 · function

```
void FNiagaraSystemToolkit::InitializeWithSystem(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UNiagaraSystem & InSystem)
```

AST · строки 133–176

```
135 Записывает в System значение &InSystem
136 Записывает в Emitter значение nullptr
137 Вызывает System->EnsureFullyLoaded()
140 Вызывает SetupCommands()
142 Объявляет — FNiagaraSystemViewModelOptions SystemOptions;
143 Записывает в SystemOptions.bCanModifyEmittersFromTimeline значение true
144 Записывает в SystemOptions.EditMode значение ENiagaraSystemViewModelEditMode::SystemAsset
145 Вызывает SystemOptions.OnGetSequencerAddMenuContent.BindSP(this, &FNiagaraSystemToolkit::GetSequencerAddMenuContent)
146 Записывает в SystemOptions.MessageLogGuid значение InSystem.GetAssetGuid()
147 Записывает в SystemOptions.bCompileForEdit значение IsStatPerformanceChecked() ? IsProfileInEditMode() : true
149 Записывает в SystemViewModel значение MakeShared<FNiagaraSystemViewModel>()
150 Вызывает SystemViewModel->Initialize(*System, SystemOptions)
151 Записывает в ParameterPanelViewModel значение MakeShared<FNiagaraSystemToolkitParameterPanelViewModel>(SystemViewModel)
152 Записывает в ParameterDefinitionsPanelViewModel значение MakeShared<FNiagaraSystemToolkitParameterDefinitionsPanelViewModel>(SystemViewModel)
153 Объявляет — FSystemToolkitUIContext UIContext = FSystemToolkitUIContext( FSimpleDelegate::CreateSP(ParameterPanelViewModel.ToSharedRef(), &INiagaraImmutableParameterPanelViewModel::Refresh), FSimpleDelegate::CreateSP(ParameterDefinitionsPanelViewModel.ToSharedRef(), &INiagaraImmutableParameterPanelViewModel::Refresh) );
157 Вызывает ParameterPanelViewModel->Init(UIContext)
158 Вызывает ParameterDefinitionsPanelViewModel->Init(UIContext)
160 Вызывает SystemViewModel->SetToolkitCommands(GetToolkitCommands())
161 Вызывает SystemViewModel->SetParameterPanelViewModel(ParameterPanelViewModel)
162 Записывает в SystemToolkitMode значение ESystemToolkitMode::System
164 Если (GbLogNiagaraSystemChanges > 0)
166   Объявляет — FString ExportText;
167   Вызывает SystemViewModel->DumpToText(ExportText)
168   Объявляет — FString FilePath = System->GetOutermost()->GetLoadedPath().GetPackageName();
169   Объявляет — FString PathPart, FilenamePart, ExtensionPart;
170   Вызывает FPaths::Split(FilePath, PathPart, FilenamePart, ExtensionPart)
172   Вызывает FNiagaraEditorUtilities::WriteTextFileToDisk(FPaths::ProjectLogDir(), FilenamePart + TEXT(".onLoad.txt"), ExportText, true)
175 Вызывает InitializeInternal(Mode, InitToolkitHost, SystemOptions.MessageLogGuid.GetValue())
```

<a id="sym-388015"></a>

## FNiagaraSystemToolkit::InitializeRapidIterationParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 178 · function

```
void FNiagaraSystemToolkit::InitializeRapidIterationParameters(const FVersionedNiagaraEmitter & VersionedEmitter)
```

AST · строки 178–212

```
182 Объявляет — TArray<UNiagaraScript*> Scripts;
183 Объявляет — TMap<UNiagaraScript*, UNiagaraScript*> ScriptDependencyMap;
184 Объявляет — TMap<UNiagaraScript*, FVersionedNiagaraEmitter> ScriptToEmitterMap;
186 Объявляет — FVersionedNiagaraEmitterData* EmitterData = VersionedEmitter.GetEmitterData();
187 Вызывает Scripts.Add(EmitterData->EmitterSpawnScriptProps.Script)
188 Вызывает ScriptToEmitterMap.Add(EmitterData->EmitterSpawnScriptProps.Script, VersionedEmitter)
190 Вызывает Scripts.Add(EmitterData->EmitterUpdateScriptProps.Script)
191 Вызывает ScriptToEmitterMap.Add(EmitterData->EmitterUpdateScriptProps.Script, VersionedEmitter)
193 Вызывает Scripts.Add(EmitterData->SpawnScriptProps.Script)
194 Вызывает ScriptToEmitterMap.Add(EmitterData->SpawnScriptProps.Script, VersionedEmitter)
196 Вызывает Scripts.Add(EmitterData->UpdateScriptProps.Script)
197 Вызывает ScriptToEmitterMap.Add(EmitterData->UpdateScriptProps.Script, VersionedEmitter)
199 Если (EmitterData->SimTarget == ENiagaraSimTarget::GPUComputeSim)
201   Вызывает Scripts.Add(EmitterData->GetGPUComputeScript())
202   Вызывает ScriptToEmitterMap.Add(EmitterData->GetGPUComputeScript(), VersionedEmitter)
203   Вызывает ScriptDependencyMap.Add(EmitterData->SpawnScriptProps.Script, EmitterData->GetGPUComputeScript())
204   Вызывает ScriptDependencyMap.Add(EmitterData->UpdateScriptProps.Script, EmitterData->GetGPUComputeScript())
206 Иначе
206   Если (EmitterData->UsesInterpolatedSpawning())
208     Вызывает ScriptDependencyMap.Add(EmitterData->UpdateScriptProps.Script, EmitterData->SpawnScriptProps.Script)
211 Вызывает FNiagaraUtilities::PrepareRapidIterationParameters(Scripts, ScriptDependencyMap, ScriptToEmitterMap)
```

<a id="sym-388016"></a>

## FNiagaraSystemToolkit::InitializeWithEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 214 · function

```
void FNiagaraSystemToolkit::InitializeWithEmitter(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UNiagaraEmitter & InEmitter)
```

AST · строки 214–278

```
216 Записывает в System значение NewObject<UNiagaraSystem>(GetTransientPackage(), NAME_None, RF_Transient | RF_Transactional)
217 Вызывает UNiagaraSystemFactoryNew::InitializeSystem(System, true)
218 Вызывает System->EnsureFullyLoaded()
221 Вызывает SetupCommands()
223 Вызывает InEmitter.UpdateEmitterAfterLoad()
224 Записывает в Emitter значение &InEmitter
226 Объявляет — FGuid VersionGuid = Emitter->IsVersioningEnabled() && Emitter->VersionToOpenInEditor.IsValid() ? Emitter->VersionToOpenInEditor : Emitter->GetExposedVersion().VersionGuid;
227 Объявляет — FVersionedNiagaraEmitter VersionedEmitter = FVersionedNiagaraEmitter(Emitter, VersionGuid);
228 Вызывает InitializeRapidIterationParameters(VersionedEmitter)
232 Записывает в bEmitterThumbnailUpdated значение false
234 Объявляет — FNiagaraSystemViewModelOptions SystemOptions;
235 Записывает в SystemOptions.bCanModifyEmittersFromTimeline значение false
236 Записывает в SystemOptions.EditMode значение ENiagaraSystemViewModelEditMode::EmitterAsset
237 Записывает в SystemOptions.MessageLogGuid значение System->GetAssetGuid()
239 Записывает в SystemViewModel значение MakeShared<FNiagaraSystemViewModel>()
240 Вызывает SystemViewModel->Initialize(*System, SystemOptions)
241 Вызывает SystemViewModel->GetEditorData().SetOwningSystemIsPlaceholder(true, *System)
242 Вызывает SystemViewModel->SetToolkitCommands(GetToolkitCommands())
244 Вызывает SystemViewModel->OnGetWorkflowMode().BindSP(this, &FNiagaraSystemToolkit::GetCurrentMode)
246 Вызывает SystemViewModel->AddEmitter(VersionedEmitter)
248 Записывает в ParameterPanelViewModel значение MakeShared<FNiagaraSystemToolkitParameterPanelViewModel>(SystemViewModel)
249 Записывает в ParameterDefinitionsPanelViewModel значение MakeShared<FNiagaraSystemToolkitParameterDefinitionsPanelViewModel>(SystemViewModel)
250 Объявляет — FSystemToolkitUIContext UIContext = FSystemToolkitUIContext( FSimpleDelegate::CreateSP(ParameterPanelViewModel.ToSharedRef(), &INiagaraImmutableParameterPanelViewModel::Refresh), FSimpleDelegate::CreateSP(ParameterDefinitionsPanelViewModel.ToSharedRef(), &INiagaraImmutableParameterPanelViewModel::Refresh) );
254 Вызывает ParameterPanelViewModel->Init(UIContext)
255 Вызывает ParameterDefinitionsPanelViewModel->Init(UIContext)
260 Записывает в LastSyncedEmitterChangeId значение SystemViewModel->GetEmitterHandleViewModels()[0]->GetEmitterViewModel()->GetEmitter().Emitter->GetChangeId()
263 Вызывает SystemViewModel->SetParameterPanelViewModel(ParameterPanelViewModel)
264 Записывает в SystemToolkitMode значение ESystemToolkitMode::Emitter
266 Если (GbLogNiagaraSystemChanges > 0)
268   Объявляет — FString ExportText;
269   Вызывает SystemViewModel->DumpToText(ExportText)
270   Объявляет — FString FilePath = Emitter->GetOutermost()->GetLoadedPath().GetPackageName();
271   Объявляет — FString PathPart, FilenamePart, ExtensionPart;
272   Вызывает FPaths::Split(FilePath, PathPart, FilenamePart, ExtensionPart)
274   Вызывает FNiagaraEditorUtilities::WriteTextFileToDisk(FPaths::ProjectLogDir(), FilenamePart + TEXT(".onLoad.txt"), ExportText, true)
277 Вызывает InitializeInternal(Mode, InitToolkitHost, SystemOptions.MessageLogGuid.GetValue())
```

<a id="sym-388017"></a>

## FNiagaraSystemToolkit::InitializeInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 280 · function

```
void FNiagaraSystemToolkit::InitializeInternal(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,const FGuid & MessageLogGuid)
```

AST · строки 280–349

```
282 Записывает в NiagaraMessageLogViewModel значение MakeShared<FNiagaraMessageLogViewModel>(GetNiagaraSystemMessageLogName(System), MessageLogGuid, NiagaraMessageLog)
283 Записывает в ObjectSelectionForParameterMapView значение MakeShared<FNiagaraObjectSelection>()
284 Записывает в ScriptStats значение MakeShared<FNiagaraScriptStatsViewModel>()
285 Вызывает ScriptStats->Initialize(SystemViewModel)
286 Записывает в BakerViewModel значение MakeShared<FNiagaraBakerViewModel>()
287 Вызывает BakerViewModel->Initialize(SystemViewModel)
289 Записывает в SimCacheViewModel значение MakeShared<FNiagaraSimCacheViewModel>()
290 Вызывает SimCacheViewModel->Initialize(nullptr)
292 Вызывает SystemViewModel->OnEmitterHandleViewModelsChanged().AddSP(this, &FNiagaraSystemToolkit::RefreshParameters)
293 Вызывает SystemViewModel->GetSelectionViewModel()->OnSystemIsSelectedChanged().AddSP(this, &FNiagaraSystemToolkit::OnSystemSelectionChanged)
294 Вызывает SystemViewModel->GetSelectionViewModel()->OnEmitterHandleIdSelectionChanged().AddSP(this, &FNiagaraSystemToolkit::OnSystemSelectionChanged)
295 Вызывает SystemViewModel->GetOnPinnedEmittersChanged().AddSP(this, &FNiagaraSystemToolkit::RefreshParameters)
296 Вызывает SystemViewModel->OnRequestFocusTab().AddSP(this, &FNiagaraSystemToolkit::OnViewModelRequestFocusTab)
297 Вызывает SystemViewModel->OnGetWorkflowMode().BindSP(this, &FNiagaraSystemToolkit::GetCurrentMode)
298 Вызывает SystemViewModel->OnChangeWorkflowMode().BindSP(this, &FNiagaraSystemToolkit::SetCurrentMode)
299 Вызывает SystemViewModel->OnEmitterThumbnailRequested().BindSP(this, &FNiagaraSystemToolkit::CaptureEmitterThumbnail)
300 Вызывает SystemViewModel->GetDocumentViewModel()->InitializePreTabManager(SharedThis(this))
302 Объявляет — constexpr bool bCreateDefaultStandaloneMenu = true;
303 Объявляет — constexpr bool bCreateDefaultToolbar = true;
304 Объявляет — UObject* ToolkitObject = SystemToolkitMode == ESystemToolkitMode::System ? (UObject*)System : (UObject*)Emitter;
308 Вызывает LinkCommandLists()
310 Объявляет — const TSharedRef<FTabManager::FLayout> DummyLayout = FTabManager::NewLayout("NullLayout")->AddArea(FTabManager::NewPrimaryArea());
311 Вызывает FAssetEditorToolkit::InitAssetEditor(Mode, InitToolkitHost, FNiagaraEditorModule::NiagaraEditorAppIdentifier, DummyLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, ToolkitObject)
314 Вызывает SystemViewModel->GetDocumentViewModel()->InitializePostTabManager(SharedThis(this))
316 Вызывает AddApplicationMode(FNiagaraSystemToolkitModeBase::DefaultModeName, MakeShared<FNiagaraSystemToolkitMode_Default>(SharedThis(this)))
317 Вызывает AddApplicationMode(FNiagaraSystemToolkitModeBase::ScalabilityModeName, MakeShared<FNiagaraSystemToolkitMode_Scalability>(SharedThis(this)))
320 Записывает в VersionMetadata значение NewObject<UNiagaraVersionMetaData>(ToolkitObject, "VersionMetadata", RF_Transient)
321 Вызывает SAssignNew(VersionsWidget, SNiagaraEmitterVersionWidget, HasEmitter() ? GetEditedEmitterViewModel()->GetEmitter().Emitter : nullptr, VersionMetadata, HasEmitter() ? Emitter->GetOutermost()->GetName() : TEXT("")) .OnChangeToVersion(this, &FNiagaraSystemToolkit::SwitchToVersion) .OnVersionDataChanged_Lambda([this](const FPropertyChangedEvent* InChangedEvent, FGuid SelectedVersion) { if (TSharedPtr<FNiagaraEmitterViewModel> EditableEmitterViewModel = SystemViewModel->GetEmitterHandleViewModels()[0]->GetEmitterViewModel()) { FVersionedNiagaraEmitter EditableEmitter = EditableEmitterViewModel->GetEmitter(); FProperty* VersionProperty = FindFProperty<FProperty>(UNiagaraEmitter::StaticClass(), FName("VersionData")); FPropertyChangedEvent ChangeEvent = InChangedEvent ? *InChangedEvent : FPropertyChangedEvent(VersionProperty); EditableEmitter.Emitter->PostEditChangeProperty(ChangeEvent); } })
334 Вызывает SetCurrentMode(FNiagaraSystemToolkitModeBase::DefaultModeName)
336 Объявляет — FNiagaraEditorModule& NiagaraEditorModule = FModuleManager::LoadModuleChecked<FNiagaraEditorModule>("NiagaraEditor");
337 Вызывает AddMenuExtender(NiagaraEditorModule.GetMenuExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
338 Вызывает AddToolbarExtender(NiagaraEditorModule.GetToolBarExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
340 Вызывает RegenerateMenusAndToolbars()
342 Записывает в bChangesDiscarded значение false
343 Записывает в bScratchPadChangesDiscarded значение false
345 Вызывает GEditor->RegisterForUndo(this)
346 Ветка препроцессора — #if WITH_NIAGARA_GPU_PROFILER
347   Вызывает GpuProfilerListener.Reset(new FNiagaraGpuProfilerListener)
```

<a id="sym-388018"></a>

## FNiagaraSystemToolkit::InitializeInternal::__anon23b4702f0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 324 · function

```
FNiagaraSystemToolkit::InitializeInternal::__anon23b4702f0102(const FPropertyChangedEvent* InChangedEvent, FGuid SelectedVersion)
```

Лямбда AST · строки 324–332

```
323 Захват лямбды — [this]
325 Если (TSharedPtr<FNiagaraEmitterViewModel> EditableEmitterViewModel = SystemViewModel->GetEmitterHandleViewModels()[0]->GetEmitterViewModel())
327   Объявляет — FVersionedNiagaraEmitter EditableEmitter = EditableEmitterViewModel->GetEmitter();
328   Объявляет — FProperty* VersionProperty = FindFProperty<FProperty>(UNiagaraEmitter::StaticClass(), FName("VersionData"));
329   Объявляет — FPropertyChangedEvent ChangeEvent = InChangedEvent ? *InChangedEvent : FPropertyChangedEvent(VersionProperty);
330   Вызывает EditableEmitter.Emitter->PostEditChangeProperty(ChangeEvent)
```

<a id="sym-388019"></a>

## FNiagaraSystemToolkit::GetToolkitFName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 351 · function

```
FName FNiagaraSystemToolkit::GetToolkitFName() const
```

Возвращает результат FName с аргументами "Niagara". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 351–354

```
353 Возвращает FName("Niagara")
```

<a id="sym-388020"></a>

## FNiagaraSystemToolkit::GetBaseToolkitName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 356 · function

```
FText FNiagaraSystemToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "Niagara". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–359

```
358 Возвращает LOCTEXT("AppLabel", "Niagara")
```

<a id="sym-388021"></a>

## FNiagaraSystemToolkit::GetWorldCentricTabPrefix

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 361 · function

```
FString FNiagaraSystemToolkit::GetWorldCentricTabPrefix() const
```

AST · строки 361–364

```
363 Возвращает LOCTEXT("WorldCentricTabPrefix", "Niagara ").ToString()
```

<a id="sym-388022"></a>

## FNiagaraSystemToolkit::GetWorldCentricTabColorScale

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 367 · function

```
FLinearColor FNiagaraSystemToolkit::GetWorldCentricTabColorScale() const
```

AST · строки 367–370

```
369 Возвращает FNiagaraEditorModule::WorldCentricTabColorScale
```

<a id="sym-388023"></a>

## FNiagaraSystemToolkit::MatchesContext

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 372 · function

```
bool FNiagaraSystemToolkit::MatchesContext(const FTransactionContext & InContext,const TArray<TPair<UObject *,FTransactionObjectEvent>> & TransactionObjects) const
```

AST · строки 372–400

```
374 Объявляет — TArray<UNiagaraGraph*> Graphs;
376 Перебор — for (TSharedRef<FNiagaraScratchPadScriptViewModel> ScratchPadViewModel : SystemViewModel->GetScriptScratchPadViewModel()->GetScriptViewModels())
378   Вызывает Graphs.AddUnique(ScratchPadViewModel->GetGraphViewModel()->GetGraph())
381 Вызывает LastUndoGraphs.Empty()
383 Если (Graphs.Num() > 0)
385   Перебор — for (const TPair<UObject*, FTransactionObjectEvent>& TransactionObjectPair : TransactionObjects)
387     Объявляет — UObject* Object = TransactionObjectPair.Key;
388     Цикл с условием — while (Object != nullptr)
390       Если (Graphs.Contains(Object))
392         Вызывает LastUndoGraphs.AddUnique(Cast<UNiagaraGraph>(Object))
393         Возвращает true
395       Записывает в Object значение Object->GetOuter()
399 Возвращает LastUndoGraphs.Num() > 0
```

<a id="sym-388024"></a>

## FNiagaraSystemToolkit::PostUndo

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 402 · function

```
void FNiagaraSystemToolkit::PostUndo(bool bSuccess)
```

AST · строки 402–413

```
404 Перебор — for (TWeakObjectPtr<UNiagaraGraph> Graph : LastUndoGraphs)
406   Если (Graph.IsValid())
408     Вызывает Graph->NotifyGraphNeedsRecompile()
412 Вызывает LastUndoGraphs.Empty()
```

<a id="sym-388025"></a>

## FNiagaraSystemToolkit::SetupCommands

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 415 · function

```
void FNiagaraSystemToolkit::SetupCommands()
```

AST · строки 415–584

```
417 Вызывает GetToolkitCommands()->MapAction( FNiagaraEditorCommands::Get().Compile, FExecuteAction::CreateRaw(this, &FNiagaraSystemToolkit::CompileSystem, false))
421 Вызывает GetToolkitCommands()->MapAction( FNiagaraEditorCommands::Get().ResetSimulation, FExecuteAction::CreateRaw(this, &FNiagaraSystemToolkit::ResetSimulation))
425 Вызывает GetToolkitCommands()->MapAction( FNiagaraEditorCommands::Get().ToggleStatPerformance, FExecuteAction::CreateSP(this, &FNiagaraSystemToolkit::ToggleStatPerformance), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FNiagaraSystemToolkit::IsStatPerformanceChecked), FIsActionButtonVisible::CreateSP(this, &FNiagaraSystemToolkit::SupportsStatPerformance))
431 Вызывает GetToolkitCommands()->MapAction( FNiagaraEditorCommands::Get().ClearStatPerformance, FExecuteAction::CreateSP(this, &FNiagaraSystemToolkit::ClearStatPerformance))
434 Вызывает GetToolkitCommands()->MapAction( FNiagaraEditorCommands::Get().ToggleProfileInEditMode, FExecuteAction::CreateSP(this, &FNiagaraSystemToolkit::ToggleProfileInEditMode), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FNiagaraSystemToolkit::IsProfileInEditMode))
439 Вызывает GetToolkitCommands()->MapAction( FNiagaraEditorCommands::Get().ToggleStatPerformanceGPU, FExecuteAction::CreateSP(this, &FNiagaraSystemToolkit::ToggleStatPerformanceGPU), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FNiagaraSystemToolkit::IsStatPerformanceGPUChecked))
444 Вызывает GetToolkitCommands()->MapAction( FNiagaraEditorCommands::Get().ToggleStatPerformanceTypeAvg, FExecuteAction::CreateSP(this, &FNiagaraSystemToolkit::ToggleStatPerformanceTypeAvg), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FNiagaraSystemToolkit::IsStatPerformanceTypeAvg))
449 Вызывает GetToolkitCommands()->MapAction( FNiagaraEditorCommands::Get().ToggleStatPerformanceTypeMax, FExecuteAction::CreateSP(this, &FNiagaraSystemToolkit::ToggleStatPerformanceTypeMax), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FNiagaraSystemToolkit::IsStatPerformanceTypeMax))
454 Вызывает GetToolkitCommands()->MapAction( FNiagaraEditorCommands::Get().ToggleStatPerformanceModeAbsolute, FExecuteAction::CreateSP(this, &FNiagaraSystemToolkit::ToggleStatPerformanceModeAbsolute), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FNiagaraSystemToolkit::IsStatPerformanceModeAbsolute))
459 Вызывает GetToolkitCommands()->MapAction( FNiagaraEditorCommands::Get().ToggleStatPerformanceModePercent, FExecuteAction::CreateSP(this, &FNiagaraSystemToolkit::ToggleStatPerformanceModePercent), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FNiagaraSystemToolkit::IsStatPerformanceModePercent))
465 Вызывает GetToolkitCommands()->MapAction( FNiagaraEditorCommands::Get().ToggleBounds, FExecuteAction::CreateSP(this, &FNiagaraSystemToolkit::OnToggleBounds), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FNiagaraSystemToolkit::IsToggleBoundsChecked))
471 Вызывает GetToolkitCommands()->MapAction( FNiagaraEditorCommands::Get().ToggleBounds_SetFixedBounds_SelectedEmitters, FExecuteAction::CreateSP(this, &FNiagaraSystemToolkit::OnToggleBoundsSetFixedBounds_Emitters), FCanExecuteAction::CreateLambda([this]() { return (this->SystemToolkitMode == ESystemToolkitMode::System && this->SystemViewModel->GetSelectionViewModel()->GetSelectedEmitterHandleIds().Num() > 0) || this->SystemToolkitMode == ESystemToolkitMode::Emitter; }))
480 Вызывает GetToolkitCommands()->MapAction( FNiagaraEditorCommands::Get().ToggleBounds_SetFixedBounds_System, FExecuteAction::CreateSP(this, &FNiagaraSystemToolkit::OnToggleBoundsSetFixedBounds_System))
484 Вызывает GetToolkitCommands()->MapAction( FNiagaraEditorCommands::Get().SaveThumbnailImage, FExecuteAction::CreateSP(this, &FNiagaraSystemToolkit::CaptureAssetThumbnail))
488 Вызывает GetToolkitCommands()->MapAction( FNiagaraEditorCommands::Get().Apply, FExecuteAction::CreateSP(this, &FNiagaraSystemToolkit::OnApply), FCanExecuteAction::CreateSP(this, &FNiagaraSystemToolkit::OnApplyEnabled))
493 Вызывает GetToolkitCommands()->MapAction( FNiagaraEditorCommands::Get().ApplyScratchPadChanges, FExecuteAction::CreateSP(this, &FNiagaraSystemToolkit::OnApplyScratchPadChanges), FCanExecuteAction::CreateSP(this, &FNiagaraSystemToolkit::OnApplyScratchPadChangesEnabled))
498 Вызывает GetToolkitCommands()->MapAction( FNiagaraEditorCommands::Get().ToggleAutoPlay, FExecuteAction::CreateLambda([]() { UNiagaraEditorSettings* Settings = GetMutableDefault<UNiagaraEditorSettings>(); Settings->SetAutoPlay(!Settings->GetAutoPlay()); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([]() { return GetDefault<UNiagaraEditorSettings>()->GetAutoPlay(); }))
508 Вызывает GetToolkitCommands()->MapAction( FNiagaraEditorCommands::Get().ToggleResetSimulationOnChange, FExecuteAction::CreateLambda([]() { UNiagaraEditorSettings* Settings = GetMutableDefault<UNiagaraEditorSettings>(); Settings->SetResetSimulationOnChange(!Settings->GetResetSimulationOnChange()); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([]() { return GetDefault<UNiagaraEditorSettings>()->GetResetSimulationOnChange(); }))
518 Вызывает GetToolkitCommands()->MapAction( FNiagaraEditorCommands::Get().ToggleResimulateOnChangeWhilePaused, FExecuteAction::CreateLambda([]() { UNiagaraEditorSettings* Settings = GetMutableDefault<UNiagaraEditorSettings>(); Settings->SetResimulateOnChangeWhilePaused(!Settings->GetResimulateOnChangeWhilePaused()); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([]() { return GetDefault<UNiagaraEditorSettings>()->GetResimulateOnChangeWhilePaused(); }))
528 Вызывает GetToolkitCommands()->MapAction( FNiagaraEditorCommands::Get().ToggleResetDependentSystems, FExecuteAction::CreateLambda([]() { UNiagaraEditorSettings* Settings = GetMutableDefault<UNiagaraEditorSettings>(); Settings->SetResetDependentSystemsWhenEditingEmitters(!Settings->GetResetDependentSystemsWhenEditingEmitters()); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([]() { return GetDefault<UNiagaraEditorSettings>()->GetResetDependentSystemsWhenEditingEmitters(); }), FIsActionButtonVisible::CreateLambda([this]() { return SystemViewModel->GetEditMode() == ENiagaraSystemViewModelEditMode::EmitterAsset; }))
539 Вызывает GetToolkitCommands()->MapAction( FNiagaraEditorCommands::Get().IsolateSelectedEmitters, FExecuteAction::CreateLambda([this]() { SystemViewModel->IsolateSelectedEmitters(); }), FCanExecuteAction())
547 Вызывает GetToolkitCommands()->MapAction( FNiagaraEditorCommands::Get().EnableSelectedEmitters, FExecuteAction::CreateLambda([this]() { SystemViewModel->EnableSelectedEmitters(); }), FCanExecuteAction())
555 Вызывает GetToolkitCommands()->MapAction( FNiagaraEditorCommands::Get().DisableSelectedEmitters, FExecuteAction::CreateLambda([this]() { SystemViewModel->DisableSelectedEmitters(); }), FCanExecuteAction())
563 Вызывает GetToolkitCommands()->MapAction( FNiagaraEditorCommands::Get().OpenAddEmitterMenu, FExecuteAction::CreateSP(this, &FNiagaraSystemToolkit::OpenAddEmitterMenu), FCanExecuteAction::CreateSP(this, &FNiagaraSystemToolkit::CanAddEmitters), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &FNiagaraSystemToolkit::CanAddEmitters) )
571 Вызывает GetToolkitCommands()->MapAction( FNiagaraEditorCommands::Get().OpenDebugHUD, FExecuteAction::CreateSP(this, &FNiagaraSystemToolkit::OpenDebugHUD))
574 Вызывает GetToolkitCommands()->MapAction( FNiagaraEditorCommands::Get().OpenDebugOutliner, FExecuteAction::CreateSP(this, &FNiagaraSystemToolkit::OpenDebugOutliner))
577 Вызывает GetToolkitCommands()->MapAction( FNiagaraEditorCommands::Get().OpenAttributeSpreadsheet, FExecuteAction::CreateSP(this, &FNiagaraSystemToolkit::OpenAttributeSpreadsheet))
581 Вызывает GetToolkitCommands()->MapAction( FNiagaraEditorCommands::Get().EmitterVersioning, FExecuteAction::CreateSP(this, &FNiagaraSystemToolkit::ManageVersions))
```

<a id="sym-388026"></a>

## FNiagaraSystemToolkit::SetupCommands::__anon23b4702f0202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 475 · function

```
FNiagaraSystemToolkit::SetupCommands::__anon23b4702f0202()
```

Лямбда AST · строки 475–478

```
474 Захват лямбды — [this]
476 Возвращает (this->SystemToolkitMode == ESystemToolkitMode::System && this->SystemViewModel->GetSelectionViewModel()->GetSelectedEmitterHandleIds().Num() > 0) || this->SystemToolkitMode == ESystemToolkitMode::Emitter
```

<a id="sym-388027"></a>

## FNiagaraSystemToolkit::SetupCommands::__anon23b4702f0302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 501 · function

```
FNiagaraSystemToolkit::SetupCommands::__anon23b4702f0302()
```

Лямбда AST · строки 501–504

```
500 Захват лямбды — []
502 Объявляет — UNiagaraEditorSettings* Settings = GetMutableDefault<UNiagaraEditorSettings>();
503 Вызывает Settings->SetAutoPlay(!Settings->GetAutoPlay())
```

<a id="sym-388028"></a>

## FNiagaraSystemToolkit::SetupCommands::__anon23b4702f0402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 506 · function

```
FNiagaraSystemToolkit::SetupCommands::__anon23b4702f0402()
```

Лямбда AST · строки 506–506

```
506 Захват лямбды — []
506 Возвращает GetDefault<UNiagaraEditorSettings>()->GetAutoPlay()
```

<a id="sym-388029"></a>

## FNiagaraSystemToolkit::SetupCommands::__anon23b4702f0502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 511 · function

```
FNiagaraSystemToolkit::SetupCommands::__anon23b4702f0502()
```

Лямбда AST · строки 511–514

```
510 Захват лямбды — []
512 Объявляет — UNiagaraEditorSettings* Settings = GetMutableDefault<UNiagaraEditorSettings>();
513 Вызывает Settings->SetResetSimulationOnChange(!Settings->GetResetSimulationOnChange())
```

<a id="sym-388030"></a>

## FNiagaraSystemToolkit::SetupCommands::__anon23b4702f0602

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 516 · function

```
FNiagaraSystemToolkit::SetupCommands::__anon23b4702f0602()
```

Лямбда AST · строки 516–516

```
516 Захват лямбды — []
516 Возвращает GetDefault<UNiagaraEditorSettings>()->GetResetSimulationOnChange()
```

<a id="sym-388031"></a>

## FNiagaraSystemToolkit::SetupCommands::__anon23b4702f0702

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 521 · function

```
FNiagaraSystemToolkit::SetupCommands::__anon23b4702f0702()
```

Лямбда AST · строки 521–524

```
520 Захват лямбды — []
522 Объявляет — UNiagaraEditorSettings* Settings = GetMutableDefault<UNiagaraEditorSettings>();
523 Вызывает Settings->SetResimulateOnChangeWhilePaused(!Settings->GetResimulateOnChangeWhilePaused())
```

<a id="sym-388032"></a>

## FNiagaraSystemToolkit::SetupCommands::__anon23b4702f0802

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 526 · function

```
FNiagaraSystemToolkit::SetupCommands::__anon23b4702f0802()
```

Лямбда AST · строки 526–526

```
526 Захват лямбды — []
526 Возвращает GetDefault<UNiagaraEditorSettings>()->GetResimulateOnChangeWhilePaused()
```

<a id="sym-388033"></a>

## FNiagaraSystemToolkit::SetupCommands::__anon23b4702f0902

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 531 · function

```
FNiagaraSystemToolkit::SetupCommands::__anon23b4702f0902()
```

Лямбда AST · строки 531–534

```
530 Захват лямбды — []
532 Объявляет — UNiagaraEditorSettings* Settings = GetMutableDefault<UNiagaraEditorSettings>();
533 Вызывает Settings->SetResetDependentSystemsWhenEditingEmitters(!Settings->GetResetDependentSystemsWhenEditingEmitters())
```

<a id="sym-388034"></a>

## FNiagaraSystemToolkit::SetupCommands::__anon23b4702f0a02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 536 · function

```
FNiagaraSystemToolkit::SetupCommands::__anon23b4702f0a02()
```

Лямбда AST · строки 536–536

```
536 Захват лямбды — []
536 Возвращает GetDefault<UNiagaraEditorSettings>()->GetResetDependentSystemsWhenEditingEmitters()
```

<a id="sym-388035"></a>

## FNiagaraSystemToolkit::SetupCommands::__anon23b4702f0b02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 537 · function

```
FNiagaraSystemToolkit::SetupCommands::__anon23b4702f0b02()
```

Лямбда AST · строки 537–537

```
537 Захват лямбды — [this]
537 Возвращает SystemViewModel->GetEditMode() == ENiagaraSystemViewModelEditMode::EmitterAsset
```

<a id="sym-388036"></a>

## FNiagaraSystemToolkit::SetupCommands::__anon23b4702f0c02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 542 · function

```
FNiagaraSystemToolkit::SetupCommands::__anon23b4702f0c02()
```

Лямбда AST · строки 542–544

```
541 Захват лямбды — [this]
543 Вызывает SystemViewModel->IsolateSelectedEmitters()
```

<a id="sym-388037"></a>

## FNiagaraSystemToolkit::SetupCommands::__anon23b4702f0d02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 550 · function

```
FNiagaraSystemToolkit::SetupCommands::__anon23b4702f0d02()
```

Лямбда AST · строки 550–552

```
549 Захват лямбды — [this]
551 Вызывает SystemViewModel->EnableSelectedEmitters()
```

<a id="sym-388038"></a>

## FNiagaraSystemToolkit::SetupCommands::__anon23b4702f0e02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 558 · function

```
FNiagaraSystemToolkit::SetupCommands::__anon23b4702f0e02()
```

Лямбда AST · строки 558–560

```
557 Захват лямбды — [this]
559 Вызывает SystemViewModel->DisableSelectedEmitters()
```

<a id="sym-388039"></a>

## FNiagaraSystemToolkit::LinkCommandLists

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 586 · function

```
void FNiagaraSystemToolkit::LinkCommandLists()
```

AST · строки 586–591

```
589 Вызывает GetToolkitCommands()->Append(SystemViewModel->GetSequencer()->GetCommandBindings(ESequencerCommandBindings::Sequencer).ToSharedRef())
590 Вызывает SystemViewModel->GetSequencer()->GetCommandBindings(ESequencerCommandBindings::Sequencer)->Append(GetToolkitCommands())
```

<a id="sym-388040"></a>

## FNiagaraSystemToolkit::ManageVersions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 593 · function

```
void FNiagaraSystemToolkit::ManageVersions()
```

Передаёт управление TabManager->TryInvokeTab с аргументами FNiagaraSystemToolkitModeBase::VersioningTabID. Сам вызов записан как отдельная инструкция.

AST · строки 593–596

```
595 Вызывает TabManager->TryInvokeTab(FNiagaraSystemToolkitModeBase::VersioningTabID)
```

<a id="sym-388041"></a>

## FNiagaraSystemToolkit::GetEditedEmitterViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 598 · function

```
TSharedPtr<FNiagaraEmitterViewModel> FNiagaraSystemToolkit::GetEditedEmitterViewModel() const
```

AST · строки 598–601

```
600 Возвращает HasEmitter() ? SystemViewModel->GetEmitterHandleViewModels()[0]->GetEmitterViewModel() : TSharedPtr<FNiagaraEmitterViewModel>()
```

<a id="sym-388042"></a>

## FNiagaraSystemToolkit::OpenAddEmitterMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 603 · function

```
void FNiagaraSystemToolkit::OpenAddEmitterMenu()
```

AST · строки 603–619

```
605 Объявляет — IMainFrameModule& MainFrame = FModuleManager::LoadModuleChecked<IMainFrameModule>("MainFrame");
606 Объявляет — TSharedPtr<SWindow> ParentWindow = MainFrame.GetParentWindow();
608 Объявляет — FSoftObjectPath Path = GetDefault<UNiagaraEditorSettings>()->EmitterAssetWizardConfiguration;
609 Объявляет — UObject* ConfigUObject = Path.TryLoad();
610 Если (UTaggedAssetBrowserConfiguration* ConfigurationAsset = Cast<UTaggedAssetBrowserConfiguration>(ConfigUObject))
612   Объявляет — TSharedRef<SWindow> AddEmitterWindow = SNew(SNiagaraAddEmitterToSystemWindow, *ConfigurationAsset, GetSystemViewModel().ToSharedRef());
613   Вызывает FSlateApplication::Get().AddModalWindow(AddEmitterWindow, ParentWindow)
615 Иначе
617   Вызывает UE_LOGFMT(LogNiagaraEditor, Warning, "Could not find emitter wizard configuration asset. Check Niagara Editor settings under Project Settings")
```

<a id="sym-388043"></a>

## FNiagaraSystemToolkit::CanAddEmitters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 621 · function

```
bool FNiagaraSystemToolkit::CanAddEmitters() const
```

AST · строки 621–624

```
623 Возвращает GetSystemViewModel()->GetEditMode() == ENiagaraSystemViewModelEditMode::SystemAsset ? true : false
```

<a id="sym-388044"></a>

## FNiagaraSystemToolkit::GetSequencerAddMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 626 · function

```
void FNiagaraSystemToolkit::GetSequencerAddMenuContent(FMenuBuilder & MenuBuilder,TSharedRef<ISequencer> Sequencer)
```

AST · строки 626–633

```
628 Вызывает MenuBuilder.PushCommandList(GetToolkitCommands())
630 Вызывает MenuBuilder.AddMenuEntry(FNiagaraEditorCommands::Get().OpenAddEmitterMenu)
632 Вызывает MenuBuilder.PopCommandList()
```

<a id="sym-388045"></a>

## FNiagaraSystemToolkit::CaptureAssetThumbnail

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 635 · function

```
void FNiagaraSystemToolkit::CaptureAssetThumbnail() const
```

AST · строки 635–641

```
637 Если (Viewport.IsValid())
639   Вызывает Viewport->CreateThumbnail(SystemToolkitMode == ESystemToolkitMode::System ? static_cast<UObject*>(System) : Emitter, {})
```

<a id="sym-388046"></a>

## FNiagaraSystemToolkit::CaptureEmitterThumbnail

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 643 · function

```
void FNiagaraSystemToolkit::CaptureEmitterThumbnail(FGuid EmitterGuid)
```

AST · строки 643–653

```
645 Объявляет — TSharedPtr<FNiagaraEmitterHandleViewModel> EditableEmitterHandleViewModel = SystemViewModel->GetEmitterHandleViewModelById(EmitterGuid);
646 Если (EditableEmitterHandleViewModel)
648   Если (Viewport.IsValid())
650     Вызывает Viewport->CreateThumbnail(EditableEmitterHandleViewModel->GetEmitterViewModel()->GetEmitter().Emitter, EmitterGuid)
```

<a id="sym-388047"></a>

## FNiagaraSystemToolkit::OnThumbnailCaptured

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 655 · function

```
void FNiagaraSystemToolkit::OnThumbnailCaptured(UTexture2D * Thumbnail,TOptional<FGuid> EmitterGuid)
```

AST · строки 655–696

```
657 Если (SystemToolkitMode == ESystemToolkitMode::System)
659   Вызывает System->MarkPackageDirty()
661   Если (EmitterGuid.IsSet())
663     Если (TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel = GetSystemViewModel()->GetEmitterHandleViewModelById(EmitterGuid.GetValue()))
665       Вызывает EmitterHandleViewModel->GetEmitterViewModel()->GetEditorData().SetThumbnail(Thumbnail)
669     Вызывает GetSystemViewModel()->RestoreIsolatedEmitterState()
672     Если (Viewport.IsValid())
674       Вызывает Viewport->GetPreviewComponent()->MarkRenderStateDirty()
677   Иначе
679     Записывает в System->ThumbnailImage значение Thumbnail
682   Объявляет — FPropertyChangedEvent EmptyPropertyChangedEvent(nullptr);
683   Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Broadcast(System, EmptyPropertyChangedEvent)
685 Иначе
685   Если (SystemToolkitMode == ESystemToolkitMode::Emitter)
687     Объявляет — TSharedPtr<FNiagaraEmitterViewModel> EditableEmitterViewModel = SystemViewModel->GetEmitterHandleViewModels()[0]->GetEmitterViewModel();
688     Объявляет — UNiagaraEmitter* EditableEmitter = EditableEmitterViewModel->GetEmitter().Emitter;
689     Записывает в EditableEmitter->ThumbnailImage значение Thumbnail
690     Вызывает EditableEmitterViewModel->GetEditorData().SetThumbnail(Thumbnail)
691     Записывает в bEmitterThumbnailUpdated значение true
693     Объявляет — FPropertyChangedEvent EmptyPropertyChangedEvent(nullptr);
694     Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Broadcast(EditableEmitter, EmptyPropertyChangedEvent)
```

<a id="sym-388048"></a>

## FNiagaraSystemToolkit::ResetSimulation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 698 · function

```
void FNiagaraSystemToolkit::ResetSimulation()
```

Передаёт управление SystemViewModel->ResetSystem с аргументами FNiagaraSystemViewModel::ETimeResetMode::AllowResetTime, FNiagaraSystemViewModel::EMultiResetMode::AllowResetAllInstances, FNiagaraSystemViewModel::EReinitMode::ReinitializeSystem. Сам вызов записан как отдельная инструкция.

AST · строки 698–701

```
700 Вызывает SystemViewModel->ResetSystem(FNiagaraSystemViewModel::ETimeResetMode::AllowResetTime, FNiagaraSystemViewModel::EMultiResetMode::AllowResetAllInstances, FNiagaraSystemViewModel::EReinitMode::ReinitializeSystem)
```

<a id="sym-388049"></a>

## FNiagaraSystemToolkit::GenerateBoundsMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 703 · function

```
TSharedRef<SWidget> FNiagaraSystemToolkit::GenerateBoundsMenuContent(TSharedRef<FUICommandList> InCommandList)
```

AST · строки 703–734

```
705 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
706 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, InCommandList);
708 Если (SystemToolkitMode == ESystemToolkitMode::System)
710   Вызывает MenuBuilder.AddMenuEntry(FNiagaraEditorCommands::Get().ToggleBounds_SetFixedBounds_System)
713 Вызывает MenuBuilder.AddMenuEntry(FNiagaraEditorCommands::Get().ToggleBounds_SetFixedBounds_SelectedEmitters)
715 Вызывает MenuBuilder.AddMenuSeparator()
717 Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel> EmitterViewModel : SystemViewModel->GetEmitterHandleViewModels())
719   Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("ShowEmitterBounds", "Show {0} Emitter Bounds"), EmitterViewModel->GetNameText()), LOCTEXT("ShowEmitterBoundsTooltip", "Shows the emitter bounds."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FNiagaraSystemToolkit::ToggleShowEmitterBounds, EmitterViewModel), FCanExecuteAction::CreateSP(this, &FNiagaraSystemToolkit::CanShowEmitterBounds), FIsActionChecked::CreateSP(this, &FNiagaraSystemToolkit::IsShowEmitterBounds, EmitterViewModel) ), NAME_None, EUserInterfaceActionType::ToggleButton )
733 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-388050"></a>

## FNiagaraSystemToolkit::GenerateStatConfigMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 736 · function

```
TSharedRef<SWidget> FNiagaraSystemToolkit::GenerateStatConfigMenuContent(TSharedRef<FUICommandList> InCommandList)
```

AST · строки 736–753

```
738 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
739 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, InCommandList);
741 Вызывает MenuBuilder.AddMenuEntry(FNiagaraEditorCommands::Get().ClearStatPerformance)
742 Вызывает MenuBuilder.AddMenuEntry(FNiagaraEditorCommands::Get().ToggleProfileInEditMode)
743 Вызывает MenuBuilder.AddMenuSeparator()
744 Вызывает MenuBuilder.AddMenuEntry(FNiagaraEditorCommands::Get().ToggleStatPerformanceGPU)
745 Вызывает MenuBuilder.AddMenuSeparator()
746 Вызывает MenuBuilder.AddMenuEntry(FNiagaraEditorCommands::Get().ToggleStatPerformanceTypeAvg)
747 Вызывает MenuBuilder.AddMenuEntry(FNiagaraEditorCommands::Get().ToggleStatPerformanceTypeMax)
748 Вызывает MenuBuilder.AddMenuSeparator()
749 Вызывает MenuBuilder.AddMenuEntry(FNiagaraEditorCommands::Get().ToggleStatPerformanceModePercent)
750 Вызывает MenuBuilder.AddMenuEntry(FNiagaraEditorCommands::Get().ToggleStatPerformanceModeAbsolute)
752 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-388051"></a>

## FNiagaraSystemToolkit::GetNiagaraSystemMessageLogName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 755 · function

```
const FName FNiagaraSystemToolkit::GetNiagaraSystemMessageLogName(UNiagaraSystem * InSystem) const
```

AST · строки 755–760

```
757 Вызывает checkf(InSystem, TEXT("Tried to get MessageLog name for NiagaraSystem but InSystem was null!"))
758 Объявляет — FName LogListingName = *FString::Printf(TEXT("%s_%s_MessageLog"), *FString::FromInt(InSystem->GetUniqueID()), *InSystem->GetName());
759 Возвращает LogListingName
```

<a id="sym-388052"></a>

## FNiagaraSystemToolkit::GetVersionButtonLabel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 762 · function

```
FText FNiagaraSystemToolkit::GetVersionButtonLabel() const
```

AST · строки 762–775

```
764 Объявляет — FText BaseLabel = LOCTEXT("NiagaraShowEmitterVersions", "Versioning");
765 Объявляет — TSharedPtr<FNiagaraEmitterViewModel> EmitterViewModel = GetEditedEmitterViewModel();
766 Если (EmitterViewModel && EmitterViewModel->GetEmitter().Emitter->IsVersioningEnabled())
768   Если (FVersionedNiagaraEmitterData* EmitterData = EmitterViewModel->GetEmitter().GetEmitterData())
770     Объявляет — FNiagaraAssetVersion ExposedVersion = EmitterViewModel->GetEmitter().Emitter->GetExposedVersion();
771     Возвращает FText::Format(FText::FromString("{0} ({1}.{2}{3})"), BaseLabel, EmitterData->Version.MajorVersion, EmitterData->Version.MinorVersion, EmitterData->Version <= ExposedVersion ? FText::FromString("*") : FText())
774 Возвращает BaseLabel
```

<a id="sym-388053"></a>

## FNiagaraSystemToolkit::GetEmitterVersions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 777 · function

```
TArray<FNiagaraAssetVersion> FNiagaraSystemToolkit::GetEmitterVersions() const
```

AST · строки 777–785

```
779 Объявляет — TArray<FNiagaraAssetVersion> Result;
780 Если (TSharedPtr<FNiagaraEmitterViewModel> EmitterViewModel = GetEditedEmitterViewModel())
782   Вызывает Result.Append(EmitterViewModel->GetEmitter().Emitter->GetAllAvailableVersions())
784 Возвращает Result
```

<a id="sym-388054"></a>

## FNiagaraSystemToolkit::GenerateVersioningDropdownMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 787 · function

```
TSharedRef<SWidget> FNiagaraSystemToolkit::GenerateVersioningDropdownMenu(TSharedRef<FUICommandList> InCommandList)
```

AST · строки 787–804

```
789 Объявляет — constexpr bool bShouldCloseWindowAfterMenuSelection = true;
790 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, InCommandList);
792 Объявляет — TArray<FNiagaraAssetVersion> AssetVersions = GetEmitterVersions();
793 Перебор — for (FNiagaraAssetVersion& Version : AssetVersions)
795   Объявляет — FText Tooltip = LOCTEXT("NiagaraSelectVersion", "Select this emitter version to edit");
796   Объявляет — FUIAction UIAction(FExecuteAction::CreateSP(this, &FNiagaraSystemToolkit::SwitchToVersion, Version.VersionGuid), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FNiagaraSystemToolkit::IsVersionSelected, Version));
799   Объявляет — TAttribute<FText> Label = TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &FNiagaraSystemToolkit::GetVersionMenuLabel, Version));
800   Вызывает MenuBuilder.AddMenuEntry(Label, Tooltip, FSlateIcon(), UIAction, NAME_None, EUserInterfaceActionType::RadioButton)
803 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-388055"></a>

## FNiagaraSystemToolkit::SwitchToVersion

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 806 · function

```
void FNiagaraSystemToolkit::SwitchToVersion(FGuid VersionGuid)
```

AST · строки 806–823

```
808 Если (TSharedPtr<FNiagaraEmitterViewModel> EmitterViewModel = GetEditedEmitterViewModel())
810   Если (EmitterViewModel->GetEmitter().Version == VersionGuid)
812     Завершает вызов без значения
815   Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangeEmitterVersion", "Switch to emitter version"));
816   Вызывает InitializeRapidIterationParameters(FVersionedNiagaraEmitter(EmitterViewModel->GetEmitter().Emitter, VersionGuid))
817   Если (GetSystemViewModel()->ChangeEmitterVersion(EmitterViewModel->GetEmitter(), VersionGuid))
819     Вызывает GetSystemViewModel()->GetSelectionViewModel()->EmptySelection()
820     Вызывает GetSystemViewModel()->GetSelectionViewModel()->AddEntryToSelectionByDisplayedObjectDeferred(EmitterViewModel->GetEmitter().Emitter)
```

<a id="sym-388056"></a>

## FNiagaraSystemToolkit::IsVersionSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 825 · function

```
bool FNiagaraSystemToolkit::IsVersionSelected(FNiagaraAssetVersion Version) const
```

AST · строки 825–828

```
827 Возвращает HasEmitter() && GetEditedEmitterViewModel()->GetEmitter().Version == Version.VersionGuid
```

<a id="sym-388057"></a>

## FNiagaraSystemToolkit::GetVersionMenuLabel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 830 · function

```
FText FNiagaraSystemToolkit::GetVersionMenuLabel(FNiagaraAssetVersion Version) const
```

AST · строки 830–835

```
832 Объявляет — TSharedPtr<FNiagaraEmitterViewModel> EmitterViewModel = GetEditedEmitterViewModel();
833 Объявляет — bool bIsExposed = EmitterViewModel && Version == EmitterViewModel->GetEmitter().Emitter->GetExposedVersion();
834 Возвращает FText::Format(FText::FromString("v{0}.{1} {2}"), Version.MajorVersion, Version.MinorVersion, bIsExposed ? LOCTEXT("NiagaraExposedVersionHint", "(exposed)") : FText())
```

<a id="sym-388058"></a>

## FNiagaraSystemToolkit::GenerateCompileMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 837 · function

```
TSharedRef<SWidget> FNiagaraSystemToolkit::GenerateCompileMenuContent()
```

AST · строки 837–863

```
839 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
840 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, nullptr);
842 Объявляет — FUIAction Action( FExecuteAction::CreateStatic(&FNiagaraSystemToolkit::ToggleCompileEnabled), FCanExecuteAction(), FIsActionChecked::CreateStatic(&FNiagaraSystemToolkit::IsAutoCompileEnabled));
847 Объявляет — FUIAction FullRebuildAction( FExecuteAction::CreateRaw(this, &FNiagaraSystemToolkit::CompileSystem, true));
851 Объявляет — static const FName CompileStatusBackground("AssetEditor.CompileStatus.Background");
852 Объявляет — static const FName CompileStatusUnknown("AssetEditor.CompileStatus.Overlay.Unknown");
855 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("FullRebuild", "Full Rebuild"), LOCTEXT("FullRebuildTooltip", "Triggers a full rebuild of this system, ignoring the change tracking."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), CompileStatusBackground, NAME_None, CompileStatusUnknown), FullRebuildAction, NAME_None, EUserInterfaceActionType::Button)
859 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("AutoCompile", "Automatically compile when graph changes"), FText(), FSlateIcon(), Action, NAME_None, EUserInterfaceActionType::ToggleButton)
862 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-388059"></a>

## FNiagaraSystemToolkit::GetCompileStatusImage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 865 · function

```
FSlateIcon FNiagaraSystemToolkit::GetCompileStatusImage() const
```

AST · строки 865–888

```
867 Объявляет — ENiagaraScriptCompileStatus Status = SystemViewModel->GetLatestCompileStatus();
869 Объявляет — static const FName CompileStatusBackground("AssetEditor.CompileStatus.Background");
870 Объявляет — static const FName CompileStatusUnknown("AssetEditor.CompileStatus.Overlay.Unknown");
871 Объявляет — static const FName CompileStatusError("AssetEditor.CompileStatus.Overlay.Error");
872 Объявляет — static const FName CompileStatusGood("AssetEditor.CompileStatus.Overlay.Good");
873 Объявляет — static const FName CompileStatusWarning("AssetEditor.CompileStatus.Overlay.Warning");
875 Выбор ветви — switch (Status)
877   Ветка default
878   Ветка ENiagaraScriptCompileStatus::NCS_Unknown
879   Ветка ENiagaraScriptCompileStatus::NCS_Dirty
880     Возвращает FSlateIcon(FAppStyle::Get().GetStyleSetName(), CompileStatusBackground, NAME_None, CompileStatusUnknown)
881   Ветка ENiagaraScriptCompileStatus::NCS_Error
882     Возвращает FSlateIcon(FAppStyle::Get().GetStyleSetName(), CompileStatusBackground, NAME_None, CompileStatusError)
883   Ветка ENiagaraScriptCompileStatus::NCS_UpToDate
884     Возвращает FSlateIcon(FAppStyle::Get().GetStyleSetName(), CompileStatusBackground, NAME_None, CompileStatusGood)
885   Ветка ENiagaraScriptCompileStatus::NCS_UpToDateWithWarnings
886     Возвращает FSlateIcon(FAppStyle::Get().GetStyleSetName(), CompileStatusBackground, NAME_None, CompileStatusWarning)
```

<a id="sym-388060"></a>

## FNiagaraSystemToolkit::GetCompileStatusTooltip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 890 · function

```
FText FNiagaraSystemToolkit::GetCompileStatusTooltip() const
```

AST · строки 890–894

```
892 Объявляет — ENiagaraScriptCompileStatus Status = SystemViewModel->GetLatestCompileStatus();
893 Возвращает FNiagaraEditorUtilities::StatusToText(Status)
```

<a id="sym-388061"></a>

## FNiagaraSystemToolkit::CompileSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 897 · function

```
void FNiagaraSystemToolkit::CompileSystem(bool bFullRebuild)
```

Передаёт управление SystemViewModel->CompileSystem с аргументами bFullRebuild. Сам вызов записан как отдельная инструкция.

AST · строки 897–900

```
899 Вызывает SystemViewModel->CompileSystem(bFullRebuild)
```

<a id="sym-388062"></a>

## FNiagaraSystemToolkit::GetSystemViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 902 · function

```
TSharedPtr<FNiagaraSystemViewModel> FNiagaraSystemToolkit::GetSystemViewModel() const
```

AST · строки 902–905

```
904 Возвращает SystemViewModel
```

<a id="sym-388063"></a>

## FNiagaraSystemToolkit::GetSimCacheViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 907 · function

```
TSharedPtr<FNiagaraSimCacheViewModel> FNiagaraSystemToolkit::GetSimCacheViewModel()
```

AST · строки 907–910

```
909 Возвращает SimCacheViewModel
```

<a id="sym-388064"></a>

## FNiagaraSystemToolkit::GetSystemGraphSelectionViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 912 · function

```
TSharedPtr<FNiagaraSystemGraphSelectionViewModel> FNiagaraSystemToolkit::GetSystemGraphSelectionViewModel()
```

Возвращает результат SystemViewModel->GetSystemGraphSelectionViewModel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 912–915

```
914 Возвращает SystemViewModel->GetSystemGraphSelectionViewModel()
```

<a id="sym-388065"></a>

## FNiagaraSystemToolkit::RegisterToolbarTab

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 917 · function

```
void FNiagaraSystemToolkit::RegisterToolbarTab(const TSharedRef<FTabManager> & InTabManager)
```

Передаёт управление FAssetEditorToolkit::RegisterTabSpawners с аргументами InTabManager. Сам вызов записан как отдельная инструкция.

AST · строки 917–920

```
919 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
```

<a id="sym-388066"></a>

## FNiagaraSystemToolkit::GetEditedAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 922 · function

```
FAssetData FNiagaraSystemToolkit::GetEditedAsset() const
```

AST · строки 922–933

```
924 Если (HasEmitter())
926   Возвращает FAssetData(Emitter)
928 Если (HasSystem())
930   Возвращает FAssetData(System)
932 Возвращает FAssetData()
```

<a id="sym-388067"></a>

## FNiagaraSystemToolkit::GetObjectsBeingEdited

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 935 · function

```
const TArray<UObject * > & FNiagaraSystemToolkit::GetObjectsBeingEdited() const
```

Возвращает результат GetEditingObjects без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 935–938

```
937 Возвращает GetEditingObjects()
```

<a id="sym-388068"></a>

## FNiagaraSystemToolkit::OnToggleBounds

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 940 · function

```
void FNiagaraSystemToolkit::OnToggleBounds()
```

Передаёт управление ToggleDrawOption с аргументами SNiagaraSystemViewport::Bounds. Сам вызов записан как отдельная инструкция.

AST · строки 940–943

```
942 Вызывает ToggleDrawOption(SNiagaraSystemViewport::Bounds)
```

<a id="sym-388069"></a>

## FNiagaraSystemToolkit::IsToggleBoundsChecked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 945 · function

```
bool FNiagaraSystemToolkit::IsToggleBoundsChecked() const
```

Возвращает результат IsDrawOptionEnabled с аргументами SNiagaraSystemViewport::Bounds. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 945–948

```
947 Возвращает IsDrawOptionEnabled(SNiagaraSystemViewport::Bounds)
```

<a id="sym-388070"></a>

## FNiagaraSystemToolkit::CanShowEmitterBounds

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 950 · function

```
bool FNiagaraSystemToolkit::CanShowEmitterBounds() const
```

AST · строки 950–953

```
952 Возвращает SystemViewModel->GetSystem().bFixedBounds == false
```

<a id="sym-388071"></a>

## FNiagaraSystemToolkit::IsShowEmitterBounds

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 955 · function

```
bool FNiagaraSystemToolkit::IsShowEmitterBounds(TSharedRef<FNiagaraEmitterHandleViewModel> EmitterViewModel) const
```

AST · строки 955–959

```
957 Объявляет — FNiagaraEmitterHandle* EmitterHandle = EmitterViewModel->GetEmitterHandle();
958 Возвращает EmitterHandle ? EmitterHandle->GetDebugShowBounds() : false
```

<a id="sym-388072"></a>

## FNiagaraSystemToolkit::ToggleShowEmitterBounds

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 961 · function

```
void FNiagaraSystemToolkit::ToggleShowEmitterBounds(TSharedRef<FNiagaraEmitterHandleViewModel> EmitterViewModel)
```

AST · строки 961–971

```
963 Если (FNiagaraEmitterHandle* EmitterHandle = EmitterViewModel->GetEmitterHandle())
965   Вызывает EmitterHandle->SetDebugShowBounds(!EmitterHandle->GetDebugShowBounds())
966   Если (Viewport.IsValid())
968     Вызывает Viewport->RefreshViewport()
```

<a id="sym-388073"></a>

## FNiagaraSystemToolkit::ToggleDrawOption

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 973 · function

```
void FNiagaraSystemToolkit::ToggleDrawOption(int32 Element)
```

AST · строки 973–980

```
975 Если (Viewport.IsValid() && Viewport->GetViewportClient().IsValid())
977   Вызывает Viewport->ToggleDrawElement((SNiagaraSystemViewport::EDrawElements)Element)
978   Вызывает Viewport->RefreshViewport()
```

<a id="sym-388074"></a>

## FNiagaraSystemToolkit::IsDrawOptionEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 982 · function

```
bool FNiagaraSystemToolkit::IsDrawOptionEnabled(int32 Element) const
```

AST · строки 982–992

```
984 Если (Viewport.IsValid() && Viewport->GetViewportClient().IsValid())
986   Возвращает Viewport->GetDrawElement((SNiagaraSystemViewport::EDrawElements)Element)
988 Иначе
990   Возвращает false
```

<a id="sym-388075"></a>

## FNiagaraSystemToolkit::OpenDebugHUD

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 994 · function

```
void FNiagaraSystemToolkit::OpenDebugHUD()
```

AST · строки 994–999

```
996 Ветка препроцессора — #if WITH_NIAGARA_DEBUGGER
997   Вызывает SNiagaraDebugger::InvokeDebugger(&SystemViewModel->GetSystem())
```

<a id="sym-388076"></a>

## FNiagaraSystemToolkit::OpenDebugOutliner

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 1001 · function

```
void FNiagaraSystemToolkit::OpenDebugOutliner()
```

AST · строки 1001–1012

```
1003 Ветка препроцессора — #if WITH_NIAGARA_DEBUGGER
1004   Объявляет — TSharedPtr<SDockTab> DebugTab = FGlobalTabmanager::Get()->TryInvokeTab(SNiagaraDebugger::DebugWindowName);
1006   Если (DebugTab.IsValid())
1008     Объявляет — TSharedRef<SNiagaraDebugger> Content = StaticCastSharedRef<SNiagaraDebugger>(DebugTab->GetContent());
1009     Вызывает Content->FocusOutlineTab()
```

<a id="sym-388077"></a>

## FNiagaraSystemToolkit::OpenAttributeSpreadsheet

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 1014 · function

```
void FNiagaraSystemToolkit::OpenAttributeSpreadsheet()
```

Передаёт управление InvokeTab с аргументами FNiagaraSystemToolkitModeBase::DebugCacheSpreadsheetTabID. Сам вызов записан как отдельная инструкция.

AST · строки 1014–1017

```
1016 Вызывает InvokeTab(FNiagaraSystemToolkitModeBase::DebugCacheSpreadsheetTabID)
```

<a id="sym-388078"></a>

## FNiagaraSystemToolkit::OnToggleBoundsSetFixedBounds_Emitters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 1020 · function

```
void FNiagaraSystemToolkit::OnToggleBoundsSetFixedBounds_Emitters()
```

AST · строки 1020–1025

```
1022 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetFixedBoundsEmitters", "Set Fixed Bounds (Emitters)"));
1024 Вызывает SystemViewModel->UpdateEmitterFixedBounds()
```

<a id="sym-388079"></a>

## FNiagaraSystemToolkit::OnToggleBoundsSetFixedBounds_System

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 1027 · function

```
void FNiagaraSystemToolkit::OnToggleBoundsSetFixedBounds_System()
```

AST · строки 1027–1032

```
1029 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetFixedBoundsSystem", "Set Fixed Bounds (System)"));
1031 Вызывает SystemViewModel->UpdateSystemFixedBounds()
```

<a id="sym-388080"></a>

## FNiagaraSystemToolkit::SupportsStatPerformance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 1034 · function

```
bool FNiagaraSystemToolkit::SupportsStatPerformance() const
```

AST · строки 1034–1041

```
1036 Ветка препроцессора — #if STATS
1037   Возвращает SystemViewModel->GetSystem().GetPerformanceStateScopeMode() != ENiagaraPerformanceStateScopeMode::None
1038   Ветка препроцессора — #else
1039     Возвращает false
```

<a id="sym-388081"></a>

## FNiagaraSystemToolkit::ClearStatPerformance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 1044 · function

```
void FNiagaraSystemToolkit::ClearStatPerformance()
```

AST · строки 1044–1050

```
1046 Ветка препроцессора — #if STATS
1047   Вызывает SystemViewModel->ClearSystemStats()
1048   Вызывает SystemViewModel->ClearEmitterStats()
```

<a id="sym-388082"></a>

## FNiagaraSystemToolkit::ToggleStatPerformance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 1052 · function

```
void FNiagaraSystemToolkit::ToggleStatPerformance()
```

AST · строки 1052–1066

```
1054 Объявляет — const bool IsEnabled = IsStatPerformanceChecked();
1055 Если (SystemViewModel.IsValid())
1057   Вызывает SystemViewModel->SetPerformanceStatsEnabled(!IsEnabled)
1059   Объявляет — const bool bCompileForEdit = !IsEnabled ? bProfileInEditMode : true;
1060   Вызывает SystemViewModel->SetCompileForEdit(bCompileForEdit)
1062 Если (IsStatPerformanceGPUChecked() == IsEnabled)
1064   Вызывает ToggleStatPerformanceGPU()
```

<a id="sym-388083"></a>

## FNiagaraSystemToolkit::ToggleStatPerformanceTypeAvg

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 1068 · function

```
void FNiagaraSystemToolkit::ToggleStatPerformanceTypeAvg()
```

Выполняет присваивание SystemViewModel->StatEvaluationType из ENiagaraStatEvaluationType::Average. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1068–1071

```
1070 Записывает в SystemViewModel->StatEvaluationType значение ENiagaraStatEvaluationType::Average
```

<a id="sym-388084"></a>

## FNiagaraSystemToolkit::ToggleStatPerformanceTypeMax

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 1073 · function

```
void FNiagaraSystemToolkit::ToggleStatPerformanceTypeMax()
```

Выполняет присваивание SystemViewModel->StatEvaluationType из ENiagaraStatEvaluationType::Maximum. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1073–1076

```
1075 Записывает в SystemViewModel->StatEvaluationType значение ENiagaraStatEvaluationType::Maximum
```

<a id="sym-388085"></a>

## FNiagaraSystemToolkit::IsStatPerformanceTypeAvg

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 1078 · function

```
bool FNiagaraSystemToolkit::IsStatPerformanceTypeAvg()
```

Результат определяет оператор == для левого операнда SystemViewModel->StatEvaluationType и правого операнда ENiagaraStatEvaluationType::Average.

AST · строки 1078–1081

```
1080 Возвращает SystemViewModel->StatEvaluationType == ENiagaraStatEvaluationType::Average
```

<a id="sym-388086"></a>

## FNiagaraSystemToolkit::IsStatPerformanceTypeMax

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 1083 · function

```
bool FNiagaraSystemToolkit::IsStatPerformanceTypeMax()
```

Результат определяет оператор == для левого операнда SystemViewModel->StatEvaluationType и правого операнда ENiagaraStatEvaluationType::Maximum.

AST · строки 1083–1086

```
1085 Возвращает SystemViewModel->StatEvaluationType == ENiagaraStatEvaluationType::Maximum
```

<a id="sym-388087"></a>

## FNiagaraSystemToolkit::ToggleStatPerformanceModePercent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 1088 · function

```
void FNiagaraSystemToolkit::ToggleStatPerformanceModePercent()
```

Выполняет присваивание SystemViewModel->StatDisplayMode из ENiagaraStatDisplayMode::Percent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1088–1091

```
1090 Записывает в SystemViewModel->StatDisplayMode значение ENiagaraStatDisplayMode::Percent
```

<a id="sym-388088"></a>

## FNiagaraSystemToolkit::ToggleStatPerformanceModeAbsolute

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 1093 · function

```
void FNiagaraSystemToolkit::ToggleStatPerformanceModeAbsolute()
```

Выполняет присваивание SystemViewModel->StatDisplayMode из ENiagaraStatDisplayMode::Absolute. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1093–1096

```
1095 Записывает в SystemViewModel->StatDisplayMode значение ENiagaraStatDisplayMode::Absolute
```

<a id="sym-388089"></a>

## FNiagaraSystemToolkit::IsStatPerformanceModePercent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 1098 · function

```
bool FNiagaraSystemToolkit::IsStatPerformanceModePercent()
```

Результат определяет оператор == для левого операнда SystemViewModel->StatDisplayMode и правого операнда ENiagaraStatDisplayMode::Percent.

AST · строки 1098–1101

```
1100 Возвращает SystemViewModel->StatDisplayMode == ENiagaraStatDisplayMode::Percent
```

<a id="sym-388090"></a>

## FNiagaraSystemToolkit::IsStatPerformanceModeAbsolute

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 1103 · function

```
bool FNiagaraSystemToolkit::IsStatPerformanceModeAbsolute()
```

Результат определяет оператор == для левого операнда SystemViewModel->StatDisplayMode и правого операнда ENiagaraStatDisplayMode::Absolute.

AST · строки 1103–1106

```
1105 Возвращает SystemViewModel->StatDisplayMode == ENiagaraStatDisplayMode::Absolute
```

<a id="sym-388091"></a>

## FNiagaraSystemToolkit::IsStatPerformanceChecked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 1108 · function

```
bool FNiagaraSystemToolkit::IsStatPerformanceChecked()
```

AST · строки 1108–1111

```
1110 Возвращает SystemViewModel.IsValid() ? SystemViewModel->IsPerformanceStatsEnabled() : false
```

<a id="sym-388092"></a>

## FNiagaraSystemToolkit::ToggleStatPerformanceGPU

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 1113 · function

```
void FNiagaraSystemToolkit::ToggleStatPerformanceGPU()
```

AST · строки 1113–1121

```
1115 Ветка препроцессора — #if WITH_NIAGARA_GPU_PROFILER
1116   Если (GpuProfilerListener)
1118     Вызывает GpuProfilerListener->SetEnabled(!GpuProfilerListener->IsEnabled())
```

<a id="sym-388093"></a>

## FNiagaraSystemToolkit::IsStatPerformanceGPUChecked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 1123 · function

```
bool FNiagaraSystemToolkit::IsStatPerformanceGPUChecked()
```

AST · строки 1123–1132

```
1125 Ветка препроцессора — #if WITH_NIAGARA_GPU_PROFILER
1126   Если (GpuProfilerListener)
1128     Возвращает GpuProfilerListener->IsEnabled()
1131 Возвращает false
```

<a id="sym-388094"></a>

## FNiagaraSystemToolkit::ToggleProfileInEditMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 1134 · function

```
void FNiagaraSystemToolkit::ToggleProfileInEditMode()
```

AST · строки 1134–1142

```
1136 Записывает в bProfileInEditMode значение !bProfileInEditMode
1138 Если (SystemViewModel.IsValid() && IsStatPerformanceChecked())
1140   Вызывает SystemViewModel->SetCompileForEdit(bProfileInEditMode)
```

<a id="sym-388095"></a>

## FNiagaraSystemToolkit::IsProfileInEditMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 1144 · function

```
bool FNiagaraSystemToolkit::IsProfileInEditMode() const
```

AST · строки 1144–1147

```
1146 Возвращает bProfileInEditMode
```

<a id="sym-388096"></a>

## FNiagaraSystemToolkit::UpdateOriginalEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 1149 · function

```
void FNiagaraSystemToolkit::UpdateOriginalEmitter()
```

AST · строки 1149–1236

```
1151 Вызывает checkf(SystemToolkitMode == ESystemToolkitMode::Emitter, TEXT("There is no original emitter to update in system mode."))
1153 Объявляет — TSharedPtr<FNiagaraEmitterViewModel> EditableEmitterViewModel = SystemViewModel->GetEmitterHandleViewModels()[0]->GetEmitterViewModel();
1154 Объявляет — FVersionedNiagaraEmitter EditableEmitter = EditableEmitterViewModel->GetEmitter();
1155 Объявляет — FVersionedNiagaraEmitterData* EditableEmitterData = EditableEmitter.GetEmitterData();
1156 Объявляет — UNiagaraEmitter* Source = Emitter;
1157 Если (EditableEmitter.Emitter->GetChangeId() != LastSyncedEmitterChangeId)
1159   Если (EditableEmitter.Emitter->IsVersioningEnabled() && EditableEmitterData->Version <= EditableEmitter.Emitter->GetExposedVersion())
1161     Объявляет — FSuppressableWarningDialog::FSetupInfo Info( LOCTEXT("ApplyExposedVersionChangesPrompt", "You are about to apply changes to an already exposed asset version. Saving these changes will force-push them out to existing usages!\nConsider creating a new version instead to make those changes."), LOCTEXT("ApplyExposedVersionChangesTitle", "Warning: editing exposed emitter version"), TEXT("ApplyExposedEmitterChanges"));
1165     Записывает в Info.ConfirmText значение LOCTEXT("ApplyExposedVersionChanges_ConfirmText", "Apply Changes")
1166     Записывает в Info.CancelText значение LOCTEXT("ApplyExposedVersionChanges_CancelText", "Cancel")
1167     Записывает в Info.CheckBoxText значение LOCTEXT("ApplyExposedVersionChanges_CheckBoxText", "Don't Ask Again")
1169     Если (FSuppressableWarningDialog(Info).ShowModal() == FSuppressableWarningDialog::EResult::Cancel)
1171       Завершает вызов без значения
1175   Объявляет — const FScopedBusyCursor BusyCursor;
1176   Объявляет — const FText LocalizedScriptEditorApply = NSLOCTEXT("UnrealEd", "ToolTip_NiagaraEmitterEditorApply", "Apply changes to original emitter and its use in the world.");
1177   Вызывает GWarn->BeginSlowTask(LocalizedScriptEditorApply, true)
1178   Вызывает GWarn->StatusUpdate(1, 1, LocalizedScriptEditorApply)
1180   Если (Source->IsSelected())
1182     Вызывает GEditor->GetSelectedObjects()->Deselect(Source)
1185   Вызывает ResetLoaders(Source->GetOutermost())
1187   Объявляет — TArray<UNiagaraScript*> AllScripts;
1188   Вызывает EditableEmitterData->GetScripts(AllScripts, true)
1189   Перебор — for (UNiagaraScript* Script : AllScripts)
1191     Вызывает checkfSlow(Script->AreScriptAndSourceSynchronized(), TEXT("Editable Emitter Script change ID is out of date when applying to Original Emitter!"))
1193   Вызывает Source->PreEditChange(nullptr)
1195   Записывает в Source значение Cast<UNiagaraEmitter>(StaticDuplicateObject(EditableEmitter.Emitter, Source->GetOuter(), Source->GetFName(), RF_AllFlags, Source->GetClass()))
1198   Вызывает Source->SetFlags(RF_Standalone | RF_Public)
1200   Вызывает Source->PostEditChange()
1202   Объявляет — TArray<UNiagaraScript*> EmitterScripts;
1203   Вызывает Source->GetEmitterData(EditableEmitter.Version)->GetScripts(EmitterScripts, false)
1205   Объявляет — TArray<UNiagaraScript*> EditableEmitterScripts;
1206   Вызывает EditableEmitterData->GetScripts(EditableEmitterScripts, false)
1209   Если (ensureMsgf(EmitterScripts.Num() == EditableEmitterScripts.Num(), TEXT("Script count mismatch after copying from editable emitter to original emitter.")))
1211     Перебор — for (UNiagaraScript* EmitterScript : EmitterScripts)
1213       Объявляет — UNiagaraScript** MatchingEditableEmitterScriptPtr = EditableEmitterScripts.FindByPredicate([EmitterScript](UNiagaraScript* EditableEmitterScript) { return EditableEmitterScript->GetUsage() == EmitterScript->GetUsage() && EditableEmitterScript->GetUsageId() == EmitterScript->GetUsageId(); });
1215       Если (ensureMsgf(MatchingEditableEmitterScriptPtr != nullptr, TEXT("Matching script could not be found in editable emitter after copying to original emitter.")))
1217         Вызывает ensureMsgf((*MatchingEditableEmitterScriptPtr)->GetBaseChangeID() == EmitterScript->GetBaseChangeID(), TEXT("Script change ids didn't match after copying from editable emitter to original emitter."))
1223   Записывает в LastSyncedEmitterChangeId значение EditableEmitter.Emitter->GetChangeId()
1224   Записывает в bEmitterThumbnailUpdated значение false
1226   Вызывает UpdateExistingEmitters()
1227   Вызывает GWarn->EndSlowTask()
1229 Иначе
1229   Если (bEmitterThumbnailUpdated)
1231     Вызывает Source->MarkPackageDirty()
1232     Записывает в Source->ThumbnailImage значение (UTexture2D*)StaticDuplicateObject(EditableEmitter.Emitter->ThumbnailImage, Source)
1233     Вызывает Source->PostEditChange()
1234     Записывает в bEmitterThumbnailUpdated значение false
```

<a id="sym-388097"></a>

## FNiagaraSystemToolkit::UpdateOriginalEmitter::__anon23b4702f0f02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 1213 · function

```
FNiagaraSystemToolkit::UpdateOriginalEmitter::__anon23b4702f0f02(UNiagaraScript* EditableEmitterScript)
```

Лямбда AST · строки 1213–1214

```
1213 Захват лямбды — [EmitterScript]
1214 Возвращает EditableEmitterScript->GetUsage() == EmitterScript->GetUsage() && EditableEmitterScript->GetUsageId() == EmitterScript->GetUsageId()
```

<a id="sym-388098"></a>

## MergeEmittersRecursively

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 1238 · function

```
void MergeEmittersRecursively(const UNiagaraEmitter * ChangedEmitter,const TMap<UNiagaraEmitter *,TArray<UNiagaraEmitter * >> & EmitterToReferencingEmittersMap,TSet<UNiagaraEmitter * > & OutMergedEmitters)
```

AST · строки 1238–1253

```
1240 Объявляет — const TArray<UNiagaraEmitter*>* ReferencingEmitters = EmitterToReferencingEmittersMap.Find(ChangedEmitter);
1241 Если (ReferencingEmitters != nullptr)
1243   Перебор — for (UNiagaraEmitter* ReferencingEmitter : (*ReferencingEmitters))
1245     Если (ReferencingEmitter->IsSynchronizedWithParent() == false)
1247       Вызывает ReferencingEmitter->MergeChangesFromParent()
1248       Вызывает OutMergedEmitters.Add(ReferencingEmitter)
1249       Вызывает MergeEmittersRecursively(ReferencingEmitter, EmitterToReferencingEmittersMap, OutMergedEmitters)
```

<a id="sym-388099"></a>

## FNiagaraSystemToolkit::UpdateExistingEmitters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 1255 · function

```
void FNiagaraSystemToolkit::UpdateExistingEmitters()
```

AST · строки 1255–1326

```
1258 Объявляет — TMap<UNiagaraEmitter*, TArray<UNiagaraEmitter*>> EmitterToReferencingEmittersMap;
1259 Объявляет — UNiagaraEmitter* EditableCopy = System->GetEmitterHandles()[0].GetInstance().Emitter;
1260 Цикл — for (TObjectIterator<UNiagaraEmitter> EmitterIterator; EmitterIterator; ++EmitterIterator)
1262   Объявляет — UNiagaraEmitter* LoadedEmitter = *EmitterIterator;
1263   Если (LoadedEmitter != EditableCopy)
1265     Перебор — for (FNiagaraAssetVersion Version : LoadedEmitter->GetAllAvailableVersions())
1267       Объявляет — FVersionedNiagaraEmitterData* EmitterData = LoadedEmitter->GetEmitterData(Version.VersionGuid);
1268       Если (UNiagaraEmitter* ParentEmitter = EmitterData->GetParent().Emitter)
1270         Объявляет — TArray<UNiagaraEmitter*>& ReferencingEmitters = EmitterToReferencingEmittersMap.FindOrAdd(ParentEmitter);
1271         Вызывает ReferencingEmitters.AddUnique(LoadedEmitter)
1278 Объявляет — TSet<UNiagaraEmitter*> MergedEmitters;
1279 Вызывает MergeEmittersRecursively(Emitter, EmitterToReferencingEmittersMap, MergedEmitters)
1283 Цикл — for (TObjectIterator<UNiagaraSystem> SystemIterator; SystemIterator; ++SystemIterator)
1285   Объявляет — UNiagaraSystem* LoadedSystem = *SystemIterator;
1286   Если (LoadedSystem != System && IsValid(LoadedSystem) && LoadedSystem->HasAnyFlags(RF_ClassDefaultObject) == false)
1290     Объявляет — bool bUsesMergedEmitterDirectly = false;
1291     Перебор — for (const FNiagaraEmitterHandle& EmitterHandle : LoadedSystem->GetEmitterHandles())
1293       Если (MergedEmitters.Contains(EmitterHandle.GetInstance().Emitter))
1295         Записывает в bUsesMergedEmitterDirectly значение true
1296         Выходит из ближайшего цикла или switch — break;
1300     Если (bUsesMergedEmitterDirectly)
1303       Объявляет — bool bForce = false;
1304       Вызывает LoadedSystem->RequestCompile(bForce)
1307       Объявляет — TArray<TSharedPtr<FNiagaraSystemViewModel>> ReferencingSystemViewModels;
1308       Вызывает FNiagaraSystemViewModel::GetAllViewModelsForObject(LoadedSystem, ReferencingSystemViewModels)
1309       Перебор — for (TSharedPtr<FNiagaraSystemViewModel> ReferencingSystemViewModel : ReferencingSystemViewModels)
1311         Вызывает ReferencingSystemViewModel->RefreshAll()
1315       Цикл — for (TObjectIterator<UNiagaraComponent> ComponentIterator; ComponentIterator; ++ComponentIterator)
1317         Объявляет — UNiagaraComponent* Component = *ComponentIterator;
1318         Если (Component->GetAsset() == LoadedSystem)
1320           Вызывает Component->ReinitializeSystem()
```

<a id="sym-388100"></a>

## FNiagaraSystemToolkit::GetSaveableObjects

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 1328 · function

```
void FNiagaraSystemToolkit::GetSaveableObjects(TArray<UObject * > & OutObjects) const
```

AST · строки 1328–1338

```
1330 Если (SystemToolkitMode == ESystemToolkitMode::Emitter)
1332   Вызывает OutObjects.Add(Emitter)
1334 Иначе
1336   Вызывает FAssetEditorToolkit::GetSaveableObjects(OutObjects)
```

<a id="sym-388101"></a>

## FNiagaraSystemToolkit::SaveAsset_Execute

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 1340 · function

```
void FNiagaraSystemToolkit::SaveAsset_Execute()
```

AST · строки 1340–1350

```
1342 Вызывает SystemViewModel->NotifyPreSave()
1343 Если (SystemToolkitMode == ESystemToolkitMode::Emitter)
1345   Вызывает UE_LOGF(LogNiagaraEditor, Log, "Saving and Compiling NiagaraEmitter %ls", *GetEditingObjects()[0]->GetName())
1346   Вызывает UpdateOriginalEmitter()
1348 Вызывает FAssetEditorToolkit::SaveAsset_Execute()
1349 Вызывает SystemViewModel->NotifyPostSave()
```

<a id="sym-388102"></a>

## FNiagaraSystemToolkit::SaveAssetAs_Execute

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 1352 · function

```
void FNiagaraSystemToolkit::SaveAssetAs_Execute()
```

AST · строки 1352–1362

```
1354 Вызывает SystemViewModel->NotifyPreSave()
1355 Если (SystemToolkitMode == ESystemToolkitMode::Emitter)
1357   Вызывает UE_LOGF(LogNiagaraEditor, Log, "Saving and Compiling NiagaraEmitter %ls", *GetEditingObjects()[0]->GetName())
1358   Вызывает UpdateOriginalEmitter()
1360 Вызывает FAssetEditorToolkit::SaveAssetAs_Execute()
1361 Вызывает SystemViewModel->NotifyPostSave()
```

<a id="sym-388103"></a>

## FNiagaraSystemToolkit::OnRequestClose

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 1364 · function

```
bool FNiagaraSystemToolkit::OnRequestClose(EAssetEditorCloseReason InCloseReason)
```

AST · строки 1364–1453

```
1366 Если (GbLogNiagaraSystemChanges > 0)
1368   Объявляет — FString ExportText;
1369   Вызывает SystemViewModel->DumpToText(ExportText)
1370   Объявляет — FString FilePath;
1372   Если (SystemToolkitMode == ESystemToolkitMode::System)
1374     Записывает в FilePath значение System->GetOutermost()->GetLoadedPath().GetPackageName()
1376   Иначе
1376     Если (SystemToolkitMode == ESystemToolkitMode::Emitter)
1378       Записывает в FilePath значение Emitter->GetOutermost()->GetLoadedPath().GetPackageName()
1381   Объявляет — FString PathPart, FilenamePart, ExtensionPart;
1382   Вызывает FPaths::Split(FilePath, PathPart, FilenamePart, ExtensionPart)
1384   Вызывает FNiagaraEditorUtilities::WriteTextFileToDisk(FPaths::ProjectLogDir(), FilenamePart + TEXT(".onClose.txt"), ExportText, true)
1387 Вызывает SystemViewModel->NotifyPreClose()
1388 Вызывает SystemViewModel->GetSystem().ReportAnalyticsData(false)
1390 Объявляет — bool bHasUnappliedScratchPadChanges = false;
1391 Перебор — for (TSharedRef<FNiagaraScratchPadScriptViewModel> ScratchPadViewModel : SystemViewModel->GetScriptScratchPadViewModel()->GetScriptViewModels())
1393   Если (ScratchPadViewModel->HasUnappliedChanges())
1395     Записывает в bHasUnappliedScratchPadChanges значение true
1396     Выходит из ближайшего цикла или switch — break;
1400 Если (InCloseReason != EAssetEditorCloseReason::AssetForceDeleted && bScratchPadChangesDiscarded == false && bHasUnappliedScratchPadChanges)
1403   Объявляет — EAppReturnType::Type YesNoCancelReply = FMessageDialog::Open(EAppMsgType::YesNoCancel, NSLOCTEXT("NiagaraEditor", "UnsavedScratchPadScriptsPrompt", "Would you like to apply changes to scratch pad scripts? (No will discard unapplied changes)"));
1406   Выбор ветви — switch (YesNoCancelReply)
1408     Ветка EAppReturnType::Yes
1409       Вызывает SystemViewModel->GetScriptScratchPadViewModel()->ApplyScratchPadChanges()
1410       Выходит из ближайшего цикла или switch — break;
1411     Ветка EAppReturnType::No
1412       Записывает в bScratchPadChangesDiscarded значение true
1413       Выходит из ближайшего цикла или switch — break;
1414     Ветка EAppReturnType::Cancel
1415       Возвращает false
1419 Если (SystemToolkitMode == ESystemToolkitMode::Emitter && InCloseReason != EAssetEditorCloseReason::AssetForceDeleted)
1421   Объявляет — TSharedPtr<FNiagaraEmitterViewModel> EmitterViewModel = SystemViewModel->GetEmitterHandleViewModels()[0]->GetEmitterViewModel();
1422   Если (bChangesDiscarded == false && (EmitterViewModel->GetEmitter().Emitter->GetChangeId() != LastSyncedEmitterChangeId || bEmitterThumbnailUpdated))
1425     Объявляет — EAppReturnType::Type YesNoCancelReply = FMessageDialog::Open(EAppMsgType::YesNoCancel, FText::Format( NSLOCTEXT("UnrealEd", "Prompt_NiagaraEmitterEditorClose", "Would you like to apply changes to this Emitter to the original Emitter?\n{0}\n(No will lose all changes!)"), FText::FromString(Emitter->GetPathName())));
1431     Выбор ветви — switch (YesNoCancelReply)
1433       Ветка EAppReturnType::Yes
1435         Вызывает UpdateOriginalEmitter()
1436         Выходит из ближайшего цикла или switch — break;
1437       Ветка EAppReturnType::No
1439         Записывает в bChangesDiscarded значение true
1440         Выходит из ближайшего цикла или switch — break;
1441       Ветка EAppReturnType::Cancel
1443         Записывает в bScratchPadChangesDiscarded значение false
1444         Возвращает false
1447   Вызывает GEngine->ForceGarbageCollection(true)
1448   Возвращает true
1451 Вызывает GEngine->ForceGarbageCollection(true)
1452 Возвращает FAssetEditorToolkit::OnRequestClose(InCloseReason)
```

<a id="sym-388104"></a>

## FNiagaraSystemToolkit::ToggleCompileEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 1455 · function

```
void FNiagaraSystemToolkit::ToggleCompileEnabled()
```

AST · строки 1455–1459

```
1457 Объявляет — UNiagaraEditorSettings* Settings = GetMutableDefault<UNiagaraEditorSettings>();
1458 Вызывает Settings->SetAutoCompile(!Settings->GetAutoCompile())
```

<a id="sym-388105"></a>

## FNiagaraSystemToolkit::IsAutoCompileEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 1461 · function

```
bool FNiagaraSystemToolkit::IsAutoCompileEnabled()
```

AST · строки 1461–1464

```
1463 Возвращает GetDefault<UNiagaraEditorSettings>()->GetAutoCompile()
```

<a id="sym-388106"></a>

## FNiagaraSystemToolkit::OnApply

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 1466 · function

```
void FNiagaraSystemToolkit::OnApply()
```

AST · строки 1466–1470

```
1468 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraEditor_SystemToolkit_OnApply)
1469 Вызывает UpdateOriginalEmitter()
```

<a id="sym-388107"></a>

## FNiagaraSystemToolkit::OnApplyEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 1472 · function

```
bool FNiagaraSystemToolkit::OnApplyEnabled() const
```

AST · строки 1472–1480

```
1474 Если (Emitter != nullptr)
1476   Объявляет — TSharedPtr<FNiagaraEmitterViewModel> EmitterViewModel = SystemViewModel->GetEmitterHandleViewModels()[0]->GetEmitterViewModel();
1477   Возвращает EmitterViewModel->GetEmitter().Emitter->GetChangeId() != LastSyncedEmitterChangeId || bEmitterThumbnailUpdated
1479 Возвращает false
```

<a id="sym-388108"></a>

## FNiagaraSystemToolkit::OnApplyScratchPadChanges

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 1482 · function

```
void FNiagaraSystemToolkit::OnApplyScratchPadChanges()
```

AST · строки 1482–1488

```
1484 Если (SystemViewModel.IsValid() && SystemViewModel->GetScriptScratchPadViewModel() != nullptr)
1486   Вызывает SystemViewModel->GetScriptScratchPadViewModel()->ApplyScratchPadChanges()
```

<a id="sym-388109"></a>

## FNiagaraSystemToolkit::OnApplyScratchPadChangesEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 1490 · function

```
bool FNiagaraSystemToolkit::OnApplyScratchPadChangesEnabled() const
```

AST · строки 1490–1493

```
1492 Возвращает SystemViewModel.IsValid() && SystemViewModel->GetScriptScratchPadViewModel() != nullptr && SystemViewModel->GetScriptScratchPadViewModel()->HasUnappliedChanges()
```

<a id="sym-388110"></a>

## FNiagaraSystemToolkit::OnPinnedCurvesChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 1495 · function

```
void FNiagaraSystemToolkit::OnPinnedCurvesChanged()
```

Передаёт управление TabManager->TryInvokeTab с аргументами FNiagaraSystemToolkitModeBase::CurveEditorTabID. Сам вызов записан как отдельная инструкция.

AST · строки 1495–1499

```
1498 Вызывает TabManager->TryInvokeTab(FNiagaraSystemToolkitModeBase::CurveEditorTabID)
```

<a id="sym-388111"></a>

## FNiagaraSystemToolkit::RefreshParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 1501 · function

```
void FNiagaraSystemToolkit::RefreshParameters()
```

AST · строки 1501–1529

```
1503 Объявляет — TArray<UObject*> NewParameterViewSelection;
1506 Вызывает NewParameterViewSelection.Add(&SystemViewModel->GetSystem())
1508 Объявляет — TArray<TSharedRef<FNiagaraEmitterHandleViewModel>> EmitterHandlesToDisplay;
1509 Вызывает EmitterHandlesToDisplay.Append(SystemViewModel->GetPinnedEmitterHandles())
1511 Объявляет — TArray<FGuid> SelectedEmitterHandleIds = SystemViewModel->GetSelectionViewModel()->GetSelectedEmitterHandleIds();
1512 Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel : SystemViewModel->GetEmitterHandleViewModels())
1514   Если (SelectedEmitterHandleIds.Contains(EmitterHandleViewModel->GetId()))
1516     Вызывает EmitterHandlesToDisplay.AddUnique(EmitterHandleViewModel)
1520 Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleToDisplay : EmitterHandlesToDisplay)
1522   Если (EmitterHandleToDisplay->IsValid() && EmitterHandleToDisplay->GetEmitterViewModel()->GetEmitter().Emitter != nullptr)
1524     Вызывает NewParameterViewSelection.Add(EmitterHandleToDisplay->GetEmitterViewModel()->GetEmitter().Emitter)
1528 Вызывает ObjectSelectionForParameterMapView->SetSelectedObjects(NewParameterViewSelection)
```

<a id="sym-388112"></a>

## FNiagaraSystemToolkit::OnSystemSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 1531 · function

```
void FNiagaraSystemToolkit::OnSystemSelectionChanged()
```

Передаёт управление RefreshParameters без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1531–1534

```
1533 Вызывает RefreshParameters()
```

<a id="sym-388113"></a>

## FNiagaraSystemToolkit::OnViewModelRequestFocusTab

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.cpp, строка 1536 · function

```
void FNiagaraSystemToolkit::OnViewModelRequestFocusTab(FName TabName,bool bDrawAttention)
```

AST · строки 1536–1544

```
1538 Объявляет — TSharedPtr<SDockTab> DockTab = GetTabManager()->TryInvokeTab(TabName);
1540 Если (DockTab.IsValid() && bDrawAttention)
1542   Вызывает DockTab->FlashTab()
```

<a id="sym-388114"></a>

## FNiagaraSystemToolkit::InitializeWithSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 65 · prototype

```
void FNiagaraSystemToolkit::InitializeWithSystem(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UNiagaraSystem & InSystem)
```

[Разбор связанной реализации](symbols-0389.md#sym-388014)

Комментарий исходника

```
Edits the specified Niagara System
```

<a id="sym-388115"></a>

## FNiagaraSystemToolkit::InitializeWithEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 68 · prototype

```
void FNiagaraSystemToolkit::InitializeWithEmitter(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UNiagaraEmitter & InEmitter)
```

[Разбор связанной реализации](symbols-0389.md#sym-388016)

Комментарий исходника

```
Edits the specified Niagara Emitter
```

<a id="sym-388116"></a>

## FNiagaraSystemToolkit::GetToolkitFName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 74 · prototype

```
FName FNiagaraSystemToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0389.md#sym-388019)

Комментарий исходника

```
~ Begin IToolkit Interface
```

<a id="sym-388117"></a>

## FNiagaraSystemToolkit::GetBaseToolkitName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 75 · prototype

```
FText FNiagaraSystemToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0389.md#sym-388020)

<a id="sym-388118"></a>

## FNiagaraSystemToolkit::GetWorldCentricTabPrefix

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 76 · prototype

```
FString FNiagaraSystemToolkit::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0389.md#sym-388021)

<a id="sym-388119"></a>

## FNiagaraSystemToolkit::GetWorldCentricTabColorScale

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 77 · prototype

```
FLinearColor FNiagaraSystemToolkit::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0389.md#sym-388022)

<a id="sym-388120"></a>

## FNiagaraSystemToolkit::MatchesContext

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 81 · prototype

```
bool FNiagaraSystemToolkit::MatchesContext(const FTransactionContext & InContext,const TArray<TPair<UObject *,FTransactionObjectEvent>> & TransactionObjects) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388023)

Комментарий исходника

```
~ Begin FEditorUndoClient Interface
```

<a id="sym-388121"></a>

## FNiagaraSystemToolkit::PostUndo

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 82 · prototype

```
void FNiagaraSystemToolkit::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0389.md#sym-388024)

<a id="sym-388122"></a>

## FNiagaraSystemToolkit::PostRedo

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 83 · function

```
void FNiagaraSystemToolkit::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 83–83

```
83 Вызывает PostUndo(bSuccess)
```

<a id="sym-388123"></a>

## FNiagaraSystemToolkit::AddReferencedObjects

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 87 · prototype

```
void FNiagaraSystemToolkit::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0389.md#sym-388009)

Комментарий исходника

```
~ FGCObject interface
```

<a id="sym-388124"></a>

## FNiagaraSystemToolkit::GetReferencerName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 88 · function

```
FString FNiagaraSystemToolkit::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FNiagaraSystemToolkit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает TEXT("FNiagaraSystemToolkit")
```

<a id="sym-388125"></a>

## FNiagaraSystemToolkit::GetCompileStatusImage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 93 · prototype

```
FSlateIcon FNiagaraSystemToolkit::GetCompileStatusImage() const
```

[Разбор связанной реализации](symbols-0389.md#sym-388059)

<a id="sym-388126"></a>

## FNiagaraSystemToolkit::GetCompileStatusTooltip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 94 · prototype

```
FText FNiagaraSystemToolkit::GetCompileStatusTooltip() const
```

[Разбор связанной реализации](symbols-0389.md#sym-388060)

<a id="sym-388127"></a>

## FNiagaraSystemToolkit::CompileSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 97 · prototype

```
void FNiagaraSystemToolkit::CompileSystem(bool bFullRebuild)
```

[Разбор связанной реализации](symbols-0389.md#sym-388061)

Комментарий исходника

```
Compiles the system script.
```

<a id="sym-388128"></a>

## FNiagaraSystemToolkit::GetSystemViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 99 · prototype

```
TSharedPtr<FNiagaraSystemViewModel> FNiagaraSystemToolkit::GetSystemViewModel() const
```

[Разбор связанной реализации](symbols-0389.md#sym-388062)

<a id="sym-388129"></a>

## FNiagaraSystemToolkit::GetSystemGraphSelectionViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 100 · prototype

```
TSharedPtr<FNiagaraSystemGraphSelectionViewModel> FNiagaraSystemToolkit::GetSystemGraphSelectionViewModel()
```

[Разбор связанной реализации](symbols-0389.md#sym-388064)

<a id="sym-388130"></a>

## FNiagaraSystemToolkit::GetSimCacheViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 102 · prototype

```
TSharedPtr<FNiagaraSimCacheViewModel> FNiagaraSystemToolkit::GetSimCacheViewModel()
```

[Разбор связанной реализации](symbols-0389.md#sym-388063)

<a id="sym-388131"></a>

## FNiagaraSystemToolkit::RegisterToolbarTab

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 105 · prototype

```
void FNiagaraSystemToolkit::RegisterToolbarTab(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0389.md#sym-388065)

Комментарий исходника

```
@todo This is a hack for now until we reconcile the default toolbar with application modes [duplicated from counterpart in Blueprint Editor]
```

<a id="sym-388132"></a>

## FNiagaraSystemToolkit::GetSystemOverview

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 107 · prototype

```
TSharedPtr<SWidget> FNiagaraSystemToolkit::GetSystemOverview() const
```

[Разбор связанной реализации](symbols-0389.md#sym-388010)

<a id="sym-388133"></a>

## FNiagaraSystemToolkit::SetSystemOverview

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 108 · prototype

```
void FNiagaraSystemToolkit::SetSystemOverview(const TSharedPtr<SWidget> & SystemOverview)
```

[Разбор связанной реализации](symbols-0389.md#sym-388011)

<a id="sym-388134"></a>

## FNiagaraSystemToolkit::GetScriptScratchpadManager

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 109 · prototype

```
TSharedPtr<SWidget> FNiagaraSystemToolkit::GetScriptScratchpadManager() const
```

[Разбор связанной реализации](symbols-0389.md#sym-388012)

<a id="sym-388135"></a>

## FNiagaraSystemToolkit::SetScriptScratchpad

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 110 · prototype

```
void FNiagaraSystemToolkit::SetScriptScratchpad(const TSharedPtr<SWidget> & ScriptScratchpad)
```

Реализация для этой записи пока не установлена.

<a id="sym-388136"></a>

## FNiagaraSystemToolkit::GetVersioningWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 111 · function

```
TSharedPtr<SWidget> FNiagaraSystemToolkit::GetVersioningWidget() const
```

AST · строки 111–111

```
111 Возвращает VersionsWidget
```

<a id="sym-388137"></a>

## FNiagaraSystemToolkit::GetVersionButtonLabel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 112 · prototype

```
FText FNiagaraSystemToolkit::GetVersionButtonLabel() const
```

[Разбор связанной реализации](symbols-0389.md#sym-388052)

<a id="sym-388138"></a>

## FNiagaraSystemToolkit::GetEmitterVersions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 113 · prototype

```
TArray<FNiagaraAssetVersion> FNiagaraSystemToolkit::GetEmitterVersions() const
```

[Разбор связанной реализации](symbols-0389.md#sym-388053)

<a id="sym-388139"></a>

## FNiagaraSystemToolkit::GenerateVersioningDropdownMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 114 · prototype

```
TSharedRef<SWidget> FNiagaraSystemToolkit::GenerateVersioningDropdownMenu(TSharedRef<FUICommandList> InCommandList)
```

[Разбор связанной реализации](symbols-0389.md#sym-388054)

<a id="sym-388140"></a>

## FNiagaraSystemToolkit::SwitchToVersion

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 115 · prototype

```
void FNiagaraSystemToolkit::SwitchToVersion(FGuid VersionGuid)
```

[Разбор связанной реализации](symbols-0389.md#sym-388055)

<a id="sym-388141"></a>

## FNiagaraSystemToolkit::IsVersionSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 116 · prototype

```
bool FNiagaraSystemToolkit::IsVersionSelected(FNiagaraAssetVersion Version) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388056)

<a id="sym-388142"></a>

## FNiagaraSystemToolkit::GetVersionMenuLabel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 117 · prototype

```
FText FNiagaraSystemToolkit::GetVersionMenuLabel(FNiagaraAssetVersion Version) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388057)

<a id="sym-388143"></a>

## FNiagaraSystemToolkit::SetScriptScratchpadManager

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 119 · prototype

```
void FNiagaraSystemToolkit::SetScriptScratchpadManager(const TSharedPtr<SWidget> & ScriptScratchpad)
```

[Разбор связанной реализации](symbols-0389.md#sym-388013)

<a id="sym-388144"></a>

## FNiagaraSystemToolkit::GenerateCompileMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 122 · prototype

```
TSharedRef<SWidget> FNiagaraSystemToolkit::GenerateCompileMenuContent()
```

[Разбор связанной реализации](symbols-0389.md#sym-388058)

Комментарий исходника

```
Mode exposed functions
```

<a id="sym-388145"></a>

## FNiagaraSystemToolkit::GenerateBoundsMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 123 · prototype

```
TSharedRef<SWidget> FNiagaraSystemToolkit::GenerateBoundsMenuContent(TSharedRef<FUICommandList> InCommandList)
```

[Разбор связанной реализации](symbols-0389.md#sym-388049)

<a id="sym-388146"></a>

## FNiagaraSystemToolkit::GenerateStatConfigMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 124 · prototype

```
TSharedRef<SWidget> FNiagaraSystemToolkit::GenerateStatConfigMenuContent(TSharedRef<FUICommandList> InCommandList)
```

[Разбор связанной реализации](symbols-0389.md#sym-388050)

<a id="sym-388147"></a>

## FNiagaraSystemToolkit::HasEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 126 · function

```
bool FNiagaraSystemToolkit::HasEmitter() const
```

AST · строки 126–126

```
126 Возвращает SystemToolkitMode == ESystemToolkitMode::Emitter && Emitter != nullptr
```

<a id="sym-388148"></a>

## FNiagaraSystemToolkit::HasSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 128 · function

```
bool FNiagaraSystemToolkit::HasSystem() const
```

AST · строки 128–128

```
128 Возвращает SystemToolkitMode == ESystemToolkitMode::System && System != nullptr
```

<a id="sym-388149"></a>

## FNiagaraSystemToolkit::GetEditedAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 130 · prototype

```
FAssetData FNiagaraSystemToolkit::GetEditedAsset() const
```

[Разбор связанной реализации](symbols-0389.md#sym-388066)

<a id="sym-388150"></a>

## FNiagaraSystemToolkit::GetObjectsBeingEdited

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 132 · prototype

```
const TArray<UObject * > & FNiagaraSystemToolkit::GetObjectsBeingEdited() const
```

[Разбор связанной реализации](symbols-0389.md#sym-388067)

<a id="sym-388151"></a>

## FNiagaraSystemToolkit::OnToggleBounds

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 139 · prototype

```
void FNiagaraSystemToolkit::OnToggleBounds()
```

[Разбор связанной реализации](symbols-0389.md#sym-388068)

<a id="sym-388152"></a>

## FNiagaraSystemToolkit::IsToggleBoundsChecked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 140 · prototype

```
bool FNiagaraSystemToolkit::IsToggleBoundsChecked() const
```

[Разбор связанной реализации](symbols-0389.md#sym-388069)

<a id="sym-388153"></a>

## FNiagaraSystemToolkit::OnToggleBoundsSetFixedBounds_Emitters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 141 · prototype

```
void FNiagaraSystemToolkit::OnToggleBoundsSetFixedBounds_Emitters()
```

[Разбор связанной реализации](symbols-0389.md#sym-388078)

<a id="sym-388154"></a>

## FNiagaraSystemToolkit::OnToggleBoundsSetFixedBounds_System

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 142 · prototype

```
void FNiagaraSystemToolkit::OnToggleBoundsSetFixedBounds_System()
```

[Разбор связанной реализации](symbols-0389.md#sym-388079)

<a id="sym-388155"></a>

## FNiagaraSystemToolkit::SupportsStatPerformance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 144 · prototype

```
bool FNiagaraSystemToolkit::SupportsStatPerformance() const
```

[Разбор связанной реализации](symbols-0389.md#sym-388080)

<a id="sym-388156"></a>

## FNiagaraSystemToolkit::ClearStatPerformance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 145 · prototype

```
void FNiagaraSystemToolkit::ClearStatPerformance()
```

[Разбор связанной реализации](symbols-0389.md#sym-388081)

<a id="sym-388157"></a>

## FNiagaraSystemToolkit::ToggleStatPerformance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 146 · prototype

```
void FNiagaraSystemToolkit::ToggleStatPerformance()
```

[Разбор связанной реализации](symbols-0389.md#sym-388082)

<a id="sym-388158"></a>

## FNiagaraSystemToolkit::IsStatPerformanceChecked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 147 · prototype

```
bool FNiagaraSystemToolkit::IsStatPerformanceChecked()
```

[Разбор связанной реализации](symbols-0389.md#sym-388091)

<a id="sym-388159"></a>

## FNiagaraSystemToolkit::ToggleProfileInEditMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 148 · prototype

```
void FNiagaraSystemToolkit::ToggleProfileInEditMode()
```

[Разбор связанной реализации](symbols-0389.md#sym-388094)

<a id="sym-388160"></a>

## FNiagaraSystemToolkit::IsProfileInEditMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 149 · prototype

```
bool FNiagaraSystemToolkit::IsProfileInEditMode() const
```

[Разбор связанной реализации](symbols-0389.md#sym-388095)

<a id="sym-388161"></a>

## FNiagaraSystemToolkit::ToggleStatPerformanceGPU

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 150 · prototype

```
void FNiagaraSystemToolkit::ToggleStatPerformanceGPU()
```

[Разбор связанной реализации](symbols-0389.md#sym-388092)

<a id="sym-388162"></a>

## FNiagaraSystemToolkit::IsStatPerformanceGPUChecked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 151 · prototype

```
bool FNiagaraSystemToolkit::IsStatPerformanceGPUChecked()
```

[Разбор связанной реализации](symbols-0389.md#sym-388093)

<a id="sym-388163"></a>

## FNiagaraSystemToolkit::ToggleStatPerformanceTypeAvg

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 152 · prototype

```
void FNiagaraSystemToolkit::ToggleStatPerformanceTypeAvg()
```

[Разбор связанной реализации](symbols-0389.md#sym-388083)

<a id="sym-388164"></a>

## FNiagaraSystemToolkit::ToggleStatPerformanceTypeMax

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 153 · prototype

```
void FNiagaraSystemToolkit::ToggleStatPerformanceTypeMax()
```

[Разбор связанной реализации](symbols-0389.md#sym-388084)

<a id="sym-388165"></a>

## FNiagaraSystemToolkit::IsStatPerformanceTypeAvg

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 154 · prototype

```
bool FNiagaraSystemToolkit::IsStatPerformanceTypeAvg()
```

[Разбор связанной реализации](symbols-0389.md#sym-388085)

<a id="sym-388166"></a>

## FNiagaraSystemToolkit::IsStatPerformanceTypeMax

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 155 · prototype

```
bool FNiagaraSystemToolkit::IsStatPerformanceTypeMax()
```

[Разбор связанной реализации](symbols-0389.md#sym-388086)

<a id="sym-388167"></a>

## FNiagaraSystemToolkit::ToggleStatPerformanceModePercent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 156 · prototype

```
void FNiagaraSystemToolkit::ToggleStatPerformanceModePercent()
```

[Разбор связанной реализации](symbols-0389.md#sym-388087)

<a id="sym-388168"></a>

## FNiagaraSystemToolkit::ToggleStatPerformanceModeAbsolute

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 157 · prototype

```
void FNiagaraSystemToolkit::ToggleStatPerformanceModeAbsolute()
```

[Разбор связанной реализации](symbols-0389.md#sym-388088)

<a id="sym-388169"></a>

## FNiagaraSystemToolkit::IsStatPerformanceModePercent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 158 · prototype

```
bool FNiagaraSystemToolkit::IsStatPerformanceModePercent()
```

[Разбор связанной реализации](symbols-0389.md#sym-388089)

<a id="sym-388170"></a>

## FNiagaraSystemToolkit::IsStatPerformanceModeAbsolute

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 159 · prototype

```
bool FNiagaraSystemToolkit::IsStatPerformanceModeAbsolute()
```

[Разбор связанной реализации](symbols-0389.md#sym-388090)

<a id="sym-388171"></a>

## FNiagaraSystemToolkit::ToggleDrawOption

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 161 · prototype

```
void FNiagaraSystemToolkit::ToggleDrawOption(int32 Element)
```

[Разбор связанной реализации](symbols-0389.md#sym-388073)

<a id="sym-388172"></a>

## FNiagaraSystemToolkit::IsDrawOptionEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 162 · prototype

```
bool FNiagaraSystemToolkit::IsDrawOptionEnabled(int32 Element) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388074)

<a id="sym-388173"></a>

## FNiagaraSystemToolkit::CanShowEmitterBounds

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 164 · prototype

```
bool FNiagaraSystemToolkit::CanShowEmitterBounds() const
```

[Разбор связанной реализации](symbols-0389.md#sym-388070)

<a id="sym-388174"></a>

## FNiagaraSystemToolkit::IsShowEmitterBounds

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 165 · prototype

```
bool FNiagaraSystemToolkit::IsShowEmitterBounds(TSharedRef<FNiagaraEmitterHandleViewModel> EmitterViewModel) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388071)

<a id="sym-388175"></a>

## FNiagaraSystemToolkit::ToggleShowEmitterBounds

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 166 · prototype

```
void FNiagaraSystemToolkit::ToggleShowEmitterBounds(TSharedRef<FNiagaraEmitterHandleViewModel> EmitterViewModel)
```

[Разбор связанной реализации](symbols-0389.md#sym-388072)

<a id="sym-388176"></a>

## FNiagaraSystemToolkit::OpenDebugHUD

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 168 · prototype

```
void FNiagaraSystemToolkit::OpenDebugHUD()
```

[Разбор связанной реализации](symbols-0389.md#sym-388075)

<a id="sym-388177"></a>

## FNiagaraSystemToolkit::OpenDebugOutliner

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 169 · prototype

```
void FNiagaraSystemToolkit::OpenDebugOutliner()
```

[Разбор связанной реализации](symbols-0389.md#sym-388076)

<a id="sym-388178"></a>

## FNiagaraSystemToolkit::OpenAttributeSpreadsheet

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 170 · prototype

```
void FNiagaraSystemToolkit::OpenAttributeSpreadsheet()
```

[Разбор связанной реализации](symbols-0389.md#sym-388077)

<a id="sym-388179"></a>

## FNiagaraSystemToolkit::GetSaveableObjects

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 173 · prototype

```
void FNiagaraSystemToolkit::GetSaveableObjects(TArray<UObject * > & OutObjects) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388100)

Комментарий исходника

```
~ FAssetEditorToolkit interface
```

<a id="sym-388180"></a>

## FNiagaraSystemToolkit::SaveAsset_Execute

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 174 · prototype

```
void FNiagaraSystemToolkit::SaveAsset_Execute()
```

[Разбор связанной реализации](symbols-0389.md#sym-388101)

<a id="sym-388181"></a>

## FNiagaraSystemToolkit::SaveAssetAs_Execute

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 175 · prototype

```
void FNiagaraSystemToolkit::SaveAssetAs_Execute()
```

[Разбор связанной реализации](symbols-0389.md#sym-388102)

<a id="sym-388182"></a>

## FNiagaraSystemToolkit::OnRequestClose

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 176 · prototype

```
bool FNiagaraSystemToolkit::OnRequestClose(EAssetEditorCloseReason InCloseReason)
```

[Разбор связанной реализации](symbols-0389.md#sym-388103)

<a id="sym-388183"></a>

## FNiagaraSystemToolkit::InitializeInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 179 · prototype

```
void FNiagaraSystemToolkit::InitializeInternal(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,const FGuid & MessageLogGuid)
```

[Разбор связанной реализации](symbols-0389.md#sym-388017)

<a id="sym-388184"></a>

## FNiagaraSystemToolkit::InitializeRapidIterationParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 180 · prototype

```
void FNiagaraSystemToolkit::InitializeRapidIterationParameters(const FVersionedNiagaraEmitter & VersionedEmitter)
```

[Разбор связанной реализации](symbols-0389.md#sym-388015)

<a id="sym-388185"></a>

## FNiagaraSystemToolkit::UpdateOriginalEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 182 · prototype

```
void FNiagaraSystemToolkit::UpdateOriginalEmitter()
```

[Разбор связанной реализации](symbols-0389.md#sym-388096)

<a id="sym-388186"></a>

## FNiagaraSystemToolkit::UpdateExistingEmitters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 183 · prototype

```
void FNiagaraSystemToolkit::UpdateExistingEmitters()
```

[Разбор связанной реализации](symbols-0389.md#sym-388099)

<a id="sym-388187"></a>

## FNiagaraSystemToolkit::SetupCommands

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 185 · prototype

```
void FNiagaraSystemToolkit::SetupCommands()
```

[Разбор связанной реализации](symbols-0389.md#sym-388025)

<a id="sym-388188"></a>

## FNiagaraSystemToolkit::LinkCommandLists

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 186 · prototype

```
void FNiagaraSystemToolkit::LinkCommandLists()
```

[Разбор связанной реализации](symbols-0389.md#sym-388039)

<a id="sym-388189"></a>

## FNiagaraSystemToolkit::ResetSimulation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 188 · prototype

```
void FNiagaraSystemToolkit::ResetSimulation()
```

[Разбор связанной реализации](symbols-0389.md#sym-388048)

<a id="sym-388190"></a>

## FNiagaraSystemToolkit::ToggleCompileEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 190 · prototype

```
void FNiagaraSystemToolkit::ToggleCompileEnabled()
```

[Разбор связанной реализации](symbols-0389.md#sym-388104)

<a id="sym-388191"></a>

## FNiagaraSystemToolkit::IsAutoCompileEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 191 · prototype

```
bool FNiagaraSystemToolkit::IsAutoCompileEnabled()
```

[Разбор связанной реализации](symbols-0389.md#sym-388105)

<a id="sym-388192"></a>

## FNiagaraSystemToolkit::OnApply

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 193 · prototype

```
void FNiagaraSystemToolkit::OnApply()
```

[Разбор связанной реализации](symbols-0389.md#sym-388106)

<a id="sym-388193"></a>

## FNiagaraSystemToolkit::OnApplyEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 194 · prototype

```
bool FNiagaraSystemToolkit::OnApplyEnabled() const
```

[Разбор связанной реализации](symbols-0389.md#sym-388107)

<a id="sym-388194"></a>

## FNiagaraSystemToolkit::OnApplyScratchPadChanges

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 196 · prototype

```
void FNiagaraSystemToolkit::OnApplyScratchPadChanges()
```

[Разбор связанной реализации](symbols-0389.md#sym-388108)

<a id="sym-388195"></a>

## FNiagaraSystemToolkit::OnApplyScratchPadChangesEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 197 · prototype

```
bool FNiagaraSystemToolkit::OnApplyScratchPadChangesEnabled() const
```

[Разбор связанной реализации](symbols-0389.md#sym-388109)

<a id="sym-388196"></a>

## FNiagaraSystemToolkit::OnPinnedCurvesChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 199 · prototype

```
void FNiagaraSystemToolkit::OnPinnedCurvesChanged()
```

[Разбор связанной реализации](symbols-0389.md#sym-388110)

<a id="sym-388197"></a>

## FNiagaraSystemToolkit::RefreshParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 200 · prototype

```
void FNiagaraSystemToolkit::RefreshParameters()
```

[Разбор связанной реализации](symbols-0389.md#sym-388111)

<a id="sym-388198"></a>

## FNiagaraSystemToolkit::OnSystemSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 201 · prototype

```
void FNiagaraSystemToolkit::OnSystemSelectionChanged()
```

[Разбор связанной реализации](symbols-0389.md#sym-388112)

<a id="sym-388199"></a>

## FNiagaraSystemToolkit::OnViewModelRequestFocusTab

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 202 · prototype

```
void FNiagaraSystemToolkit::OnViewModelRequestFocusTab(FName TabName,bool bDrawAttention=false)
```

[Разбор связанной реализации](symbols-0389.md#sym-388113)

<a id="sym-388200"></a>

## FNiagaraSystemToolkit::GetNiagaraSystemMessageLogName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 204 · prototype

```
const FName FNiagaraSystemToolkit::GetNiagaraSystemMessageLogName(UNiagaraSystem * InSystem) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388051)

<a id="sym-388201"></a>

## FNiagaraSystemToolkit::CaptureAssetThumbnail

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 206 · prototype

```
void FNiagaraSystemToolkit::CaptureAssetThumbnail() const
```

[Разбор связанной реализации](symbols-0389.md#sym-388045)

<a id="sym-388202"></a>

## FNiagaraSystemToolkit::CaptureEmitterThumbnail

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 207 · prototype

```
void FNiagaraSystemToolkit::CaptureEmitterThumbnail(FGuid EmitterGuid)
```

[Разбор связанной реализации](symbols-0389.md#sym-388046)

<a id="sym-388203"></a>

## FNiagaraSystemToolkit::OnThumbnailCaptured

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 208 · prototype

```
void FNiagaraSystemToolkit::OnThumbnailCaptured(UTexture2D * Thumbnail,TOptional<FGuid> EmitterGuid)
```

[Разбор связанной реализации](symbols-0389.md#sym-388047)

<a id="sym-388204"></a>

## FNiagaraSystemToolkit::ManageVersions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 210 · prototype

```
void FNiagaraSystemToolkit::ManageVersions()
```

[Разбор связанной реализации](symbols-0389.md#sym-388040)

<a id="sym-388205"></a>

## FNiagaraSystemToolkit::GetEditedEmitterViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 211 · prototype

```
TSharedPtr<FNiagaraEmitterViewModel> FNiagaraSystemToolkit::GetEditedEmitterViewModel() const
```

[Разбор связанной реализации](symbols-0389.md#sym-388041)

<a id="sym-388206"></a>

## FNiagaraSystemToolkit::OpenAddEmitterMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 213 · prototype

```
void FNiagaraSystemToolkit::OpenAddEmitterMenu()
```

[Разбор связанной реализации](symbols-0389.md#sym-388042)

<a id="sym-388207"></a>

## FNiagaraSystemToolkit::CanAddEmitters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 214 · prototype

```
bool FNiagaraSystemToolkit::CanAddEmitters() const
```

[Разбор связанной реализации](symbols-0389.md#sym-388043)

<a id="sym-388208"></a>

## FNiagaraSystemToolkit::GetSequencerAddMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/NiagaraSystemToolkit.h, строка 215 · prototype

```
void FNiagaraSystemToolkit::GetSequencerAddMenuContent(FMenuBuilder & MenuBuilder,TSharedRef<ISequencer> Sequencer)
```

[Разбор связанной реализации](symbols-0389.md#sym-388044)

<a id="sym-388209"></a>

## FNiagaraSystemToolkitModeBase::FNiagaraSystemToolkitModeBase

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 80 · function

```
FNiagaraSystemToolkitModeBase::FNiagaraSystemToolkitModeBase(FName InModeName,TWeakPtr<FNiagaraSystemToolkit> InSystemToolkit)
```

AST · строки 80–85

```
80 Инициализирует — : FApplicationMode(InModeName), SystemToolkit(InSystemToolkit), SwitcherIdx(0)
82 Записывает в DocChangedHandle значение InSystemToolkit.Pin()->GetSystemViewModel()->GetDocumentViewModel()->OnActiveDocumentChanged().AddRaw(this, &FNiagaraSystemToolkitModeBase::OnActiveDocumentChanged)
83 Записывает в ObjectSelection значение MakeShared<FNiagaraObjectSelection>()
84 Записывает в LayoutExtender значение MakeShared<FLayoutExtender>()
```

<a id="sym-388210"></a>

## FNiagaraSystemToolkitModeBase::~FNiagaraSystemToolkitModeBase

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 87 · function

```
FNiagaraSystemToolkitModeBase::~FNiagaraSystemToolkitModeBase()
```

AST · строки 87–103

```
89 Если (SystemToolkit.Pin().IsValid())
91   Вызывает SystemToolkit.Pin()->GetSystemViewModel()->GetDocumentViewModel()->OnActiveDocumentChanged().Remove(DocChangedHandle)
93   Если (UpdateSummaryViewHandle.IsValid())
95     Вызывает SystemToolkit.Pin()->GetSystemViewModel()->GetSelectionViewModel()->OnEmitterHandleIdSelectionChanged().Remove(UpdateSummaryViewHandle)
98   Если (UpdateScratchPadScriptHierarchyHandle.IsValid())
100     Вызывает SystemToolkit.Pin()->GetSystemViewModel()->GetDocumentViewModel()->OnActiveDocumentChanged().Remove(UpdateScratchPadScriptHierarchyHandle)
```

<a id="sym-388211"></a>

## FNiagaraSystemToolkitModeBase::OnActiveDocumentChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 105 · function

```
void FNiagaraSystemToolkitModeBase::OnActiveDocumentChanged(TSharedPtr<SDockTab> NewActiveTab)
```

AST · строки 105–136

```
107 Объявляет — TSharedPtr<FNiagaraSystemToolkit> Toolkit = StaticCastSharedPtr<FNiagaraSystemToolkit>(SystemToolkit.Pin());
109 Записывает в SwitcherIdx значение 0
110 Объявляет — TSharedPtr<SDockTab> ActiveTab = Toolkit->GetSystemViewModel()->GetDocumentViewModel()->GetActiveDocumentTab().Pin();
112 Вызывает UpdateSelectionForActiveDocument()
113 Если (ActiveTab.IsValid())
115   Если (ActiveTab->GetLayoutIdentifier().TabType == SystemOverviewTabID)
117     Записывает в SwitcherIdx значение 0
119   Иначе
121     Записывает в SwitcherIdx значение 1
124   Объявляет — TSharedPtr<FNiagaraScratchPadScriptViewModel> ScratchScriptVM = Toolkit->GetSystemViewModel()->GetDocumentViewModel()->GetActiveScratchPadViewModelIfSet();
125   Если (ScratchScriptVM.IsValid())
127     Записывает в LastSelectionUpdateDelegate значение ScratchScriptVM->GetGraphViewModel()->GetNodeSelection()->OnSelectedObjectsChanged().AddSP(this, &FNiagaraSystemToolkitModeBase::UpdateSelectionForActiveDocument)
128     Если (INiagaraParameterPanelViewModel* ParameterPanelViewModel = Toolkit->GetSystemViewModel()->GetParameterPanelViewModel())
130       Записывает в LastParamPanelSelectionUpdateDelegate значение ParameterPanelViewModel->GetVariableObjectSelection()->OnSelectedObjectsChanged().AddSP(this, &FNiagaraSystemToolkitModeBase::OnParameterPanelViewModelExternalSelectionChanged)
132     Записывает в LastSystemSelectionUpdateDelegate значение Toolkit->GetSystemViewModel()->GetSelectionViewModel()->OnEntrySelectionChanged().AddSP(this, &FNiagaraSystemToolkitModeBase::OnSystemSelectionChanged)
133     Записывает в LastGraphEditDelegate значение ScratchScriptVM->GetGraphViewModel()->GetGraph()->AddOnGraphNeedsRecompileHandler(FOnGraphChanged::FDelegate::CreateSP(this, &FNiagaraSystemToolkitModeBase::OnEditedScriptGraphChanged))
```

<a id="sym-388212"></a>

## FNiagaraSystemToolkitModeBase::OnEditedScriptGraphChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 138 · function

```
void FNiagaraSystemToolkitModeBase::OnEditedScriptGraphChanged(const FEdGraphEditAction & InAction)
```

AST · строки 138–144

```
140 Объявляет — TSharedPtr<FNiagaraSystemToolkit> Toolkit = StaticCastSharedPtr<FNiagaraSystemToolkit>(SystemToolkit.Pin());
142 Если (Toolkit->GetSystemViewModel()->GetParameterPanelViewModel())
143   Вызывает Toolkit->GetSystemViewModel()->GetParameterPanelViewModel()->RefreshFullNextTick(true)
```

<a id="sym-388213"></a>

## FNiagaraSystemToolkitModeBase::OnParameterPanelViewModelExternalSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 146 · function

```
void FNiagaraSystemToolkitModeBase::OnParameterPanelViewModelExternalSelectionChanged()
```

AST · строки 146–167

```
148 Объявляет — TSharedPtr<FNiagaraSystemToolkit> Toolkit = StaticCastSharedPtr<FNiagaraSystemToolkit>(SystemToolkit.Pin());
149 Объявляет — TSharedPtr<FNiagaraScratchPadScriptViewModel> ScratchScriptVM = Toolkit->GetSystemViewModel()->GetDocumentViewModel()->GetActiveScratchPadViewModelIfSet();
150 Если (ScratchScriptVM.IsValid())
152   Объявляет — TSharedPtr<FNiagaraObjectSelection> ParamSel = Toolkit->GetSystemViewModel()->GetParameterPanelViewModel()->GetVariableObjectSelection();
153   Если (ParamSel.IsValid())
155     Объявляет — TArray<UObject*> SelectedNodes = ParamSel->GetSelectedObjectsResolved().Array();
156     Если (SelectedNodes.Num() != 0)
158       Объявляет — TSet<UObject*> CurrentlySelectedObjects = ObjectSelection->GetSelectedObjectsResolved();
159       Если (CurrentlySelectedObjects.Array() != SelectedNodes)
161         Вызывает ObjectSelection->SetSelectedObject(SelectedNodes[0])
162         Записывает в ObjectSelectionSubHeaderText значение LOCTEXT("ParamPanelSel", "Parameter Panel Selection")
```

<a id="sym-388214"></a>

## FNiagaraSystemToolkitModeBase::OnSystemSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 169 · function

```
void FNiagaraSystemToolkitModeBase::OnSystemSelectionChanged()
```

AST · строки 169–172

```
170 Пустое тело функции.
```

<a id="sym-388215"></a>

## FNiagaraSystemToolkitModeBase::PostActivateMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 174 · function

```
void FNiagaraSystemToolkitModeBase::PostActivateMode()
```

AST · строки 174–188

```
179 Если (TSharedPtr<SDockTab> UserParametersHierarchyDockTab = SystemToolkit.Pin()->GetTabManager()->FindExistingLiveTab(UserParametersHierarchyTabID))
181   Вызывает UserParametersHierarchyDockTab->RequestCloseTab()
184 Если (TSharedPtr<SDockTab> ScratchPadScriptHierarchyDockTab = SystemToolkit.Pin()->GetTabManager()->FindExistingLiveTab(ScratchPadHierarchyEditorTabID))
186   Вызывает ScratchPadScriptHierarchyDockTab->RequestCloseTab()
```

<a id="sym-388216"></a>

## FNiagaraSystemToolkitModeBase::UpdateSelectionForActiveDocument

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 190 · function

```
void FNiagaraSystemToolkitModeBase::UpdateSelectionForActiveDocument()
```

AST · строки 190–231

```
192 Объявляет — TSharedPtr<FNiagaraSystemToolkit> Toolkit = StaticCastSharedPtr<FNiagaraSystemToolkit>(SystemToolkit.Pin());
193 Объявляет — TSharedPtr<FNiagaraScratchPadScriptViewModel> ScratchScriptVM = Toolkit->GetSystemViewModel()->GetDocumentViewModel()->GetActiveScratchPadViewModelIfSet();
194 Если (ScratchScriptVM.IsValid())
196   Объявляет — TArray<UObject*> SelectedNodes = ScratchScriptVM->GetGraphViewModel()->GetNodeSelection()->GetSelectedObjectsResolved().Array();
197   Если (SelectedNodes.Num() == 0)
199     Если (ScratchScriptVM)
201       Вызывает ObjectSelection->SetSelectedObject(ScratchScriptVM->GetEditScript().Script)
202       Записывает в ObjectSelectionSubHeaderText значение ScratchScriptVM->GetDisplayName()
204     Иначе
206       Вызывает ObjectSelection->ClearSelectedObjects()
207       Записывает в ObjectSelectionSubHeaderText значение LOCTEXT("InvalidSelection","Missing selection")
210   Иначе
210     Если (SelectedNodes.Num() == 1)
212       Объявляет — UEdGraphNode* SelectedGraphNode = CastChecked<UEdGraphNode>(SelectedNodes[0]);
213       Записывает в ObjectSelectionSubHeaderText значение SelectedGraphNode->GetNodeTitle(ENodeTitleType::ListView)
214       Вызывает ObjectSelection->SetSelectedObject(SelectedGraphNode)
216     Иначе
218       Вызывает ObjectSelection->SetSelectedObjects(SelectedNodes)
219       Записывает в ObjectSelectionSubHeaderText значение LOCTEXT("MultipleNodesSelection", "Multiple items selected")
222 Иначе
224   Вызывает ObjectSelection->ClearSelectedObjects()
225   Записывает в ObjectSelectionSubHeaderText значение LOCTEXT("EmptySelection", "Nothing selected")
229 Если (Toolkit->GetSystemViewModel()->GetParameterPanelViewModel())
230   Вызывает Toolkit->GetSystemViewModel()->GetParameterPanelViewModel()->RefreshDueToActiveDocumentChanged()
```

<a id="sym-388217"></a>

## FNiagaraSystemToolkitModeBase::RegisterTabFactories

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 233 · function

```
void FNiagaraSystemToolkitModeBase::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

AST · строки 233–360

```
235 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_NiagaraSystemEditor", "Niagara System"))
237 Объявляет — TSharedPtr<FNiagaraSystemToolkit> PinnedSystemToolkit = SystemToolkit.Pin();
238 Вызывает PinnedSystemToolkit->RegisterToolbarTab(InTabManager.ToSharedRef())
240 Вызывает InTabManager->RegisterTabSpawner(ViewportTabID, FOnSpawnTab::CreateSP(this, &FNiagaraSystemToolkitModeBase::SpawnTab_Viewport)) .SetDisplayName(LOCTEXT("Preview", "Preview")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FNiagaraEditorStyle::Get().GetStyleSetName(), "Tab.Viewport"))
245 Вызывает InTabManager->RegisterTabSpawner(CurveEditorTabID, FOnSpawnTab::CreateSP(this, &FNiagaraSystemToolkitModeBase::SpawnTab_CurveEd)) .SetDisplayName(LOCTEXT("Curves", "Curves")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FNiagaraEditorStyle::Get().GetStyleSetName(), "Tab.Curves"))
250 Вызывает InTabManager->RegisterTabSpawner(SequencerTabID, FOnSpawnTab::CreateSP(this, &FNiagaraSystemToolkitModeBase::SpawnTab_Sequencer)) .SetDisplayName(LOCTEXT("Timeline", "Timeline")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FNiagaraEditorStyle::Get().GetStyleSetName(), "Tab.Timeline"))
255 Вызывает InTabManager->RegisterTabSpawner(SystemScriptTabID, FOnSpawnTab::CreateSP(this, &FNiagaraSystemToolkitModeBase::SpawnTab_SystemScript)) .SetDisplayName(LOCTEXT("SystemScript", "System Script")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetAutoGenerateMenuEntry(GbShowNiagaraDeveloperWindows != 0)
260 Вызывает InTabManager->RegisterTabSpawner(SystemParametersTabID, FOnSpawnTab::CreateSP(this, &FNiagaraSystemToolkitModeBase::SpawnTab_SystemParameters)) .SetDisplayName(LOCTEXT("SystemParameters", "Parameters")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FNiagaraEditorStyle::Get().GetStyleSetName(), "Tab.Parameters"))
270 Вызывает InTabManager->RegisterTabSpawner(DetailsTabID, FOnSpawnTab::CreateSP(this, &FNiagaraSystemToolkitModeBase::SpawnTab_Details)) .SetDisplayName(LOCTEXT("Details", "Details")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Details"))
275 Вызывает InTabManager->RegisterTabSpawner(SelectedEmitterGraphTabID, FOnSpawnTab::CreateSP(this, &FNiagaraSystemToolkitModeBase::SpawnTab_SelectedEmitterGraph)) .SetDisplayName(LOCTEXT("SelectedEmitterGraph", "Selected Emitter Graph")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetAutoGenerateMenuEntry(GbShowNiagaraDeveloperWindows != 0)
280 Вызывает InTabManager->RegisterTabSpawner(DebugCacheSpreadsheetTabID, FOnSpawnTab::CreateSP(this, &FNiagaraSystemToolkitModeBase::SpawnTab_DebugCacheSpreadsheet)) .SetDisplayName(LOCTEXT("DebugSpreadshseet", "Attribute Spreadsheet")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FNiagaraEditorStyle::Get().GetStyleSetName(), "Tab.Spreadsheet"))
285 Вызывает InTabManager->RegisterTabSpawner(PreviewSettingsTabId, FOnSpawnTab::CreateSP(this, &FNiagaraSystemToolkitModeBase::SpawnTab_PreviewSettings)) .SetDisplayName(LOCTEXT("PreviewSceneSettingsTab", "Preview Scene Settings")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FNiagaraEditorStyle::Get().GetStyleSetName(), "Tab.Settings"))
290 Вызывает InTabManager->RegisterTabSpawner(GeneratedCodeTabID, FOnSpawnTab::CreateSP(this, &FNiagaraSystemToolkitModeBase::SpawnTab_GeneratedCode)) .SetDisplayName(LOCTEXT("GeneratedCode", "Generated Code")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FNiagaraEditorStyle::Get().GetStyleSetName(), "Tab.GeneratedCode"))
295 Вызывает InTabManager->RegisterTabSpawner(MessageLogTabID, FOnSpawnTab::CreateSP(this, &FNiagaraSystemToolkitModeBase::SpawnTab_MessageLog)) .SetDisplayName(LOCTEXT("NiagaraMessageLog", "Niagara Log")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FNiagaraEditorStyle::Get().GetStyleSetName(), "Tab.Log"))
300 Вызывает InTabManager->RegisterTabSpawner(SystemOverviewTabID, FOnSpawnTab::CreateSP(this, &FNiagaraSystemToolkitModeBase::SpawnTab_SystemOverview)) .SetDisplayName(LOCTEXT("SystemOverviewTabName", "System Overview")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FNiagaraEditorStyle::Get().GetStyleSetName(), "Tab.SystemOverview"))
305 Вызывает InTabManager->RegisterTabSpawner(ScratchPadScriptsTabID, FOnSpawnTab::CreateSP(this, &FNiagaraSystemToolkitModeBase::SpawnTab_ScratchPadScripts)) .SetDisplayName(LOCTEXT("ScratchPadModulesTabName", "Local Modules")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FNiagaraEditorStyle::Get().GetStyleSetName(), "Tab.ScratchPad"))
310 Вызывает InTabManager->RegisterTabSpawner(ScriptStatsTabID, FOnSpawnTab::CreateSP(this, &FNiagaraSystemToolkitModeBase::SpawnTab_ScriptStats)) .SetDisplayName(LOCTEXT("NiagaraScriptsStatsTab", "Script Stats")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FNiagaraEditorStyle::Get().GetStyleSetName(), "Tab.ScriptStats"))
315 Вызывает InTabManager->RegisterTabSpawner(BakerTabID, FOnSpawnTab::CreateSP(this, &FNiagaraSystemToolkitModeBase::SpawnTab_Baker)) .SetDisplayName(LOCTEXT("NiagaraBakerTab", "Baker")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FNiagaraEditorStyle::Get().GetStyleSetName(), "NiagaraEditor.BakerIcon"))
320 Вызывает InTabManager->RegisterTabSpawner(VersioningTabID, FOnSpawnTab::CreateSP(this, &FNiagaraSystemToolkitModeBase::SpawnTab_Versioning)) .SetDisplayName(LOCTEXT("VersioningTab", "Versioning")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Versions"))
325 Вызывает InTabManager->RegisterTabSpawner(UserParametersTabID, FOnSpawnTab::CreateSP(this, &FNiagaraSystemToolkitModeBase::SpawnTab_UserParameters)) .SetDisplayName(LOCTEXT("UserParametersTab", "User Parameters")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FNiagaraEditorStyle::Get().GetStyleSetName(), "Tab.UserParameters"))
330 Вызывает InTabManager->RegisterTabSpawner(UserParametersHierarchyTabID, FOnSpawnTab::CreateSP(this, &FNiagaraSystemToolkitModeBase::SpawnTab_UserParametersHierarchyEditor)) .SetDisplayName(LOCTEXT("UserParametersHierarchyTab", "User Parameters Hierarchy")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FNiagaraEditorStyle::Get().GetStyleSetName(), "Tab.UserParameterHierarchy"))
335 Вызывает InTabManager->RegisterTabSpawner(EmitterSummaryViewEditorTabID, FOnSpawnTab::CreateSP(this, &FNiagaraSystemToolkitModeBase::SpawnTab_SummaryViewEditor)) .SetDisplayName(LOCTEXT("SummaryViewEditorTitle", "Edit Summary View")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FNiagaraEditorStyle::Get().GetStyleSetName(), "Tab.UserParameterHierarchy"))
340 Вызывает InTabManager->RegisterTabSpawner(ScratchPadHierarchyEditorTabID, FOnSpawnTab::CreateSP(this, &FNiagaraSystemToolkitModeBase::SpawnTab_ScratchPadHierarchyEditor)) .SetDisplayName(LOCTEXT("ScratchPadHierarchyEditor", "Edit Scratch Pad Hierarchy")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FNiagaraEditorStyle::Get().GetStyleSetName(), "Tab.UserParameterHierarchy"))
345 Объявляет — TSharedPtr<FNiagaraSystemToolkit> SystemToolkitPinned = SystemToolkit.Pin();
346 Если (SystemToolkitPinned.IsValid())
348   Объявляет — const UNiagaraEditorSettings* NiagaraEditorSettings = GetDefault<UNiagaraEditorSettings>();
349   Вызывает NiagaraEditorSettings->GetExternalTabSpawnersForAsset(SystemToolkitPinned.ToSharedRef(), SystemToolkitPinned->GetSystemViewModel()->GetSystem(), ExternalTabSpawners)
350   Если (ExternalTabSpawners.Num() > 0)
352     Перебор — for (TSharedRef<FWorkflowTabFactory>& ExternalTabSpawner : ExternalTabSpawners)
354       Вызывает ExternalTabSpawner->RegisterTabSpawner(InTabManager.ToSharedRef(), this)
359 Вызывает RegisterTabFactoriesWithAppAndManager(PinnedSystemToolkit.Get(), InTabManager.ToSharedRef())
```

<a id="sym-388218"></a>

## FNiagaraSystemToolkitModeBase::GetActiveSelectionDetailsIndex

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 362 · function

```
int FNiagaraSystemToolkitModeBase::GetActiveSelectionDetailsIndex() const
```

AST · строки 362–365

```
364 Возвращает SwitcherIdx
```

<a id="sym-388219"></a>

## SNiagaraSelectedEmitterGraph::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 371 · function

```
SNiagaraSelectedEmitterGraph::SLATE_BEGIN_ARGS(SNiagaraSelectedEmitterGraph)
```

AST · строки 371–372

```
372 Пустое тело функции.
```

<a id="sym-388220"></a>

## SNiagaraSelectedEmitterGraph::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 373 · prototype

```
SNiagaraSelectedEmitterGraph::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-388221"></a>

## SNiagaraSelectedEmitterGraph::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 375 · function

```
void SNiagaraSelectedEmitterGraph::Construct(const FArguments & InArgs,TSharedRef<FNiagaraSystemViewModel> InSystemViewModel)
```

AST · строки 375–384

```
377 Записывает в SystemViewModel значение InSystemViewModel
378 Вызывает SystemViewModel->GetSelectionViewModel()->OnEmitterHandleIdSelectionChanged().AddSP(this, &SNiagaraSelectedEmitterGraph::SystemSelectionChanged)
379 Операция — ChildSlot [ SAssignNew(GraphWidgetContainer, SBox) ]
383 Вызывает UpdateGraphWidget()
```

<a id="sym-388222"></a>

## SNiagaraSelectedEmitterGraph::~SNiagaraSelectedEmitterGraph

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 386 · function

```
SNiagaraSelectedEmitterGraph::~SNiagaraSelectedEmitterGraph()
```

AST · строки 386–392

```
388 Если (SystemViewModel.IsValid() && SystemViewModel->GetSelectionViewModel())
390   Вызывает SystemViewModel->GetSelectionViewModel()->OnEmitterHandleIdSelectionChanged().RemoveAll(this)
```

<a id="sym-388223"></a>

## SNiagaraSelectedEmitterGraph::SystemSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 395 · function

```
void SNiagaraSelectedEmitterGraph::SystemSelectionChanged()
```

Передаёт управление UpdateGraphWidget без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 395–398

```
397 Вызывает UpdateGraphWidget()
```

<a id="sym-388224"></a>

## SNiagaraSelectedEmitterGraph::UpdateGraphWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 400 · function

```
void SNiagaraSelectedEmitterGraph::UpdateGraphWidget()
```

AST · строки 400–482

```
402 Объявляет — TArray<FGuid> SelectedEmitterHandleIds = SystemViewModel->GetSelectionViewModel()->GetSelectedEmitterHandleIds();
403 Если (SelectedEmitterHandleIds.Num() == 1)
405   Объявляет — TSharedPtr<FNiagaraEmitterHandleViewModel> SelectedEmitterHandle = SystemViewModel->GetEmitterHandleViewModelById(SelectedEmitterHandleIds[0]);
406   Объявляет — TSharedRef<SWidget> EmitterWidget = SNew(SSplitter) + SSplitter::Slot() .Value(.25f) [ SNew(SNiagaraSelectedObjectsDetails, SelectedEmitterHandle->GetEmitterViewModel()->GetSharedScriptViewModel()->GetGraphViewModel()->GetNodeSelection()) ] + SSplitter::Slot() .Value(.75f) [ SNew(SNiagaraScriptGraph, SelectedEmitterHandle->GetEmitterViewModel()->GetSharedScriptViewModel()->GetGraphViewModel()) ];
419   Объявляет — FVersionedNiagaraEmitterData* LastMergedEmitter = SelectedEmitterHandle->GetEmitterViewModel()->GetEmitter().GetEmitterData()->GetParentAtLastMerge().GetEmitterData();
420   Если (LastMergedEmitter != nullptr)
422     Объявляет — UNiagaraScriptSource* LastMergedScriptSource = CastChecked<UNiagaraScriptSource>(LastMergedEmitter->GraphSource);
423     Объявляет — bool bIsForDataProcessingOnly = false;
424     Объявляет — TSharedRef<FNiagaraScriptGraphViewModel> LastMergedScriptGraphViewModel = MakeShared<FNiagaraScriptGraphViewModel>(FText(), bIsForDataProcessingOnly);
425     Вызывает LastMergedScriptGraphViewModel->SetScriptSource(LastMergedScriptSource)
426     Объявляет — TSharedRef<SWidget> LastMergedEmitterWidget = SNew(SSplitter) + SSplitter::Slot() .Value(.25f) [ SNew(SNiagaraSelectedObjectsDetails, LastMergedScriptGraphViewModel->GetNodeSelection()) ] + SSplitter::Slot() .Value(.75f) [ SNew(SNiagaraScriptGraph, LastMergedScriptGraphViewModel) ];
439     Вызывает GraphWidgetContainer->SetContent ( SNew(SSplitter) .Orientation(Orient_Vertical) + SSplitter::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(FText::FromString(TEXT("Emitter"))) ] + SVerticalBox::Slot() [ EmitterWidget ] ] + SSplitter::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(FText::FromString(TEXT("Last Merged Emitter"))) ] + SVerticalBox::Slot() [ LastMergedEmitterWidget ] ] )
473   Иначе
475     Вызывает GraphWidgetContainer->SetContent(EmitterWidget)
478 Иначе
480   Вызывает GraphWidgetContainer->SetContent(SNullWidget::NullWidget)
```

<a id="sym-388225"></a>

## FNiagaraSystemToolkitModeBase::SpawnTab_Viewport

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 489 · function

```
TSharedRef<SDockTab> FNiagaraSystemToolkitModeBase::SpawnTab_Viewport(const FSpawnTabArgs & Args)
```

AST · строки 489–513

```
491 Вызывает check(Args.GetTabId().TabType == ViewportTabID)
493 Объявляет — TSharedPtr<FNiagaraSystemToolkit> Toolkit = StaticCastSharedPtr<FNiagaraSystemToolkit>(SystemToolkit.Pin());
495 Если (!Toolkit->Viewport.IsValid())
497   Записывает в Toolkit->Viewport значение SNew(SNiagaraSystemViewport, Toolkit->GetSystemViewModel().ToSharedRef()) .OnThumbnailCaptured(Toolkit.Get(), &FNiagaraSystemToolkit::OnThumbnailCaptured) .Sequencer(Toolkit->GetSystemViewModel()->GetSequencer()) .AssetEditorToolkit(SystemToolkit)
503 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) [ Toolkit->Viewport.ToSharedRef() ];
509 Вызывает Toolkit->Viewport->SetPreviewComponent(Toolkit->GetSystemViewModel()->GetPreviewComponent())
510 Вызывает Toolkit->Viewport->OnAddedToTab(SpawnedTab)
512 Возвращает SpawnedTab
```

<a id="sym-388226"></a>

## FNiagaraSystemToolkitModeBase::SpawnTab_PreviewSettings

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 515 · function

```
TSharedRef<SDockTab> FNiagaraSystemToolkitModeBase::SpawnTab_PreviewSettings(const FSpawnTabArgs & Args)
```

AST · строки 515–533

```
517 Вызывает check(Args.GetTabId() == PreviewSettingsTabId)
519 Объявляет — TSharedRef<SWidget> InWidget = SNullWidget::NullWidget;
520 Если (SystemToolkit.Pin()->Viewport.IsValid())
522   Объявляет — FAdvancedPreviewSceneModule& AdvancedPreviewSceneModule = FModuleManager::LoadModuleChecked<FAdvancedPreviewSceneModule>("AdvancedPreviewScene");
523   Записывает в InWidget значение AdvancedPreviewSceneModule.CreateAdvancedPreviewSceneSettingsWidget(SystemToolkit.Pin()->Viewport->GetPreviewScene())
526 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("PreviewSceneSettingsTab", "Preview Scene Settings")) [ InWidget ];
532 Возвращает SpawnedTab
```

<a id="sym-388227"></a>

## FNiagaraSystemToolkitModeBase::SpawnTab_CurveEd

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 536 · function

```
TSharedRef<SDockTab> FNiagaraSystemToolkitModeBase::SpawnTab_CurveEd(const FSpawnTabArgs & Args)
```

AST · строки 536–549

```
538 Вызывает check(Args.GetTabId().TabType == CurveEditorTabID)
540 Объявляет — TSharedPtr<FNiagaraSystemToolkit> Toolkit = StaticCastSharedPtr<FNiagaraSystemToolkit>(SystemToolkit.Pin());
542 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) [ FNiagaraEditorModule::Get().GetWidgetProvider()->CreateCurveOverview(SystemToolkit.Pin()->GetSystemViewModel().ToSharedRef()) ];
548 Возвращает SpawnedTab
```

<a id="sym-388228"></a>

## FNiagaraSystemToolkitModeBase::SpawnTab_Sequencer

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 552 · function

```
TSharedRef<SDockTab> FNiagaraSystemToolkitModeBase::SpawnTab_Sequencer(const FSpawnTabArgs & Args)
```

AST · строки 552–565

```
554 Вызывает check(Args.GetTabId().TabType == SequencerTabID)
556 Объявляет — TSharedPtr<FNiagaraSystemToolkit> Toolkit = StaticCastSharedPtr<FNiagaraSystemToolkit>(SystemToolkit.Pin());
558 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) [ Toolkit->GetSystemViewModel()->GetSequencer()->GetSequencerWidget() ];
564 Возвращает SpawnedTab
```

<a id="sym-388229"></a>

## FNiagaraSystemToolkitModeBase::SpawnTab_SystemScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 568 · function

```
TSharedRef<SDockTab> FNiagaraSystemToolkitModeBase::SpawnTab_SystemScript(const FSpawnTabArgs & Args)
```

AST · строки 568–579

```
570 Вызывает check(Args.GetTabId().TabType == SystemScriptTabID)
572 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) [ SNew(SNiagaraSystemScript, SystemToolkit.Pin()->GetSystemViewModel().ToSharedRef()) ];
578 Возвращает SpawnedTab
```

<a id="sym-388230"></a>

## FNiagaraSystemToolkitModeBase::SpawnTab_SystemParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 581 · function

```
TSharedRef<SDockTab> FNiagaraSystemToolkitModeBase::SpawnTab_SystemParameters(const FSpawnTabArgs & Args)
```

AST · строки 581–609

```
583 Вызывает check(Args.GetTabId().TabType == SystemParametersTabID)
586 Объявляет — TArray<TSharedRef<FNiagaraObjectSelection>> ObjectSelections;
587 Вызывает ObjectSelections.Add(SystemToolkit.Pin()->ObjectSelectionForParameterMapView.ToSharedRef())
589 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) [ SAssignNew(SystemToolkit.Pin()->ParameterPanel, SNiagaraParameterPanel, SystemToolkit.Pin()->ParameterPanelViewModel, SystemToolkit.Pin()->GetToolkitCommands()) .ShowParameterSynchronizingWithLibraryIconExternallyReferenced(false) .SearchAdjacentWidget() [ SNew(SButton) .OnClicked(this, &FNiagaraSystemToolkitModeBase::SummonScratchPadScriptHierarchyEditor) .ButtonStyle(FAppStyle::Get(), "RoundButton") .Visibility(this, &FNiagaraSystemToolkitModeBase::GetSummonScratchPadHierarchyEditorButtonVisibility) [ SNew(STextBlock) .Text(LOCTEXT("EditHierarchy_ScriptInputs", "Edit Input Hierarchy")) ] ] ];
606 Вызывает SystemToolkit.Pin()->RefreshParameters()
608 Возвращает SpawnedTab
```

<a id="sym-388231"></a>

## FNiagaraSystemToolkitModeBase::SpawnTab_SystemParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 611 · function

```
TSharedRef<SDockTab> FNiagaraSystemToolkitModeBase::SpawnTab_SystemParameterDefinitions(const FSpawnTabArgs & Args)
```

AST · строки 611–622

```
613 Вызывает checkf(Args.GetTabId().TabType == SystemParameterDefinitionsTabID, TEXT("Wrong tab ID in NiagaraScriptToolkit"))
615 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) [ SNew(SNiagaraParameterDefinitionsPanel, SystemToolkit.Pin()->ParameterDefinitionsPanelViewModel, SystemToolkit.Pin()->GetToolkitCommands()) ];
621 Возвращает SpawnedTab
```

<a id="sym-388232"></a>

## FNiagaraSystemToolkitModeBase::SpawnTab_Details

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 624 · function

```
TSharedRef<SDockTab> FNiagaraSystemToolkitModeBase::SpawnTab_Details(const FSpawnTabArgs & Args)
```

AST · строки 624–673

```
626 Вызывает check(Args.GetTabId().TabType == DetailsTabID)
628 Объявляет — FNiagaraEditorModule& NiagaraEditorModule = FModuleManager::LoadModuleChecked<FNiagaraEditorModule>("NiagaraEditor");
629 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("SystemOverviewDetails", "Details")) [ SNew(SWidgetSwitcher) .WidgetIndex(this, &FNiagaraSystemToolkitModeBase::GetActiveSelectionDetailsIndex) + SWidgetSwitcher::Slot() [ NiagaraEditorModule.GetWidgetProvider()->CreateStackView(*SystemToolkit.Pin()->GetSystemViewModel()->GetSelectionViewModel()->GetSelectionStackViewModel()) ] + SWidgetSwitcher::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f, 2.0f, 2.0f, 5.0f) [ SNew(STextBlock) .TextStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.ScratchPad.SubSectionHeaderText") .Visibility(this, &FNiagaraSystemToolkitModeBase::GetObjectSelectionSubHeaderTextVisibility) .Text(this, &FNiagaraSystemToolkitModeBase::GetObjectSelectionSubHeaderText) ] + SVerticalBox::Slot() .HAlign(HAlign_Center) .AutoHeight() .Padding(FMargin(0.0f, 10.0f, 0.0f, 0.0f)) [ SNew(STextBlock) .Visibility(this, &FNiagaraSystemToolkitModeBase::GetObjectSelectionNoSelectionTextVisibility) .Text(LOCTEXT("NoObjectSelection", "No object selected")) ] + SVerticalBox::Slot() [ SNew(SNiagaraSelectedObjectsDetails, ObjectSelection.ToSharedRef()) ] ] ];
666 Объявляет — SDockTab::FOnTabClosedCallback TabClosedCallback = SDockTab::FOnTabClosedCallback::CreateLambda([this](TSharedRef<SDockTab> DockTab) { SystemToolkit.Pin()->GetSystemViewModel()->GetSelectionViewModel()->GetSelectionStackViewModel()->ResetSearchText(); });
671 Вызывает SpawnedTab->SetOnTabClosed(TabClosedCallback)
672 Возвращает SpawnedTab
```

<a id="sym-388233"></a>

## FNiagaraSystemToolkitModeBase::SpawnTab_Details::__anon3cf38e810102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 667 · function

```
FNiagaraSystemToolkitModeBase::SpawnTab_Details::__anon3cf38e810102(TSharedRef<SDockTab> DockTab)
```

Лямбда AST · строки 667–669

```
666 Захват лямбды — [this]
668 Вызывает SystemToolkit.Pin()->GetSystemViewModel()->GetSelectionViewModel()->GetSelectionStackViewModel()->ResetSearchText()
```

<a id="sym-388234"></a>

## FNiagaraSystemToolkitModeBase::GetObjectSelectionSubHeaderTextVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 675 · function

```
EVisibility FNiagaraSystemToolkitModeBase::GetObjectSelectionSubHeaderTextVisibility() const
```

AST · строки 675–678

```
677 Возвращает ObjectSelection->GetSelectedObjects().Num() != 0 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-388235"></a>

## FNiagaraSystemToolkitModeBase::GetObjectSelectionSubHeaderText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 680 · function

```
FText FNiagaraSystemToolkitModeBase::GetObjectSelectionSubHeaderText() const
```

AST · строки 680–683

```
682 Возвращает ObjectSelectionSubHeaderText
```

<a id="sym-388236"></a>

## FNiagaraSystemToolkitModeBase::GetObjectSelectionNoSelectionTextVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 685 · function

```
EVisibility FNiagaraSystemToolkitModeBase::GetObjectSelectionNoSelectionTextVisibility() const
```

AST · строки 685–688

```
687 Возвращает ObjectSelection->GetSelectedObjects().Num() == 0 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-388237"></a>

## FNiagaraSystemToolkitModeBase::SpawnTab_SelectedEmitterGraph

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 690 · function

```
TSharedRef<SDockTab> FNiagaraSystemToolkitModeBase::SpawnTab_SelectedEmitterGraph(const FSpawnTabArgs & Args)
```

AST · строки 690–701

```
692 Вызывает check(Args.GetTabId().TabType == SelectedEmitterGraphTabID)
694 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) [ SNew(SNiagaraSelectedEmitterGraph, SystemToolkit.Pin()->SystemViewModel.ToSharedRef()) ];
700 Возвращает SpawnedTab
```

<a id="sym-388238"></a>

## FNiagaraSystemToolkitModeBase::SpawnTab_DebugCacheSpreadsheet

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 703 · function

```
TSharedRef<SDockTab> FNiagaraSystemToolkitModeBase::SpawnTab_DebugCacheSpreadsheet(const FSpawnTabArgs & Args)
```

AST · строки 703–744

```
705 Вызывает check(Args.GetTabId().TabType == DebugCacheSpreadsheetTabID)
707 Объявляет — TSharedRef<SNiagaraSimCacheView> SimCacheSpreadsheetView = SNew(SNiagaraSimCacheView) .SimCacheViewModel(SystemToolkit.Pin()->GetSimCacheViewModel());
711 Объявляет — TSharedRef<SNiagaraDebugCaptureView> DebugCaptureView = SNew(SNiagaraDebugCaptureView, SystemToolkit.Pin()->GetSystemViewModel().ToSharedRef(), SystemToolkit.Pin()->GetSimCacheViewModel().ToSharedRef());
714 Объявляет — const TSharedRef<SVerticalBox> Contents = SNew(SVerticalBox);
716 Операция — Contents->AddSlot() .FillHeight(1.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() [ SNew(SSplitter) .Orientation(Orient_Vertical) +SSplitter::Slot() .SizeRule(SSplitter::SizeToContent) [ DebugCaptureView ] +SSplitter::Slot() .Value(0.8f) [ SimCacheSpreadsheetView ] ] ]
737 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) [ Contents ];
743 Возвращает SpawnedTab
```

<a id="sym-388239"></a>

## FNiagaraSystemToolkitModeBase::SpawnTab_GeneratedCode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 746 · function

```
TSharedRef<SDockTab> FNiagaraSystemToolkitModeBase::SpawnTab_GeneratedCode(const FSpawnTabArgs & Args)
```

AST · строки 746–753

```
748 Вызывает check(Args.GetTabId().TabType == GeneratedCodeTabID)
750 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab);
751 Вызывает SpawnedTab->SetContent(SNew(SNiagaraGeneratedCodeView, SystemToolkit.Pin()->GetSystemViewModel().ToSharedRef(), SpawnedTab))
752 Возвращает SpawnedTab
```

<a id="sym-388240"></a>

## FNiagaraSystemToolkitModeBase::SpawnTab_MessageLog

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 755 · function

```
TSharedRef<SDockTab> FNiagaraSystemToolkitModeBase::SpawnTab_MessageLog(const FSpawnTabArgs & Args)
```

AST · строки 755–770

```
757 Вызывает check(Args.GetTabId().TabType == MessageLogTabID)
759 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("NiagaraMessageLogTitle", "Niagara Log")) [ SNew(SBox) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("NiagaraLog"))) [ SystemToolkit.Pin()->NiagaraMessageLog.ToSharedRef() ] ];
769 Возвращает SpawnedTab
```

<a id="sym-388241"></a>

## FNiagaraSystemToolkitModeBase::SpawnTab_SystemOverview

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 772 · function

```
TSharedRef<SDockTab> FNiagaraSystemToolkitModeBase::SpawnTab_SystemOverview(const FSpawnTabArgs & Args)
```

AST · строки 772–798

```
774 Объявляет — TSharedPtr<FNiagaraSystemToolkit, ESPMode::ThreadSafe> NiagaraSystemToolkit = SystemToolkit.Pin();
775 Если (!NiagaraSystemToolkit->GetSystemOverview().IsValid())
777   Вызывает NiagaraSystemToolkit->SetSystemOverview(FNiagaraEditorModule::Get().GetWidgetProvider()->CreateSystemOverview(NiagaraSystemToolkit->GetSystemViewModel().ToSharedRef(), NiagaraSystemToolkit->GetEditedAsset()))
780 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("SystemOverviewTabLabel", "System Overview")) [ NiagaraSystemToolkit->GetSystemOverview().ToSharedRef() ];
787 Вызывает SpawnedTab->SetOnTabActivated(SDockTab::FOnTabActivatedCallback::CreateLambda([this](TSharedRef<SDockTab> Input, ETabActivationCause) { SystemToolkit.Pin()->GetSystemViewModel()->GetDocumentViewModel()->SetActiveDocumentTab(Input); }))
792 Вызывает SpawnedTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateLambda([this](TSharedRef<SDockTab>) { SystemToolkit.Pin()->SetSystemOverview(nullptr); }))
797 Возвращает SpawnedTab
```

<a id="sym-388242"></a>

## FNiagaraSystemToolkitModeBase::SpawnTab_SystemOverview::__anon3cf38e810202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 788 · function

```
FNiagaraSystemToolkitModeBase::SpawnTab_SystemOverview::__anon3cf38e810202(TSharedRef<SDockTab> Input, ETabActivationCause)
```

Лямбда AST · строки 788–790

```
787 Захват лямбды — [this]
789 Вызывает SystemToolkit.Pin()->GetSystemViewModel()->GetDocumentViewModel()->SetActiveDocumentTab(Input)
```

<a id="sym-388243"></a>

## FNiagaraSystemToolkitModeBase::SpawnTab_SystemOverview::__anon3cf38e810302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 793 · function

```
FNiagaraSystemToolkitModeBase::SpawnTab_SystemOverview::__anon3cf38e810302(TSharedRef<SDockTab>)
```

Лямбда AST · строки 793–795

```
792 Захват лямбды — [this]
794 Вызывает SystemToolkit.Pin()->SetSystemOverview(nullptr)
```

<a id="sym-388244"></a>

## FNiagaraSystemToolkitModeBase::SpawnTab_ScratchPadScripts

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 802 · function

```
TSharedRef<SDockTab> FNiagaraSystemToolkitModeBase::SpawnTab_ScratchPadScripts(const FSpawnTabArgs & Args)
```

AST · строки 802–821

```
804 Если (!SystemToolkit.Pin()->GetScriptScratchpadManager().IsValid())
806   Вызывает SystemToolkit.Pin()->SetScriptScratchpadManager(FNiagaraEditorModule::Get().GetWidgetProvider()->CreateScriptScratchPadManager(*SystemToolkit.Pin()->GetSystemViewModel()->GetScriptScratchPadViewModel()))
809 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("ScratchPadLocalModulesTabLabel", "Local Modules")) [ SystemToolkit.Pin()->GetScriptScratchpadManager().ToSharedRef() ];
815 Вызывает SpawnedTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateLambda([this](TSharedRef<SDockTab>) { SystemToolkit.Pin()->SetScriptScratchpadManager(nullptr); }))
820 Возвращает SpawnedTab
```

<a id="sym-388245"></a>

## FNiagaraSystemToolkitModeBase::SpawnTab_ScratchPadScripts::__anon3cf38e810402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 816 · function

```
FNiagaraSystemToolkitModeBase::SpawnTab_ScratchPadScripts::__anon3cf38e810402(TSharedRef<SDockTab>)
```

Лямбда AST · строки 816–818

```
815 Захват лямбды — [this]
817 Вызывает SystemToolkit.Pin()->SetScriptScratchpadManager(nullptr)
```

<a id="sym-388246"></a>

## FNiagaraSystemToolkitModeBase::SpawnTab_ScriptStats

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 823 · function

```
TSharedRef<SDockTab> FNiagaraSystemToolkitModeBase::SpawnTab_ScriptStats(const FSpawnTabArgs & Args)
```

AST · строки 823–838

```
825 Вызывает check(Args.GetTabId().TabType == ScriptStatsTabID)
827 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("NiagaraScriptStatsTitle", "Script Stats")) [ SNew(SBox) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("ScriptStats"))) [ SystemToolkit.Pin()->ScriptStats->GetWidget().ToSharedRef() ] ];
837 Возвращает SpawnedTab
```

<a id="sym-388247"></a>

## FNiagaraSystemToolkitModeBase::SpawnTab_Baker

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 840 · function

```
TSharedRef<SDockTab> FNiagaraSystemToolkitModeBase::SpawnTab_Baker(const FSpawnTabArgs & Args)
```

AST · строки 840–855

```
842 Вызывает check(Args.GetTabId().TabType == BakerTabID)
844 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("NiagaraBakerTitle", "Baker")) [ SNew(SBox) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("Baker"))) [ SystemToolkit.Pin()->BakerViewModel->GetWidget().ToSharedRef() ] ];
854 Возвращает SpawnedTab
```

<a id="sym-388248"></a>

## FNiagaraSystemToolkitModeBase::SpawnTab_Versioning

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 857 · function

```
TSharedRef<SDockTab> FNiagaraSystemToolkitModeBase::SpawnTab_Versioning(const FSpawnTabArgs & Args)
```

AST · строки 857–872

```
859 Вызывает check(Args.GetTabId().TabType == VersioningTabID)
861 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("EmitterVersioningTitle", "Versioning")) [ SNew(SBox) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("EmitterVersioning"))) [ SystemToolkit.Pin()->GetVersioningWidget().ToSharedRef() ] ];
871 Возвращает SpawnedTab
```

<a id="sym-388249"></a>

## FNiagaraSystemToolkitModeBase::SpawnTab_UserParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 874 · function

```
TSharedRef<SDockTab> FNiagaraSystemToolkitModeBase::SpawnTab_UserParameters(const FSpawnTabArgs & Args)
```

AST · строки 874–896

```
876 Вызывает check(Args.GetTabId().TabType == UserParametersTabID)
878 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("UserParametersTabTitle", "User Parameters"));
881 Если (SystemToolkit.Pin()->GetSystemViewModel()->GetEditMode() == ENiagaraSystemViewModelEditMode::SystemAsset)
883   Вызывает SpawnedTab->SetContent(SNew(SNiagaraSystemUserParameters, SystemToolkit.Pin()->GetSystemViewModel()))
884   Возвращает SpawnedTab
887 Объявляет — TSharedRef<SWidget> EmptyTabContent = SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock).Text(LOCTEXT("EmptyUserParametersTabText", "User Parameters are only supported in System assets.")).AutoWrapText(true) ];
894 Вызывает SpawnedTab->SetContent(EmptyTabContent)
895 Возвращает SpawnedTab
```

<a id="sym-388250"></a>

## GenerateRowContentForUserParameterHierarchyEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 898 · function

```
TSharedRef<SWidget> GenerateRowContentForUserParameterHierarchyEditor(TSharedRef<FHierarchyElementViewModel> HierarchyItem,TSharedPtr<FNiagaraSystemViewModel> SystemViewModel)
```

AST · строки 898–920

```
900 Если (HierarchyItem->GetDataMutable()->IsA<UHierarchyCategory>())
902   Объявляет — TSharedRef<FHierarchyCategoryViewModel> TreeViewCategory = StaticCastSharedRef<FHierarchyCategoryViewModel>(HierarchyItem);
903   Возвращает SNew(SHierarchyElement, TreeViewCategory) .Style(&FDataHierarchyEditorStyle::Get().GetWidgetStyle<FInlineEditableTextBlockStyle>("HierarchyEditor.Category"))
906 Иначе
906   Если (const UNiagaraHierarchyUserParameter* UserParameter = Cast<UNiagaraHierarchyUserParameter>(HierarchyItem->GetData()))
908     Объявляет — TSharedRef<SWidget> ParameterWidget = FNiagaraParameterUtilities::GetParameterWidget(UserParameter->GetUserParameter(), true, false);
909     Объявляет — UNiagaraScriptVariable* ScriptVariable = FNiagaraEditorUtilities::UserParameters::GetScriptVariableForUserParameter(UserParameter->GetUserParameter(), SystemViewModel->GetSystem());
911     Вызывает ParameterWidget->SetToolTipText(TAttribute<FText>::CreateLambda([ScriptVariable]() { return ScriptVariable->Metadata.Description; }))
916     Возвращает ParameterWidget
919 Возвращает SNullWidget::NullWidget
```

<a id="sym-388251"></a>

## GenerateRowContentForUserParameterHierarchyEditor::__anon3cf38e810502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 912 · function

```
GenerateRowContentForUserParameterHierarchyEditor::__anon3cf38e810502()
```

Лямбда AST · строки 912–914

```
911 Захват лямбды — [ScriptVariable]
913 Возвращает ScriptVariable->Metadata.Description
```

<a id="sym-388252"></a>

## GenerateCustomDetailsPanelNameWidgetForUserParameterEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 922 · function

```
TSharedRef<SWidget> GenerateCustomDetailsPanelNameWidgetForUserParameterEditor(TSharedPtr<FHierarchyElementViewModel> HierarchyItem)
```

AST · строки 922–947

```
924 Если (!HierarchyItem.IsValid())
926   Возвращает SNew(STextBlock).Text(FText::FromString("None selected"))
929 Если (HierarchyItem->GetData()->IsA<UHierarchyCategory>() || HierarchyItem->GetData()->IsA<UHierarchySection>())
931   Возвращает SNew(SBox).Padding(2.f) [ SNew(STextBlock) .Text_Lambda([HierarchyItem] { return FText::FromString(HierarchyItem->ToString()); }) .TextStyle(&FDataHierarchyEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("HierarchyEditor.CategoryTextBlock")) ]
941 Иначе
941   Если (const UNiagaraHierarchyUserParameter* UserParameter = Cast<UNiagaraHierarchyUserParameter>(HierarchyItem->GetData()))
943     Возвращает FNiagaraParameterUtilities::GetParameterWidget(UserParameter->GetUserParameter(), false, false)
946 Возвращает SNullWidget::NullWidget
```

<a id="sym-388253"></a>

## GenerateCustomDetailsPanelNameWidgetForUserParameterEditor::__anon3cf38e810602

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 935 · function

```
GenerateCustomDetailsPanelNameWidgetForUserParameterEditor::__anon3cf38e810602
```

Лямбда AST · строки 935–937

```
934 Захват лямбды — [HierarchyItem]
936 Возвращает FText::FromString(HierarchyItem->ToString())
```

<a id="sym-388254"></a>

## FNiagaraSystemToolkitModeBase::SpawnTab_UserParametersHierarchyEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 949 · function

```
TSharedRef<SDockTab> FNiagaraSystemToolkitModeBase::SpawnTab_UserParametersHierarchyEditor(const FSpawnTabArgs & Args)
```

AST · строки 949–966

```
951 Вызывает check(Args.GetTabId().TabType == UserParametersHierarchyTabID)
953 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("UserParametersHierarchyTitle", "User Parameters Hierarchy")) [ SNew(SBox) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("UserParameters"))) [ SNew(SDataHierarchyEditor, SystemToolkit.Pin()->GetSystemViewModel()->GetUserParametersHierarchyViewModel()) .OnGenerateRowContentWidget_Static(&GenerateRowContentForUserParameterHierarchyEditor, SystemToolkit.Pin()->GetSystemViewModel()) .OnGenerateCustomDetailsPanelNameWidget_Static(&GenerateCustomDetailsPanelNameWidgetForUserParameterEditor) ] ];
965 Возвращает SpawnedTab
```

<a id="sym-388255"></a>

## GenerateRowContentForSummaryViewHierarchyEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 968 · function

```
TSharedRef<SWidget> GenerateRowContentForSummaryViewHierarchyEditor(TSharedRef<FHierarchyElementViewModel> HierarchyItem,TSharedPtr<FNiagaraEmitterViewModel> EmitterViewModel)
```

AST · строки 968–1065

```
970 Если (const UNiagaraHierarchyModuleInput* ModuleInput = Cast<UNiagaraHierarchyModuleInput>(HierarchyItem->GetData()))
972   Объявляет — TSharedRef<FNiagaraModuleInputViewModel> ModuleInputViewModel = StaticCastSharedRef<FNiagaraModuleInputViewModel>(HierarchyItem);
973   Возвращает SNew(SNiagaraHierarchyModuleInput, ModuleInputViewModel)
975 Иначе
975   Если (const UNiagaraHierarchyAssignmentInput* AssignmentInput = Cast<UNiagaraHierarchyAssignmentInput>(HierarchyItem->GetData()))
977     Объявляет — TSharedRef<FNiagaraAssignmentInputViewModel> AssignmentInputViewModel = StaticCastSharedRef<FNiagaraAssignmentInputViewModel>(HierarchyItem);
978     Объявляет — TOptional<FNiagaraStackGraphUtilities::FMatchingFunctionInputData> InputData = AssignmentInputViewModel->GetInputData();
980     Если (ensure(InputData.IsSet()))
982       Возвращает FNiagaraParameterUtilities::GetParameterWidget(FNiagaraVariable(InputData->Type, InputData->InputName), false, false)
985   Иначе
985     Если (const UNiagaraHierarchyModule* Module = Cast<UNiagaraHierarchyModule>(HierarchyItem->GetDataMutable()))
987       Объявляет — TSharedPtr<FHierarchyElementViewModel> ItemPtr = HierarchyItem;
988       Объявляет — TSharedPtr<FNiagaraFunctionViewModel> ModuleViewModel = StaticCastSharedPtr<FNiagaraFunctionViewModel>(ItemPtr);
990       Если (UNiagaraNodeAssignment* AssignmentNode = Cast<UNiagaraNodeAssignment>(ModuleViewModel->GetFunctionCallNode()))
992         Возвращает SNew(SNiagaraHierarchyAssignment, *AssignmentNode)
994       Иначе
996         Возвращает SNew(SNiagaraHierarchyModule, ModuleViewModel)
999     Иначе
999       Если (const UNiagaraHierarchyRenderer* Renderer = Cast<UNiagaraHierarchyRenderer>(HierarchyItem->GetDataMutable()))
1001         Объявляет — TSharedPtr<FHierarchyElementViewModel> ItemPtr = HierarchyItem;
1002         Объявляет — TSharedPtr<FNiagaraHierarchyRendererViewModel> RendererViewModel = StaticCastSharedPtr<FNiagaraHierarchyRendererViewModel>(ItemPtr);
1003         Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) [ SNew(SImage).Image(FSlateIconFinder::FindIconBrushForClass(RendererViewModel->GetRendererProperties()->GetClass())) ] + SHorizontalBox::Slot() [ SNew(STextBlock).Text(RendererViewModel.ToSharedRef(), &FNiagaraHierarchyRendererViewModel::ToStringAsText) ]
1015       Иначе
1015         Если (const UNiagaraHierarchyEventHandler* EventHandler = Cast<UNiagaraHierarchyEventHandler>(HierarchyItem->GetDataMutable()))
1017           Объявляет — TSharedPtr<FHierarchyElementViewModel> ItemPtr = HierarchyItem;
1018           Объявляет — TSharedPtr<FNiagaraHierarchyEventHandlerViewModel> EventHandlerViewModel = StaticCastSharedPtr<FNiagaraHierarchyEventHandlerViewModel>(ItemPtr);
1019           Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) [ SNew(SImage).Image(FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.EventIcon")) ] + SHorizontalBox::Slot() [ SNew(STextBlock).Text(EventHandlerViewModel.ToSharedRef(), &FNiagaraHierarchyEventHandlerViewModel::ToStringAsText) ]
1031         Иначе
1031           Если (const UNiagaraHierarchySimStage* SimStage = Cast<UNiagaraHierarchySimStage>(HierarchyItem->GetDataMutable()))
1033             Объявляет — TSharedPtr<FHierarchyElementViewModel> ItemPtr = HierarchyItem;
1034             Объявляет — TSharedPtr<FNiagaraHierarchySimStageViewModel> SimStageViewModel = StaticCastSharedPtr<FNiagaraHierarchySimStageViewModel>(ItemPtr);
1035             Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) [ SNew(SImage).Image(FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.SimulationStageIcon")) ] + SHorizontalBox::Slot() [ SNew(STextBlock).Text(SimStageViewModel.ToSharedRef(), &FNiagaraHierarchySimStagePropertiesViewModel::ToStringAsText) ]
1047           Иначе
1047             Если (const UNiagaraHierarchySimStageProperties* SimStageProperties = Cast<UNiagaraHierarchySimStageProperties>(HierarchyItem->GetDataMutable()))
1049               Объявляет — TSharedPtr<FHierarchyElementViewModel> ItemPtr = HierarchyItem;
1050               Объявляет — TSharedPtr<FNiagaraHierarchySimStagePropertiesViewModel> SimStagePropertiesViewModel = StaticCastSharedPtr<FNiagaraHierarchySimStagePropertiesViewModel>(ItemPtr);
1051               Возвращает SNew(STextBlock).Text(SimStagePropertiesViewModel.ToSharedRef(), &FNiagaraHierarchySimStagePropertiesViewModel::ToStringAsText)
1053             Иначе
1053               Если (HierarchyItem->GetDataMutable()->IsA<UHierarchyCategory>())
1055                 Объявляет — TSharedRef<FHierarchyCategoryViewModel> TreeViewCategory = StaticCastSharedRef<FHierarchyCategoryViewModel>(HierarchyItem);
1056                 Возвращает SNew(SHierarchyElement, TreeViewCategory) .Style(&FDataHierarchyEditorStyle::Get().GetWidgetStyle<FInlineEditableTextBlockStyle>("HierarchyEditor.Category"))
1059               Иначе
1059                 Если (const UHierarchyItem* Item = Cast<UHierarchyItem>(HierarchyItem->GetData()))
1061                   Возвращает SNew(STextBlock).Text(FText::FromString(HierarchyItem->ToString()))
1064 Возвращает SNullWidget::NullWidget
```

<a id="sym-388256"></a>

## GenerateCustomDetailsPanelNameWidgetForSummaryViewEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 1067 · function

```
TSharedRef<SWidget> GenerateCustomDetailsPanelNameWidgetForSummaryViewEditor(TSharedPtr<FHierarchyElementViewModel> HierarchyItem)
```

AST · строки 1067–1096

```
1069 Если (!HierarchyItem.IsValid())
1071   Возвращает SNew(STextBlock).Text(FText::FromString("None selected"))
1074 Если (HierarchyItem->GetData()->IsA<UHierarchyCategory>() || HierarchyItem->GetData()->IsA<UHierarchySection>())
1076   Возвращает SNew(SBox).Padding(2.f) [ SNew(STextBlock) .Text_Lambda([HierarchyItem] { return FText::FromString(HierarchyItem->ToString()); }) ]
1085 Иначе
1085   Если (HierarchyItem->GetData()->IsA<UNiagaraHierarchyModuleInput>())
1087     Объявляет — TSharedPtr<FNiagaraModuleInputViewModel> ModuleInputViewModel = StaticCastSharedPtr<FNiagaraModuleInputViewModel>(HierarchyItem);
1088     Возвращает SNew(SNiagaraHierarchyModuleInput, ModuleInputViewModel.ToSharedRef())
1090   Иначе
1090     Если (HierarchyItem->GetData()->IsA<UHierarchyItem>())
1092       Возвращает SNew(STextBlock).Text(FText::FromString(HierarchyItem->ToString()))
1095 Возвращает SNullWidget::NullWidget
```

<a id="sym-388257"></a>

## GenerateCustomDetailsPanelNameWidgetForSummaryViewEditor::__anon3cf38e810702

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 1080 · function

```
GenerateCustomDetailsPanelNameWidgetForSummaryViewEditor::__anon3cf38e810702
```

Лямбда AST · строки 1080–1082

```
1079 Захват лямбды — [HierarchyItem]
1081 Возвращает FText::FromString(HierarchyItem->ToString())
```

<a id="sym-388258"></a>

## FNiagaraSystemToolkitModeBase::CreateSummaryViewWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 1098 · function

```
TSharedRef<SWidget> FNiagaraSystemToolkitModeBase::CreateSummaryViewWidget() const
```

AST · строки 1098–1135

```
1100 Объявляет — TArray<FGuid> SelectedEmitterHandleGuids = SystemToolkit.Pin()->GetSystemViewModel()->GetSelectionViewModel()->GetSelectedEmitterHandleIds();
1102 Объявляет — TSharedPtr<SWidget> ContentWidget = SNullWidget::NullWidget;
1103 Если (SystemToolkit.Pin()->GetSystemViewModel()->GetEditMode() == ENiagaraSystemViewModelEditMode::EmitterAsset)
1105   Объявляет — TSharedPtr<FNiagaraEmitterViewModel> EmitterViewModel = SystemToolkit.Pin()->GetSystemViewModel()->GetEmitterHandleViewModels()[0]->GetEmitterViewModel();
1106   Объявляет — UNiagaraSummaryViewViewModel* SummaryViewHierarchyViewModel = EmitterViewModel->GetSummaryHierarchyViewModel();
1108   Записывает в ContentWidget значение SNew(SDataHierarchyEditor, SummaryViewHierarchyViewModel) .OnGenerateRowContentWidget_Static(&GenerateRowContentForSummaryViewHierarchyEditor, EmitterViewModel) .OnGenerateCustomDetailsPanelNameWidget_Static(&GenerateCustomDetailsPanelNameWidgetForSummaryViewEditor)
1112 Иначе
1114   Если (SelectedEmitterHandleGuids.Num() != 1)
1116     Записывает в ContentWidget значение SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock).Text(LOCTEXT("SummaryViewEditorInvalidSelection", "Please select a single emitter to display its summary view options.")) ]
1123   Иначе
1125     Объявляет — TSharedPtr<FNiagaraEmitterViewModel> EmitterViewModel = SystemToolkit.Pin()->GetSystemViewModel()->GetEmitterHandleViewModelById(SelectedEmitterHandleGuids[0])->GetEmitterViewModel();
1126     Объявляет — UNiagaraSummaryViewViewModel* SummaryViewHierarchyViewModel = EmitterViewModel->GetSummaryHierarchyViewModel();
1128     Записывает в ContentWidget значение SNew(SDataHierarchyEditor, SummaryViewHierarchyViewModel) .OnGenerateRowContentWidget_Static(&GenerateRowContentForSummaryViewHierarchyEditor, EmitterViewModel) .OnGenerateCustomDetailsPanelNameWidget_Static(&GenerateCustomDetailsPanelNameWidgetForSummaryViewEditor)
1134 Возвращает ContentWidget.ToSharedRef()
```

<a id="sym-388259"></a>

## FNiagaraSystemToolkitModeBase::UpdateSummaryViewOnSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 1137 · function

```
void FNiagaraSystemToolkitModeBase::UpdateSummaryViewOnSelectionChanged() const
```

AST · строки 1137–1143

```
1139 Если (SystemToolkit.Pin()->GetTabManager()->FindExistingLiveTab(EmitterSummaryViewEditorTabID).IsValid())
1141   Вызывает SummaryViewContainer->SetContent(CreateSummaryViewWidget())
```

<a id="sym-388260"></a>

## FNiagaraSystemToolkitModeBase::OnSummaryViewEditorClosed

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 1145 · function

```
void FNiagaraSystemToolkitModeBase::OnSummaryViewEditorClosed(TSharedRef<SDockTab> DockTab) const
```

Передаёт управление SummaryViewContainer->SetContent с аргументами SNullWidget::NullWidget. Сам вызов записан как отдельная инструкция.

AST · строки 1145–1148

```
1147 Вызывает SummaryViewContainer->SetContent(SNullWidget::NullWidget)
```

<a id="sym-388261"></a>

## FNiagaraSystemToolkitModeBase::SummonScratchPadScriptHierarchyEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 1150 · function

```
FReply FNiagaraSystemToolkitModeBase::SummonScratchPadScriptHierarchyEditor()
```

AST · строки 1150–1154

```
1152 Вызывает SystemToolkit.Pin()->GetTabManager()->TryInvokeTab(ScratchPadHierarchyEditorTabID)
1153 Возвращает FReply::Handled()
```

<a id="sym-388262"></a>

## FNiagaraSystemToolkitModeBase::CreateScratchPadHierarchyWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 1156 · function

```
TSharedRef<SWidget> FNiagaraSystemToolkitModeBase::CreateScratchPadHierarchyWidget()
```

AST · строки 1156–1182

```
1158 Объявляет — TSharedPtr<FNiagaraScratchPadScriptViewModel> ActiveScratchPadViewModel = SystemToolkit.Pin()->GetSystemViewModel()->GetScriptScratchPadViewModel()->GetActiveScriptViewModel();
1160 Записывает в ActiveScratchPadViewModel значение SystemToolkit.Pin()->GetSystemViewModel()->GetDocumentViewModel()->GetActiveScratchPadViewModelIfSet()
1162 Объявляет — TSharedPtr<SWidget> ContentWidget = SNullWidget::NullWidget;
1163 Если (ActiveScratchPadViewModel.IsValid())
1165   Объявляет — UNiagaraScriptParametersHierarchyViewModel* ScriptHierarchyViewModel = ActiveScratchPadViewModel->GetHierarchyViewModel();
1167   Записывает в ContentWidget значение SNew(SDataHierarchyEditor, ScriptHierarchyViewModel) .OnGenerateRowContentWidget_Static(&FNiagaraEditorUtilities::HierarchyEditor::Scripts::GenerateRowContentForScriptParameterHierarchyEditor)
1171 Иначе
1173   Записывает в ContentWidget значение SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock).Text(LOCTEXT("ScratchPadHierarchyEditorInvalidSelection", "Please select a scratch pad.")) ]
1181 Возвращает ContentWidget.ToSharedRef()
```

<a id="sym-388263"></a>

## FNiagaraSystemToolkitModeBase::UpdateScratchPadActiveScriptChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 1184 · function

```
void FNiagaraSystemToolkitModeBase::UpdateScratchPadActiveScriptChanged(TSharedPtr<SDockTab> DockTab)
```

AST · строки 1184–1196

```
1186 Если (SystemToolkit.Pin()->GetTabManager()->FindExistingLiveTab(ScratchPadHierarchyEditorTabID).IsValid() && ScratchPadHierarchyContainer.IsValid())
1188   Объявляет — TSharedPtr<FNiagaraScratchPadScriptViewModel> ActiveScratchPadViewModel = SystemToolkit.Pin()->GetSystemViewModel()->GetDocumentViewModel()->GetActiveScratchPadViewModelIfSet();
1189   Если (LastActiveScratchPadViewModel != ActiveScratchPadViewModel)
1191     Вызывает ScratchPadHierarchyContainer->SetContent(CreateScratchPadHierarchyWidget())
1194   Записывает в LastActiveScratchPadViewModel значение ActiveScratchPadViewModel
```

<a id="sym-388264"></a>

## FNiagaraSystemToolkitModeBase::OnScratchPadHierarchyEditorClosed

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 1198 · function

```
void FNiagaraSystemToolkitModeBase::OnScratchPadHierarchyEditorClosed(TSharedRef<SDockTab> DockTab)
```

Передаёт управление ScratchPadHierarchyContainer->SetContent с аргументами SNullWidget::NullWidget. Сам вызов записан как отдельная инструкция.

AST · строки 1198–1201

```
1200 Вызывает ScratchPadHierarchyContainer->SetContent(SNullWidget::NullWidget)
```

<a id="sym-388265"></a>

## FNiagaraSystemToolkitModeBase::GetSummonScratchPadHierarchyEditorButtonVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 1203 · function

```
EVisibility FNiagaraSystemToolkitModeBase::GetSummonScratchPadHierarchyEditorButtonVisibility() const
```

AST · строки 1203–1206

```
1205 Возвращает SystemToolkit.Pin()->GetSystemViewModel()->GetDocumentViewModel()->GetActiveScratchPadViewModelIfSet() != nullptr ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-388266"></a>

## FNiagaraSystemToolkitModeBase::SpawnTab_SummaryViewEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 1208 · function

```
TSharedRef<SDockTab> FNiagaraSystemToolkitModeBase::SpawnTab_SummaryViewEditor(const FSpawnTabArgs & Args)
```

AST · строки 1208–1233

```
1210 Вызывает check(Args.GetTabId().TabType == EmitterSummaryViewEditorTabID)
1212 Если (UpdateSummaryViewHandle.IsValid())
1214   Вызывает SystemToolkit.Pin()->GetSystemViewModel()->GetSelectionViewModel()->OnEmitterHandleIdSelectionChanged().Remove(UpdateSummaryViewHandle)
1217 Если (SystemToolkit.Pin()->GetSystemViewModel()->GetEditMode() == ENiagaraSystemViewModelEditMode::SystemAsset)
1219   Записывает в UpdateSummaryViewHandle значение SystemToolkit.Pin()->GetSystemViewModel()->GetSelectionViewModel()->OnEmitterHandleIdSelectionChanged().AddSP(this, &FNiagaraSystemToolkitModeBase::UpdateSummaryViewOnSelectionChanged)
1222 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .OnTabClosed(this, &FNiagaraSystemToolkitModeBase::OnSummaryViewEditorClosed) .Label(LOCTEXT("SummaryViewHierarchyTitle", "Edit Summary View")) [ SAssignNew(SummaryViewContainer, SBox) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("SummaryView"))) ];
1230 Вызывает SummaryViewContainer->SetContent(CreateSummaryViewWidget())
1232 Возвращает SpawnedTab
```

<a id="sym-388267"></a>

## FNiagaraSystemToolkitModeBase::SpawnTab_ScratchPadHierarchyEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.cpp, строка 1235 · function

```
TSharedRef<SDockTab> FNiagaraSystemToolkitModeBase::SpawnTab_ScratchPadHierarchyEditor(const FSpawnTabArgs & Args)
```

AST · строки 1235–1260

```
1237 Вызывает check(Args.GetTabId().TabType == ScratchPadHierarchyEditorTabID)
1239 Если (UpdateScratchPadScriptHierarchyHandle.IsValid())
1241   Вызывает SystemToolkit.Pin()->GetSystemViewModel()->GetDocumentViewModel()->OnActiveDocumentChanged().Remove(UpdateScratchPadScriptHierarchyHandle)
1244 Записывает в UpdateScratchPadScriptHierarchyHandle значение SystemToolkit.Pin()->GetSystemViewModel()->GetDocumentViewModel()->OnActiveDocumentChanged().AddSP(this, &FNiagaraSystemToolkitModeBase::UpdateScratchPadActiveScriptChanged)
1246 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .OnTabClosed(this, &FNiagaraSystemToolkitModeBase::OnScratchPadHierarchyEditorClosed) .Label(LOCTEXT("ScratchPadHierarchyTitle", "Edit Hierarchy")) [ SAssignNew(ScratchPadHierarchyContainer, SBox) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("ScratchPadHierarchy"))) ];
1254 Объявляет — TSharedPtr<FNiagaraScratchPadScriptViewModel> ActiveScratchPadViewModel = SystemToolkit.Pin()->GetSystemViewModel()->GetDocumentViewModel()->GetActiveScratchPadViewModelIfSet();
1255 Записывает в LastActiveScratchPadViewModel значение ActiveScratchPadViewModel
1257 Вызывает ScratchPadHierarchyContainer->SetContent(CreateScratchPadHierarchyWidget())
1259 Возвращает SpawnedTab
```

<a id="sym-388268"></a>

## FNiagaraSystemToolkitMode_Default::FNiagaraSystemToolkitMode_Default

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Default.cpp, строка 18 · function

```
FNiagaraSystemToolkitMode_Default::FNiagaraSystemToolkitMode_Default(TWeakPtr<FNiagaraSystemToolkit> InSystemToolkit)
```

AST · строки 18–88

```
18 Инициализирует — : FNiagaraSystemToolkitModeBase(FNiagaraSystemToolkitModeBase::DefaultModeName, InSystemToolkit)
20 Записывает в TabLayout значение FTabManager::NewLayout("Standalone_Niagara_System_Layout_v30") ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.33f) ->Split( // Left top FTabManager::NewStack() ->AddTab(ViewportTabID, ETabState::OpenedTab) ) ->Split( // Left sidebar FTabManager::NewStack() ->AddTab(SystemParametersTabID, ETabState::OpenedTab) ->AddTab(UserParametersTabID, ETabState::OpenedTab) ->AddTab(ScratchPadScriptsTabID, ETabState::OpenedTab) ->SetForegroundTab(SystemParametersTabID) ) ) ->SetSizeCoefficient(0.33f) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Vertical) ->Split( // Center top FTabManager::NewStack() ->AddTab(SystemOverviewTabID, ETabState::OpenedTab) ->AddTab("Document", ETabState::ClosedTab) ->AddTab(BakerTabID, ETabState::ClosedTab) ->SetForegroundTab(SystemOverviewTabID) ) ->Split( // center bottom FTabManager::NewStack() ->SetSizeCoefficient(0.33f) ->AddTab(SequencerTabID, ETabState::OpenedTab) ->AddTab(CurveEditorTabID, ETabState::OpenedTab) ->AddTab(MessageLogTabID, ETabState::OpenedTab) ->AddTab(ScriptStatsTabID, ETabState::OpenedTab) ->SetForegroundTab(SequencerTabID) ) ) ->Split ( // Right FTabManager::NewStack() ->SetSizeCoefficient(0.33f) ->AddTab(DetailsTabID, ETabState::OpenedTab) ->AddTab(SelectedEmitterGraphTabID, ETabState::ClosedTab) ->AddTab(SystemScriptTabID, ETabState::ClosedTab) ->AddTab(PreviewSettingsTabId, ETabState::ClosedTab) ->AddTab(GeneratedCodeTabID, ETabState::ClosedTab) ) ) )
83 Объявляет — const UNiagaraEditorSettings* NiagaraEditorSettings = GetDefault<UNiagaraEditorSettings>();
84 Вызывает NiagaraEditorSettings->ExternalExtendLayoutForAsset(LayoutExtender.ToSharedRef(), SystemToolkit.Pin()->GetSystemViewModel()->GetSystem())
85 Вызывает TabLayout->ProcessExtensions(*LayoutExtender.Get())
87 Вызывает ExtendToolbar()
```

<a id="sym-388269"></a>

## FNiagaraSystemToolkitMode_Default::ExtendToolbar

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Default.cpp, строка 90 · function

```
void FNiagaraSystemToolkitMode_Default::ExtendToolbar()
```

AST · строки 90–381

```
92 Операция — struct Local { static TSharedRef<SWidget> FillSimulationOptionsMenu(FNiagaraSystemToolkit* Toolkit) { FMenuBuilder MenuBuilder(true, Toolkit->GetToolkitCommands()); MenuBuilder.AddMenuEntry(FNiagaraEditorCommands::Get().ToggleAutoPlay); MenuBuilder.AddMenuEntry(FNiagaraEditorCommands::Get().ToggleResetSimulationOnChange); MenuBuilder.AddMenuEntry(FNiagaraEditorCommands::Get().ToggleResimulateOnChangeWhilePaused); MenuBuilder.AddMenuEntry(FNiagaraEditorCommands::Get().ToggleResetDependentSystems); return MenuBuilder.MakeWidget(); } static TSharedRef<SWidget> FillDebugOptionsMenu(FNiagaraSystemToolkit* Toolkit) { FMenuBuilder MenuBuilder(true, Toolkit->GetToolkitCommands()); #if WITH_NIAGARA_DEBUGGER MenuBuilder.AddMenuEntry(FNiagaraEditorCommands::Get().OpenDebugHUD); MenuBuilder.AddMenuEntry(FNiagaraEditorCommands::Get().OpenDebugOutliner); #endif MenuBuilder.AddMenuEntry(FNiagaraEditorCommands::Get().OpenAttributeSpreadsheet); return MenuBuilder.MakeWidget(); } static TSharedRef<SWidget> FillSettingsMenu(FNiagaraSystemToolkit* Toolkit) { FMenuBuilder MenuBuilder(true, Toolkit->GetToolkitCommands()); if (FProperty* AutoPlayProperty = UNiagaraEditorSettings::StaticClass()->FindPropertyByName("bAutoPlay")) { MenuBuilder.AddMenuEntry( AutoPlayProperty->GetDisplayNameText(), AutoPlayProperty->GetToolTipText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( []() { UNiagaraEditorSettings* EditorSettings = GetMutableDefault<UNiagaraEditorSettings>(); EditorSettings->SetAutoPlay(!EditorSettings->GetAutoPlay()); } ), FCanExecuteAction(), FIsActionChecked::CreateLambda( []() -> bool { return GetDefault<UNiagaraEditorSettings>()->GetAutoPlay(); } ) ), NAME_None, EUserInterfaceActionType::ToggleButton ); } return MenuBuilder.MakeWidget(); } static void FillToolbar(FToolBarBuilder& ToolbarBuilder, FNiagaraSystemToolkit* Toolkit) { ToolbarBuilder.BeginSection("Apply"); { if (Toolkit->HasEmitter()) { ToolbarBuilder.AddToolBarButton(FNiagaraEditorCommands::Get().Apply, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "AssetEditor.Apply"), FName(TEXT("ApplyNiagaraEmitter"))); } ToolbarBuilder.AddToolBarButton(FNiagaraEditorCommands::Get().ApplyScratchPadChanges, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FNiagaraEditorStyle::Get().GetStyleSetName(), "NiagaraEditor.ApplyScratchPadChanges"), FName(TEXT("ApplyScratchPadChanges"))); } ToolbarBuilder.EndSection(); ToolbarBuilder.BeginSection("Compile"); { ToolbarBuilder.AddToolBarButton(FNiagaraEditorCommands::Get().Compile, NAME_None, TAttribute<FText>(), TAttribute<FText>(Toolkit, &FNiagaraSystemToolkit::GetCompileStatusTooltip), TAttribute<FSlateIcon>(Toolkit, &FNiagaraSystemToolkit::GetCompileStatusImage), FName(TEXT("CompileNiagaraSystem"))); ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateRaw(Toolkit, &FNiagaraSystemToolkit::GenerateCompileMenuContent), LOCTEXT("BuildCombo_Label", "Auto-Compile Options"), LOCTEXT("BuildComboToolTip", "Auto-Compile options menu"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Build"), true); } ToolbarBuilder.EndSection(); ToolbarBuilder.BeginSection("NiagaraThumbnail"); { ToolbarBuilder.AddToolBarButton(FNiagaraEditorCommands::Get().SaveThumbnailImage, NAME_None, LOCTEXT("GenerateThumbnail", "Thumbnail"), LOCTEXT("GenerateThumbnailTooltip","Generate a thumbnail image."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "AssetEditor.SaveThumbnail")); } ToolbarBuilder.EndSection(); ToolbarBuilder.BeginSection("NiagaraPreviewOptions"); { ToolbarBuilder.AddToolBarButton(FNiagaraEditorCommands::Get().ToggleBounds, NAME_None, LOCTEXT("ShowBounds", "Bounds"), LOCTEXT("ShowBoundsTooltip", "Show the bounds for the scene."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "AssetEditor.ToggleShowBounds")); ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateRaw(Toolkit, &FNiagaraSystemToolkit::GenerateBoundsMenuContent, Toolkit->GetToolkitCommands()), LOCTEXT("BoundsMenuCombo_Label", "Bounds Options"), LOCTEXT("BoundsMenuCombo_ToolTip", "Bounds options"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "AssetEditor.ToggleShowBounds"), true ); } ToolbarBuilder.EndSection(); #if STATS ToolbarBuilder.BeginSection("NiagaraStatisticsOptions"); { ToolbarBuilder.AddToolBarButton(FNiagaraEditorCommands::Get().ToggleStatPerformance, NAME_None, LOCTEXT("NiagaraShowPerformance", "Performance"), LOCTEXT("NiagaraShowPerformanceTooltip", "Show runtime performance for particle scripts."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "AssetEditor.ToggleStats")); ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateRaw(Toolkit, &FNiagaraSystemToolkit::GenerateStatConfigMenuContent, Toolkit->GetToolkitCommands()), FText(), LOCTEXT("NiagaraShowPerformanceCombo_ToolTip", "Runtime performance options"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "AssetEditor.ToggleStats"), true); ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateStatic(Local::FillDebugOptionsMenu, Toolkit), LOCTEXT("DebugOptions", "Debug"), LOCTEXT("DebugOptionsTooltip", "Debug options"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Debug") ); } ToolbarBuilder.EndSection(); #endif ToolbarBuilder.BeginSection("PlaybackOptions"); { ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateStatic(Local::FillSimulationOptionsMenu, Toolkit), LOCTEXT("SimulationOptions", "Simulation"), LOCTEXT("SimulationOptionsTooltip", "Simulation options"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "AssetEditor.Simulate") ); } ToolbarBuilder.EndSection(); ToolbarBuilder.BeginSection("Baker"); { FUIAction BakerToggleAction( FExecuteAction::CreateLambda( [TabManager = Toolkit->GetTabManager()]() { TSharedPtr<SDockTab> ExistingTab = TabManager->FindExistingLiveTab(FNiagaraSystemToolkitModeBase::BakerTabID); if (ExistingTab) { ExistingTab->RequestCloseTab(); } else { TabManager->TryInvokeTab(FNiagaraSystemToolkitModeBase::BakerTabID); } } ), nullptr, FIsActionChecked::CreateLambda( [TabManager = Toolkit->GetTabManager()]() { return TabManager->FindExistingLiveTab(FNiagaraSystemToolkitModeBase::BakerTabID).IsValid(); } ) ); ToolbarBuilder.AddToolBarButton( BakerToggleAction, NAME_None, LOCTEXT("BakerLabel", "Baker"), LOCTEXT("BakerTooltip", "Toggles the baker tab."), FSlateIcon(FNiagaraEditorStyle::Get().GetStyleSetName(), "NiagaraEditor.BakerIcon"), EUserInterfaceActionType::ToggleButton ); } ToolbarBuilder.EndSection(); ToolbarBuilder.BeginSection("Scalability"); { FUIAction ScalabilityToggleAction(FExecuteAction::CreateRaw(Toolkit, &FNiagaraSystemToolkit::SetCurrentMode, FNiagaraSystemToolkitModeBase::ScalabilityModeName)); ScalabilityToggleAction.GetActionCheckState = FGetActionCheckState::CreateLambda([Toolkit]() { return Toolkit->GetCurrentMode() == FNiagaraSystemToolkitModeBase::ScalabilityModeName ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }); ToolbarBuilder.AddToolBarButton( ScalabilityToggleAction, NAME_None, LOCTEXT("ScalabilityLabel", "Scalability"), LOCTEXT("ScalabilityTooltip", "Turn on scalability mode to optimize your effects for various platforms and quality settings."), FSlateIcon(FNiagaraEditorStyle::Get().GetStyleSetName(), "NiagaraEditor.Scalability"), EUserInterfaceActionType::ToggleButton ); } ToolbarBuilder.EndSection(); if (Toolkit->HasEmitter()) { ToolbarBuilder.BeginSection("Versioning"); { ToolbarBuilder.AddToolBarButton(FNiagaraEditorCommands::Get().EmitterVersioning, NAME_None, TAttribute<FText>(Toolkit, &FNiagaraSystemToolkit::GetVersionButtonLabel), LOCTEXT("NiagaraShowModuleVersionsTooltip", "Manage different versions of this emitter."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Versions")); FUIAction DropdownAction; DropdownAction.IsActionVisibleDelegate = FIsActionButtonVisible::CreateLambda([Toolkit]() { return Toolkit->GetEmitterVersions().Num() > 1; }); ToolbarBuilder.AddComboButton( DropdownAction, FOnGetContent::CreateRaw(Toolkit, &FNiagaraSystemToolkit::GenerateVersioningDropdownMenu, Toolkit->GetToolkitCommands()), FText(), LOCTEXT("NiagaraShowVersions_ToolTip", "Select version to edit"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Versions"), true); } ToolbarBuilder.EndSection(); } ToolbarBuilder.BeginSection("Settings"); { ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateStatic(Local::FillSettingsMenu, Toolkit), FText(), LOCTEXT("NiagaraEditorGlobalSettings", "Niagara Editor Settings"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "DetailsView.ViewOptions") ); } ToolbarBuilder.EndSection(); if (GbShowNiagaraDeveloperWindows != 0) { // a simple ticker to visually see how fast the ui is ticking and to see any hitches due to stack actions ToolbarBuilder.AddSeparator(); ToolbarBuilder.AddWidget(SNew(STextBlock) .Margin(FMargin(5, 10, 0, 0)) .ColorAndOpacity_Lambda([]() { static int32 Counter = 0; Counter = (Counter + 1) % 255; return FLinearColor::MakeFromHSV8(Counter, 192, 255); }) .Text_Lambda([]() { static int32 Counter = 0; Counter = (Counter + 1) % 16; switch (Counter / 2) { default: case 0: return FText::FromString(".oO     "); case 1: return FText::FromString(" .oO    "); case 2: return FText::FromString("  .oO   "); case 3: return FText::FromString("   .oO  "); case 4: return FText::FromString("    .oO "); case 5: return FText::FromString("     .oO"); case 6: return FText::FromString("O     .o"); case 7: return FText::FromString("oO     ."); } })); } } }
370 Вызывает ToolbarExtender->AddToolBarExtension( "Asset", EExtensionHook::After, SystemToolkit.Pin()->GetToolkitCommands(), FToolBarExtensionDelegate::CreateStatic(&Local::FillToolbar, SystemToolkit.Pin().Get()) )
```

<a id="sym-388270"></a>

## FNiagaraSystemToolkitMode_Default::ExtendToolbar::Local::FillSimulationOptionsMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Default.cpp, строка 94 · function

```
TSharedRef<SWidget> FNiagaraSystemToolkitMode_Default::ExtendToolbar::Local::FillSimulationOptionsMenu(FNiagaraSystemToolkit * Toolkit)
```

AST · строки 94–102

```
96 Объявляет — FMenuBuilder MenuBuilder(true, Toolkit->GetToolkitCommands());
97 Вызывает MenuBuilder.AddMenuEntry(FNiagaraEditorCommands::Get().ToggleAutoPlay)
98 Вызывает MenuBuilder.AddMenuEntry(FNiagaraEditorCommands::Get().ToggleResetSimulationOnChange)
99 Вызывает MenuBuilder.AddMenuEntry(FNiagaraEditorCommands::Get().ToggleResimulateOnChangeWhilePaused)
100 Вызывает MenuBuilder.AddMenuEntry(FNiagaraEditorCommands::Get().ToggleResetDependentSystems)
101 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-388271"></a>

## FNiagaraSystemToolkitMode_Default::ExtendToolbar::Local::FillDebugOptionsMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Default.cpp, строка 104 · function

```
TSharedRef<SWidget> FNiagaraSystemToolkitMode_Default::ExtendToolbar::Local::FillDebugOptionsMenu(FNiagaraSystemToolkit * Toolkit)
```

AST · строки 104–114

```
106 Объявляет — FMenuBuilder MenuBuilder(true, Toolkit->GetToolkitCommands());
108 Ветка препроцессора — #if WITH_NIAGARA_DEBUGGER
109   Вызывает MenuBuilder.AddMenuEntry(FNiagaraEditorCommands::Get().OpenDebugHUD)
110   Вызывает MenuBuilder.AddMenuEntry(FNiagaraEditorCommands::Get().OpenDebugOutliner)
112 Вызывает MenuBuilder.AddMenuEntry(FNiagaraEditorCommands::Get().OpenAttributeSpreadsheet)
113 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-388272"></a>

## FNiagaraSystemToolkitMode_Default::ExtendToolbar::Local::FillSettingsMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Default.cpp, строка 116 · function

```
TSharedRef<SWidget> FNiagaraSystemToolkitMode_Default::ExtendToolbar::Local::FillSettingsMenu(FNiagaraSystemToolkit * Toolkit)
```

AST · строки 116–147

```
118 Объявляет — FMenuBuilder MenuBuilder(true, Toolkit->GetToolkitCommands());
119 Если (FProperty* AutoPlayProperty = UNiagaraEditorSettings::StaticClass()->FindPropertyByName("bAutoPlay"))
121   Вызывает MenuBuilder.AddMenuEntry( AutoPlayProperty->GetDisplayNameText(), AutoPlayProperty->GetToolTipText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( []() { UNiagaraEditorSettings* EditorSettings = GetMutableDefault<UNiagaraEditorSettings>(); EditorSettings->SetAutoPlay(!EditorSettings->GetAutoPlay()); } ), FCanExecuteAction(), FIsActionChecked::CreateLambda( []() -> bool { return GetDefault<UNiagaraEditorSettings>()->GetAutoPlay(); } ) ), NAME_None, EUserInterfaceActionType::ToggleButton )
146 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-388273"></a>

## FNiagaraSystemToolkitMode_Default::ExtendToolbar::Local::FillSettingsMenu::__anonaee6cf2a0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Default.cpp, строка 128 · function

```
FNiagaraSystemToolkitMode_Default::ExtendToolbar::Local::FillSettingsMenu::__anonaee6cf2a0102()
```

Лямбда AST · строки 128–131

```
127 Захват лямбды — []
129 Объявляет — UNiagaraEditorSettings* EditorSettings = GetMutableDefault<UNiagaraEditorSettings>();
130 Вызывает EditorSettings->SetAutoPlay(!EditorSettings->GetAutoPlay())
```

<a id="sym-388274"></a>

## FNiagaraSystemToolkitMode_Default::ExtendToolbar::Local::FillSettingsMenu::__anonaee6cf2a0202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Default.cpp, строка 136 · function

```
bool FNiagaraSystemToolkitMode_Default::ExtendToolbar::Local::FillSettingsMenu::__anonaee6cf2a0202()
```

Лямбда AST · строки 136–138

```
135 Захват лямбды — []
137 Возвращает GetDefault<UNiagaraEditorSettings>()->GetAutoPlay()
```

<a id="sym-388275"></a>

## FNiagaraSystemToolkitMode_Default::ExtendToolbar::Local::FillToolbar

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Default.cpp, строка 149 · function

```
void FNiagaraSystemToolkitMode_Default::ExtendToolbar::Local::FillToolbar(FToolBarBuilder & ToolbarBuilder,FNiagaraSystemToolkit * Toolkit)
```

AST · строки 149–367

```
151 Вызывает ToolbarBuilder.BeginSection("Apply")
153 Если (Toolkit->HasEmitter())
155   Вызывает ToolbarBuilder.AddToolBarButton(FNiagaraEditorCommands::Get().Apply, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "AssetEditor.Apply"), FName(TEXT("ApplyNiagaraEmitter")))
160 Вызывает ToolbarBuilder.AddToolBarButton(FNiagaraEditorCommands::Get().ApplyScratchPadChanges, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FNiagaraEditorStyle::Get().GetStyleSetName(), "NiagaraEditor.ApplyScratchPadChanges"), FName(TEXT("ApplyScratchPadChanges")))
165 Вызывает ToolbarBuilder.EndSection()
166 Вызывает ToolbarBuilder.BeginSection("Compile")
168 Вызывает ToolbarBuilder.AddToolBarButton(FNiagaraEditorCommands::Get().Compile, NAME_None, TAttribute<FText>(), TAttribute<FText>(Toolkit, &FNiagaraSystemToolkit::GetCompileStatusTooltip), TAttribute<FSlateIcon>(Toolkit, &FNiagaraSystemToolkit::GetCompileStatusImage), FName(TEXT("CompileNiagaraSystem")))
174 Вызывает ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateRaw(Toolkit, &FNiagaraSystemToolkit::GenerateCompileMenuContent), LOCTEXT("BuildCombo_Label", "Auto-Compile Options"), LOCTEXT("BuildComboToolTip", "Auto-Compile options menu"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Build"), true)
182 Вызывает ToolbarBuilder.EndSection()
184 Вызывает ToolbarBuilder.BeginSection("NiagaraThumbnail")
186 Вызывает ToolbarBuilder.AddToolBarButton(FNiagaraEditorCommands::Get().SaveThumbnailImage, NAME_None, LOCTEXT("GenerateThumbnail", "Thumbnail"), LOCTEXT("GenerateThumbnailTooltip","Generate a thumbnail image."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "AssetEditor.SaveThumbnail"))
191 Вызывает ToolbarBuilder.EndSection()
193 Вызывает ToolbarBuilder.BeginSection("NiagaraPreviewOptions")
195 Вызывает ToolbarBuilder.AddToolBarButton(FNiagaraEditorCommands::Get().ToggleBounds, NAME_None, LOCTEXT("ShowBounds", "Bounds"), LOCTEXT("ShowBoundsTooltip", "Show the bounds for the scene."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "AssetEditor.ToggleShowBounds"))
199 Вызывает ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateRaw(Toolkit, &FNiagaraSystemToolkit::GenerateBoundsMenuContent, Toolkit->GetToolkitCommands()), LOCTEXT("BoundsMenuCombo_Label", "Bounds Options"), LOCTEXT("BoundsMenuCombo_ToolTip", "Bounds options"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "AssetEditor.ToggleShowBounds"), true )
208 Вызывает ToolbarBuilder.EndSection()
210 Ветка препроцессора — #if STATS
211   Вызывает ToolbarBuilder.BeginSection("NiagaraStatisticsOptions")
213   Вызывает ToolbarBuilder.AddToolBarButton(FNiagaraEditorCommands::Get().ToggleStatPerformance, NAME_None, LOCTEXT("NiagaraShowPerformance", "Performance"), LOCTEXT("NiagaraShowPerformanceTooltip", "Show runtime performance for particle scripts."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "AssetEditor.ToggleStats"))
217   Вызывает ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateRaw(Toolkit, &FNiagaraSystemToolkit::GenerateStatConfigMenuContent, Toolkit->GetToolkitCommands()), FText(), LOCTEXT("NiagaraShowPerformanceCombo_ToolTip", "Runtime performance options"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "AssetEditor.ToggleStats"), true)
224   Вызывает ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateStatic(Local::FillDebugOptionsMenu, Toolkit), LOCTEXT("DebugOptions", "Debug"), LOCTEXT("DebugOptionsTooltip", "Debug options"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Debug") )
232   Вызывает ToolbarBuilder.EndSection()
235 Вызывает ToolbarBuilder.BeginSection("PlaybackOptions")
237 Вызывает ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateStatic(Local::FillSimulationOptionsMenu, Toolkit), LOCTEXT("SimulationOptions", "Simulation"), LOCTEXT("SimulationOptionsTooltip", "Simulation options"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "AssetEditor.Simulate") )
245 Вызывает ToolbarBuilder.EndSection()
247 Вызывает ToolbarBuilder.BeginSection("Baker")
249 Объявляет — FUIAction BakerToggleAction( FExecuteAction::CreateLambda( [TabManager = Toolkit->GetTabManager()]() { TSharedPtr<SDockTab> ExistingTab = TabManager->FindExistingLiveTab(FNiagaraSystemToolkitModeBase::BakerTabID); if (ExistingTab) { ExistingTab->RequestCloseTab(); } else { TabManager->TryInvokeTab(FNiagaraSystemToolkitModeBase::BakerTabID); } } ), nullptr, FIsActionChecked::CreateLambda( [TabManager = Toolkit->GetTabManager()]() { return TabManager->FindExistingLiveTab(FNiagaraSystemToolkitModeBase::BakerTabID).IsValid(); } ) );
273 Вызывает ToolbarBuilder.AddToolBarButton( BakerToggleAction, NAME_None, LOCTEXT("BakerLabel", "Baker"), LOCTEXT("BakerTooltip", "Toggles the baker tab."), FSlateIcon(FNiagaraEditorStyle::Get().GetStyleSetName(), "NiagaraEditor.BakerIcon"), EUserInterfaceActionType::ToggleButton )
282 Вызывает ToolbarBuilder.EndSection()
284 Вызывает ToolbarBuilder.BeginSection("Scalability")
286 Объявляет — FUIAction ScalabilityToggleAction(FExecuteAction::CreateRaw(Toolkit, &FNiagaraSystemToolkit::SetCurrentMode, FNiagaraSystemToolkitModeBase::ScalabilityModeName));
287 Записывает в ScalabilityToggleAction.GetActionCheckState значение FGetActionCheckState::CreateLambda([Toolkit]() { return Toolkit->GetCurrentMode() == FNiagaraSystemToolkitModeBase::ScalabilityModeName ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; })
292 Вызывает ToolbarBuilder.AddToolBarButton( ScalabilityToggleAction, NAME_None, LOCTEXT("ScalabilityLabel", "Scalability"), LOCTEXT("ScalabilityTooltip", "Turn on scalability mode to optimize your effects for various platforms and quality settings."), FSlateIcon(FNiagaraEditorStyle::Get().GetStyleSetName(), "NiagaraEditor.Scalability"), EUserInterfaceActionType::ToggleButton )
301 Вызывает ToolbarBuilder.EndSection()
303 Если (Toolkit->HasEmitter())
305   Вызывает ToolbarBuilder.BeginSection("Versioning")
307   Вызывает ToolbarBuilder.AddToolBarButton(FNiagaraEditorCommands::Get().EmitterVersioning, NAME_None, TAttribute<FText>(Toolkit, &FNiagaraSystemToolkit::GetVersionButtonLabel), LOCTEXT("NiagaraShowModuleVersionsTooltip", "Manage different versions of this emitter."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Versions"))
312   Объявляет — FUIAction DropdownAction;
313   Записывает в DropdownAction.IsActionVisibleDelegate значение FIsActionButtonVisible::CreateLambda([Toolkit]() { return Toolkit->GetEmitterVersions().Num() > 1; })
314   Вызывает ToolbarBuilder.AddComboButton( DropdownAction, FOnGetContent::CreateRaw(Toolkit, &FNiagaraSystemToolkit::GenerateVersioningDropdownMenu, Toolkit->GetToolkitCommands()), FText(), LOCTEXT("NiagaraShowVersions_ToolTip", "Select version to edit"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Versions"), true)
322   Вызывает ToolbarBuilder.EndSection()
325 Вызывает ToolbarBuilder.BeginSection("Settings")
327 Вызывает ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateStatic(Local::FillSettingsMenu, Toolkit), FText(), LOCTEXT("NiagaraEditorGlobalSettings", "Niagara Editor Settings"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "DetailsView.ViewOptions") )
335 Вызывает ToolbarBuilder.EndSection()
337 Если (GbShowNiagaraDeveloperWindows != 0)
340   Вызывает ToolbarBuilder.AddSeparator()
341   Вызывает ToolbarBuilder.AddWidget(SNew(STextBlock) .Margin(FMargin(5, 10, 0, 0)) .ColorAndOpacity_Lambda([]() { static int32 Counter = 0; Counter = (Counter + 1) % 255; return FLinearColor::MakeFromHSV8(Counter, 192, 255); }) .Text_Lambda([]() { static int32 Counter = 0; Counter = (Counter + 1) % 16; switch (Counter / 2) { default: case 0: return FText::FromString(".oO     "); case 1: return FText::FromString(" .oO    "); case 2: return FText::FromString("  .oO   "); case 3: return FText::FromString("   .oO  "); case 4: return FText::FromString("    .oO "); case 5: return FText::FromString("     .oO"); case 6: return FText::FromString("O     .o"); case 7: return FText::FromString("oO     ."); } }))
```

<a id="sym-388276"></a>

## FNiagaraSystemToolkitMode_Default::ExtendToolbar::Local::FillToolbar::__anonaee6cf2a0302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Default.cpp, строка 252 · function

```
FNiagaraSystemToolkitMode_Default::ExtendToolbar::Local::FillToolbar::__anonaee6cf2a0302()
```

Лямбда AST · строки 252–262

```
251 Захват лямбды — [TabManager = Toolkit->GetTabManager()]
253 Объявляет — TSharedPtr<SDockTab> ExistingTab = TabManager->FindExistingLiveTab(FNiagaraSystemToolkitModeBase::BakerTabID);
254 Если (ExistingTab)
256   Вызывает ExistingTab->RequestCloseTab()
258 Иначе
260   Вызывает TabManager->TryInvokeTab(FNiagaraSystemToolkitModeBase::BakerTabID)
```

<a id="sym-388277"></a>

## FNiagaraSystemToolkitMode_Default::ExtendToolbar::Local::FillToolbar::__anonaee6cf2a0402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Default.cpp, строка 267 · function

```
FNiagaraSystemToolkitMode_Default::ExtendToolbar::Local::FillToolbar::__anonaee6cf2a0402()
```

Лямбда AST · строки 267–269

```
266 Захват лямбды — [TabManager = Toolkit->GetTabManager()]
268 Возвращает TabManager->FindExistingLiveTab(FNiagaraSystemToolkitModeBase::BakerTabID).IsValid()
```

<a id="sym-388278"></a>

## FNiagaraSystemToolkitMode_Default::ExtendToolbar::Local::FillToolbar::__anonaee6cf2a0502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Default.cpp, строка 288 · function

```
FNiagaraSystemToolkitMode_Default::ExtendToolbar::Local::FillToolbar::__anonaee6cf2a0502()
```

Лямбда AST · строки 288–290

```
287 Захват лямбды — [Toolkit]
289 Возвращает Toolkit->GetCurrentMode() == FNiagaraSystemToolkitModeBase::ScalabilityModeName ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-388279"></a>

## FNiagaraSystemToolkitMode_Default::ExtendToolbar::Local::FillToolbar::__anonaee6cf2a0602

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Default.cpp, строка 313 · function

```
FNiagaraSystemToolkitMode_Default::ExtendToolbar::Local::FillToolbar::__anonaee6cf2a0602()
```

Лямбда AST · строки 313–313

```
313 Захват лямбды — [Toolkit]
313 Возвращает Toolkit->GetEmitterVersions().Num() > 1
```

<a id="sym-388280"></a>

## FNiagaraSystemToolkitMode_Default::ExtendToolbar::Local::FillToolbar::__anonaee6cf2a0702

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Default.cpp, строка 344 · function

```
FNiagaraSystemToolkitMode_Default::ExtendToolbar::Local::FillToolbar::__anonaee6cf2a0702()
```

Лямбда AST · строки 344–348

```
343 Захват лямбды — []
345 Объявляет — static int32 Counter = 0;
346 Записывает в Counter значение (Counter + 1) % 255
347 Возвращает FLinearColor::MakeFromHSV8(Counter, 192, 255)
```

<a id="sym-388281"></a>

## FNiagaraSystemToolkitMode_Default::ExtendToolbar::Local::FillToolbar::__anonaee6cf2a0802

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Default.cpp, строка 350 · function

```
FNiagaraSystemToolkitMode_Default::ExtendToolbar::Local::FillToolbar::__anonaee6cf2a0802()
```

Лямбда AST · строки 350–365

```
349 Захват лямбды — []
351 Объявляет — static int32 Counter = 0;
352 Записывает в Counter значение (Counter + 1) % 16
353 Выбор ветви — switch (Counter / 2)
355   Ветка default
356   Ветка 0
356     Возвращает FText::FromString(".oO     ")
357   Ветка 1
357     Возвращает FText::FromString(" .oO    ")
358   Ветка 2
358     Возвращает FText::FromString("  .oO   ")
359   Ветка 3
359     Возвращает FText::FromString("   .oO  ")
360   Ветка 4
360     Возвращает FText::FromString("    .oO ")
361   Ветка 5
361     Возвращает FText::FromString("     .oO")
362   Ветка 6
362     Возвращает FText::FromString("O     .o")
363   Ветка 7
363     Возвращает FText::FromString("oO     .")
```

<a id="sym-388282"></a>

## FNiagaraSystemToolkitMode_Default::PostActivateMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Default.cpp, строка 383 · function

```
void FNiagaraSystemToolkitMode_Default::PostActivateMode()
```

AST · строки 383–398

```
385 Вызывает FNiagaraSystemToolkitModeBase::PostActivateMode()
389 Объявляет — TSharedPtr<FNiagaraSystemToolkit> Toolkit = StaticCastSharedPtr<FNiagaraSystemToolkit>(SystemToolkit.Pin());
390 Если (Toolkit.IsValid())
392   Объявляет — TSharedPtr<FNiagaraSystemViewModel> SystemVM = Toolkit->GetSystemViewModel();
393   Если (SystemVM.IsValid())
395     Вызывает SystemVM->GetDocumentViewModel()->SetPrimaryDocumentID(SystemOverviewTabID)
```

<a id="sym-388283"></a>

## FNiagaraSystemToolkitMode_Default::RegisterTabFactories

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Default.cpp, строка 401 · function

```
void FNiagaraSystemToolkitMode_Default::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

Передаёт управление FNiagaraSystemToolkitModeBase::RegisterTabFactories с аргументами InTabManager. Сам вызов записан как отдельная инструкция.

AST · строки 401–407

```
404 Вызывает FNiagaraSystemToolkitModeBase::RegisterTabFactories(InTabManager)
```

<a id="sym-388284"></a>

## FNiagaraSystemToolkitMode_Default::FNiagaraSystemToolkitMode_Default

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Default.h, строка 12 · prototype

```
FNiagaraSystemToolkitMode_Default::FNiagaraSystemToolkitMode_Default(TWeakPtr<FNiagaraSystemToolkit> InSystemToolkit)
```

[Разбор связанной реализации](symbols-0389.md#sym-388268)

<a id="sym-388285"></a>

## FNiagaraSystemToolkitMode_Default::RegisterTabFactories

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Default.h, строка 15 · prototype

```
void FNiagaraSystemToolkitMode_Default::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

[Разбор связанной реализации](symbols-0389.md#sym-388283)

Комментарий исходника

```
FApplicationMode interface
```

<a id="sym-388286"></a>

## FNiagaraSystemToolkitMode_Default::ExtendToolbar

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Default.h, строка 17 · prototype

```
void FNiagaraSystemToolkitMode_Default::ExtendToolbar()
```

[Разбор связанной реализации](symbols-0389.md#sym-388269)

<a id="sym-388287"></a>

## FNiagaraSystemToolkitMode_Default::PostActivateMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Default.h, строка 19 · prototype

```
void FNiagaraSystemToolkitMode_Default::PostActivateMode()
```

[Разбор связанной реализации](symbols-0389.md#sym-388282)

<a id="sym-388288"></a>

## FNiagaraSystemToolkitMode_Scalability::FNiagaraSystemToolkitMode_Scalability

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Scalability.cpp, строка 25 · function

```
FNiagaraSystemToolkitMode_Scalability::FNiagaraSystemToolkitMode_Scalability(TWeakPtr<FNiagaraSystemToolkit> InSystemToolkit)
```

AST · строки 25–30

```
25 Инициализирует — : FNiagaraSystemToolkitModeBase(FNiagaraSystemToolkitModeBase::ScalabilityModeName, InSystemToolkit)
27 Записывает в TabLayout значение ChooseTabLayout()
29 Вызывает ExtendToolbar()
```

<a id="sym-388289"></a>

## FNiagaraSystemToolkitMode_Scalability::RegisterTabFactories

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Scalability.cpp, строка 32 · function

```
void FNiagaraSystemToolkitMode_Scalability::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

AST · строки 32–42

```
34 Вызывает FNiagaraSystemToolkitModeBase::RegisterTabFactories(InTabManager)
36 Вызывает InTabManager->RegisterTabSpawner(ScalabilityContextTabID, FOnSpawnTab::CreateSP(this, &FNiagaraSystemToolkitMode_Scalability::SpawnTab_ScalabilityContext)).SetDisplayName(LOCTEXT("ScalabilityContextTabName", "Scalability Context"))
38 Если (SystemToolkit.Pin()->GetSystemViewModel()->GetEditMode() == ENiagaraSystemViewModelEditMode::SystemAsset)
40   Вызывает InTabManager->RegisterTabSpawner(ResolvedScalabilityTabID, FOnSpawnTab::CreateSP(this, &FNiagaraSystemToolkitMode_Scalability::SpawnTab_ResolvedScalability)).SetDisplayName(LOCTEXT("ResolvedScalabilityTabName", "Active Scalability"))
```

<a id="sym-388290"></a>

## FNiagaraSystemToolkitMode_Scalability::PreDeactivateMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Scalability.cpp, строка 44 · function

```
void FNiagaraSystemToolkitMode_Scalability::PreDeactivateMode()
```

AST · строки 44–63

```
46 Вызывает FNiagaraSystemToolkitModeBase::PreDeactivateMode()
48 Вызывает SystemToolkit.Pin()->RemoveToolbarExtender(ToolbarExtender)
50 Объявляет — TSharedPtr<FNiagaraSystemViewModel> SystemViewModel = SystemToolkit.Pin()->GetSystemViewModel();
51 Объявляет — UNiagaraSystemScalabilityViewModel* ScalabilityViewModel = SystemViewModel->GetScalabilityViewModel();
53 Вызывает SystemViewModel->OnEmitterHandleViewModelsChanged().RemoveAll(this)
54 Вызывает SystemViewModel->GetSystem().OnSystemPostEditChange().RemoveAll(this)
56 Вызывает UnbindEmitterPreviewOverrides()
57 Вызывает UnbindSystemPreviewOverrides()
59 Вызывает FNiagaraPlatformSet::InvalidateCachedData()
60 Вызывает SystemViewModel->GetSystem().UpdateScalability()
62 Вызывает ScalabilityViewModel->OnScalabilityModeChanged().Broadcast(false)
```

<a id="sym-388291"></a>

## FNiagaraSystemToolkitMode_Scalability::PostActivateMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Scalability.cpp, строка 65 · function

```
void FNiagaraSystemToolkitMode_Scalability::PostActivateMode()
```

AST · строки 65–85

```
67 Вызывает FNiagaraSystemToolkitModeBase::PostActivateMode()
69 Вызывает SystemToolkit.Pin()->AddToolbarExtender(ToolbarExtender)
71 Объявляет — TSharedPtr<FNiagaraSystemViewModel> SystemViewModel = SystemToolkit.Pin()->GetSystemViewModel();
72 Объявляет — UNiagaraSystemScalabilityViewModel* ScalabilityViewModel = SystemViewModel->GetScalabilityViewModel();
75 Вызывает SystemViewModel->OnEmitterHandleViewModelsChanged().AddSP(this, &FNiagaraSystemToolkitMode_Scalability::BindEmitterUpdates)
76 Вызывает SystemViewModel->GetSystem().OnSystemPostEditChange().AddSP(this, &FNiagaraSystemToolkitMode_Scalability::BindSystemPreviewOverrides)
78 Вызывает BindEmitterUpdates()
79 Вызывает BindSystemPreviewOverrides(&SystemViewModel->GetSystem())
81 Вызывает FNiagaraPlatformSet::InvalidateCachedData()
82 Вызывает SystemViewModel->GetSystem().UpdateScalability()
84 Вызывает ScalabilityViewModel->OnScalabilityModeChanged().Broadcast(true)
```

<a id="sym-388292"></a>

## FNiagaraSystemToolkitMode_Scalability::UnbindEmitterUpdates

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Scalability.cpp, строка 87 · function

```
void FNiagaraSystemToolkitMode_Scalability::UnbindEmitterUpdates()
```

AST · строки 87–104

```
89 Объявляет — TSharedPtr<FNiagaraSystemViewModel> SystemViewModel = SystemToolkit.Pin()->GetSystemViewModel();
91 Перебор — for(const TSharedRef<FNiagaraEmitterHandleViewModel>& EmitterHandleViewModel : SystemViewModel->GetEmitterHandleViewModels())
93   Объявляет — FNiagaraEmitterHandle* EmitterHandle = EmitterHandleViewModel->GetEmitterHandle();
94   Если (EmitterHandle->GetEmitterMode() == ENiagaraEmitterMode::Standard)
96     Вызывает EmitterHandle->GetInstance().Emitter->OnRenderersChanged().RemoveAll(this)
97     Вызывает EmitterHandle->GetInstance().Emitter->OnPropertiesChanged().RemoveAll(this)
99   Иначе
99     Если (EmitterHandle->GetEmitterMode() == ENiagaraEmitterMode::Stateless)
101       Вызывает EmitterHandle->GetStatelessEmitter()->OnRenderersChanged().RemoveAll(this)
```

<a id="sym-388293"></a>

## FNiagaraSystemToolkitMode_Scalability::BindEmitterPreviewOverrides

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Scalability.cpp, строка 106 · function

```
void FNiagaraSystemToolkitMode_Scalability::BindEmitterPreviewOverrides()
```

AST · строки 106–159

```
108 Объявляет — TSharedPtr<FNiagaraSystemViewModel> SystemViewModel = SystemToolkit.Pin()->GetSystemViewModel();
109 Объявляет — UNiagaraSystemScalabilityViewModel* ScalabilityViewModel = SystemViewModel->GetScalabilityViewModel();
111 Перебор — for(const TSharedRef<FNiagaraEmitterHandleViewModel>& EmitterHandleViewModel : SystemViewModel->GetEmitterHandleViewModels())
113   Объявляет — FNiagaraEmitterHandle* EmitterHandle = EmitterHandleViewModel->GetEmitterHandle();
114   Если (EmitterHandle->GetEmitterMode() == ENiagaraEmitterMode::Standard)
116     Объявляет — FVersionedNiagaraEmitterData* EmitterData = EmitterHandle->GetEmitterData();
119     Вызывает EmitterData->Platforms.OnOverrideQualityLevelDelegate.BindUObject(ScalabilityViewModel, &UNiagaraSystemScalabilityViewModel::GetPreviewQualityLevel)
120     Вызывает EmitterData->Platforms.OnOverrideActiveDeviceProfileDelegate.BindUObject(ScalabilityViewModel, &UNiagaraSystemScalabilityViewModel::GetPreviewDeviceProfile)
123     Перебор — for (FNiagaraEmitterScalabilityOverride& EmitterScalabilityOverride : EmitterData->ScalabilityOverrides.Overrides)
125       Вызывает EmitterScalabilityOverride.Platforms.OnOverrideQualityLevelDelegate.BindUObject(ScalabilityViewModel, &UNiagaraSystemScalabilityViewModel::GetPreviewQualityLevel)
126       Вызывает EmitterScalabilityOverride.Platforms.OnOverrideActiveDeviceProfileDelegate.BindUObject(ScalabilityViewModel, &UNiagaraSystemScalabilityViewModel::GetPreviewDeviceProfile)
130     Вызывает EmitterData->ForEachRenderer([=](UNiagaraRendererProperties* RendererProperties) { RendererProperties->Platforms.OnOverrideQualityLevelDelegate.BindUObject(ScalabilityViewModel, &UNiagaraSystemScalabilityViewModel::GetPreviewQualityLevel); RendererProperties->Platforms.OnOverrideActiveDeviceProfileDelegate.BindUObject(ScalabilityViewModel, &UNiagaraSystemScalabilityViewModel::GetPreviewDeviceProfile); })
136   Иначе
136     Если (EmitterHandle->GetEmitterMode() == ENiagaraEmitterMode::Stateless)
138       Объявляет — UNiagaraStatelessEmitter* StatelessEmitter = EmitterHandle->GetStatelessEmitter();
141       Вызывает StatelessEmitter->GetPlatformSet().OnOverrideQualityLevelDelegate.BindUObject(ScalabilityViewModel, &UNiagaraSystemScalabilityViewModel::GetPreviewQualityLevel)
142       Вызывает StatelessEmitter->GetPlatformSet().OnOverrideActiveDeviceProfileDelegate.BindUObject(ScalabilityViewModel, &UNiagaraSystemScalabilityViewModel::GetPreviewDeviceProfile)
145       Перебор — for (FNiagaraEmitterScalabilityOverride& EmitterScalabilityOverride : StatelessEmitter->GetScalabilityOverrides().Overrides)
147         Вызывает EmitterScalabilityOverride.Platforms.OnOverrideQualityLevelDelegate.BindUObject(ScalabilityViewModel, &UNiagaraSystemScalabilityViewModel::GetPreviewQualityLevel)
148         Вызывает EmitterScalabilityOverride.Platforms.OnOverrideActiveDeviceProfileDelegate.BindUObject(ScalabilityViewModel, &UNiagaraSystemScalabilityViewModel::GetPreviewDeviceProfile)
152       Вызывает StatelessEmitter->ForEachRenderer([=](UNiagaraRendererProperties* RendererProperties) { RendererProperties->Platforms.OnOverrideQualityLevelDelegate.BindUObject(ScalabilityViewModel, &UNiagaraSystemScalabilityViewModel::GetPreviewQualityLevel); RendererProperties->Platforms.OnOverrideActiveDeviceProfileDelegate.BindUObject(ScalabilityViewModel, &UNiagaraSystemScalabilityViewModel::GetPreviewDeviceProfile); })
```

<a id="sym-388294"></a>

## FNiagaraSystemToolkitMode_Scalability::BindEmitterPreviewOverrides::__anon79d7daf60102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Scalability.cpp, строка 131 · function

```
FNiagaraSystemToolkitMode_Scalability::BindEmitterPreviewOverrides::__anon79d7daf60102(UNiagaraRendererProperties* RendererProperties)
```

Лямбда AST · строки 131–134

```
130 Захват лямбды — [=]
132 Вызывает RendererProperties->Platforms.OnOverrideQualityLevelDelegate.BindUObject(ScalabilityViewModel, &UNiagaraSystemScalabilityViewModel::GetPreviewQualityLevel)
133 Вызывает RendererProperties->Platforms.OnOverrideActiveDeviceProfileDelegate.BindUObject(ScalabilityViewModel, &UNiagaraSystemScalabilityViewModel::GetPreviewDeviceProfile)
```

<a id="sym-388295"></a>

## FNiagaraSystemToolkitMode_Scalability::BindEmitterPreviewOverrides::__anon79d7daf60202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Scalability.cpp, строка 153 · function

```
FNiagaraSystemToolkitMode_Scalability::BindEmitterPreviewOverrides::__anon79d7daf60202(UNiagaraRendererProperties* RendererProperties)
```

Лямбда AST · строки 153–156

```
152 Захват лямбды — [=]
154 Вызывает RendererProperties->Platforms.OnOverrideQualityLevelDelegate.BindUObject(ScalabilityViewModel, &UNiagaraSystemScalabilityViewModel::GetPreviewQualityLevel)
155 Вызывает RendererProperties->Platforms.OnOverrideActiveDeviceProfileDelegate.BindUObject(ScalabilityViewModel, &UNiagaraSystemScalabilityViewModel::GetPreviewDeviceProfile)
```

<a id="sym-388296"></a>

## FNiagaraSystemToolkitMode_Scalability::BindSystemPreviewOverrides

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Scalability.cpp, строка 161 · function

```
void FNiagaraSystemToolkitMode_Scalability::BindSystemPreviewOverrides(UNiagaraSystem * InSystem)
```

AST · строки 161–172

```
163 Объявляет — TSharedPtr<FNiagaraSystemViewModel> SystemViewModel = SystemToolkit.Pin()->GetSystemViewModel();
164 Объявляет — UNiagaraSystemScalabilityViewModel* ScalabilityViewModel = SystemViewModel->GetScalabilityViewModel();
166 Вызывает SystemViewModel->GetSystem().GetScalabilityPlatformSet().OnOverrideQualityLevelDelegate.BindUObject(ScalabilityViewModel, &UNiagaraSystemScalabilityViewModel::GetPreviewQualityLevel)
167 Перебор — for(FNiagaraSystemScalabilityOverride& SystemScalabilityOverride : SystemViewModel->GetSystem().GetSystemScalabilityOverrides().Overrides)
169   Вызывает SystemScalabilityOverride.Platforms.OnOverrideQualityLevelDelegate.BindUObject(ScalabilityViewModel, &UNiagaraSystemScalabilityViewModel::GetPreviewQualityLevel)
170   Вызывает SystemScalabilityOverride.Platforms.OnOverrideActiveDeviceProfileDelegate.BindUObject(ScalabilityViewModel, &UNiagaraSystemScalabilityViewModel::GetPreviewDeviceProfile)
```

<a id="sym-388297"></a>

## FNiagaraSystemToolkitMode_Scalability::UnbindEmitterPreviewOverrides

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Scalability.cpp, строка 174 · function

```
void FNiagaraSystemToolkitMode_Scalability::UnbindEmitterPreviewOverrides()
```

AST · строки 174–220

```
176 Объявляет — TSharedPtr<FNiagaraSystemViewModel> SystemViewModel = SystemToolkit.Pin()->GetSystemViewModel();
179 Перебор — for(const TSharedRef<FNiagaraEmitterHandleViewModel>& EmitterHandleViewModel : SystemViewModel->GetEmitterHandleViewModels())
181   Объявляет — FNiagaraEmitterHandle* EmitterHandle = EmitterHandleViewModel->GetEmitterHandle();
182   Если (EmitterHandle->GetEmitterMode() == ENiagaraEmitterMode::Standard)
184     Объявляет — FVersionedNiagaraEmitterData* EmitterData = EmitterHandleViewModel->GetEmitterHandle()->GetEmitterData();
185     Вызывает EmitterData->Platforms.OnOverrideQualityLevelDelegate.Unbind()
186     Вызывает EmitterData->Platforms.OnOverrideActiveDeviceProfileDelegate.Unbind()
188     Перебор — for(FNiagaraEmitterScalabilityOverride& EmitterScalabilityOverride : EmitterData->ScalabilityOverrides.Overrides)
190       Вызывает EmitterScalabilityOverride.Platforms.OnOverrideQualityLevelDelegate.Unbind()
191       Вызывает EmitterScalabilityOverride.Platforms.OnOverrideActiveDeviceProfileDelegate.Unbind()
194     Вызывает EmitterData->ForEachRenderer([](UNiagaraRendererProperties* RendererProperties) { RendererProperties->Platforms.OnOverrideQualityLevelDelegate.Unbind(); RendererProperties->Platforms.OnOverrideActiveDeviceProfileDelegate.Unbind(); })
200   Иначе
200     Если (EmitterHandle->GetEmitterMode() == ENiagaraEmitterMode::Stateless)
202       Объявляет — UNiagaraStatelessEmitter* StatelessEmitter = EmitterHandle->GetStatelessEmitter();
204       Вызывает StatelessEmitter->GetPlatformSet().OnOverrideQualityLevelDelegate.Unbind()
205       Вызывает StatelessEmitter->GetPlatformSet().OnOverrideActiveDeviceProfileDelegate.Unbind()
207       Перебор — for (FNiagaraEmitterScalabilityOverride& EmitterScalabilityOverride : StatelessEmitter->GetScalabilityOverrides().Overrides)
209         Вызывает EmitterScalabilityOverride.Platforms.OnOverrideQualityLevelDelegate.Unbind()
210         Вызывает EmitterScalabilityOverride.Platforms.OnOverrideActiveDeviceProfileDelegate.Unbind()
213       Вызывает StatelessEmitter->ForEachRenderer([](UNiagaraRendererProperties* RendererProperties) { RendererProperties->Platforms.OnOverrideQualityLevelDelegate.Unbind(); RendererProperties->Platforms.OnOverrideActiveDeviceProfileDelegate.Unbind(); })
```

<a id="sym-388298"></a>

## FNiagaraSystemToolkitMode_Scalability::UnbindEmitterPreviewOverrides::__anon79d7daf60302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Scalability.cpp, строка 195 · function

```
FNiagaraSystemToolkitMode_Scalability::UnbindEmitterPreviewOverrides::__anon79d7daf60302(UNiagaraRendererProperties* RendererProperties)
```

Лямбда AST · строки 195–198

```
194 Захват лямбды — []
196 Вызывает RendererProperties->Platforms.OnOverrideQualityLevelDelegate.Unbind()
197 Вызывает RendererProperties->Platforms.OnOverrideActiveDeviceProfileDelegate.Unbind()
```

<a id="sym-388299"></a>

## FNiagaraSystemToolkitMode_Scalability::UnbindEmitterPreviewOverrides::__anon79d7daf60402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Scalability.cpp, строка 214 · function

```
FNiagaraSystemToolkitMode_Scalability::UnbindEmitterPreviewOverrides::__anon79d7daf60402(UNiagaraRendererProperties* RendererProperties)
```

Лямбда AST · строки 214–217

```
213 Захват лямбды — []
215 Вызывает RendererProperties->Platforms.OnOverrideQualityLevelDelegate.Unbind()
216 Вызывает RendererProperties->Platforms.OnOverrideActiveDeviceProfileDelegate.Unbind()
```

<a id="sym-388300"></a>

## FNiagaraSystemToolkitMode_Scalability::UnbindSystemPreviewOverrides

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Scalability.cpp, строка 222 · function

```
void FNiagaraSystemToolkitMode_Scalability::UnbindSystemPreviewOverrides()
```

AST · строки 222–232

```
224 Объявляет — TSharedPtr<FNiagaraSystemViewModel> SystemViewModel = SystemToolkit.Pin()->GetSystemViewModel();
226 Вызывает SystemViewModel->GetSystem().GetScalabilityPlatformSet().OnOverrideQualityLevelDelegate.Unbind()
227 Перебор — for(FNiagaraSystemScalabilityOverride& SystemScalabilityOverride : SystemViewModel->GetSystem().GetSystemScalabilityOverrides().Overrides)
229   Вызывает SystemScalabilityOverride.Platforms.OnOverrideQualityLevelDelegate.Unbind()
230   Вызывает SystemScalabilityOverride.Platforms.OnOverrideActiveDeviceProfileDelegate.Unbind()
```

<a id="sym-388301"></a>

## FNiagaraSystemToolkitMode_Scalability::BindEmitterUpdates

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Scalability.cpp, строка 234 · function

```
void FNiagaraSystemToolkitMode_Scalability::BindEmitterUpdates()
```

AST · строки 234–256

```
237 Вызывает UnbindEmitterUpdates()
240 Объявляет — TSharedPtr<FNiagaraSystemViewModel> SystemViewModel = SystemToolkit.Pin()->GetSystemViewModel();
241 Перебор — for(const TSharedRef<FNiagaraEmitterHandleViewModel>& EmitterHandleViewModel : SystemViewModel->GetEmitterHandleViewModels())
243   Объявляет — FNiagaraEmitterHandle* EmitterHandle = EmitterHandleViewModel->GetEmitterHandle();
244   Если (EmitterHandle->GetEmitterMode() == ENiagaraEmitterMode::Standard)
246     Вызывает EmitterHandle->GetInstance().Emitter->OnRenderersChanged().AddSP(this, &FNiagaraSystemToolkitMode_Scalability::BindEmitterPreviewOverrides)
247     Вызывает EmitterHandle->GetInstance().Emitter->OnPropertiesChanged().AddSP(this, &FNiagaraSystemToolkitMode_Scalability::BindEmitterPreviewOverrides)
249   Иначе
249     Если ( EmitterHandle->GetEmitterMode() == ENiagaraEmitterMode::Stateless )
251       Вызывает EmitterHandle->GetStatelessEmitter()->OnRenderersChanged().AddSP(this, &FNiagaraSystemToolkitMode_Scalability::BindEmitterPreviewOverrides)
255 Вызывает BindEmitterPreviewOverrides()
```

<a id="sym-388302"></a>

## FNiagaraSystemToolkitMode_Scalability::ExtendToolbar

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Scalability.cpp, строка 258 · function

```
void FNiagaraSystemToolkitMode_Scalability::ExtendToolbar()
```

AST · строки 258–291

```
260 Операция — struct Local { static void FillToolbar(FToolBarBuilder& ToolbarBuilder, FNiagaraSystemToolkit* Toolkit) { ToolbarBuilder.BeginSection("Scalability"); { FUIAction ScalabilityToggleAction(FExecuteAction::CreateRaw(Toolkit, &FNiagaraSystemToolkit::SetCurrentMode, FNiagaraSystemToolkitModeBase::DefaultModeName)); ScalabilityToggleAction.GetActionCheckState = FGetActionCheckState::CreateLambda([Toolkit]() { return Toolkit->GetCurrentMode() == FNiagaraSystemToolkitModeBase::ScalabilityModeName ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }); ToolbarBuilder.AddToolBarButton( ScalabilityToggleAction, NAME_None, LOCTEXT("ScalabilityLabel", "Scalability"), LOCTEXT("ScalabilityTooltip", "Turn off scalability mode."), FSlateIcon(FNiagaraEditorStyle::Get().GetStyleSetName(), "NiagaraEditor.Scalability"), EUserInterfaceActionType::ToggleButton ); } ToolbarBuilder.EndSection(); } }
285 Вызывает ToolbarExtender->AddToolBarExtension( "Asset", EExtensionHook::After, SystemToolkit.Pin()->GetToolkitCommands(), FToolBarExtensionDelegate::CreateStatic(&Local::FillToolbar, SystemToolkit.Pin().Get()) )
```

<a id="sym-388303"></a>

## FNiagaraSystemToolkitMode_Scalability::ExtendToolbar::Local::FillToolbar

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Scalability.cpp, строка 262 · function

```
void FNiagaraSystemToolkitMode_Scalability::ExtendToolbar::Local::FillToolbar(FToolBarBuilder & ToolbarBuilder,FNiagaraSystemToolkit * Toolkit)
```

AST · строки 262–282

```
264 Вызывает ToolbarBuilder.BeginSection("Scalability")
266 Объявляет — FUIAction ScalabilityToggleAction(FExecuteAction::CreateRaw(Toolkit, &FNiagaraSystemToolkit::SetCurrentMode, FNiagaraSystemToolkitModeBase::DefaultModeName));
267 Записывает в ScalabilityToggleAction.GetActionCheckState значение FGetActionCheckState::CreateLambda([Toolkit]() { return Toolkit->GetCurrentMode() == FNiagaraSystemToolkitModeBase::ScalabilityModeName ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; })
272 Вызывает ToolbarBuilder.AddToolBarButton( ScalabilityToggleAction, NAME_None, LOCTEXT("ScalabilityLabel", "Scalability"), LOCTEXT("ScalabilityTooltip", "Turn off scalability mode."), FSlateIcon(FNiagaraEditorStyle::Get().GetStyleSetName(), "NiagaraEditor.Scalability"), EUserInterfaceActionType::ToggleButton )
281 Вызывает ToolbarBuilder.EndSection()
```

<a id="sym-388304"></a>

## FNiagaraSystemToolkitMode_Scalability::ExtendToolbar::Local::FillToolbar::__anon79d7daf60502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Scalability.cpp, строка 268 · function

```
FNiagaraSystemToolkitMode_Scalability::ExtendToolbar::Local::FillToolbar::__anon79d7daf60502()
```

Лямбда AST · строки 268–270

```
267 Захват лямбды — [Toolkit]
269 Возвращает Toolkit->GetCurrentMode() == FNiagaraSystemToolkitModeBase::ScalabilityModeName ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-388305"></a>

## FNiagaraSystemToolkitMode_Scalability::SpawnTab_ScalabilityContext

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Scalability.cpp, строка 293 · function

```
TSharedRef<SDockTab> FNiagaraSystemToolkitMode_Scalability::SpawnTab_ScalabilityContext(const FSpawnTabArgs & Args)
```

AST · строки 293–304

```
295 Вызывает check(Args.GetTabId().TabType == ScalabilityContextTabID)
297 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) [ SAssignNew(ScalabilityContext, SNiagaraScalabilityContext, *SystemToolkit.Pin()->GetSystemViewModel()->GetScalabilityViewModel()) ];
303 Возвращает SpawnedTab
```

<a id="sym-388306"></a>

## FNiagaraSystemToolkitMode_Scalability::SpawnTab_ResolvedScalability

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Scalability.cpp, строка 306 · function

```
TSharedRef<SDockTab> FNiagaraSystemToolkitMode_Scalability::SpawnTab_ResolvedScalability(const FSpawnTabArgs & Args)
```

AST · строки 306–317

```
308 Вызывает check(Args.GetTabId().TabType == ResolvedScalabilityTabID)
310 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) [ SNew(SNiagaraSystemResolvedScalabilitySettings, SystemToolkit.Pin()->GetSystemViewModel()->GetSystem(), SystemToolkit.Pin()->GetSystemViewModel()) ];
316 Возвращает SpawnedTab
```

<a id="sym-388307"></a>

## FNiagaraSystemToolkitMode_Scalability::ChooseTabLayout

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Scalability.cpp, строка 319 · function

```
TSharedRef<FTabManager::FLayout> FNiagaraSystemToolkitMode_Scalability::ChooseTabLayout()
```

AST · строки 319–472

```
321 Если (SystemToolkit.Pin()->GetSystemViewModel()->GetEditMode() == ENiagaraSystemViewModelEditMode::SystemAsset)
323   Возвращает FTabManager::NewLayout("Standalone_Niagara_System_Layout_Scalability_v31") ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Vertical) ->Split ( // Main Content Area FTabManager::NewSplitter()->SetOrientation(Orient_Horizontal) //->SetSizeCoefficient(0.75f) // Left area ->Split ( // Main Content Area - Left FTabManager::NewSplitter()->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(.75f) ->Split ( // Inner Left FTabManager::NewSplitter()->SetOrientation(Orient_Horizontal) ->SetSizeCoefficient(.75f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.4f) ->AddTab(ViewportTabID, ETabState::OpenedTab) ) // Inner Right ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.8f) ->AddTab(SystemOverviewTabID, ETabState::OpenedTab) ->SetForegroundTab(SystemOverviewTabID) ) ) ) ->Split ( // Inner Left Bottom FTabManager::NewStack() ->SetSizeCoefficient(0.25f) ->AddTab(CurveEditorTabID, ETabState::OpenedTab) ->AddTab(MessageLogTabID, ETabState::OpenedTab) ->AddTab(SequencerTabID, ETabState::OpenedTab) ->AddTab(ScriptStatsTabID, ETabState::ClosedTab) ) ) // Right Sidebar Area ->Split ( // Top Level Right FTabManager::NewSplitter()->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.25f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.35f) ->AddTab(ScalabilityContextTabID, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.3f) ->AddTab(ResolvedScalabilityTabID, ETabState::OpenedTab) ->AddTab(DetailsTabID, ETabState::OpenedTab) ->AddTab(SelectedEmitterGraphTabID, ETabState::ClosedTab) ->AddTab(SystemScriptTabID, ETabState::ClosedTab) ->AddTab(PreviewSettingsTabId, ETabState::ClosedTab) ->AddTab(GeneratedCodeTabID, ETabState::ClosedTab) ->SetForegroundTab(ResolvedScalabilityTabID) ) ) ) )
401 Иначе
401   Если (SystemToolkit.Pin()->GetSystemViewModel()->GetEditMode() == ENiagaraSystemViewModelEditMode::EmitterAsset)
403     Возвращает FTabManager::NewLayout("Standalone_Niagara_Emitter_Layout_Scalability_v1") ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Horizontal) ->SetSizeCoefficient(0.75f) ->Split ( // Top Level Left FTabManager::NewSplitter()->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(.75f) ->Split ( // Inner Left Top FTabManager::NewSplitter()->SetOrientation(Orient_Horizontal) ->SetSizeCoefficient(0.75f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.4f) ->AddTab(ViewportTabID, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->AddTab(SystemOverviewTabID, ETabState::OpenedTab) ->SetForegroundTab(SystemOverviewTabID) ) ) ->Split ( // Inner Left Bottom FTabManager::NewStack() ->SetSizeCoefficient(0.25f) ->AddTab(CurveEditorTabID, ETabState::OpenedTab) ->AddTab(MessageLogTabID, ETabState::OpenedTab) ->AddTab(SequencerTabID, ETabState::OpenedTab) ->AddTab(ScriptStatsTabID, ETabState::ClosedTab) ) ) ->Split ( // Top Level Right FTabManager::NewSplitter()->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.25f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.35f) ->AddTab(ScalabilityContextTabID, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.65f) ->AddTab(DetailsTabID, ETabState::OpenedTab) ->AddTab(SelectedEmitterGraphTabID, ETabState::ClosedTab) ->AddTab(SystemScriptTabID, ETabState::ClosedTab) ->AddTab(PreviewSettingsTabId, ETabState::ClosedTab) ->AddTab(GeneratedCodeTabID, ETabState::ClosedTab) ) ) ) )
471 Возвращает FTabManager::NewLayout("DummyLayout")
```

<a id="sym-388308"></a>

## FNiagaraSystemToolkitMode_Scalability::FNiagaraSystemToolkitMode_Scalability

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Scalability.h, строка 14 · prototype

```
FNiagaraSystemToolkitMode_Scalability::FNiagaraSystemToolkitMode_Scalability(TWeakPtr<FNiagaraSystemToolkit> InSystemToolkit)
```

[Разбор связанной реализации](symbols-0389.md#sym-388288)

<a id="sym-388309"></a>

## FNiagaraSystemToolkitMode_Scalability::RegisterTabFactories

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Scalability.h, строка 17 · prototype

```
void FNiagaraSystemToolkitMode_Scalability::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

[Разбор связанной реализации](symbols-0389.md#sym-388289)

Комментарий исходника

```
FApplicationMode interface
```

<a id="sym-388310"></a>

## FNiagaraSystemToolkitMode_Scalability::PreDeactivateMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Scalability.h, строка 18 · prototype

```
void FNiagaraSystemToolkitMode_Scalability::PreDeactivateMode()
```

[Разбор связанной реализации](symbols-0389.md#sym-388290)

<a id="sym-388311"></a>

## FNiagaraSystemToolkitMode_Scalability::PostActivateMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Scalability.h, строка 19 · prototype

```
void FNiagaraSystemToolkitMode_Scalability::PostActivateMode()
```

[Разбор связанной реализации](symbols-0389.md#sym-388291)

<a id="sym-388312"></a>

## FNiagaraSystemToolkitMode_Scalability::ExtendToolbar

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Scalability.h, строка 21 · prototype

```
void FNiagaraSystemToolkitMode_Scalability::ExtendToolbar()
```

[Разбор связанной реализации](symbols-0389.md#sym-388302)

<a id="sym-388313"></a>

## FNiagaraSystemToolkitMode_Scalability::SpawnTab_ScalabilityContext

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Scalability.h, строка 23 · prototype

```
TSharedRef<SDockTab> FNiagaraSystemToolkitMode_Scalability::SpawnTab_ScalabilityContext(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0389.md#sym-388305)

<a id="sym-388314"></a>

## FNiagaraSystemToolkitMode_Scalability::SpawnTab_ResolvedScalability

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Scalability.h, строка 24 · prototype

```
TSharedRef<SDockTab> FNiagaraSystemToolkitMode_Scalability::SpawnTab_ResolvedScalability(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0389.md#sym-388306)

<a id="sym-388315"></a>

## FNiagaraSystemToolkitMode_Scalability::ChooseTabLayout

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Scalability.h, строка 27 · prototype

```
TSharedRef<FTabManager::FLayout> FNiagaraSystemToolkitMode_Scalability::ChooseTabLayout()
```

[Разбор связанной реализации](symbols-0389.md#sym-388307)

<a id="sym-388316"></a>

## FNiagaraSystemToolkitMode_Scalability::BindEmitterUpdates

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Scalability.h, строка 28 · prototype

```
void FNiagaraSystemToolkitMode_Scalability::BindEmitterUpdates()
```

[Разбор связанной реализации](symbols-0389.md#sym-388301)

<a id="sym-388317"></a>

## FNiagaraSystemToolkitMode_Scalability::UnbindEmitterUpdates

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Scalability.h, строка 29 · prototype

```
void FNiagaraSystemToolkitMode_Scalability::UnbindEmitterUpdates()
```

[Разбор связанной реализации](symbols-0389.md#sym-388292)

<a id="sym-388318"></a>

## FNiagaraSystemToolkitMode_Scalability::BindEmitterPreviewOverrides

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Scalability.h, строка 31 · prototype

```
void FNiagaraSystemToolkitMode_Scalability::BindEmitterPreviewOverrides()
```

[Разбор связанной реализации](symbols-0389.md#sym-388293)

<a id="sym-388319"></a>

## FNiagaraSystemToolkitMode_Scalability::BindSystemPreviewOverrides

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Scalability.h, строка 32 · prototype

```
void FNiagaraSystemToolkitMode_Scalability::BindSystemPreviewOverrides(UNiagaraSystem * System)
```

[Разбор связанной реализации](symbols-0389.md#sym-388296)

<a id="sym-388320"></a>

## FNiagaraSystemToolkitMode_Scalability::UnbindEmitterPreviewOverrides

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Scalability.h, строка 33 · prototype

```
void FNiagaraSystemToolkitMode_Scalability::UnbindEmitterPreviewOverrides()
```

[Разбор связанной реализации](symbols-0389.md#sym-388297)

<a id="sym-388321"></a>

## FNiagaraSystemToolkitMode_Scalability::UnbindSystemPreviewOverrides

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Toolkits/SystemToolkitModes/NiagaraSystemToolkitMode_Scalability.h, строка 34 · prototype

```
void FNiagaraSystemToolkitMode_Scalability::UnbindSystemPreviewOverrides()
```

[Разбор связанной реализации](symbols-0389.md#sym-388300)

<a id="sym-388322"></a>

## UE::Niagara::TraversalCache::FStaticContextBuilder::CreateTopLevelScriptContext

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/StaticContextBuilder.cpp, строка 24 · function

```
void UE::Niagara::TraversalCache::FStaticContextBuilder::CreateTopLevelScriptContext(const UNiagaraSystem & System,const FVersionedNiagaraEmitterData * EmitterData,const UNiagaraScript & TargetScript,FTopLevelScriptStaticContext & OutTopLevelScriptContext,FTraversalDebugData * TraversalDebugData)
```

AST · строки 24–105

```
31 Объявляет — ENiagaraScriptUsage TargetScriptUsage = TargetScript.GetUsage();
32 Объявляет — bool bIsSystemScript = UNiagaraScript::IsSystemScript(TargetScriptUsage);
33 Объявляет — bool bIsEmitterScript = UNiagaraScript::IsEmitterScript(TargetScriptUsage);
34 Объявляет — bool bIsParticleScript = UNiagaraScript::IsParticleScript(TargetScriptUsage);
35 Если (ensureMsgf((bIsEmitterScript == false && bIsParticleScript == false) || EmitterData != nullptr, TEXT("Must supply emitter data when creating a context for an emitter or particle script.")) == false)
37   Завершает вызов без значения
41 Если (bIsSystemScript)
45   Если (TargetScript.IsEquivalentUsage(ENiagaraScriptUsage::SystemUpdateScript))
47     Вызывает GatherStaticParametersWrittenByScript(OutTopLevelScriptContext.GlobalContext, *System.GetSystemSpawnScript(), TraversalDebugData)
50 Иначе
50   Если (bIsEmitterScript || bIsParticleScript)
54     Вызывает GatherStaticParametersWrittenByScript(OutTopLevelScriptContext.GlobalContext, *System.GetSystemSpawnScript(), TraversalDebugData)
55     Вызывает GatherStaticParametersWrittenByScript(OutTopLevelScriptContext.GlobalContext, *System.GetSystemUpdateScript(), TraversalDebugData)
56     Вызывает GatherContextFromEmitterObject(OutTopLevelScriptContext.GlobalContext, *EmitterData)
58     Если (bIsEmitterScript)
62       Если (TargetScript.IsEquivalentUsage(ENiagaraScriptUsage::EmitterUpdateScript))
64         Вызывает GatherStaticParametersWrittenByScript(OutTopLevelScriptContext.GlobalContext, *EmitterData->EmitterSpawnScriptProps.Script, TraversalDebugData)
67     Иначе
70       Вызывает GatherStaticParametersWrittenByScript(OutTopLevelScriptContext.GlobalContext, *EmitterData->EmitterSpawnScriptProps.Script, TraversalDebugData)
71       Вызывает GatherStaticParametersWrittenByScript(OutTopLevelScriptContext.GlobalContext, *EmitterData->EmitterUpdateScriptProps.Script, TraversalDebugData)
73       Если (TargetScript.IsEquivalentUsage(ENiagaraScriptUsage::ParticleUpdateScript))
76         Вызывает GatherStaticParametersWrittenByScript(OutTopLevelScriptContext.GlobalContext, *EmitterData->SpawnScriptProps.Script, TraversalDebugData)
78       Иначе
78         Если (TargetScript.IsEquivalentUsage(ENiagaraScriptUsage::ParticleEventScript) || TargetScript.IsEquivalentUsage(ENiagaraScriptUsage::ParticleSimulationStageScript))
81           Вызывает GatherStaticParametersWrittenByScript(OutTopLevelScriptContext.GlobalContext, *EmitterData->SpawnScriptProps.Script, TraversalDebugData)
82           Вызывает GatherStaticParametersWrittenByScript(OutTopLevelScriptContext.GlobalContext, *EmitterData->UpdateScriptProps.Script, TraversalDebugData)
84           Если (TargetScript.IsEquivalentUsage(ENiagaraScriptUsage::ParticleSimulationStageScript))
87             Перебор — for (UNiagaraSimulationStageBase* SimulationStageBase : EmitterData->GetSimulationStages())
89               Если (SimulationStageBase->Script == &TargetScript)
91                 Выходит из ближайшего цикла или switch — break;
93               Иначе
95                 Вызывает GatherStaticParametersWrittenByScript(OutTopLevelScriptContext.GlobalContext, *SimulationStageBase->Script, TraversalDebugData)
104 Вызывает GatherContextFromScriptObject(OutTopLevelScriptContext.GlobalContext, OutTopLevelScriptContext.FunctionInputContexts, TargetScript, TraversalDebugData)
```

<a id="sym-388323"></a>

## UE::Niagara::TraversalCache::FStaticContextBuilder::AddBoolValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/StaticContextBuilder.cpp, строка 107 · function

```
void UE::Niagara::TraversalCache::FStaticContextBuilder::AddBoolValue(FStaticContext & TargetContext,ESelectKeySource KeySource,const FNiagaraVariableBase & BoolVariable,FName NamespaceModifier,bool bValue)
```

AST · строки 107–112

```
109 Объявляет — FSelectKey BoolKey(KeySource, BoolVariable, NamespaceModifier);
110 Объявляет — FSelectValue BoolValue = bValue ? FSelectValue::GetBoolTrue() : FSelectValue::GetBoolFalse();
111 Вызывает TargetContext.Add(BoolKey, BoolValue)
```

<a id="sym-388324"></a>

## UE::Niagara::TraversalCache::FStaticContextBuilder::AddEnumValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/StaticContextBuilder.cpp, строка 114 · function

```
void UE::Niagara::TraversalCache::FStaticContextBuilder::AddEnumValue(FStaticContext & TargetContext,ESelectKeySource KeySource,const FNiagaraVariableBase & EnumVariable,FName NamespaceModifier,int32 EnumValue)
```

AST · строки 114–119

```
116 Объявляет — FSelectKey EnumKey(KeySource, EnumVariable, NamespaceModifier);
117 Объявляет — FSelectValue EnumSelectValue = FTraversalBuilder::CreateSelectValue(EnumVariable.GetType().GetEnum(), EnumValue);
118 Вызывает TargetContext.Add(EnumKey, EnumSelectValue)
```

<a id="sym-388325"></a>

## UE::Niagara::TraversalCache::FStaticContextBuilder::GatherContextFromEmitterObject

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/StaticContextBuilder.cpp, строка 121 · function

```
void UE::Niagara::TraversalCache::FStaticContextBuilder::GatherContextFromEmitterObject(FStaticContext & StaticContext,const FVersionedNiagaraEmitterData & EmitterData)
```

AST · строки 121–126

```
123 Вызывает AddBoolValue(StaticContext, ESelectKeySource::ExternalConstant, SYS_PARAM_EMITTER_LOCALSPACE, NAME_None, EmitterData.bLocalSpace)
124 Вызывает AddBoolValue(StaticContext, ESelectKeySource::ExternalConstant, SYS_PARAM_EMITTER_DETERMINISM, NAME_None, EmitterData.bDeterminism)
125 Вызывает AddEnumValue(StaticContext, ESelectKeySource::ExternalConstant, SYS_PARAM_EMITTER_SIMULATION_TARGET, NAME_None, (int32)EmitterData.SimTarget)
```

<a id="sym-388326"></a>

## UE::Niagara::TraversalCache::FStaticContextBuilder::GatherContextFromScriptObject

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/StaticContextBuilder.cpp, строка 128 · function

```
void UE::Niagara::TraversalCache::FStaticContextBuilder::GatherContextFromScriptObject(FStaticContext & StaticContext,TMap<FGuid,FStaticContext> & FunctionInputContexts,const UNiagaraScript & Script,FTraversalDebugData * TraversalDebugData)
```

AST · строки 128–143

```
130 Вызывает AddEnumValue(StaticContext, ESelectKeySource::ExternalConstant, SYS_PARAM_SCRIPT_USAGE, NAME_None, (int32)FNiagaraUtilities::ConvertScriptUsageToStaticSwitchUsage(Script.Usage))
132 Вызывает AddEnumValue(StaticContext, ESelectKeySource::ExternalConstant, SYS_PARAM_SCRIPT_CONTEXT, NAME_None, (int32)FNiagaraUtilities::ConvertScriptUsageToStaticSwitchContext(Script.Usage))
137 Если (Script.GetUsage() == ENiagaraScriptUsage::SystemSpawnScript || Script.GetUsage() == ENiagaraScriptUsage::SystemUpdateScript)
139   Вызывает AddBoolValue(StaticContext, ESelectKeySource::ExternalConstant, SYS_PARAM_EMITTER_LOCALSPACE, NAME_None, false)
142 Вызывает FTraversalCache::GetTopLevelScriptFunctionInputContexts(Script, FunctionInputContexts, TraversalDebugData)
```

<a id="sym-388327"></a>

## UE::Niagara::TraversalCache::FStaticContextBuilder::GatherStaticParametersWrittenByScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/StaticContextBuilder.cpp, строка 145 · function

```
void UE::Niagara::TraversalCache::FStaticContextBuilder::GatherStaticParametersWrittenByScript(FStaticContext & StaticContext,const UNiagaraScript & SourceScript,FTraversalDebugData * TraversalDebugData)
```

AST · строки 145–169

```
147 Объявляет — FStaticContext ScriptGlobalContext = StaticContext;
148 Объявляет — TMap<FGuid, FStaticContext> ScriptFunctionInputContexts;
150 Вызывает GatherContextFromScriptObject(ScriptGlobalContext, ScriptFunctionInputContexts, SourceScript, TraversalDebugData)
152 Объявляет — FTraversalCallingContext CallingContext(ScriptGlobalContext, ScriptFunctionInputContexts);
153 Записывает в CallingContext.ConnectionTraversalMode значение EConnectionTraversalMode::MatchingOnly
155 Объявляет — TSharedPtr<const FTraversal> SourceScriptTraversal = FTraversalCache::GetTopLevelScriptTraversal(SourceScript, TraversalDebugData);
156 Если (SourceScriptTraversal.IsValid() && SourceScriptTraversal->CanWriteStaticAttributes(TraversalDebugData))
158   Объявляет — FStaticContext StaticWrites;
159   Вызывает SourceScriptTraversal->Traverse(CallingContext, StaticWrites, TraversalDebugData)
161   Перебор — for (const TPair<FSelectKey, FSelectValue>& StaticWrite : StaticWrites)
163     Если (StaticWrite.Key.Source == ESelectKeySource::Attribute)
165       Вызывает StaticContext.Add(StaticWrite)
```

<a id="sym-388328"></a>

## UE::Niagara::TraversalCache::FStaticContextBuilder::CreateTopLevelScriptContext

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/StaticContextBuilder.h, строка 22 · prototype

```
void UE::Niagara::TraversalCache::FStaticContextBuilder::CreateTopLevelScriptContext(const UNiagaraSystem & System,const FVersionedNiagaraEmitterData * EmitterData,const UNiagaraScript & TargetScript,FTopLevelScriptStaticContext & OutTopLevelScriptContext,FTraversalDebugData * TraversalDebugData=nullptr)
```

[Разбор связанной реализации](symbols-0389.md#sym-388322)

<a id="sym-388329"></a>

## UE::Niagara::TraversalCache::FStaticContextBuilder::AddBoolValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/StaticContextBuilder.h, строка 30 · prototype

```
void UE::Niagara::TraversalCache::FStaticContextBuilder::AddBoolValue(FStaticContext & TargetContext,ESelectKeySource KeySource,const FNiagaraVariableBase & BoolVariable,FName NamespaceModifier,bool bValue)
```

[Разбор связанной реализации](symbols-0389.md#sym-388323)

<a id="sym-388330"></a>

## UE::Niagara::TraversalCache::FStaticContextBuilder::AddEnumValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/StaticContextBuilder.h, строка 31 · prototype

```
void UE::Niagara::TraversalCache::FStaticContextBuilder::AddEnumValue(FStaticContext & TargetContext,ESelectKeySource KeySource,const FNiagaraVariableBase & EnumVariable,FName NamespaceModifier,int32 EnumValue)
```

[Разбор связанной реализации](symbols-0389.md#sym-388324)

<a id="sym-388331"></a>

## UE::Niagara::TraversalCache::FStaticContextBuilder::GatherContextFromEmitterObject

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/StaticContextBuilder.h, строка 32 · prototype

```
void UE::Niagara::TraversalCache::FStaticContextBuilder::GatherContextFromEmitterObject(FStaticContext & StaticContext,const FVersionedNiagaraEmitterData & EmitterData)
```

[Разбор связанной реализации](symbols-0389.md#sym-388325)

<a id="sym-388332"></a>

## UE::Niagara::TraversalCache::FStaticContextBuilder::GatherContextFromScriptObject

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/StaticContextBuilder.h, строка 33 · prototype

```
void UE::Niagara::TraversalCache::FStaticContextBuilder::GatherContextFromScriptObject(FStaticContext & StaticContext,TMap<FGuid,FStaticContext> & FunctionInputContexts,const UNiagaraScript & Script,FTraversalDebugData * TraversalDebugData)
```

[Разбор связанной реализации](symbols-0389.md#sym-388326)

<a id="sym-388333"></a>

## UE::Niagara::TraversalCache::FStaticContextBuilder::GatherStaticParametersWrittenByScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/StaticContextBuilder.h, строка 34 · prototype

```
void UE::Niagara::TraversalCache::FStaticContextBuilder::GatherStaticParametersWrittenByScript(FStaticContext & StaticContext,const UNiagaraScript & SourceScript,FTraversalDebugData * TraversalDebugData)
```

[Разбор связанной реализации](symbols-0389.md#sym-388327)

<a id="sym-388334"></a>

## UE::Niagara::TraversalCache::FTraversal::Traverse

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.cpp, строка 15 · function

```
void UE::Niagara::TraversalCache::FTraversal::Traverse(const FTraversalCallingContext & CallingContext,FStaticContext & OutLocalStaticContext,FTraversalDebugData * InOutDebugData) const
```

Передаёт управление TraverseInternal с аргументами CallingContext, OutLocalStaticContext, InOutDebugData. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает TraverseInternal(CallingContext, OutLocalStaticContext, InOutDebugData)
```

<a id="sym-388335"></a>

## UE::Niagara::TraversalCache::FTraversal::TraverseWithVisitor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.cpp, строка 20 · function

```
TSharedRef<const FTraversalData> UE::Niagara::TraversalCache::FTraversal::TraverseWithVisitor(const FTraversalCallingContext & CallingContext,const ITraversalVisitor & Visitor,FTraversalDebugData * InOutDebugData) const
```

AST · строки 20–24

```
22 Объявляет — FStaticContext LocalStaticContext;
23 Возвращает TraverseWithVisitorInternal(CallingContext, Visitor, LocalStaticContext, InOutDebugData)
```

<a id="sym-388336"></a>

## UE::Niagara::TraversalCache::FTraversal::CanWriteStatics

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.cpp, строка 26 · function

```
bool UE::Niagara::TraversalCache::FTraversal::CanWriteStatics(FTraversalDebugData * InOutDebugData) const
```

AST · строки 26–36

```
28 Объявляет — UE::TScopeLock ScopeLock(CanWriteStaticsCacheGuard);
30 Если (bCanWriteStaticsCache.IsSet() == false)
32   Объявляет — TSet<const FTraversal*> CheckedTraversals;
33   Записывает в bCanWriteStaticsCache значение CanWriteStaticsInternal(*this, CheckedTraversals, InOutDebugData)
35 Возвращает bCanWriteStaticsCache.GetValue()
```

<a id="sym-388337"></a>

## UE::Niagara::TraversalCache::FTraversal::CanWriteStaticAttributes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.cpp, строка 38 · function

```
bool UE::Niagara::TraversalCache::FTraversal::CanWriteStaticAttributes(FTraversalDebugData * InOutDebugData) const
```

AST · строки 38–48

```
40 Объявляет — UE::TScopeLock ScopeLock(CanWriteStaticAttributesCacheGuard);
42 Если (bCanWriteStaticAttributesCache.IsSet() == false)
44   Объявляет — TSet<const FTraversal*> CheckedTraversals;
45   Записывает в bCanWriteStaticAttributesCache значение CanWriteStaticAttributesInternal(*this, CheckedTraversals, InOutDebugData)
47 Возвращает bCanWriteStaticAttributesCache.GetValue()
```

<a id="sym-388338"></a>

## UE::Niagara::TraversalCache::FTraversal::ResetCachedData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.cpp, строка 50 · function

```
void UE::Niagara::TraversalCache::FTraversal::ResetCachedData() const
```

AST · строки 50–64

```
53 Объявляет — UE::TScopeLock ScopeLock(HashToTraversalDataCacheGuard);
54 Вызывает HashToTraversalDataCache.Empty()
57 Объявляет — UE::TScopeLock ScopeLock(CanWriteStaticsCacheGuard);
58 Вызывает bCanWriteStaticsCache.Reset()
61 Объявляет — UE::TScopeLock ScopeLock(CanWriteStaticAttributesCacheGuard);
62 Вызывает bCanWriteStaticAttributesCache.Reset()
```

<a id="sym-388339"></a>

## UE::Niagara::TraversalCache::FTraversal::TraverseInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.cpp, строка 66 · function

```
void UE::Niagara::TraversalCache::FTraversal::TraverseInternal(const FTraversalCallingContext & CallingContext,FStaticContext & OutLocalStaticContext,FTraversalDebugData * InOutDebugData) const
```

AST · строки 66–85

```
68 Объявляет — UE::TScopeLock ScopeLock(HashToTraversalDataCacheGuard);
70 Объявляет — FTraversalCallingContext::FContextHash CallingContextHash = CallingContext.GenerateHash();
71 Объявляет — FCachedTraversalData* CachedTraversalData = HashToTraversalDataCache.Find(CallingContextHash);
72 Если (CachedTraversalData != nullptr)
74   Записывает в OutLocalStaticContext значение CachedTraversalData->LocalStaticContext
75   Завершает вызов без значения
78 Объявляет — FTraversalLocalContext LocalContext;
79 Записывает в LocalContext.TraversalState значение CallingContext.TraversalState
80 Вызывает TraverseNode(CallingContext, LocalContext, TraversalRoot.Get(), nullptr, nullptr, InOutDebugData)
82 Записывает в CachedTraversalData значение &HashToTraversalDataCache.Add(CallingContextHash)
83 Записывает в CachedTraversalData->LocalStaticContext значение LocalContext.StaticContext
84 Записывает в OutLocalStaticContext значение LocalContext.StaticContext
```

<a id="sym-388340"></a>

## UE::Niagara::TraversalCache::FTraversal::TraverseWithVisitorInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.cpp, строка 87 · function

```
TSharedRef<const FTraversalData> UE::Niagara::TraversalCache::FTraversal::TraverseWithVisitorInternal(const FTraversalCallingContext & CallingContext,const ITraversalVisitor & Visitor,FStaticContext & OutLocalStaticContext,FTraversalDebugData * InOutDebugData) const
```

AST · строки 87–131

```
90 Объявляет — UE::TScopeLock ScopeLock(HashToTraversalDataCacheGuard);
92 Объявляет — FTraversalCallingContext::FContextHash CallingContextHash = CallingContext.GenerateHash();
93 Объявляет — FCachedTraversalData* CachedTraversalData = HashToTraversalDataCache.Find(CallingContextHash);
94 Объявляет — FGuid VisitorId = Visitor.GetVisitorId();
95 Если (CachedTraversalData != nullptr)
97   Объявляет — TSharedRef<const FTraversalData>* CachedVisitorData = CachedTraversalData->VisitorIdToTraversalData.Find(VisitorId);
98   Если (CachedVisitorData != nullptr)
100     Записывает в OutLocalStaticContext значение CachedTraversalData->LocalStaticContext
101     Возвращает *CachedVisitorData
105 Объявляет — TSharedRef<FTraversalData> TraversalData = Visitor.CreateTraversalData();
106 Объявляет — FTraversalLocalContext LocalContext;
107 Записывает в LocalContext.TraversalState значение CallingContext.TraversalState
108 Вызывает TraverseNode(CallingContext, LocalContext, TraversalRoot.Get(), &Visitor, &TraversalData.Get(), InOutDebugData)
110 Объявляет — FTraversalLocalContext UnconnectedLocalContext;
111 Записывает в UnconnectedLocalContext.TraversalState значение SetFlag(CallingContext.TraversalState, ETraversalStateFlags::UnconnectedRoot)
112 Перебор — for (const TSharedRef<FTraversalNode>& UnconnectedTraversalRoot : UnconnectedTraversalRoots)
114   Вызывает TraverseNode(CallingContext, UnconnectedLocalContext, UnconnectedTraversalRoot.Get(), &Visitor, &TraversalData.Get(), InOutDebugData)
117 Если (InOutDebugData == nullptr || InOutDebugData->HasData() == false)
121   Если (CachedTraversalData == nullptr)
123     Записывает в CachedTraversalData значение &HashToTraversalDataCache.Add(CallingContextHash)
125   Вызывает CachedTraversalData->VisitorIdToTraversalData.Add(VisitorId, TraversalData)
126   Записывает в CachedTraversalData->LocalStaticContext значение LocalContext.StaticContext
128 Записывает в OutLocalStaticContext значение LocalContext.StaticContext
130 Возвращает TraversalData
```

<a id="sym-388341"></a>

## UE::Niagara::TraversalCache::FTraversal::TraverseNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.cpp, строка 133 · function

```
void UE::Niagara::TraversalCache::FTraversal::TraverseNode(const FTraversalCallingContext & CallingContext,FTraversalLocalContext & LocalContext,const FTraversalNode & Node,const ITraversalVisitor * Visitor,FTraversalData * TraversalData,FTraversalDebugData * DebugData) const
```

AST · строки 133–170

```
137 Объявляет — bool bInSet = false;
138 Вызывает LocalContext.TraversedNodesWithState.Add(TPair<const FTraversalNode*, ETraversalStateFlags>(&Node, LocalContext.TraversalState), &bInSet)
139 Если (bInSet)
141   Завершает вызов без значения
144 Объявляет — TOptional<FSelectConnectionData> SelectConnectionData;
145 Если (Node.SelectData.IsSet())
147   Записывает в SelectConnectionData значение FSelectConnectionData()
148   Вызывает ResolveSelectConnectionData(CallingContext, LocalContext, Node, SelectConnectionData.GetValue(), DebugData)
151 Если (Node.Connections.Num() > 0)
153   Вызывает TraverseConnections(CallingContext, LocalContext, Node, SelectConnectionData, Visitor, TraversalData, DebugData)
156 Если (Node.FunctionCallData.IsSet())
158   Вызывает TraverseFunction(CallingContext, LocalContext, Node, Visitor, TraversalData, DebugData)
161 Если (Node.ParameterData.IsSet())
163   Вызывает TraverseParameters(CallingContext, LocalContext, Node, DebugData)
166 Если (Visitor != nullptr && TraversalData != nullptr)
168   Вызывает Visitor->VisitNode(LocalContext.TraversalState, Node, *TraversalData)
```

<a id="sym-388342"></a>

## UE::Niagara::TraversalCache::FTraversal::TraverseConnections

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.cpp, строка 172 · function

```
void UE::Niagara::TraversalCache::FTraversal::TraverseConnections(const FTraversalCallingContext & CallingContext,FTraversalLocalContext & LocalContext,const FTraversalNode & Node,const TOptional<FSelectConnectionData> & SelectConnectionData,const ITraversalVisitor * Visitor,FTraversalData * TraversalData,FTraversalDebugData * DebugData) const
```

AST · строки 172–192

```
176 Перебор — for (const FTraversalNode::FConnection& Connection : Node.Connections)
178   Объявляет — bool bIsSelectableConnection = SelectConnectionData.IsSet() && Connection.PinId != SelectConnectionData->SelectConnectionPinId;
179   Объявляет — bool bIsSelectedConnection = bIsSelectableConnection && Connection.PinId == SelectConnectionData->SelectedConnectionPinId;
181   Если (SelectConnectionData.IsSet() == false || CallingContext.ConnectionTraversalMode == EConnectionTraversalMode::All || (CallingContext.ConnectionTraversalMode == EConnectionTraversalMode::MatchingOnly && bIsSelectedConnection))
185     Объявляет — ETraversalStateFlags ConnectionStateFlags = bIsSelectableConnection && (bIsSelectedConnection == false) ? SetFlag(LocalContext.TraversalState, ETraversalStateFlags::CulledBySwitch) : LocalContext.TraversalState;
188     Объявляет — FScopedTraversalState ConnectionScopedTraversalState(LocalContext, ConnectionStateFlags);
189     Вызывает TraverseNode(CallingContext, LocalContext, Connection.GetNode(), Visitor, TraversalData, DebugData)
```

<a id="sym-388343"></a>

## UE::Niagara::TraversalCache::FTraversal::TraverseFunction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.cpp, строка 194 · function

```
void UE::Niagara::TraversalCache::FTraversal::TraverseFunction(const FTraversalCallingContext & CallingContext,FTraversalLocalContext & LocalContext,const FTraversalNode & Node,const ITraversalVisitor * Visitor,FTraversalData * TraversalData,FTraversalDebugData * DebugData) const
```

AST · строки 194–231

```
198 Если (Node.FunctionCallData->FunctionScriptReference.Path.IsValid() == false || HasFlag(LocalContext.TraversalState, ETraversalStateFlags::UnconnectedRoot))
201   Завершает вызов без значения
204 Объявляет — TSharedPtr<const FTraversal> CalledFunctionTraversal = FTraversalCache::GetScriptAssetTraversal( Node.FunctionCallData->FunctionScriptReference.Path, Node.FunctionCallData->FunctionScriptReference.Version, DebugData);
206 Если (CalledFunctionTraversal.IsValid() == false)
208   Завершает вызов без значения
211 Объявляет — const TMap<FGuid, FStaticContext> ExternalFunctionInputStaticContexts;
212 Объявляет — FTraversalCallingContext FunctionCallContext(CallingContext.GlobalStaticContext, ExternalFunctionInputStaticContexts);
213 Вызывает SetupFunctionCallTraversalContext(CallingContext, LocalContext, Node, FunctionCallContext)
214 Вызывает SetupFunctionCallStaticContext(CallingContext, LocalContext, Node, FunctionCallContext.FunctionCallStaticContext, DebugData)
216 Объявляет — FStaticContext TraversedFunctionLocalStaticContext;
217 Если (Visitor != nullptr && TraversalData != nullptr)
219   Объявляет — TSharedRef<const FTraversalData> FunctionTraversalData = CalledFunctionTraversal->TraverseWithVisitorInternal(FunctionCallContext, *Visitor, TraversedFunctionLocalStaticContext, DebugData);
220   Вызывает TraversalData->CalledFunctionTraversalData.Add(FFunctionCallTraversalData(Node.SourceNodeGuid, FunctionTraversalData))
222 Иначе
222   Если (CalledFunctionTraversal->CanWriteStatics(DebugData) && Node.bSourceNodeEnabled)
224     Вызывает CalledFunctionTraversal->TraverseInternal(FunctionCallContext, TraversedFunctionLocalStaticContext, DebugData)
227 Если (Node.bSourceNodeEnabled && HasFlag(LocalContext.TraversalState, ETraversalStateFlags::CulledBySwitch) == false)
229   Вызывает UpdateLocalStaticContextFromFunctionStaticWrites(TraversedFunctionLocalStaticContext, Node.FunctionCallData.GetValue(), LocalContext.StaticContext)
```

<a id="sym-388344"></a>

## UE::Niagara::TraversalCache::FTraversal::TraverseParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.cpp, строка 233 · function

```
void UE::Niagara::TraversalCache::FTraversal::TraverseParameters(const FTraversalCallingContext & CallingContext,FTraversalLocalContext & LocalContext,const FTraversalNode & Node,FTraversalDebugData * DebugData) const
```

AST · строки 233–242

```
235 Если (Node.ParameterData->WriteParameterReferences.Num() > 0 && Node.bSourceNodeEnabled && HasFlag(LocalContext.TraversalState, ETraversalStateFlags::CulledBySwitch) == false && HasFlag(LocalContext.TraversalState, ETraversalStateFlags::UnconnectedRoot) == false)
240   Вызывает UpdateLocalContextFromParameterData(CallingContext, LocalContext, Node, DebugData)
```

<a id="sym-388345"></a>

## UE::Niagara::TraversalCache::FTraversal::SetupFunctionCallStaticContext

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.cpp, строка 244 · function

```
void UE::Niagara::TraversalCache::FTraversal::SetupFunctionCallStaticContext(const FTraversalCallingContext & CallingContext,const FTraversalLocalContext & LocalContext,const FTraversalNode & Node,FStaticContext & FunctionCallStaticContext,FTraversalDebugData * DebugData)
```

AST · строки 244–327

```
248 Объявляет — const FFunctionCallData& FunctionCallData = Node.FunctionCallData.GetValue();
251 Объявляет — const FStaticContext* FunctionCallInputContext = CallingContext.ExternalFunctionInputStaticContexts.Find(Node.SourceNodeGuid);
252 Если (FunctionCallInputContext != nullptr)
254   Вызывает FunctionCallStaticContext.Append(*FunctionCallInputContext)
258 Объявляет — const FStaticContext* LocalFunctionCallInputContext = LocalContext.FunctionInputStaticContexts.Find(Node.SourceNodeGuid);
259 Если (LocalFunctionCallInputContext != nullptr)
261   Вызывает FunctionCallStaticContext.Append(*LocalFunctionCallInputContext)
266 Перебор — for (const FFunctionInputSelectValue& InputSelectValue : FunctionCallData.InputSelectValues)
268   Если (InputSelectValue.ConnectionPinId.IsSet())
270     Объявляет — const FTraversalNode* ConnectedNode = Node.GetConnectedNodeByPinId(InputSelectValue.ConnectionPinId.GetValue());
271     Если (ConnectedNode != nullptr)
273       Объявляет — TSet<const FTraversalNode*> ResolveTraversedNodes;
274       Объявляет — TOptional<FSelectValue> ConnectedInputValue = ResolveSelectValueForNode(CallingContext, LocalContext, *ConnectedNode, ResolveTraversedNodes, DebugData);
275       Если (ConnectedInputValue.IsSet())
277         Вызывает FunctionCallStaticContext.Add(InputSelectValue.InputSelectKey, ConnectedInputValue.GetValue())
281   Иначе
281     Если (InputSelectValue.LocalValue.IsSet())
283       Вызывает FunctionCallStaticContext.Add(InputSelectValue.InputSelectKey, InputSelectValue.LocalValue.GetValue())
285     Иначе
289       Объявляет — FSelectKey CurrentKey;
290       Если (InputSelectValue.OptionalPropagatedNameOverride.IsSet() == false)
292         Записывает в CurrentKey значение InputSelectValue.InputSelectKey
294       Иначе
296         Записывает в CurrentKey значение FSelectKey( ESelectKeySource::FunctionCallNode, FNiagaraVariableBase(InputSelectValue.InputSelectKey.Variable.GetType(), InputSelectValue.OptionalPropagatedNameOverride.GetValue()), NAME_None)
302       Объявляет — TOptional<FSelectValue> CurrentValue = CallingContext.FunctionCallStaticContext.GetSelectValue(CurrentKey);
303       Если (CurrentValue.IsSet())
305         Вызывает FunctionCallStaticContext.Add(InputSelectValue.InputSelectKey, CurrentValue.GetValue())
311 Объявляет — FSelectKey DebugStateKey(ESelectKeySource::ExternalConstant, SYS_PARAM_FUNCTION_DEBUG_STATE, NAME_None);
312 Если (CallingContext.GlobalStaticContext.Contains(DebugStateKey) == false)
314   Если (FunctionCallData.DebugState == ENiagaraFunctionDebugState::NoDebug)
316     Вызывает FunctionCallStaticContext.Add(DebugStateKey, FSelectValue::GetDebugStateNoDebug())
318   Иначе
318     Если (FunctionCallData.DebugState == ENiagaraFunctionDebugState::Basic)
320       Вызывает FunctionCallStaticContext.Add(DebugStateKey, FSelectValue::GetDebugStateBasic())
322     Иначе
324       Вызывает ensureMsgf(false, TEXT("Traversal encountered an unknown debug state."))
```

<a id="sym-388346"></a>

## UE::Niagara::TraversalCache::FTraversal::SetupFunctionCallTraversalContext

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.cpp, строка 329 · function

```
void UE::Niagara::TraversalCache::FTraversal::SetupFunctionCallTraversalContext(const FTraversalCallingContext & CallingContext,const FTraversalLocalContext & LocalContext,const FTraversalNode & Node,FTraversalCallingContext & FunctionCallContext)
```

AST · строки 329–341

```
332 Записывает в FunctionCallContext.FunctionCallStack значение CallingContext.FunctionCallStack
333 Вызывает FunctionCallContext.FunctionCallStack.Add(Node.SourceNodeGuid)
335 Записывает в FunctionCallContext.CallingStaticContext значение CallingContext.CallingStaticContext
336 Вызывает FunctionCallContext.CallingStaticContext.Append(LocalContext.StaticContext)
338 Записывает в FunctionCallContext.TraversalState значение Node.bSourceNodeEnabled ? LocalContext.TraversalState : SetFlag(LocalContext.TraversalState, ETraversalStateFlags::CallerDisabled)
```

<a id="sym-388347"></a>

## UE::Niagara::TraversalCache::FTraversal::UpdateLocalStaticContextFromFunctionStaticWrites

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.cpp, строка 343 · function

```
void UE::Niagara::TraversalCache::FTraversal::UpdateLocalStaticContextFromFunctionStaticWrites(const FStaticContext & FunctionCallLocalStaticContext,const FFunctionCallData & FunctionCallData,FStaticContext & LocalStaticContext)
```

AST · строки 343–364

```
345 Перебор — for (const TPair<FSelectKey, FSelectValue>& FunctionCallLocalStaticPair : FunctionCallLocalStaticContext)
347   Если (FunctionCallLocalStaticPair.Key.NamespaceModifier == NAME_None)
349     Если (FunctionCallLocalStaticPair.Key.Source == ESelectKeySource::Attribute)
351       Вызывает LocalStaticContext.Add(FunctionCallLocalStaticPair)
354   Иначе
356     Если (FunctionCallLocalStaticPair.Key.Source == ESelectKeySource::Attribute || FunctionCallLocalStaticPair.Key.Source == ESelectKeySource::ModuleOutput)
359       Объявляет — FSelectKey UpdatedKey(FunctionCallLocalStaticPair.Key.Source, FunctionCallLocalStaticPair.Key.Variable, FunctionCallData.FunctionCallName);
360       Вызывает LocalStaticContext.Add(UpdatedKey, FunctionCallLocalStaticPair.Value)
```

<a id="sym-388348"></a>

## UE::Niagara::TraversalCache::FTraversal::UpdateLocalContextFromParameterData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.cpp, строка 366 · function

```
void UE::Niagara::TraversalCache::FTraversal::UpdateLocalContextFromParameterData(const FTraversalCallingContext & CallingContext,FTraversalLocalContext & LocalContext,const FTraversalNode & Node,FTraversalDebugData * DebugData)
```

AST · строки 366–404

```
368 Перебор — for (const FParameterWrite& WriteParameterReference : Node.ParameterData->WriteParameterReferences)
370   Если (WriteParameterReference.Parameter.GetType().IsStatic())
372     Объявляет — TOptional<FSelectValue> WriteValue;
373     Если (WriteParameterReference.OptionalLocalSelectValue.IsSet())
375       Записывает в WriteValue значение WriteParameterReference.OptionalLocalSelectValue
377     Иначе
377       Если (WriteParameterReference.OptionalConnectionPinId.IsSet())
379         Объявляет — const FTraversalNode* WriteConnectedNode = Node.GetConnectedNodeByPinId(WriteParameterReference.OptionalConnectionPinId.GetValue());
380         Если (WriteConnectedNode != nullptr)
382           Объявляет — TSet<const FTraversalNode*> ResolveTraversedNodes;
383           Записывает в WriteValue значение ResolveSelectValueForNode(CallingContext, LocalContext, *WriteConnectedNode, ResolveTraversedNodes, DebugData)
386     Если (WriteValue.IsSet())
388       Если (WriteParameterReference.OptionalTargetFunctionCallNodeGuid.IsSet())
390         Вызывает LocalContext.FunctionInputStaticContexts.FindOrAdd(WriteParameterReference.OptionalTargetFunctionCallNodeGuid.GetValue()) .Add(FSelectKey(ESelectKeySource::ModuleInput, WriteParameterReference.Parameter, NAME_None), WriteValue.GetValue())
393       Иначе
395         Объявляет — ESelectKeySource SelectKeySource = ParameterFlagsToSelectKeySource(WriteParameterReference.Flags);
396         Объявляет — FName NamespaceModifier = WriteParameterReference.OptionalNamespaceModifier.IsSet() ? WriteParameterReference.OptionalNamespaceModifier.GetValue() : NAME_None;
399         Вызывает LocalContext.StaticContext.Add(FSelectKey(SelectKeySource, WriteParameterReference.Parameter, NamespaceModifier), WriteValue.GetValue())
```

<a id="sym-388349"></a>

## UE::Niagara::TraversalCache::FTraversal::ResolveSelectConnectionData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.cpp, строка 406 · function

```
void UE::Niagara::TraversalCache::FTraversal::ResolveSelectConnectionData(const FTraversalCallingContext & CallingContext,FTraversalLocalContext & LocalContext,const FTraversalNode & Node,FTraversal::FSelectConnectionData & OutSelectConnectionData,FTraversalDebugData * DebugData)
```

AST · строки 406–436

```
408 Записывает в OutSelectConnectionData.SelectConnectionPinId значение Node.SelectData->SelectConnectionPinId
409 Если (Node.SelectData->SelectMode == ESelectMode::None)
411   Завершает вызов без значения
414 Объявляет — TSet<const FTraversalNode*> ResolveTraversedNodes;
415 Объявляет — TOptional<FSelectValue> SelectValue = ResolveSelectValueForSelectData(CallingContext, LocalContext, Node, ResolveTraversedNodes, DebugData);
416 Если (SelectValue.IsSet() == false)
418   Если (DebugData != nullptr && HasFlag(LocalContext.TraversalState, ETraversalStateFlags::CulledBySwitch) == false)
420     Вызывает DebugData->AddUnresolvedSelect(CallingContext.FunctionCallStack, Node.SourceNodeGuid, Node.SelectData->SelectKey)
422   Завершает вызов без значения
425 Объявляет — const FSelectInputData* SelectInputData = Node.SelectData->FindInputDataForSelectValue(SelectValue.GetValue());
426 Если (SelectInputData == nullptr)
428   Если (DebugData != nullptr)
430     Вызывает DebugData->AddUnresolvedSelectInput(CallingContext.FunctionCallStack, Node.SourceNodeGuid, Node.SelectData->SelectKey, SelectValue.GetValue())
432   Завершает вызов без значения
435 Записывает в OutSelectConnectionData.SelectedConnectionPinId значение SelectInputData->ConnectionPinId.IsSet() ? SelectInputData->ConnectionPinId.GetValue() : FGuid()
```

<a id="sym-388350"></a>

## UE::Niagara::TraversalCache::FTraversal::ResolveSelectValueForSelectData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.cpp, строка 438 · function

```
TOptional<FSelectValue> UE::Niagara::TraversalCache::FTraversal::ResolveSelectValueForSelectData(const FTraversalCallingContext & CallingContext,const FTraversalLocalContext & LocalContext,const FTraversalNode & Node,TSet<const FTraversalNode * > & ResolveTraversedNodes,FTraversalDebugData * DebugData)
```

AST · строки 438–455

```
441 Объявляет — TOptional<FSelectValue> SelectValue;
442 Если (Node.SelectData->SelectMode == ESelectMode::Connection)
444   Объявляет — const FTraversalNode* ConnectedNode = Node.GetConnectedNodeByPinId(Node.SelectData->SelectConnectionPinId);
445   Если (ConnectedNode != nullptr)
447     Записывает в SelectValue значение ResolveSelectValueForNode(CallingContext, LocalContext, *ConnectedNode, ResolveTraversedNodes, DebugData)
450 Иначе
450   Если (Node.SelectData->SelectMode == ESelectMode::Value)
452     Записывает в SelectValue значение LocalContext.GetSelectValue(CallingContext, Node.SelectData->SelectKey)
454 Возвращает SelectValue
```

<a id="sym-388351"></a>

## UE::Niagara::TraversalCache::FTraversal::ResolveSelectValueForNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.cpp, строка 457 · function

```
TOptional<FSelectValue> UE::Niagara::TraversalCache::FTraversal::ResolveSelectValueForNode(const FTraversalCallingContext & CallingContext,const FTraversalLocalContext & LocalContext,const FTraversalNode & Node,TSet<const FTraversalNode * > & ResolveTraversedNodes,FTraversalDebugData * DebugData)
```

AST · строки 457–488

```
460 Если (ResolveTraversedNodes.Contains(&Node))
462   Возвращает TOptional<FSelectValue>()
464 Объявляет — TScopedAddToSet<FTraversalNode> ScopedAddTraversedNode(ResolveTraversedNodes, Node);
466 Если (Node.FunctionInputData.IsSet())
468   Возвращает ResolveSelectValueForFunctionInputNode(CallingContext, LocalContext, Node, ResolveTraversedNodes, DebugData)
470 Иначе
470   Если (Node.SelectData.IsSet())
472     Возвращает ResolveSelectValueForSelectNode(CallingContext, LocalContext, Node, ResolveTraversedNodes, DebugData)
474   Иначе
474     Если (Node.ParameterData.IsSet())
476       Возвращает ResolveSelectValueForParameterNode(CallingContext, LocalContext, Node, ResolveTraversedNodes, DebugData)
478     Иначе
478       Если (Node.StaticOpData.IsSet())
480         Возвращает ResolveSelectValueForOpNode(CallingContext, LocalContext, Node, ResolveTraversedNodes, DebugData)
482       Иначе
482         Если (Node.FunctionCallData.IsSet())
484           Возвращает ResolveSelectValueForFunctionCallNode(CallingContext, LocalContext, Node, ResolveTraversedNodes, DebugData)
487 Возвращает TOptional<FSelectValue>()
```

<a id="sym-388352"></a>

## UE::Niagara::TraversalCache::FTraversal::ResolveSelectValueForFunctionInputNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.cpp, строка 490 · function

```
TOptional<FSelectValue> UE::Niagara::TraversalCache::FTraversal::ResolveSelectValueForFunctionInputNode(const FTraversalCallingContext & CallingContext,const FTraversalLocalContext & LocalContext,const FTraversalNode & Node,TSet<const FTraversalNode * > & ResolveTraversedNodes,FTraversalDebugData * DebugData)
```

AST · строки 490–505

```
493 Объявляет — TOptional<FSelectValue> InputValue;
494 Записывает в InputValue значение LocalContext.GetSelectValue(CallingContext, Node.FunctionInputData->InputSelectKey)
495 Если (InputValue.IsSet() == false && Node.FunctionInputData->LocalValue.IsSet())
497   Записывает в InputValue значение Node.FunctionInputData->LocalValue
500 Если (InputValue.IsSet() == false && DebugData != nullptr)
502   Вызывает DebugData->AddUnresolvedFunctionInput(CallingContext.FunctionCallStack, Node.SourceNodeGuid, Node.FunctionInputData->InputSelectKey.Variable)
504 Возвращает InputValue
```

<a id="sym-388353"></a>

## UE::Niagara::TraversalCache::FTraversal::ResolveSelectValueForSelectNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.cpp, строка 507 · function

```
TOptional<FSelectValue> UE::Niagara::TraversalCache::FTraversal::ResolveSelectValueForSelectNode(const FTraversalCallingContext & CallingContext,const FTraversalLocalContext & LocalContext,const FTraversalNode & Node,TSet<const FTraversalNode * > & ResolveTraversedNodes,FTraversalDebugData * DebugData)
```

AST · строки 507–532

```
510 Объявляет — TOptional<FSelectValue> SelectDataValue = ResolveSelectValueForSelectData(CallingContext, LocalContext, Node, ResolveTraversedNodes, DebugData);
511 Если (SelectDataValue.IsSet() == false)
513   Возвращает TOptional<FSelectValue>()
516 Объявляет — const FSelectInputData* SelectInputData = Node.SelectData->FindInputDataForSelectValue(SelectDataValue.GetValue());
517 Если (SelectInputData == nullptr || (SelectInputData->LocalValue.IsSet() == false && SelectInputData->ConnectionPinId.IsSet() == false))
520   Возвращает TOptional<FSelectValue>()
523 Если (SelectInputData->LocalValue.IsSet())
525   Возвращает SelectInputData->LocalValue
528 Объявляет — const FTraversalNode* ConnectedNode = Node.GetConnectedNodeByPinId(SelectInputData->ConnectionPinId.GetValue());
529 Возвращает ConnectedNode != nullptr ? ResolveSelectValueForNode(CallingContext, LocalContext, *ConnectedNode, ResolveTraversedNodes, DebugData) : TOptional<FSelectValue>()
```

<a id="sym-388354"></a>

## UE::Niagara::TraversalCache::FTraversal::ResolveSelectValueForParameterNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.cpp, строка 534 · function

```
TOptional<FSelectValue> UE::Niagara::TraversalCache::FTraversal::ResolveSelectValueForParameterNode(const FTraversalCallingContext & CallingContext,const FTraversalLocalContext & LocalContext,const FTraversalNode & Node,TSet<const FTraversalNode * > & ResolveTraversedNodes,FTraversalDebugData * DebugData)
```

AST · строки 534–587

```
537 Объявляет — TOptional<FSelectValue> ReadValue;
538 Объявляет — TArray<FParameterRead> NonDiscoverReads;
539 Перебор — for (const FParameterRead& ReadParameterReference : Node.ParameterData->ReadParameterReferences)
541   Если (ReadParameterReference.bIsDiscoverRead == false)
543     Вызывает NonDiscoverReads.Add(ReadParameterReference)
547 Если (NonDiscoverReads.Num() == 1 && NonDiscoverReads[0].Parameter.GetType().IsStatic())
549   Объявляет — const FParameterRead& NonDiscoverRead = NonDiscoverReads[0];
551   Объявляет — ESelectKeySource KeySource = ParameterFlagsToSelectKeySource(NonDiscoverRead.Flags);
552   Объявляет — FName NamespaceModifier = NonDiscoverRead.OptionalNamespaceModifier.IsSet() ? NonDiscoverRead.OptionalNamespaceModifier.GetValue() : NAME_None;
555   Объявляет — FSelectKey StaticValueSelectKey(KeySource, NonDiscoverRead.Parameter, NamespaceModifier);
556   Записывает в ReadValue значение LocalContext.GetSelectValue(CallingContext, StaticValueSelectKey)
558   Если (ReadValue.IsSet() == false && NonDiscoverRead.OptionalLocalSelectValue.IsSet())
560     Записывает в ReadValue значение NonDiscoverRead.OptionalLocalSelectValue
562   Если (ReadValue.IsSet() == false && NonDiscoverRead.OptionalConnectionPinId.IsSet())
564     Объявляет — const FTraversalNode* ReadDefaultNode = Node.GetConnectedNodeByPinId(NonDiscoverRead.OptionalConnectionPinId.GetValue());
565     Если (ReadDefaultNode != nullptr)
567       Записывает в ReadValue значение ResolveSelectValueForNode(CallingContext, LocalContext, *ReadDefaultNode, ResolveTraversedNodes, DebugData)
570   Если (ReadValue.IsSet() == false)
572     Объявляет — const FTraversalNode* ExecutionConnectionNode = Node.GetConnectedNodeByPinId(Node.ParameterData->ExecutionConnectionPinId);
573     Если (ExecutionConnectionNode != nullptr)
575       Записывает в ReadValue значение ResolveStaticReadValueForNode(CallingContext, LocalContext, *ExecutionConnectionNode, StaticValueSelectKey, ResolveTraversedNodes, DebugData)
579   Если (ReadValue.IsSet() == false && DebugData != nullptr)
581     Вызывает DebugData->AddUnresolvedRead(CallingContext.FunctionCallStack, Node.SourceNodeGuid, NonDiscoverRead.Parameter)
584   Возвращает ReadValue
586 Возвращает TOptional<FSelectValue>()
```

<a id="sym-388355"></a>

## UE::Niagara::TraversalCache::FTraversal::ResolveSelectValueForOpNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.cpp, строка 589 · function

```
TOptional<FSelectValue> UE::Niagara::TraversalCache::FTraversal::ResolveSelectValueForOpNode(const FTraversalCallingContext & CallingContext,const FTraversalLocalContext & LocalContext,const FTraversalNode & Node,TSet<const FTraversalNode * > & ResolveTraversedNodes,FTraversalDebugData * DebugData)
```

AST · строки 589–641

```
592 Объявляет — TArray<int32> OpInputs;
593 Объявляет — bool bInputUnresolved = false;
594 Объявляет — int32 UnresolvedPinIndex = INDEX_NONE;
595 Цикл — for (int32 InputIndex = 0; InputIndex < Node.StaticOpData->InputData.Num() && bInputUnresolved == false; ++InputIndex)
597   Объявляет — const FStaticOpInputData& InputData = Node.StaticOpData->InputData[InputIndex];
598   Объявляет — TOptional<int32> InputValue;
599   Если (InputData.LocalValue.IsSet())
601     Записывает в InputValue значение InputData.LocalValue->NumericValue
603   Иначе
603     Если (InputData.ConnectionPinId.IsSet())
605       Объявляет — const FTraversalNode* ConnectedNode = Node.GetConnectedNodeByPinId(InputData.ConnectionPinId.GetValue());
606       Если (ConnectedNode != nullptr)
608         Объявляет — TOptional<FSelectValue> ResolvedInputValue = ResolveSelectValueForNode(CallingContext, LocalContext, *ConnectedNode, ResolveTraversedNodes, DebugData);
609         Если (ResolvedInputValue.IsSet())
611           Записывает в InputValue значение ResolvedInputValue->NumericValue
616   Если (InputValue.IsSet() == false)
618     Записывает в bInputUnresolved значение true
619     Записывает в UnresolvedPinIndex значение InputIndex
621   Иначе
623     Вызывает OpInputs.Add(InputValue.GetValue())
627 Если (bInputUnresolved == false)
629   Объявляет — const FNiagaraOpInfo* OpInfo = FNiagaraOpInfo::GetOpInfo(Node.StaticOpData->OpName);
630   Объявляет — int32 OpResult = OpInfo->StaticVariableResolveFunction.Execute(OpInputs);
631   Возвращает FSelectValue(OpResult, "OpResult")
633 Иначе
635   Если (DebugData != nullptr)
637     Вызывает DebugData->AddUnresolvedStaticOp(CallingContext.FunctionCallStack, Node.SourceNodeGuid, Node.StaticOpData->OpName, UnresolvedPinIndex)
639   Возвращает TOptional<FSelectValue>()
```

<a id="sym-388356"></a>

## UE::Niagara::TraversalCache::FTraversal::ResolveSelectValueForFunctionCallNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.cpp, строка 643 · function

```
TOptional<FSelectValue> UE::Niagara::TraversalCache::FTraversal::ResolveSelectValueForFunctionCallNode(const FTraversalCallingContext & CallingContext,const FTraversalLocalContext & LocalContext,const FTraversalNode & Node,TSet<const FTraversalNode * > & ResolveTraversedNodes,FTraversalDebugData * DebugData)
```

AST · строки 643–665

```
646 Если (Node.FunctionCallData->FunctionScriptReference.Path.IsValid() == false)
648   Возвращает TOptional<FSelectValue>()
651 Объявляет — TSharedPtr<const FTraversal> ResolveFunctionTraversal = FTraversalCache::GetScriptAssetTraversal(Node.FunctionCallData->FunctionScriptReference.Path, Node.FunctionCallData->FunctionScriptReference.Version, DebugData);
653 Если (ResolveFunctionTraversal.IsValid() == false)
655   Возвращает TOptional<FSelectValue>()
658 Объявляет — const TMap<FGuid, FStaticContext> ExternalFunctionInputStaticContexts;
659 Объявляет — FTraversalCallingContext FunctionCallContext(CallingContext.GlobalStaticContext, ExternalFunctionInputStaticContexts);
660 Вызывает SetupFunctionCallTraversalContext(CallingContext, LocalContext, Node, FunctionCallContext)
661 Вызывает SetupFunctionCallStaticContext(CallingContext, LocalContext, Node, FunctionCallContext.FunctionCallStaticContext, DebugData)
663 Объявляет — FTraversalLocalContext FunctionLocalContext;
664 Возвращает ResolveFunctionTraversal->ResolveSelectValueForFunctionTraversal(FunctionCallContext, DebugData)
```

<a id="sym-388357"></a>

## UE::Niagara::TraversalCache::FTraversal::ResolveSelectValueForFunctionTraversal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.cpp, строка 667 · function

```
TOptional<FSelectValue> UE::Niagara::TraversalCache::FTraversal::ResolveSelectValueForFunctionTraversal(const FTraversalCallingContext & FunctionCallingContext,FTraversalDebugData * DebugData) const
```

AST · строки 667–676

```
669 Если (TraversalRoot->Connections.Num() == 1)
671   Объявляет — TSet<const FTraversalNode*> ResolveTraversedNodes;
672   Объявляет — FTraversalLocalContext FunctionLocalContext;
673   Возвращает ResolveSelectValueForNode(FunctionCallingContext, FunctionLocalContext, TraversalRoot->Connections[0].GetNode(), ResolveTraversedNodes, DebugData)
675 Возвращает TOptional<FSelectValue>()
```

<a id="sym-388358"></a>

## UE::Niagara::TraversalCache::FTraversal::ResolveStaticReadValueForNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.cpp, строка 678 · function

```
TOptional<FSelectValue> UE::Niagara::TraversalCache::FTraversal::ResolveStaticReadValueForNode(const FTraversalCallingContext & CallingContext,const FTraversalLocalContext & LocalContext,const FTraversalNode & Node,FSelectKey & ReadSelectKey,TSet<const FTraversalNode * > & ResolveTraversedNodes,FTraversalDebugData * DebugData)
```

AST · строки 678–701

```
681 Если (ResolveTraversedNodes.Contains(&Node))
683   Возвращает TOptional<FSelectValue>()
685 Объявляет — TScopedAddToSet<FTraversalNode> ScopedAddTraversedNode(ResolveTraversedNodes, Node);
687 Если (Node.SelectData.IsSet())
689   Возвращает ResolveStaticReadValueForSelectNode(CallingContext, LocalContext, Node, ReadSelectKey, ResolveTraversedNodes, DebugData)
691 Иначе
691   Если (Node.ParameterData.IsSet())
693     Возвращает ResolveStaticReadValueForParameterNode(CallingContext, LocalContext, Node, ReadSelectKey, ResolveTraversedNodes, DebugData)
695   Иначе
695     Если (Node.FunctionCallData.IsSet())
697       Возвращает ResolveStaticReadValueForFunctionCallNode(CallingContext, LocalContext, Node, ReadSelectKey, ResolveTraversedNodes, DebugData)
700 Возвращает TOptional<FSelectValue>()
```

<a id="sym-388359"></a>

## UE::Niagara::TraversalCache::FTraversal::ResolveStaticReadValueForSelectNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.cpp, строка 703 · function

```
TOptional<FSelectValue> UE::Niagara::TraversalCache::FTraversal::ResolveStaticReadValueForSelectNode(const FTraversalCallingContext & CallingContext,const FTraversalLocalContext & LocalContext,const FTraversalNode & Node,FSelectKey & ReadSelectKey,TSet<const FTraversalNode * > & ResolveTraversedNodes,FTraversalDebugData * DebugData)
```

AST · строки 703–722

```
706 Объявляет — TOptional<FSelectValue> SelectDataValue = ResolveSelectValueForSelectData(CallingContext, LocalContext, Node, ResolveTraversedNodes, DebugData);
707 Если (SelectDataValue.IsSet() == false)
709   Возвращает TOptional<FSelectValue>()
712 Объявляет — const FSelectInputData* SelectInputData = Node.SelectData->FindInputDataForSelectValue(SelectDataValue.GetValue());
713 Если (SelectInputData == nullptr || SelectInputData->ConnectionPinId.IsSet() == false)
715   Возвращает TOptional<FSelectValue>()
718 Объявляет — const FTraversalNode* ConnectedNode = Node.GetConnectedNodeByPinId(SelectInputData->ConnectionPinId.GetValue());
719 Возвращает ConnectedNode != nullptr ? ResolveStaticReadValueForNode(CallingContext, LocalContext, *ConnectedNode, ReadSelectKey, ResolveTraversedNodes, DebugData) : TOptional<FSelectValue>()
```

<a id="sym-388360"></a>

## UE::Niagara::TraversalCache::FTraversal::ResolveStaticReadValueForParameterNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.cpp, строка 724 · function

```
TOptional<FSelectValue> UE::Niagara::TraversalCache::FTraversal::ResolveStaticReadValueForParameterNode(const FTraversalCallingContext & CallingContext,const FTraversalLocalContext & LocalContext,const FTraversalNode & Node,FSelectKey & ReadSelectKey,TSet<const FTraversalNode * > & ResolveTraversedNodes,FTraversalDebugData * DebugData)
```

AST · строки 724–749

```
727 Объявляет — const FParameterWrite* MatchingWriteParameterReference = Node.ParameterData->WriteParameterReferences.FindByPredicate([&ReadSelectKey] (const FParameterWrite& WriteParameterReference) { return WriteParameterReference.Parameter == ReadSelectKey.Variable; });
729 Если (MatchingWriteParameterReference != nullptr)
731   Если (MatchingWriteParameterReference->OptionalLocalSelectValue.IsSet())
733     Возвращает MatchingWriteParameterReference->OptionalLocalSelectValue
735   Если (MatchingWriteParameterReference->OptionalConnectionPinId.IsSet())
737     Объявляет — const FTraversalNode* WriteValueNode = Node.GetConnectedNodeByPinId(MatchingWriteParameterReference->OptionalConnectionPinId.GetValue());
738     Если (WriteValueNode != nullptr)
740       Возвращает ResolveSelectValueForNode(CallingContext, LocalContext, *WriteValueNode, ResolveTraversedNodes, DebugData)
745 Объявляет — const FTraversalNode* ExecutionConnectionNode = Node.GetConnectedNodeByPinId(Node.ParameterData->ExecutionConnectionPinId);
746 Возвращает ExecutionConnectionNode != nullptr ? ResolveStaticReadValueForNode(CallingContext, LocalContext, *ExecutionConnectionNode, ReadSelectKey, ResolveTraversedNodes, DebugData) : TOptional<FSelectValue>()
```

<a id="sym-388361"></a>

## UE::Niagara::TraversalCache::FTraversal::ResolveStaticReadValueForParameterNode::__anon124572b40102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.cpp, строка 728 · function

```
UE::Niagara::TraversalCache::FTraversal::ResolveStaticReadValueForParameterNode::__anon124572b40102(const FParameterWrite& WriteParameterReference)
```

Лямбда AST · строки 728–728

```
727 Захват лямбды — [&ReadSelectKey]
728 Возвращает WriteParameterReference.Parameter == ReadSelectKey.Variable
```

<a id="sym-388362"></a>

## UE::Niagara::TraversalCache::FTraversal::ResolveStaticReadValueForFunctionCallNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.cpp, строка 751 · function

```
TOptional<FSelectValue> UE::Niagara::TraversalCache::FTraversal::ResolveStaticReadValueForFunctionCallNode(const FTraversalCallingContext & CallingContext,const FTraversalLocalContext & LocalContext,const FTraversalNode & Node,FSelectKey & ReadSelectKey,TSet<const FTraversalNode * > & ResolveTraversedNodes,FTraversalDebugData * DebugData)
```

AST · строки 751–758

```
754 Объявляет — const FTraversalNode* ExecutionConnectionNode = Node.GetConnectedNodeByPinId(Node.FunctionCallData->ExecutionConnectionPinId);
755 Возвращает ExecutionConnectionNode != nullptr ? ResolveStaticReadValueForNode(CallingContext, LocalContext, *ExecutionConnectionNode, ReadSelectKey, ResolveTraversedNodes, DebugData) : TOptional<FSelectValue>()
```

<a id="sym-388363"></a>

## UE::Niagara::TraversalCache::FTraversal::CanWriteStaticsInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.cpp, строка 760 · function

```
bool UE::Niagara::TraversalCache::FTraversal::CanWriteStaticsInternal(const FTraversal & Traversal,TSet<const FTraversal * > & CheckedTraversals,FTraversalDebugData * DebugData)
```

AST · строки 760–783

```
762 Объявляет — bool bInSet = false;
763 Вызывает CheckedTraversals.Add(&Traversal, &bInSet)
764 Если (bInSet)
766   Возвращает false
769 Если (Traversal.StaticVariableWrites.Num() > 0)
771   Возвращает true
774 Перебор — for (const FScriptReference& ExternalReference : Traversal.ExternalReferences)
776   Объявляет — TSharedPtr<const FTraversal> ReferencedTraversal = FTraversalCache::GetScriptAssetTraversal(ExternalReference.Path, ExternalReference.Version, DebugData);
777   Если (ReferencedTraversal.IsValid() && CanWriteStaticsInternal(*ReferencedTraversal.Get(), CheckedTraversals, DebugData))
779     Возвращает true
782 Возвращает false
```

<a id="sym-388364"></a>

## UE::Niagara::TraversalCache::FTraversal::CanWriteStaticAttributesInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.cpp, строка 785 · function

```
bool UE::Niagara::TraversalCache::FTraversal::CanWriteStaticAttributesInternal(const FTraversal & Traversal,TSet<const FTraversal * > & CheckedTraversals,FTraversalDebugData * DebugData)
```

AST · строки 785–808

```
787 Объявляет — bool bInSet = false;
788 Вызывает CheckedTraversals.Add(&Traversal, &bInSet)
789 Если (bInSet)
791   Возвращает false
794 Если (Traversal.StaticVariableWritesToAttributes.Num() > 0)
796   Возвращает true
799 Перебор — for (const FScriptReference& ExternalReference : Traversal.ExternalReferences)
801   Объявляет — TSharedPtr<const FTraversal> ReferencedTraversal = FTraversalCache::GetScriptAssetTraversal(ExternalReference.Path, ExternalReference.Version, DebugData);
802   Если (ReferencedTraversal.IsValid() && CanWriteStaticAttributesInternal(*ReferencedTraversal.Get(), CheckedTraversals, DebugData))
804     Возвращает true
807 Возвращает false
```

<a id="sym-388365"></a>

## UE::Niagara::TraversalCache::FTraversal::GetAllConnectedNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.cpp, строка 810 · function

```
void UE::Niagara::TraversalCache::FTraversal::GetAllConnectedNodes(const FTraversalNode & Node,TSet<const FTraversalNode * > & OutNodes)
```

AST · строки 810–821

```
812 Объявляет — bool bInSet = false;
813 Вызывает OutNodes.Add(&Node, &bInSet)
814 Если (bInSet == false)
816   Перебор — for (const FTraversalNode::FConnection& Connection : Node.Connections)
818     Вызывает GetAllConnectedNodes(Connection.GetNode(), OutNodes)
```

<a id="sym-388366"></a>

## UE::Niagara::TraversalCache::FTraversal::ParameterFlagsToSelectKeySource

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.cpp, строка 823 · function

```
ESelectKeySource UE::Niagara::TraversalCache::FTraversal::ParameterFlagsToSelectKeySource(EParameterFlags ParameterFlags)
```

AST · строки 823–847

```
825 Объявляет — ESelectKeySource SelectKeySource;
826 Если (HasFlag(ParameterFlags, EParameterFlags::Attribute))
828   Записывает в SelectKeySource значение ESelectKeySource::Attribute
830 Иначе
830   Если (HasFlag(ParameterFlags, EParameterFlags::ModuleInput))
832     Записывает в SelectKeySource значение ESelectKeySource::ModuleInput
834   Иначе
834     Если (HasFlag(ParameterFlags, EParameterFlags::ModuleLocal))
836       Записывает в SelectKeySource значение ESelectKeySource::ModuleLocal
838     Иначе
838       Если (HasFlag(ParameterFlags, EParameterFlags::ModuleOutput))
840         Записывает в SelectKeySource значение ESelectKeySource::ModuleOutput
842       Иначе
844         Записывает в SelectKeySource значение ESelectKeySource::None
846 Возвращает SelectKeySource
```

<a id="sym-388367"></a>

## UE::Niagara::TraversalCache::FTraversal::FTraversal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.h, строка 22 · function

```
UE::Niagara::TraversalCache::FTraversal::FTraversal(TSharedRef<FTraversalNode> InTraversalRoot,TArray<TSharedRef<FTraversalNode>> & InUnconnectedTraversalRoots)
```

AST · строки 22–26

```
23 Инициализирует — : TraversalRoot(InTraversalRoot) , UnconnectedTraversalRoots(InUnconnectedTraversalRoots)
25 Пустое тело функции.
```

<a id="sym-388368"></a>

## UE::Niagara::TraversalCache::FTraversal::Traverse

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.h, строка 28 · prototype

```
void UE::Niagara::TraversalCache::FTraversal::Traverse(const FTraversalCallingContext &,FStaticContext & OutLocalStaticContext,FTraversalDebugData * InOutDebugData=nullptr) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388334)

<a id="sym-388369"></a>

## UE::Niagara::TraversalCache::FTraversal::TraverseWithVisitor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.h, строка 30 · prototype

```
TSharedRef<const FTraversalData> UE::Niagara::TraversalCache::FTraversal::TraverseWithVisitor(const FTraversalCallingContext & CallingContext,const ITraversalVisitor & Visitor,FTraversalDebugData * InOutDebugData=nullptr) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388335)

<a id="sym-388370"></a>

## UE::Niagara::TraversalCache::FTraversal::GetFunctionNameToNodeGuidMap

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.h, строка 32 · function

```
const TMap<FName,FGuid> & UE::Niagara::TraversalCache::FTraversal::GetFunctionNameToNodeGuidMap() const
```

Границы Ctags · строки 32–32

```
32 Возвращает FunctionNameToNodeGuidMap
```

<a id="sym-388371"></a>

## UE::Niagara::TraversalCache::FTraversal::CanWriteStatics

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.h, строка 34 · prototype

```
bool UE::Niagara::TraversalCache::FTraversal::CanWriteStatics(FTraversalDebugData * InOutDebugData=nullptr) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388336)

<a id="sym-388372"></a>

## UE::Niagara::TraversalCache::FTraversal::CanWriteStaticAttributes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.h, строка 36 · prototype

```
bool UE::Niagara::TraversalCache::FTraversal::CanWriteStaticAttributes(FTraversalDebugData * InOutDebugData=nullptr) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388337)

<a id="sym-388373"></a>

## UE::Niagara::TraversalCache::FTraversal::GetExternalReferences

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.h, строка 38 · function

```
const TSet<FScriptReference> & UE::Niagara::TraversalCache::FTraversal::GetExternalReferences() const
```

Границы Ctags · строки 38–38

```
38 Возвращает ExternalReferences
```

<a id="sym-388374"></a>

## UE::Niagara::TraversalCache::FTraversal::ResetCachedData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.h, строка 40 · prototype

```
void UE::Niagara::TraversalCache::FTraversal::ResetCachedData() const
```

[Разбор связанной реализации](symbols-0389.md#sym-388338)

<a id="sym-388375"></a>

## UE::Niagara::TraversalCache::FTraversal::FScopedTraversalState::FScopedTraversalState

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.h, строка 45 · function

```
UE::Niagara::TraversalCache::FTraversal::FScopedTraversalState::FScopedTraversalState(FTraversalLocalContext & InLocalContext,ETraversalStateFlags InRequestedState)
```

AST · строки 45–51

```
46 Инициализирует — : LocalContext(InLocalContext) , OriginalState(LocalContext.TraversalState) , RequestedState(InRequestedState)
50 Записывает в LocalContext.TraversalState значение RequestedState
```

<a id="sym-388376"></a>

## UE::Niagara::TraversalCache::FTraversal::FScopedTraversalState::~FScopedTraversalState

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.h, строка 53 · function

```
UE::Niagara::TraversalCache::FTraversal::FScopedTraversalState::~FScopedTraversalState()
```

Выполняет присваивание LocalContext.TraversalState из OriginalState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–56

```
55 Записывает в LocalContext.TraversalState значение OriginalState
```

<a id="sym-388377"></a>

## UE::Niagara::TraversalCache::FTraversal::TScopedAddToSet::TScopedAddToSet

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.h, строка 68 · function

```
UE::Niagara::TraversalCache::FTraversal::TScopedAddToSet::TScopedAddToSet(TSet<const TItem * > & InItemSet,const TItem & InItemToAdd)
```

AST · строки 68–73

```
69 Инициализирует — : ItemSet(InItemSet) , AddItem(InItemToAdd)
72 Вызывает ItemSet.Add(&AddItem)
```

<a id="sym-388378"></a>

## UE::Niagara::TraversalCache::FTraversal::TScopedAddToSet::~TScopedAddToSet

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.h, строка 75 · function

```
UE::Niagara::TraversalCache::FTraversal::TScopedAddToSet::~TScopedAddToSet()
```

Передаёт управление ItemSet.Remove с аргументами &AddItem. Сам вызов записан как отдельная инструкция.

AST · строки 75–78

```
77 Вызывает ItemSet.Remove(&AddItem)
```

<a id="sym-388379"></a>

## UE::Niagara::TraversalCache::FTraversal::TraverseInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.h, строка 91 · prototype

```
void UE::Niagara::TraversalCache::FTraversal::TraverseInternal(const FTraversalCallingContext & CallingContext,FStaticContext & OutLocalStaticContext,FTraversalDebugData * InOutDebugData) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388339)

<a id="sym-388380"></a>

## UE::Niagara::TraversalCache::FTraversal::TraverseWithVisitorInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.h, строка 93 · prototype

```
TSharedRef<const FTraversalData> UE::Niagara::TraversalCache::FTraversal::TraverseWithVisitorInternal(const FTraversalCallingContext & CallingContext,const ITraversalVisitor & Visitor,FStaticContext & OutLocalStaticContext,FTraversalDebugData * InOutDebugData) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388340)

<a id="sym-388381"></a>

## UE::Niagara::TraversalCache::FTraversal::TraverseNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.h, строка 96 · prototype

```
void UE::Niagara::TraversalCache::FTraversal::TraverseNode(const FTraversalCallingContext & CallingContext,FTraversalLocalContext & LocalContext,const FTraversalNode & Node,const ITraversalVisitor * Visitor,FTraversalData * TraversalData,FTraversalDebugData * DebugData) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388341)

<a id="sym-388382"></a>

## UE::Niagara::TraversalCache::FTraversal::TraverseConnections

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.h, строка 99 · prototype

```
void UE::Niagara::TraversalCache::FTraversal::TraverseConnections(const FTraversalCallingContext & CallingContext,FTraversalLocalContext & LocalContext,const FTraversalNode & Node,const TOptional<FSelectConnectionData> & SelectConnectionData,const ITraversalVisitor * Visitor,FTraversalData * TraversalData,FTraversalDebugData * DebugData) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388342)

<a id="sym-388383"></a>

## UE::Niagara::TraversalCache::FTraversal::TraverseFunction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.h, строка 102 · prototype

```
void UE::Niagara::TraversalCache::FTraversal::TraverseFunction(const FTraversalCallingContext & CallingContext,FTraversalLocalContext & LocalContext,const FTraversalNode & Node,const ITraversalVisitor * Visitor,FTraversalData * TraversalData,FTraversalDebugData * DebugData) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388343)

<a id="sym-388384"></a>

## UE::Niagara::TraversalCache::FTraversal::TraverseParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.h, строка 105 · prototype

```
void UE::Niagara::TraversalCache::FTraversal::TraverseParameters(const FTraversalCallingContext & CallingContext,FTraversalLocalContext & LocalContext,const FTraversalNode & Node,FTraversalDebugData * DebugData) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388344)

<a id="sym-388385"></a>

## UE::Niagara::TraversalCache::FTraversal::SetupFunctionCallStaticContext

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.h, строка 107 · prototype

```
void UE::Niagara::TraversalCache::FTraversal::SetupFunctionCallStaticContext(const FTraversalCallingContext & CallingContext,const FTraversalLocalContext & LocalContext,const FTraversalNode & Node,FStaticContext & OutFunctionCallStaticContext,FTraversalDebugData * DebugData)
```

[Разбор связанной реализации](symbols-0389.md#sym-388345)

<a id="sym-388386"></a>

## UE::Niagara::TraversalCache::FTraversal::SetupFunctionCallTraversalContext

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.h, строка 110 · prototype

```
void UE::Niagara::TraversalCache::FTraversal::SetupFunctionCallTraversalContext(const FTraversalCallingContext & CallingContext,const FTraversalLocalContext & LocalContext,const FTraversalNode & Node,FTraversalCallingContext & OutFunctionCallContext)
```

[Разбор связанной реализации](symbols-0389.md#sym-388346)

<a id="sym-388387"></a>

## UE::Niagara::TraversalCache::FTraversal::UpdateLocalStaticContextFromFunctionStaticWrites

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.h, строка 113 · prototype

```
void UE::Niagara::TraversalCache::FTraversal::UpdateLocalStaticContextFromFunctionStaticWrites(const FStaticContext & FunctionCallLocalStaticContext,const FFunctionCallData & FunctionCallData,FStaticContext & LocalStaticContext)
```

[Разбор связанной реализации](symbols-0389.md#sym-388347)

<a id="sym-388388"></a>

## UE::Niagara::TraversalCache::FTraversal::UpdateLocalContextFromParameterData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.h, строка 115 · prototype

```
void UE::Niagara::TraversalCache::FTraversal::UpdateLocalContextFromParameterData(const FTraversalCallingContext & CallingContext,FTraversalLocalContext & LocalContext,const FTraversalNode & Node,FTraversalDebugData * DebugData)
```

[Разбор связанной реализации](symbols-0389.md#sym-388348)

<a id="sym-388389"></a>

## UE::Niagara::TraversalCache::FTraversal::ResolveSelectConnectionData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.h, строка 117 · prototype

```
void UE::Niagara::TraversalCache::FTraversal::ResolveSelectConnectionData(const FTraversalCallingContext & CallingContext,FTraversalLocalContext & LocalContext,const FTraversalNode & Node,FTraversal::FSelectConnectionData & OutSelectConnectionData,FTraversalDebugData * DebugData)
```

[Разбор связанной реализации](symbols-0389.md#sym-388349)

<a id="sym-388390"></a>

## UE::Niagara::TraversalCache::FTraversal::ResolveSelectValueForSelectData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.h, строка 119 · prototype

```
TOptional<FSelectValue> UE::Niagara::TraversalCache::FTraversal::ResolveSelectValueForSelectData(const FTraversalCallingContext & CallingContext,const FTraversalLocalContext & LocalContext,const FTraversalNode & Node,TSet<const FTraversalNode * > & ResolveTraversedNodes,FTraversalDebugData * DebugData)
```

[Разбор связанной реализации](symbols-0389.md#sym-388350)

<a id="sym-388391"></a>

## UE::Niagara::TraversalCache::FTraversal::ResolveSelectValueForNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.h, строка 122 · prototype

```
TOptional<FSelectValue> UE::Niagara::TraversalCache::FTraversal::ResolveSelectValueForNode(const FTraversalCallingContext & CallingContext,const FTraversalLocalContext & LocalContext,const FTraversalNode & Node,TSet<const FTraversalNode * > & ResolveTraversedNodes,FTraversalDebugData * DebugData)
```

[Разбор связанной реализации](symbols-0389.md#sym-388351)

<a id="sym-388392"></a>

## UE::Niagara::TraversalCache::FTraversal::ResolveSelectValueForFunctionInputNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.h, строка 125 · prototype

```
TOptional<FSelectValue> UE::Niagara::TraversalCache::FTraversal::ResolveSelectValueForFunctionInputNode(const FTraversalCallingContext & CallingContext,const FTraversalLocalContext & LocalContext,const FTraversalNode & Node,TSet<const FTraversalNode * > & ResolveTraversedNodes,FTraversalDebugData * DebugData)
```

[Разбор связанной реализации](symbols-0389.md#sym-388352)

<a id="sym-388393"></a>

## UE::Niagara::TraversalCache::FTraversal::ResolveSelectValueForSelectNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.h, строка 128 · prototype

```
TOptional<FSelectValue> UE::Niagara::TraversalCache::FTraversal::ResolveSelectValueForSelectNode(const FTraversalCallingContext & CallingContext,const FTraversalLocalContext & LocalContext,const FTraversalNode & Node,TSet<const FTraversalNode * > & ResolveTraversedNodes,FTraversalDebugData * DebugData)
```

[Разбор связанной реализации](symbols-0389.md#sym-388353)

<a id="sym-388394"></a>

## UE::Niagara::TraversalCache::FTraversal::ResolveSelectValueForParameterNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.h, строка 131 · prototype

```
TOptional<FSelectValue> UE::Niagara::TraversalCache::FTraversal::ResolveSelectValueForParameterNode(const FTraversalCallingContext & CallingContext,const FTraversalLocalContext & LocalContext,const FTraversalNode & Node,TSet<const FTraversalNode * > & ResolveTraversedNodes,FTraversalDebugData * DebugData)
```

[Разбор связанной реализации](symbols-0389.md#sym-388354)

<a id="sym-388395"></a>

## UE::Niagara::TraversalCache::FTraversal::ResolveSelectValueForOpNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.h, строка 134 · prototype

```
TOptional<FSelectValue> UE::Niagara::TraversalCache::FTraversal::ResolveSelectValueForOpNode(const FTraversalCallingContext & CallingContext,const FTraversalLocalContext & LocalContext,const FTraversalNode & Node,TSet<const FTraversalNode * > & ResolveTraversedNodes,FTraversalDebugData * DebugData)
```

[Разбор связанной реализации](symbols-0389.md#sym-388355)

<a id="sym-388396"></a>

## UE::Niagara::TraversalCache::FTraversal::ResolveSelectValueForFunctionCallNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.h, строка 137 · prototype

```
TOptional<FSelectValue> UE::Niagara::TraversalCache::FTraversal::ResolveSelectValueForFunctionCallNode(const FTraversalCallingContext & CallingContext,const FTraversalLocalContext & LocalContext,const FTraversalNode & Node,TSet<const FTraversalNode * > & ResolveTraversedNodes,FTraversalDebugData * DebugData)
```

[Разбор связанной реализации](symbols-0389.md#sym-388356)

<a id="sym-388397"></a>

## UE::Niagara::TraversalCache::FTraversal::ResolveSelectValueForFunctionTraversal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.h, строка 140 · prototype

```
TOptional<FSelectValue> UE::Niagara::TraversalCache::FTraversal::ResolveSelectValueForFunctionTraversal(const FTraversalCallingContext & FunctionCallingContext,FTraversalDebugData * DebugData) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388357)

<a id="sym-388398"></a>

## UE::Niagara::TraversalCache::FTraversal::ResolveStaticReadValueForNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.h, строка 142 · prototype

```
TOptional<FSelectValue> UE::Niagara::TraversalCache::FTraversal::ResolveStaticReadValueForNode(const FTraversalCallingContext & CallingContext,const FTraversalLocalContext & LocalContext,const FTraversalNode & Node,FSelectKey & ReadSelectKey,TSet<const FTraversalNode * > & ResolveTraversedNodes,FTraversalDebugData * DebugData)
```

[Разбор связанной реализации](symbols-0389.md#sym-388358)

<a id="sym-388399"></a>

## UE::Niagara::TraversalCache::FTraversal::ResolveStaticReadValueForSelectNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.h, строка 145 · prototype

```
TOptional<FSelectValue> UE::Niagara::TraversalCache::FTraversal::ResolveStaticReadValueForSelectNode(const FTraversalCallingContext & CallingContext,const FTraversalLocalContext & LocalContext,const FTraversalNode & Node,FSelectKey & ReadSelectKey,TSet<const FTraversalNode * > & ResolveTraversedNodes,FTraversalDebugData * DebugData)
```

[Разбор связанной реализации](symbols-0389.md#sym-388359)

<a id="sym-388400"></a>

## UE::Niagara::TraversalCache::FTraversal::ResolveStaticReadValueForParameterNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.h, строка 148 · prototype

```
TOptional<FSelectValue> UE::Niagara::TraversalCache::FTraversal::ResolveStaticReadValueForParameterNode(const FTraversalCallingContext & CallingContext,const FTraversalLocalContext & LocalContext,const FTraversalNode & Node,FSelectKey & ReadSelectKey,TSet<const FTraversalNode * > & ResolveTraversedNodes,FTraversalDebugData * DebugData)
```

[Разбор связанной реализации](symbols-0389.md#sym-388360)

<a id="sym-388401"></a>

## UE::Niagara::TraversalCache::FTraversal::ResolveStaticReadValueForFunctionCallNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.h, строка 151 · prototype

```
TOptional<FSelectValue> UE::Niagara::TraversalCache::FTraversal::ResolveStaticReadValueForFunctionCallNode(const FTraversalCallingContext & CallingContext,const FTraversalLocalContext & LocalContext,const FTraversalNode & Node,FSelectKey & ReadSelectKey,TSet<const FTraversalNode * > & ResolveTraversedNodes,FTraversalDebugData * DebugData)
```

[Разбор связанной реализации](symbols-0389.md#sym-388362)

<a id="sym-388402"></a>

## UE::Niagara::TraversalCache::FTraversal::CanWriteStaticsInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.h, строка 154 · prototype

```
bool UE::Niagara::TraversalCache::FTraversal::CanWriteStaticsInternal(const FTraversal & Traversal,TSet<const FTraversal * > & CheckedTraversals,FTraversalDebugData * DebugData)
```

[Разбор связанной реализации](symbols-0389.md#sym-388363)

<a id="sym-388403"></a>

## UE::Niagara::TraversalCache::FTraversal::CanWriteStaticAttributesInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.h, строка 156 · prototype

```
bool UE::Niagara::TraversalCache::FTraversal::CanWriteStaticAttributesInternal(const FTraversal & Traversal,TSet<const FTraversal * > & CheckedTraversals,FTraversalDebugData * DebugData)
```

[Разбор связанной реализации](symbols-0389.md#sym-388364)

<a id="sym-388404"></a>

## UE::Niagara::TraversalCache::FTraversal::GetAllConnectedNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.h, строка 158 · prototype

```
void UE::Niagara::TraversalCache::FTraversal::GetAllConnectedNodes(const FTraversalNode & Node,TSet<const FTraversalNode * > & OutNodes)
```

[Разбор связанной реализации](symbols-0389.md#sym-388365)

<a id="sym-388405"></a>

## UE::Niagara::TraversalCache::FTraversal::ParameterFlagsToSelectKeySource

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/Traversal.h, строка 160 · prototype

```
ESelectKeySource UE::Niagara::TraversalCache::FTraversal::ParameterFlagsToSelectKeySource(EParameterFlags ParameterFlags)
```

[Разбор связанной реализации](symbols-0389.md#sym-388366)

<a id="sym-388406"></a>

## UE::Niagara::TraversalCache::BuilderHelpers::SortAndFilterInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.cpp, строка 33 · function

```
void UE::Niagara::TraversalCache::BuilderHelpers::SortAndFilterInputs(TArray<const UEdGraphPin * > & InputPins)
```

AST · строки 33–62

```
35 Объявляет — TArray<const UEdGraphPin*> ParameterMapInputPins;
36 Объявляет — TArray<const UEdGraphPin*> OtherNonAddPins;
37 Перебор — for (const UEdGraphPin* InputPin : InputPins)
39   Если (InputPin->PinType.PinCategory == UEdGraphSchema_Niagara::PinCategoryMisc && InputPin->PinType.PinSubCategory == UNiagaraNodeWithDynamicPins::AddPinSubCategory)
42     Переходит к следующей итерации — continue;
45   Объявляет — FNiagaraTypeDefinition PinTypeDefinition = UEdGraphSchema_Niagara::PinToTypeDefinition(InputPin);
46   Если (PinTypeDefinition.IsValid())
48     Если (PinTypeDefinition == FNiagaraTypeDefinition::GetParameterMapDef())
50       Вызывает ParameterMapInputPins.Add(InputPin)
52     Иначе
54       Вызывает OtherNonAddPins.Add(InputPin)
59 Вызывает InputPins.Empty(ParameterMapInputPins.Num() + OtherNonAddPins.Num())
60 Вызывает InputPins.Append(ParameterMapInputPins)
61 Вызывает InputPins.Append(OtherNonAddPins)
```

<a id="sym-388407"></a>

## UE::Niagara::TraversalCache::BuilderHelpers::ResolveNamespaceModifier

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.cpp, строка 64 · function

```
void UE::Niagara::TraversalCache::BuilderHelpers::ResolveNamespaceModifier(FParameterReference & ParameterReference)
```

AST · строки 64–75

```
66 Объявляет — TArray<FString> ParameterNameParts;
67 Вызывает ParameterReference.Parameter.GetName().ToString().ParseIntoArray(ParameterNameParts, TEXT("."))
69 Объявляет — FName NamespaceModifier = *ParameterNameParts[1];
70 Записывает в ParameterNameParts[1] значение "__MODIFIER__"
72 Объявляет — FName ResolvedParameterName = *FString::Join(ParameterNameParts, TEXT("."));
73 Записывает в ParameterReference.Parameter значение FNiagaraVariableBase(ParameterReference.Parameter.GetType(), ResolvedParameterName)
74 Записывает в ParameterReference.OptionalNamespaceModifier значение NamespaceModifier
```

<a id="sym-388408"></a>

## UE::Niagara::TraversalCache::BuilderHelpers::TraversalPinToNiagaraVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.cpp, строка 82 · function

```
FNiagaraVariable UE::Niagara::TraversalCache::BuilderHelpers::TraversalPinToNiagaraVariable(const UEdGraphPin & InPin)
```

AST · строки 82–91

```
84 Объявляет — bool bNeedsValue = InPin.Direction == EGPD_Input && InPin.bDefaultValueIsIgnored == false && InPin.LinkedTo.Num() == 0 && (InPin.PinType.PinCategory == UEdGraphSchema_Niagara::PinCategoryType || InPin.PinType.PinCategory == UEdGraphSchema_Niagara::PinCategoryStaticType);
89 Объявляет — FNiagaraVariable Variable = UEdGraphSchema_Niagara::PinToNiagaraVariable(&InPin, bNeedsValue);
90 Возвращает Variable
```

<a id="sym-388409"></a>

## UE::Niagara::TraversalCache::BuilderHelpers::FInputHandler::CanProvideFunctionInput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.cpp, строка 95 · function

```
bool UE::Niagara::TraversalCache::BuilderHelpers::FInputHandler::CanProvideFunctionInput() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 95–95

```
95 Возвращает true
```

<a id="sym-388410"></a>

## UE::Niagara::TraversalCache::BuilderHelpers::FInputHandler::GetFunctionInputData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.cpp, строка 97 · function

```
void UE::Niagara::TraversalCache::BuilderHelpers::FInputHandler::GetFunctionInputData(const FTraversalBuilder::FGraphNodeAndOutputPin & GraphNodeAndOutputPin,TOptional<const FFunctionInputData> & OutInputData,FTraversalBuilderDebugData * DebugData) const
```

AST · строки 97–121

```
102 Если (GraphNodeAndOutputPin.OutputPin == nullptr)
104   Завершает вызов без значения
107 Объявляет — const UNiagaraNodeInput* InputNode = CastChecked<UNiagaraNodeInput>(&GraphNodeAndOutputPin.Node);
108 Если (InputNode->Input.GetType().IsStatic() == false)
110   Завершает вызов без значения
113 Объявляет — FFunctionInputData InputData;
114 Записывает в InputData.InputSelectKey значение FSelectKey(ESelectKeySource::FunctionCallNode, InputNode->Input, NAME_None)
115 Если (InputNode->Input.IsDataAllocated())
117   Записывает в InputData.LocalValue значение FTraversalBuilder::CreateSelectValue(InputNode->Input)
120 Записывает в OutInputData значение InputData
```

<a id="sym-388411"></a>

## UE::Niagara::TraversalCache::BuilderHelpers::FMapGetHandler::CanAccessParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.cpp, строка 127 · function

```
bool UE::Niagara::TraversalCache::BuilderHelpers::FMapGetHandler::CanAccessParameters() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 127–127

```
127 Возвращает true
```

<a id="sym-388412"></a>

## UE::Niagara::TraversalCache::BuilderHelpers::FMapGetHandler::GetParameterData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.cpp, строка 129 · function

```
void UE::Niagara::TraversalCache::BuilderHelpers::FMapGetHandler::GetParameterData(const FTraversalBuilder::FGraphNodeAndOutputPin & GraphNodeAndOutputPin,TOptional<const FParameterData> & OutParameterData,TOptional<TArray<FGuid>> & OutFilteredConnectedPinIds,FTraversalBuilderDebugData * DebugData) const
```

AST · строки 129–186

```
135 Если (GraphNodeAndOutputPin.OutputPin == nullptr)
137   Завершает вызов без значения
140 Объявляет — FParameterData ParameterData;
141 Записывает в OutFilteredConnectedPinIds значение TArray<FGuid>()
143 Объявляет — const UNiagaraNodeParameterMapGet* GetNode = CastChecked<UNiagaraNodeParameterMapGet>(&GraphNodeAndOutputPin.Node);
145 Объявляет — const UEdGraphPin& ReadPin = *GraphNodeAndOutputPin.OutputPin;
146 Объявляет — FNiagaraVariable ReadVariable = TraversalPinToNiagaraVariable(ReadPin);
147 Объявляет — EParameterFlags ReadFlags = FTraversalBuilder::ExtractFlagsFromParameterName(ReadVariable.GetName());
148 Объявляет — FParameterRead& ReadParameterReference = ParameterData.ReadParameterReferences.Add_GetRef( FParameterRead(ReadVariable, ReadFlags));
151 Если (HasFlag(ReadFlags, EParameterFlags::NamespaceModifier))
153   Вызывает ResolveNamespaceModifier(ReadParameterReference)
156 Вызывает GetReadDefaultValues(*GetNode, ReadPin, ReadVariable, ReadParameterReference, OutFilteredConnectedPinIds, DebugData)
159 Объявляет — TArray<const UEdGraphPin*> OutputPins;
160 Вызывает GetNode->GetOutputPins(OutputPins)
161 Перебор — for (const UEdGraphPin* OutputPin : OutputPins)
163   Если (GetNode->IsAddPin(OutputPin) || OutputPin == &ReadPin)
165     Переходит к следующей итерации — continue;
168   Объявляет — FNiagaraVariableBase DiscoveredVariable = TraversalPinToNiagaraVariable(*OutputPin);
169   Если (DiscoveredVariable.IsValid())
171     Объявляет — EParameterFlags DiscoveredFlags = FTraversalBuilder::ExtractFlagsFromParameterName(DiscoveredVariable.GetName());
172     Объявляет — FParameterRead& DiscoveredParameterReference = ParameterData.ReadParameterReferences.Add_GetRef( FParameterRead(DiscoveredVariable, DiscoveredFlags));
174     Записывает в DiscoveredParameterReference.bIsDiscoverRead значение true
178 Объявляет — const UEdGraphPin* ParameterMapInputPin = FNiagaraStackGraphUtilities::GetParameterMapInputPin(*GetNode);
179 Если (ParameterMapInputPin != nullptr)
181   Записывает в ParameterData.ExecutionConnectionPinId значение ParameterMapInputPin->PinId
182   Вызывает OutFilteredConnectedPinIds->Add(ParameterMapInputPin->PinId)
185 Записывает в OutParameterData значение ParameterData
```

<a id="sym-388413"></a>

## UE::Niagara::TraversalCache::BuilderHelpers::FMapGetHandler::GetReadDefaultValues

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.cpp, строка 188 · function

```
void UE::Niagara::TraversalCache::BuilderHelpers::FMapGetHandler::GetReadDefaultValues(const UNiagaraNodeParameterMapGet & GetNode,const UEdGraphPin & InOutputPin,const FNiagaraVariable & ReadVariable,FParameterRead & ReadParameterReference,TOptional<TArray<FGuid>> & OutFilteredConnectedPinIds,FTraversalBuilderDebugData * DebugData)
```

AST · строки 188–259

```
196 Если (ReadVariable.IsDataInterface())
198   Завершает вызов без значения
201 Объявляет — const UNiagaraScriptVariable* ReadScriptVariable = GetNode.GetNiagaraGraph()->GetScriptVariable(ReadVariable);
202 Если (ReadScriptVariable == nullptr)
204   Завершает вызов без значения
207 Если (ReadScriptVariable->DefaultMode == ENiagaraDefaultMode::Custom)
209   Объявляет — TOptional<FNiagaraVariant> PinDefaultValue;
210   Объявляет — const UEdGraphPin* DefaultPin = GetNode.GetDefaultPin(&InOutputPin);
211   Если (DefaultPin != nullptr)
213     Если (DefaultPin->LinkedTo.Num() == 0)
215       Объявляет — FNiagaraVariable ReadDefaultVariable = TraversalPinToNiagaraVariable(*DefaultPin);
216       Если (ReadDefaultVariable.IsDataAllocated())
218         Объявляет — TArray<uint8> ReadDefaultVariableValue;
219         Вызывает ReadDefaultVariableValue.Append(ReadDefaultVariable.GetData(), ReadDefaultVariable.GetSizeInBytes())
220         Записывает в ReadParameterReference.OptionalDefaultValue значение FNiagaraVariant(ReadDefaultVariableValue)
223     Иначе
223       Если (DefaultPin->LinkedTo.Num() == 1)
225         Записывает в ReadParameterReference.OptionalConnectionPinId значение DefaultPin->PinId
226         Вызывает OutFilteredConnectedPinIds->Add(DefaultPin->PinId)
230 Иначе
230   Если (ReadScriptVariable->DefaultMode == ENiagaraDefaultMode::Value)
232     Если (ReadScriptVariable->Variable.IsDataAllocated())
234       Записывает в ReadParameterReference.OptionalDefaultValue значение FNiagaraVariant(ReadScriptVariable->Variable.GetData(), ReadScriptVariable->Variable.GetSizeInBytes())
236     Иначе
236       Если (ReadScriptVariable->GetDefaultValueVariant().IsValid())
238         Записывает в ReadParameterReference.OptionalDefaultValue значение ReadScriptVariable->GetDefaultValueVariant()
240       Иначе
240         Если (DebugData != nullptr)
242           Объявляет — FNiagaraVariable ReadVariableCopy = ReadScriptVariable->Variable;
243           Вызывает FNiagaraEditorUtilities::ResetVariableToDefaultValue(ReadVariableCopy)
244           Объявляет — FNiagaraVariant ReadVariableVariant(ReadVariableCopy.GetData(), ReadVariableCopy.GetSizeInBytes());
245           Записывает в ReadParameterReference.OptionalDefaultValue значение ReadVariableVariant
248   Иначе
248     Если (ReadScriptVariable->DefaultMode == ENiagaraDefaultMode::Binding)
250       Записывает в ReadParameterReference.OptionalDefaultBinding значение ReadScriptVariable->DefaultBinding.GetName()
253 Если (ReadParameterReference.OptionalDefaultValue.IsSet() && FTraversalBuilder::IsValidSelectValueType(ReadVariable.GetType()))
255   Объявляет — FNiagaraVariable Temp = ReadVariable;
256   Вызывает Temp.SetData(ReadParameterReference.OptionalDefaultValue->GetBytes())
257   Записывает в ReadParameterReference.OptionalLocalSelectValue значение FTraversalBuilder::CreateSelectValue(Temp)
```

<a id="sym-388414"></a>

## UE::Niagara::TraversalCache::BuilderHelpers::FMapSetHandler::CanAccessParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.cpp, строка 264 · function

```
bool UE::Niagara::TraversalCache::BuilderHelpers::FMapSetHandler::CanAccessParameters() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 264–264

```
264 Возвращает true
```

<a id="sym-388415"></a>

## UE::Niagara::TraversalCache::BuilderHelpers::FMapSetHandler::GetParameterData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.cpp, строка 266 · function

```
void UE::Niagara::TraversalCache::BuilderHelpers::FMapSetHandler::GetParameterData(const FTraversalBuilder::FGraphNodeAndOutputPin & GraphNodeAndOutputPin,TOptional<const FParameterData> & OutParameterData,TOptional<TArray<FGuid>> & OutFilteredConnectedPinIds,FTraversalBuilderDebugData * DebugData) const
```

AST · строки 266–313

```
272 Объявляет — FParameterData ParameterData;
274 Объявляет — const UNiagaraNodeParameterMapSet* SetNode = CastChecked<UNiagaraNodeParameterMapSet>(&GraphNodeAndOutputPin.Node);
275 Объявляет — TArray<const UEdGraphPin*> InputPins;
276 Вызывает SetNode->GetInputPins(InputPins)
277 Перебор — for (const UEdGraphPin* InputPin : InputPins)
279   Если (SetNode->IsAddPin(InputPin))
281     Переходит к следующей итерации — continue;
284   Объявляет — FNiagaraVariable InputVariable = TraversalPinToNiagaraVariable(*InputPin);
285   Если (InputVariable.GetType() == FNiagaraTypeDefinition::GetParameterMapDef())
287     Переходит к следующей итерации — continue;
290   Объявляет — EParameterFlags WriteFlags = FTraversalBuilder::ExtractFlagsFromParameterName(InputVariable.GetName());
291   Объявляет — FParameterWrite& WriteParameterReference = ParameterData.WriteParameterReferences.Add_GetRef( FParameterWrite(InputVariable, WriteFlags));
294   Если (HasFlag(WriteFlags, EParameterFlags::NamespaceModifier))
296     Вызывает ResolveNamespaceModifier(WriteParameterReference)
299   Объявляет — TOptional<FSelectValue> WriteSelectValue;
300   Если (InputVariable.GetType().IsStatic() && InputPin->LinkedTo.Num() == 0 && InputVariable.IsDataAllocated())
302     Записывает в WriteSelectValue значение FTraversalBuilder::CreateSelectValue(InputVariable)
306   Записывает в WriteParameterReference.OptionalConnectionPinId значение InputPin->PinId
307   Записывает в WriteParameterReference.OptionalLocalSelectValue значение WriteSelectValue
310 Объявляет — const UEdGraphPin* ParameterMapInputPin = FNiagaraStackGraphUtilities::GetParameterMapInputPin(*SetNode);
311 Записывает в ParameterData.ExecutionConnectionPinId значение ParameterMapInputPin != nullptr ? ParameterMapInputPin->PinId : FGuid()
312 Записывает в OutParameterData значение ParameterData
```

<a id="sym-388416"></a>

## UE::Niagara::TraversalCache::BuilderHelpers::FFunctionCallHandler::CanCallFunctionScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.cpp, строка 319 · function

```
bool UE::Niagara::TraversalCache::BuilderHelpers::FFunctionCallHandler::CanCallFunctionScript() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 319–319

```
319 Возвращает true
```

<a id="sym-388417"></a>

## UE::Niagara::TraversalCache::BuilderHelpers::FFunctionCallHandler::GetFunctionCallData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.cpp, строка 320 · function

```
void UE::Niagara::TraversalCache::BuilderHelpers::FFunctionCallHandler::GetFunctionCallData(const FTraversalBuilder::FGraphNodeAndOutputPin & GraphNodeAndOutputPin,TOptional<const FFunctionCallData> & OutFunctionCallData,TOptional<TArray<FGuid>> & OutFilteredConnectedPinIds,FTraversalBuilderDebugData * DebugData) const
```

AST · строки 320–388

```
326 Объявляет — const UNiagaraNodeFunctionCall* FunctionCallNode = CastChecked<UNiagaraNodeFunctionCall>(&GraphNodeAndOutputPin.Node);
328 Объявляет — FFunctionCallData FunctionCallData;
329 Записывает в FunctionCallData.FunctionScriptReference значение FScriptReference(FSoftObjectPath(FunctionCallNode->FunctionScript), FunctionCallNode->SelectedScriptVersion)
330 Записывает в FunctionCallData.FunctionCallName значение *FunctionCallNode->GetFunctionName()
331 Записывает в FunctionCallData.DebugState значение FunctionCallNode->DebugState
333 Объявляет — UNiagaraGraph* CalledGraph = FunctionCallNode->GetCalledGraph();
334 Если (CalledGraph != nullptr)
336   Объявляет — TArray<UEdGraphPin*> InputPins;
337   Вызывает FunctionCallNode->GetInputPins(InputPins)
338   Перебор — for (UEdGraphPin* InputPin : InputPins)
340     Объявляет — FNiagaraVariable InputVariable = TraversalPinToNiagaraVariable(*InputPin);
341     Объявляет — UNiagaraScriptVariable* ScriptVariable = CalledGraph->GetScriptVariable(InputPin->PersistentGuid);
342     Если (ScriptVariable == nullptr)
344       Записывает в ScriptVariable значение CalledGraph->GetScriptVariable(InputVariable)
346     Если (InputVariable.GetType().IsStatic() == false && (ScriptVariable == nullptr || ScriptVariable->GetIsStaticSwitch() == false))
348       Переходит к следующей итерации — continue;
351     Объявляет — FFunctionInputSelectValue& InputSelectValue = FunctionCallData.InputSelectValues.AddDefaulted_GetRef();
352     Записывает в InputSelectValue.InputSelectKey.Source значение ESelectKeySource::FunctionCallNode
353     Записывает в InputSelectValue.InputSelectKey.Variable значение InputVariable
355     Если (InputPin->LinkedTo.Num() == 1)
357       Записывает в InputSelectValue.ConnectionPinId значение InputPin->PinId
359     Иначе
361       Объявляет — TOptional<FSelectValue> InputVariableValue;
362       Если (InputVariable.IsDataAllocated() && FTraversalBuilder::IsValidSelectValueType(InputVariable.GetType()))
364         Записывает в InputVariableValue значение FTraversalBuilder::CreateSelectValue(InputVariable)
367       Если (InputVariableValue.IsSet())
369         Записывает в InputSelectValue.LocalValue значение InputVariableValue
371       Иначе
371         Если (ScriptVariable != nullptr && ScriptVariable->GetIsStaticSwitch())
374           Объявляет — const FNiagaraPropagatedVariable* PropagatedSwitch = FunctionCallNode->PropagatedStaticSwitchParameters.FindByPredicate( [InputVariable](const FNiagaraPropagatedVariable& PropagatedSwitch) { return PropagatedSwitch.SwitchParameter == InputVariable; });
376           Если (PropagatedSwitch != nullptr && PropagatedSwitch->PropagatedName.IsEmpty() == false)
378             Записывает в InputSelectValue.OptionalPropagatedNameOverride значение *PropagatedSwitch->PropagatedName
385 Объявляет — const UEdGraphPin* ParameterMapInputPin = FNiagaraStackGraphUtilities::GetParameterMapInputPin(*FunctionCallNode);
386 Записывает в FunctionCallData.ExecutionConnectionPinId значение ParameterMapInputPin != nullptr ? ParameterMapInputPin->PinId : FGuid()
387 Записывает в OutFunctionCallData значение FunctionCallData
```

<a id="sym-388418"></a>

## UE::Niagara::TraversalCache::BuilderHelpers::FFunctionCallHandler::GetFunctionCallData::__anon7acb6cdb0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.cpp, строка 375 · function

```
UE::Niagara::TraversalCache::BuilderHelpers::FFunctionCallHandler::GetFunctionCallData::__anon7acb6cdb0102(const FNiagaraPropagatedVariable& PropagatedSwitch)
```

Лямбда AST · строки 375–375

```
375 Захват лямбды — [InputVariable]
375 Возвращает PropagatedSwitch.SwitchParameter == InputVariable
```

<a id="sym-388419"></a>

## UE::Niagara::TraversalCache::BuilderHelpers::FStaticSwitchHandler::CanSelectInputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.cpp, строка 394 · function

```
bool UE::Niagara::TraversalCache::BuilderHelpers::FStaticSwitchHandler::CanSelectInputPin() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 394–394

```
394 Возвращает true
```

<a id="sym-388420"></a>

## UE::Niagara::TraversalCache::BuilderHelpers::FStaticSwitchHandler::GetSelectData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.cpp, строка 396 · function

```
void UE::Niagara::TraversalCache::BuilderHelpers::FStaticSwitchHandler::GetSelectData(const FTraversalBuilder::FGraphNodeAndOutputPin & GraphNodeAndOutputPin,TOptional<const FSelectData> & OutSelectData,TOptional<TArray<FGuid>> & OutFilteredConnectedPinIds,FTraversalBuilderDebugData * DebugData) const
```

AST · строки 396–431

```
402 Объявляет — FSelectData SelectData;
403 Записывает в OutFilteredConnectedPinIds значение TArray<FGuid>()
405 Объявляет — const UNiagaraNodeStaticSwitch* StaticSwitchNode = CastChecked<UNiagaraNodeStaticSwitch>(&GraphNodeAndOutputPin.Node);
406 Записывает в SelectData.SelectMode значение StaticSwitchNode->IsSetByPin() ? ESelectMode::Connection : ESelectMode::Value
408 Если (SelectData.SelectMode == ESelectMode::Value)
410   Записывает в SelectData.SelectKey значение GetSelectKey(*StaticSwitchNode)
412 Иначе
412   Если (SelectData.SelectMode == ESelectMode::Connection && StaticSwitchNode->IsSetByPin())
414     Записывает в SelectData.SelectConnectionPinId значение StaticSwitchNode->GetSelectorPin()->PinId
415     Вызывает OutFilteredConnectedPinIds->Add(SelectData.SelectConnectionPinId)
418 Если (GraphNodeAndOutputPin.OutputPin != nullptr)
420   Вызывает GetSelectInputData(*StaticSwitchNode, *GraphNodeAndOutputPin.OutputPin, SelectData.InputData, DebugData)
421   Объявляет — TArray<FGuid> SelectConnectedPinIds;
422   Перебор — for (const FSelectInputData& SelectInputData : SelectData.InputData)
424     Если (SelectInputData.ConnectionPinId.IsSet())
426       Вызывает OutFilteredConnectedPinIds->Add(SelectInputData.ConnectionPinId.GetValue())
430 Записывает в OutSelectData значение SelectData
```

<a id="sym-388421"></a>

## UE::Niagara::TraversalCache::BuilderHelpers::FStaticSwitchHandler::GetSelectKey

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.cpp, строка 434 · function

```
FSelectKey UE::Niagara::TraversalCache::BuilderHelpers::FStaticSwitchHandler::GetSelectKey(const UNiagaraNodeStaticSwitch & StaticSwitchNode) const
```

AST · строки 434–451

```
436 Если (StaticSwitchNode.SwitchTypeData.SwitchConstant != NAME_None)
438   Объявляет — const FNiagaraVariable* StaticSwitchVariable = FNiagaraConstants::FindStaticSwitchConstant(StaticSwitchNode.SwitchTypeData.SwitchConstant);
439   Возвращает StaticSwitchVariable != nullptr ? FSelectKey(ESelectKeySource::ExternalConstant, *StaticSwitchVariable, NAME_None) : FSelectKey( ESelectKeySource::ExternalConstant, FNiagaraVariableBase(StaticSwitchNode.GetInputType(), StaticSwitchNode.SwitchTypeData.SwitchConstant), NAME_None)
446 Иначе
448   Объявляет — FNiagaraVariableBase StaticSwitchVariable(StaticSwitchNode.GetInputType(), StaticSwitchNode.InputParameterName);
449   Возвращает FSelectKey(ESelectKeySource::FunctionCallNode, StaticSwitchVariable, NAME_None)
```

<a id="sym-388422"></a>

## UE::Niagara::TraversalCache::BuilderHelpers::FStaticSwitchHandler::GetSelectInputData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.cpp, строка 453 · function

```
void UE::Niagara::TraversalCache::BuilderHelpers::FStaticSwitchHandler::GetSelectInputData(const UNiagaraNodeStaticSwitch & StaticSwitchNode,const UEdGraphPin & InOutputPin,TArray<FSelectInputData> & OutInputData,FTraversalBuilderDebugData * DebugData) const
```

AST · строки 453–518

```
455 Объявляет — FNiagaraVariable OutputVariable = TraversalPinToNiagaraVariable(InOutputPin);
456 Объявляет — int32 OutputIndex = StaticSwitchNode.OutputVars.IndexOfByPredicate([OutputVariable](const FNiagaraVariable& OutputVar) { // Numeric pins can have their type changed, so it's still a match if the names match but the types don't, and // the OutputVar is numeric. return OutputVar.GetName() == OutputVariable.GetName() && (OutputVar.GetType() == OutputVariable.GetType() || OutputVar.GetType() == FNiagaraTypeDefinition::GetGenericNumericDef()); });
464 Если (OutputIndex == INDEX_NONE)
467   Объявляет — TArray<int32> OutputVarIndicesMatchedByName;
468   Цикл — for (int32 OutputVarIndex = 0; OutputVarIndex < StaticSwitchNode.OutputVars.Num(); OutputVarIndex++)
470     Если (StaticSwitchNode.OutputVars[OutputVarIndex].GetName() == OutputVariable.GetName())
472       Вызывает OutputVarIndicesMatchedByName.Add(OutputVarIndex)
475   Если (OutputVarIndicesMatchedByName.Num() == 1)
477     Записывает в OutputIndex значение OutputVarIndicesMatchedByName[0]
481 Если (OutputIndex == INDEX_NONE)
483   Если (DebugData != nullptr)
485     Вызывает DebugData->AddUnresolvedSelectOutput(StaticSwitchNode.NodeGuid, InOutputPin.PinId)
487   Завершает вызов без значения
490 Объявляет — int32 OutputNum = StaticSwitchNode.OutputVars.Num();
491 Объявляет — TArray<int32> Options = StaticSwitchNode.GetOptionValues();
492 Объявляет — TArray<UEdGraphPin*> InputPins;
493 Вызывает StaticSwitchNode.GetInputPins(InputPins)
494 Объявляет — int32 SetPins = StaticSwitchNode.IsSetByPin() ? 1 : 0;
495 Если (InputPins.Num() == (StaticSwitchNode.OutputVars.Num() * Options.Num() + SetPins))
497   Цикл — for (int32 OptionIndex = 0; OptionIndex < Options.Num(); OptionIndex++)
499     Объявляет — FSelectInputData& InputData = OutInputData.AddDefaulted_GetRef();
500     Записывает в InputData.SelectValue значение FTraversalBuilder::CreateSelectValue(StaticSwitchNode.GetInputType(), Options[OptionIndex])
502     Объявляет — int32 InputPinIndex = (OptionIndex * OutputNum) + OutputIndex;
503     Объявляет — const UEdGraphPin* InputPin = InputPins[InputPinIndex];
504     Если (InputPin->LinkedTo.Num() == 0)
506       Объявляет — FNiagaraVariable PinVariable = TraversalPinToNiagaraVariable(*InputPin);
507       Если (PinVariable.GetType().IsStatic() && PinVariable.IsDataAllocated())
509         Записывает в InputData.LocalValue значение FTraversalBuilder::CreateSelectValue(PinVariable)
512     Иначе
512       Если (InputPin->LinkedTo.Num() == 1)
514         Записывает в InputData.ConnectionPinId значение InputPin->PinId
```

<a id="sym-388423"></a>

## UE::Niagara::TraversalCache::BuilderHelpers::FStaticSwitchHandler::GetSelectInputData::__anon7acb6cdb0202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.cpp, строка 457 · function

```
UE::Niagara::TraversalCache::BuilderHelpers::FStaticSwitchHandler::GetSelectInputData::__anon7acb6cdb0202(const FNiagaraVariable& OutputVar)
```

Лямбда AST · строки 457–462

```
456 Захват лямбды — [OutputVariable]
460 Возвращает OutputVar.GetName() == OutputVariable.GetName() && (OutputVar.GetType() == OutputVariable.GetType() || OutputVar.GetType() == FNiagaraTypeDefinition::GetGenericNumericDef())
```

<a id="sym-388424"></a>

## UE::Niagara::TraversalCache::BuilderHelpers::FOpNodeHandler::CanEvaluateStaticValues

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.cpp, строка 524 · function

```
bool UE::Niagara::TraversalCache::BuilderHelpers::FOpNodeHandler::CanEvaluateStaticValues() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 524–524

```
524 Возвращает true
```

<a id="sym-388425"></a>

## UE::Niagara::TraversalCache::BuilderHelpers::FOpNodeHandler::GetStaticOpData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.cpp, строка 525 · function

```
void UE::Niagara::TraversalCache::BuilderHelpers::FOpNodeHandler::GetStaticOpData(const FTraversalBuilder::FGraphNodeAndOutputPin & GraphNodeAndOutputPin,TOptional<const FStaticOpData> & OutStaticOpData,TOptional<TArray<FGuid>> & OutFilteredConnectedPinIds,FTraversalBuilderDebugData * DebugData) const
```

AST · строки 525–574

```
531 Объявляет — const UNiagaraNodeOp* OpNode = CastChecked<UNiagaraNodeOp>(&GraphNodeAndOutputPin.Node);
532 Объявляет — const FNiagaraOpInfo* OpInfo = FNiagaraOpInfo::GetOpInfo(OpNode->OpName);
533 Если (OpInfo == nullptr || OpInfo->bSupportsStaticResolution == false || OpInfo->StaticVariableResolveFunction.IsBound() == false)
535   Завершает вызов без значения
538 Объявляет — FStaticOpData StaticOpData;
539 Записывает в StaticOpData.OpName значение OpNode->OpName
541 Объявляет — TArray<const UEdGraphPin*> InputPins;
542 Вызывает OpNode->GetInputPins(InputPins)
543 Перебор — for (const UEdGraphPin* InputPin : InputPins)
545   Если (OpNode->IsAddPin(InputPin))
547     Переходит к следующей итерации — continue;
550   Объявляет — FNiagaraVariable InputVariable = TraversalPinToNiagaraVariable(*InputPin);
551   Если (InputVariable.IsValid() == false)
553     Переходит к следующей итерации — continue;
556   Объявляет — FStaticOpInputData& OpInput = StaticOpData.InputData.AddDefaulted_GetRef();
557   Если (InputVariable.GetType().IsStatic())
559     Если (InputPin->LinkedTo.Num() == 0)
561       Если (InputVariable.IsDataAllocated())
563         Записывает в OpInput.LocalValue значение FTraversalBuilder::CreateSelectValue(InputVariable)
566     Иначе
566       Если (InputPin->LinkedTo.Num() == 1)
568         Записывает в OpInput.ConnectionPinId значение InputPin->PinId
573 Записывает в OutStaticOpData значение StaticOpData
```

<a id="sym-388426"></a>

## UE::Niagara::TraversalCache::BuilderHelpers::FRerouteNodeHandler::IsNoop

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.cpp, строка 580 · function

```
bool UE::Niagara::TraversalCache::BuilderHelpers::FRerouteNodeHandler::IsNoop() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 580–580

```
580 Возвращает true
```

<a id="sym-388427"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.cpp, строка 586 · function

```
void UE::Niagara::TraversalCache::FTraversalBuilder::Initialize()
```

AST · строки 586–602

```
588 Если (bInitialized == false)
590   Вызывает checkf(Instance == nullptr, TEXT("FTraversalBuilder initialized more than once."))
591   Записывает в Instance значение this
592   Вызывает GraphNodeHandlers.Add(UNiagaraNodeInput::StaticClass(), MakeShared<BuilderHelpers::FInputHandler>())
593   Вызывает GraphNodeHandlers.Add(UNiagaraNodeParameterMapGet::StaticClass(), MakeShared<BuilderHelpers::FMapGetHandler>())
594   Вызывает GraphNodeHandlers.Add(UNiagaraNodeParameterMapSet::StaticClass(), MakeShared<BuilderHelpers::FMapSetHandler>())
595   Вызывает GraphNodeHandlers.Add(UNiagaraNodeFunctionCall::StaticClass(), MakeShared<BuilderHelpers::FFunctionCallHandler>())
596   Вызывает GraphNodeHandlers.Add(UNiagaraNodeStaticSwitch::StaticClass(), MakeShared<BuilderHelpers::FStaticSwitchHandler>())
597   Вызывает GraphNodeHandlers.Add(UNiagaraNodeAssignment::StaticClass(), MakeShared<BuilderHelpers::FFunctionCallHandler>())
598   Вызывает GraphNodeHandlers.Add(UNiagaraNodeOp::StaticClass(), MakeShared<BuilderHelpers::FOpNodeHandler>())
599   Вызывает GraphNodeHandlers.Add(UNiagaraNodeReroute::StaticClass(), MakeShared<BuilderHelpers::FRerouteNodeHandler>())
600   Записывает в bInitialized значение true
```

<a id="sym-388428"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::~FTraversalBuilder

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.cpp, строка 604 · function

```
UE::Niagara::TraversalCache::FTraversalBuilder::~FTraversalBuilder()
```

AST · строки 604–608

```
606 Записывает в Instance значение nullptr
607 Записывает в bInitialized значение false
```

<a id="sym-388429"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::BuildTraversal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.cpp, строка 610 · function

```
TSharedRef<const FTraversal> UE::Niagara::TraversalCache::FTraversalBuilder::BuildTraversal(const UNiagaraNodeOutput & OutputNode,FTraversalBuilderDebugData * DebugData)
```

AST · строки 610–614

```
613 Возвращает GetInstance().BuildTraversalInternal(OutputNode, DebugData)
```

<a id="sym-388430"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::ResolveFunctionCallStackNames

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.cpp, строка 616 · function

```
void UE::Niagara::TraversalCache::FTraversalBuilder::ResolveFunctionCallStackNames(const UEdGraph & TopLevelGraph,const TArray<FGuid> & FunctionCallStack,TArray<FString> & OutFunctionCallNames)
```

AST · строки 616–643

```
618 Объявляет — const UEdGraph* CurrentGraph = &TopLevelGraph;
619 Цикл — for (int32 CurrentStackIndex = 0; CurrentStackIndex < FunctionCallStack.Num(); ++CurrentStackIndex)
621   Если (CurrentGraph == nullptr)
623     Выходит из ближайшего цикла или switch — break;
626   Объявляет — const FGuid& FunctionCallNodeGuid = FunctionCallStack[CurrentStackIndex];
627   Объявляет — const TObjectPtr<UEdGraphNode>* FunctionCallNodePtr = CurrentGraph->Nodes.FindByPredicate([&FunctionCallNodeGuid] (const UEdGraphNode* GraphNode) { return GraphNode->NodeGuid == FunctionCallNodeGuid; });
629   Если (FunctionCallNodePtr == nullptr)
631     Выходит из ближайшего цикла или switch — break;
634   Объявляет — const UNiagaraNodeFunctionCall* FunctionCallNode = Cast<UNiagaraNodeFunctionCall>(FunctionCallNodePtr->Get());
635   Если (FunctionCallNode == nullptr)
637     Выходит из ближайшего цикла или switch — break;
640   Вызывает OutFunctionCallNames.Add(FunctionCallNode->GetFunctionName())
641   Записывает в CurrentGraph значение FunctionCallNode->GetCalledGraph()
```

<a id="sym-388431"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::ResolveFunctionCallStackNames::__anon7acb6cdb0302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.cpp, строка 628 · function

```
UE::Niagara::TraversalCache::FTraversalBuilder::ResolveFunctionCallStackNames::__anon7acb6cdb0302(const UEdGraphNode* GraphNode)
```

Лямбда AST · строки 628–628

```
627 Захват лямбды — [&FunctionCallNodeGuid]
628 Возвращает GraphNode->NodeGuid == FunctionCallNodeGuid
```

<a id="sym-388432"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::IsValidSelectValueType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.cpp, строка 645 · function

```
bool UE::Niagara::TraversalCache::FTraversalBuilder::IsValidSelectValueType(const FNiagaraTypeDefinition & InValueType)
```

AST · строки 645–648

```
647 Возвращает GetInstance().IsValidSelectValueTypeInternal(InValueType)
```

<a id="sym-388433"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::CreateSelectValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.cpp, строка 650 · function

```
FSelectValue UE::Niagara::TraversalCache::FTraversalBuilder::CreateSelectValue(const FNiagaraTypeDefinition & InValueType,int32 InSelectNumericValue)
```

AST · строки 650–653

```
652 Возвращает GetInstance().CreateSelectValueInternal(InValueType, InSelectNumericValue)
```

<a id="sym-388434"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::CreateSelectValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.cpp, строка 655 · function

```
FSelectValue UE::Niagara::TraversalCache::FTraversalBuilder::CreateSelectValue(const FNiagaraVariable & InNiagaraVariable)
```

AST · строки 655–658

```
657 Возвращает GetInstance().CreateSelectValueInternal(InNiagaraVariable)
```

<a id="sym-388435"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::CreateSelectValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.cpp, строка 660 · function

```
FSelectValue UE::Niagara::TraversalCache::FTraversalBuilder::CreateSelectValue(bool bInBoolValue)
```

AST · строки 660–665

```
662 Объявляет — FNiagaraVariable Temp(FNiagaraTypeDefinition::GetBoolDef(), NAME_None);
663 Вызывает Temp.SetValue(FNiagaraBool(bInBoolValue))
664 Возвращает CreateSelectValue(Temp)
```

<a id="sym-388436"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::CreateSelectValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.cpp, строка 667 · function

```
FSelectValue UE::Niagara::TraversalCache::FTraversalBuilder::CreateSelectValue(UEnum * Enum,int32 EnumValue)
```

AST · строки 667–674

```
669 Объявляет — FNiagaraVariable Temp(FNiagaraTypeDefinition(Enum), NAME_None);
670 Объявляет — FNiagaraInt32 IntValue;
671 Записывает в IntValue.Value значение EnumValue
672 Вызывает Temp.SetValue(IntValue)
673 Возвращает CreateSelectValue(Temp)
```

<a id="sym-388437"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::ExtractFlagsFromParameterName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.cpp, строка 676 · function

```
EParameterFlags UE::Niagara::TraversalCache::FTraversalBuilder::ExtractFlagsFromParameterName(FName ParameterName)
```

AST · строки 676–679

```
678 Возвращает GetInstance().ExtractFlagsFromParameterNameInternal(ParameterName)
```

<a id="sym-388438"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::GetInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.cpp, строка 681 · function

```
FTraversalBuilder & UE::Niagara::TraversalCache::FTraversalBuilder::GetInstance()
```

Границы Ctags · строки 681–685

```
683 Вызывает checkf(Instance != nullptr, TEXT("FTraversalBuilder was not initialized."))
684 Возвращает *Instance
```

<a id="sym-388439"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::BuildTraversalInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.cpp, строка 687 · function

```
TSharedRef<const FTraversal> UE::Niagara::TraversalCache::FTraversalBuilder::BuildTraversalInternal(const UNiagaraNodeOutput & OutputNode,FTraversalBuilderDebugData * DebugData) const
```

AST · строки 687–745

```
690 Объявляет — TMap<FGraphNodeAndOutputPin, TSharedRef<FTraversalNode>> TraversedOutputPins;
691 Объявляет — TSet<const FTraversalNode*> TrimTraversedNodes;
692 Объявляет — TOptional<TSet<TWeakPtr<FTraversalNode>>> TraversedNoopNodesWeak;
693 Объявляет — TMap<FName, FGuid> ModuleNameToFunctionCallNodeGuid;
694 Объявляет — TSet<const FTraversalNode*> ResolveModuleInputsTraversedNodes;
696 Если (DebugData != nullptr)
698   Записывает в TraversedNoopNodesWeak значение TSet<TWeakPtr<FTraversalNode>>()
701 Объявляет — auto HandleRootGraphNode = [&](const FGraphNodeAndOutputPin& RootGraphNodeAndOutputPin) { TSharedPtr<FTraversalNode> RootNode = TraverseGraphNodeFromOutputPin(RootGraphNodeAndOutputPin, TraversedOutputPins, DebugData); ResolveModuleInputWrites(*RootNode.Get(), ModuleNameToFunctionCallNodeGuid, ResolveModuleInputsTraversedNodes); return RootNode.ToSharedRef(); };
708 Объявляет — TSharedRef<FTraversalNode> TraversalRoot = HandleRootGraphNode(FGraphNodeAndOutputPin(OutputNode, nullptr));
710 Объявляет — TArray<TSharedRef<FTraversalNode>> UnconnectedTraversalRoots;
711 Объявляет — TArray<FGraphNodeAndOutputPin> UnconnectedRoots;
712 Вызывает GetUnconnectedRoots(OutputNode, TraversedOutputPins, UnconnectedRoots)
713 Перебор — for (const FGraphNodeAndOutputPin& UnconnectedRoot : UnconnectedRoots)
715   Вызывает UnconnectedTraversalRoots.Add(HandleRootGraphNode(UnconnectedRoot))
719 Объявляет — TArray<TSharedRef<FTraversalNode>> RootsToTrim;
720 Вызывает RootsToTrim.Add(TraversalRoot)
721 Вызывает RootsToTrim.Append(UnconnectedTraversalRoots)
722 Перебор — for (TSharedRef<FTraversalNode>& RootToTrim : RootsToTrim)
724   Вызывает TrimNoops(RootToTrim.Get(), TrimTraversedNodes, TraversedNoopNodesWeak.GetPtrOrNull())
727 Если (DebugData != nullptr && TraversedNoopNodesWeak.IsSet())
730   Вызывает TraversedOutputPins.Empty()
731   Перебор — for (TWeakPtr<FTraversalNode>& TraversedNoopNodeWeak : TraversedNoopNodesWeak.GetValue())
733     Если (TraversedNoopNodeWeak.IsValid())
735       Объявляет — TSharedPtr<FTraversalNode> TraversedNoopNode = TraversedNoopNodeWeak.Pin();
736       Вызывает DebugData->AddUntrimmedNoop(TraversedNoopNode->SourceNodeGuid, TraversedNoopNode->SourceNodeTypeName)
741 Объявляет — TSharedRef<FTraversal> Traversal = MakeShared<FTraversal>(TraversalRoot, UnconnectedTraversalRoots);
742 Вызывает CollectAdditionalTraversalData(Traversal.Get())
744 Возвращает Traversal
```

<a id="sym-388440"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::BuildTraversalInternal::__anon7acb6cdb0402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.cpp, строка 702 · function

```
UE::Niagara::TraversalCache::FTraversalBuilder::BuildTraversalInternal::__anon7acb6cdb0402(const FGraphNodeAndOutputPin& RootGraphNodeAndOutputPin)
```

Лямбда AST · строки 702–706

```
701 Захват лямбды — [&]
703 Объявляет — TSharedPtr<FTraversalNode> RootNode = TraverseGraphNodeFromOutputPin(RootGraphNodeAndOutputPin, TraversedOutputPins, DebugData);
704 Вызывает ResolveModuleInputWrites(*RootNode.Get(), ModuleNameToFunctionCallNodeGuid, ResolveModuleInputsTraversedNodes)
705 Возвращает RootNode.ToSharedRef()
```

<a id="sym-388441"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::TraverseGraphNodeFromOutputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.cpp, строка 747 · function

```
TSharedPtr<FTraversalNode> UE::Niagara::TraversalCache::FTraversalBuilder::TraverseGraphNodeFromOutputPin(const FGraphNodeAndOutputPin & GraphNodeAndOutputPin,TMap<FGraphNodeAndOutputPin,TSharedRef<FTraversalNode>> & TraversedOutputPins,FTraversalBuilderDebugData * DebugData) const
```

AST · строки 747–819

```
752 Если (ensureMsgf(GraphNodeAndOutputPin.OutputPin == nullptr || GraphNodeAndOutputPin.OutputPin->Direction == EGPD_Output, TEXT("OutputPin must be using the output direction.")) == false)
754   Возвращает nullptr
757 Объявляет — TSharedRef<FTraversalNode>* ExistingTraversalNode = TraversedOutputPins.Find(GraphNodeAndOutputPin);
758 Если (ExistingTraversalNode != nullptr)
760   Возвращает *ExistingTraversalNode
763 Объявляет — const UEdGraphNode& GraphNode = GraphNodeAndOutputPin.Node;
764 Объявляет — TSharedRef<FTraversalNode> NewTraversalNode = MakeShared<FTraversalNode>();
765 Записывает в NewTraversalNode->SourceNodeGuid значение GraphNode.NodeGuid
766 Записывает в NewTraversalNode->SourceNodeTypeName значение GraphNode.GetClass()->GetFName()
767 Записывает в NewTraversalNode->bSourceNodeEnabled значение GraphNode.GetDesiredEnabledState() == ENodeEnabledState::Enabled
769 Объявляет — TOptional<TArray<FGuid>> FilteredConnectedPinIds;
770 Вызывает TraversedOutputPins.Add(GraphNodeAndOutputPin, NewTraversalNode)
771 Вызывает GatherNodeDataAndFilteredConnectedPinIds(GraphNodeAndOutputPin, NewTraversalNode, FilteredConnectedPinIds, DebugData)
773 Объявляет — TArray<const UEdGraphPin*> InputPins;
774 Перебор — for (const UEdGraphPin* Pin : GraphNode.Pins)
776   Если (Pin->Direction == EGPD_Input)
778     Вызывает InputPins.Add(Pin)
781 Вызывает BuilderHelpers::SortAndFilterInputs(InputPins)
783 Перебор — for (const UEdGraphPin* InputPin : InputPins)
785   Если (InputPin->LinkedTo.Num() > 1 && DebugData != nullptr)
787     Объявляет — TArray<TPair<FGuid, FGuid>> ConnectedNodeGuidsAndPinIds;
788     Перебор — for (const UEdGraphPin* LinkedPin : InputPin->LinkedTo)
790       Объявляет — TPair<FGuid, FGuid>& ConnectedNodeGuidAndPinId = ConnectedNodeGuidsAndPinIds.AddDefaulted_GetRef();
791       Если (LinkedPin != nullptr && LinkedPin->GetOwningNode() != nullptr)
793         Записывает в ConnectedNodeGuidAndPinId.Key значение LinkedPin->GetOwningNode()->NodeGuid
794         Записывает в ConnectedNodeGuidAndPinId.Value значение LinkedPin->PinId
798     Вызывает DebugData->AddMultipleInputConnection(TPair<FGuid, FGuid>(InputPin->GetOwningNode()->NodeGuid, InputPin->PinId), ConnectedNodeGuidsAndPinIds)
801   Если ((FilteredConnectedPinIds.IsSet() && FilteredConnectedPinIds->Contains(InputPin->PinId) == false) || InputPin->LinkedTo.Num() == 0 || InputPin->LinkedTo[0] == nullptr || InputPin->LinkedTo[0]->GetOwningNode() == nullptr)
806     Переходит к следующей итерации — continue;
809   Объявляет — const UEdGraphPin* LinkedOutputPin = InputPin->LinkedTo[0];
810   Объявляет — TSharedPtr<FTraversalNode> TraversalNodeForPin = TraverseGraphNodeFromOutputPin( FGraphNodeAndOutputPin(*LinkedOutputPin->GetOwningNode(), LinkedOutputPin), TraversedOutputPins, DebugData);
812   Если (TraversalNodeForPin.IsValid())
814     Вызывает NewTraversalNode->Connections.Add(FTraversalNode::FConnection(InputPin->PinId, TraversalNodeForPin.ToSharedRef()))
818 Возвращает NewTraversalNode
```

<a id="sym-388442"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::GatherNodeDataAndFilteredConnectedPinIds

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.cpp, строка 821 · function

```
void UE::Niagara::TraversalCache::FTraversalBuilder::GatherNodeDataAndFilteredConnectedPinIds(const FGraphNodeAndOutputPin & GraphNodeAndOutputPin,TSharedRef<FTraversalNode> NewTraversalNode,TOptional<TArray<FGuid>> & OutFilteredConnectedPinIds,FTraversalBuilderDebugData * DebugData) const
```

AST · строки 821–865

```
824 Объявляет — const UEdGraphNode& GraphNode = GraphNodeAndOutputPin.Node;
825 Объявляет — const TSharedRef<FTraversalBuilder::IGraphNodeHandler>* NodeHandlerPtr = GraphNodeHandlers.Find(GraphNode.GetClass());
826 Если (NodeHandlerPtr != nullptr)
828   Объявляет — TSharedRef<FTraversalBuilder::IGraphNodeHandler> NodeHandler = *NodeHandlerPtr;
829   Если (NodeHandler->IsNoop())
831     Объявляет — TArray<const UEdGraphPin*> InputPins;
832     Вызывает CastChecked<UNiagaraNode>(&GraphNode)->GetInputPins(InputPins)
834     Если (InputPins.Num() == 1)
836       Записывает в NewTraversalNode->bIsNoop значение true
837       Записывает в OutFilteredConnectedPinIds значение TArray<FGuid>()
838       Вызывает OutFilteredConnectedPinIds->Add(InputPins[0]->PinId)
841   Иначе
843     Если (NodeHandler->CanProvideFunctionInput())
845       Вызывает NodeHandler->GetFunctionInputData(GraphNodeAndOutputPin, NewTraversalNode->FunctionInputData, DebugData)
847     Если (NodeHandler->CanAccessParameters())
849       Вызывает NodeHandler->GetParameterData(GraphNodeAndOutputPin, NewTraversalNode->ParameterData, OutFilteredConnectedPinIds, DebugData)
851     Если (NodeHandler->CanCallFunctionScript())
853       Вызывает NodeHandler->GetFunctionCallData(GraphNodeAndOutputPin, NewTraversalNode->FunctionCallData, OutFilteredConnectedPinIds, DebugData)
855     Если (NodeHandler->CanEvaluateStaticValues())
857       Вызывает NodeHandler->GetStaticOpData(GraphNodeAndOutputPin, NewTraversalNode->StaticOpData, OutFilteredConnectedPinIds, DebugData)
859     Если (NodeHandler->CanSelectInputPin())
861       Вызывает NodeHandler->GetSelectData(GraphNodeAndOutputPin, NewTraversalNode->SelectData, OutFilteredConnectedPinIds, DebugData)
```

<a id="sym-388443"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::GetUnconnectedRoots

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.cpp, строка 867 · function

```
void UE::Niagara::TraversalCache::FTraversalBuilder::GetUnconnectedRoots(const UNiagaraNodeOutput & OutputNode,const TMap<FGraphNodeAndOutputPin,TSharedRef<FTraversalNode>> & TraversedOutputPins,TArray<FGraphNodeAndOutputPin> & OutUnconnectedRoots)
```

AST · строки 867–910

```
869 Объявляет — TSet<const UEdGraphNode*> TraversedNodes;
870 Перебор — for (const TPair<FGraphNodeAndOutputPin, TSharedRef<FTraversalNode>>& TraversedOutputPin : TraversedOutputPins)
872   Вызывает TraversedNodes.Add(&TraversedOutputPin.Key.Node)
875 Объявляет — const UEdGraph* OwningGraph = OutputNode.GetGraph();
876 Перебор — for (const UEdGraphNode* Node : OwningGraph->Nodes)
878   Если (Node->IsA<UNiagaraNodeOutput>() == false && TraversedNodes.Contains(Node) == false)
880     Объявляет — bool bHasConnectedOutput = false;
881     Объявляет — TArray<const UEdGraphPin*> OutputPins;
882     Перебор — for (const UEdGraphPin* Pin : Node->Pins)
884       Если (Pin->Direction == EGPD_Output && UNiagaraNodeWithDynamicPins::IsAddPin(Pin) == false)
886         Если (Pin->LinkedTo.Num() > 0)
888           Записывает в bHasConnectedOutput значение true
889           Выходит из ближайшего цикла или switch — break;
891         Вызывает OutputPins.Add(Pin)
894     Если (bHasConnectedOutput == false)
896       Если (OutputPins.Num() == 0)
898         Вызывает OutUnconnectedRoots.Add(FGraphNodeAndOutputPin(*Node, nullptr))
900       Иначе
902         Перебор — for (const UEdGraphPin* OutputPin : OutputPins)
904           Вызывает OutUnconnectedRoots.Add(FGraphNodeAndOutputPin(*Node, OutputPin))
```

<a id="sym-388444"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::TrimNoops

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.cpp, строка 912 · function

```
void UE::Niagara::TraversalCache::FTraversalBuilder::TrimNoops(FTraversalNode & Node,TSet<const FTraversalNode * > & TraversedNodes,TSet<TWeakPtr<FTraversalNode>> * TraversedNoopNodesWeak)
```

AST · строки 912–982

```
914 Объявляет — bool bAlreadyInSet = false;
915 Вызывает TraversedNodes.Add(&Node, &bAlreadyInSet)
916 Если (bAlreadyInSet)
918   Завершает вызов без значения
921 Объявляет — TArray<FGuid> InvalidConnectionPinIds;
922 Перебор — for (FTraversalNode::FConnection& Connection : Node.Connections)
925   Объявляет — TSharedPtr<FTraversalNode> TargetConnectionNode;
926   Объявляет — TSharedPtr<FTraversalNode> CurrentNode = Connection.Node;
927   Цикл с условием — while (CurrentNode.IsValid() && TargetConnectionNode.IsValid() == false)
929     Если (CurrentNode->bIsNoop)
931       Если (TraversedNoopNodesWeak != nullptr)
934         Вызывает TraversedNoopNodesWeak->Add(TWeakPtr<FTraversalNode>(CurrentNode))
937       Если (CurrentNode->Connections.Num() == 0)
940         Вызывает CurrentNode.Reset()
942       Иначе
942         Если (CurrentNode->Connections.Num() == 1)
945           Записывает в CurrentNode значение CurrentNode->Connections[0].Node
947         Иначе
950           Записывает в TargetConnectionNode значение CurrentNode
953     Иначе
956       Записывает в TargetConnectionNode значение CurrentNode
960   Если (TargetConnectionNode.IsValid())
964     Если (&Connection.Node.Get() != TargetConnectionNode.Get())
966       Записывает в Connection.Node значение TargetConnectionNode.ToSharedRef()
968     Вызывает TrimNoops(Connection.Node.Get(), TraversedNodes, TraversedNoopNodesWeak)
970   Иначе
973     Вызывает InvalidConnectionPinIds.Add(Connection.PinId)
977 Если (InvalidConnectionPinIds.Num() > 0)
979   Вызывает Node.Connections.RemoveAll([&InvalidConnectionPinIds](FTraversalNode::FConnection& Connection) { return InvalidConnectionPinIds.Contains(Connection.PinId); })
```

<a id="sym-388445"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::TrimNoops::__anon7acb6cdb0502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.cpp, строка 980 · function

```
UE::Niagara::TraversalCache::FTraversalBuilder::TrimNoops::__anon7acb6cdb0502(FTraversalNode::FConnection& Connection)
```

Лямбда AST · строки 980–980

```
979 Захват лямбды — [&InvalidConnectionPinIds]
980 Возвращает InvalidConnectionPinIds.Contains(Connection.PinId)
```

<a id="sym-388446"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::ResolveModuleInputWrites

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.cpp, строка 984 · function

```
void UE::Niagara::TraversalCache::FTraversalBuilder::ResolveModuleInputWrites(FTraversalNode & Node,TMap<FName,FGuid> & ModuleNameToFunctionCallNodeGuid,TSet<const FTraversalNode * > & TraversedNodes)
```

AST · строки 984–1048

```
986 Объявляет — bool bAlreadyInSet = false;
987 Вызывает TraversedNodes.Add(&Node, &bAlreadyInSet)
988 Если (bAlreadyInSet)
990   Завершает вызов без значения
993 Если (Node.FunctionCallData.IsSet())
995   Вызывает ModuleNameToFunctionCallNodeGuid.Add(Node.FunctionCallData->FunctionCallName, Node.SourceNodeGuid)
998 Если (Node.ParameterData.IsSet() && Node.ParameterData->WriteParameterReferences.Num() > 0)
1000   Объявляет — TArray<FParameterWrite> ResolvedWrites;
1001   Объявляет — bool bAnyParameterResolved = false;
1002   Перебор — for (const FParameterWrite& WriteParameterReference : Node.ParameterData->WriteParameterReferences)
1005     Объявляет — bool bParameterResolved = false;
1006     Если (HasFlag(WriteParameterReference.Flags, EParameterFlags::NamespaceUnknown))
1008       Объявляет — FNiagaraParameterHandle WriteHandle(WriteParameterReference.Parameter.GetName());
1009       Объявляет — FGuid* NodeGuid = ModuleNameToFunctionCallNodeGuid.Find(WriteHandle.GetNamespace());
1010       Если (NodeGuid != nullptr)
1012         Объявляет — FName ResolvedParameterName = *(FNiagaraConstants::ModuleNamespaceString + TEXT(".") + WriteHandle.GetName().ToString());
1013         Объявляет — FNiagaraVariableBase ResolvedParameter(WriteParameterReference.Parameter.GetType(), ResolvedParameterName);
1015         Объявляет — EParameterFlags ResolvedFlags = WriteParameterReference.Flags;
1016         Записывает в ResolvedFlags значение ClearFlag(ResolvedFlags, EParameterFlags::NamespaceUnknown)
1017         Записывает в ResolvedFlags значение SetFlag(ResolvedFlags, EParameterFlags::ModuleInput)
1019         Объявляет — FParameterWrite& ResolvedParameterWrite = ResolvedWrites.AddDefaulted_GetRef();
1020         Записывает в ResolvedParameterWrite значение WriteParameterReference
1021         Записывает в ResolvedParameterWrite.Parameter значение ResolvedParameter
1022         Записывает в ResolvedParameterWrite.Flags значение ResolvedFlags
1023         Записывает в ResolvedParameterWrite.OptionalTargetFunctionCallNodeGuid значение *NodeGuid
1025         Записывает в bParameterResolved значение true
1026         Записывает в bAnyParameterResolved значение true
1030     Если (bParameterResolved == false)
1032       Вызывает ResolvedWrites.Add(WriteParameterReference)
1036   Если (bAnyParameterResolved)
1038     Объявляет — FParameterData ResolvedParameterData = Node.ParameterData.GetValue();
1039     Записывает в ResolvedParameterData.WriteParameterReferences значение ResolvedWrites
1040     Записывает в Node.ParameterData значение ResolvedParameterData
1044 Перебор — for (const FTraversalNode::FConnection& Connection : Node.Connections)
1046   Вызывает ResolveModuleInputWrites(Connection.Node.Get(), ModuleNameToFunctionCallNodeGuid, TraversedNodes)
```

<a id="sym-388447"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::CollectAdditionalTraversalData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.cpp, строка 1050 · function

```
void UE::Niagara::TraversalCache::FTraversalBuilder::CollectAdditionalTraversalData(FTraversal & Traversal)
```

AST · строки 1050–1088

```
1052 Объявляет — TSet<const FTraversalNode*> AllNodes;
1053 Вызывает FTraversal::GetAllConnectedNodes(Traversal.TraversalRoot.Get(), AllNodes)
1055 Перебор — for (const FTraversalNode* Node : AllNodes)
1057   Если (Node->FunctionCallData.IsSet())
1059     Вызывает Traversal.FunctionNameToNodeGuidMap.Add(Node->FunctionCallData->FunctionCallName, Node->SourceNodeGuid)
1060     Если (Node->FunctionCallData->FunctionScriptReference.Path.IsValid())
1062       Вызывает Traversal.ExternalReferences.Add(Node->FunctionCallData->FunctionScriptReference)
1066   Если (Node->ParameterData.IsSet())
1068     Перебор — for (const FParameterRead& ReadParameterReference : Node->ParameterData->ReadParameterReferences)
1070       Если (ReadParameterReference.Parameter.GetType().IsStatic())
1072         Вызывает Traversal.StaticVariableReads.Add(ReadParameterReference.Parameter)
1075     Перебор — for (const FParameterWrite& WriteParameterReference : Node->ParameterData->WriteParameterReferences)
1077       Если (WriteParameterReference.Parameter.GetType().IsStatic())
1079         Вызывает Traversal.StaticVariableWrites.Add(WriteParameterReference.Parameter)
1080         Если (HasFlag(WriteParameterReference.Flags, EParameterFlags::Attribute))
1082           Вызывает Traversal.StaticVariableWritesToAttributes.Add(WriteParameterReference.Parameter)
```

<a id="sym-388448"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::IsValidSelectValueTypeInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.cpp, строка 1090 · function

```
bool UE::Niagara::TraversalCache::FTraversalBuilder::IsValidSelectValueTypeInternal(const FNiagaraTypeDefinition & InValueType) const
```

AST · строки 1090–1101

```
1092 Объявляет — UE::TScopeLock ScopeLock(IsValidSelectValueTypeCacheGuard);
1094 Объявляет — bool* bIsValidType = IsValidSelectValueTypeCache.Find(InValueType);
1095 Если (bIsValidType == nullptr)
1097   Объявляет — TSharedPtr<INiagaraEditorTypeUtilities, ESPMode::ThreadSafe> ValueTypeUtilities = FNiagaraEditorModule::Get().GetTypeUtilities(InValueType);
1098   Записывает в bIsValidType значение &IsValidSelectValueTypeCache.Add(InValueType, ValueTypeUtilities.IsValid() && ValueTypeUtilities->CanBeSelectValue())
1100 Возвращает *bIsValidType
```

<a id="sym-388449"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::CreateSelectValueInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.cpp, строка 1103 · function

```
FSelectValue UE::Niagara::TraversalCache::FTraversalBuilder::CreateSelectValueInternal(const FNiagaraVariable & InVariableValue) const
```

AST · строки 1103–1128

```
1105 Объявляет — UE::TScopeLock ScopeLock(SelectValueCacheGuard);
1107 Объявляет — const FNiagaraTypeDefinition& VariableType = InVariableValue.GetType();
1108 Объявляет — UObject* TypeObject = VariableType.IsEnum() ? (UObject*)VariableType.GetEnum() : (UObject*)VariableType.GetStruct();
1109 Если (TypeObject == nullptr)
1111   Объявляет — static FSelectValue Invalid(INDEX_NONE, NAME_None);
1112   Возвращает Invalid
1115 Объявляет — FSelectValueCacheKey CacheKey;
1116 Записывает в CacheKey.TypeObjectKey значение FObjectKey(TypeObject)
1117 Вызывает CacheKey.VariableData.Append(InVariableValue.GetData(), InVariableValue.GetSizeInBytes())
1119 Объявляет — FSelectValue* SelectValue = SelectValueCache.Find(CacheKey);
1120 Если (SelectValue == nullptr)
1122   Объявляет — TSharedPtr<INiagaraEditorTypeUtilities, ESPMode::ThreadSafe> ValueTypeUtilities = FNiagaraEditorModule::Get().GetTypeUtilities(VariableType);
1123   Объявляет — int32 SelectNumericValue = ValueTypeUtilities->VariableToSelectNumericValue(InVariableValue);
1124   Объявляет — FName SelectValueDebugName = ValueTypeUtilities->GetDebugNameForSelectValue(VariableType, SelectNumericValue);
1125   Записывает в SelectValue значение &SelectValueCache.Add(CacheKey, FSelectValue(SelectNumericValue, SelectValueDebugName))
1127 Возвращает *SelectValue
```

<a id="sym-388450"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::CreateSelectValueInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.cpp, строка 1130 · function

```
FSelectValue UE::Niagara::TraversalCache::FTraversalBuilder::CreateSelectValueInternal(const FNiagaraTypeDefinition & ValueType,int32 SelectNumericValue) const
```

AST · строки 1130–1153

```
1132 Объявляет — UE::TScopeLock ScopeLock(SelectValueCacheGuard);
1134 Объявляет — UObject* TypeObject = ValueType.IsEnum() ? (UObject*)ValueType.GetEnum() : (UObject*)ValueType.GetStruct();
1135 Если (TypeObject == nullptr)
1137   Объявляет — static FSelectValue Invalid(INDEX_NONE, NAME_None);
1138   Возвращает Invalid
1141 Объявляет — FSelectValueCacheKey CacheKey;
1142 Записывает в CacheKey.TypeObjectKey значение FObjectKey(TypeObject)
1143 Записывает в CacheKey.SelectNumericValue значение SelectNumericValue
1145 Объявляет — FSelectValue* SelectValue = SelectValueCache.Find(CacheKey);
1146 Если (SelectValue == nullptr)
1148   Объявляет — TSharedPtr<INiagaraEditorTypeUtilities, ESPMode::ThreadSafe> ValueTypeUtilities = FNiagaraEditorModule::Get().GetTypeUtilities(ValueType);
1149   Объявляет — FName SelectValueDebugName = ValueTypeUtilities->GetDebugNameForSelectValue(ValueType, SelectNumericValue);
1150   Записывает в SelectValue значение &SelectValueCache.Add(CacheKey, FSelectValue(SelectNumericValue, SelectValueDebugName))
1152 Возвращает *SelectValue
```

<a id="sym-388451"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::ExtractFlagsFromParameterNameInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.cpp, строка 1155 · function

```
EParameterFlags UE::Niagara::TraversalCache::FTraversalBuilder::ExtractFlagsFromParameterNameInternal(FName ParameterName) const
```

AST · строки 1155–1217

```
1157 Объявляет — UE::TScopeLock ScopeLock(ExtractedParameterFlagCacheGuard);
1159 Объявляет — EParameterFlags* CachedFlags = ExtractedParameterFlagCache.Find(ParameterName);
1160 Если (CachedFlags != nullptr)
1162   Возвращает *CachedFlags
1165 Объявляет — EParameterFlags Flags = EParameterFlags::None;
1166 Объявляет — FNiagaraParameterHandle ParameterHandle(ParameterName);
1167 Если (ParameterHandle.GetNamespace() == NAME_None)
1169   Записывает в Flags значение EParameterFlags::InvalidParameterName
1171 Иначе
1171   Если (ParameterHandle.IsModuleHandle())
1173     Записывает в Flags значение EParameterFlags::ModuleInput
1175   Иначе
1175     Если (ParameterHandle.IsLocalHandle())
1177       Записывает в Flags значение EParameterFlags::ModuleLocal
1179     Иначе
1179       Если (ParameterHandle.IsOutputHandle())
1181         Объявляет — FNiagaraParameterHandle ParameterSubHandle(ParameterHandle.GetName());
1182         Записывает в Flags значение ParameterSubHandle.GetNamespace() != NAME_None ? EParameterFlags::ModuleOutput | EParameterFlags::NamespaceModifier : EParameterFlags::InvalidParameterName
1186       Иначе
1186         Если (ParameterHandle.IsSystemHandle() || ParameterHandle.IsEmitterHandle() || ParameterHandle.IsParticleAttributeHandle() || ParameterHandle.IsStackContextHandle())
1188           Записывает в Flags значение EParameterFlags::Attribute
1189           Объявляет — FNiagaraParameterHandle ParameterSubHandle(ParameterHandle.GetName());
1190           Объявляет — FName NamespaceModifier = ParameterSubHandle.GetNamespace();
1191           Если (NamespaceModifier != NAME_None && NamespaceModifier != FNiagaraConstants::PreviousNamespace && NamespaceModifier != FNiagaraConstants::InitialNamespace && NamespaceModifier != FNiagaraConstants::OwnerNamespace)
1198             Записывает в Flags значение Flags | EParameterFlags::NamespaceModifier
1199             Если (NamespaceModifier == FNiagaraConstants::ModuleNamespace)
1201               Записывает в Flags значение Flags | EParameterFlags::ModuleOutput
1205         Иначе
1205           Если (ParameterHandle.IsEngineHandle() || ParameterHandle.IsDataInstanceHandle() || ParameterHandle.IsParameterCollectionHandle() || ParameterHandle.IsUserHandle())
1208             Записывает в Flags значение EParameterFlags::External
1210           Иначе
1212             Записывает в Flags значение EParameterFlags::NamespaceUnknown
1215 Вызывает ExtractedParameterFlagCache.Add(ParameterName, Flags)
1216 Возвращает Flags
```

<a id="sym-388452"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::FGraphNodeAndOutputPin::FGraphNodeAndOutputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.h, строка 36 · function

```
UE::Niagara::TraversalCache::FTraversalBuilder::FGraphNodeAndOutputPin::FGraphNodeAndOutputPin(const UEdGraphNode & InNode,const UEdGraphPin * InOutputPin)
```

AST · строки 36–40

```
37 Инициализирует — : Node(InNode) , OutputPin(InOutputPin)
39 Пустое тело функции.
```

<a id="sym-388453"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::FGraphNodeAndOutputPin::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.h, строка 42 · function

```
bool UE::Niagara::TraversalCache::FTraversalBuilder::FGraphNodeAndOutputPin::operator ==(const FGraphNodeAndOutputPin & Other) const
```

AST · строки 42–45

```
44 Возвращает &Node == &Other.Node && OutputPin == Other.OutputPin
```

<a id="sym-388454"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::GetTypeHash

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.h, строка 47 · function

```
uint32 UE::Niagara::TraversalCache::FTraversalBuilder::GetTypeHash(const FGraphNodeAndOutputPin & NodeAndPin)
```

AST · строки 47–50

```
49 Возвращает HashCombine(GetTypeHash(&NodeAndPin.Node), GetTypeHash(NodeAndPin.OutputPin))
```

<a id="sym-388455"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::IGraphNodeHandler::~IGraphNodeHandler

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.h, строка 59 · prototype

```
UE::Niagara::TraversalCache::FTraversalBuilder::IGraphNodeHandler::~IGraphNodeHandler()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-388456"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::IGraphNodeHandler::IsNoop

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.h, строка 61 · prototype

```
bool UE::Niagara::TraversalCache::FTraversalBuilder::IGraphNodeHandler::IsNoop() const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-388457"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::IGraphNodeHandler::CanProvideFunctionInput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.h, строка 63 · prototype

```
bool UE::Niagara::TraversalCache::FTraversalBuilder::IGraphNodeHandler::CanProvideFunctionInput() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-388458"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::IGraphNodeHandler::GetFunctionInputData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.h, строка 64 · prototype

```
void UE::Niagara::TraversalCache::FTraversalBuilder::IGraphNodeHandler::GetFunctionInputData(const FGraphNodeAndOutputPin & GraphNodeAndOutputPin,TOptional<const FFunctionInputData> & OutInputData,FTraversalBuilderDebugData * DebugData) const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-388459"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::IGraphNodeHandler::CanAccessParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.h, строка 69 · prototype

```
bool UE::Niagara::TraversalCache::FTraversalBuilder::IGraphNodeHandler::CanAccessParameters() const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-388460"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::IGraphNodeHandler::GetParameterData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.h, строка 70 · prototype

```
void UE::Niagara::TraversalCache::FTraversalBuilder::IGraphNodeHandler::GetParameterData(const FGraphNodeAndOutputPin & GraphNodeAndOutputPin,TOptional<const FParameterData> & OutParameterData,TOptional<TArray<FGuid>> & OutFilteredConnectedPinIds,FTraversalBuilderDebugData * DebugData) const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-388461"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::IGraphNodeHandler::CanSelectInputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.h, строка 76 · prototype

```
bool UE::Niagara::TraversalCache::FTraversalBuilder::IGraphNodeHandler::CanSelectInputPin() const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-388462"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::IGraphNodeHandler::GetSelectData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.h, строка 77 · prototype

```
void UE::Niagara::TraversalCache::FTraversalBuilder::IGraphNodeHandler::GetSelectData(const FGraphNodeAndOutputPin & GraphNodeAndOutputPin,TOptional<const FSelectData> & OutSelectData,TOptional<TArray<FGuid>> & OutFilteredConnectedPinIds,FTraversalBuilderDebugData * DebugData) const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-388463"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::IGraphNodeHandler::CanCallFunctionScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.h, строка 83 · prototype

```
bool UE::Niagara::TraversalCache::FTraversalBuilder::IGraphNodeHandler::CanCallFunctionScript() const
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-388464"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::IGraphNodeHandler::GetFunctionCallData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.h, строка 84 · prototype

```
void UE::Niagara::TraversalCache::FTraversalBuilder::IGraphNodeHandler::GetFunctionCallData(const FGraphNodeAndOutputPin & GraphNodeAndOutputPin,TOptional<const FFunctionCallData> & OutFunctionCallData,TOptional<TArray<FGuid>> & OutFilteredConnectedPinIds,FTraversalBuilderDebugData * DebugData) const
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-388465"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::IGraphNodeHandler::CanEvaluateStaticValues

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.h, строка 90 · prototype

```
bool UE::Niagara::TraversalCache::FTraversalBuilder::IGraphNodeHandler::CanEvaluateStaticValues() const
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-388466"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::IGraphNodeHandler::GetStaticOpData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.h, строка 91 · prototype

```
void UE::Niagara::TraversalCache::FTraversalBuilder::IGraphNodeHandler::GetStaticOpData(const FGraphNodeAndOutputPin & GraphNodeAndOutputPin,TOptional<const FStaticOpData> & OutStaticOpData,TOptional<TArray<FGuid>> & OutFilteredConnectedPinIds,FTraversalBuilderDebugData * DebugData) const
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-388467"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::FGraphNodeHandler::IsNoop

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.h, строка 101 · function

```
bool UE::Niagara::TraversalCache::FTraversalBuilder::FGraphNodeHandler::IsNoop() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 101–101

```
101 Возвращает false
```

<a id="sym-388468"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::FGraphNodeHandler::CanProvideFunctionInput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.h, строка 103 · function

```
bool UE::Niagara::TraversalCache::FTraversalBuilder::FGraphNodeHandler::CanProvideFunctionInput() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 103–103

```
103 Возвращает false
```

<a id="sym-388469"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::FGraphNodeHandler::GetFunctionInputData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.h, строка 104 · function

```
void UE::Niagara::TraversalCache::FTraversalBuilder::FGraphNodeHandler::GetFunctionInputData(const FGraphNodeAndOutputPin & GraphNodeAndOutputPin,TOptional<const FFunctionInputData> & OutInputData,FTraversalBuilderDebugData * DebugData) const
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 104–107

```
107 Вызывает unimplemented()
```

<a id="sym-388470"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::FGraphNodeHandler::CanAccessParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.h, строка 109 · function

```
bool UE::Niagara::TraversalCache::FTraversalBuilder::FGraphNodeHandler::CanAccessParameters() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 109–109

```
109 Возвращает false
```

<a id="sym-388471"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::FGraphNodeHandler::GetParameterData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.h, строка 110 · function

```
void UE::Niagara::TraversalCache::FTraversalBuilder::FGraphNodeHandler::GetParameterData(const FGraphNodeAndOutputPin & GraphNodeAndOutputPin,TOptional<const FParameterData> & OutParameterData,TOptional<TArray<FGuid>> & OutFilteredConnectedPinIds,FTraversalBuilderDebugData * DebugData) const
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 110–114

```
114 Вызывает unimplemented()
```

<a id="sym-388472"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::FGraphNodeHandler::CanSelectInputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.h, строка 116 · function

```
bool UE::Niagara::TraversalCache::FTraversalBuilder::FGraphNodeHandler::CanSelectInputPin() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 116–116

```
116 Возвращает false
```

<a id="sym-388473"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::FGraphNodeHandler::GetSelectData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.h, строка 117 · function

```
void UE::Niagara::TraversalCache::FTraversalBuilder::FGraphNodeHandler::GetSelectData(const FGraphNodeAndOutputPin & GraphNodeAndOutputPin,TOptional<const FSelectData> & OutSelectData,TOptional<TArray<FGuid>> & OutFilteredConnectedPinIds,FTraversalBuilderDebugData * DebugData) const
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 117–121

```
121 Вызывает unimplemented()
```

<a id="sym-388474"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::FGraphNodeHandler::CanCallFunctionScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.h, строка 123 · function

```
bool UE::Niagara::TraversalCache::FTraversalBuilder::FGraphNodeHandler::CanCallFunctionScript() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 123–123

```
123 Возвращает false
```

<a id="sym-388475"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::FGraphNodeHandler::GetFunctionCallData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.h, строка 124 · function

```
void UE::Niagara::TraversalCache::FTraversalBuilder::FGraphNodeHandler::GetFunctionCallData(const FGraphNodeAndOutputPin & GraphNodeAndOutputPin,TOptional<const FFunctionCallData> & OutFunctionCallData,TOptional<TArray<FGuid>> & OutFilteredConnectedPinIds,FTraversalBuilderDebugData * DebugData) const
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 124–128

```
128 Вызывает unimplemented()
```

<a id="sym-388476"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::FGraphNodeHandler::CanEvaluateStaticValues

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.h, строка 130 · function

```
bool UE::Niagara::TraversalCache::FTraversalBuilder::FGraphNodeHandler::CanEvaluateStaticValues() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 130–130

```
130 Возвращает false
```

<a id="sym-388477"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::FGraphNodeHandler::GetStaticOpData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.h, строка 131 · function

```
void UE::Niagara::TraversalCache::FTraversalBuilder::FGraphNodeHandler::GetStaticOpData(const FGraphNodeAndOutputPin & GraphNodeAndOutputPin,TOptional<const FStaticOpData> & OutStaticOpData,TOptional<TArray<FGuid>> & OutFilteredConnectedPinIds,FTraversalBuilderDebugData * DebugData) const
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 131–135

```
135 Вызывает unimplemented()
```

<a id="sym-388478"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.h, строка 139 · prototype

```
void UE::Niagara::TraversalCache::FTraversalBuilder::Initialize()
```

[Разбор связанной реализации](symbols-0389.md#sym-388427)

<a id="sym-388479"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::~FTraversalBuilder

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.h, строка 141 · prototype

```
UE::Niagara::TraversalCache::FTraversalBuilder::~FTraversalBuilder()
```

[Разбор связанной реализации](symbols-0389.md#sym-388428)

<a id="sym-388480"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::BuildTraversal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.h, строка 143 · prototype

```
TSharedRef<const FTraversal> UE::Niagara::TraversalCache::FTraversalBuilder::BuildTraversal(const UNiagaraNodeOutput & OutputNode,FTraversalBuilderDebugData * DebugData=nullptr)
```

[Разбор связанной реализации](symbols-0389.md#sym-388429)

<a id="sym-388481"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::ResolveFunctionCallStackNames

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.h, строка 145 · prototype

```
void UE::Niagara::TraversalCache::FTraversalBuilder::ResolveFunctionCallStackNames(const UEdGraph & TopLevelGraph,const TArray<FGuid> & FunctionCallStack,TArray<FString> & OutFunctionCallNames)
```

[Разбор связанной реализации](symbols-0389.md#sym-388430)

<a id="sym-388482"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::IsValidSelectValueType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.h, строка 147 · prototype

```
bool UE::Niagara::TraversalCache::FTraversalBuilder::IsValidSelectValueType(const FNiagaraTypeDefinition & InValueType)
```

[Разбор связанной реализации](symbols-0389.md#sym-388432)

<a id="sym-388483"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::CreateSelectValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.h, строка 149 · prototype

```
FSelectValue UE::Niagara::TraversalCache::FTraversalBuilder::CreateSelectValue(const FNiagaraTypeDefinition & InValueType,int32 InSelectNumericValue)
```

[Разбор связанной реализации](symbols-0389.md#sym-388433)

<a id="sym-388484"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::CreateSelectValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.h, строка 151 · prototype

```
FSelectValue UE::Niagara::TraversalCache::FTraversalBuilder::CreateSelectValue(const FNiagaraVariable & InNiagaraVariable)
```

[Разбор связанной реализации](symbols-0389.md#sym-388434)

<a id="sym-388485"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::CreateSelectValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.h, строка 153 · prototype

```
FSelectValue UE::Niagara::TraversalCache::FTraversalBuilder::CreateSelectValue(bool bInBoolValue)
```

[Разбор связанной реализации](symbols-0389.md#sym-388435)

<a id="sym-388486"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::CreateSelectValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.h, строка 155 · prototype

```
FSelectValue UE::Niagara::TraversalCache::FTraversalBuilder::CreateSelectValue(UEnum * Enum,int32 EnumValue)
```

[Разбор связанной реализации](symbols-0389.md#sym-388436)

<a id="sym-388487"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::ExtractFlagsFromParameterName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.h, строка 157 · prototype

```
EParameterFlags UE::Niagara::TraversalCache::FTraversalBuilder::ExtractFlagsFromParameterName(FName ParameterName)
```

[Разбор связанной реализации](symbols-0389.md#sym-388437)

<a id="sym-388488"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::GetInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.h, строка 160 · prototype

```
FTraversalBuilder & UE::Niagara::TraversalCache::FTraversalBuilder::GetInstance()
```

[Разбор связанной реализации](symbols-0389.md#sym-388438)

<a id="sym-388489"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::BuildTraversalInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.h, строка 162 · prototype

```
TSharedRef<const FTraversal> UE::Niagara::TraversalCache::FTraversalBuilder::BuildTraversalInternal(const UNiagaraNodeOutput & OutputNode,FTraversalBuilderDebugData * DebugData) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388439)

<a id="sym-388490"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::TraverseGraphNodeFromOutputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.h, строка 164 · prototype

```
TSharedPtr<FTraversalNode> UE::Niagara::TraversalCache::FTraversalBuilder::TraverseGraphNodeFromOutputPin(const FGraphNodeAndOutputPin & GraphNodeAndOutputPin,TMap<FGraphNodeAndOutputPin,TSharedRef<FTraversalNode>> & TraversedOutputPins,FTraversalBuilderDebugData * DebugData) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388441)

<a id="sym-388491"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::GatherNodeDataAndFilteredConnectedPinIds

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.h, строка 169 · prototype

```
void UE::Niagara::TraversalCache::FTraversalBuilder::GatherNodeDataAndFilteredConnectedPinIds(const FGraphNodeAndOutputPin & GraphNodeAndOutputPin,TSharedRef<FTraversalNode> NewTraversalNode,TOptional<TArray<FGuid>> & OutFilteredConnectedPinIds,FTraversalBuilderDebugData * DebugData) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388442)

<a id="sym-388492"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::GetUnconnectedRoots

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.h, строка 175 · prototype

```
void UE::Niagara::TraversalCache::FTraversalBuilder::GetUnconnectedRoots(const UNiagaraNodeOutput & OutputNode,const TMap<FGraphNodeAndOutputPin,TSharedRef<FTraversalNode>> & TraversedOutputPins,TArray<FGraphNodeAndOutputPin> & OutUnconnectedRoots)
```

[Разбор связанной реализации](symbols-0389.md#sym-388443)

<a id="sym-388493"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::TrimNoops

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.h, строка 177 · prototype

```
void UE::Niagara::TraversalCache::FTraversalBuilder::TrimNoops(FTraversalNode & Node,TSet<const FTraversalNode * > & TraversedNodes,TSet<TWeakPtr<FTraversalNode>> * TraversedNoopNodesWeak)
```

[Разбор связанной реализации](symbols-0389.md#sym-388444)

<a id="sym-388494"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::ResolveModuleInputWrites

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.h, строка 179 · prototype

```
void UE::Niagara::TraversalCache::FTraversalBuilder::ResolveModuleInputWrites(FTraversalNode & Node,TMap<FName,FGuid> & ModuleNameToFunctionCallNodeGuid,TSet<const FTraversalNode * > & TraversedNodes)
```

[Разбор связанной реализации](symbols-0389.md#sym-388446)

<a id="sym-388495"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::IsValidSelectValueTypeInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.h, строка 181 · prototype

```
bool UE::Niagara::TraversalCache::FTraversalBuilder::IsValidSelectValueTypeInternal(const FNiagaraTypeDefinition & InValueType) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388448)

<a id="sym-388496"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::CreateSelectValueInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.h, строка 183 · prototype

```
FSelectValue UE::Niagara::TraversalCache::FTraversalBuilder::CreateSelectValueInternal(const FNiagaraVariable & InVariableValue) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388449)

<a id="sym-388497"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::CreateSelectValueInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.h, строка 185 · prototype

```
FSelectValue UE::Niagara::TraversalCache::FTraversalBuilder::CreateSelectValueInternal(const FNiagaraTypeDefinition & ValueType,int32 SelectNumericValue) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388450)

<a id="sym-388498"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::CollectAdditionalTraversalData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.h, строка 187 · prototype

```
void UE::Niagara::TraversalCache::FTraversalBuilder::CollectAdditionalTraversalData(FTraversal & Traversal)
```

[Разбор связанной реализации](symbols-0389.md#sym-388447)

<a id="sym-388499"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::FSelectValueCacheKey::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.h, строка 191 · function

```
bool UE::Niagara::TraversalCache::FTraversalBuilder::FSelectValueCacheKey::operator ==(const FSelectValueCacheKey & Other) const
```

AST · строки 191–194

```
193 Возвращает TypeObjectKey == Other.TypeObjectKey && VariableData == Other.VariableData && SelectNumericValue == Other.SelectNumericValue
```

<a id="sym-388500"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::GetTypeHash

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.h, строка 196 · function

```
uint32 UE::Niagara::TraversalCache::FTraversalBuilder::GetTypeHash(const FSelectValueCacheKey & Key)
```

AST · строки 196–200

```
198 Объявляет — int32 Hash = HashCombine(GetTypeHash(Key.TypeObjectKey), GetTypeHash(Key.VariableData));
199 Возвращает HashCombine(Hash, GetTypeHash(Key.SelectNumericValue))
```

<a id="sym-388501"></a>

## UE::Niagara::TraversalCache::FTraversalBuilder::ExtractFlagsFromParameterNameInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalBuilder.h, строка 207 · prototype

```
EParameterFlags UE::Niagara::TraversalCache::FTraversalBuilder::ExtractFlagsFromParameterNameInternal(FName ParameterName) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388451)

<a id="sym-388502"></a>

## UE::Niagara::TraversalCache::FTraversalCache::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.cpp, строка 24 · function

```
void UE::Niagara::TraversalCache::FTraversalCache::Initialize()
```

AST · строки 24–39

```
26 Если (bInitialized == false)
28   Вызывает checkf(Instance == nullptr, TEXT("FTraversalCache initialized more than once."))
29   Записывает в Instance значение this
30   Вызывает FNiagaraEditorModule::Get().OnScriptApplied().AddSP(this, &FTraversalCache::OnScriptApplied)
31   Если (GEditor != nullptr)
33     Вызывает GEditor->RegisterForUndo(this)
35   Записывает в TraversalBuilder значение MakeShared<FTraversalBuilder>()
36   Вызывает TraversalBuilder->Initialize()
37   Записывает в bInitialized значение true
```

<a id="sym-388503"></a>

## UE::Niagara::TraversalCache::FTraversalCache::~FTraversalCache

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.cpp, строка 41 · function

```
UE::Niagara::TraversalCache::FTraversalCache::~FTraversalCache()
```

AST · строки 41–49

```
43 Записывает в Instance значение nullptr
44 Записывает в bInitialized значение false
45 Если (GEditor != nullptr)
47   Вызывает GEditor->UnregisterForUndo(this)
```

<a id="sym-388504"></a>

## UE::Niagara::TraversalCache::FTraversalCache::GetScriptAssetTraversal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.cpp, строка 51 · function

```
TSharedPtr<const FTraversal> UE::Niagara::TraversalCache::FTraversalCache::GetScriptAssetTraversal(const FSoftObjectPath & ScriptSoftObjectPath,const FGuid & ScriptVersion,FTraversalBuilderDebugData * BuilderDebugData)
```

AST · строки 51–54

```
53 Возвращает GetInstance().GetScriptAssetTraversalInternal(ScriptSoftObjectPath, ScriptVersion, BuilderDebugData)
```

<a id="sym-388505"></a>

## UE::Niagara::TraversalCache::FTraversalCache::GetScriptAssetTraversal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.cpp, строка 56 · function

```
TSharedPtr<const FTraversal> UE::Niagara::TraversalCache::FTraversalCache::GetScriptAssetTraversal(const FSoftObjectPath & ScriptSoftObjectPath,const FGuid & ScriptVersion,FTraversalDebugData * TraversalDebugData)
```

AST · строки 56–65

```
58 Объявляет — TOptional<FTraversalBuilderDebugData> BuilderDebugData = TraversalDebugData != nullptr ? FTraversalBuilderDebugData() : TOptional<FTraversalBuilderDebugData>();
59 Объявляет — TSharedPtr<const FTraversal> Traversal = FTraversalCache::GetScriptAssetTraversal(ScriptSoftObjectPath, ScriptVersion, BuilderDebugData.GetPtrOrNull());
60 Если (TraversalDebugData != nullptr && BuilderDebugData->HasData())
62   Вызывает TraversalDebugData->AddBuilderDebugOutput(ScriptSoftObjectPath, ENiagaraScriptUsage::Function, FGuid(), ScriptVersion, BuilderDebugData.GetValue())
64 Возвращает Traversal
```

<a id="sym-388506"></a>

## UE::Niagara::TraversalCache::FTraversalCache::GetTopLevelScriptTraversal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.cpp, строка 67 · function

```
TSharedPtr<const FTraversal> UE::Niagara::TraversalCache::FTraversalCache::GetTopLevelScriptTraversal(const UNiagaraScript & Script,FTraversalBuilderDebugData * BuilderDebugData)
```

AST · строки 67–70

```
69 Возвращает GetInstance().GetTopLevelScriptTraversalInternal(Script, BuilderDebugData)
```

<a id="sym-388507"></a>

## UE::Niagara::TraversalCache::FTraversalCache::GetTopLevelScriptTraversal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.cpp, строка 72 · function

```
TSharedPtr<const FTraversal> UE::Niagara::TraversalCache::FTraversalCache::GetTopLevelScriptTraversal(const UNiagaraScript & Script,FTraversalDebugData * TraversalDebugData)
```

AST · строки 72–82

```
74 Объявляет — TOptional<FTraversalBuilderDebugData> BuilderDebugData = TraversalDebugData != nullptr ? FTraversalBuilderDebugData() : TOptional<FTraversalBuilderDebugData>();
75 Объявляет — TSharedPtr<const FTraversal> Traversal = FTraversalCache::GetTopLevelScriptTraversal(Script, BuilderDebugData.GetPtrOrNull());
76 Если (TraversalDebugData != nullptr && BuilderDebugData->HasData())
78   Объявляет — const UNiagaraScriptSource* ScriptSource = CastChecked<UNiagaraScriptSource>(Script.GetSource(FGuid()));
79   Вызывает TraversalDebugData->AddBuilderDebugOutput(ScriptSource->NodeGraph, Script.GetUsage(), Script.GetUsageId(), FGuid(), BuilderDebugData.GetValue())
81 Возвращает Traversal
```

<a id="sym-388508"></a>

## UE::Niagara::TraversalCache::FTraversalCache::GetTopLevelScriptFunctionInputContexts

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.cpp, строка 84 · function

```
void UE::Niagara::TraversalCache::FTraversalCache::GetTopLevelScriptFunctionInputContexts(const UNiagaraScript & Script,TMap<FGuid,FStaticContext> & OutFunctionInputContexts,FTraversalDebugData * TraversalDebugData)
```

AST · строки 84–87

```
86 Вызывает GetInstance().GetTopLevelScriptFunctionInputContextsInternal(Script, OutFunctionInputContexts, TraversalDebugData)
```

<a id="sym-388509"></a>

## UE::Niagara::TraversalCache::FTraversalCache::GetStackFunctionReads

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.cpp, строка 89 · function

```
void UE::Niagara::TraversalCache::FTraversalCache::GetStackFunctionReads(const FTopLevelScriptStaticContext & ScriptStaticContext,const UNiagaraNodeFunctionCall & FunctionCallNode,TArray<FNiagaraVariable> & OutReads,TSet<FNiagaraVariable> & OutHiddenReads,EStackFunctionReadFilterFlags FilterFlags,FTraversalDebugData * TraversalDebugData)
```

AST · строки 89–103

```
97 Объявляет — TOptional<FTraversalBuilderDebugData> BuilderDebugData = TraversalDebugData != nullptr ? FTraversalBuilderDebugData() : TOptional<FTraversalBuilderDebugData>();
98 Вызывает GetInstance().GetStackFunctionReadsInternal(ScriptStaticContext, FunctionCallNode, OutReads, OutHiddenReads, FilterFlags, TraversalDebugData, BuilderDebugData.GetPtrOrNull())
99 Если (TraversalDebugData != nullptr && BuilderDebugData->HasData())
101   Вызывает TraversalDebugData->AddBuilderDebugOutput(FunctionCallNode.GetCalledGraph(), ENiagaraScriptUsage::Function, FGuid(), FunctionCallNode.SelectedScriptVersion, BuilderDebugData.GetValue())
```

<a id="sym-388510"></a>

## UE::Niagara::TraversalCache::FTraversalCache::GetStackFunctionStaticInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.cpp, строка 105 · function

```
void UE::Niagara::TraversalCache::FTraversalCache::GetStackFunctionStaticInputs(const FTopLevelScriptStaticContext & ScriptStaticContext,const UNiagaraNodeFunctionCall & FunctionCallNode,TArray<FNiagaraVariable> & OutStaticInputs,TSet<FNiagaraVariable> & OutHiddenStaticInputs,FTraversalDebugData * TraversalDebugData)
```

AST · строки 105–118

```
112 Объявляет — TOptional<FTraversalBuilderDebugData> BuilderDebugData = TraversalDebugData != nullptr ? FTraversalBuilderDebugData() : TOptional<FTraversalBuilderDebugData>();
113 Вызывает GetInstance().GetStackFunctionStaticInputsInternal(ScriptStaticContext, FunctionCallNode, OutStaticInputs, OutHiddenStaticInputs, TraversalDebugData, BuilderDebugData.GetPtrOrNull())
114 Если (TraversalDebugData != nullptr && BuilderDebugData->HasData())
116   Вызывает TraversalDebugData->AddBuilderDebugOutput(FunctionCallNode.GetCalledGraph(), ENiagaraScriptUsage::Function, FGuid(), FunctionCallNode.SelectedScriptVersion, BuilderDebugData.GetValue())
```

<a id="sym-388511"></a>

## UE::Niagara::TraversalCache::FTraversalCache::GetStackFunctionStaticInputPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.cpp, строка 120 · function

```
void UE::Niagara::TraversalCache::FTraversalCache::GetStackFunctionStaticInputPins(const FTopLevelScriptStaticContext & ScriptStaticContext,const UNiagaraNodeFunctionCall & FunctionCallNode,TArray<UEdGraphPin * > & OutStaticInputPins,TSet<UEdGraphPin * > & OutHiddenStaticInputPins,FTraversalDebugData * TraversalDebugData)
```

AST · строки 120–128

```
127 Вызывает GetInstance().GetStackFunctionStaticInputPinsInternal(ScriptStaticContext, FunctionCallNode, OutStaticInputPins, OutHiddenStaticInputPins, TraversalDebugData)
```

<a id="sym-388512"></a>

## UE::Niagara::TraversalCache::FTraversalCache::InvalidateCache

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.cpp, строка 130 · function

```
void UE::Niagara::TraversalCache::FTraversalCache::InvalidateCache()
```

AST · строки 130–133

```
132 Вызывает GetInstance().InvalidateCacheInternal()
```

<a id="sym-388513"></a>

## UE::Niagara::TraversalCache::FTraversalCache::PostUndo

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.cpp, строка 135 · function

```
void UE::Niagara::TraversalCache::FTraversalCache::PostUndo(bool bSuccess)
```

AST · строки 135–141

```
140 Операция — TraversalCachedDataSerialNumber++
```

<a id="sym-388514"></a>

## UE::Niagara::TraversalCache::FTraversalCache::PostRedo

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.cpp, строка 143 · function

```
void UE::Niagara::TraversalCache::FTraversalCache::PostRedo(bool bSuccess)
```

AST · строки 143–149

```
148 Операция — TraversalCachedDataSerialNumber++
```

<a id="sym-388515"></a>

## UE::Niagara::TraversalCache::FTraversalCache::GetInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.cpp, строка 151 · function

```
FTraversalCache & UE::Niagara::TraversalCache::FTraversalCache::GetInstance()
```

Границы Ctags · строки 151–155

```
153 Вызывает checkf(Instance != nullptr, TEXT("FTraversalCache was not initialized."))
154 Возвращает *Instance
```

<a id="sym-388516"></a>

## UE::Niagara::TraversalCache::FTraversalCache::GetScriptFromPath

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.cpp, строка 157 · function

```
const UNiagaraScript * UE::Niagara::TraversalCache::FTraversalCache::GetScriptFromPath(const FSoftObjectPath & Path) const
```

AST · строки 157–175

```
159 Объявляет — UE::TScopeLock ScopeLock(SoftObjectPathToScriptCacheGuard);
161 Объявляет — const UNiagaraScript* Script = nullptr;
162 Объявляет — TWeakObjectPtr<const UNiagaraScript>* CachedScriptPtr = SoftObjectPathToScriptCache.Find(Path);
163 Если (CachedScriptPtr != nullptr)
165   Записывает в Script значение CachedScriptPtr->Get()
168 Если (Script == nullptr)
170   Записывает в Script значение Cast<UNiagaraScript>(Path.ResolveObject())
171   Вызывает SoftObjectPathToScriptCache.Add(Path, TWeakObjectPtr(Script))
174 Возвращает Script
```

<a id="sym-388517"></a>

## UE::Niagara::TraversalCache::FTraversalCache::OnScriptApplied

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.cpp, строка 177 · function

```
void UE::Niagara::TraversalCache::FTraversalCache::OnScriptApplied(UNiagaraScript * InScript,FGuid InVersionGuid)
```

AST · строки 177–184

```
179 Объявляет — FScriptTraversalCacheKey ScriptCacheKey = FScriptTraversalCacheKey::FromScriptAsset(FObjectKey(InScript), InVersionGuid);
180 Если (CachedTraversals.Contains(ScriptCacheKey))
182   Операция — TraversalCachedDataSerialNumber++
```

<a id="sym-388518"></a>

## UE::Niagara::TraversalCache::FTraversalCache::GetScriptAssetTraversalInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.cpp, строка 186 · function

```
TSharedPtr<const FTraversal> UE::Niagara::TraversalCache::FTraversalCache::GetScriptAssetTraversalInternal(const FSoftObjectPath & ScriptSoftObjectPath,const FGuid & ScriptVersion,FTraversalBuilderDebugData * BuilderDebugData) const
```

AST · строки 186–232

```
188 Объявляет — UE::TScopeLock ScopeLock(CachedTraversalsGuard);
190 Объявляет — const UNiagaraScript* Script = GetScriptFromPath(ScriptSoftObjectPath);
191 Если (Script == nullptr)
193   Возвращает TSharedPtr<const FTraversal>()
196 Объявляет — const FVersionedNiagaraScriptData* ScriptData = Script->GetScriptData(ScriptVersion);
197 Если (ScriptData == nullptr)
199   Возвращает TSharedPtr<const FTraversal>()
202 Объявляет — FScriptTraversalCacheKey CacheKey = FScriptTraversalCacheKey::FromScriptAsset(FObjectKey(Script), ScriptVersion);
203 Объявляет — FGuid ChangeId = Script->GetBaseChangeID(ScriptVersion);
205 Объявляет — FScriptTraversalCacheValue* CachedValue = CachedTraversals.Find(CacheKey);
206 Если (CachedValue != nullptr && CachedValue->GraphChangeId == ChangeId)
208   Если (CachedValue->TraversalCachedDataSerialNumber != TraversalCachedDataSerialNumber)
213     Вызывает CachedValue->ScriptTraversal->ResetCachedData()
214     Записывает в CachedValue->TraversalCachedDataSerialNumber значение TraversalCachedDataSerialNumber
216   Возвращает CachedValue->ScriptTraversal
219 Объявляет — const UNiagaraScriptSource* ScriptSource = CastChecked<UNiagaraScriptSource>(Script->GetSource(ScriptVersion));
220 Объявляет — UNiagaraNodeOutput* OutputNode = ScriptSource->NodeGraph->FindEquivalentOutputNode(Script->GetUsage(), Script->GetUsageId());
221 Если (OutputNode == nullptr)
223   Возвращает TSharedPtr<const FTraversal>()
226 Объявляет — TSharedRef<const FTraversal> Traversal = FTraversalBuilder::BuildTraversal(*OutputNode, BuilderDebugData);
227 Если (BuilderDebugData == nullptr || BuilderDebugData->HasData() == false)
229   Вызывает CachedTraversals.Add(CacheKey, FScriptTraversalCacheValue(ChangeId, TraversalCachedDataSerialNumber, Traversal))
231 Возвращает Traversal
```

<a id="sym-388519"></a>

## UE::Niagara::TraversalCache::FTraversalCache::GetTopLevelScriptTraversalInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.cpp, строка 234 · function

```
TSharedPtr<const FTraversal> UE::Niagara::TraversalCache::FTraversalCache::GetTopLevelScriptTraversalInternal(const UNiagaraScript & Script,FTraversalBuilderDebugData * BuilderDebugData) const
```

AST · строки 234–271

```
236 Объявляет — UE::TScopeLock ScopeLock(CachedTraversalsGuard);
238 Объявляет — const UNiagaraScriptSource* ScriptSource = CastChecked<UNiagaraScriptSource>(Script.GetSource(FGuid()));
240 Объявляет — FScriptTraversalCacheKey CacheKey = FScriptTraversalCacheKey::FromTopLevelScript(FObjectKey(ScriptSource->NodeGraph), Script.GetUsage(), Script.GetUsageId());
241 Объявляет — FGuid ChangeId = Script.GetBaseChangeID(FGuid());
243 Объявляет — FScriptTraversalCacheValue* CachedValue = CachedTraversals.Find(CacheKey);
244 Если (CachedValue != nullptr && CachedValue->GraphChangeId == ChangeId)
246   Если (CachedValue->TraversalCachedDataSerialNumber != TraversalCachedDataSerialNumber)
251     Вызывает CachedValue->ScriptTraversal->ResetCachedData()
252     Записывает в CachedValue->TraversalCachedDataSerialNumber значение TraversalCachedDataSerialNumber
254   Возвращает CachedValue->ScriptTraversal
257 Объявляет — UNiagaraNodeOutput* OutputNode = ScriptSource->NodeGraph->FindEquivalentOutputNode(Script.GetUsage(), Script.GetUsageId());
258 Если (OutputNode == nullptr)
260   Возвращает TSharedPtr<const FTraversal>()
263 Объявляет — TSharedRef<const FTraversal> Traversal = FTraversalBuilder::BuildTraversal(*OutputNode, BuilderDebugData);
264 Если (BuilderDebugData == nullptr || BuilderDebugData->HasData() == false)
268   Вызывает CachedTraversals.Add(CacheKey, FScriptTraversalCacheValue(ChangeId, TraversalCachedDataSerialNumber, Traversal))
270 Возвращает Traversal
```

<a id="sym-388520"></a>

## UE::Niagara::TraversalCache::FTraversalCache::GetTopLevelScriptTraversalInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.cpp, строка 273 · function

```
TSharedPtr<const FTraversal> UE::Niagara::TraversalCache::FTraversalCache::GetTopLevelScriptTraversalInternal(const UNiagaraNode & StackNode,FTraversalBuilderDebugData * BuilderDebugData) const
```

AST · строки 273–313

```
275 Объявляет — UE::TScopeLock ScopeLock(CachedTraversalsGuard);
277 Объявляет — const UNiagaraGraph* OwningGraph = StackNode.GetNiagaraGraph();
278 Если (OwningGraph == nullptr)
280   Возвращает TSharedPtr<const FTraversal>()
283 Объявляет — const UNiagaraNodeOutput* OutputNode = FNiagaraStackGraphUtilities::GetEmitterOutputNodeForStackNode(StackNode);
284 Если (OutputNode == nullptr)
286   Возвращает TSharedPtr<const FTraversal>()
289 Объявляет — FScriptTraversalCacheKey CacheKey = FScriptTraversalCacheKey::FromTopLevelScript(FObjectKey(OwningGraph), OutputNode->GetUsage(), OutputNode->GetUsageId());
291 Объявляет — FScriptTraversalCacheValue* CachedValue = CachedTraversals.Find(CacheKey);
292 Если (CachedValue != nullptr && CachedValue->GraphChangeId == OwningGraph->GetChangeID())
294   Если (CachedValue->TraversalCachedDataSerialNumber != TraversalCachedDataSerialNumber)
299     Вызывает CachedValue->ScriptTraversal->ResetCachedData()
300     Записывает в CachedValue->TraversalCachedDataSerialNumber значение TraversalCachedDataSerialNumber
302   Возвращает CachedValue->ScriptTraversal
305 Объявляет — TSharedRef<const FTraversal> Traversal = FTraversalBuilder::BuildTraversal(*OutputNode, BuilderDebugData);
306 Если (BuilderDebugData == nullptr || BuilderDebugData->HasData() == false)
310   Вызывает CachedTraversals.Add(CacheKey, FScriptTraversalCacheValue(OwningGraph->GetChangeID(), TraversalCachedDataSerialNumber, Traversal))
312 Возвращает Traversal
```

<a id="sym-388521"></a>

## UE::Niagara::TraversalCache::FTraversalCache::GetTopLevelScriptFunctionInputContextsInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.cpp, строка 315 · function

```
void UE::Niagara::TraversalCache::FTraversalCache::GetTopLevelScriptFunctionInputContextsInternal(const UNiagaraScript & Script,TMap<FGuid,FStaticContext> & OutFunctionInputContexts,FTraversalDebugData * TraversalDebugData) const
```

AST · строки 315–429

```
317 Объявляет — UE::TScopeLock ScopeLock(CachedParsedRapidIterationParameterDataGuard);
323 Объявляет — const UNiagaraScriptSource* ScriptSource = CastChecked<UNiagaraScriptSource>(Script.GetSource(FGuid()));
324 Объявляет — FScriptTraversalCacheKey CacheKey = FScriptTraversalCacheKey::FromTopLevelScript(FObjectKey(ScriptSource->NodeGraph), Script.GetUsage(), Script.GetUsageId());
325 Объявляет — FParsedRapidIterationParameterData* ParsedRapidIterationParameterData = CachedParsedRapidIterationParameterData.Find(CacheKey);
326 Если (ParsedRapidIterationParameterData == nullptr || ParsedRapidIterationParameterData->ParameterStoreLayoutVersion != Script.RapidIterationParameters.GetLayoutVersion())
328   Если (ParsedRapidIterationParameterData == nullptr)
330     Записывает в ParsedRapidIterationParameterData значение &CachedParsedRapidIterationParameterData.Add(CacheKey)
332   Записывает в ParsedRapidIterationParameterData->ParameterStoreLayoutVersion значение Script.RapidIterationParameters.GetLayoutVersion()
333   Вызывает ParsedRapidIterationParameterData->StaticFunctionInputs.Empty()
335   Объявляет — TSharedPtr<const FTraversal> SourceScriptTraversal = GetTopLevelScriptTraversal(Script, TraversalDebugData);
336   Если (SourceScriptTraversal.IsValid() == false)
338     Завершает вызов без значения
341   Объявляет — const TMap<FName, FGuid>& FunctionNameToNodeGuidMap = SourceScriptTraversal->GetFunctionNameToNodeGuidMap();
342   Если (FunctionNameToNodeGuidMap.IsEmpty())
344     Завершает вызов без значения
347   Перебор — for (const FNiagaraVariableWithOffset& VariableWithOffset : Script.RapidIterationParameters.ReadParameterVariables())
349     Объявляет — const FNiagaraTypeDefinition& VariableType = VariableWithOffset.GetType();
350     Если (VariableType.IsStatic() == false)
352       Переходит к следующей итерации — continue;
355     Объявляет — FNiagaraTypeDefinition NonStaticVariableType = VariableType.RemoveStaticDef();
356     Если (FTraversalBuilder::IsValidSelectValueType(NonStaticVariableType) == false)
358       Переходит к следующей итерации — continue;
361     Объявляет — FNameBuilder VariableNameBuilder(VariableWithOffset.GetName());
362     Объявляет — TArray<FStringView> NameParts;
363     Вызывает UE::String::ParseTokens(VariableNameBuilder.ToView(), TEXT("."), NameParts)
364     Если (NameParts[0] != FNiagaraConstants::RapidIterationParametersNamespaceString)
366       Переходит к следующей итерации — continue;
370     Объявляет — int32 ModuleNameIndex;
371     Объявляет — int32 EmitterNameIndex;
372     Если (Script.GetUsage() == ENiagaraScriptUsage::SystemSpawnScript || Script.GetUsage() == ENiagaraScriptUsage::SystemUpdateScript)
374       Записывает в EmitterNameIndex значение INDEX_NONE
375       Записывает в ModuleNameIndex значение 1
377     Иначе
379       Записывает в EmitterNameIndex значение 1
380       Записывает в ModuleNameIndex значение 2
383     Если (NameParts.Num() - ModuleNameIndex <= 1)
385       Переходит к следующей итерации — continue;
388     Объявляет — FName ModuleName = FName(NameParts[ModuleNameIndex]);
389     Объявляет — const FGuid* ModuleGuid = FunctionNameToNodeGuidMap.Find(ModuleName);
390     Если (ModuleGuid == nullptr)
392       Переходит к следующей итерации — continue;
395     Объявляет — TArray<FStringView> ModuleInputNameParts = { FNiagaraConstants::ModuleNamespaceString };
396     Вызывает ModuleInputNameParts.Append(TArrayView<FStringView>(NameParts).Slice(ModuleNameIndex + 1, NameParts.Num() - (ModuleNameIndex + 1)))
397     Если (ModuleInputNameParts.Num() > 2 && (Script.GetUsage() == ENiagaraScriptUsage::EmitterSpawnScript || Script.GetUsage() == ENiagaraScriptUsage::EmitterUpdateScript) && ModuleInputNameParts[1] == NameParts[EmitterNameIndex])
404       Записывает в ModuleInputNameParts[1] значение FNiagaraConstants::EmitterNamespaceString
407     Объявляет — FName ModuleInputName = *FString::Join(ModuleInputNameParts, TEXT("."));
408     Объявляет — FNiagaraVariableBase ModuleInputVariable(VariableType, ModuleInputName);
410     Вызывает ParsedRapidIterationParameterData->StaticFunctionInputs.Add(FParsedStaticFunctionInput(*ModuleGuid, ModuleInputVariable, VariableWithOffset.Offset))
414 Перебор — for (const FParsedStaticFunctionInput& ParsedStaticFunctionInput : ParsedRapidIterationParameterData->StaticFunctionInputs)
416   Объявляет — FStaticContext& FunctionInputContext = OutFunctionInputContexts.FindOrAdd(ParsedStaticFunctionInput.FunctionCallNodeGuid);
417   Объявляет — FSelectKey SelectKey(ESelectKeySource::ModuleInput, ParsedStaticFunctionInput.InputVariable, NAME_None);
418   Если (FunctionInputContext.Contains(SelectKey) == false)
420     Если (ensureMsgf(ParsedStaticFunctionInput.DataOffset + ParsedStaticFunctionInput.InputVariable.GetSizeInBytes() <= Script.RapidIterationParameters.GetParameterDataArray().Num(), TEXT("Cached parameter offset not valid for parameter store.")))
422       Объявляет — FNiagaraVariable Temp = ParsedStaticFunctionInput.InputVariable;
423       Вызывает Temp.SetData(Script.RapidIterationParameters.GetParameterData(ParsedStaticFunctionInput.DataOffset, ParsedStaticFunctionInput.InputVariable.GetType()))
424       Объявляет — FSelectValue SelectValue = FTraversalBuilder::CreateSelectValue(Temp);
425       Вызывает FunctionInputContext.Add(SelectKey, SelectValue)
```

<a id="sym-388522"></a>

## UE::Niagara::TraversalCache::FTraversedParameter::FTraversedParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.cpp, строка 433 · function

```
UE::Niagara::TraversalCache::FTraversedParameter::FTraversedParameter()
```

AST · строки 433–435

```
434 Пустое тело функции.
```

<a id="sym-388523"></a>

## UE::Niagara::TraversalCache::FTraversedParameter::FTraversedParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.cpp, строка 437 · function

```
UE::Niagara::TraversalCache::FTraversedParameter::FTraversedParameter(const FNiagaraVariableBase & InParameter,EParameterFlags InParameterReferenceFlags,bool bInParameterNodeEnabled,ETraversalStateFlags InTraversalStateFlags)
```

AST · строки 437–443

```
438 Инициализирует — : Parameter(InParameter) , ParameterReferenceFlags(InParameterReferenceFlags) , bParameterNodeEnabled(bInParameterNodeEnabled) , TraversalStateFlags(InTraversalStateFlags)
442 Пустое тело функции.
```

<a id="sym-388524"></a>

## UE::Niagara::TraversalCache::FTraversedParameter::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.cpp, строка 445 · function

```
bool UE::Niagara::TraversalCache::FTraversedParameter::operator ==(const FTraversedParameter & Other) const
```

AST · строки 445–452

```
447 Возвращает Parameter == Other.Parameter && ParameterReferenceFlags == Other.ParameterReferenceFlags && bParameterNodeEnabled == Other.bParameterNodeEnabled && TraversalStateFlags == Other.TraversalStateFlags
```

<a id="sym-388525"></a>

## UE::Niagara::TraversalCache::FCollectReadAndWriteParameters::FCollectReadAndWriteParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.cpp, строка 470 · function

```
UE::Niagara::TraversalCache::FCollectReadAndWriteParameters::FCollectReadAndWriteParameters()
```

AST · строки 470–472

```
471 Пустое тело функции.
```

<a id="sym-388526"></a>

## UE::Niagara::TraversalCache::FCollectReadAndWriteParameters::GetVisitorId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.cpp, строка 474 · function

```
const FGuid UE::Niagara::TraversalCache::FCollectReadAndWriteParameters::GetVisitorId() const
```

Возвращает результат FGuid с аргументами 0x8C395293, 0xB41843A2, 0x942ABE00, 0x9EE1BA93. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 474–477

```
476 Возвращает FGuid(0x8C395293, 0xB41843A2, 0x942ABE00, 0x9EE1BA93)
```

<a id="sym-388527"></a>

## UE::Niagara::TraversalCache::FCollectReadAndWriteParameters::CreateTraversalData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.cpp, строка 479 · function

```
TSharedRef<FTraversalData> UE::Niagara::TraversalCache::FCollectReadAndWriteParameters::CreateTraversalData() const
```

AST · строки 479–482

```
481 Возвращает MakeShared<FTraversalReadAndWriteParameters>()
```

<a id="sym-388528"></a>

## UE::Niagara::TraversalCache::FCollectReadAndWriteParameters::VisitNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.cpp, строка 484 · function

```
void UE::Niagara::TraversalCache::FCollectReadAndWriteParameters::VisitNode(ETraversalStateFlags TraversalState,const FTraversalNode & Node,FTraversalData & TraversalData) const
```

AST · строки 484–500

```
486 Если (Node.ParameterData.IsSet() == false)
488   Завершает вызов без значения
491 Объявляет — FTraversalReadAndWriteParameters* ParameterData = static_cast<FTraversalReadAndWriteParameters*>(&TraversalData);
492 Перебор — for (const FParameterRead& ReadParameter : Node.ParameterData->ReadParameterReferences)
494   Вызывает ParameterData->ReadParameters.AddUnique(FTraversedParameter(ReadParameter.Parameter, ReadParameter.Flags, Node.bSourceNodeEnabled, TraversalState))
496 Перебор — for (const FParameterWrite& WriteParameter : Node.ParameterData->WriteParameterReferences)
498   Вызывает ParameterData->WriteParameters.AddUnique(FTraversedParameter(WriteParameter.Parameter, WriteParameter.Flags, Node.bSourceNodeEnabled, TraversalState))
```

<a id="sym-388529"></a>

## UE::Niagara::TraversalCache::FTraversalCache::GetStackFunctionReadsInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.cpp, строка 503 · function

```
void UE::Niagara::TraversalCache::FTraversalCache::GetStackFunctionReadsInternal(const FTopLevelScriptStaticContext & ScriptStaticContext,const UNiagaraNodeFunctionCall & FunctionCallNode,TArray<FNiagaraVariable> & OutReads,TSet<FNiagaraVariable> & OutHiddenReads,EStackFunctionReadFilterFlags FilterFlags,FTraversalDebugData * TraversalDebugData,FTraversalBuilderDebugData * BuilderDebugData) const
```

AST · строки 503–563

```
512 Объявляет — TSharedPtr<const FTraversal> ScriptTraversal = GetTopLevelScriptTraversalInternal(FunctionCallNode, BuilderDebugData);
513 Если (ScriptTraversal.IsValid() == false)
515   Завершает вызов без значения
518 Объявляет — FTraversalCallingContext CallingContext(ScriptStaticContext.GlobalContext, ScriptStaticContext.FunctionInputContexts);
519 Записывает в CallingContext.ConnectionTraversalMode значение EConnectionTraversalMode::All
521 Объявляет — FCollectReadAndWriteParameters Visitor;
522 Объявляет — TSharedRef<const FTraversalData> TraversalData = ScriptTraversal->TraverseWithVisitor(CallingContext, Visitor, TraversalDebugData);
524 Объявляет — const FTraversalData* FunctionCallTraversalData = TraversalData->GetCalledFunctionTraversalData(FunctionCallNode.NodeGuid);
525 Если (FunctionCallTraversalData == nullptr)
527   Завершает вызов без значения
530 Объявляет — const FTraversalReadAndWriteParameters* TraversalParameters = static_cast<const FTraversalReadAndWriteParameters*>(FunctionCallTraversalData);
531 Объявляет — TMap<FNiagaraVariable, TArray<ETraversalStateFlags>> ReadVariableToFlagList;
532 Перебор — for (const FTraversedParameter& ReadParameter : TraversalParameters->ReadParameters)
534   Если (HasFlag(ReadParameter.TraversalStateFlags, ETraversalStateFlags::UnconnectedRoot))
536     Переходит к следующей итерации — continue;
539   Объявляет — bool bIsInput = HasFlag(ReadParameter.ParameterReferenceFlags, EParameterFlags::ModuleInput);
540   Объявляет — bool bIsEnabled = HasFlag(ReadParameter.TraversalStateFlags, ETraversalStateFlags::CallerDisabled) == false && ReadParameter.bParameterNodeEnabled;
541   Если ((HasFlag(FilterFlags, EStackFunctionReadFilterFlags::InputsOnly) == false || bIsInput) && (HasFlag(FilterFlags, EStackFunctionReadFilterFlags::EnabledOnly) == false || bIsEnabled))
544     Вызывает OutReads.AddUnique(ReadParameter.Parameter)
545     Объявляет — TArray<ETraversalStateFlags>& ReadTraversalStateFlags = ReadVariableToFlagList.FindOrAdd(ReadParameter.Parameter);
546     Вызывает ReadTraversalStateFlags.Add(ReadParameter.TraversalStateFlags)
550 Перебор — for (FNiagaraVariable& Read : OutReads)
552   Объявляет — TArray<ETraversalStateFlags> ReadFlags = ReadVariableToFlagList[Read];
553   Объявляет — bool bIsVisible = ReadFlags.ContainsByPredicate([](const ETraversalStateFlags& Flags) { return HasFlag(Flags, ETraversalStateFlags::CulledBySwitch) == false; });
558   Если (bIsVisible == false)
560     Вызывает OutHiddenReads.Add(Read)
```

<a id="sym-388530"></a>

## UE::Niagara::TraversalCache::FTraversalCache::GetStackFunctionReadsInternal::__anon96ef1c080102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.cpp, строка 554 · function

```
UE::Niagara::TraversalCache::FTraversalCache::GetStackFunctionReadsInternal::__anon96ef1c080102(const ETraversalStateFlags& Flags)
```

Лямбда AST · строки 554–556

```
553 Захват лямбды — []
555 Возвращает HasFlag(Flags, ETraversalStateFlags::CulledBySwitch) == false
```

<a id="sym-388531"></a>

## UE::Niagara::TraversalCache::FTraversedStaticSwitchInput::FTraversedStaticSwitchInput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.cpp, строка 567 · function

```
UE::Niagara::TraversalCache::FTraversedStaticSwitchInput::FTraversedStaticSwitchInput(const FSelectKey & InSelectKey,ETraversalStateFlags InTraversalStateFlags)
```

AST · строки 567–571

```
568 Инициализирует — : SelectKey(InSelectKey) , TraversalStateFlags(InTraversalStateFlags)
570 Пустое тело функции.
```

<a id="sym-388532"></a>

## UE::Niagara::TraversalCache::FTraversedStaticSwitchInput::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.cpp, строка 573 · function

```
bool UE::Niagara::TraversalCache::FTraversedStaticSwitchInput::operator ==(const FTraversedStaticSwitchInput & Other) const
```

AST · строки 573–576

```
575 Возвращает SelectKey == Other.SelectKey && TraversalStateFlags == Other.TraversalStateFlags
```

<a id="sym-388533"></a>

## UE::Niagara::TraversalCache::FCollectStaticSwitchInputs::FCollectStaticSwitchInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.cpp, строка 591 · function

```
UE::Niagara::TraversalCache::FCollectStaticSwitchInputs::FCollectStaticSwitchInputs()
```

AST · строки 591–593

```
592 Пустое тело функции.
```

<a id="sym-388534"></a>

## UE::Niagara::TraversalCache::FCollectStaticSwitchInputs::GetVisitorId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.cpp, строка 595 · function

```
const FGuid UE::Niagara::TraversalCache::FCollectStaticSwitchInputs::GetVisitorId() const
```

Возвращает результат FGuid с аргументами 0x92B6A255, 0x484B4323, 0x96B888C9, 0x39B6B8C4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 595–598

```
597 Возвращает FGuid(0x92B6A255, 0x484B4323, 0x96B888C9, 0x39B6B8C4)
```

<a id="sym-388535"></a>

## UE::Niagara::TraversalCache::FCollectStaticSwitchInputs::CreateTraversalData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.cpp, строка 600 · function

```
TSharedRef<FTraversalData> UE::Niagara::TraversalCache::FCollectStaticSwitchInputs::CreateTraversalData() const
```

AST · строки 600–603

```
602 Возвращает MakeShared<FTraversalStaticSwitchInputs>()
```

<a id="sym-388536"></a>

## UE::Niagara::TraversalCache::FCollectStaticSwitchInputs::VisitNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.cpp, строка 605 · function

```
void UE::Niagara::TraversalCache::FCollectStaticSwitchInputs::VisitNode(ETraversalStateFlags TraversalState,const FTraversalNode & Node,FTraversalData & TraversalData) const
```

AST · строки 605–635

```
607 Объявляет — FTraversalStaticSwitchInputs* SwitchInputData = static_cast<FTraversalStaticSwitchInputs*>(&TraversalData);
608 Если (Node.SelectData.IsSet())
610   Если (Node.SelectData->SelectKey.IsValid() && Node.SelectData->SelectKey.Source == ESelectKeySource::FunctionCallNode)
612     Вызывает SwitchInputData->StaticSwitchInputs.AddUnique(FTraversedStaticSwitchInput(Node.SelectData->SelectKey, TraversalState))
615 Иначе
615   Если (Node.FunctionCallData.IsSet())
617     Перебор — for (const FFunctionInputSelectValue& InputSelectValue : Node.FunctionCallData->InputSelectValues)
619       Если (InputSelectValue.ConnectionPinId.IsSet() == false && InputSelectValue.LocalValue.IsSet() == false)
621         Объявляет — FSelectKey PropagatedSelectKey;
622         Если (InputSelectValue.OptionalPropagatedNameOverride.IsSet())
624           Объявляет — FNiagaraVariableBase OverrideVariable(InputSelectValue.InputSelectKey.Variable.GetType(), InputSelectValue.OptionalPropagatedNameOverride.GetValue());
625           Записывает в PropagatedSelectKey значение FSelectKey(ESelectKeySource::FunctionCallNode, OverrideVariable, NAME_None)
627         Иначе
629           Записывает в PropagatedSelectKey значение InputSelectValue.InputSelectKey
631         Вызывает SwitchInputData->StaticSwitchInputs.AddUnique(FTraversedStaticSwitchInput(PropagatedSelectKey, TraversalState))
```

<a id="sym-388537"></a>

## UE::Niagara::TraversalCache::FTraversalCache::GetStackFunctionStaticInputsInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.cpp, строка 638 · function

```
void UE::Niagara::TraversalCache::FTraversalCache::GetStackFunctionStaticInputsInternal(const FTopLevelScriptStaticContext & ScriptStaticContext,const UNiagaraNodeFunctionCall & FunctionCallNode,TArray<FNiagaraVariable> & OutStaticInputs,TSet<FNiagaraVariable> & OutHiddenStaticInputs,FTraversalDebugData * TraversalDebugData,FTraversalBuilderDebugData * BuilderDebugData) const
```

AST · строки 638–686

```
646 Объявляет — TSharedPtr<const FTraversal> ScriptTraversal = GetTopLevelScriptTraversalInternal(FunctionCallNode, BuilderDebugData);
647 Если (ScriptTraversal.IsValid() == false)
649   Завершает вызов без значения
652 Объявляет — FTraversalCallingContext CallingContext(ScriptStaticContext.GlobalContext, ScriptStaticContext.FunctionInputContexts);
653 Записывает в CallingContext.ConnectionTraversalMode значение EConnectionTraversalMode::All
655 Объявляет — FCollectStaticSwitchInputs Visitor;
656 Объявляет — TSharedRef<const FTraversalData> TraversalData = ScriptTraversal->TraverseWithVisitor(CallingContext, Visitor, TraversalDebugData);
658 Объявляет — const FTraversalData* FunctionCallTraversalData = TraversalData->GetCalledFunctionTraversalData(FunctionCallNode.NodeGuid);
659 Если (FunctionCallTraversalData == nullptr)
661   Завершает вызов без значения
664 Объявляет — const FTraversalStaticSwitchInputs* TraversalStaticSwitches = static_cast<const FTraversalStaticSwitchInputs*>(FunctionCallTraversalData);
665 Объявляет — TMap<FNiagaraVariable, TArray<ETraversalStateFlags>> StaticInputVariableToFlagList;
666 Перебор — for (const FTraversedStaticSwitchInput& TraversedStaticInput : TraversalStaticSwitches->StaticSwitchInputs)
668   Вызывает OutStaticInputs.AddUnique(TraversedStaticInput.SelectKey.Variable)
669   Объявляет — TArray<ETraversalStateFlags>& StaticInputTraversalStateFlags = StaticInputVariableToFlagList.FindOrAdd(TraversedStaticInput.SelectKey.Variable);
670   Вызывает StaticInputTraversalStateFlags.Add(TraversedStaticInput.TraversalStateFlags)
673 Перебор — for (FNiagaraVariable& StaticInput : OutStaticInputs)
675   Объявляет — TArray<ETraversalStateFlags> StaticInputFlags = StaticInputVariableToFlagList[StaticInput];
676   Объявляет — bool bIsVisible = StaticInputFlags.ContainsByPredicate([](const ETraversalStateFlags& Flags) { return HasFlag(Flags, ETraversalStateFlags::CulledBySwitch) == false && HasFlag(Flags, ETraversalStateFlags::UnconnectedRoot) == false; });
681   Если (bIsVisible == false)
683     Вызывает OutHiddenStaticInputs.Add(StaticInput)
```

<a id="sym-388538"></a>

## UE::Niagara::TraversalCache::FTraversalCache::GetStackFunctionStaticInputsInternal::__anon96ef1c080202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.cpp, строка 677 · function

```
UE::Niagara::TraversalCache::FTraversalCache::GetStackFunctionStaticInputsInternal::__anon96ef1c080202(const ETraversalStateFlags& Flags)
```

Лямбда AST · строки 677–679

```
676 Захват лямбды — []
678 Возвращает HasFlag(Flags, ETraversalStateFlags::CulledBySwitch) == false && HasFlag(Flags, ETraversalStateFlags::UnconnectedRoot) == false
```

<a id="sym-388539"></a>

## UE::Niagara::TraversalCache::FTraversalCache::GetStackFunctionStaticInputPinsInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.cpp, строка 688 · function

```
void UE::Niagara::TraversalCache::FTraversalCache::GetStackFunctionStaticInputPinsInternal(const FTopLevelScriptStaticContext & ScriptStaticContext,const UNiagaraNodeFunctionCall & FunctionCallNode,TArray<UEdGraphPin * > & OutStaticInputPins,TSet<UEdGraphPin * > & OutHiddenStaticInputPins,FTraversalDebugData * TraversalDebugData) const
```

AST · строки 688–719

```
695 Объявляет — const UEdGraphSchema_Niagara* Schema = GetDefault<UEdGraphSchema_Niagara>();
696 Объявляет — TArray<FNiagaraVariable> StaticInputs;
697 Объявляет — TSet<FNiagaraVariable> HiddenStaticInputs;
698 Вызывает GetStackFunctionStaticInputs(ScriptStaticContext, FunctionCallNode, StaticInputs, HiddenStaticInputs, TraversalDebugData)
699 Перебор — for (FNiagaraVariable StaticInput : StaticInputs)
701   Объявляет — FEdGraphPinType PinType = Schema->TypeDefinitionToPinType(StaticInput.GetType());
702   Перебор — for (UEdGraphPin* Pin : FunctionCallNode.Pins)
704     Если (Pin->Direction != EEdGraphPinDirection::EGPD_Input)
706       Переходит к следующей итерации — continue;
708     Если (Pin->PinName.IsEqual(StaticInput.GetName()) && Pin->PinType == PinType)
710       Вызывает OutStaticInputPins.Add(Pin)
711       Если (HiddenStaticInputs.Contains(StaticInput))
713         Вызывает OutHiddenStaticInputPins.Add(Pin)
715       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-388540"></a>

## UE::Niagara::TraversalCache::FTraversalCache::InvalidateCacheInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.cpp, строка 721 · function

```
void UE::Niagara::TraversalCache::FTraversalCache::InvalidateCacheInternal() const
```

AST · строки 721–735

```
724 Объявляет — UE::TScopeLock ScopeLock(CachedTraversalsGuard);
725 Вызывает CachedTraversals.Empty()
728 Объявляет — UE::TScopeLock ScopeLock(CachedParsedRapidIterationParameterDataGuard);
729 Вызывает CachedParsedRapidIterationParameterData.Empty()
732 Объявляет — UE::TScopeLock ScopeLock(SoftObjectPathToScriptCacheGuard);
733 Вызывает SoftObjectPathToScriptCache.Empty()
```

<a id="sym-388541"></a>

## UE::Niagara::TraversalCache::operator |

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.cpp, строка 737 · function

```
EStackFunctionReadFilterFlags UE::Niagara::TraversalCache::operator |(EStackFunctionReadFilterFlags FlagsA,EStackFunctionReadFilterFlags FlagsB)
```

AST · строки 737–742

```
741 Возвращает (EStackFunctionReadFilterFlags)((uint8)FlagsA | (uint8)(FlagsB))
```

<a id="sym-388542"></a>

## UE::Niagara::TraversalCache::operator &

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.cpp, строка 744 · function

```
EStackFunctionReadFilterFlags UE::Niagara::TraversalCache::operator &(EStackFunctionReadFilterFlags FlagsA,EStackFunctionReadFilterFlags FlagsB)
```

AST · строки 744–749

```
748 Возвращает (EStackFunctionReadFilterFlags)((uint8)FlagsA & (uint8)(FlagsB))
```

<a id="sym-388543"></a>

## UE::Niagara::TraversalCache::operator ~

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.cpp, строка 751 · function

```
EStackFunctionReadFilterFlags UE::Niagara::TraversalCache::operator ~(EStackFunctionReadFilterFlags Flags)
```

AST · строки 751–755

```
754 Возвращает (EStackFunctionReadFilterFlags)~(uint8)Flags
```

<a id="sym-388544"></a>

## UE::Niagara::TraversalCache::FTraversalCache::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.h, строка 37 · prototype

```
void UE::Niagara::TraversalCache::FTraversalCache::Initialize()
```

[Разбор связанной реализации](symbols-0389.md#sym-388502)

<a id="sym-388545"></a>

## UE::Niagara::TraversalCache::FTraversalCache::~FTraversalCache

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.h, строка 39 · prototype

```
UE::Niagara::TraversalCache::FTraversalCache::~FTraversalCache()
```

[Разбор связанной реализации](symbols-0389.md#sym-388503)

<a id="sym-388546"></a>

## UE::Niagara::TraversalCache::FTraversalCache::GetScriptAssetTraversal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.h, строка 41 · prototype

```
TSharedPtr<const FTraversal> UE::Niagara::TraversalCache::FTraversalCache::GetScriptAssetTraversal(const FSoftObjectPath & ScriptSoftObjectPath,const FGuid & ScriptVersion,FTraversalBuilderDebugData * BuilderDebugData=nullptr)
```

[Разбор связанной реализации](symbols-0389.md#sym-388504)

<a id="sym-388547"></a>

## UE::Niagara::TraversalCache::FTraversalCache::GetScriptAssetTraversal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.h, строка 43 · prototype

```
TSharedPtr<const FTraversal> UE::Niagara::TraversalCache::FTraversalCache::GetScriptAssetTraversal(const FSoftObjectPath & ScriptSoftObjectPath,const FGuid & ScriptVersion,FTraversalDebugData * TraversalDebugData=nullptr)
```

[Разбор связанной реализации](symbols-0389.md#sym-388505)

<a id="sym-388548"></a>

## UE::Niagara::TraversalCache::FTraversalCache::GetTopLevelScriptTraversal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.h, строка 45 · prototype

```
TSharedPtr<const FTraversal> UE::Niagara::TraversalCache::FTraversalCache::GetTopLevelScriptTraversal(const UNiagaraScript & Script,FTraversalBuilderDebugData * BuilderDebugData=nullptr)
```

[Разбор связанной реализации](symbols-0389.md#sym-388506)

<a id="sym-388549"></a>

## UE::Niagara::TraversalCache::FTraversalCache::GetTopLevelScriptTraversal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.h, строка 47 · prototype

```
TSharedPtr<const FTraversal> UE::Niagara::TraversalCache::FTraversalCache::GetTopLevelScriptTraversal(const UNiagaraScript & Script,FTraversalDebugData * TraversalDebugData=nullptr)
```

[Разбор связанной реализации](symbols-0389.md#sym-388507)

<a id="sym-388550"></a>

## UE::Niagara::TraversalCache::FTraversalCache::GetTopLevelScriptFunctionInputContexts

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.h, строка 49 · prototype

```
void UE::Niagara::TraversalCache::FTraversalCache::GetTopLevelScriptFunctionInputContexts(const UNiagaraScript & Script,TMap<FGuid,FStaticContext> & OutFunctionInputContexts,FTraversalDebugData * TraversalDebugData=nullptr)
```

[Разбор связанной реализации](symbols-0389.md#sym-388508)

<a id="sym-388551"></a>

## UE::Niagara::TraversalCache::FTraversalCache::GetStackFunctionReads

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.h, строка 51 · prototype

```
void UE::Niagara::TraversalCache::FTraversalCache::GetStackFunctionReads(const FTopLevelScriptStaticContext & ScriptStaticContext,const UNiagaraNodeFunctionCall & FunctionCallNode,TArray<FNiagaraVariable> & OutReads,TSet<FNiagaraVariable> & OutHiddenReads,EStackFunctionReadFilterFlags FilterFlags=EStackFunctionReadFilterFlags::InputsOnly,FTraversalDebugData * TraversalDebugData=nullptr)
```

[Разбор связанной реализации](symbols-0389.md#sym-388509)

<a id="sym-388552"></a>

## UE::Niagara::TraversalCache::FTraversalCache::GetStackFunctionStaticInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.h, строка 59 · prototype

```
void UE::Niagara::TraversalCache::FTraversalCache::GetStackFunctionStaticInputs(const FTopLevelScriptStaticContext & ScriptStaticContext,const UNiagaraNodeFunctionCall & FunctionCallNode,TArray<FNiagaraVariable> & OutStaticInputs,TSet<FNiagaraVariable> & OutHiddenStaticInputs,FTraversalDebugData * TraversalDebugData=nullptr)
```

[Разбор связанной реализации](symbols-0389.md#sym-388510)

<a id="sym-388553"></a>

## UE::Niagara::TraversalCache::FTraversalCache::GetStackFunctionStaticInputPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.h, строка 66 · prototype

```
void UE::Niagara::TraversalCache::FTraversalCache::GetStackFunctionStaticInputPins(const FTopLevelScriptStaticContext & ScriptStaticContext,const UNiagaraNodeFunctionCall & FunctionCallNode,TArray<UEdGraphPin * > & OutStaticInputPins,TSet<UEdGraphPin * > & OutHiddenStaticInputPins,FTraversalDebugData * TraversalDebugData=nullptr)
```

[Разбор связанной реализации](symbols-0389.md#sym-388511)

<a id="sym-388554"></a>

## UE::Niagara::TraversalCache::FTraversalCache::InvalidateCache

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.h, строка 73 · prototype

```
void UE::Niagara::TraversalCache::FTraversalCache::InvalidateCache()
```

[Разбор связанной реализации](symbols-0389.md#sym-388512)

<a id="sym-388555"></a>

## UE::Niagara::TraversalCache::FTraversalCache::PostUndo

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.h, строка 76 · prototype

```
void UE::Niagara::TraversalCache::FTraversalCache::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0389.md#sym-388513)

Комментарий исходника

```
~ FEditorUndoClient interface
```

<a id="sym-388556"></a>

## UE::Niagara::TraversalCache::FTraversalCache::PostRedo

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.h, строка 77 · prototype

```
void UE::Niagara::TraversalCache::FTraversalCache::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0389.md#sym-388514)

<a id="sym-388557"></a>

## UE::Niagara::TraversalCache::FTraversalCache::OnScriptApplied

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.h, строка 80 · prototype

```
void UE::Niagara::TraversalCache::FTraversalCache::OnScriptApplied(UNiagaraScript * InScript,FGuid InVersionGuid)
```

[Разбор связанной реализации](symbols-0389.md#sym-388517)

<a id="sym-388558"></a>

## UE::Niagara::TraversalCache::FTraversalCache::GetInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.h, строка 82 · prototype

```
FTraversalCache & UE::Niagara::TraversalCache::FTraversalCache::GetInstance()
```

[Разбор связанной реализации](symbols-0389.md#sym-388515)

<a id="sym-388559"></a>

## UE::Niagara::TraversalCache::FTraversalCache::GetScriptFromPath

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.h, строка 84 · prototype

```
const UNiagaraScript * UE::Niagara::TraversalCache::FTraversalCache::GetScriptFromPath(const FSoftObjectPath & Path) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388516)

<a id="sym-388560"></a>

## UE::Niagara::TraversalCache::FTraversalCache::GetScriptAssetTraversalInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.h, строка 86 · prototype

```
TSharedPtr<const FTraversal> UE::Niagara::TraversalCache::FTraversalCache::GetScriptAssetTraversalInternal(const FSoftObjectPath & ScriptSoftObjectPath,const FGuid & ScriptVersion,FTraversalBuilderDebugData * BuilderDebugData) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388518)

<a id="sym-388561"></a>

## UE::Niagara::TraversalCache::FTraversalCache::GetTopLevelScriptTraversalInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.h, строка 88 · prototype

```
TSharedPtr<const FTraversal> UE::Niagara::TraversalCache::FTraversalCache::GetTopLevelScriptTraversalInternal(const UNiagaraScript & Script,FTraversalBuilderDebugData * BuilderDebugData) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388519)

<a id="sym-388562"></a>

## UE::Niagara::TraversalCache::FTraversalCache::GetTopLevelScriptTraversalInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.h, строка 90 · prototype

```
TSharedPtr<const FTraversal> UE::Niagara::TraversalCache::FTraversalCache::GetTopLevelScriptTraversalInternal(const UNiagaraNode & StackNode,FTraversalBuilderDebugData * BuilderDebugData) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388520)

<a id="sym-388563"></a>

## UE::Niagara::TraversalCache::FTraversalCache::GetTopLevelScriptFunctionInputContextsInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.h, строка 92 · prototype

```
void UE::Niagara::TraversalCache::FTraversalCache::GetTopLevelScriptFunctionInputContextsInternal(const UNiagaraScript & Script,TMap<FGuid,FStaticContext> & OutFunctionInputContexts,FTraversalDebugData * TraversalDebugData) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388521)

<a id="sym-388564"></a>

## UE::Niagara::TraversalCache::FTraversalCache::GetStackFunctionReadsInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.h, строка 94 · prototype

```
void UE::Niagara::TraversalCache::FTraversalCache::GetStackFunctionReadsInternal(const FTopLevelScriptStaticContext & ScriptStaticContext,const UNiagaraNodeFunctionCall & FunctionCallNode,TArray<FNiagaraVariable> & OutInputs,TSet<FNiagaraVariable> & OutHiddenInputs,EStackFunctionReadFilterFlags FilterFlags,FTraversalDebugData * TraversalDebugData,FTraversalBuilderDebugData * BuilderDebugData) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388529)

<a id="sym-388565"></a>

## UE::Niagara::TraversalCache::FTraversalCache::GetStackFunctionStaticInputsInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.h, строка 103 · prototype

```
void UE::Niagara::TraversalCache::FTraversalCache::GetStackFunctionStaticInputsInternal(const FTopLevelScriptStaticContext & ScriptStaticContext,const UNiagaraNodeFunctionCall & FunctionCallNode,TArray<FNiagaraVariable> & OutStaticInputs,TSet<FNiagaraVariable> & OutHiddenStaticInputs,FTraversalDebugData * TraversalDebugData,FTraversalBuilderDebugData * BuilderDebugData) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388537)

<a id="sym-388566"></a>

## UE::Niagara::TraversalCache::FTraversalCache::GetStackFunctionStaticInputPinsInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.h, строка 111 · prototype

```
void UE::Niagara::TraversalCache::FTraversalCache::GetStackFunctionStaticInputPinsInternal(const FTopLevelScriptStaticContext & ScriptStaticContext,const UNiagaraNodeFunctionCall & FunctionCallNode,TArray<UEdGraphPin * > & OutStaticInputPins,TSet<UEdGraphPin * > & OutHiddenStaticInputPins,FTraversalDebugData * TraversalDebugData) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388539)

<a id="sym-388567"></a>

## UE::Niagara::TraversalCache::FTraversalCache::InvalidateCacheInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.h, строка 118 · prototype

```
void UE::Niagara::TraversalCache::FTraversalCache::InvalidateCacheInternal() const
```

[Разбор связанной реализации](symbols-0389.md#sym-388540)

<a id="sym-388568"></a>

## UE::Niagara::TraversalCache::FTraversalCache::FScriptTraversalCacheKey::FScriptTraversalCacheKey

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.h, строка 123 · function

```
UE::Niagara::TraversalCache::FTraversalCache::FScriptTraversalCacheKey::FScriptTraversalCacheKey()
```

AST · строки 123–125

```
124 Пустое тело функции.
```

<a id="sym-388569"></a>

## UE::Niagara::TraversalCache::FTraversalCache::FScriptTraversalCacheKey::FromScriptAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.h, строка 127 · function

```
FScriptTraversalCacheKey UE::Niagara::TraversalCache::FTraversalCache::FScriptTraversalCacheKey::FromScriptAsset(const FObjectKey & InScriptObjectKey,const FGuid & InScriptVersion)
```

AST · строки 127–136

```
131 Возвращает FScriptTraversalCacheKey( InScriptObjectKey, InScriptVersion, ENiagaraScriptUsage::Function, FGuid())
```

<a id="sym-388570"></a>

## UE::Niagara::TraversalCache::FTraversalCache::FScriptTraversalCacheKey::FromTopLevelScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.h, строка 138 · function

```
FScriptTraversalCacheKey UE::Niagara::TraversalCache::FTraversalCache::FScriptTraversalCacheKey::FromTopLevelScript(const FObjectKey & InGraphObjectKey,ENiagaraScriptUsage InScriptUsage,const FGuid & InScriptUsageId)
```

AST · строки 138–148

```
143 Возвращает FScriptTraversalCacheKey( InGraphObjectKey, FGuid(), InScriptUsage, InScriptUsageId)
```

<a id="sym-388571"></a>

## UE::Niagara::TraversalCache::FTraversalCache::FScriptTraversalCacheKey::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.h, строка 150 · function

```
bool UE::Niagara::TraversalCache::FTraversalCache::FScriptTraversalCacheKey::operator ==(const FScriptTraversalCacheKey & Other) const
```

AST · строки 150–157

```
152 Возвращает OwningObjectKey == Other.OwningObjectKey && ScriptVersion == Other.ScriptVersion && ScriptUsage == Other.ScriptUsage && ScriptUsageId == Other.ScriptUsageId
```

<a id="sym-388572"></a>

## UE::Niagara::TraversalCache::FTraversalCache::GetTypeHash

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.h, строка 159 · function

```
uint32 UE::Niagara::TraversalCache::FTraversalCache::GetTypeHash(const FScriptTraversalCacheKey & Key)
```

AST · строки 159–162

```
161 Возвращает Key.Hash
```

<a id="sym-388573"></a>

## UE::Niagara::TraversalCache::FTraversalCache::FScriptTraversalCacheKey::FScriptTraversalCacheKey

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.h, строка 171 · function

```
UE::Niagara::TraversalCache::FTraversalCache::FScriptTraversalCacheKey::FScriptTraversalCacheKey(const FObjectKey & InOwningObjectKey,const FGuid & InScriptVersion,ENiagaraScriptUsage InScriptUsage,const FGuid & InScriptUsageId)
```

AST · строки 171–178

```
172 Инициализирует — : OwningObjectKey(InOwningObjectKey) , ScriptVersion(InScriptVersion) , ScriptUsage(InScriptUsage) , ScriptUsageId(InScriptUsageId) , Hash(ComputeHash(OwningObjectKey, ScriptVersion, ScriptUsage, ScriptUsageId))
177 Пустое тело функции.
```

<a id="sym-388574"></a>

## UE::Niagara::TraversalCache::FTraversalCache::FScriptTraversalCacheKey::ComputeHash

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.h, строка 180 · function

```
uint32 UE::Niagara::TraversalCache::FTraversalCache::FScriptTraversalCacheKey::ComputeHash(const FObjectKey & OwningObjectKey,const FGuid & ScriptVersion,ENiagaraScriptUsage ScriptUsage,const FGuid & ScriptUsageId)
```

AST · строки 180–187

```
182 Объявляет — uint32 Hash = GetTypeHash(OwningObjectKey);
183 Записывает в Hash значение HashCombine(Hash, GetTypeHash(ScriptVersion))
184 Записывает в Hash значение HashCombine(Hash, GetTypeHash(ScriptUsage))
185 Записывает в Hash значение HashCombine(Hash, GetTypeHash(ScriptUsageId))
186 Возвращает Hash
```

<a id="sym-388575"></a>

## UE::Niagara::TraversalCache::FTraversalCache::FScriptTraversalCacheValue::FScriptTraversalCacheValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.h, строка 192 · function

```
UE::Niagara::TraversalCache::FTraversalCache::FScriptTraversalCacheValue::FScriptTraversalCacheValue(FGuid InGraphChangeId,const uint32 & InTraversalCachedDataSerialNumber,TSharedRef<const FTraversal> InScriptTraversal)
```

AST · строки 192–197

```
193 Инициализирует — : GraphChangeId(InGraphChangeId) , TraversalCachedDataSerialNumber(InTraversalCachedDataSerialNumber) , ScriptTraversal(InScriptTraversal)
196 Пустое тело функции.
```

<a id="sym-388576"></a>

## UE::Niagara::TraversalCache::FTraversalCache::FParsedStaticFunctionInput::FParsedStaticFunctionInput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.h, строка 206 · function

```
UE::Niagara::TraversalCache::FTraversalCache::FParsedStaticFunctionInput::FParsedStaticFunctionInput(const FGuid & InFunctionCallNodeGuid,const FNiagaraVariableBase & InInputVariable,int32 InDataOffset)
```

AST · строки 206–211

```
207 Инициализирует — : FunctionCallNodeGuid(InFunctionCallNodeGuid) , InputVariable(InInputVariable) , DataOffset(InDataOffset)
210 Пустое тело функции.
```

<a id="sym-388577"></a>

## UE::Niagara::TraversalCache::operator |

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.h, строка 244 · prototype

```
EStackFunctionReadFilterFlags UE::Niagara::TraversalCache::operator |(EStackFunctionReadFilterFlags FlagsA,EStackFunctionReadFilterFlags FlagsB)
```

[Разбор связанной реализации](symbols-0389.md#sym-388541)

<a id="sym-388578"></a>

## UE::Niagara::TraversalCache::operator &

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.h, строка 248 · prototype

```
EStackFunctionReadFilterFlags UE::Niagara::TraversalCache::operator &(EStackFunctionReadFilterFlags FlagsA,EStackFunctionReadFilterFlags FlagsB)
```

[Разбор связанной реализации](symbols-0389.md#sym-388542)

<a id="sym-388579"></a>

## UE::Niagara::TraversalCache::operator ~

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalCache.h, строка 252 · prototype

```
EStackFunctionReadFilterFlags UE::Niagara::TraversalCache::operator ~(EStackFunctionReadFilterFlags Flags)
```

[Разбор связанной реализации](symbols-0389.md#sym-388543)

<a id="sym-388580"></a>

## UE::Niagara::TraversalCache::FSelectData::FindInputDataForSelectValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalNode.cpp, строка 8 · function

```
const FSelectInputData * UE::Niagara::TraversalCache::FSelectData::FindInputDataForSelectValue(const FSelectValue & SelectValue) const
```

AST · строки 8–18

```
10 Перебор — for (const FSelectInputData& SelectInputData : InputData)
12   Если (SelectInputData.SelectValue == SelectValue)
14     Возвращает &SelectInputData
17 Возвращает nullptr
```

<a id="sym-388581"></a>

## UE::Niagara::TraversalCache::FSelectData::FindInputDataForConnectionPinId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalNode.cpp, строка 20 · function

```
const FSelectInputData * UE::Niagara::TraversalCache::FSelectData::FindInputDataForConnectionPinId(const FGuid & ConnectionPinId) const
```

AST · строки 20–30

```
22 Перебор — for (const FSelectInputData& SelectInputData : InputData)
24   Если (SelectInputData.ConnectionPinId.IsSet() && SelectInputData.ConnectionPinId.GetValue() == ConnectionPinId)
26     Возвращает &SelectInputData
29 Возвращает nullptr
```

<a id="sym-388582"></a>

## UE::Niagara::TraversalCache::FTraversalNode::GetConnectedNodeByPinId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalNode.cpp, строка 32 · function

```
const FTraversalNode * UE::Niagara::TraversalCache::FTraversalNode::GetConnectedNodeByPinId(const FGuid & PinId) const
```

AST · строки 32–36

```
34 Объявляет — const FConnection* MatchingConnection = Connections.FindByPredicate([PinId](const FConnection& Connection) { return Connection.PinId == PinId; });
35 Возвращает MatchingConnection != nullptr ? &MatchingConnection->GetNode() : nullptr
```

<a id="sym-388583"></a>

## UE::Niagara::TraversalCache::FTraversalNode::GetConnectedNodeByPinId::__anoncfb31a3a0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalNode.cpp, строка 34 · function

```
UE::Niagara::TraversalCache::FTraversalNode::GetConnectedNodeByPinId::__anoncfb31a3a0102(const FConnection& Connection)
```

Лямбда AST · строки 34–34

```
34 Захват лямбды — [PinId]
34 Возвращает Connection.PinId == PinId
```

<a id="sym-388584"></a>

## UE::Niagara::TraversalCache::FSelectData::FindInputDataForSelectValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalNode.h, строка 26 · prototype

```
const FSelectInputData * UE::Niagara::TraversalCache::FSelectData::FindInputDataForSelectValue(const FSelectValue & SelectValue) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388580)

<a id="sym-388585"></a>

## UE::Niagara::TraversalCache::FSelectData::FindInputDataForConnectionPinId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalNode.h, строка 27 · prototype

```
const FSelectInputData * UE::Niagara::TraversalCache::FSelectData::FindInputDataForConnectionPinId(const FGuid & ConnectionPinId) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388581)

<a id="sym-388586"></a>

## UE::Niagara::TraversalCache::FParameterReference::FParameterReference

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalNode.h, строка 37 · function

```
UE::Niagara::TraversalCache::FParameterReference::FParameterReference()
```

AST · строки 37–39

```
38 Пустое тело функции.
```

<a id="sym-388587"></a>

## UE::Niagara::TraversalCache::FParameterReference::FParameterReference

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalNode.h, строка 41 · function

```
UE::Niagara::TraversalCache::FParameterReference::FParameterReference(const FNiagaraVariableBase & InParameter,EParameterFlags InFlags)
```

AST · строки 41–45

```
42 Инициализирует — : Parameter(InParameter) , Flags(InFlags)
44 Пустое тело функции.
```

<a id="sym-388588"></a>

## UE::Niagara::TraversalCache::FParameterRead::FParameterRead

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalNode.h, строка 56 · function

```
UE::Niagara::TraversalCache::FParameterRead::FParameterRead()
```

AST · строки 56–58

```
57 Пустое тело функции.
```

<a id="sym-388589"></a>

## UE::Niagara::TraversalCache::FParameterRead::FParameterRead

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalNode.h, строка 60 · function

```
UE::Niagara::TraversalCache::FParameterRead::FParameterRead(const FNiagaraVariableBase & InParameter,EParameterFlags InFlags)
```

AST · строки 60–63

```
61 Инициализирует — : FParameterReference(InParameter, InFlags)
62 Пустое тело функции.
```

<a id="sym-388590"></a>

## UE::Niagara::TraversalCache::FParameterWrite::FParameterWrite

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalNode.h, строка 72 · function

```
UE::Niagara::TraversalCache::FParameterWrite::FParameterWrite()
```

AST · строки 72–74

```
73 Пустое тело функции.
```

<a id="sym-388591"></a>

## UE::Niagara::TraversalCache::FParameterWrite::FParameterWrite

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalNode.h, строка 76 · function

```
UE::Niagara::TraversalCache::FParameterWrite::FParameterWrite(const FNiagaraVariableBase & InParameter,EParameterFlags InFlags)
```

AST · строки 76–79

```
77 Инициализирует — : FParameterReference(InParameter, InFlags)
78 Пустое тело функции.
```

<a id="sym-388592"></a>

## UE::Niagara::TraversalCache::FStaticOpData::FStaticOpData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalNode.h, строка 116 · function

```
UE::Niagara::TraversalCache::FStaticOpData::FStaticOpData()
```

AST · строки 116–119

```
117 Инициализирует — : OpName(NAME_None)
118 Пустое тело функции.
```

<a id="sym-388593"></a>

## UE::Niagara::TraversalCache::FTraversalNode::FConnection::FConnection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalNode.h, строка 134 · function

```
UE::Niagara::TraversalCache::FTraversalNode::FConnection::FConnection(const FGuid & InPinId,TSharedRef<FTraversalNode> InNode)
```

AST · строки 134–138

```
135 Инициализирует — : PinId(InPinId) , Node(InNode)
137 Пустое тело функции.
```

<a id="sym-388594"></a>

## UE::Niagara::TraversalCache::FTraversalNode::FConnection::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalNode.h, строка 140 · function

```
bool UE::Niagara::TraversalCache::FTraversalNode::FConnection::operator ==(const FConnection & Other) const
```

AST · строки 140–143

```
142 Возвращает PinId == Other.PinId && Node == Other.Node
```

<a id="sym-388595"></a>

## UE::Niagara::TraversalCache::FTraversalNode::FConnection::GetNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalNode.h, строка 145 · function

```
const FTraversalNode & UE::Niagara::TraversalCache::FTraversalNode::FConnection::GetNode() const
```

Возвращает результат Node.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 145–145

```
145 Возвращает Node.Get()
```

<a id="sym-388596"></a>

## UE::Niagara::TraversalCache::FTraversalNode::GetConnectedNodeByPinId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalNode.h, строка 153 · prototype

```
const FTraversalNode * UE::Niagara::TraversalCache::FTraversalNode::GetConnectedNodeByPinId(const FGuid & PinId) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388582)

<a id="sym-388597"></a>

## UE::Niagara::TraversalCache::FSelectValue::GetBoolTrue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.cpp, строка 10 · function

```
const FSelectValue & UE::Niagara::TraversalCache::FSelectValue::GetBoolTrue()
```

Границы Ctags · строки 10–14

```
12 Объявляет — static const FSelectValue BoolTrue = FTraversalBuilder::CreateSelectValue(true);
13 Возвращает BoolTrue
```

<a id="sym-388598"></a>

## UE::Niagara::TraversalCache::FSelectValue::GetBoolFalse

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.cpp, строка 16 · function

```
const FSelectValue & UE::Niagara::TraversalCache::FSelectValue::GetBoolFalse()
```

Границы Ctags · строки 16–20

```
18 Объявляет — static const FSelectValue BoolFalse = FTraversalBuilder::CreateSelectValue(false);
19 Возвращает BoolFalse
```

<a id="sym-388599"></a>

## UE::Niagara::TraversalCache::FSelectValue::GetDebugStateNoDebug

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.cpp, строка 22 · function

```
const FSelectValue & UE::Niagara::TraversalCache::FSelectValue::GetDebugStateNoDebug()
```

Границы Ctags · строки 22–26

```
24 Объявляет — static const FSelectValue DebugStateNoDebug = FTraversalBuilder::CreateSelectValue(FNiagaraTypeDefinition::GetFunctionDebugStateEnum(), (int32)ENiagaraFunctionDebugState::NoDebug);
25 Возвращает DebugStateNoDebug
```

<a id="sym-388600"></a>

## UE::Niagara::TraversalCache::FSelectValue::GetDebugStateBasic

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.cpp, строка 28 · function

```
const FSelectValue & UE::Niagara::TraversalCache::FSelectValue::GetDebugStateBasic()
```

Границы Ctags · строки 28–32

```
30 Объявляет — static const FSelectValue DebugStateBasic = FTraversalBuilder::CreateSelectValue(FNiagaraTypeDefinition::GetFunctionDebugStateEnum(), (int32)ENiagaraFunctionDebugState::Basic);
31 Возвращает DebugStateBasic
```

<a id="sym-388601"></a>

## UE::Niagara::TraversalCache::FStaticContext::GetSelectValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.cpp, строка 34 · function

```
TOptional<FSelectValue> UE::Niagara::TraversalCache::FStaticContext::GetSelectValue(const FSelectKey & Key) const
```

AST · строки 34–40

```
36 Объявляет — const FSelectValue* SelectValuePtr = Find(Key);
37 Возвращает SelectValuePtr != nullptr ? TOptional<FSelectValue>(*SelectValuePtr) : TOptional<FSelectValue>()
```

<a id="sym-388602"></a>

## UE::Niagara::TraversalCache::FTraversalLocalContext::GetSelectValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.cpp, строка 42 · function

```
TOptional<FSelectValue> UE::Niagara::TraversalCache::FTraversalLocalContext::GetSelectValue(const FTraversalCallingContext & CallingContext,const FSelectKey & SelectKey) const
```

AST · строки 42–65

```
44 Объявляет — TOptional<FSelectValue> SelectValue;
46 Вызывает StaticContext.GetSelectValue(SelectKey)
47 Если (SelectValue.IsSet())
49   Возвращает SelectValue
52 Записывает в SelectValue значение CallingContext.FunctionCallStaticContext.GetSelectValue(SelectKey)
53 Если (SelectValue.IsSet())
55   Возвращает SelectValue
58 Записывает в SelectValue значение CallingContext.CallingStaticContext.GetSelectValue(SelectKey)
59 Если (SelectValue.IsSet())
61   Возвращает SelectValue
64 Возвращает CallingContext.GlobalStaticContext.GetSelectValue(SelectKey)
```

<a id="sym-388603"></a>

## UE::Niagara::TraversalCache::FTraversalData::GetCalledFunctionTraversalData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.cpp, строка 67 · function

```
const FTraversalData * UE::Niagara::TraversalCache::FTraversalData::GetCalledFunctionTraversalData(FGuid FunctionCallNodeGuid) const
```

AST · строки 67–77

```
69 Перебор — for (const FFunctionCallTraversalData& FunctionCallTraversalData : CalledFunctionTraversalData)
71   Если (FunctionCallTraversalData.FunctionCallNodeGuid == FunctionCallNodeGuid)
73     Возвращает &FunctionCallTraversalData.FunctionCallTraversalData.Get()
76 Возвращает nullptr
```

<a id="sym-388604"></a>

## UE::Niagara::TraversalCache::operator |

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.cpp, строка 79 · function

```
EParameterFlags UE::Niagara::TraversalCache::operator |(EParameterFlags FlagsA,EParameterFlags FlagsB)
```

AST · строки 79–84

```
83 Возвращает (EParameterFlags)((uint16)FlagsA | (uint16)FlagsB)
```

<a id="sym-388605"></a>

## UE::Niagara::TraversalCache::operator &

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.cpp, строка 86 · function

```
EParameterFlags UE::Niagara::TraversalCache::operator &(EParameterFlags FlagsA,EParameterFlags FlagsB)
```

AST · строки 86–91

```
90 Возвращает (EParameterFlags)((uint16)FlagsA & (uint16)FlagsB)
```

<a id="sym-388606"></a>

## UE::Niagara::TraversalCache::operator ~

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.cpp, строка 93 · function

```
EParameterFlags UE::Niagara::TraversalCache::operator ~(EParameterFlags Flags)
```

AST · строки 93–97

```
96 Возвращает (EParameterFlags)(~(uint16)(Flags))
```

<a id="sym-388607"></a>

## UE::Niagara::TraversalCache::operator |

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.cpp, строка 99 · function

```
ETraversalStateFlags UE::Niagara::TraversalCache::operator |(ETraversalStateFlags FlagsA,ETraversalStateFlags FlagsB)
```

AST · строки 99–104

```
103 Возвращает (ETraversalStateFlags)((uint8)FlagsA | (uint8)FlagsB)
```

<a id="sym-388608"></a>

## UE::Niagara::TraversalCache::operator &

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.cpp, строка 106 · function

```
ETraversalStateFlags UE::Niagara::TraversalCache::operator &(ETraversalStateFlags FlagsA,ETraversalStateFlags FlagsB)
```

AST · строки 106–111

```
110 Возвращает (ETraversalStateFlags)((uint8)FlagsA & (uint8)FlagsB)
```

<a id="sym-388609"></a>

## UE::Niagara::TraversalCache::operator ~

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.cpp, строка 113 · function

```
ETraversalStateFlags UE::Niagara::TraversalCache::operator ~(ETraversalStateFlags Flags)
```

AST · строки 113–117

```
116 Возвращает (ETraversalStateFlags)(~(uint8)Flags)
```

<a id="sym-388610"></a>

## UE::Niagara::TraversalCache::FTraversalCallingContext::GenerateHash

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.cpp, строка 119 · function

```
FTraversalCallingContext::FContextHash UE::Niagara::TraversalCache::FTraversalCallingContext::GenerateHash() const
```

AST · строки 119–181

```
121 Объявляет — auto AddStaticContextToHash = [&](FMD5& Hash, const FStaticContext& StaticContext) { TArray<const TPair<FSelectKey, FSelectValue>*> KeysAndValues; KeysAndValues.Reserve(StaticContext.Num()); for (const TPair<FSelectKey, FSelectValue>& Pair : StaticContext) { KeysAndValues.Add(&Pair); } KeysAndValues.Sort([](const TPair<FSelectKey, FSelectValue>& PairA, const TPair<FSelectKey, FSelectValue>& PairB) { return PairA.Key.Variable.GetName().FastLess(PairB.Key.Variable.GetName()); }); for (const TPair<FSelectKey, FSelectValue>* Pair : KeysAndValues) { uint64 KeyNameUnstableInt = Pair->Key.Variable.GetName().ToUnstableInt(); Hash.Update((const uint8*)&KeyNameUnstableInt, sizeof(uint64)); Hash.Update((const uint8*)&Pair->Value.NumericValue, sizeof(int32)); } int32 PairCount = StaticContext.Num(); Hash.Update((uint8*)&PairCount, sizeof(int32)); };
146 Объявляет — auto AddFunctionStaticInputContextsToHash = [&](FMD5& Hash, const TMap<FGuid, FStaticContext>& FunctionStaticInputContexts) { TArray<const TPair<FGuid, FStaticContext>*> ContextPairs; ContextPairs.Reserve(FunctionStaticInputContexts.Num()); for (const TPair<FGuid, FStaticContext>& ContextPair : FunctionStaticInputContexts) { ContextPairs.Add(&ContextPair); } ContextPairs.Sort([](const TPair<FGuid, FStaticContext>& PairA, const TPair<FGuid, FStaticContext>& PairB) { return PairA.Key < PairB.Key; }); for (const TPair<FGuid, FStaticContext>* ContextPair : ContextPairs) { Hash.Update((const uint8*)&ContextPair->Key, sizeof(FGuid)); AddStaticContextToHash(Hash, ContextPair->Value); } int32 ContextPairCount = FunctionStaticInputContexts.Num(); Hash.Update((uint8*)&ContextPairCount, sizeof(int32)); };
170 Объявляет — FMD5 Hash;
171 Вызывает AddStaticContextToHash(Hash, GlobalStaticContext)
172 Вызывает AddFunctionStaticInputContextsToHash(Hash, ExternalFunctionInputStaticContexts)
173 Вызывает AddStaticContextToHash(Hash, CallingStaticContext)
174 Вызывает AddStaticContextToHash(Hash, FunctionCallStaticContext)
175 Вызывает Hash.Update((uint8*)&ConnectionTraversalMode, sizeof(EConnectionTraversalMode))
176 Вызывает Hash.Update((uint8*)&TraversalState, sizeof(ETraversalStateFlags))
178 Объявляет — FContextHash ContextHash;
179 Вызывает Hash.Final((uint8*)&ContextHash.HashData)
180 Возвращает ContextHash
```

<a id="sym-388611"></a>

## UE::Niagara::TraversalCache::FTraversalCallingContext::GenerateHash::__anon11d9602b0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.cpp, строка 122 · function

```
UE::Niagara::TraversalCache::FTraversalCallingContext::GenerateHash::__anon11d9602b0102(FMD5& Hash, const FStaticContext& StaticContext)
```

Лямбда AST · строки 122–144

```
121 Захват лямбды — [&]
123 Объявляет — TArray<const TPair<FSelectKey, FSelectValue>*> KeysAndValues;
124 Вызывает KeysAndValues.Reserve(StaticContext.Num())
125 Перебор — for (const TPair<FSelectKey, FSelectValue>& Pair : StaticContext)
127   Вызывает KeysAndValues.Add(&Pair)
130 Вызывает KeysAndValues.Sort([](const TPair<FSelectKey, FSelectValue>& PairA, const TPair<FSelectKey, FSelectValue>& PairB) { return PairA.Key.Variable.GetName().FastLess(PairB.Key.Variable.GetName()); })
135 Перебор — for (const TPair<FSelectKey, FSelectValue>* Pair : KeysAndValues)
137   Объявляет — uint64 KeyNameUnstableInt = Pair->Key.Variable.GetName().ToUnstableInt();
138   Вызывает Hash.Update((const uint8*)&KeyNameUnstableInt, sizeof(uint64))
139   Вызывает Hash.Update((const uint8*)&Pair->Value.NumericValue, sizeof(int32))
142 Объявляет — int32 PairCount = StaticContext.Num();
143 Вызывает Hash.Update((uint8*)&PairCount, sizeof(int32))
```

<a id="sym-388612"></a>

## UE::Niagara::TraversalCache::FTraversalCallingContext::GenerateHash::__anon11d9602b0102::__anon11d9602b0202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.cpp, строка 131 · function

```
UE::Niagara::TraversalCache::FTraversalCallingContext::GenerateHash::__anon11d9602b0102::__anon11d9602b0202(const TPair<FSelectKey, FSelectValue>& PairA, const TPair<FSelectKey, FSelectValue>& PairB)
```

Лямбда AST · строки 131–133

```
130 Захват лямбды — []
132 Возвращает PairA.Key.Variable.GetName().FastLess(PairB.Key.Variable.GetName())
```

<a id="sym-388613"></a>

## UE::Niagara::TraversalCache::FTraversalCallingContext::GenerateHash::__anon11d9602b0302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.cpp, строка 147 · function

```
UE::Niagara::TraversalCache::FTraversalCallingContext::GenerateHash::__anon11d9602b0302(FMD5& Hash, const TMap<FGuid, FStaticContext>& FunctionStaticInputContexts)
```

Лямбда AST · строки 147–168

```
146 Захват лямбды — [&]
148 Объявляет — TArray<const TPair<FGuid, FStaticContext>*> ContextPairs;
149 Вызывает ContextPairs.Reserve(FunctionStaticInputContexts.Num())
150 Перебор — for (const TPair<FGuid, FStaticContext>& ContextPair : FunctionStaticInputContexts)
152   Вызывает ContextPairs.Add(&ContextPair)
155 Вызывает ContextPairs.Sort([](const TPair<FGuid, FStaticContext>& PairA, const TPair<FGuid, FStaticContext>& PairB) { return PairA.Key < PairB.Key; })
160 Перебор — for (const TPair<FGuid, FStaticContext>* ContextPair : ContextPairs)
162   Вызывает Hash.Update((const uint8*)&ContextPair->Key, sizeof(FGuid))
163   Вызывает AddStaticContextToHash(Hash, ContextPair->Value)
166 Объявляет — int32 ContextPairCount = FunctionStaticInputContexts.Num();
167 Вызывает Hash.Update((uint8*)&ContextPairCount, sizeof(int32))
```

<a id="sym-388614"></a>

## UE::Niagara::TraversalCache::FTraversalCallingContext::GenerateHash::__anon11d9602b0302::__anon11d9602b0402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.cpp, строка 156 · function

```
UE::Niagara::TraversalCache::FTraversalCallingContext::GenerateHash::__anon11d9602b0302::__anon11d9602b0402(const TPair<FGuid, FStaticContext>& PairA, const TPair<FGuid, FStaticContext>& PairB)
```

Лямбда AST · строки 156–158

```
155 Захват лямбды — []
157 Возвращает PairA.Key < PairB.Key
```

<a id="sym-388615"></a>

## UE::Niagara::TraversalCache::FTraversalBuilderDebugData::AddMultipleInputConnection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.cpp, строка 183 · function

```
void UE::Niagara::TraversalCache::FTraversalBuilderDebugData::AddMultipleInputConnection(const TPair<FGuid,FGuid> & TargetNodeGuidAndPinId,const TArray<TPair<FGuid,FGuid>> & ConnectedNodeGuidsAndPinIds)
```

AST · строки 183–188

```
187 Вызывает MultipleInputConnections.AddUnique(FMultipleInputConnection(TargetNodeGuidAndPinId, ConnectedNodeGuidsAndPinIds))
```

<a id="sym-388616"></a>

## UE::Niagara::TraversalCache::FTraversalBuilderDebugData::AddUntrimmedNoop

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.cpp, строка 190 · function

```
void UE::Niagara::TraversalCache::FTraversalBuilderDebugData::AddUntrimmedNoop(const FGuid & NodeGuid,FName SourceNodeTypeName)
```

AST · строки 190–193

```
192 Вызывает UntrimmedNoops.AddUnique(FUntrimmedNoop(NodeGuid, SourceNodeTypeName))
```

<a id="sym-388617"></a>

## UE::Niagara::TraversalCache::FTraversalBuilderDebugData::AddUnresolvedSelectOutput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.cpp, строка 195 · function

```
void UE::Niagara::TraversalCache::FTraversalBuilderDebugData::AddUnresolvedSelectOutput(const FGuid & NodeGuid,const FGuid & PinGuid)
```

AST · строки 195–198

```
197 Вызывает UnresolvedSelectOutputs.AddUnique(FUnresolvedSelectOutput(NodeGuid, PinGuid))
```

<a id="sym-388618"></a>

## UE::Niagara::TraversalCache::FTraversalDebugData::AddUnresolvedSelect

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.cpp, строка 200 · function

```
void UE::Niagara::TraversalCache::FTraversalDebugData::AddUnresolvedSelect(const TArray<FGuid> & InFunctionCallStack,const FGuid & InSourceNodeGuid,const FSelectKey & InSelectKey)
```

AST · строки 200–203

```
202 Вызывает UnresolvedSelects.AddUnique(FUnresolvedSelect(InFunctionCallStack, InSourceNodeGuid, InSelectKey))
```

<a id="sym-388619"></a>

## UE::Niagara::TraversalCache::FTraversalDebugData::AddUnresolvedSelectInput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.cpp, строка 205 · function

```
void UE::Niagara::TraversalCache::FTraversalDebugData::AddUnresolvedSelectInput(const TArray<FGuid> & InFunctionCallStack,const FGuid & InSourceNodeGuid,const FSelectKey & InSelectKey,const FSelectValue & InResolvedSelectValue)
```

AST · строки 205–208

```
207 Вызывает UnresolvedSelectInputs.AddUnique(FUnresolvedSelectInput(InFunctionCallStack, InSourceNodeGuid, InSelectKey, InResolvedSelectValue))
```

<a id="sym-388620"></a>

## UE::Niagara::TraversalCache::FTraversalDebugData::AddUnresolvedRead

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.cpp, строка 210 · function

```
void UE::Niagara::TraversalCache::FTraversalDebugData::AddUnresolvedRead(const TArray<FGuid> & InFunctionCallStack,const FGuid & InSourceNodeGuid,const FNiagaraVariableBase & InReadParameter)
```

AST · строки 210–213

```
212 Вызывает UnresolvedReads.AddUnique(FUnresolvedRead(InFunctionCallStack, InSourceNodeGuid, InReadParameter))
```

<a id="sym-388621"></a>

## UE::Niagara::TraversalCache::FTraversalDebugData::AddUnresolvedStaticOp

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.cpp, строка 215 · function

```
void UE::Niagara::TraversalCache::FTraversalDebugData::AddUnresolvedStaticOp(const TArray<FGuid> & InFunctionCallStack,const FGuid & InSourceNodeGuid,FName InOpName,int32 InUnresolvedPinIndex)
```

AST · строки 215–218

```
217 Вызывает UnresolvedStaticOps.AddUnique(FUnresolvedStaticOp(InFunctionCallStack, InSourceNodeGuid, InOpName, InUnresolvedPinIndex))
```

<a id="sym-388622"></a>

## UE::Niagara::TraversalCache::FTraversalDebugData::AddUnresolvedFunctionInput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.cpp, строка 220 · function

```
void UE::Niagara::TraversalCache::FTraversalDebugData::AddUnresolvedFunctionInput(const TArray<FGuid> & InFunctionCallStack,const FGuid & InSourceNodeGuid,const FNiagaraVariableBase & InFunctionInput)
```

AST · строки 220–223

```
222 Вызывает UnresolvedReads.AddUnique(FUnresolvedRead(InFunctionCallStack, InSourceNodeGuid, InFunctionInput))
```

<a id="sym-388623"></a>

## UE::Niagara::TraversalCache::FTraversalDebugData::AddBuilderDebugOutput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.cpp, строка 225 · function

```
void UE::Niagara::TraversalCache::FTraversalDebugData::AddBuilderDebugOutput(const FSoftObjectPath InGraphPath,const ENiagaraScriptUsage InScriptUsage,const FGuid & InScriptUsageId,const FGuid & InScriptVersion,const FTraversalBuilderDebugData & InBuilderDebugData)
```

AST · строки 225–229

```
228 Вызывает BuilderDebugOutputs.AddUnique(FBuilderDebugOutput(InGraphPath, InScriptUsage, InScriptUsageId, InScriptVersion, InBuilderDebugData))
```

<a id="sym-388624"></a>

## UE::Niagara::TraversalCache::FSelectKey::FSelectKey

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 36 · function

```
UE::Niagara::TraversalCache::FSelectKey::FSelectKey()
```

AST · строки 36–39

```
37 Инициализирует — : Source(ESelectKeySource::None)
38 Пустое тело функции.
```

<a id="sym-388625"></a>

## UE::Niagara::TraversalCache::FSelectKey::FSelectKey

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 41 · function

```
UE::Niagara::TraversalCache::FSelectKey::FSelectKey(const ESelectKeySource & InSource,const FNiagaraVariableBase & InVariable,FName InNamespaceModifier)
```

AST · строки 41–46

```
42 Инициализирует — : Source(InSource) , Variable(InVariable) , NamespaceModifier(InNamespaceModifier)
45 Пустое тело функции.
```

<a id="sym-388626"></a>

## UE::Niagara::TraversalCache::FSelectKey::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 48 · function

```
bool UE::Niagara::TraversalCache::FSelectKey::IsValid() const
```

AST · строки 48–48

```
48 Возвращает Source != ESelectKeySource::None && Variable.IsValid()
```

<a id="sym-388627"></a>

## UE::Niagara::TraversalCache::FSelectKey::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 50 · function

```
bool UE::Niagara::TraversalCache::FSelectKey::operator ==(const FSelectKey & Other) const
```

AST · строки 50–53

```
52 Возвращает Source == Other.Source && Variable == Other.Variable && NamespaceModifier == Other.NamespaceModifier
```

<a id="sym-388628"></a>

## UE::Niagara::TraversalCache::GetTypeHash

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 55 · function

```
uint32 UE::Niagara::TraversalCache::GetTypeHash(const FSelectKey & Key)
```

AST · строки 55–61

```
57 Объявляет — uint32 Hash = GetTypeHash(Key.Source);
58 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Key.Variable))
59 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Key.NamespaceModifier))
60 Возвращает Hash
```

<a id="sym-388629"></a>

## UE::Niagara::TraversalCache::FSelectValue::FSelectValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 70 · function

```
UE::Niagara::TraversalCache::FSelectValue::FSelectValue()
```

AST · строки 70–73

```
71 Инициализирует — : NumericValue(0)
72 Пустое тело функции.
```

<a id="sym-388630"></a>

## UE::Niagara::TraversalCache::FSelectValue::FSelectValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 75 · function

```
UE::Niagara::TraversalCache::FSelectValue::FSelectValue(int32 InNumericValue,FName InDebugName)
```

AST · строки 75–79

```
76 Инициализирует — : NumericValue(InNumericValue) , DebugName(InDebugName)
78 Пустое тело функции.
```

<a id="sym-388631"></a>

## UE::Niagara::TraversalCache::FSelectValue::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 81 · function

```
bool UE::Niagara::TraversalCache::FSelectValue::operator ==(const FSelectValue & Other) const
```

Результат определяет оператор == для левого операнда NumericValue и правого операнда Other.NumericValue.

AST · строки 81–84

```
83 Возвращает NumericValue == Other.NumericValue
```

<a id="sym-388632"></a>

## UE::Niagara::TraversalCache::FSelectValue::GetBoolTrue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 86 · prototype

```
const FSelectValue & UE::Niagara::TraversalCache::FSelectValue::GetBoolTrue()
```

[Разбор связанной реализации](symbols-0389.md#sym-388597)

<a id="sym-388633"></a>

## UE::Niagara::TraversalCache::FSelectValue::GetBoolFalse

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 87 · prototype

```
const FSelectValue & UE::Niagara::TraversalCache::FSelectValue::GetBoolFalse()
```

[Разбор связанной реализации](symbols-0389.md#sym-388598)

<a id="sym-388634"></a>

## UE::Niagara::TraversalCache::FSelectValue::GetDebugStateNoDebug

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 88 · prototype

```
const FSelectValue & UE::Niagara::TraversalCache::FSelectValue::GetDebugStateNoDebug()
```

[Разбор связанной реализации](symbols-0389.md#sym-388599)

<a id="sym-388635"></a>

## UE::Niagara::TraversalCache::FSelectValue::GetDebugStateBasic

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 89 · prototype

```
const FSelectValue & UE::Niagara::TraversalCache::FSelectValue::GetDebugStateBasic()
```

[Разбор связанной реализации](symbols-0389.md#sym-388600)

<a id="sym-388636"></a>

## UE::Niagara::TraversalCache::FStaticContext::GetSelectValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 97 · prototype

```
TOptional<FSelectValue> UE::Niagara::TraversalCache::FStaticContext::GetSelectValue(const FSelectKey & Key) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388601)

<a id="sym-388637"></a>

## UE::Niagara::TraversalCache::operator |

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 120 · prototype

```
EParameterFlags UE::Niagara::TraversalCache::operator |(EParameterFlags FlagsA,EParameterFlags FlagsB)
```

[Разбор связанной реализации](symbols-0389.md#sym-388604)

<a id="sym-388638"></a>

## UE::Niagara::TraversalCache::operator &

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 124 · prototype

```
EParameterFlags UE::Niagara::TraversalCache::operator &(EParameterFlags FlagsA,EParameterFlags FlagsB)
```

[Разбор связанной реализации](symbols-0389.md#sym-388605)

<a id="sym-388639"></a>

## UE::Niagara::TraversalCache::operator ~

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 128 · prototype

```
EParameterFlags UE::Niagara::TraversalCache::operator ~(EParameterFlags Flags)
```

[Разбор связанной реализации](symbols-0389.md#sym-388606)

<a id="sym-388640"></a>

## UE::Niagara::TraversalCache::operator |

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 145 · prototype

```
ETraversalStateFlags UE::Niagara::TraversalCache::operator |(ETraversalStateFlags FlagsA,ETraversalStateFlags FlagsB)
```

[Разбор связанной реализации](symbols-0389.md#sym-388607)

<a id="sym-388641"></a>

## UE::Niagara::TraversalCache::operator &

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 149 · prototype

```
ETraversalStateFlags UE::Niagara::TraversalCache::operator &(ETraversalStateFlags FlagsA,ETraversalStateFlags FlagsB)
```

[Разбор связанной реализации](symbols-0389.md#sym-388608)

<a id="sym-388642"></a>

## UE::Niagara::TraversalCache::operator ~

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 153 · prototype

```
ETraversalStateFlags UE::Niagara::TraversalCache::operator ~(ETraversalStateFlags Flags)
```

[Разбор связанной реализации](symbols-0389.md#sym-388609)

<a id="sym-388643"></a>

## UE::Niagara::TraversalCache::FTraversalCallingContext::FContextHash::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 160 · function

```
bool UE::Niagara::TraversalCache::FTraversalCallingContext::FContextHash::operator ==(const FContextHash & Other) const
```

AST · строки 160–167

```
162 Возвращает HashData[0] == Other.HashData[0] && HashData[1] == Other.HashData[1] && HashData[2] == Other.HashData[2] && HashData[3] == Other.HashData[3]
```

<a id="sym-388644"></a>

## UE::Niagara::TraversalCache::FTraversalCallingContext::GetTypeHash

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 169 · function

```
uint32 UE::Niagara::TraversalCache::FTraversalCallingContext::GetTypeHash(const FContextHash & Hash)
```

Возвращает результат GetArrayHash с аргументами Hash.HashData, 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает GetArrayHash(Hash.HashData, 4)
```

<a id="sym-388645"></a>

## UE::Niagara::TraversalCache::FTraversalCallingContext::FTraversalCallingContext

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 177 · function

```
UE::Niagara::TraversalCache::FTraversalCallingContext::FTraversalCallingContext(const FStaticContext & InGlobalStaticContext,const TMap<FGuid,FStaticContext> & InExternalFunctionInputStaticContexts)
```

AST · строки 177–181

```
178 Инициализирует — : GlobalStaticContext(InGlobalStaticContext) , ExternalFunctionInputStaticContexts(InExternalFunctionInputStaticContexts)
180 Пустое тело функции.
```

<a id="sym-388646"></a>

## UE::Niagara::TraversalCache::FTraversalCallingContext::GenerateHash

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 183 · prototype

```
FContextHash UE::Niagara::TraversalCache::FTraversalCallingContext::GenerateHash() const
```

[Разбор связанной реализации](symbols-0389.md#sym-388610)

<a id="sym-388647"></a>

## UE::Niagara::TraversalCache::FTraversalLocalContext::GetSelectValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 211 · prototype

```
TOptional<FSelectValue> UE::Niagara::TraversalCache::FTraversalLocalContext::GetSelectValue(const FTraversalCallingContext & CallingContext,const FSelectKey & SelectKey) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388602)

<a id="sym-388648"></a>

## UE::Niagara::TraversalCache::FFunctionCallTraversalData::FFunctionCallTraversalData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 223 · function

```
UE::Niagara::TraversalCache::FFunctionCallTraversalData::FFunctionCallTraversalData(const FGuid & InFunctionCallNodeGuid,TSharedRef<const FTraversalData> InFunctionCallTraversalData)
```

AST · строки 223–227

```
224 Инициализирует — : FunctionCallNodeGuid(InFunctionCallNodeGuid) , FunctionCallTraversalData(InFunctionCallTraversalData)
226 Пустое тело функции.
```

<a id="sym-388649"></a>

## UE::Niagara::TraversalCache::FTraversalData::GetCalledFunctionTraversalData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 236 · prototype

```
const FTraversalData * UE::Niagara::TraversalCache::FTraversalData::GetCalledFunctionTraversalData(FGuid FunctionCallNodeGuid) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388603)

<a id="sym-388650"></a>

## UE::Niagara::TraversalCache::ITraversalVisitor::~ITraversalVisitor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 243 · prototype

```
UE::Niagara::TraversalCache::ITraversalVisitor::~ITraversalVisitor()
```

Явное объявление · строки 243–243

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-388651"></a>

## UE::Niagara::TraversalCache::ITraversalVisitor::GetVisitorId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 244 · prototype

```
const FGuid UE::Niagara::TraversalCache::ITraversalVisitor::GetVisitorId() const
```

Явное объявление · строки 244–244

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-388652"></a>

## UE::Niagara::TraversalCache::ITraversalVisitor::CreateTraversalData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 245 · prototype

```
TSharedRef<FTraversalData> UE::Niagara::TraversalCache::ITraversalVisitor::CreateTraversalData() const
```

Явное объявление · строки 245–245

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-388653"></a>

## UE::Niagara::TraversalCache::ITraversalVisitor::VisitNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 246 · prototype

```
void UE::Niagara::TraversalCache::ITraversalVisitor::VisitNode(ETraversalStateFlags TraversalStateFlags,const FTraversalNode & Node,FTraversalData & TraversalData) const
```

Явное объявление · строки 246–246

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-388654"></a>

## UE::Niagara::TraversalCache::FScriptReference::FScriptReference

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 251 · function

```
UE::Niagara::TraversalCache::FScriptReference::FScriptReference()
```

AST · строки 251–251

```
251 Пустое тело функции.
```

<a id="sym-388655"></a>

## UE::Niagara::TraversalCache::FScriptReference::FScriptReference

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 253 · function

```
UE::Niagara::TraversalCache::FScriptReference::FScriptReference(const FSoftObjectPath & InPath,const FGuid & InVersion)
```

AST · строки 253–257

```
254 Инициализирует — : Path(InPath) , Version(InVersion)
256 Пустое тело функции.
```

<a id="sym-388656"></a>

## UE::Niagara::TraversalCache::FScriptReference::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 259 · function

```
bool UE::Niagara::TraversalCache::FScriptReference::operator ==(const FScriptReference & Other) const
```

AST · строки 259–262

```
261 Возвращает Path == Other.Path && Version == Other.Version
```

<a id="sym-388657"></a>

## UE::Niagara::TraversalCache::GetTypeHash

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 264 · function

```
uint32 UE::Niagara::TraversalCache::GetTypeHash(const FScriptReference & ScriptReference)
```

AST · строки 264–267

```
266 Возвращает HashCombine(GetTypeHash(ScriptReference.Path), GetTypeHash(ScriptReference.Version))
```

<a id="sym-388658"></a>

## UE::Niagara::TraversalCache::FTraversalBuilderDebugData::FMultipleInputConnection::FMultipleInputConnection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 277 · function

```
UE::Niagara::TraversalCache::FTraversalBuilderDebugData::FMultipleInputConnection::FMultipleInputConnection(const TPair<FGuid,FGuid> InTargetNodeGuidAndPinId,const TArray<TPair<FGuid,FGuid>> & InConnectedNodeGuidsAndPinIds)
```

AST · строки 277–281

```
278 Инициализирует — : TargetNodeGuidAndPinId(InTargetNodeGuidAndPinId) , ConnectedNodeGuidsAndPinIds(InConnectedNodeGuidsAndPinIds)
280 Пустое тело функции.
```

<a id="sym-388659"></a>

## UE::Niagara::TraversalCache::FTraversalBuilderDebugData::FMultipleInputConnection::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 283 · function

```
bool UE::Niagara::TraversalCache::FTraversalBuilderDebugData::FMultipleInputConnection::operator ==(const FMultipleInputConnection & Other) const
```

AST · строки 283–288

```
285 Возвращает TargetNodeGuidAndPinId == Other.TargetNodeGuidAndPinId && ConnectedNodeGuidsAndPinIds == Other.ConnectedNodeGuidsAndPinIds
```

<a id="sym-388660"></a>

## UE::Niagara::TraversalCache::FTraversalBuilderDebugData::FUntrimmedNoop::FUntrimmedNoop

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 296 · function

```
UE::Niagara::TraversalCache::FTraversalBuilderDebugData::FUntrimmedNoop::FUntrimmedNoop(const FGuid & InNodeGuid,FName InSourceNodeTypeName)
```

AST · строки 296–300

```
297 Инициализирует — : NodeGuid(InNodeGuid) , SourceNodeTypeName(InSourceNodeTypeName)
299 Пустое тело функции.
```

<a id="sym-388661"></a>

## UE::Niagara::TraversalCache::FTraversalBuilderDebugData::FUntrimmedNoop::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 302 · function

```
bool UE::Niagara::TraversalCache::FTraversalBuilderDebugData::FUntrimmedNoop::operator ==(const FUntrimmedNoop & Other) const
```

AST · строки 302–305

```
304 Возвращает NodeGuid == Other.NodeGuid && SourceNodeTypeName == Other.SourceNodeTypeName
```

<a id="sym-388662"></a>

## UE::Niagara::TraversalCache::FTraversalBuilderDebugData::FUnresolvedSelectOutput::FUnresolvedSelectOutput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 313 · function

```
UE::Niagara::TraversalCache::FTraversalBuilderDebugData::FUnresolvedSelectOutput::FUnresolvedSelectOutput(const FGuid & InNodeGuid,const FGuid & InPinGuid)
```

AST · строки 313–317

```
314 Инициализирует — : NodeGuid(InNodeGuid) , PinGuid(InPinGuid)
316 Пустое тело функции.
```

<a id="sym-388663"></a>

## UE::Niagara::TraversalCache::FTraversalBuilderDebugData::FUnresolvedSelectOutput::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 319 · function

```
bool UE::Niagara::TraversalCache::FTraversalBuilderDebugData::FUnresolvedSelectOutput::operator ==(const FUnresolvedSelectOutput & Other) const
```

AST · строки 319–322

```
321 Возвращает NodeGuid == Other.NodeGuid && PinGuid == Other.PinGuid
```

<a id="sym-388664"></a>

## UE::Niagara::TraversalCache::FTraversalBuilderDebugData::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 328 · function

```
bool UE::Niagara::TraversalCache::FTraversalBuilderDebugData::operator ==(const FTraversalBuilderDebugData & Other) const
```

AST · строки 328–332

```
330 Возвращает MultipleInputConnections == Other.MultipleInputConnections && UntrimmedNoops == Other.UntrimmedNoops
```

<a id="sym-388665"></a>

## UE::Niagara::TraversalCache::FTraversalBuilderDebugData::AddMultipleInputConnection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 334 · prototype

```
void UE::Niagara::TraversalCache::FTraversalBuilderDebugData::AddMultipleInputConnection(const TPair<FGuid,FGuid> & TargetNodeGuidAndPinId,const TArray<TPair<FGuid,FGuid>> & ConnectedNodeGuidsAndPinIds)
```

[Разбор связанной реализации](symbols-0389.md#sym-388615)

<a id="sym-388666"></a>

## UE::Niagara::TraversalCache::FTraversalBuilderDebugData::AddUntrimmedNoop

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 338 · prototype

```
void UE::Niagara::TraversalCache::FTraversalBuilderDebugData::AddUntrimmedNoop(const FGuid & NodeGuid,FName SourceNodeTypeName)
```

[Разбор связанной реализации](symbols-0389.md#sym-388616)

<a id="sym-388667"></a>

## UE::Niagara::TraversalCache::FTraversalBuilderDebugData::AddUnresolvedSelectOutput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 340 · prototype

```
void UE::Niagara::TraversalCache::FTraversalBuilderDebugData::AddUnresolvedSelectOutput(const FGuid & NodeGuid,const FGuid & PinGuid)
```

[Разбор связанной реализации](symbols-0389.md#sym-388617)

<a id="sym-388668"></a>

## UE::Niagara::TraversalCache::FTraversalBuilderDebugData::HasData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 342 · function

```
bool UE::Niagara::TraversalCache::FTraversalBuilderDebugData::HasData() const
```

AST · строки 342–348

```
344 Возвращает MultipleInputConnections.Num() > 0 || UntrimmedNoops.Num() > 0 || UnresolvedSelectOutputs.Num() > 0
```

<a id="sym-388669"></a>

## UE::Niagara::TraversalCache::FTraversalBuilderDebugData::GetMultipleInputConnections

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 350 · function

```
const TArray<FMultipleInputConnection> & UE::Niagara::TraversalCache::FTraversalBuilderDebugData::GetMultipleInputConnections() const
```

Границы Ctags · строки 350–350

```
350 Возвращает MultipleInputConnections
```

<a id="sym-388670"></a>

## UE::Niagara::TraversalCache::FTraversalBuilderDebugData::GetUntrimmedNoops

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 352 · function

```
const TArray<FUntrimmedNoop> & UE::Niagara::TraversalCache::FTraversalBuilderDebugData::GetUntrimmedNoops() const
```

Границы Ctags · строки 352–352

```
352 Возвращает UntrimmedNoops
```

<a id="sym-388671"></a>

## UE::Niagara::TraversalCache::FTraversalBuilderDebugData::GetUnresolvedSelectOutputs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 354 · function

```
const TArray<FUnresolvedSelectOutput> & UE::Niagara::TraversalCache::FTraversalBuilderDebugData::GetUnresolvedSelectOutputs() const
```

Границы Ctags · строки 354–354

```
354 Возвращает UnresolvedSelectOutputs
```

<a id="sym-388672"></a>

## UE::Niagara::TraversalCache::FTraversalDebugData::FUnresolvedBase::FUnresolvedBase

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 366 · function

```
UE::Niagara::TraversalCache::FTraversalDebugData::FUnresolvedBase::FUnresolvedBase(const TArray<FGuid> & InFunctionCallStack,const FGuid & InSourceNodeGuid)
```

AST · строки 366–370

```
367 Инициализирует — : FunctionCallStack(InFunctionCallStack) , SourceNodeGuid(InSourceNodeGuid)
369 Пустое тело функции.
```

<a id="sym-388673"></a>

## UE::Niagara::TraversalCache::FTraversalDebugData::FUnresolvedBase::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 372 · function

```
bool UE::Niagara::TraversalCache::FTraversalDebugData::FUnresolvedBase::operator ==(const FUnresolvedBase & Other) const
```

AST · строки 372–377

```
374 Возвращает FunctionCallStack == Other.FunctionCallStack && SourceNodeGuid == Other.SourceNodeGuid
```

<a id="sym-388674"></a>

## UE::Niagara::TraversalCache::FTraversalDebugData::FUnresolvedSelect::FUnresolvedSelect

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 385 · function

```
UE::Niagara::TraversalCache::FTraversalDebugData::FUnresolvedSelect::FUnresolvedSelect(const TArray<FGuid> & InFunctionCallStack,const FGuid & InSourceNodeGuid,const FSelectKey & InSelectKey)
```

AST · строки 385–389

```
386 Инициализирует — : FUnresolvedBase(InFunctionCallStack, InSourceNodeGuid) , SelectKey(InSelectKey)
388 Пустое тело функции.
```

<a id="sym-388675"></a>

## UE::Niagara::TraversalCache::FTraversalDebugData::FUnresolvedSelect::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 391 · function

```
bool UE::Niagara::TraversalCache::FTraversalDebugData::FUnresolvedSelect::operator ==(const FUnresolvedSelect & Other) const
```

AST · строки 391–394

```
393 Возвращает (FUnresolvedBase&)*this == (FUnresolvedBase&)Other && SelectKey == Other.SelectKey
```

<a id="sym-388676"></a>

## UE::Niagara::TraversalCache::FTraversalDebugData::FUnresolvedSelectInput::FUnresolvedSelectInput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 401 · function

```
UE::Niagara::TraversalCache::FTraversalDebugData::FUnresolvedSelectInput::FUnresolvedSelectInput(const TArray<FGuid> & InFunctionCallStack,const FGuid & InSourceNodeGuid,const FSelectKey & InSelectKey,const FSelectValue & InResolvedSelectValue)
```

AST · строки 401–406

```
402 Инициализирует — : FUnresolvedBase(InFunctionCallStack, InSourceNodeGuid) , SelectKey(InSelectKey) , ResolvedSelectValue(InResolvedSelectValue)
405 Пустое тело функции.
```

<a id="sym-388677"></a>

## UE::Niagara::TraversalCache::FTraversalDebugData::FUnresolvedSelectInput::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 408 · function

```
bool UE::Niagara::TraversalCache::FTraversalDebugData::FUnresolvedSelectInput::operator ==(const FUnresolvedSelectInput & Other) const
```

AST · строки 408–414

```
410 Возвращает (FUnresolvedBase&)*this == (FUnresolvedBase&)Other && SelectKey == Other.SelectKey && ResolvedSelectValue == Other.ResolvedSelectValue
```

<a id="sym-388678"></a>

## UE::Niagara::TraversalCache::FTraversalDebugData::FUnresolvedRead::FUnresolvedRead

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 422 · function

```
UE::Niagara::TraversalCache::FTraversalDebugData::FUnresolvedRead::FUnresolvedRead(const TArray<FGuid> & InFunctionCallStack,const FGuid & InSourceNodeGuid,const FNiagaraVariableBase & InReadParameter)
```

AST · строки 422–426

```
423 Инициализирует — : FUnresolvedBase(InFunctionCallStack, InSourceNodeGuid) , ReadParameter(InReadParameter)
425 Пустое тело функции.
```

<a id="sym-388679"></a>

## UE::Niagara::TraversalCache::FTraversalDebugData::FUnresolvedRead::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 428 · function

```
bool UE::Niagara::TraversalCache::FTraversalDebugData::FUnresolvedRead::operator ==(const FUnresolvedRead & Other) const
```

AST · строки 428–431

```
430 Возвращает (FUnresolvedBase&)*this == (FUnresolvedBase&)Other && ReadParameter == Other.ReadParameter
```

<a id="sym-388680"></a>

## UE::Niagara::TraversalCache::FTraversalDebugData::FUnresolvedStaticOp::FUnresolvedStaticOp

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 438 · function

```
UE::Niagara::TraversalCache::FTraversalDebugData::FUnresolvedStaticOp::FUnresolvedStaticOp(const TArray<FGuid> & InFunctionCallStack,const FGuid & InSourceNodeGuid,FName InOpName,int32 InUnresolvedPinIndex)
```

AST · строки 438–443

```
439 Инициализирует — : FUnresolvedBase(InFunctionCallStack, InSourceNodeGuid) , OpName(InOpName) , UnresolvedPinIndex(InUnresolvedPinIndex)
442 Пустое тело функции.
```

<a id="sym-388681"></a>

## UE::Niagara::TraversalCache::FTraversalDebugData::FUnresolvedStaticOp::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 445 · function

```
bool UE::Niagara::TraversalCache::FTraversalDebugData::FUnresolvedStaticOp::operator ==(const FUnresolvedStaticOp & Other) const
```

AST · строки 445–452

```
448 Возвращает (FUnresolvedBase&)*this == (FUnresolvedBase&)Other && OpName == Other.OpName && UnresolvedPinIndex == Other.UnresolvedPinIndex
```

<a id="sym-388682"></a>

## UE::Niagara::TraversalCache::FTraversalDebugData::FUnresolvedFunctionInput::FUnresolvedFunctionInput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 460 · function

```
UE::Niagara::TraversalCache::FTraversalDebugData::FUnresolvedFunctionInput::FUnresolvedFunctionInput(const TArray<FGuid> & InFunctionCallStack,const FGuid & InSourceNodeGuid,const FNiagaraVariableBase & InFunctionInputParameter)
```

AST · строки 460–464

```
461 Инициализирует — : FUnresolvedBase(InFunctionCallStack, InSourceNodeGuid) , FunctionInputParameter(InFunctionInputParameter)
463 Пустое тело функции.
```

<a id="sym-388683"></a>

## UE::Niagara::TraversalCache::FTraversalDebugData::FUnresolvedFunctionInput::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 466 · function

```
bool UE::Niagara::TraversalCache::FTraversalDebugData::FUnresolvedFunctionInput::operator ==(const FUnresolvedFunctionInput & Other) const
```

AST · строки 466–469

```
468 Возвращает (FUnresolvedBase&)*this == (FUnresolvedBase&)Other && FunctionInputParameter == Other.FunctionInputParameter
```

<a id="sym-388684"></a>

## UE::Niagara::TraversalCache::FTraversalDebugData::FBuilderDebugOutput::FBuilderDebugOutput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 476 · function

```
UE::Niagara::TraversalCache::FTraversalDebugData::FBuilderDebugOutput::FBuilderDebugOutput(const FSoftObjectPath InScriptPath,const ENiagaraScriptUsage InScriptUsage,const FGuid & InScriptUsageId,const FGuid & InScriptVersion,const FTraversalBuilderDebugData & InBuilderDebugData)
```

AST · строки 476–484

```
478 Инициализирует — : ScriptPath(InScriptPath) , ScriptUsage(InScriptUsage) , ScriptUsageId(InScriptUsageId) , ScriptVersion(InScriptVersion) , BuilderDebugData(InBuilderDebugData)
483 Пустое тело функции.
```

<a id="sym-388685"></a>

## UE::Niagara::TraversalCache::FTraversalDebugData::FBuilderDebugOutput::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 487 · function

```
bool UE::Niagara::TraversalCache::FTraversalDebugData::FBuilderDebugOutput::operator ==(const FBuilderDebugOutput & Other) const
```

AST · строки 487–495

```
489 Возвращает ScriptPath == Other.ScriptPath && ScriptUsage == Other.ScriptUsage && ScriptUsageId == Other.ScriptUsageId && ScriptVersion == Other.ScriptVersion && BuilderDebugData == Other.BuilderDebugData
```

<a id="sym-388686"></a>

## UE::Niagara::TraversalCache::FTraversalDebugData::AddUnresolvedSelect

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 504 · prototype

```
void UE::Niagara::TraversalCache::FTraversalDebugData::AddUnresolvedSelect(const TArray<FGuid> & InFunctionCallStack,const FGuid & InSourceNodeGuid,const FSelectKey & InSelectKey)
```

[Разбор связанной реализации](symbols-0389.md#sym-388618)

<a id="sym-388687"></a>

## UE::Niagara::TraversalCache::FTraversalDebugData::AddUnresolvedSelectInput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 505 · prototype

```
void UE::Niagara::TraversalCache::FTraversalDebugData::AddUnresolvedSelectInput(const TArray<FGuid> & InFunctionCallStack,const FGuid & InSourceNodeGuid,const FSelectKey & InSelectKey,const FSelectValue & InResolvedSelectValue)
```

[Разбор связанной реализации](symbols-0389.md#sym-388619)

<a id="sym-388688"></a>

## UE::Niagara::TraversalCache::FTraversalDebugData::AddUnresolvedRead

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 506 · prototype

```
void UE::Niagara::TraversalCache::FTraversalDebugData::AddUnresolvedRead(const TArray<FGuid> & InFunctionCallStack,const FGuid & InSourceNodeGuid,const FNiagaraVariableBase & InReadParameter)
```

[Разбор связанной реализации](symbols-0389.md#sym-388620)

<a id="sym-388689"></a>

## UE::Niagara::TraversalCache::FTraversalDebugData::AddUnresolvedStaticOp

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 507 · prototype

```
void UE::Niagara::TraversalCache::FTraversalDebugData::AddUnresolvedStaticOp(const TArray<FGuid> & InFunctionCallStack,const FGuid & InSourceNodeGuid,FName InOpName,int32 InUnresolvedPinIndex)
```

[Разбор связанной реализации](symbols-0389.md#sym-388621)

<a id="sym-388690"></a>

## UE::Niagara::TraversalCache::FTraversalDebugData::AddUnresolvedFunctionInput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 508 · prototype

```
void UE::Niagara::TraversalCache::FTraversalDebugData::AddUnresolvedFunctionInput(const TArray<FGuid> & InFunctionCallStack,const FGuid & InSourceNodeGuid,const FNiagaraVariableBase & InFunctionInput)
```

[Разбор связанной реализации](symbols-0389.md#sym-388622)

<a id="sym-388691"></a>

## UE::Niagara::TraversalCache::FTraversalDebugData::AddBuilderDebugOutput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 509 · prototype

```
void UE::Niagara::TraversalCache::FTraversalDebugData::AddBuilderDebugOutput(const FSoftObjectPath InGraphPath,const ENiagaraScriptUsage InScriptUsage,const FGuid & InScriptUsageId,const FGuid & InScriptVersion,const FTraversalBuilderDebugData & InBuilderDebugData)
```

[Разбор связанной реализации](symbols-0389.md#sym-388623)

<a id="sym-388692"></a>

## UE::Niagara::TraversalCache::FTraversalDebugData::HasData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 512 · function

```
bool UE::Niagara::TraversalCache::FTraversalDebugData::HasData() const
```

AST · строки 512–518

```
512 Возвращает UnresolvedSelects.Num() > 0 || UnresolvedSelectInputs.Num() > 0 || UnresolvedReads.Num() > 0 || UnresolvedStaticOps.Num() > 0 || UnresolvedFunctionInputs.Num() > 0 || BuilderDebugOutputs.Num() > 0
```

<a id="sym-388693"></a>

## UE::Niagara::TraversalCache::FTraversalDebugData::GetUnresolvedSelects

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 520 · function

```
const TArray<FUnresolvedSelect> & UE::Niagara::TraversalCache::FTraversalDebugData::GetUnresolvedSelects() const
```

Границы Ctags · строки 520–520

```
520 Возвращает UnresolvedSelects
```

<a id="sym-388694"></a>

## UE::Niagara::TraversalCache::FTraversalDebugData::GetUnresolvedSelectInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 521 · function

```
const TArray<FUnresolvedSelectInput> & UE::Niagara::TraversalCache::FTraversalDebugData::GetUnresolvedSelectInputs() const
```

Границы Ctags · строки 521–521

```
521 Возвращает UnresolvedSelectInputs
```

<a id="sym-388695"></a>

## UE::Niagara::TraversalCache::FTraversalDebugData::GetUnresolvedReads

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 522 · function

```
const TArray<FUnresolvedRead> & UE::Niagara::TraversalCache::FTraversalDebugData::GetUnresolvedReads() const
```

Границы Ctags · строки 522–522

```
522 Возвращает UnresolvedReads
```

<a id="sym-388696"></a>

## UE::Niagara::TraversalCache::FTraversalDebugData::GetUnresolvedStaticOps

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 523 · function

```
const TArray<FUnresolvedStaticOp> & UE::Niagara::TraversalCache::FTraversalDebugData::GetUnresolvedStaticOps() const
```

Границы Ctags · строки 523–523

```
523 Возвращает UnresolvedStaticOps
```

<a id="sym-388697"></a>

## UE::Niagara::TraversalCache::FTraversalDebugData::GetUnresolvedFunctionInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 524 · function

```
const TArray<FUnresolvedFunctionInput> & UE::Niagara::TraversalCache::FTraversalDebugData::GetUnresolvedFunctionInputs() const
```

Границы Ctags · строки 524–524

```
524 Возвращает UnresolvedFunctionInputs
```

<a id="sym-388698"></a>

## UE::Niagara::TraversalCache::FTraversalDebugData::GetBuilderDebugOutputs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 525 · function

```
const TArray<FBuilderDebugOutput> UE::Niagara::TraversalCache::FTraversalDebugData::GetBuilderDebugOutputs() const
```

AST · строки 525–525

```
525 Возвращает BuilderDebugOutputs
```

<a id="sym-388699"></a>

## UE::Niagara::TraversalCache::HasFlag

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 537 · function

```
bool UE::Niagara::TraversalCache::HasFlag(TEnumFlag Flags,TEnumFlag FlagToCheck)
```

AST · строки 537–540

```
539 Возвращает (Flags & FlagToCheck) == FlagToCheck
```

<a id="sym-388700"></a>

## UE::Niagara::TraversalCache::SetFlag

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 543 · function

```
TEnumFlag UE::Niagara::TraversalCache::SetFlag(TEnumFlag Flags,TEnumFlag FlagToCheck)
```

AST · строки 543–546

```
545 Возвращает Flags | FlagToCheck
```

<a id="sym-388701"></a>

## UE::Niagara::TraversalCache::ClearFlag

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TraversalCache/TraversalShared.h, строка 549 · function

```
TEnumFlag UE::Niagara::TraversalCache::ClearFlag(TEnumFlag Flags,TEnumFlag FlagToCheck)
```

AST · строки 549–552

```
551 Возвращает Flags & ~FlagToCheck
```

<a id="sym-388702"></a>

## SNiagaraBoolParameterEditor::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraBoolTypeEditorUtilities.cpp, строка 15 · function

```
SNiagaraBoolParameterEditor::SLATE_BEGIN_ARGS(SNiagaraBoolParameterEditor)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-388703"></a>

## SNiagaraBoolParameterEditor::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraBoolTypeEditorUtilities.cpp, строка 16 · prototype

```
SNiagaraBoolParameterEditor::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-388704"></a>

## SNiagaraBoolParameterEditor::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraBoolTypeEditorUtilities.cpp, строка 18 · function

```
void SNiagaraBoolParameterEditor::Construct(const FArguments & InArgs)
```

AST · строки 18–32

```
20 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0) .AutoWidth() [ SNew(SCheckBox) .IsChecked(this, &SNiagaraBoolParameterEditor::GetCheckState) .OnCheckStateChanged(this, &SNiagaraBoolParameterEditor::OnCheckStateChanged) ] ]
```

<a id="sym-388705"></a>

## SNiagaraBoolParameterEditor::UpdateInternalValueFromStruct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraBoolTypeEditorUtilities.cpp, строка 34 · function

```
void SNiagaraBoolParameterEditor::UpdateInternalValueFromStruct(TSharedRef<FStructOnScope> Struct)
```

AST · строки 34–38

```
36 Вызывает checkf(Struct->GetStruct() == FNiagaraTypeDefinition::GetBoolStruct(), TEXT("Struct type not supported."))
37 Записывает в bBoolValue значение ((FNiagaraBool*)Struct->GetStructMemory())->GetValue()
```

<a id="sym-388706"></a>

## SNiagaraBoolParameterEditor::UpdateStructFromInternalValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraBoolTypeEditorUtilities.cpp, строка 40 · function

```
void SNiagaraBoolParameterEditor::UpdateStructFromInternalValue(TSharedRef<FStructOnScope> Struct)
```

AST · строки 40–46

```
44 Вызывает checkf(Struct->GetStruct() == FNiagaraTypeDefinition::GetBoolStruct(), TEXT("Struct type not supported."))
45 Вызывает ((FNiagaraBool*)Struct->GetStructMemory())->SetValue(bBoolValue)
```

<a id="sym-388707"></a>

## SNiagaraBoolParameterEditor::GetCheckState

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraBoolTypeEditorUtilities.cpp, строка 49 · function

```
ECheckBoxState SNiagaraBoolParameterEditor::GetCheckState() const
```

Выбирает возвращаемое выражение по условию bBoolValue. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 49–52

```
51 Возвращает bBoolValue ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-388708"></a>

## SNiagaraBoolParameterEditor::OnCheckStateChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraBoolTypeEditorUtilities.cpp, строка 54 · function

```
void SNiagaraBoolParameterEditor::OnCheckStateChanged(ECheckBoxState InCheckState)
```

AST · строки 54–58

```
56 Записывает в bBoolValue значение InCheckState == ECheckBoxState::Checked
57 Вызывает ExecuteOnValueChanged()
```

<a id="sym-388709"></a>

## FNiagaraEditorBoolTypeUtilities::CreateParameterEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraBoolTypeEditorUtilities.cpp, строка 64 · function

```
TSharedPtr<SNiagaraParameterEditor> FNiagaraEditorBoolTypeUtilities::CreateParameterEditor(const FNiagaraTypeDefinition & ParameterType,EUnit DisplayUnit,const FNiagaraInputParameterCustomization & WidgetCustomization) const
```

Возвращает результат SNew с аргументами SNiagaraBoolParameterEditor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает SNew(SNiagaraBoolParameterEditor)
```

<a id="sym-388710"></a>

## FNiagaraEditorBoolTypeUtilities::CanHandlePinDefaults

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraBoolTypeEditorUtilities.cpp, строка 69 · function

```
bool FNiagaraEditorBoolTypeUtilities::CanHandlePinDefaults() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 69–72

```
71 Возвращает true
```

<a id="sym-388711"></a>

## FNiagaraEditorBoolTypeUtilities::GetPinDefaultStringFromValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraBoolTypeEditorUtilities.cpp, строка 74 · function

```
FString FNiagaraEditorBoolTypeUtilities::GetPinDefaultStringFromValue(const FNiagaraVariable & AllocatedVariable) const
```

AST · строки 74–78

```
76 Вызывает checkf(AllocatedVariable.IsDataAllocated(), TEXT("Can not generate a default value string for an unallocated variable."))
77 Возвращает LexToString(AllocatedVariable.GetValue<FNiagaraBool>().GetValue())
```

<a id="sym-388712"></a>

## FNiagaraEditorBoolTypeUtilities::SetValueFromPinDefaultString

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraBoolTypeEditorUtilities.cpp, строка 80 · function

```
bool FNiagaraEditorBoolTypeUtilities::SetValueFromPinDefaultString(const FString & StringValue,FNiagaraVariable & Variable) const
```

AST · строки 80–91

```
82 Объявляет — bool bBoolValue = false;
83 Если (LexTryParseString(bBoolValue, *StringValue) || !Variable.IsDataAllocated())
85   Объявляет — FNiagaraBool BoolValue;
86   Вызывает BoolValue.SetValue(bBoolValue)
87   Вызывает Variable.SetValue<FNiagaraBool>(BoolValue)
88   Возвращает true
90 Возвращает false
```

<a id="sym-388713"></a>

## FNiagaraEditorBoolTypeUtilities::TryUpdateClipboardPortableValueFromTypedValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraBoolTypeEditorUtilities.cpp, строка 93 · function

```
bool FNiagaraEditorBoolTypeUtilities::TryUpdateClipboardPortableValueFromTypedValue(const FNiagaraTypeDefinition & InSourceType,const FNiagaraVariant & InSourceValue,FNiagaraClipboardPortableValue & InTargetClipboardPortableValue) const
```

AST · строки 93–104

```
95 Если (InSourceType == FNiagaraTypeDefinition::GetBoolDef() && InSourceValue.GetNumBytes() == FNiagaraTypeDefinition::GetBoolDef().GetSize())
97   Объявляет — FNiagaraVariable Temp(InSourceType, NAME_None);
98   Вызывает Temp.SetData(InSourceValue.GetBytes())
99   Объявляет — bool BoolValue = Temp.GetValue<FNiagaraBool>().GetValue();
100   Записывает в InTargetClipboardPortableValue.ValueString значение LexToString(BoolValue)
101   Возвращает true
103 Возвращает false
```

<a id="sym-388714"></a>

## FNiagaraEditorBoolTypeUtilities::TryUpdateTypedValueFromClipboardPortableValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraBoolTypeEditorUtilities.cpp, строка 106 · function

```
bool FNiagaraEditorBoolTypeUtilities::TryUpdateTypedValueFromClipboardPortableValue(const FNiagaraClipboardPortableValue & InSourceClipboardPortableValue,const FNiagaraTypeDefinition & InTargetType,FNiagaraVariant & InTargetValue) const
```

AST · строки 106–120

```
108 Объявляет — bool BoolValue;
109 Если (InTargetType == FNiagaraTypeDefinition::GetBoolDef() && LexTryParseString(BoolValue, *InSourceClipboardPortableValue.ValueString))
112   Объявляет — FNiagaraBool NiagaraBoolValue;
113   Вызывает NiagaraBoolValue.SetValue(BoolValue)
114   Объявляет — FNiagaraVariable Temp(InTargetType, NAME_None);
115   Вызывает Temp.SetValue<FNiagaraBool>(NiagaraBoolValue)
116   Вызывает InTargetValue.SetBytes(Temp.GetData(), Temp.GetSizeInBytes())
117   Возвращает true
119 Возвращает false
```

<a id="sym-388715"></a>

## FNiagaraEditorBoolTypeUtilities::VariableToSelectNumericValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraBoolTypeEditorUtilities.cpp, строка 122 · function

```
int32 FNiagaraEditorBoolTypeUtilities::VariableToSelectNumericValue(const FNiagaraVariable & InVariableValue) const
```

AST · строки 122–134

```
124 Объявляет — FNiagaraTypeDefinition BaseDefinition = InVariableValue.GetType().RemoveStaticDef();
125 Если (ensureMsgf(BaseDefinition == FNiagaraTypeDefinition::GetBoolDef() && InVariableValue.IsDataAllocated(), TEXT("InVariableValue must be of type FNiagaraBool and have its data allocated to convert to a select value.")) == false)
128   Возвращает INDEX_NONE
132 Объявляет — bool bBoolValue = InVariableValue.GetValue<FNiagaraBool>().GetValue();
133 Возвращает bBoolValue ? 1 : 0
```

<a id="sym-388716"></a>

## FNiagaraEditorBoolTypeUtilities::GetDebugNameForSelectValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraBoolTypeEditorUtilities.cpp, строка 136 · function

```
FName FNiagaraEditorBoolTypeUtilities::GetDebugNameForSelectValue(const FNiagaraTypeDefinition & ValueType,int32 SelectValue) const
```

AST · строки 136–147

```
138 Если (SelectValue == 1)
140   Возвращает *LexToString(true)
142 Если (SelectValue == 0)
144   Возвращает *LexToString(false)
146 Возвращает NAME_None
```

<a id="sym-388717"></a>

## FNiagaraEditorBoolTypeUtilities::CanCreateParameterEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraBoolTypeEditorUtilities.h, строка 14 · function

```
bool FNiagaraEditorBoolTypeUtilities::CanCreateParameterEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 14–14

```
14 Возвращает true
```

<a id="sym-388718"></a>

## FNiagaraEditorBoolTypeUtilities::CreateParameterEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraBoolTypeEditorUtilities.h, строка 15 · prototype

```
TSharedPtr<SNiagaraParameterEditor> FNiagaraEditorBoolTypeUtilities::CreateParameterEditor(const FNiagaraTypeDefinition & ParameterType,EUnit DisplayUnit,const FNiagaraInputParameterCustomization & WidgetCustomization) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388709)

<a id="sym-388719"></a>

## FNiagaraEditorBoolTypeUtilities::CanHandlePinDefaults

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraBoolTypeEditorUtilities.h, строка 16 · prototype

```
bool FNiagaraEditorBoolTypeUtilities::CanHandlePinDefaults() const
```

[Разбор связанной реализации](symbols-0389.md#sym-388710)

<a id="sym-388720"></a>

## FNiagaraEditorBoolTypeUtilities::GetPinDefaultStringFromValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraBoolTypeEditorUtilities.h, строка 17 · prototype

```
FString FNiagaraEditorBoolTypeUtilities::GetPinDefaultStringFromValue(const FNiagaraVariable & AllocatedVariable) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388711)

<a id="sym-388721"></a>

## FNiagaraEditorBoolTypeUtilities::SetValueFromPinDefaultString

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraBoolTypeEditorUtilities.h, строка 18 · prototype

```
bool FNiagaraEditorBoolTypeUtilities::SetValueFromPinDefaultString(const FString & StringValue,FNiagaraVariable & Variable) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388712)

<a id="sym-388722"></a>

## FNiagaraEditorBoolTypeUtilities::SupportsClipboardPortableValues

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraBoolTypeEditorUtilities.h, строка 19 · function

```
bool FNiagaraEditorBoolTypeUtilities::SupportsClipboardPortableValues() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 19–19

```
19 Возвращает true
```

<a id="sym-388723"></a>

## FNiagaraEditorBoolTypeUtilities::TryUpdateClipboardPortableValueFromTypedValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraBoolTypeEditorUtilities.h, строка 20 · prototype

```
bool FNiagaraEditorBoolTypeUtilities::TryUpdateClipboardPortableValueFromTypedValue(const FNiagaraTypeDefinition & InSourceType,const FNiagaraVariant & InSourceValue,FNiagaraClipboardPortableValue & InTargetClipboardPortableValue) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388713)

<a id="sym-388724"></a>

## FNiagaraEditorBoolTypeUtilities::TryUpdateTypedValueFromClipboardPortableValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraBoolTypeEditorUtilities.h, строка 21 · prototype

```
bool FNiagaraEditorBoolTypeUtilities::TryUpdateTypedValueFromClipboardPortableValue(const FNiagaraClipboardPortableValue & InSourceClipboardPortableValue,const FNiagaraTypeDefinition & InTargetType,FNiagaraVariant & InTargetValue) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388714)

<a id="sym-388725"></a>

## FNiagaraEditorBoolTypeUtilities::CanBeSelectValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraBoolTypeEditorUtilities.h, строка 22 · function

```
bool FNiagaraEditorBoolTypeUtilities::CanBeSelectValue() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–22

```
22 Возвращает true
```

<a id="sym-388726"></a>

## FNiagaraEditorBoolTypeUtilities::VariableToSelectNumericValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraBoolTypeEditorUtilities.h, строка 23 · prototype

```
int32 FNiagaraEditorBoolTypeUtilities::VariableToSelectNumericValue(const FNiagaraVariable & InVariableValue) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388715)

<a id="sym-388727"></a>

## FNiagaraEditorBoolTypeUtilities::GetDebugNameForSelectValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraBoolTypeEditorUtilities.h, строка 24 · prototype

```
FName FNiagaraEditorBoolTypeUtilities::GetDebugNameForSelectValue(const FNiagaraTypeDefinition & ValueType,int32 SelectValue) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388716)

<a id="sym-388728"></a>

## NiagaraCascadeDistributionUtilities::RichCurveInterpModeFromLegacyInterpMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraCascadeDistributionExternalObjectUtilities.cpp, строка 13 · function

```
ERichCurveInterpMode NiagaraCascadeDistributionUtilities::RichCurveInterpModeFromLegacyInterpMode(EInterpCurveMode LegacyInterpMode)
```

AST · строки 13–29

```
15 Выбор ветви — switch (LegacyInterpMode)
17   Ветка CIM_Constant
18     Возвращает ERichCurveInterpMode::RCIM_Constant
19   Ветка CIM_Linear
20     Возвращает ERichCurveInterpMode::RCIM_Linear
21   Ветка CIM_CurveAuto
22   Ветка CIM_CurveUser
23   Ветка CIM_CurveBreak
24   Ветка CIM_CurveAutoClamped
25     Возвращает ERichCurveInterpMode::RCIM_Cubic
26   Ветка default
27     Возвращает ERichCurveInterpMode::RCIM_None
```

<a id="sym-388729"></a>

## NiagaraCascadeDistributionUtilities::RichCurveTangentModeFromLegacyInterpMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraCascadeDistributionExternalObjectUtilities.cpp, строка 31 · function

```
ERichCurveTangentMode NiagaraCascadeDistributionUtilities::RichCurveTangentModeFromLegacyInterpMode(EInterpCurveMode LegacyInterpMode)
```

AST · строки 31–49

```
33 Выбор ветви — switch (LegacyInterpMode)
35   Ветка CIM_Linear
36   Ветка CIM_Constant
37     Возвращает ERichCurveTangentMode::RCTM_None
38   Ветка CIM_CurveAuto
39     Возвращает ERichCurveTangentMode::RCTM_Auto
40   Ветка CIM_CurveUser
41     Возвращает ERichCurveTangentMode::RCTM_User
42   Ветка CIM_CurveBreak
43     Возвращает ERichCurveTangentMode::RCTM_Break
44   Ветка CIM_CurveAutoClamped
45     Возвращает ERichCurveTangentMode::RCTM_SmartAuto
46   Ветка default
47     Возвращает ERichCurveTangentMode::RCTM_None
```

<a id="sym-388730"></a>

## FNiagaraCascadeDistributionExternalObjectUtilities::TryUpdateClipboardPortableValueFromObject

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraCascadeDistributionExternalObjectUtilities.cpp, строка 52 · function

```
bool FNiagaraCascadeDistributionExternalObjectUtilities::TryUpdateClipboardPortableValueFromObject(const UObject & InExternalObject,FNiagaraClipboardPortableValue & InTargetClipboardPortableValue) const
```

AST · строки 52–100

```
54 Объявляет — auto AddKeyToCurve = [](FRichCurve& TargetCurve, ERichCurveInterpMode InterpMode, ERichCurveTangentMode TangentMode, float Time, float Value, float ArriveTangent, float LeaveTangent) { FKeyHandle KeyHandle = TargetCurve.AddKey(Time, Value); FRichCurveKey& AddedKey = TargetCurve.GetKey(KeyHandle); AddedKey.InterpMode = InterpMode; AddedKey.TangentMode = TangentMode; AddedKey.ArriveTangent = ArriveTangent; AddedKey.LeaveTangent = LeaveTangent; };
64 Объявляет — const UDistributionFloatConstantCurve* FloatCurve = Cast<UDistributionFloatConstantCurve>(&InExternalObject);
65 Если (FloatCurve != nullptr)
67   Объявляет — FNiagaraClipboardCurveCollection CurveCollection;
68   Объявляет — FRichCurve& Curve = CurveCollection.Curves.AddDefaulted_GetRef();
69   Перебор — for (const FInterpCurvePointFloat& CurvePoint : FloatCurve->ConstantCurve.Points)
71     Объявляет — ERichCurveInterpMode InterpMode = NiagaraCascadeDistributionUtilities::RichCurveInterpModeFromLegacyInterpMode(CurvePoint.InterpMode);
72     Объявляет — ERichCurveTangentMode TangentMode = NiagaraCascadeDistributionUtilities::RichCurveTangentModeFromLegacyInterpMode(CurvePoint.InterpMode);
73     Вызывает AddKeyToCurve(Curve, InterpMode, TangentMode, CurvePoint.InVal, CurvePoint.OutVal, CurvePoint.ArriveTangent, CurvePoint.LeaveTangent)
75   Записывает в InTargetClipboardPortableValue значение FNiagaraClipboardPortableValue::CreateFromStructValue(CurveCollection)
76   Возвращает true
78 Иначе
80   Объявляет — const UDistributionVectorConstantCurve* VectorCurve = Cast<UDistributionVectorConstantCurve>(&InExternalObject);
81   Если (VectorCurve != nullptr)
83     Объявляет — FNiagaraClipboardCurveCollection CurveCollection;
84     Объявляет — FRichCurve& XCurve = CurveCollection.Curves.AddDefaulted_GetRef();
85     Объявляет — FRichCurve& YCurve = CurveCollection.Curves.AddDefaulted_GetRef();
86     Объявляет — FRichCurve& ZCurve = CurveCollection.Curves.AddDefaulted_GetRef();
87     Перебор — for (const FInterpCurvePointVector& CurvePoint : VectorCurve->ConstantCurve.Points)
89       Объявляет — ERichCurveInterpMode InterpMode = NiagaraCascadeDistributionUtilities::RichCurveInterpModeFromLegacyInterpMode(CurvePoint.InterpMode);
90       Объявляет — ERichCurveTangentMode TangentMode = NiagaraCascadeDistributionUtilities::RichCurveTangentModeFromLegacyInterpMode(CurvePoint.InterpMode);
91       Вызывает AddKeyToCurve(XCurve, InterpMode, TangentMode, CurvePoint.InVal, CurvePoint.OutVal.X, CurvePoint.ArriveTangent.X, CurvePoint.LeaveTangent.X)
92       Вызывает AddKeyToCurve(YCurve, InterpMode, TangentMode, CurvePoint.InVal, CurvePoint.OutVal.Y, CurvePoint.ArriveTangent.Y, CurvePoint.LeaveTangent.Y)
93       Вызывает AddKeyToCurve(ZCurve, InterpMode, TangentMode, CurvePoint.InVal, CurvePoint.OutVal.Z, CurvePoint.ArriveTangent.Z, CurvePoint.LeaveTangent.Z)
95     Записывает в InTargetClipboardPortableValue значение FNiagaraClipboardPortableValue::CreateFromStructValue(CurveCollection)
96     Возвращает true
99 Возвращает false
```

<a id="sym-388731"></a>

## FNiagaraCascadeDistributionExternalObjectUtilities::TryUpdateClipboardPortableValueFromObject::__anond82e808a0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraCascadeDistributionExternalObjectUtilities.cpp, строка 55 · function

```
FNiagaraCascadeDistributionExternalObjectUtilities::TryUpdateClipboardPortableValueFromObject::__anond82e808a0102(FRichCurve& TargetCurve, ERichCurveInterpMode InterpMode, ERichCurveTangentMode TangentMode, float Time, float Value, float ArriveTangent, float LeaveTangent)
```

Лямбда AST · строки 55–62

```
54 Захват лямбды — []
56 Объявляет — FKeyHandle KeyHandle = TargetCurve.AddKey(Time, Value);
57 Объявляет — FRichCurveKey& AddedKey = TargetCurve.GetKey(KeyHandle);
58 Записывает в AddedKey.InterpMode значение InterpMode
59 Записывает в AddedKey.TangentMode значение TangentMode
60 Записывает в AddedKey.ArriveTangent значение ArriveTangent
61 Записывает в AddedKey.LeaveTangent значение LeaveTangent
```

<a id="sym-388732"></a>

## FNiagaraCascadeDistributionExternalObjectUtilities::SupportsClipboardPortableValues

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraCascadeDistributionExternalObjectUtilities.h, строка 12 · function

```
bool FNiagaraCascadeDistributionExternalObjectUtilities::SupportsClipboardPortableValues() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 12–12

```
12 Возвращает true
```

<a id="sym-388733"></a>

## FNiagaraCascadeDistributionExternalObjectUtilities::TryUpdateClipboardPortableValueFromObject

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraCascadeDistributionExternalObjectUtilities.h, строка 13 · prototype

```
bool FNiagaraCascadeDistributionExternalObjectUtilities::TryUpdateClipboardPortableValueFromObject(const UObject & InExternalObject,FNiagaraClipboardPortableValue & InTargetClipboardPortableValue) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388730)

<a id="sym-388734"></a>

## SNiagaraColorParameterEditor::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraColorTypeEditorUtilities.cpp, строка 20 · function

```
SNiagaraColorParameterEditor::SLATE_BEGIN_ARGS(SNiagaraColorParameterEditor)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-388735"></a>

## SNiagaraColorParameterEditor::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraColorTypeEditorUtilities.cpp, строка 21 · prototype

```
SNiagaraColorParameterEditor::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-388736"></a>

## SNiagaraColorParameterEditor::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraColorTypeEditorUtilities.cpp, строка 23 · function

```
void SNiagaraColorParameterEditor::Construct(const FArguments & InArgs)
```

AST · строки 23–39

```
25 Вызывает SNiagaraParameterEditor::Construct(SNiagaraParameterEditor::FArguments())
27 Операция — ChildSlot [ SNew(SNiagaraColorEditor) .Color(this, &SNiagaraColorParameterEditor::GetColor) .OnColorChanged(this, &SNiagaraColorParameterEditor::SetColor) .OnBeginEditing(this, &SNiagaraColorParameterEditor::BeginEditing) .OnEndEditing(this, &SNiagaraColorParameterEditor::EndEditing) .OnCancelEditing(this, &SNiagaraColorParameterEditor::CancelEditing) .OnColorPickerOpened(this, &SNiagaraColorParameterEditor::ColorPickerOpened) .OnColorPickerClosed(this, &SNiagaraColorParameterEditor::ColorPickerClosed) .MinDesiredColorBlockWidth(SNiagaraParameterEditor::DefaultInputSize) ]
```

<a id="sym-388737"></a>

## SNiagaraColorParameterEditor::UpdateInternalValueFromStruct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraColorTypeEditorUtilities.cpp, строка 41 · function

```
void SNiagaraColorParameterEditor::UpdateInternalValueFromStruct(TSharedRef<FStructOnScope> Struct)
```

AST · строки 41–45

```
43 Вызывает checkf(Struct->GetStruct() == FNiagaraTypeDefinition::GetColorStruct(), TEXT("Struct type not supported."))
44 Записывает в ColorValue значение *((FLinearColor*)Struct->GetStructMemory())
```

<a id="sym-388738"></a>

## SNiagaraColorParameterEditor::UpdateStructFromInternalValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraColorTypeEditorUtilities.cpp, строка 47 · function

```
void SNiagaraColorParameterEditor::UpdateStructFromInternalValue(TSharedRef<FStructOnScope> Struct)
```

AST · строки 47–51

```
49 Вызывает checkf(Struct->GetStruct() == FNiagaraTypeDefinition::GetColorStruct(), TEXT("Struct type not supported."))
50 Записывает в *((FLinearColor*)Struct->GetStructMemory()) значение ColorValue
```

<a id="sym-388739"></a>

## SNiagaraColorParameterEditor::CanChangeContinuously

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraColorTypeEditorUtilities.cpp, строка 53 · function

```
bool SNiagaraColorParameterEditor::CanChangeContinuously() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 53–53

```
53 Возвращает true
```

<a id="sym-388740"></a>

## SNiagaraColorParameterEditor::BeginEditing

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraColorTypeEditorUtilities.cpp, строка 56 · function

```
void SNiagaraColorParameterEditor::BeginEditing()
```

Передаёт управление ExecuteOnBeginValueChange без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает ExecuteOnBeginValueChange()
```

<a id="sym-388741"></a>

## SNiagaraColorParameterEditor::EndEditing

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraColorTypeEditorUtilities.cpp, строка 61 · function

```
void SNiagaraColorParameterEditor::EndEditing()
```

Передаёт управление ExecuteOnEndValueChange без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает ExecuteOnEndValueChange()
```

<a id="sym-388742"></a>

## SNiagaraColorParameterEditor::CancelEditing

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraColorTypeEditorUtilities.cpp, строка 66 · function

```
void SNiagaraColorParameterEditor::CancelEditing(FLinearColor OriginalColor)
```

AST · строки 66–70

```
68 Записывает в ColorValue значение OriginalColor
69 Вызывает ExecuteOnValueChanged()
```

<a id="sym-388743"></a>

## SNiagaraColorParameterEditor::ColorPickerOpened

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraColorTypeEditorUtilities.cpp, строка 72 · function

```
void SNiagaraColorParameterEditor::ColorPickerOpened()
```

Передаёт управление SetIsEditingExclusively с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает SetIsEditingExclusively(true)
```

<a id="sym-388744"></a>

## SNiagaraColorParameterEditor::ColorPickerClosed

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraColorTypeEditorUtilities.cpp, строка 77 · function

```
void SNiagaraColorParameterEditor::ColorPickerClosed()
```

Передаёт управление SetIsEditingExclusively с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает SetIsEditingExclusively(false)
```

<a id="sym-388745"></a>

## SNiagaraColorParameterEditor::GetColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraColorTypeEditorUtilities.cpp, строка 82 · function

```
FLinearColor SNiagaraColorParameterEditor::GetColor() const
```

AST · строки 82–85

```
84 Возвращает ColorValue
```

<a id="sym-388746"></a>

## SNiagaraColorParameterEditor::SetColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraColorTypeEditorUtilities.cpp, строка 87 · function

```
void SNiagaraColorParameterEditor::SetColor(FLinearColor NewColor)
```

AST · строки 87–91

```
89 Записывает в ColorValue значение NewColor
90 Вызывает ExecuteOnValueChanged()
```

<a id="sym-388747"></a>

## FNiagaraEditorColorTypeUtilities::UpdateVariableWithDefaultValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraColorTypeEditorUtilities.cpp, строка 99 · function

```
void FNiagaraEditorColorTypeUtilities::UpdateVariableWithDefaultValue(FNiagaraVariable & Variable) const
```

AST · строки 99–103

```
101 Вызывает checkf(Variable.GetType().GetStruct() == FNiagaraTypeDefinition::GetColorStruct(), TEXT("Struct type not supported."))
102 Вызывает Variable.SetValue<FLinearColor>(FLinearColor(1, 1, 1, 1))
```

<a id="sym-388748"></a>

## FNiagaraEditorColorTypeUtilities::CreateParameterEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraColorTypeEditorUtilities.cpp, строка 105 · function

```
TSharedPtr<SNiagaraParameterEditor> FNiagaraEditorColorTypeUtilities::CreateParameterEditor(const FNiagaraTypeDefinition & ParameterType,EUnit DisplayUnit,const FNiagaraInputParameterCustomization & WidgetCustomization) const
```

Возвращает результат SNew с аргументами SNiagaraColorParameterEditor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает SNew(SNiagaraColorParameterEditor)
```

<a id="sym-388749"></a>

## FNiagaraEditorColorTypeUtilities::CanHandlePinDefaults

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraColorTypeEditorUtilities.cpp, строка 110 · function

```
bool FNiagaraEditorColorTypeUtilities::CanHandlePinDefaults() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 110–113

```
112 Возвращает true
```

<a id="sym-388750"></a>

## FNiagaraEditorColorTypeUtilities::GetPinDefaultStringFromValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraColorTypeEditorUtilities.cpp, строка 115 · function

```
FString FNiagaraEditorColorTypeUtilities::GetPinDefaultStringFromValue(const FNiagaraVariable & AllocatedVariable) const
```

AST · строки 115–119

```
117 Вызывает checkf(AllocatedVariable.IsDataAllocated(), TEXT("Can not generate a default value string for an unallocated variable."))
118 Возвращает AllocatedVariable.GetValue<FLinearColor>().ToString()
```

<a id="sym-388751"></a>

## FNiagaraEditorColorTypeUtilities::SetValueFromPinDefaultString

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraColorTypeEditorUtilities.cpp, строка 121 · function

```
bool FNiagaraEditorColorTypeUtilities::SetValueFromPinDefaultString(const FString & StringValue,FNiagaraVariable & Variable) const
```

AST · строки 121–130

```
123 Объявляет — FLinearColor ColorValue = FLinearColor::Black;
124 Если (ColorValue.InitFromString(StringValue) || !Variable.IsDataAllocated())
126   Вызывает Variable.SetValue<FLinearColor>(ColorValue)
127   Возвращает true
129 Возвращает false
```

<a id="sym-388752"></a>

## FNiagaraEditorColorTypeUtilities::GetSearchTextFromValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraColorTypeEditorUtilities.cpp, строка 132 · function

```
FText FNiagaraEditorColorTypeUtilities::GetSearchTextFromValue(const FNiagaraVariable & AllocatedVariable) const
```

AST · строки 132–135

```
134 Возвращает FText::FromString(GetPinDefaultStringFromValue(AllocatedVariable))
```

<a id="sym-388753"></a>

## FNiagaraEditorColorTypeUtilities::GetStackDisplayText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraColorTypeEditorUtilities.cpp, строка 137 · function

```
FText FNiagaraEditorColorTypeUtilities::GetStackDisplayText(const FNiagaraVariable & Variable) const
```

AST · строки 137–141

```
139 Объявляет — FLinearColor Value = Variable.GetValue<FLinearColor>();
140 Возвращает FText::Format(FText::FromString("({0}, {1}, {2}, {3})"), Value.R, Value.G, Value.B, Value.A)
```

<a id="sym-388754"></a>

## FNiagaraEditorColorTypeUtilities::CanProvideDefaultValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraColorTypeEditorUtilities.h, строка 14 · function

```
bool FNiagaraEditorColorTypeUtilities::CanProvideDefaultValue() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 14–14

```
14 Возвращает true
```

<a id="sym-388755"></a>

## FNiagaraEditorColorTypeUtilities::UpdateVariableWithDefaultValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraColorTypeEditorUtilities.h, строка 15 · prototype

```
void FNiagaraEditorColorTypeUtilities::UpdateVariableWithDefaultValue(FNiagaraVariable & Variable) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388747)

<a id="sym-388756"></a>

## FNiagaraEditorColorTypeUtilities::CanCreateParameterEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraColorTypeEditorUtilities.h, строка 16 · function

```
bool FNiagaraEditorColorTypeUtilities::CanCreateParameterEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 16–16

```
16 Возвращает true
```

<a id="sym-388757"></a>

## FNiagaraEditorColorTypeUtilities::CreateParameterEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraColorTypeEditorUtilities.h, строка 17 · prototype

```
TSharedPtr<SNiagaraParameterEditor> FNiagaraEditorColorTypeUtilities::CreateParameterEditor(const FNiagaraTypeDefinition & ParameterType,EUnit DisplayUnit,const FNiagaraInputParameterCustomization & WidgetCustomization) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388748)

<a id="sym-388758"></a>

## FNiagaraEditorColorTypeUtilities::CanHandlePinDefaults

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraColorTypeEditorUtilities.h, строка 18 · prototype

```
bool FNiagaraEditorColorTypeUtilities::CanHandlePinDefaults() const
```

[Разбор связанной реализации](symbols-0389.md#sym-388749)

<a id="sym-388759"></a>

## FNiagaraEditorColorTypeUtilities::GetPinDefaultStringFromValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraColorTypeEditorUtilities.h, строка 19 · prototype

```
FString FNiagaraEditorColorTypeUtilities::GetPinDefaultStringFromValue(const FNiagaraVariable & AllocatedVariable) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388750)

<a id="sym-388760"></a>

## FNiagaraEditorColorTypeUtilities::SetValueFromPinDefaultString

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraColorTypeEditorUtilities.h, строка 20 · prototype

```
bool FNiagaraEditorColorTypeUtilities::SetValueFromPinDefaultString(const FString & StringValue,FNiagaraVariable & Variable) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388751)

<a id="sym-388761"></a>

## FNiagaraEditorColorTypeUtilities::GetSearchTextFromValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraColorTypeEditorUtilities.h, строка 21 · prototype

```
FText FNiagaraEditorColorTypeUtilities::GetSearchTextFromValue(const FNiagaraVariable & AllocatedVariable) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388752)

<a id="sym-388762"></a>

## FNiagaraEditorColorTypeUtilities::GetStackDisplayText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraColorTypeEditorUtilities.h, строка 22 · prototype

```
FText FNiagaraEditorColorTypeUtilities::GetStackDisplayText(const FNiagaraVariable & Variable) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388753)

<a id="sym-388763"></a>

## FNiagaraDataInterfaceCurveTypeEditorUtilitiesBase::CanCreateDataInterfaceEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraDataInterfaceCurveTypeEditorUtilities.cpp, строка 28 · function

```
bool FNiagaraDataInterfaceCurveTypeEditorUtilitiesBase::CanCreateDataInterfaceEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–31

```
30 Возвращает true
```

<a id="sym-388764"></a>

## FNiagaraDataInterfaceCurveTypeEditorUtilitiesBase::CreateDataInterfaceEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraDataInterfaceCurveTypeEditorUtilities.cpp, строка 33 · function

```
TSharedPtr<SWidget> FNiagaraDataInterfaceCurveTypeEditorUtilitiesBase::CreateDataInterfaceEditor(UObject * DataInterface,FNotifyValueChanged DataInterfaceChangedHandler) const
```

AST · строки 33–50

```
35 Объявляет — UNiagaraDataInterfaceCurveBase* CurveDataInterface = Cast<UNiagaraDataInterfaceCurveBase>(DataInterface);
36 Если (CurveDataInterface != nullptr)
38   Возвращает SNew(SComboButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ForegroundColor(FSlateColor::UseForeground()) .OnGetMenuContent_Raw(const_cast<FNiagaraDataInterfaceCurveTypeEditorUtilitiesBase*>(this), &FNiagaraDataInterfaceCurveTypeEditorUtilitiesBase::GetImportMenuContent, MakeWeakObjectPtr(CurveDataInterface), DataInterfaceChangedHandler) .ButtonContent() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "SmallText") .Text(LOCTEXT("Import", "Import")) ]
49 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-388765"></a>

## FNiagaraDataInterfaceCurveTypeEditorUtilitiesBase::GetImportMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraDataInterfaceCurveTypeEditorUtilities.cpp, строка 52 · function

```
TSharedRef<SWidget> FNiagaraDataInterfaceCurveTypeEditorUtilitiesBase::GetImportMenuContent(TWeakObjectPtr<UNiagaraDataInterfaceCurveBase> CurveDataInterface,FNotifyValueChanged DataInterfaceChangedHandler)
```

AST · строки 52–70

```
54 Объявляет — FAssetPickerConfig AssetPickerConfig;
56 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateRaw(this, &FNiagaraDataInterfaceCurveTypeEditorUtilitiesBase::CurveAssetSelected, CurveDataInterface, DataInterfaceChangedHandler)
57 Записывает в AssetPickerConfig.bAllowNullSelection значение false
58 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
59 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(GetSupportedAssetClassName())
62 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
64 Возвращает SNew(SBox) .WidthOverride(300.0f) .HeightOverride(300.f) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ]
```

<a id="sym-388766"></a>

## FNiagaraDataInterfaceCurveTypeEditorUtilitiesBase::CurveAssetSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraDataInterfaceCurveTypeEditorUtilities.cpp, строка 72 · function

```
void FNiagaraDataInterfaceCurveTypeEditorUtilitiesBase::CurveAssetSelected(const FAssetData & AssetData,TWeakObjectPtr<UNiagaraDataInterfaceCurveBase> CurveDataInterfacePtr,FNotifyValueChanged DataInterfaceChangedHandler)
```

AST · строки 72–85

```
74 Вызывает FSlateApplication::Get().DismissAllMenus()
75 Объявляет — UObject* CurveAsset = AssetData.GetAsset();
76 Если (CurveAsset != nullptr)
78   Объявляет — UNiagaraDataInterfaceCurveBase* CurveDataInterface = CurveDataInterfacePtr.Get();
79   Если (CurveDataInterface != nullptr)
81     Вызывает ImportSelectedAsset(CurveAsset, CurveDataInterface)
82     Вызывает DataInterfaceChangedHandler.ExecuteIfBound()
```

<a id="sym-388767"></a>

## FNiagaraDataInterfaceCurveTypeEditorUtilitiesBase::TryUpdateClipboardPortableValueFromTypedValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraDataInterfaceCurveTypeEditorUtilities.cpp, строка 87 · function

```
bool FNiagaraDataInterfaceCurveTypeEditorUtilitiesBase::TryUpdateClipboardPortableValueFromTypedValue(const FNiagaraTypeDefinition & InSourceType,const FNiagaraVariant & InSourceValue,FNiagaraClipboardPortableValue & InTargetClipboardPortableValue) const
```

AST · строки 87–105

```
89 Если (InSourceType.GetClass()->IsChildOf(UNiagaraDataInterfaceCurveBase::StaticClass()) && InSourceValue.GetDataInterface() != nullptr && InSourceValue.GetDataInterface()->IsA<UNiagaraDataInterfaceCurveBase>())
93   Объявляет — UNiagaraDataInterfaceCurveBase* CurveDataInterface = CastChecked<UNiagaraDataInterfaceCurveBase>(InSourceValue.GetDataInterface());
94   Объявляет — FNiagaraClipboardCurveCollection CurveCollection;
95   Объявляет — TArray<UNiagaraDataInterfaceCurveBase::FCurveData> CurveData;
96   Вызывает CurveDataInterface->GetCurveData(CurveData)
97   Перебор — for (const UNiagaraDataInterfaceCurveBase::FCurveData& CurveDataItem : CurveData)
99     Вызывает CurveCollection.Curves.Add(*CurveDataItem.Curve)
101   Записывает в InTargetClipboardPortableValue значение FNiagaraClipboardPortableValue::CreateFromStructValue(CurveCollection)
102   Возвращает true
104 Возвращает false
```

<a id="sym-388768"></a>

## FNiagaraDataInterfaceCurveTypeEditorUtilitiesBase::CanUpdateTypedValueFromClipboardPortableValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraDataInterfaceCurveTypeEditorUtilities.cpp, строка 107 · function

```
bool FNiagaraDataInterfaceCurveTypeEditorUtilitiesBase::CanUpdateTypedValueFromClipboardPortableValue(const FNiagaraClipboardPortableValue & InSourceClipboardPortableValue,const FNiagaraTypeDefinition & InTargetType) const
```

AST · строки 107–111

```
109 Объявляет — FNiagaraClipboardCurveCollection CurveCollection;
110 Возвращает InSourceClipboardPortableValue.TryUpdateStructValue(CurveCollection)
```

<a id="sym-388769"></a>

## FNiagaraDataInterfaceCurveTypeEditorUtilitiesBase::TryUpdateTypedValueFromClipboardPortableValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraDataInterfaceCurveTypeEditorUtilities.cpp, строка 113 · function

```
bool FNiagaraDataInterfaceCurveTypeEditorUtilitiesBase::TryUpdateTypedValueFromClipboardPortableValue(const FNiagaraClipboardPortableValue & InSourceClipboardPortableValue,const FNiagaraTypeDefinition & InTargetType,FNiagaraVariant & InTargetValue) const
```

AST · строки 113–135

```
115 Если (InTargetType.GetClass()->IsChildOf(UNiagaraDataInterfaceCurveBase::StaticClass()))
117   Объявляет — FNiagaraClipboardCurveCollection CurveCollection;
118   Если (InSourceClipboardPortableValue.TryUpdateStructValue(CurveCollection))
120     Объявляет — UNiagaraDataInterfaceCurveBase* CurveDataInterface = NewObject<UNiagaraDataInterfaceCurveBase>(GetTransientPackage(), InTargetType.GetClass());
121     Объявляет — TArray<UNiagaraDataInterfaceCurveBase::FCurveData> CurveData;
122     Вызывает CurveDataInterface->GetCurveData(CurveData)
123     Если (CurveData.Num() == CurveCollection.Curves.Num())
125       Цикл — for (int32 CurveIndex = 0; CurveIndex < CurveData.Num(); CurveIndex++)
127         Записывает в *CurveData[CurveIndex].Curve значение CurveCollection.Curves[CurveIndex]
129       Вызывает InTargetValue.SetDataInterface(CurveDataInterface)
130       Возвращает true
134 Возвращает false
```

<a id="sym-388770"></a>

## FNiagaraDataInterfaceCurveTypeEditorUtilities::GetSupportedAssetClassName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraDataInterfaceCurveTypeEditorUtilities.cpp, строка 137 · function

```
FTopLevelAssetPath FNiagaraDataInterfaceCurveTypeEditorUtilities::GetSupportedAssetClassName() const
```

AST · строки 137–140

```
139 Возвращает UCurveFloat::StaticClass()->GetClassPathName()
```

<a id="sym-388771"></a>

## FNiagaraDataInterfaceCurveTypeEditorUtilities::ImportSelectedAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraDataInterfaceCurveTypeEditorUtilities.cpp, строка 142 · function

```
void FNiagaraDataInterfaceCurveTypeEditorUtilities::ImportSelectedAsset(UObject * SelectedAsset,UNiagaraDataInterfaceCurveBase * CurveDataInterface) const
```

AST · строки 142–152

```
144 Объявляет — UCurveFloat* FloatCurveAsset = Cast<UCurveFloat>(SelectedAsset);
145 Объявляет — UNiagaraDataInterfaceCurve* FloatCurveDataInterface = Cast<UNiagaraDataInterfaceCurve>(CurveDataInterface);
146 Если (FloatCurveAsset != nullptr && FloatCurveDataInterface != nullptr)
148   Объявляет — FScopedTransaction ImportTransaction(LOCTEXT("ImportFloatCurvesTransaction", "Import float curve"));
149   Вызывает FloatCurveDataInterface->Modify()
150   Записывает в FloatCurveDataInterface->Curve значение FloatCurveAsset->FloatCurve
```

<a id="sym-388772"></a>

## FNiagaraDataInterfaceVectorCurveTypeEditorUtilities::GetSupportedAssetClassName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraDataInterfaceCurveTypeEditorUtilities.cpp, строка 154 · function

```
FTopLevelAssetPath FNiagaraDataInterfaceVectorCurveTypeEditorUtilities::GetSupportedAssetClassName() const
```

AST · строки 154–157

```
156 Возвращает UCurveVector::StaticClass()->GetClassPathName()
```

<a id="sym-388773"></a>

## FNiagaraDataInterfaceVectorCurveTypeEditorUtilities::ImportSelectedAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraDataInterfaceCurveTypeEditorUtilities.cpp, строка 159 · function

```
void FNiagaraDataInterfaceVectorCurveTypeEditorUtilities::ImportSelectedAsset(UObject * SelectedAsset,UNiagaraDataInterfaceCurveBase * CurveDataInterface) const
```

AST · строки 159–171

```
161 Объявляет — UCurveVector* VectorCurveAsset = Cast<UCurveVector>(SelectedAsset);
162 Объявляет — UNiagaraDataInterfaceVectorCurve* VectorCurveDataInterface = Cast<UNiagaraDataInterfaceVectorCurve>(CurveDataInterface);
163 Если (VectorCurveAsset != nullptr && VectorCurveDataInterface != nullptr)
165   Объявляет — FScopedTransaction ImportTransaction(LOCTEXT("ImportColorVectorTransaction", "Import vector curves"));
166   Вызывает VectorCurveDataInterface->Modify()
167   Записывает в VectorCurveDataInterface->XCurve значение VectorCurveAsset->FloatCurves[0]
168   Записывает в VectorCurveDataInterface->YCurve значение VectorCurveAsset->FloatCurves[1]
169   Записывает в VectorCurveDataInterface->ZCurve значение VectorCurveAsset->FloatCurves[2]
```

<a id="sym-388774"></a>

## FNiagaraDataInterfaceColorCurveTypeEditorUtilities::GetSupportedAssetClassName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraDataInterfaceCurveTypeEditorUtilities.cpp, строка 173 · function

```
FTopLevelAssetPath FNiagaraDataInterfaceColorCurveTypeEditorUtilities::GetSupportedAssetClassName() const
```

AST · строки 173–176

```
175 Возвращает UCurveLinearColor::StaticClass()->GetClassPathName()
```

<a id="sym-388775"></a>

## FNiagaraDataInterfaceColorCurveTypeEditorUtilities::ImportSelectedAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraDataInterfaceCurveTypeEditorUtilities.cpp, строка 178 · function

```
void FNiagaraDataInterfaceColorCurveTypeEditorUtilities::ImportSelectedAsset(UObject * SelectedAsset,UNiagaraDataInterfaceCurveBase * CurveDataInterface) const
```

AST · строки 178–191

```
180 Объявляет — UCurveLinearColor* ColorCurveAsset = Cast<UCurveLinearColor>(SelectedAsset);
181 Объявляет — UNiagaraDataInterfaceColorCurve* ColorCurveDataInterface = Cast<UNiagaraDataInterfaceColorCurve>(CurveDataInterface);
182 Если (ColorCurveAsset != nullptr && ColorCurveDataInterface != nullptr)
184   Объявляет — FScopedTransaction ImportTransaction(LOCTEXT("ImportColorCurvesTransaction", "Import color curves"));
185   Вызывает ColorCurveDataInterface->Modify()
186   Записывает в ColorCurveDataInterface->RedCurve значение ColorCurveAsset->FloatCurves[0]
187   Записывает в ColorCurveDataInterface->BlueCurve значение ColorCurveAsset->FloatCurves[1]
188   Записывает в ColorCurveDataInterface->GreenCurve значение ColorCurveAsset->FloatCurves[2]
189   Записывает в ColorCurveDataInterface->AlphaCurve значение ColorCurveAsset->FloatCurves[3]
```

<a id="sym-388776"></a>

## FNiagaraDataInterfaceCurveTypeEditorUtilitiesBase::CanCreateDataInterfaceEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraDataInterfaceCurveTypeEditorUtilities.h, строка 15 · prototype

```
bool FNiagaraDataInterfaceCurveTypeEditorUtilitiesBase::CanCreateDataInterfaceEditor() const
```

[Разбор связанной реализации](symbols-0389.md#sym-388763)

Комментарий исходника

```
~ FNiagaraEditorTypeUtilities interface.
```

<a id="sym-388777"></a>

## FNiagaraDataInterfaceCurveTypeEditorUtilitiesBase::CreateDataInterfaceEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraDataInterfaceCurveTypeEditorUtilities.h, строка 16 · prototype

```
TSharedPtr<SWidget> FNiagaraDataInterfaceCurveTypeEditorUtilitiesBase::CreateDataInterfaceEditor(UObject * DataInterface,FNotifyValueChanged DataInterfaceChangedHandler) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388764)

<a id="sym-388778"></a>

## FNiagaraDataInterfaceCurveTypeEditorUtilitiesBase::SupportsClipboardPortableValues

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraDataInterfaceCurveTypeEditorUtilities.h, строка 18 · function

```
bool FNiagaraDataInterfaceCurveTypeEditorUtilitiesBase::SupportsClipboardPortableValues() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 18–18

```
18 Возвращает true
```

<a id="sym-388779"></a>

## FNiagaraDataInterfaceCurveTypeEditorUtilitiesBase::TryUpdateClipboardPortableValueFromTypedValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraDataInterfaceCurveTypeEditorUtilities.h, строка 19 · prototype

```
bool FNiagaraDataInterfaceCurveTypeEditorUtilitiesBase::TryUpdateClipboardPortableValueFromTypedValue(const FNiagaraTypeDefinition & InSourceType,const FNiagaraVariant & InSourceValue,FNiagaraClipboardPortableValue & InTargetClipboardPortableValue) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388767)

<a id="sym-388780"></a>

## FNiagaraDataInterfaceCurveTypeEditorUtilitiesBase::CanUpdateTypedValueFromClipboardPortableValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraDataInterfaceCurveTypeEditorUtilities.h, строка 20 · prototype

```
bool FNiagaraDataInterfaceCurveTypeEditorUtilitiesBase::CanUpdateTypedValueFromClipboardPortableValue(const FNiagaraClipboardPortableValue & InSourceClipboardPortableValue,const FNiagaraTypeDefinition & InTargetType) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388768)

<a id="sym-388781"></a>

## FNiagaraDataInterfaceCurveTypeEditorUtilitiesBase::TryUpdateTypedValueFromClipboardPortableValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraDataInterfaceCurveTypeEditorUtilities.h, строка 21 · prototype

```
bool FNiagaraDataInterfaceCurveTypeEditorUtilitiesBase::TryUpdateTypedValueFromClipboardPortableValue(const FNiagaraClipboardPortableValue & InSourceClipboardPortableValue,const FNiagaraTypeDefinition & InTargetType,FNiagaraVariant & InTargetValue) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388769)

<a id="sym-388782"></a>

## FNiagaraDataInterfaceCurveTypeEditorUtilitiesBase::GetSupportedAssetClassName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraDataInterfaceCurveTypeEditorUtilities.h, строка 25 · prototype

```
FTopLevelAssetPath FNiagaraDataInterfaceCurveTypeEditorUtilitiesBase::GetSupportedAssetClassName() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-388783"></a>

## FNiagaraDataInterfaceCurveTypeEditorUtilitiesBase::ImportSelectedAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraDataInterfaceCurveTypeEditorUtilities.h, строка 28 · prototype

```
void FNiagaraDataInterfaceCurveTypeEditorUtilitiesBase::ImportSelectedAsset(UObject * SelectedAsset,UNiagaraDataInterfaceCurveBase * CurveDataInterface) const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-388784"></a>

## FNiagaraDataInterfaceCurveTypeEditorUtilitiesBase::GetImportMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraDataInterfaceCurveTypeEditorUtilities.h, строка 32 · prototype

```
TSharedRef<SWidget> FNiagaraDataInterfaceCurveTypeEditorUtilitiesBase::GetImportMenuContent(TWeakObjectPtr<UNiagaraDataInterfaceCurveBase> CurveDataInterface,FNotifyValueChanged DataInterfaceChangedHandler)
```

[Разбор связанной реализации](symbols-0389.md#sym-388765)

Комментарий исходника

```
Gets the content for the import drop down menu.
```

<a id="sym-388785"></a>

## FNiagaraDataInterfaceCurveTypeEditorUtilitiesBase::CurveAssetSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraDataInterfaceCurveTypeEditorUtilities.h, строка 35 · prototype

```
void FNiagaraDataInterfaceCurveTypeEditorUtilitiesBase::CurveAssetSelected(const FAssetData & AssetData,TWeakObjectPtr<UNiagaraDataInterfaceCurveBase> CurveDataInterface,FNotifyValueChanged DataInterfaceChangedHandler)
```

[Разбор связанной реализации](symbols-0389.md#sym-388766)

Комментарий исходника

```
Handles an asset being selected in the import menu.
```

<a id="sym-388786"></a>

## FNiagaraDataInterfaceCurveTypeEditorUtilities::GetSupportedAssetClassName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraDataInterfaceCurveTypeEditorUtilities.h, строка 44 · prototype

```
FTopLevelAssetPath FNiagaraDataInterfaceCurveTypeEditorUtilities::GetSupportedAssetClassName() const
```

[Разбор связанной реализации](symbols-0389.md#sym-388770)

Комментарий исходника

```
~ FNiagaraDataInterfaceCurveTypeEditorUtilitiesBase interface
```

<a id="sym-388787"></a>

## FNiagaraDataInterfaceCurveTypeEditorUtilities::ImportSelectedAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraDataInterfaceCurveTypeEditorUtilities.h, строка 45 · prototype

```
void FNiagaraDataInterfaceCurveTypeEditorUtilities::ImportSelectedAsset(UObject * SelectedAsset,UNiagaraDataInterfaceCurveBase * CurveDataInterface) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388771)

<a id="sym-388788"></a>

## FNiagaraDataInterfaceVectorCurveTypeEditorUtilities::GetSupportedAssetClassName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraDataInterfaceCurveTypeEditorUtilities.h, строка 54 · prototype

```
FTopLevelAssetPath FNiagaraDataInterfaceVectorCurveTypeEditorUtilities::GetSupportedAssetClassName() const
```

[Разбор связанной реализации](symbols-0389.md#sym-388772)

Комментарий исходника

```
~ FNiagaraDataInterfaceCurveTypeEditorUtilitiesBase interface
```

<a id="sym-388789"></a>

## FNiagaraDataInterfaceVectorCurveTypeEditorUtilities::ImportSelectedAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraDataInterfaceCurveTypeEditorUtilities.h, строка 55 · prototype

```
void FNiagaraDataInterfaceVectorCurveTypeEditorUtilities::ImportSelectedAsset(UObject * SelectedAsset,UNiagaraDataInterfaceCurveBase * CurveDataInterface) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388773)

<a id="sym-388790"></a>

## FNiagaraDataInterfaceColorCurveTypeEditorUtilities::GetSupportedAssetClassName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraDataInterfaceCurveTypeEditorUtilities.h, строка 64 · prototype

```
FTopLevelAssetPath FNiagaraDataInterfaceColorCurveTypeEditorUtilities::GetSupportedAssetClassName() const
```

[Разбор связанной реализации](symbols-0389.md#sym-388774)

Комментарий исходника

```
~ FNiagaraDataInterfaceCurveTypeEditorUtilitiesBase interface
```

<a id="sym-388791"></a>

## FNiagaraDataInterfaceColorCurveTypeEditorUtilities::ImportSelectedAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraDataInterfaceCurveTypeEditorUtilities.h, строка 65 · prototype

```
void FNiagaraDataInterfaceColorCurveTypeEditorUtilities::ImportSelectedAsset(UObject * SelectedAsset,UNiagaraDataInterfaceCurveBase * CurveDataInterface) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388775)

<a id="sym-388792"></a>

## FNiagaraDistributionPropertyEditorUtilities::SupportsClipboardPortableValues

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraDistributionPropertyEditorUtilities.cpp, строка 10 · function

```
bool FNiagaraDistributionPropertyEditorUtilities::SupportsClipboardPortableValues() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 10–13

```
12 Возвращает true
```

<a id="sym-388793"></a>

## FNiagaraDistributionPropertyEditorUtilities::TryUpdateClipboardPortableValueFromProperty

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraDistributionPropertyEditorUtilities.cpp, строка 15 · function

```
bool FNiagaraDistributionPropertyEditorUtilities::TryUpdateClipboardPortableValueFromProperty(const IPropertyHandle & InPropertyHandle,FNiagaraClipboardPortableValue & InTargetClipboardPortableValue) const
```

AST · строки 15–79

```
17 Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>(InPropertyHandle.GetProperty());
18 Если (StructProperty != nullptr && StructProperty->Struct->IsChildOf(FNiagaraDistributionBase::StaticStruct()))
20   Объявляет — void* ValueData;
21   Если (InPropertyHandle.GetValueData(ValueData) == FPropertyAccess::Success)
23     Объявляет — const FNiagaraDistributionBase* Distribution = (const FNiagaraDistributionBase*)ValueData;
24     Если (Distribution->IsConstant())
26       Выбор ветви — switch (Distribution->ChannelConstantsAndRanges.Num())
28         Ветка 1
30           Объявляет — float FloatValue = Distribution->ChannelConstantsAndRanges[0];
31           Записывает в InTargetClipboardPortableValue.ValueString значение LexToString(FloatValue)
32           Возвращает true
34         Ветка 2
36           Объявляет — UScriptStruct* Vector2Struct = TVariantStructure<FVector2f>::Get();
37           Объявляет — FVector2f Vector2Value(Distribution->ChannelConstantsAndRanges[0], Distribution->ChannelConstantsAndRanges[1]);
38           Записывает в InTargetClipboardPortableValue значение FNiagaraClipboardPortableValue::CreateFromStructValue(*Vector2Struct, (uint8*)&Vector2Value)
39           Возвращает true
41         Ветка 3
43           Объявляет — UScriptStruct* Vector3Struct = TVariantStructure<FVector3f>::Get();
44           Объявляет — FVector3f Vector3Value(Distribution->ChannelConstantsAndRanges[0], Distribution->ChannelConstantsAndRanges[1], Distribution->ChannelConstantsAndRanges[2]);
45           Записывает в InTargetClipboardPortableValue значение FNiagaraClipboardPortableValue::CreateFromStructValue(*Vector3Struct, (uint8*)&Vector3Value)
46           Возвращает true
48         Ветка 4
50           Если (Distribution->DisplayAsColor())
52             Объявляет — UScriptStruct* ColorStruct = TBaseStructure<FLinearColor>::Get();
53             Объявляет — FLinearColor ColorValue(Distribution->ChannelConstantsAndRanges[0], Distribution->ChannelConstantsAndRanges[1], Distribution->ChannelConstantsAndRanges[2], Distribution->ChannelConstantsAndRanges[3]);
54             Записывает в InTargetClipboardPortableValue значение FNiagaraClipboardPortableValue::CreateFromStructValue(*ColorStruct, (uint8*)&ColorValue)
55             Возвращает true
57           Иначе
59             Объявляет — UScriptStruct* Vector4Struct = TVariantStructure<FVector4f>::Get();
60             Объявляет — FVector4f Vector4Value(Distribution->ChannelConstantsAndRanges[0], Distribution->ChannelConstantsAndRanges[1], Distribution->ChannelConstantsAndRanges[2], Distribution->ChannelConstantsAndRanges[3]);
61             Записывает в InTargetClipboardPortableValue значение FNiagaraClipboardPortableValue::CreateFromStructValue(*Vector4Struct, (uint8*)&Vector4Value)
62             Возвращает true
67     Иначе
67       Если (Distribution->IsCurve() || Distribution->IsGradient())
69         Объявляет — UScriptStruct* CurveCollectionStruct = FNiagaraClipboardCurveCollection::StaticStruct();
70         Объявляет — FNiagaraClipboardCurveCollection CurveCollectionValue;
71         Записывает в CurveCollectionValue.Curves значение Distribution->ChannelCurves
72         Записывает в InTargetClipboardPortableValue значение FNiagaraClipboardPortableValue::CreateFromStructValue(*CurveCollectionStruct, (uint8*)&CurveCollectionValue)
73         Возвращает true
78 Возвращает false
```

<a id="sym-388794"></a>

## FNiagaraDistributionPropertyEditorUtilities::TryUpdatePropertyFromClipboardPortableValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraDistributionPropertyEditorUtilities.cpp, строка 81 · function

```
bool FNiagaraDistributionPropertyEditorUtilities::TryUpdatePropertyFromClipboardPortableValue(const FNiagaraClipboardPortableValue & InSourceClipboardPortableValue,IPropertyHandle & InPropertyHandle) const
```

AST · строки 81–194

```
83 Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>(InPropertyHandle.GetProperty());
84 Если (StructProperty != nullptr && StructProperty->Struct->IsChildOf(FNiagaraDistributionBase::StaticStruct()))
86   Объявляет — void* ValueData;
87   Если (InPropertyHandle.GetValueData(ValueData) == FPropertyAccess::Success)
89     Объявляет — FNiagaraDistributionBase* Distribution = (FNiagaraDistributionBase*)ValueData;
90     Объявляет — TOptional<FNiagaraDistributionBase> ParsedDistribution;
92     Объявляет — float FloatValue;
93     Если (LexTryParseString(FloatValue, *InSourceClipboardPortableValue.ValueString))
95       Записывает в ParsedDistribution значение FNiagaraDistributionBase()
96       Записывает в ParsedDistribution->Mode значение ENiagaraDistributionMode::UniformConstant
97       Вызывает ParsedDistribution->ChannelConstantsAndRanges.Add(FloatValue)
100     Если (ParsedDistribution.IsSet() == false && Distribution->GetBaseNumberOfChannels() == 2)
102       Объявляет — UScriptStruct* Vector2Struct = TVariantStructure<FVector2f>::Get();
103       Объявляет — FVector2f Vector2Value;
104       Если (InSourceClipboardPortableValue.TryUpdateStructValue(*Vector2Struct, (uint8*)&Vector2Value))
106         Записывает в ParsedDistribution значение FNiagaraDistributionBase()
107         Записывает в ParsedDistribution->Mode значение ENiagaraDistributionMode::NonUniformConstant
108         Записывает в ParsedDistribution->ChannelConstantsAndRanges значение { Vector2Value.X, Vector2Value.Y }
112     Если (ParsedDistribution.IsSet() == false && Distribution->GetBaseNumberOfChannels() == 3)
114       Объявляет — UScriptStruct* Vector3Struct = TVariantStructure<FVector3f>::Get();
115       Объявляет — FVector3f Vector3Value;
116       Если (InSourceClipboardPortableValue.TryUpdateStructValue(*Vector3Struct, (uint8*)&Vector3Value))
118         Записывает в ParsedDistribution значение FNiagaraDistributionBase()
119         Записывает в ParsedDistribution->Mode значение ENiagaraDistributionMode::NonUniformConstant
120         Записывает в ParsedDistribution->ChannelConstantsAndRanges значение { Vector3Value.X, Vector3Value.Y, Vector3Value.Z }
124     Если (ParsedDistribution.IsSet() == false && Distribution->GetBaseNumberOfChannels() == 4 && Distribution->DisplayAsColor() == false)
126       Объявляет — UScriptStruct* Vector4Struct = TVariantStructure<FVector4f>::Get();
127       Объявляет — FVector4f Vector4Value;
128       Если (InSourceClipboardPortableValue.TryUpdateStructValue(*Vector4Struct, (uint8*)&Vector4Value))
130         Записывает в ParsedDistribution значение FNiagaraDistributionBase()
131         Записывает в ParsedDistribution->Mode значение ENiagaraDistributionMode::NonUniformConstant
132         Записывает в ParsedDistribution->ChannelConstantsAndRanges значение { Vector4Value.X, Vector4Value.Y, Vector4Value.Z, Vector4Value.W }
136     Если (ParsedDistribution.IsSet() == false && Distribution->GetBaseNumberOfChannels() == 4 && Distribution->DisplayAsColor())
138       Объявляет — UScriptStruct* ColorStruct = TBaseStructure<FLinearColor>::Get();
139       Объявляет — FLinearColor ColorValue;
140       Если (InSourceClipboardPortableValue.TryUpdateStructValue(*ColorStruct, (uint8*)&ColorValue))
142         Записывает в ParsedDistribution значение FNiagaraDistributionBase()
143         Записывает в ParsedDistribution->Mode значение ENiagaraDistributionMode::NonUniformConstant
144         Записывает в ParsedDistribution->ChannelConstantsAndRanges значение { ColorValue.R, ColorValue.G, ColorValue.B, ColorValue.A }
148     Если (ParsedDistribution.IsSet() == false)
150       Объявляет — UScriptStruct* CurveCollectionStruct = FNiagaraClipboardCurveCollection::StaticStruct();
151       Объявляет — FNiagaraClipboardCurveCollection CurveCollectionValue;
152       Если (InSourceClipboardPortableValue.TryUpdateStructValue(*CurveCollectionStruct, (uint8*)&CurveCollectionValue))
154         Если (CurveCollectionValue.Curves.Num() == 1 && Distribution->AllowDistributionMode(ENiagaraDistributionMode::UniformCurve, InPropertyHandle.GetProperty()))
156           Записывает в ParsedDistribution значение FNiagaraDistributionBase()
157           Записывает в ParsedDistribution->Mode значение ENiagaraDistributionMode::UniformCurve
158           Записывает в ParsedDistribution->ChannelCurves значение CurveCollectionValue.Curves
160         Иначе
160           Если (CurveCollectionValue.Curves.Num() == Distribution->GetBaseNumberOfChannels() && Distribution->AllowDistributionMode(ENiagaraDistributionMode::NonUniformCurve, InPropertyHandle.GetProperty()))
162             Записывает в ParsedDistribution значение FNiagaraDistributionBase()
163             Записывает в ParsedDistribution->Mode значение ENiagaraDistributionMode::NonUniformCurve
164             Если (Distribution->DisplayAsColor() && Distribution->AllowDistributionMode(ENiagaraDistributionMode::ColorGradient, InPropertyHandle.GetProperty()))
166               Записывает в ParsedDistribution->Mode значение ENiagaraDistributionMode::ColorGradient
168             Записывает в ParsedDistribution->ChannelCurves значение CurveCollectionValue.Curves
173     Если (ParsedDistribution.IsSet())
175       Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("DistributionPropertyEditorUtilities", "SetDistributionTransaction", "Set distribution value."));
177       Объявляет — TArray<UObject*> OuterObjects;
178       Вызывает InPropertyHandle.GetOuterObjects(OuterObjects)
179       Перебор — for (UObject* OuterObject : OuterObjects)
181         Вызывает OuterObject->Modify()
184       Вызывает InPropertyHandle.NotifyPreChange()
185       Записывает в Distribution->Mode значение ParsedDistribution->Mode
186       Записывает в Distribution->ChannelConstantsAndRanges значение ParsedDistribution->ChannelConstantsAndRanges
187       Записывает в Distribution->ChannelCurves значение ParsedDistribution->ChannelCurves
188       Вызывает InPropertyHandle.NotifyPostChange(EPropertyChangeType::ValueSet)
189       Возвращает true
193 Возвращает false
```

<a id="sym-388795"></a>

## FNiagaraDistributionPropertyEditorUtilities::SupportsClipboardPortableValues

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraDistributionPropertyEditorUtilities.h, строка 13 · prototype

```
bool FNiagaraDistributionPropertyEditorUtilities::SupportsClipboardPortableValues() const
```

[Разбор связанной реализации](symbols-0389.md#sym-388792)

<a id="sym-388796"></a>

## FNiagaraDistributionPropertyEditorUtilities::TryUpdateClipboardPortableValueFromProperty

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraDistributionPropertyEditorUtilities.h, строка 14 · prototype

```
bool FNiagaraDistributionPropertyEditorUtilities::TryUpdateClipboardPortableValueFromProperty(const IPropertyHandle & InPropertyHandle,FNiagaraClipboardPortableValue & InTargetClipboardPortableValue) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388793)

<a id="sym-388797"></a>

## FNiagaraDistributionPropertyEditorUtilities::TryUpdatePropertyFromClipboardPortableValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraDistributionPropertyEditorUtilities.h, строка 15 · prototype

```
bool FNiagaraDistributionPropertyEditorUtilities::TryUpdatePropertyFromClipboardPortableValue(const FNiagaraClipboardPortableValue & InSourceClipboardPortableValue,IPropertyHandle & InPropertyHandle) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388794)

<a id="sym-388798"></a>

## SNiagaraEnumParameterEditor::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraEnumTypeEditorUtilities.cpp, строка 21 · function

```
SNiagaraEnumParameterEditor::SLATE_BEGIN_ARGS(SNiagaraEnumParameterEditor)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-388799"></a>

## SNiagaraEnumParameterEditor::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraEnumTypeEditorUtilities.cpp, строка 22 · prototype

```
SNiagaraEnumParameterEditor::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-388800"></a>

## SNiagaraEnumParameterEditor::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraEnumTypeEditorUtilities.cpp, строка 24 · function

```
void SNiagaraEnumParameterEditor::Construct(const FArguments & InArgs,const UEnum * Enum,const FNiagaraInputParameterCustomization & WidgetCustomization)
```

AST · строки 24–96

```
26 Вызывает SNiagaraParameterEditor::Construct(SNiagaraParameterEditor::FArguments() .MinimumDesiredWidth(DefaultInputSize) .MaximumDesiredWidth(3 * DefaultInputSize))
30 Если (WidgetCustomization.WidgetType == ENiagaraInputWidgetType::SegmentedButtons)
32   Объявляет — TSharedRef<SSegmentedControl<int32>> ButtonOptionsPanel = SNew(SSegmentedControl<int32>) .UniformPadding(FMargin(10, 5)) .MaxSegmentsPerLine(WidgetCustomization.MaxSegmentsPerRow) .TextStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.ParameterText") //.Style(FNiagaraEditorStyle::Get(), "NiagaraEditor.Stack.SegmentedControl") .Value(this, &SNiagaraEnumParameterEditor::GetValue) .OnValueChanged(this, &SNiagaraEnumParameterEditor::SegmentedValueChanged);
41   Объявляет — TMap<int32, FWidgetSegmentValueOverride> Overrides;
42   Перебор — for (const FWidgetSegmentValueOverride& WidgetOverride : WidgetCustomization.SegmentValueOverrides)
44     Вызывает Overrides.Add(WidgetOverride.EnumIndexToOverride, WidgetOverride)
46   Цикл — for (int i = 0; i < Enum->NumEnums() - 1; i++)
48     Если (Enum->HasMetaData(TEXT("Hidden"), i))
50       Переходит к следующей итерации — continue;
52     Объявляет — FWidgetSegmentValueOverride* Override = Overrides.Find(i);
53     Объявляет — int32 Value = static_cast<int32>(Enum->GetValueByIndex(i));
54     Объявляет — FText DisplayName = Enum->GetDisplayNameTextByIndex(i);
55     Объявляет — FText TooltipText = Enum->GetToolTipTextByIndex(i);
56     Если (TooltipText.IsEmpty())
58       Записывает в TooltipText значение DisplayName
61     Если (Override && Override->bOverrideDisplayName)
63       Записывает в DisplayName значение Override->DisplayNameOverride
66     Объявляет — SSegmentedControl<int>::FScopedWidgetSlotArguments Slot = ButtonOptionsPanel->AddSlot(Value);
67     Вызывает Slot .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Text(DisplayName) .ToolTip(TooltipText)
73     Если (Override && Override->DisplayIcon)
75       Вызывает ImageBrushes.Add(MakeShared<FSlateImageBrush>(Override->DisplayIcon, FVector2D(16.f, 16.f)))
76       Вызывает Slot.Icon(ImageBrushes.Last().Get())
80   Операция — ChildSlot [ ButtonOptionsPanel ]
85 Иначе
87   Операция — ChildSlot [ SNew(SEnumComboBox, Enum) .CurrentValue(this, &SNiagaraEnumParameterEditor::GetValue) .ContentPadding(FMargin(2, 0)) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) .OnEnumSelectionChanged(SEnumComboBox::FOnEnumSelectionChanged::CreateSP(this, &SNiagaraEnumParameterEditor::ValueChanged)) ]
```

<a id="sym-388801"></a>

## SNiagaraEnumParameterEditor::UpdateInternalValueFromStruct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraEnumTypeEditorUtilities.cpp, строка 98 · function

```
void SNiagaraEnumParameterEditor::UpdateInternalValueFromStruct(TSharedRef<FStructOnScope> Struct)
```

AST · строки 98–102

```
100 Вызывает checkf(Struct->GetStruct() == FNiagaraTypeDefinition::GetIntStruct(), TEXT("Struct type not supported."))
101 Записывает в IntValue значение reinterpret_cast<FNiagaraInt32*>(Struct->GetStructMemory())->Value
```

<a id="sym-388802"></a>

## SNiagaraEnumParameterEditor::UpdateStructFromInternalValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraEnumTypeEditorUtilities.cpp, строка 104 · function

```
void SNiagaraEnumParameterEditor::UpdateStructFromInternalValue(TSharedRef<FStructOnScope> Struct)
```

AST · строки 104–108

```
106 Вызывает checkf(Struct->GetStruct() == FNiagaraTypeDefinition::GetIntStruct(), TEXT("Struct type not supported."))
107 Записывает в reinterpret_cast<FNiagaraInt32*>(Struct->GetStructMemory())->Value значение IntValue
```

<a id="sym-388803"></a>

## SNiagaraEnumParameterEditor::GetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraEnumTypeEditorUtilities.cpp, строка 111 · function

```
int32 SNiagaraEnumParameterEditor::GetValue() const
```

AST · строки 111–114

```
113 Возвращает IntValue
```

<a id="sym-388804"></a>

## SNiagaraEnumParameterEditor::ValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraEnumTypeEditorUtilities.cpp, строка 116 · function

```
void SNiagaraEnumParameterEditor::ValueChanged(int32 Value,ESelectInfo::Type SelectionType)
```

AST · строки 116–120

```
118 Записывает в IntValue значение Value
119 Вызывает ExecuteOnValueChanged()
```

<a id="sym-388805"></a>

## SNiagaraEnumParameterEditor::SegmentedValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraEnumTypeEditorUtilities.cpp, строка 122 · function

```
void SNiagaraEnumParameterEditor::SegmentedValueChanged(int32 NewValue)
```

AST · строки 122–126

```
124 Записывает в IntValue значение NewValue
125 Вызывает ExecuteOnValueChanged()
```

<a id="sym-388806"></a>

## FNiagaraEditorEnumTypeUtilities::CanProvideDefaultValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraEnumTypeEditorUtilities.cpp, строка 132 · function

```
bool FNiagaraEditorEnumTypeUtilities::CanProvideDefaultValue() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 132–135

```
134 Возвращает true
```

<a id="sym-388807"></a>

## FNiagaraEditorEnumTypeUtilities::UpdateVariableWithDefaultValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraEnumTypeEditorUtilities.cpp, строка 137 · function

```
void FNiagaraEditorEnumTypeUtilities::UpdateVariableWithDefaultValue(FNiagaraVariable & Variable) const
```

AST · строки 137–146

```
139 Объявляет — const UEnum* Enum = Variable.GetType().GetEnum();
140 Вызывает checkf(Enum != nullptr, TEXT("Variable is not an enum type."))
142 Объявляет — FNiagaraInt32 EnumIntValue;
143 Записывает в EnumIntValue.Value значение static_cast<int32>(Enum->GetValueByIndex(0))
145 Вызывает Variable.SetValue<FNiagaraInt32>(EnumIntValue)
```

<a id="sym-388808"></a>

## FNiagaraEditorEnumTypeUtilities::CreateParameterEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraEnumTypeEditorUtilities.cpp, строка 148 · function

```
TSharedPtr<SNiagaraParameterEditor> FNiagaraEditorEnumTypeUtilities::CreateParameterEditor(const FNiagaraTypeDefinition & ParameterType,EUnit DisplayUnit,const FNiagaraInputParameterCustomization & WidgetCustomization) const
```

AST · строки 148–151

```
150 Возвращает SNew(SNiagaraEnumParameterEditor, ParameterType.GetEnum(), WidgetCustomization)
```

<a id="sym-388809"></a>

## FNiagaraEditorEnumTypeUtilities::CanHandlePinDefaults

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraEnumTypeEditorUtilities.cpp, строка 153 · function

```
bool FNiagaraEditorEnumTypeUtilities::CanHandlePinDefaults() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 153–156

```
155 Возвращает true
```

<a id="sym-388810"></a>

## FNiagaraEditorEnumTypeUtilities::GetPinDefaultStringFromValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraEnumTypeEditorUtilities.cpp, строка 158 · function

```
FString FNiagaraEditorEnumTypeUtilities::GetPinDefaultStringFromValue(const FNiagaraVariable & AllocatedVariable) const
```

AST · строки 158–177

```
160 Вызывает checkf(AllocatedVariable.IsDataAllocated(), TEXT("Can not generate a default value string for an unallocated variable."))
162 Объявляет — const UEnum* Enum = AllocatedVariable.GetType().GetEnum();
163 Вызывает checkf(Enum != nullptr, TEXT("Variable is not an enum type."))
165 Объявляет — int32 EnumValue = AllocatedVariable.GetValue<int32>();
166 Если (Enum->IsValidEnumValue(EnumValue))
168   Возвращает Enum->GetNameStringByValue(EnumValue)
170 Иначе
172   Объявляет — FString ReplacementForInvalidValue = Enum->GetNameStringByIndex(0);
173   Вызывает UE_LOGF(LogNiagaraEditor, Error, "Error getting default value for enum pin.  Enum value %i is not supported for enum type %ls.  Using value %ls", EnumValue, *AllocatedVariable.GetType().GetName(), *ReplacementForInvalidValue)
175   Возвращает ReplacementForInvalidValue
```

<a id="sym-388811"></a>

## FNiagaraEditorEnumTypeUtilities::SetValueFromPinDefaultString

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraEnumTypeEditorUtilities.cpp, строка 179 · function

```
bool FNiagaraEditorEnumTypeUtilities::SetValueFromPinDefaultString(const FString & StringValue,FNiagaraVariable & Variable) const
```

AST · строки 179–193

```
181 Объявляет — const UEnum* Enum = Variable.GetType().GetEnum();
182 Вызывает checkf(Enum != nullptr, TEXT("Variable is not an enum type."))
184 Объявляет — FNiagaraInt32 EnumValue;
185 Записывает в EnumValue.Value значение static_cast<int32>(Enum->GetValueByNameString(StringValue))
186 Если (EnumValue.Value != INDEX_NONE)
188   Вызывает Variable.AllocateData()
189   Вызывает Variable.SetValue<FNiagaraInt32>(EnumValue)
190   Возвращает true
192 Возвращает false
```

<a id="sym-388812"></a>

## FNiagaraEditorEnumTypeUtilities::CanSetValueFromDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraEnumTypeEditorUtilities.cpp, строка 195 · function

```
bool FNiagaraEditorEnumTypeUtilities::CanSetValueFromDisplayName() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 195–198

```
197 Возвращает true
```

<a id="sym-388813"></a>

## FNiagaraEditorEnumTypeUtilities::SetValueFromDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraEnumTypeEditorUtilities.cpp, строка 200 · function

```
bool FNiagaraEditorEnumTypeUtilities::SetValueFromDisplayName(const FText & TextValue,FNiagaraVariable & Variable) const
```

AST · строки 200–224

```
202 Объявляет — const UEnum* Enum = Variable.GetType().GetEnum();
203 Вызывает checkf(Enum != nullptr, TEXT("Variable is not an enum type."))
205 Объявляет — int32 FoundIndex = INDEX_NONE;
206 Цикл — for (int32 i = 0; i < Enum->NumEnums(); i++)
208   Если (TextValue.CompareTo(Enum->GetDisplayNameTextByIndex(i)) == 0)
210     Записывает в FoundIndex значение i
211     Выходит из ближайшего цикла или switch — break;
215 Если (FoundIndex != INDEX_NONE)
217   Объявляет — FNiagaraInt32 EnumValue;
218   Записывает в EnumValue.Value значение static_cast<int32>(Enum->GetValueByIndex(FoundIndex))
219   Вызывает Variable.AllocateData()
220   Вызывает Variable.SetValue<FNiagaraInt32>(EnumValue)
221   Возвращает true
223 Возвращает false
```

<a id="sym-388814"></a>

## FNiagaraEditorEnumTypeUtilities::GetSearchTextFromValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraEnumTypeEditorUtilities.cpp, строка 226 · function

```
FText FNiagaraEditorEnumTypeUtilities::GetSearchTextFromValue(const FNiagaraVariable & AllocatedVariable) const
```

AST · строки 226–235

```
228 Вызывает checkf(AllocatedVariable.IsDataAllocated(), TEXT("Can not generate search text for an unallocated variable."))
230 Объявляет — const UEnum* Enum = AllocatedVariable.GetType().GetEnum();
231 Вызывает checkf(Enum != nullptr, TEXT("Variable is not an enum type."))
233 Объявляет — const int32 EnumNameIndex = Enum->GetIndexByValue(AllocatedVariable.GetValue<int32>());
234 Возвращает Enum->GetDisplayNameTextByIndex(EnumNameIndex)
```

<a id="sym-388815"></a>

## FNiagaraEditorEnumTypeUtilities::GetStackDisplayText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraEnumTypeEditorUtilities.cpp, строка 237 · function

```
FText FNiagaraEditorEnumTypeUtilities::GetStackDisplayText(const FNiagaraVariable & Variable) const
```

AST · строки 237–240

```
239 Возвращает Variable.GetType().GetEnum()->GetDisplayNameTextByValue(Variable.GetValue<int32>())
```

<a id="sym-388816"></a>

## FNiagaraEditorEnumTypeUtilities::TryUpdateClipboardPortableValueFromTypedValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraEnumTypeEditorUtilities.cpp, строка 242 · function

```
bool FNiagaraEditorEnumTypeUtilities::TryUpdateClipboardPortableValueFromTypedValue(const FNiagaraTypeDefinition & InSourceType,const FNiagaraVariant & InSourceValue,FNiagaraClipboardPortableValue & InTargetClipboardPortableValue) const
```

AST · строки 242–253

```
244 Если (InSourceType.IsEnum() && InSourceValue.GetNumBytes() == FNiagaraTypeDefinition::GetIntDef().GetSize())
246   Объявляет — FNiagaraVariable Temp(InSourceType, NAME_None);
247   Вызывает Temp.SetData(InSourceValue.GetBytes())
248   Объявляет — UEnum* ValueEnum = InSourceType.GetEnum();
249   Записывает в InTargetClipboardPortableValue.ValueString значение ValueEnum->GetNameStringByValue(Temp.GetValue<FNiagaraInt32>().Value)
250   Возвращает true
252 Возвращает false
```

<a id="sym-388817"></a>

## FNiagaraEditorEnumTypeUtilities::TryUpdateTypedValueFromClipboardPortableValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraEnumTypeEditorUtilities.cpp, строка 255 · function

```
bool FNiagaraEditorEnumTypeUtilities::TryUpdateTypedValueFromClipboardPortableValue(const FNiagaraClipboardPortableValue & InSourceClipboardPortableValue,const FNiagaraTypeDefinition & InTargetType,FNiagaraVariant & InTargetValue) const
```

AST · строки 255–271

```
257 Если (InTargetType.IsEnum())
259   Объявляет — int32 EnumValue = (int32)InTargetType.GetEnum()->GetValueByNameString(InSourceClipboardPortableValue.ValueString);
260   Если (EnumValue != INDEX_NONE)
262     Объявляет — FNiagaraInt32 NiagaraIntValue;
263     Записывает в NiagaraIntValue.Value значение EnumValue
264     Объявляет — FNiagaraVariable Temp(InTargetType, NAME_None);
265     Вызывает Temp.SetValue<FNiagaraInt32>(NiagaraIntValue)
266     Вызывает InTargetValue.SetBytes(Temp.GetData(), Temp.GetSizeInBytes())
267     Возвращает true
270 Возвращает false
```

<a id="sym-388818"></a>

## FNiagaraEditorEnumTypeUtilities::VariableToSelectNumericValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraEnumTypeEditorUtilities.cpp, строка 273 · function

```
int32 FNiagaraEditorEnumTypeUtilities::VariableToSelectNumericValue(const FNiagaraVariable & InVariableValue) const
```

AST · строки 273–284

```
275 Если (ensureMsgf(InVariableValue.GetType().IsEnum() && InVariableValue.IsDataAllocated(), TEXT("InVariableValue must be an enum type and must have its data allocated to convert to a select value.")) == false)
278   Возвращает INDEX_NONE
282 Объявляет — UEnum* Enum = InVariableValue.GetType().GetEnum();
283 Возвращает Enum->GetIndexByValue(InVariableValue.GetValue<FNiagaraInt32>().Value)
```

<a id="sym-388819"></a>

## FNiagaraEditorEnumTypeUtilities::GetDebugNameForSelectValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraEnumTypeEditorUtilities.cpp, строка 286 · function

```
FName FNiagaraEditorEnumTypeUtilities::GetDebugNameForSelectValue(const FNiagaraTypeDefinition & ValueType,int32 SelectValue) const
```

AST · строки 286–299

```
288 Объявляет — UEnum* Enum = ValueType.GetEnum();
289 Объявляет — FName Name = Enum->GetNameByIndex(SelectValue);
290 Объявляет — FText DisplayName = Enum->GetDisplayNameTextByIndex(SelectValue);
291 Если (DisplayName.IsEmptyOrWhitespace())
293   Возвращает Name
296 Объявляет — FString NameString = Name.ToString();
297 Объявляет — FString DisplayNameString = DisplayName.ToString();
298 Возвращает NameString.Equals(DisplayNameString) ? Name : *FString::Printf(TEXT("%s (%s)"), *DisplayNameString, *NameString)
```

<a id="sym-388820"></a>

## FNiagaraEditorEnumTypeUtilities::CanProvideDefaultValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraEnumTypeEditorUtilities.h, строка 13 · prototype

```
bool FNiagaraEditorEnumTypeUtilities::CanProvideDefaultValue() const
```

[Разбор связанной реализации](symbols-0389.md#sym-388806)

Комментарий исходника

```
~ INiagaraEditorTypeUtilities interface.
```

<a id="sym-388821"></a>

## FNiagaraEditorEnumTypeUtilities::UpdateVariableWithDefaultValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraEnumTypeEditorUtilities.h, строка 14 · prototype

```
void FNiagaraEditorEnumTypeUtilities::UpdateVariableWithDefaultValue(FNiagaraVariable & Variable) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388807)

<a id="sym-388822"></a>

## FNiagaraEditorEnumTypeUtilities::CanCreateParameterEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraEnumTypeEditorUtilities.h, строка 15 · function

```
bool FNiagaraEditorEnumTypeUtilities::CanCreateParameterEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 15–15

```
15 Возвращает true
```

<a id="sym-388823"></a>

## FNiagaraEditorEnumTypeUtilities::CreateParameterEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraEnumTypeEditorUtilities.h, строка 16 · prototype

```
TSharedPtr<SNiagaraParameterEditor> FNiagaraEditorEnumTypeUtilities::CreateParameterEditor(const FNiagaraTypeDefinition & ParameterType,EUnit DisplayUnit,const FNiagaraInputParameterCustomization & WidgetCustomization) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388808)

<a id="sym-388824"></a>

## FNiagaraEditorEnumTypeUtilities::CanHandlePinDefaults

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraEnumTypeEditorUtilities.h, строка 17 · prototype

```
bool FNiagaraEditorEnumTypeUtilities::CanHandlePinDefaults() const
```

[Разбор связанной реализации](symbols-0389.md#sym-388809)

<a id="sym-388825"></a>

## FNiagaraEditorEnumTypeUtilities::GetPinDefaultStringFromValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraEnumTypeEditorUtilities.h, строка 18 · prototype

```
FString FNiagaraEditorEnumTypeUtilities::GetPinDefaultStringFromValue(const FNiagaraVariable & AllocatedVariable) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388810)

<a id="sym-388826"></a>

## FNiagaraEditorEnumTypeUtilities::SetValueFromPinDefaultString

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraEnumTypeEditorUtilities.h, строка 19 · prototype

```
bool FNiagaraEditorEnumTypeUtilities::SetValueFromPinDefaultString(const FString & StringValue,FNiagaraVariable & Variable) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388811)

<a id="sym-388827"></a>

## FNiagaraEditorEnumTypeUtilities::CanSetValueFromDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraEnumTypeEditorUtilities.h, строка 20 · prototype

```
bool FNiagaraEditorEnumTypeUtilities::CanSetValueFromDisplayName() const
```

[Разбор связанной реализации](symbols-0389.md#sym-388812)

<a id="sym-388828"></a>

## FNiagaraEditorEnumTypeUtilities::SetValueFromDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraEnumTypeEditorUtilities.h, строка 21 · prototype

```
bool FNiagaraEditorEnumTypeUtilities::SetValueFromDisplayName(const FText & TextValue,FNiagaraVariable & Variable) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388813)

<a id="sym-388829"></a>

## FNiagaraEditorEnumTypeUtilities::GetSearchTextFromValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraEnumTypeEditorUtilities.h, строка 22 · prototype

```
FText FNiagaraEditorEnumTypeUtilities::GetSearchTextFromValue(const FNiagaraVariable & AllocatedVariable) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388814)

<a id="sym-388830"></a>

## FNiagaraEditorEnumTypeUtilities::GetStackDisplayText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraEnumTypeEditorUtilities.h, строка 23 · prototype

```
FText FNiagaraEditorEnumTypeUtilities::GetStackDisplayText(const FNiagaraVariable & Variable) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388815)

<a id="sym-388831"></a>

## FNiagaraEditorEnumTypeUtilities::SupportsClipboardPortableValues

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraEnumTypeEditorUtilities.h, строка 24 · function

```
bool FNiagaraEditorEnumTypeUtilities::SupportsClipboardPortableValues() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–24

```
24 Возвращает true
```

<a id="sym-388832"></a>

## FNiagaraEditorEnumTypeUtilities::TryUpdateClipboardPortableValueFromTypedValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraEnumTypeEditorUtilities.h, строка 25 · prototype

```
bool FNiagaraEditorEnumTypeUtilities::TryUpdateClipboardPortableValueFromTypedValue(const FNiagaraTypeDefinition & InSourceType,const FNiagaraVariant & InSourceValue,FNiagaraClipboardPortableValue & InTargetClipboardPortableValue) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388816)

<a id="sym-388833"></a>

## FNiagaraEditorEnumTypeUtilities::TryUpdateTypedValueFromClipboardPortableValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraEnumTypeEditorUtilities.h, строка 26 · prototype

```
bool FNiagaraEditorEnumTypeUtilities::TryUpdateTypedValueFromClipboardPortableValue(const FNiagaraClipboardPortableValue & InSourceClipboardPortableValue,const FNiagaraTypeDefinition & InTargetType,FNiagaraVariant & InTargetValue) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388817)

<a id="sym-388834"></a>

## FNiagaraEditorEnumTypeUtilities::CanBeSelectValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraEnumTypeEditorUtilities.h, строка 27 · function

```
bool FNiagaraEditorEnumTypeUtilities::CanBeSelectValue() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–27

```
27 Возвращает true
```

<a id="sym-388835"></a>

## FNiagaraEditorEnumTypeUtilities::VariableToSelectNumericValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraEnumTypeEditorUtilities.h, строка 28 · prototype

```
int32 FNiagaraEditorEnumTypeUtilities::VariableToSelectNumericValue(const FNiagaraVariable & InVariableValue) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388818)

<a id="sym-388836"></a>

## FNiagaraEditorEnumTypeUtilities::GetDebugNameForSelectValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraEnumTypeEditorUtilities.h, строка 29 · prototype

```
FName FNiagaraEditorEnumTypeUtilities::GetDebugNameForSelectValue(const FNiagaraTypeDefinition & ValueType,int32 SelectValue) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388819)

<a id="sym-388837"></a>

## SNiagaraFloatParameterEditor::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraFloatTypeEditorUtilities.cpp, строка 19 · function

```
void SNiagaraFloatParameterEditor::Construct(const FArguments & InArgs,EUnit DisplayUnit,const FNiagaraInputParameterCustomization & WidgetCustomization)
```

AST · строки 19–172

```
21 Записывает в ValueAttribute значение InArgs._Value
22 Записывает в OnValueChangedEvent значение InArgs._OnValueChanged
23 Записывает в OnBeginValueChangeEvent значение InArgs._OnBeginValueChange
24 Записывает в OnEndValueChangeEvent значение InArgs._OnEndValueChange
25 Вызывает SNiagaraParameterEditor::Construct(SNiagaraParameterEditor::FArguments() .MinimumDesiredWidth(DefaultInputSize) .MaximumDesiredWidth(DefaultInputSize))
29 Объявляет — const UGraphEditorSettings* Settings = GetDefault<UGraphEditorSettings>();
30 Объявляет — const UNiagaraEditorSettings* NiagaraSettings = GetDefault<UNiagaraEditorSettings>();
32 Если (WidgetCustomization.WidgetType == ENiagaraInputWidgetType::Slider)
34   Объявляет — float MinValue = WidgetCustomization.bHasMinValue ? WidgetCustomization.MinValue : 0;
35   Объявляет — float MaxValue = WidgetCustomization.bHasMaxValue ? WidgetCustomization.MaxValue : 1;
36   Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .AutoWidth() [ SNew(SImage) .ColorAndOpacity(UEdGraphSchema_Niagara::GetTypeColor(FNiagaraTypeDefinition::GetFloatDef())) .Image(FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.Module.TypeIconPill")) ] + SHorizontalBox::Slot().AutoWidth() [ SNew(SBox).WidthOverride(100.0f) [ SNew(SSlider) .MinValue(MinValue) .MaxValue(MaxValue) .Value(this, &SNiagaraFloatParameterEditor::GetSliderValue) .OnValueChanged_Lambda([this, WidgetCustomization](float NewVal) { SliderValue = NewVal; FloatValue = NewVal; if (WidgetCustomization.bHasStepWidth && WidgetCustomization.StepWidth != 0) { FloatValue = FMath::RoundToFloat(NewVal / WidgetCustomization.StepWidth) * WidgetCustomization.StepWidth; } ExecuteOnValueChanged(); OnValueChangedEvent.ExecuteIfBound(FloatValue); }) .OnMouseCaptureBegin(this, &SNiagaraFloatParameterEditor::BeginSliderMovement) .OnMouseCaptureEnd(this, &SNiagaraFloatParameterEditor::ExecuteOnEndValueChange) ] ] + SHorizontalBox::Slot().AutoWidth() [ SNew(SBox).WidthOverride(75.0f) [ SNew(SNumericEntryBox<float>) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) .MinValue(MinValue) .MaxValue(MaxValue) .Value(this, &SNiagaraFloatParameterEditor::GetValue) .OnValueChanged(this, &SNiagaraFloatParameterEditor::ValueChanged) .OnValueCommitted(this, &SNiagaraFloatParameterEditor::ValueCommitted) .TypeInterface(GetTypeInterface<float>(DisplayUnit)) .AllowSpin(false) .Delta(WidgetCustomization.bHasStepWidth ? WidgetCustomization.StepWidth : 0) ] ] ]
89 Иначе
89   Если (WidgetCustomization.WidgetType == ENiagaraInputWidgetType::Volume)
91     Операция — ChildSlot [ SNew(SVolumeControl) .Volume(this, &SNiagaraFloatParameterEditor::GetSliderValue) .Muted(this, &SNiagaraFloatParameterEditor::IsMuted) .OnVolumeChanged_Lambda([this](float NewVal) { SliderValue = NewVal; FloatValue = NewVal; ExecuteOnValueChanged(); OnValueChangedEvent.ExecuteIfBound(NewVal); }) .OnMuteChanged_Lambda([this](bool NewVal) { bMuted = NewVal; FloatValue = bMuted ? 0 : SliderValue; ExecuteOnValueChanged(); OnValueChangedEvent.ExecuteIfBound(FloatValue); }) ]
112   Иначе
112     Если (WidgetCustomization.WidgetType == ENiagaraInputWidgetType::NumericDropdown && WidgetCustomization.InputDropdownValues.Num() > 0)
114       Объявляет — TArray<SNiagaraNumericDropDown<float>::FNamedValue> DropDownValues;
115       Перебор — for (const FWidgetNamedInputValue& Value : WidgetCustomization.InputDropdownValues)
117         Вызывает DropDownValues.Add(SNiagaraNumericDropDown<float>::FNamedValue(Value.Value, Value.DisplayName.IsEmpty() ? FText::AsNumber(Value.Value) : Value.DisplayName, Value.Tooltip))
120       Операция — ChildSlot [ SNew(SNiagaraNumericDropDown<float>) .DropDownValues(DropDownValues) .bShowNamedValue(true) .MinDesiredValueWidth(75) .PillType(FNiagaraTypeDefinition::GetFloatDef()) .Value_Lambda([this]() { return FloatValue; }) .OnValueChanged(this, &SNiagaraFloatParameterEditor::ValueChanged) ]
134     Иначе
136       Объявляет — TOptional<float> MinValue;
137       Объявляет — TOptional<float> MaxValue;
138       Если (WidgetCustomization.bHasMinValue)
140         Записывает в MinValue значение WidgetCustomization.MinValue
142       Если (WidgetCustomization.bHasMaxValue)
144         Записывает в MaxValue значение WidgetCustomization.MaxValue
147       Операция — ChildSlot [ SNew(SNumericEntryBox<float>) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) .MinValue(MinValue) .MaxValue(MaxValue) .MinSliderValue(MinValue) .MaxSliderValue(MaxValue) .Value(this, &SNiagaraFloatParameterEditor::GetValue) .OnValueChanged(this, &SNiagaraFloatParameterEditor::ValueChanged) .OnValueCommitted(this, &SNiagaraFloatParameterEditor::ValueCommitted) .OnBeginSliderMovement(this, &SNiagaraFloatParameterEditor::BeginSliderMovement) .OnEndSliderMovement(this, &SNiagaraFloatParameterEditor::EndSliderMovement) .TypeInterface(GetTypeInterface<float>(DisplayUnit)) .AllowSpin(true) .BroadcastValueChangesPerKey(!NiagaraSettings->GetUpdateStackValuesOnCommitOnly() && !WidgetCustomization.bBroadcastValueChangesOnCommitOnly) .LabelPadding(FMargin(3)) .Delta(WidgetCustomization.bHasStepWidth ? WidgetCustomization.StepWidth : 0) .LabelLocation(SNumericEntryBox<float>::ELabelLocation::Inside) .Label() [ SNumericEntryBox<float>::BuildNarrowColorLabel(Settings->FloatPinTypeColor) ] ]
```

<a id="sym-388838"></a>

## SNiagaraFloatParameterEditor::Construct::__anona18023ab0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraFloatTypeEditorUtilities.cpp, строка 57 · function

```
SNiagaraFloatParameterEditor::Construct::__anona18023ab0102(float NewVal)
```

Лямбда AST · строки 57–66

```
56 Захват лямбды — [this, WidgetCustomization]
58 Записывает в SliderValue значение NewVal
59 Записывает в FloatValue значение NewVal
60 Если (WidgetCustomization.bHasStepWidth && WidgetCustomization.StepWidth != 0)
62   Записывает в FloatValue значение FMath::RoundToFloat(NewVal / WidgetCustomization.StepWidth) * WidgetCustomization.StepWidth
64 Вызывает ExecuteOnValueChanged()
65 Вызывает OnValueChangedEvent.ExecuteIfBound(FloatValue)
```

<a id="sym-388839"></a>

## SNiagaraFloatParameterEditor::Construct::__anona18023ab0202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraFloatTypeEditorUtilities.cpp, строка 97 · function

```
SNiagaraFloatParameterEditor::Construct::__anona18023ab0202(float NewVal)
```

Лямбда AST · строки 97–102

```
96 Захват лямбды — [this]
98 Записывает в SliderValue значение NewVal
99 Записывает в FloatValue значение NewVal
100 Вызывает ExecuteOnValueChanged()
101 Вызывает OnValueChangedEvent.ExecuteIfBound(NewVal)
```

<a id="sym-388840"></a>

## SNiagaraFloatParameterEditor::Construct::__anona18023ab0302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraFloatTypeEditorUtilities.cpp, строка 104 · function

```
SNiagaraFloatParameterEditor::Construct::__anona18023ab0302(bool NewVal)
```

Лямбда AST · строки 104–109

```
103 Захват лямбды — [this]
105 Записывает в bMuted значение NewVal
106 Записывает в FloatValue значение bMuted ? 0 : SliderValue
107 Вызывает ExecuteOnValueChanged()
108 Вызывает OnValueChangedEvent.ExecuteIfBound(FloatValue)
```

<a id="sym-388841"></a>

## SNiagaraFloatParameterEditor::Construct::__anona18023ab0402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraFloatTypeEditorUtilities.cpp, строка 128 · function

```
SNiagaraFloatParameterEditor::Construct::__anona18023ab0402()
```

Лямбда AST · строки 128–130

```
127 Захват лямбды — [this]
129 Возвращает FloatValue
```

<a id="sym-388842"></a>

## SNiagaraFloatParameterEditor::UpdateInternalValueFromStruct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraFloatTypeEditorUtilities.cpp, строка 174 · function

```
void SNiagaraFloatParameterEditor::UpdateInternalValueFromStruct(TSharedRef<FStructOnScope> Struct)
```

AST · строки 174–182

```
176 Вызывает checkf(Struct->GetStruct() == FNiagaraTypeDefinition::GetFloatStruct(), TEXT("Struct type not supported."))
177 Записывает в FloatValue значение reinterpret_cast<FNiagaraFloat*>(Struct->GetStructMemory())->Value
178 Если (!bMuted)
180   Записывает в SliderValue значение FloatValue
```

<a id="sym-388843"></a>

## SNiagaraFloatParameterEditor::UpdateStructFromInternalValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraFloatTypeEditorUtilities.cpp, строка 184 · function

```
void SNiagaraFloatParameterEditor::UpdateStructFromInternalValue(TSharedRef<FStructOnScope> Struct)
```

AST · строки 184–188

```
186 Вызывает checkf(Struct->GetStruct() == FNiagaraTypeDefinition::GetFloatStruct(), TEXT("Struct type not supported."))
187 Записывает в reinterpret_cast<FNiagaraFloat*>(Struct->GetStructMemory())->Value значение FloatValue
```

<a id="sym-388844"></a>

## SNiagaraFloatParameterEditor::BeginSliderMovement

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraFloatTypeEditorUtilities.cpp, строка 190 · function

```
void SNiagaraFloatParameterEditor::BeginSliderMovement()
```

AST · строки 190–194

```
192 Вызывает ExecuteOnBeginValueChange()
193 Вызывает OnBeginValueChangeEvent.ExecuteIfBound()
```

<a id="sym-388845"></a>

## SNiagaraFloatParameterEditor::EndSliderMovement

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraFloatTypeEditorUtilities.cpp, строка 196 · function

```
void SNiagaraFloatParameterEditor::EndSliderMovement(float Value)
```

AST · строки 196–200

```
198 Вызывает ExecuteOnEndValueChange()
199 Вызывает OnEndValueChangeEvent.ExecuteIfBound(Value)
```

<a id="sym-388846"></a>

## SNiagaraFloatParameterEditor::GetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraFloatTypeEditorUtilities.cpp, строка 202 · function

```
TOptional<float> SNiagaraFloatParameterEditor::GetValue() const
```

Возвращает результат ValueAttribute.Get с аргументами FloatValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–205

```
204 Возвращает ValueAttribute.Get(FloatValue)
```

<a id="sym-388847"></a>

## SNiagaraFloatParameterEditor::GetSliderValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraFloatTypeEditorUtilities.cpp, строка 207 · function

```
float SNiagaraFloatParameterEditor::GetSliderValue() const
```

Возвращает результат ValueAttribute.Get с аргументами SliderValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 207–210

```
209 Возвращает ValueAttribute.Get(SliderValue)
```

<a id="sym-388848"></a>

## SNiagaraFloatParameterEditor::IsMuted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraFloatTypeEditorUtilities.cpp, строка 212 · function

```
bool SNiagaraFloatParameterEditor::IsMuted() const
```

AST · строки 212–215

```
214 Возвращает bMuted
```

<a id="sym-388849"></a>

## SNiagaraFloatParameterEditor::ValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraFloatTypeEditorUtilities.cpp, строка 217 · function

```
void SNiagaraFloatParameterEditor::ValueChanged(float Value)
```

AST · строки 217–222

```
219 Записывает в FloatValue значение Value
220 Вызывает ExecuteOnValueChanged()
221 Вызывает OnValueChangedEvent.ExecuteIfBound(Value)
```

<a id="sym-388850"></a>

## SNiagaraFloatParameterEditor::ValueCommitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraFloatTypeEditorUtilities.cpp, строка 224 · function

```
void SNiagaraFloatParameterEditor::ValueCommitted(float Value,ETextCommit::Type CommitInfo)
```

AST · строки 224–230

```
226 Если (CommitInfo == ETextCommit::OnEnter || CommitInfo == ETextCommit::OnUserMovedFocus)
228   Вызывает ValueChanged(Value)
```

<a id="sym-388851"></a>

## FNiagaraEditorFloatTypeUtilities::CreateParameterEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraFloatTypeEditorUtilities.cpp, строка 232 · function

```
TSharedPtr<SNiagaraParameterEditor> FNiagaraEditorFloatTypeUtilities::CreateParameterEditor(const FNiagaraTypeDefinition & ParameterType,EUnit DisplayUnit,const FNiagaraInputParameterCustomization & WidgetCustomization) const
```

Возвращает результат SNew с аргументами SNiagaraFloatParameterEditor, DisplayUnit, WidgetCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает SNew(SNiagaraFloatParameterEditor, DisplayUnit, WidgetCustomization)
```

<a id="sym-388852"></a>

## FNiagaraEditorFloatTypeUtilities::CanHandlePinDefaults

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraFloatTypeEditorUtilities.cpp, строка 237 · function

```
bool FNiagaraEditorFloatTypeUtilities::CanHandlePinDefaults() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 237–240

```
239 Возвращает true
```

<a id="sym-388853"></a>

## FNiagaraEditorFloatTypeUtilities::GetPinDefaultStringFromValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraFloatTypeEditorUtilities.cpp, строка 242 · function

```
FString FNiagaraEditorFloatTypeUtilities::GetPinDefaultStringFromValue(const FNiagaraVariable & AllocatedVariable) const
```

AST · строки 242–246

```
244 Вызывает checkf(AllocatedVariable.IsDataAllocated(), TEXT("Can not generate a default value string for an unallocated variable."))
245 Возвращает LexToString(AllocatedVariable.GetValue<FNiagaraFloat>().Value)
```

<a id="sym-388854"></a>

## FNiagaraEditorFloatTypeUtilities::SetValueFromPinDefaultString

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraFloatTypeEditorUtilities.cpp, строка 248 · function

```
bool FNiagaraEditorFloatTypeUtilities::SetValueFromPinDefaultString(const FString & StringValue,FNiagaraVariable & Variable) const
```

AST · строки 248–257

```
250 Объявляет — FNiagaraFloat FloatValue;
251 Если (LexTryParseString(FloatValue.Value, *StringValue) || !Variable.IsDataAllocated())
253   Вызывает Variable.SetValue<FNiagaraFloat>(FloatValue)
254   Возвращает true
256 Возвращает false
```

<a id="sym-388855"></a>

## FNiagaraEditorFloatTypeUtilities::GetSearchTextFromValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraFloatTypeEditorUtilities.cpp, строка 259 · function

```
FText FNiagaraEditorFloatTypeUtilities::GetSearchTextFromValue(const FNiagaraVariable & AllocatedVariable) const
```

AST · строки 259–262

```
261 Возвращает FText::FromString(GetPinDefaultStringFromValue(AllocatedVariable))
```

<a id="sym-388856"></a>

## FNiagaraEditorFloatTypeUtilities::TryUpdateClipboardPortableValueFromTypedValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraFloatTypeEditorUtilities.cpp, строка 264 · function

```
bool FNiagaraEditorFloatTypeUtilities::TryUpdateClipboardPortableValueFromTypedValue(const FNiagaraTypeDefinition & InSourceType,const FNiagaraVariant & InSourceValue,FNiagaraClipboardPortableValue & InTargetClipboardPortableValue) const
```

AST · строки 264–275

```
266 Если (InSourceType == FNiagaraTypeDefinition::GetFloatDef() && InSourceValue.GetNumBytes() == FNiagaraTypeDefinition::GetFloatDef().GetSize())
268   Объявляет — FNiagaraVariable Temp(InSourceType, NAME_None);
269   Вызывает Temp.SetData(InSourceValue.GetBytes())
270   Объявляет — float FloatValue = Temp.GetValue<FNiagaraFloat>().Value;
271   Записывает в InTargetClipboardPortableValue.ValueString значение LexToString(FloatValue)
272   Возвращает true
274 Возвращает false
```

<a id="sym-388857"></a>

## FNiagaraEditorFloatTypeUtilities::TryUpdateTypedValueFromClipboardPortableValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraFloatTypeEditorUtilities.cpp, строка 277 · function

```
bool FNiagaraEditorFloatTypeUtilities::TryUpdateTypedValueFromClipboardPortableValue(const FNiagaraClipboardPortableValue & InSourceClipboardPortableValue,const FNiagaraTypeDefinition & InTargetType,FNiagaraVariant & InTargetValue) const
```

AST · строки 277–291

```
279 Объявляет — float FloatValue;
280 Если (InTargetType == FNiagaraTypeDefinition::GetFloatDef() && LexTryParseString(FloatValue, *InSourceClipboardPortableValue.ValueString))
283   Объявляет — FNiagaraFloat NiagaraFloatValue;
284   Записывает в NiagaraFloatValue.Value значение FloatValue
285   Объявляет — FNiagaraVariable Temp(InTargetType, NAME_None);
286   Вызывает Temp.SetValue<FNiagaraFloat>(NiagaraFloatValue)
287   Вызывает InTargetValue.SetBytes(Temp.GetData(), Temp.GetSizeInBytes())
288   Возвращает true
290 Возвращает false
```

<a id="sym-388858"></a>

## FNiagaraEditorFloatTypeUtilities::CanCreateParameterEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraFloatTypeEditorUtilities.h, строка 14 · function

```
bool FNiagaraEditorFloatTypeUtilities::CanCreateParameterEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 14–14

```
14 Возвращает true
```

<a id="sym-388859"></a>

## FNiagaraEditorFloatTypeUtilities::CreateParameterEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraFloatTypeEditorUtilities.h, строка 15 · prototype

```
TSharedPtr<SNiagaraParameterEditor> FNiagaraEditorFloatTypeUtilities::CreateParameterEditor(const FNiagaraTypeDefinition & ParameterType,EUnit DisplayUnit,const FNiagaraInputParameterCustomization & WidgetCustomization) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388851)

<a id="sym-388860"></a>

## FNiagaraEditorFloatTypeUtilities::CanHandlePinDefaults

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraFloatTypeEditorUtilities.h, строка 16 · prototype

```
bool FNiagaraEditorFloatTypeUtilities::CanHandlePinDefaults() const
```

[Разбор связанной реализации](symbols-0389.md#sym-388852)

<a id="sym-388861"></a>

## FNiagaraEditorFloatTypeUtilities::GetPinDefaultStringFromValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraFloatTypeEditorUtilities.h, строка 17 · prototype

```
FString FNiagaraEditorFloatTypeUtilities::GetPinDefaultStringFromValue(const FNiagaraVariable & AllocatedVariable) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388853)

<a id="sym-388862"></a>

## FNiagaraEditorFloatTypeUtilities::SetValueFromPinDefaultString

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraFloatTypeEditorUtilities.h, строка 18 · prototype

```
bool FNiagaraEditorFloatTypeUtilities::SetValueFromPinDefaultString(const FString & StringValue,FNiagaraVariable & Variable) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388854)

<a id="sym-388863"></a>

## FNiagaraEditorFloatTypeUtilities::GetSearchTextFromValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraFloatTypeEditorUtilities.h, строка 19 · prototype

```
FText FNiagaraEditorFloatTypeUtilities::GetSearchTextFromValue(const FNiagaraVariable & AllocatedVariable) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388855)

<a id="sym-388864"></a>

## FNiagaraEditorFloatTypeUtilities::GetStackDisplayText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraFloatTypeEditorUtilities.h, строка 20 · function

```
FText FNiagaraEditorFloatTypeUtilities::GetStackDisplayText(const FNiagaraVariable & Variable) const
```

AST · строки 20–20

```
20 Возвращает FText::AsNumber(Variable.GetValue<float>())
```

<a id="sym-388865"></a>

## FNiagaraEditorFloatTypeUtilities::SupportsClipboardPortableValues

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraFloatTypeEditorUtilities.h, строка 21 · function

```
bool FNiagaraEditorFloatTypeUtilities::SupportsClipboardPortableValues() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 21–21

```
21 Возвращает true
```

<a id="sym-388866"></a>

## FNiagaraEditorFloatTypeUtilities::TryUpdateClipboardPortableValueFromTypedValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraFloatTypeEditorUtilities.h, строка 22 · prototype

```
bool FNiagaraEditorFloatTypeUtilities::TryUpdateClipboardPortableValueFromTypedValue(const FNiagaraTypeDefinition & InSourceType,const FNiagaraVariant & InSourceValue,FNiagaraClipboardPortableValue & OutTargetClipboardPortableValue) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388856)

<a id="sym-388867"></a>

## FNiagaraEditorFloatTypeUtilities::TryUpdateTypedValueFromClipboardPortableValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraFloatTypeEditorUtilities.h, строка 23 · prototype

```
bool FNiagaraEditorFloatTypeUtilities::TryUpdateTypedValueFromClipboardPortableValue(const FNiagaraClipboardPortableValue & InSourceClipboardPortableValue,const FNiagaraTypeDefinition & InTargetType,FNiagaraVariant & InTargetValue) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388857)

<a id="sym-388868"></a>

## SNiagaraFloatParameterEditor::DECLARE_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraFloatTypeEditorUtilities.h, строка 28 · prototype

```
SNiagaraFloatParameterEditor::DECLARE_DELEGATE_OneParam(FOnValueChanged,float)
```

Явное объявление · строки 28–28

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnValueChanged,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-388869"></a>

## SNiagaraFloatParameterEditor::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraFloatTypeEditorUtilities.h, строка 31 · function

```
SNiagaraFloatParameterEditor::SLATE_BEGIN_ARGS(SNiagaraFloatParameterEditor)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-388870"></a>

## SNiagaraFloatParameterEditor::SLATE_ATTRIBUTE

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraFloatTypeEditorUtilities.h, строка 32 · prototype

```
SNiagaraFloatParameterEditor::SLATE_ATTRIBUTE(float,Value)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-388871"></a>

## SNiagaraFloatParameterEditor::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraFloatTypeEditorUtilities.h, строка 38 · prototype

```
void SNiagaraFloatParameterEditor::Construct(const FArguments & InArgs,EUnit DisplayUnit,const FNiagaraInputParameterCustomization & WidgetCustomization)
```

[Разбор связанной реализации](symbols-0389.md#sym-388837)

<a id="sym-388872"></a>

## SNiagaraFloatParameterEditor::UpdateInternalValueFromStruct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraFloatTypeEditorUtilities.h, строка 39 · prototype

```
void SNiagaraFloatParameterEditor::UpdateInternalValueFromStruct(TSharedRef<FStructOnScope> Struct)
```

[Разбор связанной реализации](symbols-0389.md#sym-388842)

<a id="sym-388873"></a>

## SNiagaraFloatParameterEditor::UpdateStructFromInternalValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraFloatTypeEditorUtilities.h, строка 40 · prototype

```
void SNiagaraFloatParameterEditor::UpdateStructFromInternalValue(TSharedRef<FStructOnScope> Struct)
```

[Разбор связанной реализации](symbols-0389.md#sym-388843)

<a id="sym-388874"></a>

## SNiagaraFloatParameterEditor::CanChangeContinuously

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraFloatTypeEditorUtilities.h, строка 41 · function

```
bool SNiagaraFloatParameterEditor::CanChangeContinuously() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–41

```
41 Возвращает true
```

<a id="sym-388875"></a>

## SNiagaraFloatParameterEditor::BeginSliderMovement

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraFloatTypeEditorUtilities.h, строка 43 · prototype

```
void SNiagaraFloatParameterEditor::BeginSliderMovement()
```

[Разбор связанной реализации](symbols-0389.md#sym-388844)

<a id="sym-388876"></a>

## SNiagaraFloatParameterEditor::EndSliderMovement

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraFloatTypeEditorUtilities.h, строка 44 · prototype

```
void SNiagaraFloatParameterEditor::EndSliderMovement(float Value)
```

[Разбор связанной реализации](symbols-0389.md#sym-388845)

<a id="sym-388877"></a>

## SNiagaraFloatParameterEditor::GetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraFloatTypeEditorUtilities.h, строка 45 · prototype

```
TOptional<float> SNiagaraFloatParameterEditor::GetValue() const
```

[Разбор связанной реализации](symbols-0389.md#sym-388846)

<a id="sym-388878"></a>

## SNiagaraFloatParameterEditor::GetSliderValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraFloatTypeEditorUtilities.h, строка 46 · prototype

```
float SNiagaraFloatParameterEditor::GetSliderValue() const
```

[Разбор связанной реализации](symbols-0389.md#sym-388847)

<a id="sym-388879"></a>

## SNiagaraFloatParameterEditor::IsMuted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraFloatTypeEditorUtilities.h, строка 47 · prototype

```
bool SNiagaraFloatParameterEditor::IsMuted() const
```

[Разбор связанной реализации](symbols-0389.md#sym-388848)

<a id="sym-388880"></a>

## SNiagaraFloatParameterEditor::ValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraFloatTypeEditorUtilities.h, строка 48 · prototype

```
void SNiagaraFloatParameterEditor::ValueChanged(float Value)
```

[Разбор связанной реализации](symbols-0389.md#sym-388849)

<a id="sym-388881"></a>

## SNiagaraFloatParameterEditor::ValueCommitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraFloatTypeEditorUtilities.h, строка 49 · prototype

```
void SNiagaraFloatParameterEditor::ValueCommitted(float Value,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0389.md#sym-388850)

<a id="sym-388882"></a>

## SNiagaraIntegerParameterEditor::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraIntegerTypeEditorUtilities.cpp, строка 18 · function

```
void SNiagaraIntegerParameterEditor::Construct(const FArguments & InArgs,EUnit DisplayUnit,const FNiagaraInputParameterCustomization & WidgetCustomization)
```

AST · строки 18–181

```
20 Записывает в ValueAttribute значение InArgs._Value
21 Записывает в OnValueChangedEvent значение InArgs._OnValueChanged
22 Записывает в OnBeginValueChangeEvent значение InArgs._OnBeginValueChange
23 Записывает в OnEndValueChangeEvent значение InArgs._OnEndValueChange
24 Вызывает SNiagaraParameterEditor::Construct(SNiagaraParameterEditor::FArguments() .MinimumDesiredWidth(DefaultInputSize) .MaximumDesiredWidth(DefaultInputSize))
28 Объявляет — const UGraphEditorSettings* Settings = GetDefault<UGraphEditorSettings>();
30 Если (WidgetCustomization.WidgetType == ENiagaraInputWidgetType::Slider)
32   Объявляет — float MinValue = WidgetCustomization.bHasMinValue ? WidgetCustomization.MinValue : 0;
33   Объявляет — float MaxValue = WidgetCustomization.bHasMaxValue ? WidgetCustomization.MaxValue : 1;
34   Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .AutoWidth() [ SNew(SImage) .ColorAndOpacity(UEdGraphSchema_Niagara::GetTypeColor(FNiagaraTypeDefinition::GetIntDef())) .Image(FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.Module.TypeIconPill")) ] + SHorizontalBox::Slot().AutoWidth() [ SNew(SBox).WidthOverride(100.0f) [ SNew(SSlider) .MinValue(MinValue) .MaxValue(MaxValue) .Value(this, &SNiagaraIntegerParameterEditor::GetSliderValue) .OnValueChanged_Lambda([this, WidgetCustomization](float NewVal) { SliderValue = NewVal; // slider only works with float, so we round for the actual parameter value int32 Resolution = WidgetCustomization.bHasStepWidth && WidgetCustomization.StepWidth >= 1 ? WidgetCustomization.StepWidth : 1; IntValue = FMath::RoundToInt(NewVal / Resolution) * Resolution; ExecuteOnValueChanged(); OnValueChangedEvent.ExecuteIfBound(IntValue); }) .OnMouseCaptureBegin(this, &SNiagaraIntegerParameterEditor::ExecuteOnBeginValueChange) .OnMouseCaptureEnd(this, &SNiagaraIntegerParameterEditor::ExecuteOnEndValueChange) ] ] + SHorizontalBox::Slot().AutoWidth() [ SNew(SBox).WidthOverride(75.0f) [ SNew(SNumericEntryBox<int32>) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) .MinValue(MinValue) .MaxValue(MaxValue) .Value(this, &SNiagaraIntegerParameterEditor::GetValue) .OnValueChanged(this, &SNiagaraIntegerParameterEditor::ValueChanged) .OnValueCommitted(this, &SNiagaraIntegerParameterEditor::ValueCommitted) .TypeInterface(GetTypeInterface<int32>(DisplayUnit)) .AllowSpin(false) .Delta(WidgetCustomization.bHasStepWidth ? WidgetCustomization.StepWidth : 0) ] ] ]
86 Иначе
86   Если (WidgetCustomization.WidgetType == ENiagaraInputWidgetType::NumericDropdown && WidgetCustomization.InputDropdownValues.Num() > 0)
88     Объявляет — TArray<SNiagaraNumericDropDown<int32>::FNamedValue> DropDownValues;
89     Перебор — for (const FWidgetNamedInputValue& Value : WidgetCustomization.InputDropdownValues)
91       Вызывает DropDownValues.Add(SNiagaraNumericDropDown<int32>::FNamedValue(Value.Value, Value.DisplayName.IsEmpty() ? FText::AsNumber(Value.Value) : Value.DisplayName, Value.Tooltip))
94     Операция — ChildSlot [ SNew(SNiagaraNumericDropDown<int32>) .DropDownValues(DropDownValues) .bShowNamedValue(true) .MinDesiredValueWidth(75) .PillType(FNiagaraTypeDefinition::GetIntDef()) .Value_Lambda([this]() { return IntValue; }) .OnValueChanged_Lambda([this](int32 NewVal) { IntValue = NewVal; ExecuteOnValueChanged(); OnValueChangedEvent.ExecuteIfBound(NewVal); }) ]
113   Иначе
113     Если (WidgetCustomization.WidgetType == ENiagaraInputWidgetType::EnumStyle && WidgetCustomization.EnumStyleDropdownValues.Num() > 0)
115       Объявляет — TArray<SNiagaraNumericDropDown<int32>::FNamedValue> DropDownValues;
116       Цикл — for(int32 EnumStyleValueIndex = 0; EnumStyleValueIndex < WidgetCustomization.EnumStyleDropdownValues.Num(); EnumStyleValueIndex++)
118         Объявляет — FText DisplayName = WidgetCustomization.EnumStyleDropdownValues[EnumStyleValueIndex].DisplayName;
119         Объявляет — FText Tooltip = WidgetCustomization.EnumStyleDropdownValues[EnumStyleValueIndex].Tooltip;
121         Вызывает DropDownValues.Add(SNiagaraNumericDropDown<int32>::FNamedValue(EnumStyleValueIndex, DisplayName, Tooltip))
124       Операция — ChildSlot [ SNew(SNiagaraNumericDropDown<int32>) .DropDownValues(DropDownValues) .bAllowTyping(false) .bShowNamedValue(true) .MinDesiredValueWidth(75) .PillType(FNiagaraTypeDefinition::GetIntDef()) .Value_Lambda([this]() { return IntValue; }) .OnValueChanged_Lambda([this](int32 NewVal) { IntValue = NewVal; ExecuteOnValueChanged(); OnValueChangedEvent.ExecuteIfBound(NewVal); }) ]
144     Иначе
146       Объявляет — TOptional<int32> MinValue;
147       Объявляет — TOptional<int32> MaxValue;
148       Если (WidgetCustomization.bHasMinValue)
150         Записывает в MinValue значение WidgetCustomization.MinValue
152       Если (WidgetCustomization.bHasMaxValue)
154         Записывает в MaxValue значение WidgetCustomization.MaxValue
157       Операция — ChildSlot [ SNew(SNumericEntryBox<int32>) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) .MinValue(MinValue) .MaxValue(MaxValue) .MinSliderValue(MinValue) .MaxSliderValue(MaxValue) .Value(this, &SNiagaraIntegerParameterEditor::GetValue) .OnValueChanged(this, &SNiagaraIntegerParameterEditor::ValueChanged) .OnValueCommitted(this, &SNiagaraIntegerParameterEditor::ValueCommitted) .OnBeginSliderMovement(this, &SNiagaraIntegerParameterEditor::BeginSliderMovement) .OnEndSliderMovement(this, &SNiagaraIntegerParameterEditor::EndSliderMovement) .TypeInterface(GetTypeInterface<int32>(DisplayUnit)) .AllowSpin(true) .BroadcastValueChangesPerKey(!GetDefault<UNiagaraEditorSettings>()->GetUpdateStackValuesOnCommitOnly() && !WidgetCustomization.bBroadcastValueChangesOnCommitOnly) .LabelPadding(FMargin(3)) .LabelLocation(SNumericEntryBox<int32>::ELabelLocation::Inside) .Label() [ SNumericEntryBox<int32>::BuildNarrowColorLabel(Settings->IntPinTypeColor) ] ]
```

<a id="sym-388883"></a>

## SNiagaraIntegerParameterEditor::Construct::__anonc0a0b7a30102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraIntegerTypeEditorUtilities.cpp, строка 55 · function

```
SNiagaraIntegerParameterEditor::Construct::__anonc0a0b7a30102(float NewVal)
```

Лямбда AST · строки 55–63

```
54 Захват лямбды — [this, WidgetCustomization]
56 Записывает в SliderValue значение NewVal
59 Объявляет — int32 Resolution = WidgetCustomization.bHasStepWidth && WidgetCustomization.StepWidth >= 1 ? WidgetCustomization.StepWidth : 1;
60 Записывает в IntValue значение FMath::RoundToInt(NewVal / Resolution) * Resolution
61 Вызывает ExecuteOnValueChanged()
62 Вызывает OnValueChangedEvent.ExecuteIfBound(IntValue)
```

<a id="sym-388884"></a>

## SNiagaraIntegerParameterEditor::Construct::__anonc0a0b7a30202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraIntegerTypeEditorUtilities.cpp, строка 102 · function

```
SNiagaraIntegerParameterEditor::Construct::__anonc0a0b7a30202()
```

Лямбда AST · строки 102–104

```
101 Захват лямбды — [this]
103 Возвращает IntValue
```

<a id="sym-388885"></a>

## SNiagaraIntegerParameterEditor::Construct::__anonc0a0b7a30302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraIntegerTypeEditorUtilities.cpp, строка 106 · function

```
SNiagaraIntegerParameterEditor::Construct::__anonc0a0b7a30302(int32 NewVal)
```

Лямбда AST · строки 106–110

```
105 Захват лямбды — [this]
107 Записывает в IntValue значение NewVal
108 Вызывает ExecuteOnValueChanged()
109 Вызывает OnValueChangedEvent.ExecuteIfBound(NewVal)
```

<a id="sym-388886"></a>

## SNiagaraIntegerParameterEditor::Construct::__anonc0a0b7a30402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraIntegerTypeEditorUtilities.cpp, строка 133 · function

```
SNiagaraIntegerParameterEditor::Construct::__anonc0a0b7a30402()
```

Лямбда AST · строки 133–135

```
132 Захват лямбды — [this]
134 Возвращает IntValue
```

<a id="sym-388887"></a>

## SNiagaraIntegerParameterEditor::Construct::__anonc0a0b7a30502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraIntegerTypeEditorUtilities.cpp, строка 137 · function

```
SNiagaraIntegerParameterEditor::Construct::__anonc0a0b7a30502(int32 NewVal)
```

Лямбда AST · строки 137–141

```
136 Захват лямбды — [this]
138 Записывает в IntValue значение NewVal
139 Вызывает ExecuteOnValueChanged()
140 Вызывает OnValueChangedEvent.ExecuteIfBound(NewVal)
```

<a id="sym-388888"></a>

## SNiagaraIntegerParameterEditor::UpdateInternalValueFromStruct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraIntegerTypeEditorUtilities.cpp, строка 183 · function

```
void SNiagaraIntegerParameterEditor::UpdateInternalValueFromStruct(TSharedRef<FStructOnScope> Struct)
```

AST · строки 183–188

```
185 Вызывает checkf(Struct->GetStruct() == FNiagaraTypeDefinition::GetIntStruct(), TEXT("Struct type not supported."))
186 Записывает в IntValue значение reinterpret_cast<FNiagaraInt32*>(Struct->GetStructMemory())->Value
187 Записывает в SliderValue значение IntValue
```

<a id="sym-388889"></a>

## SNiagaraIntegerParameterEditor::UpdateStructFromInternalValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraIntegerTypeEditorUtilities.cpp, строка 190 · function

```
void SNiagaraIntegerParameterEditor::UpdateStructFromInternalValue(TSharedRef<FStructOnScope> Struct)
```

AST · строки 190–194

```
192 Вызывает checkf(Struct->GetStruct() == FNiagaraTypeDefinition::GetIntStruct(), TEXT("Struct type not supported."))
193 Записывает в reinterpret_cast<FNiagaraInt32*>(Struct->GetStructMemory())->Value значение IntValue
```

<a id="sym-388890"></a>

## SNiagaraIntegerParameterEditor::BeginSliderMovement

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraIntegerTypeEditorUtilities.cpp, строка 196 · function

```
void SNiagaraIntegerParameterEditor::BeginSliderMovement()
```

AST · строки 196–200

```
198 Вызывает ExecuteOnBeginValueChange()
199 Вызывает OnBeginValueChangeEvent.ExecuteIfBound()
```

<a id="sym-388891"></a>

## SNiagaraIntegerParameterEditor::EndSliderMovement

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraIntegerTypeEditorUtilities.cpp, строка 202 · function

```
void SNiagaraIntegerParameterEditor::EndSliderMovement(int32 Value)
```

AST · строки 202–206

```
204 Вызывает ExecuteOnEndValueChange()
205 Вызывает OnEndValueChangeEvent.ExecuteIfBound(Value)
```

<a id="sym-388892"></a>

## SNiagaraIntegerParameterEditor::GetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraIntegerTypeEditorUtilities.cpp, строка 208 · function

```
TOptional<int32> SNiagaraIntegerParameterEditor::GetValue() const
```

Возвращает результат ValueAttribute.Get с аргументами IntValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–211

```
210 Возвращает ValueAttribute.Get(IntValue)
```

<a id="sym-388893"></a>

## SNiagaraIntegerParameterEditor::GetSliderValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraIntegerTypeEditorUtilities.cpp, строка 213 · function

```
float SNiagaraIntegerParameterEditor::GetSliderValue() const
```

Возвращает результат ValueAttribute.Get с аргументами SliderValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–216

```
215 Возвращает ValueAttribute.Get(SliderValue)
```

<a id="sym-388894"></a>

## SNiagaraIntegerParameterEditor::ValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraIntegerTypeEditorUtilities.cpp, строка 218 · function

```
void SNiagaraIntegerParameterEditor::ValueChanged(int32 Value)
```

AST · строки 218–223

```
220 Записывает в IntValue значение Value
221 Вызывает ExecuteOnValueChanged()
222 Вызывает OnValueChangedEvent.ExecuteIfBound(Value)
```

<a id="sym-388895"></a>

## SNiagaraIntegerParameterEditor::ValueCommitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraIntegerTypeEditorUtilities.cpp, строка 225 · function

```
void SNiagaraIntegerParameterEditor::ValueCommitted(int32 Value,ETextCommit::Type CommitInfo)
```

AST · строки 225–231

```
227 Если (CommitInfo == ETextCommit::OnEnter || CommitInfo == ETextCommit::OnUserMovedFocus)
229   Вызывает ValueChanged(Value)
```

<a id="sym-388896"></a>

## FNiagaraEditorIntegerTypeUtilities::CreateParameterEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraIntegerTypeEditorUtilities.cpp, строка 233 · function

```
TSharedPtr<SNiagaraParameterEditor> FNiagaraEditorIntegerTypeUtilities::CreateParameterEditor(const FNiagaraTypeDefinition & ParameterType,EUnit DisplayUnit,const FNiagaraInputParameterCustomization & WidgetCustomization) const
```

Возвращает результат SNew с аргументами SNiagaraIntegerParameterEditor, DisplayUnit, WidgetCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–236

```
235 Возвращает SNew(SNiagaraIntegerParameterEditor, DisplayUnit, WidgetCustomization)
```

<a id="sym-388897"></a>

## FNiagaraEditorIntegerTypeUtilities::CanHandlePinDefaults

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraIntegerTypeEditorUtilities.cpp, строка 238 · function

```
bool FNiagaraEditorIntegerTypeUtilities::CanHandlePinDefaults() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 238–241

```
240 Возвращает true
```

<a id="sym-388898"></a>

## FNiagaraEditorIntegerTypeUtilities::GetPinDefaultStringFromValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraIntegerTypeEditorUtilities.cpp, строка 243 · function

```
FString FNiagaraEditorIntegerTypeUtilities::GetPinDefaultStringFromValue(const FNiagaraVariable & AllocatedVariable) const
```

AST · строки 243–247

```
245 Вызывает checkf(AllocatedVariable.IsDataAllocated(), TEXT("Can not generate a default value string for an unallocated variable."))
246 Возвращает LexToString(AllocatedVariable.GetValue<FNiagaraInt32>().Value)
```

<a id="sym-388899"></a>

## FNiagaraEditorIntegerTypeUtilities::SetValueFromPinDefaultString

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraIntegerTypeEditorUtilities.cpp, строка 249 · function

```
bool FNiagaraEditorIntegerTypeUtilities::SetValueFromPinDefaultString(const FString & StringValue,FNiagaraVariable & Variable) const
```

AST · строки 249–258

```
251 Объявляет — FNiagaraInt32 IntegerValue;
252 Если (LexTryParseString(IntegerValue.Value, *StringValue) || !Variable.IsDataAllocated())
254   Вызывает Variable.SetValue<FNiagaraInt32>(IntegerValue)
255   Возвращает true
257 Возвращает false
```

<a id="sym-388900"></a>

## FNiagaraEditorIntegerTypeUtilities::GetSearchTextFromValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraIntegerTypeEditorUtilities.cpp, строка 260 · function

```
FText FNiagaraEditorIntegerTypeUtilities::GetSearchTextFromValue(const FNiagaraVariable & AllocatedVariable) const
```

AST · строки 260–263

```
262 Возвращает FText::FromString(GetPinDefaultStringFromValue(AllocatedVariable))
```

<a id="sym-388901"></a>

## FNiagaraEditorIntegerTypeUtilities::TryUpdateClipboardPortableValueFromTypedValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraIntegerTypeEditorUtilities.cpp, строка 265 · function

```
bool FNiagaraEditorIntegerTypeUtilities::TryUpdateClipboardPortableValueFromTypedValue(const FNiagaraTypeDefinition & InSourceType,const FNiagaraVariant & InSourceValue,FNiagaraClipboardPortableValue & InTargetClipboardPortableValue) const
```

AST · строки 265–276

```
267 Если (InSourceType == FNiagaraTypeDefinition::GetIntDef() && InSourceValue.GetNumBytes() == FNiagaraTypeDefinition::GetIntDef().GetSize())
269   Объявляет — FNiagaraVariable Temp(InSourceType, NAME_None);
270   Вызывает Temp.SetData(InSourceValue.GetBytes())
271   Объявляет — int32 IntValue = Temp.GetValue<FNiagaraInt32>().Value;
272   Записывает в InTargetClipboardPortableValue.ValueString значение LexToString(IntValue)
273   Возвращает true
275 Возвращает false
```

<a id="sym-388902"></a>

## FNiagaraEditorIntegerTypeUtilities::TryUpdateTypedValueFromClipboardPortableValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraIntegerTypeEditorUtilities.cpp, строка 278 · function

```
bool FNiagaraEditorIntegerTypeUtilities::TryUpdateTypedValueFromClipboardPortableValue(const FNiagaraClipboardPortableValue & InSourceClipboardPortableValue,const FNiagaraTypeDefinition & InTargetType,FNiagaraVariant & InTargetValue) const
```

AST · строки 278–292

```
280 Объявляет — int32 IntValue;
281 Если (InTargetType == FNiagaraTypeDefinition::GetIntDef() && LexTryParseString(IntValue, *InSourceClipboardPortableValue.ValueString))
284   Объявляет — FNiagaraInt32 NiagaraIntValue;
285   Записывает в NiagaraIntValue.Value значение IntValue
286   Объявляет — FNiagaraVariable Temp(InTargetType, NAME_None);
287   Вызывает Temp.SetValue<FNiagaraInt32>(NiagaraIntValue)
288   Вызывает InTargetValue.SetBytes(Temp.GetData(), Temp.GetSizeInBytes())
289   Возвращает true
291 Возвращает false
```

<a id="sym-388903"></a>

## FNiagaraEditorIntegerTypeUtilities::VariableToSelectNumericValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraIntegerTypeEditorUtilities.cpp, строка 294 · function

```
int32 FNiagaraEditorIntegerTypeUtilities::VariableToSelectNumericValue(const FNiagaraVariable & InVariableValue) const
```

AST · строки 294–303

```
296 Объявляет — FNiagaraTypeDefinition BaseDefinition = InVariableValue.GetType().RemoveStaticDef();
297 Если (ensureMsgf(BaseDefinition == FNiagaraTypeDefinition::GetIntDef() && InVariableValue.IsDataAllocated(), TEXT("InVariableValue must be an FNiagaraInt32 and must have its data allocated to convert to a select value.")) == false)
300   Возвращает INDEX_NONE
302 Возвращает InVariableValue.GetValue<FNiagaraInt32>().Value
```

<a id="sym-388904"></a>

## FNiagaraEditorIntegerTypeUtilities::GetDebugNameForSelectValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraIntegerTypeEditorUtilities.cpp, строка 305 · function

```
FName FNiagaraEditorIntegerTypeUtilities::GetDebugNameForSelectValue(const FNiagaraTypeDefinition & ValueType,int32 SelectValue) const
```

AST · строки 305–308

```
307 Возвращает *LexToString(SelectValue)
```

<a id="sym-388905"></a>

## FNiagaraEditorIntegerTypeUtilities::CanCreateParameterEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraIntegerTypeEditorUtilities.h, строка 12 · function

```
bool FNiagaraEditorIntegerTypeUtilities::CanCreateParameterEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 12–12

```
12 Возвращает true
```

<a id="sym-388906"></a>

## FNiagaraEditorIntegerTypeUtilities::CreateParameterEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraIntegerTypeEditorUtilities.h, строка 13 · prototype

```
TSharedPtr<SNiagaraParameterEditor> FNiagaraEditorIntegerTypeUtilities::CreateParameterEditor(const FNiagaraTypeDefinition & ParameterType,EUnit DisplayUnit,const FNiagaraInputParameterCustomization & WidgetCustomization) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388896)

<a id="sym-388907"></a>

## FNiagaraEditorIntegerTypeUtilities::CanHandlePinDefaults

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraIntegerTypeEditorUtilities.h, строка 14 · prototype

```
bool FNiagaraEditorIntegerTypeUtilities::CanHandlePinDefaults() const
```

[Разбор связанной реализации](symbols-0389.md#sym-388897)

<a id="sym-388908"></a>

## FNiagaraEditorIntegerTypeUtilities::GetPinDefaultStringFromValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraIntegerTypeEditorUtilities.h, строка 15 · prototype

```
FString FNiagaraEditorIntegerTypeUtilities::GetPinDefaultStringFromValue(const FNiagaraVariable & AllocatedVariable) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388898)

<a id="sym-388909"></a>

## FNiagaraEditorIntegerTypeUtilities::SetValueFromPinDefaultString

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraIntegerTypeEditorUtilities.h, строка 16 · prototype

```
bool FNiagaraEditorIntegerTypeUtilities::SetValueFromPinDefaultString(const FString & StringValue,FNiagaraVariable & Variable) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388899)

<a id="sym-388910"></a>

## FNiagaraEditorIntegerTypeUtilities::GetSearchTextFromValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraIntegerTypeEditorUtilities.h, строка 17 · prototype

```
FText FNiagaraEditorIntegerTypeUtilities::GetSearchTextFromValue(const FNiagaraVariable & AllocatedVariable) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388900)

<a id="sym-388911"></a>

## FNiagaraEditorIntegerTypeUtilities::SupportsClipboardPortableValues

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraIntegerTypeEditorUtilities.h, строка 18 · function

```
bool FNiagaraEditorIntegerTypeUtilities::SupportsClipboardPortableValues() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 18–18

```
18 Возвращает true
```

<a id="sym-388912"></a>

## FNiagaraEditorIntegerTypeUtilities::TryUpdateClipboardPortableValueFromTypedValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraIntegerTypeEditorUtilities.h, строка 19 · prototype

```
bool FNiagaraEditorIntegerTypeUtilities::TryUpdateClipboardPortableValueFromTypedValue(const FNiagaraTypeDefinition & InSourceType,const FNiagaraVariant & InSourceValue,FNiagaraClipboardPortableValue & InTargetClipboardPortableValue) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388901)

<a id="sym-388913"></a>

## FNiagaraEditorIntegerTypeUtilities::TryUpdateTypedValueFromClipboardPortableValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraIntegerTypeEditorUtilities.h, строка 20 · prototype

```
bool FNiagaraEditorIntegerTypeUtilities::TryUpdateTypedValueFromClipboardPortableValue(const FNiagaraClipboardPortableValue & InSourceClipboardPortableValue,const FNiagaraTypeDefinition & InTargetType,FNiagaraVariant & InTargetValue) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388902)

<a id="sym-388914"></a>

## FNiagaraEditorIntegerTypeUtilities::CanBeSelectValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraIntegerTypeEditorUtilities.h, строка 21 · function

```
bool FNiagaraEditorIntegerTypeUtilities::CanBeSelectValue() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 21–21

```
21 Возвращает true
```

<a id="sym-388915"></a>

## FNiagaraEditorIntegerTypeUtilities::VariableToSelectNumericValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraIntegerTypeEditorUtilities.h, строка 22 · prototype

```
int32 FNiagaraEditorIntegerTypeUtilities::VariableToSelectNumericValue(const FNiagaraVariable & InVariableValue) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388903)

<a id="sym-388916"></a>

## FNiagaraEditorIntegerTypeUtilities::GetDebugNameForSelectValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraIntegerTypeEditorUtilities.h, строка 23 · prototype

```
FName FNiagaraEditorIntegerTypeUtilities::GetDebugNameForSelectValue(const FNiagaraTypeDefinition & ValueType,int32 SelectValue) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388904)

<a id="sym-388917"></a>

## SNiagaraIntegerParameterEditor::DECLARE_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraIntegerTypeEditorUtilities.h, строка 28 · prototype

```
SNiagaraIntegerParameterEditor::DECLARE_DELEGATE_OneParam(FOnValueChanged,int32)
```

Явное объявление · строки 28–28

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnValueChanged,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-388918"></a>

## SNiagaraIntegerParameterEditor::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraIntegerTypeEditorUtilities.h, строка 31 · function

```
SNiagaraIntegerParameterEditor::SLATE_BEGIN_ARGS(SNiagaraIntegerParameterEditor)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-388919"></a>

## SNiagaraIntegerParameterEditor::SLATE_ATTRIBUTE

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraIntegerTypeEditorUtilities.h, строка 32 · prototype

```
SNiagaraIntegerParameterEditor::SLATE_ATTRIBUTE(int32,Value)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-388920"></a>

## SNiagaraIntegerParameterEditor::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraIntegerTypeEditorUtilities.h, строка 38 · prototype

```
void SNiagaraIntegerParameterEditor::Construct(const FArguments & InArgs,EUnit DisplayUnit,const FNiagaraInputParameterCustomization & WidgetCustomization)
```

[Разбор связанной реализации](symbols-0389.md#sym-388882)

<a id="sym-388921"></a>

## SNiagaraIntegerParameterEditor::UpdateInternalValueFromStruct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraIntegerTypeEditorUtilities.h, строка 39 · prototype

```
void SNiagaraIntegerParameterEditor::UpdateInternalValueFromStruct(TSharedRef<FStructOnScope> Struct)
```

[Разбор связанной реализации](symbols-0389.md#sym-388888)

<a id="sym-388922"></a>

## SNiagaraIntegerParameterEditor::UpdateStructFromInternalValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraIntegerTypeEditorUtilities.h, строка 40 · prototype

```
void SNiagaraIntegerParameterEditor::UpdateStructFromInternalValue(TSharedRef<FStructOnScope> Struct)
```

[Разбор связанной реализации](symbols-0389.md#sym-388889)

<a id="sym-388923"></a>

## SNiagaraIntegerParameterEditor::CanChangeContinuously

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraIntegerTypeEditorUtilities.h, строка 41 · function

```
bool SNiagaraIntegerParameterEditor::CanChangeContinuously() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–41

```
41 Возвращает true
```

<a id="sym-388924"></a>

## SNiagaraIntegerParameterEditor::BeginSliderMovement

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraIntegerTypeEditorUtilities.h, строка 43 · prototype

```
void SNiagaraIntegerParameterEditor::BeginSliderMovement()
```

[Разбор связанной реализации](symbols-0389.md#sym-388890)

<a id="sym-388925"></a>

## SNiagaraIntegerParameterEditor::EndSliderMovement

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraIntegerTypeEditorUtilities.h, строка 44 · prototype

```
void SNiagaraIntegerParameterEditor::EndSliderMovement(int32 Value)
```

[Разбор связанной реализации](symbols-0389.md#sym-388891)

<a id="sym-388926"></a>

## SNiagaraIntegerParameterEditor::GetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraIntegerTypeEditorUtilities.h, строка 45 · prototype

```
TOptional<int32> SNiagaraIntegerParameterEditor::GetValue() const
```

[Разбор связанной реализации](symbols-0389.md#sym-388892)

<a id="sym-388927"></a>

## SNiagaraIntegerParameterEditor::GetSliderValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraIntegerTypeEditorUtilities.h, строка 46 · prototype

```
float SNiagaraIntegerParameterEditor::GetSliderValue() const
```

[Разбор связанной реализации](symbols-0389.md#sym-388893)

<a id="sym-388928"></a>

## SNiagaraIntegerParameterEditor::ValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraIntegerTypeEditorUtilities.h, строка 47 · prototype

```
void SNiagaraIntegerParameterEditor::ValueChanged(int32 Value)
```

[Разбор связанной реализации](symbols-0389.md#sym-388894)

<a id="sym-388929"></a>

## SNiagaraIntegerParameterEditor::ValueCommitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraIntegerTypeEditorUtilities.h, строка 48 · prototype

```
void SNiagaraIntegerParameterEditor::ValueCommitted(int32 Value,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0389.md#sym-388895)

<a id="sym-388930"></a>

## FNiagaraEditorMatrixTypeUtilities::UpdateVariableWithDefaultValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraMatrixTypeEditorUtilities.cpp, строка 6 · function

```
void FNiagaraEditorMatrixTypeUtilities::UpdateVariableWithDefaultValue(FNiagaraVariable & Variable) const
```

AST · строки 6–13

```
10 Вызывает checkf(Variable.GetType().GetStruct() == FNiagaraTypeDefinition::GetMatrix4Struct(), TEXT("Struct type not supported."))
11 Объявляет — FMatrix44f DefaultMatrix(FMatrix44f::Identity);
12 Вызывает Variable.SetData((uint8*)&DefaultMatrix)
```

<a id="sym-388931"></a>

## FNiagaraEditorMatrixTypeUtilities::CanProvideDefaultValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraMatrixTypeEditorUtilities.h, строка 14 · function

```
bool FNiagaraEditorMatrixTypeUtilities::CanProvideDefaultValue() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 14–14

```
14 Возвращает true
```

<a id="sym-388932"></a>

## FNiagaraEditorMatrixTypeUtilities::UpdateVariableWithDefaultValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraMatrixTypeEditorUtilities.h, строка 15 · prototype

```
void FNiagaraEditorMatrixTypeUtilities::UpdateVariableWithDefaultValue(FNiagaraVariable & Variable) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388930)

<a id="sym-388933"></a>

## SNiagaraVectorParameterEditorBase::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 16 · function

```
SNiagaraVectorParameterEditorBase::SLATE_BEGIN_ARGS(SNiagaraVectorParameterEditorBase)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-388934"></a>

## SNiagaraVectorParameterEditorBase::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 17 · prototype

```
SNiagaraVectorParameterEditorBase::SLATE_ARGUMENT(int32,ComponentCount)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-388935"></a>

## SNiagaraVectorParameterEditorBase::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 20 · function

```
void SNiagaraVectorParameterEditorBase::Construct(const FArguments & InArgs,EUnit DisplayUnit,const FNiagaraInputParameterCustomization & WidgetCustomization)
```

AST · строки 20–30

```
22 Вызывает SNiagaraParameterEditor::Construct(SNiagaraParameterEditor::FArguments() .MinimumDesiredWidth(DefaultInputSize * InArgs._ComponentCount) .MaximumDesiredWidth(DefaultInputSize * InArgs._ComponentCount))
26 Операция — ChildSlot [ ConstructVectorWidget(InArgs._ComponentCount, DisplayUnit, WidgetCustomization) ]
```

<a id="sym-388936"></a>

## SNiagaraVectorParameterEditorBase::CanChangeContinuously

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 32 · function

```
bool SNiagaraVectorParameterEditorBase::CanChangeContinuously() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–32

```
32 Возвращает true
```

<a id="sym-388937"></a>

## SNiagaraVectorParameterEditorBase::GetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 35 · prototype

```
float SNiagaraVectorParameterEditorBase::GetValue(int32 Index) const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-388938"></a>

## SNiagaraVectorParameterEditorBase::SetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 37 · prototype

```
void SNiagaraVectorParameterEditorBase::SetValue(int32 Index,float Value)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-388939"></a>

## SNiagaraVectorParameterEditorBase::CreateBaseArgs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 45 · function

```
TArgs SNiagaraVectorParameterEditorBase::CreateBaseArgs(EUnit DisplayUnit,const FNiagaraInputParameterCustomization & WidgetCustomization)
```

AST · строки 45–76

```
47 Объявляет — TOptional<TVector> MinValue;
48 Объявляет — TOptional<TVector> MaxValue;
49 Если (WidgetCustomization.bHasMinValue)
51   Записывает в MinValue значение TVector(WidgetCustomization.MinValue)
53 Если (WidgetCustomization.bHasMaxValue)
55   Записывает в MaxValue значение TVector(WidgetCustomization.MaxValue)
58 Возвращает TArgs() .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) .AllowSpin(true) .bColorAxisLabels(true) .SpinDelta(WidgetCustomization.bHasStepWidth ? WidgetCustomization.StepWidth : 0) .OnBeginSliderMovement(this, &SNiagaraVectorParameterEditorBase::BeginSliderMovement) .OnEndSliderMovement(this, &SNiagaraVectorParameterEditorBase::EndSliderMovement) .TypeInterface(MakeShareable(new TNumericUnitTypeInterface<float>(DisplayUnit))) .MinVector(MinValue) .MaxVector(MaxValue) .MinSliderVector(MinValue) .MaxSliderVector(MaxValue) .X(this, &SNiagaraVectorParameterEditorBase::GetValueInternal, 0) .OnXChanged(this, &SNiagaraVectorParameterEditorBase::ValueChanged, 0) .OnXCommitted(this, &SNiagaraVectorParameterEditorBase::ValueCommitted, 0) .Y(this, &SNiagaraVectorParameterEditorBase::GetValueInternal, 1) .OnYChanged(this, &SNiagaraVectorParameterEditorBase::ValueChanged, 1) .OnYCommitted(this, &SNiagaraVectorParameterEditorBase::ValueCommitted, 1)
```

<a id="sym-388940"></a>

## SNiagaraVectorParameterEditorBase::SetZArgs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 79 · function

```
void SNiagaraVectorParameterEditorBase::SetZArgs(TArguments & Args)
```

AST · строки 79–84

```
81 Вызывает Args.Z(this, &SNiagaraVectorParameterEditorBase::GetValueInternal, 2) .OnZChanged(this, &SNiagaraVectorParameterEditorBase::ValueChanged, 2) .OnZCommitted(this, &SNiagaraVectorParameterEditorBase::ValueCommitted, 2)
```

<a id="sym-388941"></a>

## SNiagaraVectorParameterEditorBase::SetWArgs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 87 · function

```
void SNiagaraVectorParameterEditorBase::SetWArgs(TArguments & Args)
```

AST · строки 87–92

```
89 Вызывает Args.W(this, &SNiagaraVectorParameterEditorBase::GetValueInternal, 3) .OnWChanged(this, &SNiagaraVectorParameterEditorBase::ValueChanged, 3) .OnWCommitted(this, &SNiagaraVectorParameterEditorBase::ValueCommitted, 3)
```

<a id="sym-388942"></a>

## SNiagaraVectorParameterEditorBase::ConstructVectorWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 94 · function

```
TSharedRef<SWidget> SNiagaraVectorParameterEditorBase::ConstructVectorWidget(int32 ChannelCount,EUnit DisplayUnit,const FNiagaraInputParameterCustomization & WidgetCustomization)
```

AST · строки 94–115

```
96 Если (ChannelCount == 2)
98   Объявляет — SNumericVectorInputBox2::FArguments Vector2Args = CreateBaseArgs<SNumericVectorInputBox2::FArguments, FVector2f>(DisplayUnit, WidgetCustomization);
99   Возвращает SArgumentNew(Vector2Args, SNumericVectorInputBox2)
101 Если (ChannelCount == 3)
103   Объявляет — SNumericVectorInputBox3::FArguments Vector3Args = CreateBaseArgs<SNumericVectorInputBox3::FArguments, FVector3f>(DisplayUnit, WidgetCustomization);
104   Вызывает SetZArgs(Vector3Args)
105   Возвращает SArgumentNew(Vector3Args, SNumericVectorInputBox3)
107 Если (ChannelCount == 4)
109   Объявляет — SNumericVectorInputBox4::FArguments Vector4Args = CreateBaseArgs<SNumericVectorInputBox4::FArguments, FVector4f>(DisplayUnit, WidgetCustomization);
110   Вызывает SetZArgs(Vector4Args)
111   Вызывает SetWArgs(Vector4Args)
112   Возвращает SArgumentNew(Vector4Args, SNumericVectorInputBox4)
114 Возвращает SNullWidget::NullWidget
```

<a id="sym-388943"></a>

## SNiagaraVectorParameterEditorBase::BeginSliderMovement

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 117 · function

```
void SNiagaraVectorParameterEditorBase::BeginSliderMovement()
```

Передаёт управление ExecuteOnBeginValueChange без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 117–120

```
119 Вызывает ExecuteOnBeginValueChange()
```

<a id="sym-388944"></a>

## SNiagaraVectorParameterEditorBase::EndSliderMovement

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 122 · function

```
void SNiagaraVectorParameterEditorBase::EndSliderMovement(float Value)
```

Передаёт управление ExecuteOnEndValueChange без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 122–125

```
124 Вызывает ExecuteOnEndValueChange()
```

<a id="sym-388945"></a>

## SNiagaraVectorParameterEditorBase::GetValueInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 127 · function

```
TOptional<float> SNiagaraVectorParameterEditorBase::GetValueInternal(int32 Index) const
```

AST · строки 127–130

```
129 Возвращает TOptional<float>(GetValue(Index))
```

<a id="sym-388946"></a>

## SNiagaraVectorParameterEditorBase::ValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 132 · function

```
void SNiagaraVectorParameterEditorBase::ValueChanged(float Value,int32 Index)
```

AST · строки 132–136

```
134 Вызывает SetValue(Index, Value)
135 Вызывает ExecuteOnValueChanged()
```

<a id="sym-388947"></a>

## SNiagaraVectorParameterEditorBase::ValueCommitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 138 · function

```
void SNiagaraVectorParameterEditorBase::ValueCommitted(float Value,ETextCommit::Type CommitInfo,int32 Index)
```

AST · строки 138–144

```
140 Если (CommitInfo == ETextCommit::OnEnter || CommitInfo == ETextCommit::OnUserMovedFocus)
142   Вызывает ValueChanged(Value, Index)
```

<a id="sym-388948"></a>

## SNiagaraVector2ParameterEditor::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 151 · function

```
SNiagaraVector2ParameterEditor::SLATE_BEGIN_ARGS(SNiagaraVector2ParameterEditor)
```

AST · строки 151–151

```
151 Пустое тело функции.
```

<a id="sym-388949"></a>

## SNiagaraVector2ParameterEditor::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 152 · prototype

```
SNiagaraVector2ParameterEditor::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-388950"></a>

## SNiagaraVector2ParameterEditor::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 154 · function

```
void SNiagaraVector2ParameterEditor::Construct(const FArguments & InArgs,EUnit DisplayUnit,const FNiagaraInputParameterCustomization & WidgetCustomization)
```

AST · строки 154–159

```
156 Вызывает SNiagaraVectorParameterEditorBase::Construct( SNiagaraVectorParameterEditorBase::FArguments() .ComponentCount(2), DisplayUnit, WidgetCustomization)
```

<a id="sym-388951"></a>

## SNiagaraVector2ParameterEditor::UpdateInternalValueFromStruct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 161 · function

```
void SNiagaraVector2ParameterEditor::UpdateInternalValueFromStruct(TSharedRef<FStructOnScope> Struct)
```

AST · строки 161–165

```
163 Вызывает checkf(Struct->GetStruct() == FNiagaraTypeDefinition::GetVec2Struct(), TEXT("Struct type not supported."))
164 Записывает в VectorValue значение *((FVector2f*)Struct->GetStructMemory())
```

<a id="sym-388952"></a>

## SNiagaraVector2ParameterEditor::UpdateStructFromInternalValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 167 · function

```
void SNiagaraVector2ParameterEditor::UpdateStructFromInternalValue(TSharedRef<FStructOnScope> Struct)
```

AST · строки 167–171

```
169 Вызывает checkf(Struct->GetStruct() == FNiagaraTypeDefinition::GetVec2Struct(), TEXT("Struct type not supported."))
170 Записывает в *((FVector2f*)Struct->GetStructMemory()) значение VectorValue
```

<a id="sym-388953"></a>

## SNiagaraVector2ParameterEditor::GetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 174 · function

```
float SNiagaraVector2ParameterEditor::GetValue(int32 Index) const
```

Возвращает результат индексирования VectorValue значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа VectorValue.

AST · строки 174–177

```
176 Возвращает VectorValue[Index]
```

<a id="sym-388954"></a>

## SNiagaraVector2ParameterEditor::SetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 179 · function

```
void SNiagaraVector2ParameterEditor::SetValue(int32 Index,float Value)
```

AST · строки 179–182

```
181 Записывает в VectorValue[Index] значение Value
```

<a id="sym-388955"></a>

## FNiagaraEditorVector2TypeUtilities::CreateParameterEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 188 · function

```
TSharedPtr<SNiagaraParameterEditor> FNiagaraEditorVector2TypeUtilities::CreateParameterEditor(const FNiagaraTypeDefinition & ParameterType,EUnit DisplayUnit,const FNiagaraInputParameterCustomization & WidgetCustomization) const
```

Возвращает результат SNew с аргументами SNiagaraVector2ParameterEditor, DisplayUnit, WidgetCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–191

```
190 Возвращает SNew(SNiagaraVector2ParameterEditor, DisplayUnit, WidgetCustomization)
```

<a id="sym-388956"></a>

## FNiagaraEditorVector2TypeUtilities::CanHandlePinDefaults

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 193 · function

```
bool FNiagaraEditorVector2TypeUtilities::CanHandlePinDefaults() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 193–196

```
195 Возвращает true
```

<a id="sym-388957"></a>

## FNiagaraEditorVector2TypeUtilities::GetPinDefaultStringFromValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 198 · function

```
FString FNiagaraEditorVector2TypeUtilities::GetPinDefaultStringFromValue(const FNiagaraVariable & AllocatedVariable) const
```

AST · строки 198–205

```
200 Вызывает checkf(AllocatedVariable.IsDataAllocated(), TEXT("Can not generate a default value string for an unallocated variable."))
203 Объявляет — FVector2f Value = AllocatedVariable.GetValue<FVector2f>();
204 Возвращает FString::Printf(TEXT("(X=%3.3f, Y=%3.3f)"), Value.X, Value.Y)
```

<a id="sym-388958"></a>

## FNiagaraEditorVector2TypeUtilities::SetValueFromPinDefaultString

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 207 · function

```
bool FNiagaraEditorVector2TypeUtilities::SetValueFromPinDefaultString(const FString & StringValue,FNiagaraVariable & Variable) const
```

AST · строки 207–216

```
209 Объявляет — FVector2f VectorValue = FVector2f::ZeroVector;
210 Если (VectorValue.InitFromString(StringValue) || !Variable.IsDataAllocated())
212   Вызывает Variable.SetValue<FVector2f>(VectorValue)
213   Возвращает true
215 Возвращает false
```

<a id="sym-388959"></a>

## FNiagaraEditorVector2TypeUtilities::GetSearchTextFromValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 218 · function

```
FText FNiagaraEditorVector2TypeUtilities::GetSearchTextFromValue(const FNiagaraVariable & AllocatedVariable) const
```

AST · строки 218–221

```
220 Возвращает FText::FromString(GetPinDefaultStringFromValue(AllocatedVariable))
```

<a id="sym-388960"></a>

## FNiagaraEditorVector2TypeUtilities::GetStackDisplayText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 223 · function

```
FText FNiagaraEditorVector2TypeUtilities::GetStackDisplayText(const FNiagaraVariable & Variable) const
```

AST · строки 223–227

```
225 Объявляет — FVector2f Value = Variable.GetValue<FVector2f>();
226 Возвращает FText::Format(FText::FromString("({0}, {1})"), Value.X, Value.Y)
```

<a id="sym-388961"></a>

## SNiagaraVector3ParameterEditor::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 232 · function

```
SNiagaraVector3ParameterEditor::SLATE_BEGIN_ARGS(SNiagaraVector3ParameterEditor)
```

AST · строки 232–232

```
232 Пустое тело функции.
```

<a id="sym-388962"></a>

## SNiagaraVector3ParameterEditor::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 233 · prototype

```
SNiagaraVector3ParameterEditor::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-388963"></a>

## SNiagaraVector3ParameterEditor::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 235 · function

```
void SNiagaraVector3ParameterEditor::Construct(const FArguments & InArgs,EUnit DisplayUnit,const FNiagaraInputParameterCustomization & WidgetCustomization)
```

AST · строки 235–240

```
237 Вызывает SNiagaraVectorParameterEditorBase::Construct( SNiagaraVectorParameterEditorBase::FArguments() .ComponentCount(3), DisplayUnit, WidgetCustomization)
```

<a id="sym-388964"></a>

## SNiagaraVector3ParameterEditor::UpdateInternalValueFromStruct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 242 · function

```
void SNiagaraVector3ParameterEditor::UpdateInternalValueFromStruct(TSharedRef<FStructOnScope> Struct)
```

AST · строки 242–246

```
244 Вызывает checkf(Struct->GetStruct() == FNiagaraTypeDefinition::GetVec3Struct() || Struct->GetStruct() == FNiagaraTypeDefinition::GetPositionStruct(), TEXT("Struct type not supported."))
245 Записывает в VectorValue значение *((FVector3f*)Struct->GetStructMemory())
```

<a id="sym-388965"></a>

## SNiagaraVector3ParameterEditor::UpdateStructFromInternalValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 248 · function

```
void SNiagaraVector3ParameterEditor::UpdateStructFromInternalValue(TSharedRef<FStructOnScope> Struct)
```

AST · строки 248–252

```
250 Вызывает checkf(Struct->GetStruct() == FNiagaraTypeDefinition::GetVec3Struct() || Struct->GetStruct() == FNiagaraTypeDefinition::GetPositionStruct(), TEXT("Struct type not supported."))
251 Записывает в *((FVector3f*)Struct->GetStructMemory()) значение VectorValue
```

<a id="sym-388966"></a>

## SNiagaraVector3ParameterEditor::GetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 255 · function

```
float SNiagaraVector3ParameterEditor::GetValue(int32 Index) const
```

Возвращает результат индексирования VectorValue значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа VectorValue.

AST · строки 255–258

```
257 Возвращает VectorValue[Index]
```

<a id="sym-388967"></a>

## SNiagaraVector3ParameterEditor::SetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 260 · function

```
void SNiagaraVector3ParameterEditor::SetValue(int32 Index,float Value)
```

AST · строки 260–263

```
262 Записывает в VectorValue[Index] значение Value
```

<a id="sym-388968"></a>

## FNiagaraEditorVector3TypeUtilities::CreateParameterEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 269 · function

```
TSharedPtr<SNiagaraParameterEditor> FNiagaraEditorVector3TypeUtilities::CreateParameterEditor(const FNiagaraTypeDefinition & ParameterType,EUnit DisplayUnit,const FNiagaraInputParameterCustomization & WidgetCustomization) const
```

Возвращает результат SNew с аргументами SNiagaraVector3ParameterEditor, DisplayUnit, WidgetCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 269–272

```
271 Возвращает SNew(SNiagaraVector3ParameterEditor, DisplayUnit, WidgetCustomization)
```

<a id="sym-388969"></a>

## FNiagaraEditorVector3TypeUtilities::CanHandlePinDefaults

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 274 · function

```
bool FNiagaraEditorVector3TypeUtilities::CanHandlePinDefaults() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 274–277

```
276 Возвращает true
```

<a id="sym-388970"></a>

## FNiagaraEditorVector3TypeUtilities::GetPinDefaultStringFromValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 279 · function

```
FString FNiagaraEditorVector3TypeUtilities::GetPinDefaultStringFromValue(const FNiagaraVariable & AllocatedVariable) const
```

AST · строки 279–286

```
281 Вызывает checkf(AllocatedVariable.IsDataAllocated(), TEXT("Can not generate a default value string for an unallocated variable."))
284 Объявляет — FVector3f Value = AllocatedVariable.GetValue<FVector3f>();
285 Возвращает FString::Printf(TEXT("%3.3f,%3.3f,%3.3f"), Value.X, Value.Y, Value.Z)
```

<a id="sym-388971"></a>

## FNiagaraEditorVector3TypeUtilities::SetValueFromPinDefaultString

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 288 · function

```
bool FNiagaraEditorVector3TypeUtilities::SetValueFromPinDefaultString(const FString & StringValue,FNiagaraVariable & Variable) const
```

AST · строки 288–298

```
291 Объявляет — FVector3f Value = FVector3f::ZeroVector;
292 Если (FDefaultValueHelper::ParseVector(StringValue, Value) || !Variable.IsDataAllocated())
294   Вызывает Variable.SetValue<FVector3f>((FVector3f)Value)
295   Возвращает true
297 Возвращает false
```

<a id="sym-388972"></a>

## FNiagaraEditorVector3TypeUtilities::GetSearchTextFromValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 300 · function

```
FText FNiagaraEditorVector3TypeUtilities::GetSearchTextFromValue(const FNiagaraVariable & AllocatedVariable) const
```

AST · строки 300–303

```
302 Возвращает FText::FromString(GetPinDefaultStringFromValue(AllocatedVariable))
```

<a id="sym-388973"></a>

## FNiagaraEditorVector3TypeUtilities::GetStackDisplayText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 305 · function

```
FText FNiagaraEditorVector3TypeUtilities::GetStackDisplayText(const FNiagaraVariable & Variable) const
```

AST · строки 305–309

```
307 Объявляет — FVector3f Value = Variable.GetValue<FVector3f>();
308 Возвращает FText::Format(FText::FromString("({0}, {1}, {2})"), Value.X, Value.Y, Value.Z)
```

<a id="sym-388974"></a>

## SNiagaraVector4ParameterEditor::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 314 · function

```
SNiagaraVector4ParameterEditor::SLATE_BEGIN_ARGS(SNiagaraVector4ParameterEditor)
```

AST · строки 314–314

```
314 Пустое тело функции.
```

<a id="sym-388975"></a>

## SNiagaraVector4ParameterEditor::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 315 · prototype

```
SNiagaraVector4ParameterEditor::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-388976"></a>

## SNiagaraVector4ParameterEditor::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 317 · function

```
void SNiagaraVector4ParameterEditor::Construct(const FArguments & InArgs,EUnit DisplayUnit,const FNiagaraInputParameterCustomization & WidgetCustomization)
```

AST · строки 317–322

```
319 Вызывает SNiagaraVectorParameterEditorBase::Construct( SNiagaraVectorParameterEditorBase::FArguments() .ComponentCount(4), DisplayUnit, WidgetCustomization)
```

<a id="sym-388977"></a>

## SNiagaraVector4ParameterEditor::UpdateInternalValueFromStruct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 324 · function

```
void SNiagaraVector4ParameterEditor::UpdateInternalValueFromStruct(TSharedRef<FStructOnScope> Struct)
```

AST · строки 324–328

```
326 Вызывает checkf(Struct->GetStruct() == FNiagaraTypeDefinition::GetVec4Struct(), TEXT("Struct type not supported."))
327 Записывает в VectorValue значение *((FVector4f*)Struct->GetStructMemory())
```

<a id="sym-388978"></a>

## SNiagaraVector4ParameterEditor::UpdateStructFromInternalValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 330 · function

```
void SNiagaraVector4ParameterEditor::UpdateStructFromInternalValue(TSharedRef<FStructOnScope> Struct)
```

AST · строки 330–334

```
332 Вызывает checkf(Struct->GetStruct() == FNiagaraTypeDefinition::GetVec4Struct(), TEXT("Struct type not supported."))
333 Записывает в *((FVector4f*)Struct->GetStructMemory()) значение VectorValue
```

<a id="sym-388979"></a>

## SNiagaraVector4ParameterEditor::GetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 337 · function

```
float SNiagaraVector4ParameterEditor::GetValue(int32 Index) const
```

Возвращает результат индексирования VectorValue значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа VectorValue.

AST · строки 337–340

```
339 Возвращает VectorValue[Index]
```

<a id="sym-388980"></a>

## SNiagaraVector4ParameterEditor::SetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 342 · function

```
void SNiagaraVector4ParameterEditor::SetValue(int32 Index,float Value)
```

AST · строки 342–345

```
344 Записывает в VectorValue[Index] значение Value
```

<a id="sym-388981"></a>

## FNiagaraEditorVector4TypeUtilities::CreateParameterEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 351 · function

```
TSharedPtr<SNiagaraParameterEditor> FNiagaraEditorVector4TypeUtilities::CreateParameterEditor(const FNiagaraTypeDefinition & ParameterType,EUnit DisplayUnit,const FNiagaraInputParameterCustomization & WidgetCustomization) const
```

Возвращает результат SNew с аргументами SNiagaraVector4ParameterEditor, DisplayUnit, WidgetCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 351–354

```
353 Возвращает SNew(SNiagaraVector4ParameterEditor, DisplayUnit, WidgetCustomization)
```

<a id="sym-388982"></a>

## FNiagaraEditorVector4TypeUtilities::CanHandlePinDefaults

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 356 · function

```
bool FNiagaraEditorVector4TypeUtilities::CanHandlePinDefaults() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 356–359

```
358 Возвращает true
```

<a id="sym-388983"></a>

## FNiagaraEditorVector4TypeUtilities::GetPinDefaultStringFromValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 361 · function

```
FString FNiagaraEditorVector4TypeUtilities::GetPinDefaultStringFromValue(const FNiagaraVariable & AllocatedVariable) const
```

AST · строки 361–367

```
363 Вызывает checkf(AllocatedVariable.IsDataAllocated(), TEXT("Can not generate a default value string for an unallocated variable."))
365 Объявляет — FVector4f Value = AllocatedVariable.GetValue<FVector4f>();
366 Возвращает FString::Printf(TEXT("%3.3f,%3.3f,%3.3f,%3.3f"), Value.X, Value.Y, Value.Z, Value.W)
```

<a id="sym-388984"></a>

## FNiagaraEditorVector4TypeUtilities::SetValueFromPinDefaultString

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 369 · function

```
bool FNiagaraEditorVector4TypeUtilities::SetValueFromPinDefaultString(const FString & StringValue,FNiagaraVariable & Variable) const
```

AST · строки 369–379

```
372 Объявляет — FVector4f Value(0, 0, 0, 0);
373 Если (FDefaultValueHelper::ParseVector4(StringValue, Value) || !Variable.IsDataAllocated())
375   Вызывает Variable.SetValue<FVector4f>(Value)
376   Возвращает true
378 Возвращает false
```

<a id="sym-388985"></a>

## FNiagaraEditorVector4TypeUtilities::GetSearchTextFromValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 382 · function

```
FText FNiagaraEditorVector4TypeUtilities::GetSearchTextFromValue(const FNiagaraVariable & AllocatedVariable) const
```

AST · строки 382–385

```
384 Возвращает FText::FromString(GetPinDefaultStringFromValue(AllocatedVariable))
```

<a id="sym-388986"></a>

## FNiagaraEditorVector4TypeUtilities::GetStackDisplayText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 387 · function

```
FText FNiagaraEditorVector4TypeUtilities::GetStackDisplayText(const FNiagaraVariable & Variable) const
```

AST · строки 387–391

```
389 Объявляет — FVector4f Value = Variable.GetValue<FVector4f>();
390 Возвращает FText::Format(FText::FromString("({0}, {1}, {2}, {3})"), Value.X, Value.Y, Value.Z, Value.W)
```

<a id="sym-388987"></a>

## SNiagaraQuatParameterEditor::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 396 · function

```
SNiagaraQuatParameterEditor::SLATE_BEGIN_ARGS(SNiagaraQuatParameterEditor)
```

AST · строки 396–396

```
396 Пустое тело функции.
```

<a id="sym-388988"></a>

## SNiagaraQuatParameterEditor::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 397 · prototype

```
SNiagaraQuatParameterEditor::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-388989"></a>

## SNiagaraQuatParameterEditor::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 399 · function

```
void SNiagaraQuatParameterEditor::Construct(const FArguments & InArgs,EUnit DisplayUnit,const FNiagaraInputParameterCustomization & WidgetCustomization)
```

AST · строки 399–404

```
401 Вызывает SNiagaraVectorParameterEditorBase::Construct( SNiagaraVectorParameterEditorBase::FArguments() .ComponentCount(4), DisplayUnit, WidgetCustomization)
```

<a id="sym-388990"></a>

## SNiagaraQuatParameterEditor::UpdateInternalValueFromStruct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 406 · function

```
void SNiagaraQuatParameterEditor::UpdateInternalValueFromStruct(TSharedRef<FStructOnScope> Struct)
```

AST · строки 406–410

```
408 Вызывает checkf(Struct->GetStruct() == FNiagaraTypeDefinition::GetQuatStruct(), TEXT("Struct type not supported."))
409 Записывает в VectorValue значение *((FQuat4f*)Struct->GetStructMemory())
```

<a id="sym-388991"></a>

## SNiagaraQuatParameterEditor::UpdateStructFromInternalValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 412 · function

```
void SNiagaraQuatParameterEditor::UpdateStructFromInternalValue(TSharedRef<FStructOnScope> Struct)
```

AST · строки 412–416

```
414 Вызывает checkf(Struct->GetStruct() == FNiagaraTypeDefinition::GetQuatStruct(), TEXT("Struct type not supported."))
415 Записывает в *((FQuat4f*)Struct->GetStructMemory()) значение VectorValue
```

<a id="sym-388992"></a>

## SNiagaraQuatParameterEditor::GetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 419 · function

```
float SNiagaraQuatParameterEditor::GetValue(int32 Index) const
```

AST · строки 419–433

```
421 Выбор ветви — switch (Index)
423   Ветка 0
424     Возвращает VectorValue.X
425   Ветка 1
426     Возвращает VectorValue.Y
427   Ветка 2
428     Возвращает VectorValue.Z
429   Ветка 3
430     Возвращает VectorValue.W
432 Возвращает 0.0f
```

<a id="sym-388993"></a>

## SNiagaraQuatParameterEditor::SetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 435 · function

```
void SNiagaraQuatParameterEditor::SetValue(int32 Index,float Value)
```

AST · строки 435–452

```
437 Выбор ветви — switch (Index)
439   Ветка 0
440     Записывает в VectorValue.X значение Value
441     Выходит из ближайшего цикла или switch — break;
442   Ветка 1
443     Записывает в VectorValue.Y значение Value
444     Выходит из ближайшего цикла или switch — break;
445   Ветка 2
446     Записывает в VectorValue.Z значение Value
447     Выходит из ближайшего цикла или switch — break;
448   Ветка 3
449     Записывает в VectorValue.W значение Value
450     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-388994"></a>

## FNiagaraEditorQuatTypeUtilities::CreateParameterEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 458 · function

```
TSharedPtr<SNiagaraParameterEditor> FNiagaraEditorQuatTypeUtilities::CreateParameterEditor(const FNiagaraTypeDefinition & ParameterType,EUnit DisplayUnit,const FNiagaraInputParameterCustomization & WidgetCustomization) const
```

Возвращает результат SNew с аргументами SNiagaraQuatParameterEditor, DisplayUnit, WidgetCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 458–461

```
460 Возвращает SNew(SNiagaraQuatParameterEditor, DisplayUnit, WidgetCustomization)
```

<a id="sym-388995"></a>

## FNiagaraEditorQuatTypeUtilities::CanHandlePinDefaults

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 463 · function

```
bool FNiagaraEditorQuatTypeUtilities::CanHandlePinDefaults() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 463–466

```
465 Возвращает true
```

<a id="sym-388996"></a>

## FNiagaraEditorQuatTypeUtilities::GetPinDefaultStringFromValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 468 · function

```
FString FNiagaraEditorQuatTypeUtilities::GetPinDefaultStringFromValue(const FNiagaraVariable & AllocatedVariable) const
```

AST · строки 468–474

```
470 Вызывает checkf(AllocatedVariable.IsDataAllocated(), TEXT("Can not generate a default value string for an unallocated variable."))
472 Объявляет — FQuat4f Value = AllocatedVariable.GetValue<FQuat4f>();
473 Возвращает FString::Printf(TEXT("%3.3f,%3.3f,%3.3f,%3.3f"), Value.X, Value.Y, Value.Z, Value.W)
```

<a id="sym-388997"></a>

## FNiagaraEditorQuatTypeUtilities::SetValueFromPinDefaultString

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 476 · function

```
bool FNiagaraEditorQuatTypeUtilities::SetValueFromPinDefaultString(const FString & StringValue,FNiagaraVariable & Variable) const
```

AST · строки 476–487

```
479 Объявляет — FVector4f Value(0, 0, 0, 0);
480 Если (FDefaultValueHelper::ParseVector4(StringValue, Value) || !Variable.IsDataAllocated())
482   Объявляет — FQuat4f Quat(Value.X, Value.Y, Value.Z, Value.W);
483   Вызывает Variable.SetValue<FQuat4f>(Quat)
484   Возвращает true
486 Возвращает false
```

<a id="sym-388998"></a>

## FNiagaraEditorQuatTypeUtilities::GetSearchTextFromValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 489 · function

```
FText FNiagaraEditorQuatTypeUtilities::GetSearchTextFromValue(const FNiagaraVariable & AllocatedVariable) const
```

AST · строки 489–492

```
491 Возвращает FText::FromString(GetPinDefaultStringFromValue(AllocatedVariable))
```

<a id="sym-388999"></a>

## FNiagaraEditorQuatTypeUtilities::GetStackDisplayText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 494 · function

```
FText FNiagaraEditorQuatTypeUtilities::GetStackDisplayText(const FNiagaraVariable & Variable) const
```

AST · строки 494–498

```
496 Объявляет — FQuat4f Value = Variable.GetValue<FQuat4f>();
497 Возвращает FText::Format(FText::FromString("({0}, {1}, {2}, {3})"), Value.X, Value.Y, Value.Z, Value.W)
```

<a id="sym-389000"></a>

## FNiagaraEditorQuatTypeUtilities::UpdateVariableWithDefaultValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 500 · function

```
void FNiagaraEditorQuatTypeUtilities::UpdateVariableWithDefaultValue(FNiagaraVariable & Variable) const
```

AST · строки 500–504

```
502 Вызывает checkf(Variable.GetType().GetStruct() == FNiagaraTypeDefinition::GetQuatStruct(), TEXT("Struct type not supported."))
503 Вызывает Variable.SetValue<FQuat4f>(FQuat4f(0, 0, 0, 1))
```

