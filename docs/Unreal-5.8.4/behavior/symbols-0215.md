# Записи 214001–215000

[По модулям](README.md) · [Предыдущий том](symbols-0214.md) · [Следующий том](symbols-0216.md)

<a id="sym-214001"></a>

## FIKRetargetPreviewPropOp::GetSettingsType

Plugins/Experimental/Animation/RelativeIKOp/Source/PreviewPropOp/Private/PreviewPropOp.cpp, строка 217 · function

```
const UScriptStruct * FIKRetargetPreviewPropOp::GetSettingsType() const
```

Возвращает результат FIKRetargetPreviewPropOpSettings::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–220

```
219 Возвращает FIKRetargetPreviewPropOpSettings::StaticStruct()
```

<a id="sym-214002"></a>

## FIKRetargetPreviewPropOp::GetType

Plugins/Experimental/Animation/RelativeIKOp/Source/PreviewPropOp/Private/PreviewPropOp.cpp, строка 222 · function

```
const UScriptStruct * FIKRetargetPreviewPropOp::GetType() const
```

Возвращает результат FIKRetargetPreviewPropOp::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–225

```
224 Возвращает FIKRetargetPreviewPropOp::StaticStruct()
```

<a id="sym-214003"></a>

## FIKRetargetPreviewPropOp::ApplyBoneMap

Plugins/Experimental/Animation/RelativeIKOp/Source/PreviewPropOp/Private/PreviewPropOp.cpp, строка 227 · function

```
FName FIKRetargetPreviewPropOp::ApplyBoneMap(FName SourceBone)
```

AST · строки 227–235

```
229 Если (Settings.AttachMapping.IsEmpty() || !Settings.AttachMapping.Contains(SourceBone))
231   Возвращает SourceBone
234 Возвращает Settings.AttachMapping[SourceBone]
```

<a id="sym-214004"></a>

## FIKRetargetPreviewPropOp::UpdateAnimSeqPlayhead

Plugins/Experimental/Animation/RelativeIKOp/Source/PreviewPropOp/Private/PreviewPropOp.cpp, строка 241 · function

```
void FIKRetargetPreviewPropOp::UpdateAnimSeqPlayhead(UAnimInstance * SourceAnimInstance)
```

AST с фрагментами · строки 241–289

```
244 Объявляет — TMap<FName, FAnimGroupInstance> SyncGroupTickRecords = SourceAnimInstance->GetSyncGroupMapRead();
245 Объявляет — TArray<FAnimTickRecord> UngroupedTickRecords = SourceAnimInstance->GetUngroupedActivePlayersRead();
247 Объявляет — auto FindFirstTickRecord = [](const TArray<FAnimTickRecord>& ActivePlayers) { for (const FAnimTickRecord& ActivePlayer : ActivePlayers) { if (Cast<UAnimSequence>(ActivePlayer.SourceAsset) != nullptr) { // Used to determine which notifies should we considered "active". check(ActivePlayer.DeltaTimeRecord->IsPreviousValid()) return &ActivePlayer; } } return static_cast<const FAnimTickRecord*>(nullptr); };
262 Объявляет — const FAnimTickRecord* FoundTickRecord = nullptr;
264 Перебор — for (const TTuple<FName, FAnimGroupInstance>& SyncGroupPair : SyncGroupTickRecords)
266   Записывает в FoundTickRecord значение FindFirstTickRecord(SyncGroupPair.Value.ActivePlayers)
267   Если (FoundTickRecord)
269     Выходит из ближайшего цикла или switch — break;
273 Если (!FoundTickRecord)
276   Записывает в FoundTickRecord значение FindFirstTickRecord(UngroupedTickRecords)
279 Если (!FoundTickRecord)
281   Записывает в CacheSourceCharacterAnim значение nullptr
282   Записывает в SourceAnimPlayhead значение 0.0f
284 Иначе
286   Записывает в CacheSourceCharacterAnim значение Cast<UAnimSequenceBase>(FoundTickRecord->SourceAsset)
287   Записывает в SourceAnimPlayhead значение FoundTickRecord->DeltaTimeRecord->GetPrevious() + FoundTickRecord->DeltaTimeRecord->Delta
```

<a id="sym-214005"></a>

## FIKRetargetPreviewPropOp::UpdateAnimSeqPlayhead::__anond1fb972e0102

Plugins/Experimental/Animation/RelativeIKOp/Source/PreviewPropOp/Private/PreviewPropOp.cpp, строка 248 · function

```
FIKRetargetPreviewPropOp::UpdateAnimSeqPlayhead::__anond1fb972e0102(const TArray<FAnimTickRecord>& ActivePlayers)
```

Лямбда AST с фрагментами · строки 248–260

```
247 Захват лямбды — []
249 Перебор — for (const FAnimTickRecord& ActivePlayer : ActivePlayers)
251   Если (Cast<UAnimSequence>(ActivePlayer.SourceAsset) != nullptr)
254     Операция — check(ActivePlayer.DeltaTimeRecord->IsPreviousValid()) return &ActivePlayer
259 Возвращает static_cast<const FAnimTickRecord*>(nullptr)
```

<a id="sym-214006"></a>

## FIKRetargetPreviewPropOp::ComputePropAnimPlayhead

Plugins/Experimental/Animation/RelativeIKOp/Source/PreviewPropOp/Private/PreviewPropOp.cpp, строка 291 · function

```
float FIKRetargetPreviewPropOp::ComputePropAnimPlayhead(float PropAnimLength,float PropAnimStartTime,bool bLooping) const
```

AST · строки 291–306

```
293 Если (!CacheSourceCharacterAnim)
295   Возвращает 0.0f
298 Если (!bLooping)
300   Возвращает FMath::Clamp(SourceAnimPlayhead-PropAnimStartTime, 0.0f, PropAnimLength)
305 Возвращает FMath::Max(FMath::Fmod(SourceAnimPlayhead-PropAnimStartTime, PropAnimLength), 0.0f)
```

<a id="sym-214007"></a>

## FIKRetargetPreviewPropOp::GetAnimSeqFramePose

Plugins/Experimental/Animation/RelativeIKOp/Source/PreviewPropOp/Private/PreviewPropOp.cpp, строка 308 · function

```
void FIKRetargetPreviewPropOp::GetAnimSeqFramePose(const UAnimSequenceBase * AnimSeq,double Time,TArray<FName> & OutBones,TArray<FTransform> & OutPose) const
```

AST · строки 308–356

```
310 Объявляет — const FReferenceSkeleton& Skel = AnimSeq->GetSkeleton()->GetReferenceSkeleton();
311 Объявляет — int32 NumBones = Skel.GetNum();
313 Вызывает OutBones.Reset(NumBones)
314 Вызывает OutPose.Reset(NumBones)
317 Объявляет — TArray<FBoneIndexType> BoneIndices;
318 Вызывает BoneIndices.Reserve(NumBones)
319 Цикл — for (FBoneIndexType BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
321   Вызывает BoneIndices.Add(BoneIndex)
322   Вызывает OutBones.Add(Skel.GetBoneName(BoneIndex))
325 Объявляет — FBoneContainer BoneContainer;
326 Вызывает BoneContainer.InitializeTo(BoneIndices, UE::Anim::FCurveFilterSettings(UE::Anim::ECurveFilterMode::DisallowAll), *AnimSeq->GetSkeleton())
327 Вызывает BoneContainer.SetUseRAWData(false)
330 Объявляет — FCompactPose CompactPose;
331 Объявляет — FBlendedCurve Curves;
332 Объявляет — UE::Anim::FStackAttributeContainer Attributes;
333 Объявляет — FAnimationPoseData FramePoseData(CompactPose, Curves, Attributes);
335 Вызывает CompactPose.SetBoneContainer(&BoneContainer)
336 Вызывает Curves.InitFrom(BoneContainer)
338 Объявляет — FAnimExtractContext FrameExtractionCtx(Time, false);
339 Вызывает AnimSeq->GetAnimationPose(FramePoseData, FrameExtractionCtx)
341 Вызывает FramePoseData.GetPose().CopyBonesTo(OutPose)
342 Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
344   Объявляет — const int32 ParentBoneIndex = Skel.GetParentIndex(BoneIndex);
346   Объявляет — FTransform ParentTransform = FTransform::Identity;
347   Если (ParentBoneIndex != INDEX_NONE)
350     Объявляет — FString ParentBoneName = Skel.GetBoneName(ParentBoneIndex).ToString();
351     Записывает в ParentTransform значение OutPose[ParentBoneIndex]
354   Записывает в OutPose[BoneIndex] значение OutPose[BoneIndex] * ParentTransform
```

<a id="sym-214008"></a>

## FIKRetargetPreviewPropOp::GetMeshVertTris

Plugins/Experimental/Animation/RelativeIKOp/Source/PreviewPropOp/Private/PreviewPropOp.cpp, строка 358 · function

```
bool FIKRetargetPreviewPropOp::GetMeshVertTris(FPropMeshData & OutMeshData,const FPreviewPropsData & PreviewProp)
```

AST · строки 358–423

```
360 Объявляет — const FMeshDescription* Desc = PreviewProp.GetMeshDescription(0);
361 Если (!Desc)
363   Возвращает false
366 Объявляет — int32 NumVerts = Desc->Vertices().Num();
367 Объявляет — int32 NumTris = Desc->Triangles().Num();
369 Вызывает OutMeshData.Vertices.Reset(NumVerts)
370 Вызывает OutMeshData.Vertices.AddUninitialized(NumVerts)
371 Вызывает OutMeshData.RestVLocation.Reset(NumVerts)
372 Вызывает OutMeshData.RestVLocation.AddUninitialized(NumVerts)
373 Вызывает OutMeshData.Indices.SetNumUninitialized(3*NumTris)
376 Объявляет — TVertexInstanceAttributesConstRef<FVector2f> TexCoords = Desc->VertexInstanceAttributes().GetAttributesRef<FVector2f>(MeshAttribute::VertexInstance::TextureCoordinate);
377 Объявляет — TVertexInstanceAttributesConstRef<FVector3f> Tangents = Desc->VertexInstanceAttributes().GetAttributesRef<FVector3f>(MeshAttribute::VertexInstance::Tangent);
378 Объявляет — TVertexInstanceAttributesConstRef<FVector3f> Normals = Desc->VertexInstanceAttributes().GetAttributesRef<FVector3f>(MeshAttribute::VertexInstance::Normal);
379 Объявляет — TVertexInstanceAttributesConstRef<float> BinormalSigns = Desc->VertexInstanceAttributes().GetAttributesRef<float>(MeshAttribute::VertexInstance::BinormalSign);
381 Объявляет — int32 TriIdx = 0;
382 Объявляет — TMap<FVertexID, int32> TriVertMap;
383 Перебор — for (const FTriangleID TriID : Desc->Triangles().GetElementIDs())
385   Объявляет — TConstArrayView<FVertexInstanceID> TriInst = Desc->GetTriangleVertexInstances(TriID);
386   Объявляет — TConstArrayView<FVertexID> TriVerts = Desc->GetTriangleVertices(TriID);
388   Цикл — for (int32 Idx=0; Idx < 3; ++Idx)
390     Объявляет — const FVertexID VertID = TriVerts[Idx];
391     Если (!TriVertMap.Contains(VertID))
393       Объявляет — FDynamicMeshVertex NewVert{Desc->GetVertexPosition(VertID)};
394       Если (TexCoords.IsValid())
397         Объявляет — int32 TexChannels = FMath::Min(TexCoords.GetNumChannels(), 8);
398         Цикл — for (int32 ChanIdx = 0; ChanIdx < TexChannels; ++ChanIdx)
400           Записывает в NewVert.TextureCoordinate[ChanIdx] значение TexCoords.Get(TriInst[Idx],ChanIdx)
403       Если (Tangents.IsValid() && Normals.IsValid() && BinormalSigns.IsValid())
405         Объявляет — FVector3f Vtan = Tangents.Get(TriInst[Idx],0);
406         Объявляет — FVector3f Vnormal = Normals.Get(TriInst[Idx],0);
407         Объявляет — float Vsgn = BinormalSigns.Get(TriInst[Idx],0);
408         Записывает в NewVert.TangentX значение Vtan
409         Записывает в NewVert.TangentZ значение Vnormal
410         Записывает в NewVert.TangentZ.Vector.W значение static_cast<int8>(Vsgn)
413       Записывает в OutMeshData.Vertices[VertID] значение NewVert
414       Записывает в OutMeshData.RestVLocation[VertID] значение Desc->GetVertexPosition(VertID)
416     Записывает в OutMeshData.Indices[TriIdx*3 + Idx] значение VertID
419   Операция — ++TriIdx
422 Возвращает true
```

<a id="sym-214009"></a>

## FIKRetargetPreviewPropOp::DebugDraw

Plugins/Experimental/Animation/RelativeIKOp/Source/PreviewPropOp/Private/PreviewPropOp.cpp, строка 429 · function

```
void FIKRetargetPreviewPropOp::DebugDraw(FPrimitiveDrawInterface * InPDI,const FTransform & InSourceTransform,const FTransform & InComponentTransform,const double InComponentScale,const FIKRetargetDebugDrawState & InEditorState) const
```

AST · строки 429–502

```
436 Объявляет — FScopeLock ScopeLock(&DebugDataMutex);
438 Если (!Settings.bDebugDraw)
440   Завершает вызов без значения
443 Если (!bIsInitialized)
445   Завершает вызов без значения
449 Если (DebugPropInfo.PropTfmInfo.Num() != PropMeshData.Num())
451   Завершает вызов без значения
455 Если (!PropDefaultMaterial.IsValid())
457   Завершает вызов без значения
460 Объявляет — FTransform SourceNoScaleTfm = FTransform(InSourceTransform.GetRotation(), InSourceTransform.GetTranslation());
462 Объявляет — int PropIdx = 0;
463 Перебор — for (const FPropTfmInfo& PropInfo : DebugPropInfo.PropTfmInfo)
465   Объявляет — const FPropMeshData& PropMesh = PropMeshData[PropIdx];
466   Если (Settings.bShowSourceProps)
468     Объявляет — FDynamicMeshBuilder MeshBuilder(InPDI->View->GetFeatureLevel());
470     Вызывает MeshBuilder.AddVertices(PropMesh.Vertices)
471     Вызывает MeshBuilder.AddTriangles(PropMesh.Indices)
474     Объявляет — FTransform SourceWorldTfm = DebugPropInfo.PropTfmInfo[PropIdx].SourceTfm * SourceNoScaleTfm;
476     Объявляет — const FMaterialRenderProxy* MaterialProxy = PropDefaultMaterial->GetRenderProxy();
477     Если (MaterialProxy)
479       Вызывает MeshBuilder.Draw(InPDI, SourceWorldTfm.ToMatrixWithScale(), MaterialProxy, SDPG_World, false)
483   Если (PropInfo.bValidTargetTfm)
485     Объявляет — FDynamicMeshBuilder MeshBuilder(InPDI->View->GetFeatureLevel());
487     Вызывает MeshBuilder.AddVertices(PropMesh.Vertices)
488     Вызывает MeshBuilder.AddTriangles(PropMesh.Indices)
491     Объявляет — FTransform TargetWorldTfm = DebugPropInfo.PropTfmInfo[PropIdx].TargetTfm * InComponentTransform;
493     Объявляет — const FMaterialRenderProxy* MaterialProxy = PropDefaultMaterial->GetRenderProxy();
494     Если (MaterialProxy)
496       Вызывает MeshBuilder.Draw(InPDI, TargetWorldTfm.ToMatrixWithScale(), MaterialProxy, SDPG_World, false)
500   Операция — ++PropIdx
```

<a id="sym-214010"></a>

## FIKRetargetPreviewPropOp::UpdateSkinnedVertices

Plugins/Experimental/Animation/RelativeIKOp/Source/PreviewPropOp/Private/PreviewPropOp.cpp, строка 504 · function

```
void FIKRetargetPreviewPropOp::UpdateSkinnedVertices(USkeletalMesh * SkeletalMeshAsset,FPropMeshData & PropMeshDataIn,const TArray<FMatrix44f> & RefToPoseMatrices)
```

AST · строки 504–535

```
506 Объявляет — FMeshDescription* MeshDescriptionPtr = SkeletalMeshAsset->GetMeshDescription(0);
507 Если (!MeshDescriptionPtr)
509   Завершает вызов без значения
511 Объявляет — const int32 NumVertices = MeshDescriptionPtr->Vertices().Num();
514 Объявляет — FReferenceSkeleton& RefSkeleton = SkeletalMeshAsset->GetRefSkeleton();
515 Объявляет — FSkeletalMeshAttributes MeshAttribs(*MeshDescriptionPtr);
516 Объявляет — FSkinWeightsVertexAttributesRef VertexSkinWeights = MeshAttribs.GetVertexSkinWeights();
519 Объявляет — const int32 NumBones = MeshAttribs.GetNumBones();
520 Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
522   Объявляет — FVector3f NewPosition = FVector3f::ZeroVector;
523   Объявляет — FVertexBoneWeights BoneWeights = VertexSkinWeights.Get(FVertexID(VertexIndex));
524   Объявляет — const int32 InfluenceCount = BoneWeights.Num();
525   Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < InfluenceCount; ++InfluenceIndex)
527     Объявляет — int32 InfluenceBoneIndex = BoneWeights[InfluenceIndex].GetBoneIndex();
528     Объявляет — float InfluenceBoneWeight = BoneWeights[InfluenceIndex].GetWeight();
530     Объявляет — const FMatrix44f& RefToPose = RefToPoseMatrices[InfluenceBoneIndex];
531     Обновляет NewPosition операцией += с RefToPose.TransformPosition(PropMeshDataIn.RestVLocation[VertexIndex]) * InfluenceBoneWeight
533   Записывает в PropMeshDataIn.Vertices[VertexIndex].Position значение NewPosition
```

<a id="sym-214011"></a>

## FIKRetargetPreviewPropOp::GetRefToAnimPoseMatrices

Plugins/Experimental/Animation/RelativeIKOp/Source/PreviewPropOp/Private/PreviewPropOp.cpp, строка 537 · function

```
void FIKRetargetPreviewPropOp::GetRefToAnimPoseMatrices(UAnimSequence * InAnimation,float AnimPlayhead,USkeletalMesh * SkeletalMeshAsset,TArray<FMatrix44f> & OutRefToPose) const
```

AST · строки 537–570

```
539 Объявляет — const FReferenceSkeleton& RefSkeleton = SkeletalMeshAsset->GetRefSkeleton();
540 Объявляет — const TArray<FMatrix44f>& RefBasesInvMatrix = SkeletalMeshAsset->GetRefBasesInvMatrix();
542 Вызывает OutRefToPose.Init(FMatrix44f::Identity, RefBasesInvMatrix.Num())
544 Объявляет — TArray<FName> AnimBoneNames;
545 Объявляет — TArray<FTransform> AnimPose;
546 Вызывает GetAnimSeqFramePose(InAnimation, AnimPlayhead, AnimBoneNames, AnimPose)
548 Объявляет — const FSkeletalMeshLODRenderData& LOD = SkeletalMeshAsset->GetResourceForRendering()->LODRenderData[0];
549 Объявляет — const TArray<FBoneIndexType>& RequiredBoneIndices = LOD.ActiveBoneIndices;
550 Цикл — for (int32 BoneIndex = 0; BoneIndex < RequiredBoneIndices.Num(); BoneIndex++)
552   Объявляет — const int32 ThisBoneIndex = RequiredBoneIndices[BoneIndex];
553   Если (RefBasesInvMatrix.IsValidIndex(ThisBoneIndex))
555     Объявляет — FName ThisBoneName = RefSkeleton.GetBoneName(ThisBoneIndex);
556     Объявляет — int32 PoseIdx = AnimBoneNames.Find(ThisBoneName);
557     Если (PoseIdx == INDEX_NONE)
559       Переходит к следующей итерации — continue;
562     Записывает в OutRefToPose[ThisBoneIndex] значение static_cast<FMatrix44f>(AnimPose[PoseIdx].ToMatrixWithScale())
566 Цикл — for (int32 ThisBoneIndex = 0; ThisBoneIndex < OutRefToPose.Num(); ++ThisBoneIndex)
568   Записывает в OutRefToPose[ThisBoneIndex] значение RefBasesInvMatrix[ThisBoneIndex] * OutRefToPose[ThisBoneIndex]
```

<a id="sym-214012"></a>

## UIKRetargetPreviewPropController::GetSettings

Plugins/Experimental/Animation/RelativeIKOp/Source/PreviewPropOp/Private/PreviewPropOp.cpp, строка 573 · function

```
FIKRetargetPreviewPropOpSettings UIKRetargetPreviewPropController::GetSettings()
```

AST · строки 573–576

```
575 Возвращает *reinterpret_cast<FIKRetargetPreviewPropOpSettings*>(OpSettingsToControl)
```

<a id="sym-214013"></a>

## UIKRetargetPreviewPropController::SetSettings

Plugins/Experimental/Animation/RelativeIKOp/Source/PreviewPropOp/Private/PreviewPropOp.cpp, строка 578 · function

```
void UIKRetargetPreviewPropController::SetSettings(FIKRetargetPreviewPropOpSettings InSettings)
```

Передаёт управление OpSettingsToControl->CopySettingsAtRuntime с аргументами &InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 578–581

```
580 Вызывает OpSettingsToControl->CopySettingsAtRuntime(&InSettings)
```

<a id="sym-214014"></a>

## FPreviewPropOpModule::StartupModule

Plugins/Experimental/Animation/RelativeIKOp/Source/PreviewPropOp/Private/PreviewPropOpModule.cpp, строка 7 · function

```
void FPreviewPropOpModule::StartupModule()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-214015"></a>

## FPreviewPropOpModule::ShutdownModule

Plugins/Experimental/Animation/RelativeIKOp/Source/PreviewPropOp/Private/PreviewPropOpModule.cpp, строка 11 · function

```
void FPreviewPropOpModule::ShutdownModule()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-214016"></a>

## FPreviewPropsData::GetMeshDescription

Plugins/Experimental/Animation/RelativeIKOp/Source/PreviewPropOp/Public/PreviewPropOp.h, строка 91 · function

```
const FMeshDescription * FPreviewPropsData::GetMeshDescription(int32 LodIndex) const
```

AST · строки 91–104

```
93 Если (PropSkeletalMeshAsset != nullptr)
95   Возвращает PropSkeletalMeshAsset->GetMeshDescription(LodIndex)
98 Если (PropStaticMeshAsset != nullptr)
100   Возвращает PropStaticMeshAsset->GetMeshDescription(LodIndex)
103 Возвращает nullptr
```

<a id="sym-214017"></a>

## FIKRetargetPreviewPropOpSettings::GetControllerType

Plugins/Experimental/Animation/RelativeIKOp/Source/PreviewPropOp/Public/PreviewPropOp.h, строка 113 · prototype

```
UE_API const UClass * FIKRetargetPreviewPropOpSettings::GetControllerType() const
```

[Разбор связанной реализации](symbols-0214.md#sym-213994)

<a id="sym-214018"></a>

## FIKRetargetPreviewPropOpSettings::CopySettingsAtRuntime

Plugins/Experimental/Animation/RelativeIKOp/Source/PreviewPropOp/Public/PreviewPropOp.h, строка 115 · prototype

```
UE_API void FIKRetargetPreviewPropOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

[Разбор связанной реализации](symbols-0214.md#sym-213995)

<a id="sym-214019"></a>

## FIKRetargetPreviewPropOpSettings::GetSkeleton

Plugins/Experimental/Animation/RelativeIKOp/Source/PreviewPropOp/Public/PreviewPropOp.h, строка 118 · prototype

```
UE_API USkeleton * FIKRetargetPreviewPropOpSettings::GetSkeleton(const FName InPropertyName)
```

[Разбор связанной реализации](symbols-0214.md#sym-213996)

<a id="sym-214020"></a>

## FIKRetargetPreviewPropOp::Initialize

Plugins/Experimental/Animation/RelativeIKOp/Source/PreviewPropOp/Public/PreviewPropOp.h, строка 143 · prototype

```
UE_API bool FIKRetargetPreviewPropOp::Initialize(const FIKRetargetProcessor & InProcessor,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & InLog)
```

[Разбор связанной реализации](symbols-0214.md#sym-213997)

<a id="sym-214021"></a>

## FIKRetargetPreviewPropOp::Run

Plugins/Experimental/Animation/RelativeIKOp/Source/PreviewPropOp/Public/PreviewPropOp.h, строка 150 · prototype

```
UE_API void FIKRetargetPreviewPropOp::Run(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

[Разбор связанной реализации](symbols-0214.md#sym-213998)

<a id="sym-214022"></a>

## FIKRetargetPreviewPropOp::AnimGraphPreUpdateMainThread

Plugins/Experimental/Animation/RelativeIKOp/Source/PreviewPropOp/Public/PreviewPropOp.h, строка 156 · prototype

```
UE_API void FIKRetargetPreviewPropOp::AnimGraphPreUpdateMainThread(USkeletalMeshComponent & SourceMeshComponent,USkeletalMeshComponent & TargetMeshComponent)
```

[Разбор связанной реализации](symbols-0214.md#sym-213999)

<a id="sym-214023"></a>

## FIKRetargetPreviewPropOp::GetSettings

Plugins/Experimental/Animation/RelativeIKOp/Source/PreviewPropOp/Public/PreviewPropOp.h, строка 160 · prototype

```
UE_API FIKRetargetOpSettingsBase * FIKRetargetPreviewPropOp::GetSettings()
```

[Разбор связанной реализации](symbols-0214.md#sym-214000)

<a id="sym-214024"></a>

## FIKRetargetPreviewPropOp::GetSettingsType

Plugins/Experimental/Animation/RelativeIKOp/Source/PreviewPropOp/Public/PreviewPropOp.h, строка 162 · prototype

```
UE_API const UScriptStruct * FIKRetargetPreviewPropOp::GetSettingsType() const
```

[Разбор связанной реализации](symbols-0215.md#sym-214001)

<a id="sym-214025"></a>

## FIKRetargetPreviewPropOp::GetType

Plugins/Experimental/Animation/RelativeIKOp/Source/PreviewPropOp/Public/PreviewPropOp.h, строка 164 · prototype

```
UE_API const UScriptStruct * FIKRetargetPreviewPropOp::GetType() const
```

[Разбор связанной реализации](symbols-0215.md#sym-214002)

<a id="sym-214026"></a>

## FIKRetargetPreviewPropOp::ApplyBoneMap

Plugins/Experimental/Animation/RelativeIKOp/Source/PreviewPropOp/Public/PreviewPropOp.h, строка 170 · prototype

```
FName FIKRetargetPreviewPropOp::ApplyBoneMap(FName SourceBone)
```

[Разбор связанной реализации](symbols-0215.md#sym-214003)

<a id="sym-214027"></a>

## FIKRetargetPreviewPropOp::UpdateAnimSeqPlayhead

Plugins/Experimental/Animation/RelativeIKOp/Source/PreviewPropOp/Public/PreviewPropOp.h, строка 173 · prototype

```
void FIKRetargetPreviewPropOp::UpdateAnimSeqPlayhead(UAnimInstance * SourceAnimInstance)
```

[Разбор связанной реализации](symbols-0215.md#sym-214004)

<a id="sym-214028"></a>

## FIKRetargetPreviewPropOp::ComputePropAnimPlayhead

Plugins/Experimental/Animation/RelativeIKOp/Source/PreviewPropOp/Public/PreviewPropOp.h, строка 174 · prototype

```
float FIKRetargetPreviewPropOp::ComputePropAnimPlayhead(float PropAnimLength,float PropAnimStartTime,bool bLooping) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214006)

<a id="sym-214029"></a>

## FIKRetargetPreviewPropOp::GetAnimSeqFramePose

Plugins/Experimental/Animation/RelativeIKOp/Source/PreviewPropOp/Public/PreviewPropOp.h, строка 176 · prototype

```
void FIKRetargetPreviewPropOp::GetAnimSeqFramePose(const UAnimSequenceBase * AnimSeq,double Time,TArray<FName> & OutBones,TArray<FTransform> & OutPose) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214007)

<a id="sym-214030"></a>

## FIKRetargetPreviewPropOp::GetMeshVertTris

Plugins/Experimental/Animation/RelativeIKOp/Source/PreviewPropOp/Public/PreviewPropOp.h, строка 178 · prototype

```
bool FIKRetargetPreviewPropOp::GetMeshVertTris(FPropMeshData & OutMeshData,const FPreviewPropsData & PreviewProp)
```

[Разбор связанной реализации](symbols-0215.md#sym-214008)

<a id="sym-214031"></a>

## FIKRetargetPreviewPropOp::DebugDraw

Plugins/Experimental/Animation/RelativeIKOp/Source/PreviewPropOp/Public/PreviewPropOp.h, строка 181 · prototype

```
UE_API void FIKRetargetPreviewPropOp::DebugDraw(FPrimitiveDrawInterface * InPDI,const FTransform & InSourceTransform,const FTransform & InComponentTransform,const double InComponentScale,const FIKRetargetDebugDrawState & InEditorState) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214009)

<a id="sym-214032"></a>

## FIKRetargetPreviewPropOp::HasDebugDrawing

Plugins/Experimental/Animation/RelativeIKOp/Source/PreviewPropOp/Public/PreviewPropOp.h, строка 188 · function

```
bool FIKRetargetPreviewPropOp::HasDebugDrawing()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 188–188

```
188 Возвращает true
```

<a id="sym-214033"></a>

## FIKRetargetPreviewPropOp::UpdateSkinnedVertices

Plugins/Experimental/Animation/RelativeIKOp/Source/PreviewPropOp/Public/PreviewPropOp.h, строка 189 · prototype

```
void FIKRetargetPreviewPropOp::UpdateSkinnedVertices(USkeletalMesh * SkeletalMeshAsset,FPropMeshData & PropMeshDataIn,const TArray<FMatrix44f> & RefToPoseMatrices)
```

[Разбор связанной реализации](symbols-0215.md#sym-214010)

<a id="sym-214034"></a>

## FIKRetargetPreviewPropOp::GetRefToAnimPoseMatrices

Plugins/Experimental/Animation/RelativeIKOp/Source/PreviewPropOp/Public/PreviewPropOp.h, строка 190 · prototype

```
void FIKRetargetPreviewPropOp::GetRefToAnimPoseMatrices(UAnimSequence * InAnimation,float AnimPlayhead,USkeletalMesh * SkeletalMeshAsset,TArray<FMatrix44f> & OutRefToPose) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214011)

<a id="sym-214035"></a>

## UIKRetargetPreviewPropController::GetSettings

Plugins/Experimental/Animation/RelativeIKOp/Source/PreviewPropOp/Public/PreviewPropOp.h, строка 219 · prototype

```
UE_API FIKRetargetPreviewPropOpSettings UIKRetargetPreviewPropController::GetSettings()
```

[Разбор связанной реализации](symbols-0215.md#sym-214012)

Комментарий исходника

```
Get the current op settings as a struct.
@return FIKRetargetBodyIntersectIKOp struct with the current settings used by the op.
```

<a id="sym-214036"></a>

## UIKRetargetPreviewPropController::SetSettings

Plugins/Experimental/Animation/RelativeIKOp/Source/PreviewPropOp/Public/PreviewPropOp.h, строка 224 · prototype

```
UE_API void UIKRetargetPreviewPropController::SetSettings(FIKRetargetPreviewPropOpSettings InSettings)
```

[Разбор связанной реализации](symbols-0215.md#sym-214013)

Комментарий исходника

```
Set the solver settings. Input is a custom struct type for this solver.
@param InSettings a FIKRetargetBodyIntersectIKOp struct containing all the settings to apply to this op
```

<a id="sym-214037"></a>

## FPreviewPropOpModule::StartupModule

Plugins/Experimental/Animation/RelativeIKOp/Source/PreviewPropOp/Public/PreviewPropOpModule.h, строка 12 · prototype

```
void FPreviewPropOpModule::StartupModule()
```

[Разбор связанной реализации](symbols-0215.md#sym-214014)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-214038"></a>

## FPreviewPropOpModule::ShutdownModule

Plugins/Experimental/Animation/RelativeIKOp/Source/PreviewPropOp/Public/PreviewPropOpModule.h, строка 13 · prototype

```
void FPreviewPropOpModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0215.md#sym-214015)

<a id="sym-214039"></a>

## FRelativeBodyAnimInfoModule::StartupModule

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimInfo/Private/RelativeBodyAnimInfoModule.cpp, строка 7 · function

```
void FRelativeBodyAnimInfoModule::StartupModule()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-214040"></a>

## FRelativeBodyAnimInfoModule::ShutdownModule

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimInfo/Private/RelativeBodyAnimInfoModule.cpp, строка 11 · function

```
void FRelativeBodyAnimInfoModule::ShutdownModule()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-214041"></a>

## FRelativeBodyAnimInfoModule::StartupModule

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimInfo/Public/RelativeBodyAnimInfoModule.h, строка 12 · prototype

```
void FRelativeBodyAnimInfoModule::StartupModule()
```

[Разбор связанной реализации](symbols-0215.md#sym-214039)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-214042"></a>

## FRelativeBodyAnimInfoModule::ShutdownModule

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimInfo/Public/RelativeBodyAnimInfoModule.h, строка 13 · prototype

```
void FRelativeBodyAnimInfoModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0215.md#sym-214040)

<a id="sym-214043"></a>

## URelativeBodyBakeAnimNotify::OnRelativeBodyDenseNotify

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimInfo/Public/RelativeBodyAnimNotifies.h, строка 44 · prototype

```
UE_API void URelativeBodyBakeAnimNotify::OnRelativeBodyDenseNotify(USkeletalMeshComponent * MeshComp,UAnimSequenceBase * Animation,int NumSamplesIn,const TMap<FName,FTransform> & OffsetTransformsForBonesIn,const TArray<FName> & BodyPairsIn,const TArray<float> & BodyPairsSampleTimeIn,const TArray<FVector3f> & BodyPairsLocalReferenceIn,const TArray<bool> & BodyPairsIsParentDominatesIn) const
```

Явное объявление · строки 44–44

```
44 Объявляет событие URelativeBodyBakeAnimNotify::OnRelativeBodyDenseNotify для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-214044"></a>

## URelativeBodyBakeAnimNotify::Notify

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimInfo/Public/RelativeBodyAnimNotifies.h, строка 46 · function

```
void URelativeBodyBakeAnimNotify::Notify(USkeletalMeshComponent * MeshComp,UAnimSequenceBase * Animation,const FAnimNotifyEventReference & EventReference)
```

Передаёт управление OnRelativeBodyDenseNotify с аргументами MeshComp, Animation, NumSamples, OffsetTransformsForBones, BodyPairs, BodyPairsSampleTime, BodyPairsLocalReference, bBodyPairsIsParentDominates. Сам вызов записан как отдельная инструкция.

AST · строки 46–50

```
49 Вызывает OnRelativeBodyDenseNotify(MeshComp, Animation, NumSamples, OffsetTransformsForBones, BodyPairs, BodyPairsSampleTime, BodyPairsLocalReference, bBodyPairsIsParentDominates)
```

<a id="sym-214045"></a>

## URelativeBodyPerFrameAnimNotify::SetInfo

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimInfo/Public/RelativeBodyAnimNotifies.h, строка 81 · function

```
void URelativeBodyPerFrameAnimNotify::SetInfo(USkeletalMesh * SkeletalMeshAsset_,FName body1_,FName body2_,FVector3f & loc1_,FVector3f & loc2_,bool IsParentDominates_)
```

AST · строки 81–89

```
83 Записывает в SkeletalMeshAsset значение SkeletalMeshAsset_
84 Записывает в body1 значение body1_
85 Записывает в body2 значение body2_
86 Записывает в loc1 значение loc1_
87 Записывает в loc2 значение loc2_
88 Записывает в bIsParentDominates значение IsParentDominates_
```

<a id="sym-214046"></a>

## URelativeBodyPerFrameAnimNotify::OnRelativeBodyAnimNotify

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimInfo/Public/RelativeBodyAnimNotifies.h, строка 101 · prototype

```
UE_API void URelativeBodyPerFrameAnimNotify::OnRelativeBodyAnimNotify(USkeletalMeshComponent * MeshComp,UAnimSequenceBase * Animation,USkeletalMesh * SkeletalMesh,FName Body1,FName Body2,const FVector3f & Loc1,const FVector3f & Loc2,bool IsParentDominates) const
```

Явное объявление · строки 101–101

```
101 Объявляет событие URelativeBodyPerFrameAnimNotify::OnRelativeBodyAnimNotify для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-214047"></a>

## URelativeBodyPerFrameAnimNotify::Notify

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimInfo/Public/RelativeBodyAnimNotifies.h, строка 114 · function

```
void URelativeBodyPerFrameAnimNotify::Notify(USkeletalMeshComponent * MeshComp,UAnimSequenceBase * Animation,const FAnimNotifyEventReference & EventReference)
```

Передаёт управление OnRelativeBodyAnimNotify с аргументами MeshComp, Animation, SkeletalMeshAsset, body1, body2, loc1, loc2, bIsParentDominates. Сам вызов записан как отдельная инструкция.

AST · строки 114–118

```
117 Вызывает OnRelativeBodyAnimNotify(MeshComp, Animation, SkeletalMeshAsset, body1, body2, loc1, loc2, bIsParentDominates)
```

<a id="sym-214048"></a>

## URelativePropsBakeAnimNotify::OnRelativePropsDenseNotify

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimInfo/Public/RelativeBodyAnimNotifies.h, строка 164 · prototype

```
UE_API void URelativePropsBakeAnimNotify::OnRelativePropsDenseNotify(USkeletalMeshComponent * MeshComp,UAnimSequenceBase * Animation,int NumSamplesIn,const TMap<FName,FTransform> & OffsetTransformsForBonesIn,const TArray<FName> & PropsPairsIn,const TArray<float> & PropsPairsSampleTimeIn,const TArray<FVector3f> & PropsPairsLocalReferenceIn) const
```

Явное объявление · строки 164–164

```
164 Объявляет событие URelativePropsBakeAnimNotify::OnRelativePropsDenseNotify для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-214049"></a>

## URelativePropsBakeAnimNotify::Notify

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimInfo/Public/RelativeBodyAnimNotifies.h, строка 166 · function

```
void URelativePropsBakeAnimNotify::Notify(USkeletalMeshComponent * MeshComp,UAnimSequenceBase * Animation,const FAnimNotifyEventReference & EventReference)
```

Передаёт управление OnRelativePropsDenseNotify с аргументами MeshComp, Animation, NumSamples, OffsetTransformsForBones, PropsPairs, PropsPairsSampleTime, PropsPairsLocalReference. Сам вызов записан как отдельная инструкция.

AST · строки 166–170

```
169 Вызывает OnRelativePropsDenseNotify(MeshComp, Animation, NumSamples, OffsetTransformsForBones, PropsPairs, PropsPairsSampleTime, PropsPairsLocalReference)
```

<a id="sym-214050"></a>

## URelativeBodyAnimModifier::OnApply_Implementation

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Private/RelativeBodyAnimModifier.cpp, строка 22 · function

```
void URelativeBodyAnimModifier::OnApply_Implementation(UAnimSequence * InAnimation)
```

AST с фрагментами · строки 22–321

```
25 Если (InAnimation == nullptr)
27   Вызывает UE_LOGF(LogAnimation, Error, "Cannot create RelativeBodyAnimNotify. Reason: Invalid Animation")
28   Завершает вызов без значения
31 Если (!SkeletalMeshAsset)
33   Вызывает UE_LOGF(LogAnimation, Error, "Cannot create RelativeBodyAnimNotify. Reason: Invalid SkeletalMeshComponent")
34   Завершает вызов без значения
37 Если (!SkeletalMeshAsset->CloneMeshDescription(LODIndex, MeshDescription))
39   Вызывает UE_LOGF(LogAnimation, Error, "Cannot create RelativeBodyAnimNotify. Reason: Could not clone mesh description")
40   Завершает вызов без значения
43 Если (!NotifyClass || NotifyClass == URelativeBodyAnimNotifyBase::StaticClass())
45   Вызывает UE_LOGF(LogAnimation, Error, "Cannot create RelativeBodyAnimNotify. Reason: Must specify valid relative body notify subclass to create")
46   Завершает вызов без значения
49 Если (!PhysicsAssetOverride)
51   Вызывает UE_LOGF(LogAnimation, Warning, "RelativeBodyAnimModifier: No physics asset override specified, using skeletal mesh physics asset!")
55 Объявляет — UPhysicsAsset* PhysicsAsset = GetPhysicsAsset();
56 Объявляет — FReferenceSkeleton& RefSkeleton = SkeletalMeshAsset->GetRefSkeleton();
58 Если (!PhysicsAsset)
60   Вызывает UE_LOGF(LogAnimation, Error, "Cannot create RelativeBodyAnimNotify. Reason: Must specify valid physics asset")
61   Завершает вызов без значения
65 Вызывает CacheBodyDataForSourceMesh(CachedBodySourceData)
67 Объявляет — const TArray<int32>& BodyIndicesParentBodyIndices = CachedBodySourceData.BodyIndicesParentBodyIndices;
68 Объявляет — const TArray<bool>& BodyIndicesToIgnore = CachedBodySourceData.BodyIndicesToIgnore;
69 Объявляет — const TArray<bool>& IsDomainBodyIndices = CachedBodySourceData.IsDomainBody;
70 Объявляет — const TArray<int32>& BodyIndicesToBoneIndices = CachedBodySourceData.BodyIndicesToSourceBoneIndices;
71 Объявляет — const TArray<int32>& BoneIndicesToBodyIndices = CachedBodySourceData.SourceBoneIndicesToBodyIndices;
72 Объявляет — const TArray<TArray<int32>>& VertexIndicesInfluencedByBodyIndices = CachedBodySourceData.SourceVertexIndicesInfluencedByBodyIndices;
74 Объявляет — const int32 NumBodies = BodyIndicesToBoneIndices.Num();
75 Объявляет — const float HashGridCellSize = std::min(1.5f*ContactThreshold, 50.f);
79 Объявляет — const FAnimPoseEvaluationOptions AnimPoseEvalOptions{ EAnimDataEvalType::Raw, true, false, false, nullptr, true, false };
89 Объявляет — const float SequenceLength = InAnimation->GetPlayLength();
90 Объявляет — const float SampleStep = 1.0f / static_cast<float>(SampleRate);
91 Объявляет — const int SampleNum = FMath::TruncToInt(SequenceLength / SampleStep);
93 Объявляет — URelativeBodyBakeAnimNotify* BakedAnimNotifyInfo = nullptr;
95 Объявляет — bool bUseDenseNotifyInfo = NotifyClass->IsChildOf(URelativeBodyBakeAnimNotify::StaticClass());
96 Если (bUseDenseNotifyInfo)
98   Объявляет — FName TrackName("RelBody-<" + SkeletalMeshAsset->GetName() + ">");
99   Вызывает UE_LOGF(LogAnimation, Verbose, "TrackName %d: '%ls'.", GeneratedNotifyTracks.Num()-1, *TrackName.ToString())
100   Объявляет — const bool bDoesTrackNameAlreadyExist = UAnimationBlueprintLibrary::IsValidAnimNotifyTrackName(InAnimation, TrackName);
101   Если (!bDoesTrackNameAlreadyExist)
103     Вызывает UAnimationBlueprintLibrary::AddAnimationNotifyTrack(InAnimation, TrackName, FLinearColor::MakeRandomColor())
104     Вызывает GeneratedNotifyTracks.Add(TrackName)
107   Записывает в BakedAnimNotifyInfo значение Cast<URelativeBodyBakeAnimNotify>(UAnimationBlueprintLibrary::AddAnimationNotifyEvent(InAnimation, TrackName, 0., NotifyClass))
108   Если (!BakedAnimNotifyInfo)
110     Завершает вызов без значения
113   Цикл — for (int32 BodyIndex1 = 0; BodyIndex1 < NumBodies; ++BodyIndex1)
115     Если (BodyIndicesToIgnore[BodyIndex1])
117       Переходит к следующей итерации — continue;
120     Объявляет — FName SourceBodyBoneName = RefSkeleton.GetBoneName(BodyIndicesToBoneIndices[BodyIndex1]);
121     Объявляет — int32 SourceBodyIdx = PhysicsAsset->FindBodyIndex(SourceBodyBoneName);
122     Если (SourceBodyIdx == INDEX_NONE)
124       Переходит к следующей итерации — continue;
126     Объявляет — FKShapeElem* ShapeElem1 = PhysicsAsset->SkeletalBodySetups[SourceBodyIdx]->AggGeom.GetElement(0);
127     Объявляет — FTransform3f BodyTransform1(ShapeElem1->GetTransform());
128     Объявляет — FVector3f ElementScale3D1 = FRelativeBodyPhysicsUtils::CalcReferenceShapeScale3D(ShapeElem1);
129     Вызывает BodyTransform1.SetScale3D(ElementScale3D1)
130     Вызывает BakedAnimNotifyInfo->OffsetTransformsForBones.Emplace(SourceBodyBoneName, BodyTransform1)
132     Цикл — for (int32 BodyIndex2 = BodyIndex1 + 1; BodyIndex2 < NumBodies; ++BodyIndex2)
134       Если (BodyIndicesToIgnore[BodyIndex2])
134         Переходит к следующей итерации — continue;
135       Если (BodyIndicesParentBodyIndices[BodyIndex1] == BodyIndex2 || BodyIndicesParentBodyIndices[BodyIndex2] == BodyIndex1)
135         Переходит к следующей итерации — continue;
136       Если (IsDomainBodyIndices[BodyIndex1]&&IsDomainBodyIndices[BodyIndex2])
136         Переходит к следующей итерации — continue;
138       Объявляет — int32 QueryBodyIndex = VertexIndicesInfluencedByBodyIndices[BodyIndex1].Num() < VertexIndicesInfluencedByBodyIndices[BodyIndex2].Num() ? BodyIndex1 : BodyIndex2;
139       Объявляет — int32 HashBodyIndex = VertexIndicesInfluencedByBodyIndices[BodyIndex1].Num() < VertexIndicesInfluencedByBodyIndices[BodyIndex2].Num() ? BodyIndex2 : BodyIndex1;
140       Объявляет — bool IsParentDominates = false;
141       Если (IsDomainBodyIndices[BodyIndex1])
143         Записывает в QueryBodyIndex значение BodyIndex2
144         Записывает в HashBodyIndex значение BodyIndex1
145         Записывает в IsParentDominates значение true
147       Иначе
147         Если (IsDomainBodyIndices[BodyIndex2])
149           Записывает в QueryBodyIndex значение BodyIndex1
150           Записывает в HashBodyIndex значение BodyIndex2
151           Записывает в IsParentDominates значение true
153         Иначе
153           Если (VertexIndicesInfluencedByBodyIndices[BodyIndex1].Num() < VertexIndicesInfluencedByBodyIndices[BodyIndex2].Num())
155             Записывает в QueryBodyIndex значение BodyIndex1
156             Записывает в HashBodyIndex значение BodyIndex2
158           Иначе
160             Записывает в QueryBodyIndex значение BodyIndex2
161             Записывает в HashBodyIndex значение BodyIndex1
164       Объявляет — FName BoneName1 = RefSkeleton.GetBoneName(BodyIndicesToBoneIndices[HashBodyIndex]);
165       Объявляет — FName BoneName2 = RefSkeleton.GetBoneName(BodyIndicesToBoneIndices[QueryBodyIndex]);
167       Вызывает BakedAnimNotifyInfo->BodyPairs.Add(BoneName1)
168       Вызывает BakedAnimNotifyInfo->BodyPairs.Add(BoneName2)
169       Вызывает BakedAnimNotifyInfo->bBodyPairsIsParentDominates.Add(IsParentDominates)
173   Вызывает BakedAnimNotifyInfo->BodyPairsLocalReference.SetNumZeroed(BakedAnimNotifyInfo->BodyPairs.Num()*SampleNum)
174   Вызывает BakedAnimNotifyInfo->BodyPairsSampleTime.SetNumZeroed(SampleNum)
175   Записывает в BakedAnimNotifyInfo->NumSamples значение SampleNum
178 Объявляет — FScopedSlowTask BakePairVertsTask((float)SampleNum, LOCTEXT("BakeVertsTaskText", "Baking Body Pair Verts..."));
179 Вызывает BakePairVertsTask.MakeDialog()
182 Объявляет — TArray<FVector3f> VLocations;
183 Цикл — for (int SampleIndex = 0; SampleIndex < SampleNum; ++SampleIndex)
185   Вызывает BakePairVertsTask.EnterProgressFrame(1.0f)
187   Объявляет — const float SampleTime = FMath::Clamp(static_cast<float>(SampleIndex) * SampleStep, 0.0f, SequenceLength);
188   Объявляет — const float FutureSampleTime = FMath::Clamp((static_cast<float>(SampleIndex) + 1.0f) * SampleStep, 0.0f, SequenceLength);
190   Объявляет — FAnimPose AnimPose;
191   Объявляет — FAnimPose FutureAnimPose;
193   Вызывает UAnimPoseExtensions::GetAnimPoseAtTime(InAnimation, SampleTime, AnimPoseEvalOptions, AnimPose)
194   Вызывает UAnimPoseExtensions::GetAnimPoseAtTime(InAnimation, FutureSampleTime, AnimPoseEvalOptions, FutureAnimPose)
196   Объявляет — TArray<FMatrix44f> CacheToLocals;
197   Вызывает GetRefToAnimPoseMatrices(CacheToLocals, AnimPose)
198   Вызывает GetSkinnedVertices(VLocations, CacheToLocals)
201   Объявляет — TArray<TUniquePtr<UE::Geometry::TPointHashGrid3f<int32>>> BodiesVertHash;
202   Вызывает BodiesVertHash.SetNum(NumBodies)
203   Объявляет — size_t count = 0;
204   Цикл — for (int32 BodyIndex = 0; BodyIndex < NumBodies; ++BodyIndex)
206     Записывает в BodiesVertHash[BodyIndex] значение MakeUnique<UE::Geometry::TPointHashGrid3f<int32>>(HashGridCellSize, INDEX_NONE)
207     Вызывает BodiesVertHash[BodyIndex]->Reserve(VertexIndicesInfluencedByBodyIndices[BodyIndex].Num())
208     Перебор — for (int32 VertexIndex : VertexIndicesInfluencedByBodyIndices[BodyIndex])
210       Вызывает BodiesVertHash[BodyIndex]->InsertPointUnsafe(VertexIndex, static_cast<FVector3f>(VLocations[VertexIndex]))
214   Объявляет — TArray<FName> ContactedBodyPairs;
215   Если (BakedAnimNotifyInfo)
217     Записывает в BakedAnimNotifyInfo->BodyPairsSampleTime[SampleIndex] значение SampleTime
219   Цикл — for (int32 BodyIndex1 = 0; BodyIndex1 < NumBodies; ++BodyIndex1)
221     Если (BodyIndicesToIgnore[BodyIndex1])
221       Переходит к следующей итерации — continue;
222     Цикл — for (int32 BodyIndex2 = BodyIndex1 + 1; BodyIndex2 < NumBodies; ++BodyIndex2)
224       Если (BodyIndicesToIgnore[BodyIndex2])
224         Переходит к следующей итерации — continue;
225       Если (BodyIndicesParentBodyIndices[BodyIndex1] == BodyIndex2 || BodyIndicesParentBodyIndices[BodyIndex2] == BodyIndex1)
225         Переходит к следующей итерации — continue;
226       Если (IsDomainBodyIndices[BodyIndex1]&&IsDomainBodyIndices[BodyIndex2])
226         Переходит к следующей итерации — continue;
228       Объявляет — int32 QueryBodyIndex = VertexIndicesInfluencedByBodyIndices[BodyIndex1].Num() < VertexIndicesInfluencedByBodyIndices[BodyIndex2].Num() ? BodyIndex1 : BodyIndex2;
229       Объявляет — int32 HashBodyIndex = VertexIndicesInfluencedByBodyIndices[BodyIndex1].Num() < VertexIndicesInfluencedByBodyIndices[BodyIndex2].Num() ? BodyIndex2 : BodyIndex1;
230       Объявляет — bool IsParentDominates = false;
231       Если (IsDomainBodyIndices[BodyIndex1])
233         Записывает в QueryBodyIndex значение BodyIndex2
234         Записывает в HashBodyIndex значение BodyIndex1
235         Записывает в IsParentDominates значение true
237       Иначе
237         Если (IsDomainBodyIndices[BodyIndex2])
239           Записывает в QueryBodyIndex значение BodyIndex1
240           Записывает в HashBodyIndex значение BodyIndex2
241           Записывает в IsParentDominates значение true
243         Иначе
243           Если (VertexIndicesInfluencedByBodyIndices[BodyIndex1].Num() < VertexIndicesInfluencedByBodyIndices[BodyIndex2].Num())
245             Записывает в QueryBodyIndex значение BodyIndex1
246             Записывает в HashBodyIndex значение BodyIndex2
248           Иначе
250             Записывает в QueryBodyIndex значение BodyIndex2
251             Записывает в HashBodyIndex значение BodyIndex1
254       Объявляет — float MinDist = FLT_MAX;
255       Объявляет — int32 NearestHashVertexIndex = INDEX_NONE;
256       Объявляет — int32 NearestQueryVertexIndex = INDEX_NONE;
257       Перебор — for (int32 QueryVertexIndex : VertexIndicesInfluencedByBodyIndices[QueryBodyIndex])
259         Объявляет — FVector3f QueryPoint = VLocations[QueryVertexIndex];
260         Объявляет — TPair<int32, float> AnyClosePoint = { INDEX_NONE, TNumericLimits<float>::Max() };
261         Записывает в AnyClosePoint значение BodiesVertHash[HashBodyIndex]->FindNearestInRadius( QueryPoint, ContactThreshold, [&VLocations, QueryPoint](int32 VID) { return FVector3f::DistSquared(FVector3f(VLocations[VID]), QueryPoint); })
268         Если (AnyClosePoint.Value < MinDist)
270           Записывает в NearestQueryVertexIndex значение QueryVertexIndex
271           Записывает в NearestHashVertexIndex значение AnyClosePoint.Key
272           Записывает в MinDist значение AnyClosePoint.Value
275       Если (NearestQueryVertexIndex != INDEX_NONE)
277         Объявляет — FName BoneName1 = RefSkeleton.GetBoneName(BodyIndicesToBoneIndices[HashBodyIndex]);
278         Объявляет — FName BoneName2 = RefSkeleton.GetBoneName(BodyIndicesToBoneIndices[QueryBodyIndex]);
279         Объявляет — FVector3f ContactPoint1 = VLocations[NearestHashVertexIndex];
280         Объявляет — FVector3f ContactPoint2 = VLocations[NearestQueryVertexIndex];
281         Вызывает ContactedBodyPairs.Add(BoneName1)
282         Вызывает ContactedBodyPairs.Add(BoneName2)
284         Объявляет — FVector3f Loc1 = FRelativeBodyAnimUtils::CalcVertLocationInUnitBody(ContactPoint1, BoneName1, RefSkeleton, CacheToLocals, CachedBodySourceData.SourceRetargetGlobalPose, PhysicsAsset);
285         Объявляет — FVector3f Loc2 = FRelativeBodyAnimUtils::CalcVertLocationInUnitBody(ContactPoint2, BoneName2, RefSkeleton, CacheToLocals, CachedBodySourceData.SourceRetargetGlobalPose, PhysicsAsset);
288         Если (!bUseDenseNotifyInfo)
290           Объявляет — FName TrackName("<" + SkeletalMeshAsset->GetName() + ">" + BoneName1.ToString() + "-" + BoneName2.ToString());
292           Вызывает UE_LOGF(LogAnimation, Verbose, "TrackName %d: '%ls'.", GeneratedNotifyTracks.Num()-1, *TrackName.ToString())
293           Объявляет — const bool bDoesTrackNameAlreadyExist = UAnimationBlueprintLibrary::IsValidAnimNotifyTrackName(InAnimation, TrackName);
294           Если (!bDoesTrackNameAlreadyExist)
296             Вызывает UAnimationBlueprintLibrary::AddAnimationNotifyTrack(InAnimation, TrackName, FLinearColor::MakeRandomColor())
297             Вызывает GeneratedNotifyTracks.Add(TrackName)
300           Объявляет — URelativeBodyPerFrameAnimNotify* NewNotify = Cast<URelativeBodyPerFrameAnimNotify>(UAnimationBlueprintLibrary::AddAnimationNotifyEvent(InAnimation, TrackName, SampleTime, NotifyClass));
301           Если (NewNotify)
303             Вызывает NewNotify->SetInfo(SkeletalMeshAsset,BoneName1,BoneName2,Loc1,Loc2,IsParentDominates)
306         Иначе
306           Если (BakedAnimNotifyInfo)
308             Объявляет — FTransform3f SourceBodyRot1(FTransform(BakedAnimNotifyInfo->OffsetTransformsForBones[BoneName1].GetRotation()));
309             Объявляет — FTransform3f SourceBodyRot2(FTransform(BakedAnimNotifyInfo->OffsetTransformsForBones[BoneName2].GetRotation()));
311             Объявляет — size_t offset = SampleIndex*BakedAnimNotifyInfo->BodyPairs.Num();
312             Записывает в BakedAnimNotifyInfo->BodyPairsLocalReference[offset+count*2+0] значение SourceBodyRot1.TransformPosition(Loc1)
313             Записывает в BakedAnimNotifyInfo->BodyPairsLocalReference[offset+count*2+1] значение SourceBodyRot2.TransformPosition(Loc2)
316       Операция — count++
```

<a id="sym-214051"></a>

## URelativeBodyAnimModifier::OnApply_Implementation::__anon41bf95880102

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Private/RelativeBodyAnimModifier.cpp, строка 265 · function

```
URelativeBodyAnimModifier::OnApply_Implementation::__anon41bf95880102(int32 VID)
```

Лямбда AST · строки 265–267

```
264 Захват лямбды — [&VLocations, QueryPoint]
266 Возвращает FVector3f::DistSquared(FVector3f(VLocations[VID]), QueryPoint)
```

<a id="sym-214052"></a>

## URelativeBodyAnimModifier::OnRevert_Implementation

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Private/RelativeBodyAnimModifier.cpp, строка 323 · function

```
void URelativeBodyAnimModifier::OnRevert_Implementation(UAnimSequence * InAnimation)
```

AST · строки 323–332

```
326 Перебор — for (const FName GeneratedNotifyTrack : GeneratedNotifyTracks)
328   Вызывает UAnimationBlueprintLibrary::RemoveAnimationNotifyTrack(InAnimation, GeneratedNotifyTrack)
331 Вызывает GeneratedNotifyTracks.Reset()
```

<a id="sym-214053"></a>

## URelativeBodyAnimModifier::GetPhysicsAsset

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Private/RelativeBodyAnimModifier.cpp, строка 334 · function

```
UPhysicsAsset * URelativeBodyAnimModifier::GetPhysicsAsset() const
```

AST · строки 334–347

```
336 Если (PhysicsAssetOverride)
338   Возвращает PhysicsAssetOverride
341 Если (SkeletalMeshAsset)
343   Возвращает SkeletalMeshAsset->GetPhysicsAsset()
346 Возвращает nullptr
```

<a id="sym-214054"></a>

## URelativeBodyAnimModifier::CacheBodyDataForSourceMesh

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Private/RelativeBodyAnimModifier.cpp, строка 349 · function

```
void URelativeBodyAnimModifier::CacheBodyDataForSourceMesh(FRelativeBodySourceData & OutSourceData)
```

AST · строки 349–467

```
351 Объявляет — const int32 NumVertices = MeshDescription.Vertices().Num();
354 Объявляет — UPhysicsAsset* PhysicsAsset = GetPhysicsAsset();
355 Объявляет — const FReferenceSkeleton& RefSkeleton = SkeletalMeshAsset->GetRefSkeleton();
356 Объявляет — FSkeletalMeshAttributes MeshAttribs(MeshDescription);
357 Объявляет — FSkinWeightsVertexAttributesRef VertexSkinWeights = MeshAttribs.GetVertexSkinWeights();
360 Объявляет — const int32 NumBones = MeshAttribs.GetNumBones();
361 Вызывает OutSourceData.SourceVLocations.Empty()
362 Вызывает OutSourceData.SourceVLocations.AddUninitialized(NumVertices)
363 Вызывает OutSourceData.BodyIndicesToSourceBoneIndices.Empty()
364 Вызывает OutSourceData.SourceBoneIndicesToBodyIndices.Init(INDEX_NONE, NumBones)
366 Вызывает OutSourceData.SourceRetargetGlobalPose.Empty()
367 Вызывает FRelativeBodyAnimUtils::GetRefGlobalPos(OutSourceData.SourceRetargetGlobalPose, RefSkeleton)
369 Объявляет — TArray<FMatrix44f> SourceCacheToLocals;
370 Вызывает FRelativeBodyAnimUtils::GetRefPoseToLocalMatrices(SourceCacheToLocals, SkeletalMeshAsset, LODIndex, OutSourceData.SourceRetargetGlobalPose)
372 Вызывает OutSourceData.SourceVLocations.Empty()
373 Вызывает OutSourceData.SourceVLocations.AddUninitialized(NumVertices)
374 Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
376   Объявляет — FVertexBoneWeights BoneWeights = VertexSkinWeights.Get(FVertexID(VertexIndex));
377   Объявляет — const int32 InfluenceCount = BoneWeights.Num();
378   Записывает в OutSourceData.SourceVLocations[VertexIndex] значение FVector3f(0, 0, 0)
380   Объявляет — int32 VertexMajorBoneIndex = INDEX_NONE;
381   Объявляет — float VertexMajorBoneWeight = 0.;
382   Объявляет — FName VertexMajorBoneName;
383   Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < InfluenceCount; ++InfluenceIndex)
385     Объявляет — int32 InfluenceBoneIndex = BoneWeights[InfluenceIndex].GetBoneIndex();
386     Объявляет — float InfluenceBoneWeight = BoneWeights[InfluenceIndex].GetWeight();
387     Объявляет — FName InfluenceBoneName = RefSkeleton.GetBoneName(InfluenceBoneIndex);
388     Вызывает UE_LOGF(LogAnimation, Log, "Source %d: Bone '%ls'[%f].", VertexIndex, *InfluenceBoneName.ToString(), InfluenceBoneWeight)
389     Если (InfluenceBoneWeight > VertexMajorBoneWeight)
391       Записывает в VertexMajorBoneIndex значение InfluenceBoneIndex
392       Записывает в VertexMajorBoneWeight значение InfluenceBoneWeight
393       Записывает в VertexMajorBoneName значение InfluenceBoneName
396     Объявляет — const FMatrix44f RefToLocal = SourceCacheToLocals[InfluenceBoneIndex];
397     Обновляет OutSourceData.SourceVLocations[VertexIndex] операцией += с RefToLocal.TransformPosition(MeshDescription.GetVertexPosition(VertexIndex)) * InfluenceBoneWeight
399   Объявляет — const int32 ParentBodyIndex = PhysicsAsset->FindBodyIndex(VertexMajorBoneName);
400   Объявляет — FName ParentBoneName;
401   Если (ParentBodyIndex == INDEX_NONE)
402     Записывает в ParentBoneName значение FRelativeBodyAnimUtils::FindParentBodyBoneName(VertexMajorBoneName, RefSkeleton, PhysicsAsset)
403   Иначе
404     Записывает в ParentBoneName значение PhysicsAsset->SkeletalBodySetups[ParentBodyIndex]->BoneName
405   Объявляет — const int32 ParentBoneIndex = RefSkeleton.FindBoneIndex(ParentBoneName);
406   Если (ParentBoneIndex == INDEX_NONE)
406     Переходит к следующей итерации — continue;
408   Если (OutSourceData.SourceBoneIndicesToBodyIndices[ParentBoneIndex] == INDEX_NONE)
410     Записывает в OutSourceData.SourceBoneIndicesToBodyIndices[ParentBoneIndex] значение OutSourceData.BodyIndicesToSourceBoneIndices.Num()
411     Вызывает OutSourceData.BodyIndicesToSourceBoneIndices.Add(ParentBoneIndex)
413     Объявляет — TArray<int32>& VertexIndicesInfluenced = OutSourceData.SourceVertexIndicesInfluencedByBodyIndices.AddDefaulted_GetRef();
414     Вызывает VertexIndicesInfluenced.Add(VertexIndex)
416   Иначе
417     Вызывает OutSourceData.SourceVertexIndicesInfluencedByBodyIndices[OutSourceData.SourceBoneIndicesToBodyIndices[ParentBoneIndex]].Add(VertexIndex)
421 Объявляет — int32 NumBodies = OutSourceData.BodyIndicesToSourceBoneIndices.Num();
422 Вызывает OutSourceData.BodyIndicesParentBodyIndices.Empty()
423 Вызывает OutSourceData.BodyIndicesParentBodyIndices.SetNum(NumBodies)
424 Вызывает OutSourceData.BodyIndicesToIgnore.Empty()
425 Вызывает OutSourceData.IsDomainBody.Empty()
426 Вызывает OutSourceData.BodyIndicesToIgnore.SetNum(NumBodies)
427 Вызывает OutSourceData.IsDomainBody.SetNum(NumBodies)
428 Цикл — for (int32 idx = 0; idx < NumBodies; ++idx)
430   Объявляет — FName BoneName = RefSkeleton.GetBoneName(OutSourceData.BodyIndicesToSourceBoneIndices[idx]);
431   Объявляет — FName ParentBoneName = FRelativeBodyAnimUtils::FindParentBodyBoneName(BoneName, RefSkeleton, PhysicsAsset);
432   Объявляет — int32 BodyIndicesParentBoneIndex = RefSkeleton.FindBoneIndex(ParentBoneName);
433   Если (BodyIndicesParentBoneIndex != INDEX_NONE)
435     Записывает в OutSourceData.BodyIndicesParentBodyIndices[idx] значение OutSourceData.SourceBoneIndicesToBodyIndices[BodyIndicesParentBoneIndex]
437   Иначе
439     Записывает в OutSourceData.BodyIndicesParentBodyIndices[idx] значение INDEX_NONE
442   Записывает в OutSourceData.BodyIndicesToIgnore[idx] значение true
443   Записывает в OutSourceData.IsDomainBody[idx] значение false
444   Вызывает UE_LOGF(LogAnimation, Log, "%d: Bone '%ls' [%d verts].", idx, *BoneName.ToString(), OutSourceData.SourceVertexIndicesInfluencedByBodyIndices[idx].Num())
446 Перебор — for (FName BodyName : DomainBodyNames)
448   Объявляет — int32 BodyIndex = PhysicsAsset->FindBodyIndex(BodyName);
449   Если (BodyIndex != INDEX_NONE)
451     Объявляет — FName BoneName = PhysicsAsset->SkeletalBodySetups[BodyIndex]->BoneName;
452     Объявляет — int32 BoneIndex = RefSkeleton.FindBoneIndex(BoneName);
453     Записывает в OutSourceData.BodyIndicesToIgnore[OutSourceData.SourceBoneIndicesToBodyIndices[BoneIndex]] значение false
454     Записывает в OutSourceData.IsDomainBody[OutSourceData.SourceBoneIndicesToBodyIndices[BoneIndex]] значение true
457 Перебор — for (FName BodyName : ContactBodyNames)
459   Объявляет — int32 BodyIndex = PhysicsAsset->FindBodyIndex(BodyName);
460   Если (BodyIndex != INDEX_NONE)
462     Объявляет — FName BoneName = PhysicsAsset->SkeletalBodySetups[BodyIndex]->BoneName;
463     Объявляет — int32 BoneIndex = RefSkeleton.FindBoneIndex(BoneName);
464     Записывает в OutSourceData.BodyIndicesToIgnore[OutSourceData.SourceBoneIndicesToBodyIndices[BoneIndex]] значение false
```

<a id="sym-214055"></a>

## URelativeBodyAnimModifier::GetRefToAnimPoseMatrices

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Private/RelativeBodyAnimModifier.cpp, строка 469 · function

```
void URelativeBodyAnimModifier::GetRefToAnimPoseMatrices(TArray<FMatrix44f> & OutRefToPose,const FAnimPose & AnimPose) const
```

AST · строки 469–497

```
471 Объявляет — const FReferenceSkeleton& RefSkeleton = SkeletalMeshAsset->GetRefSkeleton();
472 Объявляет — const TArray<FMatrix44f>& RefBasesInvMatrix = SkeletalMeshAsset->GetRefBasesInvMatrix();
474 Вызывает OutRefToPose.Init(FMatrix44f::Identity, RefBasesInvMatrix.Num())
476 Объявляет — const FSkeletalMeshLODRenderData& LOD = SkeletalMeshAsset->GetResourceForRendering()->LODRenderData[LODIndex];
477 Объявляет — const TArray<FBoneIndexType>* RequiredBoneSets[3] = { &LOD.ActiveBoneIndices, nullptr, NULL };
478 Цикл — for (int32 RequiredBoneSetIndex = 0; RequiredBoneSets[RequiredBoneSetIndex] != NULL; RequiredBoneSetIndex++)
480   Объявляет — const TArray<FBoneIndexType>& RequiredBoneIndices = *RequiredBoneSets[RequiredBoneSetIndex];
481   Цикл — for (int32 BoneIndex = 0; BoneIndex < RequiredBoneIndices.Num(); BoneIndex++)
483     Объявляет — const int32 ThisBoneIndex = RequiredBoneIndices[BoneIndex];
484     Если (RefBasesInvMatrix.IsValidIndex(ThisBoneIndex))
486       Объявляет — FName ThisBoneName = RefSkeleton.GetBoneName(ThisBoneIndex);
487       Объявляет — const FTransform ThisBoneTransform = UAnimPoseExtensions::GetBonePose(AnimPose, ThisBoneName, EAnimPoseSpaces::World);
488       Записывает в OutRefToPose[ThisBoneIndex] значение static_cast<FMatrix44f>(ThisBoneTransform.ToMatrixWithScale())
493 Цикл — for (int32 ThisBoneIndex = 0; ThisBoneIndex < OutRefToPose.Num(); ++ThisBoneIndex)
495   Записывает в OutRefToPose[ThisBoneIndex] значение RefBasesInvMatrix[ThisBoneIndex] * OutRefToPose[ThisBoneIndex]
```

<a id="sym-214056"></a>

## URelativeBodyAnimModifier::GetSkinnedVertices

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Private/RelativeBodyAnimModifier.cpp, строка 499 · function

```
void URelativeBodyAnimModifier::GetSkinnedVertices(TArray<FVector3f> & VLocations,const TArray<FMatrix44f> & RefToPoseMatrices)
```

AST · строки 499–526

```
501 Объявляет — const int32 NumVertices = MeshDescription.Vertices().Num();
502 Вызывает VLocations.Empty()
503 Вызывает VLocations.AddUninitialized(NumVertices)
506 Объявляет — FReferenceSkeleton& RefSkeleton = SkeletalMeshAsset->GetRefSkeleton();
507 Объявляет — FSkeletalMeshAttributes MeshAttribs(MeshDescription);
508 Объявляет — FSkinWeightsVertexAttributesRef VertexSkinWeights = MeshAttribs.GetVertexSkinWeights();
511 Объявляет — const int32 NumBones = MeshAttribs.GetNumBones();
512 Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
514   Объявляет — FVertexBoneWeights BoneWeights = VertexSkinWeights.Get(FVertexID(VertexIndex));
515   Объявляет — const int32 InfluenceCount = BoneWeights.Num();
516   Записывает в VLocations[VertexIndex] значение FVector3f(0, 0, 0)
517   Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < InfluenceCount; ++InfluenceIndex)
519     Объявляет — int32 InfluenceBoneIndex = BoneWeights[InfluenceIndex].GetBoneIndex();
520     Объявляет — float InfluenceBoneWeight = BoneWeights[InfluenceIndex].GetWeight();
522     Объявляет — const FMatrix44f& RefToPose = RefToPoseMatrices[InfluenceBoneIndex];
523     Обновляет VLocations[VertexIndex] операцией += с RefToPose.TransformPosition(MeshDescription.GetVertexPosition(VertexIndex)) * InfluenceBoneWeight
```

<a id="sym-214057"></a>

## FRelativeBodyAnimUtilsModule::StartupModule

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Private/RelativeBodyAnimUtilsModule.cpp, строка 7 · function

```
void FRelativeBodyAnimUtilsModule::StartupModule()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-214058"></a>

## FRelativeBodyAnimUtilsModule::ShutdownModule

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Private/RelativeBodyAnimUtilsModule.cpp, строка 11 · function

```
void FRelativeBodyAnimUtilsModule::ShutdownModule()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-214059"></a>

## FindRelativeBodyModifier

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Private/RelativeBodyBlueprintFunctions.cpp, строка 12 · function

```
TRelativeBodyClass * FindRelativeBodyModifier(UAnimationModifiersAssetUserData * AssetUserData)
```

AST · строки 12–24

```
14 Объявляет — const TArray<UAnimationModifier*>& ModifierInstances = AssetUserData->GetAnimationModifierInstances();
15 Перебор — for (UAnimationModifier* Modifier : ModifierInstances)
17   Если (TRelativeBodyClass* CheckInst = Cast<TRelativeBodyClass>(Modifier))
19     Возвращает CheckInst
23 Возвращает nullptr
```

<a id="sym-214060"></a>

## FindExactTypeBodyModifier

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Private/RelativeBodyBlueprintFunctions.cpp, строка 27 · function

```
TRelativeBodyClass * FindExactTypeBodyModifier(UAnimationModifiersAssetUserData * AssetUserData)
```

AST · строки 27–39

```
29 Объявляет — const TArray<UAnimationModifier*>& ModifierInstances = AssetUserData->GetAnimationModifierInstances();
30 Перебор — for (UAnimationModifier* Modifier : ModifierInstances)
32   Если (TRelativeBodyClass* CheckInst = ExactCast<TRelativeBodyClass>(Modifier))
34     Возвращает CheckInst
38 Возвращает nullptr
```

<a id="sym-214061"></a>

## URelativeBodyAnimBlueprintFunctions::SetPropAttachBone

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Private/RelativeBodyBlueprintFunctions.cpp, строка 41 · function

```
void URelativeBodyAnimBlueprintFunctions::SetPropAttachBone(FPropsInfo & Info,FName AttachBoneName)
```

Выполняет присваивание Info.SocketName из AttachBoneName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–44

```
43 Записывает в Info.SocketName значение AttachBoneName
```

<a id="sym-214062"></a>

## URelativeBodyAnimBlueprintFunctions::GetPropAttachBone

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Private/RelativeBodyBlueprintFunctions.cpp, строка 46 · function

```
FName URelativeBodyAnimBlueprintFunctions::GetPropAttachBone(const FPropsInfo & Info)
```

AST · строки 46–49

```
48 Возвращает Info.SocketName
```

<a id="sym-214063"></a>

## URelativeBodyAnimBlueprintFunctions::GetSegmentStartTime

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Private/RelativeBodyBlueprintFunctions.cpp, строка 51 · function

```
float URelativeBodyAnimBlueprintFunctions::GetSegmentStartTime(const FAnimNotifyEvent & AnimNotifyEvent)
```

Возвращает результат AnimNotifyEvent.GetTime без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает AnimNotifyEvent.GetTime()
```

<a id="sym-214064"></a>

## URelativeBodyAnimBlueprintFunctions::SetRelativeAnimModifiers

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Private/RelativeBodyBlueprintFunctions.cpp, строка 56 · function

```
void URelativeBodyAnimBlueprintFunctions::SetRelativeAnimModifiers(TArray<UAnimSequenceBase * > & AnimationList,const FPropBodyAnimModifierOptions & Options)
```

AST · строки 56–121

```
58 Перебор — for (UAnimSequenceBase* Anim : AnimationList)
60   Объявляет — UAnimationModifiersAssetUserData* AssetUserData = Anim->GetAssetUserData<UAnimationModifiersAssetUserData>();
61   Если (!AssetUserData)
63     Вызывает UE_LOGF(LogAnimation, Warning, "Unable to find modifier user data for anim: %ls", *Anim->GetName())
64     Переходит к следующей итерации — continue;
67   Объявляет — TObjectPtr<URelativePropsAnimModifier> UpdateModifierInst = FindRelativeBodyModifier<URelativePropsAnimModifier>(AssetUserData);
68   Если (!UpdateModifierInst)
70     Если (!AssetUserData->AddAnimationModifierOfClass(Anim, URelativePropsAnimModifier::StaticClass()))
72       Вызывает UE_LOGF(LogAnimation, Warning, "Unable to create new modifier for anim: %ls", *Anim->GetName())
73       Переходит к следующей итерации — continue;
76     Записывает в UpdateModifierInst значение FindRelativeBodyModifier<URelativePropsAnimModifier>(AssetUserData)
79   Если (!UpdateModifierInst)
81     Переходит к следующей итерации — continue;
84   Вызывает UpdateModifierInst->PropsData.Empty(Options.PropMeshSettings.Num())
85   Перебор — for (const FPropsInfo& PropInfo : Options.PropMeshSettings)
87     Вызывает UpdateModifierInst->PropsData.Add(PropInfo)
89   Записывает в UpdateModifierInst->bPropsFloorInfoBaking значение Options.bPropsFloorInfoBaking
90   Записывает в UpdateModifierInst->PropsNotifyClass значение Options.PropNotifyClass
93   Записывает в UpdateModifierInst->SampleRate значение Options.SampleRate
94   Записывает в UpdateModifierInst->ContactThreshold значение Options.ContactThreshold
95   Записывает в UpdateModifierInst->SkeletalMeshAsset значение Options.SkeletalMeshAsset
96   Записывает в UpdateModifierInst->PhysicsAssetOverride значение Options.PhysicsAssetOverride
97   Записывает в UpdateModifierInst->DomainBodyNames значение Options.DomainBodyNames
98   Записывает в UpdateModifierInst->ContactBodyNames значение Options.ContactBodyNames
99   Записывает в UpdateModifierInst->NotifyClass значение nullptr
102   Объявляет — bool bUpdateSeparateBodyModifier = false;
103   Объявляет — TObjectPtr<URelativeBodyAnimModifier> BodyModifierInst = FindExactTypeBodyModifier<URelativeBodyAnimModifier>(AssetUserData);
104   Если (Options.NotifyClass != nullptr && BodyModifierInst != nullptr)
107     Записывает в bUpdateSeparateBodyModifier значение true
108     Записывает в BodyModifierInst->SampleRate значение Options.SampleRate
109     Записывает в BodyModifierInst->ContactThreshold значение Options.ContactThreshold
110     Записывает в BodyModifierInst->SkeletalMeshAsset значение Options.SkeletalMeshAsset
111     Записывает в BodyModifierInst->PhysicsAssetOverride значение Options.PhysicsAssetOverride
112     Записывает в BodyModifierInst->DomainBodyNames значение Options.DomainBodyNames
113     Записывает в BodyModifierInst->ContactBodyNames значение Options.ContactBodyNames
114     Записывает в BodyModifierInst->NotifyClass значение Options.NotifyClass
116   Иначе
118     Записывает в UpdateModifierInst->NotifyClass значение Options.NotifyClass
```

<a id="sym-214065"></a>

## URelativeBodyAnimBlueprintFunctions::BulkUpdateRelativeBodyModifiers

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Private/RelativeBodyBlueprintFunctions.cpp, строка 123 · function

```
void URelativeBodyAnimBlueprintFunctions::BulkUpdateRelativeBodyModifiers(TArray<UAnimSequenceBase * > & AnimationList,const FRelativeBodyAnimModifierOptions & Options)
```

AST · строки 123–168

```
125 Объявляет — FScopedSlowTask ApplyModifiersTask(static_cast<float>(AnimationList.Num()), LOCTEXT("BulkUpdateProgress", "Updating and applying modifier to animation list"));
126 Вызывает ApplyModifiersTask.MakeDialog()
127 Перебор — for (UAnimSequenceBase* Anim : AnimationList)
129   Вызывает ApplyModifiersTask.EnterProgressFrame(1.0f, FText::FromString(Anim->GetName()))
130   Объявляет — UAnimationModifiersAssetUserData* AssetUserData = Anim->GetAssetUserData<UAnimationModifiersAssetUserData>();
131   Если (!AssetUserData)
133     Вызывает UE_LOGF(LogAnimation, Warning, "Unable to find modifier user data for anim: %ls", *Anim->GetName())
134     Переходит к следующей итерации — continue;
137   Объявляет — TObjectPtr<URelativeBodyAnimModifier> UpdateModifierInst = FindRelativeBodyModifier<URelativeBodyAnimModifier>(AssetUserData);
138   Если (!UpdateModifierInst)
140     Если (!AssetUserData->AddAnimationModifierOfClass(Anim, URelativeBodyAnimModifier::StaticClass()))
142       Вызывает UE_LOGF(LogAnimation, Warning, "Unable to create new modifier for anim: %ls", *Anim->GetName())
143       Переходит к следующей итерации — continue;
146     Записывает в UpdateModifierInst значение FindRelativeBodyModifier<URelativeBodyAnimModifier>(AssetUserData)
149   Если (!UpdateModifierInst)
151     Переходит к следующей итерации — continue;
154   Записывает в UpdateModifierInst->SampleRate значение Options.SampleRate
155   Записывает в UpdateModifierInst->ContactThreshold значение Options.ContactThreshold
156   Записывает в UpdateModifierInst->SkeletalMeshAsset значение Options.SkeletalMeshAsset
157   Записывает в UpdateModifierInst->PhysicsAssetOverride значение Options.PhysicsAssetOverride
158   Записывает в UpdateModifierInst->DomainBodyNames значение Options.DomainBodyNames
159   Записывает в UpdateModifierInst->ContactBodyNames значение Options.ContactBodyNames
160   Записывает в UpdateModifierInst->NotifyClass значение Options.NotifyClass
162   Объявляет — UAnimSequence* AnimSeq = Cast<UAnimSequence>(Anim);
163   Если (AnimSeq)
165     Вызывает UpdateModifierInst->ApplyToAnimationSequence(AnimSeq)
```

<a id="sym-214066"></a>

## URelativeBodyAnimBlueprintFunctions::BulkUpdatePropBodyModifiers

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Private/RelativeBodyBlueprintFunctions.cpp, строка 170 · function

```
void URelativeBodyAnimBlueprintFunctions::BulkUpdatePropBodyModifiers(TArray<UAnimSequenceBase * > & AnimationList,const FPropBodyAnimModifierOptions & Options)
```

AST · строки 170–208

```
172 Объявляет — FScopedSlowTask ApplyModifiersTask(static_cast<float>(AnimationList.Num()), LOCTEXT("BulkUpdatePropProgress", "Updating and applying prop/body modifiers to animation list"));
173 Вызывает ApplyModifiersTask.MakeDialog()
174 Вызывает SetRelativeAnimModifiers(AnimationList, Options)
176 Перебор — for (UAnimSequenceBase* Anim : AnimationList)
178   Вызывает ApplyModifiersTask.EnterProgressFrame(1.0f, FText::FromString(Anim->GetName()))
179   Объявляет — UAnimationModifiersAssetUserData* AssetUserData = Anim->GetAssetUserData<UAnimationModifiersAssetUserData>();
180   Если (!AssetUserData)
182     Вызывает UE_LOGF(LogAnimation, Warning, "Unable to find modifier user data for anim: %ls", *Anim->GetName())
183     Переходит к следующей итерации — continue;
186   Объявляет — TObjectPtr<URelativePropsAnimModifier> PropModifierInst = FindRelativeBodyModifier<URelativePropsAnimModifier>(AssetUserData);
187   Объявляет — TObjectPtr<URelativeBodyAnimModifier> BodyModifierInst = FindExactTypeBodyModifier<URelativeBodyAnimModifier>(AssetUserData);
188   Если (!PropModifierInst && !BodyModifierInst)
190     Переходит к следующей итерации — continue;
193   Объявляет — UAnimSequence* AnimSeq = Cast<UAnimSequence>(Anim);
194   Если (!AnimSeq)
196     Переходит к следующей итерации — continue;
199   Если (PropModifierInst)
201     Вызывает PropModifierInst->ApplyToAnimationSequence(AnimSeq)
203   Если (BodyModifierInst)
205     Вызывает BodyModifierInst->ApplyToAnimationSequence(AnimSeq)
```

<a id="sym-214067"></a>

## FRelativeBodyPhysicsUtils::CalcReferenceShapeScale3D

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Private/RelativeBodyUtils.cpp, строка 10 · function

```
FVector3f FRelativeBodyPhysicsUtils::CalcReferenceShapeScale3D(FKShapeElem * ShapeElem)
```

AST · строки 10–52

```
12 Объявляет — FVector3f ElementScale3D = FVector3f::One();
13 Выбор ветви — switch (ShapeElem->GetShapeType())
15   Ветка EAggCollisionShape::Sphere
17     Объявляет — FKSphereElem* SphereElem = static_cast<FKSphereElem*>(ShapeElem);
18     Записывает в ElementScale3D значение FVector3f(SphereElem->Radius)
19     Выходит из ближайшего цикла или switch — break;
22   Ветка EAggCollisionShape::Box
24     Объявляет — FKBoxElem* BoxElem = static_cast<FKBoxElem*>(ShapeElem);
25     Записывает в ElementScale3D значение FVector3f(BoxElem->X, BoxElem->Y, BoxElem->Z)
26     Выходит из ближайшего цикла или switch — break;
29   Ветка EAggCollisionShape::Sphyl
31     Объявляет — FKSphylElem* CapsuleElem = static_cast<FKSphylElem*>(ShapeElem);
32     Записывает в ElementScale3D.X значение CapsuleElem->Radius
33     Записывает в ElementScale3D.Y значение CapsuleElem->Radius
34     Записывает в ElementScale3D.Z значение CapsuleElem->Length * 0.5f + CapsuleElem->Radius
35     Выходит из ближайшего цикла или switch — break;
38   Ветка EAggCollisionShape::Convex
41     Выходит из ближайшего цикла или switch — break;
43   Ветка default
46     Выходит из ближайшего цикла или switch — break;
49 Вызывает ensure(!FMath::IsNearlyZero(ElementScale3D.X) && !FMath::IsNearlyZero(ElementScale3D.Y) && !FMath::IsNearlyZero(ElementScale3D.Z))
51 Возвращает ElementScale3D
```

<a id="sym-214068"></a>

## FRelativeBodyAnimUtils::FindParentBodyBoneName

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Private/RelativeBodyUtils.cpp, строка 55 · function

```
FName FRelativeBodyAnimUtils::FindParentBodyBoneName(const FName BoneName,const FReferenceSkeleton & RefSkeleton,const UPhysicsAsset * PhysicsAsset)
```

AST · строки 55–75

```
57 Если (!PhysicsAsset)
59   Возвращает NAME_None
62 Объявляет — const int32 StartBoneIndex = RefSkeleton.FindBoneIndex(BoneName);
63 Если (StartBoneIndex == INDEX_NONE)
65   Возвращает NAME_None
68 Объявляет — const int32 ParentBodyIndex = PhysicsAsset->FindParentBodyIndex(RefSkeleton, StartBoneIndex);
69 Если (!PhysicsAsset->SkeletalBodySetups.IsValidIndex(ParentBodyIndex) || !PhysicsAsset->SkeletalBodySetups[ParentBodyIndex])
71   Возвращает NAME_None
74 Возвращает PhysicsAsset->SkeletalBodySetups[ParentBodyIndex]->BoneName
74 Операция — ;
```

<a id="sym-214069"></a>

## FRelativeBodyAnimUtils::GetRefGlobalPos

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Private/RelativeBodyUtils.cpp, строка 77 · function

```
void FRelativeBodyAnimUtils::GetRefGlobalPos(TArray<FTransform> & GlobalRefPose,const FReferenceSkeleton & RefSkeleton)
```

AST · строки 77–106

```
80 Объявляет — TArray<FTransform> RetargetLocalPose = RefSkeleton.GetRefBonePose();
81 Записывает в GlobalRefPose значение RetargetLocalPose
83 Объявляет — int32 NumBones = RefSkeleton.GetNum();
86 Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
88   Объявляет — const int32 ParentIndex = RefSkeleton.GetParentIndex(BoneIndex);
89   Если (ParentIndex == INDEX_NONE)
92     Записывает в GlobalRefPose[BoneIndex] значение RetargetLocalPose[BoneIndex]
93     Переходит к следующей итерации — continue;
95   Объявляет — const FTransform& ChildLocalTransform = RetargetLocalPose[BoneIndex];
96   Объявляет — const FTransform& ParentGlobalTransform = GlobalRefPose[ParentIndex];
97   Записывает в GlobalRefPose[BoneIndex] значение ChildLocalTransform * ParentGlobalTransform
101 Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
103   Вызывает RetargetLocalPose[BoneIndex].SetScale3D(FVector::OneVector)
104   Вызывает GlobalRefPose[BoneIndex].SetScale3D(FVector::OneVector)
```

<a id="sym-214070"></a>

## FRelativeBodyAnimUtils::GetRefPoseToLocalMatrices

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Private/RelativeBodyUtils.cpp, строка 108 · function

```
void FRelativeBodyAnimUtils::GetRefPoseToLocalMatrices(TArray<FMatrix44f> & OutRefToLocals,TObjectPtr<USkeletalMesh> SkeletalMeshAsset,int32 LODIndex,const TArray<FTransform> & RetargetGlobalPose)
```

AST · строки 108–136

```
110 Объявляет — const TArray<FMatrix44f>& RefBasesInvMatrix = SkeletalMeshAsset->GetRefBasesInvMatrix();
111 Вызывает OutRefToLocals.Init(FMatrix44f::Identity, RefBasesInvMatrix.Num())
113 Объявляет — const FSkeletalMeshLODRenderData& LOD = SkeletalMeshAsset->GetResourceForRendering()->LODRenderData[LODIndex];
114 Объявляет — const TArray<FBoneIndexType>* RequiredBoneSets[3] = { &LOD.ActiveBoneIndices, nullptr, NULL };
115 Цикл — for (int32 RequiredBoneSetIndex = 0; RequiredBoneSets[RequiredBoneSetIndex] != NULL; RequiredBoneSetIndex++)
117   Объявляет — const TArray<FBoneIndexType>& RequiredBoneIndices = *RequiredBoneSets[RequiredBoneSetIndex];
118   Цикл — for (int32 BoneIndex = 0; BoneIndex < RequiredBoneIndices.Num(); BoneIndex++)
120     Объявляет — const int32 ThisBoneIndex = RequiredBoneIndices[BoneIndex];
121     Если (RefBasesInvMatrix.IsValidIndex(ThisBoneIndex))
123       Записывает в OutRefToLocals[ThisBoneIndex] значение FMatrix44f::Identity
124       Если (RetargetGlobalPose.IsValidIndex(ThisBoneIndex))
126         Записывает в OutRefToLocals[ThisBoneIndex] значение static_cast<FMatrix44f>(RetargetGlobalPose[ThisBoneIndex].ToMatrixWithScale())
132 Цикл — for (int32 ThisBoneIndex = 0; ThisBoneIndex < OutRefToLocals.Num(); ++ThisBoneIndex)
134   Записывает в OutRefToLocals[ThisBoneIndex] значение RefBasesInvMatrix[ThisBoneIndex] * OutRefToLocals[ThisBoneIndex]
```

<a id="sym-214071"></a>

## FRelativeBodyAnimUtils::CalcVertLocationInUnitBody

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Private/RelativeBodyUtils.cpp, строка 138 · function

```
FVector3f FRelativeBodyAnimUtils::CalcVertLocationInUnitBody(const FVector3f & RefPoint,const FName BodyBoneName,const FReferenceSkeleton & SourceRefSkeleton,const TArray<FMatrix44f> & CacheToLocals,const TArray<FTransform> & SourceGlobalPose,UPhysicsAsset * SourcePhysicsAsset)
```

AST · строки 138–158

```
140 Объявляет — int32 SourceBodyIdx = SourcePhysicsAsset->FindBodyIndex(BodyBoneName);
141 Объявляет — FName SourceBodyBoneName = BodyBoneName;
142 Если (SourceBodyIdx == INDEX_NONE)
144   Записывает в SourceBodyBoneName значение FindParentBodyBoneName(BodyBoneName, SourceRefSkeleton, SourcePhysicsAsset)
145   Записывает в SourceBodyIdx значение SourcePhysicsAsset->FindBodyIndex(SourceBodyBoneName)
147 Объявляет — int32 SourceBoneIndex = SourceRefSkeleton.FindBoneIndex(SourceBodyBoneName);
148 Объявляет — FKShapeElem* ShapeElem = SourcePhysicsAsset->SkeletalBodySetups[SourceBodyIdx]->AggGeom.GetElement(0);
149 Объявляет — FTransform3f SourceBoneTransform(SourceGlobalPose[SourceBoneIndex]);
150 Объявляет — FTransform3f SourceBodyTransform(ShapeElem->GetTransform());
151 Объявляет — FVector3f ElementScale3D = FRelativeBodyPhysicsUtils::CalcReferenceShapeScale3D(ShapeElem);
153 Объявляет — FTransform3f CacheToLocalsTransform(CacheToLocals[SourceBoneIndex]);
154 Объявляет — FVector3f SourcePoint = (SourceBodyTransform * SourceBoneTransform).InverseTransformPosition( CacheToLocalsTransform.InverseTransformPosition(RefPoint));
156 Записывает в SourcePoint значение SourcePoint / ElementScale3D
157 Возвращает SourcePoint
```

<a id="sym-214072"></a>

## URelativeIKBulkExportHelper::BulkRetargetSequences

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Private/RelativeIKBulkExportHelper.cpp, строка 10 · function

```
void URelativeIKBulkExportHelper::BulkRetargetSequences(UIKRetargeter * RetargetAsset,const TArray<UAnimSequence * > & RetargetSequenceList,const FString & OutPath,USkeletalMesh * SourceMesh,USkeletalMesh * TargetMesh)
```

AST · строки 10–47

```
17 Если (RetargetSequenceList.IsEmpty())
19   Завершает вызов без значения
22 Объявляет — FIKRetargetBatchOperationContext BatchContext;
23 Записывает в BatchContext.NameRule.FolderPath значение OutPath
24 Записывает в BatchContext.SourceMesh значение SourceMesh
25 Записывает в BatchContext.TargetMesh значение TargetMesh
26 Записывает в BatchContext.IKRetargetAsset значение RetargetAsset
33 Записывает в BatchContext.bOverwriteExistingFiles значение true
35 Перебор — for (const TObjectPtr<UAnimSequence> Seq : RetargetSequenceList)
37   Если (!Seq)
39     Переходит к следующей итерации — continue;
42   Вызывает BatchContext.AssetsToRetarget.Add(Seq)
45 Объявляет — const TStrongObjectPtr<UIKRetargetBatchOperation> BatchOperation(NewObject<UIKRetargetBatchOperation>());
46 Вызывает BatchOperation->RunRetarget(BatchContext)
```

<a id="sym-214073"></a>

## FindLowestIndex

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Private/RelativePropsAnimModifier.cpp, строка 30 · function

```
int32 FindLowestIndex(const TArray<FVector3f> & Points)
```

AST · строки 30–46

```
32 Если (Points.Num() == 0)
34   Возвращает INDEX_NONE
37 Объявляет — auto It = Algo::MinElement( Points, [](const FVector3f& A, const FVector3f& B) { return A.Z < B.Z; } );
45 Возвращает It ? UE_PTRDIFF_TO_INT32(It - Points.GetData()) : INDEX_NONE
```

<a id="sym-214074"></a>

## FindLowestIndex::__anon1960202e0102

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Private/RelativePropsAnimModifier.cpp, строка 40 · function

```
FindLowestIndex::__anon1960202e0102(const FVector3f& A, const FVector3f& B)
```

Лямбда AST · строки 40–42

```
39 Захват лямбды — []
41 Возвращает A.Z < B.Z
```

<a id="sym-214075"></a>

## FindHighestIndex

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Private/RelativePropsAnimModifier.cpp, строка 48 · function

```
int32 FindHighestIndex(const TArray<FVector3f> & Points)
```

AST · строки 48–64

```
50 Если (Points.Num() == 0)
52   Возвращает INDEX_NONE
55 Объявляет — auto It = Algo::MinElement( Points, [](const FVector3f& A, const FVector3f& B) { return A.Z > B.Z; } );
63 Возвращает It ? UE_PTRDIFF_TO_INT32(It - Points.GetData()) : INDEX_NONE
```

<a id="sym-214076"></a>

## FindHighestIndex::__anon1960202e0202

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Private/RelativePropsAnimModifier.cpp, строка 58 · function

```
FindHighestIndex::__anon1960202e0202(const FVector3f& A, const FVector3f& B)
```

Лямбда AST · строки 58–60

```
57 Захват лямбды — []
59 Возвращает A.Z > B.Z
```

<a id="sym-214077"></a>

## FPropsMeshAndTree::FPropsMeshAndTree

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Private/RelativePropsAnimModifier.cpp, строка 72 · function

```
FPropsMeshAndTree::FPropsMeshAndTree()
```

AST · строки 72–73

```
73 Инициализирует — : AABBTree(&Mesh, false)
73 Пустое тело функции.
```

<a id="sym-214078"></a>

## FPropsMeshAndTree::Init

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Private/RelativePropsAnimModifier.cpp, строка 75 · function

```
void FPropsMeshAndTree::Init(const FMeshDescription * MeshDesc)
```

AST · строки 75–111

```
77 Объявляет — FMeshDescriptionToDynamicMesh Converter;
78 Вызывает Converter.Convert(MeshDesc, Mesh)
83 Объявляет — int32 MaxVid = Mesh.MaxVertexID();
84 Объявляет — int32 OriginalCount = MeshDesc->Vertices().Num();
85 Вызывает DynVidToSourceVid.SetNumUninitialized(MaxVid)
86 Перебор — for (int32 Vid : Mesh.VertexIndicesItr())
91   Записывает в DynVidToSourceVid[Vid] значение (Vid < OriginalCount) ? Vid : INDEX_NONE
95 Перебор — for (int32 Vid : Mesh.VertexIndicesItr())
97   Если (Vid >= OriginalCount)
99     Объявляет — FVector3d SplitPos = Mesh.GetVertex(Vid);
100     Цикл — for (int32 OrigVid = 0; OrigVid < OriginalCount; ++OrigVid)
102       Если (Mesh.GetVertex(OrigVid).Equals(SplitPos, SMALL_NUMBER))
104         Записывает в DynVidToSourceVid[Vid] значение OrigVid
105         Выходит из ближайшего цикла или switch — break;
110 Вызывает AABBTree.Build()
```

<a id="sym-214079"></a>

## FPropsMeshAndTree::UpdateVertexPositions

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Private/RelativePropsAnimModifier.cpp, строка 114 · function

```
void FPropsMeshAndTree::UpdateVertexPositions(TArray<FVector3f> & VLocation)
```

AST · строки 114–125

```
116 Перебор — for (int32 Vid : Mesh.VertexIndicesItr())
118   Объявляет — int32 Src = (Vid < DynVidToSourceVid.Num()) ? DynVidToSourceVid[Vid] : Vid;
119   Если (Src >= 0 && Src < VLocation.Num())
121     Вызывает Mesh.SetVertex(Vid, FVector3d(VLocation[Src]))
124 Вызывает AABBTree.Build()
```

<a id="sym-214080"></a>

## FPropsInfo::GetPositionVertexBuffer

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Private/RelativePropsAnimModifier.cpp, строка 128 · function

```
const FPositionVertexBuffer & FPropsInfo::GetPositionVertexBuffer()
```

Границы Ctags · строки 128–146

```
130 Если (PropSkeletalMeshAsset != nullptr)
132   Объявляет — const FSkeletalMeshRenderData* RenderData = PropSkeletalMeshAsset->GetResourceForRendering();
133   Объявляет — const FSkeletalMeshLODRenderData& LODData = RenderData->LODRenderData[0];
134   Возвращает LODData.StaticVertexBuffers.PositionVertexBuffer
137 Если (PropStaticMeshAsset != nullptr)
139   Объявляет — const FStaticMeshLODResources& LODResources = PropStaticMeshAsset->GetRenderData()->LODResources[0];
140   Возвращает LODResources.VertexBuffers.PositionVertexBuffer
144 Объявляет — static FPositionVertexBuffer EmptyBuffer;
145 Возвращает EmptyBuffer
```

<a id="sym-214081"></a>

## FPropsInfo::GetMeshDescription

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Private/RelativePropsAnimModifier.cpp, строка 148 · function

```
FMeshDescription * FPropsInfo::GetMeshDescription(int32 LodIndex)
```

AST · строки 148–161

```
150 Если (PropSkeletalMeshAsset != nullptr)
152   Возвращает PropSkeletalMeshAsset->GetMeshDescription(LodIndex)
155 Если (PropStaticMeshAsset != nullptr)
157   Возвращает PropStaticMeshAsset->GetMeshDescription(LodIndex)
160 Возвращает nullptr
```

<a id="sym-214082"></a>

## FPropsInfo::ComputePropAnimPlayhead

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Private/RelativePropsAnimModifier.cpp, строка 163 · function

```
float FPropsInfo::ComputePropAnimPlayhead(float CharacterPlayhead) const
```

AST · строки 163–176

```
165 Если (!PropAnimSequence)
167   Возвращает -1.f
170 Если (!PropAnimIsLooping)
172   Возвращает FMath::Min(PropAnimSequence->GetPlayLength(), CharacterPlayhead-PropAnimStartTime)
175 Возвращает FMath::Fmod(CharacterPlayhead-PropAnimStartTime, PropAnimSequence->GetPlayLength())
```

<a id="sym-214083"></a>

## FPropsInfo::GetSkinnedVertices

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Private/RelativePropsAnimModifier.cpp, строка 178 · function

```
void FPropsInfo::GetSkinnedVertices(const TArray<FMatrix44f> & RefToPoseMatrices,TArray<FVector3f> & VLocation)
```

AST · строки 178–213

```
180 Если (!PropSkeletalMeshAsset)
182   Завершает вызов без значения
184 Объявляет — FMeshDescription* MeshDescriptionPtr = PropSkeletalMeshAsset->GetMeshDescription(0);
185 Если (!MeshDescriptionPtr)
187   Завершает вызов без значения
189 Объявляет — const int32 NumVertices = MeshDescriptionPtr->Vertices().Num();
192 Объявляет — FReferenceSkeleton& RefSkeleton = PropSkeletalMeshAsset->GetRefSkeleton();
193 Объявляет — FSkeletalMeshAttributes MeshAttribs(*MeshDescriptionPtr);
194 Объявляет — FSkinWeightsVertexAttributesRef VertexSkinWeights = MeshAttribs.GetVertexSkinWeights();
197 Объявляет — const int32 NumBones = MeshAttribs.GetNumBones();
198 Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
200   Объявляет — FVector3f NewPosition = FVector3f::ZeroVector;
201   Объявляет — FVertexBoneWeights BoneWeights = VertexSkinWeights.Get(FVertexID(VertexIndex));
202   Объявляет — const int32 InfluenceCount = BoneWeights.Num();
203   Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < InfluenceCount; ++InfluenceIndex)
205     Объявляет — int32 InfluenceBoneIndex = BoneWeights[InfluenceIndex].GetBoneIndex();
206     Объявляет — float InfluenceBoneWeight = BoneWeights[InfluenceIndex].GetWeight();
208     Объявляет — const FMatrix44f& RefToPose = RefToPoseMatrices[InfluenceBoneIndex];
209     Обновляет NewPosition операцией += с RefToPose.TransformPosition(MeshDescriptionPtr->GetVertexPosition(VertexIndex)) * InfluenceBoneWeight
211   Записывает в VLocation[VertexIndex] значение NewPosition
```

<a id="sym-214084"></a>

## FPropsInfo::GetRefToAnimPoseMatrices

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Private/RelativePropsAnimModifier.cpp, строка 215 · function

```
void FPropsInfo::GetRefToAnimPoseMatrices(float AnimPlayhead,TArray<FMatrix44f> & OutRefToPose) const
```

AST · строки 215–256

```
217 Если (!PropAnimSequence || !PropSkeletalMeshAsset)
219   Завершает вызов без значения
222 Объявляет — static FAnimPoseEvaluationOptions AnimPoseEvalOptions{ EAnimDataEvalType::Raw, true, false, false, nullptr, true, false };
232 Объявляет — FAnimPose AnimPose;
233 Вызывает UAnimPoseExtensions::GetAnimPoseAtTime(PropAnimSequence, AnimPlayhead, AnimPoseEvalOptions, AnimPose)
234 Объявляет — const FReferenceSkeleton& RefSkeleton = PropSkeletalMeshAsset->GetRefSkeleton();
235 Объявляет — const TArray<FMatrix44f>& RefBasesInvMatrix = PropSkeletalMeshAsset->GetRefBasesInvMatrix();
237 Вызывает OutRefToPose.Init(FMatrix44f::Identity, RefBasesInvMatrix.Num())
239 Объявляет — const FSkeletalMeshLODRenderData& LOD = PropSkeletalMeshAsset->GetResourceForRendering()->LODRenderData[0];
240 Объявляет — const TArray<FBoneIndexType>& RequiredBoneIndices = LOD.ActiveBoneIndices;
241 Цикл — for (int32 BoneIndex = 0; BoneIndex < RequiredBoneIndices.Num(); BoneIndex++)
243   Объявляет — const int32 ThisBoneIndex = RequiredBoneIndices[BoneIndex];
244   Если (RefBasesInvMatrix.IsValidIndex(ThisBoneIndex))
246     Объявляет — FName ThisBoneName = RefSkeleton.GetBoneName(ThisBoneIndex);
247     Объявляет — const FTransform ThisBoneTransform = UAnimPoseExtensions::GetBonePose(AnimPose, ThisBoneName, EAnimPoseSpaces::World);
248     Записывает в OutRefToPose[ThisBoneIndex] значение static_cast<FMatrix44f>(ThisBoneTransform.ToMatrixWithScale())
252 Цикл — for (int32 ThisBoneIndex = 0; ThisBoneIndex < OutRefToPose.Num(); ++ThisBoneIndex)
254   Записывает в OutRefToPose[ThisBoneIndex] значение RefBasesInvMatrix[ThisBoneIndex] * OutRefToPose[ThisBoneIndex]
```

<a id="sym-214085"></a>

## URelativePropsAnimModifier::OnApply_Implementation

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Private/RelativePropsAnimModifier.cpp, строка 258 · function

```
void URelativePropsAnimModifier::OnApply_Implementation(UAnimSequence * InAnimation)
```

AST с фрагментами · строки 258–571

```
261 Если (InAnimation == nullptr)
263   Вызывает UE_LOGF(LogAnimation, Error, "Cannot create RelativeBodyAnimNotify. Reason: Invalid Animation")
264   Завершает вызов без значения
267 Если (!SkeletalMeshAsset)
269   Вызывает UE_LOGF(LogAnimation, Error, "Cannot create RelativeBodyAnimNotify. Reason: Invalid SkeletalMeshComponent")
270   Завершает вызов без значения
273 Если (!SkeletalMeshAsset->CloneMeshDescription(LODIndex, MeshDescription))
275   Вызывает UE_LOGF(LogAnimation, Error, "Cannot create RelativeBodyAnimNotify. Reason: Could not clone mesh description")
276   Завершает вызов без значения
279 Если (!PropsNotifyClass || PropsNotifyClass == URelativeBodyAnimNotifyBase::StaticClass())
281   Вызывает UE_LOGF(LogAnimation, Error, "Cannot create RelativePropsAnimNotify. Reason: Must specify valid relative body notify subclass to create")
282   Завершает вызов без значения
285 Если (!PhysicsAssetOverride)
287   Вызывает UE_LOGF(LogAnimation, Warning, "RelativeBodyAnimModifier: No physics asset override specified, using skeletal mesh physics asset!")
291 Объявляет — UPhysicsAsset* PhysicsAsset = GetPhysicsAsset();
292 Объявляет — FReferenceSkeleton& RefSkeleton = SkeletalMeshAsset->GetRefSkeleton();
294 Если (!PhysicsAsset)
296   Вызывает UE_LOGF(LogAnimation, Error, "Cannot create RelativePropAnimNotify. Reason: Must specify valid physics asset")
297   Завершает вызов без значения
301 Вызывает CacheBodyDataForSourceMesh(CachedBodySourceData)
303 Объявляет — const TArray<int32>& BodyIndicesParentBodyIndices = CachedBodySourceData.BodyIndicesParentBodyIndices;
304 Объявляет — const TArray<bool>& BodyIndicesToIgnore = CachedBodySourceData.BodyIndicesToIgnore;
305 Объявляет — const TArray<bool>& IsDomainBodyIndices = CachedBodySourceData.IsDomainBody;
306 Объявляет — const TArray<int32>& BodyIndicesToBoneIndices = CachedBodySourceData.BodyIndicesToSourceBoneIndices;
307 Объявляет — const TArray<int32>& BoneIndicesToBodyIndices = CachedBodySourceData.SourceBoneIndicesToBodyIndices;
308 Объявляет — const TArray<TArray<int32>>& VertexIndicesInfluencedByBodyIndices = CachedBodySourceData.SourceVertexIndicesInfluencedByBodyIndices;
310 Объявляет — const int32 NumBodies = BodyIndicesToBoneIndices.Num();
311 Объявляет — const float HashGridCellSize = std::min(1.5f * ContactThreshold, 50.f);
314 Вызывает PropAttachBones.Init(NAME_None, PropsData.Num())
315 Вызывает PropAttachTfms.Init(FTransform::Identity, PropsData.Num())
316 Объявляет — bool PropsDataRequired = false;
317 Цикл — for (int32 PropsIdx = 0; PropsIdx < PropsData.Num(); PropsIdx++)
319   Объявляет — FMeshDescription* PropsMeshDescription = PropsData[PropsIdx].GetMeshDescription(0);
320   Если (!PropsMeshDescription)
322     Вызывает UE_LOGF(LogAnimation, Warning, "RelativePropAnimModifier: Bad propdata at index [%d]. \n\tReason: PropsMeshDescription Error!", PropsIdx)
323     Переходит к следующей итерации — continue;
326   Если (PropsData[PropsIdx].PropStaticMeshAsset && PropsData[PropsIdx].PropAnimSequence && !PropsData[PropsIdx].PropSkeletalMeshAsset)
328     Вызывает UE_LOGF(LogAnimation, Warning, "RelativePropAnimModifier: Bad propdata at index [%d]. \n\tReason: Need SkeletalMesh to support Prop Animation!", PropsIdx)
329     Переходит к следующей итерации — continue;
332   Объявляет — FName CheckPropBone = GetPropAttachInfo(PropAttachTfms[PropsIdx], PropsData[PropsIdx], SkeletalMeshAsset);
333   Если (CheckPropBone == NAME_None)
335     Вызывает UE_LOGF(LogAnimation, Warning, "RelativePropAnimModifier: Bad propdata at index [%d]. \n\tReason: Attach socket/bone '%ls' not found in skeletal mesh '%ls'!", PropsIdx, *PropsData[PropsIdx].SocketName.ToString(), *GetNameSafe(SkeletalMeshAsset))
336     Переходит к следующей итерации — continue;
340   Записывает в PropAttachBones[PropsIdx] значение CheckPropBone
341   Записывает в PropsDataRequired значение true
344 Если (NotifyClass)
346   Вызывает URelativeBodyAnimModifier::OnApply_Implementation(InAnimation)
349 Если (!PropsDataRequired)
351   Завершает вызов без значения
356 Объявляет — const FAnimPoseEvaluationOptions AnimPoseEvalOptions{ EAnimDataEvalType::Raw, true, false, false, nullptr, true, false };
366 Объявляет — const float SequenceLength = InAnimation->GetPlayLength();
367 Объявляет — const float SampleStep = 1.0f / FMath::Max(1.0f, static_cast<float>(SampleRate));
368 Объявляет — const int SampleNum = FMath::TruncToInt(SequenceLength / SampleStep);
370 Объявляет — URelativePropsBakeAnimNotify* BakedAnimNotifyInfo = nullptr;
371 Объявляет — bool bUseDenseNotifyInfo = PropsNotifyClass->IsChildOf(URelativePropsBakeAnimNotify::StaticClass());
372 Объявляет — TArray<FPropsMeshAndTree> PropsTreeData;
373 Вызывает PropsTreeData.SetNum(PropsData.Num())
374 Если (bUseDenseNotifyInfo)
376   Объявляет — FName TrackName("RelProps-<" + SkeletalMeshAsset->GetName() + ">");
377   Вызывает UE_LOGF(LogAnimation, Verbose, "TrackName %d: '%ls'.", GeneratedNotifyTracks.Num() - 1, *TrackName.ToString())
378   Объявляет — const bool bDoesTrackNameAlreadyExist = UAnimationBlueprintLibrary::IsValidAnimNotifyTrackName(InAnimation, TrackName);
379   Если (!bDoesTrackNameAlreadyExist)
381     Вызывает UAnimationBlueprintLibrary::AddAnimationNotifyTrack(InAnimation, TrackName, FLinearColor::MakeRandomColor())
382     Вызывает GeneratedNotifyTracks.Add(TrackName)
385   Записывает в BakedAnimNotifyInfo значение Cast<URelativePropsBakeAnimNotify>(UAnimationBlueprintLibrary::AddAnimationNotifyEvent(InAnimation, TrackName, 0., PropsNotifyClass))
386   Если (!BakedAnimNotifyInfo)
388     Завершает вызов без значения
391   Цикл — for (int32 BodyIndex1 = 0; BodyIndex1 < NumBodies; ++BodyIndex1)
393     Если (BodyIndicesToIgnore[BodyIndex1])
395       Переходит к следующей итерации — continue;
397     Объявляет — FName SourceBodyBoneName = RefSkeleton.GetBoneName(BodyIndicesToBoneIndices[BodyIndex1]);
398     Объявляет — int32 SourceBodyIdx = PhysicsAsset->FindBodyIndex(SourceBodyBoneName);
399     Если (SourceBodyIdx == INDEX_NONE)
401       Переходит к следующей итерации — continue;
403     Объявляет — FKShapeElem* ShapeElem1 = PhysicsAsset->SkeletalBodySetups[SourceBodyIdx]->AggGeom.GetElement(0);
404     Объявляет — FTransform3f BodyTransform1(ShapeElem1->GetTransform());
405     Объявляет — FVector3f ElementScale3D1 = FRelativeBodyPhysicsUtils::CalcReferenceShapeScale3D(ShapeElem1);
406     Вызывает BodyTransform1.SetScale3D(ElementScale3D1)
407     Вызывает BakedAnimNotifyInfo->OffsetTransformsForBones.Emplace(SourceBodyBoneName, BodyTransform1)
410   Цикл — for (size_t PropsIdx = 0; PropsIdx < PropsData.Num(); PropsIdx++)
412     Если (PropAttachBones[PropsIdx] == NAME_None)
414       Переходит к следующей итерации — continue;
416     Вызывает BakedAnimNotifyInfo->OffsetTransformsForBones.Emplace(PropAttachBones[PropsIdx], PropAttachTfms[PropsIdx])
417     Объявляет — FMeshDescription* PropsMeshDescription = PropsData[PropsIdx].GetMeshDescription(0);
418     Вызывает PropsTreeData[PropsIdx].Init(PropsMeshDescription)
420     Цикл — for (int32 BodyIndex1 = 0; BodyIndex1 < NumBodies; ++BodyIndex1)
422       Если (BodyIndicesToIgnore[BodyIndex1])
424         Переходит к следующей итерации — continue;
426       Объявляет — FName BoneName = RefSkeleton.GetBoneName(BodyIndicesToBoneIndices[BodyIndex1]);
427       Вызывает BakedAnimNotifyInfo->PropsPairs.Add(PropAttachBones[PropsIdx])
428       Вызывает BakedAnimNotifyInfo->PropsPairs.Add(BoneName)
429       Вызывает BakedAnimNotifyInfo->bPropsPairsIsParentDominates.Add(IsDomainBodyIndices[BodyIndex1])
431     Если (bPropsFloorInfoBaking)
433       Вызывает BakedAnimNotifyInfo->PropsPairs.Add(PropAttachBones[PropsIdx])
434       Вызывает BakedAnimNotifyInfo->PropsPairs.Add(FName("Floor"))
435       Вызывает BakedAnimNotifyInfo->bPropsPairsIsParentDominates.Add(true)
438   Вызывает BakedAnimNotifyInfo->PropsPairsLocalReference.SetNumZeroed(BakedAnimNotifyInfo->PropsPairs.Num() * SampleNum)
439   Вызывает BakedAnimNotifyInfo->PropsPairsSampleTime.SetNumZeroed(SampleNum)
440   Записывает в BakedAnimNotifyInfo->NumSamples значение SampleNum
443 Объявляет — FScopedSlowTask BakePairVertsTask((float)SampleNum, LOCTEXT("BakeVertsTaskText", "Baking Props Pair Verts..."));
444 Вызывает BakePairVertsTask.MakeDialog()
447 Объявляет — TArray<FVector3f> VLocations;
448 Объявляет — TArray<TArray<FVector3f>> PropsVLocations;
449 Цикл — for (int SampleIndex = 0; SampleIndex < SampleNum; ++SampleIndex)
451   Вызывает BakePairVertsTask.EnterProgressFrame(1.0f)
453   Объявляет — const float SampleTime = FMath::Clamp(static_cast<float>(SampleIndex) * SampleStep, 0.0f, SequenceLength);
454   Объявляет — const float FutureSampleTime = FMath::Clamp((static_cast<float>(SampleIndex) + 1.0f) * SampleStep, 0.0f, SequenceLength);
456   Объявляет — FAnimPose AnimPose;
457   Объявляет — FAnimPose FutureAnimPose;
459   Вызывает UAnimPoseExtensions::GetAnimPoseAtTime(InAnimation, SampleTime, AnimPoseEvalOptions, AnimPose)
460   Вызывает UAnimPoseExtensions::GetAnimPoseAtTime(InAnimation, FutureSampleTime, AnimPoseEvalOptions, FutureAnimPose)
462   Объявляет — TArray<FMatrix44f> CacheToLocals;
463   Вызывает GetRefToAnimPoseMatrices(CacheToLocals, AnimPose)
464   Вызывает GetSkinnedVertices(VLocations, CacheToLocals)
465   Если (BakedAnimNotifyInfo)
467     Вызывает GetPropsVertices(PropsVLocations, AnimPose)
470   Объявляет — size_t Count = 0;
471   Объявляет — TArray<FName> ContactedBodyPairs;
472   Объявляет — TArray<FVector3f> ContactPoints;
473   Вызывает ContactPoints.Empty()
474   Если (!BakedAnimNotifyInfo)
476     Переходит к следующей итерации — continue;
478   Иначе
480     Записывает в BakedAnimNotifyInfo->PropsPairsSampleTime[SampleIndex] значение SampleTime
481     Цикл — for (int32 PropsIdx = 0; PropsIdx < PropsData.Num(); PropsIdx++)
483       Если (PropAttachBones[PropsIdx] == NAME_None)
485         Переходит к следующей итерации — continue;
488       Объявляет — FTransform AttachBoneTransform = UAnimPoseExtensions::GetBonePose(AnimPose, PropAttachBones[PropsIdx], EAnimPoseSpaces::World);
489       Объявляет — FTransform PropsLocalToWorld = PropAttachTfms[PropsIdx] * AttachBoneTransform;
491       Если (PropsData[PropsIdx].PropSkeletalMeshAsset && PropsData[PropsIdx].PropAnimSequence)
493         Объявляет — float PropPlayhead = PropsData[PropsIdx].ComputePropAnimPlayhead(SampleTime);
494         Объявляет — TArray<FMatrix44f> PropsCacheToLocals;
495         Вызывает PropsData[PropsIdx].GetRefToAnimPoseMatrices(PropPlayhead, PropsCacheToLocals)
496         Вызывает PropsData[PropsIdx].GetSkinnedVertices(PropsCacheToLocals, PropsVLocations[PropsIdx])
498         Вызывает PropsTreeData[PropsIdx].UpdateVertexPositions(PropsVLocations[PropsIdx])
499         Цикл — for (int32 i = 0; i < PropsVLocations[PropsIdx].Num(); ++i)
501           Объявляет — FVector LocalPos = PropAttachTfms[PropsIdx].TransformPosition(FVector(PropsVLocations[PropsIdx][i]));
502           Записывает в PropsVLocations[PropsIdx][i] значение FVector3f(AttachBoneTransform.TransformPosition(LocalPos))
506       Цикл — for (int32 BodyIndex = 0; BodyIndex < NumBodies; ++BodyIndex)
508         Если (BodyIndicesToIgnore[BodyIndex])
510           Переходит к следующей итерации — continue;
513         Объявляет — size_t Offset = SampleIndex * BakedAnimNotifyInfo->PropsPairs.Num() + Count * 2;
514         Объявляет — int32 NumVerts = VertexIndicesInfluencedByBodyIndices[BodyIndex].Num();
516         Объявляет — double MinDist = DBL_MAX;
517         Объявляет — FVector3d NearestPoint;
518         Объявляет — int32 NearestQueryVertexIndex = INDEX_NONE;
519         Цикл — for (int32 QueryVertexIndex = 0; QueryVertexIndex < NumVerts; ++QueryVertexIndex)
521           Объявляет — FVector3d VertexPosition(VLocations[VertexIndicesInfluencedByBodyIndices[BodyIndex][QueryVertexIndex]]);
522           Записывает в VertexPosition значение PropsLocalToWorld.InverseTransformPosition(VertexPosition)
523           Объявляет — FVector3d NearestPointTemp = PropsTreeData[PropsIdx].AABBTree.FindNearestPoint(VertexPosition);
524           Объявляет — double DistSqr = FVector3d::DistSquared(VertexPosition, NearestPointTemp);
526           Если (DistSqr < MinDist)
528             Записывает в NearestQueryVertexIndex значение QueryVertexIndex
529             Записывает в NearestPoint значение NearestPointTemp
530             Записывает в MinDist значение DistSqr
534         Если (NearestQueryVertexIndex != INDEX_NONE)
536           Объявляет — FName BoneName1 = PropAttachBones[PropsIdx];
537           Объявляет — FName BoneName2 = RefSkeleton.GetBoneName(BodyIndicesToBoneIndices[BodyIndex]);
538           Объявляет — FVector3f ContactPoint1(PropsLocalToWorld.TransformPosition(NearestPoint));
539           Объявляет — FVector3f ContactPoint2 = VLocations[VertexIndicesInfluencedByBodyIndices[BodyIndex][NearestQueryVertexIndex]];
541           Объявляет — FVector3f Loc1(NearestPoint);
542           Объявляет — FVector3f Loc2 = FRelativeBodyAnimUtils::CalcVertLocationInUnitBody(ContactPoint2, BoneName2, RefSkeleton, CacheToLocals, CachedBodySourceData.SourceRetargetGlobalPose, PhysicsAsset);
543           Объявляет — FTransform3f PropOffsetTfm(BakedAnimNotifyInfo->OffsetTransformsForBones[BoneName1]);
544           Объявляет — FTransform3f SourceBodyRot(FTransform(BakedAnimNotifyInfo->OffsetTransformsForBones[BoneName2].GetRotation()));
548           Записывает в BakedAnimNotifyInfo->PropsPairsLocalReference[Offset + 0] значение PropOffsetTfm.TransformPosition(Loc1)
549           Записывает в BakedAnimNotifyInfo->PropsPairsLocalReference[Offset + 1] значение SourceBodyRot.TransformPosition(Loc2)
552         Операция — Count++
554       Если (bPropsFloorInfoBaking)
556         Объявляет — FName PropBone = PropAttachBones[PropsIdx];
557         Объявляет — FTransform3f PropOffsetTfm(BakedAnimNotifyInfo->OffsetTransformsForBones[PropBone]);
558         Объявляет — int32 Offset = SampleIndex * BakedAnimNotifyInfo->PropsPairs.Num() + Count * 2;
559         Объявляет — int32 LowestVertexIndex = FindLowestIndex(PropsVLocations[PropsIdx]);
560         Объявляет — int32 HighestVertexIndex=FindHighestIndex(PropsVLocations[PropsIdx]);
562         Записывает в BakedAnimNotifyInfo->PropsPairsLocalReference[Offset + 0] значение FVector3f(AttachBoneTransform.InverseTransformPosition(FVector(PropsVLocations[PropsIdx][LowestVertexIndex])))
563         Записывает в BakedAnimNotifyInfo->PropsPairsLocalReference[Offset + 1] значение FVector3f(AttachBoneTransform.InverseTransformPosition(FVector(PropsVLocations[PropsIdx][HighestVertexIndex])))
565         Операция — Count++
```

<a id="sym-214086"></a>

## URelativePropsAnimModifier::GetPropAttachInfo

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Private/RelativePropsAnimModifier.cpp, строка 573 · function

```
FName URelativePropsAnimModifier::GetPropAttachInfo(FTransform & OutAttachTfm,const FPropsInfo & PropInfo,const USkeletalMesh * SkeletalMesh)
```

AST · строки 573–592

```
575 Объявляет — FName AttachBoneName = NAME_None;
576 Записывает в OutAttachTfm значение FTransform::Identity
578 Объявляет — FTransform BaseAttachTfm = FTransform::Identity;
579 Объявляет — const USkeletalMeshSocket* Socket = SkeletalMesh->FindSocket(PropInfo.SocketName);
580 Если (Socket)
582   Записывает в AttachBoneName значение Socket->BoneName
583   Записывает в OutAttachTfm значение PropInfo.AttachTransform * FTransform(Socket->RelativeRotation, Socket->RelativeLocation, Socket->RelativeScale)
585 Иначе
585   Если (SkeletalMesh->GetRefSkeleton().FindBoneIndex(PropInfo.SocketName) != INDEX_NONE)
587     Записывает в AttachBoneName значение PropInfo.SocketName
588     Записывает в OutAttachTfm значение PropInfo.AttachTransform
591 Возвращает AttachBoneName
```

<a id="sym-214087"></a>

## URelativePropsAnimModifier::GetPropsVertices

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Private/RelativePropsAnimModifier.cpp, строка 594 · function

```
void URelativePropsAnimModifier::GetPropsVertices(TArray<TArray<FVector3f>> & PropsVLocations,const FAnimPose & AnimPose)
```

AST · строки 594–619

```
596 Вызывает PropsVLocations.Init({}, PropsData.Num())
597 Цикл — for (int32 PropsIdx = 0; PropsIdx < PropsData.Num(); PropsIdx++)
599   Если (PropAttachBones[PropsIdx] == NAME_None)
601     Переходит к следующей итерации — continue;
604   Объявляет — const FTransform AttachBoneTransform = UAnimPoseExtensions::GetBonePose(AnimPose, PropAttachBones[PropsIdx], EAnimPoseSpaces::World);
608   Объявляет — const FMeshDescription* MeshDescriptionPtr = PropsData[PropsIdx].GetMeshDescription(0);
609   Объявляет — const int32 NumVerts = MeshDescriptionPtr->Vertices().Num();
611   Цикл — for (int32 i = 0; i < NumVerts; ++i)
614     Объявляет — FVector LocalPos = PropAttachTfms[PropsIdx].TransformPosition(FVector(MeshDescriptionPtr->GetVertexPosition(i)));
615     Вызывает PropsVLocations[PropsIdx].Add(FVector3f(AttachBoneTransform.TransformPosition(LocalPos)))
```

<a id="sym-214088"></a>

## URelativeBodyAnimModifier::OnApply_Implementation

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Public/RelativeBodyAnimModifier.h, строка 51 · prototype

```
void URelativeBodyAnimModifier::OnApply_Implementation(UAnimSequence * InAnimation)
```

[Разбор связанной реализации](symbols-0215.md#sym-214050)

Комментарий исходника

```
Begin UAnimationModifier interface
```

<a id="sym-214089"></a>

## URelativeBodyAnimModifier::OnRevert_Implementation

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Public/RelativeBodyAnimModifier.h, строка 52 · prototype

```
void URelativeBodyAnimModifier::OnRevert_Implementation(UAnimSequence * InAnimation)
```

[Разбор связанной реализации](symbols-0215.md#sym-214052)

<a id="sym-214090"></a>

## URelativeBodyAnimModifier::GetPhysicsAsset

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Public/RelativeBodyAnimModifier.h, строка 92 · prototype

```
UPhysicsAsset * URelativeBodyAnimModifier::GetPhysicsAsset() const
```

[Разбор связанной реализации](symbols-0215.md#sym-214053)

<a id="sym-214091"></a>

## URelativeBodyAnimModifier::CacheBodyDataForSourceMesh

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Public/RelativeBodyAnimModifier.h, строка 94 · prototype

```
void URelativeBodyAnimModifier::CacheBodyDataForSourceMesh(FRelativeBodySourceData & OutSourceData)
```

[Разбор связанной реализации](symbols-0215.md#sym-214054)

<a id="sym-214092"></a>

## URelativeBodyAnimModifier::GetRefToAnimPoseMatrices

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Public/RelativeBodyAnimModifier.h, строка 95 · prototype

```
void URelativeBodyAnimModifier::GetRefToAnimPoseMatrices(TArray<FMatrix44f> & OutRefToPose,const FAnimPose & AnimPose) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214055)

<a id="sym-214093"></a>

## URelativeBodyAnimModifier::GetSkinnedVertices

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Public/RelativeBodyAnimModifier.h, строка 96 · prototype

```
void URelativeBodyAnimModifier::GetSkinnedVertices(TArray<FVector3f> & VLocations,const TArray<FMatrix44f> & CacheToLocals)
```

[Разбор связанной реализации](symbols-0215.md#sym-214056)

<a id="sym-214094"></a>

## FRelativeBodyAnimUtilsModule::StartupModule

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Public/RelativeBodyAnimUtilsModule.h, строка 12 · prototype

```
void FRelativeBodyAnimUtilsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0215.md#sym-214057)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-214095"></a>

## FRelativeBodyAnimUtilsModule::ShutdownModule

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Public/RelativeBodyAnimUtilsModule.h, строка 13 · prototype

```
void FRelativeBodyAnimUtilsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0215.md#sym-214058)

<a id="sym-214096"></a>

## URelativeBodyAnimBlueprintFunctions::SetPropAttachBone

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Public/RelativeBodyBlueprintFunctions.h, строка 72 · prototype

```
void URelativeBodyAnimBlueprintFunctions::SetPropAttachBone(FPropsInfo & Info,FName AttachBoneName)
```

[Разбор связанной реализации](symbols-0215.md#sym-214061)

<a id="sym-214097"></a>

## URelativeBodyAnimBlueprintFunctions::GetPropAttachBone

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Public/RelativeBodyBlueprintFunctions.h, строка 75 · prototype

```
FName URelativeBodyAnimBlueprintFunctions::GetPropAttachBone(const FPropsInfo & Info)
```

[Разбор связанной реализации](symbols-0215.md#sym-214062)

<a id="sym-214098"></a>

## URelativeBodyAnimBlueprintFunctions::GetSegmentStartTime

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Public/RelativeBodyBlueprintFunctions.h, строка 78 · prototype

```
float URelativeBodyAnimBlueprintFunctions::GetSegmentStartTime(const FAnimNotifyEvent & AnimNotifyEvent)
```

[Разбор связанной реализации](symbols-0215.md#sym-214063)

<a id="sym-214099"></a>

## URelativeBodyAnimBlueprintFunctions::SetRelativeAnimModifiers

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Public/RelativeBodyBlueprintFunctions.h, строка 81 · prototype

```
void URelativeBodyAnimBlueprintFunctions::SetRelativeAnimModifiers(TArray<UAnimSequenceBase * > & AnimationList,const FPropBodyAnimModifierOptions & Options)
```

[Разбор связанной реализации](symbols-0215.md#sym-214064)

<a id="sym-214100"></a>

## URelativeBodyAnimBlueprintFunctions::BulkUpdateRelativeBodyModifiers

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Public/RelativeBodyBlueprintFunctions.h, строка 84 · prototype

```
void URelativeBodyAnimBlueprintFunctions::BulkUpdateRelativeBodyModifiers(TArray<UAnimSequenceBase * > & AnimationList,const FRelativeBodyAnimModifierOptions & Options)
```

[Разбор связанной реализации](symbols-0215.md#sym-214065)

<a id="sym-214101"></a>

## URelativeBodyAnimBlueprintFunctions::BulkUpdatePropBodyModifiers

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Public/RelativeBodyBlueprintFunctions.h, строка 87 · prototype

```
void URelativeBodyAnimBlueprintFunctions::BulkUpdatePropBodyModifiers(TArray<UAnimSequenceBase * > & AnimationList,const FPropBodyAnimModifierOptions & Options)
```

[Разбор связанной реализации](symbols-0215.md#sym-214066)

<a id="sym-214102"></a>

## FRelativeBodyPhysicsUtils::CalcReferenceShapeScale3D

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Public/RelativeBodyUtils.h, строка 16 · prototype

```
FVector3f FRelativeBodyPhysicsUtils::CalcReferenceShapeScale3D(FKShapeElem * ShapeElem)
```

[Разбор связанной реализации](symbols-0215.md#sym-214067)

<a id="sym-214103"></a>

## FRelativeBodyPhysicsUtils::GetBodyTransform

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Public/RelativeBodyUtils.h, строка 17 · prototype

```
FTransform FRelativeBodyPhysicsUtils::GetBodyTransform(const UPhysicsAsset * PhysAsset,FName BoneName)
```

Реализация для этой записи пока не установлена.

<a id="sym-214104"></a>

## FRelativeBodyPhysicsUtils::FindBodyShape

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Public/RelativeBodyUtils.h, строка 18 · prototype

```
FKShapeElem * FRelativeBodyPhysicsUtils::FindBodyShape(const UPhysicsAsset * PhysAsset,FName BoneName)
```

Реализация для этой записи пока не установлена.

<a id="sym-214105"></a>

## FRelativeBodyAnimUtils::FindParentBodyBoneName

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Public/RelativeBodyUtils.h, строка 23 · prototype

```
FName FRelativeBodyAnimUtils::FindParentBodyBoneName(const FName BoneName,const FReferenceSkeleton & RefSkeleton,const UPhysicsAsset * PhysicsAsset)
```

[Разбор связанной реализации](symbols-0215.md#sym-214068)

<a id="sym-214106"></a>

## FRelativeBodyAnimUtils::GetRefGlobalPos

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Public/RelativeBodyUtils.h, строка 24 · prototype

```
void FRelativeBodyAnimUtils::GetRefGlobalPos(TArray<FTransform> & GlobalRefPose,const FReferenceSkeleton & RefSkeleton)
```

[Разбор связанной реализации](symbols-0215.md#sym-214069)

<a id="sym-214107"></a>

## FRelativeBodyAnimUtils::GetRefPoseToLocalMatrices

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Public/RelativeBodyUtils.h, строка 26 · prototype

```
void FRelativeBodyAnimUtils::GetRefPoseToLocalMatrices(TArray<FMatrix44f> & OutRefToLocals,TObjectPtr<USkeletalMesh> SkeletalMeshAsset,int32 LODIndex,const TArray<FTransform> & RetargetGlobalPose)
```

[Разбор связанной реализации](symbols-0215.md#sym-214070)

<a id="sym-214108"></a>

## FRelativeBodyAnimUtils::CalcVertLocationInUnitBody

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Public/RelativeBodyUtils.h, строка 27 · prototype

```
FVector3f FRelativeBodyAnimUtils::CalcVertLocationInUnitBody(const FVector3f & RefPoint,const FName BodyBoneName,const FReferenceSkeleton & SourceRefSkeleton,const TArray<FMatrix44f> & CacheToLocals,const TArray<FTransform> & SourceGlobalPose,UPhysicsAsset * SourcePhysicsAsset)
```

[Разбор связанной реализации](symbols-0215.md#sym-214071)

<a id="sym-214109"></a>

## URelativeIKBulkExportHelper::BulkRetargetSequences

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Public/RelativeIKBulkExportHelper.h, строка 21 · prototype

```
void URelativeIKBulkExportHelper::BulkRetargetSequences(UIKRetargeter * RetargetAsset,const TArray<UAnimSequence * > & RetargetSequenceList,const FString & OutPath,USkeletalMesh * SourceMesh=nullptr,USkeletalMesh * TargetMesh=nullptr)
```

[Разбор связанной реализации](symbols-0215.md#sym-214072)

<a id="sym-214110"></a>

## FPropsInfo::GetPositionVertexBuffer

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Public/RelativePropsAnimModifier.h, строка 53 · prototype

```
const FPositionVertexBuffer & FPropsInfo::GetPositionVertexBuffer()
```

[Разбор связанной реализации](symbols-0215.md#sym-214080)

<a id="sym-214111"></a>

## FPropsInfo::GetMeshDescription

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Public/RelativePropsAnimModifier.h, строка 54 · prototype

```
FMeshDescription * FPropsInfo::GetMeshDescription(int32 LodIndex)
```

[Разбор связанной реализации](symbols-0215.md#sym-214081)

<a id="sym-214112"></a>

## FPropsInfo::ComputePropAnimPlayhead

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Public/RelativePropsAnimModifier.h, строка 56 · prototype

```
float FPropsInfo::ComputePropAnimPlayhead(float CharacterPlayhead) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214082)

<a id="sym-214113"></a>

## FPropsInfo::GetSkinnedVertices

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Public/RelativePropsAnimModifier.h, строка 57 · prototype

```
void FPropsInfo::GetSkinnedVertices(const TArray<FMatrix44f> & RefToPoseMatrices,TArray<FVector3f> & VLocation)
```

[Разбор связанной реализации](symbols-0215.md#sym-214083)

<a id="sym-214114"></a>

## FPropsInfo::GetRefToAnimPoseMatrices

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Public/RelativePropsAnimModifier.h, строка 58 · prototype

```
void FPropsInfo::GetRefToAnimPoseMatrices(float AnimPlayhead,TArray<FMatrix44f> & OutRefToPose) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214084)

<a id="sym-214115"></a>

## URelativePropsAnimModifier::OnApply_Implementation

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Public/RelativePropsAnimModifier.h, строка 71 · prototype

```
void URelativePropsAnimModifier::OnApply_Implementation(UAnimSequence * InAnimation)
```

[Разбор связанной реализации](symbols-0215.md#sym-214085)

Комментарий исходника

```
Begin UAnimationModifier interface
```

<a id="sym-214116"></a>

## URelativePropsAnimModifier::GetPropsVertices

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Public/RelativePropsAnimModifier.h, строка 86 · prototype

```
void URelativePropsAnimModifier::GetPropsVertices(TArray<TArray<FVector3f>> & PropsVLocations,const FAnimPose & AnimPose)
```

[Разбор связанной реализации](symbols-0215.md#sym-214087)

<a id="sym-214117"></a>

## URelativePropsAnimModifier::GetPropAttachInfo

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/Public/RelativePropsAnimModifier.h, строка 88 · prototype

```
FName URelativePropsAnimModifier::GetPropAttachInfo(FTransform & OutAttachTfm,const FPropsInfo & PropInfo,const USkeletalMesh * SkeletalMesh)
```

[Разбор связанной реализации](symbols-0215.md#sym-214086)

<a id="sym-214118"></a>

## RationalSmoothStepdown

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 33 · function

```
double RationalSmoothStepdown(double Distance,double DistThreshold,double DistHalfPointLambda)
```

AST · строки 33–53

```
35 Объявляет — constexpr double kEps = UE_DOUBLE_SMALL_NUMBER;
37 Объявляет — double x = FMath::Clamp(Distance / DistThreshold, 0., 1.);
38 Объявляет — double a = FMath::Clamp(DistHalfPointLambda, kEps, 1.-kEps);
39 Объявляет — const double ax = (1.0-a)*x;
40 Объявляет — const double iax = a*(1.0-x);
42 Объявляет — double r1 = ax;
43 Объявляет — double r2 = iax;
44 Если (P > 1)
46   Цикл — for (int i = 0; i < P - 1; ++i)
48     Обновляет r1 операцией *= с ax
49     Обновляет r2 операцией *= с iax
52 Возвращает (r2) / (r1 + r2)
```

<a id="sym-214119"></a>

## RationalSmoothStepdown

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 55 · prototype

```
double RationalSmoothStepdown(double,double,double)
```

[Разбор связанной реализации](symbols-0215.md#sym-214118)

<a id="sym-214120"></a>

## RationalSmoothStepdown

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 56 · prototype

```
double RationalSmoothStepdown(double,double,double)
```

[Разбор связанной реализации](symbols-0215.md#sym-214118)

<a id="sym-214121"></a>

## RationalSmoothStepdown

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 57 · prototype

```
double RationalSmoothStepdown(double,double,double)
```

[Разбор связанной реализации](symbols-0215.md#sym-214118)

<a id="sym-214122"></a>

## RationalSmoothStepdown

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 58 · prototype

```
double RationalSmoothStepdown(double,double,double)
```

[Разбор связанной реализации](symbols-0215.md#sym-214118)

<a id="sym-214123"></a>

## RationalSmoothStepdown

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 59 · prototype

```
double RationalSmoothStepdown(double,double,double)
```

[Разбор связанной реализации](symbols-0215.md#sym-214118)

<a id="sym-214124"></a>

## FIKRetargetRelativeIKOpSettings::GetControllerType

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 61 · function

```
const UClass * FIKRetargetRelativeIKOpSettings::GetControllerType() const
```

Возвращает результат UIKRetargetRelativeIKController::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает UIKRetargetRelativeIKController::StaticClass()
```

<a id="sym-214125"></a>

## FIKRetargetRelativeIKOpSettings::CopySettingsAtRuntime

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 66 · function

```
void FIKRetargetRelativeIKOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

AST · строки 66–74

```
68 Объявляет — static TArray<FName> PropertiesToIgnore = {};
69 Вызывает FIKRetargetOpBase::CopyStructProperties( FIKRetargetRelativeIKOpSettings::StaticStruct(), InSettingsToCopyFrom, this, PropertiesToIgnore)
```

<a id="sym-214126"></a>

## FIKRetargetRelativeIKOp::Initialize

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 76 · function

```
bool FIKRetargetRelativeIKOp::Initialize(const FIKRetargetProcessor & InProcessor,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & InLog)
```

AST · строки 76–129

```
83 Записывает в bIsInitialized значение false
86 Если (!ensure(InParentOp))
88   Возвращает false
92 Объявляет — const FIKRetargetRunIKRigOp* ParentRigOp = reinterpret_cast<const FIKRetargetRunIKRigOp*>(InParentOp);
93 Если (!ParentRigOp || ParentRigOp->Settings.IKRigAsset == nullptr)
95   Вызывает InLog.LogWarning( FText::Format( LOCTEXT("MissingIKRig", "{0}, is missing an IK rig. No goals can be updated. "), FText::FromName(GetName())))
97   Возвращает false
100 Записывает в TargetRelativeIKPhysicsAsset значение Settings.TargetPhysicsAssetOverride
101 Записывает в TargetIntersectOpPhysicsAsset значение Settings.TargetIntersectOpPhysicsAssetOverride
102 Если (!TargetRelativeIKPhysicsAsset)
104   Вызывает InLog.LogWarning( FText::Format( LOCTEXT("MissingTargetPhysicsAssets", "{0}: Target RelativeIK Physics Assets must be specified. "), FText::FromName(GetName())))
106   Возвращает false
108 Если (Settings.bEnableIntersectPushOut && !TargetIntersectOpPhysicsAsset)
110   Записывает в TargetIntersectOpPhysicsAsset значение TargetRelativeIKPhysicsAsset
111   Вызывает InLog.LogWarning( FText::Format( LOCTEXT("MissingTargetIntersectOpPhysicsAssets", "{0}: Missing TargetIntersectOpPhysicsAsset Override, use TargetRelativeIKPhysicsAsset Override instead!"), FText::FromName(GetName())))
115 Вызывает UpdateCacheBoneChains(InProcessor, ParentRigOp)
116 Вызывает UpdateCacheSkelInfo(InSourceSkeleton, InTargetSkeleton)
119 Вызывает InitializePinData(InProcessor)
121 Вызывает InitializeIntersectionData(InProcessor)
124 Записывает в MontageInstance значение nullptr
125 Записывает в CacheSourceAnimSequence значение nullptr
127 Записывает в bIsInitialized значение true
128 Возвращает bIsInitialized
```

<a id="sym-214127"></a>

## FIKRetargetRelativeIKOp::Run

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 131 · function

```
void FIKRetargetRelativeIKOp::Run(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

AST · строки 131–267

```
137 Ветка препроцессора — #if WITH_EDITOR
138   Вызывает ResetDebugInfo()
141 Если (InProcessor.IsIKForcedOff())
143   Завершает вызов без значения
146 Если (!bIsInitialized || !CacheSourceAnimSequence || AnimSeqPlayHead < 0.0f)
148   Завершает вызов без значения
152 Объявляет — FDebugRelativeIKDrawInfo LocalDebugInfo;
153 Объявляет — TArray<FDebugRelativeTargetPairSpace> LocalTargetPairSpaces;
155 Объявляет — int32 NumMeshPairs = (CachedNotifyInfo) ? CachedNotifyInfo->bBodyPairsIsParentDominates.Num() : 0;
156 Объявляет — int32 NumPropPairs = (CachedPropNotifyInfo) ? CachedPropNotifyInfo->bPropsPairsIsParentDominates.Num() : 0;
157 Объявляет — int32 TotalPairs = NumMeshPairs + NumPropPairs;
159 Объявляет — int32 NumMeshBodies = (CachedNotifyInfo) ? CachedNotifyInfo->BodyPairs.Num() : 0;
160 Объявляет — int32 NumPropBones = (CachedPropNotifyInfo) ? CachedPropNotifyInfo->PropsPairs.Num() : 0;
161 Объявляет — int32 TotalBodies = NumMeshBodies + NumPropBones;
163 Если ( TotalBodies == 0 )
165   Завершает вызов без значения
168 Ветка препроцессора — #if WITH_EDITOR
169   Вызывает LocalDebugInfo.SourcePairVerts.Reserve(TotalPairs)
170   Вызывает LocalDebugInfo.TargetPairVerts.Reserve(TotalPairs)
172   Вызывает LocalTargetPairSpaces.SetNumZeroed(TotalBodies)
175 Объявляет — FIKRigGoalContainer& GoalContainer = InProcessor.GetIKRigGoalContainer();
176 Объявляет — TArray<FIKRigGoal>& IKGoals = GoalContainer.GetGoalArray();
179 Вызывает CachePinBoneTransforms(InProcessor, InSourceGlobalPose, OutTargetGlobalPose)
182 Объявляет — TArray<FName> AmplifyBones;
183 Если (Settings.bApplyImportanceWeighting)
185   Вызывает AmplifyBones.Reset(IKGoals.Num() + Settings.PinPropBones.Num())
186   Перебор — for (const FIKRigGoal& Goal : IKGoals)
188     Вызывает AmplifyBones.Add(Goal.BoneName)
193 Вызывает CacheChainLengthMap.Reset()
195 Вызывает CacheChainStartMap.Reset()
197 Объявляет — const double SourceScale = InProcessor.GetSourceScaleFactor();
198 Если (CachedNotifyInfo)
200   Объявляет — int32 NumMeshSamples = CachedNotifyInfo->NumSamples;
201   Объявляет — TConstArrayView<FVector3f> FramePointView = ApplyTemporalSmoothing(AnimSeqPlayHead, MeshSampleRate, NumMeshSamples, NumMeshBodies, CachedNotifyInfo->BodyPairsLocalReference);
202   Вызывает ComputeFramePairSpaces(SourceScale, InSourceGlobalPose, OutTargetGlobalPose, CacheMeshPairOffset, FramePointView, LocalDebugInfo, LocalTargetPairSpaces)
205 Если (CachedPropNotifyInfo)
207   Объявляет — int32 NumPropSamples = CachedPropNotifyInfo->NumSamples;
208   Объявляет — TConstArrayView<FVector3f> FramePropView = ApplyTemporalSmoothing(AnimSeqPlayHead, PropSampleRate, NumPropSamples, NumPropBones, CachedPropNotifyInfo->PropsPairsLocalReference);
209   Вызывает ComputeFramePropSpaces(SourceScale, AmplifyBones, InSourceGlobalPose, OutTargetGlobalPose, CachePropPairOffset, FramePropView, LocalDebugInfo, LocalTargetPairSpaces)
212 Если (Settings.bApplyImportanceWeighting)
214   Вызывает AmplifyImportanceWeights()
217 Вызывает LocalDebugInfo.TargetGoals.Reserve(CacheSourceBodyEffectVertIdx.Num())
220 Если (Settings.bMultiBoneSolve)
222   Если (Settings.bSolveWithPropScale)
224     Вызывает ApplyMatrixBodyPairTargetsWithPropScale(IKGoals, OutTargetGlobalPose, LocalDebugInfo, LocalTargetPairSpaces)
226   Иначе
228     Вызывает ApplyMatrixBodyPairTargets(IKGoals, OutTargetGlobalPose, LocalDebugInfo, LocalTargetPairSpaces)
231 Иначе
233   Вызывает ApplyAverageBodyPairTargets(IKGoals, OutTargetGlobalPose, LocalDebugInfo, LocalTargetPairSpaces)
236 Если (Settings.bEnableIntersectPushOut)
238   Вызывает ApplyIntersectPushOut(IKGoals, OutTargetGlobalPose, LocalDebugInfo)
240 Ветка препроцессора — #if WITH_EDITOR
241   Вызывает LocalDebugInfo.TargetDomainBones.Reset(CacheSourceEffectBones.Num())
242   Цикл — for (int PairIdx=0; PairIdx<NumMeshPairs; PairIdx++)
244     Если (CachedNotifyInfo->bBodyPairsIsParentDominates[PairIdx])
246       Объявляет — FName DomainBody = ApplyBodyMap(CachedNotifyInfo->BodyPairs[2*PairIdx]);
247       Если (!LocalDebugInfo.TargetDomainBones.Contains(DomainBody))
249         Вызывает LocalDebugInfo.TargetDomainBones.Add(DomainBody)
253   Цикл — for (int PairIdx=0; PairIdx<NumPropPairs; PairIdx++)
255     Если (CachedPropNotifyInfo->bPropsPairsIsParentDominates[PairIdx])
257       Объявляет — FName DomainBody = ApplyBodyMap(CachedPropNotifyInfo->PropsPairs[2*PairIdx+1]);
258       Если (!LocalDebugInfo.TargetDomainBones.Contains(DomainBody))
260         Вызывает LocalDebugInfo.TargetDomainBones.Add(DomainBody)
265   Вызывает UpdateDebugInfo(SourceScale, InSourceGlobalPose, OutTargetGlobalPose, LocalDebugInfo)
```

<a id="sym-214128"></a>

## FIKRetargetRelativeIKOp::RunAfterParent

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 269 · function

```
void FIKRetargetRelativeIKOp::RunAfterParent(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

AST · строки 269–301

```
275 Если (!Settings.bApplyPostSolvePinning)
277   Завершает вызов без значения
280 Перебор — for (const FRelativeIKPinBoneData& PinData : CachePinBoneData)
282   Объявляет — FName SourcePinBone = PinData.SourceBone;
283   Объявляет — FName TargetPinBone = PinData.TargetBone;
284   Если (!CacheSourceSkelIndices.Contains(SourcePinBone) || !CacheTargetSkelIndices.Contains(TargetPinBone))
286     Переходит к следующей итерации — continue;
289   Объявляет — int32 TargetBoneIdx = CacheTargetSkelIndices[TargetPinBone];
290   Объявляет — int32 CachePropIdx = CachePinSourcePropBones.Find(SourcePinBone);
291   Если (CachePinTargetPropTransforms.IsValidIndex(CachePropIdx))
293     Записывает в OutTargetGlobalPose[TargetBoneIdx] значение CachePinTargetPropTransforms[CachePropIdx]
295   Иначе
297     Записывает в OutTargetGlobalPose[TargetBoneIdx] значение ComputePinBoneTransform(PinData, InProcessor, InSourceGlobalPose, OutTargetGlobalPose)
298     Вызывает OutTargetGlobalPose[TargetBoneIdx].SetScale3D(FVector(PinData.PropScalar))
```

<a id="sym-214129"></a>

## FIKRetargetRelativeIKOp::ComputeFramePairSpaces

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 303 · function

```
void FIKRetargetRelativeIKOp::ComputeFramePairSpaces(double SourceScale,const TArray<FTransform> & SourcePose,const TArray<FTransform> & TargetPose,int32 PairOffset,TConstArrayView<FVector3f> FramePointView,FDebugRelativeIKDrawInfo & DebugInfo,TArray<FDebugRelativeTargetPairSpace> & DebugPairSpaces)
```

AST · строки 303–458

```
312 Объявляет — int32 PairCount = CachedNotifyInfo->bBodyPairsIsParentDominates.Num();
313 Объявляет — const double InvSourceScale = (Settings.bIgnoreSourceScale) ? 1.0 / SourceScale : 1.0;
315 Объявляет — const double RetargetContactAlpha = FMath::Clamp(Settings.RetargetContactAlpha, 0.0, 1.0);
316 Объявляет — const double RetargetSpringAlpha = FMath::Clamp(Settings.RetargetSpringAlpha, 0.0, 1.0);
318 Цикл — for (int PairIdx = 0; PairIdx < PairCount; ++PairIdx)
321   Объявляет — const int32 OutPairIdx = PairIdx + PairOffset;
322   Вызывает FrameBoneConstraints[2*OutPairIdx].Reset()
323   Вызывает FrameBoneConstraints[2*OutPairIdx+1].Reset()
325   Объявляет — FName SourcePrimaryBone = CachedNotifyInfo->BodyPairs[2*PairIdx];
326   Объявляет — FName SourceOtherBone = CachedNotifyInfo->BodyPairs[2*PairIdx + 1];
328   Объявляет — FName TargetPrimaryBone = ApplyBodyMap(SourcePrimaryBone);
329   Объявляет — FName TargetOtherBone = ApplyBodyMap(SourceOtherBone);
331   Если (TargetPrimaryBone == NAME_None || TargetOtherBone == NAME_None)
333     Переходит к следующей итерации — continue;
336   Если (!CacheSourceSkelIndices.Contains(SourcePrimaryBone) || !CacheSourceSkelIndices.Contains(SourceOtherBone))
338     Переходит к следующей итерации — continue;
341   Если (!CacheTargetSkelIndices.Contains(TargetPrimaryBone) || !CacheTargetSkelIndices.Contains(TargetOtherBone))
343     Переходит к следующей итерации — continue;
346   Если (!HasBoneDelta(TargetPrimaryBone) || !HasBoneDelta(TargetOtherBone))
348     Переходит к следующей итерации — continue;
351   Объявляет — bool bPrimaryMovable = CachedNotifyInfo->bBodyPairsIsParentDominates[PairIdx];
353   Объявляет — int32 SourcePrimaryPoseIdx = CacheSourceSkelIndices[SourcePrimaryBone];
354   Объявляет — int32 SourceOtherPoseIdx = CacheSourceSkelIndices[SourceOtherBone];
359   Объявляет — FVector SourceBoneBakePrimaryV(FramePointView[2*PairIdx]);
360   Объявляет — FVector SourceBoneBakeOtherV(FramePointView[2*PairIdx+1]);
362   Объявляет — FBodyTransform SourcePrimaryTfm;
363   Объявляет — FBodyTransform SourceOtherTfm;
364   Вызывает ComputeSourceBodyTransform(SourcePrimaryTfm, SourcePrimaryBone, SourcePose[SourcePrimaryPoseIdx], SourceScale)
365   Вызывает ComputeSourceBodyTransform(SourceOtherTfm, SourceOtherBone, SourcePose[SourceOtherPoseIdx], SourceScale)
367   Объявляет — FVector SourcePrimaryCompV = ApplyBodyTransform(SourcePrimaryTfm, SourceBoneBakePrimaryV);
368   Объявляет — FVector SourceOtherCompV = ApplyBodyTransform(SourceOtherTfm, SourceBoneBakeOtherV);
373   Объявляет — FVector RescaleSourcePrimaryV = InvSourceScale * SourcePrimaryCompV;
374   Объявляет — FVector RescaleSourceOtherV = InvSourceScale * SourceOtherCompV;
376   Объявляет — double SourceVDist = FVector::Distance(RescaleSourcePrimaryV, RescaleSourceOtherV);
377   Объявляет — double LinearWeight = FMath::Clamp(1.0 - (SourceVDist / Settings.DistanceThreshold), 0.0, 1.0);
378   Объявляет — double Weight = GetDistanceWeight(Settings.DistanceWeightMode, SourceVDist, Settings.DistanceThreshold, Settings.DistHalfPointLambda);
381   Объявляет — FVector SourcePrimaryV_O = InverseBodyTransform(SourceOtherTfm, SourcePrimaryCompV);
382   Объявляет — FVector SourceOtherV_P = InverseBodyTransform(SourcePrimaryTfm, SourceOtherCompV);
386   Объявляет — int32 TargetPrimaryPoseIdx = CacheTargetSkelIndices[TargetPrimaryBone];
387   Объявляет — int32 TargetOtherPoseIdx = CacheTargetSkelIndices[TargetOtherBone];
389   Объявляет — FBodyTransform TargetPrimaryTfm;
390   Объявляет — FBodyTransform TargetOtherTfm;
391   Вызывает ComputeTargetBodyTransform(TargetPrimaryTfm, TargetPrimaryBone, TargetPose[TargetPrimaryPoseIdx])
392   Вызывает ComputeTargetBodyTransform(TargetOtherTfm, TargetOtherBone, TargetPose[TargetOtherPoseIdx])
395   Объявляет — FVector TargetPrimaryCompV_P = ApplyBodyTransform(TargetPrimaryTfm, SourceBoneBakePrimaryV);
396   Объявляет — FVector TargetPrimaryCompV_O = ApplyBodyTransform(TargetOtherTfm, SourcePrimaryV_O);
399   Объявляет — FVector TargetOtherCompV_O = ApplyBodyTransform(TargetOtherTfm, SourceBoneBakeOtherV);
400   Объявляет — FVector TargetOtherCompV_P = ApplyBodyTransform(TargetPrimaryTfm, SourceOtherV_P);
403   Объявляет — FVector TargetSpring_P = FMath::Lerp(TargetPrimaryCompV_P,TargetOtherCompV_P, RetargetSpringAlpha);
404   Объявляет — FVector TargetSpring_O = FMath::Lerp(TargetPrimaryCompV_O, TargetOtherCompV_O, RetargetSpringAlpha);
407   Объявляет — FVector TargetOffsetVec = TargetSpring_P - TargetSpring_O;
409   Объявляет — FVector TargetPrimaryBoneLoc = TargetPose[TargetPrimaryPoseIdx].GetLocation();
410   Объявляет — FVector TargetOtherBoneLoc = TargetPose[TargetOtherPoseIdx].GetLocation();
412   Объявляет — FDoubleInterval FeasibleRange_O(0.0, 1.0);
413   Объявляет — FDoubleInterval FeasibleRange_P(0.0, 1.0);
414   Вызывает UpdateCacheChainInfo(TargetPose, TargetOtherBone)
415   Вызывает UpdateCacheChainInfo(TargetPose, TargetPrimaryBone)
416   Вызывает ComputeFeasibilityRange(FeasibleRange_O, TargetOtherBone, TargetOtherBoneLoc, TargetOffsetVec)
417   Если (bPrimaryMovable)
419     Вызывает ComputeFeasibilityRange(FeasibleRange_P, TargetPrimaryBone, TargetPrimaryBoneLoc, -TargetOffsetVec)
422   Объявляет — double ContactBlendWeight = (Settings.bBidirectionalDistanceContactBlend) ? LinearWeight : 0.5;
423   Объявляет — double FeasibilityWeight_O = FMath::Lerp(FeasibleRange_O.Min, FeasibleRange_O.Max, ContactBlendWeight);
424   Объявляет — double FeasibilityWeight_P = FMath::Lerp(FeasibleRange_P.Min, FeasibleRange_P.Max, ContactBlendWeight);
425   Объявляет — FVector WeightedTargetOffset_O = TargetOffsetVec * (Settings.bMultiBoneSolve? 0.5*(FeasibilityWeight_O+FeasibilityWeight_P): FeasibilityWeight_O);
426   Объявляет — FVector WeightedTargetOffset_P = -TargetOffsetVec * (Settings.bMultiBoneSolve? 0.5*(FeasibilityWeight_O+FeasibilityWeight_P): FeasibilityWeight_P);
428   Записывает в FrameBoneConstraints[2*OutPairIdx].ContactOffset значение TargetSpring_P-TargetPrimaryBoneLoc
429   Записывает в FrameBoneConstraints[2*OutPairIdx+1].ContactOffset значение TargetSpring_O-TargetOtherBoneLoc
430   Записывает в FrameBoneConstraints[2*OutPairIdx].Offset значение WeightedTargetOffset_P
431   Записывает в FrameBoneConstraints[2*OutPairIdx+1].Offset значение WeightedTargetOffset_O
432   Записывает в FrameBoneConstraints[2*OutPairIdx].FeasibilityWeight значение FeasibilityWeight_P
433   Записывает в FrameBoneConstraints[2*OutPairIdx+1].FeasibilityWeight значение FeasibilityWeight_O
434   Записывает в FrameBoneConstraints[2*OutPairIdx].Weight значение Weight
435   Записывает в FrameBoneConstraints[2*OutPairIdx+1].Weight значение Weight
436   Записывает в FrameBoneConstraints[2*OutPairIdx].SourceDist значение SourceVDist
437   Записывает в FrameBoneConstraints[2*OutPairIdx+1].SourceDist значение SourceVDist
439   Ветка препроцессора — #if WITH_EDITOR
441     Если (Settings.bDebugDraw)
443       Вызывает DebugInfo.SourcePairVerts.Add({SourcePrimaryCompV, SourceOtherCompV, false, FVector::ZeroVector, FVector::ZeroVector, Weight})
444       Если (Settings.DebugFullRetargetPairBones.Contains(TargetPrimaryBone))
446         Вызывает DebugInfo.TargetPairVerts.Add({TargetPrimaryCompV_P, TargetOtherCompV_O, true,TargetOtherCompV_P, TargetPrimaryCompV_O, Weight})
448       Иначе
450         Вызывает DebugInfo.TargetPairVerts.Add({TargetPrimaryCompV_P, TargetOtherCompV_O, false, FVector::ZeroVector, FVector::ZeroVector, Weight})
453       Записывает в DebugPairSpaces[2*OutPairIdx] значение FDebugRelativeTargetPairSpace{TargetPrimaryCompV_P, TargetPrimaryCompV_P-TargetOffsetVec, FeasibilityWeight_P, FeasibleRange_P}
454       Записывает в DebugPairSpaces[2*OutPairIdx+1] значение FDebugRelativeTargetPairSpace{TargetOtherCompV_O, TargetOtherCompV_O+TargetOffsetVec, FeasibilityWeight_O, FeasibleRange_O}
```

<a id="sym-214130"></a>

## FIKRetargetRelativeIKOp::ComputeFramePropSpaces

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 460 · function

```
void FIKRetargetRelativeIKOp::ComputeFramePropSpaces(double SourceScale,const TArray<FName> & AmplifyBones,const TArray<FTransform> & SourcePose,const TArray<FTransform> & TargetPose,int32 PairOffset,TConstArrayView<FVector3f> FramePointView,FDebugRelativeIKDrawInfo & DebugInfo,TArray<FDebugRelativeTargetPairSpace> & DebugPairSpaces)
```

AST · строки 460–686

```
470 Объявляет — int32 PairCount = CachedPropNotifyInfo->bPropsPairsIsParentDominates.Num();
471 Если (PairCount <= 0)
473   Завершает вызов без значения
476 Объявляет — FTransform SourceScaleTfm(FQuat::Identity, FVector::ZeroVector, FVector(SourceScale));
477 Объявляет — const double InvSourceScale = (Settings.bIgnoreSourceScale) ? 1.0 / SourceScale : 1.0;
479 Объявляет — const double RetargetContactAlpha = FMath::Clamp(Settings.RetargetContactAlpha, 0.0, 1.0);
480 Объявляет — const double RetargetSpringAlpha = FMath::Clamp(Settings.RetargetSpringAlpha, 0.0, 1.0);
482 Цикл — for (int PairIdx = 0; PairIdx < PairCount; ++PairIdx)
484   Объявляет — const int32 OutPairIdx = PairIdx + PairOffset;
485   Вызывает FrameBoneConstraints[2*OutPairIdx].Reset()
486   Вызывает FrameBoneConstraints[2*OutPairIdx+1].Reset()
488   Объявляет — FName SourcePropBone = CachedPropNotifyInfo->PropsPairs[2 * PairIdx];
489   Объявляет — FName TargetPropBone = ApplyBodyMap(SourcePropBone);
490   Объявляет — FName SourceBodyBone = CachedPropNotifyInfo->PropsPairs[2*PairIdx + 1];
491   Объявляет — FName TargetBodyBone = ApplyBodyMap(SourceBodyBone);
493   Если (TargetPropBone == NAME_None || !CacheSourceSkelIndices.Contains(SourcePropBone) || !CacheTargetSkelIndices.Contains(TargetPropBone) )
495     Переходит к следующей итерации — continue;
498   Если (SourceBodyBone==FName("Floor"))
500     Объявляет — int32 PinPropIdx = CachePinSourcePropBones.Find(SourcePropBone);
501     Если (PinPropIdx == INDEX_NONE)
503       Переходит к следующей итерации — continue;
506     Объявляет — int32 SourcePropPoseIdx = CacheSourceSkelIndices[SourcePropBone];
507     Объявляет — int32 TargetPropPoseIdx = CacheTargetSkelIndices[TargetPropBone];
509     Объявляет — FTransform SourcePropTfm = SourceScaleTfm * SourcePose[SourcePropPoseIdx];
510     Объявляет — FTransform TargetPropBoneDelta = GetTargetBoneDelta(TargetPropBone);
511     Объявляет — FTransform TargetPropTfm = TargetPropBoneDelta * TargetPose[TargetPropPoseIdx];
513     Объявляет — FVector SourcePropBakeZMin(FramePointView[2*PairIdx]);
514     Объявляет — FVector SourcePropBakeZMax(FramePointView[2*PairIdx+1]);
516     Объявляет — FVector SourcePropCompZMin = SourcePropTfm.TransformPosition(SourcePropBakeZMin);
517     Объявляет — FVector SourcePropCompZMax = SourcePropTfm.TransformPosition(SourcePropBakeZMax);
519     Объявляет — FVector TargetPropCompZMin = TargetPropTfm.TransformPosition(SourcePropBakeZMin);
520     Объявляет — FVector TargetPropCompZMax = TargetPropTfm.TransformPosition(SourcePropBakeZMax);
525     Объявляет — FVector RescaleSourcePropZMin = InvSourceScale * SourcePropCompZMin;
526     Объявляет — FVector RescaleSourcePropZMax = InvSourceScale * SourcePropCompZMax;
527     Объявляет — double SourceZDist = RescaleSourcePropZMin.Z;
528     Объявляет — double SourceWeight = GetDistanceWeight(Settings.DistanceWeightMode, SourceZDist, Settings.FloorThreshold, Settings.DistHalfPointLambda);
529     Объявляет — double TargetZDist = TargetPropCompZMin.Z;
530     Объявляет — double TargetWeight = GetDistanceWeight(Settings.DistanceWeightMode, TargetZDist, Settings.FloorThreshold, Settings.DistHalfPointLambda);
533     Объявляет — double FloorOffsetZMin = Settings.DistHalfPointLambda*Settings.FloorThreshold-TargetPropCompZMin.Z;
534     Объявляет — FVector TargetOffsetZMin = SourcePropCompZMin - TargetPropCompZMin;
535     Объявляет — FVector TargetOffsetZMax = SourcePropCompZMax - TargetPropCompZMax;
536     Объявляет — double Weight = Settings.FloorConstraintScalar*(SourceWeight*SourceWeight + (1-SourceWeight)*TargetWeight);
538     Записывает в FrameBoneConstraints[2*OutPairIdx].ConstraintType значение ERelativeIKFrameBoneConstraintType::Z
539     Записывает в FrameBoneConstraints[2*OutPairIdx+1].ConstraintType значение ERelativeIKFrameBoneConstraintType::Z
540     Записывает в FrameBoneConstraints[2*OutPairIdx].ContactOffset значение {0,0,(TargetPropCompZMin.Z - TargetPose[TargetPropPoseIdx].GetLocation().Z)}
541     Записывает в FrameBoneConstraints[2*OutPairIdx+1].ContactOffset значение {0,0,(TargetPropCompZMax.Z - TargetPose[TargetPropPoseIdx].GetLocation().Z)}
542     Записывает в FrameBoneConstraints[2*OutPairIdx].Offset значение {0,0,SourceWeight*TargetOffsetZMin.Z + (1-SourceWeight)*FloorOffsetZMin}
543     Записывает в FrameBoneConstraints[2*OutPairIdx+1].Offset значение {0,0,SourceWeight*TargetOffsetZMax.Z + (1-SourceWeight)*FloorOffsetZMin}
544     Записывает в FrameBoneConstraints[2*OutPairIdx].Weight значение Weight
545     Записывает в FrameBoneConstraints[2*OutPairIdx+1].Weight значение Weight
546     Записывает в FrameBoneConstraints[2*OutPairIdx].SourceDist значение SourceZDist
547     Записывает в FrameBoneConstraints[2*OutPairIdx+1].SourceDist значение SourceZDist
549     Ветка препроцессора — #if WITH_EDITOR
551       Если (Settings.bDebugDraw)
553         Объявляет — FVector SourceFloorZMin = SourcePropCompZMin;
554         Записывает в SourceFloorZMin.Z значение 0
555         Объявляет — FVector TargetFloorZMin = TargetPropCompZMin;
556         Записывает в TargetFloorZMin.Z значение 0
558         Вызывает DebugInfo.SourcePairVerts.Add({SourcePropCompZMin, SourceFloorZMin, false, FVector::ZeroVector, FVector::ZeroVector, Weight})
559         Вызывает DebugInfo.TargetPairVerts.Add({TargetPropCompZMin, TargetFloorZMin, false, FVector::ZeroVector, FVector::ZeroVector, Weight})
562     Переходит к следующей итерации — continue;
565   Если (TargetBodyBone == NAME_None || !CacheSourceSkelIndices.Contains(SourceBodyBone) || !CacheTargetSkelIndices.Contains(TargetBodyBone))
567     Переходит к следующей итерации — continue;
570   Если (!HasBoneDelta(TargetPropBone) || !HasBoneDelta(TargetBodyBone))
572     Переходит к следующей итерации — continue;
576   Объявляет — bool bAmplify = AmplifyBones.Contains(TargetBodyBone);
578   Объявляет — int32 SourcePropPoseIdx = CacheSourceSkelIndices[SourcePropBone];
579   Объявляет — int32 SourceBodyPoseIdx = CacheSourceSkelIndices[SourceBodyBone];
584   Объявляет — FVector SourceBoneBakePropV(FramePointView[2*PairIdx]);
585   Объявляет — FVector SourceBoneBakeBodyV(FramePointView[2*PairIdx+1]);
587   Объявляет — bool bBodyMovable = CachedPropNotifyInfo->bPropsPairsIsParentDominates[PairIdx];
589   Объявляет — FTransform SourcePropTfm = SourceScaleTfm * SourcePose[SourcePropPoseIdx];
590   Объявляет — FBodyTransform SourceBodyTfm;
591   Вызывает ComputeSourceBodyTransform(SourceBodyTfm, SourceBodyBone, SourcePose[SourceBodyPoseIdx], SourceScale)
593   Объявляет — FVector SourcePropCompV = SourcePropTfm.TransformPosition(SourceBoneBakePropV);
594   Объявляет — FVector SourceBodyCompV = ApplyBodyTransform(SourceBodyTfm, SourceBoneBakeBodyV);
599   Объявляет — FVector RescaleSourcePropV = InvSourceScale * SourcePropCompV;
600   Объявляет — FVector RescaleSourceBodyV = InvSourceScale * SourceBodyCompV;
602   Объявляет — double SourceVDist = FVector::Distance(RescaleSourcePropV, RescaleSourceBodyV);
603   Объявляет — double LinearWeight = FMath::Clamp(1.0 - (SourceVDist / Settings.DistanceThreshold), 0.0, 1.0);
604   Объявляет — double Weight = GetDistanceWeight(Settings.DistanceWeightMode, SourceVDist, Settings.DistanceThreshold, Settings.DistHalfPointLambda);
607   Объявляет — FVector SourcePropV_B = InverseBodyTransform(SourceBodyTfm, SourcePropCompV);
608   Объявляет — FVector SourceBodyV_P = SourcePropTfm.InverseTransformPosition(SourceBodyCompV);
612   Объявляет — int32 TargetPropPoseIdx = CacheTargetSkelIndices[TargetPropBone];
613   Объявляет — int32 TargetBodyPoseIdx = CacheTargetSkelIndices[TargetBodyBone];
615   Объявляет — FTransform TargetPropBoneDelta = GetTargetBoneDelta(TargetPropBone);
617   Объявляет — FTransform TargetPropTfm = TargetPropBoneDelta * TargetPose[TargetPropPoseIdx];
618   Объявляет — FBodyTransform TargetBodyTfm;
619   Вызывает ComputeTargetBodyTransform(TargetBodyTfm, TargetBodyBone, TargetPose[TargetBodyPoseIdx])
622   Объявляет — FVector TargetPropCompV_P = TargetPropTfm.TransformPosition(SourceBoneBakePropV);
623   Объявляет — FVector TargetPropCompV_B = ApplyBodyTransform(TargetBodyTfm, SourcePropV_B);
626   Объявляет — FVector TargetBodyCompV_B = ApplyBodyTransform(TargetBodyTfm, SourceBoneBakeBodyV);
627   Объявляет — FVector TargetBodyCompV_P = TargetPropTfm.TransformPosition(SourceBodyV_P);
630   Объявляет — FVector TargetSpring_P = FMath::Lerp(TargetPropCompV_P,TargetBodyCompV_P, RetargetSpringAlpha);
631   Объявляет — FVector TargetSpring_B = FMath::Lerp(TargetPropCompV_B, TargetBodyCompV_B, RetargetSpringAlpha);
634   Объявляет — FVector TargetOffsetVec = TargetSpring_P - TargetSpring_B;
636   Объявляет — FVector TargetPropBoneLoc = TargetPose[TargetPropPoseIdx].GetLocation();
637   Объявляет — FVector TargetBodyBoneLoc = TargetPose[TargetBodyPoseIdx].GetLocation();
639   Объявляет — FDoubleInterval FeasibleRange_P(0.0, 1.0);
640   Объявляет — FDoubleInterval FeasibleRange_B(0.0, 1.0);
641   Вызывает UpdateCacheChainInfo(TargetPose, TargetBodyBone)
642   Если (bBodyMovable)
644     Вызывает ComputeFeasibilityRange(FeasibleRange_B, TargetBodyBone, TargetBodyBoneLoc, TargetOffsetVec)
647   Объявляет — double ContactBlendWeight = (Settings.bBidirectionalDistanceContactBlend) ? LinearWeight : 0.5;
648   Объявляет — double FeasibilityWeight_B = FMath::Lerp(FeasibleRange_B.Min, FeasibleRange_B.Max, ContactBlendWeight);
649   Объявляет — double FeasibilityWeight_P = FMath::Lerp(FeasibleRange_P.Min, FeasibleRange_P.Max, ContactBlendWeight);
651   Объявляет — FVector WeightedTargetOffset_B = TargetOffsetVec * (Settings.bMultiBoneSolve? 0.5*(FeasibilityWeight_B+FeasibilityWeight_P): FeasibilityWeight_B);
652   Объявляет — FVector WeightedTargetOffset_P = -TargetOffsetVec * (Settings.bMultiBoneSolve? 0.5*(FeasibilityWeight_B+FeasibilityWeight_P): FeasibilityWeight_P);
654   Записывает в FrameBoneConstraints[2*OutPairIdx].ContactOffset значение TargetSpring_P - TargetPropBoneLoc
655   Записывает в FrameBoneConstraints[2*OutPairIdx+1].ContactOffset значение TargetSpring_B - TargetBodyBoneLoc
656   Записывает в FrameBoneConstraints[2*OutPairIdx].Offset значение WeightedTargetOffset_P
657   Записывает в FrameBoneConstraints[2*OutPairIdx+1].Offset значение WeightedTargetOffset_B
658   Записывает в FrameBoneConstraints[2*OutPairIdx].FeasibilityWeight значение FeasibilityWeight_P
659   Записывает в FrameBoneConstraints[2*OutPairIdx+1].FeasibilityWeight значение FeasibilityWeight_B
660   Записывает в FrameBoneConstraints[2*OutPairIdx].Weight значение Weight
661   Записывает в FrameBoneConstraints[2*OutPairIdx+1].Weight значение Weight
662   Записывает в FrameBoneConstraints[2*OutPairIdx].SourceDist значение SourceVDist
663   Записывает в FrameBoneConstraints[2*OutPairIdx+1].SourceDist значение SourceVDist
664   Записывает в FrameBoneConstraints[2*OutPairIdx].bAmplifyCloseWeight значение bAmplify
665   Записывает в FrameBoneConstraints[2*OutPairIdx+1].bAmplifyCloseWeight значение bAmplify
667   Ветка препроцессора — #if WITH_EDITOR
669     Если (Settings.bDebugDraw)
671       Вызывает DebugInfo.SourcePairVerts.Add({SourcePropCompV, SourceBodyCompV, false, FVector::ZeroVector, FVector::ZeroVector, Weight})
672       Если (Settings.DebugFullRetargetPairBones.Contains(TargetPropBone))
674         Вызывает DebugInfo.TargetPairVerts.Add({TargetPropCompV_P, TargetBodyCompV_B, true,TargetBodyCompV_P, TargetPropCompV_B, Weight})
676       Иначе
678         Вызывает DebugInfo.TargetPairVerts.Add({TargetPropCompV_P, TargetBodyCompV_B, false, FVector::ZeroVector, FVector::ZeroVector, Weight})
681       Записывает в DebugPairSpaces[2*OutPairIdx] значение FDebugRelativeTargetPairSpace{TargetPropCompV_P, TargetPropCompV_P-TargetOffsetVec, FeasibilityWeight_P, FeasibleRange_P}
682       Записывает в DebugPairSpaces[2*OutPairIdx+1] значение FDebugRelativeTargetPairSpace{TargetBodyCompV_B, TargetBodyCompV_B+TargetOffsetVec, FeasibilityWeight_B, FeasibleRange_B}
```

<a id="sym-214131"></a>

## FIKRetargetRelativeIKOp::AmplifyImportanceWeights

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 688 · function

```
void FIKRetargetRelativeIKOp::AmplifyImportanceWeights()
```

AST · строки 688–762

```
690 Объявляет — TArray<int32> AmplifyEffectIdx;
691 Объявляет — double MaxEffectWeight = 0.0;
692 Вызывает AmplifyEffectIdx.Reset(CacheSourceBodyEffectVertIdx.Num())
693 Цикл — for (int32 EffectIdx = 0; EffectIdx < CacheSourceBodyEffectVertIdx.Num(); ++EffectIdx)
695   Объявляет — TArray<int32>& EffectIndices = CacheSourceBodyEffectVertIdx[EffectIdx];
696   Если (EffectIndices.IsEmpty())
698     Переходит к следующей итерации — continue;
701   Объявляет — FName SourceBoneName = CacheSourceEffectBones[EffectIdx];
702   Объявляет — FName TargetBoneName = ApplyBodyMap(SourceBoneName);
703   Если (!CacheTargetSkelIndices.Contains(TargetBoneName))
705     Переходит к следующей итерации — continue;
708   Объявляет — bool bAmplifyBone = false;
709   Объявляет — double TotalWeight = 0.0;
710   Перебор — for (int Index : EffectIndices)
712     Объявляет — const FRelativeIKFrameBoneConstraint& BoneConstraint = FrameBoneConstraints[Index];
713     Если (FMath::IsNearlyZero(BoneConstraint.Weight))
715       Переходит к следующей итерации — continue;
718     Если (BoneConstraint.bAmplifyCloseWeight && BoneConstraint.SourceDist <= Settings.AmplifyCloseThreshold)
720       Записывает в bAmplifyBone значение true
721       Переходит к следующей итерации — continue;
724     Объявляет — double TargetWeight = BoneConstraint.Weight;
725     Обновляет TotalWeight операцией += с TargetWeight
728   Если (bAmplifyBone)
730     Вызывает AmplifyEffectIdx.Add(EffectIdx)
734   Записывает в MaxEffectWeight значение FMath::Max(MaxEffectWeight, TotalWeight)
737 Объявляет — const double AmpWeight = MaxEffectWeight * Settings.AmplifyScale;
738 Перебор — for (int32 EffectIdx : AmplifyEffectIdx)
740   Объявляет — TArray<int32>& EffectIndices = CacheSourceBodyEffectVertIdx[EffectIdx];
742   Перебор — for (int Index : EffectIndices)
744     Объявляет — FRelativeIKFrameBoneConstraint& BoneConstraint = FrameBoneConstraints[Index];
745     Если (!BoneConstraint.bAmplifyCloseWeight || BoneConstraint.SourceDist > Settings.AmplifyCloseThreshold)
747       Переходит к следующей итерации — continue;
750     Объявляет — const double Weight = BoneConstraint.Weight;
751     Если (BoneConstraint.Weight >= AmpWeight)
753       Переходит к следующей итерации — continue;
756     Объявляет — double BlendAlpha = FMath::Clamp((Settings.AmplifyCloseThreshold - BoneConstraint.SourceDist) / (Settings.AmplifyCloseThreshold - Settings.AmplifyCloseDistance), 0.0, 1.0);
757     Объявляет — double BlendWeight = FMath::Lerp(BoneConstraint.Weight, AmpWeight, BlendAlpha);
759     Записывает в BoneConstraint.Weight значение BlendWeight
```

<a id="sym-214132"></a>

## FIKRetargetRelativeIKOp::InitializePinData

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 764 · function

```
void FIKRetargetRelativeIKOp::InitializePinData(const FIKRetargetProcessor & Processor)
```

AST · строки 764–818

```
767 Объявляет — const FRetargetSkeleton& SourceSkeleton = Processor.GetSkeleton(ERetargetSourceOrTarget::Source);
768 Объявляет — const FRetargetSkeleton& TargetSkeleton = Processor.GetSkeleton(ERetargetSourceOrTarget::Target);
771 Объявляет — const TArray<FTransform>& SourceRetargetRefPose = SourceSkeleton.RetargetPoses.GetGlobalRetargetPose();
772 Объявляет — const TArray<FTransform>& TargetRetargeRefPose = TargetSkeleton.RetargetPoses.GetGlobalRetargetPose();
774 Вызывает CachePinBoneData.Reset(Settings.PinPropBones.Num())
775 Цикл — for (int32 SettingId = 0; SettingId < Settings.PinPropBones.Num(); ++SettingId)
777   Объявляет — const FPinBoneSettings& PinBoneInfo = Settings.PinPropBones[SettingId];
778   Объявляет — FName SourceBoneName = PinBoneInfo.SourceBoneName;
779   Объявляет — FName TargetBoneName = ApplyBodyMap(SourceBoneName);
780   Если (TargetBoneName == NAME_None)
782     Переходит к следующей итерации — continue;
785   Вызывает UpdateSourceBoneMap(SourceBoneName)
786   Вызывает UpdateTargetBoneMap(TargetBoneName)
788   Если (!CacheSourceSkelIndices.Contains(SourceBoneName) || !CacheTargetSkelIndices.Contains(TargetBoneName))
790     Переходит к следующей итерации — continue;
794   Объявляет — int32 PropBoneIdx = CacheSourceSkelIndices[SourceBoneName];
795   Объявляет — int32 TargetBoneIdx = CacheTargetSkelIndices[TargetBoneName];
797   Объявляет — FTransform PropBoneParentRefPoseGlobal = GetParentTransform(SourceSkeleton, PropBoneIdx, SourceRetargetRefPose);
798   Объявляет — FTransform PropBoneRefPoseGlobal = SourceRetargetRefPose[PropBoneIdx];
800   Объявляет — FTransform TargetBoneParentRefPoseGlobal = GetParentTransform(TargetSkeleton, TargetBoneIdx, TargetRetargeRefPose);
801   Объявляет — FTransform TargetBoneRefPoseGlobal = TargetRetargeRefPose[TargetBoneIdx];
803   Объявляет — FRelativeIKPinBoneData PinData;
804   Записывает в PinData.TranslationMode значение PinBoneInfo.TranslationMode
805   Записывает в PinData.RotationMode значение PinBoneInfo.RotationMode
807   Записывает в PinData.SourceBone значение SourceBoneName
808   Записывает в PinData.TargetBone значение TargetBoneName
809   Записывает в PinData.PropScalar значение PinBoneInfo.PropScalar
811   Записывает в PinData.SourceTargetOffsetTfm значение PropBoneRefPoseGlobal.GetRelativeTransform(TargetBoneRefPoseGlobal)
812   Записывает в PinData.SourceLocalRefTfm значение PropBoneParentRefPoseGlobal.GetRelativeTransform(PropBoneRefPoseGlobal)
813   Записывает в PinData.TargetLocalRefTfm значение TargetBoneParentRefPoseGlobal.GetRelativeTransform(TargetBoneRefPoseGlobal)
814   Записывает в PinData.RefRotDelta значение TargetBoneRefPoseGlobal.GetRotation() * PropBoneRefPoseGlobal.GetRotation().Inverse()
816   Вызывает CachePinBoneData.Add(PinData)
```

<a id="sym-214133"></a>

## FIKRetargetRelativeIKOp::InitializeIntersectionData

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 820 · function

```
void FIKRetargetRelativeIKOp::InitializeIntersectionData(const FIKRetargetProcessor & Processor)
```

AST · строки 820–838

```
823 Объявляет — const FRetargetSkeleton& SourceSkeleton = Processor.GetSkeleton(ERetargetSourceOrTarget::Source);
824 Объявляет — const FRetargetSkeleton& TargetSkeleton = Processor.GetSkeleton(ERetargetSourceOrTarget::Target);
826 Перебор — for (FName IntersectBody: Settings.IntersectBodies)
828   Объявляет — FName SourceBoneName = IntersectBody;
829   Объявляет — FName TargetBoneName = ApplyBodyMap(SourceBoneName);
830   Если (TargetBoneName == NAME_None)
832     Переходит к следующей итерации — continue;
835   Вызывает UpdateSourceBoneMap(SourceBoneName)
836   Вызывает UpdateTargetBoneMap(TargetBoneName)
```

<a id="sym-214134"></a>

## FIKRetargetRelativeIKOp::CachePinBoneTransforms

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 840 · function

```
void FIKRetargetRelativeIKOp::CachePinBoneTransforms(const FIKRetargetProcessor & Processor,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

AST · строки 840–872

```
845 Вызывает CachePinTargetPropTransforms.SetNumZeroed(CachePinSourcePropBones.Num())
846 Перебор — for (FRelativeIKPinBoneData& PinData : CachePinBoneData)
848   Объявляет — FName SourcePropBone = PinData.SourceBone;
850   Объявляет — int32 CachePropIdx = CachePinSourcePropBones.Find(SourcePropBone);
851   Если (CachePropIdx == INDEX_NONE)
853     Переходит к следующей итерации — continue;
856   Объявляет — FName TargetPropBone = ApplyBodyMap(SourcePropBone);
857   Если (!CacheSourceSkelIndices.Contains(SourcePropBone) || !CacheTargetSkelIndices.Contains(TargetPropBone))
859     Переходит к следующей итерации — continue;
862   Объявляет — int32 TargetBoneIdx = CacheTargetSkelIndices[TargetPropBone];
863   Объявляет — FTransform OutGlobalTransform = ComputePinBoneTransform(PinData, Processor, InSourceGlobalPose, OutTargetGlobalPose);
864   Если (!Settings.bSolveWithPropScale)
866     Записывает в PinData.PropScalar значение Settings.PinPropBones[CachePropId2PinTargetPropSettingId[CachePropIdx]].PropScalar
868   Вызывает OutGlobalTransform.SetScale3D(FVector(PinData.PropScalar))
869   Записывает в OutTargetGlobalPose[TargetBoneIdx] значение OutGlobalTransform
870   Записывает в CachePinTargetPropTransforms[CachePropIdx] значение OutGlobalTransform
```

<a id="sym-214135"></a>

## FIKRetargetRelativeIKOp::ComputePinBoneTransform

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 874 · function

```
FTransform FIKRetargetRelativeIKOp::ComputePinBoneTransform(const FRelativeIKPinBoneData & PinData,const FIKRetargetProcessor & Processor,const TArray<FTransform> & InSourceGlobalPose,const TArray<FTransform> & OutTargetGlobalPose)
```

AST · строки 874–979

```
880 Объявляет — int32 SourceBoneIdx = CacheSourceSkelIndices[PinData.SourceBone];
881 Объявляет — int32 TargetBoneIdx = CacheTargetSkelIndices[PinData.TargetBone];
883 Объявляет — const FRetargetSkeleton& SourceSkeleton = Processor.GetSkeleton(ERetargetSourceOrTarget::Source);
884 Объявляет — const FRetargetSkeleton& TargetSkeleton = Processor.GetSkeleton(ERetargetSourceOrTarget::Target);
886 Объявляет — const FTransform& SourceTransform = InSourceGlobalPose[SourceBoneIdx];
887 Объявляет — FTransform TargetTransform = SourceTransform;
890 Объявляет — auto GetSourceLocalBoneVector = [SourceSkeleton, SourceBoneIdx, InSourceGlobalPose]() { const FTransform& SourceTransform = InSourceGlobalPose[SourceBoneIdx]; const FTransform& ParentTransform = GetParentTransform(SourceSkeleton, SourceBoneIdx, InSourceGlobalPose); return SourceTransform.GetTranslation() - ParentTransform.GetTranslation(); };
898 Выбор ветви — switch (PinData.TranslationMode)
900   Ветка EPinBoneTranslationMode::CopyGlobalPosition
902     Вызывает TargetTransform.SetTranslation(SourceTransform.GetTranslation())
903     Выходит из ближайшего цикла или switch — break;
906   Ветка EPinBoneTranslationMode::CopyGlobalPositionAndMaintainOffset
908     Вызывает TargetTransform.SetTranslation((PinData.SourceTargetOffsetTfm * SourceTransform).GetTranslation())
909     Выходит из ближайшего цикла или switch — break;
912   Ветка EPinBoneTranslationMode::CopyLocalPosition
914     Объявляет — const FVector SourceLocalVector = GetSourceLocalBoneVector();
915     Объявляет — const FTransform& TargetParentTfm = GetParentTransform(TargetSkeleton, TargetBoneIdx, OutTargetGlobalPose);
916     Вызывает TargetTransform.SetTranslation(TargetParentTfm.GetTranslation() + SourceLocalVector)
917     Выходит из ближайшего цикла или switch — break;
920   Ветка EPinBoneTranslationMode::CopyLocalPositionRelativeOffset
922     Объявляет — const FVector SourceLocalVector = GetSourceLocalBoneVector();
923     Объявляет — double SourceBoneLength;
924     Объявляет — FVector SourceTranslationDir;
925     Вызывает SourceLocalVector.ToDirectionAndLength(SourceTranslationDir, SourceBoneLength)
927     Объявляет — const double RestPoseLengthDifference = PinData.TargetLocalRefTfm.GetTranslation().Size() - PinData.SourceLocalRefTfm.GetTranslation().Size();
928     Объявляет — const FVector SourceRelativeOffset = SourceTranslationDir * (SourceBoneLength + RestPoseLengthDifference);
930     Объявляет — const FTransform& ParentOfBoneToCopyToCurrent = GetParentTransform(TargetSkeleton, TargetBoneIdx, OutTargetGlobalPose);
931     Вызывает TargetTransform.SetTranslation(ParentOfBoneToCopyToCurrent.GetTranslation() + SourceRelativeOffset)
932     Выходит из ближайшего цикла или switch — break;
935   Ветка EPinBoneTranslationMode::CopyLocalPositionRelativeScaled
937     Объявляет — const FVector SourceLocalVector = GetSourceLocalBoneVector();
938     Объявляет — double SourceBoneLength;
939     Объявляет — FVector SourceTranslationDir;
940     Вызывает SourceLocalVector.ToDirectionAndLength(SourceTranslationDir, SourceBoneLength)
942     Объявляет — const double SourceRefBoneLength = PinData.SourceLocalRefTfm.GetTranslation().Size();
943     Объявляет — const double TargetRefBoneLength = PinData.TargetLocalRefTfm.GetTranslation().Size();
944     Объявляет — const double BoneLengthScaleFactor = (!FMath::IsNearlyZero(SourceRefBoneLength)) ? TargetRefBoneLength / SourceRefBoneLength : 0.0;
946     Объявляет — const FVector BoneToCopyFromRelativeOffset = SourceTranslationDir * (SourceBoneLength * BoneLengthScaleFactor);
948     Объявляет — const FTransform& ParentOfBoneToCopyToCurrent = GetParentTransform(TargetSkeleton, TargetBoneIdx, OutTargetGlobalPose);
949     Вызывает TargetTransform.SetTranslation(ParentOfBoneToCopyToCurrent.GetTranslation() + BoneToCopyFromRelativeOffset)
950     Выходит из ближайшего цикла или switch — break;
953   Ветка default
954     Вызывает ensureAlwaysMsgf(false, TEXT("Missing translation offset mode."))
955     Выходит из ближайшего цикла или switch — break;
959 Выбор ветви — switch (PinData.RotationMode)
961   Ветка EPinBoneRotationMode::CopyGlobalRotation
963     Вызывает TargetTransform.SetRotation(SourceTransform.GetRotation())
964     Выходит из ближайшего цикла или switch — break;
966   Ветка EPinBoneRotationMode::MaintainOffsetFromBoneToCopyFrom
969     Вызывает TargetTransform.SetRotation(PinData.RefRotDelta * SourceTransform.GetRotation())
970     Выходит из ближайшего цикла или switch — break;
973   Ветка default
974     Вызывает ensureAlwaysMsgf(false, TEXT("Missing rotation offset mode."))
975     Выходит из ближайшего цикла или switch — break;
978 Возвращает TargetTransform
```

<a id="sym-214136"></a>

## FIKRetargetRelativeIKOp::ComputePinBoneTransform::__anon77db9bc80102

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 891 · function

```
FIKRetargetRelativeIKOp::ComputePinBoneTransform::__anon77db9bc80102()
```

Лямбда AST · строки 891–895

```
890 Захват лямбды — [SourceSkeleton, SourceBoneIdx, InSourceGlobalPose]
892 Объявляет — const FTransform& SourceTransform = InSourceGlobalPose[SourceBoneIdx];
893 Объявляет — const FTransform& ParentTransform = GetParentTransform(SourceSkeleton, SourceBoneIdx, InSourceGlobalPose);
894 Возвращает SourceTransform.GetTranslation() - ParentTransform.GetTranslation()
```

<a id="sym-214137"></a>

## FIKRetargetRelativeIKOp::GetParentTransform

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 981 · function

```
const FTransform & FIKRetargetRelativeIKOp::GetParentTransform(const FRetargetSkeleton & Skeleton,const int32 BoneIndex,const TArray<FTransform> & InPose)
```

Границы Ctags · строки 981–990

```
983 Объявляет — int32 ParentIdx = Skeleton.GetParentIndex(BoneIndex);
984 Если (ParentIdx == INDEX_NONE)
986   Возвращает FTransform::Identity
989 Возвращает InPose[ParentIdx]
```

<a id="sym-214138"></a>

## FIKRetargetRelativeIKOp::ApplyAverageBodyPairTargets

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 992 · function

```
void FIKRetargetRelativeIKOp::ApplyAverageBodyPairTargets(TArray<FIKRigGoal> & OutIKGoals,const TArray<FTransform> & TargetPose,FDebugRelativeIKDrawInfo & DebugInfo,TArray<FDebugRelativeTargetPairSpace> & DebugPairSpaces)
```

AST · строки 992–1027

```
998 Цикл — for (int32 EffectIdx = 0; EffectIdx < CacheSourceBodyEffectVertIdx.Num(); ++EffectIdx)
1000   Объявляет — TArray<int32>& EffectIndices = CacheSourceBodyEffectVertIdx[EffectIdx];
1001   Если (EffectIndices.IsEmpty())
1003     Переходит к следующей итерации — continue;
1006   Объявляет — FName SourceBoneName = CacheSourceEffectBones[EffectIdx];
1007   Объявляет — FName TargetBoneName = ApplyBodyMap(SourceBoneName);
1008   Если (!CacheTargetSkelIndices.Contains(TargetBoneName))
1010     Переходит к следующей итерации — continue;
1013   Объявляет — int32 TargetBoneIdx = CacheTargetSkelIndices[TargetBoneName];
1014   Объявляет — const FTransform& TargetBonePose = TargetPose[TargetBoneIdx];
1015   Объявляет — FVector BoneLoc = TargetBonePose.GetLocation();
1017   Объявляет — FVector TargetOffset;
1018   Объявляет — FVector TotalWeight = ComputeTargetWeightedOffset(TargetOffset, EffectIndices, BoneLoc, DebugInfo, DebugPairSpaces);
1019   Если (FMath::IsNearlyZero(TotalWeight.GetMax()))
1021     Переходит к следующей итерации — continue;
1024   Вызывает UpdateTargetIKGoal(OutIKGoals, TargetBoneName, TotalWeight, TargetOffset, TargetBonePose)
1025   Вызывает UpdatePropPinTransform(SourceBoneName, TotalWeight, TargetOffset, TargetBonePose)
```

<a id="sym-214139"></a>

## FIKRetargetRelativeIKOp::ApplyMatrixBodyPairTargets

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 1029 · function

```
void FIKRetargetRelativeIKOp::ApplyMatrixBodyPairTargets(TArray<FIKRigGoal> & OutIKGoals,const TArray<FTransform> & TargetPose,FDebugRelativeIKDrawInfo & DebugInfo,TArray<FDebugRelativeTargetPairSpace> & DebugPairSpaces)
```

AST · строки 1029–1151

```
1035 Объявляет — TArray<int32> OutIndexMap;
1036 Объявляет — TArray<FName> OutBoneNames;
1037 Объявляет — TArray<FVector> OutBoneLocations;
1039 Вызывает OutIndexMap.Reserve(CacheSourceBodyEffectVertIdx.Num())
1040 Вызывает OutBoneNames.Reserve(CacheSourceBodyEffectVertIdx.Num())
1041 Вызывает OutBoneLocations.Reserve(CacheSourceBodyEffectVertIdx.Num())
1042 Цикл — for (int EffectIdx = 0; EffectIdx < CacheSourceBodyEffectVertIdx.Num(); ++EffectIdx)
1044   Объявляет — TArray<int32>& EffectIndices = CacheSourceBodyEffectVertIdx[EffectIdx];
1045   Если (EffectIndices.IsEmpty())
1047     Переходит к следующей итерации — continue;
1050   Объявляет — FName SourceBoneName = CacheSourceEffectBones[EffectIdx];
1051   Объявляет — FName TargetBoneName = ApplyBodyMap(SourceBoneName);
1052   Если (!CacheTargetSkelIndices.Contains(TargetBoneName))
1054     Переходит к следующей итерации — continue;
1057   Объявляет — int32 TargetBoneIdx = CacheTargetSkelIndices[TargetBoneName];
1058   Объявляет — const FTransform& TargetBonePose = TargetPose[TargetBoneIdx];
1060   Вызывает OutIndexMap.Add(EffectIdx)
1061   Вызывает OutBoneNames.Add(SourceBoneName)
1062   Вызывает OutBoneLocations.Add(TargetBonePose.GetLocation())
1066 Если (OutIndexMap.IsEmpty())
1068   Завершает вызов без значения
1071 Объявляет — Eigen::MatrixXd BaseWeightMatrix = Eigen::MatrixXd::Identity(OutIndexMap.Num(), OutIndexMap.Num());
1072 Объявляет — Eigen::MatrixXd OffsetMatrix = Eigen::MatrixXd::Zero(OutIndexMap.Num(), 3);
1073 Объявляет — Eigen::MatrixXd DeltaWeights = Eigen::MatrixXd::Zero(OutIndexMap.Num(), 3);
1074 Объявляет — Eigen::VectorXd BaseWeights = Eigen::VectorXd::Zero(OutIndexMap.Num());
1076 Объявляет — double MaxDelta = 0.0;
1077 Цикл — for (int32 RowIdx = 0; RowIdx < OutIndexMap.Num(); ++RowIdx)
1079   Объявляет — int32 EffectIdx = OutIndexMap[RowIdx];
1080   Объявляет — TArray<int32>& EffectIndices = CacheSourceBodyEffectVertIdx[EffectIdx];
1081   Если (EffectIndices.IsEmpty())
1083     Переходит к следующей итерации — continue;
1086   Объявляет — FVector TotalWeight = ComputeTargetWeightedOffsetRow(OffsetMatrix, RowIdx, OutBoneNames, EffectIndices, OutBoneLocations[RowIdx], DebugInfo, DebugPairSpaces);
1087   Если (FMath::IsNearlyZero(TotalWeight.GetMax()))
1089     Переходит к следующей итерации — continue;
1092   Записывает в BaseWeights(RowIdx) значение TotalWeight.GetMin()
1093   Записывает в DeltaWeights(RowIdx,0) значение TotalWeight.X - BaseWeights(RowIdx)
1094   Записывает в DeltaWeights(RowIdx,1) значение TotalWeight.Y - BaseWeights(RowIdx)
1095   Записывает в DeltaWeights(RowIdx,2) значение TotalWeight.Z - BaseWeights(RowIdx)
1097   Вызывает ComputeWeightMatrixRow(BaseWeightMatrix, RowIdx, OutBoneNames, EffectIndices)
1098   Записывает в BaseWeightMatrix(RowIdx, RowIdx) значение BaseWeights(RowIdx) + Settings.MultiBoneRegularization
1101 Объявляет — Eigen::MatrixXd SolvedOffset(OutIndexMap.Num(), 3);
1102 Если (FMath::IsNearlyZero(DeltaWeights.maxCoeff()))
1106   Объявляет — Eigen::JacobiSVD<Eigen::MatrixXd> MatrixSolver = BaseWeightMatrix.jacobiSvd(Eigen::ComputeThinU | Eigen::ComputeThinV);
1107   Записывает в SolvedOffset значение MatrixSolver.solve(OffsetMatrix)
1109 Иначе
1113   Объявляет — Eigen::JacobiSVD<Eigen::MatrixXd> MatrixSolver = BaseWeightMatrix.jacobiSvd(Eigen::ComputeThinU | Eigen::ComputeThinV);
1114   Записывает в SolvedOffset.leftCols<2>() значение MatrixSolver.solve(OffsetMatrix.leftCols<2>())
1117   Объявляет — Eigen::MatrixXd UpdatedWeights = BaseWeightMatrix + DeltaWeights.col(2).asDiagonal().toDenseMatrix();
1119   Записывает в MatrixSolver значение UpdatedWeights.jacobiSvd(Eigen::ComputeThinU | Eigen::ComputeThinV)
1120   Записывает в SolvedOffset.rightCols<1>() значение MatrixSolver.solve(OffsetMatrix.rightCols<1>())
1123 Цикл — for (int32 RowIdx = 0; RowIdx < OutIndexMap.Num(); ++RowIdx)
1125   Объявляет — int32 EffectIdx = OutIndexMap[RowIdx];
1126   Объявляет — FVector TotalWeight = FVector{DeltaWeights(RowIdx, 0), DeltaWeights(RowIdx, 1), DeltaWeights(RowIdx, 2)} + BaseWeights(RowIdx);
1127   Если (FMath::IsNearlyZero(TotalWeight.GetMax()))
1129     Переходит к следующей итерации — continue;
1132   Объявляет — FName SourceBoneName = CacheSourceEffectBones[EffectIdx];
1133   Объявляет — FName TargetBoneName = ApplyBodyMap(SourceBoneName);
1134   Если (!CacheTargetSkelIndices.Contains(TargetBoneName))
1136     Переходит к следующей итерации — continue;
1139   Объявляет — FVector TargetOffset{ (!FMath::IsNearlyZero(TotalWeight.X)) ? SolvedOffset(RowIdx, 0) : 0.0, (!FMath::IsNearlyZero(TotalWeight.Y)) ? SolvedOffset(RowIdx, 1) : 0.0, (!FMath::IsNearlyZero(TotalWeight.Z)) ? SolvedOffset(RowIdx, 2) : 0.0 };
1145   Объявляет — int32 TargetBoneIdx = CacheTargetSkelIndices[TargetBoneName];
1146   Объявляет — const FTransform& TargetBonePose = TargetPose[TargetBoneIdx];
1148   Вызывает UpdateTargetIKGoal(OutIKGoals, TargetBoneName, TotalWeight, TargetOffset, TargetBonePose)
1149   Вызывает UpdatePropPinTransform(SourceBoneName, TotalWeight, TargetOffset, TargetBonePose)
```

<a id="sym-214140"></a>

## FIKRetargetRelativeIKOp::ApplyMatrixBodyPairTargetsWithPropScale

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 1153 · function

```
void FIKRetargetRelativeIKOp::ApplyMatrixBodyPairTargetsWithPropScale(TArray<FIKRigGoal> & OutIKGoals,const TArray<FTransform> & TargetPose,FDebugRelativeIKDrawInfo & DebugInfo,TArray<FDebugRelativeTargetPairSpace> & DebugPairSpaces)
```

AST · строки 1153–1432

```
1159 Объявляет — TArray<int32> OutIndexMap;
1160 Объявляет — TArray<FName> OutBoneNames;
1161 Объявляет — TArray<FVector> OutBoneLocations;
1162 Объявляет — TArray<int32> ScalarIndexMap;
1163 Объявляет — TArray<FName> ScalarBoneNames;
1165 Вызывает ScalarIndexMap.Reserve(CachePinSourcePropBones.Num())
1166 Вызывает ScalarBoneNames.Reserve(CachePinSourcePropBones.Num())
1167 Вызывает OutIndexMap.Reserve(CacheSourceBodyEffectVertIdx.Num())
1168 Вызывает OutBoneNames.Reserve(CacheSourceBodyEffectVertIdx.Num())
1169 Вызывает OutBoneLocations.Reserve(CacheSourceBodyEffectVertIdx.Num())
1170 Цикл — for (int EffectIdx = 0; EffectIdx < CacheSourceBodyEffectVertIdx.Num(); ++EffectIdx)
1172   Объявляет — TArray<int32>& EffectIndices = CacheSourceBodyEffectVertIdx[EffectIdx];
1173   Если (EffectIndices.IsEmpty())
1175     Переходит к следующей итерации — continue;
1178   Объявляет — FName SourceBoneName = CacheSourceEffectBones[EffectIdx];
1179   Объявляет — FName TargetBoneName = ApplyBodyMap(SourceBoneName);
1180   Если (!CacheTargetSkelIndices.Contains(TargetBoneName))
1182     Переходит к следующей итерации — continue;
1185   Объявляет — int32 TargetBoneIdx = CacheTargetSkelIndices[TargetBoneName];
1186   Объявляет — const FTransform& TargetBonePose = TargetPose[TargetBoneIdx];
1188   Объявляет — int32 OutBoneIdx = OutIndexMap.Num();
1189   Вызывает OutIndexMap.Add(EffectIdx)
1190   Вызывает OutBoneNames.Add(SourceBoneName)
1191   Вызывает OutBoneLocations.Add(TargetBonePose.GetLocation())
1193   Объявляет — int32 PinPropIdx = CachePinSourcePropBones.Find(SourceBoneName);
1194   Если (PinPropIdx != INDEX_NONE && CachePropId2PinBoneDataId[PinPropIdx] != INDEX_NONE)
1196     Вызывает ScalarIndexMap.Add(OutBoneIdx)
1197     Вызывает ScalarBoneNames.Add(SourceBoneName)
1201 Если (OutIndexMap.IsEmpty())
1203   Завершает вызов без значения
1206 Объявляет — Eigen::MatrixXd WeightMatrix = Eigen::MatrixXd::Zero(3*OutIndexMap.Num()+ScalarIndexMap.Num(), 3*OutIndexMap.Num()+ScalarIndexMap.Num());
1207 Объявляет — Eigen::MatrixXd OffsetMatrix = Eigen::MatrixXd::Zero(3*OutIndexMap.Num()+ScalarIndexMap.Num(), 1);
1210 Цикл — for (int32 RowIdx = 0; RowIdx < OutIndexMap.Num(); ++RowIdx)
1212   Объявляет — int32 EffectIdx = OutIndexMap[RowIdx];
1213   Объявляет — TArray<int32>& EffectIndices = CacheSourceBodyEffectVertIdx[EffectIdx];
1214   Объявляет — FVector OffsetLoc = FVector::ZeroVector;
1215   Перебор — for (int Index : EffectIndices)
1217     Объявляет — const FRelativeIKFrameBoneConstraint& BoneConstraint = FrameBoneConstraints[Index];
1218     Если (FMath::IsNearlyZero(BoneConstraint.Weight))
1220       Переходит к следующей итерации — continue;
1223     Объявляет — FName EffectBone = CachePairEffectBoneNames[Index];
1224     Объявляет — int32 OutWeightIdx = OutBoneNames.Find(EffectBone);
1226     Если (BoneConstraint.ConstraintType == ERelativeIKFrameBoneConstraintType::XYZ)
1228       Обновляет WeightMatrix(3*RowIdx+0, 3*RowIdx+0) операцией += с BoneConstraint.Weight
1229       Обновляет WeightMatrix(3*RowIdx+1, 3*RowIdx+1) операцией += с BoneConstraint.Weight
1230       Обновляет WeightMatrix(3*RowIdx+2, 3*RowIdx+2) операцией += с BoneConstraint.Weight
1231       Если (OutWeightIdx != INDEX_NONE)
1233         Обновляет WeightMatrix(3*RowIdx+0, 3*OutWeightIdx+0) операцией -= с BoneConstraint.Weight
1234         Обновляет WeightMatrix(3*RowIdx+1, 3*OutWeightIdx+1) операцией -= с BoneConstraint.Weight
1235         Обновляет WeightMatrix(3*RowIdx+2, 3*OutWeightIdx+2) операцией -= с BoneConstraint.Weight
1238     Иначе
1238       Если (BoneConstraint.ConstraintType == ERelativeIKFrameBoneConstraintType::Z)
1240         Обновляет WeightMatrix(3*RowIdx+2, 3*RowIdx+2) операцией += с BoneConstraint.Weight
1241         Если (OutWeightIdx != INDEX_NONE)
1243           Обновляет WeightMatrix(3*RowIdx+2, 3*OutWeightIdx+2) операцией -= с BoneConstraint.Weight
1247     Обновляет OffsetLoc операцией += с BoneConstraint.Weight * BoneConstraint.Offset
1250   Записывает в OffsetMatrix(3*RowIdx+0) значение OffsetLoc.X
1251   Записывает в OffsetMatrix(3*RowIdx+1) значение OffsetLoc.Y
1252   Записывает в OffsetMatrix(3*RowIdx+2) значение OffsetLoc.Z
1254 Обновляет WeightMatrix.diagonal().array() операцией += с Settings.MultiBoneRegularization
1256 Цикл — for (int32 ScalarIdx = 0; ScalarIdx < ScalarIndexMap.Num(); ++ScalarIdx)
1258   Объявляет — int32 RowIdx = 3*OutIndexMap.Num() + ScalarIdx;
1259   Записывает в WeightMatrix(RowIdx, RowIdx) значение Settings.PropScalarDamping
1260   Объявляет — int32 OutBoneIdx = ScalarIndexMap[ScalarIdx];
1261   Обновляет WeightMatrix(3*OutBoneIdx+0, 3*OutBoneIdx+0) операцией += с Settings.PropScalarBoneRegularization-Settings.MultiBoneRegularization
1262   Обновляет WeightMatrix(3*OutBoneIdx+1, 3*OutBoneIdx+1) операцией += с Settings.PropScalarBoneRegularization-Settings.MultiBoneRegularization
1263   Обновляет WeightMatrix(3*OutBoneIdx+2, 3*OutBoneIdx+2) операцией += с Settings.PropScalarBoneRegularization-Settings.MultiBoneRegularization
1264   Объявляет — int32 EffectIdx = OutIndexMap[OutBoneIdx];
1265   Объявляет — TArray<int32>& EffectIndices = CacheSourceBodyEffectVertIdx[EffectIdx];
1266   Объявляет — FVector ScalarOffsetLoc = FVector::ZeroVector;
1268   Объявляет — int32 CachePropIdx = CachePinSourcePropBones.Find(ScalarBoneNames[ScalarIdx]);
1269   Объявляет — double PropScalar = CachePinBoneData[CachePropId2PinBoneDataId[CachePropIdx]].PropScalar;
1271   Перебор — for (int Index : EffectIndices)
1273     Объявляет — const FRelativeIKFrameBoneConstraint& BoneConstraint = FrameBoneConstraints[Index];
1274     Если (FMath::IsNearlyZero(BoneConstraint.Weight))
1276       Переходит к следующей итерации — continue;
1278     Объявляет — int IndexOpp;
1279     Если (Index%2==0)
1281       Записывает в IndexOpp значение Index + 1
1283     Иначе
1285       Записывает в IndexOpp значение Index - 1
1287     Объявляет — const FRelativeIKFrameBoneConstraint& BoneConstraintOpp = FrameBoneConstraints[IndexOpp];
1289     Объявляет — FName EffectBone = CachePairEffectBoneNames[Index];
1290     Объявляет — int32 OutWeightIdx = OutBoneNames.Find(EffectBone);
1291     Объявляет — int32 OutScaleIdx = ScalarBoneNames.Find(EffectBone);
1293     Объявляет — FVector ContactOffset = FVector::ZeroVector;
1294     Если (!FMath::IsNearlyZero(PropScalar))
1296       Записывает в ContactOffset значение BoneConstraint.ContactOffset/PropScalar
1299     Если (BoneConstraint.ConstraintType == ERelativeIKFrameBoneConstraintType::XYZ)
1302       Обновляет WeightMatrix(RowIdx, RowIdx) операцией += с BoneConstraint.Weight * ContactOffset.X * ContactOffset.X
1303       Обновляет WeightMatrix(RowIdx, 3*OutBoneIdx+0) операцией += с BoneConstraint.Weight * ContactOffset.X
1304       Обновляет WeightMatrix(RowIdx, RowIdx) операцией += с BoneConstraint.Weight * ContactOffset.Y * ContactOffset.Y
1305       Обновляет WeightMatrix(RowIdx, 3*OutBoneIdx+1) операцией += с BoneConstraint.Weight * ContactOffset.Y
1306       Обновляет WeightMatrix(RowIdx, RowIdx) операцией += с BoneConstraint.Weight * ContactOffset.Z * ContactOffset.Z
1307       Обновляет WeightMatrix(RowIdx, 3*OutBoneIdx+2) операцией += с BoneConstraint.Weight * ContactOffset.Z
1308       Если (OutWeightIdx != INDEX_NONE)
1310         Обновляет WeightMatrix(RowIdx, 3*OutWeightIdx+0) операцией -= с BoneConstraint.Weight * ContactOffset.X
1311         Обновляет WeightMatrix(RowIdx, 3*OutWeightIdx+1) операцией -= с BoneConstraint.Weight * ContactOffset.Y
1312         Обновляет WeightMatrix(RowIdx, 3*OutWeightIdx+2) операцией -= с BoneConstraint.Weight * ContactOffset.Z
1314       Если (OutScaleIdx != INDEX_NONE)
1316         Объявляет — int32 OutCachePropIdx = CachePinSourcePropBones.Find(ScalarBoneNames[OutScaleIdx]);
1317         Объявляет — double OutPropScalar = CachePinBoneData[CachePropId2PinBoneDataId[OutCachePropIdx]].PropScalar;
1318         Записывает в OutScaleIdx значение 3*OutIndexMap.Num() + OutScaleIdx
1319         Если (!FMath::IsNearlyZero(OutPropScalar))
1321           Обновляет WeightMatrix(RowIdx, OutScaleIdx) операцией -= с 0.5*BoneConstraint.Weight * ContactOffset.X * BoneConstraintOpp.ContactOffset.X/OutPropScalar
1322           Обновляет WeightMatrix(RowIdx, OutScaleIdx) операцией -= с 0.5*BoneConstraint.Weight * ContactOffset.Y * BoneConstraintOpp.ContactOffset.Y/OutPropScalar
1323           Обновляет WeightMatrix(RowIdx, OutScaleIdx) операцией -= с 0.5*BoneConstraint.Weight * ContactOffset.Z * BoneConstraintOpp.ContactOffset.Z/OutPropScalar
1327     Иначе
1327       Если (BoneConstraint.ConstraintType == ERelativeIKFrameBoneConstraintType::Z)
1329         Обновляет WeightMatrix(RowIdx, RowIdx) операцией += с BoneConstraint.Weight * ContactOffset.Z * ContactOffset.Z
1330         Обновляет WeightMatrix(RowIdx, 3*OutBoneIdx+2) операцией += с BoneConstraint.Weight * ContactOffset.Z
1331         Если (OutWeightIdx != INDEX_NONE)
1333           Обновляет WeightMatrix(RowIdx, 3*OutWeightIdx+2) операцией -= с BoneConstraint.Weight * ContactOffset.Z
1335         Если (OutScaleIdx != INDEX_NONE)
1337           Объявляет — int32 OutCachePropIdx = CachePinSourcePropBones.Find(ScalarBoneNames[OutScaleIdx]);
1338           Объявляет — double OutPropScalar = CachePinBoneData[CachePropId2PinBoneDataId[OutCachePropIdx]].PropScalar;
1339           Записывает в OutScaleIdx значение 3*OutIndexMap.Num() + OutScaleIdx
1340           Если (!FMath::IsNearlyZero(OutPropScalar))
1342             Обновляет WeightMatrix(RowIdx, OutScaleIdx) операцией -= с 0.5*BoneConstraint.Weight * ContactOffset.Z * BoneConstraintOpp.ContactOffset.Z/OutPropScalar
1347     Обновляет ScalarOffsetLoc операцией += с BoneConstraint.Weight * BoneConstraint.Offset * ContactOffset
1350   Обновляет OffsetMatrix(RowIdx) операцией += с ScalarOffsetLoc.X + ScalarOffsetLoc.Y + ScalarOffsetLoc.Z + Settings.PropScalarDamping*(Settings.PinPropBones[CachePropId2PinTargetPropSettingId[CachePropIdx]].PropScalar-PropScalar)
1353 Записывает в WeightMatrix значение WeightMatrix.selfadjointView<Eigen::Lower>()
1355 Объявляет — Eigen::MatrixXd SolvedOffset(3*OutIndexMap.Num() + ScalarIndexMap.Num(), 1);
1356 Объявляет — Eigen::LLT<Eigen::MatrixXd> MatrixSolver = WeightMatrix.llt();
1357 Записывает в SolvedOffset значение MatrixSolver.solve(OffsetMatrix)
1359 Цикл — for (int32 ScalarIdx = 0; ScalarIdx < ScalarIndexMap.Num(); ++ScalarIdx)
1361   Объявляет — int32 RowIdx = 3*OutIndexMap.Num() + ScalarIdx;
1362   Объявляет — int32 OutBoneIdx = ScalarIndexMap[ScalarIdx];
1363   Объявляет — int32 EffectIdx = OutIndexMap[OutBoneIdx];
1364   Если (FMath::IsNearlyZero(WeightMatrix(RowIdx, RowIdx)))
1366     Переходит к следующей итерации — continue;
1369   Объявляет — FName SourceBoneName = CacheSourceEffectBones[EffectIdx];
1370   Объявляет — FName TargetBoneName = ApplyBodyMap(SourceBoneName);
1371   Если (!CacheTargetSkelIndices.Contains(TargetBoneName))
1373     Переходит к следующей итерации — continue;
1376   Объявляет — int32 CachePropIdx = CachePinSourcePropBones.Find(SourceBoneName);
1377   Если (CachePropIdx == INDEX_NONE || CachePropId2PinBoneDataId[CachePropIdx] == INDEX_NONE)
1379     Переходит к следующей итерации — continue;
1382   Объявляет — double &PropScalar = CachePinBoneData[CachePropId2PinBoneDataId[CachePropIdx]].PropScalar;
1383   Если (Settings.bDebugDraw && Settings.bDryRun)
1385     Записывает в PropScalar значение Settings.PinPropBones[CachePropId2PinTargetPropSettingId[CachePropIdx]].PropScalar
1386     Переходит к следующей итерации — continue;
1389   Обновляет PropScalar операцией += с FMath::Clamp(SolvedOffset(RowIdx),-Settings.PropScalarLearningRate*PropScalar, Settings.PropScalarLearningRate*PropScalar)
1390   Записывает в PropScalar значение FMath::Clamp(PropScalar, Settings.PinPropBones[CachePropId2PinTargetPropSettingId[CachePropIdx]].PropScalar*(1-Settings.PropScalarRange), Settings.PinPropBones[CachePropId2PinTargetPropSettingId[CachePropIdx]].PropScalar*(1+Settings.PropScalarRange))
1392   Вызывает CachePinTargetPropTransforms[CachePropIdx].SetScale3D(FVector(PropScalar))
1394   Вызывает WeightMatrix.row(RowIdx).setZero()
1395   Вызывает WeightMatrix.col(RowIdx).setZero()
1396   Записывает в WeightMatrix(RowIdx,RowIdx) значение 1.0
1397   Записывает в OffsetMatrix(RowIdx) значение PropScalar-1
1401 Записывает в MatrixSolver значение WeightMatrix.llt()
1402 Записывает в SolvedOffset значение MatrixSolver.solve(OffsetMatrix)
1404 Цикл — for (int32 RowIdx = 0; RowIdx < OutIndexMap.Num(); ++RowIdx)
1406   Объявляет — int32 EffectIdx = OutIndexMap[RowIdx];
1407   Объявляет — FVector TotalWeight = FVector{WeightMatrix(3*RowIdx+0, 3*RowIdx+0), WeightMatrix(3*RowIdx+1, 3*RowIdx+1), WeightMatrix(3*RowIdx+2, 3*RowIdx+2)};
1408   Если (FMath::IsNearlyZero(TotalWeight.GetMax()))
1410     Переходит к следующей итерации — continue;
1413   Объявляет — FName SourceBoneName = CacheSourceEffectBones[EffectIdx];
1414   Объявляет — FName TargetBoneName = ApplyBodyMap(SourceBoneName);
1415   Если (!CacheTargetSkelIndices.Contains(TargetBoneName))
1417     Переходит к следующей итерации — continue;
1420   Объявляет — FVector TargetOffset{ (!FMath::IsNearlyZero(TotalWeight.X)) ? SolvedOffset(3*RowIdx+0) : 0.0, (!FMath::IsNearlyZero(TotalWeight.Y)) ? SolvedOffset(3*RowIdx+1) : 0.0, (!FMath::IsNearlyZero(TotalWeight.Z)) ? SolvedOffset(3*RowIdx+2) : 0.0 };
1426   Объявляет — int32 TargetBoneIdx = CacheTargetSkelIndices[TargetBoneName];
1427   Объявляет — const FTransform& TargetBonePose = TargetPose[TargetBoneIdx];
1429   Вызывает UpdateTargetIKGoal(OutIKGoals, TargetBoneName, TotalWeight, TargetOffset, TargetBonePose)
1430   Вызывает UpdatePropPinTransform(SourceBoneName, TotalWeight, TargetOffset, TargetBonePose)
```

<a id="sym-214141"></a>

## FIKRetargetRelativeIKOp::ApplyIntersectPushOut

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 1434 · function

```
void FIKRetargetRelativeIKOp::ApplyIntersectPushOut(TArray<FIKRigGoal> & OutIKGoals,const TArray<FTransform> & TargetPose,FDebugRelativeIKDrawInfo & DebugInfo)
```

AST · строки 1434–1738

```
1439 Объявляет — const UPhysicsAsset* TargetIntersectPhysicsAsset = TargetIntersectOpPhysicsAsset;
1440 Объявляет — TArray<int32> IKGoalMap;
1441 Объявляет — TArray<FName> IKGoalSourceNames;
1442 Объявляет — TArray<int32> IKGoalCollisionIdx;
1443 Вызывает IKGoalMap.Reserve(CacheSourceBodyEffectVertIdx.Num())
1444 Вызывает IKGoalSourceNames.Reserve(CacheSourceBodyEffectVertIdx.Num())
1445 Вызывает IKGoalCollisionIdx.Reserve(CacheSourceBodyEffectVertIdx.Num())
1446 Цикл — for (int EffectIdx = 0; EffectIdx < CacheSourceBodyEffectVertIdx.Num(); ++EffectIdx)
1448   Объявляет — TArray<int32>& EffectIndices = CacheSourceBodyEffectVertIdx[EffectIdx];
1449   Если (EffectIndices.IsEmpty())
1451     Переходит к следующей итерации — continue;
1454   Объявляет — FName SourceBoneName = CacheSourceEffectBones[EffectIdx];
1455   Объявляет — FName TargetBoneName = ApplyBodyMap(SourceBoneName);
1456   Если (!CacheTargetSkelIndices.Contains(TargetBoneName))
1458     Переходит к следующей итерации — continue;
1461   Объявляет — FIKRigGoal* IKGoal = OutIKGoals.FindByPredicate([TargetBoneName](const FIKRigGoal& Other){return Other.BoneName == TargetBoneName;});
1462   Если (IKGoal)
1464     Объявляет — int32 CheckCollisionIdx = TargetIntersectPhysicsAsset->FindBodyIndex(IKGoal->BoneName);
1465     Если (CheckCollisionIdx == INDEX_NONE)
1467       Переходит к следующей итерации — continue;
1469     Вызывает IKGoalMap.Add(EffectIdx)
1470     Вызывает IKGoalSourceNames.Add(SourceBoneName)
1471     Вызывает IKGoalCollisionIdx.Add(CheckCollisionIdx)
1472     Переходит к следующей итерации — continue;
1475   Объявляет — int32 PinPropIdx = CachePinSourcePropBones.Find(SourceBoneName);
1476   Если (PinPropIdx != INDEX_NONE && CachePropId2PinBoneDataId[PinPropIdx] != INDEX_NONE)
1478     Вызывает IKGoalMap.Add(EffectIdx)
1479     Вызывает IKGoalSourceNames.Add(SourceBoneName)
1480     Вызывает IKGoalCollisionIdx.Add(INDEX_NONE)
1481     Переходит к следующей итерации — continue;
1485 Объявляет — TArray<TArray<int32>> GluedBodies;
1486 Объявляет — TArray<FVector> GluedBodyDelta;
1487 Объявляет — TArray<int32> IKGoal2GluedBodyIdx;
1488 Объявляет — TArray<bool> IKGoalVisited;
1489 Объявляет — TArray<int32> DfsStack;
1490 Вызывает DfsStack.Reserve(IKGoalMap.Num())
1491 Вызывает IKGoalVisited.Init(false, IKGoalMap.Num())
1492 Вызывает IKGoal2GluedBodyIdx.Init(INDEX_NONE, IKGoalMap.Num())
1493 Цикл — for (int32 IkGoalIdx0 = 0; IkGoalIdx0 < IKGoalMap.Num(); ++IkGoalIdx0)
1495   Вызывает DfsStack.Push(IkGoalIdx0)
1496   Цикл с условием — while (!DfsStack.IsEmpty())
1498     Объявляет — int32 IkGoalIdx = DfsStack.Pop();
1499     Если (IKGoalVisited[IkGoalIdx])
1501       Переходит к следующей итерации — continue;
1503     Записывает в IKGoalVisited[IkGoalIdx] значение true
1505     Объявляет — int32& GluedBodyIdx = IKGoal2GluedBodyIdx[IkGoalIdx];
1506     Если (GluedBodyIdx == INDEX_NONE)
1508       Вызывает GluedBodies.AddDefaulted()
1509       Записывает в GluedBodyIdx значение GluedBodies.Num() - 1
1511     Объявляет — TArray<int32>& GluedBody = GluedBodies[GluedBodyIdx];
1512     Вызывает GluedBody.Add(IkGoalIdx)
1513     Объявляет — int32 EffectIdx = IKGoalMap[IkGoalIdx];
1514     Объявляет — const TArray<int32>& EffectIndices = CacheSourceBodyEffectVertIdx[EffectIdx];
1515     Перебор — for (int Index : EffectIndices)
1517       Объявляет — const FRelativeIKFrameBoneConstraint& BoneConstraint = FrameBoneConstraints[Index];
1518       Если (FMath::IsNearlyZero(BoneConstraint.Weight))
1520         Переходит к следующей итерации — continue;
1523       Объявляет — FName EffectBone = CachePairEffectBoneNames[Index];
1524       Объявляет — int32 IkGoalIdx2 = IKGoalSourceNames.Find(EffectBone);
1526       Если (IkGoalIdx2 != INDEX_NONE)
1528         Если (BoneConstraint.SourceDist<Settings.GlueThreshold)
1530           Вызывает DfsStack.Push(IkGoalIdx2)
1531           Записывает в IKGoal2GluedBodyIdx[IkGoalIdx2] значение GluedBodyIdx
1538 Вызывает GluedBodyDelta.SetNumZeroed(GluedBodies.Num())
1539 Цикл — for (int32 GlueBodyIdx=0; GlueBodyIdx<GluedBodies.Num(); ++GlueBodyIdx)
1541   Объявляет — const TArray<int32>& GluedBody = GluedBodies[GlueBodyIdx];
1542   Объявляет — FVector& IntersectDelta = GluedBodyDelta[GlueBodyIdx];
1543   Перебор — for (int32 IkGoalIdx: GluedBody)
1545     Объявляет — int32 CollisionProxyIndex = IKGoalCollisionIdx[IkGoalIdx];
1546     Объявляет — FName SourceBoneName = IKGoalSourceNames[IkGoalIdx];
1547     Объявляет — FName TargetBoneName = ApplyBodyMap(SourceBoneName);
1548     Объявляет — int32 TargetBoneIdx = CacheTargetSkelIndices[TargetBoneName];
1549     Объявляет — const FTransform& TargetBonePose = TargetPose[TargetBoneIdx];
1551     Объявляет — FVector UpdateDelta = FVector::ZeroVector;
1552     Если (CollisionProxyIndex == INDEX_NONE)
1554       Объявляет — int32 PinPropIdx = CachePinSourcePropBones.Find(SourceBoneName);
1555       Если (!Settings.PinPropBones[CachePropId2PinBoneDataId[PinPropIdx]].PropSkeletalMeshAsset || !Settings.PinPropBones[CachePropId2PinBoneDataId[PinPropIdx]].PropSkeletalMeshAsset->GetPhysicsAsset())
1557         Переходит к следующей итерации — continue;
1559       Объявляет — FTransform CollisionProxyTfm = CachePinTargetPropTransforms[PinPropIdx];
1560       Вызывает CollisionProxyTfm.SetTranslation(CollisionProxyTfm.GetTranslation()+IntersectDelta)
1561       Объявляет — const UPhysicsAsset* PropPhysicsAsset = Settings.PinPropBones[CachePropId2PinBoneDataId[PinPropIdx]].PropSkeletalMeshAsset->GetPhysicsAsset();
1562       Объявляет — const FTransform PropAttachTransform = OffsetTransformsForSourceBones(SourceBoneName);
1563       Объявляет — const UAnimSequence* PropAnimation = Settings.PinPropBones[CachePropId2PinBoneDataId[PinPropIdx]].PropAnimSequence;
1564       Если (PropAnimation)
1566         Объявляет — float TestPropAnimLength = PropAnimation->GetPlayLength();
1567         Объявляет — float TestPropPlayhead = FMath::Max(FMath::Fmod(AnimSeqPlayHead, TestPropAnimLength), 0.0f);
1568         Если (TestPropPlayhead<0.f)
1570           Переходит к следующей итерации — continue;
1572         Объявляет — TArray<FName> OutPropBones;
1573         Объявляет — TArray<FTransform> OutPropPose;
1574         Вызывает GetAnimSeqFramePose(PropAnimation, TestPropPlayhead, OutPropBones, OutPropPose)
1575         Объявляет — FTransform UpdateTfm = CollisionProxyTfm;
1576         Цикл — for (int32 PropBodyIdx=0; PropBodyIdx<PropPhysicsAsset->SkeletalBodySetups.Num(); ++PropBodyIdx)
1578           Объявляет — const FKAggregateGeom* CollisionProxyAggGeom = &PropPhysicsAsset->SkeletalBodySetups[PropBodyIdx]->AggGeom;
1579           Объявляет — const FName PropBoneName = PropPhysicsAsset->SkeletalBodySetups[PropBodyIdx]->BoneName;
1580           Объявляет — int32 OutPropBonesIdx = OutPropBones.Find(PropBoneName);
1581           Если (OutPropBonesIdx == INDEX_NONE)
1583             Переходит к следующей итерации — continue;
1585           Объявляет — FTransform PropBoneTfm = OutPropPose[OutPropBonesIdx];
1586           Цикл — for (int j = 0; j < Settings.IntersectBodies.Num(); ++j)
1588             Объявляет — FName BodyName = Settings.IntersectBodies[j];
1589             Если (!CacheTargetSkelIndices.Contains(BodyName))
1591               Переходит к следующей итерации — continue;
1593             Объявляет — int32 BodyPoseIdx = CacheTargetSkelIndices[BodyName];
1594             Если (BodyPoseIdx == INDEX_NONE)
1596               Переходит к следующей итерации — continue;
1599             Объявляет — FTransform BodyTfm = TargetPose[BodyPoseIdx];
1600             Объявляет — const FKAggregateGeom* BodyAggGeom = FPhysShapeUtils::FindBodyAggGeom(TargetIntersectPhysicsAsset, BodyName);
1601             Если (!BodyAggGeom)
1603               Переходит к следующей итерации — continue;
1606             Объявляет — FVector DeltaDir = FVector::ZeroVector;
1607             Объявляет — double Dist = FBodyIntersectUtils::CalcIntersectionPairDelta(PropAttachTransform*PropBoneTfm*UpdateTfm, CollisionProxyAggGeom, BodyTfm, BodyAggGeom, DeltaDir);
1608             Если (Dist > 0.0)
1610               Обновляет UpdateDelta операцией += с Dist * DeltaDir
1611               Вызывает UpdateTfm.SetTranslation(CollisionProxyTfm.GetTranslation() + UpdateDelta)
1616       Иначе
1618         Объявляет — FTransform UpdateTfm = CollisionProxyTfm;
1619         Цикл — for (int32 PropBodyIdx=0; PropBodyIdx<PropPhysicsAsset->SkeletalBodySetups.Num(); ++PropBodyIdx)
1621           Объявляет — const FKAggregateGeom* CollisionProxyAggGeom = &PropPhysicsAsset->SkeletalBodySetups[PropBodyIdx]->AggGeom;
1622           Цикл — for (int j = 0; j < Settings.IntersectBodies.Num(); ++j)
1624             Объявляет — FName BodyName = Settings.IntersectBodies[j];
1625             Если (!CacheTargetSkelIndices.Contains(BodyName))
1627               Переходит к следующей итерации — continue;
1629             Объявляет — int32 BodyPoseIdx = CacheTargetSkelIndices[BodyName];
1630             Если (BodyPoseIdx == INDEX_NONE)
1632               Переходит к следующей итерации — continue;
1635             Объявляет — FTransform BodyTfm = TargetPose[BodyPoseIdx];
1636             Объявляет — const FKAggregateGeom* BodyAggGeom = FPhysShapeUtils::FindBodyAggGeom(TargetIntersectPhysicsAsset, BodyName);
1637             Если (!BodyAggGeom)
1639               Переходит к следующей итерации — continue;
1642             Объявляет — FVector DeltaDir = FVector::ZeroVector;
1643             Объявляет — double Dist = FBodyIntersectUtils::CalcIntersectionPairDelta(PropAttachTransform*UpdateTfm, CollisionProxyAggGeom, BodyTfm, BodyAggGeom, DeltaDir);
1644             Если (Dist > 0.0)
1646               Обновляет UpdateDelta операцией += с Dist * DeltaDir
1647               Вызывает UpdateTfm.SetTranslation(CollisionProxyTfm.GetTranslation() + UpdateDelta)
1653     Иначе
1655       Объявляет — FIKRigGoal* IKGoal = OutIKGoals.FindByPredicate([TargetBoneName](const FIKRigGoal& Other){return Other.BoneName == TargetBoneName;});
1656       Объявляет — FVector CompGoalShapeLoc = GoalLocBlendCompSpace(IKGoal, TargetBonePose)+IntersectDelta;
1657       Объявляет — FTransform CollisionProxyTfm = FTransform(TargetBonePose.Rotator(), CompGoalShapeLoc, TargetBonePose.GetScale3D());
1658       Объявляет — const FKAggregateGeom* CollisionProxyAggGeom = FPhysShapeUtils::FindBodyAggGeom(TargetIntersectPhysicsAsset, TargetBoneName);
1660       Объявляет — FTransform UpdateTfm = CollisionProxyTfm;
1661       Цикл — for (int j = 0; j < Settings.IntersectBodies.Num(); ++j)
1663         Объявляет — FName BodyName = Settings.IntersectBodies[j];
1664         Если (!CacheTargetSkelIndices.Contains(BodyName))
1666           Переходит к следующей итерации — continue;
1668         Объявляет — int32 BodyPoseIdx = CacheTargetSkelIndices[BodyName];
1669         Если (BodyPoseIdx == INDEX_NONE)
1671           Переходит к следующей итерации — continue;
1674         Объявляет — int32 BodyPhysIdx = TargetIntersectPhysicsAsset->FindBodyIndex(BodyName);
1675         Если (BodyPhysIdx == INDEX_NONE)
1677           Переходит к следующей итерации — continue;
1681         Если (CollisionProxyIndex != INDEX_NONE && !TargetIntersectPhysicsAsset->IsCollisionEnabled(CollisionProxyIndex, BodyPhysIdx))
1683           Переходит к следующей итерации — continue;
1686         Объявляет — FTransform BodyTfm = TargetPose[BodyPoseIdx];
1687         Объявляет — const FKAggregateGeom* BodyAggGeom = FPhysShapeUtils::FindBodyAggGeom(TargetIntersectPhysicsAsset, BodyName);
1688         Если (!BodyAggGeom)
1690           Переходит к следующей итерации — continue;
1693         Объявляет — FVector DeltaDir = FVector::ZeroVector;
1694         Объявляет — double Dist = FBodyIntersectUtils::CalcIntersectionPairDelta(UpdateTfm, CollisionProxyAggGeom, BodyTfm, BodyAggGeom, DeltaDir);
1695         Если (Dist > 0.0)
1697           Обновляет UpdateDelta операцией += с Dist * DeltaDir
1698           Вызывает UpdateTfm.SetTranslation(CollisionProxyTfm.GetTranslation() + UpdateDelta)
1702     Обновляет IntersectDelta операцией += с UpdateDelta
1706 Объявляет — bool bSetGoals = !Settings.bDebugDraw || !Settings.bDryRun;
1707 Если (bSetGoals)
1709   Цикл — for (int32 GlueBodyIdx=0; GlueBodyIdx<GluedBodies.Num(); ++GlueBodyIdx)
1711     Объявляет — const TArray<int32>& GluedBody = GluedBodies[GlueBodyIdx];
1712     Объявляет — const FVector& IntersectDelta = GluedBodyDelta[GlueBodyIdx]*Settings.IntersectOffsetScale;
1713     Перебор — for (int32 IkGoalIdx: GluedBody)
1715       Объявляет — FName SourceBoneName =IKGoalSourceNames[IkGoalIdx];
1716       Объявляет — FName TargetBoneName = ApplyBodyMap(SourceBoneName);
1717       Объявляет — int32 TargetBoneIdx = CacheTargetSkelIndices[TargetBoneName];
1718       Объявляет — const FTransform& TargetBonePose = TargetPose[TargetBoneIdx];
1719       Объявляет — int32 CollisionProxyIndex = IKGoalCollisionIdx[IkGoalIdx];
1720       Если (CollisionProxyIndex == INDEX_NONE)
1722         Объявляет — int32 PinPropIdx = CachePinSourcePropBones.Find(SourceBoneName);
1723         Вызывает CachePinTargetPropTransforms[PinPropIdx].SetLocation(CachePinTargetPropTransforms[PinPropIdx].GetLocation()+IntersectDelta)
1725       Иначе
1727         Объявляет — FIKRigGoal* IKGoal = OutIKGoals.FindByPredicate([TargetBoneName](const FIKRigGoal& Other){return Other.BoneName == TargetBoneName;});
1728         Объявляет — FVector CompGoalShapeLoc = GoalLocBlendCompSpace(IKGoal, TargetBonePose)+IntersectDelta;
1730         Записывает в IKGoal->bEnabled значение true
1731         Записывает в IKGoal->Position значение CompGoalShapeLoc
1732         Записывает в IKGoal->PositionAlpha значение 1.0
1733         Записывает в IKGoal->PositionSpace значение EIKRigGoalSpace::Component
```

<a id="sym-214142"></a>

## FIKRetargetRelativeIKOp::ApplyIntersectPushOut::__anon77db9bc80202

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 1461 · function

```
FIKRetargetRelativeIKOp::ApplyIntersectPushOut::__anon77db9bc80202(const FIKRigGoal& Other)
```

Лямбда AST · строки 1461–1461

```
1461 Захват лямбды — [TargetBoneName]
1461 Возвращает Other.BoneName == TargetBoneName
```

<a id="sym-214143"></a>

## FIKRetargetRelativeIKOp::ApplyIntersectPushOut::__anon77db9bc80302

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 1655 · function

```
FIKRetargetRelativeIKOp::ApplyIntersectPushOut::__anon77db9bc80302(const FIKRigGoal& Other)
```

Лямбда AST · строки 1655–1655

```
1655 Захват лямбды — [TargetBoneName]
1655 Возвращает Other.BoneName == TargetBoneName
```

<a id="sym-214144"></a>

## FIKRetargetRelativeIKOp::ApplyIntersectPushOut::__anon77db9bc80402

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 1727 · function

```
FIKRetargetRelativeIKOp::ApplyIntersectPushOut::__anon77db9bc80402(const FIKRigGoal& Other)
```

Лямбда AST · строки 1727–1727

```
1727 Захват лямбды — [TargetBoneName]
1727 Возвращает Other.BoneName == TargetBoneName
```

<a id="sym-214145"></a>

## FIKRetargetRelativeIKOp::UpdateTargetIKGoal

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 1740 · function

```
void FIKRetargetRelativeIKOp::UpdateTargetIKGoal(TArray<FIKRigGoal> & OutIKGoals,FName TargetBoneName,const FVector & TargetWeight,const FVector & TargetGoalOffset,const FTransform & InTargetBonePose)
```

AST · строки 1740–1768

```
1747 Объявляет — FIKRigGoal* IKGoal = OutIKGoals.FindByPredicate([TargetBoneName](const FIKRigGoal& Other){return Other.BoneName == TargetBoneName;});
1748 Если (!IKGoal)
1750   Завершает вызов без значения
1754 Объявляет — FVector TargetGoalLoc = InTargetBonePose.GetLocation() + TargetGoalOffset;
1755 Объявляет — FVector GoalAlpha = FVector::Min(FVector::OneVector, TargetWeight*FMath::Clamp(Settings.ContributionSumWeight, 0.0f, 1.0f));
1756 Объявляет — FVector PrevGoal = GoalLocBlendCompSpace(IKGoal, InTargetBonePose);
1757 Объявляет — FVector BlendGoal = FMath::Lerp(PrevGoal, TargetGoalLoc, GoalAlpha);
1760 Объявляет — bool bSetGoals = !Settings.bDebugDraw || !Settings.bDryRun;
1761 Если (bSetGoals)
1763   Записывает в IKGoal->bEnabled значение true
1764   Записывает в IKGoal->Position значение BlendGoal
1765   Записывает в IKGoal->PositionAlpha значение 1.0
1766   Записывает в IKGoal->PositionSpace значение EIKRigGoalSpace::Component
```

<a id="sym-214146"></a>

## FIKRetargetRelativeIKOp::UpdateTargetIKGoal::__anon77db9bc80502

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 1747 · function

```
FIKRetargetRelativeIKOp::UpdateTargetIKGoal::__anon77db9bc80502(const FIKRigGoal& Other)
```

Лямбда AST · строки 1747–1747

```
1747 Захват лямбды — [TargetBoneName]
1747 Возвращает Other.BoneName == TargetBoneName
```

<a id="sym-214147"></a>

## FIKRetargetRelativeIKOp::UpdatePropPinTransform

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 1771 · function

```
void FIKRetargetRelativeIKOp::UpdatePropPinTransform(FName SourceBoneName,const FVector & TargetWeight,const FVector & TargetPropOffset,const FTransform & InTargetBonePose)
```

AST · строки 1771–1791

```
1778 Если (Settings.bDebugDraw && Settings.bDryRun)
1780   Завершает вызов без значения
1783 Объявляет — int32 PinPropIdx = CachePinSourcePropBones.Find(SourceBoneName);
1784 Если (PinPropIdx == INDEX_NONE)
1786   Завершает вызов без значения
1789 Объявляет — FVector BlendAlpha = FVector::Min(FVector::OneVector, TargetWeight*FMath::Clamp(Settings.ContributionSumWeight, 0.0, 1.0)) * (1.0-Settings.BlendPinsToSource);
1790 Вызывает CachePinTargetPropTransforms[PinPropIdx].SetLocation(InTargetBonePose.GetLocation() + BlendAlpha*TargetPropOffset)
```

<a id="sym-214148"></a>

## FIKRetargetRelativeIKOp::ComputeTargetWeightedOffset

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 1793 · function

```
FVector FIKRetargetRelativeIKOp::ComputeTargetWeightedOffset(FVector & OutTargetOffset,const TArray<int32> & EffectIndices,const FVector & BoneLoc,FDebugRelativeIKDrawInfo & DebugInfo,TArray<FDebugRelativeTargetPairSpace> & DebugPairSpaces)
```

AST · строки 1793–1856

```
1800 Объявляет — FVector TotalWeight = FVector::ZeroVector;
1801 Записывает в OutTargetOffset значение FVector::ZeroVector
1803 Ветка препроцессора — #if WITH_EDITOR
1804   Если (Settings.bDebugDraw)
1806     Вызывает DebugInfo.TargetGoals.AddDefaulted()
1807     Записывает в DebugInfo.TargetGoals.Last().Goal значение FVector::ZeroVector
1811 Перебор — for (int Index : EffectIndices)
1813   Объявляет — const FRelativeIKFrameBoneConstraint& BoneConstraint = FrameBoneConstraints[Index];
1814   Если (FMath::IsNearlyZero(BoneConstraint.Weight))
1816     Переходит к следующей итерации — continue;
1819   Объявляет — FVector TargetOffset = BoneConstraint.Offset;
1820   Объявляет — FVector TargetWeight = FVector(BoneConstraint.Weight);
1821   Если (BoneConstraint.ConstraintType == ERelativeIKFrameBoneConstraintType::Z)
1823     Записывает в TargetWeight значение {0,0,BoneConstraint.Weight}
1826   Обновляет OutTargetOffset операцией += с TargetWeight * TargetOffset
1827   Обновляет TotalWeight операцией += с TargetWeight
1829   Ветка препроцессора — #if WITH_EDITOR
1830     Если (Settings.bDebugDraw)
1833       Объявляет — FVector BoneTarget = TargetOffset + BoneLoc;
1834       Вызывает DebugInfo.TargetGoals.Last().PairTargets.Add(BoneTarget)
1835       Вызывает DebugInfo.PairRetargetInfo.Emplace(DebugPairSpaces[Index])
1840 Объявляет — FVector InvWeight = { (FMath::IsNearlyZero(TotalWeight.X) ? 0.0 : 1.0 / TotalWeight.X), (FMath::IsNearlyZero(TotalWeight.Y) ? 0.0 : 1.0 / TotalWeight.Y), (FMath::IsNearlyZero(TotalWeight.Z) ? 0.0 : 1.0 / TotalWeight.Z), };
1846 Обновляет OutTargetOffset операцией *= с InvWeight
1848 Ветка препроцессора — #if WITH_EDITOR
1849   Если (Settings.bDebugDraw)
1851     Записывает в DebugInfo.TargetGoals.Last().Goal значение OutTargetOffset + BoneLoc
1855 Возвращает TotalWeight
```

<a id="sym-214149"></a>

## FIKRetargetRelativeIKOp::ComputeWeightMatrixRow

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 1859 · function

```
void FIKRetargetRelativeIKOp::ComputeWeightMatrixRow(Eigen::MatrixXd & WeightMatrix,int32 RowIdx,const TArray<FName> & OutBones,const TArray<int32> & EffectIndices)
```

AST · строки 1859–1882

```
1865 Перебор — for (int Index : EffectIndices)
1867   Объявляет — const FRelativeIKFrameBoneConstraint& BoneConstraint = FrameBoneConstraints[Index];
1868   Если (FMath::IsNearlyZero(BoneConstraint.Weight) || BoneConstraint.ConstraintType != ERelativeIKFrameBoneConstraintType::XYZ)
1870     Переходит к следующей итерации — continue;
1873   Объявляет — FName EffectBone = CachePairEffectBoneNames[Index];
1874   Объявляет — int32 OutWeightIdx = OutBones.Find(EffectBone);
1875   Если (OutWeightIdx == INDEX_NONE)
1877     Переходит к следующей итерации — continue;
1880   Записывает в WeightMatrix(RowIdx, OutWeightIdx) значение -BoneConstraint.Weight
```

<a id="sym-214150"></a>

## FIKRetargetRelativeIKOp::ComputeTargetWeightedOffsetRow

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 1884 · function

```
FVector FIKRetargetRelativeIKOp::ComputeTargetWeightedOffsetRow(Eigen::MatrixXd & OffsetMatrix,int32 RowIdx,const TArray<FName> & OutBones,const TArray<int32> & EffectIndices,const FVector & BoneLoc,FDebugRelativeIKDrawInfo & DebugInfo,TArray<FDebugRelativeTargetPairSpace> & DebugPairSpaces)
```

AST · строки 1884–1956

```
1893 Объявляет — FVector TotalWeight = FVector::ZeroVector;
1894 Объявляет — FVector OffsetLoc = FVector::ZeroVector;
1896 Ветка препроцессора — #if WITH_EDITOR
1897   Объявляет — FVector PresolveTarget = FVector::ZeroVector;
1899   Если (Settings.bDebugDraw)
1901     Вызывает DebugInfo.TargetGoals.AddDefaulted()
1902     Записывает в DebugInfo.TargetGoals.Last().Goal значение FVector::ZeroVector
1906 Перебор — for (int Index : EffectIndices)
1908   Объявляет — const FRelativeIKFrameBoneConstraint& BoneConstraint = FrameBoneConstraints[Index];
1909   Если (FMath::IsNearlyZero(BoneConstraint.Weight))
1911     Переходит к следующей итерации — continue;
1914   Объявляет — FVector TargetOffset = BoneConstraint.Offset;
1915   Объявляет — FVector TargetWeight = FVector(BoneConstraint.Weight);
1916   Если (BoneConstraint.ConstraintType == ERelativeIKFrameBoneConstraintType::Z)
1918     Записывает в TargetWeight значение {0,0,BoneConstraint.Weight}
1921   Обновляет OffsetLoc операцией += с FrameBoneConstraints[Index].Weight * TargetOffset
1922   Обновляет TotalWeight операцией += с TargetWeight
1924   Ветка препроцессора — #if WITH_EDITOR
1925     Если (Settings.bDebugDraw)
1928       Объявляет — FVector PresolveBoneTarget = TargetOffset + BoneLoc;
1929       Обновляет PresolveTarget операцией += с BoneConstraint.Weight * PresolveBoneTarget
1931       Вызывает DebugInfo.TargetGoals.Last().PairTargets.Add(PresolveBoneTarget)
1932       Вызывает DebugInfo.PairRetargetInfo.Emplace(DebugPairSpaces[Index])
1938 Записывает в OffsetMatrix(RowIdx,0) значение OffsetLoc.X
1939 Записывает в OffsetMatrix(RowIdx,1) значение OffsetLoc.Y
1940 Записывает в OffsetMatrix(RowIdx,2) значение OffsetLoc.Z
1942 Ветка препроцессора — #if WITH_EDITOR
1943   Если (Settings.bDebugDraw)
1945     Объявляет — FVector InvWeight = { (FMath::IsNearlyZero(TotalWeight.X) ? 0.0 : 1.0 / TotalWeight.X), (FMath::IsNearlyZero(TotalWeight.Y) ? 0.0 : 1.0 / TotalWeight.Y), (FMath::IsNearlyZero(TotalWeight.Z) ? 0.0 : 1.0 / TotalWeight.Z), };
1951     Записывает в DebugInfo.TargetGoals.Last().Goal значение PresolveTarget * InvWeight
1955 Возвращает TotalWeight
```

<a id="sym-214151"></a>

## FIKRetargetRelativeIKOp::ApplyBodyMap

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 1960 · function

```
FName FIKRetargetRelativeIKOp::ApplyBodyMap(FName BodyName) const
```

AST · строки 1960–1968

```
1962 Если (Settings.BodyMapping.IsEmpty() || !Settings.BodyMapping.Contains(BodyName))
1964   Возвращает BodyName
1967 Возвращает Settings.BodyMapping[BodyName]
```

<a id="sym-214152"></a>

## FIKRetargetRelativeIKOp::HasBoneDelta

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 1970 · function

```
bool FIKRetargetRelativeIKOp::HasBoneDelta(FName TargetBoneName) const
```

Возвращает результат CacheMapBoneSourceTargetTfm.Contains с аргументами TargetBoneName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1970–1973

```
1972 Возвращает CacheMapBoneSourceTargetTfm.Contains(TargetBoneName)
```

<a id="sym-214153"></a>

## FIKRetargetRelativeIKOp::GetTargetBoneDelta

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 1975 · function

```
const FTransform & FIKRetargetRelativeIKOp::GetTargetBoneDelta(FName TargetBoneName) const
```

Границы Ctags · строки 1975–1982

```
1977 Если (!CacheMapBoneSourceTargetTfm.Contains(TargetBoneName))
1979   Возвращает FTransform::Identity
1981 Возвращает CacheMapBoneSourceTargetTfm[TargetBoneName]
```

<a id="sym-214154"></a>

## FIKRetargetRelativeIKOp::OffsetTransformsForSourceBones

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 1984 · function

```
const FTransform & FIKRetargetRelativeIKOp::OffsetTransformsForSourceBones(FName SourceBoneName) const
```

Границы Ctags · строки 1984–1997

```
1986 Если (CachedNotifyInfo && CachedNotifyInfo->OffsetTransformsForBones.Contains(SourceBoneName))
1988   Возвращает CachedNotifyInfo->OffsetTransformsForBones[SourceBoneName]
1991 Если (CachedPropNotifyInfo && CachedPropNotifyInfo->OffsetTransformsForBones.Contains(SourceBoneName))
1993   Возвращает CachedPropNotifyInfo->OffsetTransformsForBones[SourceBoneName]
1996 Возвращает FTransform::Identity
```

<a id="sym-214155"></a>

## FIKRetargetRelativeIKOp::ComputeSourceBodyTransform

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 1999 · function

```
void FIKRetargetRelativeIKOp::ComputeSourceBodyTransform(FBodyTransform & OutTransform,FName SourceBoneName,const FTransform & GlobalTfm,double SourceScale) const
```

AST · строки 1999–2009

```
2001 Объявляет — FTransform BoneOffsetTfm = OffsetTransformsForSourceBones(SourceBoneName);
2002 Объявляет — FQuat BodyRot = BoneOffsetTfm.GetRotation();
2003 Объявляет — FVector BodyTrans = BoneOffsetTfm.GetTranslation() * SourceScale;
2004 Объявляет — FVector BodyScale = BoneOffsetTfm.GetScale3D() * SourceScale;
2006 Записывает в OutTransform.BoneToBody значение FTransform(BodyRot.Inverse())
2007 Записывает в OutTransform.BodyScale значение BodyScale
2008 Записывает в OutTransform.BodyToGlobal значение FTransform(BodyRot, BodyTrans) * GlobalTfm
```

<a id="sym-214156"></a>

## FIKRetargetRelativeIKOp::ComputeTargetBodyTransform

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 2011 · function

```
void FIKRetargetRelativeIKOp::ComputeTargetBodyTransform(FBodyTransform & OutTransform,FName SourceBoneName,const FTransform & GlobalTfm) const
```

AST · строки 2011–2023

```
2013 Объявляет — FName TargetBoneName = ApplyBodyMap(SourceBoneName);
2015 Объявляет — FQuat BodyRot = GetBodyRotation(TargetRelativeIKPhysicsAsset, TargetBoneName);
2016 Объявляет — FVector BodyTrans = GetBodyTranslation(TargetRelativeIKPhysicsAsset, TargetBoneName);
2018 Объявляет — FVector BodyScale = GetBodyOrientedScale(TargetRelativeIKPhysicsAsset, TargetBoneName);
2020 Записывает в OutTransform.BoneToBody значение GetTargetBoneDelta(TargetBoneName) * FTransform(BodyRot.Inverse())
2021 Записывает в OutTransform.BodyScale значение BodyScale
2022 Записывает в OutTransform.BodyToGlobal значение FTransform(BodyRot, BodyTrans) * GlobalTfm
```

<a id="sym-214157"></a>

## FIKRetargetRelativeIKOp::ApplyBodyTransform

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 2025 · function

```
FVector FIKRetargetRelativeIKOp::ApplyBodyTransform(const FBodyTransform & Transform,const FVector & LocalPos)
```

AST · строки 2025–2032

```
2027 Объявляет — const FTransform& BodyLocalTfm = Transform.BoneToBody;
2028 Объявляет — const FVector& LocalScale = Transform.BodyScale;
2029 Объявляет — const FTransform& GlobalTfm = Transform.BodyToGlobal;
2031 Возвращает GlobalTfm.TransformPosition(BodyLocalTfm.TransformPositionNoScale(LocalPos) * LocalScale)
```

<a id="sym-214158"></a>

## FIKRetargetRelativeIKOp::InverseBodyTransform

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 2034 · function

```
FVector FIKRetargetRelativeIKOp::InverseBodyTransform(const FBodyTransform & Transform,const FVector & GlobalPos)
```

AST · строки 2034–2041

```
2036 Объявляет — const FTransform& BodyLocalTfm = Transform.BoneToBody;
2037 Объявляет — const FVector& LocalScale = Transform.BodyScale;
2038 Объявляет — const FTransform& GlobalTfm = Transform.BodyToGlobal;
2040 Возвращает BodyLocalTfm.InverseTransformPositionNoScale(GlobalTfm.InverseTransformPosition(GlobalPos) / LocalScale)
```

<a id="sym-214159"></a>

## FIKRetargetRelativeIKOp::UpdateCacheChainInfo

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 2044 · function

```
void FIKRetargetRelativeIKOp::UpdateCacheChainInfo(const TArray<FTransform> & TargetPose,FName BoneName)
```

AST · строки 2044–2065

```
2046 Если (!CacheBoneChains.Contains(BoneName))
2048   Завершает вызов без значения
2051 Если (CacheChainLengthMap.Contains(BoneName))
2053   Завершает вызов без значения
2056 Объявляет — TArray<FTransform> ChainTransforms;
2057 Вызывает ChainTransforms.Reserve(CacheBoneChains[BoneName]->BoneIndices.Num())
2058 Перебор — for (int32 BoneIdx : CacheBoneChains[BoneName]->BoneIndices)
2060   Вызывает ChainTransforms.Add(TargetPose[BoneIdx])
2063 Вызывает CacheChainLengthMap.Emplace(BoneName, CacheBoneChains[BoneName]->GetChainLength(ChainTransforms))
2064 Вызывает CacheChainStartMap.Emplace(BoneName, TargetPose[CacheBoneChains[BoneName]->BoneIndices[0]].GetTranslation())
```

<a id="sym-214160"></a>

## FIKRetargetRelativeIKOp::ApplyTemporalSmoothing

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 2067 · function

```
TConstArrayView<FVector3f> FIKRetargetRelativeIKOp::ApplyTemporalSmoothing(float Time,float SampleRate,int32 NumSamples,int32 NumBodies,const TArray<FVector3f> & PairLocalVerts)
```

AST · строки 2067–2114

```
2069 Если (NumSamples <= 0)
2071   Возвращает {}
2074 Объявляет — int32 SampleIdx = FMath::Clamp(static_cast<int32>(Time * SampleRate), 0, NumSamples-1);
2077 Объявляет — const int32 MinSmoothIdx = FMath::Max(SampleIdx - Settings.TemporalSmoothingRadius, 0);
2078 Объявляет — const int32 MaxSmoothIdx = FMath::Min(SampleIdx + Settings.TemporalSmoothingRadius,NumSamples-1) ;
2080 Если (Settings.TemporalSmoothingRadius <= 0)
2082   Объявляет — int32 SampleIdx2 = FMath::Clamp(SampleIdx+1, 0, NumSamples-1);
2083   Если (SampleIdx == SampleIdx2)
2085     Возвращает {PairLocalVerts.GetData() + NumBodies * SampleIdx, NumBodies}
2088   Объявляет — float lambda = static_cast<float>(SampleIdx2) - Time * SampleRate;
2089   Вызывает SmoothedPoints.SetNumUninitialized(NumBodies)
2090   Цикл — for (int BodyIdx = 0; BodyIdx < NumBodies; ++BodyIdx)
2092     Записывает в SmoothedPoints[BodyIdx] значение lambda * PairLocalVerts[NumBodies * SampleIdx + BodyIdx] + (1.f-lambda) * PairLocalVerts[NumBodies * SampleIdx2 + BodyIdx]
2094   Возвращает SmoothedPoints
2097 Вызывает SmoothedPoints.SetNumUninitialized(NumBodies)
2098 Цикл — for (int BodyIdx = 0; BodyIdx < NumBodies; ++BodyIdx)
2100   Записывает в SmoothedPoints[BodyIdx] значение FVector3f::Zero()
2101   Объявляет — float SumWeight = 0.0f;
2102   Цикл — for (int32 FrameIdx = MinSmoothIdx; FrameIdx <= MaxSmoothIdx; ++FrameIdx)
2105     Объявляет — const float Sigma = 0.25f * static_cast<float>(Settings.TemporalSmoothingRadius);
2106     Объявляет — const float SmoothDist = static_cast<float>(FrameIdx) - Time * SampleRate;
2107     Объявляет — const float SmoothWeight = FMath::Exp(-0.5f*(SmoothDist*SmoothDist) / (Sigma*Sigma));
2108     Обновляет SmoothedPoints[BodyIdx] операцией += с SmoothWeight * PairLocalVerts[NumBodies * FrameIdx + BodyIdx]
2109     Обновляет SumWeight операцией += с SmoothWeight
2111   Обновляет SmoothedPoints[BodyIdx] операцией /= с SumWeight
2113 Возвращает SmoothedPoints
```

<a id="sym-214161"></a>

## FIKRetargetRelativeIKOp::ComputeFeasibilityRange

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 2116 · function

```
void FIKRetargetRelativeIKOp::ComputeFeasibilityRange(FDoubleInterval & OutFeasibleRange,FName BoneName,const FVector & BoneLoc,const FVector & TargetOffsetVec)
```

AST · строки 2116–2145

```
2118 Записывает в OutFeasibleRange значение {0.0, 1.0}
2119 Если (!CacheChainLengthMap.Contains(BoneName))
2121   Завершает вызов без значения
2124 Объявляет — FVector ChainRootLoc = CacheChainStartMap[BoneName];
2125 Объявляет — double CheckRadius = FMath::Max(CacheChainLengthMap[BoneName] + Settings.FeasibilityLengthBias, 0.0);
2127 Объявляет — FVector StartBoneLoc = BoneLoc;
2128 Объявляет — FVector EndBoneLoc = BoneLoc + TargetOffsetVec;
2130 Объявляет — double ChainDistStart = FVector::Distance(StartBoneLoc, ChainRootLoc);
2131 Объявляет — double ChainDistEnd = FVector::Distance(EndBoneLoc, ChainRootLoc);
2133 Объявляет — FDoubleInterval IntersectRange;
2134 Если (FMath::Max(ChainDistStart, ChainDistEnd) <= CheckRadius)
2137   Записывает в OutFeasibleRange значение {0.0,1.0}
2138   Завершает вызов без значения
2143 Вызывает CalcLineSphereIntersect(IntersectRange, ChainRootLoc, CheckRadius, StartBoneLoc, EndBoneLoc)
2144 Записывает в OutFeasibleRange значение {FMath::Clamp(IntersectRange.Min, 0.0,1.0), FMath::Clamp(IntersectRange.Max, 0.0,1.0)}
```

<a id="sym-214162"></a>

## FIKRetargetRelativeIKOp::CalcLineSphereIntersect

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 2147 · function

```
bool FIKRetargetRelativeIKOp::CalcLineSphereIntersect(FDoubleInterval & OutRange,const FVector & Center,double Radius,const FVector & StartPoint,const FVector & EndPoint)
```

AST · строки 2147–2177

```
2151 Объявляет — FVector LineVec = EndPoint - StartPoint;
2152 Объявляет — FVector LocPt = StartPoint - Center;
2154 Объявляет — double a = LineVec.SquaredLength();
2155 Объявляет — double b = FVector::DotProduct(LineVec, LocPt);
2156 Объявляет — double c = LocPt.SquaredLength() - Radius*Radius;
2157 Если (LineVec.IsNearlyZero())
2160   Записывает в OutRange значение {0.5,0.5}
2161   Возвращает false
2164 Если (b*b - a*c < 0.0)
2167   Записывает в OutRange значение {-b/a, -b/a}
2168   Возвращает false
2171 Объявляет — double B = FMath::Sqrt(b*b - a*c);
2172 Объявляет — double MaxRange = (-b + B) / a;
2173 Объявляет — double MinRange = (-b - B) / a;
2174 Записывает в OutRange значение {MinRange, MaxRange}
2176 Возвращает true
```

<a id="sym-214163"></a>

## FIKRetargetRelativeIKOp::CalcReferenceShapeScale3D

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 2179 · function

```
FVector FIKRetargetRelativeIKOp::CalcReferenceShapeScale3D(FKShapeElem * ShapeElem)
```

AST · строки 2179–2220

```
2181 Объявляет — FVector ElementScale3D = FVector::OneVector;
2182 Выбор ветви — switch (ShapeElem->GetShapeType())
2184   Ветка EAggCollisionShape::Sphere
2186     Объявляет — FKSphereElem* SphereElem = static_cast<FKSphereElem*>(ShapeElem);
2187     Записывает в ElementScale3D значение FVector(SphereElem->Radius)
2188     Выходит из ближайшего цикла или switch — break;
2191   Ветка EAggCollisionShape::Box
2193     Объявляет — FKBoxElem* BoxElem = static_cast<FKBoxElem*>(ShapeElem);
2194     Записывает в ElementScale3D значение FVector(BoxElem->X, BoxElem->Y, BoxElem->Z)
2195     Выходит из ближайшего цикла или switch — break;
2198   Ветка EAggCollisionShape::Sphyl
2200     Объявляет — FKSphylElem* CapsuleElem = static_cast<FKSphylElem*>(ShapeElem);
2201     Записывает в ElementScale3D значение FVector(CapsuleElem->Radius,CapsuleElem->Radius,CapsuleElem->Length * 0.5f + CapsuleElem->Radius)
2202     Выходит из ближайшего цикла или switch — break;
2205   Ветка EAggCollisionShape::Convex
2208     Выходит из ближайшего цикла или switch — break;
2210   Ветка default
2213     Выходит из ближайшего цикла или switch — break;
2217 Вызывает ensure(!ElementScale3D.IsNearlyZero())
2219 Возвращает ElementScale3D
```

<a id="sym-214164"></a>

## FIKRetargetRelativeIKOp::GetBodyRotation

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 2222 · function

```
FQuat FIKRetargetRelativeIKOp::GetBodyRotation(const UPhysicsAsset * PhysAsset,FName BoneName)
```

AST · строки 2222–2232

```
2224 Объявляет — FKShapeElem* ShapeElem = FindBodyShape(PhysAsset, BoneName);
2225 Если (!ShapeElem)
2227   Возвращает FQuat::Identity
2230 Объявляет — FTransform BodyTransform = ShapeElem->GetTransform();
2231 Возвращает BodyTransform.GetRotation()
```

<a id="sym-214165"></a>

## FIKRetargetRelativeIKOp::GetBodyTranslation

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 2234 · function

```
FVector FIKRetargetRelativeIKOp::GetBodyTranslation(const UPhysicsAsset * PhysAsset,FName BoneName)
```

AST · строки 2234–2244

```
2236 Объявляет — FKShapeElem* ShapeElem = FindBodyShape(PhysAsset, BoneName);
2237 Если (!ShapeElem)
2239   Возвращает FVector::ZeroVector
2242 Объявляет — FTransform BodyTransform = ShapeElem->GetTransform();
2243 Возвращает BodyTransform.GetTranslation()
```

<a id="sym-214166"></a>

## FIKRetargetRelativeIKOp::GetBodyOrientedScale

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 2246 · function

```
FVector FIKRetargetRelativeIKOp::GetBodyOrientedScale(const UPhysicsAsset * PhysAsset,FName BoneName)
```

AST · строки 2246–2255

```
2248 Объявляет — FKShapeElem* ShapeElem = FindBodyShape(PhysAsset, BoneName);
2249 Если (!ShapeElem)
2251   Возвращает FVector::OneVector
2254 Возвращает CalcReferenceShapeScale3D(ShapeElem)
```

<a id="sym-214167"></a>

## FIKRetargetRelativeIKOp::GoalLocBlendCompSpace

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 2257 · function

```
FVector FIKRetargetRelativeIKOp::GoalLocBlendCompSpace(const FIKRigGoal * Goal,const FTransform & BoneTfm) const
```

AST · строки 2257–2282

```
2259 Если (!Goal->bEnabled)
2261   Возвращает BoneTfm.GetLocation()
2264 Выбор ветви — switch (Goal->PositionSpace)
2266   Ветка EIKRigGoalSpace::Additive
2268     Возвращает FMath::Lerp(FVector::ZeroVector, Goal->Position, Goal->PositionAlpha) + BoneTfm.GetLocation()
2270   Ветка EIKRigGoalSpace::Component
2272     Возвращает FMath::Lerp(BoneTfm.GetLocation(), Goal->Position, Goal->PositionAlpha)
2274   Ветка EIKRigGoalSpace::World
2275   Ветка default
2281 Возвращает BoneTfm.GetLocation()
```

<a id="sym-214168"></a>

## FIKRetargetRelativeIKOp::FindBodyShape

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 2284 · function

```
FKShapeElem * FIKRetargetRelativeIKOp::FindBodyShape(const UPhysicsAsset * PhysAsset,FName BoneName)
```

AST · строки 2284–2292

```
2286 Объявляет — int32 BodyIdx = PhysAsset->FindBodyIndex(BoneName);
2287 Если (BodyIdx == INDEX_NONE)
2289   Возвращает nullptr
2291 Возвращает PhysAsset->SkeletalBodySetups[BodyIdx]->AggGeom.GetElement(0)
```

<a id="sym-214169"></a>

## FIKRetargetRelativeIKOp::GetDistanceWeight

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 2294 · function

```
double FIKRetargetRelativeIKOp::GetDistanceWeight(EDistanceWeightMode DistanceWeightMode,double Distance,double DistThreshold,double DistHalfPointLambda)
```

AST · строки 2294–2314

```
2296 Выбор ветви — switch (DistanceWeightMode)
2298   Ветка EDistanceWeightMode::Linear
2299     Возвращает RationalSmoothStepdown<1>(Distance, DistThreshold, DistHalfPointLambda)
2300   Ветка EDistanceWeightMode::Quadratic
2301     Возвращает RationalSmoothStepdown<2>(Distance, DistThreshold, DistHalfPointLambda)
2302   Ветка EDistanceWeightMode::Cubic
2303     Возвращает RationalSmoothStepdown<3>(Distance, DistThreshold, DistHalfPointLambda)
2304   Ветка EDistanceWeightMode::Quartic
2305     Возвращает RationalSmoothStepdown<4>(Distance, DistThreshold, DistHalfPointLambda)
2306   Ветка default
2307     Если (Distance > DistThreshold)
2309       Возвращает 0.
2311     Возвращает 1.
```

<a id="sym-214170"></a>

## FIKRetargetRelativeIKOp::AnimGraphPreUpdateMainThread

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 2316 · function

```
void FIKRetargetRelativeIKOp::AnimGraphPreUpdateMainThread(USkeletalMeshComponent & SourceMeshComponent,USkeletalMeshComponent & TargetMeshComponent)
```

AST · строки 2316–2348

```
2319 Если (!IsEnabled() || !bIsInitialized)
2321   Завершает вызов без значения
2324 Объявляет — const FAnimMontageInstance* PrevMontageInstance = MontageInstance;
2325 Записывает в MontageInstance значение nullptr
2327 Объявляет — UAnimInstance* SourceAnimInstance = SourceMeshComponent.GetAnimInstance();
2328 Если (!SourceAnimInstance)
2330   Завершает вызов без значения
2333 Записывает в MontageInstance значение SourceAnimInstance->GetActiveMontageInstance()
2334 Если (MontageInstance)
2337   Если (MontageInstance == PrevMontageInstance)
2339     Вызывает PreUpdateMontagePlayhead()
2340     Завершает вызов без значения
2343   Вызывает SetupRelativeIKNotifyInfoMontage()
2344   Завершает вызов без значения
2347 Вызывает UpdateRelativeIKNotifyInfoAnimSeq(SourceAnimInstance)
```

<a id="sym-214171"></a>

## FIKRetargetRelativeIKOp::UpdateCacheBoneChains

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 2350 · function

```
void FIKRetargetRelativeIKOp::UpdateCacheBoneChains(const FIKRetargetProcessor & InProcessor,const FIKRetargetRunIKRigOp * ParentRigOp)
```

AST · строки 2350–2369

```
2352 Вызывает CacheBoneChains.Reset()
2356 Объявляет — TArray<FName> RequiredChains = ParentRigOp->GetRequiredTargetChains();
2357 Объявляет — const FRetargeterBoneChains& RetargetBoneChains = InProcessor.GetBoneChains();
2359 Перебор — for (FName Chain : RequiredChains)
2361   Объявляет — const FResolvedBoneChain* BoneChain = RetargetBoneChains.GetResolvedBoneChainByName(Chain, ERetargetSourceOrTarget::Target, ParentRigOp->Settings.IKRigAsset);
2362   Если (!BoneChain)
2364     Переходит к следующей итерации — continue;
2367   Вызывает CacheBoneChains.Emplace(BoneChain->EndBone, BoneChain)
```

<a id="sym-214172"></a>

## FIKRetargetRelativeIKOp::UpdateSourceBoneMap

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 2371 · function

```
void FIKRetargetRelativeIKOp::UpdateSourceBoneMap(FName SourceBoneName)
```

AST · строки 2371–2381

```
2373 Объявляет — int32 SourceIdx = SourceBoneNames.Find(SourceBoneName);
2374 Если (SourceIdx == INDEX_NONE)
2376   Вызывает CacheSourceSkelIndices.Remove(SourceBoneName)
2377   Завершает вызов без значения
2380 Вызывает CacheSourceSkelIndices.Emplace(SourceBoneName, SourceIdx)
```

<a id="sym-214173"></a>

## FIKRetargetRelativeIKOp::UpdateTargetBoneMap

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 2383 · function

```
void FIKRetargetRelativeIKOp::UpdateTargetBoneMap(FName TargetBoneName)
```

AST · строки 2383–2393

```
2385 Объявляет — int32 TargetIdx = TargetBoneNames.Find(TargetBoneName);
2386 Если (TargetIdx == INDEX_NONE)
2388   Вызывает CacheTargetSkelIndices.Remove(TargetBoneName)
2389   Завершает вызов без значения
2392 Вызывает CacheTargetSkelIndices.Emplace(TargetBoneName, TargetIdx)
```

<a id="sym-214174"></a>

## FIKRetargetRelativeIKOp::UpdateBoneMapTfm

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 2395 · function

```
void FIKRetargetRelativeIKOp::UpdateBoneMapTfm(FName SourceBoneName,FName TargetBoneName)
```

AST · строки 2395–2410

```
2397 Объявляет — int32 SourceIdx = SourceBoneNames.Find(SourceBoneName);
2398 Объявляет — int32 TargetIdx = TargetBoneNames.Find(TargetBoneName);
2399 Если (SourceIdx == INDEX_NONE || TargetIdx == INDEX_NONE)
2401   Вызывает CacheMapBoneSourceTargetTfm.Remove(TargetBoneName)
2402   Завершает вызов без значения
2405 Объявляет — FQuat SourceRot = CacheSourceBoneInitTfm[SourceIdx].GetRotation();
2406 Объявляет — FQuat TargetInvRot = CacheTargetBoneInitTfm[TargetIdx].GetRotation().Inverse();
2408 Объявляет — FTransform TargetDelta = FTransform(TargetInvRot*SourceRot);
2409 Вызывает CacheMapBoneSourceTargetTfm.Emplace(TargetBoneName,TargetDelta)
```

<a id="sym-214175"></a>

## FIKRetargetRelativeIKOp::UpdateCacheSkelInfo

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 2412 · function

```
void FIKRetargetRelativeIKOp::UpdateCacheSkelInfo(const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton)
```

AST · строки 2412–2423

```
2414 Записывает в SourceBoneNames значение InSourceSkeleton.BoneNames
2415 Записывает в TargetBoneNames значение InTargetSkeleton.BoneNames
2417 Записывает в CacheSourceBoneInitTfm значение InSourceSkeleton.RetargetPoses.GetGlobalRetargetPose()
2418 Записывает в CacheTargetBoneInitTfm значение InTargetSkeleton.RetargetPoses.GetGlobalRetargetPose()
2421 Вызывает CacheSourceSkelIndices.Reset()
2422 Вызывает CacheTargetSkelIndices.Reset()
```

<a id="sym-214176"></a>

## FIKRetargetRelativeIKOp::PreUpdateMontagePlayhead

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 2425 · function

```
void FIKRetargetRelativeIKOp::PreUpdateMontagePlayhead()
```

AST · строки 2425–2441

```
2427 Если (!MontageInstance)
2429   Вызывает UpdateAnimPlayhead(-1.0f)
2430   Завершает вызов без значения
2433 Объявляет — float MontageTime = MontageInstance->GetPosition();
2434 Если (MontageTime < SegmentStartTime || MontageTime > SegmentEndTime)
2436   Вызывает UpdateAnimPlayhead(-1.0f)
2437   Завершает вызов без значения
2440 Вызывает UpdateAnimPlayhead(MontageTime - SegmentStartTime)
```

<a id="sym-214177"></a>

## FIKRetargetRelativeIKOp::SetupRelativeIKNotifyInfoMontage

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 2443 · function

```
void FIKRetargetRelativeIKOp::SetupRelativeIKNotifyInfoMontage()
```

AST · строки 2443–2482

```
2445 Вызывает ResetCacheNotifyInfo()
2447 Записывает в CacheSourceAnimSequence значение nullptr
2448 Объявляет — UAnimMontage* Montage = MontageInstance->Montage;
2449 Если (!Montage)
2451   Завершает вызов без значения
2454 Перебор — for (const FSlotAnimationTrack& SlotTrack : Montage->SlotAnimTracks)
2456   Перебор — for (const FAnimSegment& Segment : SlotTrack.AnimTrack.AnimSegments)
2458     Объявляет — const TObjectPtr<UAnimSequenceBase>& SeqRef = Segment.GetAnimReference();
2459     Объявляет — UAnimSequence* AnimSeq = Cast<UAnimSequence>(SeqRef.Get());
2460     Если (!AnimSeq)
2462       Переходит к следующей итерации — continue;
2466     Перебор — for (const FAnimNotifyEvent& NotifyEvent : SeqRef->Notifies)
2468       Объявляет — const TObjectPtr<UAnimNotify>& Notify = NotifyEvent.Notify;
2469       Если (Cast<URelativeBodyBakeAnimNotify>(Notify) || Cast<URelativePropsBakeAnimNotify>(Notify))
2471         Вызывает UpdateAnimSeqData(AnimSeq)
2474         Записывает в SegmentStartTime значение Segment.AnimStartTime
2475         Записывает в SegmentEndTime значение Segment.AnimEndTime
2476         Вызывает PreUpdateMontagePlayhead()
2477         Завершает вызов без значения
```

<a id="sym-214178"></a>

## FIKRetargetRelativeIKOp::UpdateRelativeIKNotifyInfoAnimSeq

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 2484 · function

```
void FIKRetargetRelativeIKOp::UpdateRelativeIKNotifyInfoAnimSeq(UAnimInstance * SourceAnimInstance)
```

AST с фрагментами · строки 2484–2541

```
2487 Объявляет — TMap<FName, FAnimGroupInstance> SyncGroupTickRecords = SourceAnimInstance->GetSyncGroupMapRead();
2488 Объявляет — TArray<FAnimTickRecord> UngroupedTickRecords = SourceAnimInstance->GetUngroupedActivePlayersRead();
2491 Объявляет — float MaxBlend = -1.0f;
2492 Объявляет — const FAnimTickRecord* MaxNotifyRecord = nullptr;
2493 Объявляет — auto ProcessTickRecords = [&MaxBlend,&MaxNotifyRecord](const TArray<FAnimTickRecord>& ActivePlayers) { for (const FAnimTickRecord& ActivePlayer : ActivePlayers) { if ( ActivePlayer.EffectiveBlendWeight <= MaxBlend ) { continue; } if (UAnimSequence* Sequence = Cast<UAnimSequence>(ActivePlayer.SourceAsset)) { // Used to determine which notifies should we considered "active". check(ActivePlayer.DeltaTimeRecord->IsPreviousValid()) for (const FAnimNotifyEvent& NotifyEvent : Sequence->Notifies) { if (URelativeBodyBakeAnimNotify* BakedNotifyInfo = Cast<URelativeBodyBakeAnimNotify>(NotifyEvent.Notify)) { MaxBlend = ActivePlayer.EffectiveBlendWeight; MaxNotifyRecord = &ActivePlayer; } else if (URelativePropsBakeAnimNotify* PropInfo = Cast<URelativePropsBakeAnimNotify>(NotifyEvent.Notify)) { MaxBlend = ActivePlayer.EffectiveBlendWeight; MaxNotifyRecord = &ActivePlayer; } } } } };
2523 Перебор — for (const TTuple<FName, FAnimGroupInstance>& SyncGroupPair : SyncGroupTickRecords)
2525   Вызывает ProcessTickRecords(SyncGroupPair.Value.ActivePlayers)
2529 Вызывает ProcessTickRecords(UngroupedTickRecords)
2531 Объявляет — float FrameTime = 0.0f;
2532 Объявляет — UAnimSequence* AnimSeq = nullptr;
2533 Если (MaxNotifyRecord)
2535   Записывает в FrameTime значение MaxNotifyRecord->DeltaTimeRecord->GetPrevious() + MaxNotifyRecord->DeltaTimeRecord->Delta
2536   Записывает в AnimSeq значение Cast<UAnimSequence>(MaxNotifyRecord->SourceAsset)
2539 Вызывает UpdateAnimPlayhead(FrameTime)
2540 Вызывает UpdateAnimSeqData(AnimSeq)
```

<a id="sym-214179"></a>

## FIKRetargetRelativeIKOp::UpdateRelativeIKNotifyInfoAnimSeq::__anon77db9bc80602

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 2494 · function

```
FIKRetargetRelativeIKOp::UpdateRelativeIKNotifyInfoAnimSeq::__anon77db9bc80602(const TArray<FAnimTickRecord>& ActivePlayers)
```

Лямбда AST с фрагментами · строки 2494–2520

```
2493 Захват лямбды — [&MaxBlend,&MaxNotifyRecord]
2495 Перебор — for (const FAnimTickRecord& ActivePlayer : ActivePlayers)
2497   Если ( ActivePlayer.EffectiveBlendWeight <= MaxBlend )
2499     Переходит к следующей итерации — continue;
2501   Если (UAnimSequence* Sequence = Cast<UAnimSequence>(ActivePlayer.SourceAsset))
2504     Вызывает check(ActivePlayer.DeltaTimeRecord->IsPreviousValid())
2505     Перебор — for (const FAnimNotifyEvent& NotifyEvent : Sequence->Notifies)
2507       Если (URelativeBodyBakeAnimNotify* BakedNotifyInfo = Cast<URelativeBodyBakeAnimNotify>(NotifyEvent.Notify))
2509         Записывает в MaxBlend значение ActivePlayer.EffectiveBlendWeight
2510         Записывает в MaxNotifyRecord значение &ActivePlayer
2512       Иначе
2512         Если (URelativePropsBakeAnimNotify* PropInfo = Cast<URelativePropsBakeAnimNotify>(NotifyEvent.Notify))
2514           Записывает в MaxBlend значение ActivePlayer.EffectiveBlendWeight
2515           Записывает в MaxNotifyRecord значение &ActivePlayer
```

<a id="sym-214180"></a>

## FIKRetargetRelativeIKOp::UpdateAnimPlayhead

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 2543 · function

```
void FIKRetargetRelativeIKOp::UpdateAnimPlayhead(float FrameTime)
```

Выполняет присваивание AnimSeqPlayHead из FrameTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2543–2546

```
2545 Записывает в AnimSeqPlayHead значение FrameTime
```

<a id="sym-214181"></a>

## FIKRetargetRelativeIKOp::UpdateAnimSeqData

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 2548 · function

```
void FIKRetargetRelativeIKOp::UpdateAnimSeqData(UAnimSequence * Sequence)
```

AST · строки 2548–2575

```
2550 Если (Sequence == CacheSourceAnimSequence)
2552   Завершает вызов без значения
2555 Вызывает ResetCacheNotifyInfo()
2556 Записывает в CacheSourceAnimSequence значение Sequence
2558 Если (!Sequence)
2560   Завершает вызов без значения
2564 Перебор — for (const FAnimNotifyEvent& NotifyEvent : CacheSourceAnimSequence->Notifies)
2566   Если (URelativeBodyBakeAnimNotify* BakedNotifyInfo = Cast<URelativeBodyBakeAnimNotify>(NotifyEvent.Notify))
2568     Вызывает UpdateCacheNotifyInfo(BakedNotifyInfo)
2570   Иначе
2570     Если (URelativePropsBakeAnimNotify* PropInfo = Cast<URelativePropsBakeAnimNotify>(NotifyEvent.Notify))
2572       Вызывает UpdateCachePropNotifyInfo(PropInfo)
```

<a id="sym-214182"></a>

## FIKRetargetRelativeIKOp::ResetCacheNotifyInfo

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 2577 · function

```
void FIKRetargetRelativeIKOp::ResetCacheNotifyInfo()
```

AST · строки 2577–2597

```
2579 Записывает в SegmentStartTime значение -1.0f
2580 Записывает в SegmentEndTime значение -1.0f
2581 Записывает в CachedNotifyInfo значение nullptr
2582 Записывает в CachedPropNotifyInfo значение nullptr
2583 Записывает в CacheMeshPairOffset значение 0
2584 Записывает в CachePropPairOffset значение 0
2588 Вызывает CacheMapBoneSourceTargetTfm.Reset()
2589 Вызывает CacheSourceBodyEffectVertIdx.Reset()
2590 Вызывает CacheSourceEffectBones.Reset()
2592 Вызывает CacheBodyBones.Reset()
2593 Вызывает CachePairEffectBoneNames.Reset()
2594 Вызывает FrameBoneConstraints.Reset()
2596 Вызывает CachePinSourcePropBones.Reset()
```

<a id="sym-214183"></a>

## FIKRetargetRelativeIKOp::UpdateCacheNotifyInfo

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 2599 · function

```
void FIKRetargetRelativeIKOp::UpdateCacheNotifyInfo(URelativeBodyBakeAnimNotify * NotifyInfo)
```

AST · строки 2599–2669

```
2601 Если (NotifyInfo->OffsetTransformsForBones.IsEmpty())
2603   Завершает вызов без значения
2606 Если (!CachedNotifyInfo)
2608   Записывает в CachedNotifyInfo значение NotifyInfo
2610 Иначе
2612   Завершает вызов без значения
2614 Записывает в CacheMeshPairOffset значение FrameBoneConstraints.Num() / 2
2616 Объявляет — int32 NumBodies = CachedNotifyInfo->BodyPairs.Num();
2617 Вызывает FrameBoneConstraints.AddDefaulted(NumBodies)
2618 Вызывает CachePairEffectBoneNames.AddDefaulted(NumBodies)
2620 Записывает в MeshSampleRate значение 30.0f
2621 Если (CachedNotifyInfo->BodyPairsSampleTime.Num() >= 2)
2623   Объявляет — const float DeltaT = CachedNotifyInfo->BodyPairsSampleTime[1] - CachedNotifyInfo->BodyPairsSampleTime[0];
2624   Записывает в MeshSampleRate значение FMath::RoundToFloat(1.0f / DeltaT)
2627 Перебор — for (const TPair<FName, FTransform>& BodyTfmPair : CachedNotifyInfo->OffsetTransformsForBones)
2629   Объявляет — FName SourceBodyBone = BodyTfmPair.Key;
2630   Если (CacheSourceEffectBones.Contains(SourceBodyBone))
2632     Переходит к следующей итерации — continue;
2635   Вызывает CacheSourceEffectBones.Add(SourceBodyBone)
2636   Вызывает CacheBodyBones.Add(SourceBodyBone)
2637   Вызывает CacheSourceBodyEffectVertIdx.AddDefaulted()
2639   Объявляет — FName TargetBodyBone = ApplyBodyMap(SourceBodyBone);
2640   Вызывает UpdateSourceBoneMap(SourceBodyBone)
2641   Вызывает UpdateTargetBoneMap(TargetBodyBone)
2642   Вызывает UpdateBoneMapTfm(SourceBodyBone, TargetBodyBone)
2646 Цикл — for (int PairIdx = 0; PairIdx < CachedNotifyInfo->bBodyPairsIsParentDominates.Num(); ++PairIdx)
2648   Объявляет — int32 OutPairIdx = PairIdx + CacheMeshPairOffset;
2649   Объявляет — bool bPrimaryFixed = CachedNotifyInfo->bBodyPairsIsParentDominates[PairIdx];
2651   Объявляет — FName PrimaryBone = CachedNotifyInfo->BodyPairs[2*PairIdx];
2652   Объявляет — FName OtherBone = CachedNotifyInfo->BodyPairs[2*PairIdx + 1];
2654   Объявляет — int32 PrimaryIdx = CacheSourceEffectBones.Find(PrimaryBone);
2655   Объявляет — int32 OtherIdx = CacheSourceEffectBones.Find(OtherBone);
2658   Вызывает CacheSourceBodyEffectVertIdx[OtherIdx].Add(2*OutPairIdx+1)
2659   Если (!bPrimaryFixed)
2662     Вызывает CacheSourceBodyEffectVertIdx[PrimaryIdx].Add(2*OutPairIdx)
2666   Записывает в CachePairEffectBoneNames[2*OutPairIdx] значение OtherBone
2667   Записывает в CachePairEffectBoneNames[2*OutPairIdx + 1] значение PrimaryBone
```

<a id="sym-214184"></a>

## FIKRetargetRelativeIKOp::UpdateCachePropNotifyInfo

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 2671 · function

```
void FIKRetargetRelativeIKOp::UpdateCachePropNotifyInfo(URelativePropsBakeAnimNotify * NotifyInfo)
```

AST · строки 2671–2784

```
2673 Если (NotifyInfo->bPropsPairsIsParentDominates.IsEmpty())
2675   Завершает вызов без значения
2678 Если (!CachedPropNotifyInfo)
2680   Записывает в CachedPropNotifyInfo значение NotifyInfo
2682 Иначе
2684   Завершает вызов без значения
2686 Записывает в CachePropPairOffset значение FrameBoneConstraints.Num() / 2
2688 Объявляет — int32 NumBodies = CachedPropNotifyInfo->PropsPairs.Num();
2689 Вызывает FrameBoneConstraints.AddDefaulted(NumBodies)
2690 Вызывает CachePairEffectBoneNames.AddDefaulted(NumBodies)
2692 Записывает в PropSampleRate значение 30.0f
2693 Если (CachedPropNotifyInfo->PropsPairsSampleTime.Num() >= 2)
2695   Объявляет — const float DeltaT = CachedPropNotifyInfo->PropsPairsSampleTime[1] - CachedPropNotifyInfo->PropsPairsSampleTime[0];
2696   Записывает в PropSampleRate значение FMath::RoundToFloat(1.0f / DeltaT)
2699 Перебор — for (const TPair<FName, FTransform>& BodyTfmPair : CachedPropNotifyInfo->OffsetTransformsForBones)
2701   Объявляет — FName SourceBodyBone = BodyTfmPair.Key;
2702   Если (CacheSourceEffectBones.Contains(SourceBodyBone))
2704     Переходит к следующей итерации — continue;
2707   Вызывает CacheSourceEffectBones.Add(SourceBodyBone)
2708   Вызывает CacheSourceBodyEffectVertIdx.AddDefaulted()
2710   Объявляет — FName TargetBodyBone = ApplyBodyMap(SourceBodyBone);
2711   Вызывает UpdateSourceBoneMap(SourceBodyBone)
2712   Вызывает UpdateTargetBoneMap(TargetBodyBone)
2713   Вызывает UpdateBoneMapTfm(SourceBodyBone, TargetBodyBone)
2717 Цикл — for (int PairIdx = 0; PairIdx < CachedPropNotifyInfo->bPropsPairsIsParentDominates.Num(); ++PairIdx)
2719   Объявляет — int32 OutPairIdx = PairIdx + CachePropPairOffset;
2720   Объявляет — bool bBodyFixed = CachedPropNotifyInfo->bPropsPairsIsParentDominates[PairIdx];
2722   Объявляет — FName PropBone = CachedPropNotifyInfo->PropsPairs[2*PairIdx];
2723   Объявляет — FName BodyBone = CachedPropNotifyInfo->PropsPairs[2*PairIdx + 1];
2725   Объявляет — int32 PropIdx = CacheSourceEffectBones.Find(PropBone);
2726   Объявляет — int32 BodyIdx = CacheSourceEffectBones.Find(BodyBone);
2729   Записывает в CachePairEffectBoneNames[2*OutPairIdx] значение BodyBone
2730   Записывает в CachePairEffectBoneNames[2*OutPairIdx + 1] значение PropBone
2732   Если (BodyBone == FName("Floor"))
2735     Вызывает CacheSourceBodyEffectVertIdx[PropIdx].Add(2*OutPairIdx)
2738     Вызывает CachePinSourcePropBones.AddUnique(PropBone)
2740     Переходит к следующей итерации — continue;
2743   Если (PropIdx == INDEX_NONE || BodyIdx == INDEX_NONE)
2745     Переходит к следующей итерации — continue;
2749   Вызывает CacheSourceBodyEffectVertIdx[PropIdx].Add(2*OutPairIdx)
2750   Если (!bBodyFixed)
2753     Вызывает CacheSourceBodyEffectVertIdx[BodyIdx].Add(2*OutPairIdx+1)
2757   Вызывает CachePinSourcePropBones.AddUnique(PropBone)
2760 Вызывает CachePropId2PinTargetPropSettingId.Init(INDEX_NONE, CachePinSourcePropBones.Num())
2761 Вызывает CachePropId2PinBoneDataId.Init(INDEX_NONE, CachePinSourcePropBones.Num())
2762 Объявляет — int32 PinBoneId = 0;
2763 Цикл — for (int32 SettingId = 0; SettingId < Settings.PinPropBones.Num(); ++SettingId)
2765   Объявляет — const FPinBoneSettings& PinBoneInfo = Settings.PinPropBones[SettingId];
2766   Объявляет — FName SourceBoneName = PinBoneInfo.SourceBoneName;
2767   Объявляет — FName TargetBoneName = ApplyBodyMap(SourceBoneName);
2769   Объявляет — int32 CachePropIdx = CachePinSourcePropBones.Find(SourceBoneName);
2770   Если (CachePropIdx != INDEX_NONE)
2772     Записывает в CachePropId2PinTargetPropSettingId[CachePropIdx] значение SettingId
2775   Если (TargetBoneName != NAME_None && CacheSourceSkelIndices.Contains(SourceBoneName) && CacheTargetSkelIndices.Contains(TargetBoneName))
2777     Если (CachePropIdx != INDEX_NONE)
2779       Записывает в CachePropId2PinBoneDataId[CachePropIdx] значение PinBoneId
2781     Операция — PinBoneId++
```

<a id="sym-214185"></a>

## FIKRetargetRelativeIKOp::OnAddedToStack

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 2787 · function

```
void FIKRetargetRelativeIKOp::OnAddedToStack(const UIKRetargeter * InRetargetAsset,const FIKRetargetOpBase * InParentOp)
```

AST · строки 2787–2789

```
2788 Пустое тело функции.
```

<a id="sym-214186"></a>

## FIKRetargetRelativeIKOp::GetSettings

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 2791 · function

```
FIKRetargetOpSettingsBase * FIKRetargetRelativeIKOp::GetSettings()
```

Применяет унарный оператор & к Settings и возвращает результат.

AST · строки 2791–2794

```
2793 Возвращает &Settings
```

<a id="sym-214187"></a>

## FIKRetargetRelativeIKOp::GetSettingsType

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 2796 · function

```
const UScriptStruct * FIKRetargetRelativeIKOp::GetSettingsType() const
```

Возвращает результат FIKRetargetRelativeIKOpSettings::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2796–2799

```
2798 Возвращает FIKRetargetRelativeIKOpSettings::StaticStruct()
```

<a id="sym-214188"></a>

## FIKRetargetRelativeIKOp::GetType

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 2801 · function

```
const UScriptStruct * FIKRetargetRelativeIKOp::GetType() const
```

Возвращает результат FIKRetargetRelativeIKOp::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2801–2804

```
2803 Возвращает FIKRetargetRelativeIKOp::StaticStruct()
```

<a id="sym-214189"></a>

## FIKRetargetRelativeIKOp::GetParentOpType

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 2806 · function

```
const UScriptStruct * FIKRetargetRelativeIKOp::GetParentOpType() const
```

Возвращает результат FIKRetargetRunIKRigOp::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2806–2809

```
2808 Возвращает FIKRetargetRunIKRigOp::StaticStruct()
```

<a id="sym-214190"></a>

## FIKRetargetRelativeIKOp::OnParentReinitPropertyEdited

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 2811 · function

```
void FIKRetargetRelativeIKOp::OnParentReinitPropertyEdited(const FIKRetargetOpBase & InParentOp,const FPropertyChangedEvent * InPropertyChangedEvent)
```

AST · строки 2811–2813

```
2812 Пустое тело функции.
```

<a id="sym-214191"></a>

## FIKRetargetRelativeIKOp::GetAnimSeqFramePose

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 2815 · function

```
void FIKRetargetRelativeIKOp::GetAnimSeqFramePose(const UAnimSequence * AnimSeq,double Time,TArray<FName> & OutBones,TArray<FTransform> & OutPose) const
```

AST · строки 2815–2863

```
2817 Объявляет — const FReferenceSkeleton& Skel = AnimSeq->GetSkeleton()->GetReferenceSkeleton();
2818 Объявляет — int32 NumBones = Skel.GetNum();
2820 Вызывает OutBones.Reset(NumBones)
2821 Вызывает OutPose.Reset(NumBones)
2824 Объявляет — TArray<FBoneIndexType> BoneIndices;
2825 Вызывает BoneIndices.Reserve(NumBones)
2826 Цикл — for (FBoneIndexType BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
2828   Вызывает BoneIndices.Add(BoneIndex)
2829   Вызывает OutBones.Add(Skel.GetBoneName(BoneIndex))
2832 Объявляет — FBoneContainer BoneContainer;
2833 Вызывает BoneContainer.InitializeTo(BoneIndices, UE::Anim::FCurveFilterSettings(UE::Anim::ECurveFilterMode::DisallowAll), *AnimSeq->GetSkeleton())
2834 Вызывает BoneContainer.SetUseRAWData(false)
2837 Объявляет — FCompactPose CompactPose;
2838 Объявляет — FBlendedCurve Curves;
2839 Объявляет — UE::Anim::FStackAttributeContainer Attributes;
2840 Объявляет — FAnimationPoseData FramePoseData(CompactPose, Curves, Attributes);
2842 Вызывает CompactPose.SetBoneContainer(&BoneContainer)
2843 Вызывает Curves.InitFrom(BoneContainer)
2845 Объявляет — FAnimExtractContext FrameExtractionCtx(Time, false);
2846 Вызывает AnimSeq->GetAnimationPose(FramePoseData, FrameExtractionCtx)
2848 Вызывает FramePoseData.GetPose().CopyBonesTo(OutPose)
2849 Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
2851   Объявляет — const int32 ParentBoneIndex = Skel.GetParentIndex(BoneIndex);
2853   Объявляет — FTransform ParentTransform = FTransform::Identity;
2854   Если (ParentBoneIndex != INDEX_NONE)
2857     Объявляет — FString ParentBoneName = Skel.GetBoneName(ParentBoneIndex).ToString();
2858     Записывает в ParentTransform значение OutPose[ParentBoneIndex]
2861   Записывает в OutPose[BoneIndex] значение OutPose[BoneIndex] * ParentTransform
```

<a id="sym-214192"></a>

## FIKRetargetRelativeIKOp::UpdateFromAnimSequence

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 2867 · function

```
void FIKRetargetRelativeIKOp::UpdateFromAnimSequence(UAnimSequence * Sequence,float FrameTime)
```

AST · строки 2867–2871

```
2869 Вызывает UpdateAnimPlayhead(FrameTime)
2870 Вызывает UpdateAnimSeqData(Sequence)
```

<a id="sym-214193"></a>

## FIKRetargetRelativeIKOp::DebugDraw

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 2876 · function

```
void FIKRetargetRelativeIKOp::DebugDraw(FPrimitiveDrawInterface * InPDI,const FTransform & InSourceTransform,const FTransform & InComponentTransform,const double InComponentScale,const FIKRetargetDebugDrawState & InEditorState) const
```

AST · строки 2876–2925

```
2883 Если (!Settings.bDebugDraw)
2885   Завершает вызов без значения
2888 Объявляет — FScopeLock ScopeLock(&DebugDataMutex);
2889 Если (Settings.bDebugDrawBodyPairs)
2892   Вызывает DebugDrawBodyPairs(InPDI, InSourceTransform, 1.0, DebugDrawInfo.SourcePairVerts)
2895   Вызывает DebugDrawBodyPairs(InPDI, InComponentTransform, InComponentScale, DebugDrawInfo.TargetPairVerts)
2898 Если (Settings.bDebugDrawPhysicsBodies)
2900   Если (Settings.TargetPhysicsAssetOverride)
2903     Вызывает DebugDrawBodies(InPDI, InSourceTransform, 1.0, Settings.TargetPhysicsAssetOverride, DebugDrawInfo.SourceBodyInfo, true)
2904     Вызывает DebugDrawBodies(InPDI, InComponentTransform, InComponentScale, Settings.TargetPhysicsAssetOverride, DebugDrawInfo.TargetBodyInfo, false)
2908 Если (Settings.bDebugDrawBodyTransforms)
2910   Вызывает DebugDrawBodyCoords(InPDI, InSourceTransform, 1.0, DebugDrawInfo.SourceTfmInfo)
2911   Вызывает DebugDrawBodyCoords(InPDI, InComponentTransform, InComponentScale, DebugDrawInfo.TargetTfmInfo)
2914 Если (Settings.bDebugDrawRetargetVertAverages)
2917   Вызывает DebugDrawPairVertRetarget(InPDI, InComponentTransform, InComponentScale, DebugDrawInfo.PairRetargetInfo)
2920 Если (Settings.bDebugDrawGoalContributions)
2923   Вызывает DebugDrawGoalContributions(InPDI, InComponentTransform, InComponentScale, DebugDrawInfo.TargetGoals)
```

<a id="sym-214194"></a>

## FIKRetargetRelativeIKOp::DebugDrawBodyPairs

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 2927 · function

```
void FIKRetargetRelativeIKOp::DebugDrawBodyPairs(FPrimitiveDrawInterface * InPDI,const FTransform & BaseTransform,double Scale,const TArray<FDebugDrawBodyPair> & BodyPairs) const
```

AST · строки 2927–2967

```
2929 Объявляет — const float MaxScale = 1.0f;
2930 Объявляет — const float MarkerSize = FMath::Min(MaxScale, static_cast<float>(Scale));
2931 Перебор — for (const FDebugDrawBodyPair& Pair : BodyPairs)
2933   Объявляет — float Scalar = FMath::Clamp((float)Pair.Weight, 0.f, 1.f);
2934   Если (FMath::IsNearlyZero(Scalar))
2936     Переходит к следующей итерации — continue;
2938   Объявляет — FTransform TfmBodyA_A = FTransform(Pair.PosA_A) * BaseTransform;
2939   Объявляет — FTransform TfmBodyB_B = FTransform(Pair.PosB_B) * BaseTransform;
2941   Вызывает IKRigDebugRendering::DrawWireCube(InPDI, TfmBodyA_A, FLinearColor::Blue*Scalar,MarkerSize,MarkerSize)
2942   Вызывает IKRigDebugRendering::DrawWireCube(InPDI, TfmBodyB_B, FLinearColor::Red*Scalar,MarkerSize,MarkerSize)
2945   Если (Pair.bFullPos)
2947     Объявляет — FTransform TfmBodyA_B = FTransform(Pair.PosA_B) * BaseTransform;
2948     Объявляет — FTransform TfmBodyB_A = FTransform(Pair.PosB_A) * BaseTransform;
2950     Вызывает IKRigDebugRendering::DrawWireCube(InPDI, TfmBodyA_B, FLinearColor::Black,MarkerSize,MarkerSize)
2951     Вызывает IKRigDebugRendering::DrawWireCube(InPDI, TfmBodyB_A, FLinearColor::Yellow,MarkerSize,MarkerSize)
2954     Вызывает DrawDashedLine(InPDI, TfmBodyA_A.GetLocation(), TfmBodyB_A.GetLocation(), FLinearColor::Black, 1, SDPG_Foreground)
2955     Вызывает DrawDashedLine(InPDI, TfmBodyA_B.GetLocation(), TfmBodyB_B.GetLocation(), FLinearColor::Black, 1, SDPG_Foreground)
2958     Вызывает DrawDashedLine(InPDI, TfmBodyA_A.GetLocation(), TfmBodyA_B.GetLocation(), FLinearColor::Yellow, 1, SDPG_Foreground)
2960     Вызывает DrawDashedLine(InPDI, TfmBodyB_A.GetLocation(), TfmBodyB_B.GetLocation(), FLinearColor::Red, 1, SDPG_Foreground)
2962   Иначе
2964     Вызывает DrawDashedLine(InPDI, TfmBodyA_A.GetLocation(), TfmBodyB_B.GetLocation(), FLinearColor::Black, 1, SDPG_Foreground)
```

<a id="sym-214195"></a>

## FIKRetargetRelativeIKOp::DebugDrawGoalContributions

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 2969 · function

```
void FIKRetargetRelativeIKOp::DebugDrawGoalContributions(FPrimitiveDrawInterface * InPDI,const FTransform & BaseTransform,double Scale,const TArray<FDebugDrawTargetGoal> & GoalInfoLis) const
```

AST · строки 2969–2987

```
2972 Объявляет — const float MaxScale = 1.0f;
2973 Объявляет — const float MarkerSize = FMath::Min(MaxScale, static_cast<float>(Scale));
2974 Перебор — for (const FDebugDrawTargetGoal& Goal : GoalInfoLis)
2976   Объявляет — FTransform GoalTfm = FTransform(Goal.Goal) * BaseTransform;
2977   Объявляет — FVector GoalPoint = GoalTfm.GetTranslation();
2978   Перебор — for (const FVector& v: Goal.PairTargets)
2980     Объявляет — FTransform ContribTfm = FTransform(v) * BaseTransform;
2981     Объявляет — FVector ContribPt = ContribTfm.GetTranslation();
2982     Вызывает DrawDashedLine(InPDI, ContribPt, GoalPoint, FLinearColor::Red, 1, SDPG_Foreground)
2983     Вызывает IKRigDebugRendering::DrawWireCube(InPDI, ContribTfm, FLinearColor::White,MarkerSize,MarkerSize)
2985   Вызывает IKRigDebugRendering::DrawWireCube(InPDI, GoalTfm, FLinearColor::Yellow,MarkerSize,MarkerSize)
```

<a id="sym-214196"></a>

## FIKRetargetRelativeIKOp::DebugDrawPairVertRetarget

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 2989 · function

```
void FIKRetargetRelativeIKOp::DebugDrawPairVertRetarget(FPrimitiveDrawInterface * InPDI,const FTransform & BaseTransform,double Scale,const TArray<FDebugRelativeTargetPairSpace> & RetargetPairList) const
```

AST · строки 2989–3019

```
2991 Объявляет — const float MaxScale = 1.0f;
2992 Объявляет — const float MarkerSize = 0.5f * FMath::Min(MaxScale, static_cast<float>(Scale));
2993 Перебор — for (const FDebugRelativeTargetPairSpace& Info : RetargetPairList)
2995   Объявляет — FTransform V1Tfm = FTransform(Info.PairRangeStart) * BaseTransform;
2996   Объявляет — FTransform V2Tfm = FTransform(Info.PairRangeEnd) * BaseTransform;
2997   Вызывает IKRigDebugRendering::DrawWireCube(InPDI, V1Tfm, FLinearColor::Red,MarkerSize,MarkerSize)
2998   Вызывает IKRigDebugRendering::DrawWireCube(InPDI, V2Tfm, FLinearColor::Red,MarkerSize,MarkerSize)
3000   Объявляет — FVector V1 = V1Tfm.GetTranslation();
3001   Объявляет — FVector V2 = V2Tfm.GetTranslation();
3004   Вызывает DrawDashedLine(InPDI, V1, V2, FLinearColor::Black, 1, SDPG_Foreground)
3006   Объявляет — FVector PairTargetV = FMath::Lerp(Info.PairRangeStart, Info.PairRangeEnd, Info.TargetAlpha);
3007   Объявляет — FTransform VAvgTfm = FTransform(PairTargetV) * BaseTransform;
3008   Вызывает IKRigDebugRendering::DrawWireCube(InPDI, VAvgTfm, FLinearColor::Gray,MarkerSize,MarkerSize)
3010   Объявляет — FVector FeasibleMinV = FMath::Lerp(Info.PairRangeStart, Info.PairRangeEnd, Info.FeasibleRange.Min);
3011   Объявляет — FTransform VMinTfm = FTransform(FeasibleMinV) * BaseTransform;
3012   Вызывает IKRigDebugRendering::DrawWireCube(InPDI, VMinTfm, FLinearColor::Yellow,MarkerSize,MarkerSize)
3014   Объявляет — FVector FeasibleMaxV = FMath::Lerp(Info.PairRangeStart, Info.PairRangeEnd, Info.FeasibleRange.Max);
3015   Объявляет — FTransform VMaxTfm = FTransform(FeasibleMaxV) * BaseTransform;
3016   Вызывает IKRigDebugRendering::DrawWireCube(InPDI, VMaxTfm, FLinearColor::Green,MarkerSize,MarkerSize)
```

<a id="sym-214197"></a>

## FIKRetargetRelativeIKOp::DebugDrawBodies

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 3021 · function

```
void FIKRetargetRelativeIKOp::DebugDrawBodies(FPrimitiveDrawInterface * InPDI,const FTransform & BaseTransform,double Scale,UPhysicsAsset * PhysAsset,const TArray<FDebugDrawBodyInfo> & PhysBodies,bool TargetPAForSource) const
```

AST · строки 3021–3053

```
3023 Перебор — for (const FDebugDrawBodyInfo& BodyInfo : PhysBodies)
3025   Объявляет — FName TargetBodyName = TargetPAForSource? ApplyBodyMap(BodyInfo.BodyName) : BodyInfo.BodyName;
3026   Объявляет — FKShapeElem* ShapeElem = FindBodyShape(PhysAsset, TargetBodyName);
3027   Если (!ShapeElem)
3029     Переходит к следующей итерации — continue;
3032   Объявляет — FTransform CompTfm = BodyInfo.BoneTfm * BaseTransform;
3033   Если (TargetPAForSource)
3035     Объявляет — FTransform TargetShapeTfm = ShapeElem->GetTransform();
3036     Объявляет — FTransform SourceShapeTfm = BodyInfo.RetargetTfm;
3037     Вызывает SourceShapeTfm.RemoveScaling()
3039     Записывает в CompTfm значение TargetShapeTfm.Inverse() * SourceShapeTfm * CompTfm
3040     Вызывает CompTfm.SetScale3D(BodyInfo.RetargetTfm.GetScale3D()/CalcReferenceShapeScale3D(ShapeElem))
3044   Если (DebugDrawInfo.TargetDomainBones.Contains(TargetBodyName))
3046     Вызывает DebugDrawPhysBody(InPDI, CompTfm, Scale * BodyInfo.Scale, ShapeElem, FLinearColor::Black)
3048   Иначе
3050     Вызывает DebugDrawPhysBody(InPDI, CompTfm, Scale * BodyInfo.Scale, ShapeElem, FLinearColor::Gray)
```

<a id="sym-214198"></a>

## FIKRetargetRelativeIKOp::DebugDrawPhysBody

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 3055 · function

```
void FIKRetargetRelativeIKOp::DebugDrawPhysBody(FPrimitiveDrawInterface * InPDI,const FTransform & ParentTransform,double Scale,const FKShapeElem * ShapeElem,const FLinearColor & Color) const
```

AST · строки 3055–3096

```
3057 Объявляет — FVector AbsBodyScale = (ParentTransform.GetScale3D() * Scale).GetAbs();
3058 Объявляет — FTransform ParentTransformNoScale(ParentTransform);
3059 Вызывает ParentTransformNoScale.RemoveScaling()
3060 Объявляет — FTransform BodyFrame = ShapeElem->GetTransform() * ParentTransformNoScale;
3062 Объявляет — const FVector Translation = BodyFrame.GetLocation();
3063 Объявляет — const FVector UnitXAxis = BodyFrame.GetUnitAxis( EAxis::X );
3064 Объявляет — const FVector UnitYAxis = BodyFrame.GetUnitAxis( EAxis::Y );
3065 Объявляет — const FVector UnitZAxis = BodyFrame.GetUnitAxis( EAxis::Z );
3068 Выбор ветви — switch (ShapeElem->GetShapeType())
3070   Ветка EAggCollisionShape::Box
3072     Объявляет — const FKBoxElem* BoxElem = static_cast<const FKBoxElem*>(ShapeElem);
3073     Объявляет — const FVector Extent = 0.5 * FVector(BoxElem->X, BoxElem->Y, BoxElem->Z) * AbsBodyScale;
3074     Вызывает DrawOrientedWireBox(InPDI, Translation, UnitXAxis, UnitYAxis, UnitZAxis, Extent, Color, SDPG_Foreground)
3075     Завершает вызов без значения
3077   Ветка EAggCollisionShape::Sphyl
3079     Объявляет — const FKSphylElem* CapsuleElem = static_cast<const FKSphylElem*>(ShapeElem);
3080     Объявляет — const double Radius =CapsuleElem->GetScaledRadius(AbsBodyScale);
3081     Объявляет — const double HalfHeight = CapsuleElem->GetScaledHalfLength(AbsBodyScale);
3082     Вызывает DrawWireCapsule(InPDI, Translation, UnitXAxis, UnitYAxis, UnitZAxis, Color, Radius, HalfHeight,25, SDPG_Foreground, 0, 1.0)
3084     Завершает вызов без значения
3086   Ветка EAggCollisionShape::Sphere
3088     Объявляет — const FKSphereElem* SphereElem = static_cast<const FKSphereElem*>(ShapeElem);
3089     Объявляет — const double Radius = SphereElem->Radius * AbsBodyScale.GetMin();
3090     Вызывает DrawWireSphere(InPDI, Translation, Color, Radius, 25, SDPG_Foreground)
3091     Завершает вызов без значения
3093   Ветка default
3094     Завершает вызов без значения
```

<a id="sym-214199"></a>

## FIKRetargetRelativeIKOp::DebugDrawBodyCoords

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 3099 · function

```
void FIKRetargetRelativeIKOp::DebugDrawBodyCoords(FPrimitiveDrawInterface * InPDI,const FTransform & BaseTransform,double Scale,const TArray<FDebugBodyTfmInfo> & BodyTfms) const
```

AST · строки 3099–3118

```
3102 Объявляет — const float MaxScale = 1.0f;
3103 Объявляет — const float CoordSize = 10.0f * FMath::Min(MaxScale, static_cast<float>(Scale));
3104 Объявляет — const float CoordThickness = 0.5f * FMath::Min(MaxScale, static_cast<float>(Scale));
3106 Перебор — for (const FDebugBodyTfmInfo& BodyTfm : BodyTfms)
3109   Объявляет — FVector StartV = BaseTransform.TransformPosition(BodyTfm.Center);
3110   Объявляет — FVector CoordX = BaseTransform.TransformPosition(BodyTfm.TfmX);
3111   Объявляет — FVector CoordY = BaseTransform.TransformPosition(BodyTfm.TfmY);
3112   Объявляет — FVector CoordZ = BaseTransform.TransformPosition(BodyTfm.TfmZ);
3114   Вызывает InPDI->DrawLine(StartV, CoordX, FLinearColor::Red, SDPG_Foreground, CoordThickness)
3115   Вызывает InPDI->DrawLine(StartV, CoordY, FLinearColor::Green, SDPG_Foreground, CoordThickness)
3116   Вызывает InPDI->DrawLine(StartV, CoordZ, FLinearColor::Blue, SDPG_Foreground, CoordThickness)
```

<a id="sym-214200"></a>

## FIKRetargetRelativeIKOp::UpdateDebugInfo

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 3120 · function

```
void FIKRetargetRelativeIKOp::UpdateDebugInfo(double SourceScale,const TArray<FTransform> & SourcePose,const TArray<FTransform> & TargetPose,const FDebugRelativeIKDrawInfo & LocalDebugInfo)
```

AST · строки 3120–3202

```
3126 Если (!Settings.bDebugDraw)
3128   Завершает вызов без значения
3131 Объявляет — FScopeLock ScopeLock(&DebugDataMutex);
3133 Записывает в DebugDrawInfo.TargetDomainBones значение LocalDebugInfo.TargetDomainBones
3135 Записывает в DebugDrawInfo.TargetGoals значение LocalDebugInfo.TargetGoals
3136 Записывает в DebugDrawInfo.PairRetargetInfo значение LocalDebugInfo.PairRetargetInfo
3137 Записывает в DebugDrawInfo.SourcePairVerts значение LocalDebugInfo.SourcePairVerts
3138 Записывает в DebugDrawInfo.TargetPairVerts значение LocalDebugInfo.TargetPairVerts
3141 Вызывает DebugDrawInfo.SourceBodyInfo.Reset(CacheSourceEffectBones.Num())
3142 Вызывает DebugDrawInfo.TargetBodyInfo.Reset(CacheSourceEffectBones.Num())
3143 Цикл — for (int SourceEffectBoneIndex = 0; SourceEffectBoneIndex<CacheSourceEffectBones.Num(); SourceEffectBoneIndex++)
3145   Объявляет — FName SourceBoneName = CacheSourceEffectBones[SourceEffectBoneIndex];
3146   Объявляет — FName TargetBoneName = ApplyBodyMap(SourceBoneName);
3148   Если (CacheSourceSkelIndices.Contains(SourceBoneName))
3150     Объявляет — int32 SourcePoseIdx = CacheSourceSkelIndices[SourceBoneName];
3152     Объявляет — FTransform SourceScaleTfm{FQuat::Identity, FVector::ZeroVector, FVector(SourceScale)};
3153     Вызывает DebugDrawInfo.SourceBodyInfo.Emplace(SourceBoneName, SourceScale, SourceScaleTfm*SourcePose[SourcePoseIdx], OffsetTransformsForSourceBones(SourceBoneName))
3156   Если (CacheTargetSkelIndices.Contains(TargetBoneName))
3158     Объявляет — int32 TargetPoseIdx = CacheTargetSkelIndices[TargetBoneName];
3159     Вызывает DebugDrawInfo.TargetBodyInfo.Emplace(TargetBoneName, 1.0, TargetPose[TargetPoseIdx], FTransform::Identity)
3163 Вызывает DebugDrawInfo.SourceTfmInfo.Reset(CacheSourceEffectBones.Num())
3164 Вызывает DebugDrawInfo.TargetTfmInfo.Reset(CacheSourceEffectBones.Num())
3165 Цикл — for (int SourceEffectBoneIndex = 0; SourceEffectBoneIndex<CacheSourceEffectBones.Num(); SourceEffectBoneIndex++)
3167   Объявляет — FName SourceBoneName = CacheSourceEffectBones[SourceEffectBoneIndex];
3168   Объявляет — FName TargetBoneName = ApplyBodyMap(SourceBoneName);
3170   Если (CacheSourceSkelIndices.Contains(SourceBoneName))
3172     Объявляет — int32 SourcePoseIdx = CacheSourceSkelIndices[SourceBoneName];
3174     Объявляет — FBodyTransform SourceFullTfm;
3175     Объявляет — FTransform SourceBodyRot(OffsetTransformsForSourceBones(SourceBoneName).GetRotation());
3176     Вызывает ComputeSourceBodyTransform(SourceFullTfm, SourceBoneName, SourcePose[SourcePoseIdx], SourceScale)
3178     Объявляет — FVector SourceBodyCenter = ApplyBodyTransform(SourceFullTfm, FVector::ZeroVector);
3179     Объявляет — FVector SourceBodyX = ApplyBodyTransform(SourceFullTfm, SourceBodyRot.GetUnitAxis(EAxis::X));
3180     Объявляет — FVector SourceBodyY = ApplyBodyTransform(SourceFullTfm, SourceBodyRot.GetUnitAxis(EAxis::Y));
3181     Объявляет — FVector SourceBodyZ = ApplyBodyTransform(SourceFullTfm, SourceBodyRot.GetUnitAxis(EAxis::Z));
3183     Вызывает DebugDrawInfo.SourceTfmInfo.Emplace(SourceBodyCenter, SourceBodyX, SourceBodyY, SourceBodyZ)
3186   Если (CacheTargetSkelIndices.Contains(TargetBoneName))
3188     Объявляет — int32 TargetPoseIdx = CacheTargetSkelIndices[TargetBoneName];
3190     Объявляет — FBodyTransform TargetFullTfm;
3191     Объявляет — FTransform SourceBodyRot(OffsetTransformsForSourceBones(SourceBoneName).GetRotation());
3192     Вызывает ComputeTargetBodyTransform(TargetFullTfm, SourceBoneName, TargetPose[TargetPoseIdx])
3194     Объявляет — FVector TargetBodyCenter = ApplyBodyTransform(TargetFullTfm, FVector::ZeroVector);
3195     Объявляет — FVector TargetBodyX = ApplyBodyTransform(TargetFullTfm, SourceBodyRot.GetUnitAxis(EAxis::X));
3196     Объявляет — FVector TargetBodyY = ApplyBodyTransform(TargetFullTfm, SourceBodyRot.GetUnitAxis(EAxis::Y));
3197     Объявляет — FVector TargetBodyZ = ApplyBodyTransform(TargetFullTfm, SourceBodyRot.GetUnitAxis(EAxis::Z));
3199     Вызывает DebugDrawInfo.TargetTfmInfo.Emplace(TargetBodyCenter, TargetBodyX, TargetBodyY, TargetBodyZ)
```

<a id="sym-214201"></a>

## FIKRetargetRelativeIKOp::ResetDebugInfo

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 3204 · function

```
void FIKRetargetRelativeIKOp::ResetDebugInfo()
```

AST · строки 3204–3219

```
3206 Объявляет — FScopeLock ScopeLock(&DebugDataMutex);
3208 Вызывает DebugDrawInfo.SourcePairVerts.Reset()
3209 Вызывает DebugDrawInfo.TargetPairVerts.Reset()
3211 Вызывает DebugDrawInfo.SourceBodyInfo.Reset()
3212 Вызывает DebugDrawInfo.TargetBodyInfo.Reset()
3214 Вызывает DebugDrawInfo.SourceTfmInfo.Reset()
3215 Вызывает DebugDrawInfo.TargetTfmInfo.Reset()
3217 Вызывает DebugDrawInfo.PairRetargetInfo.Reset()
3218 Вызывает DebugDrawInfo.TargetGoals.Reset()
```

<a id="sym-214202"></a>

## UIKRetargetRelativeIKController::GetSettings

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 3223 · function

```
FIKRetargetRelativeIKOpSettings UIKRetargetRelativeIKController::GetSettings()
```

AST · строки 3223–3226

```
3225 Возвращает *reinterpret_cast<FIKRetargetRelativeIKOpSettings*>(OpSettingsToControl)
```

<a id="sym-214203"></a>

## UIKRetargetRelativeIKController::SetSettings

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOp.cpp, строка 3228 · function

```
void UIKRetargetRelativeIKController::SetSettings(FIKRetargetRelativeIKOpSettings InSettings)
```

Передаёт управление OpSettingsToControl->CopySettingsAtRuntime с аргументами &InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 3228–3231

```
3230 Вызывает OpSettingsToControl->CopySettingsAtRuntime(&InSettings)
```

<a id="sym-214204"></a>

## FRelativeIKOpModule::StartupModule

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOpModule.cpp, строка 7 · function

```
void FRelativeIKOpModule::StartupModule()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-214205"></a>

## FRelativeIKOpModule::ShutdownModule

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativeIKOpModule.cpp, строка 11 · function

```
void FRelativeIKOpModule::ShutdownModule()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-214206"></a>

## RationalSmoothStepdown

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 30 · prototype

```
double RationalSmoothStepdown(double Distance,double DistThreshold,double DistHalfPointLambda)
```

Комментарий исходника

```
TODO: Merge this into solver when we put this stuff together
```

<a id="sym-214207"></a>

## FIKRetargetPelvicMotionOpSettings::GetControllerType

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 32 · function

```
const UClass * FIKRetargetPelvicMotionOpSettings::GetControllerType() const
```

Возвращает результат UIKRetargetRelativeIKController::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает UIKRetargetRelativeIKController::StaticClass()
```

<a id="sym-214208"></a>

## FIKRetargetPelvicMotionOpSettings::CopySettingsAtRuntime

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 37 · function

```
void FIKRetargetPelvicMotionOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

AST · строки 37–45

```
39 Объявляет — static TArray<FName> PropertiesToIgnore = {};
40 Вызывает FIKRetargetOpBase::CopyStructProperties( FIKRetargetPelvicMotionOpSettings::StaticStruct(), InSettingsToCopyFrom, this, PropertiesToIgnore)
```

<a id="sym-214209"></a>

## FIKRetargetPelvicMotionOp::Initialize

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 47 · function

```
bool FIKRetargetPelvicMotionOp::Initialize(const FIKRetargetProcessor & InProcessor,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & InLog)
```

AST · строки 47–108

```
54 Записывает в bIsInitialized значение false
56 Записывает в TargetPhysicsAsset значение Settings.TargetPhysicsAssetOverride
57 Если (!TargetPhysicsAsset)
59   Вызывает InLog.LogWarning( FText::Format( LOCTEXT("MissingPhysicsAssets", "{0}: Target Physics Asset must be specified. "), FText::FromName(GetName())))
61   Возвращает false
64 Объявляет — int32 TargetPelvisIndex = InTargetSkeleton.FindBoneIndexByName(Settings.TargetPelvicBone);
65 Если (Settings.TargetPelvicBone == NAME_None || TargetPelvisIndex == INDEX_NONE)
67   Вызывает InLog.LogWarning( FText::Format( LOCTEXT("InvalidPelvicBone", "{0}: Valid pelvic bone must be specified. "), FText::FromName(GetName())))
69   Возвращает false
72 Записывает в SourcePelvicBone значение NAME_None
73 Если (InSourceSkeleton.FindBoneIndexByName(Settings.TargetPelvicBone) != INDEX_NONE)
75   Записывает в SourcePelvicBone значение Settings.TargetPelvicBone
77 Иначе
79   Перебор — for (const TTuple<FName,FName>& BoneMap : Settings.BodyMapping)
81     Если (BoneMap.Value == Settings.TargetPelvicBone)
83       Записывает в SourcePelvicBone значение BoneMap.Key
90 Если (SourcePelvicBone == NAME_None || ApplyBodyMap(SourcePelvicBone) != Settings.TargetPelvicBone)
92   Вызывает InLog.LogWarning( FText::Format( LOCTEXT("InvalidPelvicMapping", "{0}: Valid source/target mapping for pelvic bone must be specified. "), FText::FromName(GetName())))
94   Возвращает false
97 Вызывает UpdateCacheSkelInfo(InSourceSkeleton, InTargetSkeleton)
100 Вызывает InitializePinData(InProcessor)
103 Записывает в MontageInstance значение nullptr
104 Записывает в CacheSourceAnimSequence значение nullptr
106 Записывает в bIsInitialized значение true
107 Возвращает bIsInitialized
```

<a id="sym-214210"></a>

## FIKRetargetPelvicMotionOp::Run

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 110 · function

```
void FIKRetargetPelvicMotionOp::Run(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

AST · строки 110–225

```
116 Ветка препроцессора — #if WITH_EDITOR
117   Вызывает ResetDebugInfo()
120 Если (InProcessor.IsIKForcedOff())
122   Завершает вызов без значения
125 Если (!bIsInitialized || !CacheSourceAnimSequence || AnimSeqPlayHead < 0.0f)
127   Завершает вызов без значения
131 Объявляет — FDebugRelativeIKDrawInfo LocalDebugInfo;
132 Объявляет — TArray<FDebugRelativeTargetPairSpace> LocalTargetPairSpaces;
135 Объявляет — int32 NumPropPairs = (CachedPropNotifyInfo) ? CachedPropNotifyInfo->bPropsPairsIsParentDominates.Num() : 0;
137 Объявляет — int32 TotalPairs = NumPropPairs;
140 Объявляет — int32 NumPropBones = (CachedPropNotifyInfo) ? CachedPropNotifyInfo->PropsPairs.Num() : 0;
142 Объявляет — int32 TotalBodies = NumPropBones;
144 Если ( TotalBodies == 0 )
146   Завершает вызов без значения
149 Ветка препроцессора — #if WITH_EDITOR
150   Вызывает LocalDebugInfo.SourcePairVerts.Reserve(TotalPairs)
151   Вызывает LocalDebugInfo.TargetPairVerts.Reserve(TotalPairs)
153   Вызывает LocalTargetPairSpaces.SetNumZeroed(TotalBodies)
157 Вызывает CachePinBoneTransforms(InProcessor, InSourceGlobalPose, OutTargetGlobalPose)
159 Объявляет — const double SourceScale = InProcessor.GetSourceScaleFactor();
168 Если (CachedPropNotifyInfo)
170   Объявляет — int32 NumPropSamples = CachedPropNotifyInfo->NumSamples;
171   Объявляет — TConstArrayView<FVector3f> FramePropView = ApplyTemporalSmoothing(AnimSeqPlayHead, PropSampleRate, NumPropSamples, NumPropBones, CachedPropNotifyInfo->PropsPairsLocalReference);
172   Вызывает ComputeFramePropSpaces(SourceScale, InSourceGlobalPose, OutTargetGlobalPose, CachePropPairOffset, FramePropView, LocalDebugInfo, LocalTargetPairSpaces)
175 Вызывает LocalDebugInfo.TargetGoals.Reserve(CacheSourceBodyEffectVertIdx.Num())
178 Вызывает ApplyAverageBodyPairTargets(OutTargetGlobalPose, InProcessor, LocalDebugInfo, LocalTargetPairSpaces)
182 Перебор — for (const FRelativeIKPinBoneData& PinData : CachePinBoneData)
184   Объявляет — FName SourcePinBone = PinData.SourceBone;
185   Объявляет — FName TargetPinBone = PinData.TargetBone;
186   Если (!CacheSourceSkelIndices.Contains(SourcePinBone) || !CacheTargetSkelIndices.Contains(TargetPinBone))
188     Переходит к следующей итерации — continue;
191   Объявляет — int32 TargetBoneIdx = CacheTargetSkelIndices[TargetPinBone];
192   Объявляет — int32 CachePropIdx = CachePinSourcePropBones.Find(SourcePinBone);
193   Если (CachePrevPinTargetPropTransforms.IsValidIndex(CachePropIdx))
195     Записывает в OutTargetGlobalPose[TargetBoneIdx] значение CachePrevPinTargetPropTransforms[CachePropIdx]
199 Ветка препроцессора — #if WITH_EDITOR
200   Вызывает LocalDebugInfo.TargetDomainBones.Reset(CacheSourceEffectBones.Num())
212   Цикл — for (int PairIdx=0; PairIdx<NumPropPairs; PairIdx++)
214     Если (CachedPropNotifyInfo->bPropsPairsIsParentDominates[PairIdx])
216       Объявляет — FName DomainBody = ApplyBodyMap(CachedPropNotifyInfo->PropsPairs[2*PairIdx+1]);
217       Если (!LocalDebugInfo.TargetDomainBones.Contains(DomainBody))
219         Вызывает LocalDebugInfo.TargetDomainBones.Add(DomainBody)
223   Вызывает UpdateDebugInfo(SourceScale, InSourceGlobalPose, OutTargetGlobalPose, LocalDebugInfo)
```

<a id="sym-214211"></a>

## FIKRetargetPelvicMotionOp::ComputeFramePropSpaces

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 227 · function

```
void FIKRetargetPelvicMotionOp::ComputeFramePropSpaces(double SourceScale,const TArray<FTransform> & SourcePose,const TArray<FTransform> & TargetPose,int32 PairOffset,TConstArrayView<FVector3f> FramePointView,FDebugRelativeIKDrawInfo & DebugInfo,TArray<FDebugRelativeTargetPairSpace> & DebugPairSpaces)
```

AST · строки 227–381

```
236 Объявляет — int32 PairCount = CachedPropNotifyInfo->bPropsPairsIsParentDominates.Num();
237 Если (PairCount <= 0)
239   Завершает вызов без значения
242 Объявляет — FTransform SourceScaleTfm(FQuat::Identity, FVector::ZeroVector, FVector(SourceScale));
243 Объявляет — const double InvSourceScale = (Settings.bIgnoreSourceScale) ? 1.0 / SourceScale : 1.0;
245 Объявляет — const double RetargetContactAlpha = FMath::Clamp(Settings.RetargetContactAlpha, 0.0, 1.0);
246 Объявляет — const double RetargetSpringAlpha = FMath::Clamp(Settings.RetargetSpringAlpha, 0.0, 1.0);
248 Объявляет — int32 PelvicEffectIdx = CacheSourceEffectBones.Find(SourcePelvicBone);
249 Если (PelvicEffectIdx == INDEX_NONE)
251   Завершает вызов без значения
255 Перебор — for (int32 OutEffectIdx : CacheSourceBodyEffectVertIdx[PelvicEffectIdx])
257   Объявляет — int32 OutPairIdx = OutEffectIdx / 2;
258   Объявляет — int32 PairIdx = OutPairIdx - PairOffset;
259   Если (!CachedPropNotifyInfo->bPropsPairsIsParentDominates.IsValidIndex(PairIdx))
261     Переходит к следующей итерации — continue;
264   Вызывает FrameBoneConstraints[2*OutPairIdx].Reset()
265   Вызывает FrameBoneConstraints[2*OutPairIdx+1].Reset()
267   Объявляет — FName SourcePropBone = CachedPropNotifyInfo->PropsPairs[2 * PairIdx];
268   Объявляет — FName TargetPropBone = ApplyBodyMap(SourcePropBone);
269   Объявляет — FName SourceBodyBone = CachedPropNotifyInfo->PropsPairs[2*PairIdx + 1];
270   Объявляет — FName TargetBodyBone = ApplyBodyMap(SourceBodyBone);
272   Если (TargetPropBone == NAME_None || !CacheSourceSkelIndices.Contains(SourcePropBone) || !CacheTargetSkelIndices.Contains(TargetPropBone) )
274     Переходит к следующей итерации — continue;
277   Если (TargetBodyBone == NAME_None || !CacheSourceSkelIndices.Contains(SourceBodyBone) || !CacheTargetSkelIndices.Contains(TargetBodyBone))
279     Переходит к следующей итерации — continue;
282   Если (!HasBoneDelta(TargetPropBone) || !HasBoneDelta(TargetBodyBone))
284     Переходит к следующей итерации — continue;
287   Объявляет — int32 SourcePropPoseIdx = CacheSourceSkelIndices[SourcePropBone];
288   Объявляет — int32 SourceBodyPoseIdx = CacheSourceSkelIndices[SourceBodyBone];
293   Объявляет — FVector SourceBoneBakePropV(FramePointView[2*PairIdx]);
294   Объявляет — FVector SourceBoneBakeBodyV(FramePointView[2*PairIdx+1]);
296   Объявляет — FTransform SourcePropTfm = SourceScaleTfm * SourcePose[SourcePropPoseIdx];
297   Объявляет — FBodyTransform SourceBodyTfm;
298   Вызывает ComputeSourceBodyTransform(SourceBodyTfm, SourceBodyBone, SourcePose[SourceBodyPoseIdx], SourceScale)
300   Объявляет — FVector SourcePropCompV = SourcePropTfm.TransformPosition(SourceBoneBakePropV);
301   Объявляет — FVector SourceBodyCompV = ApplyBodyTransform(SourceBodyTfm, SourceBoneBakeBodyV);
306   Объявляет — FVector RescaleSourcePropV = InvSourceScale * SourcePropCompV;
307   Объявляет — FVector RescaleSourceBodyV = InvSourceScale * SourceBodyCompV;
309   Объявляет — double SourceVDist = FVector::Distance(RescaleSourcePropV, RescaleSourceBodyV);
310   Объявляет — double LinearWeight = FMath::Clamp(1.0 - (SourceVDist / Settings.DistanceThreshold), 0.0, 1.0);
311   Объявляет — double Weight = GetDistanceWeight(Settings.DistanceWeightMode, SourceVDist, Settings.DistanceThreshold, Settings.DistHalfPointLambda);
314   Объявляет — FVector SourcePropV_B = InverseBodyTransform(SourceBodyTfm, SourcePropCompV);
315   Объявляет — FVector SourceBodyV_P = SourcePropTfm.InverseTransformPosition(SourceBodyCompV);
319   Объявляет — int32 TargetPropPoseIdx = CacheTargetSkelIndices[TargetPropBone];
320   Объявляет — int32 TargetBodyPoseIdx = CacheTargetSkelIndices[TargetBodyBone];
322   Объявляет — FTransform TargetPropBoneDelta = GetTargetBoneDelta(TargetPropBone);
324   Объявляет — FTransform TargetPropTfm = TargetPropBoneDelta * TargetPose[TargetPropPoseIdx];
325   Объявляет — FBodyTransform TargetBodyTfm;
326   Вызывает ComputeTargetBodyTransform(TargetBodyTfm, TargetBodyBone, TargetPose[TargetBodyPoseIdx])
329   Объявляет — FVector TargetPropCompV_P = TargetPropTfm.TransformPosition(SourceBoneBakePropV);
330   Объявляет — FVector TargetPropCompV_B = ApplyBodyTransform(TargetBodyTfm, SourcePropV_B);
333   Объявляет — FVector TargetBodyCompV_B = ApplyBodyTransform(TargetBodyTfm, SourceBoneBakeBodyV);
334   Объявляет — FVector TargetBodyCompV_P = TargetPropTfm.TransformPosition(SourceBodyV_P);
337   Объявляет — FVector TargetSpring_P = FMath::Lerp(TargetPropCompV_P,TargetBodyCompV_P, RetargetSpringAlpha);
338   Объявляет — FVector TargetSpring_B = FMath::Lerp(TargetPropCompV_B, TargetBodyCompV_B, RetargetSpringAlpha);
341   Объявляет — FVector TargetOffsetVec = TargetSpring_P - TargetSpring_B;
343   Объявляет — FVector TargetPropBoneLoc = TargetPose[TargetPropPoseIdx].GetLocation();
344   Объявляет — FVector TargetBodyBoneLoc = TargetPose[TargetBodyPoseIdx].GetLocation();
346   Объявляет — FDoubleInterval FeasibleRange_P(0.0, 1.0);
347   Объявляет — FDoubleInterval FeasibleRange_B(0.0, 1.0);
350   Объявляет — double ContactBlendWeight = Settings.RetargetContactAlpha;
351   Объявляет — double FeasibilityWeight_B = FMath::Lerp(FeasibleRange_B.Min, FeasibleRange_B.Max, ContactBlendWeight);
352   Объявляет — double FeasibilityWeight_P = 0.0;
354   Объявляет — FVector WeightedTargetOffset_B = TargetOffsetVec * FeasibilityWeight_B;
355   Объявляет — FVector WeightedTargetOffset_P = -TargetOffsetVec * FeasibilityWeight_P;
357   Записывает в FrameBoneConstraints[2*OutPairIdx].Offset значение WeightedTargetOffset_P
358   Записывает в FrameBoneConstraints[2*OutPairIdx+1].Offset значение WeightedTargetOffset_B
359   Записывает в FrameBoneConstraints[2*OutPairIdx].Weight значение Weight
360   Записывает в FrameBoneConstraints[2*OutPairIdx+1].Weight значение Weight
362   Ветка препроцессора — #if WITH_EDITOR
364     Если (Settings.bDebugDraw)
366       Вызывает DebugInfo.SourcePairVerts.Add({SourcePropCompV, SourceBodyCompV, false, FVector::ZeroVector, FVector::ZeroVector, Weight})
367       Если (Settings.DebugFullRetargetPairBones.Contains(TargetPropBone))
369         Вызывает DebugInfo.TargetPairVerts.Add({TargetPropCompV_P, TargetBodyCompV_B, true,TargetBodyCompV_P, TargetPropCompV_B, Weight})
371       Иначе
373         Вызывает DebugInfo.TargetPairVerts.Add({TargetPropCompV_P, TargetBodyCompV_B, false, FVector::ZeroVector, FVector::ZeroVector, Weight})
376       Записывает в DebugPairSpaces[2*OutPairIdx] значение FDebugRelativeTargetPairSpace{TargetPropCompV_P, TargetPropCompV_P-TargetOffsetVec, FeasibilityWeight_P, FeasibleRange_P}
377       Записывает в DebugPairSpaces[2*OutPairIdx+1] значение FDebugRelativeTargetPairSpace{TargetBodyCompV_B, TargetBodyCompV_B+TargetOffsetVec, FeasibilityWeight_B, FeasibleRange_B}
```

<a id="sym-214212"></a>

## FIKRetargetPelvicMotionOp::InitializePinData

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 383 · function

```
void FIKRetargetPelvicMotionOp::InitializePinData(const FIKRetargetProcessor & Processor)
```

AST · строки 383–435

```
386 Объявляет — const FRetargetSkeleton& SourceSkeleton = Processor.GetSkeleton(ERetargetSourceOrTarget::Source);
387 Объявляет — const FRetargetSkeleton& TargetSkeleton = Processor.GetSkeleton(ERetargetSourceOrTarget::Target);
390 Объявляет — const TArray<FTransform>& SourceRetargetRefPose = SourceSkeleton.RetargetPoses.GetGlobalRetargetPose();
391 Объявляет — const TArray<FTransform>& TargetRetargeRefPose = TargetSkeleton.RetargetPoses.GetGlobalRetargetPose();
393 Вызывает CachePinBoneData.Reset(Settings.CheckPropBones.Num())
394 Перебор — for (const FPinBoneSettings& PinBoneInfo : Settings.CheckPropBones)
396   Объявляет — FName SourceBoneName = PinBoneInfo.SourceBoneName;
397   Объявляет — FName TargetBoneName = ApplyBodyMap(SourceBoneName);
398   Если (TargetBoneName == NAME_None)
400     Переходит к следующей итерации — continue;
403   Вызывает UpdateSourceBoneMap(SourceBoneName)
404   Вызывает UpdateTargetBoneMap(TargetBoneName)
406   Если (!CacheSourceSkelIndices.Contains(SourceBoneName) || !CacheTargetSkelIndices.Contains(TargetBoneName))
408     Переходит к следующей итерации — continue;
412   Объявляет — int32 PropBoneIdx = CacheSourceSkelIndices[SourceBoneName];
413   Объявляет — int32 TargetBoneIdx = CacheTargetSkelIndices[TargetBoneName];
415   Объявляет — FTransform PropBoneParentRefPoseGlobal = GetParentTransform(SourceSkeleton, PropBoneIdx, SourceRetargetRefPose);
416   Объявляет — FTransform PropBoneRefPoseGlobal = SourceRetargetRefPose[PropBoneIdx];
418   Объявляет — FTransform TargetBoneParentRefPoseGlobal = GetParentTransform(TargetSkeleton, TargetBoneIdx, TargetRetargeRefPose);
419   Объявляет — FTransform TargetBoneRefPoseGlobal = TargetRetargeRefPose[TargetBoneIdx];
421   Объявляет — FRelativeIKPinBoneData PinData;
422   Записывает в PinData.TranslationMode значение PinBoneInfo.TranslationMode
423   Записывает в PinData.RotationMode значение PinBoneInfo.RotationMode
425   Записывает в PinData.SourceBone значение SourceBoneName
426   Записывает в PinData.TargetBone значение TargetBoneName
428   Записывает в PinData.SourceTargetOffsetTfm значение PropBoneRefPoseGlobal.GetRelativeTransform(TargetBoneRefPoseGlobal)
429   Записывает в PinData.SourceLocalRefTfm значение PropBoneParentRefPoseGlobal.GetRelativeTransform(PropBoneRefPoseGlobal)
430   Записывает в PinData.TargetLocalRefTfm значение TargetBoneParentRefPoseGlobal.GetRelativeTransform(TargetBoneRefPoseGlobal)
431   Записывает в PinData.RefRotDelta значение TargetBoneRefPoseGlobal.GetRotation() * PropBoneRefPoseGlobal.GetRotation().Inverse()
433   Вызывает CachePinBoneData.Add(PinData)
```

<a id="sym-214213"></a>

## FIKRetargetPelvicMotionOp::CachePinBoneTransforms

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 437 · function

```
void FIKRetargetPelvicMotionOp::CachePinBoneTransforms(const FIKRetargetProcessor & Processor,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

AST · строки 437–465

```
442 Вызывает CachePrevPinTargetPropTransforms.SetNumZeroed(CachePinSourcePropBones.Num())
443 Перебор — for (const FRelativeIKPinBoneData& PinData : CachePinBoneData)
445   Объявляет — FName SourcePropBone = PinData.SourceBone;
447   Объявляет — int32 CachePropIdx = CachePinSourcePropBones.Find(SourcePropBone);
448   Если (CachePropIdx == INDEX_NONE)
450     Переходит к следующей итерации — continue;
453   Объявляет — FName TargetPropBone = ApplyBodyMap(SourcePropBone);
454   Если (!CacheSourceSkelIndices.Contains(SourcePropBone) || !CacheTargetSkelIndices.Contains(TargetPropBone))
456     Переходит к следующей итерации — continue;
459   Объявляет — int32 TargetBoneIdx = CacheTargetSkelIndices[TargetPropBone];
460   Записывает в CachePrevPinTargetPropTransforms[CachePropIdx] значение OutTargetGlobalPose[TargetBoneIdx]
461   Объявляет — FTransform OutGlobalTransform = ComputePinBoneTransform(PinData, Processor, InSourceGlobalPose, OutTargetGlobalPose);
463   Записывает в OutTargetGlobalPose[TargetBoneIdx] значение OutGlobalTransform
```

<a id="sym-214214"></a>

## FIKRetargetPelvicMotionOp::ComputePinBoneTransform

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 467 · function

```
FTransform FIKRetargetPelvicMotionOp::ComputePinBoneTransform(const FRelativeIKPinBoneData & PinData,const FIKRetargetProcessor & Processor,const TArray<FTransform> & InSourceGlobalPose,const TArray<FTransform> & OutTargetGlobalPose)
```

AST · строки 467–572

```
473 Объявляет — int32 SourceBoneIdx = CacheSourceSkelIndices[PinData.SourceBone];
474 Объявляет — int32 TargetBoneIdx = CacheTargetSkelIndices[PinData.TargetBone];
476 Объявляет — const FRetargetSkeleton& SourceSkeleton = Processor.GetSkeleton(ERetargetSourceOrTarget::Source);
477 Объявляет — const FRetargetSkeleton& TargetSkeleton = Processor.GetSkeleton(ERetargetSourceOrTarget::Target);
479 Объявляет — const FTransform& SourceTransform = InSourceGlobalPose[SourceBoneIdx];
480 Объявляет — FTransform TargetTransform = SourceTransform;
483 Объявляет — auto GetSourceLocalBoneVector = [SourceSkeleton, SourceBoneIdx, InSourceGlobalPose]() { const FTransform& SourceTransform = InSourceGlobalPose[SourceBoneIdx]; const FTransform& ParentTransform = GetParentTransform(SourceSkeleton, SourceBoneIdx, InSourceGlobalPose); return SourceTransform.GetTranslation() - ParentTransform.GetTranslation(); };
491 Выбор ветви — switch (PinData.TranslationMode)
493   Ветка EPinBoneTranslationMode::CopyGlobalPosition
495     Вызывает TargetTransform.SetTranslation(SourceTransform.GetTranslation())
496     Выходит из ближайшего цикла или switch — break;
499   Ветка EPinBoneTranslationMode::CopyGlobalPositionAndMaintainOffset
501     Вызывает TargetTransform.SetTranslation((PinData.SourceTargetOffsetTfm * SourceTransform).GetTranslation())
502     Выходит из ближайшего цикла или switch — break;
505   Ветка EPinBoneTranslationMode::CopyLocalPosition
507     Объявляет — const FVector SourceLocalVector = GetSourceLocalBoneVector();
508     Объявляет — const FTransform& TargetParentTfm = GetParentTransform(TargetSkeleton, TargetBoneIdx, OutTargetGlobalPose);
509     Вызывает TargetTransform.SetTranslation(TargetParentTfm.GetTranslation() + SourceLocalVector)
510     Выходит из ближайшего цикла или switch — break;
513   Ветка EPinBoneTranslationMode::CopyLocalPositionRelativeOffset
515     Объявляет — const FVector SourceLocalVector = GetSourceLocalBoneVector();
516     Объявляет — double SourceBoneLength;
517     Объявляет — FVector SourceTranslationDir;
518     Вызывает SourceLocalVector.ToDirectionAndLength(SourceTranslationDir, SourceBoneLength)
520     Объявляет — const double RestPoseLengthDifference = PinData.TargetLocalRefTfm.GetTranslation().Size() - PinData.SourceLocalRefTfm.GetTranslation().Size();
521     Объявляет — const FVector SourceRelativeOffset = SourceTranslationDir * (SourceBoneLength + RestPoseLengthDifference);
523     Объявляет — const FTransform& ParentOfBoneToCopyToCurrent = GetParentTransform(TargetSkeleton, TargetBoneIdx, OutTargetGlobalPose);
524     Вызывает TargetTransform.SetTranslation(ParentOfBoneToCopyToCurrent.GetTranslation() + SourceRelativeOffset)
525     Выходит из ближайшего цикла или switch — break;
528   Ветка EPinBoneTranslationMode::CopyLocalPositionRelativeScaled
530     Объявляет — const FVector SourceLocalVector = GetSourceLocalBoneVector();
531     Объявляет — double SourceBoneLength;
532     Объявляет — FVector SourceTranslationDir;
533     Вызывает SourceLocalVector.ToDirectionAndLength(SourceTranslationDir, SourceBoneLength)
535     Объявляет — const double SourceRefBoneLength = PinData.SourceLocalRefTfm.GetTranslation().Size();
536     Объявляет — const double TargetRefBoneLength = PinData.TargetLocalRefTfm.GetTranslation().Size();
537     Объявляет — const double BoneLengthScaleFactor = (!FMath::IsNearlyZero(SourceRefBoneLength)) ? TargetRefBoneLength / SourceRefBoneLength : 0.0;
539     Объявляет — const FVector BoneToCopyFromRelativeOffset = SourceTranslationDir * (SourceBoneLength * BoneLengthScaleFactor);
541     Объявляет — const FTransform& ParentOfBoneToCopyToCurrent = GetParentTransform(TargetSkeleton, TargetBoneIdx, OutTargetGlobalPose);
542     Вызывает TargetTransform.SetTranslation(ParentOfBoneToCopyToCurrent.GetTranslation() + BoneToCopyFromRelativeOffset)
543     Выходит из ближайшего цикла или switch — break;
546   Ветка default
547     Вызывает ensureAlwaysMsgf(false, TEXT("Missing translation offset mode."))
548     Выходит из ближайшего цикла или switch — break;
552 Выбор ветви — switch (PinData.RotationMode)
554   Ветка EPinBoneRotationMode::CopyGlobalRotation
556     Вызывает TargetTransform.SetRotation(SourceTransform.GetRotation())
557     Выходит из ближайшего цикла или switch — break;
559   Ветка EPinBoneRotationMode::MaintainOffsetFromBoneToCopyFrom
562     Вызывает TargetTransform.SetRotation(PinData.RefRotDelta * SourceTransform.GetRotation())
563     Выходит из ближайшего цикла или switch — break;
566   Ветка default
567     Вызывает ensureAlwaysMsgf(false, TEXT("Missing rotation offset mode."))
568     Выходит из ближайшего цикла или switch — break;
571 Возвращает TargetTransform
```

<a id="sym-214215"></a>

## FIKRetargetPelvicMotionOp::ComputePinBoneTransform::__anon8b9238cd0102

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 484 · function

```
FIKRetargetPelvicMotionOp::ComputePinBoneTransform::__anon8b9238cd0102()
```

Лямбда AST · строки 484–488

```
483 Захват лямбды — [SourceSkeleton, SourceBoneIdx, InSourceGlobalPose]
485 Объявляет — const FTransform& SourceTransform = InSourceGlobalPose[SourceBoneIdx];
486 Объявляет — const FTransform& ParentTransform = GetParentTransform(SourceSkeleton, SourceBoneIdx, InSourceGlobalPose);
487 Возвращает SourceTransform.GetTranslation() - ParentTransform.GetTranslation()
```

<a id="sym-214216"></a>

## FIKRetargetPelvicMotionOp::GetParentTransform

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 574 · function

```
const FTransform & FIKRetargetPelvicMotionOp::GetParentTransform(const FRetargetSkeleton & Skeleton,const int32 BoneIndex,const TArray<FTransform> & InPose)
```

Границы Ctags · строки 574–583

```
576 Объявляет — int32 ParentIdx = Skeleton.GetParentIndex(BoneIndex);
577 Если (ParentIdx == INDEX_NONE)
579   Возвращает FTransform::Identity
582 Возвращает InPose[ParentIdx]
```

<a id="sym-214217"></a>

## FIKRetargetPelvicMotionOp::ApplyAverageBodyPairTargets

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 585 · function

```
void FIKRetargetPelvicMotionOp::ApplyAverageBodyPairTargets(TArray<FTransform> & OutTargetPose,FIKRetargetProcessor & InProcessor,FDebugRelativeIKDrawInfo & DebugInfo,TArray<FDebugRelativeTargetPairSpace> & DebugPairSpaces)
```

AST · строки 585–622

```
591 Объявляет — int32 FindEffectIdx = CacheSourceEffectBones.Find(SourcePelvicBone);
592 Если (!CacheSourceBodyEffectVertIdx.IsValidIndex(FindEffectIdx))
594   Завершает вызов без значения
597 Объявляет — TArray<int32>& EffectIndices = CacheSourceBodyEffectVertIdx[FindEffectIdx];
598 Если (EffectIndices.IsEmpty())
600   Завершает вызов без значения
603 Объявляет — FName SourceBoneName = CacheSourceEffectBones[FindEffectIdx];
604 Объявляет — FName TargetBoneName = ApplyBodyMap(SourceBoneName);
605 Если (!CacheTargetSkelIndices.Contains(TargetBoneName))
607   Завершает вызов без значения
610 Объявляет — int32 TargetBoneIdx = CacheTargetSkelIndices[TargetBoneName];
611 Объявляет — FTransform& TargetPelvicBonePose = OutTargetPose[TargetBoneIdx];
612 Объявляет — FVector BoneLoc = TargetPelvicBonePose.GetLocation();
614 Объявляет — FVector TargetOffset;
615 Объявляет — FVector TotalWeight = ComputeTargetWeightedOffset(TargetOffset, EffectIndices, BoneLoc, DebugInfo, DebugPairSpaces);
616 Если (FMath::IsNearlyZero(TotalWeight.GetMax()))
618   Завершает вызов без значения
621 Вызывает UpdateTargetPelvisBone(OutTargetPose, TargetBoneIdx, InProcessor, TotalWeight, TargetOffset)
```

<a id="sym-214218"></a>

## FIKRetargetPelvicMotionOp::UpdateTargetPelvisBone

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 624 · function

```
void FIKRetargetPelvicMotionOp::UpdateTargetPelvisBone(TArray<FTransform> & OutTargetPose,int32 TargetBoneIdx,FIKRetargetProcessor & InProcessor,const FVector & TargetWeight,const FVector & TargetGoalOffset)
```

AST · строки 624–646

```
631 Объявляет — FTransform PelvisTfm = OutTargetPose[TargetBoneIdx];
634 Объявляет — FVector GoalAlpha = FVector::Min(FVector::OneVector, TargetWeight*FMath::Clamp(Settings.ContributionSumWeight, 0.0f, 1.0f));
635 Объявляет — FVector TargetGoalLoc = PelvisTfm.GetLocation() + TargetGoalOffset * GoalAlpha;
638 Объявляет — bool bSetGoals = !Settings.bDebugDraw || !Settings.bDryRun;
639 Если (bSetGoals)
641   Вызывает PelvisTfm.SetLocation(TargetGoalLoc)
643   Объявляет — FTargetSkeleton& TargetSkeleton = InProcessor.GetTargetSkeleton();
644   Вызывает TargetSkeleton.SetGlobalTransformAndUpdateChildren(TargetBoneIdx, PelvisTfm, OutTargetPose)
```

<a id="sym-214219"></a>

## FIKRetargetPelvicMotionOp::ComputeTargetWeightedOffset

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 648 · function

```
FVector FIKRetargetPelvicMotionOp::ComputeTargetWeightedOffset(FVector & OutTargetOffset,const TArray<int32> & EffectIndices,const FVector & BoneLoc,FDebugRelativeIKDrawInfo & DebugInfo,TArray<FDebugRelativeTargetPairSpace> & DebugPairSpaces)
```

AST · строки 648–711

```
655 Объявляет — FVector TotalWeight = FVector::ZeroVector;
656 Записывает в OutTargetOffset значение FVector::ZeroVector
658 Ветка препроцессора — #if WITH_EDITOR
659   Если (Settings.bDebugDraw)
661     Вызывает DebugInfo.TargetGoals.AddDefaulted()
662     Записывает в DebugInfo.TargetGoals.Last().Goal значение FVector::ZeroVector
666 Перебор — for (int Index : EffectIndices)
668   Объявляет — const FRelativeIKFrameBoneConstraint& BoneConstraint = FrameBoneConstraints[Index];
669   Если (FMath::IsNearlyZero(BoneConstraint.Weight))
671     Переходит к следующей итерации — continue;
674   Объявляет — FVector TargetOffset = BoneConstraint.Offset;
675   Объявляет — FVector TargetWeight = FVector(BoneConstraint.Weight);
676   Если (BoneConstraint.ConstraintType == ERelativeIKFrameBoneConstraintType::Z)
678     Записывает в TargetWeight значение {0,0,BoneConstraint.Weight}
681   Обновляет OutTargetOffset операцией += с TargetWeight * TargetOffset
682   Обновляет TotalWeight операцией += с TargetWeight
684   Ветка препроцессора — #if WITH_EDITOR
685     Если (Settings.bDebugDraw)
688       Объявляет — FVector BoneTarget = TargetOffset + BoneLoc;
689       Вызывает DebugInfo.TargetGoals.Last().PairTargets.Add(BoneTarget)
690       Вызывает DebugInfo.PairRetargetInfo.Emplace(DebugPairSpaces[Index])
695 Объявляет — FVector InvWeight = { (FMath::IsNearlyZero(TotalWeight.X) ? 0.0 : 1.0 / TotalWeight.X), (FMath::IsNearlyZero(TotalWeight.Y) ? 0.0 : 1.0 / TotalWeight.Y), (FMath::IsNearlyZero(TotalWeight.Z) ? 0.0 : 1.0 / TotalWeight.Z), };
701 Обновляет OutTargetOffset операцией *= с InvWeight
703 Ветка препроцессора — #if WITH_EDITOR
704   Если (Settings.bDebugDraw)
706     Записывает в DebugInfo.TargetGoals.Last().Goal значение OutTargetOffset + BoneLoc
710 Возвращает TotalWeight
```

<a id="sym-214220"></a>

## FIKRetargetPelvicMotionOp::ApplyBodyMap

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 713 · function

```
FName FIKRetargetPelvicMotionOp::ApplyBodyMap(FName BodyName) const
```

AST · строки 713–721

```
715 Если (Settings.BodyMapping.IsEmpty() || !Settings.BodyMapping.Contains(BodyName))
717   Возвращает BodyName
720 Возвращает Settings.BodyMapping[BodyName]
```

<a id="sym-214221"></a>

## FIKRetargetPelvicMotionOp::HasBoneDelta

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 723 · function

```
bool FIKRetargetPelvicMotionOp::HasBoneDelta(FName TargetBoneName) const
```

Возвращает результат CacheMapBoneSourceTargetTfm.Contains с аргументами TargetBoneName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 723–726

```
725 Возвращает CacheMapBoneSourceTargetTfm.Contains(TargetBoneName)
```

<a id="sym-214222"></a>

## FIKRetargetPelvicMotionOp::GetTargetBoneDelta

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 728 · function

```
const FTransform & FIKRetargetPelvicMotionOp::GetTargetBoneDelta(FName TargetBoneName) const
```

Границы Ctags · строки 728–735

```
730 Если (!CacheMapBoneSourceTargetTfm.Contains(TargetBoneName))
732   Возвращает FTransform::Identity
734 Возвращает CacheMapBoneSourceTargetTfm[TargetBoneName]
```

<a id="sym-214223"></a>

## FIKRetargetPelvicMotionOp::OffsetTransformsForSourceBones

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 737 · function

```
const FTransform & FIKRetargetPelvicMotionOp::OffsetTransformsForSourceBones(FName SourceBoneName) const
```

Границы Ctags · строки 737–750

```
744 Если (CachedPropNotifyInfo && CachedPropNotifyInfo->OffsetTransformsForBones.Contains(SourceBoneName))
746   Возвращает CachedPropNotifyInfo->OffsetTransformsForBones[SourceBoneName]
749 Возвращает FTransform::Identity
```

<a id="sym-214224"></a>

## FIKRetargetPelvicMotionOp::ComputeSourceBodyTransform

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 752 · function

```
void FIKRetargetPelvicMotionOp::ComputeSourceBodyTransform(FBodyTransform & OutTransform,FName SourceBoneName,const FTransform & GlobalTfm,double SourceScale) const
```

AST · строки 752–762

```
754 Объявляет — FTransform BoneOffsetTfm = OffsetTransformsForSourceBones(SourceBoneName);
755 Объявляет — FQuat BodyRot = BoneOffsetTfm.GetRotation();
756 Объявляет — FVector BodyTrans = BoneOffsetTfm.GetTranslation() * SourceScale;
757 Объявляет — FVector BodyScale = BoneOffsetTfm.GetScale3D() * SourceScale;
759 Записывает в OutTransform.BoneToBody значение FTransform(BodyRot.Inverse())
760 Записывает в OutTransform.BodyScale значение BodyScale
761 Записывает в OutTransform.BodyToGlobal значение FTransform(BodyRot, BodyTrans) * GlobalTfm
```

<a id="sym-214225"></a>

## FIKRetargetPelvicMotionOp::ComputeTargetBodyTransform

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 764 · function

```
void FIKRetargetPelvicMotionOp::ComputeTargetBodyTransform(FBodyTransform & OutTransform,FName SourceBoneName,const FTransform & GlobalTfm) const
```

AST · строки 764–776

```
766 Объявляет — FName TargetBoneName = ApplyBodyMap(SourceBoneName);
768 Объявляет — FQuat BodyRot = GetBodyRotation(TargetPhysicsAsset, TargetBoneName);
769 Объявляет — FVector BodyTrans = GetBodyTranslation(TargetPhysicsAsset, TargetBoneName);
771 Объявляет — FVector BodyScale = GetBodyOrientedScale(TargetPhysicsAsset, TargetBoneName);
773 Записывает в OutTransform.BoneToBody значение GetTargetBoneDelta(TargetBoneName) * FTransform(BodyRot.Inverse())
774 Записывает в OutTransform.BodyScale значение BodyScale
775 Записывает в OutTransform.BodyToGlobal значение FTransform(BodyRot, BodyTrans) * GlobalTfm
```

<a id="sym-214226"></a>

## FIKRetargetPelvicMotionOp::ApplyBodyTransform

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 778 · function

```
FVector FIKRetargetPelvicMotionOp::ApplyBodyTransform(const FBodyTransform & Transform,const FVector & LocalPos)
```

AST · строки 778–785

```
780 Объявляет — const FTransform& BodyLocalTfm = Transform.BoneToBody;
781 Объявляет — const FVector& LocalScale = Transform.BodyScale;
782 Объявляет — const FTransform& GlobalTfm = Transform.BodyToGlobal;
784 Возвращает GlobalTfm.TransformPosition(BodyLocalTfm.TransformPositionNoScale(LocalPos) * LocalScale)
```

<a id="sym-214227"></a>

## FIKRetargetPelvicMotionOp::InverseBodyTransform

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 787 · function

```
FVector FIKRetargetPelvicMotionOp::InverseBodyTransform(const FBodyTransform & Transform,const FVector & GlobalPos)
```

AST · строки 787–794

```
789 Объявляет — const FTransform& BodyLocalTfm = Transform.BoneToBody;
790 Объявляет — const FVector& LocalScale = Transform.BodyScale;
791 Объявляет — const FTransform& GlobalTfm = Transform.BodyToGlobal;
793 Возвращает BodyLocalTfm.InverseTransformPositionNoScale(GlobalTfm.InverseTransformPosition(GlobalPos) / LocalScale)
```

<a id="sym-214228"></a>

## FIKRetargetPelvicMotionOp::ApplyTemporalSmoothing

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 796 · function

```
TConstArrayView<FVector3f> FIKRetargetPelvicMotionOp::ApplyTemporalSmoothing(float Time,float SampleRate,int32 NumSamples,int32 NumBodies,const TArray<FVector3f> & PairLocalVerts)
```

AST · строки 796–843

```
798 Если (NumSamples <= 0)
800   Возвращает {}
803 Объявляет — int32 SampleIdx = FMath::Clamp(static_cast<int32>(Time * SampleRate), 0, NumSamples-1);
806 Объявляет — const int32 MinSmoothIdx = FMath::Max(SampleIdx - Settings.TemporalSmoothingRadius, 0);
807 Объявляет — const int32 MaxSmoothIdx = FMath::Min(SampleIdx + Settings.TemporalSmoothingRadius,NumSamples-1) ;
809 Если (Settings.TemporalSmoothingRadius <= 0)
811   Объявляет — int32 SampleIdx2 = FMath::Clamp(SampleIdx+1, 0, NumSamples-1);
812   Если (SampleIdx == SampleIdx2)
814     Возвращает {PairLocalVerts.GetData() + NumBodies * SampleIdx, NumBodies}
817   Объявляет — float lambda = static_cast<float>(SampleIdx2) - Time * SampleRate;
818   Вызывает SmoothedPoints.SetNumUninitialized(NumBodies)
819   Цикл — for (int BodyIdx = 0; BodyIdx < NumBodies; ++BodyIdx)
821     Записывает в SmoothedPoints[BodyIdx] значение lambda * PairLocalVerts[NumBodies * SampleIdx + BodyIdx] + (1.f-lambda) * PairLocalVerts[NumBodies * SampleIdx2 + BodyIdx]
823   Возвращает SmoothedPoints
826 Вызывает SmoothedPoints.SetNumUninitialized(NumBodies)
827 Цикл — for (int BodyIdx = 0; BodyIdx < NumBodies; ++BodyIdx)
829   Записывает в SmoothedPoints[BodyIdx] значение FVector3f::Zero()
830   Объявляет — float SumWeight = 0.0f;
831   Цикл — for (int32 FrameIdx = MinSmoothIdx; FrameIdx <= MaxSmoothIdx; ++FrameIdx)
834     Объявляет — const float Sigma = 0.25f * static_cast<float>(Settings.TemporalSmoothingRadius);
835     Объявляет — const float SmoothDist = static_cast<float>(FrameIdx) - Time * SampleRate;
836     Объявляет — const float SmoothWeight = FMath::Exp(-0.5f*(SmoothDist*SmoothDist) / (Sigma*Sigma));
837     Обновляет SmoothedPoints[BodyIdx] операцией += с SmoothWeight * PairLocalVerts[NumBodies * FrameIdx + BodyIdx]
838     Обновляет SumWeight операцией += с SmoothWeight
840   Обновляет SmoothedPoints[BodyIdx] операцией /= с SumWeight
842 Возвращает SmoothedPoints
```

<a id="sym-214229"></a>

## FIKRetargetPelvicMotionOp::CalcReferenceShapeScale3D

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 845 · function

```
FVector FIKRetargetPelvicMotionOp::CalcReferenceShapeScale3D(FKShapeElem * ShapeElem)
```

AST · строки 845–886

```
847 Объявляет — FVector ElementScale3D = FVector::OneVector;
848 Выбор ветви — switch (ShapeElem->GetShapeType())
850   Ветка EAggCollisionShape::Sphere
852     Объявляет — FKSphereElem* SphereElem = static_cast<FKSphereElem*>(ShapeElem);
853     Записывает в ElementScale3D значение FVector(SphereElem->Radius)
854     Выходит из ближайшего цикла или switch — break;
857   Ветка EAggCollisionShape::Box
859     Объявляет — FKBoxElem* BoxElem = static_cast<FKBoxElem*>(ShapeElem);
860     Записывает в ElementScale3D значение FVector(BoxElem->X, BoxElem->Y, BoxElem->Z)
861     Выходит из ближайшего цикла или switch — break;
864   Ветка EAggCollisionShape::Sphyl
866     Объявляет — FKSphylElem* CapsuleElem = static_cast<FKSphylElem*>(ShapeElem);
867     Записывает в ElementScale3D значение FVector(CapsuleElem->Radius,CapsuleElem->Radius,CapsuleElem->Length * 0.5f + CapsuleElem->Radius)
868     Выходит из ближайшего цикла или switch — break;
871   Ветка EAggCollisionShape::Convex
874     Выходит из ближайшего цикла или switch — break;
876   Ветка default
879     Выходит из ближайшего цикла или switch — break;
883 Вызывает ensure(!ElementScale3D.IsNearlyZero())
885 Возвращает ElementScale3D
```

<a id="sym-214230"></a>

## FIKRetargetPelvicMotionOp::GetBodyRotation

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 888 · function

```
FQuat FIKRetargetPelvicMotionOp::GetBodyRotation(const UPhysicsAsset * PhysAsset,FName BoneName)
```

AST · строки 888–898

```
890 Объявляет — FKShapeElem* ShapeElem = FindBodyShape(PhysAsset, BoneName);
891 Если (!ShapeElem)
893   Возвращает FQuat::Identity
896 Объявляет — FTransform BodyTransform = ShapeElem->GetTransform();
897 Возвращает BodyTransform.GetRotation()
```

<a id="sym-214231"></a>

## FIKRetargetPelvicMotionOp::GetBodyTranslation

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 900 · function

```
FVector FIKRetargetPelvicMotionOp::GetBodyTranslation(const UPhysicsAsset * PhysAsset,FName BoneName)
```

AST · строки 900–910

```
902 Объявляет — FKShapeElem* ShapeElem = FindBodyShape(PhysAsset, BoneName);
903 Если (!ShapeElem)
905   Возвращает FVector::ZeroVector
908 Объявляет — FTransform BodyTransform = ShapeElem->GetTransform();
909 Возвращает BodyTransform.GetTranslation()
```

<a id="sym-214232"></a>

## FIKRetargetPelvicMotionOp::GetBodyOrientedScale

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 912 · function

```
FVector FIKRetargetPelvicMotionOp::GetBodyOrientedScale(const UPhysicsAsset * PhysAsset,FName BoneName)
```

AST · строки 912–921

```
914 Объявляет — FKShapeElem* ShapeElem = FindBodyShape(PhysAsset, BoneName);
915 Если (!ShapeElem)
917   Возвращает FVector::OneVector
920 Возвращает CalcReferenceShapeScale3D(ShapeElem)
```

<a id="sym-214233"></a>

## FIKRetargetPelvicMotionOp::FindBodyShape

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 923 · function

```
FKShapeElem * FIKRetargetPelvicMotionOp::FindBodyShape(const UPhysicsAsset * PhysAsset,FName BoneName)
```

AST · строки 923–931

```
925 Объявляет — int32 BodyIdx = PhysAsset->FindBodyIndex(BoneName);
926 Если (BodyIdx == INDEX_NONE)
928   Возвращает nullptr
930 Возвращает PhysAsset->SkeletalBodySetups[BodyIdx]->AggGeom.GetElement(0)
```

<a id="sym-214234"></a>

## FIKRetargetPelvicMotionOp::GetDistanceWeight

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 933 · function

```
double FIKRetargetPelvicMotionOp::GetDistanceWeight(EDistanceWeightMode DistanceWeightMode,double Distance,double DistThreshold,double DistHalfPointLambda)
```

AST · строки 933–953

```
935 Выбор ветви — switch (DistanceWeightMode)
937   Ветка EDistanceWeightMode::Linear
938     Возвращает RationalSmoothStepdown<1>(Distance, DistThreshold, DistHalfPointLambda)
939   Ветка EDistanceWeightMode::Quadratic
940     Возвращает RationalSmoothStepdown<2>(Distance, DistThreshold, DistHalfPointLambda)
941   Ветка EDistanceWeightMode::Cubic
942     Возвращает RationalSmoothStepdown<3>(Distance, DistThreshold, DistHalfPointLambda)
943   Ветка EDistanceWeightMode::Quartic
944     Возвращает RationalSmoothStepdown<4>(Distance, DistThreshold, DistHalfPointLambda)
945   Ветка default
946     Если (Distance > DistThreshold)
948       Возвращает 0.
950     Возвращает 1.
```

<a id="sym-214235"></a>

## FIKRetargetPelvicMotionOp::AnimGraphPreUpdateMainThread

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 955 · function

```
void FIKRetargetPelvicMotionOp::AnimGraphPreUpdateMainThread(USkeletalMeshComponent & SourceMeshComponent,USkeletalMeshComponent & TargetMeshComponent)
```

AST · строки 955–987

```
957 Если (!IsEnabled() || !bIsInitialized)
959   Завершает вызов без значения
962 Объявляет — const FAnimMontageInstance* PrevMontageInstance = MontageInstance;
963 Записывает в MontageInstance значение nullptr
965 Объявляет — UAnimInstance* SourceAnimInstance = SourceMeshComponent.GetAnimInstance();
966 Если (!SourceAnimInstance)
968   Завершает вызов без значения
971 Записывает в MontageInstance значение SourceAnimInstance->GetActiveMontageInstance()
972 Если (MontageInstance)
975   Если (MontageInstance == PrevMontageInstance)
977     Вызывает PreUpdateMontagePlayhead()
978     Завершает вызов без значения
981   Вызывает ResetCacheNotifyInfo()
982   Вызывает SetupRelativeIKNotifyInfoMontage()
983   Завершает вызов без значения
986 Вызывает UpdateRelativeIKNotifyInfoAnimSeq(SourceAnimInstance)
```

<a id="sym-214236"></a>

## FIKRetargetPelvicMotionOp::UpdateSourceBoneMap

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 989 · function

```
void FIKRetargetPelvicMotionOp::UpdateSourceBoneMap(FName SourceBoneName)
```

AST · строки 989–999

```
991 Объявляет — int32 SourceIdx = SourceBoneNames.Find(SourceBoneName);
992 Если (SourceIdx == INDEX_NONE)
994   Вызывает CacheSourceSkelIndices.Remove(SourceBoneName)
995   Завершает вызов без значения
998 Вызывает CacheSourceSkelIndices.Emplace(SourceBoneName, SourceIdx)
```

<a id="sym-214237"></a>

## FIKRetargetPelvicMotionOp::UpdateTargetBoneMap

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 1001 · function

```
void FIKRetargetPelvicMotionOp::UpdateTargetBoneMap(FName TargetBoneName)
```

AST · строки 1001–1011

```
1003 Объявляет — int32 TargetIdx = TargetBoneNames.Find(TargetBoneName);
1004 Если (TargetIdx == INDEX_NONE)
1006   Вызывает CacheTargetSkelIndices.Remove(TargetBoneName)
1007   Завершает вызов без значения
1010 Вызывает CacheTargetSkelIndices.Emplace(TargetBoneName, TargetIdx)
```

<a id="sym-214238"></a>

## FIKRetargetPelvicMotionOp::UpdateBoneMapTfm

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 1013 · function

```
void FIKRetargetPelvicMotionOp::UpdateBoneMapTfm(FName SourceBoneName,FName TargetBoneName)
```

AST · строки 1013–1028

```
1015 Объявляет — int32 SourceIdx = SourceBoneNames.Find(SourceBoneName);
1016 Объявляет — int32 TargetIdx = TargetBoneNames.Find(TargetBoneName);
1017 Если (SourceIdx == INDEX_NONE || TargetIdx == INDEX_NONE)
1019   Вызывает CacheMapBoneSourceTargetTfm.Remove(TargetBoneName)
1020   Завершает вызов без значения
1023 Объявляет — FQuat SourceRot = CacheSourceBoneInitTfm[SourceIdx].GetRotation();
1024 Объявляет — FQuat TargetInvRot = CacheTargetBoneInitTfm[TargetIdx].GetRotation().Inverse();
1026 Объявляет — FTransform TargetDelta = FTransform(TargetInvRot*SourceRot);
1027 Вызывает CacheMapBoneSourceTargetTfm.Emplace(TargetBoneName,TargetDelta)
```

<a id="sym-214239"></a>

## FIKRetargetPelvicMotionOp::UpdateCacheSkelInfo

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 1030 · function

```
void FIKRetargetPelvicMotionOp::UpdateCacheSkelInfo(const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton)
```

AST · строки 1030–1041

```
1032 Записывает в SourceBoneNames значение InSourceSkeleton.BoneNames
1033 Записывает в TargetBoneNames значение InTargetSkeleton.BoneNames
1035 Записывает в CacheSourceBoneInitTfm значение InSourceSkeleton.RetargetPoses.GetGlobalRetargetPose()
1036 Записывает в CacheTargetBoneInitTfm значение InTargetSkeleton.RetargetPoses.GetGlobalRetargetPose()
1039 Вызывает CacheSourceSkelIndices.Reset()
1040 Вызывает CacheTargetSkelIndices.Reset()
```

<a id="sym-214240"></a>

## FIKRetargetPelvicMotionOp::PreUpdateMontagePlayhead

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 1043 · function

```
void FIKRetargetPelvicMotionOp::PreUpdateMontagePlayhead()
```

AST · строки 1043–1058

```
1045 Если (!MontageInstance)
1047   Записывает в AnimSeqPlayHead значение -1.0f
1048   Завершает вызов без значения
1052 Объявляет — float MontageTime = MontageInstance->GetPosition();
1053 Записывает в AnimSeqPlayHead значение MontageTime - SegmentStartTime
1054 Если (MontageTime > SegmentEndTime)
1056   Записывает в AnimSeqPlayHead значение -1.0f
```

<a id="sym-214241"></a>

## FIKRetargetPelvicMotionOp::SetupRelativeIKNotifyInfoMontage

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 1060 · function

```
void FIKRetargetPelvicMotionOp::SetupRelativeIKNotifyInfoMontage()
```

AST · строки 1060–1094

```
1062 Записывает в CacheSourceAnimSequence значение nullptr
1063 Объявляет — UAnimMontage* Montage = MontageInstance->Montage;
1064 Если (!Montage)
1066   Завершает вызов без значения
1069 Перебор — for (const FSlotAnimationTrack& SlotTrack : Montage->SlotAnimTracks)
1071   Перебор — for (const FAnimSegment& Segment : SlotTrack.AnimTrack.AnimSegments)
1073     Объявляет — const TObjectPtr<UAnimSequenceBase>& SeqRef = Segment.GetAnimReference();
1074     Записывает в CacheSourceAnimSequence значение Cast<UAnimSequence>(SeqRef.Get())
1075     Если (!CacheSourceAnimSequence)
1077       Переходит к следующей итерации — continue;
1081     Перебор — for (const FAnimNotifyEvent& NotifyEvent : SeqRef->Notifies)
1083       Если (URelativePropsBakeAnimNotify* PropInfo = Cast<URelativePropsBakeAnimNotify>(NotifyEvent.Notify))
1085         Записывает в SegmentStartTime значение Segment.AnimStartTime
1086         Записывает в SegmentEndTime значение Segment.AnimEndTime
1087         Вызывает PreUpdateMontagePlayhead()
1088         Вызывает UpdateCachePropNotifyInfo(PropInfo)
1089         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-214242"></a>

## FIKRetargetPelvicMotionOp::UpdateRelativeIKNotifyInfoAnimSeq

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 1096 · function

```
void FIKRetargetPelvicMotionOp::UpdateRelativeIKNotifyInfoAnimSeq(UAnimInstance * SourceAnimInstance)
```

AST с фрагментами · строки 1096–1163

```
1099 Объявляет — TMap<FName, FAnimGroupInstance> SyncGroupTickRecords = SourceAnimInstance->GetSyncGroupMapRead();
1100 Объявляет — TArray<FAnimTickRecord> UngroupedTickRecords = SourceAnimInstance->GetUngroupedActivePlayersRead();
1103 Объявляет — float MaxBlend = -1.0f;
1104 Объявляет — const FAnimTickRecord* MaxNotifyRecord = nullptr;
1105 Объявляет — auto ProcessTickRecords = [&MaxBlend,&MaxNotifyRecord](const TArray<FAnimTickRecord>& ActivePlayers) { for (const FAnimTickRecord& ActivePlayer : ActivePlayers) { if ( ActivePlayer.EffectiveBlendWeight <= MaxBlend ) { continue; } if (UAnimSequence* Sequence = Cast<UAnimSequence>(ActivePlayer.SourceAsset)) { // Used to determine which notifies should we considered "active". check(ActivePlayer.DeltaTimeRecord->IsPreviousValid()) for (const FAnimNotifyEvent& NotifyEvent : Sequence->Notifies) { if (URelativePropsBakeAnimNotify* PropInfo = Cast<URelativePropsBakeAnimNotify>(NotifyEvent.Notify)) { MaxBlend = ActivePlayer.EffectiveBlendWeight; MaxNotifyRecord = &ActivePlayer; } } } } };
1130 Перебор — for (const TTuple<FName, FAnimGroupInstance>& SyncGroupPair : SyncGroupTickRecords)
1132   Вызывает ProcessTickRecords(SyncGroupPair.Value.ActivePlayers)
1136 Вызывает ProcessTickRecords(UngroupedTickRecords)
1138 Если (!MaxNotifyRecord)
1140   Записывает в CacheSourceAnimSequence значение nullptr
1141   Вызывает ResetCacheNotifyInfo()
1142   Завершает вызов без значения
1145 Записывает в AnimSeqPlayHead значение MaxNotifyRecord->DeltaTimeRecord->GetPrevious() + MaxNotifyRecord->DeltaTimeRecord->Delta
1146 Если (MaxNotifyRecord->SourceAsset == CacheSourceAnimSequence)
1148   Завершает вызов без значения
1151 Вызывает ResetCacheNotifyInfo()
1152 Записывает в CacheSourceAnimSequence значение Cast<UAnimSequence>(MaxNotifyRecord->SourceAsset)
1155 Перебор — for (const FAnimNotifyEvent& NotifyEvent : CacheSourceAnimSequence->Notifies)
1157   Если (URelativePropsBakeAnimNotify* PropInfo = Cast<URelativePropsBakeAnimNotify>(NotifyEvent.Notify))
1159     Вызывает UpdateCachePropNotifyInfo(PropInfo)
1160     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-214243"></a>

## FIKRetargetPelvicMotionOp::UpdateRelativeIKNotifyInfoAnimSeq::__anon8b9238cd0202

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 1106 · function

```
FIKRetargetPelvicMotionOp::UpdateRelativeIKNotifyInfoAnimSeq::__anon8b9238cd0202(const TArray<FAnimTickRecord>& ActivePlayers)
```

Лямбда AST с фрагментами · строки 1106–1127

```
1105 Захват лямбды — [&MaxBlend,&MaxNotifyRecord]
1107 Перебор — for (const FAnimTickRecord& ActivePlayer : ActivePlayers)
1109   Если ( ActivePlayer.EffectiveBlendWeight <= MaxBlend )
1111     Переходит к следующей итерации — continue;
1113   Если (UAnimSequence* Sequence = Cast<UAnimSequence>(ActivePlayer.SourceAsset))
1116     Вызывает check(ActivePlayer.DeltaTimeRecord->IsPreviousValid())
1117     Перебор — for (const FAnimNotifyEvent& NotifyEvent : Sequence->Notifies)
1119       Если (URelativePropsBakeAnimNotify* PropInfo = Cast<URelativePropsBakeAnimNotify>(NotifyEvent.Notify))
1121         Записывает в MaxBlend значение ActivePlayer.EffectiveBlendWeight
1122         Записывает в MaxNotifyRecord значение &ActivePlayer
```

<a id="sym-214244"></a>

## FIKRetargetPelvicMotionOp::ResetCacheNotifyInfo

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 1165 · function

```
void FIKRetargetPelvicMotionOp::ResetCacheNotifyInfo()
```

AST · строки 1165–1185

```
1167 Записывает в SegmentStartTime значение -1.0f
1168 Записывает в SegmentEndTime значение -1.0f
1170 Записывает в CachedPropNotifyInfo значение nullptr
1171 Записывает в CacheMeshPairOffset значение 0
1172 Записывает в CachePropPairOffset значение 0
1176 Вызывает CacheMapBoneSourceTargetTfm.Reset()
1177 Вызывает CacheSourceBodyEffectVertIdx.Reset()
1178 Вызывает CacheSourceEffectBones.Reset()
1180 Вызывает CacheBodyBones.Reset()
1181 Вызывает CachePairEffectBoneNames.Reset()
1182 Вызывает FrameBoneConstraints.Reset()
1184 Вызывает CachePinSourcePropBones.Reset()
```

<a id="sym-214245"></a>

## FIKRetargetPelvicMotionOp::UpdateCachePropNotifyInfo

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 1187 · function

```
void FIKRetargetPelvicMotionOp::UpdateCachePropNotifyInfo(URelativePropsBakeAnimNotify * NotifyInfo)
```

AST · строки 1187–1254

```
1189 Если (NotifyInfo->bPropsPairsIsParentDominates.IsEmpty())
1191   Завершает вызов без значения
1194 Если (!CachedPropNotifyInfo)
1196   Записывает в CachedPropNotifyInfo значение NotifyInfo
1198 Иначе
1200   Завершает вызов без значения
1202 Записывает в CachePropPairOffset значение FrameBoneConstraints.Num() / 2
1204 Объявляет — int32 NumBodies = CachedPropNotifyInfo->PropsPairs.Num();
1205 Вызывает FrameBoneConstraints.AddDefaulted(NumBodies)
1206 Вызывает CachePairEffectBoneNames.AddDefaulted(NumBodies)
1208 Записывает в PropSampleRate значение 30.0f
1209 Если (CachedPropNotifyInfo->PropsPairsSampleTime.Num() >= 2)
1211   Объявляет — const float DeltaT = CachedPropNotifyInfo->PropsPairsSampleTime[1] - CachedPropNotifyInfo->PropsPairsSampleTime[0];
1212   Записывает в PropSampleRate значение FMath::RoundToFloat(1.0f / DeltaT)
1216 Вызывает CacheSourceEffectBones.Add(SourcePelvicBone)
1217 Вызывает CacheSourceBodyEffectVertIdx.AddDefaulted()
1219 Перебор — for (const TPair<FName, FTransform>& BodyTfmPair : CachedPropNotifyInfo->OffsetTransformsForBones)
1221   Объявляет — FName SourceBodyBone = BodyTfmPair.Key;
1222   Объявляет — FName TargetBodyBone = ApplyBodyMap(SourceBodyBone);
1224   Вызывает UpdateSourceBoneMap(SourceBodyBone)
1225   Вызывает UpdateTargetBoneMap(TargetBodyBone)
1226   Вызывает UpdateBoneMapTfm(SourceBodyBone, TargetBodyBone)
1230 Цикл — for (int PairIdx = 0; PairIdx < CachedPropNotifyInfo->bPropsPairsIsParentDominates.Num(); ++PairIdx)
1232   Объявляет — int32 OutPairIdx = PairIdx + CachePropPairOffset;
1233   Объявляет — bool bBodyFixed = CachedPropNotifyInfo->bPropsPairsIsParentDominates[PairIdx];
1235   Объявляет — FName PropBone = CachedPropNotifyInfo->PropsPairs[2*PairIdx];
1236   Объявляет — FName BodyBone = CachedPropNotifyInfo->PropsPairs[2*PairIdx + 1];
1238   Если (!KeepPropPair(BodyBone, PropBone))
1240     Переходит к следующей итерации — continue;
1243   Объявляет — int32 BodyEffectIdx = CacheSourceEffectBones.Find(SourcePelvicBone);
1244   Если (BodyEffectIdx == INDEX_NONE)
1246     Переходит к следующей итерации — continue;
1249   Вызывает CacheSourceBodyEffectVertIdx[BodyEffectIdx].Add(2*OutPairIdx+1)
1252   Вызывает CachePinSourcePropBones.AddUnique(PropBone)
```

<a id="sym-214246"></a>

## FIKRetargetPelvicMotionOp::KeepPropPair

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 1256 · function

```
bool FIKRetargetPelvicMotionOp::KeepPropPair(FName SourceBodyBone,FName SourcePropBone)
```

AST · строки 1256–1274

```
1265 Объявляет — auto PredPinToPropBone = [SourcePropBone](const FPinBoneSettings& Pin) { return (Pin.SourceBoneName == SourcePropBone); };
1270 Объявляет — bool bInCheckAttachList = Settings.CheckPropBones.FindByPredicate(PredPinToPropBone) != nullptr;
1273 Возвращает bInCheckAttachList
```

<a id="sym-214247"></a>

## FIKRetargetPelvicMotionOp::KeepPropPair::__anon8b9238cd0302

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 1266 · function

```
FIKRetargetPelvicMotionOp::KeepPropPair::__anon8b9238cd0302(const FPinBoneSettings& Pin)
```

Лямбда AST · строки 1266–1268

```
1265 Захват лямбды — [SourcePropBone]
1267 Возвращает (Pin.SourceBoneName == SourcePropBone)
```

<a id="sym-214248"></a>

## FIKRetargetPelvicMotionOp::GetSettings

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 1276 · function

```
FIKRetargetOpSettingsBase * FIKRetargetPelvicMotionOp::GetSettings()
```

Применяет унарный оператор & к Settings и возвращает результат.

AST · строки 1276–1279

```
1278 Возвращает &Settings
```

<a id="sym-214249"></a>

## FIKRetargetPelvicMotionOp::GetSettingsType

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 1281 · function

```
const UScriptStruct * FIKRetargetPelvicMotionOp::GetSettingsType() const
```

Возвращает результат FIKRetargetPelvicMotionOpSettings::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1281–1284

```
1283 Возвращает FIKRetargetPelvicMotionOpSettings::StaticStruct()
```

<a id="sym-214250"></a>

## FIKRetargetPelvicMotionOp::GetType

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 1286 · function

```
const UScriptStruct * FIKRetargetPelvicMotionOp::GetType() const
```

Возвращает результат FIKRetargetPelvicMotionOp::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1286–1289

```
1288 Возвращает FIKRetargetPelvicMotionOp::StaticStruct()
```

<a id="sym-214251"></a>

## FIKRetargetPelvicMotionOp::DebugDraw

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 1295 · function

```
void FIKRetargetPelvicMotionOp::DebugDraw(FPrimitiveDrawInterface * InPDI,const FTransform & InSourceTransform,const FTransform & InComponentTransform,const double InComponentScale,const FIKRetargetDebugDrawState & InEditorState) const
```

AST · строки 1295–1344

```
1302 Если (!Settings.bDebugDraw)
1304   Завершает вызов без значения
1307 Объявляет — FScopeLock ScopeLock(&DebugDataMutex);
1308 Если (Settings.bDebugDrawBodyPairs)
1311   Вызывает DebugDrawBodyPairs(InPDI, InSourceTransform, 1.0, DebugDrawInfo.SourcePairVerts)
1314   Вызывает DebugDrawBodyPairs(InPDI, InComponentTransform, InComponentScale, DebugDrawInfo.TargetPairVerts)
1317 Если (Settings.bDebugDrawPhysicsBodies)
1319   Если (Settings.TargetPhysicsAssetOverride)
1322     Вызывает DebugDrawBodies(InPDI, InSourceTransform, 1.0, Settings.TargetPhysicsAssetOverride, DebugDrawInfo.SourceBodyInfo, true)
1323     Вызывает DebugDrawBodies(InPDI, InComponentTransform, InComponentScale, Settings.TargetPhysicsAssetOverride, DebugDrawInfo.TargetBodyInfo, false)
1327 Если (Settings.bDebugDrawBodyTransforms)
1329   Вызывает DebugDrawBodyCoords(InPDI, InSourceTransform, 1.0, DebugDrawInfo.SourceTfmInfo)
1330   Вызывает DebugDrawBodyCoords(InPDI, InComponentTransform, InComponentScale, DebugDrawInfo.TargetTfmInfo)
1333 Если (Settings.bDebugDrawRetargetVertAverages)
1336   Вызывает DebugDrawPairVertRetarget(InPDI, InComponentTransform, InComponentScale, DebugDrawInfo.PairRetargetInfo)
1339 Если (Settings.bDebugDrawGoalContributions)
1342   Вызывает DebugDrawGoalContributions(InPDI, InComponentTransform, InComponentScale, DebugDrawInfo.TargetGoals)
```

<a id="sym-214252"></a>

## FIKRetargetPelvicMotionOp::DebugDrawBodyPairs

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 1346 · function

```
void FIKRetargetPelvicMotionOp::DebugDrawBodyPairs(FPrimitiveDrawInterface * InPDI,const FTransform & BaseTransform,double Scale,const TArray<FDebugDrawBodyPair> & BodyPairs) const
```

AST · строки 1346–1386

```
1348 Объявляет — const float MaxScale = 1.0f;
1349 Объявляет — const float MarkerSize = FMath::Min(MaxScale, static_cast<float>(Scale));
1350 Перебор — for (const FDebugDrawBodyPair& Pair : BodyPairs)
1352   Объявляет — float Scalar = FMath::Clamp((float)Pair.Weight, 0.f, 1.f);
1353   Если (FMath::IsNearlyZero(Scalar))
1355     Переходит к следующей итерации — continue;
1357   Объявляет — FTransform TfmBodyA_A = FTransform(Pair.PosA_A) * BaseTransform;
1358   Объявляет — FTransform TfmBodyB_B = FTransform(Pair.PosB_B) * BaseTransform;
1360   Вызывает IKRigDebugRendering::DrawWireCube(InPDI, TfmBodyA_A, FLinearColor::Blue*Scalar,MarkerSize,MarkerSize)
1361   Вызывает IKRigDebugRendering::DrawWireCube(InPDI, TfmBodyB_B, FLinearColor::Red*Scalar,MarkerSize,MarkerSize)
1364   Если (Pair.bFullPos)
1366     Объявляет — FTransform TfmBodyA_B = FTransform(Pair.PosA_B) * BaseTransform;
1367     Объявляет — FTransform TfmBodyB_A = FTransform(Pair.PosB_A) * BaseTransform;
1369     Вызывает IKRigDebugRendering::DrawWireCube(InPDI, TfmBodyA_B, FLinearColor::Black,MarkerSize,MarkerSize)
1370     Вызывает IKRigDebugRendering::DrawWireCube(InPDI, TfmBodyB_A, FLinearColor::Yellow,MarkerSize,MarkerSize)
1373     Вызывает DrawDashedLine(InPDI, TfmBodyA_A.GetLocation(), TfmBodyB_A.GetLocation(), FLinearColor::Black, 1, SDPG_Foreground)
1374     Вызывает DrawDashedLine(InPDI, TfmBodyA_B.GetLocation(), TfmBodyB_B.GetLocation(), FLinearColor::Black, 1, SDPG_Foreground)
1377     Вызывает DrawDashedLine(InPDI, TfmBodyA_A.GetLocation(), TfmBodyA_B.GetLocation(), FLinearColor::Yellow, 1, SDPG_Foreground)
1379     Вызывает DrawDashedLine(InPDI, TfmBodyB_A.GetLocation(), TfmBodyB_B.GetLocation(), FLinearColor::Red, 1, SDPG_Foreground)
1381   Иначе
1383     Вызывает DrawDashedLine(InPDI, TfmBodyA_A.GetLocation(), TfmBodyB_B.GetLocation(), FLinearColor::Black, 1, SDPG_Foreground)
```

<a id="sym-214253"></a>

## FIKRetargetPelvicMotionOp::DebugDrawGoalContributions

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 1388 · function

```
void FIKRetargetPelvicMotionOp::DebugDrawGoalContributions(FPrimitiveDrawInterface * InPDI,const FTransform & BaseTransform,double Scale,const TArray<FDebugDrawTargetGoal> & GoalInfoLis) const
```

AST · строки 1388–1406

```
1391 Объявляет — const float MaxScale = 1.0f;
1392 Объявляет — const float MarkerSize = FMath::Min(MaxScale, static_cast<float>(Scale));
1393 Перебор — for (const FDebugDrawTargetGoal& Goal : GoalInfoLis)
1395   Объявляет — FTransform GoalTfm = FTransform(Goal.Goal) * BaseTransform;
1396   Объявляет — FVector GoalPoint = GoalTfm.GetTranslation();
1397   Перебор — for (const FVector& v: Goal.PairTargets)
1399     Объявляет — FTransform ContribTfm = FTransform(v) * BaseTransform;
1400     Объявляет — FVector ContribPt = ContribTfm.GetTranslation();
1401     Вызывает DrawDashedLine(InPDI, ContribPt, GoalPoint, FLinearColor::Red, 1, SDPG_Foreground)
1402     Вызывает IKRigDebugRendering::DrawWireCube(InPDI, ContribTfm, FLinearColor::White,MarkerSize,MarkerSize)
1404   Вызывает IKRigDebugRendering::DrawWireCube(InPDI, GoalTfm, FLinearColor::Yellow,MarkerSize,MarkerSize)
```

<a id="sym-214254"></a>

## FIKRetargetPelvicMotionOp::DebugDrawPairVertRetarget

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 1408 · function

```
void FIKRetargetPelvicMotionOp::DebugDrawPairVertRetarget(FPrimitiveDrawInterface * InPDI,const FTransform & BaseTransform,double Scale,const TArray<FDebugRelativeTargetPairSpace> & RetargetPairList) const
```

AST · строки 1408–1438

```
1410 Объявляет — const float MaxScale = 1.0f;
1411 Объявляет — const float MarkerSize = 0.5f * FMath::Min(MaxScale, static_cast<float>(Scale));
1412 Перебор — for (const FDebugRelativeTargetPairSpace& Info : RetargetPairList)
1414   Объявляет — FTransform V1Tfm = FTransform(Info.PairRangeStart) * BaseTransform;
1415   Объявляет — FTransform V2Tfm = FTransform(Info.PairRangeEnd) * BaseTransform;
1416   Вызывает IKRigDebugRendering::DrawWireCube(InPDI, V1Tfm, FLinearColor::Red,MarkerSize,MarkerSize)
1417   Вызывает IKRigDebugRendering::DrawWireCube(InPDI, V2Tfm, FLinearColor::Red,MarkerSize,MarkerSize)
1419   Объявляет — FVector V1 = V1Tfm.GetTranslation();
1420   Объявляет — FVector V2 = V2Tfm.GetTranslation();
1423   Вызывает DrawDashedLine(InPDI, V1, V2, FLinearColor::Black, 1, SDPG_Foreground)
1425   Объявляет — FVector PairTargetV = FMath::Lerp(Info.PairRangeStart, Info.PairRangeEnd, Info.TargetAlpha);
1426   Объявляет — FTransform VAvgTfm = FTransform(PairTargetV) * BaseTransform;
1427   Вызывает IKRigDebugRendering::DrawWireCube(InPDI, VAvgTfm, FLinearColor::Gray,MarkerSize,MarkerSize)
1429   Объявляет — FVector FeasibleMinV = FMath::Lerp(Info.PairRangeStart, Info.PairRangeEnd, Info.FeasibleRange.Min);
1430   Объявляет — FTransform VMinTfm = FTransform(FeasibleMinV) * BaseTransform;
1431   Вызывает IKRigDebugRendering::DrawWireCube(InPDI, VMinTfm, FLinearColor::Yellow,MarkerSize,MarkerSize)
1433   Объявляет — FVector FeasibleMaxV = FMath::Lerp(Info.PairRangeStart, Info.PairRangeEnd, Info.FeasibleRange.Max);
1434   Объявляет — FTransform VMaxTfm = FTransform(FeasibleMaxV) * BaseTransform;
1435   Вызывает IKRigDebugRendering::DrawWireCube(InPDI, VMaxTfm, FLinearColor::Green,MarkerSize,MarkerSize)
```

<a id="sym-214255"></a>

## FIKRetargetPelvicMotionOp::DebugDrawBodies

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 1440 · function

```
void FIKRetargetPelvicMotionOp::DebugDrawBodies(FPrimitiveDrawInterface * InPDI,const FTransform & BaseTransform,double Scale,UPhysicsAsset * PhysAsset,const TArray<FDebugDrawBodyInfo> & PhysBodies,bool TargetPAForSource) const
```

AST · строки 1440–1472

```
1442 Перебор — for (const FDebugDrawBodyInfo& BodyInfo : PhysBodies)
1444   Объявляет — FName TargetBodyName = TargetPAForSource? ApplyBodyMap(BodyInfo.BodyName) : BodyInfo.BodyName;
1445   Объявляет — FKShapeElem* ShapeElem = FindBodyShape(PhysAsset, TargetBodyName);
1446   Если (!ShapeElem)
1448     Переходит к следующей итерации — continue;
1451   Объявляет — FTransform CompTfm = BodyInfo.BoneTfm * BaseTransform;
1452   Если (TargetPAForSource)
1454     Объявляет — FTransform TargetShapeTfm = ShapeElem->GetTransform();
1455     Объявляет — FTransform SourceShapeTfm = BodyInfo.RetargetTfm;
1456     Вызывает SourceShapeTfm.RemoveScaling()
1458     Записывает в CompTfm значение TargetShapeTfm.Inverse() * SourceShapeTfm * CompTfm
1459     Вызывает CompTfm.SetScale3D(BodyInfo.RetargetTfm.GetScale3D()/CalcReferenceShapeScale3D(ShapeElem))
1463   Если (DebugDrawInfo.TargetDomainBones.Contains(TargetBodyName))
1465     Вызывает DebugDrawPhysBody(InPDI, CompTfm, Scale * BodyInfo.Scale, ShapeElem, FLinearColor::Black)
1467   Иначе
1469     Вызывает DebugDrawPhysBody(InPDI, CompTfm, Scale * BodyInfo.Scale, ShapeElem, FLinearColor::Gray)
```

<a id="sym-214256"></a>

## FIKRetargetPelvicMotionOp::DebugDrawPhysBody

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 1474 · function

```
void FIKRetargetPelvicMotionOp::DebugDrawPhysBody(FPrimitiveDrawInterface * InPDI,const FTransform & ParentTransform,double Scale,const FKShapeElem * ShapeElem,const FLinearColor & Color) const
```

AST · строки 1474–1515

```
1476 Объявляет — FVector AbsBodyScale = (ParentTransform.GetScale3D() * Scale).GetAbs();
1477 Объявляет — FTransform ParentTransformNoScale(ParentTransform);
1478 Вызывает ParentTransformNoScale.RemoveScaling()
1479 Объявляет — FTransform BodyFrame = ShapeElem->GetTransform() * ParentTransformNoScale;
1481 Объявляет — const FVector Translation = BodyFrame.GetLocation();
1482 Объявляет — const FVector UnitXAxis = BodyFrame.GetUnitAxis( EAxis::X );
1483 Объявляет — const FVector UnitYAxis = BodyFrame.GetUnitAxis( EAxis::Y );
1484 Объявляет — const FVector UnitZAxis = BodyFrame.GetUnitAxis( EAxis::Z );
1487 Выбор ветви — switch (ShapeElem->GetShapeType())
1489   Ветка EAggCollisionShape::Box
1491     Объявляет — const FKBoxElem* BoxElem = static_cast<const FKBoxElem*>(ShapeElem);
1492     Объявляет — const FVector Extent = 0.5 * FVector(BoxElem->X, BoxElem->Y, BoxElem->Z) * AbsBodyScale;
1493     Вызывает DrawOrientedWireBox(InPDI, Translation, UnitXAxis, UnitYAxis, UnitZAxis, Extent, Color, SDPG_Foreground)
1494     Завершает вызов без значения
1496   Ветка EAggCollisionShape::Sphyl
1498     Объявляет — const FKSphylElem* CapsuleElem = static_cast<const FKSphylElem*>(ShapeElem);
1499     Объявляет — const double Radius =CapsuleElem->GetScaledRadius(AbsBodyScale);
1500     Объявляет — const double HalfHeight = CapsuleElem->GetScaledHalfLength(AbsBodyScale);
1501     Вызывает DrawWireCapsule(InPDI, Translation, UnitXAxis, UnitYAxis, UnitZAxis, Color, Radius, HalfHeight,25, SDPG_Foreground, 0, 1.0)
1503     Завершает вызов без значения
1505   Ветка EAggCollisionShape::Sphere
1507     Объявляет — const FKSphereElem* SphereElem = static_cast<const FKSphereElem*>(ShapeElem);
1508     Объявляет — const double Radius = SphereElem->Radius * AbsBodyScale.GetMin();
1509     Вызывает DrawWireSphere(InPDI, Translation, Color, Radius, 25, SDPG_Foreground)
1510     Завершает вызов без значения
1512   Ветка default
1513     Завершает вызов без значения
```

<a id="sym-214257"></a>

## FIKRetargetPelvicMotionOp::DebugDrawBodyCoords

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 1518 · function

```
void FIKRetargetPelvicMotionOp::DebugDrawBodyCoords(FPrimitiveDrawInterface * InPDI,const FTransform & BaseTransform,double Scale,const TArray<FDebugBodyTfmInfo> & BodyTfms) const
```

AST · строки 1518–1537

```
1521 Объявляет — const float MaxScale = 1.0f;
1522 Объявляет — const float CoordSize = 10.0f * FMath::Min(MaxScale, static_cast<float>(Scale));
1523 Объявляет — const float CoordThickness = 0.5f * FMath::Min(MaxScale, static_cast<float>(Scale));
1525 Перебор — for (const FDebugBodyTfmInfo& BodyTfm : BodyTfms)
1528   Объявляет — FVector StartV = BaseTransform.TransformPosition(BodyTfm.Center);
1529   Объявляет — FVector CoordX = BaseTransform.TransformPosition(BodyTfm.TfmX);
1530   Объявляет — FVector CoordY = BaseTransform.TransformPosition(BodyTfm.TfmY);
1531   Объявляет — FVector CoordZ = BaseTransform.TransformPosition(BodyTfm.TfmZ);
1533   Вызывает InPDI->DrawLine(StartV, CoordX, FLinearColor::Red, SDPG_Foreground, CoordThickness)
1534   Вызывает InPDI->DrawLine(StartV, CoordY, FLinearColor::Green, SDPG_Foreground, CoordThickness)
1535   Вызывает InPDI->DrawLine(StartV, CoordZ, FLinearColor::Blue, SDPG_Foreground, CoordThickness)
```

<a id="sym-214258"></a>

## FIKRetargetPelvicMotionOp::UpdateDebugInfo

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 1539 · function

```
void FIKRetargetPelvicMotionOp::UpdateDebugInfo(double SourceScale,const TArray<FTransform> & SourcePose,const TArray<FTransform> & TargetPose,const FDebugRelativeIKDrawInfo & LocalDebugInfo)
```

AST · строки 1539–1621

```
1545 Если (!Settings.bDebugDraw)
1547   Завершает вызов без значения
1550 Объявляет — FScopeLock ScopeLock(&DebugDataMutex);
1552 Записывает в DebugDrawInfo.TargetDomainBones значение LocalDebugInfo.TargetDomainBones
1554 Записывает в DebugDrawInfo.TargetGoals значение LocalDebugInfo.TargetGoals
1555 Записывает в DebugDrawInfo.PairRetargetInfo значение LocalDebugInfo.PairRetargetInfo
1556 Записывает в DebugDrawInfo.SourcePairVerts значение LocalDebugInfo.SourcePairVerts
1557 Записывает в DebugDrawInfo.TargetPairVerts значение LocalDebugInfo.TargetPairVerts
1560 Вызывает DebugDrawInfo.SourceBodyInfo.Reset(CacheSourceEffectBones.Num())
1561 Вызывает DebugDrawInfo.TargetBodyInfo.Reset(CacheSourceEffectBones.Num())
1562 Цикл — for (int SourceEffectBoneIndex = 0; SourceEffectBoneIndex<CacheSourceEffectBones.Num(); SourceEffectBoneIndex++)
1564   Объявляет — FName SourceBoneName = CacheSourceEffectBones[SourceEffectBoneIndex];
1565   Объявляет — FName TargetBoneName = ApplyBodyMap(SourceBoneName);
1567   Если (CacheSourceSkelIndices.Contains(SourceBoneName))
1569     Объявляет — int32 SourcePoseIdx = CacheSourceSkelIndices[SourceBoneName];
1571     Объявляет — FTransform SourceScaleTfm{FQuat::Identity, FVector::ZeroVector, FVector(SourceScale)};
1572     Вызывает DebugDrawInfo.SourceBodyInfo.Emplace(SourceBoneName, SourceScale, SourceScaleTfm*SourcePose[SourcePoseIdx], OffsetTransformsForSourceBones(SourceBoneName))
1575   Если (CacheTargetSkelIndices.Contains(TargetBoneName))
1577     Объявляет — int32 TargetPoseIdx = CacheTargetSkelIndices[TargetBoneName];
1578     Вызывает DebugDrawInfo.TargetBodyInfo.Emplace(TargetBoneName, 1.0, TargetPose[TargetPoseIdx], FTransform::Identity)
1582 Вызывает DebugDrawInfo.SourceTfmInfo.Reset(CacheSourceEffectBones.Num())
1583 Вызывает DebugDrawInfo.TargetTfmInfo.Reset(CacheSourceEffectBones.Num())
1584 Цикл — for (int SourceEffectBoneIndex = 0; SourceEffectBoneIndex<CacheSourceEffectBones.Num(); SourceEffectBoneIndex++)
1586   Объявляет — FName SourceBoneName = CacheSourceEffectBones[SourceEffectBoneIndex];
1587   Объявляет — FName TargetBoneName = ApplyBodyMap(SourceBoneName);
1589   Если (CacheSourceSkelIndices.Contains(SourceBoneName))
1591     Объявляет — int32 SourcePoseIdx = CacheSourceSkelIndices[SourceBoneName];
1593     Объявляет — FBodyTransform SourceFullTfm;
1594     Объявляет — FTransform SourceBodyRot(OffsetTransformsForSourceBones(SourceBoneName).GetRotation());
1595     Вызывает ComputeSourceBodyTransform(SourceFullTfm, SourceBoneName, SourcePose[SourcePoseIdx], SourceScale)
1597     Объявляет — FVector SourceBodyCenter = ApplyBodyTransform(SourceFullTfm, FVector::ZeroVector);
1598     Объявляет — FVector SourceBodyX = ApplyBodyTransform(SourceFullTfm, SourceBodyRot.GetUnitAxis(EAxis::X));
1599     Объявляет — FVector SourceBodyY = ApplyBodyTransform(SourceFullTfm, SourceBodyRot.GetUnitAxis(EAxis::Y));
1600     Объявляет — FVector SourceBodyZ = ApplyBodyTransform(SourceFullTfm, SourceBodyRot.GetUnitAxis(EAxis::Z));
1602     Вызывает DebugDrawInfo.SourceTfmInfo.Emplace(SourceBodyCenter, SourceBodyX, SourceBodyY, SourceBodyZ)
1605   Если (CacheTargetSkelIndices.Contains(TargetBoneName))
1607     Объявляет — int32 TargetPoseIdx = CacheTargetSkelIndices[TargetBoneName];
1609     Объявляет — FBodyTransform TargetFullTfm;
1610     Объявляет — FTransform SourceBodyRot(OffsetTransformsForSourceBones(SourceBoneName).GetRotation());
1611     Вызывает ComputeTargetBodyTransform(TargetFullTfm, SourceBoneName, TargetPose[TargetPoseIdx])
1613     Объявляет — FVector TargetBodyCenter = ApplyBodyTransform(TargetFullTfm, FVector::ZeroVector);
1614     Объявляет — FVector TargetBodyX = ApplyBodyTransform(TargetFullTfm, SourceBodyRot.GetUnitAxis(EAxis::X));
1615     Объявляет — FVector TargetBodyY = ApplyBodyTransform(TargetFullTfm, SourceBodyRot.GetUnitAxis(EAxis::Y));
1616     Объявляет — FVector TargetBodyZ = ApplyBodyTransform(TargetFullTfm, SourceBodyRot.GetUnitAxis(EAxis::Z));
1618     Вызывает DebugDrawInfo.TargetTfmInfo.Emplace(TargetBodyCenter, TargetBodyX, TargetBodyY, TargetBodyZ)
```

<a id="sym-214259"></a>

## FIKRetargetPelvicMotionOp::ResetDebugInfo

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 1623 · function

```
void FIKRetargetPelvicMotionOp::ResetDebugInfo()
```

AST · строки 1623–1638

```
1625 Объявляет — FScopeLock ScopeLock(&DebugDataMutex);
1627 Вызывает DebugDrawInfo.SourcePairVerts.Reset()
1628 Вызывает DebugDrawInfo.TargetPairVerts.Reset()
1630 Вызывает DebugDrawInfo.SourceBodyInfo.Reset()
1631 Вызывает DebugDrawInfo.TargetBodyInfo.Reset()
1633 Вызывает DebugDrawInfo.SourceTfmInfo.Reset()
1634 Вызывает DebugDrawInfo.TargetTfmInfo.Reset()
1636 Вызывает DebugDrawInfo.PairRetargetInfo.Reset()
1637 Вызывает DebugDrawInfo.TargetGoals.Reset()
```

<a id="sym-214260"></a>

## UIKRetargetPelvicMotionController::GetSettings

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 1642 · function

```
FIKRetargetPelvicMotionOpSettings UIKRetargetPelvicMotionController::GetSettings()
```

AST · строки 1642–1645

```
1644 Возвращает *reinterpret_cast<FIKRetargetPelvicMotionOpSettings*>(OpSettingsToControl)
```

<a id="sym-214261"></a>

## UIKRetargetPelvicMotionController::SetSettings

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Private/RelativePelvicMotionOp.cpp, строка 1647 · function

```
void UIKRetargetPelvicMotionController::SetSettings(FIKRetargetPelvicMotionOpSettings InSettings)
```

Передаёт управление OpSettingsToControl->CopySettingsAtRuntime с аргументами &InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 1647–1650

```
1649 Вызывает OpSettingsToControl->CopySettingsAtRuntime(&InSettings)
```

<a id="sym-214262"></a>

## FRelativeIKFrameBoneConstraint::FRelativeIKFrameBoneConstraint

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 158 · function

```
FRelativeIKFrameBoneConstraint::FRelativeIKFrameBoneConstraint()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 158–161

```
160 Вызывает Reset()
```

<a id="sym-214263"></a>

## FRelativeIKFrameBoneConstraint::Reset

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 163 · function

```
void FRelativeIKFrameBoneConstraint::Reset()
```

AST · строки 163–172

```
165 Записывает в ConstraintType значение ERelativeIKFrameBoneConstraintType::Default
166 Записывает в Weight значение 0.0
167 Записывает в FeasibilityWeight значение 0.0
168 Записывает в Offset значение FVector::ZeroVector
169 Записывает в ContactOffset значение FVector::ZeroVector
170 Записывает в bAmplifyCloseWeight значение false
171 Записывает в SourceDist значение 0.0
```

<a id="sym-214264"></a>

## FIKRetargetRelativeIKOpSettings::GetControllerType

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 180 · prototype

```
UE_API const UClass * FIKRetargetRelativeIKOpSettings::GetControllerType() const
```

[Разбор связанной реализации](symbols-0215.md#sym-214124)

<a id="sym-214265"></a>

## FIKRetargetRelativeIKOpSettings::CopySettingsAtRuntime

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 182 · prototype

```
UE_API void FIKRetargetRelativeIKOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

[Разбор связанной реализации](symbols-0215.md#sym-214125)

<a id="sym-214266"></a>

## FIKRetargetRelativeIKOp::Initialize

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 364 · prototype

```
UE_API bool FIKRetargetRelativeIKOp::Initialize(const FIKRetargetProcessor & InProcessor,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & InLog)
```

[Разбор связанной реализации](symbols-0215.md#sym-214126)

<a id="sym-214267"></a>

## FIKRetargetRelativeIKOp::Run

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 371 · prototype

```
UE_API void FIKRetargetRelativeIKOp::Run(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

[Разбор связанной реализации](symbols-0215.md#sym-214127)

<a id="sym-214268"></a>

## FIKRetargetRelativeIKOp::RunAfterParent

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 377 · prototype

```
UE_API void FIKRetargetRelativeIKOp::RunAfterParent(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

[Разбор связанной реализации](symbols-0215.md#sym-214128)

<a id="sym-214269"></a>

## FIKRetargetRelativeIKOp::AnimGraphPreUpdateMainThread

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 382 · prototype

```
UE_API void FIKRetargetRelativeIKOp::AnimGraphPreUpdateMainThread(USkeletalMeshComponent & SourceMeshComponent,USkeletalMeshComponent & TargetMeshComponent)
```

[Разбор связанной реализации](symbols-0215.md#sym-214170)

<a id="sym-214270"></a>

## FIKRetargetRelativeIKOp::OnAddedToStack

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 384 · prototype

```
UE_API void FIKRetargetRelativeIKOp::OnAddedToStack(const UIKRetargeter * InRetargetAsset,const FIKRetargetOpBase * InParentOp)
```

[Разбор связанной реализации](symbols-0215.md#sym-214185)

<a id="sym-214271"></a>

## FIKRetargetRelativeIKOp::GetSettings

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 386 · prototype

```
UE_API FIKRetargetOpSettingsBase * FIKRetargetRelativeIKOp::GetSettings()
```

[Разбор связанной реализации](symbols-0215.md#sym-214186)

<a id="sym-214272"></a>

## FIKRetargetRelativeIKOp::GetSettingsType

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 388 · prototype

```
UE_API const UScriptStruct * FIKRetargetRelativeIKOp::GetSettingsType() const
```

[Разбор связанной реализации](symbols-0215.md#sym-214187)

<a id="sym-214273"></a>

## FIKRetargetRelativeIKOp::GetType

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 390 · prototype

```
UE_API const UScriptStruct * FIKRetargetRelativeIKOp::GetType() const
```

[Разбор связанной реализации](symbols-0215.md#sym-214188)

<a id="sym-214274"></a>

## FIKRetargetRelativeIKOp::GetParentOpType

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 392 · prototype

```
UE_API const UScriptStruct * FIKRetargetRelativeIKOp::GetParentOpType() const
```

[Разбор связанной реализации](symbols-0215.md#sym-214189)

<a id="sym-214275"></a>

## FIKRetargetRelativeIKOp::OnParentReinitPropertyEdited

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 394 · prototype

```
UE_API void FIKRetargetRelativeIKOp::OnParentReinitPropertyEdited(const FIKRetargetOpBase & InParentOp,const FPropertyChangedEvent * InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0215.md#sym-214190)

<a id="sym-214276"></a>

## FIKRetargetRelativeIKOp::UpdateAnimPlayhead

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 400 · prototype

```
void FIKRetargetRelativeIKOp::UpdateAnimPlayhead(float FrameTime)
```

[Разбор связанной реализации](symbols-0215.md#sym-214180)

<a id="sym-214277"></a>

## FIKRetargetRelativeIKOp::UpdateAnimSeqData

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 401 · prototype

```
void FIKRetargetRelativeIKOp::UpdateAnimSeqData(UAnimSequence * Sequence)
```

[Разбор связанной реализации](symbols-0215.md#sym-214181)

<a id="sym-214278"></a>

## FIKRetargetRelativeIKOp::UpdateCacheBoneChains

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 402 · prototype

```
void FIKRetargetRelativeIKOp::UpdateCacheBoneChains(const FIKRetargetProcessor & InProcessor,const FIKRetargetRunIKRigOp * ParentRigOp)
```

[Разбор связанной реализации](symbols-0215.md#sym-214171)

<a id="sym-214279"></a>

## FIKRetargetRelativeIKOp::UpdateSourceBoneMap

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 403 · prototype

```
void FIKRetargetRelativeIKOp::UpdateSourceBoneMap(FName SourceBoneName)
```

[Разбор связанной реализации](symbols-0215.md#sym-214172)

<a id="sym-214280"></a>

## FIKRetargetRelativeIKOp::UpdateTargetBoneMap

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 404 · prototype

```
void FIKRetargetRelativeIKOp::UpdateTargetBoneMap(FName TargetBoneName)
```

[Разбор связанной реализации](symbols-0215.md#sym-214173)

<a id="sym-214281"></a>

## FIKRetargetRelativeIKOp::UpdateBoneMapTfm

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 405 · prototype

```
void FIKRetargetRelativeIKOp::UpdateBoneMapTfm(FName SourceBoneName,FName TargetBoneName)
```

[Разбор связанной реализации](symbols-0215.md#sym-214174)

<a id="sym-214282"></a>

## FIKRetargetRelativeIKOp::UpdateCacheSkelInfo

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 406 · prototype

```
void FIKRetargetRelativeIKOp::UpdateCacheSkelInfo(const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton)
```

[Разбор связанной реализации](symbols-0215.md#sym-214175)

<a id="sym-214283"></a>

## FIKRetargetRelativeIKOp::PreUpdateMontagePlayhead

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 407 · prototype

```
void FIKRetargetRelativeIKOp::PreUpdateMontagePlayhead()
```

[Разбор связанной реализации](symbols-0215.md#sym-214176)

<a id="sym-214284"></a>

## FIKRetargetRelativeIKOp::SetupRelativeIKNotifyInfoMontage

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 408 · prototype

```
void FIKRetargetRelativeIKOp::SetupRelativeIKNotifyInfoMontage()
```

[Разбор связанной реализации](symbols-0215.md#sym-214177)

<a id="sym-214285"></a>

## FIKRetargetRelativeIKOp::UpdateRelativeIKNotifyInfoAnimSeq

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 409 · prototype

```
void FIKRetargetRelativeIKOp::UpdateRelativeIKNotifyInfoAnimSeq(UAnimInstance * SourceAnimInstance)
```

[Разбор связанной реализации](symbols-0215.md#sym-214178)

<a id="sym-214286"></a>

## FIKRetargetRelativeIKOp::ResetCacheNotifyInfo

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 410 · prototype

```
void FIKRetargetRelativeIKOp::ResetCacheNotifyInfo()
```

[Разбор связанной реализации](symbols-0215.md#sym-214182)

<a id="sym-214287"></a>

## FIKRetargetRelativeIKOp::UpdateCacheNotifyInfo

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 411 · prototype

```
void FIKRetargetRelativeIKOp::UpdateCacheNotifyInfo(URelativeBodyBakeAnimNotify * NotifyInfo)
```

[Разбор связанной реализации](symbols-0215.md#sym-214183)

<a id="sym-214288"></a>

## FIKRetargetRelativeIKOp::UpdateCacheChainInfo

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 412 · prototype

```
void FIKRetargetRelativeIKOp::UpdateCacheChainInfo(const TArray<FTransform> & TargetPose,FName BoneName)
```

[Разбор связанной реализации](symbols-0215.md#sym-214159)

<a id="sym-214289"></a>

## FIKRetargetRelativeIKOp::UpdateCachePropNotifyInfo

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 413 · prototype

```
void FIKRetargetRelativeIKOp::UpdateCachePropNotifyInfo(URelativePropsBakeAnimNotify * NotifyInfo)
```

[Разбор связанной реализации](symbols-0215.md#sym-214184)

<a id="sym-214290"></a>

## FIKRetargetRelativeIKOp::InitializePinData

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 431 · prototype

```
void FIKRetargetRelativeIKOp::InitializePinData(const FIKRetargetProcessor & Processor)
```

[Разбор связанной реализации](symbols-0215.md#sym-214132)

<a id="sym-214291"></a>

## FIKRetargetRelativeIKOp::InitializeIntersectionData

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 432 · prototype

```
void FIKRetargetRelativeIKOp::InitializeIntersectionData(const FIKRetargetProcessor & Processor)
```

[Разбор связанной реализации](symbols-0215.md#sym-214133)

<a id="sym-214292"></a>

## FIKRetargetRelativeIKOp::CachePinBoneTransforms

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 434 · prototype

```
void FIKRetargetRelativeIKOp::CachePinBoneTransforms(const FIKRetargetProcessor & Processor,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

[Разбор связанной реализации](symbols-0215.md#sym-214134)

<a id="sym-214293"></a>

## FIKRetargetRelativeIKOp::ComputePinBoneTransform

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 439 · prototype

```
FTransform FIKRetargetRelativeIKOp::ComputePinBoneTransform(const FRelativeIKPinBoneData & PinData,const FIKRetargetProcessor & Processor,const TArray<FTransform> & InSourceGlobalPose,const TArray<FTransform> & OutTargetGlobalPose)
```

[Разбор связанной реализации](symbols-0215.md#sym-214135)

<a id="sym-214294"></a>

## FIKRetargetRelativeIKOp::GetParentTransform

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 445 · prototype

```
const FTransform & FIKRetargetRelativeIKOp::GetParentTransform(const FRetargetSkeleton & Skeleton,const int32 BoneIndex,const TArray<FTransform> & InPose)
```

[Разбор связанной реализации](symbols-0215.md#sym-214137)

<a id="sym-214295"></a>

## FIKRetargetRelativeIKOp::ComputeFramePairSpaces

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 447 · prototype

```
void FIKRetargetRelativeIKOp::ComputeFramePairSpaces(double SourceScale,const TArray<FTransform> & SourcePose,const TArray<FTransform> & TargetPose,int32 PairOffset,TConstArrayView<FVector3f> FramePointView,FDebugRelativeIKDrawInfo & DebugInfo,TArray<FDebugRelativeTargetPairSpace> & DebugPairSpaces)
```

[Разбор связанной реализации](symbols-0215.md#sym-214129)

<a id="sym-214296"></a>

## FIKRetargetRelativeIKOp::ComputeFramePropSpaces

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 456 · prototype

```
void FIKRetargetRelativeIKOp::ComputeFramePropSpaces(double SourceScale,const TArray<FName> & AmplifyBones,const TArray<FTransform> & SourcePose,const TArray<FTransform> & TargetPose,int32 PairOffset,TConstArrayView<FVector3f> FramePointView,FDebugRelativeIKDrawInfo & DebugInfo,TArray<FDebugRelativeTargetPairSpace> & DebugPairSpaces)
```

[Разбор связанной реализации](symbols-0215.md#sym-214130)

<a id="sym-214297"></a>

## FIKRetargetRelativeIKOp::AmplifyImportanceWeights

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 466 · prototype

```
void FIKRetargetRelativeIKOp::AmplifyImportanceWeights()
```

[Разбор связанной реализации](symbols-0215.md#sym-214131)

<a id="sym-214298"></a>

## FIKRetargetRelativeIKOp::ApplyAverageBodyPairTargets

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 468 · prototype

```
void FIKRetargetRelativeIKOp::ApplyAverageBodyPairTargets(TArray<FIKRigGoal> & OutIKGoals,const TArray<FTransform> & TargetPose,FDebugRelativeIKDrawInfo & DebugInfo,TArray<FDebugRelativeTargetPairSpace> & DebugPairSpaces)
```

[Разбор связанной реализации](symbols-0215.md#sym-214138)

<a id="sym-214299"></a>

## FIKRetargetRelativeIKOp::ApplyMatrixBodyPairTargets

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 474 · prototype

```
void FIKRetargetRelativeIKOp::ApplyMatrixBodyPairTargets(TArray<FIKRigGoal> & OutIKGoals,const TArray<FTransform> & TargetPose,FDebugRelativeIKDrawInfo & DebugInfo,TArray<FDebugRelativeTargetPairSpace> & DebugPairSpaces)
```

[Разбор связанной реализации](symbols-0215.md#sym-214139)

<a id="sym-214300"></a>

## FIKRetargetRelativeIKOp::ApplyIntersectPushOut

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 480 · prototype

```
void FIKRetargetRelativeIKOp::ApplyIntersectPushOut(TArray<FIKRigGoal> & OutIKGoals,const TArray<FTransform> & TargetPose,FDebugRelativeIKDrawInfo & DebugInfo)
```

[Разбор связанной реализации](symbols-0215.md#sym-214141)

<a id="sym-214301"></a>

## FIKRetargetRelativeIKOp::ApplyMatrixBodyPairTargetsWithPropScale

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 485 · prototype

```
void FIKRetargetRelativeIKOp::ApplyMatrixBodyPairTargetsWithPropScale(TArray<FIKRigGoal> & OutIKGoals,const TArray<FTransform> & TargetPose,FDebugRelativeIKDrawInfo & DebugInfo,TArray<FDebugRelativeTargetPairSpace> & DebugPairSpaces)
```

[Разбор связанной реализации](symbols-0215.md#sym-214140)

<a id="sym-214302"></a>

## FIKRetargetRelativeIKOp::UpdateTargetIKGoal

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 491 · prototype

```
void FIKRetargetRelativeIKOp::UpdateTargetIKGoal(TArray<FIKRigGoal> & OutIKGoals,FName TargetBoneName,const FVector & TargetWeight,const FVector & TargetGoalOffset,const FTransform & InTargetBonePose)
```

[Разбор связанной реализации](symbols-0215.md#sym-214145)

<a id="sym-214303"></a>

## FIKRetargetRelativeIKOp::UpdatePropPinTransform

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 498 · prototype

```
void FIKRetargetRelativeIKOp::UpdatePropPinTransform(FName SourceBoneName,const FVector & TargetWeight,const FVector & TargetPropOffset,const FTransform & InTargetBonePose)
```

[Разбор связанной реализации](symbols-0215.md#sym-214147)

<a id="sym-214304"></a>

## FIKRetargetRelativeIKOp::ComputeTargetWeightedOffset

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 504 · prototype

```
FVector FIKRetargetRelativeIKOp::ComputeTargetWeightedOffset(FVector & OutTargetOffset,const TArray<int32> & EffectIndices,const FVector & BoneLoc,FDebugRelativeIKDrawInfo & DebugInfo,TArray<FDebugRelativeTargetPairSpace> & DebugPairSpaces)
```

[Разбор связанной реализации](symbols-0215.md#sym-214148)

<a id="sym-214305"></a>

## FIKRetargetRelativeIKOp::ComputeWeightMatrixRow

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 511 · prototype

```
void FIKRetargetRelativeIKOp::ComputeWeightMatrixRow(Eigen::MatrixXd & WeightMatrix,int32 RowIdx,const TArray<FName> & OutBones,const TArray<int32> & EffectIndices)
```

[Разбор связанной реализации](symbols-0215.md#sym-214149)

<a id="sym-214306"></a>

## FIKRetargetRelativeIKOp::ComputeTargetWeightedOffsetRow

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 517 · prototype

```
FVector FIKRetargetRelativeIKOp::ComputeTargetWeightedOffsetRow(Eigen::MatrixXd & OffsetMatrix,int32 RowIdx,const TArray<FName> & OutBones,const TArray<int32> & EffectIndices,const FVector & BoneLoc,FDebugRelativeIKDrawInfo & DebugInfo,TArray<FDebugRelativeTargetPairSpace> & DebugPairSpaces)
```

[Разбор связанной реализации](symbols-0215.md#sym-214150)

<a id="sym-214307"></a>

## FIKRetargetRelativeIKOp::ApplyBodyMap

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 526 · prototype

```
FName FIKRetargetRelativeIKOp::ApplyBodyMap(FName BodyName) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214151)

<a id="sym-214308"></a>

## FIKRetargetRelativeIKOp::HasBoneDelta

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 527 · prototype

```
bool FIKRetargetRelativeIKOp::HasBoneDelta(FName TargetBoneName) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214152)

<a id="sym-214309"></a>

## FIKRetargetRelativeIKOp::GetTargetBoneDelta

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 528 · prototype

```
const FTransform & FIKRetargetRelativeIKOp::GetTargetBoneDelta(FName TargetBoneName) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214153)

<a id="sym-214310"></a>

## FIKRetargetRelativeIKOp::OffsetTransformsForSourceBones

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 540 · prototype

```
const FTransform & FIKRetargetRelativeIKOp::OffsetTransformsForSourceBones(FName SourceBoneName) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214154)

<a id="sym-214311"></a>

## FIKRetargetRelativeIKOp::ComputeSourceBodyTransform

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 541 · prototype

```
void FIKRetargetRelativeIKOp::ComputeSourceBodyTransform(FBodyTransform & OutTransform,FName SourceBoneName,const FTransform & GlobalTfm,double SourceScale) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214155)

<a id="sym-214312"></a>

## FIKRetargetRelativeIKOp::ComputeTargetBodyTransform

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 542 · prototype

```
void FIKRetargetRelativeIKOp::ComputeTargetBodyTransform(FBodyTransform & OutTransform,FName SourceBoneName,const FTransform & GlobalTfm) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214156)

<a id="sym-214313"></a>

## FIKRetargetRelativeIKOp::ApplyBodyTransform

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 544 · prototype

```
FVector FIKRetargetRelativeIKOp::ApplyBodyTransform(const FBodyTransform & Transform,const FVector & LocalPos)
```

[Разбор связанной реализации](symbols-0215.md#sym-214157)

<a id="sym-214314"></a>

## FIKRetargetRelativeIKOp::InverseBodyTransform

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 545 · prototype

```
FVector FIKRetargetRelativeIKOp::InverseBodyTransform(const FBodyTransform & Transform,const FVector & GlobalPos)
```

[Разбор связанной реализации](symbols-0215.md#sym-214158)

<a id="sym-214315"></a>

## FIKRetargetRelativeIKOp::ComputeFeasibilityRange

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 547 · prototype

```
void FIKRetargetRelativeIKOp::ComputeFeasibilityRange(FDoubleInterval & OutFeasibleRange,FName BoneName,const FVector & BoneLoc,const FVector & TargetOffsetVec)
```

[Разбор связанной реализации](symbols-0215.md#sym-214161)

<a id="sym-214316"></a>

## FIKRetargetRelativeIKOp::ApplyTemporalSmoothing

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 548 · prototype

```
TConstArrayView<FVector3f> FIKRetargetRelativeIKOp::ApplyTemporalSmoothing(float Time,float SampleRate,int32 NumSamples,int32 NumBodies,const TArray<FVector3f> & PairLocalVerts)
```

[Разбор связанной реализации](symbols-0215.md#sym-214160)

<a id="sym-214317"></a>

## FIKRetargetRelativeIKOp::GoalLocBlendCompSpace

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 550 · prototype

```
FVector FIKRetargetRelativeIKOp::GoalLocBlendCompSpace(const FIKRigGoal * Goal,const FTransform & BoneTfm) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214167)

<a id="sym-214318"></a>

## FIKRetargetRelativeIKOp::CalcLineSphereIntersect

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 552 · prototype

```
bool FIKRetargetRelativeIKOp::CalcLineSphereIntersect(FDoubleInterval & OutRange,const FVector & Center,double Radius,const FVector & StartPoint,const FVector & EndPoint)
```

[Разбор связанной реализации](symbols-0215.md#sym-214162)

<a id="sym-214319"></a>

## FIKRetargetRelativeIKOp::CalcReferenceShapeScale3D

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 554 · prototype

```
FVector FIKRetargetRelativeIKOp::CalcReferenceShapeScale3D(FKShapeElem * ShapeElem)
```

[Разбор связанной реализации](symbols-0215.md#sym-214163)

<a id="sym-214320"></a>

## FIKRetargetRelativeIKOp::GetBodyRotation

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 556 · prototype

```
FQuat FIKRetargetRelativeIKOp::GetBodyRotation(const UPhysicsAsset * PhysAsset,FName BoneName)
```

[Разбор связанной реализации](symbols-0215.md#sym-214164)

Комментарий исходника

```
Get local body rotation relative to parent bone
```

<a id="sym-214321"></a>

## FIKRetargetRelativeIKOp::GetBodyTranslation

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 558 · prototype

```
FVector FIKRetargetRelativeIKOp::GetBodyTranslation(const UPhysicsAsset * PhysAsset,FName BoneName)
```

[Разбор связанной реализации](symbols-0215.md#sym-214165)

Комментарий исходника

```
Get body origin relative to parent bone
```

<a id="sym-214322"></a>

## FIKRetargetRelativeIKOp::GetBodyOrientedScale

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 560 · prototype

```
FVector FIKRetargetRelativeIKOp::GetBodyOrientedScale(const UPhysicsAsset * PhysAsset,FName BoneName)
```

[Разбор связанной реализации](symbols-0215.md#sym-214166)

Комментарий исходника

```
Get body oriented scale vector
```

<a id="sym-214323"></a>

## FIKRetargetRelativeIKOp::FindBodyShape

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 561 · prototype

```
FKShapeElem * FIKRetargetRelativeIKOp::FindBodyShape(const UPhysicsAsset * PhysAsset,FName BoneName)
```

[Разбор связанной реализации](symbols-0215.md#sym-214168)

<a id="sym-214324"></a>

## FIKRetargetRelativeIKOp::GetDistanceWeight

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 563 · prototype

```
double FIKRetargetRelativeIKOp::GetDistanceWeight(EDistanceWeightMode DistanceWeightMode,double Distance,double DistThreshold,double DistHalfPointLambda=0.5)
```

[Разбор связанной реализации](symbols-0215.md#sym-214169)

<a id="sym-214325"></a>

## FIKRetargetRelativeIKOp::GetAnimSeqFramePose

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 564 · prototype

```
void FIKRetargetRelativeIKOp::GetAnimSeqFramePose(const UAnimSequence * AnimSeq,double Time,TArray<FName> & OutBones,TArray<FTransform> & OutPose) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214191)

<a id="sym-214326"></a>

## FIKRetargetRelativeIKOp::DebugDraw

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 568 · prototype

```
UE_API void FIKRetargetRelativeIKOp::DebugDraw(FPrimitiveDrawInterface * InPDI,const FTransform & InSourceTransform,const FTransform & InComponentTransform,const double InComponentScale,const FIKRetargetDebugDrawState & InEditorState) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214193)

<a id="sym-214327"></a>

## FIKRetargetRelativeIKOp::HasDebugDrawing

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 575 · function

```
bool FIKRetargetRelativeIKOp::HasDebugDrawing()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 575–575

```
575 Возвращает true
```

<a id="sym-214328"></a>

## FIKRetargetRelativeIKOp::UpdateFromAnimSequence

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 577 · prototype

```
UE_API void FIKRetargetRelativeIKOp::UpdateFromAnimSequence(UAnimSequence * Sequence,float FrameTime)
```

[Разбор связанной реализации](symbols-0215.md#sym-214192)

<a id="sym-214329"></a>

## FIKRetargetRelativeIKOp::DebugDrawBodyPairs

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 580 · prototype

```
void FIKRetargetRelativeIKOp::DebugDrawBodyPairs(FPrimitiveDrawInterface * InPDI,const FTransform & BaseTransform,double Scale,const TArray<FDebugDrawBodyPair> & BodyPairs) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214194)

<a id="sym-214330"></a>

## FIKRetargetRelativeIKOp::DebugDrawGoalContributions

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 581 · prototype

```
void FIKRetargetRelativeIKOp::DebugDrawGoalContributions(FPrimitiveDrawInterface * InPDI,const FTransform & BaseTransform,double Scale,const TArray<FDebugDrawTargetGoal> & GoalInfoLis) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214195)

<a id="sym-214331"></a>

## FIKRetargetRelativeIKOp::DebugDrawPairVertRetarget

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 582 · prototype

```
void FIKRetargetRelativeIKOp::DebugDrawPairVertRetarget(FPrimitiveDrawInterface * InPDI,const FTransform & BaseTransform,double Scale,const TArray<FDebugRelativeTargetPairSpace> & RetargetPairList) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214196)

<a id="sym-214332"></a>

## FIKRetargetRelativeIKOp::DebugDrawBodies

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 583 · prototype

```
void FIKRetargetRelativeIKOp::DebugDrawBodies(FPrimitiveDrawInterface * InPDI,const FTransform & BaseTransform,double Scale,UPhysicsAsset * PhysAsset,const TArray<FDebugDrawBodyInfo> & PhysBodies,bool TargetPAForSource) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214197)

<a id="sym-214333"></a>

## FIKRetargetRelativeIKOp::DebugDrawPhysBody

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 584 · prototype

```
void FIKRetargetRelativeIKOp::DebugDrawPhysBody(FPrimitiveDrawInterface * InPDI,const FTransform & ParentTransform,double Scale,const FKShapeElem * ShapeElem,const FLinearColor & Color) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214198)

<a id="sym-214334"></a>

## FIKRetargetRelativeIKOp::DebugDrawBodyCoords

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 585 · prototype

```
void FIKRetargetRelativeIKOp::DebugDrawBodyCoords(FPrimitiveDrawInterface * InPDI,const FTransform & BaseTransform,double Scale,const TArray<FDebugBodyTfmInfo> & BodyTfms) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214199)

<a id="sym-214335"></a>

## FIKRetargetRelativeIKOp::UpdateDebugInfo

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 587 · prototype

```
void FIKRetargetRelativeIKOp::UpdateDebugInfo(double SourceScale,const TArray<FTransform> & SourcePose,const TArray<FTransform> & TargetPose,const FDebugRelativeIKDrawInfo & LocalDebugInfo)
```

[Разбор связанной реализации](symbols-0215.md#sym-214200)

<a id="sym-214336"></a>

## FIKRetargetRelativeIKOp::ResetDebugInfo

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 588 · prototype

```
void FIKRetargetRelativeIKOp::ResetDebugInfo()
```

[Разбор связанной реализации](symbols-0215.md#sym-214201)

<a id="sym-214337"></a>

## UIKRetargetRelativeIKController::GetSettings

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 663 · prototype

```
UE_API FIKRetargetRelativeIKOpSettings UIKRetargetRelativeIKController::GetSettings()
```

[Разбор связанной реализации](symbols-0215.md#sym-214202)

Комментарий исходника

```
Get the current op settings as a struct.
@return FIKRetargetRelativeIKOpSettings struct with the current settings used by the op.
```

<a id="sym-214338"></a>

## UIKRetargetRelativeIKController::SetSettings

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOp.h, строка 668 · prototype

```
UE_API void UIKRetargetRelativeIKController::SetSettings(FIKRetargetRelativeIKOpSettings InSettings)
```

[Разбор связанной реализации](symbols-0215.md#sym-214203)

Комментарий исходника

```
Set the solver settings. Input is a custom struct type for this solver.
@param InSettings a FIKRetargetRelativeIKOpSettings struct containing all the settings to apply to this op
```

<a id="sym-214339"></a>

## FRelativeIKOpModule::StartupModule

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOpModule.h, строка 12 · prototype

```
void FRelativeIKOpModule::StartupModule()
```

[Разбор связанной реализации](symbols-0215.md#sym-214204)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-214340"></a>

## FRelativeIKOpModule::ShutdownModule

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativeIKOpModule.h, строка 13 · prototype

```
void FRelativeIKOpModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0215.md#sym-214205)

<a id="sym-214341"></a>

## FIKRetargetPelvicMotionOpSettings::GetControllerType

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativePelvicMotionOp.h, строка 32 · prototype

```
UE_API const UClass * FIKRetargetPelvicMotionOpSettings::GetControllerType() const
```

[Разбор связанной реализации](symbols-0215.md#sym-214207)

<a id="sym-214342"></a>

## FIKRetargetPelvicMotionOpSettings::CopySettingsAtRuntime

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativePelvicMotionOp.h, строка 34 · prototype

```
UE_API void FIKRetargetPelvicMotionOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

[Разбор связанной реализации](symbols-0215.md#sym-214208)

<a id="sym-214343"></a>

## FIKRetargetPelvicMotionOp::Initialize

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativePelvicMotionOp.h, строка 123 · prototype

```
UE_API bool FIKRetargetPelvicMotionOp::Initialize(const FIKRetargetProcessor & InProcessor,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & InLog)
```

[Разбор связанной реализации](symbols-0215.md#sym-214209)

<a id="sym-214344"></a>

## FIKRetargetPelvicMotionOp::Run

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativePelvicMotionOp.h, строка 130 · prototype

```
UE_API void FIKRetargetPelvicMotionOp::Run(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

[Разбор связанной реализации](symbols-0215.md#sym-214210)

<a id="sym-214345"></a>

## FIKRetargetPelvicMotionOp::AnimGraphPreUpdateMainThread

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativePelvicMotionOp.h, строка 136 · prototype

```
UE_API void FIKRetargetPelvicMotionOp::AnimGraphPreUpdateMainThread(USkeletalMeshComponent & SourceMeshComponent,USkeletalMeshComponent & TargetMeshComponent)
```

[Разбор связанной реализации](symbols-0215.md#sym-214235)

<a id="sym-214346"></a>

## FIKRetargetPelvicMotionOp::GetSettings

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativePelvicMotionOp.h, строка 138 · prototype

```
UE_API FIKRetargetOpSettingsBase * FIKRetargetPelvicMotionOp::GetSettings()
```

[Разбор связанной реализации](symbols-0215.md#sym-214248)

<a id="sym-214347"></a>

## FIKRetargetPelvicMotionOp::GetSettingsType

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativePelvicMotionOp.h, строка 140 · prototype

```
UE_API const UScriptStruct * FIKRetargetPelvicMotionOp::GetSettingsType() const
```

[Разбор связанной реализации](symbols-0215.md#sym-214249)

<a id="sym-214348"></a>

## FIKRetargetPelvicMotionOp::GetType

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativePelvicMotionOp.h, строка 142 · prototype

```
UE_API const UScriptStruct * FIKRetargetPelvicMotionOp::GetType() const
```

[Разбор связанной реализации](symbols-0215.md#sym-214250)

<a id="sym-214349"></a>

## FIKRetargetPelvicMotionOp::UpdateSourceBoneMap

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativePelvicMotionOp.h, строка 148 · prototype

```
void FIKRetargetPelvicMotionOp::UpdateSourceBoneMap(FName SourceBoneName)
```

[Разбор связанной реализации](symbols-0215.md#sym-214236)

<a id="sym-214350"></a>

## FIKRetargetPelvicMotionOp::UpdateTargetBoneMap

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativePelvicMotionOp.h, строка 149 · prototype

```
void FIKRetargetPelvicMotionOp::UpdateTargetBoneMap(FName TargetBoneName)
```

[Разбор связанной реализации](symbols-0215.md#sym-214237)

<a id="sym-214351"></a>

## FIKRetargetPelvicMotionOp::UpdateBoneMapTfm

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativePelvicMotionOp.h, строка 150 · prototype

```
void FIKRetargetPelvicMotionOp::UpdateBoneMapTfm(FName SourceBoneName,FName TargetBoneName)
```

[Разбор связанной реализации](symbols-0215.md#sym-214238)

<a id="sym-214352"></a>

## FIKRetargetPelvicMotionOp::UpdateCacheSkelInfo

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativePelvicMotionOp.h, строка 151 · prototype

```
void FIKRetargetPelvicMotionOp::UpdateCacheSkelInfo(const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton)
```

[Разбор связанной реализации](symbols-0215.md#sym-214239)

<a id="sym-214353"></a>

## FIKRetargetPelvicMotionOp::PreUpdateMontagePlayhead

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativePelvicMotionOp.h, строка 152 · prototype

```
void FIKRetargetPelvicMotionOp::PreUpdateMontagePlayhead()
```

[Разбор связанной реализации](symbols-0215.md#sym-214240)

<a id="sym-214354"></a>

## FIKRetargetPelvicMotionOp::SetupRelativeIKNotifyInfoMontage

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativePelvicMotionOp.h, строка 153 · prototype

```
void FIKRetargetPelvicMotionOp::SetupRelativeIKNotifyInfoMontage()
```

[Разбор связанной реализации](symbols-0215.md#sym-214241)

<a id="sym-214355"></a>

## FIKRetargetPelvicMotionOp::UpdateRelativeIKNotifyInfoAnimSeq

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativePelvicMotionOp.h, строка 154 · prototype

```
void FIKRetargetPelvicMotionOp::UpdateRelativeIKNotifyInfoAnimSeq(UAnimInstance * SourceAnimInstance)
```

[Разбор связанной реализации](symbols-0215.md#sym-214242)

<a id="sym-214356"></a>

## FIKRetargetPelvicMotionOp::ResetCacheNotifyInfo

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativePelvicMotionOp.h, строка 155 · prototype

```
void FIKRetargetPelvicMotionOp::ResetCacheNotifyInfo()
```

[Разбор связанной реализации](symbols-0215.md#sym-214244)

<a id="sym-214357"></a>

## FIKRetargetPelvicMotionOp::UpdateCachePropNotifyInfo

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativePelvicMotionOp.h, строка 157 · prototype

```
void FIKRetargetPelvicMotionOp::UpdateCachePropNotifyInfo(URelativePropsBakeAnimNotify * NotifyInfo)
```

[Разбор связанной реализации](symbols-0215.md#sym-214245)

Комментарий исходника

```
void UpdateCacheNotifyInfo(URelativeBodyBakeAnimNotify* NotifyInfo);
```

<a id="sym-214358"></a>

## FIKRetargetPelvicMotionOp::KeepPropPair

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativePelvicMotionOp.h, строка 158 · prototype

```
bool FIKRetargetPelvicMotionOp::KeepPropPair(FName SourceBodyBone,FName SourcePropBone)
```

[Разбор связанной реализации](symbols-0215.md#sym-214246)

<a id="sym-214359"></a>

## FIKRetargetPelvicMotionOp::InitializePinData

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativePelvicMotionOp.h, строка 174 · prototype

```
void FIKRetargetPelvicMotionOp::InitializePinData(const FIKRetargetProcessor & Processor)
```

[Разбор связанной реализации](symbols-0215.md#sym-214212)

<a id="sym-214360"></a>

## FIKRetargetPelvicMotionOp::CachePinBoneTransforms

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativePelvicMotionOp.h, строка 176 · prototype

```
void FIKRetargetPelvicMotionOp::CachePinBoneTransforms(const FIKRetargetProcessor & Processor,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

[Разбор связанной реализации](symbols-0215.md#sym-214213)

<a id="sym-214361"></a>

## FIKRetargetPelvicMotionOp::ComputePinBoneTransform

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativePelvicMotionOp.h, строка 181 · prototype

```
FTransform FIKRetargetPelvicMotionOp::ComputePinBoneTransform(const FRelativeIKPinBoneData & PinData,const FIKRetargetProcessor & Processor,const TArray<FTransform> & InSourceGlobalPose,const TArray<FTransform> & OutTargetGlobalPose)
```

[Разбор связанной реализации](symbols-0215.md#sym-214214)

<a id="sym-214362"></a>

## FIKRetargetPelvicMotionOp::GetParentTransform

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativePelvicMotionOp.h, строка 187 · prototype

```
const FTransform & FIKRetargetPelvicMotionOp::GetParentTransform(const FRetargetSkeleton & Skeleton,const int32 BoneIndex,const TArray<FTransform> & InPose)
```

[Разбор связанной реализации](symbols-0215.md#sym-214216)

<a id="sym-214363"></a>

## FIKRetargetPelvicMotionOp::ComputeFramePropSpaces

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativePelvicMotionOp.h, строка 189 · prototype

```
void FIKRetargetPelvicMotionOp::ComputeFramePropSpaces(double SourceScale,const TArray<FTransform> & SourcePose,const TArray<FTransform> & TargetPose,int32 PairOffset,TConstArrayView<FVector3f> FramePointView,FDebugRelativeIKDrawInfo & DebugInfo,TArray<FDebugRelativeTargetPairSpace> & DebugPairSpaces)
```

[Разбор связанной реализации](symbols-0215.md#sym-214211)

<a id="sym-214364"></a>

## FIKRetargetPelvicMotionOp::ApplyAverageBodyPairTargets

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativePelvicMotionOp.h, строка 198 · prototype

```
void FIKRetargetPelvicMotionOp::ApplyAverageBodyPairTargets(TArray<FTransform> & OutTargetPose,FIKRetargetProcessor & InProcessor,FDebugRelativeIKDrawInfo & DebugInfo,TArray<FDebugRelativeTargetPairSpace> & DebugPairSpaces)
```

[Разбор связанной реализации](symbols-0215.md#sym-214217)

<a id="sym-214365"></a>

## FIKRetargetPelvicMotionOp::UpdateTargetPelvisBone

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativePelvicMotionOp.h, строка 204 · prototype

```
void FIKRetargetPelvicMotionOp::UpdateTargetPelvisBone(TArray<FTransform> & OutTargetPose,int32 TargetBoneIdx,FIKRetargetProcessor & InProcessor,const FVector & TargetWeight,const FVector & TargetGoalOffset)
```

[Разбор связанной реализации](symbols-0215.md#sym-214218)

<a id="sym-214366"></a>

## FIKRetargetPelvicMotionOp::ComputeTargetWeightedOffset

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativePelvicMotionOp.h, строка 211 · prototype

```
FVector FIKRetargetPelvicMotionOp::ComputeTargetWeightedOffset(FVector & OutTargetOffset,const TArray<int32> & EffectIndices,const FVector & BoneLoc,FDebugRelativeIKDrawInfo & DebugInfo,TArray<FDebugRelativeTargetPairSpace> & DebugPairSpaces)
```

[Разбор связанной реализации](symbols-0215.md#sym-214219)

<a id="sym-214367"></a>

## FIKRetargetPelvicMotionOp::ApplyBodyMap

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativePelvicMotionOp.h, строка 218 · prototype

```
FName FIKRetargetPelvicMotionOp::ApplyBodyMap(FName BodyName) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214220)

<a id="sym-214368"></a>

## FIKRetargetPelvicMotionOp::HasBoneDelta

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativePelvicMotionOp.h, строка 219 · prototype

```
bool FIKRetargetPelvicMotionOp::HasBoneDelta(FName TargetBoneName) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214221)

<a id="sym-214369"></a>

## FIKRetargetPelvicMotionOp::GetTargetBoneDelta

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativePelvicMotionOp.h, строка 220 · prototype

```
const FTransform & FIKRetargetPelvicMotionOp::GetTargetBoneDelta(FName TargetBoneName) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214222)

<a id="sym-214370"></a>

## FIKRetargetPelvicMotionOp::OffsetTransformsForSourceBones

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativePelvicMotionOp.h, строка 232 · prototype

```
const FTransform & FIKRetargetPelvicMotionOp::OffsetTransformsForSourceBones(FName SourceBoneName) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214223)

<a id="sym-214371"></a>

## FIKRetargetPelvicMotionOp::ComputeSourceBodyTransform

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativePelvicMotionOp.h, строка 233 · prototype

```
void FIKRetargetPelvicMotionOp::ComputeSourceBodyTransform(FBodyTransform & OutTransform,FName SourceBoneName,const FTransform & GlobalTfm,double SourceScale) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214224)

<a id="sym-214372"></a>

## FIKRetargetPelvicMotionOp::ComputeTargetBodyTransform

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativePelvicMotionOp.h, строка 234 · prototype

```
void FIKRetargetPelvicMotionOp::ComputeTargetBodyTransform(FBodyTransform & OutTransform,FName SourceBoneName,const FTransform & GlobalTfm) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214225)

<a id="sym-214373"></a>

## FIKRetargetPelvicMotionOp::ApplyBodyTransform

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativePelvicMotionOp.h, строка 236 · prototype

```
FVector FIKRetargetPelvicMotionOp::ApplyBodyTransform(const FBodyTransform & Transform,const FVector & LocalPos)
```

[Разбор связанной реализации](symbols-0215.md#sym-214226)

<a id="sym-214374"></a>

## FIKRetargetPelvicMotionOp::InverseBodyTransform

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativePelvicMotionOp.h, строка 237 · prototype

```
FVector FIKRetargetPelvicMotionOp::InverseBodyTransform(const FBodyTransform & Transform,const FVector & GlobalPos)
```

[Разбор связанной реализации](symbols-0215.md#sym-214227)

<a id="sym-214375"></a>

## FIKRetargetPelvicMotionOp::ApplyTemporalSmoothing

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativePelvicMotionOp.h, строка 239 · prototype

```
TConstArrayView<FVector3f> FIKRetargetPelvicMotionOp::ApplyTemporalSmoothing(float Time,float SampleRate,int32 NumSamples,int32 NumBodies,const TArray<FVector3f> & PairLocalVerts)
```

[Разбор связанной реализации](symbols-0215.md#sym-214228)

<a id="sym-214376"></a>

## FIKRetargetPelvicMotionOp::CalcReferenceShapeScale3D

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativePelvicMotionOp.h, строка 241 · prototype

```
FVector FIKRetargetPelvicMotionOp::CalcReferenceShapeScale3D(FKShapeElem * ShapeElem)
```

[Разбор связанной реализации](symbols-0215.md#sym-214229)

<a id="sym-214377"></a>

## FIKRetargetPelvicMotionOp::GetBodyRotation

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativePelvicMotionOp.h, строка 243 · prototype

```
FQuat FIKRetargetPelvicMotionOp::GetBodyRotation(const UPhysicsAsset * PhysAsset,FName BoneName)
```

[Разбор связанной реализации](symbols-0215.md#sym-214230)

Комментарий исходника

```
Get local body rotation relative to parent bone
```

<a id="sym-214378"></a>

## FIKRetargetPelvicMotionOp::GetBodyTranslation

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativePelvicMotionOp.h, строка 245 · prototype

```
FVector FIKRetargetPelvicMotionOp::GetBodyTranslation(const UPhysicsAsset * PhysAsset,FName BoneName)
```

[Разбор связанной реализации](symbols-0215.md#sym-214231)

Комментарий исходника

```
Get body origin relative to parent bone
```

<a id="sym-214379"></a>

## FIKRetargetPelvicMotionOp::GetBodyOrientedScale

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativePelvicMotionOp.h, строка 247 · prototype

```
FVector FIKRetargetPelvicMotionOp::GetBodyOrientedScale(const UPhysicsAsset * PhysAsset,FName BoneName)
```

[Разбор связанной реализации](symbols-0215.md#sym-214232)

Комментарий исходника

```
Get body oriented scale vector
```

<a id="sym-214380"></a>

## FIKRetargetPelvicMotionOp::FindBodyShape

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativePelvicMotionOp.h, строка 248 · prototype

```
FKShapeElem * FIKRetargetPelvicMotionOp::FindBodyShape(const UPhysicsAsset * PhysAsset,FName BoneName)
```

[Разбор связанной реализации](symbols-0215.md#sym-214233)

<a id="sym-214381"></a>

## FIKRetargetPelvicMotionOp::GetDistanceWeight

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativePelvicMotionOp.h, строка 250 · prototype

```
double FIKRetargetPelvicMotionOp::GetDistanceWeight(EDistanceWeightMode DistanceWeightMode,double Distance,double DistThreshold,double DistHalfPointLambda=0.5)
```

[Разбор связанной реализации](symbols-0215.md#sym-214234)

<a id="sym-214382"></a>

## FIKRetargetPelvicMotionOp::DebugDraw

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativePelvicMotionOp.h, строка 254 · prototype

```
UE_API void FIKRetargetPelvicMotionOp::DebugDraw(FPrimitiveDrawInterface * InPDI,const FTransform & InSourceTransform,const FTransform & InComponentTransform,const double InComponentScale,const FIKRetargetDebugDrawState & InEditorState) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214251)

<a id="sym-214383"></a>

## FIKRetargetPelvicMotionOp::HasDebugDrawing

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativePelvicMotionOp.h, строка 261 · function

```
bool FIKRetargetPelvicMotionOp::HasDebugDrawing()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 261–261

```
261 Возвращает true
```

<a id="sym-214384"></a>

## FIKRetargetPelvicMotionOp::DebugDrawBodyPairs

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativePelvicMotionOp.h, строка 264 · prototype

```
void FIKRetargetPelvicMotionOp::DebugDrawBodyPairs(FPrimitiveDrawInterface * InPDI,const FTransform & BaseTransform,double Scale,const TArray<FDebugDrawBodyPair> & BodyPairs) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214252)

<a id="sym-214385"></a>

## FIKRetargetPelvicMotionOp::DebugDrawGoalContributions

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativePelvicMotionOp.h, строка 265 · prototype

```
void FIKRetargetPelvicMotionOp::DebugDrawGoalContributions(FPrimitiveDrawInterface * InPDI,const FTransform & BaseTransform,double Scale,const TArray<FDebugDrawTargetGoal> & GoalInfoLis) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214253)

<a id="sym-214386"></a>

## FIKRetargetPelvicMotionOp::DebugDrawPairVertRetarget

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativePelvicMotionOp.h, строка 266 · prototype

```
void FIKRetargetPelvicMotionOp::DebugDrawPairVertRetarget(FPrimitiveDrawInterface * InPDI,const FTransform & BaseTransform,double Scale,const TArray<FDebugRelativeTargetPairSpace> & RetargetPairList) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214254)

<a id="sym-214387"></a>

## FIKRetargetPelvicMotionOp::DebugDrawBodies

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativePelvicMotionOp.h, строка 267 · prototype

```
void FIKRetargetPelvicMotionOp::DebugDrawBodies(FPrimitiveDrawInterface * InPDI,const FTransform & BaseTransform,double Scale,UPhysicsAsset * PhysAsset,const TArray<FDebugDrawBodyInfo> & PhysBodies,bool TargetPAForSource) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214255)

<a id="sym-214388"></a>

## FIKRetargetPelvicMotionOp::DebugDrawPhysBody

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativePelvicMotionOp.h, строка 268 · prototype

```
void FIKRetargetPelvicMotionOp::DebugDrawPhysBody(FPrimitiveDrawInterface * InPDI,const FTransform & ParentTransform,double Scale,const FKShapeElem * ShapeElem,const FLinearColor & Color) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214256)

<a id="sym-214389"></a>

## FIKRetargetPelvicMotionOp::DebugDrawBodyCoords

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativePelvicMotionOp.h, строка 269 · prototype

```
void FIKRetargetPelvicMotionOp::DebugDrawBodyCoords(FPrimitiveDrawInterface * InPDI,const FTransform & BaseTransform,double Scale,const TArray<FDebugBodyTfmInfo> & BodyTfms) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214257)

<a id="sym-214390"></a>

## FIKRetargetPelvicMotionOp::UpdateDebugInfo

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativePelvicMotionOp.h, строка 271 · prototype

```
void FIKRetargetPelvicMotionOp::UpdateDebugInfo(double SourceScale,const TArray<FTransform> & SourcePose,const TArray<FTransform> & TargetPose,const FDebugRelativeIKDrawInfo & LocalDebugInfo)
```

[Разбор связанной реализации](symbols-0215.md#sym-214258)

<a id="sym-214391"></a>

## FIKRetargetPelvicMotionOp::ResetDebugInfo

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativePelvicMotionOp.h, строка 272 · prototype

```
void FIKRetargetPelvicMotionOp::ResetDebugInfo()
```

[Разбор связанной реализации](symbols-0215.md#sym-214259)

<a id="sym-214392"></a>

## UIKRetargetPelvicMotionController::GetSettings

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativePelvicMotionOp.h, строка 341 · prototype

```
UE_API FIKRetargetPelvicMotionOpSettings UIKRetargetPelvicMotionController::GetSettings()
```

[Разбор связанной реализации](symbols-0215.md#sym-214260)

Комментарий исходника

```
Get the current op settings as a struct.
@return FIKRetargetRelativeIKOpSettings struct with the current settings used by the op.
```

<a id="sym-214393"></a>

## UIKRetargetPelvicMotionController::SetSettings

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/Public/RelativePelvicMotionOp.h, строка 346 · prototype

```
UE_API void UIKRetargetPelvicMotionController::SetSettings(FIKRetargetPelvicMotionOpSettings InSettings)
```

[Разбор связанной реализации](symbols-0215.md#sym-214261)

Комментарий исходника

```
Set the solver settings. Input is a custom struct type for this solver.
@param InSettings a FIKRetargetRelativeIKOpSettings struct containing all the settings to apply to this op
```

<a id="sym-214394"></a>

## DEFINE_STAT

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/AnimNode_RigMapper.cpp, строка 15 · prototype

```
DEFINE_STAT(STAT_RigMapperEvaluateNode)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-214395"></a>

## DEFINE_STAT

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/AnimNode_RigMapper.cpp, строка 16 · prototype

```
DEFINE_STAT(STAT_RigMapperEvaluateRigs)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-214396"></a>

## DEFINE_STAT

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/AnimNode_RigMapper.cpp, строка 17 · prototype

```
DEFINE_STAT(STAT_RigMapperInitialize)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-214397"></a>

## DEFINE_STAT

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/AnimNode_RigMapper.cpp, строка 18 · prototype

```
DEFINE_STAT(STAT_RigMapperSetCurves)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-214398"></a>

## FAnimNode_RigMapper::FAnimNode_RigMapper

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/AnimNode_RigMapper.cpp, строка 20 · function

```
FAnimNode_RigMapper::FAnimNode_RigMapper()
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-214399"></a>

## FAnimNode_RigMapper::~FAnimNode_RigMapper

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/AnimNode_RigMapper.cpp, строка 24 · function

```
FAnimNode_RigMapper::~FAnimNode_RigMapper()
```

AST · строки 24–27

```
25 Пустое тело функции.
```

<a id="sym-214400"></a>

## FAnimNode_RigMapper::OnInitializeAnimInstance

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/AnimNode_RigMapper.cpp, строка 29 · function

```
void FAnimNode_RigMapper::OnInitializeAnimInstance(const FAnimInstanceProxy * InProxy,const UAnimInstance * InAnimInstance)
```

Передаёт управление FAnimNode_Base::OnInitializeAnimInstance с аргументами InProxy, InAnimInstance. Сам вызов записан как отдельная инструкция.

AST · строки 29–33

```
32 Вызывает FAnimNode_Base::OnInitializeAnimInstance(InProxy, InAnimInstance)
```

<a id="sym-214401"></a>

## FAnimNode_RigMapper::Initialize_AnyThread

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/AnimNode_RigMapper.cpp, строка 35 · function

```
void FAnimNode_RigMapper::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST с фрагментами · строки 35–43

```
37 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Initialize_AnyThread)
38 Вызывает FAnimNode_Base::Initialize_AnyThread(Context)
42 Вызывает SourcePose.Initialize(Context)
```

<a id="sym-214402"></a>

## FAnimNode_RigMapper::GatherDebugData

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/AnimNode_RigMapper.cpp, строка 45 · function

```
void FAnimNode_RigMapper::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 45–58

```
47 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData)
48 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
50 Обновляет DebugLine операцией += с FString::Printf(TEXT("(Alpha: %f, Definitions: "), Alpha)
51 Цикл — for (int32 DefinitionIndex = 0; DefinitionIndex < Definitions.Num(); DefinitionIndex++)
53   Обновляет DebugLine операцией += с FString::Printf(TEXT("%d: %s"), DefinitionIndex, Definitions[DefinitionIndex] ? *Definitions[DefinitionIndex]->GetName() : TEXT("NULL"))
55 Обновляет DebugLine операцией += с ")"
57 Вызывает DebugData.AddDebugItem(DebugLine)
```

<a id="sym-214403"></a>

## FAnimNode_RigMapper::PreUpdate

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/AnimNode_RigMapper.cpp, строка 60 · function

```
void FAnimNode_RigMapper::PreUpdate(const UAnimInstance * InAnimInstance)
```

AST · строки 60–99

```
62 Вызывает FAnimNode_Base::PreUpdate(InAnimInstance)
66 Объявляет — bool bReInit = false;
69 Объявляет — TArray<TObjectPtr<URigMapperDefinition>>* DefinitionsToCheck = &Definitions;
70 Если (LoadedUserData)
72   Записывает в DefinitionsToCheck значение &LoadedUserData->Definitions
75 Вызывает check(DefinitionsToCheck)
78 Если (DefinitionsToCheck->Num() != LoadedDefinitions.Num())
80   Записывает в bReInit значение true
82 Иначе
84   Цикл — for (int32 DefinitionIndex = 0; DefinitionIndex < DefinitionsToCheck->Num(); DefinitionIndex++)
86     Если ((*DefinitionsToCheck)[DefinitionIndex] != LoadedDefinitions[DefinitionIndex] || !(*DefinitionsToCheck)[DefinitionIndex]->WasDefinitionValidated())
88       Записывает в bReInit значение true
89       Выходит из ближайшего цикла или switch — break;
93 Если (bReInit)
95   Объявляет — USkeletalMesh* TargetMesh = InAnimInstance && InAnimInstance->GetSkelMeshComponent() ? InAnimInstance->GetSkelMeshComponent()->GetSkeletalMeshAsset() : nullptr;
96   Вызывает InitializeRigMapping(TargetMesh)
```

<a id="sym-214404"></a>

## FAnimNode_RigMapper::Update_AnyThread

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/AnimNode_RigMapper.cpp, строка 101 · function

```
void FAnimNode_RigMapper::Update_AnyThread(const FAnimationUpdateContext & Context)
```

AST с фрагментами · строки 101–109

```
103 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Update_AnyThread)
105 Вызывает GetEvaluateGraphExposedInputs().Execute(Context)
106 Вызывает SourcePose.Update(Context)
```

<a id="sym-214405"></a>

## FAnimNode_RigMapper::CacheBones_AnyThread

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/AnimNode_RigMapper.cpp, строка 111 · function

```
void FAnimNode_RigMapper::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

AST с фрагментами · строки 111–125

```
113 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(CacheBones_AnyThread)
115 Вызывает FAnimNode_Base::CacheBones_AnyThread(Context)
117 Вызывает SourcePose.CacheBones(Context)
119 Объявляет — FBoneContainer& RequiredBones = Context.AnimInstanceProxy->GetRequiredBones();
120 Если (RequiredBones.IsValid())
```

<a id="sym-214406"></a>

## FAnimNode_RigMapper::Evaluate_AnyThread

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/AnimNode_RigMapper.cpp, строка 127 · function

```
void FAnimNode_RigMapper::Evaluate_AnyThread(FPoseContext & Output)
```

AST с фрагментами · строки 127–142

```
129 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Evaluate_AnyThread)
131 Если (IsLODEnabled(Output.AnimInstanceProxy))
133   Вызывает SCOPE_CYCLE_COUNTER(STAT_RigMapperEvaluateNode)
135   Вызывает SourcePose.Evaluate(Output)
137   Если (Alpha > 0.f)
139     Вызывает EvaluateRigMapping(Output)
```

<a id="sym-214407"></a>

## FAnimNode_RigMapper::EvaluateRigMapping

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/AnimNode_RigMapper.cpp, строка 145 · function

```
void FAnimNode_RigMapper::EvaluateRigMapping(FPoseContext & Output)
```

AST · строки 145–198

```
147 Если (RigMapperProcessor.IsValid())
150   Вызывает CachedInputValues.Reset(InputCurveMappings.Num())
151   Вызывает CachedInputValues.AddDefaulted(InputCurveMappings.Num())
152   Вызывает UE::Anim::FCurveUtils::BulkGet(Output.Curve, InputCurveMappings, [&Inputs=CachedInputValues](const FRigMapperCurveMapping& InBulkElement, const float InValue) { Inputs[InBulkElement.CurveIndex] = InValue; } )
161   Вызывает SCOPE_CYCLE_COUNTER(STAT_RigMapperEvaluateRigs)
162   Вызывает RigMapperProcessor.EvaluateFrame(RigMapperProcessor.GetInputNames(), CachedInputValues, CachedOutputValues)
166   Вызывает SCOPE_CYCLE_COUNTER(STAT_RigMapperSetCurves)
169   Вызывает UE::Anim::FCurveUtils::BulkSet(Output.Curve, OutputCurveMappings, [&Inputs=CachedInputValues, &Outputs=CachedOutputValues, LerpAlpha=Alpha](const FRigMapperOutputCurveMapping& InBulkElement) { TOptional<float> Value = Outputs[InBulkElement.CurveIndex]; // If we have a mapping for a matching input, lerp with the new output using specified alpha if (Inputs.IsValidIndex(InBulkElement.InputCurveIndex)) { const TOptional<float> PrevValue = Inputs[InBulkElement.InputCurveIndex]; if (PrevValue.IsSet()) { if (Value.IsSet()) { Value = FMath::Lerp(PrevValue.GetValue(), Value.GetValue(), LerpAlpha); } else { // The value was not set by the rig mapper, do not lerp and keep the previous input value Value = Inputs[InBulkElement.InputCurveIndex]; } } } // If the value was not set by the rig mapper, and we don't have a matching input, default to 0 return Value.Get(0.f); } )
```

<a id="sym-214408"></a>

## FAnimNode_RigMapper::EvaluateRigMapping::__anon0a79321a0102

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/AnimNode_RigMapper.cpp, строка 154 · function

```
FAnimNode_RigMapper::EvaluateRigMapping::__anon0a79321a0102(const FRigMapperCurveMapping& InBulkElement, const float InValue)
```

Лямбда AST · строки 154–156

```
153 Захват лямбды — [&Inputs=CachedInputValues]
155 Записывает в Inputs[InBulkElement.CurveIndex] значение InValue
```

<a id="sym-214409"></a>

## FAnimNode_RigMapper::EvaluateRigMapping::__anon0a79321a0202

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/AnimNode_RigMapper.cpp, строка 171 · function

```
FAnimNode_RigMapper::EvaluateRigMapping::__anon0a79321a0202(const FRigMapperOutputCurveMapping& InBulkElement)
```

Лямбда AST · строки 171–194

```
170 Захват лямбды — [&Inputs=CachedInputValues, &Outputs=CachedOutputValues, LerpAlpha=Alpha]
172 Объявляет — TOptional<float> Value = Outputs[InBulkElement.CurveIndex];
175 Если (Inputs.IsValidIndex(InBulkElement.InputCurveIndex))
177   Объявляет — const TOptional<float> PrevValue = Inputs[InBulkElement.InputCurveIndex];
179   Если (PrevValue.IsSet())
181     Если (Value.IsSet())
183       Записывает в Value значение FMath::Lerp(PrevValue.GetValue(), Value.GetValue(), LerpAlpha)
185     Иначе
188       Записывает в Value значение Inputs[InBulkElement.InputCurveIndex]
193 Возвращает Value.Get(0.f)
```

<a id="sym-214410"></a>

## FAnimNode_RigMapper::GetLODThreshold

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/AnimNode_RigMapper.cpp, строка 200 · function

```
int32 FAnimNode_RigMapper::GetLODThreshold() const
```

AST · строки 200–203

```
202 Возвращает LODThreshold
```

<a id="sym-214411"></a>

## FAnimNode_RigMapper::InitializeRigMapping

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/AnimNode_RigMapper.cpp, строка 205 · function

```
bool FAnimNode_RigMapper::InitializeRigMapping(USkeletalMesh * TargetMesh)
```

AST · строки 205–255

```
207 Вызывает SCOPE_CYCLE_COUNTER(STAT_RigMapperInitialize)
209 Объявляет — TArray<URigMapperDefinition*> DefinitionsToLoad;
212 Если (TargetMesh)
214   Записывает в LoadedUserData значение Cast<URigMapperDefinitionUserData>(TargetMesh->GetAssetUserDataOfClass(URigMapperDefinitionUserData::StaticClass()))
215   Если (LoadedUserData)
217     Записывает в DefinitionsToLoad значение LoadedUserData->Definitions
220 Если (DefinitionsToLoad.IsEmpty())
222   Записывает в DefinitionsToLoad значение Definitions
225 Записывает в RigMapperProcessor значение FRigMapperProcessor(DefinitionsToLoad)
226 Если (!RigMapperProcessor.IsValid())
228   Возвращает false
230 Записывает в LoadedDefinitions значение MoveTemp(DefinitionsToLoad)
233 Объявляет — const TArray<FName>& InputNames = RigMapperProcessor.GetInputNames();
234 Вызывает InputCurveMappings.Empty()
235 Вызывает InputCurveMappings.Reserve(InputNames.Num())
236 Цикл — for (int32 InputIndex = 0; InputIndex < InputNames.Num(); InputIndex++)
238   Вызывает InputCurveMappings.Add(InputNames[InputIndex], InputIndex)
242 Объявляет — const TArray<FName>& OutputNames = RigMapperProcessor.GetOutputNames();
243 Вызывает OutputCurveMappings.Empty()
244 Вызывает OutputCurveMappings.Reserve(OutputNames.Num())
245 Цикл — for (int32 OutputIndex = 0; OutputIndex < OutputNames.Num(); OutputIndex++)
247   Объявляет — const FName& CurveName = OutputNames[OutputIndex];
250   Объявляет — int32 InputIndex = InputNames.Find(CurveName);
251   Вызывает OutputCurveMappings.Add(OutputNames[OutputIndex], OutputIndex, InputIndex)
254 Возвращает true
```

<a id="sym-214412"></a>

## FacialRigMapping::FRigMapper::IsValid

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapper.cpp, строка 10 · function

```
bool FacialRigMapping::FRigMapper::IsValid() const
```

AST · строки 10–13

```
12 Возвращает !Nodes.IsEmpty() && !OutputNodes.IsEmpty() && OutputNodes.Num() == OutputNames.Num() && !InputNodes.IsEmpty() && InputNodes.Num() == InputNames.Num()
```

<a id="sym-214413"></a>

## FacialRigMapping::FRigMapper::Reset

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapper.cpp, строка 15 · function

```
void FacialRigMapping::FRigMapper::Reset()
```

AST · строки 15–24

```
17 Вызывает Nodes.Empty()
19 Вызывает OutputNodes.Empty()
20 Вызывает OutputNames.Empty()
22 Вызывает InputNodes.Empty()
23 Вызывает InputNames.Empty()
```

<a id="sym-214414"></a>

## FacialRigMapping::FRigMapper::LoadDefinition

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapper.cpp, строка 26 · function

```
bool FacialRigMapping::FRigMapper::LoadDefinition(const URigMapperDefinition * Definition)
```

AST · строки 26–119

```
28 Вызывает Reset()
30 Объявляет — const int32 NumNodes = Definition->Inputs.Num() + Definition->Features.Multiply.Num() + Definition->Features.WeightedSums.Num() + Definition->Features.SDKs.Num() + Definition->Features.MathOps.Num();
36 Вызывает Nodes.Reserve(NumNodes)
38 Вызывает InputNodes.Reserve(Definition->Inputs.Num())
39 Вызывает InputNames.Reserve(Definition->Inputs.Num())
40 Цикл — for (int32 Index = 0; Index < Definition->Inputs.Num(); ++Index)
42   Объявляет — FName InputName = FName(*Definition->Inputs[Index]);
43   Объявляет — FNodePtr Node{ ENodeType::Input, Index};
45   Вызывает InputNodes.Add(Node)
46   Вызывает InputNames.Add(InputName)
48   Вызывает Nodes.Add(InputName, Node)
51 Цикл — for (int32 Index = 0; Index < Definition->Features.Multiply.Num(); ++Index)
53   Вызывает Nodes.Add(FName(*Definition->Features.Multiply[Index].Name), FNodePtr{ENodeType::Multiply, Index})
56 Цикл — for (int32 Index = 0; Index < Definition->Features.WeightedSums.Num(); ++Index)
58   Вызывает Nodes.Add(FName(*Definition->Features.WeightedSums[Index].Name), FNodePtr{ ENodeType::WeightedSum, Index})
61 Цикл — for (int32 Index = 0; Index < Definition->Features.SDKs.Num(); ++Index)
63   Вызывает Nodes.Add(FName(*Definition->Features.SDKs[Index].Name), FNodePtr{ ENodeType::PiecewiseLinear, Index})
66 Цикл — for (int32 Index = 0; Index < Definition->Features.MathOps.Num(); ++Index)
68   Вызывает Nodes.Add(FName(*Definition->Features.MathOps[Index].Name), FNodePtr{ ENodeType::MathOp, Index })
71 Вызывает OutputNodes.Reserve(Definition->Outputs.Num())
72 Вызывает OutputNames.Reserve(Definition->Outputs.Num())
73 Перебор — for (const TPair<FString, FString>& Output : Definition->Outputs)
75   Объявляет — const FName OutputName = FName(*Output.Key);
76   Объявляет — const FName LinkedNodeName = FName(*Output.Value);
78   Если (const FNodePtr* Node = Nodes.Find(LinkedNodeName))
80     Вызывает OutputNodes.Add(*Node)
81     Вызывает OutputNames.Add(OutputName)
85 Если (IsValid())
87   Вызывает NodeCollection.InputNodes.AddDefaulted(Definition->Inputs.Num())
89   Вызывает NodeCollection.MultiplyNodes.AddDefaulted(Definition->Features.Multiply.Num())
90   Цикл — for (int32 Index = 0; Index < NodeCollection.MultiplyNodes.Num(); ++Index)
92     Объявляет — const FRigMapperMultiplyFeature& Feature = Definition->Features.Multiply[Index];
93     Вызывает NodeCollection.MultiplyNodes[Index].Initialize(Feature, Nodes)
96   Вызывает NodeCollection.WeightedSumNodes.AddDefaulted(Definition->Features.WeightedSums.Num())
97   Цикл — for (int32 Index = 0; Index < NodeCollection.WeightedSumNodes.Num(); ++Index)
99     Объявляет — const FRigMapperWsFeature& Feature = Definition->Features.WeightedSums[Index];
100     Вызывает NodeCollection.WeightedSumNodes[Index].Initialize(Feature, Nodes)
103   Вызывает NodeCollection.PiecewiseLinearNodes.AddDefaulted(Definition->Features.SDKs.Num())
104   Цикл — for (int32 Index = 0; Index < NodeCollection.PiecewiseLinearNodes.Num(); ++Index)
106     Объявляет — const FRigMapperSdkFeature& Feature = Definition->Features.SDKs[Index];
107     Вызывает NodeCollection.PiecewiseLinearNodes[Index].Initialize(Feature, Nodes)
110   Вызывает NodeCollection.MathOpNodes.AddDefaulted(Definition->Features.MathOps.Num())
111   Цикл — for (int32 Index = 0; Index < NodeCollection.MathOpNodes.Num(); ++Index)
113     Объявляет — const FRigMapperMathFeature& Feature = Definition->Features.MathOps[Index];
114     Вызывает NodeCollection.MathOpNodes[Index].Initialize(Feature, Nodes)
118 Возвращает IsValid()
```

<a id="sym-214415"></a>

## FacialRigMapping::FRigMapper::SetDirectValue

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapper.cpp, строка 121 · function

```
bool FacialRigMapping::FRigMapper::SetDirectValue(const int32 InputIndex,double Value)
```

AST · строки 121–129

```
123 Если (InputNodes.IsValidIndex(InputIndex))
125   Вызывает InputNodes[InputIndex].SetDirect(NodeCollection, Value)
126   Возвращает true
128 Возвращает false
```

<a id="sym-214416"></a>

## FacialRigMapping::FRigMapper::SetDirectValue

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapper.cpp, строка 131 · function

```
bool FacialRigMapping::FRigMapper::SetDirectValue(const FName & InputName,double Value)
```

AST · строки 131–134

```
133 Возвращает SetDirectValue(InputNames.Find(InputName), Value)
```

<a id="sym-214417"></a>

## FacialRigMapping::FRigMapper::GetOutputValues

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapper.cpp, строка 136 · function

```
TMap<FName,double> FacialRigMapping::FRigMapper::GetOutputValues(bool bSkipUnset) const
```

AST · строки 136–151

```
138 Объявляет — TMap<FName, double> OutValues;
139 Вызывает OutValues.Reserve(OutputNodes.Num())
141 Цикл — for (int32 NodeIndex = 0; NodeIndex < OutputNodes.Num(); NodeIndex++)
143   Объявляет — double OutputValue = 0.0f;
144   Если (OutputNodes[NodeIndex].TryGetValue(NodeCollection, OutputValue) || !bSkipUnset)
146     Вызывает OutValues.Add(OutputNames[NodeIndex], OutputValue)
150 Возвращает OutValues
```

<a id="sym-214418"></a>

## FacialRigMapping::FRigMapper::GetOutputNames

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapper.cpp, строка 153 · function

```
const TArray<FName> & FacialRigMapping::FRigMapper::GetOutputNames() const
```

Границы Ctags · строки 153–156

```
155 Возвращает OutputNames
```

<a id="sym-214419"></a>

## FacialRigMapping::FRigMapper::GetOutputValuesInOrder

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapper.cpp, строка 158 · function

```
void FacialRigMapping::FRigMapper::GetOutputValuesInOrder(TArray<double> & OutValues) const
```

AST · строки 158–170

```
160 Если (OutValues.Num() != OutputNodes.Num())
162   Вызывает OutValues.Reset(OutputNodes.Num())
163   Вызывает OutValues.AddZeroed(OutputNodes.Num())
166 Цикл — for (int32 NodeIndex = 0; NodeIndex < OutputNodes.Num(); NodeIndex++)
168   Записывает в OutValues[NodeIndex] значение OutputNodes[NodeIndex].GetValue(NodeCollection)
```

<a id="sym-214420"></a>

## FacialRigMapping::FRigMapper::GetOptionalOutputValuesInOrder

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapper.cpp, строка 172 · function

```
void FacialRigMapping::FRigMapper::GetOptionalOutputValuesInOrder(TArray<TOptional<double>> & OutValues) const
```

AST · строки 172–193

```
174 Если (OutValues.Num() != OutputNodes.Num())
176   Вызывает OutValues.Reset(OutputNodes.Num())
177   Вызывает OutValues.AddDefaulted(OutputNodes.Num())
180 Цикл — for (int32 NodeIndex = 0; NodeIndex < OutputNodes.Num(); NodeIndex++)
182   Объявляет — double OutputValue;
184   Если (OutputNodes[NodeIndex].TryGetValue(NodeCollection, OutputValue))
186     Записывает в OutValues[NodeIndex] значение OutputValue
188   Иначе
190     Вызывает OutValues[NodeIndex].Reset()
```

<a id="sym-214421"></a>

## FacialRigMapping::FRigMapper::GetOptionalFloatOutputValuesInOrder

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapper.cpp, строка 195 · function

```
void FacialRigMapping::FRigMapper::GetOptionalFloatOutputValuesInOrder(TArray<TOptional<float>> & OutValues) const
```

AST · строки 195–216

```
197 Если (OutValues.Num() != OutputNodes.Num())
199   Вызывает OutValues.Reset(OutputNodes.Num())
200   Вызывает OutValues.AddDefaulted(OutputNodes.Num())
203 Цикл — for (int32 NodeIndex = 0; NodeIndex < OutputNodes.Num(); NodeIndex++)
205   Объявляет — double OutputValue;
207   Если (OutputNodes[NodeIndex].TryGetValue(NodeCollection, OutputValue))
209     Записывает в OutValues[NodeIndex] значение OutputValue
211   Иначе
213     Вызывает OutValues[NodeIndex].Reset()
```

<a id="sym-214422"></a>

## FacialRigMapping::FRigMapper::SetDirty

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapper.cpp, строка 218 · function

```
void FacialRigMapping::FRigMapper::SetDirty()
```

AST · строки 218–224

```
220 Перебор — for (TPair<FName, FNodePtr>& Node : Nodes)
222   Вызывает Node.Value.Reset(NodeCollection)
```

<a id="sym-214423"></a>

## FacialRigMapping::FRigMapper::GetInputNames

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapper.cpp, строка 226 · function

```
const TArray<FName> & FacialRigMapping::FRigMapper::GetInputNames() const
```

Границы Ctags · строки 226–229

```
228 Возвращает InputNames
```

<a id="sym-214424"></a>

## FacialRigMapping::FNodePtr::FNodePtr

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapper.cpp, строка 235 · function

```
FacialRigMapping::FNodePtr::FNodePtr(ENodeType InNodeType,int32 InDataIndex)
```

AST · строки 235–239

```
236 Инициализирует — : DataIndex(InDataIndex) , NodeType(InNodeType)
238 Пустое тело функции.
```

<a id="sym-214425"></a>

## FacialRigMapping::FNodePtr::TryGetValue

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapper.cpp, строка 241 · function

```
bool FacialRigMapping::FNodePtr::TryGetValue(const FNodeCollection & NodeCollection,double & OutValue) const
```

AST · строки 241–257

```
243 Выбор ветви — switch (NodeType)
245   Ветка ENodeType::Input
246     Возвращает NodeCollection.InputNodes[DataIndex].TryGetValue(NodeCollection, OutValue)
247   Ветка ENodeType::WeightedSum
248     Возвращает NodeCollection.WeightedSumNodes[DataIndex].TryGetValue(NodeCollection, OutValue)
249   Ветка ENodeType::PiecewiseLinear
250     Возвращает NodeCollection.PiecewiseLinearNodes[DataIndex].TryGetValue(NodeCollection, OutValue)
251   Ветка ENodeType::Multiply
252     Возвращает NodeCollection.MultiplyNodes[DataIndex].TryGetValue(NodeCollection, OutValue)
253   Ветка ENodeType::MathOp
254     Возвращает NodeCollection.MathOpNodes[DataIndex].TryGetValue(NodeCollection, OutValue)
256 Возвращает false
```

<a id="sym-214426"></a>

## FacialRigMapping::FNodePtr::IsInitialized

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapper.cpp, строка 259 · function

```
bool FacialRigMapping::FNodePtr::IsInitialized(const FNodeCollection & NodeCollection) const
```

AST · строки 259–275

```
261 Выбор ветви — switch (NodeType)
263   Ветка ENodeType::Input
264     Возвращает true
265   Ветка ENodeType::WeightedSum
266     Возвращает NodeCollection.WeightedSumNodes[DataIndex].IsInitialized()
267   Ветка ENodeType::PiecewiseLinear
268     Возвращает NodeCollection.PiecewiseLinearNodes[DataIndex].IsInitialized()
269   Ветка ENodeType::Multiply
270     Возвращает NodeCollection.MultiplyNodes[DataIndex].IsInitialized()
271   Ветка ENodeType::MathOp
272     Возвращает NodeCollection.MathOpNodes[DataIndex].IsInitialized()
274 Возвращает false
```

<a id="sym-214427"></a>

## FacialRigMapping::FNodePtr::GetValue

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapper.cpp, строка 277 · function

```
double FacialRigMapping::FNodePtr::GetValue(const FNodeCollection & NodeCollection) const
```

AST · строки 277–282

```
279 Объявляет — double Value = 0.0;
280 Вызывает TryGetValue(NodeCollection, Value)
281 Возвращает Value
```

<a id="sym-214428"></a>

## FacialRigMapping::FNodePtr::SetDirect

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapper.cpp, строка 284 · function

```
void FacialRigMapping::FNodePtr::SetDirect(FNodeCollection & NodeCollection,double Value)
```

AST · строки 284–299

```
286 Выбор ветви — switch (NodeType)
288   Ветка ENodeType::Input
289     Возвращает NodeCollection.InputNodes[DataIndex].SetDirect(Value)
290   Ветка ENodeType::WeightedSum
291     Возвращает NodeCollection.WeightedSumNodes[DataIndex].SetDirect(Value)
292   Ветка ENodeType::PiecewiseLinear
293     Возвращает NodeCollection.PiecewiseLinearNodes[DataIndex].SetDirect(Value)
294   Ветка ENodeType::Multiply
295     Возвращает NodeCollection.MultiplyNodes[DataIndex].SetDirect(Value)
296   Ветка ENodeType::MathOp
297     Возвращает NodeCollection.MathOpNodes[DataIndex].SetDirect(Value)
```

<a id="sym-214429"></a>

## FacialRigMapping::FNodePtr::Reset

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapper.cpp, строка 301 · function

```
void FacialRigMapping::FNodePtr::Reset(FNodeCollection & NodeCollection)
```

AST · строки 301–316

```
303 Выбор ветви — switch (NodeType)
305   Ветка ENodeType::Input
306     Возвращает NodeCollection.InputNodes[DataIndex].Reset()
307   Ветка ENodeType::WeightedSum
308     Возвращает NodeCollection.WeightedSumNodes[DataIndex].Reset()
309   Ветка ENodeType::PiecewiseLinear
310     Возвращает NodeCollection.PiecewiseLinearNodes[DataIndex].Reset()
311   Ветка ENodeType::Multiply
312     Возвращает NodeCollection.MultiplyNodes[DataIndex].Reset()
313   Ветка ENodeType::MathOp
314     Возвращает NodeCollection.MathOpNodes[DataIndex].Reset()
```

<a id="sym-214430"></a>

## FacialRigMapping::FEvalNodeWeightedSum::Initialize

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapper.cpp, строка 322 · function

```
void FacialRigMapping::FEvalNodeWeightedSum::Initialize(const FRigMapperWsFeature & FeatureDefinition,const TMap<FName,FNodePtr> & Nodes)
```

AST · строки 322–343

```
324 Если (FeatureDefinition.Range.bHasLowerBound)
326   Вызывает Range.SetLowerBound(TRange<double>::BoundsType(FeatureDefinition.Range.LowerBound))
328 Если (FeatureDefinition.Range.bHasUpperBound)
330   Вызывает Range.SetUpperBound(TRange<double>::BoundsType(FeatureDefinition.Range.UpperBound))
333 Перебор — for (const TPair<FString, double>& Pair : FeatureDefinition.Inputs)
335   Если (const FNodePtr* Node = Nodes.Find(FName(*Pair.Key)))
337     Вызывает WeightedLinkedInputs.Emplace(*Node, Pair.Value)
342 Записывает в bInitialized значение WeightedLinkedInputs.Num() == FeatureDefinition.Inputs.Num()
```

<a id="sym-214431"></a>

## FacialRigMapping::FEvalNodeWeightedSum::Evaluate

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapper.cpp, строка 345 · function

```
bool FacialRigMapping::FEvalNodeWeightedSum::Evaluate(const FNodeCollection & NodeCollection,double & OutValue) const
```

AST · строки 345–371

```
347 Объявляет — bool bInputEvaluated = false;
348 Записывает в OutValue значение 0
350 Перебор — for (const TPair<FNodePtr, double>& WeightedInput : WeightedLinkedInputs)
352   Объявляет — double InputValue = 0.0f;
354   Если (WeightedInput.Key.TryGetValue(NodeCollection, InputValue))
356     Записывает в bInputEvaluated значение true
358   Обновляет OutValue операцией += с InputValue * WeightedInput.Value
361 Если (Range.HasLowerBound() && OutValue < Range.GetLowerBoundValue())
363   Записывает в OutValue значение Range.GetLowerBoundValue()
365 Если (Range.HasUpperBound() && OutValue > Range.GetUpperBoundValue())
367   Записывает в OutValue значение Range.GetUpperBoundValue()
370 Возвращает bInputEvaluated
```

<a id="sym-214432"></a>

## FacialRigMapping::FEvalNodePiecewiseLinear::Initialize

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapper.cpp, строка 377 · function

```
void FacialRigMapping::FEvalNodePiecewiseLinear::Initialize(const FRigMapperSdkFeature & FeatureDefinition,const TMap<FName,FNodePtr> & Nodes)
```

AST · строки 377–394

```
379 Записывает в LinkedInput значение FNodePtr{}
381 Если (const FNodePtr* Node = Nodes.Find(FName(*FeatureDefinition.Input)))
383   Записывает в LinkedInput значение *Node
386 Вызывает Keys.Reserve(FeatureDefinition.Keys.Num())
387 Перебор — for (const FRigMapperSdkKey& Key : FeatureDefinition.Keys)
389   Вызывает Keys.Emplace(Key.In, Key.Out)
391 Вызывает Keys.Sort([](const TPair<double, double>& Key1, const TPair<double, double>& Key2) { return Key1.Key < Key2.Key; })
393 Записывает в bInitialized значение LinkedInput.IsValid()
```

<a id="sym-214433"></a>

## FacialRigMapping::FEvalNodePiecewiseLinear::Initialize::__anon60942d100102

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapper.cpp, строка 391 · function

```
FacialRigMapping::FEvalNodePiecewiseLinear::Initialize::__anon60942d100102(const TPair<double, double>& Key1, const TPair<double, double>& Key2)
```

Лямбда AST · строки 391–391

```
391 Захват лямбды — []
391 Возвращает Key1.Key < Key2.Key
```

<a id="sym-214434"></a>

## FacialRigMapping::FEvalNodePiecewiseLinear::Evaluate

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapper.cpp, строка 396 · function

```
bool FacialRigMapping::FEvalNodePiecewiseLinear::Evaluate(const FNodeCollection & NodeCollection,double & OutValue) const
```

AST с фрагментами · строки 396–412

```
398 Объявляет — double InputValue = 0.0f;
400 Если (!LinkedInput.TryGetValue(NodeCollection, InputValue))
402   Возвращает false
405 Если (!Evaluate_Static(InputValue, Keys, OutValue))
407   Вызывает UE_LOGF(LogRigMapper, Warning, "PiecewiseLinear could not calculate the output value")
408   Возвращает false
411 Возвращает true
```

<a id="sym-214435"></a>

## FacialRigMapping::FEvalNodePiecewiseLinear::Evaluate_Static

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapper.cpp, строка 414 · function

```
bool FacialRigMapping::FEvalNodePiecewiseLinear::Evaluate_Static(const double InputValue,TConstArrayView<TPair<double,double>> Keys,double & OutValue)
```

AST · строки 414–449

```
416 Если (InputValue <= Keys[0].Key)
418   Записывает в OutValue значение Keys[0].Value
419   Возвращает true
422 Если (InputValue >= Keys.Last().Key)
424   Записывает в OutValue значение Keys.Last().Value
425   Возвращает true
428 Цикл — for (int32 KeyIndex = 1; KeyIndex < Keys.Num(); KeyIndex++)
430   Объявляет — const TPair<double, double>& CurrentKey = Keys[KeyIndex];
432   Если (InputValue == CurrentKey.Key)
434     Записывает в OutValue значение CurrentKey.Value
435     Возвращает true
437   Если (InputValue < CurrentKey.Key)
439     Объявляет — const TPair<double, double>& PrevKey = Keys[KeyIndex - 1];
441     Объявляет — const double Percent = (InputValue - PrevKey.Key) / (CurrentKey.Key - PrevKey.Key);
443     Записывает в OutValue значение PrevKey.Value + Percent * (CurrentKey.Value - PrevKey.Value)
444     Возвращает true
448 Возвращает false
```

<a id="sym-214436"></a>

## FacialRigMapping::FEvalNodeMultiply::Initialize

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapper.cpp, строка 455 · function

```
void FacialRigMapping::FEvalNodeMultiply::Initialize(const FRigMapperMultiplyFeature & FeatureDefinition,const TMap<FName,FNodePtr> & Nodes)
```

AST · строки 455–472

```
457 Вызывает LinkedInputs.Empty(FeatureDefinition.Inputs.Num())
459 Перебор — for (const FString& InputName : FeatureDefinition.Inputs)
461   Если (const FNodePtr* Node = Nodes.Find(FName(*InputName)))
463     Если (Node->IsValid())
465       Вызывает LinkedInputs.Add(*Node)
471 Записывает в bInitialized значение LinkedInputs.Num() == FeatureDefinition.Inputs.Num()
```

<a id="sym-214437"></a>

## FacialRigMapping::FEvalNodeMultiply::Evaluate

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapper.cpp, строка 474 · function

```
bool FacialRigMapping::FEvalNodeMultiply::Evaluate(const FNodeCollection & NodeCollection,double & OutValue) const
```

AST · строки 474–496

```
476 Если (LinkedInputs.IsEmpty())
478   Возвращает false
481 Записывает в OutValue значение 1.0
482 Объявляет — bool bInputEvaluated = false;
484 Перебор — for (const FNodePtr& Input : LinkedInputs)
486   Объявляет — double InputValue = 0.0f;
488   Если (Input.TryGetValue(NodeCollection, InputValue))
490     Записывает в bInputEvaluated значение true
492   Обновляет OutValue операцией *= с InputValue
495 Возвращает bInputEvaluated
```

<a id="sym-214438"></a>

## FacialRigMapping::FEvalNodeMathOp::Initialize

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapper.cpp, строка 502 · function

```
void FacialRigMapping::FEvalNodeMathOp::Initialize(const FRigMapperMathFeature & FeatureDefinition,const TMap<FName,FNodePtr> & Nodes)
```

AST · строки 502–529

```
504 Записывает в Operation значение FeatureDefinition.Operation
505 Вызывает LinkedInputs.Reserve(FeatureDefinition.Inputs.Num())
507 Записывает в bInitialized значение true
508 Цикл — for (int32 i = 0; i < FeatureDefinition.Inputs.Num(); ++i)
510   Объявляет — FMathInput& Input = LinkedInputs.AddDefaulted_GetRef();
512   Объявляет — const FString& NodeName = FeatureDefinition.Inputs[i].NodeName;
513   Если (!NodeName.IsEmpty())
515     Если (const FNodePtr* FoundNode = Nodes.Find(FName(*NodeName)))
517       Записывает в Input.Node значение *FoundNode
519     Иначе
522       Записывает в bInitialized значение false
523       Выходит из ближайшего цикла или switch — break;
527   Записывает в Input.ConstantValue значение FeatureDefinition.Inputs[i].ConstantValue
```

<a id="sym-214439"></a>

## FacialRigMapping::FEvalNodeMathOp::Evaluate

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapper.cpp, строка 531 · function

```
bool FacialRigMapping::FEvalNodeMathOp::Evaluate(const FNodeCollection & NodeCollection,double & OutValue) const
```

AST · строки 531–674

```
533 Объявляет — auto GetInputValue = [this, &NodeCollection](int32 Index, double& Value) -> bool { const FMathInput& Input = LinkedInputs[Index]; if (Input.Node.IsValid()) { return Input.Node.TryGetValue(NodeCollection, Value); } // Node not connected, use constant value Value = Input.ConstantValue; return true; };
546 Если (LinkedInputs.IsEmpty())
546   Возвращает false
548 Объявляет — double First = 0.0;
549 Если (!GetInputValue(0, First))
549   Возвращает false
551 Выбор ветви — switch (Operation)
553   Ветка ERigMapperMathOperation::Abs
553     Записывает в OutValue значение FMath::Abs(First)
553     Выходит из ближайшего цикла или switch — break;
554   Ветка ERigMapperMathOperation::Negate
554     Записывает в OutValue значение -First
554     Выходит из ближайшего цикла или switch — break;
555   Ветка ERigMapperMathOperation::Floor
555     Записывает в OutValue значение FMath::FloorToDouble(First)
555     Выходит из ближайшего цикла или switch — break;
556   Ветка ERigMapperMathOperation::Ceil
556     Записывает в OutValue значение FMath::CeilToDouble(First)
556     Выходит из ближайшего цикла или switch — break;
557   Ветка ERigMapperMathOperation::Round
557     Записывает в OutValue значение FMath::RoundToDouble(First)
557     Выходит из ближайшего цикла или switch — break;
558   Ветка ERigMapperMathOperation::Min
560     Записывает в OutValue значение First
561     Цикл — for (int32 i = 1; i < LinkedInputs.Num(); ++i)
563       Объявляет — double Val;
564       Если (!GetInputValue(i, Val))
564         Возвращает false
565       Записывает в OutValue значение FMath::Min(OutValue, Val)
567     Выходит из ближайшего цикла или switch — break;
569   Ветка ERigMapperMathOperation::Max
571     Записывает в OutValue значение First
572     Цикл — for (int32 i = 1; i < LinkedInputs.Num(); ++i)
574       Объявляет — double Val;
575       Если (!GetInputValue(i, Val))
575         Возвращает false
576       Записывает в OutValue значение FMath::Max(OutValue, Val)
578     Выходит из ближайшего цикла или switch — break;
580   Ветка ERigMapperMathOperation::Average
582     Объявляет — double Sum = First;
583     Цикл — for (int32 i = 1; i < LinkedInputs.Num(); ++i)
585       Объявляет — double Val;
586       Если (!GetInputValue(i, Val))
586         Возвращает false
587       Обновляет Sum операцией += с Val
589     Записывает в OutValue значение Sum / LinkedInputs.Num()
590     Выходит из ближайшего цикла или switch — break;
592   Ветка ERigMapperMathOperation::Multiply
594     Объявляет — double Product = First;
595     Цикл — for (int32 i = 1; i < LinkedInputs.Num(); ++i)
597       Если (FMath::IsNearlyZero(Product))
599         Выходит из ближайшего цикла или switch — break;
601       Объявляет — double Val;
602       Если (!GetInputValue(i, Val))
602         Возвращает false
603       Обновляет Product операцией *= с Val
605     Записывает в OutValue значение Product
606     Выходит из ближайшего цикла или switch — break;
608   Ветка ERigMapperMathOperation::Divide
610     Объявляет — double Quotient = First;
611     Цикл — for (int32 i = 1; i < LinkedInputs.Num(); ++i)
613       Если (FMath::IsNearlyZero(Quotient))
613         Выходит из ближайшего цикла или switch — break;
614       Объявляет — double Divisor;
615       Если (!GetInputValue(i, Divisor))
615         Возвращает false
616       Записывает в Quotient значение FMath::IsNearlyZero(Divisor) ? 0.0 : Quotient / Divisor
618     Записывает в OutValue значение Quotient
619     Выходит из ближайшего цикла или switch — break;
621   Ветка ERigMapperMathOperation::Sum
623     Объявляет — double Sum = First;
624     Цикл — for (int32 i = 1; i < LinkedInputs.Num(); ++i)
626       Объявляет — double Val;
627       Если (!GetInputValue(i, Val))
627         Возвращает false
628       Обновляет Sum операцией += с Val
630     Записывает в OutValue значение Sum
631     Выходит из ближайшего цикла или switch — break;
633   Ветка ERigMapperMathOperation::Clamp
635     Объявляет — double MinVal, MaxVal;
636     Если (LinkedInputs.Num() < 3)
638       Возвращает false
640     Если (!GetInputValue(1, MinVal))
642       Возвращает false
644     Если (!GetInputValue(2, MaxVal))
646       Возвращает false
648     Записывает в OutValue значение FMath::Clamp(First, MinVal, MaxVal)
649     Выходит из ближайшего цикла или switch — break;
651   Ветка ERigMapperMathOperation::Lerp
653     Объявляет — double B, Alpha;
654     Если (LinkedInputs.Num() < 3)
656       Возвращает false
658     Если (!GetInputValue(1, B))
660       Возвращает false
662     Если (!GetInputValue(2, Alpha))
664       Возвращает false
666     Записывает в OutValue значение FMath::Lerp(First, B, Alpha)
667     Выходит из ближайшего цикла или switch — break;
669   Ветка default
670     Записывает в OutValue значение First
671     Возвращает false
673 Возвращает true
```

<a id="sym-214440"></a>

## FacialRigMapping::FEvalNodeMathOp::Evaluate::__anon60942d100202

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapper.cpp, строка 534 · function

```
bool FacialRigMapping::FEvalNodeMathOp::Evaluate::__anon60942d100202(int32 Index, double& Value)
```

Лямбда AST · строки 534–544

```
533 Захват лямбды — [this, &NodeCollection]
535 Объявляет — const FMathInput& Input = LinkedInputs[Index];
537 Если (Input.Node.IsValid())
539   Возвращает Input.Node.TryGetValue(NodeCollection, Value)
542 Записывает в Value значение Input.ConstantValue
543 Возвращает true
```

<a id="sym-214441"></a>

## FRigMapperFeature::IsValid

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 18 · function

```
bool FRigMapperFeature::IsValid(const TArray<FString> & InputNames,bool bWarn,FRigMapperValidationContext * OutContext) const
```

AST с фрагментами · строки 18–91

```
20 Объявляет — bool bValid = true;
22 Если (Name.IsEmpty())
24   Объявляет — const FString Message = TEXT("Invalid (empty) feature name");
25   Если (OutContext)
27     Вызывает OutContext->AddError(Message)
29   Иначе
31     Вызывает UE_LOG(LogRigMapper, Warning, TEXT("%s"), *Message)
33   Записывает в bValid значение false
36 Если (GetFeatureType() != ERigMapperFeatureType::Input && GetFeatureType() != ERigMapperFeatureType::NullOutput)
38   Объявляет — TArray<FString> FeatureInputs;
39   Вызывает GetInputs(FeatureInputs)
41   Если (FeatureInputs.Contains(Name))
43     Объявляет — const FString Message = FString::Printf(TEXT("Feature %ls is referencing itself"), *Name);
44     Если (OutContext)
46       Вызывает OutContext->AddError(Message)
48     Иначе
50       Вызывает UE_LOG(LogRigMapper, Warning, TEXT("%s"), *Message)
52     Записывает в bValid значение false
55   Если (FeatureInputs.IsEmpty())
57     Объявляет — const FString Message = FString::Printf(TEXT("Feature %ls does not reference any input"), *Name);
58     Если (OutContext)
60       Вызывает OutContext->AddError(Message)
62     Иначе
64       Вызывает UE_LOG(LogRigMapper, Warning, TEXT("%s"), *Message)
66     Записывает в bValid значение false
69   Перебор — for (const FString& Input : FeatureInputs)
71     Если (GetFeatureType() == ERigMapperFeatureType::MathOp && Input.IsEmpty())
73       Переходит к следующей итерации — continue;
75     Если (!InputNames.Contains(Input))
77       Объявляет — const FString Message = FString::Printf(TEXT("Undefined input or feature %ls referenced in feature %ls"), *Input, *Name);
78       Если (OutContext)
80         Вызывает OutContext->AddError(Message)
82       Иначе
84         Вызывает UE_LOG(LogRigMapper, Warning, TEXT("%s"), *Message)
86       Записывает в bValid значение false
90 Возвращает bValid
```

<a id="sym-214442"></a>

## FRigMapperFeature::GetJsonArray

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 93 · function

```
bool FRigMapperFeature::GetJsonArray(TSharedPtr<FJsonObject> JsonObject,TArray<TSharedPtr<FJsonValue>> & OutArray,const FString & Identifier,const FString & OwnerIdentifier) const
```

AST с фрагментами · строки 93–111

```
95 Если (!OwnerIdentifier.IsEmpty())
97   Если (!JsonObject->HasTypedField<EJson::Object>(*OwnerIdentifier))
99     Вызывает UE_LOGF(LogRigMapper, Warning, "Missing '%ls' field for feature %ls", *OwnerIdentifier, *Name)
100     Возвращает false
102   Записывает в JsonObject значение JsonObject->GetObjectField(OwnerIdentifier)
104 Если (!JsonObject->HasTypedField<EJson::Array>(*Identifier))
106   Вызывает UE_LOGF(LogRigMapper, Warning, "Missing '%ls' field for feature %ls", *Identifier, *Name)
107   Возвращает false
109 Записывает в OutArray значение JsonObject->GetArrayField(*Identifier)
110 Возвращает true
```

<a id="sym-214443"></a>

## FRigMapperMultiplyFeature::LoadFromJsonObject

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 113 · function

```
bool FRigMapperMultiplyFeature::LoadFromJsonObject(const TSharedPtr<FJsonObject> & JsonObject)
```

AST с фрагментами · строки 113–132

```
115 Объявляет — TArray<TSharedPtr<FJsonValue>> InputFeatures;
117 Если (!GetJsonArray(JsonObject, InputFeatures, TEXT("input_features")))
119   Возвращает false
121 Если (InputFeatures.Num() < 2)
123   Вызывает UE_LOGF(LogRigMapper, Warning, "Feature %ls does not reference enough input", *Name)
124   Возвращает false
126 Перебор — for (const auto& InputFeature : InputFeatures)
128   Вызывает Inputs.Add(InputFeature->AsString())
131 Возвращает true
```

<a id="sym-214444"></a>

## FRigMapperMultiplyFeature::IsValid

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 134 · function

```
bool FRigMapperMultiplyFeature::IsValid(const TArray<FString> & InputNames,bool bWarn,FRigMapperValidationContext * OutContext) const
```

AST с фрагментами · строки 134–153

```
136 Объявляет — bool bValid = FRigMapperFeature::IsValid(InputNames, bWarn, OutContext);
138 Если (bValid && Inputs.Num() < 2)
140   Объявляет — const FString Message = FString::Printf(TEXT("Feature %ls does not reference enough input"), *Name);
141   Если (OutContext)
143     Вызывает OutContext->AddError(Message)
145   Иначе
147     Вызывает UE_LOG(LogRigMapper, Warning, TEXT("%s"), *Message)
149   Возвращает false
152 Возвращает bValid
```

<a id="sym-214445"></a>

## FRigMapperWsFeature::LoadFromJsonObject

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 155 · function

```
bool FRigMapperWsFeature::LoadFromJsonObject(const TSharedPtr<FJsonObject> & JsonObject)
```

AST с фрагментами · строки 155–194

```
157 Объявляет — TArray<TSharedPtr<FJsonValue>> JsonInputs;
158 Если (!GetJsonArray(JsonObject, JsonInputs, TEXT("input_features")))
160   Возвращает false
163 Объявляет — TArray<TSharedPtr<FJsonValue>> JsonWeights;
164 Если (!GetJsonArray(JsonObject, JsonWeights, TEXT("weights"), TEXT("params")))
166   Возвращает false
168 Если (JsonWeights.Num() != JsonInputs.Num())
170   Вызывает UE_LOGF(LogRigMapper, Warning, "Number of inputs does not match number of weights for feature %ls", *Name)
171   Возвращает false
173 Цикл — for (int32 InputIndex = 0; InputIndex < JsonInputs.Num(); InputIndex++)
175   Вызывает Inputs.Add(JsonInputs[InputIndex]->AsString(), JsonWeights[InputIndex]->AsNumber())
178 Записывает в Range.bHasLowerBound значение JsonObject->GetObjectField(TEXT("params"))->HasField(TEXT("min"))
179 Если (Range.bHasLowerBound)
181   Записывает в Range.LowerBound значение JsonObject->GetObjectField(TEXT("params"))->GetNumberField(TEXT("min"))
183 Записывает в Range.bHasUpperBound значение JsonObject->GetObjectField(TEXT("params"))->HasField(TEXT("max"))
184 Если (Range.bHasUpperBound)
186   Записывает в Range.UpperBound значение JsonObject->GetObjectField(TEXT("params"))->GetNumberField(TEXT("max"))
188 Если (Range.bHasLowerBound && Range.bHasUpperBound && Range.LowerBound > Range.UpperBound)
190   Вызывает UE_LOGF(LogRigMapper, Warning, "Invalid range for feature %ls", *Name)
191   Возвращает false
193 Возвращает true
```

<a id="sym-214446"></a>

## FRigMapperWsFeature::IsValid

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 196 · function

```
bool FRigMapperWsFeature::IsValid(const TArray<FString> & InputNames,bool bWarn,FRigMapperValidationContext * OutContext) const
```

AST с фрагментами · строки 196–256

```
198 Объявляет — bool bValid = FRigMapperFeature::IsValid(InputNames, bWarn, OutContext);
200 Объявляет — double TotalWeight = 0;
201 Перебор — for (const TPair<FString, double>& InputWeight : Inputs)
203   Обновляет TotalWeight операцией += с InputWeight.Value
205 Если (bWarn && TotalWeight == 0)
207   Объявляет — const FString Message = FString::Printf(TEXT("Total Weights for feature %ls add up to 0"), *Name);
208   Если (OutContext)
210     Вызывает OutContext->AddWarning(Message)
212   Иначе
214     Вызывает UE_LOG(LogRigMapper, Warning, TEXT("%s"), *Message)
217 Если (bWarn && !Range.bHasLowerBound && TotalWeight < -1.000001f)
219   Объявляет — const FString Message = FString::Printf(TEXT("Total Weights for feature %ls are quite low (%f) even though a lower range bound was not set"), *Name, TotalWeight);
220   Если (OutContext)
222     Вызывает OutContext->AddWarning(Message)
224   Иначе
226     Вызывает UE_LOG(LogRigMapper, Warning, TEXT("%s"), *Message)
229 Если (bWarn && !Range.bHasUpperBound && TotalWeight > 1.000001f)
231   Объявляет — const FString Message = FString::Printf(TEXT("Total Weights for feature %ls are quite high (%f) even though an upper range bound was not set"), *Name, TotalWeight);
232   Если (OutContext)
234     Вызывает OutContext->AddWarning(Message)
236   Иначе
238     Вызывает UE_LOG(LogRigMapper, Warning, TEXT("%s"), *Message)
241 Если (Range.bHasLowerBound && Range.bHasUpperBound && Range.LowerBound > Range.UpperBound)
243   Объявляет — const FString Message = FString::Printf(TEXT("Range of [%f-%f] for feature %ls is invalid"), Range.LowerBound, Range.UpperBound, *Name);
244   Если (OutContext)
246     Вызывает OutContext->AddError(Message)
248   Иначе
250     Вызывает UE_LOG(LogRigMapper, Warning, TEXT("%s"), *Message)
252   Записывает в bValid значение false
255 Возвращает bValid
```

<a id="sym-214447"></a>

## FRigMapperWsFeature::GetInputs

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 258 · function

```
void FRigMapperWsFeature::GetInputs(TArray<FString> & OutInputs) const
```

Передаёт управление Inputs.GenerateKeyArray с аргументами OutInputs. Сам вызов записан как отдельная инструкция.

AST · строки 258–261

```
260 Вызывает Inputs.GenerateKeyArray(OutInputs)
```

<a id="sym-214448"></a>

## FRigMapperSdkFeature::LoadFromJsonObject

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 263 · function

```
bool FRigMapperSdkFeature::LoadFromJsonObject(const TSharedPtr<FJsonObject> & JsonObject)
```

AST с фрагментами · строки 263–305

```
265 Объявляет — TArray<TSharedPtr<FJsonValue>> JsonInputs;
266 Если (!GetJsonArray(JsonObject, JsonInputs, TEXT("input_features")))
268   Возвращает false
270 Если (JsonInputs.Num() != 1)
272   Вызывает UE_LOGF(LogRigMapper, Warning, "Sdk feature %ls should have a single element in the 'input_features' array field", *Name)
273   Возвращает false
275 Записывает в Input значение JsonInputs[0]->AsString()
277 Объявляет — TArray<TSharedPtr<FJsonValue>> InValues;
278 Если (!GetJsonArray(JsonObject, InValues, TEXT("in_val"), TEXT("params")))
280   Возвращает false
283 Объявляет — TArray<TSharedPtr<FJsonValue>> OutValues;
284 Если (!GetJsonArray(JsonObject, OutValues, TEXT("out_val"), TEXT("params")))
286   Возвращает false
289 Если (InValues.Num() < 2)
291   Вызывает UE_LOGF(LogRigMapper, Warning, "Not enough keys for SDK feature %ls (expected minimum 2, got %d)", *Name, InValues.Num())
293 Если (InValues.Num() != OutValues.Num())
295   Вызывает UE_LOGF(LogRigMapper, Warning, "Number of input values does not match number of output values for feature %ls", *Name)
296   Возвращает false
298 Цикл — for (int32 ValueIndex = 0 ; ValueIndex < InValues.Num(); ValueIndex++)
300   Вызывает Keys.Add({ InValues[ValueIndex]->AsNumber(), OutValues[ValueIndex]->AsNumber() })
302 Вызывает Keys.Sort([](const FRigMapperSdkKey& Key1, const FRigMapperSdkKey Key2) { return Key1.In < Key2.In; })
304 Возвращает true
```

<a id="sym-214449"></a>

## FRigMapperSdkFeature::LoadFromJsonObject::__anon214e56b90102

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 302 · function

```
FRigMapperSdkFeature::LoadFromJsonObject::__anon214e56b90102(const FRigMapperSdkKey& Key1, const FRigMapperSdkKey Key2)
```

Лямбда AST · строки 302–302

```
302 Захват лямбды — []
302 Возвращает Key1.In < Key2.In
```

<a id="sym-214450"></a>

## FRigMapperSdkFeature::IsValid

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 307 · function

```
bool FRigMapperSdkFeature::IsValid(const TArray<FString> & InputNames,bool bWarn,FRigMapperValidationContext * OutContext) const
```

AST с фрагментами · строки 307–326

```
309 Объявляет — bool bValid = FRigMapperFeature::IsValid(InputNames, bWarn, OutContext);
311 Если (Keys.Num() < 2)
313   Объявляет — const FString Message = FString::Printf(TEXT("Not enough keys for SDK feature %ls (expected minimum 2, got %d)"), *Name, Keys.Num());
314   Если (OutContext)
316     Вызывает OutContext->AddError(Message)
318   Иначе
320     Вызывает UE_LOG(LogRigMapper, Warning, TEXT("%s"), *Message)
322   Записывает в bValid значение false
325 Возвращает bValid
```

<a id="sym-214451"></a>

## FRigMapperMathFeature::LoadFromJsonObject

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 360 · function

```
bool FRigMapperMathFeature::LoadFromJsonObject(const TSharedPtr<FJsonObject> & JsonObject)
```

AST с фрагментами · строки 360–396

```
362 Объявляет — const FString OperationStr = JsonObject->GetStringField(TEXT("operation"));
363 Если (const ERigMapperMathOperation* FoundOp = MathOpStringToEnum.Find(OperationStr))
365   Записывает в Operation значение *FoundOp
367 Иначе
369   Вызывает UE_LOGF(LogRigMapper, Warning, "Unknown math operation '%ls' for feature %ls", *OperationStr, *Name)
370   Возвращает false
373 Объявляет — TArray<TSharedPtr<FJsonValue>> JsonInputs;
374 Если (!GetJsonArray(JsonObject, JsonInputs, TEXT("input_features")))
376   Возвращает false
379 Объявляет — TArray<TSharedPtr<FJsonValue>> JsonConstants;
380 Если (!GetJsonArray(JsonObject, JsonConstants, TEXT("constants"), TEXT("params")))
382   Возвращает false
384 Если (JsonConstants.Num() != JsonInputs.Num())
386   Вызывает UE_LOGF(LogRigMapper, Warning, "Number of inputs does not match number of constant values for math feature %ls", *Name)
387   Возвращает false
389 Цикл — for (int32 InputIndex = 0; InputIndex < JsonInputs.Num(); InputIndex++)
391   Объявляет — FRigMapperMathInput& Input = Inputs.AddDefaulted_GetRef();
392   Записывает в Input.NodeName значение JsonInputs[InputIndex]->AsString()
393   Записывает в Input.ConstantValue значение JsonConstants[InputIndex]->AsNumber()
395 Возвращает true
```

<a id="sym-214452"></a>

## FRigMapperMathFeature::IsValid

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 399 · function

```
bool FRigMapperMathFeature::IsValid(const TArray<FString> & InputNames,bool bWarn,FRigMapperValidationContext * OutContext) const
```

AST с фрагментами · строки 399–432

```
401 Объявляет — bool bValid = FRigMapperFeature::IsValid(InputNames, bWarn, OutContext);
403 Объявляет — const int32 MinInputs = GetMinInputCount(Operation);
404 Объявляет — const int32 MaxInputs = GetMaxInputCount(Operation);
406 Если (Inputs.Num() < MinInputs)
408   Объявляет — const FString Message = FString::Printf(TEXT("MathOp %s requires at least %d input(s) but has %d"), *Name, MinInputs, Inputs.Num());
409   Если (OutContext)
411     Вызывает OutContext->AddError(Message)
413   Иначе
415     Вызывает UE_LOG(LogRigMapper, Warning, TEXT("%s"), *Message)
417   Записывает в bValid значение false
419 Иначе
419   Если (Inputs.Num() > MaxInputs)
421     Объявляет — const FString Message = FString::Printf(TEXT("MathOp %s accepts at most %d input(s) but has %d. Extra inputs will be ignored"), *Name, MaxInputs, Inputs.Num());
422     Если (OutContext)
424       Вызывает OutContext->AddWarning(Message)
426     Иначе
426       Если (bWarn)
428         Вызывает UE_LOG(LogRigMapper, Warning, TEXT("%s"), *Message)
431 Возвращает bValid
```

<a id="sym-214453"></a>

## FRigMapperMathFeature::GetInputs

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 434 · function

```
void FRigMapperMathFeature::GetInputs(TArray<FString> & OutInputs) const
```

AST · строки 434–442

```
437 Вызывает OutInputs.Reset()
438 Перебор — for (const FRigMapperMathInput& Input : Inputs)
440   Вызывает OutInputs.Add(Input.NodeName)
```

<a id="sym-214454"></a>

## FRigMapperMathFeature::BakeInput

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 444 · function

```
bool FRigMapperMathFeature::BakeInput(URigMapperLinkedDefinitions * LinkedDefinitions,int32 DefinitionIndex,FBakedInput & OutBakedInput,FRigMapperValidationContext * OutContext) const
```

AST · строки 444–483

```
446 Объявляет — const FString BakedInputName = FString::Printf(TEXT("%s:%d"), *Name, DefinitionIndex);
448 Объявляет — const TSharedPtr<FRigMapperMathFeature> BakedMathFeature = MakeShared<FRigMapperMathFeature>(BakedInputName);
449 Записывает в OutBakedInput.Key значение BakedMathFeature
450 Вызывает OutBakedInput.Value.Empty()
451 Объявляет — bool bMissingIsNotNullOutput = false;
453 Перебор — for (const FRigMapperMathInput& FeatureInput : Inputs)
455   Если (FeatureInput.NodeName.IsEmpty())
458     Вызывает BakedMathFeature->Inputs.Add(FRigMapperMathInput(TEXT(""), FeatureInput.ConstantValue))
459     Переходит к следующей итерации — continue;
462   Объявляет — FBakedInput SubFeatureBakedInput;
463   Если (!LinkedDefinitions->GetBakedInputRec(FeatureInput.NodeName, DefinitionIndex, SubFeatureBakedInput, bMissingIsNotNullOutput, OutContext))
465     Переходит к следующей итерации — continue;
468   Если (SubFeatureBakedInput.Key->GetFeatureType() == ERigMapperFeatureType::MathOp)
470     Объявляет — const FRigMapperMathFeature* SubFeatureMathBakedInput = static_cast<FRigMapperMathFeature*>(SubFeatureBakedInput.Key.Get());
471     Вызывает BakedMathFeature->Inputs.Append(SubFeatureMathBakedInput->Inputs)
473   Иначе
475     Объявляет — FRigMapperMathInput& NewInput = BakedMathFeature->Inputs.AddDefaulted_GetRef();
476     Записывает в NewInput.NodeName значение SubFeatureBakedInput.Key->Name
477     Вызывает OutBakedInput.Value.Add(SubFeatureBakedInput.Key)
479   Вызывает OutBakedInput.Value.Append(SubFeatureBakedInput.Value)
482 Возвращает OutBakedInput.Key.IsValid() && !bMissingIsNotNullOutput
```

<a id="sym-214455"></a>

## FRigMapperMathFeature::ContainsInput

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 485 · function

```
bool FRigMapperMathFeature::ContainsInput(const FString & InInput) const
```

AST · строки 485–488

```
487 Возвращает Inputs.ContainsByPredicate([InInput](const FRigMapperMathInput& Other) { return Other.NodeName == InInput; })
```

<a id="sym-214456"></a>

## FRigMapperMathFeature::ContainsInput::__anon214e56b90202

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 487 · function

```
FRigMapperMathFeature::ContainsInput::__anon214e56b90202(const FRigMapperMathInput& Other)
```

Лямбда AST · строки 487–487

```
487 Захват лямбды — [InInput]
487 Возвращает Other.NodeName == InInput
```

<a id="sym-214457"></a>

## FRigMapperFeatureDefinitions::AddFromJsonObject

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 490 · function

```
bool FRigMapperFeatureDefinitions::AddFromJsonObject(const FString & FeatureName,const TSharedPtr<FJsonObject> & JsonObject)
```

AST с фрагментами · строки 490–527

```
492 Если (!JsonObject->HasTypedField<EJson::String>(TEXT("type")))
494   Вызывает UE_LOGF(LogRigMapper, Warning, "Missing 'type' field for feature %ls", *FeatureName)
495   Возвращает false
497 Объявляет — const FString FeatureType = JsonObject->GetStringField(TEXT("type"));
499 Объявляет — bool bValidFeature = false;
501 Если (FeatureType == "weighted_sum")
503   Вызывает WeightedSums.Add(FRigMapperWsFeature(FeatureName))
504   Записывает в bValidFeature значение WeightedSums.Last().LoadFromJsonObject(JsonObject)
506 Иначе
506   Если (FeatureType == "sdk")
508     Вызывает SDKs.Add(FRigMapperSdkFeature(FeatureName))
509     Записывает в bValidFeature значение SDKs.Last().LoadFromJsonObject(JsonObject)
511   Иначе
511     Если (FeatureType == "multiply")
513       Вызывает Multiply.Add(FRigMapperMultiplyFeature(FeatureName))
514       Записывает в bValidFeature значение Multiply.Last().LoadFromJsonObject(JsonObject)
516     Иначе
516       Если (FeatureType == "math_op")
518         Вызывает MathOps.Add(FRigMapperMathFeature(FeatureName))
519         Записывает в bValidFeature значение MathOps.Last().LoadFromJsonObject(JsonObject)
521       Иначе
523         Вызывает UE_LOGF(LogRigMapper, Warning, "Invalid type for feature %ls (%ls)", *FeatureName, *FeatureType)
524         Возвращает bValidFeature
526 Возвращает bValidFeature
```

<a id="sym-214458"></a>

## FRigMapperFeatureDefinitions::GetFeatureNames

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 529 · function

```
bool FRigMapperFeatureDefinitions::GetFeatureNames(TArray<FString> & OutFeatureNames) const
```

AST · строки 529–555

```
531 Объявляет — bool bFoundDuplicate = false;
534 Перебор — for (const FRigMapperMultiplyFeature& Feature : Multiply)
536   Обновляет bFoundDuplicate операцией |= с OutFeatureNames.Contains(Feature.Name)
537   Вызывает OutFeatureNames.Add(Feature.Name)
539 Перебор — for (const FRigMapperSdkFeature& Feature : SDKs)
541   Обновляет bFoundDuplicate операцией |= с OutFeatureNames.Contains(Feature.Name)
542   Вызывает OutFeatureNames.Add(Feature.Name)
544 Перебор — for (const FRigMapperWsFeature& Feature : WeightedSums)
546   Обновляет bFoundDuplicate операцией |= с OutFeatureNames.Contains(Feature.Name)
547   Вызывает OutFeatureNames.Add(Feature.Name)
549 Перебор — for (const FRigMapperMathFeature& Feature : MathOps)
551   Обновляет bFoundDuplicate операцией |= с OutFeatureNames.Contains(Feature.Name)
552   Вызывает OutFeatureNames.Add(Feature.Name)
554 Возвращает !bFoundDuplicate
```

<a id="sym-214459"></a>

## FRigMapperFeatureDefinitions::IsValid

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 557 · function

```
bool FRigMapperFeatureDefinitions::IsValid(const TArray<FString> & InputNames,bool bWarn,FRigMapperValidationContext * OutContext) const
```

AST с фрагментами · строки 557–622

```
559 Объявляет — TArray<FString> FeatureNames;
560 Объявляет — bool bValid = true;
562 Объявляет — const bool bDuplicateFeatureName = GetFeatureNames(FeatureNames);
563 Объявляет — TArray<FString> CheckFeatureNames;
564 Перебор — for (const FString& FeatureName : FeatureNames)
566   Если (InputNames.Contains(FeatureName))
568     Объявляет — const FString Message = FString::Printf(TEXT("Conflicting input and feature name: %ls"), *FeatureName);
569     Если (OutContext)
571       Вызывает OutContext->AddError(Message)
573     Иначе
575       Вызывает UE_LOG(LogRigMapper, Warning, TEXT("%s"), *Message)
577     Записывает в bValid значение false
579   Если (bDuplicateFeatureName)
581     Если (CheckFeatureNames.Contains(FeatureName))
583       Объявляет — const FString Message = FString::Printf(TEXT("Duplicate feature name: %ls"), *FeatureName);
584       Если (OutContext)
586         Вызывает OutContext->AddError(Message)
588       Иначе
590         Вызывает UE_LOG(LogRigMapper, Warning, TEXT("%s"), *Message)
592       Записывает в bValid значение false
594     Иначе
596       Вызывает CheckFeatureNames.Add(FeatureName)
601 Объявляет — TArray<FString> FeatureAndInputNames = MoveTemp(FeatureNames);
602 Вызывает FeatureAndInputNames.Append(InputNames)
604 Перебор — for (const FRigMapperMultiplyFeature& Feature : Multiply)
606   Обновляет bValid операцией &= с Feature.IsValid(FeatureAndInputNames, bWarn, OutContext)
608 Перебор — for (const FRigMapperSdkFeature& Feature : SDKs)
610   Обновляет bValid операцией &= с Feature.IsValid(FeatureAndInputNames, bWarn, OutContext)
612 Перебор — for (const FRigMapperWsFeature& Feature : WeightedSums)
614   Обновляет bValid операцией &= с Feature.IsValid(FeatureAndInputNames, bWarn, OutContext)
616 Перебор — for (const FRigMapperMathFeature& Feature : MathOps)
618   Обновляет bValid операцией &= с Feature.IsValid(FeatureAndInputNames, bWarn, OutContext)
621 Возвращает bValid
```

<a id="sym-214460"></a>

## FRigMapperFeatureDefinitions::Empty

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 624 · function

```
void FRigMapperFeatureDefinitions::Empty()
```

AST · строки 624–630

```
626 Вызывает Multiply.Empty()
627 Вызывает WeightedSums.Empty()
628 Вызывает SDKs.Empty()
629 Вызывает MathOps.Empty()
```

<a id="sym-214461"></a>

## FRigMapperFeatureDefinitions::Find

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 632 · function

```
FRigMapperFeature * FRigMapperFeatureDefinitions::Find(const FString & FeatureName,ERigMapperFeatureType & OutFeatureType)
```

AST · строки 632–659

```
634 Если (FRigMapperMultiplyFeature* Feature = Multiply.FindByPredicate([FeatureName](const FRigMapperMultiplyFeature& Other) { return Other.Name == FeatureName; }))
636   Записывает в OutFeatureType значение ERigMapperFeatureType::Multiply
637   Возвращает Feature
640 Если (FRigMapperWsFeature* Feature = WeightedSums.FindByPredicate([FeatureName](const FRigMapperWsFeature& Other) { return Other.Name == FeatureName; }))
642   Записывает в OutFeatureType значение ERigMapperFeatureType::WeightedSum
643   Возвращает Feature
646 Если (FRigMapperSdkFeature* Feature = SDKs.FindByPredicate([FeatureName](const FRigMapperSdkFeature& Other) { return Other.Name == FeatureName; }))
648   Записывает в OutFeatureType значение ERigMapperFeatureType::SDK
649   Возвращает Feature
652 Если (FRigMapperMathFeature* Feature = MathOps.FindByPredicate([FeatureName](const FRigMapperMathFeature& Other) { return Other.Name == FeatureName; }))
654   Записывает в OutFeatureType значение ERigMapperFeatureType::MathOp
655   Возвращает Feature
658 Возвращает nullptr
```

<a id="sym-214462"></a>

## FRigMapperFeatureDefinitions::Find::__anon214e56b90302

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 634 · function

```
FRigMapperFeatureDefinitions::Find::__anon214e56b90302(const FRigMapperMultiplyFeature& Other)
```

Лямбда AST · строки 634–634

```
634 Захват лямбды — [FeatureName]
634 Возвращает Other.Name == FeatureName
```

<a id="sym-214463"></a>

## FRigMapperFeatureDefinitions::Find::__anon214e56b90402

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 640 · function

```
FRigMapperFeatureDefinitions::Find::__anon214e56b90402(const FRigMapperWsFeature& Other)
```

Лямбда AST · строки 640–640

```
640 Захват лямбды — [FeatureName]
640 Возвращает Other.Name == FeatureName
```

<a id="sym-214464"></a>

## FRigMapperFeatureDefinitions::Find::__anon214e56b90502

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 646 · function

```
FRigMapperFeatureDefinitions::Find::__anon214e56b90502(const FRigMapperSdkFeature& Other)
```

Лямбда AST · строки 646–646

```
646 Захват лямбды — [FeatureName]
646 Возвращает Other.Name == FeatureName
```

<a id="sym-214465"></a>

## FRigMapperFeatureDefinitions::Find::__anon214e56b90602

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 652 · function

```
FRigMapperFeatureDefinitions::Find::__anon214e56b90602(const FRigMapperMathFeature& Other)
```

Лямбда AST · строки 652–652

```
652 Захват лямбды — [FeatureName]
652 Возвращает Other.Name == FeatureName
```

<a id="sym-214466"></a>

## URigMapperDefinition::LoadFromJsonFile

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 661 · function

```
bool URigMapperDefinition::LoadFromJsonFile(const FFilePath & JsonFilePath)
```

AST с фрагментами · строки 661–672

```
663 Объявляет — FString JsonAsString;
665 Если (!FFileHelper::LoadFileToString(JsonAsString, *JsonFilePath.FilePath))
667   Вызывает UE_LOGF(LogRigMapper, Warning, "Could not open json file")
668   Возвращает false
671 Возвращает LoadFromJsonString(JsonAsString)
```

<a id="sym-214467"></a>

## URigMapperDefinition::Empty

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 674 · function

```
void URigMapperDefinition::Empty()
```

AST · строки 674–681

```
676 Вызывает SetDefinitionValid(false)
677 Вызывает Inputs.Empty()
678 Вызывает Outputs.Empty()
679 Вызывает Features.Empty()
680 Вызывает NullOutputs.Empty()
```

<a id="sym-214468"></a>

## URigMapperDefinition::LoadFromJsonString

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 683 · function

```
bool URigMapperDefinition::LoadFromJsonString(const FString & JsonString)
```

AST с фрагментами · строки 683–723

```
685 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShareable(new FJsonObject());
686 Объявляет — const TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(JsonString);
688 Если (!FJsonSerializer::Deserialize(JsonReader, JsonObject) && JsonObject.IsValid())
690   Вызывает UE_LOGF(LogRigMapper, Warning, "Could not deserialize json data to load definition")
691   Возвращает false
694 Вызывает Empty()
695 Вызывает SetDefinitionValid(true)
697 Объявляет — TArray<FString> FeatureNames;
699 Объявляет — const bool bValidInputs = LoadInputsFromJsonObject(JsonObject);
700 Если (!bValidInputs)
702   Вызывает SetDefinitionValid(false)
704 Объявляет — const bool bValidFeatures = LoadFeaturesFromJsonObject(JsonObject, FeatureNames);
705 Если (!bValidFeatures)
707   Вызывает SetDefinitionValid(false)
709 Объявляет — const bool bValidOutputs = LoadOutputsFromJsonObject(JsonObject, FeatureNames);
710 Если (!bValidOutputs)
712   Вызывает SetDefinitionValid(false)
714 Объявляет — const bool bValidNullOutputs = LoadNullOutputsFromJsonObject(JsonObject);
715 Если (!bValidNullOutputs)
717   Вызывает SetDefinitionValid(false)
720 Вызывает OnRigMapperDefinitionCreated.Broadcast()
722 Возвращает bValidated
```

<a id="sym-214469"></a>

## URigMapperDefinition::LoadInputsFromJsonObject

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 725 · function

```
bool URigMapperDefinition::LoadInputsFromJsonObject(const TSharedPtr<FJsonObject> & JsonObject)
```

AST с фрагментами · строки 725–751

```
727 Если (!JsonObject->HasTypedField(TEXT("inputs"), EJson::Array))
729   Вызывает UE_LOGF(LogRigMapper, Warning, "Missing inputs field")
730   Вызывает SetDefinitionValid(false)
731   Возвращает false
733 Перебор — for (const auto& InputAttr : JsonObject->GetArrayField(TEXT("inputs")))
735   Объявляет — const FString InputString = InputAttr->AsString();
736   Если (Inputs.Contains(InputString))
738     Вызывает UE_LOGF(LogRigMapper, Warning, "Duplicate input was found: %ls", *InputString)
740   Иначе
742     Вызывает Inputs.Add(InputString)
745 Если (Inputs.IsEmpty())
747   Вызывает UE_LOGF(LogRigMapper, Warning, "Not enough inputs")
748   Вызывает SetDefinitionValid(false)
750 Возвращает bValidated
```

<a id="sym-214470"></a>

## URigMapperDefinition::LoadNullOutputsFromJsonObject

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 753 · function

```
bool URigMapperDefinition::LoadNullOutputsFromJsonObject(const TSharedPtr<FJsonObject> & JsonObject)
```

AST с фрагментами · строки 753–779

```
755 Если (JsonObject->HasTypedField(TEXT("null_outputs"), EJson::Array))
757   Перебор — for (const auto& NullOutputAttr : JsonObject->GetArrayField(TEXT("null_outputs")))
759     Объявляет — const FString NullOutputString = NullOutputAttr->AsString();
760     Если (NullOutputs.Contains(NullOutputString))
762       Вызывает UE_LOGF(LogRigMapper, Warning, "Duplicate null output was found: %ls", *NullOutputString)
764     Иначе
766       Если (Outputs.Contains(NullOutputString))
768         Вызывает UE_LOGF(LogRigMapper, Warning, "Null output conflicts with existing output: %ls", *NullOutputString)
769         Вызывает SetDefinitionValid(false)
771       Иначе
773         Вызывает NullOutputs.Add(NullOutputString)
778 Возвращает WasDefinitionValidated()
```

<a id="sym-214471"></a>

## URigMapperDefinition::SetDefinitionValid

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 781 · function

```
void URigMapperDefinition::SetDefinitionValid(bool bValid)
```

AST с фрагментами · строки 781–789

```
783 Если (bValidated != bValid)
785   Вызывает Modify()
786   Записывает в bValidated значение bValid
787   Вызывает UE_LOGF(LogRigMapper, Log, "Definition %ls is now %ls", *GetName(), WasDefinitionValidated() ? TEXT("valid") : TEXT("invalid"))
```

<a id="sym-214472"></a>

## URigMapperDefinition::LoadFeaturesFromJsonObject

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 791 · function

```
bool URigMapperDefinition::LoadFeaturesFromJsonObject(const TSharedPtr<FJsonObject> & JsonObject,TArray<FString> & FeatureNames)
```

AST с фрагментами · строки 791–817

```
793 Если (!JsonObject->HasTypedField(TEXT("features"), EJson::Object))
795   Вызывает UE_LOGF(LogRigMapper, Warning, "Missing features field")
796   Вызывает SetDefinitionValid(false)
797   Возвращает false
799 Перебор — for (const auto& FeatureInfo : JsonObject->GetObjectField(TEXT("features"))->Values)
801   Если (Inputs.Contains(FStringView(FeatureInfo.Key)))
803     Вызывает UE_LOGF(LogRigMapper, Warning, "Feature conflicting with input of similar name: %ls", *FeatureInfo.Key)
804     Вызывает SetDefinitionValid(false)
805     Переходит к следующей итерации — continue;
808   Если (!Features.AddFromJsonObject(FString(FeatureInfo.Key), FeatureInfo.Value->AsObject()))
810     Вызывает SetDefinitionValid(false)
811     Переходит к следующей итерации — continue;
814   Вызывает FeatureNames.Add(FString(FeatureInfo.Key))
816 Возвращает WasDefinitionValidated()
```

<a id="sym-214473"></a>

## URigMapperDefinition::LoadOutputsFromJsonObject

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 819 · function

```
bool URigMapperDefinition::LoadOutputsFromJsonObject(const TSharedPtr<FJsonObject> & JsonObject,const TArray<FString> & FeatureNames)
```

AST с фрагментами · строки 819–857

```
821 Если (!JsonObject->HasTypedField(TEXT("outputs"), EJson::Object))
823   Вызывает UE_LOGF(LogRigMapper, Warning, "Missing outputs field")
824   Вызывает SetDefinitionValid(false)
825   Возвращает false
827 Перебор — for (const auto& OutputAttr : JsonObject->GetObjectField(TEXT("outputs"))->Values)
829   Если (OutputAttr.Key.IsEmpty())
831     Вызывает UE_LOGF(LogRigMapper, Warning, "Invalid output with empty name")
834   Объявляет — FString OutputValue;
835   Если (!OutputAttr.Value.IsValid() || OutputAttr.Value->IsNull() || OutputAttr.Value->AsString().IsEmpty())
837     Вызывает UE_LOGF(LogRigMapper, Warning, "Invalid value for output %ls", *OutputAttr.Key)
838     Вызывает SetDefinitionValid(false)
840   Иначе
842     Записывает в OutputValue значение OutputAttr.Value->AsString()
843     Если (!Inputs.Contains(OutputValue) && !FeatureNames.Contains(OutputValue))
845       Вызывает UE_LOGF(LogRigMapper, Warning, "Could not find corresponding input/feature for output %ls (%ls)", *OutputAttr.Key, *OutputValue)
846       Вызывает SetDefinitionValid(false)
849   Вызывает Outputs.Add(FString(OutputAttr.Key), OutputValue)
851 Если (Outputs.IsEmpty())
853   Вызывает UE_LOGF(LogRigMapper, Warning, "Not enough outputs")
854   Вызывает SetDefinitionValid(false)
856 Возвращает WasDefinitionValidated()
```

<a id="sym-214474"></a>

## URigMapperDefinition::IsDataValid

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 860 · function

```
EDataValidationResult URigMapperDefinition::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 860–863

```
862 Возвращает IsDefinitionValid() ? EDataValidationResult::Valid : EDataValidationResult::Invalid
```

<a id="sym-214475"></a>

## URigMapperDefinition::ExportAsJsonString

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 866 · function

```
bool URigMapperDefinition::ExportAsJsonString(FString & OutJsonString) const
```

AST · строки 866–975

```
868 Если (!IsDefinitionValid())
870   Возвращает false
873 Объявляет — const TSharedRef<TJsonWriter<>> JsonWriter = TJsonWriterFactory<TCHAR, TPrettyJsonPrintPolicy<TCHAR>>::Create(&OutJsonString);
875 Вызывает JsonWriter->WriteObjectStart()
876 Вызывает JsonWriter->WriteValue(TEXT("inputs"), Inputs)
877 Вызывает JsonWriter->WriteObjectStart(TEXT("features"))
878 Перебор — for (const FRigMapperMultiplyFeature& Feature: Features.Multiply)
880   Вызывает JsonWriter->WriteObjectStart(Feature.Name)
881   Вызывает JsonWriter->WriteValue(TEXT("type"), TEXT("multiply"))
882   Вызывает JsonWriter->WriteValue(TEXT("input_features"), Feature.Inputs)
883   Вызывает JsonWriter->WriteArrayStart(TEXT("input_params"))
884   Вызывает JsonWriter->WriteArrayEnd()
885   Вызывает JsonWriter->WriteObjectStart(TEXT("params"))
886   Вызывает JsonWriter->WriteObjectEnd()
887   Вызывает JsonWriter->WriteObjectEnd()
889 Перебор — for (const FRigMapperWsFeature& Feature: Features.WeightedSums)
891   Вызывает JsonWriter->WriteObjectStart(Feature.Name)
892   Вызывает JsonWriter->WriteValue(TEXT("type"), TEXT("weighted_sum"))
893   Объявляет — TArray<FString> InputNames;
894   Объявляет — TArray<double> InputWeights;
895   Вызывает Feature.Inputs.GetKeys(InputNames)
896   Вызывает InputWeights.Reserve(InputNames.Num())
897   Перебор — for (const FString& Input : InputNames)
899     Вызывает InputWeights.Add(Feature.Inputs[Input])
901   Вызывает JsonWriter->WriteValue(TEXT("input_features"), InputNames)
902   Вызывает JsonWriter->WriteArrayStart(TEXT("input_params"))
903   Вызывает JsonWriter->WriteArrayEnd()
904   Вызывает JsonWriter->WriteObjectStart(TEXT("params"))
905   Вызывает JsonWriter->WriteValue(TEXT("weights"), InputWeights)
906   Если (Feature.Range.bHasLowerBound)
908     Вызывает JsonWriter->WriteValue(TEXT("min"), Feature.Range.LowerBound)
910   Если (Feature.Range.bHasUpperBound)
912     Вызывает JsonWriter->WriteValue(TEXT("max"), Feature.Range.UpperBound)
914   Вызывает JsonWriter->WriteObjectEnd()
915   Вызывает JsonWriter->WriteObjectEnd()
917 Перебор — for (const FRigMapperSdkFeature& Feature: Features.SDKs)
919   Вызывает JsonWriter->WriteObjectStart(Feature.Name)
920   Вызывает JsonWriter->WriteValue(TEXT("type"), TEXT("sdk"))
921   Вызывает JsonWriter->WriteValue(TEXT("input_features"), TArray<FString>({Feature.Input}))
922   Вызывает JsonWriter->WriteArrayStart(TEXT("input_params"))
923   Вызывает JsonWriter->WriteArrayEnd()
924   Вызывает JsonWriter->WriteObjectStart(TEXT("params"))
925   Объявляет — TArray<double> Keys;
926   Объявляет — TArray<double> Values;
927   Вызывает Keys.Reserve(Feature.Keys.Num())
928   Вызывает Values.Reserve(Feature.Keys.Num())
929   Перебор — for (const FRigMapperSdkKey& Key : Feature.Keys)
931     Вызывает Keys.Add(Key.In)
932     Вызывает Values.Add(Key.Out)
934   Вызывает JsonWriter->WriteValue(TEXT("in_val"), Keys)
935   Вызывает JsonWriter->WriteValue(TEXT("out_val"), Values)
936   Вызывает JsonWriter->WriteObjectEnd()
937   Вызывает JsonWriter->WriteObjectEnd()
939 Перебор — for (const FRigMapperMathFeature& Feature : Features.MathOps)
941   Вызывает JsonWriter->WriteObjectStart(Feature.Name)
942   Вызывает JsonWriter->WriteValue(TEXT("type"), TEXT("math_op"))
943   Вызывает JsonWriter->WriteValue(TEXT("operation"), MathOpEnumToString[Feature.Operation])
944   Объявляет — int32 InputCount = Feature.Inputs.Num();
945   Объявляет — TArray<FString> InputNames;
946   Вызывает InputNames.Reserve(InputCount)
947   Объявляет — TArray<double> InputConstants;
948   Вызывает InputConstants.Reserve(InputCount)
949   Перебор — for (const FRigMapperMathInput& Input : Feature.Inputs)
951     Вызывает InputNames.Add(Input.NodeName)
952     Вызывает InputConstants.Add(Input.ConstantValue)
954   Вызывает JsonWriter->WriteValue(TEXT("input_features"), InputNames)
955   Вызывает JsonWriter->WriteArrayStart(TEXT("input_params"))
956   Вызывает JsonWriter->WriteArrayEnd()
957   Вызывает JsonWriter->WriteObjectStart(TEXT("params"))
958   Вызывает JsonWriter->WriteValue(TEXT("constants"), InputConstants)
959   Вызывает JsonWriter->WriteObjectEnd()
960   Вызывает JsonWriter->WriteObjectEnd()
962 Вызывает JsonWriter->WriteObjectEnd()
963 Вызывает JsonWriter->WriteObjectStart(TEXT("parameters"))
964 Вызывает JsonWriter->WriteObjectEnd()
965 Вызывает JsonWriter->WriteObjectStart(TEXT("outputs"))
966 Перебор — for (const TPair<FString, FString>& Output : Outputs)
968   Вызывает JsonWriter->WriteValue(Output.Key, Output.Value)
970 Вызывает JsonWriter->WriteObjectEnd()
971 Вызывает JsonWriter->WriteValue(TEXT("null_outputs"), NullOutputs)
972 Вызывает JsonWriter->WriteObjectEnd()
973 Вызывает JsonWriter->Close()
974 Возвращает true
```

<a id="sym-214476"></a>

## URigMapperDefinition::ExportAsJsonFile

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 977 · function

```
bool URigMapperDefinition::ExportAsJsonFile(const FFilePath & JsonFilePath) const
```

AST · строки 977–986

```
979 Объявляет — FString JsonString;
981 Если (ExportAsJsonString(JsonString))
983   Возвращает FFileHelper::SaveStringToFile(JsonString, *JsonFilePath.FilePath)
985 Возвращает false
```

<a id="sym-214477"></a>

## URigMapperDefinition::LoadInputsFromSkeletalMesh

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 988 · function

```
bool URigMapperDefinition::LoadInputsFromSkeletalMesh(const TArray<FName> & InNewInputCurves)
```

AST · строки 988–1016

```
990 Объявляет — bool bInputAdded = false;
991 Если (!InNewInputCurves.IsEmpty())
993   Объявляет — TSet<FName> ExistingCurves;
994   Перебор — for (const FString& Input : Inputs)
996     Вызывает ExistingCurves.Add(FName(Input))
999   Перебор — for (const FName& NewInput : InNewInputCurves)
1001     Если (!ExistingCurves.Contains(NewInput))
1003       Вызывает Inputs.Add(NewInput.ToString())
1004       Вызывает ExistingCurves.Add(NewInput)
1005       Записывает в bInputAdded значение true
1009 Если (bInputAdded)
1011   Вызывает FRigMapperDefinitionsSingleton::Get().ClearFromCache(this)
1012   Вызывает OnRigMapperDefinitionCreated.Broadcast()
1013   Вызывает SetDefinitionValid(false)
1015 Возвращает bInputAdded
```

<a id="sym-214478"></a>

## URigMapperDefinition::LoadOutputsFromSkeletalMesh

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 1018 · function

```
bool URigMapperDefinition::LoadOutputsFromSkeletalMesh(const TArray<FName> & InNewOutputCurves)
```

AST · строки 1018–1040

```
1020 Объявляет — bool bOutputAdded = false;
1021 Если (!InNewOutputCurves.IsEmpty())
1023   Перебор — for (const FName& NewOutput : InNewOutputCurves)
1025     Если (!Outputs.Contains(NewOutput.ToString()) && !NullOutputs.Contains(NewOutput.ToString()))
1028       Вызывает Outputs.Add(NewOutput.ToString(), TEXT(""))
1029       Записывает в bOutputAdded значение true
1033 Если (bOutputAdded)
1035   Вызывает FRigMapperDefinitionsSingleton::Get().ClearFromCache(this)
1036   Вызывает OnRigMapperDefinitionCreated.Broadcast()
1037   Вызывает SetDefinitionValid(false)
1039 Возвращает bOutputAdded
```

<a id="sym-214479"></a>

## URigMapperDefinition::WasDefinitionValidated

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 1042 · function

```
bool URigMapperDefinition::WasDefinitionValidated() const
```

AST · строки 1042–1045

```
1044 Возвращает bValidated
```

<a id="sym-214480"></a>

## URigMapperDefinition::IsDefinitionValid

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 1047 · function

```
bool URigMapperDefinition::IsDefinitionValid(bool bWarn,bool bForce) const
```

Возвращает результат IsDefinitionValid с аргументами nullptr, bWarn, bForce. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1047–1050

```
1049 Возвращает IsDefinitionValid(nullptr, bWarn, bForce)
```

<a id="sym-214481"></a>

## URigMapperDefinition::IsDefinitionValid

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 1052 · function

```
bool URigMapperDefinition::IsDefinitionValid(FRigMapperValidationContext * OutContext,bool bWarn,bool bForce) const
```

AST с фрагментами · строки 1052–1172

```
1054 Если (!bForce && WasDefinitionValidated())
1056   Возвращает true
1059 Объявляет — bool bValid = true;
1061 Если (Inputs.IsEmpty())
1063   Объявляет — const FString Message = TEXT("Not enough inputs");
1064   Если (OutContext)
1066     Вызывает OutContext->AddError(Message)
1068   Иначе
1070     Вызывает UE_LOG(LogRigMapper, Warning, TEXT("%s"), *Message)
1072   Записывает в bValid значение false
1074 Если (Outputs.IsEmpty())
1076   Объявляет — const FString Message = TEXT("Not enough outputs");
1077   Если (OutContext)
1079     Вызывает OutContext->AddError(Message)
1081   Иначе
1083     Вызывает UE_LOG(LogRigMapper, Warning, TEXT("%s"), *Message)
1085   Записывает в bValid значение false
1088 Объявляет — TArray<FString> CheckInputs;
1089 Вызывает CheckInputs.Reserve(Inputs.Num())
1090 Перебор — for (const FString& Input : Inputs)
1093   Если (CheckInputs.Contains(Input))
1095     Объявляет — const FString Message = FString::Printf(TEXT("Duplicate input %ls"), *Input);
1096     Если (OutContext)
1098       Вызывает OutContext->AddError(Message)
1100     Иначе
1102       Вызывает UE_LOG(LogRigMapper, Warning, TEXT("%s"), *Message)
1104     Записывает в bValid значение false
1106   Иначе
1108     Вызывает CheckInputs.Add(Input)
1111 Объявляет — TArray<FString> FeatureNames;
1112 Вызывает Features.GetFeatureNames(FeatureNames)
1113 Перебор — for (const TPair<FString, FString>& Output : Outputs)
1116   Если (!Inputs.Contains(Output.Value) && !FeatureNames.Contains(Output.Value))
1118     Объявляет — const FString Message = FString::Printf(TEXT("Output %ls does not link to any existing input or feature"), *Output.Key);
1119     Если (OutContext)
1121       Вызывает OutContext->AddError(Message)
1123     Иначе
1125       Вызывает UE_LOG(LogRigMapper, Warning, TEXT("%s"), *Message)
1127     Записывает в bValid значение false
1131 Обновляет bValid операцией &= с Features.IsValid(Inputs, bWarn, OutContext)
1134 Объявляет — TArray<FString> CheckNullOutputs;
1135 Вызывает CheckNullOutputs.Reserve(NullOutputs.Num())
1137 Перебор — for (const FString& NullOutput : NullOutputs)
1139   Если (Outputs.Contains(NullOutput))
1141     Объявляет — const FString Message = FString::Printf(TEXT("Output is also defined as a NullOutput %ls"), *NullOutput);
1142     Если (OutContext)
1144       Вызывает OutContext->AddError(Message)
1146     Иначе
1148       Вызывает UE_LOG(LogRigMapper, Warning, TEXT("%s"), *Message)
1150     Записывает в bValid значение false
1152   Если (CheckNullOutputs.Contains(NullOutput))
1154     Объявляет — const FString Message = FString::Printf(TEXT("Duplicate NullOutput %ls"), *NullOutput);
1155     Если (OutContext)
1157       Вызывает OutContext->AddError(Message)
1159     Иначе
1161       Вызывает UE_LOG(LogRigMapper, Warning, TEXT("%s"), *Message)
1163     Записывает в bValid значение false
1165   Иначе
1167     Вызывает CheckNullOutputs.Add(NullOutput)
1171 Возвращает bValid
```

<a id="sym-214482"></a>

## URigMapperDefinition::Validate

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 1174 · function

```
bool URigMapperDefinition::Validate()
```

Возвращает результат Validate с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1174–1177

```
1176 Возвращает Validate(nullptr)
```

<a id="sym-214483"></a>

## URigMapperDefinition::Validate

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 1179 · function

```
bool URigMapperDefinition::Validate(FRigMapperValidationContext * OutContext)
```

AST с фрагментами · строки 1179–1193

```
1181 Вызывает UE_LOGF(LogRigMapper, Log, "Validating definition %ls", *GetName())
1183 Объявляет — const bool bPrev = WasDefinitionValidated();
1185 Вызывает SetDefinitionValid(IsDefinitionValid(OutContext, true, true))
1187 Если (WasDefinitionValidated() == bPrev)
1189   Вызывает UE_LOGF(LogRigMapper, Log, "Definition %ls is still %ls", *GetName(), WasDefinitionValidated() ? TEXT("valid") : TEXT("invalid"))
1192 Возвращает WasDefinitionValidated()
```

<a id="sym-214484"></a>

## URigMapperDefinition::LogAll

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 1195 · function

```
void URigMapperDefinition::LogAll(const FRigMapperValidationContext & InContext) const
```

Передаёт управление InContext.LogAll без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1195–1198

```
1197 Вызывает InContext.LogAll()
```

<a id="sym-214485"></a>

## URigMapperDefinition::InvalidateCache

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 1201 · function

```
void URigMapperDefinition::InvalidateCache()
```

AST · строки 1201–1204

```
1203 Вызывает FRigMapperDefinitionsSingleton::Get().ClearFromCache(this)
```

<a id="sym-214486"></a>

## URigMapperDefinition::PostEditChangeProperty

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 1206 · function

```
void URigMapperDefinition::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1206–1216

```
1208 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
1211 Вызывает FRigMapperDefinitionsSingleton::Get().ClearFromCache(this)
1213 Вызывает OnRigMapperDefinitionUpdated.Broadcast()
1215 Вызывает SetDefinitionValid(false)
```

<a id="sym-214487"></a>

## URigMapperDefinition::BroadcastDefinitionModified

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 1218 · function

```
void URigMapperDefinition::BroadcastDefinitionModified()
```

AST · строки 1218–1226

```
1221 Вызывает FRigMapperDefinitionsSingleton::Get().ClearFromCache(this)
1223 Вызывает OnRigMapperDefinitionUpdated.Broadcast()
1225 Вызывает SetDefinitionValid(false)
```

<a id="sym-214488"></a>

## URigMapperLinkedDefinitions::GetBakedInputRec

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 1229 · function

```
bool URigMapperLinkedDefinitions::GetBakedInputRec(const FString & InputName,const int32 DefinitionIndex,FRigMapperFeature::FBakedInput & OutBakedInput,bool & bOutMissingIsNotNullOutput,FRigMapperValidationContext * OutContext)
```

AST с фрагментами · строки 1229–1299

```
1231 Вызывает check(SourceDefinitions[DefinitionIndex])
1233 Если (SourceDefinitions[DefinitionIndex]->Inputs.Contains(InputName))
1235   Если (DefinitionIndex > 0)
1237     Если (!SourceDefinitions[DefinitionIndex - 1]->Outputs.Contains(InputName))
1239       Если (!SourceDefinitions[DefinitionIndex - 1]->NullOutputs.Contains(InputName))
1241         Объявляет — const FString Message = FString::Printf(TEXT("Input %ls on definition %ls (layer %d) does not match any output from definition %ls (layer %d)"), *InputName, *SourceDefinitions[DefinitionIndex]->GetName(), DefinitionIndex, *SourceDefinitions[DefinitionIndex - 1]->GetName(), DefinitionIndex - 1);
1243         Если (OutContext)
1245           Вызывает OutContext->AddWarning(Message, DefinitionIndex)
1247         Иначе
1249           Вызывает UE_LOG(LogRigMapper, Warning, TEXT("%s"), *Message)
1254         Цикл — for (int32 SearchIndex = DefinitionIndex - 1; SearchIndex >= 0; --SearchIndex)
1256           Если (SourceDefinitions[SearchIndex]->Outputs.Contains(InputName))
1258             Возвращает GetBakedInputRec(SourceDefinitions[SearchIndex]->Outputs[InputName], SearchIndex, OutBakedInput, bOutMissingIsNotNullOutput, OutContext)
1260           Если (SourceDefinitions[SearchIndex]->Inputs.Contains(InputName))
1262             Если (SearchIndex == 0)
1265               Записывает в OutBakedInput.Key значение MakeShared<FRigMapperFeature>(InputName)
1266               Вызывает OutBakedInput.Value.Empty()
1267               Возвращает OutBakedInput.Key.IsValid()
1274       Возвращает false
1276     Возвращает GetBakedInputRec(SourceDefinitions[DefinitionIndex - 1]->Outputs[InputName], DefinitionIndex - 1, OutBakedInput, bOutMissingIsNotNullOutput, OutContext)
1279   Записывает в OutBakedInput.Key значение MakeShared<FRigMapperFeature>(InputName)
1280   Вызывает OutBakedInput.Value.Empty()
1281   Возвращает OutBakedInput.Key.IsValid()
1284 Объявляет — ERigMapperFeatureType FeatureType;
1285 Если (FRigMapperFeature* Feature = SourceDefinitions[DefinitionIndex]->Features.Find(InputName, FeatureType))
1287   Возвращает Feature->BakeInput(this, DefinitionIndex, OutBakedInput, OutContext)
1289 Объявляет — const FString Message = FString::Printf(TEXT("Could not bake input %ls"), *InputName);
1290 Если (OutContext)
1292   Вызывает OutContext->AddError(Message)
1294 Иначе
1296   Вызывает UE_LOG(LogRigMapper, Warning, TEXT("%s"), *Message)
1298 Возвращает false
```

<a id="sym-214489"></a>

## URigMapperLinkedDefinitions::LogAll

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 1301 · function

```
void URigMapperLinkedDefinitions::LogAll(const FRigMapperValidationContext & InContext) const
```

Передаёт управление InContext.LogAll без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1301–1304

```
1303 Вызывает InContext.LogAll()
```

<a id="sym-214490"></a>

## FRigMapperMultiplyFeature::BakeInput

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 1306 · function

```
bool FRigMapperMultiplyFeature::BakeInput(URigMapperLinkedDefinitions * LinkedDefinitions,int32 DefinitionIndex,FBakedInput & OutBakedInput,FRigMapperValidationContext * OutContext) const
```

AST · строки 1306–1338

```
1309 Объявляет — const FString BakedInputName = FString::Printf(TEXT("%s:%d"), *Name, DefinitionIndex);
1311 Объявляет — const TSharedPtr<FRigMapperMultiplyFeature> BakedMultFeature = MakeShared<FRigMapperMultiplyFeature>(BakedInputName);
1312 Записывает в OutBakedInput.Key значение BakedMultFeature
1313 Вызывает OutBakedInput.Value.Empty()
1314 Объявляет — bool bMissingIsNotNullOutput = false;
1316 Перебор — for (const FString& FeatureInput : Inputs)
1318   Объявляет — FBakedInput SubFeatureBakedInput;
1319   Если (!LinkedDefinitions->GetBakedInputRec(FeatureInput, DefinitionIndex, SubFeatureBakedInput, bMissingIsNotNullOutput, OutContext))
1321     Переходит к следующей итерации — continue;
1324   Если (SubFeatureBakedInput.Key->GetFeatureType() == ERigMapperFeatureType::Multiply)
1326     Объявляет — const FRigMapperMultiplyFeature* SubFeatureMultBakedInput = static_cast<FRigMapperMultiplyFeature*>(SubFeatureBakedInput.Key.Get());
1327     Вызывает BakedMultFeature->Inputs.Append(SubFeatureMultBakedInput->Inputs)
1329   Иначе
1331     Вызывает BakedMultFeature->Inputs.Add(SubFeatureBakedInput.Key->Name)
1332     Вызывает OutBakedInput.Value.Add(SubFeatureBakedInput.Key)
1334   Вызывает OutBakedInput.Value.Append(SubFeatureBakedInput.Value)
1337 Возвращает OutBakedInput.Key.IsValid() && !bMissingIsNotNullOutput
```

<a id="sym-214491"></a>

## FRigMapperMultiplyFeature::ContainsInput

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 1340 · function

```
bool FRigMapperMultiplyFeature::ContainsInput(const FString & InInput) const
```

Возвращает результат Inputs.Contains с аргументами InInput. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1340–1343

```
1342 Возвращает Inputs.Contains(InInput)
```

<a id="sym-214492"></a>

## FRigMapperWsFeature::BakeInput

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 1345 · function

```
bool FRigMapperWsFeature::BakeInput(URigMapperLinkedDefinitions * LinkedDefinitions,int32 DefinitionIndex,FBakedInput & OutBakedInput,FRigMapperValidationContext * OutContext) const
```

AST · строки 1345–1387

```
1347 Объявляет — const FString BakedInputName = FString::Printf(TEXT("%s:%d"), *Name, DefinitionIndex);
1349 Объявляет — const TSharedPtr<FRigMapperWsFeature> BakedWsFeature = MakeShared<FRigMapperWsFeature>(BakedInputName);
1350 Записывает в OutBakedInput.Key значение BakedWsFeature
1351 Объявляет — bool bMissingIsNotNullOutput = false;
1353 Перебор — for (const TPair<FString, double>& FeatureInput : Inputs)
1355   Объявляет — FBakedInput SubFeatureBakedInput;
1356   Если (!LinkedDefinitions->GetBakedInputRec(FeatureInput.Key, DefinitionIndex, SubFeatureBakedInput, bMissingIsNotNullOutput, OutContext))
1358     Переходит к следующей итерации — continue;
1361   Если (SubFeatureBakedInput.Key->GetFeatureType() == ERigMapperFeatureType::WeightedSum)
1363     Объявляет — const FRigMapperWsFeature* SubFeatureWsBakedInput = static_cast<FRigMapperWsFeature*>(SubFeatureBakedInput.Key.Get());
1365     Перебор — for (const TPair<FString, double>& SubFeatureSubInput : SubFeatureWsBakedInput->Inputs)
1368       Если (BakedWsFeature->Inputs.Contains(SubFeatureSubInput.Key))
1370         Обновляет BakedWsFeature->Inputs[SubFeatureSubInput.Key] операцией += с SubFeatureSubInput.Value * FeatureInput.Value
1372       Иначе
1374         Вызывает BakedWsFeature->Inputs.Add(SubFeatureSubInput.Key, SubFeatureSubInput.Value * FeatureInput.Value)
1378   Иначе
1380     Вызывает BakedWsFeature->Inputs.Add(SubFeatureBakedInput.Key->Name, FeatureInput.Value)
1381     Вызывает OutBakedInput.Value.Add(SubFeatureBakedInput.Key)
1383   Вызывает OutBakedInput.Value.Append(SubFeatureBakedInput.Value)
1386 Возвращает OutBakedInput.Key.IsValid() && !bMissingIsNotNullOutput
```

<a id="sym-214493"></a>

## FRigMapperWsFeature::ContainsInput

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 1389 · function

```
bool FRigMapperWsFeature::ContainsInput(const FString & InInput) const
```

Возвращает результат Inputs.Contains с аргументами InInput. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1389–1392

```
1391 Возвращает Inputs.Contains(InInput)
```

<a id="sym-214494"></a>

## FRigMapperSdkFeature::BakeInput

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 1394 · function

```
bool FRigMapperSdkFeature::BakeInput(URigMapperLinkedDefinitions * LinkedDefinitions,int32 DefinitionIndex,FBakedInput & OutBakedInput,FRigMapperValidationContext * OutContext) const
```

AST · строки 1394–1424

```
1396 Объявляет — const FString BakedInputName = FString::Printf(TEXT("%s:%d"), *Name, DefinitionIndex);
1398 Объявляет — const TSharedPtr<FRigMapperSdkFeature> BakedSdkFeature = MakeShared<FRigMapperSdkFeature>(BakedInputName);
1399 Записывает в OutBakedInput.Key значение BakedSdkFeature
1401 Объявляет — FBakedInput SubFeatureBakedInput;
1402 Объявляет — bool bMissingIsNotNullOutput = false;
1404 Если (!LinkedDefinitions->GetBakedInputRec(Input, DefinitionIndex, SubFeatureBakedInput, bMissingIsNotNullOutput, OutContext))
1406   Возвращает false
1409 Если (SubFeatureBakedInput.Key->GetFeatureType() == ERigMapperFeatureType::SDK)
1411   Объявляет — const FRigMapperSdkFeature* SubFeatureSdkBakedInput = static_cast<FRigMapperSdkFeature*>(SubFeatureBakedInput.Key.Get());
1412   Записывает в BakedSdkFeature->Input значение SubFeatureSdkBakedInput->Input
1413   Вызывает BakeKeys(*SubFeatureSdkBakedInput, *this, BakedSdkFeature->Keys)
1415 Иначе
1417   Записывает в BakedSdkFeature->Input значение SubFeatureBakedInput.Key->Name
1418   Записывает в BakedSdkFeature->Keys значение Keys
1419   Вызывает OutBakedInput.Value.Add(SubFeatureBakedInput.Key)
1421 Вызывает OutBakedInput.Value.Append(SubFeatureBakedInput.Value)
1423 Возвращает OutBakedInput.Key.IsValid() && !bMissingIsNotNullOutput
```

<a id="sym-214495"></a>

## FRigMapperSdkFeature::BakeKeys

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 1426 · function

```
bool FRigMapperSdkFeature::BakeKeys(const FRigMapperSdkFeature & InSdk,const FRigMapperSdkFeature & OutSdk,TArray<FRigMapperSdkKey> & BakedKeys)
```

AST · строки 1426–1495

```
1429 Объявляет — TArray<TPair<double,double>> InKeysForEval_Backward;
1430 Вызывает InKeysForEval_Backward.Reserve(InSdk.Keys.Num())
1431 Перебор — for (const FRigMapperSdkKey& Key : InSdk.Keys)
1433   Вызывает InKeysForEval_Backward.Add({ Key.Out, Key.In })
1435 Вызывает InKeysForEval_Backward.Sort([](const TPair<double,double>& A, const TPair<double,double>& B) { return A.Key < B.Key; } )
1438 Объявляет — TArray<TPair<double,double>> OutKeysForEval;
1439 Вызывает OutKeysForEval.Reserve(OutSdk.Keys.Num())
1440 Перебор — for (const FRigMapperSdkKey& Key : OutSdk.Keys)
1442   Вызывает OutKeysForEval.Add({ Key.In, Key.Out })
1446 Вызывает BakedKeys.Reserve(FMath::Max(InSdk.Keys.Num(), OutSdk.Keys.Num()))
1449 Перебор — for (const FRigMapperSdkKey& InKey : InSdk.Keys)
1451   Объявляет — double Value = 0.f;
1453   Если (!FacialRigMapping::FEvalNodePiecewiseLinear::Evaluate_Static(InKey.Out, OutKeysForEval, Value))
1455     Возвращает false
1457   Вызывает BakedKeys.Add({ InKey.In, Value })
1461 Перебор — for (const FRigMapperSdkKey& OutKey : OutSdk.Keys)
1463   Объявляет — double ActualInValue = 0.f;
1465   Если (!FacialRigMapping::FEvalNodePiecewiseLinear::Evaluate_Static(OutKey.In, InKeysForEval_Backward, ActualInValue))
1467     Возвращает false
1470   Цикл — for (int32 InKeyIndex = 0; InKeyIndex < InSdk.Keys.Num(); InKeyIndex++)
1472     Объявляет — const bool bInsertBefore = ActualInValue < InSdk.Keys[InKeyIndex].In && (InKeyIndex == 0 || ActualInValue > InSdk.Keys[InKeyIndex - 1].In);
1473     Объявляет — const bool bInsertAfter = ActualInValue > InSdk.Keys[InKeyIndex].In && (InKeyIndex == InSdk.Keys.Num() - 1 || ActualInValue < InSdk.Keys[InKeyIndex + 1].In);
1475     Если (bInsertBefore || bInsertAfter)
1477       Объявляет — const int32 NewIndex = InKeyIndex + BakedKeys.Num() - InSdk.Keys.Num();
1478       Вызывает BakedKeys.Insert({ ActualInValue, OutKey.Out }, bInsertBefore ? NewIndex : NewIndex + 1)
1479       Выходит из ближайшего цикла или switch — break;
1486 Цикл с условием — while (BakedKeys.Num() >= 2 && BakedKeys[0].In >= BakedKeys[1].In)
1488   Вызывает BakedKeys.RemoveAt(0)
1490 Цикл с условием — while (BakedKeys.Num() >= 2 && BakedKeys[BakedKeys.Num() - 1].In <= BakedKeys[BakedKeys.Num() - 2].In)
1492   Вызывает BakedKeys.RemoveAt(BakedKeys.Num() - 1)
1494 Возвращает true
```

<a id="sym-214496"></a>

## FRigMapperSdkFeature::BakeKeys::__anon214e56b90702

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 1435 · function

```
FRigMapperSdkFeature::BakeKeys::__anon214e56b90702(const TPair<double,double>& A, const TPair<double,double>& B)
```

Лямбда AST · строки 1435–1435

```
1435 Захват лямбды — []
1435 Возвращает A.Key < B.Key
```

<a id="sym-214497"></a>

## URigMapperLinkedDefinitions::AddBakedInputFeature

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 1497 · function

```
bool URigMapperLinkedDefinitions::AddBakedInputFeature(const TSharedPtr<FRigMapperFeature> & Feature) const
```

AST с фрагментами · строки 1497–1521

```
1499 Если (Feature->GetFeatureType() == ERigMapperFeatureType::Multiply)
1501   Вызывает BakedDefinition->Features.Multiply.Add(*static_cast<FRigMapperMultiplyFeature*>(Feature.Get()))
1503 Иначе
1503   Если (Feature->GetFeatureType() == ERigMapperFeatureType::WeightedSum)
1505     Вызывает BakedDefinition->Features.WeightedSums.Add(*static_cast<FRigMapperWsFeature*>(Feature.Get()))
1507   Иначе
1507     Если (Feature->GetFeatureType() == ERigMapperFeatureType::SDK)
1509       Вызывает BakedDefinition->Features.SDKs.Add(*static_cast<FRigMapperSdkFeature*>(Feature.Get()))
1511     Иначе
1513       Если (!SourceDefinitions[0]->Inputs.Contains(Feature->Name))
1515         Вызывает UE_LOGF(LogRigMapper, Warning, "Baked input could not be found within the lower level inputs")
1516         Возвращает false
1518       Вызывает BakedDefinition->Inputs.AddUnique(Feature->Name)
1520 Возвращает true
```

<a id="sym-214498"></a>

## URigMapperLinkedDefinitions::AddBakedInputs

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 1523 · function

```
void URigMapperLinkedDefinitions::AddBakedInputs(const TArray<FRigMapperFeature::FBakedInput> & BakedInputs,const TArray<int32> & BakedOutputIndices,const TArray<TPair<FString,FString>> & PairedOutputs) const
```

AST · строки 1523–1548

```
1525 Объявляет — TArray<FString> FeatureNames;
1527 Вызывает BakedDefinition->Empty()
1529 Цикл — for (int32 InputIndex = 0; InputIndex < BakedInputs.Num(); ++InputIndex)
1531   Объявляет — const int32 OutputIndex = BakedOutputIndices[InputIndex];
1532   Вызывает BakedDefinition->Outputs.Add(PairedOutputs[OutputIndex].Key, BakedInputs[InputIndex].Key->Name)
1534   Если (!FeatureNames.Contains(BakedInputs[InputIndex].Key->Name) && AddBakedInputFeature(BakedInputs[InputIndex].Key))
1536     Вызывает FeatureNames.Add(BakedInputs[InputIndex].Key->Name)
1538     Перебор — for (const TSharedPtr<FRigMapperFeature>& SubFeature : BakedInputs[InputIndex].Value)
1540       Если (!FeatureNames.Contains(SubFeature->Name) && !AddBakedInputFeature(SubFeature))
1542         Выходит из ближайшего цикла или switch — break;
1544       Вызывает FeatureNames.Add(SubFeature->Name)
```

<a id="sym-214499"></a>

## URigMapperLinkedDefinitions::IsDataValid

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 1551 · function

```
EDataValidationResult URigMapperLinkedDefinitions::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 1551–1554

```
1553 Возвращает AreLinkedDefinitionsValid() ? EDataValidationResult::Valid : EDataValidationResult::Invalid
```

<a id="sym-214500"></a>

## URigMapperLinkedDefinitions::BakeDefinitions

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 1557 · function

```
bool URigMapperLinkedDefinitions::BakeDefinitions()
```

Возвращает результат BakeDefinitions с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1557–1560

```
1559 Возвращает BakeDefinitions(nullptr)
```

<a id="sym-214501"></a>

## URigMapperLinkedDefinitions::BakeDefinitions

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 1562 · function

```
bool URigMapperLinkedDefinitions::BakeDefinitions(FRigMapperValidationContext * OutContext)
```

AST с фрагментами · строки 1562–1644

```
1564 Вызывает UE_LOGF(LogRigMapper, Log, "Baking linked definition %ls", *GetName())
1566 Если (!BakedDefinition)
1568   Объявляет — const FString Message = TEXT("Baked definition is unset");
1569   Если (OutContext)
1571     Вызывает OutContext->AddError(Message)
1573   Иначе
1575     Вызывает UE_LOG(LogRigMapper, Warning, TEXT("%s"), *Message)
1577   Возвращает false
1579 Если (SourceDefinitions.Num() < 2 || !SourceDefinitions[0] || !SourceDefinitions.Last())
1581   Объявляет — const FString Message = TEXT("Baking requires a minimum of 2 source definitions");
1582   Если (OutContext)
1584     Вызывает OutContext->AddError(Message)
1586   Иначе
1588     Вызывает UE_LOG(LogRigMapper, Warning, TEXT("%s"), *Message)
1590   Возвращает false
1592 Цикл — for (int32 DefIndex = 0; DefIndex < SourceDefinitions.Num(); DefIndex++)
1594   Если (!SourceDefinitions[DefIndex]|| !SourceDefinitions[DefIndex]->IsDefinitionValid(OutContext, true, false))
1596     Объявляет — const FString Message = FString::Printf(TEXT("Invalid source definition at index %d. Make sure to revalidate the asset if necessary"), DefIndex);
1597     Если (OutContext)
1599       Вызывает OutContext->AddError(Message, DefIndex)
1601     Иначе
1603       Вызывает UE_LOG(LogRigMapper, Warning, TEXT("%s"), *Message)
1605     Возвращает false
1609 Объявляет — const TArray<TPair<FString, FString>>& PairedOutputs = SourceDefinitions.Last()->Outputs.Array();
1611 Объявляет — TArray<FRigMapperFeature::FBakedInput> BakedInputs;
1612 Объявляет — TArray<int32> BakedOutputIndices;
1613 Вызывает BakedInputs.Reserve(PairedOutputs.Num())
1614 Вызывает BakedOutputIndices.Reserve(PairedOutputs.Num())
1615 Объявляет — bool bMissingIsNotNullOutput = false;
1617 Цикл — for (int32 Index = 0; Index < PairedOutputs.Num(); ++Index)
1619   Объявляет — FRigMapperFeature::FBakedInput BakedInput;
1620   Если (GetBakedInputRec(PairedOutputs[Index].Value, SourceDefinitions.Num() - 1, BakedInput, bMissingIsNotNullOutput, OutContext))
1622     Вызывает BakedInputs.Add(BakedInput)
1623     Вызывает BakedOutputIndices.Add(Index)
1625   Иначе
1627     Объявляет — const FString Message = FString::Printf(TEXT("Could not bake input %ls associated to output %ls. Output will be excluded."), *PairedOutputs[Index].Value, *PairedOutputs[Index].Key);
1628     Если (OutContext)
1630       Вызывает OutContext->AddWarning(Message)
1632     Иначе
1634       Вызывает UE_LOG(LogRigMapper, Warning, TEXT("%s"), *Message)
1639 Вызывает AddBakedInputs(BakedInputs, BakedOutputIndices, PairedOutputs)
1641 Вызывает UE_LOGF(LogRigMapper, Log, "Finished baking linked definition %ls", *GetName())
1643 Возвращает BakedDefinition->Validate(OutContext)
```

<a id="sym-214502"></a>

## URigMapperLinkedDefinitions::Validate

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 1646 · function

```
bool URigMapperLinkedDefinitions::Validate()
```

Возвращает результат Validate с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1646–1649

```
1648 Возвращает Validate(nullptr)
```

<a id="sym-214503"></a>

## URigMapperLinkedDefinitions::Validate

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 1651 · function

```
bool URigMapperLinkedDefinitions::Validate(FRigMapperValidationContext * OutContext)
```

AST · строки 1651–1667

```
1653 Если (BakedDefinition)
1655   Вызывает BakedDefinition->Validate(OutContext)
1658 Перебор — for (URigMapperDefinition* Definition : SourceDefinitions)
1660   Если (Definition)
1662     Вызывает Definition->Validate(OutContext)
1666 Возвращает AreLinkedDefinitionsValid(OutContext)
```

<a id="sym-214504"></a>

## URigMapperLinkedDefinitions::AreLinkedDefinitionsValid

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 1669 · function

```
bool URigMapperLinkedDefinitions::AreLinkedDefinitionsValid() const
```

Возвращает результат AreLinkedDefinitionsValid с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1669–1672

```
1671 Возвращает AreLinkedDefinitionsValid(nullptr)
```

<a id="sym-214505"></a>

## URigMapperLinkedDefinitions::AreLinkedDefinitionsValid

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 1674 · function

```
bool URigMapperLinkedDefinitions::AreLinkedDefinitionsValid(FRigMapperValidationContext * OutContext) const
```

AST с фрагментами · строки 1674–1797

```
1676 Объявляет — bool bOk = IsValid(BakedDefinition) && BakedDefinition->IsDefinitionValid(OutContext, false, false);
1678 Если (!bOk)
1680   Вызывает UE_LOGF(LogRigMapper, Warning, "Failed to validate the baked definition")
1683 Цикл — for (int32 DefinitionIndex = 0; DefinitionIndex < SourceDefinitions.Num(); DefinitionIndex++)
1685   Если (!SourceDefinitions[DefinitionIndex])
1687     Объявляет — const FString Message = FString::Printf(TEXT("Source definition %d is unset"), DefinitionIndex);
1688     Если (OutContext)
1690       Вызывает OutContext->AddError(Message, DefinitionIndex)
1692     Иначе
1694       Вызывает UE_LOG(LogRigMapper, Warning, TEXT("%s"), *Message)
1696     Записывает в bOk значение false
1697     Переходит к следующей итерации — continue;
1699   Если (!SourceDefinitions[DefinitionIndex]->IsDefinitionValid(OutContext, false, false))
1701     Объявляет — const FString Message = FString::Printf(TEXT("Source definition %d is invalid"), DefinitionIndex);
1702     Если (OutContext)
1704       Вызывает OutContext->AddError(Message, DefinitionIndex)
1706     Иначе
1708       Вызывает UE_LOG(LogRigMapper, Warning, TEXT("%s"), *Message)
1710     Записывает в bOk значение false
1712   Если (DefinitionIndex > 0)
1714     Перебор — for (const FString& Input : SourceDefinitions[DefinitionIndex]->Inputs)
1716       Если (!SourceDefinitions[DefinitionIndex - 1]->Outputs.Contains(Input) && !SourceDefinitions[DefinitionIndex - 1]->NullOutputs.Contains(Input))
1718         Объявляет — const FString Message = FString::Printf(TEXT("Could not find matching output in definition %d for input %ls in definition %d. Input will receive no value."), DefinitionIndex - 1, *Input, DefinitionIndex);
1719         Если (OutContext)
1721           Вызывает OutContext->AddWarning(Message, DefinitionIndex - 1)
1723         Иначе
1725           Вызывает UE_LOG(LogRigMapper, Warning, TEXT("%s"), *Message)
1729     Перебор — for (const TPair<FString, FString>& Output : SourceDefinitions[DefinitionIndex - 1]->Outputs)
1731       Если (!SourceDefinitions[DefinitionIndex]->Inputs.Contains(Output.Key))
1733         Объявляет — const FString Message = FString::Printf(TEXT("Could not find matching input in definition %d for output %ls in definition %d. Output will be dropped."), DefinitionIndex, *Output.Key, DefinitionIndex - 1);
1734         Если (OutContext)
1736           Вызывает OutContext->AddWarning(Message, DefinitionIndex)
1738         Иначе
1740           Вызывает UE_LOG(LogRigMapper, Warning, TEXT("%s"), *Message)
1745     Перебор — for (const FString& Input : SourceDefinitions[DefinitionIndex]->Inputs)
1748       Если (SourceDefinitions[DefinitionIndex - 1]->NullOutputs.Contains(Input))
1751         Объявляет — TArray<FString> FeatureNames;
1752         Вызывает SourceDefinitions[DefinitionIndex]->Features.GetFeatureNames(FeatureNames)
1754         Объявляет — bool bUsedInFeature = false;
1755         Перебор — for (const FString& FeatureName : FeatureNames)
1757           Объявляет — ERigMapperFeatureType FeatureType;
1758           Если (const FRigMapperFeature* Feature = SourceDefinitions[DefinitionIndex]->Features.Find(FeatureName, FeatureType))
1760             Если (Feature->ContainsInput(Input))
1762               Записывает в bUsedInFeature значение true
1763               Выходит из ближайшего цикла или switch — break;
1769         Объявляет — bool bUsedInOutput = false;
1770         Перебор — for (const TPair<FString, FString>& Output : SourceDefinitions[DefinitionIndex]->Outputs)
1772           Если (Output.Value == Input)
1774             Записывает в bUsedInOutput значение true
1775             Выходит из ближайшего цикла или switch — break;
1779         Если (bUsedInFeature || bUsedInOutput)
1781           Объявляет — const FString Message = FString::Printf(TEXT("Input %ls in definition %d is sourced from a NullOutput in definition %d but is used in features/outputs. It will have no value at runtime."), *Input, DefinitionIndex, DefinitionIndex - 1);
1782           Если (OutContext)
1784             Вызывает OutContext->AddWarning(Message, DefinitionIndex)
1786           Иначе
1788             Вызывает UE_LOG(LogRigMapper, Warning, TEXT("%s"), *Message)
1796 Возвращает bOk
```

<a id="sym-214506"></a>

## FRigMapperValidationContext::LogAll

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperDefinition.cpp, строка 1800 · function

```
void FRigMapperValidationContext::LogAll() const
```

AST · строки 1800–1814

```
1802 Перебор — for (const FRigMapperValidationMessage& Msg : Messages)
1804   Выбор ветви — switch (Msg.Severity)
1806     Ветка ERigMapperValidationSeverity::Error
1807       Вызывает UE_LOGF(LogRigMapper, Error, "%ls", *Msg.Message)
1808       Выходит из ближайшего цикла или switch — break;
1809     Ветка ERigMapperValidationSeverity::Warning
1810       Вызывает UE_LOGF(LogRigMapper, Warning, "%ls", *Msg.Message)
1811       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-214507"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogRigMapper)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-214508"></a>

## FRigMapperModule::StartupModule

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperModule.cpp, строка 7 · function

```
void FRigMapperModule::StartupModule()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-214509"></a>

## FRigMapperModule::ShutdownModule

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperModule.cpp, строка 11 · function

```
void FRigMapperModule::ShutdownModule()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-214510"></a>

## DEFINE_STAT

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperProcessor.cpp, строка 9 · prototype

```
DEFINE_STAT(STAT_RigMapperGetRigMapper)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-214511"></a>

## DEFINE_STAT

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperProcessor.cpp, строка 10 · prototype

```
DEFINE_STAT(STAT_RigMapperLoadDefinition)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-214512"></a>

## FRigMapperDefinitionsSingleton::Get

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperProcessor.cpp, строка 13 · function

```
FRigMapperDefinitionsSingleton & FRigMapperDefinitionsSingleton::Get()
```

Границы Ctags · строки 13–17

```
15 Объявляет — static FRigMapperDefinitionsSingleton SingletonInstance;
16 Возвращает SingletonInstance
```

<a id="sym-214513"></a>

## FRigMapperDefinitionsSingleton::ClearFromCache

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperProcessor.cpp, строка 19 · function

```
void FRigMapperDefinitionsSingleton::ClearFromCache(const TObjectPtr<const URigMapperDefinition> & InDefinition)
```

Передаёт управление RigMappers.Remove с аргументами InDefinition. Сам вызов записан как отдельная инструкция.

AST · строки 19–23

```
22 Вызывает RigMappers.Remove(InDefinition)
```

<a id="sym-214514"></a>

## FRigMapperDefinitionsSingleton::GetRigMapper

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperProcessor.cpp, строка 25 · function

```
bool FRigMapperDefinitionsSingleton::GetRigMapper(const TObjectPtr<const URigMapperDefinition> & InDefinition,FacialRigMapping::FRigMapper & OutRigMapper)
```

AST с фрагментами · строки 25–49

```
27 Вызывает SCOPE_CYCLE_COUNTER(STAT_RigMapperGetRigMapper)
28 Вызывает OutRigMapper.Reset()
29 Объявляет — FSoftObjectPath DefinitionSoftObjectPath(InDefinition);
30 Если (const FacialRigMapping::FRigMapper* RigMapper = RigMappers.Find(DefinitionSoftObjectPath); RigMapper != nullptr)
32   Записывает в OutRigMapper значение *RigMapper
34 Иначе
36   Вызывает SCOPE_CYCLE_COUNTER(STAT_RigMapperLoadDefinition)
37   Если (!OutRigMapper.LoadDefinition(InDefinition))
39     Вызывает UE_LOGF(LogRigMapper, Error, "Could not load definition (%ls)", *InDefinition->GetPathName())
40     Возвращает false
42   Если (!InDefinition->WasDefinitionValidated())
44     Вызывает UE_LOGF(LogRigMapper, Warning, "RigMapper definition asset (%ls) was not validated please ensure that all RigMapper node definitions have been set to validated assets.", *InDefinition->GetPathName())
46   Вызывает RigMappers.Add(DefinitionSoftObjectPath, OutRigMapper)
48 Возвращает true
```

<a id="sym-214515"></a>

## FRigMapperProcessor::FRigMapperProcessor

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperProcessor.cpp, строка 51 · function

```
FRigMapperProcessor::FRigMapperProcessor(const TArray<URigMapperDefinition * > & InDefinitions)
```

AST с фрагментами · строки 51–70

```
53 Перебор — for (const URigMapperDefinition* Definition : InDefinitions)
55   Если (Definition)
57     Объявляет — FacialRigMapping::FRigMapper RigMapper;
58     Если (!FRigMapperDefinitionsSingleton::Get().GetRigMapper(Definition, RigMapper))
61       Вызывает UE_LOGF(LogRigMapper, Error, "Could not load definition %ls", *Definition->GetPathName())
62       Вызывает RigMappers.Empty()
63       Завершает вызов без значения
65     Вызывает RigMappers.Add(MoveTemp(RigMapper))
69 Вызывает IndexCache.AddDefaulted(RigMappers.Num())
```

<a id="sym-214516"></a>

## FRigMapperProcessor::FRigMapperProcessor

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperProcessor.cpp, строка 72 · function

```
FRigMapperProcessor::FRigMapperProcessor(URigMapperDefinition * InDefinition)
```

AST с фрагментами · строки 72–87

```
74 Если (InDefinition)
76   Объявляет — FacialRigMapping::FRigMapper RigMapper;
77   Если (!FRigMapperDefinitionsSingleton::Get().GetRigMapper(InDefinition, RigMapper))
80     Вызывает UE_LOGF(LogRigMapper, Error, "Could not load definition %ls", *InDefinition->GetPathName())
81     Вызывает RigMappers.Empty()
82     Завершает вызов без значения
84   Вызывает RigMappers.Add(MoveTemp(RigMapper))
85   Вызывает IndexCache.AddDefaulted(RigMappers.Num())
```

<a id="sym-214517"></a>

## FRigMapperProcessor::IsValid

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperProcessor.cpp, строка 89 · function

```
bool FRigMapperProcessor::IsValid() const
```

AST · строки 89–96

```
91 Если (RigMappers.IsEmpty())
93   Возвращает false
95 Возвращает true
```

<a id="sym-214518"></a>

## FRigMapperProcessor::GetInputNames

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperProcessor.cpp, строка 98 · function

```
const TArray<FName> & FRigMapperProcessor::GetInputNames() const
```

Границы Ctags · строки 98–101

```
100 Возвращает RigMappers[0].GetInputNames()
```

<a id="sym-214519"></a>

## FRigMapperProcessor::GetOutputNames

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperProcessor.cpp, строка 103 · function

```
const TArray<FName> & FRigMapperProcessor::GetOutputNames() const
```

Границы Ctags · строки 103–106

```
105 Возвращает RigMappers.Last().GetOutputNames()
```

<a id="sym-214520"></a>

## FRigMapperProcessor::EvaluateFrames

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperProcessor.cpp, строка 108 · function

```
bool FRigMapperProcessor::EvaluateFrames(const TArray<FName> & CurveNames,const TArray<FPoseValues> & InFrameValues,TArray<FPoseValues> & OutFrameValues)
```

AST · строки 108–134

```
110 Если (!IsValid())
112   Возвращает false
114 Объявляет — bool bValid = true;
116 Цикл — for (int32 RigIndex = 0; RigIndex < RigMappers.Num(); RigIndex++)
118   Вызывает OutFrameValues.Reset(InFrameValues.Num())
119   Вызывает OutFrameValues.AddDefaulted(InFrameValues.Num())
121   Цикл — for (int32 FrameIndex = 0; FrameIndex < InFrameValues.Num(); FrameIndex++)
123     Если (RigIndex == 0)
125       Обновляет bValid операцией &= с EvaluateFrame_Internal(CurveNames, InFrameValues[FrameIndex], OutFrameValues[FrameIndex], RigIndex)
127     Иначе
129       Обновляет bValid операцией &= с EvaluateFrame_Internal(RigMappers[RigIndex - 1].GetOutputNames(), OutFrameValues[FrameIndex], OutFrameValues[FrameIndex], RigIndex)
133 Возвращает bValid
```

<a id="sym-214521"></a>

## FRigMapperProcessor::EvaluateFrames

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperProcessor.cpp, строка 136 · function

```
bool FRigMapperProcessor::EvaluateFrames(const TArray<FName> & CurveNames,const TArray<FPoseValues> & InFrameValues,TArray<FName> & OutCurveNames,TArray<FPoseValues> & OutFrameValues)
```

AST · строки 136–147

```
139 Если (!IsValid() || !EvaluateFrames(CurveNames, InFrameValues, OutFrameValues))
141   Возвращает false
143 Объявляет — const TArray<FName>& NewOutputNames = RigMappers.Last().GetOutputNames();
144 Вызывает OutCurveNames.Reset(NewOutputNames.Num())
145 Вызывает OutCurveNames.Append(NewOutputNames)
146 Возвращает true
```

<a id="sym-214522"></a>

## FRigMapperProcessor::EvaluateFrames_Interp

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperProcessor.cpp, строка 149 · function

```
bool FRigMapperProcessor::EvaluateFrames_Interp(const TArray<FName> & CurveNames,const TArray<FPoseValues> & InFrameValues,TArray<FPoseValues> & OutFrameValues,const TArray<FFrameTime> & FrameTimes)
```

AST · строки 149–157

```
152 Если (!IsValid() || !EvaluateFrames(CurveNames, InFrameValues, OutFrameValues))
154   Возвращает false
156 Возвращает true
```

<a id="sym-214523"></a>

## FRigMapperProcessor::EvaluateFrame

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperProcessor.cpp, строка 159 · function

```
bool FRigMapperProcessor::EvaluateFrame(const TArray<FName> & CurveNames,const FPoseValues & InCurveValues,FPoseValues & OutCurveValues)
```

AST · строки 159–180

```
161 Если (!IsValid())
163   Возвращает false
165 Объявляет — bool bValid = true;
167 Цикл — for (int32 RigIndex = 0; RigIndex < RigMappers.Num(); RigIndex++)
169   Если (RigIndex == 0)
171     Обновляет bValid операцией &= с EvaluateFrame_Internal(CurveNames, InCurveValues, OutCurveValues, RigIndex)
173   Иначе
175     Обновляет bValid операцией &= с EvaluateFrame_Internal(RigMappers[RigIndex - 1].GetOutputNames(), OutCurveValues, OutCurveValues, RigIndex)
179 Возвращает true
```

<a id="sym-214524"></a>

## FRigMapperProcessor::EvaluateFrame

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperProcessor.cpp, строка 182 · function

```
bool FRigMapperProcessor::EvaluateFrame(const TArray<FName> & CurveNames,const FPoseValues & InCurveValues,TArray<FName> & OutCurveNames,FPoseValues & OutCurveValues)
```

AST · строки 182–193

```
185 Если (!IsValid() || !EvaluateFrame(CurveNames, InCurveValues, OutCurveValues))
187   Возвращает false
189 Объявляет — const TArray<FName>& NewOutputNames = RigMappers.Last().GetOutputNames();
190 Вызывает OutCurveNames.Reset(NewOutputNames.Num())
191 Вызывает OutCurveNames.Append(NewOutputNames)
192 Возвращает true
```

<a id="sym-214525"></a>

## FRigMapperProcessor::EvaluateFrame_Internal

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperProcessor.cpp, строка 196 · function

```
bool FRigMapperProcessor::EvaluateFrame_Internal(const TArray<FName> & CurveNames,const FPoseValues & InCurveValues,FPoseValues & OutCurveValues,const int32 RigIndex)
```

AST · строки 196–230

```
198 Если (!RigMappers.IsValidIndex(RigIndex) || !RigMappers[RigIndex].IsValid() || CurveNames.Num() != InCurveValues.Num())
200   Возвращает false
202 Если (IndexCache[RigIndex].Max() != CurveNames.Num())
204   Вызывает IndexCache[RigIndex].Reset(CurveNames.Num())
207 Вызывает RigMappers[RigIndex].SetDirty()
210 Объявляет — const TArray<FName>& InputNames = RigMappers[RigIndex].GetInputNames();
212 Цикл — for (int32 CurveIndex = 0; CurveIndex < CurveNames.Num(); CurveIndex++)
215   Если (!IndexCache[RigIndex].IsValidIndex(CurveIndex))
217     Вызывает IndexCache[RigIndex].Add(InputNames.Find(CurveNames[CurveIndex]))
221   Объявляет — const int32 InputIndex = IndexCache[RigIndex][CurveIndex];
222   Если (InputNames.IsValidIndex(InputIndex) && InCurveValues[CurveIndex].IsSet())
224     Вызывает RigMappers[RigIndex].SetDirectValue(InputIndex, InCurveValues[CurveIndex].GetValue())
228 Вызывает RigMappers[RigIndex].GetOptionalFloatOutputValuesInOrder(OutCurveValues)
229 Возвращает true
```

<a id="sym-214526"></a>

## FRigMapperUtils::GenerateUniqueFeatureName

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperUtils.cpp, строка 20 · function

```
FString FRigMapperUtils::GenerateUniqueFeatureName(const TArray<FString> & InExistingNames,FString InDesiredName,ERigMapperFeatureType InFeatureType)
```

AST · строки 20–132

```
22 Если (InFeatureType != ERigMapperFeatureType::Output && InFeatureType != ERigMapperFeatureType::NullOutput)
24   Если (InFeatureType != ERigMapperFeatureType::Input)
26     Записывает в InDesiredName значение [&InDesiredName, InFeatureType]() { const FString& Prefix = FeatureTypePrefixMap[InFeatureType]; if (InDesiredName.IsEmpty() || InDesiredName.StartsWith(Prefix)) { return InDesiredName; } if ((InFeatureType != ERigMapperFeatureType::Multiply && InDesiredName.RemoveFromStart(FeatureTypePrefixMap[ERigMapperFeatureType::Multiply])) || (InFeatureType != ERigMapperFeatureType::MathOp && InDesiredName.RemoveFromStart(FeatureTypePrefixMap[ERigMapperFeatureType::MathOp])) || (InFeatureType != ERigMapperFeatureType::WeightedSum && InDesiredName.RemoveFromStart(FeatureTypePrefixMap[ERigMapperFeatureType::WeightedSum])) || (InFeatureType != ERigMapperFeatureType::SDK && InDesiredName.RemoveFromStart(FeatureTypePrefixMap[ERigMapperFeatureType::SDK]))) { return Prefix + InDesiredName; } return Prefix + InDesiredName; }()
45 Если (InDesiredName.IsEmpty())
47   Записывает в InDesiredName значение FeatureTypePrefixMap[InFeatureType] + GenericNodeName
51 Если (Algo::Find(InExistingNames, InDesiredName) == nullptr)
53   Возвращает InDesiredName
57 Объявляет — FName UniqueName = [&InDesiredName, InFeatureType]() { int32 Len = InDesiredName.Len(); while (Len > 0 && FChar::IsDigit(InDesiredName[Len - 1])) { --Len; } int32 Number; if (!LexTryParseString(Number, *InDesiredName.RightChop(Len))) { return FName(*InDesiredName.Left(Len)); } if (Len > 0 && InDesiredName[Len - 1] == TCHAR('_')) { --Len; } return FName(*InDesiredName.Left(Len), ++Number); }();
79 Объявляет — const int32 MinNumDigitsInPostfix = 1;
80 Объявляет — const auto IsUniqueLambda = [MinNumDigitsInPostfix](TArray<FString> Others, const FName& InName) { const FString NameString = InName.ToString(); const FString& PlainNameString = InName.GetPlainNameString(); const int32 Number = NAME_INTERNAL_TO_EXTERNAL(InName.GetNumber()); const FString PossibleNameString = FString::Printf(TEXT("%s_%0*d"), *PlainNameString, MinNumDigitsInPostfix, Number); for (const FString& Other : Others) { if (NameString == Other || PossibleNameString == Other) { return false; } } return true; };
101 Объявляет — TArray<FString> FilteredExistingNames;
102 Вызывает Algo::TransformIf(InExistingNames, FilteredExistingNames, [UniqueNameString = UniqueName.GetPlainNameString()](const FString& ExistingName) { return ExistingName.StartsWith(UniqueNameString); }, [](const FString& ExistingName) { return ExistingName; })
113 Вызывает Algo::Sort(FilteredExistingNames, [](const FString& NameA, const FString& NameB) { return NameA > NameB; })
118 Цикл с условием — while (!IsUniqueLambda(FilteredExistingNames, UniqueName))
120   Вызывает UniqueName.SetNumber(UniqueName.GetNumber() + 1)
123 Объявляет — const int32 UniqueNumber = NAME_INTERNAL_TO_EXTERNAL(UniqueName.GetNumber());
124 Если (UniqueNumber == 0)
126   Возвращает UniqueName.ToString()
128 Иначе
130   Возвращает FString::Printf(TEXT("%s_%0*d"), *UniqueName.GetPlainNameString(), MinNumDigitsInPostfix, UniqueNumber)
```

<a id="sym-214527"></a>

## FRigMapperUtils::GenerateUniqueFeatureName::__anon4deed4c10102

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperUtils.cpp, строка 27 · function

```
FRigMapperUtils::GenerateUniqueFeatureName::__anon4deed4c10102()
```

Лямбда AST · строки 27–41

```
26 Захват лямбды — [&InDesiredName, InFeatureType]
28 Объявляет — const FString& Prefix = FeatureTypePrefixMap[InFeatureType];
29 Если (InDesiredName.IsEmpty() || InDesiredName.StartsWith(Prefix))
31   Возвращает InDesiredName
33 Если ((InFeatureType != ERigMapperFeatureType::Multiply && InDesiredName.RemoveFromStart(FeatureTypePrefixMap[ERigMapperFeatureType::Multiply])) || (InFeatureType != ERigMapperFeatureType::MathOp && InDesiredName.RemoveFromStart(FeatureTypePrefixMap[ERigMapperFeatureType::MathOp])) || (InFeatureType != ERigMapperFeatureType::WeightedSum && InDesiredName.RemoveFromStart(FeatureTypePrefixMap[ERigMapperFeatureType::WeightedSum])) || (InFeatureType != ERigMapperFeatureType::SDK && InDesiredName.RemoveFromStart(FeatureTypePrefixMap[ERigMapperFeatureType::SDK])))
38   Возвращает Prefix + InDesiredName
40 Возвращает Prefix + InDesiredName
```

<a id="sym-214528"></a>

## FRigMapperUtils::GenerateUniqueFeatureName::__anon4deed4c10202

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperUtils.cpp, строка 58 · function

```
FRigMapperUtils::GenerateUniqueFeatureName::__anon4deed4c10202()
```

Лямбда AST · строки 58–77

```
57 Захват лямбды — [&InDesiredName, InFeatureType]
59 Объявляет — int32 Len = InDesiredName.Len();
60 Цикл с условием — while (Len > 0 && FChar::IsDigit(InDesiredName[Len - 1]))
62   Операция — --Len
65 Объявляет — int32 Number;
66 Если (!LexTryParseString(Number, *InDesiredName.RightChop(Len)))
68   Возвращает FName(*InDesiredName.Left(Len))
71 Если (Len > 0 && InDesiredName[Len - 1] == TCHAR('_'))
73   Операция — --Len
76 Возвращает FName(*InDesiredName.Left(Len), ++Number)
```

<a id="sym-214529"></a>

## FRigMapperUtils::GenerateUniqueFeatureName::__anon4deed4c10302

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperUtils.cpp, строка 81 · function

```
FRigMapperUtils::GenerateUniqueFeatureName::__anon4deed4c10302(TArray<FString> Others, const FName& InName)
```

Лямбда AST · строки 81–98

```
80 Захват лямбды — [MinNumDigitsInPostfix]
82 Объявляет — const FString NameString = InName.ToString();
84 Объявляет — const FString& PlainNameString = InName.GetPlainNameString();
85 Объявляет — const int32 Number = NAME_INTERNAL_TO_EXTERNAL(InName.GetNumber());
86 Объявляет — const FString PossibleNameString = FString::Printf(TEXT("%s_%0*d"), *PlainNameString, MinNumDigitsInPostfix, Number);
88 Перебор — for (const FString& Other : Others)
90   Если (NameString == Other || PossibleNameString == Other)
93     Возвращает false
97 Возвращает true
```

<a id="sym-214530"></a>

## FRigMapperUtils::GenerateUniqueFeatureName::__anon4deed4c10402

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperUtils.cpp, строка 104 · function

```
FRigMapperUtils::GenerateUniqueFeatureName::__anon4deed4c10402(const FString& ExistingName)
```

Лямбда AST · строки 104–106

```
103 Захват лямбды — [UniqueNameString = UniqueName.GetPlainNameString()]
105 Возвращает ExistingName.StartsWith(UniqueNameString)
```

<a id="sym-214531"></a>

## FRigMapperUtils::GenerateUniqueFeatureName::__anon4deed4c10502

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperUtils.cpp, строка 108 · function

```
FRigMapperUtils::GenerateUniqueFeatureName::__anon4deed4c10502(const FString& ExistingName)
```

Лямбда AST · строки 108–110

```
107 Захват лямбды — []
109 Возвращает ExistingName
```

<a id="sym-214532"></a>

## FRigMapperUtils::GenerateUniqueFeatureName::__anon4deed4c10602

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Private/RigMapperUtils.cpp, строка 114 · function

```
FRigMapperUtils::GenerateUniqueFeatureName::__anon4deed4c10602(const FString& NameA, const FString& NameB)
```

Лямбда AST · строки 114–116

```
113 Захват лямбды — []
115 Возвращает NameA > NameB
```

<a id="sym-214533"></a>

## FAnimNode_RigMapper::FAnimNode_RigMapper

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/AnimNode_RigMapper.h, строка 37 · prototype

```
UE_API FAnimNode_RigMapper::FAnimNode_RigMapper()
```

[Разбор связанной реализации](symbols-0215.md#sym-214398)

<a id="sym-214534"></a>

## FAnimNode_RigMapper::~FAnimNode_RigMapper

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/AnimNode_RigMapper.h, строка 38 · prototype

```
UE_API FAnimNode_RigMapper::~FAnimNode_RigMapper()
```

[Разбор связанной реализации](symbols-0215.md#sym-214399)

<a id="sym-214535"></a>

## FAnimNode_RigMapper::OnInitializeAnimInstance

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/AnimNode_RigMapper.h, строка 41 · prototype

```
UE_API void FAnimNode_RigMapper::OnInitializeAnimInstance(const FAnimInstanceProxy * InProxy,const UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-0215.md#sym-214400)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-214536"></a>

## FAnimNode_RigMapper::Initialize_AnyThread

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/AnimNode_RigMapper.h, строка 42 · prototype

```
UE_API void FAnimNode_RigMapper::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-0215.md#sym-214401)

<a id="sym-214537"></a>

## FAnimNode_RigMapper::GatherDebugData

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/AnimNode_RigMapper.h, строка 43 · prototype

```
UE_API void FAnimNode_RigMapper::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-0215.md#sym-214402)

<a id="sym-214538"></a>

## FAnimNode_RigMapper::HasPreUpdate

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/AnimNode_RigMapper.h, строка 44 · function

```
bool FAnimNode_RigMapper::HasPreUpdate() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 44–44

```
44 Возвращает true
```

<a id="sym-214539"></a>

## FAnimNode_RigMapper::PreUpdate

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/AnimNode_RigMapper.h, строка 45 · prototype

```
UE_API void FAnimNode_RigMapper::PreUpdate(const UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-0215.md#sym-214403)

<a id="sym-214540"></a>

## FAnimNode_RigMapper::Update_AnyThread

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/AnimNode_RigMapper.h, строка 46 · prototype

```
UE_API void FAnimNode_RigMapper::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0215.md#sym-214404)

<a id="sym-214541"></a>

## FAnimNode_RigMapper::CacheBones_AnyThread

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/AnimNode_RigMapper.h, строка 47 · prototype

```
UE_API void FAnimNode_RigMapper::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-0215.md#sym-214405)

<a id="sym-214542"></a>

## FAnimNode_RigMapper::Evaluate_AnyThread

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/AnimNode_RigMapper.h, строка 48 · prototype

```
UE_API void FAnimNode_RigMapper::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-0215.md#sym-214406)

<a id="sym-214543"></a>

## FAnimNode_RigMapper::GetLODThreshold

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/AnimNode_RigMapper.h, строка 49 · prototype

```
UE_API int32 FAnimNode_RigMapper::GetLODThreshold() const
```

[Разбор связанной реализации](symbols-0215.md#sym-214410)

<a id="sym-214544"></a>

## FAnimNode_RigMapper::InitializeRigMapping

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/AnimNode_RigMapper.h, строка 53 · prototype

```
UE_API bool FAnimNode_RigMapper::InitializeRigMapping(USkeletalMesh * TargetMesh=nullptr)
```

[Разбор связанной реализации](symbols-0215.md#sym-214411)

Комментарий исходника

```
Initialize the rig mapper(s) from the current definitions or SKM asset user data and cache the curve indices & index mappings needed for evaluation
```

<a id="sym-214545"></a>

## FAnimNode_RigMapper::EvaluateRigMapping

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/AnimNode_RigMapper.h, строка 56 · prototype

```
UE_API void FAnimNode_RigMapper::EvaluateRigMapping(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-0215.md#sym-214407)

Комментарий исходника

```
Evaluate the new curve values using the initialized rig mappers and sets the new output pose
```

<a id="sym-214546"></a>

## FAnimNode_RigMapper::FRigMapperCurveMapping::FRigMapperCurveMapping

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/AnimNode_RigMapper.h, строка 96 · prototype

```
FAnimNode_RigMapper::FRigMapperCurveMapping::FRigMapperCurveMapping()
```

Явное объявление · строки 96–96

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-214547"></a>

## FAnimNode_RigMapper::FRigMapperCurveMapping::FRigMapperCurveMapping

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/AnimNode_RigMapper.h, строка 98 · function

```
FAnimNode_RigMapper::FRigMapperCurveMapping::FRigMapperCurveMapping(FName InName,int32 InCurveIndex)
```

AST · строки 98–101

```
99 Инициализирует — : Name(InName) , CurveIndex(InCurveIndex)
101 Пустое тело функции.
```

<a id="sym-214548"></a>

## FAnimNode_RigMapper::FRigMapperOutputCurveMapping::FRigMapperOutputCurveMapping

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/AnimNode_RigMapper.h, строка 110 · prototype

```
FAnimNode_RigMapper::FRigMapperOutputCurveMapping::FRigMapperOutputCurveMapping()
```

Явное объявление · строки 110–110

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-214549"></a>

## FAnimNode_RigMapper::FRigMapperOutputCurveMapping::FRigMapperOutputCurveMapping

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/AnimNode_RigMapper.h, строка 112 · function

```
FAnimNode_RigMapper::FRigMapperOutputCurveMapping::FRigMapperOutputCurveMapping(FName InName,int32 InOutputCurveIndex,int32 InInputCurveIndex)
```

AST · строки 112–115

```
113 Инициализирует — : FRigMapperCurveMapping(InName, InOutputCurveIndex) , InputCurveIndex(InInputCurveIndex)
115 Пустое тело функции.
```

<a id="sym-214550"></a>

## FacialRigMapping::FNodePtr::FNodePtr

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapper.h, строка 51 · prototype

```
FacialRigMapping::FNodePtr::FNodePtr()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-214551"></a>

## FacialRigMapping::FNodePtr::FNodePtr

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapper.h, строка 52 · prototype

```
FacialRigMapping::FNodePtr::FNodePtr(ENodeType InNodeType,int32 InDataIndex)
```

[Разбор связанной реализации](symbols-0215.md#sym-214424)

<a id="sym-214552"></a>

## FacialRigMapping::FNodePtr::TryGetValue

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapper.h, строка 54 · prototype

```
bool FacialRigMapping::FNodePtr::TryGetValue(const FNodeCollection & NodeCollection,double & OutValue) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214425)

<a id="sym-214553"></a>

## FacialRigMapping::FNodePtr::GetValue

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapper.h, строка 55 · prototype

```
double FacialRigMapping::FNodePtr::GetValue(const FNodeCollection & NodeCollection) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214427)

<a id="sym-214554"></a>

## FacialRigMapping::FNodePtr::SetDirect

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapper.h, строка 56 · prototype

```
void FacialRigMapping::FNodePtr::SetDirect(FNodeCollection & NodeCollection,double Value)
```

[Разбор связанной реализации](symbols-0215.md#sym-214428)

<a id="sym-214555"></a>

## FacialRigMapping::FNodePtr::Reset

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapper.h, строка 57 · prototype

```
void FacialRigMapping::FNodePtr::Reset(FNodeCollection & NodeCollection)
```

[Разбор связанной реализации](symbols-0215.md#sym-214429)

<a id="sym-214556"></a>

## FacialRigMapping::FNodePtr::IsValid

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapper.h, строка 59 · function

```
bool FacialRigMapping::FNodePtr::IsValid() const
```

Результат определяет оператор != для левого операнда NodeType и правого операнда ENodeType::None.

AST · строки 59–62

```
61 Возвращает NodeType != ENodeType::None
```

<a id="sym-214557"></a>

## FacialRigMapping::FNodePtr::IsInitialized

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapper.h, строка 64 · prototype

```
bool FacialRigMapping::FNodePtr::IsInitialized(const FNodeCollection & NodeCollection) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214426)

<a id="sym-214558"></a>

## FacialRigMapping::operator ==

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapper.h, строка 66 · function

```
bool FacialRigMapping::operator ==(const FNodePtr & Lhs,const FNodePtr & Rhs)
```

AST · строки 66–69

```
68 Возвращает Lhs.DataIndex == Rhs.DataIndex && Lhs.NodeType == Rhs.NodeType
```

<a id="sym-214559"></a>

## FacialRigMapping::GetTypeHash

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapper.h, строка 71 · function

```
uint32 FacialRigMapping::GetTypeHash(const FNodePtr & Node)
```

AST · строки 71–74

```
73 Возвращает HashCombineFast(GetTypeHash(Node.DataIndex), GetTypeHash(Node.NodeType))
```

<a id="sym-214560"></a>

## FacialRigMapping::FRigMapper::LoadDefinition

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapper.h, строка 87 · prototype

```
UE_API bool FacialRigMapping::FRigMapper::LoadDefinition(const URigMapperDefinition * Definition)
```

[Разбор связанной реализации](symbols-0215.md#sym-214414)

<a id="sym-214561"></a>

## FacialRigMapping::FRigMapper::SetDirectValue

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapper.h, строка 88 · prototype

```
UE_API bool FacialRigMapping::FRigMapper::SetDirectValue(int32 Index,double Value)
```

[Разбор связанной реализации](symbols-0215.md#sym-214415)

<a id="sym-214562"></a>

## FacialRigMapping::FRigMapper::SetDirectValue

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapper.h, строка 89 · prototype

```
UE_API bool FacialRigMapping::FRigMapper::SetDirectValue(const FName & InputName,double Value)
```

[Разбор связанной реализации](symbols-0215.md#sym-214416)

<a id="sym-214563"></a>

## FacialRigMapping::FRigMapper::Reset

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapper.h, строка 90 · prototype

```
UE_API void FacialRigMapping::FRigMapper::Reset()
```

[Разбор связанной реализации](symbols-0215.md#sym-214413)

<a id="sym-214564"></a>

## FacialRigMapping::FRigMapper::IsValid

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapper.h, строка 91 · prototype

```
UE_API bool FacialRigMapping::FRigMapper::IsValid() const
```

[Разбор связанной реализации](symbols-0215.md#sym-214412)

<a id="sym-214565"></a>

## FacialRigMapping::FRigMapper::GetOutputValues

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapper.h, строка 93 · prototype

```
UE_API TMap<FName,double> FacialRigMapping::FRigMapper::GetOutputValues(bool bSkipUnset=false) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214417)

<a id="sym-214566"></a>

## FacialRigMapping::FRigMapper::GetOutputNames

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapper.h, строка 94 · prototype

```
UE_API const TArray<FName> & FacialRigMapping::FRigMapper::GetOutputNames() const
```

[Разбор связанной реализации](symbols-0215.md#sym-214418)

<a id="sym-214567"></a>

## FacialRigMapping::FRigMapper::GetOutputValuesInOrder

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapper.h, строка 95 · prototype

```
UE_API void FacialRigMapping::FRigMapper::GetOutputValuesInOrder(TArray<double> & OutValues) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214419)

<a id="sym-214568"></a>

## FacialRigMapping::FRigMapper::GetOptionalOutputValuesInOrder

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapper.h, строка 96 · prototype

```
UE_API void FacialRigMapping::FRigMapper::GetOptionalOutputValuesInOrder(TArray<TOptional<double>> & OutValues) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214420)

<a id="sym-214569"></a>

## FacialRigMapping::FRigMapper::GetOptionalFloatOutputValuesInOrder

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapper.h, строка 97 · prototype

```
UE_API void FacialRigMapping::FRigMapper::GetOptionalFloatOutputValuesInOrder(TArray<TOptional<float>> & OutValues) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214421)

<a id="sym-214570"></a>

## FacialRigMapping::FRigMapper::SetDirty

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapper.h, строка 99 · prototype

```
UE_API void FacialRigMapping::FRigMapper::SetDirty()
```

[Разбор связанной реализации](symbols-0215.md#sym-214422)

<a id="sym-214571"></a>

## FacialRigMapping::FRigMapper::GetInputNames

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapper.h, строка 101 · prototype

```
UE_API const TArray<FName> & FacialRigMapping::FRigMapper::GetInputNames() const
```

[Разбор связанной реализации](symbols-0215.md#sym-214423)

<a id="sym-214572"></a>

## FacialRigMapping::FInputNode::TryGetValue

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapper.h, строка 118 · function

```
bool FacialRigMapping::FInputNode::TryGetValue(const FNodeCollection & NodeCollection,double & OutValue) const
```

AST · строки 118–126

```
120 Если (CachedValue.IsSet())
122   Записывает в OutValue значение CachedValue.GetValue()
123   Возвращает true
125 Возвращает false
```

<a id="sym-214573"></a>

## FacialRigMapping::FInputNode::SetDirect

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapper.h, строка 128 · function

```
void FacialRigMapping::FInputNode::SetDirect(double Value)
```

Выполняет присваивание CachedValue из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 128–131

```
130 Записывает в CachedValue значение Value
```

<a id="sym-214574"></a>

## FacialRigMapping::FInputNode::Reset

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapper.h, строка 133 · function

```
void FacialRigMapping::FInputNode::Reset()
```

Передаёт управление CachedValue.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 133–136

```
135 Вызывает CachedValue.Reset()
```

<a id="sym-214575"></a>

## FacialRigMapping::TEvalNode::TryGetValue

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapper.h, строка 146 · function

```
bool FacialRigMapping::TEvalNode::TryGetValue(const FNodeCollection & NodeCollection,double & OutValue) const
```

AST · строки 146–167

```
148 Если (bInitialized)
150   Если (!CachedValue.IsSet())
152     Объявляет — double Value;
153     Если (static_cast<const DerivedNode*>(this)->Evaluate(NodeCollection, Value))
155       Записывает в CachedValue значение Value
156       Записывает в OutValue значение Value
157       Возвращает true
160   Иначе
162     Записывает в OutValue значение CachedValue.GetValue()
163     Возвращает true
166 Возвращает false
```

<a id="sym-214576"></a>

## FacialRigMapping::TEvalNode::IsInitialized

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapper.h, строка 169 · function

```
bool FacialRigMapping::TEvalNode::IsInitialized() const
```

AST · строки 169–172

```
171 Возвращает bInitialized
```

<a id="sym-214577"></a>

## FacialRigMapping::TEvalNode::SetDirect

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapper.h, строка 174 · function

```
void FacialRigMapping::TEvalNode::SetDirect(double Value)
```

Выполняет присваивание CachedValue из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 174–177

```
176 Записывает в CachedValue значение Value
```

<a id="sym-214578"></a>

## FacialRigMapping::TEvalNode::Reset

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapper.h, строка 179 · function

```
void FacialRigMapping::TEvalNode::Reset()
```

Передаёт управление CachedValue.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 179–182

```
181 Вызывает CachedValue.Reset()
```

<a id="sym-214579"></a>

## FacialRigMapping::FEvalNodeWeightedSum::Initialize

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapper.h, строка 192 · prototype

```
void FacialRigMapping::FEvalNodeWeightedSum::Initialize(const FRigMapperWsFeature & FeatureDefinition,const TMap<FName,FNodePtr> & Nodes)
```

[Разбор связанной реализации](symbols-0215.md#sym-214430)

<a id="sym-214580"></a>

## FacialRigMapping::FEvalNodeWeightedSum::Evaluate

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapper.h, строка 193 · prototype

```
bool FacialRigMapping::FEvalNodeWeightedSum::Evaluate(const FNodeCollection & NodeCollection,double & OutValue) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214431)

<a id="sym-214581"></a>

## FacialRigMapping::FEvalNodePiecewiseLinear::Initialize

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapper.h, строка 203 · prototype

```
void FacialRigMapping::FEvalNodePiecewiseLinear::Initialize(const FRigMapperSdkFeature & FeatureDefinition,const TMap<FName,FNodePtr> & Nodes)
```

[Разбор связанной реализации](symbols-0215.md#sym-214432)

<a id="sym-214582"></a>

## FacialRigMapping::FEvalNodePiecewiseLinear::Evaluate

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapper.h, строка 204 · prototype

```
bool FacialRigMapping::FEvalNodePiecewiseLinear::Evaluate(const FNodeCollection & NodeCollection,double & OutValue) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214434)

<a id="sym-214583"></a>

## FacialRigMapping::FEvalNodePiecewiseLinear::Evaluate_Static

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapper.h, строка 206 · prototype

```
bool FacialRigMapping::FEvalNodePiecewiseLinear::Evaluate_Static(const double InputValue,TConstArrayView<TPair<double,double>> Keys,double & OutValue)
```

[Разбор связанной реализации](symbols-0215.md#sym-214435)

<a id="sym-214584"></a>

## FacialRigMapping::FEvalNodeMultiply::Initialize

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapper.h, строка 217 · prototype

```
void FacialRigMapping::FEvalNodeMultiply::Initialize(const FRigMapperMultiplyFeature & FeatureDefinition,const TMap<FName,FNodePtr> & Nodes)
```

[Разбор связанной реализации](symbols-0215.md#sym-214436)

<a id="sym-214585"></a>

## FacialRigMapping::FEvalNodeMultiply::Evaluate

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapper.h, строка 218 · prototype

```
bool FacialRigMapping::FEvalNodeMultiply::Evaluate(const FNodeCollection & NodeCollection,double & OutValue) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214437)

<a id="sym-214586"></a>

## FacialRigMapping::FEvalNodeMathOp::Initialize

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapper.h, строка 227 · prototype

```
void FacialRigMapping::FEvalNodeMathOp::Initialize(const FRigMapperMathFeature & FeatureDefinition,const TMap<FName,FNodePtr> & Nodes)
```

[Разбор связанной реализации](symbols-0215.md#sym-214438)

<a id="sym-214587"></a>

## FacialRigMapping::FEvalNodeMathOp::Evaluate

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapper.h, строка 228 · prototype

```
bool FacialRigMapping::FEvalNodeMathOp::Evaluate(const FNodeCollection & NodeCollection,double & OutValue) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214439)

<a id="sym-214588"></a>

## FRigMapperValidationContext::AddWarning

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 81 · function

```
void FRigMapperValidationContext::AddWarning(const FString & Message,int32 DefinitionIndex=INDEX_NONE)
```

Передаёт управление Messages.Add с аргументами { ERigMapperValidationSeverity::Warning, Message, DefinitionIndex }. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает Messages.Add({ ERigMapperValidationSeverity::Warning, Message, DefinitionIndex })
```

<a id="sym-214589"></a>

## FRigMapperValidationContext::AddError

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 86 · function

```
void FRigMapperValidationContext::AddError(const FString & Message,int32 DefinitionIndex=INDEX_NONE)
```

Передаёт управление Messages.Add с аргументами { ERigMapperValidationSeverity::Error, Message, DefinitionIndex }. Сам вызов записан как отдельная инструкция.

AST · строки 86–89

```
88 Вызывает Messages.Add({ ERigMapperValidationSeverity::Error, Message, DefinitionIndex })
```

<a id="sym-214590"></a>

## FRigMapperValidationContext::GetErrorCount

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 91 · function

```
int32 FRigMapperValidationContext::GetErrorCount() const
```

AST · строки 91–99

```
93 Объявляет — int32 Count = 0;
94 Перебор — for (const FRigMapperValidationMessage& Msg : Messages)
96   Если (Msg.Severity == ERigMapperValidationSeverity::Error)
96     Операция — ++Count
98 Возвращает Count
```

<a id="sym-214591"></a>

## FRigMapperValidationContext::GetWarningCount

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 101 · function

```
int32 FRigMapperValidationContext::GetWarningCount() const
```

AST · строки 101–109

```
103 Объявляет — int32 Count = 0;
104 Перебор — for (const FRigMapperValidationMessage& Msg : Messages)
106   Если (Msg.Severity == ERigMapperValidationSeverity::Warning)
106     Операция — ++Count
108 Возвращает Count
```

<a id="sym-214592"></a>

## FRigMapperValidationContext::HasErrors

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 111 · function

```
bool FRigMapperValidationContext::HasErrors() const
```

AST · строки 111–111

```
111 Возвращает GetErrorCount() > 0
```

<a id="sym-214593"></a>

## FRigMapperValidationContext::HasWarnings

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 112 · function

```
bool FRigMapperValidationContext::HasWarnings() const
```

AST · строки 112–112

```
112 Возвращает GetWarningCount() > 0
```

<a id="sym-214594"></a>

## FRigMapperValidationContext::LogAll

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 115 · prototype

```
UE_API void FRigMapperValidationContext::LogAll() const
```

[Разбор связанной реализации](symbols-0215.md#sym-214506)

Комментарий исходника

```
Flush all messages to UE_LOG
```

<a id="sym-214595"></a>

## FRigMapperFeature::~FRigMapperFeature

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 130 · prototype

```
FRigMapperFeature::~FRigMapperFeature()
```

Явное объявление · строки 130–130

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-214596"></a>

## FRigMapperFeature::FRigMapperFeature

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 132 · function

```
FRigMapperFeature::FRigMapperFeature()
```

AST · строки 132–132

```
132 Пустое тело функции.
```

<a id="sym-214597"></a>

## FRigMapperFeature::FRigMapperFeature

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 134 · function

```
FRigMapperFeature::FRigMapperFeature(const FString & InName)
```

AST · строки 134–134

```
134 Инициализирует — : Name(InName)
134 Пустое тело функции.
```

<a id="sym-214598"></a>

## FRigMapperFeature::LoadFromJsonObject

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 136 · function

```
bool FRigMapperFeature::LoadFromJsonObject(const TSharedPtr<FJsonObject> & JsonObject)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 136–136

```
136 Возвращает false
```

<a id="sym-214599"></a>

## FRigMapperFeature::IsValid

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 138 · prototype

```
UE_API bool FRigMapperFeature::IsValid(const TArray<FString> & InputNames,bool bWarn=false,FRigMapperValidationContext * OutContext=nullptr) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214441)

<a id="sym-214600"></a>

## FRigMapperFeature::GetFeatureType

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 140 · function

```
ERigMapperFeatureType FRigMapperFeature::GetFeatureType() const
```

AST · строки 140–140

```
140 Возвращает ERigMapperFeatureType::Input
```

<a id="sym-214601"></a>

## FRigMapperFeature::GetInputs

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 142 · function

```
void FRigMapperFeature::GetInputs(TArray<FString> & OutInputs) const
```

AST · строки 142–142

```
142 Пустое тело функции.
```

<a id="sym-214602"></a>

## FRigMapperFeature::BakeInput

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 144 · function

```
bool FRigMapperFeature::BakeInput(URigMapperLinkedDefinitions * LinkedDefinitions,int32 DefinitionIndex,FBakedInput & OutBakedInput,FRigMapperValidationContext * OutContext=nullptr) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 144–144

```
144 Возвращает false
```

<a id="sym-214603"></a>

## FRigMapperFeature::ContainsInput

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 146 · function

```
bool FRigMapperFeature::ContainsInput(const FString & InInput) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 146–146

```
146 Возвращает false
```

<a id="sym-214604"></a>

## FRigMapperFeature::operator ==

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 148 · function

```
bool FRigMapperFeature::operator ==(const FRigMapperFeature & InOther) const
```

Результат определяет оператор == для левого операнда Name и правого операнда InOther.Name.

AST · строки 148–151

```
150 Возвращает Name == InOther.Name
```

<a id="sym-214605"></a>

## FRigMapperFeature::GetJsonArray

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 154 · prototype

```
UE_API bool FRigMapperFeature::GetJsonArray(TSharedPtr<FJsonObject> JsonObject,TArray<TSharedPtr<FJsonValue>> & OutArray,const FString & Identifier,const FString & OwnerIdentifier="") const
```

[Разбор связанной реализации](symbols-0215.md#sym-214442)

<a id="sym-214606"></a>

## FRigMapperMathInput::operator ==

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 169 · function

```
bool FRigMapperMathInput::operator ==(const FRigMapperMathInput & InOther) const
```

AST · строки 169–173

```
171 Возвращает FMath::IsNearlyEqual(ConstantValue, InOther.ConstantValue, SMALL_NUMBER) && NodeName == InOther.NodeName
```

<a id="sym-214607"></a>

## FRigMapperMathFeature::FRigMapperMathFeature

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 188 · function

```
FRigMapperMathFeature::FRigMapperMathFeature()
```

AST · строки 188–188

```
188 Пустое тело функции.
```

<a id="sym-214608"></a>

## FRigMapperMathFeature::FRigMapperMathFeature

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 189 · function

```
FRigMapperMathFeature::FRigMapperMathFeature(const FString & InName)
```

AST · строки 189–189

```
189 Инициализирует — : FRigMapperFeature(InName)
189 Пустое тело функции.
```

<a id="sym-214609"></a>

## FRigMapperMathFeature::LoadFromJsonObject

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 191 · prototype

```
UE_API bool FRigMapperMathFeature::LoadFromJsonObject(const TSharedPtr<FJsonObject> & JsonObject)
```

[Разбор связанной реализации](symbols-0215.md#sym-214451)

<a id="sym-214610"></a>

## FRigMapperMathFeature::IsValid

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 192 · prototype

```
UE_API bool FRigMapperMathFeature::IsValid(const TArray<FString> & InputNames,bool bWarn=false,FRigMapperValidationContext * OutContext=nullptr) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214452)

<a id="sym-214611"></a>

## FRigMapperMathFeature::GetFeatureType

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 193 · function

```
ERigMapperFeatureType FRigMapperMathFeature::GetFeatureType() const
```

AST · строки 193–193

```
193 Возвращает ERigMapperFeatureType::MathOp
```

<a id="sym-214612"></a>

## FRigMapperMathFeature::GetInputs

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 194 · prototype

```
UE_API void FRigMapperMathFeature::GetInputs(TArray<FString> & OutInputs) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214453)

<a id="sym-214613"></a>

## FRigMapperMathFeature::BakeInput

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 195 · prototype

```
UE_API bool FRigMapperMathFeature::BakeInput(URigMapperLinkedDefinitions * LinkedDefinitions,int32 DefinitionIndex,FBakedInput & OutBakedInput,FRigMapperValidationContext * OutContext=nullptr) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214454)

<a id="sym-214614"></a>

## FRigMapperMathFeature::ContainsInput

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 196 · prototype

```
UE_API bool FRigMapperMathFeature::ContainsInput(const FString & InInput) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214455)

<a id="sym-214615"></a>

## FRigMapperMathFeature::GetMinInputCount

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 198 · function

```
int32 FRigMapperMathFeature::GetMinInputCount(ERigMapperMathOperation Op)
```

AST · строки 198–221

```
200 Выбор ветви — switch (Op)
202   Ветка ERigMapperMathOperation::Abs
203   Ветка ERigMapperMathOperation::Negate
204   Ветка ERigMapperMathOperation::Floor
205   Ветка ERigMapperMathOperation::Ceil
206   Ветка ERigMapperMathOperation::Round
207     Возвращает 1
208   Ветка ERigMapperMathOperation::Min
209   Ветка ERigMapperMathOperation::Max
210   Ветка ERigMapperMathOperation::Average
211   Ветка ERigMapperMathOperation::Divide
212   Ветка ERigMapperMathOperation::Multiply
213   Ветка ERigMapperMathOperation::Sum
214     Возвращает 2
215   Ветка ERigMapperMathOperation::Clamp
216   Ветка ERigMapperMathOperation::Lerp
217     Возвращает 3
218   Ветка default
219     Возвращает 1
```

<a id="sym-214616"></a>

## FRigMapperMathFeature::GetMaxInputCount

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 223 · function

```
int32 FRigMapperMathFeature::GetMaxInputCount(ERigMapperMathOperation Op)
```

AST · строки 223–246

```
225 Выбор ветви — switch (Op)
227   Ветка ERigMapperMathOperation::Abs
228   Ветка ERigMapperMathOperation::Negate
229   Ветка ERigMapperMathOperation::Floor
230   Ветка ERigMapperMathOperation::Ceil
231   Ветка ERigMapperMathOperation::Round
232     Возвращает 1
233   Ветка ERigMapperMathOperation::Clamp
234   Ветка ERigMapperMathOperation::Lerp
235     Возвращает 3
236   Ветка ERigMapperMathOperation::Min
237   Ветка ERigMapperMathOperation::Max
238   Ветка ERigMapperMathOperation::Average
239   Ветка ERigMapperMathOperation::Divide
240   Ветка ERigMapperMathOperation::Multiply
241   Ветка ERigMapperMathOperation::Sum
242     Возвращает INT32_MAX
243   Ветка default
244     Возвращает INT32_MAX
```

<a id="sym-214617"></a>

## FRigMapperMathFeature::operator ==

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 248 · function

```
bool FRigMapperMathFeature::operator ==(const FRigMapperMathFeature & InOther) const
```

AST · строки 248–268

```
250 Если (Operation != InOther.Operation)
252   Возвращает false
254 Если (Inputs.Num() != InOther.Inputs.Num())
256   Возвращает false
259 Цикл — for (int32 i = 0; i < Inputs.Num(); ++i)
261   Если (Inputs[i] != InOther.Inputs[i])
263     Возвращает false
267 Возвращает FRigMapperFeature::operator==(InOther)
```

<a id="sym-214618"></a>

## FRigMapperMultiplyFeature::FRigMapperMultiplyFeature

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 281 · function

```
FRigMapperMultiplyFeature::FRigMapperMultiplyFeature()
```

AST · строки 281–281

```
281 Пустое тело функции.
```

<a id="sym-214619"></a>

## FRigMapperMultiplyFeature::FRigMapperMultiplyFeature

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 283 · function

```
FRigMapperMultiplyFeature::FRigMapperMultiplyFeature(const FString & InName)
```

AST · строки 283–283

```
283 Инициализирует — : FRigMapperFeature(InName)
283 Пустое тело функции.
```

<a id="sym-214620"></a>

## FRigMapperMultiplyFeature::LoadFromJsonObject

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 285 · prototype

```
UE_API bool FRigMapperMultiplyFeature::LoadFromJsonObject(const TSharedPtr<FJsonObject> & JsonObject)
```

[Разбор связанной реализации](symbols-0215.md#sym-214443)

<a id="sym-214621"></a>

## FRigMapperMultiplyFeature::IsValid

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 287 · prototype

```
UE_API bool FRigMapperMultiplyFeature::IsValid(const TArray<FString> & InputNames,bool bWarn=false,FRigMapperValidationContext * OutContext=nullptr) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214444)

<a id="sym-214622"></a>

## FRigMapperMultiplyFeature::GetFeatureType

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 289 · function

```
ERigMapperFeatureType FRigMapperMultiplyFeature::GetFeatureType() const
```

AST · строки 289–289

```
289 Возвращает ERigMapperFeatureType::Multiply
```

<a id="sym-214623"></a>

## FRigMapperMultiplyFeature::GetInputs

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 291 · function

```
UE_API void FRigMapperMultiplyFeature::GetInputs(TArray<FString> & OutInputs) const
```

Выполняет присваивание OutInputs из Inputs. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 291–291

```
291 Записывает в OutInputs значение Inputs
```

<a id="sym-214624"></a>

## FRigMapperMultiplyFeature::BakeInput

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 293 · prototype

```
UE_API bool FRigMapperMultiplyFeature::BakeInput(URigMapperLinkedDefinitions * LinkedDefinitions,int32 DefinitionIndex,FBakedInput & OutBakedInput,FRigMapperValidationContext * OutContext=nullptr) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214490)

<a id="sym-214625"></a>

## FRigMapperMultiplyFeature::ContainsInput

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 295 · prototype

```
UE_API bool FRigMapperMultiplyFeature::ContainsInput(const FString & InInput) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214491)

<a id="sym-214626"></a>

## FRigMapperMultiplyFeature::operator ==

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 297 · function

```
bool FRigMapperMultiplyFeature::operator ==(const FRigMapperMultiplyFeature & InOther) const
```

AST · строки 297–300

```
299 Возвращает FRigMapperFeature::operator==(InOther) && Inputs == InOther.Inputs
```

<a id="sym-214627"></a>

## FRigMapperFeatureRange::operator ==

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 321 · function

```
bool FRigMapperFeatureRange::operator ==(const FRigMapperFeatureRange & InOther) const
```

AST · строки 321–325

```
323 Возвращает bHasLowerBound == InOther.bHasLowerBound && FMath::IsNearlyEqual(LowerBound, InOther.LowerBound, SMALL_NUMBER) && bHasUpperBound == InOther.bHasUpperBound && FMath::IsNearlyEqual(UpperBound, InOther.UpperBound, SMALL_NUMBER)
```

<a id="sym-214628"></a>

## FRigMapperWsFeature::FRigMapperWsFeature

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 341 · function

```
FRigMapperWsFeature::FRigMapperWsFeature()
```

AST · строки 341–341

```
341 Пустое тело функции.
```

<a id="sym-214629"></a>

## FRigMapperWsFeature::FRigMapperWsFeature

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 343 · function

```
FRigMapperWsFeature::FRigMapperWsFeature(const FString & InName)
```

AST · строки 343–343

```
343 Инициализирует — : FRigMapperFeature(InName)
343 Пустое тело функции.
```

<a id="sym-214630"></a>

## FRigMapperWsFeature::LoadFromJsonObject

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 345 · prototype

```
UE_API bool FRigMapperWsFeature::LoadFromJsonObject(const TSharedPtr<FJsonObject> & JsonObject)
```

[Разбор связанной реализации](symbols-0215.md#sym-214445)

<a id="sym-214631"></a>

## FRigMapperWsFeature::IsValid

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 347 · prototype

```
UE_API bool FRigMapperWsFeature::IsValid(const TArray<FString> & InputNames,bool bWarn=false,FRigMapperValidationContext * OutContext=nullptr) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214446)

<a id="sym-214632"></a>

## FRigMapperWsFeature::GetFeatureType

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 349 · function

```
ERigMapperFeatureType FRigMapperWsFeature::GetFeatureType() const
```

AST · строки 349–349

```
349 Возвращает ERigMapperFeatureType::WeightedSum
```

<a id="sym-214633"></a>

## FRigMapperWsFeature::GetInputs

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 351 · prototype

```
UE_API void FRigMapperWsFeature::GetInputs(TArray<FString> & OutInputs) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214447)

<a id="sym-214634"></a>

## FRigMapperWsFeature::BakeInput

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 353 · prototype

```
UE_API bool FRigMapperWsFeature::BakeInput(URigMapperLinkedDefinitions * LinkedDefinitions,int32 DefinitionIndex,FBakedInput & OutBakedInput,FRigMapperValidationContext * OutContext=nullptr) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214492)

<a id="sym-214635"></a>

## FRigMapperWsFeature::ContainsInput

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 355 · prototype

```
UE_API bool FRigMapperWsFeature::ContainsInput(const FString & InInput) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214493)

<a id="sym-214636"></a>

## FRigMapperWsFeature::operator ==

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 357 · function

```
bool FRigMapperWsFeature::operator ==(const FRigMapperWsFeature & InOther) const
```

AST · строки 357–374

```
359 Если (Inputs.Num() != InOther.Inputs.Num())
361   Возвращает false
364 Перебор — for (const TPair<FString, double>& Pair : Inputs)
366   Объявляет — const double* OtherValue = InOther.Inputs.Find(Pair.Key);
367   Если (OtherValue == nullptr || !FMath::IsNearlyEqual(Pair.Value, *OtherValue, SMALL_NUMBER))
369     Возвращает false
373 Возвращает FRigMapperFeature::operator==(InOther) && Range == InOther.Range
```

<a id="sym-214637"></a>

## FRigMapperSdkKey::operator ==

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 389 · function

```
bool FRigMapperSdkKey::operator ==(const FRigMapperSdkKey & InOther) const
```

AST · строки 389–392

```
391 Возвращает FMath::IsNearlyEqual(In, InOther.In, SMALL_NUMBER) && FMath::IsNearlyEqual(Out, InOther.Out, SMALL_NUMBER)
```

<a id="sym-214638"></a>

## FRigMapperSdkFeature::FRigMapperSdkFeature

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 408 · function

```
FRigMapperSdkFeature::FRigMapperSdkFeature()
```

AST · строки 408–408

```
408 Пустое тело функции.
```

<a id="sym-214639"></a>

## FRigMapperSdkFeature::FRigMapperSdkFeature

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 410 · function

```
FRigMapperSdkFeature::FRigMapperSdkFeature(const FString & InName)
```

AST · строки 410–410

```
410 Инициализирует — : FRigMapperFeature(InName)
410 Пустое тело функции.
```

<a id="sym-214640"></a>

## FRigMapperSdkFeature::LoadFromJsonObject

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 412 · prototype

```
UE_API bool FRigMapperSdkFeature::LoadFromJsonObject(const TSharedPtr<FJsonObject> & JsonObject)
```

[Разбор связанной реализации](symbols-0215.md#sym-214448)

<a id="sym-214641"></a>

## FRigMapperSdkFeature::IsValid

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 414 · prototype

```
UE_API bool FRigMapperSdkFeature::IsValid(const TArray<FString> & InputNames,bool bWarn=false,FRigMapperValidationContext * OutContext=nullptr) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214450)

<a id="sym-214642"></a>

## FRigMapperSdkFeature::GetFeatureType

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 416 · function

```
ERigMapperFeatureType FRigMapperSdkFeature::GetFeatureType() const
```

AST · строки 416–416

```
416 Возвращает ERigMapperFeatureType::SDK
```

<a id="sym-214643"></a>

## FRigMapperSdkFeature::GetInputs

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 418 · function

```
void FRigMapperSdkFeature::GetInputs(TArray<FString> & OutInputs) const
```

AST · строки 418–418

```
418 Записывает в OutInputs значение { Input }
```

<a id="sym-214644"></a>

## FRigMapperSdkFeature::BakeInput

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 420 · prototype

```
UE_API bool FRigMapperSdkFeature::BakeInput(URigMapperLinkedDefinitions * LinkedDefinitions,int32 DefinitionIndex,FBakedInput & OutBakedInput,FRigMapperValidationContext * OutContext=nullptr) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214494)

<a id="sym-214645"></a>

## FRigMapperSdkFeature::ContainsInput

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 422 · function

```
UE_API bool FRigMapperSdkFeature::ContainsInput(const FString & InInput) const
```

Результат определяет оператор == для левого операнда Input и правого операнда InInput.

AST · строки 422–422

```
422 Возвращает Input == InInput
```

<a id="sym-214646"></a>

## FRigMapperSdkFeature::BakeKeys

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 424 · prototype

```
UE_API bool FRigMapperSdkFeature::BakeKeys(const FRigMapperSdkFeature & InSdk,const FRigMapperSdkFeature & OutSdk,TArray<FRigMapperSdkKey> & BakedKeys)
```

[Разбор связанной реализации](symbols-0215.md#sym-214495)

<a id="sym-214647"></a>

## FRigMapperSdkFeature::operator ==

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 426 · function

```
bool FRigMapperSdkFeature::operator ==(const FRigMapperSdkFeature & InOther) const
```

AST · строки 426–429

```
428 Возвращает FRigMapperFeature::operator==(InOther) && Input == InOther.Input && Keys == InOther.Keys
```

<a id="sym-214648"></a>

## FRigMapperFeatureDefinitions::AddFromJsonObject

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 450 · prototype

```
UE_API bool FRigMapperFeatureDefinitions::AddFromJsonObject(const FString & FeatureName,const TSharedPtr<FJsonObject> & JsonObject)
```

[Разбор связанной реализации](symbols-0215.md#sym-214457)

<a id="sym-214649"></a>

## FRigMapperFeatureDefinitions::GetFeatureNames

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 452 · prototype

```
UE_API bool FRigMapperFeatureDefinitions::GetFeatureNames(TArray<FString> & OutFeatureNames) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214458)

<a id="sym-214650"></a>

## FRigMapperFeatureDefinitions::IsValid

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 454 · prototype

```
UE_API bool FRigMapperFeatureDefinitions::IsValid(const TArray<FString> & InputNames,bool bWarn=false,FRigMapperValidationContext * OutContext=nullptr) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214459)

<a id="sym-214651"></a>

## FRigMapperFeatureDefinitions::Empty

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 456 · prototype

```
UE_API void FRigMapperFeatureDefinitions::Empty()
```

[Разбор связанной реализации](symbols-0215.md#sym-214460)

<a id="sym-214652"></a>

## FRigMapperFeatureDefinitions::Find

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 458 · prototype

```
UE_API FRigMapperFeature * FRigMapperFeatureDefinitions::Find(const FString & FeatureName,ERigMapperFeatureType & OutFeatureType)
```

[Разбор связанной реализации](symbols-0215.md#sym-214461)

<a id="sym-214653"></a>

## FRigMapperFeatureDefinitions::operator ==

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 460 · function

```
bool FRigMapperFeatureDefinitions::operator ==(const FRigMapperFeatureDefinitions & InOther) const
```

AST · строки 460–463

```
462 Возвращает Multiply == InOther.Multiply && WeightedSums == InOther.WeightedSums && SDKs == InOther.SDKs && MathOps == InOther.MathOps
```

<a id="sym-214654"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 467 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnRigMapperDefinitionCreated)
```

Явное объявление · строки 467–467

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRigMapperDefinitionCreated). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-214655"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 468 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnRigMapperDefinitionUpdated)
```

Явное объявление · строки 468–468

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRigMapperDefinitionUpdated). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-214656"></a>

## URigMapperDefinition::LoadFromJsonFile

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 508 · prototype

```
UE_API bool URigMapperDefinition::LoadFromJsonFile(const FFilePath & JsonFilePath)
```

[Разбор связанной реализации](symbols-0215.md#sym-214466)

<a id="sym-214657"></a>

## URigMapperDefinition::LoadFromJsonString

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 511 · prototype

```
UE_API bool URigMapperDefinition::LoadFromJsonString(const FString & JsonString)
```

[Разбор связанной реализации](symbols-0215.md#sym-214468)

<a id="sym-214658"></a>

## URigMapperDefinition::ExportAsJsonString

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 514 · prototype

```
UE_API bool URigMapperDefinition::ExportAsJsonString(FString & OutJsonString) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214475)

<a id="sym-214659"></a>

## URigMapperDefinition::ExportAsJsonFile

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 517 · prototype

```
UE_API bool URigMapperDefinition::ExportAsJsonFile(const FFilePath & JsonFilePath) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214476)

<a id="sym-214660"></a>

## URigMapperDefinition::LoadInputsFromSkeletalMesh

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 520 · prototype

```
UE_API bool URigMapperDefinition::LoadInputsFromSkeletalMesh(const TArray<FName> & InNewInputCurves)
```

[Разбор связанной реализации](symbols-0215.md#sym-214477)

<a id="sym-214661"></a>

## URigMapperDefinition::LoadOutputsFromSkeletalMesh

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 523 · prototype

```
UE_API bool URigMapperDefinition::LoadOutputsFromSkeletalMesh(const TArray<FName> & InNewOutputCurves)
```

[Разбор связанной реализации](symbols-0215.md#sym-214478)

<a id="sym-214662"></a>

## URigMapperDefinition::Empty

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 526 · prototype

```
UE_API void URigMapperDefinition::Empty()
```

[Разбор связанной реализации](symbols-0215.md#sym-214467)

<a id="sym-214663"></a>

## URigMapperDefinition::IsDefinitionValid

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 529 · prototype

```
UE_API bool URigMapperDefinition::IsDefinitionValid(bool bWarn=false,bool bForce=false) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214480)

<a id="sym-214664"></a>

## URigMapperDefinition::IsDefinitionValid

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 530 · prototype

```
UE_API bool URigMapperDefinition::IsDefinitionValid(FRigMapperValidationContext * OutContext,bool bWarn=false,bool bForce=false) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214481)

<a id="sym-214665"></a>

## URigMapperDefinition::Validate

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 533 · prototype

```
UE_API bool URigMapperDefinition::Validate()
```

[Разбор связанной реализации](symbols-0215.md#sym-214482)

<a id="sym-214666"></a>

## URigMapperDefinition::Validate

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 534 · prototype

```
UE_API bool URigMapperDefinition::Validate(FRigMapperValidationContext * OutContext)
```

[Разбор связанной реализации](symbols-0215.md#sym-214483)

<a id="sym-214667"></a>

## URigMapperDefinition::LogAll

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 535 · prototype

```
UE_API void URigMapperDefinition::LogAll(const FRigMapperValidationContext & InContext) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214484)

<a id="sym-214668"></a>

## URigMapperDefinition::WasDefinitionValidated

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 538 · prototype

```
UE_API bool URigMapperDefinition::WasDefinitionValidated() const
```

[Разбор связанной реализации](symbols-0215.md#sym-214479)

<a id="sym-214669"></a>

## URigMapperDefinition::LoadInputsFromJsonObject

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 541 · prototype

```
bool URigMapperDefinition::LoadInputsFromJsonObject(const TSharedPtr<FJsonObject> & JsonObject)
```

[Разбор связанной реализации](symbols-0215.md#sym-214469)

<a id="sym-214670"></a>

## URigMapperDefinition::LoadFeaturesFromJsonObject

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 542 · prototype

```
bool URigMapperDefinition::LoadFeaturesFromJsonObject(const TSharedPtr<FJsonObject> & JsonObject,TArray<FString> & FeatureNames)
```

[Разбор связанной реализации](symbols-0215.md#sym-214472)

<a id="sym-214671"></a>

## URigMapperDefinition::LoadOutputsFromJsonObject

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 543 · prototype

```
bool URigMapperDefinition::LoadOutputsFromJsonObject(const TSharedPtr<FJsonObject> & JsonObject,const TArray<FString> & FeatureNames)
```

[Разбор связанной реализации](symbols-0215.md#sym-214473)

<a id="sym-214672"></a>

## URigMapperDefinition::LoadNullOutputsFromJsonObject

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 544 · prototype

```
bool URigMapperDefinition::LoadNullOutputsFromJsonObject(const TSharedPtr<FJsonObject> & JsonObject)
```

[Разбор связанной реализации](symbols-0215.md#sym-214470)

<a id="sym-214673"></a>

## URigMapperDefinition::SetDefinitionValid

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 545 · prototype

```
void URigMapperDefinition::SetDefinitionValid(bool bValid)
```

[Разбор связанной реализации](symbols-0215.md#sym-214471)

<a id="sym-214674"></a>

## URigMapperDefinition::InvalidateCache

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 552 · prototype

```
UE_API void URigMapperDefinition::InvalidateCache()
```

[Разбор связанной реализации](symbols-0215.md#sym-214485)

Комментарий исходника

```
Only clears definition from the cache.
```

<a id="sym-214675"></a>

## URigMapperDefinition::PostEditChangeProperty

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 553 · prototype

```
UE_API void URigMapperDefinition::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0215.md#sym-214486)

<a id="sym-214676"></a>

## URigMapperDefinition::BroadcastDefinitionModified

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 557 · prototype

```
UE_API void URigMapperDefinition::BroadcastDefinitionModified()
```

[Разбор связанной реализации](symbols-0215.md#sym-214487)

Комментарий исходника

```
Similar to PostEditChangeProperty but for Definition editor graph wrapper changes.
```

<a id="sym-214677"></a>

## URigMapperDefinition::IsDataValid

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 560 · prototype

```
UE_API EDataValidationResult URigMapperDefinition::IsDataValid(FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214474)

<a id="sym-214678"></a>

## URigMapperLinkedDefinitions::BakeDefinitions

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 584 · prototype

```
UE_API bool URigMapperLinkedDefinitions::BakeDefinitions()
```

[Разбор связанной реализации](symbols-0215.md#sym-214500)

<a id="sym-214679"></a>

## URigMapperLinkedDefinitions::BakeDefinitions

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 585 · prototype

```
UE_API bool URigMapperLinkedDefinitions::BakeDefinitions(FRigMapperValidationContext * OutContext)
```

[Разбор связанной реализации](symbols-0215.md#sym-214501)

<a id="sym-214680"></a>

## URigMapperLinkedDefinitions::Validate

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 588 · prototype

```
UE_API bool URigMapperLinkedDefinitions::Validate()
```

[Разбор связанной реализации](symbols-0215.md#sym-214502)

<a id="sym-214681"></a>

## URigMapperLinkedDefinitions::Validate

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 589 · prototype

```
UE_API bool URigMapperLinkedDefinitions::Validate(FRigMapperValidationContext * OutContext)
```

[Разбор связанной реализации](symbols-0215.md#sym-214503)

<a id="sym-214682"></a>

## URigMapperLinkedDefinitions::AreLinkedDefinitionsValid

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 592 · prototype

```
UE_API bool URigMapperLinkedDefinitions::AreLinkedDefinitionsValid() const
```

[Разбор связанной реализации](symbols-0215.md#sym-214504)

<a id="sym-214683"></a>

## URigMapperLinkedDefinitions::AreLinkedDefinitionsValid

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 593 · prototype

```
UE_API bool URigMapperLinkedDefinitions::AreLinkedDefinitionsValid(FRigMapperValidationContext * OutContext) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214505)

<a id="sym-214684"></a>

## URigMapperLinkedDefinitions::GetBakedInputRec

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 595 · prototype

```
UE_API bool URigMapperLinkedDefinitions::GetBakedInputRec(const FString & InputName,const int32 DefinitionIndex,FRigMapperFeature::FBakedInput & OutBakedInput,bool & bOutMissingIsNotNullOutput,FRigMapperValidationContext * OutContext)
```

[Разбор связанной реализации](symbols-0215.md#sym-214488)

<a id="sym-214685"></a>

## URigMapperLinkedDefinitions::LogAll

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 596 · prototype

```
UE_API void URigMapperLinkedDefinitions::LogAll(const FRigMapperValidationContext & InContext) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214489)

<a id="sym-214686"></a>

## URigMapperLinkedDefinitions::AddBakedInputFeature

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 599 · prototype

```
bool URigMapperLinkedDefinitions::AddBakedInputFeature(const TSharedPtr<FRigMapperFeature> & Feature) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214497)

<a id="sym-214687"></a>

## URigMapperLinkedDefinitions::AddBakedInputs

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 601 · prototype

```
void URigMapperLinkedDefinitions::AddBakedInputs(const TArray<FRigMapperFeature::FBakedInput> & BakedInputs,const TArray<int32> & BakedOutputIndices,const TArray<TPair<FString,FString>> & PairedOutputs) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214498)

<a id="sym-214688"></a>

## URigMapperLinkedDefinitions::IsDataValid

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperDefinition.h, строка 606 · prototype

```
UE_API EDataValidationResult URigMapperLinkedDefinitions::IsDataValid(FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214499)

<a id="sym-214689"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogRigMapper,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-214690"></a>

## FRigMapperModule::StartupModule

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperModule.h, строка 15 · prototype

```
void FRigMapperModule::StartupModule()
```

[Разбор связанной реализации](symbols-0215.md#sym-214508)

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-214691"></a>

## FRigMapperModule::ShutdownModule

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperModule.h, строка 16 · prototype

```
void FRigMapperModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0215.md#sym-214509)

<a id="sym-214692"></a>

## FRigMapperProcessor::FRigMapperProcessor

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperProcessor.h, строка 33 · prototype

```
FRigMapperProcessor::FRigMapperProcessor()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-214693"></a>

## FRigMapperProcessor::FRigMapperProcessor

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperProcessor.h, строка 34 · prototype

```
UE_API FRigMapperProcessor::FRigMapperProcessor(const TArray<URigMapperDefinition * > & InDefinitions)
```

[Разбор связанной реализации](symbols-0215.md#sym-214515)

<a id="sym-214694"></a>

## FRigMapperProcessor::FRigMapperProcessor

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperProcessor.h, строка 35 · prototype

```
UE_API FRigMapperProcessor::FRigMapperProcessor(URigMapperDefinition * InDefinition)
```

[Разбор связанной реализации](symbols-0215.md#sym-214516)

<a id="sym-214695"></a>

## FRigMapperProcessor::IsValid

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperProcessor.h, строка 38 · prototype

```
UE_API bool FRigMapperProcessor::IsValid() const
```

[Разбор связанной реализации](symbols-0215.md#sym-214517)

Комментарий исходника

```
@returns whether we have at least one rig mapper initialized, and all rig mappers are valid
```

<a id="sym-214696"></a>

## FRigMapperProcessor::GetInputNames

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperProcessor.h, строка 41 · prototype

```
UE_API const TArray<FName> & FRigMapperProcessor::GetInputNames() const
```

[Разбор связанной реализации](symbols-0215.md#sym-214518)

Комментарий исходника

```
@returns the input names expected by the first rig mapper
```

<a id="sym-214697"></a>

## FRigMapperProcessor::GetOutputNames

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperProcessor.h, строка 44 · prototype

```
UE_API const TArray<FName> & FRigMapperProcessor::GetOutputNames() const
```

[Разбор связанной реализации](symbols-0215.md#sym-214519)

Комментарий исходника

```
@returns the output names given by the last rig mapper
```

<a id="sym-214698"></a>

## FRigMapperProcessor::EvaluateFrames

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperProcessor.h, строка 47 · prototype

```
UE_API bool FRigMapperProcessor::EvaluateFrames(const TArray<FName> & CurveNames,const TArray<FPoseValues> & InFrameValues,TArray<FPoseValues> & OutFrameValues)
```

[Разбор связанной реализации](symbols-0215.md#sym-214520)

Комментарий исходника

```
Evaluates a set of frames all at once - retrieve and/or cache curve names using @GetOutputNames for performance
```

<a id="sym-214699"></a>

## FRigMapperProcessor::EvaluateFrames

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperProcessor.h, строка 50 · prototype

```
UE_API bool FRigMapperProcessor::EvaluateFrames(const TArray<FName> & CurveNames,const TArray<FPoseValues> & InFrameValues,TArray<FName> & OutCurveNames,TArray<FPoseValues> & OutFrameValues)
```

[Разбор связанной реализации](symbols-0215.md#sym-214521)

Комментарий исходника

```
Evaluates a set of frames all at once
```

<a id="sym-214700"></a>

## FRigMapperProcessor::EvaluateFrames_Interp

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperProcessor.h, строка 53 · prototype

```
UE_API bool FRigMapperProcessor::EvaluateFrames_Interp(const TArray<FName> & CurveNames,const TArray<FPoseValues> & InFrameValues,TArray<FPoseValues> & OutFrameValues,const TArray<FFrameTime> & FrameTimes)
```

[Разбор связанной реализации](symbols-0215.md#sym-214522)

Комментарий исходника

```
Evaluates a set of frames all at once, interpolating between them using the given frame times
```

<a id="sym-214701"></a>

## FRigMapperProcessor::EvaluateFrame

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperProcessor.h, строка 56 · prototype

```
UE_API bool FRigMapperProcessor::EvaluateFrame(const TArray<FName> & CurveNames,const FPoseValues & InCurveValues,FPoseValues & OutCurveValues)
```

[Разбор связанной реализации](symbols-0215.md#sym-214523)

Комментарий исходника

```
Evaluates a single frame - retrieve and/or cache curve names using @GetOutputNames for performance
```

<a id="sym-214702"></a>

## FRigMapperProcessor::EvaluateFrame

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperProcessor.h, строка 59 · prototype

```
UE_API bool FRigMapperProcessor::EvaluateFrame(const TArray<FName> & CurveNames,const FPoseValues & InCurveValues,TArray<FName> & OutCurveNames,FPoseValues & OutCurveValues)
```

[Разбор связанной реализации](symbols-0215.md#sym-214524)

Комментарий исходника

```
Evaluates a single frame
```

<a id="sym-214703"></a>

## FRigMapperProcessor::EvaluateFrame_Internal

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperProcessor.h, строка 63 · prototype

```
UE_API bool FRigMapperProcessor::EvaluateFrame_Internal(const TArray<FName> & CurveNames,const FPoseValues & InCurveValues,FPoseValues & OutCurveValues,int32 RigIndex)
```

[Разбор связанной реализации](symbols-0215.md#sym-214525)

Комментарий исходника

```
Evaluates a single frame for a single rig mapper
```

<a id="sym-214704"></a>

## FRigMapperDefinitionsSingleton::Get

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperProcessor.h, строка 81 · prototype

```
FRigMapperDefinitionsSingleton & FRigMapperDefinitionsSingleton::Get()
```

[Разбор связанной реализации](symbols-0215.md#sym-214512)

<a id="sym-214705"></a>

## FRigMapperDefinitionsSingleton::GetRigMapper

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperProcessor.h, строка 82 · prototype

```
bool FRigMapperDefinitionsSingleton::GetRigMapper(const TObjectPtr<const URigMapperDefinition> & InDefinition,FacialRigMapping::FRigMapper & OutRigMapper)
```

[Разбор связанной реализации](symbols-0215.md#sym-214514)

<a id="sym-214706"></a>

## FRigMapperDefinitionsSingleton::ClearFromCache

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperProcessor.h, строка 85 · prototype

```
void FRigMapperDefinitionsSingleton::ClearFromCache(const TObjectPtr<const URigMapperDefinition> & InDefinition)
```

[Разбор связанной реализации](symbols-0215.md#sym-214513)

Комментарий исходника

```
clear rig mapper from the cache if it exists
```

<a id="sym-214707"></a>

## FRigMapperDefinitionsSingleton::FRigMapperDefinitionsSingleton

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperProcessor.h, строка 87 · prototype

```
FRigMapperDefinitionsSingleton::FRigMapperDefinitionsSingleton()
```

Явное объявление · строки 87–87

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-214708"></a>

## FRigMapperDefinitionsSingleton::~FRigMapperDefinitionsSingleton

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperProcessor.h, строка 88 · prototype

```
FRigMapperDefinitionsSingleton::~FRigMapperDefinitionsSingleton()
```

Явное объявление · строки 88–88

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-214709"></a>

## FRigMapperUtils::GenerateUniqueFeatureName

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/Public/RigMapperUtils.h, строка 22 · prototype

```
UE_API FString FRigMapperUtils::GenerateUniqueFeatureName(const TArray<FString> & InExistingNames,FString InDesiredName,ERigMapperFeatureType InFeatureType)
```

[Разбор связанной реализации](symbols-0215.md#sym-214526)

Комментарий исходника

```
Generates a unique name given a base one and a list of existing ones, by appending a type prefix and an index suffix.

@param InExistingNames	List of existing feature names including inputs or outputs, depending on the type.
@param InDesiredName		The desired Name. Note, generates '{type name}:node' if desired name is empty.
@param InFeatureType		Type of the feature being generated to include/replace as a prefix.
@return					Returns the unique name.
```

<a id="sym-214710"></a>

## FRigMapperDeveloperModule::StartupModule

Plugins/Experimental/Animation/RigMapper/Source/RigMapperDeveloper/Private/RigMapperDeveloperModule.cpp, строка 7 · function

```
void FRigMapperDeveloperModule::StartupModule()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-214711"></a>

## FRigMapperDeveloperModule::ShutdownModule

Plugins/Experimental/Animation/RigMapper/Source/RigMapperDeveloper/Private/RigMapperDeveloperModule.cpp, строка 11 · function

```
void FRigMapperDeveloperModule::ShutdownModule()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-214712"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/Animation/RigMapper/Source/RigMapperDeveloper/Private/Tests/RigMapperTests.cpp, строка 15 · function

```
DEFINE_LOG_CATEGORY_STATIC(LogRigMapperTest,Verbose,All)
```

Границы Ctags · строки 15–107

```
20 Объявляет — TArray<URigMapperDefinition*> Definitions;
21 Вызывает Definitions.SetNumUninitialized(2)
24 Объявляет — FRigMapperFeatureDefinitions Features1;
26 Объявляет — TMap<FString, double> Inputs1;
27 Вызывает Inputs1.Add(FString(TEXT("InputVal1")), 0.25f)
28 Вызывает Inputs1.Add(FString(TEXT("InputVal2")), 0.25f)
29 Вызывает Inputs1.Add(FString(TEXT("InputVal3")), 0.5f)
30 Объявляет — FRigMapperWsFeature WSFeature1(FString(TEXT("TestWSFeature1")));
31 Записывает в WSFeature1.Inputs значение Inputs1
32 Объявляет — TMap<FString, double> Inputs2;
33 Вызывает Inputs2.Add(FString(TEXT("InputVal4")), 0.4f)
34 Вызывает Inputs2.Add(FString(TEXT("InputVal5")), 0.6f)
35 Объявляет — FRigMapperWsFeature WSFeature2(FString(TEXT("TestWSFeature2")));
36 Записывает в WSFeature2.Inputs значение Inputs2
37 Вызывает Features1.WeightedSums.Add(WSFeature1)
38 Вызывает Features1.WeightedSums.Add(WSFeature2)
40 Объявляет — FRigMapperMultiplyFeature MultFeature1(FString(TEXT("TestMultFeature1")));
41 Записывает в MultFeature1.Inputs значение { FString(TEXT("InputVal1")), FString(TEXT("InputVal2")) }
42 Объявляет — FRigMapperMultiplyFeature MultFeature2(FString(TEXT("TestMultFeature2")));
43 Записывает в MultFeature2.Inputs значение { FString(TEXT("InputVal2")), FString(TEXT("InputVal3")) }
44 Вызывает Features1.Multiply.Add(MultFeature1)
45 Вызывает Features1.Multiply.Add(MultFeature2)
47 Объявляет — FRigMapperSdkFeature SDKFeature1(FString(TEXT("TestSDKFeature1")));
48 Записывает в SDKFeature1.Input значение { FString(TEXT("InputVal2")) }
49 Записывает в SDKFeature1.Keys значение { { 0, 0 }, { 0.5, 0.6 }, { 1.0, 1.0 } }
50 Объявляет — FRigMapperSdkFeature SDKFeature2(FString(TEXT("TestSDKFeature2")));
51 Записывает в SDKFeature2.Input значение { FString(TEXT("InputVal5")) }
52 Записывает в SDKFeature2.Keys значение { { 0, 0.25 }, { 1, 0.5 } }
53 Вызывает Features1.SDKs.Add(SDKFeature1)
54 Вызывает Features1.SDKs.Add(SDKFeature2)
56 Записывает в Definitions[0] значение NewObject<URigMapperDefinition>((UObject*)GetTransientPackage(), NAME_None, RF_Transient)
57 Если (Definitions[0] != nullptr)
59   Записывает в Definitions[0]->Inputs значение { FString{ TEXT("InputVal1")}, FString{ TEXT("InputVal2")}, FString{ TEXT("InputVal3")}, FString{ TEXT("InputVal4")}, FString{ TEXT("InputVal5")} }
60   Записывает в Definitions[0]->Features значение Features1
61   Объявляет — TMap<FString, FString> Outputs;
62   Вызывает Outputs.Add(FString(TEXT("OutputVal1")), FString(TEXT("TestWSFeature1")))
63   Вызывает Outputs.Add(FString(TEXT("OutputVal2")), FString(TEXT("TestWSFeature2")))
64   Вызывает Outputs.Add(FString(TEXT("OutputVal3")), FString(TEXT("TestMultFeature1")))
65   Вызывает Outputs.Add(FString(TEXT("OutputVal4")), FString(TEXT("TestMultFeature2")))
66   Вызывает Outputs.Add(FString(TEXT("OutputVal5")), FString(TEXT("TestSDKFeature1")))
67   Вызывает Outputs.Add(FString(TEXT("OutputVal6")), FString(TEXT("TestSDKFeature2")))
68   Записывает в Definitions[0]->Outputs значение Outputs
69   Записывает в Definitions[0]->NullOutputs значение { FString{ TEXT("OutputVal7")}, FString{ TEXT("OutputVal8")} }
73 Объявляет — FRigMapperFeatureDefinitions Features2;
75 Объявляет — TMap<FString, double> Inputs3;
76 Вызывает Inputs3.Add(FString(TEXT("OutputVal1")), 0.2f)
77 Вызывает Inputs3.Add(FString(TEXT("OutputVal2")), 0.7f)
78 Вызывает Inputs3.Add(FString(TEXT("OutputVal3")), 0.1f)
79 Объявляет — FRigMapperWsFeature WSFeature3(FString(TEXT("TestWSFeature3")));
80 Записывает в WSFeature3.Inputs значение Inputs3
81 Вызывает Features2.WeightedSums.Add(WSFeature3)
83 Объявляет — FRigMapperMultiplyFeature MultFeature3(FString(TEXT("TestMultFeature3")));
84 Записывает в MultFeature3.Inputs значение { FString(TEXT("OutputVal4")), FString(TEXT("OutputVal5")) }
85 Вызывает Features2.Multiply.Add(MultFeature3)
87 Объявляет — FRigMapperSdkFeature SDKFeature3(FString(TEXT("TestSDKFeature3")));
88 Записывает в SDKFeature3.Input значение { FString(TEXT("OutputVal6")) }
89 Записывает в SDKFeature3.Keys значение { { 0, 0 }, { 1.0, 0.8 } }
90 Вызывает Features2.SDKs.Add(SDKFeature3)
92 Записывает в Definitions[1] значение NewObject<URigMapperDefinition>((UObject*)GetTransientPackage(), NAME_None, RF_Transient)
93 Если (Definitions[1] != nullptr)
95   Записывает в Definitions[1]->Inputs значение { FString{ TEXT("OutputVal1")}, FString{ TEXT("OutputVal2")}, FString{ TEXT("OutputVal3")}, FString{ TEXT("OutputVal4")}, FString{ TEXT("OutputVal5")}, FString{ TEXT("OutputVal6")} }
97   Записывает в Definitions[1]->Features значение Features2
98   Объявляет — TMap<FString, FString> Outputs;
99   Вызывает Outputs.Add(FString(TEXT("OutputVal9")), FString(TEXT("TestWSFeature3")))
100   Вызывает Outputs.Add(FString(TEXT("OutputVal10")), FString(TEXT("TestMultFeature3")))
101   Вызывает Outputs.Add(FString(TEXT("OutputVal11")), FString(TEXT("TestSDKFeature3")))
102   Записывает в Definitions[1]->Outputs значение Outputs
103   Записывает в Definitions[1]->NullOutputs значение { }
106 Возвращает Definitions
```

<a id="sym-214713"></a>

## CreateValidRigMapperDefinitions2

Plugins/Experimental/Animation/RigMapper/Source/RigMapperDeveloper/Private/Tests/RigMapperTests.cpp, строка 109 · function

```
TArray<URigMapperDefinition * > CreateValidRigMapperDefinitions2()
```

AST · строки 109–123

```
111 Объявляет — TArray<URigMapperDefinition*> Definitions = CreateValidRigMapperDefinitions1();
114 Записывает в Definitions[1]->Inputs значение { FString{ TEXT("OutputVal1")}, FString{ TEXT("OutputVal2")}, FString{ TEXT("OutputVal3") }, FString{ TEXT("OutputVal8")}, // OutputVal8 is a Null Output from the previous stage FString{ TEXT("OutputVal4")}, FString{ TEXT("OutputVal5")}, FString{ TEXT("OutputVal6")} }
116 Объявляет — TMap<FString, double> Inputs;
117 Вызывает Inputs.Add(FString(TEXT("OutputVal1")), 0.2f)
118 Вызывает Inputs.Add(FString(TEXT("OutputVal2")), 0.7f)
119 Вызывает Inputs.Add(FString(TEXT("OutputVal8")), 0.1f)
120 Записывает в Definitions[1]->Features.WeightedSums[0].Inputs значение Inputs
122 Возвращает Definitions
```

<a id="sym-214714"></a>

## CreateInvalidRigMapperDefinitions1

Plugins/Experimental/Animation/RigMapper/Source/RigMapperDeveloper/Private/Tests/RigMapperTests.cpp, строка 125 · function

```
TArray<URigMapperDefinition * > CreateInvalidRigMapperDefinitions1()
```

AST · строки 125–133

```
127 Объявляет — TArray<URigMapperDefinition*> Definitions = CreateValidRigMapperDefinitions2();
130 Записывает в Definitions[0]->NullOutputs значение {}
132 Возвращает Definitions
```

<a id="sym-214715"></a>

## CreateInvalidRigMapperDefinitions2

Plugins/Experimental/Animation/RigMapper/Source/RigMapperDeveloper/Private/Tests/RigMapperTests.cpp, строка 135 · function

```
TArray<URigMapperDefinition * > CreateInvalidRigMapperDefinitions2()
```

AST · строки 135–146

```
137 Объявляет — TArray<URigMapperDefinition*> Definitions = CreateValidRigMapperDefinitions1();
140 Записывает в Definitions[0]->Inputs значение { FString{ TEXT("InputVal1")}, FString{ TEXT("InputVal2")}, FString{ TEXT("InputVal3")}, FString{ TEXT("InputVal4")}}
143 Записывает в Definitions[1]->NullOutputs значение { FString{ TEXT("OutputVal11")} }
145 Возвращает Definitions
```

<a id="sym-214716"></a>

## FRigMapperDefinitionTest::RunTest

Plugins/Experimental/Animation/RigMapper/Source/RigMapperDeveloper/Private/Tests/RigMapperTests.cpp, строка 153 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FRigMapperDefinitionTest,"RigMapper.RigMapperDefinition",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FRigMapperDefinitionTest::RunTest(const FString & InParameters)
```

AST с фрагментами · строки 153–344

```
155 Вызывает UE_LOGF(LogRigMapperTest, Log, "Starting RigMapperDefinitionsTest1: No errors or warnings expected")
157 Объявляет — TArray<URigMapperDefinition*> Definitions = CreateValidRigMapperDefinitions1();
158 Объявляет — URigMapperDefinition* RigMapperDefinition1 = Definitions[0];
160 Если (!RigMapperDefinition1)
162   Вызывает UE_LOGF(LogRigMapperTest, Error, "Failed to create RigMapperDefinition1 asset")
163   Возвращает false
166 Вызывает UE_LOGF(LogRigMapperTest, Log, "Checking validity")
169 Если (!RigMapperDefinition1->IsDefinitionValid())
171   Вызывает UE_LOGF(LogRigMapperTest, Error, "RigMapperDefinition1 should be valid")
172   Возвращает false
175 Вызывает UE_LOGF(LogRigMapperTest, Log, "Checking validation")
178 Если (!RigMapperDefinition1->Validate())
180   Вызывает UE_LOGF(LogRigMapperTest, Error, "RigMapperDefinition1 should be valid")
181   Возвращает false
184 Вызывает UE_LOGF(LogRigMapperTest, Log, "Checking Json Export")
187 Объявляет — FString JsonString1;
188 Объявляет — bool bExported = RigMapperDefinition1->ExportAsJsonString(JsonString1);
189 Если (!bExported)
191   Вызывает UE_LOGF(LogRigMapperTest, Error, "Failed to export RigMapperDefinition1 asset as a Json String")
192   Возвращает false
195 Вызывает UE_LOGF(LogRigMapperTest, Log, "Checking Json import from previous export")
198 Объявляет — URigMapperDefinition* RigMapperDefinition2 = NewObject<URigMapperDefinition>((UObject*)GetTransientPackage(), NAME_None, RF_Transient);
199 Объявляет — bool bImported = RigMapperDefinition2->LoadFromJsonString(JsonString1);
200 Если (!bImported)
202   Вызывает UE_LOGF(LogRigMapperTest, Error, "Failed to import RigMapperDefinition asset from a Json String")
203   Возвращает false
206 Вызывает UE_LOGF(LogRigMapperTest, Log, "Checking Json export from previous import")
208 Объявляет — FString JsonString2;
209 Записывает в bExported значение RigMapperDefinition2->ExportAsJsonString(JsonString2)
210 Если (!bExported)
212   Вызывает UE_LOGF(LogRigMapperTest, Error, "Failed to export RigMapperDefinition2 asset as a Json String")
213   Возвращает false
217 Если (JsonString1 != JsonString2)
219   Вызывает UE_LOGF(LogRigMapperTest, Error, "RigMapperDefinition Json export does not give the same result when re-imported")
220   Возвращает false
223 Если (RigMapperDefinition2->Inputs != RigMapperDefinition1->Inputs)
225   Вызывает UE_LOGF(LogRigMapperTest, Error, "RigMapperDefinition Json export does not give the same result when re-imported (Inputs)")
226   Возвращает false
229 Если (RigMapperDefinition2->NullOutputs != RigMapperDefinition1->NullOutputs)
231   Вызывает UE_LOGF(LogRigMapperTest, Error, "RigMapperDefinition Json export does not give the same result when re-imported (NullOutputs)")
232   Возвращает false
235 Объявляет — TArray<FString> OutputsKeys1, OutputsKeys2;
236 Вызывает RigMapperDefinition1->Outputs.GetKeys(OutputsKeys1)
237 Вызывает RigMapperDefinition2->Outputs.GetKeys(OutputsKeys2)
238 Если (OutputsKeys1 != OutputsKeys2)
240   Вызывает UE_LOGF(LogRigMapperTest, Error, "RigMapperDefinition Json export does not give the same result when re-imported (Outputs)")
241   Возвращает false
243 Цикл — for (int32 Key = 0; Key < OutputsKeys1.Num(); ++Key)
245   Если (RigMapperDefinition1->Outputs[OutputsKeys1[Key]] != RigMapperDefinition2->Outputs[OutputsKeys1[Key]])
247     Вызывает UE_LOGF(LogRigMapperTest, Error, "RigMapperDefinition Json export does not give the same result when re-imported (Outputs)")
248     Возвращает false
252 Если (RigMapperDefinition1->Features != RigMapperDefinition2->Features)
254   Вызывает UE_LOGF(LogRigMapperTest, Error, "RigMapperDefinition Json export does not give the same result when re-imported (Features)")
255   Возвращает false
258 Вызывает UE_LOGF(LogRigMapperTest, Log, "Checking Json file export")
261 Объявляет — FString Path = FPaths::ProjectSavedDir() / TEXT("test_export.json");
262 Записывает в bExported значение RigMapperDefinition1->ExportAsJsonFile({ Path })
263 Если (!bExported)
265   Вызывает UE_LOGF(LogRigMapperTest, Error, "Failed to export RigMapperDefinition1 asset as a Json file")
266   Возвращает false
269 Вызывает UE_LOGF(LogRigMapperTest, Log, "Checking Json file export round trip")
271 Объявляет — URigMapperDefinition* RigMapperDefinition3 = NewObject<URigMapperDefinition>((UObject*)GetTransientPackage(), NAME_None, RF_Transient);
272 Записывает в bImported значение RigMapperDefinition3->LoadFromJsonString(JsonString1)
273 Если (!bImported)
275   Вызывает UE_LOGF(LogRigMapperTest, Error, "Failed to import RigMapperDefinition asset from file")
276   Возвращает false
278 Объявляет — FString JsonString3;
279 Записывает в bExported значение RigMapperDefinition3->ExportAsJsonString(JsonString3)
280 Если (!bExported || JsonString3 != JsonString1 )
282   Вызывает UE_LOGF(LogRigMapperTest, Error, "File-based json export / import of RigMapperDefinition did not work")
283   Возвращает false
287 Вызывает RigMapperDefinition2->Empty()
288 Если (!RigMapperDefinition2->Inputs.IsEmpty() || !RigMapperDefinition2->Outputs.IsEmpty() || !RigMapperDefinition2->Features.WeightedSums.IsEmpty() || !RigMapperDefinition2->Features.SDKs.IsEmpty() || !RigMapperDefinition2->Features.Multiply.IsEmpty() || !RigMapperDefinition2->NullOutputs.IsEmpty())
292   Вызывает UE_LOGF(LogRigMapperTest, Error, "RigMapperDefinition expected to be empty and is not")
293   Возвращает false
297 Вызывает UE_LOGF(LogRigMapperTest, Log, "Starting RigMapperDefinitionsTest2: Error(s) and Warning(s) expected")
300 Объявляет — TArray<URigMapperDefinition*> Definitions2 = CreateInvalidRigMapperDefinitions2();
302 Если (Definitions2[0]->IsDefinitionValid())
304   Вызывает UE_LOGF(LogRigMapperTest, Error, "RigMapperDefinition should be invalid")
305   Возвращает false
308 Если (Definitions2[1]->IsDefinitionValid())
310   Вызывает UE_LOGF(LogRigMapperTest, Error, "RigMapperDefinition should be invalid")
311   Возвращает false
314 Объявляет — URigMapperDefinition* DupNameDef = NewObject<URigMapperDefinition>((UObject*)GetTransientPackage(), NAME_None, RF_Transient);
315 Записывает в DupNameDef->Inputs значение { TEXT("In1") }
317 Объявляет — FRigMapperWsFeature WS1(TEXT("DupName"));
318 Вызывает WS1.Inputs.Add(TEXT("In1"), 1.0)
319 Объявляет — FRigMapperMultiplyFeature Mul1(TEXT("DupName"));
320 Записывает в Mul1.Inputs значение { TEXT("In1"), TEXT("In1") }
322 Вызывает DupNameDef->Features.WeightedSums.Add(WS1)
323 Вызывает DupNameDef->Features.Multiply.Add(Mul1)
325 Записывает в DupNameDef->Outputs значение {}
326 Записывает в DupNameDef->NullOutputs значение {}
328 Объявляет — FRigMapperValidationContext DupContext;
329 Объявляет — const bool bIsValid = DupNameDef->IsDefinitionValid(&DupContext, /*bWarn=*/false, /*bForce=*/true);
331 Если (bIsValid)
333   Вызывает UE_LOGF(LogRigMapperTest, Error, "Definition with duplicate feature names should not validate")
334   Возвращает false
337 Если (!DupContext.HasErrors())
339   Вызывает UE_LOGF(LogRigMapperTest, Error, "Duplicate feature names should populate errors in the validation context")
340   Возвращает false
343 Возвращает true
```

<a id="sym-214717"></a>

## MakeIndexMap

Plugins/Experimental/Animation/RigMapper/Source/RigMapperDeveloper/Private/Tests/RigMapperTests.cpp, строка 353 · function

```
FRigMapperIndexMap MakeIndexMap(const TSharedPtr<FacialRigMapping::FRigMapper> & InOutputRig,const TSharedPtr<FacialRigMapping::FRigMapper> & InInputRig)
```

AST · строки 353–368

```
355 Объявляет — const TArray<FName> FromOutputs = InOutputRig->GetOutputNames();
356 Объявляет — const TArray<FName> ToInputs = InInputRig->GetInputNames();
358 Объявляет — FRigMapperIndexMap IndexMapping;
360 Вызывает IndexMapping.Reserve(ToInputs.Num())
362 Перебор — for (const FName& Input : ToInputs)
364   Вызывает IndexMapping.Add(FromOutputs.Find(Input))
367 Возвращает IndexMapping
```

<a id="sym-214718"></a>

## InitializeRigMapping

Plugins/Experimental/Animation/RigMapper/Source/RigMapperDeveloper/Private/Tests/RigMapperTests.cpp, строка 371 · function

```
bool InitializeRigMapping(const TArray<URigMapperDefinition * > & InRigMapperDefinitions,TArray<TSharedPtr<FacialRigMapping::FRigMapper>> & OutRigMappers,TArray<FRigMapperIndexMap> & OutIndexMaps)
```

AST с фрагментами · строки 371–412

```
374 Вызывает OutRigMappers.Empty()
375 Вызывает OutIndexMaps.Empty()
377 Если (InRigMapperDefinitions.IsEmpty())
379   Возвращает false
381 Цикл — for (int32 i = 0; i < InRigMapperDefinitions.Num(); i++)
383   Если (!InRigMapperDefinitions[i])
385     Вызывает UE_LOGF(LogTemp, Error, "Invalid definition at index %d", i)
386     Возвращает false
389 Вызывает OutRigMappers.Empty(InRigMapperDefinitions.Num())
390 Вызывает OutIndexMaps.Empty(InRigMapperDefinitions.Num() - 1)
392 Перебор — for (const URigMapperDefinition* Definition : InRigMapperDefinitions)
394   Объявляет — TSharedPtr<FacialRigMapping::FRigMapper> RigMapper = MakeShared<FacialRigMapping::FRigMapper>();
396   Если (!RigMapper->LoadDefinition(Definition))
398     Вызывает UE_LOGF(LogTemp, Error, "Could not load definition %ls", *Definition->GetPathName())
399     Вызывает OutRigMappers.Empty()
400     Возвращает false
403   Если (OutRigMappers.Num() > 0)
405     Вызывает OutIndexMaps.Add(MakeIndexMap(OutRigMappers.Last(), RigMapper))
408   Вызывает OutRigMappers.Add(RigMapper)
411 Возвращает true
```

<a id="sym-214719"></a>

## EvaluateRigMapping

Plugins/Experimental/Animation/RigMapper/Source/RigMapperDeveloper/Private/Tests/RigMapperTests.cpp, строка 414 · function

```
void EvaluateRigMapping(const TMap<FString,double> & InInputs,const TArray<FRigMapperIndexMap> & InIndexMaps,TArray<TSharedPtr<FacialRigMapping::FRigMapper>> & InOutRigMappers,TMap<FString,double> & OutOutputs)
```

AST с фрагментами · строки 414–470

```
416 Вызывает OutOutputs.Empty()
418 Цикл — for (int32 i = 0; i < InOutRigMappers.Num(); i++)
420   Объявляет — const TSharedPtr<FacialRigMapping::FRigMapper> RigMapper = InOutRigMappers[i];
421   Вызывает RigMapper->SetDirty()
424   Если (i == 0)
427     Объявляет — const TArray<FName>& InputNames = RigMapper->GetInputNames();
428     Цикл — for (int32 n = 0; n < InputNames.Num(); n++)
430       Если (const double* FoundInput = InInputs.Find(InputNames[n].ToString()); FoundInput != nullptr)
432         Вызывает RigMapper->SetDirectValue(n, *FoundInput)
436   Иначе
439     Вызывает check(InIndexMaps.IsValidIndex(i - 1))
440     Объявляет — const FRigMapperIndexMap& IndexMapping = InIndexMaps[i - 1];
443     Объявляет — TArray<double> PrevOutputValuesInOrder;
445     Вызывает InOutRigMappers[i - 1]->GetOutputValuesInOrder(PrevOutputValuesInOrder)
450     Цикл — for (int32 n = 0; n < IndexMapping.Num(); n++)
452       Если (const int32 Index = IndexMapping[n]; Index != INDEX_NONE)
454         Вызывает RigMapper->SetDirectValue(n, PrevOutputValuesInOrder[Index])
462 Если (!InOutRigMappers.IsEmpty())
464   Вызывает OutOutputs.Empty()
465   Перебор — for (const TPair<FName, double> OutputPair : InOutRigMappers.Last()->GetOutputValues())
467     Вызывает OutOutputs.Add(OutputPair.Key.ToString(), OutputPair.Value)
```

<a id="sym-214720"></a>

## FRigMapperTest::RunTest

Plugins/Experimental/Animation/RigMapper/Source/RigMapperDeveloper/Private/Tests/RigMapperTests.cpp, строка 472 · function

```
bool FRigMapperTest::RunTest(const FString & InParameters)
```

AST · строки 472–575

```
474 Объявляет — TArray<URigMapperDefinition*> RigMapperDefinitions;
475 Записывает в RigMapperDefinitions значение CreateValidRigMapperDefinitions1()
476 Если (RigMapperDefinitions.Num() != 2)
478   Вызывает UE_LOGF(LogRigMapperTest, Error, "Failed to create RigMapperDefinition assets")
479   Возвращает false
482 Объявляет — TArray<TSharedPtr<FacialRigMapping::FRigMapper>> RigMappers;
483 Объявляет — TArray<FRigMapperIndexMap> IndexMaps;
485 Объявляет — bool bInitialized = InitializeRigMapping(RigMapperDefinitions, RigMappers, IndexMaps);
486 Если (!bInitialized)
488   Вызывает UE_LOGF(LogRigMapperTest, Error, "Failed to initialize RigMapping")
489   Возвращает false
493 Объявляет — TMap<FString, double> Inputs;
494 Вызывает Inputs.Add(FString(TEXT("InputVal1")), 0.25)
495 Вызывает Inputs.Add(FString(TEXT("InputVal2")), 0.4)
496 Вызывает Inputs.Add(FString(TEXT("InputVal3")), 0.5)
497 Вызывает Inputs.Add(FString(TEXT("InputVal4")), 0.6)
498 Вызывает Inputs.Add(FString(TEXT("InputVal5")), 0.75)
501 Объявляет — TMap<FString, double> Outputs;
502 Вызывает EvaluateRigMapping(Inputs, IndexMaps, RigMappers, Outputs)
539 Объявляет — const double* OutputVal9 = Outputs.Find(FString(TEXT("OutputVal9")));
540 Если (!OutputVal9)
542   Вызывает UE_LOGF(LogRigMapperTest, Error, "Could not find Output Value 9 (TestWSFeature3)")
543   Возвращает false
545 Если (!FMath::IsNearlyEqual(*OutputVal9, 0.5755, SMALL_NUMBER))
547   Вызывает UE_LOGF(LogRigMapperTest, Error, "Invalid value for Output Value 9 (TestWSFeature3): %f instead of 0.5755", *OutputVal9)
548   Возвращает false
550 Объявляет — const double* OutputVal10 = Outputs.Find(FString(TEXT("OutputVal10")));
551 Если (!OutputVal10)
553   Вызывает UE_LOGF(LogRigMapperTest, Error, "Could not find Output Value 10 (TestMultFeature3)")
554   Возвращает false
556 Если (!FMath::IsNearlyEqual(*OutputVal10, 0.096, SMALL_NUMBER))
558   Вызывает UE_LOGF(LogRigMapperTest, Error, "Invalid value for Output Value 10 (TestMultFeature3): %f instead of 0.096", *OutputVal10)
559   Возвращает false
561 Объявляет — const double* OutputVal11 = Outputs.Find(FString(TEXT("OutputVal11")));
562 Если (!OutputVal11)
564   Вызывает UE_LOGF(LogRigMapperTest, Error, "Could not find Output Value 11 (TestSdkFeature3)")
565   Возвращает false
567 Если (!FMath::IsNearlyEqual(*OutputVal11, 0.35, SMALL_NUMBER))
569   Вызывает UE_LOGF(LogRigMapperTest, Error, "Invalid value for Output Value 11 (TestSdkFeature3): %f instead of 0.35", *OutputVal11)
570   Возвращает false
574 Возвращает true
```

<a id="sym-214721"></a>

## FRigMapperProcessorTest::RunTest

Plugins/Experimental/Animation/RigMapper/Source/RigMapperDeveloper/Private/Tests/RigMapperTests.cpp, строка 580 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FRigMapperProcessorTest,"RigMapper.RigMapperProcessor",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FRigMapperProcessorTest::RunTest(const FString & InParameters)
```

AST · строки 580–708

```
582 Объявляет — const TArray<URigMapperDefinition*> RigMapperDefinitions = CreateValidRigMapperDefinitions1();
583 Если (RigMapperDefinitions.Num() != 2)
585   Вызывает UE_LOGF(LogRigMapperTest, Error, "Failed to create RigMapperDefinition assets")
586   Возвращает false
589 Объявляет — FRigMapperProcessor Processor(RigMapperDefinitions);
590 Если (!Processor.IsValid())
592   Вызывает UE_LOGF(LogRigMapperTest, Error, "Failed to initialize RigMapperProcessor")
593   Возвращает false
597 Объявляет — TArray<FName> InputNames;
598 Вызывает InputNames.Add(TEXT("InputVal1"))
599 Вызывает InputNames.Add(TEXT("InputVal2"))
600 Вызывает InputNames.Add(TEXT("InputVal3"))
601 Вызывает InputNames.Add(TEXT("InputVal4"))
602 Вызывает InputNames.Add(TEXT("InputVal5"))
604 Объявляет — FRigMapperProcessor::FPoseValues InputValues;
605 Вызывает InputValues.Add(0.25f)
606 Вызывает InputValues.Add(0.4f)
607 Вызывает InputValues.Add(0.5f)
608 Вызывает InputValues.Add(0.6f)
609 Вызывает InputValues.Add(0.75f)
612 Объявляет — FRigMapperProcessor::FPoseValues OutputValues;
613 Если (!Processor.EvaluateFrame(InputNames, InputValues, OutputValues))
615   Вызывает UE_LOGF(LogRigMapperTest, Error, "RigMapperProcessor failed to evaluate input values")
616   Возвращает false
618 Объявляет — const TArray<FName>& OutputNames = Processor.GetOutputNames();
655 Объявляет — int32 OutputIndex = OutputNames.Find(FName(TEXT("OutputVal9")));
656 Если (!OutputValues.IsValidIndex(OutputIndex))
658   Вызывает UE_LOGF(LogRigMapperTest, Error, "Invalid index for Output Value 9 (TestWSFeature3): %d", OutputIndex)
659   Возвращает false
661 Если (!OutputValues[OutputIndex].IsSet())
663   Вызывает UE_LOGF(LogRigMapperTest, Error, "Invalid value for Output Value 9 (TestWSFeature3)")
664   Возвращает false
666 Если (!FMath::IsNearlyEqual(OutputValues[OutputIndex].GetValue(), 0.5755, 0.00001))
668   Вызывает UE_LOGF(LogRigMapperTest, Error, "Invalid value for Output Value 9 (TestWSFeature3): %f instead of 0.5755", OutputValues[OutputIndex].GetValue())
669   Возвращает false
672 Записывает в OutputIndex значение OutputNames.Find(FName(TEXT("OutputVal10")))
673 Если (!OutputValues.IsValidIndex(OutputIndex))
675   Вызывает UE_LOGF(LogRigMapperTest, Error, "Invalid index for Output Value 10 (TestMultFeature3): %d", OutputIndex)
676   Возвращает false
678 Если (!OutputValues[OutputIndex].IsSet())
680   Вызывает UE_LOGF(LogRigMapperTest, Error, "Invalid value for Output Value 10 (TestMultFeature3)")
681   Возвращает false
683 Если (!FMath::IsNearlyEqual(OutputValues[OutputIndex].GetValue(), 0.096, 0.00001))
685   Вызывает UE_LOGF(LogRigMapperTest, Error, "Invalid value for Output Value 10 (TestMultFeature3): %f instead of 0.096", OutputValues[OutputIndex].GetValue())
686   Возвращает false
689 Записывает в OutputIndex значение OutputNames.Find(FName(TEXT("OutputVal11")))
690 Если (!OutputValues.IsValidIndex(OutputIndex))
692   Вызывает UE_LOGF(LogRigMapperTest, Error, "Invalid index for Output Value 11 (TestSdkFeature3): %d", OutputIndex)
693   Возвращает false
695 Если (!OutputValues[OutputIndex].IsSet())
697   Вызывает UE_LOGF(LogRigMapperTest, Error, "Invalid value for Output Value 11 (TestSdkFeature3)")
698   Возвращает false
700 Если (!FMath::IsNearlyEqual(OutputValues[OutputIndex].GetValue(), 0.35, 0.00001))
702   Вызывает UE_LOGF(LogRigMapperTest, Error, "Invalid value for Output Value 11 (TestSdkFeature3): %f instead of 0.35", OutputValues[OutputIndex].GetValue())
703   Возвращает false
707 Возвращает true
```

<a id="sym-214722"></a>

## RigMapperLinkedDefinitionsTest::RunTest

Plugins/Experimental/Animation/RigMapper/Source/RigMapperDeveloper/Private/Tests/RigMapperTests.cpp, строка 712 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (RigMapperLinkedDefinitionsTest,"RigMapper.RigMapperLinkedDefinitions",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool RigMapperLinkedDefinitionsTest::RunTest(const FString & InParameters)
```

AST с фрагментами · строки 712–963

```
714 Вызывает UE_LOGF(LogRigMapperTest, Log, "Starting RigMapperLinkedDefinitionsTest1: No error or warning expected")
717 Объявляет — TArray<URigMapperDefinition*> RigMapperDefinitions1 = CreateValidRigMapperDefinitions1();
718 Если (RigMapperDefinitions1.Num() != 2)
720   Вызывает UE_LOGF(LogRigMapperTest, Error, "Failed to create RigMapperDefinition assets")
721   Возвращает false
725 Объявляет — URigMapperLinkedDefinitions * LinkedDefinitions1 = NewObject<URigMapperLinkedDefinitions>((UObject*)GetTransientPackage(), NAME_None, RF_Transient);
726 Если (!LinkedDefinitions1)
728   Вызывает UE_LOGF(LogRigMapperTest, Error, "Failed to create a RigMapperLinkedDefinitions")
729   Возвращает false
732 Записывает в LinkedDefinitions1->BakedDefinition значение NewObject<URigMapperDefinition>((UObject*)GetTransientPackage(), NAME_None, RF_Transient)
733 Если (!LinkedDefinitions1)
735   Вызывает UE_LOGF(LogRigMapperTest, Error, "Failed to create RigMapperDefinition")
736   Возвращает false
739 Записывает в LinkedDefinitions1->SourceDefinitions значение RigMapperDefinitions1
740 Объявляет — bool bBaked = LinkedDefinitions1->BakeDefinitions();
742 Если (!bBaked)
744   Вызывает UE_LOGF(LogRigMapperTest, Error, "Failed to bake definitions")
745   Возвращает false
749 Объявляет — TArray<URigMapperDefinition*> BakedRigMapperDefinitions;
750 Вызывает BakedRigMapperDefinitions.SetNumUninitialized(1)
751 Записывает в BakedRigMapperDefinitions[0] значение LinkedDefinitions1->BakedDefinition
753 Объявляет — TArray<TSharedPtr<FacialRigMapping::FRigMapper>> RigMappers;
754 Объявляет — TArray<FRigMapperIndexMap> IndexMaps;
756 Объявляет — bool bInitialized = InitializeRigMapping(BakedRigMapperDefinitions, RigMappers, IndexMaps);
757 Если (!bInitialized)
759   Вызывает UE_LOGF(LogRigMapperTest, Error, "Failed to initialize RigMapping")
760   Возвращает false
764 Объявляет — TMap<FString, double> Inputs;
765 Вызывает Inputs.Add(FString(TEXT("InputVal1")), 0.25)
766 Вызывает Inputs.Add(FString(TEXT("InputVal2")), 0.4)
767 Вызывает Inputs.Add(FString(TEXT("InputVal3")), 0.5)
768 Вызывает Inputs.Add(FString(TEXT("InputVal4")), 0.6)
769 Вызывает Inputs.Add(FString(TEXT("InputVal5")), 0.75)
772 Объявляет — TMap<FString, double> Outputs;
773 Вызывает EvaluateRigMapping(Inputs, IndexMaps, RigMappers, Outputs)
776 Объявляет — const double* OutputVal9 = Outputs.Find(FString(TEXT("OutputVal9")));
777 Объявляет — const double* OutputVal10 = Outputs.Find(FString(TEXT("OutputVal10")));
778 Объявляет — const double* OutputVal11 = Outputs.Find(FString(TEXT("OutputVal11")));
780 Если (!OutputVal9 || !OutputVal10 || !OutputVal11 || !FMath::IsNearlyEqual(*OutputVal9, 0.5755, SMALL_NUMBER) || !FMath::IsNearlyEqual(*OutputVal10, 0.096, SMALL_NUMBER) || !FMath::IsNearlyEqual(*OutputVal11, 0.35, SMALL_NUMBER))
783   Вызывает UE_LOGF(LogRigMapperTest, Error, "Output values for tested baked rig-mapping are not as expected")
784   Возвращает false
788 Если (!LinkedDefinitions1->AreLinkedDefinitionsValid())
790   Вызывает UE_LOGF(LogRigMapperTest, Error, "LinkedDefinitions are expected to be valid, and are not")
791   Возвращает false
794 Если (!LinkedDefinitions1->Validate())
796   Вызывает UE_LOGF(LogRigMapperTest, Error, "LinkedDefinitions are expected to be valid, and are not")
797   Возвращает false
802 Вызывает UE_LOGF(LogRigMapperTest, Log, "Starting RigMapperLinkedDefinitionsTest2: No error or warning expected")
805 Объявляет — TArray<URigMapperDefinition*> RigMapperDefinitions2 = CreateValidRigMapperDefinitions2();
807 Объявляет — URigMapperLinkedDefinitions* LinkedDefinitions2 = NewObject<URigMapperLinkedDefinitions>((UObject*)GetTransientPackage(), NAME_None, RF_Transient);
808 Если (!LinkedDefinitions2)
810   Вызывает UE_LOGF(LogRigMapperTest, Error, "Failed to create a RigMapperLinkedDefinitions")
811   Возвращает false
814 Записывает в LinkedDefinitions2->BakedDefinition значение NewObject<URigMapperDefinition>((UObject*)GetTransientPackage(), NAME_None, RF_Transient)
815 Если (!LinkedDefinitions2)
817   Вызывает UE_LOGF(LogRigMapperTest, Error, "Failed to create RigMapperDefinition")
818   Возвращает false
821 Записывает в LinkedDefinitions2->SourceDefinitions значение RigMapperDefinitions2
822 Записывает в bBaked значение LinkedDefinitions2->BakeDefinitions()
824 Если (!bBaked)
826   Вызывает UE_LOGF(LogRigMapperTest, Error, "Failed to bake definitions")
827   Возвращает false
830 Если (!LinkedDefinitions2->AreLinkedDefinitionsValid())
832   Вызывает UE_LOGF(LogRigMapperTest, Error, "LinkedDefinitions are expected to be valid, and are not")
833   Возвращает false
838 Вызывает UE_LOGF(LogRigMapperTest, Log, "Starting RigMapperLinkedDefinitionsTest3: Warning(s) expected, validation should still pass")
843 Объявляет — TArray<URigMapperDefinition*> RigMapperDefinitions3 = CreateInvalidRigMapperDefinitions1();
845 Объявляет — URigMapperLinkedDefinitions* LinkedDefinitions3 = NewObject<URigMapperLinkedDefinitions>((UObject*)GetTransientPackage(), NAME_None, RF_Transient);
846 Если (!LinkedDefinitions3)
848   Вызывает UE_LOGF(LogRigMapperTest, Error, "Failed to create a RigMapperLinkedDefinitions")
849   Возвращает false
852 Записывает в LinkedDefinitions3->BakedDefinition значение NewObject<URigMapperDefinition>((UObject*)GetTransientPackage(), NAME_None, RF_Transient)
853 Если (!LinkedDefinitions3->BakedDefinition)
855   Вызывает UE_LOGF(LogRigMapperTest, Error, "Failed to create RigMapperDefinition")
856   Возвращает false
859 Записывает в LinkedDefinitions3->SourceDefinitions значение RigMapperDefinitions3
861 Объявляет — FRigMapperValidationContext BakeContext3;
862 Записывает в bBaked значение LinkedDefinitions3->BakeDefinitions(&BakeContext3)
864 Если (!bBaked)
866   Вызывает UE_LOGF(LogRigMapperTest, Error, "Failed to bake definitions 3 (relaxed rules - bake should succeed)")
867   Возвращает false
870 Объявляет — FRigMapperValidationContext ValidateContext3;
871 Если (!LinkedDefinitions3->AreLinkedDefinitionsValid(&ValidateContext3))
873   Вызывает UE_LOGF(LogRigMapperTest, Error, "LinkedDefinitions 3 are expected to be valid (with warnings), but validation returned false")
874   Возвращает false
877 Если (!ValidateContext3.HasWarnings())
879   Вызывает UE_LOGF(LogRigMapperTest, Error, "LinkedDefinitions 3 should produce at least one warning about unmatched inputs, but produced none")
880   Возвращает false
883 Если (ValidateContext3.HasErrors())
885   Вызывает UE_LOGF(LogRigMapperTest, Error, "LinkedDefinitions 3 should not produce any errors, but produced %d", ValidateContext3.GetErrorCount())
886   Возвращает false
889 Вызывает UE_LOGF(LogRigMapperTest, Log, "Starting RigMapperLinkedDefinitionsTest4: Error(s) expected")
892 Объявляет — TArray<URigMapperDefinition*> RigMapperDefinitions4 = CreateInvalidRigMapperDefinitions2();
894 Объявляет — URigMapperLinkedDefinitions* LinkedDefinitions4 = NewObject<URigMapperLinkedDefinitions>((UObject*)GetTransientPackage(), NAME_None, RF_Transient);
895 Если (!LinkedDefinitions4)
897   Вызывает UE_LOGF(LogRigMapperTest, Error, "Failed to create a RigMapperLinkedDefinitions")
898   Возвращает false
901 Записывает в LinkedDefinitions4->BakedDefinition значение NewObject<URigMapperDefinition>((UObject*)GetTransientPackage(), NAME_None, RF_Transient)
902 Если (!LinkedDefinitions4->BakedDefinition)
904   Вызывает UE_LOGF(LogRigMapperTest, Error, "Failed to create RigMapperDefinition")
905   Возвращает false
908 Записывает в LinkedDefinitions4->SourceDefinitions значение RigMapperDefinitions4
910 Объявляет — FRigMapperValidationContext BakeContext4;
911 Записывает в bBaked значение LinkedDefinitions4->BakeDefinitions(&BakeContext4)
913 Если (bBaked)
915   Вызывает UE_LOGF(LogRigMapperTest, Error, "Successfully baked invalid definitions 4 which is not expected")
916   Возвращает false
919 Объявляет — FRigMapperValidationContext ValidateContext4;
920 Если (LinkedDefinitions4->AreLinkedDefinitionsValid(&ValidateContext4))
922   Вызывает UE_LOGF(LogRigMapperTest, Error, "LinkedDefinitions 4 are expected to be invalid, and are actually valid")
923   Возвращает false
926 Если (!ValidateContext4.HasErrors())
928   Вызывает UE_LOGF(LogRigMapperTest, Error, "LinkedDefinitions 4 should produce at least one error, but produced none")
929   Возвращает false
932 Вызывает UE_LOGF(LogRigMapperTest, Log, "Starting RigMapperLinkedDefinitionsTest5: NullOutput pass-through should be silent (no warnings, no errors)")
935 Объявляет — TArray<URigMapperDefinition*> RigMapperDefinitions5 = CreateValidRigMapperDefinitions2();
937 Объявляет — URigMapperLinkedDefinitions* LinkedDefinitions5 = NewObject<URigMapperLinkedDefinitions>((UObject*)GetTransientPackage(), NAME_None, RF_Transient);
938 Записывает в LinkedDefinitions5->BakedDefinition значение NewObject<URigMapperDefinition>((UObject*)GetTransientPackage(), NAME_None, RF_Transient)
939 Записывает в LinkedDefinitions5->SourceDefinitions значение RigMapperDefinitions5
941 Объявляет — FRigMapperValidationContext Context5;
942 Записывает в bBaked значение LinkedDefinitions5->BakeDefinitions(&Context5)
944 Если (!bBaked)
946   Вызывает UE_LOGF(LogRigMapperTest, Error, "Failed to bake definitions 5 (NullOutput pass-through should succeed)")
947   Возвращает false
950 Если (Context5.HasErrors())
952   Вызывает UE_LOGF(LogRigMapperTest, Error, "NullOutput pass-through produced %d unexpected error(s)", Context5.GetErrorCount())
953   Возвращает false
956 Если (Context5.HasWarnings())
958   Вызывает UE_LOGF(LogRigMapperTest, Error, "NullOutput pass-through produced %d unexpected warning(s) — silent drop expected", Context5.GetWarningCount())
959   Возвращает false
962 Возвращает true
```

<a id="sym-214723"></a>

## GetTestSequenceCurves

Plugins/Experimental/Animation/RigMapper/Source/RigMapperDeveloper/Private/Tests/RigMapperTests.cpp, строка 965 · function

```
TArray<TMap<FString,double>> GetTestSequenceCurves(UAnimSequence * InTestAnimSequence,FString InControlSubStr)
```

AST · строки 965–996

```
967 Объявляет — const FAnimationCurveData& CurveData = InTestAnimSequence->GetDataModel()->GetCurveData();
968 Объявляет — bool bFirstCurve = true;
969 Объявляет — TArray<float> RefKeyTimes;
970 Объявляет — TArray<TMap<FString, double>> CurveDataRigMapperInputs;
972 Перебор — for (const FFloatCurve& Curve : CurveData.FloatCurves)
974   Объявляет — const FString CurveNameStr = Curve.GetName().ToString();
976   Если (CurveNameStr.Contains(InControlSubStr))
978     Объявляет — TArray<float> KeyTimes, KeyValues;
979     Вызывает Curve.GetKeys(KeyTimes, KeyValues)
981     Если (bFirstCurve)
983       Записывает в bFirstCurve значение false
984       Вызывает CurveDataRigMapperInputs.SetNum(KeyTimes.Num())
985       Записывает в RefKeyTimes значение KeyTimes
988     Цикл — for (int32 KeyCount = 0; KeyCount < RefKeyTimes.Num(); ++KeyCount)
990       Вызывает CurveDataRigMapperInputs[KeyCount].Add(CurveNameStr, Curve.Evaluate(RefKeyTimes[KeyCount]))
995 Возвращает CurveDataRigMapperInputs
```

<a id="sym-214724"></a>

## FTestRigMapperTestRawDefinitionsRoundTrip::GetTests

Plugins/Experimental/Animation/RigMapper/Source/RigMapperDeveloper/Private/Tests/RigMapperTests.cpp, строка 1001 · function

```
IMPLEMENT_COMPLEX_AUTOMATION_TEST (FTestRigMapperTestRawDefinitionsRoundTrip,"RigMapper.RigMapperTestRawDefinitionsRoundTrip",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)void FTestRigMapperTestRawDefinitionsRoundTrip::GetTests(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands) const
```

AST · строки 1001–1018

```
1003 Вызывает OutBeautifiedNames.Add("Verify correctness of RM_FNL_FNH and RM_FNH_FNL Rig Mapper Definitions (round trip low->high followed by high->low)")
1004 Вызывает OutTestCommands.Add("FN")
1006 Вызывает OutBeautifiedNames.Add("Verify correctness of RM_CDL_CDH and RM_CDH_CDL Rig Mapper Definitions (round trip low->high followed by high->low)")
1007 Вызывает OutTestCommands.Add("CD")
1009 Вызывает OutBeautifiedNames.Add("Verify correctness of RM_MHL_MHH and RM_MHH_MHL Rig Mapper Definitions (round trip low->high followed by high->low)")
1010 Вызывает OutTestCommands.Add("MH")
1012 Вызывает OutBeautifiedNames.Add("Verify correctness of RM_FNH_FNM and RM_FNM_FNH Rig Mapper Definitions (round trip low->high followed by high->low); note, we have to test this by adding extra low to high and high to low layers for the FN legacy rig")
1013 Вызывает OutTestCommands.Add("FNH_FNM")
```

<a id="sym-214725"></a>

## AreMapsEqualWithTolerance

Plugins/Experimental/Animation/RigMapper/Source/RigMapperDeveloper/Private/Tests/RigMapperTests.cpp, строка 1020 · function

```
bool AreMapsEqualWithTolerance(const TMap<FString,double> & InExpectedMap,const TMap<FString,double> & InActualMap,const FString & InIgnoreBelowZeroDiscrepanciesContainsString=TEXT (""),const TArray<FString> & InAllowedMissingOutputControls={},double Tolerance=KINDA_SMALL_NUMBER)
```

AST · строки 1020–1072

```
1024 Объявляет — bool bResult = true;
1026 Перебор — for (const TPair<FString, double>& ExpectedPair : InExpectedMap)
1029   Объявляет — const double* ValueInActualMap = InActualMap.Find(ExpectedPair.Key);
1030   Если (ValueInActualMap == nullptr)
1033     Если (!InAllowedMissingOutputControls.Find(ExpectedPair.Key))
1035       Вызывает UE_LOGF(LogRigMapperTest, Error, "Control %ls with value %f not found in actual output", *ExpectedPair.Key, ExpectedPair.Value)
1036       Записывает в bResult значение false
1038     Переходит к следующей итерации — continue;
1041   Иначе
1041     Если (!FMath::IsNearlyEqual(ExpectedPair.Value, *ValueInActualMap, Tolerance))
1045       Если (!InIgnoreBelowZeroDiscrepanciesContainsString.IsEmpty() && ExpectedPair.Key.Contains(InIgnoreBelowZeroDiscrepanciesContainsString)&& ((FMath::IsNearlyEqual(ExpectedPair.Value, 0) && *ValueInActualMap < 0) || (FMath::IsNearlyEqual(*ValueInActualMap, 0) && ExpectedPair.Value < 0)))
1049         Вызывает UE_LOGF(LogRigMapperTest, Warning, "Control %ls contains different expected and actual values; mote that curves get clamped in range 0-1 by the animation system so this is not a problem.: %f, %f", *ExpectedPair.Key, ExpectedPair.Value, *ValueInActualMap)
1051       Иначе
1053         Вызывает UE_LOGF(LogRigMapperTest, Error, "Control %ls contains different expected and actual values: %f, %f", *ExpectedPair.Key, ExpectedPair.Value, *ValueInActualMap)
1054         Записывает в bResult значение false
1059 Перебор — for (const TPair<FString, double>& ActualPair : InActualMap)
1062   Объявляет — const double* ValueInExpectedMap = InExpectedMap.Find(ActualPair.Key);
1063   Если (ValueInExpectedMap == nullptr)
1066     Вызывает UE_LOGF(LogRigMapperTest, Error, "Additional control %ls found in actual output", *ActualPair.Key)
1067     Записывает в bResult значение false
1071 Возвращает bResult
```

<a id="sym-214726"></a>

## FTestRigMapperTestRawDefinitionsRoundTrip::RunTest

Plugins/Experimental/Animation/RigMapper/Source/RigMapperDeveloper/Private/Tests/RigMapperTests.cpp, строка 1075 · function

```
bool FTestRigMapperTestRawDefinitionsRoundTrip::RunTest(const FString & InParameters)
```

AST · строки 1075–1247

```
1077 Объявляет — bool bResult = true;
1078 Объявляет — URigMapperDefinition* HighToLowDef = nullptr;
1079 Объявляет — URigMapperDefinition* LowToHighDef = nullptr;
1080 Объявляет — UAnimSequence* TestAnimSequence = nullptr;
1081 Объявляет — FString TestAnimSequencePath;
1082 Объявляет — FString LowToHighDefPath;
1083 Объявляет — FString HighToLowDefPath;
1084 Объявляет — FString ControlSubStr;
1085 Объявляет — FString CurveIdentifier;
1087 Объявляет — const double Tolerance = 0.00001;
1090 Если (InParameters == "FN")
1092   Записывает в LowToHighDefPath значение TEXT("/RigMapper/Definitions/Raw/RM_FNL_FNH.RM_FNL_FNH")
1093   Записывает в HighToLowDefPath значение TEXT("/RigMapper/Definitions/Raw/RM_FNH_FNL.RM_FNH_FNL")
1094   Записывает в TestAnimSequencePath значение TEXT("/Game/AutomationTestData/RigMapper/AnimSequences/Fortnite_Base_Head_ROM.Fortnite_Base_Head_ROM")
1095   Записывает в ControlSubStr значение TEXT("_pose")
1096   Записывает в CurveIdentifier значение TEXT("_pose")
1098 Иначе
1098   Если (InParameters == "CD")
1100     Записывает в LowToHighDefPath значение TEXT("/RigMapper/Definitions/Raw/RM_CDL_CDH.RM_CDL_CDH")
1101     Записывает в HighToLowDefPath значение TEXT("/RigMapper/Definitions/Raw/RM_CDH_CDL.RM_CDH_CDL")
1102     Записывает в TestAnimSequencePath значение TEXT("/Game/AutomationTestData/RigMapper/AnimSequences/FACIAL_3L_RIG_ROM.FACIAL_3L_RIG_ROM")
1103     Записывает в ControlSubStr значение TEXT("CTRL_")
1104     Записывает в CurveIdentifier значение TEXT("CTRL_expressions")
1106   Иначе
1106     Если (InParameters == "MH")
1108       Записывает в LowToHighDefPath значение TEXT("/RigMapper/Definitions/Raw/RM_MHL_MHH.RM_MHL_MHH")
1109       Записывает в HighToLowDefPath значение TEXT("/RigMapper/Definitions/Raw/RM_MHH_MHL.RM_MHH_MHL")
1110       Записывает в TestAnimSequencePath значение TEXT("/Game/AutomationTestData/RigMapper/AnimSequences/AS_Invictus_MH3.AS_Invictus_MH3")
1111       Записывает в ControlSubStr значение TEXT("CTRL_")
1112       Записывает в CurveIdentifier значение TEXT("CTRL_expressions")
1114     Иначе
1114       Если (InParameters == "FNH_FNM")
1116         Записывает в LowToHighDefPath значение TEXT("/RigMapper/Definitions/Raw/RM_FNL_FNH.RM_FNL_FNH")
1117         Записывает в HighToLowDefPath значение TEXT("/RigMapper/Definitions/Raw/RM_FNH_FNL.RM_FNH_FNL")
1118         Записывает в TestAnimSequencePath значение TEXT("/Game/AutomationTestData/RigMapper/AnimSequences/Fortnite_Base_Head_ROM.Fortnite_Base_Head_ROM")
1119         Записывает в ControlSubStr значение TEXT("_pose")
1120         Записывает в CurveIdentifier значение TEXT("_pose")
1124 Записывает в LowToHighDef значение LoadObject<URigMapperDefinition>((UObject*)GetTransientPackage(), *LowToHighDefPath)
1125 Если (!LowToHighDef)
1127   Вызывает UE_LOGF(LogRigMapperTest, Error, "Failed to load asset from path: %ls", *LowToHighDefPath)
1128   Возвращает false
1131 Записывает в HighToLowDef значение LoadObject<URigMapperDefinition>((UObject*)GetTransientPackage(), *HighToLowDefPath)
1133 Если (!HighToLowDef)
1135   Вызывает UE_LOGF(LogRigMapperTest, Error, "Failed to load asset from path: %ls", *HighToLowDefPath)
1136   Возвращает false
1139 Записывает в TestAnimSequence значение LoadObject<UAnimSequence>((UObject*)GetTransientPackage(), *TestAnimSequencePath)
1141 Если (TestAnimSequence)
1143   Объявляет — const FAnimationCurveData& CurveData = TestAnimSequence->GetDataModel()->GetCurveData();
1144   Объявляет — TArray<TMap<FString, double>> CurveDataRigMapperInputs = GetTestSequenceCurves(TestAnimSequence, ControlSubStr);
1147   Объявляет — TArray< TPair<FString, FString>> OppositePoses = { { TEXT("L_frown_pose"), TEXT("L_smile_pose") }, { TEXT("R_frown_pose"), TEXT("R_smile_pose") }, { TEXT("R_lower_lip_up_pose"), TEXT("R_lower_lip_down_pose") }, { TEXT("L_lower_lip_up_pose"), TEXT("L_lower_lip_down_pose") }, { TEXT("R_upper_lip_lower_pose"), TEXT("R_upper_lip_raiser_pose") }, { TEXT("L_upper_lip_lower_pose"), TEXT("L_upper_lip_raiser_pose") } };
1150   Если (InParameters == "FN" || InParameters == "FNH_FNM")
1152     Цикл — for (int32 Frame = 0; Frame < CurveDataRigMapperInputs.Num(); ++Frame)
1154       Цикл — for (int32 SpecialCase = 0; SpecialCase < OppositePoses.Num(); ++SpecialCase)
1156         Если (CurveDataRigMapperInputs[Frame].Find(OppositePoses[SpecialCase].Key) && CurveDataRigMapperInputs[Frame].Find(OppositePoses[SpecialCase].Value))
1158           Если (CurveDataRigMapperInputs[Frame][OppositePoses[SpecialCase].Key] > 0 && CurveDataRigMapperInputs[Frame][OppositePoses[SpecialCase].Value] > 0)
1160             Записывает в CurveDataRigMapperInputs[Frame][OppositePoses[SpecialCase].Key] значение 0
1169   Объявляет — TArray<URigMapperDefinition*> RigMapperDefinitions;
1170   Если (InParameters == "FNH_FNM")
1174     Объявляет — FString FNH_FNMDefPath = TEXT("/RigMapper/Definitions/Raw/RM_FNH_FNM.RM_FNH_FNM");
1175     Объявляет — URigMapperDefinition* FNH_FNM = LoadObject<URigMapperDefinition>((UObject*)GetTransientPackage(), *FNH_FNMDefPath);
1176     Если (!FNH_FNM)
1178       Вызывает UE_LOGF(LogRigMapperTest, Error, "Failed to load asset from path: %ls", *FNH_FNMDefPath)
1179       Возвращает false
1181     Объявляет — FString FNM_FNHDefPath = TEXT("/RigMapper/Definitions/Raw/RM_FNM_FNH.RM_FNM_FNH");
1182     Объявляет — URigMapperDefinition* FNM_FNH = LoadObject<URigMapperDefinition>((UObject*)GetTransientPackage(), *FNM_FNHDefPath);
1183     Если (!FNM_FNH)
1185       Вызывает UE_LOGF(LogRigMapperTest, Error, "Failed to load asset from path: %ls", *FNM_FNHDefPath)
1186       Возвращает false
1188     Записывает в RigMapperDefinitions значение { LowToHighDef, FNH_FNM, FNM_FNH, HighToLowDef }
1190   Иначе
1192     Записывает в RigMapperDefinitions значение { LowToHighDef, HighToLowDef }
1194   Объявляет — TArray<TSharedPtr<FacialRigMapping::FRigMapper>> RigMappers;
1195   Объявляет — TArray<FRigMapperIndexMap> IndexMaps;
1197   Объявляет — bool bInitialized = InitializeRigMapping(RigMapperDefinitions, RigMappers, IndexMaps);
1198   Если (!bInitialized)
1200     Вызывает UE_LOGF(LogRigMapperTest, Error, "Failed to initialize RigMapping")
1201     Возвращает false
1204   Если (CurveDataRigMapperInputs.IsEmpty())
1206     Вызывает UE_LOGF(LogRigMapperTest, Error, "Expected test data to contain at least one frame")
1207     Возвращает false
1210   Цикл — for (int32 Frame = 0; Frame < CurveDataRigMapperInputs.Num(); ++Frame)
1213     Цикл — for (int32 Input = 0; Input < LowToHighDef->Inputs.Num(); ++Input)
1215       Если (!CurveDataRigMapperInputs[Frame].Find(LowToHighDef->Inputs[Input]))
1217         Вызывает CurveDataRigMapperInputs[Frame].Add(LowToHighDef->Inputs[Input], 0)
1218         Если (Frame == 0)
1220           Вызывает UE_LOGF(LogRigMapperTest, Warning, "Missing value in test anim sequence for control: %ls , setting to 0", *LowToHighDef->Inputs[Input])
1226   Цикл — for (int32 Frame = 0; Frame < CurveDataRigMapperInputs.Num(); ++Frame)
1229     Объявляет — TMap<FString, double> Outputs;
1230     Вызывает EvaluateRigMapping(CurveDataRigMapperInputs[Frame], IndexMaps, RigMappers, Outputs)
1233     Если (!AreMapsEqualWithTolerance(CurveDataRigMapperInputs[Frame], Outputs, CurveIdentifier, {}, Tolerance))
1235       Вызывает UE_LOGF(LogRigMapperTest, Error, "Frame %d contains different values for LowToHigh->HighToLow round trip test", Frame)
1236       Записывает в bResult значение false
1240 Иначе
1243   Вызывает UE_LOGF(LogRigMapperTest, Warning, "Failed to load test animation sequence from path: %ls . Note that this test data is only available in project Sandbox/Anim/Beehive", *TestAnimSequencePath)
1246 Возвращает bResult
```

<a id="sym-214727"></a>

## FTestRigMapperCompareBakedVsUnbakedPluginDefinitions::GetTests

Plugins/Experimental/Animation/RigMapper/Source/RigMapperDeveloper/Private/Tests/RigMapperTests.cpp, строка 1251 · function

```
IMPLEMENT_COMPLEX_AUTOMATION_TEST (FTestRigMapperCompareBakedVsUnbakedPluginDefinitions,"RigMapper.RigMapperCompareBakedVsUnbakedPluginDefinitions",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)void FTestRigMapperCompareBakedVsUnbakedPluginDefinitions::GetTests(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands) const
```

AST · строки 1251–1261

```
1253 Вызывает OutBeautifiedNames.Add("Verify that baked definition RM_MHL_FNL gives the same result as the stack of individual unbaked definitions")
1254 Вызывает OutTestCommands.Add("MHL_FNL")
1256 Вызывает OutBeautifiedNames.Add("Verify that baked definition RM_MHL_CDL gives the same result as the stack of individual unbaked definitions")
1257 Вызывает OutTestCommands.Add("MHL_CDL")
1259 Вызывает OutBeautifiedNames.Add("Verify that baked definition RM_CDL_FNL gives the same result as the stack of individual unbaked definitions")
1260 Вызывает OutTestCommands.Add("CDL_FNL")
```

<a id="sym-214728"></a>

## FTestRigMapperCompareBakedVsUnbakedPluginDefinitions::RunTest

Plugins/Experimental/Animation/RigMapper/Source/RigMapperDeveloper/Private/Tests/RigMapperTests.cpp, строка 1263 · function

```
bool FTestRigMapperCompareBakedVsUnbakedPluginDefinitions::RunTest(const FString & InParameters)
```

AST · строки 1263–1395

```
1265 Объявляет — bool bResult = true;
1266 Объявляет — UAnimSequence* TestAnimSequence = nullptr;
1267 Объявляет — TArray<FString> UnbakedDefinitionPaths;
1268 Объявляет — FString TestAnimSequencePath;
1269 Объявляет — FString BakedDefinitionPath;
1270 Объявляет — const FString ControlSubStr = TEXT("CTRL_");
1271 Объявляет — const FString CurveIdentifier = TEXT("CTRL_expressions");
1273 Объявляет — const double Tolerance = 0.00001;
1276 Если (InParameters == "MHL_FNL")
1278   Записывает в BakedDefinitionPath значение TEXT("/RigMapper/Definitions/Baked/RM_MHL_FNL.RM_MHL_FNL")
1279   Записывает в UnbakedDefinitionPaths значение { TEXT("/RigMapper/Definitions/Raw/RM_MHL_MHH.RM_MHL_MHH"), TEXT("/RigMapper/Definitions/Raw/RM_MHH_FNM.RM_MHH_FNM"), TEXT("/RigMapper/Definitions/Raw/RM_FNM_FNH.RM_FNM_FNH"), TEXT("/RigMapper/Definitions/Raw/RM_FNH_FNL.RM_FNH_FNL") }
1284   Записывает в TestAnimSequencePath значение TEXT("/Game/AutomationTestData/RigMapper/AnimSequences/AS_Invictus_MH3.AS_Invictus_MH3")
1286 Иначе
1286   Если (InParameters == "MHL_CDL")
1288     Записывает в BakedDefinitionPath значение TEXT("/RigMapper/Definitions/Baked/RM_MHL_CDL.RM_MHL_CDL")
1289     Записывает в UnbakedDefinitionPaths значение { TEXT("/RigMapper/Definitions/Raw/RM_MHL_MHH.RM_MHL_MHH"), TEXT("/RigMapper/Definitions/Raw/RM_MHH_CDH.RM_MHH_CDH"), TEXT("/RigMapper/Definitions/Raw/RM_CDH_CDL.RM_CDH_CDL") }
1293     Записывает в TestAnimSequencePath значение TEXT("/Game/AutomationTestData/RigMapper/AnimSequences/AS_Invictus_MH3.AS_Invictus_MH3")
1295   Иначе
1295     Если (InParameters == "CDL_FNL")
1297       Записывает в BakedDefinitionPath значение TEXT("/RigMapper/Definitions/Baked/RM_CDL_FNL.RM_CDL_FNL")
1298       Записывает в UnbakedDefinitionPaths значение { TEXT("/RigMapper/Definitions/Raw/RM_CDL_CDH.RM_CDL_CDH"), TEXT("/RigMapper/Definitions/Raw/RM_CDH_FNM.RM_CDH_FNM"), TEXT("/RigMapper/Definitions/Raw/RM_FNM_FNL.RM_FNM_FNL"), }
1302       Записывает в TestAnimSequencePath значение TEXT("/Game/AutomationTestData/RigMapper/AnimSequences/FACIAL_3L_RIG_ROM.FACIAL_3L_RIG_ROM")
1306 Объявляет — TArray<TSharedPtr<FacialRigMapping::FRigMapper>> RigMappersUnbaked, RigMappersBaked;
1307 Объявляет — TArray<URigMapperDefinition*> RigMapperDefinitionsUnbaked, RigMapperDefinitionsBaked;
1308 Вызывает RigMapperDefinitionsUnbaked.SetNum(UnbakedDefinitionPaths.Num())
1309 Вызывает RigMapperDefinitionsBaked.SetNum(1)
1310 Объявляет — TArray<FRigMapperIndexMap> IndexMapsUnbaked, IndexMapsBaked;
1312 Записывает в RigMapperDefinitionsBaked[0] значение LoadObject<URigMapperDefinition>((UObject*)GetTransientPackage(), *BakedDefinitionPath)
1313 Если (!RigMapperDefinitionsBaked[0])
1315   Вызывает UE_LOGF(LogRigMapperTest, Error, "Failed to load asset from path: %ls", *BakedDefinitionPath)
1316   Возвращает false
1319 Цикл — for (int32 Def = 0; Def < RigMapperDefinitionsUnbaked.Num(); ++Def)
1321   Записывает в RigMapperDefinitionsUnbaked[Def] значение LoadObject<URigMapperDefinition>((UObject*)GetTransientPackage(), *UnbakedDefinitionPaths[Def])
1322   Если (!RigMapperDefinitionsUnbaked[Def])
1324     Вызывает UE_LOGF(LogRigMapperTest, Error, "Failed to load asset from path: %ls", *UnbakedDefinitionPaths[Def])
1325     Возвращает false
1329 Записывает в TestAnimSequence значение LoadObject<UAnimSequence>((UObject*)GetTransientPackage(), *TestAnimSequencePath)
1331 Если (TestAnimSequence)
1334   Объявляет — const FAnimationCurveData& CurveData = TestAnimSequence->GetDataModel()->GetCurveData();
1335   Объявляет — TArray<TMap<FString, double>> CurveDataRigMapperInputs = GetTestSequenceCurves(TestAnimSequence, ControlSubStr);
1337   Объявляет — bool bInitialized = InitializeRigMapping(RigMapperDefinitionsUnbaked, RigMappersUnbaked, IndexMapsUnbaked);
1338   Если (!bInitialized)
1340     Вызывает UE_LOGF(LogRigMapperTest, Error, "Failed to initialize unbaked RigMapping")
1341     Возвращает false
1344   Записывает в bInitialized значение InitializeRigMapping(RigMapperDefinitionsBaked, RigMappersBaked, IndexMapsBaked)
1345   Если (!bInitialized)
1347     Вызывает UE_LOGF(LogRigMapperTest, Error, "Failed to initialize baked RigMapping")
1348     Возвращает false
1351   Если (CurveDataRigMapperInputs.IsEmpty())
1353     Вызывает UE_LOGF(LogRigMapperTest, Error, "Expected test data to contain at least one frame")
1354     Возвращает false
1357   Цикл — for (int32 Frame = 0; Frame < CurveDataRigMapperInputs.Num(); ++Frame)
1360     Цикл — for (int32 Input = 0; Input < RigMapperDefinitionsBaked[0]->Inputs.Num(); ++Input)
1362       Если (!CurveDataRigMapperInputs[Frame].Find(RigMapperDefinitionsBaked[0]->Inputs[Input]))
1364         Вызывает CurveDataRigMapperInputs[Frame].Add(RigMapperDefinitionsBaked[0]->Inputs[Input], 0)
1365         Если (Frame == 0)
1367           Вызывает UE_LOGF(LogRigMapperTest, Warning, "Missing value in test anim sequence for control: %ls , setting to 0", *RigMapperDefinitionsBaked[0]->Inputs[Input])
1373   Цикл — for (int32 Frame = 0; Frame < CurveDataRigMapperInputs.Num(); ++Frame)
1376     Объявляет — TMap<FString, double> OutputsBaked, OutputsUnbaked;
1377     Вызывает EvaluateRigMapping(CurveDataRigMapperInputs[Frame], IndexMapsBaked, RigMappersBaked, OutputsBaked)
1378     Вызывает EvaluateRigMapping(CurveDataRigMapperInputs[Frame], IndexMapsUnbaked, RigMappersUnbaked, OutputsUnbaked)
1381     Если (!AreMapsEqualWithTolerance(OutputsUnbaked, OutputsBaked, CurveIdentifier, {}, Tolerance))
1383       Вызывает UE_LOGF(LogRigMapperTest, Error, "Frame %d contains different values for unbaked vs. baked definition test", Frame)
1384       Записывает в bResult значение false
1388 Иначе
1391   Вызывает UE_LOGF(LogRigMapperTest, Warning, "Failed to load test animation sequence from path: %ls . Note that this test data is only available in project Sandbox/Anim/Beehive", *TestAnimSequencePath)
1394 Возвращает bResult
```

<a id="sym-214729"></a>

## FRigMapperValidationContextTest::RunTest

Plugins/Experimental/Animation/RigMapper/Source/RigMapperDeveloper/Private/Tests/RigMapperTests.cpp, строка 1399 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FRigMapperValidationContextTest,"RigMapper.RigMapperValidationContext",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FRigMapperValidationContextTest::RunTest(const FString & InParameters)
```

AST с фрагментами · строки 1399–1462

```
1401 Объявляет — FRigMapperValidationContext Context;
1404 Если (Context.HasErrors() || Context.HasWarnings())
1406   Вызывает UE_LOGF(LogRigMapperTest, Error, "Newly constructed context should be empty")
1407   Возвращает false
1409 Если (Context.GetErrorCount() != 0 || Context.GetWarningCount() != 0)
1411   Вызывает UE_LOGF(LogRigMapperTest, Error, "Empty context counts should be 0")
1412   Возвращает false
1416 Вызывает Context.AddWarning(TEXT("Warning A"))
1417 Вызывает Context.AddWarning(TEXT("Warning B"), 2)
1418 Вызывает Context.AddError(TEXT("Error A"), 1)
1420 Если (Context.GetWarningCount() != 2 || Context.GetErrorCount() != 1)
1422   Вызывает UE_LOGF(LogRigMapperTest, Error, "Expected 2 warnings and 1 error, got %d warnings and %d errors", Context.GetWarningCount(), Context.GetErrorCount())
1424   Возвращает false
1427 Если (!Context.HasWarnings() || !Context.HasErrors())
1429   Вызывает UE_LOGF(LogRigMapperTest, Error, "HasWarnings/HasErrors should return true after adding messages")
1430   Возвращает false
1434 Если (Context.Messages.Num() != 3)
1436   Вызывает UE_LOGF(LogRigMapperTest, Error, "Expected 3 messages, got %d", Context.Messages.Num())
1437   Возвращает false
1440 Если (Context.Messages[0].Severity != ERigMapperValidationSeverity::Warning || Context.Messages[0].Message != TEXT("Warning A") || Context.Messages[0].DefinitionIndex != INDEX_NONE)
1444   Вызывает UE_LOGF(LogRigMapperTest, Error, "Message[0] (Warning A) was not stored correctly")
1445   Возвращает false
1448 Если (Context.Messages[1].DefinitionIndex != 2)
1450   Вызывает UE_LOGF(LogRigMapperTest, Error, "Message[1] should have DefinitionIndex=2, got %d", Context.Messages[1].DefinitionIndex)
1451   Возвращает false
1454 Если (Context.Messages[2].Severity != ERigMapperValidationSeverity::Error || Context.Messages[2].DefinitionIndex != 1)
1457   Вызывает UE_LOGF(LogRigMapperTest, Error, "Message[2] (Error A) was not stored correctly")
1458   Возвращает false
1461 Возвращает true
```

<a id="sym-214730"></a>

## FRigMapperMathOpTest::RunTest

Plugins/Experimental/Animation/RigMapper/Source/RigMapperDeveloper/Private/Tests/RigMapperTests.cpp, строка 1466 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FRigMapperMathOpTest,"RigMapper.RigMapperMathOp",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FRigMapperMathOpTest::RunTest(const FString & InParameters)
```

AST с фрагментами · строки 1466–1640

```
1470 Объявляет — auto MakeMathOpDefinition = [](ERigMapperMathOperation Op, const TArray<FRigMapperMathInput>& InMathInputs) -> URigMapperDefinition* { URigMapperDefinition* Def = NewObject<URigMapperDefinition>((UObject*)GetTransientPackage(), NAME_None, RF_Transient); if (!Def) { return nullptr; } Def->Inputs = { TEXT("A"), TEXT("B"), TEXT("C") }; FRigMapperMathFeature Feature(TEXT("MathFeature")); Feature.Operation = Op; Feature.Inputs = InMathInputs; Def->Features.MathOps.Add(Feature); TMap<FString, FString> Outputs; Outputs.Add(TEXT("OutVal"), TEXT("MathFeature")); Def->Outputs = Outputs; Def->NullOutputs = {}; return Def; };
1491 Объявляет — auto MakeNodeInput = [](const FString& NodeName) -> FRigMapperMathInput { FRigMapperMathInput In; In.NodeName = NodeName; In.ConstantValue = 0.0; return In; };
1499 Объявляет — auto MakeConstInput = [](double ConstantValue) -> FRigMapperMathInput { FRigMapperMathInput In; In.NodeName = FString(); In.ConstantValue = ConstantValue; return In; };
1509 Объявляет — auto EvaluateMathOp = [this](URigMapperDefinition* InDef, const TMap<FString, double>& InInputs, double& OutValue) -> bool { TArray<URigMapperDefinition*> Definitions = { InDef }; TArray<TSharedPtr<FacialRigMapping::FRigMapper>> RigMappers; TArray<FRigMapperIndexMap> IndexMaps; if (!InitializeRigMapping(Definitions, RigMappers, IndexMaps)) { return false; } TMap<FString, double> Outputs; EvaluateRigMapping(InInputs, IndexMaps, RigMappers, Outputs); const double* Found = Outputs.Find(TEXT("OutVal")); if (!Found) { return false; } OutValue = *Found; return true; };
1529 Операция — struct FCase { const TCHAR* Name; ERigMapperMathOperation Op; TArray<FRigMapperMathInput> Inputs; TMap<FString, double> InputValues; double Expected; }
1540 Объявляет — const TArray<FCase> Cases = { // --- Unary ops --- { TEXT("Abs(-0.75)"), ERigMapperMathOperation::Abs, { MakeNodeInput(TEXT("A")) }, { { TEXT("A"), -0.75 } }, 0.75 }, { TEXT("Negate(0.4)"), ERigMapperMathOperation::Negate, { MakeNodeInput(TEXT("A")) }, { { TEXT("A"), 0.4 } }, -0.4 }, { TEXT("Floor(2.7)"), ERigMapperMathOperation::Floor, { MakeNodeInput(TEXT("A")) }, { { TEXT("A"), 2.7 } }, 2.0 }, { TEXT("Ceil(2.1)"), ERigMapperMathOperation::Ceil, { MakeNodeInput(TEXT("A")) }, { { TEXT("A"), 2.1 } }, 3.0 }, { TEXT("Round(2.6)"), ERigMapperMathOperation::Round, { MakeNodeInput(TEXT("A")) }, { { TEXT("A"), 2.6 } }, 3.0 }, // --- Binary/N-ary --- { TEXT("Min(0.4, 0.7, 0.2)"), ERigMapperMathOperation::Min, { MakeNodeInput(TEXT("A")), MakeNodeInput(TEXT("B")), MakeNodeInput(TEXT("C")) }, { { TEXT("A"), 0.4 }, { TEXT("B"), 0.7 }, { TEXT("C"), 0.2 } }, 0.2 }, { TEXT("Max(0.4, 0.7, 0.2)"), ERigMapperMathOperation::Max, { MakeNodeInput(TEXT("A")), MakeNodeInput(TEXT("B")), MakeNodeInput(TEXT("C")) }, { { TEXT("A"), 0.4 }, { TEXT("B"), 0.7 }, { TEXT("C"), 0.2 } }, 0.7 }, { TEXT("Sum(0.1, 0.2, 0.3)"), ERigMapperMathOperation::Sum, { MakeNodeInput(TEXT("A")), MakeNodeInput(TEXT("B")), MakeNodeInput(TEXT("C")) }, { { TEXT("A"), 0.1 }, { TEXT("B"), 0.2 }, { TEXT("C"), 0.3 } }, 0.6 }, { TEXT("Average(0.2, 0.4, 0.6)"), ERigMapperMathOperation::Average, { MakeNodeInput(TEXT("A")), MakeNodeInput(TEXT("B")), MakeNodeInput(TEXT("C")) }, { { TEXT("A"), 0.2 }, { TEXT("B"), 0.4 }, { TEXT("C"), 0.6 } }, 0.4 }, { TEXT("Multiply(0.5, 0.4)"), ERigMapperMathOperation::Multiply, { MakeNodeInput(TEXT("A")), MakeNodeInput(TEXT("B")) }, { { TEXT("A"), 0.5 }, { TEXT("B"), 0.4 } }, 0.2 }, { TEXT("Divide(0.6, 0.2)"), ERigMapperMathOperation::Divide, { MakeNodeInput(TEXT("A")), MakeNodeInput(TEXT("B")) }, { { TEXT("A"), 0.6 }, { TEXT("B"), 0.2 } }, 3.0 }, // --- Ternary --- // Clamp(input=1.2, min=0.0, max=1.0) -> 1.0 { TEXT("Clamp(1.2, [0, 1])"), ERigMapperMathOperation::Clamp, { MakeNodeInput(TEXT("A")), MakeConstInput(0.0), MakeConstInput(1.0) }, { { TEXT("A"), 1.2 } }, 1.0 }, // Clamp(input=-0.3, min=0.0, max=1.0) -> 0.0 { TEXT("Clamp(-0.3, [0, 1])"), ERigMapperMathOperation::Clamp, { MakeNodeInput(TEXT("A")), MakeConstInput(0.0), MakeConstInput(1.0) }, { { TEXT("A"), -0.3 } }, 0.0 }, // Clamp(input=0.5, min=0.0, max=1.0) -> 0.5 (passthrough) { TEXT("Clamp(0.5, [0, 1])"), ERigMapperMathOperation::Clamp, { MakeNodeInput(TEXT("A")), MakeConstInput(0.0), MakeConstInput(1.0) }, { { TEXT("A"), 0.5 } }, 0.5 }, // Lerp(A=0.0, B=1.0, Alpha=0.25) -> 0.25 { TEXT("Lerp(0, 1, 0.25)"), ERigMapperMathOperation::Lerp, { MakeNodeInput(TEXT("A")), MakeNodeInput(TEXT("B")), MakeNodeInput(TEXT("C")) }, { { TEXT("A"), 0.0 }, { TEXT("B"), 1.0 }, { TEXT("C"), 0.25 } }, 0.25 }, // --- Edge cases --- // Divide by zero: yields 0.0 per implementation { TEXT("Divide(1.0, 0.0) zero divisor"), ERigMapperMathOperation::Divide, { MakeNodeInput(TEXT("A")), MakeNodeInput(TEXT("B")) }, { { TEXT("A"), 1.0 }, { TEXT("B"), 0.0 } }, 0.0 }, // Multiply with a zero early exits at zero { TEXT("Multiply(0.0, 0.5, 0.9) short circuit"), ERigMapperMathOperation::Multiply, { MakeNodeInput(TEXT("A")), MakeNodeInput(TEXT("B")), MakeNodeInput(TEXT("C")) }, { { TEXT("A"), 0.0 }, { TEXT("B"), 0.5 }, { TEXT("C"), 0.9 } }, 0.0 }, // Pure constant inputs (no node names), exercises the constant value path { TEXT("Sum(constants only)"), ERigMapperMathOperation::Sum, { MakeConstInput(0.1), MakeConstInput(0.2), MakeConstInput(0.3) }, { /* no node inputs needed */ }, 0.6 }, };
1575 Перебор — for (const FCase& Case : Cases)
1577   Объявляет — URigMapperDefinition* Def = MakeMathOpDefinition(Case.Op, Case.Inputs);
1578   Если (!Def)
1580     Вызывает UE_LOGF(LogRigMapperTest, Error, "Failed to create definition for case '%ls'", Case.Name)
1581     Возвращает false
1584   Объявляет — double OutValue = 0.0;
1585   Если (!EvaluateMathOp(Def, Case.InputValues, OutValue))
1587     Вызывает UE_LOGF(LogRigMapperTest, Error, "Evaluation failed for case '%ls'", Case.Name)
1588     Возвращает false
1591   Если (!FMath::IsNearlyEqual(OutValue, Case.Expected, SMALL_NUMBER))
1593     Вызывает UE_LOGF(LogRigMapperTest, Error, "Case '%ls' expected %f, got %f", Case.Name, Case.Expected, OutValue)
1594     Возвращает false
1602 Объявляет — URigMapperDefinition* Def = MakeMathOpDefinition( ERigMapperMathOperation::Lerp, { MakeNodeInput(TEXT("A")), MakeNodeInput(TEXT("B")) });
1606 Объявляет — FRigMapperValidationContext Context;
1607 Объявляет — const bool bIsValid = Def->IsDefinitionValid(&Context, /*bWarn=*/false, /*bForce=*/true);
1608 Если (bIsValid)
1610   Вызывает UE_LOGF(LogRigMapperTest, Error, "Definition with Lerp having only 2 inputs should not be valid")
1611   Возвращает false
1613 Если (!Context.HasErrors())
1615   Вызывает UE_LOGF(LogRigMapperTest, Error, "Lerp with too few inputs should populate errors in the validation context")
1616   Возвращает false
1621 Объявляет — URigMapperDefinition* Def = MakeMathOpDefinition( ERigMapperMathOperation::Abs, { MakeNodeInput(TEXT("A")), MakeNodeInput(TEXT("B")) });
1625 Объявляет — FRigMapperValidationContext Context;
1626 Объявляет — const bool bIsValid = Def->IsDefinitionValid(&Context, /*bWarn=*/false, /*bForce=*/true);
1627 Если (!bIsValid)
1629   Вызывает UE_LOGF(LogRigMapperTest, Error, "Abs with 2 inputs should stay valid (warning, not error)")
1630   Возвращает false
1632 Если (!Context.HasWarnings() || Context.HasErrors())
1634   Вызывает UE_LOGF(LogRigMapperTest, Error, "Abs with 2 inputs should produce exactly a warning (no errors)")
1635   Возвращает false
1639 Возвращает true
```

<a id="sym-214731"></a>

## FRigMapperMathOpTest::RunTest::__anon457368eb0102

Plugins/Experimental/Animation/RigMapper/Source/RigMapperDeveloper/Private/Tests/RigMapperTests.cpp, строка 1471 · function

```
URigMapperDefinition * FRigMapperMathOpTest::RunTest::__anon457368eb0102(ERigMapperMathOperation Op, const TArray<FRigMapperMathInput>& InMathInputs)
```

Лямбда AST · строки 1471–1489

```
1470 Захват лямбды — []
1472 Объявляет — URigMapperDefinition* Def = NewObject<URigMapperDefinition>((UObject*)GetTransientPackage(), NAME_None, RF_Transient);
1473 Если (!Def)
1475   Возвращает nullptr
1477 Записывает в Def->Inputs значение { TEXT("A"), TEXT("B"), TEXT("C") }
1479 Объявляет — FRigMapperMathFeature Feature(TEXT("MathFeature"));
1480 Записывает в Feature.Operation значение Op
1481 Записывает в Feature.Inputs значение InMathInputs
1482 Вызывает Def->Features.MathOps.Add(Feature)
1484 Объявляет — TMap<FString, FString> Outputs;
1485 Вызывает Outputs.Add(TEXT("OutVal"), TEXT("MathFeature"))
1486 Записывает в Def->Outputs значение Outputs
1487 Записывает в Def->NullOutputs значение {}
1488 Возвращает Def
```

<a id="sym-214732"></a>

## FRigMapperMathOpTest::RunTest::__anon457368eb0202

Plugins/Experimental/Animation/RigMapper/Source/RigMapperDeveloper/Private/Tests/RigMapperTests.cpp, строка 1492 · function

```
FRigMapperMathInput FRigMapperMathOpTest::RunTest::__anon457368eb0202(const FString& NodeName)
```

Лямбда AST · строки 1492–1497

```
1491 Захват лямбды — []
1493 Объявляет — FRigMapperMathInput In;
1494 Записывает в In.NodeName значение NodeName
1495 Записывает в In.ConstantValue значение 0.0
1496 Возвращает In
```

<a id="sym-214733"></a>

## FRigMapperMathOpTest::RunTest::__anon457368eb0302

Plugins/Experimental/Animation/RigMapper/Source/RigMapperDeveloper/Private/Tests/RigMapperTests.cpp, строка 1500 · function

```
FRigMapperMathInput FRigMapperMathOpTest::RunTest::__anon457368eb0302(double ConstantValue)
```

Лямбда AST · строки 1500–1505

```
1499 Захват лямбды — []
1501 Объявляет — FRigMapperMathInput In;
1502 Записывает в In.NodeName значение FString()
1503 Записывает в In.ConstantValue значение ConstantValue
1504 Возвращает In
```

<a id="sym-214734"></a>

## FRigMapperMathOpTest::RunTest::__anon457368eb0402

Plugins/Experimental/Animation/RigMapper/Source/RigMapperDeveloper/Private/Tests/RigMapperTests.cpp, строка 1510 · function

```
bool FRigMapperMathOpTest::RunTest::__anon457368eb0402(URigMapperDefinition* InDef, const TMap<FString, double>& InInputs, double& OutValue)
```

Лямбда AST · строки 1510–1527

```
1509 Захват лямбды — [this]
1511 Объявляет — TArray<URigMapperDefinition*> Definitions = { InDef };
1512 Объявляет — TArray<TSharedPtr<FacialRigMapping::FRigMapper>> RigMappers;
1513 Объявляет — TArray<FRigMapperIndexMap> IndexMaps;
1514 Если (!InitializeRigMapping(Definitions, RigMappers, IndexMaps))
1516   Возвращает false
1518 Объявляет — TMap<FString, double> Outputs;
1519 Вызывает EvaluateRigMapping(InInputs, IndexMaps, RigMappers, Outputs)
1520 Объявляет — const double* Found = Outputs.Find(TEXT("OutVal"));
1521 Если (!Found)
1523   Возвращает false
1525 Записывает в OutValue значение *Found
1526 Возвращает true
```

<a id="sym-214735"></a>

## FRigMapperDeveloperModule::StartupModule

Plugins/Experimental/Animation/RigMapper/Source/RigMapperDeveloper/Public/RigMapperDeveloperModule.h, строка 15 · prototype

```
void FRigMapperDeveloperModule::StartupModule()
```

[Разбор связанной реализации](symbols-0215.md#sym-214710)

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-214736"></a>

## FRigMapperDeveloperModule::ShutdownModule

Plugins/Experimental/Animation/RigMapper/Source/RigMapperDeveloper/Public/RigMapperDeveloperModule.h, строка 16 · prototype

```
void FRigMapperDeveloperModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0215.md#sym-214711)

<a id="sym-214737"></a>

## UAnimGraphNode_RigMapper::UAnimGraphNode_RigMapper

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/AnimGraphNode_RigMapper.cpp, строка 9 · function

```
UAnimGraphNode_RigMapper::UAnimGraphNode_RigMapper(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–11

```
9 Инициализирует — : Super(ObjectInitializer)
10 Пустое тело функции.
```

<a id="sym-214738"></a>

## UAnimGraphNode_RigMapper::GetNodeTitle

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/AnimGraphNode_RigMapper.cpp, строка 13 · function

```
FText UAnimGraphNode_RigMapper::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "RigMapper", "Rig Mapper". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает LOCTEXT("RigMapper", "Rig Mapper")
```

<a id="sym-214739"></a>

## UAnimGraphNode_RigMapper::GetTooltipText

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/AnimGraphNode_RigMapper.cpp, строка 18 · function

```
FText UAnimGraphNode_RigMapper::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_RigMapper_ToolTip", "Evaluates an output pose from the current pose using a control rig backward solve and a set of operations configured in a Json file". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает LOCTEXT("AnimGraphNode_RigMapper_ToolTip", "Evaluates an output pose from the current pose using a control rig backward solve and a set of operations configured in a Json file")
```

<a id="sym-214740"></a>

## UAnimGraphNode_RigMapper::GetMenuCategory

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/AnimGraphNode_RigMapper.cpp, строка 23 · function

```
FText UAnimGraphNode_RigMapper::GetMenuCategory() const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_RigMapper_Category", "Animation|Poses". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает LOCTEXT("AnimGraphNode_RigMapper_Category", "Animation|Poses")
```

<a id="sym-214741"></a>

## UAnimGraphNode_RigMapper::GetNodeBodyTintColor

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/AnimGraphNode_RigMapper.cpp, строка 28 · function

```
FLinearColor UAnimGraphNode_RigMapper::GetNodeBodyTintColor() const
```

Возвращает результат FLinearColor с аргументами FColor::Emerald. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает FLinearColor(FColor::Emerald)
```

<a id="sym-214742"></a>

## UAnimGraphNode_RigMapper::ValidateAnimNodeDuringCompilation

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/AnimGraphNode_RigMapper.cpp, строка 33 · function

```
void UAnimGraphNode_RigMapper::ValidateAnimNodeDuringCompilation(USkeleton * ForSkeleton,FCompilerResultsLog & MessageLog)
```

Передаёт управление Super::ValidateAnimNodeDuringCompilation с аргументами ForSkeleton, MessageLog. Сам вызов записан как отдельная инструкция.

AST · строки 33–38

```
37 Вызывает Super::ValidateAnimNodeDuringCompilation(ForSkeleton, MessageLog)
```

<a id="sym-214743"></a>

## UAnimGraphNode_RigMapper::GetEditorMode

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/AnimGraphNode_RigMapper.cpp, строка 40 · function

```
FEditorModeID UAnimGraphNode_RigMapper::GetEditorMode() const
```

Возвращает результат Super::GetEditorMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–44

```
43 Возвращает Super::GetEditorMode()
```

<a id="sym-214744"></a>

## UAnimGraphNode_RigMapper::SupportsAssetClass

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/AnimGraphNode_RigMapper.cpp, строка 46 · function

```
EAnimAssetHandlerType UAnimGraphNode_RigMapper::SupportsAssetClass(const UClass * AssetClass) const
```

AST · строки 46–59

```
58 Возвращает EAnimAssetHandlerType::NotSupported
```

<a id="sym-214745"></a>

## UAnimGraphNode_RigMapper::CopyNodeDataToPreviewNode

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/AnimGraphNode_RigMapper.cpp, строка 61 · function

```
void UAnimGraphNode_RigMapper::CopyNodeDataToPreviewNode(FAnimNode_Base * InPreviewNode)
```

AST · строки 61–64

```
62 Пустое тело функции.
```

<a id="sym-214746"></a>

## UAnimGraphNode_RigMapper::PostEditChangeProperty

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/AnimGraphNode_RigMapper.cpp, строка 66 · function

```
void UAnimGraphNode_RigMapper::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 66–85

```
68 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
70 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
71 Если (PropertyName == GET_MEMBER_NAME_CHECKED(FAnimNode_RigMapper, Definitions))
73   Объявляет — USkeletalMesh* TargetMesh = nullptr;
74   Если (const UAnimBlueprint* AnimBlueprint = GetAnimBlueprint())
76     Записывает в TargetMesh значение AnimBlueprint->GetPreviewMesh()
77     Если (!TargetMesh && AnimBlueprint->TargetSkeleton)
79       Записывает в TargetMesh значение AnimBlueprint->TargetSkeleton->GetPreviewMesh()
82   Вызывает Node.InitializeRigMapping(TargetMesh)
83   Вызывает ReconstructNode()
```

<a id="sym-214747"></a>

## FRigMapperDefinitionAssetTypeActions::GetSupportedClass

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionAssetTypeActions.cpp, строка 10 · function

```
UClass * FRigMapperDefinitionAssetTypeActions::GetSupportedClass() const
```

Возвращает результат URigMapperDefinition::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает URigMapperDefinition::StaticClass()
```

<a id="sym-214748"></a>

## FRigMapperDefinitionAssetTypeActions::GetName

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionAssetTypeActions.cpp, строка 15 · function

```
FText FRigMapperDefinitionAssetTypeActions::GetName() const
```

Возвращает результат LOCTEXT с аргументами "FRigMapperDefinitionAssetTypeActionsName", "Rig Mapper Definition". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает LOCTEXT("FRigMapperDefinitionAssetTypeActionsName", "Rig Mapper Definition")
```

<a id="sym-214749"></a>

## FRigMapperDefinitionAssetTypeActions::GetTypeColor

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionAssetTypeActions.cpp, строка 20 · function

```
FColor FRigMapperDefinitionAssetTypeActions::GetTypeColor() const
```

AST · строки 20–23

```
22 Возвращает FColor::Yellow
```

<a id="sym-214750"></a>

## FRigMapperDefinitionAssetTypeActions::GetCategories

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionAssetTypeActions.cpp, строка 25 · function

```
uint32 FRigMapperDefinitionAssetTypeActions::GetCategories()
```

AST · строки 25–28

```
27 Возвращает EAssetTypeCategories::Animation
```

<a id="sym-214751"></a>

## FRigMapperDefinitionAssetTypeActions::OpenAssetEditor

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionAssetTypeActions.cpp, строка 30 · function

```
void FRigMapperDefinitionAssetTypeActions::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<IToolkitHost> ToolkitHost)
```

AST · строки 30–42

```
32 Объявляет — const EToolkitMode::Type Mode = ToolkitHost.IsValid() ? EToolkitMode::WorldCentric : EToolkitMode::Standalone;
34 Перебор — for (UObject* Obj : InObjects)
36   Если (URigMapperDefinition* Definition = Cast<URigMapperDefinition>(Obj))
38     Объявляет — const TSharedRef<FRigMapperDefinitionEditorToolkit> EditorToolkit = MakeShareable(new FRigMapperDefinitionEditorToolkit);
39     Вызывает EditorToolkit->Initialize(Definition, Mode, ToolkitHost)
```

<a id="sym-214752"></a>

## FRigMapperDefinitionAssetTypeActions::GetSupportedClass

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionAssetTypeActions.h, строка 16 · prototype

```
UE_API UClass * FRigMapperDefinitionAssetTypeActions::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0215.md#sym-214747)

<a id="sym-214753"></a>

## FRigMapperDefinitionAssetTypeActions::GetName

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionAssetTypeActions.h, строка 17 · prototype

```
UE_API FText FRigMapperDefinitionAssetTypeActions::GetName() const
```

[Разбор связанной реализации](symbols-0215.md#sym-214748)

<a id="sym-214754"></a>

## FRigMapperDefinitionAssetTypeActions::GetTypeColor

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionAssetTypeActions.h, строка 18 · prototype

```
UE_API FColor FRigMapperDefinitionAssetTypeActions::GetTypeColor() const
```

[Разбор связанной реализации](symbols-0215.md#sym-214749)

<a id="sym-214755"></a>

## FRigMapperDefinitionAssetTypeActions::GetCategories

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionAssetTypeActions.h, строка 19 · prototype

```
UE_API uint32 FRigMapperDefinitionAssetTypeActions::GetCategories()
```

[Разбор связанной реализации](symbols-0215.md#sym-214750)

<a id="sym-214756"></a>

## FRigMapperDefinitionAssetTypeActions::OpenAssetEditor

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionAssetTypeActions.h, строка 20 · prototype

```
UE_API void FRigMapperDefinitionAssetTypeActions::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<IToolkitHost> EditWithinLevelEditor)
```

[Разбор связанной реализации](symbols-0215.md#sym-214751)

<a id="sym-214757"></a>

## FRigMapperDefinitionEditorToolkit::Initialize

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionEditorToolkit.cpp, строка 38 · function

```
void FRigMapperDefinitionEditorToolkit::Initialize(URigMapperDefinition * InDefinition,EToolkitMode::Type InMode,TSharedPtr<IToolkitHost> InToolkitHost)
```

AST · строки 38–104

```
40 Записывает в Definition значение InDefinition
41 Если (Definition)
43   Объявляет — URigMapperDefinitionEditorGraph* Graph = Cast<URigMapperDefinitionEditorGraph>(Definition->EditorGraph);
44   Если (!Graph)
46     Записывает в Graph значение NewObject<URigMapperDefinitionEditorGraph>(Definition, NAME_None, RF_Transactional)
47     Записывает в Definition->EditorGraph значение Graph
48     Вызывает Definition->MarkPackageDirty()
49     Вызывает Graph->Initialize(Definition)
50     Вызывает Graph->RebuildGraph()
51     Вызывает Graph->LayoutNodes()
53   Иначе
55     Вызывает Graph->Initialize(Definition)
56     Вызывает Graph->RebuildNodeMaps()
64 Объявляет — const TSharedRef<FTabManager::FLayout> Layout = FTabManager::NewLayout("Standalone_RigMapperDefinitionEditor_Layout_v1") ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->AddTab(DefinitionEditorStructureTabId, ETabState::OpenedTab) ->SetSizeCoefficient(0.2f) ) ->Split ( FTabManager::NewStack() ->SetHideTabWell(true) ->AddTab(DefinitionEditorGraphTabId, ETabState::OpenedTab) ->SetSizeCoefficient(0.6f) ) ->Split ( FTabManager::NewStack() ->AddTab(DefinitionEditorDetailsTabId, ETabState::OpenedTab) ->SetSizeCoefficient(0.2f) ) ) );
93 Вызывает InitAssetEditor( InMode, InToolkitHost, FRigMapperEditorModule::AppIdentifier, Layout, true /*bCreateDefaultStandaloneMenu*/, true /*bCreateDefaultToolbar*/, InDefinition )
103 Вызывает FRigMapperEditorModule::RegisterRigMapperDefinitionToolbarEntries()
```

<a id="sym-214758"></a>

## FRigMapperDefinitionEditorToolkit::OnClose

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionEditorToolkit.cpp, строка 106 · function

```
void FRigMapperDefinitionEditorToolkit::OnClose()
```

AST · строки 106–151

```
109 Если (Definition)
112   Если (URigMapperDefinitionEditorGraph* Graph = Cast<URigMapperDefinitionEditorGraph>(Definition->EditorGraph))
114     Вызывает Graph->ApplyToDefinition()
115     Вызывает Graph->OnGraphStructureUpdated.RemoveAll(this)
118     Объявляет — FRigMapperValidationContext Context;
119     Объявляет — const bool bValid = Definition->Validate(&Context);
120     Вызывает Definition->InvalidateCache()
123     Вызывает Definition->LogAll(Context)
126     Если (Context.HasErrors())
128       Объявляет — FMessageLog MessageLog("RigMapperEditor");
129       Перебор — for (const FRigMapperValidationMessage& Msg : Context.Messages)
131         Если (Msg.Severity == ERigMapperValidationSeverity::Error)
133           Вызывает MessageLog.Error(FText::FromString(Msg.Message))
135         Иначе
137           Вызывает MessageLog.Warning(FText::FromString(Msg.Message))
140       Объявляет — FFormatNamedArguments Arguments;
141       Вызывает Arguments.Add(TEXT("ObjectName"), FText::FromString(Definition->GetName()))
142       Вызывает MessageLog.Error(FText::Format(LOCTEXT("RigMapperEditorActions_ValidateFailed", "Failed to validate definition \"{ObjectName}\". See output log for more details"), Arguments))
143       Вызывает MessageLog.Open(EMessageSeverity::Error)
147 Если (DetailsView)
149   Вызывает DetailsView->OnFinishedChangingProperties().Clear()
```

<a id="sym-214759"></a>

## FRigMapperDefinitionEditorToolkit::RegisterTabSpawners

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionEditorToolkit.cpp, строка 153 · function

```
void FRigMapperDefinitionEditorToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 153–173

```
155 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("RigMapperDefinitionEditorTabGroup", "Rig Mapper Definition Editor"))
157 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
159 Вызывает InTabManager->RegisterTabSpawner(DefinitionEditorGraphTabId, FOnSpawnTab::CreateSP(this, &FRigMapperDefinitionEditorToolkit::SpawnGraphTab)) .SetDisplayName(LOCTEXT("RigMapperDefinitionEditorGraphViewName","Graph")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.EventGraph_16x"))
164 Вызывает InTabManager->RegisterTabSpawner(DefinitionEditorStructureTabId, FOnSpawnTab::CreateSP(this, &FRigMapperDefinitionEditorToolkit::SpawnStructureTab)) .SetDisplayName(LOCTEXT("RigMapperDefinitionEditorStructureViewName", "Structure")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.Tabs.Palette"))
169 Вызывает InTabManager->RegisterTabSpawner(DefinitionEditorDetailsTabId, FOnSpawnTab::CreateSP(this, &FRigMapperDefinitionEditorToolkit::SpawnDetailsTab)) .SetDisplayName(LOCTEXT("RigMapperDefinitionEditorDetailsViewName", "Details")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
```

<a id="sym-214760"></a>

## FRigMapperDefinitionEditorToolkit::UnregisterTabSpawners

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionEditorToolkit.cpp, строка 175 · function

```
void FRigMapperDefinitionEditorToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 175–180

```
177 Вызывает InTabManager->UnregisterTabSpawner(DefinitionEditorGraphTabId)
178 Вызывает InTabManager->UnregisterTabSpawner(DefinitionEditorStructureTabId)
179 Вызывает InTabManager->UnregisterTabSpawner(DefinitionEditorDetailsTabId)
```

<a id="sym-214761"></a>

## FRigMapperDefinitionEditorToolkit::GetToolkitFName

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionEditorToolkit.cpp, строка 182 · function

```
FName FRigMapperDefinitionEditorToolkit::GetToolkitFName() const
```

Возвращает результат FName с аргументами "RigMapperDefinitionEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–185

```
184 Возвращает FName("RigMapperDefinitionEditor")
```

<a id="sym-214762"></a>

## FRigMapperDefinitionEditorToolkit::GetBaseToolkitName

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionEditorToolkit.cpp, строка 187 · function

```
FText FRigMapperDefinitionEditorToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "RigMapperDefinitionEditorToolkitBaseToolkitName", "Rig Mapper Definition Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–190

```
189 Возвращает LOCTEXT("RigMapperDefinitionEditorToolkitBaseToolkitName", "Rig Mapper Definition Editor")
```

<a id="sym-214763"></a>

## FRigMapperDefinitionEditorToolkit::GetWorldCentricTabPrefix

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionEditorToolkit.cpp, строка 192 · function

```
FString FRigMapperDefinitionEditorToolkit::GetWorldCentricTabPrefix() const
```

AST · строки 192–195

```
194 Возвращает "Rig Mapper Definition "
```

<a id="sym-214764"></a>

## FRigMapperDefinitionEditorToolkit::GetWorldCentricTabColorScale

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionEditorToolkit.cpp, строка 197 · function

```
FLinearColor FRigMapperDefinitionEditorToolkit::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами  0.0f, 0.1f, 0.2f, 0.5f . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–200

```
199 Возвращает FLinearColor( 0.0f, 0.1f, 0.2f, 0.5f )
```

<a id="sym-214765"></a>

## FRigMapperDefinitionEditorToolkit::SaveAsset_Execute

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionEditorToolkit.cpp, строка 202 · function

```
void FRigMapperDefinitionEditorToolkit::SaveAsset_Execute()
```

AST · строки 202–229

```
204 Если (GraphEditor)
206   Если (URigMapperDefinitionEditorGraph* Graph = Cast<URigMapperDefinitionEditorGraph>(GraphEditor->GetEditorGraphObject()))
209     Вызывает Graph->ApplyToDefinition()
211     Если (Definition)
213       Объявляет — FRigMapperValidationContext Context;
214       Объявляет — const bool bValid = Definition->Validate(&Context);
215       Вызывает Definition->InvalidateCache()
218       Вызывает Definition->LogAll(Context)
219       Если (TSharedPtr<SRigMapperValidationBanner> Banner = GraphEditor->GetValidationBanner())
221         Вызывает Banner->SetValidationResult(Context)
228 Вызывает FAssetEditorToolkit::SaveAsset_Execute()
```

<a id="sym-214766"></a>

## FRigMapperDefinitionEditorToolkit::SpawnGraphTab

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionEditorToolkit.cpp, строка 231 · function

```
TSharedRef<SDockTab> FRigMapperDefinitionEditorToolkit::SpawnGraphTab(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 231–252

```
233 Вызывает check(Definition)
236 Записывает в GraphEditor значение SNew(SRigMapperDefinitionGraphEditor, Definition)
238 Вызывает GraphEditor->OnSelectionChanged.BindRaw(this, &FRigMapperDefinitionEditorToolkit::HandleGraphSelectionChanged)
239 Если (URigMapperDefinitionEditorGraph* Graph = Cast<URigMapperDefinitionEditorGraph>(Definition->EditorGraph))
242   Вызывает Graph->OnGraphStructureUpdated.AddRaw(this, &FRigMapperDefinitionEditorToolkit::HandleGraphStructureUpdated)
244 Записывает в GraphTab значение SNew(SDockTab) .TabColorScale(GetTabColorScale()) .Label(LOCTEXT("RigMapperDefinitionEditorToolkitGraphTab", "Graph")) [ GraphEditor.ToSharedRef() ]
251 Возвращает GraphTab.ToSharedRef()
```

<a id="sym-214767"></a>

## FRigMapperDefinitionEditorToolkit::HandleGraphStructureUpdated

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionEditorToolkit.cpp, строка 255 · function

```
void FRigMapperDefinitionEditorToolkit::HandleGraphStructureUpdated()
```

AST · строки 255–261

```
257 Если (StructureView)
259   Вызывает StructureView->RebuildTree()
```

<a id="sym-214768"></a>

## FRigMapperDefinitionEditorToolkit::FDetailsViewCustomization::MakeInstance

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionEditorToolkit.cpp, строка 263 · function

```
TSharedRef<IDetailCustomization> FRigMapperDefinitionEditorToolkit::FDetailsViewCustomization::MakeInstance()
```

Границы Ctags · строки 263–266

```
265 Возвращает MakeShared<FDetailsViewCustomization>()
```

<a id="sym-214769"></a>

## FRigMapperDefinitionEditorToolkit::FDetailsViewCustomization::CustomizeDetails

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionEditorToolkit.cpp, строка 268 · function

```
void FRigMapperDefinitionEditorToolkit::FDetailsViewCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

Границы Ctags · строки 268–276

```
270 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
271 Вызывает DetailLayout.GetObjectsBeingCustomized(Objects)
273 Вызывает DetailLayout.EditCategory("Animation|Rig Mapper", LOCTEXT("RigMapperDefinitionElements", "Elements"))
274 Вызывает DetailLayout.HideCategory("Animation")
275 Вызывает DetailLayout.HideCategory("Rig Mapper")
```

<a id="sym-214770"></a>

## FRigMapperDefinitionEditorToolkit::SpawnDetailsTab

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionEditorToolkit.cpp, строка 278 · function

```
TSharedRef<SDockTab> FRigMapperDefinitionEditorToolkit::SpawnDetailsTab(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 278–304

```
280 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
282 Объявляет — FDetailsViewArgs DetailsViewArgs;
283 Записывает в DetailsViewArgs.bAllowSearch значение false
284 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
285 Записывает в DetailsViewArgs.bHideSelectionTip значение true
286 Записывает в DetailsViewArgs.bShowOptions значение false
287 Записывает в DetailsViewArgs.bAllowMultipleTopLevelObjects значение false
289 Записывает в DetailsView значение PropertyModule.CreateDetailView(DetailsViewArgs)
291 Если (Definition)
293   Вызывает Definition->SetFlags(RF_Transactional)
296 Объявляет — TSharedRef<SDockTab> DockTab = SNew(SDockTab) .TabColorScale(GetTabColorScale()) .Label(LOCTEXT("ToolkitDetailsTab", "Details")) [ DetailsView.ToSharedRef() ];
303 Возвращает DockTab
```

<a id="sym-214771"></a>

## FRigMapperDefinitionEditorToolkit::SpawnStructureTab

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionEditorToolkit.cpp, строка 306 · function

```
TSharedRef<SDockTab> FRigMapperDefinitionEditorToolkit::SpawnStructureTab(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 306–321

```
308 Вызывает check(Definition)
309 Объявляет — URigMapperDefinitionEditorGraph* Graph = Cast<URigMapperDefinitionEditorGraph>(Definition->EditorGraph);
310 Записывает в StructureView значение SNew(SRigMapperDefinitionStructureView, Graph)
311 Вызывает StructureView->OnSelectionChanged.BindRaw(this, &FRigMapperDefinitionEditorToolkit::HandleStructureSelectionChanged)
313 Объявляет — TSharedRef<SDockTab> DockTab = SNew(SDockTab) .TabColorScale(GetTabColorScale()) .Label(LOCTEXT("RigMapperDefinitionEditorToolkitStructureTab", "Structure")) [ StructureView.ToSharedRef() ];
320 Возвращает DockTab
```

<a id="sym-214772"></a>

## FRigMapperDefinitionEditorToolkit::HandleIsPropertyVisible

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionEditorToolkit.cpp, строка 324 · function

```
bool FRigMapperDefinitionEditorToolkit::HandleIsPropertyVisible(const FPropertyAndParent & PropertyAndParent)
```

AST · строки 324–345

```
326 Объявляет — const int32 ArrayIndex = PropertyAndParent.ArrayIndex;
327 Объявляет — const FName PropertyName = PropertyAndParent.Property.GetFName();
329 Если (StructureView->IsSelectionEmpty())
331   Возвращает true
334 Если (PropertyAndParent.ParentProperties.Num() > 2)
336   Возвращает true
344 Возвращает true
```

<a id="sym-214773"></a>

## FRigMapperDefinitionEditorToolkit::HandleGraphSelectionChanged

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionEditorToolkit.cpp, строка 347 · function

```
void FRigMapperDefinitionEditorToolkit::HandleGraphSelectionChanged(const TSet<UObject * > & Nodes)
```

AST · строки 347–393

```
349 Если (!StructureView || !DetailsView)
351   Завершает вызов без значения
354 Вызывает StructureView->ClearSelection()
355 Вызывает DetailsView->SetObject(nullptr)
356 Записывает в SelectedGraphNode значение nullptr
357 Перебор — for (const UObject* ObjectNode : Nodes)
359   Если (const URigMapperDefinitionEditorGraphNode* Node = Cast<URigMapperDefinitionEditorGraphNode>(ObjectNode))
361     Вызывает StructureView->SelectNode(Node->NodeName, Node->GetNodeType(), true)
362     Если (Nodes.Num() == 1)
364       Записывает в SelectedGraphNode значение const_cast<URigMapperDefinitionEditorGraphNode*>(Node)
365       Вызывает DetailsView->SetObject(SelectedGraphNode.Get())
366       Вызывает DetailsView->OnFinishedChangingProperties().Clear()
367       Вызывает DetailsView->OnFinishedChangingProperties().AddRaw( this, &FRigMapperDefinitionEditorToolkit::HandleNodePropertyChanged)
371   Иначе
371     Если (const URigMapperCommentNode* CommentNode = Cast<URigMapperCommentNode>(ObjectNode))
373       Если (Nodes.Num() == 1)
375         Вызывает DetailsView->SetObject(const_cast<URigMapperCommentNode*>(CommentNode))
376         Вызывает DetailsView->OnFinishedChangingProperties().Clear()
377         Вызывает DetailsView->OnFinishedChangingProperties().AddRaw( this, &FRigMapperDefinitionEditorToolkit::HandleNodePropertyChanged)
383 Если (GraphTab.IsValid())
385   Вызывает FGlobalTabmanager::Get()->SetActiveTab(GraphTab)
388 Вызывает FSlateApplication::Get().ClearKeyboardFocus(EFocusCause::SetDirectly)
389 Если (GraphEditor)
391   Вызывает GraphEditor->CaptureKeyboard()
```

<a id="sym-214774"></a>

## FRigMapperDefinitionEditorToolkit::HandleStructureSelectionChanged

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionEditorToolkit.cpp, строка 395 · function

```
void FRigMapperDefinitionEditorToolkit::HandleStructureSelectionChanged(ESelectInfo::Type SelectInfo,TArray<FString> SelectedInputs,TArray<FString> SelectedFeatures,TArray<FString> SelectedOutputs,TArray<FString> SelectedNullOutputs)
```

AST · строки 395–401

```
397 Если (GraphEditor && SelectInfo != ESelectInfo::Direct)
399   Вызывает GraphEditor->SelectNodes(SelectedInputs, SelectedFeatures, SelectedOutputs, SelectedNullOutputs)
400 Операция — ;
```

<a id="sym-214775"></a>

## FRigMapperDefinitionEditorToolkit::HandleNodePropertyChanged

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionEditorToolkit.cpp, строка 403 · function

```
void FRigMapperDefinitionEditorToolkit::HandleNodePropertyChanged(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 403–416

```
407 Если (GraphEditor.IsValid() && SelectedGraphNode.IsValid())
410   Вызывает GraphEditor->RefreshGraphNode(SelectedGraphNode.Get())
411   Если (StructureView)
413     Вызывает StructureView->RebuildTree()
```

<a id="sym-214776"></a>

## FRigMapperDefinitionEditorToolkit::PostUndo

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionEditorToolkit.cpp, строка 418 · function

```
void FRigMapperDefinitionEditorToolkit::PostUndo(bool bSuccess)
```

AST · строки 418–438

```
420 Если (bSuccess && GraphEditor.IsValid())
422   Если (URigMapperDefinitionEditorGraph* Graph = Cast<URigMapperDefinitionEditorGraph>(GraphEditor->GetEditorGraphObject()))
425     Вызывает Graph->RebuildNodeMaps()
426     Вызывает Graph->NotifyGraphChanged()
428   Записывает в SelectedGraphNode значение nullptr
429   Если (DetailsView)
431     Вызывает DetailsView->SetObject(nullptr)
433   Если (StructureView)
435     Вызывает StructureView->RebuildTree()
```

<a id="sym-214777"></a>

## FRigMapperDefinitionEditorToolkit::PostRedo

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionEditorToolkit.cpp, строка 440 · function

```
void FRigMapperDefinitionEditorToolkit::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 440–443

```
442 Вызывает PostUndo(bSuccess)
```

<a id="sym-214778"></a>

## FRigMapperDefinitionEditorToolkit::Initialize

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionEditorToolkit.h, строка 25 · prototype

```
UE_API void FRigMapperDefinitionEditorToolkit::Initialize(URigMapperDefinition * InDefinition,EToolkitMode::Type InMode,TSharedPtr<IToolkitHost> InToolkitHost)
```

[Разбор связанной реализации](symbols-0215.md#sym-214757)

<a id="sym-214779"></a>

## FRigMapperDefinitionEditorToolkit::RegisterTabSpawners

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionEditorToolkit.h, строка 28 · prototype

```
UE_API void FRigMapperDefinitionEditorToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0215.md#sym-214759)

Комментарий исходника

```
~ FAssetEditorToolkit Interface
```

<a id="sym-214780"></a>

## FRigMapperDefinitionEditorToolkit::UnregisterTabSpawners

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionEditorToolkit.h, строка 29 · prototype

```
UE_API void FRigMapperDefinitionEditorToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0215.md#sym-214760)

<a id="sym-214781"></a>

## FRigMapperDefinitionEditorToolkit::GetToolkitFName

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionEditorToolkit.h, строка 30 · prototype

```
UE_API FName FRigMapperDefinitionEditorToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0215.md#sym-214761)

<a id="sym-214782"></a>

## FRigMapperDefinitionEditorToolkit::GetBaseToolkitName

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionEditorToolkit.h, строка 31 · prototype

```
UE_API FText FRigMapperDefinitionEditorToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0215.md#sym-214762)

<a id="sym-214783"></a>

## FRigMapperDefinitionEditorToolkit::GetWorldCentricTabPrefix

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionEditorToolkit.h, строка 32 · prototype

```
UE_API FString FRigMapperDefinitionEditorToolkit::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0215.md#sym-214763)

<a id="sym-214784"></a>

## FRigMapperDefinitionEditorToolkit::GetWorldCentricTabColorScale

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionEditorToolkit.h, строка 33 · prototype

```
UE_API FLinearColor FRigMapperDefinitionEditorToolkit::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0215.md#sym-214764)

<a id="sym-214785"></a>

## FRigMapperDefinitionEditorToolkit::SaveAsset_Execute

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionEditorToolkit.h, строка 34 · prototype

```
UE_API void FRigMapperDefinitionEditorToolkit::SaveAsset_Execute()
```

[Разбор связанной реализации](symbols-0215.md#sym-214765)

<a id="sym-214786"></a>

## FRigMapperDefinitionEditorToolkit::PostUndo

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionEditorToolkit.h, строка 38 · prototype

```
UE_API void FRigMapperDefinitionEditorToolkit::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0215.md#sym-214776)

Комментарий исходника

```
~ FSelfRegisteringEditorUndoClient Interface
```

<a id="sym-214787"></a>

## FRigMapperDefinitionEditorToolkit::PostRedo

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionEditorToolkit.h, строка 39 · prototype

```
UE_API void FRigMapperDefinitionEditorToolkit::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0215.md#sym-214777)

<a id="sym-214788"></a>

## FRigMapperDefinitionEditorToolkit::GetGraphEditorWidget

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionEditorToolkit.h, строка 42 · function

```
TSharedPtr<SRigMapperDefinitionGraphEditor> FRigMapperDefinitionEditorToolkit::GetGraphEditorWidget() const
```

AST · строки 42–45

```
44 Возвращает GraphEditor
```

<a id="sym-214789"></a>

## FRigMapperDefinitionEditorToolkit::FDetailsViewCustomization::MakeInstance

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionEditorToolkit.h, строка 51 · prototype

```
TSharedRef<IDetailCustomization> FRigMapperDefinitionEditorToolkit::FDetailsViewCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0215.md#sym-214768)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-214790"></a>

## FRigMapperDefinitionEditorToolkit::FDetailsViewCustomization::FDetailsViewCustomization

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionEditorToolkit.h, строка 53 · function

```
FRigMapperDefinitionEditorToolkit::FDetailsViewCustomization::FDetailsViewCustomization()
```

AST · строки 53–54

```
54 Пустое тело функции.
```

<a id="sym-214791"></a>

## FRigMapperDefinitionEditorToolkit::FDetailsViewCustomization::CustomizeDetails

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionEditorToolkit.h, строка 57 · prototype

```
void FRigMapperDefinitionEditorToolkit::FDetailsViewCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0215.md#sym-214769)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-214792"></a>

## FRigMapperDefinitionEditorToolkit::OnClose

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionEditorToolkit.h, строка 61 · prototype

```
void FRigMapperDefinitionEditorToolkit::OnClose()
```

[Разбор связанной реализации](symbols-0215.md#sym-214758)

<a id="sym-214793"></a>

## FRigMapperDefinitionEditorToolkit::SpawnGraphTab

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionEditorToolkit.h, строка 64 · prototype

```
UE_API TSharedRef<SDockTab> FRigMapperDefinitionEditorToolkit::SpawnGraphTab(const FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0215.md#sym-214766)

<a id="sym-214794"></a>

## FRigMapperDefinitionEditorToolkit::SpawnDetailsTab

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionEditorToolkit.h, строка 65 · prototype

```
UE_API TSharedRef<SDockTab> FRigMapperDefinitionEditorToolkit::SpawnDetailsTab(const FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0215.md#sym-214770)

<a id="sym-214795"></a>

## FRigMapperDefinitionEditorToolkit::SpawnStructureTab

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionEditorToolkit.h, строка 66 · prototype

```
UE_API TSharedRef<SDockTab> FRigMapperDefinitionEditorToolkit::SpawnStructureTab(const FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0215.md#sym-214771)

<a id="sym-214796"></a>

## FRigMapperDefinitionEditorToolkit::HandleIsPropertyVisible

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionEditorToolkit.h, строка 68 · prototype

```
UE_API bool FRigMapperDefinitionEditorToolkit::HandleIsPropertyVisible(const FPropertyAndParent & PropertyAndParent)
```

[Разбор связанной реализации](symbols-0215.md#sym-214772)

<a id="sym-214797"></a>

## FRigMapperDefinitionEditorToolkit::HandleNodePropertyChanged

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionEditorToolkit.h, строка 69 · prototype

```
UE_API void FRigMapperDefinitionEditorToolkit::HandleNodePropertyChanged(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0215.md#sym-214775)

<a id="sym-214798"></a>

## FRigMapperDefinitionEditorToolkit::HandleGraphStructureUpdated

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionEditorToolkit.h, строка 70 · prototype

```
UE_API void FRigMapperDefinitionEditorToolkit::HandleGraphStructureUpdated()
```

[Разбор связанной реализации](symbols-0215.md#sym-214767)

<a id="sym-214799"></a>

## FRigMapperDefinitionEditorToolkit::HandleGraphSelectionChanged

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionEditorToolkit.h, строка 71 · prototype

```
UE_API void FRigMapperDefinitionEditorToolkit::HandleGraphSelectionChanged(const TSet<UObject * > & Nodes)
```

[Разбор связанной реализации](symbols-0215.md#sym-214773)

<a id="sym-214800"></a>

## FRigMapperDefinitionEditorToolkit::HandleStructureSelectionChanged

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperDefinitionEditorToolkit.h, строка 73 · prototype

```
UE_API void FRigMapperDefinitionEditorToolkit::HandleStructureSelectionChanged(ESelectInfo::Type SelectInfo,TArray<FString> SelectedInputs,TArray<FString> SelectedFeatures,TArray<FString> SelectedOutputs,TArray<FString> SelectedNullOutputs)
```

[Разбор связанной реализации](symbols-0215.md#sym-214774)

<a id="sym-214801"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogRigMapperEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-214802"></a>

## FRigMapperEditorModule::StartupModule

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorModule.cpp, строка 54 · function

```
void FRigMapperEditorModule::StartupModule()
```

AST · строки 54–82

```
56 Вызывает RegisterSlateStyle()
58 Если (FModuleManager::Get().IsModuleLoaded("AssetTools"))
61   Записывает в RigMapperDefinitionAssetTypeActions значение MakeShared<FRigMapperDefinitionAssetTypeActions>()
62   Записывает в RigMapperLinkedDefinitionsAssetTypeActions значение MakeShared<FRigMapperLinkedDefinitionsAssetTypeActions>()
64   Вызывает FAssetToolsModule::GetModule().Get().RegisterAssetTypeActions(RigMapperDefinitionAssetTypeActions.ToSharedRef())
65   Вызывает FAssetToolsModule::GetModule().Get().RegisterAssetTypeActions(RigMapperLinkedDefinitionsAssetTypeActions.ToSharedRef())
68 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
70 Вызывает RegisterRigMapperDefinitionContextMenuEntries()
71 Вызывает RegisterRigMapperDefinitionToolbarEntries()
72 Вызывает RegisterRigMapperLinkedDefinitionsContextMenuEntries()
73 Вызывает RegisterRigMapperLinkedDefinitionsToolbarEntries()
75 Вызывает FRigMapperGraphCommands::Register()
77 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
78 Вызывает MessageLogModule.RegisterLogListing(MessageLogIdentifier, LOCTEXT("RigMapperEditorMessageLog", "Rig Mapper"))
80 Записывает в RigMapperDefinitionGraphEditorNodeFactory значение MakeShareable(new URigMapperDefinitionEditorGraphNode::NodeFactory())
81 Вызывает FEdGraphUtilities::RegisterVisualNodeFactory(RigMapperDefinitionGraphEditorNodeFactory)
```

<a id="sym-214803"></a>

## FRigMapperEditorModule::ShutdownModule

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorModule.cpp, строка 84 · function

```
void FRigMapperEditorModule::ShutdownModule()
```

AST · строки 84–103

```
86 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*Style.Get())
87 Вызывает Style.Reset()
89 Если (FModuleManager::Get().IsModuleLoaded("AssetTools"))
91   Вызывает FAssetToolsModule::GetModule().Get().UnregisterAssetTypeActions(RigMapperDefinitionAssetTypeActions.ToSharedRef())
94 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
95 Вызывает MessageLogModule.UnregisterLogListing(MessageLogIdentifier)
97 Если (RigMapperDefinitionGraphEditorNodeFactory.IsValid())
99   Вызывает FEdGraphUtilities::UnregisterVisualNodeFactory(RigMapperDefinitionGraphEditorNodeFactory)
102 Вызывает FRigMapperGraphCommands::Unregister()
```

<a id="sym-214804"></a>

## FRigMapperEditorModule::RegisterSlateStyle

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorModule.cpp, строка 105 · function

```
void FRigMapperEditorModule::RegisterSlateStyle()
```

AST · строки 105–126

```
107 Записывает в Style значение MakeShareable(new FSlateStyleSet("RigMapperEditorStyle"))
108 Вызывает Style->SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
109 Вызывает Style->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
111 Вызывает Style->Set("ClassIcon.RigMapperDefinition", new FSlateVectorImageBrush( Style->RootToContentDir("Starship/Common/Blueprint", TEXT(".svg")), FVector2D(16.0f, 16.0f)))
114 Вызывает Style->Set("ClassThumbnail.RigMapperDefinition", new FSlateVectorImageBrush( Style->RootToContentDir("Starship/Common/Blueprint", TEXT(".svg")) , FVector2D(64.0f, 64.0f)))
118 Вызывает Style->Set("ClassIcon.RigMapperLinkedDefinitions", new FSlateVectorImageBrush( Style->RootToContentDir("Starship/Common/Struct", TEXT(".svg")), FVector2D(16.0f, 16.0f)))
121 Вызывает Style->Set("ClassThumbnail.RigMapperLinkedDefinitions", new FSlateVectorImageBrush( Style->RootToContentDir("Starship/Common/Struct", TEXT(".svg")) , FVector2D(64.0f, 64.0f)))
125 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*Style.Get())
```

<a id="sym-214805"></a>

## FRigMapperEditorModule::RegisterRigMapperDefinitionContextMenuEntries

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorModule.cpp, строка 128 · function

```
void FRigMapperEditorModule::RegisterRigMapperDefinitionContextMenuEntries()
```

AST · строки 128–156

```
130 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("ContentBrowser.AssetContextMenu.RigMapperDefinition");
132 Объявляет — const FToolMenuInsert SectionInsertLocation("GetAssetActions", EToolMenuInsertType::After);
133 Объявляет — FToolMenuSection& Section = Menu->AddSection("RigMapperActions", LOCTEXT("RigMapperMenuSectionName", "Rig Mapper"), SectionInsertLocation);
135 Вызывает Section.AddMenuEntry( "RigMapperDefinition_LoadFromJson", LOCTEXT("RigMapperDefinitionContextMenu_LoadFromJson_Label", "Load from Json"), LOCTEXT("RigMapperDefinitionContextMenu_LoadFromJson_Tooltip", "Reload this definition from the given json file"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Toolbar.Import"), FToolMenuExecuteAction::CreateStatic(&FRigMapperEditorModule::LoadFromJson, false) )
142 Вызывает Section.AddMenuEntry( "RigMapperDefinition_ExportToJson", LOCTEXT("RigMapperDefinitionContextMenu_ExportToJson_Label", "Export to Json"), LOCTEXT("RigMapperDefinitionContextMenu_ExportToJson_Tooltip", "Export this definition as a json file"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Toolbar.Export"), FToolMenuExecuteAction::CreateStatic(&FRigMapperEditorModule::ExportToJson, false) )
149 Вызывает Section.AddMenuEntry( "RigMapperDefinition_Validate", LOCTEXT("RigMapperDefinitionContextMenu_Validate_Label", "Validate Definition"), LOCTEXT("RigMapperDefinitionContextMenu_Validate_Tooltip", "Check if the definition has any noticable issue"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Validate"), FToolMenuExecuteAction::CreateStatic(&FRigMapperEditorModule::ValidateDefinition, false) )
```

<a id="sym-214806"></a>

## FRigMapperEditorModule::RegisterRigMapperDefinitionToolbarEntries

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorModule.cpp, строка 158 · function

```
void FRigMapperEditorModule::RegisterRigMapperDefinitionToolbarEntries()
```

AST · строки 158–198

```
160 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("AssetEditor.RigMapperDefinitionEditor.ToolBar");
161 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("AssetEditorActions");
163 Вызывает Section.AddMenuEntry( "RigMapperDefinition_LoadFromJson", LOCTEXT("RigMapperDefinitionToolbar_LoadFromJson_Label", "Load"), LOCTEXT("RigMapperDefinitionToolbar_LoadFromJson_Tooltip", "Reload this definition from the given json file"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Toolbar.Import"), FToolMenuExecuteAction::CreateStatic(&FRigMapperEditorModule::LoadFromJson, true) )
170 Вызывает Section.AddMenuEntry( "RigMapperDefinition_ExportToJson", LOCTEXT("RigMapperDefinitionToolbar_ExportToJson_Label", "Export"), LOCTEXT("RigMapperDefinitionToolbar_ExportToJson_Tooltip", "Export this definition as a json file"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Toolbar.Export"), FToolMenuExecuteAction::CreateStatic(&FRigMapperEditorModule::ExportToJson, true) )
177 Вызывает Section.AddMenuEntry( "RigMapperDefinition_Validate", LOCTEXT("RigMapperDefinitionToolbar_Validate_Label", "Validate"), LOCTEXT("RigMapperDefinitionToolbar_Validate_Tooltip", "Check if the definition has any noticable issue"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Validate"), FToolMenuExecuteAction::CreateStatic(&FRigMapperEditorModule::ValidateDefinition, true) )
184 Вызывает Section.AddMenuEntry( "RigMapperDefinition_PopulateInputsFromMesh", LOCTEXT("RigMapperDefinitionToolbar_InputImport_Label", "Populate Inputs from Mesh"), LOCTEXT("RigMapperDefinitionToolbar_InputImport_Tooltip", "Pick a Skeletal Mesh and auto-create Input nodes from its curves and controls"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Plus"), FToolMenuExecuteAction::CreateStatic(&FRigMapperEditorModule::PopulateInputNodesFromMesh, true) )
191 Вызывает Section.AddMenuEntry( "RigMapperDefinition_PopulateOutputsFromMesh", LOCTEXT("RigMapperDefinitionToolbar_OutputImport_Label", "Populate Outputs from Mesh"), LOCTEXT("RigMapperDefinitionToolbar_OutputImport_Tooltip", "Pick a Skeletal Mesh and auto-create Output nodes from its curves and controls"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Plus"), FToolMenuExecuteAction::CreateStatic(&FRigMapperEditorModule::PopulateOutputNodesFromMesh, true) )
```

<a id="sym-214807"></a>

## FRigMapperEditorModule::RegisterRigMapperLinkedDefinitionsContextMenuEntries

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorModule.cpp, строка 201 · function

```
void FRigMapperEditorModule::RegisterRigMapperLinkedDefinitionsContextMenuEntries()
```

AST · строки 201–222

```
203 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("ContentBrowser.AssetContextMenu.RigMapperLinkedDefinitions");
205 Объявляет — const FToolMenuInsert SectionInsertLocation("GetAssetActions", EToolMenuInsertType::After);
206 Объявляет — FToolMenuSection& Section = Menu->AddSection("RigMapperActions", LOCTEXT("RigMapperActionsSectionName", "Rig Mapper"), SectionInsertLocation);
208 Вызывает Section.AddMenuEntry( "RigMapperLinkedDefinitions_Bake", LOCTEXT("RigMapperLinkedDefinitionsContextMenu_Bake_Label", "Bake Definitions"), LOCTEXT("RigMapperLinkedDefinitionsContextMenu_Bake_Tooltip", "The linked definitions will be baked to the output definition"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "AssetEditor.Apply"), FToolMenuExecuteAction::CreateStatic(&FRigMapperEditorModule::BakeDefinitions, false) )
215 Вызывает Section.AddMenuEntry( "RigMapperLinkedDefinitions_Validate", LOCTEXT("RigMapperLinkedDefinitionsContextMenu_Validate_Label", "Validate Linked Definitions"), LOCTEXT("RigMapperLinkedDefinitionsContextMenu_Validate_Tooltip", "Check if the definitions are valid and link together correctly"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Validate"), FToolMenuExecuteAction::CreateStatic(&FRigMapperEditorModule::ValidateLinkedDefinitions, false) )
```

<a id="sym-214808"></a>

## FRigMapperEditorModule::RegisterRigMapperLinkedDefinitionsToolbarEntries

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorModule.cpp, строка 224 · function

```
void FRigMapperEditorModule::RegisterRigMapperLinkedDefinitionsToolbarEntries()
```

AST · строки 224–246

```
226 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("AssetEditor.RigMapperLinkedDefinitionsEditor.ToolBar");
227 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("AssetEditorActions");
231 Вызывает Section.AddEntry(FToolMenuEntry::InitToolBarButton( "RigMapperLinkedDefinitions_Bake", FToolMenuExecuteAction::CreateStatic(&FRigMapperEditorModule::BakeDefinitions, true), LOCTEXT("RigMapperLinkedDefinitionsToolbar_Bake_Label", "Bake"), LOCTEXT("RigMapperLinkedDefinitionsToolbar_Bake_Tooltip", "The linked definitions will be baked to the output definition"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "AssetEditor.Apply") ))
239 Вызывает Section.AddEntry(FToolMenuEntry::InitToolBarButton( "RigMapperLinkedDefinitions_Validate", FToolMenuExecuteAction::CreateStatic(&FRigMapperEditorModule::ValidateLinkedDefinitions, true), LOCTEXT("RigMapperLinkedDefinitionsToolbar_Validate_Label", "Validate"), LOCTEXT("RigMapperLinkedDefinitionsToolbar_Validate_Tooltip", "Check if the definitions are valid and link together correctly"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Validate") ))
```

<a id="sym-214809"></a>

## FRigMapperEditorModule::GetUserPickedPath

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorModule.cpp, строка 248 · function

```
bool FRigMapperEditorModule::GetUserPickedPath(FString & OutPath,bool bImport)
```

AST · строки 248–309

```
250 Объявляет — TArray<FString> Filenames;
251 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
253 Объявляет — bool bOpen;
255 Если (bImport)
257   Объявляет — FString LastRigMapperImportDirectory;
258   Если (!GConfig->GetString(TEXT("RigMapper"), TEXT("LastImportDirectory"), LastRigMapperImportDirectory, GEditorPerProjectIni))
260     Записывает в LastRigMapperImportDirectory значение FEditorDirectories::Get().GetLastDirectory(ELastDirectory::GENERIC_IMPORT)
263   Записывает в bOpen значение DesktopPlatform->OpenFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), NSLOCTEXT("RigMapperDefinitionIO", "ImportFromJson", "Import Definition from Json...").ToString(), LastRigMapperImportDirectory, TEXT(""), TEXT("json (*.json)|*.json|"), EFileDialogFlags::None, Filenames )
273 Иначе
275   Объявляет — constexpr bool bDirectory = true;
277   Объявляет — FString LastRigMapperExportDirectory;
278   Если (!GConfig->GetString(TEXT("RigMapper"), TEXT("LastExportDirectory"), LastRigMapperExportDirectory, GEditorPerProjectIni))
280     Записывает в LastRigMapperExportDirectory значение FEditorDirectories::Get().GetLastDirectory(ELastDirectory::GENERIC_EXPORT)
283   Если (bDirectory)
285     Возвращает DesktopPlatform->OpenDirectoryDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), NSLOCTEXT("RigMapperDefinitionIO", "ExportToJson", "Export Definition to Json...").ToString(), LastRigMapperExportDirectory, OutPath )
292   Записывает в bOpen значение DesktopPlatform->SaveFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), NSLOCTEXT("RigMapperDefinitionIO", "ExportToJson", "Export Definition to Json...").ToString(), LastRigMapperExportDirectory, TEXT(""), TEXT("json (*.json)|*.json|"), EFileDialogFlags::None, Filenames )
303 Если (bOpen && !Filenames.IsEmpty())
305   Записывает в OutPath значение Filenames[0]
308 Возвращает bOpen
```

<a id="sym-214810"></a>

## FRigMapperEditorModule::LoadFromJson

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorModule.cpp, строка 311 · function

```
void FRigMapperEditorModule::LoadFromJson(const FToolMenuContext & ToolMenuContext,bool bFromAssetEditor)
```

AST · строки 311–361

```
313 Объявляет — const TArray<URigMapperDefinition*> Definitions = GetDefinitionsFromContext(ToolMenuContext, bFromAssetEditor);
315 Объявляет — FFilePath JsonFile;
316 Объявляет — bool bSucceeded = false;
317 Объявляет — FString LastPath;
319 Если (!Definitions.IsEmpty() && GetUserPickedPath(JsonFile.FilePath))
321   Объявляет — FScopedTransaction Transaction(LOCTEXT("LoadFromJson", "Load RigMapper Definitions from Json file"));
323   Перебор — for (URigMapperDefinition* Definition : Definitions)
325     Вызывает Definition->Modify()
326     Если (!Definition->LoadFromJsonFile(JsonFile))
328       Объявляет — FMessageLog MessageLog(MessageLogIdentifier);
330       Объявляет — FFormatNamedArguments Arguments;
331       Вызывает Arguments.Add(TEXT("ObjectName"), FText::FromString(Definition->GetName()))
333       Вызывает MessageLog.Error(FText::Format(LOCTEXT("RigMapperEditorActions_ImportFailed", "Failed to load definition \"{ObjectName}\" from Json. See output log for more details"), Arguments))
334       Вызывает MessageLog.Open(EMessageSeverity::Error)
335       Вызывает Transaction.Cancel()
336       Выходит из ближайшего цикла или switch — break;
338     Иначе
340       Записывает в bSucceeded значение true
342       Если (URigMapperDefinitionEditorGraph* Graph = Cast<URigMapperDefinitionEditorGraph>(Definition->EditorGraph))
344         Вызывает Graph->Modify()
345         Вызывает Graph->RebuildGraph()
346         Вызывает Graph->LayoutNodes()
349       Записывает в LastPath значение JsonFile.FilePath
354 Если (bSucceeded)
357   Объявляет — FString NewLastRigMapperImportDirectory = FPaths::GetPath(LastPath);
358   Вызывает GConfig->SetString(TEXT("RigMapper"), TEXT("LastImportDirectory"), *NewLastRigMapperImportDirectory, GEditorPerProjectIni)
359   Вызывает GConfig->Flush(false, GEditorPerProjectIni)
```

<a id="sym-214811"></a>

## FRigMapperEditorModule::ExportToJson

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorModule.cpp, строка 363 · function

```
void FRigMapperEditorModule::ExportToJson(const FToolMenuContext & ToolMenuContext,bool bFromAssetEditor)
```

AST · строки 363–403

```
365 Объявляет — const TArray<URigMapperDefinition*> Definitions = GetDefinitionsFromContext(ToolMenuContext, bFromAssetEditor);
367 Объявляет — FDirectoryPath Path;
368 Объявляет — bool bSucceeded = false;
369 Объявляет — FString LastPath;
371 Если (!Definitions.IsEmpty() && GetUserPickedPath(Path.Path, false))
373   Перебор — for (URigMapperDefinition* Definition : Definitions)
375     Объявляет — FFilePath ActualFilePath;
376     Записывает в ActualFilePath.FilePath значение FPaths::Combine(Path.Path, Definition->GetName() + ".json")
378     Если (!Definition->ExportAsJsonFile(ActualFilePath))
380       Объявляет — FMessageLog MessageLog(MessageLogIdentifier);
382       Объявляет — FFormatNamedArguments Arguments;
383       Вызывает Arguments.Add(TEXT("ObjectName"), FText::FromString(Definition->GetName()))
385       Вызывает MessageLog.Error(FText::Format(LOCTEXT("RigMapperEditorActions_ExportFailed", "Failed to export definition \"{ObjectName}\". See output log for more details"), Arguments))
386       Вызывает MessageLog.Open(EMessageSeverity::Error)
388     Иначе
390       Записывает в bSucceeded значение true
391       Записывает в LastPath значение ActualFilePath.FilePath
396 Если (bSucceeded)
399   Объявляет — FString NewLastRigMapperExportDirectory = FPaths::GetPath(LastPath);
400   Вызывает GConfig->SetString(TEXT("RigMapper"), TEXT("LastExportDirectory"), *NewLastRigMapperExportDirectory, GEditorPerProjectIni)
401   Вызывает GConfig->Flush(false, GEditorPerProjectIni)
```

<a id="sym-214812"></a>

## FRigMapperEditorModule::ValidateDefinition

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorModule.cpp, строка 405 · function

```
void FRigMapperEditorModule::ValidateDefinition(const FToolMenuContext & ToolMenuContext,bool bFromAssetEditor)
```

AST · строки 405–453

```
407 Объявляет — const TArray<URigMapperDefinition*> Definitions = GetDefinitionsFromContext(ToolMenuContext, bFromAssetEditor);
409 Перебор — for (URigMapperDefinition* Definition : Definitions)
411   Объявляет — FRigMapperValidationContext Context;
412   Объявляет — const bool bValid = Definition->Validate(&Context);
415   Вызывает Definition->LogAll(Context)
418   Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
419   Объявляет — IAssetEditorInstance* EditorInstance = AssetEditorSubsystem->FindEditorForAsset(Definition, false);
420   Объявляет — FRigMapperDefinitionEditorToolkit* Toolkit = static_cast<FRigMapperDefinitionEditorToolkit*>(EditorInstance);
421   Если (Toolkit)
423     Если (TSharedPtr<SRigMapperDefinitionGraphEditor> GraphEditor = Toolkit->GetGraphEditorWidget())
425       Если (TSharedPtr<SRigMapperValidationBanner> Banner = GraphEditor->GetValidationBanner())
427         Вызывает Banner->SetValidationResult(Context)
433   Если (Context.HasErrors())
435     Объявляет — FMessageLog MessageLog(MessageLogIdentifier);
436     Перебор — for (const FRigMapperValidationMessage& Msg : Context.Messages)
438       Если (Msg.Severity == ERigMapperValidationSeverity::Error)
440         Вызывает MessageLog.Error(FText::FromString(Msg.Message))
442       Иначе
444         Вызывает MessageLog.Warning(FText::FromString(Msg.Message))
447     Объявляет — FFormatNamedArguments Arguments;
448     Вызывает Arguments.Add(TEXT("ObjectName"), FText::FromString(Definition->GetName()))
449     Вызывает MessageLog.Error(FText::Format(LOCTEXT("RigMapperEditorActions_ValidateFailed", "Failed to validate definition \"{ObjectName}\". See output log for more details"), Arguments))
450     Вызывает MessageLog.Open(EMessageSeverity::Error)
```

<a id="sym-214813"></a>

## FRigMapperEditorModule::BakeDefinitions

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorModule.cpp, строка 455 · function

```
void FRigMapperEditorModule::BakeDefinitions(const FToolMenuContext & ToolMenuContext,bool bFromAssetEditor)
```

AST · строки 455–522

```
457 Объявляет — TArray<URigMapperLinkedDefinitions*> Definitions = GetLinkedDefinitionsFromContext(ToolMenuContext, bFromAssetEditor);
459 Перебор — for (URigMapperLinkedDefinitions* LinkedDefinition : Definitions)
461   Объявляет — FRigMapperValidationContext Context;
462   Объявляет — const bool bValid = LinkedDefinition->BakeDefinitions(&Context);
465   Вызывает LinkedDefinition->LogAll(Context)
467   Объявляет — FNotificationInfo Info(FText::GetEmpty());
468   Записывает в Info.bFireAndForget значение false
469   Записывает в Info.FadeOutDuration значение 0.0f
470   Записывает в Info.ExpireDuration значение 0.0f
472   Если (Context.HasErrors())
474     Записывает в Info.Text значение FText::Format(LOCTEXT("LinkedDefBakingFailed", "Baking linked definitions failed: {0} error(s), {1} warning(s)"), FText::AsNumber(Context.GetErrorCount()), FText::AsNumber(Context.GetWarningCount()))
476     Записывает в Info.Image значение FAppStyle::GetBrush("Icons.ErrorWithColor")
478   Иначе
478     Если (Context.HasWarnings())
480       Записывает в Info.Text значение FText::Format(LOCTEXT("LinkedDefBakingWarnings", "Baking linked definitions passed with {0} warning(s)"), FText::AsNumber(Context.GetWarningCount()))
482       Записывает в Info.Image значение FAppStyle::GetBrush("Icons.WarningWithColor")
484     Иначе
486       Записывает в Info.Text значение LOCTEXT("LinkedDefBakingSuccess", "Baking linked definitions successful")
487       Записывает в Info.Image значение FAppStyle::GetBrush("Icons.SuccessWithColor")
488       Записывает в Info.bFireAndForget значение true
489       Записывает в Info.ExpireDuration значение 5.0f
492   Объявляет — TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(Info);
493   Если (Notification)
495     Вызывает Notification->SetCompletionState(Context.HasErrors() ? SNotificationItem::CS_Fail : Context.HasWarnings() ? SNotificationItem::CS_None : SNotificationItem::CS_Success)
501   Если (Context.HasErrors())
503     Объявляет — FMessageLog MessageLog(MessageLogIdentifier);
504     Перебор — for (const FRigMapperValidationMessage& Msg : Context.Messages)
506       Если (Msg.Severity == ERigMapperValidationSeverity::Error)
508         Вызывает MessageLog.Error(FText::FromString(Msg.Message))
510       Иначе
512         Вызывает MessageLog.Warning(FText::FromString(Msg.Message))
515     Объявляет — FFormatNamedArguments Arguments;
516     Вызывает Arguments.Add(TEXT("ObjectName"), FText::FromString(LinkedDefinition->GetName()))
518     Вызывает MessageLog.Error(FText::Format(LOCTEXT("RigMapperEditorActions_BakeFailed", "Failed to bake definitions from Linked Definition \"{ObjectName}\". See output log for more details"), Arguments))
519     Вызывает MessageLog.Open(EMessageSeverity::Error)
```

<a id="sym-214814"></a>

## FRigMapperEditorModule::ValidateLinkedDefinitions

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorModule.cpp, строка 524 · function

```
void FRigMapperEditorModule::ValidateLinkedDefinitions(const FToolMenuContext & ToolMenuContext,bool bFromAssetEditor)
```

AST · строки 524–591

```
526 Объявляет — TArray<URigMapperLinkedDefinitions*> Definitions = GetLinkedDefinitionsFromContext(ToolMenuContext, bFromAssetEditor);
528 Перебор — for (URigMapperLinkedDefinitions* LinkedDefinition : Definitions)
530   Объявляет — FRigMapperValidationContext Context;
531   Объявляет — const bool bValid = LinkedDefinition->Validate(&Context);
534   Вызывает LinkedDefinition->LogAll(Context)
536   Объявляет — FNotificationInfo Info(FText::GetEmpty());
537   Записывает в Info.bFireAndForget значение false
538   Записывает в Info.FadeOutDuration значение 0.0f
539   Записывает в Info.ExpireDuration значение 0.0f
541   Если (Context.HasErrors())
543     Записывает в Info.Text значение FText::Format(LOCTEXT("LinkedDefValidationFailed", "Validation failed: {0} error(s), {1} warning(s)"), FText::AsNumber(Context.GetErrorCount()), FText::AsNumber(Context.GetWarningCount()))
545     Записывает в Info.Image значение FAppStyle::GetBrush("Icons.ErrorWithColor")
547   Иначе
547     Если (Context.HasWarnings())
549       Записывает в Info.Text значение FText::Format(LOCTEXT("LinkedDefValidationWarnings", "Validation passed with {0} warning(s)"), FText::AsNumber(Context.GetWarningCount()))
551       Записывает в Info.Image значение FAppStyle::GetBrush("Icons.WarningWithColor")
553     Иначе
555       Записывает в Info.Text значение LOCTEXT("LinkedDefValidationSuccess", "Validation successful")
556       Записывает в Info.Image значение FAppStyle::GetBrush("Icons.SuccessWithColor")
557       Записывает в Info.bFireAndForget значение true
558       Записывает в Info.ExpireDuration значение 5.0f
561   Объявляет — TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(Info);
562   Если (Notification)
564     Вызывает Notification->SetCompletionState(Context.HasErrors() ? SNotificationItem::CS_Fail : Context.HasWarnings() ? SNotificationItem::CS_None : SNotificationItem::CS_Success)
570   Если (Context.HasErrors())
572     Объявляет — FMessageLog MessageLog(MessageLogIdentifier);
573     Перебор — for (const FRigMapperValidationMessage& Msg : Context.Messages)
575       Если (Msg.Severity == ERigMapperValidationSeverity::Error)
577         Вызывает MessageLog.Error(FText::FromString(Msg.Message))
579       Иначе
581         Вызывает MessageLog.Warning(FText::FromString(Msg.Message))
584     Объявляет — FFormatNamedArguments Arguments;
585     Вызывает Arguments.Add(TEXT("ObjectName"), FText::FromString(LinkedDefinition->GetName()))
587     Вызывает MessageLog.Error(FText::Format(LOCTEXT("RigMapperEditorActions_ValidateLinkFailed", "Failed to validate definitions from Linked Definition \"{ObjectName}\". See output log for more details"), Arguments))
588     Вызывает MessageLog.Open(EMessageSeverity::Error)
```

<a id="sym-214815"></a>

## OpenImportCurvesDialogue

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorModule.cpp, строка 593 · function

```
void OpenImportCurvesDialogue(TArray<FName> & OutCurveNames)
```

AST · строки 593–759

```
595 Объявляет — TSharedPtr<SWindow> PickerWindow;
596 Объявляет — USkeletalMesh* SelectedMesh = nullptr;
597 Объявляет — bool bImportControls = false;
598 Объявляет — bool bUserConfirmed = false;
600 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
603 Объявляет — FAssetPickerConfig AssetPickerConfig;
604 Записывает в AssetPickerConfig.SelectionMode значение ESelectionMode::Single
605 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(USkeletalMesh::StaticClass()->GetClassPathName())
606 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение false
607 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
610 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateLambda( [&SelectedMesh](const FAssetData& AssetData) { SelectedMesh = Cast<USkeletalMesh>(AssetData.GetAsset()); })
617 Записывает в AssetPickerConfig.OnAssetDoubleClicked значение FOnAssetDoubleClicked::CreateLambda( [&SelectedMesh, &bUserConfirmed, &PickerWindow](const FAssetData& AssetData) { SelectedMesh = Cast<USkeletalMesh>(AssetData.GetAsset()); if (SelectedMesh) { bUserConfirmed = true; PickerWindow->RequestDestroyWindow(); } })
628 Объявляет — TSharedRef<SCheckBox> ImportControlsCheckBox = SNew(SCheckBox) .IsChecked(ECheckBoxState::Unchecked) .OnCheckStateChanged_Lambda( [&bImportControls](ECheckBoxState NewState) { bImportControls = (NewState == ECheckBoxState::Checked); }) [ SNew(STextBlock) .Text(LOCTEXT("RigMapperEditor_IncludeControlRigCurves", "Include curves from attached Control Rig")) .ToolTipText(LOCTEXT("RigMapperEditor_IncludeControlRigCurvesTooltip", "If enabled, also imports float controls and curves from the mesh's default animating rig.")) ];
642 Записывает в PickerWindow значение SNew(SWindow) .Title(LOCTEXT("RigMapperEditorActions_PickSourceMesh", "Select Skeletal Mesh")) .ClientSize(FVector2D(500, 650)) .SupportsMinimize(false).SupportsMaximize(false) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) .Padding(8) [ SNew(SVerticalBox) // Asset picker + SVerticalBox::Slot() .FillHeight(1.0f) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ] // Checkbox + SVerticalBox::Slot() .AutoHeight() .Padding(0, 8) [ ImportControlsCheckBox ] // OK / Cancel buttons + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 4, 0) [ SNew(SButton) .Text(LOCTEXT("RigMapperEditor_OK", "OK")) .IsEnabled_Lambda([&SelectedMesh]() { return SelectedMesh != nullptr; }) .OnClicked_Lambda( [&bUserConfirmed, &PickerWindow]() { bUserConfirmed = true; PickerWindow->RequestDestroyWindow(); return FReply::Handled(); }) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("RigMapperEditor_Cancel", "Cancel")) .OnClicked_Lambda( [&PickerWindow]() { PickerWindow->RequestDestroyWindow(); return FReply::Handled(); }) ] ] ] ]
705 Вызывает GEditor->EditorAddModalWindow(PickerWindow.ToSharedRef())
707 Если (!bUserConfirmed || !SelectedMesh)
709   Завершает вызов без значения
713 Если (USkeleton* Skeleton = SelectedMesh->GetSkeleton())
715   Если (UAnimCurveMetaData* SkeletonCurveData = Skeleton->GetAssetUserData<UAnimCurveMetaData>())
717     Вызывает SkeletonCurveData->ForEachCurveMetaData( [&OutCurveNames](const FName& CurveName, const FCurveMetaData& MetaData) { OutCurveNames.Add(CurveName); })
726 Если (UAnimCurveMetaData* MeshCurveData = SelectedMesh->GetAssetUserData<UAnimCurveMetaData>())
728   Вызывает MeshCurveData->ForEachCurveMetaData( [&OutCurveNames](const FName& CurveName, const FCurveMetaData& MetaData) { OutCurveNames.Add(CurveName); })
736 Если (bImportControls)
738   Если (UObject* DefaultAnimatingRig = SelectedMesh->GetDefaultAnimatingRig().LoadSynchronous())
740     Если (UControlRigBlueprint* ControlRigBlueprint = Cast<UControlRigBlueprint>(DefaultAnimatingRig))
742       Объявляет — URigHierarchy* Hierarchy = ControlRigBlueprint->GetHierarchy();
744       Перебор — for (FRigControlElement* Control : Hierarchy->GetControls())
746         Если (Control->Settings.ControlType == ERigControlType::Float)
748           Вызывает OutCurveNames.Add(Control->GetFName())
752       Перебор — for (FRigCurveElement* Curve : Hierarchy->GetCurves())
754         Вызывает OutCurveNames.Add(Curve->GetFName())
```

<a id="sym-214816"></a>

## OpenImportCurvesDialogue::__anon9729c2240102

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorModule.cpp, строка 612 · function

```
OpenImportCurvesDialogue::__anon9729c2240102(const FAssetData& AssetData)
```

Лямбда AST · строки 612–614

```
611 Захват лямбды — [&SelectedMesh]
613 Записывает в SelectedMesh значение Cast<USkeletalMesh>(AssetData.GetAsset())
```

<a id="sym-214817"></a>

## OpenImportCurvesDialogue::__anon9729c2240202

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorModule.cpp, строка 619 · function

```
OpenImportCurvesDialogue::__anon9729c2240202(const FAssetData& AssetData)
```

Лямбда AST · строки 619–626

```
618 Захват лямбды — [&SelectedMesh, &bUserConfirmed, &PickerWindow]
620 Записывает в SelectedMesh значение Cast<USkeletalMesh>(AssetData.GetAsset())
621 Если (SelectedMesh)
623   Записывает в bUserConfirmed значение true
624   Вызывает PickerWindow->RequestDestroyWindow()
```

<a id="sym-214818"></a>

## OpenImportCurvesDialogue::__anon9729c2240302

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorModule.cpp, строка 632 · function

```
OpenImportCurvesDialogue::__anon9729c2240302(ECheckBoxState NewState)
```

Лямбда AST · строки 632–634

```
631 Захват лямбды — [&bImportControls]
633 Записывает в bImportControls значение (NewState == ECheckBoxState::Checked)
```

<a id="sym-214819"></a>

## OpenImportCurvesDialogue::__anon9729c2240402

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorModule.cpp, строка 680 · function

```
OpenImportCurvesDialogue::__anon9729c2240402()
```

Лямбда AST · строки 680–680

```
680 Захват лямбды — [&SelectedMesh]
680 Возвращает SelectedMesh != nullptr
```

<a id="sym-214820"></a>

## OpenImportCurvesDialogue::__anon9729c2240502

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorModule.cpp, строка 683 · function

```
OpenImportCurvesDialogue::__anon9729c2240502()
```

Лямбда AST · строки 683–687

```
682 Захват лямбды — [&bUserConfirmed, &PickerWindow]
684 Записывает в bUserConfirmed значение true
685 Вызывает PickerWindow->RequestDestroyWindow()
686 Возвращает FReply::Handled()
```

<a id="sym-214821"></a>

## OpenImportCurvesDialogue::__anon9729c2240602

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorModule.cpp, строка 696 · function

```
OpenImportCurvesDialogue::__anon9729c2240602()
```

Лямбда AST · строки 696–699

```
695 Захват лямбды — [&PickerWindow]
697 Вызывает PickerWindow->RequestDestroyWindow()
698 Возвращает FReply::Handled()
```

<a id="sym-214822"></a>

## OpenImportCurvesDialogue::__anon9729c2240702

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorModule.cpp, строка 719 · function

```
OpenImportCurvesDialogue::__anon9729c2240702(const FName& CurveName, const FCurveMetaData& MetaData)
```

Лямбда AST · строки 719–721

```
718 Захват лямбды — [&OutCurveNames]
720 Вызывает OutCurveNames.Add(CurveName)
```

<a id="sym-214823"></a>

## OpenImportCurvesDialogue::__anon9729c2240802

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorModule.cpp, строка 730 · function

```
OpenImportCurvesDialogue::__anon9729c2240802(const FName& CurveName, const FCurveMetaData& MetaData)
```

Лямбда AST · строки 730–732

```
729 Захват лямбды — [&OutCurveNames]
731 Вызывает OutCurveNames.Add(CurveName)
```

<a id="sym-214824"></a>

## FRigMapperEditorModule::PopulateOutputNodesFromMesh

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorModule.cpp, строка 761 · function

```
void FRigMapperEditorModule::PopulateOutputNodesFromMesh(const FToolMenuContext & ToolMenuContext,bool bFromAssetEditor)
```

AST · строки 761–806

```
763 Объявляет — TArray<FName> CurveNames;
764 Вызывает OpenImportCurvesDialogue(CurveNames)
766 Если (CurveNames.Num() > 0)
768   Объявляет — TArray<URigMapperDefinition*> Definitions = GetDefinitionsFromContext(ToolMenuContext, bFromAssetEditor);
769   Объявляет — FScopedTransaction Transaction(LOCTEXT("PopulateOutputNodesFromMesh", "Import output nodes from Skeletal Mesh"));
771   Перебор — for (URigMapperDefinition* Definition : Definitions)
774     Объявляет — URigMapperDefinitionEditorGraph* Graph = Cast<URigMapperDefinitionEditorGraph>(Definition->EditorGraph);
775     Вызывает Definition->Modify()
776     Если (!Graph)
779       Записывает в Graph значение NewObject<URigMapperDefinitionEditorGraph>(Definition, NAME_None, RF_Transactional)
780       Записывает в Definition->EditorGraph значение Graph
781       Вызывает Graph->Initialize(Definition)
782       Вызывает Graph->RebuildGraph()
783       Вызывает Graph->LayoutNodes()
785     Иначе
785       Если (!Graph->GetDefinition())
788         Вызывает Graph->Initialize(Definition)
789         Вызывает Graph->RebuildNodeMaps()
790         Вызывает Graph->NotifyGraphChanged()
793     Вызывает Graph->Modify()
794     Объявляет — FVector2D LastInputPos = Graph->GetNextNodeSlotPosition(ERigMapperFeatureType::Output);
795     Перебор — for (const FName& CurveName : CurveNames)
797       Объявляет — const FString NameStr = CurveName.ToString();
799       Если (URigMapperDefinitionEditorGraphNode* NewNode = Graph->CreateGraphNode(ERigMapperFeatureType::Output, nullptr, FVector2f(LastInputPos), false, NameStr))
801         Записывает в LastInputPos значение Graph->GetNextNodeSlotPositionFromNode(NewNode)
```

<a id="sym-214825"></a>

## FRigMapperEditorModule::PopulateInputNodesFromMesh

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorModule.cpp, строка 808 · function

```
void FRigMapperEditorModule::PopulateInputNodesFromMesh(const FToolMenuContext & ToolMenuContext,bool bFromAssetEditor)
```

AST · строки 808–853

```
810 Объявляет — TArray<FName> CurveNames;
811 Вызывает OpenImportCurvesDialogue(CurveNames)
813 Если (CurveNames.Num() > 0)
815   Объявляет — TArray<URigMapperDefinition*> Definitions = GetDefinitionsFromContext(ToolMenuContext, bFromAssetEditor);
816   Объявляет — FScopedTransaction Transaction(LOCTEXT("PopulateInputNodesFromMesh", "Import input nodes from Skeletal Mesh"));
818   Перебор — for (URigMapperDefinition* Definition : Definitions)
821     Объявляет — URigMapperDefinitionEditorGraph* Graph = Cast<URigMapperDefinitionEditorGraph>(Definition->EditorGraph);
822     Вызывает Definition->Modify()
823     Если (!Graph)
826       Записывает в Graph значение NewObject<URigMapperDefinitionEditorGraph>(Definition, NAME_None, RF_Transactional)
827       Записывает в Definition->EditorGraph значение Graph
828       Вызывает Graph->Initialize(Definition)
829       Вызывает Graph->RebuildGraph()
830       Вызывает Graph->LayoutNodes()
832     Иначе
832       Если (!Graph->GetDefinition())
835         Вызывает Graph->Initialize(Definition)
836         Вызывает Graph->RebuildNodeMaps()
837         Вызывает Graph->NotifyGraphChanged()
840     Вызывает Graph->Modify()
841     Объявляет — FVector2D LastInputPos = Graph->GetNextNodeSlotPosition(ERigMapperFeatureType::Input);
842     Перебор — for (const FName& CurveName : CurveNames)
844       Объявляет — const FString NameStr = CurveName.ToString();
846       Если (URigMapperDefinitionEditorGraphNode* NewNode = Graph->CreateGraphNode(ERigMapperFeatureType::Input, nullptr, FVector2f(LastInputPos), false, NameStr))
848         Записывает в LastInputPos значение Graph->GetNextNodeSlotPositionFromNode(NewNode)
```

<a id="sym-214826"></a>

## FRigMapperEditorModule::GetLinkedDefinitionsFromContext

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorModule.cpp, строка 855 · function

```
TArray<URigMapperLinkedDefinitions * > FRigMapperEditorModule::GetLinkedDefinitionsFromContext(const FToolMenuContext & ToolMenuContext,bool bFromAssetEditor)
```

AST · строки 855–883

```
857 Объявляет — TArray<URigMapperLinkedDefinitions*> Definitions;
859 Если (bFromAssetEditor)
861   Объявляет — const UAssetEditorToolkitMenuContext* ToolkitMenuContext = ToolMenuContext.FindContext<UAssetEditorToolkitMenuContext>();
863   Если (ToolkitMenuContext && ToolkitMenuContext->Toolkit.IsValid())
865     Перебор — for (UObject* Object : ToolkitMenuContext->GetEditingObjects())
867       Если (URigMapperLinkedDefinitions* Definition = Cast<URigMapperLinkedDefinitions>(Object))
869         Вызывает Definitions.Add(Definition)
875 Иначе
877   Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(ToolMenuContext))
879     Записывает в Definitions значение Context->LoadSelectedObjects<URigMapperLinkedDefinitions>()
882 Возвращает Definitions
```

<a id="sym-214827"></a>

## FRigMapperEditorModule::GetDefinitionsFromContext

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorModule.cpp, строка 885 · function

```
TArray<URigMapperDefinition * > FRigMapperEditorModule::GetDefinitionsFromContext(const FToolMenuContext & ToolMenuContext,bool bFromAssetEditor)
```

AST · строки 885–913

```
887 Объявляет — TArray<URigMapperDefinition*> Definitions;
889 Если (bFromAssetEditor)
891   Объявляет — const UAssetEditorToolkitMenuContext* ToolkitMenuContext = ToolMenuContext.FindContext<UAssetEditorToolkitMenuContext>();
893   Если (ToolkitMenuContext && ToolkitMenuContext->Toolkit.IsValid())
895     Перебор — for (UObject* Object : ToolkitMenuContext->GetEditingObjects())
897       Если (URigMapperDefinition* Definition = Cast<URigMapperDefinition>(Object))
899         Вызывает Definitions.Add(Definition)
905 Иначе
907   Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(ToolMenuContext))
909     Записывает в Definitions значение Context->LoadSelectedObjects<URigMapperDefinition>()
912 Возвращает Definitions
```

<a id="sym-214828"></a>

## FRigMapperEditorModule::StartupModule

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorModule.h, строка 26 · prototype

```
void FRigMapperEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0215.md#sym-214802)

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-214829"></a>

## FRigMapperEditorModule::ShutdownModule

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorModule.h, строка 27 · prototype

```
void FRigMapperEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0215.md#sym-214803)

<a id="sym-214830"></a>

## FRigMapperEditorModule::RegisterRigMapperDefinitionContextMenuEntries

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorModule.h, строка 30 · prototype

```
void FRigMapperEditorModule::RegisterRigMapperDefinitionContextMenuEntries()
```

[Разбор связанной реализации](symbols-0215.md#sym-214805)

<a id="sym-214831"></a>

## FRigMapperEditorModule::RegisterRigMapperDefinitionToolbarEntries

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorModule.h, строка 31 · prototype

```
void FRigMapperEditorModule::RegisterRigMapperDefinitionToolbarEntries()
```

[Разбор связанной реализации](symbols-0215.md#sym-214806)

<a id="sym-214832"></a>

## FRigMapperEditorModule::RegisterRigMapperLinkedDefinitionsContextMenuEntries

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorModule.h, строка 32 · prototype

```
void FRigMapperEditorModule::RegisterRigMapperLinkedDefinitionsContextMenuEntries()
```

[Разбор связанной реализации](symbols-0215.md#sym-214807)

<a id="sym-214833"></a>

## FRigMapperEditorModule::RegisterRigMapperLinkedDefinitionsToolbarEntries

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorModule.h, строка 33 · prototype

```
void FRigMapperEditorModule::RegisterRigMapperLinkedDefinitionsToolbarEntries()
```

[Разбор связанной реализации](symbols-0215.md#sym-214808)

<a id="sym-214834"></a>

## FRigMapperEditorModule::RegisterSlateStyle

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorModule.h, строка 36 · prototype

```
void FRigMapperEditorModule::RegisterSlateStyle()
```

[Разбор связанной реализации](symbols-0215.md#sym-214804)

<a id="sym-214835"></a>

## FRigMapperEditorModule::GetUserPickedPath

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorModule.h, строка 37 · prototype

```
bool FRigMapperEditorModule::GetUserPickedPath(FString & OutPath,bool bImport=true)
```

[Разбор связанной реализации](symbols-0215.md#sym-214809)

<a id="sym-214836"></a>

## FRigMapperEditorModule::LoadFromJson

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorModule.h, строка 38 · prototype

```
void FRigMapperEditorModule::LoadFromJson(const FToolMenuContext & ToolMenuContext,bool bFromAssetEditor)
```

[Разбор связанной реализации](symbols-0215.md#sym-214810)

<a id="sym-214837"></a>

## FRigMapperEditorModule::ExportToJson

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorModule.h, строка 39 · prototype

```
void FRigMapperEditorModule::ExportToJson(const FToolMenuContext & ToolMenuContext,bool bFromAssetEditor)
```

[Разбор связанной реализации](symbols-0215.md#sym-214811)

<a id="sym-214838"></a>

## FRigMapperEditorModule::ValidateDefinition

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorModule.h, строка 40 · prototype

```
void FRigMapperEditorModule::ValidateDefinition(const FToolMenuContext & ToolMenuContext,bool bFromAssetEditor)
```

[Разбор связанной реализации](symbols-0215.md#sym-214812)

<a id="sym-214839"></a>

## FRigMapperEditorModule::BakeDefinitions

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorModule.h, строка 41 · prototype

```
void FRigMapperEditorModule::BakeDefinitions(const FToolMenuContext & ToolMenuContext,bool bFromAssetEditor)
```

[Разбор связанной реализации](symbols-0215.md#sym-214813)

<a id="sym-214840"></a>

## FRigMapperEditorModule::ValidateLinkedDefinitions

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorModule.h, строка 42 · prototype

```
void FRigMapperEditorModule::ValidateLinkedDefinitions(const FToolMenuContext & ToolMenuContext,bool bFromAssetEditor)
```

[Разбор связанной реализации](symbols-0215.md#sym-214814)

<a id="sym-214841"></a>

## FRigMapperEditorModule::PopulateInputNodesFromMesh

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorModule.h, строка 43 · prototype

```
void FRigMapperEditorModule::PopulateInputNodesFromMesh(const FToolMenuContext & ToolMenuContext,bool bFromAssetEditor)
```

[Разбор связанной реализации](symbols-0215.md#sym-214825)

<a id="sym-214842"></a>

## FRigMapperEditorModule::PopulateOutputNodesFromMesh

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorModule.h, строка 44 · prototype

```
void FRigMapperEditorModule::PopulateOutputNodesFromMesh(const FToolMenuContext & ToolMenuContext,bool bFromAssetEditor)
```

[Разбор связанной реализации](symbols-0215.md#sym-214824)

<a id="sym-214843"></a>

## FRigMapperEditorModule::GetDefinitionsFromContext

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorModule.h, строка 45 · prototype

```
TArray<URigMapperDefinition * > FRigMapperEditorModule::GetDefinitionsFromContext(const FToolMenuContext & ToolMenuContext,bool bFromAssetEditor)
```

[Разбор связанной реализации](symbols-0215.md#sym-214827)

<a id="sym-214844"></a>

## FRigMapperEditorModule::GetLinkedDefinitionsFromContext

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorModule.h, строка 46 · prototype

```
TArray<URigMapperLinkedDefinitions * > FRigMapperEditorModule::GetLinkedDefinitionsFromContext(const FToolMenuContext & ToolMenuContext,bool bFromAssetEditor)
```

[Разбор связанной реализации](symbols-0215.md#sym-214826)

<a id="sym-214845"></a>

## CreateNewAnimSequence

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorSubsystem.cpp, строка 25 · function

```
UAnimSequence * CreateNewAnimSequence(const FString & BaseName,const FString & Path,USkeletalMesh * TargetMesh)
```

AST · строки 25–55

```
27 Если (!TargetMesh)
29   Возвращает nullptr
32 Объявляет — FString UniqueAssetName = BaseName;
34 Объявляет — FString UniquePackageName;
35 Объявляет — const FString BasePackageName = FString(Path / UniqueAssetName);
37 Объявляет — const FAssetToolsModule& AssetToolsModule = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools");
38 Вызывает AssetToolsModule.Get().CreateUniqueAssetName(BasePackageName, "", /*out*/ UniquePackageName, /*out*/ UniqueAssetName)
40 Объявляет — const bool bCreatePackage = !UniquePackageName.IsEmpty() && !UniqueAssetName.IsEmpty();
41 Объявляет — UPackage* Package = bCreatePackage ? CreatePackage(*UniquePackageName) : GetTransientPackage();
43 Объявляет — UAnimSequence* AnimSequence = FindObject<UAnimSequence>(Package, *UniqueAssetName);
44 Если (!AnimSequence)
46   Записывает в AnimSequence значение NewObject<UAnimSequence>(Package, *UniqueAssetName, bCreatePackage ? RF_Public | RF_Standalone : RF_NoFlags)
49 Вызывает AnimSequence->SetSkeleton(TargetMesh->GetSkeleton())
50 Вызывает AnimSequence->SetPreviewMesh(TargetMesh)
52 Вызывает FAssetRegistryModule::AssetCreated(AnimSequence)
54 Возвращает AnimSequence
```

<a id="sym-214846"></a>

## CreateSequencerSpawnable

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorSubsystem.cpp, строка 57 · function

```
FGuid CreateSequencerSpawnable(const UMovieScene * MovieScene,UObject * ObjectToSpawn)
```

AST · строки 57–68

```
59 Если (!MovieScene || !ObjectToSpawn)
61   Возвращает FGuid()
64 Объявляет — UE::Sequencer::FCreateBindingParams CreateBindingParams;
65 Записывает в CreateBindingParams.bAllowCustomBinding значение true
66 Записывает в CreateBindingParams.bSpawnable значение true
67 Возвращает FSequencerUtilities::CreateOrReplaceBinding(nullptr, MovieScene->GetTypedOuter<UMovieSceneSequence>(), ObjectToSpawn, CreateBindingParams)
```

<a id="sym-214847"></a>

## CreateControlRigSequence

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorSubsystem.cpp, строка 70 · function

```
UMovieSceneControlRigParameterSection * CreateControlRigSequence(const FString & PackageName,const FString & AssetName,const FFrameRate & FrameRate,const TSubclassOf<UControlRig> & ControlRigClass,USkeletalMesh * SkeletalMesh)
```

AST с фрагментами · строки 70–137

```
72 Если (!SkeletalMesh || !ControlRigClass)
74   Вызывает UE_LOGF(LogRigMapperEditor, Error, "Could not create level sequence and control rig track to record, invalid skeletal mesh or control rig class provided")
75   Возвращает nullptr
78 Объявляет — FString UniquePackageName;
79 Объявляет — FString UniqueAssetName = AssetName;
80 Объявляет — const FString BasePackageName = FString(PackageName / UniqueAssetName);
82 Объявляет — const FAssetToolsModule& AssetToolsModule = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools");
83 Вызывает AssetToolsModule.Get().CreateUniqueAssetName(BasePackageName, "", /*out*/ UniquePackageName, /*out*/ UniqueAssetName)
85 Объявляет — const bool bCreatePackage = !UniquePackageName.IsEmpty() && !UniqueAssetName.IsEmpty();
86 Объявляет — UPackage* Package = bCreatePackage ? CreatePackage(*UniquePackageName) : GetTransientPackage();
88 Объявляет — ULevelSequence* Sequence = FindObject<ULevelSequence>(Package, *UniqueAssetName);
89 Если (!Sequence)
91   Записывает в Sequence значение NewObject<ULevelSequence>(Package, *UniqueAssetName, bCreatePackage ? RF_Public | RF_Standalone : RF_NoFlags)
92   Вызывает Sequence->Initialize()
95 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
96 Вызывает check(MovieScene)
98 Вызывает MovieScene->Modify()
100 Вызывает MovieScene->SetDisplayRate(FrameRate)
102 Объявляет — const FGuid NewGuid = Sequence->AllowsSpawnableObjects() ? CreateSequencerSpawnable(MovieScene, SkeletalMesh) : FGuid();
103 Если (!NewGuid.IsValid())
105   Вызывает UE_LOGF(LogRigMapperEditor, Error, "Failed to create sequencer spawnable from the given skeletal mesh asset")
106   Возвращает nullptr
109 Объявляет — UMovieSceneControlRigParameterTrack* Track = Cast<UMovieSceneControlRigParameterTrack>( MovieScene->AddTrack(UMovieSceneControlRigParameterTrack::StaticClass(), NewGuid));
111 Вызывает check(Track)
113 Объявляет — FString TrackName = ControlRigClass->GetName();
114 Вызывает TrackName.RemoveFromEnd(TEXT("_C"))
116 Вызывает Track->SetTrackName(*TrackName)
117 Вызывает Track->SetDisplayName(FText::FromString(TrackName))
119 Объявляет — UControlRig* ControlRig = NewObject<UControlRig>(Track, ControlRigClass, *TrackName, RF_Transactional);
121 Вызывает ControlRig->Modify()
122 Вызывает ControlRig->Initialize()
123 Вызывает ControlRig->Evaluate_AnyThread()
125 Вызывает Track->Modify()
127 Объявляет — UMovieSceneSection* NewSection = Track->CreateControlRigSection(0, ControlRig, true);
128 Вызывает check(NewSection)
130 Вызывает NewSection->Modify()
131 Вызывает NewSection->SetRange(TRange<FFrameNumber>())
133 Вызывает FAssetRegistryModule::AssetCreated(Sequence)
134 Вызывает Sequence->MarkPackageDirty()
136 Возвращает Cast<UMovieSceneControlRigParameterSection>(NewSection)
```

<a id="sym-214848"></a>

## URigMapperEditorSubsystem::GetSequenceFromSection

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorSubsystem.cpp, строка 139 · function

```
ULevelSequence * URigMapperEditorSubsystem::GetSequenceFromSection(const UMovieSceneControlRigParameterSection * Section)
```

AST · строки 139–146

```
141 Если (Section)
143   Возвращает Cast<ULevelSequence>(Section->GetTypedOuter(ULevelSequence::StaticClass()))
145 Возвращает nullptr
```

<a id="sym-214849"></a>

## URigMapperEditorSubsystem::GetSectionsFromSequence

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorSubsystem.cpp, строка 148 · function

```
TArray<UMovieSceneControlRigParameterSection * > URigMapperEditorSubsystem::GetSectionsFromSequence(ULevelSequence * Sequence)
```

AST · строки 148–170

```
150 Объявляет — TArray<UMovieSceneControlRigParameterSection*> Sections;
152 Объявляет — const UMovieScene* MovieScene = Sequence ? Sequence->GetMovieScene() : nullptr;
153 Если (MovieScene)
155   Перебор — for (const FMovieSceneBinding& Binding : MovieScene->GetBindings())
157     Перебор — for (const UMovieSceneTrack* Track : Binding.GetTracks())
159       Если (Track->IsA(UMovieSceneControlRigParameterTrack::StaticClass()))
161         Перебор — for (UMovieSceneSection* Section : Track->GetAllSections())
163           Вызывает Sections.Add(Cast<UMovieSceneControlRigParameterSection>(Section))
169 Возвращает Sections
```

<a id="sym-214850"></a>

## URigMapperEditorSubsystem::GetAnimSequenceRate

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorSubsystem.cpp, строка 172 · function

```
FFrameRate URigMapperEditorSubsystem::GetAnimSequenceRate(const UAnimSequence * AnimSequence)
```

AST · строки 172–175

```
174 Возвращает AnimSequence ? AnimSequence->GetTargetSamplingFrameRate(GetTargetPlatformManager()->GetRunningTargetPlatform()) : FFrameRate()
```

<a id="sym-214851"></a>

## URigMapperEditorSubsystem::SetAnimSequenceRate

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorSubsystem.cpp, строка 177 · function

```
void URigMapperEditorSubsystem::SetAnimSequenceRate(UAnimSequence * AnimSequence,FFrameRate FrameRate,bool bSetImportProperties)
```

AST · строки 177–196

```
179 Если (AnimSequence && FrameRate.IsValid())
181   Если (bSetImportProperties)
183     Записывает в AnimSequence->ImportFileFramerate значение FrameRate.AsDecimal()
184     Записывает в AnimSequence->ImportResampleFramerate значение FMath::RoundToInt32(FrameRate.AsDecimal())
187   Объявляет — IAnimationDataController& Controller = AnimSequence->GetController();
188   Вызывает Controller.OpenBracket(LOCTEXT("SetSequenceFrameRateOpenBracket", "Set Sequence FrameRate"))
189   Вызывает Controller.InitializeModel()
190   Вызывает Controller.SetFrameRate(FrameRate, false)
191   Вызывает Controller.NotifyPopulated()
192   Вызывает Controller.CloseBracket()
194   Вызывает AnimSequence->MarkPackageDirty()
```

<a id="sym-214852"></a>

## URigMapperEditorSubsystem::ConvertCurveValuesToCsv

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorSubsystem.cpp, строка 198 · function

```
bool URigMapperEditorSubsystem::ConvertCurveValuesToCsv(TArray<FString> & CurveNames,const TArray<FFrameTime> & FrameTimes,FFrameValues & CurveValuesPerFrame,const FFilePath & OutputFile,const TArray<URigMapperDefinition * > & Definitions,bool bOutputIntermediateCsvFiles)
```

AST · строки 198–228

```
200 Объявляет — FRigMapperProcessor RigMapperProcessor(Definitions);
201 Если (!RigMapperProcessor.IsValid())
203   Возвращает false
208 Объявляет — TArray<FName> CurveNamesConverted;
209 Вызывает CurveNamesConverted.Reserve(CurveNames.Num())
210 Перебор — for (const FString& Str : CurveNames)
212   Вызывает CurveNamesConverted.Add(FName(*Str))
215 Объявляет — FFrameValues InputCurveValuesPerFrame = CurveValuesPerFrame;
216 Вызывает RigMapperProcessor.EvaluateFrames(CurveNamesConverted, InputCurveValuesPerFrame, CurveNamesConverted, CurveValuesPerFrame)
218 Вызывает CurveNames.Empty()
219 Вызывает CurveNames.Reserve(CurveNamesConverted.Num())
220 Вызывает Algo::Transform(CurveNamesConverted, CurveNames, [](const FName& Name) { return Name.ToString(); })
225 Вызывает WriteCurveValuesToCsv(OutputFile, CurveNames, FrameTimes, CurveValuesPerFrame)
227 Возвращает true
```

<a id="sym-214853"></a>

## URigMapperEditorSubsystem::ConvertCurveValuesToCsv::__anonf2c7a50d0102

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorSubsystem.cpp, строка 221 · function

```
URigMapperEditorSubsystem::ConvertCurveValuesToCsv::__anonf2c7a50d0102(const FName& Name)
```

Лямбда AST · строки 221–223

```
220 Захват лямбды — []
222 Возвращает Name.ToString()
```

<a id="sym-214854"></a>

## URigMapperEditorSubsystem::ConvertCsv

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorSubsystem.cpp, строка 230 · function

```
bool URigMapperEditorSubsystem::ConvertCsv(const FFilePath & InputFile,const FFilePath & OutputFile,const TArray<URigMapperDefinition * > & Definitions,bool bOutputIntermediateCsvFiles)
```

AST · строки 230–242

```
232 Объявляет — TArray<FString> CurveNames;
233 Объявляет — TArray<FFrameTime> FrameTimes;
234 Объявляет — FFrameValues CurveValuesPerFrame;
236 Если (!LoadCurveValuesFromCsv(InputFile, CurveNames, FrameTimes, CurveValuesPerFrame))
238   Возвращает false
241 Возвращает ConvertCurveValuesToCsv(CurveNames, FrameTimes, CurveValuesPerFrame, OutputFile, Definitions, bOutputIntermediateCsvFiles)
```

<a id="sym-214855"></a>

## URigMapperEditorSubsystem::ConvertCurveValuesToAnimSequence

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorSubsystem.cpp, строка 244 · function

```
bool URigMapperEditorSubsystem::ConvertCurveValuesToAnimSequence(TArray<FString> & CurveNames,const TArray<FFrameTime> & FrameTimes,FFrameValues & CurveValuesPerFrame,UAnimSequence * Target,const TArray<URigMapperDefinition * > & Definitions)
```

AST с фрагментами · строки 244–276

```
246 Объявляет — TArray<FName> CurveNamesConverted;
247 Вызывает CurveNamesConverted.Reserve(CurveNames.Num())
248 Перебор — for (const FString& Str : CurveNames)
250   Вызывает CurveNamesConverted.Add(FName(*Str))
254 Объявляет — FRigMapperProcessor RigMapperProcessor(Definitions);
255 Если (!RigMapperProcessor.IsValid())
257   Вызывает UE_LOGF(LogRigMapperEditor, Error, "Rig Mapper Processor is invalid")
258   Возвращает false
260 Объявляет — FFrameValues ConvertedCurveValuesPerFrame;
261 Если (!RigMapperProcessor.EvaluateFrames(CurveNamesConverted, CurveValuesPerFrame, CurveNamesConverted, ConvertedCurveValuesPerFrame))
263   Вызывает UE_LOGF(LogRigMapperEditor, Error, "Rig Mapper Processor failed to evaluate frames")
264   Возвращает false
267 Вызывает CurveNames.Empty()
268 Вызывает CurveNames.Reserve(CurveNamesConverted.Num())
269 Вызывает Algo::Transform(CurveNamesConverted, CurveNames, [](const FName& Name) { return Name.ToString(); })
275 Возвращает AddCurveValuesToAnimSequence(Target, CurveNames, FrameTimes, ConvertedCurveValuesPerFrame)
```

<a id="sym-214856"></a>

## URigMapperEditorSubsystem::ConvertCurveValuesToAnimSequence::__anonf2c7a50d0202

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorSubsystem.cpp, строка 270 · function

```
URigMapperEditorSubsystem::ConvertCurveValuesToAnimSequence::__anonf2c7a50d0202(const FName& Name)
```

Лямбда AST · строки 270–272

```
269 Захват лямбды — []
271 Возвращает Name.ToString()
```

<a id="sym-214857"></a>

## URigMapperEditorSubsystem::AddCurveValuesToAnimSequence

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorSubsystem.cpp, строка 278 · function

```
bool URigMapperEditorSubsystem::AddCurveValuesToAnimSequence(UAnimSequence * Target,const TArray<FString> & CurveNames,const TArray<FFrameTime> & FrameTimes,const FFrameValues & CurveValuesPerFrame)
```

AST с фрагментами · строки 278–344

```
280 Если (CurveNames.IsEmpty())
282   Вызывает UE_LOGF(LogRigMapperEditor, Error, "Failed to add empty curves list")
283   Возвращает false
285 Если (FrameTimes.IsEmpty())
287   Вызывает UE_LOGF(LogRigMapperEditor, Error, "Failed to add curves with no frame times")
288   Возвращает false
290 Если (CurveValuesPerFrame.Num() != FrameTimes.Num())
292   Вызывает UE_LOGF(LogRigMapperEditor, Error, "Failed to add curves: number of frames does not match expected number (%d vs %d)", CurveValuesPerFrame.Num(), FrameTimes.Num())
293   Возвращает false
296 Объявляет — const FFrameRate FrameRate = GetAnimSequenceRate(Target);
297 Если (!FrameRate.IsValid())
299   Вызывает UE_LOGF(LogRigMapperEditor, Error, "Invalid rate %f", FrameRate.AsDecimal())
300   Возвращает false
303 Объявляет — IAnimationDataController& Controller = Target->GetController();
304 Вызывает Controller.OpenBracket(LOCTEXT("PopulateNewAnimationOpenBracket", "Populate New Anim"))
305 Вызывает Controller.InitializeModel()
306 Вызывает Controller.RemoveAllAttributes(false)
307 Вызывает Controller.RemoveAllBoneTracks(false)
308 Вызывает Controller.RemoveAllCurvesOfType(ERawCurveTrackTypes::RCT_Float, false)
309 Вызывает Controller.RemoveAllCurvesOfType(ERawCurveTrackTypes::RCT_Transform, false)
310 Вызывает Controller.RemoveAllCurvesOfType(ERawCurveTrackTypes::RCT_Vector, false)
311 Вызывает Controller.SetNumberOfFrames(FrameTimes.Last().CeilToFrame().Value - FrameTimes[0].FloorToFrame().Value + 1, false)
314 Объявляет — const float TimeOffset = FrameRate.AsSeconds(FrameTimes[0]);
316 Цикл — for (int32 CurveIndex = 0; CurveIndex < CurveNames.Num(); CurveIndex++)
318   Объявляет — FAnimationCurveIdentifier CurveId = UAnimationCurveIdentifierExtensions::GetCurveIdentifier(Target->GetSkeleton(), *CurveNames[CurveIndex], ERawCurveTrackTypes::RCT_Float);
321   Если (CurveId.IsValid())
323     Вызывает Controller.AddCurve(CurveId, 4, false)
325     Цикл — for (int32 FrameIndex = 0; FrameIndex < FrameTimes.Num(); FrameIndex++)
327       Объявляет — const float Time = FrameRate.AsSeconds(FrameTimes[FrameIndex]) - TimeOffset;
328       Объявляет — const TOptional<float> Value = CurveValuesPerFrame[FrameIndex][CurveIndex];
330       Если (Value.IsSet())
332         Вызывает Controller.SetCurveKey(CurveId, FRichCurveKey(Time, Value.GetValue()), false)
338 Вызывает Controller.NotifyPopulated()
339 Вызывает Controller.CloseBracket()
341 Вызывает Target->MarkPackageDirty()
343 Возвращает true
```

<a id="sym-214858"></a>

## URigMapperEditorSubsystem::LoadCurveValuesFromAnimSequence

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorSubsystem.cpp, строка 347 · function

```
bool URigMapperEditorSubsystem::LoadCurveValuesFromAnimSequence(const UAnimSequence * InSource,const USkeleton * InSourceSkeleton,TArray<FName> & OutCurveNames,TArray<FFrameTime> & OutFrameTimes,FFrameValues & OutCurveValuesPerFrame,TArray<int32> & OutCurveFlags,TArray<FLinearColor> & OutCurveColors)
```

AST · строки 347–384

```
350 Объявляет — TArray<FString> CurveNames;
351 Если (LoadCurveValuesFromAnimSequence(InSource, CurveNames, OutFrameTimes, OutCurveValuesPerFrame))
353   Вызывает OutCurveNames.Reserve(CurveNames.Num())
354   Вызывает OutCurveFlags.Reserve(CurveNames.Num())
355   Вызывает OutCurveColors.Reserve(CurveNames.Num())
357   Объявляет — const IAnimationDataModel* SourceDataModel = InSource->GetDataModel();
359   Перебор — for (const FString& CurveName : CurveNames)
361     Объявляет — const FName CurCurveName(*CurveName);
362     Объявляет — const FAnimationCurveIdentifier CurCurveId = UAnimationCurveIdentifierExtensions::FindCurveIdentifier(InSourceSkeleton, CurCurveName, ERawCurveTrackTypes::RCT_Float);
364     Объявляет — const FFloatCurve* SourceCurve = SourceDataModel->FindFloatCurve(CurCurveId);
365     Если (SourceCurve)
367       Вызывает OutCurveFlags.Add(SourceCurve->GetCurveTypeFlags())
368       Вызывает OutCurveColors.Add(SourceCurve->Color)
370     Иначе
372       Возвращает false
375     Вызывает OutCurveNames.Add(CurCurveName)
378 Иначе
380   Возвращает false
383 Возвращает true
```

<a id="sym-214859"></a>

## URigMapperEditorSubsystem::LoadCurveValuesFromAnimSequence

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorSubsystem.cpp, строка 387 · function

```
bool URigMapperEditorSubsystem::LoadCurveValuesFromAnimSequence(const UAnimSequence * Source,TArray<FString> & CurveNames,TArray<FFrameTime> & FrameTimes,FFrameValues & CurveValuesPerFrame)
```

AST · строки 387–424

```
389 Объявляет — FFramePoses Poses;
391 Объявляет — const TArray<FFloatCurve>& FloatCurves = Source->GetDataModel()->GetFloatCurves();
393 Если (!FloatCurves.IsEmpty())
395   Вызывает FrameTimes.Reserve(FloatCurves[0].FloatCurve.GetNumKeys())
397   Перебор — for (const FFloatCurve& Curve : FloatCurves)
399     Объявляет — const FString CurveName = Curve.GetName().ToString();
402     Если (!Curve.FloatCurve.Keys.IsEmpty())
404       Вызывает CurveNames.AddUnique(CurveName)
406       Перебор — for (const FRichCurveKey& Key : Curve.FloatCurve.Keys)
408         Объявляет — const FFrameTime FrameNumber = GetAnimSequenceRate(Source).AsFrameTime(Key.Time);
409         Объявляет — int32 PoseIndex = FrameTimes.Find(FrameNumber);
411         Если (PoseIndex == INDEX_NONE)
413           Записывает в PoseIndex значение FrameTimes.Add(FrameNumber)
414           Вызывает Poses.AddDefaulted_GetRef().Reserve(FloatCurves.Num())
417         Вызывает Poses[PoseIndex].Add(CurveName, Key.Value)
423 Возвращает BakeSparseKeys(Poses, CurveNames, FrameTimes, CurveValuesPerFrame)
```

<a id="sym-214860"></a>

## URigMapperEditorSubsystem::ConvertAnimSequence

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorSubsystem.cpp, строка 426 · function

```
bool URigMapperEditorSubsystem::ConvertAnimSequence(const UAnimSequence * Source,UAnimSequence * Target,const TArray<URigMapperDefinition * > & Definitions)
```

AST с фрагментами · строки 426–440

```
428 Объявляет — TArray<FString> CurveNames;
429 Объявляет — TArray<FFrameTime> FrameTimes;
430 Объявляет — FFrameValues CurveValuesPerFrame;
432 Вызывает UE_LOGF(LogRigMapperEditor, Log, "Loading curves from anim sequence")
433 Если (!LoadCurveValuesFromAnimSequence(Source, CurveNames, FrameTimes, CurveValuesPerFrame))
435   Возвращает false
437 Вызывает UE_LOGF(LogRigMapperEditor, Log, "Converting curves to anim sequence: %d named curves, %d frame times, %d frame curves", CurveNames.Num(), FrameTimes.Num(), CurveValuesPerFrame.Num())
439 Возвращает ConvertCurveValuesToAnimSequence(CurveNames, FrameTimes, CurveValuesPerFrame, Target, Definitions)
```

<a id="sym-214861"></a>

## URigMapperEditorSubsystem::ConvertAnimSequenceNew

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorSubsystem.cpp, строка 442 · function

```
UAnimSequence * URigMapperEditorSubsystem::ConvertAnimSequenceNew(const UAnimSequence * Source,USkeletalMesh * TargetMesh,const TArray<URigMapperDefinition * > & Definitions,const FDirectoryPath & NewAssetPath,const FName NewAssetName)
```

AST · строки 442–465

```
444 Объявляет — UAnimSequence* NewSequence = CreateNewAnimSequence(NewAssetName.ToString(), NewAssetPath.Path, TargetMesh);
446 Если (NewSequence)
448   Записывает в NewSequence->ImportFileFramerate значение Source->ImportFileFramerate
449   Записывает в NewSequence->ImportResampleFramerate значение Source->ImportResampleFramerate
450   Вызывает SetAnimSequenceRate(NewSequence, GetAnimSequenceRate(Source), false)
452   Если (!ConvertAnimSequence(Source, NewSequence, Definitions))
454     Вызывает UE_LOGF(LogRigMapperEditor, Error, "Failed to convert anim sequence using selected RigMapper Definitions")
455     Возвращает nullptr
458   Вызывает NewSequence->PostLoad()
460 Иначе
462   Вызывает UE_LOGF(LogRigMapperEditor, Error, "Failed to create anim sequence %ls in folder %ls", *NewAssetName.ToString(), *NewAssetPath.Path)
464 Возвращает NewSequence
```

<a id="sym-214862"></a>

## URigMapperEditorSubsystem::ConvertCsvToAnimSequence

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorSubsystem.cpp, строка 467 · function

```
bool URigMapperEditorSubsystem::ConvertCsvToAnimSequence(const FFilePath & InputFile,UAnimSequence * Target,const TArray<URigMapperDefinition * > & Definitions)
```

AST · строки 467–479

```
469 Объявляет — TArray<FString> CurveNames;
470 Объявляет — TArray<FFrameTime> FrameTimes;
471 Объявляет — FFrameValues CurveValuesPerFrame;
473 Если (!LoadCurveValuesFromCsv(InputFile, CurveNames, FrameTimes, CurveValuesPerFrame))
475   Возвращает false
478 Возвращает ConvertCurveValuesToAnimSequence(CurveNames, FrameTimes, CurveValuesPerFrame, Target, Definitions)
```

<a id="sym-214863"></a>

## URigMapperEditorSubsystem::ConvertCsvToAnimSequenceNew

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorSubsystem.cpp, строка 481 · function

```
UAnimSequence * URigMapperEditorSubsystem::ConvertCsvToAnimSequenceNew(const FFilePath & InputFile,USkeletalMesh * TargetMesh,const TArray<URigMapperDefinition * > & Definitions,const FFrameRate & FrameRate,const FDirectoryPath & NewAssetPath,const FName NewAssetName)
```

AST · строки 481–493

```
483 Объявляет — UAnimSequence* NewSequence = CreateNewAnimSequence(NewAssetName.ToString(), NewAssetPath.Path, TargetMesh);
485 Вызывает SetAnimSequenceRate(NewSequence, FrameRate, true)
487 Если (!ConvertCsvToAnimSequence(InputFile, NewSequence, Definitions))
489   Возвращает nullptr
491 Вызывает NewSequence->PostLoad()
492 Возвращает NewSequence
```

<a id="sym-214864"></a>

## URigMapperEditorSubsystem::ConvertAnimSequenceToCsv

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorSubsystem.cpp, строка 495 · function

```
bool URigMapperEditorSubsystem::ConvertAnimSequenceToCsv(const UAnimSequence * Source,const FFilePath & OutputFile,const TArray<URigMapperDefinition * > & Definitions,bool bOutputIntermediateCsvFiles)
```

AST · строки 495–507

```
497 Объявляет — TArray<FString> CurveNames;
498 Объявляет — TArray<FFrameTime> FrameTimes;
499 Объявляет — FFrameValues CurveValuesPerFrame;
501 Если (!LoadCurveValuesFromAnimSequence(Source, CurveNames, FrameTimes, CurveValuesPerFrame))
503   Возвращает false
506 Возвращает ConvertCurveValuesToCsv(CurveNames, FrameTimes, CurveValuesPerFrame, OutputFile, Definitions, bOutputIntermediateCsvFiles)
```

<a id="sym-214865"></a>

## URigMapperEditorSubsystem::ConvertAnimSequenceToControlRigSection

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorSubsystem.cpp, строка 509 · function

```
bool URigMapperEditorSubsystem::ConvertAnimSequenceToControlRigSection(const UAnimSequence * Source,UMovieSceneControlRigParameterSection * Target,const TArray<URigMapperDefinition * > & Definitions)
```

AST · строки 509–521

```
511 Объявляет — TArray<FString> CurveNames;
512 Объявляет — TArray<FFrameTime> FrameTimes;
513 Объявляет — FFrameValues CurveValuesPerFrame;
515 Если (!LoadCurveValuesFromAnimSequence(Source, CurveNames, FrameTimes, CurveValuesPerFrame))
517   Возвращает false
520 Возвращает ConvertCurveValuesToControlRigSection(CurveNames, FrameTimes, CurveValuesPerFrame, Target, Definitions)
```

<a id="sym-214866"></a>

## URigMapperEditorSubsystem::ConvertAnimSequenceToControlRigSectionNew

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorSubsystem.cpp, строка 523 · function

```
UMovieSceneControlRigParameterSection * URigMapperEditorSubsystem::ConvertAnimSequenceToControlRigSectionNew(const UAnimSequence * Source,USkeletalMesh * TargetMesh,const TArray<URigMapperDefinition * > & Definitions,const TSubclassOf<UControlRig> & ControlRigClass,const FDirectoryPath & NewAssetPath,const FName NewAssetName)
```

AST · строки 523–541

```
525 Объявляет — UMovieSceneControlRigParameterSection* NewSection = CreateControlRigSequence(NewAssetPath.Path, NewAssetName.ToString(), Source->GetTypedOuter<UMovieScene>()->GetDisplayRate(), ControlRigClass, TargetMesh);
527 Объявляет — TArray<FString> CurveNames;
528 Объявляет — TArray<FFrameTime> FrameTimes;
529 Объявляет — FFrameValues CurveValuesPerFrame;
531 Если (!LoadCurveValuesFromAnimSequence(Source, CurveNames, FrameTimes, CurveValuesPerFrame))
533   Возвращает nullptr
536 Если (ConvertCurveValuesToControlRigSection(CurveNames, FrameTimes, CurveValuesPerFrame, NewSection, Definitions))
538   Возвращает NewSection
540 Возвращает nullptr
```

<a id="sym-214867"></a>

## URigMapperEditorSubsystem::ConvertCurveValuesToControlRigSection

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorSubsystem.cpp, строка 543 · function

```
bool URigMapperEditorSubsystem::ConvertCurveValuesToControlRigSection(TArray<FString> & CurveNames,const TArray<FFrameTime> & FrameTimes,FFrameValues & CurveValuesPerFrame,UMovieSceneControlRigParameterSection * Target,const TArray<URigMapperDefinition * > & Definitions)
```

AST · строки 543–570

```
545 Объявляет — TArray<FName> CurveNamesConverted;
546 Вызывает CurveNamesConverted.Reserve(CurveNames.Num())
547 Перебор — for (const FString& Str : CurveNames)
549   Вызывает CurveNamesConverted.Add(FName(*Str))
552 Объявляет — FRigMapperProcessor RigMapperProcessor(Definitions);
553 Если (!RigMapperProcessor.IsValid())
555   Возвращает false
558 Объявляет — FFrameValues InputCurveValuesPerFrame = CurveValuesPerFrame;
559 Вызывает RigMapperProcessor.EvaluateFrames(CurveNamesConverted, InputCurveValuesPerFrame, CurveNamesConverted, CurveValuesPerFrame)
562 Вызывает CurveNames.Empty()
563 Вызывает CurveNames.Reserve(CurveNamesConverted.Num())
564 Вызывает Algo::Transform(CurveNamesConverted, CurveNames, [](const FName& Name) { return Name.ToString(); })
569 Возвращает AddCurveValuesToControlRigSection(Target, CurveNames, FrameTimes, CurveValuesPerFrame)
```

<a id="sym-214868"></a>

## URigMapperEditorSubsystem::ConvertCurveValuesToControlRigSection::__anonf2c7a50d0302

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorSubsystem.cpp, строка 565 · function

```
URigMapperEditorSubsystem::ConvertCurveValuesToControlRigSection::__anonf2c7a50d0302(const FName& Name)
```

Лямбда AST · строки 565–567

```
564 Захват лямбды — []
566 Возвращает Name.ToString()
```

<a id="sym-214869"></a>

## GetChannelIndexFromCurveName

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorSubsystem.cpp, строка 572 · function

```
int32 GetChannelIndexFromCurveName(const FString & CurveName,const TArrayView<const FMovieSceneChannelMetaData> MetaData)
```

AST · строки 572–600

```
574 Объявляет — TArray<FString> Parts;
575 Вызывает CurveName.ParseIntoArray(Parts, TEXT("."))
577 Объявляет — const FString ControlName = Parts[0];
581 Объявляет — const FString ChannelTmName = ControlName + Parts.Last().ToUpper().Replace( TEXT("T"), TEXT(".Location.")).Replace( TEXT("R"), TEXT(".Rotation.")).Replace( TEXT("S"), TEXT(".Scale."));
585 Объявляет — const FString Channel2dName = ChannelTmName.Replace(TEXT(".Location"), TEXT(""));
587 Объявляет — int32 ChannelIndex = INDEX_NONE;
588 Цикл — for (int32 MetaDataIndex = 0; MetaDataIndex < MetaData.Num(); MetaDataIndex++)
590   Объявляет — const FString ChannelName = MetaData[MetaDataIndex].Name.ToString();
592   Если (ChannelName == ControlName || ChannelName == ChannelTmName || ChannelName == Channel2dName)
594     Записывает в ChannelIndex значение MetaDataIndex
595     Выходит из ближайшего цикла или switch — break;
599 Возвращает ChannelIndex
```

<a id="sym-214870"></a>

## URigMapperEditorSubsystem::AddCurveValuesToControlRigSection

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorSubsystem.cpp, строка 602 · function

```
bool URigMapperEditorSubsystem::AddCurveValuesToControlRigSection(UMovieSceneControlRigParameterSection * Target,const TArray<FString> & CurveNames,const TArray<FFrameTime> & FrameTimes,const FFrameValues & CurveValuesPerFrame)
```

AST · строки 602–664

```
604 Объявляет — const UMovieScene* MovieScene = Target->GetTypedOuter<UMovieScene>();
606 Вызывает check(MovieScene)
608 Если (CurveNames.IsEmpty() || FrameTimes.IsEmpty() || CurveValuesPerFrame.IsEmpty())
610   Возвращает false
613 Вызывает Target->Modify()
617 Объявляет — UControlRig* ControlRig = Target->GetControlRig();
618 Вызывает ControlRig->Modify()
619 Вызывает ControlRig->Initialize()
620 Вызывает ControlRig->RequestInit()
621 Вызывает ControlRig->Execute(FRigUnit_PrepareForExecution::EventName)
622 Вызывает Target->RecreateWithThisControlRig(ControlRig, true)
626 Если (const FMovieSceneChannelEntry* Entry = Target->GetChannelProxy().FindEntry(FMovieSceneFloatChannel::StaticStruct()->GetFName()))
628   Объявляет — const TArrayView<FMovieSceneChannel* const> Channels = Entry->GetChannels();
629   Если (Channels.IsEmpty())
631     Возвращает false
633   Объявляет — const TArrayView<const FMovieSceneChannelMetaData> MetaData = Entry->GetMetaData();
635   Цикл — for (int32 CurveIndex = 0; CurveIndex < CurveNames.Num(); CurveIndex++)
637     Объявляет — const int32 ChannelIndex = GetChannelIndexFromCurveName(CurveNames[CurveIndex], MetaData);
640     Если (Channels.IsValidIndex(ChannelIndex))
642       Объявляет — FMovieSceneFloatChannel* Channel = static_cast<FMovieSceneFloatChannel*>(Channels[ChannelIndex]);
645       Если (Channel->GetNumKeys() > 0)
647         Вызывает Channel->DeleteKeysFrom(Channel->GetTimes()[0] - 1, false)
650       Цикл — for (int32 FrameIndex = 0; FrameIndex < FrameTimes.Num(); FrameIndex++)
652         Объявляет — const TOptional<float> CurveValue = CurveValuesPerFrame[FrameIndex][CurveIndex];
654         Если (CurveValue.IsSet())
656           Объявляет — const FFrameNumber FrameNumber = MovieScene->GetTickResolution().AsFrameNumber(MovieScene->GetDisplayRate().AsSeconds(FrameTimes[FrameIndex]));
657           Вызывает Channel->AddCubicKey(FrameNumber, CurveValuesPerFrame[FrameIndex][CurveIndex].GetValue())
663 Возвращает true
```

<a id="sym-214871"></a>

## ChannelNameToCurveName

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorSubsystem.cpp, строка 666 · function

```
FString ChannelNameToCurveName(const FString & ChannelName,const TArray<FString> & CurveNames)
```

AST · строки 666–705

```
668 Если (CurveNames.Contains(ChannelName))
670   Возвращает ChannelName
673 Объявляет — TArray<FString> Parts;
674 Вызывает ChannelName.ParseIntoArray(Parts, TEXT("."))
676 Объявляет — const FString ControlName = Parts[0];
677 Объявляет — FString ChannelToCurve;
679 Если (Parts.Last() == ControlName)
682   Записывает в ChannelToCurve значение ControlName + ".ty"
684 Иначе
686   Если (Parts.Num() > 1)
688     Записывает в ChannelToCurve значение ControlName + Parts[1].Replace( TEXT("Location"), TEXT(".t")).Replace( TEXT("Rotation"), TEXT(".r")).Replace( TEXT("Scale"), TEXT(".s")).Replace( TEXT("X"), TEXT(".t")).Replace( TEXT("Y"), TEXT(".t"))
694     Обновляет ChannelToCurve операцией += с Parts.Last().ToLower()
699 Если (CurveNames.Contains(ChannelToCurve))
701   Возвращает ChannelToCurve
704 Возвращает ""
```

<a id="sym-214872"></a>

## URigMapperEditorSubsystem::LoadCurveValuesFromControlRigSection

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorSubsystem.cpp, строка 707 · function

```
bool URigMapperEditorSubsystem::LoadCurveValuesFromControlRigSection(const UMovieSceneControlRigParameterSection * Source,TArray<FString> & CurveNames,TArray<FFrameTime> & FrameTimes,FFrameValues & CurveValuesPerFrame,const TArray<FString> & InputNames)
```

AST · строки 707–756

```
709 Объявляет — FFramePoses Poses;
711 Объявляет — const UMovieScene* MovieScene = Source->GetTypedOuter<UMovieScene>();
712 Вызывает check(MovieScene)
715 Если (const FMovieSceneChannelEntry* Entry = Source->GetChannelProxy().FindEntry(FMovieSceneFloatChannel::StaticStruct()->GetFName()))
717   Объявляет — const TArrayView<FMovieSceneChannel* const> Channels = Entry->GetChannels();
718   Если (!Channels.IsEmpty())
720     Объявляет — const TArrayView<const FMovieSceneChannelMetaData> MetaData = Entry->GetMetaData();
721     Вызывает Poses.Reserve(Channels[0]->GetNumKeys())
723     Цикл — for (int32 ChannelIndex = 0; ChannelIndex < Channels.Num(); ChannelIndex++)
725       Объявляет — const FString ChannelName = MetaData[ChannelIndex].Name.ToString();
726       Объявляет — const FString CurveName = ChannelNameToCurveName(ChannelName, InputNames);
729       Если (!CurveName.IsEmpty())
731         Вызывает CurveNames.AddUnique(CurveName)
733         Объявляет — const FMovieSceneFloatChannel* Channel = static_cast<FMovieSceneFloatChannel*>(Channels[ChannelIndex]);
734         Объявляет — TArrayView<const FFrameNumber> KeyTimes = Channel->GetTimes();
735         Объявляет — TArrayView<const FMovieSceneFloatValue> KeyValues = Channel->GetValues();
737         Цикл — for (int32 KeyIndex = 0; KeyIndex < KeyTimes.Num() && KeyIndex < KeyValues.Num(); KeyIndex++)
739           Объявляет — const FFrameTime FrameNumber = MovieScene->GetDisplayRate().AsFrameTime(MovieScene->GetTickResolution().AsSeconds(KeyTimes[KeyIndex]));
740           Объявляет — int32 PoseIndex = FrameTimes.Find(FrameNumber);
742           Если (PoseIndex == INDEX_NONE)
744             Записывает в PoseIndex значение FrameTimes.Add(FrameNumber)
745             Вызывает Poses.AddDefaulted_GetRef().Reserve(Channels.Num())
748           Вызывает Poses[PoseIndex].Add(CurveName, KeyValues[KeyIndex].Value)
755 Возвращает BakeSparseKeys(Poses, CurveNames, FrameTimes, CurveValuesPerFrame)
```

<a id="sym-214873"></a>

## URigMapperEditorSubsystem::ConvertControlRigSection

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorSubsystem.cpp, строка 758 · function

```
bool URigMapperEditorSubsystem::ConvertControlRigSection(const UMovieSceneControlRigParameterSection * Source,UMovieSceneControlRigParameterSection * Target,const TArray<URigMapperDefinition * > & Definitions)
```

AST · строки 758–774

```
760 Объявляет — TArray<FString> CurveNames;
761 Объявляет — TArray<FFrameTime> FrameTimes;
762 Объявляет — FFrameValues CurveValuesPerFrame;
764 Если (Definitions.IsEmpty())
766   Возвращает false
768 Если (!LoadCurveValuesFromControlRigSection(Source, CurveNames, FrameTimes, CurveValuesPerFrame, Definitions[0]->Inputs))
770   Возвращает false
773 Возвращает ConvertCurveValuesToControlRigSection(CurveNames, FrameTimes, CurveValuesPerFrame, Target, Definitions)
```

<a id="sym-214874"></a>

## URigMapperEditorSubsystem::ConvertControlRigSectionNew

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorSubsystem.cpp, строка 776 · function

```
UMovieSceneControlRigParameterSection * URigMapperEditorSubsystem::ConvertControlRigSectionNew(const UMovieSceneControlRigParameterSection * Source,USkeletalMesh * TargetMesh,const TArray<URigMapperDefinition * > & Definitions,const TSubclassOf<UControlRig> & ControlRigClass,const FDirectoryPath & NewAssetPath,const FName NewAssetName)
```

AST · строки 776–785

```
778 Объявляет — UMovieSceneControlRigParameterSection* NewSection = CreateControlRigSequence(NewAssetPath.Path, NewAssetName.ToString(), Source->GetTypedOuter<UMovieScene>()->GetDisplayRate(), ControlRigClass, TargetMesh);
780 Если (ConvertControlRigSection(Source, NewSection, Definitions))
782   Возвращает NewSection
784 Возвращает nullptr
```

<a id="sym-214875"></a>

## URigMapperEditorSubsystem::ConvertCsvToControlRigSection

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorSubsystem.cpp, строка 787 · function

```
bool URigMapperEditorSubsystem::ConvertCsvToControlRigSection(const FFilePath & InputFile,UMovieSceneControlRigParameterSection * Target,const TArray<URigMapperDefinition * > & Definitions)
```

AST · строки 787–799

```
789 Объявляет — TArray<FString> CurveNames;
790 Объявляет — TArray<FFrameTime> FrameTimes;
791 Объявляет — FFrameValues CurveValuesPerFrame;
793 Если (!LoadCurveValuesFromCsv(InputFile, CurveNames, FrameTimes, CurveValuesPerFrame))
795   Возвращает false
798 Возвращает ConvertCurveValuesToControlRigSection(CurveNames, FrameTimes, CurveValuesPerFrame, Target, Definitions)
```

<a id="sym-214876"></a>

## URigMapperEditorSubsystem::ConvertCsvToControlRigSectionNew

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorSubsystem.cpp, строка 801 · function

```
UMovieSceneControlRigParameterSection * URigMapperEditorSubsystem::ConvertCsvToControlRigSectionNew(const FFilePath & InputFile,USkeletalMesh * TargetMesh,const TArray<URigMapperDefinition * > & Definitions,const FFrameRate & FrameRate,const TSubclassOf<UControlRig> & ControlRigClass,const FDirectoryPath & NewAssetPath,const FName NewAssetName)
```

AST · строки 801–810

```
803 Объявляет — UMovieSceneControlRigParameterSection* NewSection = CreateControlRigSequence(NewAssetPath.Path, NewAssetName.ToString(), FrameRate, ControlRigClass, TargetMesh);
805 Если (ConvertCsvToControlRigSection(InputFile, NewSection, Definitions))
807   Возвращает NewSection
809 Возвращает nullptr
```

<a id="sym-214877"></a>

## URigMapperEditorSubsystem::ConvertControlRigSectionToCsv

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorSubsystem.cpp, строка 812 · function

```
bool URigMapperEditorSubsystem::ConvertControlRigSectionToCsv(const UMovieSceneControlRigParameterSection * Source,const FFilePath & OutputFile,const TArray<URigMapperDefinition * > & Definitions,bool bOutputIntermediateCsvFiles)
```

AST · строки 812–828

```
814 Объявляет — TArray<FString> CurveNames;
815 Объявляет — TArray<FFrameTime> FrameTimes;
816 Объявляет — FFrameValues CurveValuesPerFrame;
818 Если (Definitions.IsEmpty())
820   Возвращает false
822 Если (!LoadCurveValuesFromControlRigSection(Source, CurveNames, FrameTimes, CurveValuesPerFrame, Definitions[0]->Inputs))
824   Возвращает false
827 Возвращает ConvertCurveValuesToCsv(CurveNames, FrameTimes, CurveValuesPerFrame, OutputFile, Definitions, bOutputIntermediateCsvFiles)
```

<a id="sym-214878"></a>

## URigMapperEditorSubsystem::ConvertControlRigSectionToAnimSequence

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorSubsystem.cpp, строка 830 · function

```
bool URigMapperEditorSubsystem::ConvertControlRigSectionToAnimSequence(const UMovieSceneControlRigParameterSection * Source,UAnimSequence * Target,const TArray<URigMapperDefinition * > & Definitions)
```

AST · строки 830–846

```
832 Объявляет — TArray<FString> CurveNames;
833 Объявляет — TArray<FFrameTime> FrameTimes;
834 Объявляет — FFrameValues CurveValuesPerFrame;
836 Если (Definitions.IsEmpty())
838   Возвращает false
840 Если (!LoadCurveValuesFromControlRigSection(Source, CurveNames, FrameTimes, CurveValuesPerFrame, Definitions[0]->Inputs))
842   Возвращает false
845 Возвращает ConvertCurveValuesToAnimSequence(CurveNames, FrameTimes, CurveValuesPerFrame, Target, Definitions)
```

<a id="sym-214879"></a>

## URigMapperEditorSubsystem::ConvertControlRigSectionToAnimSequenceNew

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorSubsystem.cpp, строка 848 · function

```
UAnimSequence * URigMapperEditorSubsystem::ConvertControlRigSectionToAnimSequenceNew(const UMovieSceneControlRigParameterSection * Source,USkeletalMesh * TargetMesh,const TArray<URigMapperDefinition * > & Definitions,const FDirectoryPath & NewAssetPath,const FName NewAssetName)
```

AST · строки 848–878

```
850 Объявляет — ULevelSequence* Sequence = GetSequenceFromSection(Source);
851 Если (!Sequence || !Sequence->GetMovieScene())
853   Возвращает nullptr
856 Объявляет — UAnimSequence* NewSequence = CreateNewAnimSequence(NewAssetName.ToString(), NewAssetPath.Path, TargetMesh);
857 Вызывает SetAnimSequenceRate(NewSequence, Sequence->GetMovieScene()->GetDisplayRate(), true)
859 Объявляет — TArray<FString> CurveNames;
860 Объявляет — TArray<FFrameTime> FrameTimes;
861 Объявляет — FFrameValues CurveValuesPerFrame;
863 Если (Definitions.IsEmpty())
865   Возвращает nullptr
867 Если (!LoadCurveValuesFromControlRigSection(Source, CurveNames, FrameTimes, CurveValuesPerFrame, Definitions[0]->Inputs))
869   Возвращает nullptr
872 Если (!ConvertCurveValuesToAnimSequence(CurveNames, FrameTimes, CurveValuesPerFrame, NewSequence, Definitions))
874   Возвращает nullptr
876 Вызывает NewSequence->PostLoad()
877 Возвращает NewSequence
```

<a id="sym-214880"></a>

## URigMapperEditorSubsystem::LoadCurveValuesFromCsv

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorSubsystem.cpp, строка 880 · function

```
bool URigMapperEditorSubsystem::LoadCurveValuesFromCsv(const FFilePath & InputFile,TArray<FString> & CurveNames,TArray<FFrameTime> & FrameTimes,FFrameValues & CurveValuesPerFrame)
```

AST · строки 880–941

```
882 Объявляет — FFramePoses Poses;
884 Объявляет — TArray<FString> CsvLines;
886 Если (!FFileHelper::LoadFileToStringArray(CsvLines, *InputFile.FilePath))
888   Возвращает false
891 Вызывает CsvLines.RemoveAt(0)
893 Объявляет — int32 PoseIndex = INDEX_NONE;
894 Объявляет — FFrameTime LastFrameNumber(0);
895 Объявляет — FString LastCurveName;
897 Объявляет — int32 NumberCurves = 1;
900 Перебор — for (const FString& Line : CsvLines)
902   Объявляет — TArray<FString> Parts;
905   Если (Line.Replace(TEXT(" "), TEXT("")).ParseIntoArray(Parts, TEXT(",")) != 3)
908     Переходит к следующей итерации — continue;
910   Объявляет — const FString& CurveName = Parts[0];
911   Объявляет — const FFrameNumber FrameNumber = FCString::Atoi(*Parts[1]);
912   Объявляет — const float CurveValue = FCString::Atof(*Parts[2]);
914   Если (CurveName != LastCurveName)
916     Вызывает CurveNames.AddUnique(CurveName)
917     Записывает в LastCurveName значение CurveName
920   Если (FrameNumber != LastFrameNumber || PoseIndex == INDEX_NONE)
922     Записывает в PoseIndex значение FrameTimes.Find(FFrameTime(FrameNumber))
923     Записывает в LastFrameNumber значение FrameNumber
926   Если (PoseIndex == INDEX_NONE)
928     Записывает в PoseIndex значение FrameTimes.Add(FrameNumber)
929     Вызывает Poses.AddDefaulted_GetRef().Reserve(NumberCurves)
932   Вызывает Poses[PoseIndex].Add(CurveName, CurveValue)
934   Если (Poses[PoseIndex].Num() > NumberCurves)
936     Записывает в NumberCurves значение Poses[PoseIndex].Num()
940 Возвращает BakeSparseKeys(Poses, CurveNames, FrameTimes, CurveValuesPerFrame)
```

<a id="sym-214881"></a>

## URigMapperEditorSubsystem::WriteCurveValuesToCsv

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorSubsystem.cpp, строка 943 · function

```
bool URigMapperEditorSubsystem::WriteCurveValuesToCsv(const FFilePath & OutputFile,const TArray<FString> & CurveNames,const TArray<FFrameTime> & FrameTimes,const FFrameValues & CurveValuesPerFrame)
```

AST · строки 943–960

```
945 Объявляет — TArray<FString> CsvLines;
946 Вызывает CsvLines.Add(TEXT("curve_name, frame_number, value"))
948 Цикл — for (int32 FrameIndex = 0; FrameIndex < FrameTimes.Num(); FrameIndex++)
950   Цикл — for (int32 CurveIndex = 0; CurveIndex < CurveNames.Num(); CurveIndex++)
952     Если (CurveValuesPerFrame[FrameIndex][CurveIndex].IsSet())
954       Вызывает CsvLines.Add(FString::Printf(TEXT("%s, %d, %f"), *CurveNames[CurveIndex], FrameTimes[FrameIndex].RoundToFrame().Value, CurveValuesPerFrame[FrameIndex][CurveIndex].GetValue()))
959 Возвращает FFileHelper::SaveStringArrayToFile(CsvLines, *OutputFile.FilePath)
```

<a id="sym-214882"></a>

## URigMapperEditorSubsystem::BakeSparseKeys

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorSubsystem.cpp, строка 962 · function

```
bool URigMapperEditorSubsystem::BakeSparseKeys(const FFramePoses & Poses,const TArray<FString> & CurveNames,TArray<FFrameTime> & FrameTimes,FFrameValues & CurveValuesPerFrame)
```

AST с фрагментами · строки 962–1038

```
964 Если (Poses.IsEmpty())
966   Вызывает UE_LOGF(LogRigMapperEditor, Error, "Failed to bake sparse keys: not enough poses")
967   Возвращает false
969 Если (CurveNames.IsEmpty())
971   Вызывает UE_LOGF(LogRigMapperEditor, Error, "Failed to bake sparse keys: not enough curves")
972   Возвращает false
974 Если (Poses.Num() != FrameTimes.Num())
976   Вызывает UE_LOGF(LogRigMapperEditor, Error, "Number of poses does not match number of frame times (%d vs %d)", Poses.Num(), FrameTimes.Num())
977   Возвращает false
981 Объявляет — TArray<FFrameTime> FrameTimesInOrder = FrameTimes;
982 Вызывает FrameTimesInOrder.Sort()
984 Вызывает CurveValuesPerFrame.Reset(FrameTimesInOrder.Num())
985 Цикл — for (int32 FrameIndex = 0; FrameIndex < FrameTimes.Num(); FrameIndex += 1)
987   Вызывает CurveValuesPerFrame.AddDefaulted_GetRef().AddZeroed(CurveNames.Num())
990 Объявляет — TArray<FString> BakedCurves;
991 Вызывает BakedCurves.Reserve(CurveNames.Num())
994 Цикл — for (int32 FrameIndex = 0; FrameIndex < FrameTimes.Num() && BakedCurves.Num() < CurveNames.Num(); FrameIndex += 1)
996   Объявляет — const int32 ActualFrameIndex = FrameTimes.Find(FrameTimesInOrder[FrameIndex]);
998   Перебор — for (const TPair<FString, float>& Keyframe : Poses[ActualFrameIndex])
1000     Объявляет — const FString& CurveName = Keyframe.Key;
1002     Если (BakedCurves.Contains(CurveName))
1004       Переходит к следующей итерации — continue;
1006     Вызывает BakedCurves.Add(CurveName)
1008     Объявляет — const float CurveValue = Keyframe.Value;
1009     Объявляет — const int32 CurveIndex = CurveNames.Find(CurveName);
1011     Вызывает SparseBakeCurve(CurveName, CurveIndex, CurveValue, CurveValuesPerFrame, FrameTimesInOrder, FrameIndex, Poses, FrameTimes, ActualFrameIndex)
1013     Если (BakedCurves.Num() == CurveNames.Num())
1015       Выходит из ближайшего цикла или switch — break;
1020 Записывает в FrameTimes значение FrameTimesInOrder
1022 Если (CurveValuesPerFrame.Num() != FrameTimes.Num())
1024   Вызывает UE_LOGF(LogRigMapperEditor, Error, "Number of baked frames does not match number of frame times (%d vs %d)", CurveValuesPerFrame.Num(), FrameTimes.Num())
1025   Возвращает false
1027 Если (CurveValuesPerFrame[0].Num() != CurveNames.Num())
1029   Вызывает UE_LOGF(LogRigMapperEditor, Error, "Number of curves in first frame does not match expected number of curves (%d vs %d)", CurveValuesPerFrame[0].Num(), CurveNames.Num())
1030   Возвращает false
1032 Если (CurveValuesPerFrame.Last().Num() != CurveNames.Num())
1034   Вызывает UE_LOGF(LogRigMapperEditor, Error, "Number of curves in last frame does not match expected number of curves (%d vs %d)", CurveValuesPerFrame.Last().Num(), CurveNames.Num())
1035   Возвращает false
1037 Возвращает true
```

<a id="sym-214883"></a>

## URigMapperEditorSubsystem::SparseBakeCurve

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperEditorSubsystem.cpp, строка 1040 · function

```
void URigMapperEditorSubsystem::SparseBakeCurve(const FString & CurveName,int32 CurveIndex,float CurveValue,FFrameValues & CurveValuesPerFrame,const TArray<FFrameTime> & FrameTimesInOrder,int32 FrameIndex,const FFramePoses & Poses,const TArray<FFrameTime> & FrameTimes,const int32 ActualFrameIndex)
```

AST · строки 1040–1088

```
1045 Цикл — for (int32 BakeFrameIndex = 0; BakeFrameIndex <= FrameIndex; BakeFrameIndex += 1)
1047   Записывает в CurveValuesPerFrame[BakeFrameIndex][CurveIndex] значение CurveValue
1050 Объявляет — float LastKeyedValue = CurveValue;
1051 Объявляет — int32 LastKeyedFrameIndex = FrameIndex;
1052 Объявляет — int32 ActualLastKeyedFrameIndex = ActualFrameIndex;
1055 Цикл — for (int32 BakeFrameIndex = FrameIndex + 1; BakeFrameIndex < FrameTimes.Num(); BakeFrameIndex += 1)
1057   Объявляет — const int32 ActualBakeFrameIndex = FrameTimes.Find(FrameTimesInOrder[BakeFrameIndex]);
1060   Если (Poses[ActualBakeFrameIndex].Contains(CurveName))
1063     Записывает в CurveValuesPerFrame[BakeFrameIndex][CurveIndex] значение Poses[ActualBakeFrameIndex][CurveName]
1064     Записывает в LastKeyedValue значение CurveValuesPerFrame[BakeFrameIndex][CurveIndex].Get(0)
1067     Если (BakeFrameIndex > LastKeyedFrameIndex + 1)
1070       Цикл — for (int32 LerpFrameIndex = LastKeyedFrameIndex + 1; LerpFrameIndex < BakeFrameIndex; LerpFrameIndex += 1)
1072         Объявляет — const double LerpAlpha = (FrameTimesInOrder[LerpFrameIndex].AsDecimal() - FrameTimesInOrder[LastKeyedFrameIndex].AsDecimal()) / (FrameTimesInOrder[BakeFrameIndex].AsDecimal() - FrameTimesInOrder[LastKeyedFrameIndex].AsDecimal());
1073         Объявляет — const double LerpValue = FMath::Lerp(Poses[ActualLastKeyedFrameIndex][CurveName], Poses[ActualBakeFrameIndex][CurveName], LerpAlpha);
1075         Записывает в CurveValuesPerFrame[LerpFrameIndex][CurveIndex] значение LerpValue
1078     Записывает в LastKeyedFrameIndex значение BakeFrameIndex
1079     Записывает в ActualLastKeyedFrameIndex значение ActualBakeFrameIndex
1081   Иначе
1085     Записывает в CurveValuesPerFrame[BakeFrameIndex][CurveIndex] значение LastKeyedValue
```

<a id="sym-214884"></a>

## GetGraphNodeClassForFeatureType

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.cpp, строка 11 · function

```
UClass * GetGraphNodeClassForFeatureType(ERigMapperFeatureType InNodeType)
```

AST · строки 11–24

```
13 Выбор ветви — switch (InNodeType)
15   Ветка ERigMapperFeatureType::Input
15     Возвращает URigMapperDefinitionEditorGraphNode_Input::StaticClass()
16   Ветка ERigMapperFeatureType::WeightedSum
16     Возвращает URigMapperDefinitionEditorGraphNode_WeightedSum::StaticClass()
17   Ветка ERigMapperFeatureType::SDK
17     Возвращает URigMapperDefinitionEditorGraphNode_SDK::StaticClass()
18   Ветка ERigMapperFeatureType::Multiply
18     Возвращает URigMapperDefinitionEditorGraphNode_Multiply::StaticClass()
19   Ветка ERigMapperFeatureType::MathOp
19     Возвращает URigMapperDefinitionEditorGraphNode_MathOp::StaticClass()
20   Ветка ERigMapperFeatureType::Output
20     Возвращает URigMapperDefinitionEditorGraphNode_Output::StaticClass()
21   Ветка ERigMapperFeatureType::NullOutput
21     Возвращает URigMapperDefinitionEditorGraphNode_NullOutput::StaticClass()
22   Ветка default
22     Возвращает URigMapperDefinitionEditorGraphNode::StaticClass()
```

<a id="sym-214885"></a>

## URigMapperDefinitionEditorGraph::URigMapperDefinitionEditorGraph

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.cpp, строка 26 · function

```
URigMapperDefinitionEditorGraph::URigMapperDefinitionEditorGraph(const FObjectInitializer & ObjectInitializer)
```

AST · строки 26–29

```
26 Инициализирует — : Super(ObjectInitializer)
28 Записывает в Schema значение URigMapperDefinitionEditorGraphSchema::StaticClass()
```

<a id="sym-214886"></a>

## URigMapperDefinitionEditorGraph::Initialize

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.cpp, строка 31 · function

```
void URigMapperDefinitionEditorGraph::Initialize(URigMapperDefinition * InDefinition)
```

Выполняет присваивание WeakDefinition из InDefinition. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 31–34

```
33 Записывает в WeakDefinition значение InDefinition
```

<a id="sym-214887"></a>

## URigMapperDefinitionEditorGraph::ApplyToDefinition

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.cpp, строка 36 · function

```
void URigMapperDefinitionEditorGraph::ApplyToDefinition()
```

AST · строки 36–61

```
38 Если (!WeakDefinition.IsValid())
40   Завершает вызов без значения
42 Объявляет — URigMapperDefinition* Definition = WeakDefinition.Get();
45 Вызывает Definition->Inputs.Empty()
46 Вызывает Definition->Features.Multiply.Empty()
47 Вызывает Definition->Features.WeightedSums.Empty()
48 Вызывает Definition->Features.SDKs.Empty()
49 Вызывает Definition->Features.MathOps.Empty()
50 Вызывает Definition->Outputs.Empty()
51 Вызывает Definition->NullOutputs.Empty()
54 Перебор — for (UEdGraphNode* Node : Nodes)
56   Если (URigMapperDefinitionEditorGraphNode* RigMapperNode = Cast<URigMapperDefinitionEditorGraphNode>(Node))
58     Вызывает RigMapperNode->ApplyToDefinition(Definition)
```

<a id="sym-214888"></a>

## URigMapperDefinitionEditorGraph::RebuildGraph

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.cpp, строка 63 · function

```
void URigMapperDefinitionEditorGraph::RebuildGraph()
```

AST · строки 63–70

```
65 Вызывает RemoveAllNodes()
66 Вызывает ConstructNodes()
67 Вызывает NotifyGraphChanged()
68 Вызывает RequestRefreshLayout(true)
69 Вызывает OnGraphStructureUpdated.Broadcast()
```

<a id="sym-214889"></a>

## URigMapperDefinitionEditorGraph::ConstructNodes

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.cpp, строка 72 · function

```
void URigMapperDefinitionEditorGraph::ConstructNodes()
```

AST · строки 72–112

```
74 Если (!WeakDefinition.IsValid())
76   Завершает вызов без значения
78 Объявляет — URigMapperDefinition* Definition = WeakDefinition.Get();
80 Перебор — for (const TPair<FString, FString>& Output : Definition->Outputs)
82   Вызывает ConstructGraphNodesRec(Definition, Output.Key, true)
86 Объявляет — TArray<FString> FeatureNames;
87 Вызывает Definition->Features.GetFeatureNames(FeatureNames)
88 Перебор — for (const FString& Feature : FeatureNames)
90   Если (!WSNodes.Contains(Feature) && !SDKNodes.Contains(Feature) && !MathNodes.Contains(Feature) && !MultiplyNodes.Contains(Feature))
95     Вызывает ConstructGraphNodesRec(Definition, Feature, false)
98 Перебор — for (const FString& Input : Definition->Inputs)
100   Если (!InputNodes.Contains(Input))
102     Вызывает ConstructGraphNode(Input, ERigMapperFeatureType::Input)
105 Перебор — for (const FString& NullOutput : Definition->NullOutputs)
107   Если (!NullOutputNodes.Contains(NullOutput))
109     Вызывает ConstructGraphNode(NullOutput, ERigMapperFeatureType::NullOutput)
```

<a id="sym-214890"></a>

## URigMapperDefinitionEditorGraph::GetNodesByName

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.cpp, строка 114 · function

```
TArray<URigMapperDefinitionEditorGraphNode * > URigMapperDefinitionEditorGraph::GetNodesByName(const TArray<FString> & Inputs,const TArray<FString> & Features,const TArray<FString> & Outputs,const TArray<FString> & NullOutputs) const
```

AST · строки 114–139

```
116 Объявляет — TArray<URigMapperDefinitionEditorGraphNode*> OutNodes;
117 Вызывает OutNodes.Reserve(Inputs.Num() + Features.Num() + Outputs.Num() + NullOutputs.Num())
119 Объявляет — auto AddNodesByNameFromMap = [&OutNodes](const TArray<FString>& InArray, TMap<FString, URigMapperDefinitionEditorGraphNode*> InMap) { for (const FString& NodeName : InArray) { if (URigMapperDefinitionEditorGraphNode** Node = InMap.Find(NodeName)) { OutNodes.Add(*Node); } } };
130 Вызывает AddNodesByNameFromMap(Inputs, InputNodes)
131 Вызывает AddNodesByNameFromMap(Features, SDKNodes)
132 Вызывает AddNodesByNameFromMap(Features, WSNodes)
133 Вызывает AddNodesByNameFromMap(Features, MultiplyNodes)
134 Вызывает AddNodesByNameFromMap(Features, MathNodes)
135 Вызывает AddNodesByNameFromMap(Outputs, OutputNodes)
136 Вызывает AddNodesByNameFromMap(NullOutputs, NullOutputNodes)
138 Возвращает OutNodes
```

<a id="sym-214891"></a>

## URigMapperDefinitionEditorGraph::GetNodesByName::__anonfa6209a10102

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.cpp, строка 120 · function

```
URigMapperDefinitionEditorGraph::GetNodesByName::__anonfa6209a10102(const TArray<FString>& InArray, TMap<FString, URigMapperDefinitionEditorGraphNode*> InMap)
```

Лямбда AST · строки 120–128

```
119 Захват лямбды — [&OutNodes]
121 Перебор — for (const FString& NodeName : InArray)
123   Если (URigMapperDefinitionEditorGraphNode** Node = InMap.Find(NodeName))
125     Вызывает OutNodes.Add(*Node)
```

<a id="sym-214892"></a>

## URigMapperDefinitionEditorGraph::FindFeatureNodeByName

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.cpp, строка 141 · function

```
URigMapperDefinitionEditorGraphNode * URigMapperDefinitionEditorGraph::FindFeatureNodeByName(const FString & InNodeName)
```

AST · строки 141–164

```
143 Если (URigMapperDefinitionEditorGraphNode* FoundNode = WSNodes.FindRef(InNodeName))
145   Возвращает FoundNode
147 Если (URigMapperDefinitionEditorGraphNode* FoundNode = SDKNodes.FindRef(InNodeName))
149   Возвращает FoundNode
151 Если (URigMapperDefinitionEditorGraphNode* FoundNode = MultiplyNodes.FindRef(InNodeName))
153   Возвращает FoundNode
155 Если (URigMapperDefinitionEditorGraphNode* FoundNode = MathNodes.FindRef(InNodeName))
157   Возвращает FoundNode
159 Если (URigMapperDefinitionEditorGraphNode* FoundNode = InputNodes.FindRef(InNodeName))
161   Возвращает FoundNode
163 Возвращает nullptr
```

<a id="sym-214893"></a>

## URigMapperDefinitionEditorGraph::FindOutputNodeByName

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.cpp, строка 166 · function

```
URigMapperDefinitionEditorGraphNode * URigMapperDefinitionEditorGraph::FindOutputNodeByName(const FString & InNodeName)
```

AST · строки 166–177

```
168 Если (URigMapperDefinitionEditorGraphNode* FoundNode = OutputNodes.FindRef(InNodeName))
170   Возвращает FoundNode
172 Если (URigMapperDefinitionEditorGraphNode* FoundNode = NullOutputNodes.FindRef(InNodeName))
174   Возвращает FoundNode
176 Возвращает nullptr
```

<a id="sym-214894"></a>

## URigMapperDefinitionEditorGraph::GetNodesByType

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.cpp, строка 179 · function

```
TArray<FString> URigMapperDefinitionEditorGraph::GetNodesByType(ERigMapperFeatureType InNodeType) const
```

AST · строки 179–209

```
181 Объявляет — TArray<FString> OutNodeNames;
182 Выбор ветви — switch (InNodeType)
184   Ветка ERigMapperFeatureType::Input
185     Вызывает InputNodes.GenerateKeyArray(OutNodeNames)
186     Выходит из ближайшего цикла или switch — break;
187   Ветка ERigMapperFeatureType::WeightedSum
188     Вызывает WSNodes.GenerateKeyArray(OutNodeNames)
189     Выходит из ближайшего цикла или switch — break;
190   Ветка ERigMapperFeatureType::SDK
191     Вызывает SDKNodes.GenerateKeyArray(OutNodeNames)
192     Выходит из ближайшего цикла или switch — break;
193   Ветка ERigMapperFeatureType::Multiply
194     Вызывает MultiplyNodes.GenerateKeyArray(OutNodeNames)
195     Выходит из ближайшего цикла или switch — break;
196   Ветка ERigMapperFeatureType::MathOp
197     Вызывает MathNodes.GenerateKeyArray(OutNodeNames)
198     Выходит из ближайшего цикла или switch — break;
199   Ветка ERigMapperFeatureType::Output
200     Вызывает OutputNodes.GenerateKeyArray(OutNodeNames)
201     Выходит из ближайшего цикла или switch — break;
202   Ветка ERigMapperFeatureType::NullOutput
203     Вызывает NullOutputNodes.GenerateKeyArray(OutNodeNames)
204     Выходит из ближайшего цикла или switch — break;
205   Ветка default
206     Выходит из ближайшего цикла или switch — break;
208 Возвращает OutNodeNames
```

<a id="sym-214895"></a>

## URigMapperDefinitionEditorGraph::UpdateNodeNameInMap

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.cpp, строка 211 · function

```
bool URigMapperDefinitionEditorGraph::UpdateNodeNameInMap(const FString & InOldName,const FString & InNewName,const ERigMapperFeatureType InNodeType)
```

AST · строки 211–275

```
213 Выбор ветви — switch (InNodeType)
215   Ветка ERigMapperFeatureType::WeightedSum
216     Если (URigMapperDefinitionEditorGraphNode* FoundNode = WSNodes.FindRef(InOldName))
218       Вызывает WSNodes.Add(InNewName, FoundNode)
219       Вызывает WSNodes.Remove(InOldName)
220       Возвращает true
222     Выходит из ближайшего цикла или switch — break;
223   Ветка ERigMapperFeatureType::SDK
224     Если (URigMapperDefinitionEditorGraphNode* FoundNode = SDKNodes.FindRef(InOldName))
226       Вызывает SDKNodes.Add(InNewName, FoundNode)
227       Вызывает SDKNodes.Remove(InOldName)
228       Возвращает true
230     Выходит из ближайшего цикла или switch — break;
231   Ветка ERigMapperFeatureType::Multiply
232     Если (URigMapperDefinitionEditorGraphNode* FoundNode = MultiplyNodes.FindRef(InOldName))
234       Вызывает MultiplyNodes.Add(InNewName, FoundNode)
235       Вызывает MultiplyNodes.Remove(InOldName)
236       Возвращает true
238     Выходит из ближайшего цикла или switch — break;
239   Ветка ERigMapperFeatureType::MathOp
240     Если (URigMapperDefinitionEditorGraphNode* FoundNode = MathNodes.FindRef(InOldName))
242       Вызывает MathNodes.Add(InNewName, FoundNode)
243       Вызывает MathNodes.Remove(InOldName)
244       Возвращает true
246     Выходит из ближайшего цикла или switch — break;
247   Ветка ERigMapperFeatureType::Input
248     Если (URigMapperDefinitionEditorGraphNode* FoundNode = InputNodes.FindRef(InOldName))
250       Вызывает InputNodes.Add(InNewName, FoundNode)
251       Вызывает InputNodes.Remove(InOldName)
252       Возвращает true
254     Выходит из ближайшего цикла или switch — break;
255   Ветка ERigMapperFeatureType::Output
256     Если (URigMapperDefinitionEditorGraphNode* FoundNode = OutputNodes.FindRef(InOldName))
258       Вызывает OutputNodes.Add(InNewName, FoundNode)
259       Вызывает OutputNodes.Remove(InOldName)
260       Возвращает true
262     Выходит из ближайшего цикла или switch — break;
263   Ветка ERigMapperFeatureType::NullOutput
264     Если (URigMapperDefinitionEditorGraphNode* FoundNode = NullOutputNodes.FindRef(InOldName))
266       Вызывает NullOutputNodes.Add(InNewName, FoundNode)
267       Вызывает NullOutputNodes.Remove(InOldName)
268       Возвращает true
270     Выходит из ближайшего цикла или switch — break;
271   Ветка default
272     Выходит из ближайшего цикла или switch — break;
274 Возвращает false
```

<a id="sym-214896"></a>

## URigMapperDefinitionEditorGraph::RemoveNodeFromMap

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.cpp, строка 277 · function

```
bool URigMapperDefinitionEditorGraph::RemoveNodeFromMap(const FString & InNodeName,const ERigMapperFeatureType InNodeType)
```

AST · строки 277–306

```
279 Выбор ветви — switch (InNodeType)
281   Ветка ERigMapperFeatureType::WeightedSum
282     Вызывает WSNodes.Remove(InNodeName)
283     Выходит из ближайшего цикла или switch — break;
284   Ветка ERigMapperFeatureType::SDK
285     Вызывает SDKNodes.Remove(InNodeName)
286     Выходит из ближайшего цикла или switch — break;
287   Ветка ERigMapperFeatureType::Multiply
288     Вызывает MultiplyNodes.Remove(InNodeName)
289     Выходит из ближайшего цикла или switch — break;
290   Ветка ERigMapperFeatureType::MathOp
291     Вызывает MathNodes.Remove(InNodeName)
292     Выходит из ближайшего цикла или switch — break;
293   Ветка ERigMapperFeatureType::Input
294     Вызывает InputNodes.Remove(InNodeName)
295     Выходит из ближайшего цикла или switch — break;
296   Ветка ERigMapperFeatureType::Output
297     Вызывает OutputNodes.Remove(InNodeName)
298     Выходит из ближайшего цикла или switch — break;
299   Ветка ERigMapperFeatureType::NullOutput
300     Вызывает NullOutputNodes.Remove(InNodeName)
301     Выходит из ближайшего цикла или switch — break;
302   Ветка default
303     Возвращает false
305 Возвращает true
```

<a id="sym-214897"></a>

## URigMapperDefinitionEditorGraph::RebuildNodeMaps

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.cpp, строка 308 · function

```
void URigMapperDefinitionEditorGraph::RebuildNodeMaps()
```

AST · строки 308–325

```
310 Вызывает InputNodes.Reset()
311 Вызывает SDKNodes.Reset()
312 Вызывает WSNodes.Reset()
313 Вызывает MultiplyNodes.Reset()
314 Вызывает MathNodes.Reset()
315 Вызывает OutputNodes.Reset()
316 Вызывает NullOutputNodes.Reset()
317 Перебор — for (UEdGraphNode* Node : Nodes)
319   Если (URigMapperDefinitionEditorGraphNode* RMNode = Cast<URigMapperDefinitionEditorGraphNode>(Node))
322     Вызывает AddNodeToMap(RMNode->GetNodeType(), RMNode->NodeName, RMNode)
```

<a id="sym-214898"></a>

## URigMapperDefinitionEditorGraph::GetNextNodeSlotPosition

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.cpp, строка 327 · function

```
FVector2D URigMapperDefinitionEditorGraph::GetNextNodeSlotPosition(ERigMapperFeatureType InNodeType) const
```

AST · строки 327–384

```
329 Объявляет — constexpr double NodeSpacingY = 25.0;
330 Объявляет — constexpr double InputMarginX = 50.0;
331 Объявляет — constexpr double OutputMarginX = 50.0;
332 Объявляет — constexpr double DefaultOutputOffsetX = 400.0;
334 Объявляет — const bool bIsOutput = InNodeType != ERigMapperFeatureType::Input;
336 Объявляет — const TMap<FString, URigMapperDefinitionEditorGraphNode*>& RelevantNodes = bIsOutput ? OutputNodes : InputNodes;
338 Объявляет — double MaxBottomY = 0.0;
339 Объявляет — bool bFoundAny = false;
341 Объявляет — auto AccumulateMaxY = [&MaxBottomY, &bFoundAny](const TMap<FString, URigMapperDefinitionEditorGraphNode*>& NodeMap) { for (const TPair<FString, URigMapperDefinitionEditorGraphNode*>& Pair : NodeMap) { const double BottomY = Pair.Value->NodePosY + Pair.Value->GetDimensions().Y + Pair.Value->GetMargin().Y; MaxBottomY = FMath::Max(MaxBottomY, BottomY); bFoundAny = true; } };
353 Вызывает AccumulateMaxY(RelevantNodes)
354 Если (bIsOutput)
356   Вызывает AccumulateMaxY(NullOutputNodes)
359 Объявляет — const double PosY = bFoundAny ? MaxBottomY + NodeSpacingY : 0.0;
360 Объявляет — double PosX = 0.0;
361 Если (bIsOutput)
363   Если (!OutputNodes.IsEmpty())
365     Записывает в PosX значение OutputNodes.CreateConstIterator().Value()->NodePosX
367   Иначе
367     Если (!NullOutputNodes.IsEmpty())
369       Записывает в PosX значение NullOutputNodes.CreateConstIterator().Value()->NodePosX
371     Иначе
374       Объявляет — double MaxInputRight = 0.0;
375       Перебор — for (const TPair<FString, URigMapperDefinitionEditorGraphNode*>& Pair : InputNodes)
377         Объявляет — const double RightEdge = Pair.Value->NodePosX + Pair.Value->GetDimensions().X + InputMarginX;
378         Записывает в MaxInputRight значение FMath::Max(MaxInputRight, RightEdge)
380       Записывает в PosX значение MaxInputRight > 0.0 ? MaxInputRight + OutputMarginX : DefaultOutputOffsetX
383 Возвращает FVector2D(PosX, PosY)
```

<a id="sym-214899"></a>

## URigMapperDefinitionEditorGraph::GetNextNodeSlotPosition::__anonfa6209a10202

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.cpp, строка 342 · function

```
URigMapperDefinitionEditorGraph::GetNextNodeSlotPosition::__anonfa6209a10202(const TMap<FString, URigMapperDefinitionEditorGraphNode*>& NodeMap)
```

Лямбда AST · строки 342–351

```
341 Захват лямбды — [&MaxBottomY, &bFoundAny]
343 Перебор — for (const TPair<FString, URigMapperDefinitionEditorGraphNode*>& Pair : NodeMap)
345   Объявляет — const double BottomY = Pair.Value->NodePosY + Pair.Value->GetDimensions().Y + Pair.Value->GetMargin().Y;
348   Записывает в MaxBottomY значение FMath::Max(MaxBottomY, BottomY)
349   Записывает в bFoundAny значение true
```

<a id="sym-214900"></a>

## URigMapperDefinitionEditorGraph::GetNextNodeSlotPositionFromNode

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.cpp, строка 386 · function

```
FVector2D URigMapperDefinitionEditorGraph::GetNextNodeSlotPositionFromNode(const URigMapperDefinitionEditorGraphNode * InNode) const
```

AST · строки 386–397

```
388 Объявляет — constexpr double NodeSpacingY = 25.0;
389 Объявляет — double PosX = 0.0;
390 Объявляет — double PosY = 0.0;
391 Если (InNode)
393   Записывает в PosX значение InNode->GetNodePosX()
394   Записывает в PosY значение InNode->GetDimensions().Y + InNode->GetNodePosY() + NodeSpacingY
396 Возвращает FVector2D(PosX, PosY)
```

<a id="sym-214901"></a>

## URigMapperDefinitionEditorGraph::AddNodeToMap

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.cpp, строка 399 · function

```
void URigMapperDefinitionEditorGraph::AddNodeToMap(const ERigMapperFeatureType NodeType,const FString & NodeName,URigMapperDefinitionEditorGraphNode * Node)
```

AST · строки 399–427

```
401 Выбор ветви — switch (NodeType)
403   Ветка ERigMapperFeatureType::WeightedSum
404     Вызывает WSNodes.Add(NodeName, Node)
405     Выходит из ближайшего цикла или switch — break;
406   Ветка ERigMapperFeatureType::SDK
407     Вызывает SDKNodes.Add(NodeName, Node)
408     Выходит из ближайшего цикла или switch — break;
409   Ветка ERigMapperFeatureType::Multiply
410     Вызывает MultiplyNodes.Add(NodeName, Node)
411     Выходит из ближайшего цикла или switch — break;
412   Ветка ERigMapperFeatureType::MathOp
413     Вызывает MathNodes.Add(NodeName, Node)
414     Выходит из ближайшего цикла или switch — break;
415   Ветка ERigMapperFeatureType::Input
416     Вызывает InputNodes.Add(NodeName, Node)
417     Выходит из ближайшего цикла или switch — break;
418   Ветка ERigMapperFeatureType::Output
419     Вызывает OutputNodes.Add(NodeName, Node)
420     Выходит из ближайшего цикла или switch — break;
421   Ветка ERigMapperFeatureType::NullOutput
422     Вызывает NullOutputNodes.Add(NodeName, Node)
423     Выходит из ближайшего цикла или switch — break;
424   Ветка default
425     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-214902"></a>

## URigMapperDefinitionEditorGraph::ConstructGraphNodesRec

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.cpp, строка 429 · function

```
URigMapperDefinitionEditorGraphNode * URigMapperDefinitionEditorGraph::ConstructGraphNodesRec(URigMapperDefinition * Definition,const FString & NodeName,bool bIsOutputNode)
```

AST · строки 429–467

```
432 Если (!bIsOutputNode)
434   Объявляет — URigMapperDefinitionEditorGraphNode** ExistingNode = InputNodes.Find(NodeName);
435   Если (!ExistingNode)
437     Записывает в ExistingNode значение WSNodes.Find(NodeName)
439   Если (!ExistingNode)
441     Записывает в ExistingNode значение SDKNodes.Find(NodeName)
443   Если (!ExistingNode)
445     Записывает в ExistingNode значение MathNodes.Find(NodeName)
447   Если (!ExistingNode)
449     Записывает в ExistingNode значение MultiplyNodes.Find(NodeName)
451   Если (ExistingNode)
453     Возвращает *ExistingNode
458 Если (bIsOutputNode)
460   Возвращает ConstructOutputNode(Definition, NodeName)
462 Если (Definition->Inputs.Contains(NodeName))
464   Возвращает ConstructGraphNode(NodeName, ERigMapperFeatureType::Input)
466 Возвращает ConstructFeatureNode(Definition, NodeName)
```

<a id="sym-214903"></a>

## URigMapperDefinitionEditorGraph::ConstructOutputNode

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.cpp, строка 469 · function

```
URigMapperDefinitionEditorGraphNode * URigMapperDefinitionEditorGraph::ConstructOutputNode(URigMapperDefinition * Definition,const FString & NodeName)
```

AST · строки 469–489

```
471 Если (const FString* LinkedInputName = Definition->Outputs.Find(NodeName))
473   Объявляет — URigMapperDefinitionEditorGraphNode* Node = ConstructGraphNode(NodeName, ERigMapperFeatureType::Output);
475   Если (URigMapperDefinitionEditorGraphNode* LinkedNode = ConstructGraphNodesRec(Definition, *LinkedInputName, false))
477     Вызывает LinkGraphNodes(LinkedNode, Node)
479   Иначе
482     Объявляет — UEdGraphPin* InPin = Node->CreateInputPin();
483     Записывает в InPin->bHidden значение false
486   Возвращает Node
488 Возвращает nullptr
```

<a id="sym-214904"></a>

## URigMapperDefinitionEditorGraph::ConstructFeatureNode

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.cpp, строка 491 · function

```
URigMapperDefinitionEditorGraphNode * URigMapperDefinitionEditorGraph::ConstructFeatureNode(URigMapperDefinition * Definition,const FString & NodeName)
```

AST · строки 491–536

```
493 Объявляет — ERigMapperFeatureType FeatureType;
495 Если (const FRigMapperFeature* Feature = Definition->Features.Find(NodeName, FeatureType))
497   Если (URigMapperDefinitionEditorGraphNode* Node = ConstructGraphNode(NodeName, FeatureType))
499     Вызывает Node->LoadFromFeature(Feature)
500     Объявляет — TArray<FString> FeatureInputNames;
501     Вызывает Feature->GetInputs(FeatureInputNames)
503     Перебор — for (const FString& FeatureInput : FeatureInputNames)
505       Объявляет — URigMapperDefinitionEditorGraphNode* LinkedNode = nullptr;
506       Если (!FeatureInput.IsEmpty())
508         Записывает в LinkedNode значение ConstructGraphNodesRec(Definition, FeatureInput, false)
510       Если (LinkedNode)
512         Вызывает LinkGraphNodes(LinkedNode, Node)
514       Иначе
517         Объявляет — UEdGraphPin* InPin = Node->CreateInputPin();
518         Записывает в InPin->bHidden значение false
522     Если (FeatureInputNames.Num() == 0)
524       Вызывает Node->CreateInputPin()
526     Если (FeatureInputNames.Num() <= 1 && FeatureType == ERigMapperFeatureType::Multiply)
528       Вызывает Node->CreateInputPin()
531     Вызывает Node->UpdateNodeFields()
532     Возвращает Node
535 Возвращает nullptr
```

<a id="sym-214905"></a>

## URigMapperDefinitionEditorGraph::LinkGraphNodes

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.cpp, строка 538 · function

```
void URigMapperDefinitionEditorGraph::LinkGraphNodes(URigMapperDefinitionEditorGraphNode * InNode,URigMapperDefinitionEditorGraphNode * OutNode)
```

AST · строки 538–556

```
540 Если (InNode != OutNode)
542   Объявляет — UEdGraphPin* InPin = OutNode->CreateInputPin();
543   Записывает в InPin->bHidden значение false
545   Объявляет — UEdGraphPin* OutPin = InNode->GetOutputPin();
546   Если (!OutPin)
548     Записывает в OutPin значение InNode->CreateOutputPin()
549     Записывает в OutPin->bHidden значение false
551   Если (OutPin)
553     Вызывает OutPin->MakeLinkTo(InPin)
```

<a id="sym-214906"></a>

## URigMapperDefinitionEditorGraph::ConstructGraphNode

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.cpp, строка 559 · function

```
URigMapperDefinitionEditorGraphNode * URigMapperDefinitionEditorGraph::ConstructGraphNode(const FString & NodeName,const ERigMapperFeatureType NodeType)
```

AST · строки 559–588

```
561 Если (!WeakDefinition.IsValid())
563   Возвращает nullptr
566 Объявляет — constexpr bool bSelectNewNode = false;
568 Объявляет — URigMapperDefinitionEditorGraphNode* Node = NewObject<URigMapperDefinitionEditorGraphNode>( this, GetGraphNodeClassForFeatureType(NodeType), NAME_None, RF_Transactional);
570 Вызывает this->AddNode(Node, /*bUserAction=*/ false, /*bSelectNewNode=*/ bSelectNewNode)
571 Вызывает Node->CreateNewGuid()
572 Вызывает Node->PostPlacedNewNode()
574 Вызывает Node->SetupNode(NodeName, NodeType)
575 Если (NodeType != ERigMapperFeatureType::NullOutput && NodeType != ERigMapperFeatureType::Output)
578   Объявляет — UEdGraphPin* OutPin = Node->GetOutputPin();
579   Если (!OutPin)
581     Записывает в OutPin значение Node->CreateOutputPin()
582     Записывает в OutPin->bHidden значение false
585 Вызывает AddNodeToMap(NodeType, NodeName, Node)
587 Возвращает Node
```

<a id="sym-214907"></a>

## URigMapperDefinitionEditorGraph::GetExistingNodeNames

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.cpp, строка 591 · function

```
void URigMapperDefinitionEditorGraph::GetExistingNodeNames(const ERigMapperFeatureType InNodeType,TArray<FString> & OutExistingNames)
```

AST · строки 591–609

```
593 Вызывает OutExistingNames.Reset()
594 Если (InNodeType == ERigMapperFeatureType::Output || InNodeType == ERigMapperFeatureType::NullOutput)
596   Вызывает OutExistingNames.Reserve(OutputNodes.Num() + NullOutputNodes.Num())
597   Перебор — for (const TPair<FString, URigMapperDefinitionEditorGraphNode*>& Pair : OutputNodes)
597     Вызывает OutExistingNames.Add(Pair.Key)
598   Перебор — for (const TPair<FString, URigMapperDefinitionEditorGraphNode*>& Pair : NullOutputNodes)
598     Вызывает OutExistingNames.Add(Pair.Key)
600 Иначе
602   Вызывает OutExistingNames.Reserve(InputNodes.Num() + WSNodes.Num() + SDKNodes.Num() + MultiplyNodes.Num() + MathNodes.Num())
603   Перебор — for (const TPair<FString, URigMapperDefinitionEditorGraphNode*>& Pair : InputNodes)
603     Вызывает OutExistingNames.Add(Pair.Key)
604   Перебор — for (const TPair<FString, URigMapperDefinitionEditorGraphNode*>& Pair : WSNodes)
604     Вызывает OutExistingNames.Add(Pair.Key)
605   Перебор — for (const TPair<FString, URigMapperDefinitionEditorGraphNode*>& Pair : SDKNodes)
605     Вызывает OutExistingNames.Add(Pair.Key)
606   Перебор — for (const TPair<FString, URigMapperDefinitionEditorGraphNode*>& Pair : MathNodes)
606     Вызывает OutExistingNames.Add(Pair.Key)
607   Перебор — for (const TPair<FString, URigMapperDefinitionEditorGraphNode*>& Pair : MultiplyNodes)
607     Вызывает OutExistingNames.Add(Pair.Key)
```

<a id="sym-214908"></a>

## URigMapperDefinitionEditorGraph::CreateGraphNode

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.cpp, строка 611 · function

```
URigMapperDefinitionEditorGraphNode * URigMapperDefinitionEditorGraph::CreateGraphNode(const ERigMapperFeatureType InNodeType,UEdGraphPin * InFromPin,const FVector2f & InLocation,bool bSelectNewNode,const FString InDesiredNodeName)
```

AST · строки 611–732

```
613 Если (!WeakDefinition.IsValid())
615   Возвращает nullptr
618 Если (!InDesiredNodeName.IsEmpty())
621   Если (InNodeType == ERigMapperFeatureType::Output || InNodeType == ERigMapperFeatureType::NullOutput)
623     Если (FindOutputNodeByName(InDesiredNodeName))
625       Возвращает nullptr
628   Иначе
630     Если (FindFeatureNodeByName(InDesiredNodeName))
632       Возвращает nullptr
636 Объявляет — FString FromPinName = TEXT("");
637 Если (InFromPin && InFromPin->GetOwningNode())
639   Записывает в FromPinName значение Cast<URigMapperDefinitionEditorGraphNode>(InFromPin->GetOwningNode())->NodeName
641 Объявляет — URigMapperDefinitionEditorGraphNode* NewNode = NewObject<URigMapperDefinitionEditorGraphNode>( this, GetGraphNodeClassForFeatureType(InNodeType), NAME_None, RF_Transactional);
643 Вызывает this->AddNode(NewNode, /*bUserAction=*/ false, /*bSelectNewNode=*/ bSelectNewNode)
644 Вызывает NewNode->CreateNewGuid()
645 Вызывает NewNode->PostPlacedNewNode()
646 Записывает в NewNode->NodePosX значение InLocation.X
647 Записывает в NewNode->NodePosY значение InLocation.Y
649 Объявляет — FString NodeName = InDesiredNodeName;
650 Если (NodeName == TEXT(""))
653   Если (InNodeType != ERigMapperFeatureType::Input && InNodeType != ERigMapperFeatureType::Output && InNodeType != ERigMapperFeatureType::NullOutput)
656     Записывает в NodeName значение FromPinName
658   Объявляет — TArray<FString> ExistingNames;
659   Вызывает GetExistingNodeNames(InNodeType, ExistingNames)
660   Записывает в NodeName значение FRigMapperUtils::GenerateUniqueFeatureName(ExistingNames, NodeName, InNodeType)
662 Если (InNodeType != ERigMapperFeatureType::Input && InNodeType != ERigMapperFeatureType::NullOutput)
664   Объявляет — UEdGraphPin* InPin = NewNode->CreateInputPin();
665   Записывает в InPin->bHidden значение false
667 Объявляет — FString InputNodeName = TEXT("");
668 Если (InFromPin && InFromPin->Direction == EGPD_Output)
670   Записывает в InputNodeName значение FromPinName
672 Если (InNodeType != ERigMapperFeatureType::Output && InNodeType != ERigMapperFeatureType::NullOutput)
674   Объявляет — UEdGraphPin* OutPin = NewNode->CreateOutputPin();
675   Записывает в OutPin->bHidden значение false
677 Если (InNodeType == ERigMapperFeatureType::WeightedSum)
679   Если (URigMapperDefinitionEditorGraphNode_WeightedSum* WsNode = Cast<URigMapperDefinitionEditorGraphNode_WeightedSum>(NewNode))
681     Вызывает WsNode->WeightedInputs.Add(FRigMapperWsInput(InputNodeName, 0.0))
684 Иначе
684   Если (InNodeType == ERigMapperFeatureType::Multiply)
687     Объявляет — UEdGraphPin* InPin = NewNode->CreateInputPin();
688     Записывает в InPin->bHidden значение false
690   Иначе
690     Если (InNodeType == ERigMapperFeatureType::MathOp)
692       Если (URigMapperDefinitionEditorGraphNode_MathOp* MathNode = Cast<URigMapperDefinitionEditorGraphNode_MathOp>(NewNode))
694         Объявляет — FRigMapperMathInput& MathInput = MathNode->Inputs.AddDefaulted_GetRef();
695         Записывает в MathInput.NodeName значение InputNodeName
698         Объявляет — UEdGraphPin* InPin = NewNode->CreateInputPin();
699         Записывает в InPin->bHidden значение false
700         Вызывает MathNode->Inputs.AddDefaulted()
703 Вызывает NewNode->SetupNode(NodeName, InNodeType)
704 Вызывает AddNodeToMap(InNodeType, NodeName, NewNode)
706 Если (InFromPin)
708   Объявляет — const UEdGraphSchema* GraphSchema = GetSchema();
709   Если (InFromPin->Direction == EGPD_Output)
711     Объявляет — const TArray<UEdGraphPin*>& Pins = NewNode->GetInputPins();
712     Если (Pins.Num() > 0)
714       Вызывает InFromPin->MakeLinkTo(Pins[0])
717   Иначе
719     Объявляет — UEdGraphPin* OutPin = NewNode->GetOutputPin();
720     Если (OutPin)
722       Вызывает InFromPin->BreakAllPinLinks()
723       Вызывает OutPin->MakeLinkTo(InFromPin)
724       Вызывает Cast<URigMapperDefinitionEditorGraphNode>(InFromPin->GetOwningNode())->RelinkFeature(NodeName, InFromPin)
728 Вызывает NewNode->UpdateNodeFields()
730 Вызывает OnGraphStructureUpdated.Broadcast()
731 Возвращает NewNode
```

<a id="sym-214909"></a>

## URigMapperDefinitionEditorGraph::LayoutNodeRec

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.cpp, строка 734 · function

```
void URigMapperDefinitionEditorGraph::LayoutNodeRec(URigMapperDefinitionEditorGraphNode * InNode,double InputsWidth,double PosY,TArray<URigMapperDefinitionEditorGraphNode * > & LayedOutNodes) const
```

AST · строки 734–795

```
736 Объявляет — const int32 NodeMarginX = 20;
737 Объявляет — const int32 NodeMarginY = 5;
739 Объявляет — URigMapperDefinitionEditorGraphNode* LinkedNode = nullptr;
740 Объявляет — double SubGraphHeight = 0;
742 Перебор — for (UEdGraphPin* InPin : InNode->GetInputPins())
744   Перебор — for (const UEdGraphPin* OutPin : InPin->LinkedTo)
746     Записывает в LinkedNode значение Cast<URigMapperDefinitionEditorGraphNode>(OutPin->GetOwningNode())
747     Если (!LayedOutNodes.Contains(LinkedNode))
749       Вызывает LayedOutNodes.Add(LinkedNode)
751       Объявляет — const double DesiredPosY = PosY + SubGraphHeight;
752       Вызывает LayoutNodeRec(LinkedNode, InputsWidth, DesiredPosY, LayedOutNodes)
753       Обновляет SubGraphHeight операцией += с LinkedNode->GetDimensions().Y + LinkedNode->GetMargin().Y + (LinkedNode->NodePosY - DesiredPosY)
756     Объявляет — const double TargetPosX = LinkedNode->NodePosX + LinkedNode->GetDimensions().X + LinkedNode->GetMargin().X;
757     Если (TargetPosX > InNode->NodePosX)
759       Записывает в InNode->NodePosX значение TargetPosX
764 Записывает в InNode->NodePosY значение PosY
766 Объявляет — const FVector2D& Dimensions = InNode->GetDimensions();
767 Объявляет — FVector2D Margin = { NodeMarginX, NodeMarginY };
769 Если (InNode->GetNodeType() == ERigMapperFeatureType::Input)
771   Записывает в InNode->NodePosX значение 0
772   Обновляет Margin.X операцией += с InputsWidth - Dimensions.X
774 Иначе
774   Если (InNode->GetNodeType() == ERigMapperFeatureType::Output)
776     Записывает в Margin.X значение 0
778   Иначе
778     Если (InNode->GetNodeType() == ERigMapperFeatureType::NullOutput)
780       Записывает в Margin.X значение 0
782     Иначе
784       Записывает в InNode->NodePosX значение FMath::Max(InNode->NodePosX, InputsWidth)
786 Если (SubGraphHeight > Dimensions.Y + Margin.Y)
788   Объявляет — const double Offset = SubGraphHeight / 2 - (Dimensions.Y + Margin.Y) / 2;
790   Обновляет Margin.Y операцией += с Offset
791   Обновляет InNode->NodePosY операцией += с Offset
794 Вызывает InNode->SetMargin(Margin)
```

<a id="sym-214910"></a>

## URigMapperDefinitionEditorGraph::LayoutNodes

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.cpp, строка 797 · function

```
void URigMapperDefinitionEditorGraph::LayoutNodes() const
```

AST · строки 797–870

```
799 Объявляет — double InputsMaxWidth = 0;
801 Объявляет — const int32 InputMarginX = 50;
802 Перебор — for (const TPair<FString, URigMapperDefinitionEditorGraphNode*>& InputNode : InputNodes)
804   Объявляет — const FVector2D& NodeDimensions = InputNode.Value->GetDimensions();
806   Если (NodeDimensions.X > InputsMaxWidth)
808     Записывает в InputsMaxWidth значение NodeDimensions.X
811 Обновляет InputsMaxWidth операцией += с InputMarginX
813 Объявляет — double MaxPosX = 0;
814 Объявляет — TArray<URigMapperDefinitionEditorGraphNode*> LayedOutNodes;
816 Объявляет — double PosY = 0;
817 Объявляет — const int32 SubGraphMarginY = 25;
819 Перебор — for (const TPair<FString, URigMapperDefinitionEditorGraphNode*>& Output : OutputNodes)
821   Вызывает LayoutNodeRec(Output.Value, InputsMaxWidth, PosY, LayedOutNodes)
822   Записывает в PosY значение Output.Value->NodePosY + Output.Value->GetDimensions().Y + Output.Value->GetMargin().Y + SubGraphMarginY
823   Если (Output.Value->NodePosX > MaxPosX)
825     Записывает в MaxPosX значение Output.Value->NodePosX
829 Объявляет — const int32 OutputMarginX = 50;
830 Перебор — for (const TPair<FString, URigMapperDefinitionEditorGraphNode*>& Output : OutputNodes)
832   Записывает в Output.Value->NodePosX значение MaxPosX + OutputMarginX
833   Перебор — for (UEdGraphPin* InPin : Output.Value->GetInputPins())
835     Перебор — for (const UEdGraphPin* OutPin : InPin->LinkedTo)
837       Объявляет — URigMapperDefinitionEditorGraphNode* LinkedNode = Cast<URigMapperDefinitionEditorGraphNode>(OutPin->GetOwningNode());
839       Если (LinkedNode && !LinkedNode->GetInputPins().IsEmpty())
841         Записывает в LinkedNode->NodePosX значение Output.Value->NodePosX - (LinkedNode->GetDimensions().X + LinkedNode->GetMargin().X + OutputMarginX)
848 Объявляет — auto LayoutOrphanNodes = [this, &LayedOutNodes, &PosY, InputsMaxWidth, SubGraphMarginY](const TMap<FString, URigMapperDefinitionEditorGraphNode*>& NodeMap, double OverridePosX = -1.0) { for (const TPair<FString, URigMapperDefinitionEditorGraphNode*>& Node : NodeMap) { if (!LayedOutNodes.Contains(Node.Value)) { if (OverridePosX >= 0.0) { Node.Value->NodePosX = OverridePosX; } LayoutNodeRec(Node.Value, InputsMaxWidth, PosY, LayedOutNodes); PosY = Node.Value->NodePosY + Node.Value->GetDimensions().Y + Node.Value->GetMargin().Y + SubGraphMarginY; } } };
864 Вызывает LayoutOrphanNodes(SDKNodes)
865 Вызывает LayoutOrphanNodes(WSNodes)
866 Вызывает LayoutOrphanNodes(MathNodes)
867 Вызывает LayoutOrphanNodes(MultiplyNodes)
868 Вызывает LayoutOrphanNodes(InputNodes)
869 Вызывает LayoutOrphanNodes(NullOutputNodes, MaxPosX + OutputMarginX)
```

<a id="sym-214911"></a>

## URigMapperDefinitionEditorGraph::LayoutNodes::__anonfa6209a10302

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.cpp, строка 849 · function

```
URigMapperDefinitionEditorGraph::LayoutNodes::__anonfa6209a10302(const TMap<FString, URigMapperDefinitionEditorGraphNode*>& NodeMap, double OverridePosX = -1.0)
```

Лямбда AST · строки 849–862

```
848 Захват лямбды — [this, &LayedOutNodes, &PosY, InputsMaxWidth, SubGraphMarginY]
850 Перебор — for (const TPair<FString, URigMapperDefinitionEditorGraphNode*>& Node : NodeMap)
852   Если (!LayedOutNodes.Contains(Node.Value))
854     Если (OverridePosX >= 0.0)
856       Записывает в Node.Value->NodePosX значение OverridePosX
858     Вызывает LayoutNodeRec(Node.Value, InputsMaxWidth, PosY, LayedOutNodes)
859     Записывает в PosY значение Node.Value->NodePosY + Node.Value->GetDimensions().Y + Node.Value->GetMargin().Y + SubGraphMarginY
```

<a id="sym-214912"></a>

## URigMapperDefinitionEditorGraph::RemoveAllNodes

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.cpp, строка 872 · function

```
void URigMapperDefinitionEditorGraph::RemoveAllNodes()
```

AST · строки 872–889

```
874 Объявляет — TArray<UEdGraphNode*> NodesToRemove = Nodes;
876 Цикл — for (int32 NodeIndex = 0; NodeIndex < NodesToRemove.Num(); ++NodeIndex)
878   Вызывает RemoveNode(NodesToRemove[NodeIndex])
881 Вызывает Nodes.Reset()
882 Вызывает InputNodes.Reset()
883 Вызывает SDKNodes.Reset()
884 Вызывает WSNodes.Reset()
885 Вызывает MultiplyNodes.Reset()
886 Вызывает MathNodes.Reset()
887 Вызывает OutputNodes.Reset()
888 Вызывает NullOutputNodes.Reset()
```

<a id="sym-214913"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.h, строка 15 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnGraphStructureUpdated)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGraphStructureUpdated). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-214914"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.h, строка 16 · prototype

```
DECLARE_DELEGATE_OneParam(FOnFocusNodeRequested,URigMapperDefinitionEditorGraphNode *)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnFocusNodeRequested,URigMapperDefinitionEditorGraphNode *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-214915"></a>

## URigMapperDefinitionEditorGraph::Initialize

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.h, строка 27 · prototype

```
UE_API void URigMapperDefinitionEditorGraph::Initialize(URigMapperDefinition * InDefinition)
```

[Разбор связанной реализации](symbols-0215.md#sym-214886)

<a id="sym-214916"></a>

## URigMapperDefinitionEditorGraph::ApplyToDefinition

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.h, строка 37 · prototype

```
UE_API void URigMapperDefinitionEditorGraph::ApplyToDefinition()
```

[Разбор связанной реализации](symbols-0215.md#sym-214887)

Комментарий исходника

```
Applies graph nodes state to definition, discarding the previous state.
Intended to call only on save and close so it does not call Modify() in order not to dirty the state of Definition again.
If needed elsewhere, in order to preserve the undo stack, call Modify outside this method.
```

<a id="sym-214917"></a>

## URigMapperDefinitionEditorGraph::RebuildGraph

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.h, строка 38 · prototype

```
UE_API void URigMapperDefinitionEditorGraph::RebuildGraph()
```

[Разбор связанной реализации](symbols-0215.md#sym-214888)

<a id="sym-214918"></a>

## URigMapperDefinitionEditorGraph::RequestRefreshLayout

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.h, строка 39 · function

```
void URigMapperDefinitionEditorGraph::RequestRefreshLayout(bool bInRefreshLayout)
```

Выполняет присваивание bRefreshLayout из bInRefreshLayout. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–39

```
39 Записывает в bRefreshLayout значение bInRefreshLayout
```

<a id="sym-214919"></a>

## URigMapperDefinitionEditorGraph::NeedsRefreshLayout

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.h, строка 40 · function

```
bool URigMapperDefinitionEditorGraph::NeedsRefreshLayout() const
```

AST · строки 40–40

```
40 Возвращает bRefreshLayout
```

<a id="sym-214920"></a>

## URigMapperDefinitionEditorGraph::LayoutNodes

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.h, строка 41 · prototype

```
UE_API void URigMapperDefinitionEditorGraph::LayoutNodes() const
```

[Разбор связанной реализации](symbols-0215.md#sym-214910)

<a id="sym-214921"></a>

## URigMapperDefinitionEditorGraph::GetDefinition

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.h, строка 43 · function

```
URigMapperDefinition * URigMapperDefinitionEditorGraph::GetDefinition() const
```

Возвращает результат WeakDefinition.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает WeakDefinition.Get()
```

<a id="sym-214922"></a>

## URigMapperDefinitionEditorGraph::GetExistingNodeNames

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.h, строка 45 · prototype

```
void URigMapperDefinitionEditorGraph::GetExistingNodeNames(const ERigMapperFeatureType InNodeType,TArray<FString> & OutExistingNames)
```

[Разбор связанной реализации](symbols-0215.md#sym-214907)

<a id="sym-214923"></a>

## URigMapperDefinitionEditorGraph::CreateGraphNode

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.h, строка 47 · prototype

```
UE_API URigMapperDefinitionEditorGraphNode * URigMapperDefinitionEditorGraph::CreateGraphNode(const ERigMapperFeatureType InNodeType,UEdGraphPin * InFromPin,const FVector2f & InLocation,bool bSelectNewNode=true,const FString InDesiredNodeName=TEXT (""))
```

[Разбор связанной реализации](symbols-0215.md#sym-214908)

<a id="sym-214924"></a>

## URigMapperDefinitionEditorGraph::GetNodesByName

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.h, строка 48 · prototype

```
UE_API TArray<URigMapperDefinitionEditorGraphNode * > URigMapperDefinitionEditorGraph::GetNodesByName(const TArray<FString> & Inputs,const TArray<FString> & Features,const TArray<FString> & Outputs,const TArray<FString> & NullOutputs) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214890)

<a id="sym-214925"></a>

## URigMapperDefinitionEditorGraph::FindFeatureNodeByName

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.h, строка 50 · prototype

```
UE_API URigMapperDefinitionEditorGraphNode * URigMapperDefinitionEditorGraph::FindFeatureNodeByName(const FString & InNodeName)
```

[Разбор связанной реализации](symbols-0215.md#sym-214892)

Комментарий исходника

```
Retrieves first feature node that matches the InNodeName (assumes node names are unique and includes input nodes)
```

<a id="sym-214926"></a>

## URigMapperDefinitionEditorGraph::FindOutputNodeByName

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.h, строка 52 · prototype

```
UE_API URigMapperDefinitionEditorGraphNode * URigMapperDefinitionEditorGraph::FindOutputNodeByName(const FString & InNodeName)
```

[Разбор связанной реализации](symbols-0215.md#sym-214893)

Комментарий исходника

```
Retrieves first output node that matches the InNodeName (assumes output node names are unique and includes nulloutput nodes)
```

<a id="sym-214927"></a>

## URigMapperDefinitionEditorGraph::GetNodesByType

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.h, строка 54 · prototype

```
UE_API TArray<FString> URigMapperDefinitionEditorGraph::GetNodesByType(ERigMapperFeatureType InNodeType) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214894)

Комментарий исходника

```
Retrieves all names of requested type nodes
```

<a id="sym-214928"></a>

## URigMapperDefinitionEditorGraph::UpdateNodeNameInMap

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.h, строка 56 · prototype

```
UE_API bool URigMapperDefinitionEditorGraph::UpdateNodeNameInMap(const FString & InOldName,const FString & InNewName,const ERigMapperFeatureType InNodeType)
```

[Разбор связанной реализации](symbols-0215.md#sym-214895)

Комментарий исходника

```
Updates the key in the node map when the node is renamed (assumes new name is unique)
```

<a id="sym-214929"></a>

## URigMapperDefinitionEditorGraph::RemoveNodeFromMap

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.h, строка 58 · prototype

```
UE_API bool URigMapperDefinitionEditorGraph::RemoveNodeFromMap(const FString & InNodeName,const ERigMapperFeatureType InNodeType)
```

[Разбор связанной реализации](symbols-0215.md#sym-214896)

Комментарий исходника

```
Removes node from the map when deleted
```

<a id="sym-214930"></a>

## URigMapperDefinitionEditorGraph::RebuildNodeMaps

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.h, строка 60 · prototype

```
UE_API void URigMapperDefinitionEditorGraph::RebuildNodeMaps()
```

[Разбор связанной реализации](symbols-0215.md#sym-214897)

Комментарий исходника

```
Rebuilds node map from graph nodes *
```

<a id="sym-214931"></a>

## URigMapperDefinitionEditorGraph::GetNextNodeSlotPosition

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.h, строка 62 · prototype

```
UE_API FVector2D URigMapperDefinitionEditorGraph::GetNextNodeSlotPosition(ERigMapperFeatureType InNodeType) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214898)

Комментарий исходника

```
Gets the next available node position. Input types are placed in the input column; all other types in the output column.
```

<a id="sym-214932"></a>

## URigMapperDefinitionEditorGraph::GetNextNodeSlotPositionFromNode

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.h, строка 64 · prototype

```
UE_API FVector2D URigMapperDefinitionEditorGraph::GetNextNodeSlotPositionFromNode(const URigMapperDefinitionEditorGraphNode * InNode) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214900)

Комментарий исходника

```
Gets the position for the next node below the given node *
```

<a id="sym-214933"></a>

## URigMapperDefinitionEditorGraph::ConstructNodes

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.h, строка 67 · prototype

```
UE_API void URigMapperDefinitionEditorGraph::ConstructNodes()
```

[Разбор связанной реализации](symbols-0215.md#sym-214889)

<a id="sym-214934"></a>

## URigMapperDefinitionEditorGraph::RemoveAllNodes

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.h, строка 68 · prototype

```
UE_API void URigMapperDefinitionEditorGraph::RemoveAllNodes()
```

[Разбор связанной реализации](symbols-0215.md#sym-214912)

<a id="sym-214935"></a>

## URigMapperDefinitionEditorGraph::ConstructGraphNode

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.h, строка 69 · prototype

```
UE_API URigMapperDefinitionEditorGraphNode * URigMapperDefinitionEditorGraph::ConstructGraphNode(const FString & NodeName,const ERigMapperFeatureType NodeType)
```

[Разбор связанной реализации](symbols-0215.md#sym-214906)

<a id="sym-214936"></a>

## URigMapperDefinitionEditorGraph::ConstructGraphNodesRec

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.h, строка 70 · prototype

```
UE_API URigMapperDefinitionEditorGraphNode * URigMapperDefinitionEditorGraph::ConstructGraphNodesRec(URigMapperDefinition * Definition,const FString & InNodeName,bool bIsOutputNode)
```

[Разбор связанной реализации](symbols-0215.md#sym-214902)

<a id="sym-214937"></a>

## URigMapperDefinitionEditorGraph::ConstructOutputNode

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.h, строка 71 · prototype

```
UE_API URigMapperDefinitionEditorGraphNode * URigMapperDefinitionEditorGraph::ConstructOutputNode(URigMapperDefinition * Definition,const FString & NodeName)
```

[Разбор связанной реализации](symbols-0215.md#sym-214903)

<a id="sym-214938"></a>

## URigMapperDefinitionEditorGraph::ConstructFeatureNode

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.h, строка 72 · prototype

```
UE_API URigMapperDefinitionEditorGraphNode * URigMapperDefinitionEditorGraph::ConstructFeatureNode(URigMapperDefinition * Definition,const FString & NodeName)
```

[Разбор связанной реализации](symbols-0215.md#sym-214904)

<a id="sym-214939"></a>

## URigMapperDefinitionEditorGraph::LinkGraphNodes

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.h, строка 73 · prototype

```
UE_API void URigMapperDefinitionEditorGraph::LinkGraphNodes(URigMapperDefinitionEditorGraphNode * InNode,URigMapperDefinitionEditorGraphNode * OutNode)
```

[Разбор связанной реализации](symbols-0215.md#sym-214905)

<a id="sym-214940"></a>

## URigMapperDefinitionEditorGraph::LayoutNodeRec

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.h, строка 74 · prototype

```
UE_API void URigMapperDefinitionEditorGraph::LayoutNodeRec(URigMapperDefinitionEditorGraphNode * InNode,double InputsWidth,double PosY,TArray<URigMapperDefinitionEditorGraphNode * > & LayedOutNodes) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214909)

<a id="sym-214941"></a>

## URigMapperDefinitionEditorGraph::AddNodeToMap

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraph.h, строка 76 · prototype

```
void URigMapperDefinitionEditorGraph::AddNodeToMap(const ERigMapperFeatureType NodeType,const FString & NodeName,URigMapperDefinitionEditorGraphNode * Node)
```

[Разбор связанной реализации](symbols-0215.md#sym-214901)

<a id="sym-214942"></a>

## URigMapperDefinitionEditorGraphNode::NodeFactory::CreateNode

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.cpp, строка 17 · function

```
TSharedPtr<SGraphNode> URigMapperDefinitionEditorGraphNode::NodeFactory::CreateNode(UEdGraphNode * Node) const
```

Границы Ctags · строки 17–36

```
19 Если (URigMapperDefinitionEditorGraphNode* ThisNode = Cast<URigMapperDefinitionEditorGraphNode>(Node))
21   Если (URigMapperDefinitionEditorGraph* Graph = Cast<URigMapperDefinitionEditorGraph>(Node->GetGraph()))
23     Вызывает Graph->RequestRefreshLayout(false)
26   Объявляет — TSharedRef<SGraphNode> GraphNode = SNew(SRigMapperDefinitionGraphEditorNode, ThisNode);
27   Вызывает GraphNode->SlatePrepass()
28   Вызывает ThisNode->SetDimensions(GraphNode->GetDesiredSize())
29   Возвращает GraphNode
31 Если (URigMapperCommentNode* CommentNode = Cast<URigMapperCommentNode>(Node))
33   Возвращает SNew(SGraphNodeComment, CommentNode)
35 Возвращает nullptr
```

<a id="sym-214943"></a>

## URigMapperDefinitionEditorGraphNode::GetNodeContextMenuActions

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.cpp, строка 38 · function

```
void URigMapperDefinitionEditorGraphNode::GetNodeContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

AST · строки 38–41

```
39 Пустое тело функции.
```

<a id="sym-214944"></a>

## URigMapperDefinitionEditorGraphNode::AllocateDefaultPins

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.cpp, строка 43 · function

```
void URigMapperDefinitionEditorGraphNode::AllocateDefaultPins()
```

AST · строки 43–46

```
44 Пустое тело функции.
```

<a id="sym-214945"></a>

## URigMapperDefinitionEditorGraphNode::SetupNode

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.cpp, строка 48 · function

```
void URigMapperDefinitionEditorGraphNode::SetupNode(const FString & InNodeName,ERigMapperFeatureType InNodeType)
```

AST · строки 48–53

```
50 Записывает в NodeName значение InNodeName
51 Записывает в NodeType значение InNodeType
52 Записывает в NodeTitle значение FText::FromString(NodeName)
```

<a id="sym-214946"></a>

## URigMapperDefinitionEditorGraphNode::PostLoad

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.cpp, строка 56 · function

```
void URigMapperDefinitionEditorGraphNode::PostLoad()
```

AST · строки 56–68

```
58 Вызывает Super::PostLoad()
60 Вызывает InputPins.Reset()
61 Вызывает OutputPins.Reset()
62 Перебор — for (UEdGraphPin* Pin : Pins)
64   Если (Pin->Direction == EGPD_Input)
64     Вызывает InputPins.Add(Pin)
65   Иначе
65     Если (Pin->Direction == EGPD_Output)
65       Вызывает OutputPins.Add(Pin)
67 Вызывает UpdateNodeFields()
```

<a id="sym-214947"></a>

## URigMapperDefinitionEditorGraphNode::UpdateNodeFields

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.cpp, строка 70 · function

```
void URigMapperDefinitionEditorGraphNode::UpdateNodeFields()
```

AST · строки 70–73

```
72 Записывает в NodeTitle значение FText::FromString(NodeName)
```

<a id="sym-214948"></a>

## URigMapperDefinitionEditorGraphNode::RelinkFeature

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.cpp, строка 75 · function

```
void URigMapperDefinitionEditorGraphNode::RelinkFeature(const FString & InNewInput,UEdGraphPin * InputPin)
```

AST · строки 75–120

```
77 Если (!InputPin)
79   Завершает вызов без значения
82 Объявляет — const int32 PinIndex = InputPins.Find(InputPin);
83 Если (PinIndex == INDEX_NONE)
83   Завершает вызов без значения
85 Вызывает Modify()
86 Если (NodeType == ERigMapperFeatureType::WeightedSum)
88   Если (URigMapperDefinitionEditorGraphNode_WeightedSum* WsNode = Cast<URigMapperDefinitionEditorGraphNode_WeightedSum>(this))
91     Если (WsNode->WeightedInputs.IsValidIndex(PinIndex))
93       Записывает в WsNode->WeightedInputs[PinIndex].Name значение InNewInput
95     Иначе
98       Вызывает WsNode->WeightedInputs.Add(FRigMapperWsInput(InNewInput, 0.0))
102 Иначе
102   Если (NodeType == ERigMapperFeatureType::MathOp)
104     Если (URigMapperDefinitionEditorGraphNode_MathOp* MathNode = Cast<URigMapperDefinitionEditorGraphNode_MathOp>(this))
107       Если (MathNode->Inputs.IsValidIndex(PinIndex))
109         Записывает в MathNode->Inputs[PinIndex].NodeName значение InNewInput
111       Иначе
114         Объявляет — FRigMapperMathInput& MathInput = MathNode->Inputs.AddDefaulted_GetRef();
115         Записывает в MathInput.NodeName значение InNewInput
119 Вызывает UpdateNodeFields()
```

<a id="sym-214949"></a>

## URigMapperDefinitionEditorGraphNode::AddNewInputLink

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.cpp, строка 122 · function

```
void URigMapperDefinitionEditorGraphNode::AddNewInputLink(const FString & InNewInput)
```

AST · строки 122–143

```
124 Вызывает Modify()
125 Если (NodeType == ERigMapperFeatureType::WeightedSum)
127   Если (URigMapperDefinitionEditorGraphNode_WeightedSum* WsNode = Cast<URigMapperDefinitionEditorGraphNode_WeightedSum>(this))
130     Вызывает WsNode->WeightedInputs.Add(FRigMapperWsInput(InNewInput, 0.0))
133 Иначе
133   Если (NodeType == ERigMapperFeatureType::MathOp)
135     Если (URigMapperDefinitionEditorGraphNode_MathOp* MathNode = Cast<URigMapperDefinitionEditorGraphNode_MathOp>(this))
138       Объявляет — FRigMapperMathInput& MathInput = MathNode->Inputs.AddDefaulted_GetRef();
139       Записывает в MathInput.NodeName значение InNewInput
142 Вызывает UpdateNodeFields()
```

<a id="sym-214950"></a>

## URigMapperDefinitionEditorGraphNode::RemoveLinksToFeature

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.cpp, строка 145 · function

```
void URigMapperDefinitionEditorGraphNode::RemoveLinksToFeature(const FString & InFeatureName)
```

AST · строки 145–177

```
147 Вызывает Modify()
148 Если (NodeType == ERigMapperFeatureType::WeightedSum)
150   Если (URigMapperDefinitionEditorGraphNode_WeightedSum* WsNode = Cast<URigMapperDefinitionEditorGraphNode_WeightedSum>(this))
153     Перебор — for (FRigMapperWsInput& Entry : WsNode->WeightedInputs)
155       Если (Entry.Name == InFeatureName)
157         Записывает в Entry.Name значение TEXT("")
162 Иначе
162   Если (NodeType == ERigMapperFeatureType::MathOp)
164     Если (URigMapperDefinitionEditorGraphNode_MathOp* MathNode = Cast<URigMapperDefinitionEditorGraphNode_MathOp>(this))
167       Перебор — for (FRigMapperMathInput& Entry : MathNode->Inputs)
169         Если (Entry.NodeName == InFeatureName)
171           Записывает в Entry.NodeName значение TEXT("")
176 Вызывает UpdateNodeFields()
```

<a id="sym-214951"></a>

## URigMapperDefinitionEditorGraphNode::PinConnectionListChanged

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.cpp, строка 179 · function

```
void URigMapperDefinitionEditorGraphNode::PinConnectionListChanged(UEdGraphPin * Pin)
```

AST · строки 179–190

```
181 Если (!Pin)
183   Завершает вызов без значения
186 Если (Pin->Direction == EGPD_Input && Pin->LinkedTo.Num() == 0)
188   Вызывает RelinkFeature(TEXT(""), Pin)
```

<a id="sym-214952"></a>

## URigMapperDefinitionEditorGraphNode::PreEditChange

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.cpp, строка 192 · function

```
void URigMapperDefinitionEditorGraphNode::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 192–200

```
194 Вызывает Super::PreEditChange(PropertyAboutToChange)
196 Если (PropertyAboutToChange && PropertyAboutToChange->GetFName() == GET_MEMBER_NAME_CHECKED(URigMapperDefinitionEditorGraphNode, NodeName))
198   Записывает в PreviousNodeName значение NodeName
```

<a id="sym-214953"></a>

## URigMapperDefinitionEditorGraphNode::PostEditChangeChainProperty

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.cpp, строка 202 · function

```
void URigMapperDefinitionEditorGraphNode::PostEditChangeChainProperty(FPropertyChangedChainEvent & Event)
```

AST · строки 202–357

```
204 Вызывает Modify()
206 Вызывает Super::PostEditChangeChainProperty(Event)
208 Объявляет — URigMapperDefinitionEditorGraph* RigMapperGraph = Cast<URigMapperDefinitionEditorGraph>(GetGraph());
209 Если (!RigMapperGraph)
211   Завершает вызов без значения
214 Если (NodeType == ERigMapperFeatureType::WeightedSum || NodeType == ERigMapperFeatureType::MathOp)
216   Объявляет — TMap<FString, int32> PropertyNameStack;
217   Вызывает Event.GetArrayIndicesPerObject(0, PropertyNameStack)
219   Объявляет — const FString InputsProperty = NodeType == ERigMapperFeatureType::WeightedSum ? GET_MEMBER_NAME_STRING_CHECKED(URigMapperDefinitionEditorGraphNode_WeightedSum, WeightedInputs) : GET_MEMBER_NAME_STRING_CHECKED(URigMapperDefinitionEditorGraphNode_MathOp, Inputs);
223   Объявляет — const FString InputNameProperty = NodeType == ERigMapperFeatureType::WeightedSum ? GET_MEMBER_NAME_STRING_CHECKED(FRigMapperWsInput, Name) : GET_MEMBER_NAME_STRING_CHECKED(FRigMapperMathInput, NodeName);
227   Объявляет — const int32 PinIndex = PropertyNameStack.Contains(InputsProperty) ? PropertyNameStack.FindRef(InputsProperty) : INDEX_NONE;
229   Объявляет — const int32 MinReqPins = GetMinInputPinCount();
231   Если (Event.ChangeType & EPropertyChangeType::ArrayClear)
235     Цикл — for (int32 Index = InputPins.Num() - 1; Index >= MinReqPins; --Index)
237       Вызывает RemoveInputPin(InputPins[Index])
240     Перебор — for (UEdGraphPin* InPin : InputPins)
242       Вызывает InPin->BreakAllPinLinks()
245   Иначе
245     Если (Event.ChangeType & EPropertyChangeType::ArrayRemove)
248       Если (PinIndex != INDEX_NONE && InputPins.IsValidIndex(PinIndex))
250         Если (InputPins.Num() > MinReqPins)
252           Вызывает RemoveInputPin(InputPins[PinIndex])
254         Иначе
256           Вызывает InputPins[PinIndex]->BreakAllPinLinks()
260     Иначе
260       Если (Event.ChangeType & EPropertyChangeType::ArrayAdd)
263         Если (PinIndex != INDEX_NONE)
265           Если (GetInputPinCount() > InputPins.Num())
267             Вызывает CreateInputPin()
271       Иначе
271         Если (Event.ChangeType & EPropertyChangeType::ValueSet)
273           Если ((PinIndex != INDEX_NONE && Event.GetMemberPropertyName() == InputNameProperty))
276             Объявляет — URigMapperDefinitionEditorGraphNode* LinkedNode = nullptr;
277             Объявляет — const int32 InputIndex = PinIndex == INDEX_NONE ? 0 : PinIndex;
278             Если (InputPins.IsValidIndex(InputIndex))
280               Вызывает InputPins[InputIndex]->BreakAllPinLinks()
281               Объявляет — const FString InputName = GetNodeNameFromInputPin(PinIndex);
282               Если (!InputName.IsEmpty())
284                 Записывает в LinkedNode значение RigMapperGraph->FindFeatureNodeByName(InputName)
285                 Если (LinkedNode && LinkedNode->GetOutputPin())
287                   Вызывает InputPins[InputIndex]->MakeLinkTo(LinkedNode->GetOutputPin())
294 Если (NodeType == ERigMapperFeatureType::MathOp)
296   Если (URigMapperDefinitionEditorGraphNode_MathOp* MathNode = Cast<URigMapperDefinitionEditorGraphNode_MathOp>(this))
299     Если (Event.GetPropertyName() == GET_MEMBER_NAME_CHECKED(URigMapperDefinitionEditorGraphNode_MathOp, Operation))
301       Объявляет — const int32 MinPins = MathNode->GetMinInputPinCount();
303       Цикл с условием — while (InputPins.Num() < MinPins)
305         Вызывает CreateInputPin()
307       Цикл с условием — while (MathNode->Inputs.Num() < InputPins.Num())
309         Вызывает MathNode->Inputs.AddDefaulted()
319 Если (Event.GetPropertyName() == GET_MEMBER_NAME_CHECKED(URigMapperDefinitionEditorGraphNode, NodeName))
321   Если (NodeName != PreviousNodeName)
323     Объявляет — bool bDuplicateNodeName = false;
324     Если (NodeType == ERigMapperFeatureType::Output || NodeType == ERigMapperFeatureType::NullOutput)
326       Записывает в bDuplicateNodeName значение RigMapperGraph->FindOutputNodeByName(NodeName) != nullptr
328     Иначе
330       Записывает в bDuplicateNodeName значение RigMapperGraph->FindFeatureNodeByName(NodeName) != nullptr
332     Если (bDuplicateNodeName)
334       Объявляет — TArray<FString> ExistingNames;
335       Вызывает RigMapperGraph->GetExistingNodeNames(NodeType, ExistingNames)
336       Записывает в NodeName значение FRigMapperUtils::GenerateUniqueFeatureName(ExistingNames, NodeName, NodeType)
339     Если (NodeType != ERigMapperFeatureType::Output && NodeType != ERigMapperFeatureType::NullOutput)
342       Перебор — for (UEdGraphPin* OutPin : OutputPins) // It will always be one output pin.
344         Перебор — for (UEdGraphPin* LinkedPin : OutPin->LinkedTo)
346           Если (URigMapperDefinitionEditorGraphNode* LinkedNode = Cast<URigMapperDefinitionEditorGraphNode>(LinkedPin->GetOwningNode()))
348             Вызывает LinkedNode->RelinkFeature(NodeName, LinkedPin)
353     Вызывает RigMapperGraph->UpdateNodeNameInMap(PreviousNodeName, NodeName, NodeType)
356 Вызывает UpdateNodeFields()
```

<a id="sym-214954"></a>

## URigMapperDefinitionEditorGraphNode::CreateInputPin

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.cpp, строка 359 · function

```
UEdGraphPin * URigMapperDefinitionEditorGraphNode::CreateInputPin()
```

AST · строки 359–362

```
361 Возвращает InputPins.Add_GetRef(CreatePin(EEdGraphPinDirection::EGPD_Input, NAME_None, NAME_None, NAME_None))
```

<a id="sym-214955"></a>

## URigMapperDefinitionEditorGraphNode::CreateOutputPin

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.cpp, строка 364 · function

```
UEdGraphPin * URigMapperDefinitionEditorGraphNode::CreateOutputPin()
```

AST · строки 364–367

```
366 Возвращает OutputPins.Add_GetRef(CreatePin(EEdGraphPinDirection::EGPD_Output, NAME_None, NAME_None, NAME_None))
```

<a id="sym-214956"></a>

## URigMapperDefinitionEditorGraphNode::RemoveInputPin

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.cpp, строка 369 · function

```
bool URigMapperDefinitionEditorGraphNode::RemoveInputPin(UEdGraphPin * InPinToRemove)
```

AST · строки 369–377

```
371 Объявляет — bool bPinRemoved = RemovePin(InPinToRemove);
372 Если (bPinRemoved)
374   Вызывает InputPins.Remove(InPinToRemove)
376 Возвращает bPinRemoved
```

<a id="sym-214957"></a>

## URigMapperDefinitionEditorGraphNode::GetRect

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.cpp, строка 379 · function

```
void URigMapperDefinitionEditorGraphNode::GetRect(FVector2D & TopLeft,FVector2D & BottomRight) const
```

AST · строки 379–385

```
381 Записывает в TopLeft.X значение NodePosX
382 Записывает в TopLeft.Y значение NodePosY
383 Записывает в BottomRight.X значение NodePosX + GetDimensions().X + GetMargin().X
384 Записывает в BottomRight.Y значение NodePosY + GetDimensions().Y + GetMargin().Y
```

<a id="sym-214958"></a>

## URigMapperDefinitionEditorGraphNode_Input::ApplyToDefinition

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.cpp, строка 387 · function

```
void URigMapperDefinitionEditorGraphNode_Input::ApplyToDefinition(URigMapperDefinition * OutDefinition) const
```

Передаёт управление OutDefinition->Inputs.Add с аргументами NodeName. Сам вызов записан как отдельная инструкция.

AST · строки 387–390

```
389 Вызывает OutDefinition->Inputs.Add(NodeName)
```

<a id="sym-214959"></a>

## URigMapperDefinitionEditorGraphNode_WeightedSum::LoadFromFeature

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.cpp, строка 392 · function

```
void URigMapperDefinitionEditorGraphNode_WeightedSum::LoadFromFeature(const FRigMapperFeature * InFeature)
```

AST · строки 392–404

```
394 Если (InFeature && InFeature->GetFeatureType() == ERigMapperFeatureType::WeightedSum)
396   Объявляет — const FRigMapperWsFeature* WsFeature = static_cast<const FRigMapperWsFeature*>(InFeature);
397   Вызывает WeightedInputs.Reset()
398   Перебор — for (const TPair<FString, double>& Pair : WsFeature->Inputs)
400     Вызывает WeightedInputs.Add(FRigMapperWsInput(Pair.Key, Pair.Value))
402   Записывает в Range значение WsFeature->Range
```

<a id="sym-214960"></a>

## URigMapperDefinitionEditorGraphNode_WeightedSum::ApplyToDefinition

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.cpp, строка 406 · function

```
void URigMapperDefinitionEditorGraphNode_WeightedSum::ApplyToDefinition(URigMapperDefinition * OutDefinition) const
```

AST · строки 406–422

```
408 Объявляет — FRigMapperWsFeature Feature(NodeName);
409 Записывает в Feature.Range значение Range
412 Вызывает Feature.Inputs.Empty()
413 Перебор — for (const FRigMapperWsInput& Input : WeightedInputs)
415   Если (!Input.Name.IsEmpty())
417     Вызывает Feature.Inputs.Add(Input.Name, Input.Weight)
421 Вызывает OutDefinition->Features.WeightedSums.Add(Feature)
```

<a id="sym-214961"></a>

## URigMapperDefinitionEditorGraphNode_WeightedSum::UpdateNodeFields

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.cpp, строка 424 · function

```
void URigMapperDefinitionEditorGraphNode_WeightedSum::UpdateNodeFields()
```

AST · строки 424–451

```
426 Вызывает Super::UpdateNodeFields()
427 Объявляет — const FText MinText = LOCTEXT("RangeMinimum", "min");
428 Объявляет — const FText MaxText = LOCTEXT("RangeMaximum", "max");
430 Цикл — for (int32 PinIndex = 0; PinIndex < InputPins.Num(); PinIndex++)
432   Если (WeightedInputs.IsValidIndex(PinIndex))
434     Записывает в InputPins[PinIndex]->PinFriendlyName значение FText::Format(INVTEXT("{0}"), WeightedInputs[PinIndex].Weight)
437 Объявляет — FString RangeStr;
438 Если (Range.bHasLowerBound)
440   Вызывает RangeStr.Appendf(TEXT("%s: %.*f"), *MinText.ToString(), 3, Range.LowerBound)
442 Если (Range.bHasLowerBound && Range.bHasUpperBound)
444   Вызывает RangeStr.Append(TEXT("\n"))
446 Если (Range.bHasUpperBound)
448   Вызывает RangeStr.Appendf(TEXT("%s: %.*f"), *MaxText.ToString(), 3, Range.UpperBound)
450 Записывает в NodeSubtitle значение FText::FromString(RangeStr)
```

<a id="sym-214962"></a>

## URigMapperDefinitionEditorGraphNode_WeightedSum::GetNodeNameFromInputPin

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.cpp, строка 453 · function

```
FString URigMapperDefinitionEditorGraphNode_WeightedSum::GetNodeNameFromInputPin(int32 PinIndex) const
```

AST · строки 453–460

```
455 Если (WeightedInputs.IsValidIndex(PinIndex))
457   Возвращает WeightedInputs[PinIndex].Name
459 Возвращает TEXT("")
```

<a id="sym-214963"></a>

## URigMapperDefinitionEditorGraphNode_SDK::LoadFromFeature

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.cpp, строка 462 · function

```
void URigMapperDefinitionEditorGraphNode_SDK::LoadFromFeature(const FRigMapperFeature * InFeature)
```

AST · строки 462–469

```
464 Если (InFeature && InFeature->GetFeatureType() == ERigMapperFeatureType::SDK)
466   Объявляет — const FRigMapperSdkFeature* SdkFeature = static_cast<const FRigMapperSdkFeature*>(InFeature);
467   Записывает в Keys значение SdkFeature->Keys
```

<a id="sym-214964"></a>

## URigMapperDefinitionEditorGraphNode_SDK::ApplyToDefinition

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.cpp, строка 471 · function

```
void URigMapperDefinitionEditorGraphNode_SDK::ApplyToDefinition(URigMapperDefinition * OutDefinition) const
```

AST · строки 471–488

```
473 Объявляет — FRigMapperSdkFeature Feature(NodeName);
474 Записывает в Feature.Keys значение Keys
477 Объявляет — const TArray<UEdGraphPin*>& InPins = GetInputPins();
478 Если (InPins.Num() > 0 && InPins[0]->LinkedTo.Num() > 0)
480   Если (const URigMapperDefinitionEditorGraphNode* LinkedNode = Cast<URigMapperDefinitionEditorGraphNode>(InPins[0]->LinkedTo[0]->GetOwningNode()))
483     Записывает в Feature.Input значение LinkedNode->NodeName
487 Вызывает OutDefinition->Features.SDKs.Add(Feature)
```

<a id="sym-214965"></a>

## URigMapperDefinitionEditorGraphNode_SDK::UpdateNodeFields

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.cpp, строка 490 · function

```
void URigMapperDefinitionEditorGraphNode_SDK::UpdateNodeFields()
```

AST · строки 490–505

```
492 Вызывает Super::UpdateNodeFields()
493 Объявляет — TArray<FString> InKeys;
494 Объявляет — TArray<FString> OutKeys;
495 Вызывает InKeys.Reserve(Keys.Num())
496 Вызывает OutKeys.Reserve(Keys.Num())
497 Перебор — for (const FRigMapperSdkKey& Key : Keys)
499   Вызывает InKeys.Add(FString::Printf(TEXT("%.*f"), 3, Key.In))
500   Вызывает OutKeys.Add(FString::Printf(TEXT("%.*f"), 3, Key.Out))
502 Объявляет — const FString In = FString::Join(InKeys, TEXT(", "));
503 Объявляет — const FString Out = FString::Join(OutKeys, TEXT(", "));
504 Записывает в NodeSubtitle значение FText::FromString(FString::Printf(TEXT("[%s] > [%s]"), *In, *Out))
```

<a id="sym-214966"></a>

## URigMapperDefinitionEditorGraphNode_Multiply::ApplyToDefinition

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.cpp, строка 507 · function

```
void URigMapperDefinitionEditorGraphNode_Multiply::ApplyToDefinition(URigMapperDefinition * OutDefinition) const
```

AST · строки 507–525

```
509 Объявляет — FRigMapperMultiplyFeature Feature(NodeName);
512 Перебор — for (const UEdGraphPin* InPin : GetInputPins())
514   Если (InPin->LinkedTo.Num() > 0)
516     Если (const URigMapperDefinitionEditorGraphNode* LinkedNode = Cast<URigMapperDefinitionEditorGraphNode>(InPin->LinkedTo[0]->GetOwningNode()))
519       Вызывает Feature.Inputs.Add(LinkedNode->NodeName)
524 Вызывает OutDefinition->Features.Multiply.Add(Feature)
```

<a id="sym-214967"></a>

## URigMapperDefinitionEditorGraphNode_Multiply::UpdateNodeFields

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.cpp, строка 527 · function

```
void URigMapperDefinitionEditorGraphNode_Multiply::UpdateNodeFields()
```

Передаёт управление Super::UpdateNodeFields без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 527–530

```
529 Вызывает Super::UpdateNodeFields()
```

<a id="sym-214968"></a>

## URigMapperDefinitionEditorGraphNode_MathOp::LoadFromFeature

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.cpp, строка 532 · function

```
void URigMapperDefinitionEditorGraphNode_MathOp::LoadFromFeature(const FRigMapperFeature * InFeature)
```

AST · строки 532–540

```
534 Если (InFeature && InFeature->GetFeatureType() == ERigMapperFeatureType::MathOp)
536   Объявляет — const FRigMapperMathFeature* MathFeature = static_cast<const FRigMapperMathFeature*>(InFeature);
537   Записывает в Operation значение MathFeature->Operation
538   Записывает в Inputs значение MathFeature->Inputs
```

<a id="sym-214969"></a>

## URigMapperDefinitionEditorGraphNode_MathOp::ApplyToDefinition

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.cpp, строка 542 · function

```
void URigMapperDefinitionEditorGraphNode_MathOp::ApplyToDefinition(URigMapperDefinition * OutDefinition) const
```

AST · строки 542–548

```
544 Объявляет — FRigMapperMathFeature Feature(NodeName);
545 Записывает в Feature.Operation значение Operation
546 Записывает в Feature.Inputs значение Inputs
547 Вызывает OutDefinition->Features.MathOps.Add(Feature)
```

<a id="sym-214970"></a>

## URigMapperDefinitionEditorGraphNode_MathOp::UpdateNodeFields

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.cpp, строка 550 · function

```
void URigMapperDefinitionEditorGraphNode_MathOp::UpdateNodeFields()
```

AST · строки 550–567

```
552 Вызывает Super::UpdateNodeFields()
554 Записывает в NodeSubtitle значение UEnum::GetDisplayValueAsText(Operation)
556 Цикл — for (int32 PinIndex = 0; PinIndex < InputPins.Num(); ++PinIndex)
558   Если (InputPins[PinIndex]->LinkedTo.Num() == 0 && Inputs.IsValidIndex(PinIndex))
560     Записывает в InputPins[PinIndex]->PinFriendlyName значение FText::Format(INVTEXT("{0}"), Inputs[PinIndex].ConstantValue)
562   Иначе
564     Записывает в InputPins[PinIndex]->PinFriendlyName значение FText::GetEmpty()
```

<a id="sym-214971"></a>

## URigMapperDefinitionEditorGraphNode_MathOp::GetMinInputPinCount

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.cpp, строка 569 · function

```
int32 URigMapperDefinitionEditorGraphNode_MathOp::GetMinInputPinCount() const
```

Возвращает результат FRigMapperMathFeature::GetMinInputCount с аргументами Operation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 569–572

```
571 Возвращает FRigMapperMathFeature::GetMinInputCount(Operation)
```

<a id="sym-214972"></a>

## URigMapperDefinitionEditorGraphNode_MathOp::GetNodeNameFromInputPin

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.cpp, строка 574 · function

```
FString URigMapperDefinitionEditorGraphNode_MathOp::GetNodeNameFromInputPin(int32 PinIndex) const
```

AST · строки 574–581

```
576 Если (Inputs.IsValidIndex(PinIndex))
578   Возвращает Inputs[PinIndex].NodeName
580 Возвращает TEXT("")
```

<a id="sym-214973"></a>

## URigMapperDefinitionEditorGraphNode_Output::ApplyToDefinition

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.cpp, строка 583 · function

```
void URigMapperDefinitionEditorGraphNode_Output::ApplyToDefinition(URigMapperDefinition * OutDefinition) const
```

AST · строки 583–596

```
585 Объявляет — FString InputName;
586 Объявляет — const TArray<UEdGraphPin*>& InPins = GetInputPins();
587 Если (InPins.Num() > 0 && InPins[0]->LinkedTo.Num() > 0)
589   Если (const URigMapperDefinitionEditorGraphNode* LinkedNode = Cast<URigMapperDefinitionEditorGraphNode>(InPins[0]->LinkedTo[0]->GetOwningNode()))
592     Записывает в InputName значение LinkedNode->NodeName
595 Вызывает OutDefinition->Outputs.Add(NodeName, InputName)
```

<a id="sym-214974"></a>

## URigMapperDefinitionEditorGraphNode_NullOutput::ApplyToDefinition

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.cpp, строка 598 · function

```
void URigMapperDefinitionEditorGraphNode_NullOutput::ApplyToDefinition(URigMapperDefinition * OutDefinition) const
```

Передаёт управление OutDefinition->NullOutputs.Add с аргументами NodeName. Сам вызов записан как отдельная инструкция.

AST · строки 598–601

```
600 Вызывает OutDefinition->NullOutputs.Add(NodeName)
```

<a id="sym-214975"></a>

## URigMapperCommentNode::OnRenameNode

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.cpp, строка 603 · function

```
void URigMapperCommentNode::OnRenameNode(const FString & NewName)
```

AST · строки 603–610

```
605 Вызывает Super::OnRenameNode(NewName)
606 Если (UEdGraph* Graph = GetGraph())
608   Вызывает Graph->NotifyGraphChanged()
```

<a id="sym-214976"></a>

## URigMapperDefinitionEditorGraphNode::NodeFactory::CreateNode

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 25 · prototype

```
TSharedPtr<SGraphNode> URigMapperDefinitionEditorGraphNode::NodeFactory::CreateNode(UEdGraphNode * Node) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214942)

<a id="sym-214977"></a>

## URigMapperDefinitionEditorGraphNode::GetNodeTitle

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 32 · function

```
FText URigMapperDefinitionEditorGraphNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 32–32

```
32 Возвращает NodeTitle
```

<a id="sym-214978"></a>

## URigMapperDefinitionEditorGraphNode::GetNodeTitleColor

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 33 · function

```
FLinearColor URigMapperDefinitionEditorGraphNode::GetNodeTitleColor() const
```

Возвращает результат FLinearColor с аргументами 0.969f, 0.5f, 0.466f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает FLinearColor(0.969f, 0.5f, 0.466f)
```

<a id="sym-214979"></a>

## URigMapperDefinitionEditorGraphNode::GetNodeBodyTintColor

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 34 · function

```
FLinearColor URigMapperDefinitionEditorGraphNode::GetNodeBodyTintColor() const
```

Возвращает результат GetNodeTitleColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает GetNodeTitleColor()
```

<a id="sym-214980"></a>

## URigMapperDefinitionEditorGraphNode::GetNodeContextMenuActions

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 35 · prototype

```
UE_API void URigMapperDefinitionEditorGraphNode::GetNodeContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214943)

<a id="sym-214981"></a>

## URigMapperDefinitionEditorGraphNode::AllocateDefaultPins

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 36 · prototype

```
UE_API void URigMapperDefinitionEditorGraphNode::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0215.md#sym-214944)

<a id="sym-214982"></a>

## URigMapperDefinitionEditorGraphNode::PinConnectionListChanged

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 37 · prototype

```
void URigMapperDefinitionEditorGraphNode::PinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0215.md#sym-214951)

<a id="sym-214983"></a>

## URigMapperDefinitionEditorGraphNode::PreEditChange

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 38 · prototype

```
UE_API void URigMapperDefinitionEditorGraphNode::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0215.md#sym-214952)

<a id="sym-214984"></a>

## URigMapperDefinitionEditorGraphNode::PostEditChangeChainProperty

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 39 · prototype

```
UE_API void URigMapperDefinitionEditorGraphNode::PostEditChangeChainProperty(FPropertyChangedChainEvent & Event)
```

[Разбор связанной реализации](symbols-0215.md#sym-214953)

<a id="sym-214985"></a>

## URigMapperDefinitionEditorGraphNode::PostLoad

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 40 · prototype

```
UE_API void URigMapperDefinitionEditorGraphNode::PostLoad()
```

[Разбор связанной реализации](symbols-0215.md#sym-214946)

<a id="sym-214986"></a>

## URigMapperDefinitionEditorGraphNode::LoadFromFeature

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 43 · function

```
void URigMapperDefinitionEditorGraphNode::LoadFromFeature(const FRigMapperFeature * InFeature)
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-214987"></a>

## URigMapperDefinitionEditorGraphNode::ApplyToDefinition

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 44 · function

```
void URigMapperDefinitionEditorGraphNode::ApplyToDefinition(URigMapperDefinition * OutDefinition) const
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-214988"></a>

## URigMapperDefinitionEditorGraphNode::SetupNode

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 45 · prototype

```
UE_API void URigMapperDefinitionEditorGraphNode::SetupNode(const FString & InNodeName,ERigMapperFeatureType InNodeType)
```

[Разбор связанной реализации](symbols-0215.md#sym-214945)

<a id="sym-214989"></a>

## URigMapperDefinitionEditorGraphNode::GetNodeType

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 47 · function

```
ERigMapperFeatureType URigMapperDefinitionEditorGraphNode::GetNodeType() const
```

AST · строки 47–47

```
47 Возвращает NodeType
```

<a id="sym-214990"></a>

## URigMapperDefinitionEditorGraphNode::GetSubtitle

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 49 · function

```
const FText & URigMapperDefinitionEditorGraphNode::GetSubtitle() const
```

Границы Ctags · строки 49–49

```
49 Возвращает NodeSubtitle
```

<a id="sym-214991"></a>

## URigMapperDefinitionEditorGraphNode::GetMinInputPinCount

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 51 · function

```
int32 URigMapperDefinitionEditorGraphNode::GetMinInputPinCount() const
```

AST · строки 51–51

```
51 Возвращает 0
```

<a id="sym-214992"></a>

## URigMapperDefinitionEditorGraphNode::GetMaxInputPinCount

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 52 · function

```
int32 URigMapperDefinitionEditorGraphNode::GetMaxInputPinCount() const
```

AST · строки 52–52

```
52 Возвращает MAX_int32
```

<a id="sym-214993"></a>

## URigMapperDefinitionEditorGraphNode::GetInputPinCount

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 53 · function

```
int32 URigMapperDefinitionEditorGraphNode::GetInputPinCount() const
```

Возвращает результат InputPins.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает InputPins.Num()
```

<a id="sym-214994"></a>

## URigMapperDefinitionEditorGraphNode::GetNodeNameFromInputPin

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 54 · function

```
FString URigMapperDefinitionEditorGraphNode::GetNodeNameFromInputPin(int32 PinIndex) const
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает TEXT("")
```

<a id="sym-214995"></a>

## URigMapperDefinitionEditorGraphNode::UpdateNodeFields

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 56 · prototype

```
UE_API void URigMapperDefinitionEditorGraphNode::UpdateNodeFields()
```

[Разбор связанной реализации](symbols-0215.md#sym-214947)

Комментарий исходника

```
Updates node body
```

<a id="sym-214996"></a>

## URigMapperDefinitionEditorGraphNode::CreateInputPin

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 57 · prototype

```
UE_API UEdGraphPin * URigMapperDefinitionEditorGraphNode::CreateInputPin()
```

[Разбор связанной реализации](symbols-0215.md#sym-214954)

<a id="sym-214997"></a>

## URigMapperDefinitionEditorGraphNode::CreateOutputPin

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 58 · prototype

```
UE_API UEdGraphPin * URigMapperDefinitionEditorGraphNode::CreateOutputPin()
```

[Разбор связанной реализации](symbols-0215.md#sym-214955)

<a id="sym-214998"></a>

## URigMapperDefinitionEditorGraphNode::RemoveInputPin

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 59 · prototype

```
UE_API bool URigMapperDefinitionEditorGraphNode::RemoveInputPin(UEdGraphPin * InPinToRemove)
```

[Разбор связанной реализации](symbols-0215.md#sym-214956)

<a id="sym-214999"></a>

## URigMapperDefinitionEditorGraphNode::GetInputPins

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 60 · function

```
const TArray<UEdGraphPin * > & URigMapperDefinitionEditorGraphNode::GetInputPins() const
```

Границы Ctags · строки 60–60

```
60 Возвращает InputPins
```

<a id="sym-215000"></a>

## URigMapperDefinitionEditorGraphNode::GetOutputPin

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 61 · function

```
UEdGraphPin * URigMapperDefinitionEditorGraphNode::GetOutputPin() const
```

AST · строки 61–61

```
61 Возвращает OutputPins.IsEmpty() ? nullptr : OutputPins[0]
```

