# Записи 85001–86000

[По модулям](README.md) · [Предыдущий том](symbols-0085.md) · [Следующий том](symbols-0087.md)

<a id="sym-85001"></a>

## UE::PoseSearch::FDebuggerViewModel::GetDebugDrawActors

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerViewModel.h, строка 29 · function

```
const TMap<uint64,TWeakObjectPtr<AActor>> & UE::PoseSearch::FDebuggerViewModel::GetDebugDrawActors() const
```

Границы Ctags · строки 29–29

```
29 Возвращает DebugDrawActors
```

<a id="sym-85002"></a>

## UE::PoseSearch::FDebuggerViewModel::GetMotionMatchingStates

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerViewModel.h, строка 30 · function

```
const TArray<FTraceMotionMatchingStateMessage> & UE::PoseSearch::FDebuggerViewModel::GetMotionMatchingStates() const
```

Границы Ctags · строки 30–30

```
30 Возвращает MotionMatchingStates
```

<a id="sym-85003"></a>

## UE::PoseSearch::FDebuggerViewModel::GetNodesNum

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerViewModel.h, строка 32 · prototype

```
int32 UE::PoseSearch::FDebuggerViewModel::GetNodesNum() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84983)

<a id="sym-85004"></a>

## UE::PoseSearch::FDebuggerViewModel::OnUpdate

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerViewModel.h, строка 35 · prototype

```
void UE::PoseSearch::FDebuggerViewModel::OnUpdate()
```

[Разбор связанной реализации](symbols-0085.md#sym-84984)

Комментарий исходника

```
Update motion matching states for frame
```

<a id="sym-85005"></a>

## UE::PoseSearch::FDebuggerViewModel::OnUpdateSearchSelection

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerViewModel.h, строка 38 · prototype

```
void UE::PoseSearch::FDebuggerViewModel::OnUpdateSearchSelection(int32 InSearchId)
```

[Разбор связанной реализации](symbols-0085.md#sym-84989)

Комментарий исходника

```
Updates active motion matching state based on node selection
```

<a id="sym-85006"></a>

## UE::PoseSearch::FDebuggerViewModel::SetVerbose

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerViewModel.h, строка 40 · prototype

```
void UE::PoseSearch::FDebuggerViewModel::SetVerbose(bool bVerbose)
```

[Разбор связанной реализации](symbols-0085.md#sym-84990)

<a id="sym-85007"></a>

## UE::PoseSearch::FDebuggerViewModel::IsVerbose

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerViewModel.h, строка 41 · prototype

```
bool UE::PoseSearch::FDebuggerViewModel::IsVerbose() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84991)

<a id="sym-85008"></a>

## UE::PoseSearch::FDebuggerViewModel::SetDrawQuery

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerViewModel.h, строка 43 · prototype

```
void UE::PoseSearch::FDebuggerViewModel::SetDrawQuery(bool bInDrawQuery)
```

[Разбор связанной реализации](symbols-0085.md#sym-84992)

<a id="sym-85009"></a>

## UE::PoseSearch::FDebuggerViewModel::GetDrawQuery

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerViewModel.h, строка 44 · prototype

```
bool UE::PoseSearch::FDebuggerViewModel::GetDrawQuery() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84993)

<a id="sym-85010"></a>

## UE::PoseSearch::FDebuggerViewModel::SetDrawTrajectory

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerViewModel.h, строка 46 · prototype

```
void UE::PoseSearch::FDebuggerViewModel::SetDrawTrajectory(bool bInDrawTrajectory)
```

[Разбор связанной реализации](symbols-0085.md#sym-84994)

<a id="sym-85011"></a>

## UE::PoseSearch::FDebuggerViewModel::GetDrawTrajectory

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerViewModel.h, строка 47 · prototype

```
bool UE::PoseSearch::FDebuggerViewModel::GetDrawTrajectory() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84995)

<a id="sym-85012"></a>

## UE::PoseSearch::FDebuggerViewModel::SetDrawHistory

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerViewModel.h, строка 49 · prototype

```
void UE::PoseSearch::FDebuggerViewModel::SetDrawHistory(bool bInDrawHistory)
```

[Разбор связанной реализации](symbols-0085.md#sym-84996)

<a id="sym-85013"></a>

## UE::PoseSearch::FDebuggerViewModel::GetDrawHistory

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchDebuggerViewModel.h, строка 50 · prototype

```
bool UE::PoseSearch::FDebuggerViewModel::GetDrawHistory() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84997)

<a id="sym-85014"></a>

## DEFINE_LOG_CATEGORY

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchEditor.cpp, строка 25 · prototype

```
DEFINE_LOG_CATEGORY(LogPoseSearchEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-85015"></a>

## UE::PoseSearch::FEditorModule::StartupModule

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchEditor.cpp, строка 37 · prototype

```
void UE::PoseSearch::FEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0086.md#sym-85021)

<a id="sym-85016"></a>

## UE::PoseSearch::FEditorModule::ShutdownModule

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchEditor.cpp, строка 38 · prototype

```
void UE::PoseSearch::FEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0086.md#sym-85022)

<a id="sym-85017"></a>

## UE::PoseSearch::FEditorModule::RegisterPropertyTypeCustomizations

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchEditor.cpp, строка 50 · prototype

```
void UE::PoseSearch::FEditorModule::RegisterPropertyTypeCustomizations()
```

[Разбор связанной реализации](symbols-0086.md#sym-85025)

<a id="sym-85018"></a>

## UE::PoseSearch::FEditorModule::UnregisterCustomizations

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchEditor.cpp, строка 51 · prototype

```
void UE::PoseSearch::FEditorModule::UnregisterCustomizations()
```

[Разбор связанной реализации](symbols-0086.md#sym-85026)

<a id="sym-85019"></a>

## UE::PoseSearch::FEditorModule::RegisterCustomClassLayout

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchEditor.cpp, строка 52 · prototype

```
void UE::PoseSearch::FEditorModule::RegisterCustomClassLayout(FName ClassName,FOnGetDetailCustomizationInstance DetailLayoutDelegate)
```

[Разбор связанной реализации](symbols-0086.md#sym-85023)

<a id="sym-85020"></a>

## UE::PoseSearch::FEditorModule::RegisterCustomPropertyTypeLayout

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchEditor.cpp, строка 53 · prototype

```
void UE::PoseSearch::FEditorModule::RegisterCustomPropertyTypeLayout(FName PropertyTypeName,FOnGetPropertyTypeCustomizationInstance PropertyTypeLayoutDelegate)
```

[Разбор связанной реализации](symbols-0086.md#sym-85024)

<a id="sym-85021"></a>

## UE::PoseSearch::FEditorModule::StartupModule

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchEditor.cpp, строка 61 · function

```
void UE::PoseSearch::FEditorModule::StartupModule()
```

AST · строки 61–86

```
64 Вызывает FDatabaseEditorCommands::Register()
66 Если (GIsEditor && !IsRunningCommandlet())
68   Вызывает FDebugger::Initialize()
69   Записывает в TraceModule значение MakeShared<FTraceModule>()
70   Записывает в DebuggerTrackCreator значение MakeShared<FDebuggerTrackCreator>()
72   Вызывает IModularFeatures::Get().RegisterModularFeature(FDebuggerTrackCreator::ModularFeatureName, DebuggerTrackCreator.Get())
73   Вызывает IModularFeatures::Get().RegisterModularFeature(TraceServices::ModuleFeatureName, TraceModule.Get())
76   Вызывает FEditorModeRegistry::Get().RegisterMode<FDatabaseEdMode>(FDatabaseEdMode::EdModeId, LOCTEXT("PoseSearchDatabaseEdModeName", "PoseSearchDatabase"))
77   Вызывает FEditorModeRegistry::Get().RegisterMode<FInteractionAssetEdMode>(FInteractionAssetEdMode::EdModeId, LOCTEXT("FPoseSearchInteractionAssetEdModeName", "PoseSearchInteractionAsset"))
79   Вызывает UE::PoseSearchEditor::RegisterPoseSearchChooserWidgets()
82 Вызывает RegisterPropertyTypeCustomizations()
84 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
85 Вызывает PropertyModule.NotifyCustomizationModuleChanged()
```

<a id="sym-85022"></a>

## UE::PoseSearch::FEditorModule::ShutdownModule

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchEditor.cpp, строка 88 · function

```
void UE::PoseSearch::FEditorModule::ShutdownModule()
```

AST · строки 88–115

```
90 Перебор — for (IConsoleObject* ConsoleCmd : ConsoleCommands)
92   Вызывает IConsoleManager::Get().UnregisterConsoleObject(ConsoleCmd)
94 Вызывает ConsoleCommands.Empty()
97 Вызывает FEditorModeRegistry::Get().UnregisterMode(FDatabaseEdMode::EdModeId)
98 Вызывает FEditorModeRegistry::Get().UnregisterMode(FInteractionAssetEdMode::EdModeId)
100 Вызывает UnregisterCustomizations()
103 Вызывает FDatabaseEditorCommands::Unregister()
105 Если (DebuggerTrackCreator.Get() != nullptr)
107   Вызывает IModularFeatures::Get().UnregisterModularFeature(FDebuggerTrackCreator::ModularFeatureName, DebuggerTrackCreator.Get())
110 Если (TraceModule.Get() != nullptr)
112   Вызывает IModularFeatures::Get().UnregisterModularFeature(TraceServices::ModuleFeatureName, TraceModule.Get())
114 Вызывает FDebugger::Shutdown()
```

<a id="sym-85023"></a>

## UE::PoseSearch::FEditorModule::RegisterCustomClassLayout

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchEditor.cpp, строка 117 · function

```
void UE::PoseSearch::FEditorModule::RegisterCustomClassLayout(FName ClassName,FOnGetDetailCustomizationInstance DetailLayoutDelegate)
```

AST · строки 117–126

```
119 Вызывает check(ClassName != NAME_None)
121 Вызывает RegisteredClassNames.Add(ClassName)
123 Объявляет — static FName PropertyEditor("PropertyEditor");
124 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(PropertyEditor);
125 Вызывает PropertyModule.RegisterCustomClassLayout(ClassName, DetailLayoutDelegate)
```

<a id="sym-85024"></a>

## UE::PoseSearch::FEditorModule::RegisterCustomPropertyTypeLayout

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchEditor.cpp, строка 128 · function

```
void UE::PoseSearch::FEditorModule::RegisterCustomPropertyTypeLayout(FName PropertyTypeName,FOnGetPropertyTypeCustomizationInstance PropertyTypeLayoutDelegate)
```

AST · строки 128–137

```
130 Вызывает check(PropertyTypeName != NAME_None)
132 Вызывает RegisteredPropertyTypes.Add(PropertyTypeName)
134 Объявляет — static FName PropertyEditor("PropertyEditor");
135 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(PropertyEditor);
136 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(PropertyTypeName, PropertyTypeLayoutDelegate)
```

<a id="sym-85025"></a>

## UE::PoseSearch::FEditorModule::RegisterPropertyTypeCustomizations

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchEditor.cpp, строка 139 · function

```
void UE::PoseSearch::FEditorModule::RegisterPropertyTypeCustomizations()
```

AST · строки 139–143

```
141 Вызывает RegisterCustomPropertyTypeLayout("PoseSearchDatabaseAnimationAsset", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FPoseSearchDatabaseAnimationAssetCustomization::MakeInstance))
142 Вызывает RegisterCustomPropertyTypeLayout("PoseSearchColumnRowReflection", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FPoseSearchColumnRowReflectionCustomization::MakeInstance))
```

<a id="sym-85026"></a>

## UE::PoseSearch::FEditorModule::UnregisterCustomizations

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchEditor.cpp, строка 145 · function

```
void UE::PoseSearch::FEditorModule::UnregisterCustomizations()
```

AST · строки 145–171

```
147 Если (FModuleManager::Get().IsModuleLoaded("PropertyEditor"))
149   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
152   Цикл — for (auto It = RegisteredClassNames.CreateConstIterator(); It; ++It)
154     Если (It->IsValid())
156       Вызывает PropertyModule.UnregisterCustomClassLayout(*It)
161   Цикл — for (auto It = RegisteredPropertyTypes.CreateConstIterator(); It; ++It)
163     Если (It->IsValid())
165       Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(*It)
169   Вызывает PropertyModule.NotifyCustomizationModuleChanged()
```

<a id="sym-85027"></a>

## IMPLEMENT_MODULE

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchEditor.cpp, строка 175 · prototype

```
IMPLEMENT_MODULE(UE::PoseSearch::FEditorModule,PoseSearchEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-85028"></a>

## UE::PoseSearch::FInteractionAssetPreviewActor::SpawnPreviewActor

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 33 · function

```
bool UE::PoseSearch::FInteractionAssetPreviewActor::SpawnPreviewActor(UWorld * World,const UPoseSearchInteractionAsset * InteractionAsset,const FRole & Role)
```

AST · строки 33–92

```
35 Объявляет — UAnimationAsset* PreviewAsset = InteractionAsset->GetAnimationAsset(Role);
36 Если (!PreviewAsset)
38   Возвращает false
41 Записывает в ActorRole значение Role
43 Объявляет — FActorSpawnParameters Params;
44 Записывает в Params.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AdjustIfPossibleButAlwaysSpawn
46 Цикл — for (int32 ActorIndex = 0; ActorIndex < NumActors; ++ActorIndex)
48   Объявляет — FAnimationAssetSampler& Sampler = Samplers[ActorIndex];
50   Объявляет — const FTransform Origin = InteractionAsset->GetDebugWarpOrigin(GetRole(), ActorIndex == DebugActor);
51   Вызывает Sampler.Init(PreviewAsset, Origin, BlendParameters, FAnimationAssetSampler::DefaultRootTransformSamplingRate, true, false)
53   Объявляет — const FTransform ActorTransform = Sampler.ExtractRootTransform(CurrentTime);
55   Объявляет — TWeakObjectPtr<AActor>& ActorPtr = ActorPtrs[ActorIndex];
57   Записывает в ActorPtr значение World->SpawnActor<AActor>(AActor::StaticClass(), FTransform::Identity, Params)
58   Вызывает ActorPtr->SetFlags(RF_Transient)
60   Объявляет — UDebugSkelMeshComponent* Mesh = NewObject<UDebugSkelMeshComponent>(ActorPtr.Get());
61   Вызывает Mesh->RegisterComponentWithWorld(World)
63   Объявляет — UAnimPreviewInstance* AnimInstance = NewObject<UAnimPreviewInstance>(Mesh);
64   Записывает в Mesh->PreviewInstance значение AnimInstance
65   Вызывает AnimInstance->InitializeAnimation()
67   Объявляет — USkeleton* Skeleton = PreviewAsset->GetSkeleton();
68   Объявляет — USkeletalMesh* PreviewMesh = InteractionAsset->GetPreviewMesh(Role);
69   Если (!PreviewMesh)
71     Записывает в PreviewMesh значение Skeleton->GetPreviewMesh(true)
73   Вызывает Mesh->SetSkeletalMesh(PreviewMesh)
74   Вызывает Mesh->EnablePreview(true, PreviewAsset)
76   Вызывает AnimInstance->SetAnimationAsset(PreviewAsset, InteractionAsset->IsLooping(), 0.f)
77   Вызывает AnimInstance->SetBlendSpacePosition(BlendParameters)
79   Вызывает AnimInstance->PlayAnim(InteractionAsset->IsLooping(), 0.f)
80   Если (!ActorPtr->GetRootComponent())
82     Вызывает ActorPtr->SetRootComponent(Mesh)
85   Вызывает AnimInstance->SetPosition(Sampler.ToNormalizedTime(CurrentTime))
86   Вызывает AnimInstance->SetPlayRate(0.f)
87   Вызывает AnimInstance->SetBlendSpacePosition(BlendParameters)
89   Вызывает ActorPtr->SetActorTransform(ActorTransform)
91 Возвращает true
```

<a id="sym-85029"></a>

## UE::PoseSearch::FInteractionAssetPreviewActor::UpdatePreviewActor

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 94 · function

```
void UE::PoseSearch::FInteractionAssetPreviewActor::UpdatePreviewActor(const UPoseSearchInteractionAsset * InteractionAsset,float PlayTime)
```

AST · строки 94–163

```
96 Если (UAnimationAsset* PreviewAsset = InteractionAsset->GetAnimationAsset(GetRole()))
98   Объявляет — bool bPlayTimeUpdated = false;
100   Объявляет — float NewCurrentTime = 0.f;
101   Вызывает FAnimationRuntime::AdvanceTime(false, PlayTime, NewCurrentTime, Samplers[PreviewActor].GetPlayLength())
103   Если (!FMath::IsNearlyEqual(CurrentTime, NewCurrentTime))
105     Записывает в CurrentTime значение NewCurrentTime
106     Записывает в bPlayTimeUpdated значение true
109   Цикл — for (int32 ActorIndex = 0; ActorIndex < NumActors; ++ActorIndex)
111     Объявляет — const FTransform Origin = InteractionAsset->GetDebugWarpOrigin(GetRole(), ActorIndex == DebugActor);
113     Объявляет — bool bSamplerReinitialized = false;
114     Объявляет — FAnimationAssetSampler& Sampler = Samplers[ActorIndex];
115     Если (PreviewAsset != Sampler.GetAsset() || !Origin.Equals(Sampler.GetRootTransformOrigin()))
118       Вызывает Sampler.Init(PreviewAsset, Origin, BlendParameters, FAnimationAssetSampler::DefaultRootTransformSamplingRate, true, false)
119       Записывает в bSamplerReinitialized значение true
122     Объявляет — TWeakObjectPtr<AActor>& ActorPtr = ActorPtrs[ActorIndex];
123     Если (ActorPtr != nullptr)
125       Если (UDebugSkelMeshComponent* Mesh = Cast<UDebugSkelMeshComponent>(ActorPtr->GetRootComponent()))
127         Объявляет — USkeleton* Skeleton = PreviewAsset->GetSkeleton();
128         Объявляет — USkeletalMesh* PreviewMesh = InteractionAsset->GetPreviewMesh(GetRole());
129         Если (!PreviewMesh)
131           Записывает в PreviewMesh значение Skeleton->GetPreviewMesh(true)
134         Если (Mesh->GetSkeletalMeshAsset() != PreviewMesh)
136           Вызывает Mesh->SetSkeletalMesh(PreviewMesh)
139         Если (UAnimPreviewInstance* AnimInstance = Mesh->PreviewInstance.Get())
141           Объявляет — bool bPreviewAssetChanged = false;
142           Если (AnimInstance->GetAnimationAsset() != PreviewAsset)
144             Вызывает AnimInstance->SetAnimationAsset(PreviewAsset, InteractionAsset->IsLooping(), 0.f)
145             Записывает в bPreviewAssetChanged значение true
148           Если (bPlayTimeUpdated || bSamplerReinitialized || bPreviewAssetChanged)
151             Вызывает AnimInstance->SetPosition(Sampler.ToNormalizedTime(CurrentTime))
152             Вызывает AnimInstance->SetPlayRate(0.f)
153             Вызывает AnimInstance->SetBlendSpacePosition(BlendParameters)
155             Объявляет — const FTransform ActorTransform = Sampler.ExtractRootTransform(CurrentTime);
156             Вызывает ActorPtr->SetActorTransform(ActorTransform)
```

<a id="sym-85030"></a>

## UE::PoseSearch::FInteractionAssetPreviewActor::Destroy

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 165 · function

```
void UE::PoseSearch::FInteractionAssetPreviewActor::Destroy()
```

AST · строки 165–175

```
167 Перебор — for (TWeakObjectPtr<AActor>& ActorPtr : ActorPtrs)
169   Если (ActorPtr != nullptr)
171     Вызывает ActorPtr->Destroy()
173   Записывает в ActorPtr значение nullptr
```

<a id="sym-85031"></a>

## UE::PoseSearch::FInteractionAssetPreviewActor::GetAnimPreviewInstance

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 178 · function

```
UAnimPreviewInstance * UE::PoseSearch::FInteractionAssetPreviewActor::GetAnimPreviewInstance()
```

AST · строки 178–189

```
180 Если (const AActor* Actor = ActorPtrs[DebugActor].Get())
182   Если (const UDebugSkelMeshComponent* Mesh = Cast<UDebugSkelMeshComponent>(Actor->GetRootComponent()))
184     Возвращает Mesh->PreviewInstance.Get()
188 Возвращает nullptr
```

<a id="sym-85032"></a>

## UE::PoseSearch::FInteractionAssetPreviewActor::GetDebugActorTransformFromSampler

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 191 · function

```
FTransform UE::PoseSearch::FInteractionAssetPreviewActor::GetDebugActorTransformFromSampler() const
```

AST · строки 191–196

```
193 Объявляет — const FAnimationAssetSampler& Sampler = Samplers[DebugActor];
194 Объявляет — const FTransform ActorTransform = Sampler.ExtractRootTransform(CurrentTime);
195 Возвращает ActorTransform
```

<a id="sym-85033"></a>

## UE::PoseSearch::FInteractionAssetPreviewActor::ForceDebugActorTransform

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 198 · function

```
void UE::PoseSearch::FInteractionAssetPreviewActor::ForceDebugActorTransform(const FTransform & ActorTransform)
```

AST · строки 198–205

```
200 Объявляет — TWeakObjectPtr<AActor>& ActorPtr = ActorPtrs[DebugActor];
201 Если (ActorPtr != nullptr)
203   Вызывает ActorPtr->SetActorTransform(ActorTransform)
```

<a id="sym-85034"></a>

## UE::PoseSearch::FInteractionAssetViewModel::AddReferencedObjects

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 209 · function

```
void UE::PoseSearch::FInteractionAssetViewModel::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами InteractionAssetPtr. Сам вызов записан как отдельная инструкция.

AST · строки 209–212

```
211 Вызывает Collector.AddReferencedObject(InteractionAssetPtr)
```

<a id="sym-85035"></a>

## UE::PoseSearch::FInteractionAssetViewModel::Initialize

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 214 · function

```
void UE::PoseSearch::FInteractionAssetViewModel::Initialize(UPoseSearchInteractionAsset * InteractionAsset,const TSharedRef<FInteractionAssetPreviewScene> & PreviewScene)
```

AST · строки 214–218

```
216 Записывает в InteractionAssetPtr значение InteractionAsset
217 Записывает в PreviewScenePtr значение PreviewScene
```

<a id="sym-85036"></a>

## UE::PoseSearch::FInteractionAssetViewModel::PreviewBackwardEnd

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 220 · function

```
void UE::PoseSearch::FInteractionAssetViewModel::PreviewBackwardEnd()
```

Передаёт управление SetPlayTime с аргументами 0.f, false. Сам вызов записан как отдельная инструкция.

AST · строки 220–223

```
222 Вызывает SetPlayTime(0.f, false)
```

<a id="sym-85037"></a>

## UE::PoseSearch::FInteractionAssetViewModel::PreviewBackwardStep

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 225 · function

```
void UE::PoseSearch::FInteractionAssetViewModel::PreviewBackwardStep()
```

AST · строки 225–231

```
227 Если (const UPoseSearchInteractionAsset* InteractionAsset = GetInteractionAsset())
229   Вызывает SetPlayTime(PlayTime - StepDeltaTime, false)
```

<a id="sym-85038"></a>

## UE::PoseSearch::FInteractionAssetViewModel::PreviewBackward

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 233 · function

```
void UE::PoseSearch::FInteractionAssetViewModel::PreviewBackward()
```

AST · строки 233–236

```
235 Записывает в DeltaTimeMultiplier значение -1.f
```

<a id="sym-85039"></a>

## UE::PoseSearch::FInteractionAssetViewModel::PreviewPause

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 238 · function

```
void UE::PoseSearch::FInteractionAssetViewModel::PreviewPause()
```

AST · строки 238–241

```
240 Записывает в DeltaTimeMultiplier значение 0.f
```

<a id="sym-85040"></a>

## UE::PoseSearch::FInteractionAssetViewModel::PreviewForward

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 243 · function

```
void UE::PoseSearch::FInteractionAssetViewModel::PreviewForward()
```

AST · строки 243–246

```
245 Записывает в DeltaTimeMultiplier значение 1.f
```

<a id="sym-85041"></a>

## UE::PoseSearch::FInteractionAssetViewModel::PreviewForwardStep

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 248 · function

```
void UE::PoseSearch::FInteractionAssetViewModel::PreviewForwardStep()
```

AST · строки 248–254

```
250 Если (const UPoseSearchInteractionAsset* InteractionAsset = GetInteractionAsset())
252   Вызывает SetPlayTime(PlayTime + StepDeltaTime, false)
```

<a id="sym-85042"></a>

## UE::PoseSearch::FInteractionAssetViewModel::PreviewForwardEnd

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 256 · function

```
void UE::PoseSearch::FInteractionAssetViewModel::PreviewForwardEnd()
```

AST · строки 256–263

```
258 Если (const UPoseSearchInteractionAsset* InteractionAsset = GetInteractionAsset())
261   Вызывает SetPlayTime(UE_MAX_FLT, false)
```

<a id="sym-85043"></a>

## UE::PoseSearch::FInteractionAssetViewModel::GetWorld

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 265 · function

```
UWorld * UE::PoseSearch::FInteractionAssetViewModel::GetWorld()
```

AST · строки 265–269

```
267 Вызывает check(PreviewScenePtr.IsValid())
268 Возвращает PreviewScenePtr.Pin()->GetWorld()
```

<a id="sym-85044"></a>

## UE::PoseSearch::FInteractionAssetViewModel::Tick

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 271 · function

```
void UE::PoseSearch::FInteractionAssetViewModel::Tick(float DeltaSeconds)
```

AST · строки 271–449

```
273 Объявляет — const UPoseSearchInteractionAsset* InteractionAsset = GetInteractionAsset();
274 Если (!InteractionAsset)
276   Вызывает PreviewPause()
277   Вызывает SetPlayTime(0.f, false)
279   Перебор — for (FInteractionAssetPreviewActor& PreviewActor : PreviewActors)
281     Вызывает PreviewActor.Destroy()
284   Вызывает PreviewActors.Reset()
286 Иначе
288   Обновляет PlayTime операцией += с DeltaSeconds * DeltaTimeMultiplier
290   Объявляет — const int32 NumRoles = InteractionAsset->GetNumRoles();
291   Объявляет — FRoleToIndex InteractionAssetRoleToIndex;
292   Цикл — for (int32 RoleIndex = 0; RoleIndex < NumRoles; ++RoleIndex)
294     Записывает в InteractionAssetRoleToIndex.Add(InteractionAsset->GetRole(RoleIndex)) значение RoleIndex
298   Объявляет — bool bAnyAddedOrRemovedActors = false;
299   Объявляет — FRoleToIndex PreviewActorsRoleToIndex;
300   Цикл — for (int32 ActorIndex = PreviewActors.Num() - 1; ActorIndex >= 0; --ActorIndex)
302     Объявляет — FInteractionAssetPreviewActor& PreviewActor = PreviewActors[ActorIndex];
303     Если (!InteractionAssetRoleToIndex.Find(PreviewActor.GetRole()))
305       Вызывает PreviewActor.Destroy()
306       Вызывает PreviewActors.RemoveAtSwap(ActorIndex, EAllowShrinking::No)
307       Записывает в bAnyAddedOrRemovedActors значение true
309     Иначе
311       Вызывает PreviewActorsRoleToIndex.Add(PreviewActor.GetRole())
315   Если (PreviewActors.Num() != InteractionAssetRoleToIndex.Num())
317     Цикл — for (int32 RoleIndex = 0; RoleIndex < NumRoles; ++RoleIndex)
319       Если (!PreviewActorsRoleToIndex.Find(InteractionAsset->GetRole(RoleIndex)))
321         Объявляет — FInteractionAssetPreviewActor PreviewActor;
322         Если (PreviewActor.SpawnPreviewActor(GetWorld(), InteractionAsset, InteractionAsset->GetRole(RoleIndex)))
324           Вызывает PreviewActors.Add(MoveTemp(PreviewActor))
325           Записывает в bAnyAddedOrRemovedActors значение true
331   Если (bAnyAddedOrRemovedActors)
333     Вызывает PreviewPause()
334     Вызывает SetPlayTime(0.f, false)
337   Перебор — for (FInteractionAssetPreviewActor& PreviewActor : PreviewActors)
339     Вызывает PreviewActor.UpdatePreviewActor(InteractionAsset, PlayTime)
342   Объявляет — FRoleToIndex PreviewActorRoleToIndex;
343   Вызывает PreviewActorRoleToIndex.Reserve(PreviewActors.Num())
345   Если (PreviewActors.Num() == NumRoles)
347     Объявляет — TArray<TObjectPtr<const UObject>, TInlineAllocator<PreallocatedRolesNum>> AnimContexts;
348     Вызывает AnimContexts.SetNum(NumRoles)
350     Объявляет — TArray<FRole, TInlineAllocator<PreallocatedRolesNum>> Roles;
351     Вызывает Roles.SetNum(NumRoles)
353     Цикл — for (int32 PreviewActorIndex = 0; PreviewActorIndex < PreviewActors.Num(); ++PreviewActorIndex)
355       Записывает в PreviewActorRoleToIndex.Add(PreviewActors[PreviewActorIndex].GetRole()) значение PreviewActorIndex
357       Объявляет — FInteractionAssetPreviewActor& PreviewActor = PreviewActors[PreviewActorIndex];
358       Записывает в AnimContexts[PreviewActorIndex] значение PreviewActor.GetAnimPreviewInstance()
359       Записывает в Roles[PreviewActorIndex] значение PreviewActor.GetRole()
362     Если (PreviewActorRoleToIndex.Num() == NumRoles)
365       Ветка препроцессора — #if WITH_EDITORONLY_DATA
366         Если (InteractionAsset->bEnableDebugWarp)
368           Объявляет — TArray<FTransform, TInlineAllocator<PreallocatedRolesNum>> ActorTransforms;
369           Вызывает ActorTransforms.SetNum(NumRoles)
370           Цикл — for (int32 InteractionAssetRoleIndex = 0; InteractionAssetRoleIndex < NumRoles; ++InteractionAssetRoleIndex)
372             Объявляет — const FRole& InteractionAssetRole = InteractionAsset->GetRole(InteractionAssetRoleIndex);
373             Объявляет — const int32 PreviewActorIndex = PreviewActorRoleToIndex[InteractionAssetRole];
375             Объявляет — FInteractionAssetPreviewActor& PreviewActor = PreviewActors[PreviewActorIndex];
376             Вызывает check(PreviewActor.GetRole() == InteractionAssetRole)
378             Записывает в ActorTransforms[InteractionAssetRoleIndex] значение PreviewActor.GetDebugActorTransformFromSampler()
381           Объявляет — TArray<FTransform, TInlineAllocator<PreallocatedRolesNum>> FullAlignedActorTransforms;
382           Вызывает FullAlignedActorTransforms.SetNum(NumRoles)
383           Объявляет — const TConstArrayView<const UMirrorDataTable*> MirrorDataTables;
385           Вызывает InteractionAsset->CalculateWarpTransforms(PlayTime, 0.f, ActorTransforms, FullAlignedActorTransforms, MirrorDataTables, AnimContexts)
387           Ветка препроцессора — #if ENABLE_ANIM_DEBUG
388             Объявляет — const UWorld* DebugWorld = GetWorld();
391           Цикл — for (int32 InteractionAssetRoleIndex = 0; InteractionAssetRoleIndex < NumRoles; ++InteractionAssetRoleIndex)
393             Объявляет — const FRole& InteractionAssetRole = InteractionAsset->GetRole(InteractionAssetRoleIndex);
394             Объявляет — const int32 PreviewActorIndex = PreviewActorRoleToIndex[InteractionAssetRole];
396             Объявляет — FInteractionAssetPreviewActor& PreviewActor = PreviewActors[PreviewActorIndex];
397             Вызывает check(PreviewActor.GetRole() == InteractionAssetRole)
398             Объявляет — FTransform DebugActorTransform;
399             Вызывает DebugActorTransform.Blend(ActorTransforms[InteractionAssetRoleIndex], FullAlignedActorTransforms[InteractionAssetRoleIndex], InteractionAsset->DebugWarpAmount)
401             Ветка препроцессора — #if ENABLE_ANIM_DEBUG
403               Объявляет — const FVector FullAlignedActorPosition = FullAlignedActorTransforms[InteractionAssetRoleIndex].GetTranslation();
404               Объявляет — const FQuat FullAlignedActorRotation = FullAlignedActorTransforms[InteractionAssetRoleIndex].GetRotation();
405               Вызывает DrawDebugCircle(DebugWorld, FMatrix(FVector::ZAxisVector, FVector::XAxisVector, FVector::YAxisVector, FullAlignedActorPosition), 5.f, 16, FColorList::Yellow, false, 0.f, SDPG_Foreground, 0.f, false)
406               Вызывает DrawDebugLine(DebugWorld, FullAlignedActorPosition, FullAlignedActorPosition + FullAlignedActorRotation.RotateVector(FVector::XAxisVector) * 10, FColorList::Yellow, false, 0.f, SDPG_Foreground, 0.f)
409             Вызывает PreviewActor.ForceDebugActorTransform(DebugActorTransform)
412           Ветка препроцессора — #if ENABLE_ANIM_DEBUG
413             Если (InteractionAsset->DebugTimeOffset > UE_KINDA_SMALL_NUMBER)
415               Вызывает InteractionAsset->CalculateWarpTransforms(PlayTime, InteractionAsset->DebugTimeOffset, ActorTransforms, FullAlignedActorTransforms, MirrorDataTables, AnimContexts)
417               Цикл — for (int32 InteractionAssetRoleIndex = 0; InteractionAssetRoleIndex < NumRoles; ++InteractionAssetRoleIndex)
420                 Объявляет — const FVector FullAlignedActorPosition = FullAlignedActorTransforms[InteractionAssetRoleIndex].GetTranslation();
421                 Объявляет — const FQuat FullAlignedActorRotation = FullAlignedActorTransforms[InteractionAssetRoleIndex].GetRotation();
422                 Вызывает DrawDebugCircle(DebugWorld, FMatrix(FVector::ZAxisVector, FVector::XAxisVector, FVector::YAxisVector, FullAlignedActorPosition), 5.f, 16, FColorList::Pink, false, 0.f, SDPG_Foreground, 0.f, false)
423                 Вызывает DrawDebugLine(DebugWorld, FullAlignedActorPosition, FullAlignedActorPosition + FullAlignedActorRotation.RotateVector(FVector::XAxisVector) * 10, FColorList::Pink, false, 0.f, SDPG_Foreground, 0.f)
433       Объявляет — const FVector BlendParameters = FVector::ZeroVector;
434       Объявляет — const bool bIsMirrored = false;
436       Объявляет — TArray<FPoseSearchConstraint> Constraints;
437       Вызывает UPoseSearchInteractionLibrary::UpdateConstraints(Constraints, InteractionAsset, StepDeltaTime, PlayTime, bIsMirrored, BlendParameters, AnimContexts, Roles)
439       Если (const UWorld* World = GetWorld())
441         Перебор — for (const FPoseSearchConstraint& Constraint : Constraints)
443           Вызывает DrawDebugLine(World, Constraint.FromSocketTransform.GetTranslation(), Constraint.ToSocketTransform.GetTranslation(), FColor::Red, false, -1.f, SDPG_Foreground)
```

<a id="sym-85045"></a>

## UE::PoseSearch::FInteractionAssetViewModel::GetPreviewPlayRange

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 451 · function

```
TRange<double> UE::PoseSearch::FInteractionAssetViewModel::GetPreviewPlayRange() const
```

AST · строки 451–462

```
453 Объявляет — constexpr double ViewRangeSlack = 0.2;
454 Если (const UPoseSearchInteractionAsset* InteractionAsset = GetInteractionAsset())
457   Объявляет — FVector BlendParameters = FVector::ZeroVector;
458   Возвращает TRange<double>(-ViewRangeSlack, InteractionAsset->GetPlayLength(BlendParameters) + ViewRangeSlack)
461 Возвращает TRange<double>(-ViewRangeSlack, ViewRangeSlack)
```

<a id="sym-85046"></a>

## UE::PoseSearch::FInteractionAssetViewModel::SetPlayTime

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 464 · function

```
void UE::PoseSearch::FInteractionAssetViewModel::SetPlayTime(float NewPlayTime,bool bInTickPlayTime)
```

AST · строки 464–481

```
466 Если (const UPoseSearchInteractionAsset* InteractionAsset = GetInteractionAsset())
468   Записывает в NewPlayTime значение FMath::Max(NewPlayTime, 0.f)
469   Записывает в DeltaTimeMultiplier значение bInTickPlayTime ? DeltaTimeMultiplier : 0.f
471   Если (!FMath::IsNearlyEqual(PlayTime, NewPlayTime))
473     Записывает в PlayTime значение NewPlayTime
475     Перебор — for (FInteractionAssetPreviewActor& PreviewActor : PreviewActors)
477       Вызывает PreviewActor.UpdatePreviewActor(InteractionAsset, PlayTime)
```

<a id="sym-85047"></a>

## UE::PoseSearch::FInteractionAssetViewModel::SetPreviewProperties

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 483 · function

```
void UE::PoseSearch::FInteractionAssetViewModel::SetPreviewProperties(float AnimAssetTime,const FVector & AnimAssetBlendParameters,bool bAnimAssetPlaying)
```

Передаёт управление SetPlayTime с аргументами AnimAssetTime, bAnimAssetPlaying. Сам вызов записан как отдельная инструкция.

AST · строки 483–487

```
486 Вызывает SetPlayTime(AnimAssetTime, bAnimAssetPlaying)
```

<a id="sym-85048"></a>

## UE::PoseSearch::FInteractionAssetEdMode::Tick

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 493 · function

```
void UE::PoseSearch::FInteractionAssetEdMode::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

AST · строки 493–512

```
495 Вызывает FEdMode::Tick(ViewportClient, DeltaTime)
497 Если (FInteractionAssetViewportClient* InteractionAssetViewportClient = static_cast<FInteractionAssetViewportClient*>(ViewportClient))
500   Вызывает InteractionAssetViewportClient->Invalidate()
502   Если (!ViewModel)
504     Записывает в ViewModel значение InteractionAssetViewportClient->GetAssetEditor()->GetViewModel()
508 Если (ViewModel)
510   Вызывает ViewModel->Tick(DeltaTime)
```

<a id="sym-85049"></a>

## UE::PoseSearch::FInteractionAssetEdMode::Render

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 514 · function

```
void UE::PoseSearch::FInteractionAssetEdMode::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

Передаёт управление FEdMode::Render с аргументами View, Viewport, PDI. Сам вызов записан как отдельная инструкция.

AST · строки 514–517

```
516 Вызывает FEdMode::Render(View, Viewport, PDI)
```

<a id="sym-85050"></a>

## UE::PoseSearch::FInteractionAssetEdMode::AllowWidgetMove

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 519 · function

```
bool UE::PoseSearch::FInteractionAssetEdMode::AllowWidgetMove()
```

Возвращает результат FEdMode::ShouldDrawWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 519–522

```
521 Возвращает FEdMode::ShouldDrawWidget()
```

<a id="sym-85051"></a>

## UE::PoseSearch::FInteractionAssetEdMode::ShouldDrawWidget

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 524 · function

```
bool UE::PoseSearch::FInteractionAssetEdMode::ShouldDrawWidget() const
```

Возвращает результат FEdMode::ShouldDrawWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 524–527

```
526 Возвращает FEdMode::ShouldDrawWidget()
```

<a id="sym-85052"></a>

## UE::PoseSearch::FInteractionAssetEdMode::GetCustomInputCoordinateSystem

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 529 · function

```
bool UE::PoseSearch::FInteractionAssetEdMode::GetCustomInputCoordinateSystem(FMatrix & InMatrix,void * InData)
```

Возвращает результат FEdMode::GetCustomDrawingCoordinateSystem с аргументами InMatrix, InData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 529–532

```
531 Возвращает FEdMode::GetCustomDrawingCoordinateSystem(InMatrix, InData)
```

<a id="sym-85053"></a>

## UE::PoseSearch::FInteractionAssetViewportClient::FInteractionAssetViewportClient

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 536 · function

```
UE::PoseSearch::FInteractionAssetViewportClient::FInteractionAssetViewportClient(const TSharedRef<FInteractionAssetPreviewScene> & InPreviewScene,const TSharedRef<SInteractionAssetViewport> & InViewport,const TSharedRef<FInteractionAssetEditor> & InAssetEditor)
```

AST · строки 536–552

```
540 Инициализирует — : FEditorViewportClient(nullptr, &InPreviewScene.Get(), StaticCastSharedRef<SEditorViewport>(InViewport)) , PreviewScenePtr(InPreviewScene) , AssetEditorPtr(InAssetEditor)
544 Вызывает Widget->SetUsesEditorModeTools(ModeTools.Get())
545 Вызывает StaticCastSharedPtr<FAssetEditorModeManager>(ModeTools)->SetPreviewScene(&InPreviewScene.Get())
546 Вызывает ModeTools->SetDefaultMode(FInteractionAssetEdMode::EdModeId)
548 Вызывает SetRealtime(true)
550 Вызывает SetWidgetCoordSystemSpace(COORD_Local)
551 Вызывает ModeTools->SetWidgetMode(UE::Widget::WM_Translate)
```

<a id="sym-85054"></a>

## UE::PoseSearch::FInteractionAssetViewportClient::TrackingStarted

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 554 · function

```
void UE::PoseSearch::FInteractionAssetViewportClient::TrackingStarted(const struct FInputEventState & InInputState,bool bIsDraggingWidget,bool bNudge)
```

Передаёт управление ModeTools->StartTracking с аргументами this, Viewport. Сам вызов записан как отдельная инструкция.

AST · строки 554–560

```
559 Вызывает ModeTools->StartTracking(this, Viewport)
```

<a id="sym-85055"></a>

## UE::PoseSearch::FInteractionAssetViewportClient::TrackingStopped

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 562 · function

```
void UE::PoseSearch::FInteractionAssetViewportClient::TrackingStopped()
```

AST · строки 562–566

```
564 Вызывает ModeTools->EndTracking(this, Viewport)
565 Вызывает Invalidate()
```

<a id="sym-85056"></a>

## UE::PoseSearch::FInteractionAssetViewportClient::Draw

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 568 · function

```
void UE::PoseSearch::FInteractionAssetViewportClient::Draw(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

Передаёт управление FEditorViewportClient::Draw с аргументами View, PDI. Сам вызов записан как отдельная инструкция.

AST · строки 568–571

```
570 Вызывает FEditorViewportClient::Draw(View, PDI)
```

<a id="sym-85057"></a>

## UE::PoseSearch::FInteractionAssetPreviewScene::FInteractionAssetPreviewScene

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 575 · function

```
UE::PoseSearch::FInteractionAssetPreviewScene::FInteractionAssetPreviewScene(ConstructionValues CVs,const TSharedRef<FInteractionAssetEditor> & Editor)
```

AST · строки 575–594

```
576 Инициализирует — : FAdvancedPreviewScene(CVs) , EditorPtr(Editor)
580 Объявляет — AWorldSettings* WorldSettings = GetWorld()->GetWorldSettings(true);
581 Записывает в WorldSettings->bEnableWorldBoundsChecks значение false
586 Объявляет — AActor* FloorActor = GetWorld()->SpawnActor<AActor>(AActor::StaticClass(), FTransform());
587 Вызывает check(FloorActor)
589 Объявляет — static const FString NewName = FString(TEXT("FloorComponent"));
590 Вызывает FloorMeshComponent->Rename(*NewName, FloorActor)
592 Вызывает FloorActor->SetRootComponent(FloorMeshComponent)
```

<a id="sym-85058"></a>

## UE::PoseSearch::FInteractionAssetPreviewScene::Tick

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 596 · function

```
void UE::PoseSearch::FInteractionAssetPreviewScene::Tick(float InDeltaTime)
```

AST · строки 596–614

```
598 Вызывает FAdvancedPreviewScene::Tick(InDeltaTime)
603 Если (PreviewWorld && !PreviewWorld->GetBegunPlay())
605   Цикл — for (FActorIterator It(PreviewWorld); It; ++It)
607     Вызывает It->DispatchBeginPlay()
610   Вызывает PreviewWorld->SetBegunPlay(true)
613 Вызывает GetWorld()->Tick(LEVELTICK_All, InDeltaTime)
```

<a id="sym-85059"></a>

## UE::PoseSearch::SInteractionAssetViewport::Construct

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 618 · function

```
void UE::PoseSearch::SInteractionAssetViewport::Construct(const FArguments & InArgs,const FInteractionAssetPreviewRequiredArgs & InRequiredArgs)
```

AST · строки 618–630

```
622 Записывает в PreviewScenePtr значение InRequiredArgs.PreviewScene
623 Записывает в AssetEditorPtr значение InRequiredArgs.AssetEditor
625 Вызывает SEditorViewport::Construct( SEditorViewport::FArguments() .IsEnabled(FSlateApplication::Get().GetNormalExecutionAttribute()) .AddMetaData<FTagMetaData>(TEXT("AnimationTools.Viewport")) )
```

<a id="sym-85060"></a>

## UE::PoseSearch::SInteractionAssetViewport::BindCommands

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 632 · function

```
void UE::PoseSearch::SInteractionAssetViewport::BindCommands()
```

Передаёт управление SEditorViewport::BindCommands без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 632–635

```
634 Вызывает SEditorViewport::BindCommands()
```

<a id="sym-85061"></a>

## UE::PoseSearch::SInteractionAssetViewport::MakeEditorViewportClient

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 637 · function

```
TSharedRef<FEditorViewportClient> UE::PoseSearch::SInteractionAssetViewport::MakeEditorViewportClient()
```

AST · строки 637–649

```
639 Записывает в ViewportClient значение MakeShared<FInteractionAssetViewportClient>( PreviewScenePtr.Pin().ToSharedRef(), SharedThis(this), AssetEditorPtr.Pin().ToSharedRef())
643 Записывает в ViewportClient->ViewportType значение LVT_Perspective
644 Записывает в ViewportClient->bSetListenerPosition значение false
645 Вызывает ViewportClient->SetViewLocation(EditorViewportDefs::DefaultPerspectiveViewLocation)
646 Вызывает ViewportClient->SetViewRotation(EditorViewportDefs::DefaultPerspectiveViewRotation)
648 Возвращает ViewportClient.ToSharedRef()
```

<a id="sym-85062"></a>

## UE::PoseSearch::SInteractionAssetViewport::BuildViewportToolbar

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 651 · function

```
TSharedPtr<SWidget> UE::PoseSearch::SInteractionAssetViewport::BuildViewportToolbar()
```

AST · строки 651–654

```
653 Возвращает SAssignNew(ViewportToolbar, SCommonEditorViewportToolbarBase, SharedThis(this))
```

<a id="sym-85063"></a>

## UE::PoseSearch::SInteractionAssetViewport::GetViewportWidget

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 656 · function

```
TSharedRef<SEditorViewport> UE::PoseSearch::SInteractionAssetViewport::GetViewportWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 656–659

```
658 Возвращает SharedThis(this)
```

<a id="sym-85064"></a>

## UE::PoseSearch::SInteractionAssetViewport::GetExtenders

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 661 · function

```
TSharedPtr<FExtender> UE::PoseSearch::SInteractionAssetViewport::GetExtenders() const
```

AST · строки 661–665

```
663 Объявляет — TSharedPtr<FExtender> Result(MakeShareable(new FExtender));
664 Возвращает Result
```

<a id="sym-85065"></a>

## UE::PoseSearch::SInteractionAssetViewport::OnFloatingButtonClicked

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 667 · function

```
void UE::PoseSearch::SInteractionAssetViewport::OnFloatingButtonClicked()
```

AST · строки 667–669

```
668 Пустое тело функции.
```

<a id="sym-85066"></a>

## UE::PoseSearch::SInteractionAssetPreview::Construct

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 673 · function

```
void UE::PoseSearch::SInteractionAssetPreview::Construct(const FArguments & InArgs,const FInteractionAssetPreviewRequiredArgs & InRequiredArgs)
```

AST · строки 673–774

```
675 Записывает в SliderColor значение InArgs._SliderColor
676 Записывает в SliderScrubTime значение InArgs._SliderScrubTime
677 Записывает в SliderViewRange значение InArgs._SliderViewRange
678 Записывает в OnSliderScrubPositionChanged значение InArgs._OnSliderScrubPositionChanged
680 Записывает в OnBackwardEnd значение InArgs._OnBackwardEnd
681 Записывает в OnBackwardStep значение InArgs._OnBackwardStep
682 Записывает в OnBackward значение InArgs._OnBackward
683 Записывает в OnPause значение InArgs._OnPause
684 Записывает в OnForward значение InArgs._OnForward
685 Записывает в OnForwardStep значение InArgs._OnForwardStep
686 Записывает в OnForwardEnd значение InArgs._OnForwardEnd
688 Объявляет — FSlimHorizontalToolBarBuilder ToolBarBuilder( TSharedPtr<const FUICommandList>(), FMultiBoxCustomization::None, nullptr, true);
693 Объявляет — auto AddToolBarButton = [&ToolBarBuilder](FName ButtonImageName, FOnButtonClickedEvent& OnClicked) { ToolBarBuilder.AddToolBarWidget( SNew(SButton) .ButtonStyle(FAppStyle::Get(), "Animation.PlayControlsButton") .OnClicked_Lambda([&OnClicked]() { if (OnClicked.IsBound()) { OnClicked.Execute(); return FReply::Handled(); } return FReply::Unhandled(); }) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Image(FAppStyle::Get().GetBrush(ButtonImageName)) ]); };
715 Вызывает ToolBarBuilder.BeginSection("Preview")
717 Вызывает AddToolBarButton("Animation.Backward_End", OnBackwardEnd)
718 Вызывает AddToolBarButton("Animation.Backward_Step", OnBackwardStep)
719 Вызывает AddToolBarButton("Animation.Backward", OnBackward)
720 Вызывает AddToolBarButton("Animation.Pause", OnPause)
721 Вызывает AddToolBarButton("Animation.Forward", OnForward)
722 Вызывает AddToolBarButton("Animation.Forward_Step", OnForwardStep)
723 Вызывает AddToolBarButton("Animation.Forward_End", OnForwardEnd)
726 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SInteractionAssetViewport, InRequiredArgs) ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ ToolBarBuilder.MakeWidget() ] +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SSimpleTimeSlider) .ClampRangeHighlightSize(0.15f) .ClampRangeHighlightColor_Lambda([this]() { return SliderColor.Get(); }) .ScrubPosition_Lambda([this]() { return SliderScrubTime.Get(); }) .ViewRange_Lambda([this]() { return SliderViewRange.Get(); }) .ClampRange_Lambda([this]() { return SliderViewRange.Get(); }) .OnScrubPositionChanged_Lambda([this](double NewScrubTime, bool bIsScrubbing) { if (bIsScrubbing) { OnSliderScrubPositionChanged.ExecuteIfBound(NewScrubTime, bIsScrubbing); } }) ] ] ]
```

<a id="sym-85067"></a>

## UE::PoseSearch::SInteractionAssetPreview::Construct::__anon4fb779460102

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 694 · function

```
UE::PoseSearch::SInteractionAssetPreview::Construct::__anon4fb779460102(FName ButtonImageName, FOnButtonClickedEvent& OnClicked)
```

Лямбда AST · строки 694–712

```
693 Захват лямбды — [&ToolBarBuilder]
695 Вызывает ToolBarBuilder.AddToolBarWidget( SNew(SButton) .ButtonStyle(FAppStyle::Get(), "Animation.PlayControlsButton") .OnClicked_Lambda([&OnClicked]() { if (OnClicked.IsBound()) { OnClicked.Execute(); return FReply::Handled(); } return FReply::Unhandled(); }) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Image(FAppStyle::Get().GetBrush(ButtonImageName)) ])
```

<a id="sym-85068"></a>

## UE::PoseSearch::SInteractionAssetPreview::Construct::__anon4fb779460102::__anon4fb779460202

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 699 · function

```
UE::PoseSearch::SInteractionAssetPreview::Construct::__anon4fb779460102::__anon4fb779460202()
```

Лямбда AST · строки 699–706

```
698 Захват лямбды — [&OnClicked]
700 Если (OnClicked.IsBound())
702   Вызывает OnClicked.Execute()
703   Возвращает FReply::Handled()
705 Возвращает FReply::Unhandled()
```

<a id="sym-85069"></a>

## UE::PoseSearch::SInteractionAssetPreview::Construct::__anon4fb779460302

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 749 · function

```
UE::PoseSearch::SInteractionAssetPreview::Construct::__anon4fb779460302()
```

Лямбда AST · строки 749–751

```
748 Захват лямбды — [this]
750 Возвращает SliderColor.Get()
```

<a id="sym-85070"></a>

## UE::PoseSearch::SInteractionAssetPreview::Construct::__anon4fb779460402

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 753 · function

```
UE::PoseSearch::SInteractionAssetPreview::Construct::__anon4fb779460402()
```

Лямбда AST · строки 753–755

```
752 Захват лямбды — [this]
754 Возвращает SliderScrubTime.Get()
```

<a id="sym-85071"></a>

## UE::PoseSearch::SInteractionAssetPreview::Construct::__anon4fb779460502

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 757 · function

```
UE::PoseSearch::SInteractionAssetPreview::Construct::__anon4fb779460502()
```

Лямбда AST · строки 757–759

```
756 Захват лямбды — [this]
758 Возвращает SliderViewRange.Get()
```

<a id="sym-85072"></a>

## UE::PoseSearch::SInteractionAssetPreview::Construct::__anon4fb779460602

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 761 · function

```
UE::PoseSearch::SInteractionAssetPreview::Construct::__anon4fb779460602()
```

Лямбда AST · строки 761–763

```
760 Захват лямбды — [this]
762 Возвращает SliderViewRange.Get()
```

<a id="sym-85073"></a>

## UE::PoseSearch::SInteractionAssetPreview::Construct::__anon4fb779460702

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 765 · function

```
UE::PoseSearch::SInteractionAssetPreview::Construct::__anon4fb779460702(double NewScrubTime, bool bIsScrubbing)
```

Лямбда AST · строки 765–770

```
764 Захват лямбды — [this]
766 Если (bIsScrubbing)
768   Вызывает OnSliderScrubPositionChanged.ExecuteIfBound(NewScrubTime, bIsScrubbing)
```

<a id="sym-85074"></a>

## UE::PoseSearch::FInteractionAssetEditor::InitAssetEditor

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 789 · function

```
void UE::PoseSearch::FInteractionAssetEditor::InitAssetEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UPoseSearchInteractionAsset * InteractionAsset)
```

AST · строки 789–882

```
792 Если (!PreviewScene.IsValid())
794   Записывает в PreviewScene значение MakeShareable( new FInteractionAssetPreviewScene( FPreviewScene::ConstructionValues() .SetCreatePhysicsScene(false) .SetTransactional(false) .ForceUseMovementComponentInNonGameWorld(true), StaticCastSharedRef<FInteractionAssetEditor>(AsShared())))
803   Вызывает PreviewScene->GetWorld()->GetWorldSettings()->SetIsTemporarilyHiddenInEditor(false)
807 Записывает в ViewModel значение MakeShared<FInteractionAssetViewModel>()
808 Вызывает ViewModel->Initialize(InteractionAsset, PreviewScene.ToSharedRef())
812 Объявляет — FInteractionAssetPreviewRequiredArgs PreviewArgs( StaticCastSharedRef<FInteractionAssetEditor>(AsShared()), PreviewScene.ToSharedRef());
816 Записывает в PreviewWidget значение SNew(SInteractionAssetPreview, PreviewArgs) .SliderColor(FLinearColor::Red) .SliderScrubTime_Lambda([this]() { return ViewModel->GetPlayTime(); }) .SliderViewRange_Lambda([this]() { return ViewModel->GetPreviewPlayRange(); }) .OnSliderScrubPositionChanged_Lambda([this](float NewScrubPosition, bool bScrubbing) { ViewModel->SetPlayTime(NewScrubPosition, !bScrubbing); }) .OnBackwardEnd_Raw(this, &FInteractionAssetEditor::PreviewBackwardEnd) .OnBackwardStep_Raw(this, &FInteractionAssetEditor::PreviewBackwardStep) .OnBackward_Raw(this, &FInteractionAssetEditor::PreviewBackward) .OnPause_Raw(this, &FInteractionAssetEditor::PreviewPause) .OnForward_Raw(this, &FInteractionAssetEditor::PreviewForward) .OnForwardStep_Raw(this, &FInteractionAssetEditor::PreviewForwardStep) .OnForwardEnd_Raw(this, &FInteractionAssetEditor::PreviewForwardEnd)
840 Объявляет — FDetailsViewArgs AssetDetailsArgs;
841 Записывает в AssetDetailsArgs.bHideSelectionTip значение true
842 Записывает в AssetDetailsArgs.NotifyHook значение this
844 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
845 Записывает в EditingAssetWidget значение PropertyModule.CreateDetailView(AssetDetailsArgs)
846 Вызывает EditingAssetWidget->SetObject(InteractionAsset)
849 Объявляет — const TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout("Standalone_PoseSearchInteractionAssetDatabaseEditor_Layout_v0.01") ->AddArea ( // Main application area FTabManager::NewPrimaryArea()->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.4f) ->AddTab(FInteractionAssetEditorTabs::AssetDetailsID, ETabState::OpenedTab) ->SetHideTabWell(false) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.6f) ->AddTab(FInteractionAssetEditorTabs::ViewportID, ETabState::OpenedTab) ->SetHideTabWell(false) ) );
871 Вызывает FAssetEditorToolkit::InitAssetEditor( Mode, InitToolkitHost, PoseSearchInteractionAssetEditorAppName, StandaloneDefaultLayout, true, true, InteractionAsset, false)
881 Вызывает RegenerateMenusAndToolbars()
```

<a id="sym-85075"></a>

## UE::PoseSearch::FInteractionAssetEditor::InitAssetEditor::__anon4fb779460802

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 819 · function

```
UE::PoseSearch::FInteractionAssetEditor::InitAssetEditor::__anon4fb779460802()
```

Лямбда AST · строки 819–821

```
818 Захват лямбды — [this]
820 Возвращает ViewModel->GetPlayTime()
```

<a id="sym-85076"></a>

## UE::PoseSearch::FInteractionAssetEditor::InitAssetEditor::__anon4fb779460902

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 823 · function

```
UE::PoseSearch::FInteractionAssetEditor::InitAssetEditor::__anon4fb779460902()
```

Лямбда AST · строки 823–825

```
822 Захват лямбды — [this]
824 Возвращает ViewModel->GetPreviewPlayRange()
```

<a id="sym-85077"></a>

## UE::PoseSearch::FInteractionAssetEditor::InitAssetEditor::__anon4fb779460a02

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 827 · function

```
UE::PoseSearch::FInteractionAssetEditor::InitAssetEditor::__anon4fb779460a02(float NewScrubPosition, bool bScrubbing)
```

Лямбда AST · строки 827–829

```
826 Захват лямбды — [this]
828 Вызывает ViewModel->SetPlayTime(NewScrubPosition, !bScrubbing)
```

<a id="sym-85078"></a>

## UE::PoseSearch::FInteractionAssetEditor::RegisterTabSpawners

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 884 · function

```
void UE::PoseSearch::FInteractionAssetEditor::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 884–905

```
886 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory( LOCTEXT("WorkspaceMenu_PoseSearchInteractionAssetEditor", "Pose Search Interaction Asset Editor"))
888 Объявляет — TSharedRef<FWorkspaceItem> WorkspaceMenuCategoryRef = WorkspaceMenuCategory.ToSharedRef();
890 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
892 Вызывает InTabManager->RegisterTabSpawner( FInteractionAssetEditorTabs::ViewportID, FOnSpawnTab::CreateSP(this, &FInteractionAssetEditor::SpawnTab_Viewport)) .SetDisplayName(LOCTEXT("ViewportTab", "Viewport")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.EventGraph_16x"))
899 Вызывает InTabManager->RegisterTabSpawner( FInteractionAssetEditorTabs::AssetDetailsID, FOnSpawnTab::CreateSP(this, &FInteractionAssetEditor::SpawnTab_AssetDetails)) .SetDisplayName(LOCTEXT("PoseSearchInteractionAssetDetailsTab", "Pose Search Interaction Asset Details")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
```

<a id="sym-85079"></a>

## UE::PoseSearch::FInteractionAssetEditor::UnregisterTabSpawners

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 907 · function

```
void UE::PoseSearch::FInteractionAssetEditor::UnregisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 907–913

```
909 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
911 Вызывает InTabManager->UnregisterTabSpawner(FInteractionAssetEditorTabs::ViewportID)
912 Вызывает InTabManager->UnregisterTabSpawner(FInteractionAssetEditorTabs::AssetDetailsID)
```

<a id="sym-85080"></a>

## UE::PoseSearch::FInteractionAssetEditor::GetToolkitFName

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 915 · function

```
FName UE::PoseSearch::FInteractionAssetEditor::GetToolkitFName() const
```

Возвращает результат FName с аргументами "PoseSearchInteractionAssetEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 915–918

```
917 Возвращает FName("PoseSearchInteractionAssetEditor")
```

<a id="sym-85081"></a>

## UE::PoseSearch::FInteractionAssetEditor::GetBaseToolkitName

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 920 · function

```
FText UE::PoseSearch::FInteractionAssetEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "PoseSearchInteractionAssetEditorAppLabel", "Pose Search Interaction Asset Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 920–923

```
922 Возвращает LOCTEXT("PoseSearchInteractionAssetEditorAppLabel", "Pose Search Interaction Asset Editor")
```

<a id="sym-85082"></a>

## UE::PoseSearch::FInteractionAssetEditor::GetToolkitName

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 925 · function

```
FText UE::PoseSearch::FInteractionAssetEditor::GetToolkitName() const
```

AST · строки 925–930

```
927 Объявляет — FFormatNamedArguments Args;
928 Вызывает Args.Add(TEXT("AssetName"), FText::FromString(GetNameSafe(GetInteractionAsset())))
929 Возвращает FText::Format(LOCTEXT("PoseSearchInteractionAssetEditorToolkitName", "{AssetName}"), Args)
```

<a id="sym-85083"></a>

## UE::PoseSearch::FInteractionAssetEditor::GetWorldCentricTabColorScale

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 932 · function

```
FLinearColor UE::PoseSearch::FInteractionAssetEditor::GetWorldCentricTabColorScale() const
```

AST · строки 932–935

```
934 Возвращает FLinearColor::White
```

<a id="sym-85084"></a>

## UE::PoseSearch::FInteractionAssetEditor::GetWorldCentricTabPrefix

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 937 · function

```
FString UE::PoseSearch::FInteractionAssetEditor::GetWorldCentricTabPrefix() const
```

Возвращает результат TEXT с аргументами "PoseSearchInteractionAssetEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 937–940

```
939 Возвращает TEXT("PoseSearchInteractionAssetEditor")
```

<a id="sym-85085"></a>

## UE::PoseSearch::FInteractionAssetEditor::SetPreviewProperties

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 942 · function

```
void UE::PoseSearch::FInteractionAssetEditor::SetPreviewProperties(float AnimAssetTime,const FVector & AnimAssetBlendParameters,bool bAnimAssetPlaying)
```

Передаёт управление ViewModel->SetPreviewProperties с аргументами AnimAssetTime, AnimAssetBlendParameters, bAnimAssetPlaying. Сам вызов записан как отдельная инструкция.

AST · строки 942–945

```
944 Вызывает ViewModel->SetPreviewProperties(AnimAssetTime, AnimAssetBlendParameters, bAnimAssetPlaying)
```

<a id="sym-85086"></a>

## UE::PoseSearch::FInteractionAssetEditor::SpawnTab_Viewport

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 947 · function

```
TSharedRef<SDockTab> UE::PoseSearch::FInteractionAssetEditor::SpawnTab_Viewport(const FSpawnTabArgs & Args)
```

AST · строки 947–959

```
949 Вызывает check(Args.GetTabId() == FInteractionAssetEditorTabs::ViewportID)
951 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab).Label(LOCTEXT("ViewportTab_Title", "Viewport"));
953 Если (PreviewWidget.IsValid())
955   Вызывает SpawnedTab->SetContent(PreviewWidget.ToSharedRef())
958 Возвращает SpawnedTab
```

<a id="sym-85087"></a>

## UE::PoseSearch::FInteractionAssetEditor::SpawnTab_AssetDetails

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetEditor.cpp, строка 961 · function

```
TSharedRef<SDockTab> UE::PoseSearch::FInteractionAssetEditor::SpawnTab_AssetDetails(const FSpawnTabArgs & Args)
```

AST · строки 961–970

```
963 Вызывает check(Args.GetTabId() == FInteractionAssetEditorTabs::AssetDetailsID)
965 Возвращает SNew(SDockTab) .Label(LOCTEXT("PoseSearchInteractionAsset_Details_Title", "Pose Search Interaction Asset Details")) [ EditingAssetWidget.ToSharedRef() ]
```

<a id="sym-85088"></a>

## UPoseSearchInteractionAssetFactory::UPoseSearchInteractionAssetFactory

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetFactory.cpp, строка 10 · function

```
UPoseSearchInteractionAssetFactory::UPoseSearchInteractionAssetFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–16

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в bCreateNew значение true
14 Записывает в bEditAfterNew значение true
15 Записывает в SupportedClass значение UPoseSearchInteractionAsset::StaticClass()
```

<a id="sym-85089"></a>

## UPoseSearchInteractionAssetFactory::FactoryCreateNew

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetFactory.cpp, строка 18 · function

```
UObject * UPoseSearchInteractionAssetFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 18–21

```
20 Возвращает NewObject<UPoseSearchInteractionAsset>(InParent, Class, Name, Flags)
```

<a id="sym-85090"></a>

## UPoseSearchInteractionAssetFactory::GetDefaultNewAssetName

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchInteractionAssetFactory.cpp, строка 23 · function

```
FString UPoseSearchInteractionAssetFactory::GetDefaultNewAssetName() const
```

AST · строки 23–26

```
25 Возвращает FString(TEXT("NewPoseSearchInteractionAsset"))
```

<a id="sym-85091"></a>

## UPoseSearchMeshComponent::Initialize

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchMeshComponent.cpp, строка 8 · function

```
void UPoseSearchMeshComponent::Initialize(const FTransform & InComponentToWorld)
```

AST · строки 8–28

```
10 Вызывает SetComponentToWorld(InComponentToWorld)
12 Если (USkinnedAsset* CurrSkinnedAsset = GetSkinnedAsset())
14   Объявляет — const FReferenceSkeleton& SkeletalMeshRefSkeleton = CurrSkinnedAsset->GetRefSkeleton();
17   Цикл — for (int32 BaseIndex = 0; BaseIndex < 2; ++BaseIndex)
19     Вызывает BoneVisibilityStates[BaseIndex].SetNum(SkeletalMeshRefSkeleton.GetNum())
20     Цикл — for (int32 BoneIndex = 0; BoneIndex < SkeletalMeshRefSkeleton.GetNum(); BoneIndex++)
22       Записывает в BoneVisibilityStates[BaseIndex][BoneIndex] значение BVS_ExplicitlyHidden
26   Вызывает Refresh()
```

<a id="sym-85092"></a>

## UPoseSearchMeshComponent::Refresh

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchMeshComponent.cpp, строка 30 · function

```
void UPoseSearchMeshComponent::Refresh()
```

AST · строки 30–43

```
33 Записывает в bNeedToFlipSpaceBaseBuffers значение true
34 Записывает в bHasValidBoneTransform значение false
35 Вызывает FlipEditableSpaceBases()
36 Записывает в bHasValidBoneTransform значение true
38 Вызывает InvalidateCachedBounds()
39 Вызывает UpdateBounds()
40 Вызывает MarkRenderTransformDirty()
41 Вызывает MarkRenderDynamicDataDirty()
42 Вызывает MarkRenderStateDirty()
```

<a id="sym-85093"></a>

## UPoseSearchMeshComponent::Refresh

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchMeshComponent.h, строка 14 · prototype

```
void UPoseSearchMeshComponent::Refresh()
```

[Разбор связанной реализации](symbols-0086.md#sym-85092)

<a id="sym-85094"></a>

## UPoseSearchMeshComponent::Initialize

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchMeshComponent.h, строка 15 · prototype

```
void UPoseSearchMeshComponent::Initialize(const FTransform & InComponentToWorld)
```

[Разбор связанной реализации](symbols-0086.md#sym-85091)

<a id="sym-85095"></a>

## UPoseSearchNormalizationSetFactory::UPoseSearchNormalizationSetFactory

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchNormalizationSetFactory.cpp, строка 10 · function

```
UPoseSearchNormalizationSetFactory::UPoseSearchNormalizationSetFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–16

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в bCreateNew значение true
14 Записывает в bEditAfterNew значение true
15 Записывает в SupportedClass значение UPoseSearchNormalizationSet::StaticClass()
```

<a id="sym-85096"></a>

## UPoseSearchNormalizationSetFactory::FactoryCreateNew

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchNormalizationSetFactory.cpp, строка 18 · function

```
UObject * UPoseSearchNormalizationSetFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 18–21

```
20 Возвращает NewObject<UPoseSearchNormalizationSet>(InParent, Class, Name, Flags)
```

<a id="sym-85097"></a>

## UPoseSearchNormalizationSetFactory::GetDefaultNewAssetName

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchNormalizationSetFactory.cpp, строка 23 · function

```
FString UPoseSearchNormalizationSetFactory::GetDefaultNewAssetName() const
```

AST · строки 23–26

```
25 Возвращает FString(TEXT("NewPoseSearchNormalizationSet"))
```

<a id="sym-85098"></a>

## UPoseSearchSchemaFactory::UPoseSearchSchemaFactory

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchSchemaFactory.cpp, строка 15 · function

```
UPoseSearchSchemaFactory::UPoseSearchSchemaFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–21

```
16 Инициализирует — : Super(ObjectInitializer)
18 Записывает в bCreateNew значение true
19 Записывает в bEditAfterNew значение true
20 Записывает в SupportedClass значение UPoseSearchSchema::StaticClass()
```

<a id="sym-85099"></a>

## UPoseSearchSchemaFactory::OnTargetSkeletonSelected

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchSchemaFactory.cpp, строка 23 · function

```
void UPoseSearchSchemaFactory::OnTargetSkeletonSelected(const FAssetData & SelectedAsset)
```

AST · строки 23–27

```
25 Записывает в TargetSkeleton значение Cast<USkeleton>(SelectedAsset.GetAsset())
26 Вызывает PickerWindow->RequestDestroyWindow()
```

<a id="sym-85100"></a>

## UPoseSearchSchemaFactory::ConfigureProperties

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchSchemaFactory.cpp, строка 29 · function

```
bool UPoseSearchSchemaFactory::ConfigureProperties()
```

AST · строки 29–62

```
32 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
34 Объявляет — FAssetPickerConfig AssetPickerConfig;
37 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(USkeleton::StaticClass()->GetClassPathName())
38 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
41 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateUObject(this, &UPoseSearchSchemaFactory::OnTargetSkeletonSelected)
44 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
46 Записывает в PickerWindow значение SNew(SWindow) .Title(LOCTEXT("CreatePoseSearchSchemaOptions", "Pick Skeleton")) .ClientSize(FVector2D(500, 600)) .SupportsMinimize(false) .SupportsMaximize(false) [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush("Menu.Background") ) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ] ]
58 Вызывает GEditor->EditorAddModalWindow(PickerWindow.ToSharedRef())
59 Вызывает PickerWindow.Reset()
61 Возвращает TargetSkeleton != nullptr
```

<a id="sym-85101"></a>

## UPoseSearchSchemaFactory::FactoryCreateNew

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchSchemaFactory.cpp, строка 64 · function

```
UObject * UPoseSearchSchemaFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 64–74

```
66 Объявляет — UPoseSearchSchema* Schema = nullptr;
67 Если (TargetSkeleton)
69   Записывает в Schema значение NewObject<UPoseSearchSchema>(InParent, Class, Name, Flags)
70   Вызывает Schema->AddSkeleton(TargetSkeleton)
71   Вызывает Schema->AddDefaultChannels()
73 Возвращает Schema
```

<a id="sym-85102"></a>

## UPoseSearchSchemaFactory::GetDefaultNewAssetName

Plugins/Animation/PoseSearch/Source/Editor/Private/PoseSearchSchemaFactory.cpp, строка 76 · function

```
FString UPoseSearchSchemaFactory::GetDefaultNewAssetName() const
```

AST · строки 76–79

```
78 Возвращает FString(TEXT("NewPoseSearchSchema"))
```

<a id="sym-85103"></a>

## UE::PoseSearch::SDatabaseViewport::Construct

Plugins/Animation/PoseSearch/Source/Editor/Private/SPoseSearchDatabaseViewport.cpp, строка 18 · function

```
void UE::PoseSearch::SDatabaseViewport::Construct(const FArguments & InArgs,const FDatabasePreviewRequiredArgs & InRequiredArgs)
```

AST · строки 18–30

```
22 Записывает в PreviewScenePtr значение InRequiredArgs.PreviewScene
23 Записывает в AssetEditorPtr значение InRequiredArgs.AssetEditor
25 Вызывает SEditorViewport::Construct( SEditorViewport::FArguments() .IsEnabled(FSlateApplication::Get().GetNormalExecutionAttribute()) .AddMetaData<FTagMetaData>(TEXT("AnimationTools.Viewport")) )
```

<a id="sym-85104"></a>

## UE::PoseSearch::SDatabaseViewport::OnToggleDisplayRootMotionSpeed

Plugins/Animation/PoseSearch/Source/Editor/Private/SPoseSearchDatabaseViewport.cpp, строка 32 · function

```
void UE::PoseSearch::SDatabaseViewport::OnToggleDisplayRootMotionSpeed()
```

AST · строки 32–36

```
34 Вызывает AssetEditorPtr.Pin()->GetViewModelSharedPtr().ToSharedRef()->ToggleDisplayRootMotionSpeed()
35 Вызывает Invalidate()
```

<a id="sym-85105"></a>

## UE::PoseSearch::SDatabaseViewport::IsDisplayRootMotionSpeedChecked

Plugins/Animation/PoseSearch/Source/Editor/Private/SPoseSearchDatabaseViewport.cpp, строка 38 · function

```
bool UE::PoseSearch::SDatabaseViewport::IsDisplayRootMotionSpeedChecked() const
```

AST · строки 38–41

```
40 Возвращает AssetEditorPtr.Pin()->GetViewModelSharedPtr().ToSharedRef()->IsDisplayRootMotionSpeedChecked()
```

<a id="sym-85106"></a>

## UE::PoseSearch::SDatabaseViewport::OnToggleQuantizeAnimationToPoseData

Plugins/Animation/PoseSearch/Source/Editor/Private/SPoseSearchDatabaseViewport.cpp, строка 43 · function

```
void UE::PoseSearch::SDatabaseViewport::OnToggleQuantizeAnimationToPoseData()
```

AST · строки 43–47

```
45 Вызывает AssetEditorPtr.Pin()->GetViewModelSharedPtr().ToSharedRef()->ToggleQuantizeAnimationToPoseData()
46 Вызывает Invalidate()
```

<a id="sym-85107"></a>

## UE::PoseSearch::SDatabaseViewport::IsQuantizeAnimationToPoseDataChecked

Plugins/Animation/PoseSearch/Source/Editor/Private/SPoseSearchDatabaseViewport.cpp, строка 49 · function

```
bool UE::PoseSearch::SDatabaseViewport::IsQuantizeAnimationToPoseDataChecked() const
```

AST · строки 49–52

```
51 Возвращает AssetEditorPtr.Pin()->GetViewModelSharedPtr().ToSharedRef()->IsQuantizeAnimationToPoseDataChecked()
```

<a id="sym-85108"></a>

## UE::PoseSearch::SDatabaseViewport::OnToggleShowBones

Plugins/Animation/PoseSearch/Source/Editor/Private/SPoseSearchDatabaseViewport.cpp, строка 54 · function

```
void UE::PoseSearch::SDatabaseViewport::OnToggleShowBones()
```

AST · строки 54–58

```
56 Вызывает AssetEditorPtr.Pin()->GetViewModelSharedPtr().ToSharedRef()->ToggleShowBones()
57 Вызывает Invalidate()
```

<a id="sym-85109"></a>

## UE::PoseSearch::SDatabaseViewport::IsShowBonesChecked

Plugins/Animation/PoseSearch/Source/Editor/Private/SPoseSearchDatabaseViewport.cpp, строка 60 · function

```
bool UE::PoseSearch::SDatabaseViewport::IsShowBonesChecked() const
```

AST · строки 60–63

```
62 Возвращает AssetEditorPtr.Pin()->GetViewModelSharedPtr().ToSharedRef()->IsShowBonesChecked()
```

<a id="sym-85110"></a>

## UE::PoseSearch::SDatabaseViewport::OnToggleDisplayBlockTransition

Plugins/Animation/PoseSearch/Source/Editor/Private/SPoseSearchDatabaseViewport.cpp, строка 65 · function

```
void UE::PoseSearch::SDatabaseViewport::OnToggleDisplayBlockTransition()
```

AST · строки 65–69

```
67 Вызывает AssetEditorPtr.Pin()->GetViewModelSharedPtr().ToSharedRef()->ToggleDisplayBlockTransition()
68 Вызывает Invalidate()
```

<a id="sym-85111"></a>

## UE::PoseSearch::SDatabaseViewport::IsDisplayBlockTransitionChecked

Plugins/Animation/PoseSearch/Source/Editor/Private/SPoseSearchDatabaseViewport.cpp, строка 71 · function

```
bool UE::PoseSearch::SDatabaseViewport::IsDisplayBlockTransitionChecked() const
```

AST · строки 71–74

```
73 Возвращает AssetEditorPtr.Pin()->GetViewModelSharedPtr().ToSharedRef()->IsDisplayBlockTransitionChecked()
```

<a id="sym-85112"></a>

## UE::PoseSearch::SDatabaseViewport::OnToggleDisplayEventData

Plugins/Animation/PoseSearch/Source/Editor/Private/SPoseSearchDatabaseViewport.cpp, строка 76 · function

```
void UE::PoseSearch::SDatabaseViewport::OnToggleDisplayEventData()
```

AST · строки 76–80

```
78 Вызывает AssetEditorPtr.Pin()->GetViewModelSharedPtr().ToSharedRef()->ToggleDisplayEventData()
79 Вызывает Invalidate()
```

<a id="sym-85113"></a>

## UE::PoseSearch::SDatabaseViewport::IsDisplayEventDataChecked

Plugins/Animation/PoseSearch/Source/Editor/Private/SPoseSearchDatabaseViewport.cpp, строка 82 · function

```
bool UE::PoseSearch::SDatabaseViewport::IsDisplayEventDataChecked() const
```

AST · строки 82–85

```
84 Возвращает AssetEditorPtr.Pin()->GetViewModelSharedPtr().ToSharedRef()->IsDisplayEventDataChecked()
```

<a id="sym-85114"></a>

## UE::PoseSearch::SDatabaseViewport::BindCommands

Plugins/Animation/PoseSearch/Source/Editor/Private/SPoseSearchDatabaseViewport.cpp, строка 87 · function

```
void UE::PoseSearch::SDatabaseViewport::BindCommands()
```

AST · строки 87–122

```
89 Вызывает SEditorViewport::BindCommands()
91 Объявляет — const FDatabaseEditorCommands& Commands = FDatabaseEditorCommands::Get();
93 Вызывает CommandList->MapAction( Commands.ShowDisplayRootMotionSpeed, FExecuteAction::CreateSP(this, &SDatabaseViewport::OnToggleDisplayRootMotionSpeed), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDatabaseViewport::IsDisplayRootMotionSpeedChecked))
99 Вызывает CommandList->MapAction( Commands.ShowQuantizeAnimationToPoseData, FExecuteAction::CreateSP(this, &SDatabaseViewport::OnToggleQuantizeAnimationToPoseData), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDatabaseViewport::IsQuantizeAnimationToPoseDataChecked))
105 Вызывает CommandList->MapAction( Commands.ShowBones, FExecuteAction::CreateSP(this, &SDatabaseViewport::OnToggleShowBones), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDatabaseViewport::IsShowBonesChecked))
111 Вызывает CommandList->MapAction( Commands.ShowDisplayBlockTransition, FExecuteAction::CreateSP(this, &SDatabaseViewport::OnToggleDisplayBlockTransition), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDatabaseViewport::IsDisplayBlockTransitionChecked))
117 Вызывает CommandList->MapAction( Commands.ShowDisplayEventData, FExecuteAction::CreateSP(this, &SDatabaseViewport::OnToggleDisplayEventData), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDatabaseViewport::IsDisplayEventDataChecked))
```

<a id="sym-85115"></a>

## UE::PoseSearch::SDatabaseViewport::MakeEditorViewportClient

Plugins/Animation/PoseSearch/Source/Editor/Private/SPoseSearchDatabaseViewport.cpp, строка 124 · function

```
TSharedRef<FEditorViewportClient> UE::PoseSearch::SDatabaseViewport::MakeEditorViewportClient()
```

AST · строки 124–136

```
126 Записывает в ViewportClient значение MakeShared<FDatabaseViewportClient>( PreviewScenePtr.Pin().ToSharedRef(), SharedThis(this), AssetEditorPtr.Pin().ToSharedRef())
130 Записывает в ViewportClient->ViewportType значение LVT_Perspective
131 Записывает в ViewportClient->bSetListenerPosition значение false
132 Вызывает ViewportClient->SetViewLocation(EditorViewportDefs::DefaultPerspectiveViewLocation)
133 Вызывает ViewportClient->SetViewRotation(EditorViewportDefs::DefaultPerspectiveViewRotation)
135 Возвращает ViewportClient.ToSharedRef()
```

<a id="sym-85116"></a>

## UE::PoseSearch::SDatabaseViewport::BuildViewportToolbar

Plugins/Animation/PoseSearch/Source/Editor/Private/SPoseSearchDatabaseViewport.cpp, строка 138 · function

```
TSharedPtr<SWidget> UE::PoseSearch::SDatabaseViewport::BuildViewportToolbar()
```

AST · строки 138–141

```
140 Возвращает SAssignNew(ViewportToolbar, SPoseSearchDatabaseViewportToolBar, SharedThis(this))
```

<a id="sym-85117"></a>

## UE::PoseSearch::SDatabaseViewport::GetViewportWidget

Plugins/Animation/PoseSearch/Source/Editor/Private/SPoseSearchDatabaseViewport.cpp, строка 144 · function

```
TSharedRef<SEditorViewport> UE::PoseSearch::SDatabaseViewport::GetViewportWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает SharedThis(this)
```

<a id="sym-85118"></a>

## UE::PoseSearch::SDatabaseViewport::GetExtenders

Plugins/Animation/PoseSearch/Source/Editor/Private/SPoseSearchDatabaseViewport.cpp, строка 149 · function

```
TSharedPtr<FExtender> UE::PoseSearch::SDatabaseViewport::GetExtenders() const
```

AST · строки 149–153

```
151 Объявляет — TSharedPtr<FExtender> Result(MakeShareable(new FExtender));
152 Возвращает Result
```

<a id="sym-85119"></a>

## UE::PoseSearch::SDatabaseViewport::OnFloatingButtonClicked

Plugins/Animation/PoseSearch/Source/Editor/Private/SPoseSearchDatabaseViewport.cpp, строка 155 · function

```
void UE::PoseSearch::SDatabaseViewport::OnFloatingButtonClicked()
```

AST · строки 155–157

```
156 Пустое тело функции.
```

<a id="sym-85120"></a>

## UE::PoseSearch::SDatabasePreview::Construct

Plugins/Animation/PoseSearch/Source/Editor/Private/SPoseSearchDatabaseViewport.cpp, строка 159 · function

```
void UE::PoseSearch::SDatabasePreview::Construct(const FArguments & InArgs,const FDatabasePreviewRequiredArgs & InRequiredArgs)
```

AST · строки 159–260

```
161 Записывает в SliderColor значение InArgs._SliderColor
162 Записывает в SliderScrubTime значение InArgs._SliderScrubTime
163 Записывает в SliderViewRange значение InArgs._SliderViewRange
164 Записывает в OnSliderScrubPositionChanged значение InArgs._OnSliderScrubPositionChanged
166 Записывает в OnBackwardEnd значение InArgs._OnBackwardEnd
167 Записывает в OnBackwardStep значение InArgs._OnBackwardStep
168 Записывает в OnBackward значение InArgs._OnBackward
169 Записывает в OnPause значение InArgs._OnPause
170 Записывает в OnForward значение InArgs._OnForward
171 Записывает в OnForwardStep значение InArgs._OnForwardStep
172 Записывает в OnForwardEnd значение InArgs._OnForwardEnd
174 Объявляет — FSlimHorizontalToolBarBuilder ToolBarBuilder( TSharedPtr<const FUICommandList>(), FMultiBoxCustomization::None, nullptr, true);
179 Объявляет — auto AddToolBarButton = [&ToolBarBuilder](FName ButtonImageName, FOnButtonClickedEvent& OnClicked) { ToolBarBuilder.AddToolBarWidget( SNew(SButton) .ButtonStyle(FAppStyle::Get(), "Animation.PlayControlsButton") .OnClicked_Lambda([&OnClicked]() { if (OnClicked.IsBound()) { OnClicked.Execute(); return FReply::Handled(); } return FReply::Unhandled(); }) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Image(FAppStyle::Get().GetBrush(ButtonImageName)) ]); };
201 Вызывает ToolBarBuilder.BeginSection("Preview")
203 Вызывает AddToolBarButton("Animation.Backward_End", OnBackwardEnd)
204 Вызывает AddToolBarButton("Animation.Backward_Step", OnBackwardStep)
205 Вызывает AddToolBarButton("Animation.Backward", OnBackward)
206 Вызывает AddToolBarButton("Animation.Pause", OnPause)
207 Вызывает AddToolBarButton("Animation.Forward", OnForward)
208 Вызывает AddToolBarButton("Animation.Forward_Step", OnForwardStep)
209 Вызывает AddToolBarButton("Animation.Forward_End", OnForwardEnd)
212 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SDatabaseViewport, InRequiredArgs) ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ ToolBarBuilder.MakeWidget() ] +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SSimpleTimeSlider) .ClampRangeHighlightSize(0.15f) .ClampRangeHighlightColor_Lambda([this]() { return SliderColor.Get(); }) .ScrubPosition_Lambda([this]() { return SliderScrubTime.Get(); }) .ViewRange_Lambda([this]() { return SliderViewRange.Get(); }) .ClampRange_Lambda([this]() { return SliderViewRange.Get(); }) .OnScrubPositionChanged_Lambda([this](double NewScrubTime, bool bIsScrubbing) { if (bIsScrubbing) { OnSliderScrubPositionChanged.ExecuteIfBound(NewScrubTime, bIsScrubbing); } }) ] ] ]
```

<a id="sym-85121"></a>

## UE::PoseSearch::SDatabasePreview::Construct::__anonaa14aa470102

Plugins/Animation/PoseSearch/Source/Editor/Private/SPoseSearchDatabaseViewport.cpp, строка 180 · function

```
UE::PoseSearch::SDatabasePreview::Construct::__anonaa14aa470102(FName ButtonImageName, FOnButtonClickedEvent& OnClicked)
```

Лямбда AST · строки 180–198

```
179 Захват лямбды — [&ToolBarBuilder]
181 Вызывает ToolBarBuilder.AddToolBarWidget( SNew(SButton) .ButtonStyle(FAppStyle::Get(), "Animation.PlayControlsButton") .OnClicked_Lambda([&OnClicked]() { if (OnClicked.IsBound()) { OnClicked.Execute(); return FReply::Handled(); } return FReply::Unhandled(); }) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Image(FAppStyle::Get().GetBrush(ButtonImageName)) ])
```

<a id="sym-85122"></a>

## UE::PoseSearch::SDatabasePreview::Construct::__anonaa14aa470102::__anonaa14aa470202

Plugins/Animation/PoseSearch/Source/Editor/Private/SPoseSearchDatabaseViewport.cpp, строка 185 · function

```
UE::PoseSearch::SDatabasePreview::Construct::__anonaa14aa470102::__anonaa14aa470202()
```

Лямбда AST · строки 185–192

```
184 Захват лямбды — [&OnClicked]
186 Если (OnClicked.IsBound())
188   Вызывает OnClicked.Execute()
189   Возвращает FReply::Handled()
191 Возвращает FReply::Unhandled()
```

<a id="sym-85123"></a>

## UE::PoseSearch::SDatabasePreview::Construct::__anonaa14aa470302

Plugins/Animation/PoseSearch/Source/Editor/Private/SPoseSearchDatabaseViewport.cpp, строка 235 · function

```
UE::PoseSearch::SDatabasePreview::Construct::__anonaa14aa470302()
```

Лямбда AST · строки 235–237

```
234 Захват лямбды — [this]
236 Возвращает SliderColor.Get()
```

<a id="sym-85124"></a>

## UE::PoseSearch::SDatabasePreview::Construct::__anonaa14aa470402

Plugins/Animation/PoseSearch/Source/Editor/Private/SPoseSearchDatabaseViewport.cpp, строка 239 · function

```
UE::PoseSearch::SDatabasePreview::Construct::__anonaa14aa470402()
```

Лямбда AST · строки 239–241

```
238 Захват лямбды — [this]
240 Возвращает SliderScrubTime.Get()
```

<a id="sym-85125"></a>

## UE::PoseSearch::SDatabasePreview::Construct::__anonaa14aa470502

Plugins/Animation/PoseSearch/Source/Editor/Private/SPoseSearchDatabaseViewport.cpp, строка 243 · function

```
UE::PoseSearch::SDatabasePreview::Construct::__anonaa14aa470502()
```

Лямбда AST · строки 243–245

```
242 Захват лямбды — [this]
244 Возвращает SliderViewRange.Get()
```

<a id="sym-85126"></a>

## UE::PoseSearch::SDatabasePreview::Construct::__anonaa14aa470602

Plugins/Animation/PoseSearch/Source/Editor/Private/SPoseSearchDatabaseViewport.cpp, строка 247 · function

```
UE::PoseSearch::SDatabasePreview::Construct::__anonaa14aa470602()
```

Лямбда AST · строки 247–249

```
246 Захват лямбды — [this]
248 Возвращает SliderViewRange.Get()
```

<a id="sym-85127"></a>

## UE::PoseSearch::SDatabasePreview::Construct::__anonaa14aa470702

Plugins/Animation/PoseSearch/Source/Editor/Private/SPoseSearchDatabaseViewport.cpp, строка 251 · function

```
UE::PoseSearch::SDatabasePreview::Construct::__anonaa14aa470702(double NewScrubTime, bool bIsScrubbing)
```

Лямбда AST · строки 251–256

```
250 Захват лямбды — [this]
252 Если (bIsScrubbing)
254   Вызывает OnSliderScrubPositionChanged.ExecuteIfBound(NewScrubTime, bIsScrubbing)
```

<a id="sym-85128"></a>

## UE::PoseSearch::SPoseSearchDatabaseViewportToolBar::Construct

Plugins/Animation/PoseSearch/Source/Editor/Private/SPoseSearchDatabaseViewportToolbar.cpp, строка 12 · function

```
void UE::PoseSearch::SPoseSearchDatabaseViewportToolBar::Construct(const FArguments & InArgs,TSharedPtr<SDatabaseViewport> InViewport)
```

AST · строки 12–21

```
16 Вызывает SCommonEditorViewportToolbarBase::Construct( SCommonEditorViewportToolbarBase::FArguments() .AddRealtimeButton(false) .PreviewProfileController(MakeShared<FPreviewProfileController>()), InViewport)
```

<a id="sym-85129"></a>

## UE::PoseSearch::SPoseSearchDatabaseViewportToolBar::GenerateShowMenu

Plugins/Animation/PoseSearch/Source/Editor/Private/SPoseSearchDatabaseViewportToolbar.cpp, строка 23 · function

```
TSharedRef<SWidget> UE::PoseSearch::SPoseSearchDatabaseViewportToolBar::GenerateShowMenu() const
```

AST · строки 23–43

```
25 Вызывает GetInfoProvider().OnFloatingButtonClicked()
27 Объявляет — TSharedRef<SEditorViewport> ViewportRef = GetInfoProvider().GetViewportWidget();
29 Объявляет — const bool bInShouldCloseWindowAfterMenuSelection = true;
30 Объявляет — FMenuBuilder ShowMenuBuilder(bInShouldCloseWindowAfterMenuSelection, ViewportRef->GetCommandList());
32 Вызывает ShowMenuBuilder.BeginSection("Debug", LOCTEXT("ShowMenu_DebugLabel", "Debug"))
33 Объявляет — const FDatabaseEditorCommands& Commands = FDatabaseEditorCommands::Get();
34 Вызывает ShowMenuBuilder.AddMenuEntry(Commands.ShowDisplayRootMotionSpeed)
35 Вызывает ShowMenuBuilder.AddMenuEntry(Commands.ShowQuantizeAnimationToPoseData)
36 Вызывает ShowMenuBuilder.AddMenuEntry(Commands.ShowBones)
37 Вызывает ShowMenuBuilder.AddMenuEntry(Commands.ShowDisplayBlockTransition)
38 Вызывает ShowMenuBuilder.AddMenuEntry(Commands.ShowDisplayEventData)
39 Вызывает ShowMenuBuilder.EndSection()
42 Возвращает ShowMenuBuilder.MakeWidget()
```

<a id="sym-85130"></a>

## UE::PoseSearch::FTraceAnalyzer::FTraceAnalyzer

Plugins/Animation/PoseSearch/Source/Editor/Private/Trace/PoseSearchTraceAnalyzer.cpp, строка 15 · function

```
UE::PoseSearch::FTraceAnalyzer::FTraceAnalyzer(TraceServices::IAnalysisSession & InSession,FTraceProvider & InTraceProvider)
```

AST · строки 15–18

```
16 Инициализирует — : Session(InSession), TraceProvider(InTraceProvider)
17 Пустое тело функции.
```

<a id="sym-85131"></a>

## UE::PoseSearch::FTraceAnalyzer::OnAnalysisBegin

Plugins/Animation/PoseSearch/Source/Editor/Private/Trace/PoseSearchTraceAnalyzer.cpp, строка 20 · function

```
void UE::PoseSearch::FTraceAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 20–27

```
22 Объявляет — FInterfaceBuilder& Builder = Context.InterfaceBuilder;
24 Вызывает Builder.RouteEvent(RouteId_MotionMatchingState, "PoseSearch", "MotionMatchingState")
25 Вызывает Builder.RouteEvent(RouteId_MotionMatchingState2, "PoseSearch", "MotionMatchingState2")
26 Вызывает Builder.RouteEvent(RouteId_MotionMatchingState3, "PoseSearch", "MotionMatchingState3")
```

<a id="sym-85132"></a>

## UE::PoseSearch::FTraceAnalyzer::OnEvent

Plugins/Animation/PoseSearch/Source/Editor/Private/Trace/PoseSearchTraceAnalyzer.cpp, строка 29 · function

```
bool UE::PoseSearch::FTraceAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST · строки 29–61

```
31 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/PoseSearch::FTraceAnalyzer"))
33 Объявляет — TraceServices::FProviderEditScopeLock ProviderEditScope(TraceProvider);
35 Объявляет — FPoseSearchCustomVersion::Type CustomVersionType = FPoseSearchCustomVersion::BeforeCustomVersionWasAdded;
37 Выбор ветви — switch (RouteId)
39   Ветка RouteId_MotionMatchingState
41     Выходит из ближайшего цикла или switch — break;
42   Ветка RouteId_MotionMatchingState2
44     Записывает в CustomVersionType значение FPoseSearchCustomVersion::DeprecatedTrajectoryTypes
45     Выходит из ближайшего цикла или switch — break;
46   Ветка RouteId_MotionMatchingState3
48     Записывает в CustomVersionType значение FPoseSearchCustomVersion::AddedInterruptModeToDebugger
49     Выходит из ближайшего цикла или switch — break;
50   Ветка default
52     Вызывает checkNoEntry()
53     Выходит из ближайшего цикла или switch — break;
56 Объявляет — FTraceMotionMatchingStateMessage Message;
57 Вызывает Message.Input(CustomVersionType, Context.EventData.GetArrayView<uint8>("Data"))
58 Вызывает TraceProvider.AppendMotionMatchingState(Message, Context.EventTime.AsSeconds(Message.Cycle))
60 Возвращает true
```

<a id="sym-85133"></a>

## UE::PoseSearch::FTraceAnalyzer::FTraceAnalyzer

Plugins/Animation/PoseSearch/Source/Editor/Private/Trace/PoseSearchTraceAnalyzer.h, строка 24 · prototype

```
UE::PoseSearch::FTraceAnalyzer::FTraceAnalyzer(TraceServices::IAnalysisSession & InSession,FTraceProvider & InTraceProvider)
```

[Разбор связанной реализации](symbols-0086.md#sym-85130)

<a id="sym-85134"></a>

## UE::PoseSearch::FTraceAnalyzer::OnAnalysisBegin

Plugins/Animation/PoseSearch/Source/Editor/Private/Trace/PoseSearchTraceAnalyzer.h, строка 27 · prototype

```
void UE::PoseSearch::FTraceAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-0086.md#sym-85131)

<a id="sym-85135"></a>

## UE::PoseSearch::FTraceAnalyzer::OnEvent

Plugins/Animation/PoseSearch/Source/Editor/Private/Trace/PoseSearchTraceAnalyzer.h, строка 28 · prototype

```
bool UE::PoseSearch::FTraceAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0086.md#sym-85132)

<a id="sym-85136"></a>

## UE::PoseSearch::FTraceModule::GetModuleInfo

Plugins/Animation/PoseSearch/Source/Editor/Private/Trace/PoseSearchTraceModule.cpp, строка 12 · function

```
void UE::PoseSearch::FTraceModule::GetModuleInfo(TraceServices::FModuleInfo & OutModuleInfo)
```

AST · строки 12–16

```
14 Записывает в OutModuleInfo.Name значение ModuleName
15 Записывает в OutModuleInfo.DisplayName значение TEXT("PoseSearch")
```

<a id="sym-85137"></a>

## UE::PoseSearch::FTraceModule::OnAnalysisBegin

Plugins/Animation/PoseSearch/Source/Editor/Private/Trace/PoseSearchTraceModule.cpp, строка 18 · function

```
void UE::PoseSearch::FTraceModule::OnAnalysisBegin(TraceServices::IAnalysisSession & InSession)
```

AST · строки 18–24

```
21 Объявляет — TSharedPtr<FTraceProvider> PoseSearchProvider = MakeShared<FTraceProvider>(InSession);
22 Вызывает InSession.AddProvider(FTraceProvider::ProviderName, PoseSearchProvider)
23 Вызывает InSession.AddAnalyzer(new FTraceAnalyzer(InSession, *PoseSearchProvider))
```

<a id="sym-85138"></a>

## UE::PoseSearch::FTraceModule::GetLoggers

Plugins/Animation/PoseSearch/Source/Editor/Private/Trace/PoseSearchTraceModule.cpp, строка 26 · function

```
void UE::PoseSearch::FTraceModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

AST · строки 26–29

```
28 Вызывает OutLoggers.Add(TEXT("PoseSearch"))
```

<a id="sym-85139"></a>

## UE::PoseSearch::FTraceModule::GenerateReports

Plugins/Animation/PoseSearch/Source/Editor/Private/Trace/PoseSearchTraceModule.cpp, строка 31 · function

```
void UE::PoseSearch::FTraceModule::GenerateReports(const TraceServices::IAnalysisSession & Session,const TCHAR * CmdLine,const TCHAR * OutputDirectory)
```

AST · строки 31–33

```
32 Пустое тело функции.
```

<a id="sym-85140"></a>

## UE::PoseSearch::FTraceModule::FTraceModule

Plugins/Animation/PoseSearch/Source/Editor/Private/Trace/PoseSearchTraceModule.h, строка 17 · prototype

```
UE::PoseSearch::FTraceModule::FTraceModule()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-85141"></a>

## UE::PoseSearch::FTraceModule::~FTraceModule

Plugins/Animation/PoseSearch/Source/Editor/Private/Trace/PoseSearchTraceModule.h, строка 18 · prototype

```
UE::PoseSearch::FTraceModule::~FTraceModule()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-85142"></a>

## UE::PoseSearch::FTraceModule::GetModuleInfo

Plugins/Animation/PoseSearch/Source/Editor/Private/Trace/PoseSearchTraceModule.h, строка 23 · prototype

```
void UE::PoseSearch::FTraceModule::GetModuleInfo(TraceServices::FModuleInfo & OutModuleInfo)
```

[Разбор связанной реализации](symbols-0086.md#sym-85136)

<a id="sym-85143"></a>

## UE::PoseSearch::FTraceModule::OnAnalysisBegin

Plugins/Animation/PoseSearch/Source/Editor/Private/Trace/PoseSearchTraceModule.h, строка 24 · prototype

```
void UE::PoseSearch::FTraceModule::OnAnalysisBegin(TraceServices::IAnalysisSession & InSession)
```

[Разбор связанной реализации](symbols-0086.md#sym-85137)

<a id="sym-85144"></a>

## UE::PoseSearch::FTraceModule::GetLoggers

Plugins/Animation/PoseSearch/Source/Editor/Private/Trace/PoseSearchTraceModule.h, строка 25 · prototype

```
void UE::PoseSearch::FTraceModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

[Разбор связанной реализации](symbols-0086.md#sym-85138)

<a id="sym-85145"></a>

## UE::PoseSearch::FTraceModule::GenerateReports

Plugins/Animation/PoseSearch/Source/Editor/Private/Trace/PoseSearchTraceModule.h, строка 26 · prototype

```
void UE::PoseSearch::FTraceModule::GenerateReports(const TraceServices::IAnalysisSession & Session,const TCHAR * CmdLine,const TCHAR * OutputDirectory)
```

[Разбор связанной реализации](symbols-0086.md#sym-85139)

<a id="sym-85146"></a>

## UE::PoseSearch::FTraceModule::GetCommandLineArgument

Plugins/Animation/PoseSearch/Source/Editor/Private/Trace/PoseSearchTraceModule.h, строка 27 · function

```
const TCHAR * UE::PoseSearch::FTraceModule::GetCommandLineArgument()
```

Возвращает результат TEXT с аргументами "posesearchtrace". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает TEXT("posesearchtrace")
```

<a id="sym-85147"></a>

## UE::PoseSearch::FTraceProvider::FTraceProvider

Plugins/Animation/PoseSearch/Source/Editor/Private/Trace/PoseSearchTraceProvider.cpp, строка 12 · function

```
UE::PoseSearch::FTraceProvider::FTraceProvider(TraceServices::IAnalysisSession & InSession)
```

AST · строки 12–14

```
12 Инициализирует — : Session(InSession)
13 Пустое тело функции.
```

<a id="sym-85148"></a>

## UE::PoseSearch::FTraceProvider::ReadMotionMatchingStateTimeline

Plugins/Animation/PoseSearch/Source/Editor/Private/Trace/PoseSearchTraceProvider.cpp, строка 16 · function

```
bool UE::PoseSearch::FTraceProvider::ReadMotionMatchingStateTimeline(uint64 InAnimInstanceId,int32 InSearchId,TFunctionRef<void (const FMotionMatchingStateTimeline &)> Callback) const
```

AST · строки 16–20

```
18 Вызывает ReadAccessCheck()
19 Возвращает MotionMatchingStateTimelineStorage.ReadTimeline(InAnimInstanceId, InSearchId, Callback)
```

<a id="sym-85149"></a>

## UE::PoseSearch::FTraceProvider::EnumerateMotionMatchingStateTimelines

Plugins/Animation/PoseSearch/Source/Editor/Private/Trace/PoseSearchTraceProvider.cpp, строка 22 · function

```
bool UE::PoseSearch::FTraceProvider::EnumerateMotionMatchingStateTimelines(uint64 InAnimInstanceId,TFunctionRef<void (const FMotionMatchingStateTimeline &)> Callback) const
```

AST · строки 22–26

```
24 Вызывает ReadAccessCheck()
25 Возвращает MotionMatchingStateTimelineStorage.EnumerateSearchTimelines(InAnimInstanceId, Callback)
```

<a id="sym-85150"></a>

## UE::PoseSearch::FTraceProvider::AppendMotionMatchingState

Plugins/Animation/PoseSearch/Source/Editor/Private/Trace/PoseSearchTraceProvider.cpp, строка 28 · function

```
void UE::PoseSearch::FTraceProvider::AppendMotionMatchingState(const FTraceMotionMatchingStateMessage & InMessage,double InTime)
```

AST · строки 28–39

```
30 Вызывает EditAccessCheck()
32 Объявляет — TSharedRef<TraceServices::TPointTimeline<FTraceMotionMatchingStateMessage>> Timeline = MotionMatchingStateTimelineStorage.GetTimeline(Session, InMessage.AnimInstanceId, InMessage.GetSearchId());
33 Вызывает Timeline->AppendEvent(InTime, InMessage)
36 Объявляет — TraceServices::FAnalysisSessionEditScope SessionEditScope(Session);
37 Вызывает Session.UpdateDurationSeconds(InTime)
```

<a id="sym-85151"></a>

## UE::PoseSearch::FTraceProvider::FTraceProvider

Plugins/Animation/PoseSearch/Source/Editor/Private/Trace/PoseSearchTraceProvider.h, строка 21 · prototype

```
UE::PoseSearch::FTraceProvider::FTraceProvider(TraceServices::IAnalysisSession & InSession)
```

[Разбор связанной реализации](symbols-0086.md#sym-85147)

<a id="sym-85152"></a>

## UE::PoseSearch::FTraceProvider::BeginRead

Plugins/Animation/PoseSearch/Source/Editor/Private/Trace/PoseSearchTraceProvider.h, строка 24 · function

```
void UE::PoseSearch::FTraceProvider::BeginRead() const
```

Передаёт управление Lock.BeginRead с аргументами GPoseSearchProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает Lock.BeginRead(GPoseSearchProviderLockState)
```

<a id="sym-85153"></a>

## UE::PoseSearch::FTraceProvider::EndRead

Plugins/Animation/PoseSearch/Source/Editor/Private/Trace/PoseSearchTraceProvider.h, строка 28 · function

```
void UE::PoseSearch::FTraceProvider::EndRead() const
```

Передаёт управление Lock.EndRead с аргументами GPoseSearchProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает Lock.EndRead(GPoseSearchProviderLockState)
```

<a id="sym-85154"></a>

## UE::PoseSearch::FTraceProvider::ReadAccessCheck

Plugins/Animation/PoseSearch/Source/Editor/Private/Trace/PoseSearchTraceProvider.h, строка 32 · function

```
void UE::PoseSearch::FTraceProvider::ReadAccessCheck() const
```

Передаёт управление Lock.ReadAccessCheck с аргументами GPoseSearchProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает Lock.ReadAccessCheck(GPoseSearchProviderLockState)
```

<a id="sym-85155"></a>

## UE::PoseSearch::FTraceProvider::BeginEdit

Plugins/Animation/PoseSearch/Source/Editor/Private/Trace/PoseSearchTraceProvider.h, строка 38 · function

```
void UE::PoseSearch::FTraceProvider::BeginEdit() const
```

Передаёт управление Lock.BeginWrite с аргументами GPoseSearchProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает Lock.BeginWrite(GPoseSearchProviderLockState)
```

<a id="sym-85156"></a>

## UE::PoseSearch::FTraceProvider::EndEdit

Plugins/Animation/PoseSearch/Source/Editor/Private/Trace/PoseSearchTraceProvider.h, строка 42 · function

```
void UE::PoseSearch::FTraceProvider::EndEdit() const
```

Передаёт управление Lock.EndWrite с аргументами GPoseSearchProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает Lock.EndWrite(GPoseSearchProviderLockState)
```

<a id="sym-85157"></a>

## UE::PoseSearch::FTraceProvider::EditAccessCheck

Plugins/Animation/PoseSearch/Source/Editor/Private/Trace/PoseSearchTraceProvider.h, строка 46 · function

```
void UE::PoseSearch::FTraceProvider::EditAccessCheck() const
```

Передаёт управление Lock.WriteAccessCheck с аргументами GPoseSearchProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает Lock.WriteAccessCheck(GPoseSearchProviderLockState)
```

<a id="sym-85158"></a>

## UE::PoseSearch::FTraceProvider::ReadMotionMatchingStateTimeline

Plugins/Animation/PoseSearch/Source/Editor/Private/Trace/PoseSearchTraceProvider.h, строка 54 · prototype

```
bool UE::PoseSearch::FTraceProvider::ReadMotionMatchingStateTimeline(uint64 InAnimInstanceId,int32 InSearchId,TFunctionRef<void (const FMotionMatchingStateTimeline &)> Callback) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85148)

Комментарий исходника

```
Read the node-relative timeline info of the AnimInstance and provide it via callback
```

<a id="sym-85159"></a>

## UE::PoseSearch::FTraceProvider::EnumerateMotionMatchingStateTimelines

Plugins/Animation/PoseSearch/Source/Editor/Private/Trace/PoseSearchTraceProvider.h, строка 57 · prototype

```
bool UE::PoseSearch::FTraceProvider::EnumerateMotionMatchingStateTimelines(uint64 InAnimInstanceId,TFunctionRef<void (const FMotionMatchingStateTimeline &)> Callback) const
```

[Разбор связанной реализации](symbols-0086.md#sym-85149)

Комментарий исходника

```
Enumerate all node timelines on the AnimInstance and provide them via callback
```

<a id="sym-85160"></a>

## UE::PoseSearch::FTraceProvider::AppendMotionMatchingState

Plugins/Animation/PoseSearch/Source/Editor/Private/Trace/PoseSearchTraceProvider.h, строка 60 · prototype

```
void UE::PoseSearch::FTraceProvider::AppendMotionMatchingState(const FTraceMotionMatchingStateMessage & InMessage,double InTime)
```

[Разбор связанной реализации](symbols-0086.md#sym-85150)

Комментарий исходника

```
Append to the timeline on our object
```

<a id="sym-85161"></a>

## UE::PoseSearch::FTraceProvider::TTimelineStorage::GetTimeline

Plugins/Animation/PoseSearch/Source/Editor/Private/Trace/PoseSearchTraceProvider.h, строка 78 · function

```
TSharedRef<TimelineType> UE::PoseSearch::FTraceProvider::TTimelineStorage::GetTimeline(TraceServices::IAnalysisSession & InSession,uint64 InAnimInstanceId,int32 InSearchId)
```

AST · строки 78–104

```
80 Объявляет — const uint32* TimelineIndex = nullptr;
82 Объявляет — FSearchIdToTimelineMap* SearchIdToTimelineMap = AnimInstanceIdToTimelines.Find(InAnimInstanceId);
83 Если (SearchIdToTimelineMap == nullptr)
86   Записывает в SearchIdToTimelineMap значение &AnimInstanceIdToTimelines.Add(InAnimInstanceId, {})
88 Иначе
91   Записывает в TimelineIndex значение SearchIdToTimelineMap->Find(InSearchId)
94 Если (TimelineIndex == nullptr)
97   Объявляет — TSharedRef<TimelineType> Timeline = MakeShared<TimelineType>(InSession.GetLinearAllocator());
98   Объявляет — const uint32 NewIndex = Timelines.Add(Timeline);
99   Вызывает SearchIdToTimelineMap->Add(InSearchId, NewIndex)
100   Возвращает Timeline
103 Возвращает Timelines[*TimelineIndex]
```

<a id="sym-85162"></a>

## UE::PoseSearch::FTraceProvider::TTimelineStorage::ReadSearchTimeline

Plugins/Animation/PoseSearch/Source/Editor/Private/Trace/PoseSearchTraceProvider.h, строка 106 · function

```
bool UE::PoseSearch::FTraceProvider::TTimelineStorage::ReadSearchTimeline(const FSearchIdToTimelineMap * SearchIdToTimelineMap,int32 InSearchId,TFunctionRef<void (const TraceServices::ITimeline<MessageType> &)> Callback) const
```

AST · строки 106–116

```
108 Объявляет — const uint32* TimelineIndex = SearchIdToTimelineMap->Find(InSearchId);
109 Если (TimelineIndex == nullptr || !Timelines.IsValidIndex(*TimelineIndex))
111   Возвращает false
114 Вызывает Callback(*Timelines[*TimelineIndex])
115 Возвращает true
```

<a id="sym-85163"></a>

## UE::PoseSearch::FTraceProvider::TTimelineStorage::ReadTimeline

Plugins/Animation/PoseSearch/Source/Editor/Private/Trace/PoseSearchTraceProvider.h, строка 119 · function

```
bool UE::PoseSearch::FTraceProvider::TTimelineStorage::ReadTimeline(uint64 InAnimInstanceId,int32 InSearchId,TFunctionRef<void (const TraceServices::ITimeline<MessageType> &)> Callback) const
```

AST · строки 119–128

```
121 Объявляет — const FSearchIdToTimelineMap* SearchIdToTimelineMap = AnimInstanceIdToTimelines.Find(InAnimInstanceId);
122 Если (SearchIdToTimelineMap == nullptr)
124   Возвращает false
127 Возвращает ReadSearchTimeline(SearchIdToTimelineMap, InSearchId, Callback)
```

<a id="sym-85164"></a>

## UE::PoseSearch::FTraceProvider::TTimelineStorage::EnumerateSearchTimelines

Plugins/Animation/PoseSearch/Source/Editor/Private/Trace/PoseSearchTraceProvider.h, строка 131 · function

```
bool UE::PoseSearch::FTraceProvider::TTimelineStorage::EnumerateSearchTimelines(uint64 InAnimInstanceId,TFunctionRef<void (const TraceServices::ITimeline<MessageType> &)> Callback) const
```

AST · строки 131–150

```
133 Объявляет — const FSearchIdToTimelineMap* SearchIdToTimelineMap = AnimInstanceIdToTimelines.Find(InAnimInstanceId);
134 Если (SearchIdToTimelineMap == nullptr)
136   Возвращает false
139 Объявляет — bool bSuccess = true;
140 Перебор — for (const TPair<int32, uint32>& Pair : *SearchIdToTimelineMap)
142   Обновляет bSuccess операцией &= с ReadSearchTimeline(SearchIdToTimelineMap, Pair.Key, Callback)
143   Если (!bSuccess)
145     Выходит из ближайшего цикла или switch — break;
149 Возвращает bSuccess
```

<a id="sym-85165"></a>

## UE::PoseSearch::FTraceProvider::TTimelineStorage::GetSearchIds

Plugins/Animation/PoseSearch/Source/Editor/Private/Trace/PoseSearchTraceProvider.h, строка 152 · function

```
TSet<int32> UE::PoseSearch::FTraceProvider::TTimelineStorage::GetSearchIds(uint64 InAnimInstanceId) const
```

AST · строки 152–168

```
154 Объявляет — TSet<int32> SearchIds;
155 Если (!AnimInstanceIdToTimelines.Find(InAnimInstanceId))
157   Возвращает SearchIds
159 Объявляет — const FSearchIdToTimelineMap& SearchIdToTimelineMap = AnimInstanceIdToTimelines[InAnimInstanceId];
162 Перебор — for(const TTuple<int32, uint32>& Pair : SearchIdToTimelineMap)
164   Вызывает SearchIds.Add(Pair.Key)
167 Возвращает SearchIds
```

<a id="sym-85166"></a>

## UAnimGraphNode_MotionMatching::GetNodeTitleColor

Plugins/Animation/PoseSearch/Source/Editor/Public/AnimGraphNode_MotionMatching.h, строка 22 · prototype

```
FLinearColor UAnimGraphNode_MotionMatching::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84299)

Комментарий исходника

```
UAnimGraphNode_Base interface
```

<a id="sym-85167"></a>

## UAnimGraphNode_MotionMatching::GetTooltipText

Plugins/Animation/PoseSearch/Source/Editor/Public/AnimGraphNode_MotionMatching.h, строка 23 · prototype

```
FText UAnimGraphNode_MotionMatching::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84300)

<a id="sym-85168"></a>

## UAnimGraphNode_MotionMatching::GetNodeTitle

Plugins/Animation/PoseSearch/Source/Editor/Public/AnimGraphNode_MotionMatching.h, строка 24 · prototype

```
FText UAnimGraphNode_MotionMatching::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0085.md#sym-84301)

<a id="sym-85169"></a>

## UAnimGraphNode_MotionMatching::GetMenuCategory

Plugins/Animation/PoseSearch/Source/Editor/Public/AnimGraphNode_MotionMatching.h, строка 25 · prototype

```
FText UAnimGraphNode_MotionMatching::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84302)

<a id="sym-85170"></a>

## UAnimGraphNode_MotionMatching::GetTimePropertyStruct

Plugins/Animation/PoseSearch/Source/Editor/Public/AnimGraphNode_MotionMatching.h, строка 26 · prototype

```
UScriptStruct * UAnimGraphNode_MotionMatching::GetTimePropertyStruct() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84303)

<a id="sym-85171"></a>

## UAnimGraphNode_MotionMatching::OnProcessDuringCompilation

Plugins/Animation/PoseSearch/Source/Editor/Public/AnimGraphNode_MotionMatching.h, строка 27 · prototype

```
void UAnimGraphNode_MotionMatching::OnProcessDuringCompilation(IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

[Разбор связанной реализации](symbols-0085.md#sym-84304)

<a id="sym-85172"></a>

## UAnimGraphNode_MotionMatching::ValidateAnimNodeDuringCompilation

Plugins/Animation/PoseSearch/Source/Editor/Public/AnimGraphNode_MotionMatching.h, строка 28 · prototype

```
void UAnimGraphNode_MotionMatching::ValidateAnimNodeDuringCompilation(USkeleton * ForSkeleton,FCompilerResultsLog & MessageLog)
```

[Разбор связанной реализации](symbols-0085.md#sym-84305)

<a id="sym-85173"></a>

## UAnimGraphNode_MotionMatching::AddSearchMetaDataInfo

Plugins/Animation/PoseSearch/Source/Editor/Public/AnimGraphNode_MotionMatching.h, строка 29 · prototype

```
void UAnimGraphNode_MotionMatching::AddSearchMetaDataInfo(TArray<struct FSearchTagDataPair> & OutTaggedMetaData) const
```

[Разбор связанной реализации](symbols-0085.md#sym-84308)

<a id="sym-85174"></a>

## UAnimGraphNode_MotionMatching::GetBoundFunctionsInfo

Plugins/Animation/PoseSearch/Source/Editor/Public/AnimGraphNode_MotionMatching.h, строка 30 · prototype

```
void UAnimGraphNode_MotionMatching::GetBoundFunctionsInfo(TArray<TPair<FName,FName>> & InOutBindingsInfo)
```

[Разбор связанной реализации](symbols-0085.md#sym-84310)

<a id="sym-85175"></a>

## UAnimGraphNode_MotionMatching::ReferencesFunction

Plugins/Animation/PoseSearch/Source/Editor/Public/AnimGraphNode_MotionMatching.h, строка 31 · prototype

```
bool UAnimGraphNode_MotionMatching::ReferencesFunction(const FName & InFunctionName,const UStruct * InScope) const
```

[Разбор связанной реализации](symbols-0085.md#sym-84311)

<a id="sym-85176"></a>

## UAnimGraphNode_MotionMatching::PostEditChangeProperty

Plugins/Animation/PoseSearch/Source/Editor/Public/AnimGraphNode_MotionMatching.h, строка 32 · prototype

```
void UAnimGraphNode_MotionMatching::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0085.md#sym-84306)

<a id="sym-85177"></a>

## UAnimGraphNode_MotionMatching::CustomizeDetails

Plugins/Animation/PoseSearch/Source/Editor/Public/AnimGraphNode_MotionMatching.h, строка 33 · prototype

```
void UAnimGraphNode_MotionMatching::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0085.md#sym-84307)

<a id="sym-85178"></a>

## UAnimGraphNode_MotionMatching::GetBlendStackNode

Plugins/Animation/PoseSearch/Source/Editor/Public/AnimGraphNode_MotionMatching.h, строка 37 · function

```
FAnimNode_BlendStack_Standalone * UAnimGraphNode_MotionMatching::GetBlendStackNode() const
```

AST · строки 37–37

```
37 Возвращает (FAnimNode_BlendStack_Standalone*)(&Node)
```

<a id="sym-85179"></a>

## UAnimGraphNode_PoseSearchHistoryCollector_Base::GetNodeTitleColor

Plugins/Animation/PoseSearch/Source/Editor/Public/AnimGraphNode_PoseSearchHistoryCollector.h, строка 15 · prototype

```
FLinearColor UAnimGraphNode_PoseSearchHistoryCollector_Base::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84312)

<a id="sym-85180"></a>

## UAnimGraphNode_PoseSearchHistoryCollector_Base::GetTooltipText

Plugins/Animation/PoseSearch/Source/Editor/Public/AnimGraphNode_PoseSearchHistoryCollector.h, строка 16 · prototype

```
FText UAnimGraphNode_PoseSearchHistoryCollector_Base::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84313)

<a id="sym-85181"></a>

## UAnimGraphNode_PoseSearchHistoryCollector_Base::GetMenuCategory

Plugins/Animation/PoseSearch/Source/Editor/Public/AnimGraphNode_PoseSearchHistoryCollector.h, строка 17 · prototype

```
FText UAnimGraphNode_PoseSearchHistoryCollector_Base::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84314)

<a id="sym-85182"></a>

## UAnimGraphNode_PoseSearchHistoryCollector_Base::ValidateNodeDuringCompilation

Plugins/Animation/PoseSearch/Source/Editor/Public/AnimGraphNode_PoseSearchHistoryCollector.h, строка 22 · prototype

```
void UAnimGraphNode_PoseSearchHistoryCollector_Base::ValidateNodeDuringCompilation(FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-0085.md#sym-84315)

Комментарий исходника

```
~ Begin UK2Node Interface.
```

<a id="sym-85183"></a>

## UAnimGraphNode_PoseSearchHistoryCollector_Base::PostReconstructNode

Plugins/Animation/PoseSearch/Source/Editor/Public/AnimGraphNode_PoseSearchHistoryCollector.h, строка 23 · prototype

```
void UAnimGraphNode_PoseSearchHistoryCollector_Base::PostReconstructNode()
```

[Разбор связанной реализации](symbols-0085.md#sym-84316)

<a id="sym-85184"></a>

## UAnimGraphNode_PoseSearchHistoryCollector_Base::DoPinsMatchForReconstruction

Plugins/Animation/PoseSearch/Source/Editor/Public/AnimGraphNode_PoseSearchHistoryCollector.h, строка 24 · prototype

```
ERedirectType UAnimGraphNode_PoseSearchHistoryCollector_Base::DoPinsMatchForReconstruction(const UEdGraphPin * NewPin,int32 NewPinIndex,const UEdGraphPin * OldPin,int32 OldPinIndex) const
```

[Разбор связанной реализации](symbols-0085.md#sym-84317)

<a id="sym-85185"></a>

## UAnimGraphNode_PoseSearchHistoryCollector::GetNodeTitle

Plugins/Animation/PoseSearch/Source/Editor/Public/AnimGraphNode_PoseSearchHistoryCollector.h, строка 36 · prototype

```
FText UAnimGraphNode_PoseSearchHistoryCollector::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0085.md#sym-84318)

<a id="sym-85186"></a>

## UAnimGraphNode_PoseSearchComponentSpaceHistoryCollector::GetNodeTitle

Plugins/Animation/PoseSearch/Source/Editor/Public/AnimGraphNode_PoseSearchHistoryCollector.h, строка 47 · prototype

```
FText UAnimGraphNode_PoseSearchComponentSpaceHistoryCollector::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0085.md#sym-84319)

<a id="sym-85187"></a>

## UAnimGraphNode_PoseSearchComponentSpaceHistoryCollector::CreateOutputPins

Plugins/Animation/PoseSearch/Source/Editor/Public/AnimGraphNode_PoseSearchHistoryCollector.h, строка 48 · prototype

```
void UAnimGraphNode_PoseSearchComponentSpaceHistoryCollector::CreateOutputPins()
```

[Разбор связанной реализации](symbols-0085.md#sym-84320)

<a id="sym-85188"></a>

## IMultiAnimAssetEditor::SetPreviewProperties

Plugins/Animation/PoseSearch/Source/Editor/Public/IMultiAnimAssetEditor.h, строка 12 · prototype

```
void IMultiAnimAssetEditor::SetPreviewProperties(float AnimAssetTime,const FVector & AnimAssetBlendParameters,bool bAnimAssetPlaying)
```

Явное объявление · строки 12–12

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-85189"></a>

## UE::PoseSearchEditor::RegisterPoseSearchChooserWidgets

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchColumnEditor.h, строка 9 · prototype

```
void UE::PoseSearchEditor::RegisterPoseSearchChooserWidgets()
```

[Разбор связанной реализации](symbols-0085.md#sym-84330)

<a id="sym-85190"></a>

## FPoseSearchColumnRowReflectionCustomization::MakeInstance

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchCustomization.h, строка 22 · function

```
TSharedRef<IPropertyTypeCustomization> FPoseSearchColumnRowReflectionCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FPoseSearchColumnRowReflectionCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает MakeShareable(new FPoseSearchColumnRowReflectionCustomization)
```

<a id="sym-85191"></a>

## FPoseSearchColumnRowReflectionCustomization::CustomizeHeader

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchCustomization.h, строка 27 · prototype

```
void FPoseSearchColumnRowReflectionCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0085.md#sym-84361)

<a id="sym-85192"></a>

## FPoseSearchColumnRowReflectionCustomization::CustomizeChildren

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchCustomization.h, строка 28 · prototype

```
void FPoseSearchColumnRowReflectionCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0085.md#sym-84362)

<a id="sym-85193"></a>

## FPoseSearchDatabaseAnimationAssetCustomization::MakeInstance

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchCustomization.h, строка 34 · function

```
TSharedRef<IPropertyTypeCustomization> FPoseSearchDatabaseAnimationAssetCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FPoseSearchDatabaseAnimationAssetCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает MakeShareable(new FPoseSearchDatabaseAnimationAssetCustomization)
```

<a id="sym-85194"></a>

## FPoseSearchDatabaseAnimationAssetCustomization::CustomizeHeader

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchCustomization.h, строка 40 · prototype

```
void FPoseSearchDatabaseAnimationAssetCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0085.md#sym-84367)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-85195"></a>

## FPoseSearchDatabaseAnimationAssetCustomization::CustomizeChildren

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchCustomization.h, строка 41 · prototype

```
void FPoseSearchDatabaseAnimationAssetCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0085.md#sym-84368)

<a id="sym-85196"></a>

## UE::PoseSearch::SDatabaseAssetListItem::Construct

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetListItem.h, строка 20 · prototype

```
void UE::PoseSearch::SDatabaseAssetListItem::Construct(const FArguments & InArgs,const TSharedRef<FDatabaseViewModel> & InEditorViewModel,const TSharedRef<STableViewBase> & OwnerTable,TSharedRef<FDatabaseAssetTreeNode> InAssetTreeNode,TSharedRef<FUICommandList> InCommandList,TSharedPtr<SDatabaseAssetTree> InHierarchy)
```

[Разбор связанной реализации](symbols-0085.md#sym-84392)

<a id="sym-85197"></a>

## UE::PoseSearch::SDatabaseAssetListItem::GetName

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetListItem.h, строка 29 · prototype

```
FText UE::PoseSearch::SDatabaseAssetListItem::GetName() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84396)

<a id="sym-85198"></a>

## UE::PoseSearch::SDatabaseAssetListItem::GenerateItemWidget

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetListItem.h, строка 30 · prototype

```
TSharedRef<SWidget> UE::PoseSearch::SDatabaseAssetListItem::GenerateItemWidget()
```

[Разбор связанной реализации](symbols-0085.md#sym-84397)

<a id="sym-85199"></a>

## UE::PoseSearch::SDatabaseAssetListItem::GetGroupBackgroundImage

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetListItem.h, строка 32 · prototype

```
const FSlateBrush * UE::PoseSearch::SDatabaseAssetListItem::GetGroupBackgroundImage() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84402)

<a id="sym-85200"></a>

## UE::PoseSearch::SDatabaseAssetListItem::ConstructGroupItem

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetListItem.h, строка 33 · prototype

```
void UE::PoseSearch::SDatabaseAssetListItem::ConstructGroupItem(const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0085.md#sym-84393)

<a id="sym-85201"></a>

## UE::PoseSearch::SDatabaseAssetListItem::ConstructAssetItem

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetListItem.h, строка 34 · prototype

```
void UE::PoseSearch::SDatabaseAssetListItem::ConstructAssetItem(const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0085.md#sym-84394)

<a id="sym-85202"></a>

## UE::PoseSearch::SDatabaseAssetListItem::OnMouseButtonDoubleClick

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetListItem.h, строка 36 · prototype

```
FReply UE::PoseSearch::SDatabaseAssetListItem::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0085.md#sym-84395)

<a id="sym-85203"></a>

## UE::PoseSearch::SDatabaseAssetListItem::GetSelectedActorIconVisibility

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetListItem.h, строка 38 · prototype

```
EVisibility UE::PoseSearch::SDatabaseAssetListItem::GetSelectedActorIconVisibility() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84403)

<a id="sym-85204"></a>

## UE::PoseSearch::SDatabaseAssetListItem::OnAssetPickerObjectChanged

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetListItem.h, строка 40 · prototype

```
void UE::PoseSearch::SDatabaseAssetListItem::OnAssetPickerObjectChanged(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0085.md#sym-84404)

<a id="sym-85205"></a>

## UE::PoseSearch::SDatabaseAssetListItem::GetAssetPickerObjectPath

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetListItem.h, строка 41 · prototype

```
FString UE::PoseSearch::SDatabaseAssetListItem::GetAssetPickerObjectPath() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84405)

<a id="sym-85206"></a>

## UE::PoseSearch::SDatabaseAssetListItem::GetAssetPickerIsEnabled

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetListItem.h, строка 42 · prototype

```
bool UE::PoseSearch::SDatabaseAssetListItem::GetAssetPickerIsEnabled() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84406)

<a id="sym-85207"></a>

## UE::PoseSearch::SDatabaseAssetListItem::GetAssetPickerCustomContentSlotVisibility

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetListItem.h, строка 43 · prototype

```
EVisibility UE::PoseSearch::SDatabaseAssetListItem::GetAssetPickerCustomContentSlotVisibility() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84407)

<a id="sym-85208"></a>

## UE::PoseSearch::SDatabaseAssetListItem::GetAssetPickerText

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetListItem.h, строка 44 · prototype

```
FText UE::PoseSearch::SDatabaseAssetListItem::GetAssetPickerText() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84408)

<a id="sym-85209"></a>

## UE::PoseSearch::SDatabaseAssetListItem::GetAssetPickerCustomContentSlotTextColor

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetListItem.h, строка 45 · prototype

```
FSlateColor UE::PoseSearch::SDatabaseAssetListItem::GetAssetPickerCustomContentSlotTextColor() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84414)

<a id="sym-85210"></a>

## UE::PoseSearch::SDatabaseAssetListItem::GetLoopingColorAndOpacity

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetListItem.h, строка 47 · prototype

```
FSlateColor UE::PoseSearch::SDatabaseAssetListItem::GetLoopingColorAndOpacity() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84415)

<a id="sym-85211"></a>

## UE::PoseSearch::SDatabaseAssetListItem::GetLoopingToolTip

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetListItem.h, строка 48 · prototype

```
FText UE::PoseSearch::SDatabaseAssetListItem::GetLoopingToolTip() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84416)

<a id="sym-85212"></a>

## UE::PoseSearch::SDatabaseAssetListItem::GetRootMotionColorAndOpacity

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetListItem.h, строка 50 · prototype

```
FSlateColor UE::PoseSearch::SDatabaseAssetListItem::GetRootMotionColorAndOpacity() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84417)

<a id="sym-85213"></a>

## UE::PoseSearch::SDatabaseAssetListItem::GetRootMotionOptionToolTip

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetListItem.h, строка 51 · prototype

```
FText UE::PoseSearch::SDatabaseAssetListItem::GetRootMotionOptionToolTip() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84418)

<a id="sym-85214"></a>

## UE::PoseSearch::SDatabaseAssetListItem::GetDisableReselectionToolTip

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetListItem.h, строка 53 · prototype

```
FText UE::PoseSearch::SDatabaseAssetListItem::GetDisableReselectionToolTip() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84409)

<a id="sym-85215"></a>

## UE::PoseSearch::SDatabaseAssetListItem::GetDisableReselectionChecked

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetListItem.h, строка 54 · prototype

```
ECheckBoxState UE::PoseSearch::SDatabaseAssetListItem::GetDisableReselectionChecked() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84410)

<a id="sym-85216"></a>

## UE::PoseSearch::SDatabaseAssetListItem::OnDisableReselectionChanged

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetListItem.h, строка 55 · prototype

```
void UE::PoseSearch::SDatabaseAssetListItem::OnDisableReselectionChanged(ECheckBoxState NewCheckboxState)
```

[Разбор связанной реализации](symbols-0085.md#sym-84411)

<a id="sym-85217"></a>

## UE::PoseSearch::SDatabaseAssetListItem::GetAssetEnabledToolTip

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetListItem.h, строка 57 · prototype

```
FText UE::PoseSearch::SDatabaseAssetListItem::GetAssetEnabledToolTip() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84419)

<a id="sym-85218"></a>

## UE::PoseSearch::SDatabaseAssetListItem::GetAssetEnabledChecked

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetListItem.h, строка 58 · prototype

```
ECheckBoxState UE::PoseSearch::SDatabaseAssetListItem::GetAssetEnabledChecked() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84412)

<a id="sym-85219"></a>

## UE::PoseSearch::SDatabaseAssetListItem::OnAssetIsEnabledChanged

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetListItem.h, строка 59 · prototype

```
void UE::PoseSearch::SDatabaseAssetListItem::OnAssetIsEnabledChanged(ECheckBoxState NewCheckboxState)
```

[Разбор связанной реализации](symbols-0085.md#sym-84413)

<a id="sym-85220"></a>

## UE::PoseSearch::SDatabaseAssetTree::SLATE_BEGIN_ARGS

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetTree.h, строка 20 · function

```
UE::PoseSearch::SDatabaseAssetTree::SLATE_BEGIN_ARGS(SDatabaseAssetTree)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-85221"></a>

## UE::PoseSearch::SDatabaseAssetTree::SLATE_END_ARGS

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetTree.h, строка 21 · prototype

```
UE::PoseSearch::SDatabaseAssetTree::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-85222"></a>

## UE::PoseSearch::SDatabaseAssetTree::SupportsKeyboardFocus

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetTree.h, строка 26 · prototype

```
bool UE::PoseSearch::SDatabaseAssetTree::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84423)

Комментарий исходника

```
SWidget interface
```

<a id="sym-85223"></a>

## UE::PoseSearch::SDatabaseAssetTree::OnMouseButtonDown

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetTree.h, строка 27 · prototype

```
FReply UE::PoseSearch::SDatabaseAssetTree::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0085.md#sym-84424)

<a id="sym-85224"></a>

## UE::PoseSearch::SDatabaseAssetTree::OnDragOver

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetTree.h, строка 28 · prototype

```
FReply UE::PoseSearch::SDatabaseAssetTree::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0085.md#sym-84425)

<a id="sym-85225"></a>

## UE::PoseSearch::SDatabaseAssetTree::OnDrop

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetTree.h, строка 29 · prototype

```
FReply UE::PoseSearch::SDatabaseAssetTree::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0085.md#sym-84426)

<a id="sym-85226"></a>

## UE::PoseSearch::SDatabaseAssetTree::OnKeyDown

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetTree.h, строка 30 · prototype

```
FReply UE::PoseSearch::SDatabaseAssetTree::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0085.md#sym-84427)

<a id="sym-85227"></a>

## UE::PoseSearch::SDatabaseAssetTree::MatchesContext

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetTree.h, строка 34 · prototype

```
bool UE::PoseSearch::SDatabaseAssetTree::MatchesContext(const FTransactionContext & InContext,const TArray<TPair<UObject *,FTransactionObjectEvent>> & TransactionObjectContexts) const
```

[Разбор связанной реализации](symbols-0085.md#sym-84428)

Комментарий исходника

```
Begin FEditorUndoClient interface
```

<a id="sym-85228"></a>

## UE::PoseSearch::SDatabaseAssetTree::PostUndo

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetTree.h, строка 35 · prototype

```
void UE::PoseSearch::SDatabaseAssetTree::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0085.md#sym-84429)

<a id="sym-85229"></a>

## UE::PoseSearch::SDatabaseAssetTree::PostRedo

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetTree.h, строка 36 · prototype

```
void UE::PoseSearch::SDatabaseAssetTree::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0085.md#sym-84430)

<a id="sym-85230"></a>

## UE::PoseSearch::SDatabaseAssetTree::RefreshTreeView

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetTree.h, строка 39 · prototype

```
void UE::PoseSearch::SDatabaseAssetTree::RefreshTreeView(bool bIsInitialSetup=false,bool bRecoverSelection=false)
```

[Разбор связанной реализации](symbols-0085.md#sym-84431)

<a id="sym-85231"></a>

## UE::PoseSearch::SDatabaseAssetTree::FinalizeTreeChanges

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetTree.h, строка 40 · prototype

```
void UE::PoseSearch::SDatabaseAssetTree::FinalizeTreeChanges(bool bRecoverSelection=false,bool bRefreshView=true)
```

[Разбор связанной реализации](symbols-0085.md#sym-84462)

<a id="sym-85232"></a>

## UE::PoseSearch::SDatabaseAssetTree::SetSelectedItem

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetTree.h, строка 42 · prototype

```
void UE::PoseSearch::SDatabaseAssetTree::SetSelectedItem(int32 SourceAssetIdx,bool bClearSelection)
```

[Разбор связанной реализации](symbols-0085.md#sym-84463)

<a id="sym-85233"></a>

## UE::PoseSearch::SDatabaseAssetTree::GetSelectedNodes

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetTree.h, строка 43 · function

```
TArray<TSharedPtr<FDatabaseAssetTreeNode>> UE::PoseSearch::SDatabaseAssetTree::GetSelectedNodes() const
```

Возвращает результат TreeView->GetSelectedItems без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает TreeView->GetSelectedItems()
```

<a id="sym-85234"></a>

## UE::PoseSearch::SDatabaseAssetTree::MakeTableRowWidget

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetTree.h, строка 56 · prototype

```
TSharedRef<ITableRow> UE::PoseSearch::SDatabaseAssetTree::MakeTableRowWidget(TSharedPtr<FDatabaseAssetTreeNode> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0085.md#sym-84433)

<a id="sym-85235"></a>

## UE::PoseSearch::SDatabaseAssetTree::HandleGetChildrenForTree

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetTree.h, строка 59 · prototype

```
void UE::PoseSearch::SDatabaseAssetTree::HandleGetChildrenForTree(TSharedPtr<FDatabaseAssetTreeNode> InNode,TArray<TSharedPtr<FDatabaseAssetTreeNode>> & OutChildren)
```

[Разбор связанной реализации](symbols-0085.md#sym-84434)

<a id="sym-85236"></a>

## UE::PoseSearch::SDatabaseAssetTree::OnCanAcceptDrop

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetTree.h, строка 63 · prototype

```
TOptional<EItemDropZone> UE::PoseSearch::SDatabaseAssetTree::OnCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FDatabaseAssetTreeNode> TargetItem)
```

[Разбор связанной реализации](symbols-0085.md#sym-84435)

<a id="sym-85237"></a>

## UE::PoseSearch::SDatabaseAssetTree::OnAcceptDrop

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetTree.h, строка 68 · prototype

```
FReply UE::PoseSearch::SDatabaseAssetTree::OnAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FDatabaseAssetTreeNode> TargetItem)
```

[Разбор связанной реализации](symbols-0085.md#sym-84436)

<a id="sym-85238"></a>

## UE::PoseSearch::SDatabaseAssetTree::CreateContextMenu

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetTree.h, строка 73 · prototype

```
TSharedPtr<SWidget> UE::PoseSearch::SDatabaseAssetTree::CreateContextMenu()
```

[Разбор связанной реализации](symbols-0085.md#sym-84437)

<a id="sym-85239"></a>

## UE::PoseSearch::SDatabaseAssetTree::GenerateFilterBoxWidget

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetTree.h, строка 75 · prototype

```
TSharedRef<SWidget> UE::PoseSearch::SDatabaseAssetTree::GenerateFilterBoxWidget()
```

[Разбор связанной реализации](symbols-0085.md#sym-84438)

<a id="sym-85240"></a>

## UE::PoseSearch::SDatabaseAssetTree::GetFilterText

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetTree.h, строка 77 · prototype

```
FText UE::PoseSearch::SDatabaseAssetTree::GetFilterText() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84439)

<a id="sym-85241"></a>

## UE::PoseSearch::SDatabaseAssetTree::OnAssetFilterTextCommitted

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetTree.h, строка 78 · prototype

```
void UE::PoseSearch::SDatabaseAssetTree::OnAssetFilterTextCommitted(const FText & InText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0085.md#sym-84440)

<a id="sym-85242"></a>

## UE::PoseSearch::SDatabaseAssetTree::SetAssetFilterString

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetTree.h, строка 80 · function

```
void UE::PoseSearch::SDatabaseAssetTree::SetAssetFilterString(FString InString)
```

Выполняет присваивание AssetFilterString из InString. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 80–80

```
80 Записывает в AssetFilterString значение InString
```

<a id="sym-85243"></a>

## UE::PoseSearch::SDatabaseAssetTree::GetAssetFilterString

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetTree.h, строка 81 · function

```
FString UE::PoseSearch::SDatabaseAssetTree::GetAssetFilterString() const
```

AST · строки 81–81

```
81 Возвращает AssetFilterString
```

<a id="sym-85244"></a>

## UE::PoseSearch::SDatabaseAssetTree::OnAddAsset

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetTree.h, строка 86 · prototype

```
void UE::PoseSearch::SDatabaseAssetTree::OnAddAsset(bool bFinalizeChanges=true)
```

[Разбор связанной реализации](symbols-0085.md#sym-84441)

<a id="sym-85245"></a>

## UE::PoseSearch::SDatabaseAssetTree::OnDeleteAsset

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetTree.h, строка 87 · prototype

```
void UE::PoseSearch::SDatabaseAssetTree::OnDeleteAsset(TSharedPtr<FDatabaseAssetTreeNode> Node,bool bFinalizeChanges=true)
```

[Разбор связанной реализации](symbols-0085.md#sym-84442)

<a id="sym-85246"></a>

## UE::PoseSearch::SDatabaseAssetTree::CreateCommandList

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetTree.h, строка 88 · prototype

```
void UE::PoseSearch::SDatabaseAssetTree::CreateCommandList()
```

[Разбор связанной реализации](symbols-0085.md#sym-84447)

<a id="sym-85247"></a>

## UE::PoseSearch::SDatabaseAssetTree::CanDeleteNodes

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetTree.h, строка 91 · prototype

```
bool UE::PoseSearch::SDatabaseAssetTree::CanDeleteNodes() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84448)

Комментарий исходника

```
Removes existing selected component nodes from the tree
```

<a id="sym-85248"></a>

## UE::PoseSearch::SDatabaseAssetTree::OnDeleteNodes

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetTree.h, строка 92 · prototype

```
void UE::PoseSearch::SDatabaseAssetTree::OnDeleteNodes()
```

[Разбор связанной реализации](symbols-0085.md#sym-84449)

<a id="sym-85249"></a>

## UE::PoseSearch::SDatabaseAssetTree::OnCopySelectedNodesToClipboard

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetTree.h, строка 95 · prototype

```
void UE::PoseSearch::SDatabaseAssetTree::OnCopySelectedNodesToClipboard() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84451)

Комментарий исходника

```
Copy selected nodes to clipboard
```

<a id="sym-85250"></a>

## UE::PoseSearch::SDatabaseAssetTree::CanCopyToClipboard

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetTree.h, строка 96 · prototype

```
bool UE::PoseSearch::SDatabaseAssetTree::CanCopyToClipboard() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84452)

<a id="sym-85251"></a>

## UE::PoseSearch::SDatabaseAssetTree::OnPasteNodesFromClipboard

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetTree.h, строка 99 · prototype

```
void UE::PoseSearch::SDatabaseAssetTree::OnPasteNodesFromClipboard()
```

[Разбор связанной реализации](symbols-0085.md#sym-84453)

Комментарий исходника

```
Paste nodes from clipboard. Adds or overwrites curves (if identifiers collide)
```

<a id="sym-85252"></a>

## UE::PoseSearch::SDatabaseAssetTree::CanPasteFromClipboard

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetTree.h, строка 100 · prototype

```
bool UE::PoseSearch::SDatabaseAssetTree::CanPasteFromClipboard()
```

[Разбор связанной реализации](symbols-0085.md#sym-84454)

<a id="sym-85253"></a>

## UE::PoseSearch::SDatabaseAssetTree::OnCutSelectedNodesToClipboard

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetTree.h, строка 103 · prototype

```
void UE::PoseSearch::SDatabaseAssetTree::OnCutSelectedNodesToClipboard()
```

[Разбор связанной реализации](symbols-0085.md#sym-84455)

Комментарий исходника

```
Cut selected nodes to clipboard
```

<a id="sym-85254"></a>

## UE::PoseSearch::SDatabaseAssetTree::CanCutToClipboard

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetTree.h, строка 104 · prototype

```
bool UE::PoseSearch::SDatabaseAssetTree::CanCutToClipboard() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84457)

<a id="sym-85255"></a>

## UE::PoseSearch::SDatabaseAssetTree::EnableSelectedNodes

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetTree.h, строка 106 · prototype

```
void UE::PoseSearch::SDatabaseAssetTree::EnableSelectedNodes(bool bIsEnabled)
```

[Разбор связанной реализации](symbols-0085.md#sym-84458)

<a id="sym-85256"></a>

## UE::PoseSearch::SDatabaseAssetTree::OnEnableNodes

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetTree.h, строка 107 · function

```
void UE::PoseSearch::SDatabaseAssetTree::OnEnableNodes()
```

Передаёт управление EnableSelectedNodes с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 107–107

```
107 Вызывает EnableSelectedNodes(true)
```

<a id="sym-85257"></a>

## UE::PoseSearch::SDatabaseAssetTree::OnDisableNodes

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetTree.h, строка 108 · function

```
void UE::PoseSearch::SDatabaseAssetTree::OnDisableNodes()
```

Передаёт управление EnableSelectedNodes с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 108–108

```
108 Вызывает EnableSelectedNodes(false)
```

<a id="sym-85258"></a>

## UE::PoseSearch::SDatabaseAssetTree::OnSetMirrorOptionForSelectedNodes

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetTree.h, строка 109 · prototype

```
void UE::PoseSearch::SDatabaseAssetTree::OnSetMirrorOptionForSelectedNodes(EPoseSearchMirrorOption InMirrorOption)
```

[Разбор связанной реализации](symbols-0085.md#sym-84459)

<a id="sym-85259"></a>

## UE::PoseSearch::SDatabaseAssetTree::OnSetPoseReselectionForSelectedNodes

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetTree.h, строка 110 · prototype

```
void UE::PoseSearch::SDatabaseAssetTree::OnSetPoseReselectionForSelectedNodes(bool bIsEnabled)
```

[Разбор связанной реализации](symbols-0085.md#sym-84460)

<a id="sym-85260"></a>

## UE::PoseSearch::SDatabaseAssetTree::OnConvertToBranchIn

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetTree.h, строка 112 · prototype

```
void UE::PoseSearch::SDatabaseAssetTree::OnConvertToBranchIn()
```

[Разбор связанной реализации](symbols-0085.md#sym-84461)

<a id="sym-85261"></a>

## UE::PoseSearch::SDatabaseAssetTree::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetTree.h, строка 118 · prototype

```
UE::PoseSearch::SDatabaseAssetTree::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnSelectionChangedMulticaster,const TArrayView<TSharedPtr<FDatabaseAssetTreeNode>> &,ESelectInfo::Type)
```

Явное объявление · строки 118–118

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSelectionChangedMulticaster,const TArrayView<TSharedPtr<FDatabaseAssetTreeNode>> &,ESelectInfo::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-85262"></a>

## UE::PoseSearch::SDatabaseAssetTree::RegisterOnSelectionChanged

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetTree.h, строка 127 · prototype

```
void UE::PoseSearch::SDatabaseAssetTree::RegisterOnSelectionChanged(const FOnSelectionChanged & Delegate)
```

[Разбор связанной реализации](symbols-0085.md#sym-84443)

<a id="sym-85263"></a>

## UE::PoseSearch::SDatabaseAssetTree::UnregisterOnSelectionChanged

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetTree.h, строка 128 · prototype

```
void UE::PoseSearch::SDatabaseAssetTree::UnregisterOnSelectionChanged(FDelegateUserObject Unregister)
```

[Разбор связанной реализации](symbols-0085.md#sym-84444)

<a id="sym-85264"></a>

## UE::PoseSearch::SDatabaseAssetTree::RecoverSelection

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetTree.h, строка 130 · prototype

```
void UE::PoseSearch::SDatabaseAssetTree::RecoverSelection(const TArray<TSharedPtr<FDatabaseAssetTreeNode>> & PreviouslySelectedNodes)
```

[Разбор связанной реализации](symbols-0085.md#sym-84445)

<a id="sym-85265"></a>

## UE::PoseSearch::FDatabaseAssetTreeNode::FDatabaseAssetTreeNode

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetTreeNode.h, строка 21 · prototype

```
UE::PoseSearch::FDatabaseAssetTreeNode::FDatabaseAssetTreeNode(int32 InSourceAssetIdx,const TSharedRef<FDatabaseViewModel> & InEditorViewModel)
```

[Разбор связанной реализации](symbols-0085.md#sym-84464)

<a id="sym-85266"></a>

## UE::PoseSearch::FDatabaseAssetTreeNode::MakeTreeRowWidget

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetTreeNode.h, строка 22 · prototype

```
TSharedRef<ITableRow> UE::PoseSearch::FDatabaseAssetTreeNode::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,TSharedRef<FDatabaseAssetTreeNode> InDatabaseAssetNode,TSharedRef<FUICommandList> InCommandList,TSharedPtr<SDatabaseAssetTree> InHierarchy)
```

[Разбор связанной реализации](symbols-0085.md#sym-84465)

<a id="sym-85267"></a>

## UE::PoseSearch::FDatabaseAssetTreeNode::IsRootMotionEnabled

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetTreeNode.h, строка 23 · prototype

```
bool UE::PoseSearch::FDatabaseAssetTreeNode::IsRootMotionEnabled() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84466)

<a id="sym-85268"></a>

## UE::PoseSearch::FDatabaseAssetTreeNode::IsLooping

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetTreeNode.h, строка 24 · prototype

```
bool UE::PoseSearch::FDatabaseAssetTreeNode::IsLooping() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84467)

<a id="sym-85269"></a>

## UE::PoseSearch::FDatabaseAssetTreeNode::GetMirrorOption

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseAssetTreeNode.h, строка 25 · prototype

```
EPoseSearchMirrorOption UE::PoseSearch::FDatabaseAssetTreeNode::GetMirrorOption() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84468)

<a id="sym-85270"></a>

## UE::PoseSearch::SDatabaseDataDetails::SLATE_BEGIN_ARGS

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseDataDetails.h, строка 20 · function

```
UE::PoseSearch::SDatabaseDataDetails::SLATE_BEGIN_ARGS(SDatabaseDataDetails)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-85271"></a>

## UE::PoseSearch::SDatabaseDataDetails::SLATE_END_ARGS

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseDataDetails.h, строка 21 · prototype

```
UE::PoseSearch::SDatabaseDataDetails::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-85272"></a>

## UE::PoseSearch::SDatabaseDataDetails::Reconstruct

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseDataDetails.h, строка 24 · prototype

```
void UE::PoseSearch::SDatabaseDataDetails::Reconstruct()
```

[Разбор связанной реализации](symbols-0085.md#sym-84494)

<a id="sym-85273"></a>

## UE::PoseSearch::SDatabaseDataDetails::RebuildChannelItemsTreeRecursively

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseDataDetails.h, строка 27 · prototype

```
void UE::PoseSearch::SDatabaseDataDetails::RebuildChannelItemsTreeRecursively(TArray<FChannelItemPtr> & ChannelItems,TConstArrayView<TObjectPtr<UPoseSearchFeatureChannel>> Channels,const FSearchIndex & SearchIndex)
```

[Разбор связанной реализации](symbols-0085.md#sym-84498)

<a id="sym-85274"></a>

## UE::PoseSearch::SDatabaseDataDetails::RebuildChannelItemsStats

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseDataDetails.h, строка 28 · prototype

```
void UE::PoseSearch::SDatabaseDataDetails::RebuildChannelItemsStats(TArray<FChannelItemPtr> & ChannelItems)
```

[Разбор связанной реализации](symbols-0085.md#sym-84499)

<a id="sym-85275"></a>

## UE::PoseSearch::SDatabaseDataDetails::TrackExpandedItems

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseDataDetails.h, строка 29 · prototype

```
void UE::PoseSearch::SDatabaseDataDetails::TrackExpandedItems(const TArray<FChannelItemPtr> & ChannelItems,TMap<const FString,bool> & ExpandedItems)
```

[Разбор связанной реализации](symbols-0085.md#sym-84492)

<a id="sym-85276"></a>

## UE::PoseSearch::SDatabaseDataDetails::SetExpandedItems

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseDataDetails.h, строка 30 · prototype

```
void UE::PoseSearch::SDatabaseDataDetails::SetExpandedItems(TArray<FChannelItemPtr> & ChannelItems,const TMap<const FString,bool> & ExpandedItems,SChannelItemsTreeView * ChannelItemsTreeView)
```

[Разбор связанной реализации](symbols-0085.md#sym-84493)

<a id="sym-85277"></a>

## UE::PoseSearch::FDatabaseEdMode::FDatabaseEdMode

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEdMode.h, строка 19 · prototype

```
UE::PoseSearch::FDatabaseEdMode::FDatabaseEdMode()
```

[Разбор связанной реализации](symbols-0085.md#sym-84500)

<a id="sym-85278"></a>

## UE::PoseSearch::FDatabaseEdMode::~FDatabaseEdMode

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEdMode.h, строка 20 · prototype

```
UE::PoseSearch::FDatabaseEdMode::~FDatabaseEdMode()
```

[Разбор связанной реализации](symbols-0085.md#sym-84501)

<a id="sym-85279"></a>

## UE::PoseSearch::FDatabaseEdMode::Tick

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEdMode.h, строка 22 · prototype

```
void UE::PoseSearch::FDatabaseEdMode::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

[Разбор связанной реализации](symbols-0085.md#sym-84502)

<a id="sym-85280"></a>

## UE::PoseSearch::FDatabaseEdMode::Render

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEdMode.h, строка 23 · prototype

```
void UE::PoseSearch::FDatabaseEdMode::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0085.md#sym-84503)

<a id="sym-85281"></a>

## UE::PoseSearch::FDatabaseEdMode::HandleClick

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEdMode.h, строка 24 · prototype

```
bool UE::PoseSearch::FDatabaseEdMode::HandleClick(FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,const FViewportClick & Click)
```

[Разбор связанной реализации](symbols-0085.md#sym-84504)

<a id="sym-85282"></a>

## UE::PoseSearch::FDatabaseEdMode::StartTracking

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEdMode.h, строка 28 · prototype

```
bool UE::PoseSearch::FDatabaseEdMode::StartTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

[Разбор связанной реализации](symbols-0085.md#sym-84505)

<a id="sym-85283"></a>

## UE::PoseSearch::FDatabaseEdMode::EndTracking

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEdMode.h, строка 29 · prototype

```
bool UE::PoseSearch::FDatabaseEdMode::EndTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

[Разбор связанной реализации](symbols-0085.md#sym-84506)

<a id="sym-85284"></a>

## UE::PoseSearch::FDatabaseEdMode::InputDelta

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEdMode.h, строка 30 · prototype

```
bool UE::PoseSearch::FDatabaseEdMode::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

[Разбор связанной реализации](symbols-0085.md#sym-84507)

<a id="sym-85285"></a>

## UE::PoseSearch::FDatabaseEdMode::InputKey

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEdMode.h, строка 36 · prototype

```
bool UE::PoseSearch::FDatabaseEdMode::InputKey(FEditorViewportClient * ViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event)
```

[Разбор связанной реализации](symbols-0085.md#sym-84508)

<a id="sym-85286"></a>

## UE::PoseSearch::FDatabaseEdMode::AllowWidgetMove

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEdMode.h, строка 41 · prototype

```
bool UE::PoseSearch::FDatabaseEdMode::AllowWidgetMove()
```

[Разбор связанной реализации](symbols-0085.md#sym-84509)

<a id="sym-85287"></a>

## UE::PoseSearch::FDatabaseEdMode::ShouldDrawWidget

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEdMode.h, строка 42 · prototype

```
bool UE::PoseSearch::FDatabaseEdMode::ShouldDrawWidget() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84510)

<a id="sym-85288"></a>

## UE::PoseSearch::FDatabaseEdMode::GetWidgetLocation

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEdMode.h, строка 43 · prototype

```
FVector UE::PoseSearch::FDatabaseEdMode::GetWidgetLocation() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84513)

<a id="sym-85289"></a>

## UE::PoseSearch::FDatabaseEdMode::GetCustomDrawingCoordinateSystem

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEdMode.h, строка 44 · prototype

```
bool UE::PoseSearch::FDatabaseEdMode::GetCustomDrawingCoordinateSystem(FMatrix & InMatrix,void * InData)
```

[Разбор связанной реализации](symbols-0085.md#sym-84511)

<a id="sym-85290"></a>

## UE::PoseSearch::FDatabaseEdMode::GetCustomInputCoordinateSystem

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEdMode.h, строка 45 · prototype

```
bool UE::PoseSearch::FDatabaseEdMode::GetCustomInputCoordinateSystem(FMatrix & InMatrix,void * InData)
```

[Разбор связанной реализации](symbols-0085.md#sym-84512)

<a id="sym-85291"></a>

## UE::PoseSearch::FDatabaseEdMode::RequiresLegacyViewportInteractions

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEdMode.h, строка 46 · function

```
bool UE::PoseSearch::FDatabaseEdMode::RequiresLegacyViewportInteractions() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–46

```
46 Возвращает false
```

<a id="sym-85292"></a>

## UE::PoseSearch::FDatabaseEditor::InitAssetEditor

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEditor.h, строка 28 · prototype

```
void UE::PoseSearch::FDatabaseEditor::InitAssetEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UPoseSearchDatabase * DatabaseAsset)
```

[Разбор связанной реализации](symbols-0085.md#sym-84525)

<a id="sym-85293"></a>

## UE::PoseSearch::FDatabaseEditor::~FDatabaseEditor

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEditor.h, строка 32 · prototype

```
UE::PoseSearch::FDatabaseEditor::~FDatabaseEditor()
```

[Разбор связанной реализации](symbols-0085.md#sym-84530)

<a id="sym-85294"></a>

## UE::PoseSearch::FDatabaseEditor::RegisterTabSpawners

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEditor.h, строка 34 · prototype

```
void UE::PoseSearch::FDatabaseEditor::RegisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0085.md#sym-84531)

<a id="sym-85295"></a>

## UE::PoseSearch::FDatabaseEditor::UnregisterTabSpawners

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEditor.h, строка 35 · prototype

```
void UE::PoseSearch::FDatabaseEditor::UnregisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0085.md#sym-84532)

<a id="sym-85296"></a>

## UE::PoseSearch::FDatabaseEditor::GetToolkitFName

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEditor.h, строка 36 · prototype

```
FName UE::PoseSearch::FDatabaseEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84533)

<a id="sym-85297"></a>

## UE::PoseSearch::FDatabaseEditor::GetBaseToolkitName

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEditor.h, строка 37 · prototype

```
FText UE::PoseSearch::FDatabaseEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84534)

<a id="sym-85298"></a>

## UE::PoseSearch::FDatabaseEditor::GetToolkitName

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEditor.h, строка 38 · prototype

```
FText UE::PoseSearch::FDatabaseEditor::GetToolkitName() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84535)

<a id="sym-85299"></a>

## UE::PoseSearch::FDatabaseEditor::GetWorldCentricTabColorScale

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEditor.h, строка 39 · prototype

```
FLinearColor UE::PoseSearch::FDatabaseEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84536)

<a id="sym-85300"></a>

## UE::PoseSearch::FDatabaseEditor::GetWorldCentricTabPrefix

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEditor.h, строка 40 · prototype

```
FString UE::PoseSearch::FDatabaseEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84537)

<a id="sym-85301"></a>

## UE::PoseSearch::FDatabaseEditor::GetPoseSearchDatabase

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEditor.h, строка 42 · prototype

```
const UPoseSearchDatabase * UE::PoseSearch::FDatabaseEditor::GetPoseSearchDatabase() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84514)

<a id="sym-85302"></a>

## UE::PoseSearch::FDatabaseEditor::GetPoseSearchDatabase

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEditor.h, строка 43 · prototype

```
UPoseSearchDatabase * UE::PoseSearch::FDatabaseEditor::GetPoseSearchDatabase()
```

[Разбор связанной реализации](symbols-0085.md#sym-84515)

<a id="sym-85303"></a>

## UE::PoseSearch::FDatabaseEditor::GetViewModel

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEditor.h, строка 44 · function

```
FDatabaseViewModel * UE::PoseSearch::FDatabaseEditor::GetViewModel() const
```

Возвращает результат ViewModel.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает ViewModel.Get()
```

<a id="sym-85304"></a>

## UE::PoseSearch::FDatabaseEditor::GetViewModelSharedPtr

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEditor.h, строка 45 · function

```
TSharedPtr<FDatabaseViewModel> UE::PoseSearch::FDatabaseEditor::GetViewModelSharedPtr() const
```

AST · строки 45–45

```
45 Возвращает ViewModel
```

<a id="sym-85305"></a>

## UE::PoseSearch::FDatabaseEditor::SetSelectedPoseIdx

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEditor.h, строка 47 · prototype

```
void UE::PoseSearch::FDatabaseEditor::SetSelectedPoseIdx(int32 PoseIdx,bool bDrawQuery,TConstArrayView<float> InQueryVector)
```

[Разбор связанной реализации](symbols-0085.md#sym-84516)

<a id="sym-85306"></a>

## UE::PoseSearch::FDatabaseEditor::SetDrawQueryVector

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEditor.h, строка 48 · prototype

```
void UE::PoseSearch::FDatabaseEditor::SetDrawQueryVector(bool bValue)
```

[Разбор связанной реализации](symbols-0085.md#sym-84517)

<a id="sym-85307"></a>

## UE::PoseSearch::FDatabaseEditor::PreviewBackwardEnd

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEditor.h, строка 50 · prototype

```
void UE::PoseSearch::FDatabaseEditor::PreviewBackwardEnd()
```

[Разбор связанной реализации](symbols-0085.md#sym-84518)

<a id="sym-85308"></a>

## UE::PoseSearch::FDatabaseEditor::PreviewBackwardStep

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEditor.h, строка 51 · prototype

```
void UE::PoseSearch::FDatabaseEditor::PreviewBackwardStep()
```

[Разбор связанной реализации](symbols-0085.md#sym-84519)

<a id="sym-85309"></a>

## UE::PoseSearch::FDatabaseEditor::PreviewBackward

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEditor.h, строка 52 · prototype

```
void UE::PoseSearch::FDatabaseEditor::PreviewBackward()
```

[Разбор связанной реализации](symbols-0085.md#sym-84520)

<a id="sym-85310"></a>

## UE::PoseSearch::FDatabaseEditor::PreviewPause

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEditor.h, строка 53 · prototype

```
void UE::PoseSearch::FDatabaseEditor::PreviewPause()
```

[Разбор связанной реализации](symbols-0085.md#sym-84521)

<a id="sym-85311"></a>

## UE::PoseSearch::FDatabaseEditor::PreviewForward

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEditor.h, строка 54 · prototype

```
void UE::PoseSearch::FDatabaseEditor::PreviewForward()
```

[Разбор связанной реализации](symbols-0085.md#sym-84522)

<a id="sym-85312"></a>

## UE::PoseSearch::FDatabaseEditor::PreviewForwardStep

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEditor.h, строка 55 · prototype

```
void UE::PoseSearch::FDatabaseEditor::PreviewForwardStep()
```

[Разбор связанной реализации](symbols-0085.md#sym-84523)

<a id="sym-85313"></a>

## UE::PoseSearch::FDatabaseEditor::PreviewForwardEnd

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEditor.h, строка 56 · prototype

```
void UE::PoseSearch::FDatabaseEditor::PreviewForwardEnd()
```

[Разбор связанной реализации](symbols-0085.md#sym-84524)

<a id="sym-85314"></a>

## UE::PoseSearch::FDatabaseEditor::SpawnTab_Viewport

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEditor.h, строка 60 · prototype

```
TSharedRef<SDockTab> UE::PoseSearch::FDatabaseEditor::SpawnTab_Viewport(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0085.md#sym-84538)

<a id="sym-85315"></a>

## UE::PoseSearch::FDatabaseEditor::SpawnTab_AssetDetails

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEditor.h, строка 61 · prototype

```
TSharedRef<SDockTab> UE::PoseSearch::FDatabaseEditor::SpawnTab_AssetDetails(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0085.md#sym-84539)

<a id="sym-85316"></a>

## UE::PoseSearch::FDatabaseEditor::SpawnTab_PreviewSettings

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEditor.h, строка 62 · prototype

```
TSharedRef<SDockTab> UE::PoseSearch::FDatabaseEditor::SpawnTab_PreviewSettings(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0085.md#sym-84540)

<a id="sym-85317"></a>

## UE::PoseSearch::FDatabaseEditor::SpawnTab_AssetTreeView

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEditor.h, строка 63 · prototype

```
TSharedRef<SDockTab> UE::PoseSearch::FDatabaseEditor::SpawnTab_AssetTreeView(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0085.md#sym-84541)

<a id="sym-85318"></a>

## UE::PoseSearch::FDatabaseEditor::SpawnTab_SelectionDetails

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEditor.h, строка 64 · prototype

```
TSharedRef<SDockTab> UE::PoseSearch::FDatabaseEditor::SpawnTab_SelectionDetails(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0085.md#sym-84542)

<a id="sym-85319"></a>

## UE::PoseSearch::FDatabaseEditor::SpawnTab_StatisticsOverview

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEditor.h, строка 65 · prototype

```
TSharedRef<SDockTab> UE::PoseSearch::FDatabaseEditor::SpawnTab_StatisticsOverview(const FSpawnTabArgs & Args) const
```

[Разбор связанной реализации](symbols-0085.md#sym-84543)

<a id="sym-85320"></a>

## UE::PoseSearch::FDatabaseEditor::SpawnTab_DataDetails

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEditor.h, строка 66 · prototype

```
TSharedRef<SDockTab> UE::PoseSearch::FDatabaseEditor::SpawnTab_DataDetails(const FSpawnTabArgs & Args) const
```

[Разбор связанной реализации](symbols-0085.md#sym-84544)

<a id="sym-85321"></a>

## UE::PoseSearch::FDatabaseEditor::SpawnTab_AssetBrowser

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEditor.h, строка 67 · prototype

```
TSharedRef<SDockTab> UE::PoseSearch::FDatabaseEditor::SpawnTab_AssetBrowser(const FSpawnTabArgs & Args) const
```

[Разбор связанной реализации](symbols-0085.md#sym-84545)

<a id="sym-85322"></a>

## UE::PoseSearch::FDatabaseEditor::OnFinishedChangingSelectionProperties

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEditor.h, строка 69 · prototype

```
void UE::PoseSearch::FDatabaseEditor::OnFinishedChangingSelectionProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0085.md#sym-84546)

<a id="sym-85323"></a>

## UE::PoseSearch::FDatabaseEditor::OnAssetTreeSelectionChanged

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEditor.h, строка 70 · prototype

```
void UE::PoseSearch::FDatabaseEditor::OnAssetTreeSelectionChanged(const TArrayView<TSharedPtr<FDatabaseAssetTreeNode>> & SelectedItems,ESelectInfo::Type SelectionType)
```

[Разбор связанной реализации](symbols-0085.md#sym-84547)

<a id="sym-85324"></a>

## UE::PoseSearch::FDatabaseEditor::RefreshStatisticsWidgetInformation

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEditor.h, строка 74 · prototype

```
void UE::PoseSearch::FDatabaseEditor::RefreshStatisticsWidgetInformation()
```

[Разбор связанной реализации](symbols-0085.md#sym-84549)

<a id="sym-85325"></a>

## UE::PoseSearch::FDatabaseEditor::RefreshEditor

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEditor.h, строка 75 · prototype

```
void UE::PoseSearch::FDatabaseEditor::RefreshEditor()
```

[Разбор связанной реализации](symbols-0085.md#sym-84550)

<a id="sym-85326"></a>

## UE::PoseSearch::FDatabaseEditor::GetInitializedSelectionWidget

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEditor.h, строка 82 · prototype

```
FSelectionWidget & UE::PoseSearch::FDatabaseEditor::GetInitializedSelectionWidget()
```

[Разбор связанной реализации](symbols-0085.md#sym-84548)

<a id="sym-85327"></a>

## UE::PoseSearch::FDatabaseEditorCommands::FDatabaseEditorCommands

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEditorCommands.h, строка 15 · function

```
UE::PoseSearch::FDatabaseEditorCommands::FDatabaseEditorCommands()
```

AST · строки 15–22

```
16 Инициализирует — : TCommands<FDatabaseEditorCommands>( TEXT("PoseSearchDatabaseEditor"), NSLOCTEXT("Contexts", "PoseSearchDatabase", "Pose Search Database"), NAME_None, FAppStyle::GetAppStyleSetName())
21 Пустое тело функции.
```

<a id="sym-85328"></a>

## UE::PoseSearch::FDatabaseEditorCommands::RegisterCommands

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEditorCommands.h, строка 24 · prototype

```
void UE::PoseSearch::FDatabaseEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0085.md#sym-84566)

<a id="sym-85329"></a>

## FPoseSearchDatabaseMemoryStats::Initialize

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEditorReflection.h, строка 59 · prototype

```
void FPoseSearchDatabaseMemoryStats::Initialize(const UPoseSearchDatabase * PoseSearchDatabase)
```

Реализация для этой записи пока не установлена.

<a id="sym-85330"></a>

## UPoseSearchDatabaseStatistics::Initialize

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseEditorReflection.h, строка 161 · prototype

```
void UPoseSearchDatabaseStatistics::Initialize(const UPoseSearchDatabase * PoseSearchDatabase)
```

[Разбор связанной реализации](symbols-0085.md#sym-84567)

Комментарий исходника

```
Initialize statistics given a database
```

<a id="sym-85331"></a>

## UPoseSearchDatabaseFactory::ConfigureProperties

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseFactory.h, строка 26 · prototype

```
UE_API bool UPoseSearchDatabaseFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0085.md#sym-84572)

Комментарий исходника

```
UFactory interface
```

<a id="sym-85332"></a>

## UPoseSearchDatabaseFactory::FactoryCreateNew

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseFactory.h, строка 27 · prototype

```
UE_API UObject * UPoseSearchDatabaseFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0085.md#sym-84573)

<a id="sym-85333"></a>

## UPoseSearchDatabaseFactory::GetDefaultNewAssetName

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseFactory.h, строка 28 · prototype

```
UE_API FString UPoseSearchDatabaseFactory::GetDefaultNewAssetName() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84574)

<a id="sym-85334"></a>

## UPoseSearchDatabaseFactory::OnTargetSchemaSelected

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseFactory.h, строка 31 · prototype

```
UE_API void UPoseSearchDatabaseFactory::OnTargetSchemaSelected(const FAssetData & SelectedAsset)
```

[Разбор связанной реализации](symbols-0085.md#sym-84571)

<a id="sym-85335"></a>

## UE::PoseSearch::FDatabasePreviewScene::FDatabasePreviewScene

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabasePreviewScene.h, строка 16 · prototype

```
UE::PoseSearch::FDatabasePreviewScene::FDatabasePreviewScene(ConstructionValues CVs,const TSharedRef<FDatabaseEditor> & Editor)
```

[Разбор связанной реализации](symbols-0085.md#sym-84575)

<a id="sym-85336"></a>

## UE::PoseSearch::FDatabasePreviewScene::~FDatabasePreviewScene

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabasePreviewScene.h, строка 19 · prototype

```
UE::PoseSearch::FDatabasePreviewScene::~FDatabasePreviewScene()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-85337"></a>

## UE::PoseSearch::FDatabasePreviewScene::Tick

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabasePreviewScene.h, строка 21 · prototype

```
void UE::PoseSearch::FDatabasePreviewScene::Tick(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0085.md#sym-84576)

<a id="sym-85338"></a>

## UE::PoseSearch::FDatabasePreviewScene::GetEditor

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabasePreviewScene.h, строка 23 · function

```
TSharedRef<FDatabaseEditor> UE::PoseSearch::FDatabasePreviewScene::GetEditor() const
```

AST · строки 23–26

```
25 Возвращает EditorPtr.Pin().ToSharedRef()
```

<a id="sym-85339"></a>

## UE::PoseSearch::FDatabasePreviewActor::SpawnPreviewActor

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 35 · prototype

```
bool UE::PoseSearch::FDatabasePreviewActor::SpawnPreviewActor(UWorld * World,const UPoseSearchDatabase * PoseSearchDatabase,int32 IndexAssetIdx,const FRole & Role,const FTransform & SamplerRootTransformOrigin,int32 PoseIdxForTimeOffset=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0085.md#sym-84580)

<a id="sym-85340"></a>

## UE::PoseSearch::FDatabasePreviewActor::UpdatePreviewActor

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 36 · prototype

```
void UE::PoseSearch::FDatabasePreviewActor::UpdatePreviewActor(const UPoseSearchDatabase * PoseSearchDatabase,float PlayTime,bool bQuantizeAnimationToPoseData)
```

[Разбор связанной реализации](symbols-0085.md#sym-84581)

<a id="sym-85341"></a>

## UE::PoseSearch::FDatabasePreviewActor::DrawPreviewActors

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 37 · prototype

```
bool UE::PoseSearch::FDatabasePreviewActor::DrawPreviewActors(TConstArrayView<FDatabasePreviewActor> PreviewActors,const UPoseSearchDatabase * PoseSearchDatabase,bool bDisplayRootMotionSpeed,bool bDisplayBlockTransition,bool bDisplayEventData,TConstArrayView<float> QueryVector)
```

[Разбор связанной реализации](symbols-0085.md#sym-84583)

<a id="sym-85342"></a>

## UE::PoseSearch::FDatabasePreviewActor::Destroy

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 39 · prototype

```
void UE::PoseSearch::FDatabasePreviewActor::Destroy()
```

[Разбор связанной реализации](symbols-0085.md#sym-84582)

<a id="sym-85343"></a>

## UE::PoseSearch::FDatabasePreviewActor::GetDebugSkelMeshComponent

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 41 · prototype

```
UDebugSkelMeshComponent * UE::PoseSearch::FDatabasePreviewActor::GetDebugSkelMeshComponent()
```

[Разбор связанной реализации](symbols-0085.md#sym-84585)

<a id="sym-85344"></a>

## UE::PoseSearch::FDatabasePreviewActor::GetDebugSkelMeshComponent

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 42 · prototype

```
const UDebugSkelMeshComponent * UE::PoseSearch::FDatabasePreviewActor::GetDebugSkelMeshComponent() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84584)

<a id="sym-85345"></a>

## UE::PoseSearch::FDatabasePreviewActor::GetAnimPreviewInstance

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 43 · prototype

```
const UAnimPreviewInstance * UE::PoseSearch::FDatabasePreviewActor::GetAnimPreviewInstance() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84586)

<a id="sym-85346"></a>

## UE::PoseSearch::FDatabasePreviewActor::GetSampler

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 44 · function

```
const FAnimationAssetSampler & UE::PoseSearch::FDatabasePreviewActor::GetSampler() const
```

Границы Ctags · строки 44–44

```
44 Возвращает Sampler
```

<a id="sym-85347"></a>

## UE::PoseSearch::FDatabasePreviewActor::GetActor

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 46 · function

```
const AActor * UE::PoseSearch::FDatabasePreviewActor::GetActor() const
```

Возвращает результат ActorPtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает ActorPtr.Get()
```

<a id="sym-85348"></a>

## UE::PoseSearch::FDatabasePreviewActor::GetIndexAssetIndex

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 47 · function

```
int32 UE::PoseSearch::FDatabasePreviewActor::GetIndexAssetIndex() const
```

AST · строки 47–47

```
47 Возвращает IndexAssetIndex
```

<a id="sym-85349"></a>

## UE::PoseSearch::FDatabasePreviewActor::GetCurrentPoseIndex

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 48 · function

```
int32 UE::PoseSearch::FDatabasePreviewActor::GetCurrentPoseIndex() const
```

AST · строки 48–48

```
48 Возвращает CurrentPoseIndex
```

<a id="sym-85350"></a>

## UE::PoseSearch::FDatabasePreviewActor::GetPlayTimeOffset

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 49 · function

```
float UE::PoseSearch::FDatabasePreviewActor::GetPlayTimeOffset() const
```

AST · строки 49–49

```
49 Возвращает PlayTimeOffset
```

<a id="sym-85351"></a>

## UE::PoseSearch::FDatabasePreviewActor::GetAnimPreviewInstanceInternal

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 52 · prototype

```
UAnimPreviewInstance * UE::PoseSearch::FDatabasePreviewActor::GetAnimPreviewInstanceInternal()
```

[Разбор связанной реализации](symbols-0085.md#sym-84587)

<a id="sym-85352"></a>

## UE::PoseSearch::FDatabaseViewModel::AddReferencedObjects

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 72 · prototype

```
void UE::PoseSearch::FDatabaseViewModel::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0085.md#sym-84588)

Комментарий исходника

```
~ FGCObject interface
```

<a id="sym-85353"></a>

## UE::PoseSearch::FDatabaseViewModel::GetReferencerName

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 73 · function

```
FString UE::PoseSearch::FDatabaseViewModel::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FPoseSearchDatabaseViewModel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает TEXT("FPoseSearchDatabaseViewModel")
```

<a id="sym-85354"></a>

## UE::PoseSearch::FDatabaseViewModel::Initialize

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 75 · prototype

```
void UE::PoseSearch::FDatabaseViewModel::Initialize(UPoseSearchDatabase * InPoseSearchDatabase,const TSharedRef<FDatabasePreviewScene> & InPreviewScene,const TSharedRef<SDatabaseDataDetails> & InDatabaseDataDetails)
```

[Разбор связанной реализации](symbols-0085.md#sym-84589)

<a id="sym-85355"></a>

## UE::PoseSearch::FDatabaseViewModel::RemovePreviewActors

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 77 · prototype

```
void UE::PoseSearch::FDatabaseViewModel::RemovePreviewActors()
```

[Разбор связанной реализации](symbols-0085.md#sym-84601)

<a id="sym-85356"></a>

## UE::PoseSearch::FDatabaseViewModel::BuildSearchIndex

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 78 · prototype

```
void UE::PoseSearch::FDatabaseViewModel::BuildSearchIndex()
```

[Разбор связанной реализации](symbols-0085.md#sym-84590)

<a id="sym-85357"></a>

## UE::PoseSearch::FDatabaseViewModel::PreviewBackwardEnd

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 80 · prototype

```
void UE::PoseSearch::FDatabaseViewModel::PreviewBackwardEnd()
```

[Разбор связанной реализации](symbols-0085.md#sym-84591)

<a id="sym-85358"></a>

## UE::PoseSearch::FDatabaseViewModel::PreviewBackwardStep

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 81 · prototype

```
void UE::PoseSearch::FDatabaseViewModel::PreviewBackwardStep()
```

[Разбор связанной реализации](symbols-0085.md#sym-84592)

<a id="sym-85359"></a>

## UE::PoseSearch::FDatabaseViewModel::PreviewBackward

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 82 · prototype

```
void UE::PoseSearch::FDatabaseViewModel::PreviewBackward()
```

[Разбор связанной реализации](symbols-0085.md#sym-84593)

<a id="sym-85360"></a>

## UE::PoseSearch::FDatabaseViewModel::PreviewPause

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 83 · prototype

```
void UE::PoseSearch::FDatabaseViewModel::PreviewPause()
```

[Разбор связанной реализации](symbols-0085.md#sym-84594)

<a id="sym-85361"></a>

## UE::PoseSearch::FDatabaseViewModel::PreviewForward

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 84 · prototype

```
void UE::PoseSearch::FDatabaseViewModel::PreviewForward()
```

[Разбор связанной реализации](symbols-0085.md#sym-84595)

<a id="sym-85362"></a>

## UE::PoseSearch::FDatabaseViewModel::PreviewForwardStep

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 85 · prototype

```
void UE::PoseSearch::FDatabaseViewModel::PreviewForwardStep()
```

[Разбор связанной реализации](symbols-0085.md#sym-84596)

<a id="sym-85363"></a>

## UE::PoseSearch::FDatabaseViewModel::PreviewForwardEnd

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 86 · prototype

```
void UE::PoseSearch::FDatabaseViewModel::PreviewForwardEnd()
```

[Разбор связанной реализации](symbols-0085.md#sym-84597)

<a id="sym-85364"></a>

## UE::PoseSearch::FDatabaseViewModel::GetPoseSearchDatabase

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 88 · function

```
UPoseSearchDatabase * UE::PoseSearch::FDatabaseViewModel::GetPoseSearchDatabase()
```

Возвращает результат PoseSearchDatabasePtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–88

```
88 Возвращает PoseSearchDatabasePtr.Get()
```

<a id="sym-85365"></a>

## UE::PoseSearch::FDatabaseViewModel::GetPoseSearchDatabase

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 89 · function

```
const UPoseSearchDatabase * UE::PoseSearch::FDatabaseViewModel::GetPoseSearchDatabase() const
```

Возвращает результат PoseSearchDatabasePtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–89

```
89 Возвращает PoseSearchDatabasePtr.Get()
```

<a id="sym-85366"></a>

## UE::PoseSearch::FDatabaseViewModel::OnPreviewActorClassChanged

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 90 · prototype

```
void UE::PoseSearch::FDatabaseViewModel::OnPreviewActorClassChanged()
```

[Разбор связанной реализации](symbols-0085.md#sym-84599)

<a id="sym-85367"></a>

## UE::PoseSearch::FDatabaseViewModel::Tick

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 92 · prototype

```
void UE::PoseSearch::FDatabaseViewModel::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0085.md#sym-84600)

<a id="sym-85368"></a>

## UE::PoseSearch::FDatabaseViewModel::GetPreviewActors

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 94 · function

```
const TArray<TArray<FDatabasePreviewActor>> & UE::PoseSearch::FDatabaseViewModel::GetPreviewActors() const
```

Границы Ctags · строки 94–94

```
94 Возвращает PreviewActors
```

<a id="sym-85369"></a>

## UE::PoseSearch::FDatabaseViewModel::GetPreviewActors

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 95 · function

```
TArray<TArray<FDatabasePreviewActor>> & UE::PoseSearch::FDatabaseViewModel::GetPreviewActors()
```

Границы Ctags · строки 95–95

```
95 Возвращает PreviewActors
```

<a id="sym-85370"></a>

## UE::PoseSearch::FDatabaseViewModel::ToggleDisplayRootMotionSpeed

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 97 · function

```
void UE::PoseSearch::FDatabaseViewModel::ToggleDisplayRootMotionSpeed()
```

AST · строки 97–97

```
97 Записывает в bDisplayRootMotionSpeed значение !bDisplayRootMotionSpeed
```

<a id="sym-85371"></a>

## UE::PoseSearch::FDatabaseViewModel::IsDisplayRootMotionSpeedChecked

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 98 · function

```
bool UE::PoseSearch::FDatabaseViewModel::IsDisplayRootMotionSpeedChecked() const
```

AST · строки 98–98

```
98 Возвращает bDisplayRootMotionSpeed
```

<a id="sym-85372"></a>

## UE::PoseSearch::FDatabaseViewModel::ToggleQuantizeAnimationToPoseData

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 100 · function

```
void UE::PoseSearch::FDatabaseViewModel::ToggleQuantizeAnimationToPoseData()
```

AST · строки 100–100

```
100 Записывает в bQuantizeAnimationToPoseData значение !bQuantizeAnimationToPoseData
```

<a id="sym-85373"></a>

## UE::PoseSearch::FDatabaseViewModel::IsQuantizeAnimationToPoseDataChecked

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 101 · function

```
bool UE::PoseSearch::FDatabaseViewModel::IsQuantizeAnimationToPoseDataChecked() const
```

AST · строки 101–101

```
101 Возвращает bQuantizeAnimationToPoseData
```

<a id="sym-85374"></a>

## UE::PoseSearch::FDatabaseViewModel::ToggleShowBones

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 103 · function

```
void UE::PoseSearch::FDatabaseViewModel::ToggleShowBones()
```

AST · строки 103–103

```
103 Записывает в bShowBones значение !bShowBones
```

<a id="sym-85375"></a>

## UE::PoseSearch::FDatabaseViewModel::IsShowBonesChecked

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 104 · function

```
bool UE::PoseSearch::FDatabaseViewModel::IsShowBonesChecked() const
```

AST · строки 104–104

```
104 Возвращает bShowBones
```

<a id="sym-85376"></a>

## UE::PoseSearch::FDatabaseViewModel::ToggleDisplayBlockTransition

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 106 · function

```
void UE::PoseSearch::FDatabaseViewModel::ToggleDisplayBlockTransition()
```

AST · строки 106–106

```
106 Записывает в bDisplayBlockTransition значение !bDisplayBlockTransition
```

<a id="sym-85377"></a>

## UE::PoseSearch::FDatabaseViewModel::IsDisplayBlockTransitionChecked

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 107 · function

```
bool UE::PoseSearch::FDatabaseViewModel::IsDisplayBlockTransitionChecked() const
```

AST · строки 107–107

```
107 Возвращает bDisplayBlockTransition
```

<a id="sym-85378"></a>

## UE::PoseSearch::FDatabaseViewModel::ToggleDisplayEventData

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 109 · function

```
void UE::PoseSearch::FDatabaseViewModel::ToggleDisplayEventData()
```

AST · строки 109–109

```
109 Записывает в bDisplayEventData значение !bDisplayEventData
```

<a id="sym-85379"></a>

## UE::PoseSearch::FDatabaseViewModel::IsDisplayEventDataChecked

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 110 · function

```
bool UE::PoseSearch::FDatabaseViewModel::IsDisplayEventDataChecked() const
```

AST · строки 110–110

```
110 Возвращает bDisplayEventData
```

<a id="sym-85380"></a>

## UE::PoseSearch::FDatabaseViewModel::AddAnimationAssetToDatabase

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 112 · prototype

```
void UE::PoseSearch::FDatabaseViewModel::AddAnimationAssetToDatabase(UObject * AnimationAsset)
```

[Разбор связанной реализации](symbols-0085.md#sym-84602)

<a id="sym-85381"></a>

## UE::PoseSearch::FDatabaseViewModel::DeleteFromDatabase

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 113 · prototype

```
bool UE::PoseSearch::FDatabaseViewModel::DeleteFromDatabase(int32 AnimationAssetIndex)
```

[Разбор связанной реализации](symbols-0085.md#sym-84603)

<a id="sym-85382"></a>

## UE::PoseSearch::FDatabaseViewModel::SetDisableReselection

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 115 · prototype

```
void UE::PoseSearch::FDatabaseViewModel::SetDisableReselection(int32 AnimationAssetIndex,bool bEnabled)
```

[Разбор связанной реализации](symbols-0085.md#sym-84604)

<a id="sym-85383"></a>

## UE::PoseSearch::FDatabaseViewModel::IsDisableReselection

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 116 · prototype

```
bool UE::PoseSearch::FDatabaseViewModel::IsDisableReselection(int32 AnimationAssetIndex) const
```

[Разбор связанной реализации](symbols-0085.md#sym-84605)

<a id="sym-85384"></a>

## UE::PoseSearch::FDatabaseViewModel::SetIsEnabled

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 118 · prototype

```
void UE::PoseSearch::FDatabaseViewModel::SetIsEnabled(int32 AnimationAssetIndex,bool bEnabled)
```

[Разбор связанной реализации](symbols-0085.md#sym-84606)

<a id="sym-85385"></a>

## UE::PoseSearch::FDatabaseViewModel::IsEnabled

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 119 · prototype

```
bool UE::PoseSearch::FDatabaseViewModel::IsEnabled(int32 AnimationAssetIndex) const
```

[Разбор связанной реализации](symbols-0085.md#sym-84607)

<a id="sym-85386"></a>

## UE::PoseSearch::FDatabaseViewModel::SetAnimationAsset

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 121 · prototype

```
bool UE::PoseSearch::FDatabaseViewModel::SetAnimationAsset(int32 AnimationAssetIndex,UObject * AnimAsset)
```

[Разбор связанной реализации](symbols-0085.md#sym-84608)

<a id="sym-85387"></a>

## UE::PoseSearch::FDatabaseViewModel::SetMirrorOption

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 123 · prototype

```
void UE::PoseSearch::FDatabaseViewModel::SetMirrorOption(int32 AnimationAssetIndex,EPoseSearchMirrorOption InMirrorOption)
```

[Разбор связанной реализации](symbols-0085.md#sym-84609)

<a id="sym-85388"></a>

## UE::PoseSearch::FDatabaseViewModel::GetMirrorOption

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 124 · prototype

```
EPoseSearchMirrorOption UE::PoseSearch::FDatabaseViewModel::GetMirrorOption(int32 AnimationAssetIndex)
```

[Разбор связанной реализации](symbols-0085.md#sym-84610)

<a id="sym-85389"></a>

## UE::PoseSearch::FDatabaseViewModel::SetSelectedNode

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 126 · prototype

```
int32 UE::PoseSearch::FDatabaseViewModel::SetSelectedNode(int32 PoseIdx,bool bClearSelection,bool bDrawQuery,TConstArrayView<float> InQueryVector)
```

[Разбор связанной реализации](symbols-0085.md#sym-84611)

<a id="sym-85390"></a>

## UE::PoseSearch::FDatabaseViewModel::SetSelectedNodes

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 127 · prototype

```
void UE::PoseSearch::FDatabaseViewModel::SetSelectedNodes(const TArrayView<TSharedPtr<FDatabaseAssetTreeNode>> & InSelectedNodes)
```

[Разбор связанной реализации](symbols-0085.md#sym-84612)

<a id="sym-85391"></a>

## UE::PoseSearch::FDatabaseViewModel::ProcessSelectedActor

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 128 · prototype

```
void UE::PoseSearch::FDatabaseViewModel::ProcessSelectedActor(AActor * Actor)
```

[Разбор связанной реализации](symbols-0085.md#sym-84613)

<a id="sym-85392"></a>

## UE::PoseSearch::FDatabaseViewModel::GetQueryVector

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 130 · function

```
TConstArrayView<float> UE::PoseSearch::FDatabaseViewModel::GetQueryVector() const
```

AST · строки 130–130

```
130 Возвращает QueryVector
```

<a id="sym-85393"></a>

## UE::PoseSearch::FDatabaseViewModel::SetDrawQueryVector

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 131 · prototype

```
void UE::PoseSearch::FDatabaseViewModel::SetDrawQueryVector(bool bValue)
```

[Разбор связанной реализации](symbols-0085.md#sym-84614)

<a id="sym-85394"></a>

## UE::PoseSearch::FDatabaseViewModel::ShouldDrawQueryVector

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 132 · function

```
bool UE::PoseSearch::FDatabaseViewModel::ShouldDrawQueryVector() const
```

AST · строки 132–132

```
132 Возвращает bDrawQueryVector && !bIsEditorSelection
```

<a id="sym-85395"></a>

## UE::PoseSearch::FDatabaseViewModel::GetSelectedActorIndexAsset

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 134 · prototype

```
const FSearchIndexAsset * UE::PoseSearch::FDatabaseViewModel::GetSelectedActorIndexAsset() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84615)

<a id="sym-85396"></a>

## UE::PoseSearch::FDatabaseViewModel::GetPreviewPlayRange

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 136 · prototype

```
TRange<double> UE::PoseSearch::FDatabaseViewModel::GetPreviewPlayRange() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84616)

<a id="sym-85397"></a>

## UE::PoseSearch::FDatabaseViewModel::SetPlayTime

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 138 · prototype

```
void UE::PoseSearch::FDatabaseViewModel::SetPlayTime(float NewPlayTime,bool bInTickPlayTime)
```

[Разбор связанной реализации](symbols-0085.md#sym-84618)

<a id="sym-85398"></a>

## UE::PoseSearch::FDatabaseViewModel::GetPlayTime

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 139 · prototype

```
float UE::PoseSearch::FDatabaseViewModel::GetPlayTime() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84617)

<a id="sym-85399"></a>

## UE::PoseSearch::FDatabaseViewModel::IsEditorSelection

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 140 · function

```
bool UE::PoseSearch::FDatabaseViewModel::IsEditorSelection() const
```

AST · строки 140–140

```
140 Возвращает bIsEditorSelection
```

<a id="sym-85400"></a>

## UE::PoseSearch::FDatabaseViewModel::GetAnimationTime

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 141 · prototype

```
bool UE::PoseSearch::FDatabaseViewModel::GetAnimationTime(int32 SourceAssetIdx,float & CurrentPlayTime,FVector & BlendParameters) const
```

[Разбор связанной реализации](symbols-0085.md#sym-84619)

<a id="sym-85401"></a>

## UE::PoseSearch::FDatabaseViewModel::GetWorld

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewModel.h, строка 144 · prototype

```
UWorld * UE::PoseSearch::FDatabaseViewModel::GetWorld()
```

[Разбор связанной реализации](symbols-0085.md#sym-84598)

<a id="sym-85402"></a>

## UE::PoseSearch::FDatabaseViewportClient::FDatabaseViewportClient

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewportClient.h, строка 19 · prototype

```
UE::PoseSearch::FDatabaseViewportClient::FDatabaseViewportClient(const TSharedRef<FDatabasePreviewScene> & InPreviewScene,const TSharedRef<SDatabaseViewport> & InViewport,const TSharedRef<FDatabaseEditor> & InAssetEditor)
```

[Разбор связанной реализации](symbols-0085.md#sym-84620)

<a id="sym-85403"></a>

## UE::PoseSearch::FDatabaseViewportClient::~FDatabaseViewportClient

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewportClient.h, строка 23 · prototype

```
UE::PoseSearch::FDatabaseViewportClient::~FDatabaseViewportClient()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-85404"></a>

## UE::PoseSearch::FDatabaseViewportClient::Draw

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewportClient.h, строка 26 · prototype

```
void UE::PoseSearch::FDatabaseViewportClient::Draw(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0085.md#sym-84623)

Комментарий исходника

```
~FEditorViewportClient interface
```

<a id="sym-85405"></a>

## UE::PoseSearch::FDatabaseViewportClient::TrackingStarted

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewportClient.h, строка 27 · prototype

```
void UE::PoseSearch::FDatabaseViewportClient::TrackingStarted(const struct FInputEventState & InInputState,bool bIsDragging,bool bNudge)
```

[Разбор связанной реализации](symbols-0085.md#sym-84621)

<a id="sym-85406"></a>

## UE::PoseSearch::FDatabaseViewportClient::TrackingStopped

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewportClient.h, строка 28 · prototype

```
void UE::PoseSearch::FDatabaseViewportClient::TrackingStopped()
```

[Разбор связанной реализации](symbols-0085.md#sym-84622)

<a id="sym-85407"></a>

## UE::PoseSearch::FDatabaseViewportClient::GetPreviewScene

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewportClient.h, строка 32 · function

```
TSharedRef<FDatabasePreviewScene> UE::PoseSearch::FDatabaseViewportClient::GetPreviewScene() const
```

AST · строки 32–35

```
34 Возвращает PreviewScenePtr.Pin().ToSharedRef()
```

<a id="sym-85408"></a>

## UE::PoseSearch::FDatabaseViewportClient::GetAssetEditor

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDatabaseViewportClient.h, строка 37 · function

```
TSharedRef<FDatabaseEditor> UE::PoseSearch::FDatabaseViewportClient::GetAssetEditor() const
```

AST · строки 37–40

```
39 Возвращает AssetEditorPtr.Pin().ToSharedRef()
```

<a id="sym-85409"></a>

## UE::PoseSearch::FDebuggerTrackCreator::GetTargetTypeNameInternal

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDebuggerTrackCreator.h, строка 16 · prototype

```
UE_API FName UE::PoseSearch::FDebuggerTrackCreator::GetTargetTypeNameInternal() const
```

[Разбор связанной реализации](symbols-0085.md#sym-84915)

<a id="sym-85410"></a>

## UE::PoseSearch::FDebuggerTrackCreator::GetNameInternal

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDebuggerTrackCreator.h, строка 17 · function

```
FName UE::PoseSearch::FDebuggerTrackCreator::GetNameInternal() const
```

AST · строки 17–17

```
17 Возвращает "PoseSearchDebugger"
```

<a id="sym-85411"></a>

## UE::PoseSearch::FDebuggerTrackCreator::GetTrackTypesInternal

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDebuggerTrackCreator.h, строка 18 · prototype

```
UE_API void UE::PoseSearch::FDebuggerTrackCreator::GetTrackTypesInternal(TArray<RewindDebugger::FRewindDebuggerTrackType> & Types) const
```

[Разбор связанной реализации](symbols-0085.md#sym-84916)

<a id="sym-85412"></a>

## UE::PoseSearch::FDebuggerTrackCreator::CreateTrackInternal

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDebuggerTrackCreator.h, строка 19 · prototype

```
UE_API TSharedPtr<RewindDebugger::FRewindDebuggerTrack> UE::PoseSearch::FDebuggerTrackCreator::CreateTrackInternal(const RewindDebugger::FObjectId & InObjectId) const
```

[Разбор связанной реализации](symbols-0085.md#sym-84917)

<a id="sym-85413"></a>

## UE::PoseSearch::FDebuggerTrackCreator::HasDebugInfoInternal

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDebuggerTrackCreator.h, строка 20 · prototype

```
UE_API bool UE::PoseSearch::FDebuggerTrackCreator::HasDebugInfoInternal(const RewindDebugger::FObjectId & InObjectId) const
```

[Разбор связанной реализации](symbols-0085.md#sym-84918)

<a id="sym-85414"></a>

## UE::PoseSearch::FDebuggerTrackCreator::GetSortOrderPriorityInternal

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchDebuggerTrackCreator.h, строка 21 · function

```
int32 UE::PoseSearch::FDebuggerTrackCreator::GetSortOrderPriorityInternal() const
```

AST · строки 21–21

```
21 Возвращает 10
```

<a id="sym-85415"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchEditor.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPoseSearchEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-85416"></a>

## UE::PoseSearch::FInteractionAssetPreviewActor::SpawnPreviewActor

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 32 · prototype

```
bool UE::PoseSearch::FInteractionAssetPreviewActor::SpawnPreviewActor(UWorld * World,const UPoseSearchInteractionAsset * InteractionAsset,const UE::PoseSearch::FRole & Role)
```

Реализация для этой записи пока не установлена.

<a id="sym-85417"></a>

## UE::PoseSearch::FInteractionAssetPreviewActor::UpdatePreviewActor

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 33 · prototype

```
void UE::PoseSearch::FInteractionAssetPreviewActor::UpdatePreviewActor(const UPoseSearchInteractionAsset * InteractionAsset,float PlayTime)
```

[Разбор связанной реализации](symbols-0086.md#sym-85029)

<a id="sym-85418"></a>

## UE::PoseSearch::FInteractionAssetPreviewActor::Destroy

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 34 · prototype

```
void UE::PoseSearch::FInteractionAssetPreviewActor::Destroy()
```

[Разбор связанной реализации](symbols-0086.md#sym-85030)

<a id="sym-85419"></a>

## UE::PoseSearch::FInteractionAssetPreviewActor::GetAnimPreviewInstance

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 35 · prototype

```
UAnimPreviewInstance * UE::PoseSearch::FInteractionAssetPreviewActor::GetAnimPreviewInstance()
```

[Разбор связанной реализации](symbols-0086.md#sym-85031)

<a id="sym-85420"></a>

## UE::PoseSearch::FInteractionAssetPreviewActor::GetRole

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 36 · function

```
const UE::PoseSearch::FRole & UE::PoseSearch::FInteractionAssetPreviewActor::GetRole() const
```

Границы Ctags · строки 36–36

```
36 Возвращает ActorRole
```

<a id="sym-85421"></a>

## UE::PoseSearch::FInteractionAssetPreviewActor::GetDebugActorTransformFromSampler

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 37 · prototype

```
FTransform UE::PoseSearch::FInteractionAssetPreviewActor::GetDebugActorTransformFromSampler() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85032)

<a id="sym-85422"></a>

## UE::PoseSearch::FInteractionAssetPreviewActor::ForceDebugActorTransform

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 38 · prototype

```
void UE::PoseSearch::FInteractionAssetPreviewActor::ForceDebugActorTransform(const FTransform & ActorTransform)
```

[Разбор связанной реализации](symbols-0086.md#sym-85033)

<a id="sym-85423"></a>

## UE::PoseSearch::FInteractionAssetViewModel::AddReferencedObjects

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 56 · prototype

```
void UE::PoseSearch::FInteractionAssetViewModel::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0086.md#sym-85034)

<a id="sym-85424"></a>

## UE::PoseSearch::FInteractionAssetViewModel::GetReferencerName

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 57 · function

```
FString UE::PoseSearch::FInteractionAssetViewModel::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FInteractionAssetViewModel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает TEXT("FInteractionAssetViewModel")
```

<a id="sym-85425"></a>

## UE::PoseSearch::FInteractionAssetViewModel::Initialize

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 58 · prototype

```
void UE::PoseSearch::FInteractionAssetViewModel::Initialize(UPoseSearchInteractionAsset * InteractionAsset,const TSharedRef<FInteractionAssetPreviewScene> & PreviewScene)
```

[Разбор связанной реализации](symbols-0086.md#sym-85035)

<a id="sym-85426"></a>

## UE::PoseSearch::FInteractionAssetViewModel::PreviewBackwardEnd

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 59 · prototype

```
void UE::PoseSearch::FInteractionAssetViewModel::PreviewBackwardEnd()
```

[Разбор связанной реализации](symbols-0086.md#sym-85036)

<a id="sym-85427"></a>

## UE::PoseSearch::FInteractionAssetViewModel::PreviewBackwardStep

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 60 · prototype

```
void UE::PoseSearch::FInteractionAssetViewModel::PreviewBackwardStep()
```

[Разбор связанной реализации](symbols-0086.md#sym-85037)

<a id="sym-85428"></a>

## UE::PoseSearch::FInteractionAssetViewModel::PreviewBackward

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 61 · prototype

```
void UE::PoseSearch::FInteractionAssetViewModel::PreviewBackward()
```

[Разбор связанной реализации](symbols-0086.md#sym-85038)

<a id="sym-85429"></a>

## UE::PoseSearch::FInteractionAssetViewModel::PreviewPause

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 62 · prototype

```
void UE::PoseSearch::FInteractionAssetViewModel::PreviewPause()
```

[Разбор связанной реализации](symbols-0086.md#sym-85039)

<a id="sym-85430"></a>

## UE::PoseSearch::FInteractionAssetViewModel::PreviewForward

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 63 · prototype

```
void UE::PoseSearch::FInteractionAssetViewModel::PreviewForward()
```

[Разбор связанной реализации](symbols-0086.md#sym-85040)

<a id="sym-85431"></a>

## UE::PoseSearch::FInteractionAssetViewModel::PreviewForwardStep

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 64 · prototype

```
void UE::PoseSearch::FInteractionAssetViewModel::PreviewForwardStep()
```

[Разбор связанной реализации](symbols-0086.md#sym-85041)

<a id="sym-85432"></a>

## UE::PoseSearch::FInteractionAssetViewModel::PreviewForwardEnd

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 65 · prototype

```
void UE::PoseSearch::FInteractionAssetViewModel::PreviewForwardEnd()
```

[Разбор связанной реализации](symbols-0086.md#sym-85042)

<a id="sym-85433"></a>

## UE::PoseSearch::FInteractionAssetViewModel::GetInteractionAsset

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 66 · function

```
const UPoseSearchInteractionAsset * UE::PoseSearch::FInteractionAssetViewModel::GetInteractionAsset() const
```

Возвращает результат InteractionAssetPtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–66

```
66 Возвращает InteractionAssetPtr.Get()
```

<a id="sym-85434"></a>

## UE::PoseSearch::FInteractionAssetViewModel::Tick

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 67 · prototype

```
void UE::PoseSearch::FInteractionAssetViewModel::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0086.md#sym-85044)

<a id="sym-85435"></a>

## UE::PoseSearch::FInteractionAssetViewModel::GetPreviewActors

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 68 · function

```
TConstArrayView<FInteractionAssetPreviewActor> UE::PoseSearch::FInteractionAssetViewModel::GetPreviewActors() const
```

AST · строки 68–68

```
68 Возвращает PreviewActors
```

<a id="sym-85436"></a>

## UE::PoseSearch::FInteractionAssetViewModel::GetPreviewPlayRange

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 69 · prototype

```
TRange<double> UE::PoseSearch::FInteractionAssetViewModel::GetPreviewPlayRange() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85045)

<a id="sym-85437"></a>

## UE::PoseSearch::FInteractionAssetViewModel::SetPlayTime

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 70 · prototype

```
void UE::PoseSearch::FInteractionAssetViewModel::SetPlayTime(float NewPlayTime,bool bInTickPlayTime)
```

[Разбор связанной реализации](symbols-0086.md#sym-85046)

<a id="sym-85438"></a>

## UE::PoseSearch::FInteractionAssetViewModel::GetPlayTime

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 71 · function

```
float UE::PoseSearch::FInteractionAssetViewModel::GetPlayTime() const
```

AST · строки 71–71

```
71 Возвращает PlayTime
```

<a id="sym-85439"></a>

## UE::PoseSearch::FInteractionAssetViewModel::SetPreviewProperties

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 72 · prototype

```
void UE::PoseSearch::FInteractionAssetViewModel::SetPreviewProperties(float AnimAssetTime,const FVector & AnimAssetBlendParameters,bool bAnimAssetPlaying)
```

[Разбор связанной реализации](symbols-0086.md#sym-85047)

<a id="sym-85440"></a>

## UE::PoseSearch::FInteractionAssetViewModel::GetWorld

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 75 · prototype

```
UWorld * UE::PoseSearch::FInteractionAssetViewModel::GetWorld()
```

[Разбор связанной реализации](symbols-0086.md#sym-85043)

<a id="sym-85441"></a>

## UE::PoseSearch::FInteractionAssetEdMode::Tick

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 95 · prototype

```
void UE::PoseSearch::FInteractionAssetEdMode::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

[Разбор связанной реализации](symbols-0086.md#sym-85048)

<a id="sym-85442"></a>

## UE::PoseSearch::FInteractionAssetEdMode::Render

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 96 · prototype

```
void UE::PoseSearch::FInteractionAssetEdMode::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0086.md#sym-85049)

<a id="sym-85443"></a>

## UE::PoseSearch::FInteractionAssetEdMode::AllowWidgetMove

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 97 · prototype

```
bool UE::PoseSearch::FInteractionAssetEdMode::AllowWidgetMove()
```

[Разбор связанной реализации](symbols-0086.md#sym-85050)

<a id="sym-85444"></a>

## UE::PoseSearch::FInteractionAssetEdMode::ShouldDrawWidget

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 98 · prototype

```
bool UE::PoseSearch::FInteractionAssetEdMode::ShouldDrawWidget() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85051)

<a id="sym-85445"></a>

## UE::PoseSearch::FInteractionAssetEdMode::GetCustomInputCoordinateSystem

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 99 · prototype

```
bool UE::PoseSearch::FInteractionAssetEdMode::GetCustomInputCoordinateSystem(FMatrix & InMatrix,void * InData)
```

[Разбор связанной реализации](symbols-0086.md#sym-85052)

<a id="sym-85446"></a>

## UE::PoseSearch::FInteractionAssetEdMode::RequiresLegacyViewportInteractions

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 100 · function

```
bool UE::PoseSearch::FInteractionAssetEdMode::RequiresLegacyViewportInteractions() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 100–100

```
100 Возвращает false
```

<a id="sym-85447"></a>

## UE::PoseSearch::FInteractionAssetViewportClient::FInteractionAssetViewportClient

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 110 · prototype

```
UE::PoseSearch::FInteractionAssetViewportClient::FInteractionAssetViewportClient(const TSharedRef<FInteractionAssetPreviewScene> & InPreviewScene,const TSharedRef<SInteractionAssetViewport> & InViewport,const TSharedRef<FInteractionAssetEditor> & InAssetEditor)
```

[Разбор связанной реализации](symbols-0086.md#sym-85053)

<a id="sym-85448"></a>

## UE::PoseSearch::FInteractionAssetViewportClient::Draw

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 111 · prototype

```
void UE::PoseSearch::FInteractionAssetViewportClient::Draw(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0086.md#sym-85056)

<a id="sym-85449"></a>

## UE::PoseSearch::FInteractionAssetViewportClient::TrackingStarted

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 112 · prototype

```
void UE::PoseSearch::FInteractionAssetViewportClient::TrackingStarted(const struct FInputEventState & InInputState,bool bIsDragging,bool bNudge)
```

[Разбор связанной реализации](symbols-0086.md#sym-85054)

<a id="sym-85450"></a>

## UE::PoseSearch::FInteractionAssetViewportClient::TrackingStopped

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 113 · prototype

```
void UE::PoseSearch::FInteractionAssetViewportClient::TrackingStopped()
```

[Разбор связанной реализации](symbols-0086.md#sym-85055)

<a id="sym-85451"></a>

## UE::PoseSearch::FInteractionAssetViewportClient::GetPreviewScene

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 116 · function

```
TSharedRef<FInteractionAssetPreviewScene> UE::PoseSearch::FInteractionAssetViewportClient::GetPreviewScene() const
```

AST · строки 116–116

```
116 Возвращает PreviewScenePtr.Pin().ToSharedRef()
```

<a id="sym-85452"></a>

## UE::PoseSearch::FInteractionAssetViewportClient::GetAssetEditor

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 117 · function

```
TSharedRef<FInteractionAssetEditor> UE::PoseSearch::FInteractionAssetViewportClient::GetAssetEditor() const
```

AST · строки 117–117

```
117 Возвращает AssetEditorPtr.Pin().ToSharedRef()
```

<a id="sym-85453"></a>

## UE::PoseSearch::FInteractionAssetPreviewScene::FInteractionAssetPreviewScene

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 130 · prototype

```
UE::PoseSearch::FInteractionAssetPreviewScene::FInteractionAssetPreviewScene(ConstructionValues CVs,const TSharedRef<FInteractionAssetEditor> & Editor)
```

[Разбор связанной реализации](symbols-0086.md#sym-85057)

<a id="sym-85454"></a>

## UE::PoseSearch::FInteractionAssetPreviewScene::Tick

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 131 · prototype

```
void UE::PoseSearch::FInteractionAssetPreviewScene::Tick(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0086.md#sym-85058)

<a id="sym-85455"></a>

## UE::PoseSearch::FInteractionAssetPreviewScene::GetEditor

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 132 · function

```
TSharedRef<FInteractionAssetEditor> UE::PoseSearch::FInteractionAssetPreviewScene::GetEditor() const
```

AST · строки 132–132

```
132 Возвращает EditorPtr.Pin().ToSharedRef()
```

<a id="sym-85456"></a>

## UE::PoseSearch::FInteractionAssetPreviewRequiredArgs::FInteractionAssetPreviewRequiredArgs

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 142 · function

```
UE::PoseSearch::FInteractionAssetPreviewRequiredArgs::FInteractionAssetPreviewRequiredArgs(const TSharedRef<FInteractionAssetEditor> & InAssetEditor,const TSharedRef<FInteractionAssetPreviewScene> & InPreviewScene)
```

AST · строки 142–146

```
143 Инициализирует — : AssetEditor(InAssetEditor) , PreviewScene(InPreviewScene)
145 Пустое тело функции.
```

<a id="sym-85457"></a>

## UE::PoseSearch::SInteractionAssetViewport::SLATE_BEGIN_ARGS

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 156 · function

```
UE::PoseSearch::SInteractionAssetViewport::SLATE_BEGIN_ARGS(SInteractionAssetViewport)
```

AST · строки 156–156

```
156 Пустое тело функции.
```

<a id="sym-85458"></a>

## UE::PoseSearch::SInteractionAssetViewport::SLATE_END_ARGS

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 157 · prototype

```
UE::PoseSearch::SInteractionAssetViewport::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-85459"></a>

## UE::PoseSearch::SInteractionAssetViewport::Construct

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 159 · prototype

```
void UE::PoseSearch::SInteractionAssetViewport::Construct(const FArguments & InArgs,const FInteractionAssetPreviewRequiredArgs & InRequiredArgs)
```

[Разбор связанной реализации](symbols-0086.md#sym-85059)

<a id="sym-85460"></a>

## UE::PoseSearch::SInteractionAssetViewport::GetViewportWidget

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 160 · prototype

```
TSharedRef<class SEditorViewport> UE::PoseSearch::SInteractionAssetViewport::GetViewportWidget()
```

[Разбор связанной реализации](symbols-0086.md#sym-85063)

<a id="sym-85461"></a>

## UE::PoseSearch::SInteractionAssetViewport::GetExtenders

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 161 · prototype

```
TSharedPtr<FExtender> UE::PoseSearch::SInteractionAssetViewport::GetExtenders() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85064)

<a id="sym-85462"></a>

## UE::PoseSearch::SInteractionAssetViewport::OnFloatingButtonClicked

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 162 · prototype

```
void UE::PoseSearch::SInteractionAssetViewport::OnFloatingButtonClicked()
```

[Разбор связанной реализации](symbols-0086.md#sym-85065)

<a id="sym-85463"></a>

## UE::PoseSearch::SInteractionAssetViewport::BindCommands

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 165 · prototype

```
void UE::PoseSearch::SInteractionAssetViewport::BindCommands()
```

[Разбор связанной реализации](symbols-0086.md#sym-85060)

<a id="sym-85464"></a>

## UE::PoseSearch::SInteractionAssetViewport::MakeEditorViewportClient

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 166 · prototype

```
TSharedRef<FEditorViewportClient> UE::PoseSearch::SInteractionAssetViewport::MakeEditorViewportClient()
```

[Разбор связанной реализации](symbols-0086.md#sym-85061)

<a id="sym-85465"></a>

## UE::PoseSearch::SInteractionAssetViewport::BuildViewportToolbar

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 167 · prototype

```
TSharedPtr<SWidget> UE::PoseSearch::SInteractionAssetViewport::BuildViewportToolbar()
```

[Разбор связанной реализации](symbols-0086.md#sym-85062)

<a id="sym-85466"></a>

## UE::PoseSearch::SInteractionAssetPreview::DECLARE_DELEGATE_TwoParams

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 183 · function

```
UE::PoseSearch::SInteractionAssetPreview::DECLARE_DELEGATE_TwoParams(FOnScrubPositionChanged,double,bool)
```

Границы Ctags · строки 183–186

```
186 Пустое тело функции.
```

<a id="sym-85467"></a>

## UE::PoseSearch::SInteractionAssetPreview::SLATE_ATTRIBUTE

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 187 · prototype

```
UE::PoseSearch::SInteractionAssetPreview::SLATE_ATTRIBUTE(FLinearColor,SliderColor)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-85468"></a>

## UE::PoseSearch::SInteractionAssetPreview::SLATE_ATTRIBUTE

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 188 · prototype

```
UE::PoseSearch::SInteractionAssetPreview::SLATE_ATTRIBUTE(double,SliderScrubTime)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-85469"></a>

## UE::PoseSearch::SInteractionAssetPreview::SLATE_ATTRIBUTE

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 189 · prototype

```
UE::PoseSearch::SInteractionAssetPreview::SLATE_ATTRIBUTE(TRange<double>,SliderViewRange)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-85470"></a>

## UE::PoseSearch::SInteractionAssetPreview::SLATE_EVENT

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 190 · prototype

```
UE::PoseSearch::SInteractionAssetPreview::SLATE_EVENT(FOnScrubPositionChanged,OnSliderScrubPositionChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-85471"></a>

## UE::PoseSearch::SInteractionAssetPreview::SLATE_EVENT

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 191 · prototype

```
UE::PoseSearch::SInteractionAssetPreview::SLATE_EVENT(FOnButtonClickedEvent,OnBackwardEnd)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-85472"></a>

## UE::PoseSearch::SInteractionAssetPreview::SLATE_EVENT

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 192 · prototype

```
UE::PoseSearch::SInteractionAssetPreview::SLATE_EVENT(FOnButtonClickedEvent,OnBackwardStep)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-85473"></a>

## UE::PoseSearch::SInteractionAssetPreview::SLATE_EVENT

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 193 · prototype

```
UE::PoseSearch::SInteractionAssetPreview::SLATE_EVENT(FOnButtonClickedEvent,OnBackward)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-85474"></a>

## UE::PoseSearch::SInteractionAssetPreview::SLATE_EVENT

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 194 · prototype

```
UE::PoseSearch::SInteractionAssetPreview::SLATE_EVENT(FOnButtonClickedEvent,OnPause)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-85475"></a>

## UE::PoseSearch::SInteractionAssetPreview::SLATE_EVENT

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 195 · prototype

```
UE::PoseSearch::SInteractionAssetPreview::SLATE_EVENT(FOnButtonClickedEvent,OnForward)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-85476"></a>

## UE::PoseSearch::SInteractionAssetPreview::SLATE_EVENT

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 196 · prototype

```
UE::PoseSearch::SInteractionAssetPreview::SLATE_EVENT(FOnButtonClickedEvent,OnForwardStep)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-85477"></a>

## UE::PoseSearch::SInteractionAssetPreview::SLATE_EVENT

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 197 · prototype

```
UE::PoseSearch::SInteractionAssetPreview::SLATE_EVENT(FOnButtonClickedEvent,OnForwardEnd)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-85478"></a>

## UE::PoseSearch::SInteractionAssetPreview::SLATE_END_ARGS

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 198 · prototype

```
UE::PoseSearch::SInteractionAssetPreview::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-85479"></a>

## UE::PoseSearch::SInteractionAssetPreview::Construct

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 200 · prototype

```
void UE::PoseSearch::SInteractionAssetPreview::Construct(const FArguments & InArgs,const FInteractionAssetPreviewRequiredArgs & InRequiredArgs)
```

[Разбор связанной реализации](symbols-0086.md#sym-85066)

<a id="sym-85480"></a>

## UE::PoseSearch::FInteractionAssetEditor::InitAssetEditor

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 220 · prototype

```
void UE::PoseSearch::FInteractionAssetEditor::InitAssetEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UPoseSearchInteractionAsset * InteractionAsset)
```

[Разбор связанной реализации](symbols-0086.md#sym-85074)

<a id="sym-85481"></a>

## UE::PoseSearch::FInteractionAssetEditor::RegisterTabSpawners

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 222 · prototype

```
void UE::PoseSearch::FInteractionAssetEditor::RegisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0086.md#sym-85078)

<a id="sym-85482"></a>

## UE::PoseSearch::FInteractionAssetEditor::UnregisterTabSpawners

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 223 · prototype

```
void UE::PoseSearch::FInteractionAssetEditor::UnregisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0086.md#sym-85079)

<a id="sym-85483"></a>

## UE::PoseSearch::FInteractionAssetEditor::GetToolkitFName

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 224 · prototype

```
FName UE::PoseSearch::FInteractionAssetEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85080)

<a id="sym-85484"></a>

## UE::PoseSearch::FInteractionAssetEditor::GetBaseToolkitName

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 225 · prototype

```
FText UE::PoseSearch::FInteractionAssetEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85081)

<a id="sym-85485"></a>

## UE::PoseSearch::FInteractionAssetEditor::GetToolkitName

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 226 · prototype

```
FText UE::PoseSearch::FInteractionAssetEditor::GetToolkitName() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85082)

<a id="sym-85486"></a>

## UE::PoseSearch::FInteractionAssetEditor::GetWorldCentricTabColorScale

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 227 · prototype

```
FLinearColor UE::PoseSearch::FInteractionAssetEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85083)

<a id="sym-85487"></a>

## UE::PoseSearch::FInteractionAssetEditor::GetWorldCentricTabPrefix

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 228 · prototype

```
FString UE::PoseSearch::FInteractionAssetEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85084)

<a id="sym-85488"></a>

## UE::PoseSearch::FInteractionAssetEditor::SetPreviewProperties

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 229 · prototype

```
void UE::PoseSearch::FInteractionAssetEditor::SetPreviewProperties(float AnimAssetTime,const FVector & AnimAssetBlendParameters,bool bAnimAssetPlaying)
```

[Разбор связанной реализации](symbols-0086.md#sym-85085)

<a id="sym-85489"></a>

## UE::PoseSearch::FInteractionAssetEditor::GetInteractionAsset

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 231 · function

```
const UPoseSearchInteractionAsset * UE::PoseSearch::FInteractionAssetEditor::GetInteractionAsset() const
```

AST · строки 231–231

```
231 Возвращает ViewModel.IsValid() ? ViewModel->GetInteractionAsset() : nullptr
```

<a id="sym-85490"></a>

## UE::PoseSearch::FInteractionAssetEditor::GetViewModel

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 232 · function

```
FInteractionAssetViewModel * UE::PoseSearch::FInteractionAssetEditor::GetViewModel() const
```

Возвращает результат ViewModel.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–232

```
232 Возвращает ViewModel.Get()
```

<a id="sym-85491"></a>

## UE::PoseSearch::FInteractionAssetEditor::PreviewBackwardEnd

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 233 · function

```
void UE::PoseSearch::FInteractionAssetEditor::PreviewBackwardEnd()
```

Передаёт управление ViewModel->PreviewBackwardEnd без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 233–233

```
233 Вызывает ViewModel->PreviewBackwardEnd()
```

<a id="sym-85492"></a>

## UE::PoseSearch::FInteractionAssetEditor::PreviewBackwardStep

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 234 · function

```
void UE::PoseSearch::FInteractionAssetEditor::PreviewBackwardStep()
```

Передаёт управление ViewModel->PreviewBackwardStep без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 234–234

```
234 Вызывает ViewModel->PreviewBackwardStep()
```

<a id="sym-85493"></a>

## UE::PoseSearch::FInteractionAssetEditor::PreviewBackward

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 235 · function

```
void UE::PoseSearch::FInteractionAssetEditor::PreviewBackward()
```

Передаёт управление ViewModel->PreviewBackward без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 235–235

```
235 Вызывает ViewModel->PreviewBackward()
```

<a id="sym-85494"></a>

## UE::PoseSearch::FInteractionAssetEditor::PreviewPause

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 236 · function

```
void UE::PoseSearch::FInteractionAssetEditor::PreviewPause()
```

Передаёт управление ViewModel->PreviewPause без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 236–236

```
236 Вызывает ViewModel->PreviewPause()
```

<a id="sym-85495"></a>

## UE::PoseSearch::FInteractionAssetEditor::PreviewForward

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 237 · function

```
void UE::PoseSearch::FInteractionAssetEditor::PreviewForward()
```

Передаёт управление ViewModel->PreviewForward без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 237–237

```
237 Вызывает ViewModel->PreviewForward()
```

<a id="sym-85496"></a>

## UE::PoseSearch::FInteractionAssetEditor::PreviewForwardStep

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 238 · function

```
void UE::PoseSearch::FInteractionAssetEditor::PreviewForwardStep()
```

Передаёт управление ViewModel->PreviewForwardStep без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 238–238

```
238 Вызывает ViewModel->PreviewForwardStep()
```

<a id="sym-85497"></a>

## UE::PoseSearch::FInteractionAssetEditor::PreviewForwardEnd

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 239 · function

```
void UE::PoseSearch::FInteractionAssetEditor::PreviewForwardEnd()
```

Передаёт управление ViewModel->PreviewForwardEnd без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 239–239

```
239 Вызывает ViewModel->PreviewForwardEnd()
```

<a id="sym-85498"></a>

## UE::PoseSearch::FInteractionAssetEditor::SpawnTab_Viewport

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 242 · prototype

```
TSharedRef<SDockTab> UE::PoseSearch::FInteractionAssetEditor::SpawnTab_Viewport(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0086.md#sym-85086)

<a id="sym-85499"></a>

## UE::PoseSearch::FInteractionAssetEditor::SpawnTab_AssetDetails

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetEditor.h, строка 243 · prototype

```
TSharedRef<SDockTab> UE::PoseSearch::FInteractionAssetEditor::SpawnTab_AssetDetails(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0086.md#sym-85087)

<a id="sym-85500"></a>

## UPoseSearchInteractionAssetFactory::FactoryCreateNew

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetFactory.h, строка 16 · prototype

```
UObject * UPoseSearchInteractionAssetFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0086.md#sym-85089)

Комментарий исходника

```
UFactory interface
```

<a id="sym-85501"></a>

## UPoseSearchInteractionAssetFactory::GetDefaultNewAssetName

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchInteractionAssetFactory.h, строка 17 · prototype

```
FString UPoseSearchInteractionAssetFactory::GetDefaultNewAssetName() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85090)

<a id="sym-85502"></a>

## UPoseSearchNormalizationSetFactory::FactoryCreateNew

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchNormalizationSetFactory.h, строка 18 · prototype

```
UE_API UObject * UPoseSearchNormalizationSetFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0086.md#sym-85096)

Комментарий исходника

```
UFactory interface
```

<a id="sym-85503"></a>

## UPoseSearchNormalizationSetFactory::GetDefaultNewAssetName

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchNormalizationSetFactory.h, строка 19 · prototype

```
UE_API FString UPoseSearchNormalizationSetFactory::GetDefaultNewAssetName() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85097)

<a id="sym-85504"></a>

## UPoseSearchSchemaFactory::ConfigureProperties

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchSchemaFactory.h, строка 26 · prototype

```
UE_API bool UPoseSearchSchemaFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0086.md#sym-85100)

Комментарий исходника

```
UFactory interface
```

<a id="sym-85505"></a>

## UPoseSearchSchemaFactory::FactoryCreateNew

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchSchemaFactory.h, строка 27 · prototype

```
UE_API UObject * UPoseSearchSchemaFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0086.md#sym-85101)

<a id="sym-85506"></a>

## UPoseSearchSchemaFactory::GetDefaultNewAssetName

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchSchemaFactory.h, строка 28 · prototype

```
UE_API FString UPoseSearchSchemaFactory::GetDefaultNewAssetName() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85102)

<a id="sym-85507"></a>

## UPoseSearchSchemaFactory::OnTargetSkeletonSelected

Plugins/Animation/PoseSearch/Source/Editor/Public/PoseSearchSchemaFactory.h, строка 31 · prototype

```
UE_API void UPoseSearchSchemaFactory::OnTargetSkeletonSelected(const FAssetData & SelectedAsset)
```

[Разбор связанной реализации](symbols-0086.md#sym-85099)

<a id="sym-85508"></a>

## UE::PoseSearch::FDatabasePreviewRequiredArgs::FDatabasePreviewRequiredArgs

Plugins/Animation/PoseSearch/Source/Editor/Public/SPoseSearchDatabaseViewport.h, строка 19 · function

```
UE::PoseSearch::FDatabasePreviewRequiredArgs::FDatabasePreviewRequiredArgs(const TSharedRef<FDatabaseEditor> & InAssetEditor,const TSharedRef<FDatabasePreviewScene> & InPreviewScene)
```

AST · строки 19–25

```
22 Инициализирует — : AssetEditor(InAssetEditor) , PreviewScene(InPreviewScene)
24 Пустое тело функции.
```

<a id="sym-85509"></a>

## UE::PoseSearch::SDatabaseViewport::SLATE_BEGIN_ARGS

Plugins/Animation/PoseSearch/Source/Editor/Public/SPoseSearchDatabaseViewport.h, строка 35 · function

```
UE::PoseSearch::SDatabaseViewport::SLATE_BEGIN_ARGS(SDatabaseViewport)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-85510"></a>

## UE::PoseSearch::SDatabaseViewport::SLATE_END_ARGS

Plugins/Animation/PoseSearch/Source/Editor/Public/SPoseSearchDatabaseViewport.h, строка 36 · prototype

```
UE::PoseSearch::SDatabaseViewport::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-85511"></a>

## UE::PoseSearch::SDatabaseViewport::Construct

Plugins/Animation/PoseSearch/Source/Editor/Public/SPoseSearchDatabaseViewport.h, строка 38 · prototype

```
void UE::PoseSearch::SDatabaseViewport::Construct(const FArguments & InArgs,const FDatabasePreviewRequiredArgs & InRequiredArgs)
```

[Разбор связанной реализации](symbols-0086.md#sym-85103)

<a id="sym-85512"></a>

## UE::PoseSearch::SDatabaseViewport::~SDatabaseViewport

Plugins/Animation/PoseSearch/Source/Editor/Public/SPoseSearchDatabaseViewport.h, строка 39 · prototype

```
UE::PoseSearch::SDatabaseViewport::~SDatabaseViewport()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-85513"></a>

## UE::PoseSearch::SDatabaseViewport::GetViewportWidget

Plugins/Animation/PoseSearch/Source/Editor/Public/SPoseSearchDatabaseViewport.h, строка 42 · prototype

```
TSharedRef<class SEditorViewport> UE::PoseSearch::SDatabaseViewport::GetViewportWidget()
```

[Разбор связанной реализации](symbols-0086.md#sym-85117)

Комментарий исходника

```
~ICommonEditorViewportToolbarInfoProvider interface
```

<a id="sym-85514"></a>

## UE::PoseSearch::SDatabaseViewport::GetExtenders

Plugins/Animation/PoseSearch/Source/Editor/Public/SPoseSearchDatabaseViewport.h, строка 43 · prototype

```
TSharedPtr<FExtender> UE::PoseSearch::SDatabaseViewport::GetExtenders() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85118)

<a id="sym-85515"></a>

## UE::PoseSearch::SDatabaseViewport::OnFloatingButtonClicked

Plugins/Animation/PoseSearch/Source/Editor/Public/SPoseSearchDatabaseViewport.h, строка 44 · prototype

```
void UE::PoseSearch::SDatabaseViewport::OnFloatingButtonClicked()
```

[Разбор связанной реализации](symbols-0086.md#sym-85119)

<a id="sym-85516"></a>

## UE::PoseSearch::SDatabaseViewport::BindCommands

Plugins/Animation/PoseSearch/Source/Editor/Public/SPoseSearchDatabaseViewport.h, строка 50 · prototype

```
void UE::PoseSearch::SDatabaseViewport::BindCommands()
```

[Разбор связанной реализации](symbols-0086.md#sym-85114)

Комментарий исходника

```
~SEditorViewport interface
```

<a id="sym-85517"></a>

## UE::PoseSearch::SDatabaseViewport::MakeEditorViewportClient

Plugins/Animation/PoseSearch/Source/Editor/Public/SPoseSearchDatabaseViewport.h, строка 51 · prototype

```
TSharedRef<FEditorViewportClient> UE::PoseSearch::SDatabaseViewport::MakeEditorViewportClient()
```

[Разбор связанной реализации](symbols-0086.md#sym-85115)

<a id="sym-85518"></a>

## UE::PoseSearch::SDatabaseViewport::BuildViewportToolbar

Plugins/Animation/PoseSearch/Source/Editor/Public/SPoseSearchDatabaseViewport.h, строка 52 · prototype

```
TSharedPtr<SWidget> UE::PoseSearch::SDatabaseViewport::BuildViewportToolbar()
```

[Разбор связанной реализации](symbols-0086.md#sym-85116)

<a id="sym-85519"></a>

## UE::PoseSearch::SDatabaseViewport::OnToggleDisplayRootMotionSpeed

Plugins/Animation/PoseSearch/Source/Editor/Public/SPoseSearchDatabaseViewport.h, строка 55 · prototype

```
void UE::PoseSearch::SDatabaseViewport::OnToggleDisplayRootMotionSpeed()
```

[Разбор связанной реализации](symbols-0086.md#sym-85104)

<a id="sym-85520"></a>

## UE::PoseSearch::SDatabaseViewport::IsDisplayRootMotionSpeedChecked

Plugins/Animation/PoseSearch/Source/Editor/Public/SPoseSearchDatabaseViewport.h, строка 56 · prototype

```
bool UE::PoseSearch::SDatabaseViewport::IsDisplayRootMotionSpeedChecked() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85105)

<a id="sym-85521"></a>

## UE::PoseSearch::SDatabaseViewport::OnToggleQuantizeAnimationToPoseData

Plugins/Animation/PoseSearch/Source/Editor/Public/SPoseSearchDatabaseViewport.h, строка 57 · prototype

```
void UE::PoseSearch::SDatabaseViewport::OnToggleQuantizeAnimationToPoseData()
```

[Разбор связанной реализации](symbols-0086.md#sym-85106)

<a id="sym-85522"></a>

## UE::PoseSearch::SDatabaseViewport::IsQuantizeAnimationToPoseDataChecked

Plugins/Animation/PoseSearch/Source/Editor/Public/SPoseSearchDatabaseViewport.h, строка 58 · prototype

```
bool UE::PoseSearch::SDatabaseViewport::IsQuantizeAnimationToPoseDataChecked() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85107)

<a id="sym-85523"></a>

## UE::PoseSearch::SDatabaseViewport::OnToggleShowBones

Plugins/Animation/PoseSearch/Source/Editor/Public/SPoseSearchDatabaseViewport.h, строка 59 · prototype

```
void UE::PoseSearch::SDatabaseViewport::OnToggleShowBones()
```

[Разбор связанной реализации](symbols-0086.md#sym-85108)

<a id="sym-85524"></a>

## UE::PoseSearch::SDatabaseViewport::IsShowBonesChecked

Plugins/Animation/PoseSearch/Source/Editor/Public/SPoseSearchDatabaseViewport.h, строка 60 · prototype

```
bool UE::PoseSearch::SDatabaseViewport::IsShowBonesChecked() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85109)

<a id="sym-85525"></a>

## UE::PoseSearch::SDatabaseViewport::OnToggleDisplayBlockTransition

Plugins/Animation/PoseSearch/Source/Editor/Public/SPoseSearchDatabaseViewport.h, строка 61 · prototype

```
void UE::PoseSearch::SDatabaseViewport::OnToggleDisplayBlockTransition()
```

[Разбор связанной реализации](symbols-0086.md#sym-85110)

<a id="sym-85526"></a>

## UE::PoseSearch::SDatabaseViewport::IsDisplayBlockTransitionChecked

Plugins/Animation/PoseSearch/Source/Editor/Public/SPoseSearchDatabaseViewport.h, строка 62 · prototype

```
bool UE::PoseSearch::SDatabaseViewport::IsDisplayBlockTransitionChecked() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85111)

<a id="sym-85527"></a>

## UE::PoseSearch::SDatabaseViewport::OnToggleDisplayEventData

Plugins/Animation/PoseSearch/Source/Editor/Public/SPoseSearchDatabaseViewport.h, строка 64 · prototype

```
void UE::PoseSearch::SDatabaseViewport::OnToggleDisplayEventData()
```

[Разбор связанной реализации](symbols-0086.md#sym-85112)

Комментарий исходника

```
Experimental, this feature might be removed without warning, not for production use
```

<a id="sym-85528"></a>

## UE::PoseSearch::SDatabaseViewport::IsDisplayEventDataChecked

Plugins/Animation/PoseSearch/Source/Editor/Public/SPoseSearchDatabaseViewport.h, строка 66 · prototype

```
bool UE::PoseSearch::SDatabaseViewport::IsDisplayEventDataChecked() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85113)

Комментарий исходника

```
Experimental, this feature might be removed without warning, not for production use
```

<a id="sym-85529"></a>

## UE::PoseSearch::SDatabasePreview::DECLARE_DELEGATE_TwoParams

Plugins/Animation/PoseSearch/Source/Editor/Public/SPoseSearchDatabaseViewport.h, строка 84 · function

```
UE::PoseSearch::SDatabasePreview::DECLARE_DELEGATE_TwoParams(FOnScrubPositionChanged,double,bool)
```

Границы Ctags · строки 84–87

```
87 Пустое тело функции.
```

<a id="sym-85530"></a>

## UE::PoseSearch::SDatabasePreview::SLATE_ATTRIBUTE

Plugins/Animation/PoseSearch/Source/Editor/Public/SPoseSearchDatabaseViewport.h, строка 88 · prototype

```
UE::PoseSearch::SDatabasePreview::SLATE_ATTRIBUTE(FLinearColor,SliderColor)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-85531"></a>

## UE::PoseSearch::SDatabasePreview::SLATE_ATTRIBUTE

Plugins/Animation/PoseSearch/Source/Editor/Public/SPoseSearchDatabaseViewport.h, строка 89 · prototype

```
UE::PoseSearch::SDatabasePreview::SLATE_ATTRIBUTE(double,SliderScrubTime)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-85532"></a>

## UE::PoseSearch::SDatabasePreview::SLATE_ATTRIBUTE

Plugins/Animation/PoseSearch/Source/Editor/Public/SPoseSearchDatabaseViewport.h, строка 90 · prototype

```
UE::PoseSearch::SDatabasePreview::SLATE_ATTRIBUTE(TRange<double>,SliderViewRange)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-85533"></a>

## UE::PoseSearch::SDatabasePreview::SLATE_EVENT

Plugins/Animation/PoseSearch/Source/Editor/Public/SPoseSearchDatabaseViewport.h, строка 91 · prototype

```
UE::PoseSearch::SDatabasePreview::SLATE_EVENT(FOnScrubPositionChanged,OnSliderScrubPositionChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-85534"></a>

## UE::PoseSearch::SDatabasePreview::SLATE_EVENT

Plugins/Animation/PoseSearch/Source/Editor/Public/SPoseSearchDatabaseViewport.h, строка 92 · prototype

```
UE::PoseSearch::SDatabasePreview::SLATE_EVENT(FOnButtonClickedEvent,OnBackwardEnd)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-85535"></a>

## UE::PoseSearch::SDatabasePreview::SLATE_EVENT

Plugins/Animation/PoseSearch/Source/Editor/Public/SPoseSearchDatabaseViewport.h, строка 93 · prototype

```
UE::PoseSearch::SDatabasePreview::SLATE_EVENT(FOnButtonClickedEvent,OnBackwardStep)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-85536"></a>

## UE::PoseSearch::SDatabasePreview::SLATE_EVENT

Plugins/Animation/PoseSearch/Source/Editor/Public/SPoseSearchDatabaseViewport.h, строка 94 · prototype

```
UE::PoseSearch::SDatabasePreview::SLATE_EVENT(FOnButtonClickedEvent,OnBackward)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-85537"></a>

## UE::PoseSearch::SDatabasePreview::SLATE_EVENT

Plugins/Animation/PoseSearch/Source/Editor/Public/SPoseSearchDatabaseViewport.h, строка 95 · prototype

```
UE::PoseSearch::SDatabasePreview::SLATE_EVENT(FOnButtonClickedEvent,OnPause)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-85538"></a>

## UE::PoseSearch::SDatabasePreview::SLATE_EVENT

Plugins/Animation/PoseSearch/Source/Editor/Public/SPoseSearchDatabaseViewport.h, строка 96 · prototype

```
UE::PoseSearch::SDatabasePreview::SLATE_EVENT(FOnButtonClickedEvent,OnForward)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-85539"></a>

## UE::PoseSearch::SDatabasePreview::SLATE_EVENT

Plugins/Animation/PoseSearch/Source/Editor/Public/SPoseSearchDatabaseViewport.h, строка 97 · prototype

```
UE::PoseSearch::SDatabasePreview::SLATE_EVENT(FOnButtonClickedEvent,OnForwardStep)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-85540"></a>

## UE::PoseSearch::SDatabasePreview::SLATE_EVENT

Plugins/Animation/PoseSearch/Source/Editor/Public/SPoseSearchDatabaseViewport.h, строка 98 · prototype

```
UE::PoseSearch::SDatabasePreview::SLATE_EVENT(FOnButtonClickedEvent,OnForwardEnd)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-85541"></a>

## UE::PoseSearch::SDatabasePreview::SLATE_END_ARGS

Plugins/Animation/PoseSearch/Source/Editor/Public/SPoseSearchDatabaseViewport.h, строка 99 · prototype

```
UE::PoseSearch::SDatabasePreview::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-85542"></a>

## UE::PoseSearch::SDatabasePreview::Construct

Plugins/Animation/PoseSearch/Source/Editor/Public/SPoseSearchDatabaseViewport.h, строка 101 · prototype

```
void UE::PoseSearch::SDatabasePreview::Construct(const FArguments & InArgs,const FDatabasePreviewRequiredArgs & InRequiredArgs)
```

[Разбор связанной реализации](symbols-0086.md#sym-85120)

<a id="sym-85543"></a>

## UE::PoseSearch::SPoseSearchDatabaseViewportToolBar::SLATE_BEGIN_ARGS

Plugins/Animation/PoseSearch/Source/Editor/Public/SPoseSearchDatabaseViewportToolbar.h, строка 16 · function

```
UE::PoseSearch::SPoseSearchDatabaseViewportToolBar::SLATE_BEGIN_ARGS(SPoseSearchDatabaseViewportToolBar)
```

AST · строки 16–17

```
17 Пустое тело функции.
```

<a id="sym-85544"></a>

## UE::PoseSearch::SPoseSearchDatabaseViewportToolBar::SLATE_END_ARGS

Plugins/Animation/PoseSearch/Source/Editor/Public/SPoseSearchDatabaseViewportToolbar.h, строка 19 · prototype

```
UE::PoseSearch::SPoseSearchDatabaseViewportToolBar::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-85545"></a>

## UE::PoseSearch::SPoseSearchDatabaseViewportToolBar::GenerateShowMenu

Plugins/Animation/PoseSearch/Source/Editor/Public/SPoseSearchDatabaseViewportToolbar.h, строка 24 · prototype

```
TSharedRef<SWidget> UE::PoseSearch::SPoseSearchDatabaseViewportToolBar::GenerateShowMenu() const
```

[Разбор связанной реализации](symbols-0086.md#sym-85129)

Комментарий исходника

```
~SCommonEditorViewportToolbarBase interface
```

<a id="sym-85546"></a>

## FAnimNode_MotionMatching::Initialize_AnyThread

Plugins/Animation/PoseSearch/Source/Runtime/Private/AnimNode_MotionMatching.cpp, строка 68 · function

```
void FAnimNode_MotionMatching::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST · строки 68–76

```
70 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Initialize_AnyThread)
72 Вызывает GetEvaluateGraphExposedInputs().Execute(Context)
74 Вызывает FAnimNode_BlendStack_Standalone::Initialize_AnyThread(Context)
75 Вызывает MotionMatchingState.Reset()
```

<a id="sym-85547"></a>

## FAnimNode_MotionMatching::UpdateAssetPlayer

Plugins/Animation/PoseSearch/Source/Runtime/Private/AnimNode_MotionMatching.cpp, строка 78 · function

```
void FAnimNode_MotionMatching::UpdateAssetPlayer(const FAnimationUpdateContext & Context)
```

AST с фрагментами · строки 78–301

```
80 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(UpdateAssetPlayer)
82 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_PoseSearch_UpdateAssetPlayer)
84 Объявляет — using namespace UE::PoseSearch;
86 Вызывает check(Context.AnimInstanceProxy)
88 Вызывает GetEvaluateGraphExposedInputs().Execute(Context)
91 Если (bResetOnBecomingRelevant && UpdateCounter.HasEverBeenUpdated() && !UpdateCounter.WasSynchronizedCounter(Context.AnimInstanceProxy->GetUpdateCounter()))
94   Вызывает MotionMatchingState.Reset()
95   Вызывает FAnimNode_BlendStack_Standalone::Reset()
97 Иначе
97   Если (MotionMatchingState.SearchResult.SelectedDatabase == nullptr || MotionMatchingState.SearchResult.SelectedDatabase->Schema == nullptr)
100 Ветка препроцессора — #if WITH_EDITOR
101   Объявляет — else if (EAsyncBuildIndexResult::Success != FAsyncPoseSearchDatabasesManagement::RequestAsyncBuildIndex(MotionMatchingState.SearchResult.SelectedDatabase.Get(), ERequestAsyncBuildFlag::ContinueRequest))
104   Вызывает MotionMatchingState.Reset()
108 Вызывает UpdateCounter.SynchronizeWith(Context.AnimInstanceProxy->GetUpdateCounter())
111 Если (!bOverrideDatabaseInput)
113   Вызывает DatabasesToSearch.Reset()
114   Если (Database != nullptr)
116     Вызывает DatabasesToSearch.Add(Database)
120 Ветка препроцессора — #if ENABLE_ANIM_DEBUG
121   Если (GVarAnimNodeMotionMatchingDrawInfo)
123     Объявляет — FString DebugInfo = FString::Printf(TEXT("NextUpdateInterruptMode(%s)\n"), *UEnum::GetValueAsString(NextUpdateInterruptMode));
124     Обновляет DebugInfo операцией += с FString::Printf(TEXT("Current Database(%s)\n"), *GetNameSafe(MotionMatchingState.SearchResult.SelectedDatabase.Get()))
125     Обновляет DebugInfo операцией += с FString::Printf(TEXT("Current Asset(%s)\n"), *GetNameSafe(GetAnimAsset()))
126     Если (GVarAnimNodeMotionMatchingDrawInfoVerbose)
128       Обновляет DebugInfo операцией += с FString::Printf(TEXT("Databases to search:\n"))
129       Перебор — for (const UPoseSearchDatabase* DatabaseToSearch : DatabasesToSearch)
131         Обновляет DebugInfo операцией += с FString::Printf(TEXT("  %s\n"), *GetNameSafe(DatabaseToSearch))
133       Обновляет DebugInfo операцией += с FString::Printf(TEXT("Blend Stack:\n"))
134       Перебор — for (const FBlendStackAnimPlayer& AnimPlayer : AnimPlayers)
136         Обновляет DebugInfo операцией += с FString::Printf(TEXT("  %s [time:%.2f|playrate:%.2f]\n"), *GetNameSafe(AnimPlayer.GetAnimationAsset()), AnimPlayer.GetAccumulatedTime(), AnimPlayer.GetPlayRate())
139     Вызывает Context.AnimInstanceProxy->AnimDrawDebugInWorldMessage(DebugInfo, FVector::UpVector * GVarAnimNodeMotionMatchingDrawInfoHeight, FColor::Yellow, 1.f /*TextScale*/)
143 Объявляет — const IPoseHistory* PoseHistory = nullptr;
144 Если (const FPoseHistoryProvider* PoseHistoryProvider = Context.GetMessage<FPoseHistoryProvider>())
146   Записывает в PoseHistory значение PoseHistoryProvider->GetPoseHistoryPtr()
149 Если (!PoseHistory)
151   Вызывает UE_LOGF(LogPoseSearch, Error, "FAnimNode_MotionMatching::UpdateAssetPlayer, missing IPoseHistory")
153 Иначе
155   Объявляет — const UE::AnimationWarping::FRootOffsetProvider* RootOffsetProvider = Context.GetMessage<UE::AnimationWarping::FRootOffsetProvider>();
156   Записывает в MeshWithoutOffset значение Context.AnimInstanceProxy->GetComponentTransform()
157   Записывает в MeshWithOffset значение RootOffsetProvider ? RootOffsetProvider->GetRootTransform() : MeshWithoutOffset
159   Объявляет — const UObject* AnimContext = Context.AnimInstanceProxy->GetAnimInstanceObject();
160   Вызывает check(AnimContext)
162   Вызывает UPoseSearchInteractionLibrary::MotionMatchInteraction(MotionMatchingState.SearchResult, Availabilities, AnimContext, FName(), PoseHistory, bValidateResultAgainstAvailabilities, bKeepInteractionAlive, BlendTime, Context.GetDeltaTime())
166   Если (!MotionMatchingState.SearchResult.bIsInteraction)
171     Записывает в MotionMatchingState.SearchResult.SelectedAnim значение GetAnimAsset()
172     Записывает в MotionMatchingState.SearchResult.SelectedTime значение GetAccumulatedTime()
173     Записывает в MotionMatchingState.SearchResult.bIsMirrored значение GetMirror()
174     Записывает в MotionMatchingState.SearchResult.BlendParameters значение GetBlendParameters()
176     Объявляет — FFloatInterval PoseSearchPlayRate = PlayRate;
177     Ветка препроцессора — #if ENABLE_ANIM_DEBUG
178       Объявляет — bool bPoseSearchPlayRateEnabled = GVarAnimNodeMotionMatchingPlayRateEnabled == UE::Private::EPlayRateState::Enabled || GVarAnimNodeMotionMatchingPlayRateEnabled == UE::Private::EPlayRateState::PoseSearchOnly;
179       Записывает в PoseSearchPlayRate значение bPoseSearchPlayRateEnabled ? PoseSearchPlayRate : FFloatInterval(1.f, 1.f)
182     Объявляет — const float DeltaTime = Context.GetDeltaTime();
184     Объявляет — FSearchContext SearchContext(0.f, PoseJumpThresholdTime, EventToSearch.GetPlayRateOverriddenEvent(PoseSearchPlayRate));
185     Объявляет — FChooserEvaluationContext ChooserEvaluationContext(const_cast<UObject*>(AnimContext));
186     Вызывает SearchContext.AddRole(GetCommonDefaultRole(DatabasesToSearch), &ChooserEvaluationContext, PoseHistory)
189     Объявляет — bool bSearch = true;
190     Объявляет — FSearchResult SearchResult;
191     Если (!bShouldSearch || MotionMatchingState.ElapsedPoseSearchTime < SearchThrottleTime)
193       Вызывает SearchResult.InitFrom(MotionMatchingState.SearchResult)
194       Вызывает SearchContext.UpdateContinuingPoseSearchResult(SearchResult, SearchResult)
195       Объявляет — const bool bCanAdvance = SearchContext.GetContinuingPoseSearchResult().PoseIdx != INDEX_NONE;
196       Записывает в bSearch значение !bCanAdvance
199     Если (bSearch)
201       Записывает в MotionMatchingState.ElapsedPoseSearchTime значение 0.f
203       Объявляет — TArrayView<const UObject*> AssetsToSearch((const UObject**)FMemory_Alloca(DatabasesToSearch.Num() * sizeof(UObject*)), (int32)DatabasesToSearch.Num());
204       Цикл — for (int32 DatabaseToSearchIndex = 0; DatabaseToSearchIndex < DatabasesToSearch.Num(); ++DatabaseToSearchIndex)
206         Записывает в AssetsToSearch[DatabaseToSearchIndex] значение DatabasesToSearch[DatabaseToSearchIndex].Get()
209       Объявляет — FSearchResults_Single SearchResults;
210       Объявляет — FPoseSearchContinuingProperties ContinuingProperties;
211       Вызывает ContinuingProperties.InitFrom(MotionMatchingState.SearchResult, NextUpdateInterruptMode)
212       Вызывает UPoseSearchLibrary::MotionMatch(SearchContext, AssetsToSearch, ContinuingProperties, SearchResults)
213       Записывает в SearchResult значение SearchResults.GetBestResult()
215     Иначе
217       Обновляет MotionMatchingState.ElapsedPoseSearchTime операцией += с DeltaTime
220       Записывает в SearchResult.bIsContinuingPoseSearch значение true
222       Ветка препроцессора — #if UE_POSE_SEARCH_TRACE_ENABLED
224         Перебор — for (const TObjectPtr<const UPoseSearchDatabase>& DatabaseToSearch : DatabasesToSearch)
226           Вызывает SearchContext.Track(DatabaseToSearch.Get())
229         Вызывает SearchContext.Track(SearchResult.Database.Get())
233     Объявляет — const float WantedPlayRate = CalculateWantedPlayRate(SearchResult, SearchContext, PoseSearchPlayRate, PoseHistory ? PoseHistory->GetTrajectorySpeedMultiplier() : 1.f, EventToSearch);
234     Вызывает MotionMatchingState.SearchResult.InitFrom(SearchResult, WantedPlayRate)
236     Если (const FPoseIndicesHistory* PoseIndicesHistory = PoseHistory->GetPoseIndicesHistory())
239       Вызывает const_cast<FPoseIndicesHistory*>(PoseIndicesHistory)->Update(SearchResult, DeltaTime, PoseReselectHistory)
243   Объявляет — float DesiredPlayRate = MotionMatchingState.SearchResult.WantedPlayRate * PlayRateMultiplier;
244   Ветка препроцессора — #if ENABLE_ANIM_DEBUG
245     Записывает в DesiredPlayRate значение GVarAnimNodeMotionMatchingPlayRateEnabled == UE::Private::EPlayRateState::Enabled ? DesiredPlayRate : PlayRateMultiplier
248   Вызывает UE::Anim::FNodeFunctionCaller::CallFunction(GetOnUpdateMotionMatchingStateFunction(), Context, *this)
251   Объявляет — const bool bJumpToPose = MotionMatchingState.SearchResult.SelectedAnim && !MotionMatchingState.SearchResult.bIsContinuingPoseSearch;
252   Если (bJumpToPose)
254     Объявляет — const UPoseSearchDatabase* CurrentResultDatabase = MotionMatchingState.SearchResult.SelectedDatabase.Get();
255     Если (CurrentResultDatabase && CurrentResultDatabase->Schema)
257       Если (UAnimationAsset* AnimationAsset = MotionMatchingState.SearchResult.GetAnimationAssetForRole())
259         Объявляет — bool bAbortBlend = false;
260         Если (!AnimPlayers.IsEmpty() && GetBlendspaceParametersDeltaThreshold() > 0.f && AnimationAsset->IsA<UBlendSpace>())
262           Если (AnimPlayers[0].GetAnimationAsset() == AnimationAsset)
264             Объявляет — const FVector CurrentBlendParameters = AnimPlayers[0].GetBlendParameters();
265             Объявляет — const FVector DesiredBlendParameters = GetBlendspaceParameters();
266             Объявляет — const float Delta = (CurrentBlendParameters - DesiredBlendParameters).SizeSquared();
267             Если (Delta < FMath::Square(GetBlendspaceParametersDeltaThreshold()))
271               Записывает в bAbortBlend значение true
276         Если (!bAbortBlend)
278           Вызывает FAnimNode_BlendStack_Standalone::BlendTo(Context, AnimationAsset, MotionMatchingState.SearchResult.SelectedTime, MotionMatchingState.SearchResult.bLoop, MotionMatchingState.SearchResult.bIsMirrored, CurrentResultDatabase->Schema->GetMirrorDataTable(MotionMatchingState.SearchResult.Role), BlendTime, BlendProfile, BlendOption, bUseInertialBlend, NAME_None, MotionMatchingState.SearchResult.BlendParameters, DesiredPlayRate, 0, GetGroupName(), GetGroupRole(), GetGroupMethod(), GetOverridePositionWhenJoiningSyncGroupAsLeader())
284       Иначе
286         Вызывает checkNoEntry()
291   Объявляет — const bool bDidBlendToRequestAnInertialBlend = bJumpToPose && bUseInertialBlend;
292   Объявляет — UE::Anim::TOptionalScopedGraphMessage<UE::Anim::FAnimInertializationSyncScope> InertializationSync(bDidBlendToRequestAnInertialBlend, Context);
294   Вызывает FAnimNode_BlendStack_Standalone::UpdatePlayRate(DesiredPlayRate)
295   Вызывает FAnimNode_BlendStack_Standalone::UpdateBlendspaceParameters(GetBlendspaceUpdateMode(), GetBlendspaceParameters())
298 Вызывает FAnimNode_BlendStack_Standalone::UpdateAssetPlayer(Context)
300 Записывает в NextUpdateInterruptMode значение EPoseSearchInterruptMode::DoNotInterrupt
```

<a id="sym-85548"></a>

## FAnimNode_MotionMatching::Evaluate_AnyThread

Plugins/Animation/PoseSearch/Source/Runtime/Private/AnimNode_MotionMatching.cpp, строка 303 · function

```
void FAnimNode_MotionMatching::Evaluate_AnyThread(FPoseContext & Output)
```

AST · строки 303–391

```
305 Объявляет — using namespace UE::PoseSearch;
307 Вызывает check(Output.AnimInstanceProxy)
308 Вызывает CheckInteractionThreadSafety(Output.AnimInstanceProxy->GetAnimInstanceObject())
310 Вызывает Super::Evaluate_AnyThread(Output)
312 Если (!bEnableWarp)
314   Завершает вызов без значения
318 Объявляет — UAnimInstance* AnimInstance = Cast<UAnimInstance>(Output.AnimInstanceProxy->GetAnimInstanceObject());
319 Если (!AnimInstance)
321   Вызывает UE_LOGF(LogPoseSearch, Error, "FAnimNode_MotionMatching::Evaluate_AnyThread couldn't find the AnimInstance!?")
322   Завершает вызов без значения
325 Объявляет — const UE::Anim::IAnimRootMotionProvider* RootMotionProvider = UE::Anim::IAnimRootMotionProvider::Get();
327 Если (!RootMotionProvider)
329   Вызывает UE_LOGF(LogPoseSearch, Error, "FAnimNode_MotionMatching::Evaluate_AnyThread couldn't find the IAnimRootMotionProvider")
330   Завершает вызов без значения
333 Объявляет — const UMultiAnimAsset* MultiAnimAsset = Cast<UMultiAnimAsset>(MotionMatchingState.SearchResult.SelectedAnim);
334 Если (!MultiAnimAsset)
336   Завершает вызов без значения
339 Объявляет — const int32 NumRoles = MultiAnimAsset->GetNumRoles();
340 Если (MotionMatchingState.SearchResult.ActorRootTransforms.Num() != NumRoles)
343   Завершает вызов без значения
346 Объявляет — const int32 CurrentResultRoleIndex = GetRoleIndex(MultiAnimAsset, MotionMatchingState.SearchResult.Role);
347 Если (CurrentResultRoleIndex == INDEX_NONE)
349   Завершает вызов без значения
352 Объявляет — const UAnimationAsset* AnimationAsset = MultiAnimAsset->GetAnimationAsset(MotionMatchingState.SearchResult.Role);
353 Если (!AnimationAsset)
355   Вызывает UE_LOGF(LogPoseSearch, Error, "FAnimNode_MotionMatching::Evaluate_AnyThread MultiAnimAsset %ls for Role %ls is invalid!", *GetNameSafe(MultiAnimAsset), *MotionMatchingState.SearchResult.Role.ToString())
356   Завершает вызов без значения
359 Объявляет — TArray<FTransform, TInlineAllocator<PreallocatedRolesNum>> FullAlignedTransforms;
360 Вызывает FullAlignedTransforms.SetNum(NumRoles)
361 Вызывает CalculateFullAlignedTransforms(MotionMatchingState.SearchResult, MotionMatchingState.SearchResult.SelectedTime, 0.f, bWarpUsingRootBone, FullAlignedTransforms)
364 Объявляет — const FTransform DeltaAlignment = CalculateDeltaAlignment(MeshWithoutOffset, MeshWithOffset, FullAlignedTransforms[CurrentResultRoleIndex], WarpingRotationRatio, WarpingTranslationRatio);
366 Объявляет — FTransform RootMotionDelta;
367 Вызывает RootMotionProvider->ExtractRootMotion(Output.CustomAttributes, RootMotionDelta)
369 Объявляет — const FTransform DeltaAlignmentWithRootMotion = DeltaAlignment * RootMotionDelta;
370 Вызывает RootMotionProvider->OverrideRootMotion(DeltaAlignmentWithRootMotion, Output.CustomAttributes)
372 Ветка препроцессора — #if ENABLE_VISUAL_LOG
373   Если (FVisualLogger::IsRecording())
375     Объявляет — static const TCHAR* LogName = TEXT("MotionMatching");
377     Цикл — for (int32 Index = 0; Index < NumRoles; ++Index)
379       Объявляет — const FTransform& ActorRootTransform = MotionMatchingState.SearchResult.ActorRootTransforms[Index];
380       Объявляет — const FTransform& FullAlignedTransform = FullAlignedTransforms[Index];
382       Вызывает UE_VLOG_SEGMENT_THICK(AnimInstance, LogName, Display, FullAlignedTransform.GetLocation(), ActorRootTransform.GetLocation(), FColorList::Orange, 1.f, TEXT(""))
383       Вызывает UE_VLOG_SEGMENT_THICK(AnimInstance, LogName, Display, ActorRootTransform.GetLocation(), ActorRootTransform.GetLocation() + ActorRootTransform.GetRotation().GetForwardVector() * 35, FColorList::LightGrey, 3.f, TEXT(""))
384       Вызывает UE_VLOG_SEGMENT_THICK(AnimInstance, LogName, Display, FullAlignedTransform.GetLocation(), FullAlignedTransform.GetLocation() + FullAlignedTransform.GetRotation().GetForwardVector() * 30, FColorList::Orange, 2.f, TEXT(""))
387     Вызывает UE_VLOG_SEGMENT_THICK(AnimInstance, LogName, Display, MeshWithOffset.GetLocation(), MeshWithOffset.GetLocation() + MeshWithOffset.GetRotation().GetForwardVector() * 35, FColorList::Blue, 3.f, TEXT(""))
388     Вызывает UE_VLOG_SEGMENT_THICK(AnimInstance, LogName, Display, MeshWithoutOffset.GetLocation(), MeshWithoutOffset.GetLocation() + MeshWithoutOffset.GetRotation().GetForwardVector() * 40, FColorList::Cyan, 4.f, TEXT(""))
```

<a id="sym-85549"></a>

## FAnimNode_MotionMatching::GetOnUpdateMotionMatchingStateFunction

Plugins/Animation/PoseSearch/Source/Runtime/Private/AnimNode_MotionMatching.cpp, строка 393 · function

```
const FAnimNodeFunctionRef & FAnimNode_MotionMatching::GetOnUpdateMotionMatchingStateFunction() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами FAnimNodeFunctionRef, OnMotionMatchingStateUpdated. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 393–396

```
395 Возвращает GET_ANIM_NODE_DATA(FAnimNodeFunctionRef, OnMotionMatchingStateUpdated)
```

<a id="sym-85550"></a>

## FAnimNode_MotionMatching::SetDatabaseToSearch

Plugins/Animation/PoseSearch/Source/Runtime/Private/AnimNode_MotionMatching.cpp, строка 398 · function

```
void FAnimNode_MotionMatching::SetDatabaseToSearch(UPoseSearchDatabase * InDatabase,EPoseSearchInterruptMode InterruptMode)
```

AST · строки 398–401

```
400 Вызывает SetDatabasesToSearch(MakeArrayView(&InDatabase, 1), InterruptMode)
```

<a id="sym-85551"></a>

## FAnimNode_MotionMatching::GetEstimatedFutureRootMotionVelocity

Plugins/Animation/PoseSearch/Source/Runtime/Private/AnimNode_MotionMatching.cpp, строка 403 · function

```
FVector FAnimNode_MotionMatching::GetEstimatedFutureRootMotionVelocity() const
```

Возвращает результат MotionMatchingState.GetEstimatedFutureRootMotionVelocity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 403–406

```
405 Возвращает MotionMatchingState.GetEstimatedFutureRootMotionVelocity()
```

<a id="sym-85552"></a>

## FAnimNode_MotionMatching::SetDatabasesToSearch

Plugins/Animation/PoseSearch/Source/Runtime/Private/AnimNode_MotionMatching.cpp, строка 408 · function

```
void FAnimNode_MotionMatching::SetDatabasesToSearch(TConstArrayView<UPoseSearchDatabase * > InDatabases,EPoseSearchInterruptMode InterruptMode)
```

AST · строки 408–417

```
410 Вызывает DatabasesToSearch.Reset()
411 Перебор — for (UPoseSearchDatabase* InDatabase : InDatabases)
413   Вызывает DatabasesToSearch.AddUnique(InDatabase)
415 Записывает в NextUpdateInterruptMode значение InterruptMode
416 Записывает в bOverrideDatabaseInput значение true
```

<a id="sym-85553"></a>

## FAnimNode_MotionMatching::ResetDatabasesToSearch

Plugins/Animation/PoseSearch/Source/Runtime/Private/AnimNode_MotionMatching.cpp, строка 419 · function

```
void FAnimNode_MotionMatching::ResetDatabasesToSearch(EPoseSearchInterruptMode InterruptMode)
```

AST · строки 419–424

```
421 Вызывает DatabasesToSearch.Reset()
422 Записывает в bOverrideDatabaseInput значение false
423 Записывает в NextUpdateInterruptMode значение InterruptMode
```

<a id="sym-85554"></a>

## FAnimNode_MotionMatching::SetInterruptMode

Plugins/Animation/PoseSearch/Source/Runtime/Private/AnimNode_MotionMatching.cpp, строка 426 · function

```
void FAnimNode_MotionMatching::SetInterruptMode(EPoseSearchInterruptMode InterruptMode)
```

Выполняет присваивание NextUpdateInterruptMode из InterruptMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 426–429

```
428 Записывает в NextUpdateInterruptMode значение InterruptMode
```

<a id="sym-85555"></a>

## FAnimNode_MotionMatching::GetIgnoreForRelevancyTest

Plugins/Animation/PoseSearch/Source/Runtime/Private/AnimNode_MotionMatching.cpp, строка 432 · function

```
bool FAnimNode_MotionMatching::GetIgnoreForRelevancyTest() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами bool, bIgnoreForRelevancyTest. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST с фрагментами · строки 432–435

```
434 Возвращает GET_ANIM_NODE_DATA(bool, bIgnoreForRelevancyTest)
```

<a id="sym-85556"></a>

## FAnimNode_MotionMatching::SetIgnoreForRelevancyTest

Plugins/Animation/PoseSearch/Source/Runtime/Private/AnimNode_MotionMatching.cpp, строка 437 · function

```
bool FAnimNode_MotionMatching::SetIgnoreForRelevancyTest(bool bInIgnoreForRelevancyTest)
```

AST с фрагментами · строки 437–450

```
439 Ветка препроцессора — #if WITH_EDITORONLY_DATA
440   Записывает в bIgnoreForRelevancyTest значение bInIgnoreForRelevancyTest
443 Если (bool* bIgnoreForRelevancyTestPtr = GET_INSTANCE_ANIM_NODE_DATA_PTR(bool, bIgnoreForRelevancyTest))
445   Записывает в *bIgnoreForRelevancyTestPtr значение bInIgnoreForRelevancyTest
446   Возвращает true
449 Возвращает false
```

<a id="sym-85557"></a>

## FAnimNode_MotionMatching::GetBlendspaceParameters

Plugins/Animation/PoseSearch/Source/Runtime/Private/AnimNode_MotionMatching.cpp, строка 452 · function

```
const FVector & FAnimNode_MotionMatching::GetBlendspaceParameters() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами FVector, BlendParameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 452–455

```
454 Возвращает GET_ANIM_NODE_DATA(FVector, BlendParameters)
```

<a id="sym-85558"></a>

## FAnimNode_MotionMatching::GetBlendspaceParametersDeltaThreshold

Plugins/Animation/PoseSearch/Source/Runtime/Private/AnimNode_MotionMatching.cpp, строка 457 · function

```
float FAnimNode_MotionMatching::GetBlendspaceParametersDeltaThreshold() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами float, BlendParametersDeltaThreshold. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST с фрагментами · строки 457–460

```
459 Возвращает GET_ANIM_NODE_DATA(float, BlendParametersDeltaThreshold)
```

<a id="sym-85559"></a>

## FAnimNode_MotionMatching::GetBlendspaceUpdateMode

Plugins/Animation/PoseSearch/Source/Runtime/Private/AnimNode_MotionMatching.cpp, строка 462 · function

```
EBlendStack_BlendspaceUpdateMode FAnimNode_MotionMatching::GetBlendspaceUpdateMode() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами EBlendStack_BlendspaceUpdateMode, BlendspaceUpdateMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 462–465

```
464 Возвращает GET_ANIM_NODE_DATA(EBlendStack_BlendspaceUpdateMode, BlendspaceUpdateMode)
```

<a id="sym-85560"></a>

## FAnimNode_MotionMatching::GetGroupName

Plugins/Animation/PoseSearch/Source/Runtime/Private/AnimNode_MotionMatching.cpp, строка 467 · function

```
FName FAnimNode_MotionMatching::GetGroupName() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами FName, GroupName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 467–470

```
469 Возвращает GET_ANIM_NODE_DATA(FName, GroupName)
```

<a id="sym-85561"></a>

## FAnimNode_MotionMatching::GetGroupRole

Plugins/Animation/PoseSearch/Source/Runtime/Private/AnimNode_MotionMatching.cpp, строка 472 · function

```
EAnimGroupRole::Type FAnimNode_MotionMatching::GetGroupRole() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами TEnumAsByte<EAnimGroupRole::Type>, GroupRole. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 472–475

```
474 Возвращает GET_ANIM_NODE_DATA(TEnumAsByte<EAnimGroupRole::Type>, GroupRole)
```

<a id="sym-85562"></a>

## FAnimNode_MotionMatching::GetGroupMethod

Plugins/Animation/PoseSearch/Source/Runtime/Private/AnimNode_MotionMatching.cpp, строка 477 · function

```
EAnimSyncMethod FAnimNode_MotionMatching::GetGroupMethod() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами EAnimSyncMethod, Method. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 477–480

```
479 Возвращает GET_ANIM_NODE_DATA(EAnimSyncMethod, Method)
```

<a id="sym-85563"></a>

## FAnimNode_MotionMatching::GetOverridePositionWhenJoiningSyncGroupAsLeader

Plugins/Animation/PoseSearch/Source/Runtime/Private/AnimNode_MotionMatching.cpp, строка 482 · function

```
bool FAnimNode_MotionMatching::GetOverridePositionWhenJoiningSyncGroupAsLeader() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами bool, bOverridePositionWhenJoiningSyncGroupAsLeader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST с фрагментами · строки 482–485

```
484 Возвращает GET_ANIM_NODE_DATA(bool, bOverridePositionWhenJoiningSyncGroupAsLeader)
```

<a id="sym-85564"></a>

## FAnimNode_MotionMatching::IsLooping

Plugins/Animation/PoseSearch/Source/Runtime/Private/AnimNode_MotionMatching.cpp, строка 487 · function

```
bool FAnimNode_MotionMatching::IsLooping() const
```

AST · строки 487–494

```
489 Если (!AnimPlayers.IsEmpty())
491   Возвращает AnimPlayers[0].IsLooping()
493 Возвращает false
```

<a id="sym-85565"></a>

## FAnimNode_MotionMatching::SetGroupName

Plugins/Animation/PoseSearch/Source/Runtime/Private/AnimNode_MotionMatching.cpp, строка 496 · function

```
bool FAnimNode_MotionMatching::SetGroupName(FName InGroupName)
```

AST · строки 496–507

```
498 Ветка препроцессора — #if WITH_EDITORONLY_DATA
499   Записывает в GroupName значение InGroupName
501 Если (FName* GroupNamePtr = GET_INSTANCE_ANIM_NODE_DATA_PTR(FName, GroupName))
503   Записывает в *GroupNamePtr значение InGroupName
504   Возвращает true
506 Возвращает false
```

<a id="sym-85566"></a>

## FAnimNode_MotionMatching::SetGroupRole

Plugins/Animation/PoseSearch/Source/Runtime/Private/AnimNode_MotionMatching.cpp, строка 509 · function

```
bool FAnimNode_MotionMatching::SetGroupRole(EAnimGroupRole::Type InRole)
```

AST · строки 509–521

```
511 Ветка препроцессора — #if WITH_EDITORONLY_DATA
512   Записывает в GroupRole значение InRole
515 Если (TEnumAsByte<EAnimGroupRole::Type>* GroupRolePtr = GET_INSTANCE_ANIM_NODE_DATA_PTR(TEnumAsByte<EAnimGroupRole::Type>, GroupRole))
517   Записывает в *GroupRolePtr значение InRole
518   Возвращает true
520 Возвращает false
```

<a id="sym-85567"></a>

## FAnimNode_MotionMatching::SetGroupMethod

Plugins/Animation/PoseSearch/Source/Runtime/Private/AnimNode_MotionMatching.cpp, строка 523 · function

```
bool FAnimNode_MotionMatching::SetGroupMethod(EAnimSyncMethod InMethod)
```

AST · строки 523–534

```
525 Ветка препроцессора — #if WITH_EDITORONLY_DATA
526   Записывает в Method значение InMethod
528 Если (EAnimSyncMethod* MethodPtr = GET_INSTANCE_ANIM_NODE_DATA_PTR(EAnimSyncMethod, Method))
530   Записывает в *MethodPtr значение InMethod
531   Возвращает true
533 Возвращает false
```

<a id="sym-85568"></a>

## FAnimNode_MotionMatching::SetOverridePositionWhenJoiningSyncGroupAsLeader

Plugins/Animation/PoseSearch/Source/Runtime/Private/AnimNode_MotionMatching.cpp, строка 536 · function

```
bool FAnimNode_MotionMatching::SetOverridePositionWhenJoiningSyncGroupAsLeader(bool InOverridePositionWhenJoiningSyncGroupAsLeader)
```

AST с фрагментами · строки 536–547

```
538 Ветка препроцессора — #if WITH_EDITORONLY_DATA
539   Записывает в bOverridePositionWhenJoiningSyncGroupAsLeader значение InOverridePositionWhenJoiningSyncGroupAsLeader
541 Если (bool* bOverridePositionWhenJoiningSyncGroupAsLeaderPtr = GET_INSTANCE_ANIM_NODE_DATA_PTR(bool, bOverridePositionWhenJoiningSyncGroupAsLeader))
543   Записывает в *bOverridePositionWhenJoiningSyncGroupAsLeaderPtr значение InOverridePositionWhenJoiningSyncGroupAsLeader
544   Возвращает true
546 Возвращает false
```

<a id="sym-85569"></a>

## FAnimNode_PoseSearchHistoryCollector_Base::OnInitializeAnimInstance

Plugins/Animation/PoseSearch/Source/Runtime/Private/AnimNode_PoseSearchHistoryCollector.cpp, строка 26 · function

```
void FAnimNode_PoseSearchHistoryCollector_Base::OnInitializeAnimInstance(const FAnimInstanceProxy * InProxy,const UAnimInstance * InAnimInstance)
```

AST · строки 26–29

```
28 Записывает в PoseHistoryPtr значение MakeShareable(new UE::PoseSearch::FGenerateTrajectoryPoseHistory())
```

<a id="sym-85570"></a>

## FAnimNode_PoseSearchHistoryCollector_Base::Initialize_AnyThread

Plugins/Animation/PoseSearch/Source/Runtime/Private/AnimNode_PoseSearchHistoryCollector.cpp, строка 31 · function

```
void FAnimNode_PoseSearchHistoryCollector_Base::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST с фрагментами · строки 31–63

```
33 Объявляет — using namespace UE::PoseSearch;
35 Вызывает Super::Initialize_AnyThread(Context)
37 Вызывает check(Context.AnimInstanceProxy)
38 Объявляет — const UObject* AnimContext = Context.AnimInstanceProxy->GetAnimInstanceObject();
39 Вызывает check(AnimContext)
40 Вызывает CheckInteractionThreadSafety(AnimContext)
44 Если (!PoseHistoryPtr.IsValid())
46   Записывает в PoseHistoryPtr значение MakeShareable(new UE::PoseSearch::FGenerateTrajectoryPoseHistory())
49 Вызывает PoseHistoryPtr->Initialize_AnyThread(PoseCount, SamplingInterval)
51 Объявляет — FMemMark Mark(FMemStack::Get());
52 Объявляет — UE::PoseSearch::FAIPComponentSpacePoseProvider ComponentSpacePoseProvider(Context.AnimInstanceProxy);
53 Если (ComponentSpacePoseProvider.GetSkeletonAsset())
55   Вызывает PoseHistoryPtr->EvaluateComponentSpace_AnyThread(0.f, ComponentSpacePoseProvider, bStoreScales, RootBoneRecoveryTime, RootBoneTranslationRecoveryRatio, RootBoneRotationRecoveryRatio, true, true, GetRequiredBones(Context.AnimInstanceProxy), FBlendedCurve(), CollectedCurves #if WITH_EDITORONLY_DATA , GetContextTransform(AnimContext, false) #endif //WITH_EDITORONLY_DATA )
```

<a id="sym-85571"></a>

## FAnimNode_PoseSearchHistoryCollector_Base::GetRequiredBones

Plugins/Animation/PoseSearch/Source/Runtime/Private/AnimNode_PoseSearchHistoryCollector.cpp, строка 65 · function

```
TArray<FBoneIndexType> FAnimNode_PoseSearchHistoryCollector_Base::GetRequiredBones(const FAnimInstanceProxy * AnimInstanceProxy) const
```

AST · строки 65–69

```
67 Вызывает check(AnimInstanceProxy)
68 Возвращает GetRequiredBones(AnimInstanceProxy->GetSkelMeshComponent())
```

<a id="sym-85572"></a>

## FAnimNode_PoseSearchHistoryCollector_Base::GetRequiredBones

Plugins/Animation/PoseSearch/Source/Runtime/Private/AnimNode_PoseSearchHistoryCollector.cpp, строка 71 · function

```
TArray<FBoneIndexType> FAnimNode_PoseSearchHistoryCollector_Base::GetRequiredBones(const USkeletalMeshComponent * SkeletalMeshComponent) const
```

AST · строки 71–93

```
73 Объявляет — TArray<FBoneIndexType> RequiredBones;
74 Если (!CollectedBones.IsEmpty() && SkeletalMeshComponent)
76   Если (const USkinnedAsset* SkinnedAsset = SkeletalMeshComponent->GetSkinnedAsset())
78     Если (const USkeleton* Skeleton = SkinnedAsset->GetSkeleton())
80       Вызывает RequiredBones.Reserve(CollectedBones.Num())
81       Перебор — for (const FBoneReference& BoneReference : CollectedBones)
83         Объявляет — FBoneReference BoneReferenceCopy = BoneReference;
84         Если (BoneReferenceCopy.Initialize(Skeleton))
86           Вызывает RequiredBones.AddUnique(BoneReferenceCopy.BoneIndex)
92 Возвращает RequiredBones
```

<a id="sym-85573"></a>

## FAnimNode_PoseSearchHistoryCollector_Base::CacheBones_AnyThread

Plugins/Animation/PoseSearch/Source/Runtime/Private/AnimNode_PoseSearchHistoryCollector.cpp, строка 95 · function

```
void FAnimNode_PoseSearchHistoryCollector_Base::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

AST · строки 95–103

```
97 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Update_AnyThread)
98 Вызывает check(Context.AnimInstanceProxy)
100 Вызывает Super::CacheBones_AnyThread(Context)
102 Записывает в bCacheBones значение true
```

<a id="sym-85574"></a>

## FAnimNode_PoseSearchHistoryCollector_Base::Update_AnyThread

Plugins/Animation/PoseSearch/Source/Runtime/Private/AnimNode_PoseSearchHistoryCollector.cpp, строка 105 · function

```
void FAnimNode_PoseSearchHistoryCollector_Base::Update_AnyThread(const FAnimationUpdateContext & Context)
```

AST · строки 105–133

```
107 Объявляет — using namespace UE::PoseSearch;
109 Вызывает check(Context.AnimInstanceProxy)
110 Вызывает CheckInteractionThreadSafety(Context.AnimInstanceProxy->GetAnimInstanceObject())
112 Вызывает GetEvaluateGraphExposedInputs().Execute(Context)
113 Вызывает check(PoseHistoryPtr.IsValid())
115 Записывает в PoseHistoryPtr->bGenerateTrajectory значение bGenerateTrajectory
116 Если (PoseHistoryPtr->bGenerateTrajectory)
118   Записывает в PoseHistoryPtr->TrajectoryDataSampling.NumHistorySamples значение FMath::Max(PoseCount, TrajectoryHistoryCount)
119   Записывает в PoseHistoryPtr->TrajectoryDataSampling.SecondsPerHistorySample значение SamplingInterval
120   Записывает в PoseHistoryPtr->TrajectoryDataSampling.NumPredictionSamples значение TrajectoryPredictionCount
121   Записывает в PoseHistoryPtr->TrajectoryDataSampling.SecondsPerPredictionSample значение PredictionSamplingInterval
122   Записывает в PoseHistoryPtr->TrajectoryData значение TrajectoryData
124   Вызывает PoseHistoryPtr->GenerateTrajectory(Context.AnimInstanceProxy->GetAnimInstanceObject(), Context.GetDeltaTime())
126 Иначе
128   Вызывает PoseHistoryPtr->SetTrajectory(TransformTrajectory, TrajectorySpeedMultiplier)
131 Записывает в PoseHistoryPtr->bIsTrajectoryGeneratedBeforePreUpdate значение false
132 Вызывает UpdateCounter.SynchronizeWith(Context.AnimInstanceProxy->GetUpdateCounter())
```

<a id="sym-85575"></a>

## FAnimNode_PoseSearchHistoryCollector::Initialize_AnyThread

Plugins/Animation/PoseSearch/Source/Runtime/Private/AnimNode_PoseSearchHistoryCollector.cpp, строка 138 · function

```
void FAnimNode_PoseSearchHistoryCollector::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST · строки 138–143

```
140 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Initialize_AnyThread)
141 Вызывает Super::Initialize_AnyThread(Context)
142 Вызывает Source.Initialize(Context)
```

<a id="sym-85576"></a>

## FAnimNode_PoseSearchHistoryCollector::CacheBones_AnyThread

Plugins/Animation/PoseSearch/Source/Runtime/Private/AnimNode_PoseSearchHistoryCollector.cpp, строка 145 · function

```
void FAnimNode_PoseSearchHistoryCollector::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

AST с фрагментами · строки 145–150

```
147 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(CacheBones_AnyThread)
148 Вызывает Super::CacheBones_AnyThread(Context)
149 Вызывает Source.CacheBones(Context)
```

<a id="sym-85577"></a>

## FAnimNode_PoseSearchHistoryCollector::Evaluate_AnyThread

Plugins/Animation/PoseSearch/Source/Runtime/Private/AnimNode_PoseSearchHistoryCollector.cpp, строка 152 · function

```
void FAnimNode_PoseSearchHistoryCollector::Evaluate_AnyThread(FPoseContext & Output)
```

AST с фрагментами · строки 152–225

```
154 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Evaluate_AnyThread)
155 Вызывает ANIM_MT_SCOPE_CYCLE_COUNTER_VERBOSE(PoseSearchHistoryCollector, !IsInGameThread())
157 Объявляет — using namespace UE::PoseSearch;
159 Вызывает Super::Evaluate_AnyThread(Output)
160 Вызывает Source.Evaluate(Output)
162 Вызывает check(Output.AnimInstanceProxy)
163 Объявляет — const UObject* AnimContext = Output.AnimInstanceProxy->GetAnimInstanceObject();
164 Вызывает check(AnimContext)
165 Вызывает CheckInteractionThreadSafety(AnimContext)
167 Объявляет — const bool bNeedsReset = bResetOnBecomingRelevant && UpdateCounter.HasEverBeenUpdated() && !UpdateCounter.WasSynchronizedCounter(Output.AnimInstanceProxy->GetUpdateCounter());
169 Объявляет — FCSPose<FCompactPose> ComponentSpacePose;
170 Вызывает ComponentSpacePose.InitPose(Output.Pose)
172 Объявляет — TArray<FBoneIndexType> RequiredBones;
173 Если (bCacheBones)
176   Записывает в RequiredBones значение GetRequiredBones(Output.AnimInstanceProxy)
179 Если (FPoseHistory* PoseHistory = GetPoseHistoryPtr())
181   Ветка препроцессора — #if ENABLE_DRAW_DEBUG && ENABLE_ANIM_DEBUG
182     Если (GVarAnimPoseHistoryDebugDrawBeforeCollection)
184       Объявляет — FColor Color;
185       Ветка препроцессора — #if WITH_EDITORONLY_DATA
186         Записывает в Color значение DebugColor.ToFColor(true)
187         Ветка препроцессора — #else // WITH_EDITORONLY_DATA
188           Записывает в Color значение FColor::Red
190       Вызывает PoseHistory->DebugDraw(*Output.AnimInstanceProxy, Color)
194   Объявляет — UE::PoseSearch::FComponentSpacePoseProvider ComponentSpacePoseProvider(ComponentSpacePose);
195   Вызывает PoseHistory->EvaluateComponentSpace_AnyThread(Output.AnimInstanceProxy->GetDeltaSeconds(), ComponentSpacePoseProvider, bStoreScales, RootBoneRecoveryTime, RootBoneTranslationRecoveryRatio, RootBoneRotationRecoveryRatio, bNeedsReset, bCacheBones, RequiredBones, Output.Curve, MakeConstArrayView(CollectedCurves) #if WITH_EDITORONLY_DATA , GetContextTransform(AnimContext, false) #endif //WITH_EDITORONLY_DATA )
204   Если (FPoseHistoryAnimationAttribute* PoseHistoryAttribute = Output.CustomAttributes.FindOrAdd<FPoseHistoryAnimationAttribute>(UE::PoseSearch::PoseHistoryAttributeId))
206     Записывает в PoseHistoryAttribute->PoseHistory значение PoseHistory
207     Записывает в PoseHistoryAttribute->ScopeObject значение Output.GetAnimInstanceObject()
210   Ветка препроцессора — #if ENABLE_DRAW_DEBUG && ENABLE_ANIM_DEBUG
211     Если (!GVarAnimPoseHistoryDebugDrawBeforeCollection)
213       Объявляет — FColor Color;
214       Ветка препроцессора — #if WITH_EDITORONLY_DATA
215         Записывает в Color значение DebugColor.ToFColor(true)
216         Ветка препроцессора — #else // WITH_EDITORONLY_DATA
217           Записывает в Color значение FColor::Red
219       Вызывает PoseHistory->DebugDraw(*Output.AnimInstanceProxy, Color)
224 Записывает в bCacheBones значение false
```

<a id="sym-85578"></a>

## FAnimNode_PoseSearchHistoryCollector::GatherDebugData

Plugins/Animation/PoseSearch/Source/Runtime/Private/AnimNode_PoseSearchHistoryCollector.cpp, строка 227 · function

```
void FAnimNode_PoseSearchHistoryCollector::GatherDebugData(FNodeDebugData & DebugData)
```

AST · строки 227–231

```
229 Вызывает Super::GatherDebugData(DebugData)
230 Вызывает Source.GatherDebugData(DebugData)
```

<a id="sym-85579"></a>

## FAnimNode_PoseSearchComponentSpaceHistoryCollector::Initialize_AnyThread

Plugins/Animation/PoseSearch/Source/Runtime/Private/AnimNode_PoseSearchHistoryCollector.cpp, строка 236 · function

```
void FAnimNode_PoseSearchComponentSpaceHistoryCollector::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST · строки 236–241

```
238 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Initialize_AnyThread)
239 Вызывает Super::Initialize_AnyThread(Context)
240 Вызывает Source.Initialize(Context)
```

<a id="sym-85580"></a>

## FAnimNode_PoseSearchComponentSpaceHistoryCollector::CacheBones_AnyThread

Plugins/Animation/PoseSearch/Source/Runtime/Private/AnimNode_PoseSearchHistoryCollector.cpp, строка 243 · function

```
void FAnimNode_PoseSearchComponentSpaceHistoryCollector::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

AST с фрагментами · строки 243–248

```
245 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(CacheBones_AnyThread)
246 Вызывает Super::CacheBones_AnyThread(Context)
247 Вызывает Source.CacheBones(Context)
```

<a id="sym-85581"></a>

## FAnimNode_PoseSearchComponentSpaceHistoryCollector::EvaluateComponentSpace_AnyThread

Plugins/Animation/PoseSearch/Source/Runtime/Private/AnimNode_PoseSearchHistoryCollector.cpp, строка 250 · function

```
void FAnimNode_PoseSearchComponentSpaceHistoryCollector::EvaluateComponentSpace_AnyThread(FComponentSpacePoseContext & Output)
```

AST с фрагментами · строки 250–320

```
252 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(EvaluateComponentSpace_AnyThread)
253 Вызывает ANIM_MT_SCOPE_CYCLE_COUNTER_VERBOSE(PoseSearchComponentSpaceHistoryCollector, !IsInGameThread())
255 Объявляет — using namespace UE::PoseSearch;
257 Вызывает Super::EvaluateComponentSpace_AnyThread(Output)
258 Вызывает Source.EvaluateComponentSpace(Output)
260 Вызывает check(Output.AnimInstanceProxy)
261 Объявляет — const UObject* AnimContext = Output.AnimInstanceProxy->GetAnimInstanceObject();
262 Вызывает check(AnimContext)
263 Вызывает CheckInteractionThreadSafety(AnimContext)
265 Объявляет — const bool bNeedsReset = bResetOnBecomingRelevant && UpdateCounter.HasEverBeenUpdated() && !UpdateCounter.WasSynchronizedCounter(Output.AnimInstanceProxy->GetUpdateCounter());
267 Объявляет — TArray<FBoneIndexType> RequiredBones;
268 Если (bCacheBones)
271   Записывает в RequiredBones значение GetRequiredBones(Output.AnimInstanceProxy)
274 Если (FPoseHistory* PoseHistory = GetPoseHistoryPtr())
276   Ветка препроцессора — #if ENABLE_DRAW_DEBUG && ENABLE_ANIM_DEBUG
277     Если (GVarAnimPoseHistoryDebugDrawBeforeCollection)
279       Объявляет — FColor Color;
280       Ветка препроцессора — #if WITH_EDITORONLY_DATA
281         Записывает в Color значение DebugColor.ToFColor(true)
282         Ветка препроцессора — #else // WITH_EDITORONLY_DATA
283           Записывает в Color значение FColor::Red
285       Вызывает PoseHistory->DebugDraw(*Output.AnimInstanceProxy, Color)
289   Объявляет — UE::PoseSearch::FComponentSpacePoseProvider ComponentSpacePoseProvider(Output.Pose);
290   Вызывает PoseHistory->EvaluateComponentSpace_AnyThread(Output.AnimInstanceProxy->GetDeltaSeconds(), ComponentSpacePoseProvider, bStoreScales, RootBoneRecoveryTime, RootBoneTranslationRecoveryRatio, RootBoneRotationRecoveryRatio, bNeedsReset, bCacheBones, RequiredBones, Output.Curve, MakeConstArrayView(CollectedCurves) #if WITH_EDITORONLY_DATA , GetContextTransform(AnimContext, false) #endif //WITH_EDITORONLY_DATA )
299   Если (FPoseHistoryAnimationAttribute* PoseHistoryAttribute = Output.CustomAttributes.FindOrAdd<FPoseHistoryAnimationAttribute>(UE::PoseSearch::PoseHistoryAttributeId))
301     Записывает в PoseHistoryAttribute->PoseHistory значение PoseHistory
302     Записывает в PoseHistoryAttribute->ScopeObject значение Output.GetAnimInstanceObject()
305   Ветка препроцессора — #if ENABLE_DRAW_DEBUG && ENABLE_ANIM_DEBUG
306     Если (!GVarAnimPoseHistoryDebugDrawBeforeCollection)
308       Объявляет — FColor Color;
309       Ветка препроцессора — #if WITH_EDITORONLY_DATA
310         Записывает в Color значение DebugColor.ToFColor(true)
311         Ветка препроцессора — #else // WITH_EDITORONLY_DATA
312           Записывает в Color значение FColor::Red
314       Вызывает PoseHistory->DebugDraw(*Output.AnimInstanceProxy, Color)
319 Записывает в bCacheBones значение false
```

<a id="sym-85582"></a>

## FAnimNode_PoseSearchHistoryCollector::Update_AnyThread

Plugins/Animation/PoseSearch/Source/Runtime/Private/AnimNode_PoseSearchHistoryCollector.cpp, строка 322 · function

```
void FAnimNode_PoseSearchHistoryCollector::Update_AnyThread(const FAnimationUpdateContext & Context)
```

AST · строки 322–329

```
324 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Update_AnyThread)
326 Вызывает Super::Update_AnyThread(Context)
327 Объявляет — UE::Anim::TScopedGraphMessage<UE::PoseSearch::FPoseHistoryProvider> ScopedMessage(Context, this);
328 Вызывает Source.Update(Context)
```

<a id="sym-85583"></a>

## FAnimNode_PoseSearchComponentSpaceHistoryCollector::Update_AnyThread

Plugins/Animation/PoseSearch/Source/Runtime/Private/AnimNode_PoseSearchHistoryCollector.cpp, строка 331 · function

```
void FAnimNode_PoseSearchComponentSpaceHistoryCollector::Update_AnyThread(const FAnimationUpdateContext & Context)
```

AST · строки 331–338

```
333 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Update_AnyThread)
335 Вызывает Super::Update_AnyThread(Context)
336 Объявляет — UE::Anim::TScopedGraphMessage<UE::PoseSearch::FPoseHistoryProvider> ScopedMessage(Context, this);
337 Вызывает Source.Update(Context)
```

<a id="sym-85584"></a>

## FAnimNode_PoseSearchComponentSpaceHistoryCollector::GatherDebugData

Plugins/Animation/PoseSearch/Source/Runtime/Private/AnimNode_PoseSearchHistoryCollector.cpp, строка 340 · function

```
void FAnimNode_PoseSearchComponentSpaceHistoryCollector::GatherDebugData(FNodeDebugData & DebugData)
```

AST · строки 340–344

```
342 Вызывает Super::GatherDebugData(DebugData)
343 Вызывает Source.GatherDebugData(DebugData)
```

<a id="sym-85585"></a>

## UE::PoseSearch::GetChooserPlayerSettings

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 34 · function

```
const FChooserPlayerSettings * UE::PoseSearch::GetChooserPlayerSettings(const FChooserEvaluationContext & Context)
```

AST · строки 34–44

```
36 Перебор — for (const FStructView& Param : Context.Params)
38   Если (const FChooserPlayerSettings* ChooserPlayerSettings = Param.GetPtr<FChooserPlayerSettings>())
40     Возвращает ChooserPlayerSettings
43 Возвращает nullptr
```

<a id="sym-85586"></a>

## UE::PoseSearch::GetResult

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 46 · function

```
const FInstancedStruct & UE::PoseSearch::GetResult(const UChooserTable * Chooser,int32 RowIndex)
```

Границы Ctags · строки 46–66

```
48 Вызывает check(Chooser)
50 Ветка препроцессора — #if WITH_EDITORONLY_DATA
51   Если (!Chooser->IsCookedData())
53     Если (Chooser->ResultsStructs.IsValidIndex(RowIndex))
55       Возвращает Chooser->ResultsStructs[RowIndex]
57     Возвращает Chooser->FallbackResult
61 Если (Chooser->CookedResults.IsValidIndex(RowIndex))
63   Возвращает Chooser->CookedResults[RowIndex]
65 Возвращает Chooser->FallbackResult
```

<a id="sym-85587"></a>

## UE::PoseSearch::GetReferencedObject

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 69 · function

```
UObject * UE::PoseSearch::GetReferencedObject(const UChooserTable * Chooser,int32 RowIndex)
```

AST · строки 69–77

```
71 Объявляет — const FInstancedStruct& Result = GetResult(Chooser, RowIndex);
72 Если (Result.IsValid())
74   Возвращает Result.Get<FObjectChooserBase>().GetReferencedObject()
76 Возвращает nullptr
```

<a id="sym-85588"></a>

## UE::PoseSearch::operator <<

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 92 · function

```
FArchive & UE::PoseSearch::operator <<(FArchive & Ar,FActiveColumnCost & ActiveColumnCost)
```

Границы Ctags · строки 92–97

```
94 Операция — Ar << ActiveColumnCost.RowIndex
95 Операция — Ar << ActiveColumnCost.RowCost
96 Возвращает Ar
```

<a id="sym-85589"></a>

## UE::PoseSearch::IterateChooserRows

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 103 · prototype

```
void UE::PoseSearch::IterateChooserRows(UChooserTable * Chooser,FVisitedChoosers & VisitedChoosers,const FProcessRow & ProcessRow)
```

[Разбор связанной реализации](symbols-0086.md#sym-85591)

<a id="sym-85590"></a>

## UE::PoseSearch::ProcessResultsStruct

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 105 · function

```
void UE::PoseSearch::ProcessResultsStruct(const FInstancedStruct & ResultsStruct,const UChooserTable * Chooser,int32 RowIndex,FVisitedChoosers & VisitedChoosers,const FPoseSearchColumnPtrs & PoseSearchColumnPtrs,const FProcessRow & ProcessRow)
```

AST · строки 105–121

```
107 Если (ResultsStruct.IsValid())
109   Если (const FNestedChooser* NestedChooser = ResultsStruct.GetPtr<FNestedChooser>())
111     Если (NestedChooser->Chooser)
113       Вызывает IterateChooserRows(NestedChooser->Chooser, VisitedChoosers, ProcessRow)
116   Иначе
118     Вызывает ProcessRow(ResultsStruct, Chooser, RowIndex, PoseSearchColumnPtrs)
```

<a id="sym-85591"></a>

## UE::PoseSearch::IterateChooserRows

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 123 · function

```
void UE::PoseSearch::IterateChooserRows(UChooserTable * Chooser,FVisitedChoosers & VisitedChoosers,const FProcessRow & ProcessRow)
```

AST с фрагментами · строки 123–190

```
125 Если (!ensure(Chooser))
127   Завершает вызов без значения
130 Объявляет — bool bAlreadyVisited = false;
131 Вызывает VisitedChoosers.Add(Chooser, &bAlreadyVisited)
132 Если (bAlreadyVisited)
134   Завершает вызов без значения
137 Объявляет — int32 NumRows = 0;
138 Ветка препроцессора — #if WITH_EDITORONLY_DATA
139   Если (!Chooser->IsCookedData())
141     Записывает в NumRows значение Chooser->ResultsStructs.Num()
143   Фрагмент с неоднозначным синтаксисом — else
146 Записывает в NumRows значение Chooser->CookedResults.Num()
149 Объявляет — FPoseSearchColumnPtrs PoseSearchColumnPtrs;
150 Перебор — for (FInstancedStruct& ColumnData : Chooser->ColumnsStructs)
152   Если (FPoseSearchColumn* PoseSearchColumn = ColumnData.GetMutablePtr<FPoseSearchColumn>())
155     Если (NumRows == PoseSearchColumn->GetNumRows())
157       Ветка препроцессора — #if WITH_EDITOR
159         Вызывает ensure(PoseSearchColumn->GetChooser())
161       Вызывает PoseSearchColumnPtrs.Add(PoseSearchColumn)
166 Ветка препроцессора — #if WITH_EDITORONLY_DATA
167   Если (!Chooser->IsCookedData())
169     Цикл — for (int32 ResultIndex = 0; ResultIndex < Chooser->ResultsStructs.Num(); ++ResultIndex)
171       Если (!Chooser->IsRowDisabled(ResultIndex))
173         Вызывает ProcessResultsStruct(Chooser->ResultsStructs[ResultIndex], Chooser, ResultIndex, VisitedChoosers, PoseSearchColumnPtrs, ProcessRow)
177   Фрагмент с неоднозначным синтаксисом — else
180 Цикл — for (int32 ResultIndex = 0; ResultIndex < Chooser->CookedResults.Num(); ++ResultIndex)
182   Вызывает ProcessResultsStruct(Chooser->CookedResults[ResultIndex], Chooser, ResultIndex, VisitedChoosers, PoseSearchColumnPtrs, ProcessRow)
186 Если (Chooser->FallbackResult.IsValid())
188   Вызывает ProcessResultsStruct(Chooser->FallbackResult, Chooser, ChooserColumn_SpecialIndex_Fallback, VisitedChoosers, PoseSearchColumnPtrs, ProcessRow)
```

<a id="sym-85592"></a>

## UE::PoseSearch::CheckConsistency

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 192 · function

```
bool UE::PoseSearch::CheckConsistency(const UChooserTable * Chooser)
```

AST · строки 192–224

```
194 Объявляет — bool bSuccess = true;
195 Ветка препроцессора — #if WITH_EDITOR
196   Если (!Chooser)
198     Записывает в bSuccess значение false
200   Иначе
200     Если (!Chooser->GetRootChooser())
202       Записывает в bSuccess значение false
204     Иначе
206       Объявляет — FVisitedChoosers VisitedChoosers;
207       Вызывает IterateChooserRows(const_cast<UChooserTable*>(Chooser->GetRootChooser()), VisitedChoosers, [&bSuccess](const FInstancedStruct& ResultsStruct, const UChooserTable* Chooser, int32 RowIndex, const FPoseSearchColumnPtrs& PoseSearchColumnPtrs) { for (FPoseSearchColumn* PoseSearchColumnPtr : PoseSearchColumnPtrs) { if (UPoseSearchDatabase* Database = PoseSearchColumnPtr->GetRowValue(RowIndex).Database) { if (Database->GetOuter() != Chooser->GetRootChooser()) { bSuccess = false; } } } })
223 Возвращает bSuccess
```

<a id="sym-85593"></a>

## UE::PoseSearch::CheckConsistency::__anon5a68b13f0102

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 209 · function

```
UE::PoseSearch::CheckConsistency::__anon5a68b13f0102(const FInstancedStruct& ResultsStruct, const UChooserTable* Chooser, int32 RowIndex, const FPoseSearchColumnPtrs& PoseSearchColumnPtrs)
```

Лямбда AST · строки 209–220

```
208 Захват лямбды — [&bSuccess]
210 Перебор — for (FPoseSearchColumn* PoseSearchColumnPtr : PoseSearchColumnPtrs)
212   Если (UPoseSearchDatabase* Database = PoseSearchColumnPtr->GetRowValue(RowIndex).Database)
214     Если (Database->GetOuter() != Chooser->GetRootChooser())
216       Записывает в bSuccess значение false
```

<a id="sym-85594"></a>

## UE::PoseSearch::FMapping::FMapping

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 226 · function

```
UE::PoseSearch::FMapping::FMapping(UChooserTable * Chooser)
```

Передаёт управление Init с аргументами Chooser. Сам вызов записан как отдельная инструкция.

AST · строки 226–229

```
228 Вызывает Init(Chooser)
```

<a id="sym-85595"></a>

## UE::PoseSearch::FMapping::Init

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 231 · function

```
void UE::PoseSearch::FMapping::Init(UChooserTable * Chooser)
```

AST · строки 231–256

```
233 Вызывает Map.Reset()
235 Если (Chooser)
237   Вызывает check(Chooser == Chooser->GetRootChooser())
238   Объявляет — FVisitedChoosers VisitedChoosers;
239   Вызывает IterateChooserRows(Chooser, VisitedChoosers, [this](const FInstancedStruct& ResultsStruct, const UChooserTable* Chooser, int32 RowIndex, const FPoseSearchColumnPtrs& PoseSearchColumnPtrs) { for (FPoseSearchColumn* PoseSearchColumnPtr : PoseSearchColumnPtrs) { UPoseSearchDatabase* Database = PoseSearchColumnPtr->GetRowValue(RowIndex).Database; ensure(!Database || Database->GetOuter() == Chooser->GetRootChooser()); FTableCells& TableCells = Map.FindOrAdd(Database); FTableCell TableCell = { PoseSearchColumnPtr, RowIndex }; if (ensure(!TableCells.Contains(TableCell))) { TableCells.Add(TableCell); } } })
```

<a id="sym-85596"></a>

## UE::PoseSearch::FMapping::Init::__anon5a68b13f0202

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 241 · function

```
UE::PoseSearch::FMapping::Init::__anon5a68b13f0202(const FInstancedStruct& ResultsStruct, const UChooserTable* Chooser, int32 RowIndex, const FPoseSearchColumnPtrs& PoseSearchColumnPtrs)
```

Лямбда AST · строки 241–254

```
240 Захват лямбды — [this]
242 Перебор — for (FPoseSearchColumn* PoseSearchColumnPtr : PoseSearchColumnPtrs)
244   Объявляет — UPoseSearchDatabase* Database = PoseSearchColumnPtr->GetRowValue(RowIndex).Database;
245   Вызывает ensure(!Database || Database->GetOuter() == Chooser->GetRootChooser())
247   Объявляет — FTableCells& TableCells = Map.FindOrAdd(Database);
248   Объявляет — FTableCell TableCell = { PoseSearchColumnPtr, RowIndex };
249   Если (ensure(!TableCells.Contains(TableCell)))
251     Вызывает TableCells.Add(TableCell)
```

<a id="sym-85597"></a>

## UE::PoseSearch::FMapping::Equals

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 258 · function

```
bool UE::PoseSearch::FMapping::Equals(const FMapping & Other) const
```

Возвращает результат Map.OrderIndependentCompareEqual с аргументами Other.Map. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–261

```
260 Возвращает Map.OrderIndependentCompareEqual(Other.Map)
```

<a id="sym-85598"></a>

## UE::PoseSearch::FMapping::GetNumIndexesInDatabase

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 263 · function

```
int32 UE::PoseSearch::FMapping::GetNumIndexesInDatabase(const UPoseSearchDatabase * Database) const
```

AST · строки 263–270

```
265 Если (const FTableCells* TableCells = Map.Find(Database))
267   Возвращает TableCells->Num()
269 Возвращает 0
```

<a id="sym-85599"></a>

## UE::PoseSearch::FMapping::FindIndexInDatabase

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 272 · function

```
int32 UE::PoseSearch::FMapping::FindIndexInDatabase(int32 RowIndex,const FPoseSearchColumn * Column,const UPoseSearchDatabase * Database) const
```

AST · строки 272–286

```
274 Если (const FTableCells* TableCells = Map.Find(Database))
276   Цикл — for (int32 IndexInDatabase = 0; IndexInDatabase < TableCells->Num(); ++IndexInDatabase)
278     Объявляет — const FTableCell& TableCell = (*TableCells)[IndexInDatabase];
279     Если (TableCell.Column == Column && TableCell.RowIndex == RowIndex)
281       Возвращает IndexInDatabase
285 Возвращает INDEX_NONE
```

<a id="sym-85600"></a>

## UE::PoseSearch::FMapping::FindDatabaseAnimationAsset

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 288 · function

```
const FPoseSearchDatabaseAnimationAsset * UE::PoseSearch::FMapping::FindDatabaseAnimationAsset(int32 IndexInDatabase,const UPoseSearchDatabase * Database) const
```

AST · строки 288–315

```
290 Объявляет — const FPoseSearchDatabaseAnimationAsset* DatabaseAnimationAsset = nullptr;
291 Если (ensure(IndexInDatabase >= 0 && Database))
293   Если (const FTableCells* TableCells = Map.Find(Database))
295     Если (TableCells->IsValidIndex(IndexInDatabase))
297       Объявляет — const FTableCell& TableCell = (*TableCells)[IndexInDatabase];
298       Записывает в DatabaseAnimationAsset значение &TableCell.Column->GetRowValue(TableCell.RowIndex).Data
299       Ветка препроцессора — #if WITH_EDITOR
300         Если (DatabaseAnimationAsset)
302           Если (const UChooserTable* Chooser = TableCell.Column->GetChooser())
304             Если (!ensure(GetReferencedObject(Chooser, TableCell.RowIndex) == DatabaseAnimationAsset->AnimAsset))
306               Вызывает UE_LOGF(LogPoseSearch, Error, "FMapping::FindDatabaseAnimationAsset - Mismatch between chooser table '%ls' with root '%ls' and Database '%ls' for row %d", *Chooser->GetName(), *Chooser->GetRootChooser()->GetName(), *Database->GetName(), TableCell.RowIndex)
314 Возвращает DatabaseAnimationAsset
```

<a id="sym-85601"></a>

## UE::PoseSearch::FMapping::SetAnimationAssetAt

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 318 · function

```
void UE::PoseSearch::FMapping::SetAnimationAssetAt(const FPoseSearchDatabaseAnimationAsset & AnimationAsset,int32 IndexInDatabase,const UPoseSearchDatabase * Database)
```

AST · строки 318–339

```
320 Если (ensure(IndexInDatabase >= 0 && Database))
322   Если (FTableCells* TableCells = Map.Find(Database))
324     Если (TableCells->IsValidIndex(IndexInDatabase))
326       Объявляет — FTableCell& TableCell = (*TableCells)[IndexInDatabase];
328       Вызывает DO_ENSURE_CONSISTENCY(CheckConsistency(TableCell.Column->GetChooser()))
330       Объявляет — FPoseSearchDatabaseAnimationAsset& DatabaseAnimationAsset = TableCell.Column->EditRowValue(TableCell.RowIndex).Data;
331       Записывает в DatabaseAnimationAsset значение AnimationAsset
333       Записывает в DatabaseAnimationAsset.AnimAsset значение GetReferencedObject(TableCell.Column->GetChooser(), TableCell.RowIndex)
335       Вызывает DO_ENSURE_CONSISTENCY(CheckConsistency(TableCell.Column->GetChooser()))
```

<a id="sym-85602"></a>

## UE::PoseSearch::FMapping::GetRowIndex

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 342 · function

```
int32 UE::PoseSearch::FMapping::GetRowIndex(int32 IndexInDatabase,const UPoseSearchDatabase * Database) const
```

AST · строки 342–356

```
344 Если (ensure(IndexInDatabase >= 0 && Database))
346   Если (const FTableCells* TableCells = Map.Find(Database))
348     Если (IndexInDatabase < TableCells->Num())
350       Возвращает (*TableCells)[IndexInDatabase].RowIndex
354 Вызывает ensure(false)
355 Возвращает INDEX_NONE
```

<a id="sym-85603"></a>

## UE::PoseSearch::FMapping::ApplyMappingToAllColumns

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 358 · function

```
void UE::PoseSearch::FMapping::ApplyMappingToAllColumns()
```

AST · строки 358–367

```
360 Перебор — for (TPair<UPoseSearchDatabase*, FTableCells>& Pair : Map)
362   Перебор — for (FTableCell& TableCell : Pair.Value)
364     Вызывает TableCell.Column->UpdateMapping(*this)
```

<a id="sym-85604"></a>

## UE::PoseSearch::FMapping::FindMapping

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 369 · function

```
FMapping * UE::PoseSearch::FMapping::FindMapping(UChooserTable * Chooser)
```

AST с фрагментами · строки 369–426

```
371 Если (Chooser)
373   Перебор — for (FInstancedStruct& ColumnData : Chooser->ColumnsStructs)
375     Если (FPoseSearchColumn* PoseSearchColumn = ColumnData.GetMutablePtr<FPoseSearchColumn>())
377       Возвращает &PoseSearchColumn->GetMapping()
381   Ветка препроцессора — #if WITH_EDITORONLY_DATA
382     Если (!Chooser->IsCookedData())
384       Цикл — for (int32 ResultIndex = 0; ResultIndex < Chooser->ResultsStructs.Num(); ++ResultIndex)
386         Если (!Chooser->IsRowDisabled(ResultIndex))
388           Если (const FNestedChooser* NestedChooser = Chooser->ResultsStructs[ResultIndex].GetPtr<FNestedChooser>())
390             Если (FMapping* Mapping = FindMapping(NestedChooser->Chooser))
392               Возвращает Mapping
398     Фрагмент с неоднозначным синтаксисом — else
401   Цикл — for (int32 ResultIndex = 0; ResultIndex < Chooser->CookedResults.Num(); ++ResultIndex)
403     Если (const FNestedChooser* NestedChooser = Chooser->CookedResults[ResultIndex].GetPtr<FNestedChooser>())
405       Если (FMapping* Mapping = FindMapping(NestedChooser->Chooser))
407         Возвращает Mapping
413   Если (Chooser->FallbackResult.IsValid())
415     Если (const FNestedChooser* NestedChooser = Chooser->FallbackResult.GetPtr<FNestedChooser>())
417       Если (FMapping* Mapping = FindMapping(NestedChooser->Chooser))
419         Возвращает Mapping
425 Возвращает nullptr
```

<a id="sym-85605"></a>

## FPoseSearchColumn::FPoseSearchColumn

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 429 · function

```
FPoseSearchColumn::FPoseSearchColumn(const FPoseSearchColumn & Other)
```

AST · строки 429–455

```
430 Инициализирует — : FChooserColumnBase(Other) , RowValues(Other.RowValues) , FallbackValue(Other.FallbackValue) , Chooser(Other.Chooser) // no need to copy Mapping since it has to be recomputed, because it holds references to Other.Chooser! , Mapping() , PoseReselectHistory(Other.PoseReselectHistory) , MaxNumberOfResults(Other.MaxNumberOfResults) , InterruptMode(Other.InterruptMode) , InputValue(Other.InputValue) , OutputStartTime(Other.OutputStartTime) , OutputMirror(Other.OutputMirror) , OutputForceBlendTo(Other.OutputForceBlendTo) , OutputCost(Other.OutputCost)
446 Вызывает ensure(Other.Chooser)
450 Перебор — for (FPoseSearchColumnRow& RowValue : RowValues)
452   Записывает в RowValue.Database значение nullptr
454 Записывает в FallbackValue.Database значение nullptr
```

<a id="sym-85606"></a>

## FPoseSearchColumn::operator =

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 457 · function

```
FPoseSearchColumn & FPoseSearchColumn::operator =(const FPoseSearchColumn & Other)
```

Границы Ctags · строки 457–465

```
459 Если (this != &Other)
461   Вызывает this->~FPoseSearchColumn()
462   Операция — new(this) FPoseSearchColumn(Other)
464 Возвращает *this
```

<a id="sym-85607"></a>

## FPoseSearchColumn::GetRowValue

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 467 · function

```
const FPoseSearchColumnRow & FPoseSearchColumn::GetRowValue(int32 RowIndex) const
```

Границы Ctags · строки 467–479

```
469 Объявляет — using namespace UE::PoseSearch;
470 Если (RowIndex == ChooserColumn_SpecialIndex_Fallback)
472   Возвращает FallbackValue
474 Если (RowValues.IsValidIndex(RowIndex))
476   Возвращает RowValues[RowIndex]
478 Возвращает FallbackValue
```

<a id="sym-85608"></a>

## FPoseSearchColumn::EditRowValue

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 481 · function

```
FPoseSearchColumnRow & FPoseSearchColumn::EditRowValue(int32 RowIndex)
```

Границы Ctags · строки 481–493

```
483 Объявляет — using namespace UE::PoseSearch;
484 Если (RowIndex == ChooserColumn_SpecialIndex_Fallback)
486   Возвращает FallbackValue
488 Если (ensure(RowValues.IsValidIndex(RowIndex)))
490   Возвращает RowValues[RowIndex]
492 Возвращает FallbackValue
```

<a id="sym-85609"></a>

## FPoseSearchColumn::PostLoad

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 495 · function

```
void FPoseSearchColumn::PostLoad()
```

AST · строки 495–569

```
497 Объявляет — using namespace UE::PoseSearch;
499 Ветка препроцессора — #if WITH_EDITORONLY_DATA
502   Если (InternalDatabase_DEPRECATED)
509     Вызывает ensure(!Chooser)
510     Записывает в Chooser значение Cast<UChooserTable>(InternalDatabase_DEPRECATED->GetOuter())
511     Вызывает ensure(Chooser)
513     Вызывает InternalDatabase_DEPRECATED->Modify()
514     Объявляет — const int32 NumRows = InternalDatabase_DEPRECATED->GetNumAnimationAssets() - 1;
515     Вызывает ensure(NumRows >= 0)
517     Вызывает RowValues.SetNum(NumRows)
518     Цикл — for (int32 RowIndex = 0; RowIndex < NumRows; ++RowIndex)
520       Если (const FPoseSearchDatabaseAnimationAsset* DatabaseAnimationAsset = InternalDatabase_DEPRECATED->GetDatabaseAnimationAsset(RowIndex + 1))
522         Если (DatabaseAnimationAsset->GetAnimationAsset())
524           Записывает в RowValues[RowIndex].Data значение *DatabaseAnimationAsset
525           Записывает в RowValues[RowIndex].Database значение InternalDatabase_DEPRECATED
527           Записывает в RowValues[RowIndex].Data.AnimAsset значение GetReferencedObject(Chooser, RowIndex)
532     Если (const FPoseSearchDatabaseAnimationAsset* DatabaseAnimationAsset = InternalDatabase_DEPRECATED->GetDatabaseAnimationAsset(0))
534       Если (DatabaseAnimationAsset->GetAnimationAsset())
536         Записывает в FallbackValue.Data значение *DatabaseAnimationAsset
537         Записывает в FallbackValue.Database значение InternalDatabase_DEPRECATED
539         Записывает в FallbackValue.Data.AnimAsset значение GetReferencedObject(Chooser, ChooserColumn_SpecialIndex_Fallback)
544     Объявляет — const int32 NumAnimationAssetsToRemove = InternalDatabase_DEPRECATED->GetNumAnimationAssets();
545     Цикл — for (int32 AnimationAssetIndex = NumAnimationAssetsToRemove - 1; AnimationAssetIndex >= 0; --AnimationAssetIndex)
547       Вызывает InternalDatabase_DEPRECATED->RemoveAnimationAssetAt(AnimationAssetIndex)
551     Объявляет — UChooserTable* RootChooser = Chooser->GetRootChooser();
552     Объявляет — const FName DatabaseName = *("PSD_" + Chooser->GetName());
553     Объявляет — const FName DatabaseUniqueName = MakeUniqueObjectName(RootChooser, UPoseSearchDatabase::StaticClass(), DatabaseName);
554     Вызывает InternalDatabase_DEPRECATED->Rename(*DatabaseUniqueName.ToString(), RootChooser)
555     Вызывает RootChooser->AddNestedObject(InternalDatabase_DEPRECATED)
557     Вызывает InternalDatabase_DEPRECATED->PostEditChange()
559     Записывает в InternalDatabase_DEPRECATED значение nullptr
563 Если (Chooser)
565   Вызывает FMapping(Chooser->GetRootChooser()).ApplyMappingToAllColumns()
568 Вызывает DO_ENSURE_CONSISTENCY(CheckConsistency(Chooser))
```

<a id="sym-85610"></a>

## FPoseSearchColumn::GetDatabase

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 571 · function

```
UPoseSearchDatabase * FPoseSearchColumn::GetDatabase(int32 RowIndex) const
```

AST · строки 571–576

```
573 Объявляет — UPoseSearchDatabase* Database = GetRowValue(RowIndex).Database;
574 Вызывает ensure(!Database || Database->GetOuter() == Chooser->GetRootChooser())
575 Возвращает Database
```

<a id="sym-85611"></a>

## FPoseSearchColumn::SwitchDatabase

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 579 · function

```
void FPoseSearchColumn::SwitchDatabase(UPoseSearchDatabase * NewDatabase,int32 RowIndex)
```

AST · строки 579–614

```
581 Объявляет — using namespace UE::PoseSearch;
583 Вызывает DO_ENSURE_CONSISTENCY(CheckConsistency(Chooser))
585 Объявляет — UChooserTable* RootChooser = Chooser->GetRootChooser();
586 Объявляет — TObjectPtr<UPoseSearchDatabase>& Database = EditRowValue(RowIndex).Database;
587 Вызывает ensure(!Database || Database->GetOuter() == RootChooser)
588 Вызывает ensure(!NewDatabase || NewDatabase->GetOuter() == RootChooser)
589 Если (Database != NewDatabase)
591   Если (Database)
593     Вызывает Database->Modify()
595   Если (NewDatabase)
597     Вызывает NewDatabase->Modify()
600   Записывает в Database значение NewDatabase
601   Вызывает FMapping(RootChooser).ApplyMappingToAllColumns()
603   Если (Database)
605     Вызывает Database->PostEditChange()
607   Если (NewDatabase)
609     Вызывает NewDatabase->PostEditChange()
613 Вызывает DO_ENSURE_CONSISTENCY(CheckConsistency(Chooser))
```

<a id="sym-85612"></a>

## FPoseSearchColumn::InsertAnimationAssetAt

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 616 · function

```
void FPoseSearchColumn::InsertAnimationAssetAt(const FPoseSearchDatabaseAnimationAsset & AnimationAsset,int32 AnimationAssetIndex,UChooserTable * Chooser,const UPoseSearchDatabase * Database)
```

AST · строки 616–623

```
620 Объявляет — using namespace UE::PoseSearch;
622 Вызывает DO_ENSURE_CONSISTENCY(CheckConsistency(Chooser))
```

<a id="sym-85613"></a>

## FPoseSearchColumn::RemoveAnimationAssetAt

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 625 · function

```
void FPoseSearchColumn::RemoveAnimationAssetAt(int32 AnimationAssetIndex,UChooserTable * Chooser,const UPoseSearchDatabase * Database)
```

AST · строки 625–632

```
629 Объявляет — using namespace UE::PoseSearch;
631 Вызывает DO_ENSURE_CONSISTENCY(CheckConsistency(Chooser))
```

<a id="sym-85614"></a>

## FPoseSearchColumn::SetAnimationAssetAt

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 634 · function

```
void FPoseSearchColumn::SetAnimationAssetAt(const FPoseSearchDatabaseAnimationAsset & AnimationAsset,int32 AnimationAssetIndex,UChooserTable * Chooser,const UPoseSearchDatabase * Database)
```

AST · строки 634–644

```
636 Объявляет — using namespace UE::PoseSearch;
637 Вызывает DO_ENSURE_CONSISTENCY(CheckConsistency(Chooser))
638 Если (FMapping* Mapping = FMapping::FindMapping(Chooser))
640   Вызывает ENSURE_MAPPING_VALIDATION(Mapping->Equals(FMapping(Chooser->GetRootChooser())))
641   Вызывает Mapping->SetAnimationAssetAt(AnimationAsset, AnimationAssetIndex, Database)
643 Вызывает DO_ENSURE_CONSISTENCY(CheckConsistency(Chooser))
```

<a id="sym-85615"></a>

## FPoseSearchColumn::GetDatabaseAnimationAsset

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 647 · function

```
const FPoseSearchDatabaseAnimationAsset * FPoseSearchColumn::GetDatabaseAnimationAsset(int32 AnimationAssetIndex,UChooserTable * Chooser,const UPoseSearchDatabase * Database)
```

AST · строки 647–657

```
649 Объявляет — using namespace UE::PoseSearch;
650 Вызывает DO_ENSURE_CONSISTENCY(CheckConsistency(Chooser))
651 Если (FMapping* Mapping = FMapping::FindMapping(Chooser))
653   Вызывает ENSURE_MAPPING_VALIDATION(Mapping->Equals(FMapping(Chooser->GetRootChooser())))
654   Возвращает Mapping->FindDatabaseAnimationAsset(AnimationAssetIndex, Database)
656 Возвращает nullptr
```

<a id="sym-85616"></a>

## FPoseSearchColumn::GetNumAnimationAssets

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 659 · function

```
int32 FPoseSearchColumn::GetNumAnimationAssets(UChooserTable * Chooser,const UPoseSearchDatabase * Database)
```

AST · строки 659–669

```
661 Объявляет — using namespace UE::PoseSearch;
662 Вызывает DO_ENSURE_CONSISTENCY(CheckConsistency(Chooser))
663 Если (FMapping* Mapping = FMapping::FindMapping(Chooser))
665   Вызывает ENSURE_MAPPING_VALIDATION(Mapping->Equals(FMapping(Chooser->GetRootChooser())))
666   Возвращает Mapping->GetNumIndexesInDatabase(Database)
668 Возвращает 0
```

<a id="sym-85617"></a>

## FPoseSearchColumn::UpdateMapping

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 671 · function

```
void FPoseSearchColumn::UpdateMapping(UE::PoseSearch::FMapping & NewMapping)
```

AST · строки 671–677

```
673 Объявляет — using namespace UE::PoseSearch;
674 Вызывает DO_ENSURE_CONSISTENCY(CheckConsistency(Chooser))
675 Записывает в Mapping значение NewMapping
676 Вызывает DO_ENSURE_CONSISTENCY(CheckConsistency(Chooser))
```

<a id="sym-85618"></a>

## FPoseSearchColumn::Filter

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 679 · function

```
void FPoseSearchColumn::Filter(FChooserEvaluationContext & Context,const FChooserIndexArray & IndexListIn,FChooserIndexArray & IndexListOut,TArrayView<uint8> ScratchArea) const
```

AST с фрагментами · строки 679–888

```
681 Объявляет — using namespace UE::PoseSearch;
683 Вызывает DO_ENSURE_CONSISTENCY(CheckConsistency(Chooser))
685 Вызывает ENSURE_MAPPING_VALIDATION(Mapping.Equals(FMapping(Chooser->GetRootChooser())))
687 Вызывает ensure(ScratchArea.Num() == GetScratchAreaSize())
689 Объявляет — FMemMark Mark(FMemStack::Get());
691 Объявляет — FPoseSearchColumnScratchArea* PoseSearchColumnScratchArea = reinterpret_cast<FPoseSearchColumnScratchArea*>(ScratchArea.begin());
692 Ветка препроцессора — #if DO_CHECK
693   Вызывает ensure(PoseSearchColumnScratchArea->DebugOwner == this)
694   Вызывает ensure(PoseSearchColumnScratchArea->SearchResults.IsEmpty())
697 Объявляет — FPoseHistoryReference PoseHistoryReference;
698 Если (const FChooserParameterPoseHistoryBase* PoseHistoryParameter = InputValue.GetPtr<FChooserParameterPoseHistoryBase>())
700   Объявляет — FPoseSearchHistory PoseSearchHistory;
701   Если (PoseHistoryParameter->GetValue(Context, PoseHistoryReference))
703     Записывает в PoseSearchColumnScratchArea->PoseHistory значение PoseHistoryReference.PoseHistory.Get()
705   Иначе
705     Если (PoseHistoryParameter->GetValue(Context, PoseSearchHistory))
708       Записывает в PoseSearchColumnScratchArea->PoseHistoryPtr значение MakeShareable(new FPoseHistory())
709       Записывает в PoseSearchColumnScratchArea->PoseHistoryPtr->EditPoseSearchHistory() значение MoveTemp(PoseSearchHistory)
710       Записывает в PoseSearchColumnScratchArea->PoseHistory значение PoseSearchColumnScratchArea->PoseHistoryPtr.Get()
714 Записывает в PoseSearchColumnScratchArea->ChooserPlayerSettings значение GetChooserPlayerSettings(Context)
715 Если (!PoseSearchColumnScratchArea->PoseHistory && PoseSearchColumnScratchArea->ChooserPlayerSettings && PoseSearchColumnScratchArea->ChooserPlayerSettings->AnimationUpdateContext)
717   Если (const FPoseHistoryProvider* PoseHistoryProvider = PoseSearchColumnScratchArea->ChooserPlayerSettings->AnimationUpdateContext->GetMessage<FPoseHistoryProvider>())
719     Записывает в PoseSearchColumnScratchArea->PoseHistory значение PoseHistoryProvider->GetPoseHistoryPtr()
723 Ветка препроцессора — #if WITH_EDITOR
724   Объявляет — TArray<FActiveColumnCost> TracedActiveColumnCosts;
727 Если (!PoseSearchColumnScratchArea->PoseHistory)
729   Вызывает UE_LOGF(LogPoseSearch, Error, "FPoseSearchColumn::Filter, missing IPoseHistory when filtering chooser table '%ls' with root '%ls'", *Chooser->GetName(), *Chooser->GetRootChooser()->GetName())
731 Иначе
733   Вызывает ensure(Chooser)
735   Объявляет — FStackDatabaseToAssetIndexes AssetIndexesToConsiderPerDatabase;
736   Перебор — for (const FChooserIndexArray::FIndexData& IndexData : IndexListIn)
738     Объявляет — const int32 RowIndex = IndexData.Index;
740     Если (UPoseSearchDatabase* Database = GetDatabase(RowIndex))
742       Объявляет — const int32 IndexInDatabase = Mapping.FindIndexInDatabase(RowIndex, this, Database);
743       Если (IndexInDatabase != INDEX_NONE)
745         Вызывает AssetIndexesToConsiderPerDatabase.FindOrAdd(Database).Add(IndexInDatabase)
750   Если (!AssetIndexesToConsiderPerDatabase.IsEmpty())
753     Объявляет — bool bRoleSet = false;
754     Объявляет — FRole Role = DefaultRole;
756     Объявляет — TArray<const UObject*> DatabasesToSearch;
757     Перебор — for (TPair<const UPoseSearchDatabase*, FStackAssetIndexes>& Pair : AssetIndexesToConsiderPerDatabase)
759       Если (Pair.Key->Schema)
761         Если (!bRoleSet)
763           Записывает в Role значение Pair.Key->Schema->GetDefaultRole()
764           Записывает в bRoleSet значение true
766         Ветка препроцессора — #if !NO_LOGGING
767           Объявляет — else if (Role != Pair.Key->Schema->GetDefaultRole())
769           Вызывает UE_LOGF(LogPoseSearch, Error, "FPoseSearchColumn::Filter inconsistent Roles across the databases referenced by chooser table '%ls' with root '%ls' (expected '%ls', found '%ls')", *Chooser->GetName(), *Chooser->GetRootChooser()->GetName(), *Role.ToString(), *Pair.Key->Schema->GetDefaultRole().ToString())
772         Вызывает DatabasesToSearch.Add(Pair.Key)
775     Вызывает DatabasesToSearch.Sort()
777     Объявляет — const FFloatInterval PoseJumpThresholdTime(0.f, 0.f);
778     Объявляет — FSearchContext SearchContext(0.f, PoseJumpThresholdTime, FPoseSearchEvent());
780     Вызывает SearchContext.AddRole(Role, &Context, PoseSearchColumnScratchArea->PoseHistory)
781     Вызывает SearchContext.SetAssetIndexesToConsiderPerDatabase(&AssetIndexesToConsiderPerDatabase)
783     Объявляет — FPoseSearchContinuingProperties ContinuingProperties;
784     Если (PoseSearchColumnScratchArea->ChooserPlayerSettings)
786       Записывает в ContinuingProperties.PlayingAsset значение PoseSearchColumnScratchArea->ChooserPlayerSettings->PlayingAsset
787       Записывает в ContinuingProperties.PlayingAssetAccumulatedTime значение PoseSearchColumnScratchArea->ChooserPlayerSettings->PlayingAssetAccumulatedTime
788       Записывает в ContinuingProperties.bIsPlayingAssetMirrored значение PoseSearchColumnScratchArea->ChooserPlayerSettings->bIsPlayingAssetMirrored
789       Записывает в ContinuingProperties.PlayingAssetBlendParameters значение PoseSearchColumnScratchArea->ChooserPlayerSettings->PlayingAssetBlendParameters
791       Объявляет — uint8 InterruptModeValue = 0;
792       Если (InterruptMode.IsValid() && InterruptMode.Get<FChooserParameterEnumBase>().GetValue(Context, InterruptModeValue))
794         Записывает в ContinuingProperties.InterruptMode значение (EPoseSearchInterruptMode)InterruptModeValue
798     Объявляет — FSearchResult BestSearchResult;
799     Если (MaxNumberOfResults == 1)
801       Объявляет — FSearchResults_Single SearchResults;
802       Вызывает UPoseSearchLibrary::MotionMatch(SearchContext, DatabasesToSearch, ContinuingProperties, SearchResults)
803       Ветка препроцессора — #if DO_CHECK
804         Вызывает SearchResults.IterateOverSearchResults([&AssetIndexesToConsiderPerDatabase](FSearchResult& SearchResult) { if (const FSearchIndexAsset* SearchIndexAsset = SearchResult.GetSearchIndexAsset()) { const FStackAssetIndexes* AssetIndexesToConsider = AssetIndexesToConsiderPerDatabase.Find(SearchResult.Database.Get()); ensure(AssetIndexesToConsider && AssetIndexesToConsider->Contains(SearchIndexAsset->GetSourceAssetIdx())); } return false; })
815       Записывает в BestSearchResult значение SearchResults.GetBestResult()
817       Если (const FSearchIndexAsset* SearchIndexAsset = BestSearchResult.GetSearchIndexAsset())
819         Объявляет — const int32 RowIndex = Mapping.GetRowIndex(SearchIndexAsset->GetSourceAssetIdx(), BestSearchResult.Database.Get());
820         Вызывает ensure(RowIndex >= 0)
821         Вызывает PoseSearchColumnScratchArea->SearchResults.Add(BestSearchResult)
822         Вызывает IndexListOut.Push({ static_cast<uint32>(RowIndex), BestSearchResult.PoseCost })
823         Ветка препроцессора — #if WITH_EDITOR
824           Вызывает TracedActiveColumnCosts.Add({ RowIndex, BestSearchResult.PoseCost })
828     Иначе
830       Объявляет — FSearchResults_AssetBests SearchResults;
831       Вызывает UPoseSearchLibrary::MotionMatch(SearchContext, DatabasesToSearch, ContinuingProperties, SearchResults)
832       Ветка препроцессора — #if DO_CHECK
833         Вызывает SearchResults.IterateOverSearchResults([&AssetIndexesToConsiderPerDatabase](FSearchResult& SearchResult) { if (const FSearchIndexAsset* SearchIndexAsset = SearchResult.GetSearchIndexAsset()) { const FStackAssetIndexes* AssetIndexesToConsider = AssetIndexesToConsiderPerDatabase.Find(SearchResult.Database.Get()); ensure(AssetIndexesToConsider && AssetIndexesToConsider->Contains(SearchIndexAsset->GetSourceAssetIdx())); } return false; })
844       Записывает в BestSearchResult значение SearchResults.GetBestResult()
845       Если (MaxNumberOfResults > 0)
848         Вызывает SearchResults.Shrink(MaxNumberOfResults)
851       Перебор — for (const FChooserIndexArray::FIndexData& IndexData : IndexListIn)
853         Объявляет — const uint32 RowIndex = IndexData.Index;
854         Если (UPoseSearchDatabase* Database = GetDatabase(RowIndex))
856           Объявляет — const int32 DatabaseAssetIndex = Mapping.FindIndexInDatabase(RowIndex, this, Database);
857           Если (const FSearchResult* FoundSearchResult = SearchResults.FindSearchResultFor(Database, DatabaseAssetIndex))
859             Вызывает PoseSearchColumnScratchArea->SearchResults.Add(*FoundSearchResult)
860             Вызывает IndexListOut.Push({ RowIndex, FoundSearchResult->PoseCost })
861             Ветка препроцессора — #if WITH_EDITOR
862               Вызывает TracedActiveColumnCosts.Add({ static_cast<int32>(RowIndex), FoundSearchResult->PoseCost })
871 Ветка препроцессора — #if WITH_EDITOR
873   Объявляет — FString DebugName;
874   Если (const FChooserParameterBase* ChooserParameterBase = InputValue.GetPtr<FChooserParameterBase>())
876     Записывает в DebugName значение ChooserParameterBase->GetDebugName()
878   Иначе
880     Записывает в DebugName значение "FPoseSearchColumn"
882   Вызывает TRACE_CHOOSER_VALUE(Context, ToCStr(DebugName), TracedActiveColumnCosts)
883   Если (Context.DebuggingInfo.bCurrentDebugTarget)
885     Записывает в ActiveColumnCosts значение TracedActiveColumnCosts
```

<a id="sym-85619"></a>

## FPoseSearchColumn::Filter::__anon5a68b13f0302

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 805 · function

```
FPoseSearchColumn::Filter::__anon5a68b13f0302(FSearchResult& SearchResult)
```

Лямбда AST · строки 805–812

```
804 Захват лямбды — [&AssetIndexesToConsiderPerDatabase]
806 Если (const FSearchIndexAsset* SearchIndexAsset = SearchResult.GetSearchIndexAsset())
808   Объявляет — const FStackAssetIndexes* AssetIndexesToConsider = AssetIndexesToConsiderPerDatabase.Find(SearchResult.Database.Get());
809   Вызывает ensure(AssetIndexesToConsider && AssetIndexesToConsider->Contains(SearchIndexAsset->GetSourceAssetIdx()))
811 Возвращает false
```

<a id="sym-85620"></a>

## FPoseSearchColumn::Filter::__anon5a68b13f0402

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 834 · function

```
FPoseSearchColumn::Filter::__anon5a68b13f0402(FSearchResult& SearchResult)
```

Лямбда AST · строки 834–841

```
833 Захват лямбды — [&AssetIndexesToConsiderPerDatabase]
835 Если (const FSearchIndexAsset* SearchIndexAsset = SearchResult.GetSearchIndexAsset())
837   Объявляет — const FStackAssetIndexes* AssetIndexesToConsider = AssetIndexesToConsiderPerDatabase.Find(SearchResult.Database.Get());
838   Вызывает ensure(AssetIndexesToConsider && AssetIndexesToConsider->Contains(SearchIndexAsset->GetSourceAssetIdx()))
840 Возвращает false
```

<a id="sym-85621"></a>

## FPoseSearchColumn::SetOutputs

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 891 · function

```
void FPoseSearchColumn::SetOutputs(FChooserEvaluationContext & Context,int RowIndex,TArrayView<uint8> ScratchArea) const
```

AST · строки 891–1035

```
893 Объявляет — using namespace UE::PoseSearch;
895 Вызывает DO_ENSURE_CONSISTENCY(CheckConsistency(Chooser))
897 Объявляет — FMemMark Mark(FMemStack::Get());
900 Объявляет — float CostValue = 100.f;
901 Объявляет — float StartTimeValue = 0.f;
902 Объявляет — bool bMirrorValue = false;
903 Объявляет — bool bForceBlendToValue = false;
905 Вызывает ensure(ScratchArea.Num() == GetScratchAreaSize())
906 Объявляет — FPoseSearchColumnScratchArea* PoseSearchColumnScratchArea = reinterpret_cast<FPoseSearchColumnScratchArea*>(ScratchArea.begin());
907 Ветка препроцессора — #if DO_CHECK
908   Вызывает ensure(PoseSearchColumnScratchArea->DebugOwner == this)
911 Объявляет — FSearchResult BestSearchResult;
912 Если (RowIndex == ChooserColumn_SpecialIndex_Fallback)
914   Если (PoseSearchColumnScratchArea->PoseHistory)
920     Объявляет — FStackDatabaseToAssetIndexes AssetIndexesToConsiderPerDatabase;
921     Если (UPoseSearchDatabase* Database = GetDatabase(RowIndex))
923       Объявляет — const int32 IndexInDatabase = Mapping.FindIndexInDatabase(RowIndex, this, Database);
925       Если (IndexInDatabase != INDEX_NONE && Database->GetAnimationAsset(IndexInDatabase))
927         Вызывает AssetIndexesToConsiderPerDatabase.Add(Database).Add(IndexInDatabase)
929         Объявляет — const FFloatInterval PoseJumpThresholdTime(0.f, 0.f);
930         Объявляет — const UObject* DatabasesToSearch[] = { Database };
931         Объявляет — FSearchContext SearchContext(0.f, PoseJumpThresholdTime, FPoseSearchEvent());
933         Объявляет — const FRole Role = Database->Schema ? Database->Schema->GetDefaultRole() : DefaultRole;
934         Вызывает SearchContext.AddRole(Role, &Context, PoseSearchColumnScratchArea->PoseHistory)
935         Вызывает SearchContext.SetAssetIndexesToConsiderPerDatabase(&AssetIndexesToConsiderPerDatabase)
937         Объявляет — FPoseSearchContinuingProperties ContinuingProperties;
938         Если (PoseSearchColumnScratchArea->ChooserPlayerSettings)
940           Записывает в ContinuingProperties.PlayingAsset значение PoseSearchColumnScratchArea->ChooserPlayerSettings->PlayingAsset
941           Записывает в ContinuingProperties.PlayingAssetAccumulatedTime значение PoseSearchColumnScratchArea->ChooserPlayerSettings->PlayingAssetAccumulatedTime
942           Записывает в ContinuingProperties.bIsPlayingAssetMirrored значение PoseSearchColumnScratchArea->ChooserPlayerSettings->bIsPlayingAssetMirrored
943           Записывает в ContinuingProperties.PlayingAssetBlendParameters значение PoseSearchColumnScratchArea->ChooserPlayerSettings->PlayingAssetBlendParameters
945           Объявляет — uint8 InterruptModeValue = 0;
946           Если (InterruptMode.IsValid() && InterruptMode.Get<FChooserParameterEnumBase>().GetValue(Context, InterruptModeValue))
948             Записывает в ContinuingProperties.InterruptMode значение (EPoseSearchInterruptMode)InterruptModeValue
952         Объявляет — FSearchResults_Single SearchResults;
953         Вызывает UPoseSearchLibrary::MotionMatch(SearchContext, DatabasesToSearch, ContinuingProperties, SearchResults)
954         Ветка препроцессора — #if DO_CHECK
955           Вызывает SearchResults.IterateOverSearchResults([&AssetIndexesToConsiderPerDatabase](FSearchResult& SearchResult) { if (const FSearchIndexAsset* SearchIndexAsset = SearchResult.GetSearchIndexAsset()) { const FStackAssetIndexes* AssetIndexesToConsider = AssetIndexesToConsiderPerDatabase.Find(SearchResult.Database.Get()); ensure(AssetIndexesToConsider && AssetIndexesToConsider->Contains(SearchIndexAsset->GetSourceAssetIdx())); } return false; })
965         Записывает в BestSearchResult значение SearchResults.GetBestResult()
966         Если (const FSearchIndexAsset* SearchIndexAsset = BestSearchResult.GetSearchIndexAsset())
968           Записывает в StartTimeValue значение BestSearchResult.GetAssetTime()
969           Записывает в CostValue значение BestSearchResult.PoseCost
970           Записывает в bMirrorValue значение SearchIndexAsset->IsMirrored()
971           Записывает в bForceBlendToValue значение !BestSearchResult.bIsContinuingPoseSearch
977 Иначе
979   Перебор — for (const FSearchResult& SearchResult : PoseSearchColumnScratchArea->SearchResults)
981     Если (const FSearchIndexAsset* SearchIndexAsset = SearchResult.GetSearchIndexAsset())
983       Объявляет — const int32 SearchResultRowIndex = Mapping.GetRowIndex(SearchIndexAsset->GetSourceAssetIdx(), SearchResult.Database.Get());
984       Вызывает ensure(SearchResultRowIndex >= 0)
986       Если (SearchResultRowIndex == RowIndex)
988         Записывает в StartTimeValue значение SearchResult.GetAssetTime()
989         Записывает в CostValue значение SearchResult.PoseCost
990         Записывает в bMirrorValue значение SearchIndexAsset->IsMirrored()
991         Записывает в bForceBlendToValue значение !SearchResult.bIsContinuingPoseSearch
993         Записывает в BestSearchResult значение SearchResult
994         Выходит из ближайшего цикла или switch — break;
1000 Если (PoseSearchColumnScratchArea->PoseHistory)
1002   Если (const FPoseIndicesHistory* PoseIndicesHistory = PoseSearchColumnScratchArea->PoseHistory->GetPoseIndicesHistory())
1005     Объявляет — float DeltaTime = FiniteDelta;
1006     Если (const UAnimInstance* AnimInstance = Cast<UAnimInstance>(GetAnimContext(&Context)))
1008       Записывает в DeltaTime значение AnimInstance->GetDeltaSeconds()
1012     Вызывает const_cast<FPoseIndicesHistory*>(PoseIndicesHistory)->Update(BestSearchResult, DeltaTime, PoseReselectHistory)
1016 Если (const FChooserParameterFloatBase* StartTime = OutputStartTime.GetPtr<FChooserParameterFloatBase>())
1018   Вызывает StartTime->SetValue(Context, StartTimeValue)
1021 Если (const FChooserParameterFloatBase* Cost = OutputCost.GetPtr<FChooserParameterFloatBase>())
1023   Вызывает Cost->SetValue(Context, CostValue)
1026 Если (const FChooserParameterBoolBase* Mirror = OutputMirror.GetPtr<FChooserParameterBoolBase>())
1028   Вызывает Mirror->SetValue(Context, bMirrorValue)
1031 Если (const FChooserParameterBoolBase* ForceBlendTo = OutputForceBlendTo.GetPtr<FChooserParameterBoolBase>())
1033   Вызывает ForceBlendTo->SetValue(Context, bForceBlendToValue)
```

<a id="sym-85622"></a>

## FPoseSearchColumn::SetOutputs::__anon5a68b13f0502

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 956 · function

```
FPoseSearchColumn::SetOutputs::__anon5a68b13f0502(FSearchResult& SearchResult)
```

Лямбда AST · строки 956–963

```
955 Захват лямбды — [&AssetIndexesToConsiderPerDatabase]
957 Если (const FSearchIndexAsset* SearchIndexAsset = SearchResult.GetSearchIndexAsset())
959   Объявляет — const FStackAssetIndexes* AssetIndexesToConsider = AssetIndexesToConsiderPerDatabase.Find(SearchResult.Database.Get());
960   Вызывает ensure(AssetIndexesToConsider && AssetIndexesToConsider->Contains(SearchIndexAsset->GetSourceAssetIdx()))
962 Возвращает false
```

<a id="sym-85623"></a>

## FPoseSearchColumn::GetScratchAreaSize

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 1037 · function

```
int32 FPoseSearchColumn::GetScratchAreaSize() const
```

Возвращает результат sizeof с аргументами UE::PoseSearch::FPoseSearchColumnScratchArea. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1037–1040

```
1039 Возвращает sizeof(UE::PoseSearch::FPoseSearchColumnScratchArea)
```

<a id="sym-85624"></a>

## FPoseSearchColumn::InitializeScratchArea

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 1042 · function

```
void FPoseSearchColumn::InitializeScratchArea(TArrayView<uint8> ScratchArea) const
```

AST · строки 1042–1051

```
1044 Объявляет — using namespace UE::PoseSearch;
1046 Вызывает ensure(ScratchArea.Num() == GetScratchAreaSize())
1047 Объявляет — FPoseSearchColumnScratchArea* PoseSearchColumnScratchArea = new(ScratchArea.begin()) FPoseSearchColumnScratchArea();
1048 Ветка препроцессора — #if DO_CHECK
1049   Записывает в PoseSearchColumnScratchArea->DebugOwner значение this
```

<a id="sym-85625"></a>

## FPoseSearchColumn::DeinitializeScratchArea

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 1053 · function

```
void FPoseSearchColumn::DeinitializeScratchArea(TArrayView<uint8> ScratchArea) const
```

AST · строки 1053–1063

```
1055 Объявляет — using namespace UE::PoseSearch;
1057 Вызывает ensure(ScratchArea.Num() == GetScratchAreaSize())
1058 Объявляет — FPoseSearchColumnScratchArea* PoseSearchColumnScratchArea = reinterpret_cast<FPoseSearchColumnScratchArea*>(ScratchArea.begin());
1059 Ветка препроцессора — #if DO_CHECK
1060   Вызывает ensure(PoseSearchColumnScratchArea->DebugOwner == this)
1062 Вызывает PoseSearchColumnScratchArea->~FPoseSearchColumnScratchArea()
```

<a id="sym-85626"></a>

## FPoseSearchColumn::Initialize

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 1066 · function

```
void FPoseSearchColumn::Initialize(UChooserTable * OuterChooser)
```

AST · строки 1066–1083

```
1068 Объявляет — using namespace UE::PoseSearch;
1070 Вызывает ensure(OuterChooser)
1071 Вызывает FChooserColumnBase::Initialize(OuterChooser)
1075 Если (Chooser && Chooser != OuterChooser)
1077   Вызывает RowValues.Reset()
1078   Записывает в FallbackValue значение FPoseSearchColumnRow()
1081 Записывает в Chooser значение OuterChooser
1082 Вызывает FMapping(Chooser->GetRootChooser()).ApplyMappingToAllColumns()
```

<a id="sym-85627"></a>

## FPoseSearchColumn::EditorTestFilter

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 1085 · function

```
bool FPoseSearchColumn::EditorTestFilter(int32 RowIndex) const
```

AST · строки 1085–1097

```
1087 Объявляет — using namespace UE::PoseSearch;
1089 Перебор — for (FActiveColumnCost& ActiveColumnCost : ActiveColumnCosts)
1091   Если (ActiveColumnCost.RowIndex == RowIndex)
1093     Возвращает true
1096 Возвращает false
```

<a id="sym-85628"></a>

## FPoseSearchColumn::EditorTestCost

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 1099 · function

```
float FPoseSearchColumn::EditorTestCost(int32 RowIndex) const
```

AST · строки 1099–1111

```
1101 Объявляет — using namespace UE::PoseSearch;
1103 Перебор — for (FActiveColumnCost& ActiveColumnCost : ActiveColumnCosts)
1105   Если (ActiveColumnCost.RowIndex == RowIndex)
1107     Возвращает ActiveColumnCost.RowCost
1110 Возвращает 0.f
```

<a id="sym-85629"></a>

## FPoseSearchColumn::SetTestValue

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 1113 · function

```
void FPoseSearchColumn::SetTestValue(TArrayView<const uint8> Value)
```

AST · строки 1113–1117

```
1115 Объявляет — FMemoryReaderView Reader(Value);
1116 Операция — Reader << ActiveColumnCosts
```

<a id="sym-85630"></a>

## FPoseSearchColumn::AddToDetails

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 1119 · function

```
void FPoseSearchColumn::AddToDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

AST · строки 1119–1147

```
1121 Объявляет — using namespace UE::PoseSearch;
1123 Вызывает DO_ENSURE_CONSISTENCY(CheckConsistency(Chooser))
1125 Вызывает ensure(Chooser)
1126 Объявляет — FText DisplayName = NSLOCTEXT("PoseSearchColumn","Pose Search", "Pose Search");
1127 Объявляет — FName PropertyName("RowData", ColumnIndex);
1128 Объявляет — FPropertyBagPropertyDesc PropertyDesc(PropertyName, EPropertyBagPropertyType::Struct, FPoseSearchColumnRowReflection::StaticStruct());
1129 Вызывает PropertyDesc.MetaData.Add(FPropertyBagPropertyDescMetaData("DisplayName", DisplayName.ToString()))
1130 Вызывает PropertyBag.AddProperties({PropertyDesc})
1132 Объявляет — const FPoseSearchColumnRow& RowValue = GetRowValue(RowIndex);
1133 Если (!ensure(GetReferencedObject(Chooser, RowIndex) == RowValue.Data.AnimAsset))
1135   Вызывает UE_LOGF(LogPoseSearch, Error, "FPoseSearchColumn::AddToDetails - Mismatch between chooser table '%ls' with root '%ls' and Database '%ls' for row %d", *Chooser->GetName(), *Chooser->GetRootChooser()->GetName(), *GetNameSafe(RowValue.Database), RowIndex)
1138 Объявляет — FPoseSearchColumnRowReflection RowReflection;
1139 Записывает в static_cast<FPoseSearchColumnRow&>(RowReflection) значение RowValue
1140 Записывает в RowReflection.RootChooser значение Chooser->GetRootChooser()
1142 Вызывает ensure(!RowReflection.Database || RowReflection.Database->GetOuter() == Chooser->GetRootChooser())
1144 Вызывает PropertyBag.SetValueStruct(PropertyName, RowReflection)
1146 Вызывает DO_ENSURE_CONSISTENCY(CheckConsistency(Chooser))
```

<a id="sym-85631"></a>

## FPoseSearchColumn::SetFromDetails

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 1149 · function

```
void FPoseSearchColumn::SetFromDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

AST · строки 1149–1178

```
1151 Объявляет — using namespace UE::PoseSearch;
1153 Вызывает DO_ENSURE_CONSISTENCY(CheckConsistency(Chooser))
1155 Вызывает ensure(Chooser)
1156 Объявляет — FName PropertyName("RowData", ColumnIndex);
1157 Объявляет — TValueOrError<FStructView, EPropertyBagResult> Result = PropertyBag.GetValueStruct(PropertyName, FPoseSearchColumnRowReflection::StaticStruct());
1158 Если (FStructView* StructView = Result.TryGetValue())
1160   Объявляет — const FPoseSearchColumnRowReflection& RowReflection = StructView->Get<FPoseSearchColumnRowReflection>();
1161   Объявляет — FPoseSearchColumnRow RowReflectionBase = static_cast<const FPoseSearchColumnRow&>(RowReflection);
1162   Записывает в RowReflectionBase.Data.AnimAsset значение GetReferencedObject(GetChooser(), RowIndex)
1164   Объявляет — FPoseSearchColumnRow& RowValue = EditRowValue(RowIndex);
1166   Вызывает ensure(!RowReflectionBase.Database || RowReflectionBase.Database->GetOuter() == Chooser->GetRootChooser())
1168   Если (RowValue != RowReflectionBase)
1170     Вызывает Chooser->Modify()
1171     Записывает в RowValue значение RowReflectionBase
1172     Вызывает FMapping(Chooser->GetRootChooser()).ApplyMappingToAllColumns()
1173     Вызывает Chooser->PostEditChange()
1177 Вызывает DO_ENSURE_CONSISTENCY(CheckConsistency(Chooser))
```

<a id="sym-85632"></a>

## FPoseSearchColumn::ReplaceReferences

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 1180 · function

```
void FPoseSearchColumn::ReplaceReferences(UObject * ReferenceToReplace,UObject * ReplaceWith)
```

AST · строки 1180–1257

```
1182 Объявляет — using namespace UE::PoseSearch;
1183 Вызывает ensure(Chooser)
1185 Вызывает DO_ENSURE_CONSISTENCY(CheckConsistency(Chooser))
1187 Объявляет — TArray<UChooserTable*, TInlineAllocator<2>> ModifiedChoosers;
1189 Если (ReferenceToReplace && ReferenceToReplace != ReplaceWith)
1191   Если (UPoseSearchDatabase* DatabaseToReplace = Cast<UPoseSearchDatabase>(ReferenceToReplace))
1193     Объявляет — UPoseSearchDatabase* DatabaseReplaceWith = Cast<UPoseSearchDatabase>(ReplaceWith);
1194     Если (ReplaceWith && !DatabaseReplaceWith)
1196       Вызывает UE_LOGF(LogPoseSearch, Error, "FPoseSearchColumn::ReplaceReferences, mismatch between ReferenceToReplace and ReplaceWith")
1198     Иначе
1200       Вызывает ensure(!DatabaseReplaceWith || DatabaseReplaceWith->GetOuter() == Chooser->GetRootChooser())
1202       Перебор — for (FPoseSearchColumnRow& RowValue : RowValues)
1204         Если (RowValue.Database == DatabaseToReplace)
1206           Если (!ModifiedChoosers.Contains(Chooser))
1208             Вызывает ModifiedChoosers.Add(Chooser)
1209             Вызывает Chooser->Modify()
1211           Записывает в RowValue.Database значение DatabaseReplaceWith
1215       Если (FallbackValue.Database == DatabaseToReplace)
1217         Если (!ModifiedChoosers.Contains(Chooser))
1219           Вызывает ModifiedChoosers.Add(Chooser)
1220           Вызывает Chooser->Modify()
1222         Записывает в FallbackValue.Database значение DatabaseReplaceWith
1226   Иначе
1226     Если (UChooserTable* ChooserToReplace = Cast<UChooserTable>(ReferenceToReplace))
1228       Объявляет — UChooserTable* ChooserToReplaceWith = Cast<UChooserTable>(ReplaceWith);
1229       Если (ReplaceWith && !ChooserToReplaceWith)
1231         Вызывает UE_LOGF(LogPoseSearch, Error, "FPoseSearchColumn::ReplaceReferences, mismatch between ReferenceToReplace and ReplaceWith")
1233       Иначе
1233         Если (ChooserToReplace == Chooser)
1235           Если (!ModifiedChoosers.Contains(Chooser))
1237             Вызывает ModifiedChoosers.Add(Chooser)
1238             Вызывает Chooser->Modify()
1240           Если (!ModifiedChoosers.Contains(ChooserToReplaceWith))
1242             Вызывает ModifiedChoosers.Add(ChooserToReplaceWith)
1243             Вызывает ChooserToReplaceWith->Modify()
1245           Записывает в Chooser значение ChooserToReplaceWith
1250 Перебор — for (UChooserTable* ModifiedChooser : ModifiedChoosers)
1252   Вызывает FMapping(ModifiedChooser->GetRootChooser()).ApplyMappingToAllColumns()
1253   Вызывает ModifiedChooser->PostEditChange()
1256 Вызывает DO_ENSURE_CONSISTENCY(CheckConsistency(Chooser))
```

<a id="sym-85633"></a>

## FPoseSearchColumn::RowValuesPropertyName

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 1259 · function

```
FName FPoseSearchColumn::RowValuesPropertyName()
```

AST · строки 1259–1262

```
1261 Возвращает "RowValues"
```

<a id="sym-85634"></a>

## FPoseSearchColumn::SetNumRows

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 1264 · function

```
void FPoseSearchColumn::SetNumRows(int32 NumRows)
```

AST · строки 1264–1283

```
1266 Объявляет — using namespace UE::PoseSearch;
1267 Вызывает DO_ENSURE_CONSISTENCY(CheckConsistency(Chooser))
1269 Если (NumRows <= RowValues.Num())
1271   Вызывает RowValues.SetNum(NumRows)
1273 Иначе
1275   Цикл с условием — while (RowValues.Num() < NumRows)
1277     Вызывает RowValues.Add(FPoseSearchColumnRow())
1280 Вызывает FMapping(Chooser->GetRootChooser()).ApplyMappingToAllColumns()
1282 Вызывает DO_ENSURE_CONSISTENCY(CheckConsistency(Chooser))
```

<a id="sym-85635"></a>

## FPoseSearchColumn::InsertRows

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 1285 · function

```
void FPoseSearchColumn::InsertRows(int Index,int Count)
```

AST · строки 1285–1297

```
1287 Объявляет — using namespace UE::PoseSearch;
1288 Вызывает DO_ENSURE_CONSISTENCY(CheckConsistency(Chooser))
1290 Цикл — for (int i=0;i<Count;i++)
1292   Вызывает RowValues.Insert(FPoseSearchColumnRow(), Index)
1294 Вызывает FMapping(Chooser->GetRootChooser()).ApplyMappingToAllColumns()
1296 Вызывает DO_ENSURE_CONSISTENCY(CheckConsistency(Chooser))
```

<a id="sym-85636"></a>

## FPoseSearchColumn::DeleteRows

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 1299 · function

```
void FPoseSearchColumn::DeleteRows(TArrayView<int> RowIndices)
```

AST · строки 1299–1314

```
1301 Объявляет — using namespace UE::PoseSearch;
1302 Вызывает DO_ENSURE_CONSISTENCY(CheckConsistency(Chooser))
1304 Перебор — for(int32 Index : RowIndices)
1306   Если (RowValues.IsValidIndex(Index))
1308     Вызывает RowValues.RemoveAt(Index)
1311 Вызывает FMapping(Chooser->GetRootChooser()).ApplyMappingToAllColumns()
1313 Вызывает DO_ENSURE_CONSISTENCY(CheckConsistency(Chooser))
```

<a id="sym-85637"></a>

## FPoseSearchColumn::MoveRow

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 1316 · function

```
void FPoseSearchColumn::MoveRow(int SourceRowIndex,int TargetRowIndex)
```

AST · строки 1316–1331

```
1318 Объявляет — using namespace UE::PoseSearch;
1319 Вызывает DO_ENSURE_CONSISTENCY(CheckConsistency(Chooser))
1321 Объявляет — FPoseSearchColumnRow RowData = RowValues[SourceRowIndex];
1322 Вызывает RowValues.RemoveAt(SourceRowIndex)
1323 Если (SourceRowIndex < TargetRowIndex)
1325   Операция — TargetRowIndex--
1327 Вызывает RowValues.Insert(RowData, TargetRowIndex)
1328 Вызывает FMapping(Chooser->GetRootChooser()).ApplyMappingToAllColumns()
1330 Вызывает DO_ENSURE_CONSISTENCY(CheckConsistency(Chooser))
```

<a id="sym-85638"></a>

## FPoseSearchColumn::CopyRow

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 1333 · function

```
void FPoseSearchColumn::CopyRow(FChooserColumnBase & SourceColumn,int SourceRowIndex,int TargetRowIndex)
```

AST · строки 1333–1430

```
1335 Объявляет — using namespace UE::PoseSearch;
1337 Объявляет — const FPoseSearchColumn& SourcePoseSearchColumn = static_cast<FPoseSearchColumn&>(SourceColumn);
1338 Вызывает ensure(Chooser && SourcePoseSearchColumn.Chooser)
1339 Объявляет — UChooserTable* RootChooser = Chooser->GetRootChooser();
1340 Вызывает ensure(RootChooser)
1342 Если (&SourcePoseSearchColumn == this && SourceRowIndex == TargetRowIndex)
1344   Вызывает DO_ENSURE_CONSISTENCY(CheckConsistency(Chooser))
1345   Завершает вызов без значения
1348 Вызывает DO_ENSURE_CONSISTENCY(CheckConsistency(Chooser))
1349 Вызывает DO_ENSURE_CONSISTENCY(CheckConsistency(SourcePoseSearchColumn.GetChooser()))
1351 Объявляет — const bool bSameRootChooser = RootChooser == SourcePoseSearchColumn.Chooser->GetRootChooser();
1352 Объявляет — const FPoseSearchColumnRow& SourceRow = SourcePoseSearchColumn.GetRowValue(SourceRowIndex);
1353 Если (SourceRow.Database)
1355   Вызывает ensure(SourceRow.Database->GetOuter() == SourcePoseSearchColumn.Chooser->GetRootChooser())
1356   Вызывает SourceRow.Database->Modify()
1359 Объявляет — FPoseSearchColumnRow& TargetRow = EditRowValue(TargetRowIndex);
1360 Записывает в TargetRow значение SourceRow
1362 Записывает в TargetRow.Data.AnimAsset значение GetReferencedObject(Chooser, TargetRowIndex)
1364 Объявляет — bool bPerformDatabasePostLoad = false;
1365 Объявляет — bool bPerformPostEditChange = false;
1366 Объявляет — UPoseSearchDatabase* NewTargetDatabase = nullptr;
1367 Если (!bSameRootChooser && SourceRow.Database)
1369   Объявляет — FString SourceDatabasePlainName = SourceRow.Database->GetFName().GetPlainNameString();
1370   Перебор — for (UObject* NestedObject : RootChooser->NestedObjects)
1372     Если (UPoseSearchDatabase* Database = Cast<UPoseSearchDatabase>(NestedObject))
1374       Если (SourceRow.Database->Schema == Database->Schema)
1376         Объявляет — FString DatabasePlainName = Database->GetFName().GetPlainNameString();
1377         Если (SourceDatabasePlainName == DatabasePlainName)
1380           Записывает в NewTargetDatabase значение Database
1381           Записывает в bPerformPostEditChange значение true
1382           Вызывает NewTargetDatabase->Modify()
1383           Выходит из ближайшего цикла или switch — break;
1389   Если (!NewTargetDatabase)
1391     Объявляет — const FName NewTargetDatabaseUniqueName = MakeUniqueObjectName(RootChooser, UPoseSearchDatabase::StaticClass(), SourceRow.Database->GetFName());
1392     Объявляет — FObjectDuplicationParameters Parameters = InitStaticDuplicateObjectParams(SourceRow.Database, RootChooser, NewTargetDatabaseUniqueName);
1395     Записывает в Parameters.bSkipPostLoad значение true
1396     Записывает в bPerformDatabasePostLoad значение true
1397     Записывает в NewTargetDatabase значение static_cast<UPoseSearchDatabase*>(StaticDuplicateObjectEx(Parameters))
1399     Вызывает RootChooser->Modify()
1400     Вызывает RootChooser->AddNestedObject(NewTargetDatabase)
1401     Вызывает RootChooser->PostEditChange()
1404   Записывает в RowValues[TargetRowIndex].Database значение NewTargetDatabase
1407 Вызывает ensure(!GetRowValue(TargetRowIndex).Database || GetRowValue(TargetRowIndex).Database->GetOuter() == Chooser->GetRootChooser())
1409 Вызывает FMapping(Chooser->GetRootChooser()).ApplyMappingToAllColumns()
1411 Если (bPerformDatabasePostLoad)
1413   Вызывает check(NewTargetDatabase)
1414   Вызывает NewTargetDatabase->ConditionalPostLoad()
1417 Если (bPerformPostEditChange)
1419   Вызывает check(NewTargetDatabase)
1420   Вызывает NewTargetDatabase->PostEditChange()
1423 Если (SourceRow.Database)
1425   Вызывает SourceRow.Database->PostEditChange()
1428 Вызывает DO_ENSURE_CONSISTENCY(CheckConsistency(Chooser))
1429 Вызывает DO_ENSURE_CONSISTENCY(CheckConsistency(SourcePoseSearchColumn.GetChooser()))
```

<a id="sym-85639"></a>

## FPoseSearchColumn::CopyFallback

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 1432 · function

```
void FPoseSearchColumn::CopyFallback(FChooserColumnBase & SourceColumn)
```

Передаёт управление CopyRow с аргументами SourceColumn, ChooserColumn_SpecialIndex_Fallback, ChooserColumn_SpecialIndex_Fallback. Сам вызов записан как отдельная инструкция.

AST · строки 1432–1435

```
1434 Вызывает CopyRow(SourceColumn, ChooserColumn_SpecialIndex_Fallback, ChooserColumn_SpecialIndex_Fallback)
```

<a id="sym-85640"></a>

## FPoseSearchColumn::AutoPopulate

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 1437 · function

```
void FPoseSearchColumn::AutoPopulate(int32 RowIndex,UObject * OutputObject)
```

AST · строки 1437–1447

```
1439 Объявляет — using namespace UE::PoseSearch;
1440 Вызывает DO_ENSURE_CONSISTENCY(CheckConsistency(Chooser))
1441 Объявляет — FPoseSearchColumnRow& RowValue = EditRowValue(RowIndex);
1442 Если (OutputObject != RowValue.Data.AnimAsset)
1444   Записывает в RowValue.Data.AnimAsset значение OutputObject
1446 Вызывает DO_ENSURE_CONSISTENCY(CheckConsistency(Chooser))
```

<a id="sym-85641"></a>

## FPoseSearchColumn::GetInputBaseType

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 1449 · function

```
UScriptStruct * FPoseSearchColumn::GetInputBaseType() const
```

Возвращает результат FPoseHistoryContextProperty::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1449–1452

```
1451 Возвращает FPoseHistoryContextProperty::StaticStruct()
```

<a id="sym-85642"></a>

## FPoseSearchColumn::GetInputType

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 1454 · function

```
const UScriptStruct * FPoseSearchColumn::GetInputType() const
```

AST · строки 1454–1457

```
1456 Возвращает InputValue.IsValid() ? InputValue.GetScriptStruct() : nullptr
```

<a id="sym-85643"></a>

## FPoseSearchColumn::GetInputValuePtr

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 1459 · function

```
FInstancedStruct * FPoseSearchColumn::GetInputValuePtr()
```

Применяет унарный оператор & к InputValue и возвращает результат.

AST · строки 1459–1462

```
1461 Возвращает &InputValue
```

<a id="sym-85644"></a>

## FPoseSearchColumn::SetInputType

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 1464 · function

```
void FPoseSearchColumn::SetInputType(const UScriptStruct * Type)
```

Передаёт управление InputValue.InitializeAs с аргументами Type. Сам вызов записан как отдельная инструкция.

AST · строки 1464–1467

```
1466 Вызывает InputValue.InitializeAs(Type)
```

<a id="sym-85645"></a>

## FPoseSearchColumn::GetInputValue

Plugins/Animation/PoseSearch/Source/Runtime/Private/Chooser/PoseSearchChooserColumn.cpp, строка 1471 · function

```
FChooserParameterBase * FPoseSearchColumn::GetInputValue()
```

AST · строки 1471–1474

```
1473 Возвращает InputValue.GetMutablePtr<FChooserParameterBase>()
```

<a id="sym-85646"></a>

## UE::PoseSearch::FKDTreeImplementation::operator ==

Plugins/Animation/PoseSearch/Source/Runtime/Private/KDTree.cpp, строка 37 · function

```
bool UE::PoseSearch::FKDTreeImplementation::operator ==(const FKDTreeImplementation & Other) const
```

AST · строки 37–87

```
39 Если (m_size != Other.m_size)
41   Возвращает false
44 Если (dim != Other.dim)
46   Возвращает false
49 Объявляет — const AccessorType RootBBoxSize = root_bbox.size();
50 Если (RootBBoxSize != Other.root_bbox.size())
52   Возвращает false
55 Цикл — for (AccessorType Index = 0; Index < RootBBoxSize; ++Index)
57   Объявляет — const Interval& ThisInterval = root_bbox[Index];
58   Объявляет — const Interval& OtherInterval = Other.root_bbox[Index];
60   Если (ThisInterval.high != OtherInterval.high)
62     Возвращает false
65   Если (ThisInterval.low != OtherInterval.low)
67     Возвращает false
71 Если (m_leaf_max_size != Other.m_leaf_max_size)
73   Возвращает false
76 Если (vAcc != Other.vAcc)
78   Возвращает false
81 Если (!CompareNodes(root_node, Other.root_node))
83   Возвращает false
86 Возвращает true
```

<a id="sym-85647"></a>

## UE::PoseSearch::FKDTreeImplementation::CompareNodes

Plugins/Animation/PoseSearch/Source/Runtime/Private/KDTree.cpp, строка 90 · function

```
bool UE::PoseSearch::FKDTreeImplementation::CompareNodes(const NodePtr & NodeA,const NodePtr & NodeB)
```

AST · строки 90–154

```
92 Объявляет — const bool bAnyNodeAChild1 = NodeA->child1 != nullptr;
93 Объявляет — const bool bAnyNodeBChild1 = NodeB->child1 != nullptr;
94 Если (bAnyNodeAChild1 != bAnyNodeBChild1)
96   Возвращает false
99 Объявляет — const bool bAnyNodeAChild2 = NodeA->child2 != nullptr;
100 Объявляет — const bool bAnyNodeBChild2 = NodeB->child2 != nullptr;
101 Если (bAnyNodeAChild2 != bAnyNodeBChild2)
103   Возвращает false
106 Объявляет — const bool bIsLeafNode = !bAnyNodeAChild1 && !bAnyNodeAChild2;
107 Если (bIsLeafNode)
109   Если (NodeA->node_type.lr.left != NodeB->node_type.lr.left)
111     Возвращает false
114   Если (NodeA->node_type.lr.right != NodeB->node_type.lr.right)
116     Возвращает false
119 Иначе
121   Если (NodeA->node_type.sub.divfeat != NodeB->node_type.sub.divfeat)
123     Возвращает false
126   Если (NodeA->node_type.sub.divhigh != NodeB->node_type.sub.divhigh)
128     Возвращает false
131   Если (NodeA->node_type.sub.divlow != NodeB->node_type.sub.divlow)
133     Возвращает false
137 Если (bAnyNodeAChild1)
139   Если (!CompareNodes(NodeA->child1, NodeB->child1))
141     Возвращает false
145 Если (bAnyNodeAChild2)
147   Если (!CompareNodes(NodeA->child2, NodeB->child2))
149     Возвращает false
153 Возвращает true
```

<a id="sym-85648"></a>

## UE::PoseSearch::FKDTree::FKDTree

Plugins/Animation/PoseSearch/Source/Runtime/Private/KDTree.cpp, строка 158 · function

```
UE::PoseSearch::FKDTree::FKDTree(AccessorType Count,AccessorType Dim,const float * Data,AccessorType MaxLeafSize,bool bUseRecursiveDivideTree)
```

AST · строки 158–176

```
163 Инициализирует — : DataSource(Count, Dim, Data) , KDTreeImplementation(nullptr)
166 Ветка препроцессора — #if UE_POSE_SEARCH_USE_NANOFLANN
167   Если (Count > 0 && Dim > 0 && Data)
169     Ветка препроцессора — #if UE_POSE_SEARCH_ENABLE_ITERATIVE_KDTREE_CONSTRUCTION_VALIDATION
170       Записывает в DataSource.bUseRecursiveDivideTree значение bUseRecursiveDivideTree
173     Записывает в KDTreeImplementation значение new FKDTreeImplementation(Dim, DataSource, nanoflann::KDTreeSingleIndexAdaptorParams(MaxLeafSize))
```

<a id="sym-85649"></a>

## UE::PoseSearch::FKDTree::FKDTree

Plugins/Animation/PoseSearch/Source/Runtime/Private/KDTree.cpp, строка 178 · function

```
UE::PoseSearch::FKDTree::FKDTree()
```

AST · строки 178–182

```
179 Инициализирует — : DataSource(0, 0, nullptr) , KDTreeImplementation(nullptr)
181 Пустое тело функции.
```

<a id="sym-85650"></a>

## UE::PoseSearch::FKDTree::~FKDTree

Plugins/Animation/PoseSearch/Source/Runtime/Private/KDTree.cpp, строка 184 · function

```
UE::PoseSearch::FKDTree::~FKDTree()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 184–187

```
186 Вызывает Reset()
```

<a id="sym-85651"></a>

## UE::PoseSearch::CopySubTree

Plugins/Animation/PoseSearch/Source/Runtime/Private/KDTree.cpp, строка 190 · function

```
void UE::PoseSearch::CopySubTree(FKDTree & KDTree,FKDTreeImplementation::NodePtr & ThisNode,const FKDTreeImplementation::NodePtr & OtherNode)
```

AST · строки 190–215

```
192 Вызывает check(KDTree.KDTreeImplementation)
194 Записывает в ThisNode значение KDTree.KDTreeImplementation->pool.template allocate<FKDTreeImplementation::Node>()
196 Записывает в ThisNode->node_type значение OtherNode->node_type
198 Если (OtherNode->child1 != nullptr)
200   Вызывает CopySubTree(KDTree, ThisNode->child1, OtherNode->child1)
202 Иначе
204   Записывает в ThisNode->child1 значение nullptr
207 Если (OtherNode->child2 != nullptr)
209   Вызывает CopySubTree(KDTree, ThisNode->child2, OtherNode->child2)
211 Иначе
213   Записывает в ThisNode->child2 значение nullptr
```

<a id="sym-85652"></a>

## UE::PoseSearch::FKDTree::FKDTree

Plugins/Animation/PoseSearch/Source/Runtime/Private/KDTree.cpp, строка 219 · function

```
UE::PoseSearch::FKDTree::FKDTree(const FKDTree & Other)
```

AST · строки 219–263

```
220 Инициализирует — : DataSource() , KDTreeImplementation(nullptr)
223 Ветка препроцессора — #if UE_POSE_SEARCH_USE_NANOFLANN
224   Если (this != &Other && Other.KDTreeImplementation)
226     Записывает в KDTreeImplementation значение new FKDTreeImplementation(0, DataSource, nanoflann::KDTreeSingleIndexAdaptorParams(0))
228     Записывает в DataSource значение Other.DataSource
230     Вызывает check(Other.KDTreeImplementation->m_size <= AccessorTypeMax)
231     Записывает в KDTreeImplementation->m_size значение Other.KDTreeImplementation->m_size
233     Если (KDTreeImplementation->m_size > 0)
235       Записывает в KDTreeImplementation->dim значение Other.KDTreeImplementation->dim
237       Вызывает check(Other.KDTreeImplementation->root_bbox.size() <= AccessorTypeMax)
238       Объявляет — const AccessorType root_bbox_size = Other.KDTreeImplementation->root_bbox.size();
239       Вызывает KDTreeImplementation->root_bbox.resize(root_bbox_size)
241       Цикл — for (AccessorType i = 0; i < root_bbox_size; ++i)
243         Записывает в KDTreeImplementation->root_bbox[i] значение Other.KDTreeImplementation->root_bbox[i]
246       Вызывает check(Other.KDTreeImplementation->m_leaf_max_size <= AccessorTypeMax)
247       Объявляет — const AccessorType KDTreeLeafMaxSize = Other.KDTreeImplementation->m_leaf_max_size;
248       Записывает в KDTreeImplementation->m_leaf_max_size значение KDTreeLeafMaxSize
250       Вызывает check(Other.KDTreeImplementation->vAcc.size() <= AccessorTypeMax)
251       Объявляет — const AccessorType VAccSize = Other.KDTreeImplementation->vAcc.size();
252       Вызывает KDTreeImplementation->vAcc.resize(VAccSize)
254       Цикл — for (AccessorType i = 0; i < VAccSize; ++i)
256         Записывает в KDTreeImplementation->vAcc[i] значение Other.KDTreeImplementation->vAcc[i]
259       Вызывает CopySubTree(*this, KDTreeImplementation->root_node, Other.KDTreeImplementation->root_node)
```

<a id="sym-85653"></a>

## UE::PoseSearch::FKDTree::FKDTree

Plugins/Animation/PoseSearch/Source/Runtime/Private/KDTree.cpp, строка 265 · function

```
UE::PoseSearch::FKDTree::FKDTree(FKDTree && Other)
```

AST · строки 265–314

```
266 Инициализирует — : DataSource() , KDTreeImplementation(nullptr)
269 Ветка препроцессора — #if UE_POSE_SEARCH_USE_NANOFLANN
270   Если (this != &Other)
272     Если (Other.KDTreeImplementation)
274       Записывает в KDTreeImplementation значение new FKDTreeImplementation(0, DataSource, nanoflann::KDTreeSingleIndexAdaptorParams(0))
276       Записывает в DataSource значение MoveTemp(Other.DataSource)
278       Вызывает check(Other.KDTreeImplementation->m_size <= AccessorTypeMax)
279       Записывает в KDTreeImplementation->m_size значение Other.KDTreeImplementation->m_size
281       Если (KDTreeImplementation->m_size > 0)
283         Записывает в KDTreeImplementation->dim значение Other.KDTreeImplementation->dim
285         Вызывает check(Other.KDTreeImplementation->root_bbox.size() <= AccessorTypeMax)
286         Объявляет — const AccessorType root_bbox_size = Other.KDTreeImplementation->root_bbox.size();
287         Вызывает KDTreeImplementation->root_bbox.resize(root_bbox_size)
289         Цикл — for (AccessorType i = 0; i < root_bbox_size; ++i)
291           Записывает в KDTreeImplementation->root_bbox[i] значение Other.KDTreeImplementation->root_bbox[i]
294         Вызывает check(Other.KDTreeImplementation->m_leaf_max_size <= AccessorTypeMax)
295         Объявляет — const AccessorType KDTreeLeafMaxSize = Other.KDTreeImplementation->m_leaf_max_size;
296         Записывает в KDTreeImplementation->m_leaf_max_size значение KDTreeLeafMaxSize
298         Вызывает check(Other.KDTreeImplementation->vAcc.size() <= AccessorTypeMax)
299         Объявляет — const AccessorType VAccSize = Other.KDTreeImplementation->vAcc.size();
300         Вызывает KDTreeImplementation->vAcc.resize(VAccSize)
302         Цикл — for (AccessorType i = 0; i < VAccSize; ++i)
304           Записывает в KDTreeImplementation->vAcc[i] значение Other.KDTreeImplementation->vAcc[i]
307         Вызывает CopySubTree(*this, KDTreeImplementation->root_node, Other.KDTreeImplementation->root_node)
311     Вызывает Other.Reset()
```

<a id="sym-85654"></a>

## UE::PoseSearch::FKDTree::operator =

Plugins/Animation/PoseSearch/Source/Runtime/Private/KDTree.cpp, строка 316 · function

```
FKDTree & UE::PoseSearch::FKDTree::operator =(const FKDTree & Other)
```

Границы Ctags · строки 316–324

```
318 Если (this != &Other)
320   Вызывает this->~FKDTree()
321   Операция — new(this) FKDTree(Other)
323 Возвращает *this
```

<a id="sym-85655"></a>

## UE::PoseSearch::FKDTree::operator =

Plugins/Animation/PoseSearch/Source/Runtime/Private/KDTree.cpp, строка 326 · function

```
FKDTree & UE::PoseSearch::FKDTree::operator =(FKDTree && Other)
```

Границы Ctags · строки 326–334

```
328 Если (this != &Other)
330   Вызывает this->~FKDTree()
331   Операция — new(this) FKDTree(MoveTemp(Other))
333 Возвращает *this
```

<a id="sym-85656"></a>

## UE::PoseSearch::FKDTree::operator ==

Plugins/Animation/PoseSearch/Source/Runtime/Private/KDTree.cpp, строка 336 · function

```
bool UE::PoseSearch::FKDTree::operator ==(const FKDTree & Other) const
```

AST · строки 336–361

```
338 Объявляет — const bool bAnyImpl = KDTreeImplementation != nullptr;
339 Объявляет — const bool bAnyOtherImpl = Other.KDTreeImplementation != nullptr;
340 Если (bAnyImpl != bAnyOtherImpl)
342   Возвращает false
345 Ветка препроцессора — #if UE_POSE_SEARCH_USE_NANOFLANN
346   Если (bAnyImpl && bAnyOtherImpl)
348     Если (*KDTreeImplementation != *Other.KDTreeImplementation)
350       Возвращает false
355 Если (DataSource != Other.DataSource)
357   Возвращает false
360 Возвращает true
```

<a id="sym-85657"></a>

## UE::PoseSearch::FKDTree::Reset

Plugins/Animation/PoseSearch/Source/Runtime/Private/KDTree.cpp, строка 363 · function

```
void UE::PoseSearch::FKDTree::Reset()
```

AST · строки 363–370

```
365 Ветка препроцессора — #if UE_POSE_SEARCH_USE_NANOFLANN
366   Операция — delete KDTreeImplementation
367   Записывает в KDTreeImplementation значение nullptr
369 Записывает в DataSource значение FDataSource()
```

<a id="sym-85658"></a>

## UE::PoseSearch::FKDTree::Construct

Plugins/Animation/PoseSearch/Source/Runtime/Private/KDTree.cpp, строка 372 · function

```
void UE::PoseSearch::FKDTree::Construct(AccessorType Count,AccessorType Dim,const float * Data,AccessorType MaxLeafSize)
```

AST · строки 372–384

```
374 Вызывает this->~FKDTree()
375 Операция — new(this) FKDTree(Count, Dim, Data, MaxLeafSize)
377 Ветка препроцессора — #if UE_POSE_SEARCH_ENABLE_ITERATIVE_KDTREE_CONSTRUCTION_VALIDATION
378   Если (GVarMotionMatchTestIterativeKDTreeConstruction)
380     Объявляет — const FKDTree ConstructedRecursively(Count, Dim, Data, MaxLeafSize, true);
381     Вызывает ensure(*this == ConstructedRecursively)
```

<a id="sym-85659"></a>

## UE::PoseSearch::FindNeighborsInternal

Plugins/Animation/PoseSearch/Source/Runtime/Private/KDTree.cpp, строка 387 · function

```
int32 UE::PoseSearch::FindNeighborsInternal(FKDTreeImplementation * KDTreeImplementation,RESULTSET & Result,TConstArrayView<float> Query)
```

AST · строки 387–412

```
389 Ветка препроцессора — #if UE_POSE_SEARCH_USE_NANOFLANN
391   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FKDTree_FindNeighbors)
393   Если (KDTreeImplementation)
395     Вызывает check(Query.GetData() && Query.Num() == KDTreeImplementation->dim && KDTreeImplementation->root_node)
397     Объявляет — const nanoflann::SearchParams SearchParams( 32, // Ignored parameter (Kept for compatibility with the FLANN interface). 0.f, // search for eps-approximate neighbours (default: 0) false);
401     Вызывает KDTreeImplementation->findNeighbors(Result, Query.GetData(), SearchParams)
402     Возвращает Result.Num()
404   Возвращает 0
406   Ветка препроцессора — #else // UE_POSE_SEARCH_USE_NANOFLANN
408     Вызывает checkNoEntry()
409     Возвращает 0
```

<a id="sym-85660"></a>

## UE::PoseSearch::FKDTree::FindNeighbors

Plugins/Animation/PoseSearch/Source/Runtime/Private/KDTree.cpp, строка 414 · function

```
int32 UE::PoseSearch::FKDTree::FindNeighbors(FKNNResultSet & Result,TConstArrayView<float> Query) const
```

Возвращает результат FindNeighborsInternal с аргументами KDTreeImplementation, Result, Query. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 414–417

```
416 Возвращает FindNeighborsInternal(KDTreeImplementation, Result, Query)
```

<a id="sym-85661"></a>

## UE::PoseSearch::FKDTree::FindNeighbors

Plugins/Animation/PoseSearch/Source/Runtime/Private/KDTree.cpp, строка 419 · function

```
int32 UE::PoseSearch::FKDTree::FindNeighbors(FFilteredKNNResultSet & Result,TConstArrayView<float> Query) const
```

Возвращает результат FindNeighborsInternal с аргументами KDTreeImplementation, Result, Query. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 419–422

```
421 Возвращает FindNeighborsInternal(KDTreeImplementation, Result, Query)
```

<a id="sym-85662"></a>

## UE::PoseSearch::FKDTree::FindNeighbors

Plugins/Animation/PoseSearch/Source/Runtime/Private/KDTree.cpp, строка 424 · function

```
int32 UE::PoseSearch::FKDTree::FindNeighbors(FRadiusResultSet & Result,TConstArrayView<float> Query) const
```

Возвращает результат FindNeighborsInternal с аргументами KDTreeImplementation, Result, Query. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 424–427

```
426 Возвращает FindNeighborsInternal(KDTreeImplementation, Result, Query)
```

<a id="sym-85663"></a>

## UE::PoseSearch::FKDTree::FindNeighbors

Plugins/Animation/PoseSearch/Source/Runtime/Private/KDTree.cpp, строка 429 · function

```
int32 UE::PoseSearch::FKDTree::FindNeighbors(FKNNMaxHeapResultSet & Result,TConstArrayView<float> Query) const
```

Возвращает результат FindNeighborsInternal с аргументами KDTreeImplementation, Result, Query. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 429–432

```
431 Возвращает FindNeighborsInternal(KDTreeImplementation, Result, Query)
```

<a id="sym-85664"></a>

## UE::PoseSearch::FKDTree::FindNeighbors

Plugins/Animation/PoseSearch/Source/Runtime/Private/KDTree.cpp, строка 434 · function

```
int32 UE::PoseSearch::FKDTree::FindNeighbors(FFilteredKNNMaxHeapResultSet & Result,TConstArrayView<float> Query) const
```

Возвращает результат FindNeighborsInternal с аргументами KDTreeImplementation, Result, Query. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 434–437

```
436 Возвращает FindNeighborsInternal(KDTreeImplementation, Result, Query)
```

<a id="sym-85665"></a>

## UE::PoseSearch::FKDTree::FindNeighbors

Plugins/Animation/PoseSearch/Source/Runtime/Private/KDTree.cpp, строка 439 · function

```
int32 UE::PoseSearch::FKDTree::FindNeighbors(FRadiusMaxHeapResultSet & Result,TConstArrayView<float> Query) const
```

Возвращает результат FindNeighborsInternal с аргументами KDTreeImplementation, Result, Query. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 439–442

```
441 Возвращает FindNeighborsInternal(KDTreeImplementation, Result, Query)
```

<a id="sym-85666"></a>

## UE::PoseSearch::FKDTree::GetAllocatedSize

Plugins/Animation/PoseSearch/Source/Runtime/Private/KDTree.cpp, строка 444 · function

```
SIZE_T UE::PoseSearch::FKDTree::GetAllocatedSize() const
```

AST · строки 444–457

```
446 Объявляет — SIZE_T AllocatedSize = sizeof(FKDTree);
448 Ветка препроцессора — #if UE_POSE_SEARCH_USE_NANOFLANN
449   Если (KDTreeImplementation)
451     Обновляет AllocatedSize операцией += с sizeof(FKDTreeImplementation)
452     Обновляет AllocatedSize операцией += с KDTreeImplementation->usedMemory(*KDTreeImplementation)
456 Возвращает AllocatedSize
```

<a id="sym-85667"></a>

## UE::PoseSearch::SerializeSubTree

Plugins/Animation/PoseSearch/Source/Runtime/Private/KDTree.cpp, строка 460 · function

```
FArchive & UE::PoseSearch::SerializeSubTree(FArchive & Ar,FKDTree & KDTree,FKDTreeImplementation::NodePtr & KDTreeNode)
```

Границы Ctags · строки 460–516

```
462 Вызывает check(KDTree.KDTreeImplementation)
464 Если (Ar.IsLoading())
466   Записывает в KDTreeNode значение KDTree.KDTreeImplementation->pool.template allocate<FKDTreeImplementation::Node>()
468   Вызывает FMemory::Memzero(KDTreeNode, sizeof(FKDTreeImplementation::Node))
471 Объявляет — bool bAnyNodeChild1 = KDTreeNode->child1 != nullptr;
472 Объявляет — bool bAnyNodeChild2 = KDTreeNode->child2 != nullptr;
473 Операция — Ar << bAnyNodeChild1
474 Операция — Ar << bAnyNodeChild2
476 Объявляет — const bool bIsLeafNode = !bAnyNodeChild1 && !bAnyNodeChild2;
477 Если (bIsLeafNode)
479   Вызывает check(KDTreeNode->node_type.lr.left <= AccessorTypeMax)
480   Вызывает check(KDTreeNode->node_type.lr.right <= AccessorTypeMax)
482   Объявляет — AccessorType OffsetLeft = KDTreeNode->node_type.lr.left;
483   Объявляет — AccessorType OffsetRight = KDTreeNode->node_type.lr.right;
485   Операция — Ar << OffsetLeft
486   Операция — Ar << OffsetRight
488   Записывает в KDTreeNode->node_type.lr.left значение OffsetLeft
489   Записывает в KDTreeNode->node_type.lr.right значение OffsetRight
491 Иначе
493   Операция — Ar << KDTreeNode->node_type.sub.divfeat
494   Операция — Ar << KDTreeNode->node_type.sub.divhigh
495   Операция — Ar << KDTreeNode->node_type.sub.divlow
498 Если (bAnyNodeChild1)
500   Вызывает SerializeSubTree(Ar, KDTree, KDTreeNode->child1)
502 Иначе
502   Если (Ar.IsLoading())
504     Записывает в KDTreeNode->child1 значение nullptr
507 Если (bAnyNodeChild2)
509   Вызывает SerializeSubTree(Ar, KDTree, KDTreeNode->child2)
511 Иначе
511   Если (Ar.IsLoading())
513     Записывает в KDTreeNode->child2 значение nullptr
515 Возвращает Ar
```

<a id="sym-85668"></a>

## UE::PoseSearch::Serialize

Plugins/Animation/PoseSearch/Source/Runtime/Private/KDTree.cpp, строка 520 · function

```
FArchive & UE::PoseSearch::Serialize(FArchive & Ar,FKDTree & KDTree,const float * KDTreeData)
```

Границы Ctags · строки 520–583

```
522 Ветка препроцессора — #if UE_POSE_SEARCH_USE_NANOFLANN
523   Вызывает check(!KDTree.KDTreeImplementation || KDTree.KDTreeImplementation->m_size <= AccessorTypeMax)
525   Объявляет — AccessorType KDTreeSize = KDTree.KDTreeImplementation ? KDTree.KDTreeImplementation->m_size : 0;
527   Операция — Ar << KDTreeSize
529   Если (KDTreeSize > 0)
531     Если (Ar.IsLoading() && !KDTree.KDTreeImplementation)
533       Записывает в KDTree.KDTreeImplementation значение new FKDTreeImplementation(0, KDTree.DataSource, nanoflann::KDTreeSingleIndexAdaptorParams(0))
536     Записывает в KDTree.KDTreeImplementation->m_size значение KDTreeSize
538     Операция — Ar << KDTree.KDTreeImplementation->dim
540     Объявляет — AccessorType root_bbox_size = KDTree.KDTreeImplementation->root_bbox.size();
541     Вызывает check(KDTree.KDTreeImplementation->root_bbox.size() <= AccessorTypeMax)
542     Операция — Ar << root_bbox_size
544     Если (Ar.IsLoading())
546       Записывает в KDTree.DataSource.Data значение KDTreeData
547       Записывает в KDTree.DataSource.PointDim значение KDTree.KDTreeImplementation->dim
548       Записывает в KDTree.DataSource.PointCount значение KDTree.KDTreeImplementation->m_size
550       Вызывает KDTree.KDTreeImplementation->root_bbox.resize(root_bbox_size)
553     Перебор — for (FKDTreeImplementation::Interval& el : KDTree.KDTreeImplementation->root_bbox)
555       Вызывает Ar.Serialize(&el, sizeof(FKDTreeImplementation::Interval))
558     Вызывает check(KDTree.KDTreeImplementation->m_leaf_max_size <= AccessorTypeMax)
559     Объявляет — AccessorType KDTreeLeafMaxSize = KDTree.KDTreeImplementation->m_leaf_max_size;
560     Операция — Ar << KDTreeLeafMaxSize
561     Записывает в KDTree.KDTreeImplementation->m_leaf_max_size значение KDTreeLeafMaxSize
563     Вызывает check(KDTree.KDTreeImplementation->vAcc.size() <= AccessorTypeMax)
564     Объявляет — AccessorType VAccSize = KDTree.KDTreeImplementation->vAcc.size();
565     Операция — Ar << VAccSize
566     Если (Ar.IsLoading())
568       Вызывает KDTree.KDTreeImplementation->vAcc.resize(VAccSize)
570     Перебор — for (AccessorType& el : KDTree.KDTreeImplementation->vAcc)
572       Операция — Ar << el
574     Вызывает SerializeSubTree(Ar, KDTree, KDTree.KDTreeImplementation->root_node)
576   Иначе
576     Если (Ar.IsLoading())
578       Вызывает KDTree.Reset()
582 Возвращает Ar
```

<a id="sym-85669"></a>

## nanoflann::UE::PoseSearch::FKDTreeKDTreeBaseClass::divideTree

Plugins/Animation/PoseSearch/Source/Runtime/Private/KDTree.cpp, строка 615 · function

```
UE::PoseSearch::FKDTreeKDTreeBaseClass::NodePtr nanoflann::UE::PoseSearch::FKDTreeKDTreeBaseClass::divideTree(UE::PoseSearch::FKDTreeImplementationBase & obj,const Offset left,const Offset right,BoundingBox & bbox)
```

Границы Ctags · строки 615–815

```
621 Ветка препроцессора — #if UE_POSE_SEARCH_ENABLE_ITERATIVE_KDTREE_CONSTRUCTION_VALIDATION
622   Если (obj.dataset.bUseRecursiveDivideTree)
624     Объявляет — NodePtr node = obj.pool.template allocate<Node>();
627     Если ((right - left) <= static_cast<Offset>(obj.m_leaf_max_size))
629       Записывает в node->child1 значение node->child2 = nullptr
630       Записывает в node->node_type.lr.left значение left
631       Записывает в node->node_type.lr.right значение right
633       Цикл — for (Dimension i = 0; i < obj.dim; ++i)
635         Записывает в bbox[i].low значение dataset_get(obj, obj.vAcc[left], i)
636         Записывает в bbox[i].high значение dataset_get(obj, obj.vAcc[left], i)
638       Цикл — for (Offset k = left + 1; k < right; ++k)
640         Цикл — for (Dimension i = 0; i < obj.dim; ++i)
642           Если (bbox[i].low > dataset_get(obj, obj.vAcc[k], i))
642             Записывает в bbox[i].low значение dataset_get(obj, obj.vAcc[k], i)
643           Если (bbox[i].high < dataset_get(obj, obj.vAcc[k], i))
643             Записывает в bbox[i].high значение dataset_get(obj, obj.vAcc[k], i)
647     Иначе
649       Объявляет — Offset idx;
650       Объявляет — Dimension cutfeat;
651       Объявляет — DistanceType cutval;
652       Вызывает middleSplit_(obj, left, right - left, idx, cutfeat, cutval, bbox)
654       Записывает в node->node_type.sub.divfeat значение cutfeat
656       Объявляет — BoundingBox left_bbox(bbox);
657       Записывает в left_bbox[cutfeat].high значение cutval
658       Записывает в node->child1 значение divideTree(obj, left, left + idx, left_bbox)
660       Объявляет — BoundingBox right_bbox(bbox);
661       Записывает в right_bbox[cutfeat].low значение cutval
662       Записывает в node->child2 значение divideTree(obj, left + idx, right, right_bbox)
664       Записывает в node->node_type.sub.divlow значение left_bbox[cutfeat].high
665       Записывает в node->node_type.sub.divhigh значение right_bbox[cutfeat].low
667       Цикл — for (Dimension i = 0; i < obj.dim; ++i)
669         Записывает в bbox[i].low значение std::min(left_bbox[i].low, right_bbox[i].low)
670         Записывает в bbox[i].high значение std::max(left_bbox[i].high, right_bbox[i].high)
674     Возвращает node
678 Операция — struct Frame { enum class Kind : uint8_t { Build, Merge } kind; // ---- Build fields ---- Offset left = 0; Offset right = 0; NodePtr* result = nullptr; // write the NodePtr for this subtree here BoundingBox in_bbox; // working/input bbox consumed by middleSplit_ BoundingBox* out_bbox = nullptr; // write the actual subtree bbox here when done // ---- Merge fields ---- NodePtr node = nullptr; Dimension cutfeat = 0; BoundingBox left_bbox; // left child writes its actual bbox here BoundingBox right_bbox; // right child writes its actual bbox here BoundingBox* merge_out = nullptr; // propagate merged bbox to grandparent }
697 Объявляет — NodePtr root_result = nullptr;
698 Объявляет — std::deque<Frame> stack;
702 Объявляет — Frame f;
703 Записывает в f.kind значение Frame::Kind::Build
704 Записывает в f.left значение left
705 Записывает в f.right значение right
706 Записывает в f.result значение &root_result
707 Записывает в f.in_bbox значение bbox
708 Записывает в f.out_bbox значение &bbox
709 Вызывает stack.push_back(std::move(f))
712 Цикл с условием — while (!stack.empty())
715   Объявляет — Frame frame = std::move(stack.back());
716   Вызывает stack.pop_back()
718   Если (frame.kind == Frame::Kind::Build)
720     Объявляет — NodePtr node = obj.pool.template allocate<Node>();
722     Если ((frame.right - frame.left) <= static_cast<Offset>(obj.m_leaf_max_size))
725       Записывает в node->child1 значение node->child2 = nullptr
726       Записывает в node->node_type.lr.left значение frame.left
727       Записывает в node->node_type.lr.right значение frame.right
730       Цикл — for (Dimension i = 0; i < obj.dim; ++i)
732         Записывает в frame.in_bbox[i].low значение dataset_get(obj, obj.vAcc[frame.left], i)
733         Записывает в frame.in_bbox[i].high значение dataset_get(obj, obj.vAcc[frame.left], i)
735       Цикл — for (Offset k = frame.left + 1; k < frame.right; ++k)
737         Цикл — for (Dimension i = 0; i < obj.dim; ++i)
739           Объявляет — const ElementType val = dataset_get(obj, obj.vAcc[k], i);
740           Если (frame.in_bbox[i].low > val)
740             Записывает в frame.in_bbox[i].low значение val
741           Если (frame.in_bbox[i].high < val)
741             Записывает в frame.in_bbox[i].high значение val
745       Записывает в *frame.result значение node
746       Записывает в *frame.out_bbox значение frame.in_bbox
748     Иначе
751       Объявляет — Offset idx;
752       Объявляет — Dimension cutfeat;
753       Объявляет — DistanceType cutval;
754       Вызывает middleSplit_(obj, frame.left, frame.right - frame.left, idx, cutfeat, cutval, frame.in_bbox)
756       Записывает в node->node_type.sub.divfeat значение cutfeat
757       Записывает в *frame.result значение node
762       Объявляет — Frame mf;
763       Записывает в mf.kind значение Frame::Kind::Merge
764       Записывает в mf.node значение node
765       Записывает в mf.cutfeat значение cutfeat
766       Записывает в mf.left_bbox значение frame.in_bbox
766       Записывает в mf.left_bbox[cutfeat].high значение cutval
767       Записывает в mf.right_bbox значение frame.in_bbox
767       Записывает в mf.right_bbox[cutfeat].low значение cutval
768       Записывает в mf.merge_out значение frame.out_bbox
769       Вызывает stack.push_back(std::move(mf))
774       Объявляет — Frame& mf_ref = stack.back();
778       Объявляет — Frame rf;
779       Записывает в rf.kind значение Frame::Kind::Build
780       Записывает в rf.left значение frame.left + idx
781       Записывает в rf.right значение frame.right
782       Записывает в rf.result значение &node->child2
783       Записывает в rf.in_bbox значение mf_ref.right_bbox
784       Записывает в rf.out_bbox значение &mf_ref.right_bbox
785       Вызывает stack.push_back(std::move(rf))
790       Объявляет — Frame lf;
791       Записывает в lf.kind значение Frame::Kind::Build
792       Записывает в lf.left значение frame.left
793       Записывает в lf.right значение frame.left + idx
794       Записывает в lf.result значение &node->child1
795       Записывает в lf.in_bbox значение mf_ref.left_bbox
796       Записывает в lf.out_bbox значение &mf_ref.left_bbox
797       Вызывает stack.push_back(std::move(lf))
801   Иначе
803     Записывает в frame.node->node_type.sub.divlow значение frame.left_bbox[frame.cutfeat].high
804     Записывает в frame.node->node_type.sub.divhigh значение frame.right_bbox[frame.cutfeat].low
806     Цикл — for (Dimension i = 0; i < obj.dim; ++i)
808       Записывает в (*frame.merge_out)[i].low значение std::min(frame.left_bbox[i].low, frame.right_bbox[i].low)
809       Записывает в (*frame.merge_out)[i].high значение std::max(frame.left_bbox[i].high, frame.right_bbox[i].high)
814 Возвращает root_result
```

<a id="sym-85670"></a>

## FMotionMatchingBlueprintBlendSettings::FMotionMatchingBlueprintBlendSettings

Plugins/Animation/PoseSearch/Source/Runtime/Private/MotionMatchingAnimNodeLibrary.cpp, строка 11 · function

```
FMotionMatchingBlueprintBlendSettings::FMotionMatchingBlueprintBlendSettings()
```

AST · строки 11–17

```
12 Инициализирует — : BlendTime(0.2f) , BlendProfile(nullptr) , BlendOption(UE::Anim::DefaultBlendOption) , bUseInertialBlend(false)
16 Пустое тело функции.
```

<a id="sym-85671"></a>

## FMotionMatchingBlueprintBlendSettings::Serialize

Plugins/Animation/PoseSearch/Source/Runtime/Private/MotionMatchingAnimNodeLibrary.cpp, строка 19 · function

```
bool FMotionMatchingBlueprintBlendSettings::Serialize(FArchive & Ar)
```

AST · строки 19–33

```
21 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
22 Если (Ar.IsLoading() && Ar.IsSerializingDefaults())
24   Объявляет — const int32 CustomVersion = Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID);
25   Если (CustomVersion < FFortniteMainBranchObjectVersion::ChangeDefaultAlphaBlendType)
28     Записывает в BlendOption значение EAlphaBlendOption::Linear
32 Возвращает false
```

<a id="sym-85672"></a>

## FMotionMatchingBlueprintBlendSettings::Serialize

Plugins/Animation/PoseSearch/Source/Runtime/Private/MotionMatchingAnimNodeLibrary.cpp, строка 35 · function

```
bool FMotionMatchingBlueprintBlendSettings::Serialize(FStructuredArchive::FSlot Slot)
```

AST · строки 35–50

```
37 Объявляет — FArchive& Ar = Slot.GetUnderlyingArchive();
38 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
40 Если (Ar.IsLoading() && Ar.IsSerializingDefaults())
42   Объявляет — const int32 CustomVersion = Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID);
43   Если (CustomVersion < FFortniteMainBranchObjectVersion::ChangeDefaultAlphaBlendType)
46     Записывает в BlendOption значение EAlphaBlendOption::Linear
49 Возвращает false
```

<a id="sym-85673"></a>

## UMotionMatchingAnimNodeLibrary::ConvertToMotionMatchingNode

Plugins/Animation/PoseSearch/Source/Runtime/Private/MotionMatchingAnimNodeLibrary.cpp, строка 52 · function

```
FMotionMatchingAnimNodeReference UMotionMatchingAnimNodeLibrary::ConvertToMotionMatchingNode(const FAnimNodeReference & Node,EAnimNodeReferenceConversionResult & Result)
```

AST · строки 52–55

```
54 Возвращает FAnimNodeReference::ConvertToType<FMotionMatchingAnimNodeReference>(Node, Result)
```

<a id="sym-85674"></a>

## UMotionMatchingAnimNodeLibrary::GetMotionMatchingSearchResult

Plugins/Animation/PoseSearch/Source/Runtime/Private/MotionMatchingAnimNodeLibrary.cpp, строка 57 · function

```
void UMotionMatchingAnimNodeLibrary::GetMotionMatchingSearchResult(const FMotionMatchingAnimNodeReference & MotionMatchingNode,FPoseSearchBlueprintResult & Result,bool & bIsResultValid)
```

AST · строки 57–73

```
59 Объявляет — using namespace UE::PoseSearch;
61 Если (FAnimNode_MotionMatching* MotionMatchingNodePtr = MotionMatchingNode.GetAnimNodePtr<FAnimNode_MotionMatching>())
63   Объявляет — const FMotionMatchingState& MotionMatchingState = MotionMatchingNodePtr->GetMotionMatchingState();
64   Записывает в Result значение MotionMatchingState.SearchResult
65   Записывает в bIsResultValid значение MotionMatchingState.SearchResult.SelectedAnim != nullptr
67 Иначе
69   Записывает в Result значение FPoseSearchBlueprintResult()
70   Записывает в bIsResultValid значение false
71   Вызывает UE_LOGF(LogPoseSearch, Warning, "UMotionMatchingAnimNodeLibrary::GetMotionMatchingSearchResult called on an invalid context or with an invalid type")
```

<a id="sym-85675"></a>

## UMotionMatchingAnimNodeLibrary::GetMotionMatchingBlendSettings

Plugins/Animation/PoseSearch/Source/Runtime/Private/MotionMatchingAnimNodeLibrary.cpp, строка 75 · function

```
void UMotionMatchingAnimNodeLibrary::GetMotionMatchingBlendSettings(const FMotionMatchingAnimNodeReference & MotionMatchingNode,FMotionMatchingBlueprintBlendSettings & BlendSettings,bool & bIsResultValid)
```

AST · строки 75–91

```
77 Если (FAnimNode_MotionMatching* MotionMatchingNodePtr = MotionMatchingNode.GetAnimNodePtr<FAnimNode_MotionMatching>())
79   Записывает в BlendSettings.BlendOption значение MotionMatchingNodePtr->BlendOption
80   Записывает в BlendSettings.BlendProfile значение MotionMatchingNodePtr->BlendProfile
81   Записывает в BlendSettings.BlendTime значение MotionMatchingNodePtr->BlendTime
82   Записывает в BlendSettings.bUseInertialBlend значение MotionMatchingNodePtr->bUseInertialBlend
83   Записывает в bIsResultValid значение true
85 Иначе
87   Записывает в BlendSettings значение FMotionMatchingBlueprintBlendSettings()
88   Записывает в bIsResultValid значение false
89   Вызывает UE_LOGF(LogPoseSearch, Warning, "UMotionMatchingAnimNodeLibrary::GetMotionMatchingBlendSettings called on an invalid context or with an invalid type")
```

<a id="sym-85676"></a>

## UMotionMatchingAnimNodeLibrary::OverrideMotionMatchingBlendSettings

Plugins/Animation/PoseSearch/Source/Runtime/Private/MotionMatchingAnimNodeLibrary.cpp, строка 93 · function

```
void UMotionMatchingAnimNodeLibrary::OverrideMotionMatchingBlendSettings(const FMotionMatchingAnimNodeReference & MotionMatchingNode,const FMotionMatchingBlueprintBlendSettings & BlendSettings)
```

AST · строки 93–106

```
95 Если (FAnimNode_MotionMatching* MotionMatchingNodePtr = MotionMatchingNode.GetAnimNodePtr<FAnimNode_MotionMatching>())
97   Записывает в MotionMatchingNodePtr->BlendOption значение BlendSettings.BlendOption
98   Записывает в MotionMatchingNodePtr->BlendProfile значение BlendSettings.BlendProfile
99   Записывает в MotionMatchingNodePtr->BlendTime значение BlendSettings.BlendTime
100   Записывает в MotionMatchingNodePtr->bUseInertialBlend значение BlendSettings.bUseInertialBlend
102 Иначе
104   Вызывает UE_LOGF(LogPoseSearch, Warning, "UMotionMatchingAnimNodeLibrary::OverrideMotionMatchingBlendSettings called on an invalid context or with an invalid type")
```

<a id="sym-85677"></a>

## UMotionMatchingAnimNodeLibrary::SetDatabaseToSearch

Plugins/Animation/PoseSearch/Source/Runtime/Private/MotionMatchingAnimNodeLibrary.cpp, строка 108 · function

```
void UMotionMatchingAnimNodeLibrary::SetDatabaseToSearch(const FMotionMatchingAnimNodeReference & MotionMatchingNode,UPoseSearchDatabase * Database,EPoseSearchInterruptMode InterruptMode)
```

AST · строки 108–118

```
110 Если (FAnimNode_MotionMatching* MotionMatchingNodePtr = MotionMatchingNode.GetAnimNodePtr<FAnimNode_MotionMatching>())
112   Вызывает MotionMatchingNodePtr->SetDatabaseToSearch(Database, InterruptMode)
114 Иначе
116   Вызывает UE_LOGF(LogPoseSearch, Warning, "UMotionMatchingAnimNodeLibrary::SetDatabaseToSearch called on an invalid context or with an invalid type")
```

<a id="sym-85678"></a>

## UMotionMatchingAnimNodeLibrary::SetDatabasesToSearch

Plugins/Animation/PoseSearch/Source/Runtime/Private/MotionMatchingAnimNodeLibrary.cpp, строка 120 · function

```
void UMotionMatchingAnimNodeLibrary::SetDatabasesToSearch(const FMotionMatchingAnimNodeReference & MotionMatchingNode,const TArray<UPoseSearchDatabase * > & Databases,EPoseSearchInterruptMode InterruptMode)
```

AST · строки 120–130

```
122 Если (FAnimNode_MotionMatching* MotionMatchingNodePtr = MotionMatchingNode.GetAnimNodePtr<FAnimNode_MotionMatching>())
124   Вызывает MotionMatchingNodePtr->SetDatabasesToSearch(Databases, InterruptMode)
126 Иначе
128   Вызывает UE_LOGF(LogPoseSearch, Warning, "UMotionMatchingAnimNodeLibrary::SetDatabasesToSearch called on an invalid context or with an invalid type")
```

<a id="sym-85679"></a>

## UMotionMatchingAnimNodeLibrary::ResetDatabasesToSearch

Plugins/Animation/PoseSearch/Source/Runtime/Private/MotionMatchingAnimNodeLibrary.cpp, строка 132 · function

```
void UMotionMatchingAnimNodeLibrary::ResetDatabasesToSearch(const FMotionMatchingAnimNodeReference & MotionMatchingNode,EPoseSearchInterruptMode InterruptMode)
```

AST · строки 132–142

```
134 Если (FAnimNode_MotionMatching* MotionMatchingNodePtr = MotionMatchingNode.GetAnimNodePtr<FAnimNode_MotionMatching>())
136   Вызывает MotionMatchingNodePtr->ResetDatabasesToSearch(InterruptMode)
138 Иначе
140   Вызывает UE_LOGF(LogPoseSearch, Warning, "UMotionMatchingAnimNodeLibrary::ResetDatabasesToSearch called on an invalid context or with an invalid type")
```

<a id="sym-85680"></a>

## UMotionMatchingAnimNodeLibrary::SetInterruptMode

Plugins/Animation/PoseSearch/Source/Runtime/Private/MotionMatchingAnimNodeLibrary.cpp, строка 144 · function

```
void UMotionMatchingAnimNodeLibrary::SetInterruptMode(const FMotionMatchingAnimNodeReference & MotionMatchingNode,EPoseSearchInterruptMode InterruptMode)
```

AST · строки 144–154

```
146 Если (FAnimNode_MotionMatching* MotionMatchingNodePtr = MotionMatchingNode.GetAnimNodePtr<FAnimNode_MotionMatching>())
148   Вызывает MotionMatchingNodePtr->SetInterruptMode(InterruptMode)
150 Иначе
152   Вызывает UE_LOGF(LogPoseSearch, Warning, "UMotionMatchingAnimNodeLibrary::SetInterruptMode called on an invalid context or with an invalid type")
```

<a id="sym-85681"></a>

## UMotionMatchingAnimNodeLibrary::AnyNewBlendToThisFrame

Plugins/Animation/PoseSearch/Source/Runtime/Private/MotionMatchingAnimNodeLibrary.cpp, строка 156 · function

```
bool UMotionMatchingAnimNodeLibrary::AnyNewBlendToThisFrame(const FMotionMatchingAnimNodeReference & MotionMatchingNode)
```

AST · строки 156–165

```
158 Если (const FAnimNode_MotionMatching* MotionMatchingNodePtr = MotionMatchingNode.GetAnimNodePtr<FAnimNode_MotionMatching>())
160   Возвращает MotionMatchingNodePtr->AnyNewBlendToThisFrame()
163 Вызывает UE_LOGF(LogPoseSearch, Warning, "UMotionMatchingAnimNodeLibrary::AnyNewBlendToThisFrame called on an invalid context or with an invalid type")
164 Возвращает false
```

<a id="sym-85682"></a>

## UE::PoseSearch::FPoseHistoryProvider::GetPoseHistory

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseHistoryProvider.cpp, строка 9 · function

```
const IPoseHistory & UE::PoseSearch::FPoseHistoryProvider::GetPoseHistory() const
```

Границы Ctags с фрагментами · строки 9–15

```
11 Вызывает check(HistoryCollector)
12 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return HistoryCollector->GetPoseHistory();
14 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-85683"></a>

## UE::PoseSearch::FPoseHistoryProvider::GetPoseHistoryPtr

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseHistoryProvider.cpp, строка 17 · function

```
const IPoseHistory * UE::PoseSearch::FPoseHistoryProvider::GetPoseHistoryPtr() const
```

AST · строки 17–21

```
19 Вызывает check(HistoryCollector)
20 Возвращает HistoryCollector->GetPoseHistoryPtr()
```

<a id="sym-85684"></a>

## UAnimNotifyState_PoseSearchBranchIn::GetBranchInId

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAnimNotifies.cpp, строка 7 · function

```
uint32 UAnimNotifyState_PoseSearchBranchIn::GetBranchInId() const
```

AST · строки 7–12

```
9 Объявляет — const uint32 BranchInId = GetTypeHash(GetFullName());
10 Вызывает check(BranchInId != 0)
11 Возвращает BranchInId
```

<a id="sym-85685"></a>

## UE::PoseSearch::FAssetSamplingContext::FAssetSamplingContext

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetIndexer.cpp, строка 30 · function

```
UE::PoseSearch::FAssetSamplingContext::FAssetSamplingContext(const UPoseSearchDatabase & Database)
```

AST · строки 30–34

```
32 Записывает в BaseCostBias значение Database.BaseCostBias
33 Записывает в LoopingCostBias значение Database.LoopingCostBias
```

<a id="sym-85686"></a>

## UE::PoseSearch::FAnimationAssetSamplers::Reset

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetIndexer.cpp, строка 38 · function

```
void UE::PoseSearch::FAnimationAssetSamplers::Reset()
```

AST · строки 38–42

```
40 Вызывает AnimationAssetSamplers.Reset()
41 Вызывает MirrorDataCaches.Reset()
```

<a id="sym-85687"></a>

## UE::PoseSearch::FAnimationAssetSamplers::Num

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetIndexer.cpp, строка 44 · function

```
int32 UE::PoseSearch::FAnimationAssetSamplers::Num() const
```

AST · строки 44–48

```
46 Вызывает check(AnimationAssetSamplers.Num() == MirrorDataCaches.Num())
47 Возвращает AnimationAssetSamplers.Num()
```

<a id="sym-85688"></a>

## UE::PoseSearch::FAnimationAssetSamplers::GetPlayLength

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetIndexer.cpp, строка 50 · function

```
float UE::PoseSearch::FAnimationAssetSamplers::GetPlayLength() const
```

AST · строки 50–58

```
52 Объявляет — float PlayLength = 0.f;
53 Перебор — for (const FAnimationAssetSampler* Sampler : AnimationAssetSamplers)
55   Записывает в PlayLength значение FMath::Max(PlayLength, Sampler->GetPlayLength())
57 Возвращает PlayLength
```

<a id="sym-85689"></a>

## UE::PoseSearch::FAnimationAssetSamplers::IsLoopable

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetIndexer.cpp, строка 60 · function

```
bool UE::PoseSearch::FAnimationAssetSamplers::IsLoopable() const
```

AST · строки 60–80

```
62 Объявляет — float CommonPlayLength = -1.f;
63 Перебор — for (const FAnimationAssetSampler* Sampler : AnimationAssetSamplers)
65   Если (!Sampler->IsLoopable())
67     Возвращает false
70   Если (CommonPlayLength < 0.f)
72     Записывает в CommonPlayLength значение Sampler->GetPlayLength()
74   Иначе
74     Если (!FMath::IsNearlyEqual(CommonPlayLength, Sampler->GetPlayLength()))
76       Возвращает false
79 Возвращает true
```

<a id="sym-85690"></a>

## UE::PoseSearch::FAnimationAssetSamplers::ExtractAnimNotifyStates

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetIndexer.cpp, строка 82 · function

```
void UE::PoseSearch::FAnimationAssetSamplers::ExtractAnimNotifyStates(float Time,FAnimNotifyContext & PreAllocatedNotifyContext,const TFunction<bool (UAnimNotifyState *)> & ProcessAnimNotifyState) const
```

AST · строки 82–88

```
84 Перебор — for (const FAnimationAssetSampler* Sampler : AnimationAssetSamplers)
86   Вызывает Sampler->ExtractAnimNotifyStates(Time, PreAllocatedNotifyContext, ProcessAnimNotifyState)
```

<a id="sym-85691"></a>

## UE::PoseSearch::FAnimationAssetSamplers::ProcessAllAnimNotifyEvents

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetIndexer.cpp, строка 90 · function

```
bool UE::PoseSearch::FAnimationAssetSamplers::ProcessAllAnimNotifyEvents(const TFunction<bool (TConstArrayView<FAnimNotifyEvent>)> & ProcessAnimNotifyEvents) const
```

AST · строки 90–100

```
92 Перебор — for (const FAnimationAssetSampler* Sampler : AnimationAssetSamplers)
94   Если (ProcessAnimNotifyEvents(Sampler->GetAllAnimNotifyEvents()))
96     Возвращает true
99 Возвращает false
```

<a id="sym-85692"></a>

## UE::PoseSearch::FAnimationAssetSamplers::GetAssetName

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetIndexer.cpp, строка 102 · function

```
const FString UE::PoseSearch::FAnimationAssetSamplers::GetAssetName() const
```

AST · строки 102–121

```
104 Объявляет — FString Name;
105 Вызывает Name.Reserve(256)
106 Объявляет — bool bAddComma = false;
107 Перебор — for (const FAnimationAssetSampler* Sampler : AnimationAssetSamplers)
109   Если (bAddComma)
111     Обновляет Name операцией += с ", "
113   Иначе
115     Записывает в bAddComma значение true
118   Обновляет Name операцией += с GetNameSafe(Sampler->GetAsset())
120 Возвращает Name
```

<a id="sym-85693"></a>

## UE::PoseSearch::FAnimationAssetSamplers::ExtractRootTransform

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetIndexer.cpp, строка 123 · function

```
FTransform UE::PoseSearch::FAnimationAssetSamplers::ExtractRootTransform(float Time,int32 RoleIndex) const
```

AST · строки 123–126

```
125 Возвращает AnimationAssetSamplers[RoleIndex]->ExtractRootTransform(Time)
```

<a id="sym-85694"></a>

## UE::PoseSearch::FAnimationAssetSamplers::GetTotalRootTransform

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetIndexer.cpp, строка 128 · function

```
FTransform UE::PoseSearch::FAnimationAssetSamplers::GetTotalRootTransform(int32 RoleIndex) const
```

AST · строки 128–131

```
130 Возвращает AnimationAssetSamplers[RoleIndex]->GetTotalRootTransform()
```

<a id="sym-85695"></a>

## UE::PoseSearch::FAnimationAssetSamplers::ExtractPose

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetIndexer.cpp, строка 133 · function

```
void UE::PoseSearch::FAnimationAssetSamplers::ExtractPose(float Time,FCompactPose & OutPose,int32 RoleIndex) const
```

AST · строки 133–136

```
135 Вызывает AnimationAssetSamplers[RoleIndex]->ExtractPose(Time, OutPose)
```

<a id="sym-85696"></a>

## UE::PoseSearch::FAnimationAssetSamplers::ExtractPose

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetIndexer.cpp, строка 138 · function

```
void UE::PoseSearch::FAnimationAssetSamplers::ExtractPose(float Time,FCompactPose & OutPose,FBlendedCurve & OutCurve,int32 RoleIndex) const
```

AST · строки 138–141

```
140 Вызывает AnimationAssetSamplers[RoleIndex]->ExtractPose(Time, OutPose, OutCurve)
```

<a id="sym-85697"></a>

## UE::PoseSearch::FAnimationAssetSamplers::MirrorTransform

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetIndexer.cpp, строка 143 · function

```
FTransform UE::PoseSearch::FAnimationAssetSamplers::MirrorTransform(const FTransform & InTransform,int32 RoleIndex) const
```

AST · строки 143–146

```
145 Возвращает MirrorDataCaches[RoleIndex]->MirrorTransform(InTransform)
```

<a id="sym-85698"></a>

## UE::PoseSearch::FAnimationAssetSamplers::MirrorPose

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetIndexer.cpp, строка 148 · function

```
void UE::PoseSearch::FAnimationAssetSamplers::MirrorPose(FCompactPose & Pose,int32 RoleIndex) const
```

AST · строки 148–151

```
150 Вызывает MirrorDataCaches[RoleIndex]->MirrorPose(Pose)
```

<a id="sym-85699"></a>

## UE::PoseSearch::FAssetIndexer::FAssetIndexer

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetIndexer.cpp, строка 155 · function

```
UE::PoseSearch::FAssetIndexer::FAssetIndexer(const TConstArrayView<FBoneContainer> InBoneContainers,const FSearchIndexAsset & InSearchIndexAsset,const FAssetSamplingContext & InSamplingContext,const UPoseSearchSchema & InSchema,const FAnimationAssetSamplers & InAssetSamplers,const FRoleToIndex & InRoleToIndex,const FFloatInterval & InExtrapolationTimeInterval)
```

AST · строки 155–170

```
157 Инициализирует — : BoneContainers(InBoneContainers) , CachedEntries() , SearchIndexAsset(InSearchIndexAsset) , SamplingContext(InSamplingContext) , Schema(InSchema) , AssetSamplers(InAssetSamplers) , RoleToIndex(InRoleToIndex) , ExtrapolationTimeInterval(InExtrapolationTimeInterval)
166 Вызывает check(BoneContainers.Num() == AssetSamplers.Num() && BoneContainers.Num() == RoleToIndex.Num())
167 Вызывает check(IsValid(RoleToIndex))
169 Вызывает CachedEntries.Reserve(SearchIndexAsset.GetNumPoses())
```

<a id="sym-85700"></a>

## UE::PoseSearch::FAssetIndexer::AssignWorkingData

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetIndexer.cpp, строка 172 · function

```
void UE::PoseSearch::FAssetIndexer::AssignWorkingData(int32 InStartPoseIdx,TArrayView<float> InOutFeatureVectorTable,TArrayView<FPoseMetadata> InOutPoseMetadata)
```

AST · строки 172–179

```
174 Объявляет — const int32 NumIndexedPoses = GetNumIndexedPoses();
176 Записывает в StartPoseIdx значение InStartPoseIdx
177 Записывает в FeatureVectorTable значение InOutFeatureVectorTable.Slice(Schema.SchemaCardinality * StartPoseIdx, Schema.SchemaCardinality * NumIndexedPoses)
178 Записывает в PoseMetadata значение InOutPoseMetadata.Slice(StartPoseIdx, NumIndexedPoses)
```

<a id="sym-85701"></a>

## UE::PoseSearch::FAssetIndexer::Process

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetIndexer.cpp, строка 181 · function

```
void UE::PoseSearch::FAssetIndexer::Process(int32 AssetIdx)
```

AST · строки 181–269

```
183 Если (AssetSamplers.Num() == 0 || PoseMetadata.IsEmpty())
185   Записывает в bProcessFailed значение true
187 Иначе
189   Записывает в bProcessFailed значение false
192   Объявляет — const float PlayLength = GetPlayLength();
193   Объявляет — FAnimNotifyContext PreAllocatedNotifyContext;
196   Цикл — for (int32 SampleIdx = GetBeginSampleIdx(); SampleIdx != GetEndSampleIdx(); ++SampleIdx)
198     Объявляет — const float SampleTime = FMath::Min(CalculateSampleTime(SampleIdx), PlayLength);
199     Объявляет — float CostAddend = SamplingContext.BaseCostBias;
200     Объявляет — bool bBlockTransition = false;
202     Вызывает AssetSamplers.ExtractAnimNotifyStates(SampleTime, PreAllocatedNotifyContext, [&bBlockTransition, &CostAddend](const UAnimNotifyState* AnimNotifyState) { if (AnimNotifyState->GetClass()->IsChildOf<UAnimNotifyState_PoseSearchBlockTransition>()) { bBlockTransition = true; } else if (AnimNotifyState->GetClass()->IsChildOf<UAnimNotifyState_PoseSearchModifyCost>()) { const UAnimNotifyState_PoseSearchModifyCost* ModifyCostNotifyState = Cast<const UAnimNotifyState_PoseSearchModifyCost>(AnimNotifyState); check(ModifyCostNotifyState); CostAddend = ModifyCostNotifyState->CostAddend; } return true; })
217     Если (AssetSamplers.IsLoopable())
219       Обновляет CostAddend операцией += с SamplingContext.LoopingCostBias
222     Объявляет — const int32 VectorIdx = GetVectorIdx(SampleIdx);
223     Объявляет — const int32 PoseIdx = StartPoseIdx + VectorIdx;
224     Объявляет — const int32 ValueOffset = PoseIdx * Schema.SchemaCardinality;
225     Вызывает check(ValueOffset >= 0 && AssetIdx >= 0)
226     Записывает в PoseMetadata[VectorIdx] значение FPoseMetadata(ValueOffset, AssetIdx, bBlockTransition, CostAddend)
229   Вызывает AssetSamplers.ProcessAllAnimNotifyEvents([this](const TConstArrayView<FAnimNotifyEvent> AnimNotifyEvents) { for (const FAnimNotifyEvent& AnimNotifyEvent : AnimNotifyEvents) { if (AnimNotifyEvent.Notify && AnimNotifyEvent.Notify->GetClass()->IsChildOf<UAnimNotify_PoseSearchEvent>()) { const UAnimNotify_PoseSearchEvent* EventNotify = Cast<const UAnimNotify_PoseSearchEvent>(AnimNotifyEvent.Notify); check(EventNotify); if (EventNotify->EventTag.IsValid()) { const int32 PoseIdx = SearchIndexAsset.GetPoseIndexFromTime(AnimNotifyEvent.GetTime(), Schema.SampleRate); if (PoseIdx != INDEX_NONE) { EventDataCollector.Emplace(EventNotify->EventTag, PoseIdx); } } } } return true; })
251   Если (Schema.SchemaCardinality > 0)
253     Перебор — for (const TObjectPtr<UPoseSearchFeatureChannel>& ChannelPtr : Schema.GetChannels())
255       Если (!ChannelPtr->IndexAsset(*this))
257         Записывает в bProcessFailed значение true
258         Выходит из ближайшего цикла или switch — break;
264   Если (!bProcessFailed)
266     Вызывает ComputeStats()
```

<a id="sym-85702"></a>

## UE::PoseSearch::FAssetIndexer::Process::__anon05a4dccb0102

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetIndexer.cpp, строка 203 · function

```
UE::PoseSearch::FAssetIndexer::Process::__anon05a4dccb0102(const UAnimNotifyState* AnimNotifyState)
```

Лямбда AST · строки 203–215

```
202 Захват лямбды — [&bBlockTransition, &CostAddend]
204 Если (AnimNotifyState->GetClass()->IsChildOf<UAnimNotifyState_PoseSearchBlockTransition>())
206   Записывает в bBlockTransition значение true
208 Иначе
208   Если (AnimNotifyState->GetClass()->IsChildOf<UAnimNotifyState_PoseSearchModifyCost>())
210     Объявляет — const UAnimNotifyState_PoseSearchModifyCost* ModifyCostNotifyState = Cast<const UAnimNotifyState_PoseSearchModifyCost>(AnimNotifyState);
211     Вызывает check(ModifyCostNotifyState)
212     Записывает в CostAddend значение ModifyCostNotifyState->CostAddend
214 Возвращает true
```

<a id="sym-85703"></a>

## UE::PoseSearch::FAssetIndexer::Process::__anon05a4dccb0202

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetIndexer.cpp, строка 230 · function

```
UE::PoseSearch::FAssetIndexer::Process::__anon05a4dccb0202(const TConstArrayView<FAnimNotifyEvent> AnimNotifyEvents)
```

Лямбда AST · строки 230–248

```
229 Захват лямбды — [this]
231 Перебор — for (const FAnimNotifyEvent& AnimNotifyEvent : AnimNotifyEvents)
233   Если (AnimNotifyEvent.Notify && AnimNotifyEvent.Notify->GetClass()->IsChildOf<UAnimNotify_PoseSearchEvent>())
235     Объявляет — const UAnimNotify_PoseSearchEvent* EventNotify = Cast<const UAnimNotify_PoseSearchEvent>(AnimNotifyEvent.Notify);
236     Вызывает check(EventNotify)
237     Если (EventNotify->EventTag.IsValid())
239       Объявляет — const int32 PoseIdx = SearchIndexAsset.GetPoseIndexFromTime(AnimNotifyEvent.GetTime(), Schema.SampleRate);
240       Если (PoseIdx != INDEX_NONE)
242         Вызывает EventDataCollector.Emplace(EventNotify->EventTag, PoseIdx)
247 Возвращает true
```

<a id="sym-85704"></a>

## UE::PoseSearch::FAssetIndexer::ComputeStats

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetIndexer.cpp, строка 271 · function

```
void UE::PoseSearch::FAssetIndexer::ComputeStats()
```

AST · строки 271–304

```
273 Записывает в Stats значение FStats()
275 Перебор — for (const FRoleToIndexPair& RoleToIndexPair : RoleToIndex)
277   Объявляет — const FRole& Role = RoleToIndexPair.Key;
278   Объявляет — const int32 RoleIndex = RoleToIndexPair.Value;
279   Объявляет — const FBoneReference& RootBoneReference = Schema.GetBoneReferences(Role)[RootSchemaBoneIdx];
281   Цикл — for (int32 SampleIdx = GetBeginSampleIdx(); SampleIdx != GetEndSampleIdx(); ++SampleIdx)
283     Объявляет — const float SampleTime = FMath::Min(CalculateSampleTime(SampleIdx), GetPlayLength());
285     Объявляет — const FTransform TrajTransformsPast = GetTransform(SampleTime - FiniteDelta, RoleIndex, RootBoneReference);
286     Объявляет — const FTransform TrajTransformsPresent = GetTransform(SampleTime, RoleIndex, RootBoneReference);
287     Объявляет — const FTransform TrajTransformsFuture = GetTransform(SampleTime + FiniteDelta, RoleIndex, RootBoneReference);
288     Объявляет — const FVector LinearVelocityPresent = (TrajTransformsPresent.GetTranslation() - TrajTransformsPast.GetTranslation()) / FiniteDelta;
289     Объявляет — const FVector LinearVelocityFuture = (TrajTransformsFuture.GetTranslation() - TrajTransformsPresent.GetTranslation()) / FiniteDelta;
290     Объявляет — const FVector LinearAcceleration = (LinearVelocityFuture - LinearVelocityPresent) / FiniteDelta;
292     Объявляет — const float Speed = LinearVelocityPresent.Length();
293     Объявляет — const float Acceleration = LinearAcceleration.Length();
295     Обновляет Stats.AccumulatedSpeed операцией += с Speed
296     Записывает в Stats.MaxSpeed значение FMath::Max(Stats.MaxSpeed, Speed)
298     Обновляет Stats.AccumulatedAcceleration операцией += с Acceleration
299     Записывает в Stats.MaxAcceleration значение FMath::Max(Stats.MaxAcceleration, Acceleration)
301     Операция — ++Stats.NumAccumulatedSamples
```

<a id="sym-85705"></a>

## UE::PoseSearch::FAssetIndexer::MirrorTransform

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetIndexer.cpp, строка 306 · function

```
FTransform UE::PoseSearch::FAssetIndexer::MirrorTransform(const FTransform & Transform,int32 RoleIndex) const
```

AST · строки 306–309

```
308 Возвращает SearchIndexAsset.IsMirrored() ? AssetSamplers.MirrorTransform(Transform, RoleIndex) : Transform
```

<a id="sym-85706"></a>

## UE::PoseSearch::FAssetIndexer::GetEntry

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetIndexer.cpp, строка 311 · function

```
FAssetIndexer::FCachedEntry & UE::PoseSearch::FAssetIndexer::GetEntry(float SampleTime)
```

Границы Ctags · строки 311–397

```
313 Объявляет — using namespace UE::Anim;
315 Объявляет — bool bDisableCaching = false;
316 Ветка препроцессора — #if ENABLE_ANIM_DEBUG
317   Записывает в bDisableCaching значение GVarMotionMatchTestDisableIndexerCaching
320 Записывает в SampleTime значение FMath::Clamp(SampleTime, ExtrapolationTimeInterval.Min, ExtrapolationTimeInterval.Max)
322 Объявляет — FCachedEntry* Entry = bDisableCaching ? nullptr : CachedEntries.Find(SampleTime);
323 Если (!Entry)
325   Записывает в Entry значение &CachedEntries.Add(SampleTime)
326   Записывает в Entry->SampleTime значение SampleTime
328   Объявляет — const bool bLoopable = AssetSamplers.IsLoopable();
329   Объявляет — const float PlayLength = GetPlayLength();
330   Объявляет — const int32 AssetSamplersNum = AssetSamplers.Num();
332   Вызывает Entry->RootTransform.SetNum(AssetSamplersNum)
333   Вызывает Entry->ComponentSpacePose.SetNum(AssetSamplersNum)
334   Вызывает Entry->Curves.SetNum(AssetSamplersNum)
335   Цикл — for (int32 RoleIndex = 0; RoleIndex < AssetSamplers.AnimationAssetSamplers.Num(); ++RoleIndex)
337     Если (!BoneContainers[RoleIndex].IsValid())
339       Вызывает UE_LOGF(LogPoseSearch, Warning, "Invalid BoneContainer encountered in FAssetIndexer::GetEntry. Asset: %ls. Schema: %ls. BoneContainerAsset: %ls. NumBoneIndices: %d", *AssetSamplers.GetAssetName(), *GetNameSafe(&Schema), *GetNameSafe(BoneContainers[RoleIndex].GetAsset()), BoneContainers[RoleIndex].GetCompactPoseNumBones())
348     Объявляет — const FTransform SampleRootTransform = AssetSamplers.ExtractRootTransform(SampleTime, RoleIndex);
350     Объявляет — FMemMark Mark(FMemStack::Get());
351     Объявляет — FCompactPose Pose;
352     Объявляет — FBlendedCurve Curve;
353     Вызывает Pose.SetBoneContainer(&BoneContainers[RoleIndex])
354     Вызывает Curve.InitFrom(BoneContainers[RoleIndex])
355     Вызывает AssetSamplers.ExtractPose(SampleTime, Pose, Curve, RoleIndex)
357     Ветка препроцессора — #if ENABLE_ANIM_DEBUG
358       Объявляет — const int32 NumIterations = GVarMotionMatchTestExtractPoseDeterminismNumIterations;
359       Цикл — for (int32 IterationIndex = 0; IterationIndex < NumIterations; ++IterationIndex)
361         Объявляет — FCompactPose TestPose;
362         Вызывает TestPose.SetBoneContainer(&BoneContainers[RoleIndex])
363         Вызывает AssetSamplers.ExtractPose(SampleTime, TestPose, RoleIndex)
365         Объявляет — const TConstArrayView<FTransform> Bones = Pose.GetBones();
366         Объявляет — const TConstArrayView<FTransform> TestBones = TestPose.GetBones();
367         Если (Bones.Num() != TestBones.Num())
369           Вызывает UE_LOGF(LogPoseSearch, Warning, "FAssetIndexer::GetEntry - ExtractPose is not deterministic")
371         Иначе
373           Цикл — for (int32 BoneIndex = 0; BoneIndex < Bones.Num(); ++BoneIndex)
375             Если (FMemory::Memcmp(&Bones[BoneIndex], &TestBones[BoneIndex], sizeof(FTransform)) != 0)
377               Вызывает UE_LOGF(LogPoseSearch, Warning, "FAssetIndexer::GetEntry - ExtractPose is not deterministic")
384     Если (SearchIndexAsset.IsMirrored())
386       Вызывает AssetSamplers.MirrorPose(Pose, RoleIndex)
389     Вызывает Entry->ComponentSpacePose[RoleIndex].InitPose(Pose)
390     Вызывает Entry->Curves[RoleIndex].CopyFrom(Curve)
392     Записывает в Entry->RootTransform[RoleIndex] значение MirrorTransform(SampleRootTransform, RoleIndex)
396 Возвращает *Entry
```

<a id="sym-85707"></a>

## UE::PoseSearch::FAssetIndexer::GetComponentSpaceTransform

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetIndexer.cpp, строка 400 · function

```
FTransform UE::PoseSearch::FAssetIndexer::GetComponentSpaceTransform(float SampleTime,const FRole & Role,int8 SchemaBoneIdx)
```

AST · строки 400–413

```
402 Объявляет — using namespace UE::PoseSearch;
404 Если (SchemaBoneIdx == TrajectorySchemaBoneIdx)
406   Возвращает FTransform::Identity
409 Объявляет — FCachedEntry& Entry = GetEntry(SampleTime);
410 Объявляет — const int32 RoleIndex = RoleToIndex[Role];
411 Объявляет — const FBoneReference& BoneReference = Schema.GetBoneReferences(Role)[SchemaBoneIdx];
412 Возвращает CalculateComponentSpaceTransform(Entry, BoneReference, RoleIndex)
```

<a id="sym-85708"></a>

## UE::PoseSearch::FAssetIndexer::GetTransform

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetIndexer.cpp, строка 416 · function

```
FTransform UE::PoseSearch::FAssetIndexer::GetTransform(float SampleTime,const FRole & Role,int8 SchemaBoneIdx)
```

AST · строки 416–429

```
418 Объявляет — using namespace UE::PoseSearch;
420 Объявляет — FCachedEntry& Entry = GetEntry(SampleTime);
421 Объявляет — const int32 RoleIndex = RoleToIndex[Role];
422 Если (SchemaBoneIdx == TrajectorySchemaBoneIdx)
424   Возвращает Entry.RootTransform[RoleIndex]
427 Объявляет — const FBoneReference& BoneReference = Schema.GetBoneReferences(Role)[SchemaBoneIdx];
428 Возвращает CalculateComponentSpaceTransform(Entry, BoneReference, RoleIndex) * Entry.RootTransform[RoleIndex]
```

<a id="sym-85709"></a>

## UE::PoseSearch::FAssetIndexer::GetTransform

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetIndexer.cpp, строка 432 · function

```
FTransform UE::PoseSearch::FAssetIndexer::GetTransform(float SampleTime,int32 RoleIndex,const FBoneReference & BoneReference)
```

AST · строки 432–436

```
434 Объявляет — FCachedEntry& Entry = GetEntry(SampleTime);
435 Возвращает CalculateComponentSpaceTransform(Entry, BoneReference, RoleIndex) * Entry.RootTransform[RoleIndex]
```

<a id="sym-85710"></a>

## UE::PoseSearch::FAssetIndexer::CalculateComponentSpaceTransform

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetIndexer.cpp, строка 438 · function

```
FTransform UE::PoseSearch::FAssetIndexer::CalculateComponentSpaceTransform(FAssetIndexer::FCachedEntry & Entry,const FBoneReference & BoneReference,int32 RoleIndex)
```

AST · строки 438–442

```
440 Объявляет — const FCompactPoseBoneIndex CompactBoneIndex = BoneContainers[RoleIndex].MakeCompactPoseIndex(FMeshPoseBoneIndex(BoneReference.BoneIndex));
441 Возвращает Entry.ComponentSpacePose[RoleIndex].GetComponentSpaceTransform(CompactBoneIndex)
```

<a id="sym-85711"></a>

## UE::PoseSearch::FAssetIndexer::CalculateSampleTime

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetIndexer.cpp, строка 444 · function

```
float UE::PoseSearch::FAssetIndexer::CalculateSampleTime(int32 SampleIdx) const
```

AST · строки 444–447

```
446 Возвращает SampleIdx / float(Schema.SampleRate)
```

<a id="sym-85712"></a>

## UE::PoseSearch::FAssetIndexer::GetSampleRotation

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetIndexer.cpp, строка 449 · function

```
bool UE::PoseSearch::FAssetIndexer::GetSampleRotation(FQuat & OutSampleRotation,float SampleTimeOffset,float OriginTimeOffset,int32 SampleIdx,int8 SchemaSampleBoneIdx,int8 SchemaOriginBoneIdx,const FRole & SampleRole,const FRole & OriginRole,EPermutationTimeType PermutationTimeType,int32 SamplingAttributeId)
```

AST · строки 449–500

```
451 Объявляет — using namespace UE::PoseSearch;
453 Объявляет — float PermutationSampleTimeOffset = 0.f;
454 Объявляет — float PermutationOriginTimeOffset = 0.f;
455 Вызывает UPoseSearchFeatureChannel::GetPermutationTimeOffsets(PermutationTimeType, CalculatePermutationTimeOffset(), PermutationSampleTimeOffset, PermutationOriginTimeOffset)
457 Объявляет — const float Time = CalculateSampleTime(SampleIdx);
458 Объявляет — const float SampleTime = Time + SampleTimeOffset + PermutationSampleTimeOffset;
459 Объявляет — const float OriginTime = Time + OriginTimeOffset + PermutationOriginTimeOffset;
461 Если (SamplingAttributeId >= 0)
463   Объявляет — const FPoseSearchTimedNotifies<UAnimNotifyState_PoseSearchSamplingAttribute> TimedNotifies(SamplingAttributeId, *this);
464   Объявляет — const FPoseSearchTimedNotifies<UAnimNotifyState_PoseSearchSamplingAttribute>::FItem TimedNotifiesItem = TimedNotifies.GetClosestFutureEvent(SampleTime);
465   Если (const UAnimNotifyState_PoseSearchSamplingAttribute* SamplingAttribute = TimedNotifiesItem.NotifyState)
467     Если (SamplingAttribute->Bone.BoneName != NAME_None)
469       Объявляет — FBoneReference TempBoneReference = SamplingAttribute->Bone;
470       Объявляет — const int32 SampleRoleIndex = RoleToIndex[SampleRole];
471       Вызывает TempBoneReference.Initialize(BoneContainers[SampleRoleIndex].GetSkeletonAsset())
472       Если (TempBoneReference.HasValidSetup())
474         Объявляет — const float SamplingAttributeTime = TimedNotifiesItem.Time;
475         Объявляет — const FTransform RootBoneTransform = GetTransform(OriginTime, OriginRole, RootSchemaBoneIdx);
476         Объявляет — const FTransform SamplingAttributeBoneTransform = GetTransform(SamplingAttributeTime, SampleRoleIndex, TempBoneReference);
477         Записывает в OutSampleRotation значение RootBoneTransform.InverseTransformRotation(SamplingAttributeBoneTransform.GetRotation())
478         Возвращает true
481       Вызывает UE_LOGF(LogPoseSearch, Error, "FAssetIndexer::GetSampleRotation: required UAnimNotifyState_PoseSearchSamplingAttribute in '%ls' has an invalid Bone", *AssetSamplers.GetAssetName())
482       Возвращает false
485     Объявляет — const FTransform RootBoneTransform = GetTransform(OriginTime, OriginRole, RootSchemaBoneIdx);
486     Записывает в OutSampleRotation значение RootBoneTransform.InverseTransformRotation(SamplingAttribute->Rotation)
487     Возвращает true
490   Вызывает UE_LOGF(LogPoseSearch, Error, "FAssetIndexer::GetSampleRotation: required UAnimNotifyState_PoseSearchSamplingAttribute not found in '%ls'", *AssetSamplers.GetAssetName())
491   Записывает в OutSampleRotation значение FQuat::Identity
492   Возвращает false
495 Объявляет — const FTransform OriginBoneTransform = GetTransform(OriginTime, OriginRole, SchemaOriginBoneIdx);
496 Объявляет — const FTransform SampleBoneTransform = GetTransform(SampleTime, SampleRole, SchemaSampleBoneIdx);
497 Записывает в OutSampleRotation значение OriginBoneTransform.InverseTransformRotation(SampleBoneTransform.GetRotation())
499 Возвращает true
```

<a id="sym-85713"></a>

## UE::PoseSearch::FAssetIndexer::GetSampleCurveValue

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetIndexer.cpp, строка 502 · function

```
bool UE::PoseSearch::FAssetIndexer::GetSampleCurveValue(float & OutCurveValue,float SampleTimeOffset,int32 SampleIdx,const FName & CurveName,const FRole & SampleRole)
```

AST · строки 502–509

```
504 Объявляет — const float Time = CalculateSampleTime(SampleIdx);
505 Объявляет — const float SampleTime = Time + SampleTimeOffset;
507 Записывает в OutCurveValue значение GetSampleCurveValueInternal(SampleTime, CurveName, SampleRole)
508 Возвращает true
```

<a id="sym-85714"></a>

## UE::PoseSearch::FAssetIndexer::GetSampleCurveValueInternal

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetIndexer.cpp, строка 512 · function

```
float UE::PoseSearch::FAssetIndexer::GetSampleCurveValueInternal(float SampleTime,const FName & CurveName,const FRole & Role)
```

AST · строки 512–518

```
514 Объявляет — const int32 SampleRoleIndex = RoleToIndex[Role];
515 Объявляет — FCachedEntry& Entry = GetEntry(SampleTime);
517 Возвращает Entry.Curves[SampleRoleIndex].Get(CurveName)
```

<a id="sym-85715"></a>

## UE::PoseSearch::FAssetIndexer::GetSamplePosition

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetIndexer.cpp, строка 520 · function

```
bool UE::PoseSearch::FAssetIndexer::GetSamplePosition(FVector & OutSamplePosition,float SampleTimeOffset,float OriginTimeOffset,int32 SampleIdx,int8 SchemaSampleBoneIdx,int8 SchemaOriginBoneIdx,const FRole & SampleRole,const FRole & OriginRole,EPermutationTimeType PermutationTimeType,int32 SamplingAttributeId)
```

AST · строки 520–531

```
522 Объявляет — float PermutationSampleTimeOffset = 0.f;
523 Объявляет — float PermutationOriginTimeOffset = 0.f;
524 Вызывает UPoseSearchFeatureChannel::GetPermutationTimeOffsets(PermutationTimeType, CalculatePermutationTimeOffset(), PermutationSampleTimeOffset, PermutationOriginTimeOffset)
526 Объявляет — const float Time = CalculateSampleTime(SampleIdx);
527 Объявляет — const float SampleTime = Time + SampleTimeOffset + PermutationSampleTimeOffset;
528 Объявляет — const float OriginTime = Time + OriginTimeOffset + PermutationOriginTimeOffset;
530 Возвращает GetSamplePositionInternal(OutSamplePosition, SampleTime, OriginTime, SchemaSampleBoneIdx, SchemaOriginBoneIdx, SampleRole, OriginRole, SamplingAttributeId)
```

<a id="sym-85716"></a>

## UE::PoseSearch::FAssetIndexer::GetSamplePositionInternal

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetIndexer.cpp, строка 533 · function

```
bool UE::PoseSearch::FAssetIndexer::GetSamplePositionInternal(FVector & OutSamplePosition,float SampleTime,float OriginTime,int8 SchemaSampleBoneIdx,int8 SchemaOriginBoneIdx,const FRole & SampleRole,const FRole & OriginRole,int32 SamplingAttributeId)
```

AST · строки 533–592

```
535 Объявляет — using namespace UE::PoseSearch;
537 Если (SamplingAttributeId >= 0)
539   Объявляет — const FPoseSearchTimedNotifies<UAnimNotifyState_PoseSearchSamplingAttribute> TimedNotifies(SamplingAttributeId, *this);
540   Объявляет — const FPoseSearchTimedNotifies<UAnimNotifyState_PoseSearchSamplingAttribute>::FItem TimedNotifiesItem = TimedNotifies.GetClosestFutureEvent(SampleTime);
541   Если (const UAnimNotifyState_PoseSearchSamplingAttribute* SamplingAttribute = TimedNotifiesItem.NotifyState)
543     Если (SamplingAttribute->Bone.BoneName != NAME_None)
545       Объявляет — FBoneReference TempBoneReference = SamplingAttribute->Bone;
546       Объявляет — const int32 SampleRoleIndex = RoleToIndex[SampleRole];
547       Вызывает TempBoneReference.Initialize(BoneContainers[SampleRoleIndex].GetSkeletonAsset())
548       Если (TempBoneReference.HasValidSetup())
550         Объявляет — const float SamplingAttributeTime = TimedNotifiesItem.Time;
551         Объявляет — const FTransform RootBoneTransform = GetTransform(OriginTime, OriginRole, RootSchemaBoneIdx);
552         Объявляет — const FTransform SamplingAttributeBoneTransform = GetTransform(SamplingAttributeTime, SampleRoleIndex, TempBoneReference);
553         Если (SchemaOriginBoneIdx == RootSchemaBoneIdx)
555           Записывает в OutSamplePosition значение RootBoneTransform.InverseTransformPosition(SamplingAttributeBoneTransform.GetTranslation())
557         Иначе
559           Объявляет — const FTransform OriginBoneTransform = GetTransform(OriginTime, OriginRole, SchemaOriginBoneIdx);
560           Объявляет — const FVector DeltaBoneTranslation = SamplingAttributeBoneTransform.GetTranslation() - OriginBoneTransform.GetTranslation();
561           Записывает в OutSamplePosition значение RootBoneTransform.InverseTransformVector(DeltaBoneTranslation)
563         Возвращает true
566       Вызывает UE_LOGF(LogPoseSearch, Error, "FAssetIndexer::GetSamplePositionInternal: required UAnimNotifyState_PoseSearchSamplingAttribute in '%ls' has an invalid Bone", *AssetSamplers.GetAssetName())
567       Возвращает false
570     Объявляет — const FTransform RootBoneTransform = GetTransform(OriginTime, OriginRole, RootSchemaBoneIdx);
571     Записывает в OutSamplePosition значение RootBoneTransform.InverseTransformPosition(SamplingAttribute->Position)
572     Возвращает true
575   Вызывает UE_LOGF(LogPoseSearch, Error, "FAssetIndexer::GetSamplePositionInternal: required UAnimNotifyState_PoseSearchSamplingAttribute not found in '%ls'", *AssetSamplers.GetAssetName())
576   Записывает в OutSamplePosition значение FVector::ZeroVector
577   Возвращает false
580 Объявляет — const FTransform RootBoneTransform = GetTransform(OriginTime, OriginRole, RootSchemaBoneIdx);
581 Объявляет — const FTransform SampleBoneTransform = GetTransform(SampleTime, SampleRole, SchemaSampleBoneIdx);
582 Если (SchemaOriginBoneIdx == RootSchemaBoneIdx)
584   Записывает в OutSamplePosition значение RootBoneTransform.InverseTransformPosition(SampleBoneTransform.GetTranslation())
585   Возвращает true
588 Объявляет — const FTransform OriginBoneTransform = GetTransform(OriginTime, OriginRole, SchemaOriginBoneIdx);
589 Объявляет — const FVector DeltaBoneTranslation = SampleBoneTransform.GetTranslation() - OriginBoneTransform.GetTranslation();
590 Записывает в OutSamplePosition значение RootBoneTransform.InverseTransformVector(DeltaBoneTranslation)
591 Возвращает true
```

<a id="sym-85717"></a>

## UE::PoseSearch::FAssetIndexer::GetSampleVelocity

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetIndexer.cpp, строка 594 · function

```
bool UE::PoseSearch::FAssetIndexer::GetSampleVelocity(FVector & OutSampleVelocity,float SampleTimeOffset,float OriginTimeOffset,int32 SampleIdx,int8 SchemaSampleBoneIdx,int8 SchemaOriginBoneIdx,const FRole & SampleRole,const FRole & OriginRole,bool bUseCharacterSpaceVelocities,EPermutationTimeType PermutationTimeType,int32 SamplingAttributeId)
```

AST · строки 594–654

```
596 Объявляет — float PermutationSampleTimeOffset = 0.f;
597 Объявляет — float PermutationOriginTimeOffset = 0.f;
598 Вызывает UPoseSearchFeatureChannel::GetPermutationTimeOffsets(PermutationTimeType, CalculatePermutationTimeOffset(), PermutationSampleTimeOffset, PermutationOriginTimeOffset)
600 Объявляет — const float Time = CalculateSampleTime(SampleIdx);
601 Объявляет — const float SampleTime = Time + SampleTimeOffset + PermutationSampleTimeOffset;
602 Объявляет — const float OriginTime = Time + OriginTimeOffset + PermutationOriginTimeOffset;
604 Если (SamplingAttributeId >= 0)
606   Объявляет — const FPoseSearchTimedNotifies<UAnimNotifyState_PoseSearchSamplingAttribute> TimedNotifies(SamplingAttributeId, *this);
607   Объявляет — const FPoseSearchTimedNotifies<UAnimNotifyState_PoseSearchSamplingAttribute>::FItem TimedNotifiesItem = TimedNotifies.GetClosestFutureEvent(SampleTime);
608   Если (const UAnimNotifyState_PoseSearchSamplingAttribute* SamplingAttribute = TimedNotifiesItem.NotifyState)
610     Объявляет — FVector BonePositionPast, BonePositionPresent;
611     Если (SamplingAttribute->Bone.BoneName != NAME_None)
613       Объявляет — FBoneReference TempBoneReference = SamplingAttribute->Bone;
614       Объявляет — const int32 SampleRoleIndex = RoleToIndex[SampleRole];
615       Вызывает TempBoneReference.Initialize(BoneContainers[SampleRoleIndex].GetSkeletonAsset())
616       Если (TempBoneReference.HasValidSetup())
618         Объявляет — const float SamplingAttributeTime = TimedNotifiesItem.Time;
620         Если (GetSamplePositionInternal(BonePositionPast, SamplingAttributeTime - FiniteDelta, bUseCharacterSpaceVelocities ? OriginTime - FiniteDelta : OriginTime, SchemaSampleBoneIdx, SchemaOriginBoneIdx, SampleRole, OriginRole, SamplingAttributeId) && GetSamplePositionInternal(BonePositionPresent, SamplingAttributeTime, OriginTime, SchemaSampleBoneIdx, SchemaOriginBoneIdx, SampleRole, OriginRole, SamplingAttributeId))
623           Записывает в OutSampleVelocity значение (BonePositionPresent - BonePositionPast) / FiniteDelta
624           Возвращает true
627         Возвращает false
630       Вызывает UE_LOGF(LogPoseSearch, Error, "FAssetIndexer::GetSampleVelocity: required UAnimNotifyState_PoseSearchSamplingAttribute in '%ls' has an invalid Bone", *AssetSamplers.GetAssetName())
631       Возвращает false
634     Объявляет — const FTransform RootBoneTransform = GetTransform(OriginTime, OriginRole, RootSchemaBoneIdx);
635     Записывает в OutSampleVelocity значение RootBoneTransform.InverseTransformVector(SamplingAttribute->LinearVelocity)
636     Возвращает true
639   Вызывает UE_LOGF(LogPoseSearch, Error, "FAssetIndexer::GetSampleVelocity: required UAnimNotifyState_PoseSearchSamplingAttribute not found in '%ls'", *AssetSamplers.GetAssetName())
640   Записывает в OutSampleVelocity значение FVector::ZeroVector
641   Возвращает false
644 Объявляет — FVector BonePositionPast, BonePositionPresent;
645 Если (GetSamplePositionInternal(BonePositionPast, SampleTime - FiniteDelta, bUseCharacterSpaceVelocities ? OriginTime - FiniteDelta : OriginTime, SchemaSampleBoneIdx, SchemaOriginBoneIdx, SampleRole, OriginRole, INDEX_NONE) && GetSamplePositionInternal(BonePositionPresent, SampleTime, OriginTime, SchemaSampleBoneIdx, SchemaOriginBoneIdx, SampleRole, OriginRole, INDEX_NONE))
648   Записывает в OutSampleVelocity значение (BonePositionPresent - BonePositionPast) / FiniteDelta
649   Возвращает true
652 Записывает в OutSampleVelocity значение FVector::ZeroVector
653 Возвращает false
```

<a id="sym-85718"></a>

## UE::PoseSearch::FAssetIndexer::ProcessAllAnimNotifyEvents

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetIndexer.cpp, строка 656 · function

```
bool UE::PoseSearch::FAssetIndexer::ProcessAllAnimNotifyEvents(const TFunction<bool (TConstArrayView<FAnimNotifyEvent>)> & ProcessAnimNotifyEvents) const
```

Возвращает результат AssetSamplers.ProcessAllAnimNotifyEvents с аргументами ProcessAnimNotifyEvents. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 656–659

```
658 Возвращает AssetSamplers.ProcessAllAnimNotifyEvents(ProcessAnimNotifyEvents)
```

<a id="sym-85719"></a>

## UE::PoseSearch::FAssetIndexer::GetAssetName

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetIndexer.cpp, строка 661 · function

```
const FString UE::PoseSearch::FAssetIndexer::GetAssetName() const
```

Возвращает результат AssetSamplers.GetAssetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 661–664

```
663 Возвращает AssetSamplers.GetAssetName()
```

<a id="sym-85720"></a>

## UE::PoseSearch::FAssetIndexer::GetPlayLength

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetIndexer.cpp, строка 666 · function

```
float UE::PoseSearch::FAssetIndexer::GetPlayLength() const
```

Возвращает результат AssetSamplers.GetPlayLength без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 666–669

```
668 Возвращает AssetSamplers.GetPlayLength()
```

<a id="sym-85721"></a>

## UE::PoseSearch::FAssetIndexer::GetBeginSampleIdx

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetIndexer.cpp, строка 671 · function

```
int32 UE::PoseSearch::FAssetIndexer::GetBeginSampleIdx() const
```

Возвращает результат SearchIndexAsset.GetBeginSampleIdx без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 671–674

```
673 Возвращает SearchIndexAsset.GetBeginSampleIdx()
```

<a id="sym-85722"></a>

## UE::PoseSearch::FAssetIndexer::GetEndSampleIdx

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetIndexer.cpp, строка 676 · function

```
int32 UE::PoseSearch::FAssetIndexer::GetEndSampleIdx() const
```

Возвращает результат SearchIndexAsset.GetEndSampleIdx без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 676–679

```
678 Возвращает SearchIndexAsset.GetEndSampleIdx()
```

<a id="sym-85723"></a>

## UE::PoseSearch::FAssetIndexer::GetNumIndexedPoses

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetIndexer.cpp, строка 681 · function

```
int32 UE::PoseSearch::FAssetIndexer::GetNumIndexedPoses() const
```

Возвращает результат SearchIndexAsset.GetNumPoses без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 681–684

```
683 Возвращает SearchIndexAsset.GetNumPoses()
```

<a id="sym-85724"></a>

## UE::PoseSearch::FAssetIndexer::GetVectorIdx

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetIndexer.cpp, строка 686 · function

```
int32 UE::PoseSearch::FAssetIndexer::GetVectorIdx(int32 SampleIdx) const
```

AST · строки 686–693

```
688 Вызывает check(SampleIdx >= 0)
689 Объявляет — const int32 BeginSampleIdx = GetBeginSampleIdx();
690 Вызывает check(BeginSampleIdx >= 0)
691 Вызывает check(SampleIdx >= BeginSampleIdx)
692 Возвращает SampleIdx - BeginSampleIdx
```

<a id="sym-85725"></a>

## UE::PoseSearch::FAssetIndexer::GetPoseVector

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetIndexer.cpp, строка 695 · function

```
TArrayView<float> UE::PoseSearch::FAssetIndexer::GetPoseVector(int32 SampleIdx) const
```

AST · строки 695–699

```
697 Вызывает check(Schema.SchemaCardinality > 0)
698 Возвращает MakeArrayView(&FeatureVectorTable[GetVectorIdx(SampleIdx) * Schema.SchemaCardinality], Schema.SchemaCardinality)
```

<a id="sym-85726"></a>

## UE::PoseSearch::FAssetIndexer::GetSchema

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetIndexer.cpp, строка 701 · function

```
const UPoseSearchSchema * UE::PoseSearch::FAssetIndexer::GetSchema() const
```

Применяет унарный оператор & к Schema и возвращает результат.

AST · строки 701–704

```
703 Возвращает &Schema
```

<a id="sym-85727"></a>

## UE::PoseSearch::FAssetIndexer::CalculatePermutationTimeOffset

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetIndexer.cpp, строка 707 · function

```
float UE::PoseSearch::FAssetIndexer::CalculatePermutationTimeOffset() const
```

AST · строки 707–714

```
709 Ветка препроцессора — #if DO_CHECK
710   Вызывает check(Schema.PermutationsSampleRate > 0 && SearchIndexAsset.IsInitialized())
712 Объявляет — const float PermutationTimeOffset = Schema.PermutationsTimeOffset + SearchIndexAsset.GetPermutationIdx() / float(Schema.PermutationsSampleRate);
713 Возвращает PermutationTimeOffset
```

<a id="sym-85728"></a>

## UE::PoseSearch::FAssetIndexer::CompareCachedEntries

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetIndexer.cpp, строка 718 · function

```
void UE::PoseSearch::FAssetIndexer::CompareCachedEntries(const FAssetIndexer & Other) const
```

AST · строки 718–789

```
720 Если (CachedEntries.Num() != Other.CachedEntries.Num())
722   Вызывает UE_LOGF(LogPoseSearch, Warning, "CompareCachedEntries - FAssetIndexer::CachedEntries::Num is not deterministic")
724 Иначе
726   Перебор — for (const TPair<float, FCachedEntry>& Pair : CachedEntries)
728     Если (const FCachedEntry* OtherEntry = Other.CachedEntries.Find(Pair.Key))
730       Объявляет — const FCachedEntry* Entry = &Pair.Value;
731       Если (Entry->SampleTime != OtherEntry->SampleTime)
733         Вызывает UE_LOGF(LogPoseSearch, Warning, "CompareCachedEntries - FAssetIndexer::CachedEntries::SampleTime is not deterministic (%f, %f)", Entry->SampleTime, OtherEntry->SampleTime)
736       Если (Entry->RootTransform.Num() != OtherEntry->RootTransform.Num())
738         Вызывает UE_LOGF(LogPoseSearch, Warning, "CompareCachedEntries - FAssetIndexer::CachedEntries::RootTransform::Num is not deterministic")
740       Иначе
742         Цикл — for (int32 RoleIndex = 0; RoleIndex < Entry->RootTransform.Num(); ++RoleIndex)
744           Если (FMemory::Memcmp(&Entry->RootTransform[RoleIndex], &OtherEntry->RootTransform[RoleIndex], sizeof(FTransform)) != 0)
746             Вызывает UE_LOGF(LogPoseSearch, Warning, "CompareCachedEntries - FAssetIndexer::CachedEntries::RootTransform[%d] is not deterministic", RoleIndex)
751       Если (Entry->ComponentSpacePose.Num() != OtherEntry->ComponentSpacePose.Num())
753         Вызывает UE_LOGF(LogPoseSearch, Warning, "CompareCachedEntries - FAssetIndexer::CachedEntries::ComponentSpacePose::Num is not deterministic")
755       Иначе
757         Цикл — for (int32 RoleIndex = 0; RoleIndex < Entry->ComponentSpacePose.Num(); ++RoleIndex)
759           Если (Entry->ComponentSpacePose[RoleIndex].GetComponentSpaceFlags() != OtherEntry->ComponentSpacePose[RoleIndex].GetComponentSpaceFlags())
761             Вызывает UE_LOGF(LogPoseSearch, Warning, "CompareCachedEntries - FAssetIndexer::CachedEntries::ComponentSpacePose[%d]::ComponentSpaceFlags is not deterministic", RoleIndex)
764           Объявляет — const TConstArrayView<FTransform> Bones = Entry->ComponentSpacePose[RoleIndex].GetPose().GetBones();
765           Объявляет — const TConstArrayView<FTransform> OtherBones = OtherEntry->ComponentSpacePose[RoleIndex].GetPose().GetBones();
766           Если (Bones.Num() != OtherBones.Num())
768             Вызывает UE_LOGF(LogPoseSearch, Warning, "CompareCachedEntries - FAssetIndexer::CachedEntries::ComponentSpacePose[%d]::Bones is not deterministic", RoleIndex)
770           Иначе
772             Цикл — for (int32 BoneIndex = 0; BoneIndex < Bones.Num(); ++BoneIndex)
774               Если (FMemory::Memcmp(&Bones[BoneIndex], &OtherBones[BoneIndex], sizeof(FTransform)) != 0)
776                 Вызывает UE_LOGF(LogPoseSearch, Warning, "CompareCachedEntries - FAssetIndexer::CachedEntries::ComponentSpacePose[%d]::Bones[%d] is not deterministic", RoleIndex, BoneIndex)
783     Иначе
785       Вызывает UE_LOGF(LogPoseSearch, Warning, "CompareCachedEntries - FAssetIndexer::CachedEntries is not deterministic. Missing CachedEntry at time %f", Pair.Key)
```

<a id="sym-85729"></a>

## UE::PoseSearch::ExtrapolateRootMotion

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetSampler.cpp, строка 19 · function

```
FTransform UE::PoseSearch::ExtrapolateRootMotion(FTransform SampleToExtrapolate,float SampleStart,float SampleEnd,float ExtrapolationTime)
```

AST · строки 19–52

```
21 Объявляет — const float SampleDelta = SampleEnd - SampleStart;
22 Вызывает check(!FMath::IsNearlyZero(SampleDelta))
26 Объявляет — const float AbsExtrapolationTime = FMath::Abs(ExtrapolationTime);
27 Объявляет — const float AbsSampleDelta = FMath::Abs(SampleDelta);
28 Объявляет — const FTransform AbsTimeSampleToExtrapolate = ExtrapolationTime >= 0.0f ? SampleToExtrapolate : SampleToExtrapolate.Inverse();
31 Объявляет — const float SampleMultiplier = AbsExtrapolationTime / AbsSampleDelta;
32 Объявляет — float IntegralNumSamples;
33 Объявляет — float RemainingSampleFraction = FMath::Modf(SampleMultiplier, &IntegralNumSamples);
34 Объявляет — int32 NumSamples = (int32)IntegralNumSamples;
37 Объявляет — FTransform ExtrapolatedRootMotion = FTransform::Identity;
38 Цикл — for (int32 i = 0; i < NumSamples; ++i)
40   Записывает в ExtrapolatedRootMotion значение AbsTimeSampleToExtrapolate * ExtrapolatedRootMotion
44 Объявляет — FTransform RemainingExtrapolatedRootMotion;
45 Вызывает RemainingExtrapolatedRootMotion.Blend( FTransform::Identity, AbsTimeSampleToExtrapolate, RemainingSampleFraction)
50 Записывает в ExtrapolatedRootMotion значение RemainingExtrapolatedRootMotion * ExtrapolatedRootMotion
51 Возвращает ExtrapolatedRootMotion
```

<a id="sym-85730"></a>

## UE::PoseSearch::ExtractRootTransformInternal

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetSampler.cpp, строка 54 · function

```
FTransform UE::PoseSearch::ExtractRootTransformInternal(const UAnimMontage * AnimMontage,float StartTime,float EndTime,bool bEnforceCompressedDataSampling)
```

AST · строки 54–81

```
57 Если (AnimMontage->SlotAnimTracks.Num() != 1)
59   Вызывает UE_LOGF(LogPoseSearch, Error, "ExtractRootTransformInternal: so far we support only montages with one SlotAnimTracks. %ls has %d", *AnimMontage->GetName(), AnimMontage->SlotAnimTracks.Num())
60   Возвращает FTransform::Identity
63 Объявляет — FAnimExtractContext ExtractionCtx(0.0, true, FDeltaTimeRecord(StartTime), true);
64 Ветка препроцессора — #if WITH_EDITOR
65   Записывает в ExtractionCtx.bEnforceCompressedDataSampling значение bEnforceCompressedDataSampling
66   Записывает в ExtractionCtx.TargetPlatform значение GetTargetPlatformManagerRef().GetRunningTargetPlatform()
69 Объявляет — const FAnimTrack& RootMotionAnimTrack = AnimMontage->SlotAnimTracks[0].AnimTrack;
70 Объявляет — TArray<FRootMotionExtractionStep> RootMotionExtractionSteps;
71 Вызывает RootMotionAnimTrack.GetRootMotionExtractionStepsForTrackRange(RootMotionExtractionSteps, StartTime, EndTime)
72 Объявляет — FRootMotionMovementParams AccumulatedRootMotionParams;
73 Перебор — for (const FRootMotionExtractionStep& CurStep : RootMotionExtractionSteps)
75   Если (CurStep.AnimSequence)
77     Вызывает AccumulatedRootMotionParams.Accumulate(CurStep.AnimSequence->ExtractRootMotionFromRange(CurStep.StartPosition, CurStep.EndPosition, ExtractionCtx))
80 Возвращает AccumulatedRootMotionParams.GetRootMotionTransform()
```

<a id="sym-85731"></a>

## UE::PoseSearch::ExtractBlendSpaceRootTrackTransform

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetSampler.cpp, строка 83 · function

```
FTransform UE::PoseSearch::ExtractBlendSpaceRootTrackTransform(float Time,const TArray<FTransform> & AccumulatedRootTransform,int32 RootTransformSamplingRate)
```

AST · строки 83–94

```
85 Вызывает checkf(AccumulatedRootTransform.Num() > 0, TEXT("ProcessRootTransform must be run first"))
87 Объявляет — const int32 Index = Time * RootTransformSamplingRate;
88 Объявляет — const int32 FirstIndexClamped = FMath::Clamp(Index + 0, 0, AccumulatedRootTransform.Num() - 1);
89 Объявляет — const int32 SecondIndexClamped = FMath::Clamp(Index + 1, 0, AccumulatedRootTransform.Num() - 1);
90 Объявляет — const float Alpha = FMath::Fmod(Time * RootTransformSamplingRate, 1.0f);
91 Объявляет — FTransform OutputTransform;
92 Вызывает OutputTransform.Blend(AccumulatedRootTransform[FirstIndexClamped], AccumulatedRootTransform[SecondIndexClamped], Alpha)
93 Возвращает OutputTransform
```

<a id="sym-85732"></a>

## UE::PoseSearch::ExtractBlendSpaceRootMotionFromRange

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetSampler.cpp, строка 96 · function

```
FTransform UE::PoseSearch::ExtractBlendSpaceRootMotionFromRange(float StartTrackPosition,float EndTrackPosition,const TArray<FTransform> & AccumulatedRootTransform,int32 RootTransformSamplingRate)
```

AST · строки 96–111

```
98 Вызывает checkf(AccumulatedRootTransform.Num() > 0, TEXT("ProcessRootTransform must be run first"))
100 Объявляет — FTransform RootTransformRefPose = ExtractBlendSpaceRootTrackTransform(0.f, AccumulatedRootTransform, RootTransformSamplingRate);
102 Объявляет — FTransform StartTransform = ExtractBlendSpaceRootTrackTransform(StartTrackPosition, AccumulatedRootTransform, RootTransformSamplingRate);
103 Объявляет — FTransform EndTransform = ExtractBlendSpaceRootTrackTransform(EndTrackPosition, AccumulatedRootTransform, RootTransformSamplingRate);
106 Объявляет — const FTransform RootToComponent = RootTransformRefPose.Inverse();
107 Записывает в StartTransform значение RootToComponent * StartTransform
108 Записывает в EndTransform значение RootToComponent * EndTransform
110 Возвращает EndTransform.GetRelativeTransform(StartTransform)
```

<a id="sym-85733"></a>

## UE::PoseSearch::ExtractBlendSpaceRootMotion

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetSampler.cpp, строка 113 · function

```
FTransform UE::PoseSearch::ExtractBlendSpaceRootMotion(float StartTime,float DeltaTime,bool bAllowLooping,float CachedPlayLength,const TArray<FTransform> & AccumulatedRootTransform,int32 RootTransformSamplingRate)
```

AST · строки 113–155

```
115 Объявляет — FRootMotionMovementParams RootMotionParams;
118 Объявляет — const bool bIsTrivial = FMath::IsNearlyZero(DeltaTime) || CachedPlayLength < UE_SMALL_NUMBER || AccumulatedRootTransform.Num() <= 1;
119 Если (!bIsTrivial)
121   Объявляет — bool const bPlayingBackwards = (DeltaTime < 0.f);
123   Объявляет — float PreviousPosition = StartTime;
124   Объявляет — float CurrentPosition = StartTime;
125   Объявляет — float DesiredDeltaMove = DeltaTime;
127   Тело цикла — do
130     Объявляет — const ETypeAdvanceAnim AdvanceType = FAnimationRuntime::AdvanceTime(false, DesiredDeltaMove, CurrentPosition, CachedPlayLength);
136     Вызывает RootMotionParams.Accumulate(ExtractBlendSpaceRootMotionFromRange(PreviousPosition, CurrentPosition, AccumulatedRootTransform, RootTransformSamplingRate))
139     Если ((AdvanceType == ETAA_Finished) && bAllowLooping)
141       Объявляет — const float ActualDeltaMove = (CurrentPosition - PreviousPosition);
142       Обновляет DesiredDeltaMove операцией -= с ActualDeltaMove
144       Записывает в PreviousPosition значение bPlayingBackwards ? CachedPlayLength : 0.f
145       Записывает в CurrentPosition значение PreviousPosition
147     Иначе
149       Выходит из ближайшего цикла или switch — break;
127   Условие продолжения — (true)
154 Возвращает RootMotionParams.GetRootMotionTransform()
```

<a id="sym-85734"></a>

## UE::PoseSearch::ProcessRootTransform

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetSampler.cpp, строка 157 · function

```
void UE::PoseSearch::ProcessRootTransform(const UBlendSpace * BlendSpace,const FVector & BlendParameters,float CachedPlayLength,int32 RootTransformSamplingRate,bool bIsLoopable,TArray<FTransform> & AccumulatedRootTransform,bool bEnforceCompressedDataSampling)
```

AST · строки 157–222

```
161 Объявляет — const int32 NumRootSamples = FMath::Max(FMath::CeilToInt(CachedPlayLength * RootTransformSamplingRate) + 1, 1);
162 Вызывает AccumulatedRootTransform.Init(FTransform::Identity, NumRootSamples)
164 Объявляет — TArray<FBlendSampleData> BlendSamplesData;
166 Объявляет — int32 TriangulationIndex = 0;
167 Если (BlendSpace->GetSamplesFromBlendInput(BlendParameters, BlendSamplesData, TriangulationIndex, true))
169   Объявляет — TArray<float, TInlineAllocator<16, TMemStackAllocator<>>> PrevSampleTimes;
170   Вызывает PrevSampleTimes.AddDefaulted(BlendSamplesData.Num())
173   Вызывает BlendSpace->ResetBlendSamples(BlendSamplesData, 0.0f, bIsLoopable, true)
175   Цикл — for (int32 SampleIdx = 1; SampleIdx < NumRootSamples; ++SampleIdx)
178     Цикл — for (int32 BlendSampleIndex = 0; BlendSampleIndex < BlendSamplesData.Num(); BlendSampleIndex++)
180       Записывает в PrevSampleTimes[BlendSampleIndex] значение BlendSamplesData[BlendSampleIndex].Time
184     Объявляет — const float SampleTime = static_cast<float>(SampleIdx) / (NumRootSamples - 1);
185     Вызывает BlendSpace->ResetBlendSamples(BlendSamplesData, SampleTime, bIsLoopable, true)
187     Объявляет — FAnimExtractContext ExtractionCtx(0.0, true, {}, bIsLoopable);
188     Ветка препроцессора — #if WITH_EDITOR
189       Записывает в ExtractionCtx.bEnforceCompressedDataSampling значение bEnforceCompressedDataSampling
190       Записывает в ExtractionCtx.TargetPlatform значение GetTargetPlatformManagerRef().GetRunningTargetPlatform()
194     Объявляет — FRootMotionMovementParams RootMotionMovementParams;
195     Цикл — for (int32 BlendSampleIndex = 0; BlendSampleIndex < BlendSamplesData.Num(); BlendSampleIndex++)
197       Объявляет — FBlendSampleData& BlendSample = BlendSamplesData[BlendSampleIndex];
199       Если (BlendSample.TotalWeight > ZERO_ANIMWEIGHT_THRESH)
201         Объявляет — float DeltaTime = BlendSample.Time - PrevSampleTimes[BlendSampleIndex];
204         Если (DeltaTime < 0.0f)
206           Обновляет DeltaTime операцией += с BlendSample.Animation->GetPlayLength()
209         Записывает в ExtractionCtx.CurrentTime значение PrevSampleTimes[BlendSampleIndex]
210         Записывает в ExtractionCtx.DeltaTimeRecord.Delta значение DeltaTime
211         Объявляет — const FTransform BlendSampleRootMotion = BlendSample.Animation->ExtractRootMotion(ExtractionCtx);
212         Вызывает RootMotionMovementParams.AccumulateWithBlend(BlendSampleRootMotion, BlendSample.GetClampedWeight())
216     Записывает в AccumulatedRootTransform[SampleIdx] значение RootMotionMovementParams.GetRootMotionTransform() * AccumulatedRootTransform[SampleIdx - 1]
219     Вызывает AccumulatedRootTransform[SampleIdx].NormalizeRotation()
```

<a id="sym-85735"></a>

## UE::PoseSearch::GetHighestWeightSample

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetSampler.cpp, строка 224 · function

```
int32 UE::PoseSearch::GetHighestWeightSample(const TArray<struct FBlendSampleData> & SampleDataList)
```

AST · строки 224–238

```
226 Вызывает check(!SampleDataList.IsEmpty())
227 Объявляет — int32 HighestWeightIndex = 0;
228 Объявляет — float HighestWeight = SampleDataList[HighestWeightIndex].GetClampedWeight();
229 Цикл — for (int32 I = 1; I < SampleDataList.Num(); I++)
231   Если (SampleDataList[I].GetClampedWeight() > HighestWeight)
233     Записывает в HighestWeightIndex значение I
234     Записывает в HighestWeight значение SampleDataList[I].GetClampedWeight()
237 Возвращает HighestWeightIndex
```

<a id="sym-85736"></a>

## UE::PoseSearch::FAnimationAssetSampler::FAnimationAssetSampler

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetSampler.cpp, строка 243 · function

```
UE::PoseSearch::FAnimationAssetSampler::FAnimationAssetSampler()
```

Передаёт управление Init с аргументами nullptr, FTransform::Identity, FVector::ZeroVector, DefaultRootTransformSamplingRate, true, true. Сам вызов записан как отдельная инструкция.

AST · строки 243–246

```
245 Вызывает Init(nullptr, FTransform::Identity, FVector::ZeroVector, DefaultRootTransformSamplingRate, true, true)
```

<a id="sym-85737"></a>

## UE::PoseSearch::FAnimationAssetSampler::FAnimationAssetSampler

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetSampler.cpp, строка 248 · function

```
UE::PoseSearch::FAnimationAssetSampler::FAnimationAssetSampler(const UAnimationAsset * InAnimationAsset,const FTransform & InRootTransformOrigin,const FVector & InBlendParameters,int32 InRootTransformSamplingRate,bool bPreProcessRootTransform,bool bInEnforceCompressedDataSampling)
```

Передаёт управление Init с аргументами InAnimationAsset, InRootTransformOrigin, InBlendParameters, InRootTransformSamplingRate, bPreProcessRootTransform, bInEnforceCompressedDataSampling. Сам вызов записан как отдельная инструкция.

AST · строки 248–251

```
250 Вызывает Init(InAnimationAsset, InRootTransformOrigin, InBlendParameters, InRootTransformSamplingRate, bPreProcessRootTransform, bInEnforceCompressedDataSampling)
```

<a id="sym-85738"></a>

## UE::PoseSearch::FAnimationAssetSampler::~FAnimationAssetSampler

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetSampler.cpp, строка 253 · prototype

```
UE::PoseSearch::FAnimationAssetSampler::~FAnimationAssetSampler()
```

Явное объявление · строки 253–253

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-85739"></a>

## UE::PoseSearch::FAnimationAssetSampler::Init

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetSampler.cpp, строка 255 · function

```
void UE::PoseSearch::FAnimationAssetSampler::Init(const UAnimationAsset * InAnimationAsset,const FTransform & InRootTransformOrigin,const FVector & InBlendParameters,int32 InRootTransformSamplingRate,bool bPreProcessRootTransform,bool bInEnforceCompressedDataSampling)
```

AST · строки 255–287

```
257 Вызывает check(!InAnimationAsset || (InAnimationAsset->GetPackage() && !InAnimationAsset->HasAnyFlags(RF_MirroredGarbage)))
259 Записывает в AnimationAssetPtr значение InAnimationAsset
260 Записывает в RootTransformOrigin значение InRootTransformOrigin
261 Записывает в BlendParameters значение InBlendParameters
262 Записывает в RootTransformSamplingRate значение InRootTransformSamplingRate
263 Записывает в CachedPlayLength значение GetPlayLength(AnimationAssetPtr.Get(), BlendParameters)
265 Ветка препроцессора — #if WITH_EDITOR
266   Записывает в bEnforceCompressedDataSampling значение bInEnforceCompressedDataSampling
267   Объявляет — ITargetPlatform* TargetPlatform = GetTargetPlatformManagerRef().GetRunningTargetPlatform();
268   Записывает в PlatformHash значение FIoHash::Zero
269   Если (const UAnimSequence* AnimSequence = Cast<UAnimSequence>(InAnimationAsset))
271     Если (!AnimationAssetPtr->GetPackage()->HasAnyPackageFlags(PKG_Cooked))
273       Записывает в PlatformHash значение AnimSequence->GetDerivedDataKeyHash(TargetPlatform)
275       Если (bEnforceCompressedDataSampling)
277         Вызывает ensureAlwaysMsgf(AnimSequence->HasCompressedDataForPlatform(TargetPlatform), TEXT("AnimationAssetSampler initialized to forcefully sample compressed animation data, but none is currently available for the target-platform"))
283 Если (bPreProcessRootTransform)
285   Вызывает Process()
```

<a id="sym-85740"></a>

## UE::PoseSearch::FAnimationAssetSampler::IsInitialized

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetSampler.cpp, строка 289 · function

```
bool UE::PoseSearch::FAnimationAssetSampler::IsInitialized() const
```

Результат определяет оператор != для левого операнда AnimationAssetPtr и правого операнда nullptr.

AST · строки 289–292

```
291 Возвращает AnimationAssetPtr != nullptr
```

<a id="sym-85741"></a>

## UE::PoseSearch::FAnimationAssetSampler::GetPlayLength

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetSampler.cpp, строка 294 · function

```
float UE::PoseSearch::FAnimationAssetSampler::GetPlayLength(const UAnimationAsset * AnimAsset,const FVector & BlendParameters)
```

AST · строки 294–313

```
296 Объявляет — float PlayLength = 0.f;
297 Если (AnimAsset)
299   Если (const UBlendSpace* BlendSpace = Cast<UBlendSpace>(AnimAsset))
301     Объявляет — TArray<FBlendSampleData> BlendSamples;
302     Объявляет — int32 TriangulationIndex = 0;
303     Вызывает BlendSpace->GetSamplesFromBlendInput(BlendParameters, BlendSamples, TriangulationIndex, true)
304     Записывает в PlayLength значение BlendSpace->GetAnimationLengthFromSampleData(BlendSamples)
306   Иначе
308     Записывает в PlayLength значение AnimAsset->GetPlayLength()
312 Возвращает PlayLength
```

<a id="sym-85742"></a>

## UE::PoseSearch::FAnimationAssetSampler::WrapOrClampTime

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetSampler.cpp, строка 315 · function

```
float UE::PoseSearch::FAnimationAssetSampler::WrapOrClampTime(float Time,float PlayLength,bool bLoopable)
```

AST · строки 315–329

```
317 Если (PlayLength <= UE_SMALL_NUMBER)
319   Возвращает 0.f
322 Если (bLoopable)
324   Объявляет — const float Result = FMath::Fmod(Time, PlayLength);
325   Возвращает (Result < 0.f) ? (Result + PlayLength) : Result
328 Возвращает FMath::Clamp(Time, 0.f, PlayLength)
```

<a id="sym-85743"></a>

## UE::PoseSearch::FAnimationAssetSampler::GetAsset

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetSampler.cpp, строка 331 · function

```
const UAnimationAsset * UE::PoseSearch::FAnimationAssetSampler::GetAsset() const
```

Возвращает результат AnimationAssetPtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 331–334

```
333 Возвращает AnimationAssetPtr.Get()
```

<a id="sym-85744"></a>

## UE::PoseSearch::FAnimationAssetSampler::ToRealTime

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetSampler.cpp, строка 336 · function

```
float UE::PoseSearch::FAnimationAssetSampler::ToRealTime(float NormalizedTime) const
```

AST · строки 336–347

```
339 Если (CachedPlayLength > UE_KINDA_SMALL_NUMBER && Cast<UBlendSpace>(AnimationAssetPtr.Get()))
341   Вызывает check(NormalizedTime >= 0.f && NormalizedTime <= 1.f)
342   Объявляет — const float RealTime = NormalizedTime * CachedPlayLength;
343   Возвращает RealTime
346 Возвращает NormalizedTime
```

<a id="sym-85745"></a>

## UE::PoseSearch::FAnimationAssetSampler::ToNormalizedTime

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetSampler.cpp, строка 349 · function

```
float UE::PoseSearch::FAnimationAssetSampler::ToNormalizedTime(float RealTime) const
```

AST · строки 349–366

```
352 Если (CachedPlayLength > UE_KINDA_SMALL_NUMBER && Cast<UBlendSpace>(AnimationAssetPtr.Get()))
354   Объявляет — const float NormalizedTime = RealTime / CachedPlayLength;
356   Если (NormalizedTime >= 0.f && NormalizedTime <= 1.f)
358     Возвращает NormalizedTime
361   Вызывает UE_LOGF(LogPoseSearch, Error, "FAnimationAssetSampler::ToNormalizedTime: requested RealTime %f is greater than CachedPlayLength %f for UBlendSpace %ls!", RealTime, CachedPlayLength, *AnimationAssetPtr->GetName())
362   Возвращает FMath::Clamp(NormalizedTime, 0.f, 1.f)
365 Возвращает RealTime
```

<a id="sym-85746"></a>

## UE::PoseSearch::FAnimationAssetSampler::GetPlayLength

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetSampler.cpp, строка 368 · function

```
float UE::PoseSearch::FAnimationAssetSampler::GetPlayLength() const
```

AST · строки 368–371

```
370 Возвращает CachedPlayLength
```

<a id="sym-85747"></a>

## UE::PoseSearch::FAnimationAssetSampler::IsLoopable

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetSampler.cpp, строка 373 · function

```
bool UE::PoseSearch::FAnimationAssetSampler::IsLoopable() const
```

AST · строки 373–386

```
375 Если (const UAnimSequenceBase* SequenceBase = Cast<UAnimSequenceBase>(AnimationAssetPtr.Get()))
377   Возвращает SequenceBase->bLoop
380 Если (const UBlendSpace* BlendSpace = Cast<UBlendSpace>(AnimationAssetPtr.Get()))
382   Возвращает BlendSpace->bLoop
385 Возвращает false
```

<a id="sym-85748"></a>

## UE::PoseSearch::FAnimationAssetSampler::GetTotalRootTransform

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetSampler.cpp, строка 388 · function

```
FTransform UE::PoseSearch::FAnimationAssetSampler::GetTotalRootTransform() const
```

AST · строки 388–418

```
390 Если (Cast<UBlendSpace>(AnimationAssetPtr.Get()))
392   Объявляет — const FTransform InitialRootTransform = ExtractBlendSpaceRootTrackTransform(0.f, AccumulatedRootTransform, RootTransformSamplingRate);
393   Объявляет — const FTransform LastRootTransform = ExtractBlendSpaceRootTrackTransform(CachedPlayLength, AccumulatedRootTransform, RootTransformSamplingRate);
394   Объявляет — const FTransform TotalRootTransform = LastRootTransform.GetRelativeTransform(InitialRootTransform);
395   Возвращает TotalRootTransform
398 Если (const UAnimMontage* AnimMontage = Cast<UAnimMontage>(AnimationAssetPtr.Get()))
401   Если (AnimMontage->SlotAnimTracks.Num() != 1)
403     Вызывает UE_LOGF(LogPoseSearch, Error, "FAssetSamplerBase::GetTotalRootTransform: so far we support only montages with one SlotAnimTracks. %ls has %d", *AnimMontage->GetName(), AnimMontage->SlotAnimTracks.Num())
404     Возвращает FTransform::Identity
408   Объявляет — const FTransform InitialRootTransform = ExtractRootTransform(0.f);
409   Объявляет — const FTransform LastRootTransform = ExtractRootTransform(GetPlayLength());
410   Объявляет — const FTransform TotalRootTransform = LastRootTransform.GetRelativeTransform(InitialRootTransform);
411   Возвращает TotalRootTransform
414 Объявляет — const FTransform InitialRootTransform = ExtractRootTransform(0.f);
415 Объявляет — const FTransform LastRootTransform = ExtractRootTransform(GetPlayLength());
416 Объявляет — const FTransform TotalRootTransform = LastRootTransform.GetRelativeTransform(InitialRootTransform);
417 Возвращает TotalRootTransform
```

<a id="sym-85749"></a>

## UE::PoseSearch::FAnimationAssetSampler::ExtractPose

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetSampler.cpp, строка 420 · function

```
void UE::PoseSearch::FAnimationAssetSampler::ExtractPose(const FAnimExtractContext & ExtractionCtx,FAnimationPoseData & OutAnimPoseData) const
```

AST · строки 420–469

```
422 Ветка препроцессора — #if WITH_EDITOR
423   Вызывает check(ExtractionCtx.TargetPlatformHash == FIoHash::Zero)
425 Если (const UBlendSpace* BlendSpace = Cast<UBlendSpace>(AnimationAssetPtr.Get()))
427   Объявляет — TArray<FBlendSampleData> BlendSamples;
428   Объявляет — int32 TriangulationIndex = 0;
429   Если (BlendSpace->GetSamplesFromBlendInput(BlendParameters, BlendSamples, TriangulationIndex, true))
431     Вызывает BlendSpace->ResetBlendSamples(BlendSamples, ToNormalizedTime(ExtractionCtx.CurrentTime), ExtractionCtx.bLooping, true)
432     Вызывает BlendSpace->GetAnimationPose(BlendSamples, ExtractionCtx, OutAnimPoseData)
434   Иначе
436     Вызывает UE_LOGF(LogPoseSearch, Error, "FAnimMontageSampler::ExtractPose: UBlendSpace %ls couldn't return a valid pose for BlendParameters (%.2f, %.2f, %.2f)", *BlendSpace->GetName(), BlendParameters.X, BlendParameters.Y, BlendParameters.Z)
437     Вызывает OutAnimPoseData.GetPose().ResetToRefPose()
440 Иначе
440   Если (const UAnimMontage* AnimMontage = Cast<UAnimMontage>(AnimationAssetPtr.Get()))
443     Если (AnimMontage->SlotAnimTracks.Num() != 1)
445       Вызывает UE_LOGF(LogPoseSearch, Error, "FAnimMontageSampler::ExtractPose: so far we support only montages with one SlotAnimTracks. %ls has %d", *AnimMontage->GetName(), AnimMontage->SlotAnimTracks.Num())
446       Вызывает OutAnimPoseData.GetPose().ResetToRefPose()
448     Иначе
450       Вызывает AnimMontage->SlotAnimTracks[0].AnimTrack.GetAnimationPose(OutAnimPoseData, ExtractionCtx)
453   Иначе
453     Если (const UAnimSequenceBase* SequenceBase = Cast<UAnimSequenceBase>(AnimationAssetPtr.Get()))
455       Объявляет — FAnimExtractContext SequenceContext = ExtractionCtx;
456       Ветка препроцессора — #if WITH_EDITOR
457         Если (Cast<UAnimSequence>(SequenceBase))
459           Вызывает check(SequenceBase->GetPackage()->HasAnyPackageFlags(PKG_Cooked) || PlatformHash != FIoHash::Zero)
460           Записывает в SequenceContext.TargetPlatformHash значение PlatformHash
463       Вызывает SequenceBase->GetAnimationPose(OutAnimPoseData, SequenceContext)
465     Иначе
467       Вызывает OutAnimPoseData.GetPose().ResetToRefPose()
```

<a id="sym-85750"></a>

## UE::PoseSearch::FAnimationAssetSampler::ExtractPose

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetSampler.cpp, строка 471 · function

```
void UE::PoseSearch::FAnimationAssetSampler::ExtractPose(float Time,FCompactPose & OutPose) const
```

AST с фрагментами · строки 471–494

```
473 Объявляет — UE::Anim::FStackAttributeContainer UnusedAtrribute;
474 Объявляет — FBlendedCurve UnusedCurve;
475 Вызывает UnusedCurve.InitFrom(OutPose.GetBoneContainer())
476 Объявляет — FAnimationPoseData AnimPoseData = { OutPose, UnusedCurve, UnusedAtrribute };
478 Объявляет — const bool bLoopable = IsLoopable();
479 Объявляет — const float WrappedOrClampedTime = WrapOrClampTime(Time, GetPlayLength(), bLoopable);
481 Объявляет — FDeltaTimeRecord DeltaTimeRecord;
482 Вызывает DeltaTimeRecord.Set(WrappedOrClampedTime, 0.f)
483 Объявляет — FAnimExtractContext ExtractionCtx(double(WrappedOrClampedTime), false, DeltaTimeRecord, bLoopable);
485 Ветка препроцессора — #if WITH_EDITOR
486   Записывает в ExtractionCtx.bExtractWithRootMotionProvider значение false
487   Записывает в ExtractionCtx.bEnforceCompressedDataSampling значение bEnforceCompressedDataSampling
488   Записывает в ExtractionCtx.TargetPlatform значение GetTargetPlatformManagerRef().GetRunningTargetPlatform()
491 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ExtractPose(ExtractionCtx, AnimPoseData);
493 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-85751"></a>

## UE::PoseSearch::FAnimationAssetSampler::ExtractPose

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetSampler.cpp, строка 496 · function

```
void UE::PoseSearch::FAnimationAssetSampler::ExtractPose(float Time,FCompactPose & OutPose,FBlendedCurve & OutCurve) const
```

AST с фрагментами · строки 496–518

```
498 Объявляет — UE::Anim::FStackAttributeContainer UnusedAtrribute;
499 Вызывает OutCurve.InitFrom(OutPose.GetBoneContainer())
500 Объявляет — FAnimationPoseData AnimPoseData = { OutPose, OutCurve, UnusedAtrribute };
502 Объявляет — const bool bLoopable = IsLoopable();
503 Объявляет — const float WrappedOrClampedTime = WrapOrClampTime(Time, GetPlayLength(), bLoopable);
505 Объявляет — FDeltaTimeRecord DeltaTimeRecord;
506 Вызывает DeltaTimeRecord.Set(WrappedOrClampedTime, 0.f)
507 Объявляет — FAnimExtractContext ExtractionCtx(double(WrappedOrClampedTime), false, DeltaTimeRecord, bLoopable);
509 Ветка препроцессора — #if WITH_EDITOR
510   Записывает в ExtractionCtx.bExtractWithRootMotionProvider значение false
511   Записывает в ExtractionCtx.bEnforceCompressedDataSampling значение bEnforceCompressedDataSampling
512   Записывает в ExtractionCtx.TargetPlatform значение GetTargetPlatformManagerRef().GetRunningTargetPlatform()
515 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ExtractPose(ExtractionCtx, AnimPoseData);
517 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-85752"></a>

## UE::PoseSearch::FAnimationAssetSampler::ExtractRootTransform

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetSampler.cpp, строка 520 · function

```
FTransform UE::PoseSearch::FAnimationAssetSampler::ExtractRootTransform(float Time) const
```

AST · строки 520–660

```
522 Объявляет — FTransform RootTransform = FTransform::Identity;
524 Если (const UBlendSpace* BlendSpace = Cast<UBlendSpace>(AnimationAssetPtr.Get()))
526   Если (IsLoopable())
528     Записывает в RootTransform значение ExtractBlendSpaceRootMotion(0.0f, Time, true, CachedPlayLength, AccumulatedRootTransform, RootTransformSamplingRate)
530   Иначе
532     Объявляет — const float ClampedTime = FMath::Clamp(Time, 0.0f, CachedPlayLength);
533     Объявляет — const float ExtrapolationTime = Time - ClampedTime;
537     Если (ExtrapolationTime < -SMALL_NUMBER)
539       Объявляет — FTransform SampleToExtrapolate = ExtractBlendSpaceRootMotionFromRange(0.0f, ExtrapolationSampleTime, AccumulatedRootTransform, RootTransformSamplingRate);
541       Объявляет — const FTransform ExtrapolatedRootMotion = UE::PoseSearch::ExtrapolateRootMotion( SampleToExtrapolate, 0.0f, ExtrapolationSampleTime, ExtrapolationTime);
545       Записывает в RootTransform значение ExtrapolatedRootMotion
547     Иначе
549       Записывает в RootTransform значение ExtractBlendSpaceRootMotionFromRange(0.0f, ClampedTime, AccumulatedRootTransform, RootTransformSamplingRate)
553       Если (ExtrapolationTime > SMALL_NUMBER)
555         Объявляет — FTransform SampleToExtrapolate = ExtractBlendSpaceRootMotionFromRange(CachedPlayLength - ExtrapolationSampleTime, CachedPlayLength, AccumulatedRootTransform, RootTransformSamplingRate);
557         Объявляет — const FTransform ExtrapolatedRootMotion = UE::PoseSearch::ExtrapolateRootMotion( SampleToExtrapolate, CachedPlayLength - ExtrapolationSampleTime, CachedPlayLength, ExtrapolationTime);
561         Записывает в RootTransform значение ExtrapolatedRootMotion * RootTransform
566 Иначе
566   Если (const UAnimMontage* AnimMontage = Cast<UAnimMontage>(AnimationAssetPtr.Get()))
568     Если (IsLoopable())
570       Записывает в RootTransform значение ExtractRootTransformInternal(AnimMontage, 0.f, Time, bEnforceCompressedDataSampling)
572     Иначе
574       Объявляет — const float PlayLength = GetPlayLength();
575       Объявляет — const float ClampedTime = FMath::Clamp(Time, 0.f, PlayLength);
576       Объявляет — const float ExtrapolationTime = Time - ClampedTime;
580       Если (ExtrapolationTime < -SMALL_NUMBER)
582         Объявляет — FTransform SampleToExtrapolate = ExtractRootTransformInternal(AnimMontage, 0.f, ExtrapolationSampleTime, bEnforceCompressedDataSampling);
584         Объявляет — const FTransform ExtrapolatedRootMotion = UE::PoseSearch::ExtrapolateRootMotion( SampleToExtrapolate, 0.0f, ExtrapolationSampleTime, ExtrapolationTime);
588         Записывает в RootTransform значение ExtrapolatedRootMotion
590       Иначе
592         Записывает в RootTransform значение ExtractRootTransformInternal(AnimMontage, 0.f, ClampedTime, bEnforceCompressedDataSampling)
596         Если (ExtrapolationTime > SMALL_NUMBER)
598           Объявляет — FTransform SampleToExtrapolate = ExtractRootTransformInternal(AnimMontage, PlayLength - ExtrapolationSampleTime, PlayLength, bEnforceCompressedDataSampling);
600           Объявляет — const FTransform ExtrapolatedRootMotion = UE::PoseSearch::ExtrapolateRootMotion( SampleToExtrapolate, PlayLength - ExtrapolationSampleTime, PlayLength, ExtrapolationTime);
604           Записывает в RootTransform значение ExtrapolatedRootMotion * RootTransform
609   Иначе
609     Если (const UAnimSequenceBase* SequenceBase = Cast<UAnimSequenceBase>(AnimationAssetPtr.Get()))
611       Объявляет — FAnimExtractContext ExtractionCtx(0.0, true, FDeltaTimeRecord(Time), true);
612       Ветка препроцессора — #if WITH_EDITOR
613         Записывает в ExtractionCtx.bEnforceCompressedDataSampling значение bEnforceCompressedDataSampling
614         Записывает в ExtractionCtx.TargetPlatformHash значение PlatformHash
617       Если (IsLoopable())
619         Записывает в RootTransform значение SequenceBase->ExtractRootMotion(ExtractionCtx)
621       Иначе
623         Объявляет — const float PlayLength = GetPlayLength();
624         Объявляет — const float ClampedTime = FMath::Clamp(Time, 0.0f, PlayLength);
625         Объявляет — const float ExtrapolationTime = Time - ClampedTime;
629         Если (ExtrapolationTime < -SMALL_NUMBER)
631           Объявляет — FTransform SampleToExtrapolate = SequenceBase->ExtractRootMotionFromRange(0.0f, ExtrapolationSampleTime, ExtractionCtx);
633           Объявляет — const FTransform ExtrapolatedRootMotion = UE::PoseSearch::ExtrapolateRootMotion( SampleToExtrapolate, 0.0f, ExtrapolationSampleTime, ExtrapolationTime);
637           Записывает в RootTransform значение ExtrapolatedRootMotion
639         Иначе
641           Записывает в RootTransform значение SequenceBase->ExtractRootMotionFromRange(0.0f, ClampedTime, ExtractionCtx)
645           Если (ExtrapolationTime > SMALL_NUMBER)
647             Объявляет — FTransform SampleToExtrapolate = SequenceBase->ExtractRootMotionFromRange(PlayLength - ExtrapolationSampleTime, PlayLength, ExtractionCtx);
649             Объявляет — const FTransform ExtrapolatedRootMotion = UE::PoseSearch::ExtrapolateRootMotion( SampleToExtrapolate, PlayLength - ExtrapolationSampleTime, PlayLength, ExtrapolationTime);
653             Записывает в RootTransform значение ExtrapolatedRootMotion * RootTransform
659 Возвращает RootTransform * RootTransformOrigin
```

<a id="sym-85753"></a>

## UE::PoseSearch::FAnimationAssetSampler::Process

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetSampler.cpp, строка 662 · function

```
void UE::PoseSearch::FAnimationAssetSampler::Process()
```

AST · строки 662–668

```
664 Если (const UBlendSpace* BlendSpace = Cast<UBlendSpace>(AnimationAssetPtr.Get()))
666   Вызывает ProcessRootTransform(BlendSpace, BlendParameters, CachedPlayLength, RootTransformSamplingRate, IsLoopable(), AccumulatedRootTransform, bEnforceCompressedDataSampling)
```

<a id="sym-85754"></a>

## UE::PoseSearch::FAnimationAssetSampler::ExtractAnimNotifyContext

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetSampler.cpp, строка 670 · function

```
void UE::PoseSearch::FAnimationAssetSampler::ExtractAnimNotifyContext(float Time,FAnimNotifyContext & PreAllocatedNotifyContext) const
```

AST · строки 670–719

```
672 Объявляет — float SampleTime = Time;
675 Записывает в PreAllocatedNotifyContext.TickRecord значение nullptr
676 Вызывает PreAllocatedNotifyContext.ActiveNotifies.Reset()
678 Если (const UBlendSpace* BlendSpace = Cast<UBlendSpace>(AnimationAssetPtr.Get()))
680   Если (BlendSpace->NotifyTriggerMode == ENotifyTriggerMode::HighestWeightedAnimation)
683     Объявляет — TArray<FBlendSampleData> BlendSamples;
684     Объявляет — int32 TriangulationIndex = 0;
685     Если (BlendSpace->GetSamplesFromBlendInput(BlendParameters, BlendSamples, TriangulationIndex, true))
688       Объявляет — const int32 HighestWeightIndex = GetHighestWeightSample(BlendSamples);
689       Объявляет — const FBlendSampleData& BlendSample = BlendSamples[HighestWeightIndex];
690       Если (BlendSample.Animation)
693         Если (CachedPlayLength > UE_KINDA_SMALL_NUMBER)
695           Записывает в SampleTime значение Time * (BlendSample.Animation->GetPlayLength() / CachedPlayLength)
699         Объявляет — const float ExtractionStartTime = FMath::Min(SampleTime, BlendSample.Animation->GetPlayLength()) - (ExtractionInterval * 0.5f);
700         Вызывает BlendSample.Animation->GetAnimNotifies(ExtractionStartTime, ExtractionInterval, PreAllocatedNotifyContext)
704   Иначе
706     Вызывает UE_LOGF(LogPoseSearch, Error, "FAnimationAssetSampler::ExtractAnimNotifyContext: Unsupported BlendSpace NotifyTriggerMode for '%ls'", *BlendSpace->GetName())
709 Иначе
709   Если (const UAnimSequenceBase* SequenceBase = Cast<UAnimSequenceBase>(AnimationAssetPtr.Get()))
712     Объявляет — const float ExtractionStartTime = FMath::Min(Time, SequenceBase->GetPlayLength()) - (ExtractionInterval * 0.5f);
713     Вызывает SequenceBase->GetAnimNotifies(ExtractionStartTime, ExtractionInterval, PreAllocatedNotifyContext)
715   Иначе
717     Вызывает checkNoEntry()
```

<a id="sym-85755"></a>

## UE::PoseSearch::FAnimationAssetSampler::ExtractAnimNotifyStates

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetSampler.cpp, строка 721 · function

```
void UE::PoseSearch::FAnimationAssetSampler::ExtractAnimNotifyStates(float Time,FAnimNotifyContext & PreAllocatedNotifyContext,const TFunction<bool (UAnimNotifyState *)> & ProcessAnimNotifyState) const
```

AST · строки 721–736

```
723 Вызывает ExtractAnimNotifyContext(Time, PreAllocatedNotifyContext)
726 Перебор — for (const FAnimNotifyEventReference& EventReference : PreAllocatedNotifyContext.ActiveNotifies)
728   Если (const FAnimNotifyEvent* NotifyEvent = EventReference.GetNotify())
730     Если (NotifyEvent->NotifyStateClass && !ProcessAnimNotifyState(NotifyEvent->NotifyStateClass))
732       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-85756"></a>

## UE::PoseSearch::FAnimationAssetSampler::ExtractAnimNotifyEvents

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetSampler.cpp, строка 738 · function

```
void UE::PoseSearch::FAnimationAssetSampler::ExtractAnimNotifyEvents(float Time,FAnimNotifyContext & PreAllocatedNotifyContext,const TFunction<bool (const FAnimNotifyEvent *)> & ProcessAnimNotifyEvent) const
```

AST · строки 738–753

```
740 Вызывает ExtractAnimNotifyContext(Time, PreAllocatedNotifyContext)
743 Перебор — for (const FAnimNotifyEventReference& EventReference : PreAllocatedNotifyContext.ActiveNotifies)
745   Если (const FAnimNotifyEvent* NotifyEvent = EventReference.GetNotify())
747     Если (!ProcessAnimNotifyEvent(NotifyEvent))
749       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-85757"></a>

## UE::PoseSearch::FAnimationAssetSampler::GetAllAnimNotifyEvents

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetSampler.cpp, строка 755 · function

```
TConstArrayView<FAnimNotifyEvent> UE::PoseSearch::FAnimationAssetSampler::GetAllAnimNotifyEvents() const
```

AST · строки 755–785

```
757 Если (const UBlendSpace* BlendSpace = Cast<UBlendSpace>(AnimationAssetPtr.Get()))
759   Если (BlendSpace->NotifyTriggerMode == ENotifyTriggerMode::HighestWeightedAnimation)
761     Объявляет — TArray<FBlendSampleData> BlendSamples;
762     Объявляет — int32 TriangulationIndex = 0;
763     Если (BlendSpace->GetSamplesFromBlendInput(BlendParameters, BlendSamples, TriangulationIndex, true))
766       Объявляет — const int32 HighestWeightIndex = GetHighestWeightSample(BlendSamples);
767       Объявляет — const FBlendSampleData& BlendSample = BlendSamples[HighestWeightIndex];
768       Если (BlendSample.Animation)
770         Возвращает BlendSample.Animation->Notifies
774   Иначе
776     Вызывает UE_LOGF(LogPoseSearch, Error, "FAnimationAssetSampler::GetAllAnimNotifyEvents: Unsupported BlendSpace NotifyTriggerMode for '%ls'", *BlendSpace->GetName())
779 Иначе
779   Если (const UAnimSequenceBase* SequenceBase = Cast<UAnimSequenceBase>(AnimationAssetPtr.Get()))
781     Возвращает SequenceBase->Notifies
784 Возвращает TConstArrayView<FAnimNotifyEvent>()
```

<a id="sym-85758"></a>

## UPoseSearchAssetSamplerLibrary::SamplePose

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetSamplerLibrary.cpp, строка 13 · function

```
FPoseSearchAssetSamplerPose UPoseSearchAssetSamplerLibrary::SamplePose(const FPoseSearchAssetSamplerInput Input,const UAnimInstance * AnimInstance)
```

AST · строки 13–47

```
15 Объявляет — using namespace UE::PoseSearch;
16 Если (!Input.Animation)
18   Вызывает UE_LOGF(LogPoseSearch, Error, "UPoseSearchAssetSamplerLibrary::SamplePose invalid Input.Animation")
19   Возвращает FPoseSearchAssetSamplerPose()
22 Если (Input.bMirrored && !Input.MirrorDataTable)
24   Вызывает UE_LOGF(LogPoseSearch, Error, "UPoseSearchAssetSamplerLibrary::SamplePose unable to mirror the pose from %ls at time %f because of invalid MirrorDataTable", *Input.Animation->GetName(), Input.AnimationTime)
25   Возвращает FPoseSearchAssetSamplerPose()
28 Если (AnimInstance)
30   Возвращает SamplePose(AnimInstance->GetRequiredBonesOnAnyThread(), Input)
33 Объявляет — const USkeleton* Skeleton = Input.Animation->GetSkeleton();
34 Объявляет — TArray<uint16> BoneIndices;
36 Объявляет — const int32 NumBones = Skeleton->GetReferenceSkeleton().GetNum();
37 Вызывает BoneIndices.SetNum(NumBones)
38 Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
40   Записывает в BoneIndices[BoneIndex] значение BoneIndex
43 Объявляет — FBoneContainer BoneContainer;
44 Вызывает BoneContainer.InitializeTo(BoneIndices, UE::Anim::FCurveFilterSettings(UE::Anim::ECurveFilterMode::DisallowAll), *Skeleton)
46 Возвращает SamplePose(BoneContainer, Input)
```

<a id="sym-85759"></a>

## UPoseSearchAssetSamplerLibrary::SamplePose

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetSamplerLibrary.cpp, строка 49 · function

```
FPoseSearchAssetSamplerPose UPoseSearchAssetSamplerLibrary::SamplePose(const FBoneContainer & BoneContainer,const FPoseSearchAssetSamplerInput Input)
```

AST · строки 49–84

```
51 Объявляет — using namespace UE::PoseSearch;
53 Объявляет — FMemMark Mark(FMemStack::Get());
56 Объявляет — constexpr bool bPreProcessRootTransform = true;
57 Объявляет — constexpr bool bEnforceCompressedDataSampling = false;
58 Объявляет — constexpr bool bUseRAWData = false;
60 Объявляет — const FAnimationAssetSampler Sampler(Input.Animation, Input.RootTransformOrigin, Input.BlendParameters, FAnimationAssetSampler::DefaultRootTransformSamplingRate, bPreProcessRootTransform, bEnforceCompressedDataSampling);
62 Объявляет — FPoseSearchAssetSamplerPose AssetSamplerPose;
63 Записывает в AssetSamplerPose.BoneContainer значение BoneContainer
64 Вызывает AssetSamplerPose.BoneContainer.SetUseRAWData(bUseRAWData)
66 Объявляет — FBlendedCurve Curve;
67 Объявляет — FCompactPose Pose;
68 Вызывает Pose.SetBoneContainer(&AssetSamplerPose.BoneContainer)
69 Вызывает Sampler.ExtractPose(Input.AnimationTime, Pose, Curve)
70 Записывает в AssetSamplerPose.RootTransform значение Sampler.ExtractRootTransform(Input.AnimationTime)
72 Если (Input.bMirrored)
74   Объявляет — const FMirrorDataCache MirrorDataCache(Input.MirrorDataTable, AssetSamplerPose.BoneContainer);
75   Вызывает MirrorDataCache.MirrorPose(Pose)
76   Записывает в AssetSamplerPose.RootTransform значение MirrorDataCache.MirrorTransform(AssetSamplerPose.RootTransform)
79 Вызывает AssetSamplerPose.Pose.CopyBonesFrom(Pose)
80 Вызывает AssetSamplerPose.ComponentSpacePose.InitPose(AssetSamplerPose.Pose)
81 Вызывает check(AssetSamplerPose.ComponentSpacePose.GetPose().IsValid())
83 Возвращает AssetSamplerPose
```

<a id="sym-85760"></a>

## UPoseSearchAssetSamplerLibrary::GetTransform

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetSamplerLibrary.cpp, строка 86 · function

```
FTransform UPoseSearchAssetSamplerLibrary::GetTransform(FPoseSearchAssetSamplerPose & AssetSamplerPose,FCompactPoseBoneIndex CompactPoseBoneIndex,EPoseSearchAssetSamplerSpace Space)
```

Возвращает результат GetTransform с аргументами AssetSamplerPose.ComponentSpacePose, AssetSamplerPose.RootTransform, CompactPoseBoneIndex, Space. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает GetTransform(AssetSamplerPose.ComponentSpacePose, AssetSamplerPose.RootTransform, CompactPoseBoneIndex, Space)
```

<a id="sym-85761"></a>

## UPoseSearchAssetSamplerLibrary::GetTransformByName

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetSamplerLibrary.cpp, строка 91 · function

```
FTransform UPoseSearchAssetSamplerLibrary::GetTransformByName(FPoseSearchAssetSamplerPose & AssetSamplerPose,FName BoneName,EPoseSearchAssetSamplerSpace Space)
```

AST · строки 91–119

```
93 Если (!AssetSamplerPose.Pose.IsValid())
95   Вызывает UE_LOGF(LogPoseSearch, Error, "UPoseSearchAssetSamplerLibrary::GetTransformByName invalid AssetSamplerPose.Pose")
96   Возвращает FTransform::Identity
99 Объявляет — const FBoneContainer& BoneContainer = AssetSamplerPose.Pose.GetBoneContainer();
100 Объявляет — const USkeleton* Skeleton = BoneContainer.GetSkeletonAsset();
102 Объявляет — FBoneReference BoneReference;
103 Записывает в BoneReference.BoneName значение BoneName
104 Вызывает BoneReference.Initialize(Skeleton)
105 Если (!BoneReference.HasValidSetup())
107   Вызывает UE_LOGF(LogPoseSearch, Error, "UPoseSearchAssetSamplerLibrary::GetTransformByName invalid BoneName %ls for Skeleton %ls", *BoneName.ToString(), *GetNameSafe(Skeleton))
108   Возвращает FTransform::Identity
111 Объявляет — const FCompactPoseBoneIndex CompactPoseBoneIndex = BoneContainer.GetCompactPoseIndexFromSkeletonPoseIndex(FSkeletonPoseBoneIndex(BoneReference.BoneIndex));
112 Если (!CompactPoseBoneIndex.IsValid())
114   Вызывает UE_LOGF(LogPoseSearch, Error, "UPoseSearchAssetSamplerLibrary::GetTransformByName invalid FCompactPoseBoneIndex for BoneName %ls for Skeleton %ls", *BoneName.ToString(), *GetNameSafe(Skeleton))
115   Возвращает FTransform::Identity
118 Возвращает GetTransform(AssetSamplerPose, CompactPoseBoneIndex, Space)
```

<a id="sym-85762"></a>

## UPoseSearchAssetSamplerLibrary::Draw

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetSamplerLibrary.cpp, строка 121 · function

```
void UPoseSearchAssetSamplerLibrary::Draw(const UAnimInstance * AnimInstance,FPoseSearchAssetSamplerPose & AssetSamplerPose)
```

AST · строки 121–134

```
123 Вызывает check(IsInGameThread())
125 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
126   Объявляет — static float DebugDrawSamplerRootAxisLength = 20.f;
127   Объявляет — static float DebugDrawSamplerSize = 6.f;
129   Если (AnimInstance)
131     Вызывает Draw(AnimInstance->GetWorld(), AssetSamplerPose.ComponentSpacePose, AssetSamplerPose.RootTransform)
```

<a id="sym-85763"></a>

## UPoseSearchAssetSamplerLibrary::VLogDraw

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchAssetSamplerLibrary.cpp, строка 137 · function

```
void UPoseSearchAssetSamplerLibrary::VLogDraw(const UObject * VLogContext,const USkeletalMeshComponent * Mesh,const TCHAR * VLogName,const FColor Color,float DebugDrawSamplerRootAxisLength)
```

AST · строки 137–171

```
139 Вызывает check(IsInGameThread())
141 Если (!Mesh)
143   Завершает вызов без значения
146 Объявляет — const USkinnedAsset* SkinnedAsset = Mesh->GetSkinnedAsset();
147 Если (!SkinnedAsset)
149   Завершает вызов без значения
152 Если (DebugDrawSamplerRootAxisLength > 0.f)
154   Объявляет — const FTransform& AxisWorldTransform = Mesh->GetComponentTransform();
155   Вызывает UE_VLOG_SEGMENT(VLogContext, VLogName, Display, AxisWorldTransform.GetTranslation(), AxisWorldTransform.GetTranslation() + AxisWorldTransform.GetScaledAxis(EAxis::X) * DebugDrawSamplerRootAxisLength, FColor::Red, TEXT(""))
156   Вызывает UE_VLOG_SEGMENT(VLogContext, VLogName, Display, AxisWorldTransform.GetTranslation(), AxisWorldTransform.GetTranslation() + AxisWorldTransform.GetScaledAxis(EAxis::Y) * DebugDrawSamplerRootAxisLength, FColor::Green, TEXT(""))
157   Вызывает UE_VLOG_SEGMENT(VLogContext, VLogName, Display, AxisWorldTransform.GetTranslation(), AxisWorldTransform.GetTranslation() + AxisWorldTransform.GetScaledAxis(EAxis::Z) * DebugDrawSamplerRootAxisLength, FColor::Blue, TEXT(""))
160 Объявляет — const int NumBones = Mesh->GetNumBones();
161 Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
163   Объявляет — const int32 ParentBoneIndex = SkinnedAsset->GetRefSkeleton().GetParentIndex(BoneIndex);
164   Если (ParentBoneIndex != INDEX_NONE)
166     Объявляет — const FTransform BoneWorldTransform = Mesh->GetBoneTransform(BoneIndex);
167     Объявляет — const FTransform ParentBoneWorldTransform = Mesh->GetBoneTransform(ParentBoneIndex);
168     Вызывает UE_VLOG_SEGMENT(VLogContext, VLogName, Display, BoneWorldTransform.GetTranslation(), ParentBoneWorldTransform.GetTranslation(), Color, TEXT(""))
```

<a id="sym-85764"></a>

## FPoseSearchConstraint::Initialize

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchConstraints.cpp, строка 6 · function

```
void FPoseSearchConstraint::Initialize(const UAnimNotifyState_PoseSearchConstraint * ConstraintNotifyState)
```

AST · строки 6–16

```
8 Записывает в FromSocketName значение ConstraintNotifyState->FromSocketName
9 Записывает в FromSocketRole значение ConstraintNotifyState->FromSocketRole
10 Записывает в ToSocketName значение ConstraintNotifyState->ToSocketName
11 Записывает в ToSocketRole значение ConstraintNotifyState->ToSocketRole
12 Записывает в TranslationWeight значение ConstraintNotifyState->TranslationWeight
13 Записывает в RotationWeight значение ConstraintNotifyState->RotationWeight
14 Записывает в RampUpTime значение ConstraintNotifyState->RampUpTime
15 Записывает в CoolDownTime значение ConstraintNotifyState->CoolDownTime
```

<a id="sym-85765"></a>

## FPoseSearchConstraint::GetSocketTransform

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchConstraints.cpp, строка 18 · function

```
const FTransform * FPoseSearchConstraint::GetSocketTransform(UE::PoseSearch::FRole Role,FName SocketName) const
```

AST · строки 18–31

```
20 Если (FromSocketRole == Role && FromSocketName == SocketName)
22   Возвращает &FromSocketTransform
25 Если (ToSocketRole == Role && ToSocketName == SocketName)
27   Возвращает &ToSocketTransform
30 Возвращает nullptr
```

<a id="sym-85766"></a>

## UE::PoseSearch::GetAnimContext

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 20 · function

```
const UObject * UE::PoseSearch::GetAnimContext(const FChooserEvaluationContext * Context)
```

AST · строки 20–24

```
22 Вызывает check(Context)
23 Возвращает Context->GetFirstObjectParam()
```

<a id="sym-85767"></a>

## UE::PoseSearch::GetContextTransform

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 26 · function

```
const FTransform & UE::PoseSearch::GetContextTransform(const UObject * AnimContext,bool bCheckIsInGameThread)
```

Границы Ctags · строки 26–50

```
28 Вызывает check(!bCheckIsInGameThread || IsInGameThread())
30 Если (const UAnimInstance* AnimInstance = Cast<UAnimInstance>(AnimContext))
32   Возвращает AnimInstance->GetSkelMeshComponent()->GetComponentTransform()
35 Если (const UActorComponent* ActorComponent = Cast<UActorComponent>(AnimContext))
37   Объявляет — const AActor* Actor = ActorComponent->GetOwner();
38   Вызывает check(Actor)
40   Если (const USkeletalMeshComponent* SkeletalMeshComponent = Actor->GetComponentByClass<USkeletalMeshComponent>())
42     Возвращает SkeletalMeshComponent->GetComponentTransform()
45   Возвращает ActorComponent->GetOwner()->GetTransform()
48 Вызывает unimplemented()
49 Возвращает FTransform::Identity
```

<a id="sym-85768"></a>

## UE::PoseSearch::GetContextSkeleton

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 52 · function

```
const USkeleton * UE::PoseSearch::GetContextSkeleton(const UObject * AnimContext,bool bCheckIsInGameThread)
```

AST с фрагментами · строки 52–77

```
54 Вызывает check(!bCheckIsInGameThread || IsInGameThread())
56 Объявляет — const USkeleton* Skeleton = nullptr;
57 Если (const UAnimInstance* AnimInstance = Cast<UAnimInstance>(AnimContext))
59   Записывает в Skeleton значение AnimInstance->GetRequiredBonesOnAnyThread().GetSkeletonAsset()
61 Иначе
61   Если (const UActorComponent* ActorComponent = Cast<UActorComponent>(AnimContext))
63     Объявляет — const AActor* Actor = ActorComponent->GetOwner();
64     Вызывает check(Actor)
66     Если (const USkeletalMeshComponent* SkeletalMeshComponent = Actor->GetComponentByClass<USkeletalMeshComponent>())
68       Если (const USkeletalMesh* SkeletalMesh = SkeletalMeshComponent->GetSkeletalMeshAsset())
70         Записывает в Skeleton значение SkeletalMesh->GetSkeleton()
75 Вызывает check(Skeleton)
76 Возвращает Skeleton
```

<a id="sym-85769"></a>

## UE::PoseSearch::GetContextSkeletalMeshComponent

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 79 · function

```
const USkeletalMeshComponent * UE::PoseSearch::GetContextSkeletalMeshComponent(const UObject * AnimContext,bool bCheckIsInGameThread)
```

AST · строки 79–98

```
81 Вызывает check(!bCheckIsInGameThread || IsInGameThread())
83 Объявляет — const USkeletalMeshComponent* SkeletalMeshComponent = nullptr;
84 Если (const UAnimInstance* AnimInstance = Cast<UAnimInstance>(AnimContext))
86   Записывает в SkeletalMeshComponent значение AnimInstance->GetSkelMeshComponent()
88 Иначе
88   Если (const UActorComponent* ActorComponent = Cast<UActorComponent>(AnimContext))
90     Объявляет — const AActor* Actor = ActorComponent->GetOwner();
91     Вызывает check(Actor)
93     Записывает в SkeletalMeshComponent значение Actor->GetComponentByClass<USkeletalMeshComponent>()
96 Вызывает check(SkeletalMeshComponent)
97 Возвращает SkeletalMeshComponent
```

<a id="sym-85770"></a>

## UE::PoseSearch::GetBoneContainer

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 100 · function

```
const FBoneContainer UE::PoseSearch::GetBoneContainer(const UObject * AnimContext,bool bCheckIsInGameThread)
```

AST · строки 100–126

```
102 Вызывает check(!bCheckIsInGameThread || IsInGameThread())
104 Если (const UAnimInstance* AnimInstance = Cast<UAnimInstance>(AnimContext))
106   Возвращает AnimInstance->GetRequiredBonesOnAnyThread()
109 Если (const UActorComponent* ActorComponent = Cast<UActorComponent>(AnimContext))
111   Объявляет — const AActor* Actor = ActorComponent->GetOwner();
112   Вызывает check(Actor)
114   Если (const USkeletalMeshComponent* SkeletalMeshComponent = Actor->GetComponentByClass<USkeletalMeshComponent>())
116     Если (USkeletalMesh* SkeletalMesh = SkeletalMeshComponent->GetSkeletalMeshAsset())
118       Возвращает FBoneContainer(SkeletalMeshComponent->RequiredBones, UE::Anim::FCurveFilterSettings(UE::Anim::ECurveFilterMode::DisallowAll), *SkeletalMesh->GetSkeleton())
121   Возвращает FBoneContainer()
124 Вызывает unimplemented()
125 Возвращает FBoneContainer()
```

<a id="sym-85771"></a>

## UE::PoseSearch::GetContextOwningActor

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 128 · function

```
const AActor * UE::PoseSearch::GetContextOwningActor(const UObject * AnimContext,bool bCheckIsInGameThread)
```

AST · строки 128–143

```
130 Вызывает check(!bCheckIsInGameThread || IsInGameThread())
132 Если (const UAnimInstance* AnimInstance = Cast<UAnimInstance>(AnimContext))
134   Возвращает AnimInstance->GetOwningActor()
137 Если (const UActorComponent* AnimNextComponent = Cast<UActorComponent>(AnimContext))
139   Возвращает AnimNextComponent->GetOwner()
142 Возвращает nullptr
```

<a id="sym-85772"></a>

## UE::PoseSearch::GetContextLocation

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 145 · function

```
FVector UE::PoseSearch::GetContextLocation(const UObject * AnimContext,bool bCheckIsInGameThread)
```

AST · строки 145–148

```
147 Возвращает GetContextTransform(AnimContext, bCheckIsInGameThread).GetLocation()
```

<a id="sym-85773"></a>

## UE::PoseSearch::UAnimInstanceProxyProvider::GetAnimInstanceProxy

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 155 · function

```
FAnimInstanceProxy * UE::PoseSearch::UAnimInstanceProxyProvider::GetAnimInstanceProxy(const UAnimInstance * AnimInstance)
```

AST · строки 155–163

```
157 Если (AnimInstance)
160   Возвращает &static_cast<UAnimInstanceProxyProvider*>(const_cast<UAnimInstance*>(AnimInstance))->GetProxyOnAnyThread<FAnimInstanceProxy>()
162 Возвращает nullptr
```

<a id="sym-85774"></a>

## UE::PoseSearch::GetAnimInstanceProxy

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 166 · function

```
FAnimInstanceProxy * UE::PoseSearch::GetAnimInstanceProxy(TConstArrayView<FChooserEvaluationContext * > Contexts)
```

AST · строки 166–173

```
168 Если (!Contexts.IsEmpty())
170   Возвращает UAnimInstanceProxyProvider::GetAnimInstanceProxy(Cast<UAnimInstance>(GetAnimContext(Contexts[0])))
172 Возвращает nullptr
```

<a id="sym-85775"></a>

## UE::PoseSearch::GetMesh

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 175 · function

```
const USkinnedMeshComponent * UE::PoseSearch::GetMesh(TConstArrayView<FChooserEvaluationContext * > Contexts,int32 RoleIndex=0)
```

AST · строки 175–178

```
177 Возвращает Cast<USkinnedMeshComponent>(GetAnimContext(Contexts[RoleIndex]))
```

<a id="sym-85776"></a>

## UE::PoseSearch::GetWorld

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 180 · function

```
const UWorld * UE::PoseSearch::GetWorld(TConstArrayView<FChooserEvaluationContext * > AnimContexts)
```

AST · строки 180–187

```
182 Если (const UActorComponent* ActorComponent = Cast<UActorComponent>(GetAnimContext(AnimContexts[0])))
184   Возвращает ActorComponent->GetWorld()
186 Возвращает nullptr
```

<a id="sym-85777"></a>

## UE::PoseSearch::FDebugDrawParams::FDebugDrawParams

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 191 · function

```
UE::PoseSearch::FDebugDrawParams::FDebugDrawParams(TConstArrayView<FChooserEvaluationContext * > InAnimContexts,TConstArrayView<const IPoseHistory * > InPoseHistories,const FRoleToIndex & InRoleToIndex,const UPoseSearchDatabase * InDatabase,EDrawContext InDrawContext)
```

AST · строки 191–195

```
192 Инициализирует — : FDebugDrawParams()
194 Вызывает Init(InAnimContexts, InPoseHistories, InRoleToIndex, InDatabase, InDrawContext)
```

<a id="sym-85778"></a>

## UE::PoseSearch::FDebugDrawParams::FDebugDrawParams

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 197 · function

```
UE::PoseSearch::FDebugDrawParams::FDebugDrawParams(const FDebugDrawParams & Other)
```

AST · строки 197–207

```
198 Инициализирует — : AnimContexts(Other.AnimContexts) , PoseHistories(Other.PoseHistories) , RoleToIndex(Other.RoleToIndex) , Database(Other.Database) , DrawContext(Other.DrawContext) , DynamicWeightsSqrtBuffer(Other.DynamicWeightsSqrtBuffer)
206 Записывает в DynamicWeightsSqrt значение DynamicWeightsSqrtBuffer
```

<a id="sym-85779"></a>

## UE::PoseSearch::FDebugDrawParams::FDebugDrawParams

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 209 · function

```
UE::PoseSearch::FDebugDrawParams::FDebugDrawParams(FDebugDrawParams && Other)
```

AST · строки 209–221

```
210 Инициализирует — : AnimContexts(MoveTemp(Other.AnimContexts)) , PoseHistories(MoveTemp(Other.PoseHistories)) , RoleToIndex(MoveTemp(Other.RoleToIndex)) , Database(Other.Database) , DrawContext(Other.DrawContext) , DynamicWeightsSqrtBuffer(MoveTemp(Other.DynamicWeightsSqrtBuffer))
218 Записывает в DynamicWeightsSqrt значение DynamicWeightsSqrtBuffer
220 Записывает в Other.Database значение nullptr
```

<a id="sym-85780"></a>

## UE::PoseSearch::FDebugDrawParams::operator =

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 223 · function

```
FDebugDrawParams & UE::PoseSearch::FDebugDrawParams::operator =(const FDebugDrawParams & Other)
```

Границы Ctags · строки 223–231

```
225 Если (this != &Other)
227   Вызывает this->~FDebugDrawParams()
228   Операция — new(this) FDebugDrawParams(Other)
230 Возвращает *this
```

<a id="sym-85781"></a>

## UE::PoseSearch::FDebugDrawParams::operator =

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 233 · function

```
FDebugDrawParams & UE::PoseSearch::FDebugDrawParams::operator =(FDebugDrawParams && Other)
```

Границы Ctags · строки 233–241

```
235 Если (this != &Other)
237   Вызывает this->~FDebugDrawParams()
238   Операция — new(this) FDebugDrawParams(MoveTemp(Other))
240 Возвращает *this
```

<a id="sym-85782"></a>

## UE::PoseSearch::FDebugDrawParams::Init

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 243 · function

```
void UE::PoseSearch::FDebugDrawParams::Init(TConstArrayView<FChooserEvaluationContext * > InAnimContexts,TConstArrayView<const IPoseHistory * > InPoseHistories,const FRoleToIndex & InRoleToIndex,const UPoseSearchDatabase * InDatabase,EDrawContext InDrawContext)
```

AST · строки 243–259

```
245 Записывает в AnimContexts значение InAnimContexts
246 Записывает в PoseHistories значение InPoseHistories
247 Записывает в RoleToIndex значение InRoleToIndex
248 Записывает в Database значение InDatabase
249 Записывает в DrawContext значение InDrawContext
251 Вызывает check(RoleToIndex.Num() == PoseHistories.Num())
252 Вызывает check(IsValid(RoleToIndex))
254 Если (const UPoseSearchSchema* Schema = GetSchema())
256   Вызывает DynamicWeightsSqrtBuffer.SetNum(Schema->SchemaCardinality)
257   Записывает в DynamicWeightsSqrt значение Database->CalculateDynamicWeightsSqrt(DynamicWeightsSqrtBuffer)
```

<a id="sym-85783"></a>

## UE::PoseSearch::FDebugDrawParams::CanDraw

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 261 · function

```
bool UE::PoseSearch::FDebugDrawParams::CanDraw() const
```

AST · строки 261–264

```
263 Возвращает !AnimContexts.IsEmpty() && !RoleToIndex.IsEmpty() && Database && Database->Schema
```

<a id="sym-85784"></a>

## UE::PoseSearch::FDebugDrawParams::GetSearchIndex

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 266 · function

```
const FSearchIndex * UE::PoseSearch::FDebugDrawParams::GetSearchIndex() const
```

AST · строки 266–269

```
268 Возвращает Database ? &Database->GetSearchIndex() : nullptr
```

<a id="sym-85785"></a>

## UE::PoseSearch::FDebugDrawParams::GetSchema

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 271 · function

```
const UPoseSearchSchema * UE::PoseSearch::FDebugDrawParams::GetSchema() const
```

Выбирает возвращаемое выражение по условию Database. При истинном условии вычисляется Database->Schema, при ложном — nullptr.

AST · строки 271–274

```
273 Возвращает Database ? Database->Schema : nullptr
```

<a id="sym-85786"></a>

## UE::PoseSearch::FDebugDrawParams::ExtractPermutationTime

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 276 · function

```
float UE::PoseSearch::FDebugDrawParams::ExtractPermutationTime(TConstArrayView<float> PoseVector) const
```

AST · строки 276–295

```
278 Если (const UPoseSearchSchema* Schema = GetSchema())
280   Если (const UPoseSearchFeatureChannel_PermutationTime* FoundPermutationTime = static_cast<const UPoseSearchFeatureChannel_PermutationTime*>( Schema->FindChannel([](const UPoseSearchFeatureChannel* Channel) -> const UPoseSearchFeatureChannel_PermutationTime* { if (const UPoseSearchFeatureChannel_PermutationTime* PermutationTime = Cast<UPoseSearchFeatureChannel_PermutationTime>(Channel)) { return PermutationTime; } return nullptr; })))
290     Вызывает check(FoundPermutationTime->GetChannelCardinality() == 1)
291     Возвращает FFeatureVectorHelper::DecodeFloat(PoseVector, FoundPermutationTime->GetChannelDataOffset())
294 Возвращает 0.f
```

<a id="sym-85787"></a>

## UE::PoseSearch::FDebugDrawParams::ExtractPermutationTime::__anon6ce1f2610102

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 282 · function

```
const UPoseSearchFeatureChannel_PermutationTime * UE::PoseSearch::FDebugDrawParams::ExtractPermutationTime::__anon6ce1f2610102(const UPoseSearchFeatureChannel* Channel)
```

Лямбда AST · строки 282–288

```
281 Захват лямбды — []
283 Если (const UPoseSearchFeatureChannel_PermutationTime* PermutationTime = Cast<UPoseSearchFeatureChannel_PermutationTime>(Channel))
285   Возвращает PermutationTime
287 Возвращает nullptr
```

<a id="sym-85788"></a>

## UE::PoseSearch::FDebugDrawParams::ExtractPosition

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 297 · function

```
FVector UE::PoseSearch::FDebugDrawParams::ExtractPosition(TConstArrayView<float> PoseVector,float SampleTimeOffset,int8 SchemaBoneIdx,const FRole & Role,EPermutationTimeType PermutationTimeType,int32 SamplingAttributeId,float PermutationSampleTimeOffset) const
```

AST · строки 297–356

```
300 Вызывает check(PermutationTimeType != EPermutationTimeType::UsePermutationTime)
301 Если (const UPoseSearchSchema* Schema = GetSchema())
305   Если (const UPoseSearchFeatureChannel_Position* FoundPosition = static_cast<const UPoseSearchFeatureChannel_Position*>( Schema->FindChannel([SampleTimeOffset, SchemaBoneIdx, &Role, PermutationTimeType, SamplingAttributeId](const UPoseSearchFeatureChannel* Channel) -> const UPoseSearchFeatureChannel_Position* { if (const UPoseSearchFeatureChannel_Position* Position = Cast<UPoseSearchFeatureChannel_Position>(Channel)) { if (Position->SchemaBoneIdx == SchemaBoneIdx && Position->SampleTimeOffset == SampleTimeOffset && Position->OriginTimeOffset == 0.f && Position->PermutationTimeType == PermutationTimeType && Position->SamplingAttributeId == SamplingAttributeId && Position->SchemaOriginBoneIdx == RootSchemaBoneIdx && Position->SampleRole == Role && Position->OriginRole == Role) { return Position; } } return nullptr; })))
325     Объявляет — const FVector BonePosition = FFeatureVectorHelper::DecodeVector(PoseVector, FoundPosition->GetChannelDataOffset(), FoundPosition->ComponentStripping);
326     Объявляет — const FVector WorldBonePosition = GetRootBoneTransform(FoundPosition->SampleRole).TransformPosition(BonePosition);
327     Возвращает WorldBonePosition
330   Если (const int32* RoleIndex = RoleToIndex.Find(Role))
332     Объявляет — const IPoseHistory* PoseHistory = PoseHistories[*RoleIndex];
333     Вызывает check(PoseHistory)
335     Если (const USkeleton* Skeleton = Schema->GetSkeleton(Role))
337       Объявляет — const FBoneIndexType BoneIndexType = SchemaBoneIdx == TrajectorySchemaBoneIdx ? ComponentSpaceIndexType : Schema->GetBoneReferences(Role)[SchemaBoneIdx].BoneIndex;
339       Объявляет — FTransform WorldBoneTransform;
340       Если (PoseHistory->GetTransformAtTime(SampleTimeOffset + PermutationSampleTimeOffset, WorldBoneTransform, Skeleton, BoneIndexType, WorldSpaceIndexType))
342         Возвращает WorldBoneTransform.GetTranslation()
346     Если (SchemaBoneIdx > RootSchemaBoneIdx)
348       Если (const USkinnedMeshComponent* Mesh = GetMesh(AnimContexts, *RoleIndex))
350         Возвращает Mesh->GetSocketTransform(Schema->GetBoneReferences(Role)[SchemaBoneIdx].BoneName).GetTranslation()
355 Возвращает GetRootBoneTransform(Role, SampleTimeOffset + PermutationSampleTimeOffset).GetTranslation()
```

<a id="sym-85789"></a>

## UE::PoseSearch::FDebugDrawParams::ExtractPosition::__anon6ce1f2610202

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 307 · function

```
const UPoseSearchFeatureChannel_Position * UE::PoseSearch::FDebugDrawParams::ExtractPosition::__anon6ce1f2610202(const UPoseSearchFeatureChannel* Channel)
```

Лямбда AST · строки 307–323

```
306 Захват лямбды — [SampleTimeOffset, SchemaBoneIdx, &Role, PermutationTimeType, SamplingAttributeId]
308 Если (const UPoseSearchFeatureChannel_Position* Position = Cast<UPoseSearchFeatureChannel_Position>(Channel))
310   Если (Position->SchemaBoneIdx == SchemaBoneIdx && Position->SampleTimeOffset == SampleTimeOffset && Position->OriginTimeOffset == 0.f && Position->PermutationTimeType == PermutationTimeType && Position->SamplingAttributeId == SamplingAttributeId && Position->SchemaOriginBoneIdx == RootSchemaBoneIdx && Position->SampleRole == Role && Position->OriginRole == Role)
319     Возвращает Position
322 Возвращает nullptr
```

<a id="sym-85790"></a>

## UE::PoseSearch::FDebugDrawParams::ExtractRotation

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 358 · function

```
FQuat UE::PoseSearch::FDebugDrawParams::ExtractRotation(TConstArrayView<float> PoseVector,float SampleTimeOffset,int8 SchemaBoneIdx,const FRole & Role,EPermutationTimeType PermutationTimeType,int32 SamplingAttributeId,float PermutationSampleTimeOffset) const
```

AST · строки 358–496

```
361 Вызывает check(PermutationTimeType != EPermutationTimeType::UsePermutationTime)
362 Если (const UPoseSearchSchema* Schema = GetSchema())
364   Объявляет — int32 HeadingAxisFoundNum = 0;
365   Объявляет — const UPoseSearchFeatureChannel_Heading* FoundHeading[int32(EHeadingAxis::Num)] = { nullptr };
366   Объявляет — FVector DecodedHeading[int32(EHeadingAxis::Num)] = { FVector::ZeroVector };
367   Цикл — for (int32 HeadingAxis = 0; HeadingAxis < int32(EHeadingAxis::Num); ++HeadingAxis)
372     Вызывает Schema->FindChannel([SampleTimeOffset, SchemaBoneIdx, &Role, PermutationTimeType, SamplingAttributeId, HeadingAxis, PoseVector, &FoundHeading, &DecodedHeading](const UPoseSearchFeatureChannel* Channel) -> const UPoseSearchFeatureChannel_Heading* { const UPoseSearchFeatureChannel_Heading* Heading = Cast<UPoseSearchFeatureChannel_Heading>(Channel); if (Heading && Heading->SchemaBoneIdx == SchemaBoneIdx && Heading->SampleTimeOffset == SampleTimeOffset && Heading->OriginTimeOffset == 0.f && Heading->PermutationTimeType == PermutationTimeType && Heading->SamplingAttributeId == SamplingAttributeId && Heading->SchemaOriginBoneIdx == RootSchemaBoneIdx && Heading->SampleRole == Role && Heading->OriginRole == Role && int32(Heading->HeadingAxis) == HeadingAxis) { FVector DecodedHeadingValue = FFeatureVectorHelper::DecodeVector(PoseVector, Heading->GetChannelDataOffset(), Heading->ComponentStripping); if (DecodedHeadingValue.Normalize()) { FoundHeading[HeadingAxis] = Heading; DecodedHeading[HeadingAxis] = DecodedHeadingValue; return Heading; } } return nullptr; })
397     Если (FoundHeading[HeadingAxis])
399       Операция — ++HeadingAxisFoundNum
400       Если (HeadingAxisFoundNum == 2)
403         Выходит из ближайшего цикла или switch — break;
408   Если (HeadingAxisFoundNum > 0)
410     Объявляет — bool bAbleToReconstructMissingAxis = true;
411     Если (HeadingAxisFoundNum == 2)
414       Если (!FoundHeading[int32(EHeadingAxis::X)])
416         Записывает в DecodedHeading[int32(EHeadingAxis::X)] значение FVector::CrossProduct(DecodedHeading[int32(EHeadingAxis::Y)], DecodedHeading[int32(EHeadingAxis::Z)])
417         Обновляет bAbleToReconstructMissingAxis операцией &= с DecodedHeading[int32(EHeadingAxis::X)].Normalize()
419       Иначе
419         Если (!FoundHeading[int32(EHeadingAxis::Y)])
421           Записывает в DecodedHeading[int32(EHeadingAxis::Y)] значение FVector::CrossProduct(DecodedHeading[int32(EHeadingAxis::Z)], DecodedHeading[int32(EHeadingAxis::X)])
422           Обновляет bAbleToReconstructMissingAxis операцией &= с DecodedHeading[int32(EHeadingAxis::Y)].Normalize()
424         Иначе
426           Записывает в DecodedHeading[int32(EHeadingAxis::Z)] значение FVector::CrossProduct(DecodedHeading[int32(EHeadingAxis::X)], DecodedHeading[int32(EHeadingAxis::Y)])
427           Обновляет bAbleToReconstructMissingAxis операцией &= с DecodedHeading[int32(EHeadingAxis::Z)].Normalize()
430     Иначе
432       Вызывает check(HeadingAxisFoundNum == 1)
435       Если (FoundHeading[int32(EHeadingAxis::X)])
437         Записывает в DecodedHeading[int32(EHeadingAxis::Y)] значение FVector::CrossProduct(FVector::ZAxisVector, DecodedHeading[int32(EHeadingAxis::X)])
438         Обновляет bAbleToReconstructMissingAxis операцией &= с DecodedHeading[int32(EHeadingAxis::Y)].Normalize()
439         Записывает в DecodedHeading[int32(EHeadingAxis::Z)] значение FVector::CrossProduct(DecodedHeading[int32(EHeadingAxis::X)], DecodedHeading[int32(EHeadingAxis::Y)])
440         Обновляет bAbleToReconstructMissingAxis операцией &= с DecodedHeading[int32(EHeadingAxis::Z)].Normalize()
442       Иначе
442         Если (FoundHeading[int32(EHeadingAxis::Y)])
444           Записывает в DecodedHeading[int32(EHeadingAxis::X)] значение FVector::CrossProduct(DecodedHeading[int32(EHeadingAxis::Y)], FVector::ZAxisVector)
445           Обновляет bAbleToReconstructMissingAxis операцией &= с DecodedHeading[int32(EHeadingAxis::X)].Normalize()
446           Записывает в DecodedHeading[int32(EHeadingAxis::Z)] значение FVector::CrossProduct(DecodedHeading[int32(EHeadingAxis::X)], DecodedHeading[int32(EHeadingAxis::Y)])
447           Обновляет bAbleToReconstructMissingAxis операцией &= с DecodedHeading[int32(EHeadingAxis::Z)].Normalize()
449         Иначе
451           Записывает в DecodedHeading[int32(EHeadingAxis::X)] значение FVector::CrossProduct(FVector::YAxisVector, DecodedHeading[int32(EHeadingAxis::Z)])
452           Обновляет bAbleToReconstructMissingAxis операцией &= с DecodedHeading[int32(EHeadingAxis::X)].Normalize()
453           Записывает в DecodedHeading[int32(EHeadingAxis::Y)] значение FVector::CrossProduct(DecodedHeading[int32(EHeadingAxis::Z)], DecodedHeading[int32(EHeadingAxis::X)])
454           Обновляет bAbleToReconstructMissingAxis операцией &= с DecodedHeading[int32(EHeadingAxis::Y)].Normalize()
458     Если (bAbleToReconstructMissingAxis)
462       Объявляет — const FMatrix RotMatrix(DecodedHeading[int32(EHeadingAxis::X)], DecodedHeading[int32(EHeadingAxis::Y)], DecodedHeading[int32(EHeadingAxis::Z)], FVector::ZeroVector);
463       Объявляет — const FQuat RotQuat(RotMatrix);
464       Объявляет — const FQuat RotQuatWorld = RotQuat * GetRootBoneTransform(Role).GetRotation();
465       Возвращает RotQuatWorld
469   Если (const int32* RoleIndex = RoleToIndex.Find(Role))
471     Объявляет — const IPoseHistory* PoseHistory = PoseHistories[*RoleIndex];
472     Вызывает check(PoseHistory)
474     Если (const USkeleton* Skeleton = Schema->GetSkeleton(Role))
476       Объявляет — const FBoneIndexType BoneIndexType = SchemaBoneIdx == TrajectorySchemaBoneIdx ? ComponentSpaceIndexType : Schema->GetBoneReferences(Role)[SchemaBoneIdx].BoneIndex;
478       Объявляет — FTransform WorldBoneTransform;
479       Если (PoseHistory->GetTransformAtTime(SampleTimeOffset + PermutationSampleTimeOffset, WorldBoneTransform, Skeleton, BoneIndexType, WorldSpaceIndexType))
481         Возвращает WorldBoneTransform.GetRotation()
485     Если (SchemaBoneIdx > RootSchemaBoneIdx)
487       Если (const USkinnedMeshComponent* Mesh = GetMesh(AnimContexts, *RoleIndex))
489         Возвращает Mesh->GetSocketTransform(Schema->GetBoneReferences(Role)[SchemaBoneIdx].BoneName).GetRotation()
495 Возвращает GetRootBoneTransform(Role, SampleTimeOffset + PermutationSampleTimeOffset).GetRotation()
```

<a id="sym-85791"></a>

## UE::PoseSearch::FDebugDrawParams::ExtractRotation::__anon6ce1f2610302

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 373 · function

```
const UPoseSearchFeatureChannel_Heading * UE::PoseSearch::FDebugDrawParams::ExtractRotation::__anon6ce1f2610302(const UPoseSearchFeatureChannel* Channel)
```

Лямбда AST · строки 373–395

```
372 Захват лямбды — [SampleTimeOffset, SchemaBoneIdx, &Role, PermutationTimeType, SamplingAttributeId, HeadingAxis, PoseVector, &FoundHeading, &DecodedHeading]
374 Объявляет — const UPoseSearchFeatureChannel_Heading* Heading = Cast<UPoseSearchFeatureChannel_Heading>(Channel);
375 Если (Heading && Heading->SchemaBoneIdx == SchemaBoneIdx && Heading->SampleTimeOffset == SampleTimeOffset && Heading->OriginTimeOffset == 0.f && Heading->PermutationTimeType == PermutationTimeType && Heading->SamplingAttributeId == SamplingAttributeId && Heading->SchemaOriginBoneIdx == RootSchemaBoneIdx && Heading->SampleRole == Role && Heading->OriginRole == Role && int32(Heading->HeadingAxis) == HeadingAxis)
386   Объявляет — FVector DecodedHeadingValue = FFeatureVectorHelper::DecodeVector(PoseVector, Heading->GetChannelDataOffset(), Heading->ComponentStripping);
387   Если (DecodedHeadingValue.Normalize())
389     Записывает в FoundHeading[HeadingAxis] значение Heading
390     Записывает в DecodedHeading[HeadingAxis] значение DecodedHeadingValue
391     Возвращает Heading
394 Возвращает nullptr
```

<a id="sym-85792"></a>

## UE::PoseSearch::FDebugDrawParams::GetRootBoneTransform

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 498 · function

```
FTransform UE::PoseSearch::FDebugDrawParams::GetRootBoneTransform(const FRole & Role,float SampleTimeOffset) const
```

AST · строки 498–507

```
500 Объявляет — FTransform RootBoneTransform = FTransform::Identity;
502 Если (const int32* RoleIndex = RoleToIndex.Find(Role))
504   Вызывает PoseHistories[*RoleIndex]->GetTransformAtTime(SampleTimeOffset, RootBoneTransform, nullptr, RootBoneIndexType, WorldSpaceIndexType)
506 Возвращает RootBoneTransform
```

<a id="sym-85793"></a>

## UE::PoseSearch::FDebugDrawParams::DrawLine

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 509 · function

```
void UE::PoseSearch::FDebugDrawParams::DrawLine(const FVector & LineStart,const FVector & LineEnd,const FColor & Color,float Thickness) const
```

AST · строки 509–523

```
511 Если (Color.A > 0)
513   Если (FAnimInstanceProxy* AnimInstanceProxy = GetAnimInstanceProxy(AnimContexts))
515     Вызывает AnimInstanceProxy->AnimDrawDebugLine(LineStart, LineEnd, Color, false, 0.f, Thickness, SDPG_Foreground)
517   Иначе
517     Если (const UWorld* World = GetWorld(AnimContexts))
520       Вызывает DrawDebugLine(World, LineStart, LineEnd, Color, false, 0.f, SDPG_Foreground, Thickness)
```

<a id="sym-85794"></a>

## UE::PoseSearch::FDebugDrawParams::DrawPoint

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 525 · function

```
void UE::PoseSearch::FDebugDrawParams::DrawPoint(const FVector & Position,const FColor & Color,float Thickness) const
```

AST · строки 525–539

```
527 Если (Color.A > 0)
529   Если (FAnimInstanceProxy* AnimInstanceProxy = GetAnimInstanceProxy(AnimContexts))
531     Вызывает AnimInstanceProxy->AnimDrawDebugPoint(Position, Thickness, Color, false, 0.f, SDPG_Foreground)
533   Иначе
533     Если (const UWorld* World = GetWorld(AnimContexts))
536       Вызывает DrawDebugPoint(World, Position, Thickness, Color, false, 0.f, SDPG_Foreground)
```

<a id="sym-85795"></a>

## UE::PoseSearch::FDebugDrawParams::DrawCircle

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 541 · function

```
void UE::PoseSearch::FDebugDrawParams::DrawCircle(const FVector & Center,const FVector & UpVector,float Radius,int32 Segments,const FColor & Color,float Thickness) const
```

AST · строки 541–560

```
543 Объявляет — FVector A = UpVector;
544 Если (A.Normalize())
546   Объявляет — FMatrix TransformMatrix;
547   Объявляет — FVector B = A.Cross(FVector::ZAxisVector);
548   Если (B.Normalize())
550     Объявляет — const FVector C = A.Cross(B);
551     Записывает в TransformMatrix значение FMatrix(A, B, C, Center)
553   Иначе
555     Записывает в TransformMatrix значение FMatrix(FVector::ZAxisVector, FVector::XAxisVector, FVector::YAxisVector, Center)
558   Вызывает DrawCircle(TransformMatrix, Radius, Segments, Color, Thickness)
```

<a id="sym-85796"></a>

## UE::PoseSearch::FDebugDrawParams::DrawCircle

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 562 · function

```
void UE::PoseSearch::FDebugDrawParams::DrawCircle(const FMatrix & TransformMatrix,float Radius,int32 Segments,const FColor & Color,float Thickness) const
```

AST · строки 562–576

```
564 Если (Color.A > 0)
566   Если (FAnimInstanceProxy* AnimInstanceProxy = GetAnimInstanceProxy(AnimContexts))
568     Вызывает AnimInstanceProxy->AnimDrawDebugCircle(TransformMatrix.GetOrigin(), Radius, Segments, Color, TransformMatrix.GetScaledAxis(EAxis::X), false, 0.f, SDPG_Foreground, Thickness)
570   Иначе
570     Если (const UWorld* World = GetWorld(AnimContexts))
573       Вызывает DrawDebugCircle(World, TransformMatrix, Radius, Segments, Color, false, 0.f, SDPG_Foreground, Thickness, false)
```

<a id="sym-85797"></a>

## UE::PoseSearch::FDebugDrawParams::DrawWedge

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 578 · function

```
void UE::PoseSearch::FDebugDrawParams::DrawWedge(const FVector & Origin,const FVector & Direction,float InnerRadius,float OuterRadius,float WidthInDegrees,int32 Segments,const FColor & Color,float Thickness) const
```

AST · строки 578–603

```
580 Объявляет — FVector NormalizedDirection = Direction;
581 Если (Color.A > 0 && Segments > 1 && NormalizedDirection.Normalize())
583   Объявляет — float AngleDeg = -WidthInDegrees * 0.5f;
584   Объявляет — const float AngleDegIncrement = WidthInDegrees / (Segments - 1);
586   Объявляет — FVector PrevDirection = NormalizedDirection.RotateAngleAxis(AngleDeg, FVector::ZAxisVector);
587   Вызывает DrawLine(PrevDirection * OuterRadius + Origin, PrevDirection * InnerRadius + Origin, Color)
589   Цикл — for (int32 Segment = 1; Segment < Segments; ++Segment)
591     Обновляет AngleDeg операцией += с AngleDegIncrement
593     Объявляет — const FVector CurrDirection = NormalizedDirection.RotateAngleAxis(AngleDeg, FVector::ZAxisVector);
595     Вызывает DrawLine(PrevDirection * InnerRadius + Origin, CurrDirection * InnerRadius + Origin, Color)
596     Вызывает DrawLine(PrevDirection * OuterRadius + Origin, CurrDirection * OuterRadius + Origin, Color)
598     Записывает в PrevDirection значение CurrDirection
601   Вызывает DrawLine(PrevDirection * OuterRadius + Origin, PrevDirection * InnerRadius + Origin, Color)
```

<a id="sym-85798"></a>

## UE::PoseSearch::FDebugDrawParams::DrawSphere

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 605 · function

```
void UE::PoseSearch::FDebugDrawParams::DrawSphere(const FVector & Center,float Radius,int32 Segments,const FColor & Color,float Thickness) const
```

AST · строки 605–619

```
607 Если (Color.A > 0)
609   Если (FAnimInstanceProxy* AnimInstanceProxy = GetAnimInstanceProxy(AnimContexts))
611     Вызывает AnimInstanceProxy->AnimDrawDebugSphere(Center, Radius, Segments, Color, false, 0.f, Thickness, SDPG_Foreground)
613   Иначе
613     Если (const UWorld* World = GetWorld(AnimContexts))
616       Вызывает DrawDebugSphere(World, Center, Radius, Segments, Color, false, 0.f, SDPG_Foreground, Thickness)
```

<a id="sym-85799"></a>

## UE::PoseSearch::FDebugDrawParams::DrawCentripetalCatmullRomSpline

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 621 · function

```
void UE::PoseSearch::FDebugDrawParams::DrawCentripetalCatmullRomSpline(TConstArrayView<FVector> Points,TConstArrayView<FColor> Colors,float Alpha,int32 NumSamplesPerSegment,float Thickness) const
```

AST · строки 621–691

```
623 Объявляет — const int32 NumPoints = Points.Num();
624 Объявляет — const int32 NumColors = Colors.Num();
625 Если (NumPoints > 1 && NumColors > 0)
627   Объявляет — auto GetT = [](float T, float Alpha, const FVector& P0, const FVector& P1) { const FVector P1P0 = P1 - P0; const float Dot = P1P0 | P1P0; const float Pow = FMath::Pow(Dot, Alpha * .5f); return Pow + T; };
635   Объявляет — auto LerpColor = [](FColor A, FColor B, float T) -> FColor { return FColor( FMath::RoundToInt(float(A.R) * (1.f - T) + float(B.R) * T), FMath::RoundToInt(float(A.G) * (1.f - T) + float(B.G) * T), FMath::RoundToInt(float(A.B) * (1.f - T) + float(B.B) * T), FMath::RoundToInt(float(A.A) * (1.f - T) + float(B.A) * T)); };
644   Объявляет — FVector PrevPoint = Points[0];
645   Цикл — for (int32 i = 0; i < NumPoints - 1; ++i)
647     Объявляет — const FVector& P0 = Points[FMath::Max(i - 1, 0)];
648     Объявляет — const FVector& P1 = Points[i];
649     Объявляет — const FVector& P2 = Points[i + 1];
650     Объявляет — const FVector& P3 = Points[FMath::Min(i + 2, NumPoints - 1)];
652     Объявляет — const float T0 = 0.0f;
653     Объявляет — const float T1 = GetT(T0, Alpha, P0, P1);
654     Объявляет — const float T2 = GetT(T1, Alpha, P1, P2);
655     Объявляет — const float T3 = GetT(T2, Alpha, P2, P3);
657     Объявляет — const float T1T0 = T1 - T0;
658     Объявляет — const float T2T1 = T2 - T1;
659     Объявляет — const float T3T2 = T3 - T2;
660     Объявляет — const float T2T0 = T2 - T0;
661     Объявляет — const float T3T1 = T3 - T1;
663     Объявляет — const bool bIsNearlyZeroT1T0 = FMath::IsNearlyZero(T1T0, UE_KINDA_SMALL_NUMBER);
664     Объявляет — const bool bIsNearlyZeroT2T1 = FMath::IsNearlyZero(T2T1, UE_KINDA_SMALL_NUMBER);
665     Объявляет — const bool bIsNearlyZeroT3T2 = FMath::IsNearlyZero(T3T2, UE_KINDA_SMALL_NUMBER);
666     Объявляет — const bool bIsNearlyZeroT2T0 = FMath::IsNearlyZero(T2T0, UE_KINDA_SMALL_NUMBER);
667     Объявляет — const bool bIsNearlyZeroT3T1 = FMath::IsNearlyZero(T3T1, UE_KINDA_SMALL_NUMBER);
669     Объявляет — const FColor Color1 = Colors[FMath::Min(i, NumColors - 1)];
670     Объявляет — const FColor Color2 = Colors[FMath::Min(i + 1, NumColors - 1)];
672     Цикл — for (int32 SampleIndex = 1; SampleIndex < NumSamplesPerSegment; ++SampleIndex)
674       Объявляет — const float ParametricDistance = float(SampleIndex) / float(NumSamplesPerSegment - 1);
676       Объявляет — const float T = FMath::Lerp(T1, T2, ParametricDistance);
678       Объявляет — const FVector A1 = bIsNearlyZeroT1T0 ? P0 : (T1 - T) / T1T0 * P0 + (T - T0) / T1T0 * P1;
679       Объявляет — const FVector A2 = bIsNearlyZeroT2T1 ? P1 : (T2 - T) / T2T1 * P1 + (T - T1) / T2T1 * P2;
680       Объявляет — const FVector A3 = bIsNearlyZeroT3T2 ? P2 : (T3 - T) / T3T2 * P2 + (T - T2) / T3T2 * P3;
681       Объявляет — const FVector B1 = bIsNearlyZeroT2T0 ? A1 : (T2 - T) / T2T0 * A1 + (T - T0) / T2T0 * A2;
682       Объявляет — const FVector B2 = bIsNearlyZeroT3T1 ? A2 : (T3 - T) / T3T1 * A2 + (T - T1) / T3T1 * A3;
683       Объявляет — const FVector Point = bIsNearlyZeroT2T1 ? B1 : (T2 - T) / T2T1 * B1 + (T - T1) / T2T1 * B2;
685       Вызывает DrawLine(PrevPoint, Point, LerpColor(Color1, Color2, ParametricDistance))
687       Записывает в PrevPoint значение Point
```

<a id="sym-85800"></a>

## UE::PoseSearch::FDebugDrawParams::DrawCentripetalCatmullRomSpline::__anon6ce1f2610402

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 628 · function

```
UE::PoseSearch::FDebugDrawParams::DrawCentripetalCatmullRomSpline::__anon6ce1f2610402(float T, float Alpha, const FVector& P0, const FVector& P1)
```

Лямбда AST · строки 628–633

```
627 Захват лямбды — []
629 Объявляет — const FVector P1P0 = P1 - P0;
630 Объявляет — const float Dot = P1P0 | P1P0;
631 Объявляет — const float Pow = FMath::Pow(Dot, Alpha * .5f);
632 Возвращает Pow + T
```

<a id="sym-85801"></a>

## UE::PoseSearch::FDebugDrawParams::DrawCentripetalCatmullRomSpline::__anon6ce1f2610502

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 636 · function

```
FColor UE::PoseSearch::FDebugDrawParams::DrawCentripetalCatmullRomSpline::__anon6ce1f2610502(FColor A, FColor B, float T)
```

Лямбда AST · строки 636–642

```
635 Захват лямбды — []
637 Возвращает FColor( FMath::RoundToInt(float(A.R) * (1.f - T) + float(B.R) * T), FMath::RoundToInt(float(A.G) * (1.f - T) + float(B.G) * T), FMath::RoundToInt(float(A.B) * (1.f - T) + float(B.B) * T), FMath::RoundToInt(float(A.A) * (1.f - T) + float(B.A) * T))
```

<a id="sym-85802"></a>

## UE::PoseSearch::FDebugDrawParams::DrawFeatureVector

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 693 · function

```
void UE::PoseSearch::FDebugDrawParams::DrawFeatureVector(TConstArrayView<float> PoseVector)
```

AST · строки 693–708

```
695 Если (CanDraw())
697   Объявляет — const UPoseSearchSchema* Schema = GetSchema();
698   Вызывает check(Schema)
700   Если (PoseVector.Num() == Schema->SchemaCardinality)
702     Перебор — for (const TObjectPtr<UPoseSearchFeatureChannel>& ChannelPtr : Schema->GetChannels())
704       Вызывает ChannelPtr->DebugDraw(*this, PoseVector)
```

<a id="sym-85803"></a>

## UE::PoseSearch::FDebugDrawParams::DrawFeatureVector

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 710 · function

```
void UE::PoseSearch::FDebugDrawParams::DrawFeatureVector(int32 PoseIdx)
```

AST · строки 710–717

```
712 Если (CanDraw())
714   Объявляет — TArray<float> BufferUsedForReconstruction;
715   Вызывает DrawFeatureVector(GetSearchIndex()->GetPoseValuesSafe(PoseIdx, BufferUsedForReconstruction))
```

<a id="sym-85804"></a>

## UE::PoseSearch::FDebugDrawParams::IsAnyWeightRelevant

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 719 · function

```
bool UE::PoseSearch::FDebugDrawParams::IsAnyWeightRelevant(const UPoseSearchFeatureChannel * Channel) const
```

AST · строки 719–731

```
721 Объявляет — const int32 StartIndex = Channel->GetChannelDataOffset();
722 Объявляет — const int32 EndIndex = StartIndex + Channel->GetChannelCardinality();
723 Цикл — for (int32 Index = StartIndex; Index < EndIndex; ++Index)
725   Если (DynamicWeightsSqrt[Index] > UE_SMALL_NUMBER)
727     Возвращает true
730 Возвращает false
```

<a id="sym-85805"></a>

## UE::PoseSearch::FCachedQuery::FCachedQuery

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 737 · function

```
UE::PoseSearch::FCachedQuery::FCachedQuery(const UPoseSearchSchema * InSchema)
```

AST · строки 737–742

```
739 Вызывает check(InSchema)
740 Записывает в Schema значение InSchema
741 Вызывает Values.SetNumZeroed(Schema->SchemaCardinality)
```

<a id="sym-85806"></a>

## UE::PoseSearch::FCachedPCAQuery::FCachedPCAQuery

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 746 · function

```
UE::PoseSearch::FCachedPCAQuery::FCachedPCAQuery(const UPoseSearchDatabase * InDatabase)
```

AST · строки 746–751

```
748 Вызывает check(InDatabase)
749 Записывает в Database значение InDatabase
750 Вызывает Values.SetNumZeroed(Database->GetSearchIndex().GetNumberOfPrincipalComponents())
```

<a id="sym-85807"></a>

## UE::PoseSearch::FSearchContext::FBestPoseCandidates::FBestPoseCandidates

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 756 · function

```
UE::PoseSearch::FSearchContext::FBestPoseCandidates::FBestPoseCandidates()
```

Границы Ctags · строки 756–761

```
759 Вызывает TransientPoseCandidates.Reserve(MaxNumberOfCollectedPoseCandidatesPerDatabase)
760 Вызывает PermanentPoseCandidates.Reserve(16)
```

<a id="sym-85808"></a>

## UE::PoseSearch::FSearchContext::FBestPoseCandidates::Add

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 763 · function

```
void UE::PoseSearch::FSearchContext::FBestPoseCandidates::Add(int32 PoseIdx,EPoseCandidateFlags PoseCandidateFlags,const FPoseSearchCost & Cost)
```

Границы Ctags · строки 763–793

```
765 Если (EnumHasAnyFlags(PoseCandidateFlags, EPoseCandidateFlags::Valid_ContinuingPose | EPoseCandidateFlags::Valid_CurrentPose))
767   Объявляет — const FPoseCandidate PoseCandidate(PoseIdx, Cost, PoseCandidateFlags);
768   Объявляет — bool bIsAlreadyInSet = false;
769   Объявляет — FPoseCandidate& FoundPoseCandidate = PermanentPoseCandidates.FindOrAdd(PoseCandidate, &bIsAlreadyInSet);
770   Если (bIsAlreadyInSet)
772     Если (Cost < FoundPoseCandidate.Cost)
774       Записывает в FoundPoseCandidate.Cost значение Cost
776     Обновляет FoundPoseCandidate.PoseCandidateFlags операцией |= с PoseCandidateFlags
779 Иначе
779   Если (TransientPoseCandidates.Num() < MaxNumberOfCollectedPoseCandidatesPerDatabase)
781     Объявляет — const FPoseCandidate PoseCandidate(PoseIdx, Cost, PoseCandidateFlags);
782     Вызывает TransientPoseCandidates.HeapPush(PoseCandidate, FPoseCandidateHeapCompare())
784   Иначе
784     Если (Cost < TransientPoseCandidates.HeapTop().Cost)
787       Объявляет — FPoseCandidate PoppedPoseCandidate;
788       Вызывает TransientPoseCandidates.HeapPop(PoppedPoseCandidate, FPoseCandidateHeapCompare(), EAllowShrinking::No)
790       Объявляет — const FPoseCandidate PoseCandidate(PoseIdx, Cost, PoseCandidateFlags);
791       Вызывает TransientPoseCandidates.HeapPush(PoseCandidate, FPoseCandidateHeapCompare())
```

<a id="sym-85809"></a>

## UE::PoseSearch::FSearchContext::FBestPoseCandidates::IterateOverBestPoseCandidates

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 795 · function

```
bool UE::PoseSearch::FSearchContext::FBestPoseCandidates::IterateOverBestPoseCandidates(const TFunctionRef<bool (const FPoseCandidate & PoseCandidate)> IterateOverBestPoseCandidatesFunction) const
```

Границы Ctags · строки 795–821

```
797 Объявляет — TSet<uint32> DiscoveredPoseIndexes;
798 Вызывает DiscoveredPoseIndexes.Reserve(PermanentPoseCandidates.Num() + TransientPoseCandidates.Num())
800 Перебор — for (const FPoseCandidate& PoseCandidate : PermanentPoseCandidates)
802   Если (IterateOverBestPoseCandidatesFunction(PoseCandidate))
804     Возвращает true
807   Вызывает DiscoveredPoseIndexes.Add(PoseCandidate.PoseIdx)
810 Перебор — for (const FPoseCandidate& PoseCandidate : TransientPoseCandidates)
812   Объявляет — bool bIsAlreadyInSet = false;
813   Вызывает DiscoveredPoseIndexes.FindOrAdd(PoseCandidate.PoseIdx, &bIsAlreadyInSet)
814   Если (!bIsAlreadyInSet && IterateOverBestPoseCandidatesFunction(PoseCandidate))
816     Возвращает true
820 Возвращает false
```

<a id="sym-85810"></a>

## UE::PoseSearch::FSearchContext::FBestPoseCandidates::Num

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 823 · function

```
int32 UE::PoseSearch::FSearchContext::FBestPoseCandidates::Num() const
```

Границы Ctags · строки 823–826

```
825 Возвращает PermanentPoseCandidates.Num() + TransientPoseCandidates.Num()
```

<a id="sym-85811"></a>

## UE::PoseSearch::FSearchContext::FBestPoseCandidates::GetUnsortedCandidate

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 828 · function

```
FSearchContext::FPoseCandidate UE::PoseSearch::FSearchContext::FBestPoseCandidates::GetUnsortedCandidate(int32 Index) const
```

Границы Ctags с фрагментами · строки 828–846

```
830 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS check(Index >= 0 && Index < Num());
832 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (Index < PermanentPoseCandidates.Num())
836 Объявляет — TSet<FPoseCandidate, FPoseCandidatePoseIdxKeyFunc>::TConstIterator ConstIterator = PermanentPoseCandidates.CreateConstIterator();
837 Цикл — for (int32 Iteration = 0; Iteration < Index; ++Iteration)
839   Операция — ++ConstIterator
840   Вызывает check(ConstIterator)
842 Возвращает *ConstIterator
845 Возвращает TransientPoseCandidates[Index - PermanentPoseCandidates.Num()]
```

<a id="sym-85812"></a>

## UE::PoseSearch::FSearchContext::FSearchContext

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 852 · function

```
UE::PoseSearch::FSearchContext::FSearchContext(float InDesiredPermutationTimeOffset,const FPoseIndicesHistory * InPoseIndicesHistory,const FSearchResult & InCurrentResult,const FFloatInterval & InPoseJumpThresholdTime,const FPoseSearchEvent & InEventToSearch)
```

AST · строки 852–857

```
854 Инициализирует — : FSearchContext(InDesiredPermutationTimeOffset, InPoseJumpThresholdTime, InEventToSearch)
856 Вызывает UpdateContinuingPoseSearchResult(InCurrentResult, InCurrentResult)
```

<a id="sym-85813"></a>

## UE::PoseSearch::FSearchContext::FSearchContext

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 859 · function

```
UE::PoseSearch::FSearchContext::FSearchContext(float InDesiredPermutationTimeOffset,const FFloatInterval & InPoseJumpThresholdTime,const FPoseSearchEvent & InEventToSearch)
```

AST · строки 859–874

```
860 Инициализирует — : AnimContexts() , PoseHistories() , RoleToIndex() , AssetsToConsider() , EventToSearch(InEventToSearch) , DesiredPermutationTimeOffset(InDesiredPermutationTimeOffset) , ContinuingPoseSearchResult(FSearchResult()) , ContinuingPoseValuesDatabasePoseIdx(FDatabasePoseIdx()) , PoseJumpThresholdTime(InPoseJumpThresholdTime) , bUseCachedChannelData(false)
871 Ветка препроцессора — #if UE_POSE_SEARCH_TRACE_ENABLED
872   Вызывает BestPoseCandidatesMap.Reserve(16)
```

<a id="sym-85814"></a>

## UE::PoseSearch::FSearchContext::AddRole

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 876 · function

```
void UE::PoseSearch::FSearchContext::AddRole(const FRole & Role,FChooserEvaluationContext * AnimContext,const IPoseHistory * PoseHistory)
```

AST · строки 876–886

```
878 Вызывает check(RoleToIndex.Num() == AnimContexts.Num() && RoleToIndex.Num() == PoseHistories.Num())
879 Вызывает check(AnimContext && PoseHistory)
881 Вызывает AnimContexts.Add(AnimContext)
882 Вызывает PoseHistories.Add(PoseHistory)
883 Записывает в RoleToIndex.Add(Role) значение RoleToIndex.Num()
885 Вызывает check(IsValid(RoleToIndex))
```

<a id="sym-85815"></a>

## UE::PoseSearch::FSearchContext::UpdateCurrentResultPoseVector

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 888 · function

```
void UE::PoseSearch::FSearchContext::UpdateCurrentResultPoseVector()
```

Передаёт управление UpdateContinuingPoseValues без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 888–891

```
890 Вызывает UpdateContinuingPoseValues()
```

<a id="sym-85816"></a>

## UE::PoseSearch::FSearchContext::UpdateContinuingPoseValues

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 893 · function

```
void UE::PoseSearch::FSearchContext::UpdateContinuingPoseValues()
```

AST · строки 893–913

```
895 Если (ContinuingPoseValuesDatabasePoseIdx.IsValid())
897   Объявляет — const FSearchIndex& SearchIndex = ContinuingPoseValuesDatabasePoseIdx.Database->GetSearchIndex();
898   Если (SearchIndex.IsValuesEmpty())
900     Объявляет — const int32 NumDimensions = ContinuingPoseValuesDatabasePoseIdx.Database->Schema->SchemaCardinality;
901     Вызывает ContinuingPoseValuesData.SetNumUninitialized(NumDimensions, EAllowShrinking::No)
902     Записывает в ContinuingPoseValues значение SearchIndex.GetReconstructedPoseValues(ContinuingPoseValuesDatabasePoseIdx.PoseIdx, ContinuingPoseValuesData)
904   Иначе
906     Записывает в ContinuingPoseValues значение SearchIndex.GetPoseValues(ContinuingPoseValuesDatabasePoseIdx.PoseIdx)
909 Иначе
911   Записывает в ContinuingPoseValues значение {}
```

<a id="sym-85817"></a>

## UE::PoseSearch::FSearchContext::UpdateContinuingPoseSearchResult

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 915 · function

```
void UE::PoseSearch::FSearchContext::UpdateContinuingPoseSearchResult(const FSearchResult & InContinuingPoseSearchResult,const FDatabasePoseIdx & InContinuingPoseValuesDatabasePoseIdx)
```

AST · строки 915–940

```
917 Ветка препроцессора — #if DO_CHECK
920   Если (InContinuingPoseSearchResult.IsValid())
922     Вызывает check(InContinuingPoseValuesDatabasePoseIdx.IsValid())
923     Вызывает check(InContinuingPoseSearchResult.Database->Schema == InContinuingPoseValuesDatabasePoseIdx.Database->Schema)
927 Объявляет — const bool bNeedToUpdateContinuingPoseValues = ContinuingPoseValuesDatabasePoseIdx.PoseIdx != InContinuingPoseValuesDatabasePoseIdx.PoseIdx || ContinuingPoseValuesDatabasePoseIdx.Database != InContinuingPoseValuesDatabasePoseIdx.Database;
931 Записывает в ContinuingPoseSearchResult значение InContinuingPoseSearchResult
932 Записывает в ContinuingPoseValuesDatabasePoseIdx значение InContinuingPoseValuesDatabasePoseIdx
934 Если (bNeedToUpdateContinuingPoseValues)
936   Вызывает UpdateContinuingPoseValues()
939 Вызывает check(!ContinuingPoseValuesDatabasePoseIdx.IsValid() || ContinuingPoseValues.Num() == ContinuingPoseValuesDatabasePoseIdx.Database->Schema->SchemaCardinality)
```

<a id="sym-85818"></a>

## UE::PoseSearch::FSearchContext::GetSampleCurveValue

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 942 · function

```
float UE::PoseSearch::FSearchContext::GetSampleCurveValue(float SampleTimeOffset,const FName & CurveName,const FRole & SampleRole)
```

AST · строки 942–946

```
944 Объявляет — const float SampleTime = SampleTimeOffset;
945 Возвращает GetSampleCurveValueInternal(SampleTime, CurveName, SampleRole)
```

<a id="sym-85819"></a>

## UE::PoseSearch::FSearchContext::GetSampleCurveValueInternal

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 948 · function

```
float UE::PoseSearch::FSearchContext::GetSampleCurveValueInternal(float SampleTime,const FName & CurveName,const FRole & SampleRole)
```

AST с фрагментами · строки 948–970

```
950 Вызывает check(!CachedQueries.IsEmpty())
951 Объявляет — const UPoseSearchSchema* Schema = CachedQueries.Last().GetSchema();
952 Вызывает check(Schema)
954 Объявляет — float OutCurveValue = 0.0f;
955 Объявляет — const IPoseHistory* PoseHistory = GetPoseHistory(SampleRole);
956 Вызывает check(PoseHistory)
958 Ветка препроцессора — #if !NO_LOGGING
959   Объявляет — const bool bSuccess = #endif // !NO_LOGGING PoseHistory->GetCurveValueAtTime(SampleTime, CurveName, OutCurveValue);
962   Ветка препроцессора — #if !NO_LOGGING
963     Если (!bSuccess && !PoseHistory->IsEmpty())
965       Вызывает UE_LOGF(LogPoseSearch, Warning, "FSearchContext::GetSampleCurveValueInternal - Couldn't find Curve %ls in the input IPoseHistory requested by %ls. Consider adding it to the Pose History!", *CurveName.ToString(), *Schema->GetName())
969   Возвращает OutCurveValue
```

<a id="sym-85820"></a>

## UE::PoseSearch::FSearchContext::GetSampleRotation

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 972 · function

```
FQuat UE::PoseSearch::FSearchContext::GetSampleRotation(float SampleTimeOffset,float OriginTimeOffset,int8 SchemaSampleBoneIdx,int8 SchemaOriginBoneIdx,const FRole & SampleRole,const FRole & OriginRole,EPermutationTimeType PermutationTimeType,const FQuat * SampleBoneRotationWorldOverride)
```

AST · строки 972–982

```
974 Объявляет — float PermutationSampleTimeOffset = 0.f;
975 Объявляет — float PermutationOriginTimeOffset = 0.f;
976 Вызывает UPoseSearchFeatureChannel::GetPermutationTimeOffsets(PermutationTimeType, DesiredPermutationTimeOffset, PermutationSampleTimeOffset, PermutationOriginTimeOffset)
978 Объявляет — const float SampleTime = SampleTimeOffset + PermutationSampleTimeOffset;
979 Объявляет — const float OriginTime = OriginTimeOffset + PermutationOriginTimeOffset;
981 Возвращает GetSampleRotationInternal(SampleTime, OriginTime, SchemaSampleBoneIdx, SchemaOriginBoneIdx, SampleRole, OriginRole, SampleBoneRotationWorldOverride)
```

<a id="sym-85821"></a>

## UE::PoseSearch::FSearchContext::GetSamplePosition

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 984 · function

```
FVector UE::PoseSearch::FSearchContext::GetSamplePosition(float SampleTimeOffset,float OriginTimeOffset,int8 SchemaSampleBoneIdx,int8 SchemaOriginBoneIdx,const FRole & SampleRole,const FRole & OriginRole,EPermutationTimeType PermutationTimeType,const FVector * SampleBonePositionWorldOverride)
```

AST · строки 984–993

```
986 Объявляет — float PermutationSampleTimeOffset = 0.f;
987 Объявляет — float PermutationOriginTimeOffset = 0.f;
988 Вызывает UPoseSearchFeatureChannel::GetPermutationTimeOffsets(PermutationTimeType, DesiredPermutationTimeOffset, PermutationSampleTimeOffset, PermutationOriginTimeOffset)
990 Объявляет — const float SampleTime = SampleTimeOffset + PermutationSampleTimeOffset;
991 Объявляет — const float OriginTime = OriginTimeOffset + PermutationOriginTimeOffset;
992 Возвращает GetSamplePositionInternal(SampleTime, OriginTime, SchemaSampleBoneIdx, SchemaOriginBoneIdx, SampleRole, OriginRole, SampleBonePositionWorldOverride)
```

<a id="sym-85822"></a>

## UE::PoseSearch::FSearchContext::GetSampleVelocity

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 995 · function

```
FVector UE::PoseSearch::FSearchContext::GetSampleVelocity(float SampleTimeOffset,float OriginTimeOffset,int8 SchemaSampleBoneIdx,int8 SchemaOriginBoneIdx,const FRole & SampleRole,const FRole & OriginRole,bool bUseCharacterSpaceVelocities,EPermutationTimeType PermutationTimeType,const FVector * SampleBoneVelocityWorldOverride)
```

AST · строки 995–1018

```
997 Объявляет — using namespace UE::PoseSearch;
999 Объявляет — float PermutationSampleTimeOffset = 0.f;
1000 Объявляет — float PermutationOriginTimeOffset = 0.f;
1001 Вызывает UPoseSearchFeatureChannel::GetPermutationTimeOffsets(PermutationTimeType, DesiredPermutationTimeOffset, PermutationSampleTimeOffset, PermutationOriginTimeOffset)
1003 Объявляет — const float SampleTime = SampleTimeOffset + PermutationSampleTimeOffset;
1004 Объявляет — const float OriginTime = OriginTimeOffset + PermutationOriginTimeOffset;
1006 Если (SampleBoneVelocityWorldOverride)
1008   Объявляет — const FTransform RootBoneTransform = GetWorldBoneTransformAtTime(OriginTime, OriginRole, RootSchemaBoneIdx);
1009   Возвращает RootBoneTransform.InverseTransformVector(*SampleBoneVelocityWorldOverride)
1013 Объявляет — const FVector PreviousTranslation = GetSamplePositionInternal(SampleTime - FiniteDelta, bUseCharacterSpaceVelocities ? OriginTime - FiniteDelta : OriginTime, SchemaSampleBoneIdx, SchemaOriginBoneIdx, SampleRole, OriginRole);
1014 Объявляет — const FVector CurrentTranslation = GetSamplePositionInternal(SampleTime, OriginTime, SchemaSampleBoneIdx, SchemaOriginBoneIdx, SampleRole, OriginRole);
1016 Объявляет — const FVector LinearVelocity = (CurrentTranslation - PreviousTranslation) / FiniteDelta;
1017 Возвращает LinearVelocity
```

<a id="sym-85823"></a>

## UE::PoseSearch::FSearchContext::GetWorldRootBoneTransformAtTime

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 1020 · function

```
FTransform UE::PoseSearch::FSearchContext::GetWorldRootBoneTransformAtTime(float SampleTime,const FRole & SampleRole) const
```

AST с фрагментами · строки 1020–1068

```
1022 Вызывает check(!CachedQueries.IsEmpty())
1023 Объявляет — const UPoseSearchSchema* Schema = CachedQueries.Last().GetSchema();
1024 Вызывает check(Schema)
1026 Объявляет — FTransform PoseHistoryTransformAtTime;
1027 Объявляет — const IPoseHistory* PoseHistory = GetPoseHistory(SampleRole);
1028 Вызывает check(PoseHistory)
1029 Если (PoseHistory->GetTransformAtTime(SampleTime, PoseHistoryTransformAtTime, Schema->GetSkeleton(SampleRole), RootBoneIndexType, WorldSpaceIndexType))
1032   Возвращает PoseHistoryTransformAtTime
1067 Возвращает FTransform::Identity
```

<a id="sym-85824"></a>

## UE::PoseSearch::FSearchContext::GetPoseIndicesHistory

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 1070 · function

```
const FPoseIndicesHistory * UE::PoseSearch::FSearchContext::GetPoseIndicesHistory() const
```

AST · строки 1070–1079

```
1072 Если (PoseHistories.Num() > 0)
1074   Объявляет — const IPoseHistory* PoseHistory = PoseHistories[0];
1075   Вызывает check(PoseHistory)
1076   Возвращает PoseHistory->GetPoseIndicesHistory()
1078 Возвращает nullptr
```

<a id="sym-85825"></a>

## UE::PoseSearch::FSearchContext::ArePoseHistoriesValid

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 1081 · function

```
bool UE::PoseSearch::FSearchContext::ArePoseHistoriesValid() const
```

AST · строки 1081–1091

```
1083 Перебор — for (const IPoseHistory* PoseHistory : PoseHistories)
1085   Если (!PoseHistory)
1087     Возвращает false
1090 Возвращает true
```

<a id="sym-85826"></a>

## UE::PoseSearch::FSearchContext::GetPoseHistory

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 1093 · function

```
const IPoseHistory * UE::PoseSearch::FSearchContext::GetPoseHistory(const FRole & Role) const
```

AST · строки 1093–1096

```
1095 Возвращает PoseHistories[RoleToIndex[Role]]
```

<a id="sym-85827"></a>

## UE::PoseSearch::FSearchContext::GetContext

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 1098 · function

```
const FChooserEvaluationContext * UE::PoseSearch::FSearchContext::GetContext(const FRole & Role) const
```

AST · строки 1098–1101

```
1100 Возвращает AnimContexts[RoleToIndex[Role]]
```

<a id="sym-85828"></a>

## UE::PoseSearch::FSearchContext::GetContext

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 1103 · function

```
FChooserEvaluationContext * UE::PoseSearch::FSearchContext::GetContext(const FRole & Role)
```

AST · строки 1103–1106

```
1105 Возвращает AnimContexts[RoleToIndex[Role]]
```

<a id="sym-85829"></a>

## UE::PoseSearch::FSearchContext::GetWorldBoneTransformAtTime

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 1108 · function

```
FTransform UE::PoseSearch::FSearchContext::GetWorldBoneTransformAtTime(float SampleTime,const FRole & SampleRole,int8 SchemaBoneIdx)
```

AST · строки 1108–1174

```
1111 Вызывает check(!CachedQueries.IsEmpty())
1112 Объявляет — const UPoseSearchSchema* Schema = CachedQueries.Last().GetSchema();
1113 Вызывает check(Schema)
1115 Объявляет — const FBoneIndexType BoneIndexType = SchemaBoneIdx == TrajectorySchemaBoneIdx ? ComponentSpaceIndexType : Schema->GetBoneReferences(SampleRole)[SchemaBoneIdx].BoneIndex;
1117 Объявляет — const uint32 SampleTimeHash = GetTypeHash(SampleTime);
1118 Объявляет — const uint32 SampleRoleHash = GetTypeHash(SampleRole);
1119 Объявляет — const uint32 SampleTimeAndRoleHash = HashCombineFast(SampleTimeHash, SampleRoleHash);
1120 Объявляет — const uint32 BoneIndexTypeHash = GetTypeHash(BoneIndexType);
1121 Объявляет — const uint32 BoneCachedTransformKey = HashCombineFast(SampleTimeAndRoleHash, BoneIndexTypeHash);
1123 Если (const FTransform* CachedTransform = CachedTransforms.Find(BoneCachedTransformKey))
1125   Возвращает *CachedTransform
1128 Объявляет — FTransform WorldBoneTransform;
1129 Если (BoneIndexType == RootBoneIndexType)
1132   Записывает в WorldBoneTransform значение GetWorldRootBoneTransformAtTime(SampleTime, SampleRole)
1134 Иначе
1137   Объявляет — static const uint32 RootBoneIndexTypeHash = GetTypeHash(RootBoneIndexType);
1138   Объявляет — const uint32 RootBoneCachedTransformKey = HashCombineFast(SampleTimeAndRoleHash, RootBoneIndexTypeHash);
1139   Если (const FTransform* CachedTransform = CachedTransforms.Find(RootBoneCachedTransformKey))
1141     Записывает в WorldBoneTransform значение *CachedTransform
1143   Иначе
1145     Записывает в WorldBoneTransform значение GetWorldRootBoneTransformAtTime(SampleTime, SampleRole)
1149   Объявляет — const IPoseHistory* PoseHistory = GetPoseHistory(SampleRole);
1150   Вызывает check(PoseHistory)
1152   Объявляет — const USkeleton* Skeleton = Schema->GetSkeleton(SampleRole);
1153   Объявляет — FTransform LocalBoneTransform;
1154   Если (!PoseHistory->GetTransformAtTime(SampleTime, LocalBoneTransform, Skeleton, BoneIndexType, RootBoneIndexType))
1156     Если (Skeleton)
1158       Если (!PoseHistory->IsEmpty())
1160         Вызывает UE_LOGF(LogPoseSearch, Warning, "FSearchContext::GetWorldBoneTransformAtTime - Couldn't find BoneIndexType %d (%ls) for Skeleton %ls in the input IPoseHistory requested by %ls. Consider adding it to the Pose History!", BoneIndexType, *Skeleton->GetReferenceSkeleton().GetBoneName(BoneIndexType).ToString(), *Skeleton->GetName(), *Schema->GetName())
1163     Иначе
1165       Вызывает UE_LOGF(LogPoseSearch, Warning, "FSearchContext::GetWorldBoneTransformAtTime - Schema '%ls' Skeleton is not properly set", *Schema->GetName())
1169   Записывает в WorldBoneTransform значение LocalBoneTransform * WorldBoneTransform
1172 Записывает в CachedTransforms.Add(BoneCachedTransformKey) значение WorldBoneTransform
1173 Возвращает WorldBoneTransform
```

<a id="sym-85830"></a>

## UE::PoseSearch::FSearchContext::GetSamplePositionInternal

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 1176 · function

```
FVector UE::PoseSearch::FSearchContext::GetSamplePositionInternal(float SampleTime,float OriginTime,int8 SchemaSampleBoneIdx,int8 SchemaOriginBoneIdx,const FRole & SampleRole,const FRole & OriginRole,const FVector * SampleBonePositionWorldOverride)
```

AST · строки 1176–1202

```
1178 Если (SampleBonePositionWorldOverride)
1180   Объявляет — const FTransform RootBoneTransform = GetWorldBoneTransformAtTime(OriginTime, OriginRole, RootSchemaBoneIdx);
1181   Если (SchemaOriginBoneIdx == RootSchemaBoneIdx)
1183     Возвращает RootBoneTransform.InverseTransformPosition(*SampleBonePositionWorldOverride)
1187   Объявляет — const FTransform OriginBoneTransform = GetWorldBoneTransformAtTime(OriginTime, OriginRole, SchemaOriginBoneIdx);
1188   Объявляет — const FVector DeltaBoneTranslation = *SampleBonePositionWorldOverride - OriginBoneTransform.GetTranslation();
1189   Возвращает RootBoneTransform.InverseTransformVector(DeltaBoneTranslation)
1192 Объявляет — const FTransform RootBoneTransform = GetWorldBoneTransformAtTime(OriginTime, OriginRole, RootSchemaBoneIdx);
1193 Объявляет — const FTransform SampleBoneTransform = GetWorldBoneTransformAtTime(SampleTime, SampleRole, SchemaSampleBoneIdx);
1194 Если (SchemaOriginBoneIdx == RootSchemaBoneIdx)
1196   Возвращает RootBoneTransform.InverseTransformPosition(SampleBoneTransform.GetTranslation())
1199 Объявляет — const FTransform OriginBoneTransform = GetWorldBoneTransformAtTime(OriginTime, OriginRole, SchemaOriginBoneIdx);
1200 Объявляет — const FVector DeltaBoneTranslation = SampleBoneTransform.GetTranslation() - OriginBoneTransform.GetTranslation();
1201 Возвращает RootBoneTransform.InverseTransformVector(DeltaBoneTranslation)
```

<a id="sym-85831"></a>

## UE::PoseSearch::FSearchContext::GetSampleRotationInternal

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 1204 · function

```
FQuat UE::PoseSearch::FSearchContext::GetSampleRotationInternal(float SampleTime,float OriginTime,int8 SchemaSampleBoneIdx,int8 SchemaOriginBoneIdx,const FRole & SampleRole,const FRole & OriginRole,const FQuat * SampleBoneRotationWorldOverride)
```

AST · строки 1204–1222

```
1206 Если (SampleBoneRotationWorldOverride)
1208   Объявляет — const FTransform RootBoneTransform = GetWorldBoneTransformAtTime(OriginTime, OriginRole, RootSchemaBoneIdx);
1209   Если (SchemaOriginBoneIdx == RootSchemaBoneIdx)
1211     Возвращает RootBoneTransform.InverseTransformRotation(*SampleBoneRotationWorldOverride)
1214   Объявляет — const FTransform OriginBoneTransform = GetWorldBoneTransformAtTime(OriginTime, OriginRole, SchemaOriginBoneIdx);
1215   Объявляет — const FQuat DeltaBoneRotation = OriginBoneTransform.InverseTransformRotation(*SampleBoneRotationWorldOverride);
1216   Возвращает RootBoneTransform.InverseTransformRotation(DeltaBoneRotation)
1219 Объявляет — const FTransform OriginBoneTransform = GetWorldBoneTransformAtTime(OriginTime, OriginRole, SchemaOriginBoneIdx);
1220 Объявляет — const FTransform SampleBoneTransform = GetWorldBoneTransformAtTime(SampleTime, SampleRole, SchemaSampleBoneIdx);
1221 Возвращает OriginBoneTransform.InverseTransformRotation(SampleBoneTransform.GetRotation())
```

<a id="sym-85832"></a>

## UE::PoseSearch::FSearchContext::EditFeatureVector

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 1224 · function

```
TArrayView<float> UE::PoseSearch::FSearchContext::EditFeatureVector()
```

AST · строки 1224–1234

```
1227 Вызывает check(!CachedQueries.IsEmpty())
1228 Объявляет — FCachedQuery& CachedQuery = CachedQueries.Last();
1229 Объявляет — TArrayView<float> FeatureVector = CachedQuery.EditValues();
1230 Вызывает check(CachedQuery.GetSchema())
1231 Вызывает check(FeatureVector.GetData())
1232 Вызывает check(CachedQuery.GetSchema()->SchemaCardinality == FeatureVector.Num())
1233 Возвращает FeatureVector
```

<a id="sym-85833"></a>

## UE::PoseSearch::FSearchContext::GetCachedChannelData

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 1236 · function

```
const UPoseSearchFeatureChannel * UE::PoseSearch::FSearchContext::GetCachedChannelData(uint32 ChannelUniqueIdentifier,const UPoseSearchFeatureChannel * Channel,TConstArrayView<float> & CachedChannelData)
```

AST · строки 1236–1255

```
1239 Объявляет — FCachedChannel& CachedChannel = CachedChannels.FindOrAdd(ChannelUniqueIdentifier);
1240 Если (CachedChannel.Channel)
1244   Записывает в CachedChannelData значение CachedQueries[CachedChannel.CachedQueryIndex].GetValues().Slice(CachedChannel.Channel->GetChannelDataOffset(), CachedChannel.Channel->GetChannelCardinality())
1245   Возвращает CachedChannel.Channel
1250 Записывает в CachedChannel.CachedQueryIndex значение CachedQueries.Num() - 1
1251 Записывает в CachedChannel.Channel значение Channel
1253 Записывает в CachedChannelData значение TConstArrayView<float>()
1254 Возвращает nullptr
```

<a id="sym-85834"></a>

## UE::PoseSearch::FSearchContext::ResetCurrentBestCost

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 1257 · function

```
void UE::PoseSearch::FSearchContext::ResetCurrentBestCost()
```

AST · строки 1257–1259

```
1258 Пустое тело функции.
```

<a id="sym-85835"></a>

## UE::PoseSearch::FSearchContext::UpdateCurrentBestCost

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 1261 · function

```
void UE::PoseSearch::FSearchContext::UpdateCurrentBestCost(const FPoseSearchCost & PoseSearchCost)
```

AST · строки 1261–1263

```
1262 Пустое тело функции.
```

<a id="sym-85836"></a>

## UE::PoseSearch::FSearchContext::GetCachedQuery

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 1265 · function

```
TConstArrayView<float> UE::PoseSearch::FSearchContext::GetCachedQuery(const UPoseSearchSchema * Schema) const
```

AST · строки 1265–1276

```
1267 Если (const FCachedQuery* FoundCachedQuery = CachedQueries.FindByPredicate( [Schema](const FCachedQuery& CachedQuery) { return CachedQuery.GetSchema() == Schema; }))
1273   Возвращает FoundCachedQuery->GetValues()
1275 Возвращает TConstArrayView<float>()
```

<a id="sym-85837"></a>

## UE::PoseSearch::FSearchContext::GetCachedQuery::__anon6ce1f2610602

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 1269 · function

```
UE::PoseSearch::FSearchContext::GetCachedQuery::__anon6ce1f2610602(const FCachedQuery& CachedQuery)
```

Лямбда AST · строки 1269–1271

```
1268 Захват лямбды — [Schema]
1270 Возвращает CachedQuery.GetSchema() == Schema
```

<a id="sym-85838"></a>

## UE::PoseSearch::FSearchContext::GetOrBuildQuery

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 1278 · function

```
TConstArrayView<float> UE::PoseSearch::FSearchContext::GetOrBuildQuery(const UPoseSearchSchema * Schema)
```

AST · строки 1278–1293

```
1280 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_PoseSearch_GetOrBuildQuery)
1282 Вызывает check(Schema)
1283 Если (const FCachedQuery* FoundCachedQuery = CachedQueries.FindByPredicate( [Schema](const FCachedQuery& CachedQuery) { return CachedQuery.GetSchema() == Schema; }))
1289   Возвращает FoundCachedQuery->GetValues()
1292 Возвращает Schema->BuildQuery(*this)
```

<a id="sym-85839"></a>

## UE::PoseSearch::FSearchContext::GetOrBuildQuery::__anon6ce1f2610702

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 1285 · function

```
UE::PoseSearch::FSearchContext::GetOrBuildQuery::__anon6ce1f2610702(const FCachedQuery& CachedQuery)
```

Лямбда AST · строки 1285–1287

```
1284 Захват лямбды — [Schema]
1286 Возвращает CachedQuery.GetSchema() == Schema
```

<a id="sym-85840"></a>

## UE::PoseSearch::FSearchContext::GetOrBuildPCAQuery

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 1295 · function

```
TConstArrayView<float> UE::PoseSearch::FSearchContext::GetOrBuildPCAQuery(const UPoseSearchDatabase * Database)
```

AST · строки 1295–1315

```
1297 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_PoseSearch_GetOrBuildPCAQuery)
1299 Вызывает check(Database)
1300 Если (const FCachedPCAQuery* FoundCachedPCAQuery = CachedPCAQueries.FindByPredicate( [Database](const FCachedPCAQuery& CachedPCAQuery) { return CachedPCAQuery.GetDatabase() == Database; }))
1306   Возвращает FoundCachedPCAQuery->GetValues()
1310 Объявляет — TConstArrayView<float> QueryValues = GetOrBuildQuery(Database->Schema);
1313 Объявляет — FCachedPCAQuery& NewCachedPCAQuery = CachedPCAQueries.Emplace_GetRef(Database);
1314 Возвращает Database->GetSearchIndex().PCAProject(QueryValues, NewCachedPCAQuery.EditValues())
```

<a id="sym-85841"></a>

## UE::PoseSearch::FSearchContext::GetOrBuildPCAQuery::__anon6ce1f2610802

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 1302 · function

```
UE::PoseSearch::FSearchContext::GetOrBuildPCAQuery::__anon6ce1f2610802(const FCachedPCAQuery& CachedPCAQuery)
```

Лямбда AST · строки 1302–1304

```
1301 Захват лямбды — [Database]
1303 Возвращает CachedPCAQuery.GetDatabase() == Database
```

<a id="sym-85842"></a>

## UE::PoseSearch::FSearchContext::IsCurrentResultFromDatabase

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 1317 · function

```
bool UE::PoseSearch::FSearchContext::IsCurrentResultFromDatabase(const UPoseSearchDatabase * Database) const
```

Возвращает результат IsContinuingPoseDatabase с аргументами Database. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1317–1320

```
1319 Возвращает IsContinuingPoseDatabase(Database)
```

<a id="sym-85843"></a>

## UE::PoseSearch::FSearchContext::IsContinuingPoseDatabase

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 1322 · function

```
bool UE::PoseSearch::FSearchContext::IsContinuingPoseDatabase(const UPoseSearchDatabase * Database) const
```

AST · строки 1322–1325

```
1324 Возвращает ContinuingPoseSearchResult.IsValid() && ContinuingPoseSearchResult.Database == Database
```

<a id="sym-85844"></a>

## UE::PoseSearch::FSearchContext::CanUseCurrentResult

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 1327 · function

```
bool UE::PoseSearch::FSearchContext::CanUseCurrentResult() const
```

Возвращает результат CanUseContinuingPoseValues без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1327–1330

```
1329 Возвращает CanUseContinuingPoseValues()
```

<a id="sym-85845"></a>

## UE::PoseSearch::FSearchContext::CanUseContinuingPoseValues

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 1332 · function

```
bool UE::PoseSearch::FSearchContext::CanUseContinuingPoseValues() const
```

AST · строки 1332–1339

```
1335 Вызывает check(!CachedQueries.IsEmpty())
1336 Объявляет — const bool bCanUseContinuingPoseValues = ContinuingPoseSearchResult.IsValid() && ContinuingPoseSearchResult.Database->Schema == CachedQueries.Last().GetSchema();
1337 Вызывает check(!bCanUseContinuingPoseValues || ContinuingPoseValues.Num() == ContinuingPoseSearchResult.Database->Schema->SchemaCardinality)
1338 Возвращает bCanUseContinuingPoseValues
```

<a id="sym-85846"></a>

## UE::PoseSearch::FSearchContext::Track

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 1342 · function

```
void UE::PoseSearch::FSearchContext::Track(const UPoseSearchDatabase * Database,int32 PoseIdx,EPoseCandidateFlags PoseCandidateFlags,const FPoseSearchCost & Cost)
```

AST · строки 1342–1352

```
1344 Если (Database)
1346   Объявляет — FBestPoseCandidates& BestPoseCandidates = BestPoseCandidatesMap.FindOrAdd(Database);
1347   Если (PoseIdx != INDEX_NONE)
1349     Вызывает BestPoseCandidates.Add(PoseIdx, PoseCandidateFlags, Cost)
```

<a id="sym-85847"></a>

## UE::PoseSearch::FSearchContext::Track

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchContext.cpp, строка 1354 · function

```
void UE::PoseSearch::FSearchContext::Track(const UPoseSearchDatabase * Database,int32 PoseIdx,EPoseCandidateFlags PoseCandidateFlags,TConstArrayView<float> DynamicWeightsSqrt,float ContinuingPoseCostAddend,float ContinuingInteractionCostAddend,float ContinuingContextInteractionCostAddend)
```

AST · строки 1354–1385

```
1356 Вызывает check(PoseIdx >= 0 && Database && Database->Schema)
1359 Объявляет — const FSearchIndex& SearchIndex = Database->GetSearchIndex();
1360 Если (PoseIdx < SearchIndex.GetNumPoses())
1362   Объявляет — float DissimilarityCost = 0.f;
1363   Если (SearchIndex.IsValuesEmpty())
1365     Объявляет — const int32 PCAValueIdx = SearchIndex.GetPCAValueIndex(PoseIdx);
1366     Если (PCAValueIdx != INDEX_NONE)
1368       Объявляет — TConstArrayView<float> PCAQueryValues = GetOrBuildPCAQuery(Database);
1370       Записывает в DissimilarityCost значение CompareFeatureVectors(SearchIndex.GetPCAPoseValues(PCAValueIdx), PCAQueryValues)
1372     Иначе
1374       Записывает в DissimilarityCost значение 100.f
1377   Иначе
1379     Объявляет — TConstArrayView<float> QueryValues = GetOrBuildQuery(Database->Schema);
1380     Записывает в DissimilarityCost значение CompareFeatureVectors<false>(SearchIndex.GetPoseValues(PoseIdx), QueryValues, DynamicWeightsSqrt)
1382   Объявляет — const FPoseSearchCost PoseCost(DissimilarityCost, SearchIndex.PoseMetadata[PoseIdx].GetCostAddend(), ContinuingPoseCostAddend, ContinuingInteractionCostAddend, ContinuingContextInteractionCostAddend);
1383   Вызывает Track(Database, PoseIdx, PoseCandidateFlags, PoseCost)
```

<a id="sym-85848"></a>

## DEFINE_STAT

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 41 · prototype

```
DEFINE_STAT(STAT_PoseSearch_BruteForce)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-85849"></a>

## DEFINE_STAT

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 42 · prototype

```
DEFINE_STAT(STAT_PoseSearch_PCAKNN)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-85850"></a>

## DEFINE_STAT

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 43 · prototype

```
DEFINE_STAT(STAT_PoseSearch_VPTree)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-85851"></a>

## DEFINE_STAT

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 44 · prototype

```
DEFINE_STAT(STAT_PoseSearch_Event)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-85852"></a>

## UE::PoseSearch::UpgradeToDatabaseAnimationAsset

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 72 · function

```
FPoseSearchDatabaseAnimationAsset UE::PoseSearch::UpgradeToDatabaseAnimationAsset(FInstancedStruct & AnimationAsset)
```

AST с фрагментами · строки 72–150

```
74 Объявляет — FPoseSearchDatabaseAnimationAsset PoseSearchDatabaseAnimationAsset;
76 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
90 Вложенное определение — else if (const FPoseSearchDatabaseBlendSpace* DatabaseBlendSpace = AnimationAsset.GetPtr<FPoseSearchDatabaseBlendSpace>())
108 Вложенное определение — else if (const FPoseSearchDatabaseAnimComposite* DatabaseAnimComposite = AnimationAsset.GetPtr<FPoseSearchDatabaseAnimComposite>())
120 Вложенное определение — else if (const FPoseSearchDatabaseAnimMontage* DatabaseAnimMontage = AnimationAsset.GetPtr<FPoseSearchDatabaseAnimMontage>())
132 Вложенное определение — else if (const FPoseSearchDatabaseMultiAnimAsset* DatabaseMultiAnimAsset = AnimationAsset.GetPtr<FPoseSearchDatabaseMultiAnimAsset>())
147 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return PoseSearchDatabaseAnimationAsset;
```

<a id="sym-85853"></a>

## UE::PoseSearch::EvaluatePoseKernel

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 153 · function

```
void UE::PoseSearch::EvaluatePoseKernel(FSearchResults & SearchResults,const FSearchIndex & SearchIndex,TConstArrayView<float> QueryValues,TArrayView<float> ReconstructedPoseValuesBuffer,int32 PoseIdx,int32 EventPoseIdx,const FSearchFilters & SearchFilters,float ContinuingPoseCostAddend,float ContinuingInteractionCostAddend,float ContinuingContextInteractionCostAddend,const UPoseSearchDatabase * Database,TConstArrayView<float> DynamicWeightsSqrt,bool bTrackResult=true,int32 ResultIndex=INDEX_NONE)
```

AST с фрагментами · строки 153–194

```
164 Объявляет — using namespace UE::PoseSearch;
166 Объявляет — const TConstArrayView<float> PoseValues = bReconstructPoseValues ? SearchIndex.GetReconstructedPoseValues(PoseIdx, ReconstructedPoseValuesBuffer) : SearchIndex.GetPoseValues(PoseIdx);
168 Если (SearchFilters.AreFiltersValid(SearchIndex, PoseValues, QueryValues, DynamicWeightsSqrt, PoseIdx #if UE_POSE_SEARCH_TRACE_ENABLED , ContinuingPoseCostAddend, ContinuingInteractionCostAddend, ContinuingContextInteractionCostAddend, Database #endif // UE_POSE_SEARCH_TRACE_ENABLED ))
174   Объявляет — FSearchResult Result;
175   Записывает в Result.PoseCost значение FPoseSearchCost(CompareFeatureVectors<bAlignedAndPadded>(PoseValues, QueryValues, DynamicWeightsSqrt), SearchIndex.PoseMetadata[PoseIdx].GetCostAddend(), ContinuingPoseCostAddend, ContinuingInteractionCostAddend, ContinuingContextInteractionCostAddend)
176   Записывает в Result.PoseIdx значение PoseIdx
177   Записывает в Result.EventPoseIdx значение EventPoseIdx
178   Записывает в Result.Database значение Database
180   Ветка препроцессора — #if WITH_EDITOR && ENABLE_ANIM_DEBUG && UE_POSE_SEARCH_TRACE_ENABLED
181     Записывает в Result.BestPosePos значение ResultIndex
184   Вызывает SearchResults.UpdateWith(Result)
186   Ветка препроцессора — #if UE_POSE_SEARCH_TRACE_ENABLED
187     Если (bTrackResult)
190       Вызывает SearchFilters.GetSearchContext().Track(Database, PoseIdx, EPoseCandidateFlags::Valid_Pose, Result.PoseCost)
```

<a id="sym-85854"></a>

## UE::PoseSearch::IterateOverBlendSpaceSamplingParameter

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 196 · function

```
void UE::PoseSearch::IterateOverBlendSpaceSamplingParameter(const UBlendSpace * BlendSpace,bool bUseSingleSample,const FVector & SingleSampleBlendParameters,bool bUseGridForSampling,int32 NumberOfHorizontalSamples,int32 NumberOfVerticalSamples,const TFunction<void (const FVector & BlendParameters)> & ProcessSamplingParameter)
```

AST · строки 196–242

```
200 Если (ensure(BlendSpace))
202   Если (bUseSingleSample)
204     Вызывает ProcessSamplingParameter(SingleSampleBlendParameters)
206   Иначе
206     Если (bUseGridForSampling)
208       Перебор — for (const FBlendSample& BlendSample : BlendSpace->GetBlendSamples())
210         Вызывает ProcessSamplingParameter(BlendSample.SampleValue)
213     Иначе
215       Объявляет — const int32 HorizontalBlendNum = FMath::Max(NumberOfHorizontalSamples, 1);
216       Объявляет — const int32 VerticalBlendNum = BlendSpace->IsA<UBlendSpace1D>() ? 1 : FMath::Max(NumberOfVerticalSamples, 1);
218       Объявляет — const FBlendParameter& HorizontalBlendParameter = BlendSpace->GetBlendParameter(0);
219       Объявляет — const FBlendParameter& VerticalBlendParameter = BlendSpace->GetBlendParameter(1);
221       Объявляет — const int32 WrapInputHorizontalBlendNum = HorizontalBlendParameter.bWrapInput ? HorizontalBlendNum + 1 : HorizontalBlendNum;
222       Объявляет — const int32 WrapInputVerticalBlendNum = VerticalBlendParameter.bWrapInput ? VerticalBlendNum + 1 : VerticalBlendNum;
224       Цикл — for (int32 HorizontalBlendIndex = 0; HorizontalBlendIndex < HorizontalBlendNum; HorizontalBlendIndex++)
226         Цикл — for (int32 VerticalBlendIndex = 0; VerticalBlendIndex < VerticalBlendNum; VerticalBlendIndex++)
228           Объявляет — const FVector BlendParameters = FVector( WrapInputHorizontalBlendNum > 1 ? HorizontalBlendParameter.Min + (HorizontalBlendParameter.Max - HorizontalBlendParameter.Min) * ((float)HorizontalBlendIndex) / (WrapInputHorizontalBlendNum - 1) : HorizontalBlendParameter.Min, WrapInputVerticalBlendNum > 1 ? VerticalBlendParameter.Min + (VerticalBlendParameter.Max - VerticalBlendParameter.Min) * ((float)VerticalBlendIndex) / (WrapInputVerticalBlendNum - 1) : VerticalBlendParameter.Min, 0.f);
237           Вызывает ProcessSamplingParameter(BlendParameters)
```

<a id="sym-85855"></a>

## UE::PoseSearch::IsBlendSpaceRootMotionEnabled

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 244 · function

```
bool UE::PoseSearch::IsBlendSpaceRootMotionEnabled(const UBlendSpace * BlendSpace)
```

AST · строки 244–259

```
246 Объявляет — bool bIsRootMotionUsedInBlendSpace = false;
247 Если (ensure(BlendSpace))
249   Вызывает BlendSpace->ForEachImmutableSample([&bIsRootMotionUsedInBlendSpace](const FBlendSample& Sample) { const UAnimSequence* Sequence = Sample.Animation.Get(); if (IsValid(Sequence) && Sequence->HasRootMotion()) { bIsRootMotionUsedInBlendSpace = true; } })
258 Возвращает bIsRootMotionUsedInBlendSpace
```

<a id="sym-85856"></a>

## UE::PoseSearch::IsBlendSpaceRootMotionEnabled::__anonb43496310102

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 250 · function

```
UE::PoseSearch::IsBlendSpaceRootMotionEnabled::__anonb43496310102(const FBlendSample& Sample)
```

Лямбда AST · строки 250–256

```
249 Захват лямбды — [&bIsRootMotionUsedInBlendSpace]
251 Объявляет — const UAnimSequence* Sequence = Sample.Animation.Get();
252 Если (IsValid(Sequence) && Sequence->HasRootMotion())
254   Записывает в bIsRootMotionUsedInBlendSpace значение true
```

<a id="sym-85857"></a>

## FPoseSearchDatabaseAnimationAssetBase::GetPlayLength

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 265 · function

```
float FPoseSearchDatabaseAnimationAssetBase::GetPlayLength(const FVector & BlendParameters) const
```

AST · строки 265–272

```
267 Если (const UAnimationAsset* AnimationAsset = Cast<UAnimationAsset>(GetAnimationAsset()))
269   Возвращает AnimationAsset->GetPlayLength()
271 Возвращает 0
```

<a id="sym-85858"></a>

## FPoseSearchDatabaseAnimationAssetBase::IsSkeletonCompatible

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 275 · function

```
bool FPoseSearchDatabaseAnimationAssetBase::IsSkeletonCompatible(TObjectPtr<const UPoseSearchSchema> InSchema) const
```

AST · строки 275–306

```
277 Если (!InSchema)
279   Возвращает false
282 Если (!GetAnimationAsset())
284   Возвращает true
287 Объявляет — const TArray<FPoseSearchRoledSkeleton>& RoledSkeletons = InSchema->GetRoledSkeletons();
288 Объявляет — const int32 NumRoles = GetNumRoles();
289 Объявляет — int32 NumValidRoles = 0;
291 Цикл — for (int RoleIdx = 0; RoleIdx < NumRoles; ++RoleIdx)
293   Объявляет — const UE::PoseSearch::FRole Role = GetRole(RoleIdx);
294   Объявляет — const FAssetData AssetData = IAssetRegistry::Get()->GetAssetByObjectPath(FSoftObjectPath(GetAnimationAssetForRole(Role)));
296   Перебор — for (const FPoseSearchRoledSkeleton& RoledSkeleton : RoledSkeletons)
298     Если (RoledSkeleton.Role == Role && RoledSkeleton.Skeleton && RoledSkeleton.Skeleton->IsCompatibleForEditor(AssetData))
300       Операция — ++NumValidRoles
305 Возвращает NumValidRoles == NumRoles
```

<a id="sym-85859"></a>

## FPoseSearchDatabaseAnimationAssetBase::IsMirrorOptionCompatible

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 308 · function

```
bool FPoseSearchDatabaseAnimationAssetBase::IsMirrorOptionCompatible(TObjectPtr<const UPoseSearchSchema> InSchema) const
```

AST · строки 308–343

```
310 Если (!InSchema)
312   Возвращает false
315 Если (MirrorOption == EPoseSearchMirrorOption::UnmirroredOnly)
317   Возвращает true
320 Если (!GetAnimationAsset())
322   Возвращает true
325 Объявляет — const TArray<FPoseSearchRoledSkeleton>& RoledSkeletons = InSchema->GetRoledSkeletons();
326 Объявляет — const int32 NumRoles = GetNumRoles();
327 Объявляет — int32 NumValidRoles = 0;
329 Цикл — for (int RoleIdx = 0; RoleIdx < NumRoles; ++RoleIdx)
331   Объявляет — const UE::PoseSearch::FRole Role = GetRole(RoleIdx);
333   Перебор — for (const FPoseSearchRoledSkeleton& RoledSkeleton : RoledSkeletons)
335     Если (RoledSkeleton.Role == Role && RoledSkeleton.MirrorDataTable)
337       Операция — ++NumValidRoles
342 Возвращает NumValidRoles == NumRoles
```

<a id="sym-85860"></a>

## FPoseSearchDatabaseAnimationAssetBase::GetPreviewMeshForRole

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 345 · function

```
USkeletalMesh * FPoseSearchDatabaseAnimationAssetBase::GetPreviewMeshForRole(const UE::PoseSearch::FRole & Role) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 345–348

```
347 Возвращает nullptr
```

<a id="sym-85861"></a>

## FPoseSearchDatabaseAnimationAssetBase::IterateOverSamplingParameter

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 350 · function

```
void FPoseSearchDatabaseAnimationAssetBase::IterateOverSamplingParameter(const TFunction<void (const FVector & BlendParameters)> & ProcessSamplingParameter) const
```

AST · строки 350–356

```
352 Если (GetAnimationAsset())
354   Вызывает ProcessSamplingParameter(FVector::ZeroVector)
```

<a id="sym-85862"></a>

## FPoseSearchDatabaseAnimationAssetBase::GetName

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 361 · function

```
const FString FPoseSearchDatabaseAnimationAssetBase::GetName() const
```

AST · строки 361–364

```
363 Возвращает GetNameSafe(GetAnimationAsset())
```

<a id="sym-85863"></a>

## FPoseSearchDatabaseAnimationAssetBase::GetAnimationAssetForRole

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 367 · function

```
UAnimationAsset * FPoseSearchDatabaseAnimationAssetBase::GetAnimationAssetForRole(const UE::PoseSearch::FRole & Role) const
```

AST · строки 367–371

```
369 Вызывает ensure(GetNumRoles() == 1)
370 Возвращает Cast<UAnimationAsset>(GetAnimationAsset())
```

<a id="sym-85864"></a>

## FPoseSearchDatabaseAnimationAssetBase::GetRootTransformOriginForRole

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 373 · function

```
FTransform FPoseSearchDatabaseAnimationAssetBase::GetRootTransformOriginForRole(const UE::PoseSearch::FRole & Role) const
```

AST · строки 373–377

```
375 Вызывает ensure(GetNumRoles() == 1)
376 Возвращает FTransform::Identity
```

<a id="sym-85865"></a>

## FPoseSearchDatabaseAnimationAssetBase::UpdateFrom

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 381 · function

```
bool FPoseSearchDatabaseAnimationAssetBase::UpdateFrom(const FPoseSearchDatabaseAnimationAssetBase & Source)
```

AST · строки 381–389

```
383 Если (BranchInId != 0 && BranchInId == Source.BranchInId)
385   Вызывает SetSamplingRange(Source.GetSamplingRange())
386   Возвращает true
388 Возвращает false
```

<a id="sym-85866"></a>

## FPoseSearchDatabaseAnimationAssetBase::GetEditorMemSize

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 391 · function

```
int64 FPoseSearchDatabaseAnimationAssetBase::GetEditorMemSize() const
```

AST · строки 391–395

```
393 Объявляет — FArchiveCountMem EditorMemCount(GetAnimationAsset());
394 Возвращает EditorMemCount.GetNum()
```

<a id="sym-85867"></a>

## FPoseSearchDatabaseAnimationAssetBase::GetEffectiveSamplingRange

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 397 · function

```
FFloatInterval FPoseSearchDatabaseAnimationAssetBase::GetEffectiveSamplingRange(const FVector & BlendParameters) const
```

AST · строки 397–400

```
399 Возвращает GetEffectiveSamplingRange(GetPlayLength(BlendParameters), GetSamplingRange())
```

<a id="sym-85868"></a>

## FPoseSearchDatabaseAnimationAssetBase::GetEffectiveSamplingRange

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 402 · function

```
FFloatInterval FPoseSearchDatabaseAnimationAssetBase::GetEffectiveSamplingRange(float PlayLength,const FFloatInterval & SamplingRange)
```

AST с фрагментами · строки 402–417

```
404 Объявляет — const bool bSampleAll = (SamplingRange.Min == 0.0f) && (SamplingRange.Max == 0.0f);
405 Объявляет — FFloatInterval Range;
406 Записывает в Range.Min значение bSampleAll ? 0.0f : SamplingRange.Min
407 Записывает в Range.Max значение bSampleAll ? PlayLength : FMath::Min(PlayLength, SamplingRange.Max)
409 Если (Range.Min > Range.Max)
411   Записывает в UE_LOGF(LogPoseSearch, Warning, "Sampling range minimum (%f) is greated than max (%f). Setting min to be equal to max.", Range.Min, Range.Max) Range.Min значение Range.Max
416 Возвращает Range
```

<a id="sym-85869"></a>

## FPoseSearchDatabaseAnimationAsset::GetAnimationAsset

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 422 · function

```
UObject * FPoseSearchDatabaseAnimationAsset::GetAnimationAsset() const
```

Возвращает результат AnimAsset.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 422–425

```
424 Возвращает AnimAsset.Get()
```

<a id="sym-85870"></a>

## FPoseSearchDatabaseAnimationAsset::GetPlayLength

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 427 · function

```
float FPoseSearchDatabaseAnimationAsset::GetPlayLength(const FVector & BlendParameters) const
```

AST · строки 427–449

```
429 Если (!AnimAsset)
431   Возвращает 0.f
434 Если (const UBlendSpace* BlendSpace = Cast<UBlendSpace>(AnimAsset))
436   Объявляет — int32 TriangulationIndex = 0;
437   Объявляет — TArray<FBlendSampleData> BlendSamples;
438   Вызывает BlendSpace->GetSamplesFromBlendInput(BlendParameters, BlendSamples, TriangulationIndex, true)
439   Объявляет — const float PlayLength = BlendSpace->GetAnimationLengthFromSampleData(BlendSamples);
440   Возвращает PlayLength
443 Если (const UMultiAnimAsset* MultiAnimAsset = Cast<UMultiAnimAsset>(AnimAsset))
445   Возвращает MultiAnimAsset->GetPlayLength(BlendParameters)
448 Возвращает FPoseSearchDatabaseAnimationAssetBase::GetPlayLength(BlendParameters)
```

<a id="sym-85871"></a>

## FPoseSearchDatabaseAnimationAsset::GetNumRoles

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 451 · function

```
int32 FPoseSearchDatabaseAnimationAsset::GetNumRoles() const
```

AST · строки 451–458

```
453 Если (const UMultiAnimAsset* MultiAnimAsset = Cast<UMultiAnimAsset>(AnimAsset))
455   Возвращает MultiAnimAsset->GetNumRoles()
457 Возвращает FPoseSearchDatabaseAnimationAssetBase::GetNumRoles()
```

<a id="sym-85872"></a>

## FPoseSearchDatabaseAnimationAsset::GetRole

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 460 · function

```
UE::PoseSearch::FRole FPoseSearchDatabaseAnimationAsset::GetRole(int32 RoleIndex) const
```

AST · строки 460–467

```
462 Если (const UMultiAnimAsset* MultiAnimAsset = Cast<UMultiAnimAsset>(AnimAsset))
464   Возвращает MultiAnimAsset->GetRole(RoleIndex)
466 Возвращает FPoseSearchDatabaseAnimationAssetBase::GetRole(RoleIndex)
```

<a id="sym-85873"></a>

## FPoseSearchDatabaseAnimationAsset::GetAnimationAssetForRole

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 469 · function

```
UAnimationAsset * FPoseSearchDatabaseAnimationAsset::GetAnimationAssetForRole(const UE::PoseSearch::FRole & Role) const
```

AST · строки 469–476

```
471 Если (const UMultiAnimAsset* MultiAnimAsset = Cast<UMultiAnimAsset>(AnimAsset))
473   Возвращает MultiAnimAsset->GetAnimationAsset(Role)
475 Возвращает FPoseSearchDatabaseAnimationAssetBase::GetAnimationAssetForRole(Role)
```

<a id="sym-85874"></a>

## FPoseSearchDatabaseAnimationAsset::GetRootTransformOriginForRole

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 478 · function

```
FTransform FPoseSearchDatabaseAnimationAsset::GetRootTransformOriginForRole(const UE::PoseSearch::FRole & Role) const
```

AST · строки 478–485

```
480 Если (const UMultiAnimAsset* MultiAnimAsset = Cast<UMultiAnimAsset>(AnimAsset))
482   Возвращает MultiAnimAsset->GetOrigin(Role)
484 Возвращает FPoseSearchDatabaseAnimationAssetBase::GetRootTransformOriginForRole(Role)
```

<a id="sym-85875"></a>

## FPoseSearchDatabaseAnimationAsset::GetAnimationAssetStaticClass

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 489 · function

```
UClass * FPoseSearchDatabaseAnimationAsset::GetAnimationAssetStaticClass() const
```

AST · строки 489–497

```
491 Если (!AnimAsset)
493   Возвращает nullptr
496 Возвращает AnimAsset->GetClass()
```

<a id="sym-85876"></a>

## FPoseSearchDatabaseAnimationAsset::IsLooping

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 499 · function

```
bool FPoseSearchDatabaseAnimationAsset::IsLooping(const UObject * AnimAsset,const FFloatInterval & SamplingRange)
```

AST · строки 499–522

```
501 Если (!AnimAsset)
503   Возвращает false
506 Если (const UAnimSequenceBase* AnimSequenceBase = Cast<UAnimSequenceBase>(AnimAsset))
508   Возвращает AnimSequenceBase->bLoop && SamplingRange.Min == 0.f && SamplingRange.Max == 0.f
511 Если (const UBlendSpace* BlendSpace = Cast<UBlendSpace>(AnimAsset))
513   Возвращает BlendSpace->bLoop
516 Если (const UMultiAnimAsset* MultiAnimAsset = Cast<UMultiAnimAsset>(AnimAsset))
518   Возвращает MultiAnimAsset->IsLooping() && SamplingRange.Min == 0.f && SamplingRange.Max == 0.f
521 Возвращает false
```

<a id="sym-85877"></a>

## FPoseSearchDatabaseAnimationAsset::IsLooping

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 524 · function

```
bool FPoseSearchDatabaseAnimationAsset::IsLooping() const
```

Возвращает результат IsLooping с аргументами AnimAsset, SamplingRange. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 524–527

```
526 Возвращает IsLooping(AnimAsset, SamplingRange)
```

<a id="sym-85878"></a>

## FPoseSearchDatabaseAnimationAsset::IsRootMotionEnabled

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 529 · function

```
bool FPoseSearchDatabaseAnimationAsset::IsRootMotionEnabled(const UObject * AnimAsset)
```

AST · строки 529–552

```
531 Если (!AnimAsset)
533   Возвращает false
536 Если (const UAnimSequenceBase* AnimSequenceBase = Cast<UAnimSequenceBase>(AnimAsset))
538   Возвращает AnimSequenceBase->HasRootMotion()
541 Если (const UBlendSpace* BlendSpace = Cast<UBlendSpace>(AnimAsset))
543   Возвращает UE::PoseSearch::IsBlendSpaceRootMotionEnabled(BlendSpace)
546 Если (const UMultiAnimAsset* MultiAnimAsset = Cast<UMultiAnimAsset>(AnimAsset))
548   Возвращает MultiAnimAsset->HasRootMotion()
551 Возвращает false
```

<a id="sym-85879"></a>

## FPoseSearchDatabaseAnimationAsset::IsRootMotionEnabled

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 554 · function

```
bool FPoseSearchDatabaseAnimationAsset::IsRootMotionEnabled() const
```

Возвращает результат IsRootMotionEnabled с аргументами AnimAsset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 554–557

```
556 Возвращает IsRootMotionEnabled(AnimAsset)
```

<a id="sym-85880"></a>

## FPoseSearchDatabaseAnimationAsset::GetEffectiveSamplingRange

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 559 · function

```
FFloatInterval FPoseSearchDatabaseAnimationAsset::GetEffectiveSamplingRange(const FVector & BlendParameters) const
```

AST · строки 559–574

```
561 Если (const UBlendSpace* BlendSpace = Cast<UBlendSpace>(AnimAsset))
563   Объявляет — const float PlayLength = GetPlayLength(BlendParameters);
566   Объявляет — FFloatInterval ScaledSamplingRange = SamplingRange;
567   Обновляет ScaledSamplingRange.Min операцией *= с PlayLength
568   Обновляет ScaledSamplingRange.Max операцией *= с PlayLength
570   Возвращает FPoseSearchDatabaseAnimationAssetBase::GetEffectiveSamplingRange(PlayLength, ScaledSamplingRange)
573 Возвращает FPoseSearchDatabaseAnimationAssetBase::GetEffectiveSamplingRange(BlendParameters)
```

<a id="sym-85881"></a>

## FPoseSearchDatabaseAnimationAsset::IterateOverSamplingParameter

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 576 · function

```
void FPoseSearchDatabaseAnimationAsset::IterateOverSamplingParameter(const TFunction<void (const FVector & BlendParameters)> & ProcessSamplingParameter) const
```

AST · строки 576–614

```
578 Если (const UBlendSpace* BlendSpace = Cast<UBlendSpace>(AnimAsset))
580   Вызывает UE::PoseSearch::IterateOverBlendSpaceSamplingParameter(BlendSpace, bUseSingleSample, FVector(BlendParamX, BlendParamY, 0.f), bUseGridForSampling, NumberOfHorizontalSamples, NumberOfVerticalSamples, ProcessSamplingParameter)
583 Иначе
583   Если (const UMultiAnimAsset* MultiAnimAsset = Cast<UMultiAnimAsset>(AnimAsset))
585     Объявляет — const UBlendSpace* MultiAnimAssetBlendSpace = nullptr;
586     Цикл — for (int32 RoleIndex = 0; RoleIndex < MultiAnimAsset->GetNumRoles(); ++RoleIndex)
588       Если (const UAnimationAsset* AnimationAsset = MultiAnimAsset->GetAnimationAsset(MultiAnimAsset->GetRole(RoleIndex)))
590         Если (AnimationAsset->GetClass()->IsChildOf(UBlendSpace::StaticClass()))
593           Записывает в MultiAnimAssetBlendSpace значение Cast<UBlendSpace>(AnimationAsset)
594           Вызывает ensure(MultiAnimAssetBlendSpace)
595           Выходит из ближайшего цикла или switch — break;
600     Если (MultiAnimAssetBlendSpace)
602       Вызывает UE::PoseSearch::IterateOverBlendSpaceSamplingParameter(MultiAnimAssetBlendSpace, false, FVector::ZeroVector, false, NumberOfHorizontalSamples, NumberOfVerticalSamples, ProcessSamplingParameter)
605     Иначе
607       Вызывает ProcessSamplingParameter(FVector::ZeroVector)
610   Иначе
612     Вызывает FPoseSearchDatabaseAnimationAssetBase::IterateOverSamplingParameter(ProcessSamplingParameter)
```

<a id="sym-85882"></a>

## FPoseSearchDatabaseAnimationAsset::GetPreviewMeshForRole

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 619 · function

```
USkeletalMesh * FPoseSearchDatabaseAnimationAsset::GetPreviewMeshForRole(const UE::PoseSearch::FRole & Role) const
```

AST · строки 619–626

```
621 Если (UMultiAnimAsset* MultiAnimAsset = Cast<UMultiAnimAsset>(AnimAsset))
623   Возвращает MultiAnimAsset->GetPreviewMesh(Role)
625 Возвращает FPoseSearchDatabaseAnimationAssetBase::GetPreviewMeshForRole(Role)
```

<a id="sym-85883"></a>

## FPoseSearchDatabaseSequence::GetAnimationAsset

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 632 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UObject * FPoseSearchDatabaseSequence::GetAnimationAsset() const
```

Возвращает результат Sequence.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 632–635

```
634 Возвращает Sequence.Get()
```

<a id="sym-85884"></a>

## FPoseSearchDatabaseSequence::GetAnimationAssetStaticClass

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 638 · function

```
UClass * FPoseSearchDatabaseSequence::GetAnimationAssetStaticClass() const
```

Возвращает результат UAnimSequence::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 638–641

```
640 Возвращает UAnimSequence::StaticClass()
```

<a id="sym-85885"></a>

## FPoseSearchDatabaseSequence::IsLooping

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 643 · function

```
bool FPoseSearchDatabaseSequence::IsLooping() const
```

AST · строки 643–649

```
645 Возвращает Sequence && Sequence->bLoop && SamplingRange.Min == 0.f && SamplingRange.Max == 0.f
```

<a id="sym-85886"></a>

## FPoseSearchDatabaseSequence::IsRootMotionEnabled

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 651 · function

```
bool FPoseSearchDatabaseSequence::IsRootMotionEnabled() const
```

AST · строки 651–654

```
653 Возвращает Sequence ? Sequence->HasRootMotion() : false
```

<a id="sym-85887"></a>

## FPoseSearchDatabaseBlendSpace::GetAnimationAsset

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 659 · function

```
UObject * FPoseSearchDatabaseBlendSpace::GetAnimationAsset() const
```

Возвращает результат BlendSpace.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 659–662

```
661 Возвращает BlendSpace.Get()
```

<a id="sym-85888"></a>

## FPoseSearchDatabaseBlendSpace::GetPlayLength

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 664 · function

```
float FPoseSearchDatabaseBlendSpace::GetPlayLength(const FVector & BlendParameters) const
```

AST · строки 664–671

```
666 Объявляет — int32 TriangulationIndex = 0;
667 Объявляет — TArray<FBlendSampleData> BlendSamples;
668 Вызывает BlendSpace->GetSamplesFromBlendInput(BlendParameters, BlendSamples, TriangulationIndex, true)
669 Объявляет — const float PlayLength = BlendSpace->GetAnimationLengthFromSampleData(BlendSamples);
670 Возвращает PlayLength
```

<a id="sym-85889"></a>

## FPoseSearchDatabaseBlendSpace::GetAnimationAssetStaticClass

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 674 · function

```
UClass * FPoseSearchDatabaseBlendSpace::GetAnimationAssetStaticClass() const
```

Возвращает результат UBlendSpace::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 674–677

```
676 Возвращает UBlendSpace::StaticClass()
```

<a id="sym-85890"></a>

## FPoseSearchDatabaseBlendSpace::IsLooping

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 679 · function

```
bool FPoseSearchDatabaseBlendSpace::IsLooping() const
```

AST · строки 679–682

```
681 Возвращает BlendSpace && BlendSpace->bLoop
```

<a id="sym-85891"></a>

## FPoseSearchDatabaseBlendSpace::IsRootMotionEnabled

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 684 · function

```
bool FPoseSearchDatabaseBlendSpace::IsRootMotionEnabled() const
```

AST · строки 684–691

```
686 Если (BlendSpace)
688   Возвращает UE::PoseSearch::IsBlendSpaceRootMotionEnabled(BlendSpace)
690 Возвращает false
```

<a id="sym-85892"></a>

## FPoseSearchDatabaseBlendSpace::GetEffectiveSamplingRange

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 693 · function

```
FFloatInterval FPoseSearchDatabaseBlendSpace::GetEffectiveSamplingRange(const FVector & BlendParameters) const
```

AST · строки 693–708

```
695 Если (BlendSpace)
697   Объявляет — const float PlayLength = GetPlayLength(BlendParameters);
700   Объявляет — FFloatInterval ScaledSamplingRange = SamplingRange;
701   Обновляет ScaledSamplingRange.Min операцией *= с PlayLength
702   Обновляет ScaledSamplingRange.Max операцией *= с PlayLength
704   Возвращает FPoseSearchDatabaseAnimationAssetBase::GetEffectiveSamplingRange(PlayLength, ScaledSamplingRange)
707 Возвращает FFloatInterval(0.f, 0.f)
```

<a id="sym-85893"></a>

## FPoseSearchDatabaseBlendSpace::IterateOverSamplingParameter

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 710 · function

```
void FPoseSearchDatabaseBlendSpace::IterateOverSamplingParameter(const TFunction<void (const FVector & BlendParameters)> & ProcessSamplingParameter) const
```

AST · строки 710–717

```
712 Если (BlendSpace)
714   Вызывает UE::PoseSearch::IterateOverBlendSpaceSamplingParameter(BlendSpace, bUseSingleSample, FVector(BlendParamX, BlendParamY, 0.f), bUseGridForSampling, NumberOfHorizontalSamples, NumberOfVerticalSamples, ProcessSamplingParameter)
```

<a id="sym-85894"></a>

## FPoseSearchDatabaseAnimComposite::GetAnimationAsset

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 723 · function

```
UObject * FPoseSearchDatabaseAnimComposite::GetAnimationAsset() const
```

Возвращает результат AnimComposite.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 723–726

```
725 Возвращает AnimComposite.Get()
```

<a id="sym-85895"></a>

## FPoseSearchDatabaseAnimComposite::GetAnimationAssetStaticClass

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 729 · function

```
UClass * FPoseSearchDatabaseAnimComposite::GetAnimationAssetStaticClass() const
```

Возвращает результат UAnimComposite::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 729–732

```
731 Возвращает UAnimComposite::StaticClass()
```

<a id="sym-85896"></a>

## FPoseSearchDatabaseAnimComposite::IsLooping

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 734 · function

```
bool FPoseSearchDatabaseAnimComposite::IsLooping() const
```

AST · строки 734–740

```
736 Возвращает AnimComposite && AnimComposite->bLoop && SamplingRange.Min == 0.f && SamplingRange.Max == 0.f
```

<a id="sym-85897"></a>

## FPoseSearchDatabaseAnimComposite::IsRootMotionEnabled

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 742 · function

```
bool FPoseSearchDatabaseAnimComposite::IsRootMotionEnabled() const
```

AST · строки 742–745

```
744 Возвращает AnimComposite ? AnimComposite->HasRootMotion() : false
```

<a id="sym-85898"></a>

## FPoseSearchDatabaseAnimMontage::GetAnimationAsset

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 750 · function

```
UObject * FPoseSearchDatabaseAnimMontage::GetAnimationAsset() const
```

Возвращает результат AnimMontage.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 750–753

```
752 Возвращает AnimMontage.Get()
```

<a id="sym-85899"></a>

## FPoseSearchDatabaseAnimMontage::GetAnimationAssetStaticClass

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 756 · function

```
UClass * FPoseSearchDatabaseAnimMontage::GetAnimationAssetStaticClass() const
```

Возвращает результат UAnimMontage::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 756–759

```
758 Возвращает UAnimMontage::StaticClass()
```

<a id="sym-85900"></a>

## FPoseSearchDatabaseAnimMontage::IsLooping

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 761 · function

```
bool FPoseSearchDatabaseAnimMontage::IsLooping() const
```

AST · строки 761–767

```
763 Возвращает AnimMontage && AnimMontage->bLoop && SamplingRange.Min == 0.f && SamplingRange.Max == 0.f
```

<a id="sym-85901"></a>

## FPoseSearchDatabaseAnimMontage::IsRootMotionEnabled

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 769 · function

```
bool FPoseSearchDatabaseAnimMontage::IsRootMotionEnabled() const
```

AST · строки 769–772

```
771 Возвращает AnimMontage ? AnimMontage->HasRootMotion() : false
```

<a id="sym-85902"></a>

## FPoseSearchDatabaseMultiAnimAsset::GetPreviewMeshForRole

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 778 · function

```
USkeletalMesh * FPoseSearchDatabaseMultiAnimAsset::GetPreviewMeshForRole(const UE::PoseSearch::FRole & Role) const
```

AST · строки 778–781

```
780 Возвращает MultiAnimAsset ? MultiAnimAsset->GetPreviewMesh(Role) : nullptr
```

<a id="sym-85903"></a>

## FPoseSearchDatabaseMultiAnimAsset::GetAnimationAsset

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 784 · function

```
UObject * FPoseSearchDatabaseMultiAnimAsset::GetAnimationAsset() const
```

Возвращает результат MultiAnimAsset.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 784–787

```
786 Возвращает MultiAnimAsset.Get()
```

<a id="sym-85904"></a>

## FPoseSearchDatabaseMultiAnimAsset::GetPlayLength

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 789 · function

```
float FPoseSearchDatabaseMultiAnimAsset::GetPlayLength(const FVector & BlendParameters) const
```

AST · строки 789–792

```
791 Возвращает MultiAnimAsset ? MultiAnimAsset->GetPlayLength(BlendParameters) : 0.f
```

<a id="sym-85905"></a>

## FPoseSearchDatabaseMultiAnimAsset::GetNumRoles

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 794 · function

```
int32 FPoseSearchDatabaseMultiAnimAsset::GetNumRoles() const
```

AST · строки 794–797

```
796 Возвращает MultiAnimAsset ? MultiAnimAsset->GetNumRoles() : 0
```

<a id="sym-85906"></a>

## FPoseSearchDatabaseMultiAnimAsset::GetRole

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 799 · function

```
UE::PoseSearch::FRole FPoseSearchDatabaseMultiAnimAsset::GetRole(int32 RoleIndex) const
```

AST · строки 799–802

```
801 Возвращает MultiAnimAsset ? MultiAnimAsset->GetRole(RoleIndex) : UE::PoseSearch::DefaultRole
```

<a id="sym-85907"></a>

## FPoseSearchDatabaseMultiAnimAsset::GetAnimationAssetForRole

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 804 · function

```
UAnimationAsset * FPoseSearchDatabaseMultiAnimAsset::GetAnimationAssetForRole(const UE::PoseSearch::FRole & Role) const
```

AST · строки 804–807

```
806 Возвращает MultiAnimAsset ? MultiAnimAsset->GetAnimationAsset(Role) : nullptr
```

<a id="sym-85908"></a>

## FPoseSearchDatabaseMultiAnimAsset::GetRootTransformOriginForRole

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 809 · function

```
FTransform FPoseSearchDatabaseMultiAnimAsset::GetRootTransformOriginForRole(const UE::PoseSearch::FRole & Role) const
```

AST · строки 809–812

```
811 Возвращает MultiAnimAsset ? MultiAnimAsset->GetOrigin(Role) : FTransform::Identity
```

<a id="sym-85909"></a>

## FPoseSearchDatabaseMultiAnimAsset::GetAnimationAssetStaticClass

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 815 · function

```
UClass * FPoseSearchDatabaseMultiAnimAsset::GetAnimationAssetStaticClass() const
```

Возвращает результат UMultiAnimAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 815–818

```
817 Возвращает UMultiAnimAsset::StaticClass()
```

<a id="sym-85910"></a>

## FPoseSearchDatabaseMultiAnimAsset::IsLooping

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 820 · function

```
bool FPoseSearchDatabaseMultiAnimAsset::IsLooping() const
```

AST · строки 820–826

```
822 Возвращает MultiAnimAsset && MultiAnimAsset->IsLooping() && SamplingRange.Min == 0.f && SamplingRange.Max == 0.f
```

<a id="sym-85911"></a>

## FPoseSearchDatabaseMultiAnimAsset::IsRootMotionEnabled

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 828 · function

```
bool FPoseSearchDatabaseMultiAnimAsset::IsRootMotionEnabled() const
```

AST · строки 828–831

```
830 Возвращает MultiAnimAsset ? MultiAnimAsset->HasRootMotion() : false
```

<a id="sym-85912"></a>

## FPoseSearchDatabaseMultiAnimAsset::IterateOverSamplingParameter

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 833 · function

```
void FPoseSearchDatabaseMultiAnimAsset::IterateOverSamplingParameter(const TFunction<void (const FVector & BlendParameters)> & ProcessSamplingParameter) const
```

AST · строки 833–862

```
835 Если (MultiAnimAsset)
837   Объявляет — const UBlendSpace* BlendSpace = nullptr;
838   Цикл — for (int32 RoleIndex = 0; RoleIndex < MultiAnimAsset->GetNumRoles(); ++RoleIndex)
840     Если (const UAnimationAsset* AnimationAsset = MultiAnimAsset->GetAnimationAsset(MultiAnimAsset->GetRole(RoleIndex)))
842       Если (AnimationAsset->GetClass()->IsChildOf(UBlendSpace::StaticClass()))
845         Записывает в BlendSpace значение Cast<UBlendSpace>(AnimationAsset)
846         Вызывает ensure(BlendSpace)
847         Выходит из ближайшего цикла или switch — break;
852   Если (BlendSpace)
854     Вызывает UE::PoseSearch::IterateOverBlendSpaceSamplingParameter(BlendSpace, false, FVector::ZeroVector, false, NumberOfHorizontalSamples, NumberOfVerticalSamples, ProcessSamplingParameter)
857   Иначе
859     Вызывает ProcessSamplingParameter(FVector::ZeroVector)
```

<a id="sym-85913"></a>

## UPoseSearchDatabase::~UPoseSearchDatabase

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 868 · function

```
UPoseSearchDatabase::~UPoseSearchDatabase()
```

AST · строки 868–870

```
869 Пустое тело функции.
```

<a id="sym-85914"></a>

## UPoseSearchDatabase::SetSearchIndex

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 873 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UPoseSearchDatabase::SetSearchIndex(const UE::PoseSearch::FSearchIndex & SearchIndex)
```

AST · строки 873–879

```
875 Вызывает ensure(IsInGameThread())
876 Записывает в SearchIndexPrivate значение SearchIndex
878 Вызывает UpdateCachedProperties()
```

<a id="sym-85915"></a>

## UPoseSearchDatabase::UpdateCachedProperties

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 881 · function

```
void UPoseSearchDatabase::UpdateCachedProperties()
```

AST · строки 881–900

```
883 Объявляет — using namespace UE::PoseSearch;
885 Вызывает CachedAssetMap.Reset()
886 Цикл — for (int32 AssetIdx = 0; AssetIdx != SearchIndexPrivate.Assets.Num(); ++AssetIdx)
888   Объявляет — const FSearchIndexAsset& SearchIndexAsset = SearchIndexPrivate.Assets[AssetIdx];
890   Если (const FPoseSearchDatabaseAnimationAssetBase* DatabaseAnimationAssetBase = GetDatabaseAnimationAsset(SearchIndexAsset.GetSourceAssetIdx()))
892     Вызывает CachedAssetMap.FindOrAdd(DatabaseAnimationAssetBase->GetAnimationAsset()).Add(AssetIdx)
896 Перебор — for (FCachedAssetMapPair& CachedAssetMapPair : CachedAssetMap)
898   Вызывает CachedAssetMapPair.Value.Sort()
```

<a id="sym-85916"></a>

## UPoseSearchDatabase::GetAssetIndexesForSourceAsset

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 902 · function

```
TConstArrayView<int32> UPoseSearchDatabase::GetAssetIndexesForSourceAsset(const UObject * SourceAsset) const
```

AST · строки 902–909

```
904 Если (const TArray<int32>* IndexesForSourceAsset = CachedAssetMap.Find(SourceAsset))
906   Возвращает *IndexesForSourceAsset
908 Возвращает TConstArrayView<int32>()
```

<a id="sym-85917"></a>

## UPoseSearchDatabase::CalculateDynamicWeightsSqrt

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 911 · function

```
TConstArrayView<float> UPoseSearchDatabase::CalculateDynamicWeightsSqrt(TArrayView<float> DynamicWeightsSqrtBuffer) const
```

AST · строки 911–946

```
913 Объявляет — using namespace UE::PoseSearch;
914 Объявляет — const UE::PoseSearch::FSearchIndex& SearchIndex = GetSearchIndex();
915 Если (ensure(IsAligned(DynamicWeightsSqrtBuffer.GetData(), alignof(VectorRegister4Float))))
917   Если (ensure(DynamicWeightsSqrtBuffer.Num() == SearchIndex.WeightsSqrt.Num()))
919     Объявляет — bool bInitialized = false;
920     Вызывает Schema->IterateChannels([&bInitialized, &SearchIndex, &DynamicWeightsSqrtBuffer](const UPoseSearchFeatureChannel* Channel) { if (const UPoseSearchFeatureChannel_GroupBase* ChannelGroupBase = Cast<UPoseSearchFeatureChannel_GroupBase>(Channel)) { if (ChannelGroupBase->DebugWeightGroupID != INDEX_NONE && ChannelGroupBase->DebugWeightGroupID != GVarMotionMatchDebugWeightGroupID) { if (!bInitialized) { // initializing DynamicWeightsSqrtBuffer with the SearchIndex.WeightsSqrt FMemory::Memcpy(DynamicWeightsSqrtBuffer.GetData(), SearchIndex.WeightsSqrt.GetData(), SearchIndex.WeightsSqrt.Num() * sizeof(float)); bInitialized = true; } // zeroing out interval of weights in DynamicWeightsSqrtBuffer associated with ChannelGroupBase since its GroupID mismatch ValidWeightChannelGroup FMemory::Memzero(DynamicWeightsSqrtBuffer.GetData() + ChannelGroupBase->GetChannelDataOffset(), ChannelGroupBase->GetChannelCardinality() * sizeof(float)); } } })
939     Если (bInitialized)
941       Возвращает DynamicWeightsSqrtBuffer
945 Возвращает SearchIndex.WeightsSqrt
```

<a id="sym-85918"></a>

## UPoseSearchDatabase::CalculateDynamicWeightsSqrt::__anonb43496310202

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 921 · function

```
UPoseSearchDatabase::CalculateDynamicWeightsSqrt::__anonb43496310202(const UPoseSearchFeatureChannel* Channel)
```

Лямбда AST · строки 921–937

```
920 Захват лямбды — [&bInitialized, &SearchIndex, &DynamicWeightsSqrtBuffer]
922 Если (const UPoseSearchFeatureChannel_GroupBase* ChannelGroupBase = Cast<UPoseSearchFeatureChannel_GroupBase>(Channel))
924   Если (ChannelGroupBase->DebugWeightGroupID != INDEX_NONE && ChannelGroupBase->DebugWeightGroupID != GVarMotionMatchDebugWeightGroupID)
926     Если (!bInitialized)
929       Вызывает FMemory::Memcpy(DynamicWeightsSqrtBuffer.GetData(), SearchIndex.WeightsSqrt.GetData(), SearchIndex.WeightsSqrt.Num() * sizeof(float))
930       Записывает в bInitialized значение true
934     Вызывает FMemory::Memzero(DynamicWeightsSqrtBuffer.GetData() + ChannelGroupBase->GetChannelDataOffset(), ChannelGroupBase->GetChannelCardinality() * sizeof(float))
```

<a id="sym-85919"></a>

## UPoseSearchDatabase::AppendToClassSchema

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 949 · function

```
void UPoseSearchDatabase::AppendToClassSchema(FAppendToClassSchemaContext & Context)
```

AST · строки 949–957

```
951 Объявляет — using namespace UE::PoseSearch;
953 Вызывает Super::AppendToClassSchema(Context)
955 Вызывает Context.Update(&DatabaseIndexDerivedDataCacheKeyVersion, sizeof(DatabaseIndexDerivedDataCacheKeyVersion))
956 Вызывает Context.Update(&FDevSystemGuids::Get().POSESEARCHDB_DERIVEDDATA_VER, sizeof(FDevSystemGuids::Get().POSESEARCHDB_DERIVEDDATA_VER))
```

<a id="sym-85920"></a>

## UPoseSearchDatabase::GetSearchIndex

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 960 · function

```
const UE::PoseSearch::FSearchIndex & UPoseSearchDatabase::GetSearchIndex() const
```

Границы Ctags · строки 960–965

```
963 Вызывает ensure(Schema && !SearchIndexPrivate.IsEmpty() && SearchIndexPrivate.GetNumDimensions() == Schema->SchemaCardinality)
964 Возвращает SearchIndexPrivate
```

<a id="sym-85921"></a>

## UPoseSearchDatabase::GetPoseIndex

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 967 · function

```
int32 UPoseSearchDatabase::GetPoseIndex(const UObject * AnimationAsset,float AnimationAssetTime,bool bMirrored,const FVector & BlendParameters,const UE::PoseSearch::FStackAssetIndexes * AssetIndexesToConsider) const
```

AST · строки 967–1011

```
969 Объявляет — using namespace UE::PoseSearch;
971 Объявляет — int32 PoseIdx = INDEX_NONE;
973 Если (AnimationAsset)
975   Объявляет — float MinSquaredLength = UE_MAX_FLT;
976   Объявляет — const float SampleRate = Schema->SampleRate;
977   Объявляет — const TConstArrayView<int32> AssetIndexesForSourceAsset = GetAssetIndexesForSourceAsset(AnimationAsset);
979   Объявляет — const FSearchIndex& SearchIndex = GetSearchIndex();
980   Перебор — for (int32 AssetIndex : AssetIndexesForSourceAsset)
982     Объявляет — const FSearchIndexAsset& SearchIndexAsset = SearchIndex.Assets[AssetIndex];
983     Объявляет — const bool bIsAssetIndexValid = !AssetIndexesToConsider || AssetIndexesToConsider->Contains(SearchIndexAsset.GetSourceAssetIdx());
984     Если (bIsAssetIndexValid)
986       Если (SearchIndexAsset.IsMirrored() == bMirrored)
989         Объявляет — const float BlendParametersSquaredLength = (BlendParameters - SearchIndexAsset.GetBlendParameters()).SquaredLength();
991         Если (BlendParametersSquaredLength <= MinSquaredLength)
993           Объявляет — const FPoseSearchDatabaseAnimationAssetBase* DatabaseAnimationAssetBase = GetDatabaseAnimationAsset(SearchIndexAsset.GetSourceAssetIdx());
995           Вызывает ensure(DatabaseAnimationAssetBase && DatabaseAnimationAssetBase->GetAnimationAsset() == AnimationAsset)
997           Объявляет — const float RealAssetTime = AnimationAssetTime * SearchIndexAsset.GetToRealTimeFactor();
998           Объявляет — const int32 CurrentIdx = SearchIndexAsset.GetPoseIndexFromTime(RealAssetTime, SampleRate);
999           Если (CurrentIdx != INDEX_NONE)
1001             Записывает в MinSquaredLength значение BlendParametersSquaredLength
1002             Записывает в PoseIdx значение CurrentIdx
1010 Возвращает PoseIdx
```

<a id="sym-85922"></a>

## UPoseSearchDatabase::AddAnimationAsset

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 1014 · function

```
void UPoseSearchDatabase::AddAnimationAsset(FInstancedStruct AnimationAsset)
```

AST с фрагментами · строки 1014–1020

```
1016 Объявляет — using namespace UE::PoseSearch;
1017 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS AddAnimationAsset(UpgradeToDatabaseAnimationAsset(AnimationAsset));
1019 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-85923"></a>

## UPoseSearchDatabase::AddAnimationAsset

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 1022 · function

```
void UPoseSearchDatabase::AddAnimationAsset(const FPoseSearchDatabaseAnimationAsset & AnimationAsset)
```

AST · строки 1022–1025

```
1024 Вызывает InsertAnimationAssetAt(AnimationAsset, GetNumAnimationAssets())
```

<a id="sym-85924"></a>

## UPoseSearchDatabase::InsertAnimationAssetAt

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 1027 · function

```
void UPoseSearchDatabase::InsertAnimationAssetAt(const FPoseSearchDatabaseAnimationAsset & AnimationAsset,int32 AnimationAssetIndex)
```

AST · строки 1027–1039

```
1029 Если (DatabaseAnimationAssets.IsEmpty())
1031   Если (UChooserTable* Chooser = Cast<UChooserTable>(GetOuter()))
1033     Возвращает FPoseSearchColumn::InsertAnimationAssetAt(AnimationAsset, AnimationAssetIndex, Chooser, this)
1037 Вызывает ensure(AnimationAssetIndex >= 0 && AnimationAssetIndex <= DatabaseAnimationAssets.Num())
1038 Вызывает DatabaseAnimationAssets.Insert(AnimationAsset, AnimationAssetIndex)
```

<a id="sym-85925"></a>

## UPoseSearchDatabase::RemoveAnimationAssetAt

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 1041 · function

```
void UPoseSearchDatabase::RemoveAnimationAssetAt(int32 AnimationAssetIndex)
```

AST · строки 1041–1054

```
1043 Если (DatabaseAnimationAssets.IsEmpty())
1045   Если (UChooserTable* Chooser = Cast<UChooserTable>(GetOuter()))
1047     Вызывает FPoseSearchColumn::RemoveAnimationAssetAt(AnimationAssetIndex, Chooser, this)
1048     Завершает вызов без значения
1052 Вызывает ensure(DatabaseAnimationAssets.IsValidIndex(AnimationAssetIndex))
1053 Вызывает DatabaseAnimationAssets.RemoveAt(AnimationAssetIndex)
```

<a id="sym-85926"></a>

## UPoseSearchDatabase::SetAnimationAssetAt

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 1056 · function

```
void UPoseSearchDatabase::SetAnimationAssetAt(const FPoseSearchDatabaseAnimationAsset & AnimationAsset,int32 AnimationAssetIndex)
```

AST · строки 1056–1070

```
1058 Если (DatabaseAnimationAssets.IsEmpty())
1060   Если (UChooserTable* Chooser = Cast<UChooserTable>(GetOuter()))
1062     Возвращает FPoseSearchColumn::SetAnimationAssetAt(AnimationAsset, AnimationAssetIndex, Chooser, this)
1066 Если (DatabaseAnimationAssets.IsValidIndex(AnimationAssetIndex))
1068   Записывает в DatabaseAnimationAssets[AnimationAssetIndex] значение AnimationAsset
```

<a id="sym-85927"></a>

## UPoseSearchDatabase::GetDatabaseAnimationAsset

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 1073 · function

```
const FPoseSearchDatabaseAnimationAsset * UPoseSearchDatabase::GetDatabaseAnimationAsset(int32 AnimationAssetIndex) const
```

AST · строки 1073–1088

```
1075 Если (DatabaseAnimationAssets.IsEmpty())
1077   Если (UChooserTable* Chooser = Cast<UChooserTable>(GetOuter()))
1079     Возвращает FPoseSearchColumn::GetDatabaseAnimationAsset(AnimationAssetIndex, Chooser, this)
1083 Если (DatabaseAnimationAssets.IsValidIndex(AnimationAssetIndex))
1085   Возвращает &DatabaseAnimationAssets[AnimationAssetIndex]
1087 Возвращает nullptr
```

<a id="sym-85928"></a>

## UPoseSearchDatabase::GetMutableDatabaseAnimationAsset

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 1090 · function

```
FPoseSearchDatabaseAnimationAsset * UPoseSearchDatabase::GetMutableDatabaseAnimationAsset(int32 AnimationAssetIndex)
```

AST · строки 1090–1107

```
1092 Если (DatabaseAnimationAssets.IsEmpty())
1094   Если (UChooserTable* Chooser = Cast<UChooserTable>(GetOuter()))
1097     Вызывает ensure(false)
1098     Возвращает nullptr
1102 Если (DatabaseAnimationAssets.IsValidIndex(AnimationAssetIndex))
1104   Возвращает &DatabaseAnimationAssets[AnimationAssetIndex]
1106 Возвращает nullptr
```

<a id="sym-85929"></a>

## UPoseSearchDatabase::GetNumAnimationAssets

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 1109 · function

```
int32 UPoseSearchDatabase::GetNumAnimationAssets() const
```

AST · строки 1109–1120

```
1111 Если (DatabaseAnimationAssets.IsEmpty())
1113   Если (UChooserTable* Chooser = Cast<UChooserTable>(GetOuter()))
1115     Возвращает FPoseSearchColumn::GetNumAnimationAssets(Chooser, this)
1119 Возвращает DatabaseAnimationAssets.Num()
```

<a id="sym-85930"></a>

## UPoseSearchDatabase::GetAnimationAsset

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 1122 · function

```
UObject * UPoseSearchDatabase::GetAnimationAsset(int32 Index) const
```

AST · строки 1122–1129

```
1124 Если (const FPoseSearchDatabaseAnimationAsset* DatabaseAnimationAsset = GetDatabaseAnimationAsset(Index))
1126   Возвращает DatabaseAnimationAsset->GetAnimationAsset()
1128 Возвращает nullptr
```

<a id="sym-85931"></a>

## UPoseSearchDatabase::GetDatabaseAnimationAsset

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 1131 · function

```
const FPoseSearchDatabaseAnimationAsset * UPoseSearchDatabase::GetDatabaseAnimationAsset(const UE::PoseSearch::FSearchIndexAsset & SearchIndexAsset) const
```

AST · строки 1131–1134

```
1133 Возвращает GetDatabaseAnimationAsset(SearchIndexAsset.GetSourceAssetIdx())
```

<a id="sym-85932"></a>

## UPoseSearchDatabase::GetMutableDatabaseAnimationAsset

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 1136 · function

```
FPoseSearchDatabaseAnimationAsset * UPoseSearchDatabase::GetMutableDatabaseAnimationAsset(const UE::PoseSearch::FSearchIndexAsset & SearchIndexAsset)
```

AST с фрагментами · строки 1136–1141

```
1138 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GetMutableDatabaseAnimationAsset(SearchIndexAsset.GetSourceAssetIdx());
1140 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-85933"></a>

## UPoseSearchDatabase::GetNumberOfPrincipalComponents

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 1144 · function

```
int32 UPoseSearchDatabase::GetNumberOfPrincipalComponents() const
```

AST · строки 1144–1147

```
1146 Возвращает FMath::Min<int32>(NumberOfPrincipalComponents, Schema->SchemaCardinality)
```

<a id="sym-85934"></a>

## UPoseSearchDatabase::GetSkipSearchIfPossible

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 1150 · function

```
bool UPoseSearchDatabase::GetSkipSearchIfPossible() const
```

AST · строки 1150–1159

```
1152 Ветка препроцессора — #if WITH_EDITOR && ENABLE_ANIM_DEBUG && UE_POSE_SEARCH_TRACE_ENABLED
1153   Если (UE::PoseSearch::GVarMotionMatchCompareAgainstBruteForce)
1155     Возвращает false
1158 Возвращает true
```

<a id="sym-85935"></a>

## UPoseSearchDatabase::PostLoad

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 1161 · function

```
void UPoseSearchDatabase::PostLoad()
```

AST с фрагментами · строки 1161–1202

```
1163 Объявляет — using namespace UE::PoseSearch;
1165 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (!AnimationAssets_DEPRECATED.IsEmpty())
1168 Вызывает DatabaseAnimationAssets.Reserve(AnimationAssets_DEPRECATED.Num())
1169 Перебор — for (FInstancedStruct& AnimationAsset : AnimationAssets_DEPRECATED)
1171   Вызывает DatabaseAnimationAssets.Add(UpgradeToDatabaseAnimationAsset(AnimationAsset))
1173 Вызывает AnimationAssets_DEPRECATED.Empty()
1175 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS UpdateCachedProperties();
1179 Ветка препроцессора — #if WITH_EDITOR
1182   Если (GVarMotionMatchRequestAsyncBuildIndexOnPostLoad && !IsRunningCookCommandlet())
1184     Объявляет — ERequestAsyncBuildFlag Flag = ERequestAsyncBuildFlag::NewRequest;
1185     Ветка препроцессора — #if WITH_ENGINE
1197     Вызывает FAsyncPoseSearchDatabasesManagement::RequestAsyncBuildIndex(this, Flag)
1201 Вызывает Super::PostLoad()
```

<a id="sym-85936"></a>

## UPoseSearchDatabase::Contains

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 1204 · function

```
bool UPoseSearchDatabase::Contains(const UObject * Object) const
```

AST · строки 1204–1207

```
1206 Возвращает !GetAssetIndexesForSourceAsset(Object).IsEmpty()
```

<a id="sym-85937"></a>

## UPoseSearchDatabase::SynchronizeWithExternalDependencies

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 1210 · function

```
void UPoseSearchDatabase::SynchronizeWithExternalDependencies()
```

AST · строки 1210–1258

```
1212 Объявляет — TArray<FTopLevelAssetPath> AncestorClassNames;
1214 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
1216 Объявляет — TArray<FAssetIdentifier> Referencers;
1217 Вызывает AssetRegistry.GetReferencers(GetPackage()->GetFName(), Referencers)
1220 Вызывает Algo::Sort(Referencers, [](FAssetIdentifier One, FAssetIdentifier Two) -> bool { return One.PackageName.Compare(Two.PackageName) < 0; })
1225 Объявляет — TArray<UAnimSequenceBase*> SequencesBase;
1226 Перебор — for (const FAssetIdentifier& Referencer : Referencers)
1228   Объявляет — TArray<FAssetData> Assets;
1229   Объявляет — const bool bSearchOnDiskAssetsOnly = IsRunningCookCommandlet();
1230   Вызывает AssetRegistry.GetAssetsByPackageName(Referencer.PackageName, Assets, bSearchOnDiskAssetsOnly)
1232   Перебор — for (const FAssetData& Asset : Assets)
1234     Если (Asset.IsInstanceOf(UAnimSequenceBase::StaticClass()))
1236       Если (UAnimSequenceBase* SequenceBase = Cast<UAnimSequenceBase>(Asset.FastGetAsset(true)))
1238         Перебор — for (const FAnimNotifyEvent& NotifyEvent : SequenceBase->Notifies)
1240           Если (const UAnimNotifyState_PoseSearchBranchIn* BranchIn = Cast<UAnimNotifyState_PoseSearchBranchIn>(NotifyEvent.NotifyStateClass))
1242             Если (BranchIn->Database == this)
1244               Вызывает SequencesBase.AddUnique(SequenceBase)
1245               Выходит из ближайшего цикла или switch — break;
1254 Если (!SequencesBase.IsEmpty())
1256   Вызывает SynchronizeWithExternalDependencies(SequencesBase)
```

<a id="sym-85938"></a>

## UPoseSearchDatabase::SynchronizeWithExternalDependencies::__anonb43496310302

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 1221 · function

```
bool UPoseSearchDatabase::SynchronizeWithExternalDependencies::__anonb43496310302(FAssetIdentifier One, FAssetIdentifier Two)
```

Лямбда AST · строки 1221–1223

```
1220 Захват лямбды — []
1222 Возвращает One.PackageName.Compare(Two.PackageName) < 0
```

<a id="sym-85939"></a>

## UPoseSearchDatabase::SynchronizeWithExternalDependencies

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 1260 · function

```
void UPoseSearchDatabase::SynchronizeWithExternalDependencies(TConstArrayView<UAnimSequenceBase * > SequencesBase)
```

AST · строки 1260–1368

```
1263 Объявляет — TArray<FPoseSearchDatabaseAnimationAsset> NewDatabaseAnimationAssets = DatabaseAnimationAssets;
1264 Объявляет — TArray<FPoseSearchDatabaseAnimationAsset> TempDatabaseAnimationAssets;
1267 Перебор — for (FPoseSearchDatabaseAnimationAsset& DatabaseAnimationAsset : NewDatabaseAnimationAssets)
1269   Объявляет — const bool bRequiresSynchronization = DatabaseAnimationAsset.IsSynchronizedWithExternalDependency() && SequencesBase.Contains(DatabaseAnimationAsset.GetAnimationAsset());
1270   Если (!bRequiresSynchronization)
1272     Вызывает TempDatabaseAnimationAssets.Add(DatabaseAnimationAsset)
1277 Перебор — for (UAnimSequenceBase* SequenceBase : SequencesBase)
1279   Если (SequenceBase)
1281     Объявляет — UPackage* SequenceBasePackage = SequenceBase->GetPackage();
1282     Если (!SequenceBasePackage)
1284       Вызывает UE_LOGF(LogPoseSearch, Warning, "AnimSequenceBase '%ls' cannot be synchronized with PoseSearchDatabase '%ls' because it's not in a package", *SequenceBase->GetName(), *GetName())
1286     Иначе
1286       Если (SequenceBasePackage->HasAnyFlags(RF_Transient | RF_DuplicateTransient | RF_MirroredGarbage))
1288         Вызывает UE_LOGF(LogPoseSearch, Warning, "AnimSequenceBase '%ls' cannot be synchronized with PoseSearchDatabase '%ls' because it's in a package transient or garbaged package", *SequenceBase->GetName(), *GetName())
1290       Иначе
1290         Если (SequenceBase->HasAnyFlags(RF_Transient | RF_DuplicateTransient | RF_MirroredGarbage))
1292           Вызывает UE_LOGF(LogPoseSearch, Warning, "AnimSequenceBase '%ls' cannot be synchronized with PoseSearchDatabase '%ls' because it's transient or garbaged", *SequenceBase->GetName(), *GetName())
1294         Иначе
1296           Перебор — for (const FAnimNotifyEvent& NotifyEvent : SequenceBase->Notifies)
1298             Если (const UAnimNotifyState_PoseSearchBranchIn* PoseSearchBranchIn = Cast<UAnimNotifyState_PoseSearchBranchIn>(NotifyEvent.NotifyStateClass))
1300               Если (PoseSearchBranchIn->Database == this)
1302                 Объявляет — auto GetSamplingRange = [](const FAnimNotifyEvent& NotifyEvent, const UAnimSequenceBase* SequenceBase) -> FFloatInterval { FFloatInterval SamplingRange(NotifyEvent.GetTime(), NotifyEvent.GetTime() + NotifyEvent.GetDuration()); if (SamplingRange.Min <= NotifyEvent.TriggerTimeOffset && SamplingRange.Max >= SequenceBase->GetPlayLength() - NotifyEvent.TriggerTimeOffset) { SamplingRange = FFloatInterval(0.f, 0.f); } return SamplingRange; };
1312                 Объявляет — FPoseSearchDatabaseAnimationAsset DatabaseAnimationAsset;
1313                 Записывает в DatabaseAnimationAsset.AnimAsset значение SequenceBase
1314                 Записывает в DatabaseAnimationAsset.SamplingRange значение GetSamplingRange(NotifyEvent, SequenceBase)
1315                 Записывает в DatabaseAnimationAsset.BranchInId значение PoseSearchBranchIn->GetBranchInId()
1316                 Вызывает TempDatabaseAnimationAssets.Add(DatabaseAnimationAsset)
1325 Объявляет — bool bModified = false;
1326 Цикл — for (int32 AnimationAssetIndex = GetNumAnimationAssets() - 1; AnimationAssetIndex >= 0; --AnimationAssetIndex)
1328   Объявляет — FPoseSearchDatabaseAnimationAsset& DatabaseAnimationAsset = NewDatabaseAnimationAssets[AnimationAssetIndex];
1330   Объявляет — int32 FoundIndex = -1;
1331   Цикл — for(int i=0; i < TempDatabaseAnimationAssets.Num(); i++)
1333     Объявляет — const FPoseSearchDatabaseAnimationAssetBase& NewDatabaseAnimationAsset = TempDatabaseAnimationAssets[i];
1334     Если (DatabaseAnimationAsset.UpdateFrom(NewDatabaseAnimationAsset))
1336       Записывает в FoundIndex значение i
1337       Выходит из ближайшего цикла или switch — break;
1342   Если (FoundIndex >= 0)
1344     Вызывает TempDatabaseAnimationAssets.RemoveAt(FoundIndex)
1346   Иначе
1348     Вызывает NewDatabaseAnimationAssets.RemoveAt(AnimationAssetIndex)
1353 Перебор — for (const FPoseSearchDatabaseAnimationAsset& TempDatabaseAnimationAsset : TempDatabaseAnimationAssets)
1355   Вызывает NewDatabaseAnimationAssets.Add(TempDatabaseAnimationAsset)
1358 Если (DatabaseAnimationAssets != NewDatabaseAnimationAssets)
1360   Вызывает Modify()
1362   Записывает в DatabaseAnimationAssets значение NewDatabaseAnimationAssets
1364   Вызывает PostEditChange()
1366   Вызывает NotifySynchronizeWithExternalDependencies()
```

<a id="sym-85940"></a>

## UPoseSearchDatabase::SynchronizeWithExternalDependencies::__anonb43496310402

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 1303 · function

```
FFloatInterval UPoseSearchDatabase::SynchronizeWithExternalDependencies::__anonb43496310402(const FAnimNotifyEvent& NotifyEvent, const UAnimSequenceBase* SequenceBase)
```

Лямбда AST · строки 1303–1310

```
1302 Захват лямбды — []
1304 Объявляет — FFloatInterval SamplingRange(NotifyEvent.GetTime(), NotifyEvent.GetTime() + NotifyEvent.GetDuration());
1305 Если (SamplingRange.Min <= NotifyEvent.TriggerTimeOffset && SamplingRange.Max >= SequenceBase->GetPlayLength() - NotifyEvent.TriggerTimeOffset)
1307   Записывает в SamplingRange значение FFloatInterval(0.f, 0.f)
1309 Возвращает SamplingRange
```

<a id="sym-85941"></a>

## UPoseSearchDatabase::BeginCacheForCookedPlatformData

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 1370 · function

```
void UPoseSearchDatabase::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

AST · строки 1370–1375

```
1372 Объявляет — using namespace UE::PoseSearch;
1373 Вызывает Super::BeginCacheForCookedPlatformData(TargetPlatform)
1374 Вызывает FAsyncPoseSearchDatabasesManagement::RequestAsyncBuildIndex(this, ERequestAsyncBuildFlag::NewRequest)
```

<a id="sym-85942"></a>

## UPoseSearchDatabase::IsCachedCookedPlatformDataLoaded

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 1377 · function

```
bool UPoseSearchDatabase::IsCachedCookedPlatformDataLoaded(const ITargetPlatform * TargetPlatform)
```

AST · строки 1377–1382

```
1379 Объявляет — using namespace UE::PoseSearch;
1380 Вызывает ensure(IsInGameThread())
1381 Возвращает EAsyncBuildIndexResult::InProgress != FAsyncPoseSearchDatabasesManagement::RequestAsyncBuildIndex(this, ERequestAsyncBuildFlag::ContinueRequest)
```

<a id="sym-85943"></a>

## UPoseSearchDatabase::TestSynchronizeWithExternalDependencies

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 1386 · function

```
void UPoseSearchDatabase::TestSynchronizeWithExternalDependencies()
```

AST · строки 1386–1397

```
1388 Объявляет — TArray<FPoseSearchDatabaseAnimationAsset> DatabaseAnimationAssetsCopy = DatabaseAnimationAssets;
1390 Вызывает SynchronizeWithExternalDependencies()
1392 Если (DatabaseAnimationAssetsCopy != DatabaseAnimationAssets)
1394   Вызывает UE_LOGF(LogPoseSearch, Error, "TestSynchronizeWithExternalDependencies failed")
1395   Записывает в DatabaseAnimationAssets значение DatabaseAnimationAssetsCopy
```

<a id="sym-85944"></a>

## UPoseSearchDatabase::PreSaveRoot

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 1400 · function

```
void UPoseSearchDatabase::PreSaveRoot(FObjectPreSaveRootContext ObjectSaveContext)
```

AST · строки 1400–1409

```
1402 Ветка препроцессора — #if WITH_EDITOR
1403   Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("PoseSearchDatabaseSynchronizeWithExternalDependencies", "Pose Search Database Synchronize With External Dependencies"));
1405   Вызывает SynchronizeWithExternalDependencies()
1408 Вызывает Super::PreSaveRoot(ObjectSaveContext)
```

<a id="sym-85945"></a>

## UPoseSearchDatabase::Serialize

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 1411 · function

```
void UPoseSearchDatabase::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 1411–1452

```
1413 Вызывает Ar.UsingCustomVersion(FPoseSearchCustomVersion::GUID)
1415 Объявляет — const bool bSavingCooked = Ar.IsSaving() && Ar.IsCooking();
1416 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1418   Если (bSavingCooked)
1420     Объявляет — TArray<TObjectPtr<UObject>> SavedAnimAssets;
1421     Вызывает SavedAnimAssets.Reserve(DatabaseAnimationAssets.Num())
1422     Перебор — for (FPoseSearchDatabaseAnimationAsset& AnimationAsset : DatabaseAnimationAssets)
1424       Вызывает SavedAnimAssets.Add(AnimationAsset.AnimAsset)
1425       Если (!AnimationAsset.bEnabled)
1427         Записывает в AnimationAsset.AnimAsset значение nullptr
1431     Вызывает Super::Serialize(Ar)
1433     Цикл — for (int32 i = 0; i < DatabaseAnimationAssets.Num(); ++i)
1435       Записывает в DatabaseAnimationAssets[i].AnimAsset значение SavedAnimAssets[i]
1438   Фрагмент с неоднозначным синтаксисом — else
1441 Вызывает Super::Serialize(Ar)
1444 Если (!IsTemplate())
1446   Объявляет — const bool bLoadingCooked = Ar.IsLoadingFromCookedPackage();
1447   Если (bSavingCooked || bLoadingCooked)
1449     Операция — Ar << SearchIndexPrivate
```

<a id="sym-85946"></a>

## UPoseSearchDatabase::GetRealAssetTime

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 1454 · function

```
float UPoseSearchDatabase::GetRealAssetTime(int32 PoseIdx) const
```

AST · строки 1454–1462

```
1456 Если (ensure(Schema))
1458   Объявляет — const UE::PoseSearch::FSearchIndexAsset& Asset = GetSearchIndex().GetAssetForPose(PoseIdx);
1459   Возвращает Asset.GetTimeFromPoseIndex(PoseIdx, Schema->SampleRate)
1461 Возвращает 0.f
```

<a id="sym-85947"></a>

## UPoseSearchDatabase::GetNormalizedAssetTime

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 1464 · function

```
float UPoseSearchDatabase::GetNormalizedAssetTime(int32 PoseIdx) const
```

AST · строки 1464–1478

```
1466 Если (ensure(Schema))
1468   Объявляет — const UE::PoseSearch::FSearchIndexAsset& Asset = GetSearchIndex().GetAssetForPose(PoseIdx);
1469   Объявляет — const float ToRealTimeFactor = Asset.GetToRealTimeFactor();
1470   Если (ensure(ToRealTimeFactor > UE_KINDA_SMALL_NUMBER))
1472     Объявляет — const float RealAssetTime = Asset.GetTimeFromPoseIndex(PoseIdx, Schema->SampleRate);
1473     Объявляет — const float NormalizedAssetTime = RealAssetTime / ToRealTimeFactor;
1474     Возвращает NormalizedAssetTime
1477 Возвращает 0.f
```

<a id="sym-85948"></a>

## UPoseSearchDatabase::Search

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 1480 · function

```
void UPoseSearchDatabase::Search(UE::PoseSearch::FSearchContext & SearchContext,UE::PoseSearch::FSearchResults & SearchResults) const
```

AST · строки 1480–1544

```
1482 Объявляет — using namespace UE::PoseSearch;
1484 Ветка препроцессора — #if WITH_EDITOR
1485   Если (EAsyncBuildIndexResult::Success != FAsyncPoseSearchDatabasesManagement::RequestAsyncBuildIndex(this, ERequestAsyncBuildFlag::ContinueRequest))
1487     Вызывает SearchContext.SetAsyncBuildIndexInProgress()
1488     Завершает вызов без значения
1490   Ветка препроцессора — #else
1491     Если (SearchIndexPrivate.IsEmpty())
1493       Завершает вызов без значения
1497 Если (SearchContext.GetEventToSearch().IsValid())
1499   Вызывает SearchEvent(SearchContext, SearchResults)
1501 Иначе
1503   Выбор ветви — switch (PoseSearchMode)
1505     Ветка EPoseSearchMode::BruteForce
1506       Вызывает SearchBruteForce(SearchContext, SearchResults)
1507       Выходит из ближайшего цикла или switch — break;
1508     Ветка EPoseSearchMode::VPTree
1509       Вызывает SearchVPTree(SearchContext, SearchResults)
1510       Выходит из ближайшего цикла или switch — break;
1511     Ветка EPoseSearchMode::PCAKDTree
1512       Вызывает SearchPCAKDTree(SearchContext, SearchResults)
1513       Выходит из ближайшего цикла или switch — break;
1514     Ветка EPoseSearchMode::EventOnly
1515       Выходит из ближайшего цикла или switch — break;
1518   Ветка препроцессора — #if WITH_EDITOR && ENABLE_ANIM_DEBUG && UE_POSE_SEARCH_TRACE_ENABLED
1519     Если (GVarMotionMatchCompareAgainstBruteForce)
1521       Объявляет — FPoseSearchCost BruteForcePoseCost;
1522       Если (PoseSearchMode == EPoseSearchMode::VPTree || PoseSearchMode == EPoseSearchMode::PCAKDTree)
1524         Объявляет — FSearchResults_Single BruteForceSearchResults;
1525         Вызывает SearchBruteForce(SearchContext, BruteForceSearchResults)
1526         Записывает в BruteForcePoseCost значение BruteForceSearchResults.GetBestResult().PoseCost
1528       Иначе
1530         Записывает в BruteForcePoseCost значение SearchResults.GetBestResult().PoseCost
1533       Вызывает SearchResults.IterateOverSearchResults([&BruteForcePoseCost](FSearchResult& SearchResult) { if (BruteForcePoseCost < SearchResult.BruteForcePoseCost) { SearchResult.BruteForcePoseCost = BruteForcePoseCost; } return false; })
```

<a id="sym-85949"></a>

## UPoseSearchDatabase::Search::__anonb43496310502

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 1534 · function

```
UPoseSearchDatabase::Search::__anonb43496310502(FSearchResult& SearchResult)
```

Лямбда AST · строки 1534–1540

```
1533 Захват лямбды — [&BruteForcePoseCost]
1535 Если (BruteForcePoseCost < SearchResult.BruteForcePoseCost)
1537   Записывает в SearchResult.BruteForcePoseCost значение BruteForcePoseCost
1539 Возвращает false
```

<a id="sym-85950"></a>

## UPoseSearchDatabase::PopulateNonSelectableIdx

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 1546 · function

```
void UPoseSearchDatabase::PopulateNonSelectableIdx(FNonSelectableIdx & NonSelectableIdx,UE::PoseSearch::FSearchContext & SearchContext,float ContinuingPoseCostAddend,float ContinuingInteractionCostAddend,float ContinuingContextInteractionCostAddend,TConstArrayView<float> DynamicWeightsSqrt) const
```

AST · строки 1546–1649

```
1552 Объявляет — using namespace UE::PoseSearch;
1554 Объявляет — const FSearchIndex& SearchIndex = GetSearchIndex();
1556 Вызывает NonSelectableIdx.Reset()
1557 Если (SearchContext.IsContinuingPoseDatabase(this))
1559   Если (const FSearchIndexAsset* CurrentIndexAsset = SearchContext.GetContinuingPoseSearchResult().GetSearchIndexAsset(true))
1561     Если (CurrentIndexAsset->IsDisableReselection())
1564       Объявляет — const FPoseSearchDatabaseAnimationAssetBase* DatabaseAnimationAssetBase = GetDatabaseAnimationAsset(CurrentIndexAsset->GetSourceAssetIdx());
1565       Если (ensure(DatabaseAnimationAssetBase))
1567         Перебор — for (int32 AssetIndex : GetAssetIndexesForSourceAsset(DatabaseAnimationAssetBase->GetAnimationAsset()))
1569           Объявляет — const FSearchIndexAsset& SearchIndexAsset = SearchIndex.Assets[AssetIndex];
1570           Объявляет — const int32 FirstPoseIdx = SearchIndexAsset.GetFirstPoseIdx();
1571           Объявляет — const int32 LastPoseIdx = FirstPoseIdx + SearchIndexAsset.GetNumPoses();
1572           Цикл — for (int32 PoseIdx = FirstPoseIdx; PoseIdx < LastPoseIdx; ++PoseIdx)
1575             Вызывает NonSelectableIdx.Add(PoseIdx)
1577             Ветка препроцессора — #if UE_POSE_SEARCH_TRACE_ENABLED
1578               Вызывает SearchContext.Track(this, PoseIdx, EPoseCandidateFlags::DiscardedBy_AssetReselection, DynamicWeightsSqrt, ContinuingPoseCostAddend, ContinuingInteractionCostAddend, ContinuingContextInteractionCostAddend)
1584     Иначе
1584       Если (!FMath::IsNearlyEqual(SearchContext.GetPoseJumpThresholdTime().Min, SearchContext.GetPoseJumpThresholdTime().Max))
1586         Объявляет — const int32 ContinuingPoseIdx = SearchContext.GetContinuingPoseSearchResult().PoseIdx;
1587         Если (ensure(ContinuingPoseIdx != INDEX_NONE))
1589           Объявляет — const int32 UnboundMinPoseIdx = ContinuingPoseIdx + FMath::FloorToInt(SearchContext.GetPoseJumpThresholdTime().Min * Schema->SampleRate);
1590           Объявляет — const int32 UnboundMaxPoseIdx = ContinuingPoseIdx + FMath::CeilToInt(SearchContext.GetPoseJumpThresholdTime().Max * Schema->SampleRate);
1591           Объявляет — const int32 CurrentIndexAssetFirstPoseIdx = CurrentIndexAsset->GetFirstPoseIdx();
1592           Объявляет — const int32 CurrentIndexAssetNumPoses = CurrentIndexAsset->GetNumPoses();
1593           Объявляет — const bool bIsLooping = CurrentIndexAsset->IsLooping();
1595           Если (bIsLooping)
1597             Цикл — for (int32 UnboundPoseIdx = UnboundMinPoseIdx; UnboundPoseIdx < UnboundMaxPoseIdx; ++UnboundPoseIdx)
1599               Объявляет — const int32 Modulo = (UnboundPoseIdx - CurrentIndexAssetFirstPoseIdx) % CurrentIndexAssetNumPoses;
1600               Объявляет — const int32 CurrentIndexAssetFirstPoseIdxPlusModulo = CurrentIndexAssetFirstPoseIdx + Modulo;
1601               Объявляет — const int32 PoseIdx = Modulo >= 0 ? CurrentIndexAssetFirstPoseIdxPlusModulo : CurrentIndexAssetFirstPoseIdxPlusModulo + CurrentIndexAssetNumPoses;
1603               Вызывает NonSelectableIdx.AddUnique(PoseIdx)
1605               Ветка препроцессора — #if UE_POSE_SEARCH_TRACE_ENABLED
1606                 Вызывает SearchContext.Track(this, PoseIdx, EPoseCandidateFlags::DiscardedBy_PoseJumpThresholdTime, DynamicWeightsSqrt, ContinuingPoseCostAddend, ContinuingInteractionCostAddend, ContinuingContextInteractionCostAddend)
1610           Иначе
1612             Объявляет — const int32 MinPoseIdx = FMath::Max(CurrentIndexAssetFirstPoseIdx, UnboundMinPoseIdx);
1613             Объявляет — const int32 MaxPoseIdx = FMath::Min(CurrentIndexAssetFirstPoseIdx + CurrentIndexAssetNumPoses, UnboundMaxPoseIdx);
1615             Цикл — for (int32 PoseIdx = MinPoseIdx; PoseIdx < MaxPoseIdx; ++PoseIdx)
1617               Вызывает NonSelectableIdx.AddUnique(PoseIdx)
1618               Ветка препроцессора — #if UE_POSE_SEARCH_TRACE_ENABLED
1619                 Вызывает SearchContext.Track(this, PoseIdx, EPoseCandidateFlags::DiscardedBy_PoseJumpThresholdTime, DynamicWeightsSqrt, ContinuingPoseCostAddend, ContinuingInteractionCostAddend, ContinuingContextInteractionCostAddend)
1628 Перебор — for (const IPoseHistory* PoseHistory : SearchContext.GetPoseHistories())
1630   Если (const FPoseIndicesHistory* PoseIndicesHistory = PoseHistory->GetPoseIndicesHistory())
1632     Объявляет — const FObjectKey DatabaseKey(this);
1633     Цикл — for (auto It = PoseIndicesHistory->IndexToTime.CreateConstIterator(); It; ++It)
1635       Объявляет — const FHistoricalPoseIndex& HistoricalPoseIndex = It.Key();
1636       Если (HistoricalPoseIndex.DatabaseKey == DatabaseKey)
1638         Вызывает NonSelectableIdx.AddUnique(HistoricalPoseIndex.PoseIndex)
1640         Ветка препроцессора — #if UE_POSE_SEARCH_TRACE_ENABLED
1641           Вызывает SearchContext.Track(this, HistoricalPoseIndex.PoseIndex, EPoseCandidateFlags::DiscardedBy_PoseReselectHistory, DynamicWeightsSqrt, ContinuingPoseCostAddend, ContinuingInteractionCostAddend, ContinuingContextInteractionCostAddend)
1648 Вызывает NonSelectableIdx.Sort()
```

<a id="sym-85951"></a>

## UPoseSearchDatabase::PopulateSelectableAssetIdx

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 1651 · function

```
void UPoseSearchDatabase::PopulateSelectableAssetIdx(FSelectableAssetIdx & SelectableAssetIdx,TConstArrayView<const UObject * > AssetsToConsider) const
```

AST · строки 1651–1675

```
1653 Вызывает SelectableAssetIdx.Reset()
1654 Если (!AssetsToConsider.IsEmpty())
1656   Перебор — for (const UObject* AssetToConsider : AssetsToConsider)
1658     Вызывает SelectableAssetIdx.Append(GetAssetIndexesForSourceAsset(AssetToConsider))
1661   Если (!SelectableAssetIdx.IsEmpty())
1663     Если (SelectableAssetIdx.Num() != GetSearchIndex().Assets.Num())
1665       Вызывает SelectableAssetIdx.Sort()
1667     Иначе
1671       Вызывает SelectableAssetIdx.Reset()
```

<a id="sym-85952"></a>

## UPoseSearchDatabase::PopulateSelectableAssetIdx

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 1677 · function

```
void UPoseSearchDatabase::PopulateSelectableAssetIdx(FSelectableAssetIdx & SelectableAssetIdx,const UE::PoseSearch::FStackAssetSet * AssetsToConsider) const
```

AST · строки 1677–1701

```
1679 Вызывает SelectableAssetIdx.Reset()
1680 Если (ensure(AssetsToConsider) && !AssetsToConsider->IsEmpty())
1682   Перебор — for (const UObject* AssetToConsider : *AssetsToConsider)
1684     Вызывает SelectableAssetIdx.Append(GetAssetIndexesForSourceAsset(AssetToConsider))
1687   Если (!SelectableAssetIdx.IsEmpty())
1689     Если (SelectableAssetIdx.Num() != GetSearchIndex().Assets.Num())
1691       Вызывает SelectableAssetIdx.Sort()
1693     Иначе
1697       Вызывает SelectableAssetIdx.Reset()
```

<a id="sym-85953"></a>

## UPoseSearchDatabase::PopulateSelectableAssetIdx

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 1703 · function

```
void UPoseSearchDatabase::PopulateSelectableAssetIdx(FSelectableAssetIdx & SelectableAssetIdx,const UE::PoseSearch::FStackDatabaseToAssetIndexes * AssetIndexesToConsiderPerDatabase) const
```

AST · строки 1703–1736

```
1705 Объявляет — using namespace UE::PoseSearch;
1707 Вызывает SelectableAssetIdx.Reset()
1708 Если (ensure(AssetIndexesToConsiderPerDatabase))
1710   Если (const FStackAssetIndexes* AssetIndexesToConsider = AssetIndexesToConsiderPerDatabase->Find(this))
1712     Объявляет — const int32 NumAnimationAssets = GetNumAnimationAssets();
1713     Вызывает ensure(AssetIndexesToConsider->Num() <= NumAnimationAssets)
1716     Если (AssetIndexesToConsider->Num() != NumAnimationAssets)
1718       Перебор — for (int32 AssetIndexToConsider : *AssetIndexesToConsider)
1720         Если (const TArray<int32>* IndexesForSourceAsset = CachedAssetMap.Find(GetAnimationAsset(AssetIndexToConsider)))
1723           Перебор — for (int32 IndexForSourceAsset : *IndexesForSourceAsset)
1725             Если (SearchIndexPrivate.Assets[IndexForSourceAsset].GetSourceAssetIdx() == AssetIndexToConsider)
1727               Вызывает SelectableAssetIdx.Add(IndexForSourceAsset)
1732       Вызывает SelectableAssetIdx.Sort()
```

<a id="sym-85954"></a>

## UPoseSearchDatabase::Search

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 1738 · function

```
UE::PoseSearch::FSearchResult UPoseSearchDatabase::Search(UE::PoseSearch::FSearchContext & SearchContext) const
```

AST · строки 1738–1744

```
1740 Объявляет — using namespace UE::PoseSearch;
1741 Объявляет — FSearchResults_Single SearchResults;
1742 Вызывает Search(SearchContext, SearchResults)
1743 Возвращает SearchResults.GetBestResult()
```

<a id="sym-85955"></a>

## UPoseSearchDatabase::SearchContinuingPose

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 1746 · function

```
UE::PoseSearch::FSearchResult UPoseSearchDatabase::SearchContinuingPose(UE::PoseSearch::FSearchContext & SearchContext) const
```

AST · строки 1746–1752

```
1748 Объявляет — using namespace UE::PoseSearch;
1749 Объявляет — FSearchResults_Single SearchResults;
1750 Вызывает SearchContinuingPose(SearchContext, SearchResults)
1751 Возвращает SearchResults.GetBestResult()
```

<a id="sym-85956"></a>

## UPoseSearchDatabase::ExtractCostAddends

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 1754 · function

```
void UPoseSearchDatabase::ExtractCostAddends(const UE::PoseSearch::FSearchContext & SearchContext,bool bIsContinuingPoseSearch,float & ContinuingPoseCostAddend,float & ContinuingInteractionCostAddend,float & ContinuingContextInteractionCostAddend) const
```

AST · строки 1754–1872

```
1756 Объявляет — using namespace UE::PoseSearch;
1758 Записывает в ContinuingPoseCostAddend значение 0.f
1759 Записывает в ContinuingInteractionCostAddend значение 0.f
1760 Записывает в ContinuingContextInteractionCostAddend значение 0.f
1762 Объявляет — bool bSearchForContinuingPoseCostAddend = false;
1763 Объявляет — bool bSearchForContinuingInteractionCostAddend = false;
1764 Объявляет — bool bSearchForNotifyStateContinuingContextInteractionCostBiasFound = false;
1766 Если (bIsContinuingPoseSearch)
1768   Записывает в bSearchForContinuingPoseCostAddend значение true
1769   Записывает в ContinuingPoseCostAddend значение ContinuingPoseCostBias
1772 Если (SearchContext.IsContinuingInteraction())
1774   Записывает в ContinuingInteractionCostAddend значение ContinuingInteractionCostBias
1775   Записывает в bSearchForContinuingInteractionCostAddend значение true
1778 Если (SearchContext.IsContinuingContextInteraction())
1780   Записывает в bSearchForNotifyStateContinuingContextInteractionCostBiasFound значение true
1781   Записывает в ContinuingContextInteractionCostAddend значение ContinuingContextInteractionCostBias
1784 Если (!bSearchForContinuingPoseCostAddend && !bSearchForContinuingInteractionCostAddend && !bSearchForNotifyStateContinuingContextInteractionCostBiasFound)
1787   Завершает вызов без значения
1790 Объявляет — const int32 ContinuingPoseIdx = SearchContext.GetContinuingPoseSearchResult().PoseIdx;
1791 Если (ContinuingPoseIdx == INDEX_NONE)
1794   Завершает вызов без значения
1798 Объявляет — const FSearchIndex& SearchIndex = GetSearchIndex();
1799 Объявляет — const FSearchIndexAsset& SearchIndexAsset = SearchIndex.GetAssetForPose(ContinuingPoseIdx);
1800 Объявляет — const FPoseSearchDatabaseAnimationAssetBase* DatabaseAnimationAssetBase = GetDatabaseAnimationAsset(SearchIndexAsset.GetSourceAssetIdx());
1801 Если (!ensure(DatabaseAnimationAssetBase))
1803   Завершает вызов без значения
1806 Объявляет — const float SampleTime = GetRealAssetTime(ContinuingPoseIdx);
1807 Объявляет — FAnimNotifyContext PreAllocatedNotifyContext;
1808 Цикл — for (int32 RoleIndex = 0; RoleIndex < DatabaseAnimationAssetBase->GetNumRoles(); ++RoleIndex)
1810   Если (const UAnimationAsset* AnimationAsset = DatabaseAnimationAssetBase->GetAnimationAssetForRole(DatabaseAnimationAssetBase->GetRole(RoleIndex)))
1813     Объявляет — const FAnimationAssetSampler SequenceBaseSampler(AnimationAsset, FTransform::Identity, SearchIndexAsset.GetBlendParameters(), FAnimationAssetSampler::DefaultRootTransformSamplingRate, false, false);
1814     Вызывает SequenceBaseSampler.ExtractAnimNotifyStates(SampleTime, PreAllocatedNotifyContext, [&bSearchForContinuingPoseCostAddend, &bSearchForContinuingInteractionCostAddend, &bSearchForNotifyStateContinuingContextInteractionCostBiasFound, &ContinuingPoseCostAddend, &ContinuingInteractionCostAddend, &ContinuingContextInteractionCostAddend](const UAnimNotifyState* AnimNotifyState) { if (bSearchForContinuingPoseCostAddend) { if (const UAnimNotifyState_PoseSearchOverrideContinuingPoseCostBias* NotifyStateContinuingPoseCostBias = Cast<const UAnimNotifyState_PoseSearchOverrideContinuingPoseCostBias>(AnimNotifyState)) { ContinuingPoseCostAddend = NotifyStateContinuingPoseCostBias->CostAddend; bSearchForContinuingPoseCostAddend = false; if (!bSearchForContinuingInteractionCostAddend && !bSearchForNotifyStateContinuingContextInteractionCostBiasFound) { // we're done searching!
								return false;
							}
						}
					}

					if (bSearchForContinuingInteractionCostAddend)
					{
						if (const UAnimNotifyState_PoseSearchOverrideContinuingInteractionPoseCostBias* NotifyStateContinuingInteractionPoseCostBias = Cast<const UAnimNotifyState_PoseSearchOverrideContinuingInteractionPoseCostBias>(AnimNotifyState))
						{
							ContinuingInteractionCostAddend = NotifyStateContinuingInteractionPoseCostBias->CostAddend;
							bSearchForContinuingInteractionCostAddend = false;

							if (!bSearchForContinuingPoseCostAddend && !bSearchForNotifyStateContinuingContextInteractionCostBiasFound)
							{
								// we're done searching! return false; } } } if (bSearchForNotifyStateContinuingContextInteractionCostBiasFound) { if (const UAnimNotifyState_PoseSearchOverrideContinuingContextInteractionCostBias* NotifyStateContinuingContextInteractionCostBias = Cast<const UAnimNotifyState_PoseSearchOverrideContinuingContextInteractionCostBias>(AnimNotifyState)) { ContinuingContextInteractionCostAddend = NotifyStateContinuingContextInteractionCostBias->CostAddend; bSearchForNotifyStateContinuingContextInteractionCostBiasFound = false; if (!bSearchForContinuingPoseCostAddend && !bSearchForContinuingInteractionCostAddend) { // we're done searching! return false; } } } return true; })
1866   Если (!bSearchForContinuingPoseCostAddend && !bSearchForContinuingInteractionCostAddend && !bSearchForNotifyStateContinuingContextInteractionCostBiasFound)
1869     Завершает вызов без значения
```

<a id="sym-85957"></a>

## UPoseSearchDatabase::ExtractCostAddends::__anonb43496310602

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 1817 · function

```
UPoseSearchDatabase::ExtractCostAddends::__anonb43496310602(const UAnimNotifyState* AnimNotifyState)
```

Лямбда AST · строки 1817–1863

```
1815 Захват лямбды — [&bSearchForContinuingPoseCostAddend, &bSearchForContinuingInteractionCostAddend, &bSearchForNotifyStateContinuingContextInteractionCostBiasFound, &ContinuingPoseCostAddend, &ContinuingInteractionCostAddend, &ContinuingContextInteractionCostAddend]
1818 Если (bSearchForContinuingPoseCostAddend)
1820   Если (const UAnimNotifyState_PoseSearchOverrideContinuingPoseCostBias* NotifyStateContinuingPoseCostBias = Cast<const UAnimNotifyState_PoseSearchOverrideContinuingPoseCostBias>(AnimNotifyState))
1822     Записывает в ContinuingPoseCostAddend значение NotifyStateContinuingPoseCostBias->CostAddend
1823     Записывает в bSearchForContinuingPoseCostAddend значение false
1825     Если (!bSearchForContinuingInteractionCostAddend && !bSearchForNotifyStateContinuingContextInteractionCostBiasFound)
1828       Возвращает false
1833 Если (bSearchForContinuingInteractionCostAddend)
1835   Если (const UAnimNotifyState_PoseSearchOverrideContinuingInteractionPoseCostBias* NotifyStateContinuingInteractionPoseCostBias = Cast<const UAnimNotifyState_PoseSearchOverrideContinuingInteractionPoseCostBias>(AnimNotifyState))
1837     Записывает в ContinuingInteractionCostAddend значение NotifyStateContinuingInteractionPoseCostBias->CostAddend
1838     Записывает в bSearchForContinuingInteractionCostAddend значение false
1840     Если (!bSearchForContinuingPoseCostAddend && !bSearchForNotifyStateContinuingContextInteractionCostBiasFound)
1843       Возвращает false
1848 Если (bSearchForNotifyStateContinuingContextInteractionCostBiasFound)
1850   Если (const UAnimNotifyState_PoseSearchOverrideContinuingContextInteractionCostBias* NotifyStateContinuingContextInteractionCostBias = Cast<const UAnimNotifyState_PoseSearchOverrideContinuingContextInteractionCostBias>(AnimNotifyState))
1852     Записывает в ContinuingContextInteractionCostAddend значение NotifyStateContinuingContextInteractionCostBias->CostAddend
1853     Записывает в bSearchForNotifyStateContinuingContextInteractionCostBiasFound значение false
1855     Если (!bSearchForContinuingPoseCostAddend && !bSearchForContinuingInteractionCostAddend)
1858       Возвращает false
1862 Возвращает true
```

<a id="sym-85958"></a>

## UPoseSearchDatabase::SearchContinuingPose

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 1874 · function

```
void UPoseSearchDatabase::SearchContinuingPose(UE::PoseSearch::FSearchContext & SearchContext,UE::PoseSearch::FSearchResults & SearchResults) const
```

AST · строки 1874–1961

```
1876 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_PoseSearch_ContinuingPose)
1878 Объявляет — using namespace UE::PoseSearch;
1880 Вызывает ensure(SearchContext.GetContinuingPoseSearchResult().Database.Get() == this)
1882 Ветка препроцессора — #if WITH_EDITOR
1883   Если (EAsyncBuildIndexResult::Success != FAsyncPoseSearchDatabasesManagement::RequestAsyncBuildIndex(this, ERequestAsyncBuildFlag::ContinueRequest))
1885     Вызывает SearchContext.SetAsyncBuildIndexInProgress()
1886     Завершает вызов без значения
1890 Объявляет — float ContinuingPoseCostAddend = 0.f, ContinuingInteractionCostAddend = 0.f, ContinuingContextInteractionCostAddend = 0.f;
1891 Вызывает ExtractCostAddends(SearchContext, true, ContinuingPoseCostAddend, ContinuingInteractionCostAddend, ContinuingContextInteractionCostAddend)
1895 Объявляет — const FSearchIndex& SearchIndex = GetSearchIndex();
1896 Если (SearchResults.ShouldPerformSearch(SearchIndex.MinCostAddend + ContinuingPoseCostAddend + ContinuingInteractionCostAddend + ContinuingContextInteractionCostAddend))
1898   Объявляет — const int32 ContinuingPoseIdx = SearchContext.GetContinuingPoseSearchResult().PoseIdx;
1899   Если (ensure(ContinuingPoseIdx != INDEX_NONE))
1901     Объявляет — const int32 NumDimensions = Schema->SchemaCardinality;
1903     Объявляет — TArrayView<float> ReconstructedPoseValuesBuffer((float*)FMemory_Alloca(NumDimensions * sizeof(float)), NumDimensions);
1904     Вызывает ensure(IsAligned(ReconstructedPoseValuesBuffer.GetData(), alignof(VectorRegister4Float)))
1905     Объявляет — const TConstArrayView<float> PoseValues = SearchIndex.IsValuesEmpty() ? SearchIndex.GetReconstructedPoseValues(ContinuingPoseIdx, ReconstructedPoseValuesBuffer) : SearchIndex.GetPoseValues(ContinuingPoseIdx);
1908     Объявляет — TArrayView<float> DynamicWeightsSqrtBuffer((float*)FMemory_Alloca(NumDimensions * sizeof(float)), NumDimensions);
1909     Объявляет — const TConstArrayView<float> DynamicWeightsSqrt = CalculateDynamicWeightsSqrt(DynamicWeightsSqrtBuffer);
1911     Объявляет — FSearchResult Result;
1912     Записывает в Result.bIsContinuingPoseSearch значение true
1915     Если (NumDimensions % 4 == 0)
1917       Записывает в Result.PoseCost значение FPoseSearchCost(CompareFeatureVectors<true>(PoseValues, SearchContext.GetOrBuildQuery(Schema), DynamicWeightsSqrt), SearchIndex.PoseMetadata[ContinuingPoseIdx].GetCostAddend(), ContinuingPoseCostAddend, ContinuingInteractionCostAddend, ContinuingContextInteractionCostAddend)
1920     Иначе
1922       Записывает в Result.PoseCost значение FPoseSearchCost(CompareFeatureVectors<false>(PoseValues, SearchContext.GetOrBuildQuery(Schema), DynamicWeightsSqrt), SearchIndex.PoseMetadata[ContinuingPoseIdx].GetCostAddend(), ContinuingPoseCostAddend, ContinuingInteractionCostAddend, ContinuingContextInteractionCostAddend)
1925     Вызывает Result.SetAssetTime(SearchContext.GetContinuingPoseSearchResult().GetAssetTime())
1926     Записывает в Result.PoseIdx значение ContinuingPoseIdx
1927     Записывает в Result.Database значение this
1929     Ветка препроцессора — #if UE_POSE_SEARCH_TRACE_ENABLED
1930       Вызывает SearchContext.Track(this, ContinuingPoseIdx, EPoseCandidateFlags::Valid_ContinuingPose, Result.PoseCost)
1933     Вызывает ensure(Result.DebugValidate())
1934     Вызывает SearchResults.UpdateWith(Result)
1936     Ветка препроцессора — #if WITH_EDITOR && ENABLE_ANIM_DEBUG && UE_POSE_SEARCH_TRACE_ENABLED
1937       Если (GVarMotionMatchCompareAgainstBruteForce)
1939         Объявляет — const FPoseSearchCost& BruteForcePoseCost = Result.PoseCost;
1940         Вызывает SearchResults.IterateOverSearchResults([&BruteForcePoseCost](FSearchResult& SearchResult) { if (BruteForcePoseCost < SearchResult.BruteForcePoseCost) { SearchResult.BruteForcePoseCost = BruteForcePoseCost; } return false; })
1952 Иначе
1954   Ветка препроцессора — #if UE_POSE_SEARCH_TRACE_ENABLED
1956     Вызывает SearchContext.Track(this)
```

<a id="sym-85959"></a>

## UPoseSearchDatabase::SearchContinuingPose::__anonb43496310702

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 1941 · function

```
UPoseSearchDatabase::SearchContinuingPose::__anonb43496310702(FSearchResult& SearchResult)
```

Лямбда AST · строки 1941–1947

```
1940 Захват лямбды — [&BruteForcePoseCost]
1942 Если (BruteForcePoseCost < SearchResult.BruteForcePoseCost)
1944   Записывает в SearchResult.BruteForcePoseCost значение BruteForcePoseCost
1946 Возвращает false
```

<a id="sym-85960"></a>

## UPoseSearchDatabase::SearchPCAKDTree

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 1963 · function

```
void UPoseSearchDatabase::SearchPCAKDTree(UE::PoseSearch::FSearchContext & SearchContext,UE::PoseSearch::FSearchResults & SearchResults) const
```

AST с фрагментами · строки 1963–2323

```
1965 Вызывает SCOPE_CYCLE_COUNTER(STAT_PoseSearch_PCAKNN)
1967 Объявляет — using namespace UE::PoseSearch;
1969 Объявляет — float ContinuingPoseCostAddend = 0.f, ContinuingInteractionCostAddend = 0.f, ContinuingContextInteractionCostAddend = 0.f;
1970 Вызывает ExtractCostAddends(SearchContext, false, ContinuingPoseCostAddend, ContinuingInteractionCostAddend, ContinuingContextInteractionCostAddend)
1974 Объявляет — const FSearchIndex& SearchIndex = GetSearchIndex();
1975 Объявляет — const int32 NumDimensions = Schema->SchemaCardinality;
1976 Если (SearchResults.ShouldPerformSearch(SearchIndex.MinCostAddend + ContinuingPoseCostAddend + ContinuingInteractionCostAddend + ContinuingContextInteractionCostAddend))
1978   Объявляет — const uint32 ClampedNumberOfPrincipalComponents = SearchIndex.GetNumberOfPrincipalComponents();
1979   Объявляет — const uint32 ClampedKDTreeQueryNumNeighbors = FMath::Clamp<uint32>(KDTreeQueryNumNeighbors, 1, SearchIndex.GetNumPoses());
1980   Объявляет — const bool bArePCAValuesPruned = SearchIndex.PCAValuesVectorToPoseIndexes.Num() > 0;
1983   Объявляет — TArrayView<float> DynamicWeightsSqrtBuffer((float*)FMemory_Alloca(NumDimensions * sizeof(float)), NumDimensions);
1984   Объявляет — const TConstArrayView<float> DynamicWeightsSqrt = CalculateDynamicWeightsSqrt(DynamicWeightsSqrtBuffer);
1986   Объявляет — TConstArrayView<float> QueryValues = SearchContext.GetOrBuildQuery(Schema);
1987   Вызывает ensure(QueryValues.Num() == NumDimensions)
1989   Объявляет — FSelectableAssetIdx SelectableAssetIdx;
1990   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (!SearchContext.GetInternalDeprecatedAssetsToConsider().IsEmpty())
1993   Вызывает PopulateSelectableAssetIdx(SelectableAssetIdx, SearchContext.GetInternalDeprecatedAssetsToConsider())
1995   Вложенное определение — else if (SearchContext.GetAssetsToConsiderSet())
2000   Объявляет — else if (SearchContext.GetAssetIndexesToConsiderPerDatabase())
2002   Вызывает PopulateSelectableAssetIdx(SelectableAssetIdx, SearchContext.GetAssetIndexesToConsiderPerDatabase())
2005   Объявляет — FNonSelectableIdx NonSelectableIdx;
2006   Вызывает PopulateNonSelectableIdx(NonSelectableIdx, SearchContext #if UE_POSE_SEARCH_TRACE_ENABLED , ContinuingPoseCostAddend, ContinuingInteractionCostAddend, ContinuingContextInteractionCostAddend, DynamicWeightsSqrt #endif // UE_POSE_SEARCH_TRACE_ENABLED )
2012   Объявляет — bool bRunNonSelectableIdxPostKDTree = bArePCAValuesPruned;
2013   Ветка препроцессора — #if WITH_EDITOR && ENABLE_ANIM_DEBUG
2014     Обновляет bRunNonSelectableIdxPostKDTree операцией |= с GVarMotionMatchValidateKNNSearch
2018   Объявляет — TConstArrayView<float> PCAQueryValues = SearchContext.GetOrBuildPCAQuery(this);
2019   Вызывает ensure(PCAQueryValues.Num() == ClampedNumberOfPrincipalComponents)
2021   Объявляет — int32 NumResults = 0;
2023   Объявляет — TArrayView<FKDTree::FKNNMaxHeapResultSet::FResult> Results((FKDTree::FKNNMaxHeapResultSet::FResult*)FMemory_Alloca(ClampedKDTreeQueryNumNeighbors * sizeof(FKDTree::FKNNMaxHeapResultSet::FResult)), ClampedKDTreeQueryNumNeighbors);
2025   Ветка препроцессора — #if WITH_EDITOR && ENABLE_ANIM_DEBUG
2026     Объявляет — const double StartTimeMaxHeap = GVarMotionMatchProfileMaxHeapKNNSearch ? FPlatformTime::Seconds() : 0;
2029   Если (bRunNonSelectableIdxPostKDTree || NonSelectableIdx.IsEmpty())
2031     Объявляет — FKDTree::FKNNMaxHeapResultSet ResultSet(Results);
2032     Записывает в NumResults значение SearchIndex.KDTree.FindNeighbors(ResultSet, PCAQueryValues)
2034   Иначе
2036     Объявляет — FKDTree::FFilteredKNNMaxHeapResultSet ResultSet(Results, NonSelectableIdx);
2037     Записывает в NumResults значение SearchIndex.KDTree.FindNeighbors(ResultSet, PCAQueryValues)
2040   Ветка препроцессора — #if WITH_EDITOR && ENABLE_ANIM_DEBUG
2042     Объявляет — TArrayView<int32> ResultIndexes((int32*)FMemory_Alloca((ClampedKDTreeQueryNumNeighbors + 1) * sizeof(int32)), ClampedKDTreeQueryNumNeighbors + 1);
2043     Объявляет — TArrayView<float> ResultDistanceSqr((float*)FMemory_Alloca((ClampedKDTreeQueryNumNeighbors + 1) * sizeof(float)), ClampedKDTreeQueryNumNeighbors + 1);
2045     Если (GVarMotionMatchProfileMaxHeapKNNSearch)
2048       Объявляет — const double EndTimeMaxHeap = FPlatformTime::Seconds();
2049       Объявляет — const double StartTimeRegular = EndTimeMaxHeap;
2051       Если (bRunNonSelectableIdxPostKDTree || NonSelectableIdx.IsEmpty())
2053         Объявляет — FKDTree::FKNNResultSet ResultSet(ClampedKDTreeQueryNumNeighbors, ResultIndexes, ResultDistanceSqr);
2054         Вызывает SearchIndex.KDTree.FindNeighbors(ResultSet, PCAQueryValues)
2056       Иначе
2058         Объявляет — FKDTree::FFilteredKNNResultSet ResultSet(ClampedKDTreeQueryNumNeighbors, ResultIndexes, ResultDistanceSqr, NonSelectableIdx);
2059         Вызывает SearchIndex.KDTree.FindNeighbors(ResultSet, PCAQueryValues)
2061       Объявляет — const double EndTimeRegular(FPlatformTime::Seconds());
2063       Объявляет — const double DeltaTimeRegular = EndTimeRegular - StartTimeRegular;
2064       Объявляет — const double DeltaTimeMaxHeap = EndTimeMaxHeap - StartTimeMaxHeap;
2065       Объявляет — const int32 Winner = DeltaTimeRegular == DeltaTimeMaxHeap ? 0 : DeltaTimeRegular < DeltaTimeMaxHeap ? -1 : 1;
2066       Вызывает UE_LOGF(LogPoseSearch, Log, "Profiling: Regular(%f), MaxHeap(%f), Winner(%d)", DeltaTimeRegular, DeltaTimeMaxHeap, Winner)
2073     Объявляет — TArrayView<int32> SortedResultsIndexes((int32*)FMemory_Alloca(NumResults * sizeof(int32)), NumResults);
2074     Цикл — for (int32 Index = 0; Index < NumResults; ++Index)
2076       Записывает в SortedResultsIndexes[Index] значение Index
2078     Вызывает SortedResultsIndexes.Sort([&Results](const int32 IndexA, const int32 IndexB) { return Results[IndexA].Distance < Results[IndexB].Distance; })
2080     Если (GVarMotionMatchProfileMaxHeapKNNSearch)
2082       Цикл — for (int32 ResultIndex = 0; ResultIndex < NumResults; ++ResultIndex)
2084         Объявляет — const int32 ExpectdIndex = ResultIndexes[ResultIndex];
2085         Объявляет — const int32 ActualIndex = Results[SortedResultsIndexes[ResultIndex]].Index;
2087         Если (ExpectdIndex != ActualIndex)
2089           Объявляет — const float ExpectdDistanceSqr = ResultDistanceSqr[ResultIndex];
2090           Объявляет — const float ActualDistanceSqr = Results[SortedResultsIndexes[ResultIndex]].Distance;
2091           Вызывает UE_LOGF(LogPoseSearch, Warning, "Inconsistent Result at index %d (%d-%d) (%f-%f)", ResultIndex, ExpectdIndex, ActualIndex, ExpectdDistanceSqr, ActualDistanceSqr)
2096     Если (GVarMotionMatchValidateKNNSearch)
2098       Объявляет — const int32 NumPCAValuesVectors = SearchIndex.GetNumPCAValuesVectors(ClampedNumberOfPrincipalComponents);
2100       Объявляет — TArray<TPair<int32, float>> PCAValueIndexCost;
2101       Вызывает PCAValueIndexCost.SetNumUninitialized(NumPCAValuesVectors)
2104       Цикл — for (int32 PCAValueIndex = 0; PCAValueIndex < NumPCAValuesVectors; ++PCAValueIndex)
2106         Записывает в PCAValueIndexCost[PCAValueIndex].Key значение PCAValueIndex
2107         Записывает в PCAValueIndexCost[PCAValueIndex].Value значение CompareFeatureVectors(SearchIndex.GetPCAPoseValues(PCAValueIndex), PCAQueryValues)
2110       Вызывает PCAValueIndexCost.Sort([](const TPair<int32, float>& A, const TPair<int32, float>& B) { return A.Value < B.Value; })
2115       Цикл — for (int32 ResultIndex = 0; ResultIndex < NumResults; ++ResultIndex)
2117         Если (PCAValueIndexCost[ResultIndex].Key != Results[ResultIndex].Index)
2119           Если (!FMath::IsNearlyEqual(PCAValueIndexCost[ResultIndex].Value, Results[ResultIndex].Distance, UE_KINDA_SMALL_NUMBER))
2121             Вызывает UE_LOGF(LogPoseSearch, Error, "UPoseSearchDatabase::SearchPCAKDTree - KDTree search order is inconsistent with exaustive search in PCA space")
2123           Иначе
2125             Вызывает UE_LOGF(LogPoseSearch, Log, "UPoseSearchDatabase::SearchPCAKDTree - found two points at the same distance from the query in different order between KDTree and exaustive search")
2128         Иначе
2128           Если (!FMath::IsNearlyEqual(PCAValueIndexCost[ResultIndex].Value, Results[ResultIndex].Distance, UE_KINDA_SMALL_NUMBER))
2130             Вызывает UE_LOGF(LogPoseSearch, Error, "UPoseSearchDatabase::SearchPCAKDTree - KDTree search cost is inconsistent with exaustive search in PCA space")
2138   Объявляет — const FSearchFilters SearchFilters(Schema, bRunNonSelectableIdxPostKDTree ? NonSelectableIdx : TConstArrayView<int32>(), SelectableAssetIdx, false, QueryValues, SearchContext);
2141   Если (bArePCAValuesPruned)
2143     Объявляет — const int32 MaxNumEvaluatePoseKernelCalls = KDTreeQueryNumNeighborsWithDuplicates > 0 ? KDTreeQueryNumNeighborsWithDuplicates : INT32_MAX;
2146     Если (SearchIndex.IsValuesEmpty())
2149       Объявляет — TArrayView<float> ReconstructedPoseValuesBuffer((float*)FMemory_Alloca(NumDimensions * sizeof(float)), NumDimensions);
2150       Вызывает ensure(IsAligned(ReconstructedPoseValuesBuffer.GetData(), alignof(VectorRegister4Float)))
2151       Если (NumDimensions % 4 == 0)
2153         Объявляет — int32 NumEvaluatePoseKernelCalls = 0;
2154         Цикл — for (int32 ResultIndex = 0; ResultIndex < NumResults; ++ResultIndex)
2156           Объявляет — const TConstArrayView<int32> PoseIndexes = SearchIndex.PCAValuesVectorToPoseIndexes[Results[ResultIndex].Index];
2157           Цикл — for (int32 Index = 0; Index < PoseIndexes.Num() && NumEvaluatePoseKernelCalls < MaxNumEvaluatePoseKernelCalls; ++Index, ++NumEvaluatePoseKernelCalls)
2159             Вызывает EvaluatePoseKernel<true, true>(SearchResults, SearchIndex, QueryValues, ReconstructedPoseValuesBuffer, PoseIndexes[Index], INDEX_NONE, SearchFilters, ContinuingPoseCostAddend, ContinuingInteractionCostAddend, ContinuingContextInteractionCostAddend, this, DynamicWeightsSqrt #if UE_POSE_SEARCH_TRACE_ENABLED , true #endif // UE_POSE_SEARCH_TRACE_ENABLED #if WITH_EDITOR && ENABLE_ANIM_DEBUG && UE_POSE_SEARCH_TRACE_ENABLED , SortedResultsIndexes[ResultIndex] #endif // WITH_EDITOR && ENABLE_ANIM_DEBUG && UE_POSE_SEARCH_TRACE_ENABLED )
2170       Иначе
2172         Объявляет — int32 NumEvaluatePoseKernelCalls = 0;
2173         Цикл — for (int32 ResultIndex = 0; ResultIndex < NumResults; ++ResultIndex)
2175           Объявляет — const TConstArrayView<int32> PoseIndexes = SearchIndex.PCAValuesVectorToPoseIndexes[Results[ResultIndex].Index];
2176           Цикл — for (int32 Index = 0; Index < PoseIndexes.Num() && NumEvaluatePoseKernelCalls < MaxNumEvaluatePoseKernelCalls; ++Index, ++NumEvaluatePoseKernelCalls)
2178             Вызывает EvaluatePoseKernel<true, false>(SearchResults, SearchIndex, QueryValues, ReconstructedPoseValuesBuffer, PoseIndexes[Index], INDEX_NONE, SearchFilters, ContinuingPoseCostAddend, ContinuingInteractionCostAddend, ContinuingContextInteractionCostAddend, this, DynamicWeightsSqrt #if UE_POSE_SEARCH_TRACE_ENABLED , true #endif // UE_POSE_SEARCH_TRACE_ENABLED #if WITH_EDITOR && ENABLE_ANIM_DEBUG && UE_POSE_SEARCH_TRACE_ENABLED , SortedResultsIndexes[ResultIndex] #endif // WITH_EDITOR && ENABLE_ANIM_DEBUG && UE_POSE_SEARCH_TRACE_ENABLED )
2190     Иначе
2193       Если (NumDimensions % 4 == 0)
2195         Объявляет — int32 NumEvaluatePoseKernelCalls = 0;
2196         Цикл — for (int32 ResultIndex = 0; ResultIndex < NumResults; ++ResultIndex)
2198           Объявляет — const TConstArrayView<int32> PoseIndexes = SearchIndex.PCAValuesVectorToPoseIndexes[Results[ResultIndex].Index];
2199           Цикл — for (int32 Index = 0; Index < PoseIndexes.Num() && NumEvaluatePoseKernelCalls < MaxNumEvaluatePoseKernelCalls; ++Index, ++NumEvaluatePoseKernelCalls)
2201             Вызывает EvaluatePoseKernel<false, true>(SearchResults, SearchIndex, QueryValues, TArrayView<float>(), PoseIndexes[Index], INDEX_NONE, SearchFilters, ContinuingPoseCostAddend, ContinuingInteractionCostAddend, ContinuingContextInteractionCostAddend, this, DynamicWeightsSqrt #if UE_POSE_SEARCH_TRACE_ENABLED , true #endif // UE_POSE_SEARCH_TRACE_ENABLED #if WITH_EDITOR && ENABLE_ANIM_DEBUG && UE_POSE_SEARCH_TRACE_ENABLED , SortedResultsIndexes[ResultIndex] #endif // WITH_EDITOR && ENABLE_ANIM_DEBUG && UE_POSE_SEARCH_TRACE_ENABLED )
2212       Иначе
2214         Объявляет — int32 NumEvaluatePoseKernelCalls = 0;
2215         Цикл — for (int32 ResultIndex = 0; ResultIndex < NumResults; ++ResultIndex)
2217           Объявляет — const TConstArrayView<int32> PoseIndexes = SearchIndex.PCAValuesVectorToPoseIndexes[Results[ResultIndex].Index];
2218           Цикл — for (int32 Index = 0; Index < PoseIndexes.Num() && NumEvaluatePoseKernelCalls < MaxNumEvaluatePoseKernelCalls; ++Index, ++NumEvaluatePoseKernelCalls)
2220             Вызывает EvaluatePoseKernel<false, false>(SearchResults, SearchIndex, QueryValues, TArrayView<float>(), PoseIndexes[Index], INDEX_NONE, SearchFilters, ContinuingPoseCostAddend, ContinuingInteractionCostAddend, ContinuingContextInteractionCostAddend, this, DynamicWeightsSqrt #if UE_POSE_SEARCH_TRACE_ENABLED , true #endif // UE_POSE_SEARCH_TRACE_ENABLED #if WITH_EDITOR && ENABLE_ANIM_DEBUG && UE_POSE_SEARCH_TRACE_ENABLED , SortedResultsIndexes[ResultIndex] #endif // WITH_EDITOR && ENABLE_ANIM_DEBUG && UE_POSE_SEARCH_TRACE_ENABLED )
2234   Иначе
2234     Если (SearchIndex.IsValuesEmpty())
2237       Объявляет — TArrayView<float> ReconstructedPoseValuesBuffer((float*)FMemory_Alloca(NumDimensions * sizeof(float)), NumDimensions);
2238       Вызывает ensure(IsAligned(ReconstructedPoseValuesBuffer.GetData(), alignof(VectorRegister4Float)))
2241       Если (NumDimensions % 4 == 0)
2243         Цикл — for (int32 ResultIndex = 0; ResultIndex < NumResults; ++ResultIndex)
2245           Вызывает EvaluatePoseKernel<true, true>(SearchResults, SearchIndex, QueryValues, ReconstructedPoseValuesBuffer, Results[ResultIndex].Index, INDEX_NONE, SearchFilters, ContinuingPoseCostAddend, ContinuingInteractionCostAddend, ContinuingContextInteractionCostAddend, this, DynamicWeightsSqrt #if UE_POSE_SEARCH_TRACE_ENABLED , true #endif // UE_POSE_SEARCH_TRACE_ENABLED #if WITH_EDITOR && ENABLE_ANIM_DEBUG && UE_POSE_SEARCH_TRACE_ENABLED , SortedResultsIndexes[ResultIndex] #endif // WITH_EDITOR && ENABLE_ANIM_DEBUG && UE_POSE_SEARCH_TRACE_ENABLED )
2255       Иначе
2257         Цикл — for (int32 ResultIndex = 0; ResultIndex < NumResults; ++ResultIndex)
2259           Вызывает EvaluatePoseKernel<true, false>(SearchResults, SearchIndex, QueryValues, ReconstructedPoseValuesBuffer, Results[ResultIndex].Index, INDEX_NONE, SearchFilters, ContinuingPoseCostAddend, ContinuingInteractionCostAddend, ContinuingContextInteractionCostAddend, this, DynamicWeightsSqrt #if UE_POSE_SEARCH_TRACE_ENABLED , true #endif // UE_POSE_SEARCH_TRACE_ENABLED #if WITH_EDITOR && ENABLE_ANIM_DEBUG && UE_POSE_SEARCH_TRACE_ENABLED , SortedResultsIndexes[ResultIndex] #endif // WITH_EDITOR && ENABLE_ANIM_DEBUG && UE_POSE_SEARCH_TRACE_ENABLED )
2270     Иначе
2273       Если (NumDimensions % 4 == 0)
2275         Цикл — for (int32 ResultIndex = 0; ResultIndex < NumResults; ++ResultIndex)
2277           Вызывает EvaluatePoseKernel<false, true>(SearchResults, SearchIndex, QueryValues, TArrayView<float>(), Results[ResultIndex].Index, INDEX_NONE, SearchFilters, ContinuingPoseCostAddend, ContinuingInteractionCostAddend, ContinuingContextInteractionCostAddend, this, DynamicWeightsSqrt #if UE_POSE_SEARCH_TRACE_ENABLED , true #endif // UE_POSE_SEARCH_TRACE_ENABLED #if WITH_EDITOR && ENABLE_ANIM_DEBUG && UE_POSE_SEARCH_TRACE_ENABLED , SortedResultsIndexes[ResultIndex] #endif // WITH_EDITOR && ENABLE_ANIM_DEBUG && UE_POSE_SEARCH_TRACE_ENABLED )
2288       Иначе
2290         Цикл — for (int32 ResultIndex = 0; ResultIndex < NumResults; ++ResultIndex)
2292           Вызывает EvaluatePoseKernel<false, false>(SearchResults, SearchIndex, QueryValues, TArrayView<float>(), Results[ResultIndex].Index, INDEX_NONE, SearchFilters, ContinuingPoseCostAddend, ContinuingInteractionCostAddend, ContinuingContextInteractionCostAddend, this, DynamicWeightsSqrt #if UE_POSE_SEARCH_TRACE_ENABLED , true #endif // UE_POSE_SEARCH_TRACE_ENABLED #if WITH_EDITOR && ENABLE_ANIM_DEBUG && UE_POSE_SEARCH_TRACE_ENABLED , SortedResultsIndexes[ResultIndex] #endif // WITH_EDITOR && ENABLE_ANIM_DEBUG && UE_POSE_SEARCH_TRACE_ENABLED )
2304 Иначе
2306   Ветка препроцессора — #if UE_POSE_SEARCH_TRACE_ENABLED
2308     Объявляет — TArrayView<float> DynamicWeightsSqrtBuffer((float*)FMemory_Alloca(NumDimensions * sizeof(float)), NumDimensions);
2309     Объявляет — const TConstArrayView<float> DynamicWeightsSqrt = CalculateDynamicWeightsSqrt(DynamicWeightsSqrtBuffer);
2312     Объявляет — FNonSelectableIdx NonSelectableIdx;
2313     Вызывает PopulateNonSelectableIdx(NonSelectableIdx, SearchContext, ContinuingPoseCostAddend, ContinuingInteractionCostAddend, ContinuingContextInteractionCostAddend, DynamicWeightsSqrt)
2317 Вызывает SearchResults.FinalizeResults()
2319 Ветка препроцессора — #if UE_POSE_SEARCH_TRACE_ENABLED
2321   Вызывает SearchContext.Track(this)
```

<a id="sym-85961"></a>

## UPoseSearchDatabase::SearchPCAKDTree::__anonb43496310802

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 2078 · function

```
UPoseSearchDatabase::SearchPCAKDTree::__anonb43496310802(const int32 IndexA, const int32 IndexB)
```

Лямбда AST · строки 2078–2078

```
2078 Захват лямбды — [&Results]
2078 Возвращает Results[IndexA].Distance < Results[IndexB].Distance
```

<a id="sym-85962"></a>

## UPoseSearchDatabase::SearchPCAKDTree::__anonb43496310902

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 2111 · function

```
UPoseSearchDatabase::SearchPCAKDTree::__anonb43496310902(const TPair<int32, float>& A, const TPair<int32, float>& B)
```

Лямбда AST · строки 2111–2113

```
2110 Захват лямбды — []
2112 Возвращает A.Value < B.Value
```

<a id="sym-85963"></a>

## UPoseSearchDatabase::SearchVPTree

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 2325 · function

```
void UPoseSearchDatabase::SearchVPTree(UE::PoseSearch::FSearchContext & SearchContext,UE::PoseSearch::FSearchResults & SearchResults) const
```

AST с фрагментами · строки 2325–2442

```
2327 Вызывает SCOPE_CYCLE_COUNTER(STAT_PoseSearch_VPTree)
2329 Объявляет — using namespace UE::PoseSearch;
2331 Объявляет — float ContinuingPoseCostAddend = 0.f, ContinuingInteractionCostAddend = 0.f, ContinuingContextInteractionCostAddend = 0.f;
2332 Вызывает ExtractCostAddends(SearchContext, false, ContinuingPoseCostAddend, ContinuingInteractionCostAddend, ContinuingContextInteractionCostAddend)
2336 Объявляет — const FSearchIndex& SearchIndex = GetSearchIndex();
2337 Если (SearchResults.ShouldPerformSearch(SearchIndex.MinCostAddend + ContinuingPoseCostAddend + ContinuingInteractionCostAddend + ContinuingContextInteractionCostAddend))
2340   Объявляет — const int32 NumDimensions = Schema->SchemaCardinality;
2341   Объявляет — TArrayView<float> DynamicWeightsSqrtBuffer((float*)FMemory_Alloca(NumDimensions * sizeof(float)), NumDimensions);
2342   Объявляет — const TConstArrayView<float> DynamicWeightsSqrt = CalculateDynamicWeightsSqrt(DynamicWeightsSqrtBuffer);
2344   Объявляет — TConstArrayView<float> QueryValues = SearchContext.GetOrBuildQuery(Schema);
2345   Вызывает ensure(QueryValues.Num() == NumDimensions)
2347   Объявляет — FSelectableAssetIdx SelectableAssetIdx;
2348   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (!SearchContext.GetInternalDeprecatedAssetsToConsider().IsEmpty())
2351   Вызывает PopulateSelectableAssetIdx(SelectableAssetIdx, SearchContext.GetInternalDeprecatedAssetsToConsider())
2353   Вложенное определение — else if (SearchContext.GetAssetsToConsiderSet())
2358   Объявляет — else if (SearchContext.GetAssetIndexesToConsiderPerDatabase())
2360   Вызывает PopulateSelectableAssetIdx(SelectableAssetIdx, SearchContext.GetAssetIndexesToConsiderPerDatabase())
2364   Объявляет — FNonSelectableIdx NonSelectableIdx;
2365   Вызывает PopulateNonSelectableIdx(NonSelectableIdx, SearchContext #if UE_POSE_SEARCH_TRACE_ENABLED , ContinuingPoseCostAddend, ContinuingInteractionCostAddend, ContinuingContextInteractionCostAddend, DynamicWeightsSqrt #endif // UE_POSE_SEARCH_TRACE_ENABLED )
2371   Объявляет — const FSearchFilters SearchFilters(Schema, NonSelectableIdx, SelectableAssetIdx, SearchIndex.bAnyBlockTransition, QueryValues, SearchContext);
2374   Объявляет — FVPTreeDataSource DataSource(SearchIndex);
2375   Объявляет — FVPTreeResultSet ResultSet(KDTreeQueryNumNeighbors);
2376   Вызывает SearchIndex.VPTree.FindNeighbors(QueryValues, ResultSet, DataSource)
2378   Объявляет — int32 NumEvaluatePoseKernelCalls = 0;
2379   Объявляет — const TConstArrayView<FIndexDistance> UnsortedResults = ResultSet.GetUnsortedResults();
2381   Объявляет — const bool bAreValuesPruned = SearchIndex.ValuesVectorToPoseIndexes.Num() > 0;
2382   Если (bAreValuesPruned)
2384     Объявляет — const int32 MaxNumEvaluatePoseKernelCalls = KDTreeQueryNumNeighborsWithDuplicates > 0 ? KDTreeQueryNumNeighborsWithDuplicates : INT32_MAX;
2385     Цикл — for (int32 ResultIndex = 0; ResultIndex < UnsortedResults.Num(); ++ResultIndex)
2387       Объявляет — const FIndexDistance& IndexDistance = UnsortedResults[ResultIndex];
2390       Объявляет — const TConstArrayView<int32> PoseIndexes = SearchIndex.ValuesVectorToPoseIndexes[IndexDistance.Index];
2391       Цикл — for (int32 Index = 0; Index < PoseIndexes.Num() && NumEvaluatePoseKernelCalls < MaxNumEvaluatePoseKernelCalls; ++Index, ++NumEvaluatePoseKernelCalls)
2393         Вызывает EvaluatePoseKernel<false, false>(SearchResults, SearchIndex, QueryValues, TArrayView<float>(), PoseIndexes[Index], INDEX_NONE, SearchFilters, ContinuingPoseCostAddend, ContinuingInteractionCostAddend, ContinuingContextInteractionCostAddend, this, DynamicWeightsSqrt #if UE_POSE_SEARCH_TRACE_ENABLED , true #endif // UE_POSE_SEARCH_TRACE_ENABLED #if WITH_EDITOR && ENABLE_ANIM_DEBUG && UE_POSE_SEARCH_TRACE_ENABLED , ResultIndex #endif // WITH_EDITOR && ENABLE_ANIM_DEBUG && UE_POSE_SEARCH_TRACE_ENABLED )
2404   Иначе
2406     Цикл — for (int32 ResultIndex = 0; ResultIndex < UnsortedResults.Num(); ++ResultIndex)
2408       Объявляет — const FIndexDistance& IndexDistance = UnsortedResults[ResultIndex];
2411       Вызывает EvaluatePoseKernel<false, false>(SearchResults, SearchIndex, QueryValues, TArrayView<float>(), IndexDistance.Index, INDEX_NONE, SearchFilters, ContinuingPoseCostAddend, ContinuingInteractionCostAddend, ContinuingContextInteractionCostAddend, this, DynamicWeightsSqrt #if UE_POSE_SEARCH_TRACE_ENABLED , true #endif // UE_POSE_SEARCH_TRACE_ENABLED #if WITH_EDITOR && ENABLE_ANIM_DEBUG && UE_POSE_SEARCH_TRACE_ENABLED , ResultIndex #endif // WITH_EDITOR && ENABLE_ANIM_DEBUG && UE_POSE_SEARCH_TRACE_ENABLED )
2422 Иначе
2424   Ветка препроцессора — #if UE_POSE_SEARCH_TRACE_ENABLED
2426     Объявляет — const int32 NumDimensions = Schema->SchemaCardinality;
2427     Объявляет — TArrayView<float> DynamicWeightsSqrtBuffer((float*)FMemory_Alloca(NumDimensions * sizeof(float)), NumDimensions);
2428     Объявляет — const TConstArrayView<float> DynamicWeightsSqrt = CalculateDynamicWeightsSqrt(DynamicWeightsSqrtBuffer);
2431     Объявляет — FNonSelectableIdx NonSelectableIdx;
2432     Вызывает PopulateNonSelectableIdx(NonSelectableIdx, SearchContext, ContinuingPoseCostAddend, ContinuingInteractionCostAddend, ContinuingContextInteractionCostAddend, DynamicWeightsSqrt)
2436 Вызывает SearchResults.FinalizeResults()
2438 Ветка препроцессора — #if UE_POSE_SEARCH_TRACE_ENABLED
2440   Вызывает SearchContext.Track(this)
```

<a id="sym-85964"></a>

## UPoseSearchDatabase::SearchBruteForce

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 2444 · function

```
void UPoseSearchDatabase::SearchBruteForce(UE::PoseSearch::FSearchContext & SearchContext,UE::PoseSearch::FSearchResults & SearchResults) const
```

AST с фрагментами · строки 2444–2639

```
2446 Вызывает SCOPE_CYCLE_COUNTER(STAT_PoseSearch_BruteForce)
2448 Объявляет — using namespace UE::PoseSearch;
2450 Объявляет — float ContinuingPoseCostAddend = 0.f, ContinuingInteractionCostAddend = 0.f, ContinuingContextInteractionCostAddend = 0.f;
2451 Вызывает ExtractCostAddends(SearchContext, false, ContinuingPoseCostAddend, ContinuingInteractionCostAddend, ContinuingContextInteractionCostAddend)
2453 Объявляет — const bool bTrackResults = PoseSearchMode == EPoseSearchMode::BruteForce;
2457 Объявляет — const FSearchIndex& SearchIndex = GetSearchIndex();
2458 Если (SearchResults.ShouldPerformSearch(SearchIndex.MinCostAddend + ContinuingPoseCostAddend + ContinuingInteractionCostAddend + ContinuingContextInteractionCostAddend))
2461   Объявляет — const int32 NumDimensions = Schema->SchemaCardinality;
2462   Объявляет — TArrayView<float> DynamicWeightsSqrtBuffer((float*)FMemory_Alloca(NumDimensions * sizeof(float)), NumDimensions);
2463   Объявляет — const TConstArrayView<float> DynamicWeightsSqrt = CalculateDynamicWeightsSqrt(DynamicWeightsSqrtBuffer);
2465   Объявляет — TConstArrayView<float> QueryValues = SearchContext.GetOrBuildQuery(Schema);
2467   Объявляет — FSelectableAssetIdx SelectableAssetIdx;
2468   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (!SearchContext.GetInternalDeprecatedAssetsToConsider().IsEmpty())
2471   Вызывает PopulateSelectableAssetIdx(SelectableAssetIdx, SearchContext.GetInternalDeprecatedAssetsToConsider())
2473   Вложенное определение — else if (SearchContext.GetAssetsToConsiderSet())
2478   Объявляет — else if (SearchContext.GetAssetIndexesToConsiderPerDatabase())
2480   Вызывает PopulateSelectableAssetIdx(SelectableAssetIdx, SearchContext.GetAssetIndexesToConsiderPerDatabase())
2483   Объявляет — FNonSelectableIdx NonSelectableIdx;
2484   Вызывает PopulateNonSelectableIdx(NonSelectableIdx, SearchContext #if UE_POSE_SEARCH_TRACE_ENABLED , ContinuingPoseCostAddend, ContinuingInteractionCostAddend, ContinuingContextInteractionCostAddend, DynamicWeightsSqrt #endif // UE_POSE_SEARCH_TRACE_ENABLED )
2490   Объявляет — const FSearchFilters SearchFilters(Schema, NonSelectableIdx, FSelectableAssetIdx(), SearchIndex.bAnyBlockTransition, QueryValues, SearchContext);
2492   Если (SelectableAssetIdx.IsEmpty())
2495     Если (SearchIndex.IsValuesEmpty())
2498       Объявляет — TArrayView<float> ReconstructedPoseValuesBuffer((float*)FMemory_Alloca(NumDimensions * sizeof(float)), NumDimensions);
2499       Вызывает ensure(IsAligned(ReconstructedPoseValuesBuffer.GetData(), alignof(VectorRegister4Float)))
2500       Цикл — for (int32 PoseIdx = 0; PoseIdx < SearchIndex.GetNumPoses(); ++PoseIdx)
2502         Вызывает EvaluatePoseKernel<true, false>(SearchResults, SearchIndex, QueryValues, ReconstructedPoseValuesBuffer, PoseIdx, INDEX_NONE, SearchFilters, ContinuingPoseCostAddend, ContinuingInteractionCostAddend, ContinuingContextInteractionCostAddend, this, DynamicWeightsSqrt #if UE_POSE_SEARCH_TRACE_ENABLED , bTrackResults #endif // UE_POSE_SEARCH_TRACE_ENABLED #if WITH_EDITOR && ENABLE_ANIM_DEBUG && UE_POSE_SEARCH_TRACE_ENABLED , PoseIdx #endif // WITH_EDITOR && ENABLE_ANIM_DEBUG && UE_POSE_SEARCH_TRACE_ENABLED )
2513     Иначе
2513       Если (NumDimensions % 4 == 0)
2515         Цикл — for (int32 PoseIdx = 0; PoseIdx < SearchIndex.GetNumPoses(); ++PoseIdx)
2517           Вызывает EvaluatePoseKernel<false, true>(SearchResults, SearchIndex, QueryValues, TArrayView<float>(), PoseIdx, INDEX_NONE, SearchFilters, ContinuingPoseCostAddend, ContinuingInteractionCostAddend, ContinuingContextInteractionCostAddend, this, DynamicWeightsSqrt #if UE_POSE_SEARCH_TRACE_ENABLED , bTrackResults #endif // UE_POSE_SEARCH_TRACE_ENABLED #if WITH_EDITOR && ENABLE_ANIM_DEBUG && UE_POSE_SEARCH_TRACE_ENABLED , PoseIdx #endif // WITH_EDITOR && ENABLE_ANIM_DEBUG && UE_POSE_SEARCH_TRACE_ENABLED )
2528       Иначе
2530         Цикл — for (int32 PoseIdx = 0; PoseIdx < SearchIndex.GetNumPoses(); ++PoseIdx)
2532           Вызывает EvaluatePoseKernel<false, false>(SearchResults, SearchIndex, QueryValues, TArrayView<float>(), PoseIdx, INDEX_NONE, SearchFilters, ContinuingPoseCostAddend, ContinuingInteractionCostAddend, ContinuingContextInteractionCostAddend, this, DynamicWeightsSqrt #if UE_POSE_SEARCH_TRACE_ENABLED , bTrackResults #endif // UE_POSE_SEARCH_TRACE_ENABLED #if WITH_EDITOR && ENABLE_ANIM_DEBUG && UE_POSE_SEARCH_TRACE_ENABLED , PoseIdx #endif // WITH_EDITOR && ENABLE_ANIM_DEBUG && UE_POSE_SEARCH_TRACE_ENABLED )
2543   Иначе
2545     Объявляет — int32 ResultIndex = -1;
2548     Если (SearchIndex.IsValuesEmpty())
2551       Объявляет — TArrayView<float> ReconstructedPoseValuesBuffer((float*)FMemory_Alloca(NumDimensions * sizeof(float)), NumDimensions);
2552       Вызывает ensure(IsAligned(ReconstructedPoseValuesBuffer.GetData(), alignof(VectorRegister4Float)))
2554       Перебор — for (int32 AssetIdx : SelectableAssetIdx)
2556         Объявляет — const FSearchIndexAsset& SearchIndexAsset = SearchIndex.Assets[AssetIdx];
2557         Объявляет — const int32 FirstPoseIdx = SearchIndexAsset.GetFirstPoseIdx();
2558         Объявляет — const int32 LastPoseIdx = FirstPoseIdx + SearchIndexAsset.GetNumPoses();
2559         Цикл — for (int32 PoseIdx = FirstPoseIdx; PoseIdx < LastPoseIdx; ++PoseIdx)
2561           Вызывает EvaluatePoseKernel<true, false>(SearchResults, SearchIndex, QueryValues, ReconstructedPoseValuesBuffer, PoseIdx, INDEX_NONE, SearchFilters, ContinuingPoseCostAddend, ContinuingInteractionCostAddend, ContinuingContextInteractionCostAddend, this, DynamicWeightsSqrt #if UE_POSE_SEARCH_TRACE_ENABLED , bTrackResults #endif // UE_POSE_SEARCH_TRACE_ENABLED #if WITH_EDITOR && ENABLE_ANIM_DEBUG && UE_POSE_SEARCH_TRACE_ENABLED , ++ResultIndex #endif // WITH_EDITOR && ENABLE_ANIM_DEBUG && UE_POSE_SEARCH_TRACE_ENABLED )
2573     Иначе
2573       Если (NumDimensions % 4 == 0)
2575         Перебор — for (int32 AssetIdx : SelectableAssetIdx)
2577           Объявляет — const FSearchIndexAsset& SearchIndexAsset = SearchIndex.Assets[AssetIdx];
2578           Объявляет — const int32 FirstPoseIdx = SearchIndexAsset.GetFirstPoseIdx();
2579           Объявляет — const int32 LastPoseIdx = FirstPoseIdx + SearchIndexAsset.GetNumPoses();
2580           Цикл — for (int32 PoseIdx = FirstPoseIdx; PoseIdx < LastPoseIdx; ++PoseIdx)
2582             Вызывает EvaluatePoseKernel<false, true>(SearchResults, SearchIndex, QueryValues, TArrayView<float>(), PoseIdx, INDEX_NONE, SearchFilters, ContinuingPoseCostAddend, ContinuingInteractionCostAddend, ContinuingContextInteractionCostAddend, this, DynamicWeightsSqrt #if UE_POSE_SEARCH_TRACE_ENABLED , bTrackResults #endif // UE_POSE_SEARCH_TRACE_ENABLED #if WITH_EDITOR && ENABLE_ANIM_DEBUG && UE_POSE_SEARCH_TRACE_ENABLED , ++ResultIndex #endif // WITH_EDITOR && ENABLE_ANIM_DEBUG && UE_POSE_SEARCH_TRACE_ENABLED )
2594       Иначе
2596         Перебор — for (int32 AssetIdx : SelectableAssetIdx)
2598           Объявляет — const FSearchIndexAsset& SearchIndexAsset = SearchIndex.Assets[AssetIdx];
2599           Объявляет — const int32 FirstPoseIdx = SearchIndexAsset.GetFirstPoseIdx();
2600           Объявляет — const int32 LastPoseIdx = FirstPoseIdx + SearchIndexAsset.GetNumPoses();
2601           Цикл — for (int32 PoseIdx = FirstPoseIdx; PoseIdx < LastPoseIdx; ++PoseIdx)
2603             Вызывает EvaluatePoseKernel<false, false>(SearchResults, SearchIndex, QueryValues, TArrayView<float>(), PoseIdx, INDEX_NONE, SearchFilters, ContinuingPoseCostAddend, ContinuingInteractionCostAddend, ContinuingContextInteractionCostAddend, this, DynamicWeightsSqrt #if UE_POSE_SEARCH_TRACE_ENABLED , bTrackResults #endif // UE_POSE_SEARCH_TRACE_ENABLED #if WITH_EDITOR && ENABLE_ANIM_DEBUG && UE_POSE_SEARCH_TRACE_ENABLED , ++ResultIndex #endif // WITH_EDITOR && ENABLE_ANIM_DEBUG && UE_POSE_SEARCH_TRACE_ENABLED )
2616 Иначе
2618   Ветка препроцессора — #if UE_POSE_SEARCH_TRACE_ENABLED
2620     Объявляет — const int32 NumDimensions = Schema->SchemaCardinality;
2621     Объявляет — TArrayView<float> DynamicWeightsSqrtBuffer((float*)FMemory_Alloca(NumDimensions * sizeof(float)), NumDimensions);
2622     Объявляет — const TConstArrayView<float> DynamicWeightsSqrt = CalculateDynamicWeightsSqrt(DynamicWeightsSqrtBuffer);
2625     Объявляет — FNonSelectableIdx NonSelectableIdx;
2626     Вызывает PopulateNonSelectableIdx(NonSelectableIdx, SearchContext, ContinuingPoseCostAddend, ContinuingInteractionCostAddend, ContinuingContextInteractionCostAddend, DynamicWeightsSqrt)
2630 Вызывает SearchResults.FinalizeResults()
2632 Ветка препроцессора — #if UE_POSE_SEARCH_TRACE_ENABLED
2633   Если (bTrackResults)
2636     Вызывает SearchContext.Track(this)
```

<a id="sym-85965"></a>

## UPoseSearchDatabase::SearchEvent

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 2641 · function

```
void UPoseSearchDatabase::SearchEvent(UE::PoseSearch::FSearchContext & SearchContext,UE::PoseSearch::FSearchResults & SearchResults) const
```

AST с фрагментами · строки 2641–2741

```
2643 Вызывает SCOPE_CYCLE_COUNTER(STAT_PoseSearch_Event)
2645 Объявляет — using namespace UE::PoseSearch;
2647 Объявляет — const FSearchIndex& SearchIndex = GetSearchIndex();
2648 Если (SearchIndex.IsValuesEmpty())
2650   Вызывает UE_LOGF(LogPoseSearch, Error, "UPoseSearchDatabase::SearchEvent unimplemented for reconstructed poses")
2652 Иначе
2654   Объявляет — const FPoseSearchEvent& EventToSearch = SearchContext.GetEventToSearch();
2655   Объявляет — const TConstArrayView<int32> PosesWithEvent = SearchIndex.EventData.GetPosesWithEvent(EventToSearch.EventTag);
2656   Если (!PosesWithEvent.IsEmpty())
2658     Объявляет — float ContinuingPoseCostAddend = 0.f, ContinuingInteractionCostAddend = 0.f, ContinuingContextInteractionCostAddend = 0.f;
2659     Вызывает ExtractCostAddends(SearchContext, false, ContinuingPoseCostAddend, ContinuingInteractionCostAddend, ContinuingContextInteractionCostAddend)
2661     Объявляет — TConstArrayView<float> QueryValues = SearchContext.GetOrBuildQuery(Schema);
2663     Объявляет — const int32 NumDimensions = Schema->SchemaCardinality;
2664     Объявляет — TArrayView<float> DynamicWeightsSqrtBuffer((float*)FMemory_Alloca(NumDimensions * sizeof(float)), NumDimensions);
2665     Объявляет — const TConstArrayView<float> DynamicWeightsSqrt = CalculateDynamicWeightsSqrt(DynamicWeightsSqrtBuffer);
2667     Объявляет — FSelectableAssetIdx SelectableAssetIdx;
2668     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (!SearchContext.GetInternalDeprecatedAssetsToConsider().IsEmpty())
2671     Вызывает PopulateSelectableAssetIdx(SelectableAssetIdx, SearchContext.GetInternalDeprecatedAssetsToConsider())
2673     Вложенное определение — else if (SearchContext.GetAssetsToConsiderSet())
2678     Объявляет — else if (SearchContext.GetAssetIndexesToConsiderPerDatabase())
2680     Вызывает PopulateSelectableAssetIdx(SelectableAssetIdx, SearchContext.GetAssetIndexesToConsiderPerDatabase())
2683     Объявляет — FNonSelectableIdx NonSelectableIdx;
2684     Если (EventToSearch.bEnablePoseFilters)
2686       Вызывает PopulateNonSelectableIdx(NonSelectableIdx, SearchContext #if UE_POSE_SEARCH_TRACE_ENABLED , ContinuingPoseCostAddend, ContinuingInteractionCostAddend, ContinuingContextInteractionCostAddend, DynamicWeightsSqrt #endif // UE_POSE_SEARCH_TRACE_ENABLED )
2693     Объявляет — FSearchFilters SearchFilters(Schema, NonSelectableIdx, SelectableAssetIdx, SearchIndex.bAnyBlockTransition, QueryValues, SearchContext);
2695     Если (FMath::IsNearlyZero(EventToSearch.TimeToEvent))
2697       Перебор — for (int32 EventPoseIdx : PosesWithEvent)
2699         Вызывает EvaluatePoseKernel<false, false>(SearchResults, SearchIndex, QueryValues, TArrayView<float>(), EventPoseIdx, EventPoseIdx, SearchFilters, ContinuingPoseCostAddend, ContinuingInteractionCostAddend, ContinuingContextInteractionCostAddend, this, DynamicWeightsSqrt #if UE_POSE_SEARCH_TRACE_ENABLED , true #endif // UE_POSE_SEARCH_TRACE_ENABLED #if WITH_EDITOR && ENABLE_ANIM_DEBUG && UE_POSE_SEARCH_TRACE_ENABLED , EventPoseIdx #endif // WITH_EDITOR && ENABLE_ANIM_DEBUG && UE_POSE_SEARCH_TRACE_ENABLED )
2709     Иначе
2711       Объявляет — const float TimeToEventStart = EventToSearch.TimeToEvent * EventToSearch.PlayRateRangeOverride.Min;
2712       Объявляет — const float TimeToEventEnd = EventToSearch.TimeToEvent * EventToSearch.PlayRateRangeOverride.Max;
2713       Перебор — for (int32 EventPoseIdx : PosesWithEvent)
2716         Объявляет — const FSearchIndexAsset& SearchIndexAsset = SearchIndex.GetAssetForPose(EventPoseIdx);
2717         Объявляет — const float EventTime = SearchIndexAsset.GetTimeFromPoseIndex(EventPoseIdx, Schema->SampleRate);
2718         Вызывает SearchIndexAsset.IteratePoseIndexesOverTime(EventTime - TimeToEventEnd, EventTime - TimeToEventStart, Schema->SampleRate, [this, &SearchResults, &SearchIndex, &QueryValues, EventPoseIdx, &SearchFilters, ContinuingPoseCostAddend, ContinuingInteractionCostAddend, ContinuingContextInteractionCostAddend, &SearchContext, &DynamicWeightsSqrt](int32 PoseIdx) { EvaluatePoseKernel<false, false>(SearchResults, SearchIndex, QueryValues, TArrayView<float>(), PoseIdx, EventPoseIdx, SearchFilters, ContinuingPoseCostAddend, ContinuingInteractionCostAddend, ContinuingContextInteractionCostAddend, this, DynamicWeightsSqrt #if UE_POSE_SEARCH_TRACE_ENABLED , true #endif // UE_POSE_SEARCH_TRACE_ENABLED #if WITH_EDITOR && ENABLE_ANIM_DEBUG && UE_POSE_SEARCH_TRACE_ENABLED , PoseIdx #endif // WITH_EDITOR && ENABLE_ANIM_DEBUG && UE_POSE_SEARCH_TRACE_ENABLED ); })
2735 Вызывает SearchResults.FinalizeResults()
2737 Ветка препроцессора — #if UE_POSE_SEARCH_TRACE_ENABLED
2739   Вызывает SearchContext.Track(this)
```

<a id="sym-85966"></a>

## UPoseSearchDatabase::SearchEvent::__anonb43496310a02

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDatabase.cpp, строка 2720 · function

```
UPoseSearchDatabase::SearchEvent::__anonb43496310a02(int32 PoseIdx)
```

Лямбда AST с фрагментами · строки 2720–2729

```
2719 Захват лямбды — [this, &SearchResults, &SearchIndex, &QueryValues, EventPoseIdx, &SearchFilters, ContinuingPoseCostAddend, ContinuingInteractionCostAddend, ContinuingContextInteractionCostAddend, &SearchContext, &DynamicWeightsSqrt]
2721 Вызывает EvaluatePoseKernel<false, false>(SearchResults, SearchIndex, QueryValues, TArrayView<float>(), PoseIdx, EventPoseIdx, SearchFilters, ContinuingPoseCostAddend, ContinuingInteractionCostAddend, ContinuingContextInteractionCostAddend, this, DynamicWeightsSqrt #if UE_POSE_SEARCH_TRACE_ENABLED , true #endif // UE_POSE_SEARCH_TRACE_ENABLED #if WITH_EDITOR && ENABLE_ANIM_DEBUG && UE_POSE_SEARCH_TRACE_ENABLED , PoseIdx #endif // WITH_EDITOR && ENABLE_ANIM_DEBUG && UE_POSE_SEARCH_TRACE_ENABLED )
```

<a id="sym-85967"></a>

## DEFINE_LOG_CATEGORY

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDefines.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogPoseSearch)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-85968"></a>

## UE::PoseSearch::__anon8fdeb1390102

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDerivedData.cpp, строка 102 · function

```
UE::PoseSearch::__anon8fdeb1390102(IConsoleVariable* InVariable)
```

Лямбда AST · строки 102–104

```
101 Захват лямбды — []
103 Вызывает FAsyncPoseSearchDatabasesManagement::Clear()
```

<a id="sym-85969"></a>

## UE::PoseSearch::__anon8fdeb1390202

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDerivedData.cpp, строка 115 · function

```
UE::PoseSearch::__anon8fdeb1390202(FCookStatsManager::AddStatFuncRef AddStat)
```

Лямбда AST · строки 115–117

```
114 Захват лямбды — []
116 Вызывает UsageStats.LogStats(AddStat, TEXT("MotionMatching.Usage"), TEXT(""))
```

<a id="sym-85970"></a>

## UE::PoseSearch::FSerializablePartialKeyHashes::FSerializablePartialKeyHashes

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDerivedData.cpp, строка 123 · prototype

```
UE::PoseSearch::FSerializablePartialKeyHashes::FSerializablePartialKeyHashes()
```

Явное объявление · строки 123–123

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-85971"></a>

## UE::PoseSearch::FSerializablePartialKeyHashes::FSerializablePartialKeyHashes

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDerivedData.cpp, строка 125 · function

```
UE::PoseSearch::FSerializablePartialKeyHashes::FSerializablePartialKeyHashes(const FPartialKeyHashes & PartialKeyHashes)
```

AST · строки 125–159

```
127 Вызывает Entries.Reserve(PartialKeyHashes.GetEntries().Num())
128 Перебор — for (const FPartialKeyHashes::FPair& Pair : PartialKeyHashes.GetEntries())
130   Если (UObject* Object = Pair.Key.ResolveObjectPtr())
132     Объявляет — FString ObjectName = Object->GetFullName();
133     Если (Entries.Find(ObjectName))
135       Вызывает UE_LOGF(LogPoseSearch, Error, "FSerializablePartialKeyHashes duplicate asset name '%ls'", *ObjectName)
137     Иначе
139       Объявляет — FEntry& Entry = Entries.Add(ObjectName);
141       Записывает в Entry.Hash значение Pair.Value.Hash
142       Вызывает Entry.Dependencies.Reserve(Pair.Value.Dependencies.Num())
144       Перебор — for (const FObjectKey& DependencyKey : Pair.Value.Dependencies)
146         Если (UObject* Dependency = DependencyKey.ResolveObjectPtr())
148           Объявляет — FString DependencyName = Dependency->GetFullName();
149           Вызывает Entry.Dependencies.Add(DependencyName)
151         Иначе
153           Вызывает Entry.Dependencies.Add("")
```

<a id="sym-85972"></a>

## UE::PoseSearch::FSerializablePartialKeyHashes::LogDifferencesAgains

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDerivedData.cpp, строка 162 · function

```
bool UE::PoseSearch::FSerializablePartialKeyHashes::LogDifferencesAgains(const FSerializablePartialKeyHashes & Other) const
```

AST · строки 162–183

```
164 Объявляет — bool bSuccess = true;
165 Перебор — for (const TPair<FString, FEntry>& Pair : Entries)
167   Если (const FEntry* OtherEntry = Other.Entries.Find(Pair.Key))
169     Если (Pair.Value.Hash != OtherEntry->Hash)
171       Вызывает UE_LOGF(LogPoseSearch, Error, "FSerializablePartialKeyHashes hash mismatch for asset '%ls'", *Pair.Key)
172       Записывает в bSuccess значение false
175     Если (Pair.Value.Dependencies != OtherEntry->Dependencies)
177       Вызывает UE_LOGF(LogPoseSearch, Warning, "FSerializablePartialKeyHashes Dependencies mismatch for asset '%ls'", *Pair.Key)
178       Записывает в bSuccess значение false
182 Возвращает bSuccess
```

<a id="sym-85973"></a>

## UE::PoseSearch::operator <<

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDerivedData.cpp, строка 185 · function

```
FArchive & UE::PoseSearch::operator <<(FArchive & Ar,FSerializablePartialKeyHashes & SerializablePartialKeyHashes)
```

Границы Ctags · строки 185–189

```
187 Операция — Ar << SerializablePartialKeyHashes.Entries
188 Возвращает Ar
```

<a id="sym-85974"></a>

## UE::PoseSearch::FSerializablePartialKeyHashes::operator <<

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDerivedData.cpp, строка 196 · function

```
FArchive & UE::PoseSearch::FSerializablePartialKeyHashes::operator <<(FArchive & Ar,FEntry & Entry)
```

Границы Ctags · строки 196–201

```
198 Операция — Ar << Entry.Hash
199 Операция — Ar << Entry.Dependencies
200 Возвращает Ar
```

<a id="sym-85975"></a>

## UE::PoseSearch::RecursivePopulateDependentDatabases

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDerivedData.cpp, строка 210 · function

```
void UE::PoseSearch::RecursivePopulateDependentDatabases(const UPoseSearchDatabase * Database,FDatabaseSet & DatabaseSet)
```

AST · строки 210–228

```
212 Если (Database)
214   Объявляет — bool bIsAlreadyInSet = false;
215   Вызывает DatabaseSet.Add(Database, &bIsAlreadyInSet)
217   Если (!bIsAlreadyInSet)
219     Если (const UPoseSearchNormalizationSet* NormalizationSet = Database->NormalizationSet)
221       Перебор — for (const UPoseSearchDatabase* DependentDatabase : NormalizationSet->Databases)
223         Вызывает RecursivePopulateDependentDatabases(DependentDatabase, DatabaseSet)
```

<a id="sym-85976"></a>

## UE::PoseSearch::FMeanDeviationCalculator::Add

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDerivedData.cpp, строка 243 · function

```
void UE::PoseSearch::FMeanDeviationCalculator::Add(const UPoseSearchFeatureChannel * Channel,int32 SchemaIndex,FEntriesGroup & EntriesGroup)
```

AST · строки 243–261

```
245 Объявляет — bool bEntryFound = false;
246 Перебор — for (FEntries& Entries : EntriesGroup)
248   Если (Entries[0].Channel->CanBeNormalizedWith(Channel))
250     Вызывает Entries.Add({ SchemaIndex, Channel })
251     Записывает в bEntryFound значение true
252     Выходит из ближайшего цикла или switch — break;
256 Если (!bEntryFound)
258   Объявляет — FEntries& Entries = EntriesGroup[EntriesGroup.AddDefaulted()];
259   Вызывает Entries.Add({ SchemaIndex, Channel })
```

<a id="sym-85977"></a>

## UE::PoseSearch::FMeanDeviationCalculator::AnalyzeChannelRecursively

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDerivedData.cpp, строка 263 · function

```
void UE::PoseSearch::FMeanDeviationCalculator::AnalyzeChannelRecursively(const UPoseSearchFeatureChannel * Channel,int32 SchemaIndex,FEntriesGroup & EntriesGroup)
```

AST · строки 263–281

```
265 Объявляет — const TConstArrayView<TObjectPtr<UPoseSearchFeatureChannel>> SubChannels = Channel->GetSubChannels();
266 Если (SubChannels.Num() == 0)
268   Вызывает Add(Channel, SchemaIndex, EntriesGroup)
270 Иначе
273   Перебор — for (const TObjectPtr<UPoseSearchFeatureChannel>& SubChannelPtr : Channel->GetSubChannels())
275     Если (const UPoseSearchFeatureChannel* SubChannel = SubChannelPtr.Get())
277       Вызывает AnalyzeChannelRecursively(SubChannel, SchemaIndex, EntriesGroup)
```

<a id="sym-85978"></a>

## UE::PoseSearch::FMeanDeviationCalculator::AnalyzeSchemas

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDerivedData.cpp, строка 283 · function

```
void UE::PoseSearch::FMeanDeviationCalculator::AnalyzeSchemas(TConstArrayView<const UPoseSearchSchema * > Schemas,FEntriesGroup & EntriesGroup)
```

AST · строки 283–293

```
285 Цикл — for (int32 SchemaIndex = 0; SchemaIndex < Schemas.Num(); ++SchemaIndex)
287   Объявляет — const UPoseSearchSchema* Schema = Schemas[SchemaIndex];
288   Перебор — for (const TObjectPtr<UPoseSearchFeatureChannel>& ChannelPtr : Schema->GetChannels())
290     Вызывает AnalyzeChannelRecursively(ChannelPtr.Get(), SchemaIndex, EntriesGroup)
```

<a id="sym-85979"></a>

## UE::PoseSearch::FMeanDeviationCalculator::CalculateEntriesMeanDeviation

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDerivedData.cpp, строка 297 · function

```
float UE::PoseSearch::FMeanDeviationCalculator::CalculateEntriesMeanDeviation(const FEntries & Entries,TConstArrayView<FSearchIndexBase> SearchIndexBases,TConstArrayView<const UPoseSearchSchema * > Schemas)
```

AST · строки 297–347

```
299 Вызывает check(Schemas.Num() == SearchIndexBases.Num())
301 Объявляет — const int32 EntriesNum = Entries.Num();
302 Вызывает check(EntriesNum > 0)
304 Объявляет — const int32 Cardinality = Entries[0].Channel->GetChannelCardinality();
305 Вызывает check(Cardinality > 0)
307 Объявляет — int32 TotalNumValuesVectors = 0;
308 Цикл — for (int32 EntryIdx = 0; EntryIdx < EntriesNum; ++EntryIdx)
310   Объявляет — const FEntry& Entry = Entries[EntryIdx];
311   Вызывает check(Cardinality == Entry.Channel->GetChannelCardinality())
313   Объявляет — const int32 DataSetIdx = Entry.SchemaIndex;
314   Объявляет — const UPoseSearchSchema* Schema = Schemas[DataSetIdx];
315   Объявляет — const FSearchIndexBase& SearchIndexBase = SearchIndexBases[DataSetIdx];
317   Обновляет TotalNumValuesVectors операцией += с SearchIndexBase.GetNumValuesVectors(Schema->SchemaCardinality)
320 Объявляет — int32 AccumulatedNumValuesVectors = 0;
321 Объявляет — RowMajorMatrix CenteredSubPoseMatrix(TotalNumValuesVectors, Cardinality);
322 Цикл — for (int32 EntryIdx = 0; EntryIdx < EntriesNum; ++EntryIdx)
324   Объявляет — const FEntry& Entry = Entries[EntryIdx];
325   Объявляет — const int32 DataSetIdx = Entry.SchemaIndex;
327   Объявляет — const UPoseSearchSchema* Schema = Schemas[DataSetIdx];
328   Объявляет — const FSearchIndexBase& SearchIndexBase = SearchIndexBases[DataSetIdx];
330   Объявляет — const int32 NumValuesVectors = SearchIndexBase.GetNumValuesVectors(Schema->SchemaCardinality);
333   Объявляет — RowMajorMatrixMapConst PoseMatrixSourceMap(SearchIndexBase.Values.GetData(), NumValuesVectors, Schema->SchemaCardinality);
336   Записывает в CenteredSubPoseMatrix.block(AccumulatedNumValuesVectors, 0, NumValuesVectors, Cardinality) значение PoseMatrixSourceMap.block(0, Entry.Channel->GetChannelDataOffset(), NumValuesVectors, Cardinality)
337   Обновляет AccumulatedNumValuesVectors операцией += с NumValuesVectors
340 Объявляет — RowMajorVector SampleMean = CenteredSubPoseMatrix.colwise().mean();
341 Записывает в CenteredSubPoseMatrix значение CenteredSubPoseMatrix.rowwise() - SampleMean
344 Объявляет — const float FeatureMeanDeviation = CenteredSubPoseMatrix.rowwise().norm().mean();
346 Возвращает FeatureMeanDeviation
```

<a id="sym-85980"></a>

## UE::PoseSearch::FMeanDeviationCalculator::Calculate

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDerivedData.cpp, строка 354 · function

```
TArray<float> UE::PoseSearch::FMeanDeviationCalculator::Calculate(TConstArrayView<FSearchIndexBase> SearchIndexBases,TConstArrayView<const UPoseSearchSchema * > Schemas)
```

AST · строки 354–404

```
369 Объявляет — int32 ThisSchemaIndex = 0;
370 Вызывает check(SearchIndexBases.Num() == Schemas.Num() && Schemas.Num() > ThisSchemaIndex)
371 Объявляет — const UPoseSearchSchema* ThisSchema = Schemas[ThisSchemaIndex];
372 Объявляет — const int32 NumDimensions = ThisSchema->SchemaCardinality;
374 Объявляет — TArray<float> MeanDeviations;
375 Вызывает MeanDeviations.Init(1.f, NumDimensions)
376 Объявляет — RowMajorVectorMap MeanDeviationsMap(MeanDeviations.GetData(), 1, NumDimensions);
378 Объявляет — const EPoseSearchDataPreprocessor DataPreprocessor = ThisSchema->DataPreprocessor;
379 Если (SearchIndexBases[ThisSchemaIndex].GetNumPoses() > 0 && (DataPreprocessor != EPoseSearchDataPreprocessor::None))
381   Объявляет — FEntriesGroup EntriesGroup;
383   Вызывает AnalyzeSchemas(Schemas, EntriesGroup)
385   Перебор — for (const FEntries& Entries : EntriesGroup)
387     Перебор — for (const FEntry& Entry : Entries)
389       Если (Entry.Channel->GetChannelCardinality() > 0 && Entry.SchemaIndex == ThisSchemaIndex)
391         Объявляет — const float FeatureMeanDeviation = CalculateEntriesMeanDeviation(Entries, SearchIndexBases, Schemas);
396         Объявляет — static const float MinFeatureMeanDeviation = 0.1f;
397         Вызывает MeanDeviationsMap.segment(Entry.Channel->GetChannelDataOffset(), Entry.Channel->GetChannelCardinality()).setConstant(FeatureMeanDeviation > MinFeatureMeanDeviation ? FeatureMeanDeviation : 1.f)
403 Возвращает MeanDeviations
```

<a id="sym-85981"></a>

## UE::PoseSearch::FindValidRanges

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDerivedData.cpp, строка 409 · function

```
bool UE::PoseSearch::FindValidRanges(const FPoseSearchDatabaseAnimationAssetBase * DatabaseAsset,const FVector & BlendParameters,const FFloatInterval & ExcludeFromDatabaseParameters,FValidRanges & ValidRanges)
```

AST · строки 409–507

```
411 Вызывает check(DatabaseAsset)
413 Объявляет — const bool bIsLooping = DatabaseAsset->IsLooping();
414 Объявляет — const float PlayLength = DatabaseAsset->GetPlayLength(BlendParameters);
416 Объявляет — const FFloatInterval EffectiveSamplingInterval = DatabaseAsset->GetEffectiveSamplingRange(BlendParameters);
417 Объявляет — FFloatRange EffectiveSamplingRange = FFloatRange::Inclusive(EffectiveSamplingInterval.Min, EffectiveSamplingInterval.Max);
418 Если (!bIsLooping)
420   Объявляет — const FFloatRange ExcludeFromDatabaseRange(ExcludeFromDatabaseParameters.Min, PlayLength + ExcludeFromDatabaseParameters.Max);
421   Записывает в EffectiveSamplingRange значение FFloatRange::Intersection(EffectiveSamplingRange, ExcludeFromDatabaseRange)
425 Вызывает ValidRanges.Reset()
426 Вызывает ValidRanges.Add(EffectiveSamplingRange)
428 Объявляет — bool bAnyExclusionNotifyStateFound = false;
429 Объявляет — bool bAnySamplingRangeNotifyStateFound = false;
431 Цикл — for (int32 RoleIndex = 0; RoleIndex < DatabaseAsset->GetNumRoles(); ++RoleIndex)
433   Объявляет — const FRole Role = DatabaseAsset->GetRole(RoleIndex);
434   Если (UAnimSequenceBase* SequenceBase = Cast<UAnimSequenceBase>(DatabaseAsset->GetAnimationAssetForRole(Role)))
436     Объявляет — FAnimNotifyContext NotifyContext;
437     Вызывает SequenceBase->GetAnimNotifies(0.0f, PlayLength, NotifyContext)
439     Перебор — for (const FAnimNotifyEventReference& EventReference : NotifyContext.ActiveNotifies)
441       Если (const FAnimNotifyEvent* NotifyEvent = EventReference.GetNotify())
443         Если (const UAnimNotifyState_PoseSearchExcludeFromDatabase* ExclusionNotifyState = Cast<const UAnimNotifyState_PoseSearchExcludeFromDatabase>(NotifyEvent->NotifyStateClass))
445           Если (bAnySamplingRangeNotifyStateFound)
447             Вызывает UE_LOGF(LogPoseSearch, Error, "FindValidRanges conflicting UAnimNotifyState_PoseSearchExcludeFromDatabase and UAnimNotifyState_PoseSearchSamplingRange found in '%ls'.", *DatabaseAsset->GetAnimationAsset()->GetName())
448             Вызывает ValidRanges.Reset()
449             Возвращает false
452           Записывает в bAnyExclusionNotifyStateFound значение true
453           Объявляет — const FFloatRange ExclusionRange = FFloatRange::Inclusive(NotifyEvent->GetTime(), NotifyEvent->GetTime() + NotifyEvent->GetDuration());
457           Цикл — for (int32 RangeIdx = ValidRanges.Num() - 1; RangeIdx >= 0; --RangeIdx)
459             Объявляет — const FFloatRange EvaluatedRange = ValidRanges[RangeIdx];
460             Вызывает ValidRanges.RemoveAt(RangeIdx)
462             Объявляет — const TArray<FFloatRange> Diff = FFloatRange::Difference(EvaluatedRange, ExclusionRange);
463             Вызывает ValidRanges.Append(Diff)
466         Иначе
466           Если (const UAnimNotifyState_PoseSearchSamplingRange* SamplingRangeNotifyState = Cast<const UAnimNotifyState_PoseSearchSamplingRange>(NotifyEvent->NotifyStateClass))
468             Если (bAnyExclusionNotifyStateFound)
470               Вызывает UE_LOGF(LogPoseSearch, Error, "FindValidRanges conflicting UAnimNotifyState_PoseSearchExcludeFromDatabase and UAnimNotifyState_PoseSearchSamplingRange found in '%ls'.", *DatabaseAsset->GetAnimationAsset()->GetName())
471               Вызывает ValidRanges.Reset()
472               Возвращает false
475             Объявляет — FFloatRange InclusionRange = FFloatRange::Inclusive(NotifyEvent->GetTime(), NotifyEvent->GetTime() + NotifyEvent->GetDuration());
476             Если (!bAnySamplingRangeNotifyStateFound)
478               Вызывает ValidRanges.Reset()
479               Вызывает ValidRanges.Add(InclusionRange)
480               Записывает в bAnySamplingRangeNotifyStateFound значение true
482             Иначе
484               Цикл — for (int32 RangeIdx = ValidRanges.Num() - 1; RangeIdx >= 0; --RangeIdx)
486                 Объявляет — const FFloatRange EvaluatedRange = ValidRanges[RangeIdx];
487                 Если (InclusionRange.Contiguous(EvaluatedRange))
489                   Вызывает ValidRanges.RemoveAt(RangeIdx)
490                   Объявляет — const TArray<FFloatRange> Union = FFloatRange::Union(InclusionRange, EvaluatedRange);
491                   Если (ensure(Union.Num() == 1))
493                     Записывает в InclusionRange значение Union[0]
498               Вызывает ValidRanges.Add(InclusionRange)
506 Возвращает true
```

<a id="sym-85982"></a>

## UE::PoseSearch::IsSchemaCompatible

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDerivedData.cpp, строка 510 · function

```
bool UE::PoseSearch::IsSchemaCompatible(const FPoseSearchDatabaseAnimationAssetBase * DatabaseAsset,const UPoseSearchSchema * Schema)
```

AST · строки 510–528

```
512 Объявляет — const int32 DatabaseAssetNumRoles = DatabaseAsset->GetNumRoles();
513 Если (DatabaseAssetNumRoles != Schema->GetRoledSkeletons().Num())
515   Возвращает false
518 Цикл — for (int32 DatabaseAssetRoleIndex = 0; DatabaseAssetRoleIndex < DatabaseAssetNumRoles; ++DatabaseAssetRoleIndex)
520   Объявляет — const FRole DatabaseAssetRole = DatabaseAsset->GetRole(DatabaseAssetRoleIndex);
521   Если (!Schema->GetRoledSkeleton(DatabaseAssetRole))
523     Возвращает false
527 Возвращает true
```

<a id="sym-85983"></a>

## UE::PoseSearch::InitSearchIndexAssets

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDerivedData.cpp, строка 531 · function

```
bool UE::PoseSearch::InitSearchIndexAssets(FSearchIndexBase & SearchIndex,const UPoseSearchDatabase * DatabaseToLookForAssets,const UPoseSearchSchema * Schema,const FFloatInterval & ExcludeFromDatabaseParameters)
```

AST · строки 531–652

```
533 Объявляет — using namespace UE::PoseSearch;
535 Вызывает check(Schema)
537 Вызывает SearchIndex.Assets.Reset()
538 Объявляет — FValidRanges ValidRanges;
540 Объявляет — bool bAnyErrors = false;
542 Объявляет — int32 TotalPoses = 0;
543 Цикл — for (int32 AnimationAssetIndex = 0; AnimationAssetIndex < DatabaseToLookForAssets->GetNumAnimationAssets(); ++AnimationAssetIndex)
545   Если (const FPoseSearchDatabaseAnimationAssetBase* DatabaseAsset = DatabaseToLookForAssets->GetDatabaseAnimationAsset(AnimationAssetIndex))
547     Если (!DatabaseAsset->IsEnabled() || !DatabaseAsset->GetAnimationAsset())
549       Переходит к следующей итерации — continue;
553     Объявляет — TSet<FRole, DefaultKeyFuncs<FRole>, TInlineSetAllocator<PreallocatedRolesNum>> DatabaseAssetRoles;
554     Объявляет — const int32 NumRoles = DatabaseAsset->GetNumRoles();
555     Цикл — for (int32 RoleIndex = 0; RoleIndex < NumRoles; ++RoleIndex)
557       Объявляет — bool bIsAlreadyInSet = false;
558       Объявляет — const FRole Role = DatabaseAsset->GetRole(RoleIndex);
559       Вызывает DatabaseAssetRoles.Add(Role, &bIsAlreadyInSet)
560       Если (bIsAlreadyInSet)
562         Вызывает UE_LOGF(LogPoseSearch, Error, "DatabaseAsset '%ls' contains duplicate Role '%ls'", *DatabaseAsset->GetAnimationAsset()->GetName(), *Role.ToString())
563         Записывает в bAnyErrors значение true
568     Объявляет — bool bAreAllRolesSupported = true;
569     Перебор — for (const FPoseSearchRoledSkeleton& RoledSkeleton : Schema->GetRoledSkeletons())
571       Если (!DatabaseAsset->GetAnimationAssetForRole(RoledSkeleton.Role))
573         Вызывает UE_LOGF(LogPoseSearch, Error, "DatabaseAsset '%ls' doesn't support Role '%ls' required by Schema '%ls' Skeletons", *DatabaseAsset->GetAnimationAsset()->GetName(), *RoledSkeleton.Role.ToString(), *Schema->GetName())
574         Записывает в bAreAllRolesSupported значение false
577     Если (!bAreAllRolesSupported)
579       Записывает в bAnyErrors значение true
580       Переходит к следующей итерации — continue;
583     Объявляет — const bool bAddUnmirrored = DatabaseAsset->GetMirrorOption() == EPoseSearchMirrorOption::UnmirroredOnly || DatabaseAsset->GetMirrorOption() == EPoseSearchMirrorOption::UnmirroredAndMirrored;
584     Объявляет — const bool bAddMirrored = DatabaseAsset->GetMirrorOption() == EPoseSearchMirrorOption::MirroredOnly || DatabaseAsset->GetMirrorOption() == EPoseSearchMirrorOption::UnmirroredAndMirrored;
585     Объявляет — const bool bIsLooping = DatabaseAsset->IsLooping();
586     Объявляет — const bool bDisableReselection = DatabaseAsset->IsDisableReselection();
590     Объявляет — bool bIsBlendSpace = false;
591     Если (UAnimationAsset* DefaultRoleAnimationAsset = DatabaseAsset->GetAnimationAssetForRole(DatabaseToLookForAssets->Schema->GetDefaultRole()))
593       Записывает в bIsBlendSpace значение DefaultRoleAnimationAsset->IsA<UBlendSpace>()
596     Вызывает DatabaseAsset->IterateOverSamplingParameter( [DatabaseAsset, ExcludeFromDatabaseParameters, &ValidRanges, Schema, bAddUnmirrored, bAddMirrored, bIsLooping, bIsBlendSpace, bDisableReselection, AnimationAssetIndex, &TotalPoses, &SearchIndex, &bAnyErrors] (const FVector& BlendParameters) { if (FindValidRanges(DatabaseAsset, BlendParameters, ExcludeFromDatabaseParameters, ValidRanges)) { for (const FFloatRange& Range : ValidRanges) { for (int32 PermutationIdx = 0; PermutationIdx < Schema->NumberOfPermutations; ++PermutationIdx) { const FFloatInterval RangeInterval(Range.GetLowerBoundValue(), Range.GetUpperBoundValue()); float ToRealTimeFactor = 1.f; if (bIsBlendSpace) { const float PlayLength = DatabaseAsset->GetPlayLength(BlendParameters); if (PlayLength > UE_KINDA_SMALL_NUMBER) { ToRealTimeFactor = PlayLength; } } if (bAddUnmirrored) { const FSearchIndexAsset PoseSearchIndexAsset(AnimationAssetIndex, TotalPoses, false, bIsLooping, bDisableReselection, RangeInterval, Schema->SampleRate, PermutationIdx, BlendParameters, ToRealTimeFactor); if (PoseSearchIndexAsset.GetNumPoses() > 0) { SearchIndex.Assets.Add(PoseSearchIndexAsset); TotalPoses += PoseSearchIndexAsset.GetNumPoses(); } } if (bAddMirrored) { const FSearchIndexAsset PoseSearchIndexAsset(AnimationAssetIndex, TotalPoses, true, bIsLooping, bDisableReselection, RangeInterval, Schema->SampleRate, PermutationIdx, BlendParameters, ToRealTimeFactor); if (PoseSearchIndexAsset.GetNumPoses() > 0) { SearchIndex.Assets.Add(PoseSearchIndexAsset); TotalPoses += PoseSearchIndexAsset.GetNumPoses(); } } } } } else { bAnyErrors = true; } })
651 Возвращает !bAnyErrors
```

<a id="sym-85984"></a>

## UE::PoseSearch::InitSearchIndexAssets::__anon8fdeb1390302

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDerivedData.cpp, строка 600 · function

```
UE::PoseSearch::InitSearchIndexAssets::__anon8fdeb1390302(const FVector& BlendParameters)
```

Лямбда AST · строки 600–647

```
597 Захват лямбды — [DatabaseAsset, ExcludeFromDatabaseParameters, &ValidRanges, Schema, bAddUnmirrored, bAddMirrored, bIsLooping, bIsBlendSpace, bDisableReselection, AnimationAssetIndex, &TotalPoses, &SearchIndex, &bAnyErrors]
601 Если (FindValidRanges(DatabaseAsset, BlendParameters, ExcludeFromDatabaseParameters, ValidRanges))
603   Перебор — for (const FFloatRange& Range : ValidRanges)
605     Цикл — for (int32 PermutationIdx = 0; PermutationIdx < Schema->NumberOfPermutations; ++PermutationIdx)
607       Объявляет — const FFloatInterval RangeInterval(Range.GetLowerBoundValue(), Range.GetUpperBoundValue());
609       Объявляет — float ToRealTimeFactor = 1.f;
610       Если (bIsBlendSpace)
612         Объявляет — const float PlayLength = DatabaseAsset->GetPlayLength(BlendParameters);
613         Если (PlayLength > UE_KINDA_SMALL_NUMBER)
615           Записывает в ToRealTimeFactor значение PlayLength
619       Если (bAddUnmirrored)
621         Объявляет — const FSearchIndexAsset PoseSearchIndexAsset(AnimationAssetIndex, TotalPoses, false, bIsLooping, bDisableReselection, RangeInterval, Schema->SampleRate, PermutationIdx, BlendParameters, ToRealTimeFactor);
623         Если (PoseSearchIndexAsset.GetNumPoses() > 0)
625           Вызывает SearchIndex.Assets.Add(PoseSearchIndexAsset)
626           Обновляет TotalPoses операцией += с PoseSearchIndexAsset.GetNumPoses()
630       Если (bAddMirrored)
632         Объявляет — const FSearchIndexAsset PoseSearchIndexAsset(AnimationAssetIndex, TotalPoses, true, bIsLooping, bDisableReselection, RangeInterval, Schema->SampleRate, PermutationIdx, BlendParameters, ToRealTimeFactor);
634         Если (PoseSearchIndexAsset.GetNumPoses() > 0)
636           Вызывает SearchIndex.Assets.Add(PoseSearchIndexAsset)
637           Обновляет TotalPoses операцией += с PoseSearchIndexAsset.GetNumPoses()
643 Иначе
645   Записывает в bAnyErrors значение true
```

<a id="sym-85985"></a>

## UE::PoseSearch::PreprocessSearchIndexWeights

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDerivedData.cpp, строка 654 · function

```
bool UE::PoseSearch::PreprocessSearchIndexWeights(FSearchIndex & SearchIndex,const UPoseSearchSchema * Schema,TConstArrayView<float> Deviation)
```

AST · строки 654–712

```
656 Ветка препроцессора — #if WITH_EDITORONLY_DATA
658   Записывает в SearchIndex.DeviationEditorOnly значение Deviation
661 Объявляет — const int32 NumDimensions = Schema->SchemaCardinality;
662 Вызывает SearchIndex.WeightsSqrt.Init(1.f, NumDimensions)
664 Перебор — for (const TObjectPtr<UPoseSearchFeatureChannel>& ChannelPtr : Schema->GetChannels())
666   Вызывает ChannelPtr->FillWeights(SearchIndex.WeightsSqrt)
668   Объявляет — const int32 ChannelDataStart = ChannelPtr->GetChannelDataOffset();
669   Объявляет — const int32 ChannelDataEnd = ChannelDataStart + ChannelPtr->GetChannelCardinality();
671   Цикл — for (int32 ChannelDataIndex = ChannelDataStart; ChannelDataIndex < ChannelDataEnd; ++ChannelDataIndex)
673     Если (SearchIndex.WeightsSqrt[ChannelDataIndex] < 0.f)
675       Вызывает UE_LOGF(LogPoseSearch, Error, "Error in PreprocessSearchIndexWeights: channel '%ls' in schema '%ls' has a negative weight!", *ChannelPtr->GetName(), *Schema->GetName())
676       Возвращает false
681 Объявляет — EPoseSearchDataPreprocessor DataPreprocessor = Schema->DataPreprocessor;
682 Если (DataPreprocessor == EPoseSearchDataPreprocessor::Normalize || DataPreprocessor == EPoseSearchDataPreprocessor::NormalizeWithCommonSchema)
685   Объявляет — RowMajorVectorMap MapWeights(SearchIndex.WeightsSqrt.GetData(), 1, NumDimensions);
686   Объявляет — const float WeightsSum = MapWeights.sum();
687   Если (WeightsSum > UE_SMALL_NUMBER)
689     Обновляет MapWeights операцией *= с (1.f / WeightsSum)
694 Цикл — for (int32 Dimension = 0; Dimension != NumDimensions; ++Dimension)
696   Записывает в SearchIndex.WeightsSqrt[Dimension] значение FMath::Sqrt(SearchIndex.WeightsSqrt[Dimension])
699 Если (DataPreprocessor != EPoseSearchDataPreprocessor::None)
701   Цикл — for (int32 Dimension = 0; Dimension != NumDimensions; ++Dimension)
704     Если (Deviation[Dimension] > UE_SMALL_NUMBER)
706       Обновляет SearchIndex.WeightsSqrt[Dimension] операцией /= с Deviation[Dimension]
711 Возвращает true
```

<a id="sym-85986"></a>

## UE::PoseSearch::PreprocessSearchIndexPCAData

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDerivedData.cpp, строка 715 · function

```
Eigen::ComputationInfo UE::PoseSearch::PreprocessSearchIndexPCAData(FSearchIndex & SearchIndex,int32 NumDimensions,int32 NumberOfPrincipalComponents,EPoseSearchMode PoseSearchMode)
```

AST · строки 715–867

```
717 Ветка препроцессора — #if ENABLE_ANIM_DEBUG
718   Если (GVarMotionMatchTestKDTreeConstruct)
723     Объявляет — int NumPoses = 61;
724     Объявляет — int DataCardinality = 8;
725     Объявляет — TArray<float> Values;
726     Вызывает Values.SetNumZeroed(NumPoses * DataCardinality)
728     Цикл — for (int PoseIndex = 0; PoseIndex < NumPoses; ++PoseIndex)
730       Записывает в Values[PoseIndex * DataCardinality + 0] значение -5.54383405e-07f
731       Записывает в Values[PoseIndex * DataCardinality + 1] значение 2.77555756e-16f
734     Объявляет — FKDTree KDTree(NumPoses, DataCardinality, Values.GetData());
740 Объявляет — const int32 NumPoses = SearchIndex.GetNumPoses();
742 Ветка препроцессора — #if WITH_EDITORONLY_DATA
743   Записывает в SearchIndex.PCAExplainedVarianceEditorOnly значение 0.f
746 Вызывает SearchIndex.PCAValues.Reset()
747 Вызывает SearchIndex.Mean.Reset()
748 Вызывает SearchIndex.PCAProjectionMatrix.Reset()
750 Объявляет — Eigen::ComputationInfo ComputationInfo = Eigen::Success;
751 Если (PoseSearchMode == EPoseSearchMode::PCAKDTree && NumDimensions > 0 && NumPoses > 0 && NumberOfPrincipalComponents > 0)
753   Вызывает SearchIndex.PCAValues.AddZeroed(NumPoses * NumberOfPrincipalComponents)
754   Вызывает SearchIndex.Mean.AddZeroed(NumDimensions)
755   Вызывает SearchIndex.PCAProjectionMatrix.AddZeroed(NumDimensions * NumberOfPrincipalComponents)
758   Объявляет — TArray<float> AllValuesWithDuplicateData;
759   Вызывает AllValuesWithDuplicateData.SetNum(NumPoses * NumDimensions)
760   Цикл — for (int32 PoseIdx = 0; PoseIdx < NumPoses; ++PoseIdx)
762     Вызывает FMemory::Memcpy(AllValuesWithDuplicateData.GetData() + PoseIdx * NumDimensions, SearchIndex.GetPoseValuesBase(PoseIdx, NumDimensions).GetData(), NumDimensions * sizeof(float))
765   Объявляет — const RowMajorVectorMapConst MapWeightsSqrt(SearchIndex.WeightsSqrt.GetData(), 1, NumDimensions);
766   Объявляет — const RowMajorMatrixMapConst MapValues(AllValuesWithDuplicateData.GetData(), NumPoses, NumDimensions);
767   Объявляет — const RowMajorMatrix WeightedValues = MapValues.array().rowwise() * MapWeightsSqrt.array();
768   Объявляет — RowMajorMatrixMap MapPCAValues(SearchIndex.PCAValues.GetData(), NumPoses, NumberOfPrincipalComponents);
771   Объявляет — RowMajorVectorMap MapMean(SearchIndex.Mean.GetData(), 1, NumDimensions);
772   Записывает в MapMean значение WeightedValues.colwise().mean()
775   Объявляет — const RowMajorMatrix CenteredValues = WeightedValues.rowwise() - MapMean;
780   Объявляет — const ColMajorMatrix CovariantMatrix = (CenteredValues.transpose() * CenteredValues) / float(NumPoses - 1);
781   Объявляет — const Eigen::SelfAdjointEigenSolver<ColMajorMatrix> EigenSolver(CovariantMatrix);
783   Записывает в ComputationInfo значение EigenSolver.info()
784   Если (ComputationInfo == Eigen::Success)
787     Объявляет — const ColMajorMatrix EigenVectors = EigenSolver.eigenvectors().real();
789     Ветка препроцессора — #if ENABLE_ANIM_DEBUG
790       Если (GVarMotionMatchTestKDTreeConstruct && NumberOfPrincipalComponents == NumDimensions)
792         Объявляет — const RowMajorVector ReciprocalWeightsSqrt = MapWeightsSqrt.cwiseInverse();
793         Объявляет — const RowMajorMatrix ProjectedValues = CenteredValues * EigenVectors;
794         Цикл — for (Eigen::Index RowIndex = 0; RowIndex < MapValues.rows(); ++RowIndex)
796           Объявляет — const RowMajorVector WeightedReconstructedPoint = ProjectedValues.row(RowIndex) * EigenVectors.transpose() + MapMean;
797           Объявляет — const RowMajorVector ReconstructedPoint = WeightedReconstructedPoint.array() * ReciprocalWeightsSqrt.array();
798           Объявляет — const float Error = (ReconstructedPoint - MapValues.row(RowIndex)).squaredNorm();
799           Вызывает check(Error < UE_KINDA_SMALL_NUMBER)
805     Объявляет — const RowMajorVector EigenValues = EigenSolver.eigenvalues().real();
806     Объявляет — TArray<int32> Indexer;
807     Вызывает Indexer.Reserve(NumDimensions)
808     Цикл — for (int32 DimensionIndex = 0; DimensionIndex < NumDimensions; ++DimensionIndex)
810       Вызывает Indexer.Push(DimensionIndex)
812     Вызывает Indexer.Sort([&EigenValues](int32 a, int32 b) { return EigenValues[a] > EigenValues[b]; })
818     Объявляет — ColMajorMatrixMap PCAProjectionMatrix(SearchIndex.PCAProjectionMatrix.GetData(), NumDimensions, NumberOfPrincipalComponents);
819     Объявляет — float AccumulatedVariance = 0.f;
820     Цикл — for (int32 PCAComponentIndex = 0; PCAComponentIndex < NumberOfPrincipalComponents; ++PCAComponentIndex)
822       Записывает в PCAProjectionMatrix.col(PCAComponentIndex) значение EigenVectors.col(Indexer[PCAComponentIndex])
823       Обновляет AccumulatedVariance операцией += с EigenValues[Indexer[PCAComponentIndex]]
826     Ветка препроцессора — #if WITH_EDITORONLY_DATA
828       Объявляет — const float TotalVariance = EigenValues.sum();
830       Записывает в SearchIndex.PCAExplainedVarianceEditorOnly значение TotalVariance > UE_KINDA_SMALL_NUMBER ? AccumulatedVariance / TotalVariance : 0.f
833     Записывает в MapPCAValues значение CenteredValues * PCAProjectionMatrix
835     Ветка препроцессора — #if ENABLE_ANIM_DEBUG
836       Если (GVarMotionMatchTestKDTreeConstruct && NumberOfPrincipalComponents == NumDimensions)
838         Объявляет — const RowMajorVector ReciprocalWeightsSqrt = MapWeightsSqrt.cwiseInverse();
839         Цикл — for (Eigen::Index RowIndex = 0; RowIndex < MapValues.rows(); ++RowIndex)
841           Объявляет — const RowMajorVector WeightedReconstructedValues = MapPCAValues.row(RowIndex) * PCAProjectionMatrix.transpose() + MapMean;
842           Объявляет — const RowMajorVector ReconstructedValues = WeightedReconstructedValues.array() * ReciprocalWeightsSqrt.array();
843           Объявляет — const float Error = (ReconstructedValues - MapValues.row(RowIndex)).squaredNorm();
844           Вызывает check(Error < UE_KINDA_SMALL_NUMBER)
847         Объявляет — TArray<float> ReconstructedPoseValues;
848         Вызывает ReconstructedPoseValues.SetNumZeroed(NumDimensions)
849         Цикл — for (int32 PoseIdx = 0; PoseIdx < NumPoses; ++PoseIdx)
851           Вызывает SearchIndex.GetReconstructedPoseValues(PoseIdx, ReconstructedPoseValues)
852           Объявляет — TConstArrayView<float> PoseValues = SearchIndex.GetPoseValues(PoseIdx);
854           Вызывает check(ReconstructedPoseValues.Num() == PoseValues.Num())
855           Объявляет — Eigen::Map<const Eigen::ArrayXf> VA(ReconstructedPoseValues.GetData(), ReconstructedPoseValues.Num());
856           Объявляет — Eigen::Map<const Eigen::ArrayXf> VB(PoseValues.GetData(), PoseValues.Num());
858           Объявляет — const float Error = (VA - VB).square().sum();
859           Вызывает check(Error < UE_KINDA_SMALL_NUMBER)
866 Возвращает ComputationInfo
```

<a id="sym-85987"></a>

## UE::PoseSearch::PreprocessSearchIndexPCAData::__anon8fdeb1390402

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDerivedData.cpp, строка 813 · function

```
UE::PoseSearch::PreprocessSearchIndexPCAData::__anon8fdeb1390402(int32 a, int32 b)
```

Лямбда AST · строки 813–815

```
812 Захват лямбды — [&EigenValues]
814 Возвращает EigenValues[a] > EigenValues[b]
```

<a id="sym-85988"></a>

## UE::PoseSearch::PreprocessSearchIndexKDTree

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDerivedData.cpp, строка 869 · function

```
void UE::PoseSearch::PreprocessSearchIndexKDTree(FSearchIndex & SearchIndex,const UPoseSearchDatabase * Database)
```

AST · строки 869–974

```
871 Объявляет — const int32 NumDimensions = Database->Schema->SchemaCardinality;
872 Объявляет — const EPoseSearchMode PoseSearchMode = Database->PoseSearchMode;
874 Вызывает SearchIndex.KDTree.Reset()
875 Если (NumDimensions > 0 && PoseSearchMode == EPoseSearchMode::PCAKDTree)
877   Объявляет — const uint32 NumberOfPrincipalComponents = Database->GetNumberOfPrincipalComponents();
878   Объявляет — const int32 KDTreeMaxLeafSize = Database->KDTreeMaxLeafSize;
880   Объявляет — const int32 NumPCAValuesVectors = SearchIndex.GetNumPCAValuesVectors(NumberOfPrincipalComponents);
881   Вызывает SearchIndex.KDTree.Construct(NumPCAValuesVectors, NumberOfPrincipalComponents, SearchIndex.PCAValues.GetData(), KDTreeMaxLeafSize)
883   Ветка препроцессора — #if ENABLE_ANIM_DEBUG
885     Если (GVarMotionMatchTestDeterminismKDTreeConstruct)
887       Объявляет — TAlignedArray<float> PCAValuesTest;
888       Цикл — for (int32 Iteration = 0; Iteration < GVarMotionMatchTestNumIterations; ++Iteration)
891         Записывает в PCAValuesTest значение SearchIndex.PCAValues
893         Объявляет — FKDTree KDTreeTest;
894         Вызывает KDTreeTest.Construct(NumPCAValuesVectors, NumberOfPrincipalComponents, PCAValuesTest.GetData(), KDTreeMaxLeafSize)
896         Если (KDTreeTest != SearchIndex.KDTree)
898           Вызывает UE_LOGF(LogPoseSearch, Warning, "PreprocessSearchIndexKDTree - FKDTree::Construct is not deterministic")
903     Если (GVarMotionMatchTestKDTreeConstruct)
906       Объявляет — const int32 KDTreeQueryNumNeighbors = Database->KDTreeQueryNumNeighbors;
908       Объявляет — TArray<FKDTree::FKNNMaxHeapResultSet::FResult, TInlineAllocator<256>> Results;
909       Вызывает Results.SetNumUninitialized(KDTreeQueryNumNeighbors)
910       Объявляет — int32 MaxNumNeighborToFindAPoint = 0;
911       Цикл — for (int32 PointIndex = 0; PointIndex < NumPCAValuesVectors; ++PointIndex)
914         Объявляет — FKDTree::FRadiusMaxHeapResultSet ResultSet(Results, UE_SMALL_NUMBER);
915         Объявляет — const int32 NumResults = SearchIndex.KDTree.FindNeighbors(ResultSet, MakeArrayView(&SearchIndex.PCAValues[PointIndex * NumberOfPrincipalComponents], NumberOfPrincipalComponents));
917         Объявляет — bool bFound = false;
918         Цикл — for (int32 ResultIndex = 0; ResultIndex < NumResults; ++ResultIndex)
920           Если (PointIndex == Results[ResultIndex].Index)
924             Вызывает check(Results[ResultIndex].Distance < UE_KINDA_SMALL_NUMBER)
925             Записывает в MaxNumNeighborToFindAPoint значение FMath::Max(MaxNumNeighborToFindAPoint, ResultIndex)
926             Записывает в bFound значение true
927             Выходит из ближайшего цикла или switch — break;
931         Если (!bFound)
933           Вызывает UE_LOGF(LogPoseSearch, Error, "PreprocessSearchIndexKDTree - kdtree for %ls is not properly constructed! Couldn't find the Point %d in it", *Database->GetName(), PointIndex)
937       Если (MaxNumNeighborToFindAPoint >= KDTreeQueryNumNeighbors)
939         Вызывает UE_LOGF(LogPoseSearch, Warning, "Not enough 'KDTreeQueryNumNeighbors' (%d) for database '%ls'. Pose values projected in PCA space have too many duplicates, so try to prune duplicates by tuning 'PCAValuesPruningSimilarityThreshold' or increase 'KDTreeQueryNumNeighbors' at least to %d", KDTreeQueryNumNeighbors, *Database->GetName(), MaxNumNeighborToFindAPoint)
943       Объявляет — const bool bArePCAValuesPruned = SearchIndex.PCAValuesVectorToPoseIndexes.Num() > 0;
944       Если (!bArePCAValuesPruned)
947         Объявляет — TArrayView<float> ProjectedValues((float*)FMemory_Alloca(NumberOfPrincipalComponents * sizeof(float)), NumberOfPrincipalComponents);
948         Цикл — for (int32 PointIndex = 0; PointIndex < NumPCAValuesVectors; ++PointIndex)
950           Объявляет — FKDTree::FKNNMaxHeapResultSet ResultSet(Results);
951           Объявляет — const int32 NumResults = SearchIndex.KDTree.FindNeighbors(ResultSet, SearchIndex.PCAProject(SearchIndex.GetPoseValuesBase(PointIndex, NumDimensions), ProjectedValues));
953           Объявляет — int32 ResultIndex = 0;
954           Цикл — for (; ResultIndex < NumResults; ++ResultIndex)
956             Если (PointIndex == Results[ResultIndex].Index)
958               Если (Results[ResultIndex].Distance > UE_KINDA_SMALL_NUMBER)
960                 Вызывает UE_LOGF(LogPoseSearch, Error, "PreprocessSearchIndexKDTree - kdtree for %ls is not properly constructed! Couldn't find the Point %d in it within UE_KINDA_SMALL_NUMBER tolerance, after PCA projection", *Database->GetName(), PointIndex)
962               Выходит из ближайшего цикла или switch — break;
965           Если (ResultIndex == NumResults)
967             Вызывает UE_LOGF(LogPoseSearch, Error, "PreprocessSearchIndexKDTree - kdtree for %ls is not properly constructed! Couldn't find the Point %d in it, after PCA projection", *Database->GetName(), PointIndex)
```

<a id="sym-85989"></a>

## UE::PoseSearch::PreprocessSearchIndexVPTree

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDerivedData.cpp, строка 977 · function

```
void UE::PoseSearch::PreprocessSearchIndexVPTree(FSearchIndex & SearchIndex,const UPoseSearchDatabase * Database,int32 RandomSeed)
```

AST · строки 977–1052

```
979 Объявляет — const int32 NumDimensions = Database->Schema->SchemaCardinality;
980 Объявляет — const int32 NumValuesVectors = SearchIndex.GetNumValuesVectors(NumDimensions);
981 Объявляет — const EPoseSearchMode PoseSearchMode = Database->PoseSearchMode;
983 Вызывает SearchIndex.VPTree.Reset()
984 Если (PoseSearchMode == EPoseSearchMode::VPTree && NumValuesVectors > 0)
986   Объявляет — const FVPTreeDataSource DataSource(SearchIndex);
987   Объявляет — FRandomStream RandStream(RandomSeed);
988   Вызывает SearchIndex.VPTree.Construct(DataSource, RandStream)
990   Ветка препроцессора — #if ENABLE_ANIM_DEBUG
992     Если (GVarMotionMatchTestDeterminismVPTreeConstruct)
994       Если (!SearchIndex.VPTree.TestConstruct(DataSource))
996         Вызывает UE_LOGF(LogPoseSearch, Error, "PreprocessSearchIndexVPTree - FVPTree construction failed")
999       Объявляет — const int32 NumIterations = GVarMotionMatchTestNumIterations;
1000       Цикл — for (int32 Iteration = 0; Iteration < NumIterations; ++Iteration)
1002         Объявляет — FVPTree VPTreeTest;
1003         Объявляет — FRandomStream RandStreamTest(RandomSeed);
1004         Вызывает VPTreeTest.Construct(DataSource, RandStreamTest)
1006         Если (VPTreeTest != SearchIndex.VPTree)
1008           Вызывает UE_LOGF(LogPoseSearch, Warning, "PreprocessSearchIndexVPTree - FVPTree construction is not deterministic")
1013     Если (GVarMotionMatchTestVPTreeConstruct)
1016       Если (Database->PosePruningSimilarityThreshold > 0.f)
1019         Цикл — for (int32 PointIndex = 0; PointIndex < NumValuesVectors; ++PointIndex)
1021           Объявляет — FVPTreeResultSet ResultSet(Database->KDTreeQueryNumNeighbors);
1022           Вызывает SearchIndex.VPTree.FindNeighbors(SearchIndex.GetValuesVector(PointIndex, NumDimensions), ResultSet, DataSource)
1024           Объявляет — bool bFound = false;
1025           Перебор — for (const FIndexDistance& Result : ResultSet.GetUnsortedResults())
1027             Если (Result.Index == PointIndex)
1029               Если (!FMath::IsNearlyZero(Result.Distance))
1031                 Вызывает UE_LOGF(LogPoseSearch, Error, "PreprocessSearchIndexVPTree - VPTree for %ls is malformed because foud PointIndex %d distance %f from itself (distance should be zero)!", *Database->GetName(), PointIndex, Result.Distance)
1034               Записывает в bFound значение true
1035               Выходит из ближайшего цикла или switch — break;
1039           Если (!bFound)
1041             Вызывает UE_LOGF(LogPoseSearch, Error, "PreprocessSearchIndexVPTree - VPTree for %ls is malformed and couldn't find PointIndex %d", *Database->GetName(), PointIndex)
1045       Иначе
1047         Вызывает UE_LOGF(LogPoseSearch, Warning, "PreprocessSearchIndexVPTree - cannot VPTreeConstruct for %ls if there could be potential duplicate poses: set PosePruningSimilarityThreshold > 0 to enforce duplicate pruning", *Database->GetName())
```

<a id="sym-85990"></a>

## UE::PoseSearch::FSamplerMapKey::FSamplerMapKey

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDerivedData.cpp, строка 1057 · function

```
UE::PoseSearch::FSamplerMapKey::FSamplerMapKey(const UAnimationAsset * InAnimationAsset,const FTransform & InRootTransformOrigin,const FVector & InBlendParameters=FVector::ZeroVector)
```

AST · строки 1057–1062

```
1058 Инициализирует — : AnimationAsset(InAnimationAsset) , RootTransformOrigin(InRootTransformOrigin) , BlendParameters(InBlendParameters)
1061 Пустое тело функции.
```

<a id="sym-85991"></a>

## UE::PoseSearch::FSamplerMapKey::operator ==

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDerivedData.cpp, строка 1064 · function

```
bool UE::PoseSearch::FSamplerMapKey::operator ==(const FSamplerMapKey & Other) const
```

AST · строки 1064–1069

```
1066 Возвращает AnimationAsset == Other.AnimationAsset && RootTransformOrigin.Equals(Other.RootTransformOrigin, 0.f) && BlendParameters == Other.BlendParameters
```

<a id="sym-85992"></a>

## UE::PoseSearch::GetTypeHash

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDerivedData.cpp, строка 1071 · function

```
uint32 UE::PoseSearch::GetTypeHash(const FSamplerMapKey & SamplerMapKey)
```

AST · строки 1071–1077

```
1073 Объявляет — const uint32 AnimationAssetHash = GetTypeHash(SamplerMapKey.AnimationAsset);
1074 Объявляет — const uint32 RootTransformOriginHash = GetTypeHash(SamplerMapKey.RootTransformOrigin);
1075 Объявляет — const uint32 BlendParametersHash = GetTypeHash(SamplerMapKey.BlendParameters);
1076 Возвращает HashCombineFast(HashCombineFast(AnimationAssetHash, RootTransformOriginHash), BlendParametersHash)
```

<a id="sym-85993"></a>

## UE::PoseSearch::InitRoledBoneContainers

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDerivedData.cpp, строка 1084 · function

```
void UE::PoseSearch::InitRoledBoneContainers(TMap<FRole,FBoneContainer> & RoledBoneContainers,const UPoseSearchDatabase * DatabaseToLookForAssets,const UPoseSearchSchema * Schema)
```

AST · строки 1084–1163

```
1086 Объявляет — auto AddBoneIndex = [](int32 BoneIndex, TArray<uint16>& BoneIndicesWithParents, const UMirrorDataTable* MirrorDataTable) { BoneIndicesWithParents.AddUnique(BoneIndex); // adding mirrored BoneIndex if there's a valid MirrorDataTable
		if (MirrorDataTable)
		{
			if (MirrorDataTable->BoneToMirrorBoneIndex.IsValidIndex(BoneIndex))
			{
				const FSkeletonPoseBoneIndex MirroredBoneIndex = MirrorDataTable->BoneToMirrorBoneIndex[BoneIndex];
				if (MirroredBoneIndex.IsValid())
				{
					BoneIndicesWithParents.AddUnique(MirroredBoneIndex.GetInt());
				}
			}
			else
			{
				UE_LOGF(LogPoseSearch, Warning, "InitBoneContainersFromRoledSkeleton: MirrorDataTable %ls doesn't contain bone with index %d.", *MirrorDataTable->GetName(), BoneIndex); } } };
1108 Вызывает RoledBoneContainers.Reset()
1109 Вызывает RoledBoneContainers.Reserve(Schema->GetRoledSkeletons().Num())
1113 Объявляет — TArray<uint16> BoneIndicesWithParents;
1114 Вызывает BoneIndicesWithParents.Reserve(128)
1116 Перебор — for (const FPoseSearchRoledSkeleton& RoledSkeleton : Schema->GetRoledSkeletons())
1118   Вызывает BoneIndicesWithParents.Reset()
1120   Объявляет — FBoneContainer& RoledBoneContainer = RoledBoneContainers.Add(RoledSkeleton.Role);
1122   Объявляет — const UE::Anim::FCurveFilterSettings CurveFilterSettings(UE::Anim::ECurveFilterMode::AllowOnlyFiltered, &RoledSkeleton.RequiredCurves);
1125   Перебор — for (const FBoneReference& BoneRef : RoledSkeleton.BoneReferences)
1127     Вызывает check(BoneRef.HasValidSetup())
1128     Вызывает AddBoneIndex(BoneRef.BoneIndex, BoneIndicesWithParents, RoledSkeleton.MirrorDataTable)
1131   Цикл — for (int32 AnimationAssetIndex = 0; AnimationAssetIndex < DatabaseToLookForAssets->GetNumAnimationAssets(); ++AnimationAssetIndex)
1133     Если (const FPoseSearchDatabaseAnimationAssetBase* DatabaseAsset = DatabaseToLookForAssets->GetDatabaseAnimationAsset(AnimationAssetIndex))
1135       Если (!DatabaseAsset->IsEnabled() || !DatabaseAsset->GetAnimationAsset())
1137         Переходит к следующей итерации — continue;
1140       Объявляет — const FAnimationAssetSampler Sampler(DatabaseAsset->GetAnimationAssetForRole(RoledSkeleton.Role), FTransform::Identity, FVector::ZeroVector, FAnimationAssetSampler::DefaultRootTransformSamplingRate, false, true);
1141       Перебор — for (const FAnimNotifyEvent& AnimNotifyEvent : Sampler.GetAllAnimNotifyEvents())
1143         Если (const UAnimNotifyState_PoseSearchSamplingAttribute* SamplingAttribute = Cast<UAnimNotifyState_PoseSearchSamplingAttribute>(AnimNotifyEvent.NotifyStateClass))
1145           Объявляет — FBoneReference TempBoneReference = SamplingAttribute->Bone;
1146           Вызывает TempBoneReference.Initialize(RoledSkeleton.Skeleton)
1147           Если (TempBoneReference.HasValidSetup())
1149             Вызывает AddBoneIndex(TempBoneReference.BoneIndex, BoneIndicesWithParents, RoledSkeleton.MirrorDataTable)
1157   Вызывает BoneIndicesWithParents.Sort()
1158   Вызывает FAnimationRuntime::EnsureParentsPresent(BoneIndicesWithParents, RoledSkeleton.Skeleton->GetReferenceSkeleton())
1160   Вызывает RoledBoneContainer.InitializeTo(BoneIndicesWithParents, CurveFilterSettings, *RoledSkeleton.Skeleton)
1161   Вызывает RoledBoneContainer.SetUseRAWData(GVarMotionMatchUseRawAnimationData)
```

<a id="sym-85994"></a>

## UE::PoseSearch::InitRoledBoneContainers::__anon8fdeb1390502

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDerivedData.cpp, строка 1087 · function

```
UE::PoseSearch::InitRoledBoneContainers::__anon8fdeb1390502(int32 BoneIndex, TArray<uint16>& BoneIndicesWithParents, const UMirrorDataTable* MirrorDataTable)
```

Лямбда AST · строки 1087–1106

```
1086 Захват лямбды — []
1088 Вызывает BoneIndicesWithParents.AddUnique(BoneIndex)
1091 Если (MirrorDataTable)
1093   Если (MirrorDataTable->BoneToMirrorBoneIndex.IsValidIndex(BoneIndex))
1095     Объявляет — const FSkeletonPoseBoneIndex MirroredBoneIndex = MirrorDataTable->BoneToMirrorBoneIndex[BoneIndex];
1096     Если (MirroredBoneIndex.IsValid())
1098       Вызывает BoneIndicesWithParents.AddUnique(MirroredBoneIndex.GetInt())
1101   Иначе
1103     Вызывает UE_LOGF(LogPoseSearch, Warning, "InitBoneContainersFromRoledSkeleton: MirrorDataTable %ls doesn't contain bone with index %d.", *MirrorDataTable->GetName(), BoneIndex)
```

<a id="sym-85995"></a>

## UE::PoseSearch::IndexDatabase

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDerivedData.cpp, строка 1165 · function

```
bool UE::PoseSearch::IndexDatabase(FSearchIndexBase & SearchIndexBase,const UPoseSearchDatabase * DatabaseToLookForAssets,const UPoseSearchSchema * Schema,const FAssetSamplingContext & SamplingContext,const FFloatInterval & AdditionalExtrapolationTime)
```

AST с фрагментами · строки 1165–1343

```
1167 Если (!ensure(Schema))
1169   Возвращает false
1173 Объявляет — TArray<FAnimationAssetSampler> Samplers;
1174 Вызывает Samplers.Reserve(256)
1176 Объявляет — TMap<FSamplerMapKey, int32> SamplerMap;
1177 Вызывает SamplerMap.Reserve(256)
1179 Цикл — for (int32 AssetIdx = 0; AssetIdx != SearchIndexBase.Assets.Num(); ++AssetIdx)
1181   Объявляет — FSearchIndexAsset& SearchIndexAsset = SearchIndexBase.Assets[AssetIdx];
1183   Объявляет — const FPoseSearchDatabaseAnimationAssetBase* DatabaseAnimationAssetBase = DatabaseToLookForAssets->GetDatabaseAnimationAsset(SearchIndexAsset.GetSourceAssetIdx());
1184   Вызывает check(DatabaseAnimationAssetBase)
1186   Объявляет — const int32 NumRoles = DatabaseAnimationAssetBase->GetNumRoles();
1187   Цикл — for (int32 RoleIndex = 0; RoleIndex < NumRoles; ++RoleIndex)
1189     Объявляет — const FRole& Role = DatabaseAnimationAssetBase->GetRole(RoleIndex);
1190     Объявляет — UAnimationAsset* AnimationAsset = DatabaseAnimationAssetBase->GetAnimationAssetForRole(Role);
1191     Объявляет — const FTransform RootTransformOrigin = DatabaseAnimationAssetBase->GetRootTransformOriginForRole(Role);
1192     Объявляет — const FVector BlendParameters = SearchIndexAsset.GetBlendParameters();
1194     Объявляет — const FSamplerMapKey SamplerMapKey(AnimationAsset, RootTransformOrigin, BlendParameters);
1195     Если (!SamplerMap.Contains(SamplerMapKey))
1197       Вызывает SamplerMap.Add(SamplerMapKey, Samplers.Num())
1198       Вызывает Samplers.Emplace(AnimationAsset, RootTransformOrigin, BlendParameters, FAnimationAssetSampler::DefaultRootTransformSamplingRate, false, !GVarMotionMatchUseRawAnimationData)
1203 Вызывает ParallelFor(Samplers.Num(), [&Samplers](int32 SamplerIdx) { Samplers[SamplerIdx].Process(); }, ParallelForFlags)
1206 Объявляет — TArray<FAssetIndexer> Indexers;
1207 Вызывает Indexers.Reserve(SearchIndexBase.Assets.Num())
1209 Объявляет — TMap<FRole, FBoneContainer> RoledBoneContainers;
1210 Вызывает InitRoledBoneContainers(RoledBoneContainers, DatabaseToLookForAssets, Schema)
1212 Объявляет — TMap<FRole, FMirrorDataCache> RoledMirrorDataCaches;
1213 Вызывает RoledMirrorDataCaches.Reserve(RoledBoneContainers.Num())
1214 Перебор — for (const TPair<FRole, FBoneContainer>& RoledBoneContainerPair : RoledBoneContainers)
1216   Объявляет — const FRole& Role = RoledBoneContainerPair.Key;
1217   Вызывает RoledMirrorDataCaches.Add(Role).Init(Schema->GetMirrorDataTable(Role), RoledBoneContainers[Role])
1220 Объявляет — FAnimationAssetSamplers TempAssetSamplers;
1221 Объявляет — TArray<FBoneContainer, TInlineAllocator<PreallocatedRolesNum>> TempBoneContainers;
1222 Объявляет — FRoleToIndex TempRoleToIndex;
1224 Объявляет — int32 TotalPoses = 0;
1225 Цикл — for (int32 AssetIdx = 0; AssetIdx != SearchIndexBase.Assets.Num(); ++AssetIdx)
1227   Объявляет — FSearchIndexAsset& SearchIndexAsset = SearchIndexBase.Assets[AssetIdx];
1228   Вызывает check(SearchIndexAsset.GetFirstPoseIdx() == TotalPoses)
1230   Объявляет — const FPoseSearchDatabaseAnimationAssetBase* DatabaseAnimationAssetBase = DatabaseToLookForAssets->GetDatabaseAnimationAsset(SearchIndexAsset.GetSourceAssetIdx());
1231   Вызывает check(DatabaseAnimationAssetBase)
1233   Вызывает TempAssetSamplers.Reset()
1234   Вызывает TempBoneContainers.Reset()
1235   Вызывает TempRoleToIndex.Reset()
1237   Объявляет — const int32 NumRoles = DatabaseAnimationAssetBase->GetNumRoles();
1238   Цикл — for (int32 RoleIndex = 0; RoleIndex < NumRoles; ++RoleIndex)
1240     Объявляет — const FRole& Role = DatabaseAnimationAssetBase->GetRole(RoleIndex);
1241     Если (const FMirrorDataCache* MirrorDataCache = RoledMirrorDataCaches.Find(Role))
1243       Объявляет — UAnimationAsset* AnimationAsset = DatabaseAnimationAssetBase->GetAnimationAssetForRole(Role);
1244       Объявляет — const FTransform RootTransformOrigin = DatabaseAnimationAssetBase->GetRootTransformOriginForRole(Role);
1245       Объявляет — const FVector BlendParameters = SearchIndexAsset.GetBlendParameters();
1247       Объявляет — const FSamplerMapKey SamplerMapKey(AnimationAsset, RootTransformOrigin, BlendParameters);
1248       Объявляет — const int32* SamplerIndex = SamplerMap.Find(SamplerMapKey);
1249       Вызывает check(SamplerIndex && Samplers.IsValidIndex(*SamplerIndex))
1251       Вызывает TempAssetSamplers.AnimationAssetSamplers.Emplace(&Samplers[*SamplerIndex])
1252       Вызывает TempAssetSamplers.MirrorDataCaches.Emplace(MirrorDataCache)
1253       Вызывает TempBoneContainers.Emplace(RoledBoneContainers[Role])
1254       Записывает в TempRoleToIndex.Add(Role) значение RoleIndex
1258   Объявляет — const FFloatInterval ExtrapolationTimeInterval = SearchIndexAsset.GetExtrapolationTimeInterval(Schema->SampleRate, AdditionalExtrapolationTime);
1259   Вызывает Indexers.Emplace(TempBoneContainers, SearchIndexAsset, SamplingContext, *Schema, TempAssetSamplers, TempRoleToIndex, ExtrapolationTimeInterval)
1260   Обновляет TotalPoses операцией += с SearchIndexAsset.GetNumPoses()
1264 Вызывает SearchIndexBase.AllocateData(Schema->SchemaCardinality, TotalPoses)
1267 Записывает в TotalPoses значение 0
1268 Цикл — for (int32 AssetIdx = 0; AssetIdx != SearchIndexBase.Assets.Num(); ++AssetIdx)
1270   Вызывает Indexers[AssetIdx].AssignWorkingData(TotalPoses, SearchIndexBase.Values, SearchIndexBase.PoseMetadata)
1271   Обновляет TotalPoses операцией += с Indexers[AssetIdx].GetNumIndexedPoses()
1275 Вызывает ParallelFor(Indexers.Num(), [&Indexers](int32 AssetIdx) { Indexers[AssetIdx].Process(AssetIdx); }, ParallelForFlags)
1277 Перебор — for (const FAssetIndexer& Indexer : Indexers)
1279   Если (Indexer.IsProcessFailed())
1281     Возвращает false
1286 Объявляет — FEventDataCollector EventDataCollector;
1287 Цикл — for (int32 AssetIdx = 0; AssetIdx != SearchIndexBase.Assets.Num(); ++AssetIdx)
1289   Вызывает EventDataCollector.MergeWith(Indexers[AssetIdx].GetEventDataCollector())
1292 Вызывает SearchIndexBase.EventData.Initialize(EventDataCollector)
1295 Записывает в SearchIndexBase.bAnyBlockTransition значение false
1296 Перебор — for (const FPoseMetadata& Metadata : SearchIndexBase.PoseMetadata)
1298   Если (Metadata.IsBlockTransition())
1300     Записывает в SearchIndexBase.bAnyBlockTransition значение true
1301     Выходит из ближайшего цикла или switch — break;
1306 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS int32 NumAccumulatedSamples = 0;
1308 Записывает в SearchIndexBase.Stats значение FSearchStats()
1309 Цикл — for (int32 AssetIdx = 0; AssetIdx != SearchIndexBase.Assets.Num(); ++AssetIdx)
1311   Объявляет — const FAssetIndexer::FStats& Stats = Indexers[AssetIdx].GetStats();
1312   Обновляет SearchIndexBase.Stats.AverageSpeed операцией += с Stats.AccumulatedSpeed
1313   Записывает в SearchIndexBase.Stats.MaxSpeed значение FMath::Max(SearchIndexBase.Stats.MaxSpeed, Stats.MaxSpeed)
1314   Обновляет SearchIndexBase.Stats.AverageAcceleration операцией += с Stats.AccumulatedAcceleration
1315   Записывает в SearchIndexBase.Stats.MaxAcceleration значение FMath::Max(SearchIndexBase.Stats.MaxAcceleration, Stats.MaxAcceleration)
1317   Обновляет NumAccumulatedSamples операцией += с Stats.NumAccumulatedSamples
1320 Если (NumAccumulatedSamples > 0)
1322   Объявляет — const float Denom = 1.f / float(NumAccumulatedSamples);
1323   Обновляет SearchIndexBase.Stats.AverageSpeed операцией *= с Denom
1324   Обновляет SearchIndexBase.Stats.AverageAcceleration операцией *= с Denom
1326 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Calculate Min Cost Addend SearchIndexBase.MinCostAddend = 0.f;
1330 Если (!SearchIndexBase.PoseMetadata.IsEmpty())
1332   Записывает в SearchIndexBase.MinCostAddend значение MAX_FLT
1333   Перебор — for (const FPoseMetadata& PoseMetadata : SearchIndexBase.PoseMetadata)
1335     Если (PoseMetadata.GetCostAddend() < SearchIndexBase.MinCostAddend)
1337       Записывает в SearchIndexBase.MinCostAddend значение PoseMetadata.GetCostAddend()
1342 Возвращает true
```

<a id="sym-85996"></a>

## UE::PoseSearch::IndexDatabase::__anon8fdeb1390602

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDerivedData.cpp, строка 1203 · function

```
UE::PoseSearch::IndexDatabase::__anon8fdeb1390602(int32 SamplerIdx)
```

Лямбда AST · строки 1203–1203

```
1203 Захват лямбды — [&Samplers]
1203 Вызывает Samplers[SamplerIdx].Process()
```

<a id="sym-85997"></a>

## UE::PoseSearch::IndexDatabase::__anon8fdeb1390702

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDerivedData.cpp, строка 1275 · function

```
UE::PoseSearch::IndexDatabase::__anon8fdeb1390702(int32 AssetIdx)
```

Лямбда AST · строки 1275–1275

```
1275 Захват лямбды — [&Indexers]
1275 Вызывает Indexers[AssetIdx].Process(AssetIdx)
```

<a id="sym-85998"></a>

## UE::PoseSearch::GetDatabaseAndOuterName

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDerivedData.cpp, строка 1345 · function

```
FString UE::PoseSearch::GetDatabaseAndOuterName(const UPoseSearchDatabase * Database)
```

AST · строки 1345–1359

```
1347 Если (Database)
1349   Объявляет — const UObject* Outer = Database->GetOuter();
1350   Если (Outer && !Outer->IsA<UPackage>())
1352     Возвращает Database->GetName() + " [" + Outer->GetName() + "]"
1355   Возвращает Database->GetName()
1358 Возвращает TEXT("None")
```

<a id="sym-85999"></a>

## UE::PoseSearch::ValidateSearchInfoAgainstDatabase

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDerivedData.cpp, строка 1362 · function

```
bool UE::PoseSearch::ValidateSearchInfoAgainstDatabase(const FSearchIndex & SearchIndex,const UPoseSearchDatabase * Database,const UE::DerivedData::FCacheKey & FullIndexKey)
```

AST · строки 1362–1402

```
1364 Вызывает check(Database && Database->Schema)
1366 Если (SearchIndex.GetNumDimensions() != Database->Schema->SchemaCardinality)
1368   Вызывает UE_LOGF(LogPoseSearch, Warning, "%ls - %ls BuildIndex SearchIndex Corrupted! SchemaCardinality mismatch %d vs %d", *LexToString(FullIndexKey.Hash), *GetDatabaseAndOuterName(Database), SearchIndex.GetNumDimensions(), Database->Schema->SchemaCardinality)
1369   Возвращает false
1372 Объявляет — const int32 NumAnimationAssets = Database->GetNumAnimationAssets();
1374 Перебор — for (const FSearchIndexAsset& SearchIndexAsset : SearchIndex.Assets)
1376   Объявляет — const int32 SourceAssetIdx = SearchIndexAsset.GetSourceAssetIdx();
1377   Если (SourceAssetIdx < 0 || SourceAssetIdx >= NumAnimationAssets)
1379     Вызывает UE_LOGF(LogPoseSearch, Warning, "%ls - %ls BuildIndex SearchIndex Corrupted! SearchIndex.Assets referencing missing asset with index %d", *LexToString(FullIndexKey.Hash), *GetDatabaseAndOuterName(Database), SourceAssetIdx)
1380     Возвращает false
1383   Если (const FPoseSearchDatabaseAnimationAssetBase* DatabaseAsset = Database->GetDatabaseAnimationAsset(SourceAssetIdx))
1385     Если (const UObject* AnimationAsset = DatabaseAsset->GetAnimationAsset())
1387       Если (!DatabaseAsset->IsEnabled())
1389         Вызывает UE_LOGF(LogPoseSearch, Warning, "%ls - %ls BuildIndex SearchIndex Corrupted! Found references to disabled asset %ls in the SearchIndex", *LexToString(FullIndexKey.Hash), *GetDatabaseAndOuterName(Database), *AnimationAsset->GetName())
1390         Возвращает false
1394   Иначе
1396     Вызывает UE_LOGF(LogPoseSearch, Warning, "%ls - %ls BuildIndex SearchIndex Corrupted! null FPoseSearchDatabaseAnimationAssetBase asset at index %d!?", *LexToString(FullIndexKey.Hash), *GetDatabaseAndOuterName(Database), SourceAssetIdx)
1397     Возвращает false
1401 Возвращает true
```

<a id="sym-86000"></a>

## UE::PoseSearch::CompareChannelValues

Plugins/Animation/PoseSearch/Source/Runtime/Private/PoseSearchDerivedData.cpp, строка 1406 · function

```
void UE::PoseSearch::CompareChannelValues(int32 RecursionIndex,int32 PoseIndex,const TConstArrayView<float> & PoseA,const TConstArrayView<float> & PoseB,const TConstArrayView<TObjectPtr<UPoseSearchFeatureChannel>> & Channels,FStringBuilderBase & StringBuilder)
```

AST · строки 1406–1438

```
1408 Объявляет — bool bPrintHeader = true;
1409 Перебор — for (const TObjectPtr<UPoseSearchFeatureChannel>& ChannelPtr : Channels)
1411   Объявляет — const int32 ChannelCardinality = ChannelPtr->GetChannelCardinality();
1412   Объявляет — const int32 ChannelDataOffset = ChannelPtr->GetChannelDataOffset();
1414   Цикл — for (int32 Index = 0; Index < ChannelCardinality; ++Index)
1416     Объявляет — const int32 DataOffset = ChannelDataOffset + Index;
1417     Объявляет — const float ValueA = PoseA[DataOffset];
1418     Объявляет — const float ValueB = PoseB[DataOffset];
1419     Если (ValueA != ValueB)
1421       Если (bPrintHeader && RecursionIndex == 0)
1423         Вызывает StringBuilder.Appendf(TEXT("Values mismatch at pose %d\n"), PoseIndex)
1424         Записывает в bPrintHeader значение false
1427       Цикл — for (int32 Indentation = 0; Indentation < RecursionIndex; ++Indentation)
1429         Вызывает StringBuilder.Append(TEXT("    "))
1432       Вызывает StringBuilder.Appendf(TEXT("%s - %d (%f, %f)\n"), *ChannelPtr->GetName(), Index, ValueA, ValueB)
1436   Вызывает CompareChannelValues(RecursionIndex + 1, PoseIndex, PoseA, PoseB, ChannelPtr->GetSubChannels(), StringBuilder)
```

