# Записи 507001–508000

[По модулям](README.md) · [Предыдущий том](symbols-0507.md) · [Следующий том](symbols-0509.md)

<a id="sym-507001"></a>

## UMovieSceneCinePrestreamingTrack::UMovieSceneCinePrestreamingTrack

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/Public/Tracks/MovieSceneCinePrestreamingTrack.h, строка 20 · prototype

```
UMovieSceneCinePrestreamingTrack::UMovieSceneCinePrestreamingTrack(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0507.md#sym-506978)

<a id="sym-507002"></a>

## UMovieSceneCinePrestreamingTrack::IsEmpty

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/Public/Tracks/MovieSceneCinePrestreamingTrack.h, строка 23 · prototype

```
bool UMovieSceneCinePrestreamingTrack::IsEmpty() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506979)

Комментарий исходника

```
UMovieSceneTrack interface
```

<a id="sym-507003"></a>

## UMovieSceneCinePrestreamingTrack::AddSection

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/Public/Tracks/MovieSceneCinePrestreamingTrack.h, строка 24 · prototype

```
void UMovieSceneCinePrestreamingTrack::AddSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-0507.md#sym-506980)

<a id="sym-507004"></a>

## UMovieSceneCinePrestreamingTrack::RemoveSection

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/Public/Tracks/MovieSceneCinePrestreamingTrack.h, строка 25 · prototype

```
void UMovieSceneCinePrestreamingTrack::RemoveSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-0507.md#sym-506981)

<a id="sym-507005"></a>

## UMovieSceneCinePrestreamingTrack::RemoveSectionAt

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/Public/Tracks/MovieSceneCinePrestreamingTrack.h, строка 26 · prototype

```
void UMovieSceneCinePrestreamingTrack::RemoveSectionAt(int32 SectionIndex)
```

[Разбор связанной реализации](symbols-0507.md#sym-506982)

<a id="sym-507006"></a>

## UMovieSceneCinePrestreamingTrack::SupportsType

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/Public/Tracks/MovieSceneCinePrestreamingTrack.h, строка 27 · prototype

```
bool UMovieSceneCinePrestreamingTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-0507.md#sym-506983)

<a id="sym-507007"></a>

## UMovieSceneCinePrestreamingTrack::CreateNewSection

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/Public/Tracks/MovieSceneCinePrestreamingTrack.h, строка 28 · prototype

```
UMovieSceneSection * UMovieSceneCinePrestreamingTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-0507.md#sym-506984)

<a id="sym-507008"></a>

## UMovieSceneCinePrestreamingTrack::GetAllSections

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/Public/Tracks/MovieSceneCinePrestreamingTrack.h, строка 29 · prototype

```
const TArray<UMovieSceneSection * > & UMovieSceneCinePrestreamingTrack::GetAllSections() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506985)

<a id="sym-507009"></a>

## UMovieSceneCinePrestreamingTrack::HasSection

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/Public/Tracks/MovieSceneCinePrestreamingTrack.h, строка 30 · prototype

```
bool UMovieSceneCinePrestreamingTrack::HasSection(const UMovieSceneSection & Section) const
```

[Разбор связанной реализации](symbols-0507.md#sym-506986)

<a id="sym-507010"></a>

## UMovieSceneCinePrestreamingTrack::SupportsMultipleRows

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/Public/Tracks/MovieSceneCinePrestreamingTrack.h, строка 31 · function

```
bool UMovieSceneCinePrestreamingTrack::SupportsMultipleRows() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–31

```
31 Возвращает true
```

<a id="sym-507011"></a>

## UMovieSceneCinePrestreamingTrack::GetDefaultDisplayName

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/Public/Tracks/MovieSceneCinePrestreamingTrack.h, строка 34 · prototype

```
FText UMovieSceneCinePrestreamingTrack::GetDefaultDisplayName() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506987)

<a id="sym-507012"></a>

## UCinePrestreamingDebugRender::UCinePrestreamingDebugRender

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/CinePrestreamingDebugRender.cpp, строка 7 · function

```
UCinePrestreamingDebugRender::UCinePrestreamingDebugRender()
```

AST · строки 7–14

```
8 Инициализирует — : UMoviePipelineDeferredPassBase() , VirtualTextureDebugMode(EVirtualTextureVisualizationMode::PendingMips) , PreviousMode(EVirtualTextureVisualizationMode::None)
12 Записывает в PassIdentifier значение FMoviePipelinePassIdentifier("VirtualTexturePendingMips")
13 Вызывает AdditionalPostProcessMaterials.Reset()
```

<a id="sym-507013"></a>

## UCinePrestreamingDebugRender::GetDisplayText

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/CinePrestreamingDebugRender.cpp, строка 17 · function

```
FText UCinePrestreamingDebugRender::GetDisplayText() const
```

AST · строки 17–20

```
19 Возвращает NSLOCTEXT("MovieRenderPipeline", "DeferredBasePassSetting_DisplayName_VTPendingMips", "Deferred Rendering (VT Debug)")
```

<a id="sym-507014"></a>

## UCinePrestreamingDebugRender::SetupImpl

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/CinePrestreamingDebugRender.cpp, строка 23 · function

```
void UCinePrestreamingDebugRender::SetupImpl(const MoviePipeline::FMoviePipelineRenderPassInitSettings & InPassInitSettings)
```

AST · строки 23–28

```
25 Вызывает Super::SetupImpl(InPassInitSettings)
27 Записывает в PreviousMode значение GetVirtualTextureVisualizationData().SetModeUsingConsoleCommand(VirtualTextureDebugMode)
```

<a id="sym-507015"></a>

## UCinePrestreamingDebugRender::TeardownImpl

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/CinePrestreamingDebugRender.cpp, строка 30 · function

```
void UCinePrestreamingDebugRender::TeardownImpl()
```

AST · строки 30–35

```
32 Вызывает Super::TeardownImpl()
34 Вызывает GetVirtualTextureVisualizationData().SetModeUsingConsoleCommand(PreviousMode)
```

<a id="sym-507016"></a>

## UCinePrestreamingDebugRender::GetViewShowFlags

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/CinePrestreamingDebugRender.cpp, строка 37 · function

```
void UCinePrestreamingDebugRender::GetViewShowFlags(FEngineShowFlags & OutShowFlag,EViewModeIndex & OutViewModeIndex) const
```

AST · строки 37–44

```
39 Объявляет — const bool bVisualizeVirtualTexture = VirtualTextureDebugMode != EVirtualTextureVisualizationMode::None;
41 Записывает в OutShowFlag значение FEngineShowFlags(EShowFlagInitMode::ESFIM_Game)
42 Вызывает OutShowFlag.SetVisualizeVirtualTexture(bVisualizeVirtualTexture)
43 Записывает в OutViewModeIndex значение bVisualizeVirtualTexture ? EViewModeIndex::VMI_VisualizeVirtualTexture : EViewModeIndex::VMI_Lit
```

<a id="sym-507017"></a>

## UCinePrestreamingDebugRender::UCinePrestreamingDebugRender

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/CinePrestreamingDebugRender.h, строка 16 · prototype

```
UCinePrestreamingDebugRender::UCinePrestreamingDebugRender()
```

[Разбор связанной реализации](symbols-0508.md#sym-507012)

<a id="sym-507018"></a>

## UCinePrestreamingDebugRender::SetupImpl

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/CinePrestreamingDebugRender.h, строка 18 · prototype

```
void UCinePrestreamingDebugRender::SetupImpl(const MoviePipeline::FMoviePipelineRenderPassInitSettings & InPassInitSettings)
```

[Разбор связанной реализации](symbols-0508.md#sym-507014)

<a id="sym-507019"></a>

## UCinePrestreamingDebugRender::TeardownImpl

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/CinePrestreamingDebugRender.h, строка 19 · prototype

```
void UCinePrestreamingDebugRender::TeardownImpl()
```

[Разбор связанной реализации](symbols-0508.md#sym-507015)

<a id="sym-507020"></a>

## UCinePrestreamingDebugRender::GetDisplayText

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/CinePrestreamingDebugRender.h, строка 21 · prototype

```
FText UCinePrestreamingDebugRender::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0508.md#sym-507013)

<a id="sym-507021"></a>

## UCinePrestreamingDebugRender::GetViewShowFlags

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/CinePrestreamingDebugRender.h, строка 23 · prototype

```
void UCinePrestreamingDebugRender::GetViewShowFlags(FEngineShowFlags & OutShowFlag,EViewModeIndex & OutViewModeIndex) const
```

[Разбор связанной реализации](symbols-0508.md#sym-507016)

<a id="sym-507022"></a>

## UCinePrestreamingDebugRender::GetOutputFileSortingOrder

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/CinePrestreamingDebugRender.h, строка 24 · function

```
int32 UCinePrestreamingDebugRender::GetOutputFileSortingOrder() const
```

AST · строки 24–24

```
24 Возвращает 2
```

<a id="sym-507023"></a>

## FCinePrestreamingEditorModule::StartupModule

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/CinePrestreamingEditorModule.cpp, строка 11 · function

```
void FCinePrestreamingEditorModule::StartupModule()
```

Передаёт управление RegisterTrackEditors без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 11–14

```
13 Вызывает RegisterTrackEditors()
```

<a id="sym-507024"></a>

## FCinePrestreamingEditorModule::ShutdownModule

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/CinePrestreamingEditorModule.cpp, строка 16 · function

```
void FCinePrestreamingEditorModule::ShutdownModule()
```

Передаёт управление UnregisterTrackEditors без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает UnregisterTrackEditors()
```

<a id="sym-507025"></a>

## FCinePrestreamingEditorModule::RegisterTrackEditors

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/CinePrestreamingEditorModule.cpp, строка 21 · function

```
void FCinePrestreamingEditorModule::RegisterTrackEditors()
```

AST · строки 21–25

```
23 Объявляет — ISequencerModule& SequencerModule = FModuleManager::LoadModuleChecked<ISequencerModule>("Sequencer");
24 Записывает в CinePrestreamingCreateEditorHandle значение SequencerModule.RegisterTrackEditor(FOnCreateTrackEditor::CreateStatic(&FCinePrestreamingTrackEditor::CreateTrackEditor))
```

<a id="sym-507026"></a>

## FCinePrestreamingEditorModule::UnregisterTrackEditors

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/CinePrestreamingEditorModule.cpp, строка 27 · function

```
void FCinePrestreamingEditorModule::UnregisterTrackEditors()
```

AST · строки 27–34

```
29 Объявляет — ISequencerModule* SequencerModule = FModuleManager::GetModulePtr<ISequencerModule>("Sequencer");
30 Если (SequencerModule)
32   Вызывает SequencerModule->UnRegisterTrackEditor(CinePrestreamingCreateEditorHandle)
```

<a id="sym-507027"></a>

## UCinePrestreamingEditorSubsystem::CreatePackagesFromGeneratedData

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/CinePrestreamingEditorSubsystem.cpp, строка 12 · function

```
void UCinePrestreamingEditorSubsystem::CreatePackagesFromGeneratedData(TArray<FMoviePipelineCinePrestreamingGeneratedData> & InOutData)
```

AST · строки 12–55

```
14 Перебор — for (FMoviePipelineCinePrestreamingGeneratedData& Data : InOutData)
16   Объявляет — const FString FixedAssetName = ObjectTools::SanitizeObjectName(Data.AssetName);
17   Объявляет — FString NewPackageName = FPackageName::GetLongPackagePath(Data.PackagePath) + TEXT("/") + FixedAssetName;
19   Записывает в NewPackageName значение UPackageTools::SanitizePackageName(NewPackageName)
21   Объявляет — FText OutErrorReason;
22   Если (!FPackageName::IsValidLongPackageName(NewPackageName, false, &OutErrorReason))
24     Переходит к следующей итерации — continue;
27   Если (UPackage* OldPackage = FindObject<UPackage>(nullptr, *NewPackageName))
29     Объявляет — FName UniqueName = MakeUniqueObjectName(GetTransientPackage(), UPackage::StaticClass(), "DEAD_CinePrestreamingSettingAsset");
30     Вызывает OldPackage->Rename(*UniqueName.ToString())
31     Вызывает OldPackage->SetFlags(RF_Transient)
34   Объявляет — UPackage* NewPackage = CreatePackage(*NewPackageName);
37   Вызывает LoadPackage(NewPackage, *NewPackageName, LOAD_None)
40   Объявляет — UCinePrestreamingData* NewPrestreamingData = Cast<UCinePrestreamingData>(StaticDuplicateObject(Data.StreamingData, NewPackage, FName(*FixedAssetName), RF_NoFlags));
41   Вызывает NewPrestreamingData->SetFlags(RF_Public | RF_Transactional | RF_Standalone)
42   Вызывает NewPrestreamingData->MarkPackageDirty()
44   Записывает в Data.StreamingData значение NewPrestreamingData
47   Вызывает FAssetRegistryModule::AssetCreated(NewPrestreamingData)
50   Объявляет — TArray<UPackage*> Packages;
51   Вызывает Packages.Add(NewPrestreamingData->GetOutermost())
53   Вызывает UEditorLoadingAndSavingUtils::SavePackages(Packages, true)
```

<a id="sym-507028"></a>

## CinePrestreamingGraphNode::GetShowFlagsToDisable

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/CinePrestreamingGraphNode.cpp, строка 33 · function

```
const TArray<FString> & CinePrestreamingGraphNode::GetShowFlagsToDisable()
```

Границы Ctags · строки 33–48

```
35 Объявляет — static const TArray<FString> Flags = { TEXT("ShowFlag.PostProcessing"), TEXT("ShowFlag.Lighting"), TEXT("ShowFlag.Atmosphere"), TEXT("ShowFlag.VolumetricFog"), TEXT("ShowFlag.VolumetricLightmap"), TEXT("ShowFlag.LumenGlobalIllumination"), TEXT("ShowFlag.LumenReflections"), TEXT("ShowFlag.AmbientOcclusion"), TEXT("ShowFlag.DistanceFieldAO"), };
47 Возвращает Flags
```

<a id="sym-507029"></a>

## UCinePrestreamingGraphNode::UCinePrestreamingGraphNode

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/CinePrestreamingGraphNode.cpp, строка 51 · function

```
UCinePrestreamingGraphNode::UCinePrestreamingGraphNode()
```

AST · строки 51–54

```
53 Записывает в PackageDirectory.Path значение TEXT("/Game/Cinematics/Prestreaming/{sequence_name}/{shot_name}/")
```

<a id="sym-507030"></a>

## UCinePrestreamingGraphNode::GetNodeTitle

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/CinePrestreamingGraphNode.cpp, строка 58 · function

```
FText UCinePrestreamingGraphNode::GetNodeTitle(const bool bGetDescriptive) const
```

Возвращает результат NSLOCTEXT с аргументами "MovieGraphNodes", "CinePrestreamingGraphNode_Title", "Prestreaming Recorder". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает NSLOCTEXT("MovieGraphNodes", "CinePrestreamingGraphNode_Title", "Prestreaming Recorder")
```

<a id="sym-507031"></a>

## UCinePrestreamingGraphNode::GetMenuCategory

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/CinePrestreamingGraphNode.cpp, строка 63 · function

```
FText UCinePrestreamingGraphNode::GetMenuCategory() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieGraphNodes", "FileOutput_Category", "Output Type". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает NSLOCTEXT("MovieGraphNodes", "FileOutput_Category", "Output Type")
```

<a id="sym-507032"></a>

## UCinePrestreamingGraphNode::GetKeywords

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/CinePrestreamingGraphNode.cpp, строка 68 · function

```
FText UCinePrestreamingGraphNode::GetKeywords() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieGraphNodes", "CinePrestreamingGraphNode_Keywords", "prestreaming virtual texture nanite streaming". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает NSLOCTEXT("MovieGraphNodes", "CinePrestreamingGraphNode_Keywords", "prestreaming virtual texture nanite streaming")
```

<a id="sym-507033"></a>

## UCinePrestreamingGraphNode::GetNodeTitleColor

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/CinePrestreamingGraphNode.cpp, строка 73 · function

```
FLinearColor UCinePrestreamingGraphNode::GetNodeTitleColor() const
```

Возвращает результат FLinearColor с аргументами 0.047f, 0.654f, 0.537f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–77

```
76 Возвращает FLinearColor(0.047f, 0.654f, 0.537f)
```

<a id="sym-507034"></a>

## UCinePrestreamingGraphNode::GetBranchRestriction

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/CinePrestreamingGraphNode.cpp, строка 81 · function

```
EMovieGraphBranchRestriction UCinePrestreamingGraphNode::GetBranchRestriction() const
```

AST · строки 81–85

```
84 Возвращает EMovieGraphBranchRestriction::Globals
```

<a id="sym-507035"></a>

## UCinePrestreamingGraphNode::OnReceiveImageDataImpl

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/CinePrestreamingGraphNode.cpp, строка 87 · function

```
void UCinePrestreamingGraphNode::OnReceiveImageDataImpl(UMovieGraphPipeline * InPipeline,UE::MovieGraph::FMovieGraphOutputMergerFrame * InRawFrameData,const TSet<FMovieGraphRenderDataIdentifier> & InMask)
```

AST · строки 87–116

```
93 Если (!ActivePipeline.IsValid())
95   Записывает в ActivePipeline значение InPipeline
96   Записывает в PrevActiveShotIndex значение -1
97   Записывает в bShowFlagsDisabled значение false
100   Вызывает SegmentData.Reset()
101   Вызывает SegmentData.AddDefaulted(InPipeline->GetActiveShotList().Num())
103   Если (bDisableAdvanceRenderFeatures)
105     Перебор — for (const FString& Flag : CinePrestreamingGraphNode::GetShowFlagsToDisable())
107       Вызывает UKismetSystemLibrary::ExecuteConsoleCommand(nullptr, Flag + TEXT(" 0"), nullptr)
109     Записывает в bShowFlagsDisabled значение true
113   Записывает в BeginFrameDelegate значение FCoreDelegates::OnBeginFrame.AddLambda([this]() { OnBeginFrame_GameThread(); })
114   Записывает в EndFrameRTDelegate значение FCoreDelegates::OnEndFrameRT.AddLambda([this]() { OnEndFrame_RenderThread(); })
```

<a id="sym-507036"></a>

## UCinePrestreamingGraphNode::OnReceiveImageDataImpl::__anon4d1097570102

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/CinePrestreamingGraphNode.cpp, строка 113 · function

```
UCinePrestreamingGraphNode::OnReceiveImageDataImpl::__anon4d1097570102()
```

Лямбда AST · строки 113–113

```
113 Захват лямбды — [this]
113 Вызывает OnBeginFrame_GameThread()
```

<a id="sym-507037"></a>

## UCinePrestreamingGraphNode::OnReceiveImageDataImpl::__anon4d1097570202

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/CinePrestreamingGraphNode.cpp, строка 114 · function

```
UCinePrestreamingGraphNode::OnReceiveImageDataImpl::__anon4d1097570202()
```

Лямбда AST · строки 114–114

```
114 Захват лямбды — [this]
114 Вызывает OnEndFrame_RenderThread()
```

<a id="sym-507038"></a>

## UCinePrestreamingGraphNode::OnAllFramesSubmittedImpl

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/CinePrestreamingGraphNode.cpp, строка 118 · function

```
void UCinePrestreamingGraphNode::OnAllFramesSubmittedImpl(UMovieGraphPipeline * InPipeline,TObjectPtr<UMovieGraphEvaluatedConfig> & InPrimaryJobEvaluatedGraph)
```

AST · строки 118–150

```
120 Если (!ActivePipeline.IsValid())
122   Завершает вызов без значения
127 Вызывает OnEndFrame_GameThread()
128 Вызывает FlushRenderingCommands()
131 Вызывает FCoreDelegates::OnBeginFrame.Remove(BeginFrameDelegate)
132 Вызывает FCoreDelegates::OnEndFrameRT.Remove(EndFrameRTDelegate)
133 Вызывает BeginFrameDelegate.Reset()
134 Вызывает EndFrameRTDelegate.Reset()
137 Если (bShowFlagsDisabled)
139   Перебор — for (const FString& Flag : CinePrestreamingGraphNode::GetShowFlagsToDisable())
141     Вызывает UKismetSystemLibrary::ExecuteConsoleCommand(nullptr, Flag + TEXT(" 1"), nullptr)
143   Записывает в bShowFlagsDisabled значение false
147 Вызывает CreateAssetsFromData(InPipeline, InPrimaryJobEvaluatedGraph)
149 Вызывает ResetStaticState()
```

<a id="sym-507039"></a>

## UCinePrestreamingGraphNode::OnAllFramesFinalizedImpl

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/CinePrestreamingGraphNode.cpp, строка 152 · function

```
void UCinePrestreamingGraphNode::OnAllFramesFinalizedImpl(UMovieGraphPipeline * InPipeline,TObjectPtr<UMovieGraphEvaluatedConfig> & InPrimaryJobEvaluatedGraph)
```

AST · строки 152–172

```
155 Если (ActivePipeline.IsValid())
157   Вызывает FCoreDelegates::OnBeginFrame.Remove(BeginFrameDelegate)
158   Вызывает FCoreDelegates::OnEndFrameRT.Remove(EndFrameRTDelegate)
159   Вызывает BeginFrameDelegate.Reset()
160   Вызывает EndFrameRTDelegate.Reset()
162   Если (bShowFlagsDisabled)
164     Перебор — for (const FString& Flag : CinePrestreamingGraphNode::GetShowFlagsToDisable())
166       Вызывает UKismetSystemLibrary::ExecuteConsoleCommand(nullptr, Flag + TEXT(" 1"), nullptr)
170   Вызывает ResetStaticState()
```

<a id="sym-507040"></a>

## UCinePrestreamingGraphNode::IsFinishedWritingToDiskImpl

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/CinePrestreamingGraphNode.cpp, строка 174 · function

```
bool UCinePrestreamingGraphNode::IsFinishedWritingToDiskImpl() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 174–178

```
177 Возвращает true
```

<a id="sym-507041"></a>

## UCinePrestreamingGraphNode::OnBeginFrame_GameThread

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/CinePrestreamingGraphNode.cpp, строка 180 · function

```
void UCinePrestreamingGraphNode::OnBeginFrame_GameThread()
```

AST · строки 180–220

```
182 Если (!ActivePipeline.IsValid())
184   Завершает вызов без значения
188 Если (UMovieGraphBlueprintLibrary::GetPipelineState(ActivePipeline.Get()) != EMovieRenderPipelineState::ProducingFrames)
190   Завершает вызов без значения
193 Объявляет — const int32 ActiveShotIndex = ActivePipeline->GetCurrentShotIndex();
194 Если (ActiveShotIndex < 0 || !ActivePipeline->GetActiveShotList().IsValidIndex(ActiveShotIndex))
196   Завершает вызов без значения
199 Если (PrevActiveShotIndex != ActiveShotIndex)
201   Вызывает check(SegmentData.IsValidIndex(ActiveShotIndex))
202   Записывает в SegmentData[ActiveShotIndex].bValid значение true
203   Записывает в PrevActiveShotIndex значение ActiveShotIndex
209 Объявляет — const FMoviePipelineCameraCutInfo& ShotInfo = ActivePipeline->GetActiveShotList()[ActiveShotIndex]->ShotInfo;
210 Объявляет — const FFrameNumber FrameNumber = ShotInfo.CurrentTimeInRoot.FrameNumber - ShotInfo.InitialTimeInRoot.FrameNumber;
213 Вызывает ENQUEUE_RENDER_COMMAND(CinePrestreaming_SetRecordBuffer)( [ShotIndex = (uint32)ActiveShotIndex, FrameNumber](FRHICommandListImmediate& RHICmdList) { const uint64 Handle = ((uint64)ShotIndex << 32) | (uint64)FrameNumber.Value; GetRendererModule().SetVirtualTextureRequestRecordBuffer(Handle); GetRendererModule().SetNaniteRequestRecordBuffer(Handle); })
```

<a id="sym-507042"></a>

## UCinePrestreamingGraphNode::OnBeginFrame_GameThread::__anon4d1097570302

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/CinePrestreamingGraphNode.cpp, строка 215 · function

```
UCinePrestreamingGraphNode::OnBeginFrame_GameThread::__anon4d1097570302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 215–219

```
214 Захват лямбды — [ShotIndex = (uint32)ActiveShotIndex, FrameNumber]
216 Объявляет — const uint64 Handle = ((uint64)ShotIndex << 32) | (uint64)FrameNumber.Value;
217 Вызывает GetRendererModule().SetVirtualTextureRequestRecordBuffer(Handle)
218 Вызывает GetRendererModule().SetNaniteRequestRecordBuffer(Handle)
```

<a id="sym-507043"></a>

## UCinePrestreamingGraphNode::OnEndFrame_GameThread

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/CinePrestreamingGraphNode.cpp, строка 222 · function

```
void UCinePrestreamingGraphNode::OnEndFrame_GameThread()
```

AST · строки 222–229

```
224 Вызывает ENQUEUE_RENDER_COMMAND(CinePrestreaming_EndFrame)( [this](FRHICommandListImmediate& RHICmdList) { OnEndFrame_RenderThread(); })
```

<a id="sym-507044"></a>

## UCinePrestreamingGraphNode::OnEndFrame_GameThread::__anon4d1097570402

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/CinePrestreamingGraphNode.cpp, строка 226 · function

```
UCinePrestreamingGraphNode::OnEndFrame_GameThread::__anon4d1097570402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 226–228

```
225 Захват лямбды — [this]
227 Вызывает OnEndFrame_RenderThread()
```

<a id="sym-507045"></a>

## UCinePrestreamingGraphNode::OnEndFrame_RenderThread

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/CinePrestreamingGraphNode.cpp, строка 231 · function

```
void UCinePrestreamingGraphNode::OnEndFrame_RenderThread()
```

AST · строки 231–264

```
235 Объявляет — TMap<uint64, uint32> VirtualTextureRequestData;
236 Объявляет — const uint64 Handle = GetRendererModule().GetVirtualTextureRequestRecordBuffer(VirtualTextureRequestData);
237 Если (Handle != ~0ull)
239   Объявляет — const uint32 ShotIndex = (uint32)(Handle >> 32);
240   Объявляет — const FFrameNumber FrameNumber((int32)(Handle & 0xffffffff));
241   Если (SegmentData.IsValidIndex(ShotIndex))
245     Записывает в SegmentData[ShotIndex].FrameData.FindOrAdd(FrameNumber).VirtualTextureRequestData значение VirtualTextureRequestData
252 Объявляет — TMap<uint64, uint32> NaniteRequestData;
253 Объявляет — const uint64 Handle = GetRendererModule().GetNaniteRequestRecordBuffer(NaniteRequestData);
254 Если (Handle != ~0ull)
256   Объявляет — const uint32 ShotIndex = (uint32)(Handle >> 32);
257   Объявляет — const FFrameNumber FrameNumber((int32)(Handle & 0xffffffff));
258   Если (SegmentData.IsValidIndex(ShotIndex))
260     Записывает в SegmentData[ShotIndex].FrameData.FindOrAdd(FrameNumber).NaniteRequestData значение NaniteRequestData
```

<a id="sym-507046"></a>

## UCinePrestreamingGraphNode::CreateAssetsFromData

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/CinePrestreamingGraphNode.cpp, строка 266 · function

```
void UCinePrestreamingGraphNode::CreateAssetsFromData(UMovieGraphPipeline * InPipeline,TObjectPtr<UMovieGraphEvaluatedConfig> & InPrimaryJobEvaluatedGraph)
```

AST · строки 266–507

```
269 Объявляет — constexpr bool bIncludeCDOs = true;
270 Объявляет — constexpr bool bExactMatch = true;
271 Объявляет — const UMovieGraphGlobalOutputSettingNode* OutputSettingNode = InPrimaryJobEvaluatedGraph->GetSettingForBranch<UMovieGraphGlobalOutputSettingNode>(GlobalsPinName, bIncludeCDOs, bExactMatch);
276 Объявляет — const UCinePrestreamingGraphNode* EvaluatedNode = InPrimaryJobEvaluatedGraph->GetSettingForBranch<UCinePrestreamingGraphNode>(GlobalsPinName, bIncludeCDOs, bExactMatch);
278 Если (!EvaluatedNode)
280   Записывает в EvaluatedNode значение this
283 Объявляет — FString FileNameFormatString = EvaluatedNode->PackageDirectory.Path;
286 Объявляет — constexpr bool bIncludeRenderPass = false;
287 Объявляет — constexpr bool bTestFrameNumber = false;
288 Вызывает UE::MoviePipeline::ValidateOutputFormatString(FileNameFormatString, bIncludeRenderPass, bTestFrameNumber)
289 Вызывает UE::MoviePipeline::RemoveFrameNumberFormatStrings(FileNameFormatString, true)
292 Операция — struct FOutputSegment { FString FilePath; FCollectedData Data; int32 ShotIndex; UMovieScene* MovieScene; TRange<FFrameNumber> Range; }
301 Объявляет — TArray<FOutputSegment> FinalSegments;
303 Цикл — for (int32 SegmentIndex = 0; SegmentIndex < SegmentData.Num(); SegmentIndex++)
305   Объявляет — const FCollectedData& Segment = SegmentData[SegmentIndex];
306   Если (!Segment.bValid || !InPipeline->GetActiveShotList().IsValidIndex(SegmentIndex))
308     Переходит к следующей итерации — continue;
311   Объявляет — const TObjectPtr<UMoviePipelineExecutorShot>& Shot = InPipeline->GetActiveShotList()[SegmentIndex];
314   Объявляет — FMovieGraphFilenameResolveParams ResolveParams;
315   Записывает в ResolveParams.InitializationTime значение InPipeline->GetInitializationTime()
316   Записывает в ResolveParams.InitializationTimeOffset значение InPipeline->GetInitializationTimeOffset()
317   Записывает в ResolveParams.Job значение InPipeline->GetCurrentJob()
318   Записывает в ResolveParams.Shot значение Shot
319   Записывает в ResolveParams.EvaluatedConfig значение InPrimaryJobEvaluatedGraph
320   Записывает в ResolveParams.Version значение Shot->ShotInfo.VersionNumber
321   Записывает в ResolveParams.FileNameFormatOverrides значение { {TEXT("render_pass"), TEXT("PrestreamingData")}, {TEXT("ext"), TEXT("")}, }
327   Объявляет — FMovieGraphResolveArgs FinalFormatArgs;
328   Объявляет — FString FinalFilePath = UMovieGraphBlueprintLibrary::ResolveFilenameFormatArguments(FileNameFormatString, ResolveParams, FinalFormatArgs);
331   Если (FinalFilePath.EndsWith(TEXT(".")))
333     Вызывает FinalFilePath.LeftChopInline(1)
335   Вызывает FPaths::NormalizeDirectoryName(FinalFilePath)
338   Объявляет — FOutputSegment* OutputSegment = nullptr;
339   Перебор — for (FOutputSegment& Existing : FinalSegments)
341     Если (Existing.FilePath == FinalFilePath)
343       Записывает в OutputSegment значение &Existing
344       Выходит из ближайшего цикла или switch — break;
348   Если (!OutputSegment)
350     Вызывает FinalSegments.AddDefaulted()
351     Записывает в OutputSegment значение &FinalSegments.Last()
352     Записывает в OutputSegment->FilePath значение FinalFilePath
353     Записывает в OutputSegment->ShotIndex значение SegmentIndex
356     Объявляет — const TSharedPtr<MoviePipeline::FCameraCutSubSectionHierarchyNode>& Node = Shot->ShotInfo.SubSectionHierarchy;
357     Записывает в OutputSegment->MovieScene значение Node.IsValid() ? Node->MovieScene.Get() : nullptr
358     Записывает в OutputSegment->Range значение UE::MovieScene::ConvertToDiscreteRange( Shot->ShotInfo.OuterToInnerTransform.ComputeTraversedHull(Shot->ShotInfo.TotalOutputRangeRoot))
362   Вызывает OutputSegment->Data.FrameData.Append(Segment.FrameData)
365 Объявляет — TArray<FMoviePipelineCinePrestreamingGeneratedData> GeneratedData;
367 Перебор — for (FOutputSegment& Segment : FinalSegments)
369   Объявляет — TObjectPtr<UCinePrestreamingData> DataTarget = NewObject<UCinePrestreamingData>();
371   Если (OutputSettingNode)
373     Записывает в DataTarget->RecordedResolution значение OutputSettingNode->OutputResolution.Resolution
375   Записывает в DataTarget->RecordedTime значение FDateTime::UtcNow()
377   Объявляет — int32 FrameIndex = 0;
378   Объявляет — int32 VirtualTextureMergeFrameIndex = 0;
379   Объявляет — int32 NaniteMergeFrameIndex = 0;
380   Объявляет — FFrameData AccumulatedFrameData;
382   Перебор — for (const TPair<FFrameNumber, FFrameData>& FrameData : Segment.Data.FrameData)
384     Объявляет — const bool bWriteFrameData = FrameIndex >= EvaluatedNode->StartFrame && (FrameIndex <= EvaluatedNode->EndFrame || EvaluatedNode->EndFrame == 0);
387     Объявляет — const bool bWriteFrameTime = bWriteFrameData || FrameIndex == EvaluatedNode->EndFrame + 1;
389     Операция — ++FrameIndex
391     Если (bWriteFrameTime)
393       Вызывает DataTarget->Times.Add(FrameData.Key)
394       Вызывает DataTarget->VirtualTextureDatas.AddDefaulted()
395       Вызывает DataTarget->NaniteDatas.AddDefaulted()
398     Если (!bWriteFrameData)
400       Переходит к следующей итерации — continue;
403     Если (EvaluatedNode->bVirtualTextures)
405       Если (EvaluatedNode->bMergeFrames)
407         Перебор — for (const TPair<uint64, uint32>& Pair : FrameData.Value.VirtualTextureRequestData)
409           Объявляет — uint32& Priority = AccumulatedFrameData.VirtualTextureRequestData.FindOrAdd(Pair.Key);
410           Записывает в Priority значение FMath::Max(Priority, Pair.Value)
413         Объявляет — const int32 NumAccumulated = DataTarget->VirtualTextureDatas.Num() - VirtualTextureMergeFrameIndex;
414         Если (NumAccumulated >= EvaluatedNode->FrameCountMergeThreshold || AccumulatedFrameData.VirtualTextureRequestData.Num() >= EvaluatedNode->VirtualTextureRequestMergeThreshold)
417           Вызывает GetRendererModule().PackVirtualTextureRequestsToStream( AccumulatedFrameData.VirtualTextureRequestData, DataTarget->VirtualTextureDatas[VirtualTextureMergeFrameIndex].RequestData)
420           Вызывает AccumulatedFrameData.VirtualTextureRequestData.Reset()
421           Записывает в VirtualTextureMergeFrameIndex значение DataTarget->VirtualTextureDatas.Num()
424       Иначе
426         Вызывает GetRendererModule().PackVirtualTextureRequestsToStream( FrameData.Value.VirtualTextureRequestData, DataTarget->VirtualTextureDatas.Last().RequestData)
432     Если (EvaluatedNode->bNanite)
434       Если (EvaluatedNode->bMergeFrames)
436         Перебор — for (const TPair<uint64, uint32>& Pair : FrameData.Value.NaniteRequestData)
438           Объявляет — uint32& Priority = AccumulatedFrameData.NaniteRequestData.FindOrAdd(Pair.Key);
439           Записывает в Priority значение FMath::Max(Priority, Pair.Value)
442         Объявляет — const int32 NumAccumulated = DataTarget->NaniteDatas.Num() - NaniteMergeFrameIndex;
443         Если (NumAccumulated >= EvaluatedNode->FrameCountMergeThreshold || AccumulatedFrameData.NaniteRequestData.Num() >= EvaluatedNode->NaniteRequestMergeThreshold)
446           Вызывает GetRendererModule().PackNaniteRequestsToStream( AccumulatedFrameData.NaniteRequestData, DataTarget->NaniteDatas[NaniteMergeFrameIndex].RequestData)
449           Вызывает AccumulatedFrameData.NaniteRequestData.Reset()
450           Записывает в NaniteMergeFrameIndex значение DataTarget->NaniteDatas.Num()
453       Иначе
455         Вызывает GetRendererModule().PackNaniteRequestsToStream( FrameData.Value.NaniteRequestData, DataTarget->NaniteDatas.Last().RequestData)
463   Если (AccumulatedFrameData.VirtualTextureRequestData.Num())
465     Вызывает GetRendererModule().PackVirtualTextureRequestsToStream( AccumulatedFrameData.VirtualTextureRequestData, DataTarget->VirtualTextureDatas[VirtualTextureMergeFrameIndex].RequestData)
469   Если (AccumulatedFrameData.NaniteRequestData.Num())
471     Вызывает GetRendererModule().PackNaniteRequestsToStream( AccumulatedFrameData.NaniteRequestData, DataTarget->NaniteDatas[NaniteMergeFrameIndex].RequestData)
476   Объявляет — FMoviePipelineCinePrestreamingGeneratedData NewData;
477   Записывает в NewData.StreamingData значение DataTarget
479   Объявляет — ULevelSequence* LevelSequence = Segment.MovieScene ? Segment.MovieScene->GetTypedOuter<ULevelSequence>() : nullptr;
482   Записывает в NewData.AssetName значение LevelSequence ? LevelSequence->GetName() + TEXT("_PreStream") : TEXT("PreStream")
485   Записывает в NewData.PackagePath значение Segment.FilePath
486   Записывает в NewData.MovieScene значение Segment.MovieScene
487   Записывает в NewData.Range значение Segment.Range
489   Вызывает GeneratedData.Add(NewData)
494 Ветка препроцессора — #if WITH_EDITOR
495   Если (UCinePrestreamingEditorSubsystem* Subsystem = GEditor->GetEditorSubsystem<UCinePrestreamingEditorSubsystem>())
497     Вызывает Subsystem->CreatePackagesFromGeneratedData(/*InOut*/GeneratedData)
501 Если (EvaluatedNode->bModifyTargetSequence)
503   Вызывает ModifyTargetSequences(GeneratedData)
506 Вызывает OnGenerateData.Broadcast(GeneratedData)
```

<a id="sym-507047"></a>

## UCinePrestreamingGraphNode::ModifyTargetSequences

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/CinePrestreamingGraphNode.cpp, строка 509 · function

```
void UCinePrestreamingGraphNode::ModifyTargetSequences(const TArray<FMoviePipelineCinePrestreamingGeneratedData> & InData)
```

AST · строки 509–542

```
511 Перебор — for (const FMoviePipelineCinePrestreamingGeneratedData& Data : InData)
513   Если (!Data.MovieScene)
515     Переходит к следующей итерации — continue;
518   Объявляет — const bool bReadOnly = Data.MovieScene->IsReadOnly();
519   Вызывает Data.MovieScene->SetReadOnly(false)
521   Объявляет — UMovieSceneCinePrestreamingTrack* PrestreamingTrack = Data.MovieScene->FindTrack<UMovieSceneCinePrestreamingTrack>();
522   Если (!PrestreamingTrack)
524     Записывает в PrestreamingTrack значение Data.MovieScene->AddTrack<UMovieSceneCinePrestreamingTrack>()
528   Цикл с условием — while (PrestreamingTrack->GetAllSections().Num() > 0)
530     Вызывает PrestreamingTrack->RemoveSectionAt(0)
533   Объявляет — UMovieSceneCinePrestreamingSection* Section = Cast<UMovieSceneCinePrestreamingSection>(PrestreamingTrack->CreateNewSection());
535   Вызывает PrestreamingTrack->AddSection(*Section)
537   Вызывает Section->SetPrestreamingAsset(Data.StreamingData)
538   Вызывает Section->SetRange(Data.Range)
540   Вызывает Data.MovieScene->SetReadOnly(bReadOnly)
```

<a id="sym-507048"></a>

## UCinePrestreamingGraphNode::ResetStaticState

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/CinePrestreamingGraphNode.cpp, строка 544 · function

```
void UCinePrestreamingGraphNode::ResetStaticState()
```

AST · строки 544–550

```
546 Вызывает ActivePipeline.Reset()
547 Вызывает SegmentData.Reset()
548 Записывает в PrevActiveShotIndex значение -1
549 Записывает в bShowFlagsDisabled значение false
```

<a id="sym-507049"></a>

## UCinePrestreamingRecorderSetting::UCinePrestreamingRecorderSetting

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/CinePrestreamingRecorderSetting.cpp, строка 25 · function

```
UCinePrestreamingRecorderSetting::UCinePrestreamingRecorderSetting()
```

AST · строки 25–39

```
26 Инициализирует — : PrevActiveShotIndex(-1)
28 Записывает в PackageDirectory.Path значение TEXT("/Game/Cinematics/Prestreaming/{sequence_name}/{shot_name}/")
30 Вызывает ShowFlagsToDisable.Add("ShowFlag.PostProcessing")
31 Вызывает ShowFlagsToDisable.Add("ShowFlag.Lighting")
32 Вызывает ShowFlagsToDisable.Add("ShowFlag.Atmosphere")
33 Вызывает ShowFlagsToDisable.Add("ShowFlag.VolumetricFog")
34 Вызывает ShowFlagsToDisable.Add("ShowFlag.VolumetricLightmap")
35 Вызывает ShowFlagsToDisable.Add("ShowFlag.LumenGlobalIllumination")
36 Вызывает ShowFlagsToDisable.Add("ShowFlag.LumenReflections")
37 Вызывает ShowFlagsToDisable.Add("ShowFlag.AmbientOcclusion")
38 Вызывает ShowFlagsToDisable.Add("ShowFlag.DistanceFieldAO")
```

<a id="sym-507050"></a>

## UCinePrestreamingRecorderSetting::SetupForPipelineImpl

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/CinePrestreamingRecorderSetting.cpp, строка 41 · function

```
void UCinePrestreamingRecorderSetting::SetupForPipelineImpl(UMoviePipeline * InPipeline)
```

AST · строки 41–59

```
44 Записывает в BeginFrameDelegate значение FCoreDelegates::OnBeginFrame.AddLambda([this]() { OnBeginFrame_GameThread(); })
46 Записывает в EndFrameDelegate значение FCoreDelegates::OnEndFrameRT.AddLambda([this]() { OnEndFrame_RenderThread(); })
48 Вызывает SegmentData.Reset()
49 Записывает в PrevActiveShotIndex значение ~0u
51 Если (bDisableAdvanceRenderFeatures)
53   Перебор — for (const FString& Flag : ShowFlagsToDisable)
55     Объявляет — FString CombinedStr = Flag + TEXT(" 0");
56     Вызывает UKismetSystemLibrary::ExecuteConsoleCommand(GetWorld(), CombinedStr, nullptr)
```

<a id="sym-507051"></a>

## UCinePrestreamingRecorderSetting::SetupForPipelineImpl::__anon1bc796d30102

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/CinePrestreamingRecorderSetting.cpp, строка 44 · function

```
UCinePrestreamingRecorderSetting::SetupForPipelineImpl::__anon1bc796d30102()
```

Лямбда AST · строки 44–44

```
44 Захват лямбды — [this]
44 Вызывает OnBeginFrame_GameThread()
```

<a id="sym-507052"></a>

## UCinePrestreamingRecorderSetting::SetupForPipelineImpl::__anon1bc796d30202

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/CinePrestreamingRecorderSetting.cpp, строка 46 · function

```
UCinePrestreamingRecorderSetting::SetupForPipelineImpl::__anon1bc796d30202()
```

Лямбда AST · строки 46–46

```
46 Захват лямбды — [this]
46 Вызывает OnEndFrame_RenderThread()
```

<a id="sym-507053"></a>

## UCinePrestreamingRecorderSetting::TeardownForPipelineImpl

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/CinePrestreamingRecorderSetting.cpp, строка 61 · function

```
void UCinePrestreamingRecorderSetting::TeardownForPipelineImpl(UMoviePipeline * InPipeline)
```

AST · строки 61–87

```
65 Вызывает OnEndFrame_GameThread()
68 Вызывает FlushRenderingCommands()
71 Вызывает FCoreDelegates::OnBeginFrame.Remove(BeginFrameDelegate)
72 Вызывает FCoreDelegates::OnEndFrameRT.Remove(EndFrameDelegate)
75 Вызывает CreateAssetsFromData()
77 Вызывает SegmentData.Reset()
79 Если (bDisableAdvanceRenderFeatures)
81   Перебор — for (const FString& Flag : ShowFlagsToDisable)
83     Объявляет — FString CombinedStr = Flag + TEXT(" 1");
84     Вызывает UKismetSystemLibrary::ExecuteConsoleCommand(GetWorld(), CombinedStr, nullptr)
```

<a id="sym-507054"></a>

## UCinePrestreamingRecorderSetting::OnBeginFrame_GameThread

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/CinePrestreamingRecorderSetting.cpp, строка 89 · function

```
void UCinePrestreamingRecorderSetting::OnBeginFrame_GameThread()
```

AST · строки 89–136

```
92 Если (GetPipeline()->GetPipelineState() != EMovieRenderPipelineState::ProducingFrames)
94   Завершает вызов без значения
97 Объявляет — const int32 ActiveShotIndex = GetPipeline()->GetCurrentShotIndex();
98 Если (ActiveShotIndex < 0)
100   Завершает вызов без значения
103 Если (PrevActiveShotIndex != ActiveShotIndex)
107   Объявляет — const int32 ActiveShotNum = GetPipeline()->GetActiveShotList().Num();
108   Вызывает check(SegmentData.Num() == 0 || SegmentData.Num() == ActiveShotNum)
109   Если (SegmentData.Num() == 0)
111     Вызывает SegmentData.AddDefaulted(ActiveShotNum)
114   Записывает в SegmentData[ActiveShotIndex].bValid значение true
115   Записывает в SegmentData[ActiveShotIndex].OutputState значение GetPipeline()->GetOutputState()
116   Записывает в SegmentData[ActiveShotIndex].InitialShotTick значение GetPipeline()->GetActiveShotList()[ActiveShotIndex]->ShotInfo.CurrentTickInRoot
118   Записывает в PrevActiveShotIndex значение ActiveShotIndex
125 Объявляет — UMoviePipelineExecutorShot* CurrentShot = GetPipeline()->GetActiveShotList()[ActiveShotIndex];
126 Объявляет — const FFrameNumber FrameNumber = CurrentShot->ShotInfo.CurrentTickInRoot - SegmentData[ActiveShotIndex].InitialShotTick;
129 Вызывает ENQUEUE_RENDER_COMMAND(SetRecordBuffer)( [ShotIndex = (uint32)PrevActiveShotIndex, FrameNumber](FRHICommandListImmediate& RHICmdList) { const uint64 Handle = ((uint64)ShotIndex << 32) | (uint64)FrameNumber.Value; GetRendererModule().SetVirtualTextureRequestRecordBuffer(Handle); GetRendererModule().SetNaniteRequestRecordBuffer(Handle); })
```

<a id="sym-507055"></a>

## UCinePrestreamingRecorderSetting::OnBeginFrame_GameThread::__anon1bc796d30302

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/CinePrestreamingRecorderSetting.cpp, строка 131 · function

```
UCinePrestreamingRecorderSetting::OnBeginFrame_GameThread::__anon1bc796d30302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 131–135

```
130 Захват лямбды — [ShotIndex = (uint32)PrevActiveShotIndex, FrameNumber]
132 Объявляет — const uint64 Handle = ((uint64)ShotIndex << 32) | (uint64)FrameNumber.Value;
133 Вызывает GetRendererModule().SetVirtualTextureRequestRecordBuffer(Handle)
134 Вызывает GetRendererModule().SetNaniteRequestRecordBuffer(Handle)
```

<a id="sym-507056"></a>

## UCinePrestreamingRecorderSetting::OnEndFrame_GameThread

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/CinePrestreamingRecorderSetting.cpp, строка 138 · function

```
void UCinePrestreamingRecorderSetting::OnEndFrame_GameThread()
```

AST · строки 138–145

```
140 Вызывает ENQUEUE_RENDER_COMMAND(EndFrame)( [this](FRHICommandListImmediate& RHICmdList) { OnEndFrame_RenderThread(); })
```

<a id="sym-507057"></a>

## UCinePrestreamingRecorderSetting::OnEndFrame_GameThread::__anon1bc796d30402

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/CinePrestreamingRecorderSetting.cpp, строка 142 · function

```
UCinePrestreamingRecorderSetting::OnEndFrame_GameThread::__anon1bc796d30402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 142–144

```
141 Захват лямбды — [this]
143 Вызывает OnEndFrame_RenderThread()
```

<a id="sym-507058"></a>

## UCinePrestreamingRecorderSetting::OnEndFrame_RenderThread

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/CinePrestreamingRecorderSetting.cpp, строка 147 · function

```
void UCinePrestreamingRecorderSetting::OnEndFrame_RenderThread()
```

AST · строки 147–174

```
152 Объявляет — TMap<uint64, uint32> VirtualTextureRequestData;
153 Объявляет — const uint64 Handle = GetRendererModule().GetVirtualTextureRequestRecordBuffer(VirtualTextureRequestData);
154 Если (Handle != ~0ull)
156   Объявляет — const uint32 ShotIndex = (uint32)(Handle >> 32);
157   Объявляет — const FFrameNumber FrameNumber((int32)(Handle & 0xffffffff));
159   Записывает в SegmentData[ShotIndex].FrameData.FindOrAdd(FrameNumber).VirtualTextureRequestData значение VirtualTextureRequestData
164 Объявляет — TMap<uint64, uint32> NaniteRequestData;
165 Объявляет — const uint64 Handle = GetRendererModule().GetNaniteRequestRecordBuffer(NaniteRequestData);
166 Если (Handle != ~0ull)
168   Объявляет — const uint32 ShotIndex = (uint32)(Handle >> 32);
169   Объявляет — const FFrameNumber FrameNumber((int32)(Handle & 0xffffffff));
171   Записывает в SegmentData[ShotIndex].FrameData.FindOrAdd(FrameNumber).NaniteRequestData значение NaniteRequestData
```

<a id="sym-507059"></a>

## UCinePrestreamingRecorderSetting::CreateAssetsFromData

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/CinePrestreamingRecorderSetting.cpp, строка 176 · function

```
void UCinePrestreamingRecorderSetting::CreateAssetsFromData()
```

AST · строки 176–387

```
178 Объявляет — UMoviePipelineOutputSetting* OutputSetting = GetPipeline()->GetPipelinePrimaryConfig()->FindSetting<UMoviePipelineOutputSetting>();
179 Объявляет — FString FileNameFormatString = PackageDirectory.Path;
181 Объявляет — const bool bIncludeRenderPass = false;
182 Объявляет — const bool bTestFrameNumber = false;
183 Вызывает UE::MoviePipeline::ValidateOutputFormatString(FileNameFormatString, bIncludeRenderPass, bTestFrameNumber)
185 Вызывает UE::MoviePipeline::RemoveFrameNumberFormatStrings(FileNameFormatString, true)
187 Операция — struct FOutputSegment { FString FilePath; FCollectedData Data; int32 ShotIndex; UMovieScene* MovieScene; TRange<FFrameNumber> Range; }
196 Объявляет — TArray<FOutputSegment> FinalSegments;
198 Цикл — for (int32 SegmentIndex = 0; SegmentIndex < SegmentData.Num(); SegmentIndex++)
200   Объявляет — const FCollectedData& Segment = SegmentData[SegmentIndex];
201   Если (!Segment.bValid)
203     Переходит к следующей итерации — continue;
207   Объявляет — TMap<FString, FString> FormatOverrides;
208   Вызывает FormatOverrides.Add(TEXT("render_pass"), TEXT("PrestreamingData"))
209   Вызывает FormatOverrides.Add(TEXT("ext"), TEXT(""))
211   Объявляет — const FMoviePipelineCameraCutInfo& ShotInfo = GetPipeline()->GetActiveShotList()[Segment.OutputState.ShotIndex]->ShotInfo;
214   Объявляет — TSharedPtr<MoviePipeline::FCameraCutSubSectionHierarchyNode> Node = ShotInfo.SubSectionHierarchy;
215   Если (!Node.IsValid() || !Node->GetParent().IsValid())
217     Вызывает FormatOverrides.Add(TEXT("shot_name"), TEXT(""))
221   Объявляет — FMoviePipelineFormatArgs FinalFormatArgs;
222   Объявляет — FString FinalFilePath;
223   Вызывает GetPipeline()->ResolveFilenameFormatArguments(FileNameFormatString, FormatOverrides, FinalFilePath, FinalFormatArgs, &Segment.OutputState)
226   Если (FinalFilePath.EndsWith(TEXT(".")))
228     Вызывает FinalFilePath.LeftChopInline(1)
230   Вызывает FPaths::NormalizeDirectoryName(FinalFilePath)
233   Объявляет — FOutputSegment* OutputSegment = nullptr;
234   Цикл — for (int32 Index = 0; Index < FinalSegments.Num(); Index++)
236     Если (FinalSegments[Index].FilePath == FinalFilePath)
238       Записывает в OutputSegment значение &FinalSegments[Index]
239       Выходит из ближайшего цикла или switch — break;
243   Если (!OutputSegment)
245     Вызывает FinalSegments.AddDefaulted()
246     Записывает в OutputSegment значение &FinalSegments[FinalSegments.Num() - 1]
247     Записывает в OutputSegment->FilePath значение FinalFilePath
248     Записывает в OutputSegment->ShotIndex значение Segment.OutputState.ShotIndex
251     Записывает в OutputSegment->MovieScene значение Node.IsValid() ? Node->MovieScene.Get() : nullptr
252     Записывает в OutputSegment->Range значение UE::MovieScene::ConvertToDiscreteRange(ShotInfo.OuterToInnerTransform.ComputeTraversedHull(ShotInfo.TotalOutputRangeRoot))
256   Вызывает OutputSegment->Data.FrameData.Append(Segment.FrameData)
259 Объявляет — TArray<FMoviePipelineCinePrestreamingGeneratedData> GeneratedData;
261 Перебор — for (FOutputSegment& Segment : FinalSegments)
263   Объявляет — TObjectPtr<UCinePrestreamingData> DataTarget = NewObject<UCinePrestreamingData>();
264   Записывает в DataTarget->RecordedResolution значение OutputSetting->OutputResolution
265   Записывает в DataTarget->RecordedTime значение FDateTime::UtcNow()
267   Объявляет — int32 FrameIndex = 0;
268   Объявляет — int32 VirtualTextureMergeFrameIndex = 0;
269   Объявляет — int32 NaniteMergeFrameIndex = 0;
270   Объявляет — FFrameData AccumulatedFrameData;
272   Перебор — for (TPair< FFrameNumber, FFrameData > const& FrameData : Segment.Data.FrameData)
275     Объявляет — const bool bWriteFrameData = FrameIndex >= StartFrame && (FrameIndex <= EndFrame || EndFrame == 0);
277     Объявляет — const bool bWriteFrameTime = bWriteFrameData || FrameIndex == EndFrame + 1;
279     Операция — ++FrameIndex
281     Если (bWriteFrameTime)
283       Вызывает DataTarget->Times.Add(FrameData.Key)
284       Вызывает DataTarget->VirtualTextureDatas.AddDefaulted()
285       Вызывает DataTarget->NaniteDatas.AddDefaulted()
288     Если (!bWriteFrameData)
290       Переходит к следующей итерации — continue;
293     Если (bVirtualTextures)
295       Если (bMergeFrames)
298         Перебор — for (TPair<uint64, uint32> const& Pair : FrameData.Value.VirtualTextureRequestData)
300           Объявляет — uint32& Priority = AccumulatedFrameData.VirtualTextureRequestData.FindOrAdd(Pair.Key);
301           Записывает в Priority значение FMath::Max(Priority, Pair.Value)
305         Объявляет — const int32 NumAccumulatedFrames = DataTarget->VirtualTextureDatas.Num() - VirtualTextureMergeFrameIndex;
307         Если (NumAccumulatedFrames >= FrameCountMergeThreshold || AccumulatedFrameData.VirtualTextureRequestData.Num() >= VirtualTextureRequestMergeThreshold)
309           Вызывает GetRendererModule().PackVirtualTextureRequestsToStream(AccumulatedFrameData.VirtualTextureRequestData, DataTarget->VirtualTextureDatas[VirtualTextureMergeFrameIndex].RequestData)
310           Вызывает AccumulatedFrameData.VirtualTextureRequestData.Reset()
311           Записывает в VirtualTextureMergeFrameIndex значение DataTarget->VirtualTextureDatas.Num()
314       Иначе
317         Вызывает GetRendererModule().PackVirtualTextureRequestsToStream(FrameData.Value.VirtualTextureRequestData, DataTarget->VirtualTextureDatas.Last().RequestData)
321     Если (bNanite)
323       Если (bMergeFrames)
326         Перебор — for (TPair<uint64, uint32> const& Pair : FrameData.Value.NaniteRequestData)
328           Объявляет — uint32& Priority = AccumulatedFrameData.NaniteRequestData.FindOrAdd(Pair.Key);
329           Записывает в Priority значение FMath::Max(Priority, Pair.Value)
333         Объявляет — const int32 NumAccumulatedFrames = DataTarget->NaniteDatas.Num() - NaniteMergeFrameIndex;
335         Если (NumAccumulatedFrames >= FrameCountMergeThreshold || AccumulatedFrameData.NaniteRequestData.Num() >= NaniteRequestMergeThreshold)
337           Вызывает GetRendererModule().PackNaniteRequestsToStream(AccumulatedFrameData.NaniteRequestData, DataTarget->NaniteDatas[NaniteMergeFrameIndex].RequestData)
338           Вызывает AccumulatedFrameData.NaniteRequestData.Reset()
339           Записывает в NaniteMergeFrameIndex значение DataTarget->NaniteDatas.Num()
342       Иначе
345         Вызывает GetRendererModule().PackNaniteRequestsToStream(FrameData.Value.NaniteRequestData, DataTarget->NaniteDatas.Last().RequestData)
351   Если (AccumulatedFrameData.VirtualTextureRequestData.Num())
353     Вызывает GetRendererModule().PackVirtualTextureRequestsToStream(AccumulatedFrameData.VirtualTextureRequestData, DataTarget->VirtualTextureDatas[VirtualTextureMergeFrameIndex].RequestData)
355   Если (AccumulatedFrameData.NaniteRequestData.Num())
357     Вызывает GetRendererModule().PackNaniteRequestsToStream(AccumulatedFrameData.NaniteRequestData, DataTarget->NaniteDatas[NaniteMergeFrameIndex].RequestData)
360   Объявляет — FMoviePipelineCinePrestreamingGeneratedData NewData;
361   Записывает в NewData.StreamingData значение DataTarget
363   Объявляет — ULevelSequence* LevelSequence = Segment.MovieScene ? Segment.MovieScene->GetTypedOuter<ULevelSequence>() : nullptr;
364   Записывает в NewData.AssetName значение LevelSequence ? LevelSequence->GetName() + TEXT("_PreStream") : TEXT("PreStream")
365   Записывает в NewData.PackagePath значение Segment.FilePath
366   Записывает в NewData.MovieScene значение Segment.MovieScene
367   Записывает в NewData.Range значение Segment.Range
368   Вызывает GeneratedData.Add(NewData)
374 Ветка препроцессора — #if WITH_EDITOR
375   Если (UCinePrestreamingEditorSubsystem* Subsystem = GEditor->GetEditorSubsystem<UCinePrestreamingEditorSubsystem>())
377     Вызывает Subsystem->CreatePackagesFromGeneratedData(/*InOut*/GeneratedData)
380 Если (bModifyTargetSequence)
382   Вызывает ModifyTargetSequences(GeneratedData)
386 Вызывает OnGenerateData.Broadcast(GeneratedData)
```

<a id="sym-507060"></a>

## UCinePrestreamingRecorderSetting::ModifyTargetSequences

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/CinePrestreamingRecorderSetting.cpp, строка 389 · function

```
void UCinePrestreamingRecorderSetting::ModifyTargetSequences(const TArray<FMoviePipelineCinePrestreamingGeneratedData> & InData)
```

AST · строки 389–422

```
391 Перебор — for (const FMoviePipelineCinePrestreamingGeneratedData& Data : InData)
393   Если (!Data.MovieScene)
395     Переходит к следующей итерации — continue;
398   Объявляет — const bool bReadOnly = Data.MovieScene->IsReadOnly();
399   Вызывает Data.MovieScene->SetReadOnly(false)
402   Объявляет — UMovieSceneCinePrestreamingTrack* PrestreamingTrack = Data.MovieScene->FindTrack<UMovieSceneCinePrestreamingTrack>();
403   Если (!PrestreamingTrack)
405     Записывает в PrestreamingTrack значение Data.MovieScene->AddTrack<UMovieSceneCinePrestreamingTrack>()
409   Цикл с условием — while (PrestreamingTrack->GetAllSections().Num() > 0)
411     Вызывает PrestreamingTrack->RemoveSectionAt(0)
415   Объявляет — UMovieSceneCinePrestreamingSection* Section = Cast<UMovieSceneCinePrestreamingSection>(PrestreamingTrack->CreateNewSection());
416   Вызывает PrestreamingTrack->AddSection(*Section)
418   Вызывает Section->SetPrestreamingAsset(Data.StreamingData)
419   Вызывает Section->SetRange(Data.Range)
420   Вызывает Data.MovieScene->SetReadOnly(bReadOnly)
```

<a id="sym-507061"></a>

## UCinePrestreamingRecorderSetting::GetFooterText

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/CinePrestreamingRecorderSetting.cpp, строка 427 · function

```
FText UCinePrestreamingRecorderSetting::GetFooterText(UMoviePipelineExecutorJob * InJob) const
```

AST · строки 427–435

```
429 Если (bDisableAdvanceRenderFeatures)
431   Возвращает NSLOCTEXT("MovieRenderPipeline", "CinePrestreamingSetting_FooterText", "Enabling the bDisableAdvanceRenderFeatures setting will disable rendering features not required to generate the Cinematic Prestreaming data. This makes renders significantly faster but results in a final image that is not useful.")
434 Возвращает FText()
```

<a id="sym-507062"></a>

## FCinePrestreamingEditorStyle::FCinePrestreamingEditorStyle

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/Styles/CinePrestreamingEditorStyle.h, строка 19 · function

```
FCinePrestreamingEditorStyle::FCinePrestreamingEditorStyle()
```

AST · строки 19–33

```
20 Инициализирует — : FSlateStyleSet("CinePrestreamingEditorStyle")
22 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
23 Объявляет — const FVector2D Icon24x24(24.0f, 24.0f);
24 Объявляет — const FVector2D Icon48x48(48.0f, 48.0f);
25 Объявляет — const FVector2D Icon64x64(64.0f, 64.0f);
27 Вызывает SetContentRoot(FPaths::EnginePluginsDir() / TEXT("MovieScene/CinematicPrestreaming/Resources"))
29 Вызывает Set("Sequencer.Tracks.CinePrestreaming_16", new IMAGE_BRUSH_SVG("CinePrestreaming_16", Icon16x16))
30 Вызывает Set("Sequencer.Tracks.CinePrestreaming_64", new IMAGE_BRUSH_SVG("CinePrestreaming_64", Icon64x64))
32 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-507063"></a>

## FCinePrestreamingEditorStyle::~FCinePrestreamingEditorStyle

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/Styles/CinePrestreamingEditorStyle.h, строка 35 · function

```
FCinePrestreamingEditorStyle::~FCinePrestreamingEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-507064"></a>

## FCinePrestreamingEditorStyle::Get

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/Styles/CinePrestreamingEditorStyle.h, строка 40 · function

```
TSharedRef<FCinePrestreamingEditorStyle> FCinePrestreamingEditorStyle::Get()
```

AST · строки 40–47

```
42 Если (!Singleton.IsValid())
44   Записывает в Singleton значение MakeShareable(new FCinePrestreamingEditorStyle)
46 Возвращает Singleton.ToSharedRef()
```

<a id="sym-507065"></a>

## FCinePrestreamingSection::FCinePrestreamingSection

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/TrackEditors/CinePrestreamingTrackEditor.cpp, строка 25 · function

```
FCinePrestreamingSection::FCinePrestreamingSection(UMovieSceneCinePrestreamingSection * InSection)
```

AST · строки 25–27

```
26 Инициализирует — : WeakSection(InSection)
27 Пустое тело функции.
```

<a id="sym-507066"></a>

## FCinePrestreamingSection::GetSectionObject

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/TrackEditors/CinePrestreamingTrackEditor.cpp, строка 29 · function

```
UMovieSceneSection * FCinePrestreamingSection::GetSectionObject()
```

Возвращает результат WeakSection.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает WeakSection.Get()
```

<a id="sym-507067"></a>

## FCinePrestreamingSection::OnPaintSection

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/TrackEditors/CinePrestreamingTrackEditor.cpp, строка 34 · function

```
int32 FCinePrestreamingSection::OnPaintSection(FSequencerSectionPainter & InPainter) const
```

Возвращает результат InPainter.PaintSectionBackground без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает InPainter.PaintSectionBackground()
```

<a id="sym-507068"></a>

## FCinePrestreamingSection::GetSectionHeight

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/TrackEditors/CinePrestreamingTrackEditor.cpp, строка 39 · function

```
float FCinePrestreamingSection::GetSectionHeight() const
```

AST · строки 39–42

```
41 Возвращает 30.f
```

<a id="sym-507069"></a>

## FCinePrestreamingSection::GenerateSectionWidget

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/TrackEditors/CinePrestreamingTrackEditor.cpp, строка 44 · function

```
TSharedRef<SWidget> FCinePrestreamingSection::GenerateSectionWidget()
```

AST · строки 44–80

```
46 Возвращает SNew(SBox) .Padding(FMargin(4.f)) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(this, &FCinePrestreamingSection::GetVisibilityText) .ColorAndOpacity(this, &FCinePrestreamingSection::GetTextColor) .TextStyle(FAppStyle::Get(), "NormalText.Important") ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(this, &FCinePrestreamingSection::GetEvalOffsetText) ] ] + SVerticalBox::Slot() [ SNew(STextBlock) .Text(this, &FCinePrestreamingSection::GetLayerBarText) .AutoWrapText(true) ] ]
```

<a id="sym-507070"></a>

## FCinePrestreamingSection::GetVisibilityText

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/TrackEditors/CinePrestreamingTrackEditor.cpp, строка 82 · function

```
FText FCinePrestreamingSection::GetVisibilityText() const
```

AST · строки 82–91

```
84 Объявляет — UMovieSceneCinePrestreamingSection* Section = WeakSection.Get();
85 Если (Section && Section->GetPrestreamingAsset())
87   Возвращает FText::FromString(FString::Printf(TEXT("Asset: %s"), *Section->GetPrestreamingAsset()->GetName()))
90 Возвращает LOCTEXT("VisibilityText_NoAsset", "No Asset Specified")
```

<a id="sym-507071"></a>

## FCinePrestreamingSection::GetEvalOffsetText

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/TrackEditors/CinePrestreamingTrackEditor.cpp, строка 93 · function

```
FText FCinePrestreamingSection::GetEvalOffsetText() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает FText()
```

<a id="sym-507072"></a>

## FCinePrestreamingSection::GetLayerBarText

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/TrackEditors/CinePrestreamingTrackEditor.cpp, строка 98 · function

```
FText FCinePrestreamingSection::GetLayerBarText() const
```

AST · строки 98–123

```
100 Объявляет — UMovieSceneCinePrestreamingSection* Section = WeakSection.Get();
101 Если (Section)
103   Если (const UCinePrestreamingData* PrestreamingData = Section->GetPrestreamingAsset())
105     Объявляет — FDateTime CurTime = FDateTime::UtcNow();
106     Объявляет — FTimespan DeltaSinceRecording = (CurTime - PrestreamingData->RecordedTime);
107     Объявляет — FIntPoint Resolution = PrestreamingData->RecordedResolution;
108     Объявляет — FFormatNamedArguments Args;
109     Вызывает Args.Add("FrameCount", PrestreamingData->Times.Num())
110     Вызывает Args.Add("ResX", Resolution.X)
111     Вызывает Args.Add("ResY", Resolution.Y)
112     Объявляет — FString DeltaStrDays = DeltaSinceRecording.ToString(TEXT("%d"));
113     Объявляет — FString DeltaStrHrs = DeltaSinceRecording.ToString(TEXT("%h"));
114     Вызывает Args.Add("DateDeltaD", FText::FromString(DeltaStrDays))
115     Вызывает Args.Add("DateDeltaH", FText::FromString(DeltaStrHrs))
116     Объявляет — const FFrameTime OffsetTime = Section->GetOffsetTime().Get(FFrameTime());
117     Вызывает Args.Add("OffsetFrames", OffsetTime.FrameNumber.Value)
119     Возвращает FText::Format(LOCTEXT("LayerBarFormatString", "Recorded Duration: {FrameCount} Frames, Resolution: ({ResX}x{ResY}), Recorded: {DateDeltaD} days, {DateDeltaH} hrs ago. Eval Offset: {OffsetFrames} Frames"), Args)
122 Возвращает FText()
```

<a id="sym-507073"></a>

## FCinePrestreamingSection::GetTextColor

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/TrackEditors/CinePrestreamingTrackEditor.cpp, строка 125 · function

```
FSlateColor FCinePrestreamingSection::GetTextColor() const
```

AST · строки 125–128

```
127 Возвращает FStyleColors::Foreground
```

<a id="sym-507074"></a>

## FCinePrestreamingTrackEditor::FCinePrestreamingTrackEditor

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/TrackEditors/CinePrestreamingTrackEditor.cpp, строка 135 · function

```
FCinePrestreamingTrackEditor::FCinePrestreamingTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 135–137

```
136 Инициализирует — : FMovieSceneTrackEditor(InSequencer)
137 Пустое тело функции.
```

<a id="sym-507075"></a>

## FCinePrestreamingTrackEditor::CreateTrackEditor

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/TrackEditors/CinePrestreamingTrackEditor.cpp, строка 139 · function

```
TSharedRef<ISequencerTrackEditor> FCinePrestreamingTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 139–142

```
141 Возвращает MakeShared<FCinePrestreamingTrackEditor>(InSequencer)
```

<a id="sym-507076"></a>

## FCinePrestreamingTrackEditor::GetDisplayName

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/TrackEditors/CinePrestreamingTrackEditor.cpp, строка 144 · function

```
FText FCinePrestreamingTrackEditor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "CinePrestreamingTrackEditor_DisplayName", "Cinematic Prestreaming". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает LOCTEXT("CinePrestreamingTrackEditor_DisplayName", "Cinematic Prestreaming")
```

<a id="sym-507077"></a>

## FCinePrestreamingTrackEditor::SupportsSequence

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/TrackEditors/CinePrestreamingTrackEditor.cpp, строка 149 · function

```
bool FCinePrestreamingTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

AST · строки 149–152

```
151 Возвращает InSequence ? InSequence->GetClass() == ULevelSequence::StaticClass() : false
```

<a id="sym-507078"></a>

## FCinePrestreamingTrackEditor::SupportsType

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/TrackEditors/CinePrestreamingTrackEditor.cpp, строка 154 · function

```
bool FCinePrestreamingTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

AST · строки 154–157

```
156 Возвращает Type == UMovieSceneCinePrestreamingTrack::StaticClass()
```

<a id="sym-507079"></a>

## FCinePrestreamingTrackEditor::GetIconBrush

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/TrackEditors/CinePrestreamingTrackEditor.cpp, строка 159 · function

```
const FSlateBrush * FCinePrestreamingTrackEditor::GetIconBrush() const
```

AST · строки 159–162

```
161 Возвращает FCinePrestreamingEditorStyle::Get()->GetBrush("Sequencer.Tracks.CinePrestreaming_16")
```

<a id="sym-507080"></a>

## FCinePrestreamingTrackEditor::MakeSectionInterface

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/TrackEditors/CinePrestreamingTrackEditor.cpp, строка 164 · function

```
TSharedRef<ISequencerSection> FCinePrestreamingTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

AST · строки 164–170

```
166 Объявляет — UMovieSceneCinePrestreamingSection* PrestreamingSection = Cast<UMovieSceneCinePrestreamingSection>(&SectionObject);
167 Вызывает check(SupportsType(SectionObject.GetOuter()->GetClass()) && PrestreamingSection != nullptr)
169 Возвращает MakeShared<FCinePrestreamingSection>(PrestreamingSection)
```

<a id="sym-507081"></a>

## FCinePrestreamingTrackEditor::BuildAddTrackMenu

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/TrackEditors/CinePrestreamingTrackEditor.cpp, строка 172 · function

```
void FCinePrestreamingTrackEditor::BuildAddTrackMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 172–179

```
174 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddTrack", "Cinematic Prestreaming"), LOCTEXT("AddTrackToolTip", "Adds a new track that can load streaming data used by the renderer to request things in advanced of needing them."), FSlateIcon(FCinePrestreamingEditorStyle::Get()->GetStyleSetName(), "Sequencer.Tracks.CinePrestreaming_16"), FUIAction(FExecuteAction::CreateRaw(this, &FCinePrestreamingTrackEditor::HandleAddTrack)))
```

<a id="sym-507082"></a>

## FCinePrestreamingTrackEditor::BuildOutlinerEditWidget

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/TrackEditors/CinePrestreamingTrackEditor.cpp, строка 181 · function

```
TSharedPtr<SWidget> FCinePrestreamingTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

AST · строки 181–187

```
183 Возвращает UE::Sequencer::MakeAddButton( LOCTEXT("AddCinePrestreaming_ButtonLabel", "Cinematic Prestreaming"), FOnGetContent::CreateSP(this, &FCinePrestreamingTrackEditor::BuildAddPrestreamingMenu, Track), Params.ViewModel)
```

<a id="sym-507083"></a>

## FCinePrestreamingTrackEditor::AddNewSection

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/TrackEditors/CinePrestreamingTrackEditor.cpp, строка 189 · function

```
UMovieSceneCinePrestreamingSection * FCinePrestreamingTrackEditor::AddNewSection(UMovieScene * MovieScene,UMovieSceneTrack * PrestreamingTrack)
```

AST · строки 189–202

```
191 Объявляет — using namespace UE::MovieScene;
193 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddCinePrestreamingSection_Transaction", "Add Cinematic Prestreaming"));
194 Вызывает PrestreamingTrack->Modify()
196 Объявляет — UMovieSceneCinePrestreamingSection* PrestreamingSection = CastChecked<UMovieSceneCinePrestreamingSection>(PrestreamingTrack->CreateNewSection());
198 Вызывает PrestreamingSection->InitialPlacement(PrestreamingTrack->GetAllSections(), MovieScene->GetPlaybackRange().GetLowerBoundValue(), DiscreteSize(MovieScene->GetPlaybackRange()), true)
199 Вызывает PrestreamingTrack->AddSection(*PrestreamingSection)
201 Возвращает PrestreamingSection
```

<a id="sym-507084"></a>

## FCinePrestreamingTrackEditor::HandleAddTrack

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/TrackEditors/CinePrestreamingTrackEditor.cpp, строка 204 · function

```
void FCinePrestreamingTrackEditor::HandleAddTrack()
```

AST · строки 204–223

```
206 Объявляет — UMovieScene* FocusedMovieScene = GetFocusedMovieScene();
207 Если (FocusedMovieScene == nullptr || FocusedMovieScene->IsReadOnly())
209   Завершает вызов без значения
212 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddCinePrestreamingTrack_Transaction", "Add Cinematic Prestreaming Track"));
213 Вызывает FocusedMovieScene->Modify()
215 Объявляет — UMovieSceneCinePrestreamingTrack* NewTrack = FocusedMovieScene->AddTrack<UMovieSceneCinePrestreamingTrack>();
216 Вызывает checkf(NewTrack, TEXT("Failed to create new cinematic prestreaming track."))
218 Объявляет — UMovieSceneCinePrestreamingSection* NewSection = AddNewSection(FocusedMovieScene, NewTrack);
219 Если (GetSequencer().IsValid())
221   Вызывает GetSequencer()->OnAddTrack(NewTrack, FGuid())
```

<a id="sym-507085"></a>

## FCinePrestreamingTrackEditor::BuildAddPrestreamingMenu

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/TrackEditors/CinePrestreamingTrackEditor.cpp, строка 225 · function

```
TSharedRef<SWidget> FCinePrestreamingTrackEditor::BuildAddPrestreamingMenu(UMovieSceneTrack * PrestreamingTrack)
```

AST · строки 225–237

```
227 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
229 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddNewSection", "New Section"), LOCTEXT("AddNewSection_Tip", "Add a new section"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP( this, &FCinePrestreamingTrackEditor::HandleAddNewSection, PrestreamingTrack)))
236 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-507086"></a>

## FCinePrestreamingTrackEditor::HandleAddNewSection

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/TrackEditors/CinePrestreamingTrackEditor.cpp, строка 239 · function

```
void FCinePrestreamingTrackEditor::HandleAddNewSection(UMovieSceneTrack * PrestreamingTrack)
```

AST · строки 239–251

```
241 Объявляет — UMovieScene* FocusedMovieScene = GetFocusedMovieScene();
242 Если (FocusedMovieScene)
244   Объявляет — UMovieSceneCinePrestreamingSection* NewSection = AddNewSection(FocusedMovieScene, PrestreamingTrack);
246   Вызывает GetSequencer()->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
247   Вызывает GetSequencer()->EmptySelection()
248   Вызывает GetSequencer()->SelectSection(NewSection)
249   Вызывает GetSequencer()->ThrobSectionSelection()
```

<a id="sym-507087"></a>

## FCinePrestreamingTrackEditor::FCinePrestreamingTrackEditor

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/TrackEditors/CinePrestreamingTrackEditor.h, строка 19 · prototype

```
FCinePrestreamingTrackEditor::FCinePrestreamingTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0508.md#sym-507074)

<a id="sym-507088"></a>

## FCinePrestreamingTrackEditor::CreateTrackEditor

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/TrackEditors/CinePrestreamingTrackEditor.h, строка 21 · prototype

```
TSharedRef<ISequencerTrackEditor> FCinePrestreamingTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

[Разбор связанной реализации](symbols-0508.md#sym-507075)

<a id="sym-507089"></a>

## FCinePrestreamingTrackEditor::GetDisplayName

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/TrackEditors/CinePrestreamingTrackEditor.h, строка 25 · prototype

```
FText FCinePrestreamingTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0508.md#sym-507076)

Комментарий исходника

```
ISequencerTrackEditor interface
```

<a id="sym-507090"></a>

## FCinePrestreamingTrackEditor::MakeSectionInterface

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/TrackEditors/CinePrestreamingTrackEditor.h, строка 26 · prototype

```
TSharedRef<ISequencerSection> FCinePrestreamingTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-0508.md#sym-507080)

<a id="sym-507091"></a>

## FCinePrestreamingTrackEditor::SupportsSequence

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/TrackEditors/CinePrestreamingTrackEditor.h, строка 27 · prototype

```
bool FCinePrestreamingTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0508.md#sym-507077)

<a id="sym-507092"></a>

## FCinePrestreamingTrackEditor::SupportsType

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/TrackEditors/CinePrestreamingTrackEditor.h, строка 28 · prototype

```
bool FCinePrestreamingTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

[Разбор связанной реализации](symbols-0508.md#sym-507078)

<a id="sym-507093"></a>

## FCinePrestreamingTrackEditor::GetIconBrush

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/TrackEditors/CinePrestreamingTrackEditor.h, строка 29 · prototype

```
const FSlateBrush * FCinePrestreamingTrackEditor::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0508.md#sym-507079)

<a id="sym-507094"></a>

## FCinePrestreamingTrackEditor::BuildAddTrackMenu

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/TrackEditors/CinePrestreamingTrackEditor.h, строка 30 · prototype

```
void FCinePrestreamingTrackEditor::BuildAddTrackMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0508.md#sym-507081)

<a id="sym-507095"></a>

## FCinePrestreamingTrackEditor::BuildOutlinerEditWidget

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/TrackEditors/CinePrestreamingTrackEditor.h, строка 31 · prototype

```
TSharedPtr<SWidget> FCinePrestreamingTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

[Разбор связанной реализации](symbols-0508.md#sym-507082)

<a id="sym-507096"></a>

## FCinePrestreamingTrackEditor::AddNewSection

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/TrackEditors/CinePrestreamingTrackEditor.h, строка 35 · prototype

```
UMovieSceneCinePrestreamingSection * FCinePrestreamingTrackEditor::AddNewSection(UMovieScene * MovieScene,UMovieSceneTrack * PrestreamingTrack)
```

[Разбор связанной реализации](symbols-0508.md#sym-507083)

Комментарий исходника

```
Adds a new section which spans the length of the owning movie scene.
```

<a id="sym-507097"></a>

## FCinePrestreamingTrackEditor::HandleAddTrack

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/TrackEditors/CinePrestreamingTrackEditor.h, строка 38 · prototype

```
void FCinePrestreamingTrackEditor::HandleAddTrack()
```

[Разбор связанной реализации](symbols-0508.md#sym-507084)

Комментарий исходника

```
Handles when the add track menu item is activated.
```

<a id="sym-507098"></a>

## FCinePrestreamingTrackEditor::BuildAddPrestreamingMenu

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/TrackEditors/CinePrestreamingTrackEditor.h, строка 41 · prototype

```
TSharedRef<SWidget> FCinePrestreamingTrackEditor::BuildAddPrestreamingMenu(UMovieSceneTrack * PrestreamingTrack)
```

[Разбор связанной реализации](symbols-0508.md#sym-507085)

Комментарий исходника

```
Builds the add prestreaming menu which is displayed on the track.
```

<a id="sym-507099"></a>

## FCinePrestreamingTrackEditor::HandleAddNewSection

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Private/TrackEditors/CinePrestreamingTrackEditor.h, строка 44 · prototype

```
void FCinePrestreamingTrackEditor::HandleAddNewSection(UMovieSceneTrack * PrestreamingTrack)
```

[Разбор связанной реализации](symbols-0508.md#sym-507086)

Комментарий исходника

```
Called to add a new section.
```

<a id="sym-507100"></a>

## FCinePrestreamingEditorModule::StartupModule

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Public/CinePrestreamingEditorModule.h, строка 12 · prototype

```
void FCinePrestreamingEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0508.md#sym-507023)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-507101"></a>

## FCinePrestreamingEditorModule::ShutdownModule

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Public/CinePrestreamingEditorModule.h, строка 13 · prototype

```
void FCinePrestreamingEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0508.md#sym-507024)

<a id="sym-507102"></a>

## FCinePrestreamingEditorModule::RegisterTrackEditors

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Public/CinePrestreamingEditorModule.h, строка 16 · prototype

```
void FCinePrestreamingEditorModule::RegisterTrackEditors()
```

[Разбор связанной реализации](symbols-0508.md#sym-507025)

<a id="sym-507103"></a>

## FCinePrestreamingEditorModule::UnregisterTrackEditors

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Public/CinePrestreamingEditorModule.h, строка 17 · prototype

```
void FCinePrestreamingEditorModule::UnregisterTrackEditors()
```

[Разбор связанной реализации](symbols-0508.md#sym-507026)

<a id="sym-507104"></a>

## UCinePrestreamingEditorSubsystem::UCinePrestreamingEditorSubsystem

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Public/CinePrestreamingEditorSubsystem.h, строка 14 · prototype

```
UCinePrestreamingEditorSubsystem::UCinePrestreamingEditorSubsystem()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-507105"></a>

## UCinePrestreamingEditorSubsystem::CreatePackagesFromGeneratedData

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Public/CinePrestreamingEditorSubsystem.h, строка 17 · prototype

```
void UCinePrestreamingEditorSubsystem::CreatePackagesFromGeneratedData(TArray<struct FMoviePipelineCinePrestreamingGeneratedData> & InOutData)
```

[Разбор связанной реализации](symbols-0508.md#sym-507027)

<a id="sym-507106"></a>

## UCinePrestreamingGraphNode::UCinePrestreamingGraphNode

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Public/CinePrestreamingGraphNode.h, строка 30 · prototype

```
UCinePrestreamingGraphNode::UCinePrestreamingGraphNode()
```

[Разбор связанной реализации](symbols-0508.md#sym-507029)

<a id="sym-507107"></a>

## UCinePrestreamingGraphNode::GetBranchRestriction

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Public/CinePrestreamingGraphNode.h, строка 33 · prototype

```
EMovieGraphBranchRestriction UCinePrestreamingGraphNode::GetBranchRestriction() const
```

[Разбор связанной реализации](symbols-0508.md#sym-507034)

Комментарий исходника

```
UMovieGraphNode Interface
```

<a id="sym-507108"></a>

## UCinePrestreamingGraphNode::GetNodeTitle

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Public/CinePrestreamingGraphNode.h, строка 35 · prototype

```
FText UCinePrestreamingGraphNode::GetNodeTitle(const bool bGetDescriptive) const
```

[Разбор связанной реализации](symbols-0508.md#sym-507030)

<a id="sym-507109"></a>

## UCinePrestreamingGraphNode::GetMenuCategory

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Public/CinePrestreamingGraphNode.h, строка 36 · prototype

```
FText UCinePrestreamingGraphNode::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0508.md#sym-507031)

<a id="sym-507110"></a>

## UCinePrestreamingGraphNode::GetKeywords

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Public/CinePrestreamingGraphNode.h, строка 37 · prototype

```
FText UCinePrestreamingGraphNode::GetKeywords() const
```

[Разбор связанной реализации](symbols-0508.md#sym-507032)

<a id="sym-507111"></a>

## UCinePrestreamingGraphNode::GetNodeTitleColor

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Public/CinePrestreamingGraphNode.h, строка 38 · prototype

```
FLinearColor UCinePrestreamingGraphNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0508.md#sym-507033)

<a id="sym-507112"></a>

## UCinePrestreamingGraphNode::OnReceiveImageDataImpl

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Public/CinePrestreamingGraphNode.h, строка 44 · prototype

```
void UCinePrestreamingGraphNode::OnReceiveImageDataImpl(UMovieGraphPipeline * InPipeline,UE::MovieGraph::FMovieGraphOutputMergerFrame * InRawFrameData,const TSet<FMovieGraphRenderDataIdentifier> & InMask)
```

[Разбор связанной реализации](symbols-0508.md#sym-507035)

<a id="sym-507113"></a>

## UCinePrestreamingGraphNode::OnAllFramesSubmittedImpl

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Public/CinePrestreamingGraphNode.h, строка 45 · prototype

```
void UCinePrestreamingGraphNode::OnAllFramesSubmittedImpl(UMovieGraphPipeline * InPipeline,TObjectPtr<UMovieGraphEvaluatedConfig> & InPrimaryJobEvaluatedGraph)
```

[Разбор связанной реализации](symbols-0508.md#sym-507038)

<a id="sym-507114"></a>

## UCinePrestreamingGraphNode::OnAllFramesFinalizedImpl

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Public/CinePrestreamingGraphNode.h, строка 46 · prototype

```
void UCinePrestreamingGraphNode::OnAllFramesFinalizedImpl(UMovieGraphPipeline * InPipeline,TObjectPtr<UMovieGraphEvaluatedConfig> & InPrimaryJobEvaluatedGraph)
```

[Разбор связанной реализации](symbols-0508.md#sym-507039)

<a id="sym-507115"></a>

## UCinePrestreamingGraphNode::IsFinishedWritingToDiskImpl

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Public/CinePrestreamingGraphNode.h, строка 47 · prototype

```
bool UCinePrestreamingGraphNode::IsFinishedWritingToDiskImpl() const
```

[Разбор связанной реализации](symbols-0508.md#sym-507040)

<a id="sym-507116"></a>

## UCinePrestreamingGraphNode::OnBeginFrame_GameThread

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Public/CinePrestreamingGraphNode.h, строка 107 · prototype

```
void UCinePrestreamingGraphNode::OnBeginFrame_GameThread()
```

[Разбор связанной реализации](symbols-0508.md#sym-507041)

<a id="sym-507117"></a>

## UCinePrestreamingGraphNode::OnEndFrame_GameThread

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Public/CinePrestreamingGraphNode.h, строка 108 · prototype

```
void UCinePrestreamingGraphNode::OnEndFrame_GameThread()
```

[Разбор связанной реализации](symbols-0508.md#sym-507043)

<a id="sym-507118"></a>

## UCinePrestreamingGraphNode::OnEndFrame_RenderThread

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Public/CinePrestreamingGraphNode.h, строка 109 · prototype

```
void UCinePrestreamingGraphNode::OnEndFrame_RenderThread()
```

[Разбор связанной реализации](symbols-0508.md#sym-507045)

<a id="sym-507119"></a>

## UCinePrestreamingGraphNode::CreateAssetsFromData

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Public/CinePrestreamingGraphNode.h, строка 110 · prototype

```
void UCinePrestreamingGraphNode::CreateAssetsFromData(UMovieGraphPipeline * InPipeline,TObjectPtr<UMovieGraphEvaluatedConfig> & InPrimaryJobEvaluatedGraph)
```

[Разбор связанной реализации](symbols-0508.md#sym-507046)

<a id="sym-507120"></a>

## UCinePrestreamingGraphNode::ModifyTargetSequences

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Public/CinePrestreamingGraphNode.h, строка 111 · prototype

```
void UCinePrestreamingGraphNode::ModifyTargetSequences(const TArray<FMoviePipelineCinePrestreamingGeneratedData> & InData)
```

[Разбор связанной реализации](symbols-0508.md#sym-507047)

<a id="sym-507121"></a>

## UCinePrestreamingGraphNode::ResetStaticState

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Public/CinePrestreamingGraphNode.h, строка 112 · prototype

```
void UCinePrestreamingGraphNode::ResetStaticState()
```

[Разбор связанной реализации](symbols-0508.md#sym-507048)

<a id="sym-507122"></a>

## FMoviePipelineCinePrestreamingGeneratedData::FMoviePipelineCinePrestreamingGeneratedData

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Public/CinePrestreamingRecorderSetting.h, строка 17 · function

```
FMoviePipelineCinePrestreamingGeneratedData::FMoviePipelineCinePrestreamingGeneratedData()
```

AST · строки 17–20

```
18 Инициализирует — : StreamingData(nullptr) , MovieScene(nullptr)
20 Пустое тело функции.
```

<a id="sym-507123"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Public/CinePrestreamingRecorderSetting.h, строка 37 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnCinePrestreamingGenerateData,TArray<FMoviePipelineCinePrestreamingGeneratedData>,GeneratedData)
```

Явное объявление · строки 37–37

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCinePrestreamingGenerateData,TArray<FMoviePipelineCinePrestreamingGeneratedData>,GeneratedData). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-507124"></a>

## UCinePrestreamingRecorderSetting::UCinePrestreamingRecorderSetting

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Public/CinePrestreamingRecorderSetting.h, строка 45 · prototype

```
UCinePrestreamingRecorderSetting::UCinePrestreamingRecorderSetting()
```

[Разбор связанной реализации](symbols-0508.md#sym-507049)

<a id="sym-507125"></a>

## UCinePrestreamingRecorderSetting::IsValidOnShots

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Public/CinePrestreamingRecorderSetting.h, строка 49 · function

```
bool UCinePrestreamingRecorderSetting::IsValidOnShots() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–49

```
49 Возвращает true
```

<a id="sym-507126"></a>

## UCinePrestreamingRecorderSetting::IsValidOnPrimary

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Public/CinePrestreamingRecorderSetting.h, строка 50 · function

```
bool UCinePrestreamingRecorderSetting::IsValidOnPrimary() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 50–50

```
50 Возвращает true
```

<a id="sym-507127"></a>

## UCinePrestreamingRecorderSetting::GetDisplayText

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Public/CinePrestreamingRecorderSetting.h, строка 52 · function

```
FText UCinePrestreamingRecorderSetting::GetDisplayText() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieRenderPipeline", "CinePrestreamingSettingDisplayName", "Prestreaming Recorder". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает NSLOCTEXT("MovieRenderPipeline", "CinePrestreamingSettingDisplayName", "Prestreaming Recorder")
```

<a id="sym-507128"></a>

## UCinePrestreamingRecorderSetting::GetFooterText

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Public/CinePrestreamingRecorderSetting.h, строка 53 · prototype

```
FText UCinePrestreamingRecorderSetting::GetFooterText(UMoviePipelineExecutorJob * InJob) const
```

[Разбор связанной реализации](symbols-0508.md#sym-507061)

<a id="sym-507129"></a>

## UCinePrestreamingRecorderSetting::SetupForPipelineImpl

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Public/CinePrestreamingRecorderSetting.h, строка 56 · prototype

```
void UCinePrestreamingRecorderSetting::SetupForPipelineImpl(UMoviePipeline * InPipeline)
```

[Разбор связанной реализации](symbols-0508.md#sym-507050)

<a id="sym-507130"></a>

## UCinePrestreamingRecorderSetting::TeardownForPipelineImpl

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Public/CinePrestreamingRecorderSetting.h, строка 57 · prototype

```
void UCinePrestreamingRecorderSetting::TeardownForPipelineImpl(UMoviePipeline * InPipeline)
```

[Разбор связанной реализации](symbols-0508.md#sym-507053)

<a id="sym-507131"></a>

## UCinePrestreamingRecorderSetting::OnBeginFrame_GameThread

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Public/CinePrestreamingRecorderSetting.h, строка 61 · prototype

```
void UCinePrestreamingRecorderSetting::OnBeginFrame_GameThread()
```

[Разбор связанной реализации](symbols-0508.md#sym-507054)

<a id="sym-507132"></a>

## UCinePrestreamingRecorderSetting::OnEndFrame_GameThread

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Public/CinePrestreamingRecorderSetting.h, строка 62 · prototype

```
void UCinePrestreamingRecorderSetting::OnEndFrame_GameThread()
```

[Разбор связанной реализации](symbols-0508.md#sym-507056)

<a id="sym-507133"></a>

## UCinePrestreamingRecorderSetting::OnEndFrame_RenderThread

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Public/CinePrestreamingRecorderSetting.h, строка 63 · prototype

```
void UCinePrestreamingRecorderSetting::OnEndFrame_RenderThread()
```

[Разбор связанной реализации](symbols-0508.md#sym-507058)

<a id="sym-507134"></a>

## UCinePrestreamingRecorderSetting::ModifyTargetSequences

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Public/CinePrestreamingRecorderSetting.h, строка 64 · prototype

```
void UCinePrestreamingRecorderSetting::ModifyTargetSequences(const TArray<FMoviePipelineCinePrestreamingGeneratedData> & InData)
```

[Разбор связанной реализации](symbols-0508.md#sym-507060)

<a id="sym-507135"></a>

## UCinePrestreamingRecorderSetting::CreateAssetsFromData

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreamingEditor/Public/CinePrestreamingRecorderSetting.h, строка 65 · prototype

```
void UCinePrestreamingRecorderSetting::CreateAssetsFromData()
```

[Разбор связанной реализации](symbols-0508.md#sym-507059)

<a id="sym-507136"></a>

## USequencerSectionBP::USequencerSectionBP

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracks/Private/SequencerSectionBP.cpp, строка 12 · function

```
USequencerSectionBP::USequencerSectionBP(const FObjectInitializer & ObjInit)
```

AST · строки 12–18

```
13 Инициализирует — : Super(ObjInit)
17 Вызывает SetFlags(RF_Public)
```

<a id="sym-507137"></a>

## USequencerSectionBP::ImportEntityImpl

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracks/Private/SequencerSectionBP.cpp, строка 21 · function

```
void USequencerSectionBP::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST с фрагментами · строки 21–38

```
23 Объявляет — using namespace UE::MovieScene;
25 Объявляет — USequencerTrackBP* CustomTrack = GetTypedOuter<USequencerTrackBP>();
26 Если (CustomTrack->TrackInstanceType.Get())
28   Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
30   Объявляет — FGuid ObjectBindingID = Params.GetObjectBindingID();
31   Вызывает OutImportedEntity->AddBuilder( FEntityBuilder() .Add(BuiltInComponents->TrackInstance, FMovieSceneTrackInstanceComponent{ decltype(FMovieSceneTrackInstanceComponent::Owner)(this), CustomTrack->TrackInstanceType }) .AddConditional(BuiltInComponents->GenericObjectBinding, ObjectBindingID, ObjectBindingID.IsValid()) .AddTagConditional(BuiltInComponents->Tags.Root, !ObjectBindingID.IsValid()) )
```

<a id="sym-507138"></a>

## USequencerTrackBP::CreateNewSection

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracks/Private/SequencerTrackBP.cpp, строка 7 · function

```
UMovieSceneSection * USequencerTrackBP::CreateNewSection()
```

AST · строки 7–24

```
9 Если (UClass* Class = DefaultSectionType.Get())
11   Возвращает NewObject<USequencerSectionBP>(this, Class, NAME_None, RF_Transactional)
14 Перебор — for (TSubclassOf<USequencerSectionBP> SupportedSection : SupportedSections)
16   Если (UClass* Class = SupportedSection.Get())
18     Возвращает NewObject<USequencerSectionBP>(this, Class, NAME_None, RF_Transactional)
22 Вызывает ensureMsgf(false, TEXT("Track does not have any supported section types. Returning a base class to avoid crashing."))
23 Возвращает NewObject<UMovieSceneSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-507139"></a>

## USequencerTrackBP::GetAssetRegistryTags

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracks/Private/SequencerTrackBP.cpp, строка 26 · function

```
void USequencerTrackBP::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

AST · строки 26–31

```
28 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
29 Вызывает Super::GetAssetRegistryTags(OutTags)
30 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-507140"></a>

## USequencerTrackBP::GetAssetRegistryTags

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracks/Private/SequencerTrackBP.cpp, строка 33 · function

```
void USequencerTrackBP::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

Передаёт управление Super::GetAssetRegistryTags с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает Super::GetAssetRegistryTags(Context)
```

<a id="sym-507141"></a>

## USequencerTrackInstanceBP::GetAnimatedObject

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracks/Private/SequencerTrackInstanceBP.cpp, строка 10 · function

```
UObject * USequencerTrackInstanceBP::GetAnimatedObject() const
```

Возвращает результат Super::GetAnimatedObject без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает Super::GetAnimatedObject()
```

<a id="sym-507142"></a>

## USequencerTrackInstanceBP::GetInputs

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracks/Private/SequencerTrackInstanceBP.cpp, строка 15 · function

```
TArray<FSequencerTrackInstanceInput> USequencerTrackInstanceBP::GetInputs() const
```

AST · строки 15–39

```
17 Объявляет — using namespace UE::MovieScene;
19 Объявляет — TArray<FSequencerTrackInstanceInput> Result;
21 Объявляет — TArrayView<const FMovieSceneTrackInstanceInput> InputsView = Super::GetInputs();
22 Вызывает Result.Reserve(InputsView.Num())
24 Перебор — for (const FMovieSceneTrackInstanceInput& Input : InputsView)
26   Объявляет — FSequencerTrackInstanceInput ThisInput;
27   Записывает в ThisInput.Section значение CastChecked<USequencerSectionBP>(Input.Section)
29   Объявляет — const FInstanceRegistry* InstanceRegistry = GetLinker()->GetInstanceRegistry();
30   Если (ensure(InstanceRegistry->IsHandleValid(Input.InstanceHandle)))
32     Записывает в ThisInput.Context значение InstanceRegistry->GetInstance(Input.InstanceHandle).GetContext()
35   Вызывает Result.Add(ThisInput)
38 Возвращает Result
```

<a id="sym-507143"></a>

## USequencerTrackInstanceBP::GetNumInputs

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracks/Private/SequencerTrackInstanceBP.cpp, строка 41 · function

```
int32 USequencerTrackInstanceBP::GetNumInputs() const
```

AST · строки 41–44

```
43 Возвращает GetInputs().Num()
```

<a id="sym-507144"></a>

## USequencerTrackInstanceBP::GetInput

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracks/Private/SequencerTrackInstanceBP.cpp, строка 47 · function

```
FSequencerTrackInstanceInput USequencerTrackInstanceBP::GetInput(int32 Index) const
```

AST · строки 47–70

```
49 Объявляет — using namespace UE::MovieScene;
51 Объявляет — TArrayView<const FMovieSceneTrackInstanceInput> InputsView = Super::GetInputs();
52 Если (!InputsView.IsValidIndex(Index))
54   Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Attempting to acces input %d from an array of size %d."), Index, InputsView.Num()), ELogVerbosity::Error)
55   Возвращает FSequencerTrackInstanceInput()
58 Объявляет — FMovieSceneTrackInstanceInput Input = InputsView[Index];
60 Объявляет — FSequencerTrackInstanceInput Result;
61 Записывает в Result.Section значение CastChecked<USequencerSectionBP>(Input.Section)
63 Объявляет — const FInstanceRegistry* InstanceRegistry = GetLinker()->GetInstanceRegistry();
64 Если (ensure(InstanceRegistry->IsHandleValid(Input.InstanceHandle)))
66   Записывает в Result.Context значение InstanceRegistry->GetInstance(Input.InstanceHandle).GetContext()
69 Возвращает Result
```

<a id="sym-507145"></a>

## USequencerTrackInstanceBP::OnInputAdded

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracks/Private/SequencerTrackInstanceBP.cpp, строка 72 · function

```
void USequencerTrackInstanceBP::OnInputAdded(const FMovieSceneTrackInstanceInput & InInput)
```

AST · строки 72–86

```
74 Объявляет — using namespace UE::MovieScene;
76 Объявляет — FSequencerTrackInstanceInput Result;
77 Записывает в Result.Section значение CastChecked<USequencerSectionBP>(InInput.Section)
79 Объявляет — const FInstanceRegistry* InstanceRegistry = GetLinker()->GetInstanceRegistry();
80 Если (ensure(InstanceRegistry->IsHandleValid(InInput.InstanceHandle)))
82   Записывает в Result.Context значение InstanceRegistry->GetInstance(InInput.InstanceHandle).GetContext()
85 Вызывает K2_OnInputAdded(Result)
```

<a id="sym-507146"></a>

## USequencerTrackInstanceBP::OnInputRemoved

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracks/Private/SequencerTrackInstanceBP.cpp, строка 88 · function

```
void USequencerTrackInstanceBP::OnInputRemoved(const FMovieSceneTrackInstanceInput & InInput)
```

AST · строки 88–102

```
90 Объявляет — using namespace UE::MovieScene;
92 Объявляет — FSequencerTrackInstanceInput Result;
93 Записывает в Result.Section значение CastChecked<USequencerSectionBP>(InInput.Section)
95 Объявляет — const FInstanceRegistry* InstanceRegistry = GetLinker()->GetInstanceRegistry();
96 Если (ensure(InstanceRegistry->IsHandleValid(InInput.InstanceHandle)))
98   Записывает в Result.Context значение InstanceRegistry->GetInstance(InInput.InstanceHandle).GetContext()
101 Вызывает K2_OnInputRemoved(Result)
```

<a id="sym-507147"></a>

## USequencerTrackInstanceBP::OnDestroyed

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracks/Private/SequencerTrackInstanceBP.cpp, строка 105 · function

```
void USequencerTrackInstanceBP::OnDestroyed()
```

AST · строки 105–124

```
107 Объявляет — using namespace UE::MovieScene;
109 Объявляет — TArrayView<const FMovieSceneTrackInstanceInput> InputsView = Super::GetInputs();
110 Перебор — for (const FMovieSceneTrackInstanceInput& Input : InputsView)
112   Объявляет — FSequencerTrackInstanceInput ThisInput;
113   Записывает в ThisInput.Section значение CastChecked<USequencerSectionBP>(Input.Section)
115   Объявляет — const FInstanceRegistry* InstanceRegistry = GetLinker()->GetInstanceRegistry();
116   Если (ensure(InstanceRegistry->IsHandleValid(Input.InstanceHandle)))
118     Записывает в ThisInput.Context значение InstanceRegistry->GetInstance(Input.InstanceHandle).GetContext()
121   Вызывает K2_OnInputRemoved(ThisInput)
123 Вызывает K2_OnDestroyed()
```

<a id="sym-507148"></a>

## IMPLEMENT_MODULE

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracks/Private/SequencerTrackInstanceBP.cpp, строка 127 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,CustomizableSequencerTracks)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-507149"></a>

## USequencerSectionBP::USequencerSectionBP

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracks/Public/SequencerSectionBP.h, строка 21 · prototype

```
USequencerSectionBP::USequencerSectionBP(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0508.md#sym-507136)

<a id="sym-507150"></a>

## USequencerSectionBP::ImportEntityImpl

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracks/Public/SequencerSectionBP.h, строка 25 · prototype

```
void USequencerSectionBP::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-0508.md#sym-507137)

<a id="sym-507151"></a>

## USequencerTrackBP::SupportsMultipleRows

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracks/Public/SequencerTrackBP.h, строка 56 · function

```
bool USequencerTrackBP::SupportsMultipleRows() const
```

AST · строки 56–56

```
56 Возвращает bSupportsMultipleRows
```

<a id="sym-507152"></a>

## USequencerTrackBP::SupportsEasing

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracks/Public/SequencerTrackBP.h, строка 57 · function

```
EMovieSceneTrackEasingSupportFlags USequencerTrackBP::SupportsEasing(FMovieSceneSupportsEasingParams & Params) const
```

Выбирает возвращаемое выражение по условию bSupportsBlending. При истинном условии вычисляется EMovieSceneTrackEasingSupportFlags::All, при ложном — EMovieSceneTrackEasingSupportFlags::None.

AST · строки 57–57

```
57 Возвращает bSupportsBlending ? EMovieSceneTrackEasingSupportFlags::All : EMovieSceneTrackEasingSupportFlags::None
```

<a id="sym-507153"></a>

## USequencerTrackBP::SupportsType

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracks/Public/SequencerTrackBP.h, строка 58 · function

```
bool USequencerTrackBP::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 58–58

```
58 Возвращает DefaultSectionType == SectionClass || SupportedSections.Contains(SectionClass)
```

<a id="sym-507154"></a>

## USequencerTrackBP::CreateNewSection

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracks/Public/SequencerTrackBP.h, строка 59 · prototype

```
UMovieSceneSection * USequencerTrackBP::CreateNewSection()
```

[Разбор связанной реализации](symbols-0508.md#sym-507138)

<a id="sym-507155"></a>

## USequencerTrackBP::GetAllSections

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracks/Public/SequencerTrackBP.h, строка 61 · function

```
const TArray<UMovieSceneSection * > & USequencerTrackBP::GetAllSections() const
```

Границы Ctags · строки 61–61

```
61 Возвращает Sections
```

<a id="sym-507156"></a>

## USequencerTrackBP::AddSection

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracks/Public/SequencerTrackBP.h, строка 62 · function

```
void USequencerTrackBP::AddSection(UMovieSceneSection & Section)
```

Передаёт управление Sections.AddUnique с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 62–62

```
62 Вызывает Sections.AddUnique(&Section)
```

<a id="sym-507157"></a>

## USequencerTrackBP::RemoveSection

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracks/Public/SequencerTrackBP.h, строка 63 · function

```
void USequencerTrackBP::RemoveSection(UMovieSceneSection & Section)
```

Передаёт управление Sections.Remove с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 63–63

```
63 Вызывает Sections.Remove(&Section)
```

<a id="sym-507158"></a>

## USequencerTrackBP::RemoveSectionAt

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracks/Public/SequencerTrackBP.h, строка 64 · function

```
void USequencerTrackBP::RemoveSectionAt(int32 SectionIndex)
```

Передаёт управление Sections.RemoveAt с аргументами SectionIndex. Сам вызов записан как отдельная инструкция.

AST · строки 64–64

```
64 Вызывает Sections.RemoveAt(SectionIndex)
```

<a id="sym-507159"></a>

## USequencerTrackBP::HasSection

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracks/Public/SequencerTrackBP.h, строка 65 · function

```
bool USequencerTrackBP::HasSection(const UMovieSceneSection & Section) const
```

Возвращает результат Sections.Contains с аргументами &Section. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает Sections.Contains(&Section)
```

<a id="sym-507160"></a>

## USequencerTrackBP::IsEmpty

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracks/Public/SequencerTrackBP.h, строка 66 · function

```
bool USequencerTrackBP::IsEmpty() const
```

AST · строки 66–66

```
66 Возвращает Sections.Num() == 0
```

<a id="sym-507161"></a>

## USequencerTrackBP::GetAssetRegistryTags

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracks/Public/SequencerTrackBP.h, строка 68 · prototype

```
void USequencerTrackBP::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0508.md#sym-507140)

<a id="sym-507162"></a>

## USequencerTrackBP::GetAssetRegistryTags

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracks/Public/SequencerTrackBP.h, строка 70 · prototype

```
void USequencerTrackBP::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

[Разбор связанной реализации](symbols-0508.md#sym-507139)

<a id="sym-507163"></a>

## FSequencerTrackInstanceInput::FSequencerTrackInstanceInput

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracks/Public/SequencerTrackInstanceBP.h, строка 17 · function

```
FSequencerTrackInstanceInput::FSequencerTrackInstanceInput()
```

AST · строки 17–20

```
18 Инициализирует — : Section(nullptr) , Context(FMovieSceneEvaluationRange(0, FFrameRate()))
20 Пустое тело функции.
```

<a id="sym-507164"></a>

## USequencerTrackInstanceBP::K2_OnInitialize

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracks/Public/SequencerTrackInstanceBP.h, строка 40 · prototype

```
void USequencerTrackInstanceBP::K2_OnInitialize()
```

Явное объявление · строки 40–40

```
40 Объявляет событие USequencerTrackInstanceBP::K2_OnInitialize для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-507165"></a>

## USequencerTrackInstanceBP::K2_OnUpdate

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracks/Public/SequencerTrackInstanceBP.h, строка 43 · prototype

```
void USequencerTrackInstanceBP::K2_OnUpdate()
```

Явное объявление · строки 43–43

```
43 Объявляет событие USequencerTrackInstanceBP::K2_OnUpdate для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-507166"></a>

## USequencerTrackInstanceBP::K2_OnBeginUpdateInputs

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracks/Public/SequencerTrackInstanceBP.h, строка 46 · prototype

```
void USequencerTrackInstanceBP::K2_OnBeginUpdateInputs()
```

Явное объявление · строки 46–46

```
46 Объявляет событие USequencerTrackInstanceBP::K2_OnBeginUpdateInputs для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-507167"></a>

## USequencerTrackInstanceBP::K2_OnInputAdded

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracks/Public/SequencerTrackInstanceBP.h, строка 49 · prototype

```
void USequencerTrackInstanceBP::K2_OnInputAdded(FSequencerTrackInstanceInput Input)
```

Явное объявление · строки 49–49

```
49 Объявляет событие USequencerTrackInstanceBP::K2_OnInputAdded для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-507168"></a>

## USequencerTrackInstanceBP::K2_OnInputRemoved

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracks/Public/SequencerTrackInstanceBP.h, строка 52 · prototype

```
void USequencerTrackInstanceBP::K2_OnInputRemoved(FSequencerTrackInstanceInput Input)
```

Явное объявление · строки 52–52

```
52 Объявляет событие USequencerTrackInstanceBP::K2_OnInputRemoved для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-507169"></a>

## USequencerTrackInstanceBP::K2_OnEndUpdateInputs

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracks/Public/SequencerTrackInstanceBP.h, строка 55 · prototype

```
void USequencerTrackInstanceBP::K2_OnEndUpdateInputs()
```

Явное объявление · строки 55–55

```
55 Объявляет событие USequencerTrackInstanceBP::K2_OnEndUpdateInputs для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-507170"></a>

## USequencerTrackInstanceBP::K2_OnDestroyed

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracks/Public/SequencerTrackInstanceBP.h, строка 58 · prototype

```
void USequencerTrackInstanceBP::K2_OnDestroyed()
```

Явное объявление · строки 58–58

```
58 Объявляет событие USequencerTrackInstanceBP::K2_OnDestroyed для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-507171"></a>

## USequencerTrackInstanceBP::GetAnimatedObject

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracks/Public/SequencerTrackInstanceBP.h, строка 63 · prototype

```
UObject * USequencerTrackInstanceBP::GetAnimatedObject() const
```

[Разбор связанной реализации](symbols-0508.md#sym-507141)

<a id="sym-507172"></a>

## USequencerTrackInstanceBP::GetInputs

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracks/Public/SequencerTrackInstanceBP.h, строка 66 · prototype

```
TArray<FSequencerTrackInstanceInput> USequencerTrackInstanceBP::GetInputs() const
```

[Разбор связанной реализации](symbols-0508.md#sym-507142)

<a id="sym-507173"></a>

## USequencerTrackInstanceBP::GetNumInputs

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracks/Public/SequencerTrackInstanceBP.h, строка 69 · prototype

```
int32 USequencerTrackInstanceBP::GetNumInputs() const
```

[Разбор связанной реализации](symbols-0508.md#sym-507143)

<a id="sym-507174"></a>

## USequencerTrackInstanceBP::GetInput

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracks/Public/SequencerTrackInstanceBP.h, строка 72 · prototype

```
FSequencerTrackInstanceInput USequencerTrackInstanceBP::GetInput(int32 Index) const
```

[Разбор связанной реализации](symbols-0508.md#sym-507144)

<a id="sym-507175"></a>

## USequencerTrackInstanceBP::OnInitialize

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracks/Public/SequencerTrackInstanceBP.h, строка 76 · function

```
void USequencerTrackInstanceBP::OnInitialize()
```

Передаёт управление K2_OnInitialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 76–76

```
76 Вызывает K2_OnInitialize()
```

<a id="sym-507176"></a>

## USequencerTrackInstanceBP::OnAnimate

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracks/Public/SequencerTrackInstanceBP.h, строка 78 · function

```
void USequencerTrackInstanceBP::OnAnimate()
```

Передаёт управление K2_OnUpdate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 78–78

```
78 Вызывает K2_OnUpdate()
```

<a id="sym-507177"></a>

## USequencerTrackInstanceBP::OnBeginUpdateInputs

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracks/Public/SequencerTrackInstanceBP.h, строка 80 · function

```
void USequencerTrackInstanceBP::OnBeginUpdateInputs()
```

Передаёт управление K2_OnBeginUpdateInputs без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 80–80

```
80 Вызывает K2_OnBeginUpdateInputs()
```

<a id="sym-507178"></a>

## USequencerTrackInstanceBP::OnInputAdded

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracks/Public/SequencerTrackInstanceBP.h, строка 82 · prototype

```
void USequencerTrackInstanceBP::OnInputAdded(const FMovieSceneTrackInstanceInput & InInput)
```

[Разбор связанной реализации](symbols-0508.md#sym-507145)

<a id="sym-507179"></a>

## USequencerTrackInstanceBP::OnInputRemoved

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracks/Public/SequencerTrackInstanceBP.h, строка 84 · prototype

```
void USequencerTrackInstanceBP::OnInputRemoved(const FMovieSceneTrackInstanceInput & InInput)
```

[Разбор связанной реализации](symbols-0508.md#sym-507146)

<a id="sym-507180"></a>

## USequencerTrackInstanceBP::OnEndUpdateInputs

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracks/Public/SequencerTrackInstanceBP.h, строка 86 · function

```
void USequencerTrackInstanceBP::OnEndUpdateInputs()
```

Передаёт управление K2_OnEndUpdateInputs без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 86–86

```
86 Вызывает K2_OnEndUpdateInputs()
```

<a id="sym-507181"></a>

## USequencerTrackInstanceBP::OnDestroyed

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracks/Public/SequencerTrackInstanceBP.h, строка 88 · prototype

```
void USequencerTrackInstanceBP::OnDestroyed()
```

[Разбор связанной реализации](symbols-0508.md#sym-507147)

<a id="sym-507182"></a>

## FCustomizableSequencerTracksEditorModule::StartupModule

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracksEditor/Private/CustomizableSequencerTracksEditorModule.cpp, строка 12 · function

```
void FCustomizableSequencerTracksEditorModule::StartupModule()
```

AST · строки 12–18

```
14 Объявляет — ISequencerModule& SequencerModule = FModuleManager::Get().LoadModuleChecked<ISequencerModule>("Sequencer");
15 Записывает в CustomTrackEditorHandle значение SequencerModule.RegisterTrackEditor(FOnCreateTrackEditor::CreateStatic(&FSequencerTrackBPEditor::CreateTrackEditor))
17 Вызывает FCustomizableSequencerTracksStyle::Get()
```

<a id="sym-507183"></a>

## FCustomizableSequencerTracksEditorModule::ShutdownModule

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracksEditor/Private/CustomizableSequencerTracksEditorModule.cpp, строка 19 · function

```
void FCustomizableSequencerTracksEditorModule::ShutdownModule()
```

AST · строки 19–25

```
21 Если (ISequencerModule* SequencerModule = FModuleManager::Get().GetModulePtr<ISequencerModule>("Sequencer"))
23   Вызывает SequencerModule->UnRegisterTrackEditor(CustomTrackEditorHandle)
```

<a id="sym-507184"></a>

## IMPLEMENT_MODULE

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracksEditor/Private/CustomizableSequencerTracksEditorModule.cpp, строка 28 · prototype

```
IMPLEMENT_MODULE(FCustomizableSequencerTracksEditorModule,CustomizableSequencerTracksEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-507185"></a>

## FCustomizableSequencerTracksStyle::FCustomizableSequencerTracksStyle

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracksEditor/Private/CustomizableSequencerTracksStyle.cpp, строка 10 · function

```
FCustomizableSequencerTracksStyle::FCustomizableSequencerTracksStyle()
```

AST · строки 10–14

```
11 Инициализирует — : FSlateStyleSet(StyleName)
13 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-507186"></a>

## FCustomizableSequencerTracksStyle::~FCustomizableSequencerTracksStyle

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracksEditor/Private/CustomizableSequencerTracksStyle.cpp, строка 16 · function

```
FCustomizableSequencerTracksStyle::~FCustomizableSequencerTracksStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-507187"></a>

## FCustomizableSequencerTracksStyle::Get

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracksEditor/Private/CustomizableSequencerTracksStyle.cpp, строка 21 · function

```
FCustomizableSequencerTracksStyle & FCustomizableSequencerTracksStyle::Get()
```

Границы Ctags · строки 21–25

```
23 Объявляет — static FCustomizableSequencerTracksStyle Inst;
24 Возвращает Inst
```

<a id="sym-507188"></a>

## FCustomizableSequencerTracksStyle::RegisterNewTrackType

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracksEditor/Private/CustomizableSequencerTracksStyle.cpp, строка 27 · function

```
void FCustomizableSequencerTracksStyle::RegisterNewTrackType(TSubclassOf<USequencerTrackBP> TrackType)
```

AST · строки 27–35

```
29 Объявляет — UClass* Class = TrackType.Get();
30 Если (Class)
32   Объявляет — USequencerTrackBP* CDO = Cast<USequencerTrackBP>(Class->GetDefaultObject());
33   Вызывает Set(Class->GetFName(), new FSlateBrush(CDO->Icon))
```

<a id="sym-507189"></a>

## FCustomizableSequencerTracksStyle::Get

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracksEditor/Private/CustomizableSequencerTracksStyle.h, строка 16 · prototype

```
FCustomizableSequencerTracksStyle & FCustomizableSequencerTracksStyle::Get()
```

[Разбор связанной реализации](symbols-0508.md#sym-507187)

Комментарий исходника

```
Access the singleton instance for this style set
```

<a id="sym-507190"></a>

## FCustomizableSequencerTracksStyle::RegisterNewTrackType

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracksEditor/Private/CustomizableSequencerTracksStyle.h, строка 18 · prototype

```
void FCustomizableSequencerTracksStyle::RegisterNewTrackType(TSubclassOf<USequencerTrackBP> TrackType)
```

[Разбор связанной реализации](symbols-0508.md#sym-507188)

<a id="sym-507191"></a>

## FCustomizableSequencerTracksStyle::FCustomizableSequencerTracksStyle

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracksEditor/Private/CustomizableSequencerTracksStyle.h, строка 22 · prototype

```
FCustomizableSequencerTracksStyle::FCustomizableSequencerTracksStyle()
```

[Разбор связанной реализации](symbols-0508.md#sym-507185)

<a id="sym-507192"></a>

## FCustomizableSequencerTracksStyle::~FCustomizableSequencerTracksStyle

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracksEditor/Private/CustomizableSequencerTracksStyle.h, строка 23 · prototype

```
FCustomizableSequencerTracksStyle::~FCustomizableSequencerTracksStyle()
```

[Разбор связанной реализации](symbols-0508.md#sym-507186)

<a id="sym-507193"></a>

## __anond7f314360111::DiscoverCustomTrackTypes

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracksEditor/Private/SequencerTrackBPEditor.cpp, строка 31 · function

```
TArray<FAssetData> __anond7f314360111::DiscoverCustomTrackTypes()
```

AST · строки 31–70

```
33 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
35 Объявляет — TArray<FAssetData> ValidClasses;
37 Объявляет — FString DesiredClassName = FString::Printf(TEXT("/Script/CoreUObject.Class'%s'"), *USequencerTrackBP::StaticClass()->GetPathName());
39 Объявляет — FARFilter Filter;
40 Вызывает Filter.TagsAndValues.Add(FBlueprintTags::NativeParentClassPath, MoveTemp(DesiredClassName))
41 Вызывает AssetRegistryModule.Get().GetAssets(Filter, ValidClasses)
44 Объявляет — TSet<FName> ExistingPaths;
45 Перебор — for (const FAssetData& Asset : ValidClasses)
47   Объявляет — FAssetDataTagMapSharedView::FFindTagResult GeneratedClassPathTag = Asset.TagsAndValues.FindTag(FBlueprintTags::GeneratedClassPath);
48   Если (GeneratedClassPathTag.IsSet())
50     Объявляет — FString ObjectPath = FPackageName::ExportTextPathToObjectPath(GeneratedClassPathTag.GetValue());
51     Вызывает ExistingPaths.Add(*ObjectPath)
56 Объявляет — UClass* CustomSequencerTrackClass = USequencerTrackBP::StaticClass();
57 Цикл — for (TObjectIterator<UClass> ClassIterator; ClassIterator; ++ClassIterator)
59   Объявляет — UClass* Class = *ClassIterator;
60   Если (Class->IsChildOf(CustomSequencerTrackClass) && !Class->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists) && Class->GetAuthoritativeClass() == Class && Class != CustomSequencerTrackClass)
62     Если (!ExistingPaths.Contains(*Class->GetPathName()))
64       Вызывает ValidClasses.Add(*ClassIterator)
69 Возвращает ValidClasses
```

<a id="sym-507194"></a>

## __anond7f314360111::LoadClassFromAssetData

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracksEditor/Private/SequencerTrackBPEditor.cpp, строка 72 · function

```
UClass * __anond7f314360111::LoadClassFromAssetData(const FAssetData & AssetData)
```

AST · строки 72–97

```
74 Объявляет — UObject* LoadedAsset = AssetData.FastGetAsset();
75 Если (!LoadedAsset)
77   Объявляет — FScopedSlowTask SlowTask(1.f, FText::Format(LOCTEXT("LoadingClass", "Loading asset {0}"), FText::FromName(AssetData.AssetName)));
78   Вызывает SlowTask.MakeDialogDelayed(1.f)
80   Записывает в LoadedAsset значение AssetData.GetAsset()
83 Если (!LoadedAsset)
85   Возвращает nullptr
88 Если (UClass* DirectClass = Cast<UClass>(LoadedAsset))
90   Возвращает DirectClass
92 Иначе
92   Если (UBlueprint* Blueprint = Cast<UBlueprint>(LoadedAsset))
94     Возвращает Blueprint->GeneratedClass
96 Возвращает nullptr
```

<a id="sym-507195"></a>

## FCustomSection::FCustomSection

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracksEditor/Private/SequencerTrackBPEditor.cpp, строка 102 · function

```
FCustomSection::FCustomSection(UMovieSceneSection * InSection)
```

AST · строки 102–104

```
103 Инициализирует — : Section(InSection)
104 Пустое тело функции.
```

<a id="sym-507196"></a>

## FCustomSection::GetSectionObject

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracksEditor/Private/SequencerTrackBPEditor.cpp, строка 106 · function

```
UMovieSceneSection * FCustomSection::GetSectionObject()
```

AST · строки 106–109

```
108 Возвращает Section
```

<a id="sym-507197"></a>

## FCustomSection::OnPaintSection

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracksEditor/Private/SequencerTrackBPEditor.cpp, строка 111 · function

```
int32 FCustomSection::OnPaintSection(FSequencerSectionPainter & Painter) const
```

Возвращает результат Painter.PaintSectionBackground без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает Painter.PaintSectionBackground()
```

<a id="sym-507198"></a>

## FCustomSection::AddReferencedObjects

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracksEditor/Private/SequencerTrackBPEditor.cpp, строка 116 · function

```
void FCustomSection::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами Section. Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает Collector.AddReferencedObject(Section)
```

<a id="sym-507199"></a>

## FCustomSection::GetReferencerName

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracksEditor/Private/SequencerTrackBPEditor.cpp, строка 120 · function

```
FString FCustomSection::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FCustomSection". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает TEXT("FCustomSection")
```

<a id="sym-507200"></a>

## FSequencerTrackBPEditor::FSequencerTrackBPEditor

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracksEditor/Private/SequencerTrackBPEditor.cpp, строка 129 · function

```
FSequencerTrackBPEditor::FSequencerTrackBPEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 129–131

```
130 Инициализирует — : FMovieSceneTrackEditor(InSequencer)
131 Пустое тело функции.
```

<a id="sym-507201"></a>

## FSequencerTrackBPEditor::MakeSectionInterface

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracksEditor/Private/SequencerTrackBPEditor.cpp, строка 134 · function

```
TSharedRef<ISequencerSection> FSequencerTrackBPEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

AST · строки 134–137

```
136 Возвращает MakeShared<FCustomSection>(&SectionObject)
```

<a id="sym-507202"></a>

## FSequencerTrackBPEditor::BuildObjectBindingTrackMenu

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracksEditor/Private/SequencerTrackBPEditor.cpp, строка 140 · function

```
void FSequencerTrackBPEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

AST · строки 140–181

```
142 Объявляет — FCustomizableSequencerTracksStyle& StyleSet = FCustomizableSequencerTracksStyle::Get();
144 Объявляет — TArray<FAssetData> TrackTypes = DiscoverCustomTrackTypes();
147 Объявляет — FName TrackTypeTagName = GET_MEMBER_NAME_CHECKED(USequencerTrackBP, TrackType);
148 Перебор — for (const FAssetData& Asset : TrackTypes)
150   Объявляет — FAssetDataTagMapSharedView::FFindTagResult TrackTypeTag = Asset.TagsAndValues.FindTag(TrackTypeTagName);
151   Если (TrackTypeTag.IsSet() && TrackTypeTag.GetValue() == TEXT("RootTrack"))
153     Переходит к следующей итерации — continue;
157   Объявляет — UClass* ThisClass = LoadClassFromAssetData(Asset);
158   Если (!ThisClass)
160     Переходит к следующей итерации — continue;
163   Объявляет — USequencerTrackBP* CDO = Cast<USequencerTrackBP>(ThisClass->GetDefaultObject());
165   Если (ObjectClass && CDO->SupportedObjectType && !ObjectClass->IsChildOf(CDO->SupportedObjectType))
167     Переходит к следующей итерации — continue;
170   Вызывает StyleSet.RegisterNewTrackType(ThisClass)
172   Вызывает MenuBuilder.AddMenuEntry( FText::FromName(Asset.AssetName), FText(), FSlateIcon(StyleSet.GetStyleSetName(), ThisClass->GetFName()), FUIAction( FExecuteAction::CreateSP(this, &FSequencerTrackBPEditor::AddNewObjectBindingTrack, Asset, ObjectBindings) ) )
```

<a id="sym-507203"></a>

## FSequencerTrackBPEditor::BuildAddTrackMenu

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracksEditor/Private/SequencerTrackBPEditor.cpp, строка 183 · function

```
void FSequencerTrackBPEditor::BuildAddTrackMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 183–216

```
185 Объявляет — FCustomizableSequencerTracksStyle& StyleSet = FCustomizableSequencerTracksStyle::Get();
187 Объявляет — TArray<FAssetData> TrackTypes = DiscoverCustomTrackTypes();
190 Объявляет — FName TrackTypeTagName = GET_MEMBER_NAME_CHECKED(USequencerTrackBP, TrackType);
191 Перебор — for (const FAssetData& Asset : TrackTypes)
193   Объявляет — FAssetDataTagMapSharedView::FFindTagResult TrackTypeTag = Asset.TagsAndValues.FindTag(TrackTypeTagName);
195   Если (TrackTypeTag.IsSet() && TrackTypeTag.GetValue() == TEXT("RootTrack"))
197     Объявляет — UClass* ThisClass = LoadClassFromAssetData(Asset);
198     Если (!ThisClass)
200       Переходит к следующей итерации — continue;
203     Вызывает StyleSet.RegisterNewTrackType(ThisClass)
205     Вызывает MenuBuilder.AddMenuEntry( FText::FromName(Asset.AssetName), FText(), FSlateIcon(StyleSet.GetStyleSetName(), ThisClass->GetFName()), FUIAction( FExecuteAction::CreateSP(this, &FSequencerTrackBPEditor::AddNewTrack, Asset) ) )
```

<a id="sym-507204"></a>

## FSequencerTrackBPEditor::BuildOutlinerEditWidget

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracksEditor/Private/SequencerTrackBPEditor.cpp, строка 218 · function

```
TSharedPtr<SWidget> FSequencerTrackBPEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

AST · строки 218–292

```
220 Объявляет — USequencerTrackBP* CustomTrack = Cast<USequencerTrackBP>(Track);
221 Если (!CustomTrack)
223   Возвращает nullptr
226 Если (CustomTrack->SupportedSections.Num() > 0)
228   Объявляет — auto SubMenuCallback = [this, CustomTrack]() -> TSharedRef<SWidget> { FMenuBuilder MenuBuilder(true, nullptr); this->MakeMenuEntry(MenuBuilder, CustomTrack, CustomTrack->DefaultSectionType); for (TSubclassOf<USequencerSectionBP> ClassType : CustomTrack->SupportedSections) { this->MakeMenuEntry(MenuBuilder, CustomTrack, ClassType); } return MenuBuilder.MakeWidget(); };
241   Возвращает UE::Sequencer::MakeAddButton(LOCTEXT("AddSectionText", "Section"), FOnGetContent::CreateLambda(SubMenuCallback), Params.ViewModel)
245 Объявляет — UClass* Class = CustomTrack->DefaultSectionType.Get();
246 Если (Class)
248   Объявляет — TWeakPtr<ISequencer> WeakSequencer = GetSequencer();
249   Объявляет — FSlateFontInfo SmallLayoutFont = FCoreStyle::GetDefaultFontStyle("Regular", 8);
251   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .OnClicked_Lambda([this, CustomTrack]() -> FReply { this->CreateNewSection(CustomTrack, CustomTrack->DefaultSectionType); return FReply::Handled(); }) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ForegroundColor(FSlateColor::UseForeground()) .IsEnabled_Lambda([=]() { return WeakSequencer.IsValid() ? !WeakSequencer.Pin()->IsReadOnly() : false; }) .ContentPadding(FMargin(5, 2)) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(0,0,2,0)) [ SNew(SImage) .ColorAndOpacity( FSlateColor::UseForeground() ) .Image(FAppStyle::GetBrush("Plus")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Visibility_Lambda([Hovered = Params.NodeIsHovered]() -> EVisibility { return Hovered.Get() ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed; }) .Text(Class->GetDisplayNameText()) .Font(SmallLayoutFont) .ColorAndOpacity( FSlateColor::UseForeground() ) ] ] ]
291 Возвращает nullptr
```

<a id="sym-507205"></a>

## FSequencerTrackBPEditor::BuildOutlinerEditWidget::__anond7f314360202

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracksEditor/Private/SequencerTrackBPEditor.cpp, строка 229 · function

```
TSharedRef<SWidget> FSequencerTrackBPEditor::BuildOutlinerEditWidget::__anond7f314360202()
```

Лямбда AST · строки 229–239

```
228 Захват лямбды — [this, CustomTrack]
230 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
232 Вызывает this->MakeMenuEntry(MenuBuilder, CustomTrack, CustomTrack->DefaultSectionType)
233 Перебор — for (TSubclassOf<USequencerSectionBP> ClassType : CustomTrack->SupportedSections)
235   Вызывает this->MakeMenuEntry(MenuBuilder, CustomTrack, ClassType)
238 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-507206"></a>

## FSequencerTrackBPEditor::BuildOutlinerEditWidget::__anond7f314360302

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracksEditor/Private/SequencerTrackBPEditor.cpp, строка 257 · function

```
FReply FSequencerTrackBPEditor::BuildOutlinerEditWidget::__anond7f314360302()
```

Лямбда AST · строки 257–257

```
257 Захват лямбды — [this, CustomTrack]
257 Вызывает this->CreateNewSection(CustomTrack, CustomTrack->DefaultSectionType)
257 Возвращает FReply::Handled()
```

<a id="sym-507207"></a>

## FSequencerTrackBPEditor::BuildOutlinerEditWidget::__anond7f314360402

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracksEditor/Private/SequencerTrackBPEditor.cpp, строка 260 · function

```
FSequencerTrackBPEditor::BuildOutlinerEditWidget::__anond7f314360402()
```

Лямбда AST · строки 260–260

```
260 Захват лямбды — [=]
260 Возвращает WeakSequencer.IsValid() ? !WeakSequencer.Pin()->IsReadOnly() : false
```

<a id="sym-507208"></a>

## FSequencerTrackBPEditor::BuildOutlinerEditWidget::__anond7f314360502

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracksEditor/Private/SequencerTrackBPEditor.cpp, строка 282 · function

```
EVisibility FSequencerTrackBPEditor::BuildOutlinerEditWidget::__anond7f314360502()
```

Лямбда AST · строки 282–282

```
282 Захват лямбды — [Hovered = Params.NodeIsHovered]
282 Возвращает Hovered.Get() ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed
```

<a id="sym-507209"></a>

## FSequencerTrackBPEditor::MakeMenuEntry

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracksEditor/Private/SequencerTrackBPEditor.cpp, строка 294 · function

```
void FSequencerTrackBPEditor::MakeMenuEntry(FMenuBuilder & MenuBuilder,USequencerTrackBP * Track,TSubclassOf<USequencerSectionBP> ClassType)
```

AST · строки 294–301

```
296 Объявляет — UClass* Class = ClassType.Get();
297 Если (Class)
299   Вызывает MenuBuilder.AddMenuEntry(Class->GetDisplayNameText(), Class->GetToolTipText(), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &FSequencerTrackBPEditor::CreateNewSection, Track, ClassType)))
```

<a id="sym-507210"></a>

## FSequencerTrackBPEditor::CreateNewSection

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracksEditor/Private/SequencerTrackBPEditor.cpp, строка 303 · function

```
void FSequencerTrackBPEditor::CreateNewSection(USequencerTrackBP * Track,TSubclassOf<USequencerSectionBP> ClassType)
```

AST · строки 303–326

```
305 Объявляет — TSharedPtr<ISequencer> SequencerPin = GetSequencer();
306 Объявляет — UClass* Class = ClassType.Get();
308 Если (Class && SequencerPin)
310   Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("AddCustomSection_Transaction", "Add New Section From Class {0}"), FText::FromName(Class->GetFName())));
312   Вызывает Track->Modify()
314   Объявляет — USequencerSectionBP* NewSection = NewObject<USequencerSectionBP>(Track, Class, NAME_None, RF_Transactional);
316   Объявляет — FQualifiedFrameTime CurrentTime = SequencerPin->GetLocalTime();
318   Объявляет — const FFrameNumber Duration = (5.f * CurrentTime.Rate).FrameNumber;
319   Вызывает NewSection->SetRange(TRange<FFrameNumber>(CurrentTime.Time.FrameNumber, CurrentTime.Time.FrameNumber + Duration))
320   Вызывает NewSection->InitialPlacement(Track->GetAllSections(), CurrentTime.Time.FrameNumber, Duration.Value, Track->SupportsMultipleRows())
322   Вызывает Track->AddSection(*NewSection)
324   Вызывает SequencerPin->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
```

<a id="sym-507211"></a>

## FSequencerTrackBPEditor::SupportsType

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracksEditor/Private/SequencerTrackBPEditor.cpp, строка 328 · function

```
bool FSequencerTrackBPEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

AST · строки 328–331

```
330 Возвращает Type->IsChildOf(USequencerTrackBP::StaticClass())
```

<a id="sym-507212"></a>

## FSequencerTrackBPEditor::AddNewTrack

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracksEditor/Private/SequencerTrackBPEditor.cpp, строка 333 · function

```
void FSequencerTrackBPEditor::AddNewTrack(FAssetData AssetData)
```

AST · строки 333–359

```
335 Объявляет — UMovieScene* MovieScene = GetFocusedMovieScene();
336 Если (MovieScene == nullptr || MovieScene->IsReadOnly())
338   Завершает вызов без значения
341 Объявляет — UClass* ClassToAdd = LoadClassFromAssetData(AssetData);
342 Если (!ensure(ClassToAdd && ClassToAdd->IsChildOf(USequencerTrackBP::StaticClass())))
345   Завершает вызов без значения
348 Объявляет — const FScopedTransaction Transaction(FText::Format(LOCTEXT("AddCustomTrack_Transaction", "Add Track {0}"), FText::FromName(ClassToAdd->GetFName())));
350 Вызывает MovieScene->Modify()
352 Объявляет — USequencerTrackBP* CustomTrack = CastChecked<USequencerTrackBP>(MovieScene->AddTrack(ClassToAdd));
353 Вызывает CreateNewSection(CustomTrack, CustomTrack->DefaultSectionType)
355 Если (GetSequencer().IsValid())
357   Вызывает GetSequencer()->OnAddTrack(CustomTrack, FGuid())
```

<a id="sym-507213"></a>

## FSequencerTrackBPEditor::AddNewObjectBindingTrack

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracksEditor/Private/SequencerTrackBPEditor.cpp, строка 361 · function

```
void FSequencerTrackBPEditor::AddNewObjectBindingTrack(FAssetData AssetData,TArray<FGuid> InObjectBindings)
```

AST · строки 361–390

```
363 Объявляет — UMovieScene* MovieScene = GetFocusedMovieScene();
364 Если (MovieScene == nullptr || MovieScene->IsReadOnly())
366   Завершает вызов без значения
369 Объявляет — UClass* ClassToAdd = LoadClassFromAssetData(AssetData);
370 Если (!ensure(ClassToAdd && ClassToAdd->IsChildOf(USequencerTrackBP::StaticClass())))
373   Завершает вызов без значения
376 Объявляет — const FScopedTransaction Transaction(FText::Format(LOCTEXT("AddCustomObjectTrack_Transaction", "Add Object Track {0}"), FText::FromName(ClassToAdd->GetFName())));
378 Вызывает MovieScene->Modify()
380 Перебор — for (const FGuid& ObjectBindingID : InObjectBindings)
382   Объявляет — USequencerTrackBP* CustomTrack = CastChecked<USequencerTrackBP>(MovieScene->AddTrack(ClassToAdd, ObjectBindingID));
383   Вызывает CreateNewSection(CustomTrack, CustomTrack->DefaultSectionType)
385   Если (GetSequencer().IsValid())
387     Вызывает GetSequencer()->OnAddTrack(CustomTrack, FGuid())
```

<a id="sym-507214"></a>

## FSequencerTrackBPEditor::CreateTrackEditor

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracksEditor/Private/SequencerTrackBPEditor.h, строка 21 · function

```
TSharedRef<ISequencerTrackEditor> FSequencerTrackBPEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 21–24

```
23 Возвращает MakeShared<FSequencerTrackBPEditor>(InSequencer)
```

<a id="sym-507215"></a>

## FSequencerTrackBPEditor::FSequencerTrackBPEditor

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracksEditor/Private/SequencerTrackBPEditor.h, строка 28 · prototype

```
FSequencerTrackBPEditor::FSequencerTrackBPEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0508.md#sym-507200)

<a id="sym-507216"></a>

## FSequencerTrackBPEditor::BuildOutlinerEditWidget

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracksEditor/Private/SequencerTrackBPEditor.h, строка 32 · prototype

```
TSharedPtr<SWidget> FSequencerTrackBPEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

[Разбор связанной реализации](symbols-0508.md#sym-507204)

<a id="sym-507217"></a>

## FSequencerTrackBPEditor::MakeSectionInterface

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracksEditor/Private/SequencerTrackBPEditor.h, строка 33 · prototype

```
TSharedRef<ISequencerSection> FSequencerTrackBPEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-0508.md#sym-507201)

<a id="sym-507218"></a>

## FSequencerTrackBPEditor::BuildObjectBindingTrackMenu

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracksEditor/Private/SequencerTrackBPEditor.h, строка 34 · prototype

```
void FSequencerTrackBPEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

[Разбор связанной реализации](symbols-0508.md#sym-507202)

<a id="sym-507219"></a>

## FSequencerTrackBPEditor::BuildAddTrackMenu

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracksEditor/Private/SequencerTrackBPEditor.h, строка 35 · prototype

```
void FSequencerTrackBPEditor::BuildAddTrackMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0508.md#sym-507203)

<a id="sym-507220"></a>

## FSequencerTrackBPEditor::SupportsType

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracksEditor/Private/SequencerTrackBPEditor.h, строка 36 · prototype

```
bool FSequencerTrackBPEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

[Разбор связанной реализации](symbols-0508.md#sym-507211)

<a id="sym-507221"></a>

## FSequencerTrackBPEditor::AddNewTrack

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracksEditor/Private/SequencerTrackBPEditor.h, строка 40 · prototype

```
void FSequencerTrackBPEditor::AddNewTrack(FAssetData AssetData)
```

[Разбор связанной реализации](symbols-0508.md#sym-507212)

<a id="sym-507222"></a>

## FSequencerTrackBPEditor::AddNewObjectBindingTrack

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracksEditor/Private/SequencerTrackBPEditor.h, строка 42 · prototype

```
void FSequencerTrackBPEditor::AddNewObjectBindingTrack(FAssetData AssetData,TArray<FGuid> InObjectBindings)
```

[Разбор связанной реализации](symbols-0508.md#sym-507213)

<a id="sym-507223"></a>

## FSequencerTrackBPEditor::MakeMenuEntry

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracksEditor/Private/SequencerTrackBPEditor.h, строка 44 · prototype

```
void FSequencerTrackBPEditor::MakeMenuEntry(FMenuBuilder & MenuBuilder,USequencerTrackBP * Track,TSubclassOf<USequencerSectionBP> ClassType)
```

[Разбор связанной реализации](symbols-0508.md#sym-507209)

<a id="sym-507224"></a>

## FSequencerTrackBPEditor::CreateNewSection

Plugins/MovieScene/CustomizableSequencerTracks/Source/CustomizableSequencerTracksEditor/Private/SequencerTrackBPEditor.h, строка 46 · prototype

```
void FSequencerTrackBPEditor::CreateNewSection(USequencerTrackBP * Track,TSubclassOf<USequencerSectionBP> ClassType)
```

[Разбор связанной реализации](symbols-0508.md#sym-507210)

<a id="sym-507225"></a>

## UAssetDefinition_LevelSequence::GetAssetOpenSupport

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/AssetTools/AssetDefinition_LevelSequence.cpp, строка 11 · function

```
FAssetOpenSupport UAssetDefinition_LevelSequence::GetAssetOpenSupport(const FAssetOpenSupportArgs & OpenSupportArgs) const
```

Возвращает результат FAssetOpenSupport с аргументами OpenSupportArgs.OpenMethod,OpenSupportArgs.OpenMethod == EAssetOpenMethod::Edit, EToolkitMode::WorldCentric. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает FAssetOpenSupport(OpenSupportArgs.OpenMethod,OpenSupportArgs.OpenMethod == EAssetOpenMethod::Edit, EToolkitMode::WorldCentric)
```

<a id="sym-507226"></a>

## UAssetDefinition_LevelSequence::OpenAssets

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/AssetTools/AssetDefinition_LevelSequence.cpp, строка 16 · function

```
EAssetCommandResult UAssetDefinition_LevelSequence::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 16–40

```
18 Объявляет — UWorld* WorldContext = nullptr;
19 Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
21   Если (Context.WorldType == EWorldType::Editor)
23     Записывает в WorldContext значение Context.World()
24     Выходит из ближайшего цикла или switch — break;
28 Если (!ensure(WorldContext))
30   Возвращает EAssetCommandResult::Handled
33 Перебор — for (ULevelSequence* LevelSequence : OpenArgs.LoadObjects<ULevelSequence>())
35   Объявляет — TSharedRef<FLevelSequenceEditorToolkit> Toolkit = MakeShareable(new FLevelSequenceEditorToolkit(FLevelSequenceEditorStyle::Get()));
36   Вызывает Toolkit->Initialize(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, LevelSequence)
39 Возвращает EAssetCommandResult::Handled
```

<a id="sym-507227"></a>

## FCinematicViewportCommands::RegisterCommands

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/CinematicViewportCommands.cpp, строка 12 · function

```
void FCinematicViewportCommands::RegisterCommands()
```

AST · строки 12–23

```
14 Вызывает UI_COMMAND( Disabled, "Disabled", "Disable the composition overlay", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::NumPadZero) )
15 Вызывает UI_COMMAND( Grid3x3, "Grid 3x3", "Enable the grid (3x3) composition overlay", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::NumPadSix) )
16 Вызывает UI_COMMAND( Grid2x2, "Grid 2x2", "Enable the grid (2x2) composition overlay", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::NumPadSeven) )
17 Вызывает UI_COMMAND( Crosshair, "Crosshair", "Enable the crosshair composition overlay", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::NumPadEight) )
18 Вызывает UI_COMMAND( Rabatment, "Rabatment", "Enable the rabatment composition overlay", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::NumPadNine))
19 Вызывает UI_COMMAND( ActionSafe, "Action Safe", "Enable the action safe composition overlay", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::NumPadOne))
20 Вызывает UI_COMMAND( TitleSafe, "Title Safe", "Enable the title safe composition overlay", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::NumPadTwo))
21 Вызывает UI_COMMAND( CustomSafe, "Custom Safe", "Enable the custom safe composition overlay", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::NumPadThree))
22 Вызывает UI_COMMAND( Letterbox, "Letterbox", "Enable the letterbox composition overlay", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::NumPadFour))
```

<a id="sym-507228"></a>

## FCinematicViewportCommands::FCinematicViewportCommands

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/CinematicViewportCommands.h, строка 19 · function

```
FCinematicViewportCommands::FCinematicViewportCommands()
```

AST · строки 19–26

```
19 Инициализирует — : TCommands<FCinematicViewportCommands> ( "Cinematic Viewport", NSLOCTEXT("Contexts", "CinematicViewport", "Cinematic Viewport"), NAME_None, FAppStyle::GetAppStyleSetName() // Icon Style Set )
26 Пустое тело функции.
```

<a id="sym-507229"></a>

## FCinematicViewportCommands::RegisterCommands

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/CinematicViewportCommands.h, строка 58 · prototype

```
void FCinematicViewportCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0508.md#sym-507227)

Комментарий исходника

```
Initialize commands
```

<a id="sym-507230"></a>

## FCinematicViewportLayoutEntity::FCinematicViewportLayoutEntity

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/CinematicViewportLayoutEntity.h, строка 16 · function

```
FCinematicViewportLayoutEntity::FCinematicViewportLayoutEntity(const FAssetEditorViewportConstructionArgs & Args,TSharedPtr<ILevelEditor> InLevelEditor)
```

AST · строки 16–23

```
17 Инициализирует — : Widget( SNew(SCinematicLevelViewport) .ParentLayout(Args.ParentLayout) .ParentLevelEditor(InLevelEditor) .LayoutName(Args.ConfigKey) )
23 Пустое тело функции.
```

<a id="sym-507231"></a>

## FCinematicViewportLayoutEntity::AsWidget

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/CinematicViewportLayoutEntity.h, строка 25 · function

```
TSharedRef<SWidget> FCinematicViewportLayoutEntity::AsWidget() const
```

AST · строки 25–25

```
25 Возвращает Widget
```

<a id="sym-507232"></a>

## FCinematicViewportLayoutEntity::AsLevelViewport

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/CinematicViewportLayoutEntity.h, строка 26 · function

```
TSharedPtr<SLevelViewport> FCinematicViewportLayoutEntity::AsLevelViewport() const
```

Возвращает результат Widget->GetLevelViewport без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает Widget->GetLevelViewport()
```

<a id="sym-507233"></a>

## FCinematicViewportLayoutEntity::GetType

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/CinematicViewportLayoutEntity.h, строка 28 · function

```
FName FCinematicViewportLayoutEntity::GetType() const
```

AST · строки 28–32

```
30 Объявляет — static FName CinematicName("Cinematic");
31 Возвращает CinematicName
```

<a id="sym-507234"></a>

## FCinematicViewportLayoutEntity::GetLevelViewportClient

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/CinematicViewportLayoutEntity.h, строка 34 · function

```
FLevelEditorViewportClient & FCinematicViewportLayoutEntity::GetLevelViewportClient() const
```

Границы Ctags · строки 34–34

```
34 Возвращает Widget->GetLevelViewport()->GetLevelViewportClient()
```

<a id="sym-507235"></a>

## FCinematicViewportLayoutEntity::IsPlayInEditorViewportActive

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/CinematicViewportLayoutEntity.h, строка 35 · function

```
bool FCinematicViewportLayoutEntity::IsPlayInEditorViewportActive() const
```

AST · строки 35–35

```
35 Возвращает Widget->GetLevelViewport()->IsPlayInEditorViewportActive()
```

<a id="sym-507236"></a>

## FCinematicViewportLayoutEntity::RegisterGameViewportIfPIE

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/CinematicViewportLayoutEntity.h, строка 36 · function

```
void FCinematicViewportLayoutEntity::RegisterGameViewportIfPIE()
```

AST · строки 36–36

```
36 Возвращает Widget->GetLevelViewport()->RegisterGameViewportIfPIE()
```

<a id="sym-507237"></a>

## FCinematicViewportLayoutEntity::SetKeyboardFocus

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/CinematicViewportLayoutEntity.h, строка 37 · function

```
void FCinematicViewportLayoutEntity::SetKeyboardFocus()
```

AST · строки 37–37

```
37 Вызывает FSlateApplication::Get().SetKeyboardFocus(Widget->GetLevelViewport())
```

<a id="sym-507238"></a>

## FCinematicViewportLayoutEntity::OnLayoutDestroyed

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/CinematicViewportLayoutEntity.h, строка 38 · function

```
void FCinematicViewportLayoutEntity::OnLayoutDestroyed()
```

AST · строки 38–44

```
40 Если (IsPlayInEditorViewportActive() || GetLevelViewportClient().IsSimulateInEditorViewport() )
42   Вызывает GUnrealEd->EndPlayMap()
```

<a id="sym-507239"></a>

## FCinematicViewportLayoutEntity::SaveConfig

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/CinematicViewportLayoutEntity.h, строка 45 · function

```
void FCinematicViewportLayoutEntity::SaveConfig(const FString & ConfigString)
```

AST · строки 45–45

```
45 Возвращает Widget->GetLevelViewport()->SaveConfig(ConfigString)
```

<a id="sym-507240"></a>

## FCinematicViewportLayoutEntity::TakeHighResScreenShot

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/CinematicViewportLayoutEntity.h, строка 46 · function

```
void FCinematicViewportLayoutEntity::TakeHighResScreenShot() const
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-507241"></a>

## DECLARE_DELEGATE_OneParam

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 20 · prototype

```
DECLARE_DELEGATE_OneParam(FOnColorPicked,const FLinearColor &)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnColorPicked,const FLinearColor &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-507242"></a>

## WidgetHelpers::CreateColorWidget

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 24 · function

```
TSharedRef<SWidget> WidgetHelpers::CreateColorWidget(FLinearColor * Color,FOnColorPicked OnColorPicked=FOnColorPicked ())
```

AST · строки 24–57

```
26 Объявляет — auto GetValue = [=]{ return *Color; };
30 Объявляет — auto SetValue = [=](FLinearColor NewColor){ *Color = NewColor; OnColorPicked.ExecuteIfBound(NewColor); };
35 Объявляет — auto OnGetMenuContent = [=]() -> TSharedRef<SWidget> { // Open a color picker return SNew(SColorPicker) .TargetColorAttribute_Lambda(GetValue) .UseAlpha(true) .DisplayInlineVersion(true) .OnColorCommitted_Lambda(SetValue); };
44 Возвращает SNew(SComboButton) .ContentPadding(0) .HasDownArrow(false) .ButtonStyle(FAppStyle::Get(), "Sequencer.AnimationOutliner.ColorStrip") .OnGetMenuContent_Lambda(OnGetMenuContent) .CollapseMenuOnParentFocus(true) .ButtonContent() [ SNew(SColorBlock) .Color_Lambda(GetValue) .ShowBackgroundForAlpha(true) .Size(FVector2D(10.0f, 10.0f)) ]
```

<a id="sym-507243"></a>

## WidgetHelpers::CreateColorWidget::__anon8dbaec150102

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 26 · function

```
WidgetHelpers::CreateColorWidget::__anon8dbaec150102
```

Лямбда AST · строки 26–28

```
26 Захват лямбды — [=]
27 Возвращает *Color
```

<a id="sym-507244"></a>

## WidgetHelpers::CreateColorWidget::__anon8dbaec150202

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 30 · function

```
WidgetHelpers::CreateColorWidget::__anon8dbaec150202(FLinearColor NewColor)
```

Лямбда AST · строки 30–33

```
30 Захват лямбды — [=]
31 Записывает в *Color значение NewColor
32 Вызывает OnColorPicked.ExecuteIfBound(NewColor)
```

<a id="sym-507245"></a>

## WidgetHelpers::CreateColorWidget::__anon8dbaec150302

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 35 · function

```
TSharedRef<SWidget> WidgetHelpers::CreateColorWidget::__anon8dbaec150302()
```

Лямбда AST · строки 35–42

```
35 Захват лямбды — [=]
37 Возвращает SNew(SColorPicker) .TargetColorAttribute_Lambda(GetValue) .UseAlpha(true) .DisplayInlineVersion(true) .OnColorCommitted_Lambda(SetValue)
```

<a id="sym-507246"></a>

## WidgetHelpers::CreateSpinBox

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 60 · function

```
TSharedRef<SWidget> WidgetHelpers::CreateSpinBox(T * Value,T Min,T Max,TSharedPtr<INumericTypeInterface<T>> TypeInterface=nullptr)
```

AST · строки 60–73

```
62 Объявляет — auto GetValue = [=]{ return *Value; };
63 Объявляет — auto SetValue = [=](T NewValue){ *Value = NewValue; };
64 Объявляет — auto SetValueCommitted = [=](T NewValue, ETextCommit::Type){ *Value = NewValue; };
66 Возвращает SNew(SSpinBox<T>) .MinValue(Min) .MaxValue(Max) .Value_Lambda(GetValue) .OnValueChanged_Lambda(SetValue) .OnValueCommitted_Lambda(SetValueCommitted) .TypeInterface(TypeInterface)
```

<a id="sym-507247"></a>

## WidgetHelpers::CreateSpinBox::__anon8dbaec150402

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 62 · function

```
WidgetHelpers::CreateSpinBox::__anon8dbaec150402
```

Лямбда AST · строки 62–62

```
62 Захват лямбды — [=]
62 Возвращает *Value
```

<a id="sym-507248"></a>

## WidgetHelpers::CreateSpinBox::__anon8dbaec150502

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 63 · function

```
WidgetHelpers::CreateSpinBox::__anon8dbaec150502(T NewValue)
```

Лямбда AST · строки 63–63

```
63 Захват лямбды — [=]
63 Записывает в *Value значение NewValue
```

<a id="sym-507249"></a>

## WidgetHelpers::CreateSpinBox::__anon8dbaec150602

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 64 · function

```
WidgetHelpers::CreateSpinBox::__anon8dbaec150602(T NewValue, ETextCommit::Type)
```

Лямбда AST · строки 64–64

```
64 Захват лямбды — [=]
64 Записывает в *Value значение NewValue
```

<a id="sym-507250"></a>

## FFilmOverlay_None::GetDisplayName

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 78 · function

```
FText FFilmOverlay_None::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "OverlayDisabled", "Disabled". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–78

```
78 Возвращает LOCTEXT("OverlayDisabled", "Disabled")
```

<a id="sym-507251"></a>

## FFilmOverlay_None::GetToolTip

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 80 · function

```
FText FFilmOverlay_None::GetToolTip() const
```

AST · строки 80–83

```
82 Возвращает FCinematicViewportCommands::Get().Disabled.Get()->GetInputText()
```

<a id="sym-507252"></a>

## FFilmOverlay_None::GetThumbnail

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 85 · function

```
const FSlateBrush * FFilmOverlay_None::GetThumbnail() const
```

AST · строки 85–85

```
85 Возвращает FLevelSequenceEditorStyle::Get()->GetBrush("FilmOverlay.Disabled")
```

<a id="sym-507253"></a>

## FFilmOverlay_None::Paint

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 87 · function

```
void FFilmOverlay_None::Paint(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 87–89

```
88 Пустое тело функции.
```

<a id="sym-507254"></a>

## FFilmOverlay_Grid::FFilmOverlay_Grid

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 94 · function

```
FFilmOverlay_Grid::FFilmOverlay_Grid(int32 InNumDivsH,int32 InNumDivsV)
```

AST · строки 94–99

```
95 Инициализирует — : NumDivsH(InNumDivsH) , NumDivsV(InNumDivsV)
98 Записывает в BrushName значение *FString::Printf(TEXT("FilmOverlay.Grid%dx%d"), NumDivsH, NumDivsV)
```

<a id="sym-507255"></a>

## FFilmOverlay_Grid::GetDisplayName

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 101 · function

```
FText FFilmOverlay_Grid::GetDisplayName() const
```

AST · строки 101–108

```
103 Возвращает FText::Format( LOCTEXT("GridNameFormat", "Grid ({0}x{1})"), FText::AsNumber(NumDivsH), FText::AsNumber(NumDivsV) )
```

<a id="sym-507256"></a>

## FFilmOverlay_Grid::GetToolTip

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 110 · function

```
FText FFilmOverlay_Grid::GetToolTip() const
```

AST · строки 110–124

```
112 Если (NumDivsH == 2 && NumDivsV == 2)
114   Возвращает FCinematicViewportCommands::Get().Grid2x2.Get()->GetInputText()
116 Иначе
116   Если (NumDivsH == 3 && NumDivsV == 3)
118     Возвращает FCinematicViewportCommands::Get().Grid3x3.Get()->GetInputText()
120   Иначе
122     Возвращает GetDisplayName()
```

<a id="sym-507257"></a>

## FFilmOverlay_Grid::GetThumbnail

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 126 · function

```
const FSlateBrush * FFilmOverlay_Grid::GetThumbnail() const
```

AST · строки 126–129

```
128 Возвращает FLevelSequenceEditorStyle::Get()->GetBrush(BrushName)
```

<a id="sym-507258"></a>

## FFilmOverlay_Grid::Paint

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 131 · function

```
void FFilmOverlay_Grid::Paint(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 131–171

```
133 Объявляет — const int32 IntervalH = AllottedGeometry.GetLocalSize().X / NumDivsH;
134 Объявляет — const int32 IntervalV = AllottedGeometry.GetLocalSize().Y / NumDivsV;
136 Объявляет — TArray<FVector2D> LinePoints;
137 Вызывает LinePoints.SetNum(2)
139 Цикл — for (int32 OffsetH = 1; OffsetH < NumDivsH; ++OffsetH)
141   Записывает в LinePoints[0] значение FVector2D(IntervalH*OffsetH, 0.f)
142   Записывает в LinePoints[1] значение FVector2D(IntervalH*OffsetH, AllottedGeometry.Size.Y)
144   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, Tint, false )
155 Цикл — for (int32 OffsetV = 1; OffsetV < NumDivsV; ++OffsetV)
157   Записывает в LinePoints[0] значение FVector2D(0.f, IntervalV*OffsetV)
158   Записывает в LinePoints[1] значение FVector2D(AllottedGeometry.GetLocalSize().X, IntervalV*OffsetV)
160   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, Tint, false )
```

<a id="sym-507259"></a>

## FFilmOverlay_Rabatment::GetDisplayName

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 180 · function

```
FText FFilmOverlay_Rabatment::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "RabatmentName", "Rabatment". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–180

```
180 Возвращает LOCTEXT("RabatmentName", "Rabatment")
```

<a id="sym-507260"></a>

## FFilmOverlay_Rabatment::GetToolTip

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 182 · function

```
FText FFilmOverlay_Rabatment::GetToolTip() const
```

AST · строки 182–182

```
182 Возвращает FCinematicViewportCommands::Get().Rabatment.Get()->GetInputText()
```

<a id="sym-507261"></a>

## FFilmOverlay_Rabatment::GetThumbnail

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 184 · function

```
const FSlateBrush * FFilmOverlay_Rabatment::GetThumbnail() const
```

AST · строки 184–184

```
184 Возвращает FLevelSequenceEditorStyle::Get()->GetBrush("FilmOverlay.Rabatment")
```

<a id="sym-507262"></a>

## FFilmOverlay_Rabatment::Paint

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 186 · function

```
void FFilmOverlay_Rabatment::Paint(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 186–218

```
188 Объявляет — FVector2D Position(AllottedGeometry.Size.X / 2, AllottedGeometry.Size.Y / 2);
189 Объявляет — float Size = FMath::Min(AllottedGeometry.Size.X, AllottedGeometry.Size.Y) * .1f;
191 Объявляет — TArray<FVector2D> LinePoints;
192 Вызывает LinePoints.SetNum(2)
194 Записывает в LinePoints[0] значение FVector2D(AllottedGeometry.GetLocalSize().Y, 0.f)
195 Записывает в LinePoints[1] значение FVector2D(AllottedGeometry.GetLocalSize().Y, AllottedGeometry.Size.Y)
196 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, Tint, false )
206 Записывает в LinePoints[0] значение FVector2D(AllottedGeometry.GetLocalSize().X - AllottedGeometry.GetLocalSize().Y, 0.f)
207 Записывает в LinePoints[1] значение FVector2D(AllottedGeometry.GetLocalSize().X - AllottedGeometry.GetLocalSize().Y, AllottedGeometry.GetLocalSize().Y)
208 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, Tint, false )
```

<a id="sym-507263"></a>

## FFilmOverlay_Crosshair::GetDisplayName

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 223 · function

```
FText FFilmOverlay_Crosshair::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "CrosshairName", "Crosshair". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–223

```
223 Возвращает LOCTEXT("CrosshairName", "Crosshair")
```

<a id="sym-507264"></a>

## FFilmOverlay_Crosshair::GetToolTip

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 224 · function

```
FText FFilmOverlay_Crosshair::GetToolTip() const
```

AST · строки 224–224

```
224 Возвращает FCinematicViewportCommands::Get().Crosshair.Get()->GetInputText()
```

<a id="sym-507265"></a>

## FFilmOverlay_Crosshair::GetThumbnail

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 225 · function

```
const FSlateBrush * FFilmOverlay_Crosshair::GetThumbnail() const
```

AST · строки 225–225

```
225 Возвращает FLevelSequenceEditorStyle::Get()->GetBrush("FilmOverlay.Crosshair")
```

<a id="sym-507266"></a>

## FFilmOverlay_Crosshair::Paint

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 226 · function

```
void FFilmOverlay_Crosshair::Paint(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 226–277

```
228 Объявляет — FVector2D Position(AllottedGeometry.Size.X / 2, AllottedGeometry.Size.Y / 2);
229 Объявляет — float Size = FMath::Min(AllottedGeometry.Size.X, AllottedGeometry.Size.Y) * .1f;
231 Объявляет — TArray<FVector2D> LinePoints;
232 Вызывает LinePoints.SetNum(2)
234 Записывает в LinePoints[0] значение FVector2D(Position.X, Position.Y - Size)
235 Записывает в LinePoints[1] значение FVector2D(Position.X, Position.Y - Size * .25f)
236 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, Tint )
244 Записывает в LinePoints[0] значение FVector2D(Position.X, Position.Y + Size)
245 Записывает в LinePoints[1] значение FVector2D(Position.X, Position.Y + Size * .25f)
246 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, Tint, false )
256 Записывает в LinePoints[0] значение FVector2D(Position.X - Size, Position.Y)
257 Записывает в LinePoints[1] значение FVector2D(Position.X - Size * .25f, Position.Y)
258 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, Tint )
266 Записывает в LinePoints[0] значение FVector2D(Position.X + Size, Position.Y)
267 Записывает в LinePoints[1] значение FVector2D(Position.X + Size * .25f, Position.Y)
268 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, Tint, false )
```

<a id="sym-507267"></a>

## FFilmOverlay_SafeFrame::FFilmOverlay_SafeFrame

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 282 · function

```
FFilmOverlay_SafeFrame::FFilmOverlay_SafeFrame(FText InDisplayName,int32 InSizePercentage,const FLinearColor & InColor)
```

AST · строки 282–288

```
284 Записывает в DisplayName значение InDisplayName
285 Записывает в SizePercentage значение InSizePercentage
287 Записывает в Tint значение InColor
```

<a id="sym-507268"></a>

## FFilmOverlay_SafeFrame::GetDisplayName

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 290 · function

```
FText FFilmOverlay_SafeFrame::GetDisplayName() const
```

AST · строки 290–290

```
290 Возвращает DisplayName
```

<a id="sym-507269"></a>

## FFilmOverlay_SafeFrame::GetToolTip

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 291 · function

```
FText FFilmOverlay_SafeFrame::GetToolTip() const
```

AST · строки 291–306

```
293 Если (GetDisplayName().EqualTo(FCinematicViewportCommands::Get().ActionSafe->GetLabel()))
295   Возвращает FCinematicViewportCommands::Get().ActionSafe.Get()->GetInputText()
297 Иначе
297   Если (GetDisplayName().EqualTo(FCinematicViewportCommands::Get().TitleSafe->GetLabel()))
299     Возвращает FCinematicViewportCommands::Get().TitleSafe.Get()->GetInputText()
301   Иначе
301     Если (GetDisplayName().EqualTo(FCinematicViewportCommands::Get().CustomSafe->GetLabel()))
303       Возвращает FCinematicViewportCommands::Get().CustomSafe.Get()->GetInputText()
305 Возвращает GetDisplayName()
```

<a id="sym-507270"></a>

## FFilmOverlay_SafeFrame::GetThumbnail

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 308 · function

```
const FSlateBrush * FFilmOverlay_SafeFrame::GetThumbnail() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 308–308

```
308 Возвращает nullptr
```

<a id="sym-507271"></a>

## FFilmOverlay_SafeFrame::Paint

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 310 · function

```
void FFilmOverlay_SafeFrame::Paint(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 310–331

```
312 Объявляет — FVector2D TopLeft = AllottedGeometry.GetLocalSize() * ((100.f - SizePercentage) * .5f) / 100.f;
313 Объявляет — FVector2D BottomRight = AllottedGeometry.GetLocalSize() - TopLeft;
315 Объявляет — TArray<FVector2D> LinePoints;
316 Вызывает LinePoints.Add(FVector2D(TopLeft.X, TopLeft.Y))
317 Вызывает LinePoints.Add(FVector2D(BottomRight.X, TopLeft.Y))
318 Вызывает LinePoints.Add(FVector2D(BottomRight.X, BottomRight.Y))
319 Вызывает LinePoints.Add(FVector2D(TopLeft.X, BottomRight.Y))
320 Вызывает LinePoints.Add(FVector2D(TopLeft.X-1, TopLeft.Y-1))
322 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, Tint, false )
```

<a id="sym-507272"></a>

## FFilmOverlay_SafeFrame::ConstructSettingsWidget

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 333 · function

```
TSharedPtr<SWidget> FFilmOverlay_SafeFrame::ConstructSettingsWidget()
```

AST · строки 333–365

```
335 Операция — struct FPercentageInterface : TDefaultNumericTypeInterface<int32> { virtual FString ToString(const int32& Value) const override { return TDefaultNumericTypeInterface::ToString(Value) + TEXT("%"); } virtual TOptional<int32> FromString(const FString& InString, const int32& InExistingValue) override { return TDefaultNumericTypeInterface::FromString(InString.Replace(TEXT("%"), TEXT("")), InExistingValue); } virtual bool IsCharacterValid(TCHAR InChar) const override { return InChar == '%' || TDefaultNumericTypeInterface::IsCharacterValid(InChar); } }
351 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ WidgetHelpers::CreateSpinBox<int32>(&SizePercentage, 1, 99, MakeShareable(new FPercentageInterface)) ] + SVerticalBox::Slot() .Padding(FMargin(0.f, 1.f, 0.f, 0.f)) .AutoHeight() [ WidgetHelpers::CreateColorWidget(&Tint) ]
```

<a id="sym-507273"></a>

## FFilmOverlay_SafeFrame::ConstructSettingsWidget::FPercentageInterface::ToString

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 337 · function

```
FString FFilmOverlay_SafeFrame::ConstructSettingsWidget::FPercentageInterface::ToString(const int32 & Value) const
```

AST · строки 337–340

```
339 Возвращает TDefaultNumericTypeInterface::ToString(Value) + TEXT("%")
```

<a id="sym-507274"></a>

## FFilmOverlay_SafeFrame::ConstructSettingsWidget::FPercentageInterface::FromString

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 341 · function

```
TOptional<int32> FFilmOverlay_SafeFrame::ConstructSettingsWidget::FPercentageInterface::FromString(const FString & InString,const int32 & InExistingValue)
```

AST · строки 341–344

```
343 Возвращает TDefaultNumericTypeInterface::FromString(InString.Replace(TEXT("%"), TEXT("")), InExistingValue)
```

<a id="sym-507275"></a>

## FFilmOverlay_SafeFrame::ConstructSettingsWidget::FPercentageInterface::IsCharacterValid

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 345 · function

```
bool FFilmOverlay_SafeFrame::ConstructSettingsWidget::FPercentageInterface::IsCharacterValid(TCHAR InChar) const
```

AST · строки 345–348

```
347 Возвращает InChar == '%' || TDefaultNumericTypeInterface::IsCharacterValid(InChar)
```

<a id="sym-507276"></a>

## FFilmOverlay_LetterBox::FFilmOverlay_LetterBox

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 375 · function

```
FFilmOverlay_LetterBox::FFilmOverlay_LetterBox()
```

AST · строки 375–380

```
377 Записывает в Ratio1 значение 2.35f
378 Записывает в Ratio2 значение 1.f
379 Записывает в Color значение FLinearColor(0.f, 0.f, 0.f, .5f)
```

<a id="sym-507277"></a>

## FFilmOverlay_LetterBox::GetDisplayName

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 382 · function

```
FText FFilmOverlay_LetterBox::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "LetterboxMask", "Letterbox Mask". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 382–382

```
382 Возвращает LOCTEXT("LetterboxMask", "Letterbox Mask")
```

<a id="sym-507278"></a>

## FFilmOverlay_LetterBox::GetToolTip

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 383 · function

```
FText FFilmOverlay_LetterBox::GetToolTip() const
```

AST · строки 383–383

```
383 Возвращает FCinematicViewportCommands::Get().Letterbox.Get()->GetInputText()
```

<a id="sym-507279"></a>

## FFilmOverlay_LetterBox::GetThumbnail

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 385 · function

```
const FSlateBrush * FFilmOverlay_LetterBox::GetThumbnail() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 385–385

```
385 Возвращает nullptr
```

<a id="sym-507280"></a>

## FFilmOverlay_LetterBox::Paint

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 387 · function

```
void FFilmOverlay_LetterBox::Paint(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 387–440

```
389 Объявляет — const FSlateBrush* Brush = FAppStyle::GetBrush("WhiteBrush");
391 Объявляет — const float DesiredRatio = Ratio1 / Ratio2;
392 Объявляет — const float CurrentRatio = AllottedGeometry.GetLocalSize().X / AllottedGeometry.GetLocalSize().Y;
394 Если (CurrentRatio > DesiredRatio)
397   Объявляет — FVector2D LetterBoxSize((AllottedGeometry.GetLocalSize().X - AllottedGeometry.GetLocalSize().Y * DesiredRatio) * .5f, AllottedGeometry.GetLocalSize().Y);
398   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(LetterBoxSize, FSlateLayoutTransform(FVector2D(0.f, 0.f))), Brush, ESlateDrawEffect::None, Color )
407   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(LetterBoxSize, FSlateLayoutTransform(FVector2D(AllottedGeometry.GetLocalSize().X - LetterBoxSize.X, 0.f))), Brush, ESlateDrawEffect::None, Color )
417 Иначе
417   Если (CurrentRatio < DesiredRatio)
420     Объявляет — FVector2D LetterBoxSize(AllottedGeometry.GetLocalSize().X, (AllottedGeometry.GetLocalSize().Y - AllottedGeometry.GetLocalSize().X / DesiredRatio) * .5f);
422     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(LetterBoxSize, FSlateLayoutTransform(FVector2D(0.f, 0.f))), Brush, ESlateDrawEffect::None, Color )
431     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(LetterBoxSize, FSlateLayoutTransform(FVector2D(0.f, AllottedGeometry.GetLocalSize().Y - LetterBoxSize.Y))), Brush, ESlateDrawEffect::None, Color )
```

<a id="sym-507281"></a>

## FFilmOverlay_LetterBox::ConstructSettingsWidget

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 442 · function

```
TSharedPtr<SWidget> FFilmOverlay_LetterBox::ConstructSettingsWidget()
```

AST · строки 442–476

```
444 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ WidgetHelpers::CreateSpinBox<float>(&Ratio1, 0.1f, 35) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(2.f, 0.f)) [ SNew(STextBlock) .Text(FText::FromString(TEXT(":"))) ] + SHorizontalBox::Slot() [ WidgetHelpers::CreateSpinBox<float>(&Ratio2, 0.1f, 35) ] ] + SVerticalBox::Slot() .Padding(FMargin(0.f, 1.f, 0.f, 0.f)) .AutoHeight() [ WidgetHelpers::CreateColorWidget(&Color) ]
```

<a id="sym-507282"></a>

## SFilmOverlay::Construct

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 484 · function

```
void SFilmOverlay::Construct(const FArguments & InArgs)
```

Выполняет присваивание FilmOverlays из InArgs._FilmOverlays. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 484–487

```
486 Записывает в FilmOverlays значение InArgs._FilmOverlays
```

<a id="sym-507283"></a>

## SFilmOverlay::OnPaint

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 489 · function

```
int32 SFilmOverlay::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 489–513

```
491 Если (!PrimaryFilmOverlay.IsNone())
493   Если (const TSharedPtr<IFilmOverlay>* Found = UFilmOverlayToolkit::GetPrimaryFilmOverlays().Find(PrimaryFilmOverlay))
495     Если (Found->IsValid())
497       Вызывает (*Found)->Paint(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId)
498       Операция — ++LayerId
503 Перебор — for (const TPair<FName, TSharedPtr<IFilmOverlay>>& Pair : UFilmOverlayToolkit::GetToggleableFilmOverlays())
505   Если (Pair.Value.IsValid() && Pair.Value->IsEnabled())
507     Вызывает Pair.Value->Paint(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId)
508     Операция — ++LayerId
512 Возвращает LayerId
```

<a id="sym-507284"></a>

## SFilmOverlayOptions::RegisterDefaultOverlays

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 516 · function

```
void SFilmOverlayOptions::RegisterDefaultOverlays()
```

AST · строки 516–542

```
518 Объявляет — auto& ExistingPrimaryOverlays = UFilmOverlayToolkit::GetPrimaryFilmOverlays();
520 Операция — #define PREPARE_PRIMARY_OVERLAY(Name, Construct) { TSharedPtr<IFilmOverlay> Overlay = ExistingPrimaryOverlays.FindRef(Name); \ if (!Overlay) { UFilmOverlayToolkit::RegisterPrimaryFilmOverlay(Name, Construct); }}
523 Вызывает PREPARE_PRIMARY_OVERLAY(NAME_None, MakeShared<FFilmOverlay_None>())
524 Вызывает PREPARE_PRIMARY_OVERLAY("Grid3x3", MakeShared<FFilmOverlay_Grid>(3, 3))
525 Вызывает PREPARE_PRIMARY_OVERLAY("Grid2x2", MakeShared<FFilmOverlay_Grid>(2, 2))
526 Вызывает PREPARE_PRIMARY_OVERLAY("Crosshair", MakeShared<FFilmOverlay_Crosshair>())
527 Вызывает PREPARE_PRIMARY_OVERLAY("Rabatment", MakeShared<FFilmOverlay_Rabatment>())
529 Операция — #undef PREPARE_PRIMARY_OVERLAY
531 Объявляет — auto& ExistingToggleableOverlays = UFilmOverlayToolkit::GetToggleableFilmOverlays();
533 Операция — #define PREPARE_TOGGLEABLE_OVERLAY(Name, Construct) { TSharedPtr<IFilmOverlay> Overlay = ExistingToggleableOverlays.FindRef(Name); \ if (!Overlay) { UFilmOverlayToolkit::RegisterToggleableFilmOverlay(Name, Construct); }}
536 Вызывает PREPARE_TOGGLEABLE_OVERLAY("ActionSafe", MakeShared<FFilmOverlay_SafeFrame>(LOCTEXT("ActionSafe", "Action Safe"), 95.f, FLinearColor::Red))
537 Вызывает PREPARE_TOGGLEABLE_OVERLAY("TitleSafe", MakeShared<FFilmOverlay_SafeFrame>(LOCTEXT("TitleSafe", "Title Safe"), 90.f, FLinearColor::Yellow))
538 Вызывает PREPARE_TOGGLEABLE_OVERLAY("CustomSafe", MakeShared<FFilmOverlay_SafeFrame>(LOCTEXT("CustomSafe", "Custom Safe"), 85.f, FLinearColor::Green))
539 Вызывает PREPARE_TOGGLEABLE_OVERLAY("LetterBox", MakeShared<FFilmOverlay_LetterBox>())
541 Операция — #undef PREPARE_TOGGLEABLE_OVERLAY
```

<a id="sym-507285"></a>

## SFilmOverlayOptions::Construct

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 544 · function

```
void SFilmOverlayOptions::Construct(const FArguments & InArgs,TSharedPtr<SFilmOverlay> InFilmOverlay)
```

AST · строки 544–609

```
546 Записывает в PrimaryColorTint значение FLinearColor(1.f, 1.f, 1.f, .5f)
548 Вызывает RegisterDefaultOverlays()
552 Объявляет — const bool bIsComboButton = InArgs._IsComboButton.Get();
554 Объявляет — TSharedPtr<SWidget> MainWidget;
555 Если (bIsComboButton)
558   Записывает в MainWidget значение SNew(SComboButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("EditorViewportToolBar.Button")) .ForegroundColor(FSlateColor::UseStyle()) .HasDownArrow(false) .ContentPadding(FMargin(0.0f, 0.0f)) .OnGetMenuContent(this, &SFilmOverlayOptions::GetMenuContent) .ButtonContent() [ SNew(SBox) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .WidthOverride(24) .HeightOverride(16) .ToolTipText(LOCTEXT("FilmOverlaysToolTip", "Displays a list of available film overlays to apply to this viewport.")) [ SNew(SImage) .Image(this, &SFilmOverlayOptions::GetCurrentThumbnail) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
580 Иначе
582   Записывает в MainWidget значение GetMenuContent()
585 Записывает в OverlayWidget значение InFilmOverlay
586 Если (TSharedPtr<SFilmOverlay> OverlayWidgetPinned = OverlayWidget.Pin())
588   Если (IFilmOverlay* OldPrimaryOverlay = GetPrimaryFilmOverlay())
590     Записывает в PrimaryColorTint значение OldPrimaryOverlay->GetTint()
594   Если (!bIsComboButton)
596     Объявляет — FName WidgetPrimaryOverlay = OverlayWidgetPinned->GetPrimaryFilmOverlay();
598     Если (!WidgetPrimaryOverlay.IsNone())
600       Вызывает SetPrimaryFilmOverlay(WidgetPrimaryOverlay)
605 Операция — ChildSlot [ MainWidget.ToSharedRef() ]
```

<a id="sym-507286"></a>

## SFilmOverlayOptions::GetPrimaryColorTint

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 611 · function

```
FLinearColor SFilmOverlayOptions::GetPrimaryColorTint() const
```

AST · строки 611–614

```
613 Возвращает PrimaryColorTint
```

<a id="sym-507287"></a>

## SFilmOverlayOptions::OnPrimaryColorTintChanged

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 616 · function

```
void SFilmOverlayOptions::OnPrimaryColorTintChanged(const FLinearColor & Tint)
```

AST · строки 616–623

```
618 Объявляет — IFilmOverlay* Overlay = GetPrimaryFilmOverlay();
619 Если (Overlay)
621   Вызывает Overlay->SetTint(PrimaryColorTint)
```

<a id="sym-507288"></a>

## SFilmOverlayOptions::GetMenuContent

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 625 · function

```
TSharedRef<SWidget> SFilmOverlayOptions::GetMenuContent()
```

AST · строки 625–692

```
627 Возвращает SNew(SGridPanel) + SGridPanel::Slot(0, 0) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 5.f) [ SNew(SHeader) [ SNew(STextBlock) .Text(LOCTEXT("OverlaysHeader", "Composition Overlays")) ] ] + SVerticalBox::Slot() .AutoHeight() [ ConstructPrimaryOverlaysMenu() ] ] + SGridPanel::Slot(0, 1) .Padding(10) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(2.f, 0.f, 5.f, 0.f) .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("OverlayTint", "Tint: ")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ WidgetHelpers::CreateColorWidget(&PrimaryColorTint, FOnColorPicked::CreateRaw(this, &SFilmOverlayOptions::OnPrimaryColorTintChanged)) ] ] + SGridPanel::Slot(1, 0) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 5.f) [ SNew(SHeader) [ SNew(STextBlock) .Text(LOCTEXT("SafeFrameHeader", "Frames")) ] ] + SVerticalBox::Slot() [ ConstructToggleableOverlaysMenu() ] ]
```

<a id="sym-507289"></a>

## SFilmOverlayOptions::ConstructPrimaryOverlaysMenu

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 694 · function

```
TSharedRef<SWidget> SFilmOverlayOptions::ConstructPrimaryOverlaysMenu()
```

AST · строки 694–750

```
696 Объявляет — TSharedRef<SUniformGridPanel> OverlaysPanel = SNew(SUniformGridPanel).SlotPadding(10.f);
698 Объявляет — TArray<FName> OverlayNames;
699 Вызывает UFilmOverlayToolkit::GetPrimaryFilmOverlays().GenerateKeyArray(OverlayNames)
701 Объявляет — const int32 NumColumns = FMath::Log2(static_cast<float>(OverlayNames.Num() - 1));
703 Объявляет — int32 ColumnIndex = 0, RowIndex = 0;
704 Цикл — for (int32 OverlayIndex = 0; OverlayIndex < OverlayNames.Num(); ++OverlayIndex)
706   Объявляет — IFilmOverlay& Overlay = *UFilmOverlayToolkit::GetPrimaryFilmOverlays()[OverlayNames[OverlayIndex]].Get();
707   Операция — OverlaysPanel->AddSlot(ColumnIndex, RowIndex) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .OnClicked(this, &SFilmOverlayOptions::SetPrimaryFilmOverlay, OverlayNames[OverlayIndex]) .ToolTipText(Overlay.GetToolTip()) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0.f, 4.f) .AutoHeight() .HAlign(HAlign_Center) [ SNew(SBox) .WidthOverride(36) .HeightOverride(24) [ SNew(SImage) .Image(Overlay.GetThumbnail()) ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .Padding(0.f, 0.f, 0.f, 4.f) [ SNew(STextBlock) .ColorAndOpacity(FAppStyle::GetColor("DefaultForeground")) .Text(Overlay.GetDisplayName()) ] ] ]
742   Если (++ColumnIndex >= NumColumns)
744     Записывает в ColumnIndex значение 0
745     Операция — ++RowIndex
749 Возвращает OverlaysPanel
```

<a id="sym-507290"></a>

## SFilmOverlayOptions::ConstructToggleableOverlaysMenu

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 752 · function

```
TSharedRef<SWidget> SFilmOverlayOptions::ConstructToggleableOverlaysMenu()
```

AST · строки 752–807

```
754 Объявляет — TSharedRef<SGridPanel> GridPanel = SNew(SGridPanel);
756 Объявляет — int32 Row = 0;
757 Перебор — for (const TPair<FName, TSharedPtr<IFilmOverlay> >& Pair : UFilmOverlayToolkit::GetToggleableFilmOverlays())
759   Объявляет — TSharedPtr<IFilmOverlay> FilmOverlay = Pair.Value;
760   Если (!FilmOverlay.IsValid())
762     Переходит к следующей итерации — continue;
765   Объявляет — TSharedPtr<SWidget> Settings = FilmOverlay->ConstructSettingsWidget();
766   Если (!Settings.IsValid())
768     Переходит к следующей итерации — continue;
771   Объявляет — auto OnCheckStateChanged = [=](ECheckBoxState InNewState){ FilmOverlay->SetEnabled(InNewState == ECheckBoxState::Checked); };
772   Объявляет — auto IsChecked = [=]{ return FilmOverlay->IsEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; };
773   Объявляет — auto IsEnabled = [=]{ return FilmOverlay->IsEnabled(); };
775   Вызывает Settings->SetEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda(IsEnabled)))
777   Операция — GridPanel->AddSlot(0, Row) .VAlign(VAlign_Center) .Padding(10.f, 5.f) [ SNew(SCheckBox) .OnCheckStateChanged_Lambda(OnCheckStateChanged) .IsChecked_Lambda(IsChecked) .ToolTipText(FilmOverlay->GetToolTip()) [ SNew(STextBlock) .Text(Pair.Value->GetDisplayName()) ] ]
791   Операция — GridPanel->AddSlot(1, Row) .VAlign(VAlign_Center) .HAlign(HAlign_Right) .Padding(10.f, 5.f) [ SNew(SBox) .WidthOverride(100) [ Settings.ToSharedRef() ] ]
803   Операция — ++Row
806 Возвращает GridPanel
```

<a id="sym-507291"></a>

## SFilmOverlayOptions::ConstructToggleableOverlaysMenu::__anon8dbaec150702

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 771 · function

```
SFilmOverlayOptions::ConstructToggleableOverlaysMenu::__anon8dbaec150702(ECheckBoxState InNewState)
```

Лямбда AST · строки 771–771

```
771 Захват лямбды — [=]
771 Вызывает FilmOverlay->SetEnabled(InNewState == ECheckBoxState::Checked)
```

<a id="sym-507292"></a>

## SFilmOverlayOptions::ConstructToggleableOverlaysMenu::__anon8dbaec150802

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 772 · function

```
SFilmOverlayOptions::ConstructToggleableOverlaysMenu::__anon8dbaec150802
```

Лямбда AST · строки 772–772

```
772 Захват лямбды — [=]
772 Возвращает FilmOverlay->IsEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-507293"></a>

## SFilmOverlayOptions::ConstructToggleableOverlaysMenu::__anon8dbaec150902

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 773 · function

```
SFilmOverlayOptions::ConstructToggleableOverlaysMenu::__anon8dbaec150902
```

Лямбда AST · строки 773–773

```
773 Захват лямбды — [=]
773 Возвращает FilmOverlay->IsEnabled()
```

<a id="sym-507294"></a>

## SFilmOverlayOptions::SetPrimaryFilmOverlay

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 809 · function

```
FReply SFilmOverlayOptions::SetPrimaryFilmOverlay(FName InName)
```

AST · строки 809–822

```
811 Если (TSharedPtr<SFilmOverlay> OverlayWidgetPinned = OverlayWidget.Pin())
813   Вызывает OverlayWidgetPinned->SetPrimaryFilmOverlay(InName)
816 Объявляет — IFilmOverlay* Overlay = GetPrimaryFilmOverlay();
817 Если (Overlay)
819   Вызывает Overlay->SetTint(PrimaryColorTint)
821 Возвращает FReply::Unhandled()
```

<a id="sym-507295"></a>

## SFilmOverlayOptions::ToggleFilmOverlay

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 824 · function

```
FReply SFilmOverlayOptions::ToggleFilmOverlay(FName InName)
```

AST · строки 824–833

```
826 Объявляет — const TSharedPtr<IFilmOverlay>* FilmOverlay = UFilmOverlayToolkit::GetToggleableFilmOverlays().Find(InName);
828 Если (FilmOverlay && FilmOverlay->IsValid())
830   Вызывает FilmOverlay->Get()->SetEnabled(!FilmOverlay->Get()->IsEnabled())
832 Возвращает FReply::Unhandled()
```

<a id="sym-507296"></a>

## SFilmOverlayOptions::GetFilmOverlayWidget

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 835 · function

```
TSharedPtr<SFilmOverlay> SFilmOverlayOptions::GetFilmOverlayWidget() const
```

Возвращает результат OverlayWidget.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 835–838

```
837 Возвращает OverlayWidget.Pin()
```

<a id="sym-507297"></a>

## SFilmOverlayOptions::GetActiveFilmOverlays

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 840 · function

```
TArray<IFilmOverlay * > SFilmOverlayOptions::GetActiveFilmOverlays() const
```

AST · строки 840–864

```
842 Объявляет — TArray<IFilmOverlay*> Overlays;
844 Если (IFilmOverlay* Overlay = GetPrimaryFilmOverlay())
846   Вызывает Overlays.Add(Overlay)
849 Перебор — for (const TPair<FName, TSharedPtr<IFilmOverlay> >& Pair : UFilmOverlayToolkit::GetToggleableFilmOverlays())
851   Объявляет — TSharedPtr<IFilmOverlay> FilmOverlay = Pair.Value;
852   Если (!FilmOverlay.IsValid())
854     Переходит к следующей итерации — continue;
857   Если (FilmOverlay->IsEnabled())
859     Вызывает Overlays.Add(FilmOverlay.Get())
863 Возвращает Overlays
```

<a id="sym-507298"></a>

## SFilmOverlayOptions::GetCurrentThumbnail

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 866 · function

```
const FSlateBrush * SFilmOverlayOptions::GetCurrentThumbnail() const
```

AST · строки 866–887

```
868 Объявляет — TSharedPtr<SFilmOverlay> Widget = GetFilmOverlayWidget();
869 Если (!Widget.IsValid())
871   Возвращает FLevelSequenceEditorStyle::Get()->GetBrush("FilmOverlay.DefaultThumbnail")
874 Объявляет — FName PrimaryOverlay = Widget->GetPrimaryFilmOverlay();
875 Если (!PrimaryOverlay.IsNone())
877   Если (const TSharedPtr<IFilmOverlay>* Found = UFilmOverlayToolkit::GetPrimaryFilmOverlays().Find(PrimaryOverlay))
879     Если (Found->IsValid())
881       Возвращает Found->Get()->GetThumbnail()
886 Возвращает FLevelSequenceEditorStyle::Get()->GetBrush("FilmOverlay.DefaultThumbnail")
```

<a id="sym-507299"></a>

## SFilmOverlayOptions::GetPrimaryFilmOverlay

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 889 · function

```
IFilmOverlay * SFilmOverlayOptions::GetPrimaryFilmOverlay() const
```

AST · строки 889–900

```
891 Если (TSharedPtr<SFilmOverlay> FilmOverlayWidget = GetFilmOverlayWidget())
893   Объявляет — FName CurrentPrimaryOverlay = FilmOverlayWidget->GetPrimaryFilmOverlay();
894   Если (!CurrentPrimaryOverlay.IsNone())
896     Возвращает UFilmOverlayToolkit::GetPrimaryFilmOverlays()[CurrentPrimaryOverlay].Get()
899 Возвращает nullptr
```

<a id="sym-507300"></a>

## SFilmOverlayOptions::BindCommands

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 902 · function

```
void SFilmOverlayOptions::BindCommands(TSharedRef<FUICommandList> Bindings)
```

AST · строки 902–1030

```
904 Объявляет — const FCinematicViewportCommands& Commands = FCinematicViewportCommands::Get();
906 Объявляет — TArray<FName> PrimaryOverlayNames;
907 Вызывает UFilmOverlayToolkit::GetPrimaryFilmOverlays().GenerateKeyArray(PrimaryOverlayNames)
909 Объявляет — TArray<FName> ToggleableOverlayNames;
910 Вызывает UFilmOverlayToolkit::GetToggleableFilmOverlays().GenerateKeyArray(ToggleableOverlayNames)
915 Объявляет — TWeakPtr<SFilmOverlayOptions> WeakThis = StaticCastSharedRef<SFilmOverlayOptions>(AsShared());
917 Вызывает Bindings->MapAction( Commands.Disabled, FExecuteAction::CreateLambda([WeakThis] { if (TSharedPtr<SFilmOverlayOptions> Pinned = WeakThis.Pin()) { Pinned->SetPrimaryFilmOverlay(NAME_None); } }))
927 Цикл — for (int32 OverlayIndex = 0; OverlayIndex < PrimaryOverlayNames.Num(); ++OverlayIndex)
929   Если (Commands.Grid2x2.Get()->GetCommandName() == PrimaryOverlayNames[OverlayIndex])
931     Вызывает Bindings->MapAction( Commands.Grid2x2, FExecuteAction::CreateLambda([WeakThis, OverlayName = PrimaryOverlayNames[OverlayIndex]] { if (TSharedPtr<SFilmOverlayOptions> Pinned = WeakThis.Pin()) { Pinned->SetPrimaryFilmOverlay(OverlayName); } }))
941   Иначе
941     Если (Commands.Grid3x3.Get()->GetCommandName() == PrimaryOverlayNames[OverlayIndex])
943       Вызывает Bindings->MapAction( Commands.Grid3x3, FExecuteAction::CreateLambda([WeakThis, OverlayName = PrimaryOverlayNames[OverlayIndex]] { if (TSharedPtr<SFilmOverlayOptions> Pinned = WeakThis.Pin()) { Pinned->SetPrimaryFilmOverlay(OverlayName); } }))
953     Иначе
953       Если (Commands.Crosshair.Get()->GetCommandName() == PrimaryOverlayNames[OverlayIndex])
955         Вызывает Bindings->MapAction( Commands.Crosshair, FExecuteAction::CreateLambda([WeakThis, OverlayName = PrimaryOverlayNames[OverlayIndex]] { if (TSharedPtr<SFilmOverlayOptions> Pinned = WeakThis.Pin()) { Pinned->SetPrimaryFilmOverlay(OverlayName); } }))
965       Иначе
965         Если (Commands.Rabatment.Get()->GetCommandName() == PrimaryOverlayNames[OverlayIndex])
967           Вызывает Bindings->MapAction( Commands.Rabatment, FExecuteAction::CreateLambda([WeakThis, OverlayName = PrimaryOverlayNames[OverlayIndex]] { if (TSharedPtr<SFilmOverlayOptions> Pinned = WeakThis.Pin()) { Pinned->SetPrimaryFilmOverlay(OverlayName); } }))
979 Цикл — for (int32 OverlayIndex = 0; OverlayIndex < ToggleableOverlayNames.Num(); ++OverlayIndex)
981   Если (Commands.ActionSafe.Get()->GetCommandName() == ToggleableOverlayNames[OverlayIndex])
983     Вызывает Bindings->MapAction( Commands.ActionSafe, FExecuteAction::CreateLambda([WeakThis, OverlayName = ToggleableOverlayNames[OverlayIndex]] { if (TSharedPtr<SFilmOverlayOptions> Pinned = WeakThis.Pin()) { Pinned->ToggleFilmOverlay(OverlayName); } }))
993   Иначе
993     Если (Commands.TitleSafe.Get()->GetCommandName() == ToggleableOverlayNames[OverlayIndex])
995       Вызывает Bindings->MapAction( Commands.TitleSafe, FExecuteAction::CreateLambda([WeakThis, OverlayName = ToggleableOverlayNames[OverlayIndex]] { if (TSharedPtr<SFilmOverlayOptions> Pinned = WeakThis.Pin()) { Pinned->ToggleFilmOverlay(OverlayName); } }))
1005     Иначе
1005       Если (Commands.CustomSafe.Get()->GetCommandName() == ToggleableOverlayNames[OverlayIndex])
1007         Вызывает Bindings->MapAction( Commands.CustomSafe, FExecuteAction::CreateLambda([WeakThis, OverlayName = ToggleableOverlayNames[OverlayIndex]] { if (TSharedPtr<SFilmOverlayOptions> Pinned = WeakThis.Pin()) { Pinned->ToggleFilmOverlay(OverlayName); } }))
1017       Иначе
1017         Если (Commands.Letterbox.Get()->GetCommandName() == ToggleableOverlayNames[OverlayIndex])
1019           Вызывает Bindings->MapAction( Commands.Letterbox, FExecuteAction::CreateLambda([WeakThis, OverlayName = ToggleableOverlayNames[OverlayIndex]] { if (TSharedPtr<SFilmOverlayOptions> Pinned = WeakThis.Pin()) { Pinned->ToggleFilmOverlay(OverlayName); } }))
```

<a id="sym-507301"></a>

## SFilmOverlayOptions::BindCommands::__anon8dbaec150a02

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 920 · function

```
SFilmOverlayOptions::BindCommands::__anon8dbaec150a02
```

Лямбда AST · строки 920–925

```
919 Захват лямбды — [WeakThis]
921 Если (TSharedPtr<SFilmOverlayOptions> Pinned = WeakThis.Pin())
923   Вызывает Pinned->SetPrimaryFilmOverlay(NAME_None)
```

<a id="sym-507302"></a>

## SFilmOverlayOptions::BindCommands::__anon8dbaec150b02

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 934 · function

```
SFilmOverlayOptions::BindCommands::__anon8dbaec150b02
```

Лямбда AST · строки 934–939

```
933 Захват лямбды — [WeakThis, OverlayName = PrimaryOverlayNames[OverlayIndex]]
935 Если (TSharedPtr<SFilmOverlayOptions> Pinned = WeakThis.Pin())
937   Вызывает Pinned->SetPrimaryFilmOverlay(OverlayName)
```

<a id="sym-507303"></a>

## SFilmOverlayOptions::BindCommands::__anon8dbaec150c02

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 946 · function

```
SFilmOverlayOptions::BindCommands::__anon8dbaec150c02
```

Лямбда AST · строки 946–951

```
945 Захват лямбды — [WeakThis, OverlayName = PrimaryOverlayNames[OverlayIndex]]
947 Если (TSharedPtr<SFilmOverlayOptions> Pinned = WeakThis.Pin())
949   Вызывает Pinned->SetPrimaryFilmOverlay(OverlayName)
```

<a id="sym-507304"></a>

## SFilmOverlayOptions::BindCommands::__anon8dbaec150d02

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 958 · function

```
SFilmOverlayOptions::BindCommands::__anon8dbaec150d02
```

Лямбда AST · строки 958–963

```
957 Захват лямбды — [WeakThis, OverlayName = PrimaryOverlayNames[OverlayIndex]]
959 Если (TSharedPtr<SFilmOverlayOptions> Pinned = WeakThis.Pin())
961   Вызывает Pinned->SetPrimaryFilmOverlay(OverlayName)
```

<a id="sym-507305"></a>

## SFilmOverlayOptions::BindCommands::__anon8dbaec150e02

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 970 · function

```
SFilmOverlayOptions::BindCommands::__anon8dbaec150e02
```

Лямбда AST · строки 970–975

```
969 Захват лямбды — [WeakThis, OverlayName = PrimaryOverlayNames[OverlayIndex]]
971 Если (TSharedPtr<SFilmOverlayOptions> Pinned = WeakThis.Pin())
973   Вызывает Pinned->SetPrimaryFilmOverlay(OverlayName)
```

<a id="sym-507306"></a>

## SFilmOverlayOptions::BindCommands::__anon8dbaec150f02

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 986 · function

```
SFilmOverlayOptions::BindCommands::__anon8dbaec150f02
```

Лямбда AST · строки 986–991

```
985 Захват лямбды — [WeakThis, OverlayName = ToggleableOverlayNames[OverlayIndex]]
987 Если (TSharedPtr<SFilmOverlayOptions> Pinned = WeakThis.Pin())
989   Вызывает Pinned->ToggleFilmOverlay(OverlayName)
```

<a id="sym-507307"></a>

## SFilmOverlayOptions::BindCommands::__anon8dbaec151002

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 998 · function

```
SFilmOverlayOptions::BindCommands::__anon8dbaec151002
```

Лямбда AST · строки 998–1003

```
997 Захват лямбды — [WeakThis, OverlayName = ToggleableOverlayNames[OverlayIndex]]
999 Если (TSharedPtr<SFilmOverlayOptions> Pinned = WeakThis.Pin())
1001   Вызывает Pinned->ToggleFilmOverlay(OverlayName)
```

<a id="sym-507308"></a>

## SFilmOverlayOptions::BindCommands::__anon8dbaec151102

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 1010 · function

```
SFilmOverlayOptions::BindCommands::__anon8dbaec151102
```

Лямбда AST · строки 1010–1015

```
1009 Захват лямбды — [WeakThis, OverlayName = ToggleableOverlayNames[OverlayIndex]]
1011 Если (TSharedPtr<SFilmOverlayOptions> Pinned = WeakThis.Pin())
1013   Вызывает Pinned->ToggleFilmOverlay(OverlayName)
```

<a id="sym-507309"></a>

## SFilmOverlayOptions::BindCommands::__anon8dbaec151202

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.cpp, строка 1022 · function

```
SFilmOverlayOptions::BindCommands::__anon8dbaec151202
```

Лямбда AST · строки 1022–1027

```
1021 Захват лямбды — [WeakThis, OverlayName = ToggleableOverlayNames[OverlayIndex]]
1023 Если (TSharedPtr<SFilmOverlayOptions> Pinned = WeakThis.Pin())
1025   Вызывает Pinned->ToggleFilmOverlay(OverlayName)
```

<a id="sym-507310"></a>

## SFilmOverlay::SLATE_BEGIN_ARGS

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.h, строка 18 · function

```
SFilmOverlay::SLATE_BEGIN_ARGS(SFilmOverlay)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-507311"></a>

## SFilmOverlay::SLATE_ATTRIBUTE

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.h, строка 21 · prototype

```
SFilmOverlay::SLATE_ATTRIBUTE(TArray<IFilmOverlay * >,FilmOverlays)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
User provided array of overlays to draw
```

<a id="sym-507312"></a>

## SFilmOverlay::OnPaint

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.h, строка 29 · prototype

```
int32 SFilmOverlay::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0508.md#sym-507283)

Комментарий исходника

```
Paint this widget
```

<a id="sym-507313"></a>

## SFilmOverlay::SetFilmOverlays

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.h, строка 32 · function

```
void SFilmOverlay::SetFilmOverlays(const TAttribute<TArray<IFilmOverlay * >> & InFilmOverlays)
```

Выполняет присваивание FilmOverlays из InFilmOverlays. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–35

```
34 Записывает в FilmOverlays значение InFilmOverlays
```

<a id="sym-507314"></a>

## SFilmOverlay::SetPrimaryFilmOverlay

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.h, строка 38 · function

```
void SFilmOverlay::SetPrimaryFilmOverlay(const FName InFilmOverlay)
```

Выполняет присваивание PrimaryFilmOverlay из InFilmOverlay. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 38–41

```
40 Записывает в PrimaryFilmOverlay значение InFilmOverlay
```

<a id="sym-507315"></a>

## SFilmOverlay::GetPrimaryFilmOverlay

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.h, строка 44 · function

```
FName SFilmOverlay::GetPrimaryFilmOverlay() const
```

AST · строки 44–47

```
46 Возвращает PrimaryFilmOverlay
```

<a id="sym-507316"></a>

## SFilmOverlayOptions::SLATE_BEGIN_ARGS

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.h, строка 61 · function

```
SFilmOverlayOptions::SLATE_BEGIN_ARGS(SFilmOverlayOptions)
```

AST · строки 61–63

```
62 Инициализирует — : _IsComboButton(true)
63 Пустое тело функции.
```

<a id="sym-507317"></a>

## SFilmOverlayOptions::SLATE_ATTRIBUTE

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.h, строка 65 · prototype

```
SFilmOverlayOptions::SLATE_ATTRIBUTE(bool,IsComboButton)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Set this to false in order to directly show the menu content, instead of showing a button to summon it
```

<a id="sym-507318"></a>

## SFilmOverlayOptions::GetFilmOverlayWidget

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.h, строка 72 · prototype

```
TSharedPtr<SFilmOverlay> SFilmOverlayOptions::GetFilmOverlayWidget() const
```

[Разбор связанной реализации](symbols-0508.md#sym-507296)

Комментарий исходника

```
Retrieve the actual overlay widget that this widget controls. Can be positioned in any other widget hierarchy.
```

<a id="sym-507319"></a>

## SFilmOverlayOptions::BindCommands

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.h, строка 75 · prototype

```
void SFilmOverlayOptions::BindCommands(TSharedRef<FUICommandList>)
```

[Разбор связанной реализации](symbols-0508.md#sym-507300)

Комментарий исходника

```
Bind commands for the overlays
```

<a id="sym-507320"></a>

## SFilmOverlayOptions::RegisterDefaultOverlays

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.h, строка 78 · prototype

```
void SFilmOverlayOptions::RegisterDefaultOverlays()
```

[Разбор связанной реализации](symbols-0508.md#sym-507284)

Комментарий исходника

```
Register the default primary and toggleable overlays into UFilmOverlayToolkit (idempotent).
```

<a id="sym-507321"></a>

## SFilmOverlayOptions::GetMenuContent

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.h, строка 83 · prototype

```
TSharedRef<SWidget> SFilmOverlayOptions::GetMenuContent()
```

[Разбор связанной реализации](symbols-0508.md#sym-507288)

Комментарий исходника

```
Generate menu content for the combo button
```

<a id="sym-507322"></a>

## SFilmOverlayOptions::ConstructPrimaryOverlaysMenu

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.h, строка 86 · prototype

```
TSharedRef<SWidget> SFilmOverlayOptions::ConstructPrimaryOverlaysMenu()
```

[Разбор связанной реализации](symbols-0508.md#sym-507289)

Комментарий исходника

```
Construct the part of the menu that defines the set of film overlays
```

<a id="sym-507323"></a>

## SFilmOverlayOptions::ConstructToggleableOverlaysMenu

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.h, строка 89 · prototype

```
TSharedRef<SWidget> SFilmOverlayOptions::ConstructToggleableOverlaysMenu()
```

[Разбор связанной реализации](symbols-0508.md#sym-507290)

Комментарий исходника

```
Construct the part of the menu that defines the set of toggleable overlays (currently just safe-frames)
```

<a id="sym-507324"></a>

## SFilmOverlayOptions::GetCurrentThumbnail

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.h, строка 94 · prototype

```
const FSlateBrush * SFilmOverlayOptions::GetCurrentThumbnail() const
```

[Разбор связанной реализации](symbols-0508.md#sym-507298)

Комментарий исходника

```
Get the thumbnail to be displayed on the combo box button
```

<a id="sym-507325"></a>

## SFilmOverlayOptions::GetPrimaryFilmOverlay

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.h, строка 97 · prototype

```
IFilmOverlay * SFilmOverlayOptions::GetPrimaryFilmOverlay() const
```

[Разбор связанной реализации](symbols-0508.md#sym-507299)

Комментарий исходника

```
Get the primary film overlay ptr (may be nullptr)
```

<a id="sym-507326"></a>

## SFilmOverlayOptions::GetActiveFilmOverlays

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.h, строка 100 · prototype

```
TArray<IFilmOverlay * > SFilmOverlayOptions::GetActiveFilmOverlays() const
```

[Разбор связанной реализации](symbols-0508.md#sym-507297)

Комментарий исходника

```
Get an array of all enabled film overlays
```

<a id="sym-507327"></a>

## SFilmOverlayOptions::SetPrimaryFilmOverlay

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.h, строка 103 · prototype

```
FReply SFilmOverlayOptions::SetPrimaryFilmOverlay(FName InName)
```

[Разбор связанной реализации](symbols-0508.md#sym-507294)

Комментарий исходника

```
Set the current primary overlay to the specified name
```

<a id="sym-507328"></a>

## SFilmOverlayOptions::GetPrimaryColorTint

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.h, строка 106 · prototype

```
FLinearColor SFilmOverlayOptions::GetPrimaryColorTint() const
```

[Разбор связанной реализации](symbols-0508.md#sym-507286)

Комментарий исходника

```
Get/Set the color tint override for the current primary overlay
```

<a id="sym-507329"></a>

## SFilmOverlayOptions::OnPrimaryColorTintChanged

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.h, строка 107 · prototype

```
void SFilmOverlayOptions::OnPrimaryColorTintChanged(const FLinearColor & Tint)
```

[Разбор связанной реализации](symbols-0508.md#sym-507287)

<a id="sym-507330"></a>

## SFilmOverlayOptions::ToggleFilmOverlay

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/FilmOverlays.h, строка 110 · prototype

```
FReply SFilmOverlayOptions::ToggleFilmOverlay(FName InName)
```

[Разбор связанной реализации](symbols-0508.md#sym-507295)

Комментарий исходника

```
Toggle the film overlay enabled or disabled
```

<a id="sym-507331"></a>

## UE::CinematicViewport::Private::AddOverlayOptionsEntry

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 40 · function

```
void UE::CinematicViewport::Private::AddOverlayOptionsEntry(UToolMenu * InMenu)
```

AST · строки 40–110

```
42 Если (!InMenu)
44   Завершает вызов без значения
47 Объявляет — UCinematicLevelViewportToolbarContext* const Context = InMenu->FindContext<UCinematicLevelViewportToolbarContext>();
48 Если (!Context)
50   Завершает вызов без значения
53 Объявляет — FToolMenuInsert InsertPosition("ViewportTypes", EToolMenuInsertType::After);
54 Объявляет — FToolMenuSection& Section = InMenu->AddSection(NAME_None, FText(), InsertPosition);
55 Вызывает Section.AddSeparator(NAME_None)
57 Объявляет — TWeakPtr<SCinematicLevelViewport> CinematicLevelViewport = Context->CinematicLevelViewport;
58 Объявляет — TAttribute<FSlateIcon> IconAttribute = TAttribute<FSlateIcon>::CreateLambda( [WeakViewport = CinematicLevelViewport]() { if (TSharedPtr<SCinematicLevelViewport> CinematicViewportPinned = WeakViewport.Pin()) { if (const TSharedPtr<SFilmOverlay>& OverlayWidget = CinematicViewportPinned->GetOverlayWidget()) { FName CurrentPrimaryOverlay = OverlayWidget->GetPrimaryFilmOverlay(); if (!CurrentPrimaryOverlay.IsNone()) { // Combine strings to find the proper Icon FName BrushName = FName("FilmOverlay." + CurrentPrimaryOverlay.ToString() + ".Small"); FSlateIcon Icon = FSlateIcon(FLevelSequenceEditorStyle::Get()->GetStyleSetName(), BrushName); if (Icon.IsSet()) { return Icon; } } } } return FSlateIcon(FLevelSequenceEditorStyle::Get()->GetStyleSetName(), "FilmOverlay.Disabled.Small"); } );
83 Объявляет — FToolMenuEntry Entry = Section.AddSubMenu( "OverlayOptions", LOCTEXT("OverlayOptionsLabel", "Film Overlay Options"), LOCTEXT( "OverlayOptionsTooltip", "Displays a list of available film overlays to apply to this viewport." ), FNewToolMenuDelegate::CreateLambda( [CinematicLevelViewport](UToolMenu* Submenu) -> void { if (TSharedPtr<SCinematicLevelViewport> CinematicLevelViewportPinned = CinematicLevelViewport.Pin()) { TSharedRef<SFilmOverlayOptions> FilmOverlayOptions = SNew(SFilmOverlayOptions, CinematicLevelViewportPinned->GetOverlayWidget()).IsComboButton(false); Submenu->AddMenuEntry( "FilmOverlay", FToolMenuEntry::InitWidget("FilmOverlay", FilmOverlayOptions, FText()) ); } } ), false, IconAttribute );
108 Вызывает Entry.SetShowInToolbarTopLevel(true)
109 Вызывает Section.AddEntry(Entry)
```

<a id="sym-507332"></a>

## UE::CinematicViewport::Private::AddOverlayOptionsEntry::__anona82b51700102

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 60 · function

```
UE::CinematicViewport::Private::AddOverlayOptionsEntry::__anona82b51700102()
```

Лямбда AST · строки 60–80

```
59 Захват лямбды — [WeakViewport = CinematicLevelViewport]
61 Если (TSharedPtr<SCinematicLevelViewport> CinematicViewportPinned = WeakViewport.Pin())
63   Если (const TSharedPtr<SFilmOverlay>& OverlayWidget = CinematicViewportPinned->GetOverlayWidget())
65     Объявляет — FName CurrentPrimaryOverlay = OverlayWidget->GetPrimaryFilmOverlay();
66     Если (!CurrentPrimaryOverlay.IsNone())
69       Объявляет — FName BrushName = FName("FilmOverlay." + CurrentPrimaryOverlay.ToString() + ".Small");
70       Объявляет — FSlateIcon Icon = FSlateIcon(FLevelSequenceEditorStyle::Get()->GetStyleSetName(), BrushName);
71       Если (Icon.IsSet())
73         Возвращает Icon
79 Возвращает FSlateIcon(FLevelSequenceEditorStyle::Get()->GetStyleSetName(), "FilmOverlay.Disabled.Small")
```

<a id="sym-507333"></a>

## UE::CinematicViewport::Private::AddOverlayOptionsEntry::__anona82b51700202

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 92 · function

```
void UE::CinematicViewport::Private::AddOverlayOptionsEntry::__anona82b51700202(UToolMenu* Submenu)
```

Лямбда AST · строки 92–102

```
91 Захват лямбды — [CinematicLevelViewport]
93 Если (TSharedPtr<SCinematicLevelViewport> CinematicLevelViewportPinned = CinematicLevelViewport.Pin())
95   Объявляет — TSharedRef<SFilmOverlayOptions> FilmOverlayOptions = SNew(SFilmOverlayOptions, CinematicLevelViewportPinned->GetOverlayWidget()).IsComboButton(false);
98   Вызывает Submenu->AddMenuEntry( "FilmOverlay", FToolMenuEntry::InitWidget("FilmOverlay", FilmOverlayOptions, FText()) )
```

<a id="sym-507334"></a>

## UE::CinematicViewport::Private::SNonThrottledSpinBox::OnMouseButtonDown

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 115 · function

```
FReply UE::CinematicViewport::Private::SNonThrottledSpinBox::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 115–123

```
117 Объявляет — FReply Reply = SSpinBox<T>::OnMouseButtonDown(MyGeometry, MouseEvent);
118 Если (Reply.IsEventHandled())
120   Вызывает Reply.PreventThrottling()
122 Возвращает Reply
```

<a id="sym-507335"></a>

## FTypeInterfaceProxy::GetMinFractionalDigits

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 132 · function

```
int32 FTypeInterfaceProxy::GetMinFractionalDigits() const
```

AST · строки 132–135

```
134 Возвращает 0
```

<a id="sym-507336"></a>

## FTypeInterfaceProxy::GetMaxFractionalDigits

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 136 · function

```
int32 FTypeInterfaceProxy::GetMaxFractionalDigits() const
```

AST · строки 136–139

```
138 Возвращает 0
```

<a id="sym-507337"></a>

## FTypeInterfaceProxy::SetMinFractionalDigits

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 142 · function

```
void FTypeInterfaceProxy::SetMinFractionalDigits(const TAttribute<TOptional<int32>> & NewValue)
```

AST · строки 142–142

```
142 Пустое тело функции.
```

<a id="sym-507338"></a>

## FTypeInterfaceProxy::SetMaxFractionalDigits

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 144 · function

```
void FTypeInterfaceProxy::SetMaxFractionalDigits(const TAttribute<TOptional<int32>> & NewValue)
```

AST · строки 144–144

```
144 Пустое тело функции.
```

<a id="sym-507339"></a>

## FTypeInterfaceProxy::ToString

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 147 · function

```
FString FTypeInterfaceProxy::ToString(const double & Value) const
```

AST · строки 147–154

```
149 Если (Impl.IsValid())
151   Возвращает Impl->ToString(Value)
153 Возвращает FString()
```

<a id="sym-507340"></a>

## FTypeInterfaceProxy::FromString

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 156 · function

```
TOptional<double> FTypeInterfaceProxy::FromString(const FString & InString,const double & InExistingValue)
```

AST · строки 156–163

```
158 Если (Impl.IsValid())
160   Возвращает Impl->FromString(InString, InExistingValue)
162 Возвращает TOptional<double>()
```

<a id="sym-507341"></a>

## FTypeInterfaceProxy::IsCharacterValid

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 166 · function

```
bool FTypeInterfaceProxy::IsCharacterValid(TCHAR InChar) const
```

AST · строки 166–173

```
168 Если (Impl.IsValid())
170   Возвращает Impl->IsCharacterValid(InChar)
172 Возвращает false
```

<a id="sym-507342"></a>

## FCinematicViewportClient::FCinematicViewportClient

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 176 · function

```
FCinematicViewportClient::FCinematicViewportClient()
```

AST · строки 176–183

```
177 Инициализирует — : FLevelEditorViewportClient(nullptr)
179 Записывает в bDrawAxes значение false
180 Записывает в bIsRealtime значение true
181 Вызывает SetAllowCinematicControl(true)
182 Записывает в bDisableInput значение false
```

<a id="sym-507343"></a>

## SPreArrangedBox::DECLARE_DELEGATE_OneParam

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 188 · prototype

```
SPreArrangedBox::DECLARE_DELEGATE_OneParam(FOnArrange,const FGeometry &)
```

Явное объявление · строки 188–188

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnArrange,const FGeometry &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-507344"></a>

## SPreArrangedBox::SLATE_BEGIN_ARGS

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 190 · function

```
SPreArrangedBox::SLATE_BEGIN_ARGS(SPreArrangedBox)
```

AST · строки 190–190

```
190 Пустое тело функции.
```

<a id="sym-507345"></a>

## SPreArrangedBox::SLATE_EVENT

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 191 · function

```
SPreArrangedBox::SLATE_EVENT(FOnArrange,OnArrange)
```

Границы Ctags · строки 191–202

```
197 Записывает в OnArrange значение InArgs._OnArrange
198 Операция — ChildSlot [ InArgs._Content.Widget ]
```

<a id="sym-507346"></a>

## SPreArrangedBox::OnArrangeChildren

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 204 · function

```
void SPreArrangedBox::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 204–208

```
206 Вызывает OnArrange.ExecuteIfBound(AllottedGeometry)
207 Вызывает SCompoundWidget::OnArrangeChildren(AllottedGeometry, ArrangedChildren)
```

<a id="sym-507347"></a>

## SCinematicPreviewViewport::OnGetViewportBorderBrush

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 218 · function

```
const FSlateBrush * SCinematicPreviewViewport::OnGetViewportBorderBrush() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 218–218

```
218 Возвращает nullptr
```

<a id="sym-507348"></a>

## SCinematicPreviewViewport::IsActorEditorContextVisible

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 219 · function

```
bool SCinematicPreviewViewport::IsActorEditorContextVisible() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 219–219

```
219 Возвращает false
```

<a id="sym-507349"></a>

## SCinematicPreviewViewport::GetSelectedActorsCurrentLevelTextVisibility

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 220 · function

```
EVisibility SCinematicPreviewViewport::GetSelectedActorsCurrentLevelTextVisibility() const
```

AST · строки 220–220

```
220 Возвращает EVisibility::Collapsed
```

<a id="sym-507350"></a>

## SCinematicPreviewViewport::BuildViewportToolbar

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 222 · function

```
TSharedPtr<SWidget> SCinematicPreviewViewport::BuildViewportToolbar()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 222–225

```
224 Возвращает nullptr
```

<a id="sym-507351"></a>

## SCinematicPreviewViewport::ExtendToolbarContext

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 228 · function

```
void SCinematicPreviewViewport::ExtendToolbarContext(FToolMenuContext & InToolMenuContext)
```

AST · строки 228–236

```
230 Объявляет — UCinematicLevelViewportToolbarContext* CinematicViewportContext = NewObject<UCinematicLevelViewportToolbarContext>();
233 Записывает в CinematicViewportContext->CinematicLevelViewport значение CinematicLevelViewport
235 Вызывает InToolMenuContext.AddObject(CinematicViewportContext)
```

<a id="sym-507352"></a>

## SCinematicPreviewViewport::SetCinematicLevelViewport

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 238 · function

```
void SCinematicPreviewViewport::SetCinematicLevelViewport(const TWeakPtr<SCinematicLevelViewport> & InCinematicLevelViewport)
```

Выполняет присваивание CinematicLevelViewport из InCinematicLevelViewport. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 238–241

```
240 Записывает в CinematicLevelViewport значение InCinematicLevelViewport
```

<a id="sym-507353"></a>

## SCinematicPreviewViewport::ExtendLevelToolbar

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 243 · function

```
void SCinematicPreviewViewport::ExtendLevelToolbar()
```

AST · строки 243–257

```
245 Если (UToolMenu* const Submenu = UToolMenus::Get()->ExtendMenu("LevelEditor.ViewportToolbar.Camera"))
247   Вызывает Submenu->AddDynamicSection( "CinematicCameraExtensionDynamicSection", FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InDynamicMenu) { UE::CinematicViewport::Private::AddOverlayOptionsEntry(InDynamicMenu); } ) )
```

<a id="sym-507354"></a>

## SCinematicPreviewViewport::ExtendLevelToolbar::__anona82b51700302

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 251 · function

```
SCinematicPreviewViewport::ExtendLevelToolbar::__anona82b51700302(UToolMenu* InDynamicMenu)
```

Лямбда AST · строки 251–253

```
250 Захват лямбды — []
252 Вызывает UE::CinematicViewport::Private::AddOverlayOptionsEntry(InDynamicMenu)
```

<a id="sym-507355"></a>

## SCinematicPreviewViewport::MakeExternalViewportToolbar

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 259 · function

```
TSharedPtr<SWidget> SCinematicPreviewViewport::MakeExternalViewportToolbar()
```

AST · строки 259–282

```
262 Вызывает ExtendLevelToolbar()
265 Объявляет — TSharedRef<SVerticalBox> ToolbarsWidget = SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SLevelViewport::BuildViewportToolbar().ToSharedRef() ] + SVerticalBox::Slot() .MaxHeight(1.0f) [ CreateViewportIndicatorWidget( TAttribute<EVisibility>::CreateSP(this, &SCinematicPreviewViewport::OnGetCinematicViewportIndicatorVisibility) ).ToSharedRef() ];
281 Возвращает ToolbarsWidget
```

<a id="sym-507356"></a>

## SCinematicPreviewViewport::GetBorderColorAndOpacity

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 284 · function

```
FSlateColor SCinematicPreviewViewport::GetBorderColorAndOpacity() const
```

Возвращает результат OnGetViewportBorderColorAndOpacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–287

```
286 Возвращает OnGetViewportBorderColorAndOpacity()
```

<a id="sym-507357"></a>

## SCinematicPreviewViewport::GetBorderBrush

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 289 · function

```
const FSlateBrush * SCinematicPreviewViewport::GetBorderBrush() const
```

Возвращает результат SLevelViewport::OnGetViewportBorderBrush без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 289–292

```
291 Возвращает SLevelViewport::OnGetViewportBorderBrush()
```

<a id="sym-507358"></a>

## SCinematicPreviewViewport::GetBorderVisibility

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 294 · function

```
EVisibility SCinematicPreviewViewport::GetBorderVisibility() const
```

AST · строки 294–298

```
296 Объявляет — const EVisibility ViewportContentVisibility = SLevelViewport::OnGetViewportContentVisibility();
297 Возвращает ViewportContentVisibility == EVisibility::Visible ? EVisibility::HitTestInvisible : ViewportContentVisibility
```

<a id="sym-507359"></a>

## SCinematicPreviewViewport::OnGetFocusedViewportIndicatorVisibility

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 300 · function

```
EVisibility SCinematicPreviewViewport::OnGetFocusedViewportIndicatorVisibility() const
```

AST · строки 300–300

```
300 Возвращает EVisibility::Collapsed
```

<a id="sym-507360"></a>

## SCinematicPreviewViewport::OnGetCinematicViewportIndicatorVisibility

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 302 · function

```
EVisibility SCinematicPreviewViewport::OnGetCinematicViewportIndicatorVisibility() const
```

Возвращает результат SLevelViewport::OnGetFocusedViewportIndicatorVisibility без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–305

```
304 Возвращает SLevelViewport::OnGetFocusedViewportIndicatorVisibility()
```

<a id="sym-507361"></a>

## SCinematicLevelViewport::Construct

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 314 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SCinematicLevelViewport::Construct(const FArguments & InArgs)
```

AST · строки 314–641

```
316 Записывает в ParentLayout значение InArgs._ParentLayout
317 Записывает в LayoutName значение InArgs._LayoutName
318 Записывает в RevertToLayoutName значение InArgs._RevertToLayoutName
320 Записывает в ViewportClient значение MakeShareable( new FCinematicViewportClient() )
322 Объявляет — FAssetEditorViewportConstructionArgs ViewportConstructionArgs;
323 Записывает в ViewportConstructionArgs.ConfigKey значение LayoutName
324 Записывает в ViewportConstructionArgs.ParentLayout значение ParentLayout.Pin()
325 Записывает в ViewportConstructionArgs.bRealtime значение true
327 Записывает в ViewportWidget значение SNew(SCinematicPreviewViewport, ViewportConstructionArgs) .LevelEditorViewportClient(ViewportClient) .ParentLevelEditor(InArgs._ParentLevelEditor)
331 Вызывает ViewportWidget->SetCinematicLevelViewport(SharedThis(this))
333 Вызывает ViewportClient->SetViewportWidget(ViewportWidget)
338 Вызывает ViewportClient->SetGameView(true)
340 Записывает в TypeInterfaceProxy значение MakeShareable( new FTypeInterfaceProxy )
342 Вызывает FLevelSequenceEditorToolkit::OnOpened().AddSP(this, &SCinematicLevelViewport::OnEditorOpened)
344 Объявляет — FLinearColor Gray(.3f, .3f, .3f, 1.f);
346 Записывает в CommandList значение MakeShared<FUICommandList>()
349 Вызывает FCinematicViewportCommands::Register()
350 Вызывает FLevelSequenceEditorCommands::Register()
352 Записывает в OverlayWidget значение SNew(SFilmOverlay).Visibility(EVisibility::HitTestInvisible)
356 Вызывает SFilmOverlayOptions::RegisterDefaultOverlays()
358 Объявляет — const FCinematicViewportCommands& Commands = FCinematicViewportCommands::Get();
359 Объявляет — TWeakPtr<SFilmOverlay> WeakOverlay = OverlayWidget;
361 Объявляет — auto MakePrimaryAction = [WeakOverlay](FName OverlayName) -> FExecuteAction { return FExecuteAction::CreateLambda([WeakOverlay, OverlayName] { if (TSharedPtr<SFilmOverlay> Pinned = WeakOverlay.Pin()) { Pinned->SetPrimaryFilmOverlay(OverlayName); } }); };
372 Объявляет — auto MakeToggleAction = [](FName OverlayName) -> FExecuteAction { return FExecuteAction::CreateLambda([OverlayName] { if (const TSharedPtr<IFilmOverlay>* Overlay = UFilmOverlayToolkit::GetToggleableFilmOverlays().Find(OverlayName)) { if (Overlay->IsValid()) { (*Overlay)->SetEnabled(!(*Overlay)->IsEnabled()); } } }); };
386 Вызывает CommandList->MapAction(Commands.Disabled, MakePrimaryAction(NAME_None))
387 Вызывает CommandList->MapAction(Commands.Grid3x3, MakePrimaryAction(FName("Grid3x3")))
388 Вызывает CommandList->MapAction(Commands.Grid2x2, MakePrimaryAction(FName("Grid2x2")))
389 Вызывает CommandList->MapAction(Commands.Crosshair, MakePrimaryAction(FName("Crosshair")))
390 Вызывает CommandList->MapAction(Commands.Rabatment, MakePrimaryAction(FName("Rabatment")))
391 Вызывает CommandList->MapAction(Commands.ActionSafe, MakeToggleAction(FName("ActionSafe")))
392 Вызывает CommandList->MapAction(Commands.TitleSafe, MakeToggleAction(FName("TitleSafe")))
393 Вызывает CommandList->MapAction(Commands.CustomSafe, MakeToggleAction(FName("CustomSafe")))
394 Вызывает CommandList->MapAction(Commands.Letterbox, MakeToggleAction(FName("LetterBox")))
397 Записывает в DecoratedTransportControls значение SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SSpacer) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5.f, 0.f) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SBorder) .Padding(0) .BorderImage(nullptr) .ForegroundColor(FAppStyle::GetSlateColor("SelectionColor").GetColor(FWidgetStyle())) [ SNew(UE::CinematicViewport::Private::SNonThrottledSpinBox<double>) .TypeInterface(TypeInterfaceProxy) .Style(FAppStyle::Get(), "Sequencer.HyperlinkSpinBox") .Font(FAppStyle::GetFontStyle("Sequencer.FixedFont")) .OnValueCommitted(this, &SCinematicLevelViewport::OnTimeCommitted) .OnValueChanged(this, &SCinematicLevelViewport::SetTime) .MinValue(TOptional<double>()) .MaxValue(TOptional<double>()) .OnEndSliderMovement(this, &SCinematicLevelViewport::SetTime) .Value(this, &SCinematicLevelViewport::GetTime) .ToolTipText(LOCTEXT("TimeLocalToCurrentSequence", "The current time of the sequence relative to the focused sequence.")) .Delta_Lambda([this]() { return UIData.OuterResolution.AsDecimal() * UIData.OuterPlayRate.AsInterval(); }) .LinearDeltaSensitivity(25) .MinDesiredWidth(this, &SCinematicLevelViewport::GetPlayTimeMinDesiredWidth) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SAssignNew(TransportControlsContainer, SBox) ] + SHorizontalBox::Slot() [ SNew(SSpacer) ]
448 Объявляет — TSharedRef<SWidget> MainViewport = SNew(SBorder) .BorderImage(FAppStyle::GetBrush("BlackBrush")) .ForegroundColor(Gray) .Padding(0) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) .Visibility_Lambda([] { return GLevelEditorModeTools().IsViewportUIHidden() ? EVisibility::Hidden : EVisibility::Visible; }) + SHorizontalBox::Slot() [ ViewportWidget->MakeExternalViewportToolbar().ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SSpacer) .Size(FVector2D(0, 55)) ] ] + SVerticalBox::Slot() [ SNew(SPreArrangedBox) .OnArrange(this, &SCinematicLevelViewport::CacheDesiredViewportSize) [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(SSpacer) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) [ SNew(SBox) .HeightOverride(this, &SCinematicLevelViewport::GetDesiredViewportHeight) .WidthOverride(this, &SCinematicLevelViewport::GetDesiredViewportWidth) [ SNew(SOverlay) + SOverlay::Slot() [ ViewportWidget.ToSharedRef() ] + SOverlay::Slot()[OverlayWidget.ToSharedRef() ] ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .Padding(10.f, 0.f) [ SAssignNew(ViewportControls, SBox) .Visibility(this, &SCinematicLevelViewport::GetControlsVisibility) .WidthOverride(this, &SCinematicLevelViewport::GetDesiredViewportWidth) .Padding(FMargin(0.f, 10.f, 0.f, 0.f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .AutoWidth() [ SNew(STextBlock) .ColorAndOpacity(Gray) .Text_Lambda([this]{ return UIData.ShotName; }) .ToolTipText(LOCTEXT("CurrentSequence", "The name of the currently evaluated sequence.")) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .AutoWidth() .Padding(FMargin(5.f, 0.f, 0.f, 0.f)) [ SNew(STextBlock) .ColorAndOpacity(Gray) .Text_Lambda([this] { return UIData.CameraName; }) .ToolTipText(LOCTEXT("CurrentCamera", "The name of the current camera.")) ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Center) .AutoWidth() [ SNew(STextBlock) .ColorAndOpacity(Gray) .Text_Lambda([this] { return UIData.Filmback; }) .ToolTipText(LOCTEXT("CurrentFilmback", "The name of the current shot's filmback (the imaging area of the frame/sensor).")) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("Sequencer.FixedFont")) .ColorAndOpacity(Gray) .Text_Lambda([this] { return UIData.LocalPlaybackTime; }) .ToolTipText(LOCTEXT("LocalPlaybackTime", "The current playback time relative to the currently evaluated sequence.")) .MinDesiredWidth(this, &SCinematicLevelViewport::GetPlayTimeMinDesiredWidth) ] ] ] + SVerticalBox::Slot() [ SNew(SSpacer) ] ] ] + SVerticalBox::Slot() .Padding(5.f) .AutoHeight() [ SNew(SWidgetSwitcher) .WidgetIndex(this, &SCinematicLevelViewport::GetVisibleWidgetIndex) + SWidgetSwitcher::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(5.f) [ SAssignNew(TransportRange, SCinematicTransportRange) ] + SVerticalBox::Slot() .AutoHeight() .Padding(5.f, 0.f) [ SAssignNew(TimeRangeContainer, SBox) ] ] + SWidgetSwitcher::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SBox) .Padding(FMargin(5.f, 10.f)) [ SNew(STextBlock) .ColorAndOpacity(Gray) .Text(LOCTEXT("NoSequencerMessage", "No active Level Sequence Editor detected. Please edit a Level Sequence to enable full controls.")) ] ] ] ];
617 Операция — ChildSlot [ SNew(SOverlay) + SOverlay::Slot() [ MainViewport ] +SOverlay::Slot() [ SNew(SBorder) .BorderImage(ViewportWidget.Get(), &SCinematicPreviewViewport::GetBorderBrush) .BorderBackgroundColor(ViewportWidget.Get(), &SCinematicPreviewViewport::GetBorderColorAndOpacity) .Visibility(ViewportWidget.Get(), &SCinematicPreviewViewport::GetBorderVisibility) .Padding(0.0f) .ShowEffectWhenDisabled( false ) ] ]
637 Вызывает FLevelSequenceEditorToolkit::IterateOpenToolkits([&](FLevelSequenceEditorToolkit& Toolkit){ Setup(Toolkit); return false; })
```

<a id="sym-507362"></a>

## SCinematicLevelViewport::Construct::__anona82b51700402

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 362 · function

```
FExecuteAction SCinematicLevelViewport::Construct::__anona82b51700402(FName OverlayName)
```

Лямбда AST · строки 362–370

```
361 Захват лямбды — [WeakOverlay]
363 Возвращает FExecuteAction::CreateLambda([WeakOverlay, OverlayName] { if (TSharedPtr<SFilmOverlay> Pinned = WeakOverlay.Pin()) { Pinned->SetPrimaryFilmOverlay(OverlayName); } })
```

<a id="sym-507363"></a>

## SCinematicLevelViewport::Construct::__anona82b51700402::__anona82b51700502

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 364 · function

```
SCinematicLevelViewport::Construct::__anona82b51700402::__anona82b51700502
```

Лямбда AST · строки 364–369

```
363 Захват лямбды — [WeakOverlay, OverlayName]
365 Если (TSharedPtr<SFilmOverlay> Pinned = WeakOverlay.Pin())
367   Вызывает Pinned->SetPrimaryFilmOverlay(OverlayName)
```

<a id="sym-507364"></a>

## SCinematicLevelViewport::Construct::__anona82b51700602

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 373 · function

```
FExecuteAction SCinematicLevelViewport::Construct::__anona82b51700602(FName OverlayName)
```

Лямбда AST · строки 373–384

```
372 Захват лямбды — []
374 Возвращает FExecuteAction::CreateLambda([OverlayName] { if (const TSharedPtr<IFilmOverlay>* Overlay = UFilmOverlayToolkit::GetToggleableFilmOverlays().Find(OverlayName)) { if (Overlay->IsValid()) { (*Overlay)->SetEnabled(!(*Overlay)->IsEnabled()); } } })
```

<a id="sym-507365"></a>

## SCinematicLevelViewport::Construct::__anona82b51700602::__anona82b51700702

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 375 · function

```
SCinematicLevelViewport::Construct::__anona82b51700602::__anona82b51700702
```

Лямбда AST · строки 375–383

```
374 Захват лямбды — [OverlayName]
376 Если (const TSharedPtr<IFilmOverlay>* Overlay = UFilmOverlayToolkit::GetToggleableFilmOverlays().Find(OverlayName))
378   Если (Overlay->IsValid())
380     Вызывает (*Overlay)->SetEnabled(!(*Overlay)->IsEnabled())
```

<a id="sym-507366"></a>

## SCinematicLevelViewport::Construct::__anona82b51700802

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 426 · function

```
SCinematicLevelViewport::Construct::__anona82b51700802()
```

Лямбда AST · строки 426–428

```
425 Захват лямбды — [this]
427 Возвращает UIData.OuterResolution.AsDecimal() * UIData.OuterPlayRate.AsInterval()
```

<a id="sym-507367"></a>

## SCinematicLevelViewport::Construct::__anona82b51700902

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 459 · function

```
SCinematicLevelViewport::Construct::__anona82b51700902
```

Лямбда AST · строки 459–459

```
459 Захват лямбды — []
459 Возвращает GLevelEditorModeTools().IsViewportUIHidden() ? EVisibility::Hidden : EVisibility::Visible
```

<a id="sym-507368"></a>

## SCinematicLevelViewport::Construct::__anona82b51700a02

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 529 · function

```
SCinematicLevelViewport::Construct::__anona82b51700a02
```

Лямбда AST · строки 529–529

```
529 Захват лямбды — [this]
529 Возвращает UIData.ShotName
```

<a id="sym-507369"></a>

## SCinematicLevelViewport::Construct::__anona82b51700b02

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 540 · function

```
SCinematicLevelViewport::Construct::__anona82b51700b02
```

Лямбда AST · строки 540–540

```
540 Захват лямбды — [this]
540 Возвращает UIData.CameraName
```

<a id="sym-507370"></a>

## SCinematicLevelViewport::Construct::__anona82b51700c02

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 551 · function

```
SCinematicLevelViewport::Construct::__anona82b51700c02
```

Лямбда AST · строки 551–551

```
551 Захват лямбды — [this]
551 Возвращает UIData.Filmback
```

<a id="sym-507371"></a>

## SCinematicLevelViewport::Construct::__anona82b51700d02

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 561 · function

```
SCinematicLevelViewport::Construct::__anona82b51700d02
```

Лямбда AST · строки 561–561

```
561 Захват лямбды — [this]
561 Возвращает UIData.LocalPlaybackTime
```

<a id="sym-507372"></a>

## SCinematicLevelViewport::Construct::__anona82b51700e02

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 637 · function

```
SCinematicLevelViewport::Construct::__anona82b51700e02(FLevelSequenceEditorToolkit& Toolkit)
```

Лямбда AST · строки 637–640

```
637 Захват лямбды — [&]
638 Вызывает Setup(Toolkit)
639 Возвращает false
```

<a id="sym-507373"></a>

## SCinematicLevelViewport::GetLevelViewport

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 644 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedPtr<SLevelViewport> SCinematicLevelViewport::GetLevelViewport() const
```

AST · строки 644–647

```
646 Возвращает ViewportWidget
```

<a id="sym-507374"></a>

## SCinematicLevelViewport::GetVisibleWidgetIndex

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 649 · function

```
int32 SCinematicLevelViewport::GetVisibleWidgetIndex() const
```

AST · строки 649–652

```
651 Возвращает CurrentToolkit.IsValid() ? 0 : 1
```

<a id="sym-507375"></a>

## SCinematicLevelViewport::GetControlsVisibility

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 654 · function

```
EVisibility SCinematicLevelViewport::GetControlsVisibility() const
```

AST · строки 654–657

```
656 Возвращает CurrentToolkit.IsValid() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-507376"></a>

## SCinematicLevelViewport::GetMinTime

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 659 · function

```
TOptional<double> SCinematicLevelViewport::GetMinTime() const
```

AST · строки 659–671

```
661 Объявляет — ISequencer* Sequencer = GetSequencer();
662 Если (Sequencer)
664   Объявляет — FFrameRate PlayRate = Sequencer->GetLocalTime().Rate;
665   Объявляет — UMovieScene* MovieScene = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene();
666   Объявляет — double TimeInSeconds = MovieScene->GetEditorData().WorkStart;
668   Возвращает (TimeInSeconds*PlayRate).GetFrame().Value
670 Возвращает TOptional<double>()
```

<a id="sym-507377"></a>

## SCinematicLevelViewport::GetMaxTime

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 673 · function

```
TOptional<double> SCinematicLevelViewport::GetMaxTime() const
```

AST · строки 673–685

```
675 Объявляет — ISequencer* Sequencer = GetSequencer();
676 Если (Sequencer)
678   Объявляет — FFrameRate PlayRate = Sequencer->GetLocalTime().Rate;
679   Объявляет — UMovieScene* MovieScene = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene();
680   Объявляет — double TimeInSeconds = MovieScene->GetEditorData().WorkEnd;
682   Возвращает (TimeInSeconds*PlayRate).GetFrame().Value
684 Возвращает TOptional<double>()
```

<a id="sym-507378"></a>

## SCinematicLevelViewport::OnTimeCommitted

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 687 · function

```
void SCinematicLevelViewport::OnTimeCommitted(double Value,ETextCommit::Type)
```

Передаёт управление SetTime с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 687–690

```
689 Вызывает SetTime(Value)
```

<a id="sym-507379"></a>

## SCinematicLevelViewport::SetTime

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 692 · function

```
void SCinematicLevelViewport::SetTime(double Value)
```

AST · строки 692–703

```
695 Записывает в Value значение FMath::Clamp(Value, GetMinTime().GetValue(), GetMaxTime().GetValue())
697 Объявляет — ISequencer* Sequencer = GetSequencer();
698 Если (Sequencer)
700   Объявляет — FFrameRate SequencerPlayRate = Sequencer->GetLocalTime().Rate;
701   Вызывает Sequencer->SetLocalTime(FFrameTime::FromDecimal(Value))
```

<a id="sym-507380"></a>

## SCinematicLevelViewport::GetTime

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 705 · function

```
double SCinematicLevelViewport::GetTime() const
```

AST · строки 705–713

```
707 Объявляет — ISequencer* Sequencer = GetSequencer();
708 Если (Sequencer)
710   Возвращает Sequencer->GetLocalTime().Time.GetFrame().Value
712 Возвращает 0
```

<a id="sym-507381"></a>

## SCinematicLevelViewport::GetPlayTimeMinDesiredWidth

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 715 · function

```
float SCinematicLevelViewport::GetPlayTimeMinDesiredWidth() const
```

AST · строки 715–754

```
717 Объявляет — ISequencer* Sequencer = GetSequencer();
718 Если (Sequencer)
720   Объявляет — TRange<double> ViewRange = Sequencer->GetViewRange();
722   Объявляет — FString LowerBoundStr = Sequencer->GetNumericTypeInterface()->ToString(ViewRange.GetLowerBoundValue());
723   Объявляет — FString UpperBoundStr = Sequencer->GetNumericTypeInterface()->ToString(ViewRange.GetUpperBoundValue());
726   Если (!LowerBoundStr.Contains(TEXT("*")))
728     Обновляет LowerBoundStr операцией += с TEXT("*")
730   Если (!LowerBoundStr.Contains(TEXT("-")))
732     Обновляет LowerBoundStr операцией += с TEXT("-")
734   Если (!UpperBoundStr.Contains(TEXT("*")))
736     Обновляет UpperBoundStr операцией += с TEXT("*")
738   Если (!UpperBoundStr.Contains(TEXT("-")))
740     Обновляет UpperBoundStr операцией += с TEXT("-")
743   Объявляет — const FSlateFontInfo PlayTimeFont = FAppStyle::GetFontStyle("Sequencer.FixedFont");
745   Объявляет — const TSharedRef< FSlateFontMeasure > FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
747   Объявляет — FVector2D LowerTextSize = FontMeasureService->Measure(LowerBoundStr, PlayTimeFont);
748   Объявляет — FVector2D UpperTextSize = FontMeasureService->Measure(UpperBoundStr, PlayTimeFont);
750   Возвращает FMath::Max(LowerTextSize.X, UpperTextSize.X)
753 Возвращает 0.f
```

<a id="sym-507382"></a>

## SCinematicLevelViewport::CacheDesiredViewportSize

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 756 · function

```
void SCinematicLevelViewport::CacheDesiredViewportSize(const FGeometry & AllottedGeometry)
```

AST · строки 756–770

```
758 Объявляет — FVector2D AllowableSpace = AllottedGeometry.GetLocalSize();
759 Обновляет AllowableSpace.Y операцией -= с ViewportControls->GetDesiredSize().Y
761 Если (ViewportClient->IsAspectRatioConstrained() && ViewportClient->AspectRatio > 0)
763   Объявляет — const double MinSize = FMath::Min(AllowableSpace.X / (double)ViewportClient->AspectRatio, AllowableSpace.Y);
764   Записывает в DesiredViewportSize значение FVector2D((double)ViewportClient->AspectRatio * MinSize, MinSize)
766 Иначе
768   Записывает в DesiredViewportSize значение AllowableSpace
```

<a id="sym-507383"></a>

## SCinematicLevelViewport::GetDesiredViewportWidth

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 772 · function

```
FOptionalSize SCinematicLevelViewport::GetDesiredViewportWidth() const
```

AST · строки 772–775

```
774 Возвращает DesiredViewportSize.X
```

<a id="sym-507384"></a>

## SCinematicLevelViewport::GetDesiredViewportHeight

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 777 · function

```
FOptionalSize SCinematicLevelViewport::GetDesiredViewportHeight() const
```

AST · строки 777–780

```
779 Возвращает DesiredViewportSize.Y
```

<a id="sym-507385"></a>

## SCinematicLevelViewport::OnKeyDown

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 782 · function

```
FReply SCinematicLevelViewport::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 782–808

```
786 Если (InKeyEvent.GetKey() == EKeys::Up || InKeyEvent.GetKey() == EKeys::Down || InKeyEvent.GetKey() == EKeys::Left || InKeyEvent.GetKey() == EKeys::Right || InKeyEvent.GetKey() == EKeys::PageUp || InKeyEvent.GetKey() == EKeys::PageDown)
793   Возвращает FReply::Unhandled()
796 Если (CommandList->ProcessCommandBindings(InKeyEvent))
798   Возвращает FReply::Handled()
801 Объявляет — ISequencer* Sequencer = GetSequencer();
802 Если (Sequencer && Sequencer->GetCommandBindings()->ProcessCommandBindings(InKeyEvent))
804   Возвращает FReply::Handled()
807 Возвращает FReply::Unhandled()
```

<a id="sym-507386"></a>

## SCinematicLevelViewport::Setup

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 810 · function

```
void SCinematicLevelViewport::Setup(FLevelSequenceEditorToolkit & NewToolkit)
```

AST · строки 810–837

```
812 Записывает в CurrentToolkit значение StaticCastSharedRef<FLevelSequenceEditorToolkit>(NewToolkit.AsShared())
814 Вызывает NewToolkit.OnClosed().AddSP(this, &SCinematicLevelViewport::OnEditorClosed)
816 Объявляет — ISequencer* Sequencer = GetSequencer();
817 Если (Sequencer)
819   Записывает в TypeInterfaceProxy->Impl значение Sequencer->GetNumericTypeInterface()
821   Если (TransportRange.IsValid())
823     Вызывает TransportRange->SetSequencer(Sequencer->AsShared())
826   Если (TransportControlsContainer.IsValid())
828     Вызывает TransportControlsContainer->SetContent(Sequencer->MakeTransportControls(true))
831   Если (TimeRangeContainer.IsValid())
833     Объявляет — const bool bShowWorkingRange = false, bShowViewRange = true, bShowPlaybackRange = true;
834     Вызывает TimeRangeContainer->SetContent(Sequencer->MakeTimeRange(DecoratedTransportControls.ToSharedRef(), bShowWorkingRange, bShowViewRange, bShowPlaybackRange))
```

<a id="sym-507387"></a>

## SCinematicLevelViewport::CleanUp

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 839 · function

```
void SCinematicLevelViewport::CleanUp()
```

AST · строки 839–845

```
841 Вызывает TransportControlsContainer->SetContent(SNullWidget::NullWidget)
842 Вызывает TimeRangeContainer->SetContent(SNullWidget::NullWidget)
844 Вызывает CurrentToolkit.Reset()
```

<a id="sym-507388"></a>

## SCinematicLevelViewport::OnEditorOpened

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 847 · function

```
void SCinematicLevelViewport::OnEditorOpened(FLevelSequenceEditorToolkit & Toolkit)
```

Передаёт управление Setup с аргументами Toolkit. Сам вызов записан как отдельная инструкция.

AST · строки 847–850

```
849 Вызывает Setup(Toolkit)
```

<a id="sym-507389"></a>

## SCinematicLevelViewport::OnEditorClosed

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 852 · function

```
void SCinematicLevelViewport::OnEditorClosed()
```

AST · строки 852–866

```
854 Вызывает CleanUp()
856 Объявляет — FLevelSequenceEditorToolkit* NewToolkit = nullptr;
857 Вызывает FLevelSequenceEditorToolkit::IterateOpenToolkits([&](FLevelSequenceEditorToolkit& Toolkit){ NewToolkit = &Toolkit; return false; })
862 Если (NewToolkit)
864   Вызывает Setup(*NewToolkit)
```

<a id="sym-507390"></a>

## SCinematicLevelViewport::OnEditorClosed::__anona82b51700f02

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 857 · function

```
SCinematicLevelViewport::OnEditorClosed::__anona82b51700f02(FLevelSequenceEditorToolkit& Toolkit)
```

Лямбда AST · строки 857–860

```
857 Захват лямбды — [&]
858 Записывает в NewToolkit значение &Toolkit
859 Возвращает false
```

<a id="sym-507391"></a>

## SCinematicLevelViewport::GetSequencer

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 868 · function

```
ISequencer * SCinematicLevelViewport::GetSequencer() const
```

AST · строки 868–877

```
870 Объявляет — TSharedPtr<FLevelSequenceEditorToolkit> Toolkit = CurrentToolkit.Pin();
871 Если (Toolkit.IsValid())
873   Возвращает Toolkit->GetSequencer().Get()
876 Возвращает nullptr
```

<a id="sym-507392"></a>

## SCinematicLevelViewport::Tick

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.cpp, строка 879 · function

```
void SCinematicLevelViewport::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 879–981

```
881 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
883 Объявляет — ISequencer* Sequencer = GetSequencer();
884 Если (!Sequencer)
886   Завершает вызов без значения
889 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
890 Если (!Sequence)
892   Завершает вызов без значения
896 Объявляет — UMovieSceneCinematicShotTrack* CinematicShotTrack = Cast<UMovieSceneCinematicShotTrack>(Sequence->GetMovieScene()->FindTrack(UMovieSceneCinematicShotTrack::StaticClass()));
898 Объявляет — const FFrameRate OuterResolution = Sequencer->GetFocusedTickResolution();
899 Объявляет — const FFrameRate OuterPlayRate = Sequencer->GetFocusedDisplayRate();
901 Объявляет — const FFrameTime OuterTime = Sequencer->GetLocalTime().ConvertTo(OuterResolution);
902 Записывает в UIData.OuterResolution значение OuterResolution
903 Записывает в UIData.OuterPlayRate значение OuterPlayRate
905 Объявляет — UMovieSceneCinematicShotSection* CinematicShotSection = nullptr;
906 Если (CinematicShotTrack)
908   Перебор — for (UMovieSceneSection* Section : CinematicShotTrack->GetAllSections())
910     Если (Section->GetRange().Contains(OuterTime.FrameNumber))
912       Записывает в CinematicShotSection значение CastChecked<UMovieSceneCinematicShotSection>(Section)
917 Объявляет — FText TimeFormat = LOCTEXT("TimeFormat", "{0}");
919 Объявляет — TSharedPtr<INumericTypeInterface<double>> TimeDisplayFormatInterface = Sequencer->GetNumericTypeInterface();
921 Объявляет — UMovieSceneSequence* SubSequence = CinematicShotSection ? CinematicShotSection->GetSequence() : nullptr;
922 Если (SubSequence)
924   Объявляет — FFrameRate InnerResolution = SubSequence->GetMovieScene()->GetTickResolution();
925   Объявляет — FMovieSceneSequenceTransform OuterToInnerTransform = CinematicShotSection ? CinematicShotSection->OuterToInnerTransform() : FMovieSceneSequenceTransform();
926   Объявляет — const FFrameTime InnerShotPosition = OuterTime * OuterToInnerTransform;
928   Записывает в UIData.LocalPlaybackTime значение FText::Format( TimeFormat, FText::FromString(TimeDisplayFormatInterface->ToString(InnerShotPosition.GetFrame().Value)) )
933   Если (CinematicShotSection)
935     Записывает в UIData.ShotName значение FText::FromString(CinematicShotSection->GetShotDisplayName())
938 Иначе
940   Объявляет — const FFrameTime DisplayTime = Sequencer->GetLocalTime().Time;
942   Записывает в UIData.LocalPlaybackTime значение FText::Format( TimeFormat, FText::FromString(TimeDisplayFormatInterface->ToString(DisplayTime.GetFrame().Value)) )
947   Записывает в UIData.ShotName значение Sequence->GetDisplayName()
950 Объявляет — const FMovieSceneEditorData& EditorData = Sequence->GetMovieScene()->GetEditorData();
952 Объявляет — FQualifiedFrameTime RootStartTime(EditorData.WorkStart * OuterPlayRate, OuterPlayRate);
953 Записывает в UIData.RootStartText значение FText::Format( TimeFormat, FText::FromString(TimeDisplayFormatInterface->ToString(RootStartTime.Time.GetFrame().Value)) )
958 Объявляет — FQualifiedFrameTime RootEndTime(EditorData.WorkEnd * OuterPlayRate, OuterPlayRate);
959 Записывает в UIData.RootEndText значение FText::Format( TimeFormat, FText::FromString(TimeDisplayFormatInterface->ToString(RootEndTime.Time.GetFrame().Value)) )
964 Записывает в UIData.CameraName значение FText::GetEmpty()
966 Объявляет — UCameraComponent* CameraComponent = ViewportClient->GetCameraComponentForView();
967 Если (CameraComponent)
969   Объявляет — AActor* OuterActor = Cast<AActor>(CameraComponent->GetOuter());
970   Если (OuterActor != nullptr)
972     Записывает в UIData.CameraName значение FText::FromString(OuterActor->GetActorLabel())
975   Записывает в UIData.Filmback значение CameraComponent->GetFilmbackText()
977 Иначе
979   Записывает в UIData.Filmback значение FText()
```

<a id="sym-507393"></a>

## FCinematicViewportClient::FCinematicViewportClient

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.h, строка 31 · prototype

```
FCinematicViewportClient::FCinematicViewportClient()
```

[Разбор связанной реализации](symbols-0508.md#sym-507342)

<a id="sym-507394"></a>

## FCinematicViewportClient::SetViewportWidget

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.h, строка 33 · function

```
void FCinematicViewportClient::SetViewportWidget(const TSharedPtr<SEditorViewport> & InViewportWidget)
```

Выполняет присваивание EditorViewportWidget из InViewportWidget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 33–33

```
33 Записывает в EditorViewportWidget значение InViewportWidget
```

<a id="sym-507395"></a>

## SCinematicLevelViewport::SLATE_BEGIN_ARGS

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.h, строка 66 · function

```
SCinematicLevelViewport::SLATE_BEGIN_ARGS(SCinematicLevelViewport)
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-507396"></a>

## SCinematicLevelViewport::SLATE_ARGUMENT

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.h, строка 69 · function

```
SCinematicLevelViewport::SLATE_ARGUMENT(FName,LayoutName)
```

Границы Ctags · строки 69–81

```
81 Возвращает ViewportClient
```

<a id="sym-507397"></a>

## SCinematicLevelViewport::GetLevelViewport

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.h, строка 83 · prototype

```
TSharedPtr<SLevelViewport> SCinematicLevelViewport::GetLevelViewport() const
```

Реализация для этой записи пока не установлена.

<a id="sym-507398"></a>

## SCinematicLevelViewport::Construct

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.h, строка 86 · prototype

```
void SCinematicLevelViewport::Construct(const FArguments & InArgs)
```

Комментарий исходника

```
Construct this widget
```

<a id="sym-507399"></a>

## SCinematicLevelViewport::Tick

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.h, строка 88 · prototype

```
void SCinematicLevelViewport::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0508.md#sym-507392)

<a id="sym-507400"></a>

## SCinematicLevelViewport::OnKeyDown

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.h, строка 89 · prototype

```
FReply SCinematicLevelViewport::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0508.md#sym-507385)

<a id="sym-507401"></a>

## SCinematicLevelViewport::SupportsKeyboardFocus

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.h, строка 90 · function

```
bool SCinematicLevelViewport::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 90–90

```
90 Возвращает true
```

<a id="sym-507402"></a>

## SCinematicLevelViewport::GetOverlayWidget

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.h, строка 92 · function

```
const TSharedPtr<SFilmOverlay> & SCinematicLevelViewport::GetOverlayWidget()
```

Границы Ctags · строки 92–95

```
94 Возвращает OverlayWidget
```

<a id="sym-507403"></a>

## SCinematicLevelViewport::GetCommandList

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.h, строка 97 · function

```
TSharedPtr<FUICommandList> SCinematicLevelViewport::GetCommandList()
```

AST · строки 97–97

```
97 Возвращает CommandList
```

<a id="sym-507404"></a>

## SCinematicLevelViewport::Setup

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.h, строка 101 · prototype

```
void SCinematicLevelViewport::Setup(FLevelSequenceEditorToolkit & NewToolkit)
```

[Разбор связанной реализации](symbols-0508.md#sym-507386)

Комментарий исходника

```
Set up this viewport to operate on the specified toolkit
```

<a id="sym-507405"></a>

## SCinematicLevelViewport::CleanUp

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.h, строка 104 · prototype

```
void SCinematicLevelViewport::CleanUp()
```

[Разбор связанной реализации](symbols-0508.md#sym-507387)

Комментарий исходника

```
Clean up this viewport after its toolkit has been closed
```

<a id="sym-507406"></a>

## SCinematicLevelViewport::OnEditorOpened

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.h, строка 107 · prototype

```
void SCinematicLevelViewport::OnEditorOpened(FLevelSequenceEditorToolkit & Toolkit)
```

[Разбор связанной реализации](symbols-0508.md#sym-507388)

Комментарий исходника

```
Called when a level sequence editor toolkit has been opened
```

<a id="sym-507407"></a>

## SCinematicLevelViewport::OnEditorClosed

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.h, строка 110 · prototype

```
void SCinematicLevelViewport::OnEditorClosed()
```

[Разбор связанной реализации](symbols-0508.md#sym-507389)

Комментарий исходника

```
Called when the level sequence editor toolkit we were observing has been closed
```

<a id="sym-507408"></a>

## SCinematicLevelViewport::GetSequencer

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.h, строка 115 · prototype

```
ISequencer * SCinematicLevelViewport::GetSequencer() const
```

[Разбор связанной реализации](symbols-0508.md#sym-507391)

Комментарий исходника

```
Get the sequencer ptr from our current toolkit, if set
```

<a id="sym-507409"></a>

## SCinematicLevelViewport::CacheDesiredViewportSize

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.h, строка 120 · prototype

```
void SCinematicLevelViewport::CacheDesiredViewportSize(const FGeometry & AllottedGeometry)
```

[Разбор связанной реализации](symbols-0508.md#sym-507382)

Комментарий исходника

```
Cache the desired viewport size based on the filled, allotted geometry
```

<a id="sym-507410"></a>

## SCinematicLevelViewport::GetDesiredViewportWidth

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.h, строка 123 · prototype

```
FOptionalSize SCinematicLevelViewport::GetDesiredViewportWidth() const
```

[Разбор связанной реализации](symbols-0508.md#sym-507383)

Комментарий исходника

```
Get the desired width and height of the viewport
```

<a id="sym-507411"></a>

## SCinematicLevelViewport::GetDesiredViewportHeight

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.h, строка 124 · prototype

```
FOptionalSize SCinematicLevelViewport::GetDesiredViewportHeight() const
```

[Разбор связанной реализации](symbols-0508.md#sym-507384)

<a id="sym-507412"></a>

## SCinematicLevelViewport::GetVisibleWidgetIndex

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.h, строка 126 · prototype

```
int32 SCinematicLevelViewport::GetVisibleWidgetIndex() const
```

[Разбор связанной реализации](symbols-0508.md#sym-507374)

<a id="sym-507413"></a>

## SCinematicLevelViewport::GetControlsVisibility

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.h, строка 127 · prototype

```
EVisibility SCinematicLevelViewport::GetControlsVisibility() const
```

[Разбор связанной реализации](symbols-0508.md#sym-507375)

<a id="sym-507414"></a>

## SCinematicLevelViewport::GetMinTime

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.h, строка 131 · prototype

```
TOptional<double> SCinematicLevelViewport::GetMinTime() const
```

[Разбор связанной реализации](symbols-0508.md#sym-507376)

<a id="sym-507415"></a>

## SCinematicLevelViewport::GetMaxTime

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.h, строка 133 · prototype

```
TOptional<double> SCinematicLevelViewport::GetMaxTime() const
```

[Разбор связанной реализации](symbols-0508.md#sym-507377)

<a id="sym-507416"></a>

## SCinematicLevelViewport::OnTimeCommitted

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.h, строка 135 · prototype

```
void SCinematicLevelViewport::OnTimeCommitted(double Value,ETextCommit::Type)
```

[Разбор связанной реализации](symbols-0508.md#sym-507378)

<a id="sym-507417"></a>

## SCinematicLevelViewport::SetTime

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.h, строка 137 · prototype

```
void SCinematicLevelViewport::SetTime(double Value)
```

[Разбор связанной реализации](symbols-0508.md#sym-507379)

<a id="sym-507418"></a>

## SCinematicLevelViewport::GetTime

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.h, строка 139 · prototype

```
double SCinematicLevelViewport::GetTime() const
```

[Разбор связанной реализации](symbols-0508.md#sym-507380)

<a id="sym-507419"></a>

## SCinematicLevelViewport::GetPlayTimeMinDesiredWidth

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicLevelViewport.h, строка 141 · prototype

```
float SCinematicLevelViewport::GetPlayTimeMinDesiredWidth() const
```

[Разбор связанной реализации](symbols-0508.md#sym-507381)

<a id="sym-507420"></a>

## SCinematicTransportRange::Construct

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicTransportRange.cpp, строка 18 · function

```
void SCinematicTransportRange::Construct(const FArguments & InArgs)
```

Выполняет присваивание bDraggingTime из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 18–21

```
20 Записывает в bDraggingTime значение false
```

<a id="sym-507421"></a>

## SCinematicTransportRange::SetSequencer

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicTransportRange.cpp, строка 23 · function

```
void SCinematicTransportRange::SetSequencer(TWeakPtr<ISequencer> InSequencer)
```

Выполняет присваивание WeakSequencer из InSequencer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 23–26

```
25 Записывает в WeakSequencer значение InSequencer
```

<a id="sym-507422"></a>

## SCinematicTransportRange::GetSequencer

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicTransportRange.cpp, строка 28 · function

```
ISequencer * SCinematicTransportRange::GetSequencer() const
```

AST · строки 28–31

```
30 Возвращает WeakSequencer.Pin().Get()
```

<a id="sym-507423"></a>

## SCinematicTransportRange::ComputeDesiredSize

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicTransportRange.cpp, строка 33 · function

```
FVector2D SCinematicTransportRange::ComputeDesiredSize(float) const
```

AST · строки 33–38

```
35 Объявляет — static const float MarkerHeight = 6.f;
36 Объявляет — static const float TrackHeight = 8.f;
37 Возвращает FVector2D(100.f, MarkerHeight + TrackHeight)
```

<a id="sym-507424"></a>

## SCinematicTransportRange::OnMouseButtonDown

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicTransportRange.cpp, строка 40 · function

```
FReply SCinematicTransportRange::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 40–52

```
42 Записывает в bDraggingTime значение true
43 Вызывает SetTime(MyGeometry, MouseEvent)
45 Объявляет — ISequencer* Sequencer = GetSequencer();
46 Если (Sequencer)
48   Вызывает Sequencer->SetPlaybackStatus(EMovieScenePlayerStatus::Scrubbing)
51 Возвращает FReply::Handled().CaptureMouse(AsShared()).PreventThrottling()
```

<a id="sym-507425"></a>

## SCinematicTransportRange::OnMouseMove

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicTransportRange.cpp, строка 54 · function

```
FReply SCinematicTransportRange::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 54–62

```
56 Если (bDraggingTime)
58   Вызывает SetTime(MyGeometry, MouseEvent)
61 Возвращает FReply::Handled()
```

<a id="sym-507426"></a>

## SCinematicTransportRange::OnMouseButtonUp

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicTransportRange.cpp, строка 64 · function

```
FReply SCinematicTransportRange::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 64–75

```
66 Записывает в bDraggingTime значение false
68 Объявляет — ISequencer* Sequencer = GetSequencer();
69 Если (Sequencer)
71   Вызывает Sequencer->SetPlaybackStatus(EMovieScenePlayerStatus::Stepping)
74 Возвращает FReply::Handled().ReleaseMouseCapture()
```

<a id="sym-507427"></a>

## SCinematicTransportRange::SetTime

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicTransportRange.cpp, строка 77 · function

```
void SCinematicTransportRange::SetTime(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 77–151

```
79 Объявляет — ISequencer* Sequencer = GetSequencer();
80 Если (Sequencer)
82   Объявляет — float Lerp = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition()).X / MyGeometry.GetLocalSize().X;
83   Записывает в Lerp значение FMath::Clamp(Lerp, 0.f, 1.f)
85   Объявляет — FMovieSceneEditorData& EditorData = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene()->GetEditorData();
86   Объявляет — double NewTimeSeconds = EditorData.ViewStart + (EditorData.ViewEnd - EditorData.ViewStart) * Lerp;
88   Объявляет — FFrameRate TickResolution = Sequencer->GetFocusedTickResolution();
89   Объявляет — FFrameTime ScrubTime = NewTimeSeconds * TickResolution;
92   Объявляет — TRange<FFrameNumber> PlayheadScrubbingRange = Sequencer->GetSequencerSettings()->GetPlayheadScrubbingRange(WeakSequencer);
93   Если (!PlayheadScrubbingRange.IsEmpty())
95     Записывает в ScrubTime значение UE::MovieScene::ClampToDiscreteRange(ScrubTime, PlayheadScrubbingRange)
98   Объявляет — ENearestKeyOption NearestKeyOption = ENearestKeyOption::NKO_None;
100   Объявляет — TRange<double> ViewRange = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene()->GetEditorData().GetViewRange();
102   Объявляет — TRange<FFrameNumber> VisibleFrameRange( (ViewRange.GetLowerBoundValue() * TickResolution).FloorToFrame(), (ViewRange.GetUpperBoundValue() * TickResolution).CeilToFrame() );
107   Объявляет — TArrayView<const FFrameNumber> Keys = ActiveKeyCollection.IsValid() ? ActiveKeyCollection->GetKeysInRange(VisibleFrameRange, EFindKeyType::FKT_All) : TArrayView<const FFrameNumber>();
109   Если (Keys.Num() > 0)
111     Если (Sequencer->GetSequencerSettings()->GetSnapPlayTimeToKeys() && (Sequencer->GetSequencerSettings()->GetIsSnapEnabled() || FSlateApplication::Get().GetModifierKeys().IsShiftDown()))
113       Вызывает EnumAddFlags(NearestKeyOption, ENearestKeyOption::NKO_SearchKeys)
116     Если (Sequencer->GetSequencerSettings()->GetSnapPlayTimeToSections() && (Sequencer->GetSequencerSettings()->GetIsSnapEnabled() || FSlateApplication::Get().GetModifierKeys().IsShiftDown()))
118       Вызывает EnumAddFlags(NearestKeyOption, ENearestKeyOption::NKO_SearchSections)
122   Объявляет — TArray<FMovieSceneMarkedFrame> MarkedFrames = Sequencer->GetMarkedFrames();
124   Если (MarkedFrames.Num() > 0)
126     Если (Sequencer->GetSequencerSettings()->GetSnapPlayTimeToMarkers() && (Sequencer->GetSequencerSettings()->GetIsSnapEnabled() || FSlateApplication::Get().GetModifierKeys().IsShiftDown()))
128       Вызывает EnumAddFlags(NearestKeyOption, ENearestKeyOption::NKO_SearchMarkers)
132   Если (NearestKeyOption != ENearestKeyOption::NKO_None)
134     Объявляет — FFrameTime NearestKey = Sequencer->OnGetNearestKey(ScrubTime, NearestKeyOption);
136     Объявляет — FTimeToPixel TimeToPixelConverter(MyGeometry, ViewRange, Sequencer->GetFocusedTickResolution());
138     Объявляет — const float ScrubPixel = TimeToPixelConverter.FrameToPixel(ScrubTime);
139     Объявляет — const float NearestKeyPixel = TimeToPixelConverter.FrameToPixel(NearestKey);
141     Объявляет — static float MouseTolerance = 20.f;
143     Если (FMath::IsNearlyEqual(ScrubPixel, NearestKeyPixel, MouseTolerance))
145       Записывает в ScrubTime значение NearestKey
149   Вызывает Sequencer->SetLocalTime(ScrubTime, ESnapTimeMode::STM_None)
```

<a id="sym-507428"></a>

## SCinematicTransportRange::OnMouseCaptureLost

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicTransportRange.cpp, строка 153 · function

```
void SCinematicTransportRange::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

Выполняет присваивание bDraggingTime из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 153–156

```
155 Записывает в bDraggingTime значение false
```

<a id="sym-507429"></a>

## SCinematicTransportRange::Tick

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicTransportRange.cpp, строка 158 · function

```
void SCinematicTransportRange::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 158–173

```
160 Объявляет — using namespace UE::Sequencer;
162 Объявляет — ISequencer* Sequencer = GetSequencer();
163 Если (Sequencer)
165   Объявляет — TRange<double> ViewRange = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene()->GetEditorData().GetViewRange();
168   Объявляет — FTimeToPixel TimeToPixelConverter(AllottedGeometry, ViewRange, Sequencer->GetFocusedTickResolution());
169   Объявляет — const float DuplicateThreshold = (TimeToPixelConverter.PixelToSeconds(3.f) - TimeToPixelConverter.PixelToSeconds(0.f));
171   Вызывает Sequencer->GetKeysFromSelection(ActiveKeyCollection, FMath::Max(DuplicateThreshold, SMALL_NUMBER))
```

<a id="sym-507430"></a>

## SCinematicTransportRange::DrawKeys

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicTransportRange.cpp, строка 175 · function

```
void SCinematicTransportRange::DrawKeys(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId,bool bParentEnabled,const TArrayView<const FFrameNumber> & Keys,const TArrayView<const FLinearColor> & KeyColors,bool & bOutPlayMarkerOnKey) const
```

AST · строки 175–228

```
177 Объявляет — ISequencer* Sequencer = GetSequencer();
178 Если (!Sequencer)
180   Завершает вызов без значения
183 Объявляет — const ESlateDrawEffect DrawEffects = bParentEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
185 Объявляет — static const float TrackOffsetY = 6.f;
186 Объявляет — const float TrackHeight = AllottedGeometry.GetLocalSize().Y - TrackOffsetY;
188 Объявляет — FFrameRate TickResolution = Sequencer->GetFocusedTickResolution();
189 Объявляет — TRange<double> ViewRange = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene()->GetEditorData().GetViewRange();
190 Объявляет — TRange<FFrameNumber> PlaybackRange = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene()->GetPlaybackRange();
192 Объявляет — const FFrameTime FramesPerPixel = (ViewRange.Size<double>() / AllottedGeometry.GetLocalSize().X) * TickResolution;
193 Объявляет — const float FullRange = ViewRange.Size<float>();
195 Объявляет — static const float BrushWidth = 7.f;
196 Объявляет — static const float BrushHeight = 7.f;
198 Объявляет — const float BrushOffsetY = TrackOffsetY + TrackHeight * .5f - BrushHeight * .5f;
199 Объявляет — const FSlateBrush* KeyBrush = FLevelSequenceEditorStyle::Get()->GetBrush("LevelSequenceEditor.CinematicViewportTransportRangeKey");
200 Объявляет — const FQualifiedFrameTime CurrentTime = Sequencer->GetLocalTime();
202 Объявляет — FLinearColor KeyColor = KeyColors.Num() ? KeyColors[0] : FAppStyle::GetSlateColor("SelectionColor").GetColor(FWidgetStyle());
204 Объявляет — int32 KeyIndex = 0;
205 Перебор — for (const FFrameNumber Time : Keys)
207   Если (FMath::Abs(CurrentTime.Time - Time) < FramesPerPixel/2)
209     Записывает в bOutPlayMarkerOnKey значение true
212   Объявляет — float Lerp = (Time/TickResolution - ViewRange.GetLowerBoundValue()) / FullRange;
214   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId+2, AllottedGeometry.ToPaintGeometry( FVector2D(BrushWidth, BrushHeight), FSlateLayoutTransform(FVector2D(AllottedGeometry.GetLocalSize().X*Lerp - BrushWidth*.5f, BrushOffsetY)) ), KeyBrush, DrawEffects, KeyIndex < KeyColors.Num() ? KeyColors[KeyIndex] : KeyColor )
226   Операция — ++KeyIndex
```

<a id="sym-507431"></a>

## SCinematicTransportRange::OnPaint

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicTransportRange.cpp, строка 230 · function

```
int32 SCinematicTransportRange::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 230–416

```
232 Объявляет — using namespace UE::Sequencer;
234 Объявляет — ISequencer* Sequencer = GetSequencer();
236 Объявляет — const ESlateDrawEffect DrawEffects = bParentEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
237 Если (!Sequencer)
239   Возвращает LayerId
242 Объявляет — static const float TrackOffsetY = 6.f;
243 Объявляет — const float TrackHeight = AllottedGeometry.GetLocalSize().Y - TrackOffsetY;
245 Объявляет — FFrameRate TickResolution = Sequencer->GetFocusedTickResolution();
246 Объявляет — TRange<double> ViewRange = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene()->GetEditorData().GetViewRange();
247 Объявляет — TRange<FFrameNumber> PlaybackRange = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene()->GetPlaybackRange();
250 Объявляет — FTimeToPixel TimeToPixelConverter(AllottedGeometry, ViewRange, TickResolution);
251 Объявляет — const float DuplicateThreshold = (TimeToPixelConverter.PixelToSeconds(3.f) - TimeToPixelConverter.PixelToSeconds(0.f));
253 Объявляет — const FFrameTime FramesPerPixel = (ViewRange.Size<double>() / AllottedGeometry.GetLocalSize().X) * TickResolution;
255 Объявляет — FColor DarkGray(40, 40, 40);
256 Объявляет — FColor MidGray(80, 80, 80);
257 Объявляет — FColor LightGray(200, 200, 200);
260 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry( FVector2D(AllottedGeometry.GetLocalSize().X, TrackHeight), FSlateLayoutTransform(FVector2f(0.f, TrackOffsetY))), FAppStyle::GetBrush("WhiteBrush"), DrawEffects, FLinearColor(DarkGray) )
269 Объявляет — const float FullRange = ViewRange.Size<float>();
271 Объявляет — const float PlaybackStartLerp = (PlaybackRange.GetLowerBoundValue()/TickResolution - ViewRange.GetLowerBoundValue()) / FullRange;
272 Объявляет — const float PlaybackEndLerp = (PlaybackRange.GetUpperBoundValue()/TickResolution - ViewRange.GetLowerBoundValue()) / FullRange;
275 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry( FVector2f(AllottedGeometry.GetLocalSize().X*(PlaybackEndLerp - PlaybackStartLerp), TrackHeight), FSlateLayoutTransform(FVector2f(AllottedGeometry.GetLocalSize().X*PlaybackStartLerp, TrackOffsetY))), FAppStyle::GetBrush("WhiteBrush"), DrawEffects, FLinearColor(MidGray) )
284 Объявляет — const FQualifiedFrameTime CurrentTime = Sequencer->GetLocalTime();
285 Объявляет — const float ProgressLerp = (CurrentTime.AsSeconds() - ViewRange.GetLowerBoundValue()) / FullRange;
288 Если (ProgressLerp > PlaybackStartLerp)
290   Объявляет — const float ClampedProgressLerp = FMath::Clamp(ProgressLerp, PlaybackStartLerp, PlaybackEndLerp);
291   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry( FVector2f(AllottedGeometry.GetLocalSize().X * (ClampedProgressLerp - PlaybackStartLerp), TrackHeight) , FSlateLayoutTransform(FVector2f(AllottedGeometry.GetLocalSize().X*PlaybackStartLerp, TrackOffsetY))), FAppStyle::GetBrush("WhiteBrush"), DrawEffects, FLinearColor(LightGray) )
301 Объявляет — bool bPlayMarkerOnKey = false;
303 Объявляет — const FLinearColor KeyframeColor = FAppStyle::GetSlateColor("SelectionColor").GetColor(FWidgetStyle());
306 Если (ActiveKeyCollection.IsValid())
308   Объявляет — TRange<FFrameNumber> VisibleFrameRange( (ViewRange.GetLowerBoundValue() * TickResolution).FloorToFrame(), (ViewRange.GetUpperBoundValue() * TickResolution).CeilToFrame() );
313   Объявляет — TArrayView<const FFrameNumber> Keys = ActiveKeyCollection->GetKeysInRange(VisibleFrameRange, EFindKeyType::FKT_All);
315   Вызывает DrawKeys(AllottedGeometry, OutDrawElements, LayerId, bParentEnabled, Keys, TArrayView<FLinearColor>(), bPlayMarkerOnKey)
319 Объявляет — const FLinearColor DefaultMarkedFrameColor = Sequencer->GetSequencerSettings()->GetMarkedFrameColor();
320 Объявляет — TArray<FMovieSceneMarkedFrame> MarkedFrames = Sequencer->GetMarkedFrames();
321 Если (MarkedFrames.Num())
323   Объявляет — int64 TotalMaxSeconds = static_cast<int64>(TNumericLimits<int32>::Max() / TickResolution.AsDecimal());
325   Объявляет — FFrameNumber ThresholdFrames = (FMath::Max(DuplicateThreshold, SMALL_NUMBER) * TickResolution).FloorToFrame();
326   Если (ThresholdFrames.Value < -TotalMaxSeconds)
328     Записывает в ThresholdFrames.Value значение TotalMaxSeconds
330   Иначе
330     Если (ThresholdFrames.Value > TotalMaxSeconds)
332       Записывает в ThresholdFrames.Value значение TotalMaxSeconds
335   Объявляет — TArray<FFrameNumber> GroupedTimes;
336   Объявляет — TArray<FLinearColor> KeyColors;
338   Вызывает GroupedTimes.Reset(MarkedFrames.Num())
339   Вызывает KeyColors.Reset(MarkedFrames.Num())
340   Объявляет — int32 Index = 0;
341   Цикл с условием — while ( Index < MarkedFrames.Num() )
343     Объявляет — FFrameNumber PredicateTime = MarkedFrames[Index].FrameNumber;
344     Объявляет — FLinearColor MarkedFrameColor = MarkedFrames[Index].bUseCustomColor ? MarkedFrames[Index].CustomColor : DefaultMarkedFrameColor;
345     Вызывает GroupedTimes.Add(PredicateTime)
346     Вызывает KeyColors.Add(MarkedFrameColor)
347     Записывает в KeyColors[KeyColors.Num()-1].A значение 0.8f
349     Цикл с условием — while (Index < MarkedFrames.Num() && FMath::Abs(MarkedFrames[Index].FrameNumber - PredicateTime) <= ThresholdFrames)
351       Операция — ++Index
354   Вызывает GroupedTimes.Shrink()
355   Вызывает KeyColors.Shrink()
357   Вызывает DrawKeys(AllottedGeometry, OutDrawElements, LayerId, bParentEnabled, GroupedTimes, KeyColors, bPlayMarkerOnKey)
362 Объявляет — static const float BrushWidth = 11.f, BrushHeight = 6.f;
363 Объявляет — const float PositionX = AllottedGeometry.GetLocalSize().X * ProgressLerp;
365 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(FVector2f(BrushWidth, BrushHeight), FSlateLayoutTransform(FVector2f(PositionX - FMath::CeilToFloat(BrushWidth/2), 0.f))), FLevelSequenceEditorStyle::Get()->GetBrush("LevelSequenceEditor.CinematicViewportPlayMarker"), DrawEffects, bPlayMarkerOnKey ? KeyframeColor : LightGray )
374 Если (!bPlayMarkerOnKey)
376   Объявляет — TArray<FVector2D> LinePoints;
377   Вызывает LinePoints.Add(FVector2D(PositionX, BrushHeight))
378   Вызывает LinePoints.Add(FVector2D(PositionX, AllottedGeometry.GetLocalSize().Y))
380   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, DrawEffects, LightGray, false )
394 Объявляет — static const float BrushWidth = 4.f;
396 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId+1, AllottedGeometry.ToPaintGeometry(FVector2f(BrushWidth, TrackHeight), FSlateLayoutTransform(FVector2f(AllottedGeometry.GetLocalSize().X*PlaybackStartLerp, TrackOffsetY))), FLevelSequenceEditorStyle::Get()->GetBrush("LevelSequenceEditor.CinematicViewportRangeStart"), DrawEffects, Sequencer->GetSequencerSettings()->GetPlaybackRangeStartColor().ToFColor(true) )
405 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId+1, AllottedGeometry.ToPaintGeometry(FVector2f(BrushWidth, TrackHeight), FSlateLayoutTransform(FVector2f(AllottedGeometry.GetLocalSize().X*PlaybackEndLerp - BrushWidth, TrackOffsetY))), FLevelSequenceEditorStyle::Get()->GetBrush("LevelSequenceEditor.CinematicViewportRangeEnd"), DrawEffects, Sequencer->GetSequencerSettings()->GetPlaybackRangeEndColor().ToFColor(true) )
415 Возвращает LayerId
```

<a id="sym-507432"></a>

## SCinematicTransportRange::SLATE_BEGIN_ARGS

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicTransportRange.h, строка 18 · function

```
SCinematicTransportRange::SLATE_BEGIN_ARGS(SCinematicTransportRange)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-507433"></a>

## SCinematicTransportRange::SLATE_END_ARGS

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicTransportRange.h, строка 19 · prototype

```
SCinematicTransportRange::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-507434"></a>

## SCinematicTransportRange::SetSequencer

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicTransportRange.h, строка 25 · prototype

```
void SCinematicTransportRange::SetSequencer(TWeakPtr<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0508.md#sym-507421)

Комментарий исходника

```
Assign a new sequencer to this transport
```

<a id="sym-507435"></a>

## SCinematicTransportRange::ComputeDesiredSize

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicTransportRange.h, строка 27 · prototype

```
FVector2D SCinematicTransportRange::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-0508.md#sym-507423)

<a id="sym-507436"></a>

## SCinematicTransportRange::Tick

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicTransportRange.h, строка 28 · prototype

```
void SCinematicTransportRange::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0508.md#sym-507429)

<a id="sym-507437"></a>

## SCinematicTransportRange::OnPaint

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicTransportRange.h, строка 29 · prototype

```
int32 SCinematicTransportRange::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0508.md#sym-507431)

<a id="sym-507438"></a>

## SCinematicTransportRange::OnMouseButtonDown

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicTransportRange.h, строка 30 · prototype

```
FReply SCinematicTransportRange::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0508.md#sym-507424)

<a id="sym-507439"></a>

## SCinematicTransportRange::OnMouseMove

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicTransportRange.h, строка 31 · prototype

```
FReply SCinematicTransportRange::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0508.md#sym-507425)

<a id="sym-507440"></a>

## SCinematicTransportRange::OnMouseButtonUp

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicTransportRange.h, строка 32 · prototype

```
FReply SCinematicTransportRange::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0508.md#sym-507426)

<a id="sym-507441"></a>

## SCinematicTransportRange::OnMouseCaptureLost

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicTransportRange.h, строка 33 · prototype

```
void SCinematicTransportRange::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

[Разбор связанной реализации](symbols-0508.md#sym-507428)

<a id="sym-507442"></a>

## SCinematicTransportRange::SetTime

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicTransportRange.h, строка 37 · prototype

```
void SCinematicTransportRange::SetTime(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0508.md#sym-507427)

<a id="sym-507443"></a>

## SCinematicTransportRange::GetSequencer

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicTransportRange.h, строка 39 · prototype

```
ISequencer * SCinematicTransportRange::GetSequencer() const
```

[Разбор связанной реализации](symbols-0508.md#sym-507422)

<a id="sym-507444"></a>

## SCinematicTransportRange::DrawKeys

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/CinematicViewport/SCinematicTransportRange.h, строка 41 · prototype

```
void SCinematicTransportRange::DrawKeys(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId,bool bParentEnabled,const TArrayView<const FFrameNumber> & Keys,const TArrayView<const FLinearColor> & KeyColors,bool & bOutPlayMarkerOnKey) const
```

[Разбор связанной реализации](symbols-0508.md#sym-507430)

<a id="sym-507445"></a>

## ULevelSequenceFactoryNew::ULevelSequenceFactoryNew

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Factories/LevelSequenceFactoryNew.cpp, строка 16 · function

```
ULevelSequenceFactoryNew::ULevelSequenceFactoryNew(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–22

```
17 Инициализирует — : Super(ObjectInitializer)
19 Записывает в bCreateNew значение true
20 Записывает в bEditAfterNew значение true
21 Записывает в SupportedClass значение ULevelSequence::StaticClass()
```

<a id="sym-507446"></a>

## ULevelSequenceFactoryNew::FactoryCreateNew

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Factories/LevelSequenceFactoryNew.cpp, строка 28 · function

```
UObject * ULevelSequenceFactoryNew::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 28–40

```
30 Объявляет — auto NewLevelSequence = NewObject<ULevelSequence>(InParent, Name, Flags|RF_Transactional);
31 Вызывает NewLevelSequence->Initialize()
34 Объявляет — const UMovieSceneToolsProjectSettings* ProjectSettings = GetDefault<UMovieSceneToolsProjectSettings>();
36 Объявляет — FFrameRate TickResolution = NewLevelSequence->GetMovieScene()->GetTickResolution();
37 Вызывает NewLevelSequence->GetMovieScene()->SetPlaybackRange((ProjectSettings->DefaultStartTime*TickResolution).FloorToFrame(), (ProjectSettings->DefaultDuration*TickResolution).FloorToFrame().Value)
39 Возвращает NewLevelSequence
```

<a id="sym-507447"></a>

## ULevelSequenceFactoryNew::ShouldShowInNewMenu

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Factories/LevelSequenceFactoryNew.cpp, строка 43 · function

```
bool ULevelSequenceFactoryNew::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–46

```
45 Возвращает true
```

<a id="sym-507448"></a>

## ULevelSequenceFactoryNew::FactoryCreateNew

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Factories/LevelSequenceFactoryNew.h, строка 21 · prototype

```
UObject * ULevelSequenceFactoryNew::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0508.md#sym-507446)

<a id="sym-507449"></a>

## ULevelSequenceFactoryNew::ShouldShowInNewMenu

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Factories/LevelSequenceFactoryNew.h, строка 22 · prototype

```
bool ULevelSequenceFactoryNew::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0508.md#sym-507447)

<a id="sym-507450"></a>

## UFilmOverlayToolkit::RegisterPrimaryFilmOverlay

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/FilmOverlayToolkit.cpp, строка 10 · function

```
void UFilmOverlayToolkit::RegisterPrimaryFilmOverlay(const FName & FilmOverlayName,TSharedPtr<IFilmOverlay> FilmOverlay)
```

Передаёт управление PrimaryFilmOverlays.Add с аргументами FilmOverlayName, FilmOverlay. Сам вызов записан как отдельная инструкция.

AST · строки 10–13

```
12 Вызывает PrimaryFilmOverlays.Add(FilmOverlayName, FilmOverlay)
```

<a id="sym-507451"></a>

## UFilmOverlayToolkit::UnregisterPrimaryFilmOverlay

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/FilmOverlayToolkit.cpp, строка 15 · function

```
void UFilmOverlayToolkit::UnregisterPrimaryFilmOverlay(const FName & FilmOverlayName)
```

Передаёт управление PrimaryFilmOverlays.Remove с аргументами FilmOverlayName. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает PrimaryFilmOverlays.Remove(FilmOverlayName)
```

<a id="sym-507452"></a>

## UFilmOverlayToolkit::GetPrimaryFilmOverlays

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/FilmOverlayToolkit.cpp, строка 20 · function

```
const TMap<FName,TSharedPtr<IFilmOverlay>> & UFilmOverlayToolkit::GetPrimaryFilmOverlays()
```

Границы Ctags · строки 20–23

```
22 Возвращает PrimaryFilmOverlays
```

<a id="sym-507453"></a>

## UFilmOverlayToolkit::RegisterToggleableFilmOverlay

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/FilmOverlayToolkit.cpp, строка 25 · function

```
void UFilmOverlayToolkit::RegisterToggleableFilmOverlay(const FName & FilmOverlayName,TSharedPtr<IFilmOverlay> FilmOverlay)
```

Передаёт управление ToggleableFilmOverlays.Add с аргументами FilmOverlayName, FilmOverlay. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает ToggleableFilmOverlays.Add(FilmOverlayName, FilmOverlay)
```

<a id="sym-507454"></a>

## UFilmOverlayToolkit::UnregisterToggleableFilmOverlay

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/FilmOverlayToolkit.cpp, строка 30 · function

```
void UFilmOverlayToolkit::UnregisterToggleableFilmOverlay(const FName & FilmOverlayName)
```

Передаёт управление ToggleableFilmOverlays.Remove с аргументами FilmOverlayName. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает ToggleableFilmOverlays.Remove(FilmOverlayName)
```

<a id="sym-507455"></a>

## UFilmOverlayToolkit::GetToggleableFilmOverlays

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/FilmOverlayToolkit.cpp, строка 35 · function

```
const TMap<FName,TSharedPtr<IFilmOverlay>> & UFilmOverlayToolkit::GetToggleableFilmOverlays()
```

Границы Ctags · строки 35–38

```
37 Возвращает ToggleableFilmOverlays
```

<a id="sym-507456"></a>

## ULevelSequenceEditorBlueprintLibrary::OpenLevelSequence

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 37 · function

```
bool ULevelSequenceEditorBlueprintLibrary::OpenLevelSequence(ULevelSequence * LevelSequence)
```

AST · строки 37–45

```
39 Если (LevelSequence)
41   Возвращает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(LevelSequence)
44 Возвращает false
```

<a id="sym-507457"></a>

## ULevelSequenceEditorBlueprintLibrary::GetCurrentLevelSequence

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 47 · function

```
ULevelSequence * ULevelSequenceEditorBlueprintLibrary::GetCurrentLevelSequence()
```

AST · строки 47–54

```
49 Если (CurrentSequencer.IsValid())
51   Возвращает Cast<ULevelSequence>(CurrentSequencer.Pin()->GetRootMovieSceneSequence())
53 Возвращает nullptr
```

<a id="sym-507458"></a>

## ULevelSequenceEditorBlueprintLibrary::GetFocusedLevelSequence

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 56 · function

```
ULevelSequence * ULevelSequenceEditorBlueprintLibrary::GetFocusedLevelSequence()
```

AST · строки 56–63

```
58 Если (CurrentSequencer.IsValid())
60   Возвращает Cast<ULevelSequence>(CurrentSequencer.Pin()->GetFocusedMovieSceneSequence())
62 Возвращает nullptr
```

<a id="sym-507459"></a>

## ULevelSequenceEditorBlueprintLibrary::FocusLevelSequence

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 65 · function

```
void ULevelSequenceEditorBlueprintLibrary::FocusLevelSequence(UMovieSceneSubSection * SubSection)
```

AST · строки 65–71

```
67 Если (CurrentSequencer.IsValid() && IsValid(SubSection))
69   Вызывает CurrentSequencer.Pin()->FocusSequenceInstance(*SubSection)
```

<a id="sym-507460"></a>

## ULevelSequenceEditorBlueprintLibrary::FocusParentSequence

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 73 · function

```
void ULevelSequenceEditorBlueprintLibrary::FocusParentSequence()
```

AST · строки 73–86

```
75 Если (CurrentSequencer.IsValid())
77   Объявляет — const TArray<FMovieSceneSequenceID>& Hierarchy = CurrentSequencer.Pin()->GetSubSequenceHierarchy();
79   Если (Hierarchy.Num() > 1)
82     Объявляет — FMovieSceneSequenceID SequenceID = Hierarchy[Hierarchy.Num() -2];
83     Вызывает CurrentSequencer.Pin()->PopToSequenceInstance(SequenceID)
```

<a id="sym-507461"></a>

## ULevelSequenceEditorBlueprintLibrary::GetSubSequenceHierarchy

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 88 · function

```
TArray<UMovieSceneSubSection * > ULevelSequenceEditorBlueprintLibrary::GetSubSequenceHierarchy()
```

AST · строки 88–106

```
90 Объявляет — TArray<UMovieSceneSubSection*> SectionsHierarchy;
92 Если (CurrentSequencer.IsValid())
94   Объявляет — const TArray<FMovieSceneSequenceID>& Hierarchy = CurrentSequencer.Pin()->GetSubSequenceHierarchy();
96   Перебор — for (const FMovieSceneSequenceID Item : Hierarchy)
98     Если (Item != MovieSceneSequenceID::Root)
101       Вызывает SectionsHierarchy.Add(CurrentSequencer.Pin()->FindSubSection(Item))
105 Возвращает SectionsHierarchy
```

<a id="sym-507462"></a>

## ULevelSequenceEditorBlueprintLibrary::CloseLevelSequence

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 108 · function

```
void ULevelSequenceEditorBlueprintLibrary::CloseLevelSequence()
```

AST · строки 108–114

```
110 Если (CurrentSequencer.IsValid())
112   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->CloseAllEditorsForAsset(CurrentSequencer.Pin()->GetRootMovieSceneSequence())
```

<a id="sym-507463"></a>

## ULevelSequenceEditorBlueprintLibrary::Play

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 116 · function

```
void ULevelSequenceEditorBlueprintLibrary::Play()
```

AST · строки 116–123

```
118 Объявляет — const bool bTogglePlay = false;
119 Если (CurrentSequencer.IsValid())
121   Вызывает CurrentSequencer.Pin()->OnPlay(bTogglePlay)
```

<a id="sym-507464"></a>

## ULevelSequenceEditorBlueprintLibrary::Pause

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 125 · function

```
void ULevelSequenceEditorBlueprintLibrary::Pause()
```

AST · строки 125–131

```
127 Если (CurrentSequencer.IsValid())
129   Вызывает CurrentSequencer.Pin()->Pause()
```

<a id="sym-507465"></a>

## ULevelSequenceEditorBlueprintLibrary::SetCurrentTime

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 133 · function

```
void ULevelSequenceEditorBlueprintLibrary::SetCurrentTime(int32 NewFrame)
```

AST · строки 133–150

```
135 Если (CurrentSequencer.IsValid())
137   Объявляет — FFrameRate DisplayRate = CurrentSequencer.Pin()->GetFocusedDisplayRate();
138   Объявляет — FFrameRate TickResolution = CurrentSequencer.Pin()->GetFocusedTickResolution();
140   Объявляет — FFrameTime GlobalTime = ConvertFrameTime(NewFrame, DisplayRate, TickResolution);
141   Если (GlobalTime == CurrentSequencer.Pin()->GetGlobalTime().Time)
143     Вызывает CurrentSequencer.Pin()->ForceEvaluate()
145   Иначе
147     Вызывает CurrentSequencer.Pin()->SetGlobalTime(GlobalTime)
```

<a id="sym-507466"></a>

## ULevelSequenceEditorBlueprintLibrary::SetGlobalPosition

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 152 · function

```
void ULevelSequenceEditorBlueprintLibrary::SetGlobalPosition(FMovieSceneSequencePlaybackParams PlaybackParams,EMovieSceneTimeUnit TimeUnit)
```

AST · строки 152–176

```
154 Если (CurrentSequencer.IsValid())
156   Объявляет — FFrameRate DisplayRate = CurrentSequencer.Pin()->GetFocusedDisplayRate();
157   Объявляет — FFrameRate TickResolution = CurrentSequencer.Pin()->GetFocusedTickResolution();
159   Объявляет — UMovieSceneSequence* Sequence = CurrentSequencer.Pin()->GetFocusedMovieSceneSequence();
161   Объявляет — FFrameTime Position = PlaybackParams.GetPlaybackPosition(Sequence);
162   Если (TimeUnit == EMovieSceneTimeUnit::DisplayRate)
164     Записывает в Position значение ConvertFrameTime(Position, DisplayRate, TickResolution)
167   Если (Position == CurrentSequencer.Pin()->GetGlobalTime().Time)
169     Вызывает CurrentSequencer.Pin()->ForceEvaluate()
171   Иначе
173     Вызывает CurrentSequencer.Pin()->SetGlobalTime(Position)
```

<a id="sym-507467"></a>

## ULevelSequenceEditorBlueprintLibrary::GetCurrentTime

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 178 · function

```
int32 ULevelSequenceEditorBlueprintLibrary::GetCurrentTime()
```

AST · строки 178–188

```
180 Если (CurrentSequencer.IsValid())
182   Объявляет — FFrameRate DisplayRate = CurrentSequencer.Pin()->GetFocusedDisplayRate();
183   Объявляет — FFrameRate TickResolution = CurrentSequencer.Pin()->GetFocusedTickResolution();
185   Возвращает ConvertFrameTime(CurrentSequencer.Pin()->GetGlobalTime().Time, TickResolution, DisplayRate).FloorToFrame().Value
187 Возвращает 0
```

<a id="sym-507468"></a>

## ULevelSequenceEditorBlueprintLibrary::GetGlobalPosition

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 190 · function

```
FMovieSceneSequencePlaybackParams ULevelSequenceEditorBlueprintLibrary::GetGlobalPosition(EMovieSceneTimeUnit TimeUnit)
```

AST · строки 190–207

```
192 Объявляет — FMovieSceneSequencePlaybackParams Params;
193 Если (CurrentSequencer.IsValid())
195   Объявляет — FFrameRate DisplayRate = CurrentSequencer.Pin()->GetFocusedDisplayRate();
196   Объявляет — FFrameRate TickResolution = CurrentSequencer.Pin()->GetFocusedTickResolution();
198   Объявляет — FQualifiedFrameTime GlobalTime = CurrentSequencer.Pin()->GetGlobalTime();
200   Записывает в Params.Frame значение TimeUnit == EMovieSceneTimeUnit::DisplayRate ? ConvertFrameTime(GlobalTime.Time, TickResolution, DisplayRate) : GlobalTime.Time
201   Записывает в Params.Timecode значение GlobalTime.ToTimecode()
202   Записывает в Params.Time значение GlobalTime.AsSeconds()
204   Возвращает Params
206 Возвращает Params
```

<a id="sym-507469"></a>

## ULevelSequenceEditorBlueprintLibrary::SetCurrentLocalTime

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 209 · function

```
void ULevelSequenceEditorBlueprintLibrary::SetCurrentLocalTime(int32 NewFrame)
```

AST · строки 209–226

```
211 Если (CurrentSequencer.IsValid())
213   Объявляет — FFrameRate DisplayRate = CurrentSequencer.Pin()->GetFocusedDisplayRate();
214   Объявляет — FFrameRate TickResolution = CurrentSequencer.Pin()->GetFocusedTickResolution();
216   Объявляет — FFrameTime LocalTime = ConvertFrameTime(NewFrame, DisplayRate, TickResolution);
217   Если (LocalTime == CurrentSequencer.Pin()->GetLocalTime().Time)
219     Вызывает CurrentSequencer.Pin()->ForceEvaluate()
221   Иначе
223     Вызывает CurrentSequencer.Pin()->SetLocalTime(LocalTime)
```

<a id="sym-507470"></a>

## ULevelSequenceEditorBlueprintLibrary::SetLocalPosition

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 228 · function

```
void ULevelSequenceEditorBlueprintLibrary::SetLocalPosition(FMovieSceneSequencePlaybackParams PlaybackParams,EMovieSceneTimeUnit TimeUnit)
```

AST · строки 228–251

```
230 Если (CurrentSequencer.IsValid())
232   Объявляет — FFrameRate DisplayRate = CurrentSequencer.Pin()->GetFocusedDisplayRate();
233   Объявляет — FFrameRate TickResolution = CurrentSequencer.Pin()->GetFocusedTickResolution();
235   Объявляет — UMovieSceneSequence* Sequence = CurrentSequencer.Pin()->GetFocusedMovieSceneSequence();
236   Объявляет — FFrameTime Position = PlaybackParams.GetPlaybackPosition(Sequence);
237   Если (TimeUnit == EMovieSceneTimeUnit::DisplayRate)
239     Записывает в Position значение ConvertFrameTime(Position, DisplayRate, TickResolution)
242   Если (Position == CurrentSequencer.Pin()->GetLocalTime().Time)
244     Вызывает CurrentSequencer.Pin()->ForceEvaluate()
246   Иначе
248     Вызывает CurrentSequencer.Pin()->SetLocalTime(Position)
```

<a id="sym-507471"></a>

## ULevelSequenceEditorBlueprintLibrary::GetCurrentLocalTime

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 253 · function

```
int32 ULevelSequenceEditorBlueprintLibrary::GetCurrentLocalTime()
```

AST · строки 253–263

```
255 Если (CurrentSequencer.IsValid())
257   Объявляет — FFrameRate DisplayRate = CurrentSequencer.Pin()->GetFocusedDisplayRate();
258   Объявляет — FFrameRate TickResolution = CurrentSequencer.Pin()->GetFocusedTickResolution();
260   Возвращает ConvertFrameTime(CurrentSequencer.Pin()->GetLocalTime().Time, TickResolution, DisplayRate).FloorToFrame().Value
262 Возвращает 0
```

<a id="sym-507472"></a>

## ULevelSequenceEditorBlueprintLibrary::GetLocalPosition

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 265 · function

```
FMovieSceneSequencePlaybackParams ULevelSequenceEditorBlueprintLibrary::GetLocalPosition(EMovieSceneTimeUnit TimeUnit)
```

AST · строки 265–282

```
267 Объявляет — FMovieSceneSequencePlaybackParams Params;
268 Если (CurrentSequencer.IsValid())
270   Объявляет — FFrameRate DisplayRate = CurrentSequencer.Pin()->GetFocusedDisplayRate();
271   Объявляет — FFrameRate TickResolution = CurrentSequencer.Pin()->GetFocusedTickResolution();
273   Объявляет — FQualifiedFrameTime LocalTime = CurrentSequencer.Pin()->GetLocalTime();
275   Записывает в Params.Frame значение TimeUnit == EMovieSceneTimeUnit::DisplayRate ? ConvertFrameTime(LocalTime.Time, TickResolution, DisplayRate) : LocalTime.Time
276   Записывает в Params.Timecode значение LocalTime.ToTimecode()
277   Записывает в Params.Time значение LocalTime.AsSeconds()
279   Возвращает Params
281 Возвращает Params
```

<a id="sym-507473"></a>

## ULevelSequenceEditorBlueprintLibrary::SetPlaybackSpeed

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 284 · function

```
void ULevelSequenceEditorBlueprintLibrary::SetPlaybackSpeed(float NewPlaybackSpeed)
```

AST · строки 284–290

```
286 Если (CurrentSequencer.IsValid())
288   Вызывает CurrentSequencer.Pin()->SetPlaybackSpeed(NewPlaybackSpeed)
```

<a id="sym-507474"></a>

## ULevelSequenceEditorBlueprintLibrary::GetPlaybackSpeed

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 292 · function

```
float ULevelSequenceEditorBlueprintLibrary::GetPlaybackSpeed()
```

AST · строки 292–300

```
294 Если (CurrentSequencer.IsValid())
296   Возвращает CurrentSequencer.Pin()->GetPlaybackSpeed()
299 Возвращает 0.f
```

<a id="sym-507475"></a>

## ULevelSequenceEditorBlueprintLibrary::SetLoopMode

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 302 · function

```
void ULevelSequenceEditorBlueprintLibrary::SetLoopMode(ESequencerLoopMode NewLoopMode)
```

AST · строки 302–308

```
304 Если (CurrentSequencer.IsValid())
306   Вызывает CurrentSequencer.Pin()->GetSequencerSettings()->SetLoopMode(NewLoopMode)
```

<a id="sym-507476"></a>

## ULevelSequenceEditorBlueprintLibrary::GetLoopMode

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 310 · function

```
ESequencerLoopMode ULevelSequenceEditorBlueprintLibrary::GetLoopMode()
```

AST · строки 310–318

```
312 Если (CurrentSequencer.IsValid())
314   Возвращает CurrentSequencer.Pin()->GetSequencerSettings()->GetLoopMode()
317 Возвращает ESequencerLoopMode::SLM_NoLoop
```

<a id="sym-507477"></a>

## ULevelSequenceEditorBlueprintLibrary::PlayTo

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 320 · function

```
void ULevelSequenceEditorBlueprintLibrary::PlayTo(FMovieSceneSequencePlaybackParams PlaybackParams,EMovieSceneTimeUnit TimeUnit)
```

AST · строки 320–334

```
322 Если (CurrentSequencer.IsValid())
324   Объявляет — FFrameRate DisplayRate = CurrentSequencer.Pin()->GetFocusedDisplayRate();
325   Объявляет — FFrameRate TickResolution = CurrentSequencer.Pin()->GetFocusedTickResolution();
327   Если (TimeUnit == EMovieSceneTimeUnit::DisplayRate)
329     Записывает в PlaybackParams.Frame значение ConvertFrameTime(PlaybackParams.Frame, DisplayRate, TickResolution)
332   Вызывает CurrentSequencer.Pin()->PlayTo(PlaybackParams)
```

<a id="sym-507478"></a>

## ULevelSequenceEditorBlueprintLibrary::GetPlaybackStartPosition

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 336 · function

```
FMovieSceneSequencePlaybackParams ULevelSequenceEditorBlueprintLibrary::GetPlaybackStartPosition(EMovieSceneTimeUnit TimeUnit)
```

AST · строки 336–355

```
338 Объявляет — FMovieSceneSequencePlaybackParams Params;
340 Если (CurrentSequencer.IsValid())
342   Объявляет — FFrameRate DisplayRate = CurrentSequencer.Pin()->GetFocusedDisplayRate();
343   Объявляет — FFrameRate TickResolution = CurrentSequencer.Pin()->GetFocusedTickResolution();
345   Объявляет — UMovieSceneSequence* Sequence = CurrentSequencer.Pin()->GetFocusedMovieSceneSequence();
346   Объявляет — TRange<FFrameNumber> PlaybackRange = Sequence->GetMovieScene()->GetPlaybackRange();
347   Объявляет — FQualifiedFrameTime StartPosition(UE::MovieScene::DiscreteInclusiveLower(PlaybackRange), TickResolution);
349   Записывает в Params.Frame значение TimeUnit == EMovieSceneTimeUnit::DisplayRate ? ConvertFrameTime(StartPosition.Time, TickResolution, DisplayRate) : StartPosition.Time
350   Записывает в Params.Timecode значение StartPosition.ToTimecode()
351   Записывает в Params.Time значение StartPosition.AsSeconds()
354 Возвращает Params
```

<a id="sym-507479"></a>

## ULevelSequenceEditorBlueprintLibrary::GetPlaybackEndPosition

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 357 · function

```
FMovieSceneSequencePlaybackParams ULevelSequenceEditorBlueprintLibrary::GetPlaybackEndPosition(EMovieSceneTimeUnit TimeUnit)
```

AST · строки 357–378

```
359 Объявляет — FMovieSceneSequencePlaybackParams Params;
361 Если (CurrentSequencer.IsValid())
363   Объявляет — FFrameRate DisplayRate = CurrentSequencer.Pin()->GetFocusedDisplayRate();
364   Объявляет — FFrameRate TickResolution = CurrentSequencer.Pin()->GetFocusedTickResolution();
366   Объявляет — UMovieSceneSequence* Sequence = CurrentSequencer.Pin()->GetFocusedMovieSceneSequence();
367   Объявляет — TRange<FFrameNumber> PlaybackRange = Sequence->GetMovieScene()->GetPlaybackRange();
369   Объявляет — FFrameTime OneFrame = FFrameRate::TransformTime(FFrameTime(1), DisplayRate, TickResolution);
370   Объявляет — FQualifiedFrameTime EndPosition(UE::MovieScene::DiscreteExclusiveUpper(PlaybackRange) - OneFrame, TickResolution);
372   Записывает в Params.Frame значение TimeUnit == EMovieSceneTimeUnit::DisplayRate ? ConvertFrameTime(EndPosition.Time, TickResolution, DisplayRate) : EndPosition.Time
373   Записывает в Params.Timecode значение EndPosition.ToTimecode()
374   Записывает в Params.Time значение EndPosition.AsSeconds()
377 Возвращает Params
```

<a id="sym-507480"></a>

## ULevelSequenceEditorBlueprintLibrary::IsPlaying

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 380 · function

```
bool ULevelSequenceEditorBlueprintLibrary::IsPlaying()
```

AST · строки 380–387

```
382 Если (CurrentSequencer.IsValid())
384   Возвращает CurrentSequencer.Pin()->GetPlaybackStatus() == EMovieScenePlayerStatus::Playing
386 Возвращает false
```

<a id="sym-507481"></a>

## ULevelSequenceEditorBlueprintLibrary::GetSelectedTracks

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 389 · function

```
TArray<UMovieSceneTrack * > ULevelSequenceEditorBlueprintLibrary::GetSelectedTracks()
```

AST · строки 389–397

```
391 Объявляет — TArray<UMovieSceneTrack*> OutSelectedTracks;
392 Если (CurrentSequencer.IsValid())
394   Вызывает CurrentSequencer.Pin()->GetSelectedTracks(OutSelectedTracks)
396 Возвращает OutSelectedTracks
```

<a id="sym-507482"></a>

## ULevelSequenceEditorBlueprintLibrary::GetSelectedSections

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 399 · function

```
TArray<UMovieSceneSection * > ULevelSequenceEditorBlueprintLibrary::GetSelectedSections()
```

AST · строки 399–407

```
401 Объявляет — TArray<UMovieSceneSection*> OutSelectedSections;
402 Если (CurrentSequencer.IsValid())
404   Вызывает CurrentSequencer.Pin()->GetSelectedSections(OutSelectedSections)
406 Возвращает OutSelectedSections
```

<a id="sym-507483"></a>

## ULevelSequenceEditorBlueprintLibrary::GetSelectedChannels

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 409 · function

```
TArray<FSequencerChannelProxy> ULevelSequenceEditorBlueprintLibrary::GetSelectedChannels()
```

AST · строки 409–428

```
411 Объявляет — TArray<FSequencerChannelProxy> OutSelectedChannels;
412 Если (CurrentSequencer.IsValid())
414   Объявляет — TArray<const IKeyArea*> SelectedKeyAreas;
416   Вызывает CurrentSequencer.Pin()->GetSelectedKeyAreas(SelectedKeyAreas)
418   Перебор — for (const IKeyArea* KeyArea : SelectedKeyAreas)
420     Если (KeyArea)
422       Объявляет — FSequencerChannelProxy ChannelProxy(KeyArea->GetName(), KeyArea->GetOwningSection());
423       Вызывает OutSelectedChannels.Add(ChannelProxy)
427 Возвращает OutSelectedChannels
```

<a id="sym-507484"></a>

## ULevelSequenceEditorBlueprintLibrary::GetChannelsWithSelectedKeys

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 430 · function

```
TArray<FSequencerChannelProxy> ULevelSequenceEditorBlueprintLibrary::GetChannelsWithSelectedKeys()
```

AST · строки 430–459

```
432 Объявляет — using namespace UE::Sequencer;
434 Объявляет — TArray<FSequencerChannelProxy> OutSelectedChannels;
435 Объявляет — TSet<FChannelModel*> ChannelModels;
436 Если (CurrentSequencer.IsValid())
438   Объявляет — const FKeySelection KeySelection = CurrentSequencer.Pin()->GetViewModel()->GetSelection()->KeySelection;
440   Перебор — for (FKeyHandle Key : KeySelection)
442     Объявляет — TSharedPtr<FChannelModel> Channel = KeySelection.GetModelForKey(Key);
443     Если (Channel)
445       Вызывает ChannelModels.Add(Channel.Get())
449   Перебор — for (FChannelModel* Channel : ChannelModels)
451     Если (Channel)
453       Объявляет — FSequencerChannelProxy ChannelProxy(Channel->GetChannelName(), Channel->GetSection());
454       Вызывает OutSelectedChannels.Add(ChannelProxy)
458 Возвращает OutSelectedChannels
```

<a id="sym-507485"></a>

## ULevelSequenceEditorBlueprintLibrary::GetSelectedKeys

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 461 · function

```
TArray<int32> ULevelSequenceEditorBlueprintLibrary::GetSelectedKeys(const FSequencerChannelProxy & ChannelProxy)
```

AST · строки 461–486

```
463 Объявляет — TArray<int32> SelectedKeys;
464 Объявляет — using namespace UE::Sequencer;
466 Если (CurrentSequencer.IsValid())
468   Объявляет — const FKeySelection KeySelection = CurrentSequencer.Pin()->GetViewModel()->GetSelection()->KeySelection;
470   Перебор — for (FKeyHandle Key : KeySelection)
472     Если (TSharedPtr<FChannelModel> Channel = KeySelection.GetModelForKey(Key))
474       Если (Channel->GetChannelName() == ChannelProxy.ChannelName)
476         Объявляет — int32 Index = Channel->GetChannel()->GetIndex(Key);
477         Если (Index != INDEX_NONE)
479           Вызывает SelectedKeys.Add(Index)
485 Возвращает SelectedKeys
```

<a id="sym-507486"></a>

## ULevelSequenceEditorBlueprintLibrary::GetSelectedFolders

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 488 · function

```
TArray<UMovieSceneFolder * > ULevelSequenceEditorBlueprintLibrary::GetSelectedFolders()
```

AST · строки 488–496

```
490 Объявляет — TArray<UMovieSceneFolder*> OutSelectedFolders;
491 Если (CurrentSequencer.IsValid())
493   Вызывает CurrentSequencer.Pin()->GetSelectedFolders(OutSelectedFolders)
495 Возвращает OutSelectedFolders
```

<a id="sym-507487"></a>

## ULevelSequenceEditorBlueprintLibrary::GetSelectedBindings

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 498 · function

```
TArray<FMovieSceneBindingProxy> ULevelSequenceEditorBlueprintLibrary::GetSelectedBindings()
```

AST · строки 498–514

```
500 Объявляет — TArray<FMovieSceneBindingProxy> OutSelectedBindings;
501 Если (CurrentSequencer.IsValid())
503   Объявляет — TArray<FGuid> OutSelectedGuids;
504   Вызывает CurrentSequencer.Pin()->GetSelectedObjects(OutSelectedGuids)
506   Объявляет — UMovieSceneSequence* Sequence = CurrentSequencer.Pin()->GetFocusedMovieSceneSequence();
508   Перебор — for (const FGuid& SelectedGuid : OutSelectedGuids)
510     Вызывает OutSelectedBindings.Add(FMovieSceneBindingProxy(SelectedGuid, Sequence))
513 Возвращает OutSelectedBindings
```

<a id="sym-507488"></a>

## ULevelSequenceEditorBlueprintLibrary::SelectTracks

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 516 · function

```
void ULevelSequenceEditorBlueprintLibrary::SelectTracks(const TArray<UMovieSceneTrack * > & Tracks)
```

AST · строки 516–525

```
518 Если (CurrentSequencer.IsValid())
520   Перебор — for (UMovieSceneTrack* Track : Tracks)
522     Вызывает CurrentSequencer.Pin()->SelectTrack(Track)
```

<a id="sym-507489"></a>

## ULevelSequenceEditorBlueprintLibrary::SelectSections

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 527 · function

```
void ULevelSequenceEditorBlueprintLibrary::SelectSections(const TArray<UMovieSceneSection * > & Sections)
```

AST · строки 527–536

```
529 Если (CurrentSequencer.IsValid())
531   Перебор — for (UMovieSceneSection* Section : Sections)
533     Вызывает CurrentSequencer.Pin()->SelectSection(Section)
```

<a id="sym-507490"></a>

## ULevelSequenceEditorBlueprintLibrary::SelectChannels

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 538 · function

```
void ULevelSequenceEditorBlueprintLibrary::SelectChannels(const TArray<FSequencerChannelProxy> & Channels)
```

AST · строки 538–553

```
540 Если (CurrentSequencer.IsValid())
542   Перебор — for (FSequencerChannelProxy ChannelProxy : Channels)
544     Объявляет — UMovieSceneSection* Section = ChannelProxy.Section;
545     Если (Section)
547       Объявляет — TArray<FName> ChannelNames;
548       Вызывает ChannelNames.Add(ChannelProxy.ChannelName)
549       Вызывает CurrentSequencer.Pin()->SelectByChannels(Section, ChannelNames, false, true)
```

<a id="sym-507491"></a>

## ULevelSequenceEditorBlueprintLibrary::SelectKeys

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 555 · function

```
void ULevelSequenceEditorBlueprintLibrary::SelectKeys(const FSequencerChannelProxy & ChannelProxy,const TArray<int32> & Indices)
```

AST · строки 555–592

```
557 Объявляет — using namespace UE::Sequencer;
558 Если (CurrentSequencer.IsValid())
560   Если (UMovieSceneSection* Section = ChannelProxy.Section)
562     Объявляет — FSectionModelStorageExtension* SectionModelStorage = CurrentSequencer.Pin()->GetViewModel()->GetRootModel()->CastDynamic<FSectionModelStorageExtension>();
563     Вызывает check(SectionModelStorage)
565     Объявляет — TSharedPtr<FSectionModel> SectionHandle = SectionModelStorage->FindModelForSection(Section);
566     Если (SectionHandle)
568       Объявляет — TParentFirstChildIterator<FChannelGroupModel> KeyAreaNodes = SectionHandle->GetParentSectionOwnerModel().AsModel()->GetDescendantsOfType<FChannelGroupModel>();
569       Перебор — for (const TViewModelPtr<FChannelGroupModel>& KeyAreaNode : KeyAreaNodes)
571         Если (KeyAreaNode->GetChannelName() == ChannelProxy.ChannelName)
573           Если (TSharedPtr<FChannelModel> ChannelModel = KeyAreaNode->GetChannel(Section))
575             Объявляет — FMovieSceneChannel* MovieSceneChannel = ChannelModel->GetChannel();
576             Объявляет — FKeySelection& KeySelection = CurrentSequencer.Pin()->GetViewModel()->GetSelection()->KeySelection;
577             Перебор — for (int32 Index : Indices)
579               Если (Index >= 0 && Index < MovieSceneChannel->GetNumKeys())
581                 Объявляет — FKeyHandle KeyHandle = MovieSceneChannel->GetHandle(Index);
582                 Вызывает KeySelection.Select(ChannelModel, KeyHandle)
585             Выходит из ближайшего цикла или switch — break;
```

<a id="sym-507492"></a>

## ULevelSequenceEditorBlueprintLibrary::SelectFolders

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 594 · function

```
void ULevelSequenceEditorBlueprintLibrary::SelectFolders(const TArray<UMovieSceneFolder * > & Folders)
```

AST · строки 594–603

```
596 Если (CurrentSequencer.IsValid())
598   Перебор — for (UMovieSceneFolder* Folder : Folders)
600     Вызывает CurrentSequencer.Pin()->SelectFolder(Folder)
```

<a id="sym-507493"></a>

## ULevelSequenceEditorBlueprintLibrary::SelectBindings

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 605 · function

```
void ULevelSequenceEditorBlueprintLibrary::SelectBindings(const TArray<FMovieSceneBindingProxy> & ObjectBindings)
```

AST · строки 605–614

```
607 Если (CurrentSequencer.IsValid())
609   Перебор — for (const FMovieSceneBindingProxy& ObjectBinding : ObjectBindings)
611     Вызывает CurrentSequencer.Pin()->SelectObject(ObjectBinding.BindingID)
```

<a id="sym-507494"></a>

## ULevelSequenceEditorBlueprintLibrary::DeselectBindings

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 616 · function

```
void ULevelSequenceEditorBlueprintLibrary::DeselectBindings(const TArray<FMovieSceneBindingProxy> & ObjectBindings)
```

AST · строки 616–625

```
618 Если (CurrentSequencer.IsValid())
620   Перебор — for (const FMovieSceneBindingProxy& ObjectBinding : ObjectBindings)
622     Вызывает CurrentSequencer.Pin()->DeselectObject(ObjectBinding.BindingID)
```

<a id="sym-507495"></a>

## ULevelSequenceEditorBlueprintLibrary::EmptySelection

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 627 · function

```
void ULevelSequenceEditorBlueprintLibrary::EmptySelection()
```

AST · строки 627–633

```
629 Если (CurrentSequencer.IsValid())
631   Вызывает CurrentSequencer.Pin()->EmptySelection()
```

<a id="sym-507496"></a>

## ULevelSequenceEditorBlueprintLibrary::SetSelectionRangeStart

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 635 · function

```
void ULevelSequenceEditorBlueprintLibrary::SetSelectionRangeStart(int32 NewFrame)
```

AST · строки 635–644

```
637 Если (CurrentSequencer.IsValid())
639   Объявляет — FFrameRate DisplayRate = CurrentSequencer.Pin()->GetFocusedDisplayRate();
640   Объявляет — FFrameRate TickResolution = CurrentSequencer.Pin()->GetFocusedTickResolution();
642   Вызывает CurrentSequencer.Pin()->SetSelectionRangeStart(ConvertFrameTime(NewFrame, DisplayRate, TickResolution))
```

<a id="sym-507497"></a>

## ULevelSequenceEditorBlueprintLibrary::SetSelectionRangeEnd

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 646 · function

```
void ULevelSequenceEditorBlueprintLibrary::SetSelectionRangeEnd(int32 NewFrame)
```

AST · строки 646–655

```
648 Если (CurrentSequencer.IsValid())
650   Объявляет — FFrameRate DisplayRate = CurrentSequencer.Pin()->GetFocusedDisplayRate();
651   Объявляет — FFrameRate TickResolution = CurrentSequencer.Pin()->GetFocusedTickResolution();
653   Вызывает CurrentSequencer.Pin()->SetSelectionRangeEnd(ConvertFrameTime(NewFrame, DisplayRate, TickResolution))
```

<a id="sym-507498"></a>

## ULevelSequenceEditorBlueprintLibrary::GetSelectionRangeStart

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 657 · function

```
int32 ULevelSequenceEditorBlueprintLibrary::GetSelectionRangeStart()
```

AST · строки 657–668

```
659 Если (CurrentSequencer.IsValid())
661   Объявляет — FFrameRate DisplayRate = CurrentSequencer.Pin()->GetFocusedDisplayRate();
662   Объявляет — FFrameRate TickResolution = CurrentSequencer.Pin()->GetFocusedTickResolution();
664   Возвращает ConvertFrameTime(CurrentSequencer.Pin()->GetSelectionRange().GetLowerBoundValue(), TickResolution, DisplayRate).FloorToFrame().Value
667 Возвращает 0
```

<a id="sym-507499"></a>

## ULevelSequenceEditorBlueprintLibrary::GetSelectionRangeEnd

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 670 · function

```
int32 ULevelSequenceEditorBlueprintLibrary::GetSelectionRangeEnd()
```

AST · строки 670–681

```
672 Если (CurrentSequencer.IsValid())
674   Объявляет — FFrameRate DisplayRate = CurrentSequencer.Pin()->GetFocusedDisplayRate();
675   Объявляет — FFrameRate TickResolution = CurrentSequencer.Pin()->GetFocusedTickResolution();
677   Возвращает ConvertFrameTime(CurrentSequencer.Pin()->GetSelectionRange().GetUpperBoundValue(), TickResolution, DisplayRate).FloorToFrame().Value
680 Возвращает 0
```

<a id="sym-507500"></a>

## ULevelSequenceEditorBlueprintLibrary::SetSequencer

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 683 · function

```
void ULevelSequenceEditorBlueprintLibrary::SetSequencer(TSharedRef<ISequencer> InSequencer)
```

AST · строки 683–686

```
685 Записывает в CurrentSequencer значение TWeakPtr<ISequencer>(InSequencer)
```

<a id="sym-507501"></a>

## ULevelSequenceEditorBlueprintLibrary::RefreshCurrentLevelSequence

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 688 · function

```
void ULevelSequenceEditorBlueprintLibrary::RefreshCurrentLevelSequence()
```

AST · строки 688–694

```
690 Если (CurrentSequencer.IsValid())
692   Вызывает CurrentSequencer.Pin()->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::Unknown)
```

<a id="sym-507502"></a>

## ULevelSequenceEditorBlueprintLibrary::ForceUpdate

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 696 · function

```
void ULevelSequenceEditorBlueprintLibrary::ForceUpdate()
```

AST · строки 696–702

```
698 Если (CurrentSequencer.IsValid())
700   Вызывает CurrentSequencer.Pin()->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::RefreshAllImmediately)
```

<a id="sym-507503"></a>

## ULevelSequenceEditorBlueprintLibrary::GetBoundObjects

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 704 · function

```
TArray<UObject * > ULevelSequenceEditorBlueprintLibrary::GetBoundObjects(FMovieSceneObjectBindingID ObjectBinding)
```

AST · строки 704–719

```
706 Объявляет — TArray<UObject*> BoundObjects;
707 Если (CurrentSequencer.IsValid())
709   Перебор — for (TWeakObjectPtr<> WeakObject : ObjectBinding.ResolveBoundObjects(CurrentSequencer.Pin()->GetFocusedTemplateID(), *CurrentSequencer.Pin()))
711     Если (WeakObject.IsValid())
713       Вызывает BoundObjects.Add(WeakObject.Get())
718 Возвращает BoundObjects
```

<a id="sym-507504"></a>

## ULevelSequenceEditorBlueprintLibrary::IsLevelSequenceLocked

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 722 · function

```
bool ULevelSequenceEditorBlueprintLibrary::IsLevelSequenceLocked()
```

AST · строки 722–750

```
724 Если (CurrentSequencer.IsValid())
726   Объявляет — TSharedPtr<ISequencer> Sequencer = CurrentSequencer.Pin();
727   Объявляет — UMovieSceneSequence* FocusedMovieSceneSequence = Sequencer->GetFocusedMovieSceneSequence();
728   Если (FocusedMovieSceneSequence)
730     Если (FocusedMovieSceneSequence->GetMovieScene()->IsReadOnly())
732       Возвращает true
734     Иначе
736       Объявляет — TArray<UMovieScene*> DescendantMovieScenes;
737       Вызывает MovieSceneHelpers::GetDescendantMovieScenes(Sequencer->GetFocusedMovieSceneSequence(), DescendantMovieScenes)
739       Перебор — for (UMovieScene* DescendantMovieScene : DescendantMovieScenes)
741         Если (DescendantMovieScene && DescendantMovieScene->IsReadOnly())
743           Возвращает true
749 Возвращает false
```

<a id="sym-507505"></a>

## ULevelSequenceEditorBlueprintLibrary::SetLockLevelSequence

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 752 · function

```
void ULevelSequenceEditorBlueprintLibrary::SetLockLevelSequence(bool bLock)
```

AST · строки 752–783

```
754 Если (CurrentSequencer.IsValid())
756   Объявляет — TSharedPtr<ISequencer> Sequencer = CurrentSequencer.Pin();
758   Если (Sequencer->GetFocusedMovieSceneSequence())
760     Объявляет — UMovieScene* MovieScene = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene();
762     Если (bLock != MovieScene->IsReadOnly())
764       Вызывает MovieScene->Modify()
765       Вызывает MovieScene->SetReadOnly(bLock)
768     Объявляет — TArray<UMovieScene*> DescendantMovieScenes;
769     Вызывает MovieSceneHelpers::GetDescendantMovieScenes(Sequencer->GetFocusedMovieSceneSequence(), DescendantMovieScenes)
771     Перебор — for (UMovieScene* DescendantMovieScene : DescendantMovieScenes)
773       Если (DescendantMovieScene && bLock != DescendantMovieScene->IsReadOnly())
775         Вызывает DescendantMovieScene->Modify()
776         Вызывает DescendantMovieScene->SetReadOnly(bLock)
780     Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::Unknown)
```

<a id="sym-507506"></a>

## ULevelSequenceEditorBlueprintLibrary::IsTrackFilterEnabled

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 785 · function

```
bool ULevelSequenceEditorBlueprintLibrary::IsTrackFilterEnabled(const FText & TrackFilterName)
```

Возвращает результат IsTrackFilterActive с аргументами TrackFilterName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 785–788

```
787 Возвращает IsTrackFilterActive(TrackFilterName)
```

<a id="sym-507507"></a>

## ULevelSequenceEditorBlueprintLibrary::IsTrackFilterActive

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 790 · function

```
bool ULevelSequenceEditorBlueprintLibrary::IsTrackFilterActive(const FText & TrackFilterName)
```

AST · строки 790–797

```
792 Если (const TSharedPtr<ISequencer> Sequencer = CurrentSequencer.Pin())
794   Возвращает Sequencer->GetFilterInterface()->IsFilterActiveByDisplayName(TrackFilterName.ToString())
796 Возвращает false
```

<a id="sym-507508"></a>

## ULevelSequenceEditorBlueprintLibrary::SetTrackFilterEnabled

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 799 · function

```
void ULevelSequenceEditorBlueprintLibrary::SetTrackFilterEnabled(const FText & TrackFilterName,bool bEnabled)
```

Возвращает результат SetTrackFilterActive с аргументами TrackFilterName, bEnabled. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 799–802

```
801 Возвращает SetTrackFilterActive(TrackFilterName, bEnabled)
```

<a id="sym-507509"></a>

## ULevelSequenceEditorBlueprintLibrary::SetTrackFilterActive

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 804 · function

```
void ULevelSequenceEditorBlueprintLibrary::SetTrackFilterActive(const FText & TrackFilterName,bool bActive)
```

AST · строки 804–810

```
806 Если (const TSharedPtr<ISequencer> Sequencer = CurrentSequencer.Pin())
808   Вызывает Sequencer->GetFilterInterface()->SetFilterActiveByDisplayName(TrackFilterName.ToString(), bActive)
```

<a id="sym-507510"></a>

## ULevelSequenceEditorBlueprintLibrary::GetTrackFilterNames

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 812 · function

```
TArray<FText> ULevelSequenceEditorBlueprintLibrary::GetTrackFilterNames()
```

AST · строки 812–819

```
814 Если (const TSharedPtr<ISequencer> Sequencer = CurrentSequencer.Pin())
816   Возвращает Sequencer->GetFilterInterface()->GetFilterDisplayNames()
818 Возвращает {}
```

<a id="sym-507511"></a>

## ULevelSequenceEditorBlueprintLibrary::HasCustomColorForChannel

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 821 · function

```
bool ULevelSequenceEditorBlueprintLibrary::HasCustomColorForChannel(UClass * Class,const FString & Identifier)
```

AST · строки 821–830

```
823 Объявляет — const UCurveEditorSettings* Settings = GetDefault<UCurveEditorSettings>();
824 Если (Settings)
826   Объявляет — TOptional<FLinearColor> OptColor = Settings->GetCustomColor(Class, Identifier);
827   Возвращает OptColor.IsSet()
829 Возвращает false
```

<a id="sym-507512"></a>

## ULevelSequenceEditorBlueprintLibrary::GetCustomColorForChannel

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 832 · function

```
FLinearColor ULevelSequenceEditorBlueprintLibrary::GetCustomColorForChannel(UClass * Class,const FString & Identifier)
```

AST · строки 832–845

```
834 Объявляет — FLinearColor Color(FColor::White);
835 Объявляет — const UCurveEditorSettings* Settings = GetDefault<UCurveEditorSettings>();
836 Если (Settings)
838   Объявляет — TOptional<FLinearColor> OptColor = Settings->GetCustomColor(Class, Identifier);
839   Если (OptColor.IsSet())
841     Возвращает OptColor.GetValue()
844 Возвращает Color
```

<a id="sym-507513"></a>

## ULevelSequenceEditorBlueprintLibrary::SetCustomColorForChannel

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 847 · function

```
void ULevelSequenceEditorBlueprintLibrary::SetCustomColorForChannel(UClass * Class,const FString & Identifier,const FLinearColor & NewColor)
```

AST · строки 847–854

```
849 Объявляет — UCurveEditorSettings* Settings = GetMutableDefault<UCurveEditorSettings>();
850 Если (Settings)
852   Вызывает Settings->SetCustomColor(Class, Identifier, NewColor)
```

<a id="sym-507514"></a>

## ULevelSequenceEditorBlueprintLibrary::SetCustomColorForChannels

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 856 · function

```
void ULevelSequenceEditorBlueprintLibrary::SetCustomColorForChannels(UClass * Class,const TArray<FString> & Identifiers,const TArray<FLinearColor> & NewColors)
```

AST · строки 856–872

```
858 Если (Identifiers.Num() != NewColors.Num())
860   Завершает вызов без значения
862 Объявляет — UCurveEditorSettings* Settings = GetMutableDefault<UCurveEditorSettings>();
863 Если (Settings)
865   Цикл — for (int32 Index = 0; Index < Identifiers.Num(); ++Index)
867     Объявляет — const FString& Identifier = Identifiers[Index];
868     Объявляет — const FLinearColor& NewColor = NewColors[Index];
869     Вызывает Settings->SetCustomColor(Class, Identifier, NewColor)
```

<a id="sym-507515"></a>

## ULevelSequenceEditorBlueprintLibrary::DeleteColorForChannels

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 874 · function

```
void ULevelSequenceEditorBlueprintLibrary::DeleteColorForChannels(UClass * Class,FString & Identifier)
```

AST · строки 874–881

```
876 Объявляет — UCurveEditorSettings* Settings = GetMutableDefault<UCurveEditorSettings>();
877 Если (Settings)
879   Вызывает Settings->DeleteCustomColor(Class, Identifier)
```

<a id="sym-507516"></a>

## ULevelSequenceEditorBlueprintLibrary::SetRandomColorForChannels

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 883 · function

```
void ULevelSequenceEditorBlueprintLibrary::SetRandomColorForChannels(UClass * Class,const TArray<FString> & Identifiers)
```

AST · строки 883–895

```
885 Объявляет — UCurveEditorSettings* Settings = GetMutableDefault<UCurveEditorSettings>();
886 Если (Settings)
888   Цикл — for (int32 Index = 0; Index < Identifiers.Num(); ++Index)
890     Объявляет — const FString& Identifier = Identifiers[Index];
891     Объявляет — FLinearColor NewColor = UCurveEditorSettings::GetNextRandomColor();
892     Вызывает Settings->SetCustomColor(Class, Identifier, NewColor)
```

<a id="sym-507517"></a>

## ULevelSequenceEditorBlueprintLibrary::IsCameraCutLockedToViewport

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 897 · function

```
bool ULevelSequenceEditorBlueprintLibrary::IsCameraCutLockedToViewport()
```

AST · строки 897–906

```
899 Если (CurrentSequencer.IsValid())
901   Объявляет — TSharedPtr<ISequencer> Sequencer = CurrentSequencer.Pin();
902   Возвращает Sequencer->IsPerspectiveViewportCameraCutEnabled()
905 Возвращает false
```

<a id="sym-507518"></a>

## ULevelSequenceEditorBlueprintLibrary::SetLockCameraCutToViewport

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorBlueprintLibrary.cpp, строка 908 · function

```
void ULevelSequenceEditorBlueprintLibrary::SetLockCameraCutToViewport(bool bLock)
```

AST · строки 908–916

```
910 Если (CurrentSequencer.IsValid())
912   Объявляет — TSharedPtr<ISequencer> Sequencer = CurrentSequencer.Pin();
913   Вызывает Sequencer->SetPerspectiveViewportCameraCutEnabled(bLock)
914   Вызывает Sequencer->ForceEvaluate()
```

<a id="sym-507519"></a>

## FLevelSequenceEditorCommands::FLevelSequenceEditorCommands

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorCommands.cpp, строка 10 · function

```
FLevelSequenceEditorCommands::FLevelSequenceEditorCommands()
```

AST · строки 10–13

```
11 Инициализирует — : TCommands<FLevelSequenceEditorCommands>("LevelSequenceEditor", LOCTEXT("LevelSequenceEditor", "Level Sequence Editor"), NAME_None, "LevelSequenceEditorStyle")
12 Пустое тело функции.
```

<a id="sym-507520"></a>

## FLevelSequenceEditorCommands::RegisterCommands

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorCommands.cpp, строка 15 · function

```
void FLevelSequenceEditorCommands::RegisterCommands()
```

AST · строки 15–47

```
17 Вызывает UI_COMMAND(CreateNewLevelSequenceInLevel, "Add Level Sequence", "Create a new level sequence asset, and place an instance of it in this level", EUserInterfaceActionType::Button, FInputChord())
18 Вызывает UI_COMMAND(CreateNewLevelSequenceWithShotsInLevel, "Add Level Sequence with Shots", "Create a new level sequence with shots asset, and place an instance of it in this level", EUserInterfaceActionType::Button, FInputChord())
19 Вызывает UI_COMMAND(ToggleCinematicViewportCommand, "Cinematic Viewport", "A viewport layout tailored to cinematic preview", EUserInterfaceActionType::RadioButton, FInputChord())
21 Вызывает FUICommandInfo::MakeCommandInfo( AsShared(), ToggleCinematicViewportCommand, TEXT("Cinematic Viewport"), LOCTEXT("CinematicViewportLabel", "Cinematic Viewport"), LOCTEXT("CinematicViewport_Tooltip", "A viewport layout tailored to cinematic preview"), FSlateIconFinder::FindIconForClass(ACineCameraActor::StaticClass()), EUserInterfaceActionType::RadioButton, FInputChord() )
32 Вызывает UI_COMMAND(SnapSectionsToTimelineUsingSourceTimecode, "Snap Sections to Timeline using Source Timecode", "Snap selected sections to the position in the timeline matching their source timecode", EUserInterfaceActionType::Button, FInputChord())
33 Вызывает UI_COMMAND(SyncSectionsUsingSourceTimecode, "Sync Sections using Source Timecode", "Synchronize sections to the first selected section using source timecode", EUserInterfaceActionType::Button, FInputChord())
35 Вызывает UI_COMMAND(FixActorReferences, "Fix Actor References", "Try to automatically fix up broken actor bindings", EUserInterfaceActionType::Button, FInputChord())
37 Вызывает UI_COMMAND(AddActorsToBinding, "Add Selected", "Add selected actors to this track", EUserInterfaceActionType::Button, FInputChord())
38 Вызывает UI_COMMAND(RemoveActorsFromBinding, "Remove Selected", "Remove selected actors from this track", EUserInterfaceActionType::Button, FInputChord())
39 Вызывает UI_COMMAND(ReplaceBindingWithActors, "Replace with Selected", "Replace the object binding with selected actors", EUserInterfaceActionType::Button, FInputChord())
40 Вызывает UI_COMMAND(RemoveAllBindings, "Remove All", "Remove all bound actors from this track", EUserInterfaceActionType::Button, FInputChord())
41 Вызывает UI_COMMAND(RemoveInvalidBindings, "Remove Missing", "Remove missing objects bound to this track", EUserInterfaceActionType::Button, FInputChord())
43 Вызывает UI_COMMAND(ImportFBX, "Import...", "Import the animation from an FBX file.", EUserInterfaceActionType::Button, FInputChord())
44 Вызывает UI_COMMAND(ExportFBX, "Export...", "Export the selected objects (all if none selected) and animation to an FBX file. (Shots and sub-scenes not supported)", EUserInterfaceActionType::Button, FInputChord())
46 Вызывает UI_COMMAND(BakeTransform, "Bake Transform", "Bake transform in world space, removing any existing transform and attach tracks", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-507521"></a>

## FLevelSequenceEditorCommands::FLevelSequenceEditorCommands

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorCommands.h, строка 13 · prototype

```
FLevelSequenceEditorCommands::FLevelSequenceEditorCommands()
```

[Разбор связанной реализации](symbols-0508.md#sym-507519)

Комментарий исходника

```
Default constructor.
```

<a id="sym-507522"></a>

## FLevelSequenceEditorCommands::RegisterCommands

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorCommands.h, строка 16 · prototype

```
void FLevelSequenceEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0508.md#sym-507520)

Комментарий исходника

```
Initialize commands
```

<a id="sym-507523"></a>

## UE::LevelSequenceEditorModule::Private::MakeCustomMenuWidgetDelegate

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorModule.cpp, строка 46 · function

```
FNewToolMenuCustomWidget UE::LevelSequenceEditorModule::Private::MakeCustomMenuWidgetDelegate(const TAttribute<FText> & Label,const TAttribute<FSlateIcon> & Icon,TSharedRef<SWidget> CustomWidget,EHorizontalAlignment CustomWidgetHAlign=HAlign_Fill)
```

AST · строки 46–82

```
49 Возвращает FNewToolMenuCustomWidget::CreateLambda([Label, Icon, CustomWidget, CustomWidgetHAlign](const FToolMenuContext& InContext, const FToolMenuCustomWidgetContext& WidgetContext) { return SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(2, 0, 0, 0)) .AutoWidth() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Image(TAttribute<const FSlateBrush*>::CreateLambda([Icon]() { return Icon.IsSet() ? Icon.Get().GetIcon() : nullptr; })) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(8, 0, 0, 0)) .AutoWidth() [ SNew(STextBlock) .Text(Label) .TextStyle(WidgetContext.StyleSet, ISlateStyle::Join(WidgetContext.StyleName, ".Label")) ] + SHorizontalBox::Slot() .Padding(FMargin(8, 0, 0, 0)) .VAlign(VAlign_Center) .HAlign(CustomWidgetHAlign) .FillWidth(1.0f) [ CustomWidget ]; })
```

<a id="sym-507524"></a>

## UE::LevelSequenceEditorModule::Private::MakeCustomMenuWidgetDelegate::__anon377fca9a0102

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorModule.cpp, строка 50 · function

```
UE::LevelSequenceEditorModule::Private::MakeCustomMenuWidgetDelegate::__anon377fca9a0102(const FToolMenuContext& InContext, const FToolMenuCustomWidgetContext& WidgetContext)
```

Лямбда AST · строки 50–81

```
49 Захват лямбды — [Label, Icon, CustomWidget, CustomWidgetHAlign]
51 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(2, 0, 0, 0)) .AutoWidth() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Image(TAttribute<const FSlateBrush*>::CreateLambda([Icon]() { return Icon.IsSet() ? Icon.Get().GetIcon() : nullptr; })) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(8, 0, 0, 0)) .AutoWidth() [ SNew(STextBlock) .Text(Label) .TextStyle(WidgetContext.StyleSet, ISlateStyle::Join(WidgetContext.StyleName, ".Label")) ] + SHorizontalBox::Slot() .Padding(FMargin(8, 0, 0, 0)) .VAlign(VAlign_Center) .HAlign(CustomWidgetHAlign) .FillWidth(1.0f) [ CustomWidget ]
```

<a id="sym-507525"></a>

## UE::LevelSequenceEditorModule::Private::MakeCustomMenuWidgetDelegate::__anon377fca9a0102::__anon377fca9a0202

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorModule.cpp, строка 60 · function

```
UE::LevelSequenceEditorModule::Private::MakeCustomMenuWidgetDelegate::__anon377fca9a0102::__anon377fca9a0202()
```

Лямбда AST · строки 60–62

```
59 Захват лямбды — [Icon]
61 Возвращает Icon.IsSet() ? Icon.Get().GetIcon() : nullptr
```

<a id="sym-507526"></a>

## FLevelSequenceEditorModule::FLevelSequenceEditorModule

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorModule.cpp, строка 93 · function

```
FLevelSequenceEditorModule::FLevelSequenceEditorModule()
```

AST · строки 93–96

```
94 Инициализирует — : Settings(nullptr)
95 Пустое тело функции.
```

<a id="sym-507527"></a>

## FLevelSequenceEditorModule::StartupModule

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorModule.cpp, строка 100 · function

```
void FLevelSequenceEditorModule::StartupModule()
```

AST · строки 100–128

```
102 Вызывает FLevelSequenceEditorStyle::Get()
104 Вызывает RegisterEditorObjectBindings()
105 Вызывает RegisterEditorActorSpawner()
106 Вызывает RegisterMenuExtensions()
107 Вызывает RegisterLevelEditorExtensions()
108 Вызывает RegisterPlacementModeExtensions()
109 Вызывает RegisterSettings()
110 Вызывает RegisterSequenceEditor()
111 Вызывает RegisterSequenceCustomizations()
113 Операция — class FLevelSequenceAssetBlueprintHandler : public IBlueprintAssetHandler { virtual UBlueprint* RetrieveBlueprint(UObject* InObject) const override { return CastChecked<ULevelSequence>(InObject)->GetDirectorBlueprint(); } virtual bool AssetContainsBlueprint(const FAssetData& InAssetData) const { // Only have a blueprint if it contains the BlueprintPathWithinPackage tag return InAssetData.TagsAndValues.Contains(FBlueprintTags::BlueprintPathWithinPackage); } }
127 Вызывает FBlueprintAssetHandler::Get().RegisterHandler<FLevelSequenceAssetBlueprintHandler>(ULevelSequence::StaticClass()->GetClassPathName())
```

<a id="sym-507528"></a>

## FLevelSequenceEditorModule::StartupModule::FLevelSequenceAssetBlueprintHandler::RetrieveBlueprint

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorModule.cpp, строка 115 · function

```
UBlueprint * FLevelSequenceEditorModule::StartupModule::FLevelSequenceAssetBlueprintHandler::RetrieveBlueprint(UObject * InObject) const
```

AST · строки 115–118

```
117 Возвращает CastChecked<ULevelSequence>(InObject)->GetDirectorBlueprint()
```

<a id="sym-507529"></a>

## FLevelSequenceEditorModule::StartupModule::FLevelSequenceAssetBlueprintHandler::AssetContainsBlueprint

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorModule.cpp, строка 120 · function

```
bool FLevelSequenceEditorModule::StartupModule::FLevelSequenceAssetBlueprintHandler::AssetContainsBlueprint(const FAssetData & InAssetData) const
```

Возвращает результат InAssetData.TagsAndValues.Contains с аргументами FBlueprintTags::BlueprintPathWithinPackage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–124

```
123 Возвращает InAssetData.TagsAndValues.Contains(FBlueprintTags::BlueprintPathWithinPackage)
```

<a id="sym-507530"></a>

## FLevelSequenceEditorModule::ShutdownModule

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorModule.cpp, строка 130 · function

```
void FLevelSequenceEditorModule::ShutdownModule()
```

AST · строки 130–140

```
132 Вызывает UnregisterEditorObjectBindings()
133 Вызывает UnregisterEditorActorSpawner()
134 Вызывает UnregisterMenuExtensions()
135 Вызывает UnregisterLevelEditorExtensions()
136 Вызывает UnregisterPlacementModeExtensions()
137 Вызывает UnregisterSettings()
138 Вызывает UnregisterSequenceEditor()
139 Вызывает UnregisterSequenceCustomizations()
```

<a id="sym-507531"></a>

## FLevelSequenceEditorModule::RegisterEditorObjectBindings

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorModule.cpp, строка 145 · function

```
void FLevelSequenceEditorModule::RegisterEditorObjectBindings()
```

AST · строки 145–149

```
147 Объявляет — ISequencerModule& SequencerModule = FModuleManager::LoadModuleChecked<ISequencerModule>("Sequencer");
148 Записывает в ActorBindingDelegateHandle значение SequencerModule.RegisterEditorObjectBinding(FOnCreateEditorObjectBinding::CreateStatic(&FLevelSequenceEditorModule::OnCreateActorBinding))
```

<a id="sym-507532"></a>

## FLevelSequenceEditorModule::RegisterEditorActorSpawner

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorModule.cpp, строка 152 · function

```
void FLevelSequenceEditorModule::RegisterEditorActorSpawner()
```

AST · строки 152–156

```
154 Объявляет — ILevelSequenceModule& LevelSequenceModule = FModuleManager::LoadModuleChecked<ILevelSequenceModule>("LevelSequence");
155 Записывает в EditorActorSpawnerDelegateHandle значение LevelSequenceModule.RegisterObjectSpawner(FOnCreateMovieSceneObjectSpawner::CreateStatic(&FLevelSequenceEditorActorSpawner::CreateObjectSpawner))
```

<a id="sym-507533"></a>

## FLevelSequenceEditorModule::RegisterLevelEditorExtensions

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorModule.cpp, строка 159 · function

```
void FLevelSequenceEditorModule::RegisterLevelEditorExtensions()
```

AST · строки 159–165

```
161 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
163 Объявляет — FViewportTypeDefinition CinematicViewportType = FViewportTypeDefinition::FromType<FCinematicViewportLayoutEntity>(FLevelSequenceEditorCommands::Get().ToggleCinematicViewportCommand);
164 Вызывает LevelEditorModule.RegisterViewportType("Cinematic", CinematicViewportType)
```

<a id="sym-507534"></a>

## FLevelSequenceEditorModule::RegisterMenuExtensions

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorModule.cpp, строка 168 · function

```
void FLevelSequenceEditorModule::RegisterMenuExtensions()
```

AST · строки 168–238

```
170 Вызывает FSequencerCommands::Register()
171 Вызывает FLevelSequenceEditorCommands::Register()
173 Объявляет — const FLevelSequenceEditorCommands& Commands = FLevelSequenceEditorCommands::Get();
175 Записывает в CommandList значение MakeShareable(new FUICommandList)
176 Вызывает CommandList->MapAction(Commands.CreateNewLevelSequenceInLevel, FExecuteAction::CreateStatic(&FLevelSequenceEditorModule::OnCreateActorInLevel) )
179 Вызывает CommandList->MapAction(Commands.CreateNewLevelSequenceWithShotsInLevel, FExecuteAction::CreateStatic(&FLevelSequenceEditorModule::OnCreateLevelSequenceWithShotsInLevel) )
184 Записывает в CinematicsMenuExtender значение MakeShareable(new FExtender)
185 Вызывает CinematicsMenuExtender->AddMenuExtension("LevelEditorNewCinematics", EExtensionHook::First, CommandList, FMenuExtensionDelegate::CreateStatic([](FMenuBuilder& MenuBuilder) { MenuBuilder.AddMenuEntry(FLevelSequenceEditorCommands::Get().CreateNewLevelSequenceInLevel); }))
188 Вызывает CinematicsMenuExtender->AddMenuExtension("LevelEditorNewCinematics", EExtensionHook::First, CommandList, FMenuExtensionDelegate::CreateStatic([](FMenuBuilder& MenuBuilder) { MenuBuilder.AddMenuEntry(FLevelSequenceEditorCommands::Get().CreateNewLevelSequenceWithShotsInLevel); }))
192 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
193 Вызывает LevelEditorModule.GetAllLevelEditorToolbarCinematicsMenuExtenders().Add(CinematicsMenuExtender)
196 Если (UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(ULevelSequence::StaticClass()))
198   Объявляет — const FName AssetActionSectionName = TEXT("GetAssetActions");
199   Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection(AssetActionSectionName);
201   Объявляет — const FName FavoriteRatingMenuEntry = "LevelSequenceFavoriteRating";
202   Вызывает Section.AddDynamicEntry(FavoriteRatingMenuEntry, FNewToolMenuSectionDelegate::CreateLambda([this](FToolMenuSection& InSection) { if (UContentBrowserAssetContextMenuContext* Context = InSection.FindContext<UContentBrowserAssetContextMenuContext>()) { // Ensure only a single selected asset. const TArray<FAssetData>& SelectedAssets = Context->SelectedAssets; if (SelectedAssets.Num() == 1) { const FAssetData& LevelSequenceData = SelectedAssets[0]; ULevelSequence* LevelSequence = Cast<ULevelSequence>(LevelSequenceData.GetAsset()); FText SetFavoriteRatingLabel = LOCTEXT("SetFavoriteRating", "Set Rating"); FSlateIcon SetFavoriteRatingIcon(FAppStyle::GetAppStyleSetName(), "Icons.Star"); FToolMenuEntry RatingMenuEntry = FToolMenuEntry::InitMenuEntry( "SetFavoriteRating", SetFavoriteRatingLabel, LOCTEXT("SetFavoriteRatingTooltip", "Set Rating"), SetFavoriteRatingIcon, FUIAction() ); TSharedRef<SLevelSequenceFavoriteRating> RatingWidget = SNew(SLevelSequenceFavoriteRating) .LevelSequence(LevelSequence); RatingMenuEntry.MakeCustomWidget = UE::LevelSequenceEditorModule::Private::MakeCustomMenuWidgetDelegate( SetFavoriteRatingLabel, SetFavoriteRatingIcon, RatingWidget, HAlign_Right ); InSection.AddEntry(RatingMenuEntry); } } }))
```

<a id="sym-507535"></a>

## FLevelSequenceEditorModule::RegisterMenuExtensions::__anon377fca9a0302

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorModule.cpp, строка 185 · function

```
FLevelSequenceEditorModule::RegisterMenuExtensions::__anon377fca9a0302(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 185–187

```
185 Захват лямбды — []
186 Вызывает MenuBuilder.AddMenuEntry(FLevelSequenceEditorCommands::Get().CreateNewLevelSequenceInLevel)
```

<a id="sym-507536"></a>

## FLevelSequenceEditorModule::RegisterMenuExtensions::__anon377fca9a0402

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorModule.cpp, строка 188 · function

```
FLevelSequenceEditorModule::RegisterMenuExtensions::__anon377fca9a0402(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 188–190

```
188 Захват лямбды — []
189 Вызывает MenuBuilder.AddMenuEntry(FLevelSequenceEditorCommands::Get().CreateNewLevelSequenceWithShotsInLevel)
```

<a id="sym-507537"></a>

## FLevelSequenceEditorModule::RegisterMenuExtensions::__anon377fca9a0502

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorModule.cpp, строка 203 · function

```
FLevelSequenceEditorModule::RegisterMenuExtensions::__anon377fca9a0502(FToolMenuSection& InSection)
```

Лямбда AST · строки 203–236

```
202 Захват лямбды — [this]
204 Если (UContentBrowserAssetContextMenuContext* Context = InSection.FindContext<UContentBrowserAssetContextMenuContext>())
207   Объявляет — const TArray<FAssetData>& SelectedAssets = Context->SelectedAssets;
208   Если (SelectedAssets.Num() == 1)
210     Объявляет — const FAssetData& LevelSequenceData = SelectedAssets[0];
211     Объявляет — ULevelSequence* LevelSequence = Cast<ULevelSequence>(LevelSequenceData.GetAsset());
213     Объявляет — FText SetFavoriteRatingLabel = LOCTEXT("SetFavoriteRating", "Set Rating");
214     Объявляет — FSlateIcon SetFavoriteRatingIcon(FAppStyle::GetAppStyleSetName(), "Icons.Star");
216     Объявляет — FToolMenuEntry RatingMenuEntry = FToolMenuEntry::InitMenuEntry( "SetFavoriteRating", SetFavoriteRatingLabel, LOCTEXT("SetFavoriteRatingTooltip", "Set Rating"), SetFavoriteRatingIcon, FUIAction() );
224     Объявляет — TSharedRef<SLevelSequenceFavoriteRating> RatingWidget = SNew(SLevelSequenceFavoriteRating) .LevelSequence(LevelSequence);
227     Записывает в RatingMenuEntry.MakeCustomWidget значение UE::LevelSequenceEditorModule::Private::MakeCustomMenuWidgetDelegate( SetFavoriteRatingLabel, SetFavoriteRatingIcon, RatingWidget, HAlign_Right )
233     Вызывает InSection.AddEntry(RatingMenuEntry)
```

<a id="sym-507538"></a>

## FLevelSequenceEditorModule::RegisterPlacementModeExtensions

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorModule.cpp, строка 241 · function

```
void FLevelSequenceEditorModule::RegisterPlacementModeExtensions()
```

AST · строки 241–258

```
243 Объявляет — FPlacementCategoryInfo Info( LOCTEXT("CinematicCategoryName", "Cinematic"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "PlacementBrowser.Icons.Cinematics"), "Cinematic", TEXT("PMCinematic"), 25 );
250 Записывает в Info.ShortDisplayName значение LOCTEXT("CinematicShortCategoryName", "Cine")
252 Вызывает IPlacementModeModule::Get().RegisterPlacementCategory(Info)
253 Вызывает IPlacementModeModule::Get().RegisterPlaceableItem(Info.UniqueHandle, MakeShareable( new FPlaceableItem(nullptr, FAssetData(ACameraShakeSourceActor::StaticClass())) ))
254 Вызывает IPlacementModeModule::Get().RegisterPlaceableItem(Info.UniqueHandle, MakeShareable( new FPlaceableItem(nullptr, FAssetData(ACineCameraActor::StaticClass())) ))
255 Вызывает IPlacementModeModule::Get().RegisterPlaceableItem(Info.UniqueHandle, MakeShareable( new FPlaceableItem(nullptr, FAssetData(ACameraRig_Crane::StaticClass())) ))
256 Вызывает IPlacementModeModule::Get().RegisterPlaceableItem(Info.UniqueHandle, MakeShareable( new FPlaceableItem(nullptr, FAssetData(ACameraRig_Rail::StaticClass())) ))
257 Вызывает IPlacementModeModule::Get().RegisterPlaceableItem(Info.UniqueHandle, MakeShareable( new FPlaceableItem(nullptr, FAssetData(ALevelSequenceActor::StaticClass())) ))
```

<a id="sym-507539"></a>

## FLevelSequenceEditorModule::RegisterSettings

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorModule.cpp, строка 261 · function

```
void FLevelSequenceEditorModule::RegisterSettings()
```

AST · строки 261–280

```
263 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
265 Если (SettingsModule != nullptr)
267   Вызывает SettingsModule->RegisterSettings("Project", "Plugins", "LevelSequenceEditor", LOCTEXT("LevelSequenceEditorProjectSettingsName", "Level Sequence Editor"), LOCTEXT("LevelSequenceEditorProjectSettingsDescription", "Configure the Level Sequence Editor."), GetMutableDefault<ULevelSequenceEditorSettings>() )
273   Записывает в Settings значение USequencerSettingsContainer::GetOrCreate<USequencerSettings>(TEXT("LevelSequenceEditor"))
275   Вызывает SettingsModule->RegisterSettings("Editor", "ContentEditors", "LevelSequenceEditor", LOCTEXT("LevelSequenceEditorSettingsName", "Level Sequence Editor"), LOCTEXT("LevelSequenceEditorSettingsDescription", "Configure the look and feel of the Level Sequence Editor."), Settings)
```

<a id="sym-507540"></a>

## FLevelSequenceEditorModule::RegisterSequenceEditor

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorModule.cpp, строка 282 · function

```
void FLevelSequenceEditorModule::RegisterSequenceEditor()
```

AST · строки 282–286

```
284 Объявляет — ISequencerModule& SequencerModule = FModuleManager::LoadModuleChecked<ISequencerModule>("Sequencer");
285 Записывает в SequenceEditorHandle значение SequencerModule.RegisterSequenceEditor(ULevelSequence::StaticClass(), MakeUnique<FMovieSceneSequenceEditor_LevelSequence>())
```

<a id="sym-507541"></a>

## FLevelSequenceEditorModule::RegisterSequenceCustomizations

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorModule.cpp, строка 288 · function

```
void FLevelSequenceEditorModule::RegisterSequenceCustomizations()
```

AST · строки 288–303

```
290 Объявляет — ISequencerModule& SequencerModule = FModuleManager::LoadModuleChecked<ISequencerModule>("Sequencer");
291 Вызывает SequencerModule.GetSequencerCustomizationManager()->RegisterInstancedSequencerCustomization(ULevelSequence::StaticClass(), FOnGetSequencerCustomizationInstance::CreateLambda([this]() { UE::Sequencer::FLevelSequenceCustomization* Customization = new UE::Sequencer::FLevelSequenceCustomization(); TArray<FOnGetSequencerCustomizationInstance> CustomizationInstances; AdditionalLevelSequenceEditorCustomizations.GenerateValueArray(CustomizationInstances); for (const FOnGetSequencerCustomizationInstance& CustomizationInstance : CustomizationInstances) { Customization->AddCustomization(TUniquePtr<ISequencerCustomization>(CustomizationInstance.Execute())); } return Customization; }))
```

<a id="sym-507542"></a>

## FLevelSequenceEditorModule::RegisterSequenceCustomizations::__anon377fca9a0602

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorModule.cpp, строка 293 · function

```
FLevelSequenceEditorModule::RegisterSequenceCustomizations::__anon377fca9a0602()
```

Лямбда AST · строки 293–302

```
292 Захват лямбды — [this]
294 Объявляет — UE::Sequencer::FLevelSequenceCustomization* Customization = new UE::Sequencer::FLevelSequenceCustomization();
295 Объявляет — TArray<FOnGetSequencerCustomizationInstance> CustomizationInstances;
296 Вызывает AdditionalLevelSequenceEditorCustomizations.GenerateValueArray(CustomizationInstances)
297 Перебор — for (const FOnGetSequencerCustomizationInstance& CustomizationInstance : CustomizationInstances)
299   Вызывает Customization->AddCustomization(TUniquePtr<ISequencerCustomization>(CustomizationInstance.Execute()))
301 Возвращает Customization
```

<a id="sym-507543"></a>

## FLevelSequenceEditorModule::UnregisterEditorActorSpawner

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorModule.cpp, строка 308 · function

```
void FLevelSequenceEditorModule::UnregisterEditorActorSpawner()
```

AST · строки 308–315

```
310 Объявляет — ILevelSequenceModule* LevelSequenceModule = FModuleManager::GetModulePtr<ILevelSequenceModule>("LevelSequence");
311 Если (LevelSequenceModule)
313   Вызывает LevelSequenceModule->UnregisterObjectSpawner(EditorActorSpawnerDelegateHandle)
```

<a id="sym-507544"></a>

## FLevelSequenceEditorModule::UnregisterEditorObjectBindings

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorModule.cpp, строка 318 · function

```
void FLevelSequenceEditorModule::UnregisterEditorObjectBindings()
```

AST · строки 318–325

```
320 Объявляет — ISequencerModule* SequencerModule = FModuleManager::GetModulePtr<ISequencerModule>("Sequencer");
321 Если (SequencerModule)
323   Вызывает SequencerModule->UnRegisterEditorObjectBinding(ActorBindingDelegateHandle)
```

<a id="sym-507545"></a>

## FLevelSequenceEditorModule::UnregisterLevelEditorExtensions

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorModule.cpp, строка 328 · function

```
void FLevelSequenceEditorModule::UnregisterLevelEditorExtensions()
```

AST · строки 328–335

```
330 Объявляет — FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>("LevelEditor");
331 Если (LevelEditorModule)
333   Вызывает LevelEditorModule->UnregisterViewportType("Cinematic")
```

<a id="sym-507546"></a>

## FLevelSequenceEditorModule::UnregisterMenuExtensions

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorModule.cpp, строка 338 · function

```
void FLevelSequenceEditorModule::UnregisterMenuExtensions()
```

AST · строки 338–349

```
340 Если (FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>("LevelEditor"))
342   Вызывает LevelEditorModule->GetAllLevelEditorToolbarCinematicsMenuExtenders().Remove(CinematicsMenuExtender)
345 Записывает в CinematicsMenuExtender значение nullptr
346 Записывает в CommandList значение nullptr
348 Вызывает FLevelSequenceEditorCommands::Unregister()
```

<a id="sym-507547"></a>

## FLevelSequenceEditorModule::UnregisterPlacementModeExtensions

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorModule.cpp, строка 352 · function

```
void FLevelSequenceEditorModule::UnregisterPlacementModeExtensions()
```

AST · строки 352–358

```
354 Если (IPlacementModeModule::IsAvailable())
356   Вызывает IPlacementModeModule::Get().UnregisterPlacementCategory("Cinematic")
```

<a id="sym-507548"></a>

## FLevelSequenceEditorModule::UnregisterSettings

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorModule.cpp, строка 361 · function

```
void FLevelSequenceEditorModule::UnregisterSettings()
```

AST · строки 361–371

```
363 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
365 Если (SettingsModule != nullptr)
367   Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "LevelSequenceEditor")
369   Вызывает SettingsModule->UnregisterSettings("Editor", "ContentEditors", "LevelSequenceEditor")
```

<a id="sym-507549"></a>

## FLevelSequenceEditorModule::UnregisterSequenceEditor

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorModule.cpp, строка 373 · function

```
void FLevelSequenceEditorModule::UnregisterSequenceEditor()
```

AST · строки 373–380

```
375 Объявляет — ISequencerModule* SequencerModule = FModuleManager::GetModulePtr<ISequencerModule>("Sequencer");
376 Если (SequencerModule)
378   Вызывает SequencerModule->UnregisterSequenceEditor(SequenceEditorHandle)
```

<a id="sym-507550"></a>

## FLevelSequenceEditorModule::UnregisterSequenceCustomizations

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorModule.cpp, строка 382 · function

```
void FLevelSequenceEditorModule::UnregisterSequenceCustomizations()
```

AST · строки 382–392

```
384 Если (UObjectInitialized())
386   Объявляет — ISequencerModule* SequencerModule = FModuleManager::GetModulePtr<ISequencerModule>("Sequencer");
387   Если (SequencerModule)
389     Вызывает SequencerModule->GetSequencerCustomizationManager()->UnregisterInstancedSequencerCustomization(ULevelSequence::StaticClass())
```

<a id="sym-507551"></a>

## FLevelSequenceEditorModule::OnCreateActorInLevel

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorModule.cpp, строка 397 · function

```
void FLevelSequenceEditorModule::OnCreateActorInLevel()
```

AST · строки 397–447

```
400 Объявляет — IAssetTools& AssetTools = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools").Get();
402 Объявляет — UObject* NewAsset = nullptr;
405 Цикл — for (TObjectIterator<UClass> It ; It ; ++It)
407   Объявляет — UClass* CurrentClass = *It;
408   Если (CurrentClass->IsChildOf(UFactory::StaticClass()) && !(CurrentClass->HasAnyClassFlags(CLASS_Abstract)))
410     Объявляет — UFactory* Factory = Cast<UFactory>(CurrentClass->GetDefaultObject());
411     Если (Factory->CanCreateNew() && Factory->ImportPriority >= 0 && Factory->SupportedClass == ULevelSequence::StaticClass())
413       Записывает в NewAsset значение AssetTools.CreateAssetWithDialog(ULevelSequence::StaticClass(), Factory)
414       Выходит из ближайшего цикла или switch — break;
419 Если (!NewAsset)
421   Завершает вызов без значения
425 Объявляет — UActorFactory* ActorFactory = GEditor->FindActorFactoryForActorClass(ALevelSequenceActor::StaticClass());
426 Если (!ensure(ActorFactory))
428   Завершает вызов без значения
431 Объявляет — AActor* Actor = GEditor->UseActorFactory(ActorFactory, FAssetData(NewAsset), &FTransform::Identity);
432 Если (Actor == nullptr)
434   Завершает вызов без значения
436 Объявляет — ALevelSequenceActor* NewActor = CastChecked<ALevelSequenceActor>(Actor);
437 Если (GCurrentLevelEditingViewportClient != nullptr && GCurrentLevelEditingViewportClient->IsPerspective())
439   Вызывает GEditor->MoveActorInFrontOfCamera(*NewActor, GCurrentLevelEditingViewportClient->GetViewLocation(), GCurrentLevelEditingViewportClient->GetViewRotation().Vector())
441 Иначе
443   Вызывает GEditor->MoveViewportCamerasToActor(*NewActor, false)
446 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(NewAsset)
```

<a id="sym-507552"></a>

## FLevelSequenceEditorModule::OnCreateLevelSequenceWithShotsInLevel

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorModule.cpp, строка 450 · function

```
void FLevelSequenceEditorModule::OnCreateLevelSequenceWithShotsInLevel()
```

AST · строки 450–454

```
452 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
453 Вызывает LevelSequenceEditorHelpers::OpenLevelSequenceWithShotsDialog(LevelEditorModule.GetLevelEditorTabManager().ToSharedRef())
```

<a id="sym-507553"></a>

## FLevelSequenceEditorModule::OnLevelSequenceWithShotsCreated

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorModule.cpp, строка 456 · function

```
FOnLevelSequenceWithShotsCreated & FLevelSequenceEditorModule::OnLevelSequenceWithShotsCreated()
```

Границы Ctags · строки 456–459

```
458 Возвращает OnLevelSequenceWithShotsCreatedEvent
```

<a id="sym-507554"></a>

## FLevelSequenceEditorModule::OnComputePlaybackContext

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorModule.cpp, строка 461 · function

```
FAllowPlaybackContext & FLevelSequenceEditorModule::OnComputePlaybackContext()
```

Границы Ctags · строки 461–464

```
463 Возвращает OnComputePlaybackContextDelegate
```

<a id="sym-507555"></a>

## FLevelSequenceEditorModule::RegisterAdditionalLevelSequenceEditorCustomization

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorModule.cpp, строка 466 · function

```
FGuid FLevelSequenceEditorModule::RegisterAdditionalLevelSequenceEditorCustomization(FOnGetSequencerCustomizationInstance OnGetInstance)
```

AST · строки 466–472

```
468 Объявляет — FGuid Handle = FGuid::NewGuid();
469 Вызывает AdditionalLevelSequenceEditorCustomizations.Add(Handle, OnGetInstance)
471 Возвращает Handle
```

<a id="sym-507556"></a>

## FLevelSequenceEditorModule::UnregisterAdditionalLevelSequenceEditorCustomization

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorModule.cpp, строка 474 · function

```
void FLevelSequenceEditorModule::UnregisterAdditionalLevelSequenceEditorCustomization(FGuid InHandle)
```

Передаёт управление AdditionalLevelSequenceEditorCustomizations.Remove с аргументами InHandle. Сам вызов записан как отдельная инструкция.

AST · строки 474–477

```
476 Вызывает AdditionalLevelSequenceEditorCustomizations.Remove(InHandle)
```

<a id="sym-507557"></a>

## FLevelSequenceEditorModule::OnCreateActorBinding

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorModule.cpp, строка 479 · function

```
TSharedRef<ISequencerEditorObjectBinding> FLevelSequenceEditorModule::OnCreateActorBinding(TSharedRef<ISequencer> InSequencer)
```

AST · строки 479–482

```
481 Возвращает MakeShareable(new FLevelSequenceEditorActorBinding(InSequencer))
```

<a id="sym-507558"></a>

## FLevelSequenceEditorModule::AddReferencedObjects

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorModule.cpp, строка 485 · function

```
void FLevelSequenceEditorModule::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 485–491

```
487 Если (Settings)
489   Вызывает Collector.AddReferencedObject(Settings)
```

<a id="sym-507559"></a>

## FLevelSequenceEditorModule::GetReferencerName

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorModule.cpp, строка 493 · function

```
FString FLevelSequenceEditorModule::GetReferencerName() const
```

AST · строки 493–496

```
495 Возвращает "FLevelSequenceEditorModule"
```

<a id="sym-507560"></a>

## IMPLEMENT_MODULE

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorModule.cpp, строка 521 · prototype

```
IMPLEMENT_MODULE(FLevelSequenceEditorModule,LevelSequenceEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-507561"></a>

## DEFINE_LOG_CATEGORY

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 92 · prototype

```
DEFINE_LOG_CATEGORY(LogLevelSequenceEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-507562"></a>

## UE::Sequencer::Private::SetCreateBindingParentOverride

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 98 · prototype

```
void UE::Sequencer::Private::SetCreateBindingParentOverride(const ISequencer & InSequencer,const UObject & InObject,const FGuid & InParentBinding)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1467](symbols-0508.md#sym-507632)

<a id="sym-507563"></a>

## UE::Sequencer::FProxyObjectBindingIDPicker::FProxyObjectBindingIDPicker

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 108 · function

```
UE::Sequencer::FProxyObjectBindingIDPicker::FProxyObjectBindingIDPicker(TSharedPtr<ISequencer> InSequencer,const FGuid & InObjectBindingID,TFunction<void (FMovieSceneObjectBindingID)> InPreOnPicked=nullptr)
```

AST · строки 108–116

```
109 Инициализирует — : FMovieSceneObjectBindingIDPicker(InSequencer->GetFocusedTemplateID(), InSequencer) , ObjectBindingID(InObjectBindingID) , PreOnPicked(InPreOnPicked)
113 Вызывает Initialize()
115 Вызывает InitializeExistingBindingIDs()
```

<a id="sym-507564"></a>

## UE::Sequencer::FProxyObjectBindingIDPicker::GatherExistingBindingIDs

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 118 · function

```
void UE::Sequencer::FProxyObjectBindingIDPicker::GatherExistingBindingIDs(UMovieSceneSequence * InSequence,FMovieSceneSequenceID InSequenceID)
```

AST · строки 118–133

```
120 Если (UMovieScene* MovieScene = InSequence->GetMovieScene())
122   Цикл — for (int32 Index = 0; Index < MovieScene->GetPossessableCount(); ++Index)
124     Объявляет — FMovieScenePossessable& Possessable = MovieScene->GetPossessable(Index);
126     Если (Possessable.GetSpawnableObjectBindingID().GetGuid() == ObjectBindingID)
128       Объявляет — UE::MovieScene::FFixedObjectBindingID BindingID(Possessable.GetGuid(), InSequenceID);
129       Вызывает ExistingBindingIDs.Add(BindingID)
```

<a id="sym-507565"></a>

## UE::Sequencer::FProxyObjectBindingIDPicker::InitializeExistingBindingIDs

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 135 · function

```
void UE::Sequencer::FProxyObjectBindingIDPicker::InitializeExistingBindingIDs()
```

AST · строки 135–159

```
137 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
138 Если (!Sequencer)
140   Завершает вызов без значения
143 Объявляет — const FMovieSceneRootEvaluationTemplateInstance& RootInstance = Sequencer->GetEvaluationTemplate();
144 Объявляет — const FMovieSceneSequenceHierarchy* Hierarchy = RootInstance.GetCompiledDataManager()->FindHierarchy(RootInstance.GetCompiledDataID());
145 Если (!Hierarchy)
147   Завершает вызов без значения
150 Вызывает GatherExistingBindingIDs(Sequencer->GetRootMovieSceneSequence(), MovieSceneSequenceID::Root)
152 Перебор — for (const TTuple<FMovieSceneSequenceID, FMovieSceneSubSequenceData>& Pair : Hierarchy->AllSubSequenceData())
154   Если (UMovieSceneSequence* Sequence = Pair.Value.GetSequence())
156     Вызывает GatherExistingBindingIDs(Sequence, Pair.Key)
```

<a id="sym-507566"></a>

## UE::Sequencer::FProxyObjectBindingIDPicker::GetSequence

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 161 · function

```
UMovieSceneSequence * UE::Sequencer::FProxyObjectBindingIDPicker::GetSequence() const
```

AST · строки 161–164

```
163 Возвращает WeakSequencer.Pin() ? WeakSequencer.Pin()->GetFocusedMovieSceneSequence() : nullptr
```

<a id="sym-507567"></a>

## UE::Sequencer::FProxyObjectBindingIDPicker::SetCurrentValue

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 165 · function

```
void UE::Sequencer::FProxyObjectBindingIDPicker::SetCurrentValue(const FMovieSceneObjectBindingID & InBindingId)
```

AST · строки 165–182

```
167 Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangeBindingProxyTransaction", "Change Proxy Binding"));
169 Если (UMovieSceneSequence* Sequence = GetSequence())
171   Если (PreOnPicked)
173     Вызывает PreOnPicked(InBindingId)
176   Объявляет — FMovieScenePossessable* Possessable = Sequence->GetMovieScene()->FindPossessable(ObjectBindingID);
177   Если (Possessable)
179     Вызывает Possessable->SetSpawnableObjectBindingID(InBindingId)
```

<a id="sym-507568"></a>

## UE::Sequencer::FProxyObjectBindingIDPicker::GetCurrentValue

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 184 · function

```
FMovieSceneObjectBindingID UE::Sequencer::FProxyObjectBindingIDPicker::GetCurrentValue() const
```

AST · строки 184–195

```
186 Если (UMovieSceneSequence* Sequence = GetSequence())
188   Объявляет — FMovieScenePossessable* Possessable = Sequence->GetMovieScene()->FindPossessable(ObjectBindingID);
189   Если (Possessable)
191     Возвращает Possessable->GetSpawnableObjectBindingID()
194 Возвращает FMovieSceneObjectBindingID()
```

<a id="sym-507569"></a>

## UE::Sequencer::FProxyObjectBindingIDPicker::IsNodeAllowed

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 197 · function

```
bool UE::Sequencer::FProxyObjectBindingIDPicker::IsNodeAllowed(const TSharedPtr<FSequenceBindingNode> & Node) const
```

AST · строки 197–213

```
200 Объявляет — const UE::MovieScene::FFixedObjectBindingID &BindingID = Node->BindingID;
201 Если (BindingID.SequenceID == LocalSequenceID)
203   Возвращает false
207 Если (ExistingBindingIDs.Contains(Node->BindingID))
209   Возвращает false
212 Возвращает FMovieSceneObjectBindingIDPicker::IsNodeAllowed(Node)
```

<a id="sym-507570"></a>

## UE::LevelSequenceEditor::Private::GetTransformOrigin

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 224 · function

```
FTransform UE::LevelSequenceEditor::Private::GetTransformOrigin(TSharedRef<ISequencer> Sequencer)
```

AST · строки 224–240

```
226 Объявляет — FTransform TransformOrigin;
228 Объявляет — const IMovieScenePlaybackClient* Client = Sequencer->GetPlaybackClient();
229 Объявляет — const UObject* InstanceData = Client ? Client->GetInstanceData() : nullptr;
230 Объявляет — const IMovieSceneTransformOrigin* RawInterface = Cast<const IMovieSceneTransformOrigin>(InstanceData);
232 Объявляет — const bool bHasInterface = RawInterface || (InstanceData && InstanceData->GetClass()->ImplementsInterface(UMovieSceneTransformOrigin::StaticClass()));
233 Если (bHasInterface)
236   Записывает в TransformOrigin значение RawInterface ? RawInterface->GetTransformOrigin() : IMovieSceneTransformOrigin::Execute_BP_GetTransformOrigin(InstanceData)
239 Возвращает TransformOrigin
```

<a id="sym-507571"></a>

## FMovieSceneBindingPropertyInfoListCustomization::FMovieSceneBindingPropertyInfoListCustomization

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 247 · prototype

```
FMovieSceneBindingPropertyInfoListCustomization::FMovieSceneBindingPropertyInfoListCustomization(TWeakPtr<ISequencer> InSequencer,UMovieScene * InMovieScene,FGuid InBindingGuid,ULevelSequenceEditorSubsystem * InLevelSequenceEditorSubsystem)
```

[Разбор связанной реализации](symbols-0508.md#sym-507578)

<a id="sym-507572"></a>

## FMovieSceneBindingPropertyInfoListCustomization::MakeInstance

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 249 · prototype

```
TSharedRef<IDetailCustomization> FMovieSceneBindingPropertyInfoListCustomization::MakeInstance(TWeakPtr<ISequencer> InSequencer,UMovieScene * InMovieScene,FGuid InBindingGuid,ULevelSequenceEditorSubsystem * InLevelSequenceEditorSubsystem)
```

[Разбор связанной реализации](symbols-0508.md#sym-507579)

<a id="sym-507573"></a>

## FMovieSceneBindingPropertyInfoListCustomization::CustomizeDetails

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 250 · prototype

```
void FMovieSceneBindingPropertyInfoListCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0508.md#sym-507580)

<a id="sym-507574"></a>

## FMovieSceneBindingPropertyInfoListCustomization::OnGetConvertMenuContent

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 255 · prototype

```
TSharedRef<SWidget> FMovieSceneBindingPropertyInfoListCustomization::OnGetConvertMenuContent(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0508.md#sym-507587)

<a id="sym-507575"></a>

## FMovieSceneBindingPropertyInfoListCustomization::GenerateBindingTypePicker

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 257 · prototype

```
TSharedRef<SWidget> FMovieSceneBindingPropertyInfoListCustomization::GenerateBindingTypePicker(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0508.md#sym-507583)

<a id="sym-507576"></a>

## FMovieSceneBindingPropertyInfoListCustomization::GetBindingTypeIcon

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 258 · prototype

```
const FSlateBrush * FMovieSceneBindingPropertyInfoListCustomization::GetBindingTypeIcon() const
```

[Разбор связанной реализации](symbols-0508.md#sym-507586)

<a id="sym-507577"></a>

## FMovieSceneBindingPropertyInfoListCustomization::GetBindingTypeValueAsString

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 259 · prototype

```
FText FMovieSceneBindingPropertyInfoListCustomization::GetBindingTypeValueAsString() const
```

[Разбор связанной реализации](symbols-0508.md#sym-507585)

<a id="sym-507578"></a>

## FMovieSceneBindingPropertyInfoListCustomization::FMovieSceneBindingPropertyInfoListCustomization

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 270 · function

```
FMovieSceneBindingPropertyInfoListCustomization::FMovieSceneBindingPropertyInfoListCustomization(TWeakPtr<ISequencer> InSequencer,UMovieScene * InMovieScene,FGuid InBindingGuid,ULevelSequenceEditorSubsystem * InLevelSequenceEditorSubsystem)
```

AST · строки 270–277

```
271 Инициализирует — : SequencerPtr(InSequencer) , MovieScene(InMovieScene) , LevelSequenceEditorSubsystem(InLevelSequenceEditorSubsystem) , BindingGuid(InBindingGuid)
275 Пустое тело функции.
```

<a id="sym-507579"></a>

## FMovieSceneBindingPropertyInfoListCustomization::MakeInstance

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 279 · function

```
TSharedRef<IDetailCustomization> FMovieSceneBindingPropertyInfoListCustomization::MakeInstance(TWeakPtr<ISequencer> InSequencer,UMovieScene * InMovieScene,FGuid InBindingGuid,ULevelSequenceEditorSubsystem * InLevelSequenceEditorSubsystem)
```

AST · строки 279–282

```
281 Возвращает MakeShareable(new FMovieSceneBindingPropertyInfoListCustomization(InSequencer, InMovieScene, InBindingGuid, InLevelSequenceEditorSubsystem))
```

<a id="sym-507580"></a>

## FMovieSceneBindingPropertyInfoListCustomization::CustomizeDetails

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 284 · function

```
void FMovieSceneBindingPropertyInfoListCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 284–375

```
286 Объявляет — IDetailCategoryBuilder& SectionCategory = DetailBuilder.EditCategory("Binding Properties", FText(), ECategoryPriority::Important);
288 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
289 Вызывает DetailBuilder.GetObjectsBeingCustomized(Objects)
290 Объявляет — TSharedPtr<ISequencer> Sequencer = SequencerPtr.Pin();
292 Если (Objects.Num() > 0)
294   Записывает в BindingList значение Cast<UMovieSceneBindingPropertyInfoList>(Objects[0].Get())
295   Если (BindingList)
297     Если (Sequencer.IsValid())
299       Объявляет — UMovieSceneSequence* Sequence = MovieScene->GetTypedOuter<UMovieSceneSequence>();
300       Если (BindingList->Bindings.Num() > 0)
303         Объявляет — bool bShowConvert = true;
304         Если (FMovieScenePossessable* Possessable = MovieScene->FindPossessable(BindingGuid))
306           Если (Possessable && Possessable->GetParent().IsValid())
308             Записывает в bShowConvert значение false
311         Объявляет — bool bHasBoundObject = false;
312         Объявляет — TArray<UObject*> BoundObjects = MovieSceneHelpers::GetBoundObjects(Sequencer->GetFocusedTemplateID(), BindingGuid, Sequencer->GetSharedPlaybackState(), 0);
313         Перебор — for (UObject* BoundObject : BoundObjects)
315           Если (BoundObject)
317             Записывает в bHasBoundObject значение true
318             Выходит из ближайшего цикла или switch — break;
322         Объявляет — FDetailWidgetRow& BindingTypeRow = SectionCategory.AddCustomRow(FText::GetEmpty());
323         Операция — BindingTypeRow.NameContent() [ SNew(STextBlock) .Text(LOCTEXT("BindingPropertyType", "Binding Type")) .ToolTipText(LOCTEXT("BindingPropertyType_Tooltip", "The type of binding for this object binding track entry")) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
330         Операция — BindingTypeRow.ValueContent() [ SNew(SComboButton) .OnGetMenuContent(FOnGetContent::CreateLambda([this, &DetailBuilder]() { return GenerateBindingTypePicker(DetailBuilder);})) .ContentPadding(0.0f) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SImage) .Image(this, &FMovieSceneBindingPropertyInfoListCustomization::GetBindingTypeIcon) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &FMovieSceneBindingPropertyInfoListCustomization::GetBindingTypeValueAsString) ] ] .IsEnabled(!bHasBoundObject) ]
357         Если (bShowConvert && bHasBoundObject)
359           Объявляет — FDetailWidgetRow& ConvertToRow = SectionCategory.AddCustomRow(LOCTEXT("ConvertBindingTo", "Convert Binding(s) To..."));
360           Операция — ConvertToRow.WholeRowContent() [ SNew(SComboButton) .OnGetMenuContent(FOnGetContent::CreateLambda([this, &DetailBuilder]() { return OnGetConvertMenuContent(DetailBuilder); })) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButton") .ButtonContent() [ SNew(STextBlock).Text(LOCTEXT("ConvertBindingTo", "Convert Binding(s) To...")) ] ]
```

<a id="sym-507581"></a>

## FMovieSceneBindingPropertyInfoListCustomization::CustomizeDetails::__anonc00161c30102

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 333 · function

```
FMovieSceneBindingPropertyInfoListCustomization::CustomizeDetails::__anonc00161c30102()
```

Лямбда AST · строки 333–333

```
333 Захват лямбды — [this, &DetailBuilder]
333 Возвращает GenerateBindingTypePicker(DetailBuilder)
```

<a id="sym-507582"></a>

## FMovieSceneBindingPropertyInfoListCustomization::CustomizeDetails::__anonc00161c30202

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 363 · function

```
FMovieSceneBindingPropertyInfoListCustomization::CustomizeDetails::__anonc00161c30202()
```

Лямбда AST · строки 363–363

```
363 Захват лямбды — [this, &DetailBuilder]
363 Возвращает OnGetConvertMenuContent(DetailBuilder)
```

<a id="sym-507583"></a>

## FMovieSceneBindingPropertyInfoListCustomization::GenerateBindingTypePicker

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 377 · function

```
TSharedRef<SWidget> FMovieSceneBindingPropertyInfoListCustomization::GenerateBindingTypePicker(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 377–402

```
379 Объявляет — FMenuBuilder MenuBuilder(true, nullptr, nullptr, true);
380 Если (SequencerPtr.IsValid())
382   Объявляет — TSharedRef<ISequencer> Sequencer = SequencerPtr.Pin().ToSharedRef();
384   Объявляет — TArray<FSequencerChangeBindingInfo> Bindings;
385   Цикл — for (int32 BindingIndex = 0; BindingIndex < BindingList->Bindings.Num(); ++BindingIndex)
387     Вызывает Bindings.Add({ BindingGuid, BindingIndex })
389   Вызывает LevelSequenceEditorSubsystem->AddChangeBindingTypeMenu(MenuBuilder, Sequencer, Bindings, false, [this, &DetailBuilder]() { if (TSharedPtr<IDetailsView> DetailsView = DetailBuilder.GetDetailsViewSharedPtr()) { if (TSharedPtr<ISequencer> Sequencer = SequencerPtr.Pin()) { LevelSequenceEditorSubsystem->RefreshBindingDetails(Sequencer.ToSharedRef(), DetailsView.Get(), BindingGuid); LevelSequenceEditorSubsystem->OnFinishedChangingLocators(FPropertyChangedEvent(nullptr), Sequencer.ToSharedRef(), DetailsView.ToSharedRef(), BindingGuid); } } })
401 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-507584"></a>

## FMovieSceneBindingPropertyInfoListCustomization::GenerateBindingTypePicker::__anonc00161c30302

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 390 · function

```
FMovieSceneBindingPropertyInfoListCustomization::GenerateBindingTypePicker::__anonc00161c30302()
```

Лямбда AST · строки 390–399

```
389 Захват лямбды — [this, &DetailBuilder]
391 Если (TSharedPtr<IDetailsView> DetailsView = DetailBuilder.GetDetailsViewSharedPtr())
393   Если (TSharedPtr<ISequencer> Sequencer = SequencerPtr.Pin())
395     Вызывает LevelSequenceEditorSubsystem->RefreshBindingDetails(Sequencer.ToSharedRef(), DetailsView.Get(), BindingGuid)
396     Вызывает LevelSequenceEditorSubsystem->OnFinishedChangingLocators(FPropertyChangedEvent(nullptr), Sequencer.ToSharedRef(), DetailsView.ToSharedRef(), BindingGuid)
```

<a id="sym-507585"></a>

## FMovieSceneBindingPropertyInfoListCustomization::GetBindingTypeValueAsString

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 404 · function

```
FText FMovieSceneBindingPropertyInfoListCustomization::GetBindingTypeValueAsString() const
```

AST · строки 404–428

```
406 Объявляет — TSharedPtr<ISequencer> Sequencer = SequencerPtr.Pin();
407 Если (BindingList)
409   Если (Sequencer.IsValid())
411     Объявляет — UMovieSceneSequence* Sequence = MovieScene->GetTypedOuter<UMovieSceneSequence>();
412     Если (BindingList->Bindings.Num() > 0)
415       Если (!BindingList->Bindings[0].CustomBinding)
418         Возвращает LOCTEXT("BindingType_Possessable", "Possessable")
420       Иначе
422         Возвращает BindingList->Bindings[0].CustomBinding->GetBindingTypePrettyName()
427 Возвращает FText()
```

<a id="sym-507586"></a>

## FMovieSceneBindingPropertyInfoListCustomization::GetBindingTypeIcon

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 430 · function

```
const FSlateBrush * FMovieSceneBindingPropertyInfoListCustomization::GetBindingTypeIcon() const
```

AST · строки 430–455

```
432 Объявляет — TSharedPtr<ISequencer> Sequencer = SequencerPtr.Pin();
433 Если (BindingList)
435   Если (Sequencer.IsValid())
437     Объявляет — UMovieSceneSequence* Sequence = MovieScene->GetTypedOuter<UMovieSceneSequence>();
438     Если (BindingList->Bindings.Num() > 0)
441       Если (!BindingList->Bindings[0].CustomBinding)
444         Возвращает nullptr
446       Иначе
448         Возвращает BindingList->Bindings[0].CustomBinding->GetBindingTrackCustomIconOverlay().GetIcon()
454 Возвращает nullptr
```

<a id="sym-507587"></a>

## FMovieSceneBindingPropertyInfoListCustomization::OnGetConvertMenuContent

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 457 · function

```
TSharedRef<SWidget> FMovieSceneBindingPropertyInfoListCustomization::OnGetConvertMenuContent(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 457–483

```
459 Объявляет — FMenuBuilder MenuBuilder(true, nullptr, nullptr, true);
462 Если (SequencerPtr.IsValid() && BindingList)
464   Объявляет — TSharedRef<ISequencer> Sequencer = SequencerPtr.Pin().ToSharedRef();
465   Объявляет — TArray<FSequencerChangeBindingInfo> Bindings;
466   Цикл — for (int32 BindingIndex = 0; BindingIndex < BindingList->Bindings.Num(); ++BindingIndex)
468     Вызывает Bindings.Add({ BindingGuid, BindingIndex })
471   Вызывает LevelSequenceEditorSubsystem->AddChangeBindingTypeMenu(MenuBuilder, Sequencer, Bindings, true, [this, &DetailBuilder]() { if (TSharedPtr<IDetailsView> DetailsView = DetailBuilder.GetDetailsViewSharedPtr()) { if (TSharedPtr<ISequencer> Sequencer = SequencerPtr.Pin()) { LevelSequenceEditorSubsystem->RefreshBindingDetails(Sequencer.ToSharedRef(), DetailsView.Get(), BindingGuid); } } })
482 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-507588"></a>

## FMovieSceneBindingPropertyInfoListCustomization::OnGetConvertMenuContent::__anonc00161c30402

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 472 · function

```
FMovieSceneBindingPropertyInfoListCustomization::OnGetConvertMenuContent::__anonc00161c30402()
```

Лямбда AST · строки 472–480

```
471 Захват лямбды — [this, &DetailBuilder]
473 Если (TSharedPtr<IDetailsView> DetailsView = DetailBuilder.GetDetailsViewSharedPtr())
475   Если (TSharedPtr<ISequencer> Sequencer = SequencerPtr.Pin())
477     Вызывает LevelSequenceEditorSubsystem->RefreshBindingDetails(Sequencer.ToSharedRef(), DetailsView.Get(), BindingGuid)
```

<a id="sym-507589"></a>

## FMovieSceneBindingPropertyInfoDetailCustomization::FMovieSceneBindingPropertyInfoDetailCustomization

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 489 · prototype

```
FMovieSceneBindingPropertyInfoDetailCustomization::FMovieSceneBindingPropertyInfoDetailCustomization(TWeakPtr<ISequencer> InSequencer,UMovieScene * InMovieScene,FGuid InBindingGuid,ULevelSequenceEditorSubsystem * InLevelSequenceEditorSubsystem)
```

[Разбор связанной реализации](symbols-0508.md#sym-507593)

<a id="sym-507590"></a>

## FMovieSceneBindingPropertyInfoDetailCustomization::CustomizeHeader

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 492 · prototype

```
void FMovieSceneBindingPropertyInfoDetailCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0508.md#sym-507594)

Комментарий исходника

```
Begin IDetailCustomization interface
```

<a id="sym-507591"></a>

## FMovieSceneBindingPropertyInfoDetailCustomization::CustomizeChildren

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 493 · prototype

```
void FMovieSceneBindingPropertyInfoDetailCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0508.md#sym-507595)

<a id="sym-507592"></a>

## FMovieSceneBindingPropertyInfoDetailCustomization::OnGetChangeClassMenuContent

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 498 · prototype

```
TSharedRef<SWidget> FMovieSceneBindingPropertyInfoDetailCustomization::OnGetChangeClassMenuContent(IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0508.md#sym-507598)

<a id="sym-507593"></a>

## FMovieSceneBindingPropertyInfoDetailCustomization::FMovieSceneBindingPropertyInfoDetailCustomization

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 510 · function

```
FMovieSceneBindingPropertyInfoDetailCustomization::FMovieSceneBindingPropertyInfoDetailCustomization(TWeakPtr<ISequencer> InSequencer,UMovieScene * InMovieScene,FGuid InBindingGuid,ULevelSequenceEditorSubsystem * InLevelSequenceEditorSubsystem)
```

AST · строки 510–517

```
511 Инициализирует — : SequencerPtr(InSequencer) , MovieScene(InMovieScene) , LevelSequenceEditorSubsystem(InLevelSequenceEditorSubsystem) , BindingGuid(InBindingGuid)
515 Пустое тело функции.
```

<a id="sym-507594"></a>

## FMovieSceneBindingPropertyInfoDetailCustomization::CustomizeHeader

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 519 · function

```
void FMovieSceneBindingPropertyInfoDetailCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 519–533

```
521 Вызывает HeaderRow.ShouldAutoExpand(true)
523 Операция — HeaderRow.NameContent() [ InStructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ InStructPropertyHandle->CreatePropertyValueWidget() ]
532 Записывает в StructPropertyHandle значение InStructPropertyHandle
```

<a id="sym-507595"></a>

## FMovieSceneBindingPropertyInfoDetailCustomization::CustomizeChildren

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 535 · function

```
void FMovieSceneBindingPropertyInfoDetailCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 535–637

```
537 Объявляет — TSharedPtr<ISequencer> Sequencer = SequencerPtr.Pin();
538 Если (Sequencer.IsValid() && InStructPropertyHandle->IsValidHandle())
540   Объявляет — UMovieSceneSequence* Sequence = MovieScene->GetTypedOuter<UMovieSceneSequence>();
541   Объявляет — TArray<void*> StructPtrs;
542   Вызывает StructPropertyHandle->AccessRawData(StructPtrs)
543   Объявляет — FMovieSceneBindingPropertyInfo* BindingPropertyInfo = (StructPtrs.Num() == 1) ? reinterpret_cast<FMovieSceneBindingPropertyInfo*>(StructPtrs[0]) : nullptr;
544   Если (BindingPropertyInfo)
546     Записывает в BindingIndex значение InStructPropertyHandle->GetArrayIndex()
549     Если (MovieSceneHelpers::SupportsObjectTemplate(Sequence, BindingGuid, Sequencer->GetSharedPlaybackState(), BindingIndex))
551       Объявляет — FDetailWidgetRow& ChangeClassRow = StructBuilder.AddCustomRow(LOCTEXT("ChangeClass", "Change Class..."));
552       Операция — ChangeClassRow.WholeRowContent() [ SNew(SComboButton) .OnGetMenuContent(FOnGetContent::CreateLambda([this, &StructBuilder, &CustomizationUtils]() { return OnGetChangeClassMenuContent(StructBuilder, CustomizationUtils); })) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButton") .ButtonContent() [ SNew(STextBlock).Text(LOCTEXT("ChangeClass", "Change Class...")) ] ]
564       Объявляет — FDetailWidgetRow& SaveDefaultStateRow = StructBuilder.AddCustomRow(LOCTEXT("SaveDefaultState", "Save Default State"));
565       Операция — SaveDefaultStateRow.WholeRowContent() [ SNew(SButton) .Text(LOCTEXT("SaveDefaultState", "Save Default State")) .ToolTipText(LOCTEXT("SaveDefaultState_Tooltip", "Save the current state of this spawnable as default properties")) .OnClicked_Lambda([this]() { TSharedPtr<ISequencer> Sequencer = SequencerPtr.Pin(); if (Sequencer.IsValid()) { Sequencer->GetSpawnRegister().SaveDefaultSpawnableState(BindingGuid, BindingIndex, Sequencer->GetFocusedTemplateID(), Sequencer->GetSharedPlaybackState()); } return FReply::Handled(); }) ]
582     Если (!BindingPropertyInfo->CustomBinding)
584       Объявляет — FMovieScenePossessable* Possessable = Sequence->GetMovieScene()->FindPossessable(BindingGuid);
585       Если (Possessable && Possessable->GetSpawnableObjectBindingID().IsValid())
587         Записывает в ProxyPicker значение MakeShared<UE::Sequencer::FProxyObjectBindingIDPicker>(Sequencer, this->BindingGuid)
589         Операция — StructBuilder.AddCustomRow(FText()) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("ProxyLabel", "Proxy Binding")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SComboButton) .OnGetMenuContent(ProxyPicker.ToSharedRef(), &UE::Sequencer::FProxyObjectBindingIDPicker::GetPickerMenu) .ContentPadding(FMargin(4.0, 2.0)) .ButtonContent() [ ProxyPicker->GetCurrentItemWidget( SNew(STextBlock) .Font(CustomizationUtils.GetRegularFont()) ) ] ]
610       Иначе
613         Объявляет — TSharedPtr<IPropertyHandle> LocatorProperty = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMovieSceneBindingPropertyInfo, Locator));
614         Если (LocatorProperty.IsValid())
616           Вызывает StructBuilder.AddProperty(LocatorProperty.ToSharedRef())
620     Иначе
623       Объявляет — TSharedPtr<IPropertyHandle> CustomBindingProperty = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMovieSceneBindingPropertyInfo, CustomBinding));
624       Если (CustomBindingProperty.IsValid())
626         Операция — StructBuilder.AddProperty(CustomBindingProperty.ToSharedRef()).CustomWidget(true) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("BindingProperties", "Binding Properties")) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
```

<a id="sym-507596"></a>

## FMovieSceneBindingPropertyInfoDetailCustomization::CustomizeChildren::__anonc00161c30502

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 555 · function

```
FMovieSceneBindingPropertyInfoDetailCustomization::CustomizeChildren::__anonc00161c30502()
```

Лямбда AST · строки 555–555

```
555 Захват лямбды — [this, &StructBuilder, &CustomizationUtils]
555 Возвращает OnGetChangeClassMenuContent(StructBuilder, CustomizationUtils)
```

<a id="sym-507597"></a>

## FMovieSceneBindingPropertyInfoDetailCustomization::CustomizeChildren::__anonc00161c30602

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 571 · function

```
FMovieSceneBindingPropertyInfoDetailCustomization::CustomizeChildren::__anonc00161c30602()
```

Лямбда AST · строки 571–578

```
570 Захват лямбды — [this]
572 Объявляет — TSharedPtr<ISequencer> Sequencer = SequencerPtr.Pin();
573 Если (Sequencer.IsValid())
575   Вызывает Sequencer->GetSpawnRegister().SaveDefaultSpawnableState(BindingGuid, BindingIndex, Sequencer->GetFocusedTemplateID(), Sequencer->GetSharedPlaybackState())
577 Возвращает FReply::Handled()
```

<a id="sym-507598"></a>

## FMovieSceneBindingPropertyInfoDetailCustomization::OnGetChangeClassMenuContent

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 640 · function

```
TSharedRef<SWidget> FMovieSceneBindingPropertyInfoDetailCustomization::OnGetChangeClassMenuContent(IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 640–662

```
642 Объявляет — FMenuBuilder MenuBuilder(true, nullptr, nullptr, true);
644 Объявляет — TSharedPtr<ISequencer> Sequencer = SequencerPtr.Pin();
645 Если (Sequencer.IsValid() && StructPropertyHandle->IsValidHandle())
647   Объявляет — TArray<FSequencerChangeBindingInfo> Bindings;
648   Вызывает Bindings.Add(FSequencerChangeBindingInfo(BindingGuid, BindingIndex))
650   Вызывает FSequencerUtilities::AddChangeClassMenu(MenuBuilder, Sequencer.ToSharedRef(), Bindings, [this, &StructBuilder, &CustomizationUtils]() { if (TSharedPtr<IDetailsView> DetailsView = StructBuilder.GetParentCategory().GetParentLayout().GetDetailsViewSharedPtr()) { if (TSharedPtr<ISequencer> Sequencer = SequencerPtr.Pin()) { LevelSequenceEditorSubsystem->RefreshBindingDetails(Sequencer.ToSharedRef(), DetailsView.Get(), BindingGuid); } } })
661 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-507599"></a>

## FMovieSceneBindingPropertyInfoDetailCustomization::OnGetChangeClassMenuContent::__anonc00161c30702

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 651 · function

```
FMovieSceneBindingPropertyInfoDetailCustomization::OnGetChangeClassMenuContent::__anonc00161c30702()
```

Лямбда AST · строки 651–659

```
650 Захват лямбды — [this, &StructBuilder, &CustomizationUtils]
652 Если (TSharedPtr<IDetailsView> DetailsView = StructBuilder.GetParentCategory().GetParentLayout().GetDetailsViewSharedPtr())
654   Если (TSharedPtr<ISequencer> Sequencer = SequencerPtr.Pin())
656     Вызывает LevelSequenceEditorSubsystem->RefreshBindingDetails(Sequencer.ToSharedRef(), DetailsView.Get(), BindingGuid)
```

<a id="sym-507600"></a>

## ULevelSequenceEditorSubsystem::Initialize

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 664 · function

```
void ULevelSequenceEditorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 664–703

```
666 Вызывает UE_LOGF(LogLevelSequenceEditor, Log, "LevelSequenceEditor subsystem initialized.")
668 Объявляет — ISequencerModule& SequencerModule = FModuleManager::Get().LoadModuleChecked<ISequencerModule>("Sequencer");
669 Записывает в OnSequencerCreatedHandle значение SequencerModule.RegisterOnSequencerCreated(FOnSequencerCreated::FDelegate::CreateUObject(this, &ULevelSequenceEditorSubsystem::OnSequencerCreated))
672 Записывает в RebindComponentMenuExtender значение MakeShareable(new FExtender)
673 Вызывает RebindComponentMenuExtender->AddMenuExtension("Possessable", EExtensionHook::First, nullptr, FMenuExtensionDelegate::CreateLambda([this](FMenuBuilder& MenuBuilder) { // Only add menu entries where the focused sequence is a ULevelSequence if (!GetActiveSequencer()) { return; } TArray<FName> ComponentNames; GetRebindComponentNames(ComponentNames); if (ComponentNames.Num() > 0) { FFormatNamedArguments Args; MenuBuilder.AddSubMenu( FText::Format(LOCTEXT("RebindComponent", "Rebind Component"), Args), FText::Format(LOCTEXT("RebindComponentTooltip", "Rebind component by moving the tracks from one component to another component."), Args), FNewMenuDelegate::CreateLambda([this](FMenuBuilder& SubMenuBuilder) { RebindComponentMenu(SubMenuBuilder); })); } }))
692 Вызывает SequencerModule.GetObjectBindingContextMenuExtensibilityManager()->AddExtender(RebindComponentMenuExtender)
694 Записывает в SidebarMenuExtender значение MakeShared<FExtender>()
696 Вызывает SidebarMenuExtender->AddMenuExtension(TEXT("TrackRowMetadata"), EExtensionHook::First, nullptr, FMenuExtensionDelegate::CreateLambda([this](FMenuBuilder& MenuBuilder) { AddTrackRowMetadataMenu(MenuBuilder); }))
702 Вызывает SequencerModule.GetSidebarExtensibilityManager()->AddExtender(SidebarMenuExtender)
```

<a id="sym-507601"></a>

## ULevelSequenceEditorSubsystem::Initialize::__anonc00161c30802

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 673 · function

```
ULevelSequenceEditorSubsystem::Initialize::__anonc00161c30802(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 673–690

```
673 Захват лямбды — [this]
675 Если (!GetActiveSequencer())
677   Завершает вызов без значения
680 Объявляет — TArray<FName> ComponentNames;
681 Вызывает GetRebindComponentNames(ComponentNames)
682 Если (ComponentNames.Num() > 0)
684   Объявляет — FFormatNamedArguments Args;
685   Вызывает MenuBuilder.AddSubMenu( FText::Format(LOCTEXT("RebindComponent", "Rebind Component"), Args), FText::Format(LOCTEXT("RebindComponentTooltip", "Rebind component by moving the tracks from one component to another component."), Args), FNewMenuDelegate::CreateLambda([this](FMenuBuilder& SubMenuBuilder) { RebindComponentMenu(SubMenuBuilder); }))
```

<a id="sym-507602"></a>

## ULevelSequenceEditorSubsystem::Initialize::__anonc00161c30802::__anonc00161c30902

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 688 · function

```
ULevelSequenceEditorSubsystem::Initialize::__anonc00161c30802::__anonc00161c30902(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 688–688

```
688 Захват лямбды — [this]
688 Вызывает RebindComponentMenu(SubMenuBuilder)
```

<a id="sym-507603"></a>

## ULevelSequenceEditorSubsystem::Initialize::__anonc00161c30a02

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 698 · function

```
ULevelSequenceEditorSubsystem::Initialize::__anonc00161c30a02(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 698–700

```
697 Захват лямбды — [this]
699 Вызывает AddTrackRowMetadataMenu(MenuBuilder)
```

<a id="sym-507604"></a>

## ULevelSequenceEditorSubsystem::Deinitialize

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 705 · function

```
void ULevelSequenceEditorSubsystem::Deinitialize()
```

AST · строки 705–722

```
707 Вызывает UE_LOGF(LogLevelSequenceEditor, Log, "LevelSequenceEditor subsystem deinitialized.")
709 Объявляет — ISequencerModule* SequencerModulePtr = FModuleManager::Get().GetModulePtr<ISequencerModule>("Sequencer");
710 Если (SequencerModulePtr)
712   Вызывает SequencerModulePtr->UnregisterOnSequencerCreated(OnSequencerCreatedHandle)
715 Вызывает BindingPropertyInfoLists.Empty()
716 Вызывает TrackRowMetadataHelperList.Empty()
717 Если (FSlateApplication::IsInitialized())
719   Вызывает FSlateApplication::Get().OnMenuBeingDestroyed().RemoveAll(this)
```

<a id="sym-507605"></a>

## ULevelSequenceEditorSubsystem::OnSequencerCreated

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 724 · function

```
void ULevelSequenceEditorSubsystem::OnSequencerCreated(TSharedRef<ISequencer> InSequencer)
```

AST · строки 724–741

```
726 Вызывает UE_LOGF(LogLevelSequenceEditor, VeryVerbose, "ULevelSequenceEditorSubsystem::OnSequencerCreated")
728 Вызывает Sequencers.Add(TWeakPtr<ISequencer>(InSequencer))
729 Вызывает InSequencer->OnCloseEvent().AddUObject(this, &ULevelSequenceEditorSubsystem::OnSequencerClosed)
731 Вызывает CreatePlaybackDelegates(InSequencer)
734 Объявляет — UMovieSceneBindingPropertyInfoList* BindingPropertyInfoList = GetBindingPropertyInfoList(InSequencer);
735 Если (!BindingPropertyInfoList)
737   Объявляет — UMovieSceneBindingPropertyInfoList* NewBindingPropertyInfoList = NewObject<UMovieSceneBindingPropertyInfoList>(this);
738   Записывает в NewBindingPropertyInfoList->Sequencer значение InSequencer
739   Вызывает BindingPropertyInfoLists.Add(NewBindingPropertyInfoList)
```

<a id="sym-507606"></a>

## ULevelSequenceEditorSubsystem::OnSequencerClosed

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 743 · function

```
void ULevelSequenceEditorSubsystem::OnSequencerClosed(TSharedRef<ISequencer> InSequencer)
```

AST · строки 743–763

```
745 Объявляет — const uint32 IndexToRemove = BindingPropertyInfoLists.IndexOfByPredicate([InSequencer](const TObjectPtr<UMovieSceneBindingPropertyInfoList>& List) { return List->Sequencer == InSequencer; });
746 Если (IndexToRemove != INDEX_NONE)
748   Вызывает BindingPropertyInfoLists.RemoveAt(IndexToRemove)
751 Если (FSequencerPlaybackDelegateHandles* Handles = SequencerPlaybackDelegateHandles.Find(InSequencer))
753   Вызывает InSequencer->OnGlobalTimeChanged().Remove(Handles->GlobalTimeChanged)
754   Вызывает InSequencer->OnPlayEvent().Remove(Handles->PlayEvent)
755   Вызывает InSequencer->OnStopEvent().Remove(Handles->StopEvent)
756   Вызывает InSequencer->OnRecordEvent().Remove(Handles->RecordEvent)
757   Вызывает InSequencer->OnBeginScrubbingEvent().Remove(Handles->BeginScrubbing)
758   Вызывает InSequencer->OnEndScrubbingEvent().Remove(Handles->EndScrubbing)
759   Вызывает SequencerPlaybackDelegateHandles.Remove(InSequencer)
762 Вызывает TrackRowMetadataHelperList.Empty()
```

<a id="sym-507607"></a>

## ULevelSequenceEditorSubsystem::OnSequencerClosed::__anonc00161c30b02

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 745 · function

```
ULevelSequenceEditorSubsystem::OnSequencerClosed::__anonc00161c30b02(const TObjectPtr<UMovieSceneBindingPropertyInfoList>& List)
```

Лямбда AST · строки 745–745

```
745 Захват лямбды — [InSequencer]
745 Возвращает List->Sequencer == InSequencer
```

<a id="sym-507608"></a>

## ULevelSequenceEditorSubsystem::CreatePlaybackDelegates

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 765 · function

```
void ULevelSequenceEditorSubsystem::CreatePlaybackDelegates(TSharedRef<ISequencer> InSequencer)
```

AST · строки 765–775

```
767 Объявляет — FSequencerPlaybackDelegateHandles Handles;
768 Записывает в Handles.GlobalTimeChanged значение InSequencer->OnGlobalTimeChanged().AddUObject(this, &ULevelSequenceEditorSubsystem::HandleGlobalTimeChanged)
769 Записывает в Handles.PlayEvent значение InSequencer->OnPlayEvent().AddUObject(this, &ULevelSequenceEditorSubsystem::HandlePlayEvent)
770 Записывает в Handles.StopEvent значение InSequencer->OnStopEvent().AddUObject(this, &ULevelSequenceEditorSubsystem::HandleStopEvent)
771 Записывает в Handles.RecordEvent значение InSequencer->OnRecordEvent().AddUObject(this, &ULevelSequenceEditorSubsystem::HandleRecordEvent)
772 Записывает в Handles.BeginScrubbing значение InSequencer->OnBeginScrubbingEvent().AddUObject(this, &ULevelSequenceEditorSubsystem::HandleBeginScrubbingEvent)
773 Записывает в Handles.EndScrubbing значение InSequencer->OnEndScrubbingEvent().AddUObject(this, &ULevelSequenceEditorSubsystem::HandleEndScrubbingEvent)
774 Вызывает SequencerPlaybackDelegateHandles.Add(InSequencer, Handles)
```

<a id="sym-507609"></a>

## ULevelSequenceEditorSubsystem::HandleGlobalTimeChanged

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 777 · function

```
void ULevelSequenceEditorSubsystem::HandleGlobalTimeChanged()
```

Передаёт управление OnGlobalTimeChanged.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 777–780

```
779 Вызывает OnGlobalTimeChanged.Broadcast()
```

<a id="sym-507610"></a>

## ULevelSequenceEditorSubsystem::HandlePlayEvent

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 782 · function

```
void ULevelSequenceEditorSubsystem::HandlePlayEvent()
```

Передаёт управление OnPlayEvent.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 782–785

```
784 Вызывает OnPlayEvent.Broadcast()
```

<a id="sym-507611"></a>

## ULevelSequenceEditorSubsystem::HandleStopEvent

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 787 · function

```
void ULevelSequenceEditorSubsystem::HandleStopEvent()
```

Передаёт управление OnStopEvent.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 787–790

```
789 Вызывает OnStopEvent.Broadcast()
```

<a id="sym-507612"></a>

## ULevelSequenceEditorSubsystem::HandleRecordEvent

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 791 · function

```
void ULevelSequenceEditorSubsystem::HandleRecordEvent()
```

Передаёт управление OnRecordEvent.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 791–794

```
793 Вызывает OnRecordEvent.Broadcast()
```

<a id="sym-507613"></a>

## ULevelSequenceEditorSubsystem::HandleBeginScrubbingEvent

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 795 · function

```
void ULevelSequenceEditorSubsystem::HandleBeginScrubbingEvent()
```

Передаёт управление OnBeginScrubbingEvent.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 795–798

```
797 Вызывает OnBeginScrubbingEvent.Broadcast()
```

<a id="sym-507614"></a>

## ULevelSequenceEditorSubsystem::HandleEndScrubbingEvent

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 800 · function

```
void ULevelSequenceEditorSubsystem::HandleEndScrubbingEvent()
```

Передаёт управление OnEndScrubbingEvent.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 800–803

```
802 Вызывает OnEndScrubbingEvent.Broadcast()
```

<a id="sym-507615"></a>

## ULevelSequenceEditorSubsystem::AddBindingDetailCustomizations

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 805 · function

```
void ULevelSequenceEditorSubsystem::AddBindingDetailCustomizations(TSharedRef<IDetailsView> DetailsView,TSharedPtr<ISequencer> ActiveSequencer,FGuid BindingGuid)
```

AST · строки 805–828

```
808 Если (ActiveSequencer.IsValid())
810   Объявляет — UMovieSceneSequence* Sequence = ActiveSequencer->GetFocusedMovieSceneSequence();
811   Объявляет — UMovieScene* MovieScene = Sequence ? Sequence->GetMovieScene() : nullptr;
812   Если (MovieScene)
814     Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
816     Вызывает DetailsView->RegisterInstancedCustomPropertyLayout(UMovieSceneBindingPropertyInfoList::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FMovieSceneBindingPropertyInfoListCustomization::MakeInstance, ActiveSequencer.ToWeakPtr(), MovieScene, BindingGuid, this))
818     Вызывает DetailsView->RegisterInstancedCustomPropertyTypeLayout(FMovieSceneBindingPropertyInfo::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateLambda([](TWeakPtr<ISequencer> InSequencer, UMovieScene* InMovieScene, FGuid InBindingGuid, ULevelSequenceEditorSubsystem* LevelSequenceEditorSubsystem) { return MakeShared<FMovieSceneBindingPropertyInfoDetailCustomization>(InSequencer, InMovieScene, InBindingGuid, LevelSequenceEditorSubsystem); }, ActiveSequencer.ToWeakPtr(), MovieScene, BindingGuid, this))
823     Вызывает DetailsView->RegisterInstancedCustomPropertyTypeLayout(FMovieSceneDynamicBinding::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FMovieSceneDynamicBindingCustomization::MakeInstance, MovieScene, BindingGuid, 0))
825     Вызывает DetailsView->RegisterInstancedCustomPropertyLayout(UMovieSceneSpawnableActorBinding::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FMovieSceneSpawnableActorBindingBaseCustomization::MakeInstance, ActiveSequencer.ToWeakPtr(), MovieScene, BindingGuid))
```

<a id="sym-507616"></a>

## ULevelSequenceEditorSubsystem::AddBindingDetailCustomizations::__anonc00161c30c02

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 819 · function

```
ULevelSequenceEditorSubsystem::AddBindingDetailCustomizations::__anonc00161c30c02(TWeakPtr<ISequencer> InSequencer, UMovieScene* InMovieScene, FGuid InBindingGuid, ULevelSequenceEditorSubsystem* LevelSequenceEditorSubsystem)
```

Лямбда AST · строки 819–821

```
818 Захват лямбды — []
820 Возвращает MakeShared<FMovieSceneBindingPropertyInfoDetailCustomization>(InSequencer, InMovieScene, InBindingGuid, LevelSequenceEditorSubsystem)
```

<a id="sym-507617"></a>

## ULevelSequenceEditorSubsystem::AddTrackRowMetadataCustomizations

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 830 · function

```
void ULevelSequenceEditorSubsystem::AddTrackRowMetadataCustomizations(TSharedRef<IDetailsView> DetailsView,TSharedPtr<ISequencer> ActiveSequencer,UMovieSceneSequence * Sequence)
```

AST · строки 830–845

```
832 Если (ActiveSequencer.IsValid())
834   Объявляет — UMovieScene* MovieScene = Sequence ? Sequence->GetMovieScene() : nullptr;
835   Если (MovieScene)
838     Вызывает DetailsView->RegisterInstancedCustomPropertyTypeLayout("MovieSceneConditionContainer", FOnGetPropertyTypeCustomizationInstance::CreateLambda([Sequence, WeakSequencer=ActiveSequencer.ToWeakPtr()]() { return FMovieSceneConditionCustomization::MakeInstance(Sequence, WeakSequencer); }))
841     Вызывает DetailsView->RegisterInstancedCustomPropertyTypeLayout("MovieSceneDirectorBlueprintConditionData", FOnGetPropertyTypeCustomizationInstance::CreateLambda([=]() { return FMovieSceneDirectorBlueprintConditionCustomization::MakeInstance(MovieScene); }))
```

<a id="sym-507618"></a>

## ULevelSequenceEditorSubsystem::AddTrackRowMetadataCustomizations::__anonc00161c30d02

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 838 · function

```
ULevelSequenceEditorSubsystem::AddTrackRowMetadataCustomizations::__anonc00161c30d02()
```

Лямбда AST · строки 838–839

```
838 Захват лямбды — [Sequence, WeakSequencer=ActiveSequencer.ToWeakPtr()]
839 Возвращает FMovieSceneConditionCustomization::MakeInstance(Sequence, WeakSequencer)
```

<a id="sym-507619"></a>

## ULevelSequenceEditorSubsystem::AddTrackRowMetadataCustomizations::__anonc00161c30e02

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 841 · function

```
ULevelSequenceEditorSubsystem::AddTrackRowMetadataCustomizations::__anonc00161c30e02()
```

Лямбда AST · строки 841–842

```
841 Захват лямбды — [=]
842 Возвращает FMovieSceneDirectorBlueprintConditionCustomization::MakeInstance(MovieScene)
```

<a id="sym-507620"></a>

## ULevelSequenceEditorSubsystem::OnTrackRowMetadataMenuBeingDestroyed

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 847 · function

```
void ULevelSequenceEditorSubsystem::OnTrackRowMetadataMenuBeingDestroyed(const TSharedRef<IMenu> & Menu,TSharedRef<IDetailsView> DetailsView)
```

AST · строки 847–862

```
849 Объявляет — TSharedPtr<SWidget> ContentWidget = Menu->GetContent();
850 Объявляет — TSharedPtr<SWidget> ParentWidget = DetailsView;
851 Цикл с условием — while (ParentWidget)
853   Если (ParentWidget == ContentWidget)
856     Вызывает TrackRowMetadataHelperList.Empty()
857     Вызывает FSlateApplication::Get().OnMenuBeingDestroyed().RemoveAll(this)
858     Выходит из ближайшего цикла или switch — break;
860   Записывает в ParentWidget значение ParentWidget->GetParentWidget()
```

<a id="sym-507621"></a>

## ULevelSequenceEditorSubsystem::GetActiveSequencer

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 864 · function

```
TSharedPtr<ISequencer> ULevelSequenceEditorSubsystem::GetActiveSequencer()
```

AST · строки 864–879

```
866 Перебор — for (TWeakPtr<ISequencer> Ptr : Sequencers)
868   Если (Ptr.IsValid())
870     Объявляет — UMovieSceneSequence* Sequence = Ptr.Pin()->GetFocusedMovieSceneSequence();
871     Если (Sequence && Sequence->IsA<ULevelSequence>())
873       Возвращает Ptr.Pin()
878 Возвращает nullptr
```

<a id="sym-507622"></a>

## ULevelSequenceEditorSubsystem::GetScriptingLayer

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 881 · function

```
USequencerModuleScriptingLayer * ULevelSequenceEditorSubsystem::GetScriptingLayer()
```

AST · строки 881–889

```
883 Объявляет — TSharedPtr<ISequencer> Sequencer = GetActiveSequencer();
884 Если (Sequencer)
886   Возвращает Cast<USequencerModuleScriptingLayer>(Sequencer->GetViewModel()->GetScriptingLayer())
888 Возвращает nullptr
```

<a id="sym-507623"></a>

## ULevelSequenceEditorSubsystem::GetCurveEditor

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 891 · function

```
USequencerCurveEditorObject * ULevelSequenceEditorSubsystem::GetCurveEditor()
```

AST · строки 891–911

```
893 Объявляет — TObjectPtr<USequencerCurveEditorObject> CurveEditorObject;
894 Объявляет — TSharedPtr<ISequencer> Sequencer = GetActiveSequencer();
895 Если (Sequencer)
897   Объявляет — TObjectPtr<USequencerCurveEditorObject> *ExistingCurveEditorObject = CurveEditorObjects.Find(Sequencer);
898   Если (ExistingCurveEditorObject)
900     Записывает в CurveEditorObject значение *ExistingCurveEditorObject
902   Иначе
904     Записывает в CurveEditorObject значение NewObject<USequencerCurveEditorObject>(this)
905     Вызывает CurveEditorObject->SetSequencer(Sequencer)
906     Вызывает CurveEditorObjects.Add(Sequencer, CurveEditorObject)
907     Вызывает CurveEditorArray.Add(CurveEditorObject)
910 Возвращает CurveEditorObject
```

<a id="sym-507624"></a>

## ULevelSequenceEditorSubsystem::AddDefaultTracksForActor

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 913 · function

```
void ULevelSequenceEditorSubsystem::AddDefaultTracksForActor(TSharedRef<ISequencer> InSequencer,AActor & Actor,const FGuid Binding)
```

AST · строки 913–1578

```
915 Объявляет — static bool bReentrantUpdate = false;
916 Если (bReentrantUpdate)
918   Завершает вызов без значения
921 Объявляет — TGuardValue<bool> ReentrancyGuard(bReentrantUpdate, true);
924 Объявляет — UMovieSceneSequence* Sequence = InSequencer->GetFocusedMovieSceneSequence();
926 Если (Sequence == nullptr)
928   Завершает вызов без значения
931 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
933 Если (MovieScene == nullptr)
935   Завершает вызов без значения
943 Объявляет — auto CreateDefaultTrackSection = [&InSequencer, &Actor](UMovieSceneTrack* InNewTrack, UObject* InComponent) { // Track class permissions can deny track creation. (UMovieScene::IsTrackClassAllowed) if (!InNewTrack) { return; } #if WITH_EDITORONLY_DATA if (!InNewTrack->SupportsDefaultSections()) { return; } #endif UMovieSceneSection* NewSection; if (InNewTrack->GetAllSections().Num() > 0) { NewSection = InNewTrack->GetAllSections()[0]; } else { NewSection = InNewTrack->CreateNewSection(); InNewTrack->AddSection(*NewSection); } // @todo sequencer: hack: setting defaults for transform tracks if (InNewTrack->IsA(UMovieScene3DTransformTrack::StaticClass()) && InSequencer->GetAutoSetTrackDefaults()) { auto TransformSection = Cast<UMovieScene3DTransformSection>(NewSection); FTransform Transform = Actor.GetTransform(); if (USceneComponent* SceneComponent = Cast<USceneComponent>(InComponent)) { Transform = SceneComponent->GetRelativeTransform(); if (!SceneComponent->GetAttachParent()) { Transform *= UE::LevelSequenceEditor::Private::GetTransformOrigin(InSequencer).Inverse(); } } FVector Location = Transform.GetTranslation(); FRotator Rotation = Transform.GetRotation().Rotator(); FVector Scale = Transform.GetScale3D(); TArrayView<FMovieSceneDoubleChannel*> DoubleChannels = TransformSection->GetChannelProxy().GetChannels<FMovieSceneDoubleChannel>(); DoubleChannels[0]->SetDefault(Location.X); DoubleChannels[1]->SetDefault(Location.Y); DoubleChannels[2]->SetDefault(Location.Z); DoubleChannels[3]->SetDefault(Rotation.Euler().X); DoubleChannels[4]->SetDefault(Rotation.Euler().Y); DoubleChannels[5]->SetDefault(Rotation.Euler().Z); DoubleChannels[6]->SetDefault(Scale.X); DoubleChannels[7]->SetDefault(Scale.Y); DoubleChannels[8]->SetDefault(Scale.Z); } if (InSequencer->GetInfiniteKeyAreas()) { NewSection->SetRange(TRange<FFrameNumber>::All()); } };
1010 Объявляет — TMap<FObjectKey, FGuid> CachedPropertyOwnerBindings;
1011 Объявляет — TSet<FObjectKey> KnownMissingPropertyOwnerBindings;
1013 Объявляет — auto GetCachedComponentBinding = [&InSequencer, &CachedPropertyOwnerBindings, &KnownMissingPropertyOwnerBindings] (UObject* const InPropertyOwner, const bool bInCreateHandleIfMissing) -> FGuid { const FObjectKey OwnerKey(InPropertyOwner); if (const FGuid* const CachedBinding = CachedPropertyOwnerBindings.Find(OwnerKey)) { return *CachedBinding; } if (!bInCreateHandleIfMissing && KnownMissingPropertyOwnerBindings.Contains(OwnerKey)) { return FGuid(); } const FGuid ComponentBinding = InSequencer->GetHandleToObject(InPropertyOwner, bInCreateHandleIfMissing); if (ComponentBinding.IsValid()) { CachedPropertyOwnerBindings.Add(OwnerKey, ComponentBinding); KnownMissingPropertyOwnerBindings.Remove(OwnerKey); } else if (!bInCreateHandleIfMissing) { KnownMissingPropertyOwnerBindings.Add(OwnerKey); } return ComponentBinding; };
1041 Объявляет — auto FindExistingChildComponentBinding = [&InSequencer, MovieScene](const FGuid& InParentBinding, UObject* const InPropertyOwner) -> FGuid { if (!InParentBinding.IsValid() || !InPropertyOwner) { return FGuid(); } for (int32 PossessableIndex = 0; PossessableIndex < MovieScene->GetPossessableCount(); ++PossessableIndex) { const FMovieScenePossessable& Possessable = MovieScene->GetPossessable(PossessableIndex); if (Possessable.GetParent() != InParentBinding) { continue; } const FGuid CandidateGuid = Possessable.GetGuid(); for (const TWeakObjectPtr<>& WeakBoundObject : InSequencer->FindObjectsInCurrentSequence(CandidateGuid)) { if (WeakBoundObject.Get() == InPropertyOwner) { return CandidateGuid; } } } return FGuid(); };
1069 Объявляет — auto FindPropertyTrackByPath = [MovieScene](const FGuid& InBinding, const FString& InPropertyPath) -> UMovieScenePropertyTrack* { if (!InBinding.IsValid()) { return nullptr; } const TArray<UMovieSceneTrack*> PropertyTracks = MovieScene->FindTracks(UMovieScenePropertyTrack::StaticClass(), InBinding, NAME_None); for (UMovieSceneTrack* const Track : PropertyTracks) { UMovieScenePropertyTrack* const PropertyTrack = Cast<UMovieScenePropertyTrack>(Track); if (PropertyTrack && PropertyTrack->GetPropertyPath() == InPropertyPath) { return PropertyTrack; } } return nullptr; };
1089 Объявляет — auto ResolvePropertyTrackClass = [](const FProperty* const InLeafProperty , const UE::MovieScene::FPropertyDefinition* const InPropertyDefinition) -> TSubclassOf<UMovieSceneTrack> { if (!InLeafProperty) { return nullptr; } const FString& MetaSequencerTrackClass = InLeafProperty->GetMetaData(TEXT("SequencerTrackClass")); if (!MetaSequencerTrackClass.IsEmpty()) { UClass* MetaClass = UClass::TryFindTypeSlow<UClass>(MetaSequencerTrackClass); if (!MetaClass) { MetaClass = LoadObject<UClass>(nullptr, *MetaSequencerTrackClass); } if (MetaClass) { return MetaClass; } } if (InPropertyDefinition && InPropertyDefinition->TraitsInstance) { if (const TSubclassOf<UMovieSceneTrack> TrackType = InPropertyDefinition->TraitsInstance->GetTrackClass(InLeafProperty)) { return TrackType; } } return InPropertyDefinition ? InPropertyDefinition->DefaultTrackType : nullptr; };
1122 Объявляет — auto FindMatchingPropertyDefinition = [](const FProperty* InProperty) -> const UE::MovieScene::FPropertyDefinition* { if (!InProperty) { return nullptr; } const UE::MovieScene::FPropertyRegistry& PropertyRegistry = UE::MovieScene::FBuiltInComponentTypes::Get()->PropertyRegistry; for (const UE::MovieScene::FPropertyDefinition& PropertyDefinition : PropertyRegistry.GetProperties()) { if (PropertyDefinition.DefaultTrackType && PropertyDefinition.Handler->SupportsProperty(PropertyDefinition, *InProperty)) { return &PropertyDefinition; } } return nullptr; };
1141 Объявляет — auto TryDirectKeyNumericProperty = [&InSequencer, &CreateDefaultTrackSection](UMovieScenePropertyTrack* const InPropertyTrack , UObject* const InPropertyOwner, const TSharedRef<FPropertyPath>& InPropertyPath) -> bool { if (!InPropertyTrack || !InPropertyOwner || !InPropertyPath->IsValid() || InPropertyPath->GetNumProperties() <= 0) { return false; } const void* PropertyContainer = InPropertyOwner; for (int32 PropertyIndex = 0; PropertyIndex < InPropertyPath->GetNumProperties() - 1; ++PropertyIndex) { const FPropertyInfo& PropertyInfo = InPropertyPath->GetPropertyInfo(PropertyIndex); const FProperty* const CurrentProperty = PropertyInfo.Property.Get(); if (!CurrentProperty || PropertyInfo.ArrayIndex != INDEX_NONE) { return false; } if (const FStructProperty* const StructProperty = CastField<FStructProperty>(CurrentProperty)) { PropertyContainer = StructProperty->ContainerPtrToValuePtr<void>(PropertyContainer); } else if (const FObjectProperty* const ObjectProperty = CastField<FObjectProperty>(CurrentProperty)) { const void* const ObjectValuePtr = ObjectProperty->ContainerPtrToValuePtr<void>(PropertyContainer); UObject* const ObjectValue = ObjectProperty->GetObjectPropertyValue(ObjectValuePtr); if (!ObjectValue) { return false; } PropertyContainer = ObjectValue; } else { return false; } } const FPropertyInfo& LeafPropertyInfo = InPropertyPath->GetLeafMostProperty(); const FProperty* const LeafProperty = LeafPropertyInfo.Property.Get(); if (!LeafProperty) { return false; } if (LeafPropertyInfo.ArrayIndex != INDEX_NONE) { return false; } const FFrameNumber KeyTime = InSequencer->GetLocalTime().Time.FrameNumber; UMovieSceneSection* SectionToKey = InPropertyTrack->GetSectionToKey(); if (!SectionToKey) { float Weight = 1.f; SectionToKey = InPropertyTrack->FindOrExtendSection(KeyTime, Weight); } if (!SectionToKey && InPropertyTrack->GetAllSections().IsEmpty()) { CreateDefaultTrackSection(InPropertyTrack, InPropertyOwner); SectionToKey = InPropertyTrack->GetAllSections().Num() > 0 ? InPropertyTrack->GetAllSections()[0] : nullptr; } if (!SectionToKey) { return false; } SectionToKey->Modify(); const void* const LeafValuePtr = LeafProperty->ContainerPtrToValuePtr<void>(PropertyContainer); if (!LeafValuePtr) { return false; } if (const FFloatProperty* const FloatProperty = CastField<FFloatProperty>(LeafProperty)) { const float Value = FloatProperty->GetPropertyValue(LeafValuePtr); if (UMovieSceneFloatSection* const FloatSection = Cast<UMovieSceneFloatSection>(SectionToKey)) { FloatSection->GetChannel().GetData().UpdateOrAddKey(KeyTime, FMovieSceneFloatValue(Value)); return true; } if (UMovieSceneDoubleSection* const DoubleSection = Cast<UMovieSceneDoubleSection>(SectionToKey)) { DoubleSection->GetChannel().GetData().UpdateOrAddKey(KeyTime, FMovieSceneDoubleValue(Value)); return true; } } else if (const FDoubleProperty* const DoubleProperty = CastField<FDoubleProperty>(LeafProperty)) { const double Value = DoubleProperty->GetPropertyValue(LeafValuePtr); if (UMovieSceneDoubleSection* const DoubleSection = Cast<UMovieSceneDoubleSection>(SectionToKey)) { DoubleSection->GetChannel().GetData().UpdateOrAddKey(KeyTime, FMovieSceneDoubleValue(Value)); return true; } } return false; };
1245 Перебор — for (const FLevelSequenceTrackSettings& TrackSettings : GetDefault<ULevelSequenceEditorSettings>()->TrackSettings)
1247   Объявляет — UClass* MatchingActorClass = TrackSettings.MatchingActorClass.ResolveClass();
1249   Если ((MatchingActorClass == nullptr) || !Actor.IsA(MatchingActorClass))
1251     Переходит к следующей итерации — continue;
1255   Перебор — for (const FSoftClassPath& DefaultTrack : TrackSettings.DefaultTracks)
1257     Объявляет — UClass* TrackClass = DefaultTrack.ResolveClass();
1260     Перебор — for (const FLevelSequenceTrackSettings& ExcludeTrackSettings : GetDefault<ULevelSequenceEditorSettings>()->TrackSettings)
1262       Объявляет — UClass* ExcludeMatchingActorClass = ExcludeTrackSettings.MatchingActorClass.ResolveClass();
1264       Если ((ExcludeMatchingActorClass == nullptr) || !Actor.IsA(ExcludeMatchingActorClass))
1266         Переходит к следующей итерации — continue;
1269       Перебор — for (const FSoftClassPath& ExcludeDefaultTrack : ExcludeTrackSettings.ExcludeDefaultTracks)
1271         Если (ExcludeDefaultTrack == DefaultTrack)
1273           Записывает в TrackClass значение nullptr
1274           Выходит из ближайшего цикла или switch — break;
1279     Если (TrackClass != nullptr)
1281       Объявляет — UMovieSceneTrack* NewTrack = MovieScene->FindTrack(TrackClass, Binding);
1282       Если (!NewTrack)
1284         Записывает в NewTrack значение MovieScene->AddTrack(TrackClass, Binding)
1285         Вызывает CreateDefaultTrackSection(NewTrack, Actor.GetRootComponent())
1291   Объявляет — TMap<UObject*, TArray<FString> > ExcludePropertyTracksMap;
1292   Перебор — for (const FLevelSequenceTrackSettings& ExcludeTrackSettings : GetDefault<ULevelSequenceEditorSettings>()->TrackSettings)
1294     Объявляет — UClass* ExcludeMatchingActorClass = ExcludeTrackSettings.MatchingActorClass.ResolveClass();
1296     Если ((ExcludeMatchingActorClass == nullptr) || !Actor.IsA(ExcludeMatchingActorClass))
1298       Переходит к следующей итерации — continue;
1301     Перебор — for (const FLevelSequencePropertyTrackSettings& PropertyTrackSettings : ExcludeTrackSettings.ExcludeDefaultPropertyTracks)
1303       Объявляет — UObject* PropertyOwner = &Actor;
1306       Объявляет — TArray<FString> ComponentNames;
1307       Вызывает PropertyTrackSettings.ComponentPath.ParseIntoArray(ComponentNames, TEXT("."))
1309       Перебор — for (const FString& ComponentName : ComponentNames)
1311         Записывает в PropertyOwner значение FindObjectFast<UObject>(PropertyOwner, *ComponentName)
1313         Если (PropertyOwner == nullptr)
1315           Переходит к следующей итерации — continue;
1319       Если (PropertyOwner)
1321         Объявляет — TArray<FString> PropertyNames;
1322         Вызывает PropertyTrackSettings.PropertyPath.ParseIntoArray(PropertyNames, TEXT("."))
1323         Вызывает ExcludePropertyTracksMap.FindOrAdd(PropertyOwner).Append(PropertyNames)
1329   Перебор — for (const FLevelSequencePropertyTrackSettings& PropertyTrackSettings : TrackSettings.DefaultPropertyTracks)
1331     Объявляет — TSharedRef<FPropertyPath> PropertyPath = FPropertyPath::CreateEmpty();
1332     Объявляет — UObject* PropertyOwner = &Actor;
1335     Объявляет — TArray<FString> ComponentNames;
1336     Вызывает PropertyTrackSettings.ComponentPath.ParseIntoArray(ComponentNames, TEXT("."))
1338     Перебор — for (const FString& ComponentName : ComponentNames)
1340       Записывает в PropertyOwner значение FindObjectFast<UObject>(PropertyOwner, *ComponentName)
1342       Если (PropertyOwner == nullptr)
1344         Завершает вызов без значения
1348     Объявляет — UStruct* PropertyOwnerClass = PropertyOwner->GetClass();
1351     Объявляет — TArray<FString> PropertyNames;
1352     Вызывает PropertyTrackSettings.PropertyPath.ParseIntoArray(PropertyNames, TEXT("."))
1354     Объявляет — bool bReplaceWithTransformTrack = false;
1355     Перебор — for (const FString& PropertyName : PropertyNames)
1358       Если (ExcludePropertyTracksMap.Contains(PropertyOwner) && ExcludePropertyTracksMap[PropertyOwner].Contains(PropertyName))
1360         Записывает в PropertyPath значение FPropertyPath::CreateEmpty()
1361         Выходит из ближайшего цикла или switch — break;
1364       Объявляет — FProperty* Property = PropertyOwnerClass->FindPropertyByName(*PropertyName);
1366       Если (Property != nullptr)
1368         Вызывает PropertyPath->AddProperty(FPropertyInfo(Property))
1371         Если (PropertyOwner->IsA(USceneComponent::StaticClass()) && (PropertyName == TEXT("RelativeLocation") || PropertyName == TEXT("RelativeRotation") || PropertyName == TEXT("RelativeScale3D")))
1374           Записывает в bReplaceWithTransformTrack значение true
1375           Выходит из ближайшего цикла или switch — break;
1379       Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>(Property);
1381       Если (StructProperty != nullptr)
1383         Записывает в PropertyOwnerClass значение StructProperty->Struct
1384         Переходит к следующей итерации — continue;
1387       Объявляет — FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property);
1389       Если (ObjectProperty != nullptr)
1391         Записывает в PropertyOwnerClass значение ObjectProperty->PropertyClass
1392         Переходит к следующей итерации — continue;
1395       Выходит из ближайшего цикла или switch — break;
1398     Если (!bReplaceWithTransformTrack && !PropertyPath->IsValid())
1400       Переходит к следующей итерации — continue;
1403     Объявляет — FGuid ComponentBinding;
1405     Объявляет — const FObjectKey PropertyOwnerKey(PropertyOwner);
1406     Если (PropertyOwner == &Actor && Binding.IsValid())
1408       Записывает в ComponentBinding значение Binding
1409       Вызывает CachedPropertyOwnerBindings.Add(PropertyOwnerKey, ComponentBinding)
1411     Иначе
1411       Если (const FGuid* CachedBinding = CachedPropertyOwnerBindings.Find(PropertyOwnerKey))
1413         Записывает в ComponentBinding значение *CachedBinding
1415       Иначе
1415         Если (KnownMissingPropertyOwnerBindings.Contains(PropertyOwnerKey))
1417           Вызывает ComponentBinding.Invalidate()
1419         Иначе
1419           Если (PropertyOwner->IsA<UActorComponent>())
1422             Вызывает KnownMissingPropertyOwnerBindings.Add(PropertyOwnerKey)
1423             Вызывает ComponentBinding.Invalidate()
1425           Иначе
1427             Записывает в ComponentBinding значение GetCachedComponentBinding(PropertyOwner, /*bInCreateHandleIfMissing=*/false)
1430     Объявляет — auto EnsurePropertyOwnerBinding = [&ComponentBinding, &Binding, &Actor, PropertyOwner, MovieScene , &FindExistingChildComponentBinding, &CachedPropertyOwnerBindings , &KnownMissingPropertyOwnerBindings, &InSequencer]() -> bool { if (ComponentBinding.IsValid()) { return true; } UE::Sequencer::FCreateBindingParams CreateBindingParams; CreateBindingParams.bSetupDefaults = false; FGuid ParentBindingToApply; if (Binding.IsValid()) { if (const UActorComponent* const PropertyOwnerComponent = Cast<UActorComponent>(PropertyOwner)) { if (PropertyOwnerComponent->GetOwner() == &Actor) { ComponentBinding = FindExistingChildComponentBinding(Binding, PropertyOwner); if (ComponentBinding.IsValid()) { CachedPropertyOwnerBindings.Add(FObjectKey(PropertyOwner), ComponentBinding); KnownMissingPropertyOwnerBindings.Remove(FObjectKey(PropertyOwner)); } else { ParentBindingToApply = Binding; } } } } if (!ComponentBinding.IsValid()) { if (ParentBindingToApply.IsValid()) { UE::Sequencer::Private::SetCreateBindingParentOverride(*InSequencer, *PropertyOwner, ParentBindingToApply); } ComponentBinding = InSequencer->CreateBinding(*PropertyOwner, CreateBindingParams); } if (ComponentBinding.IsValid()) { CachedPropertyOwnerBindings.Add(FObjectKey(PropertyOwner), ComponentBinding); KnownMissingPropertyOwnerBindings.Remove(FObjectKey(PropertyOwner)); } return ComponentBinding.IsValid(); };
1482     Если (bReplaceWithTransformTrack)
1484       Если (!EnsurePropertyOwnerBinding())
1486         Переходит к следующей итерации — continue;
1489       Объявляет — UClass* TrackClass = UMovieScene3DTransformTrack::StaticClass();
1490       Объявляет — UMovieSceneTrack* NewTrack = MovieScene->FindTrack(TrackClass, ComponentBinding);
1491       Если (!NewTrack)
1493         Записывает в NewTrack значение MovieScene->AddTrack(TrackClass, ComponentBinding)
1494         Вызывает CreateDefaultTrackSection(NewTrack, PropertyOwner)
1496       Переходит к следующей итерации — continue;
1499     Объявляет — const bool bCanKeyProperty = InSequencer->CanKeyProperty(FCanKeyPropertyParams(PropertyOwner->GetClass(), *PropertyPath));
1500     Если (!bCanKeyProperty)
1502       Переходит к следующей итерации — continue;
1505     Объявляет — UMovieScenePropertyTrack* ExistingPropertyTrack = FindPropertyTrackByPath(ComponentBinding, PropertyTrackSettings.PropertyPath);
1507     Если (ExistingPropertyTrack)
1509       Вызывает TryDirectKeyNumericProperty(ExistingPropertyTrack, PropertyOwner, PropertyPath)
1510       Переходит к следующей итерации — continue;
1513     Если (!ComponentBinding.IsValid())
1515       Если (!EnsurePropertyOwnerBinding())
1517         Переходит к следующей итерации — continue;
1520       Записывает в ExistingPropertyTrack значение FindPropertyTrackByPath(ComponentBinding, PropertyTrackSettings.PropertyPath)
1523     Если (ExistingPropertyTrack)
1525       Вызывает TryDirectKeyNumericProperty(ExistingPropertyTrack, PropertyOwner, PropertyPath)
1526       Переходит к следующей итерации — continue;
1529     Если (!ComponentBinding.IsValid())
1531       Переходит к следующей итерации — continue;
1534     Объявляет — const FProperty* const LeafProperty = PropertyPath->IsValid() ? PropertyPath->GetLeafMostProperty().Property.Get() : nullptr;
1535     Объявляет — const UE::MovieScene::FPropertyDefinition* const PropertyDefinition = FindMatchingPropertyDefinition(LeafProperty);
1536     Если (!ExistingPropertyTrack)
1538       Объявляет — TSubclassOf<UMovieSceneTrack> PropertyTrackClass = ResolvePropertyTrackClass(LeafProperty, PropertyDefinition);
1539       Если (PropertyTrackClass && PropertyTrackClass->IsChildOf(UMovieScenePropertyTrack::StaticClass()))
1541         Объявляет — UMovieSceneTrack* const AddedTrack = MovieScene->AddTrack(PropertyTrackClass, ComponentBinding);
1542         Если (UMovieScenePropertyTrack* const NewPropertyTrack = Cast<UMovieScenePropertyTrack>(AddedTrack))
1544           Если (LeafProperty)
1546             Вызывает NewPropertyTrack->SetPropertyNameAndPath(LeafProperty->GetFName(), PropertyTrackSettings.PropertyPath)
1547             Если (!PropertyDefinition || !PropertyDefinition->TraitsInstance || !PropertyDefinition->TraitsInstance->InitializeTrackFromProperty(NewPropertyTrack, LeafProperty))
1549               Вызывает NewPropertyTrack->InitializeFromProperty(LeafProperty, PropertyDefinition)
1552           Вызывает CreateDefaultTrackSection(NewPropertyTrack, PropertyOwner)
1557     Объявляет — UMovieScenePropertyTrack* PropertyTrackToKey = ExistingPropertyTrack;
1558     Если (!PropertyTrackToKey)
1560       Записывает в PropertyTrackToKey значение FindPropertyTrackByPath(ComponentBinding, PropertyTrackSettings.PropertyPath)
1563     Объявляет — const bool bKeyedDirectly = TryDirectKeyNumericProperty(PropertyTrackToKey, PropertyOwner, PropertyPath);
1564     Если (bKeyedDirectly)
1566       Переходит к следующей итерации — continue;
1570     Объявляет — FKeyPropertyParams KeyPropertyParams(TArrayBuilder<UObject*>().Add(PropertyOwner), *PropertyPath, ESequencerKeyMode::ManualKey);
1571     Вызывает InSequencer->KeyProperty(KeyPropertyParams)
1576 Объявляет — ILevelSequenceModule& LevelSequenceModule = FModuleManager::LoadModuleChecked<ILevelSequenceModule>("LevelSequence");
1577 Вызывает LevelSequenceModule.OnNewActorTrackAdded().Broadcast(Actor, Binding, InSequencer)
```

<a id="sym-507625"></a>

## ULevelSequenceEditorSubsystem::AddDefaultTracksForActor::__anonc00161c30f02

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 944 · function

```
ULevelSequenceEditorSubsystem::AddDefaultTracksForActor::__anonc00161c30f02(UMovieSceneTrack* InNewTrack, UObject* InComponent)
```

Лямбда AST · строки 944–1008

```
943 Захват лямбды — [&InSequencer, &Actor]
946 Если (!InNewTrack)
948   Завершает вызов без значения
951 Ветка препроцессора — #if WITH_EDITORONLY_DATA
952   Если (!InNewTrack->SupportsDefaultSections())
954     Завершает вызов без значения
958 Объявляет — UMovieSceneSection* NewSection;
959 Если (InNewTrack->GetAllSections().Num() > 0)
961   Записывает в NewSection значение InNewTrack->GetAllSections()[0]
963 Иначе
965   Записывает в NewSection значение InNewTrack->CreateNewSection()
966   Вызывает InNewTrack->AddSection(*NewSection)
970 Если (InNewTrack->IsA(UMovieScene3DTransformTrack::StaticClass()) && InSequencer->GetAutoSetTrackDefaults())
972   Объявляет — auto TransformSection = Cast<UMovieScene3DTransformSection>(NewSection);
974   Объявляет — FTransform Transform = Actor.GetTransform();
976   Если (USceneComponent* SceneComponent = Cast<USceneComponent>(InComponent))
978     Записывает в Transform значение SceneComponent->GetRelativeTransform()
980     Если (!SceneComponent->GetAttachParent())
982       Обновляет Transform операцией *= с UE::LevelSequenceEditor::Private::GetTransformOrigin(InSequencer).Inverse()
986   Объявляет — FVector Location = Transform.GetTranslation();
987   Объявляет — FRotator Rotation = Transform.GetRotation().Rotator();
988   Объявляет — FVector Scale = Transform.GetScale3D();
990   Объявляет — TArrayView<FMovieSceneDoubleChannel*> DoubleChannels = TransformSection->GetChannelProxy().GetChannels<FMovieSceneDoubleChannel>();
991   Вызывает DoubleChannels[0]->SetDefault(Location.X)
992   Вызывает DoubleChannels[1]->SetDefault(Location.Y)
993   Вызывает DoubleChannels[2]->SetDefault(Location.Z)
995   Вызывает DoubleChannels[3]->SetDefault(Rotation.Euler().X)
996   Вызывает DoubleChannels[4]->SetDefault(Rotation.Euler().Y)
997   Вызывает DoubleChannels[5]->SetDefault(Rotation.Euler().Z)
999   Вызывает DoubleChannels[6]->SetDefault(Scale.X)
1000   Вызывает DoubleChannels[7]->SetDefault(Scale.Y)
1001   Вызывает DoubleChannels[8]->SetDefault(Scale.Z)
1004 Если (InSequencer->GetInfiniteKeyAreas())
1006   Вызывает NewSection->SetRange(TRange<FFrameNumber>::All())
```

<a id="sym-507626"></a>

## ULevelSequenceEditorSubsystem::AddDefaultTracksForActor::__anonc00161c31002

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 1015 · function

```
FGuid ULevelSequenceEditorSubsystem::AddDefaultTracksForActor::__anonc00161c31002(UObject* const InPropertyOwner, const bool bInCreateHandleIfMissing)
```

Лямбда AST · строки 1015–1039

```
1013 Захват лямбды — [&InSequencer, &CachedPropertyOwnerBindings, &KnownMissingPropertyOwnerBindings]
1016 Объявляет — const FObjectKey OwnerKey(InPropertyOwner);
1017 Если (const FGuid* const CachedBinding = CachedPropertyOwnerBindings.Find(OwnerKey))
1019   Возвращает *CachedBinding
1022 Если (!bInCreateHandleIfMissing && KnownMissingPropertyOwnerBindings.Contains(OwnerKey))
1024   Возвращает FGuid()
1027 Объявляет — const FGuid ComponentBinding = InSequencer->GetHandleToObject(InPropertyOwner, bInCreateHandleIfMissing);
1028 Если (ComponentBinding.IsValid())
1030   Вызывает CachedPropertyOwnerBindings.Add(OwnerKey, ComponentBinding)
1031   Вызывает KnownMissingPropertyOwnerBindings.Remove(OwnerKey)
1033 Иначе
1033   Если (!bInCreateHandleIfMissing)
1035     Вызывает KnownMissingPropertyOwnerBindings.Add(OwnerKey)
1038 Возвращает ComponentBinding
```

<a id="sym-507627"></a>

## ULevelSequenceEditorSubsystem::AddDefaultTracksForActor::__anonc00161c31102

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 1042 · function

```
FGuid ULevelSequenceEditorSubsystem::AddDefaultTracksForActor::__anonc00161c31102(const FGuid& InParentBinding, UObject* const InPropertyOwner)
```

Лямбда AST · строки 1042–1067

```
1041 Захват лямбды — [&InSequencer, MovieScene]
1043 Если (!InParentBinding.IsValid() || !InPropertyOwner)
1045   Возвращает FGuid()
1048 Цикл — for (int32 PossessableIndex = 0; PossessableIndex < MovieScene->GetPossessableCount(); ++PossessableIndex)
1050   Объявляет — const FMovieScenePossessable& Possessable = MovieScene->GetPossessable(PossessableIndex);
1051   Если (Possessable.GetParent() != InParentBinding)
1053     Переходит к следующей итерации — continue;
1056   Объявляет — const FGuid CandidateGuid = Possessable.GetGuid();
1057   Перебор — for (const TWeakObjectPtr<>& WeakBoundObject : InSequencer->FindObjectsInCurrentSequence(CandidateGuid))
1059     Если (WeakBoundObject.Get() == InPropertyOwner)
1061       Возвращает CandidateGuid
1066 Возвращает FGuid()
```

<a id="sym-507628"></a>

## ULevelSequenceEditorSubsystem::AddDefaultTracksForActor::__anonc00161c31202

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 1070 · function

```
UMovieScenePropertyTrack * ULevelSequenceEditorSubsystem::AddDefaultTracksForActor::__anonc00161c31202(const FGuid& InBinding, const FString& InPropertyPath)
```

Лямбда AST · строки 1070–1087

```
1069 Захват лямбды — [MovieScene]
1071 Если (!InBinding.IsValid())
1073   Возвращает nullptr
1076 Объявляет — const TArray<UMovieSceneTrack*> PropertyTracks = MovieScene->FindTracks(UMovieScenePropertyTrack::StaticClass(), InBinding, NAME_None);
1077 Перебор — for (UMovieSceneTrack* const Track : PropertyTracks)
1079   Объявляет — UMovieScenePropertyTrack* const PropertyTrack = Cast<UMovieScenePropertyTrack>(Track);
1080   Если (PropertyTrack && PropertyTrack->GetPropertyPath() == InPropertyPath)
1082     Возвращает PropertyTrack
1086 Возвращает nullptr
```

<a id="sym-507629"></a>

## ULevelSequenceEditorSubsystem::AddDefaultTracksForActor::__anonc00161c31302

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 1091 · function

```
TSubclassOf<UMovieSceneTrack> ULevelSequenceEditorSubsystem::AddDefaultTracksForActor::__anonc00161c31302(const FProperty* const InLeafProperty , const UE::MovieScene::FPropertyDefinition* const InPropertyDefinition)
```

Лямбда AST · строки 1091–1120

```
1089 Захват лямбды — []
1092 Если (!InLeafProperty)
1094   Возвращает nullptr
1097 Объявляет — const FString& MetaSequencerTrackClass = InLeafProperty->GetMetaData(TEXT("SequencerTrackClass"));
1098 Если (!MetaSequencerTrackClass.IsEmpty())
1100   Объявляет — UClass* MetaClass = UClass::TryFindTypeSlow<UClass>(MetaSequencerTrackClass);
1101   Если (!MetaClass)
1103     Записывает в MetaClass значение LoadObject<UClass>(nullptr, *MetaSequencerTrackClass)
1105   Если (MetaClass)
1107     Возвращает MetaClass
1111 Если (InPropertyDefinition && InPropertyDefinition->TraitsInstance)
1113   Если (const TSubclassOf<UMovieSceneTrack> TrackType = InPropertyDefinition->TraitsInstance->GetTrackClass(InLeafProperty))
1115     Возвращает TrackType
1119 Возвращает InPropertyDefinition ? InPropertyDefinition->DefaultTrackType : nullptr
```

<a id="sym-507630"></a>

## ULevelSequenceEditorSubsystem::AddDefaultTracksForActor::__anonc00161c31402

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 1123 · function

```
const UE::MovieScene::FPropertyDefinition * ULevelSequenceEditorSubsystem::AddDefaultTracksForActor::__anonc00161c31402(const FProperty* InProperty)
```

Лямбда AST · строки 1123–1139

```
1122 Захват лямбды — []
1124 Если (!InProperty)
1126   Возвращает nullptr
1129 Объявляет — const UE::MovieScene::FPropertyRegistry& PropertyRegistry = UE::MovieScene::FBuiltInComponentTypes::Get()->PropertyRegistry;
1130 Перебор — for (const UE::MovieScene::FPropertyDefinition& PropertyDefinition : PropertyRegistry.GetProperties())
1132   Если (PropertyDefinition.DefaultTrackType && PropertyDefinition.Handler->SupportsProperty(PropertyDefinition, *InProperty))
1134     Возвращает &PropertyDefinition
1138 Возвращает nullptr
```

<a id="sym-507631"></a>

## ULevelSequenceEditorSubsystem::AddDefaultTracksForActor::__anonc00161c31502

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 1143 · function

```
bool ULevelSequenceEditorSubsystem::AddDefaultTracksForActor::__anonc00161c31502(UMovieScenePropertyTrack* const InPropertyTrack , UObject* const InPropertyOwner, const TSharedRef<FPropertyPath>& InPropertyPath)
```

Лямбда AST · строки 1143–1242

```
1141 Захват лямбды — [&InSequencer, &CreateDefaultTrackSection]
1144 Если (!InPropertyTrack || !InPropertyOwner || !InPropertyPath->IsValid() || InPropertyPath->GetNumProperties() <= 0)
1146   Возвращает false
1149 Объявляет — const void* PropertyContainer = InPropertyOwner;
1150 Цикл — for (int32 PropertyIndex = 0; PropertyIndex < InPropertyPath->GetNumProperties() - 1; ++PropertyIndex)
1152   Объявляет — const FPropertyInfo& PropertyInfo = InPropertyPath->GetPropertyInfo(PropertyIndex);
1153   Объявляет — const FProperty* const CurrentProperty = PropertyInfo.Property.Get();
1154   Если (!CurrentProperty || PropertyInfo.ArrayIndex != INDEX_NONE)
1156     Возвращает false
1159   Если (const FStructProperty* const StructProperty = CastField<FStructProperty>(CurrentProperty))
1161     Записывает в PropertyContainer значение StructProperty->ContainerPtrToValuePtr<void>(PropertyContainer)
1163   Иначе
1163     Если (const FObjectProperty* const ObjectProperty = CastField<FObjectProperty>(CurrentProperty))
1165       Объявляет — const void* const ObjectValuePtr = ObjectProperty->ContainerPtrToValuePtr<void>(PropertyContainer);
1166       Объявляет — UObject* const ObjectValue = ObjectProperty->GetObjectPropertyValue(ObjectValuePtr);
1167       Если (!ObjectValue)
1169         Возвращает false
1171       Записывает в PropertyContainer значение ObjectValue
1173     Иначе
1175       Возвращает false
1179 Объявляет — const FPropertyInfo& LeafPropertyInfo = InPropertyPath->GetLeafMostProperty();
1180 Объявляет — const FProperty* const LeafProperty = LeafPropertyInfo.Property.Get();
1181 Если (!LeafProperty)
1183   Возвращает false
1185 Если (LeafPropertyInfo.ArrayIndex != INDEX_NONE)
1187   Возвращает false
1190 Объявляет — const FFrameNumber KeyTime = InSequencer->GetLocalTime().Time.FrameNumber;
1191 Объявляет — UMovieSceneSection* SectionToKey = InPropertyTrack->GetSectionToKey();
1193 Если (!SectionToKey)
1195   Объявляет — float Weight = 1.f;
1196   Записывает в SectionToKey значение InPropertyTrack->FindOrExtendSection(KeyTime, Weight)
1198 Если (!SectionToKey && InPropertyTrack->GetAllSections().IsEmpty())
1200   Вызывает CreateDefaultTrackSection(InPropertyTrack, InPropertyOwner)
1201   Записывает в SectionToKey значение InPropertyTrack->GetAllSections().Num() > 0 ? InPropertyTrack->GetAllSections()[0] : nullptr
1204 Если (!SectionToKey)
1206   Возвращает false
1209 Вызывает SectionToKey->Modify()
1211 Объявляет — const void* const LeafValuePtr = LeafProperty->ContainerPtrToValuePtr<void>(PropertyContainer);
1212 Если (!LeafValuePtr)
1214   Возвращает false
1217 Если (const FFloatProperty* const FloatProperty = CastField<FFloatProperty>(LeafProperty))
1219   Объявляет — const float Value = FloatProperty->GetPropertyValue(LeafValuePtr);
1220   Если (UMovieSceneFloatSection* const FloatSection = Cast<UMovieSceneFloatSection>(SectionToKey))
1222     Вызывает FloatSection->GetChannel().GetData().UpdateOrAddKey(KeyTime, FMovieSceneFloatValue(Value))
1223     Возвращает true
1225   Если (UMovieSceneDoubleSection* const DoubleSection = Cast<UMovieSceneDoubleSection>(SectionToKey))
1227     Вызывает DoubleSection->GetChannel().GetData().UpdateOrAddKey(KeyTime, FMovieSceneDoubleValue(Value))
1228     Возвращает true
1231 Иначе
1231   Если (const FDoubleProperty* const DoubleProperty = CastField<FDoubleProperty>(LeafProperty))
1233     Объявляет — const double Value = DoubleProperty->GetPropertyValue(LeafValuePtr);
1234     Если (UMovieSceneDoubleSection* const DoubleSection = Cast<UMovieSceneDoubleSection>(SectionToKey))
1236       Вызывает DoubleSection->GetChannel().GetData().UpdateOrAddKey(KeyTime, FMovieSceneDoubleValue(Value))
1237       Возвращает true
1241 Возвращает false
```

<a id="sym-507632"></a>

## ULevelSequenceEditorSubsystem::AddDefaultTracksForActor::__anonc00161c31602

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 1433 · function

```
bool ULevelSequenceEditorSubsystem::AddDefaultTracksForActor::__anonc00161c31602()
```

Лямбда AST · строки 1433–1480

```
1430 Захват лямбды — [&ComponentBinding, &Binding, &Actor, PropertyOwner, MovieScene , &FindExistingChildComponentBinding, &CachedPropertyOwnerBindings , &KnownMissingPropertyOwnerBindings, &InSequencer]
1434 Если (ComponentBinding.IsValid())
1436   Возвращает true
1439 Объявляет — UE::Sequencer::FCreateBindingParams CreateBindingParams;
1440 Записывает в CreateBindingParams.bSetupDefaults значение false
1441 Объявляет — FGuid ParentBindingToApply;
1443 Если (Binding.IsValid())
1445   Если (const UActorComponent* const PropertyOwnerComponent = Cast<UActorComponent>(PropertyOwner))
1447     Если (PropertyOwnerComponent->GetOwner() == &Actor)
1449       Записывает в ComponentBinding значение FindExistingChildComponentBinding(Binding, PropertyOwner)
1450       Если (ComponentBinding.IsValid())
1452         Вызывает CachedPropertyOwnerBindings.Add(FObjectKey(PropertyOwner), ComponentBinding)
1453         Вызывает KnownMissingPropertyOwnerBindings.Remove(FObjectKey(PropertyOwner))
1455       Иначе
1457         Записывает в ParentBindingToApply значение Binding
1463 Если (!ComponentBinding.IsValid())
1465   Если (ParentBindingToApply.IsValid())
1467     Вызывает UE::Sequencer::Private::SetCreateBindingParentOverride(*InSequencer, *PropertyOwner, ParentBindingToApply)
1470   Записывает в ComponentBinding значение InSequencer->CreateBinding(*PropertyOwner, CreateBindingParams)
1473 Если (ComponentBinding.IsValid())
1475   Вызывает CachedPropertyOwnerBindings.Add(FObjectKey(PropertyOwner), ComponentBinding)
1476   Вызывает KnownMissingPropertyOwnerBindings.Remove(FObjectKey(PropertyOwner))
1479 Возвращает ComponentBinding.IsValid()
```

<a id="sym-507633"></a>

## ULevelSequenceEditorSubsystem::AddActors

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 1580 · function

```
TArray<FMovieSceneBindingProxy> ULevelSequenceEditorSubsystem::AddActors(const TArray<AActor * > & InActors)
```

AST · строки 1580–1610

```
1582 Объявляет — TArray<FMovieSceneBindingProxy> BindingProxies;
1584 Объявляет — TSharedPtr<ISequencer> Sequencer = GetActiveSequencer();
1585 Если (Sequencer == nullptr)
1587   Возвращает BindingProxies
1590 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
1591 Если (!Sequence)
1593   Возвращает BindingProxies
1596 Объявляет — TArray<TWeakObjectPtr<AActor> > Actors;
1597 Перебор — for (AActor* Actor : InActors)
1599   Вызывает Actors.Add(Actor)
1602 Объявляет — TArray<FGuid> Guids = FSequencerUtilities::AddActors(Sequencer.ToSharedRef(), Actors);
1604 Перебор — for (const FGuid& Guid : Guids)
1606   Вызывает BindingProxies.Add(FMovieSceneBindingProxy(Guid, Sequence))
1609 Возвращает BindingProxies
```

<a id="sym-507634"></a>

## ULevelSequenceEditorSubsystem::AddSpawnableFromInstance

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 1612 · function

```
FMovieSceneBindingProxy ULevelSequenceEditorSubsystem::AddSpawnableFromInstance(UMovieSceneSequence * Sequence,UObject * ObjectToSpawn)
```

AST · строки 1612–1645

```
1614 Объявляет — TSharedPtr<ISequencer> Sequencer = GetActiveSequencer();
1615 Если (Sequencer == nullptr)
1617   Возвращает FMovieSceneBindingProxy()
1620 Объявляет — UMovieSceneSequence* FocusedSequence = Sequencer->GetFocusedMovieSceneSequence();
1621 Если (!FocusedSequence)
1623   Возвращает FMovieSceneBindingProxy()
1626 Если (FocusedSequence != Sequence)
1628   Вызывает UE_LOGF(LogLevelSequenceEditor, Error, "AddSpawnableFromInstance requires that the requested sequence %ls be open in the editor", *GetNameSafe(Sequence))
1629   Возвращает FMovieSceneBindingProxy()
1632 Если (!ObjectToSpawn)
1634   Вызывает UE_LOGF(LogLevelSequenceEditor, Error, "AddSpawnableFromInstance requires a valid ObjectToSpawn")
1635   Возвращает FMovieSceneBindingProxy()
1638 Объявляет — UE::Sequencer::FCreateBindingParams Params;
1639 Записывает в Params.BindingNameOverride значение ObjectToSpawn->GetName()
1640 Записывает в Params.bSpawnable значение true
1642 Объявляет — FGuid Guid = FSequencerUtilities::CreateBinding(Sequencer.ToSharedRef(), *ObjectToSpawn, Params);
1643 Объявляет — FMovieSceneBindingProxy BindingProxy(Guid, Sequence);
1644 Возвращает BindingProxy
```

<a id="sym-507635"></a>

## ULevelSequenceEditorSubsystem::AddSpawnableFromClass

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 1647 · function

```
FMovieSceneBindingProxy ULevelSequenceEditorSubsystem::AddSpawnableFromClass(UMovieSceneSequence * Sequence,UClass * ClassToSpawn)
```

AST · строки 1647–1680

```
1649 Объявляет — TSharedPtr<ISequencer> Sequencer = GetActiveSequencer();
1650 Если (Sequencer == nullptr)
1652   Возвращает FMovieSceneBindingProxy()
1655 Объявляет — UMovieSceneSequence* FocusedSequence = Sequencer->GetFocusedMovieSceneSequence();
1656 Если (!FocusedSequence)
1658   Возвращает FMovieSceneBindingProxy()
1661 Если (FocusedSequence != Sequence)
1663   Вызывает UE_LOGF(LogLevelSequenceEditor, Error, "AddSpawnableFromClass requires that the requested sequence %ls be open in the editor", *GetNameSafe(Sequence))
1664   Возвращает FMovieSceneBindingProxy()
1667 Если (!ClassToSpawn)
1669   Вызывает UE_LOGF(LogLevelSequenceEditor, Error, "AddSpawnableFromClass requires a valid ClassToSpawn")
1670   Возвращает FMovieSceneBindingProxy()
1673 Объявляет — UE::Sequencer::FCreateBindingParams Params;
1674 Записывает в Params.BindingNameOverride значение ClassToSpawn->GetName()
1675 Записывает в Params.bSpawnable значение true
1677 Объявляет — FGuid Guid = FSequencerUtilities::CreateBinding(Sequencer.ToSharedRef(), *ClassToSpawn, Params);
1678 Объявляет — FMovieSceneBindingProxy BindingProxy(Guid, Sequence);
1679 Возвращает BindingProxy
```

<a id="sym-507636"></a>

## ULevelSequenceEditorSubsystem::CreateCamera

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 1682 · function

```
FMovieSceneBindingProxy ULevelSequenceEditorSubsystem::CreateCamera(bool bSpawnable,ACineCameraActor * & OutActor)
```

AST · строки 1682–1699

```
1684 Объявляет — TSharedPtr<ISequencer> Sequencer = GetActiveSequencer();
1685 Если (Sequencer == nullptr)
1687   Возвращает FMovieSceneBindingProxy()
1690 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
1691 Если (!Sequence)
1693   Возвращает FMovieSceneBindingProxy()
1696 Объявляет — FGuid Guid = FSequencerUtilities::CreateCamera(Sequencer.ToSharedRef(), bSpawnable, OutActor);
1698 Возвращает FMovieSceneBindingProxy(Guid, Sequence)
```

<a id="sym-507637"></a>

## ULevelSequenceEditorSubsystem::ConvertToSpawnable

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 1701 · function

```
TArray<FMovieSceneBindingProxy> ULevelSequenceEditorSubsystem::ConvertToSpawnable(const FMovieSceneBindingProxy & ObjectBinding)
```

AST · строки 1701–1734

```
1703 Объявляет — TArray<FMovieSceneBindingProxy> SpawnableProxies;
1705 Объявляет — TSharedPtr<ISequencer> Sequencer = GetActiveSequencer();
1706 Если (Sequencer == nullptr)
1708   Возвращает SpawnableProxies
1711 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
1712 Если (!Sequence)
1714   Возвращает SpawnableProxies
1717 Объявляет — FMovieScenePossessable* NewPossessable = nullptr;
1719 Если (FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences())
1721   Объявляет — int32 NumBindings = BindingReferences->GetReferences(ObjectBinding.BindingID).Num();
1722   Цикл — for (int32 BindingIndex = 0; BindingIndex < NumBindings; BindingIndex++)
1724     Записывает в NewPossessable значение FSequencerUtilities::ConvertToCustomBinding(Sequencer.ToSharedRef(), ObjectBinding.BindingID, UMovieSceneSpawnableActorBinding::StaticClass(), BindingIndex)
1728 Если (NewPossessable)
1730   Вызывает SpawnableProxies.Add(FMovieSceneBindingProxy(NewPossessable->GetGuid(), Sequence))
1733 Возвращает SpawnableProxies
```

<a id="sym-507638"></a>

## ULevelSequenceEditorSubsystem::ConvertToPossessable

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 1736 · function

```
FMovieSceneBindingProxy ULevelSequenceEditorSubsystem::ConvertToPossessable(const FMovieSceneBindingProxy & ObjectBinding)
```

AST · строки 1736–1769

```
1738 Объявляет — FMovieSceneBindingProxy PossessableProxy;
1740 Объявляет — TSharedPtr<ISequencer> Sequencer = GetActiveSequencer();
1741 Если (Sequencer == nullptr)
1743   Возвращает PossessableProxy
1746 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
1747 Если (!Sequence)
1749   Возвращает PossessableProxy
1752 Объявляет — FMovieScenePossessable* NewPossessable = nullptr;
1754 Если (FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences())
1756   Объявляет — int32 NumBindings = BindingReferences->GetReferences(ObjectBinding.BindingID).Num();
1757   Цикл — for (int32 BindingIndex = 0; BindingIndex < NumBindings; BindingIndex++)
1759     Записывает в NewPossessable значение FSequencerUtilities::ConvertToPossessable(Sequencer.ToSharedRef(), ObjectBinding.BindingID, BindingIndex)
1763 Если (NewPossessable)
1765   Записывает в PossessableProxy значение FMovieSceneBindingProxy(NewPossessable->GetGuid(), Sequence)
1768 Возвращает PossessableProxy
```

<a id="sym-507639"></a>

## ULevelSequenceEditorSubsystem::ConvertToCustomBinding

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 1772 · function

```
FMovieSceneBindingProxy ULevelSequenceEditorSubsystem::ConvertToCustomBinding(const FMovieSceneBindingProxy & ObjectBinding,TSubclassOf<UMovieSceneCustomBinding> BindingType)
```

AST · строки 1772–1811

```
1774 Объявляет — FMovieSceneBindingProxy PossessableProxy;
1776 Объявляет — TSharedPtr<ISequencer> Sequencer = GetActiveSequencer();
1777 Если (Sequencer == nullptr)
1779   Возвращает PossessableProxy
1782 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
1783 Если (!Sequence)
1785   Возвращает PossessableProxy
1788 Объявляет — FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences();
1789 Если (!BindingReferences)
1791   Возвращает PossessableProxy
1794 Объявляет — FMovieScenePossessable* NewPossessable = nullptr;
1796 Если (FSequencerUtilities::CanConvertToCustomBinding(Sequencer.ToSharedRef(), ObjectBinding.BindingID, BindingType))
1798   Объявляет — int32 NumBindings = BindingReferences->GetReferences(ObjectBinding.BindingID).Num();
1799   Цикл — for (int32 BindingIndex = 0; BindingIndex < NumBindings; BindingIndex++)
1801     Записывает в NewPossessable значение FSequencerUtilities::ConvertToCustomBinding(Sequencer.ToSharedRef(), ObjectBinding.BindingID, BindingType, BindingIndex)
1804   Если (NewPossessable)
1806     Записывает в PossessableProxy значение FMovieSceneBindingProxy(NewPossessable->GetGuid(), Sequence)
1810 Возвращает PossessableProxy
```

<a id="sym-507640"></a>

## ULevelSequenceEditorSubsystem::GetCustomBindingObjects

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 1813 · function

```
TArray<UMovieSceneCustomBinding * > ULevelSequenceEditorSubsystem::GetCustomBindingObjects(const FMovieSceneBindingProxy & ObjectBinding)
```

AST · строки 1813–1840

```
1815 Объявляет — TArray<UMovieSceneCustomBinding*> CustomBindings;
1816 Объявляет — TSharedPtr<ISequencer> Sequencer = GetActiveSequencer();
1817 Если (Sequencer == nullptr)
1819   Возвращает CustomBindings
1822 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
1823 Если (!Sequence)
1825   Возвращает CustomBindings
1828 Если (FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences())
1830   Перебор — for (const FMovieSceneBindingReference& BindingReference : BindingReferences->GetReferences(ObjectBinding.BindingID))
1832     Если (BindingReference.CustomBinding)
1834       Вызывает CustomBindings.Add(BindingReference.CustomBinding)
1839 Возвращает CustomBindings
```

<a id="sym-507641"></a>

## ULevelSequenceEditorSubsystem::GetCustomBindingsOfType

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 1842 · function

```
TArray<FMovieSceneBindingProxy> ULevelSequenceEditorSubsystem::GetCustomBindingsOfType(TSubclassOf<UMovieSceneCustomBinding> CustomBindingType)
```

AST · строки 1842–1869

```
1844 Объявляет — TArray<FMovieSceneBindingProxy> Bindings;
1845 Объявляет — TSharedPtr<ISequencer> Sequencer = GetActiveSequencer();
1846 Если (Sequencer == nullptr)
1848   Возвращает Bindings
1851 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
1852 Если (!Sequence)
1854   Возвращает Bindings
1857 Если (FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences())
1859   Перебор — for (const FMovieSceneBindingReference& BindingReference : BindingReferences->GetAllReferences())
1861     Если (BindingReference.CustomBinding && BindingReference.CustomBinding->IsA(CustomBindingType))
1863       Вызывает Bindings.AddUnique(FMovieSceneBindingProxy(BindingReference.ID, Sequence))
1868 Возвращает Bindings
```

<a id="sym-507642"></a>

## ULevelSequenceEditorSubsystem::GetCustomBindingType

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 1871 · function

```
TSubclassOf<UMovieSceneCustomBinding> ULevelSequenceEditorSubsystem::GetCustomBindingType(const FMovieSceneBindingProxy & ObjectBinding)
```

AST · строки 1871–1894

```
1873 Объявляет — TSharedPtr<ISequencer> Sequencer = GetActiveSequencer();
1874 Если (Sequencer == nullptr)
1876   Возвращает nullptr
1879 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
1880 Если (!Sequence)
1882   Возвращает nullptr
1885 Если (FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences())
1887   Если (UMovieSceneCustomBinding* CustomBinding = BindingReferences->GetCustomBinding(ObjectBinding.BindingID, 0))
1889     Возвращает CustomBinding->GetClass()
1893 Возвращает nullptr
```

<a id="sym-507643"></a>

## ULevelSequenceEditorSubsystem::ChangeActorTemplateClass

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 1896 · function

```
bool ULevelSequenceEditorSubsystem::ChangeActorTemplateClass(const FMovieSceneBindingProxy & ObjectBinding,TSubclassOf<AActor> ActorClass)
```

AST · строки 1896–1918

```
1898 Объявляет — TSharedPtr<ISequencer> Sequencer = GetActiveSequencer();
1899 Если (Sequencer == nullptr)
1901   Возвращает false
1904 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
1905 Если (!Sequence)
1907   Возвращает false
1910 Объявляет — bool bSuccess = false;
1912 Объявляет — TArray<FSequencerChangeBindingInfo> Bindings;
1913 Вызывает Bindings.Add(FSequencerChangeBindingInfo(ObjectBinding.BindingID, 0))
1915 Вызывает FSequencerUtilities::HandleTemplateActorClassPicked(ActorClass, Sequencer.ToSharedRef(), Bindings, [&bSuccess]() {bSuccess = true; })
1917 Возвращает bSuccess
```

<a id="sym-507644"></a>

## ULevelSequenceEditorSubsystem::ChangeActorTemplateClass::__anonc00161c31702

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 1915 · function

```
ULevelSequenceEditorSubsystem::ChangeActorTemplateClass::__anonc00161c31702()
```

Лямбда AST · строки 1915–1915

```
1915 Захват лямбды — [&bSuccess]
1915 Записывает в bSuccess значение true
```

<a id="sym-507645"></a>

## ULevelSequenceEditorSubsystem::SaveDefaultSpawnableState

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 1920 · function

```
void ULevelSequenceEditorSubsystem::SaveDefaultSpawnableState(const FMovieSceneBindingProxy & ObjectBinding)
```

AST · строки 1920–1935

```
1922 Объявляет — TSharedPtr<ISequencer> Sequencer = GetActiveSequencer();
1923 Если (Sequencer == nullptr)
1925   Завершает вызов без значения
1928 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
1929 Если (!Sequence)
1931   Завершает вызов без значения
1934 Вызывает Sequencer->GetSpawnRegister().SaveDefaultSpawnableState(ObjectBinding.BindingID, 0, Sequencer->GetFocusedTemplateID(), Sequencer->GetSharedPlaybackState())
```

<a id="sym-507646"></a>

## ULevelSequenceEditorSubsystem::CopyFolders

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 1937 · function

```
void ULevelSequenceEditorSubsystem::CopyFolders(const TArray<UMovieSceneFolder * > & Folders,FString & ExportedText)
```

AST · строки 1937–1941

```
1939 Объявляет — FString DummyText;
1940 Вызывает CopyFolders(Folders, ExportedText, DummyText, DummyText)
```

<a id="sym-507647"></a>

## ULevelSequenceEditorSubsystem::CopyFolders

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 1943 · function

```
void ULevelSequenceEditorSubsystem::CopyFolders(const TArray<UMovieSceneFolder * > & Folders,FString & FoldersExportedText,FString & ObjectsExportedText,FString & TracksExportedText)
```

AST · строки 1943–1959

```
1945 Объявляет — TSharedPtr<ISequencer> Sequencer = GetActiveSequencer();
1946 Если (Sequencer == nullptr)
1948   Завершает вызов без значения
1951 Вызывает FSequencerUtilities::CopyFolders(Sequencer.ToSharedRef(), Folders, FoldersExportedText, ObjectsExportedText, TracksExportedText)
1953 Объявляет — FString ExportedText;
1954 Обновляет ExportedText операцией += с ObjectsExportedText
1955 Обновляет ExportedText операцией += с TracksExportedText
1956 Обновляет ExportedText операцией += с FoldersExportedText
1958 Вызывает FPlatformApplicationMisc::ClipboardCopy(*ExportedText)
```

<a id="sym-507648"></a>

## ULevelSequenceEditorSubsystem::PasteFolders

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 1961 · function

```
bool ULevelSequenceEditorSubsystem::PasteFolders(const FString & InTextToImport,FMovieScenePasteFoldersParams PasteFoldersParams,TArray<UMovieSceneFolder * > & OutFolders)
```

AST · строки 1961–1980

```
1963 Объявляет — FString TextToImport = InTextToImport;
1964 Если (TextToImport.IsEmpty())
1966   Вызывает FPlatformApplicationMisc::ClipboardPaste(TextToImport)
1969 Объявляет — TArray<FNotificationInfo> PasteErrors;
1970 Если (!FSequencerUtilities::PasteFolders(TextToImport, PasteFoldersParams, OutFolders, PasteErrors))
1972   Перебор — for (FNotificationInfo PasteError : PasteErrors)
1974     Вызывает UE_LOGF(LogLevelSequenceEditor, Error, "%ls", *PasteError.Text.Get().ToString())
1976   Возвращает false
1979 Возвращает true
```

<a id="sym-507649"></a>

## ULevelSequenceEditorSubsystem::CopySections

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 1982 · function

```
void ULevelSequenceEditorSubsystem::CopySections(const TArray<UMovieSceneSection * > & Sections,FString & ExportedText)
```

AST · строки 1982–1987

```
1984 Вызывает FSequencerUtilities::CopySections(Sections, ExportedText)
1986 Вызывает FPlatformApplicationMisc::ClipboardCopy(*ExportedText)
```

<a id="sym-507650"></a>

## ULevelSequenceEditorSubsystem::PasteSections

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 1989 · function

```
bool ULevelSequenceEditorSubsystem::PasteSections(const FString & InTextToImport,FMovieScenePasteSectionsParams PasteSectionsParams,TArray<UMovieSceneSection * > & OutSections)
```

AST · строки 1989–2008

```
1991 Объявляет — FString TextToImport = InTextToImport;
1992 Если (TextToImport.IsEmpty())
1994   Вызывает FPlatformApplicationMisc::ClipboardPaste(TextToImport)
1997 Объявляет — TArray<FNotificationInfo> PasteErrors;
1998 Если (!FSequencerUtilities::PasteSections(TextToImport, PasteSectionsParams, OutSections, PasteErrors))
2000   Перебор — for (FNotificationInfo PasteError : PasteErrors)
2002     Вызывает UE_LOGF(LogLevelSequenceEditor, Error, "%ls", *PasteError.Text.Get().ToString())
2004   Возвращает false
2007 Возвращает true
```

<a id="sym-507651"></a>

## ULevelSequenceEditorSubsystem::CopyTracks

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 2010 · function

```
void ULevelSequenceEditorSubsystem::CopyTracks(const TArray<UMovieSceneTrack * > & Tracks,FString & ExportedText)
```

AST · строки 2010–2015

```
2012 Объявляет — TArray<UMovieSceneFolder*> Folders;
2013 Вызывает FSequencerUtilities::CopyTracks(Tracks, Folders, ExportedText)
2014 Вызывает FPlatformApplicationMisc::ClipboardCopy(*ExportedText)
```

<a id="sym-507652"></a>

## ULevelSequenceEditorSubsystem::PasteTracks

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 2017 · function

```
bool ULevelSequenceEditorSubsystem::PasteTracks(const FString & InTextToImport,FMovieScenePasteTracksParams PasteTracksParams,TArray<UMovieSceneTrack * > & OutTracks)
```

AST · строки 2017–2036

```
2019 Объявляет — FString TextToImport = InTextToImport;
2020 Если (TextToImport.IsEmpty())
2022   Вызывает FPlatformApplicationMisc::ClipboardPaste(TextToImport)
2025 Объявляет — TArray<FNotificationInfo> PasteErrors;
2026 Если (!FSequencerUtilities::PasteTracks(TextToImport, PasteTracksParams, OutTracks, PasteErrors))
2028   Перебор — for (FNotificationInfo PasteError : PasteErrors)
2030     Вызывает UE_LOGF(LogLevelSequenceEditor, Error, "%ls", *PasteError.Text.Get().ToString())
2032   Возвращает false
2035 Возвращает true
```

<a id="sym-507653"></a>

## ULevelSequenceEditorSubsystem::CopyBindings

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 2038 · function

```
void ULevelSequenceEditorSubsystem::CopyBindings(const TArray<FMovieSceneBindingProxy> & Bindings,FString & ExportedText)
```

AST · строки 2038–2049

```
2040 Объявляет — TSharedPtr<ISequencer> Sequencer = GetActiveSequencer();
2041 Если (Sequencer == nullptr)
2043   Завершает вызов без значения
2046 Объявляет — TArray<UMovieSceneFolder*> Folders;
2047 Вызывает FSequencerUtilities::CopyBindings(Sequencer.ToSharedRef(), Bindings, Folders, ExportedText)
2048 Вызывает FPlatformApplicationMisc::ClipboardCopy(*ExportedText)
```

<a id="sym-507654"></a>

## ULevelSequenceEditorSubsystem::PasteBindings

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 2051 · function

```
bool ULevelSequenceEditorSubsystem::PasteBindings(const FString & InTextToImport,FMovieScenePasteBindingsParams PasteBindingsParams,TArray<FMovieSceneBindingProxy> & OutObjectBindings)
```

AST · строки 2051–2076

```
2053 Объявляет — TSharedPtr<ISequencer> Sequencer = GetActiveSequencer();
2054 Если (Sequencer == nullptr)
2056   Возвращает false
2059 Объявляет — FString TextToImport = InTextToImport;
2060 Если (TextToImport.IsEmpty())
2062   Вызывает FPlatformApplicationMisc::ClipboardPaste(TextToImport)
2065 Объявляет — TArray<FNotificationInfo> PasteErrors;
2066 Если (!FSequencerUtilities::PasteBindings(TextToImport, Sequencer.ToSharedRef(), PasteBindingsParams, OutObjectBindings, PasteErrors))
2068   Перебор — for (FNotificationInfo PasteError : PasteErrors)
2070     Вызывает UE_LOGF(LogLevelSequenceEditor, Error, "%ls", *PasteError.Text.Get().ToString())
2072   Возвращает false
2075 Возвращает true
```

<a id="sym-507655"></a>

## ULevelSequenceEditorSubsystem::SnapSectionsToTimelineUsingSourceTimecode

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 2078 · function

```
void ULevelSequenceEditorSubsystem::SnapSectionsToTimelineUsingSourceTimecode(const TArray<UMovieSceneSection * > & Sections)
```

AST · строки 2078–2084

```
2080 Если (TSharedPtr<ISequencer> Sequencer = GetActiveSequencer())
2082   Вызывает FSequencerUtilities::SnapSectionsToTimelineUsingSourceTimecode(Sequencer.ToSharedRef(), Sections)
```

<a id="sym-507656"></a>

## ULevelSequenceEditorSubsystem::SyncSectionsUsingSourceTimecode

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 2086 · function

```
void ULevelSequenceEditorSubsystem::SyncSectionsUsingSourceTimecode(const TArray<UMovieSceneSection * > & Sections)
```

AST · строки 2086–2092

```
2088 Если (TSharedPtr<ISequencer> Sequencer = GetActiveSequencer())
2090   Вызывает FSequencerUtilities::SyncSectionsUsingSourceTimecode(Sequencer.ToSharedRef(), Sections)
```

<a id="sym-507657"></a>

## ULevelSequenceEditorSubsystem::BakeTransformWithSettings

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 2094 · function

```
bool ULevelSequenceEditorSubsystem::BakeTransformWithSettings(const TArray<FMovieSceneBindingProxy> & ObjectBindings,const FBakingAnimationKeySettings & InSettings,const FMovieSceneScriptingParams & Params)
```

AST · строки 2094–2114

```
2096 Объявляет — TSharedPtr<ISequencer> Sequencer = GetActiveSequencer();
2097 Если (Sequencer == nullptr)
2099   Возвращает false
2102 Объявляет — FFrameRate TickResolution = Sequencer->GetFocusedTickResolution();
2103 Объявляет — FFrameRate DisplayRate = Sequencer->GetFocusedDisplayRate();
2105 Объявляет — FBakingAnimationKeySettings Settings = InSettings;
2107 Если (Params.TimeUnit == EMovieSceneTimeUnit::DisplayRate)
2109   Записывает в Settings.StartFrame значение ConvertFrameTime(Settings.StartFrame, DisplayRate, TickResolution).GetFrame()
2110   Записывает в Settings.EndFrame значение ConvertFrameTime(Settings.EndFrame, DisplayRate, TickResolution).GetFrame()
2113 Возвращает FSequencerUtilities::BakeTransform(Sequencer.ToSharedRef(), ObjectBindings, Settings)
```

<a id="sym-507658"></a>

## ULevelSequenceEditorSubsystem::FixActorReferences

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 2116 · function

```
void ULevelSequenceEditorSubsystem::FixActorReferences()
```

AST · строки 2116–2122

```
2118 Если (TSharedPtr<ISequencer> Sequencer = GetActiveSequencer())
2120   Вызывает FSequencerUtilities::FixActorReferences(Sequencer.ToSharedRef())
```

<a id="sym-507659"></a>

## ULevelSequenceEditorSubsystem::AddActorsToBinding

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 2124 · function

```
void ULevelSequenceEditorSubsystem::AddActorsToBinding(const TArray<AActor * > & Actors,const FMovieSceneBindingProxy & ObjectBinding)
```

AST · строки 2124–2130

```
2126 Если (TSharedPtr<ISequencer> Sequencer = GetActiveSequencer())
2128   Вызывает FSequencerUtilities::AddActorsToBinding(Sequencer.ToSharedRef(), Actors, ObjectBinding)
```

<a id="sym-507660"></a>

## ULevelSequenceEditorSubsystem::ReplaceBindingWithActors

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 2132 · function

```
void ULevelSequenceEditorSubsystem::ReplaceBindingWithActors(const TArray<AActor * > & Actors,const FMovieSceneBindingProxy & ObjectBinding)
```

AST · строки 2132–2138

```
2134 Если (TSharedPtr<ISequencer> Sequencer = GetActiveSequencer())
2136   Вызывает FSequencerUtilities::ReplaceBindingWithActors(Sequencer.ToSharedRef(), Actors, ObjectBinding)
```

<a id="sym-507661"></a>

## ULevelSequenceEditorSubsystem::RemoveActorsFromBinding

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 2140 · function

```
void ULevelSequenceEditorSubsystem::RemoveActorsFromBinding(const TArray<AActor * > & Actors,const FMovieSceneBindingProxy & ObjectBinding)
```

AST · строки 2140–2146

```
2142 Если (TSharedPtr<ISequencer> Sequencer = GetActiveSequencer())
2144   Вызывает FSequencerUtilities::RemoveActorsFromBinding(Sequencer.ToSharedRef(), Actors, ObjectBinding)
```

<a id="sym-507662"></a>

## ULevelSequenceEditorSubsystem::RemoveAllBindings

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 2148 · function

```
void ULevelSequenceEditorSubsystem::RemoveAllBindings(const FMovieSceneBindingProxy & ObjectBinding)
```

AST · строки 2148–2154

```
2150 Если (TSharedPtr<ISequencer> Sequencer = GetActiveSequencer())
2152   Вызывает FSequencerUtilities::RemoveAllBindings(Sequencer.ToSharedRef(), ObjectBinding)
```

<a id="sym-507663"></a>

## ULevelSequenceEditorSubsystem::RemoveInvalidBindings

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 2156 · function

```
void ULevelSequenceEditorSubsystem::RemoveInvalidBindings(const FMovieSceneBindingProxy & ObjectBinding)
```

AST · строки 2156–2162

```
2158 Если (TSharedPtr<ISequencer> Sequencer = GetActiveSequencer())
2160   Вызывает FSequencerUtilities::RemoveInvalidBindings(Sequencer.ToSharedRef(), ObjectBinding)
```

<a id="sym-507664"></a>

## ULevelSequenceEditorSubsystem::AddBindingPropertiesMenu

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 2164 · function

```
void ULevelSequenceEditorSubsystem::AddBindingPropertiesMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 2164–2172

```
2166 Если (TSharedPtr<ISequencer> Sequencer = GetActiveSequencer())
2168   Объявляет — TSharedRef<SWidget> DetailsView = BuildBindingPropertiesDetailsWidget(Sequencer.ToSharedRef());
2169   Вызывает MenuBuilder.AddMenuSeparator()
2170   Вызывает MenuBuilder.AddWidget(DetailsView, FText::GetEmpty(), true)
```

<a id="sym-507665"></a>

## ULevelSequenceEditorSubsystem::AddBindingPropertiesSidebar

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 2174 · function

```
void ULevelSequenceEditorSubsystem::AddBindingPropertiesSidebar(FMenuBuilder & MenuBuilder)
```

Передаёт управление AddBindingPropertiesMenu с аргументами MenuBuilder. Сам вызов записан как отдельная инструкция.

AST · строки 2174–2177

```
2176 Вызывает AddBindingPropertiesMenu(MenuBuilder)
```

<a id="sym-507666"></a>

## ULevelSequenceEditorSubsystem::AddTrackRowMetadataMenu

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 2179 · function

```
void ULevelSequenceEditorSubsystem::AddTrackRowMetadataMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 2179–2234

```
2181 Объявляет — TSharedPtr<ISequencer> Sequencer = GetActiveSequencer();
2182 Если (Sequencer == nullptr)
2184   Завершает вызов без значения
2188 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
2189 Если (!Sequence)
2191   Завершает вызов без значения
2194 Объявляет — TArray<TPair<UMovieSceneTrack*, int32>> SelectedTrackRows;
2196 Вызывает Sequencer->GetSelectedTrackRows(SelectedTrackRows)
2198 Если (SelectedTrackRows.IsEmpty())
2200   Завершает вызов без значения
2203 Записывает в NotifyHook значение FBindingPropertiesNotifyHook(Sequence)
2206 Объявляет — FDetailsViewArgs DetailsViewArgs;
2208 Записывает в DetailsViewArgs.bAllowSearch значение false
2209 Записывает в DetailsViewArgs.bCustomFilterAreaLocation значение false
2210 Записывает в DetailsViewArgs.bCustomNameAreaLocation значение false
2211 Записывает в DetailsViewArgs.bHideSelectionTip значение true
2212 Записывает в DetailsViewArgs.bLockable значение false
2213 Записывает в DetailsViewArgs.bSearchInitialKeyFocus значение true
2214 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
2215 Записывает в DetailsViewArgs.bShowOptions значение false
2216 Записывает в DetailsViewArgs.bShowModifiedPropertiesOption значение false
2217 Записывает в DetailsViewArgs.bShowScrollBar значение false
2218 Записывает в DetailsViewArgs.bAllowMultipleTopLevelObjects значение false
2219 Записывает в DetailsViewArgs.NotifyHook значение &NotifyHook
2222 Объявляет — TSharedRef<IDetailsView> DetailsView = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor").CreateDetailView(DetailsViewArgs);
2224 Вызывает AddTrackRowMetadataCustomizations(DetailsView, Sequencer, Sequence)
2226 Вызывает RefreshTrackRowMetadataDetails(&DetailsView.Get())
2227 Вызывает DetailsView->OnFinishedChangingProperties().AddUObject(this, &ULevelSequenceEditorSubsystem::OnFinishedChangingTrackRowMetadata, DetailsView)
2229 Если (FSlateApplication::IsInitialized())
2231   Вызывает FSlateApplication::Get().OnMenuBeingDestroyed().AddUObject(this, &ULevelSequenceEditorSubsystem::OnTrackRowMetadataMenuBeingDestroyed, DetailsView)
2233 Вызывает MenuBuilder.AddWidget(DetailsView, FText::GetEmpty(), true)
```

<a id="sym-507667"></a>

## ULevelSequenceEditorSubsystem::FBindingPropertiesNotifyHook::NotifyPreChange

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 2236 · function

```
void ULevelSequenceEditorSubsystem::FBindingPropertiesNotifyHook::NotifyPreChange(FProperty * PropertyAboutToChange)
```

Границы Ctags · строки 2236–2244

```
2238 Если (PropertyAboutToChange != nullptr)
2240   Вызывает GEditor->BeginTransaction(FText::Format(LOCTEXT("EditProperty", "Edit {0}"), PropertyAboutToChange->GetDisplayNameText()))
2242   Вызывает ObjectToModify->Modify()
```

<a id="sym-507668"></a>

## ULevelSequenceEditorSubsystem::FBindingPropertiesNotifyHook::NotifyPostChange

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 2246 · function

```
void ULevelSequenceEditorSubsystem::FBindingPropertiesNotifyHook::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

Передаёт управление GEditor->EndTransaction без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 2246–2249

```
2248 Вызывает GEditor->EndTransaction()
```

<a id="sym-507669"></a>

## ULevelSequenceEditorSubsystem::BuildBindingPropertiesDetailsWidget

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 2251 · function

```
TSharedRef<SWidget> ULevelSequenceEditorSubsystem::BuildBindingPropertiesDetailsWidget(TSharedRef<ISequencer> Sequencer)
```

AST · строки 2251–2301

```
2253 Объявляет — TArray<FGuid> ObjectBindings;
2254 Вызывает Sequencer->GetSelectedObjects(ObjectBindings)
2255 Если (ObjectBindings.IsEmpty())
2257   Возвращает SNullWidget::NullWidget
2260 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
2261 Если (!Sequence)
2263   Возвращает SNullWidget::NullWidget
2266 Объявляет — FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences();
2267 Если (!BindingReferences)
2269   Возвращает SNullWidget::NullWidget
2273 Объявляет — FDetailsViewArgs DetailsViewArgs;
2275 Записывает в DetailsViewArgs.bAllowSearch значение false
2276 Записывает в DetailsViewArgs.bCustomFilterAreaLocation значение true
2277 Записывает в DetailsViewArgs.bCustomNameAreaLocation значение true
2278 Записывает в DetailsViewArgs.bHideSelectionTip значение true
2279 Записывает в DetailsViewArgs.bLockable значение false
2280 Записывает в DetailsViewArgs.bSearchInitialKeyFocus значение true
2281 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
2282 Записывает в DetailsViewArgs.bShowOptions значение false
2283 Записывает в DetailsViewArgs.bShowModifiedPropertiesOption значение false
2284 Записывает в DetailsViewArgs.bShowScrollBar значение false
2285 Записывает в DetailsViewArgs.bAllowMultipleTopLevelObjects значение false
2287 Записывает в NotifyHook значение FBindingPropertiesNotifyHook(Sequence)
2288 Записывает в DetailsViewArgs.NotifyHook значение &NotifyHook
2290 Записывает в DetailsViewArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Automatic
2293 Объявляет — TSharedRef<IDetailsView> DetailsView = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor").CreateDetailView(DetailsViewArgs);
2295 Вызывает AddBindingDetailCustomizations(DetailsView, Sequencer, ObjectBindings[0])
2297 Вызывает RefreshBindingDetails(Sequencer, &DetailsView.Get(), ObjectBindings[0])
2298 Вызывает DetailsView->OnFinishedChangingProperties().AddUObject(this, &ULevelSequenceEditorSubsystem::OnFinishedChangingLocators, Sequencer.ToWeakPtr(), DetailsView, ObjectBindings[0])
2300 Возвращает DetailsView
```

<a id="sym-507670"></a>

## ULevelSequenceEditorSubsystem::OnFinishedChangingLocators

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 2303 · function

```
void ULevelSequenceEditorSubsystem::OnFinishedChangingLocators(const FPropertyChangedEvent & PropertyChangedEvent,TWeakPtr<ISequencer> WeakSequencer,TSharedRef<IDetailsView> DetailsView,FGuid ObjectBindingID)
```

AST · строки 2303–2443

```
2305 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ChangeBindingProperties", "Change Binding Properties"));
2307 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
2308 Если (!Sequencer)
2310   Завершает вызов без значения
2313 Объявляет — UMovieSceneBindingPropertyInfoList* BindingPropertyInfoList = GetBindingPropertyInfoList(Sequencer.ToSharedRef());
2314 Если (!BindingPropertyInfoList)
2316   Завершает вызов без значения
2319 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
2320 Если (!Sequence)
2322   Завершает вызов без значения
2325 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
2326 Если (!MovieScene)
2328   Завершает вызов без значения
2330 Если (FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences())
2334   Объявляет — TArrayView<const FMovieSceneBindingReference> PreviousReferences = BindingReferences->GetReferences(ObjectBindingID);
2335   Если (PreviousReferences.Num() > 0 && PreviousReferences.Num() == BindingPropertyInfoList->Bindings.Num() - 1)
2337     Если (UMovieSceneCustomBinding* PreviousCustomBinding = BindingPropertyInfoList->Bindings[BindingPropertyInfoList->Bindings.Num() - 2].CustomBinding)
2339       Записывает в BindingPropertyInfoList->Bindings[BindingPropertyInfoList->Bindings.Num() - 1].CustomBinding значение NewObject<UMovieSceneCustomBinding>(MovieScene, PreviousCustomBinding->GetClass())
2343   Вызывает MovieScene->Modify()
2344   Вызывает Sequence->Modify()
2346   Вызывает BindingReferences->RemoveBinding(ObjectBindingID)
2349   Перебор — for (FMovieSceneBindingPropertyInfo& LocatorInfo : BindingPropertyInfoList->Bindings)
2351     Объявляет — UMovieSceneCustomBinding* CopiedBinding = nullptr;
2352     Если (LocatorInfo.CustomBinding)
2354       Записывает в CopiedBinding значение Cast<UMovieSceneCustomBinding>(StaticDuplicateObject(LocatorInfo.CustomBinding, MovieScene))
2356     Вызывает BindingReferences->AddBinding(ObjectBindingID, MoveTemp(LocatorInfo.Locator), LocatorInfo.ResolveFlags, CopiedBinding)
2357     Если (CopiedBinding)
2359       Вызывает CopiedBinding->OnBindingAddedOrChanged(*MovieScene)
2363   Вызывает Sequencer->GetEvaluationState()->Invalidate(ObjectBindingID, Sequencer->GetFocusedTemplateID())
2366   Объявляет — TArrayView<TWeakObjectPtr<>> ObjectsInCurrentSequence = Sequencer->FindObjectsInCurrentSequence(ObjectBindingID);
2367   Объявляет — UClass* ObjectClass = nullptr;
2369   Перебор — for (TWeakObjectPtr<> Ptr : ObjectsInCurrentSequence)
2371     Если (UObject* BoundObject = Ptr.Get())
2373       Если (ObjectClass == nullptr)
2375         Записывает в ObjectClass значение BoundObject->GetClass()
2377       Иначе
2379         Записывает в ObjectClass значение UClass::FindCommonBase(BoundObject->GetClass(), ObjectClass)
2385   Если (ObjectsInCurrentSequence.Num() > 0)
2387     Объявляет — FMovieScenePossessable* Possessable = MovieScene->FindPossessable(ObjectBindingID);
2388     Если (Possessable && ObjectClass != nullptr)
2390       Если (ObjectsInCurrentSequence.Num() > 1)
2392         Объявляет — FString NewLabel = ObjectClass->GetName() + FString::Printf(TEXT(" (%d)"), ObjectsInCurrentSequence.Num());
2393         Вызывает Possessable->SetName(NewLabel)
2395       Иначе
2395         Если (AActor* Actor = Cast<AActor>(ObjectsInCurrentSequence[0].Get()))
2397           Вызывает Possessable->SetName(Actor->GetActorLabel())
2399         Иначе
2399           Если (UActorComponent* ActorComponent = Cast<UActorComponent>(ObjectsInCurrentSequence[0].Get()))
2401             Вызывает Possessable->SetName(ActorComponent->GetName())
2403           Иначе
2405             Вызывает Possessable->SetName(ObjectClass->GetName())
2408       Вызывает Possessable->SetPossessedObjectClass(ObjectClass)
2412   Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
2415   Цикл — for (int32 BindingIndex = 0; BindingIndex < BindingPropertyInfoList->Bindings.Num(); ++BindingIndex)
2417     Вызывает Sequencer->GetSpawnRegister().DestroySpawnedObject(ObjectBindingID, Sequencer->GetFocusedTemplateID(), Sequencer->GetSharedPlaybackState(), BindingIndex)
2421   Вызывает Sequencer->ForceEvaluate()
2424   Вызывает Sequencer->OnAddBinding(ObjectBindingID, MovieScene)
2427   Вызывает BindingPropertyInfoList->Bindings.Empty()
2428   Вызывает Algo::Transform(BindingReferences->GetReferences(ObjectBindingID), BindingPropertyInfoList->Bindings, [this](const FMovieSceneBindingReference& Reference) { UMovieSceneCustomBinding* CopiedBinding = nullptr; if (Reference.CustomBinding) { CopiedBinding = Cast<UMovieSceneCustomBinding>(StaticDuplicateObject(Reference.CustomBinding, this)); } return FMovieSceneBindingPropertyInfo{ Reference.Locator, Reference.ResolveFlags, CopiedBinding }; })
2441   Вызывает DetailsView->InvalidateCachedState()
```

<a id="sym-507671"></a>

## ULevelSequenceEditorSubsystem::OnFinishedChangingLocators::__anonc00161c31802

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 2429 · function

```
ULevelSequenceEditorSubsystem::OnFinishedChangingLocators::__anonc00161c31802(const FMovieSceneBindingReference& Reference)
```

Лямбда AST · строки 2429–2437

```
2428 Захват лямбды — [this]
2430 Объявляет — UMovieSceneCustomBinding* CopiedBinding = nullptr;
2431 Если (Reference.CustomBinding)
2433   Записывает в CopiedBinding значение Cast<UMovieSceneCustomBinding>(StaticDuplicateObject(Reference.CustomBinding, this))
2436 Возвращает FMovieSceneBindingPropertyInfo{ Reference.Locator, Reference.ResolveFlags, CopiedBinding }
```

<a id="sym-507672"></a>

## ULevelSequenceEditorSubsystem::OnFinishedChangingTrackRowMetadata

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 2445 · function

```
void ULevelSequenceEditorSubsystem::OnFinishedChangingTrackRowMetadata(const FPropertyChangedEvent & PropertyChangedEvent,TSharedRef<IDetailsView> DetailsView)
```

AST · строки 2445–2503

```
2447 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ChangeTrackRowMetadata", "Change Track Row Metadata"));
2449 Если (TrackRowMetadataHelperList.IsEmpty())
2451   Завершает вызов без значения
2454 Объявляет — TSharedPtr<ISequencer> Sequencer = GetActiveSequencer();
2455 Если (Sequencer == nullptr)
2457   Завершает вызов без значения
2459 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
2460 Если (!Sequence)
2462   Завершает вызов без значения
2465 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
2466 Если (!MovieScene)
2468   Завершает вызов без значения
2471 Вызывает MovieScene->Modify()
2472 Вызывает Sequence->Modify()
2474 Объявляет — TArray<TPair<UMovieSceneTrack*, int32>> SelectedTrackRows;
2476 Вызывает Sequencer->GetSelectedTrackRows(SelectedTrackRows)
2478 Вызывает ensure(SelectedTrackRows.Num() == TrackRowMetadataHelperList.Num())
2481 Цикл — for (int32 Index = 0; Index < TrackRowMetadataHelperList.Num(); ++Index)
2483   Объявляет — UMovieSceneTrack* Track = SelectedTrackRows[Index].Key;
2484   Объявляет — UMovieSceneTrackRowMetadataHelper* Helper = TrackRowMetadataHelperList[Index];
2485   Если (Track && Helper)
2487     Объявляет — FMovieSceneTrackRowMetadata& Metadata = Track->FindOrAddTrackRowMetadata(SelectedTrackRows[Index].Value);
2488     Записывает в Metadata значение Helper->TrackRowMetadata
2489     Если (Helper->TrackRowMetadata.ConditionContainer.Condition)
2491       Записывает в Metadata.ConditionContainer.Condition значение Cast<UMovieSceneCondition>(StaticDuplicateObject(Helper->TrackRowMetadata.ConditionContainer.Condition, MovieScene))
2496 Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
2499 Вызывает RefreshTrackRowMetadataDetails(&DetailsView.Get())
2502 Вызывает DetailsView->InvalidateCachedState()
```

<a id="sym-507673"></a>

## ULevelSequenceEditorSubsystem::GetRebindComponentNames

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 2505 · function

```
void ULevelSequenceEditorSubsystem::GetRebindComponentNames(TArray<FName> & OutComponentNames)
```

AST · строки 2505–2589

```
2507 Вызывает OutComponentNames.Empty()
2509 Объявляет — TSharedPtr<ISequencer> Sequencer = GetActiveSequencer();
2510 Если (Sequencer == nullptr)
2512   Завершает вызов без значения
2515 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
2516 Если (!Sequence)
2518   Завершает вызов без значения
2521 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
2522 Если (!MovieScene)
2524   Завершает вызов без значения
2527 Объявляет — TArray<FGuid> ObjectBindings;
2528 Вызывает Sequencer->GetSelectedObjects(ObjectBindings)
2529 Если (ObjectBindings.Num() == 0)
2531   Завершает вызов без значения
2534 Объявляет — FGuid ComponentGuid = ObjectBindings[0];
2536 Объявляет — FMovieScenePossessable* ComponentPossessable = MovieScene->FindPossessable(ComponentGuid);
2538 Объявляет — FGuid ActorParentGuid = ComponentPossessable ? ComponentPossessable->GetParent() : FGuid();
2540 Объявляет — TArrayView<TWeakObjectPtr<>> ObjectsInCurrentSequence = Sequencer->FindObjectsInCurrentSequence(ActorParentGuid);
2542 Объявляет — const AActor* Actor = nullptr;
2543 Перебор — for (TWeakObjectPtr<> Ptr : ObjectsInCurrentSequence)
2545   Записывает в Actor значение Cast<AActor>(Ptr.Get())
2546   Если (Actor)
2548     Выходит из ближайшего цикла или switch — break;
2552 Если (!Actor)
2554   Завершает вызов без значения
2557 Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
2558 Объявляет — const TSharedPtr<IClassViewerFilter>& GlobalClassFilter = ClassViewerModule.GetGlobalClassViewerFilter();
2559 Объявляет — TSharedRef<FClassViewerFilterFuncs> ClassFilterFuncs = ClassViewerModule.CreateFilterFuncs();
2560 Объявляет — FClassViewerInitializationOptions ClassViewerOptions = {};
2562 Перебор — for (UActorComponent* Component : Actor->GetComponents())
2564   Если (Component && ComponentPossessable && Component->GetName() != ComponentPossessable->GetName())
2566     Объявляет — bool bValidComponent = !Component->IsVisualizationComponent();
2568     Если (GlobalClassFilter.IsValid())
2571       Объявляет — static const FName SkeletalMeshComponentBudgetedClassName(TEXT("SkeletalMeshComponentBudgeted"));
2572       Если (Component->GetClass()->GetName() == SkeletalMeshComponentBudgetedClassName)
2574         Записывает в bValidComponent значение true
2576       Иначе
2578         Записывает в bValidComponent значение GlobalClassFilter->IsClassAllowed(ClassViewerOptions, Component->GetClass(), ClassFilterFuncs)
2582     Если (bValidComponent)
2584       Вызывает OutComponentNames.Add(Component->GetFName())
2588 Вызывает OutComponentNames.Sort(FNameFastLess())
```

<a id="sym-507674"></a>

## ULevelSequenceEditorSubsystem::RebindComponentMenu

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 2591 · function

```
void ULevelSequenceEditorSubsystem::RebindComponentMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 2591–2605

```
2593 Объявляет — TArray<FName> ComponentNames;
2594 Вызывает GetRebindComponentNames(ComponentNames)
2596 Перебор — for (const FName& ComponentName : ComponentNames)
2598   Объявляет — FText RebindComponentLabel = FText::FromName(ComponentName);
2599   Вызывает MenuBuilder.AddMenuEntry( RebindComponentLabel, FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this, ComponentName]() { RebindComponentInternal(ComponentName); } ) ) )
```

<a id="sym-507675"></a>

## ULevelSequenceEditorSubsystem::RebindComponentMenu::__anonc00161c31902

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 2603 · function

```
ULevelSequenceEditorSubsystem::RebindComponentMenu::__anonc00161c31902()
```

Лямбда AST · строки 2603–2603

```
2603 Захват лямбды — [this, ComponentName]
2603 Вызывает RebindComponentInternal(ComponentName)
```

<a id="sym-507676"></a>

## ULevelSequenceEditorSubsystem::RebindComponentInternal

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 2607 · function

```
void ULevelSequenceEditorSubsystem::RebindComponentInternal(const FName & ComponentName)
```

AST · строки 2607–2630

```
2609 Объявляет — TSharedPtr<ISequencer> Sequencer = GetActiveSequencer();
2610 Если (Sequencer == nullptr)
2612   Завершает вызов без значения
2615 Объявляет — TArray<FGuid> ObjectBindings;
2616 Вызывает Sequencer->GetSelectedObjects(ObjectBindings)
2617 Если (ObjectBindings.Num() == 0)
2619   Завершает вызов без значения
2622 Объявляет — TArray<FMovieSceneBindingProxy> BindingProxies;
2623 Перебор — for (const FGuid& ObjectBinding : ObjectBindings)
2625   Объявляет — FMovieSceneBindingProxy BindingProxy(ObjectBinding, Sequencer->GetFocusedMovieSceneSequence());
2626   Вызывает BindingProxies.Add(BindingProxy)
2629 Вызывает RebindComponent(BindingProxies, ComponentName)
```

<a id="sym-507677"></a>

## ULevelSequenceEditorSubsystem::RebindComponent

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 2632 · function

```
void ULevelSequenceEditorSubsystem::RebindComponent(const TArray<FMovieSceneBindingProxy> & PossessableBindings,const FName & ComponentName)
```

AST · строки 2632–2692

```
2634 Объявляет — TSharedPtr<ISequencer> Sequencer = GetActiveSequencer();
2635 Если (Sequencer == nullptr)
2637   Завершает вызов без значения
2640 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
2641 Если (!Sequence)
2643   Завершает вызов без значения
2646 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
2647 Если (!MovieScene)
2649   Завершает вызов без значения
2652 Объявляет — FScopedTransaction RebindComponent(LOCTEXT("RebindComponent", "Rebind Component"));
2654 Вызывает Sequence->Modify()
2655 Вызывает MovieScene->Modify()
2657 Объявляет — bool bAnythingChanged = false;
2658 Перебор — for (const FMovieSceneBindingProxy& PossessableBinding : PossessableBindings)
2660   Объявляет — FMovieScenePossessable* ComponentPossessable = MovieScene->FindPossessable(PossessableBinding.BindingID);
2662   Объявляет — FGuid ActorParentGuid = ComponentPossessable ? ComponentPossessable->GetParent() : FGuid();
2664   Объявляет — TArrayView<TWeakObjectPtr<>> ObjectsInCurrentSequence = Sequencer->FindObjectsInCurrentSequence(ActorParentGuid);
2666   Перебор — for (TWeakObjectPtr<> Ptr : ObjectsInCurrentSequence)
2668     Если (const AActor* Actor = Cast<AActor>(Ptr.Get()))
2670       Перебор — for (UActorComponent* Component : Actor->GetComponents())
2672         Если (Component->GetFName() == ComponentName)
2674           Объявляет — FGuid ComponentBinding = Sequence->CreatePossessable(Component);
2676           Если (PossessableBinding.BindingID.IsValid() && ComponentBinding.IsValid())
2678             Вызывает MovieScene->MoveBindingContents(PossessableBinding.BindingID, ComponentBinding)
2680             Записывает в bAnythingChanged значение true
2688 Если (bAnythingChanged)
2690   Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
```

<a id="sym-507678"></a>

## ULevelSequenceEditorSubsystem::GetBindingPropertyInfoList

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 2694 · function

```
UMovieSceneBindingPropertyInfoList * ULevelSequenceEditorSubsystem::GetBindingPropertyInfoList(TSharedRef<ISequencer> Sequencer)
```

AST · строки 2694–2703

```
2696 Объявляет — TObjectPtr<UMovieSceneBindingPropertyInfoList>* BindingPropertyInfoListPtr = BindingPropertyInfoLists.FindByPredicate([Sequencer](const TObjectPtr<UMovieSceneBindingPropertyInfoList>& List) { return List->Sequencer == Sequencer; });
2697 Если (BindingPropertyInfoListPtr)
2699   Возвращает *BindingPropertyInfoListPtr
2702 Возвращает nullptr
```

<a id="sym-507679"></a>

## ULevelSequenceEditorSubsystem::GetBindingPropertyInfoList::__anonc00161c31a02

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 2696 · function

```
ULevelSequenceEditorSubsystem::GetBindingPropertyInfoList::__anonc00161c31a02(const TObjectPtr<UMovieSceneBindingPropertyInfoList>& List)
```

Лямбда AST · строки 2696–2696

```
2696 Захват лямбды — [Sequencer]
2696 Возвращает List->Sequencer == Sequencer
```

<a id="sym-507680"></a>

## ULevelSequenceEditorSubsystem::RefreshBindingDetails

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 2705 · function

```
void ULevelSequenceEditorSubsystem::RefreshBindingDetails(IDetailsView * DetailsView,FGuid ObjectBindingID)
```

AST · строки 2705–2711

```
2707 Если (TSharedPtr<ISequencer> Sequencer = GetActiveSequencer())
2709   Вызывает RefreshBindingDetails(Sequencer.ToSharedRef(), DetailsView, ObjectBindingID)
```

<a id="sym-507681"></a>

## ULevelSequenceEditorSubsystem::RefreshBindingDetails

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 2713 · function

```
void ULevelSequenceEditorSubsystem::RefreshBindingDetails(TSharedRef<ISequencer> Sequencer,IDetailsView * DetailsView,FGuid ObjectBindingID)
```

AST · строки 2713–2751

```
2715 Если (DetailsView == nullptr)
2717   Завершает вызов без значения
2720 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
2721 Если (!Sequence)
2723   Завершает вызов без значения
2726 Объявляет — FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences();
2727 Если (!BindingReferences)
2729   Завершает вызов без значения
2732 Объявляет — UMovieSceneBindingPropertyInfoList* BindingPropertyInfoList = GetBindingPropertyInfoList(Sequencer);
2733 Если (!BindingPropertyInfoList)
2735   Завершает вызов без значения
2738 Вызывает BindingPropertyInfoList->Bindings.Empty()
2740 Вызывает Algo::Transform(BindingReferences->GetReferences(ObjectBindingID), BindingPropertyInfoList->Bindings, [this](const FMovieSceneBindingReference& Reference) { UMovieSceneCustomBinding* CopiedBinding = nullptr; if (Reference.CustomBinding) { CopiedBinding = Cast<UMovieSceneCustomBinding>(StaticDuplicateObject(Reference.CustomBinding, this)); } return FMovieSceneBindingPropertyInfo{ Reference.Locator, Reference.ResolveFlags, CopiedBinding }; })
2750 Вызывает DetailsView->SetObject(BindingPropertyInfoList, true)
```

<a id="sym-507682"></a>

## ULevelSequenceEditorSubsystem::RefreshBindingDetails::__anonc00161c31b02

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 2741 · function

```
ULevelSequenceEditorSubsystem::RefreshBindingDetails::__anonc00161c31b02(const FMovieSceneBindingReference& Reference)
```

Лямбда AST · строки 2741–2748

```
2740 Захват лямбды — [this]
2742 Объявляет — UMovieSceneCustomBinding* CopiedBinding = nullptr;
2743 Если (Reference.CustomBinding)
2745   Записывает в CopiedBinding значение Cast<UMovieSceneCustomBinding>(StaticDuplicateObject(Reference.CustomBinding, this))
2747 Возвращает FMovieSceneBindingPropertyInfo{ Reference.Locator, Reference.ResolveFlags, CopiedBinding }
```

<a id="sym-507683"></a>

## ULevelSequenceEditorSubsystem::RefreshTrackRowMetadataDetails

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 2753 · function

```
void ULevelSequenceEditorSubsystem::RefreshTrackRowMetadataDetails(IDetailsView * DetailsView)
```

AST · строки 2753–2799

```
2755 Если (DetailsView == nullptr)
2757   Завершает вызов без значения
2759 Объявляет — TSharedPtr<ISequencer> Sequencer = GetActiveSequencer();
2760 Если (Sequencer == nullptr)
2762   Завершает вызов без значения
2765 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
2766 Если (!Sequence)
2768   Завершает вызов без значения
2772 Объявляет — TArray<TPair<UMovieSceneTrack*, int32>> SelectedTrackRows;
2774 Вызывает Sequencer->GetSelectedTrackRows(SelectedTrackRows)
2776 Вызывает TrackRowMetadataHelperList.Empty()
2779 Цикл — for (int32 Index = 0; Index < SelectedTrackRows.Num(); ++Index)
2781   Объявляет — UMovieSceneTrack* Track = SelectedTrackRows[Index].Key;
2782   Объявляет — UMovieSceneTrackRowMetadataHelper* Helper = TrackRowMetadataHelperList.Add_GetRef(NewObject<UMovieSceneTrackRowMetadataHelper>(this));
2783   Если (Track && Helper)
2785     Записывает в Helper->OwnerTrack значение Track
2786     Если (const FMovieSceneTrackRowMetadata* Metadata = Track->FindTrackRowMetadata(SelectedTrackRows[Index].Value))
2788       Записывает в Helper->TrackRowMetadata значение *Metadata
2789       Если (Metadata->ConditionContainer.Condition)
2791         Записывает в Helper->TrackRowMetadata.ConditionContainer.Condition значение Cast<UMovieSceneCondition>(StaticDuplicateObject(Metadata->ConditionContainer.Condition, this))
2796 Объявляет — TArray<TWeakObjectPtr<UObject>> WeakHelpers;
2797 Вызывает Algo::Transform(TrackRowMetadataHelperList, WeakHelpers, [](TObjectPtr<UMovieSceneTrackRowMetadataHelper> HelperPtr) { return HelperPtr;})
2798 Вызывает DetailsView->SetObjects(WeakHelpers, true)
```

<a id="sym-507684"></a>

## ULevelSequenceEditorSubsystem::RefreshTrackRowMetadataDetails::__anonc00161c31c02

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 2797 · function

```
ULevelSequenceEditorSubsystem::RefreshTrackRowMetadataDetails::__anonc00161c31c02(TObjectPtr<UMovieSceneTrackRowMetadataHelper> HelperPtr)
```

Лямбда AST · строки 2797–2797

```
2797 Захват лямбды — []
2797 Возвращает HelperPtr
```

<a id="sym-507685"></a>

## ULevelSequenceEditorSubsystem::AddChangeBindingTypeMenu

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 2802 · function

```
void ULevelSequenceEditorSubsystem::AddChangeBindingTypeMenu(FMenuBuilder & MenuBuilder,TSharedRef<ISequencer> Sequencer,const TArray<FSequencerChangeBindingInfo> & BindingsToChange,bool bConvert,TFunction<void ()> OnBindingChanged)
```

AST · строки 2802–2993

```
2804 Объявляет — using namespace UE::Sequencer;
2806 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
2807 Объявляет — UMovieScene* MovieScene = Sequence ? Sequence->GetMovieScene() : nullptr;
2809 Если (!MovieScene || BindingsToChange.IsEmpty())
2811   Завершает вызов без значения
2814 Объявляет — const TWeakPtr<ISequencer> WeakSequencer = Sequencer;
2816 Если (BindingsToChange.Num() == 1)
2819   Объявляет — TSharedPtr<FProxyObjectBindingIDPicker> ProxyPicker = MakeShared<FProxyObjectBindingIDPicker>(Sequencer, BindingsToChange[0].BindingID, [this, WeakSequencer, Sequence, BindingsToChange, OnBindingChanged](FMovieSceneObjectBindingID ID){ if (TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin()) { auto OnChanged = [Sequence, ID](FGuid BindingID, int32 BindingIndex) { if (FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences()) { BindingReferences->AddOrReplaceBinding(BindingID, FUniversalObjectLocator(), BindingIndex); } return Sequence->GetMovieScene()->FindPossessable(BindingID); }; this->ChangeBindingTypes( SequencerPtr.ToSharedRef(), BindingsToChange, OnChanged, OnBindingChanged ); } });
2842   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("ConvertToProxy", "Proxy Binding"), LOCTEXT("ConvertToProxyTooltip", "Convert selected binding(s) to a proxy binding that simply references a binding in another sequence"), FNewMenuDelegate::CreateLambda([ProxyPicker](FMenuBuilder& SubMenuBuilder) { ProxyPicker->GetPickerMenu(SubMenuBuilder); }), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Sequencer.ProxyIconOverlay") )
2854 Если (!bConvert || Algo::AllOf(BindingsToChange, [this, Sequencer, Sequence, MovieScene](const FSequencerChangeBindingInfo& BindingInfo) { return FSequencerUtilities::CanConvertToPossessable(Sequencer, BindingInfo.BindingID, BindingInfo.BindingIndex); }))
2858   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ConvertToPossessable", "Possessable"), bConvert ? LOCTEXT("ConvertToPossessableTooltip", "Convert selected binding(s) to a possessable") : LOCTEXT("ChangeToPossessableTooltip", "Reset selected binding(s) to a new possessable"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this, WeakSequencer, Sequence, BindingsToChange, bConvert, OnBindingChanged]() { const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin(); if (!Sequencer) { return; } const TSharedRef<ISequencer> SequencerRef = Sequencer.ToSharedRef(); ChangeBindingTypes(SequencerRef, BindingsToChange, [SequencerRef, Sequence, bConvert](FGuid BindingID, int32 BindingIndex) { if (bConvert) { return FSequencerUtilities::ConvertToPossessable(SequencerRef, BindingID, BindingIndex); } else if (FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences()) { BindingReferences->AddOrReplaceBinding(BindingID, FUniversalObjectLocator(), BindingIndex); return Sequence->GetMovieScene()->FindPossessable(BindingID); } return (FMovieScenePossessable*)nullptr; }, OnBindingChanged); })))
2892 Объявляет — TArrayView<const TSubclassOf<UMovieSceneCustomBinding>> PrioritySortedCustomBindingTypes = Sequencer->GetSupportedCustomBindingTypes();
2893 Объявляет — TArray<const TSubclassOf<UMovieSceneCustomBinding>> EngineClasses;
2894 Объявляет — TArray<const TSubclassOf<UMovieSceneCustomBinding>> UserClasses;
2895 Перебор — for (const TSubclassOf<UMovieSceneCustomBinding>& CustomBindingType : PrioritySortedCustomBindingTypes)
2897   Объявляет — FString PackagePathName = CustomBindingType->GetPackage()->GetPathName();
2898   Если (PackagePathName.StartsWith(TEXT("/Engine")) || PackagePathName.StartsWith(TEXT("/Script")))
2900     Вызывает EngineClasses.Add(CustomBindingType)
2902   Иначе
2904     Вызывает UserClasses.Add(CustomBindingType)
2909 Перебор — for (const TSubclassOf<UMovieSceneCustomBinding>& CustomBindingType : EngineClasses)
2911   Объявляет — FString BindingTypePath = CustomBindingType->GetPathName();
2912   Объявляет — FString OtherPath = CustomBindingType->GetPackage()->GetPathName();
2915   Если (!bConvert || Algo::AllOf(BindingsToChange, [this, &Sequence, &MovieScene, CustomBindingType, Sequencer](const FSequencerChangeBindingInfo& BindingInfo) { return FSequencerUtilities::CanConvertToCustomBinding(Sequencer, BindingInfo.BindingID, CustomBindingType, BindingInfo.BindingIndex); }))
2921     Если (CustomBindingType == UMovieSceneSpawnableDirectorBlueprintBinding::StaticClass() || CustomBindingType == UMovieSceneReplaceableDirectorBlueprintBinding::StaticClass())
2925       Вызывает MenuBuilder.AddSubMenu( FText::Format(LOCTEXT("ConvertToDirectorBlueprintBinding", "{0}..."), CustomBindingType->GetDefaultObject<UMovieSceneCustomBinding>()->GetBindingTypePrettyName()), bConvert ? FText::Format(LOCTEXT("ConvertToCustomBindingTooltip", "Convert selected binding to {0}"), CustomBindingType->GetDefaultObject<UMovieSceneCustomBinding>()->GetBindingTypePrettyName()) : FText::Format(LOCTEXT("ChangeToCustomBindingTooltip", "Reset selected binding to a new {0}"), CustomBindingType->GetDefaultObject<UMovieSceneCustomBinding>()->GetBindingTypePrettyName()), FNewMenuDelegate::CreateLambda([this, WeakSequencer, BindingsToChange, bConvert, OnBindingChanged, CustomBindingType](FMenuBuilder& SubMenuBuilder) { if (TSharedPtr<ISequencer> PinnedSequencer = WeakSequencer.Pin()) { FillDirectorBlueprintBindingSubMenu(SubMenuBuilder, PinnedSequencer.ToSharedRef(), BindingsToChange, bConvert, OnBindingChanged, CustomBindingType); } }), false, CustomBindingType->GetDefaultObject<UMovieSceneCustomBinding>()->GetBindingTrackCustomIconOverlay() )
2940     Иначе
2942       Вызывает MenuBuilder.AddMenuEntry( CustomBindingType->GetDefaultObject<UMovieSceneCustomBinding>()->GetBindingTypePrettyName(), bConvert ? FText::Format(LOCTEXT("ConvertToCustomBindingTooltip", "Convert selected binding to {0}"), CustomBindingType->GetDefaultObject<UMovieSceneCustomBinding>()->GetBindingTypePrettyName()) : FText::Format(LOCTEXT("ChangeToCustomBindingTooltip", "Reset selected binding to a new {0}"), CustomBindingType->GetDefaultObject<UMovieSceneCustomBinding>()->GetBindingTypePrettyName()), CustomBindingType->GetDefaultObject<UMovieSceneCustomBinding>()->GetBindingTrackCustomIconOverlay(), FUIAction(FExecuteAction::CreateLambda([this, WeakSequencer, CustomBindingType, Sequence, bConvert, BindingsToChange, OnBindingChanged]() { const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin(); if (!Sequencer) { return; } const TSharedRef<ISequencer> SequencerRef = Sequencer.ToSharedRef(); ChangeBindingTypes(SequencerRef, BindingsToChange, [SequencerRef, Sequence, bConvert, CustomBindingType](FGuid BindingID, int32 BindingIndex) { if (bConvert) { return FSequencerUtilities::ConvertToCustomBinding(SequencerRef, BindingID, CustomBindingType, BindingIndex); } else if (FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences()) { BindingReferences->AddOrReplaceBinding(BindingID, NewObject<UMovieSceneCustomBinding>(Sequence->GetMovieScene(), CustomBindingType), BindingIndex); return Sequence->GetMovieScene()->FindPossessable(BindingID); } return (FMovieScenePossessable*)nullptr; }, OnBindingChanged); })))
2977 Вызывает MenuBuilder.AddSeparator()
2980 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("CustomBindings", "Custom Bindings..."), LOCTEXT("CustomBindingsTooltip", "Choose or create a custom binding type"), FNewMenuDelegate::CreateLambda([this, WeakSequencer, BindingsToChange, bConvert, OnBindingChanged, UserClasses](FMenuBuilder& SubMenuBuilder) { if (TSharedPtr<ISequencer> PinnedSequencer = WeakSequencer.Pin()) { FillBindingClassSubMenu(SubMenuBuilder, PinnedSequencer.ToSharedRef(), BindingsToChange, bConvert, OnBindingChanged, UserClasses); } }), false )
```

<a id="sym-507686"></a>

## ULevelSequenceEditorSubsystem::AddChangeBindingTypeMenu::__anonc00161c31d02

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 2819 · function

```
ULevelSequenceEditorSubsystem::AddChangeBindingTypeMenu::__anonc00161c31d02(FMovieSceneObjectBindingID ID)
```

Лямбда AST · строки 2819–2840

```
2819 Захват лямбды — [this, WeakSequencer, Sequence, BindingsToChange, OnBindingChanged]
2821 Если (TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin())
2823   Объявляет — auto OnChanged = [Sequence, ID](FGuid BindingID, int32 BindingIndex) { if (FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences()) { BindingReferences->AddOrReplaceBinding(BindingID, FUniversalObjectLocator(), BindingIndex); } return Sequence->GetMovieScene()->FindPossessable(BindingID); };
2833   Вызывает this->ChangeBindingTypes( SequencerPtr.ToSharedRef(), BindingsToChange, OnChanged, OnBindingChanged )
```

<a id="sym-507687"></a>

## ULevelSequenceEditorSubsystem::AddChangeBindingTypeMenu::__anonc00161c31d02::__anonc00161c31e02

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 2824 · function

```
ULevelSequenceEditorSubsystem::AddChangeBindingTypeMenu::__anonc00161c31d02::__anonc00161c31e02(FGuid BindingID, int32 BindingIndex)
```

Лямбда AST · строки 2824–2831

```
2823 Захват лямбды — [Sequence, ID]
2825 Если (FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences())
2827   Вызывает BindingReferences->AddOrReplaceBinding(BindingID, FUniversalObjectLocator(), BindingIndex)
2830 Возвращает Sequence->GetMovieScene()->FindPossessable(BindingID)
```

<a id="sym-507688"></a>

## ULevelSequenceEditorSubsystem::AddChangeBindingTypeMenu::__anonc00161c31f02

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 2845 · function

```
ULevelSequenceEditorSubsystem::AddChangeBindingTypeMenu::__anonc00161c31f02(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 2845–2847

```
2845 Захват лямбды — [ProxyPicker]
2846 Вызывает ProxyPicker->GetPickerMenu(SubMenuBuilder)
```

<a id="sym-507689"></a>

## ULevelSequenceEditorSubsystem::AddChangeBindingTypeMenu::__anonc00161c32002

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 2854 · function

```
ULevelSequenceEditorSubsystem::AddChangeBindingTypeMenu::__anonc00161c32002(const FSequencerChangeBindingInfo& BindingInfo)
```

Лямбда AST · строки 2854–2856

```
2854 Захват лямбды — [this, Sequencer, Sequence, MovieScene]
2855 Возвращает FSequencerUtilities::CanConvertToPossessable(Sequencer, BindingInfo.BindingID, BindingInfo.BindingIndex)
```

<a id="sym-507690"></a>

## ULevelSequenceEditorSubsystem::AddChangeBindingTypeMenu::__anonc00161c32102

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 2863 · function

```
ULevelSequenceEditorSubsystem::AddChangeBindingTypeMenu::__anonc00161c32102()
```

Лямбда AST · строки 2863–2887

```
2862 Захват лямбды — [this, WeakSequencer, Sequence, BindingsToChange, bConvert, OnBindingChanged]
2864 Объявляет — const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
2865 Если (!Sequencer)
2867   Завершает вызов без значения
2870 Объявляет — const TSharedRef<ISequencer> SequencerRef = Sequencer.ToSharedRef();
2872 Вызывает ChangeBindingTypes(SequencerRef, BindingsToChange, [SequencerRef, Sequence, bConvert](FGuid BindingID, int32 BindingIndex) { if (bConvert) { return FSequencerUtilities::ConvertToPossessable(SequencerRef, BindingID, BindingIndex); } else if (FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences()) { BindingReferences->AddOrReplaceBinding(BindingID, FUniversalObjectLocator(), BindingIndex); return Sequence->GetMovieScene()->FindPossessable(BindingID); } return (FMovieScenePossessable*)nullptr; }, OnBindingChanged)
```

<a id="sym-507691"></a>

## ULevelSequenceEditorSubsystem::AddChangeBindingTypeMenu::__anonc00161c32102::__anonc00161c32202

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 2873 · function

```
ULevelSequenceEditorSubsystem::AddChangeBindingTypeMenu::__anonc00161c32102::__anonc00161c32202(FGuid BindingID, int32 BindingIndex)
```

Лямбда AST · строки 2873–2884

```
2872 Захват лямбды — [SequencerRef, Sequence, bConvert]
2874 Если (bConvert)
2876   Возвращает FSequencerUtilities::ConvertToPossessable(SequencerRef, BindingID, BindingIndex)
2878 Иначе
2878   Если (FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences())
2880     Вызывает BindingReferences->AddOrReplaceBinding(BindingID, FUniversalObjectLocator(), BindingIndex)
2881     Возвращает Sequence->GetMovieScene()->FindPossessable(BindingID)
2883 Возвращает (FMovieScenePossessable*)nullptr
```

<a id="sym-507692"></a>

## ULevelSequenceEditorSubsystem::AddChangeBindingTypeMenu::__anonc00161c32302

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 2916 · function

```
ULevelSequenceEditorSubsystem::AddChangeBindingTypeMenu::__anonc00161c32302(const FSequencerChangeBindingInfo& BindingInfo)
```

Лямбда AST · строки 2916–2918

```
2915 Захват лямбды — [this, &Sequence, &MovieScene, CustomBindingType, Sequencer]
2917 Возвращает FSequencerUtilities::CanConvertToCustomBinding(Sequencer, BindingInfo.BindingID, CustomBindingType, BindingInfo.BindingIndex)
```

<a id="sym-507693"></a>

## ULevelSequenceEditorSubsystem::AddChangeBindingTypeMenu::__anonc00161c32402

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 2930 · function

```
ULevelSequenceEditorSubsystem::AddChangeBindingTypeMenu::__anonc00161c32402(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 2930–2935

```
2929 Захват лямбды — [this, WeakSequencer, BindingsToChange, bConvert, OnBindingChanged, CustomBindingType]
2931 Если (TSharedPtr<ISequencer> PinnedSequencer = WeakSequencer.Pin())
2933   Вызывает FillDirectorBlueprintBindingSubMenu(SubMenuBuilder, PinnedSequencer.ToSharedRef(), BindingsToChange, bConvert, OnBindingChanged, CustomBindingType)
```

<a id="sym-507694"></a>

## ULevelSequenceEditorSubsystem::AddChangeBindingTypeMenu::__anonc00161c32502

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 2948 · function

```
ULevelSequenceEditorSubsystem::AddChangeBindingTypeMenu::__anonc00161c32502()
```

Лямбда AST · строки 2948–2972

```
2947 Захват лямбды — [this, WeakSequencer, CustomBindingType, Sequence, bConvert, BindingsToChange, OnBindingChanged]
2949 Объявляет — const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
2950 Если (!Sequencer)
2952   Завершает вызов без значения
2955 Объявляет — const TSharedRef<ISequencer> SequencerRef = Sequencer.ToSharedRef();
2956 Вызывает ChangeBindingTypes(SequencerRef, BindingsToChange, [SequencerRef, Sequence, bConvert, CustomBindingType](FGuid BindingID, int32 BindingIndex) { if (bConvert) { return FSequencerUtilities::ConvertToCustomBinding(SequencerRef, BindingID, CustomBindingType, BindingIndex); } else if (FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences()) { BindingReferences->AddOrReplaceBinding(BindingID, NewObject<UMovieSceneCustomBinding>(Sequence->GetMovieScene(), CustomBindingType), BindingIndex); return Sequence->GetMovieScene()->FindPossessable(BindingID); } return (FMovieScenePossessable*)nullptr; }, OnBindingChanged)
```

<a id="sym-507695"></a>

## ULevelSequenceEditorSubsystem::AddChangeBindingTypeMenu::__anonc00161c32502::__anonc00161c32602

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 2957 · function

```
ULevelSequenceEditorSubsystem::AddChangeBindingTypeMenu::__anonc00161c32502::__anonc00161c32602(FGuid BindingID, int32 BindingIndex)
```

Лямбда AST · строки 2957–2970

```
2956 Захват лямбды — [SequencerRef, Sequence, bConvert, CustomBindingType]
2958 Если (bConvert)
2960   Возвращает FSequencerUtilities::ConvertToCustomBinding(SequencerRef, BindingID, CustomBindingType, BindingIndex)
2962 Иначе
2962   Если (FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences())
2964     Вызывает BindingReferences->AddOrReplaceBinding(BindingID, NewObject<UMovieSceneCustomBinding>(Sequence->GetMovieScene(), CustomBindingType), BindingIndex)
2967     Возвращает Sequence->GetMovieScene()->FindPossessable(BindingID)
2969 Возвращает (FMovieScenePossessable*)nullptr
```

<a id="sym-507696"></a>

## ULevelSequenceEditorSubsystem::AddChangeBindingTypeMenu::__anonc00161c32702

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 2984 · function

```
ULevelSequenceEditorSubsystem::AddChangeBindingTypeMenu::__anonc00161c32702(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 2984–2989

```
2983 Захват лямбды — [this, WeakSequencer, BindingsToChange, bConvert, OnBindingChanged, UserClasses]
2985 Если (TSharedPtr<ISequencer> PinnedSequencer = WeakSequencer.Pin())
2987   Вызывает FillBindingClassSubMenu(SubMenuBuilder, PinnedSequencer.ToSharedRef(), BindingsToChange, bConvert, OnBindingChanged, UserClasses)
```

<a id="sym-507697"></a>

## ULevelSequenceEditorSubsystem::FillDirectorBlueprintBindingSubMenu

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 2995 · function

```
void ULevelSequenceEditorSubsystem::FillDirectorBlueprintBindingSubMenu(FMenuBuilder & MenuBuilder,TSharedRef<ISequencer> Sequencer,const TArray<FSequencerChangeBindingInfo> & BindingsToChange,bool bConvert,TFunction<void ()> OnBindingChanged,const TSubclassOf<UMovieSceneCustomBinding> & CustomBindingType)
```

AST · строки 2995–3078

```
2997 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
2998 Объявляет — UMovieScene* MovieScene = Sequence ? Sequence->GetMovieScene() : nullptr;
2999 Объявляет — const TWeakPtr<ISequencer> WeakSequencer = Sequencer;
3000 Если (Sequence)
3002   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CreateBindingEndpoint_Text", "Create New Binding Endpoint"), LOCTEXT("CreateBindingEndpoint_Tooltip", "Creates a new binding endpoint in this sequence's blueprint."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Sequencer.CreateEventBinding"), FUIAction( FExecuteAction::CreateLambda([this, WeakSequencer, CustomBindingType, Sequence, bConvert, BindingsToChange, OnBindingChanged]() { const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin(); if (!Sequencer) { return; } const TSharedRef<ISequencer> SequencerRef = Sequencer.ToSharedRef(); if (Sequence) { // Change or convert the binding ChangeBindingTypes(SequencerRef, BindingsToChange, [SequencerRef, Sequence, bConvert, CustomBindingType](FGuid BindingID, int32 BindingIndex) { FMovieScenePossessable* NewPossessable = nullptr; if (FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences()) { if (bConvert) { NewPossessable = FSequencerUtilities::ConvertToCustomBinding(SequencerRef, BindingID, CustomBindingType, BindingIndex); } else { BindingReferences->AddOrReplaceBinding(BindingID, NewObject<UMovieSceneCustomBinding>(Sequence->GetMovieScene(), CustomBindingType), BindingIndex); NewPossessable = Sequence->GetMovieScene()->FindPossessable(BindingID); } UMovieSceneCustomBinding* NewCustomBinding = BindingReferences->GetCustomBinding(BindingID, BindingIndex); TArray<void*> RawData; if (UMovieSceneReplaceableDirectorBlueprintBinding* ReplaceableBinding = Cast<UMovieSceneReplaceableDirectorBlueprintBinding>(NewCustomBinding)) { RawData.Add(&ReplaceableBinding->DynamicBinding); } else if (UMovieSceneSpawnableDirectorBlueprintBinding* SpawnableBinding = Cast<UMovieSceneSpawnableDirectorBlueprintBinding>(NewCustomBinding)) { RawData.Add(&SpawnableBinding->DynamicBinding); } // Create temporary director blueprint binding customization for use in creating the endpoint TSharedRef<FMovieSceneDynamicBindingCustomization> BlueprintBindingCustomization = StaticCastSharedRef<FMovieSceneDynamicBindingCustomization>(FMovieSceneDynamicBindingCustomization::MakeInstance(Sequence->GetMovieScene(), BindingID, BindingIndex)); BlueprintBindingCustomization->SetRawData(RawData); BlueprintBindingCustomization->CreateEndpoint(); } return NewPossessable; }, OnBindingChanged); } } ) ))
3063   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("CreateQuickBinding_Text", "Quick Bind"), LOCTEXT("CreateQuickBinding_Tooltip", "Shows a list of functions in this sequence's blueprint that can be used for bindings."), FNewMenuDelegate::CreateLambda([this, WeakSequencer, BindingsToChange, bConvert, OnBindingChanged, CustomBindingType](FMenuBuilder& SubMenuBuilder) { if (TSharedPtr<ISequencer> PinnedSequencer = WeakSequencer.Pin()) { PopulateQuickBindSubMenu(SubMenuBuilder, PinnedSequencer.ToSharedRef(), BindingsToChange, bConvert, OnBindingChanged, CustomBindingType); } }), false /* bInOpenSubMenuOnClick */, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Sequencer.CreateQuickBinding"), false /* bInShouldWindowAfterMenuSelection */ )
```

<a id="sym-507698"></a>

## ULevelSequenceEditorSubsystem::FillDirectorBlueprintBindingSubMenu::__anonc00161c32802

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 3008 · function

```
ULevelSequenceEditorSubsystem::FillDirectorBlueprintBindingSubMenu::__anonc00161c32802()
```

Лямбда AST · строки 3008–3059

```
3007 Захват лямбды — [this, WeakSequencer, CustomBindingType, Sequence, bConvert, BindingsToChange, OnBindingChanged]
3009 Объявляет — const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
3010 Если (!Sequencer)
3012   Завершает вызов без значения
3015 Объявляет — const TSharedRef<ISequencer> SequencerRef = Sequencer.ToSharedRef();
3017 Если (Sequence)
3020   Вызывает ChangeBindingTypes(SequencerRef, BindingsToChange, [SequencerRef, Sequence, bConvert, CustomBindingType](FGuid BindingID, int32 BindingIndex) { FMovieScenePossessable* NewPossessable = nullptr; if (FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences()) { if (bConvert) { NewPossessable = FSequencerUtilities::ConvertToCustomBinding(SequencerRef, BindingID, CustomBindingType, BindingIndex); } else { BindingReferences->AddOrReplaceBinding(BindingID, NewObject<UMovieSceneCustomBinding>(Sequence->GetMovieScene(), CustomBindingType), BindingIndex); NewPossessable = Sequence->GetMovieScene()->FindPossessable(BindingID); } UMovieSceneCustomBinding* NewCustomBinding = BindingReferences->GetCustomBinding(BindingID, BindingIndex); TArray<void*> RawData; if (UMovieSceneReplaceableDirectorBlueprintBinding* ReplaceableBinding = Cast<UMovieSceneReplaceableDirectorBlueprintBinding>(NewCustomBinding)) { RawData.Add(&ReplaceableBinding->DynamicBinding); } else if (UMovieSceneSpawnableDirectorBlueprintBinding* SpawnableBinding = Cast<UMovieSceneSpawnableDirectorBlueprintBinding>(NewCustomBinding)) { RawData.Add(&SpawnableBinding->DynamicBinding); } // Create temporary director blueprint binding customization for use in creating the endpoint TSharedRef<FMovieSceneDynamicBindingCustomization> BlueprintBindingCustomization = StaticCastSharedRef<FMovieSceneDynamicBindingCustomization>(FMovieSceneDynamicBindingCustomization::MakeInstance(Sequence->GetMovieScene(), BindingID, BindingIndex)); BlueprintBindingCustomization->SetRawData(RawData); BlueprintBindingCustomization->CreateEndpoint(); } return NewPossessable; }, OnBindingChanged)
```

<a id="sym-507699"></a>

## ULevelSequenceEditorSubsystem::FillDirectorBlueprintBindingSubMenu::__anonc00161c32802::__anonc00161c32902

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 3021 · function

```
ULevelSequenceEditorSubsystem::FillDirectorBlueprintBindingSubMenu::__anonc00161c32802::__anonc00161c32902(FGuid BindingID, int32 BindingIndex)
```

Лямбда AST · строки 3021–3056

```
3020 Захват лямбды — [SequencerRef, Sequence, bConvert, CustomBindingType]
3022 Объявляет — FMovieScenePossessable* NewPossessable = nullptr;
3023 Если (FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences())
3025   Если (bConvert)
3027     Записывает в NewPossessable значение FSequencerUtilities::ConvertToCustomBinding(SequencerRef, BindingID, CustomBindingType, BindingIndex)
3029   Иначе
3031     Вызывает BindingReferences->AddOrReplaceBinding(BindingID, NewObject<UMovieSceneCustomBinding>(Sequence->GetMovieScene(), CustomBindingType), BindingIndex)
3034     Записывает в NewPossessable значение Sequence->GetMovieScene()->FindPossessable(BindingID)
3037   Объявляет — UMovieSceneCustomBinding* NewCustomBinding = BindingReferences->GetCustomBinding(BindingID, BindingIndex);
3039   Объявляет — TArray<void*> RawData;
3040   Если (UMovieSceneReplaceableDirectorBlueprintBinding* ReplaceableBinding = Cast<UMovieSceneReplaceableDirectorBlueprintBinding>(NewCustomBinding))
3042     Вызывает RawData.Add(&ReplaceableBinding->DynamicBinding)
3044   Иначе
3044     Если (UMovieSceneSpawnableDirectorBlueprintBinding* SpawnableBinding = Cast<UMovieSceneSpawnableDirectorBlueprintBinding>(NewCustomBinding))
3046       Вызывает RawData.Add(&SpawnableBinding->DynamicBinding)
3050   Объявляет — TSharedRef<FMovieSceneDynamicBindingCustomization> BlueprintBindingCustomization = StaticCastSharedRef<FMovieSceneDynamicBindingCustomization>(FMovieSceneDynamicBindingCustomization::MakeInstance(Sequence->GetMovieScene(), BindingID, BindingIndex));
3051   Вызывает BlueprintBindingCustomization->SetRawData(RawData)
3052   Вызывает BlueprintBindingCustomization->CreateEndpoint()
3055 Возвращает NewPossessable
```

<a id="sym-507700"></a>

## ULevelSequenceEditorSubsystem::FillDirectorBlueprintBindingSubMenu::__anonc00161c32a02

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 3067 · function

```
ULevelSequenceEditorSubsystem::FillDirectorBlueprintBindingSubMenu::__anonc00161c32a02(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 3067–3072

```
3066 Захват лямбды — [this, WeakSequencer, BindingsToChange, bConvert, OnBindingChanged, CustomBindingType]
3068 Если (TSharedPtr<ISequencer> PinnedSequencer = WeakSequencer.Pin())
3070   Вызывает PopulateQuickBindSubMenu(SubMenuBuilder, PinnedSequencer.ToSharedRef(), BindingsToChange, bConvert, OnBindingChanged, CustomBindingType)
```

<a id="sym-507701"></a>

## ULevelSequenceEditorSubsystem::PopulateQuickBindSubMenu

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 3080 · function

```
void ULevelSequenceEditorSubsystem::PopulateQuickBindSubMenu(FMenuBuilder & MenuBuilder,TSharedRef<ISequencer> Sequencer,const TArray<FSequencerChangeBindingInfo> & BindingsToChange,bool bConvert,TFunction<void ()> OnBindingChanged,const TSubclassOf<UMovieSceneCustomBinding> & CustomBindingType)
```

AST · строки 3080–3154

```
3082 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
3083 Объявляет — UMovieScene* MovieScene = Sequence ? Sequence->GetMovieScene() : nullptr;
3085 Если (!MovieScene || BindingsToChange.IsEmpty())
3087   Завершает вызов без значения
3090 Объявляет — TSharedRef<FMovieSceneDynamicBindingCustomization> BlueprintBindingCustomization = StaticCastSharedRef<FMovieSceneDynamicBindingCustomization>(FMovieSceneDynamicBindingCustomization::MakeInstance(Sequence->GetMovieScene(), BindingsToChange[0].BindingID, BindingsToChange[0].BindingIndex));
3092 Объявляет — const TWeakPtr<ISequencer> WeakSequencer = Sequencer;
3094 Вызывает BlueprintBindingCustomization->PopulateQuickBindSubMenu(MenuBuilder, Sequence, FOnQuickBindActionSelected::CreateLambda([this, WeakSequencer, BindingsToChange, Sequence, bConvert, OnBindingChanged, CustomBindingType] ( const TArray<TSharedPtr<FEdGraphSchemaAction>>& SelectedAction, ESelectInfo::Type InSelectionType, UBlueprint* Blueprint, FMovieSceneDirectorBlueprintEndpointDefinition EndpointDefinition ) { const TSharedPtr<ISequencer> PinnedSequencer = WeakSequencer.Pin(); if (!PinnedSequencer) { return; } if (!SelectedAction.IsEmpty()) { const TSharedRef<ISequencer> SequencerRef = PinnedSequencer.ToSharedRef(); // Change or convert the binding ChangeBindingTypes(SequencerRef, BindingsToChange, [SequencerRef, Sequence, bConvert, OnBindingChanged, CustomBindingType, &SelectedAction, InSelectionType, Blueprint, EndpointDefinition](FGuid BindingID, int32 BindingIndex) { FMovieScenePossessable* NewPossessable = nullptr; if (FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences()) { if (bConvert) { NewPossessable = FSequencerUtilities::ConvertToCustomBinding(SequencerRef, BindingID, CustomBindingType, BindingIndex); } else { BindingReferences->AddOrReplaceBinding(BindingID, NewObject<UMovieSceneCustomBinding>(Sequence->GetMovieScene(), CustomBindingType), BindingIndex); NewPossessable = Sequence->GetMovieScene()->FindPossessable(BindingID); } UMovieSceneCustomBinding* NewCustomBinding = BindingReferences->GetCustomBinding(BindingID, BindingIndex); TArray<void*> RawData; if (UMovieSceneReplaceableDirectorBlueprintBinding* ReplaceableBinding = Cast<UMovieSceneReplaceableDirectorBlueprintBinding>(NewCustomBinding)) { RawData.Add(&ReplaceableBinding->DynamicBinding); } else if (UMovieSceneSpawnableDirectorBlueprintBinding* SpawnableBinding = Cast<UMovieSceneSpawnableDirectorBlueprintBinding>(NewCustomBinding)) { RawData.Add(&SpawnableBinding->DynamicBinding); } // Create temporary director blueprint binding customization for use in creating the endpoint TSharedRef<FMovieSceneDynamicBindingCustomization> BlueprintBindingCustomization = StaticCastSharedRef<FMovieSceneDynamicBindingCustomization>(FMovieSceneDynamicBindingCustomization::MakeInstance(Sequence->GetMovieScene(), BindingID, BindingIndex)); BlueprintBindingCustomization->SetRawData(RawData); BlueprintBindingCustomization->HandleQuickBindActionSelected(SelectedAction, InSelectionType, Blueprint, EndpointDefinition); } return NewPossessable; }, OnBindingChanged); } }))
```

<a id="sym-507702"></a>

## ULevelSequenceEditorSubsystem::PopulateQuickBindSubMenu::__anonc00161c32b02

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 3103 · function

```
ULevelSequenceEditorSubsystem::PopulateQuickBindSubMenu::__anonc00161c32b02( const TArray<TSharedPtr<FEdGraphSchemaAction>>& SelectedAction, ESelectInfo::Type InSelectionType, UBlueprint* Blueprint, FMovieSceneDirectorBlueprintEndpointDefinition EndpointDefinition )
```

Лямбда AST · строки 3103–3153

```
3096 Захват лямбды — [this, WeakSequencer, BindingsToChange, Sequence, bConvert, OnBindingChanged, CustomBindingType]
3104 Объявляет — const TSharedPtr<ISequencer> PinnedSequencer = WeakSequencer.Pin();
3105 Если (!PinnedSequencer)
3107   Завершает вызов без значения
3110 Если (!SelectedAction.IsEmpty())
3112   Объявляет — const TSharedRef<ISequencer> SequencerRef = PinnedSequencer.ToSharedRef();
3114   Вызывает ChangeBindingTypes(SequencerRef, BindingsToChange, [SequencerRef, Sequence, bConvert, OnBindingChanged, CustomBindingType, &SelectedAction, InSelectionType, Blueprint, EndpointDefinition](FGuid BindingID, int32 BindingIndex) { FMovieScenePossessable* NewPossessable = nullptr; if (FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences()) { if (bConvert) { NewPossessable = FSequencerUtilities::ConvertToCustomBinding(SequencerRef, BindingID, CustomBindingType, BindingIndex); } else { BindingReferences->AddOrReplaceBinding(BindingID, NewObject<UMovieSceneCustomBinding>(Sequence->GetMovieScene(), CustomBindingType), BindingIndex); NewPossessable = Sequence->GetMovieScene()->FindPossessable(BindingID); } UMovieSceneCustomBinding* NewCustomBinding = BindingReferences->GetCustomBinding(BindingID, BindingIndex); TArray<void*> RawData; if (UMovieSceneReplaceableDirectorBlueprintBinding* ReplaceableBinding = Cast<UMovieSceneReplaceableDirectorBlueprintBinding>(NewCustomBinding)) { RawData.Add(&ReplaceableBinding->DynamicBinding); } else if (UMovieSceneSpawnableDirectorBlueprintBinding* SpawnableBinding = Cast<UMovieSceneSpawnableDirectorBlueprintBinding>(NewCustomBinding)) { RawData.Add(&SpawnableBinding->DynamicBinding); } // Create temporary director blueprint binding customization for use in creating the endpoint TSharedRef<FMovieSceneDynamicBindingCustomization> BlueprintBindingCustomization = StaticCastSharedRef<FMovieSceneDynamicBindingCustomization>(FMovieSceneDynamicBindingCustomization::MakeInstance(Sequence->GetMovieScene(), BindingID, BindingIndex)); BlueprintBindingCustomization->SetRawData(RawData); BlueprintBindingCustomization->HandleQuickBindActionSelected(SelectedAction, InSelectionType, Blueprint, EndpointDefinition); } return NewPossessable; }, OnBindingChanged)
```

<a id="sym-507703"></a>

## ULevelSequenceEditorSubsystem::PopulateQuickBindSubMenu::__anonc00161c32b02::__anonc00161c32c02

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 3115 · function

```
ULevelSequenceEditorSubsystem::PopulateQuickBindSubMenu::__anonc00161c32b02::__anonc00161c32c02(FGuid BindingID, int32 BindingIndex)
```

Лямбда AST · строки 3115–3150

```
3114 Захват лямбды — [SequencerRef, Sequence, bConvert, OnBindingChanged, CustomBindingType, &SelectedAction, InSelectionType, Blueprint, EndpointDefinition]
3116 Объявляет — FMovieScenePossessable* NewPossessable = nullptr;
3117 Если (FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences())
3119   Если (bConvert)
3121     Записывает в NewPossessable значение FSequencerUtilities::ConvertToCustomBinding(SequencerRef, BindingID, CustomBindingType, BindingIndex)
3123   Иначе
3125     Вызывает BindingReferences->AddOrReplaceBinding(BindingID, NewObject<UMovieSceneCustomBinding>(Sequence->GetMovieScene(), CustomBindingType), BindingIndex)
3128     Записывает в NewPossessable значение Sequence->GetMovieScene()->FindPossessable(BindingID)
3131   Объявляет — UMovieSceneCustomBinding* NewCustomBinding = BindingReferences->GetCustomBinding(BindingID, BindingIndex);
3133   Объявляет — TArray<void*> RawData;
3134   Если (UMovieSceneReplaceableDirectorBlueprintBinding* ReplaceableBinding = Cast<UMovieSceneReplaceableDirectorBlueprintBinding>(NewCustomBinding))
3136     Вызывает RawData.Add(&ReplaceableBinding->DynamicBinding)
3138   Иначе
3138     Если (UMovieSceneSpawnableDirectorBlueprintBinding* SpawnableBinding = Cast<UMovieSceneSpawnableDirectorBlueprintBinding>(NewCustomBinding))
3140       Вызывает RawData.Add(&SpawnableBinding->DynamicBinding)
3144   Объявляет — TSharedRef<FMovieSceneDynamicBindingCustomization> BlueprintBindingCustomization = StaticCastSharedRef<FMovieSceneDynamicBindingCustomization>(FMovieSceneDynamicBindingCustomization::MakeInstance(Sequence->GetMovieScene(), BindingID, BindingIndex));
3145   Вызывает BlueprintBindingCustomization->SetRawData(RawData)
3146   Вызывает BlueprintBindingCustomization->HandleQuickBindActionSelected(SelectedAction, InSelectionType, Blueprint, EndpointDefinition)
3149 Возвращает NewPossessable
```

<a id="sym-507704"></a>

## ULevelSequenceEditorSubsystem::FillBindingClassSubMenu

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 3156 · function

```
void ULevelSequenceEditorSubsystem::FillBindingClassSubMenu(FMenuBuilder & MenuBuilder,TSharedRef<ISequencer> Sequencer,const TArray<FSequencerChangeBindingInfo> & BindingsToChange,bool bConvert,TFunction<void ()> OnBindingsChanged,const TArray<const TSubclassOf<UMovieSceneCustomBinding>> & UserCustomBindingTypes)
```

AST · строки 3156–3302

```
3158 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
3159 Объявляет — UMovieScene* MovieScene = Sequence ? Sequence->GetMovieScene() : nullptr;
3161 Если (!MovieScene || BindingsToChange.IsEmpty())
3163   Завершает вызов без значения
3166 Объявляет — const TWeakPtr<ISequencer> WeakSequencer = Sequencer;
3169 Если (MovieScene->IsCustomBindingClassAllowed(UMovieSceneReplaceableActorBinding_BPBase::StaticClass()))
3172   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CreateNewCustomBindingClass", "Create new Replaceable Binding Class"), LOCTEXT("CreateNewCustomBindingClassTooltip", "Creates a new replaceable binding blueprint class"), UMovieSceneReplaceableActorBinding_BPBase::StaticClass()->GetDefaultObject<UMovieSceneReplaceableActorBinding_BPBase>()->GetBindingTrackCustomIconOverlay(), FUIAction(FExecuteAction::CreateLambda([this, WeakSequencer, Sequence, bConvert, BindingsToChange, OnBindingsChanged]() { const TSharedPtr<ISequencer> PinnedSequencer = WeakSequencer.Pin(); if (!PinnedSequencer) { return; } const TSharedRef<ISequencer> SequencerRef = PinnedSequencer.ToSharedRef(); FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools"); FString NewBindingPath = Sequence->GetPathName(); FString NewBindingName = Sequence->GetName() + TEXT("_BindingType"); AssetToolsModule.Get().CreateUniqueAssetName(NewBindingPath + TEXT("/") + NewBindingName, TEXT(""), NewBindingPath, NewBindingName); UBlueprint* Blueprint = FKismetEditorUtilities::CreateBlueprintFromClass(LOCTEXT("CreateNewBindingClass", "Create New Replaceable Binding Class"), UMovieSceneReplaceableActorBinding_BPBase::StaticClass(), NewBindingName); if (Blueprint != NULL && Blueprint->GeneratedClass) { GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Blueprint); // Implement the ResolveRuntimeBindingInternal function UFunction* OverrideFunc = FindUField<UFunction>(UMovieSceneReplaceableActorBinding_BPBase::StaticClass(), GET_FUNCTION_NAME_CHECKED(UMovieSceneReplaceableActorBinding_BPBase, BP_ResolveRuntimeBinding)); check(OverrideFunc); Blueprint->Modify(); // Implement the function graph UEdGraph* const NewGraph = FBlueprintEditorUtils::CreateNewGraph(Blueprint, TEXT("BP_ResolveRuntimeBinding"), UEdGraph::StaticClass(), UEdGraphSchema_K2::StaticClass()); FBlueprintEditorUtils::AddFunctionGraph(Blueprint, NewGraph, /*bIsUserCreated=*/ false, UMovieSceneReplaceableActorBinding_BPBase::StaticClass()); NewGraph->Modify(); FKismetEditorUtilities::CompileBlueprint(Blueprint); // Change or convert the binding ChangeBindingTypes(SequencerRef, BindingsToChange, [Blueprint, SequencerRef, Sequence, bConvert, OnBindingsChanged](FGuid BindingID, int32 BindingIndex) { FMovieScenePossessable* NewPossessable = nullptr; if (FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences()) { if (bConvert) { NewPossessable = FSequencerUtilities::ConvertToCustomBinding(SequencerRef, BindingID, TSubclassOf<UMovieSceneCustomBinding>(Blueprint->GeneratedClass), BindingIndex); } else { BindingReferences->AddOrReplaceBinding(BindingID, NewObject<UMovieSceneCustomBinding>(Sequence->GetMovieScene(), Blueprint->GeneratedClass), BindingIndex); NewPossessable = Sequence->GetMovieScene()->FindPossessable(BindingID); } } return NewPossessable; }, OnBindingsChanged); FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(NewGraph); SequencerRef->RefreshSupportedCustomBindingTypes(); } } )))
3237   Операция — class FUserCustomBindingFilter : public IClassViewerFilter { public: TArray<const TSubclassOf<UMovieSceneCustomBinding>> UserCustomBindingTypes; virtual bool IsClassAllowed(const FClassViewerInitializationOptions& InInitOptions, const UClass* InClass, TSharedRef< FClassViewerFilterFuncs > InFilterFuncs) override { return UserCustomBindingTypes.Contains(InClass); } virtual bool IsUnloadedClassAllowed(const FClassViewerInitializationOptions& InInitOptions, const TSharedRef< const IUnloadedBlueprintData > InBlueprint, TSharedRef< FClassViewerFilterFuncs > InFilterFuncs) override { return InBlueprint->GetNativeParent() && InBlueprint->GetNativeParent()->IsChildOf(UMovieSceneReplaceableActorBinding_BPBase::StaticClass()); } }
3254   Вызывает MenuBuilder.BeginSection(TEXT("ChooseCustomBindingClass"), LOCTEXT("ChooseCustomBindingClass", "Choose Custom Binding Class"))
3256   Объявляет — TSharedPtr<FUserCustomBindingFilter> BindingClassFilter = MakeShared<FUserCustomBindingFilter>();
3257   Записывает в BindingClassFilter->UserCustomBindingTypes значение UserCustomBindingTypes
3259   Объявляет — FClassViewerInitializationOptions Options;
3260   Записывает в Options.bShowBackgroundBorder значение false
3261   Записывает в Options.bShowUnloadedBlueprints значение true
3262   Записывает в Options.NameTypeToDisplay значение EClassViewerNameTypeToDisplay::DisplayName
3264   Вызывает Options.ClassFilters.Add(BindingClassFilter.ToSharedRef())
3266   Вызывает MenuBuilder.AddWidget(FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer").CreateClassViewer(Options, FOnClassPicked::CreateLambda([this, WeakSequencer, Sequence, bConvert, BindingsToChange, OnBindingsChanged](UClass* Class) { const TSharedPtr<ISequencer> PinnedSequencer = WeakSequencer.Pin(); if (!PinnedSequencer) { return; } const TSharedRef<ISequencer> SequencerRef = PinnedSequencer.ToSharedRef(); // Change or convert the binding ChangeBindingTypes(SequencerRef, BindingsToChange, [SequencerRef, Sequence, Class, bConvert, OnBindingsChanged](FGuid BindingID, int32 BindingIndex) { FMovieScenePossessable* NewPossessable = nullptr; if (FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences()) { if (bConvert) { NewPossessable = FSequencerUtilities::ConvertToCustomBinding(SequencerRef, BindingID, TSubclassOf<UMovieSceneCustomBinding>(Class), BindingIndex); } else { BindingReferences->AddOrReplaceBinding(BindingID, NewObject<UMovieSceneCustomBinding>(Sequence->GetMovieScene(), Class), BindingIndex); NewPossessable = Sequence->GetMovieScene()->FindPossessable(BindingID); } } return NewPossessable; }, OnBindingsChanged); FSlateApplication::Get().DismissAllMenus(); })), FText::GetEmpty(), true)
3300   Вызывает MenuBuilder.EndSection()
```

<a id="sym-507705"></a>

## ULevelSequenceEditorSubsystem::FillBindingClassSubMenu::__anonc00161c32d02

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 3177 · function

```
ULevelSequenceEditorSubsystem::FillBindingClassSubMenu::__anonc00161c32d02()
```

Лямбда AST · строки 3177–3234

```
3176 Захват лямбды — [this, WeakSequencer, Sequence, bConvert, BindingsToChange, OnBindingsChanged]
3178 Объявляет — const TSharedPtr<ISequencer> PinnedSequencer = WeakSequencer.Pin();
3179 Если (!PinnedSequencer)
3181   Завершает вызов без значения
3183 Объявляет — const TSharedRef<ISequencer> SequencerRef = PinnedSequencer.ToSharedRef();
3185 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
3187 Объявляет — FString NewBindingPath = Sequence->GetPathName();
3188 Объявляет — FString NewBindingName = Sequence->GetName() + TEXT("_BindingType");
3189 Вызывает AssetToolsModule.Get().CreateUniqueAssetName(NewBindingPath + TEXT("/") + NewBindingName, TEXT(""), NewBindingPath, NewBindingName)
3191 Объявляет — UBlueprint* Blueprint = FKismetEditorUtilities::CreateBlueprintFromClass(LOCTEXT("CreateNewBindingClass", "Create New Replaceable Binding Class"), UMovieSceneReplaceableActorBinding_BPBase::StaticClass(), NewBindingName);
3193 Если (Blueprint != NULL && Blueprint->GeneratedClass)
3195   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Blueprint)
3199   Объявляет — UFunction* OverrideFunc = FindUField<UFunction>(UMovieSceneReplaceableActorBinding_BPBase::StaticClass(), GET_FUNCTION_NAME_CHECKED(UMovieSceneReplaceableActorBinding_BPBase, BP_ResolveRuntimeBinding));
3200   Вызывает check(OverrideFunc)
3201   Вызывает Blueprint->Modify()
3203   Объявляет — UEdGraph* const NewGraph = FBlueprintEditorUtils::CreateNewGraph(Blueprint, TEXT("BP_ResolveRuntimeBinding"), UEdGraph::StaticClass(), UEdGraphSchema_K2::StaticClass());
3204   Вызывает FBlueprintEditorUtils::AddFunctionGraph(Blueprint, NewGraph, /*bIsUserCreated=*/ false, UMovieSceneReplaceableActorBinding_BPBase::StaticClass())
3205   Вызывает NewGraph->Modify()
3206   Вызывает FKismetEditorUtilities::CompileBlueprint(Blueprint)
3209   Вызывает ChangeBindingTypes(SequencerRef, BindingsToChange, [Blueprint, SequencerRef, Sequence, bConvert, OnBindingsChanged](FGuid BindingID, int32 BindingIndex) { FMovieScenePossessable* NewPossessable = nullptr; if (FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences()) { if (bConvert) { NewPossessable = FSequencerUtilities::ConvertToCustomBinding(SequencerRef, BindingID, TSubclassOf<UMovieSceneCustomBinding>(Blueprint->GeneratedClass), BindingIndex); } else { BindingReferences->AddOrReplaceBinding(BindingID, NewObject<UMovieSceneCustomBinding>(Sequence->GetMovieScene(), Blueprint->GeneratedClass), BindingIndex); NewPossessable = Sequence->GetMovieScene()->FindPossessable(BindingID); } } return NewPossessable; }, OnBindingsChanged)
3231   Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(NewGraph)
3232   Вызывает SequencerRef->RefreshSupportedCustomBindingTypes()
```

<a id="sym-507706"></a>

## ULevelSequenceEditorSubsystem::FillBindingClassSubMenu::__anonc00161c32d02::__anonc00161c32e02

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 3210 · function

```
ULevelSequenceEditorSubsystem::FillBindingClassSubMenu::__anonc00161c32d02::__anonc00161c32e02(FGuid BindingID, int32 BindingIndex)
```

Лямбда AST · строки 3210–3227

```
3209 Захват лямбды — [Blueprint, SequencerRef, Sequence, bConvert, OnBindingsChanged]
3211 Объявляет — FMovieScenePossessable* NewPossessable = nullptr;
3212 Если (FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences())
3214   Если (bConvert)
3216     Записывает в NewPossessable значение FSequencerUtilities::ConvertToCustomBinding(SequencerRef, BindingID, TSubclassOf<UMovieSceneCustomBinding>(Blueprint->GeneratedClass), BindingIndex)
3218   Иначе
3220     Вызывает BindingReferences->AddOrReplaceBinding(BindingID, NewObject<UMovieSceneCustomBinding>(Sequence->GetMovieScene(), Blueprint->GeneratedClass), BindingIndex)
3223     Записывает в NewPossessable значение Sequence->GetMovieScene()->FindPossessable(BindingID)
3226 Возвращает NewPossessable
```

<a id="sym-507707"></a>

## ULevelSequenceEditorSubsystem::FillBindingClassSubMenu::FUserCustomBindingFilter::IsClassAllowed

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 3243 · function

```
bool ULevelSequenceEditorSubsystem::FillBindingClassSubMenu::FUserCustomBindingFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

Возвращает результат UserCustomBindingTypes.Contains с аргументами InClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3243–3246

```
3245 Возвращает UserCustomBindingTypes.Contains(InClass)
```

<a id="sym-507708"></a>

## ULevelSequenceEditorSubsystem::FillBindingClassSubMenu::FUserCustomBindingFilter::IsUnloadedClassAllowed

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 3248 · function

```
bool ULevelSequenceEditorSubsystem::FillBindingClassSubMenu::FUserCustomBindingFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InBlueprint,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 3248–3251

```
3250 Возвращает InBlueprint->GetNativeParent() && InBlueprint->GetNativeParent()->IsChildOf(UMovieSceneReplaceableActorBinding_BPBase::StaticClass())
```

<a id="sym-507709"></a>

## ULevelSequenceEditorSubsystem::FillBindingClassSubMenu::__anonc00161c32f02

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 3268 · function

```
ULevelSequenceEditorSubsystem::FillBindingClassSubMenu::__anonc00161c32f02(UClass* Class)
```

Лямбда AST · строки 3268–3298

```
3267 Захват лямбды — [this, WeakSequencer, Sequence, bConvert, BindingsToChange, OnBindingsChanged]
3269 Объявляет — const TSharedPtr<ISequencer> PinnedSequencer = WeakSequencer.Pin();
3270 Если (!PinnedSequencer)
3272   Завершает вызов без значения
3274 Объявляет — const TSharedRef<ISequencer> SequencerRef = PinnedSequencer.ToSharedRef();
3277 Вызывает ChangeBindingTypes(SequencerRef, BindingsToChange, [SequencerRef, Sequence, Class, bConvert, OnBindingsChanged](FGuid BindingID, int32 BindingIndex) { FMovieScenePossessable* NewPossessable = nullptr; if (FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences()) { if (bConvert) { NewPossessable = FSequencerUtilities::ConvertToCustomBinding(SequencerRef, BindingID, TSubclassOf<UMovieSceneCustomBinding>(Class), BindingIndex); } else { BindingReferences->AddOrReplaceBinding(BindingID, NewObject<UMovieSceneCustomBinding>(Sequence->GetMovieScene(), Class), BindingIndex); NewPossessable = Sequence->GetMovieScene()->FindPossessable(BindingID); } } return NewPossessable; }, OnBindingsChanged)
3297 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-507710"></a>

## ULevelSequenceEditorSubsystem::FillBindingClassSubMenu::__anonc00161c32f02::__anonc00161c33002

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 3278 · function

```
ULevelSequenceEditorSubsystem::FillBindingClassSubMenu::__anonc00161c32f02::__anonc00161c33002(FGuid BindingID, int32 BindingIndex)
```

Лямбда AST · строки 3278–3295

```
3277 Захват лямбды — [SequencerRef, Sequence, Class, bConvert, OnBindingsChanged]
3279 Объявляет — FMovieScenePossessable* NewPossessable = nullptr;
3280 Если (FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences())
3282   Если (bConvert)
3284     Записывает в NewPossessable значение FSequencerUtilities::ConvertToCustomBinding(SequencerRef, BindingID, TSubclassOf<UMovieSceneCustomBinding>(Class), BindingIndex)
3286   Иначе
3288     Вызывает BindingReferences->AddOrReplaceBinding(BindingID, NewObject<UMovieSceneCustomBinding>(Sequence->GetMovieScene(), Class), BindingIndex)
3291     Записывает в NewPossessable значение Sequence->GetMovieScene()->FindPossessable(BindingID)
3294 Возвращает NewPossessable
```

<a id="sym-507711"></a>

## ULevelSequenceEditorSubsystem::ChangeBindingTypes

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorSubsystem.cpp, строка 3304 · function

```
void ULevelSequenceEditorSubsystem::ChangeBindingTypes(const TSharedRef<ISequencer> & InSequencer,const TArray<FSequencerChangeBindingInfo> & InBindingsToChange,TFunction<FMovieScenePossessable * (FGuid,int32)> InDoChangeType,TFunction<void ()> InOnBindingChanged)
```

AST · строки 3304–3388

```
3309 Объявляет — using namespace UE::Sequencer;
3311 Объявляет — UMovieSceneSequence* const Sequence = InSequencer->GetFocusedMovieSceneSequence();
3312 Если (!IsValid(Sequence))
3314   Завершает вызов без значения
3317 Объявляет — UMovieScene* const MovieScene = Sequence->GetMovieScene();
3318 Если (!IsValid(MovieScene))
3320   Завершает вызов без значения
3323 Если (InBindingsToChange.Num() == 0)
3325   Завершает вызов без значения
3328 Если (MovieScene->IsReadOnly())
3330   Вызывает FSequencerUtilities::ShowReadOnlyError()
3331   Завершает вызов без значения
3334 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ConvertSelectedNodes", "Convert Selected Nodes Binding Type"));
3335 Вызывает MovieScene->Modify()
3337 Объявляет — FScopedSlowTask SlowTask(InBindingsToChange.Num(), LOCTEXT("ConvertProgress", "Converting Selected Nodes Binding Type"));
3338 Вызывает SlowTask.MakeDialog(true)
3340 Объявляет — TArray<AActor*> PossessedActors;
3341 Перебор — for (const FSequencerChangeBindingInfo& BindingInfo : InBindingsToChange)
3343   Вызывает SlowTask.EnterProgressFrame()
3345   Если (FMovieScenePossessable* Possessable = InDoChangeType(BindingInfo.BindingID, BindingInfo.BindingIndex))
3347     Вызывает InSequencer->ForceEvaluate()
3349     Перебор — for (TWeakObjectPtr<> WeakObject : InSequencer->FindBoundObjects(Possessable->GetGuid(), InSequencer->GetFocusedTemplateID()))
3351       Если (AActor* PossessedActor = Cast<AActor>(WeakObject.Get()))
3353         Вызывает PossessedActors.Add(PossessedActor)
3357     Если (GWarn->ReceivedUserCancel())
3359       Выходит из ближайшего цикла или switch — break;
3364 Если (PossessedActors.Num())
3366   Объявляет — const bool bNotifySelectionChanged = true;
3367   Объявляет — const bool bDeselectBSP = true;
3368   Объявляет — const bool bWarnAboutTooManyActors = false;
3369   Объявляет — const bool bSelectEvenIfHidden = false;
3371   Вызывает GEditor->GetSelectedActors()->Modify()
3372   Вызывает GEditor->GetSelectedActors()->BeginBatchSelectOperation()
3373   Вызывает GEditor->SelectNone(bNotifySelectionChanged, bDeselectBSP, bWarnAboutTooManyActors)
3374   Перебор — for (auto PossessedActor : PossessedActors)
3376     Вызывает GEditor->SelectActor(PossessedActor, true, bNotifySelectionChanged, bSelectEvenIfHidden)
3378   Вызывает GEditor->GetSelectedActors()->EndBatchSelectOperation()
3379   Вызывает GEditor->NoteSelectionChange()
3381   Вызывает InSequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
3384 Если (InOnBindingChanged != nullptr)
3386   Вызывает InOnBindingChanged()
```

<a id="sym-507712"></a>

## UE::MovieScene::Private::CreateToggleViewportSelectionEntry

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.cpp, строка 64 · function

```
FToolMenuEntry UE::MovieScene::Private::CreateToggleViewportSelectionEntry(TWeakPtr<ISequencer> InWeakSequencer)
```

AST · строки 64–94

```
66 Возвращает FToolMenuEntry::InitDynamicEntry( "DynamicToggleViewportSelection", FNewToolMenuSectionDelegate::CreateLambda( [InWeakSequencer](FToolMenuSection& InDynamicSection) { // First attempt to use the non-context Sequencer. TSharedPtr<ISequencer> Sequencer = InWeakSequencer.Pin(); if (!Sequencer) { return; } if (!Sequencer->GetHostCapabilities().bSupportsViewportSelectability) { return; } const TSharedPtr<FUICommandList> CommandList = Sequencer->GetCommandBindings(ESequencerCommandBindings::Sequencer); FToolMenuEntry& Entry = InDynamicSection.AddMenuEntryWithCommandList( FSequencerCommands::Get().ToggleLimitViewportSelection, CommandList ); Entry.InsertPosition.Position = EToolMenuInsertType::Last; Entry.SetShowInToolbarTopLevel(true); } ) )
```

<a id="sym-507713"></a>

## UE::MovieScene::Private::CreateToggleViewportSelectionEntry::__anon413a43da0102

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.cpp, строка 70 · function

```
UE::MovieScene::Private::CreateToggleViewportSelectionEntry::__anon413a43da0102(FToolMenuSection& InDynamicSection)
```

Лямбда AST · строки 70–91

```
69 Захват лямбды — [InWeakSequencer]
72 Объявляет — TSharedPtr<ISequencer> Sequencer = InWeakSequencer.Pin();
73 Если (!Sequencer)
75   Завершает вызов без значения
78 Если (!Sequencer->GetHostCapabilities().bSupportsViewportSelectability)
80   Завершает вызов без значения
83 Объявляет — const TSharedPtr<FUICommandList> CommandList = Sequencer->GetCommandBindings(ESequencerCommandBindings::Sequencer);
86 Объявляет — FToolMenuEntry& Entry = InDynamicSection.AddMenuEntryWithCommandList( FSequencerCommands::Get().ToggleLimitViewportSelection, CommandList );
89 Записывает в Entry.InsertPosition.Position значение EToolMenuInsertType::Last
90 Вызывает Entry.SetShowInToolbarTopLevel(true)
```

<a id="sym-507714"></a>

## FLevelSequenceEditorToolkit::IterateOpenToolkits

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.cpp, строка 110 · function

```
void FLevelSequenceEditorToolkit::IterateOpenToolkits(TFunctionRef<bool (FLevelSequenceEditorToolkit &)> Iter)
```

AST · строки 110–119

```
112 Перебор — for (FLevelSequenceEditorToolkit* Toolkit : OpenToolkits)
114   Если (!Iter(*Toolkit))
116     Завершает вызов без значения
```

<a id="sym-507715"></a>

## FLevelSequenceEditorToolkit::OnOpened

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.cpp, строка 121 · function

```
FLevelSequenceEditorToolkit::FLevelSequenceEditorToolkitOpened & FLevelSequenceEditorToolkit::OnOpened()
```

Границы Ctags · строки 121–125

```
123 Объявляет — static FLevelSequenceEditorToolkitOpened OnOpenedEvent;
124 Возвращает OnOpenedEvent
```

<a id="sym-507716"></a>

## FLevelSequenceEditorToolkit::FLevelSequenceEditorToolkit

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.cpp, строка 130 · function

```
FLevelSequenceEditorToolkit::FLevelSequenceEditorToolkit(const TSharedRef<ISlateStyle> & InStyle)
```

AST · строки 130–135

```
131 Инициализирует — : LevelSequence(nullptr) , Style(InStyle)
134 Вызывает OpenToolkits.Add(this)
```

<a id="sym-507717"></a>

## FLevelSequenceEditorToolkit::~FLevelSequenceEditorToolkit

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.cpp, строка 138 · function

```
FLevelSequenceEditorToolkit::~FLevelSequenceEditorToolkit()
```

AST · строки 138–164

```
140 Вызывает OpenToolkits.Remove(this)
142 Если (FModuleManager::Get().IsModuleLoaded(TEXT("LevelEditor")))
144   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
147   Вызывает LevelEditorModule.AttachSequencer(SNullWidget::NullWidget, nullptr)
148   Вызывает FLevelEditorSequencerIntegration::Get().RemoveSequencer(Sequencer.ToSharedRef())
152   Вызывает LevelEditorModule.OnMapChanged().RemoveAll(this)
155 Вызывает Sequencer->Close()
159 Если (FModuleManager::Get().IsModuleLoaded(TEXT("LevelSequenceEditor")))
161   Объявляет — auto& LevelSequenceEditorModule = FModuleManager::LoadModuleChecked<ILevelSequenceEditorModule>(TEXT("LevelSequenceEditor"));
162   Вызывает LevelSequenceEditorModule.OnLevelSequenceWithShotsCreated().RemoveAll(this)
```

<a id="sym-507718"></a>

## FLevelSequenceEditorToolkit::Initialize

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.cpp, строка 170 · function

```
void FLevelSequenceEditorToolkit::Initialize(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,ULevelSequence * InLevelSequence)
```

AST с фрагментами · строки 170–292

```
172 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
175 Вызывает LevelEditorModule.AttachSequencer(nullptr, nullptr)
178 Объявляет — const TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout("Standalone_LevelSequenceEditor") ->AddArea ( FTabManager::NewPrimaryArea() ->Split ( FTabManager::NewStack() ->AddTab(SequencerMainTabId, ETabState::OpenedTab) ) );
189 Записывает в LevelSequence значение InLevelSequence
190 Записывает в PlaybackContext значение MakeShared<FLevelSequencePlaybackContext>(InLevelSequence)
192 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
193 Объявляет — const bool bCreateDefaultToolbar = false;
195 Вызывает FAssetEditorToolkit::InitAssetEditor(Mode, InitToolkitHost, SequencerDefs::SequencerAppIdentifier, StandaloneDefaultLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, LevelSequence)
197 Объявляет — TSharedRef<FLevelSequenceEditorSpawnRegister> SpawnRegister = MakeShareable(new FLevelSequenceEditorSpawnRegister);
200 Объявляет — FSequencerInitParams SequencerInitParams;
202 Записывает в SequencerInitParams.RootSequence значение LevelSequence
203 Записывает в SequencerInitParams.bEditWithinLevelEditor значение true
204 Записывает в SequencerInitParams.ToolkitHost значение InitToolkitHost
205 Записывает в SequencerInitParams.SpawnRegister значение SpawnRegister
207 Вызывает SequencerInitParams.EventContexts.Bind(PlaybackContext.ToSharedRef(), &FLevelSequencePlaybackContext::GetEventContexts)
208 Вызывает SequencerInitParams.PlaybackContext.Bind(PlaybackContext.ToSharedRef(), &FLevelSequencePlaybackContext::GetPlaybackContextAsObject)
209 Вызывает SequencerInitParams.PlaybackClient.Bind(PlaybackContext.ToSharedRef(), &FLevelSequencePlaybackContext::GetPlaybackClientAsInterface)
211 Записывает в SequencerInitParams.ViewParams.UniqueName значение "LevelSequenceEditor"
212 Записывает в SequencerInitParams.ViewParams.ScrubberStyle значение ESequencerScrubberStyle::FrameBlock
213 Вызывает SequencerInitParams.ViewParams.OnReceivedFocus.BindRaw(this, &FLevelSequenceEditorToolkit::OnSequencerReceivedFocus)
214 Вызывает SequencerInitParams.ViewParams.OnInitToolMenuContext.BindRaw(this, &FLevelSequenceEditorToolkit::OnInitToolMenuContext)
216 Записывает в SequencerInitParams.HostCapabilities.bSupportsCurveEditor значение true
217 Записывает в SequencerInitParams.HostCapabilities.bSupportsSaveMovieSceneAsset значение true
218 Записывает в SequencerInitParams.HostCapabilities.bSupportsRecording значение true
219 Записывает в SequencerInitParams.HostCapabilities.bSupportsRenderMovie значение true
220 Записывает в SequencerInitParams.HostCapabilities.bSupportsAddFromContentBrowser значение true
221 Записывает в SequencerInitParams.HostCapabilities.bSupportsSidebar значение true
222 Записывает в SequencerInitParams.HostCapabilities.bSupportsViewportSelectability значение true
225 Вызывает ExtendSequencerToolbar("Sequencer.MainToolBar")
227 Записывает в Sequencer значение FModuleManager::LoadModuleChecked<ISequencerModule>("Sequencer").CreateSequencer(SequencerInitParams)
228 Вызывает SpawnRegister->SetSequencer(Sequencer)
229 Вызывает Sequencer->OnActorAddedToSequencer().AddSP(this, &FLevelSequenceEditorToolkit::HandleActorAddedToSequencer)
231 Объявляет — FLevelEditorSequencerIntegrationOptions Options;
232 Записывает в Options.bRequiresLevelEvents значение true
233 Записывает в Options.bRequiresActorEvents значение true
235 Вызывает FLevelEditorSequencerIntegration::Get().AddSequencer(Sequencer.ToSharedRef(), Options)
236 Вызывает ULevelSequenceEditorBlueprintLibrary::SetSequencer(Sequencer.ToSharedRef())
239 Объявляет — TSharedPtr<SDockTab> DockTab = LevelEditorModule.AttachSequencer(Sequencer->GetSequencerWidget(), SharedThis(this));
240 Если (DockTab.IsValid())
242   Объявляет — TAttribute<FText> LabelSuffix = TAttribute<FText>(this, &FLevelSequenceEditorToolkit::GetTabSuffix);
243   Вызывает DockTab->SetTabLabelSuffix(LabelSuffix)
248 Вызывает LevelEditorModule.OnMapChanged().AddRaw(this, &FLevelSequenceEditorToolkit::HandleMapChanged)
250 Объявляет — ILevelSequenceEditorModule& LevelSequenceEditorModule = FModuleManager::LoadModuleChecked<ILevelSequenceEditorModule>("LevelSequenceEditor");
251 Вызывает LevelSequenceEditorModule.OnLevelSequenceWithShotsCreated().AddRaw(this, &FLevelSequenceEditorToolkit::HandleLevelSequenceWithShotsCreated)
253 Вызывает FLevelSequenceEditorToolkit::OnOpened().Broadcast(*this)
255 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS { UWorld* World = PlaybackContext->GetPlaybackContext()->GetWorld()
258 Объявляет — UVREditorMode* VRMode = Cast<UVREditorMode>( GEditor->GetEditorWorldExtensionsManager()->GetEditorWorldExtensions( World )->FindExtension( UVREditorMode::StaticClass() ) );
259 Если (VRMode != nullptr)
261   Вызывает VRMode->OnVREditingModeExit_Handler.BindSP(this, &FLevelSequenceEditorToolkit::HandleVREditorModeExit)
262   Объявляет — USequencerSettings& SavedSequencerSettings = *Sequencer->GetSequencerSettings();
263   Вызывает VRMode->SaveSequencerSettings(Sequencer->GetKeyGroupMode() == EKeyGroupMode::KeyAll, Sequencer->GetAutoChangeMode(), SavedSequencerSettings)
264   Если (GetDefault<UVRModeSettings>()->bAutokeySequences)
267     Вызывает Sequencer->SetAutoChangeMode(EAutoChangeMode::All)
268     Вызывает Sequencer->SetKeyGroupMode(EKeyGroupMode::KeyAll)
271   Вызывает VRMode->RefreshVREditorSequencer(Sequencer.Get())
```

<a id="sym-507719"></a>

## FLevelSequenceEditorToolkit::GetBaseToolkitName

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.cpp, строка 298 · function

```
FText FLevelSequenceEditorToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "Level Sequence Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–301

```
300 Возвращает LOCTEXT("AppLabel", "Level Sequence Editor")
```

<a id="sym-507720"></a>

## FLevelSequenceEditorToolkit::GetToolkitFName

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.cpp, строка 304 · function

```
FName FLevelSequenceEditorToolkit::GetToolkitFName() const
```

AST · строки 304–308

```
306 Объявляет — static FName SequencerName("LevelSequenceEditor");
307 Возвращает SequencerName
```

<a id="sym-507721"></a>

## FLevelSequenceEditorToolkit::GetWorldCentricTabColorScale

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.cpp, строка 311 · function

```
FLinearColor FLevelSequenceEditorToolkit::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами 0.7f, 0.0f, 0.0f, 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 311–314

```
313 Возвращает FLinearColor(0.7f, 0.0f, 0.0f, 0.5f)
```

<a id="sym-507722"></a>

## FLevelSequenceEditorToolkit::GetWorldCentricTabPrefix

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.cpp, строка 317 · function

```
FString FLevelSequenceEditorToolkit::GetWorldCentricTabPrefix() const
```

AST · строки 317–320

```
319 Возвращает LOCTEXT("WorldCentricTabPrefix", "Sequencer ").ToString()
```

<a id="sym-507723"></a>

## FLevelSequenceEditorToolkit::GetTabSuffix

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.cpp, строка 322 · function

```
FText FLevelSequenceEditorToolkit::GetTabSuffix() const
```

AST · строки 322–338

```
324 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
326 Если (Sequence == nullptr)
328   Возвращает FText::GetEmpty()
331 Объявляет — const bool bIsDirty = Sequence->GetMovieScene()->GetOuter()->GetOutermost()->IsDirty();
332 Если (bIsDirty)
334   Возвращает LOCTEXT("TabSuffixAsterix", "*")
337 Возвращает FText::GetEmpty()
```

<a id="sym-507724"></a>

## FLevelSequenceEditorToolkit::BringToolkitToFront

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.cpp, строка 340 · function

```
void FLevelSequenceEditorToolkit::BringToolkitToFront()
```

AST · строки 340–347

```
342 Вызывает ILevelSequenceEditorToolkit::BringToolkitToFront()
344 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
345 Объявляет — TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager();
346 Вызывает LevelEditorTabManager->TryInvokeTab(LevelEditorTabIds::Sequencer)
```

<a id="sym-507725"></a>

## FLevelSequenceEditorToolkit::ExtendSequencerToolbar

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.cpp, строка 353 · function

```
void FLevelSequenceEditorToolkit::ExtendSequencerToolbar(FName InToolMenuName)
```

AST · строки 353–381

```
355 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
357 Объявляет — UToolMenu* ToolMenu = UToolMenus::Get()->ExtendMenu(InToolMenuName);
359 Объявляет — const FToolMenuInsert SectionInsertLocation("BaseCommands", EToolMenuInsertType::Before);
362 Вызывает ToolMenu->AddDynamicSection("LevelSequenceEditorDynamic", FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { ULevelSequenceEditorMenuContext* LevelSequenceEditorMenuContext = InMenu->FindContext<ULevelSequenceEditorMenuContext>(); if (LevelSequenceEditorMenuContext && LevelSequenceEditorMenuContext->Toolkit.IsValid()) { const FName SequencerToolbarStyleName = "SequencerToolbar"; FToolMenuEntry PlaybackContextEntry = FToolMenuEntry::InitWidget( "PlaybackContext", LevelSequenceEditorMenuContext->Toolkit.Pin()->PlaybackContext->BuildWorldPickerCombo(), LOCTEXT("PlaybackContext", "PlaybackContext") ); PlaybackContextEntry.StyleNameOverride = SequencerToolbarStyleName; FToolMenuSection& Section = InMenu->AddSection("LevelSequenceEditor"); Section.AddEntry(PlaybackContextEntry); } }), SectionInsertLocation)
```

<a id="sym-507726"></a>

## FLevelSequenceEditorToolkit::ExtendSequencerToolbar::__anon413a43da0202

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.cpp, строка 363 · function

```
FLevelSequenceEditorToolkit::ExtendSequencerToolbar::__anon413a43da0202(UToolMenu* InMenu)
```

Лямбда AST · строки 363–379

```
362 Захват лямбды — []
364 Объявляет — ULevelSequenceEditorMenuContext* LevelSequenceEditorMenuContext = InMenu->FindContext<ULevelSequenceEditorMenuContext>();
365 Если (LevelSequenceEditorMenuContext && LevelSequenceEditorMenuContext->Toolkit.IsValid())
367   Объявляет — const FName SequencerToolbarStyleName = "SequencerToolbar";
369   Объявляет — FToolMenuEntry PlaybackContextEntry = FToolMenuEntry::InitWidget( "PlaybackContext", LevelSequenceEditorMenuContext->Toolkit.Pin()->PlaybackContext->BuildWorldPickerCombo(), LOCTEXT("PlaybackContext", "PlaybackContext") );
374   Записывает в PlaybackContextEntry.StyleNameOverride значение SequencerToolbarStyleName
376   Объявляет — FToolMenuSection& Section = InMenu->AddSection("LevelSequenceEditor");
377   Вызывает Section.AddEntry(PlaybackContextEntry)
```

<a id="sym-507727"></a>

## FLevelSequenceEditorToolkit::AddDefaultTracksForActor

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.cpp, строка 383 · function

```
void FLevelSequenceEditorToolkit::AddDefaultTracksForActor(AActor & Actor,const FGuid Binding)
```

AST · строки 383–389

```
385 Если (ULevelSequenceEditorSubsystem* Subsystem = GEditor->GetEditorSubsystem<ULevelSequenceEditorSubsystem>())
387   Вызывает Subsystem->AddDefaultTracksForActor(Sequencer.ToSharedRef(), Actor, Binding)
```

<a id="sym-507728"></a>

## FLevelSequenceEditorToolkit::OnSequencerReceivedFocus

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.cpp, строка 395 · function

```
void FLevelSequenceEditorToolkit::OnSequencerReceivedFocus()
```

AST · строки 395–401

```
397 Если (Sequencer.IsValid())
399   Вызывает FLevelEditorSequencerIntegration::Get().OnSequencerReceivedFocus(Sequencer.ToSharedRef())
```

<a id="sym-507729"></a>

## FLevelSequenceEditorToolkit::OnInitToolMenuContext

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.cpp, строка 403 · function

```
void FLevelSequenceEditorToolkit::OnInitToolMenuContext(FToolMenuContext & MenuContext)
```

AST · строки 403–408

```
405 Объявляет — ULevelSequenceEditorMenuContext* LevelSequenceEditorMenuContext = NewObject<ULevelSequenceEditorMenuContext>();
406 Записывает в LevelSequenceEditorMenuContext->Toolkit значение SharedThis(this)
407 Вызывает MenuContext.AddObject(LevelSequenceEditorMenuContext)
```

<a id="sym-507730"></a>

## FLevelSequenceEditorToolkit::HandleActorAddedToSequencer

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.cpp, строка 411 · function

```
void FLevelSequenceEditorToolkit::HandleActorAddedToSequencer(AActor * Actor,const FGuid Binding)
```

Передаёт управление AddDefaultTracksForActor с аргументами *Actor, Binding. Сам вызов записан как отдельная инструкция.

AST · строки 411–414

```
413 Вызывает AddDefaultTracksForActor(*Actor, Binding)
```

<a id="sym-507731"></a>

## FLevelSequenceEditorToolkit::HandleVREditorModeExit

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.cpp, строка 417 · function

```
void FLevelSequenceEditorToolkit::HandleVREditorModeExit()
```

AST с фрагментами · строки 417–428

```
419 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS UWorld* World = PlaybackContext->GetPlaybackContext()->GetWorld();
421 Объявляет — UVREditorMode* VRMode = CastChecked<UVREditorMode>( GEditor->GetEditorWorldExtensionsManager()->GetEditorWorldExtensions( World )->FindExtension( UVREditorMode::StaticClass() ) );
424 Вызывает Sequencer->SetAutoChangeMode(VRMode->GetSavedEditorState().AutoChangeMode)
425 Вызывает Sequencer->SetKeyGroupMode(VRMode->GetSavedEditorState().bKeyAllEnabled ? EKeyGroupMode::KeyAll : EKeyGroupMode::KeyChanged)
426 Вызывает VRMode->OnVREditingModeExit_Handler.Unbind()
427 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-507732"></a>

## FLevelSequenceEditorToolkit::HandleMapChanged

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.cpp, строка 430 · function

```
void FLevelSequenceEditorToolkit::HandleMapChanged(class UWorld * NewWorld,EMapChangeType MapChangeType)
```

AST · строки 430–438

```
433 Если ( ( MapChangeType == EMapChangeType::LoadMap || MapChangeType == EMapChangeType::NewMap || MapChangeType == EMapChangeType::TearDownWorld) )
435   Вызывает Sequencer->GetSpawnRegister().CleanUp(*Sequencer)
436   Вызывает CloseWindow(EAssetEditorCloseReason::AssetUnloadingOrInvalid)
```

<a id="sym-507733"></a>

## FLevelSequenceEditorToolkit::AddShot

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.cpp, строка 440 · function

```
void FLevelSequenceEditorToolkit::AddShot(UMovieSceneCinematicShotTrack * ShotTrack,const FString & ShotAssetName,const FString & ShotPackagePath,FFrameNumber ShotStartTime,FFrameNumber ShotEndTime,UObject * AssetToDuplicate,const FString & FirstShotAssetName)
```

AST · строки 440–538

```
443 Объявляет — UObject* ShotAsset = LevelSequenceEditorHelpers::CreateLevelSequenceAsset(ShotAssetName, ShotPackagePath, AssetToDuplicate);
444 Объявляет — UMovieSceneSequence* ShotSequence = Cast<UMovieSceneSequence>(ShotAsset);
445 Объявляет — UMovieSceneSubSection* ShotSubSection = ShotTrack->AddSequence(ShotSequence, ShotStartTime, (ShotEndTime-ShotStartTime).Value);
448 Вызывает GetSequencer()->ForceEvaluate()
449 Вызывает GetSequencer()->FocusSequenceInstance(*ShotSubSection)
451 Объявляет — const ULevelSequenceWithShotsSettings* LevelSequenceSettings = GetDefault<ULevelSequenceWithShotsSettings>();
452 Объявляет — const UMovieSceneToolsProjectSettings* ProjectSettings = GetDefault<UMovieSceneToolsProjectSettings>();
455 Если (LevelSequenceSettings->SubSequenceNames.Num())
457   Объявляет — UMovieSceneSubTrack* SubTrack = Cast<UMovieSceneSubTrack>(ShotSequence->GetMovieScene()->FindTrack(UMovieSceneSubTrack::StaticClass()));
458   Если (!SubTrack)
460     Записывает в SubTrack значение Cast<UMovieSceneSubTrack>(ShotSequence->GetMovieScene()->AddTrack(UMovieSceneSubTrack::StaticClass()))
463   Объявляет — int32 RowIndex = 0;
464   Перебор — for (auto SubSequenceName : LevelSequenceSettings->SubSequenceNames)
466     Объявляет — FString SubSequenceAssetName = ShotAssetName + ProjectSettings->TakeSeparator + SubSequenceName.ToString();
468     Объявляет — UMovieSceneSequence* SubSequence = nullptr;
469     Если (!LevelSequenceSettings->bInstanceSubSequences || ShotTrack->GetAllSections().Num() == 1)
471       Объявляет — UObject* SubSequenceAsset = LevelSequenceEditorHelpers::CreateLevelSequenceAsset(SubSequenceAssetName, ShotPackagePath);
472       Записывает в SubSequence значение Cast<UMovieSceneSequence>(SubSequenceAsset)
474     Иначе
477       Объявляет — UMovieSceneSubSection* FirstShotSubSection = Cast<UMovieSceneSubSection>(ShotTrack->GetAllSections()[0]);
478       Объявляет — UMovieSceneSequence* FirstShotSequence = FirstShotSubSection->GetSequence();
479       Объявляет — UMovieSceneSubTrack* FirstShotSubTrack = Cast<UMovieSceneSubTrack>(FirstShotSequence->GetMovieScene()->FindTrack(UMovieSceneSubTrack::StaticClass()));
481       Объявляет — FString FirstShotSubSequenceAssetName = FirstShotAssetName + ProjectSettings->TakeSeparator + SubSequenceName.ToString();
483       Перебор — for (auto Section : FirstShotSubTrack->GetAllSections())
485         Объявляет — UMovieSceneSubSection* SubSection = Cast<UMovieSceneSubSection>(Section);
486         Если (SubSection->GetSequence()->GetDisplayName().ToString() == FirstShotSubSequenceAssetName)
488           Записывает в SubSequence значение SubSection->GetSequence()
489           Выходит из ближайшего цикла или switch — break;
494     Если (SubSequence != nullptr)
496       Объявляет — UMovieSceneSubSection* SubSection = SubTrack->AddSequence(SubSequence, 0, (ShotEndTime-ShotStartTime).Value);
497       Вызывает SubSection->SetRowIndex(RowIndex++)
503 Объявляет — UMovieSceneTrack* CameraCutTrack = ShotSequence->GetMovieScene()->GetCameraCutTrack();
504 Если (!CameraCutTrack)
507   Объявляет — ACineCameraActor* NewCamera = GCurrentLevelEditingViewportClient->GetWorld()->SpawnActor<ACineCameraActor>();
508   Вызывает NewCamera->SetActorLocation(GCurrentLevelEditingViewportClient->GetViewLocation(), false)
509   Вызывает NewCamera->SetActorRotation(GCurrentLevelEditingViewportClient->GetViewRotation())
512   Объявляет — const USequencerSettings* SequencerSettings = GetDefault<USequencerSettings>();
513   Объявляет — const bool bCreateSpawnableCamera = SequencerSettings->GetCreateSpawnableCameras() && ShotSequence->AllowsSpawnableObjects();
515   Объявляет — FGuid CameraGuid;
516   Если (bCreateSpawnableCamera)
518     Объявляет — FString NewName = MovieSceneHelpers::MakeUniqueBindingName(ShotSequence->GetMovieScene(), FName::NameToDisplayString(ACineCameraActor::StaticClass()->GetFName().ToString(), false));
519     Объявляет — UE::Sequencer::FCreateBindingParams CreateBindingParams;
520     Записывает в CreateBindingParams.bSpawnable значение true
521     Записывает в CreateBindingParams.BindingNameOverride значение NewName
522     Записывает в CameraGuid значение FSequencerUtilities::CreateBinding(GetSequencer().ToSharedRef(), *NewCamera, CreateBindingParams)
524     Объявляет — UObject* SpawnedCamera = GetSequencer()->FindSpawnedObjectOrTemplate(CameraGuid);
525     Если (SpawnedCamera)
527       Вызывает GCurrentLevelEditingViewportClient->GetWorld()->EditorDestroyActor(NewCamera, true)
528       Записывает в NewCamera значение Cast<ACineCameraActor>(SpawnedCamera)
531   Иначе
533     Записывает в CameraGuid значение GetSequencer()->CreateBinding(*NewCamera, NewCamera->GetActorLabel())
536   Вызывает AddDefaultTracksForActor(*NewCamera, CameraGuid)
```

<a id="sym-507734"></a>

## FLevelSequenceEditorToolkit::HandleLevelSequenceWithShotsCreated

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.cpp, строка 540 · function

```
void FLevelSequenceEditorToolkit::HandleLevelSequenceWithShotsCreated(UObject * LevelSequenceWithShotsAsset)
```

AST · строки 540–624

```
542 Объявляет — UMovieSceneSequence* LevelSequenceWithShots = Cast<UMovieSceneSequence>(LevelSequenceWithShotsAsset);
543 Если (!LevelSequenceWithShots)
545   Завершает вызов без значения
548 Объявляет — const FScopedTransaction Transaction( LOCTEXT( "CreateLevelSequenceWithShots", "Create Level Sequence with Shots" ) );
550 Объявляет — const ULevelSequenceWithShotsSettings* LevelSequenceSettings = GetDefault<ULevelSequenceWithShotsSettings>();
551 Объявляет — uint32 NumShots = LevelSequenceSettings->NumShots;
552 Объявляет — ULevelSequence* AssetToDuplicate = LevelSequenceSettings->SequenceToDuplicate.Get();
554 Объявляет — const UMovieSceneToolsProjectSettings* ProjectSettings = GetDefault<UMovieSceneToolsProjectSettings>();
556 Объявляет — UMovieSceneCinematicShotTrack* ShotTrack = LevelSequenceWithShots->GetMovieScene()->AddTrack<UMovieSceneCinematicShotTrack>();
558 Объявляет — FFrameRate TickResolution = LevelSequenceWithShots->GetMovieScene()->GetTickResolution();
561 Объявляет — FFrameNumber SequenceStartTime = (ProjectSettings->DefaultStartTime * TickResolution).FloorToFrame();
562 Объявляет — FFrameNumber ShotStartTime = SequenceStartTime;
563 Объявляет — FFrameNumber ShotEndTime = ShotStartTime;
565 Объявляет — int32 ShotDuration = (ProjectSettings->DefaultDuration * TickResolution).RoundToFrame().Value;
567 Если (ProjectSettings->DefaultDuration * NumShots > TickResolution.MaxSeconds())
569   Записывает в ShotDuration значение ((TickResolution.MaxSeconds() / NumShots) * TickResolution).RoundToFrame().Value
571   Вызывает UE_LOGF(LogLevelSequenceEditor, Warning, "Default shot duration: %f is too large for creating %d shots. Clamping shot duration to: %f", ProjectSettings->DefaultDuration, NumShots, TickResolution.MaxSeconds() / NumShots)
574 Объявляет — FString FirstShotName;
575 Цикл — for (uint32 ShotIndex = 0; ShotIndex < NumShots; ++ShotIndex)
577   Обновляет ShotEndTime операцией += с ShotDuration
579   Объявляет — FString ShotName = MovieSceneToolHelpers::GenerateNewSubsequenceName(ShotTrack->GetAllSections(), ProjectSettings->ShotPrefix, ShotStartTime);
580   Объявляет — FString ShotPackagePath = MovieSceneToolHelpers::GenerateNewSubsequencePath(LevelSequenceWithShots->GetMovieScene(), ProjectSettings->ShotPrefix, ShotName);
582   Если (ShotIndex == 0)
584     Записывает в FirstShotName значение ShotName
587   Вызывает AddShot(ShotTrack, ShotName, ShotPackagePath, ShotStartTime, ShotEndTime, AssetToDuplicate, FirstShotName)
588   Вызывает GetSequencer()->ResetToNewRootSequence(*LevelSequenceWithShots)
590   Записывает в ShotStartTime значение ShotEndTime
593 Вызывает LevelSequenceWithShots->GetMovieScene()->SetPlaybackRange(SequenceStartTime, (ShotEndTime - SequenceStartTime).Value)
595 Ветка препроцессора — #if WITH_EDITORONLY_DATA
596   Объявляет — const double SequenceStartSeconds = SequenceStartTime / TickResolution;
597   Объявляет — const double SequenceEndSeconds = ShotEndTime / TickResolution;
598   Объявляет — const double OutputChange = (SequenceEndSeconds - SequenceStartSeconds) * 0.1;
600   Объявляет — FMovieSceneEditorData& EditorData = LevelSequenceWithShots->GetMovieScene()->GetEditorData();
601   Записывает в EditorData.ViewStart значение EditorData.WorkStart = SequenceStartSeconds - OutputChange
602   Записывает в EditorData.ViewEnd значение EditorData.WorkEnd = SequenceEndSeconds + OutputChange
605 Вызывает GetSequencer()->ResetToNewRootSequence(*LevelSequenceWithShots)
607 Объявляет — UActorFactory* ActorFactory = GEditor->FindActorFactoryForActorClass(ALevelSequenceActor::StaticClass());
608 Если (!ensure(ActorFactory))
610   Завершает вызов без значения
613 Если (ALevelSequenceActor* NewActor = Cast<ALevelSequenceActor>(GEditor->UseActorFactory(ActorFactory, FAssetData(LevelSequenceWithShotsAsset), &FTransform::Identity)))
615   Если (GCurrentLevelEditingViewportClient != nullptr && GCurrentLevelEditingViewportClient->IsPerspective())
617     Вызывает GEditor->MoveActorInFrontOfCamera(*NewActor, GCurrentLevelEditingViewportClient->GetViewLocation(), GCurrentLevelEditingViewportClient->GetViewRotation().Vector())
619   Иначе
621     Вызывает GEditor->MoveViewportCamerasToActor(*NewActor, false)
```

<a id="sym-507735"></a>

## FLevelSequenceEditorToolkit::HandleTabManagerSpawnTab

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.cpp, строка 626 · function

```
TSharedRef<SDockTab> FLevelSequenceEditorToolkit::HandleTabManagerSpawnTab(const FSpawnTabArgs & Args)
```

AST · строки 626–642

```
628 Объявляет — TSharedPtr<SWidget> TabWidget = SNullWidget::NullWidget;
630 Если (Args.GetTabId() == SequencerMainTabId)
632   Записывает в TabWidget значение Sequencer->GetSequencerWidget()
635 Возвращает SNew(SDockTab) .Label(LOCTEXT("SequencerMainTitle", "Sequencer")) .TabColorScale(GetTabColorScale()) .TabRole(ETabRole::PanelTab) [ TabWidget.ToSharedRef() ]
```

<a id="sym-507736"></a>

## FLevelSequenceEditorToolkit::SaveAsset_Execute

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.cpp, строка 644 · function

```
void FLevelSequenceEditorToolkit::SaveAsset_Execute()
```

AST · строки 644–647

```
646 Вызывает GetSequencer()->Save()
```

<a id="sym-507737"></a>

## FLevelSequenceEditorToolkit::OnClose

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.cpp, строка 649 · function

```
void FLevelSequenceEditorToolkit::OnClose()
```

AST с фрагментами · строки 649–666

```
652 Вызывает UToolMenus::Get()->UnregisterOwnerByName(UE::MovieScene::Private::ViewportToolbarOwnerName)
654 Объявляет — UWorld* World = PlaybackContext->GetPlaybackContext()->GetWorld();
655 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS UVREditorMode* VRMode = Cast<UVREditorMode>(GEditor->GetEditorWorldExtensionsManager()->GetEditorWorldExtensions(World)->FindExtension(UVREditorMode::StaticClass()));
657 Если (VRMode != nullptr)
660   Вызывает VRMode->RefreshVREditorSequencer(nullptr)
662 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS OpenToolkits.Remove(this);
665 Вызывает OnClosedEvent.Broadcast()
```

<a id="sym-507738"></a>

## FLevelSequenceEditorToolkit::CanFindInContentBrowser

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.cpp, строка 668 · function

```
bool FLevelSequenceEditorToolkit::CanFindInContentBrowser() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 668–672

```
671 Возвращает false
```

<a id="sym-507739"></a>

## FLevelSequenceEditorToolkit::FLevelSequenceEditorToolkit

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.h, строка 38 · prototype

```
FLevelSequenceEditorToolkit::FLevelSequenceEditorToolkit(const TSharedRef<ISlateStyle> & InStyle)
```

[Разбор связанной реализации](symbols-0508.md#sym-507716)

Комментарий исходника

```
Creates and initializes a new instance.

@param InStyle The style set to use.
```

<a id="sym-507740"></a>

## FLevelSequenceEditorToolkit::~FLevelSequenceEditorToolkit

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.h, строка 41 · prototype

```
FLevelSequenceEditorToolkit::~FLevelSequenceEditorToolkit()
```

[Разбор связанной реализации](symbols-0508.md#sym-507717)

Комментарий исходника

```
Virtual destructor
```

<a id="sym-507741"></a>

## FLevelSequenceEditorToolkit::IterateOpenToolkits

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.h, строка 46 · prototype

```
void FLevelSequenceEditorToolkit::IterateOpenToolkits(TFunctionRef<bool (FLevelSequenceEditorToolkit &)> Iter)
```

[Разбор связанной реализации](symbols-0508.md#sym-507714)

Комментарий исходника

```
Iterate all open level sequence editor toolkits
```

<a id="sym-507742"></a>

## FLevelSequenceEditorToolkit::DECLARE_EVENT_OneParam

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.h, строка 49 · prototype

```
FLevelSequenceEditorToolkit::DECLARE_EVENT_OneParam(FLevelSequenceEditorToolkit,FLevelSequenceEditorToolkitOpened,FLevelSequenceEditorToolkit &)
```

Явное объявление · строки 49–49

```
Объявляет событие. Аргументы объявления — (FLevelSequenceEditorToolkit,FLevelSequenceEditorToolkitOpened,FLevelSequenceEditorToolkit &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-507743"></a>

## FLevelSequenceEditorToolkit::OnOpened

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.h, строка 50 · prototype

```
FLevelSequenceEditorToolkitOpened & FLevelSequenceEditorToolkit::OnOpened()
```

[Разбор связанной реализации](symbols-0508.md#sym-507715)

<a id="sym-507744"></a>

## FLevelSequenceEditorToolkit::DECLARE_EVENT

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.h, строка 53 · prototype

```
FLevelSequenceEditorToolkit::DECLARE_EVENT(FLevelSequenceEditorToolkit,FLevelSequenceEditorToolkitClosed)
```

Явное объявление · строки 53–53

```
Объявляет событие. Аргументы объявления — (FLevelSequenceEditorToolkit,FLevelSequenceEditorToolkitClosed). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-507745"></a>

## FLevelSequenceEditorToolkit::OnClosed

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.h, строка 54 · function

```
FLevelSequenceEditorToolkitClosed & FLevelSequenceEditorToolkit::OnClosed()
```

Границы Ctags · строки 54–54

```
54 Возвращает OnClosedEvent
```

<a id="sym-507746"></a>

## FLevelSequenceEditorToolkit::Initialize

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.h, строка 66 · prototype

```
void FLevelSequenceEditorToolkit::Initialize(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,ULevelSequence * LevelSequence)
```

[Разбор связанной реализации](symbols-0508.md#sym-507718)

Комментарий исходника

```
Initialize this asset editor.

@param Mode Asset editing mode for this editor (standalone or world-centric).
@param InitToolkitHost When Mode is WorldCentric, this is the level editor instance to spawn this editor within.
@param LevelSequence The animation to edit.
@param TrackEditorDelegates Delegates to call to create auto-key handlers for this sequencer.
```

<a id="sym-507747"></a>

## FLevelSequenceEditorToolkit::GetSequencer

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.h, строка 73 · function

```
TSharedPtr<ISequencer> FLevelSequenceEditorToolkit::GetSequencer() const
```

AST · строки 73–76

```
75 Возвращает Sequencer
```

<a id="sym-507748"></a>

## FLevelSequenceEditorToolkit::AddReferencedObjects

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.h, строка 82 · function

```
void FLevelSequenceEditorToolkit::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами LevelSequence. Сам вызов записан как отдельная инструкция.

AST · строки 82–85

```
84 Вызывает Collector.AddReferencedObject(LevelSequence)
```

<a id="sym-507749"></a>

## FLevelSequenceEditorToolkit::GetReferencerName

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.h, строка 86 · function

```
FString FLevelSequenceEditorToolkit::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FLevelSequenceEditorToolkit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает TEXT("FLevelSequenceEditorToolkit")
```

<a id="sym-507750"></a>

## FLevelSequenceEditorToolkit::SaveAsset_Execute

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.h, строка 91 · prototype

```
void FLevelSequenceEditorToolkit::SaveAsset_Execute()
```

[Разбор связанной реализации](symbols-0508.md#sym-507736)

<a id="sym-507751"></a>

## FLevelSequenceEditorToolkit::OnClose

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.h, строка 92 · prototype

```
void FLevelSequenceEditorToolkit::OnClose()
```

[Разбор связанной реализации](symbols-0508.md#sym-507737)

<a id="sym-507752"></a>

## FLevelSequenceEditorToolkit::CanFindInContentBrowser

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.h, строка 93 · prototype

```
bool FLevelSequenceEditorToolkit::CanFindInContentBrowser() const
```

[Разбор связанной реализации](symbols-0508.md#sym-507738)

<a id="sym-507753"></a>

## FLevelSequenceEditorToolkit::GetBaseToolkitName

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.h, строка 99 · prototype

```
FText FLevelSequenceEditorToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0508.md#sym-507719)

<a id="sym-507754"></a>

## FLevelSequenceEditorToolkit::GetToolkitFName

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.h, строка 100 · prototype

```
FName FLevelSequenceEditorToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0508.md#sym-507720)

<a id="sym-507755"></a>

## FLevelSequenceEditorToolkit::GetWorldCentricTabColorScale

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.h, строка 101 · prototype

```
FLinearColor FLevelSequenceEditorToolkit::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0508.md#sym-507721)

<a id="sym-507756"></a>

## FLevelSequenceEditorToolkit::GetWorldCentricTabPrefix

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.h, строка 102 · prototype

```
FString FLevelSequenceEditorToolkit::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0508.md#sym-507722)

<a id="sym-507757"></a>

## FLevelSequenceEditorToolkit::GetTabSuffix

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.h, строка 103 · prototype

```
FText FLevelSequenceEditorToolkit::GetTabSuffix() const
```

[Разбор связанной реализации](symbols-0508.md#sym-507723)

<a id="sym-507758"></a>

## FLevelSequenceEditorToolkit::BringToolkitToFront

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.h, строка 104 · prototype

```
void FLevelSequenceEditorToolkit::BringToolkitToFront()
```

[Разбор связанной реализации](symbols-0508.md#sym-507724)

<a id="sym-507759"></a>

## FLevelSequenceEditorToolkit::AddDefaultTracksForActor

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.h, строка 109 · prototype

```
void FLevelSequenceEditorToolkit::AddDefaultTracksForActor(AActor & Actor,const FGuid Binding)
```

[Разбор связанной реализации](symbols-0508.md#sym-507727)

Комментарий исходника

```
Add default movie scene tracks for the given actor.
```

<a id="sym-507760"></a>

## FLevelSequenceEditorToolkit::AddShot

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.h, строка 112 · prototype

```
void FLevelSequenceEditorToolkit::AddShot(UMovieSceneCinematicShotTrack * ShotTrack,const FString & ShotAssetName,const FString & ShotPackagePath,FFrameNumber ShotStartTime,FFrameNumber ShotEndTime,UObject * AssetToDuplicate,const FString & FirstShotAssetName)
```

[Разбор связанной реализации](symbols-0508.md#sym-507733)

Комментарий исходника

```
Add a shot to a sequence
```

<a id="sym-507761"></a>

## FLevelSequenceEditorToolkit::OnSequencerReceivedFocus

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.h, строка 115 · prototype

```
void FLevelSequenceEditorToolkit::OnSequencerReceivedFocus()
```

[Разбор связанной реализации](symbols-0508.md#sym-507728)

Комментарий исходника

```
Called whenever sequencer has received focus
```

<a id="sym-507762"></a>

## FLevelSequenceEditorToolkit::OnInitToolMenuContext

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.h, строка 118 · prototype

```
void FLevelSequenceEditorToolkit::OnInitToolMenuContext(FToolMenuContext & MenuContext)
```

[Разбор связанной реализации](symbols-0508.md#sym-507729)

Комментарий исходника

```
Called whenever sequencer in initializing tool menu context
```

<a id="sym-507763"></a>

## FLevelSequenceEditorToolkit::ExtendSequencerToolbar

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.h, строка 122 · prototype

```
void FLevelSequenceEditorToolkit::ExtendSequencerToolbar(FName InToolMenuName)
```

[Разбор связанной реализации](symbols-0508.md#sym-507725)

<a id="sym-507764"></a>

## FLevelSequenceEditorToolkit::HandleMapChanged

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.h, строка 125 · prototype

```
void FLevelSequenceEditorToolkit::HandleMapChanged(UWorld * NewWorld,EMapChangeType MapChangeType)
```

[Разбор связанной реализации](symbols-0508.md#sym-507732)

Комментарий исходника

```
Callback for map changes.
```

<a id="sym-507765"></a>

## FLevelSequenceEditorToolkit::HandleLevelSequenceWithShotsCreated

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.h, строка 128 · prototype

```
void FLevelSequenceEditorToolkit::HandleLevelSequenceWithShotsCreated(UObject * LevelSequenceWithShotsAsset)
```

[Разбор связанной реализации](symbols-0508.md#sym-507734)

Комментарий исходника

```
Callback for when a sequence with shots is created.
```

<a id="sym-507766"></a>

## FLevelSequenceEditorToolkit::HandleTabManagerSpawnTab

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.h, строка 131 · prototype

```
TSharedRef<SDockTab> FLevelSequenceEditorToolkit::HandleTabManagerSpawnTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0508.md#sym-507735)

Комментарий исходника

```
Callback for spawning tabs.
```

<a id="sym-507767"></a>

## FLevelSequenceEditorToolkit::HandleActorAddedToSequencer

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.h, строка 134 · prototype

```
void FLevelSequenceEditorToolkit::HandleActorAddedToSequencer(AActor * Actor,const FGuid Binding)
```

[Разбор связанной реализации](symbols-0508.md#sym-507730)

Комментарий исходника

```
Callback for actor added to sequencer.
```

<a id="sym-507768"></a>

## FLevelSequenceEditorToolkit::HandleVREditorModeExit

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/LevelSequenceEditorToolkit.h, строка 137 · prototype

```
void FLevelSequenceEditorToolkit::HandleVREditorModeExit()
```

[Разбор связанной реализации](symbols-0508.md#sym-507731)

Комментарий исходника

```
Callback for VR Editor mode exiting
```

<a id="sym-507769"></a>

## UE::Sequencer::FLevelSequenceCustomization::AddCustomization

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.cpp, строка 41 · function

```
void UE::Sequencer::FLevelSequenceCustomization::AddCustomization(TUniquePtr<ISequencerCustomization> NewCustomization)
```

AST · строки 41–44

```
43 Вызывает AdditionalCustomizations.Add(MoveTemp(NewCustomization))
```

<a id="sym-507770"></a>

## UE::Sequencer::FLevelSequenceCustomization::RegisterSequencerCustomization

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.cpp, строка 46 · function

```
void UE::Sequencer::FLevelSequenceCustomization::RegisterSequencerCustomization(FSequencerCustomizationBuilder & Builder)
```

AST · строки 46–62

```
48 Записывает в WeakSequencer значение Builder.GetSequencer().AsShared()
50 Вызывает BindCommands()
52 Объявляет — FSequencerCustomizationInfo Customization;
53 Записывает в Customization.ActionsMenuExtender значение CreateActionsMenuExtender()
54 Записывает в Customization.OnBuildObjectBindingContextMenu значение FOnGetSequencerMenuExtender::CreateRaw(this, &FLevelSequenceCustomization::CreateObjectBindingContextMenuExtender)
55 Записывает в Customization.OnBuildSidebarMenu значение FOnGetSequencerMenuExtender::CreateRaw(this, &FLevelSequenceCustomization::CreateObjectBindingSidebarMenuExtender)
56 Вызывает Builder.AddCustomization(Customization)
58 Перебор — for(TUniquePtr<ISequencerCustomization>& ExternalCustomization : AdditionalCustomizations)
60   Вызывает ExternalCustomization->RegisterSequencerCustomization(Builder)
```

<a id="sym-507771"></a>

## UE::Sequencer::FLevelSequenceCustomization::UnregisterSequencerCustomization

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.cpp, строка 64 · function

```
void UE::Sequencer::FLevelSequenceCustomization::UnregisterSequencerCustomization()
```

AST · строки 64–73

```
66 Перебор — for(TUniquePtr<ISequencerCustomization>& ExternalCustomization : AdditionalCustomizations)
68   Вызывает ExternalCustomization->UnregisterSequencerCustomization()
71 Записывает в CommandList значение nullptr
72 Записывает в WeakSequencer значение nullptr
```

<a id="sym-507772"></a>

## UE::Sequencer::FLevelSequenceCustomization::BindCommands

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.cpp, строка 75 · function

```
void UE::Sequencer::FLevelSequenceCustomization::BindCommands()
```

AST · строки 75–133

```
77 Объявляет — const FLevelSequenceEditorCommands& Commands = FLevelSequenceEditorCommands::Get();
79 Записывает в CommandList значение MakeShared<FUICommandList>().ToSharedPtr()
81 Вызывает CommandList->MapAction( Commands.ImportFBX, FExecuteAction::CreateRaw(this, &FLevelSequenceCustomization::ImportFBX), FCanExecuteAction::CreateLambda([] { return true; }))
86 Вызывает CommandList->MapAction( Commands.ExportFBX, FExecuteAction::CreateRaw(this, &FLevelSequenceCustomization::ExportFBX), FCanExecuteAction::CreateLambda([] { return true; }))
91 Объявляет — constexpr int32 MinSectionsRequiredForSnapping = 1;
92 Вызывает CommandList->MapAction( Commands.SnapSectionsToTimelineUsingSourceTimecode, FExecuteAction::CreateRaw(this, &FLevelSequenceCustomization::SnapSectionsToTimelineUsingSourceTimecode), FCanExecuteAction::CreateRaw(this, &FLevelSequenceCustomization::DoesMovieSceneHaveEnoughSectionsSelected, MinSectionsRequiredForSnapping))
97 Объявляет — constexpr int32 MinSectionsRequiredForSyncing = 2;
98 Вызывает CommandList->MapAction( Commands.SyncSectionsUsingSourceTimecode, FExecuteAction::CreateRaw(this, &FLevelSequenceCustomization::SyncSectionsUsingSourceTimecode), FCanExecuteAction::CreateRaw(this, &FLevelSequenceCustomization::DoesMovieSceneHaveEnoughSectionsSelected, MinSectionsRequiredForSyncing))
103 Вызывает CommandList->MapAction( Commands.FixActorReferences, FExecuteAction::CreateRaw(this, &FLevelSequenceCustomization::FixActorReferences))
107 Вызывает CommandList->MapAction( Commands.BakeTransform, FExecuteAction::CreateRaw(this, &FLevelSequenceCustomization::BakeTransform))
111 Вызывает CommandList->MapAction( Commands.AddActorsToBinding, FExecuteAction::CreateRaw(this, &FLevelSequenceCustomization::AddActorsToBinding), FCanExecuteAction::CreateRaw(this, &FLevelSequenceCustomization::AreAnyActorsSelected))
116 Вызывает CommandList->MapAction( Commands.ReplaceBindingWithActors, FExecuteAction::CreateRaw(this, &FLevelSequenceCustomization::ReplaceBindingWithActors), FCanExecuteAction::CreateRaw(this, &FLevelSequenceCustomization::AreAnyActorsSelected))
121 Вызывает CommandList->MapAction( Commands.RemoveActorsFromBinding, FExecuteAction::CreateRaw(this, &FLevelSequenceCustomization::RemoveActorsFromBinding), FCanExecuteAction::CreateRaw(this, &FLevelSequenceCustomization::AreAnyActorsSelected))
126 Вызывает CommandList->MapAction( Commands.RemoveAllBindings, FExecuteAction::CreateRaw(this, &FLevelSequenceCustomization::RemoveAllBindings))
130 Вызывает CommandList->MapAction( Commands.RemoveInvalidBindings, FExecuteAction::CreateRaw(this, &FLevelSequenceCustomization::RemoveInvalidBindings))
```

<a id="sym-507773"></a>

## UE::Sequencer::FLevelSequenceCustomization::BindCommands::__anon446c46410102

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.cpp, строка 84 · function

```
UE::Sequencer::FLevelSequenceCustomization::BindCommands::__anon446c46410102
```

Лямбда AST · строки 84–84

```
84 Захват лямбды — []
84 Возвращает true
```

<a id="sym-507774"></a>

## UE::Sequencer::FLevelSequenceCustomization::BindCommands::__anon446c46410202

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.cpp, строка 89 · function

```
UE::Sequencer::FLevelSequenceCustomization::BindCommands::__anon446c46410202
```

Лямбда AST · строки 89–89

```
89 Захват лямбды — []
89 Возвращает true
```

<a id="sym-507775"></a>

## UE::Sequencer::FLevelSequenceCustomization::CreateActionsMenuExtender

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.cpp, строка 135 · function

```
TSharedPtr<FExtender> UE::Sequencer::FLevelSequenceCustomization::CreateActionsMenuExtender()
```

AST · строки 135–164

```
137 Объявляет — TSharedPtr<FExtender> ActionsMenuExtender = MakeShared<FExtender>();
139 Вызывает ActionsMenuExtender->AddMenuExtension( "SequenceOptions", EExtensionHook::First, CommandList, FMenuExtensionDelegate::CreateLambda([](FMenuBuilder& MenuBuilder) { MenuBuilder.AddMenuEntry(FLevelSequenceEditorCommands::Get().BakeTransform); MenuBuilder.AddMenuEntry(FLevelSequenceEditorCommands::Get().ImportFBX); MenuBuilder.AddMenuEntry(FLevelSequenceEditorCommands::Get().ExportFBX); }))
148 Вызывает ActionsMenuExtender->AddMenuExtension( "Transform", EExtensionHook::After, CommandList, FMenuExtensionDelegate::CreateLambda([](FMenuBuilder& MenuBuilder) { MenuBuilder.AddMenuEntry(FLevelSequenceEditorCommands::Get().SnapSectionsToTimelineUsingSourceTimecode); MenuBuilder.AddMenuEntry(FLevelSequenceEditorCommands::Get().SyncSectionsUsingSourceTimecode); }))
156 Вызывает ActionsMenuExtender->AddMenuExtension( "Bindings", EExtensionHook::First, CommandList, FMenuExtensionDelegate::CreateLambda([this](FMenuBuilder& MenuBuilder) { MenuBuilder.AddMenuEntry(FLevelSequenceEditorCommands::Get().FixActorReferences); }))
163 Возвращает ActionsMenuExtender
```

<a id="sym-507776"></a>

## UE::Sequencer::FLevelSequenceCustomization::CreateActionsMenuExtender::__anon446c46410302

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.cpp, строка 142 · function

```
UE::Sequencer::FLevelSequenceCustomization::CreateActionsMenuExtender::__anon446c46410302(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 142–146

```
141 Захват лямбды — []
143 Вызывает MenuBuilder.AddMenuEntry(FLevelSequenceEditorCommands::Get().BakeTransform)
144 Вызывает MenuBuilder.AddMenuEntry(FLevelSequenceEditorCommands::Get().ImportFBX)
145 Вызывает MenuBuilder.AddMenuEntry(FLevelSequenceEditorCommands::Get().ExportFBX)
```

<a id="sym-507777"></a>

## UE::Sequencer::FLevelSequenceCustomization::CreateActionsMenuExtender::__anon446c46410402

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.cpp, строка 151 · function

```
UE::Sequencer::FLevelSequenceCustomization::CreateActionsMenuExtender::__anon446c46410402(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 151–154

```
150 Захват лямбды — []
152 Вызывает MenuBuilder.AddMenuEntry(FLevelSequenceEditorCommands::Get().SnapSectionsToTimelineUsingSourceTimecode)
153 Вызывает MenuBuilder.AddMenuEntry(FLevelSequenceEditorCommands::Get().SyncSectionsUsingSourceTimecode)
```

<a id="sym-507778"></a>

## UE::Sequencer::FLevelSequenceCustomization::CreateActionsMenuExtender::__anon446c46410502

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.cpp, строка 159 · function

```
UE::Sequencer::FLevelSequenceCustomization::CreateActionsMenuExtender::__anon446c46410502(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 159–161

```
158 Захват лямбды — [this]
160 Вызывает MenuBuilder.AddMenuEntry(FLevelSequenceEditorCommands::Get().FixActorReferences)
```

<a id="sym-507779"></a>

## UE::Sequencer::FLevelSequenceCustomization::ImportFBX

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.cpp, строка 166 · function

```
void UE::Sequencer::FLevelSequenceCustomization::ImportFBX()
```

AST · строки 166–170

```
168 Объявляет — FLevelSequenceFBXInterop Interop(WeakSequencer.Pin().ToSharedRef());
169 Вызывает Interop.ImportFBX()
```

<a id="sym-507780"></a>

## UE::Sequencer::FLevelSequenceCustomization::ExportFBX

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.cpp, строка 172 · function

```
void UE::Sequencer::FLevelSequenceCustomization::ExportFBX()
```

AST · строки 172–176

```
174 Объявляет — FLevelSequenceFBXInterop Interop(WeakSequencer.Pin().ToSharedRef());
175 Вызывает Interop.ExportFBX()
```

<a id="sym-507781"></a>

## UE::Sequencer::FLevelSequenceCustomization::SnapSectionsToTimelineUsingSourceTimecode

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.cpp, строка 178 · function

```
void UE::Sequencer::FLevelSequenceCustomization::SnapSectionsToTimelineUsingSourceTimecode()
```

AST · строки 178–186

```
180 Если (const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
182   Объявляет — TArray<UMovieSceneSection*> Sections;
183   Вызывает Sequencer->GetSelectedSections(Sections)
184   Вызывает FSequencerUtilities::SnapSectionsToTimelineUsingSourceTimecode(Sequencer.ToSharedRef(), Sections)
```

<a id="sym-507782"></a>

## UE::Sequencer::FLevelSequenceCustomization::SyncSectionsUsingSourceTimecode

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.cpp, строка 188 · function

```
void UE::Sequencer::FLevelSequenceCustomization::SyncSectionsUsingSourceTimecode()
```

AST · строки 188–196

```
190 Если (const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
192   Объявляет — TArray<UMovieSceneSection*> Sections;
193   Вызывает Sequencer->GetSelectedSections(Sections)
194   Вызывает FSequencerUtilities::SyncSectionsUsingSourceTimecode(Sequencer.ToSharedRef(), Sections)
```

<a id="sym-507783"></a>

## UE::Sequencer::FLevelSequenceCustomization::DoesMovieSceneHaveEnoughSectionsSelected

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.cpp, строка 198 · function

```
bool UE::Sequencer::FLevelSequenceCustomization::DoesMovieSceneHaveEnoughSectionsSelected(int32 MinSectionCount)
```

AST · строки 198–210

```
200 Объявляет — const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
201 Если (!Sequencer)
203   Возвращает false
206 Объявляет — TArray<UMovieSceneSection*> SelectedSections;
207 Вызывает Sequencer->GetSelectedSections(SelectedSections)
209 Возвращает (SelectedSections.Num() >= MinSectionCount)
```

<a id="sym-507784"></a>

## UE::Sequencer::FLevelSequenceCustomization::FixActorReferences

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.cpp, строка 212 · function

```
void UE::Sequencer::FLevelSequenceCustomization::FixActorReferences()
```

AST · строки 212–218

```
214 Если (const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
216   Вызывает FSequencerUtilities::FixActorReferences(Sequencer.ToSharedRef())
```

<a id="sym-507785"></a>

## UE::Sequencer::FLevelSequenceCustomization::BakeTransform

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.cpp, строка 220 · function

```
void UE::Sequencer::FLevelSequenceCustomization::BakeTransform()
```

AST · строки 220–263

```
222 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
223 Если (!Sequencer)
225   Завершает вызов без значения
228 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
229 Объявляет — UMovieScene* MovieScene = Sequence ? Sequence->GetMovieScene() : nullptr;
230 Если (!MovieScene)
232   Завершает вызов без значения
235 Объявляет — TArray<FGuid> ObjectBindings;
236 Вызывает Sequencer->GetSelectedObjects(ObjectBindings)
238 Объявляет — TArray<FMovieSceneBindingProxy> BindingProxies;
239 Перебор — for (FGuid Guid : ObjectBindings)
241   Вызывает BindingProxies.Add(FMovieSceneBindingProxy(Guid, Sequence))
244 Объявляет — static FBakingAnimationKeySettings Settings;
245 Записывает в Settings.StartFrame значение UE::MovieScene::DiscreteInclusiveLower(MovieScene->GetPlaybackRange())
246 Записывает в Settings.EndFrame значение UE::MovieScene::DiscreteExclusiveUpper(MovieScene->GetPlaybackRange())
248 Объявляет — TSharedRef<SLevelSequenceBakeTransform> BakeWidget = SNew(SLevelSequenceBakeTransform) .Settings(Settings) .Sequencer(Sequencer.Get()) .OnBake_Lambda([this, &BindingProxies, Sequencer](FBakingAnimationKeySettings InSettings) { if (FSequencerUtilities::BakeTransform(Sequencer.ToSharedRef(), BindingProxies, InSettings)) { Settings = InSettings; } return FReply::Handled(); });
262 Вызывает BakeWidget->OpenDialog(true)
```

<a id="sym-507786"></a>

## UE::Sequencer::FLevelSequenceCustomization::BakeTransform::__anon446c46410602

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.cpp, строка 253 · function

```
UE::Sequencer::FLevelSequenceCustomization::BakeTransform::__anon446c46410602(FBakingAnimationKeySettings InSettings)
```

Лямбда AST · строки 253–260

```
252 Захват лямбды — [this, &BindingProxies, Sequencer]
254 Если (FSequencerUtilities::BakeTransform(Sequencer.ToSharedRef(), BindingProxies, InSettings))
256   Записывает в Settings значение InSettings
259 Возвращает FReply::Handled()
```

<a id="sym-507787"></a>

## UE::Sequencer::FLevelSequenceCustomization::CreateObjectBindingContextMenuExtender

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.cpp, строка 265 · function

```
TSharedPtr<FExtender> UE::Sequencer::FLevelSequenceCustomization::CreateObjectBindingContextMenuExtender(FViewModelPtr InViewModel)
```

AST · строки 265–273

```
267 Объявляет — TSharedRef<FExtender> Extender = MakeShared<FExtender>();
268 Объявляет — TSharedPtr<FObjectBindingModel> ObjectBindingModel = InViewModel->CastThisShared<FObjectBindingModel>();
269 Вызывает Extender->AddMenuExtension( "ObjectBindingActions", EExtensionHook::Before, CommandList, FMenuExtensionDelegate::CreateRaw(this, &FLevelSequenceCustomization::ExtendObjectBindingContextMenu, ObjectBindingModel))
272 Возвращает Extender.ToSharedPtr()
```

<a id="sym-507788"></a>

## UE::Sequencer::FLevelSequenceCustomization::ExtendObjectBindingContextMenu

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.cpp, строка 275 · function

```
void UE::Sequencer::FLevelSequenceCustomization::ExtendObjectBindingContextMenu(FMenuBuilder & MenuBuilder,TSharedPtr<FObjectBindingModel> ObjectBindingModel)
```

AST · строки 275–493

```
277 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
278 Объявляет — TSharedPtr<FSequencerEditorViewModel> EditorViewModel = Sequencer->GetViewModel();
280 Объявляет — FGuid ObjectBindingID = ObjectBindingModel->GetObjectGuid();
281 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
282 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
284 Если (!MovieScene || !ObjectBindingID.IsValid())
286   Завершает вызов без значения
288 Объявляет — bool bShowConvert = true;
290 Если (FMovieScenePossessable* Possessable = MovieScene->FindPossessable(ObjectBindingID))
293   Если (Possessable->GetParent().IsValid())
295     Записывает в bShowConvert значение false
297   Объявляет — bool bCustomBinding = false;
298   Объявляет — bool bMultipleBindings = false;
299   Объявляет — UObject* ResolutionContext = MovieSceneHelpers::GetResolutionContext(Sequence, ObjectBindingID, Sequencer->GetFocusedTemplateID(), Sequencer->GetSharedPlaybackState());
301   Если (const FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences())
303     Записывает в bCustomBinding значение Algo::AnyOf(BindingReferences->GetReferences(ObjectBindingID), [](const FMovieSceneBindingReference& Reference) { return Reference.CustomBinding; })
304     Записывает в bMultipleBindings значение BindingReferences->GetReferences(ObjectBindingID).Num() > 1
305     Объявляет — UE::UniversalObjectLocator::FResolveParams LocatorResolveParams(ResolutionContext);
306     Объявляет — FMovieSceneBindingResolveParams BindingResolveParams{ Sequence, ObjectBindingID, Sequencer->GetFocusedTemplateID(), ResolutionContext };
309     Объявляет — int32 BindingIndex = 0;
310     Объявляет — bool bAnyValidConversions = false;
311     Если (Algo::AnyOf(BindingReferences->GetReferences(ObjectBindingID), [&BindingIndex, Sequencer](const FMovieSceneBindingReference& BindingReference) { return FSequencerUtilities::CanConvertToPossessable(Sequencer.ToSharedRef(), BindingReference.ID, BindingIndex++); }))
315       Записывает в bAnyValidConversions значение true
317     Иначе
319       Объявляет — TArrayView<const TSubclassOf<UMovieSceneCustomBinding>> PrioritySortedCustomBindingTypes = Sequencer->GetSupportedCustomBindingTypes();
320       Перебор — for (const TSubclassOf<UMovieSceneCustomBinding>& CustomBindingType : PrioritySortedCustomBindingTypes)
322         Записывает в BindingIndex значение 0
323         Если (Algo::AllOf(BindingReferences->GetReferences(ObjectBindingID), [&BindingIndex, &CustomBindingType, Sequencer](const FMovieSceneBindingReference& BindingReference) { return FSequencerUtilities::CanConvertToCustomBinding(Sequencer.ToSharedRef(), BindingReference.ID, CustomBindingType, BindingIndex++); }))
328           Записывает в bAnyValidConversions значение true
329           Выходит из ближайшего цикла или switch — break;
333     Если (!bAnyValidConversions)
335       Записывает в bShowConvert значение false
339   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("BindingProperties", "Binding Properties"), LOCTEXT("BindingPropertiesTooltip", "Modify the actor and object bindings for this track"), FNewMenuDelegate::CreateRaw(this, &FLevelSequenceCustomization::AddBindingPropertiesSubMenu))
345   Если (!bCustomBinding)
347     Вызывает MenuBuilder.BeginSection("Possessable")
349     Если (IsSelectedBindingRootPossessable())
351       Вызывает MenuBuilder.AddSubMenu( LOCTEXT("AssignActor", "Assign Actor"), LOCTEXT("AssignActorTooltip", "Assign an actor to this track"), FNewMenuDelegate::CreateRaw(this, &FLevelSequenceCustomization::AddAssignActorSubMenu))
357     Вызывает MenuBuilder.EndSection()
359   Иначе
361     Вызывает MenuBuilder.BeginSection("CustomBinding")
362     Объявляет — bool bCustomSpawnable = MovieSceneHelpers::SupportsObjectTemplate(Sequence, ObjectBindingID, Sequencer->GetSharedPlaybackState());
365     Если (bCustomSpawnable)
367       Вызывает MenuBuilder.AddMenuEntry(FSequencerCommands::Get().SaveCurrentSpawnableState)
369       Если (!bMultipleBindings)
371         Вызывает MenuBuilder.AddSubMenu( LOCTEXT("ChangeClassLabel", "Change Class"), LOCTEXT("ChangeClassTooltip", "Change the class (object template) that this spawns from"), FNewMenuDelegate::CreateLambda([this](FMenuBuilder& MenuBuilder) { const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin(); if (!Sequencer.IsValid()) { return; } UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence(); TArray<FSequencerChangeBindingInfo> Bindings; const FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences(); for (TViewModelPtr<IObjectBindingExtension> ObjectBindingNode : Sequencer->GetViewModel()->GetSelection()->Outliner.Filter<IObjectBindingExtension>()) { int32 BindingIndex = 0; for (const FMovieSceneBindingReference& Reference : BindingReferences->GetReferences(ObjectBindingNode->GetObjectGuid())) { Bindings.Add({ Reference.ID, BindingIndex++ }); } } FSequencerUtilities::AddChangeClassMenu(MenuBuilder, Sequencer.ToSharedRef(), Bindings, TFunction<void()>()); }))
400     Вызывает MenuBuilder.EndSection()
404 Если (bShowConvert)
406   Вызывает MenuBuilder.BeginSection("ConvertBinding")
408   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("ConvertBindingLabel", "Convert Selected Binding(s) To..."), LOCTEXT("ConvertBindingLabelTooltip", "Convert selected bindings into another binding type"), FNewMenuDelegate::CreateLambda([this](FMenuBuilder& MenuBuilder) { const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin(); if (!Sequencer) { return; } UMovieSceneSequence* const Sequence = Sequencer->GetFocusedMovieSceneSequence(); if (!Sequence) { return; } const FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences(); if (!BindingReferences) { return; } TArray<FGuid> ObjectBindings; Sequencer->GetSelectedObjects(ObjectBindings); if (ObjectBindings.IsEmpty()) { return; } TArray<FSequencerChangeBindingInfo> Bindings; for (FGuid ObjectGuid : ObjectBindings) { int32 BindingIndex = 0; for (const FMovieSceneBindingReference& Reference : BindingReferences->GetReferences(ObjectGuid)) { Bindings.Add({ Reference.ID, BindingIndex++ }); } } GEditor->GetEditorSubsystem<ULevelSequenceEditorSubsystem>()->AddChangeBindingTypeMenu(MenuBuilder, Sequencer.ToSharedRef(), Bindings, true, TFunction<void()>()); }))
451   Вызывает MenuBuilder.EndSection()
454 Вызывает MenuBuilder.BeginSection("Import/Export", LOCTEXT("ImportExportMenuSectionName", "Import/Export"))
456 Вызывает MenuBuilder.AddMenuEntry(FLevelSequenceEditorCommands::Get().BakeTransform)
458 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ImportFBX", "Import..."), LOCTEXT("ImportFBXTooltip", "Import FBX animation to this object"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this] { const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin(); if (!Sequencer.IsValid()) { return; } FLevelSequenceFBXInterop Interop(Sequencer.ToSharedRef()); Interop.ImportFBXOntoSelectedNodes(); }) ))
475 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ExportFBX", "Export..."), LOCTEXT("ExportFBXTooltip", "Export FBX animation from this object"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this] { const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin(); if (!Sequencer.IsValid()) { return; } FLevelSequenceFBXInterop Interop(Sequencer.ToSharedRef()); Interop.ExportFBX(); }) ))
492 Вызывает MenuBuilder.EndSection()
```

<a id="sym-507789"></a>

## UE::Sequencer::FLevelSequenceCustomization::ExtendObjectBindingContextMenu::__anon446c46410702

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.cpp, строка 303 · function

```
UE::Sequencer::FLevelSequenceCustomization::ExtendObjectBindingContextMenu::__anon446c46410702(const FMovieSceneBindingReference& Reference)
```

Лямбда AST · строки 303–303

```
303 Захват лямбды — []
303 Возвращает Reference.CustomBinding
```

<a id="sym-507790"></a>

## UE::Sequencer::FLevelSequenceCustomization::ExtendObjectBindingContextMenu::__anon446c46410802

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.cpp, строка 311 · function

```
UE::Sequencer::FLevelSequenceCustomization::ExtendObjectBindingContextMenu::__anon446c46410802(const FMovieSceneBindingReference& BindingReference)
```

Лямбда AST · строки 311–313

```
311 Захват лямбды — [&BindingIndex, Sequencer]
312 Возвращает FSequencerUtilities::CanConvertToPossessable(Sequencer.ToSharedRef(), BindingReference.ID, BindingIndex++)
```

<a id="sym-507791"></a>

## UE::Sequencer::FLevelSequenceCustomization::ExtendObjectBindingContextMenu::__anon446c46410902

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.cpp, строка 324 · function

```
UE::Sequencer::FLevelSequenceCustomization::ExtendObjectBindingContextMenu::__anon446c46410902(const FMovieSceneBindingReference& BindingReference)
```

Лямбда AST · строки 324–326

```
323 Захват лямбды — [&BindingIndex, &CustomBindingType, Sequencer]
325 Возвращает FSequencerUtilities::CanConvertToCustomBinding(Sequencer.ToSharedRef(), BindingReference.ID, CustomBindingType, BindingIndex++)
```

<a id="sym-507792"></a>

## UE::Sequencer::FLevelSequenceCustomization::ExtendObjectBindingContextMenu::__anon446c46410a02

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.cpp, строка 375 · function

```
UE::Sequencer::FLevelSequenceCustomization::ExtendObjectBindingContextMenu::__anon446c46410a02(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 375–396

```
374 Захват лямбды — [this]
376 Объявляет — const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
377 Если (!Sequencer.IsValid())
379   Завершает вызов без значения
382 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
384 Объявляет — TArray<FSequencerChangeBindingInfo> Bindings;
385 Объявляет — const FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences();
386 Перебор — for (TViewModelPtr<IObjectBindingExtension> ObjectBindingNode : Sequencer->GetViewModel()->GetSelection()->Outliner.Filter<IObjectBindingExtension>())
388   Объявляет — int32 BindingIndex = 0;
389   Перебор — for (const FMovieSceneBindingReference& Reference : BindingReferences->GetReferences(ObjectBindingNode->GetObjectGuid()))
391     Вызывает Bindings.Add({ Reference.ID, BindingIndex++ })
395 Вызывает FSequencerUtilities::AddChangeClassMenu(MenuBuilder, Sequencer.ToSharedRef(), Bindings, TFunction<void()>())
```

<a id="sym-507793"></a>

## UE::Sequencer::FLevelSequenceCustomization::ExtendObjectBindingContextMenu::__anon446c46410b02

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.cpp, строка 412 · function

```
UE::Sequencer::FLevelSequenceCustomization::ExtendObjectBindingContextMenu::__anon446c46410b02(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 412–449

```
411 Захват лямбды — [this]
413 Объявляет — const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
414 Если (!Sequencer)
416   Завершает вызов без значения
419 Объявляет — UMovieSceneSequence* const Sequence = Sequencer->GetFocusedMovieSceneSequence();
420 Если (!Sequence)
422   Завершает вызов без значения
425 Объявляет — const FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences();
426 Если (!BindingReferences)
428   Завершает вызов без значения
431 Объявляет — TArray<FGuid> ObjectBindings;
432 Вызывает Sequencer->GetSelectedObjects(ObjectBindings)
433 Если (ObjectBindings.IsEmpty())
435   Завершает вызов без значения
438 Объявляет — TArray<FSequencerChangeBindingInfo> Bindings;
439 Перебор — for (FGuid ObjectGuid : ObjectBindings)
441   Объявляет — int32 BindingIndex = 0;
442   Перебор — for (const FMovieSceneBindingReference& Reference : BindingReferences->GetReferences(ObjectGuid))
444     Вызывает Bindings.Add({ Reference.ID, BindingIndex++ })
448 Вызывает GEditor->GetEditorSubsystem<ULevelSequenceEditorSubsystem>()->AddChangeBindingTypeMenu(MenuBuilder, Sequencer.ToSharedRef(), Bindings, true, TFunction<void()>())
```

<a id="sym-507794"></a>

## UE::Sequencer::FLevelSequenceCustomization::ExtendObjectBindingContextMenu::__anon446c46410c02

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.cpp, строка 463 · function

```
UE::Sequencer::FLevelSequenceCustomization::ExtendObjectBindingContextMenu::__anon446c46410c02
```

Лямбда AST · строки 463–472

```
463 Захват лямбды — [this]
464 Объявляет — const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
465 Если (!Sequencer.IsValid())
467   Завершает вызов без значения
470 Объявляет — FLevelSequenceFBXInterop Interop(Sequencer.ToSharedRef());
471 Вызывает Interop.ImportFBXOntoSelectedNodes()
```

<a id="sym-507795"></a>

## UE::Sequencer::FLevelSequenceCustomization::ExtendObjectBindingContextMenu::__anon446c46410d02

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.cpp, строка 480 · function

```
UE::Sequencer::FLevelSequenceCustomization::ExtendObjectBindingContextMenu::__anon446c46410d02
```

Лямбда AST · строки 480–489

```
480 Захват лямбды — [this]
481 Объявляет — const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
482 Если (!Sequencer.IsValid())
484   Завершает вызов без значения
487 Объявляет — FLevelSequenceFBXInterop Interop(Sequencer.ToSharedRef());
488 Вызывает Interop.ExportFBX()
```

<a id="sym-507796"></a>

## UE::Sequencer::FLevelSequenceCustomization::AddAssignActorSubMenu

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.cpp, строка 495 · function

```
void UE::Sequencer::FLevelSequenceCustomization::AddAssignActorSubMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 495–508

```
497 Вызывает MenuBuilder.AddMenuEntry(FLevelSequenceEditorCommands::Get().AddActorsToBinding)
498 Вызывает MenuBuilder.AddMenuEntry(FLevelSequenceEditorCommands::Get().ReplaceBindingWithActors)
499 Вызывает MenuBuilder.AddMenuEntry(FLevelSequenceEditorCommands::Get().RemoveActorsFromBinding)
500 Вызывает MenuBuilder.AddMenuEntry(FLevelSequenceEditorCommands::Get().RemoveAllBindings)
501 Вызывает MenuBuilder.AddMenuEntry(FLevelSequenceEditorCommands::Get().RemoveInvalidBindings)
504 Объявляет — TSharedRef<SWidget> ActorPickerWidget = BuildActorPicker();
506 Вызывает MenuBuilder.AddMenuSeparator()
507 Вызывает MenuBuilder.AddWidget(ActorPickerWidget, FText::GetEmpty(), true)
```

<a id="sym-507797"></a>

## UE::Sequencer::FLevelSequenceCustomization::AddBindingPropertiesSubMenu

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.cpp, строка 510 · function

```
void UE::Sequencer::FLevelSequenceCustomization::AddBindingPropertiesSubMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 510–521

```
512 Если (TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
514   Если (ULevelSequenceEditorSubsystem* SubSystem = GEditor->GetEditorSubsystem<ULevelSequenceEditorSubsystem>())
516     Объявляет — TSharedRef<SWidget> DetailsView = SubSystem->BuildBindingPropertiesDetailsWidget(Sequencer.ToSharedRef());
517     Вызывает MenuBuilder.AddMenuSeparator()
518     Вызывает MenuBuilder.AddWidget(DetailsView, FText::GetEmpty(), true)
```

<a id="sym-507798"></a>

## UE::Sequencer::FLevelSequenceCustomization::BuildActorPicker

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.cpp, строка 523 · function

```
TSharedRef<SWidget> UE::Sequencer::FLevelSequenceCustomization::BuildActorPicker()
```

AST · строки 523–585

```
525 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
526 Если (!Sequencer)
528   Возвращает SNullWidget::NullWidget
531 Объявляет — TArray<FGuid> ObjectBindings;
532 Вызывает Sequencer->GetSelectedObjects(ObjectBindings)
533 Если (ObjectBindings.IsEmpty())
535   Возвращает SNullWidget::NullWidget
537 Объявляет — const FGuid SelectedObjectBinding = ObjectBindings[0];
540 Объявляет — TSet<const AActor*> AlreadyBoundActors;
541 Перебор — for (TWeakObjectPtr<> Ptr : Sequencer->FindObjectsInCurrentSequence(SelectedObjectBinding))
543   Если (const AActor* Actor = Cast<AActor>(Ptr.Get()))
545     Вызывает AlreadyBoundActors.Add(Actor)
549 Объявляет — auto IsActorValidForAssignment = [AlreadyBoundActors](const AActor* InActor) { return !AlreadyBoundActors.Contains(InActor); };
554 Объявляет — FSceneOutlinerInitializationOptions InitOptions;
555 Записывает в InitOptions.bShowHeaderRow значение false
556 Записывает в InitOptions.bShowSearchBox значение true
557 Записывает в InitOptions.bShowCreateNewFolder значение false
558 Записывает в InitOptions.bFocusSearchBoxWhenOpened значение true
561 Вызывает InitOptions.ColumnMap.Add(FSceneOutlinerBuiltInColumnTypes::Label(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 0))
564 Вызывает InitOptions.Filters->AddFilterPredicate<FActorTreeItem>(FActorTreeItem::FFilterPredicate::CreateLambda(IsActorValidForAssignment))
566 Объявляет — const float WidthOverride = Sequencer->GetSequencerSettings() ? Sequencer->GetSequencerSettings()->GetAssetBrowserWidth() : 500.0f;
567 Объявляет — const float HeightOverride = Sequencer->GetSequencerSettings() ? Sequencer->GetSequencerSettings()->GetAssetBrowserHeight() : 400.0f;
569 Объявляет — FSceneOutlinerModule& SceneOutlinerModule = FModuleManager::LoadModuleChecked<FSceneOutlinerModule>("SceneOutliner");
571 Возвращает SNew(SBox) .WidthOverride(WidthOverride) .HeightOverride(HeightOverride) [ SceneOutlinerModule.CreateActorPicker( InitOptions, FOnActorPicked::CreateLambda([Sequencer, SelectedObjectBinding](AActor* Actor) { // Create a new binding for this actor FSlateApplication::Get().DismissAllMenus(); FSequencerUtilities::AssignActor(Sequencer.ToSharedRef(), Actor, SelectedObjectBinding); }) ) ]
```

<a id="sym-507799"></a>

## UE::Sequencer::FLevelSequenceCustomization::BuildActorPicker::__anon446c46410e02

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.cpp, строка 550 · function

```
UE::Sequencer::FLevelSequenceCustomization::BuildActorPicker::__anon446c46410e02(const AActor* InActor)
```

Лямбда AST · строки 550–552

```
549 Захват лямбды — [AlreadyBoundActors]
551 Возвращает !AlreadyBoundActors.Contains(InActor)
```

<a id="sym-507800"></a>

## UE::Sequencer::FLevelSequenceCustomization::BuildActorPicker::__anon446c46410f02

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.cpp, строка 578 · function

```
UE::Sequencer::FLevelSequenceCustomization::BuildActorPicker::__anon446c46410f02(AActor* Actor)
```

Лямбда AST · строки 578–582

```
577 Захват лямбды — [Sequencer, SelectedObjectBinding]
580 Вызывает FSlateApplication::Get().DismissAllMenus()
581 Вызывает FSequencerUtilities::AssignActor(Sequencer.ToSharedRef(), Actor, SelectedObjectBinding)
```

<a id="sym-507801"></a>

## UE::Sequencer::FLevelSequenceCustomization::AddActorsToBinding

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.cpp, строка 587 · function

```
void UE::Sequencer::FLevelSequenceCustomization::AddActorsToBinding()
```

AST · строки 587–596

```
589 Объявляет — TArray<AActor*> SelectedActors = GetSelectedActors();
590 Объявляет — const FMovieSceneBindingProxy BindingProxy = GetSelectedBindingProxy();
592 Если (WeakSequencer.IsValid() && BindingProxy.BindingID.IsValid())
594   Вызывает FSequencerUtilities::AddActorsToBinding(WeakSequencer.Pin().ToSharedRef(), SelectedActors, BindingProxy)
```

<a id="sym-507802"></a>

## UE::Sequencer::FLevelSequenceCustomization::ReplaceBindingWithActors

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.cpp, строка 598 · function

```
void UE::Sequencer::FLevelSequenceCustomization::ReplaceBindingWithActors()
```

AST · строки 598–607

```
600 Объявляет — TArray<AActor*> SelectedActors = GetSelectedActors();
601 Объявляет — const FMovieSceneBindingProxy BindingProxy = GetSelectedBindingProxy();
603 Если (WeakSequencer.IsValid() && BindingProxy.BindingID.IsValid())
605   Вызывает FSequencerUtilities::ReplaceBindingWithActors(WeakSequencer.Pin().ToSharedRef(), SelectedActors, BindingProxy)
```

<a id="sym-507803"></a>

## UE::Sequencer::FLevelSequenceCustomization::RemoveActorsFromBinding

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.cpp, строка 609 · function

```
void UE::Sequencer::FLevelSequenceCustomization::RemoveActorsFromBinding()
```

AST · строки 609–618

```
611 Объявляет — TArray<AActor*> SelectedActors = GetSelectedActors();
612 Объявляет — const FMovieSceneBindingProxy BindingProxy = GetSelectedBindingProxy();
614 Если (WeakSequencer.IsValid() && BindingProxy.BindingID.IsValid())
616   Вызывает FSequencerUtilities::RemoveActorsFromBinding(WeakSequencer.Pin().ToSharedRef(), SelectedActors, BindingProxy)
```

<a id="sym-507804"></a>

## UE::Sequencer::FLevelSequenceCustomization::RemoveAllBindings

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.cpp, строка 620 · function

```
void UE::Sequencer::FLevelSequenceCustomization::RemoveAllBindings()
```

AST · строки 620–627

```
622 Объявляет — const FMovieSceneBindingProxy BindingProxy = GetSelectedBindingProxy();
623 Если (WeakSequencer.IsValid() && BindingProxy.BindingID.IsValid())
625   Вызывает FSequencerUtilities::RemoveAllBindings(WeakSequencer.Pin().ToSharedRef(), BindingProxy)
```

<a id="sym-507805"></a>

## UE::Sequencer::FLevelSequenceCustomization::RemoveInvalidBindings

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.cpp, строка 629 · function

```
void UE::Sequencer::FLevelSequenceCustomization::RemoveInvalidBindings()
```

AST · строки 629–636

```
631 Объявляет — const FMovieSceneBindingProxy BindingProxy = GetSelectedBindingProxy();
632 Если (WeakSequencer.IsValid() && BindingProxy.BindingID.IsValid())
634   Вызывает FSequencerUtilities::RemoveInvalidBindings(WeakSequencer.Pin().ToSharedRef(), BindingProxy)
```

<a id="sym-507806"></a>

## UE::Sequencer::FLevelSequenceCustomization::GetSelectedBindingProxy

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.cpp, строка 638 · function

```
FMovieSceneBindingProxy UE::Sequencer::FLevelSequenceCustomization::GetSelectedBindingProxy()
```

AST · строки 638–651

```
640 Если (TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
642   Объявляет — TArray<FGuid> ObjectBindings;
643   Вызывает Sequencer->GetSelectedObjects(ObjectBindings)
644   Если (!ObjectBindings.IsEmpty())
646     Возвращает FMovieSceneBindingProxy(ObjectBindings[0], Sequencer->GetFocusedMovieSceneSequence())
650 Возвращает FMovieSceneBindingProxy()
```

<a id="sym-507807"></a>

## UE::Sequencer::FLevelSequenceCustomization::GetSelectedActors

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.cpp, строка 653 · function

```
TArray<AActor * > UE::Sequencer::FLevelSequenceCustomization::GetSelectedActors()
```

AST · строки 653–661

```
655 Объявляет — TArray<AActor*> SelectedActors;
656 Если (USelection* ActorSelection = GEditor->GetSelectedActors())
658   Вызывает ActorSelection->GetSelectedObjects<AActor>(SelectedActors)
660 Возвращает SelectedActors
```

<a id="sym-507808"></a>

## UE::Sequencer::FLevelSequenceCustomization::AreAnyActorsSelected

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.cpp, строка 663 · function

```
bool UE::Sequencer::FLevelSequenceCustomization::AreAnyActorsSelected()
```

AST · строки 663–667

```
665 Объявляет — TArray<AActor*> SelectedActors = GetSelectedActors();
666 Возвращает !SelectedActors.IsEmpty()
```

<a id="sym-507809"></a>

## UE::Sequencer::FLevelSequenceCustomization::IsSelectedBindingRootPossessable

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.cpp, строка 669 · function

```
bool UE::Sequencer::FLevelSequenceCustomization::IsSelectedBindingRootPossessable()
```

AST · строки 669–685

```
671 Объявляет — const FMovieSceneBindingProxy BindingProxy = GetSelectedBindingProxy();
672 Объявляет — UMovieScene* MovieScene = BindingProxy.GetMovieScene();
674 Если (BindingProxy.BindingID.IsValid() && MovieScene)
676   Если (FMovieScenePossessable* Possessable = MovieScene->FindPossessable(BindingProxy.BindingID))
678     Если (!Possessable->GetParent().IsValid() && !Possessable->GetSpawnableObjectBindingID().IsValid())
680       Возвращает true
684 Возвращает false
```

<a id="sym-507810"></a>

## UE::Sequencer::FLevelSequenceCustomization::CreateObjectBindingSidebarMenuExtender

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.cpp, строка 687 · function

```
TSharedPtr<FExtender> UE::Sequencer::FLevelSequenceCustomization::CreateObjectBindingSidebarMenuExtender(FViewModelPtr InViewModel)
```

AST · строки 687–697

```
689 Объявляет — TSharedRef<FExtender> Extender = MakeShared<FExtender>();
691 Объявляет — TSharedPtr<FObjectBindingModel> ObjectBindingModel = InViewModel->CastThisShared<FObjectBindingModel>();
693 Вызывает Extender->AddMenuExtension(TEXT("ObjectBindingActions"), EExtensionHook::Before, nullptr, FMenuExtensionDelegate::CreateRaw(this, &FLevelSequenceCustomization::ExtendObjectBindingSidebarMenu, ObjectBindingModel))
696 Возвращает Extender.ToSharedPtr()
```

<a id="sym-507811"></a>

## UE::Sequencer::FLevelSequenceCustomization::ExtendObjectBindingSidebarMenu

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.cpp, строка 699 · function

```
void UE::Sequencer::FLevelSequenceCustomization::ExtendObjectBindingSidebarMenu(FMenuBuilder & MenuBuilder,TSharedPtr<FObjectBindingModel> ObjectBindingModel)
```

AST · строки 699–726

```
701 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
702 Если (!Sequencer)
704   Завершает вызов без значения
707 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
708 Если (!Sequence)
710   Завершает вызов без значения
713 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
715 Объявляет — FGuid ObjectBindingID = ObjectBindingModel->GetObjectGuid();
717 Если (!MovieScene || !ObjectBindingID.IsValid())
719   Завершает вызов без значения
722 Если (FMovieScenePossessable* Possessable = MovieScene->FindPossessable(ObjectBindingID))
724   Вызывает AddBindingPropertiesSubMenu(MenuBuilder)
```

<a id="sym-507812"></a>

## UE::Sequencer::FLevelSequenceCustomization::AddCustomization

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.h, строка 21 · prototype

```
void UE::Sequencer::FLevelSequenceCustomization::AddCustomization(TUniquePtr<ISequencerCustomization> NewCustomization)
```

[Разбор связанной реализации](symbols-0508.md#sym-507769)

<a id="sym-507813"></a>

## UE::Sequencer::FLevelSequenceCustomization::RegisterSequencerCustomization

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.h, строка 26 · prototype

```
void UE::Sequencer::FLevelSequenceCustomization::RegisterSequencerCustomization(FSequencerCustomizationBuilder & Builder)
```

[Разбор связанной реализации](symbols-0508.md#sym-507770)

Комментарий исходника

```
~ ISequencerCustomization interface
```

<a id="sym-507814"></a>

## UE::Sequencer::FLevelSequenceCustomization::UnregisterSequencerCustomization

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.h, строка 27 · prototype

```
void UE::Sequencer::FLevelSequenceCustomization::UnregisterSequencerCustomization()
```

[Разбор связанной реализации](symbols-0508.md#sym-507771)

<a id="sym-507815"></a>

## UE::Sequencer::FLevelSequenceCustomization::BindCommands

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.h, строка 32 · prototype

```
void UE::Sequencer::FLevelSequenceCustomization::BindCommands()
```

[Разбор связанной реализации](symbols-0508.md#sym-507772)

Комментарий исходника

```
Map the UI commands used by the extensions in this customization
```

<a id="sym-507816"></a>

## UE::Sequencer::FLevelSequenceCustomization::CreateActionsMenuExtender

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.h, строка 35 · prototype

```
TSharedPtr<FExtender> UE::Sequencer::FLevelSequenceCustomization::CreateActionsMenuExtender()
```

[Разбор связанной реализации](symbols-0508.md#sym-507775)

Комментарий исходника

```
Create the menu extenders that will be added to the registered customization builder
```

<a id="sym-507817"></a>

## UE::Sequencer::FLevelSequenceCustomization::CreateObjectBindingContextMenuExtender

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.h, строка 36 · prototype

```
TSharedPtr<FExtender> UE::Sequencer::FLevelSequenceCustomization::CreateObjectBindingContextMenuExtender(FViewModelPtr InViewModel)
```

[Разбор связанной реализации](symbols-0508.md#sym-507787)

<a id="sym-507818"></a>

## UE::Sequencer::FLevelSequenceCustomization::CreateObjectBindingSidebarMenuExtender

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.h, строка 37 · prototype

```
TSharedPtr<FExtender> UE::Sequencer::FLevelSequenceCustomization::CreateObjectBindingSidebarMenuExtender(FViewModelPtr InViewModel)
```

[Разбор связанной реализации](symbols-0508.md#sym-507810)

<a id="sym-507819"></a>

## UE::Sequencer::FLevelSequenceCustomization::ImportFBX

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.h, строка 40 · prototype

```
void UE::Sequencer::FLevelSequenceCustomization::ImportFBX()
```

[Разбор связанной реализации](symbols-0508.md#sym-507779)

Комментарий исходника

```
Action Menu Extensions
```

<a id="sym-507820"></a>

## UE::Sequencer::FLevelSequenceCustomization::ExportFBX

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.h, строка 41 · prototype

```
void UE::Sequencer::FLevelSequenceCustomization::ExportFBX()
```

[Разбор связанной реализации](symbols-0508.md#sym-507780)

<a id="sym-507821"></a>

## UE::Sequencer::FLevelSequenceCustomization::SnapSectionsToTimelineUsingSourceTimecode

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.h, строка 42 · prototype

```
void UE::Sequencer::FLevelSequenceCustomization::SnapSectionsToTimelineUsingSourceTimecode()
```

[Разбор связанной реализации](symbols-0508.md#sym-507781)

<a id="sym-507822"></a>

## UE::Sequencer::FLevelSequenceCustomization::SyncSectionsUsingSourceTimecode

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.h, строка 43 · prototype

```
void UE::Sequencer::FLevelSequenceCustomization::SyncSectionsUsingSourceTimecode()
```

[Разбор связанной реализации](symbols-0508.md#sym-507782)

<a id="sym-507823"></a>

## UE::Sequencer::FLevelSequenceCustomization::FixActorReferences

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.h, строка 44 · prototype

```
void UE::Sequencer::FLevelSequenceCustomization::FixActorReferences()
```

[Разбор связанной реализации](symbols-0508.md#sym-507784)

<a id="sym-507824"></a>

## UE::Sequencer::FLevelSequenceCustomization::BakeTransform

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.h, строка 45 · prototype

```
void UE::Sequencer::FLevelSequenceCustomization::BakeTransform()
```

[Разбор связанной реализации](symbols-0508.md#sym-507785)

<a id="sym-507825"></a>

## UE::Sequencer::FLevelSequenceCustomization::DoesMovieSceneHaveEnoughSectionsSelected

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.h, строка 47 · prototype

```
bool UE::Sequencer::FLevelSequenceCustomization::DoesMovieSceneHaveEnoughSectionsSelected(int32 MinSectionCount)
```

[Разбор связанной реализации](symbols-0508.md#sym-507783)

<a id="sym-507826"></a>

## UE::Sequencer::FLevelSequenceCustomization::ExtendObjectBindingContextMenu

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.h, строка 50 · prototype

```
void UE::Sequencer::FLevelSequenceCustomization::ExtendObjectBindingContextMenu(FMenuBuilder & MenuBuilder,TSharedPtr<FObjectBindingModel> ObjectBindingModel)
```

[Разбор связанной реализации](symbols-0508.md#sym-507788)

Комментарий исходника

```
Object Binding Context Menu Extensions
```

<a id="sym-507827"></a>

## UE::Sequencer::FLevelSequenceCustomization::AddAssignActorSubMenu

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.h, строка 51 · prototype

```
void UE::Sequencer::FLevelSequenceCustomization::AddAssignActorSubMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0508.md#sym-507796)

<a id="sym-507828"></a>

## UE::Sequencer::FLevelSequenceCustomization::AddBindingPropertiesSubMenu

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.h, строка 52 · prototype

```
void UE::Sequencer::FLevelSequenceCustomization::AddBindingPropertiesSubMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0508.md#sym-507797)

<a id="sym-507829"></a>

## UE::Sequencer::FLevelSequenceCustomization::BuildActorPicker

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.h, строка 53 · prototype

```
TSharedRef<SWidget> UE::Sequencer::FLevelSequenceCustomization::BuildActorPicker()
```

[Разбор связанной реализации](symbols-0508.md#sym-507798)

<a id="sym-507830"></a>

## UE::Sequencer::FLevelSequenceCustomization::AddActorsToBinding

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.h, строка 55 · prototype

```
void UE::Sequencer::FLevelSequenceCustomization::AddActorsToBinding()
```

[Разбор связанной реализации](symbols-0508.md#sym-507801)

<a id="sym-507831"></a>

## UE::Sequencer::FLevelSequenceCustomization::ReplaceBindingWithActors

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.h, строка 56 · prototype

```
void UE::Sequencer::FLevelSequenceCustomization::ReplaceBindingWithActors()
```

[Разбор связанной реализации](symbols-0508.md#sym-507802)

<a id="sym-507832"></a>

## UE::Sequencer::FLevelSequenceCustomization::RemoveActorsFromBinding

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.h, строка 57 · prototype

```
void UE::Sequencer::FLevelSequenceCustomization::RemoveActorsFromBinding()
```

[Разбор связанной реализации](symbols-0508.md#sym-507803)

<a id="sym-507833"></a>

## UE::Sequencer::FLevelSequenceCustomization::RemoveAllBindings

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.h, строка 58 · prototype

```
void UE::Sequencer::FLevelSequenceCustomization::RemoveAllBindings()
```

[Разбор связанной реализации](symbols-0508.md#sym-507804)

<a id="sym-507834"></a>

## UE::Sequencer::FLevelSequenceCustomization::RemoveInvalidBindings

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.h, строка 59 · prototype

```
void UE::Sequencer::FLevelSequenceCustomization::RemoveInvalidBindings()
```

[Разбор связанной реализации](symbols-0508.md#sym-507805)

<a id="sym-507835"></a>

## UE::Sequencer::FLevelSequenceCustomization::GetSelectedBindingProxy

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.h, строка 61 · prototype

```
FMovieSceneBindingProxy UE::Sequencer::FLevelSequenceCustomization::GetSelectedBindingProxy()
```

[Разбор связанной реализации](symbols-0508.md#sym-507806)

<a id="sym-507836"></a>

## UE::Sequencer::FLevelSequenceCustomization::GetSelectedActors

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.h, строка 62 · prototype

```
TArray<AActor * > UE::Sequencer::FLevelSequenceCustomization::GetSelectedActors()
```

[Разбор связанной реализации](symbols-0508.md#sym-507807)

<a id="sym-507837"></a>

## UE::Sequencer::FLevelSequenceCustomization::AreAnyActorsSelected

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.h, строка 64 · prototype

```
bool UE::Sequencer::FLevelSequenceCustomization::AreAnyActorsSelected()
```

[Разбор связанной реализации](symbols-0508.md#sym-507808)

<a id="sym-507838"></a>

## UE::Sequencer::FLevelSequenceCustomization::IsSelectedBindingRootPossessable

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.h, строка 65 · prototype

```
bool UE::Sequencer::FLevelSequenceCustomization::IsSelectedBindingRootPossessable()
```

[Разбор связанной реализации](symbols-0508.md#sym-507809)

<a id="sym-507839"></a>

## UE::Sequencer::FLevelSequenceCustomization::ExtendObjectBindingSidebarMenu

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceCustomization.h, строка 68 · prototype

```
void UE::Sequencer::FLevelSequenceCustomization::ExtendObjectBindingSidebarMenu(FMenuBuilder & MenuBuilder,TSharedPtr<FObjectBindingModel> ObjectBindingModel)
```

[Разбор связанной реализации](symbols-0508.md#sym-507811)

Комментарий исходника

```
Object Binding Sidebar Menu Extensions
```

<a id="sym-507840"></a>

## FLevelSequenceEditorActorBinding::FLevelSequenceEditorActorBinding

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorActorBinding.cpp, строка 22 · function

```
FLevelSequenceEditorActorBinding::FLevelSequenceEditorActorBinding(TSharedRef<ISequencer> InSequencer)
```

AST · строки 22–25

```
23 Инициализирует — : Sequencer(InSequencer)
24 Пустое тело функции.
```

<a id="sym-507841"></a>

## FLevelSequenceEditorActorBinding::GetDisplayName

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorActorBinding.cpp, строка 27 · function

```
FText FLevelSequenceEditorActorBinding::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "ActorTrackEditor_DisplayName", "Actor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает LOCTEXT("ActorTrackEditor_DisplayName", "Actor")
```

<a id="sym-507842"></a>

## FLevelSequenceEditorActorBinding::BuildSequencerAddMenu

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorActorBinding.cpp, строка 32 · function

```
void FLevelSequenceEditorActorBinding::BuildSequencerAddMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 32–41

```
34 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("AddActor_Label", "Add Actor Track"), LOCTEXT("AddActor_ToolTip", "Allow sequencer to possess an actor that already exists in the current level"), FNewMenuDelegate::CreateRaw(this, &FLevelSequenceEditorActorBinding::AddPossessActorMenuExtensions), false /*bInOpenSubMenuOnClick*/, FSlateIcon("LevelSequenceEditorStyle", "LevelSequenceEditor.PossessNewActor") )
```

<a id="sym-507843"></a>

## FLevelSequenceEditorActorBinding::SupportsSequence

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorActorBinding.cpp, строка 43 · function

```
bool FLevelSequenceEditorActorBinding::SupportsSequence(UMovieSceneSequence * InSequence) const
```

AST · строки 43–46

```
45 Возвращает InSequence->GetClass()->IsChildOf(ULevelSequence::StaticClass())
```

<a id="sym-507844"></a>

## FLevelSequenceEditorActorBinding::AddPossessActorMenuExtensions

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorActorBinding.cpp, строка 48 · function

```
void FLevelSequenceEditorActorBinding::AddPossessActorMenuExtensions(FMenuBuilder & MenuBuilder)
```

AST · строки 48–167

```
56 Объявляет — TSet<UObject*> ExistingPossessedObjects;
57 Объявляет — UMovieSceneSequence* MovieSceneSequence = nullptr;
58 Объявляет — TSharedPtr<ISequencer> SequencerPtr = Sequencer.Pin();
59 Если (SequencerPtr.IsValid())
61   Записывает в MovieSceneSequence значение SequencerPtr->GetFocusedMovieSceneSequence()
62   Объявляет — UMovieScene* MovieScene = MovieSceneSequence->GetMovieScene();
63   Если (MovieScene)
65     Цикл — for (int32 Index = 0; Index < MovieScene->GetPossessableCount(); Index++)
68       Объявляет — FMovieScenePossessable& Possessable = MovieScene->GetPossessable(Index);
69       Если (!Possessable.GetParent().IsValid())
72         Объявляет — TArray<UObject*, TInlineAllocator<1>> OutObjects;
73         Вызывает MovieSceneSequence->LocateBoundObjects(Possessable.GetGuid(), UE::UniversalObjectLocator::FResolveParams(SequencerPtr->GetPlaybackContext()), SequencerPtr->FindSharedPlaybackState(), OutObjects)
74         Вызывает ExistingPossessedObjects.Append(OutObjects)
80 Объявляет — auto IsActorValidForPossession = [=](const AActor* InActor, TSet<UObject*> InPossessedObjectSet) { return !InPossessedObjectSet.Contains((UObject*)InActor); };
86 Объявляет — TArray<AActor*> ActorsValidForPossession;
87 Вызывает GEditor->GetSelectedActors()->GetSelectedObjects(ActorsValidForPossession)
88 Вызывает ActorsValidForPossession.RemoveAll([&](AActor* In){ return !IsActorValidForPossession(In, ExistingPossessedObjects); })
90 Объявляет — FText SelectedLabel;
91 Объявляет — FSlateIcon ActorIcon = FSlateIconFinder::FindIconForClass(AActor::StaticClass());
92 Если (ActorsValidForPossession.Num() == 1)
94   Записывает в SelectedLabel значение FText::Format(LOCTEXT("AddSpecificActor", "Add '{0}'"), FText::FromString(ActorsValidForPossession[0]->GetActorLabel()))
95   Записывает в ActorIcon значение FSlateIconFinder::FindIconForClass(ActorsValidForPossession[0]->GetClass())
97 Иначе
97   Если (ActorsValidForPossession.Num() > 1)
99     Записывает в SelectedLabel значение FText::Format(LOCTEXT("AddCurrentActorSelection", "Add Current Selection ({0} actors)"), FText::AsNumber(ActorsValidForPossession.Num()))
102 Если (!SelectedLabel.IsEmpty())
105   Вызывает MenuBuilder.AddMenuEntry(SelectedLabel, FText(), ActorIcon, FExecuteAction::CreateLambda([this, ActorsValidForPossession]{ FSlateApplication::Get().DismissAllMenus(); AddActorsToSequencer(ActorsValidForPossession.GetData(), ActorsValidForPossession.Num()); }))
112 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("EmptyBinding", "New Empty Binding"), LOCTEXT("EmptyBindingTooltip", "Add a new empty binding to Sequencer which can be connected to an object or actor afterwards in the Binding Properties"), FSlateIcon(), // TODO: empty icon? FExecuteAction::CreateLambda([this] { FSlateApplication::Get().DismissAllMenus(); Sequencer.Pin()->AddEmptyBinding(); }))
120 Вызывает MenuBuilder.BeginSection("ChooseActorSection", LOCTEXT("ChooseActor", "Choose Actor:"))
123 Объявляет — FSceneOutlinerInitializationOptions InitOptions;
126 Записывает в InitOptions.bShowHeaderRow значение false
127 Записывает в InitOptions.bShowSearchBox значение true
128 Записывает в InitOptions.bShowCreateNewFolder значение false
129 Записывает в InitOptions.bFocusSearchBoxWhenOpened значение true
132 Записывает в InitOptions.bShowTransient значение MovieSceneSequence && MovieSceneSequence->GetOutermost() == GetTransientPackage()
135 Вызывает InitOptions.ColumnMap.Add(FSceneOutlinerBuiltInColumnTypes::Label(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 0))
138 Вызывает InitOptions.Filters->AddFilterPredicate<FActorTreeItem>(FActorTreeItem::FFilterPredicate::CreateLambda(IsActorValidForPossession, ExistingPossessedObjects))
141 Объявляет — const bool bHideLevelInstanceHierarchy = !FEditorPathHelper::IsEnabled();
143 Объявляет — const float WidthOverride = SequencerPtr.IsValid() ? SequencerPtr->GetSequencerSettings()->GetAssetBrowserWidth() : 500.f;
144 Объявляет — const float HeightOverride = SequencerPtr.IsValid() ? SequencerPtr->GetSequencerSettings()->GetAssetBrowserHeight() : 400.f;
147 Объявляет — FSceneOutlinerModule& SceneOutlinerModule = FModuleManager::LoadModuleChecked<FSceneOutlinerModule>("SceneOutliner");
148 Объявляет — TSharedRef< SWidget > MiniSceneOutliner = SNew(SBox) .WidthOverride(WidthOverride) .HeightOverride(HeightOverride) [ SceneOutlinerModule.CreateActorPicker( InitOptions, FOnActorPicked::CreateLambda([this](AActor* Actor){ // Create a new binding for this actor FSlateApplication::Get().DismissAllMenus(); AddActorsToSequencer(&Actor, 1); }), nullptr, bHideLevelInstanceHierarchy ) ];
165 Вызывает MenuBuilder.AddWidget(MiniSceneOutliner, FText::GetEmpty(), true)
166 Вызывает MenuBuilder.EndSection()
```

<a id="sym-507845"></a>

## FLevelSequenceEditorActorBinding::AddPossessActorMenuExtensions::__anon9c59ae030102

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorActorBinding.cpp, строка 81 · function

```
FLevelSequenceEditorActorBinding::AddPossessActorMenuExtensions::__anon9c59ae030102(const AActor* InActor, TSet<UObject*> InPossessedObjectSet)
```

Лямбда AST · строки 81–83

```
80 Захват лямбды — [=]
82 Возвращает !InPossessedObjectSet.Contains((UObject*)InActor)
```

<a id="sym-507846"></a>

## FLevelSequenceEditorActorBinding::AddPossessActorMenuExtensions::__anon9c59ae030202

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorActorBinding.cpp, строка 88 · function

```
FLevelSequenceEditorActorBinding::AddPossessActorMenuExtensions::__anon9c59ae030202(AActor* In)
```

Лямбда AST · строки 88–88

```
88 Захват лямбды — [&]
88 Возвращает !IsActorValidForPossession(In, ExistingPossessedObjects)
```

<a id="sym-507847"></a>

## FLevelSequenceEditorActorBinding::AddPossessActorMenuExtensions::__anon9c59ae030302

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorActorBinding.cpp, строка 105 · function

```
FLevelSequenceEditorActorBinding::AddPossessActorMenuExtensions::__anon9c59ae030302
```

Лямбда AST · строки 105–108

```
105 Захват лямбды — [this, ActorsValidForPossession]
106 Вызывает FSlateApplication::Get().DismissAllMenus()
107 Вызывает AddActorsToSequencer(ActorsValidForPossession.GetData(), ActorsValidForPossession.Num())
```

<a id="sym-507848"></a>

## FLevelSequenceEditorActorBinding::AddPossessActorMenuExtensions::__anon9c59ae030402

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorActorBinding.cpp, строка 115 · function

```
FLevelSequenceEditorActorBinding::AddPossessActorMenuExtensions::__anon9c59ae030402
```

Лямбда AST · строки 115–118

```
115 Захват лямбды — [this]
116 Вызывает FSlateApplication::Get().DismissAllMenus()
117 Вызывает Sequencer.Pin()->AddEmptyBinding()
```

<a id="sym-507849"></a>

## FLevelSequenceEditorActorBinding::AddPossessActorMenuExtensions::__anon9c59ae030502

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorActorBinding.cpp, строка 155 · function

```
FLevelSequenceEditorActorBinding::AddPossessActorMenuExtensions::__anon9c59ae030502(AActor* Actor)
```

Лямбда AST · строки 155–159

```
155 Захват лямбды — [this]
157 Вызывает FSlateApplication::Get().DismissAllMenus()
158 Вызывает AddActorsToSequencer(&Actor, 1)
```

<a id="sym-507850"></a>

## FLevelSequenceEditorActorBinding::AddActorsToSequencer

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorActorBinding.cpp, строка 169 · function

```
void FLevelSequenceEditorActorBinding::AddActorsToSequencer(AActor * const * InActors,int32 NumActors)
```

AST · строки 169–182

```
171 Объявляет — TArray<TWeakObjectPtr<AActor>> Actors;
173 Цикл с условием — while (NumActors--)
175   Объявляет — AActor* ThisActor = *InActors;
176   Вызывает Actors.Add(ThisActor)
178   Операция — InActors++
181 Вызывает Sequencer.Pin()->AddActors(Actors)
```

<a id="sym-507851"></a>

## FLevelSequenceEditorActorBinding::FLevelSequenceEditorActorBinding

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorActorBinding.h, строка 15 · prototype

```
FLevelSequenceEditorActorBinding::FLevelSequenceEditorActorBinding(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0508.md#sym-507840)

<a id="sym-507852"></a>

## FLevelSequenceEditorActorBinding::GetDisplayName

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorActorBinding.h, строка 18 · prototype

```
FText FLevelSequenceEditorActorBinding::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0508.md#sym-507841)

Комментарий исходника

```
ISequencerEditorObjectBinding interface
```

<a id="sym-507853"></a>

## FLevelSequenceEditorActorBinding::BuildSequencerAddMenu

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorActorBinding.h, строка 19 · prototype

```
void FLevelSequenceEditorActorBinding::BuildSequencerAddMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0508.md#sym-507842)

<a id="sym-507854"></a>

## FLevelSequenceEditorActorBinding::SupportsSequence

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorActorBinding.h, строка 20 · prototype

```
bool FLevelSequenceEditorActorBinding::SupportsSequence(UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0508.md#sym-507843)

<a id="sym-507855"></a>

## FLevelSequenceEditorActorBinding::AddPossessActorMenuExtensions

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorActorBinding.h, строка 25 · prototype

```
void FLevelSequenceEditorActorBinding::AddPossessActorMenuExtensions(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0508.md#sym-507844)

Комментарий исходника

```
Menu extension callback for the add menu
```

<a id="sym-507856"></a>

## FLevelSequenceEditorActorBinding::AddActorsToSequencer

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorActorBinding.h, строка 28 · prototype

```
void FLevelSequenceEditorActorBinding::AddActorsToSequencer(AActor * const * InActors,int32 NumActors)
```

[Разбор связанной реализации](symbols-0508.md#sym-507850)

Комментарий исходника

```
Add the specified actors to the sequencer
```

<a id="sym-507857"></a>

## FLevelSequenceEditorActorSpawner::CreateObjectSpawner

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorActorSpawner.cpp, строка 24 · function

```
TSharedRef<IMovieSceneObjectSpawner> FLevelSequenceEditorActorSpawner::CreateObjectSpawner()
```

Возвращает результат MakeShareable с аргументами new FLevelSequenceEditorActorSpawner. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает MakeShareable(new FLevelSequenceEditorActorSpawner)
```

<a id="sym-507858"></a>

## FLevelSequenceEditorActorSpawner::CreateNewSpawnableType

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorActorSpawner.cpp, строка 31 · function

```
TValueOrError<FNewSpawnable,FText> FLevelSequenceEditorActorSpawner::CreateNewSpawnableType(UObject & SourceObject,UMovieScene & OwnerMovieScene,UActorFactory * ActorFactory)
```

AST · строки 31–159

```
33 Объявляет — FNewSpawnable NewSpawnable(nullptr, FName::NameToDisplayString(SourceObject.GetName(), false));
35 Объявляет — const FName TemplateName = MakeUniqueObjectName(&OwnerMovieScene, UObject::StaticClass(), SourceObject.GetFName());
37 Объявляет — FText ErrorText;
40 Если (AActor* Actor = Cast<AActor>(&SourceObject))
44   Объявляет — const bool bWasTransactional = Actor->HasAnyFlags(RF_Transactional);
45   Если (!bWasTransactional)
47     Вызывает Actor->SetFlags(RF_Transactional)
50   Объявляет — AActor* SpawnedActor = Cast<AActor>(StaticDuplicateObject(Actor, &OwnerMovieScene, TemplateName, RF_AllFlags));
51   Вызывает SpawnedActor->DetachFromActor(FDetachmentTransformRules(EDetachmentRule::KeepRelative, false))
52   Записывает в SpawnedActor->bIsEditorPreviewActor значение false
53   Записывает в NewSpawnable.ObjectTemplate значение SpawnedActor
54   Записывает в NewSpawnable.Name значение Actor->GetActorLabel()
56   Если (!bWasTransactional)
58     Вызывает Actor->ClearFlags(RF_Transactional)
63 Иначе
63   Если (UBlueprint* SourceBlueprint = Cast<UBlueprint>(&SourceObject))
65     Если (!OwnerMovieScene.GetClass()->IsChildOf(SourceBlueprint->GeneratedClass->ClassWithin))
67       Записывает в ErrorText значение FText::Format(LOCTEXT("ClassWithin", "Unable to add spawnable for class of type '{0}' since it has a required outer class '{1}'."), FText::FromString(SourceObject.GetName()), FText::FromString(SourceBlueprint->GeneratedClass->ClassWithin->GetName()))
68       Возвращает MakeError(ErrorText)
71     Записывает в NewSpawnable.ObjectTemplate значение NewObject<UObject>(&OwnerMovieScene, SourceBlueprint->GeneratedClass, TemplateName, RF_Transactional)
74   Иначе
74     Если (UBlueprintGeneratedClass* SourceBlueprintGeneratedClass = Cast<UBlueprintGeneratedClass>(&SourceObject))
76       Если (UBlueprint* BlueprintGeneratedBy = Cast<UBlueprint>(SourceBlueprintGeneratedClass->ClassGeneratedBy))
78         Если (!OwnerMovieScene.GetClass()->IsChildOf(BlueprintGeneratedBy->GeneratedClass->ClassWithin))
80           Записывает в ErrorText значение FText::Format(LOCTEXT("ClassWithin", "Unable to add spawnable for class of type '{0}' since it has a required outer class '{1}'."), FText::FromString(SourceObject.GetName()), FText::FromString(BlueprintGeneratedBy->GeneratedClass->ClassWithin->GetName()))
81           Возвращает MakeError(ErrorText)
84         Записывает в NewSpawnable.ObjectTemplate значение NewObject<UObject>(&OwnerMovieScene, BlueprintGeneratedBy->GeneratedClass, TemplateName, RF_Transactional)
89     Иначе
91       Объявляет — UActorFactory* FactoryToUse = ActorFactory ? ActorFactory : FActorFactoryAssetProxy::GetFactoryForAssetObject(&SourceObject);
92       Если (!FactoryToUse)
94         Записывает в ErrorText значение FText::Format(LOCTEXT("CouldNotFindFactory", "Unable to create spawnable from asset '{0}' - no valid factory could be found."), FText::FromString(SourceObject.GetName()))
97       Если (FactoryToUse)
99         Если (!FactoryToUse->CanCreateActorFrom(FAssetData(&SourceObject), ErrorText))
101           Если (!ErrorText.IsEmpty())
103             Записывает в ErrorText значение FText::Format(LOCTEXT("CannotCreateActorFromAsset_Ex", "Unable to create spawnable from  asset '{0}'. {1}."), FText::FromString(SourceObject.GetName()), ErrorText)
105           Иначе
107             Записывает в ErrorText значение FText::Format(LOCTEXT("CannotCreateActorFromAsset", "Unable to create spawnable from  asset '{0}'."), FText::FromString(SourceObject.GetName()))
111         Объявляет — UWorld* World = GCurrentLevelEditingViewportClient ? GCurrentLevelEditingViewportClient->GetWorld() : nullptr;
112         Если (World)
114           Объявляет — const FName ActorName = MakeUniqueObjectName(World->PersistentLevel, FactoryToUse->NewActorClass->StaticClass(), TemplateName);
116           Объявляет — FActorSpawnParameters SpawnParams;
117           Записывает в SpawnParams.ObjectFlags значение RF_Transient | RF_Transactional
118           Записывает в SpawnParams.Name значение ActorName
120           Объявляет — AActor* Instance = FactoryToUse->CreateActor(&SourceObject, World->PersistentLevel, FTransform(), SpawnParams);
121           Если (Instance)
123             Записывает в Instance->bIsEditorPreviewActor значение false
124             Записывает в NewSpawnable.ObjectTemplate значение StaticDuplicateObject(Instance, &OwnerMovieScene, TemplateName, RF_AllFlags & ~RF_Transient)
126             Объявляет — const bool bNetForce = false;
127             Объявляет — const bool bShouldModifyLevel = false;
128             Вызывает World->DestroyActor(Instance, bNetForce, bShouldModifyLevel)
134 Если (!NewSpawnable.ObjectTemplate || !NewSpawnable.ObjectTemplate->IsA<AActor>())
136   Если (UClass* InClass = Cast<UClass>(&SourceObject))
138     Если (!InClass->IsChildOf(AActor::StaticClass()))
140       Записывает в ErrorText значение FText::Format(LOCTEXT("NotAnActorClass", "Unable to add spawnable for class of type '{0}' since it is not a valid actor class."), FText::FromString(InClass->GetName()))
141       Возвращает MakeError(ErrorText)
144     Записывает в NewSpawnable.ObjectTemplate значение NewObject<UObject>(&OwnerMovieScene, InClass, TemplateName, RF_Transactional)
147   Если (!NewSpawnable.ObjectTemplate || !NewSpawnable.ObjectTemplate->IsA<AActor>())
149     Если (ErrorText.IsEmpty())
151       Записывает в ErrorText значение FText::Format(LOCTEXT("UnknownClassError", "Unable to create a new spawnable object from {0}."), FText::FromString(SourceObject.GetName()))
154     Возвращает MakeError(ErrorText)
158 Возвращает MakeValue(NewSpawnable)
```

<a id="sym-507859"></a>

## PlaceActorInFrontOfCamera

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorActorSpawner.cpp, строка 161 · function

```
void PlaceActorInFrontOfCamera(AActor * ActorCDO)
```

AST · строки 161–190

```
164 Если ((GCurrentLevelEditingViewportClient != nullptr) && GCurrentLevelEditingViewportClient->IsPerspective())
167   Объявляет — const bool bIsViewportShowingPIEWorld = GCurrentLevelEditingViewportClient->GetWorld()->GetOutermost()->HasAnyPackageFlags(PKG_PlayInEditor);
168   Если (!bIsViewportShowingPIEWorld)
172     Объявляет — const float DistanceFromCamera = 50.0f;
176     Объявляет — const FVector& CameraLocation = GCurrentLevelEditingViewportClient->GetViewLocation();
177     Объявляет — FRotator CameraRotation = GCurrentLevelEditingViewportClient->GetViewRotation();
178     Объявляет — const FVector CameraDirection = CameraRotation.Vector();
180     Объявляет — FVector NewLocation = CameraLocation + CameraDirection * (DistanceFromCamera + GetDefault<ULevelEditorViewportSettings>()->BackgroundDropDistance);
181     Вызывает FSnappingUtils::SnapPointToGrid(NewLocation, FVector::ZeroVector)
183     Записывает в CameraRotation.Roll значение 0.f
184     Записывает в CameraRotation.Pitch значение 0.f
186     Вызывает ActorCDO->SetActorRelativeLocation(NewLocation)
187     Вызывает ActorCDO->SetActorRelativeRotation(CameraRotation)
```

<a id="sym-507860"></a>

## FLevelSequenceEditorActorSpawner::CanSetupDefaultsForSpawnable

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorActorSpawner.cpp, строка 192 · function

```
bool FLevelSequenceEditorActorSpawner::CanSetupDefaultsForSpawnable(UObject * SpawnedObject) const
```

AST · строки 192–200

```
194 Если (SpawnedObject == nullptr)
196   Возвращает true
199 Возвращает FLevelSequenceActorSpawner::CanSetupDefaultsForSpawnable(SpawnedObject)
```

<a id="sym-507861"></a>

## FLevelSequenceEditorActorSpawner::SetupDefaultsForSpawnable

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorActorSpawner.cpp, строка 202 · function

```
void FLevelSequenceEditorActorSpawner::SetupDefaultsForSpawnable(UObject * SpawnedObject,const FGuid & Guid,const TOptional<FTransformData> & TransformData,TSharedRef<ISequencer> Sequencer,USequencerSettings * Settings)
```

AST · строки 202–319

```
204 Объявляет — TOptional<FTransformData> DefaultTransform = TransformData;
206 Объявляет — AActor* SpawnedActor = Cast<AActor>(SpawnedObject);
207 Если (SpawnedActor)
210   Если (Settings->GetSpawnPosition() == SSP_PlaceInFrontOfCamera)
212     Вызывает PlaceActorInFrontOfCamera(SpawnedActor)
214   Вызывает DefaultTransform.Reset()
215   Вызывает DefaultTransform.Emplace()
216   Записывает в DefaultTransform->Translation значение SpawnedActor->GetActorLocation()
217   Записывает в DefaultTransform->Rotation значение SpawnedActor->GetActorRotation()
218   Записывает в DefaultTransform->Scale значение FVector(1.0f, 1.0f, 1.0f)
220   Вызывает Sequencer->OnActorAddedToSequencer().Broadcast(SpawnedActor, Guid)
222   Объявляет — const bool bNotifySelectionChanged = true;
223   Объявляет — const bool bDeselectBSP = true;
224   Объявляет — const bool bWarnAboutTooManyActors = false;
225   Объявляет — const bool bSelectEvenIfHidden = false;
227   Вызывает GEditor->SelectNone(bNotifySelectionChanged, bDeselectBSP, bWarnAboutTooManyActors)
228   Вызывает GEditor->SelectActor(SpawnedActor, true, bNotifySelectionChanged, bSelectEvenIfHidden)
230 Иначе
230   Если (DefaultTransform.IsSet())
232     Записывает в DefaultTransform->Scale значение FVector(1.0f, 1.0f, 1.0f)
235 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
236 Объявляет — UMovieScene* OwnerMovieScene = Sequence->GetMovieScene();
239 Если (OwnerMovieScene->FindSpawnable(Guid))
241   Объявляет — UMovieSceneSpawnTrack* SpawnTrack = Cast<UMovieSceneSpawnTrack>(OwnerMovieScene->FindTrack(UMovieSceneSpawnTrack::StaticClass(), Guid, NAME_None));
242   Если (!SpawnTrack)
244     Записывает в SpawnTrack значение Cast<UMovieSceneSpawnTrack>(OwnerMovieScene->AddTrack(UMovieSceneSpawnTrack::StaticClass(), Guid))
247   Если (SpawnTrack)
249     Объявляет — UMovieSceneBoolSection* SpawnSection = Cast<UMovieSceneBoolSection>(SpawnTrack->CreateNewSection());
250     Вызывает SpawnSection->GetChannel().SetDefault(true)
251     Если (Sequencer->GetInfiniteKeyAreas())
253       Вызывает SpawnSection->SetRange(TRange<FFrameNumber>::All())
255     Вызывает SpawnTrack->AddSection(*SpawnSection)
256     Вызывает SpawnTrack->SetObjectId(Guid)
261 Если (DefaultTransform.IsSet())
263   Объявляет — UMovieScene3DTransformTrack* TransformTrack = Cast<UMovieScene3DTransformTrack>(OwnerMovieScene->FindTrack(UMovieScene3DTransformTrack::StaticClass(), Guid, "Transform"));
264   Если (!TransformTrack)
266     Записывает в TransformTrack значение Cast<UMovieScene3DTransformTrack>(OwnerMovieScene->AddTrack(UMovieScene3DTransformTrack::StaticClass(), Guid))
269   Если (TransformTrack && TransformTrack->GetAllSections().Num() == 0)
271     Объявляет — UMovieScene3DTransformSection* TransformSection = Cast<UMovieScene3DTransformSection>(TransformTrack->CreateNewSection());
272     Вызывает TransformTrack->AddSection(*TransformSection)
274     Объявляет — FTransform TransformOrigin;
276     Объявляет — const IMovieScenePlaybackClient* Client = Sequencer->GetPlaybackClient();
277     Объявляет — const UObject* InstanceData = Client ? Client->GetInstanceData() : nullptr;
278     Объявляет — const IMovieSceneTransformOrigin* RawInterface = Cast<const IMovieSceneTransformOrigin>(InstanceData);
280     Объявляет — const bool bHasInterface = RawInterface || (InstanceData && InstanceData->GetClass()->ImplementsInterface(UMovieSceneTransformOrigin::StaticClass()));
281     Если (bHasInterface)
284       Записывает в TransformOrigin значение RawInterface ? RawInterface->GetTransformOrigin() : IMovieSceneTransformOrigin::Execute_BP_GetTransformOrigin(InstanceData)
287     Объявляет — FTransform Transform;
288     Вызывает Transform.SetLocation(DefaultTransform->Translation)
289     Вызывает Transform.SetRotation(DefaultTransform->Rotation.Quaternion())
290     Вызывает Transform.SetScale3D(DefaultTransform->Scale)
292     Записывает в Transform значение Transform * TransformOrigin.Inverse()
294     Объявляет — FVector Location = Transform.GetLocation();
295     Объявляет — FVector Rotation = Transform.GetRotation().Euler();
296     Объявляет — FVector Scale = Transform.GetScale3D();
299     Если (Sequencer->GetInfiniteKeyAreas())
301       Вызывает TransformSection->SetRange(TRange<FFrameNumber>::All())
305     Объявляет — TArrayView<FMovieSceneDoubleChannel*> DoubleChannels = TransformSection->GetChannelProxy().GetChannels<FMovieSceneDoubleChannel>();
306     Вызывает DoubleChannels[0]->SetDefault(Location.X)
307     Вызывает DoubleChannels[1]->SetDefault(Location.Y)
308     Вызывает DoubleChannels[2]->SetDefault(Location.Z)
310     Вызывает DoubleChannels[3]->SetDefault(Rotation.X)
311     Вызывает DoubleChannels[4]->SetDefault(Rotation.Y)
312     Вызывает DoubleChannels[5]->SetDefault(Rotation.Z)
314     Вызывает DoubleChannels[6]->SetDefault(Scale.X)
315     Вызывает DoubleChannels[7]->SetDefault(Scale.Y)
316     Вызывает DoubleChannels[8]->SetDefault(Scale.Z)
```

<a id="sym-507862"></a>

## FLevelSequenceEditorActorSpawner::CreateObjectSpawner

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorActorSpawner.h, строка 13 · prototype

```
TSharedRef<IMovieSceneObjectSpawner> FLevelSequenceEditorActorSpawner::CreateObjectSpawner()
```

[Разбор связанной реализации](symbols-0508.md#sym-507857)

<a id="sym-507863"></a>

## FLevelSequenceEditorActorSpawner::IsEditor

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorActorSpawner.h, строка 16 · function

```
bool FLevelSequenceEditorActorSpawner::IsEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 16–16

```
16 Возвращает true
```

<a id="sym-507864"></a>

## FLevelSequenceEditorActorSpawner::CreateNewSpawnableType

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorActorSpawner.h, строка 18 · prototype

```
TValueOrError<FNewSpawnable,FText> FLevelSequenceEditorActorSpawner::CreateNewSpawnableType(UObject & SourceObject,UMovieScene & OwnerMovieScene,UActorFactory * ActorFactory=nullptr)
```

[Разбор связанной реализации](symbols-0508.md#sym-507858)

<a id="sym-507865"></a>

## FLevelSequenceEditorActorSpawner::SetupDefaultsForSpawnable

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorActorSpawner.h, строка 19 · prototype

```
void FLevelSequenceEditorActorSpawner::SetupDefaultsForSpawnable(UObject * SpawnedObject,const FGuid & Guid,const TOptional<FTransformData> & TransformData,TSharedRef<ISequencer> Sequencer,USequencerSettings * Settings)
```

[Разбор связанной реализации](symbols-0508.md#sym-507861)

<a id="sym-507866"></a>

## FLevelSequenceEditorActorSpawner::CanSetupDefaultsForSpawnable

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorActorSpawner.h, строка 20 · prototype

```
bool FLevelSequenceEditorActorSpawner::CanSetupDefaultsForSpawnable(UObject * SpawnedObject) const
```

[Разбор связанной реализации](symbols-0508.md#sym-507860)

<a id="sym-507867"></a>

## SLevelSequenceWithShotsSettings::SLATE_BEGIN_ARGS

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorHelpers.cpp, строка 36 · function

```
SLevelSequenceWithShotsSettings::SLATE_BEGIN_ARGS(SLevelSequenceWithShotsSettings)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-507868"></a>

## SLevelSequenceWithShotsSettings::SLATE_ARGUMENT

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorHelpers.cpp, строка 37 · function

```
SLevelSequenceWithShotsSettings::SLATE_ARGUMENT(ULevelSequenceWithShotsSettings *,LevelSequenceWithShotsSettings)
```

Границы Ctags · строки 37–127

```
43 Объявляет — const ULevelSequenceWithShotsSettings* LevelSequenceSettings = GetDefault<ULevelSequenceWithShotsSettings>();
45 Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
47 Объявляет — FDetailsViewArgs Details1ViewArgs;
48 Записывает в Details1ViewArgs.bUpdatesFromSelection значение false
49 Записывает в Details1ViewArgs.bLockable значение false
50 Записывает в Details1ViewArgs.bAllowSearch значение false
51 Записывает в Details1ViewArgs.bShowOptions значение false
52 Записывает в Details1ViewArgs.bAllowFavoriteSystem значение false
53 Записывает в Details1ViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
54 Записывает в Details1ViewArgs.ViewIdentifier значение "LevelSequenceWithShotsSettings"
56 Записывает в Details1View значение PropertyEditor.CreateDetailView(Details1ViewArgs)
58 Объявляет — FDetailsViewArgs Details2ViewArgs;
59 Записывает в Details2ViewArgs.bUpdatesFromSelection значение false
60 Записывает в Details2ViewArgs.bLockable значение false
61 Записывает в Details2ViewArgs.bAllowSearch значение false
62 Записывает в Details2ViewArgs.bShowOptions значение false
63 Записывает в Details2ViewArgs.bAllowFavoriteSystem значение false
64 Записывает в Details2ViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
65 Записывает в Details2ViewArgs.ViewIdentifier значение "ToolsProjectSettings"
67 Записывает в Details2View значение PropertyEditor.CreateDetailView(Details2ViewArgs)
69 Операция — ChildSlot .Padding(8.f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(4, 4, 4, 4) [ SNew(SScrollBox) +SScrollBox::Slot() [ Details1View.ToSharedRef() ] +SScrollBox::Slot() [ Details2View.ToSharedRef() ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(10.f) [ SNew(STextBlock) .Text(this, &SLevelSequenceWithShotsSettings::GetFullPath) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(5.f) [ SAssignNew(ErrorText, STextBlock) .Text(this, &SLevelSequenceWithShotsSettings::GetErrorText) .TextStyle(FAppStyle::Get(), TEXT("Log.Warning")) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(5.f) [ SNew(SPrimaryButton) .Text(LOCTEXT("CreateLevelSequenceWithShots", "Create Level Sequence with Shots")) .OnClicked(this, &SLevelSequenceWithShotsSettings::OnLevelCreateSequenceWithShots) ] ]
119 Если (InArgs._LevelSequenceWithShotsSettings)
121   Вызывает SetLevelSequenceWithShotsSettings(InArgs._LevelSequenceWithShotsSettings)
123 Если (InArgs._ToolsProjectSettings)
125   Вызывает SetToolsProjectSettings(InArgs._ToolsProjectSettings)
```

<a id="sym-507869"></a>

## SLevelSequenceWithShotsSettings::SetLevelSequenceWithShotsSettings

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorHelpers.cpp, строка 129 · function

```
void SLevelSequenceWithShotsSettings::SetLevelSequenceWithShotsSettings(ULevelSequenceWithShotsSettings * InLevelSequenceWithShotsSettings)
```

AST · строки 129–134

```
131 Записывает в LevelSequenceWithShotsSettings значение InLevelSequenceWithShotsSettings
133 Вызывает Details1View->SetObject(InLevelSequenceWithShotsSettings)
```

<a id="sym-507870"></a>

## SLevelSequenceWithShotsSettings::SetToolsProjectSettings

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorHelpers.cpp, строка 136 · function

```
void SLevelSequenceWithShotsSettings::SetToolsProjectSettings(UMovieSceneToolsProjectSettings * InToolsProjectSettings)
```

AST · строки 136–141

```
138 Записывает в ToolsProjectSettings значение InToolsProjectSettings
140 Вызывает Details2View->SetObject(InToolsProjectSettings)
```

<a id="sym-507871"></a>

## SLevelSequenceWithShotsSettings::AddReferencedObjects

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorHelpers.cpp, строка 143 · function

```
void SLevelSequenceWithShotsSettings::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 143–147

```
145 Вызывает Collector.AddReferencedObject(LevelSequenceWithShotsSettings)
146 Вызывает Collector.AddReferencedObject(ToolsProjectSettings)
```

<a id="sym-507872"></a>

## SLevelSequenceWithShotsSettings::GetReferencerName

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorHelpers.cpp, строка 148 · function

```
FString SLevelSequenceWithShotsSettings::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SLevelSequenceWithShotsSettings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает TEXT("SLevelSequenceWithShotsSettings")
```

<a id="sym-507873"></a>

## SLevelSequenceWithShotsSettings::GetFullPath

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorHelpers.cpp, строка 155 · function

```
FText SLevelSequenceWithShotsSettings::GetFullPath() const
```

AST · строки 155–164

```
157 Объявляет — const ULevelSequenceWithShotsSettings* LevelSequenceSettings = GetDefault<ULevelSequenceWithShotsSettings>();
158 Объявляет — FString FullPath = LevelSequenceSettings->BasePath.Path;
159 Обновляет FullPath операцией /= с LevelSequenceSettings->Name
160 Обновляет FullPath операцией /= с LevelSequenceSettings->Name
161 Обновляет FullPath операцией += с LevelSequenceSettings->Suffix
162 Обновляет FullPath операцией += с TEXT(".uasset")
163 Возвращает FText::FromString(FullPath)
```

<a id="sym-507874"></a>

## SLevelSequenceWithShotsSettings::GetErrorText

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorHelpers.cpp, строка 166 · function

```
FText SLevelSequenceWithShotsSettings::GetErrorText() const
```

AST · строки 166–182

```
168 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
170 Объявляет — const ULevelSequenceWithShotsSettings* LevelSequenceSettings = GetDefault<ULevelSequenceWithShotsSettings>();
171 Объявляет — FString FullPath = LevelSequenceSettings->BasePath.Path;
172 Обновляет FullPath операцией /= с LevelSequenceSettings->Name
173 Обновляет FullPath операцией /= с LevelSequenceSettings->Name
174 Обновляет FullPath операцией += с LevelSequenceSettings->Suffix
175 Объявляет — FAssetData AssetData = AssetRegistryModule.Get().GetAssetByObjectPath(FSoftObjectPath(FullPath));
176 Если (AssetData.IsValid())
178   Возвращает LOCTEXT("LevelSequenceWithShotsExists", "Warning: Level Sequence with Shots Exists")
181 Возвращает FText::GetEmpty()
```

<a id="sym-507875"></a>

## SLevelSequenceWithShotsSettings::OnLevelCreateSequenceWithShots

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorHelpers.cpp, строка 185 · function

```
FReply SLevelSequenceWithShotsSettings::OnLevelCreateSequenceWithShots()
```

AST · строки 185–207

```
187 Объявляет — const ULevelSequenceWithShotsSettings* LevelSequenceSettings = GetDefault<ULevelSequenceWithShotsSettings>();
190 Объявляет — FString AssetName = LevelSequenceSettings->Name;
191 Объявляет — FString PackagePath = LevelSequenceSettings->BasePath.Path;
192 Обновляет PackagePath операцией /= с AssetName
193 Обновляет AssetName операцией += с LevelSequenceSettings->Suffix
195 Объявляет — UObject* LevelSequenceWithShotsAsset = LevelSequenceEditorHelpers::CreateLevelSequenceAsset(AssetName, PackagePath);
196 Если (LevelSequenceWithShotsAsset)
198   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(LevelSequenceWithShotsAsset)
200   Объявляет — ILevelSequenceEditorModule& LevelSequenceEditorModule = FModuleManager::LoadModuleChecked<ILevelSequenceEditorModule>("LevelSequenceEditor");
201   Вызывает LevelSequenceEditorModule.OnLevelSequenceWithShotsCreated().Broadcast(LevelSequenceWithShotsAsset)
203   Вызывает LevelSequenceWithShotsSettingsWindow.Pin()->RequestDestroyWindow()
206 Возвращает FReply::Handled()
```

<a id="sym-507876"></a>

## LevelSequenceEditorHelpers::OpenLevelSequenceWithShotsDialog

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorHelpers.cpp, строка 218 · function

```
void LevelSequenceEditorHelpers::OpenLevelSequenceWithShotsDialog(const TSharedRef<FTabManager> & TabManager)
```

AST · строки 218–256

```
220 Объявляет — TSharedPtr<SWindow> ExistingWindow = LevelSequenceWithShotsSettingsWindow.Pin();
221 Если (ExistingWindow.IsValid())
223   Вызывает ExistingWindow->BringToFront()
225 Иначе
227   Записывает в ExistingWindow значение SNew(SWindow) .Title( LOCTEXT("LevelSequenceWithShotsSettingsTitle", "Level Sequence with Shots Settings") ) .HasCloseButton(true) .SupportsMaximize(false) .SupportsMinimize(false) .ClientSize(FVector2D(600, 600))
234   Объявляет — TSharedPtr<SDockTab> OwnerTab = TabManager->GetOwnerTab();
235   Объявляет — TSharedPtr<SWindow> RootWindow = OwnerTab.IsValid() ? OwnerTab->GetParentWindow() : TSharedPtr<SWindow>();
236   Если (RootWindow.IsValid())
238     Вызывает FSlateApplication::Get().AddWindowAsNativeChild(ExistingWindow.ToSharedRef(), RootWindow.ToSharedRef())
240   Иначе
242     Вызывает FSlateApplication::Get().AddWindow(ExistingWindow.ToSharedRef())
246 Объявляет — ULevelSequenceWithShotsSettings* LevelSequenceWithShotsSettings = GetMutableDefault<ULevelSequenceWithShotsSettings>();
247 Объявляет — UMovieSceneToolsProjectSettings* ToolsProjectSettings = GetMutableDefault<UMovieSceneToolsProjectSettings>();
249 Вызывает ExistingWindow->SetContent( SNew(SLevelSequenceWithShotsSettings) .LevelSequenceWithShotsSettings(LevelSequenceWithShotsSettings) .ToolsProjectSettings(ToolsProjectSettings) )
255 Записывает в LevelSequenceWithShotsSettingsWindow значение ExistingWindow
```

<a id="sym-507877"></a>

## LevelSequenceEditorHelpers::CreateLevelSequenceAsset

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorHelpers.cpp, строка 258 · function

```
UObject * LevelSequenceEditorHelpers::CreateLevelSequenceAsset(const FString & AssetName,const FString & PackagePath,UObject * AssetToDuplicate)
```

AST · строки 258–283

```
260 Объявляет — IAssetTools& AssetTools = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools").Get();
261 Объявляет — UObject* NewAsset = nullptr;
262 Цикл — for (TObjectIterator<UClass> It ; It ; ++It)
264   Объявляет — UClass* CurrentClass = *It;
265   Если (CurrentClass->IsChildOf(UFactory::StaticClass()) && !(CurrentClass->HasAnyClassFlags(CLASS_Abstract)))
267     Объявляет — UFactory* Factory = Cast<UFactory>(CurrentClass->GetDefaultObject());
268     Если (Factory->CanCreateNew() && Factory->ImportPriority >= 0 && Factory->SupportedClass == ULevelSequence::StaticClass())
270       Если (AssetToDuplicate != nullptr)
272         Записывает в NewAsset значение AssetTools.DuplicateAsset(AssetName, PackagePath, AssetToDuplicate)
274       Иначе
276         Записывает в NewAsset значение AssetTools.CreateAsset(AssetName, PackagePath, ULevelSequence::StaticClass(), Factory)
278       Выходит из ближайшего цикла или switch — break;
282 Возвращает NewAsset
```

<a id="sym-507878"></a>

## LevelSequenceEditorHelpers::OpenLevelSequenceWithShotsDialog

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorHelpers.h, строка 14 · prototype

```
void LevelSequenceEditorHelpers::OpenLevelSequenceWithShotsDialog(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0508.md#sym-507876)

Комментарий исходника

```
Open dialog for creating a level sequence with shots
```

<a id="sym-507879"></a>

## LevelSequenceEditorHelpers::CreateLevelSequenceAsset

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorHelpers.h, строка 17 · prototype

```
UObject * LevelSequenceEditorHelpers::CreateLevelSequenceAsset(const FString & AssetName,const FString & PackagePath,UObject * AssetToDuplicate=nullptr)
```

[Разбор связанной реализации](symbols-0508.md#sym-507877)

Комментарий исходника

```
Create a level sequence asset given an asset name and package path
```

<a id="sym-507880"></a>

## ULevelSequenceEditorSettings::ULevelSequenceEditorSettings

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorSettings.cpp, строка 7 · function

```
ULevelSequenceEditorSettings::ULevelSequenceEditorSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–12

```
8 Инициализирует — : Super(ObjectInitializer)
10 Записывает в bAutoBindToSimulate значение true
11 Записывает в bAutoBindToPIE значение true
```

<a id="sym-507881"></a>

## ULevelSequenceWithShotsSettings::ULevelSequenceWithShotsSettings

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorSettings.cpp, строка 14 · function

```
ULevelSequenceWithShotsSettings::ULevelSequenceWithShotsSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–21

```
15 Инициализирует — : Super(ObjectInitializer) , Name(TEXT("Sequence")) , Suffix(TEXT("Root")) , NumShots(5)
20 Записывает в BasePath.Path значение TEXT("/Game/Cinematics/Sequences")
```

<a id="sym-507882"></a>

## FLevelSequenceEditorSpawnRegister::FLevelSequenceEditorSpawnRegister

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorSpawnRegister.cpp, строка 25 · function

```
FLevelSequenceEditorSpawnRegister::FLevelSequenceEditorSpawnRegister()
```

AST · строки 25–42

```
27 Записывает в bShouldClearSelectionCache значение true
28 Записывает в bIsEngineCollectingGarbage значение false
30 Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
31 Записывает в OnActorSelectionChangedHandle значение LevelEditor.OnActorSelectionChanged().AddRaw(this, &FLevelSequenceEditorSpawnRegister::HandleActorSelectionChanged)
33 Ветка препроцессора — #if WITH_EDITOR
34   Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddRaw(this, &FLevelSequenceEditorSpawnRegister::OnObjectsReplaced)
36   Записывает в OnObjectModifiedHandle значение FCoreUObjectDelegates::OnObjectModified.AddRaw(this, &FLevelSequenceEditorSpawnRegister::OnObjectModified)
37   Записывает в OnObjectSavedHandle значение FCoreUObjectDelegates::OnObjectPreSave.AddRaw(this, &FLevelSequenceEditorSpawnRegister::OnPreObjectSaved)
40 Записывает в OnPreGarbageCollectHandle значение FCoreUObjectDelegates::GetPreGarbageCollectDelegate().AddRaw(this, &FLevelSequenceEditorSpawnRegister::UpdateIsEngineCollectingGarbage, true)
41 Записывает в OnPostGarbageCollectHandle значение FCoreUObjectDelegates::GetPostGarbageCollect().AddRaw(this, &FLevelSequenceEditorSpawnRegister::UpdateIsEngineCollectingGarbage, false)
```

<a id="sym-507883"></a>

## FLevelSequenceEditorSpawnRegister::~FLevelSequenceEditorSpawnRegister

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorSpawnRegister.cpp, строка 45 · function

```
FLevelSequenceEditorSpawnRegister::~FLevelSequenceEditorSpawnRegister()
```

AST · строки 45–67

```
47 Если (FLevelEditorModule* LevelEditor = FModuleManager::GetModulePtr<FLevelEditorModule>("LevelEditor"))
49   Вызывает LevelEditor->OnActorSelectionChanged().Remove(OnActorSelectionChangedHandle)
52 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
53 Если (Sequencer.IsValid())
55   Вызывает Sequencer->OnPreSave().RemoveAll(this)
56   Вызывает Sequencer->OnActivateSequence().RemoveAll(this)
59 Ветка препроцессора — #if WITH_EDITOR
60   Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
61   Вызывает FCoreUObjectDelegates::OnObjectModified.Remove(OnObjectModifiedHandle)
62   Вызывает FCoreUObjectDelegates::OnObjectPreSave.Remove(OnObjectSavedHandle)
65 Вызывает FCoreUObjectDelegates::GetPostGarbageCollect().Remove(OnPostGarbageCollectHandle)
66 Вызывает FCoreUObjectDelegates::GetPreGarbageCollectDelegate().Remove(OnPreGarbageCollectHandle)
```

<a id="sym-507884"></a>

## FLevelSequenceEditorSpawnRegister::SpawnObject

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorSpawnRegister.cpp, строка 73 · function

```
UObject * FLevelSequenceEditorSpawnRegister::SpawnObject(const FGuid & BindingId,UMovieScene & MovieScene,FMovieSceneSequenceIDRef Template,TSharedRef<const FSharedPlaybackState> SharedPlaybackState,int32 BindingIndex)
```

AST · строки 73–103

```
75 Объявляет — TGuardValue<bool> Guard(bShouldClearSelectionCache, false);
77 Объявляет — UObject* NewObject = FMovieSceneSpawnRegister::SpawnObject(BindingId, MovieScene, Template, SharedPlaybackState, BindingIndex);
79 Если (AActor* NewActor = Cast<AActor>(NewObject))
82   Записывает в NewActor->bReplayRewindable значение true
84   Если (!TrackedObjects.Find(NewActor))
87     Вызывает TrackedObjects.Add(NewActor, FTrackedObjectState(Template, BindingId, BindingIndex))
90   Если (ULayersSubsystem* Layers = GEditor->GetEditorSubsystem<ULayersSubsystem>())
92     Вызывает Layers->InitializeNewActorLayers(NewActor)
96   Если (SelectedSpawnedObjects.Contains(FMovieSceneSpawnRegisterKey(Template, BindingId, BindingIndex)))
98     Вызывает GEditor->SelectActor(NewActor, true /*bSelected*/, true /*bNotify*/)
102 Возвращает NewObject
```

<a id="sym-507885"></a>

## FLevelSequenceEditorSpawnRegister::PreDestroyObject

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorSpawnRegister.cpp, строка 106 · function

```
void FLevelSequenceEditorSpawnRegister::PreDestroyObject(UObject & Object,const FGuid & BindingId,int32 BindingIndex,FMovieSceneSequenceIDRef TemplateID)
```

AST · строки 106–143

```
108 Объявляет — TGuardValue<bool> Guard(bShouldClearSelectionCache, false);
110 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
112 Объявляет — UMovieSceneSequence* Sequence = Sequencer.IsValid() ? Sequencer->GetEvaluationTemplate().GetSequence(TemplateID) : nullptr;
113 Объявляет — UObject* SpawnedObject = FindSpawnedObject(BindingId, TemplateID, BindingIndex).Get();
116 Если (SpawnedObject)
118   Объявляет — const FTrackedObjectState* TrackedState = TrackedObjects.Find(&Object);
119   Если (TrackedState && TrackedState->bHasBeenModified)
122     Вызывает SaveDefaultSpawnableStateImpl(BindingId, BindingIndex, Sequence, SpawnedObject, Sequencer->GetSharedPlaybackState())
124     Если (Sequence)
126       Вызывает Sequence->MarkPackageDirty()
132 Объявляет — AActor* Actor = Cast<AActor>(&Object);
133 Если (Actor && GEditor->GetSelectedActors()->IsSelected(Actor))
135   Вызывает SelectedSpawnedObjects.Add(FMovieSceneSpawnRegisterKey(TemplateID, BindingId, BindingIndex))
136   Вызывает GEditor->SelectActor(Actor, false /*bSelected*/, true /*bNotify*/)
139 Объявляет — FObjectKey ThisObject(&Object);
140 Вызывает TrackedObjects.Remove(ThisObject)
142 Вызывает FLevelSequenceSpawnRegister::PreDestroyObject(Object, BindingId, BindingIndex, TemplateID)
```

<a id="sym-507886"></a>

## FLevelSequenceEditorSpawnRegister::SaveDefaultSpawnableState

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorSpawnRegister.cpp, строка 146 · function

```
void FLevelSequenceEditorSpawnRegister::SaveDefaultSpawnableState(const FGuid & BindingId,int32 BindingIndex,FMovieSceneSequenceIDRef TemplateID,TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 146–156

```
148 Если (UMovieSceneSequence* Sequence = SharedPlaybackState->GetSequence(TemplateID))
150   Если (UObject* Object = FindSpawnedObject(BindingId, TemplateID, BindingIndex).Get())
152     Вызывает SaveDefaultSpawnableStateImpl(BindingId, BindingIndex, Sequence, Object, SharedPlaybackState)
153     Вызывает Sequence->MarkPackageDirty()
```

<a id="sym-507887"></a>

## FLevelSequenceEditorSpawnRegister::SaveDefaultSpawnableStateImpl

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorSpawnRegister.cpp, строка 159 · function

```
void FLevelSequenceEditorSpawnRegister::SaveDefaultSpawnableStateImpl(const FGuid & BindingId,int32 BindingIndex,UMovieSceneSequence * Sequence,UObject * SpawnedObject,TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 159–196

```
161 Объявляет — IMovieScenePlayer* Player = UE::MovieScene::FPlayerIndexPlaybackCapability::GetPlayer(SharedPlaybackState);
163 Объявляет — FMovieSceneAnimTypeID SpawnablesTypeID = UMovieSceneSpawnablesSystem::GetAnimTypeID();
164 Объявляет — auto RestorePredicate = [SpawnablesTypeID](FMovieSceneAnimTypeID TypeID){ return TypeID != SpawnablesTypeID; };
166 Если (AActor* Actor = Cast<AActor>(SpawnedObject))
169   Перебор — for (UActorComponent* Component : TInlineComponentArray<UActorComponent*>(Actor))
171     Если (Component)
173       Вызывает Player->PreAnimatedState.RestorePreAnimatedState(*Component, RestorePredicate)
179 Вызывает Player->PreAnimatedState.RestorePreAnimatedState(*SpawnedObject, RestorePredicate)
183 Вызывает MovieSceneHelpers::CopyObjectTemplate(Sequence, BindingId ,SpawnedObject, SharedPlaybackState, BindingIndex)
185 Если (FTrackedObjectState* TrackedState = TrackedObjects.Find(SpawnedObject))
187   Записывает в TrackedState->bHasBeenModified значение false
190 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
191 Если (Sequencer.IsValid())
193   Вызывает Sequencer->RequestInvalidateCachedData()
194   Вызывает Sequencer->RequestEvaluate()
```

<a id="sym-507888"></a>

## FLevelSequenceEditorSpawnRegister::SaveDefaultSpawnableStateImpl::__anonc42aa61d0102

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorSpawnRegister.cpp, строка 164 · function

```
FLevelSequenceEditorSpawnRegister::SaveDefaultSpawnableStateImpl::__anonc42aa61d0102(FMovieSceneAnimTypeID TypeID)
```

Лямбда AST · строки 164–164

```
164 Захват лямбды — [SpawnablesTypeID]
164 Возвращает TypeID != SpawnablesTypeID
```

<a id="sym-507889"></a>

## FLevelSequenceEditorSpawnRegister::SetSequencer

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorSpawnRegister.cpp, строка 201 · function

```
void FLevelSequenceEditorSpawnRegister::SetSequencer(const TSharedPtr<ISequencer> & Sequencer)
```

Выполняет присваивание WeakSequencer из Sequencer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 201–204

```
203 Записывает в WeakSequencer значение Sequencer
```

<a id="sym-507890"></a>

## FLevelSequenceEditorSpawnRegister::HandleActorSelectionChanged

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorSpawnRegister.cpp, строка 210 · function

```
void FLevelSequenceEditorSpawnRegister::HandleActorSelectionChanged(const TArray<UObject * > & NewSelection,bool bForceRefresh)
```

AST · строки 210–216

```
212 Если (bShouldClearSelectionCache)
214   Вызывает SelectedSpawnedObjects.Reset()
```

<a id="sym-507891"></a>

## FLevelSequenceEditorSpawnRegister::OnObjectsReplaced

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorSpawnRegister.cpp, строка 218 · function

```
void FLevelSequenceEditorSpawnRegister::OnObjectsReplaced(const TMap<UObject *,UObject * > & OldToNewInstanceMap)
```

AST · строки 218–242

```
220 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
221 Если (!Sequencer.IsValid())
223   Завершает вызов без значения
226 Перебор — for (auto& Pair : Register)
228   Объявляет — TWeakObjectPtr<>& WeakObject = Pair.Value.Object;
229   Объявляет — UObject* SpawnedObject = WeakObject.Get();
230   Если (UObject* NewObject = OldToNewInstanceMap.FindRef(SpawnedObject))
233     Записывает в WeakObject значение NewObject
236     Вызывает NewObject->SetFlags(RF_Transient)
239     Вызывает Sequencer->GetEvaluationState()->Invalidate(Pair.Key.BindingId, Pair.Key.TemplateID)
```

<a id="sym-507892"></a>

## FLevelSequenceEditorSpawnRegister::OnObjectModified

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorSpawnRegister.cpp, строка 244 · function

```
void FLevelSequenceEditorSpawnRegister::OnObjectModified(UObject * ModifiedObject)
```

AST · строки 244–285

```
248 Если (GIsReinstancing || GIsGCingAfterBlueprintCompile || bIsEngineCollectingGarbage)
250   Завершает вызов без значения
256 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
257 Если (!Sequencer.IsValid() || Sequencer->IsEvaluating())
259   Завершает вызов без значения
262 Объявляет — FTrackedObjectState* TrackedState = TrackedObjects.Find(ModifiedObject);
263 Цикл с условием — while (!TrackedState && ModifiedObject)
265   Записывает в TrackedState значение TrackedObjects.Find(ModifiedObject)
266   Записывает в ModifiedObject значение ModifiedObject->GetOuter()
274 Если (TrackedState && !bCleaningUp)
276   Записывает в TrackedState->bHasBeenModified значение true
278   Объявляет — UMovieSceneSequence* OwningSequence = Sequencer->GetEvaluationTemplate().GetSequence(TrackedState->TemplateID);
279   Если (OwningSequence)
281     Вызывает OwningSequence->MarkPackageDirty()
282     Вызывает SequencesWithModifiedObjects.Add(OwningSequence)
```

<a id="sym-507893"></a>

## FLevelSequenceEditorSpawnRegister::OnPreObjectSaved

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorSpawnRegister.cpp, строка 287 · function

```
void FLevelSequenceEditorSpawnRegister::OnPreObjectSaved(UObject * Object,FObjectPreSaveContext SaveContext)
```

AST · строки 287–313

```
289 Объявляет — UMovieSceneSequence* SequenceBeingSaved = Cast<UMovieSceneSequence>(Object);
290 Если (SequenceBeingSaved && SequencesWithModifiedObjects.Contains(SequenceBeingSaved))
292   Объявляет — UMovieScene* MovieSceneBeingSaved = SequenceBeingSaved->GetMovieScene();
297   Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
299   Если (Sequencer.IsValid())
301     Перебор — for (const TTuple<FObjectKey, FTrackedObjectState>& Pair : TrackedObjects)
303       Объявляет — UObject* SpawnedObject = Pair.Key.ResolveObjectPtr();
304       Объявляет — UMovieSceneSequence* ThisSequence = Sequencer->GetEvaluationTemplate().GetSequence(Pair.Value.TemplateID);
306       Если (SpawnedObject && ThisSequence == SequenceBeingSaved)
308         Вызывает SaveDefaultSpawnableStateImpl(Pair.Value.ObjectBindingID, Pair.Value.BindingIndex, ThisSequence, SpawnedObject, Sequencer->GetSharedPlaybackState())
```

<a id="sym-507894"></a>

## FLevelSequenceEditorSpawnRegister::CreateNewSpawnableType

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorSpawnRegister.cpp, строка 317 · function

```
TValueOrError<FNewSpawnable,FText> FLevelSequenceEditorSpawnRegister::CreateNewSpawnableType(UObject & SourceObject,UMovieScene & OwnerMovieScene,UActorFactory * ActorFactory)
```

AST · строки 317–329

```
319 Перебор — for (TSharedPtr<IMovieSceneObjectSpawner> MovieSceneObjectSpawner : MovieSceneObjectSpawners)
321   Объявляет — TValueOrError<FNewSpawnable, FText> Result = MovieSceneObjectSpawner->CreateNewSpawnableType(SourceObject, OwnerMovieScene, ActorFactory);
322   Если (Result.IsValid())
324     Возвращает Result
328 Возвращает MakeError(LOCTEXT("NoSpawnerFound", "No spawner found to create new spawnable type"))
```

<a id="sym-507895"></a>

## FLevelSequenceEditorSpawnRegister::SetupDefaultsForSpawnable

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorSpawnRegister.cpp, строка 331 · function

```
void FLevelSequenceEditorSpawnRegister::SetupDefaultsForSpawnable(UObject * SpawnedObject,const FGuid & Guid,const TOptional<FTransformData> & TransformData,TSharedRef<ISequencer> Sequencer,USequencerSettings * Settings)
```

AST · строки 331–341

```
333 Перебор — for (TSharedPtr<IMovieSceneObjectSpawner> MovieSceneObjectSpawner : MovieSceneObjectSpawners)
335   Если (MovieSceneObjectSpawner->CanSetupDefaultsForSpawnable(SpawnedObject))
337     Вызывает MovieSceneObjectSpawner->SetupDefaultsForSpawnable(SpawnedObject, Guid, TransformData, Sequencer, Settings)
338     Завершает вызов без значения
```

<a id="sym-507896"></a>

## FLevelSequenceEditorSpawnRegister::HandleConvertPossessableToSpawnable

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorSpawnRegister.cpp, строка 343 · function

```
void FLevelSequenceEditorSpawnRegister::HandleConvertPossessableToSpawnable(UObject * OldObject,TSharedRef<const FSharedPlaybackState> SharedPlaybackState,TOptional<FTransformData> & OutTransformData)
```

AST · строки 343–368

```
347 Объявляет — AActor* OldActor = Cast<AActor>(OldObject);
348 Если (OldActor)
350   Если (OldActor->GetRootComponent())
352     Вызывает OutTransformData.Emplace()
353     Записывает в OutTransformData->Translation значение OldActor->GetRootComponent()->GetRelativeLocation()
354     Записывает в OutTransformData->Rotation значение OldActor->GetRootComponent()->GetRelativeRotation()
355     Записывает в OutTransformData->Scale значение OldActor->GetRootComponent()->GetRelativeScale3D()
358   Вызывает GEditor->SelectActor(OldActor, false, true)
359   Объявляет — UObject* PlaybackContext = SharedPlaybackState->GetPlaybackContext();
360   Объявляет — UWorld* World = PlaybackContext ? PlaybackContext->GetWorld() : nullptr;
361   Если (World)
363     Вызывает World->EditorDestroyActor(OldActor, true)
365     Вызывает GEditor->BroadcastLevelActorListChanged()
```

<a id="sym-507897"></a>

## FLevelSequenceEditorSpawnRegister::CanConvertSpawnableToPossessable

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorSpawnRegister.cpp, строка 370 · function

```
bool FLevelSequenceEditorSpawnRegister::CanConvertSpawnableToPossessable(FMovieSceneSpawnable & Spawnable) const
```

AST · строки 370–383

```
372 Перебор — for (TSharedPtr<IMovieSceneObjectSpawner> MovieSceneObjectSpawner : MovieSceneObjectSpawners)
374   Объявляет — UObject* ObjectTemplate = Spawnable.GetObjectTemplate();
376   Если (ObjectTemplate && ObjectTemplate->IsA(MovieSceneObjectSpawner->GetSupportedTemplateType()))
378     Возвращает MovieSceneObjectSpawner->CanConvertSpawnableToPossessable(Spawnable)
382 Возвращает false
```

<a id="sym-507898"></a>

## FLevelSequenceEditorSpawnRegister::UpdateIsEngineCollectingGarbage

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequenceEditorSpawnRegister.cpp, строка 387 · function

```
void FLevelSequenceEditorSpawnRegister::UpdateIsEngineCollectingGarbage(bool bIsCollectingGarbage)
```

Выполняет присваивание bIsEngineCollectingGarbage из bIsCollectingGarbage. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 387–390

```
389 Записывает в bIsEngineCollectingGarbage значение bIsCollectingGarbage
```

<a id="sym-507899"></a>

## SLevelSequenceContextPicker::DECLARE_DELEGATE_TwoParams

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequencePlaybackContext.cpp, строка 32 · prototype

```
SLevelSequenceContextPicker::DECLARE_DELEGATE_TwoParams(FOnSetPlaybackContextAndClient,UWorld *,IMovieScenePlaybackClient *)
```

Явное объявление · строки 32–32

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSetPlaybackContextAndClient,UWorld *,IMovieScenePlaybackClient *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-507900"></a>

## SLevelSequenceContextPicker::SLATE_BEGIN_ARGS

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequencePlaybackContext.cpp, строка 34 · function

```
SLevelSequenceContextPicker::SLATE_BEGIN_ARGS(SLevelSequenceContextPicker)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-507901"></a>

## SLevelSequenceContextPicker::SLATE_ATTRIBUTE

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequencePlaybackContext.cpp, строка 37 · prototype

```
SLevelSequenceContextPicker::SLATE_ATTRIBUTE(ULevelSequence *,Owner)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Attribute for retrieving the bound level sequence
```

<a id="sym-507902"></a>

## SLevelSequenceContextPicker::BuildWorldPickerMenu

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequencePlaybackContext.cpp, строка 51 · prototype

```
TSharedRef<SWidget> SLevelSequenceContextPicker::BuildWorldPickerMenu()
```

[Разбор связанной реализации](symbols-0508.md#sym-507934)

<a id="sym-507903"></a>

## SLevelSequenceContextPicker::GetContextAndClientDescription

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequencePlaybackContext.cpp, строка 53 · prototype

```
FText SLevelSequenceContextPicker::GetContextAndClientDescription(const UWorld * Context,const IMovieScenePlaybackClient * Client)
```

[Разбор связанной реализации](symbols-0508.md#sym-507932)

<a id="sym-507904"></a>

## SLevelSequenceContextPicker::GetWorldDescription

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequencePlaybackContext.cpp, строка 54 · prototype

```
FText SLevelSequenceContextPicker::GetWorldDescription(const UWorld * World)
```

[Разбор связанной реализации](symbols-0508.md#sym-507933)

<a id="sym-507905"></a>

## SLevelSequenceContextPicker::GetCurrentContextAndClientText

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequencePlaybackContext.cpp, строка 56 · function

```
FText SLevelSequenceContextPicker::GetCurrentContextAndClientText() const
```

AST · строки 56–61

```
58 Объявляет — const FContextAndClient CurrentContextAndClient = PlaybackContextAndClientAttribute.Get();
59 Вызывает check(CurrentContextAndClient.Key)
60 Возвращает GetContextAndClientDescription(CurrentContextAndClient.Key, CurrentContextAndClient.Value)
```

<a id="sym-507906"></a>

## SLevelSequenceContextPicker::GetBorderBrush

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequencePlaybackContext.cpp, строка 63 · function

```
const FSlateBrush * SLevelSequenceContextPicker::GetBorderBrush() const
```

AST · строки 63–76

```
65 Объявляет — const UWorld* CurrentWorld = PlaybackContextAndClientAttribute.Get().Key;
66 Вызывает check(CurrentWorld)
68 Если (CurrentWorld->WorldType == EWorldType::PIE)
70   Возвращает GEditor->bIsSimulatingInEditor ? FAppStyle::GetBrush("LevelViewport.StartingSimulateBorder") : FAppStyle::GetBrush("LevelViewport.StartingPlayInEditorBorder")
72 Иначе
74   Возвращает FStyleDefaults::GetNoBrush()
```

<a id="sym-507907"></a>

## SLevelSequenceContextPicker::ToggleAutoPIE

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequencePlaybackContext.cpp, строка 78 · function

```
void SLevelSequenceContextPicker::ToggleAutoPIE() const
```

AST · строки 78–85

```
80 Объявляет — ULevelSequenceEditorSettings* Settings = GetMutableDefault<ULevelSequenceEditorSettings>();
81 Записывает в Settings->bAutoBindToPIE значение !Settings->bAutoBindToPIE
82 Вызывает Settings->SaveConfig()
84 Вызывает OnSetPlaybackContextAndClientEvent.ExecuteIfBound(nullptr, nullptr)
```

<a id="sym-507908"></a>

## SLevelSequenceContextPicker::IsAutoPIEChecked

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequencePlaybackContext.cpp, строка 87 · function

```
bool SLevelSequenceContextPicker::IsAutoPIEChecked() const
```

AST · строки 87–90

```
89 Возвращает GetDefault<ULevelSequenceEditorSettings>()->bAutoBindToPIE
```

<a id="sym-507909"></a>

## SLevelSequenceContextPicker::ToggleAutoSimulate

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequencePlaybackContext.cpp, строка 92 · function

```
void SLevelSequenceContextPicker::ToggleAutoSimulate() const
```

AST · строки 92–99

```
94 Объявляет — ULevelSequenceEditorSettings* Settings = GetMutableDefault<ULevelSequenceEditorSettings>();
95 Записывает в Settings->bAutoBindToSimulate значение !Settings->bAutoBindToSimulate
96 Вызывает Settings->SaveConfig()
98 Вызывает OnSetPlaybackContextAndClientEvent.ExecuteIfBound(nullptr, nullptr)
```

<a id="sym-507910"></a>

## SLevelSequenceContextPicker::IsAutoSimulateChecked

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequencePlaybackContext.cpp, строка 101 · function

```
bool SLevelSequenceContextPicker::IsAutoSimulateChecked() const
```

AST · строки 101–104

```
103 Возвращает GetDefault<ULevelSequenceEditorSettings>()->bAutoBindToSimulate
```

<a id="sym-507911"></a>

## SLevelSequenceContextPicker::OnSetPlaybackContextAndClient

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequencePlaybackContext.cpp, строка 106 · function

```
void SLevelSequenceContextPicker::OnSetPlaybackContextAndClient(TWeakObjectPtr<UWorld> InContext,TWeakInterfacePtr<IMovieScenePlaybackClient> InClient)
```

AST · строки 106–113

```
108 Если (UWorld* NewContext = InContext.Get())
110   Объявляет — IMovieScenePlaybackClient* NewClient = InClient.Get();
111   Вызывает OnSetPlaybackContextAndClientEvent.ExecuteIfBound(NewContext, NewClient)
```

<a id="sym-507912"></a>

## SLevelSequenceContextPicker::IsCurrentPlaybackContextAndClient

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequencePlaybackContext.cpp, строка 115 · function

```
bool SLevelSequenceContextPicker::IsCurrentPlaybackContextAndClient(TWeakObjectPtr<UWorld> InContext,TWeakInterfacePtr<IMovieScenePlaybackClient> InClient)
```

AST · строки 115–119

```
117 Объявляет — FContextAndClient ContextAndClient = PlaybackContextAndClientAttribute.Get();
118 Возвращает (InContext == ContextAndClient.Key && InClient == ContextAndClient.Value)
```

<a id="sym-507913"></a>

## UE::MovieScene::FindPlaybackClientActors

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequencePlaybackContext.cpp, строка 135 · function

```
void UE::MovieScene::FindPlaybackClientActors(const UWorld * InWorld,const ULevelSequence * InLevelSequence,TArray<IMovieScenePlaybackClient * > & OutClients)
```

AST · строки 135–161

```
137 Если (!InWorld)
139   Завершает вызов без значения
142 Объявляет — ULevelInstanceSubsystem* LevelInstanceSubsystem = InWorld->GetSubsystem<ULevelInstanceSubsystem>();
144 Перебор — for (const ULevel* Level : InWorld->GetLevels())
146   Объявляет — ILevelInstanceInterface* LevelInstance = LevelInstanceSubsystem ? LevelInstanceSubsystem->GetOwningLevelInstance(Level) : nullptr;
147   Если (LevelInstance && !LevelInstance->IsEditing())
149     Переходит к следующей итерации — continue;
152   Перебор — for (AActor* Actor : Level->Actors)
154     Объявляет — IMovieScenePlaybackClient* PlaybackClient = Cast<IMovieScenePlaybackClient>(Actor);
155     Если (InLevelSequence && PlaybackClient && PlaybackClient->CanPreview(*InLevelSequence))
157       Вызывает OutClients.Add(PlaybackClient)
```

<a id="sym-507914"></a>

## FLevelSequencePlaybackContext::FLevelSequencePlaybackContext

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequencePlaybackContext.cpp, строка 166 · function

```
FLevelSequencePlaybackContext::FLevelSequencePlaybackContext(ULevelSequence * InLevelSequence)
```

AST · строки 166–181

```
167 Инициализирует — : LevelSequence(InLevelSequence)
169 Вызывает FEditorDelegates::MapChange.AddRaw(this, &FLevelSequencePlaybackContext::OnMapChange)
170 Вызывает FEditorDelegates::PreBeginPIE.AddRaw(this, &FLevelSequencePlaybackContext::OnPieEvent)
171 Вызывает FEditorDelegates::BeginPIE.AddRaw(this, &FLevelSequencePlaybackContext::OnPieEvent)
172 Вызывает FEditorDelegates::PostPIEStarted.AddRaw(this, &FLevelSequencePlaybackContext::OnPieEvent)
173 Вызывает FEditorDelegates::PrePIEEnded.AddRaw(this, &FLevelSequencePlaybackContext::OnPieEvent)
174 Вызывает FEditorDelegates::EndPIE.AddRaw(this, &FLevelSequencePlaybackContext::OnPieEvent)
176 Если (GEngine)
178   Вызывает GEngine->OnWorldAdded().AddRaw(this, &FLevelSequencePlaybackContext::OnWorldListChanged)
179   Вызывает GEngine->OnWorldDestroyed().AddRaw(this, &FLevelSequencePlaybackContext::OnWorldListChanged)
```

<a id="sym-507915"></a>

## FLevelSequencePlaybackContext::~FLevelSequencePlaybackContext

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequencePlaybackContext.cpp, строка 183 · function

```
FLevelSequencePlaybackContext::~FLevelSequencePlaybackContext()
```

AST · строки 183–197

```
185 Вызывает FEditorDelegates::MapChange.RemoveAll(this)
186 Вызывает FEditorDelegates::PreBeginPIE.RemoveAll(this)
187 Вызывает FEditorDelegates::BeginPIE.RemoveAll(this)
188 Вызывает FEditorDelegates::PostPIEStarted.RemoveAll(this)
189 Вызывает FEditorDelegates::PrePIEEnded.RemoveAll(this)
190 Вызывает FEditorDelegates::EndPIE.RemoveAll(this)
192 Если (GEngine)
194   Вызывает GEngine->OnWorldAdded().RemoveAll(this)
195   Вызывает GEngine->OnWorldDestroyed().RemoveAll(this)
```

<a id="sym-507916"></a>

## FLevelSequencePlaybackContext::OnPieEvent

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequencePlaybackContext.cpp, строка 199 · function

```
void FLevelSequencePlaybackContext::OnPieEvent(bool)
```

Выполняет присваивание WeakCurrentContext из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 199–202

```
201 Записывает в WeakCurrentContext значение nullptr
```

<a id="sym-507917"></a>

## FLevelSequencePlaybackContext::OnMapChange

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequencePlaybackContext.cpp, строка 204 · function

```
void FLevelSequencePlaybackContext::OnMapChange(uint32)
```

Выполняет присваивание WeakCurrentContext из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 204–207

```
206 Записывает в WeakCurrentContext значение nullptr
```

<a id="sym-507918"></a>

## FLevelSequencePlaybackContext::OnWorldListChanged

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequencePlaybackContext.cpp, строка 209 · function

```
void FLevelSequencePlaybackContext::OnWorldListChanged(UWorld *)
```

Выполняет присваивание WeakCurrentContext из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 209–212

```
211 Записывает в WeakCurrentContext значение nullptr
```

<a id="sym-507919"></a>

## FLevelSequencePlaybackContext::GetLevelSequence

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequencePlaybackContext.cpp, строка 214 · function

```
ULevelSequence * FLevelSequencePlaybackContext::GetLevelSequence() const
```

Возвращает результат LevelSequence.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–217

```
216 Возвращает LevelSequence.Get()
```

<a id="sym-507920"></a>

## FLevelSequencePlaybackContext::GetPlaybackContext

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequencePlaybackContext.cpp, строка 219 · function

```
UObject * FLevelSequencePlaybackContext::GetPlaybackContext() const
```

AST · строки 219–229

```
221 Вызывает UpdateCachedContextAndClient()
223 Если (UObject* Client = GetPlaybackClientAsUObject())
225   Возвращает Client
228 Возвращает WeakCurrentContext.Get()
```

<a id="sym-507921"></a>

## FLevelSequencePlaybackContext::GetPlaybackContextAsObject

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequencePlaybackContext.cpp, строка 231 · function

```
UObject * FLevelSequencePlaybackContext::GetPlaybackContextAsObject() const
```

Возвращает результат GetPlaybackContext без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–234

```
233 Возвращает GetPlaybackContext()
```

<a id="sym-507922"></a>

## FLevelSequencePlaybackContext::GetPlaybackClientAsUObject

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequencePlaybackContext.cpp, строка 236 · function

```
UObject * FLevelSequencePlaybackContext::GetPlaybackClientAsUObject() const
```

AST · строки 236–240

```
238 Вызывает UpdateCachedContextAndClient()
239 Возвращает WeakCurrentClient.GetObject()
```

<a id="sym-507923"></a>

## FLevelSequencePlaybackContext::GetPlaybackClient

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequencePlaybackContext.cpp, строка 242 · function

```
ALevelSequenceActor * FLevelSequencePlaybackContext::GetPlaybackClient() const
```

AST · строки 242–245

```
244 Возвращает Cast<ALevelSequenceActor>(GetPlaybackClientAsUObject())
```

<a id="sym-507924"></a>

## FLevelSequencePlaybackContext::GetPlaybackClientAsInterface

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequencePlaybackContext.cpp, строка 247 · function

```
IMovieScenePlaybackClient * FLevelSequencePlaybackContext::GetPlaybackClientAsInterface() const
```

AST · строки 247–251

```
249 Вызывает UpdateCachedContextAndClient()
250 Возвращает WeakCurrentClient.Get()
```

<a id="sym-507925"></a>

## FLevelSequencePlaybackContext::GetEventContexts

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequencePlaybackContext.cpp, строка 253 · function

```
TArray<UObject * > FLevelSequencePlaybackContext::GetEventContexts() const
```

AST · строки 253–264

```
255 Объявляет — TArray<UObject*> Contexts;
256 Если (UObject* PlaybackContext = GetPlaybackContext())
258   Если (UWorld* ContextWorld = PlaybackContext->GetWorld())
260     Вызывает ULevelSequencePlayer::GetEventContexts(*ContextWorld, Contexts)
263 Возвращает Contexts
```

<a id="sym-507926"></a>

## FLevelSequencePlaybackContext::OverrideWith

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequencePlaybackContext.cpp, строка 266 · function

```
void FLevelSequencePlaybackContext::OverrideWith(UWorld * InNewContext,IMovieScenePlaybackClient * InNewClient)
```

AST · строки 266–271

```
269 Записывает в WeakCurrentContext значение InNewContext
270 Записывает в WeakCurrentClient значение InNewClient
```

<a id="sym-507927"></a>

## FLevelSequencePlaybackContext::BuildWorldPickerCombo

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequencePlaybackContext.cpp, строка 273 · function

```
TSharedRef<SWidget> FLevelSequencePlaybackContext::BuildWorldPickerCombo()
```

AST · строки 273–279

```
275 Возвращает SNew(SLevelSequenceContextPicker) .Owner(this, &FLevelSequencePlaybackContext::GetLevelSequence) .OnGetPlaybackContextAndClient(this, &FLevelSequencePlaybackContext::GetPlaybackContextAndClient) .OnSetPlaybackContextAndClient(this, &FLevelSequencePlaybackContext::OverrideWith)
```

<a id="sym-507928"></a>

## FLevelSequencePlaybackContext::ComputePlaybackContextAndClient

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequencePlaybackContext.cpp, строка 281 · function

```
FLevelSequencePlaybackContext::FContextAndClient FLevelSequencePlaybackContext::ComputePlaybackContextAndClient(const ULevelSequence * InLevelSequence)
```

AST · строки 281–341

```
283 Объявляет — const ULevelSequenceEditorSettings* Settings = GetDefault<ULevelSequenceEditorSettings>();
284 Объявляет — IMovieSceneCaptureDialogModule* CaptureDialogModule = FModuleManager::GetModulePtr<IMovieSceneCaptureDialogModule>("MovieSceneCaptureDialog");
288 Объявляет — bool bAllowPlaybackContextBinding = true;
289 Объявляет — ILevelSequenceEditorModule* LevelSequenceEditorModule = FModuleManager::GetModulePtr<ILevelSequenceEditorModule>("LevelSequenceEditor");
290 Если (LevelSequenceEditorModule)
292   Вызывает LevelSequenceEditorModule->OnComputePlaybackContext().Broadcast(bAllowPlaybackContextBinding)
295 Объявляет — UWorld* RecordingWorld = CaptureDialogModule ? CaptureDialogModule->GetCurrentlyRecordingWorld() : nullptr;
298 Объявляет — const bool bIsSimulatingInEditor = GEditor && GEditor->bIsSimulatingInEditor;
299 Объявляет — const bool bIsPIEValid = (!bIsSimulatingInEditor && Settings->bAutoBindToPIE) || ( bIsSimulatingInEditor && Settings->bAutoBindToSimulate);
301 Объявляет — UWorld* EditorWorld = nullptr;
304 Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
306   Если (Context.WorldType == EWorldType::PIE)
308     Объявляет — UWorld* ThisWorld = Context.World();
309     Объявляет — const bool bIsServerWorld = (ThisWorld && ThisWorld->GetNetDriver() && ThisWorld->GetNetDriver()->IsServer());
310     Если (bIsPIEValid && bAllowPlaybackContextBinding && RecordingWorld != ThisWorld && !bIsServerWorld)
312       Объявляет — TArray<IMovieScenePlaybackClient*> PlaybackClients;
313       Вызывает UE::MovieScene::FindPlaybackClientActors(ThisWorld, InLevelSequence, PlaybackClients)
314       Возвращает FContextAndClient(ThisWorld, (PlaybackClients.Num() > 0 ? PlaybackClients[0] : nullptr))
317   Иначе
317     Если (Context.WorldType == EWorldType::Editor)
319       Записывает в EditorWorld значение Context.World()
323 Если (ensure(EditorWorld))
326   Цикл — for (FSelectionIterator It(GEditor->GetSelectedActorIterator()); It; ++It)
328     Если (IMovieScenePlaybackClient* Client = Cast<IMovieScenePlaybackClient>(*It))
330       Возвращает FContextAndClient(EditorWorld, Client)
335   Объявляет — TArray<IMovieScenePlaybackClient*> PlaybackClients;
336   Вызывает UE::MovieScene::FindPlaybackClientActors(EditorWorld, InLevelSequence, PlaybackClients)
337   Возвращает FContextAndClient(EditorWorld, (PlaybackClients.Num() > 0 ? PlaybackClients[0] : nullptr))
340 Возвращает FContextAndClient(nullptr, nullptr)
```

<a id="sym-507929"></a>

## FLevelSequencePlaybackContext::UpdateCachedContextAndClient

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequencePlaybackContext.cpp, строка 343 · function

```
void FLevelSequencePlaybackContext::UpdateCachedContextAndClient() const
```

AST · строки 343–354

```
345 Если (WeakCurrentContext.Get() != nullptr)
347   Завершает вызов без значения
350 Объявляет — FContextAndClient ContextAndClient = ComputePlaybackContextAndClient(LevelSequence.Get());
351 Вызывает check(ContextAndClient.Key)
352 Записывает в WeakCurrentContext значение ContextAndClient.Key
353 Записывает в WeakCurrentClient значение ContextAndClient.Value
```

<a id="sym-507930"></a>

## FLevelSequencePlaybackContext::GetPlaybackContextAndClient

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequencePlaybackContext.cpp, строка 356 · function

```
FLevelSequencePlaybackContext::FContextAndClient FLevelSequencePlaybackContext::GetPlaybackContextAndClient() const
```

AST · строки 356–360

```
358 Вызывает UpdateCachedContextAndClient()
359 Возвращает FContextAndClient(WeakCurrentContext.Get(), WeakCurrentClient.Get())
```

<a id="sym-507931"></a>

## SLevelSequenceContextPicker::Construct

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequencePlaybackContext.cpp, строка 362 · function

```
void SLevelSequenceContextPicker::Construct(const FArguments & InArgs)
```

AST · строки 362–393

```
364 Записывает в OwnerAttribute значение InArgs._Owner
365 Записывает в PlaybackContextAndClientAttribute значение InArgs._OnGetPlaybackContextAndClient
366 Записывает в OnSetPlaybackContextAndClientEvent значение InArgs._OnSetPlaybackContextAndClient
368 Вызывает check(OwnerAttribute.IsSet())
369 Вызывает check(PlaybackContextAndClientAttribute.IsSet())
370 Вызывает check(OnSetPlaybackContextAndClientEvent.IsBound())
372 Операция — ChildSlot .Padding(0.0f) [ SNew(SBorder) .BorderImage(this, &SLevelSequenceContextPicker::GetBorderBrush) .Padding(FMargin(4.f, 0.f)) [ SNew(SComboButton) .ContentPadding(0) .ForegroundColor(FSlateColor::UseForeground()) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButton") .OnGetMenuContent(this, &SLevelSequenceContextPicker::BuildWorldPickerMenu) .ToolTipText(FText::Format(LOCTEXT("WorldPickerTextFomrat", "'{0}': The world context and playback client that sequencer should be bound to, and playback within."), GetCurrentContextAndClientText())) .ButtonContent() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.World")) ] ] ]
```

<a id="sym-507932"></a>

## SLevelSequenceContextPicker::GetContextAndClientDescription

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequencePlaybackContext.cpp, строка 395 · function

```
FText SLevelSequenceContextPicker::GetContextAndClientDescription(const UWorld * Context,const IMovieScenePlaybackClient * Client)
```

AST · строки 395–413

```
397 Объявляет — const FText WorldDescription = GetWorldDescription(Context);
398 Если (Client)
400   Объявляет — const AActor* ClientActor = Cast<AActor>(Client);
401   Объявляет — const FString ClientName = ClientActor ? ClientActor->GetActorNameOrLabel() : GetNameSafe(Cast<UObject>(Client));
402   Возвращает FText::Format( LOCTEXT("PlaybackContextDescription", "{0} ({1})"), WorldDescription, FText::FromString(ClientName))
407 Иначе
409   Возвращает FText::Format( LOCTEXT("PlaybackContextDescriptionNoActor", "{0} (no actor)"), WorldDescription)
```

<a id="sym-507933"></a>

## SLevelSequenceContextPicker::GetWorldDescription

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequencePlaybackContext.cpp, строка 415 · function

```
FText SLevelSequenceContextPicker::GetWorldDescription(const UWorld * World)
```

AST · строки 415–442

```
417 Объявляет — FText PostFix;
418 Если (World->WorldType == EWorldType::PIE)
420   Выбор ветви — switch(World->GetNetMode())
422     Ветка NM_Client
423       Записывает в PostFix значение FText::Format(LOCTEXT("ClientPostfixFormat", " (Client {0})"), FText::AsNumber(World->GetOutermost()->GetPIEInstanceID() - 1))
424       Выходит из ближайшего цикла или switch — break;
425     Ветка NM_DedicatedServer
426     Ветка NM_ListenServer
427       Записывает в PostFix значение LOCTEXT("ServerPostfix", " (Server)")
428       Выходит из ближайшего цикла или switch — break;
429     Ветка NM_Standalone
430       Записывает в PostFix значение GEditor->bIsSimulatingInEditor ? LOCTEXT("SimulateInEditorPostfix", " (Simulate)") : LOCTEXT("PlayInEditorPostfix", " (PIE)")
431       Выходит из ближайшего цикла или switch — break;
432     Ветка default
433       Выходит из ближайшего цикла или switch — break;
436 Иначе
436   Если (World->WorldType == EWorldType::Editor)
438     Записывает в PostFix значение LOCTEXT("EditorPostfix", " (Editor)")
441 Возвращает FText::Format(LOCTEXT("WorldFormat", "{0}{1}"), FText::FromString(World->GetFName().GetPlainNameString()), PostFix)
```

<a id="sym-507934"></a>

## SLevelSequenceContextPicker::BuildWorldPickerMenu

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/LevelSequencePlaybackContext.cpp, строка 444 · function

```
TSharedRef<SWidget> SLevelSequenceContextPicker::BuildWorldPickerMenu()
```

AST · строки 444–548

```
446 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
448 Объявляет — ULevelSequence* LevelSequence = OwnerAttribute.Get();
450 Объявляет — const ULevelSequenceEditorSettings* Settings = GetDefault<ULevelSequenceEditorSettings>();
451 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("ActorsHeader", "Actors"))
453 Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
455   Объявляет — UWorld* World = Context.World();
456   Если (World == nullptr || (Context.WorldType != EWorldType::PIE && Context.WorldType != EWorldType::Editor))
458     Переходит к следующей итерации — continue;
461   Объявляет — bool bFoundClients = false;
462   Если (LevelSequence)
464     Объявляет — TArray<IMovieScenePlaybackClient*> PlaybackClients;
465     Вызывает UE::MovieScene::FindPlaybackClientActors(World, LevelSequence, PlaybackClients)
466     Записывает в bFoundClients значение PlaybackClients.Num() > 0
468     Перебор — for (IMovieScenePlaybackClient* PlaybackClient : PlaybackClients)
470       Вызывает MenuBuilder.AddMenuEntry( GetContextAndClientDescription(World, PlaybackClient), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateSP( this, &SLevelSequenceContextPicker::OnSetPlaybackContextAndClient, MakeWeakObjectPtr(World), TWeakInterfacePtr<IMovieScenePlaybackClient>(PlaybackClient)), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SLevelSequenceContextPicker::IsCurrentPlaybackContextAndClient, MakeWeakObjectPtr(World), TWeakInterfacePtr<IMovieScenePlaybackClient>(PlaybackClient)) ), NAME_None, EUserInterfaceActionType::RadioButton )
491   Если (!bFoundClients)
493     Вызывает MenuBuilder.AddMenuEntry( GetContextAndClientDescription(World, nullptr), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateSP( this, &SLevelSequenceContextPicker::OnSetPlaybackContextAndClient, MakeWeakObjectPtr(World), TWeakInterfacePtr<IMovieScenePlaybackClient>()), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SLevelSequenceContextPicker::IsCurrentPlaybackContextAndClient, MakeWeakObjectPtr(World), TWeakInterfacePtr<IMovieScenePlaybackClient>()) ), NAME_None, EUserInterfaceActionType::RadioButton )
514 Вызывает MenuBuilder.EndSection()
517 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("OptionsHeader", "Options"))
519 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AutoBindPIE_Label", "Auto Bind to PIE"), LOCTEXT("AutoBindPIE_Tip", "Automatically binds an active Sequencer window to the current PIE world, if available."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SLevelSequenceContextPicker::ToggleAutoPIE), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SLevelSequenceContextPicker::IsAutoPIEChecked) ), NAME_None, EUserInterfaceActionType::ToggleButton )
532 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AutoBindSimulate_Label", "Auto Bind to Simulate"), LOCTEXT("AutoBindSimulate_Tip", "Automatically binds an active Sequencer window to the current Simulate world, if available."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SLevelSequenceContextPicker::ToggleAutoSimulate), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SLevelSequenceContextPicker::IsAutoSimulateChecked) ), NAME_None, EUserInterfaceActionType::ToggleButton )
545 Вызывает MenuBuilder.EndSection()
547 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-507935"></a>

## FMovieSceneSequenceEditor_LevelSequence::CanCreateEvents

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/MovieSceneSequenceEditor_LevelSequence.h, строка 17 · function

```
bool FMovieSceneSequenceEditor_LevelSequence::CanCreateEvents(UMovieSceneSequence * InSequence) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 17–20

```
19 Возвращает true
```

<a id="sym-507936"></a>

## FMovieSceneSequenceEditor_LevelSequence::CanCreateDirectorBlueprint

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/MovieSceneSequenceEditor_LevelSequence.h, строка 22 · function

```
bool FMovieSceneSequenceEditor_LevelSequence::CanCreateDirectorBlueprint(UMovieSceneSequence * Sequence) const
```

AST · строки 22–36

```
24 Ветка препроцессора — #if WITH_EDITOR
25   Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
26   Объявляет — const TSharedPtr<IClassViewerFilter>& GlobalClassFilter = ClassViewerModule.GetGlobalClassViewerFilter();
27   Объявляет — TSharedRef<FClassViewerFilterFuncs> ClassFilterFuncs = ClassViewerModule.CreateFilterFuncs();
28   Объявляет — FClassViewerInitializationOptions ClassViewerOptions = {};
30   Если (GlobalClassFilter.IsValid())
32     Возвращает GlobalClassFilter->IsClassAllowed(ClassViewerOptions, ULevelSequenceDirector::StaticClass(), ClassFilterFuncs)
35 Возвращает true
```

<a id="sym-507937"></a>

## FMovieSceneSequenceEditor_LevelSequence::GetBlueprintForSequence

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/MovieSceneSequenceEditor_LevelSequence.h, строка 38 · function

```
UBlueprint * FMovieSceneSequenceEditor_LevelSequence::GetBlueprintForSequence(UMovieSceneSequence * InSequence) const
```

AST · строки 38–42

```
40 Объявляет — ULevelSequence* LevelSequence = CastChecked<ULevelSequence>(InSequence);
41 Возвращает LevelSequence->GetDirectorBlueprint()
```

<a id="sym-507938"></a>

## FMovieSceneSequenceEditor_LevelSequence::CreateBlueprintForSequence

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Misc/MovieSceneSequenceEditor_LevelSequence.h, строка 44 · function

```
UBlueprint * FMovieSceneSequenceEditor_LevelSequence::CreateBlueprintForSequence(UMovieSceneSequence * InSequence) const
```

AST · строки 44–59

```
46 Объявляет — UBlueprint* Blueprint = GetBlueprintForSequence(InSequence);
47 Если (!ensureMsgf(!Blueprint, TEXT("Should not call CreateBlueprintForSequence when one already exists")))
49   Возвращает Blueprint
52 Объявляет — ULevelSequence* LevelSequence = CastChecked<ULevelSequence>(InSequence);
54 Записывает в Blueprint значение FKismetEditorUtilities::CreateBlueprint(ULevelSequenceDirector::StaticClass(), InSequence, FName(*LevelSequence->GetDirectorBlueprintName()), BPTYPE_Normal, UBlueprint::StaticClass(), UBlueprintGeneratedClass::StaticClass())
55 Вызывает Blueprint->ClearFlags(RF_Standalone)
57 Вызывает LevelSequence->SetDirectorBlueprint(Blueprint)
58 Возвращает Blueprint
```

<a id="sym-507939"></a>

## FLevelSequenceEditorStyle::FLevelSequenceEditorStyle

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Styles/LevelSequenceEditorStyle.h, строка 24 · function

```
FLevelSequenceEditorStyle::FLevelSequenceEditorStyle()
```

AST · строки 24–123

```
25 Инициализирует — : FSlateStyleSet("LevelSequenceEditorStyle")
27 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
28 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
29 Объявляет — const FVector2D Icon40x40(40.0f, 40.0f);
30 Объявляет — const FVector2D Icon48x48(48.0f, 48.0f);
32 Объявляет — const FString ContentDir = IPluginManager::Get().FindPlugin(TEXT("LevelSequenceEditor"))->GetContentDir();
34 Вызывает SetContentRoot(ContentDir)
35 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
38 Вызывает Set("LevelSequenceEditor.Tabs.Sequencer", new IMAGE_BRUSH("icon_tab_sequencer_16x", Icon16x16))
40 Вызывает Set("LevelSequenceEditor.PossessNewActor", new IMAGE_BRUSH_SVG("ActorToSequencer", Icon16x16))
41 Вызывает Set("LevelSequenceEditor.PossessNewActor.Small", new IMAGE_BRUSH_SVG("ActorToSequencer", Icon16x16))
43 Вызывает Set("LevelSequenceEditor.CreateNewLevelSequenceInLevel", new IMAGE_BRUSH_SVG("LevelSequence", Icon16x16))
44 Вызывает Set("LevelSequenceEditor.CreateNewLevelSequenceInLevel.Small", new IMAGE_BRUSH_SVG("LevelSequence", Icon16x16))
46 Вызывает Set("LevelSequenceEditor.CreateNewLevelSequenceWithShotsInLevel", new IMAGE_BRUSH_SVG("LevelSequenceWithShots", Icon16x16))
47 Вызывает Set("LevelSequenceEditor.CreateNewLevelSequenceWithShotsInLevel.Small", new IMAGE_BRUSH_SVG("LevelSequenceWithShots", Icon16x16))
49 Вызывает Set("LevelSequenceEditor.CinematicViewportPlayMarker", new IMAGE_BRUSH("CinematicViewportPlayMarker", FVector2D(11, 6)))
50 Вызывает Set("LevelSequenceEditor.CinematicViewportRangeStart", new BORDER_BRUSH("CinematicViewportRangeStart", FMargin(1.f,.3f,0.f,.6f)))
51 Вызывает Set("LevelSequenceEditor.CinematicViewportRangeEnd", new BORDER_BRUSH("CinematicViewportRangeEnd", FMargin(0.f,.3f,1.f,.6f)))
53 Вызывает Set("LevelSequenceEditor.CinematicViewportTransportRangeKey", new IMAGE_BRUSH("CinematicViewportTransportRangeKey", FVector2D(7.f, 7.f)))
55 Вызывает Set("LevelSequenceEditor.SaveAs", new IMAGE_BRUSH("Icon_Sequencer_SaveAs_48x", Icon48x48))
56 Вызывает Set("LevelSequenceEditor.ImportFBX", new IMAGE_BRUSH("Icon_Sequencer_ImportFBX_48x", Icon48x48))
57 Вызывает Set("LevelSequenceEditor.ExportFBX", new IMAGE_BRUSH("Icon_Sequencer_ExportFBX_48x", Icon48x48))
59 Вызывает Set("LevelSequenceEditor.Flag", new IMAGE_BRUSH_SVG("Flag", Icon16x16))
60 Вызывает Set("LevelSequenceEditor.ThumbsDown", new IMAGE_BRUSH_SVG("ThumbsDown", Icon16x16))
62 Вызывает Set("FilmOverlay.DefaultThumbnail", new IMAGE_BRUSH("DefaultFilmOverlayThumbnail", FVector2D(36, 24)))
64 Вызывает Set("FilmOverlay.Disabled", new IMAGE_BRUSH("FilmOverlay.Disabled", FVector2D(36, 24)))
65 Вызывает Set("FilmOverlay.Grid2x2", new IMAGE_BRUSH("FilmOverlay.2x2Grid", FVector2D(36, 24)))
66 Вызывает Set("FilmOverlay.Grid3x3", new IMAGE_BRUSH("FilmOverlay.3x3Grid", FVector2D(36, 24)))
67 Вызывает Set("FilmOverlay.Crosshair", new IMAGE_BRUSH("FilmOverlay.Crosshair", FVector2D(36, 24)))
68 Вызывает Set("FilmOverlay.Rabatment", new IMAGE_BRUSH("FilmOverlay.Rabatment", FVector2D(36, 24)))
70 Вызывает Set("FilmOverlay.Disabled.Small", new IMAGE_BRUSH_SVG("FilmOverlay.Disabled_16", Icon16x16))
71 Вызывает Set("FilmOverlay.Grid2x2.Small", new IMAGE_BRUSH_SVG("FilmOverlay.2x2Grid_16", Icon16x16))
72 Вызывает Set("FilmOverlay.Grid3x3.Small", new IMAGE_BRUSH_SVG("FilmOverlay.3x3Grid_16", Icon16x16))
73 Вызывает Set("FilmOverlay.Crosshair.Small", new IMAGE_BRUSH_SVG("FilmOverlay.Crosshair_16", Icon16x16))
74 Вызывает Set("FilmOverlay.Rabatment.Small", new IMAGE_BRUSH_SVG("FilmOverlay.Rabatment_16", Icon16x16))
77 Объявляет — const FSlateColor NoGoodCheckedColor(FStyleColors::AccentRed);
78 Объявляет — const FSlateColor NoGoodHoveredColor(NoGoodCheckedColor.UseSubduedForeground());
79 Объявляет — const FSlateColor NoGoodPressedColor(NoGoodCheckedColor.GetSpecifiedColor() * 0.8f);
81 Объявляет — FCheckBoxStyle NoGoodBoxStyle = FCheckBoxStyle() .SetCheckBoxType(ESlateCheckBoxType::ToggleButton) .SetForegroundColor(FLinearColor::White) .SetCheckedForegroundColor(NoGoodCheckedColor) .SetHoveredForegroundColor(NoGoodHoveredColor) .SetPressedForegroundColor(NoGoodPressedColor) .SetCheckedHoveredForegroundColor(NoGoodHoveredColor) .SetCheckedPressedForegroundColor(NoGoodPressedColor) .SetBorderBackgroundColor(FLinearColor::Transparent);
91 Вызывает Set("NoGoodWidget", NoGoodBoxStyle)
93 Объявляет — const FSlateColor FlaggedCheckedColor(FStyleColors::AccentYellow);
94 Объявляет — const FSlateColor FlaggedHoveredColor(FlaggedCheckedColor.UseSubduedForeground());
95 Объявляет — const FSlateColor FlaggedPressedColor(FlaggedCheckedColor.GetSpecifiedColor() * 0.8f);
97 Объявляет — FCheckBoxStyle FlaggedBoxStyle = FCheckBoxStyle() .SetCheckBoxType(ESlateCheckBoxType::ToggleButton) .SetForegroundColor(FLinearColor::White) .SetCheckedForegroundColor(FlaggedCheckedColor) .SetHoveredForegroundColor(FlaggedHoveredColor) .SetPressedForegroundColor(FlaggedPressedColor) .SetCheckedHoveredForegroundColor(FlaggedHoveredColor) .SetCheckedPressedForegroundColor(FlaggedPressedColor) .SetBorderBackgroundColor(FLinearColor::Transparent);
107 Вызывает Set("FlaggedWidget", FlaggedBoxStyle)
109 Объявляет — FCheckBoxStyle ScoreRatingElementStyle = FCheckBoxStyle() .SetCheckBoxType(ESlateCheckBoxType::ToggleButton) .SetForegroundColor(FSlateColor(FLinearColor::White)) .SetCheckedForegroundColor(FStyleColors::AccentBlue) .SetHoveredForegroundColor(FStyleColors::PrimaryHover) .SetPressedForegroundColor(FStyleColors::PrimaryPress) .SetCheckedHoveredForegroundColor(FStyleColors::PrimaryHover) .SetCheckedPressedForegroundColor(FStyleColors::PrimaryPress) .SetBorderBackgroundColor(FSlateColor(FLinearColor::Transparent)) .SetPadding(FMargin(8, 3));
118 Операция — ;
120 Вызывает Set("ScoreRatingElement", ScoreRatingElementStyle)
122 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-507940"></a>

## FLevelSequenceEditorStyle::~FLevelSequenceEditorStyle

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Styles/LevelSequenceEditorStyle.h, строка 126 · function

```
FLevelSequenceEditorStyle::~FLevelSequenceEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 126–129

```
128 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-507941"></a>

## FLevelSequenceEditorStyle::Get

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Styles/LevelSequenceEditorStyle.h, строка 131 · function

```
TSharedRef<FLevelSequenceEditorStyle> FLevelSequenceEditorStyle::Get()
```

AST · строки 131–138

```
133 Если (!Singleton.IsValid())
135   Записывает в Singleton значение MakeShareable(new FLevelSequenceEditorStyle)
137 Возвращает Singleton.ToSharedRef()
```

<a id="sym-507942"></a>

## SLevelSequenceBakeTransform::Construct

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Widgets/SLevelSequenceBakeTransform.cpp, строка 16 · function

```
void SLevelSequenceBakeTransform::Construct(const FArguments & InArgs)
```

AST · строки 16–111

```
18 Вызывает check(InArgs._Sequencer)
19 Вызывает check(InArgs._OnBake.IsBound())
21 Записывает в Settings значение MakeShared<TStructOnScope<FBakingAnimationKeySettings>>()
22 Вызывает Settings->InitializeAs<FBakingAnimationKeySettings>()
23 Записывает в *Settings значение InArgs._Settings
25 Записывает в Sequencer значение InArgs._Sequencer
27 Объявляет — FStructureDetailsViewArgs StructureViewArgs;
28 Записывает в StructureViewArgs.bShowObjects значение true
29 Записывает в StructureViewArgs.bShowAssets значение true
30 Записывает в StructureViewArgs.bShowClasses значение true
31 Записывает в StructureViewArgs.bShowInterfaces значение true
33 Объявляет — FDetailsViewArgs ViewArgs;
34 Записывает в ViewArgs.bAllowSearch значение false
35 Записывает в ViewArgs.bHideSelectionTip значение false
36 Записывает в ViewArgs.bShowObjectLabel значение false
38 Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
40 Записывает в DetailsView значение PropertyEditor.CreateStructureDetailView(ViewArgs, StructureViewArgs, TSharedPtr<FStructOnScope>())
42 Вызывает DetailsView->GetDetailsView()->RegisterInstancedCustomPropertyTypeLayout("FrameNumber", FOnGetPropertyTypeCustomizationInstance::CreateSP(Sequencer, &ISequencer::MakeFrameNumberDetailsCustomization))
44 Вызывает DetailsView->SetStructureData(Settings)
46 Операция — ChildSlot [ SNew(SBorder) .Visibility(EVisibility::Visible) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 0.f, 0.f, 0.f) [ DetailsView->GetWidget().ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 16.f, 0.f, 16.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SSpacer) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(8.f, 0.f, 0.f, 0.f) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("OK", "OK")) .OnClicked_Lambda([this, InArgs]() { FReply Reply = InArgs._OnBake.Execute(*(Settings->Get())); CloseDialog(); return Reply; }) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(8.f, 0.f, 16.f, 0.f) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("Cancel", "Cancel")) .OnClicked_Lambda([this]() { CloseDialog(); return FReply::Handled(); }) ] ] ] ]
```

<a id="sym-507943"></a>

## SLevelSequenceBakeTransform::Construct::__anon2b82ce150102

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Widgets/SLevelSequenceBakeTransform.cpp, строка 84 · function

```
SLevelSequenceBakeTransform::Construct::__anon2b82ce150102()
```

Лямбда AST · строки 84–89

```
83 Захват лямбды — [this, InArgs]
85 Объявляет — FReply Reply = InArgs._OnBake.Execute(*(Settings->Get()));
86 Вызывает CloseDialog()
87 Возвращает Reply
```

<a id="sym-507944"></a>

## SLevelSequenceBakeTransform::Construct::__anon2b82ce150202

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Widgets/SLevelSequenceBakeTransform.cpp, строка 103 · function

```
SLevelSequenceBakeTransform::Construct::__anon2b82ce150202()
```

Лямбда AST · строки 103–106

```
102 Захват лямбды — [this]
104 Вызывает CloseDialog()
105 Возвращает FReply::Handled()
```

<a id="sym-507945"></a>

## SLevelSequenceBakeTransform::OpenDialog

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Widgets/SLevelSequenceBakeTransform.cpp, строка 117 · function

```
FReply SLevelSequenceBakeTransform::OpenDialog(bool bModal)
```

AST · строки 117–151

```
119 Вызывает check(!DialogWindow.IsValid())
121 Объявляет — const FVector2D CursorPos = FSlateApplication::Get().GetCursorPos();
123 Объявляет — TSharedRef<SLevelSequenceBakeTransformDialogWindow> Window = SNew(SLevelSequenceBakeTransformDialogWindow) .Title(LOCTEXT("SLevelSequenceBakeTransformWidgetTitle", "Bake Transform")) .CreateTitleBar(true) .Type(EWindowType::Normal) .SizingRule(ESizingRule::Autosized) .ScreenPosition(CursorPos) .FocusWhenFirstShown(true) .ActivationPolicy(EWindowActivationPolicy::FirstShown) [ AsShared() ];
135 Вызывает Window->SetWidgetToFocusOnActivate(AsShared())
137 Записывает в DialogWindow значение Window
139 Вызывает Window->MoveWindowTo(CursorPos)
141 Если (bModal)
143   Вызывает GEditor->EditorAddModalWindow(Window)
145 Иначе
147   Вызывает FSlateApplication::Get().AddWindow(Window)
150 Возвращает FReply::Handled()
```

<a id="sym-507946"></a>

## SLevelSequenceBakeTransform::CloseDialog

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Widgets/SLevelSequenceBakeTransform.cpp, строка 153 · function

```
void SLevelSequenceBakeTransform::CloseDialog()
```

AST · строки 153–160

```
155 Если (DialogWindow.IsValid())
157   Вызывает DialogWindow.Pin()->RequestDestroyWindow()
158   Вызывает DialogWindow.Reset()
```

<a id="sym-507947"></a>

## SLevelSequenceFavoriteRating::Construct

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Widgets/SLevelSequenceFavoriteRating.cpp, строка 15 · function

```
void SLevelSequenceFavoriteRating::Construct(const FArguments & InArgs)
```

AST · строки 15–164

```
17 Записывает в WeakLevelSequence значение InArgs._LevelSequence
19 Операция — ChildSlot [ SNew(SHorizontalBox) // Thumbs down + SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .Padding(FMargin(0.0, 0.0, 8.0, 0.0)) .Style(&FLevelSequenceEditorStyle::Get()->GetWidgetStyle<FCheckBoxStyle>("NoGoodWidget")) .ToolTipText(LOCTEXT("MarkLevelSequenceAsNoGoodTooltip", "Mark as No Good")) .IsChecked_Lambda([&WeakLevelSequence = this->WeakLevelSequence]()->ECheckBoxState { bool bValue = false; if (TStrongObjectPtr<ULevelSequence> StrongLevelSequence = WeakLevelSequence.Pin()) { if (UMovieSceneShotMetaData* MetaData = StrongLevelSequence->FindMetaData<UMovieSceneShotMetaData>()) { bValue = MetaData->GetIsNoGood().IsSet() ? MetaData->GetIsNoGood().GetValue() : false; } } return bValue ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged(FOnCheckStateChanged::CreateLambda([&WeakLevelSequence = this->WeakLevelSequence](ECheckBoxState State) { if (TStrongObjectPtr<ULevelSequence> StrongLevelSequence = WeakLevelSequence.Pin()) { UMovieSceneShotMetaData* MetaData = StrongLevelSequence->FindOrAddMetaData<UMovieSceneShotMetaData>(); const bool bIsNoGood = State == ECheckBoxState::Checked; const FText TransactionSessionName = bIsNoGood ? LOCTEXT("SetLevelSequenceIsNoGoodTransaction", "Set Level Sequence Is No Good") : LOCTEXT("UnsetLevelSequenceIsNoGoodTransaction", "Unset Level Sequence Is No Good"); const FScopedTransaction Transaction(TransactionSessionName); MetaData->SetFlags(RF_Transactional); MetaData->Modify(); MetaData->SetIsNoGood(bIsNoGood); if (IAssetRegistry* AssetRegistry = IAssetRegistry::Get()) { AssetRegistry->AssetUpdateTags(StrongLevelSequence.Get(), EAssetRegistryTagsCaller::FullUpdate); } } })) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FLevelSequenceEditorStyle::Get()->GetBrush("LevelSequenceEditor.ThumbsDown")) ] ] // Flagged + SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .Padding(FMargin(8.0, 0.0, 16.0, 0.0)) .Style(&FLevelSequenceEditorStyle::Get()->GetWidgetStyle<FCheckBoxStyle>("FlaggedWidget")) .ToolTipText(LOCTEXT("FlagLevelSequenceTooltip", "Flag")) .IsChecked_Lambda([&WeakLevelSequence = this->WeakLevelSequence]()->ECheckBoxState { bool bValue = false; if (TStrongObjectPtr<ULevelSequence> StrongLevelSequence = WeakLevelSequence.Pin()) { if (UMovieSceneShotMetaData* MetaData = StrongLevelSequence->FindMetaData<UMovieSceneShotMetaData>()) { bValue = MetaData->GetIsFlagged().IsSet() ? MetaData->GetIsFlagged().GetValue() : false; } } return bValue ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged(FOnCheckStateChanged::CreateLambda([&WeakLevelSequence = this->WeakLevelSequence](ECheckBoxState State) { if (TStrongObjectPtr<ULevelSequence> StrongLevelSequence = WeakLevelSequence.Pin()) { UMovieSceneShotMetaData* MetaData = StrongLevelSequence->FindOrAddMetaData<UMovieSceneShotMetaData>(); const bool bIsFlagged = State == ECheckBoxState::Checked; const FText TransactionSessionName = bIsFlagged ? LOCTEXT("SetLevelSequenceIsFlaggedTransaction", "Set Level Sequence Is Flagged") : LOCTEXT("UnsetLevelSequenceIsFlaggedTransaction", "Unset Level Sequence Is Flagged"); const FScopedTransaction Transaction(TransactionSessionName); MetaData->SetFlags(RF_Transactional); MetaData->Modify(); MetaData->SetIsFlagged(bIsFlagged); if (IAssetRegistry* AssetRegistry = IAssetRegistry::Get()) { AssetRegistry->AssetUpdateTags(StrongLevelSequence.Get(), EAssetRegistryTagsCaller::FullUpdate); } } })) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FLevelSequenceEditorStyle::Get()->GetBrush("LevelSequenceEditor.Flag")) ] ] // Rating + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) [ SNew(SScoreRating) .MaxScore(3) .OnScoreChanged_Lambda([&WeakLevelSequence = this->WeakLevelSequence](int32 NewScore) { if (TStrongObjectPtr<ULevelSequence> StrongLevelSequence = WeakLevelSequence.Pin()) { UMovieSceneShotMetaData* MetaData = StrongLevelSequence->FindOrAddMetaData<UMovieSceneShotMetaData>(); const FScopedTransaction Transaction(LOCTEXT("SetLevelSequenceFavoriteRatingTransaction", "Set Level Sequence Favorite Rating")); MetaData->SetFlags(RF_Transactional); MetaData->Modify(); if (NewScore > 0) { MetaData->SetFavoriteRating(NewScore); } else { MetaData->ClearFavoriteRating(); } if (IAssetRegistry* AssetRegistry = IAssetRegistry::Get()) { AssetRegistry->AssetUpdateTags(StrongLevelSequence.Get(), EAssetRegistryTagsCaller::FullUpdate); } } }) .Score_Lambda([&WeakLevelSequence = this->WeakLevelSequence]() -> int32 { if (TStrongObjectPtr<ULevelSequence> StrongLevelSequence = WeakLevelSequence.Pin()) { if (UMovieSceneShotMetaData* MetaData = StrongLevelSequence->FindMetaData<UMovieSceneShotMetaData>(); MetaData != nullptr && MetaData->GetFavoriteRating().IsSet()) { return MetaData->GetFavoriteRating().GetValue(); } } return 0; }) ] ]
```

<a id="sym-507948"></a>

## SLevelSequenceFavoriteRating::Construct::__anon77366f6b0102

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Widgets/SLevelSequenceFavoriteRating.cpp, строка 32 · function

```
ECheckBoxState SLevelSequenceFavoriteRating::Construct::__anon77366f6b0102()
```

Лямбда AST · строки 32–42

```
31 Захват лямбды — [&WeakLevelSequence = this->WeakLevelSequence]
33 Объявляет — bool bValue = false;
34 Если (TStrongObjectPtr<ULevelSequence> StrongLevelSequence = WeakLevelSequence.Pin())
36   Если (UMovieSceneShotMetaData* MetaData = StrongLevelSequence->FindMetaData<UMovieSceneShotMetaData>())
38     Записывает в bValue значение MetaData->GetIsNoGood().IsSet() ? MetaData->GetIsNoGood().GetValue() : false
41 Возвращает bValue ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-507949"></a>

## SLevelSequenceFavoriteRating::Construct::__anon77366f6b0202

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Widgets/SLevelSequenceFavoriteRating.cpp, строка 44 · function

```
SLevelSequenceFavoriteRating::Construct::__anon77366f6b0202(ECheckBoxState State)
```

Лямбда AST · строки 44–63

```
43 Захват лямбды — [&WeakLevelSequence = this->WeakLevelSequence]
45 Если (TStrongObjectPtr<ULevelSequence> StrongLevelSequence = WeakLevelSequence.Pin())
47   Объявляет — UMovieSceneShotMetaData* MetaData = StrongLevelSequence->FindOrAddMetaData<UMovieSceneShotMetaData>();
48   Объявляет — const bool bIsNoGood = State == ECheckBoxState::Checked;
49   Объявляет — const FText TransactionSessionName = bIsNoGood ? LOCTEXT("SetLevelSequenceIsNoGoodTransaction", "Set Level Sequence Is No Good") : LOCTEXT("UnsetLevelSequenceIsNoGoodTransaction", "Unset Level Sequence Is No Good");
53   Объявляет — const FScopedTransaction Transaction(TransactionSessionName);
54   Вызывает MetaData->SetFlags(RF_Transactional)
55   Вызывает MetaData->Modify()
56   Вызывает MetaData->SetIsNoGood(bIsNoGood)
58   Если (IAssetRegistry* AssetRegistry = IAssetRegistry::Get())
60     Вызывает AssetRegistry->AssetUpdateTags(StrongLevelSequence.Get(), EAssetRegistryTagsCaller::FullUpdate)
```

<a id="sym-507950"></a>

## SLevelSequenceFavoriteRating::Construct::__anon77366f6b0302

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Widgets/SLevelSequenceFavoriteRating.cpp, строка 80 · function

```
ECheckBoxState SLevelSequenceFavoriteRating::Construct::__anon77366f6b0302()
```

Лямбда AST · строки 80–90

```
79 Захват лямбды — [&WeakLevelSequence = this->WeakLevelSequence]
81 Объявляет — bool bValue = false;
82 Если (TStrongObjectPtr<ULevelSequence> StrongLevelSequence = WeakLevelSequence.Pin())
84   Если (UMovieSceneShotMetaData* MetaData = StrongLevelSequence->FindMetaData<UMovieSceneShotMetaData>())
86     Записывает в bValue значение MetaData->GetIsFlagged().IsSet() ? MetaData->GetIsFlagged().GetValue() : false
89 Возвращает bValue ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-507951"></a>

## SLevelSequenceFavoriteRating::Construct::__anon77366f6b0402

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Widgets/SLevelSequenceFavoriteRating.cpp, строка 92 · function

```
SLevelSequenceFavoriteRating::Construct::__anon77366f6b0402(ECheckBoxState State)
```

Лямбда AST · строки 92–111

```
91 Захват лямбды — [&WeakLevelSequence = this->WeakLevelSequence]
93 Если (TStrongObjectPtr<ULevelSequence> StrongLevelSequence = WeakLevelSequence.Pin())
95   Объявляет — UMovieSceneShotMetaData* MetaData = StrongLevelSequence->FindOrAddMetaData<UMovieSceneShotMetaData>();
96   Объявляет — const bool bIsFlagged = State == ECheckBoxState::Checked;
97   Объявляет — const FText TransactionSessionName = bIsFlagged ? LOCTEXT("SetLevelSequenceIsFlaggedTransaction", "Set Level Sequence Is Flagged") : LOCTEXT("UnsetLevelSequenceIsFlaggedTransaction", "Unset Level Sequence Is Flagged");
101   Объявляет — const FScopedTransaction Transaction(TransactionSessionName);
102   Вызывает MetaData->SetFlags(RF_Transactional)
103   Вызывает MetaData->Modify()
104   Вызывает MetaData->SetIsFlagged(bIsFlagged)
106   Если (IAssetRegistry* AssetRegistry = IAssetRegistry::Get())
108     Вызывает AssetRegistry->AssetUpdateTags(StrongLevelSequence.Get(), EAssetRegistryTagsCaller::FullUpdate)
```

<a id="sym-507952"></a>

## SLevelSequenceFavoriteRating::Construct::__anon77366f6b0502

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Widgets/SLevelSequenceFavoriteRating.cpp, строка 127 · function

```
SLevelSequenceFavoriteRating::Construct::__anon77366f6b0502(int32 NewScore)
```

Лямбда AST · строки 127–148

```
126 Захват лямбды — [&WeakLevelSequence = this->WeakLevelSequence]
128 Если (TStrongObjectPtr<ULevelSequence> StrongLevelSequence = WeakLevelSequence.Pin())
130   Объявляет — UMovieSceneShotMetaData* MetaData = StrongLevelSequence->FindOrAddMetaData<UMovieSceneShotMetaData>();
131   Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetLevelSequenceFavoriteRatingTransaction", "Set Level Sequence Favorite Rating"));
132   Вызывает MetaData->SetFlags(RF_Transactional)
133   Вызывает MetaData->Modify()
134   Если (NewScore > 0)
136     Вызывает MetaData->SetFavoriteRating(NewScore)
138   Иначе
140     Вызывает MetaData->ClearFavoriteRating()
143   Если (IAssetRegistry* AssetRegistry = IAssetRegistry::Get())
145     Вызывает AssetRegistry->AssetUpdateTags(StrongLevelSequence.Get(), EAssetRegistryTagsCaller::FullUpdate)
```

<a id="sym-507953"></a>

## SLevelSequenceFavoriteRating::Construct::__anon77366f6b0602

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Widgets/SLevelSequenceFavoriteRating.cpp, строка 150 · function

```
int32 SLevelSequenceFavoriteRating::Construct::__anon77366f6b0602()
```

Лямбда AST · строки 150–160

```
149 Захват лямбды — [&WeakLevelSequence = this->WeakLevelSequence]
151 Если (TStrongObjectPtr<ULevelSequence> StrongLevelSequence = WeakLevelSequence.Pin())
153   Если (UMovieSceneShotMetaData* MetaData = StrongLevelSequence->FindMetaData<UMovieSceneShotMetaData>(); MetaData != nullptr && MetaData->GetFavoriteRating().IsSet())
156     Возвращает MetaData->GetFavoriteRating().GetValue()
159 Возвращает 0
```

<a id="sym-507954"></a>

## SLATE_IMPLEMENT_WIDGET

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Widgets/SScoreRating.cpp, строка 8 · function

```
SLATE_IMPLEMENT_WIDGET(SScoreRating)
```

Границы Ctags · строки 8–13

```
11 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "ElementIconAttribute", ElementIconAttribute, EInvalidateWidgetReason::Layout)
12 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "ScoreAttribute", ScoreAttribute, EInvalidateWidgetReason::Layout)
```

<a id="sym-507955"></a>

## SScoreRating::SScoreRating

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Widgets/SScoreRating.cpp, строка 15 · function

```
SScoreRating::SScoreRating()
```

AST · строки 15–20

```
15 Инициализирует — : ElementIconAttribute(*this), ScoreAttribute(*this)
18 Пустое тело функции.
```

<a id="sym-507956"></a>

## SScoreRating::Construct

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Widgets/SScoreRating.cpp, строка 22 · function

```
void SScoreRating::Construct(const FArguments & InArgs)
```

AST · строки 22–58

```
24 Записывает в LayoutBox значение SNew(SHorizontalBox)
26 Записывает в MaxScore значение FMath::Clamp(InArgs._MaxScore, 2, 10)
27 Записывает в OnScoreChanged значение InArgs._OnScoreChanged
28 Вызывает ScoreAttribute.Assign(*this, InArgs._Score)
29 Вызывает ElementIconAttribute.Assign(*this, InArgs._ElementIcon)
31 Цикл — for (int32 ScoreIndex = 0; ScoreIndex < MaxScore; ++ScoreIndex)
33   Операция — LayoutBox->AddSlot() .AutoWidth() .Padding(FMargin(0.0, 0.0, 4.0, 0.0)) [ SNew(SScoreRatingElement) .Icon(ElementIconAttribute.Get()) .ToolTipText(FText::Format(LOCTEXT("SetScoreRatingTooltip", "Score as {0}"), ScoreIndex + 1)) .IsChecked_Lambda([&Score = this->ScoreAttribute, &HoverIndex = this->HoverIndex, ScoreIndex]() -> bool { return ScoreIndex < HoverIndex || Score.Get() > ScoreIndex; }) .OnCheckStateChanged(FOnBinaryCheckStateChanged::CreateLambda([this, ScoreIndex](bool bIsChecked) { const int32 NewScore = ScoreIndex + 1; NotifyScoreChanged(NewScore != ScoreAttribute.Get() ? NewScore : 0); })) .OnHoverStarted_Raw(this, &SScoreRating::SetHoverIndex, ScoreIndex) .OnHoverFinished_Raw(this, &SScoreRating::SetHoverIndex, static_cast<int32>(INDEX_NONE)) ]
54 Операция — ChildSlot [ LayoutBox.ToSharedRef() ]
```

<a id="sym-507957"></a>

## SScoreRating::Construct::__anonc88c2e560102

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Widgets/SScoreRating.cpp, строка 41 · function

```
bool SScoreRating::Construct::__anonc88c2e560102()
```

Лямбда AST · строки 41–43

```
40 Захват лямбды — [&Score = this->ScoreAttribute, &HoverIndex = this->HoverIndex, ScoreIndex]
42 Возвращает ScoreIndex < HoverIndex || Score.Get() > ScoreIndex
```

<a id="sym-507958"></a>

## SScoreRating::Construct::__anonc88c2e560202

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Widgets/SScoreRating.cpp, строка 45 · function

```
SScoreRating::Construct::__anonc88c2e560202(bool bIsChecked)
```

Лямбда AST · строки 45–48

```
44 Захват лямбды — [this, ScoreIndex]
46 Объявляет — const int32 NewScore = ScoreIndex + 1;
47 Вызывает NotifyScoreChanged(NewScore != ScoreAttribute.Get() ? NewScore : 0)
```

<a id="sym-507959"></a>

## SScoreRating::NotifyScoreChanged

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Widgets/SScoreRating.cpp, строка 60 · function

```
void SScoreRating::NotifyScoreChanged(int32 NewScore)
```

Передаёт управление OnScoreChanged.ExecuteIfBound с аргументами NewScore. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает OnScoreChanged.ExecuteIfBound(NewScore)
```

<a id="sym-507960"></a>

## SScoreRating::SLATE_BEGIN_ARGS

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Widgets/SScoreRating.h, строка 19 · function

```
SScoreRating::SLATE_BEGIN_ARGS(SScoreRating)
```

AST · строки 19–24

```
20 Инициализирует — : _MaxScore(3) , _ElementIcon(FAppStyle::GetBrush("Icons.Star")) , _OnScoreChanged() , _Score(0)
24 Пустое тело функции.
```

<a id="sym-507961"></a>

## SScoreRating::SLATE_ARGUMENT

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Widgets/SScoreRating.h, строка 27 · prototype

```
SScoreRating::SLATE_ARGUMENT(int32,MaxScore)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The max score shown by the widget
```

<a id="sym-507962"></a>

## SScoreRating::Construct

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Widgets/SScoreRating.h, строка 41 · prototype

```
void SScoreRating::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0508.md#sym-507956)

<a id="sym-507963"></a>

## SScoreRating::SetHoverIndex

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Widgets/SScoreRating.h, строка 45 · function

```
void SScoreRating::SetHoverIndex(int32 Index)
```

Выполняет присваивание HoverIndex из Index. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 45–45

```
45 Записывает в HoverIndex значение Index
```

<a id="sym-507964"></a>

## SScoreRating::NotifyScoreChanged

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Widgets/SScoreRating.h, строка 48 · prototype

```
void SScoreRating::NotifyScoreChanged(int32 NewScore)
```

[Разбор связанной реализации](symbols-0508.md#sym-507959)

Комментарий исходника

```
Notify the score has changed with the new score
```

<a id="sym-507965"></a>

## SLATE_IMPLEMENT_WIDGET

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Widgets/SScoreRatingElement.cpp, строка 10 · function

```
SLATE_IMPLEMENT_WIDGET(SScoreRatingElement)
```

Границы Ctags · строки 10–15

```
13 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "IconAttribute", IconAttribute, EInvalidateWidgetReason::Layout)
14 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "IsCheckedAttribute", IsCheckedAttribute, EInvalidateWidgetReason::Layout)
```

<a id="sym-507966"></a>

## SScoreRatingElement::SScoreRatingElement

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Widgets/SScoreRatingElement.cpp, строка 17 · function

```
SScoreRatingElement::SScoreRatingElement()
```

AST · строки 17–22

```
17 Инициализирует — : IconAttribute(*this), IsCheckedAttribute(*this)
20 Пустое тело функции.
```

<a id="sym-507967"></a>

## SScoreRatingElement::Construct

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Widgets/SScoreRatingElement.cpp, строка 24 · function

```
void SScoreRatingElement::Construct(const FArguments & InArgs)
```

AST · строки 24–48

```
26 Записывает в OnHoverStarted значение InArgs._OnHoverStarted
27 Записывает в OnHoverFinished значение InArgs._OnHoverFinished
28 Записывает в OnCheckStateChanged значение InArgs._OnCheckStateChanged
29 Вызывает IconAttribute.Assign(*this, InArgs._Icon)
30 Вызывает IsCheckedAttribute.Assign(*this, InArgs._IsChecked)
32 Операция — ChildSlot [ SNew(SCheckBox) .Padding(FMargin(0.0f)) .Style(&FLevelSequenceEditorStyle::Get()->GetWidgetStyle<FCheckBoxStyle>("ScoreRatingElement")) .IsChecked_Lambda([&IsChecked = this->IsCheckedAttribute]() -> ECheckBoxState { return IsChecked.Get() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged(FOnCheckStateChanged::CreateLambda([&OnCheckStateChangedRef = this->OnCheckStateChanged](ECheckBoxState State) { OnCheckStateChangedRef.ExecuteIfBound(State == ECheckBoxState::Checked); })) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(IconAttribute.Get()) ] ]
```

<a id="sym-507968"></a>

## SScoreRatingElement::Construct::__anon269e70200102

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Widgets/SScoreRatingElement.cpp, строка 37 · function

```
ECheckBoxState SScoreRatingElement::Construct::__anon269e70200102()
```

Лямбда AST · строки 37–37

```
37 Захват лямбды — [&IsChecked = this->IsCheckedAttribute]
37 Возвращает IsChecked.Get() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-507969"></a>

## SScoreRatingElement::Construct::__anon269e70200202

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Widgets/SScoreRatingElement.cpp, строка 39 · function

```
SScoreRatingElement::Construct::__anon269e70200202(ECheckBoxState State)
```

Лямбда AST · строки 39–41

```
38 Захват лямбды — [&OnCheckStateChangedRef = this->OnCheckStateChanged]
40 Вызывает OnCheckStateChangedRef.ExecuteIfBound(State == ECheckBoxState::Checked)
```

<a id="sym-507970"></a>

## SScoreRatingElement::OnMouseEnter

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Widgets/SScoreRatingElement.cpp, строка 50 · function

```
void SScoreRatingElement::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 50–54

```
52 Вызывает SCompoundWidget::OnMouseEnter(MyGeometry, MouseEvent)
53 Вызывает OnHoverStarted.ExecuteIfBound()
```

<a id="sym-507971"></a>

## SScoreRatingElement::OnMouseLeave

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Widgets/SScoreRatingElement.cpp, строка 56 · function

```
void SScoreRatingElement::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 56–60

```
58 Вызывает SCompoundWidget::OnMouseLeave(MouseEvent)
59 Вызывает OnHoverFinished.ExecuteIfBound()
```

<a id="sym-507972"></a>

## DECLARE_DELEGATE

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Widgets/SScoreRatingElement.h, строка 10 · prototype

```
DECLARE_DELEGATE(FOnScoreRatingElementHoverEvent)
```

Явное объявление · строки 10–10

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnScoreRatingElementHoverEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-507973"></a>

## DECLARE_DELEGATE_OneParam

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Widgets/SScoreRatingElement.h, строка 13 · prototype

```
DECLARE_DELEGATE_OneParam(FOnBinaryCheckStateChanged,bool)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnBinaryCheckStateChanged,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-507974"></a>

## SScoreRatingElement::SLATE_BEGIN_ARGS

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Widgets/SScoreRatingElement.h, строка 25 · function

```
SScoreRatingElement::SLATE_BEGIN_ARGS(SScoreRatingElement)
```

AST · строки 25–32

```
26 Инициализирует — : _OnHoverStarted() , _OnHoverFinished() , _OnCheckStateChanged() , _Icon(FAppStyle::GetBrush("Icons.Star")) , _IsChecked(false)
31 Пустое тело функции.
```

<a id="sym-507975"></a>

## SScoreRatingElement::SLATE_EVENT

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Widgets/SScoreRatingElement.h, строка 35 · prototype

```
SScoreRatingElement::SLATE_EVENT(FOnScoreRatingElementHoverEvent,OnHoverStarted)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Called when a hover event starts
```

<a id="sym-507976"></a>

## SScoreRatingElement::Construct

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Widgets/SScoreRatingElement.h, строка 53 · prototype

```
void SScoreRatingElement::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0508.md#sym-507967)

<a id="sym-507977"></a>

## SScoreRatingElement::OnMouseEnter

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Widgets/SScoreRatingElement.h, строка 56 · prototype

```
void SScoreRatingElement::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0508.md#sym-507970)

Комментарий исходника

```
SWidget Interface
```

<a id="sym-507978"></a>

## SScoreRatingElement::OnMouseLeave

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Private/Widgets/SScoreRatingElement.h, строка 57 · prototype

```
void SScoreRatingElement::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0508.md#sym-507971)

<a id="sym-507979"></a>

## UAssetDefinition_LevelSequence::GetAssetDisplayName

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/AssetTools/AssetDefinition_LevelSequence.h, строка 19 · function

```
FText UAssetDefinition_LevelSequence::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_LevelSequence", "Level Sequence". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_LevelSequence", "Level Sequence")
```

<a id="sym-507980"></a>

## UAssetDefinition_LevelSequence::GetAssetColor

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/AssetTools/AssetDefinition_LevelSequence.h, строка 20 · function

```
FLinearColor UAssetDefinition_LevelSequence::GetAssetColor() const
```

AST · строки 20–20

```
20 Возвращает FLinearColor(FColor(200, 80, 80))
```

<a id="sym-507981"></a>

## UAssetDefinition_LevelSequence::GetAssetClass

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/AssetTools/AssetDefinition_LevelSequence.h, строка 21 · function

```
TSoftClassPtr<UObject> UAssetDefinition_LevelSequence::GetAssetClass() const
```

Возвращает результат ULevelSequence::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает ULevelSequence::StaticClass()
```

<a id="sym-507982"></a>

## UAssetDefinition_LevelSequence::GetAssetCategories

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/AssetTools/AssetDefinition_LevelSequence.h, строка 22 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_LevelSequence::GetAssetCategories() const
```

AST · строки 22–26

```
24 Объявляет — static const auto Categories = { EAssetCategoryPaths::Basic, EAssetCategoryPaths::Cinematics };
25 Возвращает Categories
```

<a id="sym-507983"></a>

## UAssetDefinition_LevelSequence::GetAssetOpenSupport

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/AssetTools/AssetDefinition_LevelSequence.h, строка 27 · prototype

```
UE_API FAssetOpenSupport UAssetDefinition_LevelSequence::GetAssetOpenSupport(const FAssetOpenSupportArgs & OpenSupportArgs) const
```

[Разбор связанной реализации](symbols-0508.md#sym-507225)

<a id="sym-507984"></a>

## UAssetDefinition_LevelSequence::OpenAssets

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/AssetTools/AssetDefinition_LevelSequence.h, строка 28 · prototype

```
UE_API EAssetCommandResult UAssetDefinition_LevelSequence::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0508.md#sym-507226)

<a id="sym-507985"></a>

## UFilmOverlayToolkit::RegisterPrimaryFilmOverlay

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/FilmOverlayToolkit.h, строка 20 · prototype

```
UE_API void UFilmOverlayToolkit::RegisterPrimaryFilmOverlay(const FName & FilmOverlayName,TSharedPtr<IFilmOverlay> FilmOverlay)
```

[Разбор связанной реализации](symbols-0508.md#sym-507450)

Комментарий исходника

```
Register a primary film overlay
```

<a id="sym-507986"></a>

## UFilmOverlayToolkit::UnregisterPrimaryFilmOverlay

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/FilmOverlayToolkit.h, строка 23 · prototype

```
UE_API void UFilmOverlayToolkit::UnregisterPrimaryFilmOverlay(const FName & FilmOverlayName)
```

[Разбор связанной реализации](symbols-0508.md#sym-507451)

Комментарий исходника

```
Unregister a primary film overlay
```

<a id="sym-507987"></a>

## UFilmOverlayToolkit::GetPrimaryFilmOverlays

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/FilmOverlayToolkit.h, строка 26 · prototype

```
UE_API const TMap<FName,TSharedPtr<IFilmOverlay>> & UFilmOverlayToolkit::GetPrimaryFilmOverlays()
```

[Разбор связанной реализации](symbols-0508.md#sym-507452)

Комментарий исходника

```
Get the primary film overlays
```

<a id="sym-507988"></a>

## UFilmOverlayToolkit::RegisterToggleableFilmOverlay

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/FilmOverlayToolkit.h, строка 29 · prototype

```
UE_API void UFilmOverlayToolkit::RegisterToggleableFilmOverlay(const FName & FilmOverlayName,TSharedPtr<IFilmOverlay> FilmOverlay)
```

[Разбор связанной реализации](symbols-0508.md#sym-507453)

Комментарий исходника

```
Register a toggleable film overlay
```

<a id="sym-507989"></a>

## UFilmOverlayToolkit::UnregisterToggleableFilmOverlay

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/FilmOverlayToolkit.h, строка 32 · prototype

```
UE_API void UFilmOverlayToolkit::UnregisterToggleableFilmOverlay(const FName & FilmOverlayName)
```

[Разбор связанной реализации](symbols-0508.md#sym-507454)

Комментарий исходника

```
Unregister a toggleable film overlay
```

<a id="sym-507990"></a>

## UFilmOverlayToolkit::GetToggleableFilmOverlays

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/FilmOverlayToolkit.h, строка 35 · prototype

```
UE_API const TMap<FName,TSharedPtr<IFilmOverlay>> & UFilmOverlayToolkit::GetToggleableFilmOverlays()
```

[Разбор связанной реализации](symbols-0508.md#sym-507455)

Комментарий исходника

```
Get the toggleable film overlays
```

<a id="sym-507991"></a>

## IFilmOverlay::IFilmOverlay

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/IFilmOverlay.h, строка 13 · function

```
IFilmOverlay::IFilmOverlay()
```

AST · строки 13–15

```
14 Инициализирует — : Tint(FLinearColor::White) , bEnabled(false)
15 Пустое тело функции.
```

<a id="sym-507992"></a>

## IFilmOverlay::~IFilmOverlay

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/IFilmOverlay.h, строка 17 · prototype

```
IFilmOverlay::~IFilmOverlay()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-507993"></a>

## IFilmOverlay::GetDisplayName

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/IFilmOverlay.h, строка 20 · prototype

```
FText IFilmOverlay::GetDisplayName() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-507994"></a>

## IFilmOverlay::GetToolTip

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/IFilmOverlay.h, строка 23 · function

```
FText IFilmOverlay::GetToolTip() const
```

Возвращает результат GetDisplayName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает GetDisplayName()
```

<a id="sym-507995"></a>

## IFilmOverlay::GetThumbnail

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/IFilmOverlay.h, строка 26 · prototype

```
const FSlateBrush * IFilmOverlay::GetThumbnail() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-507996"></a>

## IFilmOverlay::ConstructSettingsWidget

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/IFilmOverlay.h, строка 29 · function

```
TSharedPtr<SWidget> IFilmOverlay::ConstructSettingsWidget()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 29–29

```
29 Возвращает nullptr
```

<a id="sym-507997"></a>

## IFilmOverlay::Paint

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/IFilmOverlay.h, строка 32 · prototype

```
void IFilmOverlay::Paint(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-507998"></a>

## IFilmOverlay::GetTint

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/IFilmOverlay.h, строка 37 · function

```
const FLinearColor & IFilmOverlay::GetTint() const
```

Границы Ctags · строки 37–37

```
37 Возвращает Tint
```

<a id="sym-507999"></a>

## IFilmOverlay::SetTint

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/IFilmOverlay.h, строка 38 · function

```
void IFilmOverlay::SetTint(const FLinearColor & InTint)
```

Выполняет присваивание Tint из InTint. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 38–38

```
38 Записывает в Tint значение InTint
```

<a id="sym-508000"></a>

## IFilmOverlay::IsEnabled

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/IFilmOverlay.h, строка 41 · function

```
bool IFilmOverlay::IsEnabled() const
```

AST · строки 41–41

```
41 Возвращает bEnabled
```

