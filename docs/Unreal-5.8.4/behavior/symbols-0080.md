# Записи 79001–80000

[По модулям](README.md) · [Предыдущий том](symbols-0079.md) · [Следующий том](symbols-0081.md)

<a id="sym-79001"></a>

## UE::MLDeformer::FMLDeformerEditorMode::Render

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorMode.cpp, строка 56 · function

```
void UE::MLDeformer::FMLDeformerEditorMode::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 56–65

```
58 Вызывает FEdMode::Render(View, Viewport, PDI)
60 Объявляет — FMLDeformerEditorModel* EditorModel = DeformerEditorToolkit->GetActiveModel();
61 Если (EditorModel)
63   Вызывает EditorModel->Render(View, Viewport, PDI)
```

<a id="sym-79002"></a>

## UE::MLDeformer::FMLDeformerEditorMode::Tick

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorMode.cpp, строка 67 · function

```
void UE::MLDeformer::FMLDeformerEditorMode::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

AST · строки 67–79

```
69 Вызывает FEdMode::Tick(ViewportClient, DeltaTime)
71 Объявляет — FMLDeformerEditorModel* EditorModel = DeformerEditorToolkit->GetActiveModel();
72 Если (!EditorModel)
74   Завершает вызов без значения
77 Вызывает EditorModel->ClampCurrentTrainingFrameIndex()
78 Вызывает EditorModel->Tick(ViewportClient, DeltaTime)
```

<a id="sym-79003"></a>

## UE::MLDeformer::FMLDeformerEditorMode::DrawHUD

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorMode.cpp, строка 81 · function

```
void UE::MLDeformer::FMLDeformerEditorMode::DrawHUD(FEditorViewportClient * ViewportClient,FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

Передаёт управление FEdMode::DrawHUD с аргументами ViewportClient, Viewport, View, Canvas. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает FEdMode::DrawHUD(ViewportClient, Viewport, View, Canvas)
```

<a id="sym-79004"></a>

## UE::MLDeformer::FMLDeformerEditorModel::~FMLDeformerEditorModel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 63 · function

```
UE::MLDeformer::FMLDeformerEditorModel::~FMLDeformerEditorModel()
```

AST · строки 63–108

```
65 Если (InputObjectModifiedHandle.IsValid())
67   Вызывает FCoreUObjectDelegates::OnObjectModified.Remove(InputObjectModifiedHandle)
70 Если (InputObjectPropertyChangedHandle.IsValid())
72   Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Remove(InputObjectPropertyChangedHandle)
75 Если (PostEditPropertyDelegateHandle.IsValid())
77   Вызывает Model->OnPostEditChangeProperty().Remove(PostEditPropertyDelegateHandle)
80 Если (PreEditUndoDelegateHandle.IsValid())
82   Вызывает Model->OnPreEditUndo().Remove(PreEditUndoDelegateHandle)
85 Если (PostEditUndoDelegateHandle.IsValid())
87   Вызывает Model->OnPostEditUndo().Remove(PostEditUndoDelegateHandle)
90 Если (PostTransactedDelegateHandle.IsValid())
92   Вызывает Model->OnPostTransacted().Remove(PostTransactedDelegateHandle)
95 Вызывает ClearWorld()
98 Цикл — for (int32 Index = 0; Index < Samplers.Num(); ++Index)
100   Вызывает Samplers[Index].Reset()
102 Вызывает Samplers.Empty()
104 Вызывает Editor->GetPersonaToolkit()->GetPreviewScene()->DeselectAll()
106 Объявляет — FMLDeformerEditorModule& EditorModule = FModuleManager::LoadModuleChecked<FMLDeformerEditorModule>("MLDeformerFrameworkEditor");
107 Вызывает EditorModule.GetModelRegistry().RemoveEditorModelInstance(this)
```

<a id="sym-79005"></a>

## UE::MLDeformer::FMLDeformerEditorModel::Init

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 110 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::Init(const InitSettings & Settings)
```

AST · строки 110–151

```
112 Вызывает check(Settings.Editor)
113 Вызывает check(Settings.Model)
115 Записывает в Editor значение Settings.Editor
116 Записывает в Model значение Settings.Model
118 Записывает в EditorInputInfo значение Model->CreateInputInfo()
119 Вызывает check(EditorInputInfo)
121 Вызывает CreateSamplers()
123 Записывает в ViewRange значение TRange<double>(0.0, 100.0)
124 Записывает в WorkingRange значение TRange<double>(0.0, 100.0)
125 Записывает в PlaybackRange значение TRange<double>(0.0, 100.0)
128 Записывает в PostEditPropertyDelegateHandle значение Model->OnPostEditChangeProperty().AddRaw(this, &FMLDeformerEditorModel::OnPostEditChangeProperty)
129 Записывает в PostTransactedDelegateHandle значение Model->OnPostTransacted().AddRaw(this, &FMLDeformerEditorModel::OnPostTransacted)
130 Записывает в PreEditUndoDelegateHandle значение Model->OnPreEditUndo().AddRaw(this, &FMLDeformerEditorModel::OnPreEditUndo)
131 Записывает в PostEditUndoDelegateHandle значение Model->OnPostEditUndo().AddRaw(this, &FMLDeformerEditorModel::OnPostEditUndo)
136 Записывает в InputObjectModifiedHandle значение FCoreUObjectDelegates::OnObjectModified.AddRaw(this, &FMLDeformerEditorModel::OnObjectModified)
137 Записывает в InputObjectPropertyChangedHandle значение FCoreUObjectDelegates::OnObjectPropertyChanged.AddLambda ( [this](UObject* Object, const FPropertyChangedEvent& PropertyChangedEvent) { if (PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive) { OnObjectModified(Object); } } )
148 Вызывает UpdateLODMappings()
149 Вызывает UpdateTrainingDeviceList()
150 Вызывает UpdateEditorInputInfo()
```

<a id="sym-79006"></a>

## UE::MLDeformer::FMLDeformerEditorModel::Init::__anonfc74cedc0102

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 140 · function

```
UE::MLDeformer::FMLDeformerEditorModel::Init::__anonfc74cedc0102(UObject* Object, const FPropertyChangedEvent& PropertyChangedEvent)
```

Лямбда AST · строки 140–145

```
139 Захват лямбды — [this]
141 Если (PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
143   Вызывает OnObjectModified(Object)
```

<a id="sym-79007"></a>

## UE::MLDeformer::FMLDeformerEditorModel::UpdateVertexAttributeNames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 153 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::UpdateVertexAttributeNames()
```

AST · строки 153–167

```
155 Объявляет — const TArray<FName> AttributeNames = Model->GetVertexAttributeNames();
158 Вызывает VertexAttributeNames.Reset()
159 Вызывает VertexAttributeNames.Reserve(AttributeNames.Num() + 1)
161 Объявляет — const FName DisabledName = FName(LOCTEXT("DisabledString", "Disabled").ToString());
162 Вызывает VertexAttributeNames.Emplace(MakeShared<FName>(DisabledName))
163 Цикл — for (int32 Index = 0; Index < AttributeNames.Num(); ++Index)
165   Вызывает VertexAttributeNames.Emplace(MakeShared<FName>(AttributeNames[Index]))
```

<a id="sym-79008"></a>

## UE::MLDeformer::FMLDeformerEditorModel::CreateSamplers

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 169 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::CreateSamplers()
```

AST · строки 169–187

```
172 Цикл — for (int32 Index = 0; Index < Samplers.Num(); ++Index)
174   Вызывает Samplers[Index].Reset()
176 Вызывает Samplers.Reset()
179 Объявляет — const int32 NumAnims = GetNumTrainingInputAnims();
180 Цикл — for (int32 AnimIndex = 0; AnimIndex < NumAnims; ++AnimIndex)
182   Объявляет — TSharedPtr<FMLDeformerSampler> Sampler = CreateSamplerObject();
183   Вызывает check(Sampler.IsValid())
184   Вызывает Sampler->Init(this, AnimIndex)
185   Вызывает Samplers.Add(Sampler)
```

<a id="sym-79009"></a>

## UE::MLDeformer::FMLDeformerEditorModel::OnObjectModified

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 189 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::OnObjectModified(UObject * Object)
```

AST · строки 189–202

```
191 Если (Model->GetSkeletalMesh() == Object || Model->GetInputInfo()->GetSkeletalMesh() == Object)
193   Вызывает UE_LOGF(LogMLDeformer, Display, "Detected a modification in skeletal mesh %ls, reinitializing inputs.", *Object->GetName())
194   Записывает в bNeedsAssetReinit значение true
197 Если (Model->GetVizSettings()->GetTestAnimSequence() == Object)
199   Вызывает UE_LOGF(LogMLDeformer, Display, "Detected a modification in test anim sequence %ls, reinitializing inputs.", *Object->GetName())
200   Записывает в bNeedsAssetReinit значение true
```

<a id="sym-79010"></a>

## UE::MLDeformer::FMLDeformerEditorModel::AddReferencedObjects

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 204 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами EditorInputInfo. Сам вызов записан как отдельная инструкция.

AST · строки 204–207

```
206 Вызывает Collector.AddReferencedObject(EditorInputInfo)
```

<a id="sym-79011"></a>

## UE::MLDeformer::FMLDeformerEditorModel::CopyBaseSettingsFromModel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 209 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::CopyBaseSettingsFromModel(const FMLDeformerEditorModel * SourceEditorModel)
```

AST · строки 209–270

```
211 Объявляет — UMLDeformerModel* SourceModel = SourceEditorModel->GetModel();
212 Если (SourceModel == nullptr)
214   Завершает вызов без значения
217 Объявляет — UMLDeformerModel* TargetModel = GetModel();
218 Вызывает check(TargetModel)
221 Вызывает TargetModel->SetSkeletalMesh(SourceModel->GetSkeletalMesh())
222 Вызывает TargetModel->SetAlignmentTransform(SourceModel->GetAlignmentTransform())
223 Вызывает TargetModel->SetTrainingFrameLimit(SourceModel->GetTrainingFrameLimit())
224 Если (TargetModel->DoesSupportBones())
226   Вызывает TargetModel->SetBoneIncludeList(SourceModel->GetBoneIncludeList())
228 Если (TargetModel->DoesSupportCurves())
230   Вызывает TargetModel->SetCurveIncludeList(SourceModel->GetCurveIncludeList())
234 Объявляет — const UMLDeformerVizSettings* SourceVizSettings = SourceModel->GetVizSettings();
235 Объявляет — UMLDeformerVizSettings* TargetVizSettings = TargetModel->GetVizSettings();
236 Вызывает check(TargetVizSettings)
237 Если (SourceVizSettings)
239   Вызывает TargetVizSettings->SetLabelHeight(SourceVizSettings->GetLabelHeight())
240   Вызывает TargetVizSettings->SetVisualizationMode(SourceVizSettings->GetVisualizationMode())
241   Вызывает TargetVizSettings->SetMeshSpacing(SourceVizSettings->GetMeshSpacing())
242   Вызывает TargetVizSettings->SetLabelScale(SourceVizSettings->GetLabelScale())
243   Вызывает TargetVizSettings->SetDrawLabels(SourceVizSettings->GetDrawLabels())
244   Вызывает TargetVizSettings->SetWeight(SourceVizSettings->GetWeight())
245   Вызывает TargetVizSettings->SetTestAnimSequence((UAnimSequence*)SourceVizSettings->GetTestAnimSequence())
246   Вызывает TargetVizSettings->SetTrainingFrameNumber(SourceVizSettings->GetTrainingFrameNumber())
247   Вызывает TargetVizSettings->SetTestingFrameNumber(SourceVizSettings->GetTestingFrameNumber())
248   Вызывает TargetVizSettings->SetAnimPlaySpeed(SourceVizSettings->GetAnimPlaySpeed())
249   Вызывает TargetVizSettings->SetDrawLinearSkinnedActor(SourceVizSettings->GetDrawLinearSkinnedActor())
250   Вызывает TargetVizSettings->SetDrawMLDeformedActor(SourceVizSettings->GetDrawMLDeformedActor())
251   Вызывает TargetVizSettings->SetDrawGroundTruthActor(SourceVizSettings->GetDrawGroundTruthActor())
252   Вызывает TargetVizSettings->SetDrawMLCompareActors(SourceVizSettings->GetDrawMLCompareActors())
253   Вызывает TargetVizSettings->SetDrawDebugActorBounds(SourceVizSettings->GetDrawDebugActorBounds())
254   Вызывает TargetVizSettings->SetDrawVertexDeltas(SourceVizSettings->GetDrawVertexDeltas())
255   Вызывает TargetVizSettings->SetXRayDeltas(SourceVizSettings->GetXRayDeltas())
256   Вызывает TargetVizSettings->SetHeatMapMax(SourceVizSettings->GetHeatMapMax())
257   Вызывает TargetVizSettings->SetGroundTruthLerp(SourceVizSettings->GetGroundTruthLerp())
258   Вызывает TargetVizSettings->SetShowHeatMap(SourceVizSettings->GetShowHeatMap())
259   Вызывает TargetVizSettings->SetHeatMapMode(SourceVizSettings->GetHeatMapMode())
260   Вызывает TargetVizSettings->SetDebugBoundsColor(SourceVizSettings->GetDebugBoundsColor())
261   Вызывает TargetVizSettings->SetCompareActors(SourceVizSettings->GetCompareActors())
266 Записывает в ActiveTrainingInputAnimIndex значение SourceEditorModel->GetActiveTrainingInputAnimIndex()
268 Вызывает TargetModel->UpdateMemoryUsage()
269 Вызывает UpdateMemoryUsage()
```

<a id="sym-79012"></a>

## UE::MLDeformer::FMLDeformerEditorModel::UpdateEditorInputInfo

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 272 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::UpdateEditorInputInfo()
```

Передаёт управление InitInputInfo с аргументами EditorInputInfo. Сам вызов записан как отдельная инструкция.

AST · строки 272–275

```
274 Вызывает InitInputInfo(EditorInputInfo)
```

<a id="sym-79013"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetWorld

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 277 · function

```
UWorld * UE::MLDeformer::FMLDeformerEditorModel::GetWorld() const
```

AST · строки 277–281

```
279 Вызывает check(Editor)
280 Возвращает Editor->GetPersonaToolkit()->GetPreviewScene()->GetWorld()
```

<a id="sym-79014"></a>

## UE::MLDeformer::FMLDeformerEditorModel::CreateTrainingLinearSkinnedActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 283 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::CreateTrainingLinearSkinnedActor(const TSharedRef<IPersonaPreviewScene> & InPersonaPreviewScene)
```

AST · строки 283–328

```
285 Объявляет — UWorld* World = InPersonaPreviewScene->GetWorld();
288 Объявляет — FActorSpawnParameters BaseSpawnParams;
289 Записывает в BaseSpawnParams.Name значение MakeUniqueObjectName(World, AActor::StaticClass(), "Train Base Actor")
290 Объявляет — AActor* Actor = World->SpawnActor<AActor>(AActor::StaticClass(), BaseSpawnParams);
291 Вызывает Actor->SetFlags(RF_Transient)
294 Объявляет — const FLinearColor BaseWireColor = FMLDeformerEditorStyle::Get().GetColor("MLDeformer.BaseMesh.WireframeColor");
295 Объявляет — UDebugSkelMeshComponent* SkelMeshComponent = NewObject<UDebugSkelMeshComponent>(Actor);
296 Вызывает SkelMeshComponent->SetWireframeMeshOverlayColor(BaseWireColor)
297 Вызывает SkelMeshComponent->SetVisibility(false)
298 Вызывает SkelMeshComponent->MarkRenderStateDirty()
302 Объявляет — USkeletalMesh* Mesh = Model->GetSkeletalMesh();
303 Вызывает SkelMeshComponent->SetSkeletalMesh(Mesh)
304 Вызывает SkelMeshComponent->RegisterComponent()
307 Вызывает InPersonaPreviewScene->SetActor(Actor)
308 Вызывает InPersonaPreviewScene->SetPreviewMeshComponent(SkelMeshComponent)
309 Вызывает InPersonaPreviewScene->SetAdditionalMeshesSelectable(false)
310 Вызывает InPersonaPreviewScene->SetPreviewMesh(Mesh)
311 Если (SkelMeshComponent->GetAnimInstance())
313   Вызывает SkelMeshComponent->GetAnimInstance()->GetRequiredBones().SetUseRAWData(true)
317 Объявляет — const FLinearColor LabelColor = FMLDeformerEditorStyle::Get().GetColor("MLDeformer.BaseMesh.LabelColor");
318 Объявляет — FMLDeformerEditorActor::FConstructSettings Settings;
319 Записывает в Settings.Actor значение Actor
320 Записывает в Settings.TypeID значение ActorID_Train_Base
321 Записывает в Settings.LabelColor значение LabelColor
322 Записывает в Settings.LabelText значение LOCTEXT("TrainBaseActorLabelText", "Training Base")
323 Записывает в Settings.bIsTrainingActor значение true
324 Объявляет — FMLDeformerEditorActor* EditorActor = CreateEditorActor(Settings);
325 Вызывает EditorActor->SetSkeletalMeshComponent(SkelMeshComponent)
326 Вызывает EditorActor->SetMeshOffsetFactor(0.0f)
327 Вызывает EditorActors.Add(EditorActor)
```

<a id="sym-79015"></a>

## UE::MLDeformer::FMLDeformerEditorModel::CreateTestLinearSkinnedActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 330 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::CreateTestLinearSkinnedActor(UWorld * World)
```

AST · строки 330–362

```
332 Объявляет — FActorSpawnParameters SpawnParams;
333 Записывает в SpawnParams.Name значение MakeUniqueObjectName(World, AActor::StaticClass(), "Test Linear Skinned Actor")
334 Объявляет — AActor* Actor = World->SpawnActor<AActor>(AActor::StaticClass(), FTransform::Identity, SpawnParams);
335 Вызывает Actor->SetFlags(RF_Transient)
337 Объявляет — const FLinearColor BaseWireColor = FMLDeformerEditorStyle::Get().GetColor("MLDeformer.BaseMesh.WireframeColor");
338 Объявляет — UDebugSkelMeshComponent* SkelMeshComponent = NewObject<UDebugSkelMeshComponent>(Actor);
339 Вызывает SkelMeshComponent->SetWireframeMeshOverlayColor(BaseWireColor)
340 Вызывает SkelMeshComponent->SetSkeletalMesh(Model->GetSkeletalMesh())
341 Вызывает SkelMeshComponent->RegisterComponent()
342 Вызывает SkelMeshComponent->SetVisibility(false)
343 Вызывает SkelMeshComponent->MarkRenderStateDirty()
344 Вызывает Actor->SetRootComponent(SkelMeshComponent)
345 Если (SkelMeshComponent->GetAnimInstance())
347   Вызывает SkelMeshComponent->GetAnimInstance()->GetRequiredBones().SetUseRAWData(true)
351 Объявляет — const FLinearColor LabelColor = FMLDeformerEditorStyle::Get().GetColor("MLDeformer.BaseMesh.LabelColor");
352 Объявляет — FMLDeformerEditorActor::FConstructSettings Settings;
353 Записывает в Settings.Actor значение Actor
354 Записывает в Settings.TypeID значение ActorID_Test_Base
355 Записывает в Settings.LabelColor значение LabelColor
356 Записывает в Settings.LabelText значение LOCTEXT("TestBaseActorLabelText", "Linear Skinned")
357 Записывает в Settings.bIsTrainingActor значение false
358 Объявляет — FMLDeformerEditorActor* EditorActor = CreateEditorActor(Settings);
359 Вызывает EditorActor->SetSkeletalMeshComponent(SkelMeshComponent)
360 Вызывает EditorActor->SetMeshOffsetFactor(0.0f)
361 Вызывает EditorActors.Add(EditorActor)
```

<a id="sym-79016"></a>

## UE::MLDeformer::FMLDeformerEditorModel::CreateTestMLDeformedActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 364 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::CreateTestMLDeformedActor(UWorld * World)
```

AST · строки 364–407

```
367 Объявляет — FActorSpawnParameters SpawnParams;
368 Записывает в SpawnParams.Name значение MakeUniqueObjectName(World, AActor::StaticClass(), "Test ML Deformed")
369 Объявляет — AActor* Actor = World->SpawnActor<AActor>(SpawnParams);
370 Вызывает Actor->SetFlags(RF_Transient)
373 Объявляет — const FLinearColor MLDeformedWireColor = FMLDeformerEditorStyle::Get().GetColor("MLDeformer.MLDeformedMesh.WireframeColor");
374 Объявляет — UDebugSkelMeshComponent* SkelMeshComponent = NewObject<UDebugSkelMeshComponent>(Actor);
375 Вызывает SkelMeshComponent->SetSkeletalMesh(Model->GetSkeletalMesh())
376 Вызывает Actor->SetRootComponent(SkelMeshComponent)
377 Вызывает SkelMeshComponent->RegisterComponent()
378 Вызывает SkelMeshComponent->SetWireframeMeshOverlayColor(MLDeformedWireColor)
379 Вызывает SkelMeshComponent->SetVisibility(false)
380 Вызывает SkelMeshComponent->MarkRenderStateDirty()
381 Если (SkelMeshComponent->GetAnimInstance())
383   Вызывает SkelMeshComponent->GetAnimInstance()->GetRequiredBones().SetUseRAWData(true)
387 Объявляет — UMLDeformerAsset* DeformerAsset = Model->GetDeformerAsset();
388 Объявляет — UMLDeformerComponent* MLDeformerComponent = NewObject<UMLDeformerComponent>(Actor);
389 Вызывает MLDeformerComponent->SetSuppressMeshDeformerLogWarnings(true)
390 Вызывает MLDeformerComponent->SetDeformerAsset(DeformerAsset)
391 Вызывает MLDeformerComponent->RegisterComponent()
392 Вызывает MLDeformerComponent->SetupComponent(DeformerAsset, SkelMeshComponent)
395 Объявляет — const FLinearColor LabelColor = FMLDeformerEditorStyle::Get().GetColor("MLDeformer.MLDeformedMesh.LabelColor");
396 Объявляет — FMLDeformerEditorActor::FConstructSettings Settings;
397 Записывает в Settings.Actor значение Actor
398 Записывает в Settings.TypeID значение ActorID_Test_MLDeformed
399 Записывает в Settings.LabelColor значение LabelColor
400 Записывает в Settings.LabelText значение LOCTEXT("TestMLDeformedActorLabelText", "ML Deformed")
401 Записывает в Settings.bIsTrainingActor значение false
402 Объявляет — FMLDeformerEditorActor* EditorActor = CreateEditorActor(Settings);
403 Вызывает EditorActor->SetSkeletalMeshComponent(SkelMeshComponent)
404 Вызывает EditorActor->SetMLDeformerComponent(MLDeformerComponent)
405 Вызывает EditorActor->SetMeshOffsetFactor(1.0f)
406 Вызывает EditorActors.Add(EditorActor)
```

<a id="sym-79017"></a>

## UE::MLDeformer::FMLDeformerEditorModel::CreateTestCompareActors

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 409 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::CreateTestCompareActors(UWorld * World)
```

AST · строки 409–464

```
411 Объявляет — const FLinearColor MLDeformedWireColor = FMLDeformerEditorStyle::Get().GetColor("MLDeformer.MLCompareMesh.WireframeColor");
412 Объявляет — USkeletalMesh* SkelMesh = Model->GetSkeletalMesh();
414 Объявляет — const TArray<FMLDeformerCompareActor>& CompareActors = Model->GetVizSettings()->GetCompareActors();
415 Цикл — for (int32 ActorIndex = 0; ActorIndex < CompareActors.Num(); ++ActorIndex)
417   Объявляет — const FMLDeformerCompareActor& CompareActor = CompareActors[ActorIndex];
420   Объявляет — FActorSpawnParameters SpawnParams;
421   Записывает в SpawnParams.Name значение MakeUniqueObjectName(World, AActor::StaticClass(), "Test Compare Actor")
422   Объявляет — AActor* Actor = World->SpawnActor<AActor>(SpawnParams);
423   Вызывает Actor->SetFlags(RF_Transient)
426   Объявляет — UDebugSkelMeshComponent* SkelMeshComponent = NewObject<UDebugSkelMeshComponent>(Actor);
427   Объявляет — UMLDeformerAsset* DeformerAsset = CompareActor.DeformerAsset.LoadSynchronous();
428   Если (!IsCompatibleDeformer(DeformerAsset))
430     Записывает в SkelMesh значение nullptr
432   Вызывает SkelMeshComponent->SetSkeletalMesh(SkelMesh)
433   Вызывает Actor->SetRootComponent(SkelMeshComponent)
434   Вызывает SkelMeshComponent->RegisterComponent()
435   Вызывает SkelMeshComponent->SetWireframeMeshOverlayColor(MLDeformedWireColor)
436   Вызывает SkelMeshComponent->SetVisibility(false)
437   Вызывает SkelMeshComponent->MarkRenderStateDirty()
440   Объявляет — UMLDeformerAsset* FinalDeformerAsset = IsCompatibleDeformer(DeformerAsset) ? DeformerAsset : nullptr;
441   Объявляет — UMLDeformerComponent* MLDeformerComponent = NewObject<UMLDeformerComponent>(Actor);
442   Вызывает MLDeformerComponent->SetSuppressMeshDeformerLogWarnings(true)
443   Вызывает MLDeformerComponent->SetDeformerAsset(FinalDeformerAsset)
444   Вызывает MLDeformerComponent->RegisterComponent()
445   Вызывает MLDeformerComponent->SetupComponent(FinalDeformerAsset, SkelMeshComponent)
448   Объявляет — const FLinearColor LabelColor = FMLDeformerEditorStyle::Get().GetColor("MLDeformer.MLCompareMesh.LabelColor");
449   Объявляет — FMLDeformerEditorActor::FConstructSettings Settings;
450   Записывает в Settings.Actor значение Actor
451   Записывает в Settings.TypeID значение ActorID_Test_Compare
452   Записывает в Settings.LabelColor значение LabelColor
453   Записывает в Settings.LabelText значение LOCTEXT("TestCompareActorLabelText", "ML Compare")
454   Записывает в Settings.bIsTrainingActor значение false
455   Записывает в Settings.ActorTypeInstanceIndex значение ActorIndex
456   Объявляет — FMLDeformerEditorActor* EditorActor = CreateEditorActor(Settings);
457   Вызывает EditorActor->SetSkeletalMeshComponent(SkelMeshComponent)
458   Вызывает EditorActor->SetMLDeformerComponent(MLDeformerComponent)
459   Вызывает EditorActor->SetMeshOffsetFactor(2.0f + static_cast<float>(ActorIndex))
460   Вызывает EditorActors.Add(EditorActor)
463 Вызывает UpdateCompareActorLabels()
```

<a id="sym-79018"></a>

## UE::MLDeformer::FMLDeformerEditorModel::CreateActors

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 466 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::CreateActors(const TSharedRef<IPersonaPreviewScene> & InPersonaPreviewScene)
```

AST · строки 466–477

```
468 Объявляет — UWorld* World = InPersonaPreviewScene->GetWorld();
469 Вызывает CreateTrainingLinearSkinnedActor(InPersonaPreviewScene)
470 Вызывает CreateTestLinearSkinnedActor(World)
471 Вызывает CreateTestMLDeformedActor(World)
472 Вызывает CreateTrainingGroundTruthActor(World)
473 Вызывает CreateTestGroundTruthActor(World)
474 Вызывает CreateTestCompareActors(World)
476 Вызывает UpdateMeshOffsetFactors()
```

<a id="sym-79019"></a>

## UE::MLDeformer::FMLDeformerEditorModel::CalcNumValidCompareActorsPriorTo

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 479 · function

```
int32 UE::MLDeformer::FMLDeformerEditorModel::CalcNumValidCompareActorsPriorTo(int32 CompareActorIndex) const
```

AST · строки 479–498

```
481 Объявляет — int Result = 0;
483 Объявляет — const TArray<FMLDeformerCompareActor>& CompareActors = Model->GetVizSettings()->GetCompareActors();
484 Цикл — for (int32 CompareInstanceIndex = 0; CompareInstanceIndex < CompareActors.Num(); ++CompareInstanceIndex)
486   Если (CompareInstanceIndex < CompareActorIndex)
488     Объявляет — const FMLDeformerCompareActor& CompareActor = CompareActors[CompareInstanceIndex];
489     Объявляет — UMLDeformerAsset* CompareDeformerAsset = CompareActor.DeformerAsset.LoadSynchronous();
490     Если (IsCompatibleDeformer(CompareDeformerAsset))
492       Операция — Result++
497 Возвращает Result
```

<a id="sym-79020"></a>

## UE::MLDeformer::FMLDeformerEditorModel::IsAnimIndexValid

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 500 · function

```
bool UE::MLDeformer::FMLDeformerEditorModel::IsAnimIndexValid(int32 AnimIndex) const
```

AST · строки 500–503

```
502 Возвращает FMath::IsWithinInclusive<int32>(AnimIndex, 0, GetNumTrainingInputAnims())
```

<a id="sym-79021"></a>

## UE::MLDeformer::FMLDeformerEditorModel::UpdateLODMappings

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 505 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::UpdateLODMappings()
```

AST · строки 505–572

```
507 Вызывает LODMappings.Reset()
509 Объявляет — const USkeletalMesh* SkelMesh = Model->GetSkeletalMesh();
510 Если (!SkelMesh || !SkelMesh->GetImportedModel())
512   Завершает вызов без значения
516 Объявляет — const FSkeletalMeshModel* ImportedModel = SkelMesh->GetImportedModel();
517 Объявляет — int32 NumLODLevels = SkelMesh->GetLODNum();
518 Если (ImportedModel->LODModels.Num() != NumLODLevels)
520   Завершает вызов без значения
522 Записывает в NumLODLevels значение FMath::Min(NumLODLevels, Model->GetMaxNumLODs())
524 Объявляет — const double StartTime = FPlatformTime::Seconds();
526 Объявляет — TArray<FSoftSkinVertex> VertexPositionsLODZero;
527 Вызывает ImportedModel->LODModels[0].GetVertices(VertexPositionsLODZero)
532 Объявляет — FMLDeformerOctree Octree;
533 Вызывает Octree.Build(VertexPositionsLODZero, /*MaxVertsPerOctreeNode*/300, /*MaxSplitHierarchyDepth*/6)
537 Вызывает LODMappings.SetNum(NumLODLevels)
538 Цикл — for (int32 LodLevel = 1; LodLevel < NumLODLevels; ++LodLevel)
540   Объявляет — FLODInfo& LodInfo = LODMappings[LodLevel];
543   Объявляет — TArray<FSoftSkinVertex> VertexPositions;
544   Вызывает ImportedModel->LODModels[LodLevel].GetVertices(VertexPositions)
545   Объявляет — const int32 NumVerts = ImportedModel->LODModels[LodLevel].NumVertices;
546   Вызывает LodInfo.VtxMappingToLODZero.SetNum(NumVerts)
549   Объявляет — const int32 BatchSize = 100;
550   Объявляет — const int32 NumBatches = (NumVerts / BatchSize) + 1;
551   Вызывает ParallelFor(NumBatches, [&LodInfo, &Octree, &VertexPositions, NumVerts](int32 BatchIndex) { // Make sure we don't go past the last vertex. const int32 StartVertex = BatchIndex * BatchSize; if (StartVertex >= NumVerts) { return; } // Process all vertices inside this batch. const int32 NumVertsInBatch = (StartVertex + BatchSize) < NumVerts ? BatchSize : FMath::Max(NumVerts - StartVertex, 0); for (int32 VertexIndex = StartVertex; VertexIndex < StartVertex + NumVertsInBatch; ++VertexIndex) { // Find the best vertex index in LOD 0. LodInfo.VtxMappingToLODZero[VertexIndex] = Octree.FindClosestMeshVertexIndex((FVector)VertexPositions[VertexIndex].Position, 0.1); } })
570 Объявляет — const double TotalTime = FPlatformTime::Seconds() - StartTime;
571 Вызывает UE_LOGF(LogMLDeformer, Display, "Finished Updating ML Deformer LOD mappings in %.2f seconds", TotalTime)
```

<a id="sym-79022"></a>

## UE::MLDeformer::FMLDeformerEditorModel::UpdateLODMappings::__anonfc74cedc0202

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 552 · function

```
UE::MLDeformer::FMLDeformerEditorModel::UpdateLODMappings::__anonfc74cedc0202(int32 BatchIndex)
```

Лямбда AST · строки 552–567

```
551 Захват лямбды — [&LodInfo, &Octree, &VertexPositions, NumVerts]
554 Объявляет — const int32 StartVertex = BatchIndex * BatchSize;
555 Если (StartVertex >= NumVerts)
557   Завершает вызов без значения
561 Объявляет — const int32 NumVertsInBatch = (StartVertex + BatchSize) < NumVerts ? BatchSize : FMath::Max(NumVerts - StartVertex, 0);
562 Цикл — for (int32 VertexIndex = StartVertex; VertexIndex < StartVertex + NumVertsInBatch; ++VertexIndex)
565   Записывает в LodInfo.VtxMappingToLODZero[VertexIndex] значение Octree.FindClosestMeshVertexIndex((FVector)VertexPositions[VertexIndex].Position, 0.1)
```

<a id="sym-79023"></a>

## UE::MLDeformer::FMLDeformerEditorModel::UpdateMeshOffsetFactors

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 574 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::UpdateMeshOffsetFactors()
```

AST · строки 574–615

```
576 Объявляет — const bool bIsDebugging = (GetEditor()->GetDebugActor() != nullptr);
579 Перебор — for (FMLDeformerEditorActor* EditorActor : EditorActors)
581   Если (EditorActor == nullptr)
583     Переходит к следующей итерации — continue;
586   Если (EditorActor->IsGroundTruthActor())
594     Объявляет — float MeshOffsetFactor = 1.0f;
595     Если (EditorActor->IsTestActor())
597       Записывает в MeshOffsetFactor значение 2.0f
599       Если (Model->GetVizSettings()->GetDrawMLCompareActors() && !bIsDebugging)
601         Объявляет — const TArray<FMLDeformerCompareActor>& CompareActors = Model->GetVizSettings()->GetCompareActors();
602         Объявляет — const int32 NumValidCompareActors = static_cast<float>(CalcNumValidCompareActorsPriorTo(CompareActors.Num()));
603         Обновляет MeshOffsetFactor операцией += с static_cast<float>(NumValidCompareActors)
607     Вызывает EditorActor->SetMeshOffsetFactor(MeshOffsetFactor)
609   Иначе
609     Если (EditorActor->GetTypeID() == ActorID_Test_Compare)
611       Объявляет — const int32 NumValidCompareActorsBefore = static_cast<float>(CalcNumValidCompareActorsPriorTo(EditorActor->GetActorTypeInstanceIndex()));
612       Вызывает EditorActor->SetMeshOffsetFactor(2.0f + static_cast<float>(NumValidCompareActorsBefore))
```

<a id="sym-79024"></a>

## UE::MLDeformer::FMLDeformerEditorModel::ClearWorld

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 617 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::ClearWorld()
```

AST · строки 617–640

```
620 Объявляет — TArray<AActor*> ActorsToDestroy;
621 Вызывает ActorsToDestroy.Reserve(EditorActors.Num())
622 Объявляет — TSharedRef<IPersonaPreviewScene> PreviewScene = Editor->GetPersonaToolkit()->GetPreviewScene();
623 Объявляет — UWorld* World = PreviewScene->GetWorld();
624 Перебор — for (FMLDeformerEditorActor* EditorActor : EditorActors)
626   Если (EditorActor)
628     Вызывает ActorsToDestroy.Add(EditorActor->GetActor())
633 Вызывает DeleteEditorActors()
635 Перебор — for (AActor* Actor : ActorsToDestroy)
637   Вызывает World->EditorDestroyActor(Actor, true)
638   Вызывает Actor->Destroy()
```

<a id="sym-79025"></a>

## UE::MLDeformer::FMLDeformerEditorModel::IsCompatibleDeformer

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 642 · function

```
bool UE::MLDeformer::FMLDeformerEditorModel::IsCompatibleDeformer(UMLDeformerAsset * Deformer) const
```

AST · строки 642–656

```
644 Если (Deformer == nullptr)
646   Возвращает false
649 Объявляет — UMLDeformerModel* CompareModel = Deformer->GetModel();
650 Если (CompareModel->GetInputInfo()->GetSkeletalMesh() != Model->GetSkeletalMesh())
652   Возвращает false
655 Возвращает true
```

<a id="sym-79026"></a>

## UE::MLDeformer::FMLDeformerEditorModel::ClearPersonaPreviewScene

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 658 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::ClearPersonaPreviewScene()
```

AST · строки 658–683

```
660 Объявляет — TSharedRef<IPersonaPreviewScene> PreviewScene = Editor->GetPersonaToolkit()->GetPreviewScene();
661 Объявляет — UWorld* World = PreviewScene->GetWorld();
663 Вызывает PreviewScene->DeselectAll()
665 Если (GetEditor()->GetEditorModeManager().GetSelectedComponents())
667   Вызывает GetEditor()->GetEditorModeManager().GetSelectedComponents()->DeselectAll()
670 Перебор — for (FMLDeformerEditorActor* EditorActor : EditorActors)
672   Объявляет — USkeletalMeshComponent* SkelMeshComponent = EditorActor->GetSkeletalMeshComponent();
673   Если (SkelMeshComponent)
675     Вызывает PreviewScene->RemoveComponent(SkelMeshComponent)
679 Вызывает PreviewScene->SetPreviewAnimationAsset(nullptr)
680 Вызывает PreviewScene->SetPreviewMesh(nullptr)
681 Вызывает PreviewScene->SetPreviewMeshComponent(nullptr)
682 Вызывает PreviewScene->SetActor(nullptr)
```

<a id="sym-79027"></a>

## UE::MLDeformer::FMLDeformerEditorModel::ClearWorldAndPersonaPreviewScene

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 685 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::ClearWorldAndPersonaPreviewScene()
```

AST · строки 685–689

```
687 Вызывает ClearPersonaPreviewScene()
688 Вызывает ClearWorld()
```

<a id="sym-79028"></a>

## UE::MLDeformer::FMLDeformerEditorModel::CreateEditorActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 691 · function

```
FMLDeformerEditorActor * UE::MLDeformer::FMLDeformerEditorModel::CreateEditorActor(const FMLDeformerEditorActor::FConstructSettings & Settings) const
```

AST · строки 691–694

```
693 Возвращает new FMLDeformerEditorActor(Settings)
```

<a id="sym-79029"></a>

## UE::MLDeformer::FMLDeformerEditorModel::DeleteEditorActors

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 696 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::DeleteEditorActors()
```

AST · строки 696–703

```
698 Перебор — for (FMLDeformerEditorActor* EditorActor : EditorActors)
700   Операция — delete EditorActor
702 Вызывает EditorActors.Empty()
```

<a id="sym-79030"></a>

## UE::MLDeformer::FMLDeformerEditorModel::SetTimelineAnimNames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 705 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::SetTimelineAnimNames(const TArray<TSharedPtr<FMLDeformerTrainingInputAnimName>> & AnimNames)
```

AST · строки 705–712

```
707 Объявляет — SMLDeformerTimeline* Timeline = GetEditor()->GetTimeSlider();
708 Если (Timeline)
710   Вызывает Timeline->SetTrainingAnimNames(AnimNames)
```

<a id="sym-79031"></a>

## UE::MLDeformer::FMLDeformerEditorModel::FindEditorActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 714 · function

```
FMLDeformerEditorActor * UE::MLDeformer::FMLDeformerEditorModel::FindEditorActor(int32 ActorTypeID) const
```

AST · строки 714–725

```
716 Перебор — for (FMLDeformerEditorActor* EditorActor : EditorActors)
718   Если (EditorActor && EditorActor->GetTypeID() == ActorTypeID)
720     Возвращает EditorActor
724 Возвращает nullptr
```

<a id="sym-79032"></a>

## UE::MLDeformer::FMLDeformerEditorModel::Tick

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 727 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

AST · строки 727–780

```
729 Если (bNeedsAssetReinit)
731   Вызывает TriggerInputAssetChanged()
732   Вызывает UpdateLODMappings()
733   Вызывает Model->InitVertexMap()
734   Вызывает Model->InitGPUData()
735   Записывает в bNeedsAssetReinit значение false
739 Перебор — for (FMLDeformerEditorActor* Actor : EditorActors)
741   Если (Actor && Actor->GetSkeletalMeshComponent())
743     Объявляет — USkeletalMeshComponent* SkelMeshComp = Actor->GetSkeletalMeshComponent();
744     Если (SkelMeshComp->GetAnimInstance())
746       Вызывает SkelMeshComp->GetAnimInstance()->GetRequiredBones().SetUseRAWData(true)
751 Вызывает UpdateMeshOffsetFactors()
752 Вызывает UpdateActorTransforms()
753 Вызывает UpdateLabels()
754 Вызывает UpdateActorLODs()
755 Вызывает ApplyDebugActorTransforms()
758 Вызывает DrawPIEDebugActors()
762 Если (GEditor->GetPIEViewport() && GetEditor()->GetViewport().IsValid())
764   Если (Model->GetVizSettings()->GetDrawDebugActorBounds() || IsValid(GetEditor()->GetDebugActor()))
766     Записывает в GetEditor()->GetViewport()->GetViewportClient().bNeedsRedraw значение true
771 Перебор — for (FMLDeformerEditorActor* EditorActor : EditorActors)
773   Если (EditorActor && EditorActor->GetMLDeformerComponent())
775     Объявляет — const UMLDeformerVizSettings* VizSettings = Model->GetVizSettings();
776     Объявляет — UMLDeformerComponent* DeformerComponent = EditorActor->GetMLDeformerComponent();
777     Вызывает DeformerComponent->SetWeight(VizSettings->GetWeight())
```

<a id="sym-79033"></a>

## UE::MLDeformer::FMLDeformerEditorModel::UpdateLabels

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 782 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::UpdateLabels()
```

AST · строки 782–826

```
784 Объявляет — const UMLDeformerVizSettings* VizSettings = Model->GetVizSettings();
785 Объявляет — const bool bDrawTrainingActors = (VizSettings->GetVisualizationMode() == EMLDeformerVizMode::TrainingData);
786 Объявляет — const bool bDrawTestActors = (VizSettings->GetVisualizationMode() == EMLDeformerVizMode::TestData);
788 Перебор — for (FMLDeformerEditorActor* EditorActor : EditorActors)
790   Если (EditorActor == nullptr)
792     Переходит к следующей итерации — continue;
795   Объявляет — UTextRenderComponent* LabelComponent = EditorActor->GetLabelComponent();
796   Если (LabelComponent == nullptr)
798     Переходит к следующей итерации — continue;
801   Если (VizSettings->GetDrawLabels())
803     Объявляет — const AActor* Actor = EditorActor->GetActor();
804     Объявляет — const FVector ActorLocation = Actor->GetActorLocation();
805     Объявляет — const FVector AlignmentOffset = EditorActor->IsGroundTruthActor() ? Model->GetAlignmentTransform().GetTranslation() : FVector::ZeroVector;
807     Вызывает LabelComponent->SetRelativeLocation(ActorLocation + FVector(0.0f, 0.0f, VizSettings->GetLabelHeight()) - AlignmentOffset)
808     Вызывает LabelComponent->SetRelativeRotation(FQuat(FVector(0.0f, 0.0f, 1.0f), FMath::DegreesToRadians(90.0f)))
809     Вызывает LabelComponent->SetRelativeScale3D(FVector(VizSettings->GetLabelScale() * 0.3f))
812     Объявляет — const bool bLabelIsVisible = ((bDrawTrainingActors && EditorActor->IsTrainingActor()) || (bDrawTestActors && EditorActor->IsTestActor())) && EditorActor->IsVisible();
813     Вызывает LabelComponent->SetVisibility(bLabelIsVisible)
816     Если (EditorActor->GetTypeID() == ActorID_Test_GroundTruth && !VizSettings->HasTestGroundTruth())
818       Вызывает LabelComponent->SetVisibility(false)
821   Иначе
823     Вызывает LabelComponent->SetVisibility(false)
```

<a id="sym-79034"></a>

## UE::MLDeformer::FMLDeformerEditorModel::UpdateActorTransforms

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 828 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::UpdateActorTransforms()
```

AST · строки 828–840

```
830 Объявляет — const FVector MeshSpacingVector = Model->GetVizSettings()->GetMeshSpacingOffsetVector();
831 Перебор — for (FMLDeformerEditorActor* EditorActor : EditorActors)
833   Если (EditorActor)
835     Объявляет — FTransform Transform = EditorActor->IsGroundTruthActor() ? Model->GetAlignmentTransform() : FTransform::Identity;
836     Вызывает Transform.AddToTranslation(MeshSpacingVector * EditorActor->GetMeshOffsetFactor())
837     Вызывает EditorActor->GetActor()->SetActorTransform(Transform)
```

<a id="sym-79035"></a>

## UE::MLDeformer::FMLDeformerEditorModel::UpdateActorVisibility

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 842 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::UpdateActorVisibility()
```

AST · строки 842–878

```
844 Объявляет — const UMLDeformerVizSettings* VizSettings = Model->GetVizSettings();
845 Объявляет — const bool bShowTrainingData = (VizSettings->GetVisualizationMode() == EMLDeformerVizMode::TrainingData);
846 Объявляет — const bool bShowTestData = (VizSettings->GetVisualizationMode() == EMLDeformerVizMode::TestData);
847 Объявляет — const bool bIsDebugging = (GetEditor()->GetDebugActor() != nullptr);
848 Объявляет — const bool bInDefaultMode = GetEditor()->IsDefaultModeActive();
850 Перебор — for (FMLDeformerEditorActor* EditorActor : EditorActors)
852   Если (EditorActor)
854     Объявляет — bool bIsVisible = (EditorActor->IsTestActor() && bShowTestData) || (EditorActor->IsTrainingActor() && bShowTrainingData);
855     Если (EditorActor->GetTypeID() == ActorID_Test_Base)
857       Обновляет bIsVisible операцией &= с VizSettings->GetDrawLinearSkinnedActor()
859     Иначе
859       Если (EditorActor->GetTypeID() == ActorID_Test_MLDeformed)
861         Обновляет bIsVisible операцией &= с VizSettings->GetDrawMLDeformedActor()
863       Иначе
863         Если (EditorActor->GetTypeID() == ActorID_Test_GroundTruth)
865           Обновляет bIsVisible операцией &= с VizSettings->GetDrawGroundTruthActor() && !bIsDebugging
867         Иначе
867           Если (EditorActor->GetTypeID() == ActorID_Test_Compare)
869             Обновляет bIsVisible операцией &= с VizSettings->GetDrawMLCompareActors() && !bIsDebugging
872     Обновляет bIsVisible операцией &= с EditorActor->HasVisualMesh()
873     Обновляет bIsVisible операцией &= с bInDefaultMode
875     Вызывает EditorActor->SetVisibility(bIsVisible)
```

<a id="sym-79036"></a>

## UE::MLDeformer::FMLDeformerEditorModel::ChangeSkeletalMeshOnComponent

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 880 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::ChangeSkeletalMeshOnComponent(USkeletalMeshComponent * SkelMeshComponent,USkeletalMesh * Mesh)
```

AST · строки 880–900

```
882 Если (Mesh != SkelMeshComponent->GetSkeletalMeshAsset())
885   Вызывает SkelMeshComponent->SetSkeletalMesh(Mesh)
886   Объявляет — FPropertyChangedEvent SkelMeshChangedEvent(USkeletalMeshComponent::StaticClass()->FindPropertyByName(TEXT("SkeletalMeshAsset")));
887   Вызывает SkelMeshComponent->PostEditChangeProperty(SkelMeshChangedEvent)
889   Если (Mesh)
892     Объявляет — const TArray<FSkeletalMaterial>& Materials = Mesh->GetMaterials();
893     Цикл — for (int32 MaterialIndex = 0; MaterialIndex < Materials.Num(); ++MaterialIndex)
895       Вызывает SkelMeshComponent->SetMaterial(MaterialIndex, Materials[MaterialIndex].MaterialInterface)
897     Вызывает SkelMeshComponent->MarkRenderStateDirty()
```

<a id="sym-79037"></a>

## UE::MLDeformer::FMLDeformerEditorModel::OnInputAssetsChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 902 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::OnInputAssetsChanged()
```

AST · строки 902–988

```
905 Объявляет — UMLDeformerVizSettings* VizSettings = Model->GetVizSettings();
906 Объявляет — UAnimSequence* TestAnimSequence = VizSettings->GetTestAnimSequence();
907 Объявляет — const float TestAnimSpeed = VizSettings->GetAnimPlaySpeed();
909 Объявляет — const FMLDeformerEditorActor* TrainBaseActor = FindEditorActor(ActorID_Train_Base);
910 Объявляет — UDebugSkelMeshComponent* SkeletalMeshComponent = TrainBaseActor ? TrainBaseActor->GetSkeletalMeshComponent() : nullptr;
911 Если (SkeletalMeshComponent)
913   Вызывает ChangeSkeletalMeshOnComponent(SkeletalMeshComponent, Model->GetSkeletalMesh())
914   Если (GetEditor()->GetPersonaToolkitPointer())
916     Вызывает GetEditor()->GetPersonaToolkit()->GetPreviewScene()->SetPreviewMesh(Model->GetSkeletalMesh())
918   Объявляет — UAnimSequence* TrainingAnimSequence = GetActiveTrainingInputAnimSequence();
919   Вызывает SkeletalMeshComponent->SetAnimationMode(EAnimationMode::AnimationSingleNode)
920   Объявляет — const float CurrentPlayTime = SkeletalMeshComponent->GetPosition();
921   Вызывает SkeletalMeshComponent->SetAnimation(TrainingAnimSequence)
922   Вызывает SkeletalMeshComponent->SetPosition(CurrentPlayTime)
923   Вызывает SkeletalMeshComponent->SetPlayRate(TestAnimSpeed)
924   Вызывает SkeletalMeshComponent->Play(true)
925   Если (SkeletalMeshComponent->GetAnimInstance())
927     Вызывает SkeletalMeshComponent->GetAnimInstance()->GetRequiredBones().SetUseRAWData(true)
932 Объявляет — const FMLDeformerEditorActor* TestBaseActor = FindEditorActor(ActorID_Test_Base);
933 Записывает в SkeletalMeshComponent значение TestBaseActor ? TestBaseActor->GetSkeletalMeshComponent() : nullptr
934 Если (SkeletalMeshComponent)
936   Вызывает ChangeSkeletalMeshOnComponent(SkeletalMeshComponent, Model->GetSkeletalMesh())
937   Вызывает SkeletalMeshComponent->SetAnimationMode(EAnimationMode::AnimationSingleNode)
938   Объявляет — const float CurrentPlayTime = SkeletalMeshComponent->GetPosition();
939   Вызывает SkeletalMeshComponent->SetAnimation(TestAnimSequence)
940   Вызывает SkeletalMeshComponent->SetPosition(CurrentPlayTime)
941   Вызывает SkeletalMeshComponent->SetPlayRate(TestAnimSpeed)
942   Вызывает SkeletalMeshComponent->Play(true)
946 Объявляет — const FMLDeformerEditorActor* TestMLActor = FindEditorActor(ActorID_Test_MLDeformed);
947 Записывает в SkeletalMeshComponent значение TestMLActor ? TestMLActor->GetSkeletalMeshComponent() : nullptr
948 Если (SkeletalMeshComponent)
950   Вызывает ChangeSkeletalMeshOnComponent(SkeletalMeshComponent, Model->GetSkeletalMesh())
951   Вызывает SkeletalMeshComponent->SetAnimationMode(EAnimationMode::AnimationSingleNode)
952   Объявляет — const float CurrentPlayTime = SkeletalMeshComponent->GetPosition();
953   Вызывает SkeletalMeshComponent->SetAnimation(TestAnimSequence)
954   Вызывает SkeletalMeshComponent->SetPosition(CurrentPlayTime)
955   Вызывает SkeletalMeshComponent->SetPlayRate(TestAnimSpeed)
956   Вызывает SkeletalMeshComponent->Play(true)
957   Вызывает UpdateStepInterpolationMode()
961 Перебор — for (FMLDeformerEditorActor* EditorActor : EditorActors)
963   Если (EditorActor->GetTypeID() != ActorID_Test_Compare)
965     Переходит к следующей итерации — continue;
968   Записывает в SkeletalMeshComponent значение EditorActor->GetSkeletalMeshComponent()
969   Если (SkeletalMeshComponent)
971     Объявляет — USkeletalMesh* CompareSkelMesh = Model->GetSkeletalMesh();
972     Объявляет — const int32 InstanceIndex = EditorActor->GetActorTypeInstanceIndex();
973     Объявляет — const FMLDeformerCompareActor& CompareActor = VizSettings->GetCompareActors()[InstanceIndex];
974     Объявляет — UMLDeformerAsset* DeformerAsset = CompareActor.DeformerAsset.LoadSynchronous();
975     Если (!IsCompatibleDeformer(DeformerAsset))
977       Записывает в CompareSkelMesh значение nullptr
979     Вызывает SkeletalMeshComponent->SetSkeletalMesh(CompareSkelMesh)
980     Вызывает SkeletalMeshComponent->SetAnimationMode(EAnimationMode::AnimationSingleNode)
981     Объявляет — const float CurrentPlayTime = SkeletalMeshComponent->GetPosition();
982     Вызывает SkeletalMeshComponent->SetAnimation(TestAnimSequence)
983     Вызывает SkeletalMeshComponent->SetPosition(CurrentPlayTime)
984     Вызывает SkeletalMeshComponent->SetPlayRate(TestAnimSpeed)
985     Вызывает SkeletalMeshComponent->Play(true)
```

<a id="sym-79038"></a>

## UE::MLDeformer::FMLDeformerEditorModel::OnPostInputAssetChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 990 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::OnPostInputAssetChanged()
```

AST · строки 990–1014

```
992 Записывает в CurrentTrainingFrame значение -1
993 Вызывает UpdateTimelineTrainingAnimList()
995 Вызывает Editor->UpdateTimeSliderRange()
996 Вызывает Model->UpdateCachedNumVertices()
998 Вызывает UpdateActorVisibility()
999 Вызывает UpdateNumTrainingFrames()
1000 Вызывает UpdateDeformerGraph()
1001 Вызывает RefreshMLDeformerComponents()
1003 Вызывает CreateSamplers()
1004 Вызывает UpdateEditorInputInfo()
1005 Вызывает UpdateIsReadyForTrainingState()
1007 Объявляет — const int32 TrainingFrame = Model->GetVizSettings()->GetTrainingFrameNumber();
1008 Вызывает SetTrainingFrame(TrainingFrame, false)
1010 Объявляет — const int32 TestFrame = Model->GetVizSettings()->GetTestingFrameNumber();
1011 Вызывает SetTestFrame(TestFrame, false)
1013 Вызывает CheckTrainingDataFrameChanged()
```

<a id="sym-79039"></a>

## UE::MLDeformer::FMLDeformerEditorModel::OnTimeSliderScrubPositionChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 1016 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::OnTimeSliderScrubPositionChanged(double NewScrubTime,bool bIsScrubbing)
```

AST · строки 1016–1071

```
1018 Объявляет — float PlayOffset = static_cast<float>(NewScrubTime);
1020 Объявляет — UMLDeformerVizSettings* VizSettings = Model->GetVizSettings();
1021 Объявляет — bool bFrameChanged = true;
1022 Если (VizSettings->GetVisualizationMode() == EMLDeformerVizMode::TrainingData)
1024   Объявляет — const int32 TargetFrame = GetTrainingFrameAtTime(NewScrubTime);
1025   Записывает в PlayOffset значение GetTrainingTimeAtFrame(TargetFrame)
1026   Перебор — for (FMLDeformerEditorActor* EditorActor : EditorActors)
1028     Если (EditorActor && EditorActor->IsTrainingActor())
1030       Вызывает EditorActor->SetPlayPosition(PlayOffset)
1033   Вызывает VizSettings->SetTrainingFrameNumber(TargetFrame)
1034   Если (!bIsScrubbing)
1036     Вызывает CheckTrainingDataFrameChanged()
1039 Иначе
1039   Если (VizSettings->GetVisualizationMode() == EMLDeformerVizMode::TestData)
1041     Объявляет — const int32 TargetFrame = GetTestFrameAtTime(NewScrubTime);
1042     Записывает в PlayOffset значение GetTestTimeAtFrame(TargetFrame)
1043     Перебор — for (FMLDeformerEditorActor* EditorActor : EditorActors)
1045       Если (EditorActor && EditorActor->IsTestActor())
1047         Вызывает EditorActor->SetPlayPosition(PlayOffset)
1048         Объявляет — UMLDeformerComponent* MLDComponent = EditorActor->GetMLDeformerComponent();
1049         Если (MLDComponent)
1051           Если (MLDComponent->GetModelInstance())
1053             Вызывает MLDComponent->GetModelInstance()->SetGroundTruthFrameIndex(TargetFrame)
1058     Вызывает VizSettings->SetTestingFrameNumber(TargetFrame)
1061 Записывает в bIsScrubbingTimeline значение bIsScrubbing
1062 Вызывает UpdatePaintModePose(/*bFullUpdate=*/!bIsScrubbing)
1067 Если (VizSettings->GetShowHeatMap() && VizSettings->GetHeatMapMode() == EMLDeformerHeatMapMode::GroundTruth)
1069   Вызывает UpdateHeatMapMaterialBasedOnMode()
```

<a id="sym-79040"></a>

## UE::MLDeformer::FMLDeformerEditorModel::UpdatePaintModePose

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 1073 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::UpdatePaintModePose(bool bFullUpdate)
```

AST · строки 1073–1106

```
1075 Если (!Editor->IsInitialized() || !Editor->IsPaintModeActive())
1077   Завершает вызов без значения
1080 Объявляет — UEdMode* ActiveMode = Editor->GetEditorModeManager().GetActiveScriptableMode(UMLDeformerPaintMode::Id);
1081 Объявляет — UMLDeformerPaintMode* PaintMode = CastChecked<UMLDeformerPaintMode>(ActiveMode);
1082 Если (!PaintMode)
1084   Завершает вызов без значения
1087 Объявляет — UMLDeformerVizSettings* VizSettings = Model->GetVizSettings();
1088 Объявляет — FMLDeformerEditorActor* EditorActor = nullptr;
1089 Если (VizSettings->GetVisualizationMode() == EMLDeformerVizMode::TrainingData)
1091   Записывает в EditorActor значение FindEditorActor(ActorID_Train_Base)
1093 Иначе
1093   Если (VizSettings->GetVisualizationMode() == EMLDeformerVizMode::TestData)
1095     Записывает в EditorActor значение FindEditorActor(ActorID_Test_MLDeformed)
1097   Иначе
1099     Вызывает checkf(false, TEXT("Unexpected visualization mode"))
1102 Если (EditorActor)
1104   Вызывает PaintMode->UpdatePose(EditorActor->GetSkeletalMeshComponent(), bFullUpdate)
```

<a id="sym-79041"></a>

## UE::MLDeformer::FMLDeformerEditorModel::CorrectedFrameTime

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 1108 · function

```
float UE::MLDeformer::FMLDeformerEditorModel::CorrectedFrameTime(int32 FrameNumber,float FrameTimeForFrameNumber,FFrameRate FrameRate)
```

AST · строки 1108–1121

```
1110 Объявляет — const FFrameTime PlayOffsetCurrentTime(FrameRate.AsFrameTime(FrameTimeForFrameNumber));
1112 Если (PlayOffsetCurrentTime.FloorToFrame() != FrameNumber)
1115   Объявляет — const double CorrectedPlayOffset = FrameRate.AsInterval() * (double)(FrameNumber);
1116   Объявляет — float FloatPlayOffset = CorrectedPlayOffset;
1117   Записывает в FloatPlayOffset значение nextafterf(FloatPlayOffset, FloatPlayOffset + 1.0f)
1118   Возвращает FloatPlayOffset
1120 Возвращает FrameTimeForFrameNumber
```

<a id="sym-79042"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetTrainingTimeAtFrame

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 1123 · function

```
double UE::MLDeformer::FMLDeformerEditorModel::GetTrainingTimeAtFrame(int32 FrameNumber) const
```

AST · строки 1123–1134

```
1125 Объявляет — UAnimSequence* AnimSequence = GetActiveTrainingInputAnimSequence();
1126 Если (AnimSequence)
1128   Объявляет — const FFrameRate FrameRate = AnimSequence->GetSamplingFrameRate();
1129   Объявляет — const float UncorrectedTime = AnimSequence->GetTimeAtFrame(FrameNumber);
1131   Возвращает CorrectedFrameTime(FrameNumber, UncorrectedTime, FrameRate)
1133 Возвращает 0.0
```

<a id="sym-79043"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetTrainingFrameAtTime

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 1136 · function

```
int32 UE::MLDeformer::FMLDeformerEditorModel::GetTrainingFrameAtTime(double TimeInSeconds) const
```

AST · строки 1136–1140

```
1138 Объявляет — const UAnimSequence* Anim = GetActiveTrainingInputAnimSequence();
1139 Возвращает Anim ? Anim->GetFrameAtTime(TimeInSeconds) : 0
```

<a id="sym-79044"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetTestTimeAtFrame

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 1142 · function

```
double UE::MLDeformer::FMLDeformerEditorModel::GetTestTimeAtFrame(int32 FrameNumber) const
```

AST · строки 1142–1153

```
1144 Объявляет — UAnimSequence* AnimSequence = Model->GetVizSettings()->GetTestAnimSequence();
1145 Если (AnimSequence)
1147   Объявляет — const FFrameRate FrameRate = AnimSequence->GetSamplingFrameRate();
1148   Объявляет — const float UncorrectedTime = AnimSequence->GetTimeAtFrame(FrameNumber);
1150   Возвращает CorrectedFrameTime(FrameNumber, UncorrectedTime, FrameRate)
1152 Возвращает 0.0
```

<a id="sym-79045"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetTestFrameAtTime

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 1155 · function

```
int32 UE::MLDeformer::FMLDeformerEditorModel::GetTestFrameAtTime(double TimeInSeconds) const
```

AST · строки 1155–1158

```
1157 Возвращает Model->GetVizSettings()->GetTestAnimSequence() ? Model->GetVizSettings()->GetTestAnimSequence()->GetFrameAtTime(TimeInSeconds) : 0
```

<a id="sym-79046"></a>

## UE::MLDeformer::FMLDeformerEditorModel::SetTrainingFrame

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 1160 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::SetTrainingFrame(int32 FrameNumber,bool bIsScrubbing)
```

AST · строки 1160–1169

```
1162 Объявляет — UMLDeformerVizSettings* VizSettings = Model->GetVizSettings();
1163 Вызывает VizSettings->SetTrainingFrameNumber(FrameNumber)
1164 Вызывает ClampCurrentTrainingFrameIndex()
1165 Если (VizSettings->GetVisualizationMode() == EMLDeformerVizMode::TrainingData)
1167   Вызывает OnTimeSliderScrubPositionChanged(GetTrainingTimeAtFrame(FrameNumber), bIsScrubbing)
```

<a id="sym-79047"></a>

## UE::MLDeformer::FMLDeformerEditorModel::SetTestFrame

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 1171 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::SetTestFrame(int32 FrameNumber,bool bIsScrubbing)
```

AST · строки 1171–1180

```
1173 Объявляет — UMLDeformerVizSettings* VizSettings = Model->GetVizSettings();
1174 Вызывает VizSettings->SetTestingFrameNumber(FrameNumber)
1175 Вызывает ClampCurrentTestFrameIndex()
1176 Если (VizSettings->GetVisualizationMode() == EMLDeformerVizMode::TestData)
1178   Вызывает OnTimeSliderScrubPositionChanged(GetTestTimeAtFrame(FrameNumber), bIsScrubbing)
```

<a id="sym-79048"></a>

## UE::MLDeformer::FMLDeformerEditorModel::OnPropertyChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 1182 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::OnPropertyChanged(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1182–1339

```
1184 Объявляет — const FProperty* Property = PropertyChangedEvent.Property;
1185 Если (Property == nullptr)
1187   Завершает вызов без значения
1190 Объявляет — const bool bPropertyValueSetOrResetToDefault = (PropertyChangedEvent.ChangeType & EPropertyChangeType::ValueSet) || (PropertyChangedEvent.ChangeType & EPropertyChangeType::ResetToDefault);
1193 Если (Property->GetFName() == UMLDeformerModel::GetSkeletalMeshPropertyName())
1195   Вызывает TriggerInputAssetChanged()
1196   Вызывает UpdateLODMappings()
1197   Вызывает SetResamplingInputOutputsNeeded(true)
1198   Вызывает Model->InitVertexMap()
1199   Вызывает Model->InitGPUData()
1200   Вызывает SampleDeltas()
1201   Если (GetEditor())
1203     Вызывает GetEditor()->ZoomOnActors()
1206 Иначе
1206   Если (Property->GetFName() == UMLDeformerVizSettings::GetTestAnimSequencePropertyName())
1208     Вызывает TriggerInputAssetChanged(true)
1210   Иначе
1210     Если (Property->GetFName() == UMLDeformerVizSettings::GetCompareActorsPropertyName())
1212       Объявляет — const int32 ArrayIndex = PropertyChangedEvent.GetArrayIndex(PropertyChangedEvent.Property->GetFName().ToString());
1215       Выбор ветви — switch (PropertyChangedEvent.ChangeType)
1217         Ветка EPropertyChangeType::ArrayAdd
1219           Вызывает check(ArrayIndex != INDEX_NONE)
1220           Вызывает AddCompareActor(ArrayIndex)
1221           Выходит из ближайшего цикла или switch — break;
1223         Ветка EPropertyChangeType::ArrayRemove
1225           Вызывает check(ArrayIndex != INDEX_NONE)
1226           Вызывает RemoveCompareActor(ArrayIndex)
1227           Выходит из ближайшего цикла или switch — break;
1229         Ветка EPropertyChangeType::ArrayClear
1231           Вызывает RemoveAllCompareActors()
1232           Выходит из ближайшего цикла или switch — break;
1234         Ветка EPropertyChangeType::Duplicate
1236           Вызывает check(ArrayIndex != INDEX_NONE)
1237           Вызывает AddCompareActor(ArrayIndex)
1238           Выходит из ближайшего цикла или switch — break;
1240         Ветка default
1240           Операция — ;
1241       Операция — ;
1243       Вызывает TriggerInputAssetChanged(true)
1244       Вызывает UpdateActorVisibility()
1245       Вызывает UpdateCompareActorLabels()
1247     Иначе
1247       Если (Property->GetFName() == GET_MEMBER_NAME_CHECKED(FMLDeformerCompareActor, DeformerAsset))
1249         Если (bPropertyValueSetOrResetToDefault)
1251           Вызывает TriggerInputAssetChanged(true)
1252           Вызывает UpdateActorVisibility()
1253           Вызывает UpdateCompareActorLabels()
1256       Иначе
1256         Если (Property->GetFName() == GET_MEMBER_NAME_CHECKED(FMLDeformerCompareActor, Name))
1258           Если (bPropertyValueSetOrResetToDefault)
1260             Вызывает UpdateCompareActorLabels()
1263         Иначе
1264           Если (Property->GetFName() == UMLDeformerModel::GetAlignmentTransformPropertyName())
1266             Если (bPropertyValueSetOrResetToDefault)
1268               Вызывает SetResamplingInputOutputsNeeded(true)
1269               Вызывает SampleDeltas()
1272           Иначе
1272             Если (Property->GetFName() == UMLDeformerModel::GetMaxTrainingFramesPropertyName())
1274               Вызывает UpdateNumTrainingFrames()
1275               Вызывает SetResamplingInputOutputsNeeded(true)
1276               Вызывает GetEditor()->GetModelDetailsView()->ForceRefresh()
1278             Иначе
1279               Если (Property->GetFName() == UMLDeformerModel::GetBoneIncludeListPropertyName() || Property->GetFName() == UMLDeformerModel::GetCurveIncludeListPropertyName())
1282                 Вызывает SetResamplingInputOutputsNeeded(true)
1283                 Вызывает UpdateIsReadyForTrainingState()
1284                 Вызывает RefreshInputWidget()
1286               Иначе
1286                 Если (Property->GetFName() == UMLDeformerModel::GetMaxNumLODsPropertyName())
1288                   Если (bPropertyValueSetOrResetToDefault)
1290                     Вызывает OnMaxNumLODsChanged()
1293                 Иначе
1293                   Если (Property->GetFName() == UMLDeformerVizSettings::GetAnimPlaySpeedPropertyName())
1295                     Вызывает UpdateTestAnimPlaySpeed()
1297                   Иначе
1297                     Если (Property->GetFName() == UMLDeformerVizSettings::GetTrainingFrameNumberPropertyName())
1299                       Вызывает ClampCurrentTrainingFrameIndex()
1300                       Объявляет — const int32 CurrentFrameNumber = Model->GetVizSettings()->GetTrainingFrameNumber();
1301                       Вызывает OnTimeSliderScrubPositionChanged(GetTrainingTimeAtFrame(CurrentFrameNumber), false)
1303                     Иначе
1303                       Если (Property->GetFName() == UMLDeformerVizSettings::GetTestingFrameNumberPropertyName())
1305                         Вызывает ClampCurrentTestFrameIndex()
1306                         Объявляет — const int32 CurrentFrameNumber = Model->GetVizSettings()->GetTestingFrameNumber();
1307                         Вызывает OnTimeSliderScrubPositionChanged(GetTestTimeAtFrame(CurrentFrameNumber), false)
1309                       Иначе
1309                         Если (Property->GetFName() == UMLDeformerVizSettings::GetShowHeatMapPropertyName())
1311                           Вызывает SetHeatMapMaterialEnabled(Model->GetVizSettings()->GetShowHeatMap())
1312                           Вызывает UpdateDeformerGraph()
1313                           Вызывает UpdateStepInterpolationMode()
1314                           Вызывает UpdateHeatMapMaterialBasedOnMode()
1316                         Иначе
1316                           Если (Property->GetFName() == UMLDeformerVizSettings::GetHeatMapModePropertyName())
1318                             Вызывает UpdateStepInterpolationMode()
1319                             Вызывает UpdateHeatMapMaterialBasedOnMode()
1321                           Иначе
1322                             Если (Property->GetFName() == UMLDeformerVizSettings::GetDrawLinearSkinnedActorPropertyName() || Property->GetFName() == UMLDeformerVizSettings::GetDrawMLDeformedActorPropertyName() || Property->GetFName() == UMLDeformerVizSettings::GetDrawGroundTruthActorPropertyName() || Property->GetFName() == UMLDeformerVizSettings::GetDrawMLCompareActorsPropertyName())
1327                               Вызывает UpdateActorVisibility()
1329                             Иначе
1329                               Если (Property->GetFName() == UMLDeformerVizSettings::GetDrawVertexDeltasPropertyName())
1331                                 Вызывает SampleDeltas()
1333                               Иначе
1333                                 Если (Property->GetFName() == UMLDeformerVizSettings::GetDeformerGraphPropertyName())
1335                                   Вызывает UpdateDeformerGraph()
1336                                   Вызывает GetEditor()->GetVizSettingsDetailsView()->ForceRefresh()
1337                                   Вызывает GetEditor()->GetModelDetailsView()->ForceRefresh()
```

<a id="sym-79049"></a>

## UE::MLDeformer::FMLDeformerEditorModel::OnPostTransacted

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 1341 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::OnPostTransacted(const FTransactionObjectEvent & Event)
```

AST · строки 1341–1351

```
1343 Объявляет — const TArray<FName>& PropertiesChanged = Event.GetChangedProperties();
1344 Перебор — for (const FName Name : PropertiesChanged)
1346   Если (Event.GetEventType() == ETransactionObjectEventType::UndoRedo)
1348     Вызывает BroadcastPropertyChanged(Name)
```

<a id="sym-79050"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetVisualizationModeBaseActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 1353 · function

```
FMLDeformerEditorActor * UE::MLDeformer::FMLDeformerEditorModel::GetVisualizationModeBaseActor() const
```

AST · строки 1353–1358

```
1355 Объявляет — const UMLDeformerVizSettings* VizSettings = Model->GetVizSettings();
1356 Объявляет — const bool bTestMode = VizSettings->GetVisualizationMode() == EMLDeformerVizMode::TestData;
1357 Возвращает bTestMode ? FindEditorActor(ActorID_Test_Base) : FindEditorActor(ActorID_Train_Base)
```

<a id="sym-79051"></a>

## UE::MLDeformer::FMLDeformerEditorModel::OnPlayPressed

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 1360 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::OnPlayPressed()
```

AST · строки 1360–1401

```
1363 Объявляет — const UMLDeformerVizSettings* VizSettings = Model->GetVizSettings();
1364 Объявляет — const FMLDeformerEditorActor* BaseActor = GetVisualizationModeBaseActor();
1365 Объявляет — const bool bMustPause = (BaseActor && BaseActor->IsPlaying());
1366 Объявляет — const bool bTestMode = (VizSettings->GetVisualizationMode() == EMLDeformerVizMode::TestData);
1369 Если (bMustPause)
1371   Если (VizSettings->GetVisualizationMode() == EMLDeformerVizMode::TrainingData)
1373     Вызывает SetTrainingFrame(GetTrainingFrameAtTime(CalcTimelinePosition()), false)
1375   Иначе
1375     Если (VizSettings->GetVisualizationMode() == EMLDeformerVizMode::TestData)
1377       Вызывает SetTestFrame(GetTestFrameAtTime(CalcTimelinePosition()), false)
1381 Перебор — for (FMLDeformerEditorActor* EditorActor : EditorActors)
1383   Если (EditorActor && ((EditorActor->IsTestActor() && bTestMode) || (EditorActor->IsTrainingActor() && !bTestMode)))
1385     Вызывает EditorActor->SetPlaySpeed(VizSettings->GetAnimPlaySpeed())
1386     Вызывает EditorActor->Pause(bMustPause)
1390 Если (VizSettings->GetShowHeatMap() && VizSettings->GetHeatMapMode() == EMLDeformerHeatMapMode::GroundTruth)
1392   Если (!bMustPause)
1394     Вызывает SetHeatMapMaterialEnabled(false)
1396   Иначе
1398     Вызывает SetHeatMapMaterialEnabled(VizSettings->GetShowHeatMap())
```

<a id="sym-79052"></a>

## UE::MLDeformer::FMLDeformerEditorModel::UpdateHeatMapMaterialBasedOnMode

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 1403 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::UpdateHeatMapMaterialBasedOnMode()
```

AST · строки 1403–1418

```
1405 Объявляет — const FMLDeformerEditorActor* BaseActor = GetVisualizationModeBaseActor();
1406 Объявляет — const bool bIsPlaying = (BaseActor && BaseActor->IsPlaying());
1407 Объявляет — const UMLDeformerVizSettings* VizSettings = Model->GetVizSettings();
1408 Объявляет — const bool bInTestMode = (VizSettings->GetVisualizationMode() == EMLDeformerVizMode::TestData);
1410 Если (bIsPlaying && VizSettings->GetHeatMapMode() == EMLDeformerHeatMapMode::GroundTruth)
1412   Вызывает SetHeatMapMaterialEnabled(false)
1414 Иначе
1416   Вызывает SetHeatMapMaterialEnabled(VizSettings->GetShowHeatMap())
```

<a id="sym-79053"></a>

## UE::MLDeformer::FMLDeformerEditorModel::IsPlayingAnim

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 1420 · function

```
bool UE::MLDeformer::FMLDeformerEditorModel::IsPlayingAnim() const
```

AST · строки 1420–1432

```
1422 Объявляет — const FMLDeformerEditorActor* BaseActor = GetVisualizationModeBaseActor();
1423 Если (BaseActor)
1425   Объявляет — UDebugSkelMeshComponent* SkeletalMeshComponent = BaseActor->GetSkeletalMeshComponent();
1426   Если (SkeletalMeshComponent)
1428     Возвращает !SkeletalMeshComponent->bPauseAnims
1431 Возвращает false
```

<a id="sym-79054"></a>

## UE::MLDeformer::FMLDeformerEditorModel::IsPlayingForward

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 1434 · function

```
bool UE::MLDeformer::FMLDeformerEditorModel::IsPlayingForward() const
```

AST · строки 1434–1442

```
1436 Объявляет — FMLDeformerEditorActor* BaseActor = GetVisualizationModeBaseActor();
1437 Если (BaseActor)
1439   Возвращает BaseActor->GetPlaySpeed() > 0.0f
1441 Возвращает false
```

<a id="sym-79055"></a>

## UE::MLDeformer::FMLDeformerEditorModel::CalcTrainingTimelinePosition

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 1445 · function

```
double UE::MLDeformer::FMLDeformerEditorModel::CalcTrainingTimelinePosition() const
```

AST · строки 1445–1460

```
1447 Объявляет — FMLDeformerEditorActor* EditorActor = FindEditorActor(ActorID_Train_GroundTruth);
1448 Если (EditorActor && EditorActor->HasVisualMesh())
1450   Возвращает EditorActor->GetPlayPosition()
1453 Записывает в EditorActor значение FindEditorActor(ActorID_Train_Base)
1454 Если (EditorActor && EditorActor->HasVisualMesh())
1456   Возвращает EditorActor->GetPlayPosition()
1459 Возвращает 0.0
```

<a id="sym-79056"></a>

## UE::MLDeformer::FMLDeformerEditorModel::CalcTestTimelinePosition

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 1462 · function

```
double UE::MLDeformer::FMLDeformerEditorModel::CalcTestTimelinePosition() const
```

AST · строки 1462–1477

```
1464 Объявляет — FMLDeformerEditorActor* EditorActor = FindEditorActor(ActorID_Test_GroundTruth);
1465 Если (EditorActor && EditorActor->HasVisualMesh())
1467   Возвращает EditorActor->GetPlayPosition()
1470 Записывает в EditorActor значение FindEditorActor(ActorID_Test_Base)
1471 Если (EditorActor && EditorActor->HasVisualMesh())
1473   Возвращает EditorActor->GetPlayPosition()
1476 Возвращает 0.0
```

<a id="sym-79057"></a>

## UE::MLDeformer::FMLDeformerEditorModel::UpdateTestAnimPlaySpeed

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 1479 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::UpdateTestAnimPlaySpeed()
```

AST · строки 1479–1490

```
1481 Объявляет — UMLDeformerVizSettings* VizSettings = Model->GetVizSettings();
1482 Объявляет — const float Speed = VizSettings->GetAnimPlaySpeed();
1483 Перебор — for (FMLDeformerEditorActor* EditorActor : EditorActors)
1485   Если (EditorActor && EditorActor->IsTestActor())
1487     Вызывает EditorActor->SetPlaySpeed(Speed)
```

<a id="sym-79058"></a>

## UE::MLDeformer::FMLDeformerEditorModel::ClampCurrentTrainingFrameIndex

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 1492 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::ClampCurrentTrainingFrameIndex()
```

AST · строки 1492–1507

```
1494 Объявляет — UMLDeformerVizSettings* VizSettings = Model->GetVizSettings();
1495 Объявляет — const int32 ActiveAnimIndex = GetActiveTrainingInputAnimIndex();
1496 Если (ActiveAnimIndex != INDEX_NONE)
1498   Объявляет — const int32 AnimNumFrames = GetTrainingInputAnim(ActiveAnimIndex)->ExtractNumAnimFrames();
1499   Объявляет — const int32 MaxFrameIndex = (AnimNumFrames > 0) ? AnimNumFrames - 1 : 0;
1500   Объявляет — const int32 ClampedNumber = FMath::Min(VizSettings->GetTrainingFrameNumber(), MaxFrameIndex);
1501   Вызывает VizSettings->SetTrainingFrameNumber(ClampedNumber)
1503 Иначе
1505   Вызывает VizSettings->SetTrainingFrameNumber(0)
```

<a id="sym-79059"></a>

## UE::MLDeformer::FMLDeformerEditorModel::ClampCurrentTestFrameIndex

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 1509 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::ClampCurrentTestFrameIndex()
```

AST · строки 1509–1521

```
1511 Объявляет — UMLDeformerVizSettings* VizSettings = Model->GetVizSettings();
1512 Если (GetNumTestFrames() > 0)
1514   Объявляет — const int32 ClampedNumber = FMath::Min(VizSettings->GetTestingFrameNumber(), GetNumTestFrames() - 1);
1515   Вызывает VizSettings->SetTestingFrameNumber(ClampedNumber)
1517 Иначе
1519   Вызывает VizSettings->SetTestingFrameNumber(0)
```

<a id="sym-79060"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetNumTestFrames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 1523 · function

```
int32 UE::MLDeformer::FMLDeformerEditorModel::GetNumTestFrames() const
```

AST · строки 1523–1531

```
1525 Объявляет — const UAnimSequence* Sequence = Model->GetVizSettings()->GetTestAnimSequence();
1526 Если (Sequence)
1528   Возвращает Sequence->GetNumberOfSampledKeys()
1530 Возвращает 0
```

<a id="sym-79061"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetNumFramesForTraining

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 1533 · function

```
int32 UE::MLDeformer::FMLDeformerEditorModel::GetNumFramesForTraining() const
```

AST · строки 1533–1536

```
1535 Возвращает FMath::Min(GetNumTrainingFrames(), Model->GetTrainingFrameLimit())
```

<a id="sym-79062"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetBaseAssetChangedErrorText

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 1538 · function

```
FText UE::MLDeformer::FMLDeformerEditorModel::GetBaseAssetChangedErrorText() const
```

AST · строки 1538–1553

```
1540 Объявляет — FText Result;
1541 Если (Model->GetSkeletalMesh() && Model->GetInputInfo())
1543   Если (Model->GetNumBaseMeshVerts() != Model->GetInputInfo()->GetNumBaseMeshVertices() && Model->GetNumBaseMeshVerts() > 0 && Model->GetInputInfo()->GetNumBaseMeshVertices() > 0)
1546     Записывает в Result значение FText::Format(LOCTEXT("BaseMeshMismatch", "Number of vertices in base mesh has changed from {0} to {1} vertices since this ML Deformer Asset was saved! {2}"), Model->GetInputInfo()->GetNumBaseMeshVertices(), Model->GetNumBaseMeshVerts(), IsTrained() ? LOCTEXT("BaseMeshMismatchNN", "Model needs to be retrained!") : FText())
1552 Возвращает Result
```

<a id="sym-79063"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetVertexMapChangedErrorText

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 1555 · function

```
FText UE::MLDeformer::FMLDeformerEditorModel::GetVertexMapChangedErrorText() const
```

AST · строки 1555–1585

```
1557 Объявляет — FText Result;
1558 Если (Model->GetSkeletalMesh())
1560   Объявляет — bool bVertexMapMatch = true;
1561   Объявляет — const FSkeletalMeshModel* ImportedModel = Model->GetSkeletalMesh()->GetImportedModel();
1562   Если (ImportedModel)
1564     Объявляет — const TArray<int32>& MeshVertexMap = ImportedModel->LODModels[0].MeshToImportVertexMap;
1565     Объявляет — const TArray<int32>& ModelVertexMap = Model->GetVertexMap();
1566     Если (MeshVertexMap.Num() == ModelVertexMap.Num())
1568       Цикл — for (int32 Index = 0; Index < ModelVertexMap.Num(); ++Index)
1570         Если (MeshVertexMap[Index] != ModelVertexMap[Index])
1572           Записывает в bVertexMapMatch значение false
1573           Выходит из ближайшего цикла или switch — break;
1577       Если (!bVertexMapMatch)
1579         Записывает в Result значение FText(LOCTEXT("VertexMapMismatch", "The vertex order of your Skeletal Mesh changed."))
1584 Возвращает Result
```

<a id="sym-79064"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetSkeletalMeshNeedsReimportErrorText

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 1587 · function

```
FText UE::MLDeformer::FMLDeformerEditorModel::GetSkeletalMeshNeedsReimportErrorText() const
```

AST · строки 1587–1605

```
1589 Если (Model->GetSkeletalMesh())
1591   Объявляет — constexpr int32 LODIndex = 0;
1592   Объявляет — const FMeshDescription* MeshDescription = Model->GetSkeletalMesh()->GetMeshDescription(LODIndex);
1593   Если (!ensure(MeshDescription))
1595     Возвращает LOCTEXT("SkelMeshIsEmpty", "Skeletal Mesh asset is empty.")
1597   Объявляет — const FSkeletalMeshConstAttributes MeshAttributes(*MeshDescription);
1598   Если (MeshAttributes.GetNumSourceGeometryParts() == 0)
1600     Возвращает LOCTEXT("SkelMeshNeedsReimport", "Skeletal Mesh asset needs to be reimported.")
1604 Возвращает {}
```

<a id="sym-79065"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetInputsErrorText

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 1607 · function

```
FText UE::MLDeformer::FMLDeformerEditorModel::GetInputsErrorText() const
```

AST · строки 1607–1619

```
1609 Если (Model->GetSkeletalMesh() && GetEditorInputInfo()->IsEmpty())
1611   Объявляет — FString ErrorString;
1612   Обновляет ErrorString операцией += с FText(LOCTEXT("InputsNeededErrorText", "The training process needs inputs.\n")).ToString()
1614   Вызывает ErrorString.RemoveFromEnd("\n")
1615   Возвращает FText::FromString(ErrorString)
1618 Возвращает FText()
```

<a id="sym-79066"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetIncompatibleSkeletonErrorText

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 1621 · function

```
FText UE::MLDeformer::FMLDeformerEditorModel::GetIncompatibleSkeletonErrorText(const USkeletalMesh * InSkelMesh,const UAnimSequence * InAnimSeq) const
```

AST · строки 1621–1632

```
1623 Объявляет — FText Result;
1624 Если (InSkelMesh && InAnimSeq)
1626   Если (!InSkelMesh->GetSkeleton()->IsCompatibleForEditor(InAnimSeq->GetSkeleton()))
1628     Записывает в Result значение LOCTEXT("SkeletonMismatch", "The base skeletal mesh and anim sequence use incompatible skeletons. The animation might not play correctly.")
1631 Возвращает Result
```

<a id="sym-79067"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetTargetAssetChangedErrorText

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 1634 · function

```
FText UE::MLDeformer::FMLDeformerEditorModel::GetTargetAssetChangedErrorText() const
```

AST · строки 1634–1652

```
1636 Объявляет — FText Result;
1638 Объявляет — UMLDeformerInputInfo* InputInfo = Model->GetInputInfo();
1639 Если (Model->HasTrainingGroundTruth() && InputInfo)
1641   Если (Model->GetNumTargetMeshVerts() != InputInfo->GetNumTargetMeshVertices() && Model->GetNumTargetMeshVerts() > 0 && InputInfo->GetNumTargetMeshVertices() > 0)
1644     Записывает в Result значение FText::Format(LOCTEXT("TargetMeshMismatch", "Number of vertices in target mesh has changed from {0} to {1} vertices since this ML Deformer Asset was saved! {2}"), InputInfo->GetNumTargetMeshVertices(), Model->GetNumTargetMeshVerts(), IsTrained() ? LOCTEXT("BaseMeshMismatchModel", "Model needs to be retrained!") : FText())
1651 Возвращает Result
```

<a id="sym-79068"></a>

## UE::MLDeformer::FMLDeformerEditorModel::AddAnimatedBonesToBonesIncludeList

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 1654 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::AddAnimatedBonesToBonesIncludeList(const UAnimSequence * AnimSequence)
```

AST · строки 1654–1723

```
1656 Если (AnimSequence == nullptr)
1658   Вызывает UE_LOGF(LogMLDeformer, Warning, "Cannot initialize bone list as no Anim Sequence has been picked.")
1659   Завершает вызов без значения
1662 Объявляет — const IAnimationDataModel* DataModel = AnimSequence->GetDataModel();
1663 Если (!DataModel)
1665   Вызывает UE_LOGF(LogMLDeformer, Warning, "Anim sequence has no data model.")
1666   Завершает вызов без значения
1669 Вызывает check(Model->GetSkeletalMesh())
1670 Объявляет — USkeleton* Skeleton = Model->GetSkeletalMesh()->GetSkeleton();
1671 Вызывает check(Skeleton)
1674 Объявляет — TArray<FName> AnimatedBoneList;
1675 Объявляет — const FReferenceSkeleton& RefSkeleton = Skeleton->GetReferenceSkeleton();
1676 Объявляет — const int32 NumBones = RefSkeleton.GetNum();
1678 Объявляет — TArray<FName> TrackNames;
1679 Вызывает DataModel->GetBoneTrackNames(TrackNames)
1680 Объявляет — TArray<FTransform> BoneTransforms;
1681 Цикл — for (int32 Index = 0; Index < NumBones; ++Index)
1683   Объявляет — const FName BoneName = RefSkeleton.GetBoneName(Index);
1684   Если (!TrackNames.Contains(BoneName))
1686     Переходит к следующей итерации — continue;
1690   Вызывает BoneTransforms.Reset()
1691   Вызывает DataModel->GetBoneTrackTransforms(BoneName, BoneTransforms)
1692   Объявляет — bool bIsAnimated = false;
1693   Если (!BoneTransforms.IsEmpty())
1695     Объявляет — const FQuat FirstQuat = BoneTransforms[0].GetRotation();
1696     Перебор — for (const FTransform& KeyValue : BoneTransforms)
1698       Если (!KeyValue.GetRotation().Equals(FirstQuat))
1700         Записывает в bIsAnimated значение true
1701         Выходит из ближайшего цикла или switch — break;
1705     Если (!bIsAnimated)
1707       Вызывает UE_LOGF(LogMLDeformer, Display, "Bone '%ls' has keyframes but isn't animated.", *BoneName.ToString())
1711   Если (bIsAnimated)
1713     Вызывает AnimatedBoneList.Add(BoneName)
1718 Объявляет — TArray<FBoneReference>& BoneList = Model->GetBoneIncludeList();
1719 Перебор — for (const FName BoneName : AnimatedBoneList)
1721   Вызывает BoneList.AddUnique(FBoneReference(BoneName))
```

<a id="sym-79069"></a>

## UE::MLDeformer::FMLDeformerEditorModel::AddAnimatedBonesToBonesIncludeList

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 1725 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::AddAnimatedBonesToBonesIncludeList()
```

AST · строки 1725–1754

```
1727 Если (!Model->GetSkeletalMesh())
1729   Вызывает UE_LOGF(LogMLDeformer, Warning, "Skeletal Mesh has not been set.")
1730   Вызывает UpdateEditorInputInfo()
1731   Завершает вызов без значения
1734 Объявляет — USkeleton* Skeleton = Model->GetSkeletalMesh()->GetSkeleton();
1735 Если (!Skeleton)
1737   Вызывает UE_LOGF(LogMLDeformer, Warning, "Skeletal Mesh has no skeleton.")
1738   Вызывает UpdateEditorInputInfo()
1739   Завершает вызов без значения
1743 Объявляет — const int32 NumAnims = GetNumTrainingInputAnims();
1744 Цикл — for (int32 Index = 0; Index < NumAnims; ++Index)
1746   Объявляет — FMLDeformerTrainingInputAnim* Anim = GetTrainingInputAnim(Index);
1747   Если (Anim && Anim->IsEnabled())
1749     Вызывает AddAnimatedBonesToBonesIncludeList(Anim->GetAnimSequence())
1753 Вызывает UpdateEditorInputInfo()
```

<a id="sym-79070"></a>

## UE::MLDeformer::FMLDeformerEditorModel::AddAnimatedCurvesToCurvesIncludeList

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 1756 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::AddAnimatedCurvesToCurvesIncludeList(const UAnimSequence * AnimSequence)
```

AST · строки 1756–1812

```
1758 Если (AnimSequence == nullptr)
1760   Вызывает UE_LOGF(LogMLDeformer, Warning, "Cannot initialize curve list as no Anim Sequence has been picked.")
1761   Завершает вызов без значения
1764 Объявляет — const IAnimationDataModel* DataModel = AnimSequence->GetDataModel();
1765 Если (!DataModel)
1767   Вызывает UE_LOGF(LogMLDeformer, Warning, "Anim sequence has no data model.")
1768   Завершает вызов без значения
1771 Вызывает check(Model->GetSkeletalMesh())
1773 Объявляет — TArray<FName> CurveList;
1774 Вызывает UMLDeformerInputInfo::BuildCurveList(Model->GetSkeletalMesh(), CurveList)
1776 Объявляет — const USkeleton* Skeleton = Model->GetSkeletalMesh()->GetSkeleton();
1777 Вызывает check(Skeleton)
1779 Объявляет — TArray<FName> AnimatedCurveList;
1780 Перебор — for (const FName SkeletonCurveName : CurveList)
1782   Объявляет — const TArray<FFloatCurve>& AnimCurves = DataModel->GetFloatCurves();
1783   Перебор — for (const FFloatCurve& AnimCurve : AnimCurves)
1785     Если (AnimCurve.GetName() == SkeletonCurveName)
1787       Объявляет — TArray<float> TimeValues;
1788       Объявляет — TArray<float> KeyValues;
1789       Вызывает AnimCurve.GetKeys(TimeValues, KeyValues)
1790       Если (KeyValues.Num() > 0)
1792         Объявляет — const float FirstKeyValue = KeyValues[0];
1793         Перебор — for (float CurKeyValue : KeyValues)
1795           Если (CurKeyValue != FirstKeyValue)
1797             Вызывает AnimatedCurveList.Add(SkeletonCurveName)
1798             Выходит из ближайшего цикла или switch — break;
1802       Выходит из ближайшего цикла или switch — break;
1807 Объявляет — TArray<FMLDeformerCurveReference>& CurveIncludeList = Model->GetCurveIncludeList();
1808 Перебор — for (const FName CurveName : AnimatedCurveList)
1810   Вызывает CurveIncludeList.AddUnique(FMLDeformerCurveReference(CurveName))
```

<a id="sym-79071"></a>

## UE::MLDeformer::FMLDeformerEditorModel::AddAnimatedCurvesToCurvesIncludeList

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 1814 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::AddAnimatedCurvesToCurvesIncludeList()
```

AST · строки 1814–1843

```
1816 Если (!Model->GetSkeletalMesh())
1818   Вызывает UE_LOGF(LogMLDeformer, Warning, "Skeletal Mesh has not been set.")
1819   Вызывает UpdateEditorInputInfo()
1820   Завершает вызов без значения
1823 Объявляет — USkeleton* Skeleton = Model->GetSkeletalMesh()->GetSkeleton();
1824 Если (!Skeleton)
1826   Вызывает UE_LOGF(LogMLDeformer, Warning, "Skeletal Mesh has no skeleton.")
1827   Вызывает UpdateEditorInputInfo()
1828   Завершает вызов без значения
1832 Объявляет — const int32 NumAnims = GetNumTrainingInputAnims();
1833 Цикл — for (int32 Index = 0; Index < NumAnims; ++Index)
1835   Объявляет — FMLDeformerTrainingInputAnim* Anim = GetTrainingInputAnim(Index);
1836   Если (Anim && Anim->IsEnabled())
1838     Вызывает AddAnimatedCurvesToCurvesIncludeList(Anim->GetAnimSequence())
1842 Вызывает UpdateEditorInputInfo()
```

<a id="sym-79072"></a>

## UE::MLDeformer::FMLDeformerEditorModel::InitInputInfo

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 1845 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::InitInputInfo(UMLDeformerInputInfo * InputInfo)
```

AST · строки 1845–1896

```
1847 Вызывает InputInfo->Reset()
1849 Объявляет — TArray<FName>& BoneNames = InputInfo->GetBoneNames();
1850 Объявляет — TArray<FName>& CurveNames = InputInfo->GetCurveNames();
1852 Объявляет — USkeletalMesh* SkeletalMesh = Model->GetSkeletalMesh();
1853 Вызывает InputInfo->SetSkeletalMesh(SkeletalMesh)
1855 Вызывает BoneNames.Reset()
1856 Вызывает CurveNames.Reset()
1858 Вызывает InputInfo->SetNumBaseVertices(Model->GetNumBaseMeshVerts())
1859 Вызывает InputInfo->SetNumTargetVertices(Model->GetNumTargetMeshVerts())
1861 Объявляет — const USkeleton* Skeleton = Model->GetSkeletalMesh() ? Model->GetSkeletalMesh()->GetSkeleton() : nullptr;
1864 Если (SkeletalMesh)
1867   Объявляет — const FReferenceSkeleton& RefSkeleton = SkeletalMesh->GetRefSkeleton();
1868   Перебор — for (const FBoneReference& BoneReference : Model->GetBoneIncludeList())
1870     Если (BoneReference.BoneName.IsValid())
1872       Объявляет — const FName BoneName = BoneReference.BoneName;
1873       Если (RefSkeleton.FindBoneIndex(BoneName) == INDEX_NONE)
1875         Вызывает UE_LOGF(LogMLDeformer, Warning, "Bone '%ls' in the bones include list doesn't exist, ignoring it.", *BoneName.ToString())
1876         Переходит к следующей итерации — continue;
1879       Вызывает BoneNames.Add(BoneName)
1884   Если (Skeleton)
1886     Перебор — for (const FMLDeformerCurveReference& CurveReference : Model->GetCurveIncludeList())
1888       Если (CurveReference.CurveName.IsValid())
1890         Вызывает CurveNames.Add(CurveReference.CurveName)
```

<a id="sym-79073"></a>

## UE::MLDeformer::FMLDeformerEditorModel::InitBoneIncludeListToAnimatedBonesOnly

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 1898 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::InitBoneIncludeListToAnimatedBonesOnly()
```

AST · строки 1898–1903

```
1900 Объявляет — TArray<FBoneReference>& BoneList = Model->GetBoneIncludeList();
1901 Вызывает BoneList.Empty()
1902 Вызывает AddAnimatedBonesToBonesIncludeList()
```

<a id="sym-79074"></a>

## UE::MLDeformer::FMLDeformerEditorModel::InitCurveIncludeListToAnimatedCurvesOnly

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 1905 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::InitCurveIncludeListToAnimatedCurvesOnly()
```

AST · строки 1905–1910

```
1907 Объявляет — TArray<FMLDeformerCurveReference>& CurveList = Model->GetCurveIncludeList();
1908 Вызывает CurveList.Empty()
1909 Вызывает AddAnimatedCurvesToCurvesIncludeList()
```

<a id="sym-79075"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetSamplerForActiveAnim

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 1912 · function

```
FMLDeformerSampler * UE::MLDeformer::FMLDeformerEditorModel::GetSamplerForActiveAnim() const
```

AST · строки 1912–1916

```
1914 Объявляет — const int32 ActiveAnimIndex = GetActiveTrainingInputAnimIndex();
1915 Возвращает (ActiveAnimIndex != INDEX_NONE && Samplers.IsValidIndex(ActiveAnimIndex)) ? Samplers[ActiveAnimIndex].Get() : nullptr
```

<a id="sym-79076"></a>

## UE::MLDeformer::FMLDeformerEditorModel::SetActiveTrainingInputAnimIndex

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 1918 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::SetActiveTrainingInputAnimIndex(int32 Index)
```

AST · строки 1918–1922

```
1920 Вызывает check(IsAnimIndexValid(Index))
1921 Записывает в ActiveTrainingInputAnimIndex значение Index
```

<a id="sym-79077"></a>

## UE::MLDeformer::FMLDeformerEditorModel::Render

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 1924 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 1924–2014

```
1926 Объявляет — FMLDeformerSampler* Sampler = GetSamplerForActiveAnim();
1929 Если (Sampler && !Sampler->IsInitialized())
1931   Объявляет — const int32 ActiveAnimIndex = GetActiveTrainingInputAnimIndex();
1932   Вызывает Sampler->Init(this, ActiveAnimIndex)
1933   Вызывает Sampler->SetVertexDeltaSpace(EVertexDeltaSpace::PostSkinning)
1934   Если (Sampler->IsInitialized())
1936     Вызывает SampleDeltas()
1940 Объявляет — const UMLDeformerVizSettings* VizSettings = Model->GetVizSettings();
1941 Если (Sampler && Sampler->IsInitialized() && VizSettings->GetVisualizationMode() == EMLDeformerVizMode::TrainingData)
1943   Объявляет — const TArray<float>& VertexDeltas = Sampler->GetVertexDeltas();
1944   Объявляет — const TArray<FVector3f>& LinearSkinnedPositions = Sampler->GetSkinnedVertexPositions();
1945   Объявляет — bool bDrawDeltas = VizSettings->GetDrawVertexDeltas();
1948   Объявляет — const FMLDeformerEditorActor* BaseActor = FindEditorActor(ActorID_Train_Base);
1949   Если (BaseActor)
1951     Обновляет bDrawDeltas операцией &= с !BaseActor->IsPlaying()
1954   Объявляет — USkeletalMesh* SkelMesh = Model->GetSkeletalMesh();
1955   Если (bDrawDeltas && Sampler->GetVertexDeltas().IsEmpty() && Model->GetSkeletalMesh() && SkelMesh->GetImportedModel())
1957     Вызывает SampleDeltas()
1960   Обновляет bDrawDeltas операцией &= с ((VertexDeltas.Num() / 3) == LinearSkinnedPositions.Num())
1963   Если (bDrawDeltas && Model->GetSkeletalMesh() && SkelMesh->GetImportedModel() && !IsScrubbingTimeline())
1965     Объявляет — const FLinearColor DeltasColor = FMLDeformerEditorStyle::Get().GetColor("MLDeformer.Deltas.Color");
1966     Объявляет — const FLinearColor DebugVectorsColor = FMLDeformerEditorStyle::Get().GetColor("MLDeformer.DebugVectors.Color");
1967     Объявляет — const FLinearColor DebugVectorsColor2 = FMLDeformerEditorStyle::Get().GetColor("MLDeformer.DebugVectors.Color2");
1968     Объявляет — const uint8 DepthGroup = VizSettings->GetXRayDeltas() ? 100 : 0;
1970     Объявляет — const int32 LOD = FindEditorActor(ActorID_Train_Base)->GetSkeletalMeshComponent()->GetPredictedLODLevel();
1971     Если (LODMappings.IsValidIndex(LOD))
1973       Объявляет — const TArray<int32>& Mapping = LODMappings[LOD].VtxMappingToLODZero;
1974       Объявляет — const FSkeletalMeshLODModel& LODModel = SkelMesh->GetImportedModel()->LODModels[LOD];
1977       Вызывает Sampler->ExtractSkinnedPositions(LOD, SkinnedPositions)
1980       Если (!Mapping.IsEmpty())
1982         Объявляет — const TArray<int32>& MeshToImportVertexMap = SkelMesh->GetImportedModel()->LODModels[0].MeshToImportVertexMap;
1983         Цикл — for (int32 RenderVertexIndex = 0; RenderVertexIndex < Mapping.Num(); ++RenderVertexIndex)
1985           Объявляет — const int32 LOD0VertexIndex = Mapping[RenderVertexIndex];
1986           Объявляет — const int32 VertexIndex = MeshToImportVertexMap[LOD0VertexIndex];
1987           Объявляет — const int32 ArrayIndex = 3 * VertexIndex;
1988           Объявляет — const FVector Delta( VertexDeltas[ArrayIndex], VertexDeltas[ArrayIndex + 1], VertexDeltas[ArrayIndex + 2]);
1994           Объявляет — const FVector VertexPos = (FVector)SkinnedPositions[LODModel.MeshToImportVertexMap[RenderVertexIndex]];
1995           Вызывает PDI->DrawLine(VertexPos, VertexPos + Delta, DeltasColor, DepthGroup)
1998       Иначе
2000         Цикл — for (int32 Index = 0; Index < LinearSkinnedPositions.Num(); ++Index)
2002           Объявляет — const int32 ArrayIndex = 3 * Index;
2003           Объявляет — const FVector Delta( VertexDeltas[ArrayIndex], VertexDeltas[ArrayIndex + 1], VertexDeltas[ArrayIndex + 2]);
2007           Объявляет — const FVector VertexPos = (FVector)LinearSkinnedPositions[Index];
2008           Вызывает PDI->DrawLine(VertexPos, VertexPos + Delta, DeltasColor, DepthGroup)
```

<a id="sym-79078"></a>

## UE::MLDeformer::FMLDeformerEditorModel::DrawPIEDebugActors

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2016 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::DrawPIEDebugActors()
```

AST · строки 2016–2060

```
2019 Объявляет — UMLDeformerVizSettings* VizSettings = Model->GetVizSettings();
2020 Если (Editor && VizSettings->GetDrawDebugActorBounds() && Editor->GetDebugWidget().IsValid())
2022   Объявляет — const AActor* ActiveDebugActor = Editor->GetDebugActor();
2024   Объявляет — FString Name;
2025   Объявляет — TSharedPtr<SMLDeformerDebugSelectionWidget> DebugWidget = Editor->GetDebugWidget();
2026   Перебор — for (TSharedPtr<FMLDeformerDebugActor> DebuggableActor : DebugWidget->GetActors())
2028     Если (!DebuggableActor.IsValid() || !IsValid(DebuggableActor->Actor) || !DebuggableActor->Actor->GetOuter())
2032       Переходит к следующей итерации — continue;
2036     Объявляет — const UWorld* World = DebuggableActor->Actor->GetWorld();
2037     Объявляет — FVector Center;
2038     Объявляет — FVector Extents;
2039     Вызывает DebuggableActor->Actor->GetActorBounds(true, Center, Extents, false)
2041     Объявляет — const FVector TextStart = DebuggableActor->Actor->GetTransform().GetTranslation();
2042     Записывает в Name значение DebuggableActor->Actor->GetName()
2043     Объявляет — FColor TextColor;
2044     Объявляет — FColor BoxColor;
2045     Если (DebuggableActor->Actor == ActiveDebugActor)
2047       Записывает в TextColor значение FColor::Yellow
2048       Записывает в BoxColor значение FColor::Green
2050     Иначе
2052       Записывает в TextColor значение FColor::White
2053       Записывает в BoxColor значение VizSettings->GetDebugBoundsColor()
2056     Вызывает DrawDebugBox(World, Center, Extents, BoxColor, false)
2057     Вызывает DrawDebugString(World, TextStart, Name, nullptr, TextColor, 0.0f, false, 1.0f)
```

<a id="sym-79079"></a>

## UE::MLDeformer::FMLDeformerEditorModel::SampleDeltas

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2062 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::SampleDeltas()
```

AST · строки 2062–2081

```
2064 Объявляет — UMLDeformerVizSettings* VizSettings = Model->GetVizSettings();
2065 Вызывает ClampCurrentTrainingFrameIndex()
2067 Объявляет — FMLDeformerSampler* Sampler = GetSamplerForActiveAnim();
2070 Если (Editor->GetPersonaToolkitPointer() != nullptr && Sampler && !Sampler->IsInitialized())
2072   Объявляет — const int32 ActiveAnimIndex = GetActiveTrainingInputAnimIndex();
2073   Вызывает Sampler->Init(this, ActiveAnimIndex)
2076 Если (Sampler && Sampler->IsInitialized())
2078   Вызывает Sampler->SetVertexDeltaSpace(EVertexDeltaSpace::PostSkinning)
2079   Вызывает Sampler->Sample(VizSettings->GetTrainingFrameNumber())
```

<a id="sym-79080"></a>

## UE::MLDeformer::FMLDeformerEditorModel::CheckTrainingDataFrameChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2083 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::CheckTrainingDataFrameChanged()
```

AST · строки 2083–2091

```
2085 Объявляет — UMLDeformerVizSettings* VizSettings = Model->GetVizSettings();
2086 Вызывает ClampCurrentTrainingFrameIndex()
2087 Если (CurrentTrainingFrame != VizSettings->GetTrainingFrameNumber())
2089   Вызывает OnTrainingDataFrameChanged()
```

<a id="sym-79081"></a>

## UE::MLDeformer::FMLDeformerEditorModel::OnTrainingDataFrameChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2093 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::OnTrainingDataFrameChanged()
```

AST · строки 2093–2106

```
2095 Объявляет — UMLDeformerVizSettings* VizSettings = Model->GetVizSettings();
2098 Если (CurrentTrainingFrame != VizSettings->GetTrainingFrameNumber())
2100   Записывает в CurrentTrainingFrame значение VizSettings->GetTrainingFrameNumber()
2101   Если (VizSettings->GetDrawVertexDeltas() && VizSettings->GetVisualizationMode() == EMLDeformerVizMode::TrainingData)
2103     Вызывает SampleDeltas()
```

<a id="sym-79082"></a>

## UE::MLDeformer::FMLDeformerEditorModel::RefreshMLDeformerComponents

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2108 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::RefreshMLDeformerComponents()
```

AST · строки 2108–2146

```
2111 Объявляет — FMLDeformerEditorActor* EditorActor = FindEditorActor(ActorID_Test_MLDeformed);
2112 Если (EditorActor && EditorActor->GetMLDeformerComponent())
2114   Объявляет — USkeletalMeshComponent* SkelMeshComponent = EditorActor ? EditorActor->GetSkeletalMeshComponent() : nullptr;
2115   Объявляет — UMLDeformerAsset* DeformerAsset = GetModel()->GetDeformerAsset();
2116   Вызывает EditorActor->GetMLDeformerComponent()->SetupComponent(DeformerAsset, SkelMeshComponent)
2117   Объявляет — UMLDeformerModelInstance* ModelInstance = EditorActor->GetMLDeformerComponent()->GetModelInstance();
2118   Если (ModelInstance)
2120     Вызывает ModelInstance->UpdateCompatibilityStatus()
2125 Перебор — for (FMLDeformerEditorActor* CompareEditorActor : EditorActors)
2127   Если (CompareEditorActor->GetTypeID() != ActorID_Test_Compare)
2129     Переходит к следующей итерации — continue;
2132   Объявляет — const int32 InstanceIndex = CompareEditorActor->GetActorTypeInstanceIndex();
2133   Объявляет — const FMLDeformerCompareActor& CompareActor = Model->GetVizSettings()->GetCompareActors()[InstanceIndex];
2135   Если (CompareEditorActor->GetMLDeformerComponent())
2137     Объявляет — USkeletalMeshComponent* SkelMeshComponent = CompareEditorActor->GetSkeletalMeshComponent();
2138     Объявляет — UMLDeformerAsset* DeformerAsset = CompareActor.DeformerAsset.LoadSynchronous();
2139     Если (!IsCompatibleDeformer(DeformerAsset))
2141       Записывает в DeformerAsset значение nullptr
2143     Вызывает CompareEditorActor->GetMLDeformerComponent()->SetupComponent(DeformerAsset, SkelMeshComponent)
```

<a id="sym-79083"></a>

## UE::MLDeformer::FMLDeformerEditorModel::CreateHeatMapMaterial

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2148 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::CreateHeatMapMaterial()
```

AST · строки 2148–2153

```
2150 Объявляет — const FString HeatMapMaterialPath = GetHeatMapMaterialPath();
2151 Объявляет — UObject* MaterialObject = StaticLoadObject(UMaterial::StaticClass(), nullptr, *HeatMapMaterialPath);
2152 Записывает в HeatMapMaterial значение Cast<UMaterial>(MaterialObject)
```

<a id="sym-79084"></a>

## UE::MLDeformer::FMLDeformerEditorModel::CreateHeatMapDeformerGraph

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2155 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::CreateHeatMapDeformerGraph()
```

AST · строки 2155–2178

```
2157 Объявляет — const FString HeatMapDeformerPath = GetHeatMapDeformerGraphPath();
2158 Если (!HeatMapDeformerPath.IsEmpty())
2160   Объявляет — UObject* DeformerObject = StaticLoadObject(UMeshDeformer::StaticClass(), nullptr, *HeatMapDeformerPath);
2161   Записывает в HeatMapDeformerGraph значение Cast<UMeshDeformer>(DeformerObject)
2163 Иначе
2165   Записывает в HeatMapDeformerGraph значение nullptr
2168 Объявляет — const FString HeatMapDeformerDualQuatPath = GetHeatMapDeformerGraphDualQuatPath();
2169 Если (!HeatMapDeformerDualQuatPath.IsEmpty())
2171   Объявляет — UObject* DeformerObjectDualQuat = StaticLoadObject(UMeshDeformer::StaticClass(), nullptr, *HeatMapDeformerDualQuatPath);
2172   Записывает в HeatMapDeformerGraphDualQuat значение Cast<UMeshDeformer>(DeformerObjectDualQuat)
2174 Иначе
2176   Записывает в HeatMapDeformerGraphDualQuat значение nullptr
```

<a id="sym-79085"></a>

## UE::MLDeformer::FMLDeformerEditorModel::CreateHeatMapAssets

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2180 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::CreateHeatMapAssets()
```

AST · строки 2180–2184

```
2182 Вызывает CreateHeatMapMaterial()
2183 Вызывает CreateHeatMapDeformerGraph()
```

<a id="sym-79086"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetActiveHeatMapDeformer

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2186 · function

```
UMeshDeformer * UE::MLDeformer::FMLDeformerEditorModel::GetActiveHeatMapDeformer() const
```

AST · строки 2186–2189

```
2188 Возвращает HeatMapDeformerGraph
```

<a id="sym-79087"></a>

## UE::MLDeformer::FMLDeformerEditorModel::SetHeatMapMaterialEnabled

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2191 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::SetHeatMapMaterialEnabled(bool bEnabled)
```

AST · строки 2191–2216

```
2193 Объявляет — FMLDeformerEditorActor* EditorActor = FindEditorActor(ActorID_Test_MLDeformed);
2194 Если (EditorActor == nullptr)
2196   Завершает вызов без значения
2199 Объявляет — USkeletalMeshComponent* Component = EditorActor->GetSkeletalMeshComponent();
2200 Если (Component)
2202   Если (bEnabled)
2204     Цикл — for (int32 Index = 0; Index < Component->GetNumMaterials(); ++Index)
2206       Вызывает Component->SetMaterial(Index, HeatMapMaterial)
2209   Иначе
2211     Вызывает Component->EmptyOverrideMaterials()
2215 Вызывает UpdateDeformerGraph()
```

<a id="sym-79088"></a>

## UE::MLDeformer::FMLDeformerEditorModel::LoadDefaultDeformerGraph

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2218 · function

```
UMeshDeformer * UE::MLDeformer::FMLDeformerEditorModel::LoadDefaultDeformerGraph() const
```

AST · строки 2218–2237

```
2220 Объявляет — const FString GraphAssetPath = Model->GetDefaultDeformerGraphAssetPath();
2221 Если (!GraphAssetPath.IsEmpty())
2223   Объявляет — UObject* Object = StaticLoadObject(UMeshDeformer::StaticClass(), nullptr, *GraphAssetPath);
2224   Объявляет — UMeshDeformer* DeformerGraph = Cast<UMeshDeformer>(Object);
2225   Если (DeformerGraph == nullptr)
2227     Вызывает UE_LOGF(LogMLDeformer, Warning, "Failed to load default Mesh Deformer from: %ls", *GraphAssetPath)
2229   Иначе
2231     Вызывает UE_LOGF(LogMLDeformer, Verbose, "Loaded default Mesh Deformer from: %ls", *GraphAssetPath)
2233   Возвращает DeformerGraph
2236 Возвращает nullptr
```

<a id="sym-79089"></a>

## UE::MLDeformer::FMLDeformerEditorModel::SetDefaultDeformerGraphIfNeeded

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2239 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::SetDefaultDeformerGraphIfNeeded()
```

AST · строки 2239–2248

```
2242 Объявляет — UMLDeformerVizSettings* VizSettings = Model->GetVizSettings();
2243 Если (VizSettings && VizSettings->GetDeformerGraph() == nullptr)
2245   Объявляет — UMeshDeformer* DefaultGraph = LoadDefaultDeformerGraph();
2246   Вызывает VizSettings->SetDeformerGraph(DefaultGraph)
```

<a id="sym-79090"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetOverlayText

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2250 · function

```
FText UE::MLDeformer::FMLDeformerEditorModel::GetOverlayText() const
```

AST · строки 2250–2267

```
2252 Объявляет — const FMLDeformerEditorActor* EditorActor = FindEditorActor(ActorID_Test_MLDeformed);
2253 Объявляет — const UMLDeformerComponent* DeformerComponent = EditorActor ? EditorActor->GetMLDeformerComponent() : nullptr;
2254 Если (DeformerComponent)
2256   Объявляет — const UMLDeformerModelInstance* ModelInstance = DeformerComponent->GetModelInstance();
2257   Если (ModelInstance && ModelInstance->GetSkeletalMeshComponent() && ModelInstance->GetSkeletalMeshComponent()->GetSkeletalMeshAsset() && !ModelInstance->IsCompatible() )
2262     Возвращает FText::FromString( ModelInstance->GetCompatibilityErrorText() )
2266 Возвращает FText::GetEmpty()
```

<a id="sym-79091"></a>

## UE::MLDeformer::FMLDeformerEditorModel::UpdateDeformerGraph

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2269 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::UpdateDeformerGraph()
```

AST · строки 2269–2315

```
2271 Объявляет — UMLDeformerVizSettings* VizSettings = Model->GetVizSettings();
2273 Объявляет — FMLDeformerEditorActor* EditorActor = FindEditorActor(ActorID_Test_MLDeformed);
2274 Если (EditorActor && EditorActor->GetMLDeformerComponent())
2276   Объявляет — USkeletalMeshComponent* SkelMeshComponent = EditorActor->GetSkeletalMeshComponent();
2277   Если (SkelMeshComponent)
2279     Объявляет — UMeshDeformer* MeshDeformer = IsTrained() ? VizSettings->GetDeformerGraph() : nullptr;
2280     Объявляет — const bool bUseHeatMapDeformer = VizSettings->GetShowHeatMap();
2281     Вызывает SkelMeshComponent->SetMeshDeformer(bUseHeatMapDeformer ? GetActiveHeatMapDeformer() : MeshDeformer)
2286 Перебор — for (FMLDeformerEditorActor* CompareEditorActor : EditorActors)
2288   Если (CompareEditorActor->GetTypeID() != ActorID_Test_Compare)
2290     Переходит к следующей итерации — continue;
2293   Если (CompareEditorActor->GetMLDeformerComponent())
2295     Объявляет — const int32 InstanceIndex = CompareEditorActor->GetActorTypeInstanceIndex();
2296     Объявляет — const FMLDeformerCompareActor& CompareActor = VizSettings->GetCompareActors()[InstanceIndex];
2298     Объявляет — USkeletalMeshComponent* SkelMeshComponent = CompareEditorActor->GetSkeletalMeshComponent();
2299     Если (SkelMeshComponent)
2301       Объявляет — const UMLDeformerAsset* Asset = CompareActor.DeformerAsset.LoadSynchronous();
2302       Если (Asset && Asset->GetModel())
2304         Объявляет — UMeshDeformer* MeshDeformer = Asset->GetModel()->GetVizSettings()->GetDeformerGraph();
2305         Объявляет — const bool bUseHeatMapDeformer = VizSettings->GetShowHeatMap();
2310         Вызывает SkelMeshComponent->SetMeshDeformer(bUseHeatMapDeformer ? HeatMapDeformerGraph.Get() : MeshDeformer)
```

<a id="sym-79092"></a>

## UE::MLDeformer::FMLDeformerEditorModel::OnPostTraining

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2317 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::OnPostTraining(ETrainingResult TrainingResult,bool bUsePartiallyTrainedWhenAborted)
```

AST · строки 2317–2328

```
2319 Объявляет — FMLDeformerSampler* Sampler = GetSamplerForActiveAnim();
2320 Если (Sampler)
2322   Вызывает Sampler->SetVertexDeltaSpace(EVertexDeltaSpace::PostSkinning)
2324 Вызывает SampleDeltas()
2325 Вызывает Model->InitGPUData()
2326 Вызывает UpdateMemoryUsage()
2327 Вызывает RefreshMLDeformerComponents()
```

<a id="sym-79093"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetTimelineEditorActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2330 · function

```
FMLDeformerEditorActor * UE::MLDeformer::FMLDeformerEditorModel::GetTimelineEditorActor() const
```

AST · строки 2330–2342

```
2332 Объявляет — const UMLDeformerVizSettings* VizSettings = Model->GetVizSettings();
2333 Если (VizSettings->GetVisualizationMode() == EMLDeformerVizMode::TrainingData)
2335   Возвращает FindEditorActor(ActorID_Train_GroundTruth)
2337 Иначе
2337   Если (VizSettings->GetVisualizationMode() == EMLDeformerVizMode::TestData)
2339     Возвращает FindEditorActor(ActorID_Test_GroundTruth)
2341 Возвращает nullptr
```

<a id="sym-79094"></a>

## UE::MLDeformer::FMLDeformerEditorModel::IsEditorReadyForTrainingBasicChecks

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2344 · function

```
bool UE::MLDeformer::FMLDeformerEditorModel::IsEditorReadyForTrainingBasicChecks()
```

AST · строки 2344–2377

```
2346 Объявляет — bool bHasTrainingAnim = false;
2347 Объявляет — const int32 NumAnims = GetNumTrainingInputAnims();
2348 Цикл — for (int32 AnimIndex = 0; AnimIndex < NumAnims; ++AnimIndex)
2350   Объявляет — const FMLDeformerTrainingInputAnim* Anim = this->GetTrainingInputAnim(AnimIndex);
2351   Если (Anim && Anim->IsEnabled())
2353     Если (Anim->IsValid())
2355       Записывает в bHasTrainingAnim значение true
2356       Выходит из ближайшего цикла или switch — break;
2362 Если (!Model->HasTrainingGroundTruth() || !bHasTrainingAnim || Model->GetSkeletalMesh() == nullptr || GetNumTrainingFrames() == 0)
2367   Возвращает false
2371 Если (GetEditorInputInfo()->IsEmpty())
2373   Возвращает false
2376 Возвращает true
```

<a id="sym-79095"></a>

## UE::MLDeformer::FMLDeformerEditorModel::UpdateMemoryUsage

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2379 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::UpdateMemoryUsage()
```

Передаёт управление Model->InvalidateMemUsage без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2379–2382

```
2381 Вызывает Model->InvalidateMemUsage()
```

<a id="sym-79096"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetActiveTrainingInputAnimSequence

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2384 · function

```
UAnimSequence * UE::MLDeformer::FMLDeformerEditorModel::GetActiveTrainingInputAnimSequence() const
```

AST · строки 2384–2396

```
2386 Объявляет — const int32 ActiveIndex = GetActiveTrainingInputAnimIndex();
2387 Если (ActiveIndex != INDEX_NONE)
2389   Объявляет — FMLDeformerTrainingInputAnim* Anim = GetTrainingInputAnim(ActiveIndex);
2390   Если (Anim)
2392     Возвращает Anim->GetAnimSequence()
2395 Возвращает nullptr
```

<a id="sym-79097"></a>

## UE::MLDeformer::FMLDeformerEditorModel::TriggerInputAssetChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2398 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::TriggerInputAssetChanged(bool bRefreshVizSettings)
```

AST · строки 2398–2416

```
2400 Вызывает OnInputAssetsChanged()
2401 Вызывает OnPostInputAssetChanged()
2402 Вызывает UpdateMemoryUsage()
2404 Если (Editor->GetModelDetailsView())
2406   Вызывает Editor->GetModelDetailsView()->ForceRefresh()
2409 Если (bRefreshVizSettings)
2411   Если (Editor->GetVizSettingsDetailsView())
2413     Вызывает Editor->GetVizSettingsDetailsView()->ForceRefresh()
```

<a id="sym-79098"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetNumCurvesOnSkeletalMesh

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2418 · function

```
int32 UE::MLDeformer::FMLDeformerEditorModel::GetNumCurvesOnSkeletalMesh(USkeletalMesh * SkelMesh) const
```

AST · строки 2418–2430

```
2420 Если (SkelMesh)
2422   Объявляет — const USkeleton* Skeleton = SkelMesh->GetSkeleton();
2423   Если (Skeleton)
2425     Возвращает Skeleton->GetNumCurveMetaData()
2429 Возвращает 0
```

<a id="sym-79099"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetHeatMapMaterialPath

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2432 · function

```
FString UE::MLDeformer::FMLDeformerEditorModel::GetHeatMapMaterialPath() const
```

AST · строки 2432–2435

```
2434 Возвращает FString(TEXT("/MLDeformerFramework/Materials/MLDeformerHeatMapMat.MLDeformerHeatMapMat"))
```

<a id="sym-79100"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetHeatMapDeformerGraphPath

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2437 · function

```
FString UE::MLDeformer::FMLDeformerEditorModel::GetHeatMapDeformerGraphPath() const
```

AST · строки 2437–2440

```
2439 Возвращает FString(TEXT("/MLDeformerFramework/Deformers/DG_MLDeformerModel_HeatMap.DG_MLDeformerModel_HeatMap"))
```

<a id="sym-79101"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetHeatMapDeformerGraphDualQuatPath

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2442 · function

```
FString UE::MLDeformer::FMLDeformerEditorModel::GetHeatMapDeformerGraphDualQuatPath() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2442–2445

```
2444 Возвращает FString()
```

<a id="sym-79102"></a>

## UE::MLDeformer::FMLDeformerEditorModel::RefreshInputWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2447 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::RefreshInputWidget()
```

AST · строки 2447–2453

```
2449 Если (InputWidget.IsValid())
2451   Вызывает InputWidget->Refresh()
```

<a id="sym-79103"></a>

## UE::MLDeformer::FMLDeformerEditorModel::CreateInputWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2455 · function

```
TSharedPtr<SMLDeformerInputWidget> UE::MLDeformer::FMLDeformerEditorModel::CreateInputWidget()
```

AST · строки 2455–2459

```
2457 Возвращает SNew(SMLDeformerInputWidget) .EditorModel(this)
```

<a id="sym-79104"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetAnimSequence

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2461 · function

```
const UAnimSequence * UE::MLDeformer::FMLDeformerEditorModel::GetAnimSequence() const
```

AST · строки 2461–2476

```
2463 Если (GetModel())
2465   Объявляет — const UMLDeformerVizSettings* VizSettings = GetModel()->GetVizSettings();
2466   Если (VizSettings->GetVisualizationMode() == EMLDeformerVizMode::TrainingData)
2468     Возвращает GetActiveTrainingInputAnimSequence()
2470   Иначе
2470     Если (VizSettings->GetVisualizationMode() == EMLDeformerVizMode::TestData)
2472       Возвращает GetModel()->GetVizSettings()->GetTestAnimSequence()
2475 Возвращает nullptr
```

<a id="sym-79105"></a>

## UE::MLDeformer::FMLDeformerEditorModel::UpdateRanges

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2478 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::UpdateRanges()
```

AST · строки 2478–2489

```
2480 Записывает в ViewRange значение TRange<double>(0.0, 100.0)
2481 Записывает в WorkingRange значение TRange<double>(0.0, 100.0)
2482 Записывает в PlaybackRange значение TRange<double>(0.0, 100.0)
2483 Объявляет — const UAnimSequence* AnimSeq = GetAnimSequence();
2484 Объявляет — const double Duration = AnimSeq ? AnimSeq->GetPlayLength() : 0.0;
2485 Записывает в ViewRange значение TRange<double>(0.0, Duration)
2486 Записывает в WorkingRange значение ViewRange
2487 Записывает в PlaybackRange значение WorkingRange
2488 Вызывает ClampCurrentTrainingFrameIndex()
```

<a id="sym-79106"></a>

## UE::MLDeformer::FMLDeformerEditorModel::HandleModelChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2491 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::HandleModelChanged()
```

Передаёт управление UpdateRanges без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2491–2494

```
2493 Вызывает UpdateRanges()
```

<a id="sym-79107"></a>

## UE::MLDeformer::FMLDeformerEditorModel::HandleVizModeChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2496 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::HandleVizModeChanged(EMLDeformerVizMode Mode)
```

AST · строки 2496–2505

```
2498 Вызывает UpdateRanges()
2503 Вызывает UpdatePreviewScene()
2504 Вызывает TriggerInputAssetChanged()
```

<a id="sym-79108"></a>

## UE::MLDeformer::FMLDeformerEditorModel::UpdatePreviewScene

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2507 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::UpdatePreviewScene()
```

AST · строки 2507–2537

```
2509 Объявляет — FMLDeformerEditorActor* EditorActor = nullptr;
2510 Объявляет — UAnimationAsset* AnimAsset = nullptr;
2511 Объявляет — const EMLDeformerVizMode Mode = Model->GetVizSettings()->GetVisualizationMode();
2512 Если (Mode == EMLDeformerVizMode::TrainingData)
2514   Записывает в EditorActor значение FindEditorActor(ActorID_Train_Base)
2515   Записывает в AnimAsset значение this->GetActiveTrainingInputAnimSequence()
2517 Иначе
2517   Если (Mode == EMLDeformerVizMode::TestData)
2519     Записывает в EditorActor значение FindEditorActor(ActorID_Test_MLDeformed)
2520     Записывает в AnimAsset значение Model->GetVizSettings()->GetTestAnimSequence()
2523 Объявляет — IPersonaToolkit* ToolkitPtr = GetEditor()->GetPersonaToolkitPointer();
2524 Если (EditorActor && ToolkitPtr)
2526   Объявляет — IPersonaPreviewScene& Scene = ToolkitPtr->GetPreviewScene().Get();
2527   Вызывает Scene.SetActor(EditorActor->GetActor())
2528   Вызывает Scene.SetSelectedActor(EditorActor->GetActor())
2529   Объявляет — UDebugSkelMeshComponent* SkelMeshComponent = EditorActor->GetSkeletalMeshComponent();
2530   Если (SkelMeshComponent)
2532     Вызывает Scene.SetPreviewMeshComponent(SkelMeshComponent)
2533     Вызывает Scene.SetPreviewMesh(SkelMeshComponent->GetSkeletalMeshAsset())
2535   Вызывает Scene.SetPreviewAnimationAsset(AnimAsset)
```

<a id="sym-79109"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetViewRange

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2540 · function

```
TRange<double> UE::MLDeformer::FMLDeformerEditorModel::GetViewRange() const
```

AST · строки 2540–2543

```
2542 Возвращает ViewRange
```

<a id="sym-79110"></a>

## UE::MLDeformer::FMLDeformerEditorModel::SetViewRange

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2545 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::SetViewRange(TRange<double> InRange)
```

AST · строки 2545–2557

```
2547 Записывает в ViewRange значение InRange
2549 Если (WorkingRange.HasLowerBound() && WorkingRange.HasUpperBound())
2551   Записывает в WorkingRange значение TRange<double>::Hull(WorkingRange, ViewRange)
2553 Иначе
2555   Записывает в WorkingRange значение ViewRange
```

<a id="sym-79111"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetWorkingRange

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2559 · function

```
TRange<double> UE::MLDeformer::FMLDeformerEditorModel::GetWorkingRange() const
```

AST · строки 2559–2562

```
2561 Возвращает WorkingRange
```

<a id="sym-79112"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetPlaybackRange

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2564 · function

```
TRange<FFrameNumber> UE::MLDeformer::FMLDeformerEditorModel::GetPlaybackRange() const
```

AST · строки 2564–2569

```
2566 Объявляет — const int32 Resolution = GetTickResolution();
2567 Возвращает TRange<FFrameNumber>(FFrameNumber(FMath::RoundToInt32(PlaybackRange.GetLowerBoundValue() * (double)Resolution)), FFrameNumber(FMath::RoundToInt32(PlaybackRange.GetUpperBoundValue() * (double)Resolution)))
```

<a id="sym-79113"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetTicksPerFrame

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2571 · function

```
int32 UE::MLDeformer::FMLDeformerEditorModel::GetTicksPerFrame() const
```

AST · строки 2571–2576

```
2574 Объявляет — const int32 TimelineScrubSnapValue = 1000;
2575 Возвращает TimelineScrubSnapValue
```

<a id="sym-79114"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetTickResScrubPosition

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2578 · function

```
FFrameNumber UE::MLDeformer::FMLDeformerEditorModel::GetTickResScrubPosition() const
```

AST · строки 2578–2593

```
2580 Объявляет — const double Resolution = GetTickResolution();
2581 Объявляет — const UMLDeformerVizSettings* VizSettings = GetModel()->GetVizSettings();
2582 Объявляет — double TrainingFrameNumber = 0.0;
2583 Если (VizSettings->GetVisualizationMode() == EMLDeformerVizMode::TrainingData)
2585   Записывает в TrainingFrameNumber значение GetTrainingFrameAtTime(CalcTimelinePosition())
2587 Иначе
2587   Если (VizSettings->GetVisualizationMode() == EMLDeformerVizMode::TestData)
2589     Записывает в TrainingFrameNumber значение GetTestFrameAtTime(CalcTimelinePosition())
2591 Объявляет — FFrameNumber FrameNumber = (int32)(TrainingFrameNumber * Resolution / (double)GetFrameRate());
2592 Возвращает FrameNumber
```

<a id="sym-79115"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetScrubTime

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2595 · function

```
float UE::MLDeformer::FMLDeformerEditorModel::GetScrubTime() const
```

AST · строки 2595–2598

```
2597 Возвращает (float)ScrubPosition.AsDecimal() / (float)GetFrameRate()
```

<a id="sym-79116"></a>

## UE::MLDeformer::FMLDeformerEditorModel::SetScrubPosition

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2600 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::SetScrubPosition(FFrameTime NewScrubPosition,bool bIsScrubbing)
```

AST · строки 2600–2614

```
2602 Объявляет — const double FrameNumber = NewScrubPosition.AsDecimal() * (double)GetFrameRate() / (double)GetTickResolution();
2603 Записывает в ScrubPosition.FrameNumber значение (int32)FrameNumber
2605 Объявляет — const UMLDeformerVizSettings* VizSettings = GetModel()->GetVizSettings();
2606 Если (VizSettings->GetVisualizationMode() == EMLDeformerVizMode::TrainingData)
2608   Вызывает SetTrainingFrame(ScrubPosition.FrameNumber.Value, bIsScrubbing)
2610 Иначе
2610   Если (VizSettings->GetVisualizationMode() == EMLDeformerVizMode::TestData)
2612     Вызывает SetTestFrame(ScrubPosition.FrameNumber.Value, bIsScrubbing)
```

<a id="sym-79117"></a>

## UE::MLDeformer::FMLDeformerEditorModel::SetScrubPosition

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2616 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::SetScrubPosition(FFrameNumber NewScrubPosition,bool bIsScrubbing)
```

AST · строки 2616–2631

```
2618 Объявляет — const double Resolution = GetTickResolution();
2619 Объявляет — const double ClampedValue = FMath::Clamp((double)NewScrubPosition.Value, PlaybackRange.GetLowerBoundValue() * Resolution, PlaybackRange.GetUpperBoundValue() * Resolution);
2620 Объявляет — const int32 FrameValue = ClampedValue * (double)GetFrameRate() / Resolution;
2622 Объявляет — const UMLDeformerVizSettings* VizSettings = GetModel()->GetVizSettings();
2623 Если (VizSettings->GetVisualizationMode() == EMLDeformerVizMode::TrainingData)
2625   Вызывает SetTrainingFrame(FrameValue, bIsScrubbing)
2627 Иначе
2627   Если (VizSettings->GetVisualizationMode() == EMLDeformerVizMode::TestData)
2629     Вызывает SetTestFrame(FrameValue, bIsScrubbing)
```

<a id="sym-79118"></a>

## UE::MLDeformer::FMLDeformerEditorModel::SetDisplayFrames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2633 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::SetDisplayFrames(bool bInDisplayFrames)
```

Выполняет присваивание bDisplayFrames из bInDisplayFrames. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2633–2636

```
2635 Записывает в bDisplayFrames значение bInDisplayFrames
```

<a id="sym-79119"></a>

## UE::MLDeformer::FMLDeformerEditorModel::IsDisplayingFrames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2638 · function

```
bool UE::MLDeformer::FMLDeformerEditorModel::IsDisplayingFrames() const
```

AST · строки 2638–2641

```
2640 Возвращает bDisplayFrames
```

<a id="sym-79120"></a>

## UE::MLDeformer::FMLDeformerEditorModel::HandleViewRangeChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2643 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::HandleViewRangeChanged(TRange<double> InRange)
```

Передаёт управление SetViewRange с аргументами InRange. Сам вызов записан как отдельная инструкция.

AST · строки 2643–2646

```
2645 Вызывает SetViewRange(InRange)
```

<a id="sym-79121"></a>

## UE::MLDeformer::FMLDeformerEditorModel::HandleWorkingRangeChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2648 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::HandleWorkingRangeChanged(TRange<double> InRange)
```

Выполняет присваивание WorkingRange из InRange. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2648–2651

```
2650 Записывает в WorkingRange значение InRange
```

<a id="sym-79122"></a>

## UE::MLDeformer::FMLDeformerEditorModel::CalcTimelinePosition

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2653 · function

```
double UE::MLDeformer::FMLDeformerEditorModel::CalcTimelinePosition() const
```

AST · строки 2653–2665

```
2655 Объявляет — const UMLDeformerVizSettings* VizSettings = GetModel()->GetVizSettings();
2656 Если (VizSettings->GetVisualizationMode() == EMLDeformerVizMode::TrainingData)
2658   Возвращает CalcTrainingTimelinePosition()
2660 Иначе
2660   Если (VizSettings->GetVisualizationMode() == EMLDeformerVizMode::TestData)
2662     Возвращает CalcTestTimelinePosition()
2664 Возвращает 0.0
```

<a id="sym-79123"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetFrameRate

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2667 · function

```
double UE::MLDeformer::FMLDeformerEditorModel::GetFrameRate() const
```

AST · строки 2667–2678

```
2669 Объявляет — const UAnimSequence* AnimSequence = GetAnimSequence();
2670 Если (AnimSequence)
2672   Возвращает AnimSequence->GetSamplingFrameRate().AsDecimal()
2674 Иначе
2676   Возвращает 30.0
```

<a id="sym-79124"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetTickResolution

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2680 · function

```
int32 UE::MLDeformer::FMLDeformerEditorModel::GetTickResolution() const
```

AST · строки 2680–2683

```
2682 Возвращает FMath::RoundToInt32((double)GetTicksPerFrame() * GetFrameRate())
```

<a id="sym-79125"></a>

## UE::MLDeformer::FMLDeformerEditorModel::OnPostEditChangeProperty

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2685 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::OnPostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 2685–2694

```
2687 Объявляет — const FProperty* Property = PropertyChangedEvent.Property;
2688 Если (Property == nullptr)
2690   Завершает вызов без значения
2693 Вызывает OnPropertyChanged(PropertyChangedEvent)
```

<a id="sym-79126"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetTrainedNetworkOnnxFile

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2696 · function

```
FString UE::MLDeformer::FMLDeformerEditorModel::GetTrainedNetworkOnnxFile() const
```

AST · строки 2696–2703

```
2698 Объявляет — const FString ClassName = Model->GetClass()->GetFName().ToString();
2702 Возвращает FString::Printf(TEXT("%s%s/%s.onnx"), *FPaths::ProjectIntermediateDir(), *ClassName, *ClassName)
```

<a id="sym-79127"></a>

## UE::MLDeformer::FMLDeformerEditorModel::Train

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2705 · function

```
ETrainingResult UE::MLDeformer::FMLDeformerEditorModel::Train()
```

AST · строки 2705–2709

```
2707 Вызывает UE_LOGF(LogMLDeformer, Warning, "Please override the FMLDeformerEditorModel::Train() method inside your derived editor model class.")
2708 Возвращает ETrainingResult::Success
```

<a id="sym-79128"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetNumTrainingFrames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2711 · function

```
int32 UE::MLDeformer::FMLDeformerEditorModel::GetNumTrainingFrames() const
```

AST · строки 2711–2714

```
2713 Возвращает NumTrainingFrames
```

<a id="sym-79129"></a>

## UE::MLDeformer::FMLDeformerEditorModel::UpdateNumTrainingFrames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2716 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::UpdateNumTrainingFrames()
```

AST · строки 2716–2720

```
2718 Записывает в NumTrainingFrames значение 0
2719 Вызывает UE_LOGF(LogMLDeformer, Warning, "Please override the FMLDeformerEditorModel::UpdateNumTrainingFrames() inside your model.")
```

<a id="sym-79130"></a>

## UE::MLDeformer::FMLDeformerEditorModel::FindMLDeformerComponent

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2722 · function

```
UMLDeformerComponent * UE::MLDeformer::FMLDeformerEditorModel::FindMLDeformerComponent(int32 ActorID) const
```

AST · строки 2722–2730

```
2724 Объявляет — const FMLDeformerEditorActor* EditorActor = FindEditorActor(ActorID);
2725 Если (EditorActor)
2727   Возвращает EditorActor->GetMLDeformerComponent()
2729 Возвращает nullptr
```

<a id="sym-79131"></a>

## UE::MLDeformer::FMLDeformerEditorModel::AddCompareActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2732 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::AddCompareActor(int32 ArrayIndex)
```

AST · строки 2732–2799

```
2735 Перебор — for (FMLDeformerEditorActor* EditorActor : EditorActors)
2737   Если (EditorActor->GetTypeID() == ActorID_Test_Compare)
2739     Если (EditorActor->GetActorTypeInstanceIndex() >= ArrayIndex)
2741       Вызывает EditorActor->SetActorTypeInstanceIndex(EditorActor->GetActorTypeInstanceIndex() + 1)
2746 Объявляет — const FLinearColor MLDeformedWireColor = FMLDeformerEditorStyle::Get().GetColor("MLDeformer.MLCompareMesh.WireframeColor");
2747 Объявляет — USkeletalMesh* SkelMesh = Model->GetSkeletalMesh();
2749 Объявляет — TArray<FMLDeformerCompareActor>& CompareActors = Model->GetVizSettings()->GetCompareActors();
2750 Объявляет — FMLDeformerCompareActor& CompareActor = CompareActors[ArrayIndex];
2753 Объявляет — FActorSpawnParameters SpawnParams;
2754 Объявляет — UWorld* World = GetWorld();
2755 Записывает в SpawnParams.Name значение MakeUniqueObjectName(World, AActor::StaticClass(), "Test Compare Actor")
2756 Объявляет — AActor* Actor = World->SpawnActor<AActor>(SpawnParams);
2757 Вызывает Actor->SetFlags(RF_Transient)
2760 Объявляет — UDebugSkelMeshComponent* SkelMeshComponent = NewObject<UDebugSkelMeshComponent>(Actor);
2761 Объявляет — UMLDeformerAsset* DeformerAsset = CompareActor.DeformerAsset.LoadSynchronous();
2762 Если (!IsCompatibleDeformer(DeformerAsset))
2764   Записывает в SkelMesh значение nullptr
2766 Вызывает SkelMeshComponent->SetSkeletalMesh(SkelMesh)
2767 Вызывает Actor->SetRootComponent(SkelMeshComponent)
2768 Вызывает SkelMeshComponent->RegisterComponent()
2769 Вызывает SkelMeshComponent->SetWireframeMeshOverlayColor(MLDeformedWireColor)
2770 Вызывает SkelMeshComponent->SetVisibility(false)
2771 Вызывает SkelMeshComponent->MarkRenderStateDirty()
2772 Если (SkelMeshComponent->GetAnimInstance())
2774   Вызывает SkelMeshComponent->GetAnimInstance()->GetRequiredBones().SetUseRAWData(true)
2778 Объявляет — UMLDeformerAsset* FinalDeformerAsset = IsCompatibleDeformer(DeformerAsset) ? DeformerAsset : nullptr;
2779 Объявляет — UMLDeformerComponent* MLDeformerComponent = NewObject<UMLDeformerComponent>(Actor);
2780 Вызывает MLDeformerComponent->SetSuppressMeshDeformerLogWarnings(true)
2781 Вызывает MLDeformerComponent->SetDeformerAsset(FinalDeformerAsset)
2782 Вызывает MLDeformerComponent->RegisterComponent()
2783 Вызывает MLDeformerComponent->SetupComponent(FinalDeformerAsset, SkelMeshComponent)
2786 Объявляет — const FLinearColor LabelColor = FMLDeformerEditorStyle::Get().GetColor("MLDeformer.MLCompareMesh.LabelColor");
2787 Объявляет — FMLDeformerEditorActor::FConstructSettings Settings;
2788 Записывает в Settings.Actor значение Actor
2789 Записывает в Settings.TypeID значение ActorID_Test_Compare
2790 Записывает в Settings.LabelColor значение LabelColor
2791 Записывает в Settings.LabelText значение LOCTEXT("TestCompareActorLabelText", "ML Compare")
2792 Записывает в Settings.bIsTrainingActor значение false
2793 Записывает в Settings.ActorTypeInstanceIndex значение ArrayIndex
2794 Объявляет — FMLDeformerEditorActor* EditorActor = CreateEditorActor(Settings);
2795 Вызывает EditorActor->SetSkeletalMeshComponent(SkelMeshComponent)
2796 Вызывает EditorActor->SetMLDeformerComponent(MLDeformerComponent)
2797 Вызывает EditorActor->SetMeshOffsetFactor(2.0f + static_cast<float>(ArrayIndex))
2798 Вызывает EditorActors.Add(EditorActor)
```

<a id="sym-79132"></a>

## UE::MLDeformer::FMLDeformerEditorModel::RemoveCompareActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2801 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::RemoveCompareActor(int32 ArrayIndex)
```

AST · строки 2801–2833

```
2803 Объявляет — UWorld* World = GetWorld();
2805 Объявляет — FMLDeformerEditorActor* EditorActorToDestroy = nullptr;
2806 Объявляет — AActor* ActorToDestroy = nullptr;
2807 Перебор — for (FMLDeformerEditorActor* EditorActor : EditorActors)
2809   Если (EditorActor && EditorActor->GetTypeID() == ActorID_Test_Compare && EditorActor->GetActorTypeInstanceIndex() == ArrayIndex)
2811     Записывает в EditorActorToDestroy значение EditorActor
2812     Записывает в ActorToDestroy значение EditorActor->GetActor()
2813     Вызывает World->DestroyActor(EditorActor->GetActor(), true)
2814     Вызывает EditorActors.Remove(EditorActor)
2815     Операция — delete EditorActor
2816     Выходит из ближайшего цикла или switch — break;
2821 Перебор — for (FMLDeformerEditorActor* EditorActor : EditorActors)
2823   Если (EditorActor && EditorActor->GetTypeID() == ActorID_Test_Compare && EditorActor->GetActorTypeInstanceIndex() > ArrayIndex)
2825     Вызывает EditorActor->SetActorTypeInstanceIndex(EditorActor->GetActorTypeInstanceIndex() - 1)
2829 Если (ActorToDestroy)
2831   Вызывает ActorToDestroy->Destroy()
```

<a id="sym-79133"></a>

## UE::MLDeformer::FMLDeformerEditorModel::RemoveAllCompareActors

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2835 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::RemoveAllCompareActors()
```

AST · строки 2835–2865

```
2837 Объявляет — UWorld* World = GetWorld();
2839 Объявляет — TArray<AActor*> ActorsToDestroy;
2840 Объявляет — TArray<FMLDeformerEditorActor*> EditorActorsToDestroy;
2841 Перебор — for (FMLDeformerEditorActor* EditorActor : EditorActors)
2843   Если (EditorActor && EditorActor->GetTypeID() == ActorID_Test_Compare)
2845     Вызывает ActorsToDestroy.Add(EditorActor->GetActor())
2846     Вызывает World->DestroyActor(EditorActor->GetActor(), true)
2847     Вызывает EditorActorsToDestroy.Add(EditorActor)
2852 Перебор — for (FMLDeformerEditorActor* EditorActor : EditorActorsToDestroy)
2854   Вызывает EditorActors.Remove(EditorActor)
2855   Операция — delete EditorActor
2858 Перебор — for (AActor* Actor : ActorsToDestroy)
2860   Если (Actor)
2862     Вызывает Actor->Destroy()
```

<a id="sym-79134"></a>

## UE::MLDeformer::FMLDeformerEditorModel::UpdateCompareActorLabels

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2867 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::UpdateCompareActorLabels()
```

AST · строки 2867–2894

```
2869 Перебор — for (FMLDeformerEditorActor* EditorActor : EditorActors)
2871   Если (EditorActor && EditorActor->GetTypeID() == ActorID_Test_Compare)
2873     Объявляет — UTextRenderComponent* LabelComponent = EditorActor->GetLabelComponent();
2874     Если (LabelComponent)
2876       Объявляет — const int32 InstanceIndex = EditorActor->GetActorTypeInstanceIndex();
2877       Объявляет — const FMLDeformerCompareActor& CompareActor = Model->GetVizSettings()->GetCompareActors()[InstanceIndex];
2878       Объявляет — FText LabelText;
2879       Если (!CompareActor.Name.IsNone() && CompareActor.Name.IsValid())
2881         Записывает в LabelText значение FText::FromName(CompareActor.Name)
2883       Иначе
2885         Объявляет — UMLDeformerAsset* DeformerAsset = CompareActor.DeformerAsset.LoadSynchronous();
2886         Записывает в LabelText значение DeformerAsset ? FText::FromString(DeformerAsset->GetName()) : FText::Format(LOCTEXT("DefaultCompareActorDeformerName", "ML Compare #{0}"), InstanceIndex)
2888       Объявляет — const FLinearColor LabelColor = FMLDeformerEditorStyle::Get().GetColor("MLDeformer.MLCompareMesh.LabelColor");
2889       Вызывает LabelComponent->SetText(LabelText)
2890       Вызывает LabelComponent->SetTextRenderColor(LabelColor.ToFColor(true))
```

<a id="sym-79135"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetActiveTrainingInputAnimIndex

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2896 · function

```
int32 UE::MLDeformer::FMLDeformerEditorModel::GetActiveTrainingInputAnimIndex() const
```

AST · строки 2896–2899

```
2898 Возвращает ActiveTrainingInputAnimIndex
```

<a id="sym-79136"></a>

## UE::MLDeformer::FMLDeformerEditorModel::CreateSamplerObject

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2901 · function

```
TSharedPtr<FMLDeformerSampler> UE::MLDeformer::FMLDeformerEditorModel::CreateSamplerObject() const
```

AST · строки 2901–2904

```
2903 Возвращает MakeShared<FMLDeformerSampler>()
```

<a id="sym-79137"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetNumTrainingInputAnims

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2906 · function

```
int32 UE::MLDeformer::FMLDeformerEditorModel::GetNumTrainingInputAnims() const
```

AST · строки 2906–2910

```
2908 Вызывает UE_LOGF(LogMLDeformer, Warning, "Please override the FMLDeformerEditorModel::GetNumTrainingInputAnims() method inside your derived editor model class.")
2909 Возвращает 0
```

<a id="sym-79138"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetTrainingInputAnim

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2912 · function

```
FMLDeformerTrainingInputAnim * UE::MLDeformer::FMLDeformerEditorModel::GetTrainingInputAnim(int32 Index) const
```

AST · строки 2912–2916

```
2914 Вызывает UE_LOGF(LogMLDeformer, Warning, "Please override the FMLDeformerEditorModel::GetTrainingInputAnim(int32) method inside your derived editor model class.")
2915 Возвращает nullptr
```

<a id="sym-79139"></a>

## UE::MLDeformer::FMLDeformerEditorModel::UpdateTimelineTrainingAnimList

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2918 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::UpdateTimelineTrainingAnimList()
```

AST · строки 2918–2940

```
2920 Объявляет — TArray<TSharedPtr<FMLDeformerTrainingInputAnimName>> NameList;
2923 Объявляет — const int32 NumAnims = GetNumTrainingInputAnims();
2924 Цикл — for (int32 AnimIndex = 0; AnimIndex < NumAnims; ++AnimIndex)
2926   Объявляет — const FMLDeformerTrainingInputAnim* Anim = GetTrainingInputAnim(AnimIndex);
2927   Если (Anim)
2929     Если (Anim->IsValid())
2931       Объявляет — TSharedPtr<FMLDeformerTrainingInputAnimName> AnimName = MakeShared<FMLDeformerTrainingInputAnimName>();
2932       Записывает в AnimName->TrainingInputAnimIndex значение AnimIndex
2933       Записывает в AnimName->Name значение FString::Printf(TEXT("[#%d] %s"), AnimIndex, *Anim->GetAnimSequence()->GetName())
2934       Вызывает NameList.Emplace(AnimName)
2939 Вызывает SetTimelineAnimNames(NameList)
```

<a id="sym-79140"></a>

## UE::MLDeformer::FMLDeformerEditorModel::InvalidateDeltas

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2942 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::InvalidateDeltas()
```

Выполняет присваивание CurrentTrainingFrame из -1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2942–2946

```
2945 Записывает в CurrentTrainingFrame значение -1
```

<a id="sym-79141"></a>

## UE::MLDeformer::FMLDeformerEditorModel::UpdateActorLODs

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2948 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::UpdateActorLODs()
```

AST · строки 2948–2969

```
2950 Объявляет — FMLDeformerEditorActor* MLDeformedActor = FindEditorActor(ActorID_Test_MLDeformed);
2951 Если (MLDeformedActor)
2953   Объявляет — USkeletalMeshComponent* BaseSkelMeshComponent = MLDeformedActor->GetSkeletalMeshComponent();
2954   Если (BaseSkelMeshComponent)
2956     Объявляет — const int32 LOD = BaseSkelMeshComponent->GetPredictedLODLevel();
2957     Перебор — for (FMLDeformerEditorActor* EditorActor : EditorActors)
2959       Если (EditorActor->GetTypeID() == ActorID_Test_Compare || EditorActor->GetTypeID() == ActorID_Test_Base)
2961         Если (EditorActor->GetSkeletalMeshComponent())
2963           Вызывает EditorActor->GetSkeletalMeshComponent()->SetPredictedLODLevel(LOD)
```

<a id="sym-79142"></a>

## UE::MLDeformer::FMLDeformerEditorModel::ApplyDebugActorTransforms

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2971 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::ApplyDebugActorTransforms()
```

AST · строки 2971–2982

```
2973 Объявляет — AActor* DebugActor = GetEditor()->GetDebugActor();
2974 Если (DebugActor && IsValid(DebugActor))
2976   Объявляет — const TArray<FTransform> DebugActorComponentSpaceTransforms = GetEditor()->GetDebugActorComponentSpaceTransforms();
2977   Если (!DebugActorComponentSpaceTransforms.IsEmpty())
2979     Вызывает ApplyDebugActorTransforms(DebugActorComponentSpaceTransforms)
```

<a id="sym-79143"></a>

## UE::MLDeformer::FMLDeformerEditorModel::OnDebugActorChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 2984 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::OnDebugActorChanged(TObjectPtr<AActor> DebugActor)
```

AST · строки 2984–3008

```
2987 Объявляет — FMLDeformerEditorActor* TestMLDeformedActor = FindEditorActor(ActorID_Test_MLDeformed);
2988 Если (TestMLDeformedActor)
2990   Объявляет — UMLDeformerComponent* MLDComponent = TestMLDeformedActor->GetMLDeformerComponent();
2991   Если (MLDComponent)
2993     Вызывает MLDComponent->SetDebugActor(DebugActor)
2999 Вызывает UpdateActorVisibility()
3000 Вызывает UpdateMeshOffsetFactors()
3001 Вызывает UpdateActorTransforms()
3004 Если (GetEditor()->GetViewport().IsValid())
3006   Записывает в GetEditor()->GetViewport()->GetViewportClient().bNeedsRedraw значение true
```

<a id="sym-79144"></a>

## UE::MLDeformer::FMLDeformerEditorModel::ApplyDebugActorTransforms

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 3010 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::ApplyDebugActorTransforms(const TArray<FTransform> & DebugActorComponentSpaceTransforms)
```

AST · строки 3010–3033

```
3012 Перебор — for (FMLDeformerEditorActor* EditorActor : EditorActors)
3017   Если (EditorActor == nullptr || (EditorActor->GetTypeID() != ActorID_Test_MLDeformed && EditorActor->GetTypeID() != ActorID_Test_Base))
3020     Переходит к следующей итерации — continue;
3024   Объявляет — UDebugSkelMeshComponent* SkelMeshComponent = EditorActor->GetSkeletalMeshComponent();
3025   Если (SkelMeshComponent && SkelMeshComponent->GetSkeletalMeshAsset())
3027     Объявляет — TArray<FTransform>& EditableTransforms = SkelMeshComponent->GetEditableComponentSpaceTransforms();
3028     Вызывает check(EditableTransforms.Num() == DebugActorComponentSpaceTransforms.Num())
3029     Записывает в EditableTransforms значение DebugActorComponentSpaceTransforms
3030     Вызывает SkelMeshComponent->ApplyEditedComponentSpaceTransforms()
```

<a id="sym-79145"></a>

## UE::MLDeformer::FMLDeformerEditorModel::UpdateStepInterpolationMode

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 3035 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::UpdateStepInterpolationMode()
```

AST · строки 3035–3054

```
3038 Объявляет — UMLDeformerVizSettings* VizSettings = Model->GetVizSettings();
3039 Объявляет — FMLDeformerEditorActor* MLDeformerEditorActor = static_cast<FMLDeformerEditorActor*>(FindEditorActor(ActorID_Test_MLDeformed));
3040 Если (MLDeformerEditorActor)
3042   Объявляет — USkeletalMeshComponent* SkelMeshComponent = MLDeformerEditorActor->GetSkeletalMeshComponent();
3043   Если (SkelMeshComponent)
3045     Объявляет — UAnimSingleNodeInstance* AnimInstance = Cast<UAnimSingleNodeInstance>(SkelMeshComponent->GetAnimInstance());
3046     Если (AnimInstance)
3048       Объявляет — const bool bForceStepInterpolation = VizSettings->GetShowHeatMap() && (VizSettings->GetHeatMapMode() == EMLDeformerHeatMapMode::GroundTruth) && VizSettings->HasTestGroundTruth();
3049       Объявляет — const TOptional<EAnimInterpolationType> InterpolationOverride = bForceStepInterpolation ? EAnimInterpolationType::Step : TOptional<EAnimInterpolationType>();
3050       Вызывает AnimInstance->SetInterpolationOverride(InterpolationOverride)
```

<a id="sym-79146"></a>

## UE::MLDeformer::FMLDeformerEditorModel::FindVertexAttributes

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 3056 · function

```
TVertexAttributesConstRef<float> UE::MLDeformer::FMLDeformerEditorModel::FindVertexAttributes(FName AttributeName) const
```

AST · строки 3056–3069

```
3058 Объявляет — const USkeletalMesh* SkelMesh = Model->GetSkeletalMesh();
3059 Если (SkelMesh)
3061   Объявляет — const int32 LodLevel = 0;
3062   Объявляет — const FMeshDescription* MeshDescription = SkelMesh->GetMeshDescription(LodLevel);
3063   Если (MeshDescription)
3065     Возвращает MeshDescription->VertexAttributes().GetAttributesRef<float>(AttributeName)
3068 Возвращает TVertexAttributesConstRef<float>()
```

<a id="sym-79147"></a>

## UE::MLDeformer::FMLDeformerEditorModel::BroadcastPropertyChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModel.cpp, строка 3071 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::BroadcastPropertyChanged(const FName PropertyName)
```

AST · строки 3071–3082

```
3073 Объявляет — FProperty* Property = Model->GetClass()->FindPropertyByName(PropertyName);
3074 Если (Property == nullptr)
3076   Вызывает UE_LOGF(LogMLDeformer, Error, "Failed to find property '%ls' in class '%ls'", *PropertyName.ToString(), *Model->GetName())
3077   Завершает вызов без значения
3080 Объявляет — FPropertyChangedEvent Event(Property, EPropertyChangeType::ValueSet);
3081 Вызывает Model->PostEditChangeProperty(Event)
```

<a id="sym-79148"></a>

## UE::MLDeformer::FMLDeformerEditorModule::StartupModule

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModule.cpp, строка 28 · function

```
void UE::MLDeformer::FMLDeformerEditorModule::StartupModule()
```

AST · строки 28–47

```
30 Вызывает FEditorModeRegistry::Get().RegisterMode<FMLDeformerEditorMode>(FMLDeformerEditorMode::ModeName, LOCTEXT("MLDeformerEditorMode", "MLDeformer"), FSlateIcon(), false)
33 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
34 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("MLDeformerCurveReference", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FMLDeformerCurveReferenceCustomization::MakeInstance) )
35 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("MLDeformerGeomCacheTrainingInputAnim", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FMLDeformerGeomCacheTrainingInputAnimCustomization::MakeInstance) )
36 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("MLDeformerTrainingDataProcessorAnim", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&TrainingDataProcessor::FAnimCustomization::MakeInstance) )
37 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("MLDeformerTrainingDataProcessorBoneList", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&TrainingDataProcessor::FBoneListCustomization::MakeInstance) )
38 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("MLDeformerTrainingDataProcessorBoneGroupsList", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&TrainingDataProcessor::FBoneGroupsListCustomization::MakeInstance) )
39 Вызывает PropertyModule.RegisterCustomClassLayout("MLDeformerTrainingDataProcessorSettings", FOnGetDetailCustomizationInstance::CreateStatic(&TrainingDataProcessor::FTrainingDataProcessorSettingsDetailCustomization::MakeInstance))
40 Вызывает PropertyModule.NotifyCustomizationModuleChanged()
42 Вызывает TrainingDataProcessor::RegisterTool()
44 Вызывает SMLDeformerInputWidget::RegisterCommands()
45 Вызывает TrainingDataProcessor::FBoneListWidgetCommands::Register()
46 Вызывает TrainingDataProcessor::FBoneGroupsListWidgetCommands::Register()
```

<a id="sym-79149"></a>

## UE::MLDeformer::FMLDeformerEditorModule::ShutdownModule

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorModule.cpp, строка 49 · function

```
void UE::MLDeformer::FMLDeformerEditorModule::ShutdownModule()
```

AST · строки 49–69

```
51 Вызывает FEditorModeRegistry::Get().UnregisterMode(FMLDeformerEditorMode::ModeName)
54 Если (FModuleManager::Get().IsModuleLoaded(TEXT("PropertyEditor")))
56   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
57   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(TEXT("MLDeformerCurveReference"))
58   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(TEXT("MLDeformerGeomCacheTrainingInputAnim"))
59   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(TEXT("MLDeformerTrainingDataProcessorAnim"))
60   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(TEXT("MLDeformerTrainingDataProcessorBoneList"))
61   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(TEXT("MLDeformerTrainingDataProcessorBoneGroupsList"))
62   Вызывает PropertyModule.UnregisterCustomClassLayout(TEXT("MLDeformerTrainingDataProcessorSettings"))
63   Вызывает PropertyModule.NotifyCustomizationModuleChanged()
66 Вызывает SMLDeformerInputWidget::UnregisterCommands()
67 Вызывает TrainingDataProcessor::FBoneListWidgetCommands::Unregister()
68 Вызывает TrainingDataProcessor::FBoneGroupsListWidgetCommands::Unregister()
```

<a id="sym-79150"></a>

## UE::MLDeformer::FMLDeformerEditorStyle::FMLDeformerEditorStyle

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorStyle.cpp, строка 16 · function

```
UE::MLDeformer::FMLDeformerEditorStyle::FMLDeformerEditorStyle()
```

AST · строки 16–72

```
16 Инициализирует — : FSlateStyleSet("MLDeformerEditorStyle")
18 Объявляет — const FString ResourceDir = FPaths::Combine(IPluginManager::Get().FindPlugin(TEXT("MLDeformerFramework"))->GetBaseDir(), TEXT("Resources"));
19 Вызывает SetContentRoot(ResourceDir)
21 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
22 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
23 Объявляет — const FVector2D Icon40x40(40.0f, 40.0f);
26 Вызывает Set("MLDeformer.Timeline.PlayIcon", new MLDEFORMER_IMAGE_BRUSH("Icons/Play_40x", Icon20x20))
27 Вызывает Set("MLDeformer.Timeline.PauseIcon", new MLDEFORMER_IMAGE_BRUSH("Icons/Pause_40x", Icon20x20))
28 Вызывает Set("MLDeformer.Timeline.TabIcon", new MLDEFORMER_IMAGE_BRUSH("Icons/TimelineTab_40x", Icon16x16))
29 Вызывает Set("MLDeformer.VizSettings.TabIcon", new MLDEFORMER_IMAGE_BRUSH("Icons/VizSettingsTab_40x", Icon40x40))
30 Вызывает Set("MLDeformer.Debug.RefreshIcon", new MLDEFORMER_IMAGE_BRUSH("Icons/Refresh_40x", Icon40x40))
33 Вызывает Set("MLDeformer.BaseMesh.WireframeColor", FLinearColor(0.0f, 1.0f, 0.0f))
34 Вызывает Set("MLDeformer.BaseMesh.LabelColor", FLinearColor(0.0f, 1.0f, 0.0f))
36 Вызывает Set("MLDeformer.TargetMesh.WireframeColor", FLinearColor(0.0f, 0.0f, 1.0f))
37 Вызывает Set("MLDeformer.TargetMesh.LabelColor", FLinearColor(0.0f, 0.0f, 1.0f))
39 Вызывает Set("MLDeformer.MLDeformedMesh.WireframeColor", FLinearColor(1.0f, 0.0f, 0.0f))
40 Вызывает Set("MLDeformer.MLDeformedMesh.LabelColor", FLinearColor(1.0f, 0.0f, 0.0f))
42 Вызывает Set("MLDeformer.MLCompareMesh.WireframeColor", FLinearColor(1.0f, 0.4f, 0.0f))
43 Вызывает Set("MLDeformer.MLCompareMesh.LabelColor", FLinearColor(1.0f, 0.4f, 0.0f))
45 Вызывает Set("MLDeformer.GroundTruth.WireframeColor", FLinearColor(0.0f, 0.0f, 1.0f))
46 Вызывает Set("MLDeformer.GroundTruth.LabelColor", FLinearColor(0.0f, 0.0f, 1.0f))
48 Вызывает Set("MLDeformer.Deltas.Color", FLinearColor(0.0f, 1.0f, 0.0f))
49 Вызывает Set("MLDeformer.Vertex.Color", FLinearColor(1.0f, 0.0f, 1.0f))
50 Вызывает Set("MLDeformer.Vertex.Size", 5.0f)
52 Вызывает Set("MLDeformer.DebugVectors.Color", FLinearColor(1.0f, 0.0f, 0.0f))
53 Вызывает Set("MLDeformer.DebugVectors.Color2", FLinearColor(1.0f, 1.0f, 0.0f))
55 Вызывает Set("MLDeformer.Morphs.IncludedVertexColor", FLinearColor(1.0f, 0.0f, 1.0f))
56 Вызывает Set("MLDeformer.Morphs.ExcludedVertexColor", FLinearColor(0.1f, 0.1f, 0.1f))
58 Вызывает Set("MLDeformer.Morphs.MaskIncludedVertexColor", FLinearColor(0.0f, 1.0f, 1.0f))
59 Вызывает Set("MLDeformer.Morphs.MaskIncludedVertexColorPainted", FLinearColor(0.0f, 0.5f, 1.0f))
60 Вызывает Set("MLDeformer.Morphs.MaskExcludedVertexColor", FLinearColor(0.1f, 0.1f, 0.1f))
62 Вызывает Set("MLDeformer.Statistics.Performance", FLinearColor(0.0f, 1.0f, 0.0f))
63 Вызывает Set("MLDeformer.DefaultLabelScale", 0.65f)
65 Вызывает Set("MLDeformer.InputsWidget.HighlightColor", FLinearColor(0.0f, 1.0f, 0.0f))
66 Вызывает Set("MLDeformer.InputsWidget.ErrorColor", FLinearColor(1.0f, 0.5f, 0.0f))
68 Вызывает Set("MLDeformer.Debug.ActiveDebugColor", FLinearColor(0.0f, 1.0f, 0.0f))
69 Вызывает Set("MLDeformer.Debug.EditorSelectedMarkColor", FLinearColor(1.0f, 1.0f, 0.0f))
71 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-79151"></a>

## UE::MLDeformer::FMLDeformerEditorStyle::~FMLDeformerEditorStyle

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorStyle.cpp, строка 74 · function

```
UE::MLDeformer::FMLDeformerEditorStyle::~FMLDeformerEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-79152"></a>

## UE::MLDeformer::FMLDeformerEditorStyle::Get

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorStyle.cpp, строка 79 · function

```
FMLDeformerEditorStyle & UE::MLDeformer::FMLDeformerEditorStyle::Get()
```

Границы Ctags · строки 79–83

```
81 Объявляет — static FMLDeformerEditorStyle Inst;
82 Возвращает Inst
```

<a id="sym-79153"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::~FMLDeformerEditorToolkit

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 48 · function

```
UE::MLDeformer::FMLDeformerEditorToolkit::~FMLDeformerEditorToolkit()
```

AST · строки 48–52

```
50 Вызывает GEditor->UnregisterForUndo(this)
51 Вызывает ActiveModel.Reset()
```

<a id="sym-79154"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::InitAssetEditor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 54 · function

```
void UE::MLDeformer::FMLDeformerEditorToolkit::InitAssetEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UMLDeformerAsset * InDeformerAsset)
```

AST · строки 54–148

```
59 Записывает в DeformerAsset значение InDeformerAsset
60 Записывает в bIsInitialized значение false
62 Объявляет — FPersonaToolkitArgs PersonaToolkitArgs;
63 Записывает в PersonaToolkitArgs.OnPreviewSceneCreated значение FOnPreviewSceneCreated::FDelegate::CreateSP(this, &FMLDeformerEditorToolkit::HandlePreviewSceneCreated)
65 Объявляет — FMLDeformerEditorModule& EditorModule = FModuleManager::LoadModuleChecked<FMLDeformerEditorModule>("MLDeformerFrameworkEditor");
66 Объявляет — FMLDeformerEditorModelRegistry& ModelRegistry = EditorModule.GetModelRegistry();
69 Объявляет — UMLDeformerModel* DeformerModel = DeformerAsset->GetModel();
70 Если (DeformerModel)
72   Вызывает DeformerModel->Init(DeformerAsset)
73   Объявляет — FMLDeformerEditorModel* EditorModel = ModelRegistry.CreateEditorModel(DeformerModel);
74   Объявляет — FMLDeformerEditorModel::InitSettings InitSettings;
75   Записывает в InitSettings.Editor значение this
76   Записывает в InitSettings.Model значение DeformerModel
77   Если (EditorModel)
79     Вызывает EditorModel->Init(InitSettings)
81   Записывает в ActiveModel значение TSharedPtr<FMLDeformerEditorModel>(EditorModel)
84 Объявляет — FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona");
85 Записывает в PersonaToolkit значение PersonaModule.CreatePersonaToolkit(DeformerAsset, PersonaToolkitArgs)
87 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
88 Объявляет — const bool bCreateDefaultToolbar = true;
89 Вызывает FAssetEditorToolkit::InitAssetEditor( Mode, InitToolkitHost, MLDeformerEditorAppName, FTabManager::FLayout::NullLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, DeformerAsset)
99 Записывает в ApplicationMode значение new FMLDeformerApplicationMode(SharedThis(this), PersonaToolkit->GetPreviewScene())
100 Вызывает AddApplicationMode(MLDeformerEditorModes::Editor, MakeShareable(ApplicationMode))
101 Вызывает SetCurrentMode(MLDeformerEditorModes::Editor)
104 Вызывает GetEditorModeManager().SetDefaultMode(FMLDeformerEditorMode::ModeName)
105 Вызывает GetEditorModeManager().ActivateMode(FMLDeformerEditorMode::ModeName)
107 Объявляет — FMLDeformerEditorMode* EditorMode = static_cast<FMLDeformerEditorMode*>(GetEditorModeManager().GetActiveMode(FMLDeformerEditorMode::ModeName));
108 Если (EditorMode)
110   Вызывает EditorMode->SetEditorToolkit(this)
113 Вызывает SAssignNew(DebugWidget, SMLDeformerDebugSelectionWidget) .MLDeformerEditor(this)
116 Вызывает ExtendToolbar()
117 Вызывает RegenerateMenusAndToolbars()
119 Вызывает OnSwitchedVisualizationMode()
120 Если (ActiveModel)
122   Вызывает ActiveModel->UpdateIsReadyForTrainingState()
123   Вызывает ActiveModel->SetTrainingFrame(ActiveModel->GetModel()->GetVizSettings()->GetTrainingFrameNumber(), false)
124   Вызывает ActiveModel->SetTestFrame(ActiveModel->GetModel()->GetVizSettings()->GetTestingFrameNumber(), false)
125   Вызывает ActiveModel->InvalidateDeltas()
126   Вызывает ActiveModel->GetModel()->GetVizSettings()->SetFlags(RF_Transactional)
129 Если (DeformerModel)
131   Вызывает GetModelDetailsView()->SetObject(DeformerModel)
132   Вызывает GetVizSettingsDetailsView()->SetObject(DeformerModel->GetVizSettings())
135 Если (DebugWidget.IsValid())
137   Вызывает DebugWidget->Refresh()
140 Вызывает GetModelDetailsView()->ForceRefresh()
141 Вызывает GetVizSettingsDetailsView()->ForceRefresh()
143 Вызывает ShowNoModelsWarningIfNeeded()
145 Вызывает GEditor->RegisterForUndo(this)
147 Записывает в bIsInitialized значение true
```

<a id="sym-79155"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::ShowNoModelsWarningIfNeeded

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 150 · function

```
void UE::MLDeformer::FMLDeformerEditorToolkit::ShowNoModelsWarningIfNeeded()
```

AST · строки 150–161

```
152 Объявляет — FMLDeformerEditorModule& EditorModule = FModuleManager::LoadModuleChecked<FMLDeformerEditorModule>("MLDeformerFrameworkEditor");
153 Объявляет — const FMLDeformerEditorModelRegistry& ModelRegistry = EditorModule.GetModelRegistry();
154 Если (ModelRegistry.GetNumRegisteredModels() == 0)
156   Объявляет — const EAppReturnType::Type ReturnType = FMessageDialog::Open( EAppMsgType::Ok, FText(LOCTEXT("NoModelsFoundWarningMessage", "No ML Deformer models have been registered.\nPlease load a model plugin.\n\nThere is nothing to do inside this editor, until you load a model plugin.")), LOCTEXT("NoModelsFoundWarningTitle", "No ML Deformer Models Found"));
```

<a id="sym-79156"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GetPersonaToolkit

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 163 · function

```
TSharedRef<IPersonaToolkit> UE::MLDeformer::FMLDeformerEditorToolkit::GetPersonaToolkit() const
```

Возвращает результат PersonaToolkit.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–166

```
165 Возвращает PersonaToolkit.ToSharedRef()
```

<a id="sym-79157"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::RegisterTabSpawners

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 168 · function

```
void UE::MLDeformer::FMLDeformerEditorToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 168–174

```
170 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_MLDeformerEditor", "ML Deformer Editor"))
171 Объявляет — auto WorkspaceMenuCategoryRef = WorkspaceMenuCategory.ToSharedRef();
173 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
```

<a id="sym-79158"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::UnregisterTabSpawners

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 176 · function

```
void UE::MLDeformer::FMLDeformerEditorToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

Передаёт управление FAssetEditorToolkit::UnregisterTabSpawners с аргументами InTabManager. Сам вызов записан как отдельная инструкция.

AST · строки 176–179

```
178 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
```

<a id="sym-79159"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::ExtendToolbar

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 181 · function

```
void UE::MLDeformer::FMLDeformerEditorToolkit::ExtendToolbar()
```

AST · строки 181–193

```
183 Объявляет — TSharedPtr<FExtender> ToolbarExtender = MakeShareable(new FExtender);
185 Вызывает AddToolbarExtender(ToolbarExtender)
187 Вызывает ToolbarExtender->AddToolBarExtension( "Asset", EExtensionHook::After, GetToolkitCommands(), FToolBarExtensionDelegate::CreateSP(this, &FMLDeformerEditorToolkit::FillToolbar) )
```

<a id="sym-79160"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GenerateVizModeButtonContents

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 195 · function

```
TSharedRef<SWidget> UE::MLDeformer::FMLDeformerEditorToolkit::GenerateVizModeButtonContents(TSharedRef<FUICommandList> InCommandList)
```

AST · строки 195–207

```
197 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
198 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, InCommandList);
200 Объявляет — FUIAction TrainItemAction(FExecuteAction::CreateSP(this, &FMLDeformerEditorToolkit::SwitchVizMode, EMLDeformerVizMode::TrainingData));
201 Вызывает MenuBuilder.AddMenuEntry(GetVizModeName(EMLDeformerVizMode::TrainingData), TAttribute<FText>(), FSlateIcon(), TrainItemAction)
203 Объявляет — FUIAction TestItemAction(FExecuteAction::CreateSP(this, &FMLDeformerEditorToolkit::SwitchVizMode, EMLDeformerVizMode::TestData));
204 Вызывает MenuBuilder.AddMenuEntry(GetVizModeName(EMLDeformerVizMode::TestData), TAttribute<FText>(), FSlateIcon(), TestItemAction)
206 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-79161"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GenerateModelButtonContents

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 209 · function

```
TSharedRef<SWidget> UE::MLDeformer::FMLDeformerEditorToolkit::GenerateModelButtonContents(TSharedRef<FUICommandList> InCommandList)
```

AST · строки 209–253

```
211 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
212 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, InCommandList);
214 Объявляет — FMLDeformerEditorModule& EditorModule = FModuleManager::LoadModuleChecked<FMLDeformerEditorModule>("MLDeformerFrameworkEditor");
215 Объявляет — const FMLDeformerEditorModelRegistry& ModelRegistry = EditorModule.GetModelRegistry();
217 Объявляет — TArray<UClass*> ModelTypes;
218 Вызывает ModelRegistry.GetRegisteredModels().GenerateKeyArray(ModelTypes)
221 Объявляет — TArray<FString> ModelNames;
222 Вызывает ModelNames.Reserve(ModelTypes.Num())
223 Цикл — for (int32 ModelIndex = 0; ModelIndex < ModelTypes.Num(); ++ModelIndex)
225   Объявляет — const UClass* Model = ModelTypes[ModelIndex];
226   Объявляет — const UMLDeformerModel* DefaultModel = Cast<UMLDeformerModel>(Model->GetDefaultObject());
227   Вызывает check(DefaultModel)
228   Вызывает ModelNames.Add(DefaultModel->GetDisplayName())
230 Вызывает ModelNames.Sort()
233 Цикл — for (int32 ModelIndex = 0; ModelIndex < ModelNames.Num(); ++ModelIndex)
236   Объявляет — int32 UnsortedModelIndex = -1;
237   Цикл — for (int32 Index = 0; Index < ModelTypes.Num(); ++Index)
239     Объявляет — const UClass* Model = ModelTypes[Index];
240     Объявляет — const UMLDeformerModel* DefaultModel = Cast<UMLDeformerModel>(Model->GetDefaultObject());
241     Если (DefaultModel->GetDisplayName() == ModelNames[ModelIndex])
243       Записывает в UnsortedModelIndex значение Index
244       Выходит из ближайшего цикла или switch — break;
248   Объявляет — FUIAction ItemAction(FExecuteAction::CreateSP(this, &FMLDeformerEditorToolkit::OnModelChanged, UnsortedModelIndex, false));
249   Вызывает MenuBuilder.AddMenuEntry(FText::FromString(ModelNames[ModelIndex]), TAttribute<FText>(), FSlateIcon(), ItemAction)
252 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-79162"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GenerateToolsMenuContents

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 255 · function

```
TSharedRef<SWidget> UE::MLDeformer::FMLDeformerEditorToolkit::GenerateToolsMenuContents(TSharedRef<FUICommandList> InCommandList)
```

AST · строки 255–272

```
257 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
258 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, InCommandList);
261 Вызывает ToolsMenuExtenders.Sort([this](const TUniquePtr<FToolsMenuExtender>& A, const TUniquePtr<FToolsMenuExtender>& B) { return A->GetMenuEntry(*this).LabelOverride.Get().ToString() < B->GetMenuEntry(*this).LabelOverride.Get().ToString(); } )
266 Перебор — for (const TUniquePtr<FToolsMenuExtender>& Extender : ToolsMenuExtenders)
268   Вызывает MenuBuilder.AddMenuEntry(Extender->GetMenuEntry(*this))
271 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-79163"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GenerateToolsMenuContents::__anon4747ff510102

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 262 · function

```
UE::MLDeformer::FMLDeformerEditorToolkit::GenerateToolsMenuContents::__anon4747ff510102(const TUniquePtr<FToolsMenuExtender>& A, const TUniquePtr<FToolsMenuExtender>& B)
```

Лямбда AST · строки 262–264

```
261 Захват лямбды — [this]
263 Возвращает A->GetMenuEntry(*this).LabelOverride.Get().ToString() < B->GetMenuEntry(*this).LabelOverride.Get().ToString()
```

<a id="sym-79164"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::SwitchVizMode

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 274 · function

```
void UE::MLDeformer::FMLDeformerEditorToolkit::SwitchVizMode(EMLDeformerVizMode Mode)
```

AST · строки 274–283

```
276 Если (!ActiveModel.IsValid())
278   Завершает вызов без значения
281 Вызывает ActiveModel->GetModel()->GetVizSettings()->SetVisualizationMode(Mode)
282 Вызывает OnSwitchedVisualizationMode()
```

<a id="sym-79165"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::OnModelChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 285 · function

```
void UE::MLDeformer::FMLDeformerEditorToolkit::OnModelChanged(int Index,bool bForceChange)
```

AST · строки 285–378

```
287 Если (ActiveModel && !bForceChange)
289   Объявляет — const EAppReturnType::Type ReturnType = FMessageDialog::Open( EAppMsgType::YesNo, LOCTEXT("SwitchModelConfirmMessage", "Are you sure you want to switch the current model?\nYou will lose your current setup.\n"), LOCTEXT("SwitchModelConfirmTitle", "Switch current model?"));
294   Если (ReturnType == EAppReturnType::No)
296     Завершает вызов без значения
300 Объявляет — FMLDeformerEditorModule& EditorModule = FModuleManager::LoadModuleChecked<FMLDeformerEditorModule>("MLDeformerFrameworkEditor");
301 Объявляет — FMLDeformerEditorModelRegistry& ModelRegistry = EditorModule.GetModelRegistry();
304 Если (ActiveModel)
306   Вызывает ActiveModel->ClearWorldAndPersonaPreviewScene()
308   Если (ModelDetailsView)
310     Вызывает ModelDetailsView->SetObject(nullptr)
311     Вызывает ModelDetailsView->ForceRefresh()
314   Если (VizSettingsDetailsView)
316     Вызывает VizSettingsDetailsView->SetObject(nullptr)
317     Вызывает VizSettingsDetailsView->ForceRefresh()
322 Объявляет — TArray<UClass*> ModelTypes;
323 Вызывает ModelRegistry.GetRegisteredModels().GenerateKeyArray(ModelTypes)
324 Объявляет — TObjectPtr<UMLDeformerModel> Model = NewObject<UMLDeformerModel>(DeformerAsset, ModelTypes[Index], NAME_None, RF_Transactional);
325 Вызывает check(Model)
326 Вызывает Model->Init(DeformerAsset)
327 Вызывает DeformerAsset->SetModel(Model)
330 Объявляет — FMLDeformerEditorModel* EditorModel = ModelRegistry.CreateEditorModel(Model);
331 Объявляет — FMLDeformerEditorModel::InitSettings InitSettings;
332 Записывает в InitSettings.Editor значение this
333 Записывает в InitSettings.Model значение Model
334 Вызывает EditorModel->Init(InitSettings)
337 Объявляет — TSharedPtr<FMLDeformerEditorModel> NewModel = TSharedPtr<FMLDeformerEditorModel>(EditorModel);
339 Если (ActiveModel)
341   Вызывает NewModel->CopyBaseSettingsFromModel(ActiveModel.Get())
344 Вызывает NewModel->GetModel()->InitVertexMap()
345 Вызывает NewModel->GetModel()->InitGPUData()
347 Вызывает ActiveModel.Reset()
348 Записывает в ActiveModel значение NewModel
351 Если (PersonaToolkit)
353   Вызывает HandlePreviewSceneCreated(PersonaToolkit->GetPreviewScene())
356 Вызывает OnSwitchedVisualizationMode()
357 Вызывает ActiveModel->UpdateIsReadyForTrainingState()
359 Если (ModelDetailsView)
361   Вызывает ModelDetailsView->SetObject(Model)
362   Вызывает ModelDetailsView->ForceRefresh()
365 Если (VizSettingsDetailsView)
367   Вызывает VizSettingsDetailsView->SetObject(Model->GetVizSettings())
368   Вызывает VizSettingsDetailsView->ForceRefresh()
371 Если (TimeSlider)
373   Объявляет — TWeakPtr<FMLDeformerEditorModel> WeakModel = ActiveModel;
374   Вызывает TimeSlider->SetModel(WeakModel)
377 Вызывает DeformerAsset->Modify()
```

<a id="sym-79166"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GetVizModeName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 380 · function

```
FText UE::MLDeformer::FMLDeformerEditorToolkit::GetVizModeName(EMLDeformerVizMode Mode) const
```

AST · строки 380–393

```
382 Если (Mode == EMLDeformerVizMode::TrainingData)
384   Возвращает LOCTEXT("VizMode_Training", "Training")
386 Иначе
386   Если (Mode == EMLDeformerVizMode::TestData)
388     Возвращает LOCTEXT("VizMode_Testing", "Testing")
391 Вызывает check(false)
392 Возвращает FText()
```

<a id="sym-79167"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GetCurrentVizModeName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 395 · function

```
FText UE::MLDeformer::FMLDeformerEditorToolkit::GetCurrentVizModeName() const
```

AST · строки 395–404

```
397 Если (!ActiveModel.IsValid())
399   Возвращает GetVizModeName(EMLDeformerVizMode::TrainingData)
402 Объявляет — const EMLDeformerVizMode VizMode = ActiveModel->GetModel()->GetVizSettings()->GetVisualizationMode();
403 Возвращает GetVizModeName(VizMode)
```

<a id="sym-79168"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GetActiveModelName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 406 · function

```
FText UE::MLDeformer::FMLDeformerEditorToolkit::GetActiveModelName() const
```

AST · строки 406–414

```
408 Если (ActiveModel.IsValid())
410   Возвращает FText::FromString(ActiveModel->GetModel()->GetDisplayName())
413 Возвращает LOCTEXT("SelectModel", "<Select a Model>")
```

<a id="sym-79169"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::IsTraining

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 416 · function

```
bool UE::MLDeformer::FMLDeformerEditorToolkit::IsTraining() const
```

AST · строки 416–419

```
418 Возвращает bIsTraining
```

<a id="sym-79170"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GetDebugActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 421 · function

```
AActor * UE::MLDeformer::FMLDeformerEditorToolkit::GetDebugActor() const
```

AST · строки 421–424

```
423 Возвращает DebugWidget.IsValid() ? DebugWidget->GetDebugActor() : nullptr
```

<a id="sym-79171"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::Train

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 426 · function

```
bool UE::MLDeformer::FMLDeformerEditorToolkit::Train(bool bSuppressDialogs)
```

AST · строки 426–482

```
428 Вызывает check(ActiveModel)
429 Записывает в bIsTraining значение true
432 Объявляет — UMLDeformerModel* Model = ActiveModel->GetModel();
433 Если (ActiveModel->IsTrained() && !bSuppressDialogs)
435   Объявляет — const EAppReturnType::Type ConfirmReturnType = FMessageDialog::Open( EAppMsgType::YesNo, LOCTEXT("RetrainConfirmationMessage", "This asset already has been trained.\n\nAre you sure you would like to re-train the network with your current settings?\n"), LOCTEXT("RetrainConfirmationTitle", "Re-train the network?"));
440   Если (ConfirmReturnType == EAppReturnType::No || ConfirmReturnType == EAppReturnType::Cancel)
442     Записывает в bIsTraining значение false
443     Возвращает true
447 Вызывает ShowNotification(LOCTEXT("StartTraining", "Starting training process"), SNotificationItem::ECompletionState::CS_Pending, true)
449 Вызывает ActiveModel->OnPreTraining()
452 Вызывает ActiveModel->UpdateEditorInputInfo()
456 Вызывает check(!ActiveModel->GetEditorInputInfo()->IsEmpty())
459 Объявляет — const double StartTime = FPlatformTime::Seconds();
460 Объявляет — const ETrainingResult TrainingResult = ActiveModel->Train();
461 Объявляет — const double TrainingDuration = FPlatformTime::Seconds() - StartTime;
462 Объявляет — bool bUsePartiallyTrained = true;
463 Объявляет — bool bSuccess = true;
464 Объявляет — const bool bMarkDirty = HandleTrainingResult(TrainingResult, TrainingDuration, bUsePartiallyTrained, bSuppressDialogs, bSuccess);
465 Вызывает ActiveModel->OnPostTraining(TrainingResult, bUsePartiallyTrained)
467 Объявляет — const bool NeedsResamplingBackup = ActiveModel->GetResamplingInputOutputsNeeded();
468 Вызывает ActiveModel->SetResamplingInputOutputsNeeded(NeedsResamplingBackup)
469 Вызывает ActiveModel->RefreshMLDeformerComponents()
470 Вызывает ActiveModel->SetHeatMapMaterialEnabled(Model->GetVizSettings()->GetShowHeatMap())
472 Если (bMarkDirty)
474   Вызывает DeformerAsset->Modify()
477 Вызывает GetModelDetailsView()->ForceRefresh()
478 Вызывает GetVizSettingsDetailsView()->ForceRefresh()
480 Записывает в bIsTraining значение false
481 Возвращает bSuccess
```

<a id="sym-79172"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::IsTrainButtonEnabled

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 484 · function

```
bool UE::MLDeformer::FMLDeformerEditorToolkit::IsTrainButtonEnabled() const
```

AST · строки 484–487

```
486 Возвращает ActiveModel.Get() ? ActiveModel->IsReadyForTraining() : false
```

<a id="sym-79173"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GetTrainingStatusIcon

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 489 · function

```
FSlateIcon UE::MLDeformer::FMLDeformerEditorToolkit::GetTrainingStatusIcon() const
```

AST · строки 489–506

```
491 Объявляет — static const FName CompileStatusBackground("AssetEditor.CompileStatus.Background");
492 Объявляет — static const FName CompileStatusUnknown("AssetEditor.CompileStatus.Overlay.Unknown");
493 Объявляет — static const FName CompileStatusWarning("AssetEditor.CompileStatus.Overlay.Warning");
495 Если (!ActiveModel.IsValid())
497   Возвращает FSlateIcon(FAppStyle::Get().GetStyleSetName(), CompileStatusBackground, NAME_None, CompileStatusUnknown)
500 Если (ActiveModel->IsReadyForTraining())
502   Возвращает FSlateIcon(FAppStyle::Get().GetStyleSetName(), CompileStatusBackground, NAME_None)
505 Возвращает FSlateIcon(FAppStyle::Get().GetStyleSetName(), CompileStatusBackground, NAME_None, CompileStatusWarning)
```

<a id="sym-79174"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::FillToolbar

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 508 · function

```
void UE::MLDeformer::FMLDeformerEditorToolkit::FillToolbar(FToolBarBuilder & ToolbarBuilder)
```

AST · строки 508–646

```
511 Вызывает ToolbarBuilder.BeginSection("Main")
513 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction ( FExecuteAction::CreateLambda([this]() { Train(false); }), FCanExecuteAction::CreateLambda([this]() { return IsTrainButtonEnabled() && !IsPaintModeActive(); }) ), NAME_None, LOCTEXT("TrainModel", "Train Model"), LOCTEXT("TrainModelTooltip", "Train the machine learning model.\nIf this button is disabled you first need to configure your inputs in the details panel."), TAttribute<FSlateIcon>(this, &FMLDeformerEditorToolkit::GetTrainingStatusIcon), EUserInterfaceActionType::ToggleButton )
526 Вызывает ToolbarBuilder.AddSeparator()
529 Объявляет — TSharedPtr<FUICommandList> CommandList = GetToolkitCommands();
530 Вызывает ToolbarBuilder.AddComboButton( FUIAction ( FExecuteAction(), FCanExecuteAction::CreateLambda([this]() { return !IsPaintModeActive(); }) ), FOnGetContent::CreateRaw(this, &FMLDeformerEditorToolkit::GenerateModelButtonContents, CommandList.ToSharedRef()), TAttribute<FText>::CreateRaw(this, &FMLDeformerEditorToolkit::GetActiveModelName), LOCTEXT("ActiveModelTooltip", "The currently active ML Deformer Model."), FSlateIcon(FMLDeformerEditorStyle::Get().GetStyleSetName(), "MLDeformer.VizSettings.TabIcon") )
543 Вызывает ToolbarBuilder.AddComboButton( FUIAction ( FExecuteAction(), FCanExecuteAction::CreateLambda([this]() { return !IsPaintModeActive(); }) ), FOnGetContent::CreateRaw(this, &FMLDeformerEditorToolkit::GenerateVizModeButtonContents, CommandList.ToSharedRef()), TAttribute<FText>::CreateRaw(this, &FMLDeformerEditorToolkit::GetCurrentVizModeName), LOCTEXT("VizModeModeTooltip", "The visualization mode, specifying whether you are working on training or testing."), FSlateIcon(FMLDeformerEditorStyle::Get().GetStyleSetName(), "MLDeformer.VizSettings.TabIcon") )
555 Вызывает ToolbarBuilder.EndSection()
558 Если (!ToolsMenuExtenders.IsEmpty())
560   Вызывает ToolbarBuilder.BeginSection("Tools")
562   Объявляет — TSharedPtr<FUICommandList> CommandList = GetToolkitCommands();
563   Вызывает ToolbarBuilder.AddComboButton( FUIAction ( FExecuteAction(), FCanExecuteAction::CreateLambda([this]() { return !IsPaintModeActive(); }) ), FOnGetContent::CreateRaw(this, &FMLDeformerEditorToolkit::GenerateToolsMenuContents, CommandList.ToSharedRef()), TAttribute<FText>::CreateLambda( [this]() { return LOCTEXT("ToolsMenu", "Tools"); } ), LOCTEXT("ToolsMenuTooltip", "Tools"), FSlateIcon(FMLDeformerEditorStyle::Get().GetStyleSetName(), "MLDeformer.VizSettings.TabIcon") )
580   Вызывает ToolbarBuilder.EndSection()
584 Вызывает ToolbarBuilder.BeginSection("Debugging")
586 Вызывает DebugWidget->SetEnabled(TAttribute<bool>::CreateLambda([this]() { return !IsPaintModeActive() && GetDebuggingVisibility() == EVisibility::Visible; }))
591 Вызывает ToolbarBuilder.AddWidget(DebugWidget.ToSharedRef())
592 Вызывает ToolbarBuilder.AddToolBarButton ( FUIAction ( FExecuteAction::CreateLambda([this]() { if (DebugWidget.IsValid()) { DebugWidget->Refresh(); } }), FCanExecuteAction::CreateLambda([this]() { return !IsPaintModeActive() && GetDebuggingVisibility() == EVisibility::Visible; }), FGetActionCheckState::CreateLambda([]() { return ECheckBoxState::Checked; }), FIsActionButtonVisible::CreateLambda([this]() { return true;/*return GetDebuggingVisibility() == EVisibility::Visible;*/ }) ), NAME_None, FText(), LOCTEXT("RefreshDebugTooltip", "Refresh the list of debuggable actors."), FSlateIcon(FMLDeformerEditorStyle::Get().GetStyleSetName(), "MLDeformer.Debug.RefreshIcon"), EUserInterfaceActionType::Button )
608 Вызывает ToolbarBuilder.EndSection()
610 Вызывает ToolbarBuilder.BeginSection("EditorModes")
612 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction ( FExecuteAction::CreateLambda ( [this]() { if (!GetEditorModeManager().IsModeActive(UMLDeformerPaintMode::Id)) { EnablePaintMode(); } else { DisablePaintMode(); } } ), FCanExecuteAction::CreateLambda([this]() { if (ActiveModel.IsValid() && ActiveModel->GetModel() && ActiveModel->GetModel()->GetSkeletalMesh()) { return true; } return false; }), FIsActionChecked::CreateLambda([this] { return IsPaintModeActive(); }) ), NAME_None, LOCTEXT("PaintMode", "Paint Mode"), LOCTEXT("PaintModeTooltip", "Enable or disable vertex attribute painting."), FSlateIcon(), EUserInterfaceActionType::ToggleButton )
```

<a id="sym-79175"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::FillToolbar::__anon4747ff510202

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 516 · function

```
UE::MLDeformer::FMLDeformerEditorToolkit::FillToolbar::__anon4747ff510202()
```

Лямбда AST · строки 516–516

```
516 Захват лямбды — [this]
516 Вызывает Train(false)
```

<a id="sym-79176"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::FillToolbar::__anon4747ff510302

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 517 · function

```
UE::MLDeformer::FMLDeformerEditorToolkit::FillToolbar::__anon4747ff510302()
```

Лямбда AST · строки 517–517

```
517 Захват лямбды — [this]
517 Возвращает IsTrainButtonEnabled() && !IsPaintModeActive()
```

<a id="sym-79177"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::FillToolbar::__anon4747ff510402

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 534 · function

```
UE::MLDeformer::FMLDeformerEditorToolkit::FillToolbar::__anon4747ff510402()
```

Лямбда AST · строки 534–534

```
534 Захват лямбды — [this]
534 Возвращает !IsPaintModeActive()
```

<a id="sym-79178"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::FillToolbar::__anon4747ff510502

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 547 · function

```
UE::MLDeformer::FMLDeformerEditorToolkit::FillToolbar::__anon4747ff510502()
```

Лямбда AST · строки 547–547

```
547 Захват лямбды — [this]
547 Возвращает !IsPaintModeActive()
```

<a id="sym-79179"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::FillToolbar::__anon4747ff510602

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 567 · function

```
UE::MLDeformer::FMLDeformerEditorToolkit::FillToolbar::__anon4747ff510602()
```

Лямбда AST · строки 567–567

```
567 Захват лямбды — [this]
567 Возвращает !IsPaintModeActive()
```

<a id="sym-79180"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::FillToolbar::__anon4747ff510702

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 572 · function

```
UE::MLDeformer::FMLDeformerEditorToolkit::FillToolbar::__anon4747ff510702()
```

Лямбда AST · строки 572–574

```
571 Захват лямбды — [this]
573 Возвращает LOCTEXT("ToolsMenu", "Tools")
```

<a id="sym-79181"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::FillToolbar::__anon4747ff510802

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 587 · function

```
UE::MLDeformer::FMLDeformerEditorToolkit::FillToolbar::__anon4747ff510802()
```

Лямбда AST · строки 587–589

```
586 Захват лямбды — [this]
588 Возвращает !IsPaintModeActive() && GetDebuggingVisibility() == EVisibility::Visible
```

<a id="sym-79182"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::FillToolbar::__anon4747ff510902

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 596 · function

```
UE::MLDeformer::FMLDeformerEditorToolkit::FillToolbar::__anon4747ff510902()
```

Лямбда AST · строки 596–596

```
596 Захват лямбды — [this]
596 Если (DebugWidget.IsValid())
596   Вызывает DebugWidget->Refresh()
```

<a id="sym-79183"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::FillToolbar::__anon4747ff510a02

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 597 · function

```
UE::MLDeformer::FMLDeformerEditorToolkit::FillToolbar::__anon4747ff510a02()
```

Лямбда AST · строки 597–597

```
597 Захват лямбды — [this]
597 Возвращает !IsPaintModeActive() && GetDebuggingVisibility() == EVisibility::Visible
```

<a id="sym-79184"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::FillToolbar::__anon4747ff510b02

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 598 · function

```
UE::MLDeformer::FMLDeformerEditorToolkit::FillToolbar::__anon4747ff510b02()
```

Лямбда AST · строки 598–598

```
598 Захват лямбды — []
598 Возвращает ECheckBoxState::Checked
```

<a id="sym-79185"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::FillToolbar::__anon4747ff510c02

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 599 · function

```
UE::MLDeformer::FMLDeformerEditorToolkit::FillToolbar::__anon4747ff510c02()
```

Лямбда AST · строки 599–599

```
599 Захват лямбды — [this]
599 Возвращает true
```

<a id="sym-79186"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::FillToolbar::__anon4747ff510d02

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 618 · function

```
UE::MLDeformer::FMLDeformerEditorToolkit::FillToolbar::__anon4747ff510d02()
```

Лямбда AST · строки 618–627

```
617 Захват лямбды — [this]
619 Если (!GetEditorModeManager().IsModeActive(UMLDeformerPaintMode::Id))
621   Вызывает EnablePaintMode()
623 Иначе
625   Вызывает DisablePaintMode()
```

<a id="sym-79187"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::FillToolbar::__anon4747ff510e02

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 630 · function

```
UE::MLDeformer::FMLDeformerEditorToolkit::FillToolbar::__anon4747ff510e02()
```

Лямбда AST · строки 630–636

```
629 Захват лямбды — [this]
631 Если (ActiveModel.IsValid() && ActiveModel->GetModel() && ActiveModel->GetModel()->GetSkeletalMesh())
633   Возвращает true
635 Возвращает false
```

<a id="sym-79188"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::FillToolbar::__anon4747ff510f02

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 637 · function

```
UE::MLDeformer::FMLDeformerEditorToolkit::FillToolbar::__anon4747ff510f02
```

Лямбда AST · строки 637–637

```
637 Захват лямбды — [this]
637 Возвращает IsPaintModeActive()
```

<a id="sym-79189"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GetDebuggingVisibility

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 648 · function

```
EVisibility UE::MLDeformer::FMLDeformerEditorToolkit::GetDebuggingVisibility() const
```

AST · строки 648–662

```
650 Если (ActiveModel && ActiveModel->GetModel() && ActiveModel->GetModel()->GetVizSettings())
652   Если (ActiveModel->GetModel()->GetVizSettings()->GetVisualizationMode() == EMLDeformerVizMode::TestData)
654     Возвращает EVisibility::Visible
656   Иначе
658     Возвращает EVisibility::Collapsed
661 Возвращает EVisibility::Visible
```

<a id="sym-79190"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::HandleTrainingResult

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 664 · function

```
bool UE::MLDeformer::FMLDeformerEditorToolkit::HandleTrainingResult(ETrainingResult TrainingResult,double TrainingDuration,bool & bOutUsePartiallyTrained,bool bSuppressDialogs,bool & bOutSuccess)
```

AST · строки 664–797

```
666 Записывает в bOutSuccess значение false
667 Записывает в bOutUsePartiallyTrained значение true
669 Объявляет — FText WindowMessage;
672 Объявляет — const int32 Hours = static_cast<int32>(TrainingDuration / 3600);
673 Обновляет TrainingDuration операцией -= с Hours * 3600.0
674 Объявляет — const int32 Minutes = static_cast<int32>(TrainingDuration / 60);
675 Обновляет TrainingDuration операцией -= с Minutes * 60.0
676 Объявляет — const int32 Seconds = static_cast<int32>(TrainingDuration);
679 Объявляет — FFormatNamedArguments Args;
680 Объявляет — FNumberFormattingOptions NumberOptions;
681 Вызывает NumberOptions.SetMinimumIntegralDigits(2)
682 Вызывает NumberOptions.SetUseGrouping(false)
683 Вызывает Args.Add(TEXT("Hours"), FText::AsNumber(Hours, &NumberOptions))
684 Вызывает Args.Add(TEXT("Minutes"), FText::AsNumber(Minutes, &NumberOptions))
685 Вызывает Args.Add(TEXT("Seconds"), FText::AsNumber(Seconds, &NumberOptions))
686 Объявляет — const FText FormatString = LOCTEXT("TrainingDurationFormat", "{Hours}:{Minutes}:{Seconds} (HH:MM:SS)");
687 Объявляет — const FText TrainingDurationText = FText::Format(FormatString, Args);
688 Вызывает UE_LOGF(LogMLDeformer, Display, "Training duration: %ls", *TrainingDurationText.ToString())
690 Объявляет — bool bMarkDirty = false;
691 Выбор ветви — switch (TrainingResult)
694   Ветка ETrainingResult::Success
696     Вызывает ActiveModel->SetResamplingInputOutputsNeeded(false)
697     Если (!ActiveModel->LoadTrainedNetwork())
699       Вызывает GEditor->PlayEditorSound(TEXT("/Engine/EditorSounds/Notifications/CompileFailed_Cue.CompileFailed_Cue"))
700       Записывает в WindowMessage значение LOCTEXT("TrainingOnnxLoadFailed", "Training completed but resulting network couldn't be loaded!\n")
702     Иначе
704       Вызывает GEditor->PlayEditorSound(TEXT("/Engine/EditorSounds/Notifications/CompileSuccess_Cue.CompileSuccess_Cue"))
705       Объявляет — FFormatNamedArguments SuccessArgs;
706       Вызывает SuccessArgs.Add(TEXT("Duration"), TrainingDurationText)
707       Записывает в WindowMessage значение FText::Format(LOCTEXT("TrainingSuccess", "Training completed successfully!\n\nTraining time: {Duration}\n"), SuccessArgs)
708       Вызывает ActiveModel->InitInputInfo(ActiveModel->GetModel()->GetInputInfo())
709       Записывает в bMarkDirty значение true
710       Записывает в bOutSuccess значение true
713     Выходит из ближайшего цикла или switch — break;
716   Ветка ETrainingResult::Aborted
718     Вызывает ActiveModel->SetResamplingInputOutputsNeeded(false)
720     Объявляет — EAppReturnType::Type ReturnType = EAppReturnType::No;
721     Если (!bSuppressDialogs)
723       Записывает в ReturnType значение FMessageDialog::Open( EAppMsgType::YesNo, LOCTEXT("TrainingAbortedMessage", "Training has been aborted.\nThe neural network has only been partially trained.\nWould you like to use this partially trained network?\n"), LOCTEXT("TrainingAbortedMessageTitle", "Use partially trained network?"))
729     Если (ReturnType == EAppReturnType::Yes)
731       Если (!ActiveModel->LoadTrainedNetwork())
733         Вызывает ShowNotification(LOCTEXT("TrainingOnnxLoadFailedPartial", "Training partially completed, but resulting network couldn't be loaded!"), SNotificationItem::ECompletionState::CS_Fail, true)
735       Иначе
737         Вызывает ShowNotification(LOCTEXT("PartialTrainingSuccess", "Training partially completed!"), SNotificationItem::ECompletionState::CS_Success, true)
738         Вызывает ActiveModel->InitInputInfo(ActiveModel->GetModel()->GetInputInfo())
739         Записывает в bMarkDirty значение true
742     Иначе
744       Записывает в bOutUsePartiallyTrained значение false
745       Вызывает ShowNotification(LOCTEXT("TrainingAborted", "Training aborted!"), SNotificationItem::ECompletionState::CS_None, true)
748     Записывает в bOutSuccess значение true
750     Выходит из ближайшего цикла или switch — break;
753   Ветка ETrainingResult::AbortedCantUse
755     Вызывает ShowNotification(LOCTEXT("TrainingAborted", "Training aborted!"), SNotificationItem::ECompletionState::CS_None, true)
756     Записывает в WindowMessage значение LOCTEXT("TrainingAbortedCantUse", "Training aborted by user.\n")
758     Выходит из ближайшего цикла или switch — break;
761   Ветка ETrainingResult::FailOnData
763     Вызывает GEditor->PlayEditorSound(TEXT("/Engine/EditorSounds/Notifications/CompileFailed_Cue.CompileFailed_Cue"))
764     Записывает в WindowMessage значение LOCTEXT("TrainingFailedOnData", "Training failed!\nCheck input parameters or sequence length.\n")
766     Выходит из ближайшего цикла или switch — break;
769   Ветка ETrainingResult::FailPythonError
771     Вызывает GEditor->PlayEditorSound(TEXT("/Engine/EditorSounds/Notifications/CompileFailed_Cue.CompileFailed_Cue"))
772     Записывает в WindowMessage значение LOCTEXT("TrainingPythonError", "Training failed!\nThere is a python error, please check the output log.\n")
774     Выходит из ближайшего цикла или switch — break;
777   Ветка ETrainingResult::Other
779     Вызывает GEditor->PlayEditorSound(TEXT("/Engine/EditorSounds/Notifications/CompileFailed_Cue.CompileFailed_Cue"))
780     Записывает в WindowMessage значение LOCTEXT("TrainingOtherError", "Training failed!\nPlease check the output log.\n")
782     Выходит из ближайшего цикла или switch — break;
785   Ветка default
786     Вызывает checkf(false, TEXT("Unknown error code"))
790 Если (!WindowMessage.IsEmpty() && !bSuppressDialogs)
792   Вызывает FMessageDialog::Open(EAppMsgType::Ok, WindowMessage, LOCTEXT("TrainingResultsWindowTitle", "Training Results"))
795 Вызывает ActiveModel->UpdateDeformerGraph()
796 Возвращает bMarkDirty
```

<a id="sym-79191"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GetToolkitFName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 799 · function

```
FName UE::MLDeformer::FMLDeformerEditorToolkit::GetToolkitFName() const
```

Возвращает результат FName с аргументами "MLDeformerFrameworkEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 799–802

```
801 Возвращает FName("MLDeformerFrameworkEditor")
```

<a id="sym-79192"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GetBaseToolkitName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 804 · function

```
FText UE::MLDeformer::FMLDeformerEditorToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "MLDeformerFrameworkEditorAppLabel", "ML Deformer Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 804–807

```
806 Возвращает LOCTEXT("MLDeformerFrameworkEditorAppLabel", "ML Deformer Editor")
```

<a id="sym-79193"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::ShowNotification

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 809 · function

```
void UE::MLDeformer::FMLDeformerEditorToolkit::ShowNotification(const FText & Message,SNotificationItem::ECompletionState State,bool PlaySound) const
```

AST · строки 809–834

```
811 Объявляет — FNotificationInfo Info(Message);
812 Записывает в Info.FadeInDuration значение 0.1f
813 Записывает в Info.FadeOutDuration значение 0.5f
814 Записывает в Info.ExpireDuration значение 3.5f
815 Записывает в Info.bUseThrobber значение false
816 Записывает в Info.bUseSuccessFailIcons значение true
817 Записывает в Info.bUseLargeFont значение true
818 Записывает в Info.bFireAndForget значение true
819 Записывает в Info.bAllowThrottleWhenFrameRateIsLow значение false
820 Объявляет — auto NotificationItem = FSlateNotificationManager::Get().AddNotification(Info);
821 Вызывает NotificationItem->SetCompletionState(State)
822 Вызывает NotificationItem->ExpireAndFadeout()
824 Если (PlaySound)
826   Выбор ветви — switch (State)
828     Ветка SNotificationItem::ECompletionState::CS_Success
828       Вызывает GEditor->PlayEditorSound(TEXT("/Engine/EditorSounds/Notifications/CompileSuccess_Cue.CompileSuccess_Cue"))
828       Выходит из ближайшего цикла или switch — break;
829     Ветка SNotificationItem::ECompletionState::CS_Fail
829       Вызывает GEditor->PlayEditorSound(TEXT("/Engine/EditorSounds/Notifications/CompileFailed_Cue.CompileFailed_Cue"))
829       Выходит из ближайшего цикла или switch — break;
830     Ветка SNotificationItem::ECompletionState::CS_Pending
830       Вызывает GEditor->PlayEditorSound(TEXT("/Engine/EditorSounds/Notifications/CompileStart_Cue.CompileStart_Cue"))
830       Выходит из ближайшего цикла или switch — break;
831     Ветка default
831       Операция — ;
832   Операция — ;
```

<a id="sym-79194"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GetToolkitName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 836 · function

```
FText UE::MLDeformer::FMLDeformerEditorToolkit::GetToolkitName() const
```

AST · строки 836–841

```
838 Объявляет — FFormatNamedArguments Args;
839 Вызывает Args.Add(TEXT("AssetName"), FText::FromString(DeformerAsset->GetName()))
840 Возвращает FText::Format(LOCTEXT("MLDeformerEditorToolkitName", "{AssetName}"), Args)
```

<a id="sym-79195"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GetWorldCentricTabColorScale

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 843 · function

```
FLinearColor UE::MLDeformer::FMLDeformerEditorToolkit::GetWorldCentricTabColorScale() const
```

AST · строки 843–846

```
845 Возвращает FLinearColor::White
```

<a id="sym-79196"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GetWorldCentricTabPrefix

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 848 · function

```
FString UE::MLDeformer::FMLDeformerEditorToolkit::GetWorldCentricTabPrefix() const
```

Возвращает результат TEXT с аргументами "MLDeformerFrameworkEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 848–851

```
850 Возвращает TEXT("MLDeformerFrameworkEditor")
```

<a id="sym-79197"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::AddReferencedObjects

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 853 · function

```
void UE::MLDeformer::FMLDeformerEditorToolkit::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами DeformerAsset. Сам вызов записан как отдельная инструкция.

AST · строки 853–856

```
855 Вызывает Collector.AddReferencedObject(DeformerAsset)
```

<a id="sym-79198"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GetStatId

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 858 · function

```
TStatId UE::MLDeformer::FMLDeformerEditorToolkit::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FMLDeformerEditorToolkit, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 858–861

```
860 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FMLDeformerEditorToolkit, STATGROUP_Tickables)
```

<a id="sym-79199"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::PostUndo

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 863 · function

```
void UE::MLDeformer::FMLDeformerEditorToolkit::PostUndo(bool bSuccess)
```

AST · строки 863–869

```
865 Если (ActiveModel && !IsPaintModeActive())
867   Вызывает ActiveModel->TriggerInputAssetChanged(true)
```

<a id="sym-79200"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::PostRedo

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 871 · function

```
void UE::MLDeformer::FMLDeformerEditorToolkit::PostRedo(bool bSuccess)
```

AST · строки 871–877

```
873 Если (ActiveModel && !IsPaintModeActive())
875   Вызывает ActiveModel->TriggerInputAssetChanged(true)
```

<a id="sym-79201"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::HandlePreviewSceneCreated

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 879 · function

```
void UE::MLDeformer::FMLDeformerEditorToolkit::HandlePreviewSceneCreated(const TSharedRef<IPersonaPreviewScene> & InPersonaPreviewScene)
```

AST · строки 879–900

```
881 Если (ActiveModel)
883   Вызывает ActiveModel->SetDefaultDeformerGraphIfNeeded()
884   Вызывает ActiveModel->CreateActors(InPersonaPreviewScene)
885   Вызывает ActiveModel->UpdateActorVisibility()
887   Если (GetModelDetailsView())
889     Вызывает GetModelDetailsView()->SetObject(nullptr, true)
892   Если (GetVizSettingsDetailsView())
894     Вызывает GetVizSettingsDetailsView()->SetObject(nullptr, true)
896   Вызывает ActiveModel->CreateHeatMapAssets()
897   Вызывает ActiveModel->SetHeatMapMaterialEnabled(ActiveModel->GetModel()->GetVizSettings()->GetShowHeatMap())
898   Вызывает ActiveModel->SetResamplingInputOutputsNeeded(true)
```

<a id="sym-79202"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::HandleDetailsCreated

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 902 · function

```
void UE::MLDeformer::FMLDeformerEditorToolkit::HandleDetailsCreated(const TSharedRef<class IDetailsView> & InDetailsView)
```

AST · строки 902–906

```
904 Записывает в ModelDetailsView значение InDetailsView
905 Вызывает InDetailsView->OnFinishedChangingProperties().AddSP(this, &FMLDeformerEditorToolkit::OnFinishedChangingDetails)
```

<a id="sym-79203"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::OnFinishedChangingDetails

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 908 · function

```
void UE::MLDeformer::FMLDeformerEditorToolkit::OnFinishedChangingDetails(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 908–920

```
910 Объявляет — const FProperty* Property = PropertyChangedEvent.Property;
911 Если (Property == nullptr)
913   Завершает вызов без значения
916 Если (Property->GetFName() == UMLDeformerVizSettings::GetVisualizationModePropertyName())
918   Вызывает OnSwitchedVisualizationMode()
```

<a id="sym-79204"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::OnSwitchedVisualizationMode

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 922 · function

```
void UE::MLDeformer::FMLDeformerEditorToolkit::OnSwitchedVisualizationMode()
```

AST · строки 922–959

```
925 Вызывает UpdateTimeSliderRange()
927 Если (ActiveModel)
929   Объявляет — UMLDeformerVizSettings* VizSettings = ActiveModel->GetModel()->GetVizSettings();
930   Если (VizSettings)
932     Вызывает ActiveModel->UpdateActorVisibility()
934     Если (VizSettings->GetVisualizationMode() == EMLDeformerVizMode::TrainingData)
936       Вызывает ActiveModel->ClampCurrentTrainingFrameIndex()
937       Объявляет — const int32 CurrentFrameNumber = ActiveModel->GetModel()->GetVizSettings()->GetTrainingFrameNumber();
938       Вызывает ActiveModel->SetTrainingFrame(CurrentFrameNumber, false)
939       Вызывает ActiveModel->SampleDeltas()
941     Иначе
941       Если (VizSettings->GetVisualizationMode() == EMLDeformerVizMode::TestData)
943         Вызывает ActiveModel->ClampCurrentTestFrameIndex()
944         Объявляет — const int32 CurrentFrameNumber = ActiveModel->GetModel()->GetVizSettings()->GetTestingFrameNumber();
945         Вызывает ActiveModel->SetTestFrame(CurrentFrameNumber, false)
948     Если (GetVizSettingsDetailsView())
950       Вызывает GetVizSettingsDetailsView()->ForceRefresh()
953     Вызывает ActiveModel->SetHeatMapMaterialEnabled(VizSettings->GetShowHeatMap())
954     Вызывает ActiveModel->UpdateDeformerGraph()
955     Вызывает ActiveModel->HandleVizModeChanged(VizSettings->GetVisualizationMode())
958 Вызывает ZoomOnActors()
```

<a id="sym-79205"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GetDebugActorComponentSpaceTransforms

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 961 · function

```
TArray<FTransform> UE::MLDeformer::FMLDeformerEditorToolkit::GetDebugActorComponentSpaceTransforms() const
```

AST · строки 961–1021

```
963 Объявляет — const FMLDeformerEditorModel* EditorModel = GetActiveModel();
964 Если (EditorModel)
966   Объявляет — const AActor* DebugActor = GetDebugActor();
967   Если (DebugActor && EditorModel->GetModel())
969     Объявляет — const USkeletalMesh* ModelSkelMesh = EditorModel->GetModel()->GetSkeletalMesh();
970     Если (ModelSkelMesh)
972       Перебор — for (const UActorComponent* Component : DebugActor->GetComponents())
974         Объявляет — const USkeletalMeshComponent* DebugActorSkelMeshComponent = Cast<USkeletalMeshComponent>(Component);
975         Если (DebugActorSkelMeshComponent)
977           Если (DebugActorSkelMeshComponent->GetSkeletalMeshAsset() != ModelSkelMesh)
979             Переходит к следующей итерации — continue;
982           Объявляет — const USkinnedMeshComponent* LeaderPoseComponent = DebugActorSkelMeshComponent->LeaderPoseComponent.Get();
983           Если (LeaderPoseComponent && !LeaderPoseComponent->GetComponentSpaceTransforms().IsEmpty())
985             Объявляет — const FReferenceSkeleton& RefSkel = ModelSkelMesh->GetRefSkeleton();
986             Объявляет — const int32 NumBones = RefSkel.GetNum();
988             Объявляет — TArray<FTransform> OutTransforms;
989             Вызывает OutTransforms.SetNumUninitialized(NumBones)
991             Объявляет — const TArray<FTransform>& FollowerComponentTransforms = DebugActorSkelMeshComponent->GetComponentSpaceTransforms();
992             Объявляет — const TArray<FTransform>& LeaderComponentTransforms = LeaderPoseComponent->GetComponentSpaceTransforms();
994             Объявляет — const TArray<int32>& BoneMap = DebugActorSkelMeshComponent->GetLeaderBoneMap();
995             Цикл — for (int32 Index = 0; Index < NumBones; ++Index)
997               Объявляет — const int32 LeaderTransformIndex = BoneMap[Index];
998               Если (LeaderTransformIndex != INDEX_NONE)
1000                 Записывает в OutTransforms[Index] значение LeaderComponentTransforms[LeaderTransformIndex]
1002               Иначе
1004                 Записывает в OutTransforms[Index] значение FollowerComponentTransforms[Index]
1008             Возвращает MoveTemp(OutTransforms)
1010           Иначе
1012             Возвращает DebugActorSkelMeshComponent->GetComponentSpaceTransforms()
1020 Возвращает TArray<FTransform>()
```

<a id="sym-79206"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::ZoomOnActors

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 1023 · function

```
void UE::MLDeformer::FMLDeformerEditorToolkit::ZoomOnActors()
```

AST · строки 1023–1039

```
1026 Если (bIsInitialized)
1028   Объявляет — FMLDeformerEditorMode* EditorMode = static_cast<FMLDeformerEditorMode*>(GetEditorModeManager().GetActiveMode(FMLDeformerEditorMode::ModeName));
1029   Если (EditorMode && PersonaViewport.IsValid())
1031     Объявляет — FSphere Sphere;
1032     Если (EditorMode->GetCameraTarget(Sphere))
1034       Объявляет — const FBox Box(Sphere.Center - FVector(Sphere.W, 0.0f, 0.0f), Sphere.Center + FVector(Sphere.W, 0.0f, 0.0f));
1035       Вызывает PersonaViewport->GetViewportClient().FocusViewportOnBox(Box)
```

<a id="sym-79207"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::HandleViewportCreated

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 1041 · function

```
void UE::MLDeformer::FMLDeformerEditorToolkit::HandleViewportCreated(const TSharedRef<IPersonaViewport> & InPersonaViewport)
```

AST · строки 1041–1056

```
1043 Записывает в PersonaViewport значение InPersonaViewport
1045 Вызывает InPersonaViewport->AddOverlayWidget( SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(FMargin(5.0f, 40.0f)) [ SNew(STextBlock) .Text(this, &FMLDeformerEditorToolkit::GetOverlayText) .Visibility(EVisibility::HitTestInvisible) .ColorAndOpacity(FLinearColor(1.0f, 0.5f, 0.0f, 1.0f)) ] )
```

<a id="sym-79208"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GetOverlayText

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 1058 · function

```
FText UE::MLDeformer::FMLDeformerEditorToolkit::GetOverlayText() const
```

AST · строки 1058–1066

```
1060 Если (!ActiveModel)
1062   Возвращает FText::GetEmpty()
1065 Возвращает ActiveModel->GetOverlayText()
```

<a id="sym-79209"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GetModelDetailsView

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 1068 · function

```
IDetailsView * UE::MLDeformer::FMLDeformerEditorToolkit::GetModelDetailsView() const
```

Возвращает результат ModelDetailsView.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1068–1071

```
1070 Возвращает ModelDetailsView.Get()
```

<a id="sym-79210"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GetVizSettingsDetailsView

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 1073 · function

```
IDetailsView * UE::MLDeformer::FMLDeformerEditorToolkit::GetVizSettingsDetailsView() const
```

Возвращает результат VizSettingsDetailsView.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1073–1076

```
1075 Возвращает VizSettingsDetailsView.Get()
```

<a id="sym-79211"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::SetTimeSlider

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 1078 · function

```
void UE::MLDeformer::FMLDeformerEditorToolkit::SetTimeSlider(TSharedPtr<SMLDeformerTimeline> InTimeSlider)
```

Выполняет присваивание TimeSlider из InTimeSlider. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1078–1081

```
1080 Записывает в TimeSlider значение InTimeSlider
```

<a id="sym-79212"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GetTimeSlider

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 1083 · function

```
SMLDeformerTimeline * UE::MLDeformer::FMLDeformerEditorToolkit::GetTimeSlider() const
```

Возвращает результат TimeSlider.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1083–1086

```
1085 Возвращает TimeSlider.Get()
```

<a id="sym-79213"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::CalcTimelinePosition

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 1088 · function

```
double UE::MLDeformer::FMLDeformerEditorToolkit::CalcTimelinePosition() const
```

AST · строки 1088–1104

```
1090 Если (ActiveModel)
1092   Объявляет — const UMLDeformerVizSettings* VizSettings = ActiveModel->GetModel()->GetVizSettings();
1093   Если (VizSettings->GetVisualizationMode() == EMLDeformerVizMode::TrainingData)
1095     Возвращает ActiveModel->CalcTrainingTimelinePosition()
1097   Иначе
1097     Если (VizSettings->GetVisualizationMode() == EMLDeformerVizMode::TestData)
1099       Возвращает ActiveModel->CalcTestTimelinePosition()
1103 Возвращает 0.0
```

<a id="sym-79214"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::OnTimeSliderScrubPositionChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 1106 · function

```
void UE::MLDeformer::FMLDeformerEditorToolkit::OnTimeSliderScrubPositionChanged(double NewScrubTime,bool bIsScrubbing)
```

AST · строки 1106–1112

```
1108 Если (ActiveModel)
1110   Вызывает ActiveModel->OnTimeSliderScrubPositionChanged(NewScrubTime, bIsScrubbing)
```

<a id="sym-79215"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::UpdateTimeSliderRange

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 1114 · function

```
void UE::MLDeformer::FMLDeformerEditorToolkit::UpdateTimeSliderRange()
```

AST · строки 1114–1138

```
1116 Если (!ActiveModel.IsValid())
1118   Вызывает SetTimeSliderRange(0.0, 1.0)
1119   Завершает вызов без значения
1122 Объявляет — const UMLDeformerVizSettings* VizSettings = ActiveModel->GetModel()->GetVizSettings();
1123 Если (VizSettings->GetVisualizationMode() == EMLDeformerVizMode::TrainingData)
1125   Объявляет — const UAnimSequence* AnimSeq = ActiveModel.Get() ? ActiveModel->GetActiveTrainingInputAnimSequence() : nullptr;
1126   Объявляет — const double Duration = AnimSeq ? AnimSeq->GetPlayLength() : 0.0;
1127   Вызывает SetTimeSliderRange(0.0, Duration)
1129 Иначе
1130   Если (VizSettings->GetVisualizationMode() == EMLDeformerVizMode::TestData)
1132     Объявляет — const UAnimSequence* AnimSeq = ActiveModel.Get() ? ActiveModel->GetModel()->GetVizSettings()->GetTestAnimSequence() : nullptr;
1133     Объявляет — const double Duration = AnimSeq ? AnimSeq->GetPlayLength() : 0.0;
1134     Вызывает SetTimeSliderRange(0.0, Duration)
1137 Вызывает ActiveModel->ClampCurrentTrainingFrameIndex()
```

<a id="sym-79216"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::SetTimeSliderRange

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 1140 · function

```
void UE::MLDeformer::FMLDeformerEditorToolkit::SetTimeSliderRange(double StartTime,double EndTime)
```

AST · строки 1140–1147

```
1142 Объявляет — TRange<double> ViewRange(StartTime, EndTime);
1143 Если (ActiveModel.IsValid())
1145   Вызывает ActiveModel->SetViewRange(ViewRange)
```

<a id="sym-79217"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::SwitchModelType

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 1149 · function

```
bool UE::MLDeformer::FMLDeformerEditorToolkit::SwitchModelType(UClass * ModelType,bool bForceChange)
```

AST · строки 1149–1167

```
1151 Объявляет — FMLDeformerEditorModule& EditorModule = FModuleManager::GetModuleChecked<FMLDeformerEditorModule>("MLDeformerFrameworkEditor");
1152 Объявляет — FMLDeformerEditorModelRegistry& ModelRegistry = EditorModule.GetModelRegistry();
1155 Объявляет — TArray<UClass*> ModelTypes;
1156 Вызывает ModelRegistry.GetRegisteredModels().GenerateKeyArray(ModelTypes)
1159 Объявляет — const int32 Index = ModelTypes.Find(ModelType);
1160 Если (Index == INDEX_NONE)
1162   Возвращает false
1165 Вызывает OnModelChanged(Index, bForceChange)
1166 Возвращает true
```

<a id="sym-79218"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::AddToolsMenuExtender

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 1169 · function

```
void UE::MLDeformer::FMLDeformerEditorToolkit::AddToolsMenuExtender(TUniquePtr<FToolsMenuExtender> Extender)
```

AST · строки 1169–1173

```
1171 Объявляет — FScopeLock Lock(&ExtendersMutex);
1172 Вызывает ToolsMenuExtenders.Emplace(MoveTemp(Extender))
```

<a id="sym-79219"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GetToolsMenuExtenders

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 1175 · function

```
TConstArrayView<TUniquePtr<FToolsMenuExtender>> UE::MLDeformer::FMLDeformerEditorToolkit::GetToolsMenuExtenders()
```

AST · строки 1175–1179

```
1177 Объявляет — FScopeLock Lock(&ExtendersMutex);
1178 Возвращает ToolsMenuExtenders
```

<a id="sym-79220"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::EnablePaintMode

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 1181 · function

```
void UE::MLDeformer::FMLDeformerEditorToolkit::EnablePaintMode()
```

AST · строки 1181–1217

```
1183 Вызывает GetEditorModeManager().DeactivateMode(FMLDeformerEditorMode::ModeName)
1184 Вызывает GetEditorModeManager().ActivateMode(UMLDeformerPaintMode::Id)
1186 Объявляет — UEdMode* ActiveMode = GetEditorModeManager().GetActiveScriptableMode(UMLDeformerPaintMode::Id);
1187 Если (UMLDeformerPaintMode* PaintMode = CastChecked<UMLDeformerPaintMode>(ActiveMode))
1189   Вызывает PaintMode->SetMLDeformerEditor(this)
1191   Если (ActiveModel.IsValid())
1193     Вызывает ActiveModel->UpdatePaintModePose()
1197   Объявляет — TSharedPtr<SDockTab> VizTab = TabManager->FindExistingLiveTab(FMLDeformerVizSettingsTabSummoner::TabID);
1198   Если (VizTab.IsValid())
1200     Вызывает VizTab->SetEnabled(false)
1201     Вызывает VizTab->GetContent()->SetEnabled(false)
1204   Объявляет — TSharedPtr<SDockTab> DetailsTab = TabManager->FindExistingLiveTab(FPersonaTabs::DetailsID);
1205   Если (DetailsTab.IsValid())
1207     Вызывает DetailsTab->SetEnabled(false)
1208     Вызывает DetailsTab->GetContent()->SetEnabled(false)
1212 Если (ActiveModel.IsValid())
1214   Вызывает ActiveModel->UpdateActorVisibility()
1215   Вызывает ActiveModel->UpdateLabels()
```

<a id="sym-79221"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::DisablePaintMode

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 1219 · function

```
void UE::MLDeformer::FMLDeformerEditorToolkit::DisablePaintMode()
```

AST · строки 1219–1245

```
1221 Вызывает GetEditorModeManager().DeactivateMode(UMLDeformerPaintMode::Id)
1222 Вызывает GetEditorModeManager().ActivateMode(FMLDeformerEditorMode::ModeName)
1225 Объявляет — TSharedPtr<SDockTab> VizTab = TabManager->FindExistingLiveTab(FMLDeformerVizSettingsTabSummoner::TabID);
1226 Если (VizTab.IsValid())
1228   Вызывает VizTab->SetEnabled(true)
1229   Вызывает VizTab->GetContent()->SetEnabled(true)
1232 Объявляет — TSharedPtr<SDockTab> DetailsTab = TabManager->FindExistingLiveTab(FPersonaTabs::DetailsID);
1233 Если (DetailsTab.IsValid())
1235   Вызывает DetailsTab->SetEnabled(true)
1236   Вызывает DetailsTab->GetContent()->SetEnabled(true)
1240 Если (ActiveModel.IsValid())
1242   Вызывает ActiveModel->UpdateLabels()
1243   Вызывает ActiveModel->RequestTriggerInputAssetsChangedNextTick()
```

<a id="sym-79222"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::IsDefaultModeActive

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 1247 · function

```
bool UE::MLDeformer::FMLDeformerEditorToolkit::IsDefaultModeActive() const
```

AST · строки 1247–1254

```
1249 Если (GetPersonaToolkitPointer() == nullptr)
1251   Возвращает true
1253 Возвращает GetEditorModeManager().IsModeActive(FMLDeformerEditorMode::ModeName)
```

<a id="sym-79223"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::IsPaintModeActive

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 1256 · function

```
bool UE::MLDeformer::FMLDeformerEditorToolkit::IsPaintModeActive() const
```

AST · строки 1256–1263

```
1258 Если (GetPersonaToolkitPointer() == nullptr)
1260   Возвращает true
1262 Возвращает GetEditorModeManager().IsModeActive(UMLDeformerPaintMode::Id)
```

<a id="sym-79224"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::AddViewportOverlayWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 1265 · function

```
void UE::MLDeformer::FMLDeformerEditorToolkit::AddViewportOverlayWidget(TSharedRef<SWidget> InViewportOverlayWidget,int32 ZOrder)
```

AST · строки 1265–1271

```
1267 Если (GetViewport().IsValid())
1269   Вызывает GetViewport()->AddOverlayWidget(InViewportOverlayWidget, ZOrder)
```

<a id="sym-79225"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::RemoveViewportOverlayWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 1273 · function

```
void UE::MLDeformer::FMLDeformerEditorToolkit::RemoveViewportOverlayWidget(TSharedRef<SWidget> InViewportOverlayWidget)
```

AST · строки 1273–1279

```
1275 Если (GetViewport().IsValid())
1277   Вызывает GetViewport()->RemoveOverlayWidget(InViewportOverlayWidget)
```

<a id="sym-79226"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::Tick

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorToolkit.cpp, строка 1281 · function

```
void UE::MLDeformer::FMLDeformerEditorToolkit::Tick(float DeltaTime)
```

AST · строки 1281–1288

```
1283 Если (bNeedsPaintModeDisable)
1285   Вызывает DisablePaintMode()
1286   Записывает в bNeedsPaintModeDisable значение false
```

<a id="sym-79227"></a>

## UE::MLDeformer::FMLDeformerGeomCacheActor::FMLDeformerGeomCacheActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerGeomCacheActor.cpp, строка 9 · function

```
UE::MLDeformer::FMLDeformerGeomCacheActor::FMLDeformerGeomCacheActor(const FConstructSettings & Settings)
```

AST · строки 9–12

```
10 Инициализирует — : FMLDeformerEditorActor(Settings)
11 Пустое тело функции.
```

<a id="sym-79228"></a>

## UE::MLDeformer::FMLDeformerGeomCacheActor::SetVisibility

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerGeomCacheActor.cpp, строка 14 · function

```
void UE::MLDeformer::FMLDeformerGeomCacheActor::SetVisibility(bool bIsVisible)
```

AST · строки 14–22

```
16 Вызывает FMLDeformerEditorActor::SetVisibility(bIsVisible)
18 Если (GeomCacheComponent && bIsVisible != GeomCacheComponent->IsVisible())
20   Вызывает GeomCacheComponent->SetVisibility(bIsVisible, true)
```

<a id="sym-79229"></a>

## UE::MLDeformer::FMLDeformerGeomCacheActor::IsVisible

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerGeomCacheActor.cpp, строка 24 · function

```
bool UE::MLDeformer::FMLDeformerGeomCacheActor::IsVisible() const
```

AST · строки 24–37

```
26 Если (SkeletalMeshComponent)
28   Возвращает SkeletalMeshComponent->IsVisible()
31 Если (GeomCacheComponent)
33   Возвращает GeomCacheComponent->IsVisible()
36 Возвращает true
```

<a id="sym-79230"></a>

## UE::MLDeformer::FMLDeformerGeomCacheActor::HasVisualMesh

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerGeomCacheActor.cpp, строка 39 · function

```
bool UE::MLDeformer::FMLDeformerGeomCacheActor::HasVisualMesh() const
```

AST · строки 39–52

```
41 Если (SkeletalMeshComponent && SkeletalMeshComponent->GetSkeletalMeshAsset())
43   Возвращает true
46 Если (GeomCacheComponent && GeomCacheComponent->GetGeometryCache())
48   Возвращает true
51 Возвращает false
```

<a id="sym-79231"></a>

## UE::MLDeformer::FMLDeformerGeomCacheActor::SetPlayPosition

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerGeomCacheActor.cpp, строка 54 · function

```
void UE::MLDeformer::FMLDeformerGeomCacheActor::SetPlayPosition(float TimeInSeconds,bool bAutoPause)
```

AST · строки 54–70

```
56 Если (SkeletalMeshComponent)
58   Вызывает SkeletalMeshComponent->SetPosition(TimeInSeconds)
59   Если (bAutoPause)
61     Записывает в SkeletalMeshComponent->bPauseAnims значение true
65 Если (GeomCacheComponent)
67   Вызывает GeomCacheComponent->SetManualTick(true)
68   Вызывает GeomCacheComponent->TickAtThisTime(TimeInSeconds, false, false, false)
```

<a id="sym-79232"></a>

## UE::MLDeformer::FMLDeformerGeomCacheActor::GetPlayPosition

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerGeomCacheActor.cpp, строка 72 · function

```
float UE::MLDeformer::FMLDeformerGeomCacheActor::GetPlayPosition() const
```

AST · строки 72–89

```
74 Если (SkeletalMeshComponent)
76   Возвращает SkeletalMeshComponent->GetPosition()
79 Если (GeomCacheComponent)
81   Объявляет — float Duration = GeomCacheComponent->GetDuration();
82   Объявляет — float AnimTime = GeomCacheComponent->GetAnimationTime();
83   Объявляет — float StartTime = GeomCacheComponent->GetStartTimeOffset();
84   Объявляет — float DeltaTime = AnimTime - StartTime;
85   Возвращает DeltaTime > Duration ? FMath::Fmod(DeltaTime, Duration) : DeltaTime
88 Возвращает 0.0f
```

<a id="sym-79233"></a>

## UE::MLDeformer::FMLDeformerGeomCacheActor::SetPlaySpeed

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerGeomCacheActor.cpp, строка 91 · function

```
void UE::MLDeformer::FMLDeformerGeomCacheActor::SetPlaySpeed(float PlaySpeed)
```

AST · строки 91–102

```
93 Если (SkeletalMeshComponent)
95   Вызывает SkeletalMeshComponent->SetPlayRate(PlaySpeed)
98 Если (GeomCacheComponent)
100   Вызывает GeomCacheComponent->SetPlaybackSpeed(PlaySpeed)
```

<a id="sym-79234"></a>

## UE::MLDeformer::FMLDeformerGeomCacheActor::Pause

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerGeomCacheActor.cpp, строка 104 · function

```
void UE::MLDeformer::FMLDeformerGeomCacheActor::Pause(bool bPaused)
```

AST · строки 104–115

```
106 Если (SkeletalMeshComponent)
108   Записывает в SkeletalMeshComponent->bPauseAnims значение bPaused
111 Если (GeomCacheComponent)
113   Вызывает GeomCacheComponent->SetManualTick(bPaused)
```

<a id="sym-79235"></a>

## UE::MLDeformer::FMLDeformerGeomCacheActor::IsPlaying

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerGeomCacheActor.cpp, строка 117 · function

```
bool UE::MLDeformer::FMLDeformerGeomCacheActor::IsPlaying() const
```

AST · строки 117–130

```
119 Если (SkeletalMeshComponent)
121   Возвращает !SkeletalMeshComponent->bPauseAnims
124 Если (GeomCacheComponent)
126   Возвращает GeomCacheComponent->IsPlaying()
129 Возвращает false
```

<a id="sym-79236"></a>

## UE::MLDeformer::FMLDeformerGeomCacheActor::GetBoundingBox

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerGeomCacheActor.cpp, строка 132 · function

```
FBox UE::MLDeformer::FMLDeformerGeomCacheActor::GetBoundingBox() const
```

AST · строки 132–147

```
134 Если (SkeletalMeshComponent)
136   Возвращает SkeletalMeshComponent->Bounds.GetBox()
139 Если (GeomCacheComponent)
141   Возвращает GeomCacheComponent->Bounds.GetBox()
144 Объявляет — FBox Box;
145 Вызывает Box.Init()
146 Возвращает Box
```

<a id="sym-79237"></a>

## UE::MLDeformer::FMLDeformerGeomCacheEditorModel::Init

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerGeomCacheEditorModel.cpp, строка 26 · function

```
void UE::MLDeformer::FMLDeformerGeomCacheEditorModel::Init(const InitSettings & Settings)
```

AST · строки 26–36

```
28 Вызывает FMLDeformerEditorModel::Init(Settings)
31 Если (GetGeomCacheModel()->GetTrainingInputAnims().IsEmpty())
33   Вызывает GetGeomCacheModel()->GetTrainingInputAnims().AddDefaulted()
34   Вызывает CreateSamplers()
```

<a id="sym-79238"></a>

## UE::MLDeformer::FMLDeformerGeomCacheEditorModel::CopyBaseSettingsFromModel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerGeomCacheEditorModel.cpp, строка 38 · function

```
void UE::MLDeformer::FMLDeformerGeomCacheEditorModel::CopyBaseSettingsFromModel(const FMLDeformerEditorModel * SourceEditorModel)
```

AST с фрагментами · строки 38–60

```
40 Объявляет — UMLDeformerGeomCacheModel* SourceGeomCacheModel = Cast<UMLDeformerGeomCacheModel>(SourceEditorModel->GetModel());
41 Если (SourceGeomCacheModel)
44   Объявляет — UMLDeformerGeomCacheModel* TargetModel = Cast<UMLDeformerGeomCacheModel>(GetModel());
45   Объявляет — TArray<FMLDeformerGeomCacheTrainingInputAnim>& TargetInputAnims = TargetModel->GetTrainingInputAnims();
46   Записывает в TargetInputAnims значение SourceGeomCacheModel->GetTrainingInputAnims()
49   Объявляет — UMLDeformerGeomCacheVizSettings* SourceVizSettings = Cast<UMLDeformerGeomCacheVizSettings>(SourceGeomCacheModel->GetVizSettings());
50   Если (SourceVizSettings)
52     Объявляет — UMLDeformerGeomCacheVizSettings* TargetVizSettings = Cast<UMLDeformerGeomCacheVizSettings>(TargetModel->GetVizSettings());
53     Вызывает check(TargetVizSettings)
54     Вызывает TargetVizSettings->SetTestGroundTruth(SourceVizSettings->GetTestGroundTruth())
59 Вызывает FMLDeformerEditorModel::CopyBaseSettingsFromModel(SourceEditorModel)
```

<a id="sym-79239"></a>

## UE::MLDeformer::FMLDeformerGeomCacheEditorModel::CreateSamplerObject

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerGeomCacheEditorModel.cpp, строка 62 · function

```
TSharedPtr<FMLDeformerSampler> UE::MLDeformer::FMLDeformerGeomCacheEditorModel::CreateSamplerObject() const
```

AST · строки 62–65

```
64 Возвращает MakeShared<FMLDeformerGeomCacheSampler>()
```

<a id="sym-79240"></a>

## UE::MLDeformer::FMLDeformerGeomCacheEditorModel::CreateEditorActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerGeomCacheEditorModel.cpp, строка 67 · function

```
FMLDeformerEditorActor * UE::MLDeformer::FMLDeformerGeomCacheEditorModel::CreateEditorActor(const FMLDeformerEditorActor::FConstructSettings & Settings) const
```

AST · строки 67–70

```
69 Возвращает new FMLDeformerGeomCacheActor(Settings)
```

<a id="sym-79241"></a>

## UE::MLDeformer::FMLDeformerGeomCacheEditorModel::GetGeomCacheVizSettings

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerGeomCacheEditorModel.cpp, строка 72 · function

```
UMLDeformerGeomCacheVizSettings * UE::MLDeformer::FMLDeformerGeomCacheEditorModel::GetGeomCacheVizSettings() const
```

AST · строки 72–75

```
74 Возвращает Cast<UMLDeformerGeomCacheVizSettings>(Model->GetVizSettings())
```

<a id="sym-79242"></a>

## UE::MLDeformer::FMLDeformerGeomCacheEditorModel::GetGeomCacheModel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerGeomCacheEditorModel.cpp, строка 77 · function

```
UMLDeformerGeomCacheModel * UE::MLDeformer::FMLDeformerGeomCacheEditorModel::GetGeomCacheModel() const
```

AST · строки 77–80

```
79 Возвращает Cast<UMLDeformerGeomCacheModel>(Model)
```

<a id="sym-79243"></a>

## UE::MLDeformer::FMLDeformerGeomCacheEditorModel::FindGeomCacheEditorActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerGeomCacheEditorModel.cpp, строка 82 · function

```
FMLDeformerGeomCacheActor * UE::MLDeformer::FMLDeformerGeomCacheEditorModel::FindGeomCacheEditorActor(int32 ID) const
```

AST · строки 82–85

```
84 Возвращает static_cast<FMLDeformerGeomCacheActor*>(FindEditorActor(ID))
```

<a id="sym-79244"></a>

## UE::MLDeformer::FMLDeformerGeomCacheEditorModel::GetActiveGeometryCache

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerGeomCacheEditorModel.cpp, строка 87 · function

```
UGeometryCache * UE::MLDeformer::FMLDeformerGeomCacheEditorModel::GetActiveGeometryCache() const
```

AST · строки 87–97

```
89 Объявляет — const int32 ActiveAnimIndex = GetActiveTrainingInputAnimIndex();
90 Если (ActiveAnimIndex == INDEX_NONE)
92   Возвращает nullptr
95 Объявляет — FMLDeformerGeomCacheTrainingInputAnim* ActiveAnim = static_cast<FMLDeformerGeomCacheTrainingInputAnim*>(GetTrainingInputAnim(ActiveAnimIndex));
96 Возвращает ActiveAnim ? ActiveAnim->GetGeometryCache() : nullptr
```

<a id="sym-79245"></a>

## UE::MLDeformer::FMLDeformerGeomCacheEditorModel::UpdateNumTrainingFrames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerGeomCacheEditorModel.cpp, строка 99 · function

```
void UE::MLDeformer::FMLDeformerGeomCacheEditorModel::UpdateNumTrainingFrames()
```

AST · строки 99–111

```
101 Записывает в NumTrainingFrames значение 0
103 Объявляет — const TArray<FMLDeformerGeomCacheTrainingInputAnim>& TrainingInputAnims = GetGeomCacheModel()->GetTrainingInputAnims();
104 Перебор — for (const FMLDeformerGeomCacheTrainingInputAnim& InputAnim : TrainingInputAnims)
106   Если (InputAnim.IsEnabled() && InputAnim.IsValid())
108     Обновляет NumTrainingFrames операцией += с InputAnim.GetNumFramesToSample()
```

<a id="sym-79246"></a>

## UE::MLDeformer::FMLDeformerGeomCacheEditorModel::UpdateIsReadyForTrainingState

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerGeomCacheEditorModel.cpp, строка 113 · function

```
void UE::MLDeformer::FMLDeformerGeomCacheEditorModel::UpdateIsReadyForTrainingState()
```

AST · строки 113–167

```
115 Записывает в bIsReadyForTraining значение false
118 Если (!IsEditorReadyForTrainingBasicChecks())
120   Завершает вызов без значения
124 Объявляет — UMLDeformerGeomCacheModel* GeomCacheModel = GetGeomCacheModel();
125 Объявляет — USkeletalMesh* SkeletalMesh = GeomCacheModel->GetSkeletalMesh();
126 Объявляет — const int32 NumAnims = GetNumTrainingInputAnims();
127 Цикл — for (int32 AnimIndex = 0; AnimIndex < NumAnims; ++AnimIndex)
129   Объявляет — FMLDeformerGeomCacheTrainingInputAnim* Anim = static_cast<FMLDeformerGeomCacheTrainingInputAnim*>(GetTrainingInputAnim(AnimIndex));
130   Если (Anim && Anim->IsEnabled())
132     Объявляет — UGeometryCache* GeomCache = Anim->GetGeometryCache();
133     Если (!GetGeomCacheErrorText(SkeletalMesh, GeomCache).IsEmpty())
135       Завершает вызов без значения
141 Цикл — for (int32 AnimIndex = 0; AnimIndex < NumAnims; ++AnimIndex)
143   Объявляет — FMLDeformerGeomCacheTrainingInputAnim* Anim = static_cast<FMLDeformerGeomCacheTrainingInputAnim*>(GetTrainingInputAnim(AnimIndex));
144   Если (!Anim->IsEnabled())
146     Переходит к следующей итерации — continue;
149   Объявляет — FMLDeformerGeomCacheSampler* GeomCacheSampler = static_cast<FMLDeformerGeomCacheSampler*>(GetSamplerForTrainingAnim(AnimIndex));
150   Если (GeomCacheSampler == nullptr)
152     Завершает вызов без значения
155   Если (!GeomCacheSampler->IsInitialized())
157     Вызывает GeomCacheSampler->Init(this, AnimIndex)
160   Если (GeomCacheSampler->GetMeshMappings().IsEmpty())
162     Завершает вызов без значения
166 Записывает в bIsReadyForTraining значение true
```

<a id="sym-79247"></a>

## UE::MLDeformer::FMLDeformerGeomCacheEditorModel::CreateTrainingGroundTruthActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerGeomCacheEditorModel.cpp, строка 169 · function

```
void UE::MLDeformer::FMLDeformerGeomCacheEditorModel::CreateTrainingGroundTruthActor(UWorld * World)
```

AST · строки 169–190

```
171 Объявляет — const int32 ActiveAnimIndex = GetActiveTrainingInputAnimIndex();
172 Объявляет — UGeometryCache* GeomCache = nullptr;
173 Если (ActiveAnimIndex != INDEX_NONE)
175   Объявляет — FMLDeformerGeomCacheTrainingInputAnim* Anim = static_cast<FMLDeformerGeomCacheTrainingInputAnim*>(GetTrainingInputAnim(ActiveAnimIndex));
176   Записывает в GeomCache значение Anim ? Anim->GetGeometryCache() : nullptr
179 Объявляет — const FLinearColor LabelColor = FMLDeformerEditorStyle::Get().GetColor("MLDeformer.TargetMesh.LabelColor");
180 Объявляет — const FLinearColor WireframeColor = FMLDeformerEditorStyle::Get().GetColor("MLDeformer.TargetMesh.WireframeColor");
181 Вызывает CreateGeomCacheActor( World, ActorID_Train_GroundTruth, "Train GroundTruth", GeomCache, LabelColor, WireframeColor, LOCTEXT("TrainGroundTruthActorLabelText", "Target Mesh"), true)
```

<a id="sym-79248"></a>

## UE::MLDeformer::FMLDeformerGeomCacheEditorModel::CreateTestGroundTruthActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerGeomCacheEditorModel.cpp, строка 192 · function

```
void UE::MLDeformer::FMLDeformerGeomCacheEditorModel::CreateTestGroundTruthActor(UWorld * World)
```

AST · строки 192–206

```
194 Объявляет — UGeometryCache* GeomCache = GetGeomCacheVizSettings()->GetTestGroundTruth();
195 Объявляет — const FLinearColor LabelColor = FMLDeformerEditorStyle::Get().GetColor("MLDeformer.GroundTruth.LabelColor");
196 Объявляет — const FLinearColor WireframeColor = FMLDeformerEditorStyle::Get().GetColor("MLDeformer.GroundTruth.WireframeColor");
197 Вызывает CreateGeomCacheActor( World, ActorID_Test_GroundTruth, "Test GroundTruth", GeomCache, LabelColor, WireframeColor, LOCTEXT("TestGroundTruthActorLabelText", "Ground Truth"), false)
```

<a id="sym-79249"></a>

## UE::MLDeformer::FMLDeformerGeomCacheEditorModel::CreateGeomCacheActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerGeomCacheEditorModel.cpp, строка 208 · function

```
void UE::MLDeformer::FMLDeformerGeomCacheEditorModel::CreateGeomCacheActor(UWorld * World,int32 ActorID,const FName & Name,UGeometryCache * GeomCache,FLinearColor LabelColor,FLinearColor WireframeColor,const FText & LabelText,bool bIsTrainingActor)
```

AST · строки 208–235

```
210 Объявляет — FActorSpawnParameters SpawnParams;
211 Записывает в SpawnParams.Name значение MakeUniqueObjectName(World, AActor::StaticClass(), Name)
212 Объявляет — AActor* Actor = World->SpawnActor<AActor>(SpawnParams);
213 Вызывает Actor->SetFlags(RF_Transient)
216 Объявляет — UGeometryCacheComponent* GeomCacheComponent = NewObject<UGeometryCacheComponent>(Actor);
217 Вызывает GeomCacheComponent->SetGeometryCache(GeomCache)
218 Вызывает GeomCacheComponent->RegisterComponent()
219 Вызывает GeomCacheComponent->SetOverrideWireframeColor(true)
220 Вызывает GeomCacheComponent->SetWireframeOverrideColor(WireframeColor)
221 Вызывает GeomCacheComponent->MarkRenderStateDirty()
222 Вызывает GeomCacheComponent->SetVisibility(false)
223 Вызывает Actor->SetRootComponent(GeomCacheComponent)
226 Объявляет — FMLDeformerEditorActor::FConstructSettings Settings;
227 Записывает в Settings.Actor значение Actor
228 Записывает в Settings.TypeID значение ActorID
229 Записывает в Settings.LabelColor значение LabelColor
230 Записывает в Settings.LabelText значение LabelText
231 Записывает в Settings.bIsTrainingActor значение bIsTrainingActor
232 Объявляет — FMLDeformerGeomCacheActor* EditorActor = static_cast<FMLDeformerGeomCacheActor*>(CreateEditorActor(Settings));
233 Вызывает EditorActor->SetGeometryCacheComponent(GeomCacheComponent)
234 Вызывает EditorActors.Add(EditorActor)
```

<a id="sym-79250"></a>

## UE::MLDeformer::FMLDeformerGeomCacheEditorModel::Train

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerGeomCacheEditorModel.cpp, строка 237 · function

```
ETrainingResult UE::MLDeformer::FMLDeformerGeomCacheEditorModel::Train()
```

AST · строки 237–241

```
239 Вызывает UE_LOGF(LogMLDeformer, Error, "Please implement your Train method.")
240 Возвращает ETrainingResult::Success
```

<a id="sym-79251"></a>

## UE::MLDeformer::FMLDeformerGeomCacheEditorModel::OnPropertyChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerGeomCacheEditorModel.cpp, строка 243 · function

```
void UE::MLDeformer::FMLDeformerGeomCacheEditorModel::OnPropertyChanged(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 243–300

```
245 Объявляет — const FProperty* Property = PropertyChangedEvent.Property;
246 Если (Property == nullptr)
248   Завершает вызов без значения
252 Вызывает FMLDeformerEditorModel::OnPropertyChanged(PropertyChangedEvent)
255 Если (PropertyChangedEvent.GetMemberPropertyName() == TEXT("TrainingInputAnims") && Property->GetFName() == FMLDeformerTrainingInputAnim::GetStartFramePropertyName())
257   Перебор — for (FMLDeformerGeomCacheTrainingInputAnim& InputAnim : GetGeomCacheModel()->GetTrainingInputAnims())
259     Если (InputAnim.GetStartFrame() > InputAnim.GetEndFrame())
261       Вызывает InputAnim.SetEndFrame(InputAnim.GetStartFrame())
264   Вызывает SetResamplingInputOutputsNeeded(true)
265   Вызывает TriggerInputAssetChanged(true)
267 Иначе
267   Если (PropertyChangedEvent.GetMemberPropertyName() == TEXT("TrainingInputAnims") && Property->GetFName() == FMLDeformerTrainingInputAnim::GetEndFramePropertyName())
269     Перебор — for (FMLDeformerGeomCacheTrainingInputAnim& InputAnim : GetGeomCacheModel()->GetTrainingInputAnims())
271       Если (InputAnim.GetEndFrame() < InputAnim.GetStartFrame())
273         Вызывает InputAnim.SetStartFrame(InputAnim.GetEndFrame())
276     Вызывает SetResamplingInputOutputsNeeded(true)
277     Вызывает TriggerInputAssetChanged(true)
279   Иначе
279     Если (Property->GetFName() == UMLDeformerGeomCacheModel::GetTrainingInputAnimsPropertyName() || PropertyChangedEvent.GetMemberPropertyName() == TEXT("TrainingInputAnims"))
281       Если (GetEditor() && GetEditor()->GetTimeSlider())
283         Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::ArrayRemove)
285           Объявляет — const int32 ArrayIndex = PropertyChangedEvent.GetArrayIndex(PropertyChangedEvent.GetMemberPropertyName().ToString());
286           Вызывает GetEditor()->GetTimeSlider()->OnDeletedTrainingInputAnim(ArrayIndex)
288         Иначе
288           Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::ArrayClear)
290             Записывает в ActiveTrainingInputAnimIndex значение INDEX_NONE
293       Вызывает SetResamplingInputOutputsNeeded(true)
294       Вызывает TriggerInputAssetChanged(true)
296     Иначе
296       Если (Property->GetFName() == UMLDeformerGeomCacheVizSettings::GetTestGroundTruthPropertyName())
298         Вызывает TriggerInputAssetChanged(true)
```

<a id="sym-79252"></a>

## UE::MLDeformer::FMLDeformerGeomCacheEditorModel::OnInputAssetsChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerGeomCacheEditorModel.cpp, строка 302 · function

```
void UE::MLDeformer::FMLDeformerGeomCacheEditorModel::OnInputAssetsChanged()
```

AST · строки 302–337

```
305 Вызывает FMLDeformerEditorModel::OnInputAssetsChanged()
307 Объявляет — UMLDeformerGeomCacheVizSettings* VizSettings = GetGeomCacheVizSettings();
308 Вызывает check(VizSettings)
309 Объявляет — const float TestAnimSpeed = VizSettings->GetAnimPlaySpeed();
310 Объявляет — UAnimSequence* TestAnimSequence = VizSettings->GetTestAnimSequence();
313 Объявляет — const FMLDeformerGeomCacheActor* TrainGroundTruthActor = FindGeomCacheEditorActor(ActorID_Train_GroundTruth);
314 Объявляет — UGeometryCacheComponent* GeometryCacheComponent = TrainGroundTruthActor ? TrainGroundTruthActor->GetGeometryCacheComponent() : nullptr;
315 Если (GeometryCacheComponent)
317   Вызывает GeometryCacheComponent->SetGeometryCache(GetActiveGeometryCache())
318   Вызывает GeometryCacheComponent->SetLooping(true)
319   Вызывает GeometryCacheComponent->SetManualTick(true)
320   Вызывает GeometryCacheComponent->SetPlaybackSpeed(TestAnimSpeed)
321   Вызывает GeometryCacheComponent->Play()
325 Объявляет — const FMLDeformerGeomCacheActor* TestGroundTruthActor = FindGeomCacheEditorActor(ActorID_Test_GroundTruth);
326 Записывает в GeometryCacheComponent значение TestGroundTruthActor ? TestGroundTruthActor->GetGeometryCacheComponent() : nullptr
327 Если (GeometryCacheComponent)
329   Вызывает GeometryCacheComponent->SetGeometryCache(VizSettings->GetTestGroundTruth())
330   Вызывает GeometryCacheComponent->SetLooping(true)
331   Вызывает GeometryCacheComponent->SetManualTick(true)
332   Вызывает GeometryCacheComponent->SetPlaybackSpeed(TestAnimSpeed)
333   Вызывает GeometryCacheComponent->Play()
336 Вызывает GetGeomCacheModel()->GetGeomCacheMeshMappings().Reset()
```

<a id="sym-79253"></a>

## UE::MLDeformer::FMLDeformerGeomCacheEditorModel::OnObjectModified

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerGeomCacheEditorModel.cpp, строка 339 · function

```
void UE::MLDeformer::FMLDeformerGeomCacheEditorModel::OnObjectModified(UObject * Object)
```

AST · строки 339–367

```
342 Вызывает FMLDeformerEditorModel::OnObjectModified(Object)
344 Объявляет — const int32 NumAnims = GetGeomCacheModel()->GetTrainingInputAnims().Num();
345 Цикл — for (int32 AnimIndex = 0; AnimIndex < NumAnims; ++AnimIndex)
347   Объявляет — const FMLDeformerGeomCacheTrainingInputAnim& Anim = GetGeomCacheModel()->GetTrainingInputAnims()[AnimIndex];
348   Если (Anim.GetAnimSequence() == Object)
350     Вызывает UE_LOGF(LogMLDeformer, Display, "Detected a modification in training anim sequence %ls, reinitializing inputs.", *Object->GetName())
351     Записывает в bNeedsAssetReinit значение true
354   Если (Anim.GetGeometryCache() == Object)
356     Вызывает UE_LOGF(LogMLDeformer, Display, "Detected a modification in training geometry cache %ls, reinitializing inputs.", *Object->GetName())
357     Записывает в bNeedsAssetReinit значение true
362 Если (GetGeomCacheModel()->GetGeomCacheVizSettings()->GetTestGroundTruth() == Object)
364   Вызывает UE_LOGF(LogMLDeformer, Display, "Detected a modification in test ground truth geometry cache %ls, reinitializing inputs.", *Object->GetName())
365   Записывает в bNeedsAssetReinit значение true
```

<a id="sym-79254"></a>

## UE::MLDeformer::FMLDeformerGeomCacheEditorModel::GetNumTrainingInputAnims

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerGeomCacheEditorModel.cpp, строка 369 · function

```
int32 UE::MLDeformer::FMLDeformerGeomCacheEditorModel::GetNumTrainingInputAnims() const
```

AST · строки 369–372

```
371 Возвращает GetGeomCacheModel()->GetTrainingInputAnims().Num()
```

<a id="sym-79255"></a>

## UE::MLDeformer::FMLDeformerGeomCacheEditorModel::GetTrainingInputAnim

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerGeomCacheEditorModel.cpp, строка 374 · function

```
FMLDeformerTrainingInputAnim * UE::MLDeformer::FMLDeformerGeomCacheEditorModel::GetTrainingInputAnim(int32 Index) const
```

AST · строки 374–382

```
376 Если (GetGeomCacheModel()->GetTrainingInputAnims().IsValidIndex(Index))
378   Возвращает &GetGeomCacheModel()->GetTrainingInputAnims()[Index]
381 Возвращает nullptr
```

<a id="sym-79256"></a>

## UE::MLDeformer::FMLDeformerGeomCacheModelDetails::UpdateMemberPointers

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerGeomCacheModelDetails.cpp, строка 15 · function

```
bool UE::MLDeformer::FMLDeformerGeomCacheModelDetails::UpdateMemberPointers(const TArray<TWeakObjectPtr<UObject>> & Objects)
```

AST · строки 15–27

```
17 Если (!FMLDeformerModelDetails::UpdateMemberPointers(Objects))
19   Возвращает false
22 Записывает в GeomCacheModel значение Cast<UMLDeformerGeomCacheModel>(Model)
23 Вызывает check(GeomCacheModel)
24 Записывает в GeomCacheEditorModel значение static_cast<FMLDeformerGeomCacheEditorModel*>(EditorModel)
26 Возвращает (GeomCacheModel != nullptr && GeomCacheEditorModel != nullptr)
```

<a id="sym-79257"></a>

## UE::MLDeformer::FMLDeformerGeomCacheModelDetails::AddTrainingInputAnims

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerGeomCacheModelDetails.cpp, строка 29 · function

```
void UE::MLDeformer::FMLDeformerGeomCacheModelDetails::AddTrainingInputAnims()
```

AST · строки 29–33

```
31 Вызывает InputOutputCategoryBuilder->AddProperty(UMLDeformerGeomCacheModel::GetTrainingInputAnimsPropertyName(), UMLDeformerGeomCacheModel::StaticClass()) .DisplayName( FText::Format(LOCTEXT("TrainingInputAnimsString", "Training Input Anims ({0} Frames)"), EditorModel->GetNumTrainingFrames()) )
```

<a id="sym-79258"></a>

## UE::MLDeformer::FMLDeformerGeomCacheSampler::Init

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerGeomCacheSampler.cpp, строка 27 · function

```
void UE::MLDeformer::FMLDeformerGeomCacheSampler::Init(FMLDeformerEditorModel * InModel,int32 InAnimIndex)
```

AST · строки 27–65

```
29 Вызывает FMLDeformerSampler::Init(InModel, InAnimIndex)
31 Если (!TargetMeshActor)
33   Завершает вызов без значения
37 Если (GeometryCacheComponent.Get() == nullptr)
39   Записывает в GeometryCacheComponent значение NewObject<UGeometryCacheComponent>(TargetMeshActor)
40   Вызывает GeometryCacheComponent->RegisterComponent()
41   Вызывает TargetMeshActor->SetRootComponent(GeometryCacheComponent)
44 Объявляет — UMLDeformerGeomCacheModel* GeomCacheModel = Cast<UMLDeformerGeomCacheModel>(InModel->GetModel());
45 Вызывает check(GeomCacheModel)
47 Объявляет — FMLDeformerGeomCacheTrainingInputAnim* GeomCacheAnim = static_cast<FMLDeformerGeomCacheTrainingInputAnim*>(EditorModel->GetTrainingInputAnim(InAnimIndex));
48 Объявляет — UGeometryCache* GeomCache = GeomCacheAnim->GetGeometryCache();
49 Вызывает GeometryCacheComponent->SetGeometryCache(GeomCache)
50 Вызывает GeometryCacheComponent->SetManualTick(true)
51 Вызывает GeometryCacheComponent->SetVisibility(false)
54 Вызывает FailedImportedMeshNames.Reset()
55 Вызывает MeshMappings.Reset()
56 Вызывает GenerateGeomCacheMeshMappings( Model->GetSkeletalMesh(), GeomCache, MeshMappings, FailedImportedMeshNames, VertexCountMisMatchNames)
63 Вызывает GeomCacheMeshDatas.Reset(MeshMappings.Num())
64 Вызывает GeomCacheMeshDatas.AddDefaulted(MeshMappings.Num())
```

<a id="sym-79259"></a>

## UE::MLDeformer::FMLDeformerGeomCacheSampler::Sample

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerGeomCacheSampler.cpp, строка 67 · function

```
void UE::MLDeformer::FMLDeformerGeomCacheSampler::Sample(int32 InAnimFrameIndex)
```

AST · строки 67–161

```
71 Вызывает FMLDeformerSampler::Sample(InAnimFrameIndex)
73 Объявляет — const USkeletalMesh* SkeletalMesh = SkeletalMeshComponent.Get() ? SkeletalMeshComponent->GetSkeletalMeshAsset() : nullptr;
74 Объявляет — UGeometryCache* GeometryCache = GeometryCacheComponent->GetGeometryCache();
75 Если (SkeletalMeshComponent && SkeletalMesh && GeometryCacheComponent && GeometryCache)
77   Объявляет — const FTransform& AlignmentTransform = Model->GetAlignmentTransform();
80   Объявляет — constexpr int32 LODIndex = 0;
81   Объявляет — const FMeshDescription* MeshDescription = SkeletalMesh->GetMeshDescription(LODIndex);
82   Объявляет — const FSkeletalMeshConstAttributes MeshAttributes(*MeshDescription);
83   Объявляет — const FSkeletalMeshAttributes::FSourceGeometryPartVertexOffsetAndCountConstRef GeoPartOffsetAndCounts = MeshAttributes.GetSourceGeometryPartVertexOffsetAndCounts();
85   Цикл — for (int32 MeshMappingIndex = 0; MeshMappingIndex < MeshMappings.Num(); ++MeshMappingIndex)
87     Объявляет — const FMLDeformerGeomCacheMeshMapping& MeshMapping = MeshMappings[MeshMappingIndex];
88     Объявляет — TArrayView<const int32> GeoPartInfo = GeoPartOffsetAndCounts.Get(MeshMapping.MeshIndex);
89     Объявляет — const int32 StartImportedVertex = GeoPartInfo[0];
90     Объявляет — const int32 NumVertices = GeoPartInfo[1];
92     Объявляет — UGeometryCacheTrack* Track = GeometryCache->Tracks[MeshMapping.TrackIndex];
95     Объявляет — FGeometryCacheMeshData& GeomCacheMeshData = GeomCacheMeshDatas[MeshMappingIndex];
96     Если (!Track->GetMeshDataAtSampleIndex(InAnimFrameIndex, GeomCacheMeshData))
98       Переходит к следующей итерации — continue;
102     Объявляет — const FSkeletalMeshLODRenderData& SkelMeshLODData = SkeletalMesh->GetResourceForRendering()->LODRenderData[LODIndex];
103     Объявляет — const FSkinWeightVertexBuffer& SkinWeightBuffer = *SkeletalMeshComponent->GetSkinWeightBuffer(LODIndex);
105     Вызывает ParallelFor(TEXT("GeomCacheSampler_Sample"), NumVertices, 250, [&](int32 VertexIndex) { const int32 SkinnedVertexIndex = StartImportedVertex + VertexIndex; const int32 GeomCacheVertexIndex = MeshMapping.SkelMeshToTrackVertexMap[VertexIndex]; if (GeomCacheVertexIndex != INDEX_NONE && GeomCacheMeshData.Positions.IsValidIndex(GeomCacheVertexIndex)) { const int32 RenderVertexIndex = MeshMapping.ImportedVertexToRenderVertexMap[VertexIndex]; if (RenderVertexIndex == INDEX_NONE) { return; } // Calculate the pre-skinning delta. FVector3f Delta = FVector3f::ZeroVector; if (VertexDeltaSpace == EVertexDeltaSpace::PreSkinning) { if (SkinningMode == EMLDeformerSkinningMode::Linear) { // Calculate the inverse skinning transform for this vertex. const FMatrix44f InvSkinningTransform = CalcInverseSkinningTransform(RenderVertexIndex, SkelMeshLODData, SkinWeightBuffer); // Calculate the pre-skinning data. const FSkeletalMeshLODRenderData& LODData = SkeletalMesh->GetResourceForRendering()->LODRenderData[0]; const FVector3f UnskinnedPosition = LODData.StaticVertexBuffers.PositionVertexBuffer.VertexPosition(RenderVertexIndex); const FVector3f GeomCacheVertexPos = (FVector3f)AlignmentTransform.TransformPosition((FVector)GeomCacheMeshData.Positions[GeomCacheVertexIndex]); const FVector3f PreSkinningTargetPos = InvSkinningTransform.TransformPosition(GeomCacheVertexPos); Delta = PreSkinningTargetPos - UnskinnedPosition; } else // Dual Quaternion Skinning. { const FVector3f SkinnedVertexPos = SkinnedVertexPositions[SkinnedVertexIndex]; const FVector3f GeomCacheVertexPos = (FVector3f)AlignmentTransform.TransformPosition((FVector)GeomCacheMeshData.Positions[GeomCacheVertexIndex]); const FVector3f WorldDelta = GeomCacheVertexPos - SkinnedVertexPos; const FSkeletalMeshLODRenderData& LODData = SkeletalMesh->GetResourceForRendering()->LODRenderData[0]; Delta = CalcDualQuaternionDelta(RenderVertexIndex, WorldDelta, LODData, SkinWeightBuffer); } } else if (VertexDeltaSpace == EVertexDeltaSpace::PostSkinning) { const FVector3f SkinnedVertexPos = SkinnedVertexPositions[SkinnedVertexIndex]; const FVector3f GeomCacheVertexPos = (FVector3f)AlignmentTransform.TransformPosition((FVector)GeomCacheMeshData.Positions[GeomCacheVertexIndex]); Delta = GeomCacheVertexPos - SkinnedVertexPos; } const int32 ArrayIndex = 3 * SkinnedVertexIndex; VertexDeltas[ArrayIndex + 0] = Delta.X; VertexDeltas[ArrayIndex + 1] = Delta.Y; VertexDeltas[ArrayIndex + 2] = Delta.Z; } })
157 Иначе
159   Вызывает VertexDeltas.Reset()
```

<a id="sym-79260"></a>

## UE::MLDeformer::FMLDeformerGeomCacheSampler::Sample::__anon4a21e4f40102

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerGeomCacheSampler.cpp, строка 106 · function

```
UE::MLDeformer::FMLDeformerGeomCacheSampler::Sample::__anon4a21e4f40102(int32 VertexIndex)
```

Лямбда AST · строки 106–154

```
105 Захват лямбды — [&]
107 Объявляет — const int32 SkinnedVertexIndex = StartImportedVertex + VertexIndex;
108 Объявляет — const int32 GeomCacheVertexIndex = MeshMapping.SkelMeshToTrackVertexMap[VertexIndex];
109 Если (GeomCacheVertexIndex != INDEX_NONE && GeomCacheMeshData.Positions.IsValidIndex(GeomCacheVertexIndex))
111   Объявляет — const int32 RenderVertexIndex = MeshMapping.ImportedVertexToRenderVertexMap[VertexIndex];
112   Если (RenderVertexIndex == INDEX_NONE)
114     Завершает вызов без значения
118   Объявляет — FVector3f Delta = FVector3f::ZeroVector;
119   Если (VertexDeltaSpace == EVertexDeltaSpace::PreSkinning)
121     Если (SkinningMode == EMLDeformerSkinningMode::Linear)
124       Объявляет — const FMatrix44f InvSkinningTransform = CalcInverseSkinningTransform(RenderVertexIndex, SkelMeshLODData, SkinWeightBuffer);
127       Объявляет — const FSkeletalMeshLODRenderData& LODData = SkeletalMesh->GetResourceForRendering()->LODRenderData[0];
128       Объявляет — const FVector3f UnskinnedPosition = LODData.StaticVertexBuffers.PositionVertexBuffer.VertexPosition(RenderVertexIndex);
129       Объявляет — const FVector3f GeomCacheVertexPos = (FVector3f)AlignmentTransform.TransformPosition((FVector)GeomCacheMeshData.Positions[GeomCacheVertexIndex]);
130       Объявляет — const FVector3f PreSkinningTargetPos = InvSkinningTransform.TransformPosition(GeomCacheVertexPos);
131       Записывает в Delta значение PreSkinningTargetPos - UnskinnedPosition
133     Иначе
135       Объявляет — const FVector3f SkinnedVertexPos = SkinnedVertexPositions[SkinnedVertexIndex];
136       Объявляет — const FVector3f GeomCacheVertexPos = (FVector3f)AlignmentTransform.TransformPosition((FVector)GeomCacheMeshData.Positions[GeomCacheVertexIndex]);
137       Объявляет — const FVector3f WorldDelta = GeomCacheVertexPos - SkinnedVertexPos;
138       Объявляет — const FSkeletalMeshLODRenderData& LODData = SkeletalMesh->GetResourceForRendering()->LODRenderData[0];
139       Записывает в Delta значение CalcDualQuaternionDelta(RenderVertexIndex, WorldDelta, LODData, SkinWeightBuffer)
142   Иначе
142     Если (VertexDeltaSpace == EVertexDeltaSpace::PostSkinning)
144       Объявляет — const FVector3f SkinnedVertexPos = SkinnedVertexPositions[SkinnedVertexIndex];
145       Объявляет — const FVector3f GeomCacheVertexPos = (FVector3f)AlignmentTransform.TransformPosition((FVector)GeomCacheMeshData.Positions[GeomCacheVertexIndex]);
146       Записывает в Delta значение GeomCacheVertexPos - SkinnedVertexPos
149   Объявляет — const int32 ArrayIndex = 3 * SkinnedVertexIndex;
150   Записывает в VertexDeltas[ArrayIndex + 0] значение Delta.X
151   Записывает в VertexDeltas[ArrayIndex + 1] значение Delta.Y
152   Записывает в VertexDeltas[ArrayIndex + 2] значение Delta.Z
```

<a id="sym-79261"></a>

## UE::MLDeformer::FMLDeformerGeomCacheSampler::GetTimeAtFrame

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerGeomCacheSampler.cpp, строка 163 · function

```
float UE::MLDeformer::FMLDeformerGeomCacheSampler::GetTimeAtFrame(int32 InAnimFrameIndex) const
```

AST · строки 163–187

```
166 Если (SkeletalMeshComponent)
168   Объявляет — UAnimSingleNodeInstance* SingleNodeInstance = Cast<UAnimSingleNodeInstance>(SkeletalMeshComponent->GetAnimInstance());
169   Если (SingleNodeInstance)
171     Объявляет — const UAnimSequenceBase* SequenceBase = Cast<UAnimSequenceBase>(SingleNodeInstance->CurrentAsset);
172     Если (SequenceBase)
174       Объявляет — const FFrameRate FrameRate = SequenceBase->GetSamplingFrameRate();
175       Объявляет — const float UncorrectedTime = SequenceBase->GetTimeAtFrame(InAnimFrameIndex);
176       Объявляет — const FFrameTime PlayOffsetCurrentTime(FrameRate.AsFrameTime(UncorrectedTime));
177       Возвращает FMLDeformerEditorModel::CorrectedFrameTime(InAnimFrameIndex, UncorrectedTime, FrameRate)
182 Если (GeometryCacheComponent.Get())
184   Возвращает GeometryCacheComponent->GetTimeAtFrame(InAnimFrameIndex)
186 Возвращает 0.0f
```

<a id="sym-79262"></a>

## UE::MLDeformer::FMLDeformerGeomCacheTrainingInputAnimCustomization::MakeInstance

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerGeomCacheTrainingInputAnimCustomize.cpp, строка 25 · function

```
TSharedRef<IPropertyTypeCustomization> UE::MLDeformer::FMLDeformerGeomCacheTrainingInputAnimCustomization::MakeInstance()
```

AST · строки 25–28

```
27 Возвращает MakeShareable(new FMLDeformerGeomCacheTrainingInputAnimCustomization())
```

<a id="sym-79263"></a>

## UE::MLDeformer::FMLDeformerGeomCacheTrainingInputAnimCustomization::CustomizeHeader

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerGeomCacheTrainingInputAnimCustomize.cpp, строка 30 · function

```
void UE::MLDeformer::FMLDeformerGeomCacheTrainingInputAnimCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 30–69

```
32 Объявляет — const int32 ArrayIndex = StructPropertyHandle->GetIndexInArray();
33 Вызывает check(ArrayIndex != INDEX_NONE)
35 Объявляет — UMLDeformerGeomCacheModel* Model = FindMLDeformerModel(StructPropertyHandle);
36 Вызывает check(Model)
37 Объявляет — int32 NumAnimFrames = 0;
38 Объявляет — FMLDeformerGeomCacheTrainingInputAnim& InputAnim = Model->GetTrainingInputAnims()[ArrayIndex];
39 Объявляет — const UGeometryCache* GeomCache = InputAnim.GetGeometryCache();
40 Если (GeomCache)
42   Записывает в NumAnimFrames значение GeomCache->GetEndFrame() - GeomCache->GetStartFrame() + 1
44 Объявляет — const int32 NumFramesToSample = InputAnim.GetNumFramesToSample();
46 Операция — HeaderRow .NameContent() .VAlign(EVerticalAlignment::VAlign_Center) .HAlign(EHorizontalAlignment::HAlign_Left) [ SNew(STextBlock) .Text(FText::Format(LOCTEXT("HeaderTextFmt", "Animation #{0}"), ArrayIndex)) .Font(StructCustomizationUtils.GetRegularFont()) .ColorAndOpacity(InputAnim.IsEnabled() ? FSlateColor::UseForeground() : FSlateColor::UseSubduedForeground()) ] .ValueContent() [ SNew(SHorizontalBox) // Required to work around a text alignment issue. Otherwise the text block will not center align. +SHorizontalBox::Slot() .VAlign(EVerticalAlignment::VAlign_Center) .HAlign(EHorizontalAlignment::HAlign_Left) [ SNew(STextBlock) .Text(FText::Format(LOCTEXT("HeaderTextValue", "Sample {0} / {1} Frames"), NumFramesToSample, NumAnimFrames)) .Font(StructCustomizationUtils.GetRegularFont()) .ColorAndOpacity(InputAnim.IsEnabled() ? FSlateColor::UseForeground() : FSlateColor::UseSubduedForeground()) ] ]
```

<a id="sym-79264"></a>

## UE::MLDeformer::FMLDeformerGeomCacheTrainingInputAnimCustomization::CustomizeChildren

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerGeomCacheTrainingInputAnimCustomize.cpp, строка 71 · function

```
void UE::MLDeformer::FMLDeformerGeomCacheTrainingInputAnimCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 71–301

```
74 Объявляет — uint32 NumChildren;
75 Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
76 Объявляет — TMap<FName, TSharedPtr<IPropertyHandle>> PropertyHandles;
77 Вызывает PropertyHandles.Reserve(NumChildren)
78 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
80   Объявляет — TSharedRef<IPropertyHandle> ChildHandle = StructPropertyHandle->GetChildHandle(ChildIndex).ToSharedRef();
81   Объявляет — const FName PropertyName = ChildHandle->GetProperty()->GetFName();
82   Вызывает PropertyHandles.Add(PropertyName, ChildHandle)
85 Объявляет — const int32 ArrayIndex = StructPropertyHandle->GetIndexInArray();
86 Вызывает check(ArrayIndex != INDEX_NONE)
88 Объявляет — TSharedPtr<IPropertyHandle> AnimSequenceHandle = PropertyHandles.FindChecked(FMLDeformerGeomCacheTrainingInputAnim::GetAnimSequencePropertyName());
89 Объявляет — TSharedPtr<IPropertyHandle> GeomCacheHandle = PropertyHandles.FindChecked(FMLDeformerGeomCacheTrainingInputAnim::GetGeomCachePropertyName());
90 Объявляет — TSharedPtr<IPropertyHandle> EnabledHandle = PropertyHandles.FindChecked(FMLDeformerGeomCacheTrainingInputAnim::GetEnabledPropertyName());
91 Объявляет — TSharedPtr<IPropertyHandle> UseCustomRangeHandle = PropertyHandles.FindChecked(FMLDeformerGeomCacheTrainingInputAnim::GetUseCustomRangePropertyName());
92 Объявляет — TSharedPtr<IPropertyHandle> StartFrameHandle = PropertyHandles.FindChecked(FMLDeformerGeomCacheTrainingInputAnim::GetStartFramePropertyName());
93 Объявляет — TSharedPtr<IPropertyHandle> EndFrameHandle = PropertyHandles.FindChecked(FMLDeformerGeomCacheTrainingInputAnim::GetEndFramePropertyName());
94 Объявляет — TSharedPtr<IPropertyHandle> VertexMapHandle = PropertyHandles.FindChecked(FMLDeformerGeomCacheTrainingInputAnim::GetVertexMaskPropertyName());
95 Вызывает check(AnimSequenceHandle.IsValid())
96 Вызывает check(GeomCacheHandle.IsValid())
97 Вызывает check(EnabledHandle.IsValid())
98 Вызывает check(UseCustomRangeHandle.IsValid())
99 Вызывает check(StartFrameHandle.IsValid())
100 Вызывает check(EndFrameHandle.IsValid())
101 Вызывает check(VertexMapHandle.IsValid())
103 Объявляет — UMLDeformerGeomCacheModel* Model = FindMLDeformerModel(StructPropertyHandle);
104 Вызывает check(Model)
105 Объявляет — FMLDeformerGeomCacheTrainingInputAnim& InputAnim = Model->GetTrainingInputAnims()[ArrayIndex];
106 Объявляет — UAnimSequence* AnimSequence = InputAnim.GetAnimSequence();
107 Объявляет — UGeometryCache* GeomCache = InputAnim.GetGeometryCache();
109 Объявляет — USkeleton* Skeleton = nullptr;
110 Объявляет — FMLDeformerEditorModel* EditorModel = nullptr;
111 Если (Model->GetSkeletalMesh())
113   Записывает в Skeleton значение Model->GetSkeletalMesh()->GetSkeleton()
117 Объявляет — FMLDeformerEditorModule& EditorModule = FModuleManager::LoadModuleChecked<FMLDeformerEditorModule>("MLDeformerFrameworkEditor");
118 Записывает в EditorModel значение EditorModule.GetModelRegistry().GetEditorModel(Model)
121 Объявляет — IDetailPropertyRow& AnimRow = ChildBuilder.AddProperty(AnimSequenceHandle.ToSharedRef());
122 Вызывает AnimRow.EditCondition(InputAnim.IsEnabled(), nullptr)
123 Операция — AnimRow.CustomWidget() .NameContent() [ AnimRow.GetPropertyHandle()->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SObjectPropertyEntryBox) .PropertyHandle(AnimRow.GetPropertyHandle()) .AllowedClass(UAnimSequence::StaticClass()) .ObjectPath(AnimSequence ? AnimSequence->GetPathName() : FString()) .ThumbnailPool(StructCustomizationUtils.GetThumbnailPool()) .OnShouldFilterAsset ( this, &FMLDeformerGeomCacheTrainingInputAnimCustomization::FilterAnimSequences, Skeleton ) ]
143 Вызывает ChildBuilder.AddProperty(GeomCacheHandle.ToSharedRef()) .EditCondition(InputAnim.IsEnabled(), nullptr)
146 Вызывает ChildBuilder.AddProperty(UseCustomRangeHandle.ToSharedRef()) .EditCondition(InputAnim.IsEnabled(), nullptr)
149 Вызывает ChildBuilder.AddProperty(StartFrameHandle.ToSharedRef()) .EditCondition(InputAnim.IsEnabled() && InputAnim.GetUseCustomRange(), nullptr)
152 Вызывает ChildBuilder.AddProperty(EndFrameHandle.ToSharedRef()) .EditCondition(InputAnim.IsEnabled() && InputAnim.GetUseCustomRange(), nullptr)
156 Если (EditorModel->GetSupportsPerTrainingInputAnimVertexMask())
158   Вызывает EditorModel->UpdateVertexAttributeNames()
159   Объявляет — IDetailPropertyRow& VertexMapRow = ChildBuilder.AddProperty(VertexMapHandle.ToSharedRef());
160   Вызывает VertexMapRow.EditCondition(InputAnim.IsEnabled(), nullptr)
161   Операция — VertexMapRow.CustomWidget() .NameContent() [ VertexMapRow.GetPropertyHandle()->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SComboBox<TSharedPtr<FName>>) .OptionsSource(&EditorModel->GetVertexAttributeNames()) .OnGenerateWidget_Lambda ( [&StructCustomizationUtils](const TSharedPtr<FName> Item) { return SNew(STextBlock) .Text(Item.IsValid() ? FText::FromName(*Item) : FText()) .Font(StructCustomizationUtils.GetRegularFont()); } ) .OnSelectionChanged_Lambda( [&InputAnim, EditorModel](TSharedPtr<FName> Item, ESelectInfo::Type) { const auto& VertexAttribNames = EditorModel->GetVertexAttributeNames(); EditorModel->SetResamplingInputOutputsNeeded(true); if (!VertexAttribNames.IsEmpty() && Item == VertexAttribNames[0]) { InputAnim.SetVertexMask(FName()); } else { InputAnim.SetVertexMask(Item.IsValid() ? *Item : FName("<unknown>")); } } ) .Content() [ SNew(STextBlock) .Text_Lambda( [&InputAnim]() { return !InputAnim.GetVertexMask().IsNone() ? FText::FromName(InputAnim.GetVertexMask()) : LOCTEXT("DisabledString", "Disabled"); } ) .ColorAndOpacity_Lambda( [&InputAnim, EditorModel]() { const FName SelectedMask = InputAnim.GetVertexMask(); const TSharedPtr<FName>* ItemFound = EditorModel->GetVertexAttributeNames().FindByPredicate( [&SelectedMask](const TSharedPtr<FName>& Item) { return (Item.IsValid() && *Item == SelectedMask); }); return ItemFound || SelectedMask.IsNone() ? FSlateColor::UseForeground() : FLinearColor::Red; } ) .Font(StructCustomizationUtils.GetRegularFont()) ] ]
221 Вызывает ChildBuilder.AddProperty(EnabledHandle.ToSharedRef())
224 Объявляет — const FText GeomCacheErrorText = GetGeomCacheAnimSequenceErrorText(GeomCache, AnimSequence);
225 Операция — ChildBuilder.AddCustomRow(FText::FromString("AnimSeqWarning")) .Visibility(!GeomCacheErrorText.IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed) .WholeRowContent() [ SNew(SBox) .Padding(FMargin(0.0f, 4.0f)) [ SNew(SWarningOrErrorBox) .MessageStyle(EMessageStyle::Warning) .Message(GeomCacheErrorText) ] ]
239 Объявляет — USkeletalMesh* SkelMesh = Model->GetSkeletalMesh();
240 Объявляет — const FText TargetMeshErrorText = GetGeomCacheErrorText(SkelMesh, GeomCache);
241 Операция — ChildBuilder.AddCustomRow(FText::FromString("TargetMeshError")) .Visibility(!TargetMeshErrorText.IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed) .WholeRowContent() [ SNew(SBox) .Padding(FMargin(0.0f, 4.0f)) [ SNew(SWarningOrErrorBox) .MessageStyle(EMessageStyle::Error) .Message(TargetMeshErrorText) ] ]
255 Если (EditorModel)
257   Объявляет — const FText ChangedErrorText = EditorModel->GetTargetAssetChangedErrorText();
258   Операция — ChildBuilder.AddCustomRow(FText::FromString("TargetMeshChangedError")) .Visibility(!ChangedErrorText.IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed) .WholeRowContent() [ SNew(SBox) .Padding(FMargin(0.0f, 4.0f)) [ SNew(SWarningOrErrorBox) .MessageStyle(EMessageStyle::Warning) .Message(ChangedErrorText) ] ]
273 Объявляет — const FText SkeletonError = EditorModel->GetIncompatibleSkeletonErrorText(Model->GetSkeletalMesh(), InputAnim.GetAnimSequence());
274 Операция — ChildBuilder.AddCustomRow(FText::FromString("AnimSkeletonMisMatchError")) .Visibility(!SkeletonError.IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed) .WholeRowContent() [ SNew(SBox) .Padding(FMargin(0.0f, 4.0f)) [ SNew(SWarningOrErrorBox) .MessageStyle(EMessageStyle::Warning) .Message(SkeletonError) ] ]
288 Объявляет — const FText MappingWarningText = GetGeomCacheMeshMappingErrorText(SkelMesh, GeomCache);
289 Операция — ChildBuilder.AddCustomRow(FText::FromString("MeshMappingWarning")) .Visibility(!MappingWarningText.IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed) .WholeRowContent() [ SNew(SBox) .Padding(FMargin(0.0f, 4.0f)) [ SNew(SWarningOrErrorBox) .MessageStyle(EMessageStyle::Warning) .Message(MappingWarningText) ] ]
```

<a id="sym-79265"></a>

## UE::MLDeformer::FMLDeformerGeomCacheTrainingInputAnimCustomization::CustomizeChildren::__anonebf4e8b40102

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerGeomCacheTrainingInputAnimCustomize.cpp, строка 173 · function

```
UE::MLDeformer::FMLDeformerGeomCacheTrainingInputAnimCustomization::CustomizeChildren::__anonebf4e8b40102(const TSharedPtr<FName> Item)
```

Лямбда AST · строки 173–177

```
172 Захват лямбды — [&StructCustomizationUtils]
174 Возвращает SNew(STextBlock) .Text(Item.IsValid() ? FText::FromName(*Item) : FText()) .Font(StructCustomizationUtils.GetRegularFont())
```

<a id="sym-79266"></a>

## UE::MLDeformer::FMLDeformerGeomCacheTrainingInputAnimCustomization::CustomizeChildren::__anonebf4e8b40202

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerGeomCacheTrainingInputAnimCustomize.cpp, строка 181 · function

```
UE::MLDeformer::FMLDeformerGeomCacheTrainingInputAnimCustomization::CustomizeChildren::__anonebf4e8b40202(TSharedPtr<FName> Item, ESelectInfo::Type)
```

Лямбда AST · строки 181–192

```
180 Захват лямбды — [&InputAnim, EditorModel]
182 Объявляет — const auto& VertexAttribNames = EditorModel->GetVertexAttributeNames();
183 Вызывает EditorModel->SetResamplingInputOutputsNeeded(true)
184 Если (!VertexAttribNames.IsEmpty() && Item == VertexAttribNames[0])
186   Вызывает InputAnim.SetVertexMask(FName())
188 Иначе
190   Вызывает InputAnim.SetVertexMask(Item.IsValid() ? *Item : FName("<unknown>"))
```

<a id="sym-79267"></a>

## UE::MLDeformer::FMLDeformerGeomCacheTrainingInputAnimCustomization::CustomizeChildren::__anonebf4e8b40302

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerGeomCacheTrainingInputAnimCustomize.cpp, строка 199 · function

```
UE::MLDeformer::FMLDeformerGeomCacheTrainingInputAnimCustomization::CustomizeChildren::__anonebf4e8b40302()
```

Лямбда AST · строки 199–201

```
198 Захват лямбды — [&InputAnim]
200 Возвращает !InputAnim.GetVertexMask().IsNone() ? FText::FromName(InputAnim.GetVertexMask()) : LOCTEXT("DisabledString", "Disabled")
```

<a id="sym-79268"></a>

## UE::MLDeformer::FMLDeformerGeomCacheTrainingInputAnimCustomization::CustomizeChildren::__anonebf4e8b40402

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerGeomCacheTrainingInputAnimCustomize.cpp, строка 205 · function

```
UE::MLDeformer::FMLDeformerGeomCacheTrainingInputAnimCustomization::CustomizeChildren::__anonebf4e8b40402()
```

Лямбда AST · строки 205–214

```
204 Захват лямбды — [&InputAnim, EditorModel]
206 Объявляет — const FName SelectedMask = InputAnim.GetVertexMask();
207 Объявляет — const TSharedPtr<FName>* ItemFound = EditorModel->GetVertexAttributeNames().FindByPredicate( [&SelectedMask](const TSharedPtr<FName>& Item) { return (Item.IsValid() && *Item == SelectedMask); });
213 Возвращает ItemFound || SelectedMask.IsNone() ? FSlateColor::UseForeground() : FLinearColor::Red
```

<a id="sym-79269"></a>

## UE::MLDeformer::FMLDeformerGeomCacheTrainingInputAnimCustomization::CustomizeChildren::__anonebf4e8b40402::__anonebf4e8b40502

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerGeomCacheTrainingInputAnimCustomize.cpp, строка 209 · function

```
UE::MLDeformer::FMLDeformerGeomCacheTrainingInputAnimCustomization::CustomizeChildren::__anonebf4e8b40402::__anonebf4e8b40502(const TSharedPtr<FName>& Item)
```

Лямбда AST · строки 209–211

```
208 Захват лямбды — [&SelectedMask]
210 Возвращает (Item.IsValid() && *Item == SelectedMask)
```

<a id="sym-79270"></a>

## UE::MLDeformer::FMLDeformerGeomCacheTrainingInputAnimCustomization::FilterAnimSequences

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerGeomCacheTrainingInputAnimCustomize.cpp, строка 303 · function

```
bool UE::MLDeformer::FMLDeformerGeomCacheTrainingInputAnimCustomization::FilterAnimSequences(const FAssetData & AssetData,USkeleton * Skeleton)
```

AST · строки 303–311

```
305 Если (Skeleton && Skeleton->IsCompatibleForEditor(AssetData))
307   Возвращает false
310 Возвращает true
```

<a id="sym-79271"></a>

## UE::MLDeformer::FMLDeformerGeomCacheTrainingInputAnimCustomization::FindMLDeformerModel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerGeomCacheTrainingInputAnimCustomize.cpp, строка 313 · function

```
UMLDeformerGeomCacheModel * UE::MLDeformer::FMLDeformerGeomCacheTrainingInputAnimCustomization::FindMLDeformerModel(TSharedRef<IPropertyHandle> StructPropertyHandle) const
```

AST · строки 313–320

```
315 Объявляет — TArray<UObject*> Objects;
316 Вызывает StructPropertyHandle->GetOuterObjects(Objects)
317 Объявляет — UObject* OwnerObject = !Objects.IsEmpty() ? Objects[0] : nullptr;
318 Объявляет — UMLDeformerGeomCacheModel* Model = Cast<UMLDeformerGeomCacheModel>(OwnerObject);
319 Возвращает Model
```

<a id="sym-79272"></a>

## UMLDeformerGeomCacheTrainingModel::Init

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerGeomCacheTrainingModel.cpp, строка 14 · function

```
void UMLDeformerGeomCacheTrainingModel::Init(UE::MLDeformer::FMLDeformerEditorModel * InEditorModel)
```

AST · строки 14–21

```
16 Вызывает Super::Init(InEditorModel)
20 Записывает в bFinishedSampling значение !FindNextAnimToSample(SampleAnimIndex)
```

<a id="sym-79273"></a>

## UMLDeformerGeomCacheTrainingModel::FindNextAnimToSample

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerGeomCacheTrainingModel.cpp, строка 23 · function

```
bool UMLDeformerGeomCacheTrainingModel::FindNextAnimToSample(int32 & OutNextAnimIndex) const
```

AST · строки 23–52

```
25 Объявляет — using namespace UE::MLDeformer;
27 Объявляет — int32 NumTries = 0;
28 Объявляет — int32 AnimIndex = SampleAnimIndex;
30 Объявляет — const int32 NumInputAnims = EditorModel->GetNumTrainingInputAnims();
31 Цикл с условием — while (NumTries < NumInputAnims) // Try all input animations at worst case.
33   Объявляет — const FMLDeformerTrainingInputAnim* InputAnim = EditorModel->GetTrainingInputAnim(AnimIndex);
34   Если (InputAnim && InputAnim->IsEnabled())
36     Если (NumTimesSampled[AnimIndex] < InputAnim->GetNumFramesToSample())
38       Записывает в OutNextAnimIndex значение AnimIndex
39       Возвращает true
44   Операция — AnimIndex++
45   Обновляет AnimIndex операцией %= с EditorModel->GetNumTrainingInputAnims()
47   Операция — NumTries++
50 Записывает в OutNextAnimIndex значение INDEX_NONE
51 Возвращает false
```

<a id="sym-79274"></a>

## UMLDeformerGeomCacheTrainingModel::SampleNextFrame

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerGeomCacheTrainingModel.cpp, строка 54 · function

```
bool UMLDeformerGeomCacheTrainingModel::SampleNextFrame()
```

AST · строки 54–101

```
56 Объявляет — using namespace UE::MLDeformer;
59 Если (bFinishedSampling)
61   Возвращает false
64 Объявляет — UMLDeformerGeomCacheModel* GeomCacheModel = Cast<UMLDeformerGeomCacheModel>(EditorModel->GetModel());
67 Объявляет — const FMLDeformerGeomCacheTrainingInputAnim& InputAnim = GeomCacheModel->GetTrainingInputAnims()[SampleAnimIndex];
68 Вызывает check(InputAnim.IsEnabled())
69 Вызывает check(InputAnim.GetAnimSequence())
70 Вызывает check(InputAnim.GetGeometryCache())
72 Объявляет — const int32 StartFrame = InputAnim.GetUseCustomRange() ? FMath::Min<int32>(InputAnim.GetStartFrame(), InputAnim.GetEndFrame()) : 0;
73 Объявляет — const int32 CurFrameToSample = StartFrame + NumTimesSampled[SampleAnimIndex];
74 Вызывает check(CurFrameToSample < StartFrame + InputAnim.GetNumFramesToSample())
75 Операция — NumTimesSampled[SampleAnimIndex]++
78 Объявляет — FMLDeformerSampler* Sampler = EditorModel->GetSamplerForTrainingAnim(SampleAnimIndex);
79 Вызывает Sampler->SetVertexDeltaSpace(EVertexDeltaSpace::PreSkinning)
80 Вызывает Sampler->Sample(CurFrameToSample)
81 Вызывает MaskIndexPerSample.Add(GetMaskIndexForAnimIndex(SampleAnimIndex))
82 Вызывает UE_LOGF(LogMLDeformer, Verbose, "Sampling frame %d of anim %d", CurFrameToSample, SampleAnimIndex)
85 Записывает в SampleDeltas значение Sampler->GetVertexDeltas()
86 Записывает в SampleBoneRotations значение Sampler->GetBoneRotations()
87 Записывает в SampleCurveValues значение Sampler->GetCurveValues()
91 Операция — SampleAnimIndex++
92 Обновляет SampleAnimIndex операцией %= с GeomCacheModel->GetTrainingInputAnims().Num()
93 Если (!FindNextAnimToSample(SampleAnimIndex))
95   Записывает в bFinishedSampling значение true
96   Возвращает false
100 Возвращает true
```

<a id="sym-79275"></a>

## __anon93e064ad0111::ConvertSecondsToTimeString

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerGeomCacheTrainingModel.cpp, строка 105 · function

```
FString __anon93e064ad0111::ConvertSecondsToTimeString(double TotalSeconds)
```

AST · строки 105–115

```
108 Объявляет — const int32 Hours = FMath::FloorToInt(TotalSeconds / 3600);
109 Обновляет TotalSeconds операцией -= с Hours * 3600
110 Объявляет — const int32 Minutes = FMath::FloorToInt(TotalSeconds / 60);
111 Объявляет — const int32 Seconds = FMath::FloorToInt(TotalSeconds - (Minutes * 60));
114 Возвращает FString::Printf(TEXT("%02d:%02d:%02d"), Hours, Minutes, Seconds)
```

<a id="sym-79276"></a>

## UMLDeformerGeomCacheTrainingModel::GenerateBasicInputsAndOutputBuffers

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerGeomCacheTrainingModel.cpp, строка 118 · function

```
bool UMLDeformerGeomCacheTrainingModel::GenerateBasicInputsAndOutputBuffers(const FString & InputsFilePath,const FString & OutputsFilePath)
```

AST с фрагментами · строки 118–210

```
121 Объявляет — const int32 NumFrames = NumSamples();
122 Объявляет — FScopedSlowTask Task(NumFrames + 1, LOCTEXT("SamplingTaskTitle", "Sampling frames"));
123 Вызывает Task.MakeDialog(true)
126 Объявляет — IFileManager& FileManager = IFileManager::Get();
127 Объявляет — const TUniquePtr<FArchive> InputsArchive = TUniquePtr<FArchive>(FileManager.CreateFileWriter(*InputsFilePath));
128 Объявляет — const TUniquePtr<FArchive> OutputArchive = TUniquePtr<FArchive>(FileManager.CreateFileWriter(*OutputsFilePath));
131 Операция — ON_SCOPE_EXIT { InputsArchive->Close()
134 Вызывает OutputArchive->Close()
```

<a id="sym-79277"></a>

## UE::MLDeformer::FMLDeformerGeomCacheVizSettingsDetails::UpdateMemberPointers

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerGeomCacheVizSettingsDetails.cpp, строка 22 · function

```
bool UE::MLDeformer::FMLDeformerGeomCacheVizSettingsDetails::UpdateMemberPointers(const TArray<TWeakObjectPtr<UObject>> & Objects)
```

AST · строки 22–32

```
24 Если (!FMLDeformerVizSettingsDetails::UpdateMemberPointers(Objects))
26   Возвращает false
29 Записывает в GeomCacheModel значение Cast<UMLDeformerGeomCacheModel>(Model)
30 Записывает в GeomCacheVizSettings значение Cast<UMLDeformerGeomCacheVizSettings>(VizSettings)
31 Возвращает (GeomCacheModel != nullptr && GeomCacheVizSettings != nullptr)
```

<a id="sym-79278"></a>

## UE::MLDeformer::FMLDeformerGeomCacheVizSettingsDetails::AddGroundTruth

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerGeomCacheVizSettingsDetails.cpp, строка 34 · function

```
void UE::MLDeformer::FMLDeformerGeomCacheVizSettingsDetails::AddGroundTruth()
```

AST · строки 34–66

```
36 Вызывает TestAssetsCategory->AddProperty(UMLDeformerGeomCacheVizSettings::GetTestGroundTruthPropertyName(), UMLDeformerGeomCacheVizSettings::StaticClass())
39 Объявляет — const FText AnimErrorText = GetGeomCacheAnimSequenceErrorText(GeomCacheVizSettings->GetTestGroundTruth(), VizSettings->GetTestAnimSequence());
40 Объявляет — FDetailWidgetRow& GroundTruthAnimErrorRow = TestAssetsCategory->AddCustomRow(FText::FromString("GroundTruthAnimMismatchError")) .Visibility(!AnimErrorText.IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed) .WholeRowContent() [ SNew(SBox) .Padding(FMargin(0.0f, 4.0f)) [ SNew(SWarningOrErrorBox) .MessageStyle(EMessageStyle::Warning) .Message(AnimErrorText) ] ];
53 Объявляет — const FText GeomErrorText = GetGeomCacheErrorText(Model->GetSkeletalMesh(), GeomCacheVizSettings->GetTestGroundTruth());
54 Объявляет — FDetailWidgetRow& GroundTruthGeomErrorRow = TestAssetsCategory->AddCustomRow(FText::FromString("GroundTruthGeomMismatchError")) .Visibility(!GeomErrorText.IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed) .WholeRowContent() [ SNew(SBox) .Padding(FMargin(0.0f, 4.0f)) [ SNew(SWarningOrErrorBox) .MessageStyle(EMessageStyle::Warning) .Message(GeomErrorText) ] ];
```

<a id="sym-79279"></a>

## UE::MLDeformer::FMLDeformerModelDetails::UpdateMemberPointers

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerModelDetails.cpp, строка 37 · function

```
bool UE::MLDeformer::FMLDeformerModelDetails::UpdateMemberPointers(const TArray<TWeakObjectPtr<UObject>> & Objects)
```

AST · строки 37–54

```
39 Записывает в Model значение nullptr
40 Записывает в EditorModel значение nullptr
41 Если (Objects.Num() == 1 && Objects[0] != nullptr)
43   Записывает в Model значение Cast<UMLDeformerModel>(Objects[0].Get())
46   Объявляет — FMLDeformerEditorModule& EditorModule = FModuleManager::LoadModuleChecked<FMLDeformerEditorModule>("MLDeformerFrameworkEditor");
47   Если (Model)
49     Записывает в EditorModel значение EditorModule.GetModelRegistry().GetEditorModel(Model)
53 Возвращает (Model != nullptr && EditorModel != nullptr)
```

<a id="sym-79280"></a>

## UE::MLDeformer::FMLDeformerModelDetails::CreateCategories

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerModelDetails.cpp, строка 56 · function

```
void UE::MLDeformer::FMLDeformerModelDetails::CreateCategories()
```

AST · строки 56–63

```
58 Записывает в BaseMeshCategoryBuilder значение &DetailLayoutBuilder->EditCategory("Base Mesh", FText::GetEmpty(), ECategoryPriority::Important)
59 Записывает в InputOutputCategoryBuilder значение &DetailLayoutBuilder->EditCategory("Inputs", FText::GetEmpty(), ECategoryPriority::Important)
60 Записывает в TrainingSettingsCategoryBuilder значение &DetailLayoutBuilder->EditCategory("Training Settings", FText::GetEmpty(), ECategoryPriority::Important)
61 Записывает в LODSettingsCategoryBuilder значение &DetailLayoutBuilder->EditCategory("LOD Generation Settings", FText::GetEmpty(), ECategoryPriority::Uncommon)
62 Вызывает LODSettingsCategoryBuilder->SetCategoryVisibility(Model->DoesSupportLOD())
```

<a id="sym-79281"></a>

## UE::MLDeformer::FMLDeformerModelDetails::CustomizeDetails

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerModelDetails.cpp, строка 65 · function

```
void UE::MLDeformer::FMLDeformerModelDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 65–204

```
67 Записывает в DetailLayoutBuilder значение &DetailBuilder
70 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
71 Вызывает DetailBuilder.GetObjectsBeingCustomized(Objects)
72 Если (!UpdateMemberPointers(Objects))
74   Завершает вызов без значения
77 Вызывает CreateCategories()
80 Вызывает BaseMeshCategoryBuilder->AddProperty(UMLDeformerModel::GetSkeletalMeshPropertyName(), UMLDeformerModel::StaticClass())
82 Вызывает AddBaseMeshErrors()
85 Объявляет — const FText ChangedErrorText = EditorModel->GetBaseAssetChangedErrorText();
86 Объявляет — FDetailWidgetRow& ChangedErrorRow = BaseMeshCategoryBuilder->AddCustomRow(FText::FromString("BaseMeshChangedError")) .Visibility(!ChangedErrorText.IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed) .WholeRowContent() [ SNew(SBox) .Padding(FMargin(0.0f, 4.0f)) [ SNew(SWarningOrErrorBox) .MessageStyle(EMessageStyle::Warning) .Message(ChangedErrorText) ] ];
101 Объявляет — const FText NeedsReimportErrorText = EditorModel->GetSkeletalMeshNeedsReimportErrorText();
102 Объявляет — FDetailWidgetRow& NeedsReimportErrorRow = BaseMeshCategoryBuilder->AddCustomRow(FText::FromString("BaseMeshNeedsReimportError")) .Visibility(!NeedsReimportErrorText.IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed) .WholeRowContent() [ SNew(SBox) .Padding(FMargin(0.0f, 4.0f)) [ SNew(SWarningOrErrorBox) .MessageStyle(EMessageStyle::Error) .Message(NeedsReimportErrorText) ] ];
115 Объявляет — const FText VertexMapMisMatchErrorText = EditorModel->GetVertexMapChangedErrorText();
116 Объявляет — FDetailWidgetRow& VertexMapErrorRow = BaseMeshCategoryBuilder->AddCustomRow(FText::FromString("VertexMapError")) .Visibility(!VertexMapMisMatchErrorText.IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed) .WholeRowContent() [ SNew(SBox) .Padding(FMargin(0.0f, 4.0f)) [ SNew(SWarningOrErrorBox) .MessageStyle(EMessageStyle::Error) .Message(VertexMapMisMatchErrorText) ] ];
129 Вызывает AddTrainingInputAnims()
130 Вызывает AddTrainingInputFlags()
131 Вызывает AddTrainingInputErrors()
133 Вызывает InputOutputCategoryBuilder->AddProperty(UMLDeformerModel::GetAlignmentTransformPropertyName(), UMLDeformerModel::StaticClass())
135 Объявляет — FDetailWidgetRow& ErrorRow = InputOutputCategoryBuilder->AddCustomRow(FText::FromString("InputsError")) .Visibility(TAttribute<EVisibility>::CreateLambda( [this]() { return !EditorModel->GetInputsErrorText().IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed; })) .WholeRowContent() [ SNew(SBox) .Padding(FMargin(0.0f, 4.0f)) [ SNew(SWarningOrErrorBox) .MessageStyle(EMessageStyle::Error) .Message_Lambda([this] { return EditorModel->GetInputsErrorText(); }) ] ];
153 Объявляет — TSharedPtr<SMLDeformerInputWidget> InputWidget = EditorModel->CreateInputWidget();
154 Вызывает EditorModel->SetInputWidget(InputWidget)
155 Объявляет — IDetailGroup& NetworkInputsGroup = InputOutputCategoryBuilder->AddGroup("NetworkInputs", LOCTEXT("NetworkInputs", "Network Inputs"), false, false);
156 Записывает в NetworkInputsGroup.AddWidgetRow().WholeRowContent().Widget значение InputWidget.ToSharedRef()
158 Вызывает AddBoneInputErrors()
159 Вызывает AddCurveInputErrors()
163 Объявляет — FDetailWidgetRow& NeuralNetErrorRow = TrainingSettingsCategoryBuilder->AddCustomRow(FText::FromString("NeuralNetError")) .Visibility(!EditorModel->IsTrained() ? EVisibility::Visible : EVisibility::Collapsed) .WholeRowContent() [ SNew(SBox) .Padding(FMargin(0.0f, 4.0f)) [ SNew(SWarningOrErrorBox) .MessageStyle(EMessageStyle::Warning) .Message(LOCTEXT("NeedsTraining", "Model still needs to be trained.")) ] ];
177 Если (Model->GetSkeletalMesh() && EditorModel->IsTrained())
179   Объявляет — FDetailWidgetRow& NeuralNetIncompatibleErrorRow = TrainingSettingsCategoryBuilder->AddCustomRow(FText::FromString("NeuralNetIncompatibleError")) .Visibility(!Model->GetInputInfo()->IsCompatible(Model->GetSkeletalMesh()) ? EVisibility::Visible : EVisibility::Collapsed) .WholeRowContent() [ SNew(SBox) .Padding(FMargin(0.0f, 4.0f)) [ SNew(SWarningOrErrorBox) .MessageStyle(EMessageStyle::Error) .Message(LOCTEXT("TrainingIncompatibleWithSkelMesh", "Trained neural network is incompatible with selected SkeletalMesh.")) ] ];
194 Вызывает TrainingSettingsCategoryBuilder->AddProperty(UMLDeformerModel::GetTrainingDevicePropertyName(), UMLDeformerModel::StaticClass()) .Visibility(TAttribute<EVisibility>::CreateLambda( [this]() { return Model->GetTrainingDeviceList().IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible; }))
200 Вызывает TrainingSettingsCategoryBuilder->AddProperty(UMLDeformerModel::GetMaxTrainingFramesPropertyName(), UMLDeformerModel::StaticClass())
201 Вызывает AddTrainingSettingsErrors()
203 Вызывает LODSettingsCategoryBuilder->AddProperty(UMLDeformerModel::GetMaxNumLODsPropertyName(), UMLDeformerModel::StaticClass())
```

<a id="sym-79282"></a>

## UE::MLDeformer::FMLDeformerModelDetails::CustomizeDetails::__anonb3c6d07b0102

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerModelDetails.cpp, строка 138 · function

```
UE::MLDeformer::FMLDeformerModelDetails::CustomizeDetails::__anonb3c6d07b0102()
```

Лямбда AST · строки 138–140

```
137 Захват лямбды — [this]
139 Возвращает !EditorModel->GetInputsErrorText().IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-79283"></a>

## UE::MLDeformer::FMLDeformerModelDetails::CustomizeDetails::__anonb3c6d07b0202

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerModelDetails.cpp, строка 148 · function

```
UE::MLDeformer::FMLDeformerModelDetails::CustomizeDetails::__anonb3c6d07b0202
```

Лямбда AST · строки 148–148

```
148 Захват лямбды — [this]
148 Возвращает EditorModel->GetInputsErrorText()
```

<a id="sym-79284"></a>

## UE::MLDeformer::FMLDeformerModelDetails::CustomizeDetails::__anonb3c6d07b0302

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerModelDetails.cpp, строка 197 · function

```
UE::MLDeformer::FMLDeformerModelDetails::CustomizeDetails::__anonb3c6d07b0302()
```

Лямбда AST · строки 197–199

```
196 Захват лямбды — [this]
198 Возвращает Model->GetTrainingDeviceList().IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-79285"></a>

## UE::MLDeformer::FMLDeformerModelDetails::FilterAnimSequences

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerModelDetails.cpp, строка 206 · function

```
bool UE::MLDeformer::FMLDeformerModelDetails::FilterAnimSequences(const FAssetData & AssetData,USkeleton * Skeleton)
```

AST · строки 206–214

```
208 Если (Skeleton && Skeleton->IsCompatibleForEditor(AssetData))
210   Возвращает false
213 Возвращает true
```

<a id="sym-79286"></a>

## UE::MLDeformer::FMLDeformerModelDetails::AddTrainingInputAnims

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerModelDetails.cpp, строка 216 · function

```
void UE::MLDeformer::FMLDeformerModelDetails::AddTrainingInputAnims()
```

Передаёт управление UE_LOGF с аргументами LogMLDeformer, Warning, "Please implement the AddTrainingInputAnims method in your model details class.". Сам вызов записан как отдельная инструкция.

AST · строки 216–219

```
218 Вызывает UE_LOGF(LogMLDeformer, Warning, "Please implement the AddTrainingInputAnims method in your model details class.")
```

<a id="sym-79287"></a>

## UE::MLDeformer::FMLDeformerEditorModelRegistry::~FMLDeformerEditorModelRegistry

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerModelRegistry.cpp, строка 9 · function

```
UE::MLDeformer::FMLDeformerEditorModelRegistry::~FMLDeformerEditorModelRegistry()
```

AST · строки 9–13

```
11 Вызывает Map.Empty()
12 Вызывает InstanceMap.Empty()
```

<a id="sym-79288"></a>

## UE::MLDeformer::FMLDeformerEditorModelRegistry::RegisterEditorModel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerModelRegistry.cpp, строка 15 · function

```
void UE::MLDeformer::FMLDeformerEditorModelRegistry::RegisterEditorModel(UClass * ModelType,FOnGetEditorModelInstance Delegate,int32 ModelPriority)
```

AST · строки 15–20

```
17 Вызывает Map.FindOrAdd(ModelType, Delegate)
18 Вызывает ModelPriorities.FindOrAdd(ModelType, ModelPriority)
19 Вызывает UpdateHighestPriorityModel()
```

<a id="sym-79289"></a>

## UE::MLDeformer::FMLDeformerEditorModelRegistry::UnregisterEditorModel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerModelRegistry.cpp, строка 22 · function

```
void UE::MLDeformer::FMLDeformerEditorModelRegistry::UnregisterEditorModel(const UClass * ModelType)
```

AST · строки 22–34

```
24 Если (Map.Contains(ModelType))
26   Вызывает Map.Remove(ModelType)
29 Если (ModelPriorities.Contains(ModelType))
31   Вызывает ModelPriorities.Remove(ModelType)
32   Вызывает UpdateHighestPriorityModel()
```

<a id="sym-79290"></a>

## UE::MLDeformer::FMLDeformerEditorModelRegistry::UpdateHighestPriorityModel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerModelRegistry.cpp, строка 36 · function

```
void UE::MLDeformer::FMLDeformerEditorModelRegistry::UpdateHighestPriorityModel()
```

AST · строки 36–47

```
38 Объявляет — int32 HighestPriority = MIN_int32;
39 Перебор — for (auto& Item : ModelPriorities)
41   Если (Item.Value >= HighestPriority)
43     Записывает в HighestPriority значение Item.Value
44     Записывает в HighestPriorityModelType значение Item.Key
```

<a id="sym-79291"></a>

## UE::MLDeformer::FMLDeformerEditorModelRegistry::GetPriorityForModel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerModelRegistry.cpp, строка 49 · function

```
int32 UE::MLDeformer::FMLDeformerEditorModelRegistry::GetPriorityForModel(UClass * ModelType) const
```

AST · строки 49–58

```
51 Объявляет — const int32* Priority = ModelPriorities.Find(ModelType);
52 Если (Priority)
54   Возвращает *Priority
57 Возвращает MIN_int32
```

<a id="sym-79292"></a>

## UE::MLDeformer::FMLDeformerEditorModelRegistry::GetHighestPriorityModelIndex

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerModelRegistry.cpp, строка 60 · function

```
int32 UE::MLDeformer::FMLDeformerEditorModelRegistry::GetHighestPriorityModelIndex() const
```

AST · строки 60–75

```
62 Если (HighestPriorityModelType)
64   Объявляет — int32 Index = 0;
65   Перебор — for (auto& Item : Map)
67     Если (Item.Key == HighestPriorityModelType)
69       Возвращает Index
71     Операция — Index++
74 Возвращает -1
```

<a id="sym-79293"></a>

## UE::MLDeformer::FMLDeformerEditorModelRegistry::GetNumRegisteredModels

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerModelRegistry.cpp, строка 77 · function

```
int32 UE::MLDeformer::FMLDeformerEditorModelRegistry::GetNumRegisteredModels() const
```

Возвращает результат Map.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает Map.Num()
```

<a id="sym-79294"></a>

## UE::MLDeformer::FMLDeformerEditorModelRegistry::GetNumInstancedModels

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerModelRegistry.cpp, строка 82 · function

```
int32 UE::MLDeformer::FMLDeformerEditorModelRegistry::GetNumInstancedModels() const
```

Возвращает результат InstanceMap.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает InstanceMap.Num()
```

<a id="sym-79295"></a>

## UE::MLDeformer::FMLDeformerEditorModelRegistry::GetHighestPriorityModel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerModelRegistry.cpp, строка 87 · function

```
UClass * UE::MLDeformer::FMLDeformerEditorModelRegistry::GetHighestPriorityModel() const
```

AST · строки 87–90

```
89 Возвращает HighestPriorityModelType
```

<a id="sym-79296"></a>

## UE::MLDeformer::FMLDeformerEditorModelRegistry::GetRegisteredModels

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerModelRegistry.cpp, строка 92 · function

```
const TMap<UClass *,FOnGetEditorModelInstance> & UE::MLDeformer::FMLDeformerEditorModelRegistry::GetRegisteredModels() const
```

Границы Ctags · строки 92–95

```
94 Возвращает Map
```

<a id="sym-79297"></a>

## UE::MLDeformer::FMLDeformerEditorModelRegistry::GetModelInstances

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerModelRegistry.cpp, строка 97 · function

```
const TMap<UMLDeformerModel *,FMLDeformerEditorModel * > & UE::MLDeformer::FMLDeformerEditorModelRegistry::GetModelInstances() const
```

Границы Ctags · строки 97–100

```
99 Возвращает InstanceMap
```

<a id="sym-79298"></a>

## UE::MLDeformer::FMLDeformerEditorModelRegistry::CreateEditorModel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerModelRegistry.cpp, строка 102 · function

```
FMLDeformerEditorModel * UE::MLDeformer::FMLDeformerEditorModelRegistry::CreateEditorModel(UMLDeformerModel * Model)
```

AST · строки 102–113

```
104 Объявляет — FMLDeformerEditorModel* EditorModel = nullptr;
105 Объявляет — FOnGetEditorModelInstance* Delegate = Map.Find(Model->GetClass());
106 Если (Delegate)
108   Записывает в EditorModel значение Delegate->Execute()
109   Вызывает InstanceMap.FindOrAdd(Model, EditorModel)
112 Возвращает EditorModel
```

<a id="sym-79299"></a>

## UE::MLDeformer::FMLDeformerEditorModelRegistry::GetEditorModel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerModelRegistry.cpp, строка 115 · function

```
FMLDeformerEditorModel * UE::MLDeformer::FMLDeformerEditorModelRegistry::GetEditorModel(UMLDeformerModel * Model)
```

AST · строки 115–124

```
117 Объявляет — FMLDeformerEditorModel** EditorModel = InstanceMap.Find(Model);
118 Если (EditorModel)
120   Возвращает *EditorModel
123 Возвращает nullptr
```

<a id="sym-79300"></a>

## UE::MLDeformer::FMLDeformerEditorModelRegistry::RemoveEditorModelInstance

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerModelRegistry.cpp, строка 126 · function

```
void UE::MLDeformer::FMLDeformerEditorModelRegistry::RemoveEditorModelInstance(FMLDeformerEditorModel * EditorModel)
```

AST · строки 126–129

```
128 Вызывает InstanceMap.Remove(EditorModel->GetModel())
```

<a id="sym-79301"></a>

## UE::MLDeformer::FMLDeformerMorphModelDetails::UpdateMemberPointers

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerMorphModelDetails.cpp, строка 24 · function

```
bool UE::MLDeformer::FMLDeformerMorphModelDetails::UpdateMemberPointers(const TArray<TWeakObjectPtr<UObject>> & Objects)
```

AST · строки 24–36

```
26 Если (!FMLDeformerGeomCacheModelDetails::UpdateMemberPointers(Objects))
28   Возвращает false
31 Записывает в MorphModel значение Cast<UMLDeformerMorphModel>(Model)
32 Вызывает check(MorphModel)
33 Записывает в MorphModelEditorModel значение static_cast<FMLDeformerMorphModelEditorModel*>(EditorModel)
35 Возвращает (MorphModel != nullptr && MorphModelEditorModel != nullptr)
```

<a id="sym-79302"></a>

## UE::MLDeformer::FMLDeformerMorphModelDetails::CreateCategories

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerMorphModelDetails.cpp, строка 38 · function

```
void UE::MLDeformer::FMLDeformerMorphModelDetails::CreateCategories()
```

AST · строки 38–42

```
40 Вызывает FMLDeformerGeomCacheModelDetails::CreateCategories()
41 Записывает в MorphTargetCategoryBuilder значение &DetailLayoutBuilder->EditCategory("Morph Targets", FText::GetEmpty(), ECategoryPriority::Default)
```

<a id="sym-79303"></a>

## UE::MLDeformer::FMLDeformerMorphModelDetails::ShouldShowShadingError

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerMorphModelDetails.cpp, строка 44 · function

```
bool UE::MLDeformer::FMLDeformerMorphModelDetails::ShouldShowShadingError() const
```

AST · строки 44–132

```
46 Если (!Model || !EditorModel)
48   Возвращает false
51 Если (Model->GetVizSettings()->GetDeformerGraph())
53   Возвращает false
56 Объявляет — const FMLDeformerEditorActor* MLActor = EditorModel->FindEditorActor(ActorID_Test_MLDeformed);
57 Если (!MLActor)
59   Возвращает false
62 Объявляет — const UDebugSkelMeshComponent* SkelMeshComponent = MLActor->GetSkeletalMeshComponent();
63 Если (!SkelMeshComponent)
65   Возвращает false
69 Объявляет — const int32 LOD = 0;
70 Если (SkelMeshComponent->IsSkinCacheAllowed(LOD))
72   Возвращает false
76 Объявляет — TArray<int32> MaterialIndices;
77 Объявляет — const int32 NumTrainingAnims = GeomCacheEditorModel->GetNumTrainingInputAnims();
78 Цикл — for (int32 AnimIndex = 0; AnimIndex < NumTrainingAnims; ++AnimIndex)
80   Объявляет — const FMLDeformerGeomCacheTrainingInputAnim* Anim = static_cast<FMLDeformerGeomCacheTrainingInputAnim*>(GeomCacheEditorModel->GetTrainingInputAnim(AnimIndex));
81   Если (!Anim || !Anim->IsEnabled())
83     Переходит к следующей итерации — continue;
87   Объявляет — FMLDeformerGeomCacheSampler* Sampler = static_cast<FMLDeformerGeomCacheSampler*>(GeomCacheEditorModel->GetSamplerForTrainingAnim(AnimIndex));
88   Если (!Sampler->IsInitialized())
90     Вызывает Sampler->Init(GeomCacheEditorModel, AnimIndex)
93   Если (Sampler->IsInitialized())
95     Перебор — for (const FMLDeformerGeomCacheMeshMapping& MeshMapping : Sampler->GetMeshMappings())
97       Перебор — for (const int32 MaterialIndex : MeshMapping.MaterialIndices)
99         Вызывает MaterialIndices.AddUnique(MaterialIndex)
106 Объявляет — const USkeletalMesh* SkelMesh = SkelMeshComponent->GetSkeletalMeshAsset();
107 Если (SkelMesh)
109   Объявляет — const TArray<FSkeletalMaterial>& Materials = SkelMesh->GetMaterials();
110   Объявляет — bool bHasMaterialErrors = false;
111   Перебор — for (const int32 MaterialIndex : MaterialIndices)
113     Если (Materials.IsValidIndex(MaterialIndex))
115       Объявляет — const TObjectPtr<UMaterialInterface> MaterialInterface = Materials[MaterialIndex].MaterialInterface;
116       Если (MaterialInterface && !MaterialInterface->GetUsageByFlag(MATUSAGE_MorphTargets))
118         Вызывает UE_LOGF(LogMLDeformer, Warning, "Material '%ls' (Index=%d) has the 'Used with Morph Targets' property disabled, while no deformer graph or skin cache is used. This can cause issues with ML Deformer.", *Materials[MaterialIndex].MaterialSlotName.ToString(), MaterialIndex)
120         Записывает в bHasMaterialErrors значение true
125   Если (bHasMaterialErrors)
127     Возвращает true
131 Возвращает false
```

<a id="sym-79304"></a>

## UE::MLDeformer::FMLDeformerMorphModelDetails::CustomizeDetails

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerMorphModelDetails.cpp, строка 134 · function

```
void UE::MLDeformer::FMLDeformerMorphModelDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 134–262

```
137 Вызывает FMLDeformerGeomCacheModelDetails::CustomizeDetails(DetailBuilder)
139 Если (!EditorModel)
141   Завершает вызов без значения
144 Если (ShouldShowShadingError())
146   Объявляет — FDetailWidgetRow& CannotRunMLDeformerWarning = BaseMeshCategoryBuilder->AddCustomRow(FText::FromString("CannotRunMLDeformerError")) .WholeRowContent() [ SNew(SBox) .Padding(FMargin(0.0f, 4.0f)) [ SNew(SWarningOrErrorBox) .MessageStyle(EMessageStyle::Error) .Message_Lambda ( [this]() { return LOCTEXT("CannotRunMLDeformerErrorMessage", "This ML Deformer cannot work properly because:\n" "\n" "- No deformer graph is used.\n" "- Skin cache is disabled in the project settings or the Skeletal Mesh.\n" "- There are materials that have the 'Used with morph targets' property disabled.\n" "\n" "This can lead to visual shading artifacts or the deformer not working at all.\n" "See the log for more details.\n" "\n" "To fix this, either use a deformer graph, enable skin cache, or enable the mentioned material property." ); } ) ] ];
176 Вызывает MorphTargetCategoryBuilder->AddProperty(DetailLayoutBuilder->GetProperty(UMLDeformerMorphModel::GetClampMorphTargetWeightsPropertyName(), UMLDeformerMorphModel::StaticClass())) .Visibility(MorphModelEditorModel->IsMorphWeightClampingSupported() ? EVisibility::Visible : EVisibility::Collapsed)
179 Вызывает MorphTargetCategoryBuilder->AddProperty(DetailLayoutBuilder->GetProperty(UMLDeformerMorphModel::GetIncludeMorphTargetNormalsPropertyName(), UMLDeformerMorphModel::StaticClass()))
181 Объявляет — IDetailGroup& CompressionGroup = MorphTargetCategoryBuilder->AddGroup("Compression", LOCTEXT("MorphCompressionGroupLabel", "Compression"), false, false);
182 Вызывает CompressionGroup.AddPropertyRow(DetailLayoutBuilder->GetProperty(UMLDeformerMorphModel::GetMorphDeltaZeroThresholdPropertyName(), UMLDeformerMorphModel::StaticClass()))
183 Вызывает CompressionGroup.AddPropertyRow(DetailLayoutBuilder->GetProperty(UMLDeformerMorphModel::GetMorphCompressionLevelPropertyName(), UMLDeformerMorphModel::StaticClass()))
185 Объявляет — IDetailGroup& MaskGroup = MorphTargetCategoryBuilder->AddGroup("Mask", LOCTEXT("MorphMaskGroupLabel", "Masking"), false, false);
186 Вызывает MaskGroup.AddPropertyRow(DetailLayoutBuilder->GetProperty(UMLDeformerMorphModel::GetMaskChannelPropertyName(), UMLDeformerMorphModel::StaticClass()))
187 Вызывает MaskGroup.AddPropertyRow(DetailLayoutBuilder->GetProperty(UMLDeformerMorphModel::GetGlobalMaskAttributePropertyName(), UMLDeformerMorphModel::StaticClass()))
188 Вызывает MaskGroup.AddPropertyRow(DetailLayoutBuilder->GetProperty(UMLDeformerMorphModel::GetInvertMaskChannelPropertyName(), UMLDeformerMorphModel::StaticClass()))
190 Если (MorphModel && MorphModel->GetMaskChannel() == EMLDeformerMaskChannel::VertexAttribute && !EditorModel->FindVertexAttributes(MorphModel->GetGlobalMaskAttributeName()).IsValid())
192   Объявляет — const FText MaskErrorText = LOCTEXT("MorphGlobalMaskWeightMapError", "The weight map attribute you specified does not exist on the skeletal mesh.");
193   Объявляет — FDetailWidgetRow& MaskErrorRow = MorphTargetCategoryBuilder->AddCustomRow(FText::FromString("MorphGlobalMaskError")) .WholeRowContent() [ SNew(SBox) .Padding(FMargin(0.0f, 4.0f)) [ SNew(SWarningOrErrorBox) .MessageStyle(EMessageStyle::Warning) .Message(MaskErrorText) ] ];
206 Если (MorphModel && MorphModel->HasRawMorph() && !MorphModel->CanDynamicallyUpdateMorphTargets())
208   Объявляет — const FText DeltaCountMismatchErrorText = LOCTEXT("MorphDeltaCountMismatch", "Dynamic morph target updates disabled until retrained. This is because the vertex count changed after the model was trained.");
209   Объявляет — FDetailWidgetRow& DeltaMismatchErrorRow = MorphTargetCategoryBuilder->AddCustomRow(FText::FromString("MorphDeltaCountMismatchError")) .WholeRowContent() [ SNew(SBox) .Padding(FMargin(0.0f, 4.0f)) [ SNew(SWarningOrErrorBox) .MessageStyle(EMessageStyle::Warning) .Message(DeltaCountMismatchErrorText) ] ];
222 Операция — MorphTargetCategoryBuilder->AddCustomRow(LOCTEXT("FinalizeMorphTargetsButton", "Finalize Morph Targets")) .WholeRowContent() [ SNew(SBox) .Padding(2, 2) [ SNew(SButton) .Text(LOCTEXT("FinalizeMorphTargetsButtonText", "Finalize Morph Targets")) .ToolTipText(LOCTEXT("FinalizeMorphTargetsButtonTooltip", "Delete the raw vertex deltas, basically turning the editor asset into a cooked asset.\n" "This will reduce the disk size of the uncooked asset, but will make morph target mask and compression settings uneditable until the model is retrained again.\n" "Finalizing isn't required, but can be used to reduce the size of the files you submit to source control.")) .HAlign(HAlign_Center) .IsEnabled_Lambda([this]() { return MorphModel && !MorphModel->GetMorphTargetDeltas().IsEmpty(); }) .OnClicked_Lambda([this]() -> FReply { const EAppReturnType::Type Result = FMessageDialog::Open( EAppMsgType::YesNo, LOCTEXT("FinalizeMorphsWarningMessage", "This will remove the raw uncompressed trained morph target deltas, just like when cooking the asset. " "Doing this will make the uncooked asset that you submit to source control a lot smaller.\n\n" "However, after doing this, changing settings in the morph target category will not have an effect until " "you retrain the model again. It does not impact how the deformation performs at runtime.\n\n" "If you proceed, you cannot undo this operation. To get the uncompressed deltas back you have to train the " "model again.\n" "\n" "Would you like to continue?"), LOCTEXT("FinalizeMorphsWarningDialogTitle", "Finalize morph targets?")); if (Result == EAppReturnType::Yes) { if (MorphModel) { MorphModel->FinalizeMorphTargets(); } } return FReply::Handled(); }) ] ]
```

<a id="sym-79305"></a>

## UE::MLDeformer::FMLDeformerMorphModelDetails::CustomizeDetails::__anonac6ebd010102

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerMorphModelDetails.cpp, строка 157 · function

```
UE::MLDeformer::FMLDeformerMorphModelDetails::CustomizeDetails::__anonac6ebd010102()
```

Лямбда AST · строки 157–170

```
156 Захват лямбды — [this]
158 Возвращает LOCTEXT("CannotRunMLDeformerErrorMessage", "This ML Deformer cannot work properly because:\n" "\n" "- No deformer graph is used.\n" "- Skin cache is disabled in the project settings or the Skeletal Mesh.\n" "- There are materials that have the 'Used with morph targets' property disabled.\n" "\n" "This can lead to visual shading artifacts or the deformer not working at all.\n" "See the log for more details.\n" "\n" "To fix this, either use a deformer graph, enable skin cache, or enable the mentioned material property." )
```

<a id="sym-79306"></a>

## UE::MLDeformer::FMLDeformerMorphModelDetails::CustomizeDetails::__anonac6ebd010202

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerMorphModelDetails.cpp, строка 235 · function

```
UE::MLDeformer::FMLDeformerMorphModelDetails::CustomizeDetails::__anonac6ebd010202()
```

Лямбда AST · строки 235–235

```
235 Захват лямбды — [this]
235 Возвращает MorphModel && !MorphModel->GetMorphTargetDeltas().IsEmpty()
```

<a id="sym-79307"></a>

## UE::MLDeformer::FMLDeformerMorphModelDetails::CustomizeDetails::__anonac6ebd010302

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerMorphModelDetails.cpp, строка 237 · function

```
FReply UE::MLDeformer::FMLDeformerMorphModelDetails::CustomizeDetails::__anonac6ebd010302()
```

Лямбда AST · строки 237–259

```
236 Захват лямбды — [this]
238 Объявляет — const EAppReturnType::Type Result = FMessageDialog::Open( EAppMsgType::YesNo, LOCTEXT("FinalizeMorphsWarningMessage", "This will remove the raw uncompressed trained morph target deltas, just like when cooking the asset. " "Doing this will make the uncooked asset that you submit to source control a lot smaller.\n\n" "However, after doing this, changing settings in the morph target category will not have an effect until " "you retrain the model again. It does not impact how the deformation performs at runtime.\n\n" "If you proceed, you cannot undo this operation. To get the uncompressed deltas back you have to train the " "model again.\n" "\n" "Would you like to continue?"), LOCTEXT("FinalizeMorphsWarningDialogTitle", "Finalize morph targets?"));
251 Если (Result == EAppReturnType::Yes)
253   Если (MorphModel)
255     Вызывает MorphModel->FinalizeMorphTargets()
258 Возвращает FReply::Handled()
```

<a id="sym-79308"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::MakeInstance

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerMorphModelEditorModel.cpp, строка 29 · function

```
FMLDeformerEditorModel * UE::MLDeformer::FMLDeformerMorphModelEditorModel::MakeInstance()
```

AST · строки 29–32

```
31 Возвращает new FMLDeformerMorphModelEditorModel()
```

<a id="sym-79309"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::CopyBaseSettingsFromModel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerMorphModelEditorModel.cpp, строка 34 · function

```
void UE::MLDeformer::FMLDeformerMorphModelEditorModel::CopyBaseSettingsFromModel(const FMLDeformerEditorModel * SourceEditorModel)
```

AST · строки 34–51

```
37 Объявляет — const UMLDeformerMorphModel* SourceMorphModel = Cast<UMLDeformerMorphModel>(SourceEditorModel->GetModel());
38 Если (SourceMorphModel)
40   Объявляет — UMLDeformerMorphModel* TargetModel = Cast<UMLDeformerMorphModel>(GetModel());
41   Вызывает check(TargetModel)
42   Вызывает TargetModel->SetMorphCompressionLevel(SourceMorphModel->GetMorphCompressionLevel())
43   Вызывает TargetModel->SetMorphDeltaZeroThreshold(SourceMorphModel->GetMorphDeltaZeroThreshold())
44   Вызывает TargetModel->SetIncludeMorphTargetNormals(SourceMorphModel->GetIncludeMorphTargetNormals())
45   Вызывает TargetModel->SetMaskChannel(SourceMorphModel->GetMaskChannel())
46   Вызывает TargetModel->SetInvertMaskChannel(SourceMorphModel->GetInvertMaskChannel())
50 Вызывает FMLDeformerGeomCacheEditorModel::CopyBaseSettingsFromModel(SourceEditorModel)
```

<a id="sym-79310"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::IsInputMaskingSupported

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerMorphModelEditorModel.cpp, строка 53 · function

```
bool UE::MLDeformer::FMLDeformerMorphModelEditorModel::IsInputMaskingSupported() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 53–56

```
55 Возвращает false
```

<a id="sym-79311"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::OnMaxNumLODsChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerMorphModelEditorModel.cpp, строка 58 · function

```
void UE::MLDeformer::FMLDeformerMorphModelEditorModel::OnMaxNumLODsChanged()
```

AST · строки 58–65

```
60 Вызывает UpdateLODMappings()
61 Если (GetMorphModel()->CanDynamicallyUpdateMorphTargets())
63   Вызывает InitEngineMorphTargets(GetMorphModel()->GetMorphTargetDeltas())
```

<a id="sym-79312"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::OnPropertyChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerMorphModelEditorModel.cpp, строка 67 · function

```
void UE::MLDeformer::FMLDeformerMorphModelEditorModel::OnPropertyChanged(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 67–102

```
69 Объявляет — const FProperty* Property = PropertyChangedEvent.Property;
70 Если (Property == nullptr)
72   Завершает вызов без значения
75 Вызывает FMLDeformerGeomCacheEditorModel::OnPropertyChanged(PropertyChangedEvent)
77 Если (Property->GetFName() == UMLDeformerMorphModel::GetMorphDeltaZeroThresholdPropertyName() || Property->GetFName() == UMLDeformerMorphModel::GetMorphCompressionLevelPropertyName() || Property->GetFName() == UMLDeformerMorphModel::GetIncludeMorphTargetNormalsPropertyName() || Property->GetFName() == UMLDeformerMorphModel::GetMaskChannelPropertyName() || Property->GetFName() == UMLDeformerMorphModel::GetInvertMaskChannelPropertyName() || Property->GetFName() == UMLDeformerMorphModel::GetGlobalMaskAttributePropertyName() || Property->GetFName() == UMLDeformerMorphModel::GetSkeletalMeshPropertyName())
85   Если (PropertyChangedEvent.ChangeType & EPropertyChangeType::ValueSet || PropertyChangedEvent.ChangeType & EPropertyChangeType::ResetToDefault)
87     Если (GetMorphModel()->CanDynamicallyUpdateMorphTargets())
89       Вызывает InitEngineMorphTargets(GetMorphModel()->GetMorphTargetDeltas())
92     Если (Property->GetFName() == UMLDeformerMorphModel::GetGlobalMaskAttributePropertyName() || Property->GetFName() == UMLDeformerMorphModel::GetMaskChannelPropertyName())
94       Вызывает GetEditor()->GetModelDetailsView()->ForceRefresh()
98 Иначе
98   Если (Property->GetFName() == UMLDeformerMorphModelVizSettings::GetMorphTargetNumberPropertyName())
100     Вызывает ClampMorphTargetNumber()
```

<a id="sym-79313"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::ClampMorphTargetNumber

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerMorphModelEditorModel.cpp, строка 104 · function

```
void UE::MLDeformer::FMLDeformerMorphModelEditorModel::ClampMorphTargetNumber()
```

AST · строки 104–112

```
106 Объявляет — const int32 LOD = 0;
107 Объявляет — const UMLDeformerMorphModel* MorphModel = GetMorphModel();
108 Объявляет — UMLDeformerMorphModelVizSettings* MorphViz = GetMorphModelVizSettings();
109 Объявляет — const int32 NumMorphTargets = MorphModel->GetMorphTargetSet(LOD).IsValid() ? MorphModel->GetMorphTargetSet(LOD)->MorphBuffers.GetNumMorphs() : 0;
110 Объявляет — const int32 ClampedMorphTargetNumber = (NumMorphTargets > 0) ? FMath::Min<int32>(MorphViz->GetMorphTargetNumber(), NumMorphTargets - 1) : 0;
111 Вызывает MorphViz->SetMorphTargetNumber(ClampedMorphTargetNumber)
```

<a id="sym-79314"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::GetMorphModel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerMorphModelEditorModel.cpp, строка 114 · function

```
UMLDeformerMorphModel * UE::MLDeformer::FMLDeformerMorphModelEditorModel::GetMorphModel() const
```

AST · строки 114–117

```
116 Возвращает Cast<UMLDeformerMorphModel>(Model)
```

<a id="sym-79315"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::GetMorphModelVizSettings

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerMorphModelEditorModel.cpp, строка 119 · function

```
UMLDeformerMorphModelVizSettings * UE::MLDeformer::FMLDeformerMorphModelEditorModel::GetMorphModelVizSettings() const
```

AST · строки 119–122

```
121 Возвращает Cast<UMLDeformerMorphModelVizSettings>(GetMorphModel()->GetVizSettings())
```

<a id="sym-79316"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::GetHeatMapDeformerGraphPath

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerMorphModelEditorModel.cpp, строка 124 · function

```
FString UE::MLDeformer::FMLDeformerMorphModelEditorModel::GetHeatMapDeformerGraphPath() const
```

AST · строки 124–127

```
126 Возвращает FString(TEXT("/MLDeformerFramework/Deformers/DG_MLDeformerModel_GPUMorph_HeatMap.DG_MLDeformerModel_GPUMorph_HeatMap"))
```

<a id="sym-79317"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::GetHeatMapDeformerGraphDualQuatPath

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerMorphModelEditorModel.cpp, строка 129 · function

```
FString UE::MLDeformer::FMLDeformerMorphModelEditorModel::GetHeatMapDeformerGraphDualQuatPath() const
```

AST · строки 129–132

```
131 Возвращает FString(TEXT("/MLDeformerFramework/Deformers/DG_MLDeformerModel_GPUMorph_HeatMap_DQ.DG_MLDeformerModel_GPUMorph_HeatMap_DQ"))
```

<a id="sym-79318"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::OnPreTraining

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerMorphModelEditorModel.cpp, строка 134 · function

```
void UE::MLDeformer::FMLDeformerMorphModelEditorModel::OnPreTraining()
```

AST · строки 134–139

```
137 Записывает в MorphTargetDeltasBackup значение GetMorphModel()->GetMorphTargetDeltas()
138 Записывает в MorphTargetsMinMaxWeightsBackup значение GetMorphModel()->GetMorphTargetsMinMaxWeights()
```

<a id="sym-79319"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::OnPostTraining

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerMorphModelEditorModel.cpp, строка 141 · function

```
void UE::MLDeformer::FMLDeformerMorphModelEditorModel::OnPostTraining(ETrainingResult TrainingResult,bool bUsePartiallyTrainedWhenAborted)
```

AST · строки 141–159

```
144 Если (TrainingResult == ETrainingResult::Aborted && !bUsePartiallyTrainedWhenAborted)
147   Вызывает GetMorphModel()->SetMorphTargetDeltas(MorphTargetDeltasBackup)
148   Вызывает GetMorphModel()->SetMorphTargetsMinMaxWeights(MorphTargetsMinMaxWeightsBackup)
150 Иначе
150   Если (TrainingResult == ETrainingResult::Success || (TrainingResult == ETrainingResult::Aborted && bUsePartiallyTrainedWhenAborted))
154     Вызывает InitEngineMorphTargets(GetMorphModel()->GetMorphTargetDeltas())
158 Вызывает FMLDeformerGeomCacheEditorModel::OnPostTraining(TrainingResult, bUsePartiallyTrainedWhenAborted)
```

<a id="sym-79320"></a>

## UE::MLDeformer::__anon4e6705d30111::CalcStandardDeviation

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerMorphModelEditorModel.cpp, строка 163 · function

```
float UE::MLDeformer::__anon4e6705d30111::CalcStandardDeviation(TArrayView<const float> Values)
```

AST · строки 163–187

```
165 Если (Values.IsEmpty())
167   Возвращает 0.0f
171 Объявляет — float Mean = 0.0f;
172 Перебор — for (const float Value : Values)
174   Обновляет Mean операцией += с Value
176 Обновляет Mean операцией /= с static_cast<float>(Values.Num())
179 Объявляет — float Sum = 0.0f;
180 Перебор — for (const float Value : Values)
182   Обновляет Sum операцией += с FMath::Square(Value - Mean)
184 Обновляет Sum операцией /= с static_cast<float>(Values.Num())
186 Возвращает FMath::Sqrt(Sum)
```

<a id="sym-79321"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::UpdateMorphErrorValues

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerMorphModelEditorModel.cpp, строка 190 · function

```
void UE::MLDeformer::FMLDeformerMorphModelEditorModel::UpdateMorphErrorValues(TArrayView<UMorphTarget * > MorphTargets)
```

AST · строки 190–258

```
192 Если (MorphTargets.IsEmpty())
194   Завершает вызов без значения
199 Объявляет — UMLDeformerMorphModel* MorphModel = GetMorphModel();
200 Объявляет — const TArray<FFloatInterval>& MinMaxMorphWeights = MorphModel->GetMorphTargetsMinMaxWeights();
202 Объявляет — const int32 NumMorphs = MinMaxMorphWeights.Num();
205 Объявляет — TArray<float> ErrorValues;
206 Если (NumMorphs > 0)
208   Вызывает ErrorValues.SetNumZeroed(NumMorphs - 1)
211 Объявляет — const int32 LOD = 0;
212 Объявляет — TArray<float> DeltaLengths;
213 Цикл — for (int32 MorphIndex = 0; MorphIndex < NumMorphs - 1; ++MorphIndex) // We have one extra morph for the means, skip that one.
215   Объявляет — const UMorphTarget* MorphTarget = MorphTargets[MorphIndex + 1];
219   Объявляет — const float MaxWeight = !MinMaxMorphWeights.IsEmpty() ? FMath::Max(FMath::Abs(MinMaxMorphWeights[MorphIndex].Min), FMath::Abs(MinMaxMorphWeights[MorphIndex].Min)) : 1.0f;
222   Объявляет — TConstArrayView<FMorphTargetDelta> Deltas = MorphTarget->GetMorphTargetDeltas(LOD);
225   Вызывает DeltaLengths.Reset(Deltas.Num())
226   Перебор — for (const FMorphTargetDelta& VertexDelta: Deltas)
228     Вызывает DeltaLengths.Add(VertexDelta.PositionDelta.Length() * MaxWeight)
232   Объявляет — const float StandardDeviation = CalcStandardDeviation(DeltaLengths);
233   Записывает в ErrorValues[MorphIndex] значение StandardDeviation
237 Объявляет — TArray<int32> SortedIndices;
238 Если (NumMorphs > 0)
240   Вызывает SortedIndices.SetNumUninitialized(NumMorphs - 1)
241   Цикл — for (int32 Index = 0; Index < SortedIndices.Num(); ++Index)
243     Записывает в SortedIndices[Index] значение Index
247   Вызывает SortedIndices.Sort ( [&ErrorValues](const int32& IndexA, const int32& IndexB) { return ErrorValues[IndexA] > ErrorValues[IndexB]; } )
257 Вызывает MorphModel->SetMorphTargetsErrorOrder(SortedIndices, ErrorValues)
```

<a id="sym-79322"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::UpdateMorphErrorValues::__anon4e6705d30202

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerMorphModelEditorModel.cpp, строка 250 · function

```
UE::MLDeformer::FMLDeformerMorphModelEditorModel::UpdateMorphErrorValues::__anon4e6705d30202(const int32& IndexA, const int32& IndexB)
```

Лямбда AST · строки 250–252

```
249 Захват лямбды — [&ErrorValues]
251 Возвращает ErrorValues[IndexA] > ErrorValues[IndexB]
```

<a id="sym-79323"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::GetMaskForMorphTarget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerMorphModelEditorModel.cpp, строка 260 · function

```
const TArrayView<const float> UE::MLDeformer::FMLDeformerMorphModelEditorModel::GetMaskForMorphTarget(int32 MorphTargetIndex) const
```

AST · строки 260–265

```
264 Возвращает TArrayView<const float>()
```

<a id="sym-79324"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::ZeroDeltasByLengthThreshold

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerMorphModelEditorModel.cpp, строка 267 · function

```
void UE::MLDeformer::FMLDeformerMorphModelEditorModel::ZeroDeltasByLengthThreshold(TArray<FVector3f> & Deltas,float Threshold)
```

AST · строки 267–276

```
269 Цикл — for (int32 VertexIndex = 0; VertexIndex < Deltas.Num(); ++VertexIndex)
271   Если (Deltas[VertexIndex].Length() <= Threshold)
273     Записывает в Deltas[VertexIndex] значение FVector3f::ZeroVector
```

<a id="sym-79325"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::CalcVertexNormals

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerMorphModelEditorModel.cpp, строка 278 · function

```
void UE::MLDeformer::FMLDeformerMorphModelEditorModel::CalcVertexNormals(TArrayView<const FVector3f> VertexPositions,TArrayView<const uint32> IndexArray,TArrayView<const int32> VertexMap,TArray<FVector3f> & OutNormals) const
```

AST · строки 278–307

```
280 Объявляет — const int32 NumVertices = VertexPositions.Num();
281 Вызывает OutNormals.Reset()
282 Вызывает OutNormals.SetNumZeroed(NumVertices)
284 Вызывает checkf(IndexArray.Num() % 3 == 0, TEXT("Expecting a triangle mesh!"))
285 Объявляет — const int32 NumTriangles = IndexArray.Num() / 3;
286 Цикл — for (int32 TriangleIndex = 0; TriangleIndex < NumTriangles; ++TriangleIndex)
288   Объявляет — const int32 ImportedIndices[3] { VertexMap[IndexArray[TriangleIndex * 3]], VertexMap[IndexArray[TriangleIndex * 3 + 1]], VertexMap[IndexArray[TriangleIndex * 3 + 2]] };
289   Объявляет — const FVector3f Positions[3] { VertexPositions[ImportedIndices[0]], VertexPositions[ImportedIndices[1]], VertexPositions[ImportedIndices[2]] };
291   Объявляет — const FVector3f EdgeA = (Positions[1] - Positions[0]).GetSafeNormal();
292   Объявляет — const FVector3f EdgeB = (Positions[2] - Positions[0]).GetSafeNormal();
293   Если (EdgeA.SquaredLength() > 0.00001f && EdgeB.SquaredLength() > 0.00001f)
295     Объявляет — const FVector3f FaceNormal = EdgeB.Cross(EdgeA);
296     Обновляет OutNormals[ImportedIndices[0]] операцией += с FaceNormal
297     Обновляет OutNormals[ImportedIndices[1]] операцией += с FaceNormal
298     Обновляет OutNormals[ImportedIndices[2]] операцией += с FaceNormal
303 Цикл — for (int32 Index = 0; Index < NumVertices; ++Index)
305   Записывает в OutNormals[Index] значение OutNormals[Index].GetSafeNormal()
```

<a id="sym-79326"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::CalcMorphTargetNormals

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerMorphModelEditorModel.cpp, строка 309 · function

```
void UE::MLDeformer::FMLDeformerMorphModelEditorModel::CalcMorphTargetNormals(int32 LOD,const USkeletalMesh * SkelMesh,int32 MorphTargetIndex,const TArrayView<const FVector3f> Deltas,const TArrayView<const FVector3f> BaseVertexPositions,const TArrayView<const FVector3f> BaseNormals,const TArrayView<const int32> ImportedVertexToRenderVertexMapping,const FColorVertexBuffer & ColorBuffer,EMLDeformerMaskChannel MaskChannel,bool bInvertGlobalMaskChannel,const TArray<float> & GlobalMaskWeights,TArray<FVector3f> & OutDeltaNormals)
```

AST · строки 309–368

```
323 Объявляет — const FSkeletalMeshModel* ImportedModel = SkelMesh->GetImportedModel();
324 Если (ImportedModel == nullptr || !ImportedModel->LODModels.IsValidIndex(LOD))
326   Вызывает OutDeltaNormals.Reset()
327   Вызывает OutDeltaNormals.SetNumZeroed(Model->GetNumBaseMeshVerts())
328   Завершает вызов без значения
330 Объявляет — const TArray<uint32>& IndexArray = ImportedModel->LODModels[LOD].IndexBuffer;
331 Объявляет — const TArray<int32>& VertexMap = ImportedModel->LODModels[LOD].MeshToImportVertexMap;
334 Объявляет — const TArrayView<const float> MorphMask = (MorphTargetIndex > 0) ? GetMaskForMorphTarget(MorphTargetIndex - 1) : TArrayView<const float>();
337 Объявляет — TArray<FVector3f> MorphedVertexPositions;
338 Объявляет — const int32 NumBaseMeshVerts = Model->GetNumBaseMeshVerts();
339 Вызывает MorphedVertexPositions.SetNumUninitialized(NumBaseMeshVerts)
340 Цикл — for (int32 VertexIndex = 0; VertexIndex < NumBaseMeshVerts; ++VertexIndex)
342   Объявляет — const int32 RenderVertexIndex = !ImportedVertexToRenderVertexMapping.IsEmpty() ? ImportedVertexToRenderVertexMapping[VertexIndex] : INDEX_NONE;
343   Объявляет — const int32 DeltaIndex = (MorphTargetIndex * NumBaseMeshVerts) + VertexIndex;
344   Объявляет — const FVector3f RawDelta = Deltas[DeltaIndex];
345   Объявляет — const float MorphMaskWeight = MorphMask.IsEmpty() ? 1.0f : MorphMask[VertexIndex];
346   Объявляет — const float GlobalMaskWeight = (RenderVertexIndex != INDEX_NONE) ? GlobalMaskWeights[RenderVertexIndex] : 1.0f;
347   Объявляет — FVector3f ScaledDelta;
348   Объявляет — FVector3f DummyNormal;
349   Вызывает ProcessVertexDelta(ScaledDelta, DummyNormal, RawDelta, FVector3f::ZeroVector, 0.0f, MorphMaskWeight, GlobalMaskWeight)
350   Записывает в MorphedVertexPositions[VertexIndex] значение BaseVertexPositions[VertexIndex] + ScaledDelta
354 Объявляет — TArray<FVector3f> MorphedNormals;
355 Вызывает CalcVertexNormals(MorphedVertexPositions, IndexArray, VertexMap, MorphedNormals)
358 Вызывает OutDeltaNormals.Reset()
359 Вызывает OutDeltaNormals.SetNumUninitialized(NumBaseMeshVerts)
360 Цикл — for (int32 VertexIndex = 0; VertexIndex < NumBaseMeshVerts; ++VertexIndex)
362   Записывает в OutDeltaNormals[VertexIndex] значение MorphedNormals[VertexIndex] - BaseNormals[VertexIndex]
363   Если (OutDeltaNormals[VertexIndex].SquaredLength() <= 0.00001f)
365     Записывает в OutDeltaNormals[VertexIndex] значение FVector3f::ZeroVector
```

<a id="sym-79327"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::ProcessVertexDelta

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerMorphModelEditorModel.cpp, строка 370 · function

```
bool UE::MLDeformer::FMLDeformerMorphModelEditorModel::ProcessVertexDelta(FVector3f & OutScaledDelta,FVector3f & OutScaledDeltaNormal,const FVector3f RawDelta,const FVector3f RawDeltaNormal,float DeltaThreshold,float MorphMaskWeight,float GlobalMaskWeight) const
```

AST · строки 370–375

```
372 Записывает в OutScaledDelta значение RawDelta * MorphMaskWeight * GlobalMaskWeight
373 Записывает в OutScaledDeltaNormal значение RawDeltaNormal * GlobalMaskWeight
374 Возвращает (OutScaledDelta.Length() >= DeltaThreshold)
```

<a id="sym-79328"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::CalcGlobalMaskWeights

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerMorphModelEditorModel.cpp, строка 377 · function

```
TArray<float> UE::MLDeformer::FMLDeformerMorphModelEditorModel::CalcGlobalMaskWeights(const TArray<int32> & VertexMap,const FColorVertexBuffer & ColorBuffer,EMLDeformerMaskChannel MaskChannel,bool bInvertMaskChannel) const
```

AST · строки 377–455

```
379 Объявляет — TArray<float> OutWeights;
380 Вызывает OutWeights.SetNumUninitialized(VertexMap.Num())
382 Объявляет — const int32 NumRenderVertices = VertexMap.Num();
385 Если (MaskChannel == EMLDeformerMaskChannel::VertexColorRed || MaskChannel == EMLDeformerMaskChannel::VertexColorGreen || MaskChannel == EMLDeformerMaskChannel::VertexColorBlue || MaskChannel == EMLDeformerMaskChannel::VertexColorAlpha)
390   Объявляет — const int32 NumColorVerts = ColorBuffer.GetNumVertices();
391   Цикл — for (int32 RenderVertexIndex = 0; RenderVertexIndex < NumRenderVertices; ++RenderVertexIndex)
393     Объявляет — float OutWeight = 1.0f;
394     Если (RenderVertexIndex != INDEX_NONE && NumColorVerts > 0)
396       Объявляет — const int32 ImportedVertexNumber = VertexMap[RenderVertexIndex];
397       Если (ImportedVertexNumber != INDEX_NONE)
399         Объявляет — const FLinearColor VertexColor = ColorBuffer.VertexColor(RenderVertexIndex);
400         Выбор ветви — switch (MaskChannel)
402           Ветка EMLDeformerMaskChannel::VertexColorRed
402             Записывает в OutWeight значение VertexColor.R
402             Выходит из ближайшего цикла или switch — break;
403           Ветка EMLDeformerMaskChannel::VertexColorGreen
403             Записывает в OutWeight значение VertexColor.G
403             Выходит из ближайшего цикла или switch — break;
404           Ветка EMLDeformerMaskChannel::VertexColorBlue
404             Записывает в OutWeight значение VertexColor.B
404             Выходит из ближайшего цикла или switch — break;
405           Ветка EMLDeformerMaskChannel::VertexColorAlpha
405             Записывает в OutWeight значение VertexColor.A
405             Выходит из ближайшего цикла или switch — break;
406           Ветка default
407             Вызывает checkf(false, TEXT("Unexpected mask channel value."))
408             Выходит из ближайшего цикла или switch — break;
409         Операция — ;
413     Записывает в OutWeights[RenderVertexIndex] значение OutWeight
417 Иначе
417   Если (MaskChannel == EMLDeformerMaskChannel::VertexAttribute)
419     Объявляет — TVertexAttributesConstRef<float> WeightMapAttributes = FindVertexAttributes(GetMorphModel()->GetGlobalMaskAttributeName());
420     Если (WeightMapAttributes.IsValid())
422       Цикл — for (int32 RenderVertexIndex = 0; RenderVertexIndex < NumRenderVertices; ++RenderVertexIndex)
424         Объявляет — const float VertexWeight = (VertexMap[RenderVertexIndex] != INDEX_NONE) ? WeightMapAttributes.Get(VertexMap[RenderVertexIndex]) : 1.0f;
425         Записывает в OutWeights[RenderVertexIndex] значение FMath::Clamp(VertexWeight, 0.0f, 1.0f)
428     Иначе
430       Цикл — for (int32 RenderVertexIndex = 0; RenderVertexIndex < NumRenderVertices; ++RenderVertexIndex)
432         Записывает в OutWeights[RenderVertexIndex] значение 1.0f
436   Иначе
436     Если (MaskChannel == EMLDeformerMaskChannel::Disabled)
438       Цикл — for (int32 RenderVertexIndex = 0; RenderVertexIndex < NumRenderVertices; ++RenderVertexIndex)
440         Записывает в OutWeights[RenderVertexIndex] значение 1.0f
445 Если (bInvertMaskChannel)
447   Цикл — for (int32 Index = 0; Index < OutWeights.Num(); ++Index)
449     Объявляет — const float Weight = OutWeights[Index];
450     Записывает в OutWeights[Index] значение FMath::Clamp<float>(1.0f - Weight, 0.0f, 1.0f)
454 Возвращает MoveTemp(OutWeights)
```

<a id="sym-79329"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::CreateMorphTargets

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerMorphModelEditorModel.cpp, строка 457 · function

```
void UE::MLDeformer::FMLDeformerMorphModelEditorModel::CreateMorphTargets(TArray<UMorphTarget * > & OutMorphTargets,const TArray<FVector3f> & Deltas,const FString & NamePrefix,int32 LOD,float DeltaThreshold,bool bIncludeNormals,EMLDeformerMaskChannel MaskChannel,bool bInvertMaskChannel)
```

AST · строки 457–619

```
468 Объявляет — FMLDeformerSampler* Sampler = GetSamplerForActiveAnim();
469 Если (Sampler == nullptr)
471   Записывает в Sampler значение GetSamplerForTrainingAnim(0)
474 Вызывает OutMorphTargets.Reset()
475 Если (Deltas.IsEmpty() || Sampler == nullptr)
477   Завершает вызов без значения
480 Если (Sampler->GetSkeletalMeshComponent()->GetSkeletalMeshAsset() != Model->GetSkeletalMesh())
482   Завершает вызов без значения
485 Объявляет — const int32 NumBaseMeshVerts = Model->GetNumBaseMeshVerts();
486 Если (Deltas.Num() % NumBaseMeshVerts != 0)
488   Завершает вызов без значения
491 Объявляет — const int32 NumMorphTargets = Deltas.Num() / NumBaseMeshVerts;
492 Вызывает check((Deltas.Num() / NumMorphTargets) == NumBaseMeshVerts)
493 Вызывает check(!Model->GetVertexMap().IsEmpty())
495 Объявляет — FScopedSlowTask Task(1.0f, LOCTEXT("CreateMorphTargetProgress", "Creating morph targets"));
496 Вызывает Task.MakeDialogDelayed(2.0f, false)
498 Объявляет — USkeletalMesh* SkelMesh = Model->GetSkeletalMesh();
499 Объявляет — FSkeletalMeshRenderData* RenderData = SkelMesh->GetResourceForRendering();
500 Вызывает check(RenderData)
501 Вызывает check(!RenderData->LODRenderData.IsEmpty())
502 Объявляет — const int32 NumRenderVertices = RenderData->LODRenderData[LOD].GetNumVertices();
505 Объявляет — const FSkeletalMeshModel* ImportedModel = SkelMesh->GetImportedModel();
506 Объявляет — const TArrayView<const uint32> IndexArray = ImportedModel->LODModels[LOD].IndexBuffer;
507 Объявляет — const TArray<int32>& VertexMap = ImportedModel->LODModels[LOD].MeshToImportVertexMap;
508 Объявляет — const TArrayView<const FVector3f> BaseVertexPositions = Sampler->GetUnskinnedVertexPositions();
509 Объявляет — const FColorVertexBuffer& ColorBuffer = RenderData->LODRenderData[LOD].StaticVertexBuffers.ColorVertexBuffer;
512 Объявляет — TArray<int32> ImportedVertexToRenderVertexMapping;
513 Вызывает ImportedVertexToRenderVertexMapping.SetNumUninitialized(NumBaseMeshVerts)
514 Вызывает ParallelFor(TEXT("CreateMorphTargets_BuildMapping"), NumBaseMeshVerts, 5, [&](int32 VertexIndex) { ImportedVertexToRenderVertexMapping[VertexIndex] = VertexMap.Find(VertexIndex); })
519 Объявляет — TArray<FVector3f> BaseNormals;
520 Если (bIncludeNormals)
522   Вызывает CalcVertexNormals(BaseVertexPositions, IndexArray, VertexMap, BaseNormals)
526 Объявляет — const TArray<float> GlobalMaskWeights = CalcGlobalMaskWeights(VertexMap, ColorBuffer, MaskChannel, bInvertMaskChannel);
529 Вызывает UE_LOGF(LogMLDeformer, Display, "Initializing %d engine morph targets of %d vertices each", NumMorphTargets, Deltas.Num() / NumMorphTargets)
531 Цикл — for (int32 MorphTargetIndex = 0; MorphTargetIndex < NumMorphTargets; ++MorphTargetIndex)
533   Объявляет — const FName MorphName = *FString::Printf(TEXT("%s%.3d"), *NamePrefix, MorphTargetIndex);
534   Объявляет — UMorphTarget* MorphTarget = NewObject<UMorphTarget>(SkelMesh, MorphName);
535   Записывает в MorphTarget->BaseSkelMesh значение SkelMesh
536   Вызывает OutMorphTargets.Add(MorphTarget)
539 Вызывает ParallelFor(NumMorphTargets, [&](int32 MorphTargetIndex) { TArray<FVector3f> DeltaNormals; if (bIncludeNormals) { CalcMorphTargetNormals(LOD, SkelMesh, MorphTargetIndex, Deltas, BaseVertexPositions, BaseNormals, ImportedVertexToRenderVertexMapping, ColorBuffer, MaskChannel, bInvertMaskChannel, GlobalMaskWeights, DeltaNormals); } UMorphTarget* MorphTarget = OutMorphTargets[MorphTargetIndex]; // Create a new LOD model for this morph. TArray<FMorphTargetLODModel>& MorphLODs = MorphTarget->GetMorphLODModels(); MorphLODs.AddDefaulted(); FMorphTargetLODModel& MorphLODModel = MorphLODs.Last(); // Initialize the morph target LOD level. MorphLODModel.Reset(); MorphLODModel.bGeneratedByEngine = true; MorphLODModel.NumBaseMeshVerts = NumRenderVertices; MorphLODModel.NumVertices = NumRenderVertices; // Get the optional input mask for this morph target. const TArrayView<const float> MorphMask = (MorphTargetIndex > 0) ? GetMaskForMorphTarget(MorphTargetIndex - 1) : TArrayView<const float>(); // Init deltas for this morph target. MorphLODModel.Vertices.Reserve(NumRenderVertices); TSet<int32> SectionIndices; for (int32 VertexIndex = 0; VertexIndex < NumRenderVertices; ++VertexIndex) { const int32 ImportedVertexNumber = VertexMap[VertexIndex]; if (ImportedVertexNumber != INDEX_NONE) { const float GlobalMaskWeight = GlobalMaskWeights[VertexIndex]; const float MorphMaskWeight = MorphMask.IsEmpty() ? 1.0f : MorphMask[ImportedVertexNumber]; const FVector3f RawDelta = Deltas[ImportedVertexNumber + MorphTargetIndex * NumBaseMeshVerts]; const FVector3f RawDeltaNormal = !DeltaNormals.IsEmpty() ? DeltaNormals[ImportedVertexNumber] : FVector3f::ZeroVector; FVector3f ScaledDelta; FVector3f ScaledDeltaNormal; if (ProcessVertexDelta(ScaledDelta, ScaledDeltaNormal, RawDelta, RawDeltaNormal, DeltaThreshold, MorphMaskWeight, GlobalMaskWeight)) { MorphLODModel.Vertices.AddDefaulted(); FMorphTargetDelta& MorphTargetDelta = MorphLODModel.Vertices.Last(); MorphTargetDelta.PositionDelta = ScaledDelta; MorphTargetDelta.SourceIdx = VertexIndex; MorphTargetDelta.TangentZDelta = bIncludeNormals ? ScaledDeltaNormal : FVector3f::ZeroVector; // Make sure we update the list of sections that we touch. int32 RenderSection = INDEX_NONE; int32 TempVertexIndex = INDEX_NONE; RenderData->LODRenderData[0].GetSectionFromVertexIndex(VertexIndex, RenderSection, TempVertexIndex); if (RenderSection != INDEX_NONE) { SectionIndices.Add(RenderSection); } } } } // for all render vertices // Add all unique section indices. for (int32 SectionIndex : SectionIndices) { MorphLODModel.SectionIndices.Add(SectionIndex); } MorphLODModel.Vertices.Shrink(); })
607 Объявляет — bool bHasOnlyEmptyMorphs = true;
608 Цикл — for (int32 MorphTargetIndex = 0; MorphTargetIndex < NumMorphTargets; ++MorphTargetIndex)
610   Если (!OutMorphTargets[MorphTargetIndex]->GetMorphLODModels()[0].Vertices.IsEmpty())
612     Записывает в bHasOnlyEmptyMorphs значение false
613     Выходит из ближайшего цикла или switch — break;
617 Вызывает GetMorphModel()->SetHasOnlyEmptyMorphs(bHasOnlyEmptyMorphs)
618 Вызывает Task.TickProgress()
```

<a id="sym-79330"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::CreateMorphTargets::__anon4e6705d30302

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerMorphModelEditorModel.cpp, строка 515 · function

```
UE::MLDeformer::FMLDeformerMorphModelEditorModel::CreateMorphTargets::__anon4e6705d30302(int32 VertexIndex)
```

Лямбда AST · строки 515–517

```
514 Захват лямбды — [&]
516 Записывает в ImportedVertexToRenderVertexMapping[VertexIndex] значение VertexMap.Find(VertexIndex)
```

<a id="sym-79331"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::CreateMorphTargets::__anon4e6705d30402

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerMorphModelEditorModel.cpp, строка 540 · function

```
UE::MLDeformer::FMLDeformerMorphModelEditorModel::CreateMorphTargets::__anon4e6705d30402(int32 MorphTargetIndex)
```

Лямбда AST · строки 540–605

```
539 Захват лямбды — [&]
541 Объявляет — TArray<FVector3f> DeltaNormals;
542 Если (bIncludeNormals)
544   Вызывает CalcMorphTargetNormals(LOD, SkelMesh, MorphTargetIndex, Deltas, BaseVertexPositions, BaseNormals, ImportedVertexToRenderVertexMapping, ColorBuffer, MaskChannel, bInvertMaskChannel, GlobalMaskWeights, DeltaNormals)
548 Объявляет — UMorphTarget* MorphTarget = OutMorphTargets[MorphTargetIndex];
551 Объявляет — TArray<FMorphTargetLODModel>& MorphLODs = MorphTarget->GetMorphLODModels();
552 Вызывает MorphLODs.AddDefaulted()
553 Объявляет — FMorphTargetLODModel& MorphLODModel = MorphLODs.Last();
556 Вызывает MorphLODModel.Reset()
557 Записывает в MorphLODModel.bGeneratedByEngine значение true
558 Записывает в MorphLODModel.NumBaseMeshVerts значение NumRenderVertices
559 Записывает в MorphLODModel.NumVertices значение NumRenderVertices
562 Объявляет — const TArrayView<const float> MorphMask = (MorphTargetIndex > 0) ? GetMaskForMorphTarget(MorphTargetIndex - 1) : TArrayView<const float>();
565 Вызывает MorphLODModel.Vertices.Reserve(NumRenderVertices)
566 Объявляет — TSet<int32> SectionIndices;
567 Цикл — for (int32 VertexIndex = 0; VertexIndex < NumRenderVertices; ++VertexIndex)
569   Объявляет — const int32 ImportedVertexNumber = VertexMap[VertexIndex];
570   Если (ImportedVertexNumber != INDEX_NONE)
572     Объявляет — const float GlobalMaskWeight = GlobalMaskWeights[VertexIndex];
573     Объявляет — const float MorphMaskWeight = MorphMask.IsEmpty() ? 1.0f : MorphMask[ImportedVertexNumber];
574     Объявляет — const FVector3f RawDelta = Deltas[ImportedVertexNumber + MorphTargetIndex * NumBaseMeshVerts];
575     Объявляет — const FVector3f RawDeltaNormal = !DeltaNormals.IsEmpty() ? DeltaNormals[ImportedVertexNumber] : FVector3f::ZeroVector;
576     Объявляет — FVector3f ScaledDelta;
577     Объявляет — FVector3f ScaledDeltaNormal;
578     Если (ProcessVertexDelta(ScaledDelta, ScaledDeltaNormal, RawDelta, RawDeltaNormal, DeltaThreshold, MorphMaskWeight, GlobalMaskWeight))
580       Вызывает MorphLODModel.Vertices.AddDefaulted()
581       Объявляет — FMorphTargetDelta& MorphTargetDelta = MorphLODModel.Vertices.Last();
582       Записывает в MorphTargetDelta.PositionDelta значение ScaledDelta
583       Записывает в MorphTargetDelta.SourceIdx значение VertexIndex
584       Записывает в MorphTargetDelta.TangentZDelta значение bIncludeNormals ? ScaledDeltaNormal : FVector3f::ZeroVector
587       Объявляет — int32 RenderSection = INDEX_NONE;
588       Объявляет — int32 TempVertexIndex = INDEX_NONE;
589       Вызывает RenderData->LODRenderData[0].GetSectionFromVertexIndex(VertexIndex, RenderSection, TempVertexIndex)
590       Если (RenderSection != INDEX_NONE)
592         Вызывает SectionIndices.Add(RenderSection)
599 Перебор — for (int32 SectionIndex : SectionIndices)
601   Вызывает MorphLODModel.SectionIndices.Add(SectionIndex)
604 Вызывает MorphLODModel.Vertices.Shrink()
```

<a id="sym-79332"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::CompressMorphTargets

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerMorphModelEditorModel.cpp, строка 621 · function

```
void UE::MLDeformer::FMLDeformerMorphModelEditorModel::CompressMorphTargets(FMorphTargetVertexInfoBuffers & OutMorphBuffers,const TArray<UMorphTarget * > & MorphTargets,int32 LOD,float MorphErrorTolerance)
```

AST · строки 621–660

```
623 Объявляет — FScopedSlowTask Task(1, LOCTEXT("CompressMorphTargetsProgress", "Compressing morph targets"));
624 Вызывает Task.MakeDialogDelayed(2.0f, false)
626 Объявляет — USkeletalMesh* SkelMesh = Model->GetSkeletalMesh();
627 Объявляет — FSkeletalMeshRenderData* RenderData = SkelMesh->GetResourceForRendering();
628 Вызывает check(RenderData)
629 Вызывает check(!RenderData->LODRenderData.IsEmpty())
630 Объявляет — const int32 NumRenderVertices = RenderData->LODRenderData[LOD].GetNumVertices();
633 Если (OutMorphBuffers.IsRHIInitialized() && OutMorphBuffers.IsInitialized())
635   Вызывает ReleaseResourceAndFlush(&OutMorphBuffers)
639 Записывает в OutMorphBuffers значение FMorphTargetVertexInfoBuffers()
640 Вызывает OutMorphBuffers.SetEmptyMorphCPUDataOnInitRHI(false)
643 Вызывает OutMorphBuffers.InitMorphResources ( GMaxRHIShaderPlatform, RenderData->LODRenderData[LOD].RenderSections, MorphTargets, NumRenderVertices, LOD, MorphErrorTolerance )
654 Если (OutMorphBuffers.IsMorphCPUDataValid() && OutMorphBuffers.GetNumMorphs() > 0 && OutMorphBuffers.GetNumBatches() > 0)
656   Вызывает BeginInitResource(&OutMorphBuffers)
659 Вызывает Task.EnterProgressFrame()
```

<a id="sym-79333"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::DebugDrawMorphTarget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerMorphModelEditorModel.cpp, строка 662 · function

```
void UE::MLDeformer::FMLDeformerMorphModelEditorModel::DebugDrawMorphTarget(FPrimitiveDrawInterface * PDI,const TArray<FVector3f> & MorphDeltas,float DeltaThreshold,int32 MorphTargetIndex,const FVector & DrawOffset)
```

AST · строки 662–704

```
664 Объявляет — FMLDeformerSampler* Sampler = GetSamplerForActiveAnim();
665 Если (Sampler == nullptr)
667   Завершает вызов без значения
670 Объявляет — UMLDeformerVizSettings* VizSettings = Model->GetVizSettings();
671 Объявляет — const int32 NumVerts = Model->GetNumBaseMeshVerts();
672 Объявляет — const TArray<FVector3f>& UnskinnedPositions = Sampler->GetUnskinnedVertexPositions();
673 Если (!MorphDeltas.IsEmpty() && (MorphDeltas.Num() % NumVerts == 0) && NumVerts == Model->GetInputInfo()->GetNumBaseMeshVertices() && UnskinnedPositions.Num() == NumVerts)
679   Объявляет — const TArrayView<const float> MorphMask = (MorphTargetIndex > 0) ? GetMaskForMorphTarget(MorphTargetIndex - 1) : TArrayView<const float>();
681   Объявляет — const int32 NumMorphTargets = MorphDeltas.Num() / NumVerts;
682   Объявляет — const int32 FinalMorphTargetIndex = FMath::Clamp<int32>(MorphTargetIndex, 0, NumMorphTargets - 1);
683   Объявляет — const FLinearColor IncludedColor = FMLDeformerEditorStyle::Get().GetColor("MLDeformer.Morphs.IncludedVertexColor");
684   Объявляет — const FLinearColor ExcludedColor = FMLDeformerEditorStyle::Get().GetColor("MLDeformer.Morphs.ExcludedVertexColor");
685   Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVerts; ++VertexIndex)
687     Объявляет — const FVector StartPoint = FVector(UnskinnedPositions[VertexIndex]) + DrawOffset;
688     Объявляет — const int32 DeltaArrayOffset = NumVerts * FinalMorphTargetIndex + VertexIndex;
689     Объявляет — const FVector3f RawDelta(MorphDeltas[DeltaArrayOffset]);
690     Объявляет — const float MorphMaskValue = MorphMask.IsEmpty() ? 1.0f : MorphMask[VertexIndex];
691     Объявляет — FVector3f ScaledDelta;
692     Объявляет — FVector3f ScaledDeltaNormal;
693     Если (ProcessVertexDelta(ScaledDelta, ScaledDeltaNormal, RawDelta, FVector3f::ZeroVector, DeltaThreshold, MorphMaskValue, 1.0f))
695       Вызывает PDI->DrawPoint(StartPoint, IncludedColor, 1.0f, 0)
696       Вызывает PDI->DrawLine(StartPoint, StartPoint + FVector(ScaledDelta), IncludedColor, 0)
698     Иначе
700       Вызывает PDI->DrawPoint(StartPoint + FVector(ScaledDelta), ExcludedColor, 0.75f, 0)
```

<a id="sym-79334"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::InitEngineMorphTargets

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerMorphModelEditorModel.cpp, строка 706 · function

```
void UE::MLDeformer::FMLDeformerMorphModelEditorModel::InitEngineMorphTargets(const TArray<FVector3f> & Deltas)
```

AST · строки 706–779

```
708 Объявляет — UMLDeformerMorphModel* MorphModel = GetMorphModel();
709 Если (Deltas.IsEmpty())
711   Завершает вызов без значения
714 Объявляет — TArray<FVector3f> MorphTargetDeltas = Deltas;
715 Вызывает ZeroDeltasByLengthThreshold(MorphTargetDeltas, MorphModel->GetMorphDeltaZeroThreshold())
718 Объявляет — constexpr int32 LODZero = 0;
719 Объявляет — const bool bIncludeNormals = MorphModel->GetIncludeMorphTargetNormals();
720 Объявляет — const EMLDeformerMaskChannel MaskChannel = MorphModel->GetMaskChannel();
721 Объявляет — const bool bInvertMaskChannel = MorphModel->GetInvertMaskChannel();
724 Объявляет — TArray<UMorphTarget*> MorphTargets;
725 Вызывает CreateMorphTargets( MorphTargets, Deltas, TEXT("MLDeformerMorph_"), LODZero, MorphModel->GetMorphDeltaZeroThreshold(), bIncludeNormals, MaskChannel, bInvertMaskChannel)
736 Вызывает UpdateMorphErrorValues(MorphTargets)
739 Вызывает TransferMorphTargets(MorphTargets)
742 Вызывает MorphModel->ClearMorphTargetSets()
743 Объявляет — const int32 NumLODs = !MorphTargets.IsEmpty() ? MorphTargets[0]->GetMorphLODModels().Num() : 0;
744 Вызывает MorphModel->AddMorphSets(NumLODs)
747 Цикл — for (int32 LOD = 0; LOD < NumLODs; ++LOD)
749   Объявляет — FMorphTargetVertexInfoBuffers& MorphBuffers = MorphModel->GetMorphTargetSet(LOD)->MorphBuffers;
750   Вызывает CompressMorphTargets(MorphBuffers, MorphTargets, LOD, MorphModel->GetMorphCompressionLevel())
752   Если (MorphBuffers.GetNumBatches() == 0 || MorphBuffers.GetNumMorphs() == 0)
754     Записывает в MorphBuffers значение FMorphTargetVertexInfoBuffers()
758 Вызывает MorphModel->UpdateStatistics()
761 Перебор — for (UMorphTarget* MorphTarget : MorphTargets)
763   Вызывает MorphTarget->ConditionalBeginDestroy()
767 Перебор — for (FMLDeformerEditorActor* EditorActor : EditorActors)
769   Объявляет — UMLDeformerComponent* MLDeformerComponent = EditorActor->GetMLDeformerComponent();
770   Объявляет — USkeletalMeshComponent* SkelMeshComponent = EditorActor->GetSkeletalMeshComponent();
771   Если (SkelMeshComponent && MLDeformerComponent)
773     Вызывает SkelMeshComponent->RefreshExternalMorphTargetWeights()
774     Вызывает MLDeformerComponent->UpdateSkeletalMeshComponent()
778 Вызывает UpdateMemoryUsage()
```

<a id="sym-79335"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::TransferMorphTargets

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerMorphModelEditorModel.cpp, строка 781 · function

```
void UE::MLDeformer::FMLDeformerMorphModelEditorModel::TransferMorphTargets(TArray<UMorphTarget * > MorphTargetsLODZero)
```

AST · строки 781–876

```
783 Объявляет — const USkeletalMesh* SkelMesh = Model->GetSkeletalMesh();
784 Если (!SkelMesh || !SkelMesh->GetImportedModel())
786   Завершает вызов без значения
789 Объявляет — const int32 MaxLodWithMorphs = Model->GetMaxNumLODs();
790 Объявляет — const int32 NumLODs = FMath::Min(SkelMesh->GetLODNum(), MaxLodWithMorphs);
791 Объявляет — const int32 NumTaskItems = 1 + (NumLODs - 1) * MorphTargetsLODZero.Num();
792 Объявляет — FScopedSlowTask Task(NumTaskItems, LOCTEXT("TransferMorphTargetProgress", "Generating morph target LODs"));
793 Вызывает Task.MakeDialogDelayed(2.0f, false)
795 Объявляет — const double StartTime = FPlatformTime::Seconds();
797 Объявляет — FSkeletalMeshRenderData* RenderData = SkelMesh->GetResourceForRendering();
798 Вызывает check(RenderData)
802 Объявляет — TArray<TMap<int32, int32>> RenderVertexToMorphVertexLodZero;
803 Вызывает RenderVertexToMorphVertexLodZero.SetNum(MorphTargetsLODZero.Num())
804 Цикл — for (int32 MorphIndex = 0; MorphIndex < MorphTargetsLODZero.Num(); ++MorphIndex)
806   Объявляет — UMorphTarget* MorphTarget = MorphTargetsLODZero[MorphIndex];
807   Объявляет — const TArray<FMorphTargetDelta>& MorphVertices = MorphTarget->GetMorphLODModels()[0].Vertices;
808   Объявляет — const int32 NumMorphVerts = MorphVertices.Num();
809   Вызывает RenderVertexToMorphVertexLodZero[MorphIndex].Reserve(NumMorphVerts)
810   Цикл — for (int32 MorphTargetVertexIndex = 0; MorphTargetVertexIndex < NumMorphVerts; ++MorphTargetVertexIndex)
812     Объявляет — const int32 RenderVertexIndex = MorphVertices[MorphTargetVertexIndex].SourceIdx;
813     Вызывает RenderVertexToMorphVertexLodZero[MorphIndex].Add(RenderVertexIndex, MorphTargetVertexIndex)
817 Вызывает Task.EnterProgressFrame()
819 Цикл — for (int32 LOD = 1; LOD < NumLODs; ++LOD)
821   Цикл — for (int32 MorphIndex = 0; MorphIndex < MorphTargetsLODZero.Num(); ++MorphIndex)
824     Объявляет — UMorphTarget* MorphTarget = MorphTargetsLODZero[MorphIndex];
825     Вызывает MorphTarget->GetMorphLODModels().AddDefaulted()
826     Объявляет — FMorphTargetLODModel& MorphLODModel = MorphTarget->GetMorphLODModels().Last();
828     Объявляет — const FSkeletalMeshLODModel& LODModel = SkelMesh->GetImportedModel()->LODModels[LOD];
829     Объявляет — const int32 NumRenderVertices = LODModel.NumVertices;
832     Вызывает MorphLODModel.Reset()
833     Записывает в MorphLODModel.bGeneratedByEngine значение true
834     Вызывает MorphLODModel.Vertices.Reserve(NumRenderVertices)
836     Объявляет — const TArray<int32>& MappingToLODZero = LODMappings[LOD].VtxMappingToLODZero;
837     Объявляет — const FMorphTargetLODModel& MorphLODModelZero = MorphTarget->GetMorphLODModels()[0];
840     Цикл — for (int32 RenderVertexIndex = 0; RenderVertexIndex < NumRenderVertices; ++RenderVertexIndex)
843       Объявляет — const int32* MorphVertexIndexLODZero = RenderVertexToMorphVertexLodZero[MorphIndex].Find(MappingToLODZero[RenderVertexIndex]);
844       Объявляет — const FMorphTargetDelta* DeltaInLODZero = MorphVertexIndexLODZero ? &MorphLODModelZero.Vertices[*MorphVertexIndexLODZero] : nullptr;
847       Если (!DeltaInLODZero)
849         Переходит к следующей итерации — continue;
853       Вызывает MorphLODModel.Vertices.AddDefaulted()
854       Объявляет — FMorphTargetDelta& MorphTargetDelta = MorphLODModel.Vertices.Last();
855       Записывает в MorphTargetDelta.PositionDelta значение DeltaInLODZero->PositionDelta
856       Записывает в MorphTargetDelta.SourceIdx значение RenderVertexIndex
857       Записывает в MorphTargetDelta.TangentZDelta значение DeltaInLODZero->TangentZDelta
860       Объявляет — int32 RenderSection = INDEX_NONE;
861       Объявляет — int32 TempVertexIndex = INDEX_NONE;
862       Вызывает RenderData->LODRenderData[LOD].GetSectionFromVertexIndex(RenderVertexIndex, RenderSection, TempVertexIndex)
863       Если (RenderSection != INDEX_NONE)
865         Вызывает MorphLODModel.SectionIndices.AddUnique(RenderSection)
868     Записывает в MorphLODModel.NumBaseMeshVerts значение NumRenderVertices
869     Записывает в MorphLODModel.NumVertices значение NumRenderVertices
870     Вызывает MorphLODModel.Vertices.Shrink()
874 Объявляет — const double TotalTime = FPlatformTime::Seconds() - StartTime;
875 Вызывает UE_LOGF(LogMLDeformer, Display, "Finished Morph Target LOD generation in %.2f seconds", TotalTime)
```

<a id="sym-79336"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::Render

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerMorphModelEditorModel.cpp, строка 878 · function

```
void UE::MLDeformer::FMLDeformerMorphModelEditorModel::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 878–890

```
880 Вызывает FMLDeformerGeomCacheEditorModel::Render(View, Viewport, PDI)
883 Объявляет — UMLDeformerMorphModel* MorphModel = GetMorphModel();
884 Объявляет — const UMLDeformerMorphModelVizSettings* VizSettings = GetMorphModelVizSettings();
885 Если (VizSettings->GetDrawMorphTargets() && VizSettings->GetVisualizationMode() == EMLDeformerVizMode::TestData)
887   Объявляет — const FVector DrawOffset = -VizSettings->GetMeshSpacingOffsetVector();
888   Вызывает DebugDrawMorphTarget(PDI, GetMorphModel()->GetMorphTargetDeltas(), MorphModel->GetMorphDeltaZeroThreshold(), VizSettings->GetMorphTargetNumber(), DrawOffset)
```

<a id="sym-79337"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::FillMaskValues

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerMorphModelEditorModel.cpp, строка 892 · function

```
void UE::MLDeformer::FMLDeformerMorphModelEditorModel::FillMaskValues(TArrayView<float> ItemMaskBuffer,float Value) const
```

AST · строки 892–900

```
894 Объявляет — const int32 NumBaseMeshVerts = Model->GetNumBaseMeshVerts();
895 Вызывает check(ItemMaskBuffer.Num() == NumBaseMeshVerts)
896 Цикл — for (int32 Index = 0; Index < NumBaseMeshVerts; ++Index)
898   Записывает в ItemMaskBuffer[Index] значение Value
```

<a id="sym-79338"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::ApplyMaskInfoToBuffer

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerMorphModelEditorModel.cpp, строка 902 · function

```
void UE::MLDeformer::FMLDeformerMorphModelEditorModel::ApplyMaskInfoToBuffer(const USkeletalMesh * SkeletalMesh,const FMLDeformerMaskInfo & MaskInfo,TArrayView<float> ItemMaskBuffer)
```

AST · строки 902–951

```
905 Если (MaskInfo.MaskMode == EMLDeformerMaskingMode::Generated)
907   Объявляет — const FReferenceSkeleton& RefSkel = SkeletalMesh->GetRefSkeleton();
908   Перебор — for (const FName MaskBoneName : MaskInfo.BoneNames)
910     Объявляет — const int32 MaskBoneIndex = RefSkel.FindBoneIndex(MaskBoneName);
911     Если (MaskBoneIndex != INDEX_NONE)
913       Вызывает ApplyBoneToMask(MaskBoneIndex, ItemMaskBuffer)
915     Иначе
917       Вызывает UE_LOGF(LogMLDeformer, Warning, "Mask contains a bone named '%ls', which cannot be found in the ref skeleton of skeletal mesh '%ls'.", *MaskBoneName.ToString(), *SkeletalMesh->GetName())
923 Иначе
925   Вызывает check(MaskInfo.MaskMode == EMLDeformerMaskingMode::VertexAttribute)
926   Объявляет — const FName VertexAttributeName = MaskInfo.VertexAttributeName;
927   Если (!VertexAttributeName.IsNone())
929     Объявляет — TVertexAttributesConstRef<float> AttributeValues = FindVertexAttributes(VertexAttributeName);
930     Если (AttributeValues.IsValid())
932       Объявляет — const int32 NumAttributes = AttributeValues.GetNumElements();
933       Вызывает check(NumAttributes == ItemMaskBuffer.Num())
934       Цикл — for (int32 Index = 0; Index < NumAttributes; ++Index)
936         Записывает в ItemMaskBuffer[Index] значение AttributeValues.Get(Index)
939     Иначе
941       Вызывает UE_LOGF(LogMLDeformer, Warning, "Mask references a vertex attribute '%ls' which doesn't exist on skeletal mesh %ls.", *VertexAttributeName.ToString(), *SkeletalMesh->GetName())
942       Вызывает FillMaskValues(ItemMaskBuffer, 1.0f)
945   Иначе
947     Вызывает UE_LOGF(LogMLDeformer, Warning, "Mask is set to use a vertex attribute, but none is specified.")
948     Вызывает FillMaskValues(ItemMaskBuffer, 1.0f)
```

<a id="sym-79339"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::ApplyGeneratedMaskToVertexAttributes

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerMorphModelEditorModel.cpp, строка 953 · function

```
void UE::MLDeformer::FMLDeformerMorphModelEditorModel::ApplyGeneratedMaskToVertexAttributes(USkeletalMesh * SkeletalMesh,FMLDeformerMaskInfo & MaskInfo,TVertexAttributesRef<float> AttributeRef)
```

AST · строки 953–992

```
956 Объявляет — TArray<float> GeneratedBuffer;
957 Объявляет — const int32 NumVerts = GetModel()->GetNumBaseMeshVerts();
958 Вызывает GeneratedBuffer.SetNumZeroed(NumVerts)
959 Объявляет — EMLDeformerMaskingMode ModeBackup = MaskInfo.MaskMode;
960 Записывает в MaskInfo.MaskMode значение EMLDeformerMaskingMode::Generated
961 Вызывает ApplyMaskInfoToBuffer(SkeletalMesh, MaskInfo, GeneratedBuffer)
962 Записывает в MaskInfo.MaskMode значение ModeBackup
964 Вызывает check(NumVerts == GeneratedBuffer.Num())
969 Объявляет — float AverageValue = 0.0f;
970 Цикл — for (int32 Index = 0; Index < NumVerts; ++Index)
972   Обновляет AverageValue операцией += с GeneratedBuffer[Index]
975 Если (NumVerts > 0)
977   Обновляет AverageValue операцией /= с static_cast<float>(NumVerts)
978   Обновляет AverageValue операцией *= с 4.0f
981 Если (FMath::IsNearlyZero(AverageValue))
983   Записывает в AverageValue значение 1.0f
987 Цикл — for (int32 Index = 0; Index < NumVerts; ++Index)
989   Объявляет — const float Weight = FMath::Clamp(GeneratedBuffer[Index] / AverageValue, 0.0f, 1.0f);
990   Вызывает AttributeRef.Set(Index, Weight)
```

<a id="sym-79340"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::ApplyBoneToMask

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerMorphModelEditorModel.cpp, строка 994 · function

```
void UE::MLDeformer::FMLDeformerMorphModelEditorModel::ApplyBoneToMask(int32 SkeletonBoneIndex,TArrayView<float> MaskBuffer)
```

AST · строки 994–1045

```
996 Объявляет — const int32 LOD = 0;
998 Объявляет — const int32 NumVerts = Model->GetNumBaseMeshVerts();
999 Вызывает check(MaskBuffer.Num() == NumVerts)
1001 Объявляет — const USkeletalMesh* SkeletalMesh = Model->GetSkeletalMesh();
1002 Объявляет — FSkeletalMeshModel* ImportedModel = SkeletalMesh->GetImportedModel();
1003 Объявляет — const FMLDeformerEditorActor* EditorActor = FindEditorActor(ActorID_Train_Base);
1004 Если (ImportedModel == nullptr || EditorActor == nullptr || !ImportedModel->LODModels.IsValidIndex(LOD))
1006   Завершает вызов без значения
1009 Объявляет — const TArray<int32>& ImportedVertexNumbers = ImportedModel->LODModels[LOD].MeshToImportVertexMap;
1011 Объявляет — const UDebugSkelMeshComponent* SkeletalMeshComponent = EditorActor->GetSkeletalMeshComponent();
1012 Объявляет — FSkinWeightVertexBuffer& SkinWeightBuffer = *SkeletalMeshComponent->GetSkinWeightBuffer(LOD);
1013 Объявляет — const FSkeletalMeshLODRenderData& LODData = SkeletalMesh->GetResourceForRendering()->LODRenderData[LOD];
1014 Объявляет — const int32 NumRenderVerts = LODData.GetNumVertices();
1015 Вызывает ParallelFor(TEXT("ApplyBoneToMask"), NumRenderVerts, 5, [&](int32 VertexIndex) { const int32 ImportedVertexNumber = ImportedVertexNumbers[VertexIndex]; if (ImportedVertexNumber == INDEX_NONE) { return; } // Find the render section, which we need to find the right bone index. int32 SectionIndex = INDEX_NONE; int32 SectionVertexIndex = INDEX_NONE; LODData.GetSectionFromVertexIndex(VertexIndex, SectionIndex, SectionVertexIndex); // Iterate over all skinning influences. const int32 NumInfluences = SkinWeightBuffer.GetMaxBoneInfluences(); for (int32 InfluenceIndex = 0; InfluenceIndex < NumInfluences; ++InfluenceIndex) { const int32 BoneIndex = SkinWeightBuffer.GetBoneIndex(VertexIndex, InfluenceIndex); const uint16 WeightByte = SkinWeightBuffer.GetBoneWeight(VertexIndex, InfluenceIndex); if (WeightByte > 0) { const int32 RealBoneIndex = LODData.RenderSections[SectionIndex].BoneMap[BoneIndex]; if (RealBoneIndex == SkeletonBoneIndex) { const float Weight = static_cast<float>(WeightByte) * UE::AnimationCore::InvMaxRawBoneWeightFloat; MaskBuffer[ImportedVertexNumber] += Weight; } } } })
```

<a id="sym-79341"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::ApplyBoneToMask::__anon4e6705d30502

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerMorphModelEditorModel.cpp, строка 1016 · function

```
UE::MLDeformer::FMLDeformerMorphModelEditorModel::ApplyBoneToMask::__anon4e6705d30502(int32 VertexIndex)
```

Лямбда AST · строки 1016–1044

```
1015 Захват лямбды — [&]
1017 Объявляет — const int32 ImportedVertexNumber = ImportedVertexNumbers[VertexIndex];
1018 Если (ImportedVertexNumber == INDEX_NONE)
1020   Завершает вызов без значения
1024 Объявляет — int32 SectionIndex = INDEX_NONE;
1025 Объявляет — int32 SectionVertexIndex = INDEX_NONE;
1026 Вызывает LODData.GetSectionFromVertexIndex(VertexIndex, SectionIndex, SectionVertexIndex)
1029 Объявляет — const int32 NumInfluences = SkinWeightBuffer.GetMaxBoneInfluences();
1030 Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < NumInfluences; ++InfluenceIndex)
1032   Объявляет — const int32 BoneIndex = SkinWeightBuffer.GetBoneIndex(VertexIndex, InfluenceIndex);
1033   Объявляет — const uint16 WeightByte = SkinWeightBuffer.GetBoneWeight(VertexIndex, InfluenceIndex);
1034   Если (WeightByte > 0)
1036     Объявляет — const int32 RealBoneIndex = LODData.RenderSections[SectionIndex].BoneMap[BoneIndex];
1037     Если (RealBoneIndex == SkeletonBoneIndex)
1039       Объявляет — const float Weight = static_cast<float>(WeightByte) * UE::AnimationCore::InvMaxRawBoneWeightFloat;
1040       Обновляет MaskBuffer[ImportedVertexNumber] операцией += с Weight
```

<a id="sym-79342"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::RecursiveAddBoneToMaskUpwards

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerMorphModelEditorModel.cpp, строка 1047 · function

```
void UE::MLDeformer::FMLDeformerMorphModelEditorModel::RecursiveAddBoneToMaskUpwards(const FReferenceSkeleton & RefSkel,int32 SkeletonBoneIndex,int32 MaxHierarchyDepth,TArray<int32> & OutBonesAdded,int32 CurHierarchyDepth)
```

AST · строки 1047–1066

```
1049 Если (CurHierarchyDepth > MaxHierarchyDepth)
1051   Завершает вызов без значения
1055 Если (!OutBonesAdded.Contains(SkeletonBoneIndex))
1057   Вызывает OutBonesAdded.Add(SkeletonBoneIndex)
1061 Объявляет — const int32 ParentSkeletonBoneIndex = RefSkel.GetParentIndex(SkeletonBoneIndex);
1062 Если (ParentSkeletonBoneIndex != INDEX_NONE)
1064   Вызывает RecursiveAddBoneToMaskUpwards(RefSkel, ParentSkeletonBoneIndex, MaxHierarchyDepth, OutBonesAdded, CurHierarchyDepth + 1)
```

<a id="sym-79343"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::RecursiveAddBoneToMaskDownwards

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerMorphModelEditorModel.cpp, строка 1068 · function

```
void UE::MLDeformer::FMLDeformerMorphModelEditorModel::RecursiveAddBoneToMaskDownwards(const FReferenceSkeleton & RefSkel,int32 SkeletonBoneIndex,int32 MaxHierarchyDepth,TArray<int32> & OutBonesAdded,int32 CurHierarchyDepth)
```

AST · строки 1068–1091

```
1070 Если (CurHierarchyDepth > MaxHierarchyDepth)
1072   Завершает вызов без значения
1076 Если (!OutBonesAdded.Contains(SkeletonBoneIndex))
1078   Вызывает OutBonesAdded.Add(SkeletonBoneIndex)
1082 Объявляет — TArray<int32> ChildBones;
1083 Вызывает ChildBones.Reserve(8)
1084 Вызывает RefSkel.GetDirectChildBones(SkeletonBoneIndex, ChildBones)
1087 Перебор — for (const int32 ChildIndex : ChildBones)
1089   Вызывает RecursiveAddBoneToMaskDownwards(RefSkel, ChildIndex, MaxHierarchyDepth, OutBonesAdded, CurHierarchyDepth + 1)
```

<a id="sym-79344"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::OnObjectModified

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerMorphModelEditorModel.cpp, строка 1093 · function

```
void UE::MLDeformer::FMLDeformerMorphModelEditorModel::OnObjectModified(UObject * Object)
```

AST · строки 1093–1105

```
1095 Если (Model->GetSkeletalMesh() == Object || Model->GetInputInfo()->GetSkeletalMesh() == Object)
1097   Если (GetMorphModel()->CanDynamicallyUpdateMorphTargets())
1099     Вызывает InitEngineMorphTargets(GetMorphModel()->GetMorphTargetDeltas())
1101   Записывает в bNeedsAssetReinit значение true
1104 Вызывает FMLDeformerGeomCacheEditorModel::OnObjectModified(Object)
```

<a id="sym-79345"></a>

## UE::MLDeformer::FMLDeformerMorphModelVizSettingsDetails::UpdateMemberPointers

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerMorphModelVizSettingsDetails.cpp, строка 31 · function

```
bool UE::MLDeformer::FMLDeformerMorphModelVizSettingsDetails::UpdateMemberPointers(const TArray<TWeakObjectPtr<UObject>> & Objects)
```

AST · строки 31–41

```
33 Если (!FMLDeformerGeomCacheVizSettingsDetails::UpdateMemberPointers(Objects))
35   Возвращает false
38 Записывает в MorphModel значение Cast<UMLDeformerMorphModel>(Model)
39 Записывает в MorphModelVizSettings значение Cast<UMLDeformerMorphModelVizSettings>(VizSettings)
40 Возвращает (MorphModel != nullptr && MorphModelVizSettings != nullptr)
```

<a id="sym-79346"></a>

## UE::MLDeformer::FMLDeformerMorphModelVizSettingsDetails::IsMorphTargetsEnabled

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerMorphModelVizSettingsDetails.cpp, строка 43 · function

```
bool UE::MLDeformer::FMLDeformerMorphModelVizSettingsDetails::IsMorphTargetsEnabled() const
```

AST · строки 43–46

```
45 Возвращает MorphModelVizSettings->GetDrawMorphTargets() && !MorphModel->GetMorphTargetDeltas().IsEmpty()
```

<a id="sym-79347"></a>

## UE::MLDeformer::GetNumActiveMorphs

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerMorphModelVizSettingsDetails.cpp, строка 48 · function

```
int32 UE::MLDeformer::GetNumActiveMorphs(FMLDeformerMorphModelEditorModel * MorphEditorModel)
```

AST · строки 48–67

```
50 Объявляет — const UMLDeformerComponent* MLDeformerComponent = MorphEditorModel->FindMLDeformerComponent(ActorID_Test_MLDeformed);
51 Если (MLDeformerComponent)
53   Объявляет — const UMLDeformerMorphModelInstance* MorphInstance = Cast<UMLDeformerMorphModelInstance>(MLDeformerComponent->GetModelInstance());
54   Если (MorphInstance && MorphInstance->GetFinalSkeletalMeshComponent())
56     Объявляет — const int32 LOD = MorphInstance->GetFinalSkeletalMeshComponent()->GetPredictedLODLevel();
57     Объявляет — FExternalMorphSetWeights* WeightData = MorphInstance->FindWeightData(LOD);
58     Если (WeightData)
60       Вызывает WeightData->UpdateNumActiveMorphTargets()
61       Возвращает WeightData->NumActiveMorphTargets
66 Возвращает 0
```

<a id="sym-79348"></a>

## UE::MLDeformer::FMLDeformerMorphModelVizSettingsDetails::AddAdditionalSettings

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerMorphModelVizSettingsDetails.cpp, строка 69 · function

```
void UE::MLDeformer::FMLDeformerMorphModelVizSettingsDetails::AddAdditionalSettings()
```

AST · строки 69–116

```
71 Объявляет — IDetailGroup& MorphsGroup = LiveSettingsCategory->AddGroup("Morph Targets", LOCTEXT("MorphTargetsLabel", "Morph Targets"), false, true);
72 Вызывает MorphsGroup.AddPropertyRow(DetailLayoutBuilder->GetProperty(UMLDeformerMorphModelVizSettings::GetDrawMorphTargetsPropertyName(), UMLDeformerMorphModelVizSettings::StaticClass())) .EditCondition(!MorphModel->GetMorphTargetDeltas().IsEmpty() && MorphModel->CanDynamicallyUpdateMorphTargets(), nullptr)
75 Вызывает MorphsGroup.AddPropertyRow(DetailLayoutBuilder->GetProperty(UMLDeformerMorphModelVizSettings::GetMorphTargetNumberPropertyName(), UMLDeformerMorphModelVizSettings::StaticClass())) .EditCondition(TAttribute<bool>(this, &FMLDeformerMorphModelVizSettingsDetails::IsMorphTargetsEnabled), nullptr)
78 Объявляет — FMLDeformerMorphModelEditorModel* MorphEditorModel = static_cast<FMLDeformerMorphModelEditorModel*>(EditorModel);
79 Операция — MorphsGroup.AddWidgetRow() .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("ActiveMorphs", "Num Active Morphs")) ] .ValueContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text_Lambda ( [MorphEditorModel]() { int32 LOD = 0; const UMLDeformerComponent* MLDeformerComponent = MorphEditorModel->FindMLDeformerComponent(ActorID_Test_MLDeformed); if (MLDeformerComponent) { const UMLDeformerMorphModelInstance* MorphInstance = Cast<UMLDeformerMorphModelInstance>(MLDeformerComponent->GetModelInstance()); if (MorphInstance) { LOD = MorphInstance->GetFinalSkeletalMeshComponent() ? MorphInstance->GetFinalSkeletalMeshComponent()->GetPredictedLODLevel() : 0; } } const UMLDeformerMorphModel* MorphModelPtr = Cast<UMLDeformerMorphModel>(MorphEditorModel->GetModel()); const int32 NumActiveMorphs = GetNumActiveMorphs(MorphEditorModel); const int32 NumMorphs = MorphModelPtr->GetNumMorphTargets(LOD); const float Percentage = (NumMorphs > 0) ? (NumActiveMorphs / static_cast<float>(NumMorphs)) * 100.0f : 100.0f; FNumberFormattingOptions TwoDigitsFormat; TwoDigitsFormat.SetMaximumFractionalDigits(0); return FText::Format(LOCTEXT("ActiveMorphsFormat", "{0} / {1} ({2} %) - LOD {3}"), NumActiveMorphs, NumMorphs, FText::AsNumber(Percentage, &TwoDigitsFormat), LOD); } ) ]
```

<a id="sym-79349"></a>

## UE::MLDeformer::FMLDeformerMorphModelVizSettingsDetails::AddAdditionalSettings::__anon63301b4b0102

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerMorphModelVizSettingsDetails.cpp, строка 93 · function

```
UE::MLDeformer::FMLDeformerMorphModelVizSettingsDetails::AddAdditionalSettings::__anon63301b4b0102()
```

Лямбда AST · строки 93–113

```
92 Захват лямбды — [MorphEditorModel]
94 Объявляет — int32 LOD = 0;
95 Объявляет — const UMLDeformerComponent* MLDeformerComponent = MorphEditorModel->FindMLDeformerComponent(ActorID_Test_MLDeformed);
96 Если (MLDeformerComponent)
98   Объявляет — const UMLDeformerMorphModelInstance* MorphInstance = Cast<UMLDeformerMorphModelInstance>(MLDeformerComponent->GetModelInstance());
99   Если (MorphInstance)
101     Записывает в LOD значение MorphInstance->GetFinalSkeletalMeshComponent() ? MorphInstance->GetFinalSkeletalMeshComponent()->GetPredictedLODLevel() : 0
105 Объявляет — const UMLDeformerMorphModel* MorphModelPtr = Cast<UMLDeformerMorphModel>(MorphEditorModel->GetModel());
106 Объявляет — const int32 NumActiveMorphs = GetNumActiveMorphs(MorphEditorModel);
107 Объявляет — const int32 NumMorphs = MorphModelPtr->GetNumMorphTargets(LOD);
108 Объявляет — const float Percentage = (NumMorphs > 0) ? (NumActiveMorphs / static_cast<float>(NumMorphs)) * 100.0f : 100.0f;
110 Объявляет — FNumberFormattingOptions TwoDigitsFormat;
111 Вызывает TwoDigitsFormat.SetMaximumFractionalDigits(0)
112 Возвращает FText::Format(LOCTEXT("ActiveMorphsFormat", "{0} / {1} ({2} %) - LOD {3}"), NumActiveMorphs, NumMorphs, FText::AsNumber(Percentage, &TwoDigitsFormat), LOD)
```

<a id="sym-79350"></a>

## UE::MLDeformer::FMLDeformerOctree::Build

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerOctree.cpp, строка 8 · function

```
void UE::MLDeformer::FMLDeformerOctree::Build(const TArray<FSoftSkinVertex> & InVertices,int32 MaxNumVertsPerNode,int32 MaxDepth)
```

AST · строки 8–29

```
10 Записывает в RootNode значение MakeUnique<FMLDeformerOctree::FNode>()
11 Записывает в MeshVertices значение InVertices
14 Вызывает RootNode->AABB.Init()
15 Объявляет — const int32 NumVerts = MeshVertices.Num();
16 Вызывает RootNode->VertexIndices.SetNum(NumVerts)
17 Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVerts; ++VertexIndex)
19   Объявляет — const FVector VertexPos = (FVector)MeshVertices[VertexIndex].Position;
20   Обновляет RootNode->AABB операцией += с VertexPos
21   Записывает в RootNode->VertexIndices[VertexIndex] значение VertexIndex
25 Если (RootNode->VertexIndices.Num() > MaxNumVertsPerNode && MaxDepth > 0)
27   Вызывает Split(RootNode.Get(), MaxNumVertsPerNode, MaxDepth, 1)
```

<a id="sym-79351"></a>

## UE::MLDeformer::FMLDeformerOctree::Render

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerOctree.cpp, строка 31 · function

```
void UE::MLDeformer::FMLDeformerOctree::Render(FPrimitiveDrawInterface * PDI)
```

AST · строки 31–34

```
33 Вызывает RecursiveRender(RootNode.Get(), PDI)
```

<a id="sym-79352"></a>

## UE::MLDeformer::FMLDeformerOctree::FindClosestMeshVertexIndex

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerOctree.cpp, строка 36 · function

```
int32 UE::MLDeformer::FMLDeformerOctree::FindClosestMeshVertexIndex(FVector VertexPos,double FallBackDistanceThreshold) const
```

AST · строки 36–96

```
38 Объявляет — int32 ClosestVertexIndex = INDEX_NONE;
39 Объявляет — double ClosestVertexDist = DBL_MAX;
42 Объявляет — const FNode* Node = FindNodeForPosition(RootNode.Get(), VertexPos);
43 Если (Node)
46   Объявляет — const int32 NumVerts = Node->VertexIndices.Num();
47   Цикл — for (int32 Index = 0; Index < NumVerts; ++Index)
49     Объявляет — const int32 MeshVertexIndex = Node->VertexIndices[Index];
50     Объявляет — const FVector NodeVertexPos = (FVector)MeshVertices[MeshVertexIndex].Position;
53     Если (NodeVertexPos == VertexPos)
55       Возвращает MeshVertexIndex
59     Объявляет — const double DistSq = (NodeVertexPos - VertexPos).SquaredLength();
60     Если (DistSq < ClosestVertexDist)
62       Записывает в ClosestVertexDist значение DistSq
63       Записывает в ClosestVertexIndex значение MeshVertexIndex
71 Если (ClosestVertexIndex == INDEX_NONE || ClosestVertexDist > FallBackDistanceThreshold)
73   Записывает в ClosestVertexDist значение DBL_MAX
74   Объявляет — const int32 NumVerts = MeshVertices.Num();
75   Цикл — for (int32 Index = 0; Index < NumVerts; ++Index)
77     Объявляет — const FVector NodeVertexPos = (FVector)MeshVertices[Index].Position;
80     Если (NodeVertexPos == VertexPos)
82       Возвращает Index
86     Объявляет — const double DistSq = (NodeVertexPos - VertexPos).SquaredLength();
87     Если (DistSq < ClosestVertexDist)
89       Записывает в ClosestVertexDist значение DistSq
90       Записывает в ClosestVertexIndex значение Index
95 Возвращает ClosestVertexIndex
```

<a id="sym-79353"></a>

## UE::MLDeformer::FMLDeformerOctree::Split

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerOctree.cpp, строка 98 · function

```
void UE::MLDeformer::FMLDeformerOctree::Split(FNode * Parent,int32 MaxNumVertsPerNode,int32 MaxDepth,int32 CurDepth)
```

AST · строки 98–170

```
101 Вызывает Parent->ChildNodes.Reserve(8)
102 Цикл — for (int32 Index = 0; Index < 8; Index++)
104   Вызывает Parent->ChildNodes.Add(MakeUnique<FMLDeformerOctree::FNode>())
105   Записывает в Parent->ChildNodes.Last()->Parent значение Parent
109 Объявляет — FVector Center;
110 Объявляет — FVector Extents;
111 Вызывает Parent->AABB.GetCenterAndExtents(Center, Extents)
112 Обновляет Extents операцией *= с 0.5
116 Записывает в Parent->ChildNodes[0]->AABB значение FBox::BuildAABB(Center + FVector(-Extents.X, -Extents.Y, Extents.Z), Extents)
117 Записывает в Parent->ChildNodes[1]->AABB значение FBox::BuildAABB(Center + FVector( Extents.X, -Extents.Y, Extents.Z), Extents)
118 Записывает в Parent->ChildNodes[2]->AABB значение FBox::BuildAABB(Center + FVector(-Extents.X, Extents.Y, Extents.Z), Extents)
119 Записывает в Parent->ChildNodes[3]->AABB значение FBox::BuildAABB(Center + FVector( Extents.X, Extents.Y, Extents.Z), Extents)
122 Записывает в Parent->ChildNodes[4]->AABB значение FBox::BuildAABB(Center + FVector(-Extents.X, -Extents.Y, -Extents.Z), Extents)
123 Записывает в Parent->ChildNodes[5]->AABB значение FBox::BuildAABB(Center + FVector( Extents.X, -Extents.Y, -Extents.Z), Extents)
124 Записывает в Parent->ChildNodes[6]->AABB значение FBox::BuildAABB(Center + FVector(-Extents.X, Extents.Y, -Extents.Z), Extents)
125 Записывает в Parent->ChildNodes[7]->AABB значение FBox::BuildAABB(Center + FVector( Extents.X, Extents.Y, -Extents.Z), Extents)
128 Цикл — for (int32 Index = 0; Index < Parent->ChildNodes.Num(); ++Index)
130   Объявляет — FNode* ChildNode = Parent->ChildNodes[Index].Get();
131   Объявляет — const FBox& ChildAABB = ChildNode->AABB;
133   Объявляет — const int32 NumParentVerts = Parent->VertexIndices.Num();
134   Цикл — for (int32 VertexIndex = 0; VertexIndex < NumParentVerts; ++VertexIndex)
136     Объявляет — const int32 MeshVertexIndex = Parent->VertexIndices[VertexIndex];
137     Объявляет — const FVector Pos = (FVector)MeshVertices[MeshVertexIndex].Position;
138     Если (ChildAABB.IsInsideOrOn(Pos))
140       Вызывает ChildNode->VertexIndices.Add(MeshVertexIndex)
146 Вызывает Parent->VertexIndices.Empty()
149 Цикл — for (int32 Index = 0; Index < Parent->ChildNodes.Num();)
151   Если (Parent->ChildNodes[Index]->VertexIndices.IsEmpty())
153     Вызывает Parent->ChildNodes.RemoveAt(Index)
155   Иначе
157     Операция — Index++
162 Цикл — for (int32 Index = 0; Index < Parent->ChildNodes.Num(); ++Index)
164   Объявляет — FNode* ChildNode = Parent->ChildNodes[Index].Get();
165   Если (ChildNode->VertexIndices.Num() > MaxNumVertsPerNode && CurDepth < MaxDepth)
167     Вызывает Split(Parent->ChildNodes[Index].Get(), MaxNumVertsPerNode, MaxDepth, CurDepth + 1)
```

<a id="sym-79354"></a>

## UE::MLDeformer::FMLDeformerOctree::FindNodeForPosition

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerOctree.cpp, строка 172 · function

```
FMLDeformerOctree::FNode * UE::MLDeformer::FMLDeformerOctree::FindNodeForPosition(FNode * Node,const FVector Pos) const
```

AST · строки 172–189

```
174 Если (Node->AABB.IsInsideOrOn(Pos))
176   Цикл — for (int32 ChildIndex = 0; ChildIndex < Node->ChildNodes.Num(); ++ChildIndex)
178     Объявляет — FNode* ChildNode = Node->ChildNodes[ChildIndex].Get();
179     Если (ChildNode->AABB.IsInside(Pos))
181       Возвращает FindNodeForPosition(ChildNode, Pos)
185   Возвращает Node
188 Возвращает nullptr
```

<a id="sym-79355"></a>

## UE::MLDeformer::FMLDeformerOctree::RecursiveRender

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerOctree.cpp, строка 191 · function

```
void UE::MLDeformer::FMLDeformerOctree::RecursiveRender(FNode * Node,FPrimitiveDrawInterface * PDI)
```

AST · строки 191–226

```
193 Цикл — for (int32 ChildIndex = 0; ChildIndex < Node->ChildNodes.Num(); ++ChildIndex)
195   Объявляет — FNode* ChildNode = Node->ChildNodes[ChildIndex].Get();
196   Вызывает RecursiveRender(ChildNode, PDI)
199 Если (Node->VertexIndices.IsEmpty())
201   Завершает вызов без значения
204 Объявляет — FVector BoxVerts[8];
205 Вызывает Node->AABB.GetVertices(BoxVerts)
207 Объявляет — const FLinearColor BoxColor = FLinearColor::Blue;
210 Вызывает PDI->DrawLine(BoxVerts[1], BoxVerts[5], BoxColor, 0)
211 Вызывает PDI->DrawLine(BoxVerts[0], BoxVerts[3], BoxColor, 0)
212 Вызывает PDI->DrawLine(BoxVerts[0], BoxVerts[1], BoxColor, 0)
213 Вызывает PDI->DrawLine(BoxVerts[3], BoxVerts[5], BoxColor, 0)
216 Вызывает PDI->DrawLine(BoxVerts[6], BoxVerts[7], BoxColor, 0)
217 Вызывает PDI->DrawLine(BoxVerts[2], BoxVerts[4], BoxColor, 0)
218 Вызывает PDI->DrawLine(BoxVerts[6], BoxVerts[2], BoxColor, 0)
219 Вызывает PDI->DrawLine(BoxVerts[7], BoxVerts[4], BoxColor, 0)
222 Вызывает PDI->DrawLine(BoxVerts[2], BoxVerts[0], BoxColor, 0)
223 Вызывает PDI->DrawLine(BoxVerts[4], BoxVerts[3], BoxColor, 0)
224 Вызывает PDI->DrawLine(BoxVerts[7], BoxVerts[5], BoxColor, 0)
225 Вызывает PDI->DrawLine(BoxVerts[6], BoxVerts[1], BoxColor, 0)
```

<a id="sym-79356"></a>

## UE::MLDeformer::FMLDeformerOctree::Build

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerOctree.h, строка 25 · prototype

```
void UE::MLDeformer::FMLDeformerOctree::Build(const TArray<FSoftSkinVertex> & InVertices,int32 MaxNumVertsPerNode=200,int32 MaxDepth=5)
```

[Разбор связанной реализации](symbols-0080.md#sym-79350)

<a id="sym-79357"></a>

## UE::MLDeformer::FMLDeformerOctree::Render

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerOctree.h, строка 26 · prototype

```
void UE::MLDeformer::FMLDeformerOctree::Render(FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0080.md#sym-79351)

<a id="sym-79358"></a>

## UE::MLDeformer::FMLDeformerOctree::FindClosestMeshVertexIndex

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerOctree.h, строка 27 · prototype

```
int32 UE::MLDeformer::FMLDeformerOctree::FindClosestMeshVertexIndex(FVector VertexPos,double FallBackDistanceThreshold=0.1) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79352)

<a id="sym-79359"></a>

## UE::MLDeformer::FMLDeformerOctree::Split

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerOctree.h, строка 30 · prototype

```
void UE::MLDeformer::FMLDeformerOctree::Split(FNode * Parent,int32 MaxNumVertsPerNode,int32 MaxDepth,int32 CurDepth)
```

[Разбор связанной реализации](symbols-0080.md#sym-79353)

<a id="sym-79360"></a>

## UE::MLDeformer::FMLDeformerOctree::RecursiveRender

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerOctree.h, строка 31 · prototype

```
void UE::MLDeformer::FMLDeformerOctree::RecursiveRender(FNode * Node,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0080.md#sym-79355)

<a id="sym-79361"></a>

## UE::MLDeformer::FMLDeformerOctree::FindNodeForPosition

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerOctree.h, строка 32 · prototype

```
FNode * UE::MLDeformer::FMLDeformerOctree::FindNodeForPosition(FNode * Node,const FVector Pos) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79354)

<a id="sym-79362"></a>

## UMLDeformerPaintMode::UMLDeformerPaintMode

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerPaintMode.cpp, строка 24 · function

```
UMLDeformerPaintMode::UMLDeformerPaintMode()
```

AST · строки 24–27

```
26 Записывает в Info значение FEditorModeInfo(Id, LOCTEXT("MLDeformerPaintMode", "ML Deformer Paint Mode"), FSlateIcon(), false)
```

<a id="sym-79363"></a>

## UMLDeformerPaintMode::Enter

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerPaintMode.cpp, строка 29 · function

```
void UMLDeformerPaintMode::Enter()
```

AST · строки 29–63

```
31 Вызывает UEdMode::Enter()
33 Объявляет — UEditorInteractiveToolsContext* InteractiveToolsContext = GetInteractiveToolsContext();
34 Вызывает InteractiveToolsContext->TargetManager->AddTargetFactory(NewObject<USkeletalMeshComponentToolTargetFactory>(InteractiveToolsContext->TargetManager))
36 Объявляет — const FModelingToolsManagerCommands& ToolManagerCommands = FModelingToolsManagerCommands::Get();
37 Вызывает RegisterTool(ToolManagerCommands.BeginMeshAttributePaintTool, TEXT("BeginMeshAttributePaintTool"), NewObject<UMeshAttributePaintToolBuilder>())
39 Вызывает GetInteractiveToolsContext()->ToolManager->SelectActiveToolType(EToolSide::Left, TEXT("BeginMeshAttributePaintTool"))
40 Вызывает GetInteractiveToolsContext()->ToolManager->ActivateTool(EToolSide::Left)
43 Объявляет — UInteractiveTool* Tool = GetInteractiveToolsContext()->ToolManager->GetActiveTool(EToolSide::Left);
44 Объявляет — UMeshAttributePaintTool* PaintTool = Cast<UMeshAttributePaintTool>(Tool);
45 Если (PaintTool)
47   Объявляет — TObjectPtr<UPreviewMesh> PreviewMesh = PaintTool->GetPreviewMesh();
48   Если (PreviewMesh)
50     Объявляет — const UE::Geometry::FDynamicMesh3* Mesh = PreviewMesh->GetMesh();
51     Если (Mesh)
53       Вызывает BindPosePositions.Reset()
54       Вызывает BindPosePositions.SetNumZeroed(Mesh->VertexCount())
56       Перебор — for (const int32 VertexID : Mesh->VertexIndicesItr())
58         Записывает в BindPosePositions[VertexID] значение FVector3f(Mesh->GetVertex(VertexID))
```

<a id="sym-79364"></a>

## UMLDeformerPaintMode::CreateToolkit

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerPaintMode.cpp, строка 65 · function

```
void UMLDeformerPaintMode::CreateToolkit()
```

AST · строки 65–68

```
67 Записывает в Toolkit значение MakeShareable(new UE::MLDeformer::FMLDeformerPaintModeToolkit())
```

<a id="sym-79365"></a>

## UMLDeformerPaintMode::UpdatePose

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerPaintMode.cpp, строка 70 · function

```
void UMLDeformerPaintMode::UpdatePose(USkeletalMeshComponent * SkeletalMeshComponent,bool bFullUpdate)
```

AST · строки 70–138

```
72 Объявляет — using namespace UE::MLDeformer;
74 Объявляет — UInteractiveTool* Tool = GetInteractiveToolsContext()->ToolManager->GetActiveTool(EToolSide::Left);
75 Объявляет — UMeshAttributePaintTool* PaintTool = Cast<UMeshAttributePaintTool>(Tool);
76 Если (!PaintTool || !SkeletalMeshComponent || !SkeletalMeshComponent->GetSkeletalMeshAsset() || BindPosePositions.IsEmpty())
78   Завершает вызов без значения
81 Объявляет — TObjectPtr<UPreviewMesh> PreviewMesh = PaintTool->GetPreviewMesh();
82 Если (!PreviewMesh)
84   Завершает вызов без значения
88 Объявляет — TArray<FMatrix44f> BoneMatrices;
89 Вызывает SkeletalMeshComponent->RefreshBoneTransforms()
90 Вызывает SkeletalMeshComponent->CacheRefToLocalMatrices(BoneMatrices)
94 Вызывает PreviewMesh->DeferredEditMesh([this, &BoneMatrices](FDynamicMesh3& Mesh) { const UE::Geometry::FDynamicMeshVertexSkinWeightsAttribute* SkinAttribute = Mesh.Attributes()->GetSkinWeightsAttribute(FSkeletalMeshAttributes::DefaultSkinWeightProfileName); if (!SkinAttribute) { return; } UE::AnimationCore::FBoneWeights BoneInfluences; for (const int32 VertexID : Mesh.VertexIndicesItr()) { // Get the bone weights and bone indices. SkinAttribute->GetValue(VertexID, BoneInfluences); // Perform linear skinning. FVector3f SkinnedPos = FVector3f::ZeroVector; const FVector3f BindPoseVertex = BindPosePositions[VertexID]; for (int32 SkinWeightIndex = 0; SkinWeightIndex < BoneInfluences.Num(); ++SkinWeightIndex) { const UE::AnimationCore::FBoneWeight& BoneInfluence = BoneInfluences[SkinWeightIndex]; const int32 BoneIndex = BoneInfluence.GetBoneIndex(); SkinnedPos += BoneMatrices[BoneIndex].TransformPosition(BindPoseVertex) * BoneInfluence.GetWeight(); } Mesh.SetVertex(VertexID, FVector(SkinnedPos), false); } }, false)
123 Вызывает PreviewMesh->NotifyDeferredEditCompleted(UPreviewMesh::ERenderUpdateMode::FastUpdate, EMeshRenderAttributeFlags::Positions, /*RebuildSpatial*/bFullUpdate)
125 Если (bFullUpdate)
129   Объявляет — const FDynamicMesh3* DynamicMesh = PreviewMesh->GetMesh();
130   Объявляет — TSet<int32> Vertices;
131   Вызывает Vertices.Reserve(DynamicMesh->VertexCount())
132   Перебор — for (const int32 VertexID : DynamicMesh->VertexIndicesItr())
134     Вызывает Vertices.Add(VertexID)
136   Вызывает PaintTool->GetVerticesOctree().ReinsertVertices(Vertices)
```

<a id="sym-79366"></a>

## UMLDeformerPaintMode::UpdatePose::__anon057a0fc50102

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerPaintMode.cpp, строка 95 · function

```
UMLDeformerPaintMode::UpdatePose::__anon057a0fc50102(FDynamicMesh3& Mesh)
```

Лямбда AST · строки 95–120

```
94 Захват лямбды — [this, &BoneMatrices]
96 Объявляет — const UE::Geometry::FDynamicMeshVertexSkinWeightsAttribute* SkinAttribute = Mesh.Attributes()->GetSkinWeightsAttribute(FSkeletalMeshAttributes::DefaultSkinWeightProfileName);
97 Если (!SkinAttribute)
99   Завершает вызов без значения
102 Объявляет — UE::AnimationCore::FBoneWeights BoneInfluences;
103 Перебор — for (const int32 VertexID : Mesh.VertexIndicesItr())
106   Вызывает SkinAttribute->GetValue(VertexID, BoneInfluences)
109   Объявляет — FVector3f SkinnedPos = FVector3f::ZeroVector;
110   Объявляет — const FVector3f BindPoseVertex = BindPosePositions[VertexID];
111   Цикл — for (int32 SkinWeightIndex = 0; SkinWeightIndex < BoneInfluences.Num(); ++SkinWeightIndex)
113     Объявляет — const UE::AnimationCore::FBoneWeight& BoneInfluence = BoneInfluences[SkinWeightIndex];
114     Объявляет — const int32 BoneIndex = BoneInfluence.GetBoneIndex();
115     Обновляет SkinnedPos операцией += с BoneMatrices[BoneIndex].TransformPosition(BindPoseVertex) * BoneInfluence.GetWeight()
118   Вызывает Mesh.SetVertex(VertexID, FVector(SkinnedPos), false)
```

<a id="sym-79367"></a>

## UMLDeformerPaintMode::SetMLDeformerEditor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerPaintMode.cpp, строка 140 · function

```
void UMLDeformerPaintMode::SetMLDeformerEditor(UE::MLDeformer::FMLDeformerEditorToolkit * Editor)
```

AST · строки 140–147

```
142 Если (Toolkit.IsValid())
144   Объявляет — UE::MLDeformer::FMLDeformerPaintModeToolkit* PaintToolkit = static_cast<UE::MLDeformer::FMLDeformerPaintModeToolkit*>(Toolkit.Get());
145   Вызывает PaintToolkit->SetMLDeformerEditor(Editor)
```

<a id="sym-79368"></a>

## UE::MLDeformer::FMLDeformerPaintModeToolkit::~FMLDeformerPaintModeToolkit

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerPaintModeToolkit.cpp, строка 27 · function

```
UE::MLDeformer::FMLDeformerPaintModeToolkit::~FMLDeformerPaintModeToolkit()
```

AST · строки 27–34

```
29 Если (UEditorInteractiveToolsContext* Context = GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode))
31   Вызывает Context->OnToolNotificationMessage.RemoveAll(this)
32   Вызывает Context->OnToolWarningMessage.RemoveAll(this)
```

<a id="sym-79369"></a>

## UE::MLDeformer::FMLDeformerPaintModeToolkit::Init

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerPaintModeToolkit.cpp, строка 36 · function

```
void UE::MLDeformer::FMLDeformerPaintModeToolkit::Init(const TSharedPtr<IToolkitHost> & InToolkitHost,TWeakObjectPtr<UEdMode> InOwningMode)
```

AST · строки 36–91

```
38 Записывает в bUsesToolkitBuilder значение true
40 Вызывает FModeToolkit::Init(InToolkitHost, InOwningMode)
42 Записывает в ModeWarningArea значение SNew(STextBlock) .AutoWrapText(true) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 9)) .ColorAndOpacity(FSlateColor(FLinearColor(0.9f, 0.15f, 0.15f)))
46 Вызывает ModeWarningArea->SetText(FText::GetEmpty())
47 Вызывает ModeWarningArea->SetVisibility(EVisibility::Collapsed)
49 Записывает в ModeHeaderArea значение SNew(STextBlock) .AutoWrapText(true) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 12))
52 Вызывает ModeHeaderArea->SetText(LOCTEXT("SelectToolLabel", "Select a Tool from the Toolbar"))
53 Вызывает ModeHeaderArea->SetJustification(ETextJustify::Center)
55 Записывает в ToolWarningArea значение SNew(STextBlock) .AutoWrapText(true) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 9)) .ColorAndOpacity(FSlateColor(FLinearColor(0.9f, 0.15f, 0.15f)))
59 Вызывает ToolWarningArea->SetText(FText::GetEmpty())
61 Вызывает RegisterPalettes()
62 Вызывает ClearNotification()
63 Вызывает ClearWarning()
67 Записывает в ToolkitSections->ModeWarningArea значение ModeWarningArea
68 Записывает в ToolkitSections->DetailsView значение ModeDetailsView
69 Записывает в ToolkitSections->ToolWarningArea значение ToolWarningArea
71 Операция — SAssignNew(ToolkitWidget, SBorder) .HAlign(HAlign_Fill) .Padding(0) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ ToolkitBuilder->GenerateWidget()->AsShared() ]
80 Записывает в ActiveToolName значение FText::GetEmpty()
81 Записывает в ActiveToolMessage значение FText::GetEmpty()
83 Если (UEditorInteractiveToolsContext* Context = GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode))
85   Вызывает Context->OnToolNotificationMessage.AddSP(this, &FMLDeformerPaintModeToolkit::PostNotification)
86   Вызывает Context->OnToolWarningMessage.AddSP(this, &FMLDeformerPaintModeToolkit::PostWarning)
90 Вызывает MakeToolAcceptCancelWidget()
```

<a id="sym-79370"></a>

## UE::MLDeformer::FMLDeformerPaintModeToolkit::GetToolkitFName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerPaintModeToolkit.cpp, строка 93 · function

```
FName UE::MLDeformer::FMLDeformerPaintModeToolkit::GetToolkitFName() const
```

Возвращает результат FName с аргументами "MLDeformerPaintModeToolkit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает FName("MLDeformerPaintModeToolkit")
```

<a id="sym-79371"></a>

## UE::MLDeformer::FMLDeformerPaintModeToolkit::GetBaseToolkitName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerPaintModeToolkit.cpp, строка 98 · function

```
FText UE::MLDeformer::FMLDeformerPaintModeToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "DisplayName", "ML Deformer Paint Mode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает LOCTEXT("DisplayName", "ML Deformer Paint Mode")
```

<a id="sym-79372"></a>

## UE::MLDeformer::FMLDeformerPaintModeToolkit::OnToolStarted

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerPaintModeToolkit.cpp, строка 103 · function

```
void UE::MLDeformer::FMLDeformerPaintModeToolkit::OnToolStarted(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

AST · строки 103–118

```
105 Вызывает UpdateActiveToolProperties(Tool)
107 Вызывает Tool->OnPropertySetsModified.AddSP(this, &FMLDeformerPaintModeToolkit::UpdateActiveToolProperties, Tool)
109 Вызывает ModeHeaderArea->SetVisibility(EVisibility::Collapsed)
110 Записывает в ActiveToolName значение Tool->GetToolInfo().ToolDisplayName
112 Объявляет — FString ActiveToolIdentifier = GetScriptableEditorMode()->GetToolManager()->GetActiveToolName(EToolSide::Left);
113 Вызывает ActiveToolIdentifier.InsertAt(0, ".")
114 Объявляет — FName ActiveToolIconName = ISlateStyle::Join(FModelingToolsManagerCommands::Get().GetContextName(), TCHAR_TO_ANSI(*ActiveToolIdentifier));
115 Записывает в ActiveToolIcon значение FModelingToolsEditorModeStyle::Get()->GetOptionalBrush(ActiveToolIconName)
117 Вызывает GetToolkitHost()->AddViewportOverlayWidget(ViewportOverlayWidget.ToSharedRef())
```

<a id="sym-79373"></a>

## UE::MLDeformer::FMLDeformerPaintModeToolkit::OnToolEnded

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerPaintModeToolkit.cpp, строка 120 · function

```
void UE::MLDeformer::FMLDeformerPaintModeToolkit::OnToolEnded(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

AST · строки 120–142

```
122 Если (IsHosted())
124   Вызывает GetToolkitHost()->RemoveViewportOverlayWidget(ViewportOverlayWidget.ToSharedRef())
127 Если (Tool)
129   Вызывает Tool->OnPropertySetsModified.RemoveAll(this)
132 Вызывает ModeHeaderArea->SetVisibility(EVisibility::Visible)
133 Вызывает ModeDetailsView->SetObject(nullptr)
134 Записывает в ActiveToolName значение FText::GetEmpty()
135 Вызывает ClearNotification()
136 Вызывает ClearWarning()
138 Если (MLDeformerEditor)
140   Вызывает MLDeformerEditor->SetNeedsPaintModeDisable(true)
```

<a id="sym-79374"></a>

## UE::MLDeformer::FMLDeformerPaintModeToolkit::GetActiveToolDisplayName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerPaintModeToolkit.cpp, строка 144 · function

```
FText UE::MLDeformer::FMLDeformerPaintModeToolkit::GetActiveToolDisplayName() const
```

AST · строки 144–147

```
146 Возвращает ActiveToolName
```

<a id="sym-79375"></a>

## UE::MLDeformer::FMLDeformerPaintModeToolkit::GetActiveToolMessage

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerPaintModeToolkit.cpp, строка 149 · function

```
FText UE::MLDeformer::FMLDeformerPaintModeToolkit::GetActiveToolMessage() const
```

AST · строки 149–152

```
151 Возвращает ActiveToolMessage
```

<a id="sym-79376"></a>

## UE::MLDeformer::FMLDeformerPaintModeToolkit::RegisterPalettes

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerPaintModeToolkit.cpp, строка 154 · function

```
void UE::MLDeformer::FMLDeformerPaintModeToolkit::RegisterPalettes()
```

AST · строки 154–179

```
156 Объявляет — const FModelingToolsManagerCommands& Commands = FModelingToolsManagerCommands::Get();
157 Объявляет — const TSharedPtr<FUICommandList> CommandList = GetToolkitCommands();
159 Записывает в ToolkitSections значение MakeShared<FToolkitSections>()
161 Объявляет — FToolkitBuilderArgs ToolkitBuilderArgs(GetScriptableEditorMode()->GetModeInfo().ToolbarCustomizationName);
162 Записывает в ToolkitBuilderArgs.ToolkitCommandList значение GetToolkitCommands()
163 Записывает в ToolkitBuilderArgs.ToolkitSections значение ToolkitSections
164 Записывает в ToolkitBuilderArgs.SelectedCategoryTitleVisibility значение EVisibility::Collapsed
165 Записывает в ToolkitBuilder значение MakeShared<FToolkitBuilder>(ToolkitBuilderArgs)
167 Объявляет — const TArray<TSharedPtr<FUICommandInfo>> SkinCommands({ Commands.BeginMeshAttributePaintTool });
170 Вызывает ToolkitBuilder->AddPalette(MakeShareable(new FToolPalette(Commands.LoadSkinTools.ToSharedRef(), SkinCommands)))
171 Вызывает ToolkitBuilder->SetActivePaletteOnLoad(Commands.LoadSkinTools.Get())
172 Вызывает ToolkitBuilder->UpdateWidget()
175 Записывает в ActivePaletteChangedHandle значение ToolkitBuilder->OnActivePaletteChanged.AddLambda([this]() { ToolkitBuilder->SetActivePaletteCommandsVisibility(EVisibility::Visible); })
```

<a id="sym-79377"></a>

## UE::MLDeformer::FMLDeformerPaintModeToolkit::RegisterPalettes::__anon82ed076b0102

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerPaintModeToolkit.cpp, строка 176 · function

```
UE::MLDeformer::FMLDeformerPaintModeToolkit::RegisterPalettes::__anon82ed076b0102()
```

Лямбда AST · строки 176–178

```
175 Захват лямбды — [this]
177 Вызывает ToolkitBuilder->SetActivePaletteCommandsVisibility(EVisibility::Visible)
```

<a id="sym-79378"></a>

## UE::MLDeformer::FMLDeformerPaintModeToolkit::MakeToolAcceptCancelWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerPaintModeToolkit.cpp, строка 181 · function

```
void UE::MLDeformer::FMLDeformerPaintModeToolkit::MakeToolAcceptCancelWidget()
```

AST · строки 181–247

```
183 Операция — SAssignNew(ViewportOverlayWidget, SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Bottom) .Padding(FMargin(0.0f, 0.0f, 0.f, 15.f)) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("EditorViewport.OverlayBrush")) .Padding(8.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(0.f, 0.f, 8.f, 0.f)) [ SNew(SImage) .Image_Lambda([this] () { return ActiveToolIcon; }) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(0.f, 0.f, 8.f, 0.f)) [ SNew(STextBlock) .Text(this, &FMLDeformerPaintModeToolkit::GetActiveToolDisplayName) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0.0, 0.f, 2.f, 0.f)) [ SNew(SPrimaryButton) .Text(LOCTEXT("OverlayAccept", "Accept")) .ToolTipText(LOCTEXT("OverlayAcceptTooltip", "Accept/Commit the results of the active Tool [Enter]")) .OnClicked_Lambda([this]() { GetScriptableEditorMode()->GetInteractiveToolsContext()->EndTool(EToolShutdownType::Accept); return FReply::Handled(); }) .IsEnabled_Lambda([this]() { return GetScriptableEditorMode()->GetInteractiveToolsContext()->CanAcceptActiveTool(); }) .Visibility_Lambda([this]() { return GetScriptableEditorMode()->GetInteractiveToolsContext()->ActiveToolHasAccept() ? EVisibility::Visible : EVisibility::Collapsed; }) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(2.0, 0.f, 0.f, 0.f)) [ SNew(SButton) .TextStyle( FAppStyle::Get(), "DialogButtonText" ) .Text(LOCTEXT("OverlayCancel", "Cancel")) .ToolTipText(LOCTEXT("OverlayCancelTooltip", "Cancel the active Tool [Esc]")) .HAlign(HAlign_Center) .OnClicked_Lambda([this]() { GetScriptableEditorMode()->GetInteractiveToolsContext()->EndTool(EToolShutdownType::Cancel); return FReply::Handled(); }) .IsEnabled_Lambda([this]() { return GetScriptableEditorMode()->GetInteractiveToolsContext()->CanCancelActiveTool(); }) .Visibility_Lambda([this]() { return GetScriptableEditorMode()->GetInteractiveToolsContext()->ActiveToolHasAccept() ? EVisibility::Visible : EVisibility::Collapsed; }) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(2.0, 0.f, 0.f, 0.f)) [ SNew(SPrimaryButton) .Text(LOCTEXT("OverlayComplete", "Complete")) .ToolTipText(LOCTEXT("OverlayCompleteTooltip", "Exit the active Tool [Enter]")) .OnClicked_Lambda([this]() { GetScriptableEditorMode()->GetInteractiveToolsContext()->EndTool(EToolShutdownType::Completed); return FReply::Handled(); }) .IsEnabled_Lambda([this]() { return GetScriptableEditorMode()->GetInteractiveToolsContext()->CanCompleteActiveTool(); }) .Visibility_Lambda([this]() { return GetScriptableEditorMode()->GetInteractiveToolsContext()->CanCompleteActiveTool() ? EVisibility::Visible : EVisibility::Collapsed; }) ] ] ]
```

<a id="sym-79379"></a>

## UE::MLDeformer::FMLDeformerPaintModeToolkit::MakeToolAcceptCancelWidget::__anon82ed076b0202

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerPaintModeToolkit.cpp, строка 200 · function

```
UE::MLDeformer::FMLDeformerPaintModeToolkit::MakeToolAcceptCancelWidget::__anon82ed076b0202()
```

Лямбда AST · строки 200–200

```
200 Захват лямбды — [this]
200 Возвращает ActiveToolIcon
```

<a id="sym-79380"></a>

## UE::MLDeformer::FMLDeformerPaintModeToolkit::MakeToolAcceptCancelWidget::__anon82ed076b0302

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerPaintModeToolkit.cpp, строка 217 · function

```
UE::MLDeformer::FMLDeformerPaintModeToolkit::MakeToolAcceptCancelWidget::__anon82ed076b0302()
```

Лямбда AST · строки 217–217

```
217 Захват лямбды — [this]
217 Вызывает GetScriptableEditorMode()->GetInteractiveToolsContext()->EndTool(EToolShutdownType::Accept)
217 Возвращает FReply::Handled()
```

<a id="sym-79381"></a>

## UE::MLDeformer::FMLDeformerPaintModeToolkit::MakeToolAcceptCancelWidget::__anon82ed076b0402

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerPaintModeToolkit.cpp, строка 218 · function

```
UE::MLDeformer::FMLDeformerPaintModeToolkit::MakeToolAcceptCancelWidget::__anon82ed076b0402()
```

Лямбда AST · строки 218–218

```
218 Захват лямбды — [this]
218 Возвращает GetScriptableEditorMode()->GetInteractiveToolsContext()->CanAcceptActiveTool()
```

<a id="sym-79382"></a>

## UE::MLDeformer::FMLDeformerPaintModeToolkit::MakeToolAcceptCancelWidget::__anon82ed076b0502

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerPaintModeToolkit.cpp, строка 219 · function

```
UE::MLDeformer::FMLDeformerPaintModeToolkit::MakeToolAcceptCancelWidget::__anon82ed076b0502()
```

Лямбда AST · строки 219–219

```
219 Захват лямбды — [this]
219 Возвращает GetScriptableEditorMode()->GetInteractiveToolsContext()->ActiveToolHasAccept() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-79383"></a>

## UE::MLDeformer::FMLDeformerPaintModeToolkit::MakeToolAcceptCancelWidget::__anon82ed076b0602

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerPaintModeToolkit.cpp, строка 230 · function

```
UE::MLDeformer::FMLDeformerPaintModeToolkit::MakeToolAcceptCancelWidget::__anon82ed076b0602()
```

Лямбда AST · строки 230–230

```
230 Захват лямбды — [this]
230 Вызывает GetScriptableEditorMode()->GetInteractiveToolsContext()->EndTool(EToolShutdownType::Cancel)
230 Возвращает FReply::Handled()
```

<a id="sym-79384"></a>

## UE::MLDeformer::FMLDeformerPaintModeToolkit::MakeToolAcceptCancelWidget::__anon82ed076b0702

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerPaintModeToolkit.cpp, строка 231 · function

```
UE::MLDeformer::FMLDeformerPaintModeToolkit::MakeToolAcceptCancelWidget::__anon82ed076b0702()
```

Лямбда AST · строки 231–231

```
231 Захват лямбды — [this]
231 Возвращает GetScriptableEditorMode()->GetInteractiveToolsContext()->CanCancelActiveTool()
```

<a id="sym-79385"></a>

## UE::MLDeformer::FMLDeformerPaintModeToolkit::MakeToolAcceptCancelWidget::__anon82ed076b0802

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerPaintModeToolkit.cpp, строка 232 · function

```
UE::MLDeformer::FMLDeformerPaintModeToolkit::MakeToolAcceptCancelWidget::__anon82ed076b0802()
```

Лямбда AST · строки 232–232

```
232 Захват лямбды — [this]
232 Возвращает GetScriptableEditorMode()->GetInteractiveToolsContext()->ActiveToolHasAccept() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-79386"></a>

## UE::MLDeformer::FMLDeformerPaintModeToolkit::MakeToolAcceptCancelWidget::__anon82ed076b0902

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerPaintModeToolkit.cpp, строка 241 · function

```
UE::MLDeformer::FMLDeformerPaintModeToolkit::MakeToolAcceptCancelWidget::__anon82ed076b0902()
```

Лямбда AST · строки 241–241

```
241 Захват лямбды — [this]
241 Вызывает GetScriptableEditorMode()->GetInteractiveToolsContext()->EndTool(EToolShutdownType::Completed)
241 Возвращает FReply::Handled()
```

<a id="sym-79387"></a>

## UE::MLDeformer::FMLDeformerPaintModeToolkit::MakeToolAcceptCancelWidget::__anon82ed076b0a02

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerPaintModeToolkit.cpp, строка 242 · function

```
UE::MLDeformer::FMLDeformerPaintModeToolkit::MakeToolAcceptCancelWidget::__anon82ed076b0a02()
```

Лямбда AST · строки 242–242

```
242 Захват лямбды — [this]
242 Возвращает GetScriptableEditorMode()->GetInteractiveToolsContext()->CanCompleteActiveTool()
```

<a id="sym-79388"></a>

## UE::MLDeformer::FMLDeformerPaintModeToolkit::MakeToolAcceptCancelWidget::__anon82ed076b0b02

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerPaintModeToolkit.cpp, строка 243 · function

```
UE::MLDeformer::FMLDeformerPaintModeToolkit::MakeToolAcceptCancelWidget::__anon82ed076b0b02()
```

Лямбда AST · строки 243–243

```
243 Захват лямбды — [this]
243 Возвращает GetScriptableEditorMode()->GetInteractiveToolsContext()->CanCompleteActiveTool() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-79389"></a>

## UE::MLDeformer::FMLDeformerPaintModeToolkit::PostNotification

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerPaintModeToolkit.cpp, строка 249 · function

```
void UE::MLDeformer::FMLDeformerPaintModeToolkit::PostNotification(const FText & InMessage)
```

AST · строки 249–260

```
251 Вызывает ClearNotification()
253 Записывает в ActiveToolMessage значение InMessage
255 Если (ModeUILayer.IsValid())
257   Объявляет — const FName StatusBarName = ModeUILayer.Pin()->GetStatusBarName();
258   Записывает в ActiveToolMessageHandle значение GEditor->GetEditorSubsystem<UStatusBarSubsystem>()->PushStatusBarMessage(StatusBarName, ActiveToolMessage)
```

<a id="sym-79390"></a>

## UE::MLDeformer::FMLDeformerPaintModeToolkit::ClearNotification

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerPaintModeToolkit.cpp, строка 262 · function

```
void UE::MLDeformer::FMLDeformerPaintModeToolkit::ClearNotification()
```

AST · строки 262–272

```
264 Записывает в ActiveToolMessage значение FText::GetEmpty()
266 Если (ModeUILayer.IsValid())
268   Объявляет — const FName StatusBarName = ModeUILayer.Pin()->GetStatusBarName();
269   Вызывает GEditor->GetEditorSubsystem<UStatusBarSubsystem>()->PopStatusBarMessage(StatusBarName, ActiveToolMessageHandle)
271 Вызывает ActiveToolMessageHandle.Reset()
```

<a id="sym-79391"></a>

## UE::MLDeformer::FMLDeformerPaintModeToolkit::PostWarning

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerPaintModeToolkit.cpp, строка 274 · function

```
void UE::MLDeformer::FMLDeformerPaintModeToolkit::PostWarning(const FText & Message)
```

AST · строки 274–278

```
276 Вызывает ToolWarningArea->SetText(Message)
277 Вызывает ToolWarningArea->SetVisibility(EVisibility::Visible)
```

<a id="sym-79392"></a>

## UE::MLDeformer::FMLDeformerPaintModeToolkit::ClearWarning

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerPaintModeToolkit.cpp, строка 280 · function

```
void UE::MLDeformer::FMLDeformerPaintModeToolkit::ClearWarning()
```

AST · строки 280–284

```
282 Вызывает ToolWarningArea->SetText(FText())
283 Вызывает ToolWarningArea->SetVisibility(EVisibility::Collapsed)
```

<a id="sym-79393"></a>

## UE::MLDeformer::FMLDeformerPaintModeToolkit::UpdateActiveToolProperties

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerPaintModeToolkit.cpp, строка 286 · function

```
void UE::MLDeformer::FMLDeformerPaintModeToolkit::UpdateActiveToolProperties(UInteractiveTool * Tool)
```

AST · строки 286–295

```
288 Объявляет — UInteractiveTool* CurTool = GetScriptableEditorMode()->GetToolManager(EToolsContextScope::EdMode)->GetActiveTool(EToolSide::Left);
289 Если (CurTool == nullptr)
291   Завершает вызов без значения
294 Вызывает ModeDetailsView->SetObjects(CurTool->GetToolProperties(true))
```

<a id="sym-79394"></a>

## UE::MLDeformer::FMLDeformerSampler::~FMLDeformerSampler

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerSampler.cpp, строка 21 · function

```
UE::MLDeformer::FMLDeformerSampler::~FMLDeformerSampler()
```

AST · строки 21–34

```
23 Если (SkelMeshActor)
25   Вызывает SkelMeshActor->Destroy()
26   Записывает в SkelMeshActor значение nullptr
29 Если (TargetMeshActor)
31   Вызывает TargetMeshActor->Destroy()
32   Записывает в TargetMeshActor значение nullptr
```

<a id="sym-79395"></a>

## UE::MLDeformer::FMLDeformerSampler::Init

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerSampler.cpp, строка 37 · function

```
void UE::MLDeformer::FMLDeformerSampler::Init(FMLDeformerEditorModel * InEditorModel,int32 InAnimIndex)
```

AST · строки 37–66

```
39 Вызывает check(InEditorModel)
40 Если (InEditorModel->GetEditor()->GetPersonaToolkitPointer() == nullptr)
42   Завершает вызов без значения
45 Записывает в EditorModel значение InEditorModel
46 Записывает в Model значение EditorModel->GetModel()
47 Записывает в NumImportedVertices значение UMLDeformerModel::ExtractNumImportedSkinnedVertices(Model->GetSkeletalMesh())
48 Записывает в AnimFrameIndex значение 0
49 Записывает в AnimIndex значение InAnimIndex
50 Записывает в SampleTime значение 0.0f
51 Записывает в NumFloatsPerCurve значение 1
55 Вызывает CreateActors()
57 Вызывает SkinnedVertexPositions.Reset()
58 Вызывает SkinnedVertexPositions.AddUninitialized(NumImportedVertices)
59 Вызывает VertexDeltas.Reset()
60 Вызывает BoneMatrices.Reset()
61 Вызывает BoneRotations.Reset()
62 Вызывает CurveValues.Reset()
64 Объявляет — const int32 LODIndex = 0;
65 Вызывает ExtractUnskinnedPositions(LODIndex, UnskinnedVertexPositions)
```

<a id="sym-79396"></a>

## UE::MLDeformer::FMLDeformerSampler::UpdateSkeletalMeshComponent

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerSampler.cpp, строка 68 · function

```
void UE::MLDeformer::FMLDeformerSampler::UpdateSkeletalMeshComponent()
```

AST · строки 68–82

```
70 Если (SkeletalMeshComponent && SkeletalMeshComponent->GetSkeletalMeshAsset())
73   Вызывает SkeletalMeshComponent->SetPosition(SampleTime)
74   Записывает в SkeletalMeshComponent->bPauseAnims значение true
75   Вызывает SkeletalMeshComponent->RefreshBoneTransforms()
76   Вызывает SkeletalMeshComponent->CacheRefToLocalMatrices(BoneMatrices)
77   Если (SkeletalMeshComponent->GetAnimInstance())
79     Вызывает SkeletalMeshComponent->GetAnimInstance()->GetRequiredBones().SetUseRAWData(true)
```

<a id="sym-79397"></a>

## UE::MLDeformer::FMLDeformerSampler::UpdateSkinnedPositions

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerSampler.cpp, строка 84 · function

```
void UE::MLDeformer::FMLDeformerSampler::UpdateSkinnedPositions()
```

AST · строки 84–88

```
86 Объявляет — constexpr int32 LODIndex = 0;
87 Вызывает ExtractSkinnedPositions(LODIndex, BoneMatrices, TempVertexPositions, SkinnedVertexPositions)
```

<a id="sym-79398"></a>

## UE::MLDeformer::FMLDeformerSampler::UpdateBoneRotations

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerSampler.cpp, строка 90 · function

```
void UE::MLDeformer::FMLDeformerSampler::UpdateBoneRotations()
```

AST · строки 90–94

```
92 Объявляет — const UMLDeformerInputInfo* InputInfo = EditorModel->GetEditorInputInfo();
93 Вызывает InputInfo->ExtractBoneRotations(SkeletalMeshComponent, BoneRotations)
```

<a id="sym-79399"></a>

## UE::MLDeformer::FMLDeformerSampler::UpdateCurveValues

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerSampler.cpp, строка 96 · function

```
void UE::MLDeformer::FMLDeformerSampler::UpdateCurveValues()
```

AST · строки 96–100

```
98 Объявляет — const UMLDeformerInputInfo* InputInfo = EditorModel->GetEditorInputInfo();
99 Вызывает InputInfo->ExtractCurveValues(SkeletalMeshComponent, CurveValues, NumFloatsPerCurve)
```

<a id="sym-79400"></a>

## UE::MLDeformer::FMLDeformerSampler::Sample

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerSampler.cpp, строка 102 · function

```
void UE::MLDeformer::FMLDeformerSampler::Sample(int32 InAnimFrameIndex)
```

AST · строки 102–135

```
104 Объявляет — FMLDeformerTrainingInputAnim* TrainingInputAnim = EditorModel->GetTrainingInputAnim(AnimIndex);
105 Если (!TrainingInputAnim || !TrainingInputAnim->IsValid())
107   Завершает вызов без значения
109 Объявляет — UAnimSequence* TrainingAnimSequence = EditorModel->GetTrainingInputAnim(AnimIndex)->GetAnimSequence();
110 Вызывает check(TrainingAnimSequence)
111 Объявляет — const EAnimInterpolationType InterpolationTypeBackup = TrainingAnimSequence->Interpolation;
112 Записывает в TrainingAnimSequence->Interpolation значение EAnimInterpolationType::Step
114 Записывает в AnimFrameIndex значение InAnimFrameIndex
115 Записывает в SampleTime значение GetTimeAtFrame(InAnimFrameIndex)
117 Объявляет — const USkeletalMesh* SkeletalMesh = SkeletalMeshComponent->GetSkeletalMeshAsset();
118 Если (SkeletalMeshComponent && SkeletalMesh)
120   Вызывает UpdateSkeletalMeshComponent()
121   Если (VertexDeltaSpace == EVertexDeltaSpace::PostSkinning || SkinningMode == EMLDeformerSkinningMode::DualQuaternion)
123     Вызывает UpdateSkinnedPositions()
125   Вызывает UpdateBoneRotations()
126   Вызывает UpdateCurveValues()
129   Объявляет — const int NumFloats = SkeletalMesh->GetNumImportedVertices() * 3;
130   Вызывает VertexDeltas.Reset(NumFloats)
131   Вызывает VertexDeltas.AddZeroed(NumFloats)
134 Записывает в TrainingAnimSequence->Interpolation значение InterpolationTypeBackup
```

<a id="sym-79401"></a>

## UE::MLDeformer::FMLDeformerSampler::CalcInverseSkinningTransform

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerSampler.cpp, строка 138 · function

```
FMatrix44f UE::MLDeformer::FMLDeformerSampler::CalcInverseSkinningTransform(int32 VertexIndex,const FSkeletalMeshLODRenderData & SkelMeshLODData,const FSkinWeightVertexBuffer & SkinWeightBuffer) const
```

AST · строки 138–171

```
140 Вызывает checkSlow(SkeletalMeshComponent)
141 Объявляет — const USkeletalMesh* Mesh = SkeletalMeshComponent->GetSkeletalMeshAsset();
142 Вызывает checkSlow(Mesh)
145 Объявляет — int32 SectionIndex = INDEX_NONE;
146 Объявляет — int32 SectionVertexIndex = INDEX_NONE;
147 Объявляет — const FSkeletalMeshLODRenderData& LODData = Mesh->GetResourceForRendering()->LODRenderData[0];
148 Вызывает LODData.GetSectionFromVertexIndex(VertexIndex, SectionIndex, SectionVertexIndex)
151 Объявляет — FMatrix44f InvSkinningTransform = FMatrix44f(FVector3f::ZeroVector, FVector3f::ZeroVector, FVector3f::ZeroVector, FVector3f::ZeroVector);
152 Записывает в InvSkinningTransform.M[3][3] значение 0.0f
155 Объявляет — const int32 NumInfluences = SkinWeightBuffer.GetMaxBoneInfluences();
156 Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < NumInfluences; ++InfluenceIndex)
158   Объявляет — const int32 BoneIndex = SkinWeightBuffer.GetBoneIndex(VertexIndex, InfluenceIndex);
159   Объявляет — const uint16 WeightByte = SkinWeightBuffer.GetBoneWeight(VertexIndex, InfluenceIndex);
160   Если (WeightByte > 0)
162     Объявляет — const int32 RealBoneIndex = LODData.RenderSections[SectionIndex].BoneMap[BoneIndex];
163     Объявляет — const float Weight = static_cast<float>(WeightByte) * UE::AnimationCore::InvMaxRawBoneWeightFloat;
164     Объявляет — const FMatrix44f& SkinningTransform = BoneMatrices[RealBoneIndex];
165     Обновляет InvSkinningTransform операцией += с SkinningTransform * Weight
170 Возвращает InvSkinningTransform.Inverse()
```

<a id="sym-79402"></a>

## UE::MLDeformer::__anonb398a7580111::Conjugate

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerSampler.cpp, строка 176 · function

```
QuatType UE::MLDeformer::__anonb398a7580111::Conjugate(const QuatType & Q)
```

Возвращает результат QuatType с аргументами -Q.X, -Q.Y, -Q.Z, Q.W. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–179

```
178 Возвращает QuatType(-Q.X, -Q.Y, -Q.Z, Q.W)
```

<a id="sym-79403"></a>

## UE::MLDeformer::__anonb398a7580111::Inner

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerSampler.cpp, строка 182 · function

```
float UE::MLDeformer::__anonb398a7580111::Inner(const QuatType & Q1,const QuatType & Q2)
```

AST · строки 182–185

```
184 Возвращает Q1.X * Q2.X + Q1.Y * Q2.Y + Q1.Z * Q2.Z + Q1.W * Q2.W
```

<a id="sym-79404"></a>

## UE::MLDeformer::__anonb398a7580111::FromVector

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerSampler.cpp, строка 188 · function

```
QuatType UE::MLDeformer::__anonb398a7580111::FromVector(const FVector3f & V)
```

Возвращает результат QuatType с аргументами V[0], V[1], V[2], 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–191

```
190 Возвращает QuatType(V[0], V[1], V[2], 0)
```

<a id="sym-79405"></a>

## UE::MLDeformer::__anonb398a7580111::ToVector

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerSampler.cpp, строка 194 · function

```
FVector3f UE::MLDeformer::__anonb398a7580111::ToVector(const QuatType & Q)
```

Возвращает результат FVector3f с аргументами Q.X, Q.Y, Q.Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–197

```
196 Возвращает FVector3f(Q.X, Q.Y, Q.Z)
```

<a id="sym-79406"></a>

## UE::MLDeformer::FMLDeformerSampler::CalcDualQuaternionDelta

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerSampler.cpp, строка 200 · function

```
FVector3f UE::MLDeformer::FMLDeformerSampler::CalcDualQuaternionDelta(int32 VertexIndex,const FVector3f & WorldDelta,const FSkeletalMeshLODRenderData & SkelMeshLODData,const FSkinWeightVertexBuffer & SkinWeightBuffer) const
```

AST · строки 200–256

```
202 Вызывает check(SkeletalMeshComponent)
203 Объявляет — const USkeletalMesh* Mesh = SkeletalMeshComponent->GetSkeletalMeshAsset();
204 Вызывает check(Mesh)
205 Объявляет — const FSkeletalMeshRenderData* RenderData = Mesh->GetResourceForRendering();
206 Объявляет — constexpr int32 LODIndex = 0;
207 Вызывает check(RenderData && RenderData->LODRenderData.IsValidIndex(LODIndex))
208 Объявляет — const FSkeletalMeshLODRenderData& LODData = RenderData->LODRenderData[LODIndex];
211 Объявляет — int32 SectionIndex = INDEX_NONE;
212 Объявляет — int32 SectionVertexIndex = INDEX_NONE;
213 Вызывает LODData.GetSectionFromVertexIndex(VertexIndex, SectionIndex, SectionVertexIndex)
215 Объявляет — FQuat4f QuatSum = FQuat4f(0, 0, 0, 0);
217 Объявляет — FQuat4f R0;
218 Объявляет — float Sign = 1;
219 Объявляет — const int32 NumInfluences = SkinWeightBuffer.GetMaxBoneInfluences();
220 Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < NumInfluences; ++InfluenceIndex)
222   Объявляет — const int32 BoneIndex = SkinWeightBuffer.GetBoneIndex(VertexIndex, InfluenceIndex);
223   Объявляет — const uint16 WeightByte = SkinWeightBuffer.GetBoneWeight(VertexIndex, InfluenceIndex);
225   Вызывает ensure(InfluenceIndex > 0 || WeightByte > 0)
226   Если (WeightByte > 0)
228     Объявляет — const int32 RealBoneIndex = LODData.RenderSections[SectionIndex].BoneMap[BoneIndex];
229     Объявляет — const FQuat4f R(BoneMatrices[RealBoneIndex].GetMatrixWithoutScale());
230     Если (InfluenceIndex == 0)
232       Записывает в R0 значение R
232       Записывает в Sign значение 1
234     Иначе
236       Записывает в Sign значение Inner(R0, R) < 0 ? -1 : 1
238     Объявляет — const float Weight = Sign * static_cast<float>(WeightByte) * UE::AnimationCore::InvMaxRawBoneWeightFloat;
239     Обновляет QuatSum операцией += с R * Weight
243 Объявляет — const float SizeSquared = QuatSum.SizeSquared();
244 Если (SizeSquared > SMALL_NUMBER)
250   Возвращает ToVector<FQuat4f>(Conjugate(QuatSum) * FromVector<FQuat4f>(WorldDelta) * QuatSum) / SizeSquared
252 Иначе
254   Возвращает WorldDelta
```

<a id="sym-79407"></a>

## UE::MLDeformer::FMLDeformerSampler::ExtractUnskinnedPositions

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerSampler.cpp, строка 258 · function

```
void UE::MLDeformer::FMLDeformerSampler::ExtractUnskinnedPositions(int32 LODIndex,TArray<FVector3f> & OutPositions) const
```

AST · строки 258–290

```
260 Вызывает OutPositions.Reset()
262 Если (SkeletalMeshComponent == nullptr)
264   Завершает вызов без значения
267 Объявляет — USkeletalMesh* Mesh = SkeletalMeshComponent->GetSkeletalMeshAsset();
268 Если (Mesh == nullptr)
270   Завершает вызов без значения
273 Объявляет — FSkeletalMeshLODRenderData& SkelMeshLODData = Mesh->GetResourceForRendering()->LODRenderData[LODIndex];
274 Объявляет — const FPositionVertexBuffer& RenderPositions = SkelMeshLODData.StaticVertexBuffers.PositionVertexBuffer;
275 Объявляет — const int32 NumRenderVerts = RenderPositions.GetNumVertices();
276 Объявляет — const FSkeletalMeshModel* SkeletalMeshModel = Mesh->GetImportedModel();
277 Объявляет — const TArray<int32>& ImportedVertexNumbers = SkeletalMeshModel->LODModels[LODIndex].MeshToImportVertexMap;
280 Если (ImportedVertexNumbers.Num() > 0)
283   Вызывает OutPositions.AddZeroed(NumImportedVertices)
284   Цикл — for (int32 Index = 0; Index < NumRenderVerts; ++Index)
286     Объявляет — const int32 ImportedVertex = ImportedVertexNumbers[Index];
287     Записывает в OutPositions[ImportedVertex] значение RenderPositions.VertexPosition(Index)
```

<a id="sym-79408"></a>

## UE::MLDeformer::FMLDeformerSampler::ExtractSkinnedPositions

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerSampler.cpp, строка 292 · function

```
void UE::MLDeformer::FMLDeformerSampler::ExtractSkinnedPositions(int32 LODIndex,TArray<FVector3f> & OutPositions)
```

Передаёт управление ExtractSkinnedPositions с аргументами LODIndex, BoneMatrices, TempVertexPositions, OutPositions. Сам вызов записан как отдельная инструкция.

AST · строки 292–295

```
294 Вызывает ExtractSkinnedPositions(LODIndex, BoneMatrices, TempVertexPositions, OutPositions)
```

<a id="sym-79409"></a>

## UE::MLDeformer::FMLDeformerSampler::ExtractSkinnedPositions

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerSampler.cpp, строка 297 · function

```
void UE::MLDeformer::FMLDeformerSampler::ExtractSkinnedPositions(int32 LODIndex,TArray<FMatrix44f> & InBoneMatrices,TArray<FVector3f> & TempPositions,TArray<FVector3f> & OutPositions) const
```

AST · строки 297–330

```
299 Вызывает OutPositions.Reset()
300 Вызывает TempPositions.Reset()
302 Если (SkeletalMeshComponent == nullptr)
304   Завершает вызов без значения
307 Объявляет — USkeletalMesh* Mesh = SkeletalMeshComponent->GetSkeletalMeshAsset();
308 Если (Mesh == nullptr)
310   Завершает вызов без значения
313 Объявляет — FSkeletalMeshLODRenderData& SkelMeshLODData = Mesh->GetResourceForRendering()->LODRenderData[LODIndex];
314 Объявляет — FSkinWeightVertexBuffer* SkinWeightBuffer = SkeletalMeshComponent->GetSkinWeightBuffer(LODIndex);
315 Вызывает USkeletalMeshComponent::ComputeSkinnedPositions(SkeletalMeshComponent, TempPositions, InBoneMatrices, SkelMeshLODData, *SkinWeightBuffer)
318 Объявляет — const FSkeletalMeshModel* SkeletalMeshModel = Mesh->GetImportedModel();
319 Объявляет — const TArray<int32>& ImportedVertexNumbers = SkeletalMeshModel->LODModels[LODIndex].MeshToImportVertexMap;
320 Если (ImportedVertexNumbers.Num() > 0)
323   Вызывает OutPositions.AddZeroed(NumImportedVertices)
324   Цикл — for (int32 Index = 0; Index < TempPositions.Num(); ++Index)
326     Объявляет — const int32 ImportedVertex = ImportedVertexNumbers[Index];
327     Записывает в OutPositions[ImportedVertex] значение TempPositions[Index]
```

<a id="sym-79410"></a>

## UE::MLDeformer::FMLDeformerSampler::GetNumBones

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerSampler.cpp, строка 332 · function

```
int32 UE::MLDeformer::FMLDeformerSampler::GetNumBones() const
```

AST · строки 332–336

```
334 Объявляет — const UMLDeformerInputInfo* InputInfo = EditorModel->GetEditorInputInfo();
335 Возвращает InputInfo->GetNumBones()
```

<a id="sym-79411"></a>

## UE::MLDeformer::FMLDeformerSampler::CreateActors

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerSampler.cpp, строка 338 · function

```
void UE::MLDeformer::FMLDeformerSampler::CreateActors()
```

AST · строки 338–374

```
341 Если (SkelMeshActor.Get() == nullptr)
343   Записывает в SkelMeshActor значение CreateNewActor(EditorModel->GetWorld(), "SkelMeshSamplerActor")
344   Вызывает SkelMeshActor->SetActorTransform(FTransform::Identity)
348 Объявляет — USkeletalMesh* SkeletalMesh = Model->GetSkeletalMesh();
349 Объявляет — UAnimSequence* TrainingAnimSequence = EditorModel->GetTrainingInputAnim(AnimIndex)->GetAnimSequence();
350 Если (SkeletalMeshComponent.Get() == nullptr)
352   Записывает в SkeletalMeshComponent значение NewObject<UDebugSkelMeshComponent>(SkelMeshActor)
353   Вызывает SkeletalMeshComponent->RegisterComponent()
354   Вызывает SkelMeshActor->SetRootComponent(SkeletalMeshComponent)
356 Вызывает FMLDeformerEditorModel::ChangeSkeletalMeshOnComponent(SkeletalMeshComponent, SkeletalMesh)
357 Вызывает SkeletalMeshComponent->SetAnimationMode(EAnimationMode::AnimationSingleNode)
358 Вызывает SkeletalMeshComponent->SetAnimation(TrainingAnimSequence)
359 Вызывает SkeletalMeshComponent->SetPosition(0.0f)
360 Вызывает SkeletalMeshComponent->SetPlayRate(1.0f)
361 Вызывает SkeletalMeshComponent->Play(false)
362 Вызывает SkeletalMeshComponent->SetVisibility(false)
363 Вызывает SkeletalMeshComponent->RefreshBoneTransforms()
364 Если (SkeletalMeshComponent->GetAnimInstance())
366   Вызывает SkeletalMeshComponent->GetAnimInstance()->GetRequiredBones().SetUseRAWData(true)
369 Если (TargetMeshActor.Get() == nullptr)
371   Записывает в TargetMeshActor значение CreateNewActor(EditorModel->GetWorld(), "TargetMeshSamplerActor")
372   Вызывает TargetMeshActor->SetActorTransform(FTransform::Identity)
```

<a id="sym-79412"></a>

## UE::MLDeformer::FMLDeformerSampler::CreateNewActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerSampler.cpp, строка 376 · function

```
AActor * UE::MLDeformer::FMLDeformerSampler::CreateNewActor(UWorld * InWorld,const FName & Name) const
```

AST · строки 376–383

```
378 Объявляет — FActorSpawnParameters SpawnParams;
379 Записывает в SpawnParams.Name значение MakeUniqueObjectName(InWorld, AActor::StaticClass(), Name)
380 Объявляет — AActor* Actor = InWorld->SpawnActor<AActor>(SpawnParams);
381 Вызывает Actor->SetFlags(RF_Transient)
382 Возвращает Actor
```

<a id="sym-79413"></a>

## UE::MLDeformer::FMLDeformerSampler::CalcMemUsagePerFrameInBytes

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerSampler.cpp, строка 385 · function

```
SIZE_T UE::MLDeformer::FMLDeformerSampler::CalcMemUsagePerFrameInBytes() const
```

AST · строки 385–392

```
387 Объявляет — SIZE_T NumBytes = 0;
388 Обновляет NumBytes операцией += с VertexDeltas.GetAllocatedSize()
389 Обновляет NumBytes операцией += с BoneRotations.GetAllocatedSize()
390 Обновляет NumBytes операцией += с CurveValues.GetAllocatedSize()
391 Возвращает NumBytes
```

<a id="sym-79414"></a>

## UE::MLDeformer::FMLDeformerScopedEditor::FMLDeformerScopedEditor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerTestHelpers.cpp, строка 15 · function

```
UE::MLDeformer::FMLDeformerScopedEditor::FMLDeformerScopedEditor(FMLDeformerEditorToolkit * InEditor)
```

Выполняет присваивание Editor из InEditor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 15–18

```
17 Записывает в Editor значение InEditor
```

<a id="sym-79415"></a>

## UE::MLDeformer::FMLDeformerScopedEditor::FMLDeformerScopedEditor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerTestHelpers.cpp, строка 20 · function

```
UE::MLDeformer::FMLDeformerScopedEditor::FMLDeformerScopedEditor(UMLDeformerAsset * Asset)
```

AST · строки 20–23

```
22 Записывает в Editor значение FMLDeformerTestHelpers::OpenAssetEditor(Asset)
```

<a id="sym-79416"></a>

## UE::MLDeformer::FMLDeformerScopedEditor::FMLDeformerScopedEditor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerTestHelpers.cpp, строка 25 · function

```
UE::MLDeformer::FMLDeformerScopedEditor::FMLDeformerScopedEditor(const FString & AssetName)
```

AST · строки 25–28

```
27 Записывает в Editor значение FMLDeformerTestHelpers::OpenAssetEditor(AssetName)
```

<a id="sym-79417"></a>

## UE::MLDeformer::FMLDeformerScopedEditor::~FMLDeformerScopedEditor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerTestHelpers.cpp, строка 30 · function

```
UE::MLDeformer::FMLDeformerScopedEditor::~FMLDeformerScopedEditor()
```

AST · строки 30–36

```
32 Если (Editor && bCloseEditor)
34   Вызывает Editor->CloseWindow(EAssetEditorCloseReason::AssetEditorHostClosed)
```

<a id="sym-79418"></a>

## UE::MLDeformer::FMLDeformerScopedEditor::Get

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerTestHelpers.cpp, строка 38 · function

```
FMLDeformerEditorToolkit * UE::MLDeformer::FMLDeformerScopedEditor::Get() const
```

AST · строки 38–41

```
40 Возвращает Editor
```

<a id="sym-79419"></a>

## UE::MLDeformer::FMLDeformerScopedEditor::SetCloseEditor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerTestHelpers.cpp, строка 43 · function

```
void UE::MLDeformer::FMLDeformerScopedEditor::SetCloseEditor(bool bCloseOnDestroy)
```

Выполняет присваивание bCloseEditor из bCloseOnDestroy. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–46

```
45 Записывает в bCloseEditor значение bCloseOnDestroy
```

<a id="sym-79420"></a>

## UE::MLDeformer::FMLDeformerScopedEditor::IsValid

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerTestHelpers.cpp, строка 48 · function

```
bool UE::MLDeformer::FMLDeformerScopedEditor::IsValid() const
```

AST · строки 48–51

```
50 Возвращает (Editor != nullptr)
```

<a id="sym-79421"></a>

## UE::MLDeformer::FMLDeformerScopedEditor::operator ->

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerTestHelpers.cpp, строка 53 · function

```
FMLDeformerEditorToolkit * UE::MLDeformer::FMLDeformerScopedEditor::operator ->() const
```

AST · строки 53–56

```
55 Возвращает Editor
```

<a id="sym-79422"></a>

## UE::MLDeformer::FMLDeformerTestHelpers::OpenAssetEditor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerTestHelpers.cpp, строка 61 · function

```
FMLDeformerEditorToolkit * UE::MLDeformer::FMLDeformerTestHelpers::OpenAssetEditor(UMLDeformerAsset * Asset)
```

AST · строки 61–84

```
63 Если (Asset == nullptr)
65   Вызывает UE_LOGF(LogMLDeformer, Error, "Asset is a nullptr.")
66   Возвращает nullptr
69 Если (!GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Asset))
71   Вызывает UE_LOGF(LogMLDeformer, Error, "Failed to open the asset editor for ML Deformer asset '%ls'", *Asset->GetName())
72   Возвращает nullptr
76 Объявляет — FMLDeformerEditorToolkit* Editor = static_cast<FMLDeformerEditorToolkit*>(GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(Asset, true));
77 Если (Editor == nullptr)
79   Вызывает UE_LOGF(LogMLDeformer, Error, "Failed to open asset editor for ML Deformer asset %ls, as we couldn't find the editor.", *Asset->GetName())
80   Возвращает nullptr
83 Возвращает Editor
```

<a id="sym-79423"></a>

## UE::MLDeformer::FMLDeformerTestHelpers::OpenAssetEditor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerTestHelpers.cpp, строка 86 · function

```
FMLDeformerEditorToolkit * UE::MLDeformer::FMLDeformerTestHelpers::OpenAssetEditor(const FString & AssetName)
```

AST · строки 86–100

```
91 Объявляет — UObject* Object = StaticLoadObject(UMLDeformerAsset::StaticClass(), NULL, *AssetName);
92 Объявляет — UMLDeformerAsset* Asset = Cast<UMLDeformerAsset>(Object);
93 Если (Asset == nullptr)
95   Вызывает UE_LOGF(LogMLDeformer, Error, "Failed to load ML Deformer asset from '%ls'", *AssetName)
96   Возвращает nullptr
99 Возвращает OpenAssetEditor(Asset)
```

<a id="sym-79424"></a>

## UE::MLDeformer::FMLDeformerTestHelpers::PostModelPropertyChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerTestHelpers.cpp, строка 102 · function

```
bool UE::MLDeformer::FMLDeformerTestHelpers::PostModelPropertyChanged(UMLDeformerModel * Model,const FName PropertyName)
```

AST · строки 102–114

```
104 Объявляет — FProperty* Property = Model->GetClass()->FindPropertyByName(PropertyName);
105 Если (Property == nullptr)
107   Вызывает UE_LOGF(LogMLDeformer, Error, "Failed to find property '%ls' in class '%ls'", *PropertyName.ToString(), *Model->GetName())
108   Возвращает false
111 Объявляет — FPropertyChangedEvent Event(Property, EPropertyChangeType::ValueSet);
112 Вызывает Model->PostEditChangeProperty(Event)
113 Возвращает true
```

<a id="sym-79425"></a>

## UE::MLDeformer::FMLDeformerTimelineTabSummoner::FMLDeformerTimelineTabSummoner

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerTimelineTabSummoner.cpp, строка 23 · function

```
UE::MLDeformer::FMLDeformerTimelineTabSummoner::FMLDeformerTimelineTabSummoner(const TSharedRef<FMLDeformerEditorToolkit> & InEditor)
```

AST · строки 23–32

```
24 Инициализирует — : FWorkflowTabFactory(TabID, InEditor) , Editor(&InEditor.Get())
27 Записывает в bIsSingleton значение true
28 Записывает в TabLabel значение LOCTEXT("TimelineTabLabel", "Timeline")
29 Записывает в TabIcon значение FSlateIcon(FMLDeformerEditorStyle::Get().GetStyleSetName(), "MLDeformer.Timeline.TabIcon")
30 Записывает в ViewMenuDescription значение LOCTEXT("ViewMenu_Desc", "Timeline")
31 Записывает в ViewMenuTooltip значение LOCTEXT("ViewMenu_ToolTip", "Show the ML Deformer timeline.")
```

<a id="sym-79426"></a>

## UE::MLDeformer::FMLDeformerTimelineTabSummoner::CreateTabToolTipWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerTimelineTabSummoner.cpp, строка 34 · function

```
TSharedPtr<SToolTip> UE::MLDeformer::FMLDeformerTimelineTabSummoner::CreateTabToolTipWidget(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 34–41

```
36 Возвращает IDocumentation::Get()->CreateToolTip( LOCTEXT("TimelineTooltip", "The timeline widget that controls the offset in the training or test anim sequence."), NULL, TEXT("Shared/Editors/Persona"), TEXT("MLDeformerTimeline_Window"))
```

<a id="sym-79427"></a>

## UE::MLDeformer::FMLDeformerTimelineTabSummoner::CreateTabBody

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerTimelineTabSummoner.cpp, строка 43 · function

```
TSharedRef<SWidget> UE::MLDeformer::FMLDeformerTimelineTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 43–57

```
45 Объявляет — TSharedRef<SMLDeformerTimeline> TimeSlider = SNew(SMLDeformerTimeline, Editor);
47 Вызывает Editor->SetTimeSlider(TimeSlider)
49 Объявляет — TSharedRef<SHorizontalBox> Content = SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(EVerticalAlignment::VAlign_Top) [ TimeSlider ];
56 Возвращает Content
```

<a id="sym-79428"></a>

## UE::MLDeformer::FMLDeformerTimelineTabSummoner::FMLDeformerTimelineTabSummoner

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerTimelineTabSummoner.h, строка 19 · prototype

```
UE::MLDeformer::FMLDeformerTimelineTabSummoner::FMLDeformerTimelineTabSummoner(const TSharedRef<FMLDeformerEditorToolkit> & InEditor)
```

[Разбор связанной реализации](symbols-0080.md#sym-79425)

<a id="sym-79429"></a>

## UE::MLDeformer::FMLDeformerTimelineTabSummoner::CreateTabBody

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerTimelineTabSummoner.h, строка 20 · prototype

```
TSharedRef<SWidget> UE::MLDeformer::FMLDeformerTimelineTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79427)

<a id="sym-79430"></a>

## UE::MLDeformer::FMLDeformerTimelineTabSummoner::CreateTabToolTipWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerTimelineTabSummoner.h, строка 21 · prototype

```
TSharedPtr<SToolTip> UE::MLDeformer::FMLDeformerTimelineTabSummoner::CreateTabToolTipWidget(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79426)

<a id="sym-79431"></a>

## UMLDeformerTrainingModel::GetModel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerTrainingModel.cpp, строка 17 · function

```
UMLDeformerModel * UMLDeformerTrainingModel::GetModel() const
```

Возвращает результат EditorModel->GetModel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает EditorModel->GetModel()
```

<a id="sym-79432"></a>

## UMLDeformerTrainingModel::Init

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerTrainingModel.cpp, строка 22 · function

```
void UMLDeformerTrainingModel::Init(UE::MLDeformer::FMLDeformerEditorModel * InEditorModel)
```

AST · строки 22–26

```
24 Записывает в EditorModel значение InEditorModel
25 Вызывает ResetSampling()
```

<a id="sym-79433"></a>

## UMLDeformerTrainingModel::SetEditorModel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerTrainingModel.cpp, строка 28 · function

```
void UMLDeformerTrainingModel::SetEditorModel(UE::MLDeformer::FMLDeformerEditorModel * InModel)
```

Выполняет присваивание EditorModel из InModel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–31

```
30 Записывает в EditorModel значение InModel
```

<a id="sym-79434"></a>

## UMLDeformerTrainingModel::GetEditorModel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerTrainingModel.cpp, строка 33 · function

```
UE::MLDeformer::FMLDeformerEditorModel * UMLDeformerTrainingModel::GetEditorModel() const
```

AST · строки 33–36

```
35 Возвращает EditorModel
```

<a id="sym-79435"></a>

## UMLDeformerTrainingModel::GetNumberSampleTransforms

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerTrainingModel.cpp, строка 38 · function

```
int32 UMLDeformerTrainingModel::GetNumberSampleTransforms() const
```

AST · строки 38–41

```
40 Возвращает EditorModel->GetEditorInputInfo()->GetNumBones()
```

<a id="sym-79436"></a>

## UMLDeformerTrainingModel::GetNumberSampleCurves

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerTrainingModel.cpp, строка 43 · function

```
int32 UMLDeformerTrainingModel::GetNumberSampleCurves() const
```

AST · строки 43–46

```
45 Возвращает EditorModel->GetEditorInputInfo()->GetNumCurves()
```

<a id="sym-79437"></a>

## UMLDeformerTrainingModel::NumSamples

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerTrainingModel.cpp, строка 48 · function

```
int32 UMLDeformerTrainingModel::NumSamples() const
```

Возвращает результат EditorModel->GetNumFramesForTraining без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает EditorModel->GetNumFramesForTraining()
```

<a id="sym-79438"></a>

## UMLDeformerTrainingModel::ResetSampling

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerTrainingModel.cpp, строка 53 · function

```
void UMLDeformerTrainingModel::ResetSampling()
```

AST · строки 53–61

```
55 Вызывает NumTimesSampled.Reset()
56 Вызывает NumTimesSampled.AddZeroed(EditorModel->GetNumTrainingInputAnims())
57 Записывает в SampleAnimIndex значение 0
58 Вызывает MaskIndexPerSample.Reset()
59 Записывает в bFinishedSampling значение !FindNextAnimToSample(SampleAnimIndex)
60 Записывает в MaskNames значение GetTrainingInputAnimMasks()
```

<a id="sym-79439"></a>

## UMLDeformerTrainingModel::GetNumberSampleDeltas

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerTrainingModel.cpp, строка 63 · function

```
int32 UMLDeformerTrainingModel::GetNumberSampleDeltas() const
```

AST · строки 63–66

```
65 Возвращает EditorModel->GetEditorInputInfo()->GetNumBaseMeshVertices()
```

<a id="sym-79440"></a>

## UMLDeformerTrainingModel::SetNumFloatsPerCurve

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerTrainingModel.cpp, строка 68 · function

```
void UMLDeformerTrainingModel::SetNumFloatsPerCurve(int32 NumFloatsPerCurve)
```

AST · строки 68–79

```
70 Объявляет — const int32 NumAnims = EditorModel->GetNumTrainingInputAnims();
71 Цикл — for (int32 AnimIndex = 0; AnimIndex < NumAnims; ++AnimIndex)
73   Объявляет — UE::MLDeformer::FMLDeformerSampler* Sampler = EditorModel->GetSamplerForTrainingAnim(AnimIndex);
74   Если (Sampler)
76     Вызывает Sampler->SetNumFloatsPerCurve(NumFloatsPerCurve)
```

<a id="sym-79441"></a>

## UMLDeformerTrainingModel::GetTrainingInputAnimMasks

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerTrainingModel.cpp, строка 81 · function

```
TArray<FName> UMLDeformerTrainingModel::GetTrainingInputAnimMasks() const
```

AST · строки 81–105

```
83 Объявляет — TArray<FName> ValidMasks;
85 Вызывает ValidMasks.Add(DefaultMaskName)
87 Объявляет — const int32 NumAnims = EditorModel->GetNumTrainingInputAnims();
88 Цикл — for (int32 AnimIndex = 0; AnimIndex < NumAnims; ++AnimIndex)
90   Объявляет — const FMLDeformerTrainingInputAnim* Anim = EditorModel->GetTrainingInputAnim(AnimIndex);
91   Объявляет — const FName MaskName = Anim->GetVertexMask();
92   Если (MaskName.IsNone() || !Anim->IsEnabled())
94     Переходит к следующей итерации — continue;
97   Объявляет — TVertexAttributesConstRef<float> MaskData = EditorModel->FindVertexAttributes(MaskName);
98   Если (MaskData.IsValid())
100     Вызывает ValidMasks.Add(MaskName)
104 Возвращает MoveTemp(ValidMasks)
```

<a id="sym-79442"></a>

## UMLDeformerTrainingModel::GetTrainingInputAnimMaskData

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerTrainingModel.cpp, строка 107 · function

```
TArray<float> UMLDeformerTrainingModel::GetTrainingInputAnimMaskData(FName MaskName) const
```

AST · строки 107–156

```
109 Объявляет — TArray<float> PerVertexValues;
112 Объявляет — constexpr int32 LodIndex = 0;
113 Объявляет — const USkeletalMesh* SkeletalMesh = EditorModel->GetModel()->GetSkeletalMesh();
114 Объявляет — FMeshDescription* MeshDescription = SkeletalMesh->GetMeshDescription(LodIndex);
115 Объявляет — const TVertexAttributesConstRef<int32> ImportPointIndex = MeshDescription ? MeshDescription->VertexAttributes().GetAttributesRef<int32>(MeshAttribute::Vertex::ImportPointIndex) : TVertexAttributesConstRef<int32>();
117 Объявляет — const TVertexAttributesConstRef<float> MaskData = EditorModel->FindVertexAttributes(MaskName);
118 Если (MaskData.IsValid())
120   Объявляет — const int32 NumModelVerts = EditorModel->GetModel()->GetNumBaseMeshVerts();
121   Вызывает PerVertexValues.SetNumZeroed(NumModelVerts)
123   Если (ImportPointIndex.IsValid())
125     Вызывает check(ImportPointIndex.GetNumElements() == MaskData.GetNumElements())
126     Цикл — for (int32 Index = 0; Index < MaskData.GetNumElements(); ++Index)
128       Записывает в PerVertexValues[ImportPointIndex[Index]] значение MaskData.Get(Index)
131   Иначе
133     Вызывает check(PerVertexValues.Num() == MaskData.GetNumElements())
134     Цикл — for (int32 Index = 0; Index < MaskData.GetNumElements(); ++Index)
136       Записывает в PerVertexValues[Index] значение MaskData.Get(Index)
140 Иначе
142   Если (MaskName != DefaultMaskName)
144     Вызывает UE_LOGF(LogMLDeformer, Warning, "Failed to get vertex mask data for mask '%ls'. A fully painted mask will be used.", *MaskName.ToString())
147   Объявляет — const int32 NumModelVerts = EditorModel->GetModel()->GetNumBaseMeshVerts();
148   Вызывает PerVertexValues.SetNumUninitialized(NumModelVerts)
149   Цикл — for (int32 Index = 0; Index < PerVertexValues.Num(); ++Index)
151     Записывает в PerVertexValues[Index] значение 1.0f
155 Возвращает MoveTemp(PerVertexValues)
```

<a id="sym-79443"></a>

## UMLDeformerTrainingModel::GetMaskIndexForAnimIndex

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerTrainingModel.cpp, строка 158 · function

```
int32 UMLDeformerTrainingModel::GetMaskIndexForAnimIndex(int32 AnimIndex) const
```

AST · строки 158–174

```
160 Объявляет — const FMLDeformerTrainingInputAnim* Anim = EditorModel->GetTrainingInputAnim(AnimIndex);
161 Объявляет — const FName AnimMaskName = Anim->GetVertexMask();
162 Если (AnimMaskName.IsNone())
164   Возвращает 0
167 Объявляет — const int32 MaskIndex = MaskNames.Find(AnimMaskName);
168 Если (MaskIndex == INDEX_NONE)
170   Возвращает 0
173 Возвращает MaskIndex
```

<a id="sym-79444"></a>

## UMLDeformerTrainingModel::SetCurrentSampleIndex

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerTrainingModel.cpp, строка 176 · function

```
bool UMLDeformerTrainingModel::SetCurrentSampleIndex(int32 Index)
```

Возвращает результат NextSample без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–179

```
178 Возвращает NextSample()
```

<a id="sym-79445"></a>

## UMLDeformerTrainingModel::GetNeedsResampling

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerTrainingModel.cpp, строка 181 · function

```
bool UMLDeformerTrainingModel::GetNeedsResampling() const
```

Возвращает результат EditorModel->GetResamplingInputOutputsNeeded без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–184

```
183 Возвращает EditorModel->GetResamplingInputOutputsNeeded()
```

<a id="sym-79446"></a>

## UMLDeformerTrainingModel::SetNeedsResampling

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerTrainingModel.cpp, строка 186 · function

```
void UMLDeformerTrainingModel::SetNeedsResampling(bool bNeedsResampling)
```

Передаёт управление EditorModel->SetResamplingInputOutputsNeeded с аргументами bNeedsResampling. Сам вызов записан как отдельная инструкция.

AST · строки 186–189

```
188 Вызывает EditorModel->SetResamplingInputOutputsNeeded(bNeedsResampling)
```

<a id="sym-79447"></a>

## UMLDeformerTrainingModel::NextSample

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerTrainingModel.cpp, строка 191 · function

```
bool UMLDeformerTrainingModel::NextSample()
```

Возвращает результат SampleNextFrame без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–194

```
193 Возвращает SampleNextFrame()
```

<a id="sym-79448"></a>

## UMLDeformerTrainingModel::SampleNextFrame

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerTrainingModel.cpp, строка 196 · function

```
bool UMLDeformerTrainingModel::SampleNextFrame()
```

AST · строки 196–200

```
198 Вызывает UE_LOGF(LogMLDeformer, Warning, "Please override the SampleNextFrame method in your UMLDeformerTrainingModel inherited class.")
199 Возвращает false
```

<a id="sym-79449"></a>

## UMLDeformerTrainingModel::SetDeviceList

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerTrainingModel.cpp, строка 202 · function

```
void UMLDeformerTrainingModel::SetDeviceList(const TArray<FString> & DeviceNames,int32 PreferredDeviceIndex)
```

AST · строки 202–212

```
204 Объявляет — UMLDeformerModel* Model = EditorModel->GetModel();
205 Вызывает Model->SetTrainingDeviceList(DeviceNames)
207 Если (Model->GetTrainingDevice().IsEmpty() || !DeviceNames.Contains(Model->GetTrainingDevice()))
209   Вызывает check(DeviceNames.IsValidIndex(PreferredDeviceIndex))
210   Вызывает Model->SetTrainingDevice(DeviceNames[PreferredDeviceIndex])
```

<a id="sym-79450"></a>

## UE::MLDeformer::FMLDeformerVizSettingsDetails::FMLDeformerVizSettingsDetails

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerVizSettingsDetails.cpp, строка 43 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE::MLDeformer::FMLDeformerVizSettingsDetails::FMLDeformerVizSettingsDetails(const FMLDeformerVizSettingsDetails &)
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-79451"></a>

## UE::MLDeformer::FMLDeformerVizSettingsDetails::FMLDeformerVizSettingsDetails

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerVizSettingsDetails.cpp, строка 44 · prototype

```
UE::MLDeformer::FMLDeformerVizSettingsDetails::FMLDeformerVizSettingsDetails(FMLDeformerVizSettingsDetails &&)
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-79452"></a>

## UE::MLDeformer::FMLDeformerVizSettingsDetails::operator =

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerVizSettingsDetails.cpp, строка 45 · prototype

```
FMLDeformerVizSettingsDetails & UE::MLDeformer::FMLDeformerVizSettingsDetails::operator =(const FMLDeformerVizSettingsDetails &)
```

Явное объявление · строки 45–45

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-79453"></a>

## UE::MLDeformer::FMLDeformerVizSettingsDetails::operator =

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerVizSettingsDetails.cpp, строка 46 · prototype

```
FMLDeformerVizSettingsDetails & UE::MLDeformer::FMLDeformerVizSettingsDetails::operator =(FMLDeformerVizSettingsDetails &&)
```

Явное объявление · строки 46–46

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-79454"></a>

## UE::MLDeformer::FMLDeformerVizSettingsDetails::UpdateMemberPointers

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerVizSettingsDetails.cpp, строка 50 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool UE::MLDeformer::FMLDeformerVizSettingsDetails::UpdateMemberPointers(const TArray<TWeakObjectPtr<UObject>> & Objects)
```

AST · строки 50–65

```
52 Записывает в Model значение nullptr
53 Записывает в VizSettings значение nullptr
54 Записывает в EditorModel значение nullptr
56 Если (Objects.Num() == 1)
58   Объявляет — FMLDeformerEditorModule& EditorModule = FModuleManager::LoadModuleChecked<FMLDeformerEditorModule>("MLDeformerFrameworkEditor");
59   Записывает в VizSettings значение Cast<UMLDeformerVizSettings>(Objects[0])
60   Записывает в Model значение VizSettings ? Cast<UMLDeformerModel>(VizSettings->GetOuter()) : nullptr
61   Записывает в EditorModel значение Model ? EditorModule.GetModelRegistry().GetEditorModel(Model) : nullptr
64 Возвращает (Model != nullptr && VizSettings != nullptr && EditorModel != nullptr)
```

<a id="sym-79455"></a>

## UE::MLDeformer::FMLDeformerVizSettingsDetails::CreateCategories

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerVizSettingsDetails.cpp, строка 67 · function

```
void UE::MLDeformer::FMLDeformerVizSettingsDetails::CreateCategories()
```

AST · строки 67–74

```
69 Записывает в SharedCategoryBuilder значение &DetailLayoutBuilder->EditCategory("Shared Settings", FText::GetEmpty(), ECategoryPriority::Important)
70 Записывает в TestAssetsCategory значение &DetailLayoutBuilder->EditCategory("Test Assets", FText::GetEmpty(), ECategoryPriority::Important)
71 Записывает в LiveSettingsCategory значение &DetailLayoutBuilder->EditCategory("Live Settings", FText::GetEmpty(), ECategoryPriority::Important)
72 Записывает в TrainingMeshesCategoryBuilder значение &DetailLayoutBuilder->EditCategory("Training Meshes", FText::GetEmpty(), ECategoryPriority::Important)
73 Записывает в StatsCategoryBuilder значение &DetailLayoutBuilder->EditCategory("Statistics", FText::GetEmpty(), ECategoryPriority::Default)
```

<a id="sym-79456"></a>

## UE::MLDeformer::FMLDeformerVizSettingsDetails::CustomizeDetails

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerVizSettingsDetails.cpp, строка 76 · function

```
void UE::MLDeformer::FMLDeformerVizSettingsDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 76–236

```
78 Записывает в DetailLayoutBuilder значение &DetailBuilder
80 Вызывает PerformanceMetricFormat.SetMaximumFractionalDigits(0)
81 Вызывает PerformanceMetricFormat.SetMinimumFractionalDigits(0)
82 Вызывает MemUsageMetricFormat.SetMaximumFractionalDigits(2)
85 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
86 Вызывает DetailLayoutBuilder->GetObjectsBeingCustomized(Objects)
87 Если (!UpdateMemberPointers(Objects))
89   Завершает вызов без значения
93 Вызывает CreateCategories()
95 Объявляет — const bool bShowTrainingData = VizSettings ? (VizSettings->GetVisualizationMode() == EMLDeformerVizMode::TrainingData) : true;
96 Объявляет — const bool bShowTestData = VizSettings ? (VizSettings->GetVisualizationMode() == EMLDeformerVizMode::TestData) : true;
99 Вызывает SharedCategoryBuilder->AddProperty(UMLDeformerVizSettings::GetDrawLabelsPropertyName(), UMLDeformerVizSettings::StaticClass())
100 Вызывает SharedCategoryBuilder->AddProperty(UMLDeformerVizSettings::GetLabelHeightPropertyName(), UMLDeformerVizSettings::StaticClass())
101 Вызывает SharedCategoryBuilder->AddProperty(UMLDeformerVizSettings::GetLabelScalePropertyName(), UMLDeformerVizSettings::StaticClass())
102 Вызывает SharedCategoryBuilder->AddProperty(UMLDeformerVizSettings::GetMeshSpacingPropertyName(), UMLDeformerVizSettings::StaticClass())
105 Вызывает TestAssetsCategory->SetCategoryVisibility(bShowTestData)
107 Объявляет — IDetailPropertyRow& TestAnimRow = TestAssetsCategory->AddProperty(UMLDeformerVizSettings::GetTestAnimSequencePropertyName(), UMLDeformerVizSettings::StaticClass());
108 Операция — TestAnimRow.CustomWidget() .NameContent() [ TestAnimRow.GetPropertyHandle()->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SObjectPropertyEntryBox) .PropertyHandle(TestAnimRow.GetPropertyHandle()) .AllowedClass(UAnimSequence::StaticClass()) .ObjectPath( (VizSettings && VizSettings->GetTestAnimSequence() )? VizSettings->GetTestAnimSequence()->GetPathName() : FString()) .ThumbnailPool(DetailBuilder.GetThumbnailPool()) .OnShouldFilterAsset( this, &FMLDeformerVizSettingsDetails::FilterAnimSequences, Model->GetSkeletalMesh() ? Model->GetSkeletalMesh()->GetSkeleton() : nullptr ) ]
127 Вызывает AddTestSequenceErrors()
129 Объявляет — const FText AnimErrorText = EditorModel->GetIncompatibleSkeletonErrorText(Model->GetSkeletalMesh(), VizSettings->GetTestAnimSequence());
130 Объявляет — FDetailWidgetRow& AnimErrorRow = TestAssetsCategory->AddCustomRow(FText::FromString("AnimSkeletonMisMatchError")) .Visibility(!AnimErrorText.IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed) .WholeRowContent() [ SNew(SBox) .Padding(FMargin(0.0f, 4.0f)) [ SNew(SWarningOrErrorBox) .MessageStyle(EMessageStyle::Warning) .Message(AnimErrorText) ] ];
143 Объявляет — FIsResetToDefaultVisible IsResetVisible = FIsResetToDefaultVisible::CreateSP(this, &FMLDeformerVizSettingsDetails::IsResetToDefaultDeformerGraphVisible);
144 Объявляет — FResetToDefaultHandler ResetHandler = FResetToDefaultHandler::CreateSP(this, &FMLDeformerVizSettingsDetails::OnResetToDefaultDeformerGraph);
145 Объявляет — FResetToDefaultOverride ResetOverride = FResetToDefaultOverride::Create(IsResetVisible, ResetHandler);
146 Вызывает TestAssetsCategory->AddProperty(UMLDeformerVizSettings::GetDeformerGraphPropertyName(), UMLDeformerVizSettings::StaticClass()).OverrideResetToDefault(ResetOverride)
148 Вызывает AddDeformerGraphErrors()
151 Объявляет — UObject* Graph = nullptr;
152 Объявляет — TSharedRef<IPropertyHandle> DeformerGraphProperty = DetailBuilder.GetProperty(UMLDeformerVizSettings::GetDeformerGraphPropertyName(), UMLDeformerVizSettings::StaticClass());
153 Если (DeformerGraphProperty->GetValue(Graph) == FPropertyAccess::Result::Success)
155   Объявляет — const bool bShowError = (Graph == nullptr) && !Model->GetDefaultDeformerGraphAssetPath().IsEmpty();
156   Объявляет — FDetailWidgetRow& GraphErrorRow = TestAssetsCategory->AddCustomRow(FText::FromString("GraphError")) .Visibility(bShowError ? EVisibility::Visible : EVisibility::Collapsed) .WholeRowContent() [ SNew(SBox) .Padding(FMargin(0.0f, 4.0f)) [ SNew(SWarningOrErrorBox) .MessageStyle(EMessageStyle::Warning) .Message(LOCTEXT("GraphErrorText", "This model requires a deformer graph.\nWithout it linear skinning is used.")) ] ];
170 Вызывает AddGroundTruth()
172 Объявляет — IDetailPropertyRow& CompareAssetRow = TestAssetsCategory->AddProperty(UMLDeformerVizSettings::GetCompareActorsPropertyName(), UMLDeformerVizSettings::StaticClass()) .ShouldAutoExpand(true);
175 Вызывает LiveSettingsCategory->SetCategoryVisibility(bShowTestData)
176 Вызывает LiveSettingsCategory->AddProperty(UMLDeformerVizSettings::GetWeightPropertyName(), UMLDeformerVizSettings::StaticClass())
177 Вызывает LiveSettingsCategory->AddProperty(UMLDeformerVizSettings::GetAnimPlaySpeedPropertyName(), UMLDeformerVizSettings::StaticClass())
178 Вызывает LiveSettingsCategory->AddProperty(UMLDeformerVizSettings::GetTestingFrameNumberPropertyName(), UMLDeformerVizSettings::StaticClass())
180 Объявляет — IDetailGroup& HeatMapGroup = LiveSettingsCategory->AddGroup("HeatMap", LOCTEXT("HeatMap", "Heat Map"), false, true);
181 Вызывает HeatMapGroup.AddPropertyRow(DetailBuilder.GetProperty(UMLDeformerVizSettings::GetShowHeatMapPropertyName(), UMLDeformerVizSettings::StaticClass()))
182 Вызывает HeatMapGroup.AddPropertyRow(DetailBuilder.GetProperty(UMLDeformerVizSettings::GetHeatMapModePropertyName(), UMLDeformerVizSettings::StaticClass()))
183 Вызывает HeatMapGroup.AddPropertyRow(DetailBuilder.GetProperty(UMLDeformerVizSettings::GetHeatMapMaxPropertyName(), UMLDeformerVizSettings::StaticClass()))
184 Вызывает HeatMapGroup.AddPropertyRow(DetailBuilder.GetProperty(UMLDeformerVizSettings::GetGroundTruthLerpPropertyName(), UMLDeformerVizSettings::StaticClass()))
186 Вызывает AddAdditionalSettings()
189 Объявляет — IDetailGroup& DebuggingGroup = LiveSettingsCategory->AddGroup("Debugging", LOCTEXT("DebuggingLabel", "Debugging"), false, true);
190 Объявляет — FDetailWidgetRow& DebuggingRow = DebuggingGroup.HeaderRow();
191 Записывает в DebuggingRow.NameContent().Widget значение SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(FText::FromName(DebuggingGroup.GetGroupName()))
195 Записывает в DebuggingRow.ValueContent().Widget значение SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text_Lambda ( [this]() { FMLDeformerEditorToolkit* Editor = EditorModel->GetEditor(); if (Editor && IsValid(Editor->GetDebugActor())) { return LOCTEXT("DebuggingActiveText", "Debugging Active"); } return GEditor->GetPIEViewport() ? LOCTEXT("DebuggingPIEActiveText", "PIE Active") : FText(); } ) .ColorAndOpacity_Lambda ( [this]() { return GEditor->GetPIEViewport() ? FSlateColor(FColor::Green) : FSlateColor::UseForeground(); } )
218 Вызывает DebuggingGroup.AddPropertyRow(DetailBuilder.GetProperty(UMLDeformerVizSettings::GetDrawDebugActorBoundsPropertyName(), UMLDeformerVizSettings::StaticClass()))
219 Вызывает DebuggingGroup.AddPropertyRow(DetailBuilder.GetProperty(UMLDeformerVizSettings::GetDebugBoundsColorPropertyName(), UMLDeformerVizSettings::StaticClass()))
222 Объявляет — IDetailGroup& VisGroup = LiveSettingsCategory->AddGroup("Visibility", LOCTEXT("VisibilityLabel", "Visibility"), false, true);
223 Вызывает VisGroup.AddPropertyRow(DetailBuilder.GetProperty(UMLDeformerVizSettings::GetDrawLinearSkinnedActorPropertyName(), UMLDeformerVizSettings::StaticClass()))
224 Вызывает VisGroup.AddPropertyRow(DetailBuilder.GetProperty(UMLDeformerVizSettings::GetDrawMLDeformedActorPropertyName(), UMLDeformerVizSettings::StaticClass()))
225 Вызывает VisGroup.AddPropertyRow(DetailBuilder.GetProperty(UMLDeformerVizSettings::GetDrawGroundTruthActorPropertyName(), UMLDeformerVizSettings::StaticClass())) .Visibility(VizSettings->HasTestGroundTruth() ? EVisibility::Visible : EVisibility::Collapsed)
227 Вызывает VisGroup.AddPropertyRow(DetailBuilder.GetProperty(UMLDeformerVizSettings::GetDrawMLCompareActorsPropertyName(), UMLDeformerVizSettings::StaticClass())) .Visibility(!VizSettings->GetCompareActors().IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed)
230 Вызывает TrainingMeshesCategoryBuilder->SetCategoryVisibility(bShowTrainingData)
231 Вызывает TrainingMeshesCategoryBuilder->AddProperty(UMLDeformerVizSettings::GetTrainingFrameNumberPropertyName(), UMLDeformerVizSettings::StaticClass())
232 Вызывает TrainingMeshesCategoryBuilder->AddProperty(UMLDeformerVizSettings::GetDrawVertexDeltasPropertyName(), UMLDeformerVizSettings::StaticClass())
233 Вызывает TrainingMeshesCategoryBuilder->AddProperty(UMLDeformerVizSettings::GetXRayDeltasPropertyName(), UMLDeformerVizSettings::StaticClass())
235 Вызывает AddStatistics()
```

<a id="sym-79457"></a>

## UE::MLDeformer::FMLDeformerVizSettingsDetails::CustomizeDetails::__anon1f1240340102

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerVizSettingsDetails.cpp, строка 201 · function

```
UE::MLDeformer::FMLDeformerVizSettingsDetails::CustomizeDetails::__anon1f1240340102()
```

Лямбда AST · строки 201–209

```
200 Захват лямбды — [this]
202 Объявляет — FMLDeformerEditorToolkit* Editor = EditorModel->GetEditor();
203 Если (Editor && IsValid(Editor->GetDebugActor()))
205   Возвращает LOCTEXT("DebuggingActiveText", "Debugging Active")
208 Возвращает GEditor->GetPIEViewport() ? LOCTEXT("DebuggingPIEActiveText", "PIE Active") : FText()
```

<a id="sym-79458"></a>

## UE::MLDeformer::FMLDeformerVizSettingsDetails::CustomizeDetails::__anon1f1240340202

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerVizSettingsDetails.cpp, строка 214 · function

```
UE::MLDeformer::FMLDeformerVizSettingsDetails::CustomizeDetails::__anon1f1240340202()
```

Лямбда AST · строки 214–216

```
213 Захват лямбды — [this]
215 Возвращает GEditor->GetPIEViewport() ? FSlateColor(FColor::Green) : FSlateColor::UseForeground()
```

<a id="sym-79459"></a>

## UE::MLDeformer::FMLDeformerVizSettingsDetails::FilterAnimSequences

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerVizSettingsDetails.cpp, строка 238 · function

```
bool UE::MLDeformer::FMLDeformerVizSettingsDetails::FilterAnimSequences(const FAssetData & AssetData,USkeleton * Skeleton)
```

AST · строки 238–246

```
240 Если (Skeleton && Skeleton->IsCompatibleForEditor(AssetData))
242   Возвращает false
245 Возвращает true
```

<a id="sym-79460"></a>

## UE::MLDeformer::FMLDeformerVizSettingsDetails::OnResetToDefaultDeformerGraph

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerVizSettingsDetails.cpp, строка 248 · function

```
void UE::MLDeformer::FMLDeformerVizSettingsDetails::OnResetToDefaultDeformerGraph(TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 248–255

```
250 Если (EditorModel)
252   Объявляет — UMeshDeformer* MeshDeformer = EditorModel->LoadDefaultDeformerGraph();
253   Вызывает PropertyHandle->SetValue(MeshDeformer)
```

<a id="sym-79461"></a>

## UE::MLDeformer::FMLDeformerVizSettingsDetails::IsResetToDefaultDeformerGraphVisible

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerVizSettingsDetails.cpp, строка 257 · function

```
bool UE::MLDeformer::FMLDeformerVizSettingsDetails::IsResetToDefaultDeformerGraphVisible(TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 257–277

```
259 Объявляет — UObject* CurrentGraph = nullptr;
260 Вызывает PropertyHandle->GetValue(CurrentGraph)
261 Если (CurrentGraph == nullptr)
263   Объявляет — const FString DefaultPath = Model->GetDefaultDeformerGraphAssetPath();
264   Возвращает !DefaultPath.IsEmpty()
267 Если (EditorModel)
270   Объявляет — const FAssetData CurrentGraphAssetData(CurrentGraph);
271   Объявляет — const FString CurrentPath = CurrentGraphAssetData.GetObjectPathString();
272   Объявляет — const FString DefaultPath = Model->GetDefaultDeformerGraphAssetPath();
273   Возвращает (DefaultPath != CurrentPath)
276 Возвращает false
```

<a id="sym-79462"></a>

## UE::MLDeformer::FMLDeformerVizSettingsDetails::AddStatsPerfRow

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerVizSettingsDetails.cpp, строка 279 · function

```
void UE::MLDeformer::FMLDeformerVizSettingsDetails::AddStatsPerfRow(IDetailGroup & Group,const FText & Label,const FMLDeformerEditorModel * InEditorModel,const FNumberFormattingOptions & Format,bool bHighlight,TFunctionRef<int32 (const FMLDeformerEditorModel *)> GetCyclesFunction)
```

AST · строки 279–305

```
281 Объявляет — const FLinearColor HighlightColor = FMLDeformerEditorStyle::Get().GetColor("MLDeformer.Statistics.Performance");
283 Операция — Group.AddWidgetRow() .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(Label) ] .ValueContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .ColorAndOpacity(bHighlight ? HighlightColor : FSlateColor::UseForeground()) .Text_Lambda ( [EditorModel=InEditorModel, Format=Format, GetCyclesFunction]() { const int32 Cycles = GetCyclesFunction(EditorModel); const float MilliSeconds = FPlatformTime::ToMilliseconds(Cycles); return FText::Format(LOCTEXT("PerfTimeValue", "{0} \u00B5s"), FText::AsNumber(MilliSeconds * 1000.0f, &Format)); } ) ]
```

<a id="sym-79463"></a>

## UE::MLDeformer::FMLDeformerVizSettingsDetails::AddStatsPerfRow::__anon1f1240340302

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerVizSettingsDetails.cpp, строка 298 · function

```
UE::MLDeformer::FMLDeformerVizSettingsDetails::AddStatsPerfRow::__anon1f1240340302()
```

Лямбда AST · строки 298–302

```
297 Захват лямбды — [EditorModel=InEditorModel, Format=Format, GetCyclesFunction]
299 Объявляет — const int32 Cycles = GetCyclesFunction(EditorModel);
300 Объявляет — const float MilliSeconds = FPlatformTime::ToMilliseconds(Cycles);
301 Возвращает FText::Format(LOCTEXT("PerfTimeValue", "{0} \u00B5s"), FText::AsNumber(MilliSeconds * 1000.0f, &Format))
```

<a id="sym-79464"></a>

## UE::MLDeformer::FMLDeformerVizSettingsDetails::AddStatistics

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerVizSettingsDetails.cpp, строка 307 · function

```
void UE::MLDeformer::FMLDeformerVizSettingsDetails::AddStatistics()
```

AST · строки 307–423

```
309 Объявляет — const FLinearColor HighlightColor = FMLDeformerEditorStyle::Get().GetColor("MLDeformer.Statistics.Performance");
312 Записывает в StatsPerformanceGroup значение &StatsCategoryBuilder->AddGroup("CPU Performance", LOCTEXT("CPUPerformanceLabel", "CPU Performance"), false, true)
313 Записывает в StatsMemUsageGroup значение &StatsCategoryBuilder->AddGroup("Estimated Memory Usage", LOCTEXT("MemoryUsageLabel", "Estimated Memory Usage"), false, true)
314 Записывает в StatsAssetSizeGroup значение &StatsCategoryBuilder->AddGroup("Estimated Asset Sizes", LOCTEXT("AssetSize", "Estimated Asset Sizes"), false, true)
316 Вызывает AddStatsPerfRow(*StatsPerformanceGroup, LOCTEXT("AvgTickTimeLabel", "Avg Time"), EditorModel, PerformanceMetricFormat, true, [](const FMLDeformerEditorModel* EditorModelPtr) { UMLDeformerComponent* MLDeformerComponent = EditorModelPtr->FindMLDeformerComponent(ActorID_Test_MLDeformed); return MLDeformerComponent ? MLDeformerComponent->GetTickPerfCounter().GetCyclesAverage() : 0; })
323 Вызывает AddStatsPerfRow(*StatsPerformanceGroup, LOCTEXT("MinTickTimeLabel", "Min Time"), EditorModel, PerformanceMetricFormat, false, [](const FMLDeformerEditorModel* EditorModelPtr) { UMLDeformerComponent* MLDeformerComponent = EditorModelPtr->FindMLDeformerComponent(ActorID_Test_MLDeformed); return MLDeformerComponent ? MLDeformerComponent->GetTickPerfCounter().GetCyclesMin() : 0; })
330 Вызывает AddStatsPerfRow(*StatsPerformanceGroup, LOCTEXT("MaxTickTimeLabel", "Max Time"), EditorModel, PerformanceMetricFormat, false, [](const FMLDeformerEditorModel* EditorModelPtr) { UMLDeformerComponent* MLDeformerComponent = EditorModelPtr->FindMLDeformerComponent(ActorID_Test_MLDeformed); return MLDeformerComponent ? MLDeformerComponent->GetTickPerfCounter().GetCyclesMax() : 0; })
337 Операция — StatsMemUsageGroup->AddWidgetRow() .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("MainMemoryLabel", "Main Memory")) ] .ValueContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .ColorAndOpacity(HighlightColor) .Text_Lambda ( [this] { const uint64 TotalBytes = Model->GetMainMemUsageInBytes(); return FText::Format(LOCTEXT("MainMemoryValue", "{0} mb"), FText::AsNumber(TotalBytes / static_cast<float>(1024*1024), &MemUsageMetricFormat)); } ) ]
359 Операция — StatsMemUsageGroup->AddWidgetRow() .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("GPUMemoryLabel", "GPU Memory")) ] .ValueContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .ColorAndOpacity(HighlightColor) .Text_Lambda ( [this] { const uint64 TotalBytes = Model->GetGPUMemUsageInBytes(); return FText::Format(LOCTEXT("GPUMemoryValue", "{0} mb"), FText::AsNumber(TotalBytes / static_cast<float>(1024*1024), &MemUsageMetricFormat)); } ) ]
381 Операция — StatsAssetSizeGroup->AddWidgetRow() .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("CookedAssetSizeLabel", "Cooked")) ] .ValueContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .ColorAndOpacity(HighlightColor) .Text_Lambda ( [this] { const uint64 TotalBytes = Model->GetCookedAssetSizeInBytes(); return FText::Format(LOCTEXT("CookedAssetSizeInBytesValue", "{0} mb"), FText::AsNumber(TotalBytes / static_cast<float>(1024*1024), &MemUsageMetricFormat)); } ) ]
403 Операция — StatsAssetSizeGroup->AddWidgetRow() .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("EditorAssetSizeLabel", "Uncooked")) ] .ValueContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text_Lambda ( [this] { const uint64 TotalBytes = Model->GetEditorAssetSizeInBytes(); return FText::Format(LOCTEXT("EditorAssetSizeInBytesValue", "{0} mb"), FText::AsNumber(TotalBytes / static_cast<float>(1024*1024), &MemUsageMetricFormat)); } ) ]
```

<a id="sym-79465"></a>

## UE::MLDeformer::FMLDeformerVizSettingsDetails::AddStatistics::__anon1f1240340402

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerVizSettingsDetails.cpp, строка 318 · function

```
UE::MLDeformer::FMLDeformerVizSettingsDetails::AddStatistics::__anon1f1240340402(const FMLDeformerEditorModel* EditorModelPtr)
```

Лямбда AST · строки 318–321

```
317 Захват лямбды — []
319 Объявляет — UMLDeformerComponent* MLDeformerComponent = EditorModelPtr->FindMLDeformerComponent(ActorID_Test_MLDeformed);
320 Возвращает MLDeformerComponent ? MLDeformerComponent->GetTickPerfCounter().GetCyclesAverage() : 0
```

<a id="sym-79466"></a>

## UE::MLDeformer::FMLDeformerVizSettingsDetails::AddStatistics::__anon1f1240340502

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerVizSettingsDetails.cpp, строка 325 · function

```
UE::MLDeformer::FMLDeformerVizSettingsDetails::AddStatistics::__anon1f1240340502(const FMLDeformerEditorModel* EditorModelPtr)
```

Лямбда AST · строки 325–328

```
324 Захват лямбды — []
326 Объявляет — UMLDeformerComponent* MLDeformerComponent = EditorModelPtr->FindMLDeformerComponent(ActorID_Test_MLDeformed);
327 Возвращает MLDeformerComponent ? MLDeformerComponent->GetTickPerfCounter().GetCyclesMin() : 0
```

<a id="sym-79467"></a>

## UE::MLDeformer::FMLDeformerVizSettingsDetails::AddStatistics::__anon1f1240340602

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerVizSettingsDetails.cpp, строка 332 · function

```
UE::MLDeformer::FMLDeformerVizSettingsDetails::AddStatistics::__anon1f1240340602(const FMLDeformerEditorModel* EditorModelPtr)
```

Лямбда AST · строки 332–335

```
331 Захват лямбды — []
333 Объявляет — UMLDeformerComponent* MLDeformerComponent = EditorModelPtr->FindMLDeformerComponent(ActorID_Test_MLDeformed);
334 Возвращает MLDeformerComponent ? MLDeformerComponent->GetTickPerfCounter().GetCyclesMax() : 0
```

<a id="sym-79468"></a>

## UE::MLDeformer::FMLDeformerVizSettingsDetails::AddStatistics::__anon1f1240340702

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerVizSettingsDetails.cpp, строка 352 · function

```
UE::MLDeformer::FMLDeformerVizSettingsDetails::AddStatistics::__anon1f1240340702
```

Лямбда AST · строки 352–355

```
351 Захват лямбды — [this]
353 Объявляет — const uint64 TotalBytes = Model->GetMainMemUsageInBytes();
354 Возвращает FText::Format(LOCTEXT("MainMemoryValue", "{0} mb"), FText::AsNumber(TotalBytes / static_cast<float>(1024*1024), &MemUsageMetricFormat))
```

<a id="sym-79469"></a>

## UE::MLDeformer::FMLDeformerVizSettingsDetails::AddStatistics::__anon1f1240340802

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerVizSettingsDetails.cpp, строка 374 · function

```
UE::MLDeformer::FMLDeformerVizSettingsDetails::AddStatistics::__anon1f1240340802
```

Лямбда AST · строки 374–377

```
373 Захват лямбды — [this]
375 Объявляет — const uint64 TotalBytes = Model->GetGPUMemUsageInBytes();
376 Возвращает FText::Format(LOCTEXT("GPUMemoryValue", "{0} mb"), FText::AsNumber(TotalBytes / static_cast<float>(1024*1024), &MemUsageMetricFormat))
```

<a id="sym-79470"></a>

## UE::MLDeformer::FMLDeformerVizSettingsDetails::AddStatistics::__anon1f1240340902

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerVizSettingsDetails.cpp, строка 396 · function

```
UE::MLDeformer::FMLDeformerVizSettingsDetails::AddStatistics::__anon1f1240340902
```

Лямбда AST · строки 396–399

```
395 Захват лямбды — [this]
397 Объявляет — const uint64 TotalBytes = Model->GetCookedAssetSizeInBytes();
398 Возвращает FText::Format(LOCTEXT("CookedAssetSizeInBytesValue", "{0} mb"), FText::AsNumber(TotalBytes / static_cast<float>(1024*1024), &MemUsageMetricFormat))
```

<a id="sym-79471"></a>

## UE::MLDeformer::FMLDeformerVizSettingsDetails::AddStatistics::__anon1f1240340a02

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerVizSettingsDetails.cpp, строка 417 · function

```
UE::MLDeformer::FMLDeformerVizSettingsDetails::AddStatistics::__anon1f1240340a02
```

Лямбда AST · строки 417–420

```
416 Захват лямбды — [this]
418 Объявляет — const uint64 TotalBytes = Model->GetEditorAssetSizeInBytes();
419 Возвращает FText::Format(LOCTEXT("EditorAssetSizeInBytesValue", "{0} mb"), FText::AsNumber(TotalBytes / static_cast<float>(1024*1024), &MemUsageMetricFormat))
```

<a id="sym-79472"></a>

## UE::MLDeformer::FMLDeformerVizSettingsTabSummoner::FMLDeformerVizSettingsTabSummoner

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerVizSettingsTabSummoner.cpp, строка 18 · function

```
UE::MLDeformer::FMLDeformerVizSettingsTabSummoner::FMLDeformerVizSettingsTabSummoner(const TSharedRef<FMLDeformerEditorToolkit> & InEditor)
```

AST · строки 18–37

```
19 Инициализирует — : FWorkflowTabFactory(TabID, InEditor) , Editor(InEditor)
22 Записывает в bIsSingleton значение true
24 Записывает в TabLabel значение LOCTEXT("VizSettingsTabLabel", "Visualization")
25 Записывает в TabIcon значение FSlateIcon(FMLDeformerEditorStyle::Get().GetStyleSetName(), "MLDeformer.VizSettings.TabIcon")
26 Записывает в ViewMenuDescription значение LOCTEXT("ViewMenu_Desc", "Visualization Settings")
27 Записывает в ViewMenuTooltip значение LOCTEXT("ViewMenu_ToolTip", "Show the ML Deformer Debug Visualization Settings")
30 Объявляет — FDetailsViewArgs DetailsViewArgs;
31 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
32 Записывает в DetailsViewArgs.bHideSelectionTip значение true
34 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
35 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
36 Вызывает Editor.Pin()->SetVizSettingsDetailsView(DetailsView)
```

<a id="sym-79473"></a>

## UE::MLDeformer::FMLDeformerVizSettingsTabSummoner::CreateTabToolTipWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerVizSettingsTabSummoner.cpp, строка 39 · function

```
TSharedPtr<SToolTip> UE::MLDeformer::FMLDeformerVizSettingsTabSummoner::CreateTabToolTipWidget(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 39–46

```
41 Возвращает IDocumentation::Get()->CreateToolTip( LOCTEXT("VizSettingsTooltip", "The visualization settings for the ML Deformer."), nullptr, TEXT("Shared/Editors/Persona"), TEXT("MLDeformerVizSettings_Window"))
```

<a id="sym-79474"></a>

## UE::MLDeformer::FMLDeformerVizSettingsTabSummoner::CreateTabBody

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerVizSettingsTabSummoner.cpp, строка 48 · function

```
TSharedRef<SWidget> UE::MLDeformer::FMLDeformerVizSettingsTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 48–63

```
50 Объявляет — TSharedRef<SVerticalBox> Content = SNew(SVerticalBox);
51 Операция — Content->AddSlot() .FillHeight(1.0f) [ DetailsView.ToSharedRef() ]
58 Объявляет — UMLDeformerVizSettings* VizSettings = Editor.Pin()->GetActiveModel() ? Editor.Pin()->GetActiveModel()->GetModel()->GetVizSettings() : nullptr;
59 Вызывает Editor.Pin()->GetVizSettingsDetailsView()->OnFinishedChangingProperties().AddSP(Editor.Pin().ToSharedRef(), &FMLDeformerEditorToolkit::OnFinishedChangingDetails)
60 Вызывает Editor.Pin()->GetVizSettingsDetailsView()->SetObject(VizSettings)
62 Возвращает Content
```

<a id="sym-79475"></a>

## UE::MLDeformer::FMLDeformerVizSettingsTabSummoner::FMLDeformerVizSettingsTabSummoner

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerVizSettingsTabSummoner.h, строка 19 · prototype

```
UE::MLDeformer::FMLDeformerVizSettingsTabSummoner::FMLDeformerVizSettingsTabSummoner(const TSharedRef<FMLDeformerEditorToolkit> & InEditor)
```

[Разбор связанной реализации](symbols-0080.md#sym-79472)

<a id="sym-79476"></a>

## UE::MLDeformer::FMLDeformerVizSettingsTabSummoner::CreateTabBody

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerVizSettingsTabSummoner.h, строка 20 · prototype

```
TSharedRef<SWidget> UE::MLDeformer::FMLDeformerVizSettingsTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79474)

<a id="sym-79477"></a>

## UE::MLDeformer::FMLDeformerVizSettingsTabSummoner::CreateTabToolTipWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerVizSettingsTabSummoner.h, строка 21 · prototype

```
TSharedPtr<SToolTip> UE::MLDeformer::FMLDeformerVizSettingsTabSummoner::CreateTabToolTipWidget(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79473)

<a id="sym-79478"></a>

## UE::MLDeformer::FMLDeformerBonePickerTreeElement::MakeTreeRowWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerBonePickerDialog.cpp, строка 12 · function

```
TSharedRef<ITableRow> UE::MLDeformer::FMLDeformerBonePickerTreeElement::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,TSharedRef<FMLDeformerBonePickerTreeElement> InTreeElement,TSharedPtr<SMLDeformerBonePickerTreeWidget> InTreeWidget)
```

Возвращает результат SNew с аргументами SMLDeformerBonePickerTreeRowWidget, InOwnerTable, InTreeElement, InTreeWidget. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает SNew(SMLDeformerBonePickerTreeRowWidget, InOwnerTable, InTreeElement, InTreeWidget)
```

<a id="sym-79479"></a>

## UE::MLDeformer::SMLDeformerBonePickerTreeWidget::Construct

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerBonePickerDialog.cpp, строка 17 · function

```
void UE::MLDeformer::SMLDeformerBonePickerTreeWidget::Construct(const FArguments & InArgs)
```

AST · строки 17–31

```
19 Записывает в PickerWidget значение InArgs._PickerWidget
21 Объявляет — STreeView<TSharedPtr<FMLDeformerBonePickerTreeElement>>::FArguments SuperArgs;
22 Вызывает SuperArgs.TreeItemsSource(&RootElements)
23 Вызывает SuperArgs.SelectionMode(InArgs._AllowMultiSelect ? ESelectionMode::Multi : ESelectionMode::Single)
24 Вызывает SuperArgs.OnGenerateRow(this, &SMLDeformerBonePickerTreeWidget::MakeTableRowWidget)
25 Вызывает SuperArgs.OnGetChildren(this, &SMLDeformerBonePickerTreeWidget::HandleGetChildrenForTree)
26 Вызывает SuperArgs.OnMouseButtonDoubleClick(this, &SMLDeformerBonePickerTreeWidget::OnMouseDoubleClicked)
27 Вызывает SuperArgs.HighlightParentNodesForSelection(false)
28 Вызывает SuperArgs.AllowInvisibleItemSelection(true)
30 Вызывает STreeView<TSharedPtr<FMLDeformerBonePickerTreeElement>>::Construct(SuperArgs)
```

<a id="sym-79480"></a>

## UE::MLDeformer::SMLDeformerBonePickerTreeWidget::OnMouseDoubleClicked

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerBonePickerDialog.cpp, строка 33 · function

```
void UE::MLDeformer::SMLDeformerBonePickerTreeWidget::OnMouseDoubleClicked(TSharedPtr<FMLDeformerBonePickerTreeElement> ClickedItem)
```

AST · строки 33–40

```
35 Если (ClickedItem.IsValid() && PickerWidget.IsValid())
37   Вызывает PickerWidget->OnOkClicked()
38   Вызывает PickerWidget->RequestDestroyWindow()
```

<a id="sym-79481"></a>

## UE::MLDeformer::SMLDeformerBonePickerTreeWidget::HandleGetChildrenForTree

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerBonePickerDialog.cpp, строка 42 · function

```
void UE::MLDeformer::SMLDeformerBonePickerTreeWidget::HandleGetChildrenForTree(TSharedPtr<FMLDeformerBonePickerTreeElement> InItem,TArray<TSharedPtr<FMLDeformerBonePickerTreeElement>> & OutChildren)
```

AST · строки 42–45

```
44 Записывает в OutChildren значение InItem.Get()->Children
```

<a id="sym-79482"></a>

## UE::MLDeformer::SMLDeformerBonePickerTreeWidget::AddElement

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerBonePickerDialog.cpp, строка 47 · function

```
void UE::MLDeformer::SMLDeformerBonePickerTreeWidget::AddElement(TSharedPtr<FMLDeformerBonePickerTreeElement> Element,TSharedPtr<FMLDeformerBonePickerTreeElement> ParentElement)
```

AST · строки 47–57

```
49 Если (!ParentElement)
51   Вызывает RootElements.Add(Element)
53 Иначе
55   Вызывает ParentElement->Children.Add(Element)
```

<a id="sym-79483"></a>

## UE::MLDeformer::SMLDeformerBonePickerTreeWidget::MakeTableRowWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerBonePickerDialog.cpp, строка 59 · function

```
TSharedRef<ITableRow> UE::MLDeformer::SMLDeformerBonePickerTreeWidget::MakeTableRowWidget(TSharedPtr<FMLDeformerBonePickerTreeElement> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 59–62

```
61 Возвращает InItem->MakeTreeRowWidget(OwnerTable, InItem.ToSharedRef(), SharedThis(this))
```

<a id="sym-79484"></a>

## UE::MLDeformer::SMLDeformerBonePickerTreeWidget::Clear

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerBonePickerDialog.cpp, строка 64 · function

```
void UE::MLDeformer::SMLDeformerBonePickerTreeWidget::Clear()
```

Передаёт управление RootElements.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает RootElements.Reset()
```

<a id="sym-79485"></a>

## UE::MLDeformer::SMLDeformerBonePickerTreeRowWidget::Construct

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerBonePickerDialog.cpp, строка 69 · function

```
void UE::MLDeformer::SMLDeformerBonePickerTreeRowWidget::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTable,TSharedRef<FMLDeformerBonePickerTreeElement> InTreeElement,TSharedPtr<SMLDeformerBonePickerTreeWidget> InTreeView)
```

AST · строки 69–91

```
71 Записывает в WeakTreeElement значение InTreeElement
73 Вызывает STableRow<TSharedPtr<FMLDeformerBonePickerTreeElement>>::Construct ( STableRow<TSharedPtr<FMLDeformerBonePickerTreeElement>>::FArguments() .ShowWires(true) .Content() [ SNew(STextBlock) .Text(this, &SMLDeformerBonePickerTreeRowWidget::GetName) .ColorAndOpacity_Lambda ( [this]() { return WeakTreeElement.IsValid() ? WeakTreeElement.Pin()->TextColor : FSlateColor::UseForeground(); } ) ], OwnerTable )
```

<a id="sym-79486"></a>

## UE::MLDeformer::SMLDeformerBonePickerTreeRowWidget::Construct::__anoncbebd6690102

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerBonePickerDialog.cpp, строка 84 · function

```
UE::MLDeformer::SMLDeformerBonePickerTreeRowWidget::Construct::__anoncbebd6690102()
```

Лямбда AST · строки 84–86

```
83 Захват лямбды — [this]
85 Возвращает WeakTreeElement.IsValid() ? WeakTreeElement.Pin()->TextColor : FSlateColor::UseForeground()
```

<a id="sym-79487"></a>

## UE::MLDeformer::SMLDeformerBonePickerTreeRowWidget::GetName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerBonePickerDialog.cpp, строка 93 · function

```
FText UE::MLDeformer::SMLDeformerBonePickerTreeRowWidget::GetName() const
```

AST · строки 93–100

```
95 Если (WeakTreeElement.IsValid())
97   Возвращает FText::FromName(WeakTreeElement.Pin()->Name)
99 Возвращает FText()
```

<a id="sym-79488"></a>

## UE::MLDeformer::SMLDeformerBonePickerDialog::RefreshBoneTreeElements

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerBonePickerDialog.cpp, строка 102 · function

```
void UE::MLDeformer::SMLDeformerBonePickerDialog::RefreshBoneTreeElements() const
```

AST · строки 102–142

```
104 Вызывает BoneTreeWidget->Clear()
107 Объявляет — TMap<FName, TSharedPtr<FMLDeformerBonePickerTreeElement>> NameToElementMap;
108 Объявляет — const int32 NumRefBones = RefSkeleton->GetNum();
109 Цикл — for (int32 Index = 0; Index < NumRefBones; ++Index)
111   Объявляет — const FName RefBoneName = RefSkeleton->GetBoneName(Index);
112   Объявляет — const int32 ParentIndex = RefSkeleton->GetParentIndex(Index);
113   Объявляет — TSharedPtr<FMLDeformerBonePickerTreeElement> ParentElement;
114   Если (ParentIndex != INDEX_NONE)
116     Объявляет — const FName ParentBoneName = RefSkeleton->GetBoneName(ParentIndex);
117     Объявляет — const TSharedPtr<FMLDeformerBonePickerTreeElement>* ParentElementPtr = NameToElementMap.Find(ParentBoneName);
118     Если (ParentElementPtr)
120       Записывает в ParentElement значение *ParentElementPtr
125   Объявляет — bool bIncludeBone = (FilterText.IsEmpty() || RefBoneName.ToString().Contains(FilterText));
126   Если (!IncludeList.IsEmpty())
128     Обновляет bIncludeBone операцией &= с IncludeList.Contains(RefBoneName)
132   Если (bIncludeBone)
134     Объявляет — TSharedPtr<FMLDeformerBonePickerTreeElement> Element = MakeShared<FMLDeformerBonePickerTreeElement>();
135     Записывает в Element->Name значение RefBoneName
136     Записывает в Element->TextColor значение HighlightBoneNames.Contains(RefBoneName) ? HighlightColor : FSlateColor::UseForeground()
137     Вызывает BoneTreeWidget->AddElement(Element, ParentElement)
138     Вызывает BoneTreeWidget->SetItemExpansion(Element, true)
139     Вызывает NameToElementMap.Add(RefBoneName, Element)
```

<a id="sym-79489"></a>

## UE::MLDeformer::SMLDeformerBonePickerDialog::SelectInitialItemsRecursive

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerBonePickerDialog.cpp, строка 144 · function

```
void UE::MLDeformer::SMLDeformerBonePickerDialog::SelectInitialItemsRecursive(const TSharedPtr<FMLDeformerBonePickerTreeElement> & Item)
```

AST · строки 144–158

```
146 Если (!Item.IsValid())
148   Завершает вызов без значения
151 Объявляет — const bool bSelected = InitialSelectedBoneNames.Contains(Item->Name);
152 Вызывает BoneTreeWidget->SetItemSelection(Item, bSelected, ESelectInfo::Type::Direct)
154 Перебор — for (const TSharedPtr<FMLDeformerBonePickerTreeElement>& ChildItem : Item->Children)
156   Вызывает SelectInitialItemsRecursive(ChildItem)
```

<a id="sym-79490"></a>

## UE::MLDeformer::SMLDeformerBonePickerDialog::SelectInitialItems

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerBonePickerDialog.cpp, строка 160 · function

```
void UE::MLDeformer::SMLDeformerBonePickerDialog::SelectInitialItems()
```

AST · строки 160–166

```
162 Перебор — for (const TSharedPtr<FMLDeformerBonePickerTreeElement>& Item : BoneTreeWidget->GetRootItems())
164   Вызывает SelectInitialItemsRecursive(Item)
```

<a id="sym-79491"></a>

## UE::MLDeformer::SMLDeformerBonePickerDialog::CreateBoneTree

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerBonePickerDialog.cpp, строка 168 · function

```
TSharedRef<SMLDeformerBonePickerTreeWidget> UE::MLDeformer::SMLDeformerBonePickerDialog::CreateBoneTree()
```

AST · строки 168–178

```
170 Объявляет — TSharedRef<SMLDeformerBonePickerTreeWidget> TreeWidget = SAssignNew(BoneTreeWidget, SMLDeformerBonePickerTreeWidget) .AllowMultiSelect(bAllowMultiSelect) .PickerWidget(SharedThis(this));
175 Вызывает RefreshBoneTreeElements()
176 Вызывает SelectInitialItems()
177 Возвращает TreeWidget
```

<a id="sym-79492"></a>

## UE::MLDeformer::SMLDeformerBonePickerDialog::GetPickedBoneNames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerBonePickerDialog.cpp, строка 180 · function

```
const TArray<FName> & UE::MLDeformer::SMLDeformerBonePickerDialog::GetPickedBoneNames() const
```

Границы Ctags · строки 180–183

```
182 Возвращает PickedBoneNames
```

<a id="sym-79493"></a>

## UE::MLDeformer::SMLDeformerBonePickerDialog::OnOkClicked

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerBonePickerDialog.cpp, строка 185 · function

```
void UE::MLDeformer::SMLDeformerBonePickerDialog::OnOkClicked()
```

AST · строки 185–195

```
187 Объявляет — const TArray<TSharedPtr<FMLDeformerBonePickerTreeElement>> SelectedElements = BoneTreeWidget->GetSelectedItems();
188 Вызывает PickedBoneNames.Reset()
189 Вызывает PickedBoneNames.SetNumUninitialized(SelectedElements.Num())
191 Цикл — for (int32 Index = 0; Index < SelectedElements.Num(); ++Index)
193   Записывает в PickedBoneNames[Index] значение SelectedElements[Index]->Name
```

<a id="sym-79494"></a>

## UE::MLDeformer::SMLDeformerBonePickerDialog::OnCancelClicked

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerBonePickerDialog.cpp, строка 197 · function

```
void UE::MLDeformer::SMLDeformerBonePickerDialog::OnCancelClicked()
```

Передаёт управление PickedBoneNames.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 197–200

```
199 Вызывает PickedBoneNames.Reset()
```

<a id="sym-79495"></a>

## UE::MLDeformer::SMLDeformerBonePickerDialog::OnKeyDown

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerBonePickerDialog.cpp, строка 202 · function

```
FReply UE::MLDeformer::SMLDeformerBonePickerDialog::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 202–212

```
204 Если (InKeyEvent.GetKey() == EKeys::Escape)
206   Вызывает PickedBoneNames.Reset()
207   Вызывает RequestDestroyWindow()
208   Возвращает FReply::Handled()
211 Возвращает FReply::Unhandled()
```

<a id="sym-79496"></a>

## UE::MLDeformer::SMLDeformerBonePickerDialog::OnFilterTextChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerBonePickerDialog.cpp, строка 214 · function

```
void UE::MLDeformer::SMLDeformerBonePickerDialog::OnFilterTextChanged(const FText & InFilterText)
```

AST · строки 214–219

```
216 Записывает в FilterText значение InFilterText.ToString()
217 Вызывает RefreshBoneTreeElements()
218 Вызывает BoneTreeWidget->RequestTreeRefresh()
```

<a id="sym-79497"></a>

## UE::MLDeformer::SMLDeformerBonePickerDialog::Construct

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerBonePickerDialog.cpp, строка 221 · function

```
void UE::MLDeformer::SMLDeformerBonePickerDialog::Construct(const FArguments & InArgs)
```

AST · строки 221–295

```
223 Записывает в HighlightBoneNames значение InArgs._HighlightBoneNames
224 Записывает в RefSkeleton значение InArgs._RefSkeleton
225 Записывает в HighlightColor значение InArgs._HighlightBoneNamesColor
226 Записывает в bAllowMultiSelect значение InArgs._AllowMultiSelect
227 Записывает в IncludeList значение InArgs._IncludeList
228 Записывает в ExtraWidget значение InArgs._ExtraWidget
229 Записывает в InitialSelectedBoneNames значение InArgs._InitialSelectedBoneNames
231 Объявляет — FText DialogTitle;
232 Если (InArgs._Title.ToString().IsEmpty())
234   Если (InArgs._AllowMultiSelect)
236     Записывает в DialogTitle значение LOCTEXT("DefaultTitleMulti", "Please select bones")
238   Иначе
240     Записывает в DialogTitle значение LOCTEXT("DefaultTitleSingle", "Please select a single bone")
243 Иначе
245   Записывает в DialogTitle значение InArgs._Title
248 Объявляет — const TSharedPtr<SWidget> FinalExtraWidget = ExtraWidget.IsValid() ? ExtraWidget : SNullWidget::NullWidget;
249 Вызывает SCustomDialog::Construct ( SCustomDialog::FArguments() .AutoCloseOnButtonPress(true) .Title(DialogTitle) .UseScrollBox(false) .Buttons( { SCustomDialog::FButton(LOCTEXT("OKText", "OK")) .SetPrimary(true) .SetOnClicked(FSimpleDelegate::CreateSP(this, &SMLDeformerBonePickerDialog::OnOkClicked)) .SetFocus(), SCustomDialog::FButton(LOCTEXT("CancelText", "Cancel")) .SetOnClicked(FSimpleDelegate::CreateSP(this, &SMLDeformerBonePickerDialog::OnCancelClicked)) }) .Content() [ SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .MinDesiredWidth(400.0f) .MinDesiredHeight(500.0f) .HAlign(EHorizontalAlignment::HAlign_Fill) .VAlign(EVerticalAlignment::VAlign_Fill) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SSearchBox) .HintText(LOCTEXT("SearchBonesHint", "Search Bones")) .OnTextChanged(this, &SMLDeformerBonePickerDialog::OnFilterTextChanged) ] +SVerticalBox::Slot() .MaxHeight(500.0f) [ CreateBoneTree() ] +SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.0f, 4.0f)) [ FinalExtraWidget.ToSharedRef() ] ] ] )
```

<a id="sym-79498"></a>

## UE::MLDeformer::FMLDeformerCurvePickerElement::FMLDeformerCurvePickerElement

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerCurvePickerDialog.cpp, строка 16 · function

```
UE::MLDeformer::FMLDeformerCurvePickerElement::FMLDeformerCurvePickerElement(const FName InName,const FSlateColor & InTextColor)
```

AST · строки 16–20

```
18 Записывает в Name значение InName
19 Записывает в TextColor значение InTextColor
```

<a id="sym-79499"></a>

## UE::MLDeformer::FMLDeformerCurvePickerElement::MakeRowWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerCurvePickerDialog.cpp, строка 22 · function

```
TSharedRef<ITableRow> UE::MLDeformer::FMLDeformerCurvePickerElement::MakeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,TSharedRef<FMLDeformerCurvePickerElement> InElement,TSharedPtr<SMLDeformerCurvePickerListView> InListView)
```

Возвращает результат SNew с аргументами SMLDeformerCurvePickerRowWidget, InOwnerTable, InElement, InListView. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает SNew(SMLDeformerCurvePickerRowWidget, InOwnerTable, InElement, InListView)
```

<a id="sym-79500"></a>

## UE::MLDeformer::SMLDeformerCurvePickerListView::Construct

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerCurvePickerDialog.cpp, строка 27 · function

```
void UE::MLDeformer::SMLDeformerCurvePickerListView::Construct(const FArguments & InArgs)
```

AST · строки 27–38

```
29 Записывает в PickerDialog значение InArgs._PickerDialog
31 Объявляет — SListView<TSharedPtr<FMLDeformerCurvePickerElement>>::FArguments SuperArgs;
32 Вызывает SuperArgs.ListItemsSource(&Elements)
33 Вызывает SuperArgs.SelectionMode(InArgs._AllowMultiSelect ? ESelectionMode::Multi : ESelectionMode::Single)
34 Вызывает SuperArgs.OnGenerateRow(this, &SMLDeformerCurvePickerListView::MakeTableRowWidget)
35 Вызывает SuperArgs.OnMouseButtonDoubleClick(this, &SMLDeformerCurvePickerListView::OnMouseDoubleClicked)
37 Вызывает SListView<TSharedPtr<FMLDeformerCurvePickerElement>>::Construct(SuperArgs)
```

<a id="sym-79501"></a>

## UE::MLDeformer::SMLDeformerCurvePickerListView::Clear

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerCurvePickerDialog.cpp, строка 40 · function

```
void UE::MLDeformer::SMLDeformerCurvePickerListView::Clear()
```

Передаёт управление Elements.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает Elements.Reset()
```

<a id="sym-79502"></a>

## UE::MLDeformer::SMLDeformerCurvePickerListView::OnMouseDoubleClicked

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerCurvePickerDialog.cpp, строка 45 · function

```
void UE::MLDeformer::SMLDeformerCurvePickerListView::OnMouseDoubleClicked(TSharedPtr<FMLDeformerCurvePickerElement> ClickedItem)
```

AST · строки 45–52

```
47 Если (ClickedItem.IsValid() && PickerDialog.IsValid())
49   Вызывает PickerDialog->OnOkClicked()
50   Вызывает PickerDialog->RequestDestroyWindow()
```

<a id="sym-79503"></a>

## UE::MLDeformer::SMLDeformerCurvePickerListView::AddElement

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerCurvePickerDialog.cpp, строка 54 · function

```
void UE::MLDeformer::SMLDeformerCurvePickerListView::AddElement(TSharedPtr<FMLDeformerCurvePickerElement> Element)
```

Передаёт управление Elements.Add с аргументами Element. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает Elements.Add(Element)
```

<a id="sym-79504"></a>

## UE::MLDeformer::SMLDeformerCurvePickerListView::MakeTableRowWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerCurvePickerDialog.cpp, строка 59 · function

```
TSharedRef<ITableRow> UE::MLDeformer::SMLDeformerCurvePickerListView::MakeTableRowWidget(TSharedPtr<FMLDeformerCurvePickerElement> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 59–62

```
61 Возвращает InItem->MakeRowWidget(OwnerTable, InItem.ToSharedRef(), SharedThis(this))
```

<a id="sym-79505"></a>

## UE::MLDeformer::SMLDeformerCurvePickerRowWidget::Construct

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerCurvePickerDialog.cpp, строка 64 · function

```
void UE::MLDeformer::SMLDeformerCurvePickerRowWidget::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTable,TSharedRef<FMLDeformerCurvePickerElement> InElement,TSharedPtr<SMLDeformerCurvePickerListView> InListView)
```

AST · строки 64–86

```
66 Записывает в WeakElement значение InElement
68 Вызывает STableRow<TSharedPtr<FMLDeformerCurvePickerElement>>::Construct ( STableRow<TSharedPtr<FMLDeformerCurvePickerElement>>::FArguments() .Padding(FMargin(4.0f, 0.0f)) .Content() [ SNew(STextBlock) .Text(this, &SMLDeformerCurvePickerRowWidget::GetName) .ColorAndOpacity_Lambda ( [this]() { return WeakElement.IsValid() ? WeakElement.Pin()->TextColor : FSlateColor::UseForeground(); } ) ], OwnerTable )
```

<a id="sym-79506"></a>

## UE::MLDeformer::SMLDeformerCurvePickerRowWidget::Construct::__anon384e600a0102

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerCurvePickerDialog.cpp, строка 79 · function

```
UE::MLDeformer::SMLDeformerCurvePickerRowWidget::Construct::__anon384e600a0102()
```

Лямбда AST · строки 79–81

```
78 Захват лямбды — [this]
80 Возвращает WeakElement.IsValid() ? WeakElement.Pin()->TextColor : FSlateColor::UseForeground()
```

<a id="sym-79507"></a>

## UE::MLDeformer::SMLDeformerCurvePickerRowWidget::GetName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerCurvePickerDialog.cpp, строка 88 · function

```
FText UE::MLDeformer::SMLDeformerCurvePickerRowWidget::GetName() const
```

AST · строки 88–95

```
90 Если (WeakElement.IsValid())
92   Возвращает FText::FromName(WeakElement.Pin()->Name)
94 Возвращает FText()
```

<a id="sym-79508"></a>

## UE::MLDeformer::SMLDeformerCurvePickerDialog::CreateListWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerCurvePickerDialog.cpp, строка 97 · function

```
TSharedRef<SMLDeformerCurvePickerListView> UE::MLDeformer::SMLDeformerCurvePickerDialog::CreateListWidget()
```

AST · строки 97–111

```
99 Объявляет — TSharedRef<SMLDeformerCurvePickerListView> ListView = SAssignNew(CurveListView, SMLDeformerCurvePickerListView) .AllowMultiSelect(bAllowMultiSelect) .PickerDialog(SharedThis(this));
104 Если (SkeletalMesh == nullptr)
106   Возвращает ListView
109 Вызывает RefreshListElements()
110 Возвращает ListView
```

<a id="sym-79509"></a>

## UE::MLDeformer::SMLDeformerCurvePickerDialog::GetPickedCurveNames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerCurvePickerDialog.cpp, строка 113 · function

```
const TArray<FName> & UE::MLDeformer::SMLDeformerCurvePickerDialog::GetPickedCurveNames() const
```

Границы Ctags · строки 113–116

```
115 Возвращает PickedCurveNames
```

<a id="sym-79510"></a>

## UE::MLDeformer::SMLDeformerCurvePickerDialog::OnOkClicked

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerCurvePickerDialog.cpp, строка 118 · function

```
void UE::MLDeformer::SMLDeformerCurvePickerDialog::OnOkClicked()
```

AST · строки 118–128

```
120 Объявляет — const TArray<TSharedPtr<FMLDeformerCurvePickerElement>> SelectedElements = CurveListView->GetSelectedItems();
121 Вызывает PickedCurveNames.Reset()
122 Вызывает PickedCurveNames.SetNumUninitialized(SelectedElements.Num())
124 Цикл — for (int32 Index = 0; Index < SelectedElements.Num(); ++Index)
126   Записывает в PickedCurveNames[Index] значение SelectedElements[Index]->Name
```

<a id="sym-79511"></a>

## UE::MLDeformer::SMLDeformerCurvePickerDialog::OnCancelClicked

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerCurvePickerDialog.cpp, строка 130 · function

```
void UE::MLDeformer::SMLDeformerCurvePickerDialog::OnCancelClicked()
```

Передаёт управление PickedCurveNames.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 130–133

```
132 Вызывает PickedCurveNames.Reset()
```

<a id="sym-79512"></a>

## UE::MLDeformer::SMLDeformerCurvePickerDialog::OnKeyDown

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerCurvePickerDialog.cpp, строка 135 · function

```
FReply UE::MLDeformer::SMLDeformerCurvePickerDialog::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 135–145

```
137 Если (InKeyEvent.GetKey() == EKeys::Escape)
139   Вызывает PickedCurveNames.Reset()
140   Вызывает RequestDestroyWindow()
141   Возвращает FReply::Handled()
144 Возвращает FReply::Unhandled()
```

<a id="sym-79513"></a>

## UE::MLDeformer::SMLDeformerCurvePickerDialog::RefreshListElements

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerCurvePickerDialog.cpp, строка 147 · function

```
void UE::MLDeformer::SMLDeformerCurvePickerDialog::RefreshListElements() const
```

AST · строки 147–173

```
149 Вызывает CurveListView->Clear()
151 Объявляет — TArray<FName> CurveNames;
152 Если (SkeletalMesh.IsValid())
154   Вызывает UMLDeformerInputInfo::BuildCurveList(SkeletalMesh.Get(), CurveNames)
157 Перебор — for (const FName CurveName : CurveNames)
160   Объявляет — bool bIncludeCurve = (FilterText.IsEmpty() || CurveName.ToString().Contains(FilterText));
161   Если (!IncludeList.IsEmpty())
163     Обновляет bIncludeCurve операцией &= с IncludeList.Contains(CurveName)
166   Если (bIncludeCurve)
168     Объявляет — TSharedPtr<FMLDeformerCurvePickerElement> Element = MakeShared<FMLDeformerCurvePickerElement>(CurveName, FSlateColor::UseForeground());
169     Записывает в Element->TextColor значение (HighlightCurveNames.Contains(CurveName)) ? HighlightColor : FSlateColor::UseForeground()
170     Вызывает CurveListView->AddElement(Element)
```

<a id="sym-79514"></a>

## UE::MLDeformer::SMLDeformerCurvePickerDialog::OnFilterTextChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerCurvePickerDialog.cpp, строка 175 · function

```
void UE::MLDeformer::SMLDeformerCurvePickerDialog::OnFilterTextChanged(const FText & InFilterText)
```

AST · строки 175–180

```
177 Записывает в FilterText значение InFilterText.ToString()
178 Вызывает RefreshListElements()
179 Вызывает CurveListView->RequestListRefresh()
```

<a id="sym-79515"></a>

## UE::MLDeformer::SMLDeformerCurvePickerDialog::Construct

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerCurvePickerDialog.cpp, строка 182 · function

```
void UE::MLDeformer::SMLDeformerCurvePickerDialog::Construct(const FArguments & InArgs)
```

AST · строки 182–247

```
184 Записывает в HighlightCurveNames значение InArgs._HighlightCurveNames
185 Записывает в SkeletalMesh значение InArgs._SkeletalMesh
186 Записывает в HighlightColor значение InArgs._HighlightCurveNamesColor
187 Записывает в bAllowMultiSelect значение InArgs._AllowMultiSelect
188 Записывает в IncludeList значение InArgs._IncludeList
190 Объявляет — FText DialogTitle;
191 Если (InArgs._Title.ToString().IsEmpty())
193   Если (InArgs._AllowMultiSelect)
195     Записывает в DialogTitle значение LOCTEXT("DefaultTitleMulti", "Please select curves")
197   Иначе
199     Записывает в DialogTitle значение LOCTEXT("DefaultTitleSingle", "Please select a single curve")
202 Иначе
204   Записывает в DialogTitle значение InArgs._Title
207 Вызывает SCustomDialog::Construct ( SCustomDialog::FArguments() .AutoCloseOnButtonPress(true) .Title(DialogTitle) .UseScrollBox(false) .Buttons( { SCustomDialog::FButton(LOCTEXT("OKText", "OK")) .SetPrimary(true) .SetOnClicked(FSimpleDelegate::CreateSP(this, &SMLDeformerCurvePickerDialog::OnOkClicked)) .SetFocus(), SCustomDialog::FButton(LOCTEXT("CancelText", "Cancel")) .SetOnClicked(FSimpleDelegate::CreateSP(this, &SMLDeformerCurvePickerDialog::OnCancelClicked)) }) .Content() [ SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .MinDesiredWidth(400.0f) .MinDesiredHeight(500.0f) .HAlign(EHorizontalAlignment::HAlign_Fill) .VAlign(EVerticalAlignment::VAlign_Fill) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SSearchBox) .HintText(LOCTEXT("SearchCurvesHint", "Search Curves")) .OnTextChanged(this, &SMLDeformerCurvePickerDialog::OnFilterTextChanged) ] +SVerticalBox::Slot() .MaxHeight(500.0f) [ CreateListWidget() ] ] ] )
```

<a id="sym-79516"></a>

## UE::MLDeformer::SCurvePickerWidget::Construct

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerCurvePickerWidget.cpp, строка 18 · function

```
void UE::MLDeformer::SCurvePickerWidget::Construct(const FArguments & InArgs)
```

AST · строки 18–50

```
20 Записывает в OnCurveNamePicked значение InArgs._OnCurveNamePicked
21 Записывает в OnGetSkeletalMesh значение InArgs._OnGetSkeletalMesh
23 Если (OnGetSkeletalMesh.IsBound())
25   Записывает в SkeletalMesh значение OnGetSkeletalMesh.Execute()
28 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(SearchBox, SSearchBox) .HintText(LOCTEXT("SearchBoxHint", "Search Curves")) .OnTextChanged(this, &SCurvePickerWidget::HandleFilterTextChanged) ] +SVerticalBox::Slot() .FillHeight(1.0f) [ SAssignNew(NameListView, SListView<TSharedPtr<FString>>) .SelectionMode(ESelectionMode::Single) .ListItemsSource(&CurveNames) .OnSelectionChanged(this, &SCurvePickerWidget::HandleSelectionChanged) .OnGenerateRow(this, &SCurvePickerWidget::HandleGenerateRow) ] ]
49 Вызывает RefreshListItems()
```

<a id="sym-79517"></a>

## UE::MLDeformer::SCurvePickerWidget::HandleSelectionChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerCurvePickerWidget.cpp, строка 52 · function

```
void UE::MLDeformer::SCurvePickerWidget::HandleSelectionChanged(TSharedPtr<FString> InItem,ESelectInfo::Type InSelectionType)
```

AST · строки 52–55

```
54 Вызывает OnCurveNamePicked.ExecuteIfBound(**InItem.Get())
```

<a id="sym-79518"></a>

## UE::MLDeformer::SCurvePickerWidget::HandleGenerateRow

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerCurvePickerWidget.cpp, строка 57 · function

```
TSharedRef<ITableRow> UE::MLDeformer::SCurvePickerWidget::HandleGenerateRow(TSharedPtr<FString> InItem,const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 57–71

```
59 Возвращает SNew(STableRow<TSharedPtr<FString>>, InOwnerTable) [ SNew(SBox) .MinDesiredHeight(20.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(*InItem.Get())) .HighlightText_Lambda([this]() { return FText::FromString(FilterText); }) ] ]
```

<a id="sym-79519"></a>

## UE::MLDeformer::SCurvePickerWidget::HandleGenerateRow::__anonb2911c9e0102

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerCurvePickerWidget.cpp, строка 68 · function

```
UE::MLDeformer::SCurvePickerWidget::HandleGenerateRow::__anonb2911c9e0102()
```

Лямбда AST · строки 68–68

```
68 Захват лямбды — [this]
68 Возвращает FText::FromString(FilterText)
```

<a id="sym-79520"></a>

## UE::MLDeformer::SCurvePickerWidget::RefreshListItems

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerCurvePickerWidget.cpp, строка 73 · function

```
void UE::MLDeformer::SCurvePickerWidget::RefreshListItems()
```

AST · строки 73–100

```
75 Вызывает CurveNames.Empty()
76 Вызывает UniqueCurveNames.Empty()
78 Объявляет — const UAnimCurveMetaData* SkelMeshCurveData = SkeletalMesh->GetAssetUserData<UAnimCurveMetaData>();
79 Если (SkelMeshCurveData)
81   Объявляет — TArray<FName> SkelMeshCurveNames;
82   Вызывает SkelMeshCurveData->GetCurveMetaDataNames(SkelMeshCurveNames)
83   Перебор — for (const FName& CurveName : SkelMeshCurveNames)
85     Вызывает UniqueCurveNames.Add(CurveName.ToString())
89 Если (SkeletalMesh->GetSkeleton())
91   Объявляет — TArray<FName> SkeletonCurveNames;
92   Вызывает SkeletalMesh->GetSkeleton()->GetCurveMetaDataNames(SkeletonCurveNames)
93   Перебор — for (const FName& CurveName : SkeletonCurveNames)
95     Вызывает UniqueCurveNames.Add(CurveName.ToString())
99 Вызывает FilterAvailableCurves()
```

<a id="sym-79521"></a>

## UE::MLDeformer::SCurvePickerWidget::FilterAvailableCurves

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerCurvePickerWidget.cpp, строка 102 · function

```
void UE::MLDeformer::SCurvePickerWidget::FilterAvailableCurves()
```

AST · строки 102–115

```
104 Вызывает CurveNames.Empty()
106 Перебор — for (const FString& UniqueCurveName : UniqueCurveNames)
108   Если (FilterText.IsEmpty() || UniqueCurveName.Contains(FilterText))
110     Вызывает CurveNames.Add(MakeShared<FString>(UniqueCurveName))
114 Вызывает NameListView->RequestListRefresh()
```

<a id="sym-79522"></a>

## UE::MLDeformer::SCurvePickerWidget::HandleFilterTextChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerCurvePickerWidget.cpp, строка 117 · function

```
void UE::MLDeformer::SCurvePickerWidget::HandleFilterTextChanged(const FText & InFilterText)
```

AST · строки 117–121

```
119 Записывает в FilterText значение InFilterText.ToString()
120 Вызывает FilterAvailableCurves()
```

<a id="sym-79523"></a>

## UE::MLDeformer::SCurveSelectionWidget::Construct

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerCurvePickerWidget.cpp, строка 125 · function

```
void UE::MLDeformer::SCurveSelectionWidget::Construct(const FArguments & InArgs)
```

AST · строки 125–146

```
127 Записывает в OnCurveSelectionChanged значение InArgs._OnCurveSelectionChanged
128 Записывает в OnGetSelectedCurve значение InArgs._OnGetSelectedCurve
129 Записывает в OnGetSkeletalMesh значение InArgs._OnGetSkeletalMesh
131 Записывает в SuppliedToolTip значение InArgs._ToolTipText.Get()
133 Операция — this->ChildSlot [ SAssignNew(CurvePickerButton, SComboButton) .OnGetMenuContent(FOnGetContent::CreateSP(this, &SCurveSelectionWidget::CreateSkeletonWidgetMenu)) .ContentPadding(FMargin(4.0f, 2.0f, 4.0f, 2.0f)) .ButtonContent() [ SNew(STextBlock) .Text(this, &SCurveSelectionWidget::GetCurrentCurveName) .Font(IDetailLayoutBuilder::GetDetailFont()) .ToolTipText(this, &SCurveSelectionWidget::GetFinalToolTip) ] ]
```

<a id="sym-79524"></a>

## UE::MLDeformer::SCurveSelectionWidget::CreateSkeletonWidgetMenu

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerCurvePickerWidget.cpp, строка 148 · function

```
TSharedRef<SWidget> UE::MLDeformer::SCurveSelectionWidget::CreateSkeletonWidgetMenu()
```

AST · строки 148–159

```
150 Объявляет — bool bMultipleValues = false;
152 Объявляет — TSharedRef<SCurvePickerWidget> ListWidget = SNew(SCurvePickerWidget) .OnCurveNamePicked(this, &SCurveSelectionWidget::OnSelectionChanged) .OnGetSkeletalMesh(OnGetSkeletalMesh);
156 Вызывает CurvePickerButton->SetMenuContentWidgetToFocus(ListWidget->GetFilterTextWidget())
158 Возвращает ListWidget
```

<a id="sym-79525"></a>

## UE::MLDeformer::SCurveSelectionWidget::OnSelectionChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerCurvePickerWidget.cpp, строка 161 · function

```
void UE::MLDeformer::SCurveSelectionWidget::OnSelectionChanged(const FString & CurveName)
```

AST · строки 161–169

```
163 Записывает в SelectedCurve значение FText::FromString(CurveName)
164 Если (OnCurveSelectionChanged.IsBound())
166   Вызывает OnCurveSelectionChanged.Execute(CurveName)
168 Вызывает CurvePickerButton->SetIsOpen(false)
```

<a id="sym-79526"></a>

## UE::MLDeformer::SCurveSelectionWidget::GetCurrentCurveName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerCurvePickerWidget.cpp, строка 171 · function

```
FText UE::MLDeformer::SCurveSelectionWidget::GetCurrentCurveName() const
```

AST · строки 171–180

```
173 Если (OnGetSelectedCurve.IsBound())
175   Объявляет — const FString Name = OnGetSelectedCurve.Execute();
176   Возвращает FText::FromString(Name)
179 Возвращает FText::GetEmpty()
```

<a id="sym-79527"></a>

## UE::MLDeformer::SCurveSelectionWidget::GetFinalToolTip

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerCurvePickerWidget.cpp, строка 182 · function

```
FText UE::MLDeformer::SCurveSelectionWidget::GetFinalToolTip() const
```

AST · строки 182–185

```
184 Возвращает FText::Format(LOCTEXT("CurveClickToolTip", "Curve: {0}\n\n{1}"), GetCurrentCurveName(), SuppliedToolTip)
```

<a id="sym-79528"></a>

## UE::MLDeformer::SCurveSelectionWidget::GetSkeletalMesh

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerCurvePickerWidget.cpp, строка 187 · function

```
USkeletalMesh * UE::MLDeformer::SCurveSelectionWidget::GetSkeletalMesh() const
```

AST · строки 187–195

```
189 Если (OnGetSkeletalMesh.IsBound())
191   Возвращает OnGetSkeletalMesh.Execute()
194 Возвращает nullptr
```

<a id="sym-79529"></a>

## __anonbcf5e4a80111::IsValidDebugWorld

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerDebugSelectionWidget.cpp, строка 22 · function

```
bool __anonbcf5e4a80111::IsValidDebugWorld(UWorld * World)
```

AST · строки 22–29

```
24 Возвращает IsValid(World) && World->WorldType == EWorldType::PIE && World->PersistentLevel != nullptr && World->PersistentLevel->OwningWorld == World
```

<a id="sym-79530"></a>

## __anonbcf5e4a80111::GetDebugWorlds

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerDebugSelectionWidget.cpp, строка 31 · function

```
TArray<TObjectPtr<UWorld>> __anonbcf5e4a80111::GetDebugWorlds()
```

AST · строки 31–47

```
33 Объявляет — TArray<TObjectPtr<UWorld>> Results;
35 Цикл — for (TObjectIterator<UWorld> It; It; ++It)
37   Объявляет — UWorld* World = *It;
38   Если (!IsValidDebugWorld(World))
40     Переходит к следующей итерации — continue;
43   Вызывает Results.Emplace(TObjectPtr<UWorld>(World))
46 Возвращает MoveTemp(Results)
```

<a id="sym-79531"></a>

## __anonbcf5e4a80111::GetWorldName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerDebugSelectionWidget.cpp, строка 49 · function

```
FString __anonbcf5e4a80111::GetWorldName(UWorld * World)
```

AST · строки 49–88

```
51 Объявляет — FString WorldName;
53 Объявляет — ENetMode NetMode = World->GetNetMode();
54 Выбор ветви — switch (NetMode)
56   Ветка NM_Standalone
57     Записывает в WorldName значение LOCTEXT("DebugWorldStandalone", "Standalone").ToString()
58     Выходит из ближайшего цикла или switch — break;
60   Ветка NM_ListenServer
61     Записывает в WorldName значение LOCTEXT("DebugWorldListenServer", "Listen Server").ToString()
62     Выходит из ближайшего цикла или switch — break;
64   Ветка NM_DedicatedServer
65     Записывает в WorldName значение LOCTEXT("DebugWorldDedicatedServer", "Dedicated Server").ToString()
66     Выходит из ближайшего цикла или switch — break;
68   Ветка NM_Client
69     Если (FWorldContext* PieContext = GEngine->GetWorldContextFromWorld(World))
71       Записывает в WorldName значение FString::Printf(TEXT("%s %d"), *LOCTEXT("DebugWorldClient", "Client").ToString(), PieContext->PIEInstance - 1)
73     Выходит из ближайшего цикла или switch — break;
75   Ветка default
76     Записывает в WorldName значение LOCTEXT("UnknownNetModeName", "Unknown Net Mode").ToString()
77 Операция — ;
79 Если (FWorldContext* PieContext = GEngine->GetWorldContextFromWorld(World))
81   Если (!PieContext->CustomDescription.IsEmpty())
83     Обновляет WorldName операцией += с TEXT(" ") + PieContext->CustomDescription
87 Возвращает WorldName
```

<a id="sym-79532"></a>

## UE::MLDeformer::SMLDeformerDebugSelectionWidget::Construct

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerDebugSelectionWidget.cpp, строка 93 · function

```
void UE::MLDeformer::SMLDeformerDebugSelectionWidget::Construct(const FArguments & InArgs)
```

AST · строки 93–150

```
95 Записывает в MLDeformerEditor значение InArgs._MLDeformerEditor
97 Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(4, 0, 4, 0)) .HAlign(EHorizontalAlignment::HAlign_Left) .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("DebugActorText", "Debug Actor:")) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(2, 0, 0, 0)) .HAlign(EHorizontalAlignment::HAlign_Left) .VAlign(EVerticalAlignment::VAlign_Center) [ SAssignNew(ActorComboBox, SComboBox<TSharedPtr<FMLDeformerDebugActor>>) .OptionsSource(&Actors) .OnGenerateWidget(this, &SMLDeformerDebugSelectionWidget::OnGenerateActorComboBoxItemWidget) .OnSelectionChanged(this, &SMLDeformerDebugSelectionWidget::OnActorSelectionChanged) [ SNew(STextBlock) .Text(this, &SMLDeformerDebugSelectionWidget::GetComboBoxText) .ColorAndOpacity_Lambda([this]() { const FLinearColor ActiveColor = FMLDeformerEditorStyle::Get().GetColor("MLDeformer.Debug.ActiveDebugColor"); return (IsDebuggingDisabled() || DebugActorName.IsEmpty()) ? FSlateColor::UseForeground() : FSlateColor(ActiveColor); }) ] ] ]
131 Вызывает FWorldDelegates::OnPostWorldInitialization.AddSPLambda(this, [this](UWorld* World, const UWorld::InitializationValues IVS) { Refresh(); })
132 Вызывает FWorldDelegates::OnWorldCleanup.AddSPLambda(this, [this](UWorld* World, bool bSessionEnded, bool bCleanupResources) { Refresh(); } )
133 Вызывает FWorldDelegates::OnPostDuplicate.AddSPLambda(this, [this](UWorld* World, bool bDuplicateForPIE, FWorldDelegates::FReplacementMap& ReplacementMap, TArray<UObject*>& ObjectsToFixReferences) { Refresh(); })
134 Вызывает FWorldDelegates::OnPostWorldRename.AddSPLambda(this, [this](UWorld* World) { Refresh(); } )
136 Вызывает FWorldDelegates::OnPIEReady.AddSPLambda(this, [this](UGameInstance*) { Refresh(); })
137 Вызывает FEditorDelegates::PostPIEStarted.AddSPLambda(this, [this](bool bSimulating) { Refresh(); })
138 Вызывает FEditorDelegates::PausePIE.AddSPLambda(this, [this](bool bSimulating) { Refresh(); })
139 Вызывает FEditorDelegates::ResumePIE.AddSPLambda(this, [this](bool bSimulating) { Refresh(); })
140 Вызывает FEditorDelegates::SingleStepPIE.AddSPLambda(this, [this](bool bSimulating) { Refresh(); })
141 Вызывает FEditorDelegates::EndPIE.AddSPLambda(this, [this](bool bSimulating) { Refresh(); })
142 Вызывает FEditorDelegates::CancelPIE.AddSPLambda(this, [this]() { Refresh(); })
143 Вызывает FEditorDelegates::OnNewActorsPlaced.AddSPLambda(this, [this](UObject*, const TArray<AActor*>&) { Refresh(); })
144 Вызывает FEditorDelegates::OnDeleteActorsBegin.AddSPLambda(this, [this]() { Refresh(); })
145 Вызывает FEditorDelegates::OnSwitchBeginPIEAndSIE.AddSPLambda(this, [this](bool bSimulating) { Refresh(); })
147 Вызывает USelection::SelectObjectEvent.AddSPLambda(this, [this](UObject* NewSelection) { Refresh(); })
148 Вызывает USelection::SelectionChangedEvent.AddSPLambda(this, [this](UObject* NewSelection) { Refresh(); })
149 Вызывает USelection::SelectNoneEvent.AddSPLambda(this, [this]() { Refresh(); })
```

<a id="sym-79533"></a>

## UE::MLDeformer::SMLDeformerDebugSelectionWidget::Construct::__anonbcf5e4a80202

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerDebugSelectionWidget.cpp, строка 123 · function

```
UE::MLDeformer::SMLDeformerDebugSelectionWidget::Construct::__anonbcf5e4a80202()
```

Лямбда AST · строки 123–126

```
122 Захват лямбды — [this]
124 Объявляет — const FLinearColor ActiveColor = FMLDeformerEditorStyle::Get().GetColor("MLDeformer.Debug.ActiveDebugColor");
125 Возвращает (IsDebuggingDisabled() || DebugActorName.IsEmpty()) ? FSlateColor::UseForeground() : FSlateColor(ActiveColor)
```

<a id="sym-79534"></a>

## UE::MLDeformer::SMLDeformerDebugSelectionWidget::Construct::__anonbcf5e4a80302

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerDebugSelectionWidget.cpp, строка 131 · function

```
UE::MLDeformer::SMLDeformerDebugSelectionWidget::Construct::__anonbcf5e4a80302(UWorld* World, const UWorld::InitializationValues IVS)
```

Лямбда AST · строки 131–131

```
131 Захват лямбды — [this]
131 Вызывает Refresh()
```

<a id="sym-79535"></a>

## UE::MLDeformer::SMLDeformerDebugSelectionWidget::Construct::__anonbcf5e4a80402

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerDebugSelectionWidget.cpp, строка 132 · function

```
UE::MLDeformer::SMLDeformerDebugSelectionWidget::Construct::__anonbcf5e4a80402(UWorld* World, bool bSessionEnded, bool bCleanupResources)
```

Лямбда AST · строки 132–132

```
132 Захват лямбды — [this]
132 Вызывает Refresh()
```

<a id="sym-79536"></a>

## UE::MLDeformer::SMLDeformerDebugSelectionWidget::Construct::__anonbcf5e4a80502

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerDebugSelectionWidget.cpp, строка 133 · function

```
UE::MLDeformer::SMLDeformerDebugSelectionWidget::Construct::__anonbcf5e4a80502(UWorld* World, bool bDuplicateForPIE, FWorldDelegates::FReplacementMap& ReplacementMap, TArray<UObject*>& ObjectsToFixReferences)
```

Лямбда AST · строки 133–133

```
133 Захват лямбды — [this]
133 Вызывает Refresh()
```

<a id="sym-79537"></a>

## UE::MLDeformer::SMLDeformerDebugSelectionWidget::Construct::__anonbcf5e4a80602

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerDebugSelectionWidget.cpp, строка 134 · function

```
UE::MLDeformer::SMLDeformerDebugSelectionWidget::Construct::__anonbcf5e4a80602(UWorld* World)
```

Лямбда AST · строки 134–134

```
134 Захват лямбды — [this]
134 Вызывает Refresh()
```

<a id="sym-79538"></a>

## UE::MLDeformer::SMLDeformerDebugSelectionWidget::Construct::__anonbcf5e4a80702

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerDebugSelectionWidget.cpp, строка 136 · function

```
UE::MLDeformer::SMLDeformerDebugSelectionWidget::Construct::__anonbcf5e4a80702(UGameInstance*)
```

Лямбда AST · строки 136–136

```
136 Захват лямбды — [this]
136 Вызывает Refresh()
```

<a id="sym-79539"></a>

## UE::MLDeformer::SMLDeformerDebugSelectionWidget::Construct::__anonbcf5e4a80802

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerDebugSelectionWidget.cpp, строка 137 · function

```
UE::MLDeformer::SMLDeformerDebugSelectionWidget::Construct::__anonbcf5e4a80802(bool bSimulating)
```

Лямбда AST · строки 137–137

```
137 Захват лямбды — [this]
137 Вызывает Refresh()
```

<a id="sym-79540"></a>

## UE::MLDeformer::SMLDeformerDebugSelectionWidget::Construct::__anonbcf5e4a80902

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerDebugSelectionWidget.cpp, строка 138 · function

```
UE::MLDeformer::SMLDeformerDebugSelectionWidget::Construct::__anonbcf5e4a80902(bool bSimulating)
```

Лямбда AST · строки 138–138

```
138 Захват лямбды — [this]
138 Вызывает Refresh()
```

<a id="sym-79541"></a>

## UE::MLDeformer::SMLDeformerDebugSelectionWidget::Construct::__anonbcf5e4a80a02

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerDebugSelectionWidget.cpp, строка 139 · function

```
UE::MLDeformer::SMLDeformerDebugSelectionWidget::Construct::__anonbcf5e4a80a02(bool bSimulating)
```

Лямбда AST · строки 139–139

```
139 Захват лямбды — [this]
139 Вызывает Refresh()
```

<a id="sym-79542"></a>

## UE::MLDeformer::SMLDeformerDebugSelectionWidget::Construct::__anonbcf5e4a80b02

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerDebugSelectionWidget.cpp, строка 140 · function

```
UE::MLDeformer::SMLDeformerDebugSelectionWidget::Construct::__anonbcf5e4a80b02(bool bSimulating)
```

Лямбда AST · строки 140–140

```
140 Захват лямбды — [this]
140 Вызывает Refresh()
```

<a id="sym-79543"></a>

## UE::MLDeformer::SMLDeformerDebugSelectionWidget::Construct::__anonbcf5e4a80c02

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerDebugSelectionWidget.cpp, строка 141 · function

```
UE::MLDeformer::SMLDeformerDebugSelectionWidget::Construct::__anonbcf5e4a80c02(bool bSimulating)
```

Лямбда AST · строки 141–141

```
141 Захват лямбды — [this]
141 Вызывает Refresh()
```

<a id="sym-79544"></a>

## UE::MLDeformer::SMLDeformerDebugSelectionWidget::Construct::__anonbcf5e4a80d02

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerDebugSelectionWidget.cpp, строка 142 · function

```
UE::MLDeformer::SMLDeformerDebugSelectionWidget::Construct::__anonbcf5e4a80d02()
```

Лямбда AST · строки 142–142

```
142 Захват лямбды — [this]
142 Вызывает Refresh()
```

<a id="sym-79545"></a>

## UE::MLDeformer::SMLDeformerDebugSelectionWidget::Construct::__anonbcf5e4a80e02

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerDebugSelectionWidget.cpp, строка 143 · function

```
UE::MLDeformer::SMLDeformerDebugSelectionWidget::Construct::__anonbcf5e4a80e02(UObject*, const TArray<AActor*>&)
```

Лямбда AST · строки 143–143

```
143 Захват лямбды — [this]
143 Вызывает Refresh()
```

<a id="sym-79546"></a>

## UE::MLDeformer::SMLDeformerDebugSelectionWidget::Construct::__anonbcf5e4a80f02

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerDebugSelectionWidget.cpp, строка 144 · function

```
UE::MLDeformer::SMLDeformerDebugSelectionWidget::Construct::__anonbcf5e4a80f02()
```

Лямбда AST · строки 144–144

```
144 Захват лямбды — [this]
144 Вызывает Refresh()
```

<a id="sym-79547"></a>

## UE::MLDeformer::SMLDeformerDebugSelectionWidget::Construct::__anonbcf5e4a81002

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerDebugSelectionWidget.cpp, строка 145 · function

```
UE::MLDeformer::SMLDeformerDebugSelectionWidget::Construct::__anonbcf5e4a81002(bool bSimulating)
```

Лямбда AST · строки 145–145

```
145 Захват лямбды — [this]
145 Вызывает Refresh()
```

<a id="sym-79548"></a>

## UE::MLDeformer::SMLDeformerDebugSelectionWidget::Construct::__anonbcf5e4a81102

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerDebugSelectionWidget.cpp, строка 147 · function

```
UE::MLDeformer::SMLDeformerDebugSelectionWidget::Construct::__anonbcf5e4a81102(UObject* NewSelection)
```

Лямбда AST · строки 147–147

```
147 Захват лямбды — [this]
147 Вызывает Refresh()
```

<a id="sym-79549"></a>

## UE::MLDeformer::SMLDeformerDebugSelectionWidget::Construct::__anonbcf5e4a81202

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerDebugSelectionWidget.cpp, строка 148 · function

```
UE::MLDeformer::SMLDeformerDebugSelectionWidget::Construct::__anonbcf5e4a81202(UObject* NewSelection)
```

Лямбда AST · строки 148–148

```
148 Захват лямбды — [this]
148 Вызывает Refresh()
```

<a id="sym-79550"></a>

## UE::MLDeformer::SMLDeformerDebugSelectionWidget::Construct::__anonbcf5e4a81302

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerDebugSelectionWidget.cpp, строка 149 · function

```
UE::MLDeformer::SMLDeformerDebugSelectionWidget::Construct::__anonbcf5e4a81302()
```

Лямбда AST · строки 149–149

```
149 Захват лямбды — [this]
149 Вызывает Refresh()
```

<a id="sym-79551"></a>

## UE::MLDeformer::SMLDeformerDebugSelectionWidget::GetComboBoxText

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerDebugSelectionWidget.cpp, строка 152 · function

```
FText UE::MLDeformer::SMLDeformerDebugSelectionWidget::GetComboBoxText() const
```

AST · строки 152–162

```
154 Если (!IsDebuggingDisabled())
156   Если (ActiveDebugActor.IsValid() && !DebugActorName.IsEmpty())
158     Возвращает DebugActorName
161 Возвращает LOCTEXT("EditorPreviewText", "Editor Preview (Debug Disabled)")
```

<a id="sym-79552"></a>

## UE::MLDeformer::SMLDeformerDebugSelectionWidget::IsDebuggingDisabled

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerDebugSelectionWidget.cpp, строка 164 · function

```
bool UE::MLDeformer::SMLDeformerDebugSelectionWidget::IsDebuggingDisabled() const
```

AST · строки 164–167

```
166 Возвращает Actors.IsEmpty() || !ActiveDebugActor.IsValid() || !IsValid(ActiveDebugActor->Actor)
```

<a id="sym-79553"></a>

## UE::MLDeformer::SMLDeformerDebugSelectionWidget::Refresh

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerDebugSelectionWidget.cpp, строка 169 · function

```
void UE::MLDeformer::SMLDeformerDebugSelectionWidget::Refresh()
```

AST · строки 169–173

```
171 Записывает в DebugActorName значение FText()
172 Вызывает RefreshActorList()
```

<a id="sym-79554"></a>

## UE::MLDeformer::SMLDeformerDebugSelectionWidget::GetDebugActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerDebugSelectionWidget.cpp, строка 175 · function

```
AActor * UE::MLDeformer::SMLDeformerDebugSelectionWidget::GetDebugActor() const
```

AST · строки 175–178

```
177 Возвращает !DebugActorName.IsEmpty() && ActiveDebugActor.IsValid() && IsValid(ActiveDebugActor->Actor) ? ActiveDebugActor->Actor.Get() : nullptr
```

<a id="sym-79555"></a>

## UE::MLDeformer::SMLDeformerDebugSelectionWidget::OnGenerateActorComboBoxItemWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerDebugSelectionWidget.cpp, строка 180 · function

```
TSharedRef<SWidget> UE::MLDeformer::SMLDeformerDebugSelectionWidget::OnGenerateActorComboBoxItemWidget(TSharedPtr<FMLDeformerDebugActor> Item)
```

AST · строки 180–279

```
183 Объявляет — const AActor* Actor = Item.IsValid() ? Item->Actor.Get () : nullptr;
184 Объявляет — FText ActorName = Actor ? FText::FromString(Actor->GetName()) : LOCTEXT("DestroyedActorText", "<Destroyed>");
186 Объявляет — const UWorld* World = Actor ? Actor->GetWorld() : nullptr;
187 Объявляет — FText WorldName = World ? FText::FromString(GetDebugStringForWorld(World)) : LOCTEXT("DestroyedWorldText", "<Destroyed>");
189 Объявляет — const FLinearColor ActiveColor = FMLDeformerEditorStyle::Get().GetColor("MLDeformer.Debug.ActiveDebugColor");
190 Объявляет — const FLinearColor EditorSelectedMarkColor = FMLDeformerEditorStyle::Get().GetColor("MLDeformer.Debug.EditorSelectedMarkColor");
193 Если (Actor == nullptr)
195   Записывает в ActorName значение LOCTEXT("DebugDisabledActorText", "Editor Preview (Disable Debug)")
196   Записывает в WorldName значение LOCTEXT("DebugDisabledWorldText", "Editor Preview World")
199 Объявляет — TSharedPtr<SWidget> ItemWidget = SNew(SGridPanel) +SGridPanel::Slot(0, 0) .Padding(2.0f) .HAlign(EHorizontalAlignment::HAlign_Right) [ SNew(STextBlock) .Text(LOCTEXT("ActorName", "Actor:")) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] +SGridPanel::Slot(1, 0) .Padding(2.0f) .HAlign(EHorizontalAlignment::HAlign_Left) [ SNew(STextBlock) .Text(ActorName) .Font_Lambda ( [Item]() { if (Item.IsValid() && Item->bSelectedInEngine) { return FAppStyle::GetFontStyle(TEXT("NormalFontBold")); } return FAppStyle::GetFontStyle(TEXT("NormalFont")); } ) .ColorAndOpacity_Lambda ( [this, Item, ActiveColor]() { const AActor* ItemActor = Item.IsValid() ? Item->Actor.Get() : nullptr; return (ActiveDebugActor.IsValid() && ActiveDebugActor->Actor == ItemActor) || (!ItemActor && DebugActorName.IsEmpty()) ? ActiveColor : FSlateColor::UseForeground(); } ) ] +SGridPanel::Slot(2, 0) .Padding(2.0f) .HAlign(EHorizontalAlignment::HAlign_Left) [ SNew(STextBlock) .Text_Lambda ( [Item]() { if (Item.IsValid() && Item->bSelectedInEngine) { return LOCTEXT("SelectedText", "(Selected)"); } return FText(); } ) .TextStyle(FAppStyle::Get(), "RichTextBlock.Bold") .ColorAndOpacity(EditorSelectedMarkColor) ] +SGridPanel::Slot(0, 1) .Padding(2.0f) .HAlign(EHorizontalAlignment::HAlign_Right) [ SNew(STextBlock) .Text(LOCTEXT("WorldName", "World:")) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] +SGridPanel::Slot(1, 1) .Padding(2.0f) .HAlign(EHorizontalAlignment::HAlign_Left) [ SNew(STextBlock) .Text(WorldName) .ColorAndOpacity_Lambda ( [this, Item, ActiveColor]() { const TObjectPtr<AActor> ItemActor = Item.IsValid() ? Item->Actor : nullptr; return (ActiveDebugActor.IsValid() && ActiveDebugActor->Actor == ItemActor) || (!ItemActor && DebugActorName.IsEmpty()) ? ActiveColor : FSlateColor::UseForeground(); } ) ];
278 Возвращает ItemWidget.ToSharedRef()
```

<a id="sym-79556"></a>

## UE::MLDeformer::SMLDeformerDebugSelectionWidget::OnGenerateActorComboBoxItemWidget::__anonbcf5e4a81402

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerDebugSelectionWidget.cpp, строка 218 · function

```
UE::MLDeformer::SMLDeformerDebugSelectionWidget::OnGenerateActorComboBoxItemWidget::__anonbcf5e4a81402()
```

Лямбда AST · строки 218–224

```
217 Захват лямбды — [Item]
219 Если (Item.IsValid() && Item->bSelectedInEngine)
221   Возвращает FAppStyle::GetFontStyle(TEXT("NormalFontBold"))
223 Возвращает FAppStyle::GetFontStyle(TEXT("NormalFont"))
```

<a id="sym-79557"></a>

## UE::MLDeformer::SMLDeformerDebugSelectionWidget::OnGenerateActorComboBoxItemWidget::__anonbcf5e4a81502

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerDebugSelectionWidget.cpp, строка 229 · function

```
UE::MLDeformer::SMLDeformerDebugSelectionWidget::OnGenerateActorComboBoxItemWidget::__anonbcf5e4a81502()
```

Лямбда AST · строки 229–232

```
228 Захват лямбды — [this, Item, ActiveColor]
230 Объявляет — const AActor* ItemActor = Item.IsValid() ? Item->Actor.Get() : nullptr;
231 Возвращает (ActiveDebugActor.IsValid() && ActiveDebugActor->Actor == ItemActor) || (!ItemActor && DebugActorName.IsEmpty()) ? ActiveColor : FSlateColor::UseForeground()
```

<a id="sym-79558"></a>

## UE::MLDeformer::SMLDeformerDebugSelectionWidget::OnGenerateActorComboBoxItemWidget::__anonbcf5e4a81602

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerDebugSelectionWidget.cpp, строка 243 · function

```
UE::MLDeformer::SMLDeformerDebugSelectionWidget::OnGenerateActorComboBoxItemWidget::__anonbcf5e4a81602()
```

Лямбда AST · строки 243–249

```
242 Захват лямбды — [Item]
244 Если (Item.IsValid() && Item->bSelectedInEngine)
246   Возвращает LOCTEXT("SelectedText", "(Selected)")
248 Возвращает FText()
```

<a id="sym-79559"></a>

## UE::MLDeformer::SMLDeformerDebugSelectionWidget::OnGenerateActorComboBoxItemWidget::__anonbcf5e4a81702

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerDebugSelectionWidget.cpp, строка 271 · function

```
UE::MLDeformer::SMLDeformerDebugSelectionWidget::OnGenerateActorComboBoxItemWidget::__anonbcf5e4a81702()
```

Лямбда AST · строки 271–274

```
270 Захват лямбды — [this, Item, ActiveColor]
272 Объявляет — const TObjectPtr<AActor> ItemActor = Item.IsValid() ? Item->Actor : nullptr;
273 Возвращает (ActiveDebugActor.IsValid() && ActiveDebugActor->Actor == ItemActor) || (!ItemActor && DebugActorName.IsEmpty()) ? ActiveColor : FSlateColor::UseForeground()
```

<a id="sym-79560"></a>

## UE::MLDeformer::SMLDeformerDebugSelectionWidget::OnActorSelectionChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerDebugSelectionWidget.cpp, строка 281 · function

```
void UE::MLDeformer::SMLDeformerDebugSelectionWidget::OnActorSelectionChanged(TSharedPtr<FMLDeformerDebugActor> Item,ESelectInfo::Type SelectInfo)
```

AST · строки 281–300

```
283 Записывает в ActiveDebugActor значение Item
284 Если (!Item.IsValid() || !IsValid(Item->Actor))
286   Записывает в DebugActorName значение FText()
288 Иначе
290   Если (IsValid(Item->Actor))
292     Записывает в DebugActorName значение IsValid(Item->Actor) ? FText::FromString(Item->Actor->GetName()) : FText()
296 Если (MLDeformerEditor && MLDeformerEditor->GetActiveModel())
298   Вызывает MLDeformerEditor->GetActiveModel()->OnDebugActorChanged(ActiveDebugActor.IsValid() ? ActiveDebugActor->Actor : nullptr)
```

<a id="sym-79561"></a>

## UE::MLDeformer::SMLDeformerDebugSelectionWidget::GetDebugActorsForWorld

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerDebugSelectionWidget.cpp, строка 302 · function

```
TArray<TSharedPtr<FMLDeformerDebugActor>> UE::MLDeformer::SMLDeformerDebugSelectionWidget::GetDebugActorsForWorld(TObjectPtr<UWorld> World) const
```

AST · строки 302–332

```
304 Объявляет — TArray<TSharedPtr<FMLDeformerDebugActor>> Results;
306 Объявляет — FMLDeformerEditorModel* ActiveModel = MLDeformerEditor->GetActiveModel();
307 Объявляет — UMLDeformerModel* Model = ActiveModel ? ActiveModel->GetModel() : nullptr;
308 Объявляет — USkeletalMesh* ModelSkeletalMesh = Model ? Model->GetSkeletalMesh() : nullptr;
309 Если (!Model || !ModelSkeletalMesh)
311   Возвращает Results
315 Цикл — for (TObjectIterator<AActor> It; It; ++It)
318   Объявляет — AActor* Actor = *It;
319   Если (IsValid(Actor) && Actor->GetOuter() && Actor->GetWorld() == World)
321     Если (Model->IsCompatibleDebugActor(Actor))
323       Объявляет — TSharedPtr<FMLDeformerDebugActor> NewActor = MakeShared<FMLDeformerDebugActor>();
324       Записывает в NewActor->Actor значение Actor
325       Записывает в NewActor->bSelectedInEngine значение false
326       Вызывает Results.Emplace(NewActor)
331 Возвращает MoveTemp(Results)
```

<a id="sym-79562"></a>

## UE::MLDeformer::SMLDeformerDebugSelectionWidget::RefreshActorList

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerDebugSelectionWidget.cpp, строка 334 · function

```
void UE::MLDeformer::SMLDeformerDebugSelectionWidget::RefreshActorList()
```

AST · строки 334–368

```
338 Вызывает Actors.Reset()
339 Объявляет — TSharedPtr<FMLDeformerDebugActor> PreviewItem = MakeShared<FMLDeformerDebugActor>();
340 Вызывает Actors.Emplace(PreviewItem)
343 Объявляет — const TArray<TObjectPtr<UWorld>> Worlds = GetDebugWorlds();
344 Перебор — for (UWorld* World : Worlds)
346   Если (IsValidDebugWorld(World))
348     Вызывает Actors.Append(GetDebugActorsForWorld(World))
353 Вызывает UpdateDebugActorSelectedFlags()
356 Перебор — for (const TSharedPtr<FMLDeformerDebugActor>& CurActor : Actors)
358   Объявляет — const AActor* ActiveActorObject = ActiveDebugActor.IsValid() ? ActiveDebugActor->Actor.Get() : nullptr;
359   Если (CurActor.IsValid() && CurActor->Actor.Get() == ActiveActorObject)
361     Вызывает ActorComboBox->SetSelectedItem(CurActor)
362     Завершает вызов без значения
366 Записывает в DebugActorName значение FText()
367 Вызывает ActorComboBox->SetSelectedItem(PreviewItem)
```

<a id="sym-79563"></a>

## UE::MLDeformer::SMLDeformerDebugSelectionWidget::UpdateDebugActorSelectedFlags

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerDebugSelectionWidget.cpp, строка 370 · function

```
void UE::MLDeformer::SMLDeformerDebugSelectionWidget::UpdateDebugActorSelectedFlags()
```

AST · строки 370–430

```
373 Перебор — for (TSharedPtr<FMLDeformerDebugActor>& DebugActor : Actors)
375   Если (DebugActor.IsValid())
377     Записывает в DebugActor->bSelectedInEngine значение false
382 Объявляет — const USelection* ActiveDebugActors = GEditor->GetSelectedActors();
383 Если (ActiveDebugActors != nullptr)
387   Цикл — for (int32 Index = ActiveDebugActors->Num() - 1; Index >= 0; --Index)
390     Объявляет — const UObject* Object = ActiveDebugActors->GetSelectedObject(Index);
391     Если (Object == nullptr)
393       Переходит к следующей итерации — continue;
397     Объявляет — const AActor* Actor = Cast<AActor>(Object);
398     Если (Actor == nullptr)
400       Переходит к следующей итерации — continue;
404     Объявляет — const TSharedPtr<FMLDeformerDebugActor>* DebugActor = Actors.FindByPredicate ( [Actor](const TSharedPtr<FMLDeformerDebugActor>& DebugActor) { if (DebugActor.IsValid()) { return DebugActor->Actor == Actor; } return false; } );
417     Если (!DebugActor)
419       Переходит к следующей итерации — continue;
423     Если ((*DebugActor).IsValid())
425       Записывает в (*DebugActor)->bSelectedInEngine значение true
426       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-79564"></a>

## UE::MLDeformer::SMLDeformerDebugSelectionWidget::UpdateDebugActorSelectedFlags::__anonbcf5e4a81802

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerDebugSelectionWidget.cpp, строка 407 · function

```
UE::MLDeformer::SMLDeformerDebugSelectionWidget::UpdateDebugActorSelectedFlags::__anonbcf5e4a81802(const TSharedPtr<FMLDeformerDebugActor>& DebugActor)
```

Лямбда AST · строки 407–413

```
406 Захват лямбды — [Actor]
408 Если (DebugActor.IsValid())
410   Возвращает DebugActor->Actor == Actor
412 Возвращает false
```

<a id="sym-79565"></a>

## UE::MLDeformer::SMLDeformerDebugSelectionWidget::SLATE_BEGIN_ARGS

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerDebugSelectionWidget.h, строка 42 · function

```
UE::MLDeformer::SMLDeformerDebugSelectionWidget::SLATE_BEGIN_ARGS(SMLDeformerDebugSelectionWidget)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-79566"></a>

## UE::MLDeformer::SMLDeformerDebugSelectionWidget::SLATE_ARGUMENT

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerDebugSelectionWidget.h, строка 43 · prototype

```
UE::MLDeformer::SMLDeformerDebugSelectionWidget::SLATE_ARGUMENT(FMLDeformerEditorToolkit *,MLDeformerEditor)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-79567"></a>

## UE::MLDeformer::SMLDeformerDebugSelectionWidget::Refresh

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerDebugSelectionWidget.h, строка 49 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerDebugSelectionWidget::Refresh()
```

[Разбор связанной реализации](symbols-0080.md#sym-79553)

Комментарий исходника

```
Refresh the list of debuggable actors in the combobox.
```

<a id="sym-79568"></a>

## UE::MLDeformer::SMLDeformerDebugSelectionWidget::GetDebugActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerDebugSelectionWidget.h, строка 52 · prototype

```
UE_API AActor * UE::MLDeformer::SMLDeformerDebugSelectionWidget::GetDebugActor() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79554)

Комментарий исходника

```
Get the current actor we're debugging, or a nullptr when debugging is disabled.
```

<a id="sym-79569"></a>

## UE::MLDeformer::SMLDeformerDebugSelectionWidget::GetActors

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerDebugSelectionWidget.h, строка 54 · function

```
const TArray<TSharedPtr<FMLDeformerDebugActor>> & UE::MLDeformer::SMLDeformerDebugSelectionWidget::GetActors() const
```

Границы Ctags · строки 54–54

```
54 Возвращает Actors
```

<a id="sym-79570"></a>

## UE::MLDeformer::SMLDeformerDebugSelectionWidget::OnGenerateActorComboBoxItemWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerDebugSelectionWidget.h, строка 57 · prototype

```
UE_API TSharedRef<SWidget> UE::MLDeformer::SMLDeformerDebugSelectionWidget::OnGenerateActorComboBoxItemWidget(TSharedPtr<FMLDeformerDebugActor> Item)
```

[Разбор связанной реализации](symbols-0080.md#sym-79555)

<a id="sym-79571"></a>

## UE::MLDeformer::SMLDeformerDebugSelectionWidget::GetDebugActorsForWorld

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerDebugSelectionWidget.h, строка 58 · prototype

```
UE_API TArray<TSharedPtr<FMLDeformerDebugActor>> UE::MLDeformer::SMLDeformerDebugSelectionWidget::GetDebugActorsForWorld(TObjectPtr<UWorld> World) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79561)

<a id="sym-79572"></a>

## UE::MLDeformer::SMLDeformerDebugSelectionWidget::GetComboBoxText

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerDebugSelectionWidget.h, строка 59 · prototype

```
UE_API FText UE::MLDeformer::SMLDeformerDebugSelectionWidget::GetComboBoxText() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79551)

<a id="sym-79573"></a>

## UE::MLDeformer::SMLDeformerDebugSelectionWidget::OnActorSelectionChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerDebugSelectionWidget.h, строка 60 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerDebugSelectionWidget::OnActorSelectionChanged(TSharedPtr<FMLDeformerDebugActor> Item,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0080.md#sym-79560)

<a id="sym-79574"></a>

## UE::MLDeformer::SMLDeformerDebugSelectionWidget::RefreshActorList

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerDebugSelectionWidget.h, строка 61 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerDebugSelectionWidget::RefreshActorList()
```

[Разбор связанной реализации](symbols-0080.md#sym-79562)

<a id="sym-79575"></a>

## UE::MLDeformer::SMLDeformerDebugSelectionWidget::UpdateDebugActorSelectedFlags

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerDebugSelectionWidget.h, строка 62 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerDebugSelectionWidget::UpdateDebugActorSelectedFlags()
```

[Разбор связанной реализации](symbols-0080.md#sym-79563)

<a id="sym-79576"></a>

## UE::MLDeformer::SMLDeformerDebugSelectionWidget::IsDebuggingDisabled

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerDebugSelectionWidget.h, строка 63 · prototype

```
UE_API bool UE::MLDeformer::SMLDeformerDebugSelectionWidget::IsDebuggingDisabled() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79552)

<a id="sym-79577"></a>

## UE::MLDeformer::FMLDeformerInputBoneTreeElement::MakeTreeRowWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputBonesWidget.cpp, строка 24 · function

```
TSharedRef<ITableRow> UE::MLDeformer::FMLDeformerInputBoneTreeElement::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,TSharedRef<FMLDeformerInputBoneTreeElement> InTreeElement,TSharedPtr<SMLDeformerInputBoneTreeWidget> InTreeWidget)
```

Возвращает результат SNew с аргументами SMLDeformerInputBoneTreeRowWidget, InOwnerTable, InTreeElement, InTreeWidget. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает SNew(SMLDeformerInputBoneTreeRowWidget, InOwnerTable, InTreeElement, InTreeWidget)
```

<a id="sym-79578"></a>

## UE::MLDeformer::SMLDeformerInputBoneTreeWidget::Construct

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputBonesWidget.cpp, строка 29 · function

```
void UE::MLDeformer::SMLDeformerInputBoneTreeWidget::Construct(const FArguments & InArgs)
```

AST · строки 29–44

```
31 Записывает в InputBonesWidget значение InArgs._InputBonesWidget
33 Объявляет — STreeView<TSharedPtr<FMLDeformerInputBoneTreeElement>>::FArguments SuperArgs;
34 Вызывает SuperArgs.TreeItemsSource(&RootElements)
35 Вызывает SuperArgs.SelectionMode(ESelectionMode::Multi)
36 Вызывает SuperArgs.OnGenerateRow(this, &SMLDeformerInputBoneTreeWidget::MakeTableRowWidget)
37 Вызывает SuperArgs.OnGetChildren(this, &SMLDeformerInputBoneTreeWidget::HandleGetChildrenForTree)
38 Вызывает SuperArgs.OnSelectionChanged(this, &SMLDeformerInputBoneTreeWidget::OnSelectionChanged)
39 Вызывает SuperArgs.OnContextMenuOpening(this, &SMLDeformerInputBoneTreeWidget::OnContextMenuOpening)
40 Вызывает SuperArgs.HighlightParentNodesForSelection(false)
41 Вызывает SuperArgs.AllowInvisibleItemSelection(true)
43 Вызывает STreeView<TSharedPtr<FMLDeformerInputBoneTreeElement>>::Construct(SuperArgs)
```

<a id="sym-79579"></a>

## UE::MLDeformer::SMLDeformerInputBoneTreeWidget::OnSelectionChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputBonesWidget.cpp, строка 46 · function

```
void UE::MLDeformer::SMLDeformerInputBoneTreeWidget::OnSelectionChanged(TSharedPtr<FMLDeformerInputBoneTreeElement> Selection,ESelectInfo::Type SelectInfo)
```

AST · строки 46–54

```
48 Объявляет — TSharedPtr<SMLDeformerInputWidget> InputWidget = InputBonesWidget->GetInputWidget();
49 Вызывает check(InputWidget.IsValid())
50 Если (Selection.IsValid())
52   Вызывает InputWidget->OnSelectInputBone(Selection.IsValid() ? Selection->Name : NAME_None)
```

<a id="sym-79580"></a>

## UE::MLDeformer::SMLDeformerInputBoneTreeWidget::OnContextMenuOpening

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputBonesWidget.cpp, строка 56 · function

```
TSharedPtr<SWidget> UE::MLDeformer::SMLDeformerInputBoneTreeWidget::OnContextMenuOpening() const
```

AST · строки 56–97

```
58 Объявляет — const FMLDeformerInputBonesWidgetCommands& Actions = FMLDeformerInputBonesWidgetCommands::Get();
59 Объявляет — FMenuBuilder Menu(true, InputBonesWidget->GetInputWidget()->GetBonesCommandList());
60 Вызывает Menu.BeginSection("BoneActions", LOCTEXT("BoneActionsHeading", "Bone Actions"))
62 Вызывает Menu.AddMenuEntry(Actions.AddInputBones)
63 Вызывает Menu.AddMenuEntry(Actions.AddAnimatedBones)
65 Если (!GetSelectedItems().IsEmpty())
67   Вызывает Menu.AddSeparator()
68   Вызывает Menu.AddMenuEntry(Actions.DeleteInputBones)
71 Если (!GetRootElements().IsEmpty())
73   Вызывает Menu.AddMenuEntry(Actions.ClearInputBones)
76 Вызывает Menu.EndSection()
78 Объявляет — const FMLDeformerEditorModel* EditorModel = InputBonesWidget->EditorModel;
79 Вызывает InputBonesWidget->GetInputWidget()->AddInputBonesMenuItems(Menu)
81 Вызывает Menu.BeginSection("CopyPasteActions", LOCTEXT("CopyPasteActionsHeading", "Copy/Paste Actions"))
83 Если (!RootElements.IsEmpty())
85   Вызывает Menu.AddMenuEntry(Actions.CopyInputBones)
88 Объявляет — TSharedPtr<FJsonObject> JsonObject;
89 Если (InputBonesWidget->GetInputWidget()->HasValidClipBoardData(TEXT("InputBones"), JsonObject))
91   Вызывает Menu.AddMenuEntry(Actions.PasteInputBones)
94 Вызывает Menu.EndSection()
96 Возвращает Menu.MakeWidget()
```

<a id="sym-79581"></a>

## UE::MLDeformer::SMLDeformerInputBoneTreeWidget::HandleGetChildrenForTree

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputBonesWidget.cpp, строка 99 · function

```
void UE::MLDeformer::SMLDeformerInputBoneTreeWidget::HandleGetChildrenForTree(TSharedPtr<FMLDeformerInputBoneTreeElement> InItem,TArray<TSharedPtr<FMLDeformerInputBoneTreeElement>> & OutChildren)
```

AST · строки 99–102

```
101 Записывает в OutChildren значение InItem.Get()->Children
```

<a id="sym-79582"></a>

## UE::MLDeformer::SMLDeformerInputBoneTreeWidget::AddElement

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputBonesWidget.cpp, строка 104 · function

```
void UE::MLDeformer::SMLDeformerInputBoneTreeWidget::AddElement(TSharedPtr<FMLDeformerInputBoneTreeElement> Element,TSharedPtr<FMLDeformerInputBoneTreeElement> ParentElement)
```

AST · строки 104–114

```
106 Если (!ParentElement)
108   Вызывает RootElements.Add(Element)
110 Иначе
112   Вызывает ParentElement->Children.Add(Element)
```

<a id="sym-79583"></a>

## UE::MLDeformer::SMLDeformerInputBoneTreeWidget::RecursiveSortElements

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputBonesWidget.cpp, строка 116 · function

```
void UE::MLDeformer::SMLDeformerInputBoneTreeWidget::RecursiveSortElements(TSharedPtr<FMLDeformerInputBoneTreeElement> Element)
```

AST · строки 116–144

```
118 Если (Element.IsValid())
120   Вызывает Element->Children.Sort( [](const TSharedPtr<FMLDeformerInputBoneTreeElement>& ItemA, const TSharedPtr<FMLDeformerInputBoneTreeElement>& ItemB) { return (ItemA->Name.ToString() < ItemB->Name.ToString()); })
126   Перебор — for (const TSharedPtr<FMLDeformerInputBoneTreeElement>& Child : Element->Children)
128     Вызывает RecursiveSortElements(Child)
131 Иначе
133   Вызывает RootElements.Sort( [](const TSharedPtr<FMLDeformerInputBoneTreeElement>& ItemA, const TSharedPtr<FMLDeformerInputBoneTreeElement>& ItemB) { return (ItemA->Name.ToString() < ItemB->Name.ToString()); })
139   Перебор — for (const TSharedPtr<FMLDeformerInputBoneTreeElement>& Child : RootElements)
141     Вызывает RecursiveSortElements(Child)
```

<a id="sym-79584"></a>

## UE::MLDeformer::SMLDeformerInputBoneTreeWidget::RecursiveSortElements::__anon4644f6420102

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputBonesWidget.cpp, строка 122 · function

```
UE::MLDeformer::SMLDeformerInputBoneTreeWidget::RecursiveSortElements::__anon4644f6420102(const TSharedPtr<FMLDeformerInputBoneTreeElement>& ItemA, const TSharedPtr<FMLDeformerInputBoneTreeElement>& ItemB)
```

Лямбда AST · строки 122–124

```
121 Захват лямбды — []
123 Возвращает (ItemA->Name.ToString() < ItemB->Name.ToString())
```

<a id="sym-79585"></a>

## UE::MLDeformer::SMLDeformerInputBoneTreeWidget::RecursiveSortElements::__anon4644f6420202

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputBonesWidget.cpp, строка 135 · function

```
UE::MLDeformer::SMLDeformerInputBoneTreeWidget::RecursiveSortElements::__anon4644f6420202(const TSharedPtr<FMLDeformerInputBoneTreeElement>& ItemA, const TSharedPtr<FMLDeformerInputBoneTreeElement>& ItemB)
```

Лямбда AST · строки 135–137

```
134 Захват лямбды — []
136 Возвращает (ItemA->Name.ToString() < ItemB->Name.ToString())
```

<a id="sym-79586"></a>

## UE::MLDeformer::SMLDeformerInputBoneTreeWidget::RefreshElements

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputBonesWidget.cpp, строка 146 · function

```
void UE::MLDeformer::SMLDeformerInputBoneTreeWidget::RefreshElements(const TArray<FName> & BoneNames,const FReferenceSkeleton * RefSkeleton)
```

AST · строки 146–203

```
148 Вызывает RootElements.Reset()
150 Объявляет — const FSlateColor ErrorColor = FMLDeformerEditorStyle::Get().GetColor("MLDeformer.InputsWidget.ErrorColor");
153 Объявляет — const FString& FilterText = InputBonesWidget->FilterText;
154 Если (!RefSkeleton)
156   Перебор — for (const FName BoneName : BoneNames)
158     Если (FilterText.IsEmpty() || BoneName.ToString().Contains(FilterText))
160       Объявляет — TSharedPtr<FMLDeformerInputBoneTreeElement> Element = MakeShared<FMLDeformerInputBoneTreeElement>();
161       Записывает в Element->Name значение BoneName
162       Записывает в Element->TextColor значение ErrorColor
163       Вызывает RootElements.Add(Element)
167 Иначе
170   Объявляет — TMap<FName, TSharedPtr<FMLDeformerInputBoneTreeElement>> NameToElementMap;
171   Перебор — for (const FName BoneName : BoneNames)
173     Если (!BoneName.ToString().Contains(FilterText))
175       Переходит к следующей итерации — continue;
178     Объявляет — const int32 RefSkelBoneIndex = RefSkeleton->FindBoneIndex(BoneName);
179     Объявляет — TSharedPtr<FMLDeformerInputBoneTreeElement> Element = MakeShared<FMLDeformerInputBoneTreeElement>();
180     Записывает в Element->Name значение BoneName
181     Записывает в Element->TextColor значение (RefSkelBoneIndex != INDEX_NONE) ? FSlateColor::UseForeground() : ErrorColor
182     Вызывает NameToElementMap.Add(BoneName, Element)
186   Перебор — for (auto& Element : NameToElementMap)
188     Объявляет — TSharedPtr<FMLDeformerInputBoneTreeElement> ParentElement = FindParentElementForBone(Element.Key, *RefSkeleton, NameToElementMap);
189     Если (ParentElement.IsValid())
191       Вызывает ParentElement->Children.Add(Element.Value)
193     Иначе
195       Вызывает RootElements.Add(Element.Value)
198     Вызывает SetItemExpansion(Element.Value, true)
202 Вызывает RecursiveSortElements(TSharedPtr<FMLDeformerInputBoneTreeElement>())
```

<a id="sym-79587"></a>

## UE::MLDeformer::SMLDeformerInputBoneTreeWidget::FindParentElementForBone

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputBonesWidget.cpp, строка 205 · function

```
TSharedPtr<FMLDeformerInputBoneTreeElement> UE::MLDeformer::SMLDeformerInputBoneTreeWidget::FindParentElementForBone(FName BoneName,const FReferenceSkeleton & RefSkeleton,const TMap<FName,TSharedPtr<FMLDeformerInputBoneTreeElement>> & NameToElementMap) const
```

AST · строки 205–225

```
207 Объявляет — const int32 BoneIndex = RefSkeleton.FindBoneIndex(BoneName);
208 Если (BoneIndex != INDEX_NONE)
210   Объявляет — int32 ParentIndex = RefSkeleton.GetParentIndex(BoneIndex);
211   Цикл с условием — while (ParentIndex != INDEX_NONE)
213     Объявляет — const FName ParentName = RefSkeleton.GetBoneName(ParentIndex);
214     Объявляет — const TSharedPtr<FMLDeformerInputBoneTreeElement>* ParentElementPtr = NameToElementMap.Find(ParentName);
215     Если (ParentElementPtr)
217       Возвращает *ParentElementPtr
220     Записывает в ParentIndex значение RefSkeleton.GetParentIndex(ParentIndex)
224 Возвращает TSharedPtr<FMLDeformerInputBoneTreeElement>()
```

<a id="sym-79588"></a>

## UE::MLDeformer::SMLDeformerInputBoneTreeWidget::MakeTableRowWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputBonesWidget.cpp, строка 227 · function

```
TSharedRef<ITableRow> UE::MLDeformer::SMLDeformerInputBoneTreeWidget::MakeTableRowWidget(TSharedPtr<FMLDeformerInputBoneTreeElement> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 227–230

```
229 Возвращает InItem->MakeTreeRowWidget(OwnerTable, InItem.ToSharedRef(), SharedThis(this))
```

<a id="sym-79589"></a>

## UE::MLDeformer::SMLDeformerInputBoneTreeWidget::OnKeyDown

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputBonesWidget.cpp, строка 232 · function

```
FReply UE::MLDeformer::SMLDeformerInputBoneTreeWidget::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 232–241

```
234 Объявляет — TSharedPtr<FUICommandList> BonesCommandList = InputBonesWidget->GetInputWidget()->GetBonesCommandList();
235 Если (InputBonesWidget.IsValid() && BonesCommandList.IsValid() && BonesCommandList->ProcessCommandBindings(InKeyEvent))
237   Возвращает FReply::Handled()
240 Возвращает STreeView<TSharedPtr<FMLDeformerInputBoneTreeElement>>::OnKeyDown(InGeometry, InKeyEvent)
```

<a id="sym-79590"></a>

## UE::MLDeformer::SMLDeformerInputBoneTreeWidget::RecursiveAddNames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputBonesWidget.cpp, строка 243 · function

```
void UE::MLDeformer::SMLDeformerInputBoneTreeWidget::RecursiveAddNames(const FMLDeformerInputBoneTreeElement & Element,TArray<FName> & OutNames) const
```

AST · строки 243–250

```
245 Вызывает OutNames.Add(Element.Name)
246 Перебор — for (const TSharedPtr<FMLDeformerInputBoneTreeElement>& ChildElement : Element.Children)
248   Вызывает RecursiveAddNames(*ChildElement, OutNames)
```

<a id="sym-79591"></a>

## UE::MLDeformer::SMLDeformerInputBoneTreeWidget::ExtractAllElementNames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputBonesWidget.cpp, строка 252 · function

```
TArray<FName> UE::MLDeformer::SMLDeformerInputBoneTreeWidget::ExtractAllElementNames() const
```

AST · строки 252–260

```
254 Объявляет — TArray<FName> Names;
255 Перебор — for (const TSharedPtr<FMLDeformerInputBoneTreeElement>& Element : RootElements)
257   Вызывает RecursiveAddNames(*Element, Names)
259 Возвращает MoveTemp(Names)
```

<a id="sym-79592"></a>

## UE::MLDeformer::SMLDeformerInputBoneTreeRowWidget::Construct

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputBonesWidget.cpp, строка 262 · function

```
void UE::MLDeformer::SMLDeformerInputBoneTreeRowWidget::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTable,TSharedRef<FMLDeformerInputBoneTreeElement> InTreeElement,TSharedPtr<SMLDeformerInputBoneTreeWidget> InTreeView)
```

AST · строки 262–284

```
264 Записывает в WeakTreeElement значение InTreeElement
266 Вызывает STableRow<TSharedPtr<FMLDeformerInputBoneTreeElement>>::Construct ( STableRow<TSharedPtr<FMLDeformerInputBoneTreeElement>>::FArguments() .ShowWires(true) .Content() [ SNew(STextBlock) .Text(this, &SMLDeformerInputBoneTreeRowWidget::GetName) .ColorAndOpacity_Lambda ( [this]() { return WeakTreeElement.IsValid() ? WeakTreeElement.Pin()->TextColor : FSlateColor::UseForeground(); } ) ], OwnerTable )
```

<a id="sym-79593"></a>

## UE::MLDeformer::SMLDeformerInputBoneTreeRowWidget::Construct::__anon4644f6420302

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputBonesWidget.cpp, строка 277 · function

```
UE::MLDeformer::SMLDeformerInputBoneTreeRowWidget::Construct::__anon4644f6420302()
```

Лямбда AST · строки 277–279

```
276 Захват лямбды — [this]
278 Возвращает WeakTreeElement.IsValid() ? WeakTreeElement.Pin()->TextColor : FSlateColor::UseForeground()
```

<a id="sym-79594"></a>

## UE::MLDeformer::SMLDeformerInputBoneTreeRowWidget::GetName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputBonesWidget.cpp, строка 286 · function

```
FText UE::MLDeformer::SMLDeformerInputBoneTreeRowWidget::GetName() const
```

AST · строки 286–293

```
288 Если (WeakTreeElement.IsValid())
290   Возвращает FText::FromName(WeakTreeElement.Pin()->Name)
292 Возвращает FText()
```

<a id="sym-79595"></a>

## UE::MLDeformer::SMLDeformerInputBonesWidget::Construct

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputBonesWidget.cpp, строка 295 · function

```
void UE::MLDeformer::SMLDeformerInputBonesWidget::Construct(const FArguments & InArgs)
```

AST · строки 295–324

```
297 Записывает в EditorModel значение InArgs._EditorModel
298 Записывает в InputWidget значение InArgs._InputWidget
300 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SSearchBox) .HintText(LOCTEXT("BonesSearchBoxHint", "Search Bones")) .OnTextChanged(this, &SMLDeformerInputBonesWidget::OnFilterTextChanged) .Visibility_Lambda( [this]() { return (EditorModel->GetEditorInputInfo()->GetNumBones() > 0) ? EVisibility::Visible : EVisibility::Collapsed; }) ] +SVerticalBox::Slot() .MinHeight(75.0f) [ SAssignNew(TreeWidget, SMLDeformerInputBoneTreeWidget) .InputBonesWidget(SharedThis(this)) ] ]
323 Вызывает RefreshTree(false)
```

<a id="sym-79596"></a>

## UE::MLDeformer::SMLDeformerInputBonesWidget::Construct::__anon4644f6420402

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputBonesWidget.cpp, строка 311 · function

```
UE::MLDeformer::SMLDeformerInputBonesWidget::Construct::__anon4644f6420402()
```

Лямбда AST · строки 311–313

```
310 Захват лямбды — [this]
312 Возвращает (EditorModel->GetEditorInputInfo()->GetNumBones() > 0) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-79597"></a>

## UE::MLDeformer::SMLDeformerInputBonesWidget::OnFilterTextChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputBonesWidget.cpp, строка 326 · function

```
void UE::MLDeformer::SMLDeformerInputBonesWidget::OnFilterTextChanged(const FText & InFilterText)
```

AST · строки 326–330

```
328 Записывает в FilterText значение InFilterText.ToString()
329 Вызывает RefreshTree(false)
```

<a id="sym-79598"></a>

## UE::MLDeformer::SMLDeformerInputBonesWidget::BindCommands

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputBonesWidget.cpp, строка 332 · function

```
void UE::MLDeformer::SMLDeformerInputBonesWidget::BindCommands(TSharedPtr<FUICommandList> CommandList)
```

AST · строки 332–341

```
334 Объявляет — const FMLDeformerInputBonesWidgetCommands& Commands = FMLDeformerInputBonesWidgetCommands::Get();
335 Вызывает CommandList->MapAction(Commands.AddInputBones, FExecuteAction::CreateSP(this, &SMLDeformerInputBonesWidget::OnAddInputBones))
336 Вызывает CommandList->MapAction(Commands.DeleteInputBones, FExecuteAction::CreateSP(this, &SMLDeformerInputBonesWidget::OnDeleteInputBones))
337 Вызывает CommandList->MapAction(Commands.ClearInputBones, FExecuteAction::CreateSP(this, &SMLDeformerInputBonesWidget::OnClearInputBones))
338 Вызывает CommandList->MapAction(Commands.AddAnimatedBones, FExecuteAction::CreateSP(this, &SMLDeformerInputBonesWidget::OnAddAnimatedBones))
339 Вызывает CommandList->MapAction(Commands.CopyInputBones, FExecuteAction::CreateSP(this, &SMLDeformerInputBonesWidget::OnCopyInputBones))
340 Вызывает CommandList->MapAction(Commands.PasteInputBones, FExecuteAction::CreateSP(this, &SMLDeformerInputBonesWidget::OnPasteInputBones))
```

<a id="sym-79599"></a>

## UE::MLDeformer::SMLDeformerInputBonesWidget::OnCopyInputBones

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputBonesWidget.cpp, строка 343 · function

```
void UE::MLDeformer::SMLDeformerInputBonesWidget::OnCopyInputBones() const
```

AST · строки 343–368

```
345 Объявляет — const TSharedRef<FJsonObject> JsonObject = MakeShared<FJsonObject>();
346 Вызывает JsonObject->SetStringField(TEXT("DataId"), TEXT("InputBones"))
349 Объявляет — TArray<TSharedPtr<FJsonValue>> JsonNameArray;
350 Перебор — for (const FName Name : EditorModel->GetEditorInputInfo()->GetBoneNames())
352   Если (Name.IsValid() && !Name.IsNone())
354     Вызывает JsonNameArray.Add(MakeShared<FJsonValueString>(Name.ToString()))
357 Вызывает JsonObject->SetArrayField(TEXT("Names"), JsonNameArray)
360 Объявляет — FString OutputString;
361 Объявляет — const TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&OutputString);
362 Если (!FJsonSerializer::Serialize(JsonObject, Writer))
364   Вызывает UE_LOGF(LogMLDeformer, Error, "Failed to serialize JSON on Copy action in the Input Bones widget.")
365   Завершает вызов без значения
367 Вызывает FPlatformApplicationMisc::ClipboardCopy(*OutputString)
```

<a id="sym-79600"></a>

## UE::MLDeformer::SMLDeformerInputBonesWidget::OnPasteInputBones

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputBonesWidget.cpp, строка 370 · function

```
void UE::MLDeformer::SMLDeformerInputBonesWidget::OnPasteInputBones()
```

AST · строки 370–407

```
372 Объявляет — FString Text;
373 Вызывает FPlatformApplicationMisc::ClipboardPaste(Text)
375 Объявляет — TSharedPtr<FJsonObject> JsonObject;
376 Если (GetInputWidget()->HasValidClipBoardData(TEXT("InputBones"), JsonObject) && JsonObject.IsValid())
378   Объявляет — TArray<FString> Names;
379   Если (!JsonObject->TryGetStringArrayField(TEXT("Names"), Names))
381     Вызывает UE_LOGF(LogMLDeformer, Error, "Failed to get bone names during paste operation.")
384   Объявляет — FScopedTransaction Transaction(TEXT("SMLDeformerInputBonesWidget"), LOCTEXT("PasteInputBonesText", "Paste Input Bones"), EditorModel->GetModel());
385   Вызывает EditorModel->GetModel()->Modify()
387   Объявляет — TArray<FName> AddedBones;
388   Объявляет — TArray<FBoneReference>& CurrentBoneNames = EditorModel->GetModel()->GetBoneIncludeList();
389   Перебор — for (const FString& BoneNameString : Names)
391     Если (!BoneNameString.IsEmpty())
393       Объявляет — const FName BoneName(BoneNameString);
394       Вызывает CurrentBoneNames.AddUnique(BoneName)
395       Вызывает AddedBones.Add(BoneName)
399   Вызывает EditorModel->UpdateEditorInputInfo()
400   Вызывает Refresh()
405   Вызывает GetInputWidget()->OnAddInputBones(AddedBones)
```

<a id="sym-79601"></a>

## UE::MLDeformer::SMLDeformerInputBonesWidget::OnAddInputBones

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputBonesWidget.cpp, строка 409 · function

```
void UE::MLDeformer::SMLDeformerInputBonesWidget::OnAddInputBones()
```

AST · строки 409–458

```
411 Объявляет — USkeletalMesh* SkelMesh = EditorModel->GetModel()->GetSkeletalMesh();
412 Если (SkelMesh)
414   Объявляет — const FSlateColor HighlightColor = FMLDeformerEditorStyle::Get().GetColor("MLDeformer.InputsWidget.HighlightColor");
416   Объявляет — TSharedPtr<SMLDeformerBonePickerDialog> Dialog = SNew(SMLDeformerBonePickerDialog) .RefSkeleton(&SkelMesh->GetRefSkeleton()) .AllowMultiSelect(true) .HighlightBoneNamesColor(HighlightColor) .HighlightBoneNames(TreeWidget->ExtractAllElementNames()) .ExtraWidget(InputWidget->GetExtraBonePickerWidget());
424   Вызывает Dialog->ShowModal()
426   Объявляет — const TArray<FName>& BoneNames = Dialog->GetPickedBoneNames();
427   Если (!BoneNames.IsEmpty())
429     Объявляет — UMLDeformerModel* Model = EditorModel->GetModel();
430     Объявляет — FScopedTransaction Transaction(LOCTEXT("AddInputBonesText", "Add Input Bones"));
431     Вызывает Model->Modify()
433     Объявляет — TArray<FName> BonesAdded;
434     Перебор — for (const FName BoneName : BoneNames)
436       Объявляет — TArray<FBoneReference>& ModelBoneIncludeList = Model->GetBoneIncludeList();
438       Если (!ModelBoneIncludeList.Contains(BoneName))
440         Вызывает ModelBoneIncludeList.AddUnique(BoneName)
441         Вызывает BonesAdded.Add(BoneName)
445     Вызывает EditorModel->UpdateEditorInputInfo()
446     Вызывает RefreshTree()
451     Вызывает InputWidget->OnAddInputBones(BonesAdded)
454 Иначе
456   Вызывает UE_LOGF(LogMLDeformer, Warning, "No skeleton is available to pick bones from")
```

<a id="sym-79602"></a>

## UE::MLDeformer::SMLDeformerInputBonesWidget::OnClearInputBones

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputBonesWidget.cpp, строка 460 · function

```
void UE::MLDeformer::SMLDeformerInputBonesWidget::OnClearInputBones()
```

AST · строки 460–470

```
462 Объявляет — UMLDeformerModel* Model = EditorModel->GetModel();
463 Объявляет — FScopedTransaction Transaction(LOCTEXT("ClearInputBonesText", "Clear Input Bones"));
464 Вызывает Model->Modify()
465 Вызывает Model->GetBoneIncludeList().Empty()
466 Вызывает EditorModel->UpdateEditorInputInfo()
467 Вызывает RefreshTree()
468 Вызывает TreeWidget->ClearSelection()
469 Вызывает InputWidget->OnClearInputBones()
```

<a id="sym-79603"></a>

## UE::MLDeformer::SMLDeformerInputBonesWidget::OnDeleteInputBones

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputBonesWidget.cpp, строка 472 · function

```
void UE::MLDeformer::SMLDeformerInputBonesWidget::OnDeleteInputBones()
```

AST · строки 472–500

```
474 Объявляет — const TArray<TSharedPtr<FMLDeformerInputBoneTreeElement>> SelectedItems = TreeWidget->GetSelectedItems();
475 Если (SelectedItems.IsEmpty())
477   Завершает вызов без значения
480 Объявляет — UMLDeformerModel* Model = EditorModel->GetModel();
481 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveInputBonesText", "Remove Input Bones"));
482 Вызывает Model->Modify()
484 Объявляет — TArray<FBoneReference>& ModelBoneIncludeList = Model->GetBoneIncludeList();
485 Объявляет — TArray<FName> BoneNamesToRemove;
486 Вызывает BoneNamesToRemove.Reserve(SelectedItems.Num())
487 Перебор — for (const TSharedPtr<FMLDeformerInputBoneTreeElement>& Item : SelectedItems)
489   Вызывает check(Item.IsValid())
490   Вызывает ModelBoneIncludeList.Remove(Item->Name)
491   Вызывает BoneNamesToRemove.Add(Item->Name)
494 Вызывает EditorModel->UpdateEditorInputInfo()
495 Вызывает RefreshTree()
496 Вызывает TreeWidget->ClearSelection()
499 Вызывает InputWidget->OnDeleteInputBones(BoneNamesToRemove)
```

<a id="sym-79604"></a>

## UE::MLDeformer::SMLDeformerInputBonesWidget::OnAddAnimatedBones

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputBonesWidget.cpp, строка 502 · function

```
void UE::MLDeformer::SMLDeformerInputBonesWidget::OnAddAnimatedBones()
```

AST · строки 502–513

```
504 Объявляет — UMLDeformerModel* Model = EditorModel->GetModel();
505 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddAnimatedInputBonesText", "Add Animated Input Bones"));
506 Вызывает Model->Modify()
508 Вызывает EditorModel->AddAnimatedBonesToBonesIncludeList()
509 Вызывает EditorModel->SetResamplingInputOutputsNeeded(true)
510 Вызывает EditorModel->UpdateEditorInputInfo()
511 Вызывает RefreshTree()
512 Вызывает InputWidget->OnAddAnimatedBones()
```

<a id="sym-79605"></a>

## UE::MLDeformer::SMLDeformerInputBonesWidget::RefreshTree

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputBonesWidget.cpp, строка 515 · function

```
void UE::MLDeformer::SMLDeformerInputBonesWidget::RefreshTree(bool bBroadCastPropertyChanged)
```

AST · строки 515–539

```
517 Объявляет — UMLDeformerModel* Model = EditorModel->GetModel();
519 Если (bBroadCastPropertyChanged)
521   Вызывает BroadcastModelPropertyChanged(Model->GetBoneIncludeListPropertyName())
524 Объявляет — USkeletalMesh* SkelMesh = Model->GetSkeletalMesh();
525 Объявляет — const FReferenceSkeleton* RefSkeleton = SkelMesh ? &SkelMesh->GetRefSkeleton() : nullptr;
526 Объявляет — UMLDeformerInputInfo* InputInfo = EditorModel->GetEditorInputInfo();
528 Объявляет — TArray<FName> BoneNames;
529 Вызывает BoneNames.Reserve(Model->GetBoneIncludeList().Num())
530 Перебор — for (const FBoneReference& BoneRef : Model->GetBoneIncludeList())
532   Вызывает BoneNames.Add(BoneRef.BoneName)
535 Вызывает TreeWidget->RefreshElements(BoneNames, RefSkeleton)
536 Вызывает TreeWidget->RequestTreeRefresh()
537 Объявляет — const int32 NumBonesIncluded = InputInfo ? InputInfo->GetNumBones() : 0;
538 Записывает в SectionTitle значение FText::Format(FTextFormat(LOCTEXT("BonesTitle", "Bones ({0} / {1})")), NumBonesIncluded, BoneNames.Num())
```

<a id="sym-79606"></a>

## UE::MLDeformer::SMLDeformerInputBonesWidget::BroadcastModelPropertyChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputBonesWidget.cpp, строка 541 · function

```
bool UE::MLDeformer::SMLDeformerInputBonesWidget::BroadcastModelPropertyChanged(const FName PropertyName)
```

AST · строки 541–555

```
543 Объявляет — UMLDeformerModel* Model = EditorModel->GetModel();
545 Объявляет — FProperty* Property = Model->GetClass()->FindPropertyByName(PropertyName);
546 Если (Property == nullptr)
548   Вызывает UE_LOGF(LogMLDeformer, Error, "Failed to find property '%ls' in class '%ls'", *PropertyName.ToString(), *Model->GetName())
549   Возвращает false
552 Объявляет — FPropertyChangedEvent Event(Property, EPropertyChangeType::ValueSet);
553 Вызывает Model->PostEditChangeProperty(Event)
554 Возвращает true
```

<a id="sym-79607"></a>

## UE::MLDeformer::FMLDeformerInputBonesWidgetCommands::FMLDeformerInputBonesWidgetCommands

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputBonesWidget.cpp, строка 557 · function

```
UE::MLDeformer::FMLDeformerInputBonesWidgetCommands::FMLDeformerInputBonesWidgetCommands()
```

AST · строки 557–564

```
558 Инициализирует — : TCommands<FMLDeformerInputBonesWidgetCommands> ( "ML Deformer Bone Inputs", NSLOCTEXT("MLDeformerInputBonesWidget", "MLDeformerInputsBonesDesc", "MLDeformer Bone Inputs"), NAME_None, FMLDeformerEditorStyle::Get().GetStyleSetName())
563 Пустое тело функции.
```

<a id="sym-79608"></a>

## UE::MLDeformer::FMLDeformerInputBonesWidgetCommands::RegisterCommands

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputBonesWidget.cpp, строка 566 · function

```
void UE::MLDeformer::FMLDeformerInputBonesWidgetCommands::RegisterCommands()
```

AST · строки 566–574

```
568 Вызывает UI_COMMAND(AddInputBones, "Add Bones", "Add bones to the list.", EUserInterfaceActionType::Button, FInputChord(EKeys::Insert))
569 Вызывает UI_COMMAND(DeleteInputBones, "Delete Selected", "Deletes the selected input bones.", EUserInterfaceActionType::Button, FInputChord(EKeys::Delete))
570 Вызывает UI_COMMAND(ClearInputBones, "Clear List", "Clears the entire list of input bones.", EUserInterfaceActionType::Button, FInputChord())
571 Вызывает UI_COMMAND(AddAnimatedBones, "Add All Animated Bones", "Add all animated bones to the list.", EUserInterfaceActionType::Button, FInputChord())
572 Вызывает UI_COMMAND(CopyInputBones, "Copy Input Bones List", "Copies all bones, so that you can paste them into another model's input bones list.", EUserInterfaceActionType::Button, FInputChord(EKeys::C, EModifierKey::Control))
573 Вызывает UI_COMMAND(PasteInputBones, "Paste Input Bones List", "Pastes a previously copied bone list. This will add bones to the existing list, not replace it fully.", EUserInterfaceActionType::Button, FInputChord(EKeys::V, EModifierKey::Control))
```

<a id="sym-79609"></a>

## UE::MLDeformer::SMLDeformerInputBonesWidget::GetSectionTitle

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputBonesWidget.cpp, строка 576 · function

```
FText UE::MLDeformer::SMLDeformerInputBonesWidget::GetSectionTitle() const
```

AST · строки 576–579

```
578 Возвращает SectionTitle
```

<a id="sym-79610"></a>

## UE::MLDeformer::SMLDeformerInputBonesWidget::Refresh

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputBonesWidget.cpp, строка 581 · function

```
void UE::MLDeformer::SMLDeformerInputBonesWidget::Refresh()
```

Передаёт управление RefreshTree с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 581–584

```
583 Вызывает RefreshTree(false)
```

<a id="sym-79611"></a>

## UE::MLDeformer::SMLDeformerInputBonesWidget::GetTreeWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputBonesWidget.cpp, строка 586 · function

```
TSharedPtr<SMLDeformerInputBoneTreeWidget> UE::MLDeformer::SMLDeformerInputBonesWidget::GetTreeWidget() const
```

AST · строки 586–589

```
588 Возвращает TreeWidget
```

<a id="sym-79612"></a>

## UE::MLDeformer::SMLDeformerInputBonesWidget::GetInputWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputBonesWidget.cpp, строка 591 · function

```
TSharedPtr<SMLDeformerInputWidget> UE::MLDeformer::SMLDeformerInputBonesWidget::GetInputWidget() const
```

AST · строки 591–594

```
593 Возвращает InputWidget
```

<a id="sym-79613"></a>

## UE::MLDeformer::FMLDeformerInputCurveListElement::MakeRowWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputCurvesWidget.cpp, строка 27 · function

```
TSharedRef<ITableRow> UE::MLDeformer::FMLDeformerInputCurveListElement::MakeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,TSharedRef<FMLDeformerInputCurveListElement> InElement,TSharedPtr<SMLDeformerInputCurveListWidget> InListWidget)
```

Возвращает результат SNew с аргументами SMLDeformerInputCurveListRowWidget, InOwnerTable, InElement, InListWidget. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает SNew(SMLDeformerInputCurveListRowWidget, InOwnerTable, InElement, InListWidget)
```

<a id="sym-79614"></a>

## UE::MLDeformer::SMLDeformerInputCurveListWidget::Construct

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputCurvesWidget.cpp, строка 32 · function

```
void UE::MLDeformer::SMLDeformerInputCurveListWidget::Construct(const FArguments & InArgs)
```

AST · строки 32–44

```
34 Записывает в InputCurvesWidget значение InArgs._InputCurvesWidget
36 Объявляет — SListView<TSharedPtr<FMLDeformerInputCurveListElement>>::FArguments SuperArgs;
37 Вызывает SuperArgs.ListItemsSource(&Elements)
38 Вызывает SuperArgs.SelectionMode(ESelectionMode::Multi)
39 Вызывает SuperArgs.OnGenerateRow(this, &SMLDeformerInputCurveListWidget::MakeTableRowWidget)
40 Вызывает SuperArgs.OnContextMenuOpening(this, &SMLDeformerInputCurveListWidget::OnContextMenuOpening)
41 Вызывает SuperArgs.OnSelectionChanged(this, &SMLDeformerInputCurveListWidget::OnSelectionChanged)
43 Вызывает SListView<TSharedPtr<FMLDeformerInputCurveListElement>>::Construct(SuperArgs)
```

<a id="sym-79615"></a>

## UE::MLDeformer::SMLDeformerInputCurveListWidget::OnSelectionChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputCurvesWidget.cpp, строка 46 · function

```
void UE::MLDeformer::SMLDeformerInputCurveListWidget::OnSelectionChanged(TSharedPtr<FMLDeformerInputCurveListElement> Selection,ESelectInfo::Type SelectInfo)
```

AST · строки 46–51

```
48 Объявляет — TSharedPtr<SMLDeformerInputWidget> InputWidget = InputCurvesWidget->GetInputWidget();
49 Вызывает check(InputWidget.IsValid())
50 Вызывает InputWidget->OnSelectInputCurve(Selection.IsValid() ? Selection->Name : NAME_None)
```

<a id="sym-79616"></a>

## UE::MLDeformer::SMLDeformerInputCurveListWidget::OnContextMenuOpening

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputCurvesWidget.cpp, строка 53 · function

```
TSharedPtr<SWidget> UE::MLDeformer::SMLDeformerInputCurveListWidget::OnContextMenuOpening() const
```

AST · строки 53–95

```
55 Объявляет — const FMLDeformerInputCurvesWidgetCommands& Actions = FMLDeformerInputCurvesWidgetCommands::Get();
56 Объявляет — FMenuBuilder Menu(true, InputCurvesWidget->GetInputWidget()->GetCurvesCommandList());
57 Вызывает Menu.BeginSection("CurveActions", LOCTEXT("CurveActionsHeading", "Curve Actions"))
59 Вызывает Menu.AddMenuEntry(Actions.AddInputCurves)
60 Вызывает Menu.AddMenuEntry(Actions.AddAnimatedCurves)
62 Если (!GetSelectedItems().IsEmpty())
64   Вызывает Menu.AddSeparator()
65   Вызывает Menu.AddMenuEntry(Actions.DeleteInputCurves)
68 Если (!GetElements().IsEmpty())
70   Вызывает Menu.AddMenuEntry(Actions.ClearInputCurves)
73 Вызывает Menu.EndSection()
75 Объявляет — const FMLDeformerEditorModel* EditorModel = InputCurvesWidget->EditorModel;
76 Вызывает InputCurvesWidget->GetInputWidget()->AddInputCurvesMenuItems(Menu)
78 Вызывает Menu.BeginSection("CopyPasteActions", LOCTEXT("CopyPasteActionsHeading", "Copy/Paste Actions"))
80 Если (!Elements.IsEmpty())
82   Вызывает Menu.AddMenuEntry(Actions.CopyInputCurves)
85 Объявляет — TSharedPtr<FJsonObject> JsonObject;
86 Если (InputCurvesWidget->GetInputWidget()->HasValidClipBoardData(TEXT("InputCurves"), JsonObject))
88   Вызывает Menu.AddMenuEntry(Actions.PasteInputCurves)
91 Вызывает Menu.EndSection()
94 Возвращает Menu.MakeWidget()
```

<a id="sym-79617"></a>

## UE::MLDeformer::SMLDeformerInputCurveListWidget::AddElement

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputCurvesWidget.cpp, строка 97 · function

```
void UE::MLDeformer::SMLDeformerInputCurveListWidget::AddElement(TSharedPtr<FMLDeformerInputCurveListElement> Element)
```

Передаёт управление Elements.Add с аргументами Element. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает Elements.Add(Element)
```

<a id="sym-79618"></a>

## UE::MLDeformer::SMLDeformerInputCurveListWidget::RefreshElements

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputCurvesWidget.cpp, строка 102 · function

```
void UE::MLDeformer::SMLDeformerInputCurveListWidget::RefreshElements(const TArray<FName> & CurveNames,USkeletalMesh * SkeletalMesh)
```

AST · строки 102–143

```
104 Вызывает Elements.Reset()
106 Объявляет — const FLinearColor ErrorColor = FMLDeformerEditorStyle::Get().GetColor("MLDeformer.InputsWidget.ErrorColor");
109 Если (SkeletalMesh == nullptr)
111   Перебор — for (const FName CurveName : CurveNames)
113     Если (InputCurvesWidget->FilterText.IsEmpty() || CurveName.ToString().Contains(InputCurvesWidget->FilterText))
115       Объявляет — TSharedPtr<FMLDeformerInputCurveListElement> Element = MakeShared<FMLDeformerInputCurveListElement>();
116       Записывает в Element->Name значение CurveName
117       Записывает в Element->TextColor значение FSlateColor(ErrorColor)
118       Вызывает AddElement(Element)
122 Иначе
124   Объявляет — TArray<FName> AssetCurveNames;
125   Вызывает UMLDeformerInputInfo::BuildCurveList(SkeletalMesh, AssetCurveNames)
127   Цикл — for (int32 CurveIndex = 0; CurveIndex < CurveNames.Num(); ++CurveIndex)
129     Объявляет — const FName CurveName = CurveNames[CurveIndex];
130     Объявляет — const bool bExistsInSkel = AssetCurveNames.Contains(CurveName);
132     Если (InputCurvesWidget->FilterText.IsEmpty() || CurveName.ToString().Contains(InputCurvesWidget->FilterText))
134       Объявляет — TSharedPtr<FMLDeformerInputCurveListElement> Element = MakeShared<FMLDeformerInputCurveListElement>();
135       Записывает в Element->Name значение CurveName
136       Записывает в Element->TextColor значение !bExistsInSkel ? FSlateColor(ErrorColor) : FSlateColor::UseForeground()
137       Вызывает AddElement(Element)
142 Вызывает SortElements()
```

<a id="sym-79619"></a>

## UE::MLDeformer::SMLDeformerInputCurveListWidget::SortElements

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputCurvesWidget.cpp, строка 145 · function

```
void UE::MLDeformer::SMLDeformerInputCurveListWidget::SortElements()
```

AST · строки 145–152

```
147 Вызывает Elements.Sort( [](const TSharedPtr<FMLDeformerInputCurveListElement>& ItemA, const TSharedPtr<FMLDeformerInputCurveListElement>& ItemB) { return (ItemA->Name.ToString() < ItemB->Name.ToString()); })
```

<a id="sym-79620"></a>

## UE::MLDeformer::SMLDeformerInputCurveListWidget::SortElements::__anonbea1bd430102

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputCurvesWidget.cpp, строка 149 · function

```
UE::MLDeformer::SMLDeformerInputCurveListWidget::SortElements::__anonbea1bd430102(const TSharedPtr<FMLDeformerInputCurveListElement>& ItemA, const TSharedPtr<FMLDeformerInputCurveListElement>& ItemB)
```

Лямбда AST · строки 149–151

```
148 Захват лямбды — []
150 Возвращает (ItemA->Name.ToString() < ItemB->Name.ToString())
```

<a id="sym-79621"></a>

## UE::MLDeformer::SMLDeformerInputCurveListWidget::MakeTableRowWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputCurvesWidget.cpp, строка 154 · function

```
TSharedRef<ITableRow> UE::MLDeformer::SMLDeformerInputCurveListWidget::MakeTableRowWidget(TSharedPtr<FMLDeformerInputCurveListElement> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 154–157

```
156 Возвращает InItem->MakeRowWidget(OwnerTable, InItem.ToSharedRef(), SharedThis(this))
```

<a id="sym-79622"></a>

## UE::MLDeformer::SMLDeformerInputCurveListWidget::OnKeyDown

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputCurvesWidget.cpp, строка 159 · function

```
FReply UE::MLDeformer::SMLDeformerInputCurveListWidget::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 159–169

```
161 Объявляет — TSharedPtr<FUICommandList> CurvesCommandList = InputCurvesWidget->GetInputWidget()->GetCurvesCommandList();
163 Если (InputCurvesWidget.IsValid() && CurvesCommandList.IsValid() && CurvesCommandList->ProcessCommandBindings(InKeyEvent))
165   Возвращает FReply::Handled()
168 Возвращает SListView<TSharedPtr<FMLDeformerInputCurveListElement>>::OnKeyDown(InGeometry, InKeyEvent)
```

<a id="sym-79623"></a>

## UE::MLDeformer::SMLDeformerInputCurveListRowWidget::Construct

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputCurvesWidget.cpp, строка 171 · function

```
void UE::MLDeformer::SMLDeformerInputCurveListRowWidget::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTable,TSharedRef<FMLDeformerInputCurveListElement> InElement,TSharedPtr<SMLDeformerInputCurveListWidget> InListView)
```

AST · строки 171–193

```
173 Записывает в WeakElement значение InElement
175 Вызывает STableRow<TSharedPtr<FMLDeformerInputCurveListElement>>::Construct ( STableRow<TSharedPtr<FMLDeformerInputCurveListElement>>::FArguments() .Padding(FMargin(4.0f, 0.0f)) .Content() [ SNew(STextBlock) .Text(this, &SMLDeformerInputCurveListRowWidget::GetName) .ColorAndOpacity_Lambda ( [this]() { return WeakElement.IsValid() ? WeakElement.Pin()->TextColor : FSlateColor::UseForeground(); } ) ], OwnerTable )
```

<a id="sym-79624"></a>

## UE::MLDeformer::SMLDeformerInputCurveListRowWidget::Construct::__anonbea1bd430202

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputCurvesWidget.cpp, строка 186 · function

```
UE::MLDeformer::SMLDeformerInputCurveListRowWidget::Construct::__anonbea1bd430202()
```

Лямбда AST · строки 186–188

```
185 Захват лямбды — [this]
187 Возвращает WeakElement.IsValid() ? WeakElement.Pin()->TextColor : FSlateColor::UseForeground()
```

<a id="sym-79625"></a>

## UE::MLDeformer::SMLDeformerInputCurveListRowWidget::GetName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputCurvesWidget.cpp, строка 195 · function

```
FText UE::MLDeformer::SMLDeformerInputCurveListRowWidget::GetName() const
```

AST · строки 195–202

```
197 Если (WeakElement.IsValid())
199   Возвращает FText::FromName(WeakElement.Pin()->Name)
201 Возвращает FText()
```

<a id="sym-79626"></a>

## UE::MLDeformer::SMLDeformerInputCurvesWidget::Construct

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputCurvesWidget.cpp, строка 204 · function

```
void UE::MLDeformer::SMLDeformerInputCurvesWidget::Construct(const FArguments & InArgs)
```

AST · строки 204–233

```
206 Записывает в EditorModel значение InArgs._EditorModel
207 Записывает в InputWidget значение InArgs._InputWidget
209 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SSearchBox) .HintText(LOCTEXT("CurvesSearchBoxHint", "Search Curves")) .OnTextChanged(this, &SMLDeformerInputCurvesWidget::OnFilterTextChanged) .Visibility_Lambda( [this]() { return (EditorModel->GetEditorInputInfo()->GetNumCurves() > 0) ? EVisibility::Visible : EVisibility::Collapsed; }) ] +SVerticalBox::Slot() .MinHeight(75.0f) [ SAssignNew(ListWidget, SMLDeformerInputCurveListWidget) .InputCurvesWidget(SharedThis(this)) ] ]
232 Вызывает RefreshList(false)
```

<a id="sym-79627"></a>

## UE::MLDeformer::SMLDeformerInputCurvesWidget::Construct::__anonbea1bd430302

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputCurvesWidget.cpp, строка 220 · function

```
UE::MLDeformer::SMLDeformerInputCurvesWidget::Construct::__anonbea1bd430302()
```

Лямбда AST · строки 220–222

```
219 Захват лямбды — [this]
221 Возвращает (EditorModel->GetEditorInputInfo()->GetNumCurves() > 0) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-79628"></a>

## UE::MLDeformer::SMLDeformerInputCurvesWidget::OnFilterTextChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputCurvesWidget.cpp, строка 235 · function

```
void UE::MLDeformer::SMLDeformerInputCurvesWidget::OnFilterTextChanged(const FText & InFilterText)
```

AST · строки 235–239

```
237 Записывает в FilterText значение InFilterText.ToString()
238 Вызывает RefreshList(false)
```

<a id="sym-79629"></a>

## UE::MLDeformer::SMLDeformerInputCurvesWidget::BindCommands

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputCurvesWidget.cpp, строка 241 · function

```
void UE::MLDeformer::SMLDeformerInputCurvesWidget::BindCommands(TSharedPtr<FUICommandList> CommandList)
```

AST · строки 241–250

```
243 Объявляет — const FMLDeformerInputCurvesWidgetCommands& Commands = FMLDeformerInputCurvesWidgetCommands::Get();
244 Вызывает CommandList->MapAction(Commands.AddInputCurves, FExecuteAction::CreateSP(this, &SMLDeformerInputCurvesWidget::OnAddInputCurves))
245 Вызывает CommandList->MapAction(Commands.DeleteInputCurves, FExecuteAction::CreateSP(this, &SMLDeformerInputCurvesWidget::OnDeleteInputCurves))
246 Вызывает CommandList->MapAction(Commands.ClearInputCurves, FExecuteAction::CreateSP(this, &SMLDeformerInputCurvesWidget::OnClearInputCurves))
247 Вызывает CommandList->MapAction(Commands.AddAnimatedCurves, FExecuteAction::CreateSP(this, &SMLDeformerInputCurvesWidget::OnAddAnimatedCurves))
248 Вызывает CommandList->MapAction(Commands.CopyInputCurves, FExecuteAction::CreateSP(this, &SMLDeformerInputCurvesWidget::OnCopyInputCurves))
249 Вызывает CommandList->MapAction(Commands.PasteInputCurves, FExecuteAction::CreateSP(this, &SMLDeformerInputCurvesWidget::OnPasteInputCurves))
```

<a id="sym-79630"></a>

## UE::MLDeformer::SMLDeformerInputCurvesWidget::OnCopyInputCurves

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputCurvesWidget.cpp, строка 253 · function

```
void UE::MLDeformer::SMLDeformerInputCurvesWidget::OnCopyInputCurves() const
```

AST · строки 253–278

```
255 Объявляет — const TSharedRef<FJsonObject> JsonObject = MakeShared<FJsonObject>();
256 Вызывает JsonObject->SetStringField(TEXT("DataId"), TEXT("InputCurves"))
259 Объявляет — TArray<TSharedPtr<FJsonValue>> JsonNameArray;
260 Перебор — for (const FName Name : EditorModel->GetEditorInputInfo()->GetCurveNames())
262   Если (Name.IsValid() && !Name.IsNone())
264     Вызывает JsonNameArray.Add(MakeShared<FJsonValueString>(Name.ToString()))
267 Вызывает JsonObject->SetArrayField(TEXT("Names"), JsonNameArray)
270 Объявляет — FString OutputString;
271 Объявляет — const TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&OutputString);
272 Если (!FJsonSerializer::Serialize(JsonObject, Writer))
274   Вызывает UE_LOGF(LogMLDeformer, Error, "Failed to serialize JSON on Copy action in the Input Curves widget.")
275   Завершает вызов без значения
277 Вызывает FPlatformApplicationMisc::ClipboardCopy(*OutputString)
```

<a id="sym-79631"></a>

## UE::MLDeformer::SMLDeformerInputCurvesWidget::OnPasteInputCurves

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputCurvesWidget.cpp, строка 280 · function

```
void UE::MLDeformer::SMLDeformerInputCurvesWidget::OnPasteInputCurves()
```

AST · строки 280–317

```
282 Объявляет — FString Text;
283 Вызывает FPlatformApplicationMisc::ClipboardPaste(Text)
285 Объявляет — TSharedPtr<FJsonObject> JsonObject;
286 Если (GetInputWidget()->HasValidClipBoardData(TEXT("InputCurves"), JsonObject) && JsonObject.IsValid())
288   Объявляет — TArray<FString> Names;
289   Если (!JsonObject->TryGetStringArrayField(TEXT("Names"), Names))
291     Вызывает UE_LOGF(LogMLDeformer, Error, "Failed to get curve names during paste operation.")
294   Объявляет — FScopedTransaction Transaction(TEXT("SMLDeformerInputCurvesWidget"), LOCTEXT("PasteInputCurvesText", "Paste Input Curves"), EditorModel->GetModel());
295   Вызывает EditorModel->GetModel()->Modify()
297   Объявляет — TArray<FName> AddedCurves;
298   Объявляет — TArray<FMLDeformerCurveReference>& CurrentCurveNames = EditorModel->GetModel()->GetCurveIncludeList();
299   Перебор — for (const FString& CurveNameString : Names)
301     Если (!CurveNameString.IsEmpty())
303       Объявляет — const FName CurveName(CurveNameString);
304       Вызывает CurrentCurveNames.AddUnique(CurveName)
305       Вызывает AddedCurves.Add(CurveName)
309   Вызывает EditorModel->UpdateEditorInputInfo()
310   Вызывает Refresh()
315   Вызывает GetInputWidget()->OnAddInputCurves(AddedCurves)
```

<a id="sym-79632"></a>

## UE::MLDeformer::SMLDeformerInputCurvesWidget::OnAddInputCurves

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputCurvesWidget.cpp, строка 319 · function

```
void UE::MLDeformer::SMLDeformerInputCurvesWidget::OnAddInputCurves()
```

AST · строки 319–375

```
321 Объявляет — USkeletalMesh* SkelMesh = EditorModel->GetModel()->GetSkeletalMesh();
322 Если (SkelMesh)
324   Объявляет — const FLinearColor HighlightColor = FMLDeformerEditorStyle::Get().GetColor("MLDeformer.InputsWidget.HighlightColor");
326   Объявляет — TArray<FName> HighlightCurveNames;
327   Вызывает HighlightCurveNames.Reserve(ListWidget->GetElements().Num())
328   Перебор — for (const TSharedPtr<FMLDeformerInputCurveListElement>& Element : ListWidget->GetElements())
330     Вызывает HighlightCurveNames.Add(Element->Name)
333   Объявляет — TSharedPtr<SMLDeformerCurvePickerDialog> Dialog = SNew(SMLDeformerCurvePickerDialog) .SkeletalMesh(SkelMesh) .AllowMultiSelect(true) .HighlightCurveNamesColor(FSlateColor(HighlightColor)) .HighlightCurveNames(HighlightCurveNames);
340   Вызывает Dialog->ShowModal()
342   Объявляет — const TArray<FName>& PickerCurveNames = Dialog->GetPickedCurveNames();
343   Если (!PickerCurveNames.IsEmpty())
345     Объявляет — UMLDeformerModel* Model = EditorModel->GetModel();
346     Объявляет — FScopedTransaction Transaction(TEXT("SMLDeformerInputCurvesWidget"), LOCTEXT("AddInputCurvesText", "Add Input Curves"), Model);
347     Вызывает Model->Modify()
349     Объявляет — TArray<FName> CurvesAdded;
350     Вызывает CurvesAdded.Reserve(PickerCurveNames.Num())
351     Перебор — for (const FName CurveName : PickerCurveNames)
354       Объявляет — TArray<FMLDeformerCurveReference>& ModelCurveIncludeList = Model->GetCurveIncludeList();
355       Если (ModelCurveIncludeList.Find(CurveName) == INDEX_NONE)
357         Вызывает ModelCurveIncludeList.Add(FMLDeformerCurveReference(CurveName))
358         Вызывает CurvesAdded.Add(CurveName)
362     Вызывает EditorModel->UpdateEditorInputInfo()
363     Вызывает RefreshList()
368     Вызывает InputWidget->OnAddInputCurves(CurvesAdded)
371 Иначе
373   Вызывает UE_LOGF(LogMLDeformer, Warning, "No skeletal mesh is available to pick curves from")
```

<a id="sym-79633"></a>

## UE::MLDeformer::SMLDeformerInputCurvesWidget::OnClearInputCurves

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputCurvesWidget.cpp, строка 377 · function

```
void UE::MLDeformer::SMLDeformerInputCurvesWidget::OnClearInputCurves()
```

AST · строки 377–388

```
379 Объявляет — UMLDeformerModel* Model = EditorModel->GetModel();
380 Объявляет — FScopedTransaction Transaction(LOCTEXT("ClearInputCurvesText", "Clear Input Curves"));
381 Вызывает Model->Modify()
383 Вызывает Model->GetCurveIncludeList().Empty()
384 Вызывает EditorModel->UpdateEditorInputInfo()
385 Вызывает RefreshList()
386 Вызывает ListWidget->ClearSelection()
387 Вызывает InputWidget->OnClearInputCurves()
```

<a id="sym-79634"></a>

## UE::MLDeformer::SMLDeformerInputCurvesWidget::OnDeleteInputCurves

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputCurvesWidget.cpp, строка 390 · function

```
void UE::MLDeformer::SMLDeformerInputCurvesWidget::OnDeleteInputCurves()
```

AST · строки 390–418

```
392 Объявляет — const TArray<TSharedPtr<FMLDeformerInputCurveListElement>> SelectedItems = ListWidget->GetSelectedItems();
393 Если (SelectedItems.IsEmpty())
395   Завершает вызов без значения
398 Объявляет — UMLDeformerModel* Model = EditorModel->GetModel();
399 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveInputCurvesText", "Remove Input Curves"));
400 Вызывает Model->Modify()
402 Объявляет — TArray<FMLDeformerCurveReference>& ModelCurveIncludeList = Model->GetCurveIncludeList();
403 Объявляет — TArray<FName> CurvesToRemove;
404 Вызывает CurvesToRemove.Reserve(SelectedItems.Num())
405 Перебор — for (const TSharedPtr<FMLDeformerInputCurveListElement>& Item : SelectedItems)
407   Вызывает check(Item.IsValid())
408   Вызывает ModelCurveIncludeList.Remove(Item->Name)
409   Вызывает CurvesToRemove.Add(Item->Name)
412 Вызывает EditorModel->UpdateEditorInputInfo()
413 Вызывает RefreshList()
414 Вызывает ListWidget->ClearSelection()
417 Вызывает InputWidget->OnDeleteInputCurves(CurvesToRemove)
```

<a id="sym-79635"></a>

## UE::MLDeformer::SMLDeformerInputCurvesWidget::OnAddAnimatedCurves

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputCurvesWidget.cpp, строка 420 · function

```
void UE::MLDeformer::SMLDeformerInputCurvesWidget::OnAddAnimatedCurves()
```

AST · строки 420–431

```
422 Объявляет — UMLDeformerModel* Model = EditorModel->GetModel();
423 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddAnimatedInputCurvesText", "Add Animated Input Curves"));
424 Вызывает Model->Modify()
426 Вызывает EditorModel->AddAnimatedCurvesToCurvesIncludeList()
427 Вызывает EditorModel->SetResamplingInputOutputsNeeded(true)
428 Вызывает EditorModel->UpdateEditorInputInfo()
429 Вызывает RefreshList()
430 Вызывает InputWidget->OnAddAnimatedCurves()
```

<a id="sym-79636"></a>

## UE::MLDeformer::SMLDeformerInputCurvesWidget::RefreshList

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputCurvesWidget.cpp, строка 433 · function

```
void UE::MLDeformer::SMLDeformerInputCurvesWidget::RefreshList(bool bBroadCastPropertyChanged)
```

AST · строки 433–455

```
435 Объявляет — UMLDeformerModel* Model = EditorModel->GetModel();
437 Если (bBroadCastPropertyChanged)
439   Вызывает BroadcastModelPropertyChanged(Model->GetCurveIncludeListPropertyName())
442 Объявляет — TArray<FName> CurveNames;
443 Вызывает CurveNames.Reserve(Model->GetCurveIncludeList().Num())
444 Перебор — for (const FMLDeformerCurveReference& CurveRef : Model->GetCurveIncludeList())
446   Вызывает CurveNames.Add(CurveRef.CurveName)
449 Вызывает ListWidget->RefreshElements(CurveNames, Model->GetSkeletalMesh())
450 Вызывает ListWidget->RequestListRefresh()
452 Объявляет — UMLDeformerInputInfo* InputInfo = EditorModel->GetEditorInputInfo();
453 Объявляет — const int32 NumCurvesIncluded = InputInfo ? InputInfo->GetNumCurves() : 0;
454 Записывает в SectionTitle значение FText::Format(FTextFormat(LOCTEXT("CurvesTitle", "Curves ({0} / {1})")), NumCurvesIncluded, CurveNames.Num())
```

<a id="sym-79637"></a>

## UE::MLDeformer::SMLDeformerInputCurvesWidget::BroadcastModelPropertyChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputCurvesWidget.cpp, строка 457 · function

```
bool UE::MLDeformer::SMLDeformerInputCurvesWidget::BroadcastModelPropertyChanged(const FName PropertyName)
```

AST · строки 457–471

```
459 Объявляет — UMLDeformerModel* Model = EditorModel->GetModel();
461 Объявляет — FProperty* Property = Model->GetClass()->FindPropertyByName(PropertyName);
462 Если (Property == nullptr)
464   Вызывает UE_LOGF(LogMLDeformer, Error, "Failed to find property '%ls' in class '%ls'", *PropertyName.ToString(), *Model->GetName())
465   Возвращает false
468 Объявляет — FPropertyChangedEvent Event(Property, EPropertyChangeType::ValueSet);
469 Вызывает Model->PostEditChangeProperty(Event)
470 Возвращает true
```

<a id="sym-79638"></a>

## UE::MLDeformer::FMLDeformerInputCurvesWidgetCommands::FMLDeformerInputCurvesWidgetCommands

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputCurvesWidget.cpp, строка 473 · function

```
UE::MLDeformer::FMLDeformerInputCurvesWidgetCommands::FMLDeformerInputCurvesWidgetCommands()
```

AST · строки 473–480

```
474 Инициализирует — : TCommands<FMLDeformerInputCurvesWidgetCommands> ( "ML Deformer Curve Inputs", NSLOCTEXT("MLDeformerInputCurvesWidget", "MLDeformerInputsCurvesDesc", "MLDeformer Curve Inputs"), NAME_None, FMLDeformerEditorStyle::Get().GetStyleSetName())
479 Пустое тело функции.
```

<a id="sym-79639"></a>

## UE::MLDeformer::FMLDeformerInputCurvesWidgetCommands::RegisterCommands

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputCurvesWidget.cpp, строка 482 · function

```
void UE::MLDeformer::FMLDeformerInputCurvesWidgetCommands::RegisterCommands()
```

AST · строки 482–490

```
484 Вызывает UI_COMMAND(AddInputCurves, "Add Curves", "Add curves to the list.", EUserInterfaceActionType::Button, FInputChord(EKeys::Insert))
485 Вызывает UI_COMMAND(DeleteInputCurves, "Delete Selected", "Deletes the selected input curves.", EUserInterfaceActionType::Button, FInputChord(EKeys::Delete))
486 Вызывает UI_COMMAND(ClearInputCurves, "Clear List", "Clears the entire list of input curves.", EUserInterfaceActionType::Button, FInputChord())
487 Вызывает UI_COMMAND(AddAnimatedCurves, "Add All Animated Curves", "Add all animated curves to the list.", EUserInterfaceActionType::Button, FInputChord())
488 Вызывает UI_COMMAND(CopyInputCurves, "Copy Input Curves List", "Copies all curves, so that you can paste them into another model's input curves list.", EUserInterfaceActionType::Button, FInputChord(EKeys::C, EModifierKey::Control))
489 Вызывает UI_COMMAND(PasteInputCurves, "Paste Input Curves List", "Pastes a previously copied curves list. This will add curves to the existing list, not replace it fully.", EUserInterfaceActionType::Button, FInputChord(EKeys::V, EModifierKey::Control))
```

<a id="sym-79640"></a>

## UE::MLDeformer::SMLDeformerInputCurvesWidget::GetSectionTitle

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputCurvesWidget.cpp, строка 492 · function

```
FText UE::MLDeformer::SMLDeformerInputCurvesWidget::GetSectionTitle() const
```

AST · строки 492–495

```
494 Возвращает SectionTitle
```

<a id="sym-79641"></a>

## UE::MLDeformer::SMLDeformerInputCurvesWidget::Refresh

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputCurvesWidget.cpp, строка 497 · function

```
void UE::MLDeformer::SMLDeformerInputCurvesWidget::Refresh()
```

Передаёт управление RefreshList с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 497–500

```
499 Вызывает RefreshList(false)
```

<a id="sym-79642"></a>

## UE::MLDeformer::SMLDeformerInputCurvesWidget::GetListWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputCurvesWidget.cpp, строка 502 · function

```
TSharedPtr<SMLDeformerInputCurveListWidget> UE::MLDeformer::SMLDeformerInputCurvesWidget::GetListWidget() const
```

AST · строки 502–505

```
504 Возвращает ListWidget
```

<a id="sym-79643"></a>

## UE::MLDeformer::SMLDeformerInputCurvesWidget::GetInputWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputCurvesWidget.cpp, строка 507 · function

```
TSharedPtr<SMLDeformerInputWidget> UE::MLDeformer::SMLDeformerInputCurvesWidget::GetInputWidget() const
```

AST · строки 507–510

```
509 Возвращает InputWidget
```

<a id="sym-79644"></a>

## UE::MLDeformer::SMLDeformerInputWidget::AddSection

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputWidget.cpp, строка 34 · function

```
void UE::MLDeformer::SMLDeformerInputWidget::AddSection(TSharedPtr<SWidget> Widget,const FSectionInfo & SectionInfo)
```

AST · строки 34–85

```
36 Операция — SectionVerticalBox->AddSlot() .AutoHeight() [ SNew(SExpandableArea) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Header")) .BodyBorderImage(FAppStyle::Get().GetBrush("Brushes.Recessed")) .HeaderPadding(FMargin(4.0f, 2.0f)) .Padding(0.0f) .MaxHeight(300.0f) .AllowAnimatedTransition(false) .HeaderContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(SectionInfo.SectionTitle) .TextStyle(FAppStyle::Get(), "ButtonText") .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .AutoWidth() .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(SectionInfo.PlusButtonTooltip) .OnClicked(SectionInfo.PlusButtonPressed) .ContentPadding(FMargin(1, 0)) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.PlusCircle")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] .BodyContent() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Header")) .Padding(FMargin(8.0f, 2.0f)) [ Widget.ToSharedRef() ] ] ]
```

<a id="sym-79645"></a>

## UE::MLDeformer::SMLDeformerInputWidget::ShowBonesPlusIconContextMenu

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputWidget.cpp, строка 87 · function

```
FReply UE::MLDeformer::SMLDeformerInputWidget::ShowBonesPlusIconContextMenu()
```

AST · строки 87–113

```
89 Объявляет — const FMLDeformerInputBonesWidgetCommands& Actions = FMLDeformerInputBonesWidgetCommands::Get();
90 Объявляет — FMenuBuilder Menu(true, BonesCommandList);
91 Вызывает Menu.BeginSection("BoneManagementActions", LOCTEXT("BoneManagementActionsHeading", "Bone Management"))
93 Вызывает Menu.AddMenuEntry(Actions.AddInputBones)
94 Вызывает Menu.AddMenuEntry(Actions.AddAnimatedBones)
96 Если (!EditorModel->GetModel()->GetBoneIncludeList().IsEmpty())
98   Вызывает Menu.AddMenuEntry(Actions.ClearInputBones)
101 Вызывает Menu.EndSection()
103 Вызывает AddInputBonesPlusIconMenuItems(Menu)
105 Вызывает FSlateApplication::Get().PushMenu( AsShared(), FWidgetPath(), Menu.MakeWidget(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::TopMenu))
112 Возвращает FReply::Handled()
```

<a id="sym-79646"></a>

## UE::MLDeformer::SMLDeformerInputWidget::CreateBonesWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputWidget.cpp, строка 115 · function

```
void UE::MLDeformer::SMLDeformerInputWidget::CreateBonesWidget()
```

AST · строки 115–130

```
117 Записывает в BonesCommandList значение MakeShared<FUICommandList>()
119 Вызывает SAssignNew(InputBonesWidget, SMLDeformerInputBonesWidget) .EditorModel(EditorModel) .InputWidget(SharedThis(this))
123 Объявляет — FSectionInfo SectionInfo;
124 Записывает в SectionInfo.SectionTitle значение TAttribute<FText>::CreateSP(InputBonesWidget.Get(), &SMLDeformerInputBonesWidget::GetSectionTitle)
125 Записывает в SectionInfo.PlusButtonPressed значение FOnClicked::CreateSP(this, &SMLDeformerInputWidget::ShowBonesPlusIconContextMenu)
126 Записывает в SectionInfo.PlusButtonTooltip значение LOCTEXT("BonesPlusButtonTooltip", "Manage bone list.")
127 Вызывает AddSection(InputBonesWidget, SectionInfo)
129 Вызывает InputBonesWidget->BindCommands(BonesCommandList)
```

<a id="sym-79647"></a>

## UE::MLDeformer::SMLDeformerInputWidget::CreateCurvesWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputWidget.cpp, строка 132 · function

```
void UE::MLDeformer::SMLDeformerInputWidget::CreateCurvesWidget()
```

AST · строки 132–147

```
134 Записывает в CurvesCommandList значение MakeShared<FUICommandList>()
136 Вызывает SAssignNew(InputCurvesWidget, SMLDeformerInputCurvesWidget) .EditorModel(EditorModel) .InputWidget(SharedThis(this))
140 Объявляет — FSectionInfo SectionInfo;
141 Записывает в SectionInfo.SectionTitle значение TAttribute<FText>::CreateSP(InputCurvesWidget.Get(), &SMLDeformerInputCurvesWidget::GetSectionTitle)
142 Записывает в SectionInfo.PlusButtonPressed значение FOnClicked::CreateSP(this, &SMLDeformerInputWidget::ShowCurvesPlusIconContextMenu)
143 Записывает в SectionInfo.PlusButtonTooltip значение LOCTEXT("CurvesPlusButtonTooltip", "Manage curve list.")
144 Вызывает AddSection(InputCurvesWidget, SectionInfo)
146 Вызывает InputCurvesWidget->BindCommands(CurvesCommandList)
```

<a id="sym-79648"></a>

## UE::MLDeformer::SMLDeformerInputWidget::ShowCurvesPlusIconContextMenu

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputWidget.cpp, строка 149 · function

```
FReply UE::MLDeformer::SMLDeformerInputWidget::ShowCurvesPlusIconContextMenu()
```

AST · строки 149–175

```
151 Объявляет — const FMLDeformerInputCurvesWidgetCommands& Actions = FMLDeformerInputCurvesWidgetCommands::Get();
152 Объявляет — FMenuBuilder Menu(true, CurvesCommandList);
153 Вызывает Menu.BeginSection("CurveManagementActions", LOCTEXT("CurveManagementActionsHeading", "Curve Management"))
155 Вызывает Menu.AddMenuEntry(Actions.AddInputCurves)
156 Вызывает Menu.AddMenuEntry(Actions.AddAnimatedCurves)
158 Если (!EditorModel->GetModel()->GetCurveIncludeList().IsEmpty())
160   Вызывает Menu.AddMenuEntry(Actions.ClearInputCurves)
163 Вызывает Menu.EndSection()
165 Вызывает AddInputCurvesPlusIconMenuItems(Menu)
167 Вызывает FSlateApplication::Get().PushMenu( AsShared(), FWidgetPath(), Menu.MakeWidget(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::TopMenu))
174 Возвращает FReply::Handled()
```

<a id="sym-79649"></a>

## UE::MLDeformer::SMLDeformerInputWidget::AddSectionSeparator

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputWidget.cpp, строка 178 · function

```
void UE::MLDeformer::SMLDeformerInputWidget::AddSectionSeparator()
```

AST · строки 178–186

```
180 Операция — SectionVerticalBox->AddSlot() .AutoHeight() [ SNew(SSeparator) .Thickness(2.0f) ]
```

<a id="sym-79650"></a>

## UE::MLDeformer::SMLDeformerInputWidget::Construct

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputWidget.cpp, строка 188 · function

```
void UE::MLDeformer::SMLDeformerInputWidget::Construct(const FArguments & InArgs)
```

AST · строки 188–200

```
190 Записывает в EditorModel значение InArgs._EditorModel
192 Операция — ChildSlot [ SAssignNew(SectionVerticalBox, SVerticalBox) ]
197 Вызывает CreateBonesWidget()
198 Вызывает AddSectionSeparator()
199 Вызывает CreateCurvesWidget()
```

<a id="sym-79651"></a>

## UE::MLDeformer::SMLDeformerInputWidget::Refresh

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputWidget.cpp, строка 202 · function

```
void UE::MLDeformer::SMLDeformerInputWidget::Refresh()
```

AST · строки 202–213

```
204 Если (InputBonesWidget.IsValid())
206   Вызывает InputBonesWidget->Refresh()
209 Если (InputCurvesWidget.IsValid())
211   Вызывает InputCurvesWidget->Refresh()
```

<a id="sym-79652"></a>

## UE::MLDeformer::SMLDeformerInputWidget::ClearSelectionForAllWidgetsExceptThis

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputWidget.cpp, строка 215 · function

```
void UE::MLDeformer::SMLDeformerInputWidget::ClearSelectionForAllWidgetsExceptThis(TSharedPtr<SWidget> ExceptThisWidget)
```

AST · строки 215–226

```
217 Если (InputBonesWidget.IsValid() && ExceptThisWidget != InputBonesWidget->GetTreeWidget())
219   Вызывает InputBonesWidget->GetTreeWidget()->ClearSelection()
222 Если (InputCurvesWidget.IsValid() && ExceptThisWidget != InputCurvesWidget->GetListWidget())
224   Вызывает InputCurvesWidget->GetListWidget()->ClearSelection()
```

<a id="sym-79653"></a>

## UE::MLDeformer::SMLDeformerInputWidget::RegisterCommands

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputWidget.cpp, строка 228 · function

```
void UE::MLDeformer::SMLDeformerInputWidget::RegisterCommands()
```

AST · строки 228–232

```
230 Вызывает FMLDeformerInputBonesWidgetCommands::Register()
231 Вызывает FMLDeformerInputCurvesWidgetCommands::Register()
```

<a id="sym-79654"></a>

## UE::MLDeformer::SMLDeformerInputWidget::UnregisterCommands

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputWidget.cpp, строка 234 · function

```
void UE::MLDeformer::SMLDeformerInputWidget::UnregisterCommands()
```

AST · строки 234–238

```
236 Вызывает FMLDeformerInputBonesWidgetCommands::Unregister()
237 Вызывает FMLDeformerInputCurvesWidgetCommands::Unregister()
```

<a id="sym-79655"></a>

## UE::MLDeformer::SMLDeformerInputWidget::GetJsonObject

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputWidget.cpp, строка 240 · function

```
TSharedPtr<FJsonObject> UE::MLDeformer::SMLDeformerInputWidget::GetJsonObject(const FString & JsonString)
```

AST · строки 240–250

```
242 Объявляет — TSharedPtr<FJsonObject> JsonObject;
243 Объявляет — const TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(JsonString);
244 Если (FJsonSerializer::Deserialize(Reader, JsonObject))
246   Возвращает JsonObject
249 Возвращает TSharedPtr<FJsonObject>()
```

<a id="sym-79656"></a>

## UE::MLDeformer::SMLDeformerInputWidget::ExtractStringFromJson

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputWidget.cpp, строка 252 · function

```
bool UE::MLDeformer::SMLDeformerInputWidget::ExtractStringFromJson(const TSharedPtr<FJsonObject> & JsonObject,const FString & Key,FString & OutString)
```

AST · строки 252–263

```
254 Если (JsonObject.IsValid())
256   Если (JsonObject->HasTypedField(Key, EJson::String))
258     Записывает в OutString значение JsonObject->GetStringField(Key)
259     Возвращает true
262 Возвращает false
```

<a id="sym-79657"></a>

## UE::MLDeformer::SMLDeformerInputWidget::HasValidClipBoardData

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputWidget.cpp, строка 265 · function

```
bool UE::MLDeformer::SMLDeformerInputWidget::HasValidClipBoardData(const FString & DataTypeId,TSharedPtr<FJsonObject> & OutJsonObject)
```

AST · строки 265–288

```
268 Объявляет — FString Text;
269 Вызывает FPlatformApplicationMisc::ClipboardPaste(Text)
271 Объявляет — const TSharedPtr<FJsonObject> JsonObject = GetJsonObject(Text);
272 Если (JsonObject.IsValid())
274   Записывает в OutJsonObject значение JsonObject
278   Объявляет — FString DataTypeIdValue;
279   Если (ExtractStringFromJson(JsonObject, TEXT("DataId"), DataTypeIdValue))
281     Возвращает DataTypeIdValue.Compare(DataTypeId, ESearchCase::IgnoreCase) == 0
286 Записывает в OutJsonObject значение JsonObject
287 Возвращает false
```

<a id="sym-79658"></a>

## UE::MLDeformer::SMLDeformerInputWidget::GetBonesCommandList

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputWidget.cpp, строка 290 · function

```
TSharedPtr<FUICommandList> UE::MLDeformer::SMLDeformerInputWidget::GetBonesCommandList() const
```

AST · строки 290–293

```
292 Возвращает BonesCommandList
```

<a id="sym-79659"></a>

## UE::MLDeformer::SMLDeformerInputWidget::GetCurvesCommandList

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputWidget.cpp, строка 295 · function

```
TSharedPtr<FUICommandList> UE::MLDeformer::SMLDeformerInputWidget::GetCurvesCommandList() const
```

AST · строки 295–298

```
297 Возвращает CurvesCommandList
```

<a id="sym-79660"></a>

## UE::MLDeformer::SMLDeformerInputWidget::GetExtraBonePickerWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerInputWidget.cpp, строка 300 · function

```
TSharedPtr<SWidget> UE::MLDeformer::SMLDeformerInputWidget::GetExtraBonePickerWidget()
```

AST · строки 300–303

```
302 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-79661"></a>

## UE::MLDeformer::SMLDeformerMaskConfigDialog::Construct

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerMaskConfigDialog.cpp, строка 17 · function

```
void UE::MLDeformer::SMLDeformerMaskConfigDialog::Construct(const FArguments & InArgs,FMLDeformerEditorModel * InEditorModel)
```

AST · строки 17–106

```
19 Вызывает check(InEditorModel)
21 Записывает в MaskInfo значение InArgs._InitialMaskInfo
22 Записывает в EditorModel значение InEditorModel
23 Записывает в OnSetNewVertexAttributeValues значение InArgs._OnSetNewVertexAttributeValues
25 Вызывает MaskingModeNames.Add(MakeShared<FString>(LOCTEXT("MaskModeNameGenerated", "Auto Generated").ToString()))
26 Вызывает MaskingModeNames.Add(MakeShared<FString>(LOCTEXT("MaskModeNameVertexAttribute", "Mesh Vertex Attribute").ToString()))
29 Объявляет — TSharedPtr<SWidget> MeshAttributeModeWidget = CreateMeshAttributeModeWidget();
30 Вызывает MeshAttributeModeWidget->SetVisibility(TAttribute<EVisibility>::CreateLambda([this]() { return (MaskInfo.MaskMode == EMLDeformerMaskingMode::VertexAttribute) ? EVisibility::Visible : EVisibility::Hidden; }))
35 Вызывает UpdateAttributeNames()
37 Вызывает SCustomDialog::Construct ( SCustomDialog::FArguments() .AutoCloseOnButtonPress(true) .Title(LOCTEXT("DialogTitle", "Mask Configuration")) .UseScrollBox(false) .Buttons( { SCustomDialog::FButton(LOCTEXT("OKText", "OK")) .SetPrimary(true) .SetFocus(), SCustomDialog::FButton(LOCTEXT("CancelText", "Cancel")) }) .Content() [ SNew(SBox) .Padding(FMargin(10.0f, 10.0f)) .MinDesiredWidth(400.0f) .HAlign(EHorizontalAlignment::HAlign_Fill) .VAlign(EVerticalAlignment::VAlign_Fill) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(4.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f) .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("MaskingModeLabel", "Masking Mode:")) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f) .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(SComboBox<TSharedPtr<FString>>) .ToolTipText(LOCTEXT("MaskingModeToolTip", "Specify whether you would like to use auto-generated masks or use a vertex attribute on the mesh, which can be painted.")) .OptionsSource(&MaskingModeNames) .OnGenerateWidget_Lambda([this](const TSharedPtr<FString>& Name) { return SNew(STextBlock) .Text(FText::FromString(*Name)); }) .OnSelectionChanged_Lambda([this](TSharedPtr<FString> Selected, ESelectInfo::Type) { const int32 Index = MaskingModeNames.Find(Selected); check(Index != INDEX_NONE); MaskInfo.MaskMode = static_cast<EMLDeformerMaskingMode>(Index); }) [ SNew(STextBlock) .Text_Lambda([this]() { return FText::FromString(*MaskModeEnumToString(MaskInfo.MaskMode)); }) ] ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(4.0f) [ MeshAttributeModeWidget.ToSharedRef() ] ] ] )
```

<a id="sym-79662"></a>

## UE::MLDeformer::SMLDeformerMaskConfigDialog::Construct::__anon39e5cfe90102

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerMaskConfigDialog.cpp, строка 31 · function

```
UE::MLDeformer::SMLDeformerMaskConfigDialog::Construct::__anon39e5cfe90102()
```

Лямбда AST · строки 31–33

```
30 Захват лямбды — [this]
32 Возвращает (MaskInfo.MaskMode == EMLDeformerMaskingMode::VertexAttribute) ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-79663"></a>

## UE::MLDeformer::SMLDeformerMaskConfigDialog::Construct::__anon39e5cfe90202

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerMaskConfigDialog.cpp, строка 81 · function

```
UE::MLDeformer::SMLDeformerMaskConfigDialog::Construct::__anon39e5cfe90202(const TSharedPtr<FString>& Name)
```

Лямбда AST · строки 81–84

```
80 Захват лямбды — [this]
82 Возвращает SNew(STextBlock) .Text(FText::FromString(*Name))
```

<a id="sym-79664"></a>

## UE::MLDeformer::SMLDeformerMaskConfigDialog::Construct::__anon39e5cfe90302

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerMaskConfigDialog.cpp, строка 86 · function

```
UE::MLDeformer::SMLDeformerMaskConfigDialog::Construct::__anon39e5cfe90302(TSharedPtr<FString> Selected, ESelectInfo::Type)
```

Лямбда AST · строки 86–90

```
85 Захват лямбды — [this]
87 Объявляет — const int32 Index = MaskingModeNames.Find(Selected);
88 Вызывает check(Index != INDEX_NONE)
89 Записывает в MaskInfo.MaskMode значение static_cast<EMLDeformerMaskingMode>(Index)
```

<a id="sym-79665"></a>

## UE::MLDeformer::SMLDeformerMaskConfigDialog::Construct::__anon39e5cfe90402

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerMaskConfigDialog.cpp, строка 93 · function

```
UE::MLDeformer::SMLDeformerMaskConfigDialog::Construct::__anon39e5cfe90402()
```

Лямбда AST · строки 93–93

```
93 Захват лямбды — [this]
93 Возвращает FText::FromString(*MaskModeEnumToString(MaskInfo.MaskMode))
```

<a id="sym-79666"></a>

## UE::MLDeformer::SMLDeformerMaskConfigDialog::UpdateAttributeNames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerMaskConfigDialog.cpp, строка 108 · function

```
void UE::MLDeformer::SMLDeformerMaskConfigDialog::UpdateAttributeNames()
```

AST · строки 108–112

```
110 Вызывает check(EditorModel)
111 Записывает в AttributeNames значение EditorModel->GetModel()->GetVertexAttributeNames()
```

<a id="sym-79667"></a>

## UE::MLDeformer::SMLDeformerMaskConfigDialog::MaskModeEnumToString

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerMaskConfigDialog.cpp, строка 114 · function

```
TSharedPtr<FString> UE::MLDeformer::SMLDeformerMaskConfigDialog::MaskModeEnumToString(EMLDeformerMaskingMode MaskMode) const
```

AST · строки 114–118

```
116 Объявляет — const int32 Index = static_cast<int32>(MaskMode);
117 Возвращает MaskingModeNames[Index]
```

<a id="sym-79668"></a>

## UE::MLDeformer::SMLDeformerMaskConfigDialog::CreateMeshAttributeModeWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerMaskConfigDialog.cpp, строка 120 · function

```
TSharedPtr<SWidget> UE::MLDeformer::SMLDeformerMaskConfigDialog::CreateMeshAttributeModeWidget()
```

AST · строки 120–170

```
122 Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 2.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(4.0f, 0.0f) .AutoWidth() .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("AttributeName", "Attribute Name:")) ] +SHorizontalBox::Slot() .Padding(4.0f, 0.0f) .VAlign(EVerticalAlignment::VAlign_Center) [ SAssignNew(VertexAttributeComboWidget, SComboBox<FName>) .OptionsSource(&AttributeNames) .OnGenerateWidget_Lambda([this](const FName& Name) { return SNew(STextBlock) .Text(FText::FromName(Name)); }) .OnSelectionChanged_Lambda([this](FName Selected, ESelectInfo::Type) { MaskInfo.VertexAttributeName = Selected; }) [ SNew(STextBlock) .Text_Lambda([this]() { return FText::FromName(MaskInfo.VertexAttributeName); }) ] ] +SHorizontalBox::Slot() .VAlign(EVerticalAlignment::VAlign_Center) .Padding(0.0f, 2.0f) .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("CreateButton", "Create New")) .ToolTipText(LOCTEXT("CreateButtonTooltip", "Create a new vertex attribute on the Skeletal Mesh. This will modify the Skeletal Mesh, so please make sure to save it.")) .HAlign(EHorizontalAlignment::HAlign_Center) .VAlign(EVerticalAlignment::VAlign_Center) .OnClicked_Raw(this, &SMLDeformerMaskConfigDialog::OnCreateVertexAttributeClicked) ] ]
```

<a id="sym-79669"></a>

## UE::MLDeformer::SMLDeformerMaskConfigDialog::CreateMeshAttributeModeWidget::__anon39e5cfe90502

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerMaskConfigDialog.cpp, строка 144 · function

```
UE::MLDeformer::SMLDeformerMaskConfigDialog::CreateMeshAttributeModeWidget::__anon39e5cfe90502(const FName& Name)
```

Лямбда AST · строки 144–147

```
143 Захват лямбды — [this]
145 Возвращает SNew(STextBlock) .Text(FText::FromName(Name))
```

<a id="sym-79670"></a>

## UE::MLDeformer::SMLDeformerMaskConfigDialog::CreateMeshAttributeModeWidget::__anon39e5cfe90602

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerMaskConfigDialog.cpp, строка 149 · function

```
UE::MLDeformer::SMLDeformerMaskConfigDialog::CreateMeshAttributeModeWidget::__anon39e5cfe90602(FName Selected, ESelectInfo::Type)
```

Лямбда AST · строки 149–151

```
148 Захват лямбды — [this]
150 Записывает в MaskInfo.VertexAttributeName значение Selected
```

<a id="sym-79671"></a>

## UE::MLDeformer::SMLDeformerMaskConfigDialog::CreateMeshAttributeModeWidget::__anon39e5cfe90702

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerMaskConfigDialog.cpp, строка 154 · function

```
UE::MLDeformer::SMLDeformerMaskConfigDialog::CreateMeshAttributeModeWidget::__anon39e5cfe90702()
```

Лямбда AST · строки 154–154

```
154 Захват лямбды — [this]
154 Возвращает FText::FromName(MaskInfo.VertexAttributeName)
```

<a id="sym-79672"></a>

## UE::MLDeformer::SMLDeformerMaskConfigDialog::OnCreateVertexAttributeClicked

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerMaskConfigDialog.cpp, строка 172 · function

```
FReply UE::MLDeformer::SMLDeformerMaskConfigDialog::OnCreateVertexAttributeClicked()
```

AST · строки 172–213

```
174 Объявляет — USkeletalMesh* SkeletalMesh = EditorModel->GetModel()->GetSkeletalMesh();
175 Если (!SkeletalMesh)
177   Возвращает FReply::Handled()
181 Объявляет — TSharedPtr<SMLDeformerNewVertexAttributeDialog> Dialog = SNew(SMLDeformerNewVertexAttributeDialog, SkeletalMesh) .bAutoCreateAttribute(true) .DefaultAttributeValue(0.0f);
185 Объявляет — const SMLDeformerNewVertexAttributeDialog::EReturnCode ReturnCode = Dialog->ShowModal();
189 Если (ReturnCode == SMLDeformerNewVertexAttributeDialog::EReturnCode::CreatePressed)
192   Вызывает UpdateAttributeNames()
195   Объявляет — const FName NewAttributeName = *Dialog->GetAttributeName();
196   Если (VertexAttributeComboWidget.IsValid())
198     Вызывает VertexAttributeComboWidget->SetSelectedItem(NewAttributeName)
202   Объявляет — const int32 LODIndex = 0;
203   Объявляет — FMeshDescription* MeshDescription = SkeletalMesh->GetMeshDescription(LODIndex);
204   Если (MeshDescription)
206     Вызывает check(MeshDescription->VertexAttributes().HasAttribute(NewAttributeName))
207     Объявляет — TVertexAttributesRef<float> AttributeRef = MeshDescription->VertexAttributes().GetAttributesRef<float>(NewAttributeName);
208     Вызывает OnSetNewVertexAttributeValues.ExecuteIfBound(AttributeRef)
212 Возвращает FReply::Handled()
```

<a id="sym-79673"></a>

## UE::MLDeformer::SMLDeformerNewVertexAttributeDialog::Construct

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerNewVertexAttributeDialog.cpp, строка 17 · function

```
void UE::MLDeformer::SMLDeformerNewVertexAttributeDialog::Construct(const FArguments & InArgs,USkeletalMesh * InSkeletalMesh)
```

AST · строки 17–116

```
19 Записывает в SkeletalMesh значение InSkeletalMesh
21 Записывает в bAutoCreate значение InArgs._bAutoCreateAttribute
22 Записывает в DefaultAttributeValue значение InArgs._DefaultAttributeValue
24 Объявляет — TSharedPtr<SEditableTextBox> AttributeNameEditWidget;
25 Вызывает SWindow::Construct ( SWindow::FArguments() .Title(LOCTEXT("EnterAttributesNameDialogTitle", "Create New Vertex Attribute")) .SizingRule(ESizingRule::Autosized) .SupportsMinimize(false) .SupportsMaximize(false) .IsTopmostWindow(true) [ SNew(SBox) .Padding(FMargin(10.0f, 10.0f)) .HAlign(EHorizontalAlignment::HAlign_Fill) .VAlign(EVerticalAlignment::VAlign_Fill) [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(4.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 4.0f, 0.0f) .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("CreateNewAttributeNameLabel", "Attribute Name:")) ] +SHorizontalBox::Slot() .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(SBox) .MinDesiredWidth(200.0f) [ SAssignNew(AttributeNameEditWidget, SEditableTextBox) .OnKeyDownHandler(this, &SMLDeformerNewVertexAttributeDialog::OnKeyDown) .OnTextChanged_Lambda([this](const FText& InText) { AttributeName = InText.ToString(); }) ] ] ] +SVerticalBox::Slot() .Padding(4.0f) .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("AttributeExistsError", "There already is an attribute with that name!")) .ColorAndOpacity(FLinearColor::Red) .Visibility_Lambda([this]() { return HasVertexAttribute(SkeletalMesh, *AttributeName) ? EVisibility::Visible : EVisibility::Hidden; }) ] +SVerticalBox::Slot() .AutoHeight() .Padding(4.0f) .HAlign(EHorizontalAlignment::HAlign_Right) .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(FAppStyle::Get().GetMargin("StandardDialog.SlotPadding")) [ SAssignNew(CreateButton, SButton) .Text(LOCTEXT("CreateButtonText", "Create")) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("PrimaryButton")) .IsEnabled_Lambda([this]() { return !AttributeName.IsEmpty() && !HasVertexAttribute(SkeletalMesh, *AttributeName); }) .OnClicked(this, &SMLDeformerNewVertexAttributeDialog::OnCreateClicked) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(FAppStyle::Get().GetMargin("StandardDialog.SlotPadding")) [ SNew(SButton) .Text(LOCTEXT("CancelButtonText", "Cancel")) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("Button")) .OnClicked_Lambda([this]() { ReturnCode = EReturnCode::Canceled; RequestDestroyWindow(); return FReply::Handled(); }) ] ] ] ] )
115 Вызывает SetWidgetToFocusOnActivate(AttributeNameEditWidget)
```

<a id="sym-79674"></a>

## UE::MLDeformer::SMLDeformerNewVertexAttributeDialog::Construct::__anon0e1783230102

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerNewVertexAttributeDialog.cpp, строка 61 · function

```
UE::MLDeformer::SMLDeformerNewVertexAttributeDialog::Construct::__anon0e1783230102(const FText& InText)
```

Лямбда AST · строки 61–63

```
60 Захват лямбды — [this]
62 Записывает в AttributeName значение InText.ToString()
```

<a id="sym-79675"></a>

## UE::MLDeformer::SMLDeformerNewVertexAttributeDialog::Construct::__anon0e1783230202

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerNewVertexAttributeDialog.cpp, строка 74 · function

```
UE::MLDeformer::SMLDeformerNewVertexAttributeDialog::Construct::__anon0e1783230202()
```

Лямбда AST · строки 74–74

```
74 Захват лямбды — [this]
74 Возвращает HasVertexAttribute(SkeletalMesh, *AttributeName) ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-79676"></a>

## UE::MLDeformer::SMLDeformerNewVertexAttributeDialog::Construct::__anon0e1783230302

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerNewVertexAttributeDialog.cpp, строка 91 · function

```
UE::MLDeformer::SMLDeformerNewVertexAttributeDialog::Construct::__anon0e1783230302()
```

Лямбда AST · строки 91–93

```
90 Захват лямбды — [this]
92 Возвращает !AttributeName.IsEmpty() && !HasVertexAttribute(SkeletalMesh, *AttributeName)
```

<a id="sym-79677"></a>

## UE::MLDeformer::SMLDeformerNewVertexAttributeDialog::Construct::__anon0e1783230402

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerNewVertexAttributeDialog.cpp, строка 104 · function

```
UE::MLDeformer::SMLDeformerNewVertexAttributeDialog::Construct::__anon0e1783230402()
```

Лямбда AST · строки 104–108

```
103 Захват лямбды — [this]
105 Записывает в ReturnCode значение EReturnCode::Canceled
106 Вызывает RequestDestroyWindow()
107 Возвращает FReply::Handled()
```

<a id="sym-79678"></a>

## UE::MLDeformer::SMLDeformerNewVertexAttributeDialog::OnCreateClicked

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerNewVertexAttributeDialog.cpp, строка 118 · function

```
FReply UE::MLDeformer::SMLDeformerNewVertexAttributeDialog::OnCreateClicked()
```

AST · строки 118–129

```
120 Если (bAutoCreate)
122   Вызывает check(SkeletalMesh)
123   Объявляет — const bool bCreateResult = CreateVertexAttribute(*SkeletalMesh, AttributeName, DefaultAttributeValue);
124   Вызывает check(bCreateResult)
126 Записывает в ReturnCode значение EReturnCode::CreatePressed
127 Вызывает RequestDestroyWindow()
128 Возвращает FReply::Handled()
```

<a id="sym-79679"></a>

## UE::MLDeformer::SMLDeformerNewVertexAttributeDialog::OnKeyDown

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerNewVertexAttributeDialog.cpp, строка 131 · function

```
FReply UE::MLDeformer::SMLDeformerNewVertexAttributeDialog::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 131–146

```
133 Если (InKeyEvent.GetKey() == EKeys::Escape)
135   Записывает в ReturnCode значение EReturnCode::Canceled
136   Вызывает RequestDestroyWindow()
137   Возвращает FReply::Handled()
140 Если (InKeyEvent.GetKey() == EKeys::Enter && CreateButton.IsValid() && CreateButton->IsEnabled())
142   Возвращает OnCreateClicked()
145 Возвращает FReply::Unhandled()
```

<a id="sym-79680"></a>

## UE::MLDeformer::SMLDeformerNewVertexAttributeDialog::HasVertexAttribute

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerNewVertexAttributeDialog.cpp, строка 148 · function

```
bool UE::MLDeformer::SMLDeformerNewVertexAttributeDialog::HasVertexAttribute(const USkeletalMesh * SkeletalMesh,FName InAttributeName)
```

AST · строки 148–161

```
150 Если (SkeletalMesh)
152   Объявляет — const int32 LODIndex = 0;
153   Объявляет — const FMeshDescription* MeshDescription = SkeletalMesh->GetMeshDescription(LODIndex);
154   Если (MeshDescription)
156     Возвращает MeshDescription->VertexAttributes().HasAttribute(InAttributeName)
160 Возвращает false
```

<a id="sym-79681"></a>

## UE::MLDeformer::SMLDeformerNewVertexAttributeDialog::ShowModal

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerNewVertexAttributeDialog.cpp, строка 163 · function

```
SMLDeformerNewVertexAttributeDialog::EReturnCode UE::MLDeformer::SMLDeformerNewVertexAttributeDialog::ShowModal()
```

AST · строки 163–169

```
165 Объявляет — UEditorEngine* Editor = Cast<UEditorEngine>(GEngine);
166 Вызывает check(Editor)
167 Вызывает Editor->EditorAddModalWindow(SharedThis(this))
168 Возвращает ReturnCode
```

<a id="sym-79682"></a>

## UE::MLDeformer::SMLDeformerNewVertexAttributeDialog::CreateVertexAttribute

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerNewVertexAttributeDialog.cpp, строка 171 · function

```
bool UE::MLDeformer::SMLDeformerNewVertexAttributeDialog::CreateVertexAttribute(USkeletalMesh & SkeletalMesh,const FString & AttributeName,float DefaultValue)
```

AST · строки 171–188

```
173 Объявляет — const int32 LODIndex = 0;
174 Объявляет — FMeshDescription* MeshDescription = SkeletalMesh.GetMeshDescription(LODIndex);
175 Если (!MeshDescription)
177   Возвращает false
180 Если (MeshDescription->VertexAttributes().HasAttribute(*AttributeName))
182   Возвращает false
185 Вызывает MeshDescription->VertexAttributes().RegisterAttribute<float>(*AttributeName, 1, DefaultValue)
187 Возвращает SkeletalMesh.CommitMeshDescription(LODIndex)
```

<a id="sym-79683"></a>

## UE::MLDeformer::FPaintSectionAreaViewArgs::FPaintSectionAreaViewArgs

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 44 · function

```
UE::MLDeformer::FPaintSectionAreaViewArgs::FPaintSectionAreaViewArgs()
```

AST · строки 44–46

```
45 Инициализирует — : bDisplayTickLines(false), bDisplayScrubPosition(false)
46 Пустое тело функции.
```

<a id="sym-79684"></a>

## UE::MLDeformer::FMLTimeSliderController::FMLTimeSliderController

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 63 · prototype

```
UE::MLDeformer::FMLTimeSliderController::FMLTimeSliderController(const FTimeSliderArgs & InArgs,TWeakPtr<FMLDeformerEditorModel> InWeakModel,TWeakPtr<SMLDeformerTimeline> InWeakTimeline)
```

[Разбор связанной реализации](symbols-0080.md#sym-79727)

<a id="sym-79685"></a>

## UE::MLDeformer::FMLTimeSliderController::DetermineOptimalSpacing

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 73 · prototype

```
float UE::MLDeformer::FMLTimeSliderController::DetermineOptimalSpacing(float InPixelsPerInput,uint32 MinTick,float MinTickSpacing) const
```

Комментарий исходника

```
Determines the optimal spacing between tick marks in the slider for a given pixel density.
Increments until a minimum amount of slate units specified by MinTick is reached.
@param InPixelsPerInput The density of pixels between each input.
@param MinTick The minimum slate units per tick allowed.
@param MinTickSpacing The minimum tick spacing in time units allowed.
@return The optimal spacing in time units.
```

<a id="sym-79686"></a>

## UE::MLDeformer::FMLTimeSliderController::SetModel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 74 · prototype

```
void UE::MLDeformer::FMLTimeSliderController::SetModel(TWeakPtr<FMLDeformerEditorModel> InModel)
```

[Разбор связанной реализации](symbols-0080.md#sym-79728)

<a id="sym-79687"></a>

## UE::MLDeformer::FMLTimeSliderController::OnPaintTimeSlider

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 75 · prototype

```
int32 UE::MLDeformer::FMLTimeSliderController::OnPaintTimeSlider(bool bMirrorLabels,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79734)

<a id="sym-79688"></a>

## UE::MLDeformer::FMLTimeSliderController::OnPaintViewArea

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 76 · prototype

```
int32 UE::MLDeformer::FMLTimeSliderController::OnPaintViewArea(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,bool bEnabled,const FPaintViewAreaArgs & Args) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79743)

<a id="sym-79689"></a>

## UE::MLDeformer::FMLTimeSliderController::OnMouseButtonDown

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 77 · prototype

```
FReply UE::MLDeformer::FMLTimeSliderController::OnMouseButtonDown(SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0080.md#sym-79737)

<a id="sym-79690"></a>

## UE::MLDeformer::FMLTimeSliderController::OnMouseButtonUp

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 78 · prototype

```
FReply UE::MLDeformer::FMLTimeSliderController::OnMouseButtonUp(SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0080.md#sym-79738)

<a id="sym-79691"></a>

## UE::MLDeformer::FMLTimeSliderController::OnMouseMove

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 79 · prototype

```
FReply UE::MLDeformer::FMLTimeSliderController::OnMouseMove(SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0080.md#sym-79739)

<a id="sym-79692"></a>

## UE::MLDeformer::FMLTimeSliderController::OnMouseWheel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 80 · prototype

```
FReply UE::MLDeformer::FMLTimeSliderController::OnMouseWheel(SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0080.md#sym-79741)

<a id="sym-79693"></a>

## UE::MLDeformer::FMLTimeSliderController::OnCursorQuery

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 81 · prototype

```
FCursorReply UE::MLDeformer::FMLTimeSliderController::OnCursorQuery(const SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79742)

<a id="sym-79694"></a>

## UE::MLDeformer::FMLTimeSliderController::SetViewRange

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 82 · prototype

```
void UE::MLDeformer::FMLTimeSliderController::SetViewRange(double NewRangeMin,double NewRangeMax,EViewRangeInterpolation Interpolation)
```

[Разбор связанной реализации](symbols-0080.md#sym-79746)

<a id="sym-79695"></a>

## UE::MLDeformer::FMLTimeSliderController::SetClampRange

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 83 · prototype

```
void UE::MLDeformer::FMLTimeSliderController::SetClampRange(double NewRangeMin,double NewRangeMax)
```

[Разбор связанной реализации](symbols-0080.md#sym-79747)

<a id="sym-79696"></a>

## UE::MLDeformer::FMLTimeSliderController::SetPlayRange

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 84 · prototype

```
void UE::MLDeformer::FMLTimeSliderController::SetPlayRange(FFrameNumber RangeStart,int32 RangeDuration)
```

[Разбор связанной реализации](symbols-0080.md#sym-79748)

<a id="sym-79697"></a>

## UE::MLDeformer::FMLTimeSliderController::GetDisplayRate

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 85 · function

```
FFrameRate UE::MLDeformer::FMLTimeSliderController::GetDisplayRate() const
```

Возвращает результат TimeSliderArgs.DisplayRate.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает TimeSliderArgs.DisplayRate.Get()
```

<a id="sym-79698"></a>

## UE::MLDeformer::FMLTimeSliderController::GetTickResolution

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 86 · function

```
FFrameRate UE::MLDeformer::FMLTimeSliderController::GetTickResolution() const
```

Возвращает результат TimeSliderArgs.TickResolution.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает TimeSliderArgs.TickResolution.Get()
```

<a id="sym-79699"></a>

## UE::MLDeformer::FMLTimeSliderController::GetViewRange

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 87 · function

```
FAnimatedRange UE::MLDeformer::FMLTimeSliderController::GetViewRange() const
```

Возвращает результат TimeSliderArgs.ViewRange.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает TimeSliderArgs.ViewRange.Get()
```

<a id="sym-79700"></a>

## UE::MLDeformer::FMLTimeSliderController::GetClampRange

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 88 · function

```
FAnimatedRange UE::MLDeformer::FMLTimeSliderController::GetClampRange() const
```

Возвращает результат TimeSliderArgs.ClampRange.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–88

```
88 Возвращает TimeSliderArgs.ClampRange.Get()
```

<a id="sym-79701"></a>

## UE::MLDeformer::FMLTimeSliderController::GetPlayRange

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 89 · function

```
TRange<FFrameNumber> UE::MLDeformer::FMLTimeSliderController::GetPlayRange() const
```

AST · строки 89–89

```
89 Возвращает TimeSliderArgs.PlaybackRange.Get(TRange<FFrameNumber>())
```

<a id="sym-79702"></a>

## UE::MLDeformer::FMLTimeSliderController::GetScrubPosition

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 90 · function

```
FFrameTime UE::MLDeformer::FMLTimeSliderController::GetScrubPosition() const
```

Возвращает результат TimeSliderArgs.ScrubPosition.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает TimeSliderArgs.ScrubPosition.Get()
```

<a id="sym-79703"></a>

## UE::MLDeformer::FMLTimeSliderController::SetScrubPosition

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 91 · function

```
void UE::MLDeformer::FMLTimeSliderController::SetScrubPosition(FFrameTime InTime,bool bEvaluate)
```

Передаёт управление TimeSliderArgs.OnScrubPositionChanged.ExecuteIfBound с аргументами InTime, false, bEvaluate. Сам вызов записан как отдельная инструкция.

AST · строки 91–91

```
91 Вызывает TimeSliderArgs.OnScrubPositionChanged.ExecuteIfBound(InTime, false, bEvaluate)
```

<a id="sym-79704"></a>

## UE::MLDeformer::FMLTimeSliderController::ClampViewRange

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 98 · prototype

```
void UE::MLDeformer::FMLTimeSliderController::ClampViewRange(double & NewRangeMin,double & NewRangeMax)
```

[Разбор связанной реализации](symbols-0080.md#sym-79745)

Комментарий исходника

```
Clamp the given range to the clamp range.
@param NewRangeMin The new lower bound of the range.
@param NewRangeMax The new upper bound of the range.
```

<a id="sym-79705"></a>

## UE::MLDeformer::FMLTimeSliderController::ZoomByDelta

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 105 · prototype

```
bool UE::MLDeformer::FMLTimeSliderController::ZoomByDelta(float InDelta,float ZoomBias=0.5f)
```

[Разбор связанной реализации](symbols-0080.md#sym-79749)

Комментарий исходника

```
Zoom the range by a given delta.
@param InDelta The total amount to zoom by (+ve = zoom out, -ve = zoom in).
@param ZoomBias Bias to apply to lower/upper extents of the range (0 = lower, 0.5 = equal, 1 = upper).
```

<a id="sym-79706"></a>

## UE::MLDeformer::FMLTimeSliderController::PanByDelta

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 111 · prototype

```
void UE::MLDeformer::FMLTimeSliderController::PanByDelta(float InDelta)
```

[Разбор связанной реализации](symbols-0080.md#sym-79750)

Комментарий исходника

```
Pan the range by a given delta.
@param InDelta The total amount to pan by (+ve = pan forwards in time, -ve = pan backwards in time).
```

<a id="sym-79707"></a>

## UE::MLDeformer::FMLTimeSliderController::GetFrameTimeFromMouse

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 114 · prototype

```
FFrameTime UE::MLDeformer::FMLTimeSliderController::GetFrameTimeFromMouse(const FGeometry & Geometry,FVector2D ScreenSpacePosition) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79744)

Комментарий исходника

```
Determine frame time from a mouse position.
```

<a id="sym-79708"></a>

## UE::MLDeformer::FMLTimeSliderController::GetTimeSliderArgs

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 116 · function

```
FTimeSliderArgs & UE::MLDeformer::FMLTimeSliderController::GetTimeSliderArgs()
```

Границы Ctags · строки 116–116

```
116 Возвращает TimeSliderArgs
```

<a id="sym-79709"></a>

## UE::MLDeformer::FMLTimeSliderController::CommitScrubPosition

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 128 · prototype

```
void UE::MLDeformer::FMLTimeSliderController::CommitScrubPosition(FFrameTime NewValue,bool bIsScrubbing)
```

[Разбор связанной реализации](symbols-0080.md#sym-79740)

Комментарий исходника

```
Call this method when the user's interaction has changed the scrub position.
@param NewValue Value resulting from the user's interaction.
@param bIsScrubbing True if done via scrubbing, false if just releasing scrubbing.
```

<a id="sym-79710"></a>

## UE::MLDeformer::FMLTimeSliderController::DrawTicks

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 137 · prototype

```
void UE::MLDeformer::FMLTimeSliderController::DrawTicks(FSlateWindowElementList & OutDrawElements,const TRange<double> & ViewRange,const FScrubRangeToScreen & RangeToScreen,FDrawTickArgs & InArgs) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79733)

Комментарий исходника

```
Draw time tick marks.
@param OutDrawElements List to add draw elements to.
@param ViewRange The currently visible time range in seconds.
@param RangeToScreen Time range to screen space converter.
@param InArgs Parameters for drawing the tick lines.
```

<a id="sym-79711"></a>

## UE::MLDeformer::FMLTimeSliderController::DrawSelectionRange

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 143 · prototype

```
int32 UE::MLDeformer::FMLTimeSliderController::DrawSelectionRange(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FScrubRangeToScreen & RangeToScreen,const FPaintPlaybackRangeArgs & Args) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79735)

Комментарий исходника

```
Draw the selection range.
@return The new layer ID.
```

<a id="sym-79712"></a>

## UE::MLDeformer::FMLTimeSliderController::DrawPlaybackRange

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 149 · prototype

```
int32 UE::MLDeformer::FMLTimeSliderController::DrawPlaybackRange(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FScrubRangeToScreen & RangeToScreen,const FPaintPlaybackRangeArgs & Args) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79736)

Комментарий исходника

```
Draw the playback range.
@return the new layer ID.
```

<a id="sym-79713"></a>

## UE::MLDeformer::FMLTimeSliderController::HitTestRangeStart

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 155 · prototype

```
bool UE::MLDeformer::FMLTimeSliderController::HitTestRangeStart(const FScrubRangeToScreen & RangeToScreen,const TRange<double> & Range,float HitPixel) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79751)

Комментарий исходника

```
Hit test the lower bound of a range.
```

<a id="sym-79714"></a>

## UE::MLDeformer::FMLTimeSliderController::HitTestRangeEnd

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 160 · prototype

```
bool UE::MLDeformer::FMLTimeSliderController::HitTestRangeEnd(const FScrubRangeToScreen & RangeToScreen,const TRange<double> & Range,float HitPixel) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79752)

Комментарий исходника

```
Hit test the upper bound of a range.
```

<a id="sym-79715"></a>

## UE::MLDeformer::FMLTimeSliderController::SetPlaybackRangeStart

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 162 · prototype

```
void UE::MLDeformer::FMLTimeSliderController::SetPlaybackRangeStart(FFrameNumber NewStart)
```

[Разбор связанной реализации](symbols-0080.md#sym-79753)

<a id="sym-79716"></a>

## UE::MLDeformer::FMLTimeSliderController::SetPlaybackRangeEnd

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 163 · prototype

```
void UE::MLDeformer::FMLTimeSliderController::SetPlaybackRangeEnd(FFrameNumber NewEnd)
```

[Разбор связанной реализации](symbols-0080.md#sym-79754)

<a id="sym-79717"></a>

## UE::MLDeformer::FMLTimeSliderController::SetSelectionRangeStart

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 165 · prototype

```
void UE::MLDeformer::FMLTimeSliderController::SetSelectionRangeStart(FFrameNumber NewStart)
```

[Разбор связанной реализации](symbols-0080.md#sym-79755)

<a id="sym-79718"></a>

## UE::MLDeformer::FMLTimeSliderController::SetSelectionRangeEnd

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 166 · prototype

```
void UE::MLDeformer::FMLTimeSliderController::SetSelectionRangeEnd(FFrameNumber NewEnd)
```

[Разбор связанной реализации](symbols-0080.md#sym-79756)

<a id="sym-79719"></a>

## UE::MLDeformer::FMLTimeSliderController::ComputeFrameTimeFromMouse

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 168 · prototype

```
FFrameTime UE::MLDeformer::FMLTimeSliderController::ComputeFrameTimeFromMouse(const FGeometry & Geometry,FVector2D ScreenSpacePosition,FScrubRangeToScreen RangeToScreen,bool CheckSnapping=true) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79729)

<a id="sym-79720"></a>

## UE::MLDeformer::FMLTimeSliderController::GetHitTestScrubberPixelRange

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 178 · prototype

```
FScrubPixelRange UE::MLDeformer::FMLTimeSliderController::GetHitTestScrubberPixelRange(FFrameTime ScrubTime,const FScrubRangeToScreen & RangeToScreen) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79730)

<a id="sym-79721"></a>

## UE::MLDeformer::FMLTimeSliderController::GetScrubberPixelRange

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 179 · prototype

```
FScrubPixelRange UE::MLDeformer::FMLTimeSliderController::GetScrubberPixelRange(FFrameTime ScrubTime,const FScrubRangeToScreen & RangeToScreen) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79731)

<a id="sym-79722"></a>

## UE::MLDeformer::FMLTimeSliderController::GetScrubberPixelRange

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 180 · prototype

```
FScrubPixelRange UE::MLDeformer::FMLTimeSliderController::GetScrubberPixelRange(FFrameTime ScrubTime,FFrameRate Resolution,FFrameRate PlayRate,const FScrubRangeToScreen & RangeToScreen,float DilationPixels=0.f) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79732)

<a id="sym-79723"></a>

## UE::MLDeformer::FMLTimeSliderController::FScrubRangeToScreen::FScrubRangeToScreen

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 242 · function

```
UE::MLDeformer::FMLTimeSliderController::FScrubRangeToScreen::FScrubRangeToScreen(const TRange<double> & InViewInput,const FVector2D & InWidgetSize)
```

AST · строки 242–247

```
244 Объявляет — const float ViewInputRange = InViewInput.Size<double>();
245 Записывает в ViewStart значение InViewInput.GetLowerBoundValue()
246 Записывает в PixelsPerInput значение ViewInputRange > 0 ? (InWidgetSize.X / ViewInputRange) : 0
```

<a id="sym-79724"></a>

## UE::MLDeformer::FMLTimeSliderController::FScrubRangeToScreen::LocalXToInput

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 250 · function

```
double UE::MLDeformer::FMLTimeSliderController::FScrubRangeToScreen::LocalXToInput(float ScreenX) const
```

AST · строки 250–253

```
252 Возвращает PixelsPerInput > 0 ? (ScreenX / PixelsPerInput) + ViewStart : ViewStart
```

<a id="sym-79725"></a>

## UE::MLDeformer::FMLTimeSliderController::FScrubRangeToScreen::InputToLocalX

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 256 · function

```
float UE::MLDeformer::FMLTimeSliderController::FScrubRangeToScreen::InputToLocalX(double Input) const
```

AST · строки 256–259

```
258 Возвращает (Input - ViewStart) * PixelsPerInput
```

<a id="sym-79726"></a>

## UE::MLDeformer::GetNextSpacing

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 267 · function

```
float UE::MLDeformer::GetNextSpacing(uint32 CurrentStep)
```

AST · строки 267–279

```
269 Если (CurrentStep & 0x01)
272   Возвращает FMath::Pow(10.0f, 0.5f * ((float)(CurrentStep - 1)) + 1.0f)
274 Иначе
277   Возвращает 0.5f * FMath::Pow(10.0f, 0.5f * ((float)(CurrentStep)) + 1.0f)
```

<a id="sym-79727"></a>

## UE::MLDeformer::FMLTimeSliderController::FMLTimeSliderController

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 281 · function

```
UE::MLDeformer::FMLTimeSliderController::FMLTimeSliderController(const FTimeSliderArgs & InArgs,TWeakPtr<FMLDeformerEditorModel> InWeakModel,TWeakPtr<SMLDeformerTimeline> InWeakTimeline)
```

AST · строки 281–294

```
282 Инициализирует — : WeakModel(InWeakModel) , WeakTimeline(InWeakTimeline) , TimeSliderArgs(InArgs) , DistanceDragged(0.0f) , MouseDragType(DRAG_NONE) , bPanning(false) , DraggedTimeIndex(INDEX_NONE)
290 Записывает в ScrubFillBrush значение FAppStyle::GetBrush(TEXT("Sequencer.Timeline.ScrubFill"))
291 Записывает в ScrubHandleUpBrush значение FAppStyle::GetBrush(TEXT("Sequencer.Timeline.VanillaScrubHandleUp"))
292 Записывает в ScrubHandleDownBrush значение FAppStyle::GetBrush(TEXT("Sequencer.Timeline.VanillaScrubHandleDown"))
293 Записывает в EditableTimeBrush значение FAppStyle::GetBrush(TEXT("AnimTimeline.SectionMarker"))
```

<a id="sym-79728"></a>

## UE::MLDeformer::FMLTimeSliderController::SetModel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 296 · function

```
void UE::MLDeformer::FMLTimeSliderController::SetModel(TWeakPtr<FMLDeformerEditorModel> InModel)
```

AST · строки 296–303

```
298 Записывает в WeakModel значение InModel
299 Если (WeakTimeline.IsValid())
301   Вызывает WeakTimeline.Pin()->UpdateTimeSliderArgs(TimeSliderArgs)
```

<a id="sym-79729"></a>

## UE::MLDeformer::FMLTimeSliderController::ComputeFrameTimeFromMouse

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 305 · function

```
FFrameTime UE::MLDeformer::FMLTimeSliderController::ComputeFrameTimeFromMouse(const FGeometry & Geometry,FVector2D ScreenSpacePosition,FScrubRangeToScreen RangeToScreen,bool CheckSnapping) const
```

AST · строки 305–310

```
307 Объявляет — const FVector2D CursorPos = Geometry.AbsoluteToLocal(ScreenSpacePosition);
308 Объявляет — const double MouseValue = RangeToScreen.LocalXToInput(CursorPos.X);
309 Возвращает MouseValue * GetTickResolution()
```

<a id="sym-79730"></a>

## UE::MLDeformer::FMLTimeSliderController::GetHitTestScrubberPixelRange

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 312 · function

```
FMLTimeSliderController::FScrubPixelRange UE::MLDeformer::FMLTimeSliderController::GetHitTestScrubberPixelRange(FFrameTime ScrubTime,const FScrubRangeToScreen & RangeToScreen) const
```

AST · строки 312–316

```
314 Объявляет — static const float DragToleranceSlateUnits = 2.0f, MouseTolerance = 2.0f;
315 Возвращает GetScrubberPixelRange(ScrubTime, GetTickResolution(), GetDisplayRate(), RangeToScreen, DragToleranceSlateUnits + MouseTolerance)
```

<a id="sym-79731"></a>

## UE::MLDeformer::FMLTimeSliderController::GetScrubberPixelRange

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 318 · function

```
FMLTimeSliderController::FScrubPixelRange UE::MLDeformer::FMLTimeSliderController::GetScrubberPixelRange(FFrameTime ScrubTime,const FScrubRangeToScreen & RangeToScreen) const
```

AST · строки 318–321

```
320 Возвращает GetScrubberPixelRange(ScrubTime, GetTickResolution(), GetDisplayRate(), RangeToScreen)
```

<a id="sym-79732"></a>

## UE::MLDeformer::FMLTimeSliderController::GetScrubberPixelRange

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 323 · function

```
FMLTimeSliderController::FScrubPixelRange UE::MLDeformer::FMLTimeSliderController::GetScrubberPixelRange(FFrameTime ScrubTime,FFrameRate Resolution,FFrameRate PlayRate,const FScrubRangeToScreen & RangeToScreen,float DilationPixels) const
```

AST · строки 323–351

```
325 Объявляет — const FFrameNumber Frame = ScrubTime.FloorToFrame();
326 Объявляет — float StartPixel = RangeToScreen.InputToLocalX(Frame / Resolution);
327 Объявляет — float EndPixel = RangeToScreen.InputToLocalX((Frame + 1) / Resolution);
329 Объявляет — const float RoundedStartPixel = FMath::RoundToInt(StartPixel);
330 Обновляет EndPixel операцией -= с (StartPixel - RoundedStartPixel)
332 Записывает в StartPixel значение RoundedStartPixel
333 Записывает в EndPixel значение FMath::Max(EndPixel, StartPixel + 1)
335 Объявляет — const float MinScrubSize = 14.0f;
336 Объявляет — FScrubPixelRange Range;
337 Записывает в Range.bClamped значение EndPixel - StartPixel < MinScrubSize
338 Записывает в Range.Range значение TRange<float>(StartPixel, EndPixel)
339 Если (Range.bClamped)
341   Записывает в Range.HandleRange значение TRange<float>( (StartPixel + EndPixel - MinScrubSize) * 0.5f, (StartPixel + EndPixel + MinScrubSize) * 0.5f)
345 Иначе
347   Записывает в Range.HandleRange значение Range.Range
350 Возвращает Range
```

<a id="sym-79733"></a>

## UE::MLDeformer::FMLTimeSliderController::DrawTicks

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 375 · function

```
void UE::MLDeformer::FMLTimeSliderController::DrawTicks(FSlateWindowElementList & OutDrawElements,const TRange<double> & ViewRange,const FScrubRangeToScreen & RangeToScreen,FDrawTickArgs & InArgs) const
```

AST · строки 375–467

```
377 Объявляет — TSharedPtr<SMLDeformerTimeline> Timeline = WeakTimeline.Pin();
378 Если (!Timeline.IsValid())
380   Завершает вызов без значения
383 Если (!FMath::IsFinite(ViewRange.GetLowerBoundValue()) || !FMath::IsFinite(ViewRange.GetUpperBoundValue()))
385   Завершает вызов без значения
388 Объявляет — const FFrameRate FrameResolution = GetTickResolution();
389 Объявляет — const FPaintGeometry PaintGeometry = InArgs.AllottedGeometry.ToPaintGeometry();
390 Объявляет — const FSlateFontInfo SmallLayoutFont = FCoreStyle::GetDefaultFontStyle("Regular", 8);
392 Объявляет — double MajorGridStep = 0.0;
393 Объявляет — int32 MinorDivisions = 0;
394 Если (!Timeline->GetGridMetrics(InArgs.AllottedGeometry.Size.X, MajorGridStep, MinorDivisions))
396   Завершает вызов без значения
399 Если (InArgs.bOnlyDrawMajorTicks)
401   Записывает в MinorDivisions значение 0
404 Объявляет — TArray<FVector2D> LinePoints;
405 Вызывает LinePoints.SetNumUninitialized(2)
407 Объявляет — const bool bAntiAliasLines = false;
408 Объявляет — const double FirstMajorLine = FMath::FloorToDouble(ViewRange.GetLowerBoundValue() / MajorGridStep) * MajorGridStep;
409 Объявляет — const double LastMajorLine = FMath::CeilToDouble(ViewRange.GetUpperBoundValue() / MajorGridStep) * MajorGridStep;
411 Объявляет — FString FrameString;
412 Цикл — for (double CurrentMajorLine = FirstMajorLine; CurrentMajorLine < LastMajorLine; CurrentMajorLine += MajorGridStep)
414   Объявляет — const float MajorLinePx = RangeToScreen.InputToLocalX(CurrentMajorLine);
416   Записывает в LinePoints[0] значение FVector2D(MajorLinePx, InArgs.TickOffset)
417   Записывает в LinePoints[1] значение FVector2D(MajorLinePx, InArgs.TickOffset + InArgs.MajorTickHeight)
420   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, InArgs.StartLayer, PaintGeometry, LinePoints, InArgs.DrawEffects, InArgs.TickColor, bAntiAliasLines )
430   Если (!InArgs.bOnlyDrawMajorTicks)
432     Записывает в FrameString значение TimeSliderArgs.NumericTypeInterface->ToString((CurrentMajorLine * FrameResolution).RoundToFrame().Value)
435     Объявляет — const FVector2D TextOffset(MajorLinePx + 5.0f, InArgs.bMirrorLabels ? 3.0f : FMath::Abs(InArgs.AllottedGeometry.Size.Y - (InArgs.MajorTickHeight + 3.0f)));
436     Вызывает FSlateDrawElement::MakeText( OutDrawElements, InArgs.StartLayer + 1, InArgs.AllottedGeometry.ToPaintGeometry(InArgs.AllottedGeometry.Size, FSlateLayoutTransform(TextOffset)), FrameString, SmallLayoutFont, InArgs.DrawEffects, InArgs.TickColor * 0.65f )
447   Цикл — for (int32 Step = 1; Step < MinorDivisions; ++Step)
450     Объявляет — const float MinorTickHeight = ((MinorDivisions % 2 == 0) && (Step % (MinorDivisions / 2)) == 0) ? 6.0f : 2.0f;
451     Объявляет — const float MinorLinePx = RangeToScreen.InputToLocalX(CurrentMajorLine + Step * MajorGridStep / MinorDivisions);
453     Записывает в LinePoints[0] значение FVector2D(MinorLinePx, InArgs.bMirrorLabels ? 0.0f : FMath::Abs(InArgs.AllottedGeometry.Size.Y - MinorTickHeight))
454     Записывает в LinePoints[1] значение FVector2D(MinorLinePx, LinePoints[0].Y + MinorTickHeight)
457     Вызывает FSlateDrawElement::MakeLines( OutDrawElements, InArgs.StartLayer, PaintGeometry, LinePoints, InArgs.DrawEffects, InArgs.TickColor, bAntiAliasLines)
```

<a id="sym-79734"></a>

## UE::MLDeformer::FMLTimeSliderController::OnPaintTimeSlider

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 469 · function

```
int32 UE::MLDeformer::FMLTimeSliderController::OnPaintTimeSlider(bool bMirrorLabels,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 469–569

```
471 Объявляет — const bool bEnabled = bParentEnabled;
472 Объявляет — const ESlateDrawEffect DrawEffects = bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
473 Объявляет — const TRange<double> LocalViewRange = TimeSliderArgs.ViewRange.Get();
474 Объявляет — const TRange<FFrameNumber> LocalPlaybackRange = TimeSliderArgs.PlaybackRange.Get();
475 Объявляет — const float LocalViewRangeMin = LocalViewRange.GetLowerBoundValue();
476 Объявляет — const float LocalViewRangeMax = LocalViewRange.GetUpperBoundValue();
477 Объявляет — const float LocalSequenceLength = LocalViewRangeMax - LocalViewRangeMin;
479 Если (LocalSequenceLength > 0)
481   Объявляет — FScrubRangeToScreen RangeToScreen(LocalViewRange, AllottedGeometry.Size);
484   Объявляет — const float MajorTickHeight = 9.0f;
485   Объявляет — FDrawTickArgs Args;
487   Записывает в Args.AllottedGeometry значение AllottedGeometry
488   Записывает в Args.bMirrorLabels значение bMirrorLabels
489   Записывает в Args.bOnlyDrawMajorTicks значение false
490   Записывает в Args.TickColor значение FLinearColor::White
491   Записывает в Args.CullingRect значение MyCullingRect
492   Записывает в Args.DrawEffects значение DrawEffects
493   Записывает в Args.StartLayer значение LayerId
494   Записывает в Args.TickOffset значение bMirrorLabels ? 0.0f : FMath::Abs(AllottedGeometry.Size.Y - MajorTickHeight)
495   Записывает в Args.MajorTickHeight значение MajorTickHeight
497   Вызывает DrawTicks(OutDrawElements, LocalViewRange, RangeToScreen, Args)
500   Объявляет — FPaintPlaybackRangeArgs PlaybackRangeArgs( bMirrorLabels ? FAppStyle::GetBrush("Sequencer.Timeline.PlayRange_Bottom_L") : FAppStyle::GetBrush("Sequencer.Timeline.PlayRange_Top_L"), bMirrorLabels ? FAppStyle::GetBrush("Sequencer.Timeline.PlayRange_Bottom_R") : FAppStyle::GetBrush("Sequencer.Timeline.PlayRange_Top_R"), 6.0f);
505   Записывает в LayerId значение DrawPlaybackRange(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, RangeToScreen, PlaybackRangeArgs)
507   Записывает в PlaybackRangeArgs.SolidFillOpacity значение 0.05f
508   Записывает в LayerId значение DrawSelectionRange(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, RangeToScreen, PlaybackRangeArgs)
511   Объявляет — const float HandleStart = RangeToScreen.InputToLocalX(TimeSliderArgs.ScrubPosition.Get().AsDecimal() / GetTickResolution().AsDecimal()) - 7.0f;
512   Объявляет — const float HandleEnd = HandleStart + 13.0f;
514   Объявляет — const int32 ArrowLayer = LayerId + 2;
515   Объявляет — FPaintGeometry MyGeometry = AllottedGeometry.ToPaintGeometry(FVector2f(HandleEnd - HandleStart, AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2f(HandleStart, 0)));
516   Объявляет — FLinearColor ScrubColor = InWidgetStyle.GetColorAndOpacityTint();
518   Записывает в ScrubColor.A значение ScrubColor.A * 0.75f
519   Обновляет ScrubColor.B операцией *= с 0.1f
520   Обновляет ScrubColor.G операцией *= с 0.2f
523   Объявляет — const FSlateBrush* Brush = (bMirrorLabels ? ScrubHandleUpBrush : ScrubHandleDownBrush);
525   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ArrowLayer, MyGeometry, Brush, DrawEffects, ScrubColor)
535   Объявляет — FString FrameString = TimeSliderArgs.NumericTypeInterface->ToString(TimeSliderArgs.ScrubPosition.Get().GetFrame().Value);
537   Если (GetDefault<UPersonaOptions>()->bTimelineDisplayPercentage)
539     Объявляет — const double Percentage = FMath::Clamp(TimeSliderArgs.ScrubPosition.Get().AsDecimal() / FFrameTime(LocalPlaybackRange.Size<FFrameNumber>()).AsDecimal(), 0.0, 1.0);
540     Объявляет — FNumberFormattingOptions Options;
541     Записывает в Options.MaximumFractionalDigits значение 2
542     Обновляет FrameString операцией += с TEXT(" (") + FText::AsPercent(Percentage, &Options).ToString() + TEXT(")")
545   Объявляет — const FSlateFontInfo SmallLayoutFont = FCoreStyle::GetDefaultFontStyle("Regular", 10);
546   Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
547   Объявляет — const FVector2D TextSize = FontMeasureService->Measure(FrameString, SmallLayoutFont);
550   Объявляет — static const float TextOffsetPx = 2.0f;
551   Объявляет — const bool bDrawLeft = (AllottedGeometry.Size.X - HandleEnd) < (TextSize.X + 14.0f) - TextOffsetPx;
552   Объявляет — const float TextPosition = bDrawLeft ? HandleStart - TextSize.X - TextOffsetPx : HandleEnd + TextOffsetPx;
553   Объявляет — const FVector2D TextOffset(TextPosition, Args.bMirrorLabels ? TextSize.Y - 6.f : Args.AllottedGeometry.Size.Y - (Args.MajorTickHeight + TextSize.Y));
555   Вызывает FSlateDrawElement::MakeText( OutDrawElements, Args.StartLayer + 1, Args.AllottedGeometry.ToPaintGeometry(TextSize, FSlateLayoutTransform(TextOffset)), FrameString, SmallLayoutFont, Args.DrawEffects, Args.TickColor)
565   Возвращает ArrowLayer
568 Возвращает LayerId
```

<a id="sym-79735"></a>

## UE::MLDeformer::FMLTimeSliderController::DrawSelectionRange

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 571 · function

```
int32 UE::MLDeformer::FMLTimeSliderController::DrawSelectionRange(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FScrubRangeToScreen & RangeToScreen,const FPaintPlaybackRangeArgs & Args) const
```

AST · строки 571–610

```
573 Объявляет — TRange<double> SelectionRange = TimeSliderArgs.SelectionRange.Get() / GetTickResolution();
575 Если (!SelectionRange.IsEmpty() && SelectionRange.HasLowerBound() && SelectionRange.HasUpperBound())
577   Объявляет — const float SelectionRangeL = RangeToScreen.InputToLocalX(SelectionRange.GetLowerBoundValue()) - 1;
578   Объявляет — const float SelectionRangeR = RangeToScreen.InputToLocalX(SelectionRange.GetUpperBoundValue()) + 1;
579   Объявляет — const auto DrawColor = FAppStyle::GetSlateColor("SelectionColor").GetColor(FWidgetStyle());
581   Если (Args.SolidFillOpacity > 0.f)
583     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(FVector2f(SelectionRangeR - SelectionRangeL, AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2f(SelectionRangeL, 0.f))), FAppStyle::GetBrush("WhiteBrush"), ESlateDrawEffect::None, DrawColor.CopyWithNewOpacity(Args.SolidFillOpacity))
592   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(FVector2f(Args.BrushWidth, AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2f(SelectionRangeL, 0.f))), Args.StartBrush, ESlateDrawEffect::None, DrawColor)
600   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(FVector2f(Args.BrushWidth, AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2f(SelectionRangeR - Args.BrushWidth, 0.f))), Args.EndBrush, ESlateDrawEffect::None, DrawColor)
609 Возвращает LayerId + 1
```

<a id="sym-79736"></a>

## UE::MLDeformer::FMLTimeSliderController::DrawPlaybackRange

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 612 · function

```
int32 UE::MLDeformer::FMLTimeSliderController::DrawPlaybackRange(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FScrubRangeToScreen & RangeToScreen,const FPaintPlaybackRangeArgs & Args) const
```

AST · строки 612–663

```
614 Если (!TimeSliderArgs.PlaybackRange.IsSet())
616   Возвращает LayerId
619 Объявляет — const TRange<FFrameNumber> PlaybackRange = TimeSliderArgs.PlaybackRange.Get();
620 Объявляет — const FFrameRate TickResolution = GetTickResolution();
621 Объявляет — const float PlaybackRangeL = RangeToScreen.InputToLocalX(PlaybackRange.GetLowerBoundValue() / TickResolution);
622 Объявляет — const float PlaybackRangeR = RangeToScreen.InputToLocalX(PlaybackRange.GetUpperBoundValue() / TickResolution) - 1;
624 Объявляет — const uint8 OpacityBlend = TimeSliderArgs.SubSequenceRange.Get().IsSet() ? 128 : 255;
625 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(FVector2f(Args.BrushWidth, AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2f(PlaybackRangeL, 0.0f))), Args.StartBrush, ESlateDrawEffect::None, FColor(32, 128, 32, OpacityBlend) // 120, 75, 50 (HSV) )
634 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(FVector2f(Args.BrushWidth, AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2f(PlaybackRangeR - Args.BrushWidth, 0.0f))), Args.EndBrush, ESlateDrawEffect::None, FColor(128, 32, 32, OpacityBlend) // 0, 75, 50 (HSV) )
644 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(FVector2f(PlaybackRangeL, AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2f(0.f, 0.f))), FAppStyle::GetBrush("WhiteBrush"), ESlateDrawEffect::None, FLinearColor::Black.CopyWithNewOpacity(0.3f * OpacityBlend / 255.0f) )
653 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(FVector2f(AllottedGeometry.Size.X - PlaybackRangeR, AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2f(PlaybackRangeR, 0.0f))), FAppStyle::GetBrush("WhiteBrush"), ESlateDrawEffect::None, FLinearColor::Black.CopyWithNewOpacity(0.3f * OpacityBlend / 255.0f) )
662 Возвращает LayerId + 1
```

<a id="sym-79737"></a>

## UE::MLDeformer::FMLTimeSliderController::OnMouseButtonDown

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 665 · function

```
FReply UE::MLDeformer::FMLTimeSliderController::OnMouseButtonDown(SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 665–671

```
667 Записывает в DistanceDragged значение 0
668 Записывает в MouseDownPosition[0] значение MouseDownPosition[1] = MouseEvent.GetScreenSpacePosition()
669 Записывает в MouseDownGeometry значение MyGeometry
670 Возвращает FReply::Unhandled()
```

<a id="sym-79738"></a>

## UE::MLDeformer::FMLTimeSliderController::OnMouseButtonUp

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 673 · function

```
FReply UE::MLDeformer::FMLTimeSliderController::OnMouseButtonUp(SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 673–724

```
675 Объявляет — const bool bHandleLeftMouseButton = (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton) && WidgetOwner.HasMouseCapture();
676 Объявляет — const bool bHandleRightMouseButton = (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton) && WidgetOwner.HasMouseCapture() && TimeSliderArgs.AllowZoom;
678 Объявляет — const FScrubRangeToScreen RangeToScreen = FScrubRangeToScreen(TimeSliderArgs.ViewRange.Get(), MyGeometry.Size);
679 Объявляет — const FFrameTime MouseTime = ComputeFrameTimeFromMouse(MyGeometry, MouseEvent.GetScreenSpacePosition(), RangeToScreen);
681 Если (bHandleRightMouseButton)
683   Если (!bPanning && DistanceDragged == 0.0f)
685     Возвращает WeakTimeline.Pin()->OnMouseButtonUp(MyGeometry, MouseEvent).ReleaseMouseCapture()
688   Записывает в bPanning значение false
689   Записывает в DistanceDragged значение 0.0f
691   Возвращает FReply::Handled().ReleaseMouseCapture()
693 Иначе
693   Если (bHandleLeftMouseButton)
695     Если (MouseDragType == DRAG_PLAYBACK_START)
697       Вызывает TimeSliderArgs.OnPlaybackRangeEndDrag.ExecuteIfBound()
699     Иначе
699       Если (MouseDragType == DRAG_PLAYBACK_END)
701         Вызывает TimeSliderArgs.OnPlaybackRangeEndDrag.ExecuteIfBound()
703       Иначе
703         Если (MouseDragType == DRAG_SELECTION_START)
705           Вызывает TimeSliderArgs.OnSelectionRangeEndDrag.ExecuteIfBound()
707         Иначе
707           Если (MouseDragType == DRAG_SELECTION_END)
709             Вызывает TimeSliderArgs.OnSelectionRangeEndDrag.ExecuteIfBound()
711           Иначе
713             Вызывает TimeSliderArgs.OnEndScrubberMovement.ExecuteIfBound()
715             Вызывает CommitScrubPosition(MouseTime, /*bIsScrubbing=*/false)
718     Записывает в MouseDragType значение DRAG_NONE
719     Записывает в DistanceDragged значение 0.0f
720     Возвращает FReply::Handled().ReleaseMouseCapture()
723 Возвращает FReply::Unhandled()
```

<a id="sym-79739"></a>

## UE::MLDeformer::FMLTimeSliderController::OnMouseMove

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 726 · function

```
FReply UE::MLDeformer::FMLTimeSliderController::OnMouseMove(SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 726–846

```
728 Объявляет — const bool bHandleLeftMouseButton = MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton);
729 Объявляет — const bool bHandleRightMouseButton = MouseEvent.IsMouseButtonDown(EKeys::RightMouseButton) && TimeSliderArgs.AllowZoom;
731 Если (bHandleRightMouseButton)
733   Если (!bPanning)
735     Обновляет DistanceDragged операцией += с FMath::Abs(MouseEvent.GetCursorDelta().X)
736     Если (DistanceDragged > FSlateApplication::Get().GetDragTriggerDistance())
738       Записывает в bPanning значение true
741   Иначе
743     Объявляет — const TRange<double> LocalViewRange = TimeSliderArgs.ViewRange.Get();
744     Объявляет — const double LocalViewRangeMin = LocalViewRange.GetLowerBoundValue();
745     Объявляет — const double LocalViewRangeMax = LocalViewRange.GetUpperBoundValue();
747     Объявляет — const FScrubRangeToScreen ScaleInfo(LocalViewRange, MyGeometry.Size);
748     Объявляет — const FVector2D ScreenDelta = MouseEvent.GetCursorDelta();
749     Объявляет — const double InputDeltaX = ScreenDelta.X / ScaleInfo.PixelsPerInput;
750     Объявляет — double NewViewOutputMin = LocalViewRangeMin - InputDeltaX;
751     Объявляет — double NewViewOutputMax = LocalViewRangeMax - InputDeltaX;
753     Вызывает ClampViewRange(NewViewOutputMin, NewViewOutputMax)
754     Вызывает SetViewRange(NewViewOutputMin, NewViewOutputMax, EViewRangeInterpolation::Immediate)
757 Иначе
757   Если (bHandleLeftMouseButton)
759     Объявляет — const TRange<double> LocalViewRange = TimeSliderArgs.ViewRange.Get();
760     Объявляет — const FScrubRangeToScreen RangeToScreen(LocalViewRange, MyGeometry.Size);
761     Обновляет DistanceDragged операцией += с FMath::Abs(MouseEvent.GetCursorDelta().X)
763     Если (MouseDragType == DRAG_NONE)
765       Если (DistanceDragged > FSlateApplication::Get().GetDragTriggerDistance())
767         Объявляет — const FFrameTime MouseDownFree = ComputeFrameTimeFromMouse(MyGeometry, MouseDownPosition[0], RangeToScreen, false);
769         Объявляет — const FFrameRate FrameResolution = GetTickResolution();
770         Объявляет — const bool bLockedPlayRange = TimeSliderArgs.IsPlaybackRangeLocked.Get();
771         Объявляет — const float MouseDownPixel = RangeToScreen.InputToLocalX(MouseDownFree / FrameResolution);
772         Объявляет — const bool bHitScrubber = GetHitTestScrubberPixelRange(TimeSliderArgs.ScrubPosition.Get(), RangeToScreen).HandleRange.Contains(MouseDownPixel);
774         Объявляет — TRange<double> SelectionRange = TimeSliderArgs.SelectionRange.Get() / FrameResolution;
775         Объявляет — TRange<double> PlaybackRange = TimeSliderArgs.PlaybackRange.Get() / FrameResolution;
778         Если (!SelectionRange.IsEmpty() && !bHitScrubber && HitTestRangeEnd(RangeToScreen, SelectionRange, MouseDownPixel))
781           Записывает в MouseDragType значение DRAG_SELECTION_END
782           Вызывает TimeSliderArgs.OnSelectionRangeBeginDrag.ExecuteIfBound()
784         Иначе
784           Если (!SelectionRange.IsEmpty() && !bHitScrubber && HitTestRangeStart(RangeToScreen, SelectionRange, MouseDownPixel))
787             Записывает в MouseDragType значение DRAG_SELECTION_START
788             Вызывает TimeSliderArgs.OnSelectionRangeBeginDrag.ExecuteIfBound()
790           Иначе
790             Если (!bLockedPlayRange && !bHitScrubber && HitTestRangeEnd(RangeToScreen, PlaybackRange, MouseDownPixel))
793               Записывает в MouseDragType значение DRAG_PLAYBACK_END
794               Вызывает TimeSliderArgs.OnPlaybackRangeBeginDrag.ExecuteIfBound()
796             Иначе
796               Если (!bLockedPlayRange && !bHitScrubber && HitTestRangeStart(RangeToScreen, PlaybackRange, MouseDownPixel))
799                 Записывает в MouseDragType значение DRAG_PLAYBACK_START
800                 Вызывает TimeSliderArgs.OnPlaybackRangeBeginDrag.ExecuteIfBound()
802               Иначе
804                 Записывает в MouseDragType значение DRAG_SCRUBBING_TIME
805                 Вызывает TimeSliderArgs.OnBeginScrubberMovement.ExecuteIfBound()
809     Иначе
811       Объявляет — const FFrameTime MouseTime = ComputeFrameTimeFromMouse(MyGeometry, MouseEvent.GetScreenSpacePosition(), RangeToScreen);
814       Если (MouseDragType == DRAG_PLAYBACK_START)
816         Вызывает SetPlaybackRangeStart(MouseTime.FrameNumber)
819       Иначе
819         Если (MouseDragType == DRAG_PLAYBACK_END)
821           Вызывает SetPlaybackRangeEnd(MouseTime.FrameNumber - 1)
823         Иначе
823           Если (MouseDragType == DRAG_SELECTION_START)
825             Вызывает SetSelectionRangeStart(MouseTime.FrameNumber)
828           Иначе
828             Если (MouseDragType == DRAG_SELECTION_END)
830               Вызывает SetSelectionRangeEnd(MouseTime.FrameNumber)
832             Иначе
832               Если (MouseDragType == DRAG_SCRUBBING_TIME)
835                 Вызывает CommitScrubPosition(MouseTime, /*bIsScrubbing=*/true)
840 Если (DistanceDragged != 0.f && (bHandleLeftMouseButton || bHandleRightMouseButton))
842   Возвращает FReply::Handled().CaptureMouse(WidgetOwner.AsShared())
845 Возвращает FReply::Handled()
```

<a id="sym-79740"></a>

## UE::MLDeformer::FMLTimeSliderController::CommitScrubPosition

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 848 · function

```
void UE::MLDeformer::FMLTimeSliderController::CommitScrubPosition(FFrameTime NewValue,bool bIsScrubbing)
```

AST · строки 848–858

```
851 Если (!TimeSliderArgs.ScrubPosition.IsBound())
853   Вызывает TimeSliderArgs.ScrubPosition.Set(NewValue)
857 Вызывает TimeSliderArgs.OnScrubPositionChanged.ExecuteIfBound(NewValue, bIsScrubbing, /*bEvaluate*/ true)
```

<a id="sym-79741"></a>

## UE::MLDeformer::FMLTimeSliderController::OnMouseWheel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 860 · function

```
FReply UE::MLDeformer::FMLTimeSliderController::OnMouseWheel(SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 860–878

```
862 Если (TimeSliderArgs.AllowZoom && MouseEvent.IsControlDown())
864   Объявляет — const float MouseFractionX = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition()).X / MyGeometry.GetLocalSize().X;
865   Объявляет — const float ZoomDelta = -0.2f * MouseEvent.GetWheelDelta();
866   Если (ZoomByDelta(ZoomDelta, MouseFractionX))
868     Возвращает FReply::Handled()
871 Иначе
871   Если (MouseEvent.IsShiftDown())
873     Вызывает PanByDelta(-MouseEvent.GetWheelDelta())
874     Возвращает FReply::Handled()
877 Возвращает FReply::Unhandled()
```

<a id="sym-79742"></a>

## UE::MLDeformer::FMLTimeSliderController::OnCursorQuery

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 880 · function

```
FCursorReply UE::MLDeformer::FMLTimeSliderController::OnCursorQuery(const SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 880–910

```
882 Объявляет — const FScrubRangeToScreen RangeToScreen(TimeSliderArgs.ViewRange.Get(), MyGeometry.Size);
883 Объявляет — const FFrameRate FrameResolution = GetTickResolution();
884 Объявляет — const TRange<double> SelectionRange = TimeSliderArgs.SelectionRange.Get() / FrameResolution;
885 Объявляет — const TRange<double> PlaybackRange = TimeSliderArgs.PlaybackRange.Get() / FrameResolution;
886 Объявляет — const float HitTestPixel = MyGeometry.AbsoluteToLocal(CursorEvent.GetScreenSpacePosition()).X;
887 Объявляет — const bool bLockedPlayRange = TimeSliderArgs.IsPlaybackRangeLocked.Get();
888 Объявляет — const bool bHitScrubber = GetHitTestScrubberPixelRange(TimeSliderArgs.ScrubPosition.Get(), RangeToScreen).HandleRange.Contains(HitTestPixel);
890 Если (MouseDragType == DRAG_SCRUBBING_TIME)
892   Возвращает FCursorReply::Unhandled()
896 Если ((MouseDragType == DRAG_PLAYBACK_END) || (MouseDragType == DRAG_PLAYBACK_START) || (MouseDragType == DRAG_SELECTION_START) || (MouseDragType == DRAG_SELECTION_END) || (MouseDragType == DRAG_TIME) || (!bLockedPlayRange && !bHitScrubber && HitTestRangeStart(RangeToScreen, PlaybackRange, HitTestPixel)) || (!bLockedPlayRange && !bHitScrubber && HitTestRangeEnd(RangeToScreen, PlaybackRange, HitTestPixel)) || (!SelectionRange.IsEmpty() && !bHitScrubber && HitTestRangeStart(RangeToScreen, SelectionRange, HitTestPixel)) || (!SelectionRange.IsEmpty() && !bHitScrubber && HitTestRangeEnd(RangeToScreen, SelectionRange, HitTestPixel)))
906   Возвращает FCursorReply::Cursor(EMouseCursor::ResizeLeftRight)
909 Возвращает FCursorReply::Unhandled()
```

<a id="sym-79743"></a>

## UE::MLDeformer::FMLTimeSliderController::OnPaintViewArea

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 912 · function

```
int32 UE::MLDeformer::FMLTimeSliderController::OnPaintViewArea(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,bool bEnabled,const FPaintViewAreaArgs & Args) const
```

AST · строки 912–974

```
914 Объявляет — const ESlateDrawEffect DrawEffects = bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
916 Объявляет — TRange<double> LocalViewRange = TimeSliderArgs.ViewRange.Get();
917 Объявляет — FScrubRangeToScreen RangeToScreen(LocalViewRange, AllottedGeometry.Size);
919 Если (Args.PlaybackRangeArgs.IsSet())
921   Объявляет — FPaintPlaybackRangeArgs PaintArgs = Args.PlaybackRangeArgs.GetValue();
922   Записывает в LayerId значение DrawPlaybackRange(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, RangeToScreen, PaintArgs)
923   Записывает в PaintArgs.SolidFillOpacity значение 0.2f
924   Записывает в LayerId значение DrawSelectionRange(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, RangeToScreen, PaintArgs)
927 Если (Args.bDisplayTickLines)
929   Объявляет — static FLinearColor TickColor(0.1f, 0.1f, 0.1f, 0.3f);
932   Объявляет — FDrawTickArgs DrawTickArgs;
934   Записывает в DrawTickArgs.AllottedGeometry значение AllottedGeometry
935   Записывает в DrawTickArgs.bMirrorLabels значение false
936   Записывает в DrawTickArgs.bOnlyDrawMajorTicks значение true
937   Записывает в DrawTickArgs.TickColor значение TickColor
938   Записывает в DrawTickArgs.CullingRect значение MyCullingRect
939   Записывает в DrawTickArgs.DrawEffects значение DrawEffects
941   Записывает в DrawTickArgs.StartLayer значение LayerId - 1
943   Записывает в DrawTickArgs.TickOffset значение 0.0f
944   Записывает в DrawTickArgs.MajorTickHeight значение AllottedGeometry.Size.Y
947   Вызывает DrawTicks(OutDrawElements, LocalViewRange, RangeToScreen, DrawTickArgs)
950 Если (Args.bDisplayScrubPosition)
953   Объявляет — const float LinePos = RangeToScreen.InputToLocalX(TimeSliderArgs.ScrubPosition.Get().AsDecimal() / GetTickResolution().AsDecimal());
955   Объявляет — TArray<FVector2D> LinePoints;
957   Вызывает LinePoints.AddUninitialized(2)
958   Записывает в LinePoints[0] значение FVector2D(0.0f, 0.0f)
959   Записывает в LinePoints[1] значение FVector2D(0.0f, FMath::FloorToFloat(AllottedGeometry.Size.Y))
962   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(FVector2f(1.0f, 1.0f), FSlateLayoutTransform(FVector2f(LinePos, 0.0f))), LinePoints, DrawEffects, FLinearColor(1.0f, 1.0f, 1.0f, 0.5f), false )
973 Возвращает LayerId
```

<a id="sym-79744"></a>

## UE::MLDeformer::FMLTimeSliderController::GetFrameTimeFromMouse

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 976 · function

```
FFrameTime UE::MLDeformer::FMLTimeSliderController::GetFrameTimeFromMouse(const FGeometry & Geometry,FVector2D ScreenSpacePosition) const
```

AST · строки 976–980

```
978 Объявляет — const FScrubRangeToScreen ScrubRangeToScreen(TimeSliderArgs.ViewRange.Get(), Geometry.Size);
979 Возвращает ComputeFrameTimeFromMouse(Geometry, ScreenSpacePosition, ScrubRangeToScreen)
```

<a id="sym-79745"></a>

## UE::MLDeformer::FMLTimeSliderController::ClampViewRange

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 982 · function

```
void UE::MLDeformer::FMLTimeSliderController::ClampViewRange(double & NewRangeMin,double & NewRangeMax)
```

AST · строки 982–1003

```
984 Объявляет — bool bNeedsClampSet = false;
985 Объявляет — double NewClampRangeMin = TimeSliderArgs.ClampRange.Get().GetLowerBoundValue();
986 Если (NewRangeMin < TimeSliderArgs.ClampRange.Get().GetLowerBoundValue())
988   Записывает в NewClampRangeMin значение NewRangeMin
989   Записывает в bNeedsClampSet значение true
992 Объявляет — double NewClampRangeMax = TimeSliderArgs.ClampRange.Get().GetUpperBoundValue();
993 Если (NewRangeMax > TimeSliderArgs.ClampRange.Get().GetUpperBoundValue())
995   Записывает в NewClampRangeMax значение NewRangeMax
996   Записывает в bNeedsClampSet значение true
999 Если (bNeedsClampSet)
1001   Вызывает SetClampRange(NewClampRangeMin, NewClampRangeMax)
```

<a id="sym-79746"></a>

## UE::MLDeformer::FMLTimeSliderController::SetViewRange

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1005 · function

```
void UE::MLDeformer::FMLTimeSliderController::SetViewRange(double NewRangeMin,double NewRangeMax,EViewRangeInterpolation Interpolation)
```

AST · строки 1005–1032

```
1008 Объявляет — double MinVisibleTimeRange = FFrameNumber(1) / GetTickResolution();
1009 Объявляет — TRange<double> ExistingViewRange = TimeSliderArgs.ViewRange.Get();
1011 Если (NewRangeMax == ExistingViewRange.GetUpperBoundValue())
1013   Если (NewRangeMin > NewRangeMax - MinVisibleTimeRange)
1015     Записывает в NewRangeMin значение NewRangeMax - MinVisibleTimeRange
1018 Иначе
1018   Если (NewRangeMax < NewRangeMin + MinVisibleTimeRange)
1020     Записывает в NewRangeMax значение NewRangeMin + MinVisibleTimeRange
1024 Объявляет — const TRange<double> NewRange = TRange<double>(NewRangeMin, NewRangeMax);
1025 Вызывает TimeSliderArgs.OnViewRangeChanged.ExecuteIfBound(NewRange, Interpolation)
1027 Если (!TimeSliderArgs.ViewRange.IsBound())
1030   Вызывает TimeSliderArgs.ViewRange.Set(NewRange)
```

<a id="sym-79747"></a>

## UE::MLDeformer::FMLTimeSliderController::SetClampRange

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1034 · function

```
void UE::MLDeformer::FMLTimeSliderController::SetClampRange(double NewRangeMin,double NewRangeMax)
```

AST · строки 1034–1045

```
1036 Объявляет — const TRange<double> NewRange(NewRangeMin, NewRangeMax);
1038 Вызывает TimeSliderArgs.OnClampRangeChanged.ExecuteIfBound(NewRange)
1040 Если (!TimeSliderArgs.ClampRange.IsBound())
1043   Вызывает TimeSliderArgs.ClampRange.Set(NewRange)
```

<a id="sym-79748"></a>

## UE::MLDeformer::FMLTimeSliderController::SetPlayRange

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1047 · function

```
void UE::MLDeformer::FMLTimeSliderController::SetPlayRange(FFrameNumber RangeStart,int32 RangeDuration)
```

AST · строки 1047–1057

```
1049 Вызывает check(RangeDuration >= 0)
1050 Объявляет — const TRange<FFrameNumber> NewRange(RangeStart, RangeStart + RangeDuration);
1051 Вызывает TimeSliderArgs.OnPlaybackRangeChanged.ExecuteIfBound(NewRange)
1052 Если (!TimeSliderArgs.PlaybackRange.IsBound())
1055   Вызывает TimeSliderArgs.PlaybackRange.Set(NewRange)
```

<a id="sym-79749"></a>

## UE::MLDeformer::FMLTimeSliderController::ZoomByDelta

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1059 · function

```
bool UE::MLDeformer::FMLTimeSliderController::ZoomByDelta(float InDelta,float MousePositionFraction)
```

AST · строки 1059–1077

```
1061 Объявляет — const TRange<double> LocalViewRange = TimeSliderArgs.ViewRange.Get().GetAnimationTarget();
1062 Объявляет — const double LocalViewRangeMax = LocalViewRange.GetUpperBoundValue();
1063 Объявляет — const double LocalViewRangeMin = LocalViewRange.GetLowerBoundValue();
1064 Объявляет — const double OutputViewSize = LocalViewRangeMax - LocalViewRangeMin;
1065 Объявляет — const double OutputChange = OutputViewSize * InDelta;
1067 Объявляет — double NewViewOutputMin = LocalViewRangeMin - (OutputChange * MousePositionFraction);
1068 Объявляет — double NewViewOutputMax = LocalViewRangeMax + (OutputChange * (1.0f - MousePositionFraction));
1069 Если (NewViewOutputMin < NewViewOutputMax)
1071   Вызывает ClampViewRange(NewViewOutputMin, NewViewOutputMax)
1072   Вызывает SetViewRange(NewViewOutputMin, NewViewOutputMax, EViewRangeInterpolation::Animated)
1073   Возвращает true
1076 Возвращает false
```

<a id="sym-79750"></a>

## UE::MLDeformer::FMLTimeSliderController::PanByDelta

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1079 · function

```
void UE::MLDeformer::FMLTimeSliderController::PanByDelta(float InDelta)
```

AST · строки 1079–1095

```
1082 Объявляет — const float ScrollPanFraction = 0.1f;
1083 Объявляет — const TRange<double> LocalViewRange = TimeSliderArgs.ViewRange.Get().GetAnimationTarget();
1084 Объявляет — const double CurrentMin = LocalViewRange.GetLowerBoundValue();
1085 Объявляет — const double CurrentMax = LocalViewRange.GetUpperBoundValue();
1088 Обновляет InDelta операцией *= с ScrollPanFraction * (CurrentMax - CurrentMin)
1090 Объявляет — double NewViewOutputMin = CurrentMin + InDelta;
1091 Объявляет — double NewViewOutputMax = CurrentMax + InDelta;
1093 Вызывает ClampViewRange(NewViewOutputMin, NewViewOutputMax)
1094 Вызывает SetViewRange(NewViewOutputMin, NewViewOutputMax, EViewRangeInterpolation::Animated)
```

<a id="sym-79751"></a>

## UE::MLDeformer::FMLTimeSliderController::HitTestRangeStart

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1097 · function

```
bool UE::MLDeformer::FMLTimeSliderController::HitTestRangeStart(const FScrubRangeToScreen & RangeToScreen,const TRange<double> & Range,float HitPixel) const
```

AST · строки 1097–1112

```
1099 Если (Range.HasLowerBound())
1101   Объявляет — static const float BrushSizeInStateUnits = 6.0f;
1102   Объявляет — static const float DragToleranceSlateUnits = 2.0f;
1103   Объявляет — static const float MouseTolerance = 2.0f;
1104   Объявляет — const float RangeStartPixel = RangeToScreen.InputToLocalX(Range.GetLowerBoundValue());
1107   Возвращает (HitPixel >= RangeStartPixel - MouseTolerance - DragToleranceSlateUnits) && (HitPixel <= RangeStartPixel + MouseTolerance + BrushSizeInStateUnits + DragToleranceSlateUnits)
1111 Возвращает false
```

<a id="sym-79752"></a>

## UE::MLDeformer::FMLTimeSliderController::HitTestRangeEnd

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1114 · function

```
bool UE::MLDeformer::FMLTimeSliderController::HitTestRangeEnd(const FScrubRangeToScreen & RangeToScreen,const TRange<double> & Range,float HitPixel) const
```

AST · строки 1114–1129

```
1116 Если (Range.HasUpperBound())
1118   Объявляет — static const float BrushSizeInStateUnits = 6.0f;
1119   Объявляет — static const float DragToleranceSlateUnits = 2.0f;
1120   Объявляет — static const float MouseTolerance = 2.0f;
1121   Объявляет — const float RangeEndPixel = RangeToScreen.InputToLocalX(Range.GetUpperBoundValue());
1124   Возвращает (HitPixel >= RangeEndPixel - MouseTolerance - BrushSizeInStateUnits - DragToleranceSlateUnits) && (HitPixel <= RangeEndPixel + MouseTolerance + DragToleranceSlateUnits)
1128 Возвращает false
```

<a id="sym-79753"></a>

## UE::MLDeformer::FMLTimeSliderController::SetPlaybackRangeStart

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1131 · function

```
void UE::MLDeformer::FMLTimeSliderController::SetPlaybackRangeStart(FFrameNumber NewStart)
```

AST · строки 1131–1138

```
1133 Объявляет — const TRange<FFrameNumber> PlaybackRange = TimeSliderArgs.PlaybackRange.Get();
1134 Если (NewStart <= UE::MovieScene::DiscreteExclusiveUpper(PlaybackRange))
1136   Вызывает TimeSliderArgs.OnPlaybackRangeChanged.ExecuteIfBound(TRange<FFrameNumber>(NewStart, PlaybackRange.GetUpperBound()))
```

<a id="sym-79754"></a>

## UE::MLDeformer::FMLTimeSliderController::SetPlaybackRangeEnd

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1140 · function

```
void UE::MLDeformer::FMLTimeSliderController::SetPlaybackRangeEnd(FFrameNumber NewEnd)
```

AST · строки 1140–1147

```
1142 Объявляет — const TRange<FFrameNumber> PlaybackRange = TimeSliderArgs.PlaybackRange.Get();
1143 Если (NewEnd >= UE::MovieScene::DiscreteInclusiveLower(PlaybackRange))
1145   Вызывает TimeSliderArgs.OnPlaybackRangeChanged.ExecuteIfBound(TRange<FFrameNumber>(PlaybackRange.GetLowerBound(), NewEnd))
```

<a id="sym-79755"></a>

## UE::MLDeformer::FMLTimeSliderController::SetSelectionRangeStart

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1149 · function

```
void UE::MLDeformer::FMLTimeSliderController::SetSelectionRangeStart(FFrameNumber NewStart)
```

AST · строки 1149–1160

```
1151 Объявляет — const TRange<FFrameNumber> SelectionRange = TimeSliderArgs.SelectionRange.Get();
1152 Если (SelectionRange.IsEmpty())
1154   Вызывает TimeSliderArgs.OnSelectionRangeChanged.ExecuteIfBound(TRange<FFrameNumber>(NewStart, NewStart + 1))
1156 Иначе
1156   Если (NewStart <= UE::MovieScene::DiscreteExclusiveUpper(SelectionRange))
1158     Вызывает TimeSliderArgs.OnSelectionRangeChanged.ExecuteIfBound(TRange<FFrameNumber>(NewStart, SelectionRange.GetUpperBound()))
```

<a id="sym-79756"></a>

## UE::MLDeformer::FMLTimeSliderController::SetSelectionRangeEnd

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1162 · function

```
void UE::MLDeformer::FMLTimeSliderController::SetSelectionRangeEnd(FFrameNumber NewEnd)
```

AST · строки 1162–1173

```
1164 Объявляет — const TRange<FFrameNumber> SelectionRange = TimeSliderArgs.SelectionRange.Get();
1165 Если (SelectionRange.IsEmpty())
1167   Вызывает TimeSliderArgs.OnSelectionRangeChanged.ExecuteIfBound(TRange<FFrameNumber>(NewEnd - 1, NewEnd))
1169 Иначе
1169   Если (NewEnd >= UE::MovieScene::DiscreteInclusiveLower(SelectionRange))
1171     Вызывает TimeSliderArgs.OnSelectionRangeChanged.ExecuteIfBound(TRange<FFrameNumber>(SelectionRange.GetLowerBound(), NewEnd))
```

<a id="sym-79757"></a>

## UE::MLDeformer::SAnimTimelineTransportControls::SLATE_BEGIN_ARGS

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1178 · function

```
UE::MLDeformer::SAnimTimelineTransportControls::SLATE_BEGIN_ARGS(SAnimTimelineTransportControls)
```

AST · строки 1178–1178

```
1178 Пустое тело функции.
```

<a id="sym-79758"></a>

## UE::MLDeformer::SAnimTimelineTransportControls::SLATE_END_ARGS

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1179 · prototype

```
UE::MLDeformer::SAnimTimelineTransportControls::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-79759"></a>

## UE::MLDeformer::SAnimTimelineTransportControls::SetModel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1182 · function

```
void UE::MLDeformer::SAnimTimelineTransportControls::SetModel(TWeakPtr<FMLDeformerEditorModel> InModel)
```

Выполняет присваивание Model из InModel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1182–1185

```
1184 Записывает в Model значение InModel
```

<a id="sym-79760"></a>

## UE::MLDeformer::SAnimTimelineTransportControls::OnClick_Forward_Step

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1188 · prototype

```
FReply UE::MLDeformer::SAnimTimelineTransportControls::OnClick_Forward_Step()
```

[Разбор связанной реализации](symbols-0080.md#sym-79770)

<a id="sym-79761"></a>

## UE::MLDeformer::SAnimTimelineTransportControls::OnClick_Forward_End

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1189 · prototype

```
FReply UE::MLDeformer::SAnimTimelineTransportControls::OnClick_Forward_End()
```

[Разбор связанной реализации](symbols-0080.md#sym-79771)

<a id="sym-79762"></a>

## UE::MLDeformer::SAnimTimelineTransportControls::OnClick_Backward_Step

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1190 · prototype

```
FReply UE::MLDeformer::SAnimTimelineTransportControls::OnClick_Backward_Step()
```

[Разбор связанной реализации](symbols-0080.md#sym-79772)

<a id="sym-79763"></a>

## UE::MLDeformer::SAnimTimelineTransportControls::OnClick_Backward_End

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1191 · prototype

```
FReply UE::MLDeformer::SAnimTimelineTransportControls::OnClick_Backward_End()
```

[Разбор связанной реализации](symbols-0080.md#sym-79773)

<a id="sym-79764"></a>

## UE::MLDeformer::SAnimTimelineTransportControls::OnClick_Forward

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1192 · prototype

```
FReply UE::MLDeformer::SAnimTimelineTransportControls::OnClick_Forward()
```

[Разбор связанной реализации](symbols-0080.md#sym-79774)

<a id="sym-79765"></a>

## UE::MLDeformer::SAnimTimelineTransportControls::OnClick_ToggleLoop

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1193 · prototype

```
FReply UE::MLDeformer::SAnimTimelineTransportControls::OnClick_ToggleLoop()
```

Реализация для этой записи пока не установлена.

<a id="sym-79766"></a>

## UE::MLDeformer::SAnimTimelineTransportControls::IsLoopStatusOn

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1195 · prototype

```
bool UE::MLDeformer::SAnimTimelineTransportControls::IsLoopStatusOn() const
```

Реализация для этой записи пока не установлена.

<a id="sym-79767"></a>

## UE::MLDeformer::SAnimTimelineTransportControls::GetPlaybackMode

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1196 · prototype

```
EPlaybackMode::Type UE::MLDeformer::SAnimTimelineTransportControls::GetPlaybackMode() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79775)

<a id="sym-79768"></a>

## UE::MLDeformer::SAnimTimelineTransportControls::GetPreviewInstance

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1197 · prototype

```
UAnimSingleNodeInstance * UE::MLDeformer::SAnimTimelineTransportControls::GetPreviewInstance() const
```

Реализация для этой записи пока не установлена.

<a id="sym-79769"></a>

## UE::MLDeformer::SAnimTimelineTransportControls::Construct

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1204 · function

```
void UE::MLDeformer::SAnimTimelineTransportControls::Construct(const FArguments & InArgs,TWeakPtr<FMLDeformerEditorModel> & InModel)
```

AST · строки 1204–1222

```
1207 Записывает в Model значение InModel
1208 Объявляет — FEditorWidgetsModule& EditorWidgetsModule = FModuleManager::LoadModuleChecked<FEditorWidgetsModule>("EditorWidgets");
1210 Объявляет — FTransportControlArgs TransportControlArgs;
1211 Записывает в TransportControlArgs.OnForwardPlay значение FOnClicked::CreateSP(this, &SAnimTimelineTransportControls::OnClick_Forward)
1212 Записывает в TransportControlArgs.OnForwardStep значение FOnClicked::CreateSP(this, &SAnimTimelineTransportControls::OnClick_Forward_Step)
1213 Записывает в TransportControlArgs.OnBackwardStep значение FOnClicked::CreateSP(this, &SAnimTimelineTransportControls::OnClick_Backward_Step)
1214 Записывает в TransportControlArgs.OnForwardEnd значение FOnClicked::CreateSP(this, &SAnimTimelineTransportControls::OnClick_Forward_End)
1215 Записывает в TransportControlArgs.OnBackwardEnd значение FOnClicked::CreateSP(this, &SAnimTimelineTransportControls::OnClick_Backward_End)
1216 Записывает в TransportControlArgs.OnGetPlaybackMode значение FOnGetPlaybackMode::CreateSP(this, &SAnimTimelineTransportControls::GetPlaybackMode)
1218 Операция — ChildSlot [ EditorWidgetsModule.CreateTransportControl(TransportControlArgs) ]
```

<a id="sym-79770"></a>

## UE::MLDeformer::SAnimTimelineTransportControls::OnClick_Forward_Step

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1224 · function

```
FReply UE::MLDeformer::SAnimTimelineTransportControls::OnClick_Forward_Step()
```

AST · строки 1224–1234

```
1226 Если (Model.IsValid())
1228   Объявляет — FFrameNumber ScrubPosition = Model.Pin()->GetTickResScrubPosition();
1229   Обновляет ScrubPosition.Value операцией += с Model.Pin()->GetTicksPerFrame()
1230   Вызывает Model.Pin()->SetScrubPosition(ScrubPosition, false)
1231   Возвращает FReply::Handled()
1233 Возвращает FReply::Unhandled()
```

<a id="sym-79771"></a>

## UE::MLDeformer::SAnimTimelineTransportControls::OnClick_Forward_End

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1236 · function

```
FReply UE::MLDeformer::SAnimTimelineTransportControls::OnClick_Forward_End()
```

AST · строки 1236–1246

```
1238 Если (Model.IsValid())
1240   Объявляет — const TRange<FFrameNumber> PlaybackRange = Model.Pin()->GetPlaybackRange();
1241   Объявляет — FFrameNumber UpperBound = PlaybackRange.GetUpperBoundValue();
1242   Вызывает Model.Pin()->SetScrubPosition(UpperBound, false)
1243   Возвращает FReply::Handled()
1245 Возвращает FReply::Unhandled()
```

<a id="sym-79772"></a>

## UE::MLDeformer::SAnimTimelineTransportControls::OnClick_Backward_Step

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1248 · function

```
FReply UE::MLDeformer::SAnimTimelineTransportControls::OnClick_Backward_Step()
```

AST · строки 1248–1258

```
1250 Если (Model.IsValid())
1252   Объявляет — FFrameNumber ScrubPosition = Model.Pin()->GetTickResScrubPosition();
1253   Обновляет ScrubPosition.Value операцией -= с Model.Pin()->GetTicksPerFrame()
1254   Вызывает Model.Pin()->SetScrubPosition(ScrubPosition, false)
1255   Возвращает FReply::Handled()
1257 Возвращает FReply::Unhandled()
```

<a id="sym-79773"></a>

## UE::MLDeformer::SAnimTimelineTransportControls::OnClick_Backward_End

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1260 · function

```
FReply UE::MLDeformer::SAnimTimelineTransportControls::OnClick_Backward_End()
```

AST · строки 1260–1270

```
1262 Если (Model.IsValid())
1264   Объявляет — const TRange<FFrameNumber> PlaybackRange = Model.Pin()->GetPlaybackRange();
1265   Объявляет — FFrameNumber LowerBound = PlaybackRange.GetLowerBoundValue();
1266   Вызывает Model.Pin()->SetScrubPosition(LowerBound, false)
1267   Возвращает FReply::Handled()
1269 Возвращает FReply::Unhandled()
```

<a id="sym-79774"></a>

## UE::MLDeformer::SAnimTimelineTransportControls::OnClick_Forward

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1272 · function

```
FReply UE::MLDeformer::SAnimTimelineTransportControls::OnClick_Forward()
```

AST · строки 1272–1280

```
1274 Если (Model.IsValid())
1276   Вызывает Model.Pin()->OnPlayPressed()
1277   Возвращает FReply::Handled()
1279 Возвращает FReply::Unhandled()
```

<a id="sym-79775"></a>

## UE::MLDeformer::SAnimTimelineTransportControls::GetPlaybackMode

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1283 · function

```
EPlaybackMode::Type UE::MLDeformer::SAnimTimelineTransportControls::GetPlaybackMode() const
```

AST · строки 1283–1293

```
1285 Если (Model.IsValid())
1287   Если (Model.Pin()->IsPlayingAnim())
1289     Возвращает EPlaybackMode::PlayingForward
1292 Возвращает EPlaybackMode::Stopped
```

<a id="sym-79776"></a>

## UE::MLDeformer::SAnimTimelineOverlay::SLATE_BEGIN_ARGS

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1301 · function

```
UE::MLDeformer::SAnimTimelineOverlay::SLATE_BEGIN_ARGS(SAnimTimelineOverlay)
```

AST · строки 1301–1304

```
1302 Инициализирует — : _DisplayTickLines(true) , _DisplayScrubPosition(false)
1304 Пустое тело функции.
```

<a id="sym-79777"></a>

## UE::MLDeformer::SAnimTimelineOverlay::SLATE_ATTRIBUTE

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1306 · function

```
UE::MLDeformer::SAnimTimelineOverlay::SLATE_ATTRIBUTE(bool,DisplayTickLines)
```

Границы Ctags · строки 1306–1317

```
1313 Записывает в bDisplayScrubPosition значение InArgs._DisplayScrubPosition
1314 Записывает в bDisplayTickLines значение InArgs._DisplayTickLines
1315 Записывает в PaintPlaybackRangeArgs значение InArgs._PaintPlaybackRangeArgs
1316 Записывает в TimeSliderController значение InTimeSliderController
```

<a id="sym-79778"></a>

## UE::MLDeformer::SAnimTimelineOverlay::OnPaint

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1321 · prototype

```
int32 UE::MLDeformer::SAnimTimelineOverlay::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79779)

Комментарий исходника

```
SWidget Interface.
```

<a id="sym-79779"></a>

## UE::MLDeformer::SAnimTimelineOverlay::OnPaint

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1334 · function

```
int32 UE::MLDeformer::SAnimTimelineOverlay::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 1334–1347

```
1336 Объявляет — FPaintViewAreaArgs PaintArgs;
1337 Записывает в PaintArgs.bDisplayTickLines значение bDisplayTickLines.Get()
1338 Записывает в PaintArgs.bDisplayScrubPosition значение bDisplayScrubPosition.Get()
1340 Если (PaintPlaybackRangeArgs.IsSet())
1342   Записывает в PaintArgs.PlaybackRangeArgs значение PaintPlaybackRangeArgs.Get()
1345 Вызывает TimeSliderController->OnPaintViewArea(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, ShouldBeEnabled(bParentEnabled), PaintArgs)
1346 Возвращает SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
```

<a id="sym-79780"></a>

## UE::MLDeformer::SMLDeformerTimeline::UpdateTimeSliderArgs

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1350 · function

```
void UE::MLDeformer::SMLDeformerTimeline::UpdateTimeSliderArgs(FTimeSliderArgs & TimeSliderArgs)
```

AST · строки 1350–1371

```
1352 Записывает в TimeSliderArgs.ScrubPosition значение MakeAttributeLambda([this](){ return Model.IsValid() ? Model.Pin()->GetTickResScrubPosition() : FFrameTime(0); })
1353 Записывает в TimeSliderArgs.PlaybackRange значение MakeAttributeLambda([this](){ return Model.IsValid() ? Model.Pin()->GetPlaybackRange() : TRange<FFrameNumber>(0, 0); })
1354 Записывает в TimeSliderArgs.ClampRange значение MakeAttributeLambda([this]() { if (Model.IsValid()) { const TRange<double> Range = Model.Pin()->GetWorkingRange(); return FAnimatedRange(Range.GetLowerBoundValue(), Range.GetUpperBoundValue()); } else { return FAnimatedRange(0.0, 0.0); } })
1367 Если (Model.IsValid())
1369   Записывает в TimeSliderArgs.OnClampRangeChanged значение FOnTimeRangeChanged::CreateSP(Model.Pin().Get(), &FMLDeformerEditorModel::HandleWorkingRangeChanged)
```

<a id="sym-79781"></a>

## UE::MLDeformer::SMLDeformerTimeline::UpdateTimeSliderArgs::__anon09f3314e0102

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1352 · function

```
UE::MLDeformer::SMLDeformerTimeline::UpdateTimeSliderArgs::__anon09f3314e0102()
```

Лямбда AST · строки 1352–1352

```
1352 Захват лямбды — [this]
1352 Возвращает Model.IsValid() ? Model.Pin()->GetTickResScrubPosition() : FFrameTime(0)
```

<a id="sym-79782"></a>

## UE::MLDeformer::SMLDeformerTimeline::UpdateTimeSliderArgs::__anon09f3314e0202

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1353 · function

```
UE::MLDeformer::SMLDeformerTimeline::UpdateTimeSliderArgs::__anon09f3314e0202()
```

Лямбда AST · строки 1353–1353

```
1353 Захват лямбды — [this]
1353 Возвращает Model.IsValid() ? Model.Pin()->GetPlaybackRange() : TRange<FFrameNumber>(0, 0)
```

<a id="sym-79783"></a>

## UE::MLDeformer::SMLDeformerTimeline::UpdateTimeSliderArgs::__anon09f3314e0302

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1355 · function

```
UE::MLDeformer::SMLDeformerTimeline::UpdateTimeSliderArgs::__anon09f3314e0302()
```

Лямбда AST · строки 1355–1365

```
1354 Захват лямбды — [this]
1356 Если (Model.IsValid())
1358   Объявляет — const TRange<double> Range = Model.Pin()->GetWorkingRange();
1359   Возвращает FAnimatedRange(Range.GetLowerBoundValue(), Range.GetUpperBoundValue())
1361 Иначе
1363   Возвращает FAnimatedRange(0.0, 0.0)
```

<a id="sym-79784"></a>

## UE::MLDeformer::SMLDeformerTimeline::Construct

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1374 · function

```
void UE::MLDeformer::SMLDeformerTimeline::Construct(const FArguments & InArgs,FMLDeformerEditorToolkit * InEditor)
```

AST · строки 1374–1662

```
1376 Объявляет — const TWeakPtr<FMLDeformerEditorModel> WeakModel = InEditor->GetActiveModelPointer();
1378 Записывает в Model значение WeakModel
1379 Записывает в OnReceivedFocus значение InArgs._OnReceivedFocus
1381 Объявляет — const int32 TickResolutionValue = Model.IsValid() ? Model.Pin()->GetTickResolution() : 1000 * 30;
1382 Объявляет — const int32 SequenceFrameRate = FMath::RoundToInt(Model.IsValid() ? Model.Pin()->GetFrameRate() : 30);
1384 Записывает в ViewRange значение MakeAttributeLambda([this]() { if (Model.IsValid()) { const TRange<double> Range = Model.Pin()->GetViewRange(); return FAnimatedRange(Range.GetLowerBoundValue(), Range.GetUpperBoundValue()); } else { return FAnimatedRange(0.0, 0.0); } })
1397 Объявляет — TAttribute<EFrameNumberDisplayFormats> DisplayFormat = MakeAttributeLambda([this]() { if (Model.IsValid()) { return Model.Pin()->IsDisplayingFrames() ? EFrameNumberDisplayFormats::Frames : EFrameNumberDisplayFormats::Seconds; } else { return EFrameNumberDisplayFormats::Frames; } });
1409 Объявляет — TAttribute<FFrameRate> TickResolution = MakeAttributeLambda([TickResolutionValue]() { return FFrameRate(TickResolutionValue, 1); });
1414 Объявляет — TAttribute<FFrameRate> DisplayRate = MakeAttributeLambda([SequenceFrameRate]() { return FFrameRate(SequenceFrameRate, 1); });
1420 Записывает в NumericTypeInterface значение MakeShareable(new FFrameNumberInterface(DisplayFormat, 0, TickResolution, DisplayRate))
1422 Объявляет — FTimeSliderArgs TimeSliderArgs;
1424 Записывает в TimeSliderArgs.ScrubPosition значение MakeAttributeLambda([WeakModel](){ return WeakModel.IsValid() ? WeakModel.Pin()->GetTickResScrubPosition() : FFrameTime(0); })
1425 Записывает в TimeSliderArgs.ViewRange значение ViewRange
1426 Записывает в TimeSliderArgs.PlaybackRange значение MakeAttributeLambda([WeakModel](){ return WeakModel.IsValid() ? WeakModel.Pin()->GetPlaybackRange() : TRange<FFrameNumber>(0, 0); })
1427 Записывает в TimeSliderArgs.ClampRange значение MakeAttributeLambda([this]() { if (Model.IsValid()) { const TRange<double> Range = Model.Pin()->GetWorkingRange(); return FAnimatedRange(Range.GetLowerBoundValue(), Range.GetUpperBoundValue()); } else { return FAnimatedRange(0.0, 0.0); } })
1439 Записывает в TimeSliderArgs.DisplayRate значение DisplayRate
1440 Записывает в TimeSliderArgs.TickResolution значение TickResolution
1441 Записывает в TimeSliderArgs.OnViewRangeChanged значение FOnViewRangeChanged::CreateSP(this, &SMLDeformerTimeline::HandleViewRangeChanged)
1443 Если (Model.IsValid())
1445   Записывает в TimeSliderArgs.OnClampRangeChanged значение FOnTimeRangeChanged::CreateSP(Model.Pin().Get(), &FMLDeformerEditorModel::HandleWorkingRangeChanged)
1448 Записывает в TimeSliderArgs.IsPlaybackRangeLocked значение true
1449 Записывает в TimeSliderArgs.PlaybackStatus значение EMovieScenePlayerStatus::Stopped
1450 Записывает в TimeSliderArgs.NumericTypeInterface значение NumericTypeInterface
1451 Записывает в TimeSliderArgs.OnScrubPositionChanged значение FOnScrubPositionChanged::CreateSP(this, &SMLDeformerTimeline::HandleScrubPositionChanged)
1454 Записывает в TimeSliderController значение MakeShareable(new FMLTimeSliderController(TimeSliderArgs, Model, SharedThis(this)))
1456 Объявляет — TSharedRef<FMLTimeSliderController> TimeSliderControllerRef = TimeSliderController.ToSharedRef();
1459 Объявляет — const bool bMirrorLabels = false;
1460 Объявляет — ISequencerWidgetsModule& SequencerWidgets = FModuleManager::Get().LoadModuleChecked<ISequencerWidgetsModule>("SequencerWidgets");
1461 Записывает в TopTimeSlider значение SequencerWidgets.CreateTimeSlider(TimeSliderControllerRef, bMirrorLabels)
1464 Объявляет — TSharedRef<ITimeSlider> BottomTimeRange = SequencerWidgets.CreateTimeRange( FTimeRangeArgs( EShowRange::ViewRange | EShowRange::WorkingRange | EShowRange::PlaybackRange, EShowRange::ViewRange | EShowRange::WorkingRange, TimeSliderControllerRef, EVisibility::Visible, NumericTypeInterface.ToSharedRef() ), SequencerWidgets.CreateTimeRangeSlider(TimeSliderControllerRef) );
1475 Объявляет — TSharedRef<SScrollBar> ScrollBar = SNew(SScrollBar) .Thickness(FVector2D(5.0f, 5.0f));
1478 Записывает в ColumnFillCoefficients[0] значение 0.2f
1479 Записывает в ColumnFillCoefficients[1] значение 0.8f
1481 Записывает в TransportControls значение SNew(SAnimTimelineTransportControls, Model)
1483 Объявляет — TAttribute<float> FillCoefficient_0, FillCoefficient_1;
1485 Вызывает FillCoefficient_0.Bind(TAttribute<float>::FGetter::CreateSP(this, &SMLDeformerTimeline::GetColumnFillCoefficient, 0))
1486 Вызывает FillCoefficient_1.Bind(TAttribute<float>::FGetter::CreateSP(this, &SMLDeformerTimeline::GetColumnFillCoefficient, 1))
1489 Объявляет — const float CommonPadding = 3.0f;
1490 Объявляет — const FMargin ResizeBarPadding(4.0f, 0, 0, 0);
1492 Операция — ChildSlot [ SNew(SOverlay) +SOverlay::Slot() [ SNew(SVerticalBox) +SVerticalBox::Slot() [ SNew(SOverlay) +SOverlay::Slot() [ SNew(SGridPanel) .FillRow(1, 1.0f) .FillColumn(0, FillCoefficient_0) .FillColumn(1, FillCoefficient_1) // Outliner search box. +SGridPanel::Slot(0, 0, SGridPanel::Layer(10)) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(0.9) .Padding(2.0f) [ SNew(SComboBox<TSharedPtr<FMLDeformerTrainingInputAnimName>>) .OptionsSource(&TrainingAnimNames) .OnGenerateWidget(this, &SMLDeformerTimeline::OnGenerateAnimListComboWidget) .OnSelectionChanged(this, &SMLDeformerTimeline::OnSelectTrainingAnim) .Visibility_Lambda ( [this]() { if (!Model.IsValid()) { return EVisibility::Hidden; } TSharedPtr<FMLDeformerEditorModel> EditorModel = Model.Pin(); check(EditorModel.IsValid()); const EMLDeformerVizMode VizMode = EditorModel->GetModel()->GetVizSettings()->GetVisualizationMode(); return (VizMode == EMLDeformerVizMode::TrainingData) ? EVisibility::Visible : EVisibility::Hidden; } ) [ SNew(STextBlock) .Text_Lambda ( [this]() { if (SelectedTrainingAnimNameIndex != INDEX_NONE && TrainingAnimNames.IsValidIndex(SelectedTrainingAnimNameIndex)) { return FText::FromString(TrainingAnimNames[SelectedTrainingAnimNameIndex]->Name); } return FText::FromString("Select Animation"); } ) ] ] +SHorizontalBox::Slot() .FillWidth(0.1f) .VAlign(VAlign_Center) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .AutoWidth() .Padding(2.0f, 0.0f, 2.0f, 0.0f) [ SNew(SBox) .MinDesiredWidth(30.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ // Current play time. SNew(SSpinBox<double>) .Style(&FAppStyle::GetWidgetStyle<FSpinBoxStyle>("Sequencer.PlayTimeSpinBox")) .Value_Lambda([this]() -> double { if (Model.IsValid()) { return Model.Pin()->GetTickResScrubPosition().Value; } return 0.0; }) .OnValueChanged(this, &SMLDeformerTimeline::SetPlayTime) .OnValueCommitted_Lambda([this](double InFrame, ETextCommit::Type) { SetPlayTime(InFrame); }) .MinValue(TOptional<double>()) .MaxValue(TOptional<double>()) .TypeInterface(NumericTypeInterface) .Delta(this, &SMLDeformerTimeline::GetSpinboxDelta) .LinearDeltaSensitivity(25) ] ] ] // Transport controls. +SGridPanel::Slot(0, 3, SGridPanel::Layer(10)) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ TransportControls.ToSharedRef() ] // Second column. +SGridPanel::Slot(1, 0) .Padding(ResizeBarPadding) .RowSpan(2) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SSpacer) ] ] +SGridPanel::Slot(1, 0, SGridPanel::Layer(10)) .Padding(ResizeBarPadding) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .BorderBackgroundColor(FLinearColor(0.5f, 0.5f, 0.5f, 1.0f)) .Padding(0) .Clipping(EWidgetClipping::ClipToBounds) [ TopTimeSlider.ToSharedRef() ] ] // Overlay that draws the tick lines. +SGridPanel::Slot(1, 1, SGridPanel::Layer(10)) .Padding(ResizeBarPadding) [ SNew(SAnimTimelineOverlay, TimeSliderControllerRef) .Visibility( EVisibility::HitTestInvisible ) .DisplayScrubPosition(false) .DisplayTickLines(true) .Clipping(EWidgetClipping::ClipToBounds) .PaintPlaybackRangeArgs(FPaintPlaybackRangeArgs(FAppStyle::GetBrush("Sequencer.Timeline.PlayRange_L"), FAppStyle::GetBrush("Sequencer.Timeline.PlayRange_R"), 6.0f)) ] // Overlay that draws the scrub position. +SGridPanel::Slot(1, 1, SGridPanel::Layer(20)) .Padding(ResizeBarPadding) [ SNew(SAnimTimelineOverlay, TimeSliderControllerRef) .Visibility(EVisibility::HitTestInvisible) .DisplayScrubPosition(true) .DisplayTickLines(false) .Clipping(EWidgetClipping::ClipToBounds) ] // Play range slider. +SGridPanel::Slot(1, 3, SGridPanel::Layer(10)) .Padding(ResizeBarPadding) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .BorderBackgroundColor(FLinearColor(0.5f, 0.5f, 0.5f, 1.0f)) .Clipping(EWidgetClipping::ClipToBounds) .Padding(0) [ BottomTimeRange ] ] ] ] ] ]
```

<a id="sym-79785"></a>

## UE::MLDeformer::SMLDeformerTimeline::Construct::__anon09f3314e0402

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1385 · function

```
UE::MLDeformer::SMLDeformerTimeline::Construct::__anon09f3314e0402()
```

Лямбда AST · строки 1385–1395

```
1384 Захват лямбды — [this]
1386 Если (Model.IsValid())
1388   Объявляет — const TRange<double> Range = Model.Pin()->GetViewRange();
1389   Возвращает FAnimatedRange(Range.GetLowerBoundValue(), Range.GetUpperBoundValue())
1391 Иначе
1393   Возвращает FAnimatedRange(0.0, 0.0)
```

<a id="sym-79786"></a>

## UE::MLDeformer::SMLDeformerTimeline::Construct::__anon09f3314e0502

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1398 · function

```
UE::MLDeformer::SMLDeformerTimeline::Construct::__anon09f3314e0502()
```

Лямбда AST · строки 1398–1407

```
1397 Захват лямбды — [this]
1399 Если (Model.IsValid())
1401   Возвращает Model.Pin()->IsDisplayingFrames() ? EFrameNumberDisplayFormats::Frames : EFrameNumberDisplayFormats::Seconds
1403 Иначе
1405   Возвращает EFrameNumberDisplayFormats::Frames
```

<a id="sym-79787"></a>

## UE::MLDeformer::SMLDeformerTimeline::Construct::__anon09f3314e0602

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1410 · function

```
UE::MLDeformer::SMLDeformerTimeline::Construct::__anon09f3314e0602()
```

Лямбда AST · строки 1410–1412

```
1409 Захват лямбды — [TickResolutionValue]
1411 Возвращает FFrameRate(TickResolutionValue, 1)
```

<a id="sym-79788"></a>

## UE::MLDeformer::SMLDeformerTimeline::Construct::__anon09f3314e0702

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1415 · function

```
UE::MLDeformer::SMLDeformerTimeline::Construct::__anon09f3314e0702()
```

Лямбда AST · строки 1415–1417

```
1414 Захват лямбды — [SequenceFrameRate]
1416 Возвращает FFrameRate(SequenceFrameRate, 1)
```

<a id="sym-79789"></a>

## UE::MLDeformer::SMLDeformerTimeline::Construct::__anon09f3314e0802

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1424 · function

```
UE::MLDeformer::SMLDeformerTimeline::Construct::__anon09f3314e0802()
```

Лямбда AST · строки 1424–1424

```
1424 Захват лямбды — [WeakModel]
1424 Возвращает WeakModel.IsValid() ? WeakModel.Pin()->GetTickResScrubPosition() : FFrameTime(0)
```

<a id="sym-79790"></a>

## UE::MLDeformer::SMLDeformerTimeline::Construct::__anon09f3314e0902

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1426 · function

```
UE::MLDeformer::SMLDeformerTimeline::Construct::__anon09f3314e0902()
```

Лямбда AST · строки 1426–1426

```
1426 Захват лямбды — [WeakModel]
1426 Возвращает WeakModel.IsValid() ? WeakModel.Pin()->GetPlaybackRange() : TRange<FFrameNumber>(0, 0)
```

<a id="sym-79791"></a>

## UE::MLDeformer::SMLDeformerTimeline::Construct::__anon09f3314e0a02

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1428 · function

```
UE::MLDeformer::SMLDeformerTimeline::Construct::__anon09f3314e0a02()
```

Лямбда AST · строки 1428–1438

```
1427 Захват лямбды — [this]
1429 Если (Model.IsValid())
1431   Объявляет — const TRange<double> Range = Model.Pin()->GetWorkingRange();
1432   Возвращает FAnimatedRange(Range.GetLowerBoundValue(), Range.GetUpperBoundValue())
1434 Иначе
1436   Возвращает FAnimatedRange(0.0, 0.0)
```

<a id="sym-79792"></a>

## UE::MLDeformer::SMLDeformerTimeline::Construct::__anon09f3314e0b02

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1523 · function

```
UE::MLDeformer::SMLDeformerTimeline::Construct::__anon09f3314e0b02()
```

Лямбда AST · строки 1523–1533

```
1522 Захват лямбды — [this]
1524 Если (!Model.IsValid())
1526   Возвращает EVisibility::Hidden
1529 Объявляет — TSharedPtr<FMLDeformerEditorModel> EditorModel = Model.Pin();
1530 Вызывает check(EditorModel.IsValid())
1531 Объявляет — const EMLDeformerVizMode VizMode = EditorModel->GetModel()->GetVizSettings()->GetVisualizationMode();
1532 Возвращает (VizMode == EMLDeformerVizMode::TrainingData) ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-79793"></a>

## UE::MLDeformer::SMLDeformerTimeline::Construct::__anon09f3314e0c02

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1540 · function

```
UE::MLDeformer::SMLDeformerTimeline::Construct::__anon09f3314e0c02()
```

Лямбда AST · строки 1540–1547

```
1539 Захват лямбды — [this]
1541 Если (SelectedTrainingAnimNameIndex != INDEX_NONE && TrainingAnimNames.IsValidIndex(SelectedTrainingAnimNameIndex))
1543   Возвращает FText::FromString(TrainingAnimNames[SelectedTrainingAnimNameIndex]->Name)
1546 Возвращает FText::FromString("Select Animation")
```

<a id="sym-79794"></a>

## UE::MLDeformer::SMLDeformerTimeline::Construct::__anon09f3314e0d02

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1569 · function

```
double UE::MLDeformer::SMLDeformerTimeline::Construct::__anon09f3314e0d02()
```

Лямбда AST · строки 1569–1575

```
1568 Захват лямбды — [this]
1570 Если (Model.IsValid())
1572   Возвращает Model.Pin()->GetTickResScrubPosition().Value
1574 Возвращает 0.0
```

<a id="sym-79795"></a>

## UE::MLDeformer::SMLDeformerTimeline::Construct::__anon09f3314e0e02

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1578 · function

```
UE::MLDeformer::SMLDeformerTimeline::Construct::__anon09f3314e0e02(double InFrame, ETextCommit::Type)
```

Лямбда AST · строки 1578–1580

```
1577 Захват лямбды — [this]
1579 Вызывает SetPlayTime(InFrame)
```

<a id="sym-79796"></a>

## UE::MLDeformer::SMLDeformerTimeline::OnMouseButtonUp

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1664 · function

```
FReply UE::MLDeformer::SMLDeformerTimeline::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1664–1744

```
1666 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
1668   Объявляет — const FWidgetPath WidgetPath = (MouseEvent.GetEventPath() != nullptr) ? *MouseEvent.GetEventPath() : FWidgetPath();
1670   Объявляет — const bool bCloseAfterSelection = true;
1671   Объявляет — FMenuBuilder MenuBuilder(bCloseAfterSelection, NULL);
1672   Объявляет — const TWeakPtr<FMLDeformerEditorModel> WeakModel = Model;
1674   Вызывает MenuBuilder.BeginSection("TimelineOptions", LOCTEXT("TimelineOptions", "Timeline Options") )
1676   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("TimeFormat", "Time Format"), LOCTEXT("TimeFormatTooltip", "Choose the format of times we display in the timeline"), FNewMenuDelegate::CreateLambda([WeakModel](FMenuBuilder& InMenuBuilder) { InMenuBuilder.BeginSection("TimeFormat", LOCTEXT("TimeFormat", "Time Format") ); { InMenuBuilder.AddMenuEntry( LOCTEXT("DisplayFrames", "Display Frames"), LOCTEXT("DisplayFrames_Tooltip", "Display Timeline in Frames."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([WeakModel]() { if (WeakModel.IsValid()) { WeakModel.Pin()->SetDisplayFrames(true); } } ), FCanExecuteAction(), FIsActionChecked::CreateLambda([WeakModel]() { if (WeakModel.IsValid()) { return WeakModel.Pin()->IsDisplayingFrames(); } return false; } ) ), NAME_None, EUserInterfaceActionType::RadioButton ); InMenuBuilder.AddMenuEntry( LOCTEXT("DisplaySeconds", "Display Seconds"), LOCTEXT("DisplaySeconds_Tooltip", "Display Timeline in Seconds."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([WeakModel]() { if (WeakModel.IsValid()) { WeakModel.Pin()->SetDisplayFrames(false); } } ), FCanExecuteAction(), FIsActionChecked::CreateLambda([WeakModel]() { if (WeakModel.IsValid()) { return !WeakModel.Pin()->IsDisplayingFrames(); } return false; } ) ), NAME_None, EUserInterfaceActionType::RadioButton ); } InMenuBuilder.EndSection(); }) )
1737   Вызывает MenuBuilder.EndSection()
1739   Вызывает FSlateApplication::Get().PushMenu(SharedThis(this), WidgetPath, MenuBuilder.MakeWidget(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
1740   Возвращает FReply::Handled()
1743 Возвращает FReply::Unhandled()
```

<a id="sym-79797"></a>

## UE::MLDeformer::SMLDeformerTimeline::OnMouseButtonUp::__anon09f3314e0f02

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1680 · function

```
UE::MLDeformer::SMLDeformerTimeline::OnMouseButtonUp::__anon09f3314e0f02(FMenuBuilder& InMenuBuilder)
```

Лямбда AST · строки 1680–1733

```
1679 Захват лямбды — [WeakModel]
1681 Вызывает InMenuBuilder.BeginSection("TimeFormat", LOCTEXT("TimeFormat", "Time Format") )
1683 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("DisplayFrames", "Display Frames"), LOCTEXT("DisplayFrames_Tooltip", "Display Timeline in Frames."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([WeakModel]() { if (WeakModel.IsValid()) { WeakModel.Pin()->SetDisplayFrames(true); } } ), FCanExecuteAction(), FIsActionChecked::CreateLambda([WeakModel]() { if (WeakModel.IsValid()) { return WeakModel.Pin()->IsDisplayingFrames(); } return false; } ) ), NAME_None, EUserInterfaceActionType::RadioButton )
1707 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("DisplaySeconds", "Display Seconds"), LOCTEXT("DisplaySeconds_Tooltip", "Display Timeline in Seconds."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([WeakModel]() { if (WeakModel.IsValid()) { WeakModel.Pin()->SetDisplayFrames(false); } } ), FCanExecuteAction(), FIsActionChecked::CreateLambda([WeakModel]() { if (WeakModel.IsValid()) { return !WeakModel.Pin()->IsDisplayingFrames(); } return false; } ) ), NAME_None, EUserInterfaceActionType::RadioButton )
1732 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-79798"></a>

## UE::MLDeformer::SMLDeformerTimeline::OnMouseButtonUp::__anon09f3314e0f02::__anon09f3314e1002

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1687 · function

```
UE::MLDeformer::SMLDeformerTimeline::OnMouseButtonUp::__anon09f3314e0f02::__anon09f3314e1002()
```

Лямбда AST · строки 1687–1692

```
1687 Захват лямбды — [WeakModel]
1688 Если (WeakModel.IsValid())
1690   Вызывает WeakModel.Pin()->SetDisplayFrames(true)
```

<a id="sym-79799"></a>

## UE::MLDeformer::SMLDeformerTimeline::OnMouseButtonUp::__anon09f3314e0f02::__anon09f3314e1102

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1695 · function

```
UE::MLDeformer::SMLDeformerTimeline::OnMouseButtonUp::__anon09f3314e0f02::__anon09f3314e1102()
```

Лямбда AST · строки 1695–1701

```
1695 Захват лямбды — [WeakModel]
1696 Если (WeakModel.IsValid())
1698   Возвращает WeakModel.Pin()->IsDisplayingFrames()
1700 Возвращает false
```

<a id="sym-79800"></a>

## UE::MLDeformer::SMLDeformerTimeline::OnMouseButtonUp::__anon09f3314e0f02::__anon09f3314e1202

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1711 · function

```
UE::MLDeformer::SMLDeformerTimeline::OnMouseButtonUp::__anon09f3314e0f02::__anon09f3314e1202()
```

Лямбда AST · строки 1711–1716

```
1711 Захват лямбды — [WeakModel]
1712 Если (WeakModel.IsValid())
1714   Вызывает WeakModel.Pin()->SetDisplayFrames(false)
```

<a id="sym-79801"></a>

## UE::MLDeformer::SMLDeformerTimeline::OnMouseButtonUp::__anon09f3314e0f02::__anon09f3314e1302

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1719 · function

```
UE::MLDeformer::SMLDeformerTimeline::OnMouseButtonUp::__anon09f3314e0f02::__anon09f3314e1302()
```

Лямбда AST · строки 1719–1725

```
1719 Захват лямбды — [WeakModel]
1720 Если (WeakModel.IsValid())
1722   Возвращает !WeakModel.Pin()->IsDisplayingFrames()
1724 Возвращает false
```

<a id="sym-79802"></a>

## UE::MLDeformer::SMLDeformerTimeline::GetNumericTypeInterface

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1746 · function

```
TSharedRef<INumericTypeInterface<double>> UE::MLDeformer::SMLDeformerTimeline::GetNumericTypeInterface() const
```

Возвращает результат NumericTypeInterface.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1746–1749

```
1748 Возвращает NumericTypeInterface.ToSharedRef()
```

<a id="sym-79803"></a>

## UE::MLDeformer::ComputeGridSpacing

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1752 · function

```
bool UE::MLDeformer::ComputeGridSpacing(const FFrameRate & InFrameRate,float PixelsPerSecond,double & OutMajorInterval,int32 & OutMinorDivisions,float MinTickPx,float DesiredMajorTickPx)
```

AST · строки 1752–1833

```
1755 Объявляет — const bool bResult = InFrameRate.ComputeGridSpacing(PixelsPerSecond, OutMajorInterval, OutMinorDivisions, MinTickPx, DesiredMajorTickPx);
1756 Если (!bResult || OutMajorInterval == 1.0)
1758   Если (PixelsPerSecond <= 0.0f)
1760     Возвращает false
1763   Объявляет — const int32 RoundedFPS = FMath::RoundToInt(InFrameRate.AsDecimal());
1765   Если (RoundedFPS > 0)
1768     Объявляет — TArray<int32, TInlineAllocator<10>> CommonBases;
1772     Объявляет — const int32 Denominators[] = { 2, 3, 5 };
1774     Объявляет — int32 LowestBase = RoundedFPS;
1775     Цикл — for (;;)
1777       Вызывает CommonBases.Add(LowestBase)
1779       Если (LowestBase % 2 == 0)
1779         Записывает в LowestBase значение LowestBase / 2
1780       Иначе
1780         Если (LowestBase % 3 == 0)
1780           Записывает в LowestBase значение LowestBase / 3
1781         Иначе
1781           Если (LowestBase % 5 == 0)
1781             Записывает в LowestBase значение LowestBase / 5
1782           Иначе
1784             Объявляет — int32 LowestResult = LowestBase;
1785             Перебор — for (int32 Denominator : Denominators)
1787               Объявляет — const int32 Result = LowestBase / Denominator;
1788               Если (Result > 0 && Result < LowestResult)
1790                 Записывает в LowestResult значение Result
1794             Если (LowestResult < LowestBase)
1796               Записывает в LowestBase значение LowestResult
1798             Иначе
1800               Выходит из ближайшего цикла или switch — break;
1806     Вызывает Algo::Reverse(CommonBases)
1808     Объявляет — const int32 Scale = FMath::CeilToInt(DesiredMajorTickPx / PixelsPerSecond * InFrameRate.AsDecimal());
1809     Объявляет — const int32 BaseIndex = FMath::Min(Algo::LowerBound(CommonBases, Scale), CommonBases.Num() - 1);
1810     Объявляет — const int32 Base = CommonBases[BaseIndex];
1812     Объявляет — const int32 MajorIntervalFrames = FMath::CeilToInt(Scale / float(Base)) * Base;
1813     Записывает в OutMajorInterval значение MajorIntervalFrames * InFrameRate.AsInterval()
1816     Записывает в OutMinorDivisions значение 0
1817     Цикл — for (int32 DivIndex = 0; DivIndex < BaseIndex; ++DivIndex)
1819       Если (Base % CommonBases[DivIndex] == 0)
1821         Объявляет — const int32 MinorDivisions = MajorIntervalFrames/CommonBases[DivIndex];
1822         Если (OutMajorInterval / MinorDivisions * PixelsPerSecond >= MinTickPx)
1824           Записывает в OutMinorDivisions значение MinorDivisions
1825           Выходит из ближайшего цикла или switch — break;
1832 Возвращает OutMajorInterval != 0
```

<a id="sym-79804"></a>

## UE::MLDeformer::SMLDeformerTimeline::SetDisplayFormat

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1835 · function

```
void UE::MLDeformer::SMLDeformerTimeline::SetDisplayFormat(EFrameNumberDisplayFormats InFormat)
```

AST · строки 1835–1848

```
1837 Если (Model.IsValid())
1839   Если (InFormat == EFrameNumberDisplayFormats::Frames)
1841     Вызывает Model.Pin()->SetDisplayFrames(true)
1843   Иначе
1845     Вызывает Model.Pin()->SetDisplayFrames(false)
```

<a id="sym-79805"></a>

## UE::MLDeformer::SMLDeformerTimeline::IsDisplayFormatChecked

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1850 · function

```
bool UE::MLDeformer::SMLDeformerTimeline::IsDisplayFormatChecked(EFrameNumberDisplayFormats InFormat) const
```

AST · строки 1850–1864

```
1852 Если (Model.IsValid())
1854   Если (InFormat == EFrameNumberDisplayFormats::Frames)
1856     Возвращает Model.Pin()->IsDisplayingFrames()
1858   Иначе
1858     Если (InFormat == EFrameNumberDisplayFormats::Seconds)
1860       Возвращает !Model.Pin()->IsDisplayingFrames()
1863 Возвращает false
```

<a id="sym-79806"></a>

## UE::MLDeformer::SMLDeformerTimeline::GetGridMetrics

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1866 · function

```
bool UE::MLDeformer::SMLDeformerTimeline::GetGridMetrics(float PhysicalWidth,double & OutMajorInterval,int32 & OutMinorDivisions) const
```

AST · строки 1866–1895

```
1868 Объявляет — const FSlateFontInfo SmallLayoutFont = FCoreStyle::GetDefaultFontStyle("Regular", 8);
1869 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
1870 Объявляет — double FrameRate = 30.0;
1871 Если (Model.IsValid())
1873   Записывает в FrameRate значение Model.Pin()->GetFrameRate()
1875 Объявляет — const FFrameRate DisplayRate(FMath::Max(FMath::RoundToInt(FrameRate), 1), 1);
1876 Объявляет — const double BiggestTime = ViewRange.Get().GetUpperBoundValue();
1877 Объявляет — const FString TickString = NumericTypeInterface->ToString((BiggestTime * DisplayRate).FrameNumber.Value);
1878 Объявляет — const FVector2D MaxTextSize = FontMeasureService->Measure(TickString, SmallLayoutFont);
1879 Объявляет — static const float MajorTickMultiplier = 2.0f;
1880 Объявляет — const float MinTickPx = MaxTextSize.X + 5.0f;
1881 Объявляет — const float DesiredMajorTickPx = MaxTextSize.X * MajorTickMultiplier;
1883 Если (PhysicalWidth > 0 && DisplayRate.AsDecimal() > 0)
1885   Возвращает ComputeGridSpacing( DisplayRate, PhysicalWidth / ViewRange.Get().Size<double>(), OutMajorInterval, OutMinorDivisions, MinTickPx, DesiredMajorTickPx)
1894 Возвращает false
```

<a id="sym-79807"></a>

## UE::MLDeformer::SMLDeformerTimeline::GetTimeSliderController

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1897 · function

```
TSharedPtr<ITimeSliderController> UE::MLDeformer::SMLDeformerTimeline::GetTimeSliderController() const
```

AST · строки 1897–1900

```
1899 Возвращает TimeSliderController
```

<a id="sym-79808"></a>

## UE::MLDeformer::SMLDeformerTimeline::SetModel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1902 · function

```
void UE::MLDeformer::SMLDeformerTimeline::SetModel(TWeakPtr<FMLDeformerEditorModel> InModel)
```

AST · строки 1902–1907

```
1904 Записывает в Model значение InModel
1905 Вызывает TimeSliderController->SetModel(Model)
1906 Вызывает TransportControls->SetModel(Model)
```

<a id="sym-79809"></a>

## UE::MLDeformer::SMLDeformerTimeline::SetTrainingAnimNames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1909 · function

```
void UE::MLDeformer::SMLDeformerTimeline::SetTrainingAnimNames(const TArray<TSharedPtr<FMLDeformerTrainingInputAnimName>> & Names)
```

AST · строки 1909–1947

```
1911 Объявляет — const int32 OldSelectedItemIndex = SelectedTrainingAnimNameIndex;
1914 Объявляет — TSharedPtr<FMLDeformerTrainingInputAnimName> PrevSelected;
1915 Если (SelectedTrainingAnimNameIndex != INDEX_NONE)
1917   Записывает в PrevSelected значение TrainingAnimNames[SelectedTrainingAnimNameIndex]
1918   Если (Names.IsValidIndex(SelectedTrainingAnimNameIndex) && PrevSelected != Names[SelectedTrainingAnimNameIndex])
1920     Цикл — for (int32 Index = 0; Index < Names.Num(); ++Index)
1922       Если (Names[Index].IsValid() && Names[Index]->Name == PrevSelected->Name)
1924         Записывает в SelectedTrainingAnimNameIndex значение Index
1925         Выходит из ближайшего цикла или switch — break;
1931 Записывает в TrainingAnimNames значение Names
1933 Если (!Names.IsEmpty() && SelectedTrainingAnimNameIndex == INDEX_NONE)
1935   Записывает в SelectedTrainingAnimNameIndex значение 0
1938 Если (Names.IsEmpty())
1940   Записывает в SelectedTrainingAnimNameIndex значение INDEX_NONE
1943 Если (OldSelectedItemIndex != SelectedTrainingAnimNameIndex && SelectedTrainingAnimNameIndex != INDEX_NONE)
1945   Вызывает OnSelectTrainingAnim(TrainingAnimNames[SelectedTrainingAnimNameIndex], ESelectInfo::Type::Direct)
```

<a id="sym-79810"></a>

## UE::MLDeformer::SMLDeformerTimeline::OnColumnFillCoefficientChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1949 · function

```
void UE::MLDeformer::SMLDeformerTimeline::OnColumnFillCoefficientChanged(float FillCoefficient,int32 ColumnIndex)
```

AST · строки 1949–1952

```
1951 Записывает в ColumnFillCoefficients[ColumnIndex] значение FillCoefficient
```

<a id="sym-79811"></a>

## UE::MLDeformer::SMLDeformerTimeline::HandleScrubPositionChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1954 · function

```
void UE::MLDeformer::SMLDeformerTimeline::HandleScrubPositionChanged(FFrameTime NewScrubPosition,bool bIsScrubbing,bool bEvaluate)
```

AST · строки 1954–1960

```
1956 Если (Model.IsValid())
1958   Вызывает Model.Pin()->SetScrubPosition(NewScrubPosition, bIsScrubbing)
```

<a id="sym-79812"></a>

## UE::MLDeformer::SMLDeformerTimeline::HandleViewRangeChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1962 · function

```
void UE::MLDeformer::SMLDeformerTimeline::HandleViewRangeChanged(TRange<double> InRange,EViewRangeInterpolation InInterpolation)
```

AST · строки 1962–1968

```
1964 Если (Model.IsValid())
1966   Вызывает Model.Pin()->SetViewRange(InRange)
```

<a id="sym-79813"></a>

## UE::MLDeformer::SMLDeformerTimeline::GetSpinboxDelta

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1970 · function

```
double UE::MLDeformer::SMLDeformerTimeline::GetSpinboxDelta() const
```

AST · строки 1970–1977

```
1972 Если (Model.IsValid())
1974   Возвращает FFrameRate(Model.Pin()->GetTickResolution(), 1).AsDecimal() * FFrameRate(FMath::RoundToInt(Model.Pin()->GetFrameRate()), 1).AsInterval()
1976 Возвращает 0.0
```

<a id="sym-79814"></a>

## UE::MLDeformer::SMLDeformerTimeline::SetPlayTime

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1979 · function

```
void UE::MLDeformer::SMLDeformerTimeline::SetPlayTime(double InFrameTime)
```

AST · строки 1979–1986

```
1981 Объявляет — const FFrameTime FrameTime((int)InFrameTime, 0.0f);
1982 Если (Model.IsValid())
1984   Вызывает Model.Pin()->SetScrubPosition(FrameTime, false)
```

<a id="sym-79815"></a>

## UE::MLDeformer::SMLDeformerTimeline::OnGenerateAnimListComboWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1988 · function

```
TSharedRef<SWidget> UE::MLDeformer::SMLDeformerTimeline::OnGenerateAnimListComboWidget(TSharedPtr<FMLDeformerTrainingInputAnimName> Item) const
```

AST · строки 1988–1992

```
1990 Возвращает SNew(STextBlock) .Text(FText::FromString(Item->Name))
```

<a id="sym-79816"></a>

## UE::MLDeformer::SMLDeformerTimeline::OnSelectTrainingAnim

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 1994 · function

```
void UE::MLDeformer::SMLDeformerTimeline::OnSelectTrainingAnim(TSharedPtr<FMLDeformerTrainingInputAnimName> Item,ESelectInfo::Type SelectInfo)
```

AST · строки 1994–2011

```
1996 Если (Item.IsValid())
1998   Записывает в SelectedTrainingAnimNameIndex значение TrainingAnimNames.Find(Item)
2000   Если (Model.IsValid())
2002     Объявляет — TSharedPtr<FMLDeformerEditorModel> EditorModel = Model.Pin();
2003     Вызывает EditorModel->SetActiveTrainingInputAnimIndex(Item->TrainingInputAnimIndex)
2004     Если (EditorModel->GetEditor())
2006       Вызывает EditorModel->GetEditor()->UpdateTimeSliderRange()
2008     Вызывает EditorModel->RequestTriggerInputAssetsChangedNextTick()
```

<a id="sym-79817"></a>

## UE::MLDeformer::SMLDeformerTimeline::OnDeletedTrainingInputAnim

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.cpp, строка 2013 · function

```
void UE::MLDeformer::SMLDeformerTimeline::OnDeletedTrainingInputAnim(int32 Index)
```

AST · строки 2013–2046

```
2015 Если (TrainingAnimNames.IsEmpty())
2017   Записывает в SelectedTrainingAnimNameIndex значение INDEX_NONE
2018   Завершает вызов без значения
2021 Объявляет — const int32 OldSelectedItemIndex = SelectedTrainingAnimNameIndex;
2022 Если (TrainingAnimNames[SelectedTrainingAnimNameIndex]->TrainingInputAnimIndex >= Index)
2025   Операция — SelectedTrainingAnimNameIndex--
2026   Если (SelectedTrainingAnimNameIndex < 0 && !TrainingAnimNames.IsEmpty())
2028     Записывает в SelectedTrainingAnimNameIndex значение 0
2031   Если (SelectedTrainingAnimNameIndex < 0)
2033     Записывает в SelectedTrainingAnimNameIndex значение INDEX_NONE
2036   Если (SelectedTrainingAnimNameIndex > TrainingAnimNames.Num() - 1)
2038     Записывает в SelectedTrainingAnimNameIndex значение TrainingAnimNames.Num() - 1
2042 Если (OldSelectedItemIndex != SelectedTrainingAnimNameIndex)
2044   Вызывает OnSelectTrainingAnim(TrainingAnimNames[SelectedTrainingAnimNameIndex], ESelectInfo::Type::Direct)
```

<a id="sym-79818"></a>

## UE::MLDeformer::SMLDeformerTimeline::SLATE_BEGIN_ARGS

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.h, строка 38 · function

```
UE::MLDeformer::SMLDeformerTimeline::SLATE_BEGIN_ARGS(SMLDeformerTimeline)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-79819"></a>

## UE::MLDeformer::SMLDeformerTimeline::Construct

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.h, строка 51 · prototype

```
void UE::MLDeformer::SMLDeformerTimeline::Construct(const FArguments & InArgs,FMLDeformerEditorToolkit * InEditor)
```

[Разбор связанной реализации](symbols-0080.md#sym-79784)

Комментарий исходника

```
Construct this widget.
@param InArgs The declaration data for this widget.
@param InModel The model for the anim timeline.
```

<a id="sym-79820"></a>

## UE::MLDeformer::SMLDeformerTimeline::OnMouseButtonUp

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.h, строка 54 · prototype

```
FReply UE::MLDeformer::SMLDeformerTimeline::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0080.md#sym-79796)

Комментарий исходника

```
SWidget interface.
```

<a id="sym-79821"></a>

## UE::MLDeformer::SMLDeformerTimeline::GetGridMetrics

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.h, строка 58 · prototype

```
bool UE::MLDeformer::SMLDeformerTimeline::GetGridMetrics(float PhysicalWidth,double & OutMajorInterval,int32 & OutMinorDivisions) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79806)

Комментарий исходника

```
Compute a major grid interval and number of minor divisions to display.
```

<a id="sym-79822"></a>

## UE::MLDeformer::SMLDeformerTimeline::GetTimeSliderController

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.h, строка 61 · prototype

```
TSharedPtr<ITimeSliderController> UE::MLDeformer::SMLDeformerTimeline::GetTimeSliderController() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79807)

Комментарий исходника

```
Get the time slider controller.
```

<a id="sym-79823"></a>

## UE::MLDeformer::SMLDeformerTimeline::SetModel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.h, строка 63 · prototype

```
void UE::MLDeformer::SMLDeformerTimeline::SetModel(TWeakPtr<FMLDeformerEditorModel> InModel)
```

[Разбор связанной реализации](symbols-0080.md#sym-79808)

<a id="sym-79824"></a>

## UE::MLDeformer::SMLDeformerTimeline::SetTrainingAnimNames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.h, строка 66 · prototype

```
void UE::MLDeformer::SMLDeformerTimeline::SetTrainingAnimNames(const TArray<TSharedPtr<FMLDeformerTrainingInputAnimName>> & Names)
```

[Разбор связанной реализации](symbols-0080.md#sym-79809)

Комментарий исходника

```
Set the list of names to show in the timeline animation list combobox.
```

<a id="sym-79825"></a>

## UE::MLDeformer::SMLDeformerTimeline::OnDeletedTrainingInputAnim

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.h, строка 68 · prototype

```
void UE::MLDeformer::SMLDeformerTimeline::OnDeletedTrainingInputAnim(int32 Index)
```

[Разбор связанной реализации](symbols-0080.md#sym-79817)

<a id="sym-79826"></a>

## UE::MLDeformer::SMLDeformerTimeline::UpdateTimeSliderArgs

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.h, строка 70 · prototype

```
void UE::MLDeformer::SMLDeformerTimeline::UpdateTimeSliderArgs(FTimeSliderArgs & TimeSliderArgs)
```

[Разбор связанной реализации](symbols-0080.md#sym-79780)

<a id="sym-79827"></a>

## UE::MLDeformer::SMLDeformerTimeline::GetColumnFillCoefficient

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.h, строка 76 · function

```
float UE::MLDeformer::SMLDeformerTimeline::GetColumnFillCoefficient(int32 ColumnIndex) const
```

Возвращает результат индексирования ColumnFillCoefficients значением ColumnIndex. Проверка допустимости индекса внутри оператора [] зависит от типа ColumnFillCoefficients.

AST · строки 76–76

```
76 Возвращает ColumnFillCoefficients[ColumnIndex]
```

<a id="sym-79828"></a>

## UE::MLDeformer::SMLDeformerTimeline::OnGenerateAnimListComboWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.h, строка 78 · prototype

```
TSharedRef<SWidget> UE::MLDeformer::SMLDeformerTimeline::OnGenerateAnimListComboWidget(TSharedPtr<FMLDeformerTrainingInputAnimName> Item) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79815)

<a id="sym-79829"></a>

## UE::MLDeformer::SMLDeformerTimeline::OnSelectTrainingAnim

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.h, строка 79 · prototype

```
void UE::MLDeformer::SMLDeformerTimeline::OnSelectTrainingAnim(TSharedPtr<FMLDeformerTrainingInputAnimName> Item,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0080.md#sym-79816)

<a id="sym-79830"></a>

## UE::MLDeformer::SMLDeformerTimeline::GetNumericTypeInterface

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.h, строка 82 · prototype

```
TSharedRef<INumericTypeInterface<double>> UE::MLDeformer::SMLDeformerTimeline::GetNumericTypeInterface() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79802)

Комментарий исходника

```
Get numeric Type interface for converting between frame numbers and display formats.
```

<a id="sym-79831"></a>

## UE::MLDeformer::SMLDeformerTimeline::OnColumnFillCoefficientChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.h, строка 85 · prototype

```
void UE::MLDeformer::SMLDeformerTimeline::OnColumnFillCoefficientChanged(float FillCoefficient,int32 ColumnIndex)
```

[Разбор связанной реализации](symbols-0080.md#sym-79810)

Комментарий исходника

```
Called when a column fill percentage is changed by a splitter slot.
```

<a id="sym-79832"></a>

## UE::MLDeformer::SMLDeformerTimeline::HandleScrubPositionChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.h, строка 88 · prototype

```
void UE::MLDeformer::SMLDeformerTimeline::HandleScrubPositionChanged(FFrameTime NewScrubPosition,bool bIsScrubbing,bool bEvaluate)
```

[Разбор связанной реализации](symbols-0080.md#sym-79811)

Комментарий исходника

```
Handles an additive layer key being set.
```

<a id="sym-79833"></a>

## UE::MLDeformer::SMLDeformerTimeline::HandleViewRangeChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.h, строка 89 · prototype

```
void UE::MLDeformer::SMLDeformerTimeline::HandleViewRangeChanged(TRange<double> InRange,EViewRangeInterpolation InInterpolation)
```

[Разбор связанной реализации](symbols-0080.md#sym-79812)

<a id="sym-79834"></a>

## UE::MLDeformer::SMLDeformerTimeline::GetSpinboxDelta

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.h, строка 91 · prototype

```
double UE::MLDeformer::SMLDeformerTimeline::GetSpinboxDelta() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79813)

<a id="sym-79835"></a>

## UE::MLDeformer::SMLDeformerTimeline::SetPlayTime

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.h, строка 92 · prototype

```
void UE::MLDeformer::SMLDeformerTimeline::SetPlayTime(double InFrameTime)
```

[Разбор связанной реализации](symbols-0080.md#sym-79814)

<a id="sym-79836"></a>

## UE::MLDeformer::SMLDeformerTimeline::SetDisplayFormat

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.h, строка 93 · prototype

```
void UE::MLDeformer::SMLDeformerTimeline::SetDisplayFormat(EFrameNumberDisplayFormats InFormat)
```

[Разбор связанной реализации](symbols-0080.md#sym-79804)

<a id="sym-79837"></a>

## UE::MLDeformer::SMLDeformerTimeline::IsDisplayFormatChecked

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/SMLDeformerTimeline.h, строка 94 · prototype

```
bool UE::MLDeformer::SMLDeformerTimeline::IsDisplayFormatChecked(EFrameNumberDisplayFormats InFormat) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79805)

<a id="sym-79838"></a>

## UE::MLDeformer::TrainingDataProcessor::FAnimCustomization::MakeInstance

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/AnimCustomization.cpp, строка 22 · function

```
TSharedRef<IPropertyTypeCustomization> UE::MLDeformer::TrainingDataProcessor::FAnimCustomization::MakeInstance()
```

AST · строки 22–25

```
24 Возвращает MakeShareable(new FAnimCustomization())
```

<a id="sym-79839"></a>

## UE::MLDeformer::TrainingDataProcessor::FAnimCustomization::CustomizeHeader

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/AnimCustomization.cpp, строка 27 · function

```
void UE::MLDeformer::TrainingDataProcessor::FAnimCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 27–73

```
30 Объявляет — const int32 AnimIndex = StructPropertyHandle->GetIndexInArray();
31 Вызывает check(AnimIndex != INDEX_NONE)
33 Записывает в PropertyUtilities значение StructCustomizationUtils.GetPropertyUtilities()
35 Объявляет — const UMLDeformerTrainingDataProcessorSettings& Settings = *FindSettings(StructPropertyHandle);
36 Объявляет — const FMLDeformerTrainingDataProcessorAnim& Anim = Settings.AnimList[AnimIndex];
38 Объявляет — int32 NumFramesInAnim = 0;
39 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
40 Объявляет — const FAssetData AssetData = AssetRegistryModule.Get().GetAssetByObjectPath(Anim.AnimSequence.ToSoftObjectPath());
41 Если (AssetData.IsValid())
43   Объявляет — const FAssetTagValueRef Tag = AssetData.TagsAndValues.FindTag(TEXT("Number Of Frames"));
44   Если (Tag.IsSet())
46     Записывает в NumFramesInAnim значение FCString::Atoi(*Tag.GetValue())
50 Операция — HeaderRow .NameContent() .VAlign(EVerticalAlignment::VAlign_Center) .HAlign(EHorizontalAlignment::HAlign_Left) [ SNew(STextBlock) .Text(FText::Format(LOCTEXT("HeaderTextFmt", "Animation #{0}"), AnimIndex)) .Font(StructCustomizationUtils.GetRegularFont()) .ColorAndOpacity(Anim.bEnabled ? FSlateColor::UseForeground() : FSlateColor::UseSubduedForeground()) ] .ValueContent() [ SNew(SHorizontalBox) // Required to work around a text alignment issue. Otherwise the text block will not center align. + SHorizontalBox::Slot() .VAlign(EVerticalAlignment::VAlign_Center) .HAlign(EHorizontalAlignment::HAlign_Left) [ SNew(STextBlock) .Text(FText::Format(LOCTEXT("HeaderTextValue", "{0} Frames"), NumFramesInAnim)) .Font(StructCustomizationUtils.GetRegularFont()) .ColorAndOpacity(Anim.bEnabled ? FSlateColor::UseForeground() : FSlateColor::UseSubduedForeground()) ] ]
```

<a id="sym-79840"></a>

## UE::MLDeformer::TrainingDataProcessor::FAnimCustomization::CustomizeChildren

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/AnimCustomization.cpp, строка 75 · function

```
void UE::MLDeformer::TrainingDataProcessor::FAnimCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 75–142

```
79 Объявляет — uint32 NumChildren;
80 Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
81 Объявляет — TMap<FName, TSharedPtr<IPropertyHandle>> PropertyHandles;
82 Вызывает PropertyHandles.Reserve(NumChildren)
83 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
85   Объявляет — TSharedRef<IPropertyHandle> ChildHandle = StructPropertyHandle->GetChildHandle(ChildIndex).ToSharedRef();
86   Объявляет — const FName PropertyName = ChildHandle->GetProperty()->GetFName();
87   Вызывает PropertyHandles.Add(PropertyName, ChildHandle)
90 Объявляет — const int32 AnimIndex = StructPropertyHandle->GetIndexInArray();
91 Вызывает check(AnimIndex != INDEX_NONE)
93 Объявляет — TSharedPtr<IPropertyHandle> AnimSequenceHandle = PropertyHandles.FindChecked(TEXT("AnimSequence"));
94 Объявляет — TSharedPtr<IPropertyHandle> EnabledHandle = PropertyHandles.FindChecked(TEXT("bEnabled"));
95 Вызывает check(AnimSequenceHandle.IsValid())
96 Вызывает check(EnabledHandle.IsValid())
98 Вызывает AnimSequenceHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FAnimCustomization::RefreshProperties))
99 Вызывает EnabledHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FAnimCustomization::RefreshProperties))
101 Объявляет — const UMLDeformerTrainingDataProcessorSettings& Settings = *FindSettings(StructPropertyHandle);
102 Объявляет — const FMLDeformerTrainingDataProcessorAnim& Anim = Settings.AnimList[AnimIndex];
105 Объявляет — IDetailPropertyRow& AnimRow = ChildBuilder.AddProperty(AnimSequenceHandle.ToSharedRef());
106 Вызывает AnimRow.EditCondition(Anim.bEnabled, nullptr)
107 Операция — AnimRow.CustomWidget() .NameContent() [ AnimRow.GetPropertyHandle()->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SObjectPropertyEntryBox) .PropertyHandle(AnimRow.GetPropertyHandle()) .AllowedClass(UAnimSequence::StaticClass()) .ObjectPath(Anim.AnimSequence.ToSoftObjectPath().ToString()) .ThumbnailPool(StructCustomizationUtils.GetThumbnailPool()) .OnShouldFilterAsset_Lambda([this, &Settings](const FAssetData& AssetData) { const USkeleton* Skeleton = Settings.FindSkeleton(); return (!Skeleton || !Skeleton->IsCompatibleForEditor(AssetData)); }) ]
126 Вызывает ChildBuilder.AddProperty(EnabledHandle.ToSharedRef())
129 Операция — ChildBuilder.AddCustomRow(FText::FromString("SkeletonMismatchWarning")) .Visibility(TAttribute<EVisibility>::CreateSP(this, &FAnimCustomization::GetAnimErrorVisibility, StructPropertyHandle, AnimIndex)) .WholeRowContent() [ SNew(SBox) .Padding(FMargin(0.0f, 4.0f)) [ SNew(SWarningOrErrorBox) .MessageStyle(EMessageStyle::Error) .Message(LOCTEXT("SkeletonMismatchWarningText", "The skeleton does not match the one used by the Skeletal Mesh of the ML Deformer model.")) ] ]
```

<a id="sym-79841"></a>

## UE::MLDeformer::TrainingDataProcessor::FAnimCustomization::CustomizeChildren::__anon64a4ce9a0102

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/AnimCustomization.cpp, строка 120 · function

```
UE::MLDeformer::TrainingDataProcessor::FAnimCustomization::CustomizeChildren::__anon64a4ce9a0102(const FAssetData& AssetData)
```

Лямбда AST · строки 120–123

```
119 Захват лямбды — [this, &Settings]
121 Объявляет — const USkeleton* Skeleton = Settings.FindSkeleton();
122 Возвращает (!Skeleton || !Skeleton->IsCompatibleForEditor(AssetData))
```

<a id="sym-79842"></a>

## UE::MLDeformer::TrainingDataProcessor::FAnimCustomization::GetAnimErrorVisibility

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/AnimCustomization.cpp, строка 144 · function

```
EVisibility UE::MLDeformer::TrainingDataProcessor::FAnimCustomization::GetAnimErrorVisibility(const TSharedRef<IPropertyHandle> StructPropertyHandle,int32 AnimIndex) const
```

AST · строки 144–155

```
146 Объявляет — const UMLDeformerTrainingDataProcessorSettings& Settings = *FindSettings(StructPropertyHandle);
147 Объявляет — const FMLDeformerTrainingDataProcessorAnim& Anim = Settings.AnimList[AnimIndex];
149 Объявляет — const USkeleton* Skeleton = Settings.FindSkeleton();
150 Если (Skeleton && Anim.AnimSequence.LoadSynchronous() && Anim.AnimSequence->GetSkeleton() != Skeleton)
152   Возвращает EVisibility::Visible
154 Возвращает EVisibility::Collapsed
```

<a id="sym-79843"></a>

## UE::MLDeformer::TrainingDataProcessor::FAnimCustomization::RefreshProperties

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/AnimCustomization.cpp, строка 157 · function

```
void UE::MLDeformer::TrainingDataProcessor::FAnimCustomization::RefreshProperties() const
```

AST · строки 157–163

```
159 Если (PropertyUtilities.IsValid())
161   Вызывает PropertyUtilities->ForceRefresh()
```

<a id="sym-79844"></a>

## UE::MLDeformer::TrainingDataProcessor::FAnimCustomization::FindSettings

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/AnimCustomization.cpp, строка 165 · function

```
UMLDeformerTrainingDataProcessorSettings * UE::MLDeformer::TrainingDataProcessor::FAnimCustomization::FindSettings(const TSharedRef<IPropertyHandle> & StructPropertyHandle)
```

AST · строки 165–172

```
167 Объявляет — TArray<UObject*> Objects;
168 Вызывает StructPropertyHandle->GetOuterObjects(Objects)
169 Объявляет — UObject* OwnerObject = !Objects.IsEmpty() ? Objects[0] : nullptr;
170 Объявляет — UMLDeformerTrainingDataProcessorSettings* Settings = Cast<UMLDeformerTrainingDataProcessorSettings>(OwnerObject);
171 Возвращает Settings
```

<a id="sym-79845"></a>

## UE::MLDeformer::TrainingDataProcessor::FBoneGroupsListCustomization::MakeInstance

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/BoneGroupsListCustomization.cpp, строка 17 · function

```
TSharedRef<IPropertyTypeCustomization> UE::MLDeformer::TrainingDataProcessor::FBoneGroupsListCustomization::MakeInstance()
```

AST · строки 17–20

```
19 Возвращает MakeShareable(new FBoneGroupsListCustomization())
```

<a id="sym-79846"></a>

## UE::MLDeformer::TrainingDataProcessor::FBoneGroupsListCustomization::CustomizeHeader

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/BoneGroupsListCustomization.cpp, строка 22 · function

```
void UE::MLDeformer::TrainingDataProcessor::FBoneGroupsListCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 22–49

```
25 Записывает в StructProperty значение StructPropertyHandle
26 Записывает в PropertyUtilities значение StructCustomizationUtils.GetPropertyUtilities()
30 Объявляет — TArray<UObject*> Objects;
31 Вызывает StructProperty->GetOuterObjects(Objects)
32 Объявляет — UObject* UndoObject = Objects.IsEmpty() ? nullptr : Objects[0];
34 Операция — HeaderRow .NameContent() .VAlign(EVerticalAlignment::VAlign_Center) .HAlign(EHorizontalAlignment::HAlign_Left) [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .HAlign(EHorizontalAlignment::HAlign_Fill) [ SNew(SBoneGroupsListWidget, PropertyUtilities->GetNotifyHook()) .Skeleton(FindSkeletonForProperty(StructProperty)) .UndoObject(UndoObject) .GetBoneGroups(this, &FBoneGroupsListCustomization::GetBoneGroups) ]
```

<a id="sym-79847"></a>

## UE::MLDeformer::TrainingDataProcessor::FBoneGroupsListCustomization::GetBoneGroups

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/BoneGroupsListCustomization.cpp, строка 51 · function

```
TArray<FMLDeformerTrainingDataProcessorBoneGroup> * UE::MLDeformer::TrainingDataProcessor::FBoneGroupsListCustomization::GetBoneGroups() const
```

AST · строки 51–62

```
53 Объявляет — TArray<void*> RawData;
54 Вызывает StructProperty->AccessRawData(RawData)
55 Если (!RawData.IsEmpty())
57   Объявляет — FMLDeformerTrainingDataProcessorBoneGroupsList* BoneGroupList = static_cast<FMLDeformerTrainingDataProcessorBoneGroupsList*>(RawData[0]);
58   Вызывает check(BoneGroupList)
59   Возвращает &BoneGroupList->Groups
61 Возвращает nullptr
```

<a id="sym-79848"></a>

## UE::MLDeformer::TrainingDataProcessor::FBoneListCustomization::MakeInstance

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/BoneListCustomization.cpp, строка 18 · function

```
TSharedRef<IPropertyTypeCustomization> UE::MLDeformer::TrainingDataProcessor::FBoneListCustomization::MakeInstance()
```

AST · строки 18–21

```
20 Возвращает MakeShareable(new FBoneListCustomization())
```

<a id="sym-79849"></a>

## UE::MLDeformer::TrainingDataProcessor::FBoneListCustomization::CustomizeHeader

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/BoneListCustomization.cpp, строка 23 · function

```
void UE::MLDeformer::TrainingDataProcessor::FBoneListCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 23–50

```
26 Записывает в StructProperty значение StructPropertyHandle
27 Записывает в PropertyUtilities значение StructCustomizationUtils.GetPropertyUtilities()
31 Объявляет — TArray<UObject*> Objects;
32 Вызывает StructProperty->GetOuterObjects(Objects)
33 Объявляет — UObject* UndoObject = Objects.IsEmpty() ? nullptr : Objects[0];
35 Операция — HeaderRow .NameContent() .VAlign(EVerticalAlignment::VAlign_Center) .HAlign(EHorizontalAlignment::HAlign_Left) [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .HAlign(EHorizontalAlignment::HAlign_Fill) [ SNew(SBoneListWidget, PropertyUtilities->GetNotifyHook()) .Skeleton(FindSkeletonForProperty(StructProperty)) .UndoObject(UndoObject) .GetBoneNames(this, &FBoneListCustomization::GetBoneNames) ]
```

<a id="sym-79850"></a>

## UE::MLDeformer::TrainingDataProcessor::FBoneListCustomization::GetBoneNames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/BoneListCustomization.cpp, строка 52 · function

```
TArray<FName> * UE::MLDeformer::TrainingDataProcessor::FBoneListCustomization::GetBoneNames() const
```

AST · строки 52–63

```
54 Объявляет — TArray<void*> RawData;
55 Вызывает StructProperty->AccessRawData(RawData)
56 Если (!RawData.IsEmpty())
58   Объявляет — FMLDeformerTrainingDataProcessorBoneList* BoneNames = static_cast<FMLDeformerTrainingDataProcessorBoneList*>(RawData[0]);
59   Вызывает check(BoneNames)
60   Возвращает &BoneNames->BoneNames
62 Возвращает nullptr
```

<a id="sym-79851"></a>

## UE::MLDeformer::TrainingDataProcessor::FBoneGroupsListWidgetCommands::FBoneGroupsListWidgetCommands

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneGroupsListWidget.cpp, строка 22 · function

```
UE::MLDeformer::TrainingDataProcessor::FBoneGroupsListWidgetCommands::FBoneGroupsListWidgetCommands()
```

AST · строки 22–29

```
23 Инициализирует — : TCommands<FBoneGroupsListWidgetCommands> ("Bone Groups", LOCTEXT("BoneGroupsCommandDesc", "Bone Groups"), NAME_None, FMLDeformerEditorStyle::Get().GetStyleSetName())
28 Пустое тело функции.
```

<a id="sym-79852"></a>

## UE::MLDeformer::TrainingDataProcessor::FBoneGroupsListWidgetCommands::RegisterCommands

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneGroupsListWidget.cpp, строка 31 · function

```
void UE::MLDeformer::TrainingDataProcessor::FBoneGroupsListWidgetCommands::RegisterCommands()
```

AST · строки 31–38

```
33 Вызывает UI_COMMAND(CreateGroup, "Create New Group", "Create a new bone group.", EUserInterfaceActionType::Button, FInputChord(EKeys::Insert))
34 Вызывает UI_COMMAND(DeleteSelectedItems, "Delete Selected Items", "Deletes the selected bones and/or groups.", EUserInterfaceActionType::Button, FInputChord(EKeys::Delete))
36 Вызывает UI_COMMAND(ClearGroups, "Clear All Groups", "Clears the entire list of bone groups.", EUserInterfaceActionType::Button, FInputChord())
37 Вызывает UI_COMMAND(AddBoneToGroup, "Add Bones To Group", "Add new bones to the group.", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-79853"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsTreeWidget::Construct

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneGroupsListWidget.cpp, строка 40 · function

```
void UE::MLDeformer::TrainingDataProcessor::SBoneGroupsTreeWidget::Construct(const FArguments & InArgs)
```

AST · строки 40–56

```
42 Записывает в BoneGroupsWidget значение InArgs._BoneGroupsWidget
44 Объявляет — STreeView<TSharedPtr<FBoneGroupTreeElement>>::FArguments SuperArgs;
45 Вызывает SuperArgs.TreeItemsSource(&RootElements)
46 Вызывает SuperArgs.SelectionMode(ESelectionMode::Multi)
47 Вызывает SuperArgs.OnGenerateRow(this, &SBoneGroupsTreeWidget::MakeTableRowWidget)
48 Вызывает SuperArgs.OnGetChildren_Static(&SBoneGroupsTreeWidget::HandleGetChildrenForTree)
49 Вызывает SuperArgs.OnContextMenuOpening(this, &SBoneGroupsTreeWidget::CreateContextMenuWidget)
50 Вызывает SuperArgs.HighlightParentNodesForSelection(false)
51 Вызывает SuperArgs.AllowInvisibleItemSelection(true)
53 Вызывает STreeView<TSharedPtr<FBoneGroupTreeElement>>::Construct(SuperArgs)
55 Вызывает RefreshTree()
```

<a id="sym-79854"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsTreeWidget::CreateContextMenuWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneGroupsListWidget.cpp, строка 58 · function

```
TSharedPtr<SWidget> UE::MLDeformer::TrainingDataProcessor::SBoneGroupsTreeWidget::CreateContextMenuWidget() const
```

AST · строки 58–83

```
60 Объявляет — const FBoneGroupsListWidgetCommands& Actions = FBoneGroupsListWidgetCommands::Get();
62 Объявляет — const TSharedPtr<FUICommandList> CommandList = BoneGroupsWidget.IsValid() ? BoneGroupsWidget.Pin()->GetCommandList() : TSharedPtr<FUICommandList>();
65 Объявляет — FMenuBuilder Menu(true, CommandList);
67 Объявляет — const TArray<TSharedPtr<FBoneGroupTreeElement>> CurSelectedItems = GetSelectedItems();
68 Вызывает Menu.BeginSection("BoneGroupActions", LOCTEXT("BoneGroupActionsHeading", "Bone Group Actions"))
70 Если (CurSelectedItems.Num() == 1 && CurSelectedItems[0]->IsGroup())
72   Вызывает Menu.AddMenuEntry(Actions.AddBoneToGroup)
75 Если (!CurSelectedItems.IsEmpty())
77   Вызывает Menu.AddMenuEntry(Actions.DeleteSelectedItems)
80 Вызывает Menu.EndSection()
82 Возвращает Menu.MakeWidget()
```

<a id="sym-79855"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsTreeWidget::GetNumSelectedGroups

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneGroupsListWidget.cpp, строка 85 · function

```
int32 UE::MLDeformer::TrainingDataProcessor::SBoneGroupsTreeWidget::GetNumSelectedGroups() const
```

AST · строки 85–96

```
87 Объявляет — int32 NumSelectedGroups = 0;
88 Перебор — for (const TSharedPtr<FBoneGroupTreeElement>& Item : SelectedItems)
90   Если (Item->IsGroup())
92     Операция — NumSelectedGroups++
95 Возвращает NumSelectedGroups
```

<a id="sym-79856"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsTreeWidget::AddElement

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneGroupsListWidget.cpp, строка 98 · function

```
void UE::MLDeformer::TrainingDataProcessor::SBoneGroupsTreeWidget::AddElement(const TSharedPtr<FBoneGroupTreeElement> & Element,const TSharedPtr<FBoneGroupTreeElement> & ParentElement)
```

AST · строки 98–109

```
100 Если (!ParentElement)
102   Вызывает RootElements.Add(Element)
104 Иначе
106   Вызывает ParentElement->Children.Add(Element)
107   Записывает в Element->ParentGroup значение ParentElement->AsWeak()
```

<a id="sym-79857"></a>

## UE::MLDeformer::TrainingDataProcessor::FBoneGroupTreeElement::MakeTreeRowWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneGroupsListWidget.cpp, строка 111 · function

```
TSharedRef<ITableRow> UE::MLDeformer::TrainingDataProcessor::FBoneGroupTreeElement::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,const TSharedRef<FBoneGroupTreeElement> & InTreeElement,const TSharedPtr<SBoneGroupsTreeWidget> & InTreeWidget)
```

Возвращает результат SNew с аргументами SBoneGroupTreeRowWidget, InOwnerTable, InTreeElement, InTreeWidget. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–116

```
115 Возвращает SNew(SBoneGroupTreeRowWidget, InOwnerTable, InTreeElement, InTreeWidget)
```

<a id="sym-79858"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsTreeWidget::MakeTableRowWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneGroupsListWidget.cpp, строка 118 · function

```
TSharedRef<ITableRow> UE::MLDeformer::TrainingDataProcessor::SBoneGroupsTreeWidget::MakeTableRowWidget(TSharedPtr<FBoneGroupTreeElement> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 118–122

```
121 Возвращает InItem->MakeTreeRowWidget(OwnerTable, InItem.ToSharedRef(), SharedThis(this))
```

<a id="sym-79859"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsTreeWidget::HandleGetChildrenForTree

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneGroupsListWidget.cpp, строка 124 · function

```
void UE::MLDeformer::TrainingDataProcessor::SBoneGroupsTreeWidget::HandleGetChildrenForTree(TSharedPtr<FBoneGroupTreeElement> InItem,TArray<TSharedPtr<FBoneGroupTreeElement>> & OutChildren)
```

AST · строки 124–128

```
127 Записывает в OutChildren значение InItem.Get()->Children
```

<a id="sym-79860"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsTreeWidget::UpdateTreeElements

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneGroupsListWidget.cpp, строка 130 · function

```
void UE::MLDeformer::TrainingDataProcessor::SBoneGroupsTreeWidget::UpdateTreeElements()
```

AST · строки 130–228

```
132 Вызывает RootElements.Reset()
133 Если (!BoneGroupsWidget.IsValid())
135   Завершает вызов без значения
138 Объявляет — const FLinearColor ErrorColor = FMLDeformerEditorStyle::Get().GetColor("MLDeformer.InputsWidget.ErrorColor");
140 Объявляет — const TSharedPtr<UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget> GroupWidget = BoneGroupsWidget.Pin();
141 Объявляет — TArray<FMLDeformerTrainingDataProcessorBoneGroup>* BoneGroups = GroupWidget->GetBoneGroupsValues();
142 Если (!BoneGroups)
144   Завершает вызов без значения
147 Объявляет — TWeakObjectPtr<USkeleton> Skeleton = GroupWidget->GetSkeleton();
148 Если (!Skeleton.IsValid())
150   Завершает вызов без значения
153 Объявляет — const TStrongObjectPtr<USkeleton> StrongSkeleton = Skeleton.Pin();
154 Объявляет — const FReferenceSkeleton& RefSkeleton = StrongSkeleton->GetReferenceSkeleton();
156 Объявляет — const FString& FilterText = GroupWidget->GetFilterText();
158 Объявляет — const int32 NumGroups = BoneGroups->Num();
159 Цикл — for (int32 BoneGroupIndex = 0; BoneGroupIndex < NumGroups; ++BoneGroupIndex)
161   Объявляет — const FMLDeformerTrainingDataProcessorBoneGroup& BoneGroup = (*BoneGroups)[BoneGroupIndex];
163   Объявляет — bool bGroupHasVisibleBones = false;
164   Если (!FilterText.IsEmpty())
166     Перебор — for (const FName BoneName : BoneGroup.BoneNames)
168       Если (BoneName.ToString().Contains(FilterText))
170         Записывает в bGroupHasVisibleBones значение true
171         Выходит из ближайшего цикла или switch — break;
175   Иначе
177     Записывает в bGroupHasVisibleBones значение true
180   Если (!bGroupHasVisibleBones)
182     Переходит к следующей итерации — continue;
185   Объявляет — bool bGroupHasError = false;
186   Перебор — for (const FName BoneName : BoneGroup.BoneNames)
188     Если (BoneName.IsNone() || RefSkeleton.FindBoneIndex(BoneName) == INDEX_NONE)
190       Записывает в bGroupHasError значение true
191       Выходит из ближайшего цикла или switch — break;
196   Объявляет — TSharedPtr<FBoneGroupTreeElement> GroupElement = MakeShared<FBoneGroupTreeElement>();
197   Записывает в GroupElement->Name значение BoneGroup.GroupName
198   Записывает в GroupElement->TextColor значение bGroupHasError ? FSlateColor(ErrorColor) : FSlateColor::UseForeground()
199   Записывает в GroupElement->GroupIndex значение BoneGroupIndex
200   Вызывает AddElement(GroupElement, nullptr)
201   Вызывает SetItemExpansion(GroupElement, true)
204   Цикл — for (int32 BoneIndex = 0; BoneIndex < BoneGroup.BoneNames.Num(); ++BoneIndex)
206     Объявляет — const FName BoneName = BoneGroup.BoneNames[BoneIndex];
207     Если (!FilterText.IsEmpty() && !BoneName.ToString().Contains(FilterText))
209       Переходит к следующей итерации — continue;
212     Объявляет — const bool bBoneHasError = (BoneName.IsNone() || RefSkeleton.FindBoneIndex(BoneName) == INDEX_NONE);
214     Объявляет — TSharedPtr<FBoneGroupTreeElement> ItemElement = MakeShared<FBoneGroupTreeElement>();
215     Записывает в ItemElement->Name значение BoneName.ToString()
216     Записывает в ItemElement->TextColor значение bBoneHasError ? FSlateColor(ErrorColor) : FSlateColor::UseForeground()
217     Записывает в ItemElement->GroupBoneIndex значение BoneIndex
218     Вызывает AddElement(ItemElement, GroupElement)
220     Обновляет bGroupHasError операцией |= с bBoneHasError
223   Если (bGroupHasError)
225     Записывает в GroupElement->TextColor значение FSlateColor(ErrorColor)
```

<a id="sym-79861"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsTreeWidget::OnKeyDown

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneGroupsListWidget.cpp, строка 230 · function

```
FReply UE::MLDeformer::TrainingDataProcessor::SBoneGroupsTreeWidget::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 230–239

```
232 Объявляет — TSharedPtr<FUICommandList> CommandList = BoneGroupsWidget.IsValid() ? BoneGroupsWidget.Pin()->GetCommandList() : TSharedPtr<FUICommandList>();
233 Если (CommandList.IsValid() && CommandList->ProcessCommandBindings(InKeyEvent))
235   Возвращает FReply::Handled()
238 Возвращает STreeView<TSharedPtr<FBoneGroupTreeElement>>::OnKeyDown(InGeometry, InKeyEvent)
```

<a id="sym-79862"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsTreeWidget::RefreshTree

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneGroupsListWidget.cpp, строка 241 · function

```
void UE::MLDeformer::TrainingDataProcessor::SBoneGroupsTreeWidget::RefreshTree()
```

AST · строки 241–245

```
243 Вызывает UpdateTreeElements()
244 Вызывает RequestTreeRefresh()
```

<a id="sym-79863"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsTreeWidget::CreateContextWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneGroupsListWidget.cpp, строка 247 · function

```
TSharedPtr<SWidget> UE::MLDeformer::TrainingDataProcessor::SBoneGroupsTreeWidget::CreateContextWidget()
```

AST · строки 247–250

```
249 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-79864"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupTreeRowWidget::Construct

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneGroupsListWidget.cpp, строка 252 · function

```
void UE::MLDeformer::TrainingDataProcessor::SBoneGroupTreeRowWidget::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTable,const TSharedRef<FBoneGroupTreeElement> & InTreeElement,const TSharedPtr<SBoneGroupsTreeWidget> & InTreeView)
```

AST · строки 252–281

```
257 Записывает в WeakTreeElement значение InTreeElement
258 Вызывает STableRow<TSharedPtr<FBoneGroupTreeElement>>::Construct ( STableRow<TSharedPtr<FBoneGroupTreeElement>>::FArguments() .ShowWires(true) .Content() [ SNew(STextBlock) .Text(this, &SBoneGroupTreeRowWidget::GetName) .Font_Lambda([this, &InTreeElement]() { if (WeakTreeElement.IsValid() && WeakTreeElement.Pin()->IsGroup()) { return FAppStyle::GetFontStyle("BoldFont"); } return FAppStyle::GetFontStyle("NormalFont"); }) .ColorAndOpacity_Lambda([this]() { return WeakTreeElement.IsValid() ? WeakTreeElement.Pin()->TextColor : FSlateColor::UseForeground(); }) ], OwnerTable )
```

<a id="sym-79865"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupTreeRowWidget::Construct::__anonbb3dd4930102

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneGroupsListWidget.cpp, строка 267 · function

```
UE::MLDeformer::TrainingDataProcessor::SBoneGroupTreeRowWidget::Construct::__anonbb3dd4930102()
```

Лямбда AST · строки 267–273

```
266 Захват лямбды — [this, &InTreeElement]
268 Если (WeakTreeElement.IsValid() && WeakTreeElement.Pin()->IsGroup())
270   Возвращает FAppStyle::GetFontStyle("BoldFont")
272 Возвращает FAppStyle::GetFontStyle("NormalFont")
```

<a id="sym-79866"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupTreeRowWidget::Construct::__anonbb3dd4930202

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneGroupsListWidget.cpp, строка 275 · function

```
UE::MLDeformer::TrainingDataProcessor::SBoneGroupTreeRowWidget::Construct::__anonbb3dd4930202()
```

Лямбда AST · строки 275–277

```
274 Захват лямбды — [this]
276 Возвращает WeakTreeElement.IsValid() ? WeakTreeElement.Pin()->TextColor : FSlateColor::UseForeground()
```

<a id="sym-79867"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupTreeRowWidget::GetName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneGroupsListWidget.cpp, строка 283 · function

```
FText UE::MLDeformer::TrainingDataProcessor::SBoneGroupTreeRowWidget::GetName() const
```

AST · строки 283–290

```
285 Если (WeakTreeElement.IsValid())
287   Возвращает FText::FromString(WeakTreeElement.Pin()->Name)
289 Возвращает FText()
```

<a id="sym-79868"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsTreeWidget::Refresh

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneGroupsListWidget.cpp, строка 292 · function

```
void UE::MLDeformer::TrainingDataProcessor::SBoneGroupsTreeWidget::Refresh()
```

Передаёт управление RefreshTree без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 292–295

```
294 Вызывает RefreshTree()
```

<a id="sym-79869"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsTreeWidget::GetRootElements

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneGroupsListWidget.cpp, строка 297 · function

```
const TArray<TSharedPtr<FBoneGroupTreeElement>> & UE::MLDeformer::TrainingDataProcessor::SBoneGroupsTreeWidget::GetRootElements() const
```

Границы Ctags · строки 297–300

```
299 Возвращает RootElements
```

<a id="sym-79870"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::~SBoneGroupsListWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneGroupsListWidget.cpp, строка 305 · function

```
UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::~SBoneGroupsListWidget()
```

Передаёт управление GEditor->UnregisterForUndo с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 305–308

```
307 Вызывает GEditor->UnregisterForUndo(this)
```

<a id="sym-79871"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::Construct

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneGroupsListWidget.cpp, строка 310 · function

```
void UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::Construct(const FArguments & InArgs,FNotifyHook * InNotifyHook)
```

AST · строки 310–407

```
312 Записывает в Skeleton значение InArgs._Skeleton
313 Записывает в UndoObject значение InArgs._UndoObject
314 Записывает в GetBoneGroups значение InArgs._GetBoneGroups
315 Записывает в NotifyHook значение InNotifyHook
317 Объявляет — FString ErrorMessage;
318 Если (!Skeleton.IsValid())
320   Обновляет ErrorMessage операцией += с LOCTEXT("SkeletonErrorMessage", "Please pass a Skeleton to your SBoneGroupsListWidget.\n").ToString()
323 Если (!GetBoneGroups.IsBound())
325   Обновляет ErrorMessage операцией += с LOCTEXT("GetBoneGroupsMessage", "GetBoneGroups has not been bound in your SBoneGroupsListWidget.\n").ToString()
328 Если (!ErrorMessage.IsEmpty())
330   Операция — ChildSlot [ SNew(STextBlock) .Text(FText::FromString(ErrorMessage)) .AutoWrapText(true) .ColorAndOpacity(FLinearColor(1.0f, 1.0f, 0.0f)) ]
338 Иначе
340   Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(FMargin(0.0f, 4.0f, 0.0f, 2.0f)) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(SSearchBox) .HintText(LOCTEXT("BoneGroupsSearchBoxHint", "Search")) .OnTextChanged(this, &SBoneGroupsListWidget::OnFilterTextChanged) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(1.0f, 1.0f) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("AddButtonToolTip", "Create and add a new bone group.")) .OnClicked(this, &SBoneGroupsListWidget::OnAddButtonClicked) .ContentPadding(FMargin(0)) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.PlusCircle")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(1.0f, 1.0f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("ClearButtonToolTip", "Clear all bone groups.")) .OnClicked(this, &SBoneGroupsListWidget::OnClearButtonClicked) .ContentPadding(FMargin(0)) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Delete")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] + SVerticalBox::Slot() .MinHeight(100.0f) .MaxHeight(300.0f) .Padding(FMargin(0.0f, 0.0f, 4.0f, 4.0f)) [ SAssignNew(TreeWidget, SBoneGroupsTreeWidget) .BoneGroupsWidget(SharedThis(this)) ] ]
401   Записывает в CommandList значение MakeShared<FUICommandList>()
402   Вызывает BindCommands(CommandList)
403   Вызывает RefreshTree()
406 Вызывает GEditor->RegisterForUndo(this)
```

<a id="sym-79872"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::BindCommands

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneGroupsListWidget.cpp, строка 409 · function

```
void UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::BindCommands(const TSharedPtr<FUICommandList> & InCommandList)
```

AST · строки 409–416

```
411 Объявляет — const FBoneGroupsListWidgetCommands& GroupCommands = FBoneGroupsListWidgetCommands::Get();
412 Вызывает InCommandList->MapAction(GroupCommands.CreateGroup, FExecuteAction::CreateSP(this, &SBoneGroupsListWidget::OnCreateBoneGroup))
413 Вызывает InCommandList->MapAction(GroupCommands.DeleteSelectedItems, FExecuteAction::CreateSP(this, &SBoneGroupsListWidget::OnDeleteSelectedItems))
414 Вызывает InCommandList->MapAction(GroupCommands.ClearGroups, FExecuteAction::CreateSP(this, &SBoneGroupsListWidget::OnClearBoneGroups))
415 Вызывает InCommandList->MapAction(GroupCommands.AddBoneToGroup, FExecuteAction::CreateSP(this, &SBoneGroupsListWidget::OnAddBoneToGroup))
```

<a id="sym-79873"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::OnFilterTextChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneGroupsListWidget.cpp, строка 418 · function

```
void UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::OnFilterTextChanged(const FText & InFilterText)
```

AST · строки 418–422

```
420 Записывает в FilterText значение InFilterText.ToString()
421 Вызывает RefreshTree()
```

<a id="sym-79874"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::RefreshTree

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneGroupsListWidget.cpp, строка 424 · function

```
void UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::RefreshTree() const
```

AST · строки 424–430

```
426 Если (TreeWidget.IsValid())
428   Вызывает TreeWidget->RefreshTree()
```

<a id="sym-79875"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::OnCreateBoneGroup

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneGroupsListWidget.cpp, строка 432 · function

```
void UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::OnCreateBoneGroup() const
```

AST · строки 432–497

```
434 Если (!Skeleton.IsValid())
436   Завершает вызов без значения
439 Объявляет — TArray<FMLDeformerTrainingDataProcessorBoneGroup>* BoneGroups = GetBoneGroupsValues();
440 Если (!BoneGroups)
442   Завершает вызов без значения
445 Объявляет — const TStrongObjectPtr<USkeleton> StrongSkeleton = Skeleton.Pin();
446 Объявляет — const FReferenceSkeleton& RefSkeleton = StrongSkeleton->GetReferenceSkeleton();
450 Объявляет — TArray<FName> AllowedBones = RefSkeleton.GetRawRefBoneNames();
451 Перебор — for (const FMLDeformerTrainingDataProcessorBoneGroup& BoneGroup : *BoneGroups)
453   Перебор — for (const FName BoneName : BoneGroup.BoneNames)
455     Вызывает AllowedBones.Remove(BoneName)
459 Объявляет — const TSharedPtr<SMLDeformerBonePickerDialog> Dialog = SNew(SMLDeformerBonePickerDialog) .RefSkeleton(&RefSkeleton) .AllowMultiSelect(true) .IncludeList(AllowedBones);
465 Вызывает Dialog->ShowModal()
467 Объявляет — const TArray<FName>& BoneNames = Dialog->GetPickedBoneNames();
468 Если (BoneNames.IsEmpty())
470   Завершает вызов без значения
473 Объявляет — TStrongObjectPtr<UObject> StrongUndoObject = UndoObject.Pin();
474 Вызывает check(StrongUndoObject)
476 Объявляет — FScopedTransaction Transaction(TEXT("SBoneGroupsListWidget"), LOCTEXT("CreateBoneGroupText", "Create Bone Group"), StrongUndoObject.Get());
477 Вызывает StrongUndoObject->Modify()
479 Вызывает BoneGroups->AddDefaulted()
480 Объявляет — FMLDeformerTrainingDataProcessorBoneGroup& BoneGroup = BoneGroups->Last();
481 Записывает в BoneGroup.GroupName значение TEXT("Bone Group")
482 Перебор — for (const FName BoneName : BoneNames)
484   Вызывает BoneGroup.BoneNames.AddUnique(BoneName)
487 Вызывает RefreshTree()
490 Если (NotifyHook)
492   Объявляет — FProperty* GroupsProperty = FindFieldChecked<FProperty>(FMLDeformerTrainingDataProcessorBoneGroupsList::StaticStruct(), GET_MEMBER_NAME_CHECKED(FMLDeformerTrainingDataProcessorBoneGroupsList, Groups));
494   Объявляет — FPropertyChangedEvent GroupsEvent(GroupsProperty, EPropertyChangeType::ArrayAdd);
495   Вызывает NotifyHook->NotifyPostChange(GroupsEvent, GroupsProperty)
```

<a id="sym-79876"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::OnDeleteSelectedItems

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneGroupsListWidget.cpp, строка 499 · function

```
void UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::OnDeleteSelectedItems() const
```

AST · строки 499–581

```
501 Объявляет — TArray<FMLDeformerTrainingDataProcessorBoneGroup>* BoneGroups = GetBoneGroupsValues();
502 Если (!BoneGroups)
504   Завершает вызов без значения
507 Объявляет — TStrongObjectPtr<UObject> StrongUndoObject = UndoObject.Pin();
508 Вызывает check(StrongUndoObject)
510 Объявляет — const TArray<TSharedPtr<FBoneGroupTreeElement>> CurSelectedItems = TreeWidget->GetSelectedItems();
512 Объявляет — TArray<int32> GroupsToRemove;
513 Объявляет — TArray<TSharedPtr<FBoneGroupTreeElement>> SelectedGroups;
514 Объявляет — TArray<TSharedPtr<FBoneGroupTreeElement>> SelectedBones;
517 Перебор — for (const TSharedPtr<FBoneGroupTreeElement>& SelectedItem : CurSelectedItems)
519   Если (SelectedItem->IsGroup())
521     Вызывает SelectedGroups.Add(SelectedItem)
522     Вызывает GroupsToRemove.Add(SelectedItem->GroupIndex)
524   Иначе
526     Вызывает SelectedBones.Add(SelectedItem)
530 Объявляет — FScopedTransaction Transaction(TEXT("SBoneGroupsListWidget"), LOCTEXT("RemoveBoneGroupItemsText", "Remove Bones from Group"), StrongUndoObject.Get());
532 Вызывает StrongUndoObject->Modify()
535 Если (!SelectedBones.IsEmpty())
537   Перебор — for (const TSharedPtr<FBoneGroupTreeElement>& BoneItem : SelectedBones)
539     Если (BoneItem.IsValid() && BoneItem->ParentGroup.IsValid())
541       Объявляет — const TSharedPtr<FBoneGroupTreeElement>& ParentGroup = BoneItem->ParentGroup.Pin();
542       Объявляет — FMLDeformerTrainingDataProcessorBoneGroup& ParentBoneGroup = (*BoneGroups)[ParentGroup->GroupIndex];
543       Вызывает ParentBoneGroup.BoneNames.Remove(FName(BoneItem->Name))
548   Если (NotifyHook)
550     Объявляет — FProperty* BoneNamesProperty = FindFieldChecked<FProperty>(FMLDeformerTrainingDataProcessorBoneGroup::StaticStruct(), GET_MEMBER_NAME_CHECKED( FMLDeformerTrainingDataProcessorBoneGroup, BoneNames));
553     Объявляет — const FPropertyChangedEvent BoneNamesEvent(BoneNamesProperty, EPropertyChangeType::ArrayRemove);
554     Вызывает NotifyHook->NotifyPostChange(BoneNamesEvent, BoneNamesProperty)
559 Если (!GroupsToRemove.IsEmpty())
561   Вызывает GroupsToRemove.Sort([](const int32& A, const int32& B) { return A > B; })
564   Перебор — for (const int32 Index : GroupsToRemove)
566     Вызывает BoneGroups->RemoveAt(Index)
570   Если (NotifyHook)
572     Объявляет — FProperty* GroupsProperty = FindFieldChecked<FProperty>(FMLDeformerTrainingDataProcessorBoneGroupsList::StaticStruct(), GET_MEMBER_NAME_CHECKED( FMLDeformerTrainingDataProcessorBoneGroupsList, Groups));
575     Объявляет — const FPropertyChangedEvent GroupsEvent(GroupsProperty, EPropertyChangeType::ArrayRemove);
576     Вызывает NotifyHook->NotifyPostChange(GroupsEvent, GroupsProperty)
580 Вызывает RefreshTree()
```

<a id="sym-79877"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::OnDeleteSelectedItems::__anonbb3dd4930302

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneGroupsListWidget.cpp, строка 561 · function

```
UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::OnDeleteSelectedItems::__anonbb3dd4930302(const int32& A, const int32& B)
```

Лямбда AST · строки 561–561

```
561 Захват лямбды — []
561 Возвращает A > B
```

<a id="sym-79878"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::OnClearBoneGroups

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneGroupsListWidget.cpp, строка 583 · function

```
void UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::OnClearBoneGroups() const
```

AST · строки 583–607

```
585 Объявляет — const TStrongObjectPtr<UObject> StrongUndoObject = UndoObject.Pin();
586 Вызывает check(StrongUndoObject)
588 Объявляет — FScopedTransaction Transaction(LOCTEXT("ClearBoneGroupItemsText", "Clear Bone Groups"));
589 Вызывает StrongUndoObject->Modify()
591 Объявляет — TArray<FMLDeformerTrainingDataProcessorBoneGroup>* BoneGroups = GetBoneGroupsValues();
592 Если (BoneGroups)
594   Вызывает BoneGroups->Empty()
595   Вызывает RefreshTree()
598   Если (NotifyHook)
600     Объявляет — FProperty* GroupsProperty = FindFieldChecked<FProperty>( FMLDeformerTrainingDataProcessorBoneGroupsList::StaticStruct(), GET_MEMBER_NAME_CHECKED(FMLDeformerTrainingDataProcessorBoneGroupsList, Groups));
603     Объявляет — const FPropertyChangedEvent GroupsEvent(GroupsProperty, EPropertyChangeType::ArrayClear);
604     Вызывает NotifyHook->NotifyPostChange(GroupsEvent, GroupsProperty)
```

<a id="sym-79879"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::OnAddBoneToGroup

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneGroupsListWidget.cpp, строка 609 · function

```
void UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::OnAddBoneToGroup() const
```

AST · строки 609–671

```
611 Если (!Skeleton.IsValid() || !TreeWidget.IsValid())
613   Завершает вызов без значения
616 Объявляет — const TStrongObjectPtr<USkeleton> StrongSkeleton = Skeleton.Pin();
617 Объявляет — const FReferenceSkeleton& RefSkeleton = StrongSkeleton->GetReferenceSkeleton();
619 Объявляет — const TStrongObjectPtr<UObject> StrongUndoObject = UndoObject.Pin();
620 Вызывает check(StrongUndoObject)
623 Вызывает check(TreeWidget->GetSelectedItems().Num() == 1)
624 Объявляет — const int32 GroupIndex = TreeWidget->GetSelectedItems()[0]->GroupIndex;
625 Вызывает check(GroupIndex != INDEX_NONE)
627 Объявляет — TArray<FMLDeformerTrainingDataProcessorBoneGroup>* BoneGroups = GetBoneGroupsValues();
628 Объявляет — FMLDeformerTrainingDataProcessorBoneGroup& BoneGroup = (*BoneGroups)[GroupIndex];
631 Объявляет — TArray<FName> HighlightedBones;
632 Вызывает HighlightedBones.Reserve(BoneGroup.BoneNames.Num())
633 Перебор — for (const FName BoneName : BoneGroup.BoneNames)
635   Вызывает HighlightedBones.Add(BoneName)
638 Объявляет — const FLinearColor HighlightColor = FMLDeformerEditorStyle::Get().GetColor("MLDeformer.InputsWidget.HighlightColor");
639 Объявляет — const TSharedPtr<SMLDeformerBonePickerDialog> Dialog = SNew(SMLDeformerBonePickerDialog) .RefSkeleton(&RefSkeleton) .AllowMultiSelect(true) .HighlightBoneNames(HighlightedBones) .HighlightBoneNamesColor(HighlightColor);
646 Вызывает Dialog->ShowModal()
648 Объявляет — const TArray<FName>& BoneNames = Dialog->GetPickedBoneNames();
649 Если (!BoneNames.IsEmpty())
651   Объявляет — FScopedTransaction Transaction(LOCTEXT("AddBoneGroupItemsText", "Add Bones To Group"));
652   Вызывает StrongUndoObject->Modify()
654   Перебор — for (const FName BoneName : BoneNames)
656     Вызывает BoneGroup.BoneNames.AddUnique(BoneName)
659   Вызывает RefreshTree()
662   Если (NotifyHook)
664     Объявляет — FProperty* BoneNamesProperty = FindFieldChecked<FProperty>(FMLDeformerTrainingDataProcessorBoneGroup::StaticStruct(), GET_MEMBER_NAME_CHECKED( FMLDeformerTrainingDataProcessorBoneGroup, BoneNames));
667     Объявляет — const FPropertyChangedEvent BoneNamesEvent(BoneNamesProperty, EPropertyChangeType::ValueSet);
668     Вызывает NotifyHook->NotifyPostChange(BoneNamesEvent, BoneNamesProperty)
```

<a id="sym-79880"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::OnAddButtonClicked

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneGroupsListWidget.cpp, строка 673 · function

```
FReply UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::OnAddButtonClicked() const
```

AST · строки 673–677

```
675 Вызывает OnCreateBoneGroup()
676 Возвращает FReply::Handled()
```

<a id="sym-79881"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::OnClearButtonClicked

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneGroupsListWidget.cpp, строка 679 · function

```
FReply UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::OnClearButtonClicked() const
```

AST · строки 679–683

```
681 Вызывает OnClearBoneGroups()
682 Возвращает FReply::Handled()
```

<a id="sym-79882"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::GetTreeWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneGroupsListWidget.cpp, строка 685 · function

```
TSharedPtr<SBoneGroupsTreeWidget> UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::GetTreeWidget() const
```

AST · строки 685–688

```
687 Возвращает TreeWidget
```

<a id="sym-79883"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::GetCommandList

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneGroupsListWidget.cpp, строка 690 · function

```
TSharedPtr<FUICommandList> UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::GetCommandList() const
```

AST · строки 690–693

```
692 Возвращает CommandList
```

<a id="sym-79884"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::GetBoneGroupsValues

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneGroupsListWidget.cpp, строка 695 · function

```
TArray<FMLDeformerTrainingDataProcessorBoneGroup> * UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::GetBoneGroupsValues() const
```

AST · строки 695–699

```
697 Вызывает check(GetBoneGroups.IsBound())
698 Возвращает GetBoneGroups.Execute()
```

<a id="sym-79885"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::GetSkeleton

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneGroupsListWidget.cpp, строка 701 · function

```
TWeakObjectPtr<USkeleton> UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::GetSkeleton() const
```

AST · строки 701–704

```
703 Возвращает Skeleton
```

<a id="sym-79886"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::PostUndo

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneGroupsListWidget.cpp, строка 706 · function

```
void UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::PostUndo(bool bSuccess)
```

Передаёт управление RefreshTree без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 706–709

```
708 Вызывает RefreshTree()
```

<a id="sym-79887"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::PostRedo

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneGroupsListWidget.cpp, строка 711 · function

```
void UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::PostRedo(bool bSuccess)
```

Передаёт управление RefreshTree без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 711–714

```
713 Вызывает RefreshTree()
```

<a id="sym-79888"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::GetFilterText

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneGroupsListWidget.cpp, строка 716 · function

```
const FString & UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::GetFilterText() const
```

Границы Ctags · строки 716–719

```
718 Возвращает FilterText
```

<a id="sym-79889"></a>

## UE::MLDeformer::TrainingDataProcessor::FBoneTreeWidgetElement::MakeTreeRowWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneListWidget.cpp, строка 19 · function

```
TSharedRef<ITableRow> UE::MLDeformer::TrainingDataProcessor::FBoneTreeWidgetElement::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,TSharedRef<FBoneTreeWidgetElement> InTreeElement,TSharedPtr<SBoneTreeWidget> InTreeWidget)
```

Возвращает результат SNew с аргументами SBoneTreeRowWidget, InOwnerTable, InTreeElement, InTreeWidget. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–24

```
23 Возвращает SNew(SBoneTreeRowWidget, InOwnerTable, InTreeElement, InTreeWidget)
```

<a id="sym-79890"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneTreeWidget::Construct

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneListWidget.cpp, строка 26 · function

```
void UE::MLDeformer::TrainingDataProcessor::SBoneTreeWidget::Construct(const FArguments & InArgs)
```

AST · строки 26–39

```
28 Записывает в BoneListWidget значение InArgs._BoneListWidget
30 Объявляет — STreeView<TSharedPtr<FBoneTreeWidgetElement>>::FArguments SuperArgs;
31 Вызывает SuperArgs.TreeItemsSource(&RootElements)
32 Вызывает SuperArgs.SelectionMode(ESelectionMode::Multi)
33 Вызывает SuperArgs.OnGenerateRow(this, &SBoneTreeWidget::MakeTableRowWidget)
34 Вызывает SuperArgs.OnGetChildren_Static(&SBoneTreeWidget::HandleGetChildrenForTree)
35 Вызывает SuperArgs.OnContextMenuOpening(this, &SBoneTreeWidget::OnContextMenuOpening)
36 Вызывает SuperArgs.AllowInvisibleItemSelection(true)
38 Вызывает STreeView<TSharedPtr<FBoneTreeWidgetElement>>::Construct(SuperArgs)
```

<a id="sym-79891"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneTreeWidget::OnContextMenuOpening

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneListWidget.cpp, строка 41 · function

```
TSharedPtr<SWidget> UE::MLDeformer::TrainingDataProcessor::SBoneTreeWidget::OnContextMenuOpening() const
```

AST · строки 41–63

```
43 Объявляет — const FBoneListWidgetCommands& Actions = FBoneListWidgetCommands::Get();
44 Объявляет — TSharedPtr<FUICommandList> CommandList = BoneListWidget.IsValid() ? BoneListWidget.Pin()->GetCommandList() : TSharedPtr<FUICommandList>();
45 Объявляет — FMenuBuilder Menu(true, CommandList);
46 Вызывает Menu.BeginSection("BoneActions", LOCTEXT("BoneActionsHeading", "Bone Actions"))
48 Вызывает Menu.AddMenuEntry(Actions.AddBones)
50 Если (!GetSelectedItems().IsEmpty())
52   Вызывает Menu.AddMenuEntry(Actions.RemoveBones)
55 Если (!RootElements.IsEmpty())
57   Вызывает Menu.AddMenuEntry(Actions.ClearBones)
60 Вызывает Menu.EndSection()
62 Возвращает Menu.MakeWidget()
```

<a id="sym-79892"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneTreeWidget::HandleGetChildrenForTree

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneListWidget.cpp, строка 65 · function

```
void UE::MLDeformer::TrainingDataProcessor::SBoneTreeWidget::HandleGetChildrenForTree(TSharedPtr<FBoneTreeWidgetElement> InItem,TArray<TSharedPtr<FBoneTreeWidgetElement>> & OutChildren)
```

AST · строки 65–68

```
67 Записывает в OutChildren значение InItem.Get()->Children
```

<a id="sym-79893"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneTreeWidget::RecursiveSortElements

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneListWidget.cpp, строка 70 · function

```
void UE::MLDeformer::TrainingDataProcessor::SBoneTreeWidget::RecursiveSortElements(const TSharedPtr<FBoneTreeWidgetElement> & Element)
```

AST · строки 70–98

```
72 Если (Element.IsValid())
74   Вызывает Element->Children.Sort( [](const TSharedPtr<FBoneTreeWidgetElement>& ItemA, const TSharedPtr<FBoneTreeWidgetElement>& ItemB) { return (ItemA->Name.ToString() < ItemB->Name.ToString()); })
80   Перебор — for (const TSharedPtr<FBoneTreeWidgetElement>& Child : Element->Children)
82     Вызывает RecursiveSortElements(Child)
85 Иначе
87   Вызывает RootElements.Sort( [](const TSharedPtr<FBoneTreeWidgetElement>& ItemA, const TSharedPtr<FBoneTreeWidgetElement>& ItemB) { return (ItemA->Name.ToString() < ItemB->Name.ToString()); })
93   Перебор — for (const TSharedPtr<FBoneTreeWidgetElement>& Child : RootElements)
95     Вызывает RecursiveSortElements(Child)
```

<a id="sym-79894"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneTreeWidget::RecursiveSortElements::__anonaf46fe530102

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneListWidget.cpp, строка 76 · function

```
UE::MLDeformer::TrainingDataProcessor::SBoneTreeWidget::RecursiveSortElements::__anonaf46fe530102(const TSharedPtr<FBoneTreeWidgetElement>& ItemA, const TSharedPtr<FBoneTreeWidgetElement>& ItemB)
```

Лямбда AST · строки 76–78

```
75 Захват лямбды — []
77 Возвращает (ItemA->Name.ToString() < ItemB->Name.ToString())
```

<a id="sym-79895"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneTreeWidget::RecursiveSortElements::__anonaf46fe530202

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneListWidget.cpp, строка 89 · function

```
UE::MLDeformer::TrainingDataProcessor::SBoneTreeWidget::RecursiveSortElements::__anonaf46fe530202(const TSharedPtr<FBoneTreeWidgetElement>& ItemA, const TSharedPtr<FBoneTreeWidgetElement>& ItemB)
```

Лямбда AST · строки 89–91

```
88 Захват лямбды — []
90 Возвращает (ItemA->Name.ToString() < ItemB->Name.ToString())
```

<a id="sym-79896"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneTreeWidget::RefreshElements

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneListWidget.cpp, строка 100 · function

```
void UE::MLDeformer::TrainingDataProcessor::SBoneTreeWidget::RefreshElements(const TArray<FName> & BoneNames,const FReferenceSkeleton * RefSkeleton,const FString & FilterText)
```

AST · строки 100–156

```
102 Вызывает RootElements.Reset()
104 Объявляет — const FSlateColor ErrorColor = FMLDeformerEditorStyle::Get().GetColor("MLDeformer.InputsWidget.ErrorColor");
107 Если (!RefSkeleton)
109   Перебор — for (const FName BoneName : BoneNames)
111     Если (FilterText.IsEmpty() || BoneName.ToString().Contains(FilterText))
113       Объявляет — TSharedPtr<FBoneTreeWidgetElement> Element = MakeShared<FBoneTreeWidgetElement>();
114       Записывает в Element->Name значение BoneName
115       Записывает в Element->TextColor значение ErrorColor
116       Вызывает RootElements.Add(Element)
120 Иначе
123   Объявляет — TMap<FName, TSharedPtr<FBoneTreeWidgetElement>> NameToElementMap;
124   Перебор — for (const FName BoneName : BoneNames)
126     Если (!BoneName.ToString().Contains(FilterText))
128       Переходит к следующей итерации — continue;
131     Объявляет — const int32 RefSkelBoneIndex = RefSkeleton->FindBoneIndex(BoneName);
132     Объявляет — TSharedPtr<FBoneTreeWidgetElement> Element = MakeShared<FBoneTreeWidgetElement>();
133     Записывает в Element->Name значение BoneName
134     Записывает в Element->TextColor значение (RefSkelBoneIndex != INDEX_NONE) ? FSlateColor::UseForeground() : ErrorColor
135     Вызывает NameToElementMap.Add(BoneName, Element)
139   Перебор — for (auto& Element : NameToElementMap)
141     Объявляет — TSharedPtr<FBoneTreeWidgetElement> ParentElement = FindParentElementForBone(Element.Key, *RefSkeleton, NameToElementMap);
142     Если (ParentElement.IsValid())
144       Вызывает ParentElement->Children.Add(Element.Value)
146     Иначе
148       Вызывает RootElements.Add(Element.Value)
151     Вызывает SetItemExpansion(Element.Value, true)
155 Вызывает RecursiveSortElements(TSharedPtr<FBoneTreeWidgetElement>())
```

<a id="sym-79897"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneTreeWidget::FindParentElementForBone

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneListWidget.cpp, строка 158 · function

```
TSharedPtr<FBoneTreeWidgetElement> UE::MLDeformer::TrainingDataProcessor::SBoneTreeWidget::FindParentElementForBone(FName BoneName,const FReferenceSkeleton & RefSkeleton,const TMap<FName,TSharedPtr<FBoneTreeWidgetElement>> & NameToElementMap)
```

AST · строки 158–181

```
162 Объявляет — const int32 BoneIndex = RefSkeleton.FindBoneIndex(BoneName);
164 Если (BoneIndex != INDEX_NONE)
166   Объявляет — int32 ParentIndex = RefSkeleton.GetParentIndex(BoneIndex);
167   Цикл с условием — while (ParentIndex != INDEX_NONE)
169     Объявляет — const FName ParentName = RefSkeleton.GetBoneName(ParentIndex);
170     Объявляет — const TSharedPtr<FBoneTreeWidgetElement>* ParentElementPtr = NameToElementMap.Find(ParentName);
171     Если (ParentElementPtr)
173       Возвращает *ParentElementPtr
176     Записывает в ParentIndex значение RefSkeleton.GetParentIndex(ParentIndex)
180 Возвращает TSharedPtr<FBoneTreeWidgetElement>()
```

<a id="sym-79898"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneTreeWidget::MakeTableRowWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneListWidget.cpp, строка 183 · function

```
TSharedRef<ITableRow> UE::MLDeformer::TrainingDataProcessor::SBoneTreeWidget::MakeTableRowWidget(TSharedPtr<FBoneTreeWidgetElement> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 183–186

```
185 Возвращает InItem->MakeTreeRowWidget(OwnerTable, InItem.ToSharedRef(), SharedThis(this))
```

<a id="sym-79899"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneTreeWidget::OnKeyDown

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneListWidget.cpp, строка 188 · function

```
FReply UE::MLDeformer::TrainingDataProcessor::SBoneTreeWidget::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 188–199

```
190 Объявляет — const TSharedPtr<FUICommandList> CommandList = BoneListWidget.IsValid() ? BoneListWidget.Pin()->GetCommandList() : TSharedPtr<FUICommandList>();
193 Если (CommandList.IsValid() && CommandList->ProcessCommandBindings(InKeyEvent))
195   Возвращает FReply::Handled()
198 Возвращает STreeView<TSharedPtr<FBoneTreeWidgetElement>>::OnKeyDown(InGeometry, InKeyEvent)
```

<a id="sym-79900"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneTreeWidget::RecursiveAddNames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneListWidget.cpp, строка 201 · function

```
void UE::MLDeformer::TrainingDataProcessor::SBoneTreeWidget::RecursiveAddNames(const FBoneTreeWidgetElement & Element,TArray<FName> & OutNames)
```

AST · строки 201–208

```
203 Вызывает OutNames.Add(Element.Name)
204 Перебор — for (const TSharedPtr<FBoneTreeWidgetElement>& ChildElement : Element.Children)
206   Вызывает RecursiveAddNames(*ChildElement, OutNames)
```

<a id="sym-79901"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneTreeWidget::ExtractAllElementNames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneListWidget.cpp, строка 210 · function

```
TArray<FName> UE::MLDeformer::TrainingDataProcessor::SBoneTreeWidget::ExtractAllElementNames() const
```

AST · строки 210–218

```
212 Объявляет — TArray<FName> Names;
213 Перебор — for (const TSharedPtr<FBoneTreeWidgetElement>& Element : RootElements)
215   Вызывает RecursiveAddNames(*Element, Names)
217 Возвращает MoveTemp(Names)
```

<a id="sym-79902"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneTreeRowWidget::Construct

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneListWidget.cpp, строка 220 · function

```
void UE::MLDeformer::TrainingDataProcessor::SBoneTreeRowWidget::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTable,const TSharedRef<FBoneTreeWidgetElement> & InTreeElement,const TSharedPtr<SBoneTreeWidget> & InTreeView)
```

AST · строки 220–243

```
223 Записывает в TreeElement значение InTreeElement
225 Вызывает STableRow<TSharedPtr<FBoneTreeWidgetElement>>::Construct ( STableRow<TSharedPtr<FBoneTreeWidgetElement>>::FArguments() .ShowWires(true) .Content() [ SNew(STextBlock) .Text(this, &SBoneTreeRowWidget::GetName) .ColorAndOpacity_Lambda ( [this]() { return TreeElement.IsValid() ? TreeElement.Pin()->TextColor : FSlateColor::UseForeground(); } ) ], OwnerTable )
```

<a id="sym-79903"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneTreeRowWidget::Construct::__anonaf46fe530302

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneListWidget.cpp, строка 236 · function

```
UE::MLDeformer::TrainingDataProcessor::SBoneTreeRowWidget::Construct::__anonaf46fe530302()
```

Лямбда AST · строки 236–238

```
235 Захват лямбды — [this]
237 Возвращает TreeElement.IsValid() ? TreeElement.Pin()->TextColor : FSlateColor::UseForeground()
```

<a id="sym-79904"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneTreeRowWidget::GetName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneListWidget.cpp, строка 245 · function

```
FText UE::MLDeformer::TrainingDataProcessor::SBoneTreeRowWidget::GetName() const
```

AST · строки 245–252

```
247 Если (TreeElement.IsValid())
249   Возвращает FText::FromName(TreeElement.Pin()->Name)
251 Возвращает FText()
```

<a id="sym-79905"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::~SBoneListWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneListWidget.cpp, строка 254 · function

```
UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::~SBoneListWidget()
```

Передаёт управление GEditor->UnregisterForUndo с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 254–257

```
256 Вызывает GEditor->UnregisterForUndo(this)
```

<a id="sym-79906"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::Construct

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneListWidget.cpp, строка 259 · function

```
void UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::Construct(const FArguments & InArgs,FNotifyHook * InNotifyHook)
```

AST · строки 259–359

```
261 Записывает в NotifyHook значение InNotifyHook
263 Записывает в Skeleton значение InArgs._Skeleton
264 Записывает в UndoObject значение InArgs._UndoObject
265 Записывает в GetBoneNames значение InArgs._GetBoneNames
266 Записывает в OnBonesAdded значение InArgs._OnBonesAdded
267 Записывает в OnBonesRemoved значение InArgs._OnBonesRemoved
268 Записывает в OnBonesCleared значение InArgs._OnBonesCleared
270 Объявляет — FString ErrorMessage;
271 Если (!Skeleton.IsValid())
273   Обновляет ErrorMessage операцией += с LOCTEXT("SkeletonErrorMessage", "Please pass a Skeleton to your SBoneListWidget.\n").ToString()
276 Если (!GetBoneNames.IsBound())
278   Обновляет ErrorMessage операцией += с LOCTEXT("GetBoneNamesMessage", "GetBoneNames has not been bound in your SBoneListWidget.\n").ToString()
281 Если (!ErrorMessage.IsEmpty())
283   Операция — ChildSlot [ SNew(STextBlock) .Text(FText::FromString(ErrorMessage)) .AutoWrapText(true) .ColorAndOpacity(FLinearColor(1.0f, 1.0f, 0.0f)) ]
291 Иначе
293   Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(FMargin(0.0f, 4.0f, 0.0f, 2.0f)) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(SSearchBox) .HintText(LOCTEXT("BonesSearchBoxHint", "Search Bones")) .OnTextChanged(this, &SBoneListWidget::OnFilterTextChanged) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(1.0f, 1.0f) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("AddButtonToolTip", "Add bones to the list.")) .OnClicked(this, &SBoneListWidget::OnAddBonesButtonClicked) .ContentPadding(FMargin(0)) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.PlusCircle")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(1.0f, 1.0f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("ClearButtonToolTip", "Clear the bone list.")) .OnClicked(this, &SBoneListWidget::OnClearBonesButtonClicked) .ContentPadding(FMargin(0)) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Delete")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] + SVerticalBox::Slot() .MinHeight(100.0f) .MaxHeight(300.0f) .Padding(FMargin(0.0f, 0.0f, 4.0f, 4.0f)) [ SAssignNew(TreeWidget, SBoneTreeWidget) .BoneListWidget(SharedThis(this)) ] ]
353   Записывает в CommandList значение MakeShared<FUICommandList>()
354   Вызывает BindCommands(CommandList)
355   Вызывает RefreshTree()
358 Вызывает GEditor->RegisterForUndo(this)
```

<a id="sym-79907"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::OnAddBonesButtonClicked

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneListWidget.cpp, строка 361 · function

```
FReply UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::OnAddBonesButtonClicked() const
```

AST · строки 361–365

```
363 Вызывает OnAddBones()
364 Возвращает FReply::Handled()
```

<a id="sym-79908"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::OnClearBonesButtonClicked

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneListWidget.cpp, строка 367 · function

```
FReply UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::OnClearBonesButtonClicked() const
```

AST · строки 367–371

```
369 Вызывает OnClearBones()
370 Возвращает FReply::Handled()
```

<a id="sym-79909"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::OnFilterTextChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneListWidget.cpp, строка 373 · function

```
void UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::OnFilterTextChanged(const FText & InFilterText)
```

AST · строки 373–377

```
375 Записывает в FilterText значение InFilterText.ToString()
376 Вызывает RefreshTree()
```

<a id="sym-79910"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::BindCommands

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneListWidget.cpp, строка 379 · function

```
void UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::BindCommands(const TSharedPtr<FUICommandList> & InCommandList)
```

AST · строки 379–385

```
381 Объявляет — const FBoneListWidgetCommands& Commands = FBoneListWidgetCommands::Get();
382 Вызывает InCommandList->MapAction(Commands.AddBones, FExecuteAction::CreateSP(this, &SBoneListWidget::OnAddBones))
383 Вызывает InCommandList->MapAction(Commands.RemoveBones, FExecuteAction::CreateSP(this, &SBoneListWidget::OnRemoveBones))
384 Вызывает InCommandList->MapAction(Commands.ClearBones, FExecuteAction::CreateSP(this, &SBoneListWidget::OnClearBones))
```

<a id="sym-79911"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::OnAddBones

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneListWidget.cpp, строка 387 · function

```
void UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::OnAddBones() const
```

AST · строки 387–448

```
389 Если (!GetBoneNames.IsBound())
391   Вызывает UE_LOGF(LogMLDeformer, Warning, "Please set a GetBoneNames to your SBoneListWidget when creating your SBoneListWidget.")
392   Завершает вызов без значения
395 Если (!Skeleton.IsValid())
397   Вызывает UE_LOGF(LogMLDeformer, Warning, "No skeleton is available to pick bones from")
398   Завершает вызов без значения
401 Объявляет — const FSlateColor HighlightColor = FMLDeformerEditorStyle::Get().GetColor("MLDeformer.InputsWidget.HighlightColor");
402 Объявляет — const FReferenceSkeleton* RefSkeleton = const_cast<FReferenceSkeleton*>(&Skeleton->GetReferenceSkeleton());
404 Объявляет — TArray<FName>* BoneNames = GetBoneNames.Execute();
405 Если (!BoneNames)
407   Вызывает UE_LOGF(LogMLDeformer, Warning, "There are no bones that can be added.")
408   Завершает вызов без значения
411 Объявляет — TSharedPtr<SMLDeformerBonePickerDialog> Dialog = SNew(SMLDeformerBonePickerDialog) .RefSkeleton(RefSkeleton) .AllowMultiSelect(true) .HighlightBoneNamesColor(HighlightColor) .HighlightBoneNames(*BoneNames);
418 Вызывает Dialog->ShowModal()
420 Объявляет — const TArray<FName>& PickedBoneNames = Dialog->GetPickedBoneNames();
421 Если (!PickedBoneNames.IsEmpty())
423   Объявляет — FScopedTransaction Transaction(LOCTEXT("AddBonesText", "Add Bones"));
424   Если (UndoObject.IsValid())
426     Вызывает UndoObject->Modify()
429   Объявляет — TArray<FName> BonesAdded;
430   Перебор — for (const FName PickedBoneName : PickedBoneNames)
432     Если (!BoneNames->Contains(PickedBoneName))
434       Вызывает BoneNames->Add(PickedBoneName)
435       Вызывает BonesAdded.Add(PickedBoneName)
440   Если (!BonesAdded.IsEmpty())
442     Вызывает OnBonesAdded.ExecuteIfBound(BonesAdded)
443     Вызывает NotifyPropertyChanged()
446   Вызывает RefreshTree()
```

<a id="sym-79912"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::OnClearBones

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneListWidget.cpp, строка 450 · function

```
void UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::OnClearBones() const
```

AST · строки 450–473

```
452 Если (!GetBoneNames.IsBound())
454   Вызывает UE_LOGF(LogMLDeformer, Warning, "Please set a GetBoneNames to your SBoneListWidget when creating your SBoneListWidget.")
455   Завершает вызов без значения
458 Объявляет — FScopedTransaction Transaction(LOCTEXT("ClearBonesText", "Clear Bones"));
459 Если (UndoObject.IsValid())
461   Вызывает UndoObject->Modify()
464 Объявляет — TArray<FName>* BoneNames = GetBoneNames.Execute();
465 Если (BoneNames && !BoneNames->IsEmpty())
467   Вызывает BoneNames->Empty()
468   Вызывает OnBonesCleared.ExecuteIfBound()
469   Вызывает RefreshTree()
470   Вызывает TreeWidget->ClearSelection()
471   Вызывает NotifyPropertyChanged()
```

<a id="sym-79913"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::OnRemoveBones

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneListWidget.cpp, строка 475 · function

```
void UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::OnRemoveBones() const
```

AST · строки 475–514

```
477 Если (!GetBoneNames.IsBound())
479   Вызывает UE_LOGF(LogMLDeformer, Warning, "Please set a GetBoneNames to your SBoneListWidget when creating your SBoneListWidget.")
480   Завершает вызов без значения
483 Объявляет — const TArray<TSharedPtr<FBoneTreeWidgetElement>> SelectedItems = TreeWidget->GetSelectedItems();
484 Если (SelectedItems.IsEmpty())
486   Завершает вызов без значения
489 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveBonesText", "Remove Bones"));
490 Если (UndoObject.IsValid())
492   Вызывает UndoObject->Modify()
495 Объявляет — TArray<FName>* BoneNames = GetBoneNames.Execute();
496 Если (BoneNames)
498   Объявляет — TArray<FName> BoneNamesRemoved;
499   Перебор — for (const TSharedPtr<FBoneTreeWidgetElement>& Item : SelectedItems)
501     Вызывает BoneNames->Remove(Item->Name)
502     Вызывает BoneNamesRemoved.Add(Item->Name)
505   Если (!BoneNamesRemoved.IsEmpty())
507     Вызывает OnBonesRemoved.ExecuteIfBound(BoneNamesRemoved)
508     Вызывает NotifyPropertyChanged()
512 Вызывает RefreshTree()
513 Вызывает TreeWidget->ClearSelection()
```

<a id="sym-79914"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::RefreshTree

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneListWidget.cpp, строка 516 · function

```
void UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::RefreshTree() const
```

AST · строки 516–530

```
518 Объявляет — const FReferenceSkeleton* RefSkeleton = Skeleton.Get() ? &Skeleton->GetReferenceSkeleton() : nullptr;
520 Если (GetBoneNames.IsBound() && GetBoneNames.Execute())
522   Объявляет — const TArray<FName>* BoneNames = GetBoneNames.Execute();
523   Вызывает TreeWidget->RefreshElements(*BoneNames, RefSkeleton, FilterText)
525 Иначе
527   Вызывает TreeWidget->RefreshElements(TArray<FName>(), RefSkeleton, FilterText)
529 Вызывает TreeWidget->RequestTreeRefresh()
```

<a id="sym-79915"></a>

## UE::MLDeformer::TrainingDataProcessor::FBoneListWidgetCommands::FBoneListWidgetCommands

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneListWidget.cpp, строка 532 · function

```
UE::MLDeformer::TrainingDataProcessor::FBoneListWidgetCommands::FBoneListWidgetCommands()
```

AST · строки 532–536

```
533 Инициализирует — : TCommands<FBoneListWidgetCommands>("Bone List", LOCTEXT("BoneListDesc", "Modify Bone List"), NAME_None, FMLDeformerEditorStyle::Get().GetStyleSetName())
535 Пустое тело функции.
```

<a id="sym-79916"></a>

## UE::MLDeformer::TrainingDataProcessor::FBoneListWidgetCommands::RegisterCommands

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneListWidget.cpp, строка 538 · function

```
void UE::MLDeformer::TrainingDataProcessor::FBoneListWidgetCommands::RegisterCommands()
```

AST · строки 538–544

```
540 Вызывает UI_COMMAND(AddBones, "Add Bones", "Add bones to the list.", EUserInterfaceActionType::Button, FInputChord(EKeys::Insert))
541 Вызывает UI_COMMAND(RemoveBones, "Delete Selected", "Deletes the selected bones from the list.", EUserInterfaceActionType::Button, FInputChord(EKeys::Delete))
543 Вызывает UI_COMMAND(ClearBones, "Clear List", "Clears the entire list.", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-79917"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::Refresh

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneListWidget.cpp, строка 546 · function

```
void UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::Refresh() const
```

Передаёт управление RefreshTree без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 546–549

```
548 Вызывает RefreshTree()
```

<a id="sym-79918"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::GetTreeWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneListWidget.cpp, строка 551 · function

```
TSharedPtr<SBoneTreeWidget> UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::GetTreeWidget() const
```

AST · строки 551–554

```
553 Возвращает TreeWidget
```

<a id="sym-79919"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::GetCommandList

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneListWidget.cpp, строка 556 · function

```
TSharedPtr<FUICommandList> UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::GetCommandList() const
```

AST · строки 556–559

```
558 Возвращает CommandList
```

<a id="sym-79920"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::NotifyPropertyChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneListWidget.cpp, строка 561 · function

```
void UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::NotifyPropertyChanged() const
```

AST · строки 561–569

```
563 Если (NotifyHook)
565   Объявляет — FProperty* BoneNamesProperty = FindFieldChecked<FProperty>(FMLDeformerTrainingDataProcessorBoneList::StaticStruct(), GET_MEMBER_NAME_CHECKED(FMLDeformerTrainingDataProcessorBoneList, BoneNames));
567   Вызывает NotifyHook->NotifyPostChange(FPropertyChangedEvent(BoneNamesProperty, EPropertyChangeType::ValueSet), BoneNamesProperty)
```

<a id="sym-79921"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::PostUndo

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneListWidget.cpp, строка 571 · function

```
void UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::PostUndo(bool bSuccess)
```

Передаёт управление RefreshTree без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 571–574

```
573 Вызывает RefreshTree()
```

<a id="sym-79922"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::PostRedo

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/SBoneListWidget.cpp, строка 576 · function

```
void UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::PostRedo(bool bSuccess)
```

Передаёт управление RefreshTree без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 576–579

```
578 Вызывает RefreshTree()
```

<a id="sym-79923"></a>

## UE::MLDeformer::TrainingDataProcessor::STrainingDataProcessorMainWidget::Construct

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/STrainingDataProcessorMainWidget.cpp, строка 24 · function

```
void UE::MLDeformer::TrainingDataProcessor::STrainingDataProcessorMainWidget::Construct(const FArguments & InArgs)
```

AST · строки 24–78

```
26 Записывает в Model значение InArgs._Model
29 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
30 Объявляет — FDetailsViewArgs Args;
31 Записывает в Args.NameAreaSettings значение FDetailsViewArgs::HideNameArea
32 Записывает в Args.bAllowSearch значение true
33 Записывает в Args.bShowObjectLabel значение false
34 Записывает в Args.bShowPropertyMatrixButton значение false
35 Записывает в Args.bShowOptions значение false
36 Записывает в Args.bShowObjectLabel значение false
37 Записывает в Args.NotifyHook значение this
39 Записывает в DetailsView значение PropertyModule.CreateDetailView(Args)
40 Объявляет — UMLDeformerTrainingDataProcessorSettings* TrainingDataProcessorSettings = Model ? Model->GetTrainingDataProcessorSettings() : nullptr;
41 Вызывает DetailsView->SetObject(TrainingDataProcessorSettings)
46 Записывает в ObjectModifiedHandle значение FCoreUObjectDelegates::OnObjectModified.AddLambda( [this](UObject* Object) { if (IsObjectOfInterest(Object)) { OnAssetModified(Object); } })
55 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) [ DetailsView.ToSharedRef() ] + SVerticalBox::Slot() .Padding(FMargin(10.0f, 4.0f)) .AutoHeight() [ SNew(SButton) .HAlign(EHorizontalAlignment::HAlign_Center) .VAlign(EVerticalAlignment::VAlign_Center) .Text(LOCTEXT("GenerateButtonText", "Generate Training Data")) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("PrimaryButton")) .OnClicked(this, &STrainingDataProcessorMainWidget::OnGenerateButtonClicked) .IsEnabled_Lambda([this]() { return IsValidConfiguration(); }) ] ]
77 Вызывает GEditor->RegisterForUndo(this)
```

<a id="sym-79924"></a>

## UE::MLDeformer::TrainingDataProcessor::STrainingDataProcessorMainWidget::Construct::__anon37fc3c0e0102

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/STrainingDataProcessorMainWidget.cpp, строка 48 · function

```
UE::MLDeformer::TrainingDataProcessor::STrainingDataProcessorMainWidget::Construct::__anon37fc3c0e0102(UObject* Object)
```

Лямбда AST · строки 48–53

```
47 Захват лямбды — [this]
49 Если (IsObjectOfInterest(Object))
51   Вызывает OnAssetModified(Object)
```

<a id="sym-79925"></a>

## UE::MLDeformer::TrainingDataProcessor::STrainingDataProcessorMainWidget::Construct::__anon37fc3c0e0202

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/STrainingDataProcessorMainWidget.cpp, строка 73 · function

```
UE::MLDeformer::TrainingDataProcessor::STrainingDataProcessorMainWidget::Construct::__anon37fc3c0e0202()
```

Лямбда AST · строки 73–73

```
73 Захват лямбды — [this]
73 Возвращает IsValidConfiguration()
```

<a id="sym-79926"></a>

## UE::MLDeformer::TrainingDataProcessor::STrainingDataProcessorMainWidget::~STrainingDataProcessorMainWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/STrainingDataProcessorMainWidget.cpp, строка 80 · function

```
UE::MLDeformer::TrainingDataProcessor::STrainingDataProcessorMainWidget::~STrainingDataProcessorMainWidget()
```

AST · строки 80–88

```
82 Вызывает GEditor->UnregisterForUndo(this)
84 Если (ObjectModifiedHandle.IsValid())
86   Вызывает FCoreUObjectDelegates::OnObjectModified.Remove(ObjectModifiedHandle)
```

<a id="sym-79927"></a>

## UE::MLDeformer::TrainingDataProcessor::STrainingDataProcessorMainWidget::PostUndo

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/STrainingDataProcessorMainWidget.cpp, строка 90 · function

```
void UE::MLDeformer::TrainingDataProcessor::STrainingDataProcessorMainWidget::PostUndo(bool bSuccess)
```

AST · строки 90–94

```
92 Вызывает FEditorUndoClient::PostUndo(bSuccess)
93 Вызывает Refresh()
```

<a id="sym-79928"></a>

## UE::MLDeformer::TrainingDataProcessor::STrainingDataProcessorMainWidget::PostRedo

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/STrainingDataProcessorMainWidget.cpp, строка 96 · function

```
void UE::MLDeformer::TrainingDataProcessor::STrainingDataProcessorMainWidget::PostRedo(bool bSuccess)
```

AST · строки 96–100

```
98 Вызывает FEditorUndoClient::PostRedo(bSuccess)
99 Вызывает Refresh()
```

<a id="sym-79929"></a>

## UE::MLDeformer::TrainingDataProcessor::STrainingDataProcessorMainWidget::Refresh

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/STrainingDataProcessorMainWidget.cpp, строка 102 · function

```
void UE::MLDeformer::TrainingDataProcessor::STrainingDataProcessorMainWidget::Refresh() const
```

AST · строки 102–108

```
104 Если (DetailsView.IsValid())
106   Вызывает DetailsView->ForceRefresh()
```

<a id="sym-79930"></a>

## UE::MLDeformer::TrainingDataProcessor::STrainingDataProcessorMainWidget::NotifyPostChange

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/STrainingDataProcessorMainWidget.cpp, строка 110 · function

```
void UE::MLDeformer::TrainingDataProcessor::STrainingDataProcessorMainWidget::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

AST · строки 110–125

```
112 Вызывает FNotifyHook::NotifyPostChange(PropertyChangedEvent, PropertyThatChanged)
114 Если (!PropertyThatChanged)
116   Завершает вызов без значения
120 Если (PropertyThatChanged->GetName() == GET_MEMBER_NAME_CHECKED(UMLDeformerTrainingDataProcessorSettings, OutputAnimSequence))
123   Вызывает Refresh()
```

<a id="sym-79931"></a>

## UE::MLDeformer::TrainingDataProcessor::STrainingDataProcessorMainWidget::IsValidConfiguration

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/STrainingDataProcessorMainWidget.cpp, строка 127 · function

```
bool UE::MLDeformer::TrainingDataProcessor::STrainingDataProcessorMainWidget::IsValidConfiguration() const
```

AST · строки 127–139

```
129 Объявляет — const UMLDeformerTrainingDataProcessorSettings* TrainingDataProcessorSettings = Model ? Model->GetTrainingDataProcessorSettings() : nullptr;
130 Если (!TrainingDataProcessorSettings)
132   Возвращает false
135 Объявляет — const USkeleton* Skeleton = (Model && Model->GetSkeletalMesh() && Model->GetSkeletalMesh()->GetSkeleton()) ? Model->GetSkeletalMesh()->GetSkeleton() : nullptr;
138 Возвращает TrainingDataProcessorSettings->IsValid(Skeleton)
```

<a id="sym-79932"></a>

## UE::MLDeformer::TrainingDataProcessor::STrainingDataProcessorMainWidget::IsObjectOfInterest

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/STrainingDataProcessorMainWidget.cpp, строка 141 · function

```
bool UE::MLDeformer::TrainingDataProcessor::STrainingDataProcessorMainWidget::IsObjectOfInterest(UObject * Object) const
```

AST · строки 141–164

```
143 Если (!Model)
145   Возвращает false
150 Если (Object == Model->GetTrainingDataProcessorSettings())
152   Возвращает false
156 Объявляет — const USkeletalMesh* SkeletalMesh = Model->GetSkeletalMesh();
157 Объявляет — const USkeleton* Skeleton = SkeletalMesh ? SkeletalMesh->GetSkeleton() : nullptr;
158 Если (Object == Model || Object == SkeletalMesh || Object == Skeleton)
160   Возвращает true
163 Возвращает false
```

<a id="sym-79933"></a>

## UE::MLDeformer::TrainingDataProcessor::STrainingDataProcessorMainWidget::OnAssetModified

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/STrainingDataProcessorMainWidget.cpp, строка 166 · function

```
void UE::MLDeformer::TrainingDataProcessor::STrainingDataProcessorMainWidget::OnAssetModified(UObject * Object) const
```

AST · строки 166–172

```
168 Если (DetailsView.IsValid())
170   Вызывает DetailsView->ForceRefresh()
```

<a id="sym-79934"></a>

## UE::MLDeformer::TrainingDataProcessor::STrainingDataProcessorMainWidget::OnGenerateButtonClicked

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/STrainingDataProcessorMainWidget.cpp, строка 174 · function

```
FReply UE::MLDeformer::TrainingDataProcessor::STrainingDataProcessorMainWidget::OnGenerateButtonClicked() const
```

AST · строки 174–198

```
176 Объявляет — const UMLDeformerTrainingDataProcessorSettings* TrainingDataProcessorSettings = Model ? Model->GetTrainingDataProcessorSettings() : nullptr;
177 Если (!TrainingDataProcessorSettings)
179   Возвращает FReply::Handled()
184 Объявляет — FTrainingDataProcessor ProcessorAlgo;
185 Объявляет — const USkeleton* Skeleton = Model && Model->GetSkeletalMesh() ? Model->GetSkeletalMesh()->GetSkeleton() : nullptr;
186 Если (!ProcessorAlgo.Execute(*TrainingDataProcessorSettings, Skeleton))
188   Вызывает FMessageDialog::Open(EAppMsgCategory::Error, EAppMsgType::Ok, LOCTEXT("FailMessage", "Operation failed or canceled by user."), LOCTEXT("FailedTitle", "Training Data Processor"))
191 Иначе
193   Вызывает FMessageDialog::Open(EAppMsgCategory::Success, EAppMsgType::Ok, LOCTEXT("SuccessMessage", "Animation Sequence generated successfully."), LOCTEXT("SuccessTitle", "Training Data Processor"))
197 Возвращает FReply::Handled()
```

<a id="sym-79935"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::Execute

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/TrainingDataProcessor.cpp, строка 20 · function

```
bool UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::Execute(const UMLDeformerTrainingDataProcessorSettings & Settings,const USkeleton * Skeleton)
```

AST · строки 20–72

```
22 Если (!IsValid(Skeleton))
24   Вызывает UE_LOGF(LogMLDeformer, Error, "The Training Data Processor settings are not valid.")
25   Возвращает false
29 Вызывает Clear()
32 Если (!SampleFrames(Settings, *Skeleton))
34   Вызывает UE_LOGF(LogMLDeformer, Warning, "Failed to sample frames, user probably cancelled.")
35   Возвращает false
40 Объявляет — const FReferenceSkeleton& RefSkeleton = Skeleton->GetReferenceSkeleton();
41 Если (Settings.bRemixPoses && !Settings.BoneGroups.Groups.IsEmpty())
43   Если (!RemixPoses(Settings, RefSkeleton))
45     Вызывает UE_LOGF(LogMLDeformer, Warning, "No best frames found, user probably cancelled.")
46     Возвращает false
52 Объявляет — TArray<int32> FramesToInclude;
53 Если (Settings.bReduceFrames)
55   Записывает в FramesToInclude значение FindBestFrameIndices(Settings.NumOutputFrames, RefSkeleton)
56   Если (FramesToInclude.IsEmpty())
58     Вызывает UE_LOGF(LogMLDeformer, Warning, "No best frames found, user probably cancelled.")
59     Возвращает false
65 Если (!SaveAnimationDataInAnimSequence(Settings, RefSkeleton, FramesToInclude))
67   Вызывает UE_LOGF(LogMLDeformer, Warning, "Failed to save results of the training data processor into the output animation sequence.")
68   Возвращает false
71 Возвращает true
```

<a id="sym-79936"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::SampleFrames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/TrainingDataProcessor.cpp, строка 74 · function

```
bool UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::SampleFrames(const UMLDeformerTrainingDataProcessorSettings & Settings,const USkeleton & Skeleton)
```

AST · строки 74–220

```
77 Объявляет — int32 TotalNumFrames = 0;
79 Объявляет — FScopedSlowTask Task(Settings.AnimList.Num(), LOCTEXT("AnimPreloadText", "Loading animations"));
80 Вызывает Task.MakeDialog()
81 Перебор — for (const FMLDeformerTrainingDataProcessorAnim& Anim : Settings.AnimList)
83   Если (Anim.bEnabled)
85     Объявляет — UAnimSequence* AnimSequence = Anim.AnimSequence.LoadSynchronous();
86     Если (AnimSequence)
88       Если (AnimSequence->IsCompressedDataOutOfDate())
90         Вызывает AnimSequence->WaitOnExistingCompression(true)
93       Обновляет TotalNumFrames операцией += с AnimSequence->GetDataModel()->GetNumberOfFrames()
96   Вызывает Task.EnterProgressFrame()
101 Вызывает AnimFrameData.BoneNames.Reset()
102 Вызывает AnimFrameData.BoneIndices.Reset()
103 Объявляет — const FReferenceSkeleton& RefSkeleton = Skeleton.GetReferenceSkeleton();
104 Перебор — for (const FName BoneName : Settings.BoneList.BoneNames)
106   Объявляет — const int32 BoneIndex = RefSkeleton.FindBoneIndex(BoneName);
107   Если (BoneIndex != INDEX_NONE)
109     Вызывает AnimFrameData.BoneNames.Add(BoneName)
110     Вызывает AnimFrameData.BoneIndices.Add(BoneIndex)
115 Записывает в AnimFrameData.NumRefSkelBones значение RefSkeleton.GetNum()
116 Объявляет — const int32 NumFrameElements = AnimFrameData.NumRefSkelBones * TotalNumFrames;
117 Вызывает AnimFrameData.Transforms.SetNum(NumFrameElements)
118 Вызывает check(GetNumFrames() == TotalNumFrames)
121 Объявляет — const TArray<FTransform>& RefBonePose = RefSkeleton.GetRefBonePose();
122 Вызывает AnimFrameData.RefPoseTransforms.SetNum(AnimFrameData.NumRefSkelBones)
123 Цикл — for (int32 Index = 0; Index < AnimFrameData.NumRefSkelBones; ++Index)
125   Записывает в AnimFrameData.RefPoseTransforms[Index] значение FTransform3f(RefBonePose[Index])
130 Объявляет — FMemMark Mark(FMemStack::Get());
131 Объявляет — FScopedSlowTask Task(TotalNumFrames, LOCTEXT("AnimSamplingText", "Sampling animations"));
132 Вызывает Task.MakeDialogDelayed(1.0f, true, false)
134 Объявляет — TArray<FBoneIndexType> RequiredBoneIndexArray;
135 Вызывает RequiredBoneIndexArray.AddUninitialized(RefSkeleton.GetNum())
136 Цикл — for (int32 BoneIndex = 0; BoneIndex < RequiredBoneIndexArray.Num(); ++BoneIndex)
138   Записывает в RequiredBoneIndexArray[BoneIndex] значение BoneIndex
141 Объявляет — int32 AnimSeqFrameOffset = 0;
142 Перебор — for (const FMLDeformerTrainingDataProcessorAnim& Anim : Settings.AnimList)
144   Если (!Anim.bEnabled)
146     Переходит к следующей итерации — continue;
149   Объявляет — const UAnimSequence* AnimSequence = Anim.AnimSequence.Get();
150   Если (!AnimSequence)
152     Переходит к следующей итерации — continue;
155   Объявляет — const IAnimationDataModel* AnimDataModel = AnimSequence->GetDataModel();
156   Объявляет — const int32 NumFramesInAnimSequence = AnimDataModel->GetNumberOfFrames();
157   Объявляет — const FFrameRate FrameRate = AnimSequence->GetSamplingFrameRate();
159   Объявляет — FBoneContainer RequiredBones;
160   Вызывает RequiredBones.InitializeTo(RequiredBoneIndexArray, UE::Anim::ECurveFilterMode::DisallowAll, Skeleton)
161   Вызывает RequiredBones.SetUseRAWData(false)
164   Вызывает ParallelFor(NumFramesInAnimSequence, [&](int32 FrameNumber) { const double SampleTime = FrameNumber / FrameRate.AsDecimal(); FCompactPose Pose; Pose.SetBoneContainer(&RequiredBones); Pose.ResetToRefPose(RequiredBones); FBlendedCurve TempCurve; UE::Anim::FStackAttributeContainer TempAttributes; FAnimExtractContext ExtractionContext(SampleTime); ExtractionContext.bExtractWithRootMotionProvider = false; FAnimationPoseData AnimPoseData(Pose, TempCurve, TempAttributes); AnimSequence->GetAnimationPose(AnimPoseData, ExtractionContext); const FCompactPose& CompactPose = AnimPoseData.GetPose(); const TArray<FTransform, TMemStackAllocator<>>& PoseBoneTransforms = CompactPose.GetBones(); check(PoseBoneTransforms.Num() == RefSkeleton.GetNum()); // Store the transforms for the entire reference skeleton. TArrayView<FTransform3f> FrameTransforms = GetFrameTransforms(FrameNumber + AnimSeqFrameOffset); FTransform BoneTransform; for (int32 Index = 0; Index < AnimFrameData.NumRefSkelBones; ++Index) { const FCompactPoseBoneIndex CompactIndex = RequiredBones.GetCompactPoseIndexFromSkeletonIndex(Index); if (CompactIndex != INDEX_NONE) { const FTransform& LocalTransform = PoseBoneTransforms[CompactIndex.GetInt()]; BoneTransform = LocalTransform; } else { BoneTransform = RefBonePose[Index]; } // Store the transform in the frame data. FrameTransforms[Index] = FTransform3f(BoneTransform); } })
205   Вызывает Task.EnterProgressFrame()
206   Если (Task.ShouldCancel())
208     Вызывает Clear()
209     Возвращает false
212   Обновляет AnimSeqFrameOffset операцией += с NumFramesInAnimSequence
215 Объявляет — const SIZE_T NumBytes = AnimFrameData.Transforms.NumBytes();
216 Вызывает UE_LOGF(LogMLDeformer, Display, "Sampled frame data: %zu Bytes (%.2f MB)", NumBytes, NumBytes/(double)(1000*1000))
219 Возвращает true
```

<a id="sym-79937"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::SampleFrames::__anoncf6134d20102

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/TrainingDataProcessor.cpp, строка 165 · function

```
UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::SampleFrames::__anoncf6134d20102(int32 FrameNumber)
```

Лямбда AST · строки 165–203

```
164 Захват лямбды — [&]
166 Объявляет — const double SampleTime = FrameNumber / FrameRate.AsDecimal();
168 Объявляет — FCompactPose Pose;
169 Вызывает Pose.SetBoneContainer(&RequiredBones)
170 Вызывает Pose.ResetToRefPose(RequiredBones)
172 Объявляет — FBlendedCurve TempCurve;
173 Объявляет — UE::Anim::FStackAttributeContainer TempAttributes;
175 Объявляет — FAnimExtractContext ExtractionContext(SampleTime);
176 Записывает в ExtractionContext.bExtractWithRootMotionProvider значение false
177 Объявляет — FAnimationPoseData AnimPoseData(Pose, TempCurve, TempAttributes);
178 Вызывает AnimSequence->GetAnimationPose(AnimPoseData, ExtractionContext)
180 Объявляет — const FCompactPose& CompactPose = AnimPoseData.GetPose();
181 Объявляет — const TArray<FTransform, TMemStackAllocator<>>& PoseBoneTransforms = CompactPose.GetBones();
182 Вызывает check(PoseBoneTransforms.Num() == RefSkeleton.GetNum())
185 Объявляет — TArrayView<FTransform3f> FrameTransforms = GetFrameTransforms(FrameNumber + AnimSeqFrameOffset);
186 Объявляет — FTransform BoneTransform;
187 Цикл — for (int32 Index = 0; Index < AnimFrameData.NumRefSkelBones; ++Index)
189   Объявляет — const FCompactPoseBoneIndex CompactIndex = RequiredBones.GetCompactPoseIndexFromSkeletonIndex(Index);
190   Если (CompactIndex != INDEX_NONE)
192     Объявляет — const FTransform& LocalTransform = PoseBoneTransforms[CompactIndex.GetInt()];
193     Записывает в BoneTransform значение LocalTransform
195   Иначе
197     Записывает в BoneTransform значение RefBonePose[Index]
201   Записывает в FrameTransforms[Index] значение FTransform3f(BoneTransform)
```

<a id="sym-79938"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::GetRefPoseTransform

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/TrainingDataProcessor.cpp, строка 222 · function

```
FTransform3f UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::GetRefPoseTransform(const FReferenceSkeleton & RefSkeleton,FName BoneName)
```

AST · строки 222–231

```
224 Объявляет — const int32 BoneIndex = RefSkeleton.GetRawRefBoneNames().Find(BoneName);
225 Если (BoneIndex != INDEX_NONE)
227   Возвращает FTransform3f(RefSkeleton.GetRefBonePose()[BoneIndex])
230 Возвращает FTransform3f::Identity
```

<a id="sym-79939"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::Clear

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/TrainingDataProcessor.cpp, строка 233 · function

```
void UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::Clear()
```

AST · строки 233–240

```
235 Вызывает AnimFrameData.Transforms.Empty()
236 Вызывает AnimFrameData.BoneNames.Empty()
237 Вызывает AnimFrameData.BoneIndices.Empty()
238 Вызывает AnimFrameData.RefPoseTransforms.Empty()
239 Записывает в AnimFrameData.NumRefSkelBones значение 0
```

<a id="sym-79940"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::GetNumFrames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/TrainingDataProcessor.cpp, строка 242 · function

```
int32 UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::GetNumFrames() const
```

AST · строки 242–250

```
244 Если (AnimFrameData.NumRefSkelBones == 0)
246   Возвращает 0
248 Вызывает check(AnimFrameData.Transforms.Num() % AnimFrameData.NumRefSkelBones == 0)
249 Возвращает AnimFrameData.Transforms.Num() / AnimFrameData.NumRefSkelBones
```

<a id="sym-79941"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::GetFrameTransforms

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/TrainingDataProcessor.cpp, строка 252 · function

```
TArrayView<FTransform3f> UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::GetFrameTransforms(int32 FrameIndex)
```

AST · строки 252–258

```
254 Объявляет — const int32 NumBones = AnimFrameData.NumRefSkelBones;
255 Вызывает check(FrameIndex < GetNumFrames())
256 Вызывает check(NumBones > 0)
257 Возвращает TArrayView<FTransform3f>(&AnimFrameData.Transforms[NumBones * FrameIndex], NumBones)
```

<a id="sym-79942"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::GetFrameTransforms

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/TrainingDataProcessor.cpp, строка 260 · function

```
TConstArrayView<FTransform3f> UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::GetFrameTransforms(const TArray<FTransform3f> & Transforms,int32 FrameIndex) const
```

AST · строки 260–267

```
262 Объявляет — const int32 NumBones = AnimFrameData.NumRefSkelBones;
263 Вызывает check(Transforms.Num() == AnimFrameData.Transforms.Num())
264 Вызывает check(FrameIndex < GetNumFrames())
265 Вызывает check(NumBones > 0)
266 Возвращает TConstArrayView<FTransform3f>(&Transforms[NumBones * FrameIndex], NumBones)
```

<a id="sym-79943"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::GetFrameTransforms

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/TrainingDataProcessor.cpp, строка 269 · function

```
TConstArrayView<FTransform3f> UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::GetFrameTransforms(int32 FrameIndex) const
```

AST · строки 269–275

```
271 Объявляет — const int32 NumBones = AnimFrameData.NumRefSkelBones;
272 Вызывает check(FrameIndex < GetNumFrames())
273 Вызывает check(NumBones > 0)
274 Возвращает TConstArrayView<FTransform3f>(&AnimFrameData.Transforms[NumBones * FrameIndex], NumBones)
```

<a id="sym-79944"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::GetRefPoseTransforms

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/TrainingDataProcessor.cpp, строка 277 · function

```
TConstArrayView<FTransform3f> UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::GetRefPoseTransforms() const
```

AST · строки 277–282

```
279 Объявляет — const int32 NumBones = AnimFrameData.NumRefSkelBones;
280 Вызывает check(NumBones > 0)
281 Возвращает TConstArrayView<FTransform3f>(&AnimFrameData.Transforms[0], NumBones)
```

<a id="sym-79945"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::CalculateMeanError

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/TrainingDataProcessor.cpp, строка 284 · function

```
double UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::CalculateMeanError(const TConstArrayView<FTransform3f> PoseA,const TConstArrayView<FTransform3f> PoseB) const
```

AST · строки 284–303

```
286 Вызывает check(PoseA.Num() == PoseB.Num())
287 Вызывает check(PoseA.Num() == AnimFrameData.NumRefSkelBones)
289 Объявляет — double Sum = 0.0;
290 Цикл — for (int32 Index = 0; Index < AnimFrameData.BoneIndices.Num(); ++Index)
292   Объявляет — const int32 BoneIndex = AnimFrameData.BoneIndices[Index];
293   Объявляет — const FQuat RotA = FQuat(PoseA[BoneIndex].GetRotation());
294   Объявляет — const FQuat RotB = FQuat(PoseB[BoneIndex].GetRotation());
295   Обновляет Sum операцией += с FMath::Square(RotA.X - RotB.X)
296   Обновляет Sum операцией += с FMath::Square(RotA.Y - RotB.Y)
297   Обновляет Sum операцией += с FMath::Square(RotA.Z - RotB.Z)
298   Обновляет Sum операцией += с FMath::Square(RotA.W - RotB.W)
301 Объявляет — const double Mean = Sum / static_cast<double>(AnimFrameData.BoneIndices.Num() * 4);
302 Возвращает Mean
```

<a id="sym-79946"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::CalculateMeanError

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/TrainingDataProcessor.cpp, строка 305 · function

```
double UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::CalculateMeanError(int32 PreviousPoseIndex,int32 CurrentPoseIndex) const
```

AST · строки 305–313

```
307 Если (PreviousPoseIndex != -1)
309   Возвращает CalculateMeanError(GetFrameTransforms(PreviousPoseIndex), GetFrameTransforms(CurrentPoseIndex))
312 Возвращает CalculateMeanError(GetRefPoseTransforms(), GetFrameTransforms(CurrentPoseIndex))
```

<a id="sym-79947"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::FindBestFrameIndices

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/TrainingDataProcessor.cpp, строка 317 · function

```
TArray<int32> UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::FindBestFrameIndices(int32 MaxNumFrames,const FReferenceSkeleton & RefSkeleton) const
```

AST с фрагментами · строки 317–370

```
319 Объявляет — TArray<int32> BestFrames;
322 Объявляет — const int32 NumSampledFrames = GetNumFrames();
323 Объявляет — const int32 NumFramesToFind = FMath::Min(MaxNumFrames, NumSampledFrames);
324 Вызывает BestFrames.Reserve(NumFramesToFind)
325 Объявляет — int32 PreviousBestFrameIndex = -1;
327 Объявляет — TArray<double> FrameMeanErrors;
328 Вызывает FrameMeanErrors.SetNum(NumSampledFrames)
330 Объявляет — TArray<int32> FramesToCheck;
331 Вызывает FramesToCheck.SetNum(NumSampledFrames)
332 Цикл — for (int32 FrameIndex = 0; FrameIndex < NumSampledFrames; FrameIndex++)
334   Записывает в FramesToCheck[FrameIndex] значение FrameIndex
337 Объявляет — FScopedSlowTask Task(NumFramesToFind, LOCTEXT("FrameReductionText", "Reducing the number of frames"));
338 Вызывает Task.MakeDialogDelayed(1.0f, true)
340 Цикл — for (int32 FrameToFindIndex = 0; FrameToFindIndex < NumFramesToFind; ++FrameToFindIndex)
343   Вызывает check(FramesToCheck.Num() == FrameMeanErrors.Num())
344   Вызывает ParallelFor(TEXT("MLDeformer::TrainingDataProcessorAlgo::FindBestFrameIndices"), FramesToCheck.Num(), 5, [&](int32 Index) { const int32 FrameIndex = FramesToCheck[Index]; FrameMeanErrors[Index] = CalculateMeanError(PreviousBestFrameIndex, FrameIndex); })
351   Объявляет — const double* MaxDistancePtr = Algo::MaxElement(FrameMeanErrors);
352   Объявляет — const int32 MaxErrorFrameIndex = MaxDistancePtr - FrameMeanErrors.GetData();
353   Объявляет — const int32 BestSampledFrameIndex = FramesToCheck[MaxErrorFrameIndex];
356   Вызывает BestFrames.Add(BestSampledFrameIndex)
357   Вызывает FramesToCheck.RemoveAt(MaxErrorFrameIndex)
358   Вызывает FrameMeanErrors.Pop()
359   Записывает в PreviousBestFrameIndex значение BestSampledFrameIndex
361   Вызывает Task.EnterProgressFrame()
362   Если (Task.ShouldCancel())
364     Вызывает BestFrames.Empty()
365     Выходит из ближайшего цикла или switch — break;
369 Возвращает MoveTemp(BestFrames)
```

<a id="sym-79948"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::FindBestFrameIndices::__anoncf6134d20202

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/TrainingDataProcessor.cpp, строка 345 · function

```
UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::FindBestFrameIndices::__anoncf6134d20202(int32 Index)
```

Лямбда AST · строки 345–348

```
344 Захват лямбды — [&]
346 Объявляет — const int32 FrameIndex = FramesToCheck[Index];
347 Записывает в FrameMeanErrors[Index] значение CalculateMeanError(PreviousBestFrameIndex, FrameIndex)
```

<a id="sym-79949"></a>

## UE::MLDeformer::TrainingDataProcessor::__anoncf6134d20311::GenerateShuffledFrameArray

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/TrainingDataProcessor.cpp, строка 374 · function

```
TArray<int32> UE::MLDeformer::TrainingDataProcessor::__anoncf6134d20311::GenerateShuffledFrameArray(int32 NumFrames,const FRandomStream & RandomStream)
```

AST · строки 374–392

```
377 Объявляет — TArray<int32> ShuffledFrames;
378 Вызывает ShuffledFrames.SetNum(NumFrames)
379 Цикл — for (int32 FrameIndex = 0; FrameIndex < NumFrames; ++FrameIndex)
381   Записывает в ShuffledFrames[FrameIndex] значение FrameIndex
385 Цикл — for (int32 Index = NumFrames - 1; Index > 0; --Index)
387   Объявляет — const int32 RandomFrameIndex = RandomStream.RandRange(0, Index);
388   Вызывает ShuffledFrames.Swap(Index, RandomFrameIndex)
391 Возвращает MoveTemp(ShuffledFrames)
```

<a id="sym-79950"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::RemixPoses

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/TrainingDataProcessor.cpp, строка 395 · function

```
bool UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::RemixPoses(const UMLDeformerTrainingDataProcessorSettings & Settings,const FReferenceSkeleton & RefSkeleton)
```

AST · строки 395–432

```
399 Объявляет — const TArray<FTransform3f> OriginalTransforms = AnimFrameData.Transforms;
401 Объявляет — const FRandomStream RandomStream(Settings.RandomSeed);
402 Цикл — for (int32 BoneGroupIndex = 0; BoneGroupIndex < Settings.BoneGroups.Groups.Num(); ++BoneGroupIndex)
404   Объявляет — const FMLDeformerTrainingDataProcessorBoneGroup& BoneGroup = Settings.BoneGroups.Groups[BoneGroupIndex];
408   Объявляет — const TArray<int32> ShuffledFrames = GenerateShuffledFrameArray(GetNumFrames(), RandomStream);
411   Цикл — for (int32 Index = 0; Index < ShuffledFrames.Num(); ++Index)
415     Объявляет — const int32 ShuffledFrameIndex = ShuffledFrames[Index];
416     Объявляет — const TConstArrayView<FTransform3f> ShuffledFrameTransforms = GetFrameTransforms(OriginalTransforms, ShuffledFrameIndex);
417     Объявляет — TArrayView<FTransform3f> FrameTransforms = GetFrameTransforms(Index);
420     Перебор — for (const FName BoneName : BoneGroup.BoneNames)
422       Объявляет — const int32 RefSkelBoneIndex = RefSkeleton.FindBoneIndex(BoneName);
423       Если (RefSkelBoneIndex != INDEX_NONE)
425         Записывает в FrameTransforms[RefSkelBoneIndex] значение ShuffledFrameTransforms[RefSkelBoneIndex]
431 Возвращает true
```

<a id="sym-79951"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::SaveAnimationDataInAnimSequence

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/TrainingDataProcessor.cpp, строка 434 · function

```
bool UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::SaveAnimationDataInAnimSequence(const UMLDeformerTrainingDataProcessorSettings & Settings,const FReferenceSkeleton & RefSkeleton,const TArray<int32> & FramesToInclude)
```

AST · строки 434–497

```
438 Объявляет — UAnimSequence* OutputSequence = Settings.OutputAnimSequence.LoadSynchronous();
439 Если (!OutputSequence)
441   Возвращает false
444 Операция — (void)OutputSequence->MarkPackageDirty()
446 Вызывает check(RefSkeleton.GetNum() == AnimFrameData.NumRefSkelBones)
447 Объявляет — const int32 NumBones = AnimFrameData.NumRefSkelBones;
449 Объявляет — FScopedSlowTask Task(NumBones, LOCTEXT("SavingMessage", "Generating Animation Sequence"));
450 Вызывает Task.MakeDialogDelayed(1.0f, true)
453 Объявляет — IAnimationDataController& Controller = OutputSequence->GetController();
454 Вызывает Controller.InitializeModel()
455 Вызывает OutputSequence->ResetAnimation()
456 Объявляет — const int32 NumOutputFrames = FramesToInclude.IsEmpty() ? GetNumFrames() : FramesToInclude.Num();
457 Вызывает Controller.SetNumberOfFrames(NumOutputFrames, false)
458 Вызывает Controller.SetFrameRate(FFrameRate(30, 1), false)
461 Объявляет — TArray<FVector3f> PosKeys;
462 Объявляет — TArray<FQuat4f> RotKeys;
463 Объявляет — TArray<FVector3f> ScaleKeys;
464 Вызывает PosKeys.SetNumUninitialized(NumOutputFrames, EAllowShrinking::No)
465 Вызывает RotKeys.SetNumUninitialized(NumOutputFrames, EAllowShrinking::No)
466 Вызывает ScaleKeys.SetNumUninitialized(NumOutputFrames, EAllowShrinking::No)
469 Вызывает Controller.OpenBracket(LOCTEXT("CreateNewAnimBracket", "Create Anim Sequence"))
470 Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
472   Объявляет — const FName BoneName = RefSkeleton.GetBoneName(BoneIndex);
475   Цикл — for (int32 Index = 0; Index < NumOutputFrames; ++Index)
477     Объявляет — const int32 FrameIndex = FramesToInclude.IsEmpty() ? Index : FramesToInclude[Index];
478     Объявляет — const TConstArrayView<FTransform3f> FrameTransforms = GetFrameTransforms(FrameIndex);
479     Объявляет — const FTransform3f& Transform = FrameTransforms[BoneIndex];
481     Записывает в PosKeys[Index] значение AnimFrameData.RefPoseTransforms[BoneIndex].GetTranslation()
482     Записывает в RotKeys[Index] значение Transform.GetRotation()
483     Записывает в ScaleKeys[Index] значение AnimFrameData.RefPoseTransforms[BoneIndex].GetScale3D()
486   Вызывает Controller.AddBoneCurve(BoneName, false)
487   Вызывает Controller.SetBoneTrackKeys(BoneName, PosKeys, RotKeys, ScaleKeys, false)
489   Вызывает Task.EnterProgressFrame()
491 Вызывает Controller.CloseBracket()
493 Вызывает Controller.NotifyPopulated()
494 Вызывает OutputSequence->RefreshCacheData()
496 Возвращает true
```

<a id="sym-79952"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessorSettingsDetailCustomization::MakeInstance

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/TrainingDataProcessorSettingsDetailCustomization.cpp, строка 27 · function

```
TSharedRef<IDetailCustomization> UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessorSettingsDetailCustomization::MakeInstance()
```

AST · строки 27–30

```
29 Возвращает MakeShareable(new FTrainingDataProcessorSettingsDetailCustomization())
```

<a id="sym-79953"></a>

## UE::MLDeformer::TrainingDataProcessor::__anon05067aaf0111::GetFolderFromPackagePath

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/TrainingDataProcessorSettingsDetailCustomization.cpp, строка 34 · function

```
bool UE::MLDeformer::TrainingDataProcessor::__anon05067aaf0111::GetFolderFromPackagePath(const FString & PackagePath,FString & OutFolderPath)
```

AST · строки 34–44

```
36 Объявляет — int32 LastSlashIndex = INDEX_NONE;
37 Если (PackagePath.FindLastChar('/', LastSlashIndex) && LastSlashIndex != INDEX_NONE)
39   Записывает в OutFolderPath значение PackagePath.Left(LastSlashIndex)
40   Возвращает true
43 Возвращает false
```

<a id="sym-79954"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessorSettingsDetailCustomization::CustomizeDetails

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/TrainingDataProcessorSettingsDetailCustomization.cpp, строка 47 · function

```
void UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessorSettingsDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 47–163

```
49 Объявляет — IDetailCategoryBuilder& OutputCategory = DetailBuilder.EditCategory("Output");
50 Объявляет — IDetailCategoryBuilder& InputAnimCategory = DetailBuilder.EditCategory("Input Animations");
51 Объявляет — IDetailCategoryBuilder& FrameReductionCategory = DetailBuilder.EditCategory("Frame Reduction");
54 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
55 Вызывает DetailBuilder.GetObjectsBeingCustomized(Objects)
56 Если (Objects.Num() == 1 && Objects[0] != nullptr)
58   Записывает в TrainingDataProcessorSettings значение Cast<UMLDeformerTrainingDataProcessorSettings>(Objects[0].Get())
59   Вызывает check(TrainingDataProcessorSettings.Get())
63 Объявляет — const FName PropertyName = GET_MEMBER_NAME_CHECKED(UMLDeformerTrainingDataProcessorSettings, OutputAnimSequence);
64 Объявляет — TSharedPtr<IPropertyHandle> OutputAnimSequencePropertyHandle = DetailBuilder.GetProperty(PropertyName);
65 Вызывает DetailBuilder.HideProperty(OutputAnimSequencePropertyHandle)
67 Операция — OutputCategory.AddCustomRow(FText::FromString("SkeletonMismatchErrorRow")) .Visibility(TAttribute<EVisibility>::CreateSP( this, &FTrainingDataProcessorSettingsDetailCustomization::GetSkeletonMismatchErrorVisibility)) .WholeRowContent() [ SNew(SBox) .Padding(FMargin(0.0f, 4.0f)) [ SNew(SWarningOrErrorBox) .MessageStyle(EMessageStyle::Error) .Message(LOCTEXT("SkeletonMismatchError", "The output anim sequence skeleton does not match the model's skeleton.")) ] ]
83 Операция — OutputCategory.AddCustomRow(FText::FromName(PropertyName)) .NameContent() [ OutputAnimSequencePropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SObjectPropertyEntryBox) .PropertyHandle(OutputAnimSequencePropertyHandle) .AllowedClass(UAnimSequence::StaticClass()) .ObjectPath_Lambda([this]() { return TrainingDataProcessorSettings->OutputAnimSequence.LoadSynchronous() ? TrainingDataProcessorSettings->OutputAnimSequence->GetPathName() : FString(); }) .ThumbnailPool(DetailBuilder.GetThumbnailPool()) .OnShouldFilterAsset(this, &FTrainingDataProcessorSettingsDetailCustomization::FilterAnimSequences) ] + SHorizontalBox::Slot() .Padding(FMargin(8.0f, 2.0f, 2.0f, 2.0f)) .MaxWidth(200) .VAlign(VAlign_Center) [ SNew(SButton) .Text(FText::FromString("Create New")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked(this, &FTrainingDataProcessorSettingsDetailCustomization::OnCreateNewButtonClicked) ] ]
120 Операция — InputAnimCategory.AddCustomRow(FText::FromString("NoInputAnimsWarning")) .Visibility(TAttribute<EVisibility>::CreateSP( this, &FTrainingDataProcessorSettingsDetailCustomization::GetNoFramesWarningVisibility)) .WholeRowContent() [ SNew(SBox) .Padding(FMargin(0.0f, 4.0f)) [ SNew(SWarningOrErrorBox) .MessageStyle(EMessageStyle::Warning) .Message(LOCTEXT("NoInputFramesError", "Please add some input animations to sample frames from.")) ] ]
135 Вызывает InputAnimCategory.AddProperty( GET_MEMBER_NAME_CHECKED(UMLDeformerTrainingDataProcessorSettings, AnimList), UMLDeformerTrainingDataProcessorSettings::StaticClass()) .DisplayName(FText::Format(LOCTEXT("InputAnimsFrameCountString", "Animation List ({0} Frames)"), GetTotalNumInputFrames()))
141 Объявляет — TSharedPtr<IPropertyHandle> InputAnimsArrayPropertyHandle = DetailBuilder.GetProperty( GET_MEMBER_NAME_CHECKED(UMLDeformerTrainingDataProcessorSettings, AnimList));
143 Если (InputAnimsArrayPropertyHandle.IsValid())
145   Вызывает InputAnimsArrayPropertyHandle->SetOnPropertyValueChanged( FSimpleDelegate::CreateStatic(&FTrainingDataProcessorSettingsDetailCustomization::Refresh, &DetailBuilder))
150 Операция — FrameReductionCategory.AddCustomRow(FText::FromString("NoInputBonesWarning")) .Visibility(TAttribute<EVisibility>::CreateSP( this, &FTrainingDataProcessorSettingsDetailCustomization::GetNoInputBonesWarningVisibility)) .WholeRowContent() [ SNew(SBox) .Padding(FMargin(0.0f, 4.0f)) [ SNew(SWarningOrErrorBox) .MessageStyle(EMessageStyle::Warning) .Message(LOCTEXT("NoInputBonesError", "Please add input bones.")) ] ]
```

<a id="sym-79955"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessorSettingsDetailCustomization::CustomizeDetails::__anon05067aaf0202

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/TrainingDataProcessorSettingsDetailCustomization.cpp, строка 98 · function

```
UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessorSettingsDetailCustomization::CustomizeDetails::__anon05067aaf0202()
```

Лямбда AST · строки 98–102

```
97 Захват лямбды — [this]
99 Возвращает TrainingDataProcessorSettings->OutputAnimSequence.LoadSynchronous() ? TrainingDataProcessorSettings->OutputAnimSequence->GetPathName() : FString()
```

<a id="sym-79956"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessorSettingsDetailCustomization::GetNoInputBonesWarningVisibility

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/TrainingDataProcessorSettingsDetailCustomization.cpp, строка 165 · function

```
EVisibility UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessorSettingsDetailCustomization::GetNoInputBonesWarningVisibility() const
```

AST · строки 165–174

```
167 Если (TrainingDataProcessorSettings.IsValid())
169   Возвращает (TrainingDataProcessorSettings->bReduceFrames && TrainingDataProcessorSettings->BoneList.BoneNames.IsEmpty()) ? EVisibility::Visible : EVisibility::Collapsed
173 Возвращает EVisibility::Collapsed
```

<a id="sym-79957"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessorSettingsDetailCustomization::GetNoFramesWarningVisibility

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/TrainingDataProcessorSettingsDetailCustomization.cpp, строка 176 · function

```
EVisibility UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessorSettingsDetailCustomization::GetNoFramesWarningVisibility() const
```

AST · строки 176–179

```
178 Возвращает GetTotalNumInputFrames() > 0 ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-79958"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessorSettingsDetailCustomization::GetTotalNumInputFrames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/TrainingDataProcessorSettingsDetailCustomization.cpp, строка 181 · function

```
int32 UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessorSettingsDetailCustomization::GetTotalNumInputFrames() const
```

AST · строки 181–204

```
183 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
184 Объявляет — int32 TotalNumFrames = 0;
185 Если (TrainingDataProcessorSettings.IsValid())
187   Перебор — for (const FMLDeformerTrainingDataProcessorAnim& Anim : TrainingDataProcessorSettings->AnimList)
189     Если (Anim.bEnabled)
191       Объявляет — const FAssetData AssetData = AssetRegistryModule.Get().GetAssetByObjectPath(Anim.AnimSequence.ToSoftObjectPath());
192       Если (AssetData.IsValid())
194         Объявляет — const FAssetTagValueRef Tag = AssetData.TagsAndValues.FindTag(TEXT("Number Of Frames"));
195         Если (Tag.IsSet())
197           Обновляет TotalNumFrames операцией += с FCString::Atoi(*Tag.GetValue())
203 Возвращает TotalNumFrames
```

<a id="sym-79959"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessorSettingsDetailCustomization::Refresh

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/TrainingDataProcessorSettingsDetailCustomization.cpp, строка 206 · function

```
void UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessorSettingsDetailCustomization::Refresh(IDetailLayoutBuilder * DetailBuilder)
```

AST · строки 206–212

```
208 Если (DetailBuilder)
210   Вызывает DetailBuilder->ForceRefreshDetails()
```

<a id="sym-79960"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessorSettingsDetailCustomization::FindDefaultAnimSequencePath

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/TrainingDataProcessorSettingsDetailCustomization.cpp, строка 214 · function

```
FString UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessorSettingsDetailCustomization::FindDefaultAnimSequencePath(const UMLDeformerModel * Model)
```

AST · строки 214–258

```
218 Если (Model)
220   Объявляет — FString Folder;
221   Объявляет — const UMLDeformerGeomCacheModel* GeomCacheModel = Cast<UMLDeformerGeomCacheModel>(Model);
222   Если (GeomCacheModel)
225     Перебор — for (const FMLDeformerGeomCacheTrainingInputAnim& Anim : GeomCacheModel->GetTrainingInputAnims())
227       Если (Anim.GetAnimSequenceSoftObjectPtr().ToSoftObjectPath().IsValid())
229         Если (GetFolderFromPackagePath(Anim.GetAnimSequenceSoftObjectPtr().GetLongPackageName(), Folder))
231           Возвращает Folder
238   Объявляет — const UMLDeformerTrainingDataProcessorSettings* Settings = Model->GetTrainingDataProcessorSettings();
239   Если (Settings)
241     Перебор — for (const FMLDeformerTrainingDataProcessorAnim& Anim : Settings->AnimList)
243       Если (GetFolderFromPackagePath(Anim.AnimSequence.GetLongPackageName(), Folder))
245         Возвращает Folder
251   Если (GetFolderFromPackagePath(Model->GetPathName(nullptr), Folder))
253     Возвращает Folder
257 Возвращает FString("/Game")
```

<a id="sym-79961"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessorSettingsDetailCustomization::OnCreateNewButtonClicked

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/TrainingDataProcessorSettingsDetailCustomization.cpp, строка 260 · function

```
FReply UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessorSettingsDetailCustomization::OnCreateNewButtonClicked() const
```

AST · строки 260–337

```
263 Объявляет — TStrongObjectPtr<UMLDeformerTrainingDataProcessorSettings> StrongSettings = TrainingDataProcessorSettings.Pin();
264 Вызывает check(StrongSettings)
265 Объявляет — USkeleton* Skeleton = nullptr;
266 Объявляет — UMLDeformerModel* Model = Cast<UMLDeformerModel>(StrongSettings->GetOuter());
267 Если (Model)
269   Записывает в Skeleton значение Model->GetSkeletalMesh() ? Model->GetSkeletalMesh()->GetSkeleton() : nullptr
273 Объявляет — const FText MessageTitle = LOCTEXT("MessageBoxTitle", "Training Data Processor");
274 Если (!Skeleton)
276   Вызывает FMessageDialog::Open(EAppMsgCategory::Error, EAppMsgType::Ok, LOCTEXT("FailMessage", "Cannot create new anim sequence as we don't have a skeleton to assign.\nPlease make sure you select a skeletal mesh in your model."), MessageTitle)
280   Возвращает FReply::Handled()
284 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
285 Объявляет — FSaveAssetDialogConfig SaveAssetConfig;
286 Записывает в SaveAssetConfig.DialogTitleOverride значение LOCTEXT("CreateWindowTitle", "Create New Animation Sequence Asset")
287 Записывает в SaveAssetConfig.DefaultPath значение FindDefaultAnimSequencePath(Model)
288 Записывает в SaveAssetConfig.DefaultAssetName значение TEXT("NewAnimSequence")
289 Записывает в SaveAssetConfig.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::Type::Disallow
290 Объявляет — const FString SaveObjectPath = ContentBrowserModule.Get().CreateModalSaveAssetDialog(SaveAssetConfig);
291 Если (SaveObjectPath.IsEmpty())
293   Вызывает UE_LOGF(LogMLDeformer, Warning, "User canceled the save dialog.")
294   Возвращает FReply::Handled()
298 Объявляет — FString PackageName;
299 Объявляет — FString AssetName;
300 Вызывает SaveObjectPath.Split(TEXT("."), &PackageName, &AssetName)
301 Объявляет — UPackage* Package = CreatePackage(*PackageName);
302 Если (!Package)
304   Вызывает FMessageDialog::Open(EAppMsgCategory::Error, EAppMsgType::Ok, LOCTEXT("CreatePackageFailMessage", "Failed to create the package."), MessageTitle)
306   Возвращает FReply::Handled()
308 Вызывает Package->FullyLoad()
311 Объявляет — UAnimSequence* NewAnimSequence = NewObject<UAnimSequence>(Package, FName(*AssetName), RF_Public | RF_Standalone);
312 Если (NewAnimSequence)
315   Вызывает NewAnimSequence->SetSkeleton(Skeleton)
316   Вызывает NewAnimSequence->SetPreviewMesh(Model->GetSkeletalMesh())
317   Вызывает NewAnimSequence->GetController().InitializeModel()
319   Вызывает NewAnimSequence->RefreshCacheData()
320   Операция — (void)Package->MarkPackageDirty()
321   Вызывает FAssetRegistryModule::AssetCreated(NewAnimSequence)
325   Записывает в StrongSettings->OutputAnimSequence значение NewAnimSequence
326   Вызывает UE_LOGF(LogMLDeformer, Display, "Successfully created AnimSequence asset at: %ls", *SaveObjectPath)
328 Иначе
330   Вызывает FMessageDialog::Open(EAppMsgCategory::Error, EAppMsgType::Ok, LOCTEXT("AnimCreationErrorMessage", "Failed to create new Anim Sequence. Please check the log for more details."), MessageTitle)
333   Вызывает UE_LOGF(LogMLDeformer, Error, "Failed to create the anim instance asset at: %ls", *SaveObjectPath)
336 Возвращает FReply::Handled()
```

<a id="sym-79962"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessorSettingsDetailCustomization::FilterAnimSequences

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/TrainingDataProcessorSettingsDetailCustomization.cpp, строка 339 · function

```
bool UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessorSettingsDetailCustomization::FilterAnimSequences(const FAssetData & AssetData) const
```

AST · строки 339–348

```
341 Объявляет — const USkeleton* Skeleton = TrainingDataProcessorSettings.IsValid() ? TrainingDataProcessorSettings->FindSkeleton() : nullptr;
342 Если (Skeleton && Skeleton->IsCompatibleForEditor(AssetData))
344   Возвращает false
347 Возвращает true
```

<a id="sym-79963"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessorSettingsDetailCustomization::GetSkeletonMismatchErrorVisibility

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/TrainingDataProcessorSettingsDetailCustomization.cpp, строка 350 · function

```
EVisibility UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessorSettingsDetailCustomization::GetSkeletonMismatchErrorVisibility() const
```

AST · строки 350–375

```
353 Если (TrainingDataProcessorSettings.IsValid())
355   Объявляет — const USkeleton* ModelSkeleton = TrainingDataProcessorSettings->FindSkeleton();
358   Объявляет — USkeleton* OutputAnimSkeleton = nullptr;
359   Если (TrainingDataProcessorSettings->OutputAnimSequence.IsValid())
361     Если (TrainingDataProcessorSettings->OutputAnimSequence.LoadSynchronous())
363       Записывает в OutputAnimSkeleton значение TrainingDataProcessorSettings->OutputAnimSequence->GetSkeleton()
368   Если (ModelSkeleton && OutputAnimSkeleton && ModelSkeleton != OutputAnimSkeleton)
370     Возвращает EVisibility::Visible
374 Возвращает EVisibility::Collapsed
```

<a id="sym-79964"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessorToolTabSummoner::FTrainingDataProcessorToolTabSummoner

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/TrainingDataProcessorTool.cpp, строка 27 · function

```
UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessorToolTabSummoner::FTrainingDataProcessorToolTabSummoner(const TSharedRef<FMLDeformerEditorToolkit> & InEditor)
```

AST · строки 27–35

```
28 Инициализирует — : FWorkflowTabFactory(TrainingDataProcessorToolName, InEditor)
30 Записывает в bIsSingleton значение true
31 Записывает в TabRole значение ETabRole::NomadTab
32 Записывает в TabLabel значение LOCTEXT("TabLabel", "Training Data")
33 Записывает в ViewMenuDescription значение TrainingDataProcessorToolTip
34 Записывает в ViewMenuTooltip значение TrainingDataProcessorToolTip
```

<a id="sym-79965"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessorToolTabSummoner::~FTrainingDataProcessorToolTabSummoner

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/TrainingDataProcessorTool.cpp, строка 37 · prototype

```
UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessorToolTabSummoner::~FTrainingDataProcessorToolTabSummoner()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-79966"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessorToolTabSummoner::CreateTabBody

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/TrainingDataProcessorTool.cpp, строка 39 · function

```
TSharedRef<SWidget> UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessorToolTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 39–64

```
41 Объявляет — TSharedPtr<FMLDeformerEditorToolkit> Toolkit = StaticCastSharedPtr<FMLDeformerEditorToolkit>(HostingApp.Pin());
42 Если (!Toolkit.IsValid())
44   Возвращает SNullWidget::NullWidget
47 Объявляет — TSharedPtr<FMLDeformerEditorModel> EditorModel = Toolkit->GetActiveModelPointer().Pin();
48 Если (!EditorModel.IsValid())
50   Возвращает SNullWidget::NullWidget
54 Объявляет — UMLDeformerModel* Model = EditorModel->GetModel();
55 Если (!Model->GetTrainingDataProcessorSettings())
57   Объявляет — UMLDeformerTrainingDataProcessorSettings* TrainingDataProcessorSettings = NewObject<UMLDeformerTrainingDataProcessorSettings>( Model, NAME_None, RF_Transactional);
59   Вызывает Model->SetTrainingDataProcessorSettings(TrainingDataProcessorSettings)
62 Возвращает SNew(STrainingDataProcessorMainWidget) .Model(Model)
```

<a id="sym-79967"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessorToolTabSummoner::CreateTabToolTipWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/TrainingDataProcessorTool.cpp, строка 66 · function

```
TSharedPtr<SToolTip> UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessorToolTabSummoner::CreateTabToolTipWidget(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 66–73

```
68 Возвращает IDocumentation::Get()->CreateToolTip( TrainingDataProcessorToolTip, nullptr, TEXT("Shared/Editors/Persona"), "TrainingDataProcessorTool_Window")
```

<a id="sym-79968"></a>

## UE::MLDeformer::TrainingDataProcessor::FMLDeformerTrainingDataProcessorToolsMenuExtender::GetMenuEntry

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/TrainingDataProcessorTool.cpp, строка 82 · function

```
FMenuEntryParams UE::MLDeformer::TrainingDataProcessor::FMLDeformerTrainingDataProcessorToolsMenuExtender::GetMenuEntry(FMLDeformerEditorToolkit & Toolkit) const
```

AST · строки 82–98

```
84 Объявляет — FMenuEntryParams Params;
85 Записывает в Params.DirectActions значение FUIAction( FExecuteAction::CreateLambda([this, &Toolkit]() { Toolkit.GetAssociatedTabManager()->TryInvokeTab(TrainingDataProcessorToolName); }), FCanExecuteAction::CreateLambda([]() { return true; }) )
95 Записывает в Params.LabelOverride значение FText::FromName(TrainingDataProcessorToolName)
96 Записывает в Params.ToolTipOverride значение TrainingDataProcessorToolTip
97 Возвращает Params
```

<a id="sym-79969"></a>

## UE::MLDeformer::TrainingDataProcessor::FMLDeformerTrainingDataProcessorToolsMenuExtender::GetMenuEntry::__anonfeb123100102

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/TrainingDataProcessorTool.cpp, строка 87 · function

```
UE::MLDeformer::TrainingDataProcessor::FMLDeformerTrainingDataProcessorToolsMenuExtender::GetMenuEntry::__anonfeb123100102()
```

Лямбда AST · строки 87–89

```
86 Захват лямбды — [this, &Toolkit]
88 Вызывает Toolkit.GetAssociatedTabManager()->TryInvokeTab(TrainingDataProcessorToolName)
```

<a id="sym-79970"></a>

## UE::MLDeformer::TrainingDataProcessor::FMLDeformerTrainingDataProcessorToolsMenuExtender::GetMenuEntry::__anonfeb123100202

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/TrainingDataProcessorTool.cpp, строка 91 · function

```
UE::MLDeformer::TrainingDataProcessor::FMLDeformerTrainingDataProcessorToolsMenuExtender::GetMenuEntry::__anonfeb123100202()
```

Лямбда AST · строки 91–93

```
90 Захват лямбды — []
92 Возвращает true
```

<a id="sym-79971"></a>

## UE::MLDeformer::TrainingDataProcessor::FMLDeformerTrainingDataProcessorToolsMenuExtender::GetTabSummoner

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/TrainingDataProcessorTool.cpp, строка 100 · function

```
TSharedPtr<FWorkflowTabFactory> UE::MLDeformer::TrainingDataProcessor::FMLDeformerTrainingDataProcessorToolsMenuExtender::GetTabSummoner(const TSharedRef<FMLDeformerEditorToolkit> & Toolkit) const
```

AST · строки 100–103

```
102 Возвращает MakeShared<FTrainingDataProcessorToolTabSummoner>(Toolkit)
```

<a id="sym-79972"></a>

## UE::MLDeformer::TrainingDataProcessor::RegisterTool

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/TrainingDataProcessorTool.cpp, строка 107 · function

```
void UE::MLDeformer::TrainingDataProcessor::RegisterTool()
```

AST · строки 107–110

```
109 Вызывает FMLDeformerEditorToolkit::AddToolsMenuExtender(MakeUnique<FMLDeformerTrainingDataProcessorToolsMenuExtender>())
```

<a id="sym-79973"></a>

## UE::MLDeformer::TrainingDataProcessor::FindSkeletonForProperty

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/TrainingDataProcessorTool.cpp, строка 112 · function

```
USkeleton * UE::MLDeformer::TrainingDataProcessor::FindSkeletonForProperty(const TSharedPtr<IPropertyHandle> & PropertyHandle)
```

AST · строки 112–157

```
114 Если (!PropertyHandle.IsValid())
116   Возвращает nullptr
119 Объявляет — TArray<UObject*> Objects;
120 Вызывает PropertyHandle->GetOuterObjects(Objects)
122 Объявляет — auto FindSkeletonForObject = [&PropertyHandle](UObject* InObject) -> USkeleton* { for (; InObject; InObject = InObject->GetOuter()) { if (USkeletalMesh* SkeletalMesh = Cast<USkeletalMesh>(InObject)) { return SkeletalMesh->GetSkeleton(); } if (const UAnimationAsset* AnimationAsset = Cast<UAnimationAsset>(InObject)) { if (AnimationAsset->IsAsset()) { return AnimationAsset->GetSkeleton(); } } if (IBoneReferenceSkeletonProvider* SkeletonProvider = Cast<IBoneReferenceSkeletonProvider>(InObject)) { bool bInvalidSkeletonIsError = false; return SkeletonProvider->GetSkeleton(bInvalidSkeletonIsError, PropertyHandle.Get()); } } return nullptr; };
148 Перебор — for (UObject* Object : Objects)
150   Если (USkeleton* Skeleton = FindSkeletonForObject(Object))
152     Возвращает Skeleton
156 Возвращает nullptr
```

<a id="sym-79974"></a>

## UE::MLDeformer::TrainingDataProcessor::FindSkeletonForProperty::__anonfeb123100302

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/Tools/TrainingDataProcessor/TrainingDataProcessorTool.cpp, строка 122 · function

```
USkeleton * UE::MLDeformer::TrainingDataProcessor::FindSkeletonForProperty::__anonfeb123100302(UObject* InObject)
```

Лямбда AST · строки 122–146

```
122 Захват лямбды — [&PropertyHandle]
123 Цикл — for (; InObject; InObject = InObject->GetOuter())
125   Если (USkeletalMesh* SkeletalMesh = Cast<USkeletalMesh>(InObject))
127     Возвращает SkeletalMesh->GetSkeleton()
130   Если (const UAnimationAsset* AnimationAsset = Cast<UAnimationAsset>(InObject))
132     Если (AnimationAsset->IsAsset())
134       Возвращает AnimationAsset->GetSkeleton()
138   Если (IBoneReferenceSkeletonProvider* SkeletonProvider = Cast<IBoneReferenceSkeletonProvider>(InObject))
140     Объявляет — bool bInvalidSkeletonIsError = false;
141     Возвращает SkeletonProvider->GetSkeleton(bInvalidSkeletonIsError, PropertyHandle.Get())
145 Возвращает nullptr
```

<a id="sym-79975"></a>

## UE::MLDeformer::FMLDeformerApplicationMode::FMLDeformerApplicationMode

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerApplicationMode.h, строка 28 · prototype

```
UE_API UE::MLDeformer::FMLDeformerApplicationMode::FMLDeformerApplicationMode(TSharedRef<FWorkflowCentricApplication> InHostingApp,TSharedRef<IPersonaPreviewScene> InPreviewScene)
```

[Разбор связанной реализации](symbols-0079.md#sym-78954)

<a id="sym-79976"></a>

## UE::MLDeformer::FMLDeformerApplicationMode::RegisterTabFactories

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerApplicationMode.h, строка 31 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerApplicationMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

[Разбор связанной реализации](symbols-0079.md#sym-78955)

Комментарий исходника

```
FApplicationMode overrides.
```

<a id="sym-79977"></a>

## UMLDeformerFactory::UMLDeformerFactory

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerAssetFactory.h, строка 22 · prototype

```
UE_API UMLDeformerFactory::UMLDeformerFactory()
```

[Разбор связанной реализации](symbols-0079.md#sym-78968)

<a id="sym-79978"></a>

## UMLDeformerFactory::GetDisplayName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerAssetFactory.h, строка 25 · prototype

```
UE_API FText UMLDeformerFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78972)

Комментарий исходника

```
UFactory overrides.
```

<a id="sym-79979"></a>

## UMLDeformerFactory::GetMenuCategories

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerAssetFactory.h, строка 26 · prototype

```
UE_API uint32 UMLDeformerFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78973)

<a id="sym-79980"></a>

## UMLDeformerFactory::GetToolTip

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerAssetFactory.h, строка 27 · prototype

```
UE_API FText UMLDeformerFactory::GetToolTip() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78974)

<a id="sym-79981"></a>

## UMLDeformerFactory::GetDefaultNewAssetName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerAssetFactory.h, строка 28 · prototype

```
UE_API FString UMLDeformerFactory::GetDefaultNewAssetName() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78975)

<a id="sym-79982"></a>

## UMLDeformerFactory::FactoryCreateNew

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerAssetFactory.h, строка 29 · prototype

```
UE_API UObject * UMLDeformerFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0079.md#sym-78969)

<a id="sym-79983"></a>

## UMLDeformerFactory::ConfigureProperties

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerAssetFactory.h, строка 30 · prototype

```
UE_API bool UMLDeformerFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0079.md#sym-78971)

<a id="sym-79984"></a>

## UMLDeformerFactory::ShouldShowInNewMenu

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerAssetFactory.h, строка 31 · prototype

```
UE_API bool UMLDeformerFactory::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78970)

<a id="sym-79985"></a>

## UMLDeformerFactory::GetMenuCategorySubMenus

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerAssetFactory.h, строка 32 · prototype

```
UE_API const TArray<FText> & UMLDeformerFactory::GetMenuCategorySubMenus() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78976)

<a id="sym-79986"></a>

## UE::MLDeformer::FMLDeformerCurveReferenceCustomization::MakeInstance

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerCurveReferenceCustomization.h, строка 23 · prototype

```
UE_API TSharedRef<IPropertyTypeCustomization> UE::MLDeformer::FMLDeformerCurveReferenceCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0079.md#sym-78977)

<a id="sym-79987"></a>

## UE::MLDeformer::FMLDeformerCurveReferenceCustomization::CustomizeHeader

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerCurveReferenceCustomization.h, строка 26 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerCurveReferenceCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0079.md#sym-78978)

Комментарий исходника

```
IPropertyTypeCustomization overrides.
```

<a id="sym-79988"></a>

## UE::MLDeformer::FMLDeformerCurveReferenceCustomization::CustomizeChildren

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerCurveReferenceCustomization.h, строка 27 · function

```
void UE::MLDeformer::FMLDeformerCurveReferenceCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-79989"></a>

## UE::MLDeformer::FMLDeformerCurveReferenceCustomization::SetSkeleton

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerCurveReferenceCustomization.h, строка 31 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerCurveReferenceCustomization::SetSkeleton(TSharedRef<IPropertyHandle> StructPropertyHandle)
```

[Разбор связанной реализации](symbols-0079.md#sym-78979)

<a id="sym-79990"></a>

## UE::MLDeformer::FMLDeformerCurveReferenceCustomization::SetPropertyHandle

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerCurveReferenceCustomization.h, строка 32 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerCurveReferenceCustomization::SetPropertyHandle(TSharedRef<IPropertyHandle> StructPropertyHandle)
```

[Разбор связанной реализации](symbols-0079.md#sym-78981)

<a id="sym-79991"></a>

## UE::MLDeformer::FMLDeformerCurveReferenceCustomization::FindStructMemberProperty

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerCurveReferenceCustomization.h, строка 33 · prototype

```
UE_API TSharedPtr<IPropertyHandle> UE::MLDeformer::FMLDeformerCurveReferenceCustomization::FindStructMemberProperty(TSharedRef<IPropertyHandle> PropertyHandle,const FName & PropertyName)
```

[Разбор связанной реализации](symbols-0079.md#sym-78980)

<a id="sym-79992"></a>

## UE::MLDeformer::FMLDeformerCurveReferenceCustomization::OnCurveSelectionChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerCurveReferenceCustomization.h, строка 42 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerCurveReferenceCustomization::OnCurveSelectionChanged(const FString & Name)
```

[Разбор связанной реализации](symbols-0079.md#sym-78982)

<a id="sym-79993"></a>

## UE::MLDeformer::FMLDeformerCurveReferenceCustomization::OnGetSelectedCurve

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerCurveReferenceCustomization.h, строка 43 · prototype

```
UE_API FString UE::MLDeformer::FMLDeformerCurveReferenceCustomization::OnGetSelectedCurve() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78983)

<a id="sym-79994"></a>

## UE::MLDeformer::FMLDeformerCurveReferenceCustomization::OnGetSkeletalMesh

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerCurveReferenceCustomization.h, строка 44 · prototype

```
UE_API USkeletalMesh * UE::MLDeformer::FMLDeformerCurveReferenceCustomization::OnGetSkeletalMesh() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78984)

<a id="sym-79995"></a>

## UE::MLDeformer::FMLDeformerEditorActor::FMLDeformerEditorActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorActor.h, строка 79 · prototype

```
UE_API UE::MLDeformer::FMLDeformerEditorActor::FMLDeformerEditorActor(const FConstructSettings & Settings)
```

[Разбор связанной реализации](symbols-0079.md#sym-78985)

<a id="sym-79996"></a>

## UE::MLDeformer::FMLDeformerEditorActor::~FMLDeformerEditorActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorActor.h, строка 80 · prototype

```
UE_API UE::MLDeformer::FMLDeformerEditorActor::~FMLDeformerEditorActor()
```

[Разбор связанной реализации](symbols-0079.md#sym-78986)

<a id="sym-79997"></a>

## UE::MLDeformer::FMLDeformerEditorActor::SetVisibility

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorActor.h, строка 83 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorActor::SetVisibility(bool bIsVisible)
```

[Разбор связанной реализации](symbols-0079.md#sym-78987)

Комментарий исходника

```
Main methods you can override.
```

<a id="sym-79998"></a>

## UE::MLDeformer::FMLDeformerEditorActor::IsVisible

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorActor.h, строка 84 · prototype

```
UE_API bool UE::MLDeformer::FMLDeformerEditorActor::IsVisible() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78988)

<a id="sym-79999"></a>

## UE::MLDeformer::FMLDeformerEditorActor::SetPlayPosition

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorActor.h, строка 85 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorActor::SetPlayPosition(float TimeInSeconds,bool bAutoPause=true)
```

[Разбор связанной реализации](symbols-0079.md#sym-78991)

<a id="sym-80000"></a>

## UE::MLDeformer::FMLDeformerEditorActor::GetPlayPosition

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorActor.h, строка 86 · prototype

```
UE_API float UE::MLDeformer::FMLDeformerEditorActor::GetPlayPosition() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78992)

